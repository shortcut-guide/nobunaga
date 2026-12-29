//! Step 3/5: ミニ Transformer（Attention 手書き、PyTorch 版 SmallLLM と同構成）。
//! 順伝播のキャッシュを保持し、逆伝播も全て手で書く（自動微分なし）。
//! 構成: Pre-Norm Block（LN -> Attn -> 残差、LN -> MLP(GELU) -> 残差）× N、
//! 最終 LN + 線形ヘッド。Dropout は学習時のみ（マスクをキャッシュして逆伝播）。
use crate::mat::{matmul, matmul_nt, matmul_tn, Mat};
use crate::{gelu, gelu_grad, Rng};

#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub vocab: usize,
    pub block: usize,
    pub n_embd: usize,
    pub n_head: usize,
    pub n_layer: usize,
    pub dropout: f32,
}

/// パラメータ1個（値・勾配・Adam の1次/2次モーメントを同形で持つ）
pub struct P {
    pub w: Mat,
    pub g: Mat,
    pub m: Mat,
    pub v: Mat,
}

impl P {
    fn new(w: Mat) -> P {
        let g = Mat::zeros(w.rows, w.cols);
        let m = Mat::zeros(w.rows, w.cols);
        let v = Mat::zeros(w.rows, w.cols);
        P { w, g, m, v }
    }
    fn zero_grad(&mut self) {
        self.g.fill(0.0);
    }
}

const PER_LAYER: usize = 12;

pub struct Model {
    pub cfg: Config,
    pub params: Vec<P>,
}

fn idx_tok() -> usize { 0 }
fn idx_pos() -> usize { 1 }
fn idx_layer(i: usize, k: usize) -> usize { 2 + i * PER_LAYER + k }
fn idx_lnf_g(n_layer: usize) -> usize { 2 + n_layer * PER_LAYER }
fn idx_lnf_b(n_layer: usize) -> usize { 2 + n_layer * PER_LAYER + 1 }
fn idx_head_w(n_layer: usize) -> usize { 2 + n_layer * PER_LAYER + 2 }
fn idx_head_b(n_layer: usize) -> usize { 2 + n_layer * PER_LAYER + 3 }

impl Model {
    pub fn new(cfg: Config, rng: &mut Rng) -> Model {
        let c = cfg.n_embd;
        let v = cfg.vocab;
        let mut params: Vec<P> = Vec::new();
        let lin = |fan_in: usize, rows: usize, cols: usize, rng: &mut Rng| -> Mat {
            let bound = 1.0 / (fan_in as f32).sqrt();
            let mut m = Mat::zeros(rows, cols);
            for x in m.data.iter_mut() {
                *x = (rng.next_f32() * 2.0 - 1.0) * bound;
            }
            m
        };
        // tok_emb / pos_emb: PyTorch nn.Embedding の既定は N(0,1)
        params.push(P::new(Mat::randn(v, c, 1.0, rng)));
        params.push(P::new(Mat::randn(cfg.block, c, 1.0, rng)));
        for _ in 0..cfg.n_layer {
            let mut ln_g = Mat::zeros(1, c);
            ln_g.fill(1.0);
            params.push(P::new(ln_g)); // ln1_g
            params.push(P::new(Mat::zeros(1, c))); // ln1_b
            params.push(P::new(lin(c, c, 3 * c, rng))); // qkv_w
            params.push(P::new(Mat::zeros(1, 3 * c))); // qkv_b
            params.push(P::new(lin(c, c, c, rng))); // proj_w
            params.push(P::new(Mat::zeros(1, c))); // proj_b
            let mut ln_g2 = Mat::zeros(1, c);
            ln_g2.fill(1.0);
            params.push(P::new(ln_g2)); // ln2_g
            params.push(P::new(Mat::zeros(1, c))); // ln2_b
            params.push(P::new(lin(c, c, 4 * c, rng))); // fc_w
            params.push(P::new(Mat::zeros(1, 4 * c))); // fc_b
            params.push(P::new(lin(4 * c, 4 * c, c, rng))); // fcproj_w
            params.push(P::new(Mat::zeros(1, c))); // fcproj_b
        }
        let mut ln_g = Mat::zeros(1, c);
        ln_g.fill(1.0);
        params.push(P::new(ln_g));
        params.push(P::new(Mat::zeros(1, c)));
        params.push(P::new(lin(c, v, c, rng))); // head_w (V x C)
        params.push(P::new(Mat::zeros(1, v))); // head_b
        Model { cfg, params }
    }

    pub fn param_count(&self) -> usize {
        self.params.iter().map(|p| p.w.data.len()).sum()
    }

    pub fn zero_grad(&mut self) {
        for p in self.params.iter_mut() {
            p.zero_grad();
        }
    }

    /// AdamW（PyTorch 既定に合わせ全パラメータへ weight decay を掛ける）
    pub fn adamw_step(&mut self, lr: f32, wd: f32, t: u64) {
        let (b1, b2, eps) = (0.9f32, 0.999f32, 1e-8f32);
        let bc1 = 1.0 - b1.powi(t as i32);
        let bc2 = 1.0 - b2.powi(t as i32);
        for p in self.params.iter_mut() {
            for i in 0..p.w.data.len() {
                let g = p.g.data[i];
                p.m.data[i] = b1 * p.m.data[i] + (1.0 - b1) * g;
                p.v.data[i] = b2 * p.v.data[i] + (1.0 - b2) * g * g;
                let mh = p.m.data[i] / bc1;
                let vh = p.v.data[i] / bc2;
                let upd = lr * mh / (vh.sqrt() + eps);
                p.w.data[i] -= upd + lr * wd * p.w.data[i];
            }
        }
    }

    pub fn save(&self, path: &str) -> std::io::Result<()> {
        let mut buf: Vec<u8> = Vec::new();
        buf.extend_from_slice(b"NOBU1");
        buf.extend_from_slice(&(self.params.len() as u32).to_le_bytes());
        for p in &self.params {
            buf.extend_from_slice(&(p.w.rows as u32).to_le_bytes());
            buf.extend_from_slice(&(p.w.cols as u32).to_le_bytes());
            for x in &p.w.data {
                buf.extend_from_slice(&x.to_le_bytes());
            }
        }
        std::fs::write(path, buf)
    }

    pub fn load(&mut self, path: &str) -> std::io::Result<()> {
        let buf = std::fs::read(path)?;
        assert_eq!(&buf[0..5], b"NOBU1");
        let mut pos = 5usize;
        let rd_u32 = |buf: &[u8], pos: &mut usize| -> u32 {
            let v = u32::from_le_bytes(buf[*pos..*pos + 4].try_into().unwrap());
            *pos += 4;
            v
        };
        let n = rd_u32(&buf, &mut pos) as usize;
        assert_eq!(n, self.params.len(), "パラメータ数が一致しない");
        for p in self.params.iter_mut() {
            let rows = rd_u32(&buf, &mut pos) as usize;
            let cols = rd_u32(&buf, &mut pos) as usize;
            assert_eq!((rows, cols), (p.w.rows, p.w.cols), "形状が一致しない");
            for i in 0..rows * cols {
                p.w.data[i] = f32::from_le_bytes(buf[pos..pos + 4].try_into().unwrap());
                pos += 4;
            }
        }
        Ok(())
    }
}

// ---------- 小物 ----------
fn add_row_bias(x: &mut Mat, b: &Mat) {
    for r in 0..x.rows {
        for c in 0..x.cols {
            x.data[r * x.cols + c] += b.data[c];
        }
    }
}

fn cols_slice(m: &Mat, start: usize, width: usize) -> Mat {
    let mut out = Mat::zeros(m.rows, width);
    for r in 0..m.rows {
        out.data[r * width..(r + 1) * width]
            .copy_from_slice(&m.data[r * m.cols + start..r * m.cols + start + width]);
    }
    out
}

fn cols_scatter_add(dst: &mut Mat, start: usize, src: &Mat) {
    for r in 0..src.rows {
        for c in 0..src.cols {
            dst.data[r * dst.cols + start + c] += src.data[r * src.cols + c];
        }
    }
}

fn concat_cols(mats: &[Mat]) -> Mat {
    let rows = mats[0].rows;
    let cols: usize = mats.iter().map(|m| m.cols).sum();
    let mut out = Mat::zeros(rows, cols);
    let mut off = 0;
    for m in mats {
        cols_scatter_add(&mut out, off, m);
        off += m.cols;
    }
    out
}

fn softmax_rows(m: &mut Mat) {
    for r in 0..m.rows {
        let row = &mut m.data[r * m.cols..(r + 1) * m.cols];
        let mx = row.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
        let mut sum = 0.0f32;
        for x in row.iter_mut() {
            *x = (*x - mx).exp();
            sum += *x;
        }
        for x in row.iter_mut() {
            *x /= sum;
        }
    }
}

struct LnCache {
    xhat: Mat,
    inv: Vec<f32>,
}

fn ln_forward(x: &Mat, g: &Mat, b: &Mat) -> (Mat, LnCache) {
    let c = x.cols;
    let mut out = Mat::zeros(x.rows, c);
    let mut xhat = Mat::zeros(x.rows, c);
    let mut inv = vec![0.0f32; x.rows];
    for r in 0..x.rows {
        let row = &x.data[r * c..(r + 1) * c];
        let mean = row.iter().sum::<f32>() / c as f32;
        let var = row.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / c as f32;
        let inv_std = 1.0 / (var + 1e-5).sqrt();
        inv[r] = inv_std;
        for j in 0..c {
            let h = (row[j] - mean) * inv_std;
            xhat.data[r * c + j] = h;
            out.data[r * c + j] = h * g.data[j] + b.data[j];
        }
    }
    (out, LnCache { xhat, inv })
}

fn ln_backward(dy: &Mat, x: &Mat, g: &Mat, cache: &LnCache, dg: &mut Mat, db: &mut Mat) -> Mat {
    let c = x.cols;
    let mut dx = Mat::zeros(x.rows, c);
    for r in 0..x.rows {
        let inv = cache.inv[r];
        let mut mean_dg = 0.0f32;
        let mut mean_dgx = 0.0f32;
        for j in 0..c {
            let dgj = dy.data[r * c + j] * g.data[j];
            mean_dg += dgj;
            mean_dgx += dgj * cache.xhat.data[r * c + j];
            dg.data[j] += dy.data[r * c + j] * cache.xhat.data[r * c + j];
            db.data[j] += dy.data[r * c + j];
        }
        mean_dg /= c as f32;
        mean_dgx /= c as f32;
        for j in 0..c {
            let dgj = dy.data[r * c + j] * g.data[j];
            dx.data[r * c + j] = inv * (dgj - mean_dg - cache.xhat.data[r * c + j] * mean_dgx);
        }
    }
    dx
}

fn dropout(x: &Mat, p: f32, train: bool, rng: &mut Rng) -> (Mat, Mat) {
    let mut out = x.clone();
    let mut mask = Mat::zeros(x.rows, x.cols);
    mask.fill(1.0);
    if train && p > 0.0 {
        let scale = 1.0 / (1.0 - p);
        for i in 0..x.data.len() {
            if rng.next_f32() < p {
                mask.data[i] = 0.0;
                out.data[i] = 0.0;
            } else {
                mask.data[i] = scale;
                out.data[i] *= scale;
            }
        }
    }
    (out, mask)
}

fn apply_mask_backward(dy: &Mat, mask: &Mat) -> Mat {
    let mut out = dy.clone();
    for i in 0..out.data.len() {
        out.data[i] *= mask.data[i];
    }
    out
}

// ---------- Block のキャッシュ ----------
struct BlockCache {
    input: Mat,
    ln1: LnCache,
    ln1_out: Mat,
    qkv: Mat,
    probs: Vec<Mat>,
    attn_concat: Mat,
    proj_mask: Mat,
    res1: Mat,
    ln2: LnCache,
    ln2_out: Mat,
    mlp_pre: Mat,
    mlp_act: Mat,
    mlp_act_mask: Mat,
    mlp_mask: Mat,
}

pub struct ForwardCache {
    emb_mask: Mat,
    emb_sum: Mat,
    blocks: Vec<BlockCache>,
    lnf: LnCache,
    lnf_out: Mat,
    final_x: Mat,
    pub logits: Mat,
}

impl Model {
    fn block_forward(&self, layer: usize, x: &Mat, train: bool, rng: &mut Rng) -> (Mat, BlockCache) {
        let cfg = &self.cfg;
        let c = cfg.n_embd;
        let t = x.rows;
        let d = c / cfg.n_head;
        let base = idx_layer(layer, 0);
        let p = |k: usize| &self.params[base + k].w;
        let (ln1_out, ln1) = ln_forward(x, p(0), p(1));
        // QKV
        let mut qkv = matmul(&ln1_out, p(2));
        add_row_bias(&mut qkv, p(3));
        // ヘッド別 Attention
        let mut head_outs: Vec<Mat> = Vec::new();
        let mut probs_all: Vec<Mat> = Vec::new();
        for h in 0..cfg.n_head {
            let q = cols_slice(&qkv, h * d, d);
            let k = cols_slice(&qkv, c + h * d, d);
            let v = cols_slice(&qkv, 2 * c + h * d, d);
            let mut scores = matmul_nt(&q, &k);
            let scale = 1.0 / (d as f32).sqrt();
            for i in 0..t {
                for j in 0..t {
                    if j > i {
                        scores.data[i * t + j] = f32::NEG_INFINITY;
                    } else {
                        scores.data[i * t + j] *= scale;
                    }
                }
            }
            softmax_rows(&mut scores);
            probs_all.push(scores.clone());
            head_outs.push(matmul(&scores, &v));
        }
        let attn_concat = concat_cols(&head_outs);
        let mut proj = matmul(&attn_concat, p(4));
        add_row_bias(&mut proj, p(5));
        let (proj_d, proj_mask) = dropout(&proj, cfg.dropout, train, rng);
        let mut res1 = x.clone();
        res1.add_assign(&proj_d);
        // MLP
        let (ln2_out, ln2) = ln_forward(&res1, p(6), p(7));
        let mut mlp_pre = matmul(&ln2_out, p(8));
        add_row_bias(&mut mlp_pre, p(9));
        let mut mlp_act = mlp_pre.clone();
        for x_ in mlp_act.data.iter_mut() {
            *x_ = gelu(*x_);
        }
        let (mlp_act_d, mlp_act_mask) = dropout(&mlp_act, cfg.dropout, train, rng);
        let mut mlp_out = matmul(&mlp_act_d, p(10));
        add_row_bias(&mut mlp_out, p(11));
        let (mlp_out_d, mlp_mask) = dropout(&mlp_out, cfg.dropout, train, rng);
        let mut res2 = res1.clone();
        res2.add_assign(&mlp_out_d);
        (
            res2,
            BlockCache {
                input: x.clone(),
                ln1,
                ln1_out,
                qkv,
                probs: probs_all,
                attn_concat,
                proj_mask,
                res1,
                ln2,
                ln2_out,
                mlp_pre,
                mlp_act,
                mlp_act_mask,
                mlp_mask,
            },
        )
    }

    /// 順伝播。ids は入力トークン列（長さ T）。logits は T x vocab。
    pub fn forward(&self, ids: &[u32], train: bool, rng: &mut Rng) -> ForwardCache {
        let cfg = &self.cfg;
        let c = cfg.n_embd;
        let t = ids.len();
        let tok = &self.params[idx_tok()].w;
        let pos = &self.params[idx_pos()].w;
        let mut emb_sum = Mat::zeros(t, c);
        for i in 0..t {
            let id = ids[i] as usize;
            for j in 0..c {
                emb_sum.data[i * c + j] = tok.data[id * c + j] + pos.data[i * c + j];
            }
        }
        let (mut x, emb_mask) = dropout(&emb_sum, cfg.dropout, train, rng);
        let mut blocks = Vec::new();
        for layer in 0..cfg.n_layer {
            let (out, cache) = self.block_forward(layer, &x, train, rng);
            blocks.push(cache);
            x = out;
        }
        let nl = cfg.n_layer;
        let final_x = x.clone();
        let (lnf_out, lnf) = ln_forward(&x, &self.params[idx_lnf_g(nl)].w, &self.params[idx_lnf_b(nl)].w);
        let mut logits = matmul(&lnf_out, &transpose(&self.params[idx_head_w(nl)].w));
        add_row_bias(&mut logits, &self.params[idx_head_b(nl)].w);
        ForwardCache { emb_mask, emb_sum, blocks, lnf, lnf_out, final_x, logits }
    }

    /// 損失と逆伝播（勾配は params[].g へ累積）。targets は ids を1つずらした列。
    pub fn loss_and_backward(&mut self, ids: &[u32], targets: &[u32], rng: &mut Rng) -> f32 {
        let cfg = self.cfg;
        let cache = self.forward(ids, true, rng);
        let t = ids.len();
        let v = cfg.vocab;
        // softmax CE
        let mut dlogits = cache.logits.clone();
        let mut loss = 0.0f32;
        for i in 0..t {
            let row = &cache.logits.data[i * v..(i + 1) * v];
            let mx = row.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
            let mut sum = 0.0f32;
            for j in 0..v {
                let e = (row[j] - mx).exp();
                dlogits.data[i * v + j] = e;
                sum += e;
            }
            for j in 0..v {
                dlogits.data[i * v + j] /= sum;
            }
            loss += -(dlogits.data[i * v + targets[i] as usize]).ln();
            dlogits.data[i * v + targets[i] as usize] -= 1.0;
        }
        loss /= t as f32;
        for x in dlogits.data.iter_mut() {
            *x /= t as f32;
        }
        let nl = cfg.n_layer;
        // ヘッド backward
        let head_w = self.params[idx_head_w(nl)].w.clone();
        {
            let g = matmul_tn(&dlogits, &cache.lnf_out);
            self.params[idx_head_w(nl)].g.add_assign(&g);
            let mut db = Mat::zeros(1, v);
            for i in 0..t {
                for j in 0..v {
                    db.data[j] += dlogits.data[i * v + j];
                }
            }
            self.params[idx_head_b(nl)].g.add_assign(&db);
        }
        let d_lnf = matmul(&dlogits, &head_w);
        let mut dx = {
            let g = self.params[idx_lnf_g(nl)].w.clone();
            let mut dg = Mat::zeros(1, cfg.n_embd);
            let mut db = Mat::zeros(1, cfg.n_embd);
            let dx = ln_backward(&d_lnf, &cache.final_x, &g, &cache.lnf, &mut dg, &mut db);
            self.params[idx_lnf_g(nl)].g.add_assign(&dg);
            self.params[idx_lnf_b(nl)].g.add_assign(&db);
            dx
        };
        // Block を逆順に
        for layer in (0..nl).rev() {
            dx = self.block_backward(layer, &cache.blocks[layer], dx);
        }
        // 埋め込み backward
        let dx = apply_mask_backward(&dx, &cache.emb_mask);
        {
            let tok_g = &mut self.params[idx_tok()].g;
            for i in 0..t {
                let id = ids[i] as usize;
                for j in 0..cfg.n_embd {
                    tok_g.data[id * cfg.n_embd + j] += dx.data[i * cfg.n_embd + j];
                }
            }
            let pos_g = &mut self.params[idx_pos()].g;
            pos_g.add_assign(&dx);
        }
        loss
    }

    fn block_backward(&mut self, layer: usize, cache: &BlockCache, d_out: Mat) -> Mat {
        let cfg = self.cfg;
        let c = cfg.n_embd;
        let t = d_out.rows;
        let d = c / cfg.n_head;
        let base = idx_layer(layer, 0);
        // --- MLP 側 ---
        let d_mlp_out = apply_mask_backward(&d_out, &cache.mlp_mask);
        let fcproj_w = self.params[base + 10].w.clone();
        {
            // fcproj の入力は dropout 後の mlp_act（mask を掛けたもの）
            let mut act_d = cache.mlp_act.clone();
            for i in 0..act_d.data.len() {
                act_d.data[i] *= cache.mlp_act_mask.data[i];
            }
            let g = matmul_tn(&act_d, &d_mlp_out);
            self.params[base + 10].g.add_assign(&g);
            let mut db = Mat::zeros(1, c);
            for i in 0..t {
                for j in 0..c {
                    db.data[j] += d_mlp_out.data[i * c + j];
                }
            }
            self.params[base + 11].g.add_assign(&db);
        }
        let d_act_d = matmul(&d_mlp_out, &transpose(&fcproj_w));
        let d_act = apply_mask_backward(&d_act_d, &cache.mlp_act_mask);
        let mut d_pre = d_act.clone();
        for i in 0..d_pre.data.len() {
            d_pre.data[i] *= gelu_grad(cache.mlp_pre.data[i]);
        }
        {
            let g = matmul_tn(&cache.ln2_out, &d_pre);
            self.params[base + 8].g.add_assign(&g);
            let mut db = Mat::zeros(1, 4 * c);
            for i in 0..t {
                for j in 0..4 * c {
                    db.data[j] += d_pre.data[i * 4 * c + j];
                }
            }
            self.params[base + 9].g.add_assign(&db);
        }
        let fc_w = self.params[base + 8].w.clone();
        let d_ln2 = matmul(&d_pre, &transpose(&fc_w));
        let ln2_g = self.params[base + 6].w.clone();
        let mut dg2 = Mat::zeros(1, c);
        let mut db2 = Mat::zeros(1, c);
        let d_res1_from_mlp = ln_backward(&d_ln2, &cache.res1, &ln2_g, &cache.ln2, &mut dg2, &mut db2);
        self.params[base + 6].g.add_assign(&dg2);
        self.params[base + 7].g.add_assign(&db2);
        let mut d_res1 = d_out.clone();
        d_res1.add_assign(&d_res1_from_mlp);
        // --- Attention 側 ---
        let d_proj = apply_mask_backward(&d_res1, &cache.proj_mask);
        let proj_w = self.params[base + 4].w.clone();
        {
            let g = matmul_tn(&cache.attn_concat, &d_proj);
            self.params[base + 4].g.add_assign(&g);
            let mut db = Mat::zeros(1, c);
            for i in 0..t {
                for j in 0..c {
                    db.data[j] += d_proj.data[i * c + j];
                }
            }
            self.params[base + 5].g.add_assign(&db);
        }
        let d_concat = matmul(&d_proj, &transpose(&proj_w));
        // ヘッド別 backward
        let mut dqkv = Mat::zeros(t, 3 * c);
        for h in 0..cfg.n_head {
            let do_h = cols_slice(&d_concat, h * d, d);
            let q = cols_slice(&cache.qkv, h * d, d);
            let k = cols_slice(&cache.qkv, c + h * d, d);
            let v = cols_slice(&cache.qkv, 2 * c + h * d, d);
            let probs = &cache.probs[h];
            let dv = matmul_tn(probs, &do_h);
            let dp = matmul_nt(&do_h, &v);
            // softmax backward
            let mut ds = Mat::zeros(t, t);
            for i in 0..t {
                let mut dot = 0.0f32;
                for j in 0..t {
                    dot += dp.data[i * t + j] * probs.data[i * t + j];
                }
                for j in 0..t {
                    ds.data[i * t + j] = probs.data[i * t + j] * (dp.data[i * t + j] - dot);
                }
            }
            let scale = 1.0 / (d as f32).sqrt();
            for x in ds.data.iter_mut() {
                *x *= scale;
            }
            let dq = matmul(&ds, &k);
            let dk = matmul_tn(&ds, &q);
            cols_scatter_add(&mut dqkv, h * d, &dq);
            cols_scatter_add(&mut dqkv, c + h * d, &dk);
            cols_scatter_add(&mut dqkv, 2 * c + h * d, &dv);
        }
        {
            let g = matmul_tn(&cache.ln1_out, &dqkv);
            self.params[base + 2].g.add_assign(&g);
            let mut db = Mat::zeros(1, 3 * c);
            for i in 0..t {
                for j in 0..3 * c {
                    db.data[j] += dqkv.data[i * 3 * c + j];
                }
            }
            self.params[base + 3].g.add_assign(&db);
        }
        let qkv_w = self.params[base + 2].w.clone();
        let d_ln1 = matmul(&dqkv, &transpose(&qkv_w));
        let ln1_g = self.params[base + 0].w.clone();
        let mut dg1 = Mat::zeros(1, c);
        let mut db1 = Mat::zeros(1, c);
        let d_input_from_attn = ln_backward(&d_ln1, &cache.input, &ln1_g, &cache.ln1, &mut dg1, &mut db1);
        self.params[base + 0].g.add_assign(&dg1);
        self.params[base + 1].g.add_assign(&db1);
        let mut d_input = d_res1.clone();
        d_input.add_assign(&d_input_from_attn);
        d_input
    }

    /// 評価用: ランダムバッチの平均損失（Python 版 estimate_loss と同じ形）
    pub fn estimate_loss(&self, data: &[u32], batches: usize, rng: &mut Rng) -> f32 {
        let t = self.cfg.block;
        let mut total = 0.0f32;
        let mut eval_rng = Rng::new(rng.next_u64());
        for _ in 0..batches {
            let i = eval_rng.below(data.len() - t - 1);
            let ids = &data[i..i + t];
            let targets = &data[i + 1..i + t + 1];
            let cache = self.forward(ids, false, &mut eval_rng);
            total += cross_entropy(&cache.logits, targets, self.cfg.vocab);
        }
        total / batches as f32
    }

    /// 生成（temperature サンプリング）
    pub fn generate(&self, prompt: &[u32], max_new: usize, temperature: f32, rng: &mut Rng) -> Vec<u32> {
        let mut ids = prompt.to_vec();
        let mut dummy = Rng::new(1);
        for _ in 0..max_new {
            let start = ids.len().saturating_sub(self.cfg.block);
            let window = &ids[start..];
            let cache = self.forward(window, false, &mut dummy);
            let t = window.len();
            let v = self.cfg.vocab;
            let row = &cache.logits.data[(t - 1) * v..t * v];
            let mx = row.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
            let mut probs: Vec<f32> = row.iter().map(|x| ((x - mx) / temperature).exp()).collect();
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
        }
        ids
    }
}

pub fn transpose(m: &Mat) -> Mat {
    let mut out = Mat::zeros(m.cols, m.rows);
    for r in 0..m.rows {
        for c in 0..m.cols {
            out.data[c * m.rows + r] = m.data[r * m.cols + c];
        }
    }
    out
}

pub fn cross_entropy(logits: &Mat, targets: &[u32], vocab: usize) -> f32 {
    let t = targets.len();
    let mut loss = 0.0f32;
    for i in 0..t {
        let row = &logits.data[i * vocab..(i + 1) * vocab];
        let mx = row.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
        let sum: f32 = row.iter().map(|x| (x - mx).exp()).sum();
        loss += mx + sum.ln() - row[targets[i] as usize];
    }
    loss / t as f32
}

// ---------- 学習ループ（Step 3/5/6・Phase 3 で共用） ----------

pub struct TrainOpts {
    pub batch: usize,
    pub steps: usize,
    pub lr: f32,
    pub wd: f32,
    pub eval_every: usize,
    pub patience: usize,
    pub log_every: usize,
}

pub struct TrainResult {
    pub best_val: f32,
    pub final_val: f32,
    pub steps_done: usize,
    pub seconds: f64,
}

impl Model {
    pub fn clone_weights(&self) -> Vec<Vec<f32>> {
        self.params.iter().map(|p| p.w.data.clone()).collect()
    }
    pub fn set_weights(&mut self, w: &[Vec<f32>]) {
        for (p, data) in self.params.iter_mut().zip(w.iter()) {
            p.w.data.copy_from_slice(data);
        }
    }
    /// データ全体を block 単位の窓で走査する平均損失（学習データへの評価用）
    pub fn eval_full_loss(&self, data: &[u32]) -> f32 {
        let t = self.cfg.block;
        let mut rng = Rng::new(7);
        let mut total = 0.0f32;
        let mut count = 0usize;
        let mut i = 0usize;
        while i + t + 1 <= data.len() {
            let ids = &data[i..i + t];
            let targets = &data[i + 1..i + t + 1];
            let cache = self.forward(ids, false, &mut rng);
            total += cross_entropy(&cache.logits, targets, self.cfg.vocab);
            count += 1;
            i += t;
        }
        if count == 0 {
            return f32::NAN;
        }
        total / count as f32
    }
}

/// 学習する。val があれば早期終了と最良復元を行い、無ければ全ステップ回す。
pub fn train_model(
    model: &mut Model,
    train_data: &[u32],
    val_data: Option<&[u32]>,
    opts: &TrainOpts,
    seed: u64,
) -> TrainResult {
    let t = model.cfg.block;
    let mut rng = Rng::new(seed);
    let t0 = std::time::Instant::now();
    let mut best_val = f32::INFINITY;
    let mut best_weights: Option<Vec<Vec<f32>>> = None;
    let mut bad = 0usize;
    let mut steps_done = 0usize;
    for step in 1..=opts.steps {
        steps_done = step;
        let lr = opts.lr * 0.5 * (1.0 + (std::f32::consts::PI * step as f32 / opts.steps as f32).cos());
        model.zero_grad();
        let mut loss_sum = 0.0f32;
        for _ in 0..opts.batch {
            let i = rng.below(train_data.len() - t - 1);
            let ids = &train_data[i..i + t];
            let targets = &train_data[i + 1..i + t + 1];
            // loss_and_backward は targets を別引数で受ける形に合わせ、
            // ids と targets を渡す
            loss_sum += model.loss_and_backward(ids, targets, &mut rng);
        }
        // バッチ平均に直す
        for p in model.params.iter_mut() {
            for g in p.g.data.iter_mut() {
                *g /= opts.batch as f32;
            }
        }
        model.adamw_step(lr, opts.wd, step as u64);
        if step % opts.eval_every == 0 || step == 1 {
            let v = match val_data {
                Some(vd) => model.estimate_loss(vd, 20, &mut rng),
                None => loss_sum / opts.batch as f32,
            };
            if v < best_val {
                best_val = v;
                best_weights = Some(model.clone_weights());
                bad = 0;
            } else {
                bad += 1;
            }
            if step % opts.log_every == 0 || step == 1 {
                println!(
                    "step {:5}  train loss {:.4}  val loss {:.4} (val perplexity {:.1})  {:.0}s",
                    step,
                    loss_sum / opts.batch as f32,
                    v,
                    v.exp(),
                    t0.elapsed().as_secs_f64()
                );
            }
            if val_data.is_some() && bad >= opts.patience {
                println!("早期終了: val が {} 回連続で改善しないため step {} で停止", opts.patience, step);
                break;
            }
        }
    }
    if let Some(w) = best_weights {
        if val_data.is_some() {
            model.set_weights(&w);
        }
    }
    let final_val = match val_data {
        Some(vd) => model.estimate_loss(vd, 50, &mut rng),
        None => best_val,
    };
    TrainResult {
        best_val,
        final_val,
        steps_done,
        seconds: t0.elapsed().as_secs_f64(),
    }
}

/// トークン版 bigram の val perplexity（Python 版 train.py と同じ: +1 平滑化）
pub fn token_bigram_val_ppl(train_ids: &[u32], val_ids: &[u32], vocab: usize) -> f32 {
    let mut n = vec![vec![1.0f64; vocab]; vocab];
    for w in train_ids.windows(2) {
        n[w[0] as usize][w[1] as usize] += 1.0;
    }
    let mut nll = 0.0f64;
    for w in val_ids.windows(2) {
        let (a, b) = (w[0] as usize, w[1] as usize);
        let row_sum: f64 = n[a].iter().sum();
        nll += -(n[a][b] / row_sum).ln();
    }
    (nll / (val_ids.len() - 1) as f64).exp() as f32
}
