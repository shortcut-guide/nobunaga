//! Step 3: ミニ Transformer（文字レベル）。Python 版 03_mini_transformer/train.py の Rust 移植。
//! 設定は Python 版と同じ: 埋め込み96 / 4ヘッド / 2層 / block 64 / batch 16 /
//! 400ステップ / lr 0.003（AdamW・cosine）。評価は学習データ全体（Python 版と同条件、
//! 過学習を含む数値である点も同じ）。
use nobunaga_lm::transformer::{train_model, Config, Model, TrainOpts};
use nobunaga_lm::Rng;
use std::collections::HashMap;

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "../data/corpus.txt".to_string());
    let steps: usize = std::env::args().nth(2).and_then(|s| s.parse().ok()).unwrap_or(400);
    let text = std::fs::read_to_string(&path).expect("コーパスを読めない");
    let chars_text: Vec<char> = text.chars().collect();
    let mut chars: Vec<char> = chars_text.clone();
    chars.sort_unstable();
    chars.dedup();
    let stoi: HashMap<char, u32> = chars.iter().enumerate().map(|(i, c)| (*c, i as u32)).collect();
    let ids: Vec<u32> = chars_text.iter().map(|c| stoi[c]).collect();
    println!("コーパス: {}文字 / 語彙 {}文字", ids.len(), chars.len());

    let cfg = Config { vocab: chars.len(), block: 64, n_embd: 96, n_head: 4, n_layer: 2, dropout: 0.0 };
    let mut rng = Rng::new(0);
    let mut model = Model::new(cfg, &mut rng);
    println!("パラメータ数: {}", model.param_count());
    let opts = TrainOpts { batch: 16, steps, lr: 0.003, wd: 0.1, eval_every: 100, patience: usize::MAX, log_every: 100 };
    let res = train_model(&mut model, &ids, None, &opts, 0);
    let full = model.eval_full_loss(&ids);
    println!(
        "学習時間: {:.0}秒 / 全データ loss {:.4} (perplexity {:.1})",
        res.seconds,
        full,
        full.exp()
    );
    // bigram（文字、全データ、+1平滑化）との比較
    let v = chars.len();
    let bg = {
        let mut n = vec![vec![1.0f64; v]; v];
        for w in ids.windows(2) {
            n[w[0] as usize][w[1] as usize] += 1.0;
        }
        let mut nll = 0.0f64;
        for w in ids.windows(2) {
            let (a, b) = (w[0] as usize, w[1] as usize);
            let s: f64 = n[a].iter().sum();
            nll += -(n[a][b] / s).ln();
        }
        (nll / (ids.len() - 1) as f64).exp()
    };
    println!("bigram perplexity（同条件）: {:.1}", bg);
    // 生成
    let prompt_text = "人工知能は";
    let prompt: Vec<u32> = prompt_text.chars().map(|c| stoi[&c]).collect();
    let mut gen_rng = Rng::new(42);
    let out = model.generate(&prompt, 120, 0.8, &mut gen_rng);
    let s: String = out.iter().map(|id| chars[*id as usize]).collect();
    println!("\n生成サンプル（プロンプト「{}」）:\n{}", prompt_text, s);
}
