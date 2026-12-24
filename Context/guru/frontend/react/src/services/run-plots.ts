// The indicator lines the engine's rule decided on, as handed over with the run (backend plots.rs). Nothing is recalculated here.
import type {IndicatorThreshold, StrategyIndicator, StrategyIndicators} from "./strategy-indicators";

interface PlotLine {pane: string; label: string; values: (number | null)[]}
interface PlotLevel {pane: string; label: string; value: number; side: number}
interface RunPlots {entry_lag: number; lines: PlotLine[]; levels: PlotLevel[]}
interface PlotRun {dates?: string[]; plots?: RunPlots}
interface PlotTrade {dir?: number; legs?: number[][]}
/** Two decimals; four for values under 10, such as a currency's MACD. */
export const plotDecimals = (value: number) => Math.abs(value) < 10 ? 4 : 2;
const KIND: Record<string, IndicatorThreshold["kind"]> = {"1": "entry", "-1": "exit", "0": "reference"};

/** null when the engine sent no lines for this run, so the page falls back to its older overlays. */
export function runIndicators(run: unknown, displayDates?: readonly string[]): StrategyIndicators | null {
  const {dates, plots} = (run || {}) as PlotRun;
  if (!dates || !plots) return null;
  if (!plots.lines.length) return {status: "unsupported", series: [], note: "This strategy decides on price, dates or patterns only. It uses no indicator."};
  const at = new Map(dates.map((date, i) => [date, i])), used = new Set<string>();
  const series = plots.lines.map((line, i): StrategyIndicator => {
    const first = !used.has(line.pane); used.add(line.pane);
    return {key: `plot-${i}`, label: line.label, kind: "sma", placement: line.pane === "price" ? "price" : "pane", pane: line.pane, color: i % 4,
      thresholds: first ? plots.levels.filter(l => l.pane === line.pane).map(l => ({value: l.value, label: l.label, kind: KIND[l.side] || "reference"})) : [],
      points: (displayDates ?? dates).map(time => ({time, value: line.values[at.get(time) ?? -1] ?? null}))};
  });
  return {status: "ready", series, note: "These are the exact values the test used to make its decisions. Weekly and monthly candles show the value on their last trading day."};
}

/** What the indicators read when this trade was decided; null when that day lies outside the run or no line has a value. */
export function entryReading(run: unknown, trade: PlotTrade): {date: string; items: {label: string; value: number; rule: string}[]} | null {
  const {dates, plots} = (run || {}) as PlotRun, fill = trade.legs?.[0]?.[0];
  if (!dates || !plots?.lines.length || fill == null) return null;
  const i = fill - plots.entry_lag, seen = new Set<string>();
  const items = plots.lines.flatMap(line => {
    const value = line.values[i]; if (value == null) return [];
    const rule = seen.has(line.pane) ? "" : plots.levels.filter(l => l.pane === line.pane && (!l.side || l.side === trade.dir)).map(l => `${l.label.toLowerCase()} ${l.value}`).join(", ");
    seen.add(line.pane);
    return [{label: line.label, value, rule}];
  });
  return items.length ? {date: dates[i], items} : null;
}
