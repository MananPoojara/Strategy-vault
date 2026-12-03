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

