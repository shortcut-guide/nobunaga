//! nobunaga Rust 版ライブラリ。
//! 外部クレートは使わない（依存ゼロ）。乱数・行列演算・BPE・Transformer の
//! 順伝播/逆伝播まで全部手書きするのが、この教材の「0から作る」原則。
pub mod bpe;
pub mod charlm;
pub mod mat;
pub mod transformer;

/// 再現性のある乱数（SplitMix64 + Box-Muller の正規乱数）。
pub struct Rng {
    state: u64,
    spare: Option<f32>,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng { state: seed ^ 0x9E37_79B9_7F4A_7C15, spare: None }
    }
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// [0, 1) の一様乱数
    pub fn next_f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }
    /// 標準正規乱数
    pub fn randn(&mut self) -> f32 {
        if let Some(v) = self.spare.take() {
            return v;
        }
        let u1 = (self.next_f32() as f64).max(1e-12);
        let u2 = self.next_f32() as f64;
        let r = (-2.0 * u1.ln()).sqrt();
        let th = 2.0 * std::f64::consts::PI * u2;
        self.spare = Some((r * th.sin()) as f32);
        (r * th.cos()) as f32
    }
}

/// 誤差関数 erf の近似（Abramowitz & Stegun 7.1.26、精度 1e-7 級）。
/// PyTorch の GELU（erf 形）と同じ形を保つために使う。
pub fn erf(x: f32) -> f32 {
    let x = x as f64;
    let sign = if x < 0.0 { -1.0 } else { 1.0 };
    let x = x.abs();
    let t = 1.0 / (1.0 + 0.3275911 * x);
    let y = 1.0
        - (((((1.061405429 * t - 1.453152027) * t) + 1.421413741) * t - 0.284496736) * t
            + 0.254829592)
            * t
            * (-x * x).exp();
    (sign * y) as f32
}

pub fn gelu(x: f32) -> f32 {
    0.5 * x * (1.0 + erf(x / std::f32::consts::SQRT_2))
}

pub fn gelu_grad(x: f32) -> f32 {
    let phi = (x / std::f32::consts::SQRT_2).powi(2);
    let cdf = 0.5 * (1.0 + erf(x / std::f32::consts::SQRT_2));
    let pdf = (-phi).exp() / (2.0 * std::f32::consts::PI).sqrt();
    cdf + x * pdf
}
