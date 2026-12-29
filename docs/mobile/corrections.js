"use strict";
/* nobunaga mobile: 「Muse の間違い指摘」の照合と、修正文コーパスの合流ロジック。
   ブラウザ (chat.html / index.html) と Node (検証) の両方で使う共通モジュール。

   設計上の前提 (正直な明記):
   - このページは GitHub Pages の静的ページで、Muse API のキーを埋め込むことはできない。
     したがって「Muse による指摘」は、Muse (エージェント) が現行モデルの実際の生成文を
     採取して事前に作成した指摘データセット (data/corrections.json) との照合で実現する。
   - 照合できなかった返答については、指摘があるかのように偽らず
     「登録済みの指摘パターンには一致しませんでした」と表示する。

   照合方法:
   1. 返答文と各データセット項目の「生成文 (原文)」を文字 trigram (3文字組) の集合にし、
      Jaccard 類似度を計算する。
   2. 項目ごとに登録された特徴文字列 (patterns) が返答文に含まれていればボーナスを加える。
   3. 最もスコアの高い項目がしきい値 (0.30) 以上なら一致とみなす。
      trigram を使うのは、文字モデル特有の「途中から崩れる/言い回しが混ざる」生成文でも
      部分的な一致を拾えるため。完全一致や部分文字列だけでは再生成文にほぼ一致しない。 */

// 比較用に空白を除去する (生成文は chat 側でも空白除去して表示される)
function normalizeForMatch(text) {
  return String(text || "").replace(/\s+/g, "");
}

function charTrigrams(text) {
  const t = normalizeForMatch(text);
  const set = new Set();
  for (let i = 0; i + 3 <= t.length; i++) set.add(t.slice(i, i + 3));
  return set;
}

function jaccard(a, b) {
  if (!a.size || !b.size) return 0;
  let inter = 0;
  for (const x of a) if (b.has(x)) inter++;
  return inter / (a.size + b.size - inter);
}

const MATCH_THRESHOLD = 0.30;
const PATTERN_BONUS = 0.15;

// 返答文に最も近い指摘項目を返す。一致なしなら null。
// 戻り値: { entry, score }
function matchCorrection(replyText, dataset) {
  const items = (dataset && dataset.items) || [];
  const replyTri = charTrigrams(replyText);
  const replyNorm = normalizeForMatch(replyText);
  let best = null;
  for (const entry of items) {
    let score = jaccard(replyTri, charTrigrams(entry.generated));
    for (const p of entry.patterns || []) {
      if (p && replyNorm.includes(normalizeForMatch(p))) score += PATTERN_BONUS;
    }
    if (!best || score > best.score) best = { entry, score };
  }
  if (!best || best.score < MATCH_THRESHOLD) return null;
  return best;
}

// 修正文コーパスを教科書へ合流させる。
// 合流方法: 教科書の末尾に、修正文コーパスを REPEAT 回繰り返して追加する。
// 根拠: 修正文は「正しい文の手本」であり、通常の教科書と同じ頻度では
//       モデルの出力に表れにくい。かといって多すぎると教科書本来の文章を
//       圧倒する。実測の文字数比 (報告書参照) を見て 2 回に決めた。
// correctionsText が空 (fetch 失敗時など) なら base をそのまま返す (従来動作)。
const CORRECTIONS_REPEAT = 2;
function mergeCorrectionsCorpus(baseText, correctionsText, repeat) {
  const corr = String(correctionsText || "").trim();
  if (!corr) return baseText;
  const n = repeat == null ? CORRECTIONS_REPEAT : repeat;
  const parts = [String(baseText || "").trim()];
  for (let i = 0; i < n; i++) parts.push(corr);
  return parts.filter(Boolean).join("\n");
}

const api = { normalizeForMatch, charTrigrams, jaccard, matchCorrection, mergeCorrectionsCorpus, MATCH_THRESHOLD, CORRECTIONS_REPEAT };
if (typeof module !== "undefined") module.exports = api;
if (typeof window !== "undefined") window.NobunagaCorrections = api;
