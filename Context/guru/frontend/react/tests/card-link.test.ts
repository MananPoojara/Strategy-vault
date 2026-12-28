import {readFileSync} from 'node:fs';
import {expect, it} from 'vitest';

// The card's figures and the page its button opens must be the same run: same period, and no costs (the list never charges them).
it('opens the backtest on the period and costs the card shows', () => {
  const runtime = readFileSync('src/compat/runtime.js', 'utf8'), line = (start: string) => runtime.split('\n').find(x => x.startsWith(start))!;
  const S = {region: 'in', from: '2015-01-01', to: '', cost: '5', slip: '0.3', slip_on: '1', roll_on: '1'};
  const link = new Function('S', 'href', 'pristineMethod', 'PRISTINE_BOOK', `${line('const stratLink =')}\n${runtime.slice(runtime.indexOf('const appLink ='), runtime.indexOf('// Card stats (user layout'))};return appLink;`)(S, (_: string, st: object) => st, () => false, '');
  expect(link({v: {id: 'x'}, tk: 'NIFTY 50', region: 'in', w: {from: '2025-12-26', to: ''}})).toMatchObject({from: '2025-12-26', to: '', cost: '0', slip_on: '0', roll_on: '0'});
  expect(link({v: {id: 'x'}, tk: 'NIFTY 50', region: 'in', w: {from: '', to: ''}})).toMatchObject({from: '', to: ''});
});
