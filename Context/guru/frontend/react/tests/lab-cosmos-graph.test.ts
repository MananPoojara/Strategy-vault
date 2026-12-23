import { readFileSync } from "node:fs";
import { expect, it } from "vitest";
import { buildGraph, calls, DEFAULTS_FILE, PRESETS_FILE, RULES_FILE, stable, type Graph } from "../src/features/lab/cosmos/graph";
import { classify, canonLevel } from "../src/features/lab/cosmos/classify";
import { ground, verify, type VerifyContext } from "../src/features/lab/cosmos/verify";
import type { IndicatorRule } from "../src/features/lab/indicator-rules";
import type { Indicator, RuleNode } from "../src/features/lab/types";
import { layout } from "../src/features/lab/cosmos/layout";
import { resolver } from "./fixtures/cosmos";

const none = { volume: false, intraday: false, breadth: false, second_symbol: false, fundamentals: false, derivatives: false, onchain: false, order_flow: false, order_book: false };
const ind = (id: string, category: string, definition: string, o: Partial<Indicator> = {}): Indicator => ({ id, name: id.toUpperCase(), category, placement: "pane", needs: none,
  computed: true, params: [], outputs: [id], first: [], sparse: false, definition, note: "", tv: "", ab: "", ...o });
const INDS: Indicator[] = [
  ind("sma", "Moving averages", "sma = sum(close, n) / n", { placement: "price" }),
  ind("ema", "Moving averages", "ema = alpha·close + (1 − alpha)·ema[1]", { placement: "price" }),
  ind("hma", "Moving averages", "hma = ema(2·ema(n/2) − ema(n), √n), then sma(…) for show", { placement: "price" }),
  ind("macd", "Momentum", "macd = ema(close, fast) − ema(close, slow); signal = ema(macd, 9)", { outputs: ["macd", "signal", "hist"] }),
  ...["o1", "o2", "o3", "o4", "o5"].map((id) => ind(id, "Momentum", `${id} = close − sma(close, n)`)),
  ind("foo", "Momentum", "listed only", { computed: false, note: "not available yet — needs order-book data" }),
  ind("vwap", "Volume", "vwap = cumulative(price·volume) / cumulative(volume)", { placement: "price", needs: { ...none, volume: true } }),
];
const cross = (s: string, op: string): RuleNode => ({ lhs: { s: "close" }, op, rhs: { s } } as unknown as RuleNode);
const level = (s: string, op: string, value: number): RuleNode => ({ lhs: { s }, op, rhs: { value } } as unknown as RuleNode);
const RULES: Record<string, IndicatorRule> = {
  sma: { entry: cross("sma", "crosses_above"), exit: cross("sma", "crosses_below"), tv: "MovingAvg Cross" },
  ema: { entry: cross("ema", "crosses_above"), exit: cross("ema", "crosses_below"), tv: "MovingAvg Cross" },
  hma: { entry: cross("hma", "crosses_above"), exit: null, tv: "HMA break" },
  macd: { entry: { lhs: { s: "macd" }, op: "crosses_above", rhs: { s: "macd", out: "signal" } } as unknown as RuleNode, exit: { lhs: { s: "macd" }, op: "crosses_below", rhs: { s: "macd", out: "signal" } } as unknown as RuleNode, tv: "MACD signal cross" },
  ...Object.fromEntries(["o1", "o2", "o3", "o4", "o5"].map((id) => [id, { entry: level(id, "crosses_above", 0), exit: level(id, "crosses_below", 0), tv: "zero-line cross" }])),
};
const generic = (i: Indicator): RuleNode => cross(i.id, "crosses_above"); // vwap: the price-line branch of firstRule
const PRESETS = [{ id: "green", label: "Nth green candle since entry" }];
const files = {
  [RULES_FILE]: Object.entries(RULES).map(([id, r]) => `  "${id}": ${JSON.stringify(r)},`).join("\n"),
  [DEFAULTS_FILE]: readFileSync("src/features/lab/defaults.ts", "utf8"),
  [PRESETS_FILE]: readFileSync("src/features/lab/rule-tree.ts", "utf8"),
};
const resolve = resolver(new Map(INDS.map((i) => [i.id, i])), files);
const build = (cats?: string[]) => buildGraph({ indicators: INDS, rules: RULES, genericRule: generic, presets: PRESETS, categories: cats });
// the scope comes from the catalogue, never from the graph under test (G1 compares the two)
const ctx = (g: Graph, extra: Partial<VerifyContext> = {}, ids: readonly string[] = INDS.map((i) => i.id)): VerifyContext => {
  const scope = new Set(ids);
  return { scope, computed: new Set(INDS.filter((i) => i.computed && scope.has(i.id)).map((i) => i.id)), resolve, rebuild: () => stable(build()), serialised: stable(g), ...extra };
};
const failing = (g: Graph, c = ctx(g)) => verify(g, c).filter((r) => !r.pass).map((r) => r.gate);

it("the classifier folds operators into the closed patterns and canonicalises levels", () => {
  expect(classify("x", { lhs: { s: "x" }, op: ">=", rhs: { value: 0.50 } } as unknown as RuleNode)).toEqual({ pattern: "above_level", level: "0.5" });
  expect(classify("x", { lhs: { s: "x" }, op: ">", rhs: { value: 0.5 } } as unknown as RuleNode)).toEqual({ pattern: "above_level", level: "0.5" });
  expect(classify("x", null)).toEqual({ pattern: "no_exit" });
  expect(classify("x", { lhs: { s: "close" }, op: "crosses_above", rhs: { s: "x", out: "upper" } } as unknown as RuleNode)).toEqual({ pattern: "price_cross_above_line", output: "upper" });
  expect(classify("x", { lhs: { s: "x" }, op: "=", rhs: { s: "high" } } as unknown as RuleNode)).toEqual({ pattern: "equals_price" });
  expect(classify("x", { lhs: { s: "y" }, op: "crosses_above", rhs: { s: "z" } } as unknown as RuleNode)).toHaveProperty("error");
  expect([canonLevel(0.5), canonLevel(-1), canonLevel(70)]).toEqual(["0.5", "-1", "70"]);
  expect(calls("hma = ema(2·ema(n/2) − ema(n), √n), then sma(…)", "hma", new Set(["ema", "sma", "hma"])).map((c) => c.id)).toEqual(["ema", "sma"]);
});

it("a clean build passes every gate, is byte-stable and counts as the definitions say", () => {
  const g = build();
  expect(ground(g, resolve)).toBe(0);
  expect(verify(g, ctx(g)).filter((r) => !r.pass)).toEqual([]);
  expect(stable(build())).toBe(stable(build()));
  const ids = g.nodes.map((n) => n.id);
  expect(ids).toContain("level:0"); // used by 10 rule edges (5 entries, 5 exits)
  expect(g.edges.filter((e) => e.type === "built_from").map((e) => `${e.from}>${e.to}`)).toEqual(
    ["indicator:hma>indicator:ema", "indicator:hma>indicator:sma", "indicator:macd>indicator:ema", ...["o1", "o2", "o3", "o4", "o5"].map((o) => `indicator:${o}>indicator:sma`)]);
  const vwap = g.edges.find((e) => e.type === "enters_on" && e.from === "indicator:vwap")!;
  expect([vwap.to, vwap.attrs.rule_source, vwap.receipt.source_ref]).toEqual(["pattern:price_cross_above_line", "generic", `${DEFAULTS_FILE}#firstRule`]);
  expect(g.nodes.find((n) => n.id === "indicator:foo")!.attrs.rule_source).toBe("listed_only");
});

it("a slice keeps its categories plus everything they are built from", () => {
  const g = build(["Momentum"]);
  expect(g.nodes.filter((n) => n.kind === "indicator").map((n) => n.id)).toEqual(["indicator:ema", "indicator:foo", "indicator:macd", ...["o1", "o2", "o3", "o4", "o5"].map((o) => `indicator:${o}`), "indicator:sma"]);
  expect(failing(g, ctx(g, { rebuild: () => stable(build(["Momentum"])) }, ["ema", "foo", "macd", "o1", "o2", "o3", "o4", "o5", "sma"]))).toEqual([]);
});

it("each gate fails on a deliberately broken input", () => {
  const broken = (f: (g: Graph) => void) => { const g = build(); ground(g, resolve); f(g); return g; };
  // G0: a node without a name type, an edge receipt without a quote
  expect(failing(broken((g) => { (g.nodes[0] as unknown as Record<string, unknown>).name = undefined; }))).toContain("G0");
  expect(failing(broken((g) => { g.edges[0].receipt.verbatim_quote = ""; }))).toContain("G0");
  // G1: a duplicated node; an indicator that is not a catalogue id
  expect(failing(broken((g) => { g.nodes.push({ ...g.nodes[0] }); }))).toContain("G1");
  expect(failing(broken((g) => { g.nodes.push({ id: "indicator:ghost", kind: "indicator", name: "GHOST", attrs: { rule_source: "listed_only" } }); }))).toContain("G1");
  // G2: an edge to a node that does not exist; a missing category edge
  expect(failing(broken((g) => { g.edges.push({ ...g.edges[0], id: "x", to: "indicator:nowhere" }); }))).toContain("G2");
  expect(failing(broken((g) => { g.edges = g.edges.filter((e) => !(e.type === "in_category" && e.from === "indicator:sma")); }))).toContain("G2");
  // G3: an edge type and a pattern outside the ontology; an unclassified rule
  expect(failing(broken((g) => { (g.edges[0] as unknown as Record<string, unknown>).type = "similar_to"; }))).toContain("G3");
  expect(failing(broken((g) => { g.nodes.push({ id: "pattern:moon_phase", kind: "rule_pattern", name: "Moon", attrs: {} }); }))).toContain("G3");
  // G4: a tampered quote leaves the graph for the quarantine; a verify on an ungrounded graph fails
  const tampered = build(); tampered.edges.find((e) => e.type === "built_from")!.receipt.verbatim_quote = "wma(n) invented";
  expect(ground(tampered, resolve)).toBe(1);
  expect(tampered.quarantine).toEqual([{ gate: "G4", ref: "built_from|indicator:hma|indicator:ema", reason: "quote not in source" }]);
  const unground = build(); unground.edges[0].receipt.verbatim_quote = "not there";
  expect(failing(unground)).toContain("G4");
  // G5: a level written two ways
  expect(failing(broken((g) => { const l = g.nodes.find((n) => n.kind === "level")!; g.nodes.push({ ...l, id: "level:0.0" }); }))).toContain("G5");
  // G6: a rule source that no longer adds up; a built_from self-loop
  expect(failing(broken((g) => { g.nodes.find((n) => n.id === "indicator:vwap")!.attrs.rule_source = "listed_only"; }))).toContain("G6");
  expect(failing(broken((g) => { g.edges.push({ ...g.edges.find((e) => e.type === "built_from")!, id: "self", from: "indicator:sma", to: "indicator:sma" }); }))).toContain("G6");
  // G7: an inferred edge; too much quarantine
  expect(failing(broken((g) => { (g.edges[0].receipt as unknown as Record<string, unknown>).evidence_type = "inferred"; }))).toContain("G7");
  expect(failing(broken((g) => { for (let i = 0; i < 40; i++) g.quarantine.push({ gate: "G3", ref: `${RULES_FILE}#q${i}.entry`, reason: "shape" }); }))).toContain("G7");
  // G8: a rebuild that differs
  const g8 = build(); ground(g8, resolve);
  expect(failing(g8, ctx(g8, { rebuild: () => stable(build()).replace("Moving averages", "Moving Averages") }))).toContain("G8");
});

it("category totals add the building blocks drawn at the centre back, so they sum to the catalogue", () => {
  const sky = layout(build(), "indicators"), ma = sky.galaxies.find((g) => g.id === "Moving averages")!;
  expect([ma.count, ma.atCentre]).toEqual([1, 2]); // hma in the cluster; sma and ema at the centre
  expect(sky.galaxies.reduce((s, g) => s + g.count + (g.atCentre ?? 0), 0)).toBe(INDS.length);
  expect(sky.galaxies.reduce((s, g) => s + g.count, 0) + sky.core.count).toBe(INDS.length);
});

it("constellations occupy the arms of one rotating galaxy with distinct positions", () => {
  const indicators = Array.from({ length: 28 }, (_, k) => ind(`arm${k}`, `Category ${k}`, "listed only", { computed: false }));
  const sky = layout(buildGraph({ indicators, rules: {}, genericRule: generic, presets: PRESETS }), "indicators");
  expect(sky.galaxies.length).toBe(28);
  expect(new Set(sky.galaxies.map(g => g.orbit.arm)).size).toBe(3);
  expect(new Set(sky.galaxies.map(g => g.orbit.rate)).size).toBe(1);
  for (const [i, a] of sky.galaxies.entries()) {
    expect(a.center.reduce((sum, x, axis) => sum + x * a.orbit.axis[axis], 0)).toBeCloseTo(0, 5);
    for (const b of sky.galaxies.slice(i + 1)) {
      expect(Math.hypot(...a.center.map((x, axis) => x - b.center[axis]))).toBeGreaterThan(a.radius + b.radius);
    }
  }
});
