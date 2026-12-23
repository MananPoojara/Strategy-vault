import {expect, it} from 'vitest';
import {drawPoints, niceTicks} from '../src/services/backtest-layout';

it('a long series keeps its lowest day when thinned for drawing', () => {
  const vals = Array.from({length: 7000}, (_, i) => i === 4321 ? -1 : -.1);
  const kept = drawPoints(vals);
  expect(kept).toContain(4321); expect(kept.length).toBeLessThan(1000); expect(kept.at(-1)).toBe(6999);
});
it('axis steps are round and include zero', () => {
  expect(niceTicks(-.42, 0).map(v => +v.toFixed(4))).toEqual([-.4, -.3, -.2, -.1, 0]);
  expect(niceTicks(-.52, .76).map(v => +v.toFixed(4))).toEqual([-.5, -.25, 0, .25, .5, .75]);
});
