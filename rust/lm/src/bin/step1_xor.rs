//! Step 1: ニューラルネット手書き（XOR）。Python 版 train_xor.py の Rust 移植。
//! 入力2 -> 隠れ8（sigmoid）-> 出力1（sigmoid）、逆伝播は手書き、学習率1.0、3000 epoch。
use nobunaga_lm::mat::Mat;
use nobunaga_lm::Rng;

fn sigmoid(x: f32) -> f32 {
    1.0 / (1.0 + (-x).exp())
}

fn main() {
    let mut rng = Rng::new(0);
    // 教師データ
    let x = Mat { rows: 4, cols: 2, data: vec![0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 1.0, 1.0] };
    let y = [0.0f32, 1.0, 1.0, 0.0];
    let mut w1 = Mat::randn(2, 8, 0.5, &mut rng);
    let mut b1 = Mat::zeros(1, 8);
    let mut w2 = Mat::randn(8, 1, 0.5, &mut rng);
    let mut b2 = Mat::zeros(1, 1);

    for epoch in 0..3000 {
        // 順伝播
        let mut h = nobunaga_lm::mat::matmul(&x, &w1);
        for i in 0..h.data.len() {
            h.data[i] = sigmoid(h.data[i] + b1.data[i % 8]);
        }
        let mut out = nobunaga_lm::mat::matmul(&h, &w2);
        for i in 0..out.data.len() {
            out.data[i] = sigmoid(out.data[i] + b2.data[0]);
        }
        let loss: f32 = (0..4).map(|i| (out.data[i] - y[i]).powi(2)).sum::<f32>() / 4.0;
        if epoch % 1000 == 0 {
            println!("epoch {:4}  loss {:.4}", epoch, loss);
        }
        // 逆伝播（Python 版と同じ形: d_out は平均化しない）
        let mut d_out = vec![0.0f32; 4];
        for i in 0..4 {
            d_out[i] = (out.data[i] - y[i]) * out.data[i] * (1.0 - out.data[i]);
        }
        let mut dw2 = Mat::zeros(8, 1);
        for j in 0..8 {
            for i in 0..4 {
                dw2.data[j] += h.data[i * 8 + j] * d_out[i];
            }
        }
        let db2: f32 = d_out.iter().sum();
        let mut dh = Mat::zeros(4, 8);
        for i in 0..4 {
            for j in 0..8 {
                dh.data[i * 8 + j] = d_out[i] * w2.data[j] * h.data[i * 8 + j] * (1.0 - h.data[i * 8 + j]);
            }
        }
        let mut dw1 = Mat::zeros(2, 8);
        for k in 0..2 {
            for j in 0..8 {
                for i in 0..4 {
                    dw1.data[k * 8 + j] += x.data[i * 2 + k] * dh.data[i * 8 + j];
                }
            }
        }
        let mut db1 = Mat::zeros(1, 8);
        for j in 0..8 {
            for i in 0..4 {
                db1.data[j] += dh.data[i * 8 + j];
            }
        }
        let lr = 1.0f32;
        for i in 0..w2.data.len() {
            w2.data[i] -= lr * dw2.data[i];
        }
        b2.data[0] -= lr * db2;
        for i in 0..w1.data.len() {
            w1.data[i] -= lr * dw1.data[i];
        }
        for j in 0..8 {
            b1.data[j] -= lr * db1.data[j];
        }
    }
    // 予測
    let mut h = nobunaga_lm::mat::matmul(&x, &w1);
    for i in 0..h.data.len() {
        h.data[i] = sigmoid(h.data[i] + b1.data[i % 8]);
    }
    let mut out = nobunaga_lm::mat::matmul(&h, &w2);
    for i in 0..out.data.len() {
        out.data[i] = sigmoid(out.data[i] + b2.data[0]);
    }
    println!("\n予測 (0.5以上=1):");
    let mut ok = true;
    for i in 0..4 {
        let pred = if out.data[i] >= 0.5 { 1 } else { 0 };
        if pred != y[i] as i32 {
            ok = false;
        }
        println!(
            "  [{}, {}] -> {:.3}  (正解 {})",
            x.data[i * 2] as i32,
            x.data[i * 2 + 1] as i32,
            out.data[i],
            y[i] as i32
        );
    }
    println!("XOR 全問正解: {}", ok);
    assert!(ok, "XOR を学習できなかった");
}
