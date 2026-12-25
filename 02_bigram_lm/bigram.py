"""Step 2: 最小の言語モデル = bigram (前の1文字から次の文字を予測)

LLM の原型。文字の出現ペアを数えるだけで「らしい文章」が生成できる。
- 実行: python3 bigram.py [../data/sample.txt]
"""
import sys
import numpy as np

path = sys.argv[1] if len(sys.argv) > 1 else "../data/sample.txt"
text = open(path, encoding="utf-8").read()
chars = sorted(set(text))
V = len(chars)
stoi = {c: i for i, c in enumerate(chars)}
itos = {i: c for c, i in stoi.items()}
print(f"文字数 {len(text)} / 語彙 {V}")

# ペアを数える (+1 = ラプラス平滑化)
N = np.ones((V, V))
for a, b in zip(text, text[1:]):
    N[stoi[a], stoi[b]] += 1
P = N / N.sum(axis=1, keepdims=True)

# 対数尤度 (= 言語モデルの評価指標。perplexity の元)
ids = [stoi[c] for c in text]
nll = -np.mean([np.log(P[ids[i], ids[i + 1]]) for i in range(len(ids) - 1)])
print(f"平均負の対数尤度: {nll:.3f}  (perplexity {np.exp(nll):.1f})")

# 生成
rng = np.random.default_rng(0)
cur = stoi["。"] if "。" in stoi else 0
out = []
for _ in range(200):
    cur = rng.choice(V, p=P[cur])
    out.append(itos[cur])
print("\n生成サンプル:\n" + "".join(out))
