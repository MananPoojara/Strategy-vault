import {expect, it} from 'vitest';
import {readFileSync} from 'node:fs';
import {futuresChoices, futuresLabel, futuresNote, futuresOnly, isFutures} from '../src/services/futures-markets';
import {instrumentControls} from '../src/services/instrument-controls';
const GOLD = 'Gold (Norgate &GC)', SP = 'S&P 500 (Norgate &SP)', pool = ['SPX', SP, GOLD, 'S&P 500 Index (Norgate $SPX)'].map(ticker => ({ticker}));
const names = (...a: Parameters<typeof futuresChoices>) => futuresChoices(...a).map(t => t.ticker);

it('offers only markets with a measured result', () => {
  expect(names({id: 'a'}, {a: [GOLD]}, pool)).toEqual([GOLD]);
  expect(names({id: 'b'}, {a: [GOLD]}, pool)).toEqual([]);
  expect(names({id: 'b', gate: {allowed: ['SPX', SP]}}, {}, pool)).toEqual([SP]);
  expect(names({id: 'a', gate: {allowed: [SP]}}, {a: [GOLD]}, pool)).toEqual([GOLD]);
});
it('keeps the market a link names, but never an index', () => {
  expect(names({id: 'a'}, {}, pool, GOLD)).toEqual([GOLD]);
  expect(names({id: 'a'}, {}, pool, 'SPX')).toEqual([]);
});
it('tells futures from indices and futures-only rules from mixed ones', () => {
  expect([isFutures(SP), isFutures('SPX'), isFutures('S&P 500 Index (Norgate $SPX)'), isFutures('')]).toEqual([true, false, false, false]);
  expect(futuresLabel(SP)).toBe('S&P 500 futures');
  expect([['futures'], ['futures', 'index'], []].map(allowed_types => futuresOnly({id: 'x', instrument_policy: {allowed_types}}))).toEqual([true, false, false]);
  expect(instrumentControls({allowed_types: ['futures']}).note).toContain('futures');
});
it('the settings row offers Futures and opens the chosen market', () => {
  const src = readFileSync('src/compat/runtime.js', 'utf8');
  expect(src).toContain("['futures','Futures',");
  expect(src).toContain("'strategy-futures'");
  expect(futuresNote('2020-09-11')).toContain('data ends 11/09/2020');
  expect(src).toContain('futuresChoices(chosen,FUTURES,TICK_ALL_US,S.tk).length)S.region'); // no market: the page is not switched to the US index engine
  // Buy & hold of a roll-adjusted series is withheld in the table, both charts and both downloads.
  for (const guard of ['noHold=isFutures(S.tk)', 'isFutures(st.tk)?undefined', 'isFutures(st.tk)?null:st.d.bh', 'isFutures(st.tk)?{b:null,note:noFuturesHold}', 'isFutures(STRAT.tk) ? undefined : yb[k]', "isFutures(S.tk)?'':'<label"]) expect(src).toContain(guard);
});
