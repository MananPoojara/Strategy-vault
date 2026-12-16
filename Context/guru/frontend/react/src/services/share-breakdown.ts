/* Research share breakdown (share-viz, 2 Dec 2026): types, loaders and the pure counting functions behind the Research share tab.
   Page data: data/research-share-viz/{index,resources,tree-<n>}.json, written by authors/audit-1201/share-viz/make_viz_data.py from
   count_files.py (a copy of the independent count, share-count/count.py, that only adds the per-file record; its counts.json is
   byte-identical). The generator stops if any total differs from counts.json; the functions here recount in the browser. */

export type Pair = [string, number];
export interface VizTop { name: string; chunk: string; files: number; direct: number; x: number[]; k: number[]; n: number; h: number; folders: number }
export interface VizIndex {
  schema: number; generated_at: string; release: string; results_as_of: string; share_inventory_generated: string; script: string; root: string;
  types: string[]; statuses: string[]; cats: string[]; classes: string[];
  files_total: number; reduction: { A: number; A2: number; C: number; D: number; B: number; E: number };
  resources_total: number; convertible_total: number; by_type: Pair[]; by_status: Pair[];
  status_by_type: number[][]; norule_basis: [string, number[]][];
  authors: { resources_with_named_author: number; resources_without: number; distinct_author_names: number; distinct_surname_plus_first_initial: number };
  unnamed_by_source: Pair[]; bridge: Pair[]; bridge_result: number;
  tops: VizTop[]; total: { x: number[]; k: number[]; n: number }; hidden_system_files: number;
  /** resources holding a site-catalogue book's research-share source (share-count match.py, 2 Dec); absent in older page data */
  catalogue_matched?: { resources: number; by_name: number; lower: number; lower_books: string[] };
}
/** One folder: name, parent (-1 = the chunk's top), first file, end of its own files, end of its subtree's files, end of its subtree's
 *  folders, then the precomputed subtree totals: files, own files, files by type, files by class, resources, hidden system files. */
export type VizFolder = [string, number, number, number, number, number, number, number, number[], number[], number, number];
export interface VizChunk {
  top: string; folders: VizFolder[]; nofile: [number, number[]][];
  files: { c: number[]; e: number[]; r: number[]; o: number[]; n: string[] }; origs: string[];
}
/** id, type, status (-1 = non-convertible, no status), sub-status (-1 = none), authors, path, files, unnamed-source group (-1 = named),
 *  catalogue note (-1 = holds no catalogue book; else an index into `catalogue`; missing in older page data) */
export type VizRes = [string, number, number, number, string, string, number, number, number?];
export interface VizResources { cols: string[]; rows: VizRes[]; subs: string[]; groups: string[]; catalogue?: string[] }
export const LOWER_CONFIDENCE = "LOWER CONFIDENCE";
export const catalogueNote = (r: VizRes, res: VizResources) => (r[8] != null && r[8] >= 0 ? res.catalogue?.[r[8]] ?? "" : "");

/* File classes, in the order of the count's file table: A video, A2 video-course menu pages, C copy (same name and size),
   D copy recorded by the ledger, B part of a resource (own / is the resource / archive member / ledger twin row), E outside-ledger item. */
export const CLS = { video: 0, menu: 1, dup: 2, ledgerdup: 3, part: 4, self: 5, member: 6, twin: 7, opart: 8, oself: 9 } as const;
export const isExcluded = (c: number) => c === CLS.video || c === CLS.menu;
export const isCopy = (c: number) => c === CLS.dup || c === CLS.ledgerdup;
export const isSelf = (c: number) => c === CLS.self || c === CLS.oself;
export const isPart = (c: number) => c === CLS.part || c === CLS.member || c === CLS.twin || c === CLS.opart;

const base = "data/research-share-viz/";
const memo = new Map<string, Promise<unknown>>();
function get<T>(file: string): Promise<T> {
  let p = memo.get(file) as Promise<T> | undefined;
  if (!p) {
    p = fetch(base + file, { cache: "no-cache" }).then(r => { if (!r.ok) throw new Error(`${file}: HTTP ${r.status}`); return r.json() as Promise<T>; });
    p.catch(() => memo.delete(file));
    memo.set(file, p);
  }
  return p;
}
export const loadIndex = () => get<VizIndex>("index.json");
export const loadResources = () => get<VizResources>("resources.json");
export const loadChunk = (file: string) => get<VizChunk>(file);
export const forgetLoaded = () => memo.clear();

export const sum = (a: number[]) => a.reduce((x, y) => x + y, 0);

/** Folder path (relative to the share root) of folder fi in a chunk. */
export const ROOT_FILES = "(files at the share root)";   // the generator's pseudo folder for files lying directly in the share root
export function folderPath(ch: VizChunk, fi: number): string {
  if (ch.top === ROOT_FILES) return "";
  const names: string[] = [];
  for (let g = fi; g >= 0; g = ch.folders[g][1]) names.unshift(ch.folders[g][0]);
  const top = ch.top.split("/");
  return [...top.slice(0, -1), ...names].join("/");
}
export function childrenOf(ch: VizChunk, fi: number): number[] {
  const out: number[] = [], end = ch.folders[fi][5];
  for (let g = fi + 1; g < end; g = ch.folders[g][5]) out.push(g);
  return out;
}
/** Every resource in a folder's subtree: those owning one of its files, plus those located there that own no file. */
export function resourcesIn(ch: VizChunk, fi: number): Set<number> {
  const [, , s, , e, fe] = ch.folders[fi], out = new Set<number>();
  for (let j = s; j < e; j++) { const r = ch.files.r[j]; if (r >= 0) out.add(r); }
  for (const [g, rs] of ch.nofile) if (g >= fi && g < fe) rs.forEach(r => out.add(r));
  return out;
}
export interface CatRow { cat: number; files: number; excluded: number; copies: number; parts: number; partRes: number; self: number; selfRes: number }
export interface CopyGroup { where: string; ledger: boolean; files: number; names: string[] }
export interface FolderDetail { total: number; direct: number; x: number[]; k: number[]; hidden: number; resources: Set<number>; cats: CatRow[]; copies: CopyGroup[] }
/** Recount one folder from its files (the precomputed totals are checked against this on the page). */
export function folderDetail(ch: VizChunk, fi: number): FolderDetail {
  const f = ch.folders[fi], [, , s, de, e] = f, F = ch.files;
  const ncat = f[8].length, x = new Array<number>(ncat).fill(0), k = new Array<number>(10).fill(0);
  const rows = Array.from({ length: ncat }, (_, cat) => ({ cat, files: 0, excluded: 0, copies: 0, parts: 0, self: 0, pr: new Set<number>(), sr: new Set<number>() }));
  const groups = new Map<string, CopyGroup>();
  for (let j = s; j < e; j++) {
    const c = F.c[j], cat = F.e[j], r = F.r[j], row = rows[cat];
    x[cat]++; k[c]++; row.files++;
    if (isExcluded(c)) row.excluded++;
    else if (isCopy(c)) {
      row.copies++;
      const o = F.o[j] >= 0 ? ch.origs[F.o[j]] : "", ledger = c === CLS.ledgerdup;
      const where = ledger ? o : o.slice(0, Math.max(0, o.lastIndexOf("/")));
      const g = groups.get((ledger ? "L" : "F") + where) ?? { where, ledger, files: 0, names: [] };
      g.files++; if (g.names.length < 200) g.names.push(F.n[j]);
      groups.set((ledger ? "L" : "F") + where, g);
    } else if (isSelf(c)) { row.self++; if (r >= 0) row.sr.add(r); }
    else { row.parts++; if (r >= 0) row.pr.add(r); }
  }
  return {
    total: e - s, direct: de - s, x, k, hidden: f[11], resources: resourcesIn(ch, fi),
    cats: rows.filter(r => r.files > 0).sort((a, b) => b.files - a.files)
      .map(({ pr, sr, ...r }) => ({ ...r, partRes: pr.size, selfRes: sr.size })),
    copies: [...groups.values()].sort((a, b) => b.files - a.files),
  };
}
/** Find a folder from a path as Explorer shows it (\\192.168.4.50\research\A\B or A/B); case-insensitive like SMB. */
export function parsePath(input: string, root: string): string[] {
  let p = input.trim().replace(/^"|"$/g, "").replace(/\\/g, "/");
  const r = root.replace(/\\/g, "/").toLowerCase();
  if (p.toLowerCase().startsWith(r)) p = p.slice(r.length);
  p = p.replace(/^smb:\/\/192\.168\.4\.50\/research/i, "").replace(/^\/+|\/+$/g, "");
  return p ? p.split("/").filter(Boolean) : [];
}
export function findFolder(ch: VizChunk, names: string[]): number {
  let fi = 0;
  for (const n of names) {
    const hit = childrenOf(ch, fi).find(g => ch.folders[g][0].toLowerCase() === n.toLowerCase());
    if (hit == null) return -1;
    fi = hit;
  }
  return fi;
}
