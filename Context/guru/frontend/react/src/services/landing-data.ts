import type { LandingModel } from "../state/store";
/** data/landing.json: the landing page's own figures, written at each release from the full library by scripts/landing-snapshot.mjs.
 *  With it the page needs none of the library files (about 17 MB); without it the page loads the library as before. */
export interface LandingData extends LandingModel {
  schema: 1;
  proof: { books: number; authors: number; coded: number; tested: number };
}
export function readLandingData(v: unknown): LandingData | null {
  const d = v as Partial<LandingData> | null;
  const ok = d?.schema === 1 && Array.isArray(d.covers) && d.covers.length > 0 && Array.isArray(d.faces) && typeof d.asOf === "string"
    && [d.proof?.books, d.proof?.authors, d.proof?.coded, d.proof?.tested].every((n) => Number.isInteger(n) && n! > 0);
  return ok ? (d as LandingData) : null;
}
let request: Promise<LandingData | null> | undefined, loaded: LandingData | null = null;
export const landingData = () => (request ??= fetch("data/landing.json").then((r) => (r.ok ? r.json() : null)).then((v) => (loaded = readLandingData(v))).catch(() => null));
/** The previous landing page (/?home=old, ?look=) always reads the full library. */
export const oldLanding = () => { const q = new URLSearchParams(location.search); return q.get("home") === "old" || q.has("look"); };
/** True once the landing page can be drawn without the library. */
export const landingIsLight = () => !!loaded && !oldLanding();
