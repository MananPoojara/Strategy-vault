import { isPair } from "./foreign-model";
import type { Indicator, Market, Timeframe } from "./types";

export const MAX_PRICE_OVERLAYS = 4;
/** AmiBroker's own defaults as SV parameters (AFL function signatures; the @AB columns of AllIndicators_AB_vs_SV_Exploration.afl):
 *  only the keys that differ from SV's defaults or pick the AmiBroker variant. Supertrend mode 2 is the team's AmiBroker AFLs (crossed-band line); mode 1 the plain Supertrend AFL. */
/** Parameters a rule starts with when the indicator is picked: the research team's AFL settings (Supertrend 5 × 1, AmiBroker SMA of TR, (H+L)/2). */
export const PICK_DEFAULTS: Record<string, Record<string, number>> = { supertrend: { atr_length: 5, factor: 1, mode: 2, price: 0 } };
/** Bars ago a picked price line starts on: the team's AFLs read Supertrend as `Ref(ST, -1)` (Cross(Close, yesterday's line)).
 *  Its direction state is already that comparison, so it stays on 0. */
export const PICK_AGO: Record<string, number> = { supertrend: 1 };
/** A setting's name in a rule, as the Exit card and the AFLs call it. */
export const PARAM_NAMES: Record<string, Record<string, string>> = { supertrend: { atr_length: "Period", factor: "Multiplier", mode: "Calculation", price: "Avg Val" } };
export const AB_DEFAULTS: Record<string, Record<string, number>> = {
  rsi: { length: 14, variant: 2 }, stoch: { k: 14, smooth_k: 3, d: 3, variant: 0 }, cci: { length: 14 }, roc: { length: 12, variant: 0 },
  trix: { length: 9, variant: 1 }, dpo: { length: 20, variant: 0 }, bb: { length: 15, mult: 2, source: 0 },
  kc: { length: 15, mult: 2, atr_length: 15, basis_type: 1, source: 0, range: 0 }, envelope: { length: 15, percent: 2, exponential: 0 },
  mass_index: { ema: 9, length: 25 }, chaikin_osc: { fast: 9, slow: 14 }, asi: { limit: 100 }, swing_index: { limit: 100 }, tvi: { min_tick: 0.1 },
  beta: { length: 21, returns: 0 }, price_osc: { fast: 9, slow: 18, exponential: 1 }, apo: { fast: 9, slow: 18, exponential: 1 },
  eom: { variant: 1 }, percentrank: { variant: 1 }, supertrend: { mode: 2 },
};
export const MAX_PANES = 3;
/** Short ids read as the familiar abbreviation (SMA, RSI, MACD); longer ids keep the full name. */
export const shortName = (ind: Indicator) => (/^[a-z0-9]{2,6}$/.test(ind.id) ? ind.id.toUpperCase() : ind.name);

/** Matches name, id, TradingView and AmiBroker names; an empty query returns the list unchanged. */
export function searchIndicators(list: Indicator[], query: string): Indicator[] {
  const q = query.trim().toLowerCase();
  if (!q) return list;
  return list.filter((i) => [i.name, i.id, i.tv, i.ab].some((s) => s.toLowerCase().includes(q)));
}

/** Groups in catalogue (first-appearance) order. */
export function groupByCategory(list: Indicator[]): [string, Indicator[]][] {
  const groups = new Map<string, Indicator[]>();
  for (const i of list) groups.set(i.category, [...(groups.get(i.category) ?? []), i]);
  return [...groups];
}

/** Footprint files are per ticker and the catalogue cannot see them: the indicator stays addable and the engine answers needs_data where none exists. */
export const BREADTH_WHERE = "Breadth is counted for India on daily, weekly, monthly, quarterly and yearly bars; US breadth is daily only.";
export const ORDER_FLOW_NOTE = "Needs order-flow data (trades at bid/ask); shows Data needed until this instrument has a footprint file.";
export const ESTIMATED_NOTE = "Estimated, not actual trades: 1-minute futures from mid-2023, the daily candle before that.";
/** The engine names an order-flow indicator "(estimated)" when it can work without trades at bid/ask. */
export const orderFlowNote = (i: Pick<Indicator, "name">) => i.name.endsWith("(estimated)") ? ESTIMATED_NOTE : ORDER_FLOW_NOTE;
export const INTRADAY_NOTE = "Reads the 1-minute (indices) or 5-minute (stocks) candles inside each day; loaded for NIFTY 50, NIFTYBANK, NIFTYMIDCAPSELECT and the F&O stocks, on daily (D) bars.";
/** First matching rule wins (plan Task 7). */
export const FO_NOTE = "Uses the daily NSE F&O series (futures, open interest, option chain); available for the F&O indices (NIFTY 50, NIFTYBANK, NIFTYIT, NIFTYMIDCAPSELECT) and stocks, on the dates they were in F&O.";
export function availability(ind: Indicator, { market, hasVolume, tf, maxForeign }: { market: Market; hasVolume: boolean; tf: Timeframe; maxForeign?: number }): { ok: boolean; reason?: string } {
  const n = ind.needs;
  if (!ind.computed) return { ok: false, reason: ind.note || "Listed only; the engine does not compute it yet." };
  if (n.volume && !hasVolume) return { ok: false, reason: "Needs volume; this instrument has no volume in its data." };
  // India counts advances/declines over member stocks on any calendar timeframe (engine dyn_breadth); the US reads the NYSE daily file
  if (n.breadth && (market === "gl" || !["D", "W", "M", "Q", "Y"].includes(tf) || (market === "us" && tf !== "D"))) return { ok: false, reason: BREADTH_WHERE };
  if (n.order_flow) return tf === "D" ? { ok: true, reason: orderFlowNote(ind) } : { ok: false, reason: "Order-flow indicators use daily (D) bars only." };
  if (n.intraday && market !== "in") return { ok: false, reason: "Needs candles inside the day; these are loaded for India only." };
  if (n.intraday) return tf === "D" ? { ok: true, reason: INTRADAY_NOTE } : { ok: false, reason: "Intraday-based indicators use daily (D) bars only." };
  if (n.second_symbol) {
    if (!isPair(ind.id) || !Number.isInteger(maxForeign) || !(maxForeign! > 0)) return { ok: false, reason: ind.note || "Comparison instruments are not advertised by this engine yet." };
    if (tf !== "D") return { ok: false, reason: "Pair indicators use daily (D) values only." };
    return { ok: true, reason: "Choose a comparison instrument on the chart." };
  }
  // computed F&O indicators read the daily NSE F&O series (NIFTY 50 and NIFTYBANK); elsewhere the engine answers "needs contract data"
  if (n.derivatives && ind.computed && market === "in" && !(n.intraday || n.fundamentals || n.onchain || n.order_book)) return { ok: true, reason: FO_NOTE };
  if (n.intraday || n.fundamentals || n.derivatives || n.onchain || n.order_book)
    return { ok: false, reason: ind.note || (n.order_book ? "Needs order-book (depth) data; not available yet." : "Needs data Strategy Vault does not have yet.") };
  return { ok: true };
}
