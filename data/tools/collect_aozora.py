"""Phase 3: 青空文庫 (パブリックドメイン) 公式テキストファイルを取得する。

- 経路: www.aozora.gr.jp の作家別作品リスト -> 作品カード -> テキストファイル (zip)
- zip 内の Shift_JIS テキストを UTF-8 に変換し data/raw_phase3/aozora/ に保存
- 記号説明・底本情報等の除去は後段 (build_phase3_corpus.py) で行い、台帳に記録する
- 対象は全て著作権保護期間満了 (著者死後70年超) の作品
"""
import io
import json
import re
import time
import urllib.request
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent  # data/
RAW = ROOT / "raw_phase3" / "aozora"
LEDGER = ROOT / "raw_phase3" / "_ledger"
RAW.mkdir(parents=True, exist_ok=True)
LEDGER.mkdir(parents=True, exist_ok=True)
UA = {"User-Agent": "nobunaga-corpus/1.0 (educational OSS; corpus collection)"}
BASE = "https://www.aozora.gr.jp"

# (著者ID, 著者名, [(作品名, slug)])
WORKS = [
    ("000148", "夏目漱石", [("こころ", "kokoro"), ("坊っちゃん", "botchan")]),
    ("000081", "宮沢賢治", [("銀河鉄道の夜", "ginga"), ("注文の多い料理店", "chumon"),
                            ("セロ弾きのゴーシュ", "gorsch"), ("風の又三郎", "matasaburo"),
                            ("どんぐりと山猫", "donguri"), ("オツベルと象", "otsuberu")]),
    ("000879", "芥川龍之介", [("羅生門", "rashomon"), ("鼻", "hana"),
                              ("蜘蛛の糸", "kumonoito"), ("杜子春", "toshishun"),
                              ("河童", "kappa")]),
    ("000035", "太宰治", [("走れメロス", "meros"), ("人間失格", "ningen")]),
]


def fetch(url: str) -> bytes:
    req = urllib.request.Request(url, headers=UA)
    return urllib.request.urlopen(req, timeout=30).read()


def find_card(author_id: str, title: str) -> str:
    html = fetch(f"{BASE}/index_pages/person{int(author_id)}.html").decode("utf-8", "replace")
    links = re.findall(r'href="(\.\./cards/' + author_id + r'/card\d+\.html)"[^>]*>([^<]+)</a>', html)
    for href, name in links:
        if name.strip() == title:
            return BASE + "/" + href.replace("../", "")
    raise RuntimeError(f"card not found: {title}")


def main():
    rows = []
    total = 0
    for author_id, author, works in WORKS:
        for title, slug in works:
            card_url = find_card(author_id, title)
            card = fetch(card_url).decode("utf-8", "replace")
            kana = "新字新仮名" if "新字新仮名" in card else ("旧字旧仮名" if "旧字旧仮名" in card else "不明")
            zips = re.findall(r'href="(\./files/[^"]*_ruby_[^"]*\.zip)"', card)
            if not zips:
                zips = re.findall(r'href="(\./files/[^"]*\.zip)"', card)
            zip_url = BASE + f"/cards/{author_id}/" + zips[0].replace("./", "")
            zdata = fetch(zip_url)
            with zipfile.ZipFile(io.BytesIO(zdata)) as z:
                names = [n for n in z.namelist() if n.endswith(".txt")]
                raw = z.read(names[0])
            text = raw.decode("cp932")
            path = RAW / f"aozora_{slug}.txt"
            path.write_text(text, encoding="utf-8")
            total += len(text)
            rows.append({
                "file": path.name, "category": "story",
                "source": f"青空文庫 {author}「{title}」",
                "license": "パブリックドメイン (著作権保護期間満了)",
                "url": card_url, "title": f"{author} {title}",
                "chars": len(text), "kana": kana,
                "note": f"公式テキストファイル (zip, Shift_JIS) を取得し UTF-8 変換。表記区分: {kana}。記号説明・底本情報の除去とルビ除去は後段で実施",
            })
            print(f"{slug}: {author} {title} [{kana}] {len(text):,} chars", flush=True)
            time.sleep(0.5)
    with open(LEDGER / "aozora.jsonl", "w", encoding="utf-8") as f:
        for row in rows:
            f.write(json.dumps(row, ensure_ascii=False) + "\n")
    print(f"TOTAL: {total:,} chars / {len(rows)} works")


if __name__ == "__main__":
    main()
