# db-review — nobunaga DB設計書レビュー スキル

## リポジトリ前提（再調査しない）
- nobunaga にサーバ・DB はない。画面は GitHub Pages の静的サイト（`docs/mobile/`）のみで、全てブラウザ内で動く。
- 既存の「保存」は次の3つだけ。これ以外に保存先はない。
  1. localStorage キー `nobunaga_data_source`（教科書の取得元 own/original/builtin の選択）
  2. localStorage キー `nobunaga_pat`（GitHub保存用PAT。本人の端末のブラウザ内だけに保持する既存仕様）
  3. GitHub Contents API 経由のファイル保存: 教科書 `docs/mobile/data/corpus_ai.txt`／学習した重み `docs/mobile/data/model_weights.json`（`ghPut` が保存前に現ファイルの sha を取得してから上書き＝先に誰かが保存していたら競合で止まる作り）
- 作業場所の正本は ubuntu1 `/mnt/ST3000/nobunaga`。設計書PRと実装PRは分離、Issueコメント禁止、チャット返信は最小化。

## DB設計書「不要」判断の確認手順（レビュー時の型）
「不要」と書かれているだけでは合格にしない。次の実測をして初めて妥当と言える。
1. 対象機能の実装コード（main の該当ファイル）を読み、保存の読み書き（localStorage／IndexedDB／fetch の PUT・POST での保存／ファイル書き込み）が含まれていないことを確認する。
2. 「保存しないもの一覧」を作る: 入力値／処理結果／履歴／画面の設定状態（トグル等）／一時データの置き場（メモリのみか）。
3. 既存の保存（上記3つ）へ触っていないことを確認する: キー名・ファイル名・データの形・保存処理（ghPut 等）を呼んでいないか。
4. 結論に「スキーマ・データ構造への影響なし」の根拠（1〜3の実測結果）を添える。思い込みで「影響なし」と書かない。

## Issue #1「Web検索機能の追加（chat UI）」DBレビュー結果（2026-12-26、設計書PR #2）
- 結論: **DB設計書は不要で妥当**。🔴0件／🟡3件。レビュー全文: `docs/issue-1-web-search-db-review.html`
- 実測（main `bb0d8ab` の `docs/mobile/chat.html`、`webReply` 関数）:
  - 検索結果はメモリ上の `parts` 配列のみ。localStorage／IndexedDB への読み書きなし。ページを閉じれば消える。
  - 検索語は Wikipedia／DuckDuckGo へ送るだけで履歴保存なし。トグル状態も保存せず再読み込みで OFF に戻る。
  - 検索結果の形は `{title, text, url, source}` の4項目で DDG 側と Wikipedia 側を統一（将来保存を足す場合の形式候補になる）。
  - 既存保存（キー2件・保存ファイル2件・ghPut）には一切触れていない＝スキーマ・データ構造への影響なしを確認済み。
- DB-T 分割: なし（正しい）。代わりに保存確認項目 DB-C01〜C05 で確認した（新規保存なし／既存キー・形式の変更なし／保存しないもの一覧／同時実行で壊れる保存がないこと／将来条件）。
- Archify: DB用図解なしは妥当（描く対象がない）。ただし画面用図解 `issue-1-web-search-screen.archify.json` で外部API（DDG／Wikipedia）の component type が `backend` になっており、自前サーバ・DBがあるように読める → `external` が正しい（R-DB-02、画面図解側の指摘）。
- 🟡 R-DB-01: 「DB変更なし」の1行だけでなく「保存しないもの一覧」を設計書に添えるのが次回ルール（本レビューで根拠表を補完済み）。
- 参考（範囲外・既存仕様）: PAT の localStorage 平文保存はセキュリティ設計側の確認事項。重み保存は sha 先勝ち方式で同時保存は競合エラーになる（教材用途では受容範囲）。

## DB設計が必要になる条件（1つでも出たら「不要」にしない）
- 検索履歴・お気に入り等の永続化／端末をまたぐ集計・共有／利用者アカウントでのデータ分離／検索結果のキャッシュ保存。
- 上記がない機能では、無理にテーブルや図解を作らない（守る・消す対象を増やさない）。
