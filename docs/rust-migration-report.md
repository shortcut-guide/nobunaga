# Rust 移行報告書

実施日：2026-12-28／ブランチ `feat/rust-migration`（base main `ab6e142`）
方針：案A（手書き移植）。ML フレームワーク（burn／tch 等）は使わない。

## 結論

- Step 1〜6 とスマホ版 CharLM の Rust 移植は完了し、各 Step で Python 版と
  同条件比較を行った。**Step 2・4 は数値まで一致、Step 3・5 は妥当な範囲で一致**。
- Phase 3 構成（語彙4,001／n_embd128／4層／block128）の再学習は、実装は動作し
  loss は下がり続けたが、**共有VMのCPU制限で必要ステップ数を回せず未達**
  （詳細 §4）。実装の正しさは Step 3／5 の完走結果と勾配チェックで担保する。
- 使用クレート：**外部クレートゼロ**（後述）。

## 1. 実装方針と使用クレート

- ワークスペース `rust/`：`lm`（ライブラリ＋各Stepの bin）と `mobile-wasm`。
- 外部クレートは **一切使っていない**（`Cargo.toml` に dependencies なし）。
  - 理由：「0から作る」教材の原則。行列演算は自作 `Mat`（row-major Vec<f32>、
    積は i-k-j 順＋std::thread で行分割の並列化）、乱数は SplitMix64 + Box-Muller、
    JSON 読み書きも BPE 保存形式専用の最小パーサを自作した。
  - ndarray 等の素朴なクレートも、教育目的と依存最小化のため不採用とした。
- Transformer の逆伝播は手書き。検証として数値勾配との照合を行う
  `gradcheck` bin を用意（方向微分5方向、最大相対誤差 1.4% = f32 の
  ノイズ範囲内で一致。個別パラメータの中心差分はノイズ床に埋もれるため
  方向微分方式を採用）。
- checkpoint は Rust 独自形式（magic `NOBU1` のバイナリ）。Python の `.pt`
  とは互換性がない。BPE の JSON だけは Python 版と相互互換
  （Phase 3 の `tokenizer_v2phase3.json` を Rust 側で読み込んで学習した）。

## 2. Step 別検証結果（Python 版との比較）

### Step 1（XOR）
- Rust：3000 epoch、loss 0.2534 → 0.0008、**全問正解**（0.020／0.977／0.978／0.023）。
  Python 版と同一構成（2→8 sigmoid→1、lr 1.0）。

### Step 2（bigram、文字・+1平滑化・全データ評価）
| データ | Python | Rust |
|---|---|---|
| sample.txt（243文字） | ppl 41.1 | **41.1（一致）** |
| corpus.txt（3,841文字） | ppl 101.2 | **101.2（一致）** |

### Step 3（ミニ Transformer、文字レベル、corpus.txt 全データ評価）
- パラメータ数：Python 320,147 ＝ Rust **320,147（一致）**
- perplexity：Python **1.5**（平均NLL 0.423）／ Rust **1.6**（全データ loss 0.4822、
  最終バッチ loss 0.434 = ppl 1.5）。同条件 bigram は両者 101.2。
- 学習時間：Python 186秒／Rust 1,526秒（本実行は共有VMのCPU制限下の実測値。
  CPU時間ベースでは約0.45秒/step と大差ない。以下同環境の時間は全て同様）。

### Step 4（BPE、corpus.txt、合体300回）
| 項目 | Python | Rust |
|---|---|---|
| 語彙数 | 768 | **768（一致）** |
| 圧縮 | 3,841文字 → 2,127トークン（0.55） | **2,127トークン（0.55、一致）** |
| 往復一致 | ○ | ○（保存・再読込後の encode も一致） |
- 合体トークンの顔ぶれも一致（「ニューラルネットワーク」が頻度だけで1トークン化）。
  同数ペアの tie-break は Python の Counter.most_common の安定順序を再現した。

### Step 5（小規模LLM事前学習、Python 版 v2 と同条件）
- パラメータ数：Python 199,394 ＝ Rust **199,394（一致）**
- 早期終了：Python は step 100 が最良で step 300 停止／Rust は step 50 が最良で step 250 停止。
| 指標 | Python v2 | Rust |
|---|---|---|
| val perplexity | 558.7 | **567.0（最良 554.6）** |
| bigram val ppl | 629.0 | **629.0（一致）** |
| bigram 比 | 1.13倍 | 1.11倍 |
- Python 版 README 自身が「評価はランダムバッチ推定のため ±数% 揺れる」と
  明記しており、本差異はその範囲内。

### Step 6（追加学習、海コーパス 564文字）
- <unk> 率：Python 33.3% ＝ Rust **33.3%（一致）**
- 評価方法の差異に注意：Rust 版は全文走査の決定的評価、土台 checkpoint も
  Rust 版 Step 5 のもの（最良 step 50）を使うため、絶対値は Python 版とずれる。
| 評価 | Python（前→後） | Rust（前→後） |
|---|---|---|
| 海の文章 | 1115.3 → 35.9（適応） | 804.3 → **23.3（適応）** |
| 元の文章 | 565.1 → 722.0（忘却） | 251.8 → 974.0（忘却） |
- 傾向（強い適応と忘却のトレードオフ）は一致。忘却の幅は土台の違いにより
  Rust 版の方が大きく出た。

## 3. スマホ版（WASM）

- `rust/mobile-wasm/`：CharLM（context 3／埋め込み 24／隠れ 128、tanh、Adam）を
  Rust で実装し wasm32-unknown-unknown へビルド（114KB）。
  wasm-bindgen は使わず extern "C" の素朴な ABI で JS と繋ぐ。
- Node 検証（`docs/mobile-rust/test_wasm.mjs`）：初期化（語彙126／パラメータ
  28,622）、学習で loss 低下（300 step 時点で 0.1〜0.5 帯、コーパス暗記域）、
  生成、重みの保存（114,918バイト）→ 初期化し直して復元成功まで確認。
- ネイティブ版 `charlm_demo` でも loss 5.10 → 0.33 と重み往復一致を確認。
- ブラウザ用ページは `docs/mobile-rust/index.html`（学習／自動学習／生成／
  localStorage への保存・復元）。**既存 `docs/mobile/` は削除していない**。
  Pages へ配信する際は wasm ファイルの配置が別途必要で、切替はマージ後の判断。

## 4. Phase 3 構成での再学習（未達、正直な記録）

- 構成は Python 版 Phase 3 採用 Run B と同一：語彙 4,001（Python 版の
  tokenizer_v2phase3.json をそのまま読込）、n_embd 128／4層／block 128／
  batch 8／lr 2e-3／dropout 0.2／AdamW+cosine。
  パラメータ数 1,837,985、学習用 693,339トークン／評価用 83,016トークンは
  Python 版と完全一致。bigram val ppl も **401.7 で一致**（決定的計算のため）。
- 結果（250 step 完走、cosine は 250 step 設計）：
| 指標 | Python Phase 3（2,850 step） | Rust（250 step） |
|---|---|---|
| val perplexity | 92.5（最良 88.8） | **730.6（最良 688.7）** |
| bigram 比 | 4.3倍 | 0.55倍 |
| 文字単位 ppl | 35.5 | 181.4 |
| 学習時間 | 1,957秒 | 3,278秒（250 step） |
- 未達の原因は実装ではなく **ステップ数**：本環境（共有VM、実効 12〜17% の
  CPU 配分）では約 2 CPU秒/step（実時間 約11〜14秒/step）かかり、
  Python 版の 2,850 step には実時間で 9〜11 時間を要する見込みだったため、
  400 step → 250 step へ段階的に縮小した。途中経過でも val は
  4,274 → 789（50 step）→ 669.5（400 step 設計時の 200 step）と下がり続け、
  学習自体は正常に進んでいる。
- 経緯：400 step 設計の初回ランは step 200（val 669.5）時点で実行環境の
  再起動によりプロセスが消失し、重みも失われた（Python 版 Phase 3 の
  Run B 初回と同じ事故）。再実行を 250 step で完走させたものが上表。
- 完走に必要な条件：CPU 配分が通常の環境（専有 4 コア級）であれば
  2,850 step は数時間オーダーで可能な見込み。再挑戦する場合は
  `--steps 2850 --patience 8 --eval-every 50` で同じ bin が使える
  （途中 checkpoint 保存は未実装のため、長時間ランでは再起動リスクが残る）。

## 5. README・残した物

- ルート README は Rust 前提に書き換え、Python／JS 版は「切替前の参照実装
  （legacy）」として残す旨を明記した。Python ファイルは削除していない。
- `.gitignore` に `target/`、`*.bin`、`*.bin.meta` を追加。
- checkpoint 実物（.bin）は push していない（gitignore 対象）。

## 6. 未実施・申し送り

- Phase 3 規模の完走（上記 §4 の条件つき再挑戦）。
- 途中 checkpoint 保存（長時間ランの再起動対策）。
- `docs/mobile-rust/` の GitHub Pages 配信設定と JS 版からの正式切替。
- Step 3 の学習時間：単体では Python（torch、1スレッド最適化済み）に及ばない
  場面がある。行列積のさらなる最適化（f32 の SIMD 化等）は今後の課題。
