# 出典台帳 (sources.md) — nobunaga 学習データ

計画書 `docs/japanese-corpus-plan.md` §3 の台帳。**この台帳に記録のないデータはコーパスに混ぜない。**
検証スクリプト `data/tools/clean_and_validate.py` が corpus_v2 の全ファイルと本台帳を照合し、未記録ファイルがあれば取り込みを停止する。

## 収集ルール

1. 使えるデータ源は次のみ: 自作・AI生成＋校正文／青空文庫 (パブリックドメイン)／日本語 Wikipedia (CC BY-SA)／官公庁オープンデータ (政府標準利用規約 2.0)／Tatoeba (CC BY)
2. 禁止: 新聞・ニュース記事、現代作家の書籍本文、ライセンス表記のない Web スクレイピング、SNS 投稿、個人情報を含むテキスト
3. 1文書 200〜2,000 文字を目安とし、ファイル名は `data/corpus_v2/<category>_NNN.txt` とする
4. 外部データは取得日・URL・ライセンス・加工内容を下表に必ず記録する。自作文は「自作 (AI生成＋校正)」と記録する
5. CC BY-SA データを再配布する場合は継承条件が付くため、該当ファイルを台帳で判別できるようにする

## Phase 1 台帳 (2026-12-28 収集)

| ファイル | データ源 | ライセンス | 取得日 | 加工内容 |
|---|---|---|---|---|
| explain_001.txt | 既存 `data/corpus.txt` (プロジェクト自作、Step 5 までの本体コーパス) | プロジェクト著作物 (MIT リポジトリ) | 2026-12-28 | そのまま統合 |
| explain_002.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| explain_003.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| explain_004.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| explain_005.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_001.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_002.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_003.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_004.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_005.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_006.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_007.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_008.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| story_001.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| story_002.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| story_003.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| story_004.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| story_005.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| story_006.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| story_007.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| geo_001.txt | 自作 (AI生成＋校正、一般知識を自分の言葉で記述) | 権利問題なし | 2026-12-28 | なし |
| geo_002.txt | 自作 (AI生成＋校正、一般知識を自分の言葉で記述) | 権利問題なし | 2026-12-28 | なし |
| geo_003.txt | 自作 (AI生成＋校正、一般知識を自分の言葉で記述) | 権利問題なし | 2026-12-28 | なし |
| geo_004.txt | 自作 (AI生成＋校正、一般知識を自分の言葉で記述) | 権利問題なし | 2026-12-28 | なし |
| geo_005.txt | 自作 (AI生成＋校正、一般知識を自分の言葉で記述) | 権利問題なし | 2026-12-28 | なし |
| geo_006.txt | 自作 (AI生成＋校正、一般知識を自分の言葉で記述) | 権利問題なし | 2026-12-28 | なし |
| nature_001.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| nature_002.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| nature_003.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| nature_004.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| nature_005.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| nature_006.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| conversation_001.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| conversation_002.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| conversation_003.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| conversation_004.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| conversation_005.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |

## データ源に関する判断記録 (Phase 1)

- 日本語 Wikipedia: 計画では「リード文中心に取得し出典記録」としていたが、Phase 1 では**本文コピーは使わず**、全カテゴリを自作 (AI生成＋校正) でまかなった。理由: 自作文で目標量 (3万〜5万文字) と配分を満たせたため、CC BY-SA の継承条件が付く外部本文を混ぜる必要がなかった。Wikipedia は Phase 2 で量が必要になった場合の候補として残す
- 青空文庫: **Phase 1 では未使用**。理由: 取得・旧字旧仮名の現代化クリーニングに工数がかかる一方、自作文で目標を満たせたため。古典テキストは Phase 2 以降で「古典カテゴリ分離」のうえ検討する
- Tatoeba: **Phase 1 では未使用**。会話カテゴリは自作会話文で満たした

## Phase 2 台帳 (2026-12-28 収集、Phase 1 の37文書に追加)

| ファイル | データ源 | ライセンス | 取得日 | 加工内容 |
|---|---|---|---|---|
| conversation_006.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| conversation_007.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| conversation_008.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| conversation_009.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| conversation_010.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| conversation_011.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| conversation_012.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| conversation_013.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| conversation_014.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| conversation_015.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| conversation_016.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| conversation_017.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| conversation_018.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| conversation_019.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| conversation_020.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| conversation_021.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| conversation_022.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| conversation_023.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| conversation_024.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_009.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_010.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_011.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_012.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_013.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_014.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_015.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_016.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_017.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_018.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_019.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_020.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_021.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_022.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_023.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_024.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_025.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_026.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_027.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_028.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_029.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_030.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_031.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_032.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_033.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_034.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_035.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_036.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_037.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_038.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_039.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_040.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| daily_041.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| explain_006.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| explain_007.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| explain_008.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| explain_009.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| explain_010.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| explain_011.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| explain_012.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| explain_013.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| explain_014.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| explain_015.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| explain_016.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| explain_017.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| explain_018.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| explain_019.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| explain_020.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| explain_021.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| explain_022.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| explain_023.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| explain_024.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| explain_025.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| explain_026.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| explain_027.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| explain_028.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| explain_029.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| explain_030.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| explain_031.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| explain_032.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| geo_007.txt | 自作 (AI生成＋校正、一般知識を自分の言葉で記述) | 権利問題なし | 2026-12-28 | なし |
| geo_008.txt | 自作 (AI生成＋校正、一般知識を自分の言葉で記述) | 権利問題なし | 2026-12-28 | なし |
| geo_009.txt | 自作 (AI生成＋校正、一般知識を自分の言葉で記述) | 権利問題なし | 2026-12-28 | なし |
| geo_010.txt | 自作 (AI生成＋校正、一般知識を自分の言葉で記述) | 権利問題なし | 2026-12-28 | なし |
| geo_011.txt | 自作 (AI生成＋校正、一般知識を自分の言葉で記述) | 権利問題なし | 2026-12-28 | なし |
| geo_012.txt | 自作 (AI生成＋校正、一般知識を自分の言葉で記述) | 権利問題なし | 2026-12-28 | なし |
| geo_013.txt | 自作 (AI生成＋校正、一般知識を自分の言葉で記述) | 権利問題なし | 2026-12-28 | なし |
| geo_014.txt | 自作 (AI生成＋校正、一般知識を自分の言葉で記述) | 権利問題なし | 2026-12-28 | なし |
| geo_015.txt | 自作 (AI生成＋校正、一般知識を自分の言葉で記述) | 権利問題なし | 2026-12-28 | なし |
| geo_016.txt | 自作 (AI生成＋校正、一般知識を自分の言葉で記述) | 権利問題なし | 2026-12-28 | なし |
| geo_017.txt | 自作 (AI生成＋校正、一般知識を自分の言葉で記述) | 権利問題なし | 2026-12-28 | なし |
| geo_018.txt | 自作 (AI生成＋校正、一般知識を自分の言葉で記述) | 権利問題なし | 2026-12-28 | なし |
| geo_019.txt | 自作 (AI生成＋校正、一般知識を自分の言葉で記述) | 権利問題なし | 2026-12-28 | なし |
| geo_020.txt | 自作 (AI生成＋校正、一般知識を自分の言葉で記述) | 権利問題なし | 2026-12-28 | なし |
| geo_021.txt | 自作 (AI生成＋校正、一般知識を自分の言葉で記述) | 権利問題なし | 2026-12-28 | なし |
| geo_022.txt | 自作 (AI生成＋校正、一般知識を自分の言葉で記述) | 権利問題なし | 2026-12-28 | なし |
| geo_023.txt | 自作 (AI生成＋校正、一般知識を自分の言葉で記述) | 権利問題なし | 2026-12-28 | なし |
| geo_024.txt | 自作 (AI生成＋校正、一般知識を自分の言葉で記述) | 権利問題なし | 2026-12-28 | なし |
| geo_025.txt | 自作 (AI生成＋校正、一般知識を自分の言葉で記述) | 権利問題なし | 2026-12-28 | なし |
| geo_026.txt | 自作 (AI生成＋校正、一般知識を自分の言葉で記述) | 権利問題なし | 2026-12-28 | なし |
| geo_027.txt | 自作 (AI生成＋校正、一般知識を自分の言葉で記述) | 権利問題なし | 2026-12-28 | なし |
| geo_028.txt | 自作 (AI生成＋校正、一般知識を自分の言葉で記述) | 権利問題なし | 2026-12-28 | なし |
| geo_029.txt | 自作 (AI生成＋校正、一般知識を自分の言葉で記述) | 権利問題なし | 2026-12-28 | なし |
| nature_007.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| nature_008.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| nature_009.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| nature_010.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| nature_011.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| nature_012.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| nature_013.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| nature_014.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| nature_015.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| nature_016.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| nature_017.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| nature_018.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| nature_019.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| nature_020.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| nature_021.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| nature_022.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| nature_023.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| nature_024.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| nature_025.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| nature_026.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| nature_027.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| nature_028.txt | 自作 (AI生成＋校正) | 権利問題なし | 2026-12-28 | なし |
| story_008.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| story_009.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| story_010.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| story_011.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| story_012.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| story_013.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| story_014.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| story_015.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| story_016.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| story_017.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| story_018.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| story_019.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| story_020.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| story_021.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| story_022.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| story_023.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| story_024.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| story_025.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| story_026.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| story_027.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| story_028.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| story_029.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| story_030.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| story_031.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| story_032.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| story_033.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| story_034.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| story_035.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |
| story_036.txt | 自作 (AI生成＋校正、オリジナル物語) | 権利問題なし | 2026-12-28 | なし |

## データ源に関する判断記録 (Phase 2)

- Phase 2 も外部本文 (Wikipedia／青空文庫／Tatoeba) は**未使用**。自作 (AI生成＋校正) のみで目標量 (10万文字超) とカテゴリ配分を満たせたため、CC BY-SA 継承条件や旧字旧仮名クリーニングの工数を発生させなかった。外部データは Phase 3 (100万文字級) で自作のみでは量が不足する場合の候補として残す


## Phase 3 台帳 (2026-12-28 収集)

Phase 3 では外部データを原典単位で取り込み、`data/tools/build_phase3_corpus.py` で段落単位に分割した。
下表の「分割文書」列に分割後の全ファイル名を列挙する (検証スクリプトの台帳照合用)。
Wikipedia は CC BY-SA のため、該当分割文書は再配布時に継承条件が付く。

| 原典 | データ源 | ライセンス | 取得元 | 分割文書数 | 文字数 | 加工内容 |
|---|---|---|---|---|---|---|
| 日本 | 日本語 Wikipedia「日本」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E6%97%A5%E6%9C%AC | 10 | 14,377 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 37,381 |
| 分割文書 (日本) | | | | geo_030.txt<br>geo_031.txt<br>geo_032.txt<br>geo_033.txt<br>geo_034.txt<br>geo_035.txt<br>geo_036.txt<br>geo_037.txt<br>geo_038.txt<br>geo_039.txt | | |
| 日本の地理 | 日本語 Wikipedia「日本の地理」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E6%97%A5%E6%9C%AC%E3%81%AE%E5%9C%B0%E7%90%86 | 10 | 14,827 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 16,922 |
| 分割文書 (日本の地理) | | | | geo_040.txt<br>geo_041.txt<br>geo_042.txt<br>geo_043.txt<br>geo_044.txt<br>geo_045.txt<br>geo_046.txt<br>geo_047.txt<br>geo_048.txt<br>geo_049.txt | | |
| 東京都 | 日本語 Wikipedia「東京都」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E6%9D%B1%E4%BA%AC%E9%83%BD | 10 | 14,530 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 33,942 |
| 分割文書 (東京都) | | | | geo_050.txt<br>geo_051.txt<br>geo_052.txt<br>geo_053.txt<br>geo_054.txt<br>geo_055.txt<br>geo_056.txt<br>geo_057.txt<br>geo_058.txt<br>geo_059.txt | | |
| 大阪府 | 日本語 Wikipedia「大阪府」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E5%A4%A7%E9%98%AA%E5%BA%9C | 11 | 14,861 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 24,424 |
| 分割文書 (大阪府) | | | | geo_060.txt<br>geo_061.txt<br>geo_062.txt<br>geo_063.txt<br>geo_064.txt<br>geo_065.txt<br>geo_066.txt<br>geo_067.txt<br>geo_068.txt<br>geo_069.txt<br>geo_070.txt | | |
| 北海道 | 日本語 Wikipedia「北海道」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E5%8C%97%E6%B5%B7%E9%81%93 | 12 | 14,714 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 31,807 |
| 分割文書 (北海道) | | | | geo_071.txt<br>geo_072.txt<br>geo_073.txt<br>geo_074.txt<br>geo_075.txt<br>geo_076.txt<br>geo_077.txt<br>geo_078.txt<br>geo_079.txt<br>geo_080.txt<br>geo_081.txt<br>geo_082.txt | | |
| 京都府 | 日本語 Wikipedia「京都府」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E4%BA%AC%E9%83%BD%E5%BA%9C | 10 | 14,444 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 15,608 |
| 分割文書 (京都府) | | | | geo_083.txt<br>geo_084.txt<br>geo_085.txt<br>geo_086.txt<br>geo_087.txt<br>geo_088.txt<br>geo_089.txt<br>geo_090.txt<br>geo_091.txt<br>geo_092.txt | | |
| 沖縄県 | 日本語 Wikipedia「沖縄県」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E6%B2%96%E7%B8%84%E7%9C%8C | 11 | 14,460 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 34,477 |
| 分割文書 (沖縄県) | | | | geo_093.txt<br>geo_094.txt<br>geo_095.txt<br>geo_096.txt<br>geo_097.txt<br>geo_098.txt<br>geo_099.txt<br>geo_100.txt<br>geo_101.txt<br>geo_102.txt<br>geo_103.txt | | |
| 日本の歴史 | 日本語 Wikipedia「日本の歴史」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E6%97%A5%E6%9C%AC%E3%81%AE%E6%AD%B4%E5%8F%B2 | 11 | 14,888 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 26,206 |
| 分割文書 (日本の歴史) | | | | geo_104.txt<br>geo_105.txt<br>geo_106.txt<br>geo_107.txt<br>geo_108.txt<br>geo_109.txt<br>geo_110.txt<br>geo_111.txt<br>geo_112.txt<br>geo_113.txt<br>geo_114.txt | | |
| 江戸時代 | 日本語 Wikipedia「江戸時代」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E6%B1%9F%E6%88%B8%E6%99%82%E4%BB%A3 | 11 | 14,257 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 28,237 |
| 分割文書 (江戸時代) | | | | geo_115.txt<br>geo_116.txt<br>geo_117.txt<br>geo_118.txt<br>geo_119.txt<br>geo_120.txt<br>geo_121.txt<br>geo_122.txt<br>geo_123.txt<br>geo_124.txt<br>geo_125.txt | | |
| 明治維新 | 日本語 Wikipedia「明治維新」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E6%98%8E%E6%B2%BB%E7%B6%AD%E6%96%B0 | 11 | 13,495 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 55,551 |
| 分割文書 (明治維新) | | | | geo_126.txt<br>geo_127.txt<br>geo_128.txt<br>geo_129.txt<br>geo_130.txt<br>geo_131.txt<br>geo_132.txt<br>geo_133.txt<br>geo_134.txt<br>geo_135.txt<br>geo_136.txt | | |
| 鎌倉時代 | 日本語 Wikipedia「鎌倉時代」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E9%8E%8C%E5%80%89%E6%99%82%E4%BB%A3 | 5 | 6,070 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 7,393 |
| 分割文書 (鎌倉時代) | | | | geo_137.txt<br>geo_138.txt<br>geo_139.txt<br>geo_140.txt<br>geo_141.txt | | |
| 戦国時代 (日本) | 日本語 Wikipedia「戦国時代 (日本)」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E6%88%A6%E5%9B%BD%E6%99%82%E4%BB%A3%20%28%E6%97%A5%E6%9C%AC%29 | 10 | 13,667 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 36,759 |
| 分割文書 (戦国時代 (日本)) | | | | geo_142.txt<br>geo_143.txt<br>geo_144.txt<br>geo_145.txt<br>geo_146.txt<br>geo_147.txt<br>geo_148.txt<br>geo_149.txt<br>geo_150.txt<br>geo_151.txt | | |
| 平安時代 | 日本語 Wikipedia「平安時代」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E5%B9%B3%E5%AE%89%E6%99%82%E4%BB%A3 | 12 | 14,168 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 22,482 |
| 分割文書 (平安時代) | | | | geo_152.txt<br>geo_153.txt<br>geo_154.txt<br>geo_155.txt<br>geo_156.txt<br>geo_157.txt<br>geo_158.txt<br>geo_159.txt<br>geo_160.txt<br>geo_161.txt<br>geo_162.txt<br>geo_163.txt | | |
| 太平洋戦争 | 日本語 Wikipedia「太平洋戦争」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E5%A4%AA%E5%B9%B3%E6%B4%8B%E6%88%A6%E4%BA%89 | 9 | 14,081 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 88,535 |
| 分割文書 (太平洋戦争) | | | | geo_164.txt<br>geo_165.txt<br>geo_166.txt<br>geo_167.txt<br>geo_168.txt<br>geo_169.txt<br>geo_170.txt<br>geo_171.txt<br>geo_172.txt | | |
| 日本の人口統計 | 日本語 Wikipedia「日本の人口統計」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E6%97%A5%E6%9C%AC%E3%81%AE%E4%BA%BA%E5%8F%A3%E7%B5%B1%E8%A8%88 | 5 | 6,967 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 7,839 |
| 分割文書 (日本の人口統計) | | | | geo_173.txt<br>geo_174.txt<br>geo_175.txt<br>geo_176.txt<br>geo_177.txt | | |
| 人工知能 | 日本語 Wikipedia「人工知能」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E4%BA%BA%E5%B7%A5%E7%9F%A5%E8%83%BD | 12 | 14,402 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 34,283 |
| 分割文書 (人工知能) | | | | explain_033.txt<br>explain_034.txt<br>explain_035.txt<br>explain_036.txt<br>explain_037.txt<br>explain_038.txt<br>explain_039.txt<br>explain_040.txt<br>explain_041.txt<br>explain_042.txt<br>explain_043.txt<br>explain_044.txt | | |
| 機械学習 | 日本語 Wikipedia「機械学習」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E6%A9%9F%E6%A2%B0%E5%AD%A6%E7%BF%92 | 11 | 14,216 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 15,333 |
| 分割文書 (機械学習) | | | | explain_045.txt<br>explain_046.txt<br>explain_047.txt<br>explain_048.txt<br>explain_049.txt<br>explain_050.txt<br>explain_051.txt<br>explain_052.txt<br>explain_053.txt<br>explain_054.txt<br>explain_055.txt | | |
| コンピュータ | 日本語 Wikipedia「コンピュータ」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E3%82%B3%E3%83%B3%E3%83%94%E3%83%A5%E3%83%BC%E3%82%BF | 8 | 10,625 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 19,253 |
| 分割文書 (コンピュータ) | | | | explain_056.txt<br>explain_057.txt<br>explain_058.txt<br>explain_059.txt<br>explain_060.txt<br>explain_061.txt<br>explain_062.txt<br>explain_063.txt | | |
| インターネット | 日本語 Wikipedia「インターネット」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E3%82%A4%E3%83%B3%E3%82%BF%E3%83%BC%E3%83%8D%E3%83%83%E3%83%88 | 7 | 10,974 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 11,566 |
| 分割文書 (インターネット) | | | | explain_064.txt<br>explain_065.txt<br>explain_066.txt<br>explain_067.txt<br>explain_068.txt<br>explain_069.txt<br>explain_070.txt | | |
| 相対性理論 | 日本語 Wikipedia「相対性理論」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E7%9B%B8%E5%AF%BE%E6%80%A7%E7%90%86%E8%AB%96 | 3 | 3,889 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 4,172 |
| 分割文書 (相対性理論) | | | | explain_071.txt<br>explain_072.txt<br>explain_073.txt | | |
| 重力 | 日本語 Wikipedia「重力」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E9%87%8D%E5%8A%9B | 4 | 5,251 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 5,715 |
| 分割文書 (重力) | | | | explain_074.txt<br>explain_075.txt<br>explain_076.txt<br>explain_077.txt | | |
| 原子 | 日本語 Wikipedia「原子」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E5%8E%9F%E5%AD%90 | 11 | 14,927 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 23,355 |
| 分割文書 (原子) | | | | explain_078.txt<br>explain_079.txt<br>explain_080.txt<br>explain_081.txt<br>explain_082.txt<br>explain_083.txt<br>explain_084.txt<br>explain_085.txt<br>explain_086.txt<br>explain_087.txt<br>explain_088.txt | | |
| デオキシリボ核酸 | 日本語 Wikipedia「デオキシリボ核酸」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E3%83%87%E3%82%AA%E3%82%AD%E3%82%B7%E3%83%AA%E3%83%9C%E6%A0%B8%E9%85%B8 | 10 | 14,228 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 26,194 |
| 分割文書 (デオキシリボ核酸) | | | | explain_089.txt<br>explain_090.txt<br>explain_091.txt<br>explain_092.txt<br>explain_093.txt<br>explain_094.txt<br>explain_095.txt<br>explain_096.txt<br>explain_097.txt<br>explain_098.txt | | |
| ワクチン | 日本語 Wikipedia「ワクチン」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E3%83%AF%E3%82%AF%E3%83%81%E3%83%B3 | 7 | 11,080 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 11,708 |
| 分割文書 (ワクチン) | | | | explain_099.txt<br>explain_100.txt<br>explain_101.txt<br>explain_102.txt<br>explain_103.txt<br>explain_104.txt<br>explain_105.txt | | |
| 免疫系 | 日本語 Wikipedia「免疫系」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E5%85%8D%E7%96%AB%E7%B3%BB | 10 | 14,884 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 19,105 |
| 分割文書 (免疫系) | | | | explain_106.txt<br>explain_107.txt<br>explain_108.txt<br>explain_109.txt<br>explain_110.txt<br>explain_111.txt<br>explain_112.txt<br>explain_113.txt<br>explain_114.txt<br>explain_115.txt | | |
| 太陽系 | 日本語 Wikipedia「太陽系」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E5%A4%AA%E9%99%BD%E7%B3%BB | 10 | 14,824 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 23,028 |
| 分割文書 (太陽系) | | | | explain_116.txt<br>explain_117.txt<br>explain_118.txt<br>explain_119.txt<br>explain_120.txt<br>explain_121.txt<br>explain_122.txt<br>explain_123.txt<br>explain_124.txt<br>explain_125.txt | | |
| 月 | 日本語 Wikipedia「月」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E6%9C%88 | 11 | 14,835 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 21,115 |
| 分割文書 (月) | | | | explain_126.txt<br>explain_127.txt<br>explain_128.txt<br>explain_129.txt<br>explain_130.txt<br>explain_131.txt<br>explain_132.txt<br>explain_133.txt<br>explain_134.txt<br>explain_135.txt<br>explain_136.txt | | |
| 富士山 | 日本語 Wikipedia「富士山」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E5%AF%8C%E5%A3%AB%E5%B1%B1 | 10 | 14,729 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 22,738 |
| 分割文書 (富士山) | | | | nature_029.txt<br>nature_030.txt<br>nature_031.txt<br>nature_032.txt<br>nature_033.txt<br>nature_034.txt<br>nature_035.txt<br>nature_036.txt<br>nature_037.txt<br>nature_038.txt | | |
| 日本の気候 | 日本語 Wikipedia「日本の気候」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E6%97%A5%E6%9C%AC%E3%81%AE%E6%B0%97%E5%80%99 | 10 | 14,813 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 24,790 |
| 分割文書 (日本の気候) | | | | nature_039.txt<br>nature_040.txt<br>nature_041.txt<br>nature_042.txt<br>nature_043.txt<br>nature_044.txt<br>nature_045.txt<br>nature_046.txt<br>nature_047.txt<br>nature_048.txt | | |
| 台風 | 日本語 Wikipedia「台風」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E5%8F%B0%E9%A2%A8 | 12 | 14,721 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 21,325 |
| 分割文書 (台風) | | | | nature_049.txt<br>nature_050.txt<br>nature_051.txt<br>nature_052.txt<br>nature_053.txt<br>nature_054.txt<br>nature_055.txt<br>nature_056.txt<br>nature_057.txt<br>nature_058.txt<br>nature_059.txt<br>nature_060.txt | | |
| 地震 | 日本語 Wikipedia「地震」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E5%9C%B0%E9%9C%87 | 12 | 14,458 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 37,592 |
| 分割文書 (地震) | | | | nature_061.txt<br>nature_062.txt<br>nature_063.txt<br>nature_064.txt<br>nature_065.txt<br>nature_066.txt<br>nature_067.txt<br>nature_068.txt<br>nature_069.txt<br>nature_070.txt<br>nature_071.txt<br>nature_072.txt | | |
| サクラ | 日本語 Wikipedia「サクラ」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E3%82%B5%E3%82%AF%E3%83%A9 | 12 | 14,686 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 30,025 |
| 分割文書 (サクラ) | | | | nature_073.txt<br>nature_074.txt<br>nature_075.txt<br>nature_076.txt<br>nature_077.txt<br>nature_078.txt<br>nature_079.txt<br>nature_080.txt<br>nature_081.txt<br>nature_082.txt<br>nature_083.txt<br>nature_084.txt | | |
| 琵琶湖 | 日本語 Wikipedia「琵琶湖」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E7%90%B5%E7%90%B6%E6%B9%96 | 11 | 14,612 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 40,397 |
| 分割文書 (琵琶湖) | | | | nature_085.txt<br>nature_086.txt<br>nature_087.txt<br>nature_088.txt<br>nature_089.txt<br>nature_090.txt<br>nature_091.txt<br>nature_092.txt<br>nature_093.txt<br>nature_094.txt<br>nature_095.txt | | |
| 瀬戸内海 | 日本語 Wikipedia「瀬戸内海」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E7%80%AC%E6%88%B8%E5%86%85%E6%B5%B7 | 9 | 14,858 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 17,969 |
| 分割文書 (瀬戸内海) | | | | nature_096.txt<br>nature_097.txt<br>nature_098.txt<br>nature_099.txt<br>nature_100.txt<br>nature_101.txt<br>nature_102.txt<br>nature_103.txt<br>nature_104.txt | | |
| ツル | 日本語 Wikipedia「ツル」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E3%83%84%E3%83%AB | 6 | 8,202 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 8,757 |
| 分割文書 (ツル) | | | | nature_105.txt<br>nature_106.txt<br>nature_107.txt<br>nature_108.txt<br>nature_109.txt<br>nature_110.txt | | |
| タヌキ | 日本語 Wikipedia「タヌキ」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E3%82%BF%E3%83%8C%E3%82%AD | 5 | 6,888 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 8,070 |
| 分割文書 (タヌキ) | | | | nature_111.txt<br>nature_112.txt<br>nature_113.txt<br>nature_114.txt<br>nature_115.txt | | |
| クマ | 日本語 Wikipedia「クマ」 | CC BY-SA 4.0 | https://ja.wikipedia.org/wiki/%E3%82%AF%E3%83%9E | 8 | 11,647 | Phase 3: ノイズ節除去＋見出し記号除去、採用上限 15000 字 (節境界)。原文字数 12,345 |
| 分割文書 (クマ) | | | | nature_116.txt<br>nature_117.txt<br>nature_118.txt<br>nature_119.txt<br>nature_120.txt<br>nature_121.txt<br>nature_122.txt<br>nature_123.txt | | |
| 夏目漱石 こころ | 青空文庫 夏目漱石「こころ」 | パブリックドメイン (著作権保護期間満了) | https://www.aozora.gr.jp/cards/000148/card773.html | 43 | 68,974 | Phase 3: 先頭・末尾メタ除去、ルビ・注記は検証工程で除去。表記区分: 新字新仮名。原文字数 188,792 |
| 分割文書 (夏目漱石 こころ) | | | | story_037.txt<br>story_038.txt<br>story_039.txt<br>story_040.txt<br>story_041.txt<br>story_042.txt<br>story_043.txt<br>story_044.txt<br>story_045.txt<br>story_046.txt<br>story_047.txt<br>story_048.txt<br>story_049.txt<br>story_050.txt<br>story_051.txt<br>story_052.txt<br>story_053.txt<br>story_054.txt<br>story_055.txt<br>story_056.txt<br>story_057.txt<br>story_058.txt<br>story_059.txt<br>story_060.txt<br>story_061.txt<br>story_062.txt<br>story_063.txt<br>story_064.txt<br>story_065.txt<br>story_066.txt<br>story_067.txt<br>story_068.txt<br>story_069.txt<br>story_070.txt<br>story_071.txt<br>story_072.txt<br>story_073.txt<br>story_074.txt<br>story_075.txt<br>story_076.txt<br>story_077.txt<br>story_078.txt<br>story_079.txt | | |
| 夏目漱石 坊っちゃん | 青空文庫 夏目漱石「坊っちゃん」 | パブリックドメイン (著作権保護期間満了) | https://www.aozora.gr.jp/cards/000148/card752.html | 39 | 64,782 | Phase 3: 先頭・末尾メタ除去、ルビ・注記は検証工程で除去。表記区分: 新字新仮名。原文字数 105,638 |
| 分割文書 (夏目漱石 坊っちゃん) | | | | story_080.txt<br>story_081.txt<br>story_082.txt<br>story_083.txt<br>story_084.txt<br>story_085.txt<br>story_086.txt<br>story_087.txt<br>story_088.txt<br>story_089.txt<br>story_090.txt<br>story_091.txt<br>story_092.txt<br>story_093.txt<br>story_094.txt<br>story_095.txt<br>story_096.txt<br>story_097.txt<br>story_098.txt<br>story_099.txt<br>story_100.txt<br>story_101.txt<br>story_102.txt<br>story_103.txt<br>story_104.txt<br>story_105.txt<br>story_106.txt<br>story_107.txt<br>story_108.txt<br>story_109.txt<br>story_110.txt<br>story_111.txt<br>story_112.txt<br>story_113.txt<br>story_114.txt<br>story_115.txt<br>story_116.txt<br>story_117.txt<br>story_118.txt | | |
| 宮沢賢治 銀河鉄道の夜 | 青空文庫 宮沢賢治「銀河鉄道の夜」 | パブリックドメイン (著作権保護期間満了) | https://www.aozora.gr.jp/cards/000081/card46322.html | 30 | 44,448 | Phase 3: 先頭・末尾メタ除去、ルビ・注記は検証工程で除去。表記区分: 旧字旧仮名。原文字数 45,688 |
| 分割文書 (宮沢賢治 銀河鉄道の夜) | | | | story_119.txt<br>story_120.txt<br>story_121.txt<br>story_122.txt<br>story_123.txt<br>story_124.txt<br>story_125.txt<br>story_126.txt<br>story_127.txt<br>story_128.txt<br>story_129.txt<br>story_130.txt<br>story_131.txt<br>story_132.txt<br>story_133.txt<br>story_134.txt<br>story_135.txt<br>story_136.txt<br>story_137.txt<br>story_138.txt<br>story_139.txt<br>story_140.txt<br>story_141.txt<br>story_142.txt<br>story_143.txt<br>story_144.txt<br>story_145.txt<br>story_146.txt<br>story_147.txt<br>story_148.txt | | |
| 宮沢賢治 注文の多い料理店 | 青空文庫 宮沢賢治「注文の多い料理店」 | パブリックドメイン (著作権保護期間満了) | https://www.aozora.gr.jp/cards/000081/card43754.html | 4 | 6,454 | Phase 3: 先頭・末尾メタ除去、ルビ・注記は検証工程で除去。表記区分: 新字新仮名。原文字数 7,180 |
| 分割文書 (宮沢賢治 注文の多い料理店) | | | | story_149.txt<br>story_150.txt<br>story_151.txt<br>story_152.txt | | |
| 宮沢賢治 セロ弾きのゴーシュ | 青空文庫 宮沢賢治「セロ弾きのゴーシュ」 | パブリックドメイン (著作権保護期間満了) | https://www.aozora.gr.jp/cards/000081/card470.html | 8 | 12,545 | Phase 3: 先頭・末尾メタ除去、ルビ・注記は検証工程で除去。表記区分: 新字新仮名。原文字数 13,232 |
| 分割文書 (宮沢賢治 セロ弾きのゴーシュ) | | | | story_153.txt<br>story_154.txt<br>story_155.txt<br>story_156.txt<br>story_157.txt<br>story_158.txt<br>story_159.txt<br>story_160.txt | | |
| 宮沢賢治 風の又三郎 | 青空文庫 宮沢賢治「風の又三郎」 | パブリックドメイン (著作権保護期間満了) | https://www.aozora.gr.jp/cards/000081/card462.html | 24 | 32,007 | Phase 3: 先頭・末尾メタ除去、ルビ・注記は検証工程で除去。表記区分: 新字新仮名。原文字数 33,106 |
| 分割文書 (宮沢賢治 風の又三郎) | | | | story_161.txt<br>story_162.txt<br>story_163.txt<br>story_164.txt<br>story_165.txt<br>story_166.txt<br>story_167.txt<br>story_168.txt<br>story_169.txt<br>story_170.txt<br>story_171.txt<br>story_172.txt<br>story_173.txt<br>story_174.txt<br>story_175.txt<br>story_176.txt<br>story_177.txt<br>story_178.txt<br>story_179.txt<br>story_180.txt<br>story_181.txt<br>story_183.txt<br>story_184.txt | | |
| 宮沢賢治 どんぐりと山猫 | 青空文庫 宮沢賢治「どんぐりと山猫」 | パブリックドメイン (著作権保護期間満了) | https://www.aozora.gr.jp/cards/000081/card1925.html | 4 | 6,663 | Phase 3: 先頭・末尾メタ除去、ルビ・注記は検証工程で除去。表記区分: 新字新仮名。原文字数 7,293 |
| 分割文書 (宮沢賢治 どんぐりと山猫) | | | | story_185.txt<br>story_186.txt<br>story_187.txt<br>story_188.txt | | |
| 宮沢賢治 オツベルと象 | 青空文庫 宮沢賢治「オツベルと象」 | パブリックドメイン (著作権保護期間満了) | https://www.aozora.gr.jp/cards/000081/card466.html | 5 | 6,326 | Phase 3: 先頭・末尾メタ除去、ルビ・注記は検証工程で除去。表記区分: 新字新仮名。原文字数 6,991 |
| 分割文書 (宮沢賢治 オツベルと象) | | | | story_189.txt<br>story_190.txt<br>story_191.txt<br>story_192.txt<br>story_193.txt | | |
| 芥川龍之介 羅生門 | 青空文庫 芥川龍之介「羅生門」 | パブリックドメイン (著作権保護期間満了) | https://www.aozora.gr.jp/cards/000879/card128.html | 5 | 7,503 | Phase 3: 先頭・末尾メタ除去、ルビ・注記は検証工程で除去。表記区分: 旧字旧仮名。原文字数 8,244 |
| 分割文書 (芥川龍之介 羅生門) | | | | story_194.txt<br>story_195.txt<br>story_196.txt<br>story_197.txt<br>story_198.txt | | |
| 芥川龍之介 鼻 | 青空文庫 芥川龍之介「鼻」 | パブリックドメイン (著作権保護期間満了) | https://www.aozora.gr.jp/cards/000879/card42.html | 4 | 6,582 | Phase 3: 先頭・末尾メタ除去、ルビ・注記は検証工程で除去。表記区分: 新字新仮名。原文字数 7,253 |
| 分割文書 (芥川龍之介 鼻) | | | | story_199.txt<br>story_200.txt<br>story_201.txt<br>story_202.txt | | |
| 芥川龍之介 蜘蛛の糸 | 青空文庫 芥川龍之介「蜘蛛の糸」 | パブリックドメイン (著作権保護期間満了) | https://www.aozora.gr.jp/cards/000879/card92.html | 4 | 3,709 | Phase 3: 先頭・末尾メタ除去、ルビ・注記は検証工程で除去。表記区分: 新字新仮名。原文字数 4,346 |
| 分割文書 (芥川龍之介 蜘蛛の糸) | | | | story_203.txt<br>story_204.txt<br>story_205.txt<br>story_206.txt | | |
| 芥川龍之介 杜子春 | 青空文庫 芥川龍之介「杜子春」 | パブリックドメイン (著作権保護期間満了) | https://www.aozora.gr.jp/cards/000879/card43015.html | 8 | 10,682 | Phase 3: 先頭・末尾メタ除去、ルビ・注記は検証工程で除去。表記区分: 新字新仮名。原文字数 11,366 |
| 分割文書 (芥川龍之介 杜子春) | | | | story_207.txt<br>story_208.txt<br>story_209.txt<br>story_210.txt<br>story_211.txt<br>story_212.txt<br>story_213.txt<br>story_214.txt | | |
| 芥川龍之介 河童 | 青空文庫 芥川龍之介「河童」 | パブリックドメイン (著作権保護期間満了) | https://www.aozora.gr.jp/cards/000879/card69.html | 37 | 42,294 | Phase 3: 先頭・末尾メタ除去、ルビ・注記は検証工程で除去。表記区分: 新字新仮名。原文字数 43,559 |
| 分割文書 (芥川龍之介 河童) | | | | story_215.txt<br>story_216.txt<br>story_217.txt<br>story_218.txt<br>story_219.txt<br>story_220.txt<br>story_221.txt<br>story_222.txt<br>story_223.txt<br>story_224.txt<br>story_225.txt<br>story_226.txt<br>story_227.txt<br>story_228.txt<br>story_229.txt<br>story_230.txt<br>story_231.txt<br>story_232.txt<br>story_233.txt<br>story_234.txt<br>story_235.txt<br>story_236.txt<br>story_237.txt<br>story_238.txt<br>story_239.txt<br>story_240.txt<br>story_241.txt<br>story_242.txt<br>story_243.txt<br>story_244.txt<br>story_245.txt<br>story_246.txt<br>story_247.txt<br>story_248.txt<br>story_249.txt<br>story_250.txt<br>story_251.txt | | |
| 太宰治 走れメロス | 青空文庫 太宰治「走れメロス」 | パブリックドメイン (著作権保護期間満了) | https://www.aozora.gr.jp/cards/000035/card1567.html | 6 | 10,351 | Phase 3: 先頭・末尾メタ除去、ルビ・注記は検証工程で除去。表記区分: 新字新仮名。原文字数 10,978 |
| 分割文書 (太宰治 走れメロス) | | | | story_252.txt<br>story_253.txt<br>story_254.txt<br>story_255.txt<br>story_256.txt<br>story_257.txt | | |
| 太宰治 人間失格 | 青空文庫 太宰治「人間失格」 | パブリックドメイン (著作権保護期間満了) | https://www.aozora.gr.jp/cards/000035/card301.html | 38 | 57,805 | Phase 3: 先頭・末尾メタ除去、ルビ・注記は検証工程で除去。表記区分: 新字新仮名。原文字数 77,634 |
| 分割文書 (太宰治 人間失格) | | | | story_258.txt<br>story_259.txt<br>story_260.txt<br>story_261.txt<br>story_262.txt<br>story_263.txt<br>story_264.txt<br>story_265.txt<br>story_266.txt<br>story_267.txt<br>story_268.txt<br>story_269.txt<br>story_270.txt<br>story_271.txt<br>story_272.txt<br>story_273.txt<br>story_274.txt<br>story_275.txt<br>story_276.txt<br>story_277.txt<br>story_278.txt<br>story_279.txt<br>story_280.txt<br>story_281.txt<br>story_282.txt<br>story_283.txt<br>story_284.txt<br>story_285.txt<br>story_286.txt<br>story_287.txt<br>story_288.txt<br>story_289.txt<br>story_290.txt<br>story_291.txt<br>story_292.txt<br>story_293.txt<br>story_294.txt<br>story_295.txt | | |
| 通勤の朝と帰り道 | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,539 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (通勤の朝と帰り道) | | | | daily_042.txt | | |
| 手作りカレーの夕食 | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,520 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (手作りカレーの夕食) | | | | daily_043.txt | | |
| 商店街での買い物 | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,510 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (商店街での買い物) | | | | daily_044.txt | | |
| 日曜日の洗濯 | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,471 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (日曜日の洗濯) | | | | daily_045.txt | | |
| 休日の掃除 | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,479 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (休日の掃除) | | | | daily_046.txt | | |
| 風邪で病院へ | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,450 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (風邪で病院へ) | | | | daily_047.txt | | |
| 美容院で髪を切る | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,505 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (美容院で髪を切る) | | | | daily_048.txt | | |
| 引っ越し準備の始まり | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,465 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (引っ越し準備の始まり) | | | | daily_049.txt | | |
| 雨の日の過ごし方 | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,437 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (雨の日の過ごし方) | | | | daily_050.txt | | |
| 家計の見直しと節約 | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,429 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (家計の見直しと節約) | | | | daily_051.txt | | |
| 図書館での午後 | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,420 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (図書館での午後) | | | | daily_052.txt | | |
| 夕方の散歩 | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,427 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (夕方の散歩) | | | | daily_053.txt | | |
| 猫のムギとの暮らし | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,398 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (猫のムギとの暮らし) | | | | daily_054.txt | | |
| ベランダの家庭菜園 | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,427 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (ベランダの家庭菜園) | | | | daily_055.txt | | |
| 子どもの授業参観 | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,391 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (子どもの授業参観) | | | | daily_056.txt | | |
| 実家への電話 | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,396 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (実家への電話) | | | | daily_057.txt | | |
| 予定のない休日 | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,411 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (予定のない休日) | | | | daily_058.txt | | |
| 電車遅延の朝 | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,506 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (電車遅延の朝) | | | | daily_059.txt | | |
| 季節の衣替え | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,460 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (季節の衣替え) | | | | daily_060.txt | | |
| 近所付き合い | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,434 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (近所付き合い) | | | | daily_061.txt | | |
| 病院の受付 | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,384 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (病院の受付) | | | | conversation_025.txt | | |
| 美容院 | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,303 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (美容院) | | | | conversation_026.txt | | |
| 駅の窓口 | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,319 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (駅の窓口) | | | | conversation_027.txt | | |
| 郵便局 | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,382 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (郵便局) | | | | conversation_028.txt | | |
| レストラン | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,346 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (レストラン) | | | | conversation_029.txt | | |
| ホテルのチェックイン | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,402 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (ホテルのチェックイン) | | | | conversation_030.txt | | |
| 携帯電話ショップ | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,355 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (携帯電話ショップ) | | | | conversation_031.txt | | |
| 旅行の相談 | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,334 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (旅行の相談) | | | | conversation_032.txt | | |
| 友人との待ち合わせ | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,301 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (友人との待ち合わせ) | | | | conversation_033.txt | | |
| 家族の夕食 | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,321 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (家族の夕食) | | | | conversation_034.txt | | |
| 職場の昼休み | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,312 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (職場の昼休み) | | | | conversation_035.txt | | |
| 学校の先生と生徒 | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,311 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (学校の先生と生徒) | | | | conversation_036.txt | | |
| 引っ越しの挨拶 | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,329 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (引っ越しの挨拶) | | | | conversation_037.txt | | |
| 薬局での相談 | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,327 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (薬局での相談) | | | | conversation_038.txt | | |
| 図書館のカウンター | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,339 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (図書館のカウンター) | | | | conversation_039.txt | | |
| タクシー | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,306 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (タクシー) | | | | conversation_040.txt | | |
| 市場の買い物 | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,319 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (市場の買い物) | | | | conversation_041.txt | | |
| 電話での予約 | 自作 (AI生成＋校正) | 権利問題なし |  | 1 | 1,358 | Phase 3: 自作補完 (AI生成＋校正)、分割のみ |
| 分割文書 (電話での予約) | | | | conversation_042.txt | | |

※ story_182.txt は検証で近似重複 (風の又三郎の反復歌節、story_161.txt と Jaccard 0.92) のため削除した (2026-12-28)。
