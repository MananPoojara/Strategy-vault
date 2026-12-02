/** Synthetic research-share breakdown page data (6 files, 3 resources), the same shape make_viz_data.py writes; not share data.
 *  Books/a.pdf is a resource on its own; Books/Cohen - PF holds 2 chapter files of one book; Books/Copies/a.pdf is a copy of Books/a.pdf;
 *  Books/v.avi is a video; x.zip lies in the share root and is a non-convertible resource. */
import { ROOT_FILES, type VizChunk, type VizIndex, type VizResources } from "../../src/services/share-breakdown";

const TYPES = ["Book", "Article", "Code file", "Other convertible document", "Non-convertible"];
const STATUSES = ["Converted, with a live backtest", "Coded, held (no backtest result)", "In progress", "Remaining to convert (complete rules, not yet coded)",
  "Not convertible: no testable rule", "Needs data we do not hold", "Not yet read", "Unresolved: recorded as converted, no live strategy named"];
const z = (n: number) => new Array<number>(n).fill(0);
const sbt = STATUSES.map(() => z(4)); sbt[0][0] = 1; sbt[4][1] = 1;
const xBooks = z(11); xBooks[0] = 4; xBooks[1] = 1;
const kBooks = [1, 0, 1, 0, 2, 1, 0, 0, 0, 0];
const xRoot = z(11); xRoot[10] = 1;
const kRoot = [0, 0, 0, 0, 0, 1, 0, 0, 0, 0];

export const vizIndex: VizIndex = {
  schema: 1, generated_at: "2026-12-02T10:00:00+00:00", release: "int-test", results_as_of: "2026-12-02T04:56:18+00:00", share_inventory_generated: "2026-12-02T10:31:30+05:30",
  script: "make_viz_data.py", root: "\\\\192.168.4.50\\research",
  types: TYPES, statuses: STATUSES, cats: ["PDF", "Video", "Audio", "AFL", "EasyLanguage", "ELD", "MetaStock", "Doc", "Web page", "Image", "Other"],
  classes: ["video", "menu", "dup", "ledgerdup", "part", "self", "member", "twin", "opart", "oself"],
  files_total: 6, reduction: { A: 1, A2: 0, C: 1, D: 0, B: 4, E: 0 },
  resources_total: 3, convertible_total: 2,
  by_type: [["Book", 1], ["Article", 1], ["Code file", 0], ["Other convertible document", 0], ["Non-convertible", 1]],
  by_status: STATUSES.map((s, i) => [s, i === 0 || i === 4 ? 1 : 0]),
  status_by_type: sbt, norule_basis: [["title/path only (file not opened)", [0, 1, 0, 0]]],
  authors: { resources_with_named_author: 1, resources_without: 2, distinct_author_names: 1, distinct_surname_plus_first_initial: 1 },
  unnamed_by_source: [["Books :: (no vendor or site in the path)", 1], ["x.zip :: (no vendor or site in the path)", 1]],
  bridge: [["Research panel tile", 2], ["minus site catalogue rows", -1]], bridge_result: 1,
  tops: [
    { name: "Books", chunk: "tree-0.json", files: 5, direct: 2, x: xBooks, k: kBooks, n: 2, h: 0, folders: 2 },
    { name: ROOT_FILES, chunk: "tree-1.json", files: 1, direct: 1, x: xRoot, k: kRoot, n: 1, h: 0, folders: 0 },
  ],
  total: { x: xBooks.map((v, i) => v + xRoot[i]), k: kBooks.map((v, i) => v + kRoot[i]), n: 3 }, hidden_system_files: 0,
  catalogue_matched: { resources: 1, by_name: 1, lower: 1, lower_books: ["abc"] },
};
const xc = z(11); xc[0] = 2; const xp = z(11); xp[0] = 1;
export const vizBooks: VizChunk = {
  top: "Books",
  folders: [
    ["Books", -1, 0, 2, 5, 3, 5, 2, xBooks, kBooks, 2, 0],
    ["Cohen - PF", 0, 2, 4, 4, 2, 2, 2, xc, [0, 0, 0, 0, 2, 0, 0, 0, 0, 0], 1, 0],
    ["Copies", 0, 4, 5, 5, 3, 1, 1, xp, [0, 0, 1, 0, 0, 0, 0, 0, 0, 0], 0, 0],
  ],
  nofile: [],
  files: { c: [5, 0, 4, 4, 2], e: [0, 1, 0, 0, 0], r: [1, -1, 0, 0, -1], o: [-1, -1, -1, -1, 0], n: ["", "", "", "", "a.pdf"] },
  origs: ["Books/a.pdf"],
};
export const vizRoot: VizChunk = {
  top: ROOT_FILES, folders: [[ROOT_FILES, -1, 0, 1, 1, 1, 1, 1, xRoot, kRoot, 1, 0]], nofile: [],
  files: { c: [5], e: [10], r: [2], o: [-1], n: [""] }, origs: [],
};
export const vizResources: VizResources = {
  cols: ["id", "type", "status", "sub", "authors", "path", "files", "unnamed_group", "catalogue"],
  rows: [["T1", 0, 0, -1, "A. W. Cohen", "Books/Cohen - PF", 2, -1, 0], ["A1", 1, 4, 0, "", "Books/a.pdf", 1, 0, -1], ["O:x.zip", 4, -1, -1, "", "x.zip", 1, 1, -1]],
  subs: ["title/path only (file not opened)"], groups: ["Books :: (no vendor or site in the path)", "x.zip :: (no vendor or site in the path)"],
  catalogue: ["catalogue book abc · found by name search (FOUND-MANUAL) · LOWER CONFIDENCE: year folder of issues"],
};
export const vizRoutes = {
  "GET data/research-share-viz/index.json": vizIndex, "GET data/research-share-viz/resources.json": vizResources,
  "GET data/research-share-viz/tree-0.json": vizBooks, "GET data/research-share-viz/tree-1.json": vizRoot,
};
