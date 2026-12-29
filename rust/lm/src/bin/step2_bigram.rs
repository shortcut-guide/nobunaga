//! Step 2: bigram（前の1文字から次の文字を予測）。Python 版 bigram.py の Rust 移植。
//! ラプラス平滑化（+1）で数え、全データで perplexity を測る（Python 版と同条件）。
use nobunaga_lm::Rng;
use std::collections::HashMap;

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "../data/sample.txt".to_string());
    let text = std::fs::read_to_string(&path).expect("コーパスを読めない");
    let chars_text: Vec<char> = text.chars().collect();
    let mut chars: Vec<char> = chars_text.clone();
    chars.sort_unstable();
    chars.dedup();
    let v = chars.len();
    let stoi: HashMap<char, usize> = chars.iter().enumerate().map(|(i, c)| (*c, i)).collect();
    let ids: Vec<usize> = chars_text.iter().map(|c| stoi[c]).collect();
    println!("文字数 {} / 語彙 {}", chars_text.len(), v);
    // ペアを数える (+1 平滑化)
    let mut n = vec![vec![1.0f64; v]; v];
    for w in ids.windows(2) {
        n[w[0]][w[1]] += 1.0;
    }
    let mut p = vec![vec![0.0f64; v]; v];
    for i in 0..v {
        let sum: f64 = n[i].iter().sum();
        for j in 0..v {
            p[i][j] = n[i][j] / sum;
        }
    }
    let mut nll = 0.0f64;
    for w in ids.windows(2) {
        nll += -p[w[0]][w[1]].ln();
    }
    nll /= (ids.len() - 1) as f64;
    println!("平均負の対数尤度: {:.3}  (perplexity {:.1})", nll, nll.exp());
    // 生成
    let mut rng = Rng::new(0);
    let mut cur = stoi.get(&'。').copied().unwrap_or(0);
    let mut out = String::new();
    for _ in 0..200 {
        let mut r = rng.next_f32() as f64;
        let mut next = v - 1;
        for (j, &pj) in p[cur].iter().enumerate() {
            r -= pj;
            if r <= 0.0 {
                next = j;
                break;
            }
        }
        cur = next;
        out.push(chars[cur]);
    }
    println!("\n生成サンプル:\n{}", out);
}
