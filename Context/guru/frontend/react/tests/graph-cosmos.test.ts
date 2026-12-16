import { describe, expect, it } from "vitest";
import { indexGraph, type UiGraph, type UiNode } from "../src/services/graph/model";
import {
  blocksOf, breath, BURST_FLAT, buildCosmos, closeRelatives, clusterCounts, clusterTotals, cosmosDisplay, cosmosStats, dandelion, entranceFrom, guruOf, HUB_Y, jaccard,
  LINK_AUTHORED, LINK_PUBLISHED, LINK_STRATEGY, LINK_STYLE, linkLit, mapStats, parseCosmos, relax, ringPoint, sphereDir, styleOf, turnPoint,
  UNFOLD, VIS_CORE, VIS_HIDDEN, VIS_HUB, VIS_IND, VIS_INNER, VIS_LEAF, VIS_STAR,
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
  it("by guru: each cluster is a guru's burst (hub, books, their variants); strategies (methods) form the centre ring", () => {
    const c = buildCosmos(ix, "guru");
    expect(c.clusters.map(k => [k.label, k.stars.length, k.leaves.length])).toEqual([["Larry Connors", 2, 4], ["Larry Williams", 1, 1]]);
    expect(c.vis[at("guru:connors")]).toBe(VIS_HUB);
    expect(c.vis[at("book:b1")]).toBe(VIS_STAR);
    expect(c.vis[at("strategy:v1")]).toBe(VIS_LEAF);
    expect(c.vis[at("method:m1")]).toBe(VIS_CORE);
    expect(c.vis[at("primitive:rsi")]).toBe(VIS_HIDDEN); // indicators are a separate layer, off by default
    expect(c.clusters.some(k => k.layer)).toBe(false);
    expect(c.fan.get(at("method:m2"))).toEqual([at("book:b2")]);
    expect(c.fan.get(at("book:b2"))?.sort()).toEqual([at("method:m2"), at("method:m3")].sort());
    // the hub is the cluster's centre; a book and its variants belong to the book's cluster and sit inside its radius
    expect(xyz(c.pos, at("guru:connors"))).toEqual(c.clusters[0].c.map(v => Math.fround(v)));
    for (const i of [at("book:b1"), at("strategy:v1"), at("strategy:v1b"), at("strategy:v3")]) {
      expect(c.clusterOf[i]).toBe(0);
      const C = c.clusters[0].c;
      expect(Math.hypot(c.pos[i * 3] - C[0], c.pos[i * 3 + 1] - C[1], c.pos[i * 3 + 2] - C[2])).toBeLessThanOrEqual(c.clusters[0].r + 1e-3);
    }
    // every strategy lies on the ring (radius within a thin band), at the ring's height; every book outside it
    for (const m of c.core) {
      expect(Math.abs(Math.hypot(c.pos[m * 3], c.pos[m * 3 + 2]) / c.hubR - 1)).toBeLessThan(0.05);
      expect(Math.abs(c.pos[m * 3 + 1] - HUB_Y)).toBeLessThan(c.hubR * 0.03);
    }
    for (const b of c.stars) expect(Math.hypot(c.pos[b * 3], c.pos[b * 3 + 2])).toBeGreaterThan(c.hubR);
    // the biggest clusters are the coloured ones
    expect(c.clusters.every(k => k.major)).toBe(true);
  });
  it("inside the ring: the top styles by guru (not the catch-all), the top gurus and collections by style", () => {
    const g = buildCosmos(ix, "guru");
    expect(g.inner).toEqual([at("style:mean_reversion")]); // breakout has no HAS_STYLE edge in the fixture
    expect(g.vis[at("style:mean_reversion")]).toBe(VIS_INNER);
    for (const i of g.inner) expect(Math.hypot(g.pos[i * 3], g.pos[i * 3 + 2])).toBeLessThan(g.hubR);
    const st = buildCosmos(ix, "style");
    expect(st.inner).toEqual([at("guru:connors"), at("guru:williams")]);
  });
  it("by style: the clusters are styles, keyed to the style node, which is the hub", () => {
    const c = buildCosmos(ix, "style");
    expect(c.clusters.map(k => k.label).sort()).toEqual(["Breakout", "Mean reversion"]);
    const b = c.clusters.find(k => k.label === "Breakout")!;
    expect(b.node).toBe(at("style:breakout"));
    expect(c.vis[at("style:breakout")]).toBe(VIS_HUB);
  });
  it("clusters never overlap each other or the ring", () => {
    for (const g of ["guru", "style"] as const) {
      const c = buildCosmos(ix, g);
      for (const a of c.clusters) {
        expect(Math.hypot(a.c[0], a.c[2])).toBeGreaterThanOrEqual(c.hubR + a.r);
        for (const b of c.clusters) if (a !== b) expect(Math.hypot(a.c[0] - b.c[0], a.c[2] - b.c[2])).toBeGreaterThanOrEqual(a.r + b.r);
      }
    }
  });
  it("close relatives join books that share an indicator", () => {
    const blocks = new Map([[1, [10, 11]], [2, [10]], [3, [20]], [4, [10, 11]]]);
    expect(closeRelatives([1, 2, 3, 4], blocks)).toEqual([[1, 4], [2, 4]]);
  });
  it("the indicator layer adds indicator and concept clusters whose arcs go to the strategies that use them", () => {
    const c = buildCosmos(ix, "guru", true);
    const layer = c.clusters.filter(k => k.layer);
    expect(layer.map(k => k.label)).toEqual(["Indicators", "Concepts"]);
    expect(c.vis[at("primitive:rsi")]).toBe(VIS_IND);
    expect(c.fan.get(at("primitive:rsi"))?.sort()).toEqual([at("method:m1"), at("method:m2")].sort());
    expect(c.fan.get(at("concept:stop"))).toEqual([at("method:m1")]);
    // no USES_PRIMITIVE / HAS_CONCEPT edge is drawn as a resting link
    for (let l = 0; l < c.linkKind.length; l++) for (const e of [c.links[l * 2], c.links[l * 2 + 1]]) expect(c.vis[e]).not.toBe(VIS_IND);
  });
  it("links are pack edges between drawn nodes: guru → book, variant → book, strategy → book (and style → variant by style)", () => {
    const c = buildCosmos(ix, "guru"), T = ix.g.edge_types;
    const kinds = [0, 0, 0, 0];
    for (let l = 0; l < c.linkKind.length; l++) {
      const a = c.links[l * 2], b = c.links[l * 2 + 1], k = c.linkKind[l];
      kinds[k]++;
      if (k === LINK_STRATEGY) expect(ix.g.nodes[a].book).toBe(ix.g.nodes[b].id);
      else expect(ix.g.edges.some(([t, x, y]) => x === a && y === b && T[t] === (k === LINK_AUTHORED ? "AUTHORED" : "PUBLISHED_IN"))).toBe(true);
    }
    expect(kinds).toEqual([3, 5, 4, 0]); // 3 AUTHORED, 5 PUBLISHED_IN, 4 strategies with a book; the inner style's edge is not drawn
    expect(mapStats(ix, c)).toEqual({strategies: 4, variants: 5, books: 3, groups: 2, links: 12});
    // per-node index: each link is listed under both of its ends
    for (let i = 0; i < c.vis.length; i++) for (let q = c.linkAt[i]; q < c.linkAt[i + 1]; q++) {
      const l = c.linkIds[q]; expect([c.links[l * 2], c.links[l * 2 + 1]]).toContain(i);
    }
    const st = buildCosmos(ix, "style"), sk = [...st.linkKind];
    expect(sk.filter(k => k === LINK_STYLE)).toHaveLength(1); // v1 → mean reversion, inside its own cluster
    const l = sk.indexOf(LINK_STYLE);
    expect(st.links[l * 2]).toBe(at("style:mean_reversion"));
    expect(sk.filter(k => k === LINK_AUTHORED)).toHaveLength(3); // the gurus sit inside the ring by style
    expect(sk.filter(k => k === LINK_PUBLISHED)).toHaveLength(5);
  });
  it("pointing at a node lights its own links; a hub lights its whole cluster", () => {
    const c = buildCosmos(ix, "guru"), b2 = at("book:b2");
    const L = linkLit(c, b2);
    expect(L.nodes).toEqual(new Set([b2, at("guru:connors"), at("strategy:v2"), at("strategy:v3"), at("method:m2"), at("method:m3")]));
    const H = linkLit(c, at("guru:connors"));
    for (const i of [at("book:b1"), at("book:b2"), at("strategy:v1"), at("method:m1"), at("method:m3")]) expect(H.nodes.has(i)).toBe(true);
    expect(H.nodes.has(at("book:b3"))).toBe(false);
    expect(H.links).toHaveLength(2 + 4 + 3); // 2 AUTHORED + 4 PUBLISHED_IN + 3 strategy links of Connors' books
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
  it("burst geometry: books near the hub, variants out toward the rim; ring points on the ring; relax separates circles", () => {
    const d = dandelion([3, 0, 5], 100, 1);
    expect(d.book).toHaveLength(3);
    expect(d.leaf.map(l => l.length)).toEqual([3, 0, 5]);
    for (const p of d.book) expect(Math.hypot(p[0], p[1] / BURST_FLAT, p[2])).toBeLessThanOrEqual(36 + 1e-9);
    for (const l of d.leaf) for (const p of l) { const r = Math.hypot(p[0], p[1] / BURST_FLAT, p[2]); expect(r).toBeGreaterThanOrEqual(50 - 1e-9); expect(r).toBeLessThanOrEqual(100 + 1e-9); }
    expect(Math.hypot(...dandelion([4], 50, 2).book[0])).toBe(0); // a lone book sits at the hub
    for (let k = 0; k < 20; k++) expect(Math.hypot(...sphereDir(k, 20, 3))).toBeCloseTo(1, 9);
    for (let k = 0; k < 50; k++) { const p = ringPoint(k, 50, 200, k); expect(Math.abs(Math.hypot(p[0], p[2]) - 200)).toBeLessThanOrEqual(7.01); }
    const xz = [[0, 0], [5, 0], [0, 5], [300, 0]], r = [40, 30, 20, 10];
    relax(xz, r, 50, 4);
    for (let a = 0; a < 4; a++) {
      expect(Math.hypot(xz[a][0], xz[a][1])).toBeGreaterThanOrEqual(50 + r[a] - 1e-6);
      for (let b = a + 1; b < 4; b++) expect(Math.hypot(xz[a][0] - xz[b][0], xz[a][1] - xz[b][1])).toBeGreaterThanOrEqual(r[a] + r[b] + 4 - 1e-6);
    }
  });
  it("clusters breathe gently, each in its own phase", () => {
    for (let t = 0; t < 30; t += 0.7) for (let k = 0; k < 5; k++) { expect(breath(k, t)).toBeGreaterThanOrEqual(0.97); expect(breath(k, t)).toBeLessThanOrEqual(1.03); }
    expect(breath(0, 1)).not.toBeCloseTo(breath(1, 1), 3);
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
