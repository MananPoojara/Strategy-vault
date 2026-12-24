import {expect, it} from 'vitest';
import {entryReading, runIndicators} from '../src/services/run-plots';
import {indicatorControlsHTML} from '../src/services/strategy-indicator-charts';

const run = {dates: ['2020-01-01', '2020-01-02', '2020-01-03'], plots: {entry_lag: 1,
  lines: [{pane: 'price', label: 'EMA(21)', values: [null, 100, 101]}, {pane: 'MACD', label: 'MACD(8, 17)', values: [null, 0.5, 0.7]}, {pane: 'MACD', label: 'Signal(9)', values: [null, 0.4, 0.6]}],
  levels: [{pane: 'MACD', label: 'Buy above', value: 0, side: 1}, {pane: 'MACD', label: 'Sell short below', value: 0, side: -1}]}};

it('draws the engine lines as sent, two MACD lines in one pane, and never fills a missing day', () => {
  const r = runIndicators(run, ['2020-01-02', '2020-01-09'])!;
  expect(r.series.map(s => [s.placement, s.pane, s.points.map(p => p.value)])).toEqual([['price', 'price', [100, null]], ['pane', 'MACD', [0.5, null]], ['pane', 'MACD', [0.4, null]]]);
  expect(r.series[1].thresholds.length).toBe(2); expect(r.series[2].thresholds.length).toBe(0);
  expect(indicatorControlsHTML(r).match(/data-indicator-pane="MACD"/g)?.length).toBe(1);
});
it('reads the values of the bar that decided the entry, with the level of the traded side', () => {
  expect(entryReading(run, {dir: 1, legs: [[2, 105, 1]]})).toEqual({date: '2020-01-02', items: [{label: 'EMA(21)', value: 100, rule: ''}, {label: 'MACD(8, 17)', value: 0.5, rule: 'buy above 0'}, {label: 'Signal(9)', value: 0.4, rule: ''}]});
  expect(entryReading(run, {dir: 1, legs: [[0, 105, 1]]})).toBeNull();
});
it('falls back when the engine sent nothing and says so when the rule uses no indicator', () => {
  expect(runIndicators({dates: run.dates})).toBeNull();
  expect(runIndicators({dates: run.dates, plots: {entry_lag: 0, lines: [], levels: []}})!.note).toContain('uses no indicator');
});
