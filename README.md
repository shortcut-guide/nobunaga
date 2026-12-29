# nobunaga — AIを0から作る

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

フレームワークに頼らず、**自分の手でAIを組み立てて理解する**ためのオープンソース教材。
普通のパソコン（GPUなし・CPUのみ）で動く。小さく始めて、段階的に大きくする。

## 始め方（3分）

主言語は **Rust**（2026-12-28 に Python／JavaScript から切替。ML フレームワークも
行列ライブラリも使わず、外部クレート依存ゼロで全部手書き）。

```bash
git clone https://github.com/shortcut-guide/nobunaga.git
cd nobunaga/rust
cargo build --release
./target/release/step1_xor                      # Step 1: XOR
./target/release/step2_bigram ../data/sample.txt # Step 2: bigram
```

必要なもの: Rust（stable）のみ。詳細は [`rust/README.md`](rust/README.md) と
移行報告書 [`docs/rust-migration-report.md`](docs/rust-migration-report.md) を参照。

Python／JS 版は「切替前の参照実装（legacy）」として各フォルダに残してある
（`01_numpy_nn/` 〜 `06_finetune/`、`docs/mobile/`）。数値の比較検証に使う。

## ロードマップ

| Step | 内容 | 状態 |
|---|---|---|
| 1 | ニューラルネットを numpy だけで手書き（順伝播・逆伝播） | ✅ 動作確認済み |
| 2 | 最小の言語モデル bigram（数えるだけのLLMの原型） | ✅ 動作確認済み |
| 3 | ミニ Transformer を自作（Attention を手書き） | ✅ 動作確認済み |
| 4 | 日本語BPEトークナイザを自作 | ✅ 動作確認済み |
| 5 | 小規模LLMを事前学習（BPE＋学習/評価分割で正直に評価） | ✅ 動作確認済み |
| 6 | 自分のデータで追加学習（ファインチューニング） | ✅ 動作確認済み |

全6ステップ完走。ここから先は「データをもっと増やす」「評価をもっと厳密にする」など、各自の実験フェーズ。

## スマホで試す（ブラウザ版）

Rust 版は `docs/mobile-rust/`（Rust → WebAssembly、学習・生成・重みの保存/復元つき）。
検証が済むまでは既存の JS 版を正とする。

GitHub Pages で公開している学習デモと chat UI は、スマホのブラウザ内だけで学習が動く（`docs/mobile/`）。

- 学習データはリポジトリ内の `docs/mobile/data/corpus_ai.txt` から読み込む
- **フォークした場合**: 画面の「学習データの取得元」で、フォーク側のデータを使うか、元リポジトリ（shortcut-guide/nobunaga）のデータを使うか、内蔵テキストを使うかを選べる（選択は端末に保存される）。学習した重みも取得元に合わせて読み込む
- chat UI からは、自分の PAT を使って教科書と学習した重みを自分のリポジトリへ直接保存できる（トークンは端末のブラウザ内にだけ保持）

## 設計原則

- **CPUで動くこと**を入門の条件にする（参加の壁を下げないものは置かない）
- 依存は最小限。ブラックボックス化するライブラリ呼び出しで済ませない
- 各ステップは単体で実行でき、数値で結果を確認できる
- 日本語の文章・コメントで統一

## 現実の線引き（正直に書く）

- この環境・普通のPCで「0から作れる」のは教育用〜小規模モデルまで
- ChatGPT級の大規模モデルの事前学習には巨大なGPUクラスタと資金が必要で、個人では不可能
- だからこそ価値がある順序: 原理を手で作る → 小モデルを学習させる → 既存モデルの追加学習へ

## ライセンス

MIT License — Copyright (c) 2026 Shortcut (Taisei Fukui)

本リポジトリの全コンテンツ（コード・文章・データ）は MIT ライセンスで提供する。
商用利用・改変・再配布が可能（著作権表示とライセンス文の同梱が条件）。詳細は [LICENSE](LICENSE) を参照。
