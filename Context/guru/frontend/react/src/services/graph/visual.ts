/** Node styling shared by 3D Cosmos and 2D Explorer: colour, size and opacity per node for a lens, market and filter mask.
 *  Colours come only from the theme tokens (styles.css), re-read when the theme changes. */
import {diverge, lensScale, lensSize, lensValue, parseColor, type Indexed, type Kind, type Lens, type Market, type RGB} from "./model";

export interface Tokens { bg: RGB; panel: RGB; ink: RGB; ink2: RGB; ink3: RGB; steel: RGB; rule: RGB; blue: RGB; chart: RGB; green: RGB; red: RGB; bh: RGB; dark: boolean }

export function readTokens(el: Element = document.documentElement): Tokens {
  const cs = getComputedStyle(el), c = (n: string, f: RGB) => parseColor(cs.getPropertyValue(n) || "", f);
  const bg = c("--bg", [255, 255, 255]);
  return {
    bg, panel: c("--panel", [246, 246, 246]), ink: c("--ink", [9, 9, 9]), ink2: c("--ink2", [95, 97, 102]), ink3: c("--ink3", [139, 141, 147]),
    steel: c("--steel", [185, 185, 186]), rule: c("--rule", [220, 220, 221]), blue: c("--blue", [47, 90, 143]), chart: c("--chart", [47, 90, 143]),
    green: c("--green", [46, 125, 79]), red: c("--red", [196, 60, 60]), bh: c("--bh", [176, 164, 138]),
    dark: (bg[0] * 299 + bg[1] * 587 + bg[2] * 114) / 1000 < 110,
  };
}

/** Base point size per kind (3D world units; the 2D view scales it). */
export const BASE_SIZE: Record<Kind, number> = {
  guru: 14, collection: 14, book: 5, method: 1.4, strategy: 2.2, primitive: 8, concept: 8, style: 8, holding_bucket: 7, direction: 7, verdict: 7, market: 9,
};
const LENSED: Kind[] = ["guru", "collection", "book", "strategy"];

export function galaxyIndex(ix: Indexed, i: number): number {
  const x = ix.g.nodes[i];
  if (x.kind === "guru" || x.kind === "collection") return i;
  const book = x.kind === "book" ? i : x.book ? ix.byId.get(x.book) : undefined;
  const gal = book !== undefined ? ix.g.nodes[book].galaxy : undefined;
  return gal ? ix.byId.get(gal) ?? -1 : -1;
}

export interface Styles { color: Float32Array; size: Float32Array; alpha: Float32Array }

export function computeStyles(ix: Indexed, lens: Lens, market: Market, mask: boolean[], t: Tokens): Styles {
  const n = ix.g.nodes.length, color = new Float32Array(n * 3), size = new Float32Array(n), alpha = new Float32Array(n);
  const palette = [t.blue, t.chart, t.green, t.bh, t.red, t.ink2];
  const hub: Partial<Record<Kind, RGB>> = {primitive: t.ink, concept: t.bh, style: t.green, holding_bucket: t.ink3, direction: t.ink3, verdict: t.ink3, market: t.blue};
  ix.g.nodes.forEach((x, i) => {
    let rgb: RGB, s = BASE_SIZE[x.kind];
    if (lens !== "kind" && LENSED.includes(x.kind)) {
      const v = lensScale(lensValue(x, lens, market), lens);
      rgb = v === null ? t.steel : diverge(v, t.red, t.steel, t.green);
      s *= lensSize(v);
    } else if (hub[x.kind]) rgb = hub[x.kind]!;
    else if (x.kind === "guru") rgb = t.blue;
    else if (x.kind === "collection") rgb = t.chart;
    else {
      const gi = galaxyIndex(ix, i);
      rgb = gi < 0 ? t.ink3 : palette[gi % palette.length];
      if (x.kind === "method") rgb = [Math.round((rgb[0] + t.ink3[0]) / 2), Math.round((rgb[1] + t.ink3[1]) / 2), Math.round((rgb[2] + t.ink3[2]) / 2)];
    }
    color[i * 3] = rgb[0] / 255; color[i * 3 + 1] = rgb[1] / 255; color[i * 3 + 2] = rgb[2] / 255;
    size[i] = s;
    alpha[i] = mask[i] ? 1 : 0.12;
  });
  return {color, size, alpha};
}

/** The selected node is drawn larger and never dimmed. */
export function withFocus(st: Styles, focus: number): Styles {
  if (focus < 0) return st;
  st.size[focus] = Math.max(st.size[focus] * 2.2, 10);
  st.alpha[focus] = 1;
  return st;
}

/** Linear interpolation of style arrays (transition frames). */
export function lerpStyles(a: Styles, b: Styles, k: number, out: Styles): Styles {
  for (let i = 0; i < b.color.length; i++) out.color[i] = a.color[i] + (b.color[i] - a.color[i]) * k;
  for (let i = 0; i < b.size.length; i++) {
    out.size[i] = a.size[i] + (b.size[i] - a.size[i]) * k;
    out.alpha[i] = a.alpha[i] + (b.alpha[i] - a.alpha[i]) * k;
  }
  return out;
}

export const ease = (k: number) => (k < 0.5 ? 4 * k * k * k : 1 - Math.pow(-2 * k + 2, 3) / 2);
export const reducedMotion = () => typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;
export const css = (c: RGB, a = 1) => `rgba(${c[0]},${c[1]},${c[2]},${a})`;

/** Edge layers for the 2D Explorer / Cosmos neighbourhood lines (ui/graph.json edge_types). */
export const EDGE_LAYERS: {id: string; label: string; types: string[]}[] = [
  {id: "structure", label: "Author · book · method", types: ["AUTHORED", "PUBLISHED_IN", "MEMBER_OF"]},
  {id: "primitive", label: "Indicators", types: ["USES_PRIMITIVE"]},
  {id: "concept", label: "Concepts", types: ["HAS_CONCEPT"]},
  {id: "style", label: "Styles", types: ["HAS_STYLE"]},
  {id: "direction", label: "Direction", types: ["TRADES_DIRECTION"]},
  {id: "market", label: "Markets tested", types: ["TESTED_IN"]},
];
