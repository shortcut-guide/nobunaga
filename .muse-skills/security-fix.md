# security-fix — nobunaga セキュリティ設計レビュー指摘修正スキル

## 前提確認の実測（2026-12-26、Issue #1 Web検索）
- 設計書PR: #2（Open、ブランチ `docs/issue-1-web-search-screen`、head `be6f269d42e4f79d98d9c78f3c02359c278c90ac`、base main `bb0d8ab`、変更13ファイル）
- 同ブランチ・同リポジトリ内に **セキュリティ設計書は未存在**: `SEC-T` コード検索 0件、`security-fix` 0件、`.muse-skills/security-doc.md`／`security-review.md` なし、security用Archifyなし
- **セキュリティレビュー指摘も未存在**。よって本工程は「修正対象なし＝修正不要」と判断し、捏造した指摘で設計書を書き換えない（実施ルール3）。報告: `docs/issue-1-web-search-security-fix.html`
- 実測手順: GitHub MCP `pull_request_read`（get／get_files／list_commits）＋ `search_code`（`SEC-T security`、`security-fix`）。ubuntu1 `/mnt/ST3000/nobunaga` のチェックアウトでも同じ観点で確認できる。push前に最新headを再実測し、他工程のファイルを上書き・削除しない（自分のファイルのみ追加）

## 再開条件（指摘が揃った時点で実施）
1. セキュリティ設計書（SEC-T*）＋セキュリティレビュー指摘（HTML／PRコメント）が設計書ブランチに揃う
2. 指摘を SEC-T*/SCR-T*/API-T*/DB-T* ×観点で整理し、拒否／遮断／フェイルクローズの矛盾を最優先に修正リスト化
3. 設計書は「エラー／脅威対策→解消→許可ルート」の順（エラー処理ファースト）を維持して更新。信頼境界・データフローが変わる場合のみ Archify JSON修正→HTML再出力→エラー解消まで反復
4. 修正報告HTML＋本ファイル更新を同一ブランチへ push し、読み戻し検証（MATCH確認）する

## 再開時の突合チェックリスト（現行実装との対応、レビュー指摘ではない参考観点）
- 秘匿: 外部API（Wikipedia／DuckDuckGo Instant Answer、キー不要・CORS可・ブラウザ直呼び）へクエリ＝入力文そのまま送信。個人情報を検索語に入れない注意、クエリのログ・保存なし（現行: 保存なし＝DBレビュー確認済み）
- XSS: 外部応答は textContent 描画必須・innerHTML禁止（現行 `docs/mobile/chat.html` の `webReply` は textContent、上限3件・300文字、経路別 try/catch）。リンクURLは http/https のみ許可し `javascript:` 等を拒否するスキーム検証の要否を確認
- SSRF: ブラウザ直呼び・自前サーバなしのため対象外。その根拠を明記する
- PAT localStorage 平文: 既存仕様・本機能の範囲外だが、DBレビューが「セキュリティ設計側の確認事項」と明記済み。セキュリティ設計工程で要否判断を残す
- タイムアウトなし・二重送信ガードなし: 画面設計で受容済み GATE。セキュリティ観点の追加対応要否は再開時に判断
- レート／自動リトライなし: 読み取り専用・冪等なため現行前提として記録

## 再発防止観点
- 上流工程（セキュリティ設計／レビュー）が未着のまま下流の修正工程だけが先行しないよう、着手前に「設計書の有無」「指摘の有無」を実測してから判断する
- 指摘0件の場合は無理な変更をせず、「修正不要の理由・前提未充足・再開条件」を報告HTMLに残す
- Archify手順・既知エラーは `.muse-skills/screen-doc.md` のノウハウが正本（architectureスキーマ、finalize、配置 `docs/archify/issue-<n>-<slug>.*`）
