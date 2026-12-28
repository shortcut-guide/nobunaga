"""Step 7: 評価 — 各学習を「推論の計測値」で測る

評価方法 (調査に基づく標準手法):
- 言語モデルは検証データ (学習に使っていない文章) での推論で測る。
  - perplexity (PPL) = exp(平均負の対数尤度)。小さいほど良い。
  - 次トークン正解率 (top-1 / top-3): 予測1位/3位以内に正解が入る割合。
  - BPC (bits per character) = 損失 (nats) / ln2。文字単位モデル同士の比較用。
  - PPL はコーパスとトークナイザが同じ条件でのみ比較できる (評価方法の調査メモは docs/evaluation.md)。
- 分類 (XOR) は正解率で測る。
- トークナイザは圧縮率 (トークン/文字) と往復一致率で測る。
- 分割は Step 3/5 と同じ流儀: 先頭 90% を学習、末尾 10% を検証に使う。

実行: python3 evaluate.py
結果は results.json にも書き出す。
"""
import json
import math
import subprocess
import sys
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "04_bpe_tokenizer"))
from tokenizer import BPETokenizer  # noqa: E402

# ---- 評価値 (合格ライン)。根拠は docs/evaluation.md ----
THRESHOLDS = {
    "xor_accuracy": 1.0,        # 全問正解が必須
    "bigram_ppl_max": 700.0,    # ベースライン (Step 5 の bigram 比較 629.0 を目安)
    "bigram_top1_min": 0.10,
    "bpe_tokens_per_char_max": 0.65,  # 検証データ実測 0.61 (学習データ内では 0.55) を目安
    "bpe_roundtrip": 1.0,       # 往復一致は完全でなければならない
}

results = {}


def judge(name, value, ok):
    results[name] = {"value": value, "pass": bool(ok)}
    return ok


def eval_xor():
    out = subprocess.run(
        [sys.executable, str(ROOT / "01_numpy_nn" / "train_xor.py")],
        capture_output=True, text=True, cwd=ROOT / "01_numpy_nn")
    ok_all = "XOR 全問正解: True" in out.stdout
    losses = [float(l.split("loss")[1]) for l in out.stdout.splitlines() if "loss" in l]
    acc = 1.0 if ok_all else 0.0
    judge("step1_xor_accuracy", acc, acc >= THRESHOLDS["xor_accuracy"])
    results["step1_xor_final_loss"] = {"value": losses[-1] if losses else None}
    return acc, (losses[-1] if losses else float("nan"))


def eval_bigram(train_text, val_text):
    chars = sorted(set(train_text + val_text))
    stoi = {c: i for i, c in enumerate(chars)}
    V = len(chars)
    N = np.ones((V, V))  # ラプラス平滑化 (+1)。Step 2 と同じ
    ids_tr = [stoi[c] for c in train_text]
    for a, b in zip(ids_tr, ids_tr[1:]):
        N[a, b] += 1
    P = N / N.sum(axis=1, keepdims=True)
    ids = [stoi[c] for c in val_text]
    nll, top1, top3 = 0.0, 0, 0
    for i in range(len(ids) - 1):
        row = P[ids[i]]
        nll += -math.log(row[ids[i + 1]])
        order = np.argsort(-row)
        if order[0] == ids[i + 1]:
            top1 += 1
        if ids[i + 1] in order[:3]:
            top3 += 1
    n = len(ids) - 1
    nll /= n
    ppl, bpc = math.exp(nll), nll / math.log(2)
    acc1, acc3 = top1 / n, top3 / n
    judge("step2_bigram_ppl", round(ppl, 1), ppl <= THRESHOLDS["bigram_ppl_max"])
    judge("step2_bigram_top1", round(acc1, 3), acc1 >= THRESHOLDS["bigram_top1_min"])
    results["step2_bigram_top3"] = {"value": round(acc3, 3)}
    results["step2_bigram_bpc"] = {"value": round(bpc, 3)}
    return ppl, acc1, acc3, bpc


def eval_bpe(full_text, val_text):
    # トークナイザの学習は教師なしのため、標準 practice どおり全コーパスで学習し、
    # 圧縮率は検証データで測る (Step 4 と同じ学習条件)
    tk = BPETokenizer()
    tk.train(full_text, num_merges=300)
    ids = tk.encode(val_text)
    tpc = len(ids) / len(val_text)
    back = tk.decode(ids)
    rt = 1.0 if back == val_text else 0.0
    judge("step4_bpe_tokens_per_char", round(tpc, 3), tpc <= THRESHOLDS["bpe_tokens_per_char_max"])
    judge("step4_bpe_roundtrip", rt, rt >= THRESHOLDS["bpe_roundtrip"])
    results["step4_bpe_vocab"] = {"value": len(tk.vocab)}
    return tpc, rt, len(tk.vocab)


def main():
    text = (ROOT / "data" / "corpus.txt").read_text(encoding="utf-8")
    cut = int(len(text) * 0.9)
    train_text, val_text = text[:cut], text[cut:]
    print(f"コーパス {len(text)} 文字 (学習 {len(train_text)} / 検証 {len(val_text)})\n")

    acc, loss = eval_xor()
    print(f"Step 1 XOR        : 正解率 {acc:.0%} (最終 loss {loss:.4f})")

    ppl, a1, a3, bpc = eval_bigram(train_text, val_text)
    print(f"Step 2 bigram     : PPL {ppl:.1f} / top-1 {a1:.1%} / top-3 {a3:.1%} / BPC {bpc:.2f}")

    tpc, rt, vocab = eval_bpe(text, val_text)
    print(f"Step 4 BPE        : {tpc:.2f} トークン/文字 / 往復一致 {rt:.0%} / 語彙 {vocab}")

    print("\nStep 3/5/6 は torch モデルのため、各 train.py の検証値と docs/evaluation.md の基準で判定する。")
    failed = [k for k, v in results.items() if v.get("pass") is False]
    print("\n判定:", "全て PASS" if not failed else f"FAIL あり: {failed}")
    (Path(__file__).parent / "results.json").write_text(
        json.dumps(results, ensure_ascii=False, indent=2), encoding="utf-8")
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
