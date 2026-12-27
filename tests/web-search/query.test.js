const { test } = require("node:test"); const assert = require("node:assert");
const Q = require("../../docs/mobile/web-search/query.js");
test("AE-01/E-01: empty/blank query normalizes to null", () => { assert.equal(Q.normalizeQuery(""), null); assert.equal(Q.normalizeQuery("   "), null); assert.equal(Q.normalizeQuery(null), null); assert.equal(Q.normalizeQuery(undefined), null); });
test("normalize trims but keeps inner text as-is (no rewrite)", () => { assert.equal(Q.normalizeQuery("  人工知能 とは "), "人工知能 とは"); });
test("AE-02: DDG url encodes query with encodeURIComponent", () => { const u = Q.buildDdgUrl("a&b#c"); assert.ok(u.includes("q=a%26b%23c")); assert.ok(u.startsWith("https://api.duckduckgo.com/?")); assert.ok(u.includes("format=json") && u.includes("no_html=1") && u.includes("skip_disambig=1")); });
test("AE-02: Wiki url encodes query and carries design params", () => { const u = Q.buildWikiUrl("人工知能"); assert.ok(u.includes("gsrsearch=" + encodeURIComponent("人工知能"))); assert.ok(u.includes("gsrlimit=3") && u.includes("origin=*") && u.includes("action=query")); });
test("CR-FIX-01: build urls guard empty/non-string query -> null", () => { assert.equal(Q.buildDdgUrl(""), null); assert.equal(Q.buildDdgUrl("   "), null); assert.equal(Q.buildDdgUrl(null), null); assert.equal(Q.buildWikiUrl(""), null); assert.equal(Q.buildWikiUrl(123), null); });
