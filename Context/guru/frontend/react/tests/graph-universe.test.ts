import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { DEFAULT_FILTERS, findPath, indexGraph, matchMask, type MarketRollup, type UiGraph, type UiNode } from "../src/services/graph/model";
import {
  aggregateLinks, arc, CORE_SCALE, displayPositions, frameNodes, glowSize, highlightAlpha, importance, importances, keyLine, keyNumbers,
  neighbourhood, searchNodes, spaceColors, topLabels, trailPoints, universeStyles,
} from "../src/services/graph/universe";
import type { Tokens } from "../src/services/graph/visual";

const R = (p: Partial<MarketRollup> = {}): MarketRollup => ({
  total_runs: 4, significant_runs: 1, significant_label: "1/4 significant", median_cagr: 0.05, median_sharpe: 0.4, median_max_dd: -0.3,
  median_win_rate: 0.55, best_cagr: 0.2, best_cagr_run: "run:s1@cap-us", best_sharpe: 1, best_sharpe_run: "run:s1@cap-us", null_counts: {}, ...p,
});
const rollups = (all: Partial<MarketRollup> = {}) => ({india: R(), us: R(), all: R(all), excluded_nonzero_cost: 0});
const n = (id: string, kind: UiNode["kind"], extra: Partial<UiNode> = {}): UiNode => ({id, kind, label: id.split(":")[1], p3: [0, 0, 0], p2: [0, 0], ...extra});

/* Two galaxies (g1: b1 → s1, s2; g2: b2 → s3). RSI is a busy hub, TRIX a rare one, the market and verdict hubs sit in the core. */
function fixture(): UiGraph {
  const nodes: UiNode[] = [
    n("guru:g1", "guru", {galaxy: "guru:g1", p3: [600, 0, 0], label: "Larry Connors", rollups: rollups({total_runs: 40, significant_runs: 12, significant_label: "12/40 significant"})}),
    n("collection:g2", "collection", {galaxy: "collection:g2", p3: [-600, 0, 0], label: "Stocks & Commodities authors"}),
    n("book:b1", "book", {galaxy: "guru:g1", p3: [580, 20, 0], label: "Short Term Trading Strategies"}),
    n("book:b2", "book", {galaxy: "collection:g2", p3: [-580, 20, 0]}),
    n("strategy:s1", "strategy", {book: "book:b1", p3: [570, 30, 5], label: "RSI(2) pullback", rollups: rollups({total_runs: 17, significant_runs: 5, significant_label: "5/17 significant", median_sharpe: 0.9})}),
    n("strategy:s2", "strategy", {book: "book:b1", p3: [570, 40, -5], rollups: rollups({total_runs: 0, significant_runs: 0, significant_label: "0/0 significant", median_sharpe: null})}),
    n("strategy:s3", "strategy", {book: "book:b2", p3: [-570, 30, 0], rollups: rollups({median_sharpe: -0.4})}),
    n("primitive:rsi", "primitive", {p3: [10, 0, 0], label: "RSI"}), n("primitive:trix", "primitive", {p3: [0, 10, 0], label: "TRIX"}),
    n("market:india", "market", {p3: [0, 0, 10]}), n("verdict:significant", "verdict", {p3: [0, -10, 0]}),
  ];
  const T = ["AUTHORED", "PUBLISHED_IN", "MEMBER_OF", "USES_PRIMITIVE", "HAS_CONCEPT", "HAS_STYLE", "TRADES_DIRECTION", "TESTED_IN"];
  const i = (id: string) => nodes.findIndex(x => x.id === id);
  const e = (t: string, a: string, b: string): [number, number, number, number] => [T.indexOf(t), i(a), i(b), 1];
  return {format: 1, release: "t", edge_types: T, nodes, edges: [
    e("AUTHORED", "guru:g1", "book:b1"), e("AUTHORED", "collection:g2", "book:b2"),
    e("PUBLISHED_IN", "strategy:s1", "book:b1"), e("PUBLISHED_IN", "strategy:s2", "book:b1"), e("PUBLISHED_IN", "strategy:s3", "book:b2"),
    e("USES_PRIMITIVE", "strategy:s1", "primitive:rsi"), e("USES_PRIMITIVE", "strategy:s2", "primitive:rsi"), e("USES_PRIMITIVE", "strategy:s3", "primitive:rsi"),
    e("USES_PRIMITIVE", "strategy:s1", "primitive:trix"), e("USES_PRIMITIVE", "strategy:s3", "primitive:trix"),
    e("TESTED_IN", "strategy:s1", "market:india"), e("TESTED_IN", "strategy:s3", "market:india"),
  ]};
}
const ix = indexGraph(fixture());
const at = (id: string) => ix.byId.get(id)!;
const imp = importances(ix);
const light: Tokens = {bg: [242, 249, 250], panel: [255, 255, 255], ink: [11, 42, 51], ink2: [52, 82, 92], ink3: [107, 138, 147], steel: [203, 226, 231], rule: [225, 239, 242],
  blue: [6, 122, 135], chart: [10, 163, 180], green: [10, 154, 82], red: [224, 45, 60], bh: [143, 169, 179], dark: false};
const dark: Tokens = {...light, bg: [13, 23, 39], panel: [19, 33, 53], ink: [237, 245, 253], blue: [101, 188, 233], dark: true};
const lum = (c: number[]) => (c[0] * 299 + c[1] * 587 + c[2] * 114) / 1000;

describe("universe sizes and layout", () => {
  it("importance is strategies for galaxies and books, linked strategies for hubs, zero-cost runs for a strategy", () => {
    expect(importance(ix, at("guru:g1"))).toBe(2);
    expect(importance(ix, at("book:b2"))).toBe(1);
    expect(importance(ix, at("primitive:rsi"))).toBe(3);
    expect(importance(ix, at("strategy:s1"))).toBe(17);
    expect(importance(ix, at("strategy:s2"))).toBe(0);
  });
  it("glow size grows with importance on a log scale, galaxies largest", () => {
    expect(glowSize("guru", 400)).toBeGreaterThan(glowSize("guru", 10));
    expect(glowSize("guru", 10)).toBeGreaterThan(glowSize("book", 10));
    expect(glowSize("strategy", 100) - glowSize("strategy", 10)).toBeCloseTo(glowSize("strategy", 10) - glowSize("strategy", 0.1), 0);
  });
  it("spreads only the hub core; galaxies keep the pack's positions", () => {
    const p = displayPositions(ix);
    expect(p[at("guru:g1") * 3]).toBe(600);
    expect(p[at("primitive:rsi") * 3]).toBeCloseTo(10 * CORE_SCALE);
  });
  it("labels the biggest galaxies and hubs only", () => {
    expect(topLabels(ix, imp, 1, 1)).toEqual([at("guru:g1"), at("primitive:rsi")]);
  });
});

describe("universe hover and focus", () => {
  it("a guru lights its books and its whole galaxy, and draws guru → book → strategy links", () => {
    const nb = neighbourhood(ix, at("guru:g1"), imp);
    expect([...nb.lit].sort()).toEqual([at("guru:g1"), at("book:b1"), at("strategy:s1"), at("strategy:s2")].sort());
    expect(nb.edges).toContainEqual([at("guru:g1"), at("book:b1")]);
    expect(nb.edges).toContainEqual([at("book:b1"), at("strategy:s1")]);
    expect(nb.lit.has(at("strategy:s3"))).toBe(false);
  });
  it("a hub lights its strategies, strongest first, and caps the drawn links", () => {
    const nb = neighbourhood(ix, at("primitive:rsi"), imp, 2);
    expect(nb.lit.size).toBe(4);
    expect(nb.edges).toHaveLength(2);
    expect(nb.edges[0]).toEqual([at("primitive:rsi"), at("strategy:s1")]); // 17 runs beats 4 and 0
  });
  it("dims everything outside the lit set and keeps lit nodes visible", () => {
    const base = new Float32Array([1, 0.3, 1]);
    expect([...highlightAlpha(base, new Set([1]), 0.2)].map(v => +v.toFixed(2))).toEqual([0.2, 0.55, 0.2]);
    expect(highlightAlpha(base, null)).toBe(base);
  });
  it("the tooltip line uses the vault's X/Y significant wording", () => {
    expect(keyLine(ix, at("guru:g1"), "all", imp)).toBe("2 strategies · 12/40 significant");
    expect(keyLine(ix, at("strategy:s2"), "all", imp)).toBe("no zero-cost runs");
    expect(keyLine(ix, at("primitive:trix"), "all", imp)).toBe("2 strategies");
  });
  it("the card shows 3–4 key numbers and a metric lens swaps in its own median", () => {
    expect(keyNumbers(ix, at("guru:g1"), "all", "kind", imp).map(k => [k.label, k.value])).toEqual([
      ["Strategies", "2"], ["Runs", "12/40 significant"], ["Median Sharpe", "0.40"], ["Median CAGR", "5.0%"]]);
    expect(keyNumbers(ix, at("strategy:s1"), "all", "win_rate", imp).map(k => k.label)).toEqual(["Runs", "Median Sharpe", "Median CAGR", "Median win rate"]);
    expect(keyNumbers(ix, at("primitive:rsi"), "all", "kind", imp).map(k => k.value)).toEqual(["3", "2"]);
  });
  it("search ranks gurus before books before strategies and never offers methods", () => {
    expect(searchNodes(ix, "connors").map(x => x.id)).toEqual(["guru:g1"]);
    expect(searchNodes(ix, "s").length).toBe(0);
    expect(searchNodes(ix, "rsi").map(x => x.kind)).toEqual(["strategy", "primitive"]);
  });
});

describe("universe lenses", () => {
  const mask = matchMask(ix, DEFAULT_FILTERS);
  it("a metric lens recolours red → green on the fixed domain and resizes the glow", () => {
    const st = universeStyles(ix, "sharpe", "all", mask, light, imp);
    const c = (id: string) => [...st.color.slice(at(id) * 3, at(id) * 3 + 3)].map(v => Math.round(v * 255));
    const good = c("strategy:s1"), bad = c("strategy:s3");
    expect(good[1]).toBeGreaterThan(good[0]); // green wins for Sharpe 0.9
    expect(bad[0]).toBeGreaterThan(bad[1]); // red wins for Sharpe -0.4
    expect(st.size[at("strategy:s1")]).toBeGreaterThan(st.size[at("strategy:s3")]);
  });
  it("no zero-cost runs renders neutral and fainter; hubs step back under a metric lens", () => {
    const kind = universeStyles(ix, "kind", "all", mask, light, imp), lens = universeStyles(ix, "sharpe", "all", mask, light, imp);
    expect(lens.alpha[at("strategy:s2")]).toBeLessThan(kind.alpha[at("strategy:s2")]);
    expect(lens.alpha[at("primitive:rsi")]).toBeLessThan(kind.alpha[at("primitive:rsi")]);
  });
  it("galaxy lens: a galaxy's books and strategies share its hue; filtered-out nodes dim in place", () => {
    const st = universeStyles(ix, "kind", "all", mask, light, imp);
    const c = (id: string) => [...st.color.slice(at(id) * 3, at(id) * 3 + 3)];
    expect(c("book:b1")).toEqual(c("strategy:s1"));
    const dimmed = universeStyles(ix, "kind", "all", mask.map((m, i) => i !== at("strategy:s1") && m), light, imp);
    expect(dimmed.alpha[at("strategy:s1")]).toBeLessThan(0.2);
  });
});

describe("universe path and canvas", () => {
  it("the path trail follows the hub-penalised path and never passes Market or Verdict", () => {
    const p = findPath(ix, at("guru:g1"), at("collection:g2"))!;
    expect(p.nodes.map(i => ix.g.nodes[i].kind)).not.toContain("market");
    expect(p.nodes).toContain(at("primitive:trix")); // the rare hub, not the busy RSI
    const pos = displayPositions(ix), tr = trailPoints(pos, p.nodes, 20);
    expect(tr.t[0]).toBe(0);
    expect(tr.t[tr.t.length - 1]).toBeCloseTo(1);
    expect([...tr.xyz.slice(0, 3)]).toEqual([...pos.slice(at("guru:g1") * 3, at("guru:g1") * 3 + 3)]);
    expect(trailPoints(pos, [at("guru:g1")]).t.length).toBe(0);
  });
  it("frames a path so all of it is in view", () => {
    const pos = displayPositions(ix), f = frameNodes(pos, [at("guru:g1"), at("collection:g2")]);
    expect(f.c[0]).toBeCloseTo(0);
    expect(f.r).toBeGreaterThan(600);
  });
  it("galaxy threads go to each galaxy's most-used core hubs only", () => {
    const links = aggregateLinks(ix, 3, 1);
    expect(links.every(l => ["primitive", "concept", "style"].includes(ix.g.nodes[l.hub].kind))).toBe(true);
    expect(links.filter(l => l.galaxy === at("guru:g1")).map(l => ix.g.nodes[l.hub].id)).toEqual(["primitive:rsi", "primitive:trix"]);
    expect(arc([0, 0, 0], [10, 0, 0], 4)).toHaveLength(15);
  });
  it("the canvas has its own night in light and dark themes, with light text", () => {
    for (const t of [light, dark]) {
      const sc = spaceColors(t);
      expect(lum(sc.deep)).toBeLessThan(40);
      expect(lum(sc.text)).toBeGreaterThan(170);
    }
  });
});

describe("graph lazy loading", () => {
  it("the route registry imports only the lazy stub; three.js is never imported by the app", () => {
    const pages = readFileSync("src/app/custom-pages.ts", "utf8");
    expect(pages).toMatch(/import \{ GraphRoute \} from "\.\.\/pages\/graph\/GraphRoute"/);
    const imports = pages.split("\n").filter(l => /^import /.test(l)).join("\n");
    expect(imports).not.toMatch(/GraphPage|Universe|three|services\/graph/);
    const route = readFileSync("src/pages/graph/GraphRoute.tsx", "utf8");
    expect(route).toMatch(/lazy\(\(\) => import\("\.\/GraphPage"\)\)/);
    const page = readFileSync("src/pages/graph/GraphPage.tsx", "utf8");
    expect(page).toMatch(/lazy\(\(\) => import\("\.\/Universe"\)\)/);
    expect(page).not.toMatch(/from "\.\/Universe"/);
  });
});
