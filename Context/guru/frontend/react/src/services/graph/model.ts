/** Knowledge-graph pack model: types, filters, lenses, path finder and concept roll-ups.
 *  Pure functions only (no DOM), so they are unit-tested in tests/graph-model.test.ts.
 *  Pack contract: docs/kg/KG_SCHEMA.md (ui/graph.json, metric roll-ups); ontology: docs/kg/ONTOLOGY.json. */

export type Market = "india" | "us" | "all";
export type Kind = "guru" | "collection" | "book" | "method" | "strategy" | "primitive" | "concept" | "style" | "holding_bucket" | "direction" | "verdict" | "market";
export type VerdictKey = "significant" | "no_edge" | "thin_data";
export type HoldingKey = "le5" | "6to20" | "gt20" | "unknown";

export interface MarketRollup {
  total_runs: number; significant_runs: number; significant_label: string;
  median_cagr: number | null; median_sharpe: number | null; median_max_dd: number | null; median_win_rate: number | null;
  best_cagr: number | null; best_cagr_run: string | null; best_sharpe: number | null; best_sharpe_run: string | null;
  null_counts: Record<string, number>;
}
export interface Rollups { india: MarketRollup; us: MarketRollup; all: MarketRollup; excluded_nonzero_cost: number }
export interface Tested { rollup_verdict: VerdictKey | null; verdict_counts: Record<VerdictKey, number>; holding_counts: Record<HoldingKey, number>; significant_label: string }
export interface UiNode {
  id: string; kind: Kind; label: string; p3: [number, number, number]; p2: [number, number];
  galaxy?: string; profile_kind?: string; pub_year?: number | null; book?: string; styles?: string[]; direction?: string;
  rollups?: Rollups; tested?: Partial<Record<"india" | "us", Tested>>;
}
export type UiEdge = [number, number, number, number];
export interface UiGraph { format: number; release: string; edge_types: string[]; nodes: UiNode[]; edges: UiEdge[] }

export interface Receipt { source_kind: "vault_text" | "book_pdf"; source_ref_id: string; verbatim_quote: string; evidence_type: string; status: string;
  locator: { field_path?: string; file_sha256?: string; page?: number } }
export interface DetailRun { id: string; instrument: string; market: "india" | "us"; verdict: VerdictKey; holding: HoldingKey; zero_cost: boolean;
  cagr?: number | null; sharpe?: number | null; max_dd?: number | null; win_rate?: number | null; trades?: number | null; t_stat?: number | null }
export interface Detail { rules: { index: number; kind: string; text: string }[]; runs: DetailRun[]; receipts: Record<string, Receipt[]> }

export const HUB_KINDS: readonly Kind[] = ["primitive", "concept", "style", "holding_bucket", "direction", "verdict", "market"];
/** docs/kg/ONTOLOGY.json path_finder: Market and Verdict hubs are never part of a path (decision 3). */
export const PATH_EXCLUDED: readonly Kind[] = ["market", "verdict"];
export const PATH_HUBS: readonly Kind[] = ["primitive", "concept", "style", "holding_bucket", "direction"];

/** An indexed graph: adjacency over the ui edges (undirected for navigation), node lookup. */
export interface Indexed {
  g: UiGraph; byId: Map<string, number>; adj: number[][]; adjType: number[][]; degree: number[];
  strategiesOf: Map<number, number[]>; // card/book index -> strategy indexes
}

export function indexGraph(g: UiGraph): Indexed {
  const n = g.nodes.length, adj: number[][] = Array.from({length: n}, () => []), adjType: number[][] = Array.from({length: n}, () => []);
  for (const [t, a, b] of g.edges) { adj[a].push(b); adjType[a].push(t); adj[b].push(a); adjType[b].push(t); }
  const byId = new Map(g.nodes.map((x, i) => [x.id, i]));
  const strategiesOf = new Map<number, number[]>();
  const push = (k: number, s: number) => { const l = strategiesOf.get(k); if (l) l.push(s); else strategiesOf.set(k, [s]); };
  g.nodes.forEach((x, i) => {
    if (x.kind !== "strategy") return;
    const b = x.book ? byId.get(x.book) : undefined;
    if (b === undefined) return;
    push(b, i);
    const card = g.nodes[b].galaxy ? byId.get(g.nodes[b].galaxy!) : undefined;
    if (card !== undefined) push(card, i);
  });
  return {g, byId, adj, adjType, degree: adj.map(l => l.length), strategiesOf};
}

// ---------------------------------------------------------------- filters

export interface Filters {
  market: Market; kinds: Kind[]; verdict: "" | VerdictKey; holding: "" | HoldingKey; style: string;
  minCagr: number | null; minSharpe: number | null; query: string;
}
export const DEFAULT_FILTERS: Filters = {market: "all", kinds: [], verdict: "", holding: "", style: "", minCagr: null, minSharpe: null, query: ""};

const tested = (x: UiNode, m: Market): Tested[] => (m === "all" ? [x.tested?.india, x.tested?.us] : [x.tested?.[m]]).filter(Boolean) as Tested[];

/** Does one strategy match the run-level filters? Verdict = at least one counted run with that verdict in the market;
 *  holding = at least one counted run in that bucket; min CAGR/Sharpe compare the market's MEDIAN (nulls never match). */
export function strategyMatches(x: UiNode, f: Filters): boolean {
  const r = x.rollups?.[f.market];
  if (f.verdict && !tested(x, f.market).some(t => (t.verdict_counts[f.verdict as VerdictKey] || 0) > 0)) return false;
  if (f.holding && !tested(x, f.market).some(t => (t.holding_counts[f.holding as HoldingKey] || 0) > 0)) return false;
  if (f.style && !(x.styles || []).includes(f.style)) return false;
  if (f.minCagr !== null && !(r && r.median_cagr !== null && r.median_cagr >= f.minCagr)) return false;
  if (f.minSharpe !== null && !(r && r.median_sharpe !== null && r.median_sharpe >= f.minSharpe)) return false;
  return true;
}

const runFiltersActive = (f: Filters) => !!(f.verdict || f.holding || f.style || f.minCagr !== null || f.minSharpe !== null);

/** Boolean mask over nodes: which are highlighted (true) or dimmed (false). Cards and books match when any of their
 *  strategies match; hubs always match unless a kind filter excludes them. Dimmed nodes stay in place (stable layout). */
export function matchMask(ix: Indexed, f: Filters): boolean[] {
  const {g} = ix, q = f.query.trim().toLowerCase(), active = runFiltersActive(f);
  const strat = g.nodes.map(x => x.kind === "strategy" && (!active || strategyMatches(x, f)));
  return g.nodes.map((x, i) => {
    if (f.kinds.length && !f.kinds.includes(x.kind)) return false;
    if (q && !x.label.toLowerCase().includes(q) && !x.id.toLowerCase().includes(q)) return false;
    if (x.kind === "strategy") return strat[i];
    if (!active) return true;
    if (x.kind === "guru" || x.kind === "collection" || x.kind === "book") return (ix.strategiesOf.get(i) || []).some(s => strat[s]);
    if (x.kind === "method") return ix.adj[i].some(s => strat[s]);
    return true;
  });
}

// ---------------------------------------------------------------- lenses

export type Lens = "kind" | "cagr" | "sharpe" | "max_dd" | "win_rate" | "sig";
export const LENSES: {id: Lens; label: string}[] = [
  {id: "kind", label: "Galaxy / kind"}, {id: "cagr", label: "CAGR"}, {id: "sharpe", label: "Sharpe"},
  {id: "max_dd", label: "Max DD"}, {id: "win_rate", label: "Win rate"}, {id: "sig", label: "Significant %"},
];
/** Fixed domains so colours mean the same thing on every node and every market. [bad, good]. */
export const LENS_DOMAIN: Record<Exclude<Lens, "kind">, [number, number]> = {
  cagr: [-0.1, 0.15], sharpe: [-0.5, 1], max_dd: [-0.7, 0], win_rate: [0.35, 0.75], sig: [0, 0.5],
};

export function lensValue(x: UiNode, lens: Lens, m: Market): number | null {
  const r = x.rollups?.[m];
  if (!r || lens === "kind") return null;
  if (lens === "sig") return r.total_runs ? r.significant_runs / r.total_runs : null;
  const v = r[`median_${lens}` as keyof MarketRollup];
  return typeof v === "number" ? v : null;
}

/** 0 (worst) … 1 (best), clamped; null when the node has no value (rendered neutral). Max DD: closer to 0 is better. */
export function lensScale(v: number | null, lens: Lens): number | null {
  if (v === null || lens === "kind" || !Number.isFinite(v)) return null;
  const [lo, hi] = LENS_DOMAIN[lens];
  return Math.min(1, Math.max(0, (v - lo) / (hi - lo)));
}

/** Point size multiplier for a lens value (neutral 1). */
export const lensSize = (t: number | null) => (t === null ? 0.8 : 0.7 + 1.1 * t);

// ---------------------------------------------------------------- colours (theme tokens)

export type RGB = [number, number, number];
export function parseColor(s: string, fallback: RGB = [128, 128, 128]): RGB {
  const v = s.trim();
  let m = /^#([0-9a-f]{3})$/i.exec(v);
  if (m) return [...m[1]].map(c => parseInt(c + c, 16)) as RGB;
  m = /^#([0-9a-f]{6})/i.exec(v);
  if (m) return [0, 2, 4].map(i => parseInt(m![1].slice(i, i + 2), 16)) as RGB;
  m = /^rgba?\(\s*([\d.]+)[ ,]+([\d.]+)[ ,]+([\d.]+)/i.exec(v);
  if (m) return [+m[1], +m[2], +m[3]];
  return fallback;
}
export const mix = (a: RGB, b: RGB, t: number): RGB => [0, 1, 2].map(i => Math.round(a[i] + (b[i] - a[i]) * t)) as RGB;
/** Diverging scale red → steel → green for t in [0,1]. */
export const diverge = (t: number, red: RGB, mid: RGB, green: RGB): RGB => (t < 0.5 ? mix(red, mid, t * 2) : mix(mid, green, (t - 0.5) * 2));

// ---------------------------------------------------------------- path finder

/** Cost of entering node v: 1, plus ln(1 + degree) when v is a hub (primitive, concept, style, holding, direction).
 *  Market and Verdict hubs are excluded (Infinity). docs/kg/ONTOLOGY.json path_finder. */
export function enterCost(ix: Indexed, v: number): number {
  const k = ix.g.nodes[v].kind;
  if (PATH_EXCLUDED.includes(k)) return Infinity;
  return 1 + (PATH_HUBS.includes(k) ? Math.log(1 + ix.degree[v]) : 0);
}

export interface PathResult { nodes: number[]; cost: number; edgeTypes: string[] }

/** Dijkstra with a binary heap; deterministic tie-break on node index. */
export function findPath(ix: Indexed, from: number, to: number): PathResult | null {
  if (from === to) return {nodes: [from], cost: 0, edgeTypes: []};
  if (enterCost(ix, from) === Infinity || enterCost(ix, to) === Infinity) return null;
  const n = ix.g.nodes.length, dist = new Float64Array(n).fill(Infinity), prev = new Int32Array(n).fill(-1), prevT = new Int32Array(n).fill(-1);
  const heap: [number, number][] = [];
  const push = (d: number, v: number) => {
    heap.push([d, v]);
    let i = heap.length - 1;
    while (i > 0) { const p = (i - 1) >> 1; if (less(heap[i], heap[p])) { [heap[i], heap[p]] = [heap[p], heap[i]]; i = p; } else break; }
  };
  const pop = (): [number, number] => {
    const top = heap[0], last = heap.pop()!;
    if (heap.length) {
      heap[0] = last;
      let i = 0;
      for (;;) {
        const l = 2 * i + 1, r = l + 1;
        let s = i;
        if (l < heap.length && less(heap[l], heap[s])) s = l;
        if (r < heap.length && less(heap[r], heap[s])) s = r;
        if (s === i) break;
        [heap[i], heap[s]] = [heap[s], heap[i]]; i = s;
      }
    }
    return top;
  };
  dist[from] = 0; push(0, from);
  while (heap.length) {
    const [d, u] = pop();
    if (d > dist[u]) continue;
    if (u === to) break;
    const nb = ix.adj[u], ty = ix.adjType[u];
    for (let k = 0; k < nb.length; k++) {
      const v = nb[k], c = enterCost(ix, v);
      if (c === Infinity) continue;
      const nd = d + c;
      if (nd < dist[v] || (nd === dist[v] && u < prev[v])) { dist[v] = nd; prev[v] = u; prevT[v] = ty[k]; push(nd, v); }
    }
  }
  if (dist[to] === Infinity) return null;
  const nodes: number[] = [], edgeTypes: string[] = [];
  for (let v = to; v !== -1; v = prev[v]) { nodes.push(v); if (prev[v] !== -1) edgeTypes.push(ix.g.edge_types[prevT[v]]); }
  return {nodes: nodes.reverse(), cost: dist[to], edgeTypes: edgeTypes.reverse()};
}
const less = (a: [number, number], b: [number, number]) => a[0] < b[0] || (a[0] === b[0] && a[1] < b[1]);

// ---------------------------------------------------------------- concept diff

export interface ConceptRow {
  galaxy: number; strategies: number[];
  india: {significant: number; total: number}; us: {significant: number; total: number};
  medianSharpe: {india: number | null; us: number | null};
}

const median = (v: number[]): number | null => {
  if (!v.length) return null;
  const s = [...v].sort((a, b) => a - b), h = s.length >> 1;
  return s.length % 2 ? s[h] : (s[h - 1] + s[h]) / 2;
};

/** For one primitive/concept/style hub: its strategies grouped by galaxy (author card), with exact summed
 *  "X/Y significant" counts per market and the median of the strategies' median Sharpe (labelled as such in the UI). */
export function conceptRows(ix: Indexed, hub: number): ConceptRow[] {
  const {g} = ix, groups = new Map<number, number[]>();
  for (const s of ix.adj[hub]) {
    const x = g.nodes[s];
    if (x.kind !== "strategy" || !x.book) continue;
    const b = ix.byId.get(x.book), gal = b !== undefined && g.nodes[b].galaxy ? ix.byId.get(g.nodes[b].galaxy!) : undefined;
    if (gal === undefined) continue;
    const l = groups.get(gal);
    if (l) { if (!l.includes(s)) l.push(s); } else groups.set(gal, [s]);
  }
  const rows: ConceptRow[] = [...groups].map(([galaxy, strategies]) => {
    const sum = (m: "india" | "us") => strategies.reduce((a, s) => {
      const r = g.nodes[s].rollups?.[m];
      return r ? {significant: a.significant + r.significant_runs, total: a.total + r.total_runs} : a;
    }, {significant: 0, total: 0});
    const ms = (m: "india" | "us") => median(strategies.map(s => g.nodes[s].rollups?.[m]?.median_sharpe).filter((v): v is number => typeof v === "number"));
    return {galaxy, strategies: strategies.sort((a, b) => a - b), india: sum("india"), us: sum("us"), medianSharpe: {india: ms("india"), us: ms("us")}};
  });
  return rows.sort((a, b) => b.strategies.length - a.strategies.length || g.nodes[a.galaxy].label.localeCompare(g.nodes[b.galaxy].label));
}

// ---------------------------------------------------------------- links to the existing pages

/** Existing page for a node, or null. Book pages are the author page filtered to the book (no separate route). */
export function pageLink(ix: Indexed, x: UiNode): string | null {
  if (x.kind === "guru" || x.kind === "collection") return `#/guru/${encodeURIComponent(x.id.split(":")[1])}`;
  if (x.kind === "book") {
    const card = x.galaxy ? ix.g.nodes[ix.byId.get(x.galaxy) ?? -1] : undefined;
    const book = decodeURIComponent(x.id.split(":")[1]);
    return card ? `#/guru/${card.id.split(":")[1]}?view=grid&book=${encodeURIComponent(book)}` : null;
  }
  if (x.kind === "strategy") return `#/s/${x.id.split(":")[1]}`;
  return null;
}

/** A run id (run:<variant>@<capture>) → the strategy page on that run's instrument and region. */
export function runLink(runId: string | null, instrument?: string, market?: "india" | "us"): string | null {
  if (!runId) return null;
  const m = /^run:([^@]+)@(.+)$/.exec(runId);
  if (!m) return null;
  const q = new URLSearchParams();
  const region = market ?? (/(^|-)us-/.test(decodeURIComponent(m[2])) ? "us" : "in");
  q.set("region", region === "us" ? "us" : "in");
  if (instrument && instrument !== "NIFTY 50") q.set("tk", instrument);
  return `#/s/${m[1]}?${q}`;
}

// ---------------------------------------------------------------- formatting (numbers first)

export const pct = (v: number | null | undefined, d = 1) => (typeof v === "number" ? `${(v * 100).toFixed(d)}%` : "–");
export const num = (v: number | null | undefined, d = 2) => (typeof v === "number" ? v.toFixed(d) : "–");

/** FNV-1a 32-bit over UTF-8, low byte as two hex digits: the ui/detail shard of a strategy id (KG_SCHEMA.md). */
export function shardOf(id: string): string {
  let h = 0x811c9dc5;
  for (const b of new TextEncoder().encode(id)) { h ^= b; h = Math.imul(h, 0x01000193) >>> 0; }
  return (h & 0xff).toString(16).padStart(2, "0");
}
