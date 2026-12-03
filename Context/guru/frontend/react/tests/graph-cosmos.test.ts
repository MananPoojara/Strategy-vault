import { describe, expect, it } from "vitest";
import { indexGraph, type UiGraph, type UiNode } from "../src/services/graph/model";
import {
  blocksOf, buildCosmos, closeRelatives, clusterCounts, clusterTotals, cosmosDisplay, cosmosStats, entranceFrom, guruOf, HUB_Y, jaccard, parseCosmos, styleOf, turnPoint,
  UNFOLD, VIS_CORE, VIS_HIDDEN, VIS_IND, VIS_STAR,
} from "../src/services/graph/cosmos";

const n = (id: string, kind: UiNode["kind"], extra: Partial<UiNode> = {}): UiNode => ({id, kind, label: id.split(":")[1], p3: [0, 0, 0], p2: [0, 0], ...extra});
/* Connors (2 books), Williams (1 book). Methods m1..m4 with variants; RSI, SMA and a stop-loss concept; two styles. */
function fixture(): UiGraph {
  const nodes: UiNode[] = [
    n("guru:connors", "guru", {label: "Larry Connors"}), n("guru:williams", "guru", {label: "Larry Williams"}),
    n("book:b1", "book", {galaxy: "guru:connors"}), n("book:b2", "book", {galaxy: "guru:connors"}), n("book:b3", "book", {galaxy: "guru:williams"}),
    n("method:m1", "method", {book: "book:b1", label: "RSI(2)"}), n("method:m2", "method", {book: "book:b2"}), n("method:m3", "method", {book: "book:b2"}),
    n("method:m4", "method", {book: "book:b3"}),
    n("strategy:v1", "strategy", {book: "book:b1", styles: ["mean_reversion"]}), n("strategy:v1b", "strategy", {book: "book:b1", styles: ["mean_reversion"]}),
    n("strategy:v2", "strategy", {book: "book:b2", styles: ["mean_reversion"]}), n("strategy:v3", "strategy", {book: "book:b2", styles: ["breakout"]}),
    n("strategy:v4", "strategy", {book: "book:b3", styles: ["breakout"]}),
    n("primitive:rsi", "primitive", {label: "RSI"}), n("primitive:sma", "primitive", {label: "Simple moving average"}), n("concept:stop", "concept", {label: "Stop loss"}),
    n("style:mean_reversion", "style", {label: "Mean reversion"}), n("style:breakout", "style", {label: "Breakout"}), n("market:india", "market"),
  ];
  const T = ["AUTHORED", "PUBLISHED_IN", "MEMBER_OF", "USES_PRIMITIVE", "HAS_CONCEPT", "HAS_STYLE", "TRADES_DIRECTION", "TESTED_IN"];
  const i = (id: string) => nodes.findIndex(x => x.id === id);
  const e = (t: string, a: string, b: string): [number, number, number, number] => [T.indexOf(t), i(a), i(b), 1];
  return {format: 1, release: "t", edge_types: T, nodes, edges: [
    e("AUTHORED", "guru:connors", "book:b1"), e("AUTHORED", "guru:connors", "book:b2"), e("AUTHORED", "guru:williams", "book:b3"),
    ...["v1", "v1b"].map(v => e("MEMBER_OF", `strategy:${v}`, "method:m1")), e("MEMBER_OF", "strategy:v2", "method:m2"), e("MEMBER_OF", "strategy:v3", "method:m3"),
    e("MEMBER_OF", "strategy:v4", "method:m4"),
    ...["v1", "v1b"].map(v => e("PUBLISHED_IN", `strategy:${v}`, "book:b1")), e("PUBLISHED_IN", "strategy:v2", "book:b2"), e("PUBLISHED_IN", "strategy:v3", "book:b2"),
    e("PUBLISHED_IN", "strategy:v4", "book:b3"),
    e("USES_PRIMITIVE", "strategy:v1", "primitive:rsi"), e("USES_PRIMITIVE", "strategy:v2", "primitive:rsi"), e("USES_PRIMITIVE", "strategy:v3", "primitive:sma"),
    e("USES_PRIMITIVE", "strategy:v4", "primitive:sma"), e("HAS_CONCEPT", "strategy:v1b", "concept:stop"),
    e("HAS_STYLE", "strategy:v1", "style:mean_reversion"), e("TESTED_IN", "strategy:v1", "market:india"),
  ]};
}
const ix = indexGraph(fixture());
const at = (id: string) => ix.byId.get(id)!;
const xyz = (p: Float32Array, i: number) => [p[i * 3], p[i * 3 + 1], p[i * 3 + 2]];

describe("cosmos model", () => {
  it("links come from the pack: a book's indicators via its variants, its style by majority, its guru via the book", () => {
    expect(blocksOf(ix, at("book:b1"))).toEqual([at("primitive:rsi"), at("concept:stop")].sort((a, b) => a - b));
    expect(styleOf(ix, at("book:b1"))).toBe("mean_reversion");
    expect(styleOf(ix, at("book:b2"))).toBe("breakout"); // a 1–1 tie goes alphabetically
    expect(guruOf(ix, at("method:m4"))).toBe(at("guru:williams"));
    expect(jaccard([1, 2, 3], [2, 3, 4])).toBeCloseTo(0.5);
    expect(jaccard([], [1])).toBe(0);
  });
  it("by guru: books are stars in their author's cluster, biggest first; strategies (methods) form the core", () => {
    const c = buildCosmos(ix, "guru");
    expect(c.clusters.map(k => [k.label, k.stars.length])).toEqual([["Larry Connors", 2], ["Larry Williams", 1]]);
    expect(c.vis[at("book:b1")]).toBe(VIS_STAR);
    expect(c.vis[at("method:m1")]).toBe(VIS_CORE);
    expect(c.vis[at("strategy:v1")]).toBe(VIS_HIDDEN);
    expect(c.vis[at("primitive:rsi")]).toBe(VIS_HIDDEN); // indicators are a separate layer, off by default
    expect(c.clusters.some(k => k.layer)).toBe(false);
    expect(c.fan.get(at("method:m2"))).toEqual([at("book:b2")]);
    expect(c.fan.get(at("book:b2"))?.sort()).toEqual([at("method:m2"), at("method:m3")].sort());
    // every core strategy sits inside the core ball, books sit outside it
    for (const m of c.core) expect(Math.hypot(c.pos[m * 3], c.pos[m * 3 + 2])).toBeLessThanOrEqual(c.hubR + 1e-6);
    for (const b of c.stars) expect(Math.hypot(c.pos[b * 3], c.pos[b * 3 + 2])).toBeGreaterThan(c.hubR);
    // a variant waits at its strategy; a guru above its cluster
    expect(xyz(c.pos, at("strategy:v2"))).toEqual(xyz(c.pos, at("method:m2")));
    expect(c.clusterOf[at("guru:connors")]).toBe(0);
  });
  it("by style: the clusters are styles, keyed to the style node", () => {
    const c = buildCosmos(ix, "style");
    expect(c.clusters.map(k => k.label).sort()).toEqual(["Breakout", "Mean reversion"]);
    expect(c.clusters.find(k => k.label === "Breakout")!.node).toBe(at("style:breakout"));
  });
  it("clusters never overlap each other or the core", () => {
    const c = buildCosmos(ix, "guru");
    for (const a of c.clusters) {
      expect(Math.hypot(a.c[0], a.c[2])).toBeGreaterThanOrEqual(c.hubR + a.r);
      for (const b of c.clusters) if (a !== b) expect(Math.hypot(a.c[0] - b.c[0], a.c[2] - b.c[2])).toBeGreaterThanOrEqual(a.r + b.r);
    }
  });
  it("close relatives join books of one cluster that share an indicator, never across clusters", () => {
    const blocks = new Map([[1, [10, 11]], [2, [10]], [3, [20]], [4, [10, 11]]]);
    expect(closeRelatives([1, 2, 3, 4], blocks)).toEqual([[1, 4], [2, 4]]);
    const c = buildCosmos(ix, "guru");
    for (const [a, b] of c.relatives) expect(c.clusterOf[a]).toBe(c.clusterOf[b]);
  });
  it("the indicator layer adds indicator and concept clusters whose arcs go to the strategies that use them", () => {
    const c = buildCosmos(ix, "guru", true);
    const layer = c.clusters.filter(k => k.layer);
    expect(layer.map(k => k.label)).toEqual(["Indicators", "Concepts"]);
    expect(c.vis[at("primitive:rsi")]).toBe(VIS_IND);
    expect(c.fan.get(at("primitive:rsi"))?.sort()).toEqual([at("method:m1"), at("method:m2")].sort());
    expect(c.fan.get(at("concept:stop"))).toEqual([at("method:m1")]);
    for (const [a, b] of c.relatives) expect(c.clusters[c.clusterOf[a]].layer).toBe(false);
  });
  it("arcs at rest go from a strategy to its own book, a share of every cluster", () => {
    const c = buildCosmos(ix, "guru", false, 1);
    for (const [m, b] of c.rest) expect(ix.g.nodes[m].book).toBe(ix.g.nodes[b].id);
    expect(new Set(c.rest.map(([, b]) => c.clusterOf[b])).size).toBe(c.clusters.length);
  });
  it("is deterministic", () => {
    expect([...buildCosmos(ix, "style").pos]).toEqual([...buildCosmos(ix, "style").pos]);
  });
});

describe("cosmos motion, links and counts", () => {
  it("unfolding spreads one cluster about its centre; turning moves everything about the core axis", () => {
    const c = buildCosmos(ix, "guru"), out = new Float32Array(c.pos.length), unfold = new Float32Array(c.clusters.length).fill(1);
    cosmosDisplay(c.pos, c, unfold, 0, out);
    expect([...out]).toEqual([...c.pos]);
    unfold[0] = UNFOLD;
    cosmosDisplay(c.pos, c, unfold, 0, out);
    const C = c.clusters[0].c, b = at("book:b1");
    expect(Math.hypot(out[b * 3] - C[0], out[b * 3 + 2] - C[2])).toBeCloseTo(UNFOLD * Math.hypot(c.pos[b * 3] - C[0], c.pos[b * 3 + 2] - C[2]), 4);
    expect(xyz(out, at("book:b3"))).toEqual(xyz(c.pos, at("book:b3"))); // other clusters stay
    cosmosDisplay(c.pos, c, new Float32Array(c.clusters.length).fill(1), Math.PI / 2, out);
    const p = xyz(c.pos, b), q = xyz(out, b), r = turnPoint(p, Math.PI / 2);
    for (let k = 0; k < 3; k++) expect(q[k]).toBeCloseTo(r[k], 4);
    expect(Math.hypot(q[0], q[2])).toBeCloseTo(Math.hypot(p[0], p[2]), 4);
  });
  it("the entrance starts every node at the core and lands the biggest clusters first", () => {
    const c = buildCosmos(ix, "guru"), e = entranceFrom(c);
    expect(e.from[at("book:b3") * 3 + 1]).toBe(HUB_Y);
    expect(e.delay[at("book:b1")]).toBeLessThan(e.delay[at("book:b3")]);
    expect(e.enter.every(v => v === 1)).toBe(true);
  });
  it("older ?u= links map onto the grouping and the indicator layer", () => {
    const q = (s: string) => parseCosmos(new URLSearchParams(s));
    expect(q("")).toEqual({grouping: "guru", indicators: false});
    expect(q("u=books")).toEqual({grouping: "guru", indicators: false});
    expect(q("u=authors")).toEqual({grouping: "guru", indicators: false});
    expect(q("u=strategies")).toEqual({grouping: "style", indicators: false});
    expect(q("u=categories")).toEqual({grouping: "style", indicators: true});
    expect(q("g=style&ind=1")).toEqual({grouping: "style", indicators: true});
    expect(q("u=books&g=style")).toEqual({grouping: "style", indicators: false});
  });
  it("the stats strip counts straight from the pack, strategies meaning methods", () => {
    const s = Object.fromEntries(cosmosStats(ix).map(x => [x.label, x.value]));
    expect(s).toMatchObject({Gurus: 2, Books: 3, "Strategies (methods)": 4, Variants: 5, Indicators: 2, "Indicator links": 4, "Concept links": 1});
  });
  it("each group row counts its books and the strategies (methods) published in them, from the pack's links", () => {
    const g = buildCosmos(ix, "guru");
    expect(g.clusters.map((c, k) => [c.label, clusterCounts(g)[k]])).toEqual([["Larry Connors", {books: 2, strategies: 3}], ["Larry Williams", {books: 1, strategies: 1}]]);
    expect(clusterTotals(g)).toEqual({groups: 2, books: 3, strategies: 4});
    const st = buildCosmos(ix, "style");
    expect(Object.fromEntries(st.clusters.map((c, k) => [c.key, clusterCounts(st)[k]]))).toEqual({
      "style:breakout": {books: 2, strategies: 3}, "style:mean_reversion": {books: 1, strategies: 1}});
    expect(clusterTotals(st)).toEqual({groups: 2, books: 3, strategies: 4});
    // the indicator layer's clusters are counted apart and never added to the book totals
    const li = buildCosmos(ix, "guru", true), lc = clusterCounts(li);
    li.clusters.forEach((c, k) => { if (c.layer) expect(lc[k]).toEqual({books: c.stars.length, strategies: 0}); });
    expect(clusterTotals(li)).toEqual({groups: 2, books: 3, strategies: 4});
  });
});
