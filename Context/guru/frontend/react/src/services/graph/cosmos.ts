/** The cosmos (#/graph): the vault as constellations floating over a floor, around a bright core of strategies.
 *  - The core is the strategies (method nodes; the site headline's "strategies"), each sized by its variants. A strategy
 *    sits in the core on the side facing the cluster its book belongs to, so its arc to the book fans straight out.
 *  - Around the core, clusters of books: one per guru or collection (the book's author), or one per style (the style most
 *    of the book's variants carry).
 *  - Lines inside a cluster join each book to its closest relative: the book in the same cluster whose variants use the
 *    most of the same indicators and concepts (Jaccard over USES_PRIMITIVE / HAS_CONCEPT).
 *  - Indicators are a separate layer, off by default: indicator and concept clusters, with arcs to the strategies whose
 *    variants use them.
 *  Pure functions only (tests/graph-cosmos.test.ts). Every position and link is derived from the pack; nothing is invented. */
import type { Indexed, Kind } from "./model";
import { GOLDEN, hash01, importances, spiralPack } from "./universe";

export type Grouping = "guru" | "style";
export const GROUPINGS: {id: Grouping; label: string}[] = [{id: "guru", label: "By guru"}, {id: "style", label: "By style"}];
export const INDICATOR_KINDS: readonly Kind[] = ["primitive", "concept"];
/** Visibility: hidden, a book (star), a strategy in the core, an indicator (layer). */
export const VIS_HIDDEN = 0, VIS_STAR = 1, VIS_CORE = 2, VIS_IND = 3;
/** The core floats at this height; the floor grid lies at FLOOR_Y. */
export const HUB_Y = 30, FLOOR_Y = -70;

export interface CosmosCluster { key: string; label: string; node: number; stars: number[]; c: [number, number, number]; r: number; layer: boolean }
export interface Cosmos {
  grouping: Grouping; indicators: boolean;
  /** Positions for every node: books, strategies and (with the layer) indicators where they are drawn; any other node at
   *  what it belongs to, so a path or a search hit can still be shown. */
  pos: Float32Array; vis: Uint8Array; clusterOf: Int32Array;
  stars: number[]; core: number[]; clusters: CosmosCluster[];
  /** strategy → its book; indicator → strategies built on it (heaviest first); book → its strategies. */
  fan: Map<number, number[]>;
  /** The arcs drawn at rest, core → book: a share of every cluster's strategies, heaviest first. */
  rest: [number, number][];
  relatives: [number, number][];
  hubR: number; radius: number;
}

/** ?g= and ?ind=1, with the older ?u= universe links mapped onto them. */
export function parseCosmos(q: URLSearchParams): {grouping: Grouping; indicators: boolean} {
  const u = q.get("u"), g = q.get("g");
  const grouping: Grouping = g === "guru" || g === "style" ? g : u === "strategies" || u === "categories" ? "style" : "guru";
  return {grouping, indicators: q.get("ind") === "1" || u === "categories"};
}

/** The variants a node stands for (a book's, a strategy's own). */
export function variantsOf(ix: Indexed, i: number): number[] {
  const x = ix.g.nodes[i];
  if (x.kind === "book") return ix.strategiesOf.get(i) || [];
  if (x.kind === "method") return ix.adj[i].filter(j => ix.g.nodes[j].kind === "strategy");
  return x.kind === "strategy" ? [i] : [];
}
/** Indicators and concepts a node's variants use (pack edges), sorted. */
export function blocksOf(ix: Indexed, i: number): number[] {
  const s = new Set<number>();
  for (const v of variantsOf(ix, i)) for (const h of ix.adj[v]) if (INDICATOR_KINDS.includes(ix.g.nodes[h].kind)) s.add(h);
  return [...s].sort((a, b) => a - b);
}
/** The style most of a node's variants carry first ("unclassified" when none). */
export function styleOf(ix: Indexed, i: number): string {
  const c = new Map<string, number>();
  for (const v of variantsOf(ix, i)) { const k = ix.g.nodes[v].styles?.[0] || "unclassified"; c.set(k, (c.get(k) || 0) + 1); }
  return [...c].sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))[0]?.[0] ?? "unclassified";
}
/** The guru or collection of a book (or of a strategy, via its book), or -1. */
export function guruOf(ix: Indexed, i: number): number {
  const x = ix.g.nodes[i], b = x.kind === "book" ? i : x.book ? ix.byId.get(x.book) : undefined;
  const g = b !== undefined ? ix.g.nodes[b].galaxy : undefined;
  return g ? ix.byId.get(g) ?? -1 : -1;
}
/** A strategy's book, or -1. */
export const bookOf = (ix: Indexed, m: number) => { const b = ix.g.nodes[m].book; return b ? ix.byId.get(b) ?? -1 : -1; };
export const jaccard = (a: number[], b: number[]) => {
  if (!a.length || !b.length) return 0;
  let i = 0, j = 0, both = 0;
  while (i < a.length && j < b.length) { if (a[i] === b[j]) { both++; i++; j++; } else if (a[i] < b[j]) i++; else j++; }
  return both / (a.length + b.length - both);
};

/** Close relatives inside one cluster: stars are ordered by their indicators, so similar stars sit together; each star is
 *  joined to the most similar of the next `window` stars (sharing at least one). */
export function closeRelatives(order: number[], blocks: Map<number, number[]>, window = 6): [number, number][] {
  const out: [number, number][] = [];
  for (let k = 0; k < order.length; k++) {
    let best = -1, bs = 0;
    for (let j = k + 1; j <= Math.min(order.length - 1, k + window); j++) {
      const s = jaccard(blocks.get(order[k]) || [], blocks.get(order[j]) || []);
      if (s > bs) { bs = s; best = order[j]; }
    }
    if (best >= 0) out.push([order[k], best]);
  }
  return out;
}

/** Points filling a small ball along a spiral, so consecutive points (similar stars) are neighbours. */
export function ballPoint(k: number, n: number, r: number, salt: number): [number, number, number] {
  if (n <= 1) return [0, 0, 0];
  const y = 1 - (2 * (k + 0.5)) / n, s = Math.sqrt(Math.max(0, 1 - y * y));
  const th = Math.sqrt(n * Math.PI) * Math.asin(y) * 2 + salt * GOLDEN;
  const rho = r * (0.42 + 0.58 * hash01(k, salt));
  return [s * Math.cos(th) * rho, y * rho * 0.62, s * Math.sin(th) * rho];
}

/** Build the cosmos for a grouping, with or without the indicator layer. Weights are all-market (no reshuffle on market). */
export function buildCosmos(ix: Indexed, grouping: Grouping, indicators = false, restPerCluster = 0.25, restMax = 900): Cosmos {
  const nodes = ix.g.nodes, n = nodes.length, imp = importances(ix, "all");
  const pos = new Float32Array(n * 3), vis = new Uint8Array(n), clusterOf = new Int32Array(n).fill(-1);
  const put = (i: number, p: ArrayLike<number>) => { pos[i * 3] = p[0]; pos[i * 3 + 1] = p[1]; pos[i * 3 + 2] = p[2]; };
  const get = (i: number): [number, number, number] => [pos[i * 3], pos[i * 3 + 1], pos[i * 3 + 2]];
  const all = (k: Kind) => nodes.map((_, i) => i).filter(i => nodes[i].kind === k);
  const stars = all("book"), core = all("method").sort((a, b) => imp[b] - imp[a] || a - b);
  const blocks = new Map<number, number[]>(stars.map(b => [b, blocksOf(ix, b)]));
  const fan = new Map<number, number[]>();
  const methodsOf = new Map<number, number[]>();
  for (const m of core) { const b = bookOf(ix, m); if (b >= 0) { fan.set(m, [b]); const l = methodsOf.get(b); if (l) l.push(m); else methodsOf.set(b, [m]); } }
  for (const [b, ms] of methodsOf) fan.set(b, ms);

  // book clusters
  const groups = new Map<string, number[]>();
  for (const s of stars) {
    const key = grouping === "guru" ? (guruOf(ix, s) >= 0 ? nodes[guruOf(ix, s)].id : "unattributed") : "style:" + styleOf(ix, s);
    const l = groups.get(key); if (l) l.push(s); else groups.set(key, [s]);
  }
  const sig = (s: number) => (blocks.get(s) || []).join(",");
  const clusters: CosmosCluster[] = [...groups].map(([key, ss]) => {
    const node = ix.byId.get(key) ?? -1;
    const label = node >= 0 ? nodes[node].label : key === "unattributed" ? "Unattributed" : key.replace(/^style:/, "").replace(/_/g, " ");
    ss.sort((a, b) => sig(a).localeCompare(sig(b)) || imp[b] - imp[a] || a - b);
    return {key, label, node, stars: ss, c: [0, 0, 0] as [number, number, number], r: 10 + 6 * Math.sqrt(ss.length), layer: false};
  }).sort((a, b) => b.stars.length - a.stars.length || a.label.localeCompare(b.label));
  // the indicator layer: one cluster per kind, after the book clusters
  if (indicators) for (const [k, label] of [["primitive", "Indicators"], ["concept", "Concepts"]] as const) {
    const hs = all(k).sort((a, b) => imp[b] - imp[a] || a - b);
    if (hs.length) clusters.push({key: k, label, node: -1, stars: hs, c: [0, 0, 0], r: 16 + 7 * Math.sqrt(hs.length), layer: true});
  }

  // the core: a bright ball of strategies
  const hubR = 14 + 1.15 * Math.sqrt(core.length) * 1.6;
  // clusters around the core, biggest nearest, each floating at its own height
  const sp = spiralPack(clusters.map(c => c.r), clusters.length > 40 ? 46 : 32, hubR * 2, 1.22);
  let radius = hubR;
  clusters.forEach((c, k) => {
    c.c = [sp.xz[k * 2], 14 + 64 * hash01(k, 11) - 18 * (k / Math.max(1, clusters.length)), sp.xz[k * 2 + 1]];
    radius = Math.max(radius, Math.hypot(c.c[0], c.c[2]) + c.r);
    c.stars.forEach((s, j) => { const o = ballPoint(j, c.stars.length, c.r, k + 1); put(s, [c.c[0] + o[0], c.c[1] + o[1], c.c[2] + o[2]]); vis[s] = c.layer ? VIS_IND : VIS_STAR; clusterOf[s] = k; });
  });
  // each strategy sits on the side of the core that faces its book's cluster (arcs fan straight out)
  core.forEach((m, k) => {
    const b = bookOf(ix, m), c = b >= 0 && clusterOf[b] >= 0 ? clusters[clusterOf[b]].c : null;
    const a = (c ? Math.atan2(c[2], c[0]) : k * GOLDEN) + (hash01(m, 3) - 0.5) * 1.1;
    const rho = hubR * Math.sqrt(hash01(m, 4)), y = (hash01(m, 5) - 0.5) * hubR * 0.9 * Math.sqrt(1 - (rho / hubR) ** 2);
    put(m, [Math.cos(a) * rho, HUB_Y + y, Math.sin(a) * rho]); vis[m] = VIS_CORE;
  });
  // the indicator layer: indicator → strategies whose variants use it
  if (indicators) for (const c of clusters) if (c.layer) for (const h of c.stars) {
    const ms = new Set<number>();
    for (const v of ix.adj[h]) if (nodes[v].kind === "strategy") for (const m of ix.adj[v]) if (nodes[m].kind === "method") ms.add(m);
    fan.set(h, [...ms].sort((a, b) => imp[b] - imp[a] || a - b));
  }

  // every other node sits at what it belongs to (hidden until a path or a search shows it)
  const centroid = (l: number[]) => { const c = [0, 0, 0]; for (const i of l) for (let d = 0; d < 3; d++) c[d] += pos[i * 3 + d] / l.length; return c; };
  const clusterIndex = new Map(clusters.map((c, k) => [c.key, k]));
  const byGuru = new Map<number, number[]>();
  for (const s of stars) { const g = guruOf(ix, s); if (g >= 0) { const l = byGuru.get(g); if (l) l.push(s); else byGuru.set(g, [s]); } }
  let ring = 0;
  for (let i = 0; i < n; i++) {
    const k = nodes[i].kind;
    if (k === "strategy") { const m = ix.adj[i].find(j => nodes[j].kind === "method"); if (m !== undefined) put(i, get(m)); }
    else if (k === "guru" || k === "collection" || k === "style") {
      const ci = clusterIndex.get(nodes[i].id);
      if (ci !== undefined) { const c = clusters[ci]; put(i, [c.c[0], c.c[1] + c.r * 0.7, c.c[2]]); clusterOf[i] = ci; }
      else if (byGuru.get(i)) put(i, centroid(byGuru.get(i)!));
      else { const a = ring++ * GOLDEN; put(i, [Math.cos(a) * hubR * 1.4, HUB_Y + hubR, Math.sin(a) * hubR * 1.4]); }
    } else if (!vis[i] && (INDICATOR_KINDS.includes(k) || k === "direction" || k === "holding_bucket" || k === "market" || k === "verdict")) {
      const a = ring++ * GOLDEN; put(i, [Math.cos(a) * hubR * 1.4, HUB_Y + hubR, Math.sin(a) * hubR * 1.4]);
    }
  }

  // arcs at rest: from every cluster, a share of its strategies (heaviest first), within an overall budget
  const total = core.length, rest: [number, number][] = [];
  for (const c of clusters) {
    if (c.layer) continue;
    const ms = c.stars.flatMap(b => methodsOf.get(b) || []).sort((a, b) => imp[b] - imp[a] || a - b);
    const take = Math.max(1, Math.round(Math.min(ms.length * restPerCluster, (restMax * ms.length) / Math.max(1, total))));
    for (const m of ms.slice(0, take)) rest.push([m, bookOf(ix, m)]);
  }
  const relatives = clusters.filter(c => !c.layer).flatMap(c => closeRelatives(c.stars, blocks));
  return {grouping, indicators, pos, vis, clusterOf, stars, core, clusters, fan, rest: rest.slice(0, restMax), relatives, hubR, radius};
}

/** Display positions: an unfolded cluster spreads about its centre, then the whole cosmos turns about the hub. */
export function cosmosDisplay(src: Float32Array, cm: Cosmos, unfold: Float32Array, angle: number, out: Float32Array): void {
  const co = Math.cos(angle), si = Math.sin(angle), n = cm.vis.length;
  for (let i = 0; i < n; i++) {
    const j = i * 3, c = cm.clusterOf[i];
    let x = src[j], y = src[j + 1], z = src[j + 2];
    if (c >= 0 && unfold[c] !== 1) { const C = cm.clusters[c].c, s = unfold[c]; x = C[0] + (x - C[0]) * s; y = C[1] + (y - C[1]) * s; z = C[2] + (z - C[2]) * s; }
    out[j] = x * co - z * si; out[j + 1] = y; out[j + 2] = x * si + z * co;
  }
}
/** The same turn for one point (a cluster centre for its title). */
export const turnPoint = (p: ArrayLike<number>, angle: number): [number, number, number] =>
  [p[0] * Math.cos(angle) - p[2] * Math.sin(angle), p[1], p[0] * Math.sin(angle) + p[2] * Math.cos(angle)];
/** How far a focused cluster unfolds. */
export const UNFOLD = 1.9;

/** The first frame: everything leaves the core and flies out to its place, biggest clusters first. */
export function entranceFrom(cm: Cosmos): {from: Float32Array; delay: Float32Array; enter: Uint8Array} {
  const n = cm.vis.length, from = new Float32Array(n * 3), delay = new Float32Array(n), enter = new Uint8Array(n).fill(1), m = Math.max(1, cm.clusters.length);
  for (let i = 0; i < n; i++) {
    from[i * 3 + 1] = HUB_Y;
    const c = cm.clusterOf[i];
    delay[i] = c < 0 ? 0 : 0.3 * Math.min(1, Math.sqrt(c / m));
  }
  return {from, delay, enter};
}

/** Counts for the strip under the page title, straight from the pack. */
export function cosmosStats(ix: Indexed) {
  const c: Record<string, number> = {}, e: Record<string, number> = {};
  for (const x of ix.g.nodes) c[x.kind] = (c[x.kind] || 0) + 1;
  for (const [t] of ix.g.edges) { const k = ix.g.edge_types[t]; e[k] = (e[k] || 0) + 1; }
  return [
    {label: "Gurus", value: c.guru || 0}, {label: "Collections", value: c.collection || 0}, {label: "Books", value: c.book || 0},
    {label: "Strategies (methods)", value: c.method || 0}, {label: "Variants", value: c.strategy || 0}, {label: "Indicators", value: c.primitive || 0},
    {label: "Indicator links", value: e.USES_PRIMITIVE || 0}, {label: "Concept links", value: e.HAS_CONCEPT || 0},
  ];
}

/** What Escape closes on the cosmos page, one layer per press: the filter box, the path panel (with any focus), the
 *  node card, the Groups drawer, then the unfolded cluster (back to the whole map). */
export type EscapeStep = "full" | "filters" | "path" | "focus" | "drawer" | "cluster" | null;
export function escapeTarget(s: {full?: boolean; filters: boolean; path: boolean; focus: boolean; drawer: boolean; cluster: boolean}): EscapeStep {
  return s.full ? "full" : s.filters ? "filters" : s.path ? "path" : s.focus ? "focus" : s.drawer ? "drawer" : s.cluster ? "cluster" : null;
}

/** Per cluster: its books and the strategies (methods) published in them, straight from the pack's method → book links.
 *  Indicator-layer clusters count their items as `books` and have no strategies of their own (0). */
export interface ClusterCount { books: number; strategies: number }
export function clusterCounts(cm: Cosmos): ClusterCount[] {
  return cm.clusters.map(c => ({books: c.stars.length, strategies: c.layer ? 0 : c.stars.reduce((a, b) => a + (cm.fan.get(b)?.length ?? 0), 0)}));
}
/** The drawer header: groups, books and strategies over the book clusters. */
export function clusterTotals(cm: Cosmos): {groups: number; books: number; strategies: number} {
  const n = clusterCounts(cm);
  return cm.clusters.reduce((a, c, k) => (c.layer ? a : {groups: a.groups + 1, books: a.books + n[k].books, strategies: a.strategies + n[k].strategies}), {groups: 0, books: 0, strategies: 0});
}
