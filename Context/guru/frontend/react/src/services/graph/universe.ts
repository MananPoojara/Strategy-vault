/** Universe view (#/graph default): pure presentation logic for the 3D universe — node importance, glow styles per lens,
 *  hover/focus neighbourhoods, label culling, bridges (curved links), camera framing and the canvas palette. The cosmos
 *  layout itself is services/graph/cosmos.ts.
 *  No DOM and no three.js here, so every rule is unit-tested (tests/graph-universe.test.ts). Every position is derived from
 *  the pack's own relations and weights; nothing is invented. */
import {conceptRows, lensScale, lensSize, lensValue, mix, num, pageLink, pct, type Indexed, type Kind, type Lens, type Market, type RGB, type UiNode} from "./model";
import type {Styles, Tokens} from "./visual";
import {galaxyIndex} from "./visual";

export const GALAXY_KINDS: readonly Kind[] = ["guru", "collection"];
export const CORE_KINDS: readonly Kind[] = ["primitive", "concept", "style"];
/** Structural hubs: drawn dim, never get aggregate links (Market/Verdict are also excluded from paths, model.PATH_EXCLUDED). */
export const QUIET_KINDS: readonly Kind[] = ["direction", "holding_bucket", "market", "verdict"];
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
    case "method": return 4.5 + 4 * l;
    case "strategy": return 3.2 + 2 * l;
    case "primitive": case "concept": case "style": return 14 + 12 * l;
    default: return 10;
  }
}

/** Base opacity by kind: variants are faint dust around their strategy, structural hubs stay quiet. */
const BASE_ALPHA: Partial<Record<Kind, number>> = {method: 0.8, strategy: 0.32, book: 0.9, direction: 0.45, holding_bucket: 0.35, market: 0.45, verdict: 0.35};

// ---------------------------------------------------------------- colours on the universe canvas

/** Lift a theme colour so it glows on the dark canvas (keeps the hue, raises the light). */
export const glowColor = (c: RGB, k = 0.38): RGB => mix(c, [255, 255, 255], k);
const lum = (c: RGB) => (c[0] * 299 + c[1] * 587 + c[2] * 114) / 1000;
/** WCAG relative luminance and contrast ratio (labels on the stage). */
const relLum = (c: RGB) => { const f = (v: number) => { const s = v / 255; return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4; }; return 0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2]); };
export const contrast = (a: RGB, b: RGB) => { const x = relLum(a), y = relLum(b); return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05); };

/** The stage follows the site theme: "paper" (a light, off-white canvas, solid dots, normal blending) in light themes,
 *  "night" (a deep canvas, soft additive light) in dark themes. */
export type StageMode = "paper" | "night";
export const stageMode = (t: Tokens): StageMode => (t.dark ? "night" : "paper");

export interface SpaceColors { mode: StageMode; deep: RGB; mid: RGB; text: RGB; accent: RGB; path: RGB; dim: RGB; grid: RGB; halo: RGB }
/** Stage colours from the theme tokens. Paper: the theme background (edges) toward its panel (centre), ink text, the
 *  theme accent for paths and focus, a faint grey grid. Night: a deep canvas tinted by the theme background, light text. */
export function spaceColors(t: Tokens): SpaceColors {
  if (!t.dark) {
    const deep = mix(t.bg, t.ink3, 0.06), mid = mix(t.panel, t.bg, 0.25);
    // labels: the theme ink, darkened further if a pale theme leaves it under 7:1 on the paper
    let text = t.ink;
    for (let k = 0; k < 6 && contrast(text, deep) < 7; k++) text = mix(text, [0, 0, 0], 0.25);
    return {mode: "paper", deep, mid, text, accent: t.blue, path: mix(t.blue, t.ink, 0.15), dim: mix(t.ink3, t.bg, 0.3),
      grid: mix(t.ink3, t.bg, 0.2), halo: mid};
  }
  // night is near-black with only a trace of the theme's hue, so the clusters' colours carry the picture
  const base = t.bg, night: RGB = [7, 8, 9];
  const deep = mix(base, night, 0.9), mid = mix(base, night, 0.78);
  const text = lum(t.ink) < 170 ? mix(t.ink, [255, 255, 255], 0.7) : t.ink;
  return {mode: "night", deep, mid, text, accent: glowColor(t.blue, 0.3), path: glowColor(t.blue, 0.55), dim: mix(t.steel, night, 0.4),
    grid: glowColor(t.blue, 0.3), halo: deep};
}

/** Galaxy palette from the theme tokens (no pure red, which the lenses reserve for "bad"). Night lifts each hue so it
 *  reads on the dark canvas; paper keeps the theme hue and deepens the pale ones so every dot holds 3:1 on the canvas. */
export function galaxyPalette(t: Tokens): RGB[] {
  const base: RGB[] = [t.blue, t.chart, t.bh, t.green, mix(t.blue, t.red, 0.5), mix(t.chart, t.green, 0.5)];
  if (t.dark) return base.map(c => glowColor(c, 0.3));
  const paper = spaceColors(t).deep;
  return base.map(c => { let x = c; for (let k = 0; k < 6 && contrast(x, paper) < 3; k++) x = mix(x, t.ink, 0.2); return x; });
}

/** The map's cluster colours. Night: distinct glowing hues (lime, gold, coral, teal, soft blue, mauve, then four more) on the
 *  near-black stage. Paper: the theme palette (galaxyPalette), stepped deeper for the second round, every hue at 3:1 or more
 *  on the paper. The ring of strategies has its own colour (`ring`), and the labelled nodes inside it theirs (`inner`). */
export const NIGHT_HUES: RGB[] = [[176, 228, 92], [244, 198, 82], [255, 136, 98], [74, 208, 178], [118, 162, 255], [198, 146, 222],
  [255, 122, 168], [255, 172, 72], [96, 202, 240], [156, 136, 255]];
export function mapPalette(t: Tokens): {hues: RGB[]; ring: RGB; inner: RGB; pale: (c: RGB) => RGB} {
  if (t.dark) return {hues: NIGHT_HUES, ring: [128, 168, 255], inner: [206, 236, 196], pale: c => mix(c, [235, 235, 228], 0.62)};
  const g = galaxyPalette(t), paper = spaceColors(t).deep, hues: RGB[] = [];
  for (let k = 0; k < NIGHT_HUES.length; k++) {
    let x = k < g.length ? g[k] : mix(g[k % g.length], t.ink, 0.28);
    for (let q = 0; q < 6 && contrast(x, paper) < 3; q++) x = mix(x, t.ink, 0.2);
    hues.push(x);
  }
  return {hues, ring: t.blue, inner: mix(t.green, t.ink, 0.25), pale: c => mix(mix(c, t.ink3, 0.55), paper, 0.15)};
}

/** Colour, size and opacity per node for the universe. Kind lens: each cluster (`cluster`, from the cosmos model) in a
 *  palette hue from the theme tokens; hubs keep their kind colours. Metric lenses: red → steel → green on cards, books and strategies (fixed
 *  domains, model.LENS_DOMAIN); nodes with no zero-cost runs go neutral and small; hubs and methods step back.
 *  Filtered-out nodes (mask false) dim in place. */
export function universeStyles(ix: Indexed, lens: Lens, market: Market, mask: boolean[], t: Tokens, imp: number[], cluster?: Int32Array): Styles {
  const n = ix.g.nodes.length, color = new Float32Array(n * 3), size = new Float32Array(n), alpha = new Float32Array(n);
  const pal = galaxyPalette(t), sc = spaceColors(t), night = sc.mode === "night";
  // night lifts colours toward white so they glow; paper keeps the theme colour (deepened toward the ink)
  const tone = (c: RGB, k: number): RGB => (night ? glowColor(c, k) : mix(c, t.ink, k * 0.4));
  const hub: Partial<Record<Kind, RGB>> = {primitive: tone(t.chart, 0.62), concept: tone(t.bh, 0.5), style: tone(t.green, 0.45)};
  const red = tone(t.red, 0.12), green = tone(t.green, 0.18), steel = sc.dim, mid = night ? mix(sc.dim, t.steel, 0.2) : mix(sc.dim, t.bg, 0.2);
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
      const c = cluster ? cluster[i] : galaxyIndex(ix, i);
      // neighbouring clusters that share a hue step a little lighter (night) or deeper (paper)
      rgb = c < 0 ? steel : night ? mix(pal[c % pal.length], [255, 255, 255], 0.12 * ((c / pal.length) % 3)) : mix(pal[c % pal.length], t.ink, 0.1 * (Math.floor(c / pal.length) % 3));
      if (k === "strategy") rgb = mix(rgb, steel, 0.25);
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



// ---------------------------------------------------------------- layout helpers

export const GOLDEN = Math.PI * (3 - Math.sqrt(5));
/** Deterministic noise in [0, 1) for a node index (no Math.random: the same pack always gives the same picture). */
export const hash01 = (i: number, salt = 0) => { const v = Math.sin(i * 12.9898 + salt * 78.233 + 1.618) * 43758.5453; return v - Math.floor(v); };

/** Pack discs (largest first) on a golden-angle spiral. The k-th centre sits at the radius whose disc holds the area of the
 *  discs before it plus half its own, so big items gather in the middle and the spiral never piles up. `reserve` keeps a
 *  free centre. Returns x, z pairs and the outer radius of the packing. */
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

/** Points on a small sphere around a centre (Fibonacci lattice). */
export function shellPoint(j: number, n: number, r: number): [number, number, number] {
  const y = 1 - (2 * (j + 0.5)) / Math.max(1, n), s = Math.sqrt(Math.max(0, 1 - y * y)), th = j * GOLDEN;
  return [s * Math.cos(th) * r, y * r, s * Math.sin(th) * r];
}

// ---------------------------------------------------------------- camera framing

export interface View { theta: number; phi: number; r: number; tx: number; ty: number; tz: number }
/** Distance at which a camera orbiting `target` at (theta, phi) sees every point inside `margin` of the screen. Closed form:
 *  for a camera on the orbit, depth is r minus the point's offset along the view axis, the screen offsets do not depend on r. */
export function fitDistance(pts: number[][], target: number[], theta: number, phi: number, aspect: number, fov = 55, margin = 0.88): number {
  const d = [Math.sin(phi) * Math.cos(theta), Math.cos(phi), Math.sin(phi) * Math.sin(theta)];
  // right = forward × up (forward = −d), camera up = right × forward
  const right = [d[2], 0, -d[0]], rl = Math.hypot(right[0], right[2]) || 1;
  right[0] /= rl; right[2] /= rl;
  const up = [right[1] * -d[2] - right[2] * -d[1], right[2] * -d[0] - right[0] * -d[2], right[0] * -d[1] - right[1] * -d[0]];
  const T = Math.tan((fov * Math.PI) / 360);
  let r = 0;
  for (const p of pts) {
    const q = [p[0] - target[0], p[1] - target[1], p[2] - target[2]], dot = (v: number[]) => q[0] * v[0] + q[1] * v[1] + q[2] * v[2];
    r = Math.max(r, dot(d) + Math.max(Math.abs(dot(right)) / (T * aspect * margin), Math.abs(dot(up)) / (T * margin)));
  }
  return r;
}
/** A camera orbit (theta, phi) that frames the points centred on screen: the target is moved along the camera's right and
 *  up axes until the points' screen extent is symmetric, then the distance is fitted again. */
export function fitView(pts: number[][], theta: number, phi: number, aspect: number, fov = 55, margin = 0.9): View {
  const d = [Math.sin(phi) * Math.cos(theta), Math.cos(phi), Math.sin(phi) * Math.sin(theta)];
  const rl = Math.hypot(d[2], d[0]) || 1, right = [d[2] / rl, 0, -d[0] / rl];
  const up = [right[1] * -d[2] - right[2] * -d[1], right[2] * -d[0] - right[0] * -d[2], right[0] * -d[1] - right[1] * -d[0]];
  const T = Math.tan((fov * Math.PI) / 360);
  const t = [0, 1, 2].map(k => pts.reduce((s, p) => s + p[k], 0) / Math.max(1, pts.length));
  let r = fitDistance(pts, t, theta, phi, aspect, fov, margin);
  for (let it = 0; it < 4; it++) {
    let lx = Infinity, hx = -Infinity, ly = Infinity, hy = -Infinity;
    for (const p of pts) {
      const q = [p[0] - t[0], p[1] - t[1], p[2] - t[2]], dot = (v: number[]) => q[0] * v[0] + q[1] * v[1] + q[2] * v[2], z = r - dot(d);
      const x = dot(right) / (z * T * aspect), y = dot(up) / (z * T);
      lx = Math.min(lx, x); hx = Math.max(hx, x); ly = Math.min(ly, y); hy = Math.max(hy, y);
    }
    const sx = ((lx + hx) / 2) * r * T * aspect, sy = ((ly + hy) / 2) * r * T;
    for (let k = 0; k < 3; k++) t[k] += right[k] * sx + up[k] * sy;
    r = fitDistance(pts, t, theta, phi, aspect, fov, margin);
  }
  return {theta, phi, r, tx: t[0], ty: t[1], tz: t[2]};
}

/** A glowing bridge from a to b: a quadratic Bézier that rises above the plane of the universes (higher for longer spans),
 *  as `steps` + 1 points. */
export function bridge(a: ArrayLike<number>, b: ArrayLike<number>, steps = 16, lift = 0.3): number[] {
  const d = Math.hypot(b[0] - a[0], b[1] - a[1], b[2] - a[2]);
  const m = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2 + lift * d + 4, (a[2] + b[2]) / 2], out: number[] = [];
  for (let s = 0; s <= steps; s++) {
    const t = s / steps, u = 1 - t;
    for (let k = 0; k < 3; k++) out.push(u * u * a[k] + 2 * u * t * m[k] + t * t * b[k]);
  }
  return out;
}

// ---------------------------------------------------------------- labels

/** Name priority by kind (multiplied by the point's size on screen): authors, books and hubs read before variants. */
export const LABEL_WEIGHT: Record<Kind, number> = {guru: 1.7, collection: 1.6, book: 1.25, method: 1.05, strategy: 0.5, primitive: 1.6, concept: 1.6, style: 1.6,
  direction: 0.8, holding_bucket: 0.8, market: 0.8, verdict: 0.7};
export const labelText = (s: string, max = 30) => (s.length > max ? s.slice(0, max - 1).trimEnd() + "…" : s);
/** Width of a label in px at a font size (a measured average for the site's sans; good enough for collision boxes). */
export const labelWidth = (text: string, px: number) => text.length * px * 0.56 + 10;

export interface LabelCand { key: number; x: number; y: number; w: number; h: number; pri: number; strong: boolean }
/** Pick the labels to show: strong ones (focus, hover, its links, a path) always; then by priority, skipping any label whose
 *  box (centred above its point) would overlap one already placed or leave the screen, until `max`. A grid keeps it linear. */
export function cullLabels(cands: LabelCand[], max: number, vw: number, vh: number, pad = 3): LabelCand[] {
  const order = cands.slice().sort((a, b) => Number(b.strong) - Number(a.strong) || b.pri - a.pri || a.key - b.key);
  const CELL = 96, cols = Math.max(1, Math.ceil(vw / CELL)), grid = new Map<number, number[][]>(), out: LabelCand[] = [];
  const cells = (b: number[], f: (k: number) => boolean | void) => {
    for (let cy = Math.max(0, Math.floor(b[1] / CELL)); cy <= Math.floor(b[3] / CELL); cy++)
      for (let cx = Math.max(0, Math.floor(b[0] / CELL)); cx <= Math.min(cols - 1, Math.floor(b[2] / CELL)); cx++) if (f(cy * cols + cx)) return true;
    return false;
  };
  for (const c of order) {
    if (out.length >= max && !c.strong) break;
    const b = [c.x - c.w / 2 - pad, c.y - c.h - pad, c.x + c.w / 2 + pad, c.y + pad];
    if (!c.strong && (b[0] < 0 || b[1] < 0 || b[2] > vw || b[3] > vh)) continue;
    const hit = cells(b, k => (grid.get(k) || []).some(o => o[0] < b[2] && b[0] < o[2] && o[1] < b[3] && b[1] < o[3]));
    if (hit && !c.strong) continue;
    out.push(c);
    cells(b, k => { const l = grid.get(k); if (l) l.push(b); else grid.set(k, [b]); });
  }
  return out;
}

// ---------------------------------------------------------------- transitions

export const MORPH_MS = 1100, ENTRANCE_MS = 2400;
/** Share of a transition used to stagger nodes. */
export const MORPH_STAGGER = 0.35;
export interface Morph { from: Float32Array; to: Float32Array; delay: Float32Array; enter: Uint8Array }

/** One frame of a transition at progress t (0 … 1): writes positions and a grow factor (0 … 1, entering nodes only).
 *  Returns true when every node has landed. */
export function morphFrame(m: Morph, t: number, out: Float32Array, grow: Float32Array): boolean {
  const n = m.delay.length, span = 1 - MORPH_STAGGER;
  const {from, to, delay, enter} = m;
  for (let i = 0; i < n; i++) {
    const k = Math.min(1, Math.max(0, (t - delay[i]) / span));
    // entering stars ease out (they arrive and settle), movers ease in and out; inlined: this runs per node per frame
    let e: number;
    if (enter[i]) { const u = 1 - k; e = 1 - u * u * u; } else if (k < 0.5) e = 4 * k * k * k; else { const u = 2 - 2 * k; e = 1 - (u * u * u) / 2; }
    const j = i * 3;
    out[j] = from[j] + (to[j] - from[j]) * e; out[j + 1] = from[j + 1] + (to[j + 1] - from[j + 1]) * e; out[j + 2] = from[j + 2] + (to[j + 2] - from[j + 2]) * e;
    grow[i] = enter[i] ? Math.min(1, e * 1.15) : 1;
  }
  return t >= 1;
}

