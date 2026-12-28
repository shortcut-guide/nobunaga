// WASM 版 CharLM の Node 検証スクリプト（ブラウザ相当の検証）。
// 使い方: node test_wasm.mjs <nobunaga_mobile_wasm.wasm へのパス>
import { readFileSync } from "node:fs";

const path = process.argv[2];
const bytes = readFileSync(path);
const { instance } = await WebAssembly.instantiate(bytes, {});
const ex = instance.exports;
const mem = ex.memory;

const vocab = ex.charlm_init();
console.log(`初期化: 語彙 ${vocab} / パラメータ ${ex.charlm_param_count()}`);

let loss = 0;
for (let i = 0; i < 10; i++) {
  loss = ex.charlm_train(30);
  console.log(`step ${ex.charlm_step()}  loss ${loss.toFixed(4)}`);
}
const firstLoss = ex.charlm_train(1);

// 生成
const n = ex.charlm_generate(60);
const gen = new TextDecoder().decode(new Uint8Array(mem.buffer, ex.charlm_gen_ptr(), n));
console.log(`生成: ${gen}`);

// 重みの保存・復元
const wn = ex.charlm_save_weights();
const weights = new Uint8Array(mem.buffer, ex.charlm_weights_ptr(), wn).slice();
console.log(`重み保存: ${wn} バイト`);
ex.charlm_init(); // 初期化し直してから復元する
const ptr = ex.charlm_scratch(weights.length);
new Uint8Array(mem.buffer, ptr, weights.length).set(weights);
const ok = ex.charlm_load_weights(weights.length);
console.log(`重み復元: ${ok === 1 ? "成功" : "失敗"}`);
const lossAfter = ex.charlm_train(1);
console.log(`復元後 loss ${lossAfter.toFixed(4)}（学習途中 loss ${firstLoss.toFixed(4)} と大きく離れていないこと）`);
if (!(loss < 3.0)) {
  console.error("loss が十分下がっていない");
  process.exit(1);
}
console.log("WASM 検証合格");
