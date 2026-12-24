import {expect, it} from 'vitest';
import {paramText, paramView} from '../src/services/param-labels';

const view = (key: string, label: string, min: number, max: number, def = min, step = 1) => paramView({key, label, min, max, def, step});
const texts = (v: ReturnType<typeof view>) => v.choices?.map(c => `${c.value}=${c.text}`);

it('the side number becomes Long Only | Short Only | Both, whatever the numbers mean in the label', () => {
  for (const label of ['Side: 0 both, 1 long only, -1 short only', 'Sides traded: 0 = both as printed, 1 = long side only, -1 = short side only'])
    expect(texts(view('side', label, -1, 1))).toEqual(['1=Long Only', '-1=Short Only', '0=Both']);
  expect(texts(view('side', 'Sides: 0 = long and short (book), 1 = long only, 2 = short only', 0, 2))).toEqual(['1=Long Only', '2=Short Only', '0=Both']);
  expect(texts(view('side', '1 = long only (default 0: long and short)', 0, 1))).toEqual(['1=Long Only', '0=Both']);
  expect(paramText({key: 'side', label: 'Side: 0 both, 1 long only, -1 short only', def: 0, min: -1, max: 1, step: 1}, 1)).toBe('Long Only');
});
it('reverse becomes On | Off only where 1 means reverses', () => {
  expect(view('reverse', 'Opposite signal reverses (1) or is ignored (0)', 0, 1)).toEqual({name: 'Reverse on opposite signal', choices: [{value: 1, text: 'On'}, {value: 0, text: 'Off'}]});
  expect(texts(view('reverse', 'Opposite entry: 0 = exit (reading), 1 = reverse into it', 0, 1))).toEqual(['0=Exit', '1=Reverse into it']);
});
it('a number the label does not explain stays a number', () => {
  expect(view('n', 'Bars each side of a fractal', 1, 5).choices).toBeNull();
  expect(view('slow', "%K slowing (1 = none; 5 = 'A' version; 3 = comparison 5)", 1, 5).choices).toBeNull();
  expect(view('thrust', 'TRIN change % vs yesterday', 10, 60, 30, 5).choices).toBeNull();
  expect(view('hold', 'Exit on the close after N bars', 1, 20).name).toBe('Hold for (bars)');
  expect(view('fri', 'Trade Fridays', 0, 1)).toEqual({name: 'Trade Fridays', choices: [{value: 1, text: 'On'}, {value: 0, text: 'Off'}]});
});
