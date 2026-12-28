//! 行列（row-major の Vec<f32>）と、その積。外部クレートなし。
//! 積は行方向に分割して std::thread で並列化する（このVMは4コア）。
use crate::Rng;

#[derive(Clone, Debug)]
pub struct Mat {
    pub rows: usize,
    pub cols: usize,
    pub data: Vec<f32>,
}

impl Mat {
    pub fn zeros(rows: usize, cols: usize) -> Self {
        Mat { rows, cols, data: vec![0.0; rows * cols] }
    }
    pub fn randn(rows: usize, cols: usize, scale: f32, rng: &mut Rng) -> Self {
        let mut m = Mat::zeros(rows, cols);
        for v in m.data.iter_mut() {
            *v = rng.randn() * scale;
        }
        m
    }
    pub fn fill(&mut self, v: f32) {
        for x in self.data.iter_mut() {
            *x = v;
        }
    }
    #[inline]
    pub fn get(&self, r: usize, c: usize) -> f32 {
        self.data[r * self.cols + c]
    }
    #[inline]
    pub fn set(&mut self, r: usize, c: usize, v: f32) {
        self.data[r * self.cols + c] = v;
    }
    pub fn add_assign(&mut self, other: &Mat) {
        for (a, b) in self.data.iter_mut().zip(other.data.iter()) {
            *a += b;
        }
    }
}

fn threads() -> usize {
    std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1)
}

/// C = A * B
pub fn matmul(a: &Mat, b: &Mat) -> Mat {
    let mut c = Mat::zeros(a.rows, b.cols);
    matmul_into(a, b, &mut c, false);
    c
}

/// C (+)= A * B（add=true で加算）
pub fn matmul_into(a: &Mat, b: &Mat, c: &mut Mat, add: bool) {
    assert_eq!(a.cols, b.rows);
    assert_eq!(c.rows, a.rows);
    assert_eq!(c.cols, b.cols);
    if !add {
        c.fill(0.0);
    }
    let m = a.rows;
    let n = b.cols;
    let k = a.cols;
    let nt = threads().min(m.max(1));
    // 小さい行列ではスレッド生成の方が高いので直列にする
    if nt <= 1 || m < 8 || (m as u64 * n as u64 * k as u64) < 300_000 {
        matmul_rows(&a.data, &b.data, &mut c.data, 0, m, k, n);
        return;
    }
    let chunk = m.div_ceil(nt);
    std::thread::scope(|s| {
        let mut rest_c: &mut [f32] = &mut c.data;
        let mut r0 = 0usize;
        while r0 < m {
            let r1 = (r0 + chunk).min(m);
            let (part, rest) = rest_c.split_at_mut((r1 - r0) * n);
            rest_c = rest;
            let adata = &a.data;
            let bdata = &b.data;
            s.spawn(move || {
                matmul_rows(adata, bdata, part, r0, r1, k, n);
            });
            r0 = r1;
        }
    });
}

fn matmul_rows(adata: &[f32], bdata: &[f32], cdata: &mut [f32], r0: usize, r1: usize, k: usize, n: usize) {
    // i-k-j 順: B の行を連続アクセスし、C の行へ累積する
    for i in r0..r1 {
        let arow = &adata[i * k..(i + 1) * k];
        let crow = &mut cdata[(i - r0) * n..(i - r0 + 1) * n];
        for kk in 0..k {
            let av = arow[kk];
            if av == 0.0 {
                continue;
            }
            let brow = &bdata[kk * n..(kk + 1) * n];
            for j in 0..n {
                crow[j] += av * brow[j];
            }
        }
    }
}

/// C = A^T * B（A を転置して通常の積に帰着させる。ストライドアクセス回避）
pub fn matmul_tn(a: &Mat, b: &Mat) -> Mat {
    assert_eq!(a.rows, b.rows);
    let mut at = Mat::zeros(a.cols, a.rows);
    for r in 0..a.rows {
        for c in 0..a.cols {
            at.data[c * a.rows + r] = a.data[r * a.cols + c];
        }
    }
    matmul(&at, b)
}

/// C = A * B^T
pub fn matmul_nt(a: &Mat, b: &Mat) -> Mat {
    assert_eq!(a.cols, b.cols);
    let mut c = Mat::zeros(a.rows, b.rows);
    for i in 0..a.rows {
        for j in 0..b.rows {
            let mut s = 0.0f32;
            for kk in 0..a.cols {
                s += a.data[i * a.cols + kk] * b.data[j * b.cols + kk];
            }
            c.data[i * c.cols + j] = s;
        }
    }
    c
}
