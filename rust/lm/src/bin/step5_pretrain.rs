//! Step 5: 小規模 LLM の事前学習（BPE + Transformer）。
//! Python 版 05_small_llm/train.py（および train_phase*.py）の Rust 移植。
//! 引数で構成を切り替え、Phase 3 構成（n_embd128/4層/語彙4001/block128）でも学習できる。
//!
//! 使い方例（Step 5 既定 = Python 版 v2 と同条件）:
//!   step5_pretrain --corpus ../data/corpus.txt --merges 300
//! 使い方例（Phase 3）:
//!   step5_pretrain --train ../data/corpus_v2_train.txt --val ../data/corpus_v2_val.txt \
//!     --tokenizer ../04_bpe_tokenizer/tokenizer_v2phase3.json \
//!     --n-embd 128 --n-layer 4 --block 128 --steps 4000 --patience 8
use nobunaga_lm::bpe::Bpe;
use nobunaga_lm::transformer::{token_bigram_val_ppl, train_model, Config, Model, TrainOpts};
use nobunaga_lm::Rng;

fn arg(name: &str) -> Option<String> {
    let args: Vec<String> = std::env::args().collect();
    args.windows(2).find(|w| w[0] == name).map(|w| w[1].clone())
}
fn argf(name: &str, default: f32) -> f32 {
    arg(name).and_then(|s| s.parse().ok()).unwrap_or(default)
}
fn argi(name: &str, default: usize) -> usize {
    arg(name).and_then(|s| s.parse().ok()).unwrap_or(default)
}

fn main() {
    // ---- データ ----
    let (train_text, val_text) = if let (Some(tr), Some(va)) = (arg("--train"), arg("--val")) {
        (
            std::fs::read_to_string(&tr).expect("学習用を読めない"),
            std::fs::read_to_string(&va).expect("評価用を読めない"),
        )
    } else {
        let corpus_path = arg("--corpus").unwrap_or_else(|| "../data/corpus.txt".to_string());
        let text = std::fs::read_to_string(&corpus_path).expect("コーパスを読めない");
        let chars: Vec<char> = text.chars().collect();
        let cut = chars.len() * 9 / 10;
        (
            chars[..cut].iter().collect::<String>(),
            chars[cut..].iter().collect::<String>(),
        )
    };
    println!(
        "コーパス: 学習用 {}文字 / 評価用 {}文字",
        train_text.chars().count(),
        val_text.chars().count()
    );
    // ---- トークナイザ ----
    let tk = if let Some(tk_path) = arg("--tokenizer") {
        let tk = Bpe::load(&tk_path).expect("トークナイザを読めない");
        println!("BPE: {} を読み込んだ（語彙 {}）", tk_path, tk.vocab_size());
        tk
    } else {
        let n_uniq = {
            let mut u: Vec<char> = train_text.chars().collect();
            u.sort_unstable();
            u.dedup();
            u.len()
        };
        let merges = if let Some(tv) = arg("--target-vocab") {
            tv.parse::<usize>().unwrap().saturating_sub(n_uniq)
        } else {
            argi("--merges", 300)
        };
        println!("BPE: 学習用のユニーク文字 {}種 -> 合体 {}回", n_uniq, merges);
        let tk = Bpe::train(&train_text, merges);
        println!("BPE: 語彙 {}", tk.vocab_size());
        tk
    };
    if let Some(p) = arg("--save-tokenizer") {
        tk.save(&p).expect("トークナイザ保存失敗");
        println!("BPE: {} に保存", p);
    }
    let train_ids = tk.encode(&train_text);
    let val_ids = tk.encode(&val_text);
    let tpc = train_ids.len() as f32 / train_text.chars().count() as f32;
    println!(
        "BPE: 学習用 {}トークン / 評価用 {}トークン ({:.3} トークン/文字)",
        train_ids.len(),
        val_ids.len(),
        tpc
    );
    // ---- モデル ----
    let cfg = Config {
        vocab: tk.vocab_size(),
        block: argi("--block", 64),
        n_embd: argi("--n-embd", 64),
        n_head: argi("--n-head", 4),
        n_layer: argi("--n-layer", 2),
        dropout: argf("--dropout", 0.2),
    };
    let mut rng = Rng::new(0);
    let mut model = Model::new(cfg, &mut rng);
    println!(
        "モデル: n_embd={} / n_head={} / n_layer={} / block={} / パラメータ数 {}",
        cfg.n_embd,
        cfg.n_head,
        cfg.n_layer,
        cfg.block,
        model.param_count()
    );
    let steps = argi("--steps", 400);
    let opts = TrainOpts {
        batch: argi("--batch", 8),
        steps,
        lr: argf("--lr", 0.002),
        wd: argf("--wd", 0.1),
        eval_every: argi("--eval-every", 50),
        patience: argi("--patience", 4),
        log_every: argi("--log-every", 50),
    };
    let res = train_model(&mut model, &train_ids, Some(&val_ids), &opts, 0);
    // ---- 評価 ----
    let mut eval_rng = Rng::new(999);
    let final_train = model.estimate_loss(&train_ids, 50, &mut eval_rng);
    let bg = token_bigram_val_ppl(&train_ids, &val_ids, tk.vocab_size());
    let val_tpc = val_ids.len() as f32 / val_text.chars().count() as f32;
    let char_ppl = (res.final_val * val_tpc).exp();
    let bg_char_ppl = (bg.ln() * val_tpc).exp();
    println!("\n===== 結果 =====");
    println!("学習時間: {:.0}秒 / 実行ステップ {}", res.seconds, res.steps_done);
    println!("train perplexity: {:.1}", final_train.exp());
    println!(
        "val perplexity: {:.1} (最良 {:.1})",
        res.final_val.exp(),
        res.best_val.exp()
    );
    println!("bigram val perplexity: {:.1}", bg);
    println!(
        "文字単位 val perplexity: {:.1} (bigram {:.1} / トークン/文字 {:.3})",
        char_ppl, bg_char_ppl, val_tpc
    );
    println!("bigram 比: {:.2}倍", bg / res.final_val.exp());
    if let Some(p) = arg("--save") {
        model.save(&p).expect("checkpoint 保存失敗");
        let meta = format!(
            "vocab={}\nblock={}\nn_embd={}\nn_head={}\nn_layer={}\ndropout={}\n",
            cfg.vocab, cfg.block, cfg.n_embd, cfg.n_head, cfg.n_layer, cfg.dropout
        );
        std::fs::write(format!("{}.meta", p), meta).expect("meta 保存失敗");
        println!("学習済みを保存: {}（Rust独自形式）", p);
    }
    // ---- 生成 ----
    let mut gen_rng = Rng::new(42);
    for prompt in ["人工知能は", "むかしむかし", "今日の天気は"] {
        let pids = tk.encode(prompt);
        let out = model.generate(&pids, 120, 0.8, &mut gen_rng);
        println!("\n===== 生成サンプル（プロンプト「{}」、temperature=0.8）=====", prompt);
        println!("{}", tk.decode(&out));
    }
}
