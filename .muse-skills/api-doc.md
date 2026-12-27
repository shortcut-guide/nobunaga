# api-doc — nobunaga API設計書スキル

## リポジトリ前提（再調査しない）
- サーバ・自前APIエンドポイント・DB・認証は**なし**。画面は GitHub Pages の静的サイトのみ（`docs/mobile/index.html`／`chat.html`／`model.js`）。
- API連携は全てブラウザから外部APIへ直接 fetch: Web検索（DuckDuckGo／Wikipedia、キー不要）、GitHub Contents API（PAT入力式、保存機能のみ）、学習データ取得（自リポジトリ／元リポジトリの raw／相対パス）。
- 設計書と実装は別PR。Issue へはコメントしない。API設計は画面設計と別PRにする（実績: Issue #1 画面設計PR #2／API設計PRは本スキルを含むPR）。
- 作業場所の実測（2026-12-26）: 指定パス `/mnt/ST3000/nobunaga` は**このVMには存在しない**（ubuntu1側の想定パス）。このVMでは `~/workspace/nobunaga`（web検索実装あり、main相当）と GitHub MCP 経由で作業した。ubuntu1 側で作業する場合は `/mnt/ST3000/nobunaga` が正本。

## 要否判断の実績
- Issue #1「Web検索機能の追加（chat UI）」= **必要**（2026-12-26）。理由: 外部API連携仕様そのもの（DDG Instant Answer／Wikipedia API の新規連携、パラメータ・応答項目・失敗時の扱い）が変更の中核。判断根拠と設計は `docs/issue-1-web-search-api.md`、タスク分割 API-T01〜API-T07。
- 不要の例: 画面の見た目・文言・CSSのみ／学習用 Python（01〜06）やデータファイルのみの変更で外部API契約に触れない場合（理由をPRに明記する）。

## 設計手順（エラー処理ファースト）
1. 異常系を AE-xx で列挙（空入力／未エンコード／経路別通信失敗／HTTPエラー・JSON不正／空結果／レート制限／二重実行／タイムアウトなし／悪性テキスト／長文・大量／認証分離／クエリ外部送信／外部仕様変更）。
2. 各 AE へガード・フォールバック・リトライ可否・秘匿を確定。現行コードにガードがないものは GATE-API-xx として受容を明記する（捏造しない）。**現行コードの実測ポイント: 経路別 try/catch はあるが `res.ok` チェック・タイムアウト・自動リトライはない。**
3. その後に成功ルート（パラメータ表＋使用応答項目＋正規化型）と API-T 分割（タスクID／エンドポイント・責務／対象ファイル／例外→成功／完了条件）。

## nobunaga Web検索APIの確定仕様（Issue #1、コード実測）
- 呼び出し: `docs/mobile/chat.html` の `webReply(query)`。DDG → Wikipedia の**直列**、経路ごとに try/catch 分離、片方の失敗で全体を止めない。
- DDG: `GET https://api.duckduckgo.com/?q=<encodeURIComponent>&format=json&no_html=1&skip_disambig=1`。使用項目 `Heading`／`AbstractText`／`AbstractURL`／`AbstractSource`。`AbstractText` が空（日本語で多い）なら追加しない。
- Wikipedia: `GET https://ja.wikipedia.org/w/api.php?action=query&generator=search&gsrsearch=<enc>&gsrnamespace=0&gsrlimit=3&prop=extracts|info&exintro&explaintext&exsentences=3&inprop=url&format=json&origin=*`。`query.pages` を `index` 昇順、`extract` のあるページのみ。使用項目 `title`／`extract`／`fullurl`。
- 正規化型: `{title, text, url, source}` を `parts[]` へ集約。表示は `parts.slice(0,3)`、本文300文字切り捨て、全テキスト `textContent`、出典リンク `target=_blank rel=noopener`。
- 結果0件の確定文言: 「検索結果が見つかりませんでした。言葉を変えて試してみてください。」（通信失敗と結果ゼロは利用者向けに区別しない）
- 秘匿: 検索で外部へ送るのはクエリのみ。PAT・教科書・重みは送らない。検索履歴は保存しない。自動リトライなし。
- 既知の未ガード（受容済み）: GATE-API-01 二重送信の無効化なし／GATE-API-02 fetch タイムアウトなし（将来は AbortController＋10秒目安）。

## Archify ノウハウ
- JSON スキーマ（architecture）: `schema_version:1`／`diagram_type:"architecture"`／`layout:{mode:"auto"}`／`meta{title,subtitle,output,quality_profile:"showcase"}`／`cards[{dot,title,items}]`／`components[{id,label,sublabel,type}]`／`connections[{from,to,label}]`。エラー／ガードノードを先に置き、成功エッジを後に接続する。
- CLI（このVMに導入済み、v3.3.5）: `ARCHIFY_CHROME=<chrome> node ~/workspace/myula-ai-store-work/archify-src/archify-main/archify/bin/archify.mjs finalize architecture <candidate.json> <output.html> --quality showcase --json`
- browser-check: `ARCHIFY_CHROME=/opt/meta-chromium/chrome` では Hatch WebGL ポリシーで fail（環境要因）。`ARCHIFY_CHROME=/home/hatch/.cache/ms-playwright/chromium-1228/chrome-linux64/chrome`（Playwright Chromium）を指定すると validate／deliver／check／browser-check **全pass**（Issue #1 API図で実測、diagnostics 0件）。
- 既知エラーと修正: 同じ出力先へ finalize を再実行すると delivery journal 競合（`delivery-journal-candidate-changed-during-inspection`）が出ることがある → **新しい作業フォルダ／新しい出力ファイル名で再実行**すると解消（Issue #1 API図で実測）。receipt類（*.finalize.json 等）はPRに含めない（成果物は candidate JSON と HTML のみ）。
- 更新通知: v3.4.0 への update_available が表示されるが、本工程では更新しない（現行 v3.3.5 で全pass）。

## Matt Pocock Skills 連携メモ
- `/grill-with-docs`・`/to-prd`・`/to-issues` 相当の検討結果は、nobunaga では Issue #1 本文のタスクリスト・仕様メモとして確定・記録されている（独立した PRD／Issue分割ファイルはリポジトリ内にない。2026-12-26 実測）。
- skills.sh（`npx skills add`）経由のスキル導入は**禁止**（ユーザー最優先ルール）。導入が必要な場合は clone／手作業コピー等の内容確認可能な経路のみ。
