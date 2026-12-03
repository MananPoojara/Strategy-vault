/** Universe view (#/graph default): pure presentation logic for the 3D universe — node importance, glow styles per lens,
 *  hover/focus neighbourhoods, galaxy-level aggregate links, path trails, labels and the canvas palette.
 *  No DOM and no three.js here, so every rule is unit-tested (tests/graph-universe.test.ts). Positions come from the pack (p3);
 *  the only change is presentational: the hub core is spread out so it is legible next to the galaxy shell. */
import {conceptRows, lensScale, lensSize, lensValue, mix, num, pageLink, pct, type Indexed, type Kind, type Lens, type Market, type RGB, type UiNode} from "./model";
import type {Styles, Tokens} from "./visual";
import {galaxyIndex} from "./visual";

export const GALAXY_KINDS: readonly Kind[] = ["guru", "collection"];
export const CORE_KINDS: readonly Kind[] = ["primitive", "concept", "style"];
/** Structural hubs: drawn dim, never get aggregate links (Market/Verdict are also excluded from paths, model.PATH_EXCLUDED). */
export const QUIET_KINDS: readonly Kind[] = ["direction", "holding_bucket", "market", "verdict"];
/** The pack puts every hub within radius ~60 of the origin and galaxies on a ~600 shell; spreading the core keeps it legible. */
export const CORE_SCALE = 2.6;
const isHub = (k: Kind) => CORE_KINDS.includes(k) || QUIET_KINDS.includes(k);

/** Display positions (x, y, z per node). */
export function displayPositions(ix: Indexed): Float32Array {
  const n = ix.g.nodes.length, pos = new Float32Array(n * 3);
  ix.g.nodes.forEach((x, i) => {
    const s = isHub(x.kind) ? CORE_SCALE : 1;
    pos[i * 3] = x.p3[0] * s; pos[i * 3 + 1] = x.p3[1] * s; pos[i * 3 + 2] = x.p3[2] * s;
  });
  return pos;
}

const strategyNeighbours = (ix: Indexed, i: number) => {
  let c = 0;
  for (const j of ix.adj[i]) if (ix.g.nodes[j].kind === "strategy") c++;
  return c;
};

/** Importance = the node's weight in the vault: strategies for a guru, collection or book; strategies linked to a hub;
 *  strategies of a method; zero-cost runs for a strategy (selected market, falling back to all markets). */
export function importance(ix: Indexed, i: number, market: Market = "all"): number {
  const x = ix.g.nodes[i];
  if (x.kind === "guru" || x.kind === "collection" || x.kind === "book") return ix.strategiesOf.get(i)?.length ?? 0;
  if (x.kind === "strategy") return x.rollups?.[market]?.total_runs ?? x.rollups?.all.total_runs ?? 0;
  return strategyNeighbours(ix, i);
}
export const importances = (ix: Indexed, market: Market = "all") => ix.g.nodes.map((_, i) => importance(ix, i, market));

/** Glow sprite diameter in world units, from kind and importance (log scale so the big systems read first). */
export function glowSize(kind: Kind, imp: number): number {
  const l = Math.log10(1 + Math.max(0, imp));
  switch (kind) {
    case "guru": case "collection": return 18 + 14 * l;
    case "book": return 8 + 6 * l;
    case "strategy": return 5 + 3 * l;
    case "method": return 3.5;
    case "primitive": case "concept": case "style": return 14 + 12 * l;
    default: return 10;
  }
}

/** Base opacity by kind: methods are faint dust, structural hubs stay quiet. */
const BASE_ALPHA: Partial<Record<Kind, number>> = {method: 0.32, direction: 0.45, holding_bucket: 0.3, market: 0.45, verdict: 0.3, strategy: 0.82};

// ---------------------------------------------------------------- colours on the universe canvas

/** Lift a theme colour so it glows on the dark canvas (keeps the hue, raises the light). */
export const glowColor = (c: RGB, k = 0.38): RGB => mix(c, [255, 255, 255], k);
const lum = (c: RGB) => (c[0] * 299 + c[1] * 587 + c[2] * 114) / 1000;

export interface SpaceColors { deep: RGB; mid: RGB; text: RGB; accent: RGB; path: RGB; dim: RGB }
/** The universe has its own night in every theme: a deep canvas tinted by the theme's ink (light themes) or background
 *  (dark themes), with the theme's own accent for paths and focus. */
export function spaceColors(t: Tokens): SpaceColors {
  const base = t.dark ? t.bg : t.ink, night: RGB = [3, 5, 10];
  const deep = mix(base, night, t.dark ? 0.55 : 0.78), mid = mix(base, night, t.dark ? 0.25 : 0.55);
  const text = t.dark ? t.ink : t.bg;
  const accentBase = t.dark ? t.blue : t.chart;
  return {deep, mid, text: lum(text) < 170 ? mix(text, [255, 255, 255], 0.7) : text, accent: glowColor(accentBase, 0.3),
    path: glowColor(accentBase, 0.55), dim: mix(t.steel, night, 0.4)};
}

/** Galaxy palette from the theme tokens (no pure red, which the lenses reserve for "bad"). */
export const galaxyPalette = (t: Tokens): RGB[] => [t.blue, t.chart, t.bh, t.green, mix(t.blue, t.red, 0.5), mix(t.chart, t.green, 0.5)].map(c => glowColor(c));

/** Colour, size and opacity per node for the universe. Kind lens: galaxies in the theme palette, their books and strategies
 *  share the galaxy hue, hubs form a warm core. Metric lenses: red → steel → green on cards, books and strategies (fixed
 *  domains, model.LENS_DOMAIN); nodes with no zero-cost runs go neutral and small; hubs and methods step back.
 *  Filtered-out nodes (mask false) dim in place. */
export function universeStyles(ix: Indexed, lens: Lens, market: Market, mask: boolean[], t: Tokens, imp: number[]): Styles {
  const n = ix.g.nodes.length, color = new Float32Array(n * 3), size = new Float32Array(n), alpha = new Float32Array(n);
  const pal = galaxyPalette(t), sc = spaceColors(t);
  const hub: Partial<Record<Kind, RGB>> = {primitive: glowColor(t.chart, 0.62), concept: glowColor(t.bh, 0.5), style: glowColor(t.green, 0.45)};
  const red = glowColor(t.red, 0.12), green = glowColor(t.green, 0.18), steel = sc.dim, mid = mix(sc.dim, t.steel, 0.2);
  const lensed = lens !== "kind";
  ix.g.nodes.forEach((x, i) => {
    let rgb: RGB, s = glowSize(x.kind, imp[i]), a = BASE_ALPHA[x.kind] ?? 1;
    const k = x.kind;
    if (lensed && (k === "guru" || k === "collection" || k === "book" || k === "strategy")) {
      const v = lensScale(lensValue(x, lens, market), lens);
      rgb = v === null ? steel : v < 0.5 ? mix(red, mid, v * 2) : mix(mid, green, (v - 0.5) * 2);
      s *= lensSize(v);
      // the glow carries the value: extremes shine, the middle and "no runs" recede
      a *= v === null ? 0.5 : 0.5 + Math.abs(v - 0.5);
    } else if (lensed) {
      rgb = steel; a *= k === "method" ? 0.4 : 0.6;
    } else if (hub[k]) rgb = hub[k]!;
    else if (QUIET_KINDS.includes(k)) rgb = steel;
    else {
      const gi = galaxyIndex(ix, i);
      rgb = gi < 0 ? steel : pal[gi % pal.length];
      if (k === "method") rgb = mix(rgb, steel, 0.5);
    }
    color[i * 3] = rgb[0] / 255; color[i * 3 + 1] = rgb[1] / 255; color[i * 3 + 2] = rgb[2] / 255;
    size[i] = s;
    alpha[i] = mask[i] ? a : a * 0.14;
  });
  return {color, size, alpha};
}

// ---------------------------------------------------------------- hover / focus neighbourhoods

export interface Neighbourhood { lit: Set<number>; edges: [number, number][] }
export const EDGE_CAP = 600;

/** What lights up for a node: its direct links (edges drawn, strongest neighbours first, capped) and, for a guru,
 *  collection or book, its whole galaxy (the book → strategy links are drawn too, within the cap). */
export function neighbourhood(ix: Indexed, i: number, imp: number[], cap = EDGE_CAP): Neighbourhood {
  const lit = new Set<number>([i]), edges: [number, number][] = [];
  const byWeight = (l: number[]) => [...new Set(l)].sort((a, b) => imp[b] - imp[a] || a - b);
  for (const j of byWeight(ix.adj[i])) { lit.add(j); if (edges.length < cap) edges.push([i, j]); }
  const k = ix.g.nodes[i].kind;
  if (k === "guru" || k === "collection") {
    for (const b of byWeight(ix.adj[i])) {
      if (ix.g.nodes[b].kind !== "book") continue;
      for (const s of ix.adj[b]) {
        if (ix.g.nodes[s].kind !== "strategy") continue;
        lit.add(s);
        if (edges.length < cap) edges.push([b, s]);
      }
    }
  }
  if (k === "guru" || k === "collection" || k === "book") for (const s of ix.strategiesOf.get(i) || []) lit.add(s);
  return {lit, edges};
}

/** Opacity after highlighting: lit nodes keep their glow (at least `floor`), the rest dim to `dim` of their base. */
export function highlightAlpha(base: Float32Array, lit: Set<number> | null, dim = 0.1, floor = 0.55): Float32Array {
  if (!lit) return base;
  const out = new Float32Array(base.length);
  for (let i = 0; i < base.length; i++) out[i] = lit.has(i) ? Math.max(base[i], Math.min(1, floor)) : base[i] * dim;
  return out;
}

// ---------------------------------------------------------------- galaxy-level aggregate links

export interface AggregateLink { galaxy: number; hub: number; weight: number }
/** Faint threads between each galaxy and the core hubs its strategies use most (top `perGalaxy`, at least `min` strategies).
 *  Structural hubs (direction, holding, market, verdict) never get threads. */
export function aggregateLinks(ix: Indexed, perGalaxy = 3, min = 2): AggregateLink[] {
  const out: AggregateLink[] = [];
  ix.g.nodes.forEach((x, gi) => {
    if (!GALAXY_KINDS.includes(x.kind)) return;
    const count = new Map<number, number>();
    for (const s of ix.strategiesOf.get(gi) || []) for (const h of ix.adj[s]) if (CORE_KINDS.includes(ix.g.nodes[h].kind)) count.set(h, (count.get(h) || 0) + 1);
    [...count].filter(([, c]) => c >= min).sort((a, b) => b[1] - a[1] || a[0] - b[0]).slice(0, perGalaxy)
      .forEach(([hub, c]) => out.push({galaxy: gi, hub, weight: c}));
  });
  return out;
}

/** A gentle arc from a to b bowing toward the core, as `steps` + 1 points. */
export function arc(a: ArrayLike<number>, b: ArrayLike<number>, steps = 12, bow = 0.35): number[] {
  const m = [(a[0] + b[0]) / 2 * (1 - bow), (a[1] + b[1]) / 2 * (1 - bow), (a[2] + b[2]) / 2 * (1 - bow)], out: number[] = [];
  for (let s = 0; s <= steps; s++) {
    const t = s / steps, u = 1 - t;
    for (let d = 0; d < 3; d++) out.push(u * u * a[d] + 2 * u * t * m[d] + t * t * b[d]);
  }
  return out;
}

// ---------------------------------------------------------------- path trail

/** Sample a polyline (node indexes → positions) into evenly spaced trail particles: xyz plus t in [0,1] along the path. */
export function trailPoints(pos: Float32Array, nodes: number[], spacing = 6, max = 1600): {xyz: Float32Array; t: Float32Array} {
  if (nodes.length < 2) return {xyz: new Float32Array(0), t: new Float32Array(0)};
  const seg: number[] = [];
  let total = 0;
  for (let k = 1; k < nodes.length; k++) {
    const a = nodes[k - 1] * 3, b = nodes[k] * 3;
    const d = Math.hypot(pos[b] - pos[a], pos[b + 1] - pos[a + 1], pos[b + 2] - pos[a + 2]);
    seg.push(d); total += d;
  }
  const count = Math.max(2, Math.min(max, Math.ceil(total / spacing)));
  const xyz = new Float32Array(count * 3), t = new Float32Array(count);
  let k = 0, acc = 0;
  for (let p = 0; p < count; p++) {
    const along = (p / (count - 1)) * total;
    while (k < seg.length - 1 && along > acc + seg[k]) { acc += seg[k]; k++; }
    const f = seg[k] ? Math.min(1, (along - acc) / seg[k]) : 0, a = nodes[k] * 3, b = nodes[k + 1] * 3;
    for (let d = 0; d < 3; d++) xyz[p * 3 + d] = pos[a + d] + (pos[b + d] - pos[a + d]) * f;
    t[p] = total ? along / total : 0;
  }
  return {xyz, t};
}

/** Camera frame for a set of nodes: centre and a distance that fits them (bounding sphere). */
export function frameNodes(pos: Float32Array, nodes: number[], fov = 55, min = 160): {c: [number, number, number]; r: number} {
  if (!nodes.length) return {c: [0, 0, 0], r: OVERVIEW_DISTANCE};
  const c: [number, number, number] = [0, 0, 0];
  for (const i of nodes) for (let d = 0; d < 3; d++) c[d] += pos[i * 3 + d] / nodes.length;
  let rad = 0;
  for (const i of nodes) rad = Math.max(rad, Math.hypot(pos[i * 3] - c[0], pos[i * 3 + 1] - c[1], pos[i * 3 + 2] - c[2]));
  return {c, r: Math.max(min, (rad * 1.25) / Math.sin((fov * Math.PI) / 360))};
}
export const OVERVIEW_DISTANCE = 1450;
/** Fly-to distance by kind: galaxies need room for their books and strategies. */
export const focusDistance = (k: Kind) => (k === "guru" || k === "collection" ? 420 : k === "book" ? 210 : k === "strategy" ? 130 : 300);

// ---------------------------------------------------------------- words and numbers

const n0 = (v: number) => v.toLocaleString("en-IN");
const plural = (v: number, one: string, many = one + "s") => `${n0(v)} ${v === 1 ? one : many}`;

/** The tooltip's one key line, e.g. "34 strategies · 12/40 significant". Roll-ups always say X/Y significant. */
export function keyLine(ix: Indexed, i: number, market: Market, imp: number[]): string {
  const x = ix.g.nodes[i], r = x.rollups?.[market];
  const sig = r ? (r.total_runs ? r.significant_label : "no zero-cost runs") : "";
  switch (x.kind) {
    case "guru": case "collection": case "book": return [plural(imp[i], "strategy", "strategies"), sig].filter(Boolean).join(" · ");
    case "strategy": return sig || "not tested";
    case "method": return plural(imp[i], "variant");
    default: return plural(imp[i], "strategy", "strategies");
  }
}

/** Names shown with no interaction: the largest galaxies and the busiest core hubs. */
export function topLabels(ix: Indexed, imp: number[], galaxies = 10, hubs = 5): number[] {
  const pick = (kinds: readonly Kind[], n: number) => ix.g.nodes.map((x, i) => ({x, i})).filter(({x}) => kinds.includes(x.kind))
    .sort((a, b) => imp[b.i] - imp[a.i] || a.i - b.i).slice(0, n).map(({i}) => i);
  return [...pick(GALAXY_KINDS, galaxies), ...pick(CORE_KINDS, hubs)];
}

/** Search ranking: gurus and collections, then books, strategies, hubs; shorter labels first. Methods are not offered. */
export function searchNodes(ix: Indexed, q: string, limit = 8): UiNode[] {
  const s = q.trim().toLowerCase();
  if (s.length < 2) return [];
  const rank = (x: UiNode) => (x.kind === "guru" || x.kind === "collection" ? 0 : x.kind === "book" ? 1 : x.kind === "strategy" ? 2 : 3);
  const starts = (x: UiNode) => (x.label.toLowerCase().startsWith(s) ? 0 : 1);
  const out: UiNode[] = [];
  for (const x of ix.g.nodes) if (x.kind !== "method" && (x.label.toLowerCase().includes(s) || x.id.toLowerCase() === s)) out.push(x);
  return out.sort((a, b) => rank(a) - rank(b) || starts(a) - starts(b) || a.label.length - b.label.length || a.id.localeCompare(b.id)).slice(0, limit);
}

/** Page link for the card ("Open page"); hubs have no page of their own. */
export const openLink = (ix: Indexed, i: number) => pageLink(ix, ix.g.nodes[i]);

// ---------------------------------------------------------------- card numbers

export type KeyNumber = {label: string; value: string; cls?: string};
/** Three or four numbers that matter for the node's kind; a metric lens swaps in its own median. */
export function keyNumbers(ix: Indexed, i: number, market: Market, lens: Lens, imp: number[]): KeyNumber[] {
  const x = ix.g.nodes[i], r = x.rollups?.[market], k = x.kind;
  const signed = (v: number | null) => (v === null ? "" : v >= 0 ? "pos" : "neg");
  const runs: KeyNumber = {label: "Runs", value: r ? (r.total_runs ? r.significant_label : "no zero-cost runs") : "–"};
  const sharpe: KeyNumber = {label: "Median Sharpe", value: num(r?.median_sharpe)};
  const cagr: KeyNumber = {label: "Median CAGR", value: pct(r?.median_cagr), cls: signed(r?.median_cagr ?? null)};
  const dd: KeyNumber = {label: "Median Max DD", value: pct(r?.median_max_dd), cls: r?.median_max_dd != null ? "neg" : ""};
  const win: KeyNumber = {label: "Median win rate", value: pct(r?.median_win_rate, 0)};
  const sig: KeyNumber = {label: "Significant", value: r && r.total_runs ? pct(r.significant_runs / r.total_runs, 0) : "–"};
  const count = (label: string): KeyNumber => ({label, value: imp[i].toLocaleString("en-IN")});
  let out: KeyNumber[];
  if (k === "guru" || k === "collection" || k === "book") out = [count("Strategies"), runs, sharpe, cagr];
  else if (k === "strategy") out = [runs, sharpe, cagr, dd];
  else if (k === "method") out = [count("Variants")];
  else return [count("Strategies"), {label: "Gurus & collections", value: conceptRows(ix, i).length.toLocaleString("en-IN")}];
  if (out.length === 4 && r) {
    const extra = lens === "max_dd" ? dd : lens === "win_rate" ? win : lens === "sig" ? sig : null;
    if (extra && !out.some(o => o.label === extra.label)) out[3] = extra;
  }
  return out;
}


// ---------------------------------------------------------------- universe modes (All | Books | Authors | Categories)

/** Which universe is on stage. "all" is the full vault (pack positions); the other modes lay one kind out as its own galaxy. */
export type UniverseMode = "all" | "books" | "authors" | "categories";
export const UNIVERSE_MODES: {id: UniverseMode; label: string}[] = [
  {id: "all", label: "All"}, {id: "books", label: "Books"}, {id: "authors", label: "Authors"}, {id: "categories", label: "Categories"},
];
export const parseMode = (s: string | null | undefined): UniverseMode => (UNIVERSE_MODES.some(m => m.id === s) ? s as UniverseMode : "all");

/** Visibility of a node in a mode: a star of that universe, a satellite (drawn only while lit, e.g. a book's author and
 *  strategies in Books), or hidden. */
export const VIS_HIDDEN = 0, VIS_STAR = 1, VIS_SATELLITE = 2;
export const MODE_STARS: Record<Exclude<UniverseMode, "all">, readonly Kind[]> = {books: ["book"], authors: GALAXY_KINDS, categories: CORE_KINDS};
const MODE_SATELLITES: Record<Exclude<UniverseMode, "all">, readonly Kind[]> = {books: ["guru", "collection", "strategy"], authors: ["book", "strategy"], categories: []};
/** Glow multiplier for the stars of a mode (fewer points on stage, so they can be a little larger). */
export const MODE_SIZE: Record<UniverseMode, number> = {all: 1, books: 1.35, authors: 1.1, categories: 1};

/** Visibility of a kind in a mode (every kind is a star in "all"). */
export function modeVis(mode: UniverseMode, kind: Kind): number {
  if (mode === "all") return VIS_STAR;
  return MODE_STARS[mode].includes(kind) ? VIS_STAR : MODE_SATELLITES[mode].includes(kind) ? VIS_SATELLITE : VIS_HIDDEN;
}

export interface ModeLayout { mode: UniverseMode; pos: Float32Array; vis: Uint8Array; radius: number }

const GOLDEN = Math.PI * (3 - Math.sqrt(5));
/** Deterministic noise in [0, 1) for a node index (no Math.random: the same pack always gives the same picture). */
export const hash01 = (i: number, salt = 0) => { const v = Math.sin(i * 12.9898 + salt * 78.233 + 1.618) * 43758.5453; return v - Math.floor(v); };

/** Pack discs (largest first) on a golden-angle spiral. The k-th centre sits at the radius whose disc holds the area of the
 *  discs before it plus half its own, so big items gather in the middle and the spiral never piles up. `reserve` keeps a
 *  free centre (e.g. for the author of a book cluster). Returns x, z pairs and the outer radius of the packing. */
export function spiralPack(radii: number[], gap = 0, reserve = 0, density = 1.2): {xz: Float64Array; outer: number} {
  const xz = new Float64Array(radii.length * 2);
  let area = reserve * reserve, outer = reserve;
  radii.forEach((r0, k) => {
    const a = (r0 + gap) * (r0 + gap);
    // the first ring also has to clear the centre item
    const rr = k === 0 && reserve === 0 ? 0 : Math.max(density * Math.sqrt(area + a * 0.5), reserve === 0 ? radii[0] + r0 + 2 * gap : 0), th = k * GOLDEN;
    xz[k * 2] = rr * Math.cos(th); xz[k * 2 + 1] = rr * Math.sin(th);
    area += a; outer = Math.max(outer, rr + r0);
  });
  return {xz, outer};
}

/** Points on a small sphere around a centre (Fibonacci lattice), used for satellites. */
export function shellPoint(j: number, n: number, r: number): [number, number, number] {
  const y = 1 - (2 * (j + 0.5)) / Math.max(1, n), s = Math.sqrt(Math.max(0, 1 - y * y)), th = j * GOLDEN;
  return [s * Math.cos(th) * r, y * r, s * Math.sin(th) * r];
}

/** Positions and visibility for a mode. Weights (strategies per book, author or hub) come from the pack via importance()
 *  in the "all" market, so the layout does not reshuffle when the market changes.
 *  - books: one cluster per author (the author's books around a free centre), clusters packed biggest-first on a spiral;
 *    the author sits at its cluster centre and the strategies on a small shell around their book (both satellites).
 *  - authors: gurus and collections packed biggest-first; books on a shell around their author, strategies around their book.
 *  - categories: indicators, concepts and styles as three clusters, each packed biggest-first. */
export function modeLayout(ix: Indexed, mode: UniverseMode): ModeLayout {
  const nodes = ix.g.nodes, n = nodes.length, vis = new Uint8Array(n);
  if (mode === "all") { vis.fill(VIS_STAR); const pos = displayPositions(ix); let radius = 0;
    for (let i = 0; i < n; i++) radius = Math.max(radius, Math.hypot(pos[i * 3], pos[i * 3 + 1], pos[i * 3 + 2]));
    return {mode, pos, vis, radius}; }
  const pos = new Float32Array(n * 3), imp = importances(ix, "all"), mul = MODE_SIZE[mode];
  nodes.forEach((x, i) => { vis[i] = modeVis(mode, x.kind); });
  const put = (i: number, x: number, y: number, z: number) => { pos[i * 3] = x; pos[i * 3 + 1] = y; pos[i * 3 + 2] = z; };
  const byWeight = (a: number, b: number) => imp[b] - imp[a] || a - b;
  const rad = (i: number) => 0.5 * glowSize(nodes[i].kind, imp[i]) * mul * 0.8;
  const booksOf = new Map<number, number[]>();
  const stratsOf = new Map<number, number[]>();
  nodes.forEach((x, i) => {
    if (x.kind === "book") { const g = x.galaxy ? ix.byId.get(x.galaxy) ?? i : i; const l = booksOf.get(g); if (l) l.push(i); else booksOf.set(g, [i]); }
    if (x.kind === "strategy" && x.book) { const b = ix.byId.get(x.book); if (b !== undefined) { const l = stratsOf.get(b); if (l) l.push(i); else stratsOf.set(b, [i]); } }
  });
  const satellitesAround = (b: number, r: number) => {
    const ss = stratsOf.get(b) || [];
    ss.forEach((s, j) => { const o = shellPoint(j, ss.length, r + 1.2 * Math.sqrt(ss.length)); put(s, pos[b * 3] + o[0], pos[b * 3 + 1] + o[1], pos[b * 3 + 2] + o[2]); });
  };
  let radius = 0;
  if (mode === "books") {
    const clusters = [...booksOf.entries()].map(([g, bs]) => {
      bs.sort(byWeight);
      const inner = spiralPack(bs.map(rad), 2, 6);
      return {g, bs, inner, w: bs.reduce((a, b) => a + imp[b], 0)};
    }).sort((a, b) => b.w - a.w || a.g - b.g);
    const outer = spiralPack(clusters.map(c => c.inner.outer), 10);
    radius = outer.outer;
    clusters.forEach((c, k) => {
      const cx = outer.xz[k * 2], cz = outer.xz[k * 2 + 1], d = Math.hypot(cx, cz) / Math.max(1, radius);
      const cy = (hash01(c.g, 1) - 0.5) * 70 * (1 - 0.6 * d); // a thicker bulge in the middle, a thin rim
      if (nodes[c.g].kind !== "book") put(c.g, cx, cy, cz);
      c.bs.forEach((b, j) => {
        put(b, cx + c.inner.xz[j * 2], cy + (hash01(b, 2) - 0.5) * 10, cz + c.inner.xz[j * 2 + 1]);
        satellitesAround(b, rad(b) + 4);
      });
    });
  } else if (mode === "authors") {
    const authors = nodes.map((x, i) => i).filter(i => GALAXY_KINDS.includes(nodes[i].kind)).sort(byWeight);
    const sp = spiralPack(authors.map(rad), 8);
    radius = sp.outer;
    authors.forEach((a, k) => {
      const x = sp.xz[k * 2], z = sp.xz[k * 2 + 1], d = Math.hypot(x, z) / Math.max(1, radius);
      put(a, x, (hash01(a, 3) - 0.5) * 80 * (1 - 0.6 * d), z);
      const bs = (booksOf.get(a) || []).slice().sort(byWeight);
      bs.forEach((b, j) => {
        const o = shellPoint(j, bs.length, rad(a) + 10 + 2 * Math.sqrt(bs.length));
        put(b, pos[a * 3] + o[0], pos[a * 3 + 1] + o[1], pos[a * 3 + 2] + o[2]);
        satellitesAround(b, 4);
      });
    });
  } else {
    const groups = CORE_KINDS.map(k => {
      const hs = nodes.map((x, i) => i).filter(i => nodes[i].kind === k).sort(byWeight);
      return {hs, sp: spiralPack(hs.map(rad), 6)};
    }).filter(g => g.hs.length).sort((a, b) => b.hs.length - a.hs.length);
    const outer = spiralPack(groups.map(g => g.sp.outer), 60, 0, 1.05);
    radius = outer.outer;
    groups.forEach((g, k) => g.hs.forEach((h, j) => {
      const x = outer.xz[k * 2] + g.sp.xz[j * 2], z = outer.xz[k * 2 + 1] + g.sp.xz[j * 2 + 1];
      put(h, x, (hash01(h, 4) - 0.5) * 40, z);
    }));
  }
  return {mode, pos, vis, radius};
}

/** Size and opacity for a mode: stars keep their lens styles (a little larger), satellites wait at full size but invisible
 *  until lit, hidden nodes shrink and fade out. Colours are untouched. */
export function modeStyles(base: Styles, vis: Uint8Array, mode: UniverseMode): Styles {
  if (mode === "all") return base;
  const n = base.size.length, size = new Float32Array(n), alpha = new Float32Array(n), m = MODE_SIZE[mode];
  for (let i = 0; i < n; i++) {
    size[i] = vis[i] === VIS_STAR ? base.size[i] * m : vis[i] === VIS_SATELLITE ? base.size[i] : base.size[i] * 0.3;
    alpha[i] = vis[i] === VIS_STAR ? base.alpha[i] : 0;
  }
  return {color: base.color, size, alpha};
}

/** Highlighting inside a mode: lit stars and satellites glow (at least `floor`), other stars dim, hidden nodes stay dark.
 *  With every node a star (mode "all") this is exactly highlightAlpha. */
export function litAlpha(base: Float32Array, vis: Uint8Array, lit: Set<number> | null, dim = 0.2, floor = 0.55): Float32Array {
  if (!lit) return base;
  const out = new Float32Array(base.length);
  for (let i = 0; i < base.length; i++) out[i] = vis[i] === VIS_HIDDEN ? 0 : lit.has(i) ? Math.max(base[i], floor) : base[i] * dim;
  return out;
}

// ---------------------------------------------------------------- mode transitions

export const MORPH_MS = 1100;
/** Share of the transition used to stagger nodes by distance from the centre (inner nodes land first: a bloom). */
export const MORPH_STAGGER = 0.35;
export interface Morph { from: Float32Array; to: Float32Array; delay: Float32Array; enter: Uint8Array }

/** Begin a transition from the positions on screen now to a new layout. Nodes that were stars before fly from where they
 *  are; nodes that become stars bloom out of the centre; nodes that stay out of sight jump while invisible. Each node's
 *  start is delayed by its distance from the centre, so the new universe unfolds outward. */
export function startMorph(live: Float32Array, prevVis: Uint8Array | null, next: ModeLayout): Morph {
  const n = next.vis.length, from = live.slice(0, n * 3), delay = new Float32Array(n), enter = new Uint8Array(n), R = Math.max(1, next.radius);
  for (let i = 0; i < n; i++) {
    const was = prevVis ? prevVis[i] === VIS_STAR : false, is = next.vis[i] === VIS_STAR;
    if (is && !was) { enter[i] = 1; from[i * 3] = from[i * 3 + 1] = from[i * 3 + 2] = 0; }
    else if (!is && !was) for (let d = 0; d < 3; d++) from[i * 3 + d] = next.pos[i * 3 + d];
    delay[i] = MORPH_STAGGER * Math.min(1, Math.hypot(next.pos[i * 3], next.pos[i * 3 + 1], next.pos[i * 3 + 2]) / R);
  }
  return {from, to: next.pos, delay, enter};
}

/** One frame of a transition at progress t (0 … 1): writes positions and a grow factor (0 … 1, entering nodes only).
 *  Returns true when every node has landed. */
export function morphFrame(m: Morph, t: number, out: Float32Array, grow: Float32Array): boolean {
  const n = m.delay.length, span = 1 - MORPH_STAGGER;
  const {from, to, delay, enter} = m;
  for (let i = 0; i < n; i++) {
    const k = Math.min(1, Math.max(0, (t - delay[i]) / span));
    // entering stars ease out (a bloom), movers ease in and out (cubic, as visual.ease); inlined: this runs per node per frame
    let e: number;
    if (enter[i]) { const u = 1 - k; e = 1 - u * u * u; } else if (k < 0.5) e = 4 * k * k * k; else { const u = 2 - 2 * k; e = 1 - (u * u * u) / 2; }
    const j = i * 3;
    out[j] = from[j] + (to[j] - from[j]) * e; out[j + 1] = from[j + 1] + (to[j + 1] - from[j + 1]) * e; out[j + 2] = from[j + 2] + (to[j + 2] - from[j + 2]) * e;
    grow[i] = enter[i] ? e : 1;
  }
  return t >= 1;
}

/** Camera distance and tilt that frame a mode: "all" keeps the overview; a galaxy disc is seen from above at an angle
 *  and fits the narrower screen side (phones are tall). */
export function modeCamera(layout: ModeLayout, aspect: number, fov = 55): {phi: number; r: number} {
  if (layout.mode === "all") return {phi: 1.2, r: OVERVIEW_DISTANCE};
  const phi = 0.95, half = (fov * Math.PI) / 360, hHalf = Math.atan(Math.tan(half) * Math.max(0.3, aspect));
  const R = Math.max(60, layout.radius) * 1.05;
  // the disc's width must fit the horizontal field, its tilted depth the vertical one; the near rim is closer, hence the margin
  // on a tall (phone) screen the rim may run off the sides a little rather than shrinking the galaxy to a smudge
  const wide = (R * (aspect < 1 ? 0.72 : 1)) / Math.tan(hHalf);
  return {phi, r: Math.max(260, Math.max(wide, (R * Math.cos(phi)) / Math.tan(half)) + R * Math.sin(phi) * 0.3)};
}

/** Names shown at rest in a mode. Books: the biggest books plus the biggest author galaxies (the author name marks its
 *  cluster). Authors: the biggest authors. Categories: the top names of each group. */
export function modeTopLabels(ix: Indexed, mode: UniverseMode, imp: number[]): number[] {
  if (mode === "all") return topLabels(ix, imp);
  const pick = (kinds: readonly Kind[], k: number) => ix.g.nodes.map((x, i) => ({x, i})).filter(({x}) => kinds.includes(x.kind))
    .sort((a, b) => imp[b.i] - imp[a.i] || a.i - b.i).slice(0, k).map(({i}) => i);
  if (mode === "books") return [...pick(GALAXY_KINDS, 8), ...pick(["book"], 8)];
  if (mode === "authors") return pick(GALAXY_KINDS, 16);
  return [...pick(["primitive"], 8), ...pick(["concept"], 4), ...pick(["style"], 4)];
}

/** Counts for the mode switch and key, straight from the pack. */
export function modeCounts(ix: Indexed): Record<UniverseMode, number> & {galaxiesWithBooks: number; primitive: number; concept: number; style: number; guru: number; collection: number} {
  const c: Record<string, number> = {};
  const gal = new Set<string>();
  for (const x of ix.g.nodes) { c[x.kind] = (c[x.kind] || 0) + 1; if (x.kind === "book" && x.galaxy) gal.add(x.galaxy); }
  const k = (s: string) => c[s] || 0;
  return {all: ix.g.nodes.length, books: k("book"), authors: k("guru") + k("collection"), categories: k("primitive") + k("concept") + k("style"),
    galaxiesWithBooks: gal.size, primitive: k("primitive"), concept: k("concept"), style: k("style"), guru: k("guru"), collection: k("collection")};
}
