// Web検索: Wikipedia API 応答の正規化
(function (root, factory) { const api = factory(); if (typeof module !== "undefined" && module.exports) module.exports = api; root.NobunagaWebSearch = root.NobunagaWebSearch || {}; root.NobunagaWebSearch.wiki = api; })(typeof self !== "undefined" ? self : globalThis, function () {
  "use strict";
  // AE-07: query.pages 欠落は空配列。AE-08: extract のあるページだけ。index 昇順
  function normalizeWiki(j) { const pages = j && j.query && j.query.pages ? Object.values(j.query.pages) : []; return pages.sort((a, b) => (a.index || 0) - (b.index || 0)).filter((p) => p && p.extract && p.title).map((p) => ({ title: p.title, text: p.extract, url: p.fullurl || "", source: "Wikipedia" })); }
  return { normalizeWiki };
});
