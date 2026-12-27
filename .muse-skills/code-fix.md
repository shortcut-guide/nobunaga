# code-fix — nobunaga コードレビュー指摘修正スキル

## 前提確認（2026-12-26 実測）
- 実装用PR: #5 `feat/issue-1-web-search-tdd`（Web検索 TDDモジュール化）。設計PR群（#2〜#4）とは別ブランチで管理。
- コーディングレビュー結果HTMLは、ローカル正本・ubuntu1（/mnt/ST3000/nobunaga）の実装ブランチ双方で未検出。そのため指摘は、現在の実装コード・テスト・既存Skill（coding.md）を直接精査してタスク単位で再抽出した（CR-FIX-01〜07）。捏造したレビュー原文は使っていない。

## 修正タスク（/tdd: RED→GREEN→REFACTOR）
| ID | 対象 | 指摘 | 修正 |
|---|---|---|---|
| CR-FIX-01 | query.js | buildDdgUrl/buildWikiUrl が空・非文字列でも "null" 等でURL生成するガード漏れ | normalizeQuery 経由に統一し、無効クエリは null を返す |
| CR-FIX-02 | escape.js | truncateText の max=0/負数/NaN が想定外動作。サロゲートペア分断 | 有効な正数以外は 300 にフォールバック。末尾が上位サロゲートなら1文字戻す |
| CR-FIX-03 | ddg.js | 空白のみ AbstractText が結果化する | trim 後に空なら除外、本文は trim して格納 |
| CR-FIX-04 | wiki.js | title 欠落ページが "undefined" 表示になり得る | title のあるページだけを結果化 |
| CR-FIX-05 | search.js | DDG/Wikipedia 間で同一URLが重複表示される | URL（無ければ title+text）で重複排除してから上限3件 |
| CR-FIX-06 | search.js | fetch がハングすると検索中表示のまま固まる（タイムアウトなし） | 経路ごとに withTimeout（既定8000ms、`options.timeoutMs` で変更可、タイマは finally で解除） |
| CR-FIX-07 | search.js / chat.html | empty 状態の文言がなく、chat.html が notFound 文言を流用。webReply に例外ガードなし（モジュール読込失敗時に吹き出しが固まる） | MESSAGES.empty を追加し empty はその文言を返す。webReply を try/catch で包み failed 文言へ倒す |

## 学んだパターン
- 公開関数は「呼び出し側が正規化済みのはず」で済ませず、関数自身でもガードする（防御的境界）。特にURL構築・切り捨ての数値引数。
- Promise.race のタイムアウトはタイマ解除（finally で clearTimeout）までセット。解除しないと Node テスト/プロセス終了が遅延する。
- タイムアウトの RED は「永遠に解決しない Promise」で再現できるが、修正前はテストランナー自体がハングする。RED確認はプロセス kill で切り上げ、GREEN後に通常実行で証明する。
- 重複排除は上限件数の適用「前」に行う（後だと実質件数が減る）。
- 状態（empty/notFound/failed）ごとに専用文言を MESSAGES 正本に持たせ、画面側で流用・取り違えをしない。

## 検証手順
- `npm test`（node --test tests/web-search/*.test.js）: 修正前 20件全PASS＋新規7件が RED（CR-FIX-06はハングで確認）→ 修正後 **28件全PASS**
- 構文: `node --check docs/mobile/web-search/*.js` 全OK、chat.html インラインscript も node --check OK
- 型チェック/ビルド/リント: 本リポジトリは静的JSのみで、型定義・ビルド・リント設定は存在しない（package.json は test script のみ）。代替として node --check を全ファイルに実施。
