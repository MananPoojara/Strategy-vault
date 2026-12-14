/** The verifier (docs/kg/KG_ARCHITECTURE.md §2): gates G0–G8 as code, each with a precise pass/fail rule. A build may only be
 *  shown when every gate passes; G4 failures leave the graph for the quarantine before the other gates run. */
import { ONTOLOGY } from "./ontology";
import { canonLevel } from "./classify";
import type { GEdge, Graph } from "./graph";

export interface GateResult { gate: string; pass: boolean; detail: string }
export interface VerifyContext {
  /** The catalogue ids in scope (the graph's own scope: whole catalogue, or the pilot slice closure). */
  scope: ReadonlySet<string>;
  computed: ReadonlySet<string>;
  /** Source text for a receipt's source_ref (G4); absent: G4 is reported as not run (the browser has no source files). */
  resolve?: (ref: string) => string | undefined;
  /** The same build again, serialised (G8). */
  rebuild?: () => string;
  serialised?: string;
}

const KINDS: ReadonlySet<string> = new Set(Object.keys(ONTOLOGY.node_kinds));
const TYPES: ReadonlySet<string> = new Set(Object.keys(ONTOLOGY.edge_types.deterministic));
const PATTERNS: ReadonlySet<string> = new Set(Object.keys(ONTOLOGY.rule_patterns));
const NEEDS: ReadonlySet<string> = new Set(ONTOLOGY.data_needs);
const PLACES: ReadonlySet<string> = new Set(ONTOLOGY.placements);
const RECEIPT = ONTOLOGY.receipt_fields;
const norm = (s: string) => s.replace(/\s+/g, " ").trim();
const str = (v: unknown) => typeof v === "string" && v.length > 0;

/** G4 grounding: an edge whose quote is not in its source leaves the graph for the quarantine. Returns the moved count. */
export function ground(g: Graph, resolve: (ref: string) => string | undefined): number {
  const keep: GEdge[] = [];
  for (const e of g.edges) {
    const text = resolve(e.receipt.source_ref);
    const ok = text !== undefined && norm(text).includes(norm(e.receipt.verbatim_quote))
      && (e.type !== "built_from" || e.receipt.verbatim_quote.includes(`${e.to.slice("indicator:".length)}(`));
    if (ok) keep.push(e); else g.quarantine.push({ gate: "G4", ref: e.id, reason: text === undefined ? `source ${e.receipt.source_ref} not found` : "quote not in source" });
  }
  const moved = g.edges.length - keep.length;
  g.edges = keep;
  return moved;
}

export function verify(g: Graph, ctx: VerifyContext): GateResult[] {
  const out: GateResult[] = [];
  const gate = (name: string, problems: string[], ok = `ok`) => out.push({ gate: name, pass: problems.length === 0, detail: problems.length ? `${problems.length}: ${problems.slice(0, 5).join("; ")}` : ok });
  const ids = new Set(g.nodes.map((n) => n.id));
  // G0 contract: every record has its required, non-empty fields of the right type
  const g0: string[] = [];
  for (const n of g.nodes) if (!str(n.id) || !str(n.kind) || typeof n.name !== "string" || !n.attrs || typeof n.attrs !== "object") g0.push(`node ${n.id ?? "?"}`);
  for (const e of g.edges) {
    if (![e.id, e.type, e.from, e.to].every(str) || !e.attrs || !e.receipt) { g0.push(`edge ${e.id ?? "?"}`); continue; }
    for (const f of RECEIPT) if (!str((e.receipt as unknown as Record<string, unknown>)[f])) g0.push(`edge ${e.id} receipt.${f}`);
  }
  for (const q of g.quarantine) if (![q.gate, q.ref, q.reason].every(str)) g0.push(`quarantine ${q.ref ?? "?"}`);
  gate("G0", g0, `${g.nodes.length} nodes, ${g.edges.length} edges, ${g.quarantine.length} quarantined`);
  // G1 identity: one indicator node per catalogue id in scope, nothing else; no duplicate IDs
  const g1: string[] = [];
  if (ids.size !== g.nodes.length) g1.push(`${g.nodes.length - ids.size} duplicate node IDs`);
  const indNodes = new Set(g.nodes.filter((n) => n.kind === "indicator").map((n) => n.id.slice("indicator:".length)));
  for (const id of ctx.scope) if (!indNodes.has(id)) g1.push(`catalogue id ${id} has no node`);
  for (const id of indNodes) if (!ctx.scope.has(id)) g1.push(`indicator ${id} is not a catalogue id in scope`);
  if (new Set(g.edges.map((e) => e.id)).size !== g.edges.length) g1.push("duplicate edge IDs");
  gate("G1", g1, `${indNodes.size} indicator nodes = ${ctx.scope.size} catalogue ids`);
  // G2 referential integrity and per-kind counts against the sources
  const g2: string[] = [];
  for (const e of g.edges) for (const end of [e.from, e.to]) if (!ids.has(end)) g2.push(`${e.id}: no node ${end}`);
  const count = (t: string) => g.edges.filter((e) => e.type === t).length;
  for (const [t, want] of [["in_category", ctx.scope.size], ["placed_on", ctx.scope.size], ["enters_on", ctx.computed.size], ["exits_on", ctx.computed.size]] as const)
    if (count(t) !== want) g2.push(`${t} ${count(t)} ≠ ${want}`);
  gate("G2", g2, `endpoints exist; in_category = placed_on = ${ctx.scope.size}, enters_on = exits_on = ${ctx.computed.size}`);
  // G3 closed ontology
  const g3: string[] = [];
  for (const n of g.nodes) {
    if (!KINDS.has(n.kind)) g3.push(`node kind ${n.kind}`);
    if (n.kind === "rule_pattern" && !PATTERNS.has(n.id.slice(8))) g3.push(`pattern ${n.id}`);
    if (n.kind === "data_need" && !NEEDS.has(n.id.slice(5))) g3.push(`need ${n.id}`);
    if (n.kind === "placement" && !PLACES.has(n.id.slice(10))) g3.push(`placement ${n.id}`);
  }
  for (const e of g.edges) if (!TYPES.has(e.type)) g3.push(`edge type ${e.type}`);
  for (const q of g.quarantine) if (q.gate === "G3") g3.push(`unclassified ${q.ref}: ${q.reason}`);
  gate("G3", g3, `${KINDS.size} node kinds, ${TYPES.size} edge types, ${PATTERNS.size} patterns`);
  // G4 verbatim grounding (run by ground() before verify; here: what remains must be grounded, quarantine counted)
  if (!ctx.resolve) out.push({ gate: "G4", pass: true, detail: "not run here (no source files); run by the check" });
  else {
    const bad = g.edges.filter((e) => { const t = ctx.resolve!(e.receipt.source_ref); return t === undefined || !norm(t).includes(norm(e.receipt.verbatim_quote)); });
    const moved = g.quarantine.filter((q) => q.gate === "G4").length;
    gate("G4", bad.map((e) => e.id), `${g.edges.length} edges grounded in their sources; ${moved} moved to quarantine`);
  }
  // G5 alias normalisation: one canonical ID per level value; operator aliases fold > and >= together
  const g5: string[] = [];
  const lv = g.nodes.filter((n) => n.kind === "level");
  for (const n of lv) if (canonLevel(Number(n.id.slice(6))) !== n.id.slice(6)) g5.push(`${n.id} is not canonical`);
  if (new Set(lv.map((n) => Number(n.id.slice(6)))).size !== lv.length) g5.push("two level nodes share a value");
  const alias = ONTOLOGY.operator_aliases as Record<string, string>;
  if (alias[">"] !== alias[">="] || alias["<"] !== alias["<="]) g5.push("> / >= or < / <= map apart");
  gate("G5", g5, `${lv.length} level nodes, all canonical`);
  // G6 sanity: disjoint buckets add up; no built_from self-loops; level nodes meet their threshold
  const g6: string[] = [];
  const inds = g.nodes.filter((n) => n.kind === "indicator");
  const by = (s: string) => inds.filter((n) => n.attrs.rule_source === s).length;
  if (by("explicit") + by("generic") !== ctx.computed.size) g6.push(`own ${by("explicit")} + generic ${by("generic")} ≠ computed ${ctx.computed.size}`);
  if (by("explicit") + by("generic") + by("listed_only") !== inds.length) g6.push("rule sources do not add up to the indicators");
  for (const t of ["enters_on", "exits_on"]) {
    const per = new Map<string, number>(); for (const e of g.edges.filter((x) => x.type === t)) per.set(e.to, (per.get(e.to) ?? 0) + 1);
    const sum = [...per.values()].reduce((a, b) => a + b, 0); if (sum !== ctx.computed.size) g6.push(`${t} per pattern sums to ${sum} ≠ ${ctx.computed.size}`);
  }
  for (const e of g.edges) if (e.type === "built_from" && e.from === e.to) g6.push(`self-loop ${e.id}`);
  for (const n of lv) if (g.edges.filter((e) => e.to === n.id).length < ONTOLOGY.level_node_min_uses) g6.push(`${n.id} has under ${ONTOLOGY.level_node_min_uses} uses`);
  gate("G6", g6, "buckets add up; no self-loops; levels meet the threshold");
  // G7 drift and ratio guard: no inferred edges; rule quarantine at most 1 % of rule edges
  const g7: string[] = [];
  const inferred = g.edges.filter((e) => e.receipt.evidence_type !== "explicit").length;
  if (inferred) g7.push(`${inferred} inferred edges (ontology 1.0 allows none)`);
  const ruleEdges = count("enters_on") + count("exits_on"), ruleQ = g.quarantine.filter((q) => /indicator-rules|defaults/.test(q.ref) || /\|(enters_on|exits_on)\|/.test(q.ref)).length;
  if (ruleEdges + ruleQ > 0 && ruleQ / (ruleEdges + ruleQ) > 0.01) g7.push(`rule quarantine ${ruleQ} of ${ruleEdges + ruleQ} > 1 %`);
  if (g.edges.length + g.quarantine.length > 0 && g.quarantine.length / (g.edges.length + g.quarantine.length) > 0.2) g7.push(`quarantine ${g.quarantine.length} > 20 % of edges`);
  gate("G7", g7, `0 inferred edges; rule quarantine ${ruleQ} of ${ruleEdges + ruleQ}`);
  // G8 reproducibility: the same inputs give byte-identical output
  if (!ctx.rebuild || ctx.serialised === undefined) out.push({ gate: "G8", pass: true, detail: "not run here; run by the check" });
  else { const again = ctx.rebuild(); gate("G8", again === ctx.serialised ? [] : [`rebuild differs (${again.length} vs ${ctx.serialised.length} bytes)`], `two builds byte-identical (${ctx.serialised.length} bytes)`); }
  return out;
}
