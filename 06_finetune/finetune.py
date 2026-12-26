"""Step 6: 追加学習 (ファインチューニング)

Step 5 で事前学習したモデルに、新しい分野の文章を追加で学習させて
「専門寄り」に変える。これがファインチューニング。

今回の実験:
  - 土台: Step 5 の checkpoint (AI・機械学習の文章で学習済み)
  - 追加データ: 海と港町の文章 (data/finetune_sea.txt、全く違う分野)
  - 測るもの:
    1. 海の文章への perplexity が、追加学習の前後でどれだけ下がるか (適応)
    2. 元のAI文章への perplexity がどれだけ上がるか (忘却 = トレードオフ)

ポイント:
  - 学習率は事前学習より小さくする (大きくすると土台が壊れる)
  - トークナイザは土台と同一のものを使う (語彙を変えたら別モデルになる)
    ※ Step 5 の checkpoint は語彙サイズだけを持つため、ここでは
      Step 5 と全く同じ手順でトークナイザを再構築し、語彙数を照合する

依存: PyTorch (CPU版で十分)。先に Step 5 の train.py を実行して
      05_small_llm/checkpoint.pt を作っておくこと。
実行: python3 finetune.py
"""
import copy
import math
import sys
import time
from pathlib import Path

import numpy as np
import torch
import torch.nn as nn
import torch.nn.functional as F

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "04_bpe_tokenizer"))
from tokenizer import BPETokenizer  # noqa: E402

torch.manual_seed(0)
np.random.seed(0)
torch.set_num_threads(1)  # Step 3・5 の実測に倣う

CKPT_PATH = ROOT / "05_small_llm" / "checkpoint.pt"
CORPUS_PATH = ROOT / "data" / "corpus.txt"
FT_PATH = ROOT / "data" / "finetune_sea.txt"
LR = 5e-4          # 事前学習 (2e-3) より小さく
MAX_STEPS = 200
EVAL_EVERY = 25
BATCH_SIZE = 8
DEVICE = "cpu"

# ---------------- トークナイザ再構築 (Step 5 と同一手順) ----------------
corpus_text = CORPUS_PATH.read_text(encoding="utf-8")
split = int(len(corpus_text) * 0.9)
base_train_text, base_val_text = corpus_text[:split], corpus_text[split:]
tk = BPETokenizer().train(base_train_text, num_merges=300)

ckpt = torch.load(CKPT_PATH, map_location=DEVICE, weights_only=True)
cfg = ckpt["config"]
assert ckpt["vocab_size"] == len(tk.vocab), "トークナイザの語彙が土台と一致しない"
BLOCK_SIZE = cfg["block_size"]
print(f"土台 checkpoint: 語彙 {ckpt['vocab_size']} / 設定 {cfg} (トークナイザ照合 OK)")

base_val_ids = torch.tensor(tk.encode(base_val_text), dtype=torch.long)

ft_text = FT_PATH.read_text(encoding="utf-8")
ft_split = int(len(ft_text) * 0.8)
ft_train = torch.tensor(tk.encode(ft_text[:ft_split]), dtype=torch.long)
ft_val = torch.tensor(tk.encode(ft_text[ft_split:]), dtype=torch.long)
print(f"追加データ: {FT_PATH.name} ({len(ft_text)}文字) "
      f"-> 学習 {len(ft_train)} トークン / 評価 {len(ft_val)} トークン")


# ---------------- モデル (Step 5 と同じ定義・同じ形で読み込む) ----------------
class CausalSelfAttention(nn.Module):
    def __init__(self, n_embd, n_head, block_size):
        super().__init__()
        self.n_head = n_head
        self.head_dim = n_embd // n_head
        self.qkv = nn.Linear(n_embd, 3 * n_embd)
        self.proj = nn.Linear(n_embd, n_embd)
        self.drop = nn.Dropout(0.0)
        mask = torch.tril(torch.ones(block_size, block_size))
        self.register_buffer("mask", mask.view(1, 1, block_size, block_size))

    def forward(self, x):
        B, T, C = x.shape
        q, k, v = self.qkv(x).chunk(3, dim=-1)
        q = q.view(B, T, self.n_head, self.head_dim).transpose(1, 2)
        k = k.view(B, T, self.n_head, self.head_dim).transpose(1, 2)
        v = v.view(B, T, self.n_head, self.head_dim).transpose(1, 2)
        scores = q @ k.transpose(-2, -1) / math.sqrt(self.head_dim)
        scores = scores.masked_fill(self.mask[:, :, :T, :T] == 0, float("-inf"))
        out = F.softmax(scores, dim=-1) @ v
        out = out.transpose(1, 2).contiguous().view(B, T, C)
        return self.drop(self.proj(out))


class Block(nn.Module):
    def __init__(self, n_embd, n_head, block_size):
        super().__init__()
        self.ln1 = nn.LayerNorm(n_embd)
        self.attn = CausalSelfAttention(n_embd, n_head, block_size)
        self.ln2 = nn.LayerNorm(n_embd)
        self.mlp = nn.Sequential(
            nn.Linear(n_embd, 4 * n_embd), nn.GELU(),
            nn.Linear(4 * n_embd, n_embd), nn.Dropout(0.0))

    def forward(self, x):
        x = x + self.attn(self.ln1(x))
        x = x + self.mlp(self.ln2(x))
        return x


class SmallLLM(nn.Module):
    def __init__(self, vocab_size, block_size, n_embd, n_head, n_layer):
        super().__init__()
        self.block_size = block_size
        self.tok_emb = nn.Embedding(vocab_size, n_embd)
        self.pos_emb = nn.Embedding(block_size, n_embd)
        self.drop = nn.Dropout(0.0)
        self.blocks = nn.ModuleList(
            Block(n_embd, n_head, block_size) for _ in range(n_layer))
        self.ln_f = nn.LayerNorm(n_embd)
        self.head = nn.Linear(n_embd, vocab_size)

    def forward(self, idx, targets=None):
        B, T = idx.shape
        pos = torch.arange(T, device=idx.device)
        x = self.drop(self.tok_emb(idx) + self.pos_emb(pos))
        for block in self.blocks:
            x = block(x)
        logits = self.head(self.ln_f(x))
        loss = None
        if targets is not None:
            loss = F.cross_entropy(logits.view(B * T, -1), targets.view(B * T))
        return logits, loss

    @torch.no_grad()
    def generate(self, idx, max_new_tokens, temperature=0.8):
        self.eval()
        for _ in range(max_new_tokens):
            window = idx[:, -self.block_size:]
            logits, _ = self(window)
            last = logits[:, -1, :].clone()
            last[:, 0] = float("-inf")  # <unk> は生成しない (読めない文字を出さない実務上の工夫)
            probs = F.softmax(last / temperature, dim=-1)
            idx = torch.cat([idx, torch.multinomial(probs, 1)], dim=1)
        return idx


model = SmallLLM(ckpt["vocab_size"], BLOCK_SIZE, cfg["n_embd"],
                 cfg["n_head"], cfg["n_layer"]).to(DEVICE)
model.load_state_dict(ckpt["model"])


@torch.no_grad()
def full_loss(data):
    """データ全体への平均損失 (ランダム推定でなく全量で測る)。"""
    model.eval()
    total, count = 0.0, 0
    ids = data.to(DEVICE)
    bs = min(BLOCK_SIZE, len(ids) - 1)
    for start in range(0, len(ids) - bs, bs):
        x = ids[start:start + bs].unsqueeze(0)
        y = ids[start + 1:start + bs + 1].unsqueeze(0)
        _, loss = model(x, y)
        total += loss.item() * y.numel()
        count += y.numel()
    return total / count


def get_batch(data):
    ix = torch.randint(len(data) - BLOCK_SIZE - 1, (BATCH_SIZE,))
    x = torch.stack([data[i:i + BLOCK_SIZE] for i in ix])
    y = torch.stack([data[i + 1:i + BLOCK_SIZE + 1] for i in ix])
    return x.to(DEVICE), y.to(DEVICE)


# ---------------- 追加学習の前を測る ----------------
sea_before = full_loss(ft_val)
base_before = full_loss(base_val_ids)
print("\n===== 追加学習の前 =====")
print(f"海の文章 (評価用) perplexity: {math.exp(sea_before):.1f}")
print(f"元のAI文章 (評価用) perplexity: {math.exp(base_before):.1f}")

# ---------------- 追加学習 ----------------
optimizer = torch.optim.AdamW(model.parameters(), lr=LR)
print(f"\n追加学習開始: lr={LR} / steps={MAX_STEPS}")
t0 = time.time()
model.train()
for step in range(1, MAX_STEPS + 1):
    xb, yb = get_batch(ft_train)
    _, loss = model(xb, yb)
    optimizer.zero_grad()
    loss.backward()
    optimizer.step()
    if step % EVAL_EVERY == 0 or step == 1:
        print(f"step {step:4d}  train loss {loss.item():.4f}  {time.time() - t0:.0f}s",
              flush=True)
ft_seconds = time.time() - t0

# ---------------- 後を測る ----------------
sea_after = full_loss(ft_val)
base_after = full_loss(base_val_ids)
print("\n===== 結果 =====")
print(f"追加学習時間: {ft_seconds:.0f} 秒")
print(f"海の文章:   perplexity {math.exp(sea_before):.1f} -> {math.exp(sea_after):.1f} "
      f"({math.exp(sea_before) / math.exp(sea_after):.1f} 倍予測しやすく = 適応)")
print(f"元のAI文章: perplexity {math.exp(base_before):.1f} -> {math.exp(base_after):.1f} "
      f"({math.exp(base_after) / math.exp(base_before):.1f} 倍悪化 = 忘却)")

out_path = Path(__file__).resolve().parent / "finetuned.pt"
torch.save({"model": model.state_dict(), "vocab_size": ckpt["vocab_size"],
            "config": cfg, "base": str(CKPT_PATH.name), "ft_data": FT_PATH.name},
           out_path)
print(f"保存: {out_path.name}")

prompt = "港町では"
start = torch.tensor([tk.encode(prompt)], dtype=torch.long).to(DEVICE)
gen = model.generate(start, max_new_tokens=100, temperature=0.8)
print(f"\n===== 生成サンプル (プロンプト: 「{prompt}」) =====")
print(tk.decode(gen[0].tolist()))
# 比較用に土台モデルでも同じプロンプトを生成
base_model = SmallLLM(ckpt["vocab_size"], BLOCK_SIZE, cfg["n_embd"],
                      cfg["n_head"], cfg["n_layer"]).to(DEVICE)
base_model.load_state_dict(ckpt["model"])
gen0 = base_model.generate(start.clone(), max_new_tokens=100, temperature=0.8)
print(f"\n===== 比較: 土台モデル (追加学習なし) =====")
print(tk.decode(gen0[0].tolist()))
_ = copy  # 明示: 比較モデルは別インスタンス
