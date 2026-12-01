import { portfolioIdentity } from "./portfolio-model";
import { MAX_PANES, MAX_PRICE_OVERLAYS } from "./catalogue";
import { canonicalJson, newStrategySpec } from "./spec-model";
import { withSideExits } from "./execution-model";
import { autoPivotPeriod, PERIOD_LEVELS } from "./bars";
import { amibrokerChoices } from "./ParamsDialog";
import type { EditorState } from "./SavedStrategies";
import type { LabQuery } from "./url-state";
import type { Chip } from "./Workbench";
import type { ChartRange, Indicator, LabStrategy, Market, SavedMarket, Spec } from "./types";

export interface LabState {
  market: Market; ticker: string; tf: string; range: ChartRange; spec: Spec; chips: Chip[];
  placements: Record<string, "price" | "pane">; nextChip: number; row: LabStrategy | null;
  lastRun: string | null; tried: number;
}
export type LabAction =
  | { type: "market"; market: Market } | { type: "ticker"; ticker: string } | { type: "tf"; tf: string } | { type: "range"; range: ChartRange }
  | { type: "spec"; spec: Spec } | { type: "open"; row: LabStrategy | null; spec: Spec } | { type: "row"; row: LabStrategy }
  | { type: "chip-add"; indicator: Indicator } | { type: "chip-set"; key: string; params: Record<string, number> } | { type: "chip-remove"; key: string }
  | { type: "chip-vs"; key: string; vs?: string } | { type: "chip-look"; key: string; looks: Chip["looks"] } | { type: "chip-tf"; key: string; tf?: string } | { type: "chip-levels"; key: string; levels?: number[] }
  | { type: "ran"; key: string; combos: number } | { type: "tried"; n: number };

export const runKey = (spec: Spec, market: SavedMarket, ticker: string) => canonicalJson([spec, market, spec.portfolio?portfolioIdentity(spec):ticker]);

/** The page passes regionFallback only when the hash has no `region` (then the research pages' region wins). */
export function initialLabState(q: LabQuery, regionFallback?: string): LabState {
  const market: Market = regionFallback === "us" ? "us" : q.region;
  return { market, ticker: q.tk, tf: q.tf, range: q.range, spec: newStrategySpec(), chips: [], placements: {}, nextChip: 1, row: null, lastRun: null, tried: 0 };
}

export function labReducer(state: LabState, action: LabAction): LabState {
  switch (action.type) {
    case "market":
      return action.market === state.market ? state : { ...state, market: action.market, ticker: "", chips: [], placements: {}, row: null, lastRun: null };
    case "ticker": return { ...state, ticker: action.ticker, lastRun: null };
    // pivots left on TradingView's Auto period follow the chart: monthly levels on 1D, yearly above it
    case "tf": return { ...state, tf: action.tf, chips: state.chips.map((c) => (PERIOD_LEVELS[c.id] && c.params?.period === autoPivotPeriod(state.tf) ? { ...c, params: { ...c.params, period: autoPivotPeriod(action.tf) } } : c)) };
    case "range": return { ...state, range: action.range };
    // every spec entering the editor has its Supertrend exits on its own side (execution-model withSideExits)
    case "spec": return { ...state, spec: withSideExits(action.spec) };
    case "open": return { ...state, row: action.row, spec: withSideExits(action.spec), lastRun: null };
    case "row": return { ...state, row: action.row };
    case "chip-add": {
      const { indicator } = action;
      const key = `c${state.nextChip}`;
      // a chart indicator starts on AmiBroker's calculation too (the user can change it), so it matches a new rule's
      const params = { ...Object.fromEntries(indicator.params.map((p) => [p.key, p.default])), ...amibrokerChoices(indicator) };
      if (PERIOD_LEVELS[indicator.id] && "period" in params) params.period = autoPivotPeriod(state.tf); // TradingView: Pivots Timeframe Auto
      let chips = [...state.chips, { key, id: indicator.id, params }];
      const placements = { ...state.placements, [key]: indicator.placement };
      const cap = indicator.placement === "price" ? MAX_PRICE_OVERLAYS : MAX_PANES;
      const same = chips.filter((c) => placements[c.key] === indicator.placement);
      if (same.length > cap) chips = chips.filter((c) => c.key !== same[0].key);
      return { ...state, chips, placements, nextChip: state.nextChip + 1 };
    }
    case "chip-set": return { ...state, chips: state.chips.map((c) => (c.key === action.key ? { ...c, params: action.params } : c)) };
    case "chip-vs": return { ...state, chips: state.chips.map((c) => c.key === action.key ? { ...c, vs: action.vs } : c) };
    case "chip-levels": return { ...state, chips: state.chips.map((c) => (c.key === action.key ? { ...c, levels: action.levels } : c)) };
    case "chip-tf": return { ...state, chips: state.chips.map((c) => (c.key === action.key ? { ...c, tf: action.tf } : c)) };
    case "chip-look": return { ...state, chips: state.chips.map((c) => (c.key === action.key ? { ...c, looks: action.looks } : c)) };
    case "chip-remove": return { ...state, chips: state.chips.filter((c) => c.key !== action.key) };
    case "ran": return { ...state, lastRun: action.key, tried: state.tried + 1 };
    case "tried": return { ...state, tried: state.tried + action.n };
  }
}

export function editorState(state: LabState, market: SavedMarket): EditorState {
  const ticker=state.spec.portfolio?portfolioIdentity(state.spec):state.ticker;
  // a saved row is compared as the editor shows it (its Supertrend exits set by side), so opening an old one is not an edit
  const unchanged = !!state.row && state.row.instrument === ticker && canonicalJson(withSideExits(state.row.spec)) === canonicalJson(state.spec);
  return { spec: state.spec, market, ticker, row: state.row, unchanged,
    ranFresh: state.lastRun === runKey(state.spec, market, state.ticker) };
}
