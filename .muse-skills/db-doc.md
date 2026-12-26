# db-doc — nobunaga DB設計書スキル

## リポジトリ前提（再調査しない）
- nobunaga に DB は存在しない: サーバなし・GitHub Pages 静的サイト（`docs/mobile/`）のみ。ORM／マイグレーション／sqlite／IndexedDB なし（2026-12-26 コード検索で sqlite／CREATE TABLE／migration／indexedDB 全て0件）。
- 永続化は2系統のみ: (1) `localStorage` 既存キー `nobunaga_data_source`（教科書取得元）・`nobunaga_pat`（GitHub保存用PAT）。(2) 学習した重みは GitHub ファイル `docs/mobile/data/model_weights.json` へ Contents API で保存（DBではない）。
- 作業場所: 正本は ubuntu1 `/mnt/ST3000/nobunaga`。このVMの `~/workspace/nobunaga` は古いコピーなので編集しない。
- 設計書と実装は別PR。Issue へはコメントしない。チャット返信は最小化。

## 要否判断の実績
- Issue #1「Web検索機能の追加（chat UI）」= **不要**（2026-12-26）。根拠: 検索状態は `webReply` のメモリ内 `parts[]` のみ（描画後に破棄、履歴保存なし）、既存 localStorage 2キー・model_weights.json 保存形式は無変更、スキーマ／マイグレーション変更なし。判断書は `docs/issue-1-web-search-db.md`、図解は `docs/archify/issue-1-web-search-db.archify.json` → `.html`。
- 判断手順: (1) コード検索でDB利用キーワード（sqlite／CREATE TABLE／migration／indexedDB／ORM名）を実測、(2) 対象機能の保存処理の有無をコードで確認、(3) 既存永続化（localStorageキー／保存ファイル）への変更有無を確認、(4) 必要/不要と理由・再判断トリガーを判断書へ記録。

## 再判断トリガー（DB設計書が必要になる条件）
- 検索履歴・お気に入り・設定の保存追加（localStorageキー追加も保存ルール変更として扱う）。
- サーバ／DB／ORM／マイグレーションの導入、保存先をファイルからDBへ移行する場合。

## 設計手順（必要と判断した場合のみ、エラー処理ファースト）
1. 異常系を DE-xx で先に列挙: NULL／一意性・FK違反、デッドロック・同時更新競合、カスケード不整合、マイグレーション失敗・ロールバック、データ肥大化。
2. 各 DE へ制約・トランザクション境界・ロールバック手順を確定し矛盾を解消する。
3. その後に成功ルートと DB-T 分割（タスクID／対象テーブル・データ責務／対象ファイル＝1機能1ファイル／例外→成功／完了条件）。
4. 観点: 堅牢性（最優先）／可読性／保守性／DB設計の自然さ／パフォーマンス・拡張性（インデックス・肥大化対策）。

## Archify ノウハウ
- JSON スキーマ（architecture）: `schema_version:1`／`diagram_type:"architecture"`／`layout:{mode:"auto"}`／`meta{title,subtitle,output,quality_profile:"showcase"}`／`cards[{dot,title,items}]`／`components[{id,label,sublabel,type}]`／`connections[{from,to,label}]`。エラー／ガードノードを先に置き、成功エッジを後に接続する。要否判断でも「DBリスクが成立しない理由」をガードノードとして図解する。
- CLI（このVMに導入済み）: `ARCHIFY_CHROME=/opt/meta-chromium/chrome node ~/workspace/myula-ai-store-work/archify-src/archify-main/archify/bin/archify.mjs finalize architecture candidate.json <output>.html --quality showcase --json`
- browser-check は実行環境の Chrome WebGL ポリシー（"Hatch WebGL domain policy is required"）で fail することがある。validate／deliver／check が pass であれば成果物起因ではない既知パターンとして、理由を判断書に明記して進める（Issue #1 画面・DB 両図解で実績あり）。
- 成果物配置: `docs/archify/issue-<n>-<slug>.archify.json` と同名 `.html`。
