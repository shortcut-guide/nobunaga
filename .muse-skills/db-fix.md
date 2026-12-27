# db-fix — nobunaga DB設計書レビュー指摘修正 スキル

## リポジトリ前提（再調査しない）
- nobunaga にサーバ・DBはない。GitHub Pages 静的サイト（`docs/mobile/`）のみ。既存保存は localStorage 2キー（`nobunaga_data_source`／`nobunaga_pat`）と GitHub Contents API のファイル保存（`corpus_ai.txt`／`model_weights.json`、`ghPut` は sha 先勝ち）のみ。
- 正本は ubuntu1 `/mnt/ST3000/nobunaga`。設計書PRと実装PRは分離、Issueコメント禁止、チャット返信は最小化。

## Issue #1 DBレビュー指摘修正（2026-12-26、設計書PR #2）
- レビュー結論: 🔴0件／🟡3件（R-DB-01〜03）。修正報告: `docs/issue-1-web-search-db-fix.html`
- R-DB-01: 「DB変更なし」の1行で済ませず「保存しないもの一覧」を設計書に表で明記する（対象／保存するか／置き場・寿命）。検索語・結果・履歴・トグル状態・設定/キャッシュを列挙。
- R-DB-02: Archify で外部APIは component type を `external` にする。`backend` は自前サーバ・DBの存在を示唆し、DB不要判断と矛盾して読める。画面用・DB用など同一APIが複数図解に出る場合は全図解を直す（片方だけ直すと不整合が残る）。
- R-DB-03: 「DBが必要になる条件（再判断トリガー）」は設計書本文にも書く。Skill／レビューだけに残すと設計書単体で将来判断できない。条件: 履歴・お気に入り保存／localStorageキー追加／サーバ・DB・ORM・マイグレーション導入／端末間集計・共有／アカウント分離／検索結果キャッシュ保存／保存先のファイル→DB移行。

## 再発防止パターン
1. 「不要」判断の修正では、結論（不要）を無理に変えず、根拠の明記不足だけを補う。🔴0件ならテーブルや新規図解を捏造しない。
2. 指摘の対応先が「別担当／他図解」と書かれていても、同一PRブランチ内のファイルなら本修正で直してよい（R-DB-02）。PR外・別PRのものは対象外と明記する。
3. Archify再出力: JSON修正 → finalize（validate／deliver／check pass確認）。browser-check は Chrome WebGLポリシーで fail する既知パターンを成果物起因と誤認しない（理由を修正報告に明記）。
4. 範囲外メモ（既存仕様: PAT平文保存、重み保存の競合）は修正対象に混ぜない。担当（セキュリティ等）を明記して残す。
