//! Step 4: BPE トークナイザ（Python 版 tokenizer.py の Rust 移植）。
//! 使い方: step4_bpe [コーパスパス] [合体回数]
use nobunaga_lm::bpe::Bpe;
use std::collections::HashMap;

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "../data/corpus.txt".to_string());
    let num_merges: usize = std::env::args().nth(2).and_then(|s| s.parse().ok()).unwrap_or(300);
    let text = std::fs::read_to_string(&path).expect("コーパスを読めない");
    let tk = Bpe::train(&text, num_merges);
    let nchars = text.chars().count();
    println!("学習データ: {} ({}文字)", path, nchars);
    println!(
        "語彙数: {} (1文字 {}種 + 合体 {}回)",
        tk.vocab_size(),
        tk.vocab_size() - tk.merges.len() - 1,
        tk.merges.len()
    );
    let ids = tk.encode(&text);
    println!(
        "圧縮: {}文字 -> {}トークン ({:.2} トークン/文字)",
        nchars,
        ids.len(),
        ids.len() as f32 / nchars as f32
    );
    let ok = tk.decode(&ids) == text;
    println!("往復一致 (元に戻るか): {}", ok);
    assert!(ok);
    // よく使われる合体トークン
    let toks = tk.tokenize_ids(&text);
    let mut freq: HashMap<u32, usize> = HashMap::new();
    for t in toks {
        *freq.entry(t).or_insert(0) += 1;
    }
    let mut long: Vec<(String, usize)> = freq
        .iter()
        .map(|(id, c)| (tk.vocab[*id as usize].clone(), *c))
        .filter(|(t, _)| t.chars().count() >= 2)
        .collect();
    long.sort_by(|a, b| b.1.cmp(&a.1));
    long.truncate(20);
    println!("\nよく使われる合体トークン:");
    println!(
        "  {}",
        long.iter().map(|(t, c)| format!("{}×{}", t, c)).collect::<Vec<_>>().join(" / ")
    );
    // 分割例
    let samples = [
        "人工知能は人間の知能を機械で再現する技術である。",
        "学習させる方法を学ぶ。",
    ];
    println!("\n分割例:");
    for s in samples {
        let toks: Vec<String> = tk.tokenize_ids(s).iter().map(|id| tk.vocab[*id as usize].clone()).collect();
        let back = tk.decode(&tk.encode(s));
        println!("  {}\n    -> {}  (往復一致: {})", s, toks.join(" | "), back == s);
    }
    tk.save("merges.json").expect("保存失敗");
    println!("\n学習結果を merges.json に保存した (load で再利用できる)");
    // 保存・再読込の往復確認
    let tk2 = Bpe::load("merges.json").expect("再読込失敗");
    assert_eq!(tk2.encode(&text), ids);
    println!("保存・再読込後の encode 一致: true");
}
