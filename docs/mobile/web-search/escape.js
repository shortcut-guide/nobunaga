// Web検索: HTMLエスケープ・URLスキーム検証・本文切り捨て
(function (root, factory) { const api = factory(); if (typeof module !== "undefined" && module.exports) module.exports = api; root.NobunagaWebSearch = root.NobunagaWebSearch || {}; root.NobunagaWebSearch.escape = api; })(typeof self !== "undefined" ? self : globalThis, function () {
  "use strict";
  // E-08/AE-13: 文字列化して描画する用途向け（chat.html本体は textContent を使用し二重防御）
  function escapeHtml(s) { return String(s == null ? "" : s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c])); }
  // SEC(security-fix突合): リンクは http/https のみ許可。javascript: 等はリンク化しない
  function isSafeUrl(u) { if (typeof u !== "string" || !u) return false; try { const p = new URL(u); return p.protocol === "https:" || p.protocol === "http:"; } catch (e) { return false; } }
  // E-09/AE-14: 300文字で切り捨て＋「…」
  function truncateText(s, max) { const t = String(s == null ? "" : s); const m = (typeof max === "number" && Number.isFinite(max) && max > 0) ? Math.floor(max) : 300; if (t.length <= m) return t; let cut = t.slice(0, m); const last = cut.charCodeAt(cut.length - 1); if (last >= 0xD800 && last <= 0xDBFF) cut = cut.slice(0, -1); return cut + "…"; }
  return { escapeHtml, isSafeUrl, truncateText };
});
