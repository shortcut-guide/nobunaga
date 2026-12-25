# Step 3: ミニ Transformer

Step 2 の bigram が「前の1文字」しか見ないのに対し、Transformer は
Attention で文脈全体を見る。その核となる計算を、出来合いの部品
（`nn.MultiheadAttention` / `nn.Transformer`）を使わず手書きで実装した。

## 実装した部品（train.py）

- 埋め込み（文字埋め込み + 位置埋め込み）
- Scaled Dot-Product Attention を手書き
  - Q・K・V への射影 → 行列積 `Q K^T / sqrt(d)` → causal mask（未来を見ない）
    → softmax → V との加重和
- Multi-Head 化（4ヘッド）
- Transformer Block × 2段：Attention + MLP（GELU）、残差接続、LayerNorm（Pre-Norm）
- 学習後に文章を生成し、同じコーパスで測った bigram と perplexity を比較する

## 依存と実行方法

依存は PyTorch のみ（CPU版で十分）。

```bash
pip install torch --index-url https://download.pytorch.org/whl/cpu
cd 03_mini_transformer
python3 train.py            # 省略時は ../data/corpus.txt で学習する
```

学習データは `../data/corpus.txt`（AI・機械学習をテーマにした自作の日本語文章、
3,841文字／語彙467文字）。

## 設定と実測結果

| 項目 | 値 |
|---|---|
| パラメータ数 | 320,147 |
| 埋め込み次元 / ヘッド数 / Block数 | 96 / 4 / 2 |
| 文脈長（block size）/ バッチ | 64文字 / 16 |
| 学習ステップ / 学習率 | 400 / 0.003（AdamW、cosine減衰） |
| 学習時間 | 186秒（4 vCPU・GPUなしの環境で実測） |

perplexity の比較（同じコーパス・同じ全データ評価、Step 2 と同じ条件）:

| モデル | perplexity |
|---|---|
| bigram（Step 2 の方式） | 101.2 |
| ミニ Transformer（本ステップ） | **1.5**（平均負の対数尤度 0.423） |

注意: どちらの数値も「学習に使った文章そのもの」に対する評価であり、
Transformer 側には過学習（文章の暗記）も含まれている。未知の文章での性能では
ないが、「文脈全体を見るモデルが、直前の1文字だけを見るモデルより遥かに
予測できるようになる」という構造の差を示すには十分な比較である。
学習の全ログは `train_log.txt` に保存してある。

生成サンプル（プロンプト「人工知能は」、temperature=0.8、先頭のみ抜粋）:

> 人工知能は、未来のに対策という場合をかせて、まれる。データを調整モデルに
> 使ってしてしまうデータの量のデータの量は、、データの量の文脈を読むこともる。

文としてはまだ乱れているが、学習データに現れる語彙や言い回しの断片を
組み合わせ始めていることが分かる。まともな文章生成には、はるかに大きな
データとモデルが必要になる（ロードマップ Step 5 以降の話）。

## 実装上の発見

- PyTorch のスレッド数は既定（4）より **1 が最速** だった（実測 719ms/step、
  2スレッドでは 1436ms/step）。小さいモデル + 少ないコア数では、スレッドの
  奪い合いが計算より高くつく。`train.py` では `torch.set_num_threads(1)` を
  明示している。
