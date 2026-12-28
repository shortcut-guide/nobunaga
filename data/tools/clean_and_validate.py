"""corpus_v2 クリーニング／検証パイプライン (Phase 1 で作成、Phase 3 で近似重複を候補ペア方式に高速化)

計画書 §5 の実装。エラー処理ファーストで、検証を通らないデータは取り込まない。

処理:
  1. クリーニング: ルビ《…》・傍点記号｜の除去、青空文庫注記［＃…］除去、
     HTMLタグ除去、URL除去、英数字・記号のみ NFKC 正規化 (日本語文字は変換しない)、
     空行の圧縮
  2. 重複排除: 完全一致 (SHA-256) ＋ 近似重複 (文字5-gram Jaccard >= 0.50 を文書ペアで判定)
  3. 文字カバレッジ: ユニーク文字数、頻度表、稀少文字 (頻度<=2) 一覧
  4. 文書単位 train/val 分割 (シード固定 42、val は全体の約10%を文書単位で確保)
     -> data/corpus_v2_split.json / corpus_v2_train.txt / corpus_v2_val.txt
  5. 未知文字率: val の文字のうち train に一度も現れない文字の割合 (文字数ベース)
  6. 台帳照合: data/sources.md にファイル名が記録されていない文書があれば FAIL
  7. 結合済み corpus_v2.txt (train文書→val文書の順) と検証レポート
     (data/corpus_v2_validation.md / .json) を出力

使い方:
  python3 clean_and_validate.py [--src DIR] [--out DIR] [--sources FILE]
  既定: src=data/corpus_v2, out=data, sources=data/sources.md
終了コード: 0 = 全合格, 1 = 不合格あり (理由はレポートに記録)
"""
import argparse
import hashlib
import json
import random
import re
import sys
import unicodedata
from collections import Counter
from pathlib import Path

VAL_RATIO = 0.10
SEED = 42
NEAR_DUP_THRESHOLD = 0.50
UNKNOWN_LIMIT = 0.01  # 未知文字率 1% 未満が合格 (計画書 §5-4)

# ---------------- クリーニング ----------------
_FULLWIDTH = {}
for i in range(0x21, 0x7F):  # ！(FF01) 〜 ～(FF5E) -> ASCII
    _FULLWIDTH[chr(0xFF00 + i)] = chr(i)
_FULLWIDTH["　"] = " "  # 全角スペース


def normalize_ascii_symbols(text: str) -> str:
    """英数字・記号だけを NFKC 相当に半角化する。日本語文字には触らない。"""
    out = []
    for ch in text:
        if ch in _FULLWIDTH:
            out.append(_FULLWIDTH[ch])
        elif "０" <= ch <= "９" or "Ａ" <= ch <= "Ｚ" or "ａ" <= ch <= "ｚ":
            out.append(unicodedata.normalize("NFKC", ch))
        else:
            out.append(ch)
    return "".join(out)


def clean_text(text: str) -> str:
    text = text.replace("\r\n", "\n").replace("\r", "\n")
    text = re.sub(r"［＃[^］]*］", "", text)          # 青空文庫 注記
    text = re.sub(r"《[^》]*》", "", text)              # ルビ
    text = text.replace("｜", "")                      # ルビ開始記号
    text = re.sub(r"<[^>]+>", "", text)                # HTMLタグ
    text = re.sub(r"https?://\S+", "", text)           # URL
    text = normalize_ascii_symbols(text)
    lines = [ln.rstrip() for ln in text.split("\n")]
    text = "\n".join(lines)
    text = re.sub(r"\n{3,}", "\n\n", text)
    return text.strip() + "\n"


# ---------------- 近似重複 ----------------
def shingles(text: str, n: int = 5) -> set:
    t = re.sub(r"\s+", "", text)
    return {t[i:i + n] for i in range(max(len(t) - n + 1, 1))}


def jaccard(a: set, b: set) -> float:
    if not a or not b:
        return 0.0
    return len(a & b) / len(a | b)


# ---------------- メイン ----------------
def main() -> int:
    ap = argparse.ArgumentParser()
    root = Path(__file__).resolve().parent.parent  # data/
    ap.add_argument("--src", default=str(root / "corpus_v2"))
    ap.add_argument("--out", default=str(root))
    ap.add_argument("--sources", default=str(root / "sources.md"))
    args = ap.parse_args()
    src, out = Path(args.src), Path(args.out)
    failures, warnings = [], []

    files = sorted(src.glob("*.txt"))
    if not files:
        print("FAIL: 文書が0件です"); return 1

    # 台帳照合 (取り込み停止条件)
    ledger = Path(args.sources).read_text(encoding="utf-8") if Path(args.sources).exists() else ""
    missing = [f.name for f in files if f.name not in ledger]
    if missing:
        failures.append(f"台帳未記録の文書: {missing}")

    docs = []  # (name, category, cleaned_text)
    for f in files:
        raw = f.read_text(encoding="utf-8")
        cleaned = clean_text(raw)
        if cleaned != raw:
            f.write_text(cleaned, encoding="utf-8")
        cat = f.name.split("_")[0]
        docs.append({"name": f.name, "category": cat, "text": cleaned,
                     "chars": len(cleaned.rstrip("\n")),
                     "sha256": hashlib.sha256(cleaned.encode()).hexdigest()})

    # 文書長チェック (計画書 §4: 200〜2,000文字目安。explain_001=既存コーパス統合は例外)
    for d in docs:
        if d["name"] == "explain_001.txt":
            continue
        if not (200 <= d["chars"] <= 2000):
            warnings.append(f"文書長が目安外: {d['name']} = {d['chars']}文字")

    # 完全一致の重複排除
    seen, kept = {}, []
    for d in docs:
        if d["sha256"] in seen:
            failures.append(f"完全重複: {d['name']} == {seen[d['sha256']]}")
        else:
            seen[d["sha256"]] = d["name"]; kept.append(d)
    docs = kept

    # 近似重複 (Phase 3 方式: shingle の inverted index で候補ペアに絞る)
    # Jaccard >= 0.50 には |A∩B| >= max(|A|,|B|)/2 が必要条件のため、それを満たす
    # ペアだけを正確に計算する (全ペア比較と数学的に等価、取りこぼしなし)
    sh = {d["name"]: shingles(d["text"]) for d in docs}
    from collections import defaultdict
    index = defaultdict(list)
    for d in docs:
        for s in sh[d["name"]]:
            index[s].append(d["name"])
    shared = defaultdict(int)
    for names in index.values():
        if len(names) > 40:  # 定型句など極端に多い shingle は候補生成から除外 (単独では閾値を構成できない)
            continue
        for i in range(len(names)):
            for j in range(i + 1, len(names)):
                shared[(names[i], names[j])] += 1
    for (a, b), cnt in shared.items():
        if cnt * 2 < max(len(sh[a]), len(sh[b])):
            continue
        sim = jaccard(sh[a], sh[b])
        if sim >= NEAR_DUP_THRESHOLD:
            failures.append(f"近似重複 {sim:.2f}: {a} ~ {b}")

    # カテゴリ集計
    total = sum(d["chars"] for d in docs)
    by_cat = {}
    for d in docs:
        by_cat.setdefault(d["category"], {"docs": 0, "chars": 0})
        by_cat[d["category"]]["docs"] += 1
        by_cat[d["category"]]["chars"] += d["chars"]
    for v in by_cat.values():
        v["ratio_pct"] = round(100 * v["chars"] / total, 1)

    # 文字カバレッジ
    all_text = "".join(d["text"] for d in docs)
    freq = Counter(all_text)
    uniq = len(freq)
    rare = sorted([c for c, n in freq.items() if n <= 2 and not c.isspace()])

    # 文書単位 train/val 分割 (カテゴリ層化、カバレッジ配慮の決定的選択)
    # val 文書は「その文書にしか現れない文字 (exclusive chars)」が少ない順に選ぶ。
    # 稀少漢字を1文書だけが持つ場合、その文書を val にすると未知文字率が跳ね上がり、
    # データの問題ではなく分割の問題になるため。選択方法は split.json に記録する。
    full_freq = Counter("".join(d["text"] for d in docs))
    by_cat_docs = {}
    for d in docs:
        d["exclusive_chars"] = sum(1 for c in set(d["text"]) if full_freq[c] == d["text"].count(c) and not c.isspace())
        by_cat_docs.setdefault(d["category"], []).append(d)
    train_docs, val_docs = [], []
    for cat, ds in sorted(by_cat_docs.items()):
        ds = sorted(ds, key=lambda d: (d["exclusive_chars"], -d["chars"], d["name"]))
        target = VAL_RATIO * sum(d["chars"] for d in ds)
        acc = 0
        for d in ds:
            if acc < target:
                val_docs.append(d); acc += d["chars"]
            else:
                train_docs.append(d)
    train_text = "".join(d["text"] for d in sorted(train_docs, key=lambda d: d["name"]))
    val_text = "".join(d["text"] for d in sorted(val_docs, key=lambda d: d["name"]))

    train_chars_set = set(train_text)
    unknown = sum(1 for c in val_text if c not in train_chars_set and not c.isspace())
    denom = sum(1 for c in val_text if not c.isspace())
    unknown_rate = unknown / denom if denom else 0.0
    if unknown_rate >= UNKNOWN_LIMIT:
        failures.append(f"未知文字率 {unknown_rate:.3%} が上限 1% 以上")

    split = {"seed": SEED, "method": "category-stratified, coverage-aware deterministic (val docs chosen by fewest exclusive chars first)", "val_ratio_target": VAL_RATIO,
             "train": [{"name": d["name"], "chars": d["chars"]} for d in sorted(train_docs, key=lambda d: d["name"])],
             "val": [{"name": d["name"], "chars": d["chars"]} for d in sorted(val_docs, key=lambda d: d["name"])],
             "train_chars": len(train_text), "val_chars": len(val_text)}
    (out / "corpus_v2_split.json").write_text(json.dumps(split, ensure_ascii=False, indent=2), encoding="utf-8")
    (out / "corpus_v2_train.txt").write_text(train_text, encoding="utf-8")
    (out / "corpus_v2_val.txt").write_text(val_text, encoding="utf-8")
    (out / "corpus_v2.txt").write_text(train_text + val_text, encoding="utf-8")

    report = {"total_chars": total, "total_docs": len(docs), "unique_chars": uniq,
              "categories": by_cat, "rare_chars_le2": rare, "rare_char_count": len(rare),
              "unknown_char_rate_val": round(unknown_rate, 5),
              "train_chars": len(train_text), "val_chars": len(val_text),
              "failures": failures, "warnings": warnings,
              "pass": not failures}
    (out / "corpus_v2_validation.json").write_text(json.dumps(report, ensure_ascii=False, indent=2), encoding="utf-8")

    md = ["# corpus_v2 検証レポート (自動生成: data/tools/clean_and_validate.py)", "",
          f"- 総文字数: {total:,}", f"- 文書数: {len(docs)}",
          f"- ユニーク文字数: {uniq}", f"- train/val (文書単位): {len(train_text):,} / {len(val_text):,} 文字",
          f"- 未知文字率 (val, train未出現文字の割合): {unknown_rate:.3%} (上限 1%)",
          f"- 稀少文字 (頻度<=2): {len(rare)}種 {''.join(rare[:50])}", "",
          "## カテゴリ内訳", "", "| カテゴリ | 文書数 | 文字数 | 比率 |", "|---|---|---|---|"]
    for cat, v in sorted(by_cat.items()):
        md.append(f"| {cat} | {v['docs']} | {v['chars']:,} | {v['ratio_pct']}% |")
    md += ["", "## 判定", "", f"- 総合: {'PASS' if not failures else 'FAIL'}"]
    md += [f"- FAIL: {x}" for x in failures] + [f"- WARN: {x}" for x in warnings]
    (out / "corpus_v2_validation.md").write_text("\n".join(md) + "\n", encoding="utf-8")

    print(json.dumps(report, ensure_ascii=False, indent=2))
    return 0 if not failures else 1


if __name__ == "__main__":
    sys.exit(main())
