# coding — nobunaga 実装（/tdd）スキル

## /tdd 手順（mattpocock/skills /tdd の考え方）
- テストは内部実装でなく observable behavior を検証する。異常系・境界値・ガードを先に RED→GREEN、その後 正常系。
- 振る舞いを1つずつ: RED（失敗確認）→ GREEN（最小実装）→ REFACTOR（1機能1ファイル）。
- 各テストは直前までの実装から学んで作る（発見した境界を次テストへ反映）。

## Web検索モジュール構成（docs/mobile/web-search/、1機能1ファイル）
- query.js: normalizeQuery（空/空白/非文字列→null）・buildDdgUrl・buildWikiUrl（encodeURIComponent必須）
- escape.js: escapeHtml・isSafeUrl（http/httpsのみ、javascript:等は拒否）・truncateText（300文字+「…」）
- ddg.js: normalizeDdg（AbstractText空→追加しない、欠落はfail-soft）
- wiki.js: normalizeWiki（query.pages欠落→[]、extractなし除外、index昇順）
- search.js: searchWeb（直列2経路・経路別try/catch・上限3件・最終状態 empty/ok/notFound/failed の決定、MESSAGES正本）
- chat.html は上記を通常scriptタグで読み込み（ES module不使用＝GitHub Pages/file配信を壊さない）、描画は textContent のまま薄く結線するだけ。

## テスト実行
- `npm test`（= `node --test tests/web-search/*.test.js`、Node標準のみ・依存追加なし）
- 注意: `node --test <dir>/` はこのNode(v24)ではディレクトリを1テストとして扱い失敗表示になる。globでファイル列挙する。

## 学んだ境界条件（Issue #1 実装、2026-12-26）
- 通信全滅と結果ゼロは文言を分ける（画面設計改訂R-01/E-04a/E-04b）。判定には「成功した経路が1つでもあるか」のフラグが要る。API設計AE-09の統合方針より画面改訂を優先した。
- res.ok チェックなし設計（API設計で確定）: 非JSON・項目欠落は .json() の例外または正規化の空配列で吸収される。
- URLスキーム検証は現行コードに無かった不足ガード。security設計書は未存在（security-fix.md実測）のため、画面/API設計の「API応答URLのみ使う」に加え http/https 許可リストで実装した。
- セキュリティ設計書・レビュー指摘は未存在（2026-12-26実測、PR #2ブランチの .muse-skills/security-fix.md が同旨を記録）。代替正本は画面/API設計書のセキュリティ記述。

- 完了マーカー: 実装用PRの最終コミットメッセージに [CODING_COMPLETE] を含め、PRコメントにも CODING_COMPLETE を投稿する（Issueへは投稿しない）。
