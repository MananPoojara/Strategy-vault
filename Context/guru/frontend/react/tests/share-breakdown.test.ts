import { existsSync, readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { CLS, childrenOf, findFolder, folderDetail, folderPath, parsePath, resourcesIn, sum, type VizChunk, type VizIndex, type VizResources } from "../src/services/share-breakdown";
import { vizBooks, vizIndex, vizRoot } from "./helpers/share-viz-fixture";

describe("share breakdown counting (synthetic data)", () => {
  it("recounts a folder from its files: types, classes, resources, copies", () => {
    const d = folderDetail(vizBooks, 0);
    expect(d.total).toBe(5); expect(d.direct).toBe(2);
    expect(d.x).toEqual(vizBooks.folders[0][8]); expect(d.k).toEqual(vizBooks.folders[0][9]);
    expect([...d.resources].sort()).toEqual([0, 1]);
    const pdf = d.cats.find(c => c.cat === 0)!;
    expect(pdf).toMatchObject({ files: 4, parts: 2, partRes: 1, self: 1, selfRes: 1, copies: 1, excluded: 0 });
    expect(d.copies).toEqual([{ where: "Books", ledger: false, files: 1, names: ["a.pdf"] }]);
    expect(folderDetail(vizBooks, 2).resources.size).toBe(0);
  });
  it("walks folders and paths like Explorer (case-insensitive, UNC or slash paths)", () => {
    expect(childrenOf(vizBooks, 0)).toEqual([1, 2]);
    expect(folderPath(vizBooks, 1)).toBe("Books/Cohen - PF");
    expect(folderPath(vizRoot, 0)).toBe("");
    expect(parsePath("\\\\192.168.4.50\\research\\Books\\cohen - pf\\", vizIndex.root)).toEqual(["Books", "cohen - pf"]);
    expect(parsePath("Books/Copies", vizIndex.root)).toEqual(["Books", "Copies"]);
    expect(findFolder(vizBooks, ["cohen - pf"])).toBe(1);
    expect(findFolder(vizBooks, ["Nope"])).toBe(-1);
  });
});

/* The generated page data (outside Git) must reproduce the independent count exactly. Runs where the data exists (the lead's machine);
   SHARE_VIZ_DIR / SHARE_COUNT_JSON override the locations. */
const A = "/home/server/.cache/strategy-vault-webapp/claude-continuation-20261020/authors/audit-1201";
const DIR = process.env.SHARE_VIZ_DIR ?? `${A}/share-viz/out/page/research-share-viz`;
const COUNTS = process.env.SHARE_COUNT_JSON ?? `${A}/share-count/out/counts.json`;
const have = existsSync(join(DIR, "index.json")) && existsSync(COUNTS);
describe.skipIf(!have)("generated research-share page data reproduces counts.json", () => {
  const read = <T,>(f: string) => JSON.parse(readFileSync(join(DIR, f), "utf8")) as T;
  it("files, classes, resources, types, statuses, no-rule basis and authors are exact", () => {
    const c = JSON.parse(readFileSync(COUNTS, "utf8"));
    const ix = read<VizIndex>("index.json"), res = read<VizResources>("resources.json");
    const chunks = readdirSync(DIR).filter(f => f.startsWith("tree-")).map(f => read<VizChunk>(f));
    expect(chunks.length).toBe(ix.tops.length);
    const k = new Array(10).fill(0), all = new Set<number>();
    let files = 0, checked = 0;
    for (const ch of chunks) {
      for (let fi = 0; fi < ch.folders.length; fi++) {   // every folder's generated totals = a recount from its file records
        const f = ch.folders[fi], d = folderDetail(ch, fi);
        expect([d.total, d.direct, d.x, d.k, d.resources.size]).toEqual([f[6], f[7], f[8], f[9], f[10]]);
        expect(sum(d.x)).toBe(d.total); checked++;
      }
      const top = folderDetail(ch, 0);
      files += top.total; top.k.forEach((n, i) => { k[i] += n; }); resourcesIn(ch, 0).forEach(r => all.add(r));
    }
    const L = Object.fromEntries(Object.entries(c.file_reduction.classes as Record<string, number>).map(([key, n]) => [key.split(".")[0], n]));
    expect(files).toBe(c.file_reduction.total_files);
    expect(k[CLS.video]).toBe(L.A); expect(k[CLS.menu]).toBe(L.A2); expect(k[CLS.dup]).toBe(L.C); expect(k[CLS.ledgerdup]).toBe(L.D);
    expect(k[CLS.part] + k[CLS.self] + k[CLS.member] + k[CLS.twin]).toBe(L.B); expect(k[CLS.opart] + k[CLS.oself]).toBe(L.E);
    expect(all.size).toBe(c.resources_total); expect(res.rows.length).toBe(c.resources_total);
    const count = <T,>(xs: T[]) => xs.reduce((m, x) => m.set(String(x), (m.get(String(x)) ?? 0) + 1), new Map<string, number>());
    expect(Object.fromEntries(count(res.rows.map(r => ix.types[r[1]])))).toEqual(c.resources_by_type);
    const conv = res.rows.filter(r => r[2] >= 0);
    expect(conv.length).toBe(c.convertible_total);
    expect(Object.fromEntries(count(conv.map(r => ix.statuses[r[2]])))).toEqual(c.status);
    expect(Object.fromEntries(count(conv.map(r => `${ix.statuses[r[2]]} | ${ix.types[r[1]]}`)))).toEqual(c.status_by_type);
    expect(Object.fromEntries(count(conv.filter(r => r[2] === 4).map(r => `${res.subs[r[3]]} | ${ix.types[r[1]]}`)))).toEqual(c.norule_basis_by_type);
    expect(res.rows.filter(r => r[4]).length).toBe(c.authors.resources_with_named_author);
    expect(Object.fromEntries(count(res.rows.filter(r => r[7] >= 0).map(r => res.groups[r[7]])))).toEqual(
      Object.fromEntries(Object.entries(c.unnamed_by_source as Record<string, { count: number }>).map(([g, v]) => [g, v.count])));
    // the index the page shows first carries the same numbers
    expect(ix.files_total).toBe(c.file_reduction.total_files); expect(ix.resources_total).toBe(c.resources_total);
    expect(Object.fromEntries(ix.by_status)).toEqual(c.status); expect(Object.fromEntries(ix.by_type)).toEqual(c.resources_by_type);
    expect(ix.authors.distinct_author_names).toBe(c.authors.distinct_author_names);
    expect(ix.total.n).toBe(c.resources_total);
    expect(checked).toBe(sum(ix.tops.map(t => t.folders + 1)));
    if (ix.catalogue_matched) {   // catalogue-book matches (share-count match.py): the index counts equal the flagged resource rows
      const note = (r: (typeof res.rows)[number]) => (r[8] != null && r[8] >= 0 ? res.catalogue![r[8]] : "");
      expect(res.rows.filter(r => note(r)).length).toBe(ix.catalogue_matched.resources);
      expect(res.rows.filter(r => note(r).includes("found by name search")).length).toBe(ix.catalogue_matched.by_name);
      expect(res.rows.filter(r => note(r).includes("LOWER CONFIDENCE")).length).toBe(ix.catalogue_matched.lower);
      expect(ix.catalogue_matched.lower_books.length).toBeGreaterThan(0);
    }
  });
});
