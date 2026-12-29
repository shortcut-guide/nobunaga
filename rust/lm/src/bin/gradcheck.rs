//! 勾配チェック: 手書き逆伝播の解析勾配と数値勾配を比べる検証専用 bin。
//! f32 では個別パラメータの中心差分がノイズ床（~1e-4）に埋もれるため、
//! ランダム方向への方向微分で全体を検証する（解析 = Σ g_i d_i、
//! 数値 = (L(w+eps*d) - L(w-eps*d)) / 2eps）。
use nobunaga_lm::transformer::{Config, Model};
use nobunaga_lm::Rng;

fn loss_of(model: &Model, ids: &[u32], targets: &[u32], cfg: &Config) -> f32 {
    let mut rng = Rng::new(5);
    let cache = model.forward(ids, false, &mut rng);
    nobunaga_lm::transformer::cross_entropy(&cache.logits, targets, cfg.vocab)
}

fn main() {
    let cfg = Config { vocab: 11, block: 8, n_embd: 16, n_head: 2, n_layer: 2, dropout: 0.0 };
    let mut rng = Rng::new(42);
    let mut model = Model::new(cfg, &mut rng);
    let ids: Vec<u32> = vec![1, 3, 5, 2, 7, 9, 4, 6];
    let targets: Vec<u32> = vec![3, 5, 2, 7, 9, 4, 6, 10];
    model.zero_grad();
    let loss = model.loss_and_backward(&ids, &targets, &mut rng);
    println!("loss {:.6}", loss);
    let grads: Vec<Vec<f32>> = model.params.iter().map(|p| p.g.data.clone()).collect();
    let base: Vec<Vec<f32>> = model.params.iter().map(|p| p.w.data.clone()).collect();
    let eps = 0.02f32;
    let mut worst = 0.0f32;
    for trial in 0..5 {
        // ランダム方向
        let mut dir_rng = Rng::new(1000 + trial);
        let dirs: Vec<Vec<f32>> = base
            .iter()
            .map(|p| p.iter().map(|_| dir_rng.randn()).collect())
            .collect();
        let analytic: f32 = grads
            .iter()
            .zip(dirs.iter())
            .map(|(g, d)| g.iter().zip(d.iter()).map(|(a, b)| a * b).sum::<f32>())
            .sum();
        let set = |model: &mut Model, sign: f32| {
            for (pi, p) in model.params.iter_mut().enumerate() {
                for i in 0..p.w.data.len() {
                    p.w.data[i] = base[pi][i] + sign * eps * dirs[pi][i];
                }
            }
        };
        set(&mut model, 1.0);
        let lp = loss_of(&model, &ids, &targets, &cfg);
        set(&mut model, -1.0);
        let lm = loss_of(&model, &ids, &targets, &cfg);
        set(&mut model, 0.0);
        let numeric = (lp - lm) / (2.0 * eps);
        let rel = (analytic - numeric).abs() / (analytic.abs() + numeric.abs() + 1e-6);
        worst = worst.max(rel);
        println!(
            "方向 {}: 解析 {:.5} 数値 {:.5} 相対誤差 {:.5}",
            trial, analytic, numeric, rel
        );
    }
    println!("方向微分チェック 5 方向 / 最大相対誤差 {:.5}", worst);
    assert!(worst < 0.02, "勾配が数値勾配と一致しない");
    println!("勾配チェック合格");
}
