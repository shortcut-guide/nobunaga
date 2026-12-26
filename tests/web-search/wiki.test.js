const { test } = require("node:test"); const assert = require("node:assert");
const W = require("../../docs/mobile/web-search/wiki.js");
test("API-T03 success: pages sorted by index, normalized, source=Wikipedia", () => { const j = { query: { pages: { "2": { title: "B", extract: "eb", fullurl: "https://w/B", index: 2 }, "1": { title: "A", extract: "ea", fullurl: "https://w/A", index: 1 } } } }; const p = W.normalizeWiki(j); assert.deepEqual(p.map(x => x.title), ["A", "B"]); assert.equal(p[0].source, "Wikipedia"); });
test("AE-08: pages without extract are excluded", () => { const j = { query: { pages: { "1": { title: "A", fullurl: "https://w/A", index: 1 } } } }; assert.deepEqual(W.normalizeWiki(j), []); });
test("AE-07: missing query/pages -> empty, never throws", () => { assert.deepEqual(W.normalizeWiki({}), []); assert.deepEqual(W.normalizeWiki(null), []); assert.deepEqual(W.normalizeWiki({ query: {} }), []); });
test("CR-FIX-04: pages without title are excluded", () => { const j={query:{pages:{"1":{extract:"e",fullurl:"https://w/A",index:1},"2":{title:"B",extract:"e",fullurl:"https://w/B",index:2}}}}; assert.deepEqual(W.normalizeWiki(j).map(x=>x.title),["B"]); });
