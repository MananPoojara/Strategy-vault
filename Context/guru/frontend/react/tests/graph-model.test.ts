import { describe, expect, it } from "vitest";
import {
  conceptRows, DEFAULT_FILTERS, diverge, enterCost, findPath, indexGraph, lensScale, lensSize, lensValue, matchMask, pageLink,
  parseColor, runLink, shardOf, strategyMatches, type MarketRollup, type UiGraph, type UiNode,
} from "../src/services/graph/model";
import { computeStyles, lerpStyles, type Tokens } from "../src/services/graph/visual";

const R = (p: Partial<MarketRollup> = {}): MarketRollup => ({
  total_runs: 4, significant_runs: 1, significant_label: "1/4 significant", median_cagr: 0.05, median_sharpe: 0.4, median_max_dd: -0.3,
  median_win_rate: 0.55, best_cagr: 0.2, best_cagr_run: "run:s1@cap-us", best_sharpe: 1, best_sharpe_run: "run:s1@cap-us", null_counts: {}, ...p,
});
const rollups = (india: Partial<MarketRollup>, us: Partial<MarketRollup>) => ({india: R(india), us: R(us), all: R(), excluded_nonzero_cost: 0});
const n = (id: string, kind: UiNode["kind"], extra: Partial<UiNode> = {}): UiNode => ({id, kind, label: id.split(":")[1], p3: [0, 0, 0], p2: [0, 0], ...extra});

/* g1 → b1 → s1, s2 ; g2 → b2 → s3. s1 and s3 both use RSI (a busy hub) and SMA; s1 and s3 share the rare primitive "trix". */
function fixture(): UiGraph {
  const nodes: UiNode[] = [
    n("guru:g1", "guru", {galaxy: "guru:g1"}), n("collection:g2", "collection", {galaxy: "collection:g2"}),
    n("book:b1", "book", {galaxy: "guru:g1"}), n("book:b2", "book", {galaxy: "collection:g2"}),
    n("strategy:s1", "strategy", {book: "book:b1", styles: ["mean_reversion"], rollups: rollups({median_cagr: 0.1}, {median_cagr: -0.02}),
      tested: {india: {rollup_verdict: "significant", verdict_counts: {significant: 1, no_edge: 0, thin_data: 0}, holding_counts: {le5: 1, "6to20": 0, gt20: 0, unknown: 0}, significant_label: "1/1 significant"}}}),
    n("strategy:s2", "strategy", {book: "book:b1", styles: ["breakout"], rollups: rollups({median_cagr: null}, {}),
      tested: {us: {rollup_verdict: "no_edge", verdict_counts: {significant: 0, no_edge: 2, thin_data: 0}, holding_counts: {le5: 0, "6to20": 2, gt20: 0, unknown: 0}, significant_label: "0/2 significant"}}}),
    n("strategy:s3", "strategy", {book: "book:b2", styles: ["mean_reversion"], rollups: rollups({}, {})}),
    n("primitive:rsi", "primitive"), n("primitive:trix", "primitive"), n("market:india", "market"), n("verdict:significant", "verdict"),
  ];
  const T = ["AUTHORED", "PUBLISHED_IN", "MEMBER_OF", "USES_PRIMITIVE", "HAS_CONCEPT", "HAS_STYLE", "TRADES_DIRECTION", "TESTED_IN"];
  const i = (id: string) => nodes.findIndex(x => x.id === id);
  const e = (t: string, a: string, b: string): [number, number, number, number] => [T.indexOf(t), i(a), i(b), 1];
  const edges = [
    e("AUTHORED", "guru:g1", "book:b1"), e("AUTHORED", "collection:g2", "book:b2"),
    e("PUBLISHED_IN", "strategy:s1", "book:b1"), e("PUBLISHED_IN", "strategy:s2", "book:b1"), e("PUBLISHED_IN", "strategy:s3", "book:b2"),
    e("USES_PRIMITIVE", "strategy:s1", "primitive:rsi"), e("USES_PRIMITIVE", "strategy:s2", "primitive:rsi"), e("USES_PRIMITIVE", "strategy:s3", "primitive:rsi"),
    e("USES_PRIMITIVE", "strategy:s1", "primitive:trix"), e("USES_PRIMITIVE", "strategy:s3", "primitive:trix"),
    e("TESTED_IN", "strategy:s1", "market:india"), e("TESTED_IN", "strategy:s3", "market:india"),
  ];
  return {format: 1, release: "t", edge_types: T, nodes, edges};
}

describe("graph path finder", () => {
  it("charges 1 + ln(1 + degree) for hubs and excludes Market and Verdict hubs", () => {
    const ix = indexGraph(fixture());
    expect(enterCost(ix, ix.byId.get("book:b1")!)).toBe(1);
    expect(enterCost(ix, ix.byId.get("primitive:rsi")!)).toBeCloseTo(1 + Math.log(4));
    expect(enterCost(ix, ix.byId.get("market:india")!)).toBe(Infinity);
    expect(enterCost(ix, ix.byId.get("verdict:significant")!)).toBe(Infinity);
  });
  it("prefers the rarer hub and never routes through a market", () => {
    const ix = indexGraph(fixture());
    const p = findPath(ix, ix.byId.get("strategy:s1")!, ix.byId.get("strategy:s3")!)!;
    expect(p.nodes.map(i => ix.g.nodes[i].id)).toEqual(["strategy:s1", "primitive:trix", "strategy:s3"]);
    expect(p.cost).toBeCloseTo(1 + Math.log(3) + 1);
    expect(p.edgeTypes).toEqual(["USES_PRIMITIVE", "USES_PRIMITIVE"]);
    expect(findPath(ix, ix.byId.get("strategy:s1")!, ix.byId.get("market:india")!)).toBeNull();
  });
  it("finds guru-to-collection paths through strategies", () => {
    const ix = indexGraph(fixture());
    const p = findPath(ix, ix.byId.get("guru:g1")!, ix.byId.get("collection:g2")!)!;
    expect(p.nodes.map(i => ix.g.nodes[i].id)).toEqual(["guru:g1", "book:b1", "strategy:s1", "primitive:trix", "strategy:s3", "book:b2", "collection:g2"]);
  });
});

describe("graph filters", () => {
  it("verdict and holding filters read the strategy's tested block per market", () => {
    const g = fixture(), s1 = g.nodes[4], s2 = g.nodes[5];
    expect(strategyMatches(s1, {...DEFAULT_FILTERS, market: "india", verdict: "significant"})).toBe(true);
    expect(strategyMatches(s1, {...DEFAULT_FILTERS, market: "us", verdict: "significant"})).toBe(false);
    expect(strategyMatches(s2, {...DEFAULT_FILTERS, market: "all", holding: "6to20"})).toBe(true);
    expect(strategyMatches(s2, {...DEFAULT_FILTERS, market: "all", holding: "le5"})).toBe(false);
  });
  it("min CAGR compares the market median and never matches a missing value", () => {
    const g = fixture();
    expect(strategyMatches(g.nodes[4], {...DEFAULT_FILTERS, market: "india", minCagr: 0.08})).toBe(true);
    expect(strategyMatches(g.nodes[4], {...DEFAULT_FILTERS, market: "us", minCagr: 0})).toBe(false);
    expect(strategyMatches(g.nodes[5], {...DEFAULT_FILTERS, market: "india", minCagr: -1})).toBe(false);
  });
  it("cards and books stay lit when any of their strategies match; hubs stay lit", () => {
    const ix = indexGraph(fixture());
    const m = matchMask(ix, {...DEFAULT_FILTERS, style: "breakout"});
    const on = (id: string) => m[ix.byId.get(id)!];
    expect([on("strategy:s1"), on("strategy:s2"), on("strategy:s3")]).toEqual([false, true, false]);
    expect([on("guru:g1"), on("book:b1"), on("collection:g2"), on("book:b2"), on("primitive:rsi")]).toEqual([true, true, false, false, true]);
    expect(matchMask(ix, {...DEFAULT_FILTERS, kinds: ["book"]}).filter(Boolean)).toHaveLength(2);
  });
});

describe("graph lenses", () => {
  it("scales on fixed domains, clamps, and treats Max DD closer to 0 as better", () => {
    expect(lensScale(0.025, "cagr")).toBeCloseTo(0.5);
    expect(lensScale(1, "cagr")).toBe(1);
    expect(lensScale(-5, "sharpe")).toBe(0);
    expect(lensScale(0, "max_dd")).toBe(1);
    expect(lensScale(-0.7, "max_dd")).toBe(0);
    expect(lensScale(null, "cagr")).toBeNull();
    expect(lensScale(0.3, "kind")).toBeNull();
    expect(lensSize(null)).toBe(0.8);
    expect(lensSize(1)).toBeCloseTo(1.8);
  });
  it("significant % comes from significant_runs / total_runs of the selected market", () => {
    const s1 = fixture().nodes[4];
    expect(lensValue(s1, "sig", "india")).toBe(0.25);
    expect(lensValue(s1, "cagr", "us")).toBe(-0.02);
    expect(lensValue({...s1, rollups: {...s1.rollups!, us: R({total_runs: 0})}}, "sig", "us")).toBeNull();
  });
  it("colours from theme tokens and morphs linearly", () => {
    expect(parseColor("#10adbc")).toEqual([16, 173, 188]);
    expect(parseColor(" #fff")).toEqual([255, 255, 255]);
    expect(parseColor("rgb(1, 2, 3)")).toEqual([1, 2, 3]);
    expect(diverge(0, [255, 0, 0], [0, 0, 0], [0, 255, 0])).toEqual([255, 0, 0]);
    expect(diverge(1, [255, 0, 0], [0, 0, 0], [0, 255, 0])).toEqual([0, 255, 0]);
    const ix = indexGraph(fixture());
    const t: Tokens = {bg: [255, 255, 255], panel: [250, 250, 250], ink: [0, 0, 0], ink2: [80, 80, 80], ink3: [140, 140, 140], steel: [200, 200, 200],
      rule: [220, 220, 220], blue: [0, 0, 255], chart: [0, 128, 255], green: [0, 160, 0], red: [200, 0, 0], bh: [180, 160, 120], dark: false};
    const mask = matchMask(ix, DEFAULT_FILTERS), a = computeStyles(ix, "kind", "all", mask, t), b = computeStyles(ix, "cagr", "india", mask, t);
    const s2 = ix.byId.get("strategy:s2")!;
    expect([...b.color.slice(s2 * 3, s2 * 3 + 3)].map(x => Math.round(x * 255))).toEqual([200, 200, 200]); // null median -> steel
    const out = {color: new Float32Array(a.color.length), size: new Float32Array(a.size.length), alpha: new Float32Array(a.alpha.length)};
    lerpStyles(a, b, 0.5, out);
    expect(out.size[s2]).toBeCloseTo((a.size[s2] + b.size[s2]) / 2);
  });
});

describe("graph helpers", () => {
  it("shards match the Python builder (FNV-1a low byte)", () => {
    expect(shardOf("")).toBe("c5");
    expect(["strategy:f1a", "strategy:rsi2_5d", "strategy:kdta_breadth~x y", "strategy:é"].map(shardOf)).toEqual(["3a", "d2", "62", "16"]);
  });
  it("links to the existing pages and to a run", () => {
    const ix = indexGraph(fixture());
    expect(pageLink(ix, ix.g.nodes[1])).toBe("#/guru/g2");
    expect(pageLink(ix, ix.g.nodes[2])).toBe("#/guru/g1?view=grid&book=b1");
    expect(pageLink(ix, ix.g.nodes[4])).toBe("#/s/s1");
    expect(pageLink(ix, ix.g.nodes[7])).toBeNull();
    expect(runLink("run:f1a@claude-us-dji-full-connors", "DJI", "us")).toBe("#/s/f1a?region=us&tk=DJI");
    expect(runLink("run:f1a@india-index-full-connors", "NIFTY 50")).toBe("#/s/f1a?region=in");
    expect(runLink(null)).toBeNull();
  });
  it("concept rows sum X/Y significant exactly per galaxy", () => {
    const ix = indexGraph(fixture());
    const rows = conceptRows(ix, ix.byId.get("primitive:rsi")!);
    expect(rows.map(r => [ix.g.nodes[r.galaxy].id, r.strategies.length, r.india.significant, r.india.total])).toEqual([
      ["guru:g1", 2, 2, 8], ["collection:g2", 1, 1, 4],
    ]);
  });
});
