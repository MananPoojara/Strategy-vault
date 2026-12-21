import { it, expect } from "vitest";
import { bookIndex, compareDetails, trendExample } from "../src/services/graph/bookMap";
import { indexGraph, type UiNode, type Detail } from "../src/services/graph/model";

it("keeps one author across styles and restricts drill-down to catalogue books and the selected variants", () => {
  const nodes: UiNode[] = [
    "guru:a",
    "book:b",
    "book:c",
    "method:m",
    "strategy:v",
    "strategy:w",
    "style:trend_following",
    "style:y",
    "primitive:i",
    "concept:k",
    "strategy:q",
    "concept:trailing_stop",
  ].map((id, i) => ({
    id,
    label: id,
    kind: id.split(":")[0] as UiNode["kind"],
    p2: [0, 0],
    p3: [0, 0, 0],
    book: [3, 4, 5].includes(i) ? "book:b" : i === 10 ? "book:c" : undefined,
    galaxy: [1, 2].includes(i) ? "guru:a" : undefined,
  }));
  const ix = indexGraph({
    nodes,
    format: 1,
    release: "test",
    edge_types: [],
    edges: [
      [0, 0, 1, 0],
      [0, 0, 2, 0],
      [0, 3, 4, 0],
      [0, 3, 5, 0],
      [0, 4, 6, 0],
      [0, 5, 7, 0],
      [0, 4, 9, 0],
      [0, 5, 6, 0],
      [0, 4, 11, 0],
      [0, 4, 8, 0],
      [0, 10, 6, 0],
    ],
  });
  const index = bookIndex(ix, [{ cb: "b", a: "Author", t: "Book" }]);
  expect(trendExample(index).map((item) => item.key)).toEqual([6, 11, 0, 1, 3, 4]);
  expect(trendExample(bookIndex(ix, []))).toEqual([]);
  expect(index.all).toEqual([4, 5]);
  expect(index.search.has(8)).toBe(false);
  expect(index.search.has(2)).toBe(false);
  const styles = index.children(undefined, false);
  expect(styles.map((x) => x.key)).toEqual([6, 7]);
  const branches = index.children(styles[0], false);
  expect(branches.map((x) => x.key)).toEqual([9, 11, index.unassigned]);
  expect(index.children(styles[1], false)).toEqual([{ key: index.unassigned, variants: [5] }]);
  for (const branch of branches) {
    const [author] = index.children(branch, false);
    expect(author.key).toBe(0);
    expect(author.variants).toEqual(branch.key === index.unassigned ? [5] : [4]);
    const book = index.children(author, false)[0];
    const method = index.children(book, false)[0];
    expect(index.children(method, false)).toEqual([{ key: branch.variants[0], variants: branch.variants }]);
  }
  expect(index.children(undefined, true)).toEqual([{ key: 0, variants: [4, 5] }]);
  expect(index.locate(4, true).map((x) => x.key)).toEqual([0, 1, 3, 4]);
});
it("aligns captures and excludes missing or constant backtest series", () => {
  const data = (values: number[]) =>
    ({
      rules: [],
      receipts: {},
      runs: values.map((cagr, i) => ({
        id: "run:v@" + i,
        market: "us" as const,
        instrument: "x" + i,
        zero_cost: true,
        cagr,
        holding: "unknown" as const,
        verdict: "thin_data" as const,
      })),
    }) satisfies Detail;
  const a = data([1, 2, 3]);
  expect(compareDetails(a, data([3, 2, 1]), false)).toBeCloseTo(-1);
  expect(compareDetails(a, data([3, 2]), false)).toBeNull();
  expect(compareDetails(a, data([2, 2, 2]), false)).toBeNull();
});
