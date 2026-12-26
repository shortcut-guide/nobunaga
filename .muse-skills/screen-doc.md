# screen-doc — nobunaga 画面設計書スキル

## リポジトリ前提（再調査しない）
- 画面は GitHub Pages の静的サイトのみ: `docs/mobile/index.html`（学習デモ）／`docs/mobile/chat.html`（チャット）／共有 `docs/mobile/model.js`。サーバ・DB・認証なし。
- 実装の正本は ubuntu1 の `/mnt/ST3000/nobunaga`（このVMの `~/workspace/nobunaga` は古いスナップショット）。作業・push は ubuntu1 側で行う。
- 設計書と実装は別PR。Issue へはコメントしない。

## 要否判断の実績
- Issue #1「Web検索機能の追加（chat UI）」= **必要**（2026-12-26）。トグル追加・結果吹き出し・文言・送信分岐はいずれも画面変更。判断根拠と設計は `docs/issue-1-web-search-screen.md`。
- 純粋な学習コード（01〜06 の Python）・データファイル差し替え・README のみの変更は画面変更なし＝不要（理由をPRに明記する）。

## 設計手順（エラー処理ファースト）
1. 異常系を E-xx で列挙（空入力／通信失敗／片経路失敗／結果ゼロ／二重送信／タイムアウト／外部テキストの安全性／長文・大量／遷移中断／生成文との混同／権限なし確認）。
2. 各 E へガード・フォールバック・復旧文言を確定し、現行コードにガードがないものは GATE として受容を明記する（捏造しない）。
3. その後に成功ルートと SCR-T 分割（タスクID／目的・影響範囲／対象ファイル／例外→成功／完了条件）。

## nobunaga chat UI の確定仕様（Issue #1）
- 検索経路は2つともキー不要・CORS可・ブラウザ直呼び: DuckDuckGo Instant Answer（要約のみ、日本語では空が多い）→ Wikipedia API（ja、`gsrlimit=3`、`origin=*`）の直列。
- 経路ごとに try/catch を分離し片方の失敗で全体を止めない。結果ゼロの確定文言は「検索結果が見つかりませんでした。言葉を変えて試してみてください。」。
- 結果は生成文と混同させない見出し「Web検索の結果（学習モデルの生成ではありません）」を固定表示。表示上限は最大3件・本文300文字、全テキスト `textContent`、出典リンクは `target=_blank rel=noopener`。
- クエリは入力文そのまま（書き換え・履歴送信なし）。検索は未学習でも使える（生成側の未学習ガードを検索に適用しない）。
- 既知の未ガード（受容済み）: 送信ボタンの二重送信無効化なし／fetch タイムアウトなし。

## Archify ノウハウ
- JSON スキーマ（architecture）: `schema_version:1`／`diagram_type:"architecture"`／`layout:{mode:"auto"}`／`meta{title,subtitle,output,quality_profile:"showcase"}`／`cards[{dot,title,items}]`／`components[{id,label,sublabel,type}]`／`connections[{from,to,label}]`。エラー／ガードノードを先に置き、成功エッジを後に接続する。
- CLI（このVMに導入済み）: `ARCHIFY_CHROME=/opt/meta-chromium/chrome node ~/workspace/myula-ai-store-work/archify-src/archify-main/archify/bin/archify.mjs finalize architecture candidate.json <output>.html --quality showcase --json`
- browser-check は実行環境の Chrome WebGL ポリシー（"Hatch WebGL domain policy is required"）で fail することがある。validate／deliver／check が pass であれば成果物起因ではない既知パターンとして、理由を設計書に明記して進める。
- 成果物配置: `docs/archify/issue-<n>-<slug>.archify.json` と同名 `.html`。
