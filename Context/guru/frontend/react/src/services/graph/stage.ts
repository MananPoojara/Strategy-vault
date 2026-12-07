/* The cosmos stage's own settings: Light | Dark (follows the site theme unless the viewer overrides it; kept in
   localStorage) and full screen (the Fullscreen API on the stage, or a fixed-position fallback where the API is missing). */
import { mix, type RGB } from "./model";
import type { Tokens } from "./visual";

export type StagePref = "auto" | "light" | "dark";
export const STAGE_PREF_KEY = "kg-stage-theme";

export function readStagePref(): StagePref {
  try { const v = localStorage.getItem(STAGE_PREF_KEY); return v === "light" || v === "dark" ? v : "auto"; } catch { return "auto"; }
}
export function writeStagePref(p: StagePref): void {
  try { if (p === "auto") localStorage.removeItem(STAGE_PREF_KEY); else localStorage.setItem(STAGE_PREF_KEY, p); } catch { /* storage blocked: the choice lasts for this visit */ }
}
/** Light or dark for the stage: the override, else the site theme. */
export const stageDark = (siteDark: boolean, pref: StagePref) => (pref === "auto" ? siteDark : pref === "dark");
/** Choosing the mode the site theme already gives clears the override, so the stage follows the theme again. */
export const prefFor = (siteDark: boolean, choice: "light" | "dark"): StagePref => ((choice === "dark") === siteDark ? "auto" : choice);

const NIGHT: RGB = [3, 5, 10], WHITE: RGB = [255, 255, 255];
/** Theme tokens for the stage. Unchanged when the stage follows the site; otherwise the same theme hues on a derived
 *  canvas: night from the theme's ink (a deep tinted navy), paper from its background (an off-white). */
export function stageTokens(t: Tokens, pref: StagePref): Tokens {
  const dark = stageDark(t.dark, pref);
  if (dark === t.dark) return t;
  if (dark) {
    const bg = mix(t.ink, NIGHT, 0.45);
    return {...t, bg, panel: mix(bg, WHITE, 0.06), ink: mix(t.bg, WHITE, 0.4), ink2: mix(t.steel, WHITE, 0.3), ink3: mix(t.ink3, WHITE, 0.25),
      steel: mix(t.ink2, NIGHT, 0.45), rule: mix(bg, WHITE, 0.14), blue: mix(t.blue, WHITE, 0.25), dark: true};
  }
  const bg = mix(t.ink, WHITE, 0.95);
  return {...t, bg, panel: mix(t.ink, WHITE, 0.985), ink: mix(t.bg, NIGHT, 0.2), ink2: mix(t.bg, t.ink2, 0.55), ink3: mix(t.bg, t.ink3, 0.6),
    steel: mix(t.ink, WHITE, 0.8), rule: mix(t.ink, WHITE, 0.88), blue: mix(t.blue, t.bg, 0.35), chart: mix(t.chart, t.bg, 0.3), dark: false};
}
/** The site's surface variables, re-pointed at the stage tokens so the floating search, bar, drawer and card match the
 *  stage when it differs from the site theme. Empty when the stage follows the site. */
export function stageVars(t: Tokens, s: Tokens): Record<string, string> {
  if (s === t) return {};
  const c = (x: RGB) => `rgb(${x[0]} ${x[1]} ${x[2]})`;
  return {"--bg": c(s.bg), "--panel": c(s.panel), "--card": c(s.panel), "--ink": c(s.ink), "--ink2": c(s.ink2), "--ink3": c(s.ink3), "--steel": c(s.steel),
    "--rule": c(s.rule), "--blue": c(s.blue), "--hover": c(mix(s.panel, s.ink, 0.07)), "--red": c(s.red), "--green": c(s.green)};
}

// ---------------------------------------------------------------- full screen

export type FullMode = "" | "api" | "css";
type FsDoc = Document & {webkitFullscreenElement?: Element | null; webkitExitFullscreen?: () => Promise<void> | void};
type FsEl = HTMLElement & {webkitRequestFullscreen?: () => Promise<void> | void};
export const fullscreenElement = (d: Document = document) => d.fullscreenElement ?? (d as FsDoc).webkitFullscreenElement ?? null;
/** Full screen on `el`: the Fullscreen API when the browser has it ("api"), else the fixed-position fallback ("css"). */
export async function enterFull(el: HTMLElement): Promise<FullMode> {
  const e = el as FsEl, req = e.requestFullscreen?.bind(e) ?? e.webkitRequestFullscreen?.bind(e);
  if (req) { try { await req(); return "api"; } catch { /* refused (no user gesture, iframe): fall back */ } }
  return "css";
}
export async function exitFull(mode: FullMode, d: Document = document): Promise<void> {
  if (mode !== "api" || !fullscreenElement(d)) return;
  const x = d.exitFullscreen?.bind(d) ?? (d as FsDoc).webkitExitFullscreen?.bind(d);
  try { await x?.(); } catch { /* already out */ }
}
