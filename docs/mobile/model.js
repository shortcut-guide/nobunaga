"use strict";
/* nobunaga mobile: ブラウザ(スマホ)だけで学習できる純粋JavaScriptのAIモデル集
   依存ライブラリなし。Node でもブラウザでも動く (検証用に module.exports 対応)。

   収録:
   - XorNet : Step1 と同じ2層ニューラルネット (XOR学習)
   - CharLM : 文字レベル言語モデル (埋め込み + 隠れ層1層のMLP, 逆伝播を手書き)
*/

// 再現性のある乱数 (mulberry32 + Box-Muller)
function makeRng(seed) {
  let a = seed >>> 0;
  return function randn() {
    a |= 0; a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    const u = ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    let b = seed + 7919;
    b = (b * 9301 + 49297) % 233280;
    const v = b / 233280;
    seed = b;
    return Math.sqrt(-2 * Math.log(Math.max(u, 1e-12))) * Math.cos(2 * Math.PI * v);
  };
}
function randMat(rows, cols, scale, randn) {
  const m = new Array(rows);
  for (let i = 0; i < rows; i++) {
    m[i] = new Array(cols);
    for (let j = 0; j < cols; j++) m[i][j] = randn() * scale;
  }
  return m;
}
function zeros(rows, cols) {
  return Array.from({ length: rows }, () => new Array(cols).fill(0));
}
const sigmoid = (x) => 1 / (1 + Math.exp(-x));

/* ---------------- XorNet (Step1) ---------------- */
class XorNet {
  constructor(seed = 0) {
    const randn = makeRng(seed + 1);
    this.W1 = randMat(2, 8, 0.5, randn); this.b1 = [new Array(8).fill(0)];
    this.W2 = randMat(8, 1, 0.5, randn); this.b2 = [[0]];
    this.X = [[0, 0], [0, 1], [1, 0], [1, 1]];
    this.Y = [[0], [1], [1], [0]];
  }
  forward() {
    const { X, W1, b1, W2, b2 } = this;
    const h = X.map((row) => row.map((_, j) => 0).map((_, j) =>
      sigmoid(row[0] * W1[0][j] + row[1] * W1[1][j] + b1[0][j])));
    const out = h.map((row) => [sigmoid(row.reduce((s, v, j) => s + v * W2[j][0], 0) + b2[0][0])]);
    return { h, out };
  }
  trainStep(lr = 1.0) {
    const { X, Y, W1, W2 } = this;
    const { h, out } = this.forward();
    let loss = 0;
    for (let i = 0; i < 4; i++) loss += (out[i][0] - Y[i][0]) ** 2;
    loss /= 4;
    // 逆伝播
    const dOut = out.map((o, i) => [(o[0] - Y[i][0]) * o[0] * (1 - o[0]) * (2 / 4)]);
    const dW2 = W2.map((_, j) => [h.reduce((s, row, i) => s + row[j] * dOut[i][0], 0)]);
    const db2 = [[dOut.reduce((s, d) => s + d[0], 0)]];
    const dh = h.map((row, i) => row.map((v, j) => dOut[i][0] * W2[j][0] * v * (1 - v)));
    const dW1 = W1.map((_, k) => W1[0].map((_, j) => X.reduce((s, row, i) => s + row[k] * dh[i][j], 0)));
    const db1 = [dh[0].map((_, j) => dh.reduce((s, row) => s + row[j], 0))];
    for (let j = 0; j < 8; j++) { W2[j][0] -= lr * dW2[j][0]; }
    this.b2[0][0] -= lr * db2[0][0];
    for (let k = 0; k < 2; k++) for (let j = 0; j < 8; j++) W1[k][j] -= lr * dW1[k][j];
    for (let j = 0; j < 8; j++) this.b1[0][j] -= lr * db1[0][j];
    return loss;
  }
  predict() { return this.forward().out.map((o) => o[0]); }
}

/* ---------------- CharLM (文字レベル言語モデル) ----------------
   直前 context 文字の埋め込みを連結 -> tanh隠れ層 -> 次文字の確率
   (いわゆる makemore 型MLP。Step2 bigram の発展形で、Step3 Transformer の前段) */
class CharLM {
  constructor(text, opts = {}) {
    this.context = opts.context ?? 3;
    this.embDim = opts.embDim ?? 24;
    this.hidden = opts.hidden ?? 128;
    this.chars = [...new Set(text)].sort();
    this.stoi = new Map(this.chars.map((c, i) => [c, i]));
    this.V = this.chars.length;
    this.ids = [...text].map((c) => this.stoi.get(c));
    const randn = makeRng(opts.seed ?? 42);
    const D = this.embDim, H = this.hidden, V = this.V, B = this.context;
    this.C = randMat(V, D, 1.0, randn);
    this.W1 = randMat(B * D, H, Math.sqrt(2 / (B * D)), randn);
    this.b1 = new Array(H).fill(0);
    this.W2 = randMat(H, V, Math.sqrt(2 / H), randn);
    this.b2 = new Array(V).fill(0);
    this.step = 0;
    // Adam の状態
    this.adam = null;
  }
  paramCount() {
    const D = this.embDim, H = this.hidden, V = this.V, B = this.context;
    return V * D + B * D * H + H + H * V + V;
  }
  batch(batchSize, rngState) {
    const n = this.ids.length, ctx = this.context;
    const X = [], Y = [];
    for (let k = 0; k < batchSize; k++) {
      rngState.s = (rngState.s * 1103515245 + 12345) & 0x7fffffff;
      const i = ctx + (rngState.s % (n - ctx));
      X.push(this.ids.slice(i - ctx, i)); Y.push(this.ids[i]);
    }
    return { X, Y };
  }
  trainStep(batchSize = 32, lr = 0.01, rngState = { s: 1234567 }) {
    const { X, Y } = this.batch(batchSize, rngState);
    const { C, W1, b1, W2, b2, embDim: D, hidden: H, V } = this;
    const B = X.length, inDim = this.context * D;
    // 順伝播
    const emb = X.map((ctx) => ctx.flatMap((id) => C[id]));
    const hPre = emb.map((row) => W1[0].map((_, j) =>
      row.reduce((s, v, k) => s + v * W1[k][j], 0) + b1[j]));
    const h = hPre.map((row) => row.map(Math.tanh));
    const logits = h.map((row) => W2[0].map((_, v) =>
      row.reduce((s, x, j) => s + x * W2[j][v], 0) + b2[v]));
    let loss = 0;
    const probs = logits.map((row, i) => {
      const mx = Math.max(...row);
      const ex = row.map((x) => Math.exp(x - mx));
      const sum = ex.reduce((a, b) => a + b, 0);
      loss += -Math.log(ex[Y[i]] / sum);
      return ex.map((e) => e / sum);
    });
    loss /= B;
    // 逆伝播
    const dLogits = probs.map((p, i) => p.map((v, k) => (v - (k === Y[i] ? 1 : 0)) / B));
    const dW2 = zeros(H, V), db2 = new Array(V).fill(0);
    const dh = zeros(B, H);
    for (let i = 0; i < B; i++) {
      for (let j = 0; j < H; j++) {
        for (let v = 0; v < V; v++) dW2[j][v] += h[i][j] * dLogits[i][v];
        dh[i][j] = W2[j].reduce((s, w, v) => s + w * dLogits[i][v], 0);
      }
      for (let v = 0; v < V; v++) db2[v] += dLogits[i][v];
    }
    const dhPre = dh.map((row, i) => row.map((v, j) => v * (1 - h[i][j] ** 2)));
    const dW1 = zeros(inDim, H), db1 = new Array(H).fill(0);
    const dEmb = zeros(B, inDim);
    for (let i = 0; i < B; i++) {
      for (let k = 0; k < inDim; k++)
        for (let j = 0; j < H; j++) dW1[k][j] += emb[i][k] * dhPre[i][j];
      for (let j = 0; j < H; j++) db1[j] += dhPre[i][j];
      for (let k = 0; k < inDim; k++)
        dEmb[i][k] = W1[k].reduce((s, w, j) => s + w * dhPre[i][j], 0);
    }
    const dC = zeros(V, D);
    for (let i = 0; i < B; i++)
      X[i].forEach((id, pos) => {
        for (let d = 0; d < D; d++) dC[id][d] += dEmb[i][pos * D + d];
      });
    // Adam 更新
    if (!this.adam) {
      const mk = (m) => (Array.isArray(m[0]) ? m.map((r) => r.map(() => 0)) : m.map(() => 0));
      this.adam = { m: [mk(C), mk(W1), mk(b1), mk(W2), mk(b2)], v: [mk(C), mk(W1), mk(b1), mk(W2), mk(b2)] };
    }
    this.step++;
    const t = this.step, b1a = 0.9, b2a = 0.999, eps = 1e-8;
    const upd = (P, G, M, Vv) => {
      const isMat = Array.isArray(P[0]);
      const rows = isMat ? P : [P], grows = isMat ? G : [G], mrows = isMat ? M : [M], vrows = isMat ? Vv : [Vv];
      rows.forEach((row, i) => row.forEach((_, j) => {
        const g = grows[i][j];
        mrows[i][j] = b1a * mrows[i][j] + (1 - b1a) * g;
        vrows[i][j] = b2a * vrows[i][j] + (1 - b2a) * g * g;
        const mh = mrows[i][j] / (1 - b1a ** t), vh = vrows[i][j] / (1 - b2a ** t);
        row[j] -= lr * mh / (Math.sqrt(vh) + eps);
      }));
    };
    upd(C, dC, this.adam.m[0], this.adam.v[0]);
    upd(W1, dW1, this.adam.m[1], this.adam.v[1]);
    upd(b1, db1, this.adam.m[2], this.adam.v[2]);
    upd(W2, dW2, this.adam.m[3], this.adam.v[3]);
    upd(b2, db2, this.adam.m[4], this.adam.v[4]);
    return loss;
  }
  // 評価: 推論だけを行い、平均損失・perplexity・次文字正解率 (top-1) を測る。
  // 未知文字を含む文脈は対象から外す。docs/evaluation.md の評価方法に準拠。
  evaluate(text) {
    const ids = [...text].map((c) => this.stoi.get(c));
    const { C, W1, b1, W2, b2, embDim: D, hidden: H, V } = this;
    const ctx = this.context;
    const pos = [];
    for (let i = ctx; i < ids.length; i++) {
      if (ids.slice(i - ctx, i + 1).some((v) => v === undefined)) continue;
      pos.push(i);
    }
    let nll = 0, hit = 0, n = 0;
    const B = 64;
    for (let s = 0; s < pos.length; s += B) {
      const chunk = pos.slice(s, s + B);
      const X = chunk.map((i) => ids.slice(i - ctx, i));
      const Y = chunk.map((i) => ids[i]);
      const emb = X.map((c) => c.flatMap((id) => C[id]));
      const h = emb.map((row) => W1[0].map((_, j) =>
        Math.tanh(row.reduce((sm, v, k) => sm + v * W1[k][j], 0) + b1[j])));
      h.forEach((row, r) => {
        const logits = W2[0].map((_, v) => row.reduce((sm, x, j) => sm + x * W2[j][v], 0) + b2[v]);
        const mx = Math.max(...logits);
        const ex = logits.map((x) => Math.exp(x - mx));
        const sum = ex.reduce((a, b) => a + b, 0);
        nll += -Math.log(ex[Y[r]] / sum);
        let best = 0;
        for (let v = 1; v < V; v++) if (logits[v] > logits[best]) best = v;
        if (best === Y[r]) hit++;
        n++;
      });
    }
    if (!n) return null;
    const loss = nll / n;
    return { loss, ppl: Math.exp(loss), top1: hit / n, n };
  }
  generate(n = 200, temperature = 0.8, seedText = "") {
    const { C, W1, b1, W2, b2, embDim: D } = this;
    let ctx = [...seedText].filter((c) => this.stoi.has(c)).map((c) => this.stoi.get(c));
    while (ctx.length < this.context) ctx.unshift(0);
    ctx = ctx.slice(-this.context);
    const out = [];
    let s = 987654321;
    const rnd = () => { s = (s * 1103515245 + 12345) & 0x7fffffff; return s / 0x7fffffff; };
    for (let k = 0; k < n; k++) {
      const emb = ctx.flatMap((id) => C[id]);
      const h = W1[0].map((_, j) => Math.tanh(emb.reduce((sm, v, kk) => sm + v * W1[kk][j], 0) + b1[j]));
      const logits = W2[0].map((_, v) => h.reduce((sm, x, j) => sm + x * W2[j][v], 0) + b2[v]);
      const ex = logits.map((x) => Math.exp((x - Math.max(...logits)) / temperature));
      const sum = ex.reduce((a, b) => a + b, 0);
      let r = rnd() * sum, pick = 0;
      for (let v = 0; v < ex.length; v++) { r -= ex[v]; if (r <= 0) { pick = v; break; } }
      out.push(this.chars[pick]);
      ctx = [...ctx.slice(1), pick];
      void D;
    }
    return out.join("");
  }

  // 学習状態の書き出し/読み込み (GitHub へ保存して再開するため)
  exportWeights(text) {
    const round = (a) => a.map((v) => Array.isArray(v) ? round(v) : Math.round(v * 1e5) / 1e5);
    return {
      version: 1, text, chars: this.chars, step: this.step,
      context: this.context, embDim: this.embDim, hidden: this.hidden,
      C: round(this.C), W1: round(this.W1), b1: round(this.b1), W2: round(this.W2), b2: round(this.b2),
    };
  }
  importWeights(j) {
    if (!j || j.version !== 1) throw new Error("unsupported weights");
    if (JSON.stringify(j.chars) !== JSON.stringify(this.chars)) throw new Error("vocab mismatch");
    if (j.context !== this.context || j.embDim !== this.embDim || j.hidden !== this.hidden)
      throw new Error("shape mismatch");
    this.C = j.C; this.W1 = j.W1; this.b1 = j.b1; this.W2 = j.W2; this.b2 = j.b2;
    this.step = j.step || 0; this.adam = null;
  }
}

// Step 2: bigram — 「次の文字を数えるだけ」の最小言語モデル
class BigramLM {
  constructor(text) {
    this.chars = [...new Set(text)].sort();
    this.stoi = new Map(this.chars.map((c, i) => [c, i]));
    this.V = this.chars.length;
    this.counts = Array.from({ length: this.V }, () => new Array(this.V).fill(0));
    const ids = [...text].map((c) => this.stoi.get(c));
    this.total = Math.max(0, ids.length - 1);
    for (let i = 0; i + 1 < ids.length; i++) this.counts[ids[i]][ids[i + 1]]++;
  }
  params() { return this.V * this.V; }
  predictTop(ch, k = 5) {
    const id = this.stoi.get(ch);
    if (id === undefined) return [];
    const row = this.counts[id];
    const sum = row.reduce((a, b) => a + b, 0);
    if (!sum) return [];
    return row.map((c, i) => ({ ch: this.chars[i], p: c / sum, n: c }))
      .filter((x) => x.n > 0).sort((a, b) => b.n - a.n).slice(0, k);
  }
  generate(n = 120, seedText = "") {
    let cur = -1;
    for (const c of [...seedText].reverse()) if (this.stoi.has(c)) { cur = this.stoi.get(c); break; }
    if (cur < 0) { // 最もよく出る文字から開始
      let best = -1;
      this.counts.forEach((row, i) => { const s = row.reduce((a, b) => a + b, 0); if (s > best) { best = s; cur = i; } });
    }
    let s = 246813579;
    const rnd = () => { s = (s * 1103515245 + 12345) & 0x7fffffff; return s / 0x7fffffff; };
    const out = [this.chars[cur]];
    for (let i = 1; i < n; i++) {
      const row = this.counts[cur];
      const sum = row.reduce((a, b) => a + b, 0);
      if (!sum) break;
      let r = rnd() * sum, pick = cur;
      for (let v = 0; v < this.V; v++) { r -= row[v]; if (r <= 0) { pick = v; break; } }
      out.push(this.chars[pick]); cur = pick;
      if (this.chars[pick] === "。") { /* 文末でも少し続ける */ }
    }
    return out.join("");
  }
}

if (typeof module !== "undefined") module.exports = { XorNet, CharLM, BigramLM };
