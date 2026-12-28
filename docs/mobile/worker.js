"use strict";
/* nobunaga 学習用 Web Worker: 学習を画面の裏側で実行する。
   画面 (index.html) とは postMessage でやり取りする。
   init {text, weights} / start / stop / evaluate / export / generate */
importScripts("model.js");

let lm = null, text = "", running = false, timer = null;
const rng = { s: 1234567 };
const TARGET = 3000;

function loop() {
  let loss = 0;
  for (let i = 0; i < 16 && lm.step < TARGET; i++) loss = lm.trainStep(8, 0.01, rng);
  postMessage({ type: "progress", step: lm.step, loss });
  if (lm.step >= TARGET) {
    running = false;
    clearInterval(timer); timer = null;
    postMessage({ type: "done", step: lm.step });
  }
}

onmessage = (e) => {
  const m = e.data;
  if (m.type === "init") {
    text = m.text;
    lm = new CharLM(text, {});
    if (m.weights) { try { lm.importWeights(m.weights); } catch (err) { /* 形が合わなければ最初から */ } }
    postMessage({ type: "ready", step: lm.step, params: lm.paramCount() });
  } else if (m.type === "start") {
    if (running || !lm) return;
    running = true;
    timer = setInterval(loop, 30);
  } else if (m.type === "stop") {
    running = false;
    if (timer) { clearInterval(timer); timer = null; }
    postMessage({ type: "stopped", step: lm ? lm.step : 0 });
  } else if (m.type === "evaluate") {
    postMessage({ type: "eval", step: lm ? lm.step : 0, ev: lm && lm.step ? lm.evaluate(text) : null });
  } else if (m.type === "export") {
    postMessage({ type: "weights", w: lm.exportWeights(text) });
  } else if (m.type === "generate") {
    postMessage({ type: "gen", text: lm.generate(200, 0.8) });
  }
};
