# 評価方法と評価値（各学習の合格ライン）

## 調査した評価方法

言語モデルの評価は「学習に使っていない文章（検証データ）に対する推論」を測るのが標準。

- **Perplexity (PPL)** = exp(平均負の対数尤度)。「次のトークンを何択まで絞れているか」の指標で、小さいほど良い
- **次トークン正解率 (top-1 / top-3)**：予測の1位／3位以内に正解が入る割合。PPL と併用する
- **BPC (bits per character)** = 損失 ÷ ln2。トークナイザが違うモデル同士を比べるための正規化指標
- 分類タスク（XOR）は**正解率**、トークナイザは**圧縮率（トークン/文字）**と**往復一致率**で測る

注意（調査で確認した制約）:

- PPL の比較は**同じコーパス・同じトークナイザ**の条件でのみ有効。条件が違う数値を並べて優劣を言わない
- 学習データそのもので測ると暗記を含むため、原則として検証データ（末尾10%、Step 3/5 と同じ分割）で測る
- 出典：[Perplexity の技術定義](https://www.chipfoundryservices.com/glossary.php?term=perplexity)／[Exact Metrics and Benchmarks](https://realmframework.org/ai-engineering/evaluation-and-reliability/exact-metrics-and-benchmarks)／[Perplexity — From Prompt to Response](https://llm.hosseini.work/book/part6/perplexity.html)

## 各学習の評価値と実測

| 学習 | 指標 | 評価値（合格ライン） | 実測 | 判定 |
|---|---|---|---|---|
| Step 1 XOR | 正解率 | 100% | 100%（最終 loss 0.0007） | PASS |
| Step 2 bigram | 検証 PPL | 700 以下 | 181.1 | PASS |
| Step 2 bigram | 次文字正解率 top-1 | 10% 以上 | 28.1%（top-3 38.3% / BPC 7.50） | PASS |
| Step 3 ミニTransformer | 検証 PPL | 2.0 以下 | 1.5（同一コーパス評価・暗記を含む） | PASS |
| Step 4 BPE | 検証 圧縮率 | 0.65 トークン/文字 以下 | 0.61（学習データ内では 0.55） | PASS |
| Step 4 BPE | 往復一致率 | 100% | 100% | PASS |
| Step 5 小規模LLM | 検証 PPL | 600 以下 かつ bigram 未満 | 558.7（bigram 629.0） | PASS |
| Step 6 追加学習 | 対象分野 PPL の改善率 | 50% 以上 | 96.8%（1115.3 → 35.9） | PASS |
| Step 6 追加学習 | 忘却（元文章 PPL の悪化） | +30% 以内 | +27.7%（565.1 → 722.0） | PASS |
| スマホ版 CharLM | 教科書内 PPL | 20 以下 | 14.6（600回学習時点） | PASS |
| スマホ版 CharLM | 次文字正解率 top-1 | 50% 以上 | 63.8%（600回学習時点） | PASS |

補足:

- Step 2 の PPL 41.1 は学習データ内での値。検証データでは 181.1 になる（未学習の文章は難しい、という正直な差）
- Step 5 の bigram 629.0 は Step 5 の分割条件での値。Step 2 の検証 PPL 181.1 とはコーパス・分割が違うため直接比べない
- スマホ版は教科書自体で学習・評価するため暗記を含む。到達の目安として使う
- スマホ版の自動学習は **300回ごとに定期評価**を行い、PPL・正解率・最良PPL をその場で確認できる（学習ページは履歴表示、chat は最新評価を表示）
- スマホ版の自動学習に**回数の上限はない**（止めるまで学習を続ける）。学習ページでは定期評価が完了するたびに、その時点の重みと評価ログを GitHub へ自動登録する（PAT 設定時のみ。あわせて停止時にも登録する）

## 実行方法

```bash
python3 07_evaluation/evaluate.py   # Step 1 / 2 / 4 を実測し、判定と results.json を出力
```

- Step 3 / 5 / 6 は torch モデルのため、各 `train.py` の検証値で上表の基準に照らす
- スマホ版は学習ページに評価（PPL・正解率）を表示する（`CharLM.evaluate()`）
