# project-overview — nobunaga

- リポジトリ: https://github.com/shortcut-guide/nobunaga （Public／MIT／main）。AIを0から作る教育用OSS。Step1〜6（numpy NN／bigram／ミニTransformer／BPE／小規模LLM事前学習／追加学習）完走済み。
- 画面: GitHub Pages `docs/mobile/`（index.html=学習デモ、chat.html=チャット、model.js=共有モデル、data/corpus_ai.txt=教科書、data/model_weights.json=保存した重み）。全てブラウザ内で動作し、サーバ送信なし（PAT保存・Web検索など明示した外部呼び出しを除く）。
- chat UI の機能: 教科書学習（取得元3択: 自リポジトリ／元リポジトリ／内蔵）、生成チャット、GitHub保存（PAT入力式、Contents API）、Web検索（Issue #1、Wikipedia＋DuckDuckGo）。
- 設計書: Issue #1 は画面設計書（PR #2、ブランチ `docs/issue-1-web-search-screen`、`docs/issue-1-web-search-screen.md`）と API設計書（`docs/issue-1-web-search-api.md`、タスク API-T01〜API-T07、知見は `.muse-skills/api-doc.md`）を別PRで分離。自前エンドポイントはなく、外部API連携がAPI設計の対象。
- 作業場所: 正本は ubuntu1 `/mnt/ST3000/nobunaga`（このパスは本VMには存在しない。2026-12-26 のAPI設計作業は本VMの `~/workspace/nobunaga` と GitHub MCP 経由で実施し、その旨を `.muse-skills/api-doc.md` に記録済み）。
- ルール: 設計書PRと実装PRは分離、Issueコメント禁止、チャット返信は最小化（タスクが完了／PR作成完了／レビュー完了）。
