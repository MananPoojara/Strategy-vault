/* The pages' own short copies of the two big data files (user, 25 Dec 2026: pages open faster). The full files stay the record; the copies
   leave out what no page shows. Same counts, checked in tests/page-copies.test.ts. Written by scripts/library-progress-page.mjs. */

/** Short mark of a rule signature (cyrb53). It only tells whether a rule changed since the release; it is not a security check. */
export function ruleMark(text: string): string {
  let a = 0xdeadbeef, b = 0x41c6ce57;
  for (let i = 0; i < text.length; i++) {
    const c = text.charCodeAt(i);
    a = Math.imul(a ^ c, 2654435761); b = Math.imul(b ^ c, 1597334677);
  }
  a = Math.imul(a ^ (a >>> 16), 2246822507) ^ Math.imul(b ^ (b >>> 13), 3266489909);
  b = Math.imul(b ^ (b >>> 16), 2246822507) ^ Math.imul(a ^ (a >>> 13), 3266489909);
  return (4294967296 * (2097151 & b) + (a >>> 0)).toString(36);
}

type Json = Record<string, any>;
const given = (values: Json | undefined, unset: string[]) => {
  const kept = Object.entries(values || {}).filter(([, v]) => v != null && !unset.includes(v));
  return kept.length ? Object.fromEntries(kept) : undefined;
};
/** sourceModified = the full file's Last-Modified header. An omitted date, cost or mode means the default, as measuredWindow and linkedBookBacktestCount read it. */
export function pageSnapshot(full: Json, sourceModified: string): Json {
  const {schema_version, as_of, release, catalogue_variant_ids, authors, strategy_methods, source_reviews, approved_source_book_links} = full;
  return {
    source_modified: sourceModified, schema_version, as_of, release, catalogue_variant_ids, source_reviews, approved_source_book_links,
    authors: authors.map((a: Json) => ({id: a.id, books: (a.books || []).map((b: Json) => ({id: b.id, strategies_found: b.strategies_found, backtested_strategies: b.backtested_strategies}))})),
    strategy_methods: strategy_methods.map((m: Json) => ({method_id: m.method_id, book_id: m.book_id, author_id: m.author_id})),
    catalogue_rule_marks: Object.fromEntries(Object.entries(full.catalogue_rule_signatures as Record<string, string>).map(([id, s]) => [id, ruleMark(s)])),
    measured_backtests: full.measured_backtests.map((r: Json) => ({
      variant_id: r.variant_id, book_id: r.book_id, method_id: r.method_id, market: r.market, instrument: r.instrument, result_status: r.result_status,
      run_settings: given({from: r.run_settings?.from ?? r.evidence?.from, to: r.run_settings?.to ?? r.evidence?.to}, ['']),
      execution: given(r.execution, ['', '0']), evidence: r.evidence ? 1 : 0,
    })),
  };
}

/** Fields of research-share-library.json that no page reads (tests/page-copies.test.ts fails as soon as one is used). */
export const UNREAD_SHARE_FIELDS = ['archive_member', 'bibliographic_identity', 'byte_identity_verified', 'group_kind', 'local_status', 'metadata_status', 'observed_bytes',
  'observed_mtime_ns', 'reader_id', 'recorded_bytes', 'record_id', 'research_reader_id', 'research_reader_status', 'source_readability', 'source_relative'];
export function pageShareLibrary(text: string, sourceModified: string): Json {
  const drop = new Set(UNREAD_SHARE_FIELDS);
  return {source_modified: sourceModified, ...JSON.parse(text, (key, value) => drop.has(key) ? undefined : value)};
}

/** The short copy of a data file (<name>-page.json) when it was made from the full file now on the server; otherwise the full file. */
export async function loadPageCopy(name: string, get: typeof fetch = fetch): Promise<unknown> {
  const json = async (file: string) => { const r = await get('data/' + file); return r.ok ? r.json() : null; };
  try {
    const [page, head] = await Promise.all([json(name + '-page.json').catch(() => null), get(`data/${name}.json`, {method: 'HEAD', cache: 'no-cache'})]);
    if (page && head.ok && page.source_modified === head.headers.get('last-modified')) return page;
  } catch { /* the full file decides */ }
  return json(name + '.json').catch(() => null);
}
