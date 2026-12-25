"""Step 3: ミニ Transformer を PyTorch で自作する

Step 2 の bigram は「前の1文字」しか見ない。Transformer は Attention で
文脈全体を見る。このファイルではライブラリの出来合い部品
(nn.MultiheadAttention / nn.Transformer) を使わず、核となる計算を手書きする:

- 埋め込み (文字埋め込み + 位置埋め込み)
- Scaled Dot-Product Attention: Q・K・V の行列積 + softmax + causal mask を手書き
- Multi-Head 化、残差接続、LayerNorm、MLP を組んだ Block を複数段
- 学習後に同じコーパスで bigram (Step 2 の方式) と perplexity を比較する

依存: PyTorch (CPU版で十分)
  pip install torch --index-url https://download.pytorch.org/whl/cpu

実行: python3 train.py [コーパスのパス]
  省略時は ../data/corpus.txt を使う。
"""
import math
import sys
import time
from pathlib import Path

import numpy as np
import torch
import torch.nn as nn
import torch.nn.functional as F

# ---------------- 設定 ----------------
torch.manual_seed(0)
np.random.seed(0)
# 小さいモデル + 少ないコア数では 1 スレッドが最速 (実測: 1スレッド 719ms/step
# に対し 2スレッド 1436ms/step。スレッドの奪い合いが勝ってしまうため)
torch.set_num_threads(1)

BLOCK_SIZE = 64      # 一度に見る文脈の長さ (文字数)
BATCH_SIZE = 16
N_EMBD = 96          # 埋め込みの次元
N_HEAD = 4           # Attention のヘッド数
N_LAYER = 2          # Block の段数
MAX_STEPS = 400      # 学習ステップ数 (CPUで概ね10分以内に終わる規模に実測調整)
LR = 3e-3
EVAL_EVERY = 100
DEVICE = "cpu"

# ---------------- データ ----------------
default_corpus = Path(__file__).resolve().parent.parent / "data" / "corpus.txt"
corpus_path = Path(sys.argv[1]) if len(sys.argv) > 1 else default_corpus
text = corpus_path.read_text(encoding="utf-8")
chars = sorted(set(text))
vocab_size = len(chars)
stoi = {c: i for i, c in enumerate(chars)}
itos = {i: c for c, i in stoi.items()}
data = torch.tensor([stoi[c] for c in text], dtype=torch.long)
print(f"コーパス: {corpus_path.name} / 文字数 {len(text)} / 語彙 {vocab_size}")


def bigram_perplexity(text: str) -> float:
    """Step 2 (02_bigram_lm/bigram.py) と同じ方式で bigram の perplexity を測る。

    ペアを数えて +1 のラプラス平滑化をし、全テキストに対する平均負の対数尤度
    から perplexity を計算する (学習データ = 評価データ、という Step 2 と同じ条件)。
    """
    chars_ = sorted(set(text))
    V = len(chars_)
    s = {c: i for i, c in enumerate(chars_)}
    N = np.ones((V, V))
    for a, b in zip(text, text[1:]):
        N[s[a], s[b]] += 1
    P = N / N.sum(axis=1, keepdims=True)
    ids = [s[c] for c in text]
    nll = -np.mean([np.log(P[ids[i], ids[i + 1]]) for i in range(len(ids) - 1)])
    return float(np.exp(nll))


# ---------------- モデル ----------------
class CausalSelfAttention(nn.Module):
    """手書きの Scaled Dot-Product Attention (causal mask 付き、Multi-Head)。"""

    def __init__(self, n_embd: int, n_head: int, block_size: int):
        super().__init__()
        assert n_embd % n_head == 0
        self.n_head = n_head
        self.head_dim = n_embd // n_head
        # Q・K・V への射影は通常の線形層で用意し、Attention の計算自体を手書きする
        self.qkv = nn.Linear(n_embd, 3 * n_embd)
        self.proj = nn.Linear(n_embd, n_embd)
        # causal mask: 未来の位置を見ないための下三角行列 (1=見る, 0=見ない)
        mask = torch.tril(torch.ones(block_size, block_size))
        self.register_buffer("mask", mask.view(1, 1, block_size, block_size))

    def forward(self, x):
        B, T, C = x.shape
        # (B, T, 3*C) を Q, K, V に分け、各ヘッドへ分割する: (B, n_head, T, head_dim)
        q, k, v = self.qkv(x).chunk(3, dim=-1)
        q = q.view(B, T, self.n_head, self.head_dim).transpose(1, 2)
        k = k.view(B, T, self.n_head, self.head_dim).transpose(1, 2)
        v = v.view(B, T, self.n_head, self.head_dim).transpose(1, 2)

        # Scaled Dot-Product Attention を手書き:
        #   scores = Q K^T / sqrt(d)  ->  未来をマスク  ->  softmax  ->  V との加重和
        scores = q @ k.transpose(-2, -1) / math.sqrt(self.head_dim)
        scores = scores.masked_fill(self.mask[:, :, :T, :T] == 0, float("-inf"))
        weights = F.softmax(scores, dim=-1)
        out = weights @ v  # (B, n_head, T, head_dim)

        # ヘッドを連結して元の形に戻し、最後に射影する
        out = out.transpose(1, 2).contiguous().view(B, T, C)
        return self.proj(out)


class Block(nn.Module):
    """Transformer Block: Attention + MLP、それぞれに残差接続と LayerNorm。"""

    def __init__(self, n_embd: int, n_head: int, block_size: int):
        super().__init__()
        self.ln1 = nn.LayerNorm(n_embd)
        self.attn = CausalSelfAttention(n_embd, n_head, block_size)
        self.ln2 = nn.LayerNorm(n_embd)
        self.mlp = nn.Sequential(
            nn.Linear(n_embd, 4 * n_embd),
            nn.GELU(),
            nn.Linear(4 * n_embd, n_embd),
        )

    def forward(self, x):
        # Pre-Norm 形式: 正規化してから各層に入り、残差接続で元の信号を足す
        x = x + self.attn(self.ln1(x))
        x = x + self.mlp(self.ln2(x))
        return x


class MiniTransformer(nn.Module):
    def __init__(self, vocab_size: int, block_size: int,
                 n_embd: int, n_head: int, n_layer: int):
        super().__init__()
        self.block_size = block_size
        self.tok_emb = nn.Embedding(vocab_size, n_embd)   # 文字の埋め込み
        self.pos_emb = nn.Embedding(block_size, n_embd)   # 位置の埋め込み
        self.blocks = nn.ModuleList(
            Block(n_embd, n_head, block_size) for _ in range(n_layer))
        self.ln_f = nn.LayerNorm(n_embd)
        self.head = nn.Linear(n_embd, vocab_size)         # 次の文字の予測

    def forward(self, idx, targets=None):
        B, T = idx.shape
        pos = torch.arange(T, device=idx.device)
        x = self.tok_emb(idx) + self.pos_emb(pos)  # (B, T, n_embd)
        for block in self.blocks:
            x = block(x)
        logits = self.head(self.ln_f(x))           # (B, T, vocab)
        loss = None
        if targets is not None:
            loss = F.cross_entropy(
                logits.view(B * T, -1), targets.view(B * T))
        return logits, loss

    @torch.no_grad()
    def generate(self, idx, max_new_tokens, temperature=0.8):
        self.eval()
        for _ in range(max_new_tokens):
            window = idx[:, -self.block_size:]
            logits, _ = self(window)
            probs = F.softmax(logits[:, -1, :] / temperature, dim=-1)
            nxt = torch.multinomial(probs, num_samples=1)
            idx = torch.cat([idx, nxt], dim=1)
        return idx


model = MiniTransformer(vocab_size, BLOCK_SIZE, N_EMBD, N_HEAD, N_LAYER).to(DEVICE)
n_params = sum(p.numel() for p in model.parameters())
print(f"モデル: n_embd={N_EMBD} / n_head={N_HEAD} / n_layer={N_LAYER} "
      f"/ block_size={BLOCK_SIZE}")
print(f"パラメータ数: {n_params:,}")

# ---------------- 学習 ----------------
def get_batch():
    ix = torch.randint(len(data) - BLOCK_SIZE - 1, (BATCH_SIZE,))
    x = torch.stack([data[i:i + BLOCK_SIZE] for i in ix])
    y = torch.stack([data[i + 1:i + BLOCK_SIZE + 1] for i in ix])
    return x.to(DEVICE), y.to(DEVICE)


@torch.no_grad()
def full_corpus_loss():
    """コーパス全体に対する平均損失 (perplexity 比較用、Step 2 と同じ全データ評価)。"""
    model.eval()
    total, count = 0.0, 0
    ids = data.to(DEVICE)
    for start in range(0, len(ids) - BLOCK_SIZE, BLOCK_SIZE):
        x = ids[start:start + BLOCK_SIZE].unsqueeze(0)
        y = ids[start + 1:start + BLOCK_SIZE + 1].unsqueeze(0)
        _, loss = model(x, y)
        total += loss.item() * y.numel()
        count += y.numel()
    model.train()
    return total / count


optimizer = torch.optim.AdamW(model.parameters(), lr=LR)
scheduler = torch.optim.lr_scheduler.CosineAnnealingLR(optimizer, T_max=MAX_STEPS)

print(f"\n学習開始: batch={BATCH_SIZE} / steps={MAX_STEPS} / lr={LR}")
t0 = time.time()
model.train()
for step in range(1, MAX_STEPS + 1):
    xb, yb = get_batch()
    _, loss = model(xb, yb)
    optimizer.zero_grad()
    loss.backward()
    optimizer.step()
    scheduler.step()
    if step % EVAL_EVERY == 0 or step == 1:
        elapsed = time.time() - t0
        print(f"step {step:4d}  train loss {loss.item():.4f}  "
              f"(perplexity {math.exp(loss.item()):.1f})  {elapsed:.0f}s", flush=True)
train_seconds = time.time() - t0

# ---------------- 評価: bigram との比較 ----------------
tf_loss = full_corpus_loss()
tf_ppl = math.exp(tf_loss)
bg_ppl = bigram_perplexity(text)
print("\n===== 結果 (同じコーパス・同じ全データ評価) =====")
print(f"学習時間: {train_seconds:.0f} 秒")
print(f"bigram      perplexity: {bg_ppl:.1f}")
print(f"Transformer perplexity: {tf_ppl:.1f}  (平均負の対数尤度 {tf_loss:.3f})")
print(f"改善: bigram の {bg_ppl / tf_ppl:.1f} 倍予測しやすい")

# ---------------- 生成 ----------------
prompt = "人工知能は"
start = torch.tensor([[stoi[c] for c in prompt]], dtype=torch.long).to(DEVICE)
out = model.generate(start, max_new_tokens=300, temperature=0.8)
generated = "".join(itos[i] for i in out[0].tolist())
print("\n===== 生成サンプル (プロンプト: 「人工知能は」、temperature=0.8) =====")
print(generated)
