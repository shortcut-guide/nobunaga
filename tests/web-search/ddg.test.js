const { test } = require("node:test"); const assert = require("node:assert");
const D = require("../../docs/mobile/web-search/ddg.js");
test("API-T02 success: abstract present -> one normalized part", () => { const p = D.normalizeDdg({ Heading: "AI", AbstractText: "要約", AbstractURL: "https://example.com", AbstractSource: "Src" }, "q"); assert.deepEqual(p, [{ title: "AI", text: "要約", url: "https://example.com", source: "Src" }]); });
test("AE-05/E-05: empty AbstractText -> no part", () => { assert.deepEqual(D.normalizeDdg({ Heading: "AI", AbstractText: "" }, "q"), []); assert.deepEqual(D.normalizeDdg({}, "q"), []); assert.deepEqual(D.normalizeDdg(null, "q"), []); });
test("fallbacks: missing Heading -> query, missing source -> DuckDuckGo", () => { const p = D.normalizeDdg({ AbstractText: "t" }, "クエリ"); assert.equal(p[0].title, "クエリ"); assert.equal(p[0].source, "DuckDuckGo"); assert.equal(p[0].url, ""); });
test("CR-FIX-03: whitespace-only AbstractText -> no part, text trimmed", () => { assert.deepEqual(D.normalizeDdg({AbstractText:"   "},"q"),[]); const p=D.normalizeDdg({AbstractText:"  要約  "},"q"); assert.equal(p[0].text,"要約"); });
