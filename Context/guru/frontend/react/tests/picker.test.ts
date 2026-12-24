import {afterEach, expect, it, vi} from 'vitest';
import {installPicker, matching} from '../src/services/picker';

vi.stubGlobal('matchMedia', () => ({matches: true}));
installPicker();
afterEach(() => { dispatchEvent(new Event('resize')); document.body.innerHTML = ''; });
const setup = (n: number) => {
  document.body.innerHTML = `<div data-settings-box><select aria-label="Stock"><option value="">Select a stock</option>${Array.from({length: n}, (_, i) => `<option value="v${i}">S${i}</option>`).join('')}</select></div>`;
  const select = document.querySelector('select')!, change = vi.fn(); select.addEventListener('change', change);
  select.dispatchEvent(new MouseEvent('mousedown', {bubbles: true, cancelable: true}));
  return {select, change};
};
const key = (k: string) => document.activeElement!.dispatchEvent(new KeyboardEvent('keydown', {key: k, bubbles: true, cancelable: true}));

it('puts names that start with the text first', () => {
  expect(matching([{label: 'XSPY'}, {label: 'SPY'}, {label: 'QQQ'}], 'sp').map(o => o.label)).toEqual(['SPY', 'XSPY']);
});
it('searches a long list and sets the real select once', () => {
  const {select, change} = setup(500), input = document.querySelector<HTMLInputElement>('.vpick input')!;
  expect(document.querySelectorAll('.vpick li').length).toBe(200);
  input.value = 's499'; input.dispatchEvent(new Event('input'));
  key('Enter');
  expect(select.value).toBe('v499'); expect(change).toHaveBeenCalledOnce(); expect(document.querySelector('.vpick')).toBeNull();
});
it('a short list has no search box; Escape closes it without a change', () => {
  const {select, change} = setup(3);
  expect(document.querySelector('.vpick input')).toBeNull();
  key('ArrowDown'); key('Escape');
  expect(document.querySelector('.vpick')).toBeNull(); expect(change).not.toHaveBeenCalled(); expect(document.activeElement).toBe(select);
});
it('a choice still counts when the page redrew while the list was open', () => {
  const {select} = setup(3); select.id = 'pick';
  const redrawn = select.cloneNode(true) as HTMLSelectElement, change = vi.fn(); redrawn.addEventListener('change', change);
  select.replaceWith(redrawn);
  document.querySelectorAll<HTMLElement>('.vpick li')[2].click();
  expect(redrawn.value).toBe('v1'); expect(change).toHaveBeenCalledOnce();
});
it('years open as a grid by decade: arrows move by row, typed digits find a year, the range is shaded', () => {
  const opts = (on: number) => Array.from({length: 30}, (_, i) => 1997 + i).map(y => `<option ${y === on ? 'selected' : ''}>${y}</option>`).join('');
  document.body.innerHTML = `<div data-settings-box><select data-metric-year="from">${opts(2000)}</select><select data-metric-year="to">${opts(2010)}</select></div>`;
  const select = document.querySelector('select')!, change = vi.fn(); select.addEventListener('change', change);
  select.dispatchEvent(new MouseEvent('mousedown', {bubbles: true, cancelable: true}));
  expect(document.querySelector('.vpick input')).toBeNull(); expect(document.querySelectorAll('.vpick li').length).toBe(30);
  expect(document.querySelector<HTMLElement>('.vpick li')!.style.gridColumnStart).toBe('8');
  expect(document.querySelectorAll('.vpick li.in').length).toBe(11);
  const on = () => document.querySelector('.vpick li.on')!.textContent;
  key('ArrowDown'); expect(on()).toBe('2010'); key('ArrowLeft'); expect(on()).toBe('2009');
  for (const d of '2015') key(d); expect(on()).toBe('2015');
  key('Enter'); expect(select.value).toBe('2015'); expect(change).toHaveBeenCalledOnce();
});
