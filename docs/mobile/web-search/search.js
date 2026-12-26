// Web検索: 2経路の直列取得・集約・最終状態の決定（webReply の中核）
(function (root, factory) {
  const deps = (typeof module !== "undefined" && module.exports) ? { query: require("./query.js"), ddg: require("./ddg.js"), wiki: require("./wiki.js") } : root.NobunagaWebSearch;
  const api = factory(deps); if (typeof module !== "undefined" && module.exports) module.exports = api; root.NobunagaWebSearch = root.NobunagaWebSearch || {}; root.NobunagaWebSearch.search = api;
})(typeof self !== "undefined" ? self : globalThis, function (ns) {
  "use strict";
  const MESSAGES = {
    notFound: "検索結果が見つかりませんでした。言葉を変えて試してみてください。",
    // SCR-T04/E-04a（画面設計改訂 R-01）: 通信全滅は結果ゼロと文言を分ける
    failed: "通信に失敗しました。接続を確認して、もう一度試してみてください。",
    heading: "Web検索の結果（学習モデルの生成ではありません）",
    empty: "検索する言葉を入力してください。"
  };
  const MAX_RESULTS = 3;
  // 戻り値: {status: "empty"|"ok"|"notFound"|"failed", parts, message}
  // 経路ごとに try/catch を分離し、例外は外へ投げない（E-02/E-03, AE-03..AE-07）
  const DEFAULT_TIMEOUT_MS = 8000;
  function withTimeout(promise, ms) { const t = (typeof ms === "number" && Number.isFinite(ms) && ms > 0) ? ms : DEFAULT_TIMEOUT_MS; let timer; const timeout = new Promise((_, reject) => { timer = setTimeout(() => reject(new Error("timeout")), t); }); return Promise.race([promise, timeout]).finally(() => clearTimeout(timer)); }
  async function searchWeb(rawQuery, fetchFn, options) {
    const q = ns.query.normalizeQuery(rawQuery);
    if (!q) return { status: "empty", parts: [], message: MESSAGES.empty };
    const f = fetchFn || ((u) => fetch(u));
    const timeoutMs = options && options.timeoutMs;
    let anySuccess = false; const parts = [];
    try { const j = await withTimeout((async () => (await f(ns.query.buildDdgUrl(q))).json())(), timeoutMs); anySuccess = true; parts.push(...ns.ddg.normalizeDdg(j, q)); } catch (e) { /* DDG失敗は結果なしとして次へ */ }
    try { const j = await withTimeout((async () => (await f(ns.query.buildWikiUrl(q))).json())(), timeoutMs); anySuccess = true; parts.push(...ns.wiki.normalizeWiki(j)); } catch (e) { /* Wikipedia失敗はDDG分のみ表示 */ }
    const seen = new Set(); const deduped = parts.filter((part) => { const key = part.url || (part.title + "\n" + part.text); if (seen.has(key)) return false; seen.add(key); return true; });
    const limited = deduped.slice(0, MAX_RESULTS);
    if (limited.length) return { status: "ok", parts: limited, message: "" };
    return anySuccess ? { status: "notFound", parts: [], message: MESSAGES.notFound } : { status: "failed", parts: [], message: MESSAGES.failed };
  }
  return { searchWeb, MESSAGES, MAX_RESULTS, DEFAULT_TIMEOUT_MS };
});
