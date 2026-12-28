//! Step 6: 追加学習（ファインチューニング）。Python 版 06_finetune/finetune.py の Rust 移植。
//! 土台 checkpoint（Step 5）に海の文章を追加学習し、適応と忘却を測る。
//! 使い方: step6_finetune --ckpt <step5の保存先> --tokenizer <json> \
//!   --base-text ../data/corpus.txt --ft-text ../data/finetune_sea.txt [--steps 200]
use nobunaga_lm::bpe::Bpe;
use nobunaga_lm::transformer::{train_model, Config, Model, TrainOpts};
use nobunaga_lm::Rng;

fn arg(name: &str) -> Option<String> {
    let args: Vec<String> = std::env::args().collect();
    args.windows(2).find(|w| w[0] == name).map(|w| w[1].clone())
}

fn main() {
    let ckpt = arg("--ckpt").expect("--ckpt が必要");
    let meta = std::fs::read_to_string(format!("{}.meta", ckpt)).expect("meta を読めない");
    let get = |k: &str| -> String {
        meta.lines()
            .find(|l| l.starts_with(k))
            .map(|l| l.split('=').nth(1).unwrap().trim().to_string())
            .unwrap_or_default()
    };
    let cfg = Config {
        vocab: get("vocab").parse().unwrap(),
        block: get("block").parse().unwrap(),
        n_embd: get("n_embd").parse().unwrap(),
        n_head: get("n_head").parse().unwrap(),
        n_layer: get("n_layer").parse().unwrap(),
        dropout: get("dropout").parse().unwrap(),
    };
    let tk_path = arg("--tokenizer").expect("--tokenizer が必要");
    let tk = Bpe::load(&tk_path).expect("トークナイザを読めない");
    assert_eq!(tk.vocab_size(), cfg.vocab, "語彙数が checkpoint と一致しない");
    let mut rng = Rng::new(0);
    let mut model = Model::new(cfg, &mut rng);
    model.load(&ckpt).expect("checkpoint を読めない");
    println!("土台を読み込んだ: {}（語彙 {}、パラメータ {}）", ckpt, cfg.vocab, model.param_count());

    let base_text = std::fs::read_to_string(arg("--base-text").unwrap_or_else(|| "../data/corpus.txt".into())).unwrap();
    let ft_text = std::fs::read_to_string(arg("--ft-text").unwrap_or_else(|| "../data/finetune_sea.txt".into())).unwrap();
    let base_ids = tk.encode(&base_text);
    let ft_ids = tk.encode(&ft_text);
    let unk_rate = ft_ids.iter().filter(|&&id| id == 0).count() as f32 / ft_ids.len() as f32;
    println!(
        "追加データ: {}文字 -> {}トークン（<unk>率 {:.1}%）",
        ft_text.chars().count(),
        ft_ids.len(),
        unk_rate * 100.0
    );
    let sea_before = model.eval_full_loss(&ft_ids);
    let base_before = model.eval_full_loss(&base_ids);
    println!(
        "追加学習の前: 海 perplexity {:.1} / 元文章 perplexity {:.1}",
        sea_before.exp(),
        base_before.exp()
    );
    let steps: usize = arg("--steps").and_then(|s| s.parse().ok()).unwrap_or(200);
    let opts = TrainOpts {
        batch: 8,
        steps,
        lr: 0.0005,
        wd: 0.1,
        eval_every: 50,
        patience: usize::MAX,
        log_every: 50,
    };
    // 追加学習（評価データは海自身。早期終了なしで全ステップ回す）
    let res = train_model(&mut model, &ft_ids, None, &opts, 0);
    println!("追加学習: {:.0}秒", res.seconds);
    let sea_after = model.eval_full_loss(&ft_ids);
    let base_after = model.eval_full_loss(&base_ids);
    println!("\n===== 結果 =====");
    println!(
        "海の文章: perplexity {:.1} -> {:.1}（適応）",
        sea_before.exp(),
        sea_after.exp()
    );
    println!(
        "元の文章: perplexity {:.1} -> {:.1}（忘却）",
        base_before.exp(),
        base_after.exp()
    );
    if let Some(p) = arg("--save") {
        model.save(&p).expect("保存失敗");
        println!("保存: {}", p);
    }
    let mut gen_rng = Rng::new(42);
    let prompt = tk.encode("港町では");
    let out = model.generate(&prompt, 80, 0.8, &mut gen_rng);
    println!("\n生成サンプル（プロンプト「港町では」）:\n{}", tk.decode(&out));
}
