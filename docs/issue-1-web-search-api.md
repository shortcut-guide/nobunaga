# API設計書 — Issue #1「Web検索機能の追加（chat UI）」

- 対象: `docs/mobile/chat.html` の Web検索（`webReply(query)`）が呼ぶ外部API連携
- 関連: 画面設計書 `docs/issue-1-web-search-screen.md`（画面設計PR #2、ブランチ `docs/issue-1-web-search-screen`）
- 図解: `docs/archify/issue-1-web-search-api.archify.json` → `issue-1-web-search-api.html`（Archify v3.3.5 finalize／showcase: validate／deliver／check／browser-check **全pass**・diagnostics 0件。browser-check は `ARCHIFY_CHROME` に Playwright Chromium 1228 を指定した場合のみ全pass。`/opt/meta-chromium/chrome` 指定時は Hatch WebGL ポリシーで fail＝成果物起因でない環境要因）

## 要否判断: **必要**

- 判断基準の「必要なケース」に直接該当する: 本変更は**外部API連携仕様そのもの**（DuckDuckGo Instant Answer API／Wikipedia API〈MediaWiki Action API〉の2経路新規連携、リクエストパラメータ・レスポンス項目の取り決め、失敗時の扱い）を含む。
- 「不要なケース」（画面の見た目・文言・CSSのみ／DB内部のみでAPI契約無変更）には該当しない。画面変更は画面設計書（PR #2）が担い、本書はAPI契約のみを担う。
- 自前サーバ／自前エンドポイントは**新設しない**。本書の「エンドポイント」は外部APIのエンドポイントと、ブラウザ内クライアント `webReply` の責務・正規化契約を指す（下記「全体像」）。
- 配置判断: 画面設計PR #2 とは別に本API設計専用PRとする。根拠＝混在禁止の対象は「設計 vs 実装」の分離であり、myula系プロジェクトの既存慣行でもAPI設計は専用PRで分離した実績がある（例: myula-studio Issue #82 のAPI設計専用PR）。画面PRとAPI PRは相互参照し、実装コードはどちらのPRにも含めない。
- 前提（実装済みの事実、本書はその設計記録）: 実装は main `bb0d8ab` で公開済み（Issue #1 は closed/completed）。`/grill-with-docs`・`/to-prd`・`/to-issues` 相当の検討結果は Issue #1 本文のタスクリスト・仕様メモとして確定済みであり、本書はそれと現行コード（`docs/mobile/chat.html` の `webReply`）の実測に基づく。grill/PRD/Issue分割の独立ファイルはリポジトリ内に存在しない（捏造しない）。

## 全体像（契約の要点）

| 項目 | 内容 |
|---|---|
| 呼び出し元 | GitHub Pages 上の `docs/mobile/chat.html`（ブラウザ、認証なし） |
| 自前エンドポイント | なし（サーバレス。ブラウザから外部APIへ直接 fetch） |
| 外部API 1 | DuckDuckGo Instant Answer: `GET https://api.duckduckgo.com/` |
| 外部API 2 | Wikipedia (MediaWiki Action API): `GET https://ja.wikipedia.org/w/api.php` |
| 認証 | 両経路とも APIキー不要。PAT・ログイン状態に依存しない |
| 呼び出し順 | DDG → Wikipedia の**直列**（経路ごとに try/catch を分離） |
| 正規化型 | 各結果を `{title, text, url, source}` に正規化して `parts[]` へ集約 |
| 表示上限 | 全体で最大3件（`parts.slice(0, 3)`）、本文は300文字で切り捨て |
| 永続化・送信範囲 | クエリはユーザ入力文そのままを両外部APIへ送信する。それ以外のデータ（学習テキスト・重み・PAT）は送信しない。検索履歴は保存しない |

---

## 第1段階: エラー・失敗・境界値の洗い出し（先に潰す）

| ID | 異常系 | 発生条件 |
|---|---|---|
| AE-01 | 空・空白クエリ | 入力欄が空／空白のみで送信 |
| AE-02 | 未エンコード／特殊文字クエリ | `&`・`#`・日本語・絵文字等を含む入力がURLを壊す |
| AE-03 | DDG 通信失敗 | オフライン／DNS／CORS失敗／タイムアウト相当のハング |
| AE-04 | DDG HTTPエラー・JSON不正 | 429（レート制限）／5xx／非JSON応答で `.json()` が throw |
| AE-05 | DDG 要約が空 | 日本語クエリでは `AbstractText` が空のことが多い（Issue #1 で実測済み） |
| AE-06 | Wikipedia 通信失敗 | オフライン／CORS失敗／ハング |
| AE-07 | Wikipedia HTTPエラー・JSON不正 | 429／5xx／非JSON応答、`query` フィールド欠落 |
| AE-08 | Wikipedia 抜粋なしページ | ヒットしても `extract` が空のページが混ざる |
| AE-09 | 全滅・結果ゼロ | 両経路失敗、または両経路とも有効な結果なし |
| AE-10 | レート制限（外部側） | 短時間の連続送信で外部APIが 429 等を返す |
| AE-11 | 二重実行・並行送信 | 検索中に再送信（送信ボタンの無効化なし） |
| AE-12 | タイムアウトなし | 両経路とも `fetch` にタイムアウト／AbortController なし。ハング時は「検索中…」が残る |
| AE-13 | 外部応答の悪性・崩れたテキスト | 結果テキストにHTML・スクリプト様文字列が含まれる |
| AE-14 | 長文・大量結果 | 抜粋が長い／ヒットが多い場合の描画・転送量の肥大 |
| AE-15 | 認証・権限エラー | 本連携に認証はない。PAT保存機能（GitHub Contents API）の成否・権限とは独立であることの確認 |
| AE-16 | クエリの外部送信（秘匿） | 検索語が DDG／Wikipedia のサーバへ送信される。センシティブな文を検索すると外部に渡る |
| AE-17 | 外部API仕様変更 | パラメータ・応答項目名の変更、経路廃止で結果が silently 空になる |

## 第2段階: エラー処理の確定（ガード・フォールバック・矛盾解消）

- AE-01: 呼び出し側 `send()` が `trim()` 後に空なら即 return し、`webReply` 自体を呼ばない。外部fetchは発生しない。
- AE-02: クエリは両経路とも `encodeURIComponent(query)` でエンコードしてからURLへ埋める。生文字列の連結はしない。
- AE-03／AE-04: DDG節は独立した `try/catch` で囲む。例外（通信失敗・HTTPエラーの非JSON・JSON不正）は全て「DDG結果なし」として握り、Wikipedia節へ進む。**明示的な `res.ok` チェックは現行コードにない**（ステータスコード別分岐はしない設計として確定。エラー応答がJSONで項目を欠く場合も AE-05 と同じ「追加しない」で吸収されるため矛盾しない）。
- AE-05: `AbstractText` が truthy のときだけ DDG 結果を `parts` へ追加する。空なら見出しだけの結果を作らない。
- AE-06／AE-07: Wikipedia節も独立した `try/catch` で囲む。例外時は「Wikipedia結果なし」とし、DDG分があればそれだけを表示する。`wiki.query.pages` が無ければ空配列として扱う。
- AE-08: `extract` があるページだけを候補化する（抜粋なしは表示しない）。
- AE-09: 集約後に `parts.length === 0` なら確定文言「検索結果が見つかりませんでした。言葉を変えて試してみてください。」を表示する。通信失敗と結果ゼロを**利用者向けには区別しない**（教材用途・復旧手段が「言い換えて再送信」で同一のため。矛盾ではなく意図的な統合として確定）。
- AE-10: リトライは**行わない**（自動再送なし）。429等は AE-04／AE-07 の経路別 catch で吸収され、他方の結果または AE-09 文言になる。再試行は利用者の再送信のみ。
- AE-11: 現行実装はガードなし（既知の受容事項 **GATE-API-01**）。二重送信しても吹き出しが並行して増えるだけで、状態破壊・二重課金・データ破損は起きない（書き込み系APIではないため冪等性の担保は不要と確定）。
- AE-12: 現行実装はタイムアウトなし（既知の受容事項 **GATE-API-02**）。将来対応する場合は AbortController＋10秒目安を API-T02／API-T03 の完了条件へ追加する。
- AE-13: 結果テキストは全て `textContent` で挿入しHTMLとして解釈させない。出典リンクのURLはAPI応答の `AbstractURL`／`fullurl` のみを使い、`target="_blank" rel="noopener"` を付ける。
- AE-14: Wikipedia側は `gsrlimit=3`＋`exsentences=3` で取得量を絞り、集約後の表示は最大3件・本文300文字切り捨て（＋「…」）。画像・全文は取得しない。
- AE-15: 検索経路は PAT を送らない・読まない。GitHub保存の 401/403/409 等は保存機能側の表示（`ghStatus`）でのみ扱い、検索へ波及させない。
- AE-16: ログ保存はしない（ブラウザ内のみ、サーバ送信は上記2経路へのクエリのみ）。検索語が外部サーバへ送信されることは画面側のトグル説明文言で利用者が判別できる範囲とし、追加の警告UIは置かない（教材用途として受容）。
- AE-17: 応答項目は正規化節でのみ参照し、項目欠落は「結果なし」側へ倒れる（fail-soft）。仕様変更の検知手段は持たないため、経路追加・差し替え時は API-T02／API-T03 の完了条件で再実測する（保守手順として確定）。

## 第3段階: 成功ルート（全ガード通過後のみ）

### 外部API 1: DuckDuckGo Instant Answer（要約）

- メソッド／パス: `GET https://api.duckduckgo.com/`
- リクエストパラメータ:

| 名前 | 値 | 意味 |
|---|---|---|
| `q` | `encodeURIComponent(query)` | 検索語（ユーザ入力そのまま） |
| `format` | `json` | JSON応答 |
| `no_html` | `1` | 要約文からHTMLを除く |
| `skip_disambig` | `1` | 曖昧さ回避ページをスキップ |

- レスポンスから使う項目: `Heading`（→title、無ければクエリ）／`AbstractText`（→text）／`AbstractURL`（→url）／`AbstractSource`（→source、無ければ `"DuckDuckGo"`）
- 正常系: HTTP 200＋JSON。`AbstractText` がある場合のみ先頭候補として `parts` へ1件追加する。

### 外部API 2: Wikipedia API（抜粋付き検索）

- メソッド／パス: `GET https://ja.wikipedia.org/w/api.php`
- リクエストパラメータ:

| 名前 | 値 | 意味 |
|---|---|---|
| `action` | `query` | クエリ系API |
| `generator` | `search` | 全文検索を生成器に使う |
| `gsrsearch` | `encodeURIComponent(query)` | 検索語 |
| `gsrnamespace` | `0` | 標準名前空間（記事）のみ |
| `gsrlimit` | `3` | 取得件数上限3 |
| `prop` | `extracts\|info` | 抜粋とページ情報 |
| `exintro` | （フラグ） | 導入部のみ |
| `explaintext` | （フラグ） | プレーンテキスト抜粋 |
| `exsentences` | `3` | 抜粋は3文まで |
| `inprop` | `url` | ページURLを含める |
| `format` | `json` | JSON応答 |
| `origin` | `*` | CORS許可（ブラウザ直呼び用） |

- レスポンスから使う項目: `query.pages`（オブジェクト）を `index` 昇順に並べ、各ページの `title`（→title）／`extract`（→text）／`fullurl`（→url）。`source` は固定で `"Wikipedia"`。
- 正常系: HTTP 200＋JSON。抜粋のあるページだけを `parts` へ追加する。

### 集約と表示（成功時の最終形）

1. 利用者がトグルONで送信 → `send()` の空ガード通過 → `webReply(query)` が「検索中…」吹き出しを出す。
2. DDG節 → Wikipedia節の順に直列取得し、結果を `{title, text, url, source}` へ正規化して集約する。
3. `parts` が1件以上あれば、先頭に見出し「Web検索の結果（学習モデルの生成ではありません）」を固定表示し、`parts.slice(0, 3)` を「タイトル（太字）／本文（最大300文字）／出典リンク」の形で描画する。0件なら AE-09 の確定文言に切り替える。
4. 吹き出しへ自動スクロールし、次の入力を受け付ける状態に戻る。

---

## タスク分割

### API-T01: 外部API連携の共通契約（正規化・集約・順序）
- エンドポイント・責務範囲: 自前エンドポイントなし。`webReply(query)` 全体の責務＝2経路の直列呼び出し、結果の正規化型 `{title, text, url, source}` への集約、表示上限（3件）の適用。
- 対象ファイル: `docs/mobile/chat.html`（1機能1ファイル＝Web検索連携は chat.html 内 `webReply` に閉じる。model.js・index.html へは入れない）
- 例外処理優先 → 成功ルート: 先に AE-01（空は呼び出し側で遮断）・AE-09（集約0件の確定文言）・AE-11（冪等性不要の確定、GATE-API-01）・AE-16（送信範囲はクエリのみ）を確定。その後に、DDG→Wikipedia の直列順と正規化・集約・`slice(0,3)` の成功ルートを定義する。
- 完了条件: 両経路の結果が同一の型で集約され、順序（DDG先頭→Wikipedia検索順）と上限3件が崩れない。片経路だけの結果でも表示できる。

### API-T02: DuckDuckGo Instant Answer クライアント
- エンドポイント・責務範囲: `GET https://api.duckduckgo.com/`（キー不要・CORS可）。要約最大1件の取得と正規化。
- 対象ファイル: `docs/mobile/chat.html`（`webReply` 内の DDG 節）
- 例外処理優先 → 成功ルート: 先に AE-02（encodeURIComponent）・AE-03／AE-04（独立 try/catch、`res.ok` チェックなし＝項目欠落は「追加しない」で吸収）・AE-05（`AbstractText` 空なら追加しない）・AE-10（リトライなし）・AE-12（タイムアウトなし、GATE-API-02）を確定。その後に、パラメータ4点（`q`／`format=json`／`no_html=1`／`skip_disambig=1`）と使用項目4点の成功ルートを定義する。
- 完了条件: 要約が返るクエリで DDG 結果が先頭に出る。日本語クエリで要約が空でもエラーにならず Wikipedia 結果のみが出る。通信を切っても全体が止まらない。

### API-T03: Wikipedia API クライアント
- エンドポイント・責務範囲: `GET https://ja.wikipedia.org/w/api.php`（キー不要・`origin=*` でCORS可）。抜粋付き検索結果最大3件の取得と正規化。
- 対象ファイル: `docs/mobile/chat.html`（`webReply` 内の Wikipedia 節）
- 例外処理優先 → 成功ルート: 先に AE-02（encodeURIComponent）・AE-06／AE-07（独立 try/catch、`query.pages` 欠落は空配列扱い）・AE-08（`extract` 空のページは除外）・AE-10（リトライなし）・AE-12（タイムアウトなし、GATE-API-02）を確定。その後に、パラメータ表（上記）と `index` 昇順ソートの成功ルートを定義する。
- 完了条件: 「人工知能」で実ヒット・抜粋・出典リンク（`fullurl`）が返る（Issue #1 で実測済み）。ヒットなし・抜粋なしでは候補が増えない。

### API-T04: エラー集約とフォールバック表示の契約
- エンドポイント・責務範囲: 両クライアントの失敗／空結果を単一の利用者向け結果へ集約する責務（吹き出しの最終状態の決定）。
- 対象ファイル: `docs/mobile/chat.html`（`webReply` の集約・終端節）
- 例外処理優先 → 成功ルート: 先に AE-09（失敗と結果ゼロを利用者向けに区別しない確定と文言）・AE-04／AE-07（片経路の失敗は他方の表示を妨げない）を確定。その後に、1件以上ある場合のみ描画節へ進む分岐を定義する。
- 完了条件: 存在しない語でも、通信を切った状態でも、「検索中…」のまま残らず確定文言に切り替わる。片経路失敗時は残った経路の結果だけが表示される。

### API-T05: 応答描画の安全性・出典契約
- エンドポイント・責務範囲: 正規化済み結果の描画規則（外部テキストの安全性、出典明示、生成文との区別）。
- 対象ファイル: `docs/mobile/chat.html`（`webReply` の描画節）
- 例外処理優先 → 成功ルート: 先に AE-13（全テキスト `textContent`、リンクは応答URLのみ＋`noopener`）・AE-14（本文300文字切り捨て）を確定。その後に、見出し「Web検索の結果（学習モデルの生成ではありません）」→各結果（タイトル／本文／「出典: ソース名」リンク）の描画順を定義する。
- 完了条件: 結果内のHTML文字列が文字としてそのまま表示される。出典リンクが全結果に付き、新規タブで開く。本文が300文字を超えると「…」で終わる。

### API-T06: 上限・パフォーマンス・拡張性
- エンドポイント・責務範囲: 取得量・表示量の上限と、経路追加時の拡張手順。
- 対象ファイル: `docs/mobile/chat.html`（`webReply` 全体）
- 例外処理優先 → 成功ルート: 先に AE-14（取得は `gsrlimit=3`／`exsentences=3`、表示は3件／300文字が上限）・AE-10（自動リトライで外部負荷を増やさない）を確定。その後に、取得は2経路直列（並列化しない＝順序と上限を単純に保つ）、画像・全文は取得しないこと、経路追加は「正規化して `parts` へ push する節」を足すだけでよい形を定義する。
- 完了条件: 何件ヒットしても転送・表示が上限内に収まる。経路を1つ追加しても集約・上限・文言の契約が変わらない。

### API-T07: 認証・秘匿・他機能との分離
- エンドポイント・責務範囲: Web検索経路と GitHub保存（Contents API＋PAT）・学習データ取得経路との独立性の保証。
- 対象ファイル: `docs/mobile/chat.html`（`webReply` と `ghPut`／`loadData` の境界）
- 例外処理優先 → 成功ルート: 先に AE-15（PAT未入力・保存失敗・GitHub API の 401/403/409 が検索へ波及しない）・AE-16（検索で外部へ送るのはクエリのみ。PAT・教科書・重みは送らない）を確定。その後に、検索は未学習・未ログインでも使えることを定義する。
- 完了条件: PAT未入力でも検索できる。保存に失敗しても検索結果の表示に影響しない。検索リクエストの送信先が DDG／Wikipedia の2ドメインのみであることをコードで確認できる。

## 観点チェック（5観点）

1. 堅牢性（最優先）: 第1・第2段階で AE-01〜AE-17 を先に確定。経路別 try/catch による部分失敗の吸収、fail-soft な項目欠落処理、未ガード2件（GATE-API-01 二重送信／GATE-API-02 タイムアウト）の受容明記。
2. わかりやすさ: 外部APIごとにパラメータ表と使用項目を明記し、正規化型 `{title, text, url, source}` で内部契約を1つに統一。
3. 変更のしやすさ: 応答項目の参照は正規化節のみ。経路追加・差し替えは API-T06 の手順で局所化。固定値（上限3件／300文字／文言）は本書に集約して明記。
4. API設計の自然さ: 外部APIは各公式の作法（MediaWiki Action API の `generator=search`＋`origin=*`、DDG の `format=json` 等）に従い、自前では REST エンドポイントを新設しない（サーバレス教材という性質に一致）。
5. パフォーマンス・拡張性: `gsrlimit=3`／`exsentences=3`／表示3件・300文字の二重上限、直列取得、画像なし、リトライなしで外部負荷と表示量を抑える。

## 未確定・ゲート

- GATE-API-01: 二重送信ガードなし（受容済み。将来ボタン無効化を行う場合は API-T01 の完了条件へ追加）
- GATE-API-02: fetch タイムアウトなし（受容済み。将来対応は AbortController＋10秒目安を API-T02／T03 へ追加）
- UNC-API-01: 公開済み GitHub Pages 上での最終目視（スマホ幅・実回線）は画面設計書側の UNC-01 と共通
