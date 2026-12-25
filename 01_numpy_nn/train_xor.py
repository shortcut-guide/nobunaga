"""Step 1: ニューラルネットを numpy だけで作る (フレームワークなし)

XOR (排他的論理和) を学習する2層ネットワーク。
- 順伝播 / 逆伝播 (誤差逆伝播) を全部手書き
- 実行: python3 train_xor.py
"""
import numpy as np

np.random.seed(0)

# XOR の教師データ
X = np.array([[0, 0], [0, 1], [1, 0], [1, 1]], dtype=float)
y = np.array([[0], [1], [1], [0]], dtype=float)

# パラメータ: 入力2 -> 隠れ8 -> 出力1
W1 = np.random.randn(2, 8) * 0.5
b1 = np.zeros((1, 8))
W2 = np.random.randn(8, 1) * 0.5
b2 = np.zeros((1, 1))


def sigmoid(z):
    return 1 / (1 + np.exp(-z))


for epoch in range(3000):
    # 順伝播
    h = sigmoid(X @ W1 + b1)          # 隠れ層
    out = sigmoid(h @ W2 + b2)        # 出力
    loss = np.mean((out - y) ** 2)

    # 逆伝播 (連鎖律を手で適用)
    d_out = (out - y) * out * (1 - out)
    dW2 = h.T @ d_out
    db2 = d_out.sum(axis=0, keepdims=True)
    d_h = (d_out @ W2.T) * h * (1 - h)
    dW1 = X.T @ d_h
    db1 = d_h.sum(axis=0, keepdims=True)

    lr = 1.0
    W2 -= lr * dW2; b2 -= lr * db2
    W1 -= lr * dW1; b1 -= lr * db1

    if epoch % 1000 == 0:
        print(f"epoch {epoch:4d}  loss {loss:.4f}")

print("\n予測 (0.5以上=1):")
pred = sigmoid(sigmoid(X @ W1 + b1) @ W2 + b2)
for xi, pi, yi in zip(X, pred, y):
    print(f"  {xi.astype(int)} -> {pi[0]:.3f}  (正解 {int(yi[0])})")
ok = (pred.round() == y).all()
print("XOR 全問正解:", ok)
