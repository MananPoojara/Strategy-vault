// Long and short trades of one run, shown separately (user 24 Dec 2026). Display only: the engine's own trades are filtered and its
// own closed-trade formulas (backend main.rs, conclusion stats) repeated. Account figures (CAGR, drawdown) need the daily equity of
// both sides together, so they are left out here instead of being estimated.
import {bookedAccount} from "./backtest-layout";

export type Side = "long" | "short";
interface Trade {dir?: number; open?: boolean; entry?: string; exit?: string; ret?: number; ret_full_precision?: number; accounting?: {gross_ret?: unknown}}
export interface SideRun {stats: Record<string, unknown>; gross_stats?: Record<string, unknown>; trades: Trade[]; dates?: string[]; equity?: number[]; trades_page?: unknown}
const fin = (v: unknown): v is number => typeof v === "number" && Number.isFinite(v);
const sum = (xs: number[]) => xs.reduce((a, b) => a + b, 0);

/** The engine's closed-trade statistics for these trades; null when a return or date is missing. */
export function tradeStats(trades: Trade[], basis: "net" | "gross" = "net"): Record<string, number> | null {
  const closed = trades.filter(t => !t.open), n = closed.length;
  const rets = closed.map(t => basis === "gross" ? t.accounting?.gross_ret : t.ret_full_precision ?? t.ret);
  const days = closed.map(t => Math.max(1, (Date.parse(t.exit || "") - Date.parse(t.entry || "")) / 864e5));
  if (!n || !rets.every(fin) || !days.every(fin)) return null;
  const r = rets as number[], wins = r.filter(x => x > 0), losses = r.filter(x => x <= 0), avg = sum(r) / n, hold = sum(days) / n;
  const out: Record<string, number> = {trades: n, win_rate: wins.length / n, net_profit: sum(r), avg_trade: avg, avg_net_pnl: avg, best: Math.max(...r), worst: Math.min(...r), avg_hold_days: hold, monthly_thickness: avg / hold * 30};
  if (wins.length) out.avg_win = sum(wins) / wins.length;
  if (losses.length) out.avg_loss = sum(losses) / losses.length;
  if (out.avg_loss) { out.expectancy_ratio = avg / -out.avg_loss; if (wins.length) out.payoff = out.avg_win / -out.avg_loss; }
  return out;
}

/** The run's long and short halves, or null when it traded one way, or when the same sums over all trades miss the engine's own totals. */
export function tradeSides<T extends SideRun>(d: T, mode: "fixed" | "compound", weight: number): Record<Side, T & {booked: number[]}> | null {
  if (d.trades_page || !d.trades?.length || d.trades.some(t => t.dir !== 1 && t.dir !== -1)) return null;
  const all = tradeStats(d.trades), near = (k: string, by: number) => fin(d.stats[k]) && Math.abs(all![k] - (d.stats[k] as number)) <= by;
  if (!all || !near("trades", 0) || !near("win_rate", 2e-6) || !near("net_profit", 1e-5) || !near("avg_hold_days", 1e-5)) return null;
  const half = (dir: number) => {
    const trades = d.trades.filter(t => t.dir === dir), stats = tradeStats(trades), booked = bookedAccount({dates: d.dates, trades}, mode, weight);
    return stats && booked ? {...d, trades, stats, gross_stats: tradeStats(trades, "gross") || {}, booked} : null;
  };
  const long = half(1), short = half(-1);
  return long && short ? {long, short} : null;
}
