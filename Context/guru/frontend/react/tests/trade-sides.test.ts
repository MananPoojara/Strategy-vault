import {expect, it} from 'vitest';
import {tradeSides, tradeStats} from '../src/services/trade-sides';

const trade = (dir: number, entry: string, exit: string, ret: number, open = false) => ({dir, entry, exit, ret, open, accounting: {gross_ret: ret + 0.001}});
const trades = [trade(1, '2020-01-01', '2020-01-03', 0.1), trade(-1, '2020-01-03', '2020-01-06', -0.04), trade(1, '2020-01-06', '2020-01-06', -0.02), trade(-1, '2020-01-07', '2020-01-08', 0.5, true)];
const run = {dates: ['2020-01-01', '2020-01-03', '2020-01-06', '2020-01-07', '2020-01-08'], trades, stats: {trades: 3, win_rate: 0.333333, net_profit: 0.04, avg_hold_days: 2} as Record<string, unknown>};

it('repeats the engine formulas on closed trades only; a same-day trade counts one day', () => {
  const s = tradeStats(trades)!;
  expect(s.trades).toBe(3); expect(s.net_profit).toBeCloseTo(0.04); expect(s.avg_hold_days).toBe(2); expect(s.avg_loss).toBeCloseTo(-0.03);
  expect(s.expectancy_ratio).toBeCloseTo((1 / 3 * 0.1 - 2 / 3 * 0.03) / 0.03); expect(s.monthly_thickness).toBeCloseTo(0.04 / 3 / 2 * 30);
  expect(tradeStats([trades[0]])).not.toHaveProperty('payoff'); // no losing trade: the ratio stays unavailable
});
it('splits a two-way run; the halves add up and keep the account curve', () => {
  const s = tradeSides(run, 'fixed', 1)!;
  expect(s.long.trades.length).toBe(2); expect(s.short.trades.length).toBe(2); expect(s.short.stats.trades).toBe(1);
  expect((s.long.stats.net_profit as number) + (s.short.stats.net_profit as number)).toBeCloseTo(0.04);
  expect(s.long.booked.at(-1)).toBeCloseTo(1.08); expect(s.long.stats).not.toHaveProperty('max_dd');
});
it('offers no split for a one-way run, a paged run, or when the engine totals disagree', () => {
  expect(tradeSides({...run, trades: trades.filter(t => t.dir > 0), stats: {trades: 2, win_rate: 0.5, net_profit: 0.08, avg_hold_days: 1.5}}, 'fixed', 1)).toBeNull();
  expect(tradeSides({...run, trades_page: {total: 9}}, 'fixed', 1)).toBeNull();
  expect(tradeSides({...run, stats: {...run.stats, net_profit: 0.05}}, 'fixed', 1)).toBeNull();
});
