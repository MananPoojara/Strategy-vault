import { describe, expect, it } from "vitest";
import { checkGroup, countBooks, doneKeys, filterBooks, openKeys, sumOf, type CatBook, type CatBucket, type CatGroup } from "../src/services/research-catalogue";

const buckets: CatBucket[] = [
  { key: "converted", label: "Converted", done: true, explain: "" },
  { key: "read_no_rules", label: "Read, no proper rules", done: true, explain: "" },
  { key: "not_reviewed", label: "Not read yet", done: false, explain: "" },
];
const book = (id: string, b: string, s: string[], t = id, a = "A. Author", p = "\\\\192.168.4.50\\Research\\x\\" + id + ".pdf"): CatBook =>
  ({ id, g: "G", t, a, y: "2001", s, p, b, e: "", n: "", cb: "", c: 0 });
const books = [
  book("b1", "converted", ["Trend"], "Zebra Systems"), book("b2", "converted", ["Trend", "Momentum"], "Alpha Trading"),
  book("b3", "read_no_rules", ["Momentum"]), book("b4", "not_reviewed", ["Trend"], "Cycles", "W. D. Gann"),
];
const group: CatGroup = { key: "G", n: 4, started: true, counts: { converted: 2, read_no_rules: 1, not_reviewed: 1 },
  subs: [{ key: "Trend", n: 3 }, { key: "Momentum", n: 2 }] };

describe("research catalogue counts", () => {
  it("counts books by status and splits finished from remaining", () => {
    const c = countBooks(books, buckets);
    expect(c).toEqual({ converted: 2, read_no_rules: 1, not_reviewed: 1 });
    expect(sumOf(c, doneKeys(buckets))).toBe(3);
    expect(sumOf(c, openKeys(buckets))).toBe(1);
  });
  it("passes every check when the statuses add up and match the page data", () => {
    const k = checkGroup(group, books, buckets);
    expect(k.adds && k.sameAsFile && k.uniqueIds).toBe(true);
    expect(k.subs.map(s => [s.key, s.adds, s.counts.converted])).toEqual([["Trend", true, 2], ["Momentum", true, 1]]);
  });
  it("fails the checks when a book is missing or the stored counts differ", () => {
    expect(checkGroup(group, books.slice(1), buckets).adds).toBe(false);
    expect(checkGroup({ ...group, counts: { ...group.counts!, converted: 3 } }, books, buckets).sameAsFile).toBe(false);
    expect(checkGroup({ ...group, subs: [{ key: "Trend", n: 4 }] }, books, buckets).subs[0].adds).toBe(false);
  });
  it("filters by finished/remaining/status/subcategory and words, sorted by title", () => {
    expect(filterBooks(books, buckets, "", "done", "").map(b => b.id)).toEqual(["b2", "b3", "b1"]);
    expect(filterBooks(books, buckets, "", "open", "").map(b => b.id)).toEqual(["b4"]);
    expect(filterBooks(books, buckets, "", "converted", "Momentum").map(b => b.id)).toEqual(["b2"]);
    expect(filterBooks(books, buckets, "gann cycles", "", "").map(b => b.id)).toEqual(["b4"]);
    expect(filterBooks(books, buckets, "research b3", "", "").map(b => b.id)).toEqual(["b3"]);
  });
});
