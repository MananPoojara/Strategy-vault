/** Which stocks the breadth rules count (Mahek BR01-05 P1): by default an Indian index counts its own members by date (NIFTY 50
 *  for a stock); here a single-instrument test can count another C&P list instead, e.g. trade BANKNIFTY on Midcap 100 breadth.
 *  Writes execution.breadth (engine dyn_breadth::pick); a portfolio always counts its own universe, so it is not offered there. */
import type { Catalogue, Spec } from "./types";
import { setExecution } from "./spec-model";

/** The dated C&P member lists the engine can count, as [id, name]. */
export const breadthBaskets = (c: Catalogue): [string, string][] =>
  (c.portfolio?.baskets ?? []).filter((b) => b.membership_kind === "dated_aux" && /^[a-z0-9]+_cp$/.test(b.id))
    .map((b) => [b.id, (b.label ?? b.id).replace(/ \(members by date\)$/, "")]);

/** The stocks breadth counts on this instrument, as the engine picks them (dyn_breadth::list_for): its own index's list, else NIFTY 50. */
export function breadthCounted(c: Catalogue, ticker: string): string {
  const plain = (s: string) => s.replace(/\s/g, "").toUpperCase();
  const own = breadthBaskets(c).find(([, name]) => plain(name) === plain(ticker));
  if (own) return `${own[1]} members, by date`;
  return `NIFTY 50 members, by date${/^NIFTY/i.test(ticker) ? ` (no member list for ${ticker} yet)` : ""}`;
}

/** Whether any rule reads an indicator built on market breadth. */
export function usesBreadth(spec: Spec, c: Catalogue): boolean {
  const ids = new Set(c.indicators.filter((i) => i.needs.breadth).map((i) => i.id));
  let hit = false;
  JSON.stringify(spec, (k, v) => { if (k === "s" && typeof v === "string" && ids.has(v)) hit = true; return v; });
  return hit;
}

export function BreadthBasket({ spec, catalogue, ticker, onChange }: { spec: Spec; catalogue: Catalogue; ticker: string; onChange(spec: Spec): void }) {
  const lists = breadthBaskets(catalogue), value = spec.execution?.breadth ?? "";
  if (!lists.length) return null;
  return <label className="lab-breadth-basket" data-lab-breadth-basket>
    <span>Breadth counted over</span>
    <select aria-label="Breadth basket" value={value} onChange={(e) => onChange(setExecution(spec, { breadth: e.target.value || undefined }))}>
      <option value="">Default: {breadthCounted(catalogue, ticker)}</option>
      {lists.map(([id, name]) => <option key={id} value={id}>{name} members, by date</option>)}
    </select>
  </label>;
}
