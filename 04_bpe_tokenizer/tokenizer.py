"""Step 4: 日本語BPEトークナイザを自作する (標準ライブラリのみ)

BPE (Byte Pair Encoding) は ChatGPT などのLLMが実際に使う分割方式。
考え方はシンプル:
  1. 最初は文章を1文字ずつに分ける
  2. 「一番よく並んで現れる2つの並び」を数える
  3. その並びを1つの部品(トークン)として合体させる
  4. 2〜3 を何百回も繰り返す
すると「人工」「知能」「学習」のような、よく使う言葉の部品が自然に生まれる。
誰も辞書を教えていないのに、頻度だけで言葉の部品を発見するのがBPEの面白さ。

使い方:
  python3 tokenizer.py                  # ../data/corpus.txt で学習してデモ
  python3 tokenizer.py 自分の文章.txt   # 指定ファイルで学習
"""
import json
import sys
from collections import Counter

UNK = "<unk>"


class BPETokenizer:
    def __init__(self):
        self.merges = []        # [(左, 右), ...] 学習した順 = 適用する順
        self.vocab = {}         # トークン文字列 -> ID
        self.inv_vocab = {}     # ID -> トークン文字列

    # ---------- 学習 ----------
    def train(self, text, num_merges=300):
        # 1文字ずつから始める
        tokens = list(text)
        base = sorted(set(tokens))
        self.vocab = {UNK: 0}
        for i, c in enumerate(base, start=1):
            self.vocab[c] = i
        self.merges = []
        for _ in range(num_merges):
            pairs = Counter(zip(tokens, tokens[1:]))
            if not pairs:
                break
            (a, b), freq = pairs.most_common(1)[0]
            if freq < 2:
                break
            merged = a + b
            self.merges.append((a, b))
            self.vocab[merged] = len(self.vocab)
            # 合体を全体に適用
            out, i = [], 0
            while i < len(tokens):
                if i < len(tokens) - 1 and tokens[i] == a and tokens[i + 1] == b:
                    out.append(merged)
                    i += 2
                else:
                    out.append(tokens[i])
                    i += 1
            tokens = out
        self.inv_vocab = {i: t for t, i in self.vocab.items()}
        return self

    # ---------- 変換 ----------
    def tokenize(self, text):
        tokens = [c if c in self.vocab else UNK for c in text]
        for a, b in self.merges:  # 学習した順に合体を適用
            merged = a + b
            out, i = [], 0
            while i < len(tokens):
                if i < len(tokens) - 1 and tokens[i] == a and tokens[i + 1] == b:
                    out.append(merged)
                    i += 2
                else:
                    out.append(tokens[i])
                    i += 1
            tokens = out
        return tokens

    def encode(self, text):
        return [self.vocab[t] for t in self.tokenize(text)]

    def decode(self, ids):
        return "".join(self.inv_vocab[i] for i in ids).replace(UNK, "�")

    # ---------- 保存・読込 ----------
    def save(self, path):
        data = {"merges": self.merges, "vocab": self.vocab}
        with open(path, "w", encoding="utf-8") as f:
            json.dump(data, f, ensure_ascii=False, indent=1)

    @classmethod
    def load(cls, path):
        with open(path, encoding="utf-8") as f:
            data = json.load(f)
        tk = cls()
        tk.merges = [tuple(m) for m in data["merges"]]
        tk.vocab = data["vocab"]
        tk.inv_vocab = {i: t for t, i in tk.vocab.items()}
        return tk


def main():
    path = sys.argv[1] if len(sys.argv) > 1 else "../data/corpus.txt"
    text = open(path, encoding="utf-8").read()
    tk = BPETokenizer().train(text, num_merges=300)

    print(f"学習データ: {path} ({len(text)}文字)")
    print(f"語彙数: {len(tk.vocab)} (1文字 {len(set(text))}種 + 合体 {len(tk.merges)}回)")

    # 圧縮率: 文字数 -> トークン数
    ids = tk.encode(text)
    print(f"圧縮: {len(text)}文字 -> {len(ids)}トークン ({len(ids)/len(text):.2f} トークン/文字)")

    # 往復一致の検証 (decode(encode(x)) == x か)
    ok = tk.decode(ids) == text
    print(f"往復一致 (元に戻るか): {ok}")

    # 生まれた言葉の部品トップ20 (長いトークンの使用頻度)
    freq = Counter(tk.tokenize(text))
    long_tokens = [(t, c) for t, c in freq.most_common() if len(t) >= 2][:20]
    print("\nよく使われる合体トークン:")
    print("  " + " / ".join(f"{t}×{c}" for t, c in long_tokens))

    # 未知の文章での分割例
    samples = [
        "人工知能は人間の知能を機械で再現する技術である。",
        "学習させる方法を学ぶ。",
    ]
    print("\n分割例:")
    for s in samples:
        toks = tk.tokenize(s)
        back = tk.decode(tk.encode(s))
        print(f"  {s}\n    -> {' | '.join(toks)}  (往復一致: {back == s})")

    tk.save("merges.json")
    print("\n学習結果を merges.json に保存した (load() で再利用できる)")


if __name__ == "__main__":
    main()
