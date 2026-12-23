import {expect, it} from 'vitest';
import {drawPoints, niceTicks, underwaterFacts, yearFacts} from '../src/services/backtest-layout';

it('underwater facts: worst fall, longest spell from peak to recovery, and today', () => {
  const dates = ['2020-01-01', '2020-01-02', '2020-01-03', '2020-01-04', '2020-01-05', '2020-01-10'];
  expect(underwaterFacts(dates, [0, -.1, 0, 0, -.05, -.02])).toEqual({worst: -.1, worstDate: '2020-01-02', below: .5, longest: 6, from: '2020-01-04', to: '2020-01-10', open: true, now: -.02});
  expect(underwaterFacts(['2020-01-01', '2020-01-02'], [0, 0])).toMatchObject({worst: 0, longest: 0, below: 0, now: 0});
});
it('a long series keeps its lowest day when thinned for drawing', () => {
  const vals = Array.from({length: 7000}, (_, i) => i === 4321 ? -1 : -.1);
  const kept = drawPoints(vals);
  expect(kept).toContain(4321); expect(kept.length).toBeLessThan(1000); expect(kept.at(-1)).toBe(6999);
});
it('axis steps are round and include zero', () => {
  expect(niceTicks(-.42, 0).map(v => +v.toFixed(4))).toEqual([-.4, -.3, -.2, -.1, 0]);
  expect(niceTicks(-.52, .76).map(v => +v.toFixed(4))).toEqual([-.5, -.25, 0, .25, .5, .75]);
});
it('year facts count profit years and years ahead of buy and hold', () => {
  expect(yearFacts([{label: '1', a: .1, b: .2}, {label: '2', a: -.1, b: -.3}, {label: '3', a: 0, b: .1}])).toMatchObject({up: 1, beat: 1, count: 3, best: {label: '1'}, worst: {label: '2'}});
});
