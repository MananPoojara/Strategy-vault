import {expect, it} from 'vitest';
import {readFileSync} from 'node:fs';
const src = readFileSync('src/compat/runtime.js', 'utf8');
const controls = src.slice(src.indexOf('function marketControls('), src.indexOf('function varyingControls('));

it('the settings row has one Run on switch and leaves positions to the settings popup (user 23 Dec 2026)', () => {
  for (const kind of ['index', 'etf', 'basket', 'stock']) expect(controls).toContain(`['${kind}',`);
  expect(controls).toContain('data-kind-panel');
  expect(src).not.toContain('data-position-choice');
});
