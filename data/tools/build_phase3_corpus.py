"""Phase 3: raw_phase3 の外部データ＋自作補完を corpus_v2 文書へ変換する。

処理:
  1. 青空文庫: 先頭メタ (題名・著者・記号説明ブロック) と末尾メタ (「底本：」以降) を除去
  2. Wikipedia: ノイズ節 (脚注/参考文献/関連項目/外部リンク/出典 等) を節単位で除去し、
     見出し記号を外す。記事ごとに採用上限 (文字数) を適用 (節境界で切る)
  3. 自作補完 (raw_phase3/self_daily, self_conversation): そのまま文書として取り込む
  4. 全て段落単位で MAX_DOC 文字以内に分割し、既存連番の続きで corpus_v2/ へ書き出す
  5. 台帳フラグメント (data/phase3_ledger_rows.json) を出力。sources.md への追記は別途行う

使い方:
  python3 build_phase3_corpus.py [--wiki-cap 15000] [--aozora-cap 0] [--dry-run]
  cap=0 は上限なし
"""
import argparse
import json
import re
from pathlib import Path

DATA = Path(__file__).resolve().parent.parent  # data/
RAW = DATA / "raw_phase3"
CORPUS = DATA / "corpus_v2"
MAX_DOC = 1800

WIKI_NOISE_SECTIONS = ("脚注", "参考文献", "関連項目", "外部リンク", "出典", "注釈",
                       "参考文献・出典", "ギャラリー", "年表", "受賞歴", "作品リスト")


def split_docs(text: str, max_chars: int = MAX_DOC) -> list:
    """段落を単位に max_chars 以内の文書へ分割する。長い段落は文末で分割。"""
    paras = [p.strip() for p in re.split(r"\n\s*\n", text) if p.strip()]
    # 章番号・見出しだけの短い段落 (<50字) は次の段落の先頭に結合する
    # (独立文書にすると複数作品間で完全一致し、重複判定に触れるため)
    merged_paras = []
    pending = ""
    for para in paras:
        if len(para) < 50:
            pending = (pending + "\n" + para) if pending else para
            continue
        merged_paras.append((pending + "\n" + para) if pending else para)
        pending = ""
    if pending:
        if merged_paras:
            merged_paras[-1] += "\n" + pending
        else:
            merged_paras.append(pending)
    paras = merged_paras
    docs, cur = [], ""
    for p in paras:
        if len(p) > max_chars:
            if cur:
                docs.append(cur); cur = ""
            # 長い段落は文単位で詰める
            sents = re.findall(r"[^。！？]*[。！？]", p) or [p]
            buf = ""
            for s in sents:
                if len(buf) + len(s) > max_chars and buf:
                    docs.append(buf); buf = ""
                buf += s
            if buf:
                docs.append(buf)
            continue
        if len(cur) + len(p) + 1 > max_chars and cur:
            docs.append(cur); cur = ""
        cur = (cur + "\n" + p) if cur else p
    if cur:
        docs.append(cur)
    return [d.strip() + "\n" for d in docs if d.strip()]


def clean_aozora(text: str) -> str:
    lines = text.split("\n")
    # 末尾メタ: 「底本：」行以降を除去
    for i, ln in enumerate(lines):
        if ln.startswith("底本：") or ln.startswith("底本:"):
            lines = lines[:i]
            break
    text = "\n".join(lines)
    # 先頭メタ: 記号説明ブロック (--- 区切り) と、それより前の題名・著者行を除去
    m = re.search(r"-{10,}\n【テキスト中に現れる記号について】.*?\n-{10,}\n", text, re.S)
    if m:
        text = text[m.end():]
    else:
        # 記号説明が無い作品は先頭の題名・著者 2 行のみ落とす
        ls = text.split("\n")
        text = "\n".join(ls[2:]) if len(ls) > 2 else text
    return text.strip() + "\n"


def clean_wikipedia(text: str, cap: int) -> str:
    # 節分割: 見出し行 (== 見出し ==) で切る
    parts = re.split(r"\n(?=={2,3}[^=]+={2,3}\s*$)", "\n" + text, flags=re.M)
    kept = []
    for part in parts:
        hm = re.match(r"={2,3}\s*(.+?)\s*={2,3}", part.strip())
        heading = hm.group(1).strip() if hm else ""
        if any(heading.startswith(n) or heading == n for n in WIKI_NOISE_SECTIONS):
            continue
        part = re.sub(r"^={2,3}\s*(.+?)\s*={2,3}\s*$", r"\1", part, flags=re.M)
        kept.append(part)
    text = "\n".join(kept)
    if cap and len(text) > cap:
        # 節境界 (空行) で切る
        cut = text.rfind("\n\n", 0, cap)
        text = text[:cut] if cut > cap * 0.5 else text[:cap]
    return text.strip() + "\n"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--wiki-cap", type=int, default=15000)
    ap.add_argument("--aozora-cap", type=int, default=0, help="作品ごとの上限 (0=なし)")
    ap.add_argument("--dry-run", action="store_true")
    args = ap.parse_args()

    # 既存連番の続きを数える
    counters = {}
    for f in CORPUS.glob("*.txt"):
        cat = f.name.split("_")[0]
        n = int(f.stem.split("_")[1])
        counters[cat] = max(counters.get(cat, 0), n)

    ledger_rows = []
    stats = {}

    def emit(category: str, text: str, row_base: dict):
        docs = split_docs(text)
        names = []
        for d in docs:
            counters[category] = counters.get(category, 0) + 1
            name = f"{category}_{counters[category]:03d}.txt"
            if not args.dry_run:
                (CORPUS / name).write_text(d, encoding="utf-8")
            names.append(name)
            stats[category] = stats.get(category, 0) + len(d.rstrip("\n"))
        row = dict(row_base)
        row["files"] = names
        row["docs"] = len(names)
        row["chars"] = sum(len(d.rstrip("\n")) for d in docs)
        ledger_rows.append(row)
        return names

    # Wikipedia
    wiki_ledger = [json.loads(l) for l in (RAW / "_ledger" / "wikipedia.jsonl").read_text(encoding="utf-8").splitlines() if l.strip()]
    for row in wiki_ledger:
        raw = (RAW / "wikipedia" / row["file"]).read_text(encoding="utf-8")
        cleaned = clean_wikipedia(raw, args.wiki_cap)
        emit(row["category"], cleaned, {
            "source": row["source"], "license": row["license"], "url": row["url"],
            "title": row["title"],
            "note": f"Phase 3: ノイズ節除去＋見出し記号除去、採用上限 {args.wiki_cap} 字 (節境界)。原文字数 {row['chars']:,}"})

    # 青空文庫
    aozora_ledger = [json.loads(l) for l in (RAW / "_ledger" / "aozora.jsonl").read_text(encoding="utf-8").splitlines() if l.strip()]
    for row in aozora_ledger:
        raw = (RAW / "aozora" / row["file"]).read_text(encoding="utf-8")
        cleaned = clean_aozora(raw)
        if args.aozora_cap and len(cleaned) > args.aozora_cap:
            cut = cleaned.rfind("\n\n", 0, args.aozora_cap)
            cleaned = cleaned[:cut] if cut > args.aozora_cap * 0.5 else cleaned[:args.aozora_cap]
        emit("story", cleaned, {
            "source": row["source"], "license": row["license"], "url": row["url"],
            "title": row["title"],
            "note": f"Phase 3: 先頭・末尾メタ除去、ルビ・注記は検証工程で除去。表記区分: {row.get('kana','不明')}。原文字数 {row['chars']:,}"})

    # 自作補完
    for sub, ledger_name in (("self_daily", "self_daily.jsonl"), ("self_conversation", "self_conversation.jsonl")):
        lp = RAW / "_ledger" / ledger_name
        if not lp.exists():
            print(f"WARN: {ledger_name} が未到着のためスキップ")
            continue
        for line in lp.read_text(encoding="utf-8").splitlines():
            if not line.strip():
                continue
            row = json.loads(line)
            raw = (RAW / sub / row["file"]).read_text(encoding="utf-8")
            emit(row["category"], raw, {
                "source": row["source"], "license": row["license"], "url": "",
                "title": row.get("title", ""),
                "note": "Phase 3: 自作補完 (AI生成＋校正)、分割のみ"})

    (DATA / "phase3_ledger_rows.json").write_text(
        json.dumps(ledger_rows, ensure_ascii=False, indent=2), encoding="utf-8")
    total_new = sum(r["chars"] for r in ledger_rows)
    print(f"新規文書: {sum(r['docs'] for r in ledger_rows)} 件 / {total_new:,} 文字")
    for cat, n in sorted(stats.items()):
        print(f"  {cat}: +{n:,}")
    print(f"台帳行: {len(ledger_rows)} 件 -> data/phase3_ledger_rows.json")


if __name__ == "__main__":
    main()
