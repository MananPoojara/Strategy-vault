import {readdirSync, readFileSync, statSync} from 'node:fs';
import {expect, it, vi} from 'vitest';
import {libraryProgress, definitionSignature} from '../src/services/library-progress';
import {linkedBookBacktestCount, measuredWindow} from '../src/services/library-count-context';
import {loadPageCopy, pageShareLibrary, pageSnapshot, UNREAD_SHARE_FIELDS} from '../src/services/page-copies';

const defs = ['a', 'b'].map(id => ({id, book: 'one', family: id, status: 'live', rules: ['E|Buy ' + id], instrument_policy: {allowed_types: ['index']}}));
const row = (id: string, over = {}) => ({variant_id: id, book_id: 'one', method_id: 'one:' + id, author_id: 'x', market: 'india', instrument: 'NIFTY 50', result_status: 'available',
  run_settings: {from: '', to: '', cost: '0'}, execution: {cost: '0', slippage: '0', rollover: '0', research_mode: ''}, evidence: {summary_sha256: 'f'.repeat(64), from: 'full available history'}, ...over});
const full = {schema_version: 1, as_of: '2026-12-25', release: {head: 'abc'}, catalogue_variant_ids: ['a', 'b'], source_reviews: [], approved_source_book_links: [],
  authors: [{id: 'x', name: 'X', books: [{id: 'one', title: 'One', strategies_found: 2, backtested_strategies: 1}]}], strategy_methods: [{method_id: 'one:a', book_id: 'one', author_id: 'x', variant_ids: ['a']}],
  catalogue_rule_signatures: Object.fromEntries(defs.map(d => [d.id, definitionSignature(d)])),
  measured_backtests: [row('a'), row('a', {instrument: 'SPY', market: 'us', run_settings: {from: '2010-01-01', to: '2020-09-11'}, execution: {cost: '0.1', slippage: '0', rollover: '0'}}), row('b', {evidence: ''})]};
const page = pageSnapshot(full, 'Fri, 25 Dec 2026 05:04:57 GMT');

it('the short copy gives the same counts, links and windows as the full file', () => {
  const a = libraryProgress(defs, full), b = libraryProgress(defs, page);
  expect(a.current).toBe(true); expect(b.current).toBe(true);
  expect(b.totals).toEqual(a.totals); expect(b.book('one')).toEqual(a.book('one')); expect(b.backtestedStrategies).toBe(1);
  expect(b.measured.map(measuredWindow as never)).toEqual(a.measured.map(measuredWindow as never));
  for (const link of ['#/guru/x?tk=NIFTY+50', '#/guru/x?tk=SPY&region=us&from=2010-01-01&to=2020-09-11&cost=0.1'])
    expect(linkedBookBacktestCount(b.measured as never, 'one', link)).toBe(linkedBookBacktestCount(a.measured as never, 'one', link));
});
it('a changed rule still makes the short copy out of date', () => {
  expect(libraryProgress(defs.map(d => ({...d, rules: ['E|Other']})), page).current).toBe(false);
});
it('uses the short copy only while it matches the full file on the server', async () => {
  const get = (modified: string, short: unknown) => vi.fn(async (url: string, init?: RequestInit) => init?.method === 'HEAD'
    ? {ok: true, headers: new Headers({'last-modified': modified})} : {ok: !(url.includes('page') && !short), json: async () => url.includes('page') ? short : full}) as unknown as typeof fetch;
  expect(await loadPageCopy('library-progress', get('Fri, 25 Dec 2026 05:04:57 GMT', page))).toBe(page);
  expect(await loadPageCopy('library-progress', get('Fri, 25 Dec 2026 06:00:00 GMT', page))).toBe(full);
  expect(await loadPageCopy('library-progress', get('Fri, 25 Dec 2026 05:04:57 GMT', null))).toBe(full);
});
it('the short research library drops only fields that no page code reads', () => {
  const file = {id: 'f', filename: 'a.pdf', local_candidates: ['x'], ...Object.fromEntries(UNREAD_SHARE_FIELDS.map(k => [k, 'v']))};
  const share = {schema_version: 1, authors: {x: {id: 'x', source_titles: [{id: 's', title: 'T', count_basis: 'c', files: [file]}]}}};
  expect(pageShareLibrary(JSON.stringify(share), 'm')).toEqual({source_modified: 'm', schema_version: 1, authors: {x: {id: 'x', source_titles: [{id: 's', title: 'T', count_basis: 'c', files: [{id: 'f', filename: 'a.pdf', local_candidates: ['x']}]}]}}});
  const code = (dir: string): string[] => readdirSync(dir).flatMap(n => { const p = dir + '/' + n; return statSync(p).isDirectory() ? code(p) : /\.(js|tsx?)$/.test(n) && n !== 'page-copies.ts' ? [p] : []; });
  const text = [...code('src').filter(p => !p.startsWith('src/catalogue/')), ...readdirSync('public').filter(n => n.endsWith('.js')).map(n => 'public/' + n)].map(p => readFileSync(p, 'utf8')).join('\n');
  for (const field of UNREAD_SHARE_FIELDS) expect(new RegExp(`\\b${field}\\b`).test(text), field).toBe(false);
});
