"""Phase 3: 日本語 Wikipedia (CC BY-SA) 記事本文を MediaWiki API で取得する。

- 取得経路: https://ja.wikipedia.org/w/api.php (action=query, prop=extracts, explaintext)
- 各記事を data/raw_phase3/wikipedia/wiki_<slug>.txt に保存し、台帳フラグメント
  data/raw_phase3/_ledger/wikipedia.jsonl を出力する
- 記事本文は後段 (build_phase3_corpus.py) でクリーニング・分割する
"""
import json
import time
import urllib.parse
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent  # data/
RAW = ROOT / "raw_phase3" / "wikipedia"
LEDGER = ROOT / "raw_phase3" / "_ledger"
RAW.mkdir(parents=True, exist_ok=True)
LEDGER.mkdir(parents=True, exist_ok=True)

API = "https://ja.wikipedia.org/w/api.php"
UA = {"User-Agent": "nobunaga-corpus/1.0 (educational OSS; corpus collection)"}

# (記事名, カテゴリ, slug)
ARTICLES = [
    # geo: 地理・歴史・社会
    ("日本", "geo", "japan"),
    ("日本の地理", "geo", "japan_geography"),
    ("東京都", "geo", "tokyo"),
    ("大阪府", "geo", "osaka"),
    ("北海道", "geo", "hokkaido"),
    ("京都府", "geo", "kyoto_pref"),
    ("沖縄県", "geo", "okinawa"),
    ("日本の歴史", "geo", "japan_history"),
    ("江戸時代", "geo", "edo"),
    ("明治維新", "geo", "meiji_ishin"),
    ("鎌倉時代", "geo", "kamakura"),
    ("戦国時代 (日本)", "geo", "sengoku"),
    ("平安時代", "geo", "heian"),
    ("太平洋戦争", "geo", "pacific_war"),
    ("日本の人口", "geo", "japan_population"),
    # explain: 科学・技術・説明
    ("人工知能", "explain", "ai"),
    ("機械学習", "explain", "machine_learning"),
    ("コンピュータ", "explain", "computer"),
    ("インターネット", "explain", "internet"),
    ("相対性理論", "explain", "relativity"),
    ("重力", "explain", "gravity"),
    ("原子", "explain", "atom"),
    ("デオキシリボ核酸", "explain", "dna"),
    ("ワクチン", "explain", "vaccine"),
    ("免疫系", "explain", "immune"),
    ("太陽系", "explain", "solar_system"),
    ("月", "explain", "moon"),
    # nature: 自然・動物・季節
    ("富士山", "nature", "fujisan"),
    ("日本の気候", "nature", "japan_climate"),
    ("台風", "nature", "typhoon"),
    ("地震", "nature", "earthquake"),
    ("桜", "nature", "sakura"),
    ("琵琶湖", "nature", "biwako"),
    ("瀬戸内海", "nature", "setonaikai"),
    ("ツル", "nature", "crane"),
    ("タヌキ", "nature", "tanuki"),
    ("クマ", "nature", "bear"),
]


def fetch(title: str) -> dict:
    q = urllib.parse.urlencode({
        "action": "query", "prop": "extracts", "explaintext": 1,
        "format": "json", "formatversion": 2, "titles": title,
        "redirects": 1,
    })
    req = urllib.request.Request(f"{API}?{q}", headers=UA)
    with urllib.request.urlopen(req, timeout=30) as r:
        d = json.load(r)
    return d["query"]["pages"][0]


def main():
    rows = []
    total = 0
    for title, cat, slug in ARTICLES:
        page = fetch(title)
        text = page.get("extract", "") or ""
        resolved = page.get("title", title)
        path = RAW / f"wiki_{slug}.txt"
        path.write_text(text, encoding="utf-8")
        total += len(text)
        rows.append({
            "file": path.name, "category": cat,
            "source": f"日本語 Wikipedia「{resolved}」",
            "license": "CC BY-SA 4.0",
            "url": f"https://ja.wikipedia.org/wiki/{urllib.parse.quote(resolved)}",
            "title": resolved, "chars": len(text),
            "note": "MediaWiki API (prop=extracts, explaintext) で本文取得。後段でクリーニング・分割",
        })
        print(f"{slug}: {resolved} {len(text):,} chars", flush=True)
        time.sleep(0.5)
    with open(LEDGER / "wikipedia.jsonl", "w", encoding="utf-8") as f:
        for row in rows:
            f.write(json.dumps(row, ensure_ascii=False) + "\n")
    print(f"TOTAL: {total:,} chars / {len(rows)} articles")


if __name__ == "__main__":
    main()
