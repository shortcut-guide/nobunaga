# security-doc — nobunaga セキュリティ設計書スキル

## リポジトリ前提（再調査しない）
- 対象は GitHub Pages の静的サイト `docs/mobile/` のみ。サーバ・DB・認証基盤なし。監査ログはサーバに残せないため「エラー詳細を出さない／秘密情報をブラウザに残さない」に読み替える。
- 設計書と実装は別PR。Issue へはコメントしない。作業・push は ubuntu1 `/mnt/ST3000/nobunaga`。

## 要否判断の手順と実績
- 必要ケース: 認証/認可・権限境界・外部連携/Webhook・秘密情報/トークン管理・入力検証・ファイルアップロード・データ保護/暗号化・監査ログ・レート制限の変更/新規追加を含む場合。
- 不要ケース: 表示文言・軽微なレイアウトのみで、信頼境界・権限・データ保護・外部通信に一切影響しない場合（理由を明記）。
- 実績: Issue #1「Web検索機能の追加（chat UI）」= **必要**（2026-12-26）。根拠は外部API連携の新規追加＋ユーザー入力の外部送信＋外部由来データの表示。正本 `docs/issue-1-web-search-security.md`（SEC-T01〜T10）。

## 設計手順（エラー処理ファースト）
1. 第1段階: 本件に即した脅威を S-xx で列挙する（汎用的な「なりすまし」等をそのまま写さない。認証が無ければ「認証なし」と実測で位置づける）。
2. 第2段階: 各脅威へ拒否/フェイルクローズ/マスキング策を確定し、可用性との矛盾（例: 危険URLは結果ごと捨てずリンクだけ落とす）を解消する。現行未実施のものは対策済みと書かず GATE 化する。
3. 第3段階: 全ガード通過後の成功ルートのみを書く。タスクは SEC-Txx（ID／脅威・保護対象・信頼境界／対象ファイル・1機能1ファイル／例外優先→成功／完了条件）。

## nobunaga chat UI のセキュリティ実測（Issue #1、2026-12-26）
- fetch 先は HTTPS 固定2ドメイン（api.duckduckgo.com／ja.wikipedia.org）。クエリは両経路とも `encodeURIComponent` 済み＝パラメータ注入不可。
- DOM 反映は全て `createElement`＋`textContent`、`docs/mobile/` 全体で `innerHTML` ゼロ。
- 出典リンク（chat.html 281行目付近）: `a.href = p.url` は API 応答の `AbstractURL`／`fullurl` を**無検証で代入**＝スキーム検証なしが最大の GAP（SEC-T04、GATE-S01）。`target=_blank rel=noopener` は済み。
- catch は経路別・空（詳細を出さない＝情報漏えいなし）。失敗と結果ゼロは区別されない（受容）。
- 未実施: クエリ長上限／外部送信の明示文言／in-flight ガード／AbortController タイムアウト（画面 GATE-01/02 と同一）／CSP。
- 同一オリジンの同居資産: GitHub PAT が `localStorage` の `nobunaga_pat` に保存される（本Issue範囲外）。検索の XSS は PAT 窃取に直結するため、XSS 封じ込めの保護対象に含める。検索リクエストへ PAT・履歴を送っていないことは実測済み。

## Archify ノウハウ
- 実行場所: Archify CLI は **このVM（hatch側）** に導入済みで、ubuntu1 には無い。ubuntu1 のリポジトリで作業する場合も JSON はローカルで finalize し、生成 HTML と JSON を ubuntu1 へ転送してからコミットする。
- CLI: `ARCHIFY_CHROME=/opt/meta-chromium/chrome node ~/workspace/myula-ai-store-work/archify-src/archify-main/archify/bin/archify.mjs finalize architecture <candidate>.json <output>.html --quality showcase --json`
- JSON スキーマ（architecture）: `schema_version:1`／`diagram_type:"architecture"`／`layout:{mode:"auto"}`／`meta{title,subtitle,output,quality_profile:"showcase"}`／`cards[{dot,title,items}]`／`components[{id,label,sublabel,type}]`／`connections[{from,to,label}]`。type は frontend／backend／external 等。拒否・ガードノードを components／connections の先に置き、許可ルートを後に接続する。
- 注意点: components の id は connections の from/to と完全一致させる。未知の type や必須キー欠落は validate で落ちるので、まず画面設計書の既存 JSON を雛形に差分を作るのが速い。
- browser-check は実行環境の Chrome WebGL ポリシー（"Hatch WebGL domain policy is required"）で fail することがある。validate／deliver／check が pass であれば成果物起因ではない既知パターンとして、理由を設計書に明記して進める（画面設計書と同一パターン）。セキュリティ図（2026-12-26）も validate／deliver／check pass＋browser-check 同一理由 fail で確定。
- よく出るエラー: validate の composition/desktop-readability fail（viewBox 幅＞1480px、長い sublabel で投影フォント＜6px）。修正は意味を保ったまま全ノードの sublabel を短縮すること（位置調整では直らない）。セキュリティ図の初回がこれに該当し、sublabel 短縮で pass した。
- 成果物配置: `docs/archify/issue-<n>-<slug>.archify.json` と同名 `.html`（security は slug に `security` を含める）。
- 導入経路の禁止事項: skills.sh／`npx skills add` 経由は禁止。Archify が無い環境では GitHub リポジトリの clone＋内容確認経由のみ可。
