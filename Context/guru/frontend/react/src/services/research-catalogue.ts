/* Research catalogue (14 Dec 2026, user: replace the share numbers with a structured catalogue, category by category, counted in BOOKS).
   Page data: data/research-catalogue.json, written by authors/catalog-1214/build_catalogue_json.py from the Book Record catalogue
   (categories, books, share paths; each book counts once, in its first started category, plus the books we converted that it does not list) and match_v2.py (each book's status from the live catalogue and the share audit). The generator
   stops if a category's statuses do not add up to its book count; the functions here recount every number in the browser. */

/** done = counts as finished (user, 14 Dec 2026: finished = converted + read, no proper rules); next = what the work does with it */
export interface CatBucket { key: string; label: string; done: boolean; explain: string; next?: string }
export type Counts = Record<string, number>;
export interface CatSub { key: string; n: number; counts?: Counts }
export interface CatGroup { key: string; n: number; /** of n: converted books Book Record does not list */ ours?: number; started: boolean; counts?: Counts; subs: CatSub[] }
/** one book: Book Record id, group, title, authors, year, subcategories, share path, status bucket, evidence, note, catalogue book id, identical copies; o = one of our own, not in Book Record (book, or course or manual) */
export interface CatBook { id: string; g: string; t: string; a: string; y: string; s: string[]; p: string; b: string; e: string; n: string; cb: string; c: number; o?: string; r?: CatReply }
/** Verifier exchange (user, 25 Dec 2026): rules = the verifier says the book has rules; text = Claude's reply, written at `at`; ask = it asks the verifier something */
export interface CatReply { rules?: boolean; text?: string; at?: string; ask?: boolean }
export interface Catalogue {
  schema: number; generated_at: string;
  source: { name: string; url: string; catalogue_generated: string; books: number; ours?: number; other?: { article: number; code: number } };
  buckets: CatBucket[]; groups: CatGroup[]; books: CatBook[];
  /** books of the categories that have not started: no status yet, except our own converted ones */
  queued?: (Pick<CatBook, "id" | "g" | "t" | "a" | "y" | "s" | "p"> & Partial<CatBook>)[];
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

/** Search + filters for the book list: words match title, author, year or path; status is one bucket key, "done" / "open"
 *  (every finished / every remaining bucket), or "reply" / "vrules" (verifier exchange, see CatReply); subcategory is exact. Sorted by title. */
export function filterBooks(books: CatBook[], buckets: CatBucket[], q: string, status: string, sub: string) {
  const words = q.toLowerCase().split(/\s+/).filter(Boolean);
  const talk = status === "reply" || status === "vrules";
  const keys = talk ? null : status === "done" ? doneKeys(buckets) : status === "open" ? openKeys(buckets) : status ? [status] : null;
  return books.filter(b => (!keys || keys.includes(b.b)) && (!talk || inTalk(b, status)) && (!sub || b.s.includes(sub))
    && words.every(w => `${b.t} ${b.a} ${b.y} ${b.p}`.toLowerCase().includes(w)))
    .sort((x, y) => x.t.localeCompare(y.t, "en"));
}
/** The two verifier entries of the status list; a book also keeps its own status, so these are not part of the category's sum. */
export const inTalk = (b: CatBook, k: string) => (k === "reply" ? !!b.r?.text : !!b.r?.rules);
export const pct = (n: number, of: number) => (of ? Math.round((1000 * n) / of) / 10 : 0);

/** One author or co-author with every book of the catalogue that names them (Author view, user 25 Dec 2026: like Book Record). */
export interface CatAuthor { key: string; name: string; letter: string; books: CatBook[] }
export const LETTERS = [..."ABCDEFGHIJKLMNOPQRSTUVWXYZ", "0–9", "Other"];
export const QUEUED = "queued";
const bareName = (n: string) => n.replace(/\s*\(eds?\.?\)/gi, "").trim();
/** Same person when only accents, punctuation, spacing, capitals or "(ed.)" differ; two different names are never joined. */
const nameKey = (n: string) => n.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase().replace(/[^\p{L}\p{N}]/gu, "") || n;
/** Book Record separates authors with ";". Our own books write a pair as "A B & C D"; a company name with "&" stays whole. */
const creditsOf = (b: CatBook) => (b.o && /^[^,&;]+ \S+ & [^,&;]+ \S+$/.test(b.a) ? b.a.split(" & ") : b.a.split(";")).map(bareName).filter(n => n && n !== "?");
export const allBooks = (d: Catalogue): CatBook[] => [...d.books, ...(d.queued ?? []).map(b => ({ b: QUEUED, e: "", n: "", cb: "", c: 0, ...b }))];
/** Authors in name order (first name first, as Book Record), and the books that name nobody. */
export function authorIndex(d: Catalogue): { authors: CatAuthor[]; unnamed: CatBook[] } {
  const by = new Map<string, { names: Map<string, number>; books: Map<string, CatBook> }>(), unnamed: CatBook[] = [];
  for (const b of allBooks(d)) {
    const names = creditsOf(b);
    if (!names.length) unnamed.push(b);
    for (const n of names) {
      const k = nameKey(n), x = by.get(k) ?? { names: new Map<string, number>(), books: new Map<string, CatBook>() };
      x.names.set(n, (x.names.get(n) ?? 0) + 1); x.books.set(b.id, b); by.set(k, x);
    }
  }
  const authors = [...by].map(([key, x]) => {
    const first = key[0].toUpperCase();
    return { key, name: [...x.names].sort((p, q) => q[1] - p[1])[0][0], letter: /[A-Z]/.test(first) ? first : /\d/.test(first) ? "0–9" : "Other",
      books: [...x.books.values()].sort((p, q) => p.t.localeCompare(q.t, "en")) };
  }).sort((p, q) => p.name.localeCompare(q.name, "en"));
  return { authors, unnamed };
}
