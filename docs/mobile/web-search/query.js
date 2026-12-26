// Web検索: クエリ正規化と外部API URL構築（1機能1ファイル）
// ブラウザでは window.NobunagaWebSearch.query、Nodeでは module.exports。
(function (root, factory) { const api = factory(); if (typeof module !== "undefined" && module.exports) module.exports = api; root.NobunagaWebSearch = root.NobunagaWebSearch || {}; root.NobunagaWebSearch.query = api; })(typeof self !== "undefined" ? self : globalThis, function () {
  "use strict";
  // AE-01/E-01: 空・空白・非文字列は null（検索しない）
  function normalizeQuery(q) { if (typeof q !== "string") return null; const t = q.trim(); return t ? t : null; }
  // AE-02: 必ず encodeURIComponent 経由で埋め込む
  function buildDdgUrl(q) { const n = normalizeQuery(q); if (!n) return null; return "https://api.duckduckgo.com/?q=" + encodeURIComponent(n) + "&format=json&no_html=1&skip_disambig=1"; }
  function buildWikiUrl(q) { const n = normalizeQuery(q); if (!n) return null; return "https://ja.wikipedia.org/w/api.php?action=query&generator=search&gsrsearch=" + encodeURIComponent(n) + "&gsrnamespace=0&gsrlimit=3&prop=extracts|info&exintro&explaintext&exsentences=3&inprop=url&format=json&origin=*"; }
  return { normalizeQuery, buildDdgUrl, buildWikiUrl };
});
