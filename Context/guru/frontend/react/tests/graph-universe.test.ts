import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { DEFAULT_FILTERS, findPath, indexGraph, matchMask, type MarketRollup, type UiGraph, type UiNode } from "../src/services/graph/model";
import {
  aggregateLinks, arc, CORE_SCALE, displayPositions, frameNodes, glowSize, highlightAlpha, importance, importances, keyLine, keyNumbers,
  litAlpha, modeCamera, modeCounts, modeLayout, modeStyles, modeTopLabels, modeVis, morphFrame, MORPH_STAGGER, neighbourhood, parseMode,
  searchNodes, shellPoint, spaceColors, spiralPack, startMorph, topLabels, trailPoints, universeStyles, VIS_HIDDEN, VIS_SATELLITE, VIS_STAR,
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

describe("universe modes: layout", () => {
  const dist = (p: Float32Array, a: number, b: number) => Math.hypot(p[a * 3] - p[b * 3], p[a * 3 + 1] - p[b * 3 + 1], p[a * 3 + 2] - p[b * 3 + 2]);
  const norm = (p: Float32Array, a: number) => Math.hypot(p[a * 3], p[a * 3 + 2]); // distance from the axis of the disc
  it("parses the mode from the URL and falls back to all", () => {
    expect(parseMode("books")).toBe("books");
    expect(parseMode("categories")).toBe("categories");
    expect(parseMode("planets")).toBe("all");
    expect(parseMode(null)).toBe("all");
  });
  it("each mode shows one kind as stars; a book's author and strategies are satellites in Books", () => {
    expect(modeVis("all", "method")).toBe(VIS_STAR);
    expect(modeVis("books", "book")).toBe(VIS_STAR);
    expect(modeVis("books", "guru")).toBe(VIS_SATELLITE);
    expect(modeVis("books", "strategy")).toBe(VIS_SATELLITE);
    expect(modeVis("books", "primitive")).toBe(VIS_HIDDEN);
    expect(modeVis("authors", "collection")).toBe(VIS_STAR);
    expect(modeVis("authors", "book")).toBe(VIS_SATELLITE);
    expect(modeVis("categories", "style")).toBe(VIS_STAR);
    expect(modeVis("categories", "concept")).toBe(VIS_STAR);
    expect(modeVis("categories", "strategy")).toBe(VIS_HIDDEN);
    expect(modeVis("categories", "market")).toBe(VIS_HIDDEN);
  });
  it("spiral packing puts the largest item in the centre and never overlaps equal discs", () => {
    const r = Array.from({length: 120}, () => 10), {xz, outer} = spiralPack(r, 2);
    expect(xz[0]).toBe(0); expect(xz[1]).toBe(0);
    let min = Infinity;
    for (let a = 0; a < r.length; a++) for (let b = a + 1; b < r.length; b++) min = Math.min(min, Math.hypot(xz[a * 2] - xz[b * 2], xz[a * 2 + 1] - xz[b * 2 + 1]));
    expect(min).toBeGreaterThanOrEqual(20);
    expect(outer).toBeLessThan(12 * Math.sqrt(120) * 1.6); // compact: about the area of the discs
    const kept = spiralPack([5, 5], 0, 8);
    expect(Math.hypot(kept.xz[0], kept.xz[1])).toBeGreaterThan(8); // a reserved centre stays free
  });
  it("satellite shells sit at the given radius", () => {
    for (let j = 0; j < 7; j++) expect(Math.hypot(...shellPoint(j, 7, 12))).toBeCloseTo(12, 5);
  });
  it("all mode keeps the pack positions", () => {
    const L = modeLayout(ix, "all");
    expect([...L.pos]).toEqual([...displayPositions(ix)]);
    expect(L.vis.every(v => v === VIS_STAR)).toBe(true);
  });
  it("books mode groups books into author galaxies with the author at the centre and strategies around their book", () => {
    const L = modeLayout(ix, "books"), p = L.pos;
    expect(L.vis[at("book:b1")]).toBe(VIS_STAR);
    expect(L.vis[at("primitive:rsi")]).toBe(VIS_HIDDEN);
    // the heavier galaxy (g1: 2 strategies) is packed in the middle
    expect(norm(p, at("guru:g1"))).toBeLessThan(norm(p, at("collection:g2")));
    expect(dist(p, at("book:b1"), at("guru:g1"))).toBeLessThan(dist(p, at("book:b1"), at("collection:g2")));
    expect(dist(p, at("strategy:s1"), at("book:b1"))).toBeLessThan(25);
    expect(dist(p, at("strategy:s1"), at("book:b1"))).toBeGreaterThan(1);
    expect(dist(p, at("strategy:s1"), at("strategy:s2"))).toBeGreaterThan(1);
    expect(L.radius).toBeGreaterThan(0);
  });
  it("authors mode packs the biggest author in the centre; books wait on a shell around their author", () => {
    const L = modeLayout(ix, "authors"), p = L.pos;
    expect(norm(p, at("guru:g1"))).toBeLessThan(norm(p, at("collection:g2")));
    expect(L.vis[at("book:b2")]).toBe(VIS_SATELLITE);
    expect(dist(p, at("book:b2"), at("collection:g2"))).toBeLessThan(dist(p, at("book:b2"), at("guru:g1")));
  });
  it("categories mode keeps only hubs, busiest first", () => {
    const L = modeLayout(ix, "categories"), p = L.pos;
    expect(L.vis[at("primitive:rsi")]).toBe(VIS_STAR);
    expect(L.vis[at("strategy:s1")]).toBe(VIS_HIDDEN);
    expect(norm(p, at("primitive:rsi"))).toBeLessThan(norm(p, at("primitive:trix")));
  });
  it("layouts are deterministic", () => {
    expect([...modeLayout(ix, "books").pos]).toEqual([...modeLayout(ix, "books").pos]);
  });
  it("mode styles fade non-stars out and keep satellites ready; colours are untouched", () => {
    const base = universeStyles(ix, "kind", "all", ix.g.nodes.map(() => true), light, imp);
    const L = modeLayout(ix, "books"), st = modeStyles(base, L.vis, "books");
    expect(st.color).toBe(base.color);
    expect(st.alpha[at("book:b1")]).toBe(base.alpha[at("book:b1")]);
    expect(st.size[at("book:b1")]).toBeGreaterThan(base.size[at("book:b1")]);
    expect(st.alpha[at("guru:g1")]).toBe(0);
    expect(st.size[at("guru:g1")]).toBe(base.size[at("guru:g1")]);
    expect(st.alpha[at("primitive:rsi")]).toBe(0);
    expect(st.size[at("primitive:rsi")]).toBeLessThan(base.size[at("primitive:rsi")]);
    expect(modeStyles(base, modeLayout(ix, "all").vis, "all")).toBe(base);
  });
  it("lighting a book in Books shows its author and strategies, never hidden hubs", () => {
    const L = modeLayout(ix, "books"), base = modeStyles(universeStyles(ix, "kind", "all", ix.g.nodes.map(() => true), light, imp), L.vis, "books");
    const N = neighbourhood(ix, at("book:b1"), imp), a = litAlpha(base.alpha, L.vis, N.lit);
    expect(a[at("guru:g1")]).toBeGreaterThanOrEqual(0.55);
    expect(a[at("strategy:s1")]).toBeGreaterThanOrEqual(0.55);
    expect(a[at("book:b2")]).toBeCloseTo(base.alpha[at("book:b2")] * 0.2);
    const H = neighbourhood(ix, at("strategy:s1"), imp), b = litAlpha(base.alpha, L.vis, H.lit);
    expect(b[at("primitive:rsi")]).toBe(0);
    // with every node a star, mode lighting is plain highlighting
    expect([...litAlpha(base.alpha, modeLayout(ix, "all").vis, N.lit)]).toEqual([...highlightAlpha(base.alpha, N.lit, 0.2)]);
    expect(litAlpha(base.alpha, L.vis, null)).toBe(base.alpha);
  });
  it("names at rest follow the mode", () => {
    expect(modeTopLabels(ix, "authors", imp)).toEqual([at("guru:g1"), at("collection:g2")]);
    expect(modeTopLabels(ix, "categories", imp)).toEqual([at("primitive:rsi"), at("primitive:trix")]);
    expect(modeTopLabels(ix, "books", imp)).toContain(at("book:b1"));
  });
  it("counts come from the pack", () => {
    const c = modeCounts(ix);
    expect(c.books).toBe(2); expect(c.authors).toBe(2); expect(c.categories).toBe(2); expect(c.galaxiesWithBooks).toBe(2);
    expect(c.guru).toBe(1); expect(c.collection).toBe(1); expect(c.primitive).toBe(2);
  });
});

describe("universe modes: transitions", () => {
  const all = modeLayout(ix, "all"), books = modeLayout(ix, "books");
  it("stars fly from where they are, new stars start in the centre, unseen nodes jump", () => {
    const live = all.pos.slice(), m = startMorph(live, all.vis, books);
    const b1 = at("book:b1"), g1 = at("guru:g1");
    expect([...m.from.slice(b1 * 3, b1 * 3 + 3)]).toEqual([...live.slice(b1 * 3, b1 * 3 + 3)]);
    expect(m.enter[b1]).toBe(0);
    // books → authors: authors were satellites, so they bloom out of the centre
    const m2 = startMorph(books.pos.slice(), books.vis, modeLayout(ix, "authors"));
    expect(m2.enter[g1]).toBe(1);
    expect([...m2.from.slice(g1 * 3, g1 * 3 + 3)]).toEqual([0, 0, 0]);
    // the first frame of the page: everything blooms
    const m3 = startMorph(new Float32Array(all.pos.length), null, all);
    expect(m3.enter.every(e => e === 1)).toBe(true);
    // a hub hidden in books and in authors never travels visibly
    const m4 = startMorph(books.pos.slice(), books.vis, modeLayout(ix, "authors")), r = at("primitive:rsi");
    expect([...m4.from.slice(r * 3, r * 3 + 3)]).toEqual([...m4.to.slice(r * 3, r * 3 + 3)]);
  });
  it("frames start at the old layout and land exactly on the new one", () => {
    const m = startMorph(all.pos.slice(), all.vis, books), n = books.vis.length, out = new Float32Array(n * 3), grow = new Float32Array(n);
    expect(morphFrame(m, 0, out, grow)).toBe(false);
    expect([...out]).toEqual([...m.from]);
    expect(morphFrame(m, 1, out, grow)).toBe(true);
    expect([...out]).toEqual([...books.pos]);
    expect(grow.every(g => g === 1)).toBe(true);
  });
  it("blooms outward: inner stars are further along than outer ones mid-way, and grow with progress", () => {
    const L = modeLayout(ix, "categories"), m = startMorph(new Float32Array(L.pos.length), null, L), n = L.vis.length;
    const out = new Float32Array(n * 3), grow = new Float32Array(n), inner = at("primitive:rsi"), outer = at("primitive:trix");
    expect(m.delay[inner]).toBeLessThan(m.delay[outer]);
    expect(Math.max(...m.delay)).toBeLessThanOrEqual(MORPH_STAGGER + 1e-6);
    morphFrame(m, 0.45, out, grow);
    expect(grow[inner]).toBeGreaterThan(grow[outer]);
    let last = -1;
    for (const t of [0.1, 0.3, 0.5, 0.7, 0.9, 1]) { morphFrame(m, t, out, grow); expect(grow[outer]).toBeGreaterThanOrEqual(last); last = grow[outer]; }
  });
  it("the camera frames a mode from above and backs off on a tall phone screen", () => {
    expect(modeCamera(all, 1.6)).toEqual({phi: 1.2, r: 1450});
    const big = {...books, radius: 600}, wide = modeCamera(big, 1.6), tall = modeCamera(big, 0.46);
    expect(wide.phi).toBeLessThan(1.2);
    expect(tall.r).toBeGreaterThan(wide.r);
  });
});
