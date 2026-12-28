//! スマホ版 CharLM（JS 版 model.js の CharLM と同構成）の Rust 移植。
//! context=3 の文字埋め込みを連結し、tanh 隠れ層1層の MLP で次の文字を予測する。
//! 逆伝播は手書き、最適化は Adam（JS 版と同じ）。
use crate::mat::Mat;
use crate::Rng;

pub struct CharLm {
    pub context: usize,
    pub emb_dim: usize,
    pub hidden: usize,
    pub chars: Vec<char>,
    pub ids: Vec<u32>,
    pub c: Mat,  // V x D
    pub w1: Mat, // (context*D) x H
    pub b1: Mat, // 1 x H
    pub w2: Mat, // H x V
    pub b2: Mat, // 1 x V
    pub step: u64,
    adam_m: Vec<Mat>,
    adam_v: Vec<Mat>,
}

impl CharLm {
    pub fn new(text: &str, seed: u64) -> CharLm {
        Self::with_opts(text, 3, 24, 128, seed)
    }

    pub fn with_opts(text: &str, context: usize, emb_dim: usize, hidden: usize, seed: u64) -> CharLm {
        let mut chars: Vec<char> = text.chars().collect();
        chars.sort_unstable();
        chars.dedup();
        let v = chars.len();
        let ids: Vec<u32> = text
            .chars()
            .map(|ch| chars.binary_search(&ch).unwrap() as u32)
            .collect();
        let mut rng = Rng::new(seed);
        let d = emb_dim;
        let h = hidden;
        let in_dim = context * d;
        let cmat = Mat::randn(v, d, 1.0, &mut rng);
        let w1 = Mat::randn(in_dim, h, (2.0 / in_dim as f32).sqrt(), &mut rng);
        let b1 = Mat::zeros(1, h);
        let w2 = Mat::randn(h, v, (2.0 / h as f32).sqrt(), &mut rng);
        let b2 = Mat::zeros(1, v);
        let mk = |m: &Mat| Mat::zeros(m.rows, m.cols);
        let adam_m = vec![mk(&cmat), mk(&w1), mk(&b1), mk(&w2), mk(&b2)];
        let adam_v = vec![mk(&cmat), mk(&w1), mk(&b1), mk(&w2), mk(&b2)];
        CharLm {
            context,
            emb_dim,
            hidden,
            chars,
            ids,
            c: cmat,
            w1,
            b1,
            w2,
            b2,
            step: 0,
            adam_m,
            adam_v,
        }
    }

    pub fn vocab_size(&self) -> usize {
        self.chars.len()
    }

    pub fn param_count(&self) -> usize {
        self.c.data.len() + self.w1.data.len() + self.b1.data.len() + self.w2.data.len() + self.b2.data.len()
    }

    /// 1ステップ（バッチ32、Adam）。JS 版 trainStep と同じ計算。
    pub fn train_step(&mut self, batch_size: usize, lr: f32, rng: &mut Rng) -> f32 {
        let (d, h, v, ctx) = (self.emb_dim, self.hidden, self.vocab_size(), self.context);
        let in_dim = ctx * d;
        let n = self.ids.len();
        // バッチ抽出
        let mut xs: Vec<Vec<u32>> = Vec::with_capacity(batch_size);
        let mut ys: Vec<u32> = Vec::with_capacity(batch_size);
        for _ in 0..batch_size {
            let i = ctx + rng.below(n - ctx);
            xs.push(self.ids[i - ctx..i].to_vec());
            ys.push(self.ids[i]);
        }
        let b = batch_size;
        // 順伝播
        let mut emb = Mat::zeros(b, in_dim);
        for i in 0..b {
            for (pos, &id) in xs[i].iter().enumerate() {
                for j in 0..d {
                    emb.data[i * in_dim + pos * d + j] = self.c.data[id as usize * d + j];
                }
            }
        }
        let mut h_pre = crate::mat::matmul(&emb, &self.w1);
        for i in 0..b {
            for j in 0..h {
                h_pre.data[i * h + j] += self.b1.data[j];
            }
        }
        let mut hact = h_pre.clone();
        for x in hact.data.iter_mut() {
            *x = x.tanh();
        }
        let mut logits = crate::mat::matmul(&hact, &self.w2);
        for i in 0..b {
            for j in 0..v {
                logits.data[i * v + j] += self.b2.data[j];
            }
        }
        // softmax + loss
        let mut probs = logits.clone();
        let mut loss = 0.0f32;
        for i in 0..b {
            let mx = probs.data[i * v..(i + 1) * v].iter().cloned().fold(f32::NEG_INFINITY, f32::max);
            let mut sum = 0.0f32;
            for j in 0..v {
                let e = (probs.data[i * v + j] - mx).exp();
                probs.data[i * v + j] = e;
                sum += e;
            }
            for j in 0..v {
                probs.data[i * v + j] /= sum;
            }
            loss += -(probs.data[i * v + ys[i] as usize]).ln();
        }
        loss /= b as f32;
        // 逆伝播
        let mut dlogits = probs;
        for i in 0..b {
            for j in 0..v {
                dlogits.data[i * v + j] /= b as f32;
            }
            dlogits.data[i * v + ys[i] as usize] -= 1.0 / b as f32;
        }
        let dw2 = crate::mat::matmul_tn(&hact, &dlogits);
        let mut db2 = Mat::zeros(1, v);
        for i in 0..b {
            for j in 0..v {
                db2.data[j] += dlogits.data[i * v + j];
            }
        }
        let dh = crate::mat::matmul(&dlogits, &crate::transformer::transpose(&self.w2));
        let mut dh_pre = dh.clone();
        for i in 0..dh_pre.data.len() {
            dh_pre.data[i] *= 1.0 - hact.data[i] * hact.data[i];
        }
        let dw1 = crate::mat::matmul_tn(&emb, &dh_pre);
        let mut db1 = Mat::zeros(1, h);
        for i in 0..b {
            for j in 0..h {
                db1.data[j] += dh_pre.data[i * h + j];
            }
        }
        let demb = crate::mat::matmul(&dh_pre, &crate::transformer::transpose(&self.w1));
        let mut dc = Mat::zeros(v, d);
        for i in 0..b {
            for (pos, &id) in xs[i].iter().enumerate() {
                for j in 0..d {
                    dc.data[id as usize * d + j] += demb.data[i * in_dim + pos * d + j];
                }
            }
        }
        // Adam
        self.step += 1;
        let grads = [dc, dw1, db1, dw2, db2];
        let params = [&mut self.c, &mut self.w1, &mut self.b1, &mut self.w2, &mut self.b2];
        let (b1a, b2a, eps) = (0.9f32, 0.999f32, 1e-8f32);
        let bc1 = 1.0 - b1a.powi(self.step as i32);
        let bc2 = 1.0 - b2a.powi(self.step as i32);
        for (idx, (p, g)) in params.into_iter().zip(grads.iter()).enumerate() {
            let m = &mut self.adam_m[idx];
            let vv = &mut self.adam_v[idx];
            for i in 0..p.data.len() {
                m.data[i] = b1a * m.data[i] + (1.0 - b1a) * g.data[i];
                vv.data[i] = b2a * vv.data[i] + (1.0 - b2a) * g.data[i] * g.data[i];
                let mh = m.data[i] / bc1;
                let vh = vv.data[i] / bc2;
                p.data[i] -= lr * mh / (vh.sqrt() + eps);
            }
        }
        loss
    }

    /// 生成（貪欲ではなく temperature サンプリング）
    pub fn generate(&self, prompt: &str, max_new: usize, temperature: f32, rng: &mut Rng) -> String {
        let (d, h, v) = (self.emb_dim, self.hidden, self.vocab_size());
        let mut ids: Vec<u32> = prompt
            .chars()
            .filter_map(|ch| self.chars.binary_search(&ch).ok().map(|i| i as u32))
            .collect();
        let mut out: Vec<char> = prompt.chars().collect();
        for _ in 0..max_new {
            if ids.len() < self.context {
                break;
            }
            let ctx_ids = &ids[ids.len() - self.context..];
            let mut emb = vec![0.0f32; self.context * d];
            for (pos, &id) in ctx_ids.iter().enumerate() {
                emb[pos * d..(pos + 1) * d].copy_from_slice(&self.c.data[id as usize * d..(id as usize + 1) * d]);
            }
            let mut logits = vec![0.0f32; v];
            let mut hact = vec![0.0f32; h];
            for j in 0..h {
                let mut s = self.b1.data[j];
                for k in 0..emb.len() {
                    s += emb[k] * self.w1.data[k * h + j];
                }
                hact[j] = s.tanh();
            }
            for j in 0..v {
                let mut s = self.b2.data[j];
                for k in 0..h {
                    s += hact[k] * self.w2.data[k * v + j];
                }
                logits[j] = s;
            }
            let mx = logits.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
            let mut probs: Vec<f32> = logits.iter().map(|x| ((x - mx) / temperature).exp()).collect();
            let sum: f32 = probs.iter().sum();
            for p in probs.iter_mut() {
                *p /= sum;
            }
            let mut r = rng.next_f32();
            let mut next = v - 1;
            for (i, p) in probs.iter().enumerate() {
                r -= p;
                if r <= 0.0 {
                    next = i;
                    break;
                }
            }
            ids.push(next as u32);
            out.push(self.chars[next]);
        }
        out.into_iter().collect()
    }

    /// 重みの保存（独自バイナリ形式: magic + 各行列の rows/cols + f32 列）
    pub fn save_weights(&self) -> Vec<u8> {
        let mut buf = Vec::new();
        buf.extend_from_slice(b"NOBUCLM1");
        // chars（語彙）を UTF-8 で保存
        let chars_str: String = self.chars.iter().collect();
        buf.extend_from_slice(&(chars_str.len() as u32).to_le_bytes());
        buf.extend_from_slice(chars_str.as_bytes());
        for m in [&self.c, &self.w1, &self.b1, &self.w2, &self.b2] {
            buf.extend_from_slice(&(m.rows as u32).to_le_bytes());
            buf.extend_from_slice(&(m.cols as u32).to_le_bytes());
            for x in &m.data {
                buf.extend_from_slice(&x.to_le_bytes());
            }
        }
        buf
    }

    pub fn load_weights(&mut self, buf: &[u8]) -> Result<(), String> {
        if &buf[0..8] != b"NOBUCLM1" {
            return Err("bad magic".into());
        }
        let mut pos = 8usize;
        let rd = |buf: &[u8], pos: &mut usize| -> u32 {
            let v = u32::from_le_bytes(buf[*pos..*pos + 4].try_into().unwrap());
            *pos += 4;
            v
        };
        let clen = rd(buf, &mut pos) as usize;
        let chars_str = String::from_utf8(buf[pos..pos + clen].to_vec()).map_err(|e| e.to_string())?;
        pos += clen;
        let chars: Vec<char> = chars_str.chars().collect();
        if chars != self.chars {
            return Err("語彙が一致しない".into());
        }
        for m in [&mut self.c, &mut self.w1, &mut self.b1, &mut self.w2, &mut self.b2] {
            let rows = rd(buf, &mut pos) as usize;
            let cols = rd(buf, &mut pos) as usize;
            if rows != m.rows || cols != m.cols {
                return Err("形状が一致しない".into());
            }
            for i in 0..rows * cols {
                m.data[i] = f32::from_le_bytes(buf[pos..pos + 4].try_into().unwrap());
                pos += 4;
            }
        }
        Ok(())
    }
}
