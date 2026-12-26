# api-fix — nobunaga API設計レビュー指摘修正スキル

## 前提確認の実測（2026-12-26、Issue #1 Web検索）
- 設計書ブランチ: `docs/issue-1-web-search-screen`（ubuntu1 `/mnt/ST3000/nobunaga` の checked-out ブランチ、head `650b679`。GitHub側でも同ブランチの画面設計書を読み戻し確認済み）
- 同ブランチ・同リポジトリ内に **API設計書は未存在**: `docs/issue-1-web-search-api*.md` なし、`.muse-skills/api-doc.md` なし、`API-T` のヒットなし（GitHubコード検索 0件）
- **API設計レビュー指摘も未存在**: レビューHTML・`.muse-skills/api-review.md`・PRコメントいずれもなし。API設計書作成／API設計レビューの並行チャットは実行中（2026-12-26 11:05開始時点）
- よって本工程では「修正対象の指摘が無い」ため、API設計書・Archify図解への無理な変更は行わない（実施ルール3）。捏造した指摘で設計書を書き換えない

## 再開条件（指摘が揃った時点で実施）
1. API設計書（API-T01等）＋Archify（API用JSON/HTML）＋APIレビュー指摘（HTML／PRコメント）が設計書ブランチに揃う
2. 指摘を API-T ID × 観点（堅牢性／可読性／保守性／自然さ／性能）で突合し、エラー処理・ステータスコード・再送制御の矛盾を最優先に修正リスト化
3. 設計書は「エラー処理→解消→成功ルート」の順を維持して更新。構成・フロー・依存が変わる場合のみ Archify JSON修正→HTML再出力→エラー解消まで反復
4. 修正報告HTML＋本ファイル更新を同一ブランチへ push し、読み戻し検証する

## 再開時の突合チェックリスト（現行実装との対応、レビュー指摘ではない参考観点）
- 対象は自前エンドポイントではなく外部APIのブラウザ直呼び（DDG Instant Answer／Wikipedia API、キー不要・CORS可）。HTTPステータスは自前で返さないため、設計書側では「外部応答の失敗を画面側でどう扱うか（失敗＝結果なしとして扱い、他経路で継続）」として書かれているかを確認する
- 現行 `docs/mobile/chat.html` の `webReply`: 経路ごとに try/catch 分離、DDG要約が空なら追加しない、Wikipediaは抜粋なしページを除外、結果ゼロ時は確定文言へ切替、上限3件・本文300文字、全テキスト textContent
- 既知の未ガード（画面設計書で受容済み GATE）: 二重送信のボタン無効化なし／fetchタイムアウトなし（AbortController＋10秒目安は将来対応時に API-T 側へ追加）
- 再送制御: 検索は読み取り専用・冪等。再送しても状態破壊・二重課金は起きない。再試行は利用者の再送信が復旧手段（自動リトライは設計しない）

## Archify（API図解を修正する場合）
- 手順・CLI・既知の browser-check fail パターンは `.muse-skills/screen-doc.md` の Archify ノウハウを正本とする（architecture スキーマ、finalize コマンド、成果物配置 `docs/archify/issue-<n>-<slug>.*`）
