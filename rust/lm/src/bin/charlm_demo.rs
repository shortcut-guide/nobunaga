//! スマホ版 CharLM の Rust 実装の動作確認（ネイティブ実行）。
//! 使い方: charlm_demo [コーパスパス] [ステップ数]
use nobunaga_lm::charlm::CharLm;
use nobunaga_lm::Rng;

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "../docs/mobile/data/corpus_ai.txt".to_string());
    let steps: usize = std::env::args().nth(2).and_then(|s| s.parse().ok()).unwrap_or(300);
    let text = std::fs::read_to_string(&path).expect("コーパスを読めない");
    let mut model = CharLm::new(&text, 42);
    println!(
        "CharLM: 語彙 {}文字 / パラメータ {} / 学習データ {}文字",
        model.vocab_size(),
        model.param_count(),
        text.chars().count()
    );
    let mut rng = Rng::new(1234567);
    let mut first = 0.0f32;
    let mut last = 0.0f32;
    for step in 1..=steps {
        let loss = model.train_step(32, 0.01, &mut rng);
        if step == 1 {
            first = loss;
        }
        last = loss;
        if step % 100 == 0 {
            println!("step {:4}  loss {:.4}", step, loss);
        }
    }
    println!("loss: 初回 {:.4} -> 最終 {:.4}", first, last);
    assert!(last < first, "loss が下がらなかった");
    let mut gen_rng = Rng::new(7);
    println!("\n生成サンプル:\n{}", model.generate("人工知能は", 60, 0.8, &mut gen_rng));
    // 重み保存・復元の往復
    let bytes = model.save_weights();
    let mut model2 = CharLm::new(&text, 999);
    model2.load_weights(&bytes).expect("重みの復元に失敗");
    assert_eq!(model2.c.data, model.c.data);
    println!("\n重みの保存・復元: 一致（{} バイト）", bytes.len());
}
