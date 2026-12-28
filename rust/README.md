# nobunaga Rust 版

Python／JavaScript 版からの言語切替（案A：手書き移植）。
ML フレームワークは使わない。乱数・行列演算・BPE・Transformer の順伝播/逆伝播・
Adam まで、**外部クレート依存ゼロ**で全部手書きしている（`Cargo.toml` に
dependencies は無い）。行列積だけは std::thread で行方向に並列化する。

## 必要なもの

- Rust（stable、rustup で導入）: `cargo` が使えればよい

## 構成

- `lm/`（パッケージ `nobunaga-lm`）
  - `src/mat.rs` — 行列と積（並列化つき）
  - `src/bpe.rs` — Step 4 の BPE（Python 版と同形式の JSON を読み書きできる）
  - `src/transformer.rs` — Step 3/5 の Transformer 本体（逆伝播は手書き。
    検証は `gradcheck` bin の方向微分チェックで担保）
  - `src/charlm.rs` — スマホ版 CharLM（JS 版 model.js と同構成）
  - `src/bin/` — 各 Step の実行ファイル
- `mobile-wasm/` — スマホ版の WebAssembly 実装（wasm-bindgen なし、extern "C" ABI）

## 実行

```bash
cd rust
cargo build --release

# Step 1: XOR（全問正解を確認）
./target/release/step1_xor

# Step 2: bigram
./target/release/step2_bigram ../data/sample.txt
./target/release/step2_bigram ../data/corpus.txt

# Step 3: ミニ Transformer（文字レベル、Python 版と同設定）
./target/release/step3_mini_transformer ../data/corpus.txt

# Step 4: BPE
./target/release/step4_bpe ../data/corpus.txt 300

# Step 5: 小規模 LLM 事前学習（Python 版 v2 と同条件）
./target/release/step5_pretrain --corpus ../data/corpus.txt --merges 300 \
  --save checkpoint.bin --save-tokenizer tokenizer_step5.json

# Step 6: 追加学習（Step 5 の checkpoint が必要）
./target/release/step6_finetune --ckpt checkpoint.bin \
  --tokenizer tokenizer_step5.json \
  --base-text ../data/corpus.txt --ft-text ../data/finetune_sea.txt

# Phase 3 構成での再学習（語彙 4,001 / n_embd 128 / 4層 / block 128）
./target/release/step5_pretrain \
  --train ../data/corpus_v2_train.txt --val ../data/corpus_v2_val.txt \
  --tokenizer ../04_bpe_tokenizer/tokenizer_v2phase3.json \
  --n-embd 128 --n-layer 4 --block 128 --steps 4000 --patience 8 \
  --save checkpoint_phase3_rust.bin

# スマホ版 CharLM（ネイティブ確認）
./target/release/charlm_demo ../docs/mobile/data/corpus_ai.txt 300

# 勾配チェック（手書き逆伝播の検証）
./target/release/gradcheck
```

## スマホ版（WASM）

```bash
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown -p nobunaga-mobile-wasm
# 検証（Node）
node ../docs/mobile-rust/test_wasm.mjs \
  target/wasm32-unknown-unknown/release/nobunaga_mobile_wasm.wasm
```

ブラウザ用ページは `docs/mobile-rust/`（WASM を読み込み、学習・生成・重みの
保存/復元を行う）。既存の `docs/mobile/`（JS 版）は当面そのまま残す。

## Python 版との関係

- 数値はビット単位では一致しない（乱数生成器と浮動小数の計算順序が異なるため）。
  各 Step の比較結果は移行報告書（`docs/rust-migration-report.md`）に記録する。
- checkpoint は Rust 独自形式（`.bin`、magic `NOBU1`）。Python の `.pt` とは互換性がない。
- BPE の保存形式だけは Python 版と互換（同じ JSON を相互に読み書きできる）。
