/** The map (#/graph): the vault as one picture, guru → book → strategy.
 *  - The centre ring is the strategies (method nodes; the site headline's "strategies"), laid on a tilted ring and ordered by
 *    the cluster their book sits in, so each one's link to its book runs outward. Inside the ring, a few labelled nodes: the
 *    top styles (by guru) or the top gurus and collections (by style), by number of variants.
 *  - Around the ring, one radial cluster ("dandelion") per group: a guru or collection (by guru) or a style (by style). Its hub
 *    is the group's own node; its books sit near the hub and each book's variants burst outward around it.
 *  - The biggest groups are the coloured clusters; small ones are pale bursts scattered further out.
 *  - Links are pack edges only: guru → book (AUTHORED), variant → book (PUBLISHED_IN), style → variant (HAS_STYLE, inside its
 *    own style cluster) and strategy → book (a method's book, i.e. PUBLISHED_IN via its variants).
 *  - Indicators are a separate layer, off by default: indicator and concept clusters, with arcs to the strategies whose
 *    variants use them.
 *  Pure functions only (tests/graph-cosmos.test.ts). Every position and link is derived from the pack; nothing is invented. */
import type { Indexed, Kind } from "./model";
import { GOLDEN, hash01, importances } from "./universe";

export type Grouping = "guru" | "style";
export const GROUPINGS: {id: Grouping; label: string}[] = [{id: "guru", label: "By guru"}, {id: "style", label: "By style"}];
export const INDICATOR_KINDS: readonly Kind[] = ["primitive", "concept"];
/** Visibility: hidden, a book, a strategy on the ring, an indicator (layer), a cluster hub, a variant, a labelled node inside the ring. */
export const VIS_HIDDEN = 0, VIS_STAR = 1, VIS_CORE = 2, VIS_IND = 3, VIS_HUB = 4, VIS_LEAF = 5, VIS_INNER = 6;
/** The ring floats at this height; the (paper-stage) floor grid lies at FLOOR_Y. */
export const HUB_Y = 30, FLOOR_Y = -90;
/** How many of the biggest groups get their own colour; the rest are pale. */
export const MAJOR = 10;
/** Labelled nodes inside the ring. */
export const INNER_MAX = 5;
/** Link kinds, for colour and weight. */
export const LINK_AUTHORED = 0, LINK_PUBLISHED = 1, LINK_STRATEGY = 2, LINK_STYLE = 3;

export interface CosmosCluster {
  key: string; label: string; node: number;
  /** books (or, in the indicator layer, its items) */
  stars: number[];
  /** the variants published in those books */
  leaves: number[];
  c: [number, number, number]; r: number; layer: boolean; major: boolean;
}
export interface Cosmos {
  grouping: Grouping; indicators: boolean;
  /** Positions for every node: drawn nodes where they are drawn; any other node at what it belongs to, so a path or a search
   *  hit can still be shown. */
  pos: Float32Array; vis: Uint8Array; clusterOf: Int32Array;
  stars: number[]; core: number[]; leaves: number[]; inner: number[]; clusters: CosmosCluster[];
  /** strategy → its book; indicator → strategies built on it (heaviest first); book → its strategies. */
  fan: Map<number, number[]>;
  /** Links as node pairs (a0, b0, a1, b1, …), their kinds, and per node the links that touch it (CSR: linkAt[i]..linkAt[i+1]). */
  links: Int32Array; linkKind: Uint8Array; linkAt: Int32Array; linkIds: Int32Array;
  /** ring radius, the orbit of the big clusters, and the whole map's radius */
  hubR: number; orbit: number; radius: number;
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

/** Unit direction k of n spread evenly over a sphere (Fibonacci), turned by `salt`. */
export function sphereDir(k: number, n: number, salt = 0): [number, number, number] {
  const y = n <= 1 ? 0 : 1 - (2 * (k + 0.5)) / n, s = Math.sqrt(Math.max(0, 1 - y * y)), th = k * GOLDEN + salt * 2.17;
  return [s * Math.cos(th), y, s * Math.sin(th)];
}
/** Height squash of a cluster burst: a little flatter than a ball, as it lies in the map's plane. */
export const BURST_FLAT = 0.74;
/** A radial burst of radius r: books near the hub, each book's variants spread outward around the book's own direction, so
 *  every book → variant link is a spoke. `perBook[j]` is book j's number of variants. Offsets from the hub. */
export function dandelion(perBook: number[], r: number, salt: number, heightScale = BURST_FLAT): {book: [number, number, number][]; leaf: [number, number, number][][]} {
  const B = perBook.length, book: [number, number, number][] = [], leaf: [number, number, number][][] = [];
  // a lone book takes the whole sphere; with more books each covers its own cone
  const spread = B <= 1 ? 8 : 0.3 + 1.5 / Math.sqrt(B);
  perBook.forEach((V, j) => {
    const d = sphereDir(j, B, salt), rb = B <= 1 ? 0 : r * (0.16 + 0.2 * hash01(j, salt + 1));
    book.push([d[0] * rb, d[1] * rb * heightScale, d[2] * rb]);
    const out: [number, number, number][] = [];
    for (let k = 0; k < V; k++) {
      const u = sphereDir(k, V, salt + j + 3), q = [d[0] + u[0] * spread, d[1] + u[1] * spread, d[2] + u[2] * spread];
      const l = Math.hypot(q[0], q[1], q[2]) || 1, rr = r * (0.5 + 0.5 * Math.sqrt(hash01(k * 31 + j, salt + 7)));
      out.push([(q[0] / l) * rr, (q[1] / l) * rr * heightScale, (q[2] / l) * rr]);
    }
    leaf.push(out);
  });
  return {book, leaf};
}

/** Push circles (x, z centres, radii) apart until none overlap each other (with `gap`) or the inner disc of radius `keep`.
 *  Heavier (bigger) circles move less. Deterministic; changes `xz` in place. */
export function relax(xz: number[][], r: number[], keep: number, gap = 6, iters = 120): void {
  const n = r.length;
  for (let it = 0; it < iters; it++) {
    let moved = false;
    for (let a = 0; a < n; a++) {
      const d0 = Math.hypot(xz[a][0], xz[a][1]), min0 = keep + r[a];
      if (d0 < min0) { const k = d0 > 1e-6 ? min0 / d0 : 1; if (d0 <= 1e-6) xz[a] = [min0, 0]; else { xz[a][0] *= k; xz[a][1] *= k; } moved = true; }
      for (let b = a + 1; b < n; b++) {
        const dx = xz[b][0] - xz[a][0], dz = xz[b][1] - xz[a][1], d = Math.hypot(dx, dz), min = r[a] + r[b] + gap;
        if (d >= min) continue;
        const ux = d > 1e-6 ? dx / d : Math.cos(a + b), uz = d > 1e-6 ? dz / d : Math.sin(a + b), push = min - d + 0.01;
        const wa = r[b] * r[b] / (r[a] * r[a] + r[b] * r[b]), wb = 1 - wa;
        xz[a][0] -= ux * push * wa; xz[a][1] -= uz * push * wa; xz[b][0] += ux * push * wb; xz[b][1] += uz * push * wb;
        moved = true;
      }
    }
    if (!moved) break;
  }
}

/** A point on the centre ring: strategy k of n, at radius R (a thin band, a touch of height). */
export function ringPoint(k: number, n: number, R: number, salt: number): [number, number, number] {
  const a = (2 * Math.PI * (k + 0.5)) / Math.max(1, n), rr = R * (1 + (hash01(salt, 41) - 0.5) * 0.07);
  return [Math.cos(a) * rr, HUB_Y + (hash01(salt, 43) - 0.5) * R * 0.035, Math.sin(a) * rr];
}

/** Build the map for a grouping, with or without the indicator layer. Weights are all-market (no reshuffle on market). */
export function buildCosmos(ix: Indexed, grouping: Grouping, indicators = false): Cosmos {
  const nodes = ix.g.nodes, n = nodes.length, imp = importances(ix, "all");
  const pos = new Float32Array(n * 3), vis = new Uint8Array(n), clusterOf = new Int32Array(n).fill(-1);
  const put = (i: number, p: ArrayLike<number>) => { pos[i * 3] = p[0]; pos[i * 3 + 1] = p[1]; pos[i * 3 + 2] = p[2]; };
  const get = (i: number): [number, number, number] => [pos[i * 3], pos[i * 3 + 1], pos[i * 3 + 2]];
  const all = (k: Kind) => nodes.map((_, i) => i).filter(i => nodes[i].kind === k);
  const stars = all("book"), core = all("method").sort((a, b) => imp[b] - imp[a] || a - b);
  const fan = new Map<number, number[]>();
  const methodsOf = new Map<number, number[]>(), variantsOfBook = new Map<number, number[]>();
  for (const m of core) { const b = bookOf(ix, m); if (b >= 0) { fan.set(m, [b]); const l = methodsOf.get(b); if (l) l.push(m); else methodsOf.set(b, [m]); } }
  for (const [b, ms] of methodsOf) fan.set(b, ms);
  for (const b of stars) variantsOfBook.set(b, (ix.strategiesOf.get(b) || []).slice().sort((x, y) => x - y));

  // groups of books
  const groups = new Map<string, number[]>();
  for (const s of stars) {
    const key = grouping === "guru" ? (guruOf(ix, s) >= 0 ? nodes[guruOf(ix, s)].id : "unattributed") : "style:" + styleOf(ix, s);
    const l = groups.get(key); if (l) l.push(s); else groups.set(key, [s]);
  }
  const dots = (ss: number[]) => ss.reduce((a, b) => a + 1 + (variantsOfBook.get(b)?.length ?? 0), 0);
  const clusters: CosmosCluster[] = [...groups].map(([key, ss]) => {
    const node = ix.byId.get(key) ?? -1;
    const label = node >= 0 ? nodes[node].label : key === "unattributed" ? "Unattributed" : key.replace(/^style:/, "").replace(/_/g, " ");
    ss.sort((a, b) => imp[b] - imp[a] || a - b);
    const leaves = ss.flatMap(b => variantsOfBook.get(b) || []);
    return {key, label, node, stars: ss, leaves, c: [0, 0, 0] as [number, number, number], r: 6 + 4.2 * Math.sqrt(ss.length + leaves.length), layer: false, major: false};
  }).sort((a, b) => dots(b.stars) - dots(a.stars) || a.label.localeCompare(b.label));
  clusters.forEach((c, k) => { c.major = k < MAJOR; });
  // the indicator layer: one cluster per kind, after the book clusters
  if (indicators) for (const [k, label] of [["primitive", "Indicators"], ["concept", "Concepts"]] as const) {
    const hs = all(k).sort((a, b) => imp[b] - imp[a] || a - b);
    if (hs.length) clusters.push({key: k, label, node: -1, stars: hs, leaves: [], c: [0, 0, 0], r: 16 + 7 * Math.sqrt(hs.length), layer: true, major: true});
  }

  // the ring of strategies
  const hubR = 30 + 1.6 * Math.sqrt(core.length);
  // big clusters evenly round an orbit, the small ones scattered further out; then pushed apart so none overlap
  const majors = clusters.filter(c => c.major), minors = clusters.filter(c => !c.major);
  const sumD = majors.reduce((a, c) => a + 2 * c.r + 24, 0);
  const orbit = Math.max(hubR * 2.8, sumD / (2 * Math.PI) * 1.15);
  const xz: number[][] = [], rs: number[] = [];
  majors.forEach((c, k) => {
    const a = (2 * Math.PI * k) / Math.max(1, majors.length) + (hash01(k, 21) - 0.5) * 0.35, rr = orbit * (0.92 + 0.22 * hash01(k, 22));
    xz.push([Math.cos(a) * rr, Math.sin(a) * rr]); rs.push(c.r);
  });
  minors.forEach((c, j) => {
    const a = j * GOLDEN + 0.7, rr = hubR * 1.6 + (orbit * 1.75 - hubR * 1.6) * Math.sqrt((j + 0.5) / Math.max(1, minors.length));
    xz.push([Math.cos(a) * rr, Math.sin(a) * rr]); rs.push(c.r);
  });
  relax(xz, rs, hubR * 1.9, 10);
  let radius = hubR;
  [...majors, ...minors].forEach((c, k) => {
    const lift = c.major ? (hash01(k, 11) - 0.5) * hubR * 0.9 : (hash01(k, 12) - 0.5) * hubR * 1.4;
    c.c = [xz[k][0], HUB_Y + lift, xz[k][1]];
    radius = Math.max(radius, Math.hypot(c.c[0], c.c[2]) + c.r);
  });

  // bursts: the hub at the centre, books near it, variants outward
  const leaves: number[] = [];
  clusters.forEach((c, k) => {
    if (c.layer) {
      c.stars.forEach((s, j) => { const o = ballPoint(j, c.stars.length, c.r, k + 1); put(s, [c.c[0] + o[0], c.c[1] + o[1], c.c[2] + o[2]]); vis[s] = VIS_IND; clusterOf[s] = k; });
      return;
    }
    const per = c.stars.map(b => variantsOfBook.get(b)?.length ?? 0), d = dandelion(per, c.r, k + 1);
    c.stars.forEach((b, j) => {
      const o = d.book[j];
      put(b, [c.c[0] + o[0], c.c[1] + o[1], c.c[2] + o[2]]); vis[b] = VIS_STAR; clusterOf[b] = k;
      (variantsOfBook.get(b) || []).forEach((v, q) => { const u = d.leaf[j][q]; put(v, [c.c[0] + u[0], c.c[1] + u[1], c.c[2] + u[2]]); vis[v] = VIS_LEAF; clusterOf[v] = k; leaves.push(v); });
    });
    if (c.node >= 0) { put(c.node, c.c); vis[c.node] = VIS_HUB; clusterOf[c.node] = k; }
  });

  // the ring: strategies ordered by the angle of their book's cluster, so each link to its book runs outward
  const angleOf = (m: number) => { const b = bookOf(ix, m), k = b >= 0 ? clusterOf[b] : -1; return k >= 0 ? Math.atan2(clusters[k].c[2], clusters[k].c[0]) : 9; };
  const ring = core.map(m => ({m, a: angleOf(m), b: bookOf(ix, m)})).sort((x, y) => x.a - y.a || x.b - y.b || x.m - y.m);
  const a0 = ring.length ? ring[0].a : 0;
  ring.forEach(({m}, k) => {
    const p = ringPoint(k, ring.length, hubR, m), co = Math.cos(a0), si = Math.sin(a0);
    put(m, [p[0] * co - p[2] * si, p[1], p[0] * si + p[2] * co]); vis[m] = VIS_CORE;
  });

  // labelled nodes inside the ring: the other grouping's top groups (styles by guru, gurus & collections by style)
  const innerPool = grouping === "guru" ? all("style") : [...all("guru"), ...all("collection")];
  const variantsOfNode = (i: number) => (nodes[i].kind === "style" ? ix.adj[i].filter(j => nodes[j].kind === "strategy").length : ix.strategiesOf.get(i)?.length ?? 0);
  // "unclassified" is the catch-all for variants without a matched style, not a style of its own
  const inner = innerPool.filter(i => vis[i] === VIS_HIDDEN && variantsOfNode(i) > 0 && !/:unclassified$/.test(nodes[i].id))
    .sort((a, b) => variantsOfNode(b) - variantsOfNode(a) || a - b).slice(0, INNER_MAX);
  // spread across the ring's floor (left-right and front-back), each at its own small height, so their names stay apart at a tilt
  const SPOTS = [[0, 0], [-0.52, -0.3], [0.5, 0.28], [-0.36, 0.42], [0.4, -0.44]];
  inner.forEach((i, k) => {
    const [x, z] = SPOTS[k % SPOTS.length];
    put(i, [x * hubR, HUB_Y + hubR * (0.04 + 0.1 * hash01(k, 52)), z * hubR]); vis[i] = VIS_INNER;
  });

  // the indicator layer: indicator → strategies whose variants use it
  if (indicators) for (const c of clusters) if (c.layer) for (const h of c.stars) {
    const ms = new Set<number>();
    for (const v of ix.adj[h]) if (nodes[v].kind === "strategy") for (const m of ix.adj[v]) if (nodes[m].kind === "method") ms.add(m);
    fan.set(h, [...ms].sort((a, b) => imp[b] - imp[a] || a - b));
  }

  // every other node sits at what it belongs to (hidden until a path or a search shows it)
  let spot = 0;
  for (let i = 0; i < n; i++) {
    if (vis[i]) continue;
    const k = nodes[i].kind;
    if (k === "strategy") { const m = ix.adj[i].find(j => nodes[j].kind === "method"); if (m !== undefined) put(i, get(m)); }
    else if (k === "guru" || k === "collection") {
      const bs = stars.filter(b => guruOf(ix, b) === i);
      if (bs.length) { const c = [0, 0, 0]; for (const b of bs) for (let d = 0; d < 3; d++) c[d] += pos[b * 3 + d] / bs.length; put(i, c); }
      else { const a = spot++ * GOLDEN; put(i, [Math.cos(a) * hubR * 0.5, HUB_Y + hubR * 0.3, Math.sin(a) * hubR * 0.5]); }
    } else { const a = spot++ * GOLDEN; put(i, [Math.cos(a) * hubR * 0.5, HUB_Y + hubR * 0.3, Math.sin(a) * hubR * 0.5]); }
  }

  const L = mapLinks(ix, vis, clusterOf, core);
  return {grouping, indicators, pos, vis, clusterOf, stars, core, leaves, inner, clusters, fan, ...L, hubR, orbit, radius};
}

/** The links drawn on the map, from the pack's edges between drawn nodes: guru → book (AUTHORED), variant → book
 *  (PUBLISHED_IN), style → variant (HAS_STYLE, only inside that style's own cluster), and each strategy → its book. */
export function mapLinks(ix: Indexed, vis: Uint8Array, clusterOf: Int32Array, core: number[]): {links: Int32Array; linkKind: Uint8Array; linkAt: Int32Array; linkIds: Int32Array} {
  const T = ix.g.edge_types, n = vis.length, a: number[] = [], kind: number[] = [];
  const KIND: Record<string, number> = {AUTHORED: LINK_AUTHORED, PUBLISHED_IN: LINK_PUBLISHED, HAS_STYLE: LINK_STYLE};
  for (const [t, x, y] of ix.g.edges) {
    const k = KIND[T[t]];
    if (k === undefined || !vis[x] || !vis[y]) continue;
    if (k === LINK_STYLE && (clusterOf[x] < 0 || clusterOf[x] !== clusterOf[y])) continue;
    // a style link starts at the style (the hub)
    if (k === LINK_STYLE && ix.g.nodes[x].kind !== "style") a.push(y, x); else a.push(x, y);
    kind.push(k);
  }
  for (const m of core) { const b = bookOf(ix, m); if (b >= 0 && vis[m] && vis[b]) { a.push(m, b); kind.push(LINK_STRATEGY); } }
  const links = Int32Array.from(a), L = kind.length, linkAt = new Int32Array(n + 1), linkIds = new Int32Array(L * 2);
  for (let l = 0; l < L; l++) { linkAt[links[l * 2] + 1]++; linkAt[links[l * 2 + 1] + 1]++; }
  for (let i = 0; i < n; i++) linkAt[i + 1] += linkAt[i];
  const fill = linkAt.slice(0, n);
  for (let l = 0; l < L; l++) { linkIds[fill[links[l * 2]]++] = l; linkIds[fill[links[l * 2 + 1]]++] = l; }
  return {links, linkKind: Uint8Array.from(kind), linkAt, linkIds};
}

/** What lights up when a node is pointed at or chosen: its own links (for a cluster hub, every link of its cluster) and the
 *  nodes at their ends. */
export function linkLit(cm: Cosmos, i: number): {links: number[]; nodes: Set<number>} {
  const out = new Set<number>(), lit = new Set<number>([i]);
  const add = (j: number) => { for (let q = cm.linkAt[j]; q < cm.linkAt[j + 1]; q++) out.add(cm.linkIds[q]); };
  const k = cm.clusterOf[i];
  if (cm.vis[i] === VIS_HUB && k >= 0) { const c = cm.clusters[k]; for (const j of [...c.stars, ...c.leaves]) { add(j); lit.add(j); } }
  add(i);
  for (const l of out) { lit.add(cm.links[l * 2]); lit.add(cm.links[l * 2 + 1]); }
  return {links: [...out].sort((a, b) => a - b), nodes: lit};
}

/** Gentle breathing: a cluster's scale about its hub at time t (seconds), each cluster in its own phase. */
export const breath = (k: number, t: number) => 1 + 0.03 * Math.sin(t * 0.55 + k * 2.399);

/** The headline numbers on the map card, all counted from the pack and the drawn links. */
export function mapStats(ix: Indexed, cm: Cosmos) {
  const c: Record<string, number> = {};
  for (const x of ix.g.nodes) c[x.kind] = (c[x.kind] || 0) + 1;
  return {strategies: c.method || 0, variants: c.strategy || 0, books: c.book || 0, groups: (c.guru || 0) + (c.collection || 0), links: cm.linkKind.length};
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

/** What Escape closes on the cosmos page, one layer per press: full screen, the filter box, the legend, the path panel (with any focus), the
 *  node card, the Groups drawer, then the unfolded cluster (back to the whole map). */
export type EscapeStep = "full" | "filters" | "legend" | "path" | "focus" | "drawer" | "cluster" | null;
export function escapeTarget(s: {full?: boolean; filters: boolean; legend?: boolean; path: boolean; focus: boolean; drawer: boolean; cluster: boolean}): EscapeStep {
  return s.full ? "full" : s.filters ? "filters" : s.legend ? "legend" : s.path ? "path" : s.focus ? "focus" : s.drawer ? "drawer" : s.cluster ? "cluster" : null;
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
