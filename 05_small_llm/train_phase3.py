"""Step 5 Phase 3 対応版 (元は Phase 2): 日本語コーパス増量 (corpus_v2 104,083文字) での再学習・再評価

計画書 docs/japanese-corpus-plan.md §6 Phase 2 の実装。Phase 1 (train_phase1.py) との違いは
データ量 (31,127 -> 104,083文字) と BPE 語彙 (1,301 -> 目標 3,000) のみが既定で、
BLOCK_SIZE / MAX_STEPS は引数で切り替えて実測比較できるようにした:
  実行: python3 train_phase2.py [block_size] [max_steps] [run_name]
  既定: block_size=64, max_steps=400, run_name=phase2_b64 (Phase 1 と同一条件)
結果は checkpoint_v2<run_name>.pt と merges_<run_name>.json に保存する。train.py との違いは
データとトークナイザだけ (モデル設定は v2 と同一に保ち、データの効果だけを測る):
  1. 分割は「文書単位」(data/corpus_v2_split.json)。train.py の文字単位 90/10
     分割は同一文書が train/val 両方に漏れるため使わない
  2. BPE 合体回数は語彙が 1,000〜1,500 に入るよう、学習用データの
     ユニーク文字数から決める (BPE_TARGET_VOCAB)
  3. 生成サンプルは3件 (プロンプト3種)

依存・実行は train.py と同じ (PyTorch CPU版)。
結果は世代別 checkpoint に保存する (旧世代とは語彙が異なる)。
"""

import math
import sys
import time
from pathlib import Path

import numpy as np
import torch
import torch.nn as nn
import torch.nn.functional as F

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "04_bpe_tokenizer"))
from tokenizer import BPETokenizer  # noqa: E402  Step 4 の自作トークナイザ

# ---------------- 設定 ----------------
torch.manual_seed(0)
np.random.seed(0)


BLOCK_SIZE = int(sys.argv[1]) if len(sys.argv) > 1 else 64  # 文脈の長さ (トークン数)
BATCH_SIZE = 8
N_EMBD = int(sys.argv[4]) if len(sys.argv) > 4 else 64
N_HEAD = 4
N_LAYER = int(sys.argv[5]) if len(sys.argv) > 5 else 2
THREADS = int(sys.argv[6]) if len(sys.argv) > 6 else 1
torch.set_num_threads(THREADS)
DROPOUT = 0.2        # 過学習対策 (v1: 0.1 では暗記が止まらなかった)
MAX_STEPS = int(sys.argv[2]) if len(sys.argv) > 2 else 400
LR = 2e-3
WEIGHT_DECAY = 0.1   # 過学習対策: パラメータの大きさに罰則
EVAL_EVERY = 50
PATIENCE = 8         # Phase 3: 10,000 step 級の長期学習のため 8 に緩和 (400 step 無改善で停止)。Phase 1/2 は 4
BPE_TARGET_VOCAB = 4000  # Phase 3: train ユニーク文字 3,744 種が語彙の下限となり 3,001 維持は不可能なため、計画上限 4,000 を採用
RUN_NAME = sys.argv[3] if len(sys.argv) > 3 else "phase3_base"
DEVICE = "cpu"

# ---------------- データ: 文書単位分割 -> トークナイズ ----------------
DATA_DIR = Path(__file__).resolve().parent.parent / "data"
train_text = (DATA_DIR / "corpus_v2_train.txt").read_text(encoding="utf-8")
val_text = (DATA_DIR / "corpus_v2_val.txt").read_text(encoding="utf-8")
print(f"コーパス: corpus_v2 (文書単位分割, split.json 記録) / 全 {len(train_text)+len(val_text)} 文字 "
      f"-> 学習用 {len(train_text)} 文字 / 評価用 {len(val_text)} 文字")

# トークナイザは学習用だけで学習する (評価データを見せない)
_n_uniq = len(set(train_text))
BPE_MERGES = max(0, BPE_TARGET_VOCAB - _n_uniq)
print(f"BPE: 学習用のユニーク文字 {_n_uniq} 種 -> 合体 {BPE_MERGES} 回 (目標語彙 {BPE_TARGET_VOCAB})")
# Phase 3: BPE 学習は 100万文字級では数十分かかるため、同一条件のキャッシュがあれば再利用する
_tk_cache = Path(__file__).resolve().parent.parent / "04_bpe_tokenizer" / "tokenizer_v2phase3.json"
if _tk_cache.exists():
    import json as _j
    _meta = _j.loads(_tk_cache.read_text(encoding="utf-8"))
    if len(_meta["merges"]) == BPE_MERGES and len(_meta["vocab"]) == BPE_TARGET_VOCAB + 1:
        tk = BPETokenizer.load(_tk_cache)
        print(f"BPE: キャッシュを再利用 ({_tk_cache.name})")
    else:
        tk = None
else:
    tk = None
if tk is None:
    tk = BPETokenizer().train(train_text, num_merges=BPE_MERGES)
    tk.save(_tk_cache)
    print(f"BPE: 学習結果をキャッシュへ保存 ({_tk_cache.name})")
vocab_size = len(tk.vocab)
train_ids = tk.encode(train_text)
val_ids = tk.encode(val_text)
print(f"BPE: 語彙 {vocab_size} / 学習用 {len(train_ids)} トークン / 評価用 {len(val_ids)} トークン "
      f"({len(train_ids)/len(train_text):.2f} トークン/文字)")
train_data = torch.tensor(train_ids, dtype=torch.long)
val_data = torch.tensor(val_ids, dtype=torch.long)


def token_bigram_val_perplexity() -> float:
    """トークン版 bigram を学習用で数え、評価用で測る (Transformer と同じ条件)。"""
    V = vocab_size
    N = np.ones((V, V))
    for a, b in zip(train_ids, train_ids[1:]):
        N[a, b] += 1
    P = N / N.sum(axis=1, keepdims=True)
    nll = -np.mean([np.log(P[val_ids[i], val_ids[i + 1]])
                    for i in range(len(val_ids) - 1)])
    return float(np.exp(nll))


# ---------------- モデル (Step 3 と同じ手書き Attention) ----------------
class CausalSelfAttention(nn.Module):
    def __init__(self, n_embd, n_head, block_size):
        super().__init__()
        assert n_embd % n_head == 0
        self.n_head = n_head
        self.head_dim = n_embd // n_head
        self.qkv = nn.Linear(n_embd, 3 * n_embd)
        self.proj = nn.Linear(n_embd, n_embd)
        self.drop = nn.Dropout(DROPOUT)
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
            nn.Linear(4 * n_embd, n_embd), nn.Dropout(DROPOUT))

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
        self.drop = nn.Dropout(DROPOUT)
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
            probs = F.softmax(logits[:, -1, :] / temperature, dim=-1)
            idx = torch.cat([idx, torch.multinomial(probs, 1)], dim=1)
        return idx


model = SmallLLM(vocab_size, BLOCK_SIZE, N_EMBD, N_HEAD, N_LAYER).to(DEVICE)
n_params = sum(p.numel() for p in model.parameters())
print(f"モデル: n_embd={N_EMBD} / n_head={N_HEAD} / n_layer={N_LAYER} "
      f"/ block_size={BLOCK_SIZE} / パラメータ数 {n_params:,}")

# ---------------- 学習 ----------------
def get_batch(data):
    ix = torch.randint(len(data) - BLOCK_SIZE - 1, (BATCH_SIZE,))
    x = torch.stack([data[i:i + BLOCK_SIZE] for i in ix])
    y = torch.stack([data[i + 1:i + BLOCK_SIZE + 1] for i in ix])
    return x.to(DEVICE), y.to(DEVICE)


@torch.no_grad()
def estimate_loss(data, batches=20):
    model.eval()
    losses = []
    for _ in range(batches):
        x, y = get_batch(data)
        _, loss = model(x, y)
        losses.append(loss.item())
    model.train()
    return float(np.mean(losses))


optimizer = torch.optim.AdamW(model.parameters(), lr=LR, weight_decay=WEIGHT_DECAY)
scheduler = torch.optim.lr_scheduler.CosineAnnealingLR(optimizer, T_max=MAX_STEPS)  # 早期終了時は途中で止まる

print(f"\n学習開始: batch={BATCH_SIZE} / steps={MAX_STEPS} / lr={LR} / dropout={DROPOUT}")
t0 = time.time()
best_val = float("inf")
best_state = None
bad_evals = 0
last_step = 0
model.train()
for step in range(1, MAX_STEPS + 1):
    last_step = step
    xb, yb = get_batch(train_data)
    _, loss = model(xb, yb)
    optimizer.zero_grad()
    loss.backward()
    optimizer.step()
    scheduler.step()
    if step % EVAL_EVERY == 0 or step == 1:
        val_loss = estimate_loss(val_data)
        mark = ""
        if val_loss < best_val:
            best_val = val_loss
            best_state = {k: v.clone() for k, v in model.state_dict().items()}
            bad_evals = 0
            mark = "  <- 最良を記録"
        else:
            bad_evals += 1
        print(f"step {step:4d}  train loss {loss.item():.4f}  "
              f"val loss {val_loss:.4f} (val perplexity {math.exp(val_loss):.1f})  "
              f"{time.time() - t0:.0f}s{mark}", flush=True)
        if bad_evals >= PATIENCE:
            print(f"早期終了: val が {PATIENCE} 回連続で改善しないため step {step} で停止")
            break
train_seconds = time.time() - t0
if best_state is not None:
    model.load_state_dict(best_state)
    print(f"最良の状態 (val loss {best_val:.4f}) に戻した")

# ---------------- 評価 ----------------
final_train = estimate_loss(train_data, batches=50)
final_val = estimate_loss(val_data, batches=50)
bg_val_ppl = token_bigram_val_perplexity()
print("\n===== 結果 (評価用データ = モデルが見ていない文章) =====")
print(f"学習時間: {train_seconds:.0f} 秒 / パラメータ数: {n_params:,}")
print(f"train perplexity: {math.exp(final_train):.1f}")
print(f"val   perplexity: {math.exp(final_val):.1f}  (最良 {math.exp(best_val):.1f})")
print(f"bigram val perplexity: {bg_val_ppl:.1f}")
_tpc = len(val_ids) / len(val_text)
_char_ppl = math.exp(final_val * _tpc)
_bg_char_ppl = math.exp(math.log(bg_val_ppl) * _tpc)
print(f"文字単位 val perplexity (正規化): {_char_ppl:.1f}  (bigram {_bg_char_ppl:.1f} / トークン/文字 {_tpc:.3f})")
ratio = bg_val_ppl / math.exp(final_val)
if ratio >= 1:
    print(f"改善: bigram の {ratio:.1f} 倍予測しやすい (評価用で比較)")
else:
    print(f"未達: 評価用では bigram に及ばない (Transformer {math.exp(final_val):.1f} vs bigram {bg_val_ppl:.1f})"
          f" = データ量に対して暗記が勝った状態。"
          f"\n  対策はモデルを小さく/学習を早く止める/データを増やす。詳細は README を参照")

ckpt = Path(__file__).resolve().parent / f"checkpoint_v2{RUN_NAME}.pt"
torch.save({"model": model.state_dict(), "vocab_size": vocab_size,
            "merges": [list(m) for m in tk.merges],
            "config": dict(block_size=BLOCK_SIZE, n_embd=N_EMBD,
                           n_head=N_HEAD, n_layer=N_LAYER)}, ckpt)
print(f"学習済みを保存: {ckpt.name} (Phase 2 世代 {RUN_NAME}。旧世代とは語彙が異なる)")
import json as _json
_merges_path = Path(__file__).resolve().parent.parent / "04_bpe_tokenizer" / f"merges_{RUN_NAME}.json"
_merges_path.write_text(_json.dumps([list(m) for m in tk.merges], ensure_ascii=False), encoding="utf-8")
print(f"BPE合体表を保存: {_merges_path.name} (語彙 {vocab_size})")

# ---------------- 生成 ----------------
for prompt in ["人工知能は", "むかしむかし", "今日の天気は"]:
    start = torch.tensor([tk.encode(prompt)], dtype=torch.long).to(DEVICE)
    out = model.generate(start, max_new_tokens=120, temperature=0.8)
    print(f"\n===== 生成サンプル (プロンプト: 「{prompt}」、temperature=0.8) =====")
    print(tk.decode(out[0].tolist()))
