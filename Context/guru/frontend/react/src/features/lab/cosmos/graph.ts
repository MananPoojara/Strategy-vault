/** The indicator cosmos builder (docs/kg/KG_ARCHITECTURE.md): a pure function from the engine catalogue and the lab's rule
 *  table to nodes and edges, every edge with a receipt. Deterministic and byte-stable (docs/kg/KG_SCHEMA.md §3); no model. */
import type { Indicator, RuleNode } from "../types";
import type { IndicatorRule } from "../indicator-rules";
import { ONTOLOGY, type EdgeType, type NodeKind, type PatternId } from "./ontology";
import { classify, isClassified, type Classified } from "./classify";

export interface Receipt {
  source_ref: string; verbatim_quote: string; source_kind: "engine_catalogue" | "frontend_source";
  evidence_type: "explicit"; status: "verified" | "review_flagged" | "rejected";
}
export interface GNode { id: string; kind: NodeKind; name: string; attrs: Record<string, unknown> }
export interface GEdge { id: string; type: EdgeType; from: string; to: string; attrs: Record<string, unknown>; receipt: Receipt }
export interface Quarantined { gate: string; ref: string; reason: string }
export interface Graph { nodes: GNode[]; edges: GEdge[]; quarantine: Quarantined[] }
export interface BuildInput {
  indicators: readonly Indicator[];
  rules: Readonly<Record<string, IndicatorRule>>;
  /** The lab's generic first rule (defaults.ts firstRule) for a computed indicator with no rule of its own. */
  genericRule(ind: Indicator): RuleNode;
  presets: readonly { id: string; label: string }[];
  /** A pilot slice: these categories plus every indicator they are built from (transitively). Absent: the whole catalogue. */
  categories?: readonly string[];
}

export const RULES_FILE = "frontend/react/src/features/lab/indicator-rules.ts";
export const DEFAULTS_FILE = "frontend/react/src/features/lab/defaults.ts";
export const PRESETS_FILE = "frontend/react/src/features/lab/rule-tree.ts";
/** The firstRule branch each generic pattern comes from, quoted from defaults.ts (gate G4 finds it there). */
export const GENERIC_QUOTES: Partial<Record<PatternId, string>> = {
  cross_above_own_output: "if (signal && ind.outputs[0] !== signal) return",
  below_level: "if (levels?.length) return",
  price_cross_above_line: 'if (ind.placement === "price") {',
  rising_bars: 'return { lhs: o, op: short ? "falling" : "rising", bars: 3 }',
};
export const GENERIC_EXIT_QUOTE = "const exit = short ? undefined : INDICATOR_RULES[ind.id]?.exit;";

export const slug = (s: string) => s.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-+|-+$/g, "");
// the id immediately followed by "(" (a call); "sma (TA-Lib default)" with a space is prose, not a dependency
const BUILT_FROM = /\b([a-z][a-z0-9_]*)\(/g;
/** Catalogue ids X's definition calls as functions (self excluded), in first-seen order, with the quote around each call. */
export function calls(def: string, self: string, ids: ReadonlySet<string>): { id: string; quote: string }[] {
  const out = new Map<string, string>();
  for (const m of def.matchAll(BUILT_FROM)) {
    const id = m[1];
    if (id === self || !ids.has(id) || out.has(id)) continue;
    const at = m.index ?? 0;
    out.set(id, def.slice(Math.max(0, at - 24), Math.min(def.length, at + m[0].length + 24)));
  }
  return [...out].map(([id, quote]) => ({ id, quote }));
}

export function buildGraph(inp: BuildInput): Graph {
  const all = new Map(inp.indicators.map((i) => [i.id, i]));
  const ids = new Set(all.keys());
  // scope: every indicator, or a slice closed under built_from so every edge endpoint is in the graph
  let scope = new Set(inp.categories ? inp.indicators.filter((i) => inp.categories!.includes(i.category)).map((i) => i.id) : ids);
  for (let grew = true; grew;) {
    grew = false;
    for (const id of [...scope]) for (const c of calls(all.get(id)!.definition ?? "", id, ids)) if (!scope.has(c.id)) { scope.add(c.id); grew = true; }
  }
  const inds = [...scope].sort().map((id) => all.get(id)!);
  const nodes = new Map<string, GNode>(), edges: GEdge[] = [], quarantine: Quarantined[] = [];
  const node = (id: string, kind: NodeKind, name: string, attrs: Record<string, unknown> = {}) => { if (!nodes.has(id)) nodes.set(id, { id, kind, name, attrs }); };
  const edge = (type: EdgeType, from: string, to: string, receipt: Omit<Receipt, "evidence_type" | "status">, attrs: Record<string, unknown> = {}, suffix = "") =>
    edges.push({ id: `${type}|${from}|${to}${suffix}`, type, from, to, attrs, receipt: { ...receipt, evidence_type: "explicit", status: "verified" } });
  const cat = (id: string, field: string, quote: string) => ({ source_ref: `catalogue:indicators[${id}].${field}`, verbatim_quote: quote, source_kind: "engine_catalogue" as const });

  for (const p of Object.keys(ONTOLOGY.rule_patterns).sort() as PatternId[]) node(`pattern:${p}`, "rule_pattern", ONTOLOGY.rule_patterns[p].name, { takes_level: ONTOLOGY.rule_patterns[p].takes_level });
  const ruleUses: { ind: string; side: "entry" | "exit"; c: Classified; receipt: Omit<Receipt, "evidence_type" | "status"> }[] = [];
  for (const ind of inds) {
    const rid = `indicator:${ind.id}`, own = inp.rules[ind.id];
    const source = !ind.computed ? "listed_only" : own ? "explicit" : "generic";
    node(rid, "indicator", ind.name, { category: ind.category, placement: ind.placement, computed: ind.computed, outputs: ind.outputs,
      params: ind.params.map((p) => p.key), definition: ind.definition, note: ind.note, tv_name: ind.tv, ab_name: ind.ab, rule_source: source,
      ...(own ? { rule_note: own.tv } : {}) });
    const cid = `category:${slug(ind.category)}`;
    node(cid, "category", ind.category);
    edge("in_category", rid, cid, cat(ind.id, "category", ind.category));
    node(`placement:${ind.placement}`, "placement", ind.placement);
    edge("placed_on", rid, `placement:${ind.placement}`, cat(ind.id, "placement", ind.placement));
    for (const k of Object.keys(ind.needs).sort()) if ((ind.needs as unknown as Record<string, boolean>)[k]) {
      node(`need:${k}`, "data_need", k);
      edge("needs_data", rid, `need:${k}`, cat(ind.id, "needs", `"${k}":true`));
    }
    for (const c of calls(ind.definition ?? "", ind.id, ids)) edge("built_from", rid, `indicator:${c.id}`, cat(ind.id, "definition", c.quote));
    if (!ind.computed) continue;
    const sides: ["entry" | "exit", RuleNode | null][] = own ? [["entry", own.entry], ["exit", own.exit]] : [["entry", inp.genericRule(ind)], ["exit", null]];
    for (const [side, rule] of sides) {
      const c = classify(ind.id, rule);
      const ref = own ? `${RULES_FILE}#${ind.id}.${side}` : side === "entry" ? `${DEFAULTS_FILE}#firstRule` : `${DEFAULTS_FILE}#ownExit`;
      if (!isClassified(c)) { quarantine.push({ gate: "G3", ref, reason: c.error }); continue; }
      const quote = own ? (rule === null ? '"exit":null' : JSON.stringify(rule)) : side === "entry" ? GENERIC_QUOTES[c.pattern] : GENERIC_EXIT_QUOTE;
      if (!quote) { quarantine.push({ gate: "G4", ref, reason: `generic rule gave ${c.pattern}, which has no quoted firstRule branch` }); continue; }
      const receipt = { source_ref: ref, verbatim_quote: quote, source_kind: "frontend_source" as const };
      const attrs = { rule_source: source, ...(c.level !== undefined ? { level: c.level } : {}), ...(c.bars !== undefined ? { bars: c.bars } : {}), ...(c.output ? { output: c.output } : {}) };
      edge(side === "entry" ? "enters_on" : "exits_on", rid, `pattern:${c.pattern}`, receipt, attrs);
      ruleUses.push({ ind: ind.id, side, c, receipt });
    }
  }
  // levels: a node for every canonical level used by at least level_node_min_uses rule edges in scope
  const uses = new Map<string, number>();
  for (const u of ruleUses) if (u.c.level !== undefined) uses.set(u.c.level, (uses.get(u.c.level) ?? 0) + 1);
  const levels = new Set([...uses].filter(([, n]) => n >= ONTOLOGY.level_node_min_uses).map(([v]) => v));
  for (const v of [...levels].sort((a, b) => Number(a) - Number(b))) node(`level:${v}`, "level", v, { value: v });
  for (const u of ruleUses) if (u.c.level !== undefined && levels.has(u.c.level)) edge("uses_level", `indicator:${u.ind}`, `level:${u.c.level}`, u.receipt, { side: u.side }, `|${u.side}`);
  for (const p of [...inp.presets].sort((a, b) => a.id.localeCompare(b.id))) {
    node(`exit_preset:${p.id}`, "exit_preset", p.label);
    edge("closes_no_exit", `exit_preset:${p.id}`, "pattern:no_exit", { source_ref: `${PRESETS_FILE}#EXIT_PRESETS.${p.id}`, verbatim_quote: `id: "${p.id}"`, source_kind: "frontend_source" });
  }
  const order = (a: string, b: string) => (a < b ? -1 : a > b ? 1 : 0);
  return {
    nodes: [...nodes.values()].sort((a, b) => order(a.id, b.id)),
    edges: edges.sort((a, b) => order(a.type, b.type) || order(a.from, b.from) || order(a.to, b.to) || order(a.id, b.id)),
    quarantine: quarantine.sort((a, b) => order(a.ref, b.ref) || order(a.gate, b.gate)),
  };
}

/** Byte-stable JSON: object keys sorted, two-space indent, "\n" line ends, trailing newline (docs/kg/KG_SCHEMA.md §3). */
export function stable(v: unknown): string {
  const sort = (x: unknown): unknown => Array.isArray(x) ? x.map(sort)
    : x && typeof x === "object" ? Object.fromEntries(Object.keys(x as object).sort().map((k) => [k, sort((x as Record<string, unknown>)[k])])) : x;
  return JSON.stringify(sort(v), null, 2) + "\n";
}

/** The headline numbers (docs/kg/KG_SCHEMA.md §5, H1–H7), counted from the graph itself. */
export function headlines(g: Graph) {
  const inds = g.nodes.filter((n) => n.kind === "indicator");
  const src = (s: string) => inds.filter((n) => n.attrs.rule_source === s).length;
  const exits = g.edges.filter((e) => e.type === "exits_on");
  const per = (type: EdgeType) => {
    const m: Record<string, Record<string, number>> = {};
    for (const e of g.edges.filter((x) => x.type === type)) { const p = e.to.slice(8), s = String(e.attrs.rule_source); (m[p] ??= {})[s] = (m[p][s] ?? 0) + 1; }
    return m;
  };
  return {
    H1_catalogue_entries: inds.length,
    H2: { computed: inds.filter((n) => n.attrs.computed).length, listed_only: inds.filter((n) => !n.attrs.computed).length },
    H3: { own_rule: src("explicit"), generic_rule: src("generic") },
    H4: { has_exit: exits.filter((e) => e.to !== "pattern:no_exit").length, no_exit: exits.filter((e) => e.to === "pattern:no_exit").length },
    H5: { entry: per("enters_on"), exit: per("exits_on") },
    H6_built_from: g.edges.filter((e) => e.type === "built_from").length,
    H7_level_nodes: g.nodes.filter((n) => n.kind === "level").length,
  };
}
