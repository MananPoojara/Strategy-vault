/** Star positions and colours for the two cosmos views (docs/kg/KG_ARCHITECTURE.md §3). Pure and deterministic: the same graph
 *  and theme always give the same sky.
 *  - Indicators view: a galaxy per category round a core of building blocks (every indicator another one is built from);
 *    an arc is a "built from" link.
 *  - Entry & exit view: a galaxy per entry pattern round a core of the common levels; an arc is a rule at that level.
 *  Colours come from the active theme: an analogous palette round its accent, on its paper (light) or its night (dark). */
import type { Graph, GNode } from "./graph";

export type Vec = [number, number, number];
export type Rgb = [number, number, number];
export type View = "indicators" | "rules";
export type ColourBy = "category" | "rule";
export type SkyMode = "light" | "dark";
/** dim: listed only (no data yet); mark: a ring, for an indicator on the lab's generic rule; hub: a star of the core. */
export interface Star { id: string; kind: GNode["kind"]; name: string; sub: string; group: string; pos: Vec; size: number; color: Rgb; dim: boolean; mark?: boolean; hub?: boolean }
/** arc: a thread into the core (built from / rule at a level). kind "sib": a line inside a cluster between two indicators made from
 *  the same building blocks, rules, data or placement; drawn from the explicit edges, never added to the graph. */
export interface Link { from: string; to: string; color: Rgb; arc: boolean; kind?: "sib"; shared?: string[] }
/** `count` is the stars in the cluster; `atCentre` the category's building blocks drawn at the centre instead (total = both). */
export interface Galaxy { id: string; name: string; count: number; atCentre?: number; center: Vec; radius: number; color: Rgb; out: Vec; orbit: { arm: number; axis: Vec; rate: number } }
/** What the panel reads from the theme's CSS tokens (--blue, --card, --ink, --bg). */
export interface ThemeInput { mode: SkyMode; accent?: Rgb; paper?: Rgb; ink?: Rgb; night?: Rgb }
/** sky: the background; accent: arcs and the core; glow: core halo; plain: an own-rule star in Colour · Rule; grid: chart lines. */
export interface SkyTheme { mode: SkyMode; sky: Rgb; accent: Rgb; glow: Rgb; plain: Rgb; grid: Rgb; muted: Rgb; hue: number; sat: number }
export interface Sky { stars: Star[]; links: Link[]; galaxies: Galaxy[]; core: { center: Vec; radius: number; name: string; count: number }; hubLabels: string[]; theme: SkyTheme; ringRadius: number }

export function hex(h: string): Rgb | null {
  const m = /^#?([0-9a-f]{3}|[0-9a-f]{6})$/i.exec(h.trim());
  if (!m) return null;
  const x = m[1].length === 3 ? m[1].split("").map((c) => c + c).join("") : m[1], n = parseInt(x, 16);
  return [(n >> 16) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255];
}
/** Hue (degrees) and saturation of a colour. */
function hueSat([r, g, b]: Rgb): [number, number] {
  const max = Math.max(r, g, b), min = Math.min(r, g, b), d = max - min, l = (max + min) / 2;
  if (!d) return [0, 0];
  const s = d / (1 - Math.abs(2 * l - 1)), h = max === r ? ((g - b) / d) % 6 : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
  return [(h * 60 + 360) % 360, s];
}
/** Relative luminance (sRGB), for telling a dark theme from a light one. */
export const luminance = (c: Rgb) => c.map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4)).reduce((s, v, i) => s + v * [0.2126, 0.7152, 0.0722][i], 0);
const mix = (a: Rgb, b: Rgb, t: number): Rgb => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
function hsl(h: number, s: number, l: number): Rgb {
  const k = (n: number) => (n + h / 30) % 12, a = s * Math.min(l, 1 - l);
  const f = (n: number) => l - a * Math.max(-1, Math.min(k(n) - 3, Math.min(9 - k(n), 1)));
  return [f(0), f(8), f(4)];
}
export const css = (c: Rgb) => `rgb(${Math.round(c[0] * 255)} ${Math.round(c[1] * 255)} ${Math.round(c[2] * 255)})`;
const GLACIER: Required<Omit<ThemeInput, "mode">> = { accent: [0.106, 0.498, 0.537], paper: [1, 1, 1], ink: [0.071, 0.204, 0.231], night: [0.051, 0.09, 0.153] };
/** Light uses a porcelain atlas palette; dark retains the luminous night sky. */
export function skyTheme(t: ThemeInput = { mode: "light" }): SkyTheme {
  const accent = t.accent ?? GLACIER.accent, [hue, s] = hueSat(accent), sat = Math.min(0.75, Math.max(0.3, s));
  if (t.mode === "light") {
    const paper: Rgb = [0.98, 0.975, 0.96], ink: Rgb = [0.16, 0.14, 0.24];
    return { mode: "light", sky: paper, accent: [0.58, 0.33, 0.12], glow: [0.78, 0.57, 0.29], plain: ink, grid: ink, muted: mix(ink, paper, 0.36), hue: 28, sat: 0.65 };
  }
  // dark is the universe (user 16-12-2026): deep space with a warm gold core and its threads, whatever the theme's hue
  return { mode: "dark", sky: [0.019, 0.027, 0.059], accent: [0.93, 0.74, 0.42], glow: [1, 0.88, 0.64], plain: [0.95, 0.93, 0.88], grid: [1, 1, 1], muted: [0.5, 0.5, 0.55], hue, sat };
}
/** Distinct hues keep neighboring clusters legible. */
/** Group colours by size (largest first): the biggest group wears the accent's hue; the second round of hues is a shade apart. */
function palette(groups: { id: string; count: number }[], th: SkyTheme): Map<string, Rgb> {
  const order = [...groups].sort((a, b) => b.count - a.count || a.id.localeCompare(b.id));
  // light: clear, bright inks; dark: luminous pastels
  // the universe: each cluster its own hue round the whole wheel (golden-angle steps), soft and luminous like a nebula
  if (th.mode === "dark") return new Map(order.map((g, i) => [g.id, hsl((14 + i * 137.508) % 360, 0.38, i % 2 ? 0.66 : 0.6)]));
  return new Map(order.map((g, i) => [g.id, hsl((28 + i * 137.508) % 360, 0.64, i % 2 ? 0.33 : 0.38)]));
}

/** FNV-1a: a stable 32-bit hash for jitter (not security). */
export function fnv(s: string): number {
  let h = 0x811c9dc5;
  for (let i = 0; i < s.length; i++) { h ^= s.charCodeAt(i); h = Math.imul(h, 0x01000193) >>> 0; }
  return h >>> 0;
}
const unit = (s: string) => fnv(s) / 0x100000000;
/** Point k of n spread evenly on a unit sphere (Fibonacci lattice). */
function fib(k: number, n: number): Vec {
  const y = n === 1 ? 0 : 1 - (2 * (k + 0.5)) / n, r = Math.sqrt(Math.max(0, 1 - y * y)), phi = k * Math.PI * (3 - Math.sqrt(5));
  return [Math.cos(phi) * r, y, Math.sin(phi) * r];
}
const add = (a: Vec, b: Vec, s = 1): Vec => [a[0] + b[0] * s, a[1] + b[1] * s, a[2] + b[2] * s];

interface Group { id: string; name: string; members: GNode[] }
export const SPIRAL_ORIGIN = 86, SPIRAL_PITCH = 2.2, SPIRAL_TILT = 0.09, SPIRAL_RATE = 0.10;
/** One galaxy, with constellations spaced along its logarithmic spiral arms. */
function ring(groups: Group[], colours: Map<string, Rgb>): Galaxy[] {
  const sorted = [...groups].sort((a, b) => b.members.length - a.members.length || a.id.localeCompare(b.id));
  const armCount = Math.min(3, Math.max(1, sorted.length)), arms: Group[][] = Array.from({ length: armCount }, () => []);
  sorted.forEach((g, k) => arms[k % armCount].push(g));
  const radius = (g: Group) => 9 + 4.4 * Math.cbrt(g.members.length);
  const axis: Vec = [0, Math.cos(SPIRAL_TILT), -Math.sin(SPIRAL_TILT)];
  const result: Galaxy[] = [];
  for (const [arm, members] of arms.entries()) {
    let R = SPIRAL_ORIGIN + arm * 8, previous = 0;
    for (const g of members.slice().reverse()) {
      const r = radius(g);
      if (previous) R += (previous + r + 18) / Math.hypot(1, SPIRAL_PITCH);
      const angle = arm * 2 * Math.PI / armCount + SPIRAL_PITCH * Math.log(R / SPIRAL_ORIGIN);
      const x = Math.cos(angle), z = Math.sin(angle);
      result.push({ id: g.id, name: g.name, count: g.members.length,
        center: [R*x, R*z*Math.sin(SPIRAL_TILT), R*z*Math.cos(SPIRAL_TILT)], radius: r,
        color: colours.get(g.id)!, out: [x, 0, z], orbit: { arm, axis, rate: SPIRAL_RATE } });
      previous = r;
    }
  }
  return result;
}
/** Mean distance of the constellations from the galactic core. */
const ringOf = (gs: Galaxy[]) => gs.reduce((s, g) => s + Math.hypot(g.center[0], g.center[2]), 0) / Math.max(1, gs.length);
/** A cluster as a constellation. Two members are related when they share features (building blocks, how their rules enter and
 *  exit, level, data needs, placement; weighted), strongest first: a maximum spanning forest keeps each family in one piece, then
 *  each member gets about three closest relatives, so the cluster reads as a mesh (about 3 lines per star). A seeded force layout then pulls linked members
 *  together and pushes the rest apart, flattened into a tilted disc. Deterministic: the same inputs give the same sky. */
function constellation(gal: Galaxy, list: GNode[], feats: Map<string, Map<string, number>>): { pos: Map<string, Vec>; sibs: [string, string, string[]][] } {
  const n = list.length, f = list.map((x) => feats.get(x.id) ?? new Map<string, number>());
  const total = f.map((m) => [...m.values()].reduce((s, w) => s + w, 0));
  const pairs: [number, number, number][] = [];
  for (let i = 0; i < n; i++) for (let j = i + 1; j < n; j++) {
    if (!f[i].size || !f[j].size) continue;
    let inter = 0; for (const [x, w] of f[i]) { const v = f[j].get(x); if (v !== undefined) inter += Math.min(w, v); }
    if (inter) pairs.push([i, j, inter / (total[i] + total[j] - inter)]); // weighted Jaccard
  }
  // equal relatives are ordered by a stable hash of the pair, not by list order, so a family of look-alikes forms a mesh, not a star
  const tie = (p: [number, number, number]) => fnv(`${list[p[0]].id}|${list[p[1]].id}`);
  pairs.sort((a, b) => b[2] - a[2] || tie(a) - tie(b));
  const parent = list.map((_, i) => i), find = (x: number): number => (parent[x] === x ? x : (parent[x] = find(parent[x])));
  const chosen = new Map<string, [number, number, number]>(), degree = new Array<number>(n).fill(0), K = 3;
  for (const p of pairs) {
    const a = find(p[0]), b = find(p[1]), key = `${p[0]}|${p[1]}`;
    if (a !== b) { parent[a] = b; chosen.set(key, p); degree[p[0]]++; degree[p[1]]++; continue; } // the spanning forest keeps every family in one piece
    if (degree[p[0]] < K || degree[p[1]] < K) { chosen.set(key, p); degree[p[0]]++; degree[p[1]]++; } // then each member's closest relatives, about K each
  }
  const links = [...chosen.values()];
  // forces in a unit disc; rest length from the average spacing of n points in it
  const P = list.map((x, k) => { const d = fib(k, n), r = Math.pow(0.08 + 0.92 * unit(`${x.id}#r`), 0.8); return [d[0] * r, d[1] * r * 0.5, d[2] * r]; });
  const L = 2.4 / Math.sqrt(Math.max(1, n)), kRep = L * L * 0.5, kSp = 0.12, grav = 0.02, T = n > 1 ? 150 : 0;
  for (let it = 0; it < T; it++) {
    const cap = 0.08 * (1 - it / T) + 0.004, D = P.map(() => [0, 0, 0]);
    for (let i = 0; i < n; i++) for (let j = i + 1; j < n; j++) {
      const dx = P[i][0] - P[j][0], dy = P[i][1] - P[j][1], dz = P[i][2] - P[j][2], d2 = dx * dx + dy * dy + dz * dz + 1e-5, k = kRep / (d2 * Math.sqrt(d2));
      D[i][0] += dx * k; D[i][1] += dy * k; D[i][2] += dz * k; D[j][0] -= dx * k; D[j][1] -= dy * k; D[j][2] -= dz * k;
    }
    for (const [i, j, w] of links) {
      const dx = P[j][0] - P[i][0], dy = P[j][1] - P[i][1], dz = P[j][2] - P[i][2], d = Math.hypot(dx, dy, dz) + 1e-6, k = (kSp * (d - L) * (0.5 + w)) / d;
      D[i][0] += dx * k; D[i][1] += dy * k; D[i][2] += dz * k; D[j][0] -= dx * k; D[j][1] -= dy * k; D[j][2] -= dz * k;
    }
    for (let i = 0; i < n; i++) {
      const d = D[i]; d[0] -= P[i][0] * grav; d[1] = (d[1] - P[i][1] * grav * 3) * 0.6; d[2] -= P[i][2] * grav;
      const m = Math.hypot(d[0], d[1], d[2]), s = m > cap ? cap / m : 1;
      P[i][0] += d[0] * s; P[i][1] += d[1] * s; P[i][2] += d[2] * s;
    }
  }
  const radii = P.map((p) => Math.hypot(p[0], p[1], p[2])).sort((a, b) => a - b), r95 = radii[Math.floor(radii.length * 0.95)] || 1;
  const sc = gal.radius / r95, tilt = (unit(`${gal.id}#tilt`) - 0.5) * 0.9;
  const pos = new Map(list.map((x, i) => {
    const [px, py, pz] = [P[i][0] * sc, P[i][1] * sc, P[i][2] * sc];
    return [x.id, add(gal.center, [px, py * Math.cos(tilt) - pz * Math.sin(tilt), py * Math.sin(tilt) + pz * Math.cos(tilt)])] as [string, Vec];
  }));
  return { pos, sibs: links.map(([i, j]) => [list[i].id, list[j].id, [...f[i].keys()].filter((x) => f[j].has(x)).sort((a, b) => f[j].get(b)! - f[j].get(a)! || a.localeCompare(b))]) };
}
/** Settled constellations per graph and view (the force layout runs once; colour and theme changes reuse it). */
const settledCache = new WeakMap<Graph, Map<string, Map<string, ReturnType<typeof constellation>>>>();
function settled(g: Graph, view: View, galaxy: Galaxy, list: GNode[], feats: Map<string, Map<string, number>>) {
  const byView = settledCache.get(g) ?? settledCache.set(g, new Map()).get(g)!, key = view;
  const byGal = byView.get(key) ?? byView.set(key, new Map()).get(key)!;
  return byGal.get(galaxy.id) ?? byGal.set(galaxy.id, constellation(galaxy, list, feats)).get(galaxy.id)!;
}

/** The golden core: hub k of n (largest first) nearer the centre. */
function corePos(k: number, n: number, R: number): Vec {
  const d = fib(k, n), r = n === 1 ? 0 : R * Math.sqrt((k + 0.5) / n);
  return [d[0] * r, d[1] * r * 0.8, d[2] * r];
}

/** What two indicators can share, as readable phrases with weights: the building blocks their definitions call, and how their
 *  rules enter and exit (pattern and level). `blocksWeigh` 2 makes shared blocks count double (indicators view); the rules view
 *  doubles the exit and level instead. Built from the graph's explicit edges only. */
function featuresOf(g: Graph, nodes: Map<string, GNode>, blocksWeigh: boolean): Map<string, Map<string, number>> {
  // weak ties every indicator has (listed-only ones included): the data it needs and where it plots
  const out = new Map<string, Map<string, number>>(), add = (id: string, k: string, w: number) => (out.get(id) ?? out.set(id, new Map()).get(id)!).set(k, w);
  const name = (id: string) => nodes.get(id)?.name ?? id;
  for (const e of g.edges) {
    if (e.type === "built_from") add(e.from, `built from ${name(e.to)}`, blocksWeigh ? 2 : 1);
    if (e.type === "enters_on" && e.to !== "pattern:no_exit") add(e.from, `enters: ${name(e.to).toLowerCase()}`, 1);
    if (e.type === "exits_on") add(e.from, e.to === "pattern:no_exit" ? "no exit of its own" : `exits: ${name(e.to).toLowerCase()}`, blocksWeigh ? 1 : 2);
    if (e.type === "uses_level") add(e.from, `level ${name(e.to)}`, blocksWeigh ? 1 : 2);
    if (e.type === "needs_data") add(e.from, `needs ${name(e.to).replace(/_/g, " ")}`, 1);
    if (e.type === "placed_on") add(e.from, name(e.to) === "price" ? "plots on price" : "own pane", 0.5);
  }
  return out;
}

export function layout(g: Graph, view: View, colourBy: ColourBy = "category", themeIn?: ThemeInput): Sky {
  const theme = skyTheme(themeIn), ACCENT = theme.accent, HUB = theme.mode === "light" ? theme.accent : theme.glow;
  const nodes = new Map(g.nodes.map((n) => [n.id, n]));
  const inds = g.nodes.filter((n) => n.kind === "indicator");
  const catColours = palette([...new Set(inds.map((n) => String(n.attrs.category)))].map((c) => ({ id: c, count: inds.filter((n) => n.attrs.category === c).length })), theme);
  // Colour · Rule: own rule in the ink (light) or near-white (dark), the generic rule in the accent, listed only muted
  const ruleColour: Record<string, Rgb> = { explicit: theme.plain, generic: theme.glow, listed_only: theme.muted };
  const colourOf = (n: GNode): Rgb => colourBy === "rule" ? ruleColour[String(n.attrs.rule_source)] ?? theme.plain : catColours.get(String(n.attrs.category)) ?? theme.plain;
  const stars: Star[] = [], links: Link[] = [];

  if (view === "indicators") {
    const usedBy = new Map<string, number>(), uses = new Map<string, number>();
    for (const e of g.edges) if (e.type === "built_from") { usedBy.set(e.to, (usedBy.get(e.to) ?? 0) + 1); uses.set(e.from, (uses.get(e.from) ?? 0) + 1); }
    const blocks = inds.filter((n) => usedBy.has(n.id)).sort((a, b) => usedBy.get(b.id)! - usedBy.get(a.id)! || a.id.localeCompare(b.id));
    const groups = new Map<string, Group>();
    for (const n of inds) if (!usedBy.has(n.id)) { const c = String(n.attrs.category); (groups.get(c) ?? groups.set(c, { id: c, name: c, members: [] }).get(c)!).members.push(n); }
    const galaxies = ring([...groups.values()], catColours);
    for (const gal of galaxies) gal.atCentre = blocks.filter((b) => String(b.attrs.category) === gal.id).length;
    const feats = featuresOf(g, nodes, true);
    for (const gal of galaxies) {
      const list = groups.get(gal.id)!.members, c = settled(g, view, gal, list, feats);
      for (const n of list) stars.push({ id: n.id, kind: "indicator", name: n.name, sub: gal.name, group: gal.id,
        pos: c.pos.get(n.id)!, size: 2.2 + 0.9 * Math.min(4, uses.get(n.id) ?? 0), color: colourOf(n), dim: !n.attrs.computed });
      for (const [a, b, shared] of c.sibs) links.push({ from: a, to: b, color: gal.color, arc: false, kind: "sib", shared });
    }
    const coreR = 9 + 2 * Math.sqrt(blocks.length);
    blocks.forEach((n, k) => stars.push({ id: n.id, kind: "indicator", name: n.name, sub: `building block · ${n.attrs.category}`, group: "core",
      pos: corePos(k, blocks.length, coreR), size: 2.4 + 0.35 * Math.sqrt(usedBy.get(n.id)!), color: HUB, dim: !n.attrs.computed, hub: true }));
    for (const e of g.edges) if (e.type === "built_from") links.push({ from: e.from, to: e.to, color: ACCENT, arc: true });
    return { stars, links, galaxies, core: { center: [0, 0, 0], radius: coreR, name: "Building blocks", count: blocks.length }, hubLabels: blocks.slice(0, 8).map((n) => n.id), theme, ringRadius: ringOf(galaxies) };
  }

  // Entry & exit: galaxies are entry patterns; listed-only indicators have no rules and stay in the Indicators view
  const entry = new Map<string, string>();
  for (const e of g.edges) if (e.type === "enters_on") entry.set(e.from, e.to);
  const groups = new Map<string, Group>();
  for (const n of inds) { const p = entry.get(n.id); if (p) (groups.get(p) ?? groups.set(p, { id: p, name: nodes.get(p)?.name ?? p, members: [] }).get(p)!).members.push(n); }
  const galaxies = ring([...groups.values()], palette([...groups.values()].map((x) => ({ id: x.id, count: x.members.length })), theme));
  const ruleFeats = featuresOf(g, nodes, false);
  for (const gal of galaxies) {
    const list = groups.get(gal.id)!.members, c = settled(g, view, gal, list, ruleFeats);
    for (const n of list) {
      const generic = n.attrs.rule_source === "generic";
      stars.push({ id: n.id, kind: "indicator", name: n.name, sub: `${n.attrs.category} · enters on ${gal.name.toLowerCase()}`, group: gal.id,
        pos: c.pos.get(n.id)!, size: generic ? 2.8 : 2.4, color: colourOf(n), dim: false, mark: generic });
    }
    for (const [a, b, shared] of c.sibs) links.push({ from: a, to: b, color: gal.color, arc: false, kind: "sib", shared });
  }
  const uses = new Map<string, number>();
  for (const e of g.edges) if (e.type === "uses_level") uses.set(e.to, (uses.get(e.to) ?? 0) + 1);
  const levels = g.nodes.filter((n) => n.kind === "level").sort((a, b) => (uses.get(b.id) ?? 0) - (uses.get(a.id) ?? 0) || Number(a.name) - Number(b.name));
  const coreR = 8 + 2 * Math.sqrt(levels.length);
  levels.forEach((n, k) => stars.push({ id: n.id, kind: "level", name: `Level ${n.name}`, sub: `common level · ${uses.get(n.id) ?? 0} rules`, group: "core",
    pos: corePos(k, levels.length, coreR), size: 2.4 + 0.3 * Math.sqrt(uses.get(n.id) ?? 0), color: HUB, dim: false, hub: true }));
  const seen = new Set<string>();
  for (const e of g.edges) if (e.type === "uses_level" && !seen.has(`${e.from}|${e.to}`)) { seen.add(`${e.from}|${e.to}`); links.push({ from: e.from, to: e.to, color: ACCENT, arc: true }); }
  return { stars, links, galaxies, core: { center: [0, 0, 0], radius: coreR, name: "Common levels", count: levels.length }, hubLabels: levels.map((n) => n.id), theme, ringRadius: ringOf(galaxies) };
}
