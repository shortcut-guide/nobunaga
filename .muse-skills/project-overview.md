# project-overview — nobunaga

- リポジトリ: https://github.com/shortcut-guide/nobunaga （Public／MIT／main）。AIを0から作る教育用OSS。Step1〜6（numpy NN／bigram／ミニTransformer／BPE／小規模LLM事前学習／追加学習）完走済み。
- 画面: GitHub Pages `docs/mobile/`（index.html=学習デモ、chat.html=チャット、model.js=共有モデル、data/corpus_ai.txt=教科書、data/model_weights.json=保存した重み）。全てブラウザ内で動作し、サーバ送信なし（PAT保存・Web検索など明示した外部呼び出しを除く）。
- chat UI の機能: 教科書学習（取得元3択: 自リポジトリ／元リポジトリ／内蔵）、生成チャット、GitHub保存（PAT入力式、Contents API）、Web検索（Issue #1、Wikipedia＋DuckDuckGo）。
- 作業場所: 正本は ubuntu1 `/mnt/ST3000/nobunaga`。このVMの `~/workspace/nobunaga` は 2026-12-25 時点の古いコピーなので編集しない。
- ルール: 設計書PRと実装PRは分離、Issueコメント禁止、チャット返信は最小化（タスクが完了／PR作成完了／レビュー完了）。
