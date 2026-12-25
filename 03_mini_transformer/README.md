# Step 3: ミニ Transformer（設計中）

Step 2 の bigram が「前の1文字」しか見ないのに対し、Transformer は
Attention で文脈全体を見る。ここを numpy / PyTorch 最小構成で手書きする。

実装予定の部品:
- 埋め込み (token embedding + position embedding)
- Scaled Dot-Product Attention（Q・K・V を手書き）
- Multi-Head 化、残差接続、LayerNorm
- 文字レベル生成（学習データは ../data/ を拡張）

合格条件:
- CPUで学習が完走する規模（パラメータ数 10万〜100万）
- bigram より perplexity が下がることを数値で示す
