// Web検索: DuckDuckGo Instant Answer 応答の正規化
(function (root, factory) { const api = factory(); if (typeof module !== "undefined" && module.exports) module.exports = api; root.NobunagaWebSearch = root.NobunagaWebSearch || {}; root.NobunagaWebSearch.ddg = api; })(typeof self !== "undefined" ? self : globalThis, function () {
  "use strict";
  // AE-05/E-05: AbstractText が空なら追加しない。項目欠落は fail-soft で空配列側へ倒す
  function normalizeDdg(j, query) { if (!j || typeof j.AbstractText !== "string" || !j.AbstractText.trim()) return []; return [{ title: j.Heading || query, text: j.AbstractText.trim(), url: j.AbstractURL || "", source: j.AbstractSource || "DuckDuckGo" }]; }
  return { normalizeDdg };
});
