/* Research catalogue (14 Dec 2026, user: replace the share numbers with a structured catalogue, category by category, counted in BOOKS).
   Page data: data/research-catalogue.json, written by authors/catalog-1214/build_catalogue_json.py from the Book Record catalogue
   (categories, books, share paths; each book counts once, in its first started category, plus the books we converted that it does not list) and match_v2.py (each book's status from the live catalogue and the share audit). The generator
   stops if a category's statuses do not add up to its book count; the functions here recount every number in the browser. */

/** done = counts as finished (user, 14 Dec 2026: finished = converted + read, no proper rules); next = what the work does with it */
export interface CatBucket { key: string; label: string; done: boolean; explain: string; next?: string }
export type Counts = Record<string, number>;
export interface CatSub { key: string; n: number; counts?: Counts }
export interface CatGroup { key: string; n: number; /** of n: converted books Book Record does not list */ ours?: number; /** Book Record's own number: it counts a book in every category it belongs to */ listed?: number; started: boolean; counts?: Counts; subs: CatSub[] }
/** one book: Book Record id, group, title, authors, year, subcategories, share path, status bucket, evidence, note, catalogue book id, identical copies; o = one of our own, not in Book Record (book, or course or manual) */
export interface CatBook { id: string; g: string; t: string; a: string; y: string; s: string[]; p: string; b: string; e: string; n: string; cb: string; c: number; o?: string }
export interface Catalogue {
  schema: number; generated_at: string;
  source: { name: string; url: string; catalogue_generated: string; books: number; ours?: number; other?: { article: number; code: number } };
  buckets: CatBucket[]; groups: CatGroup[]; books: CatBook[];
}

let memo: Promise<Catalogue> | null = null;
export function loadCatalogue(): Promise<Catalogue> {
  if (!memo) {
    memo = fetch("data/research-catalogue.json", { cache: "no-cache" }).then(r => {
      if (!r.ok) throw new Error(`research-catalogue.json: HTTP ${r.status}`);
      return r.json() as Promise<Catalogue>;
    });
    memo.catch(() => { memo = null; });
  }
  return memo;
}

/** Books of one category, counted by status in the browser (never read from the stored counts). */
export function countBooks(books: CatBook[], buckets: CatBucket[]): Counts {
  const c: Counts = Object.fromEntries(buckets.map(b => [b.key, 0]));
  for (const b of books) c[b.b] = (c[b.b] ?? 0) + 1;
  return c;
}
export const sumOf = (c: Counts, keys: string[]) => keys.reduce((a, k) => a + (c[k] ?? 0), 0);
export const doneKeys = (buckets: CatBucket[]) => buckets.filter(b => b.done).map(b => b.key);
export const openKeys = (buckets: CatBucket[]) => buckets.filter(b => !b.done).map(b => b.key);

/** Every check the page shows: the recount equals the generator's counts, the statuses add up to the category's book count,
 *  and every subcategory's statuses add up to its book count. */
export function checkGroup(g: CatGroup, books: CatBook[], buckets: CatBucket[]) {
  const mine = books.filter(b => b.g === g.key);
  const recount = countBooks(mine, buckets);
  const total = sumOf(recount, buckets.map(b => b.key));
  const sameAsFile = !!g.counts && buckets.every(b => (g.counts![b.key] ?? 0) === recount[b.key]);
  const subs = g.subs.map(s => {
    const c = countBooks(mine.filter(b => b.s.includes(s.key)), buckets);
    return { key: s.key, n: s.n, counts: c, adds: sumOf(c, buckets.map(b => b.key)) === s.n };
  });
  return { books: mine, recount, total, adds: total === g.n && mine.length === g.n, sameAsFile, subs, uniqueIds: new Set(mine.map(b => b.id)).size === mine.length };
}

/** Search + filters for the book list: words match title, author, year or path; status is one bucket key, or "done" / "open"
 *  (every finished / every remaining bucket); subcategory is exact. Sorted by title. */
export function filterBooks(books: CatBook[], buckets: CatBucket[], q: string, status: string, sub: string) {
  const words = q.toLowerCase().split(/\s+/).filter(Boolean);
  const keys = status === "done" ? doneKeys(buckets) : status === "open" ? openKeys(buckets) : status ? [status] : null;
  return books.filter(b => (!keys || keys.includes(b.b)) && (!sub || b.s.includes(sub))
    && words.every(w => `${b.t} ${b.a} ${b.y} ${b.p}`.toLowerCase().includes(w)))
    .sort((x, y) => x.t.localeCompare(y.t, "en"));
}
export const pct = (n: number, of: number) => (of ? Math.round((1000 * n) / of) / 10 : 0);
