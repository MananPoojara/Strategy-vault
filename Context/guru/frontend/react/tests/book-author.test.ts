import { expect, it } from "vitest";
import { bookIndex } from "../src/services/graph/bookMap";
import { indexGraph, type UiNode } from "../src/services/graph/model";

it("ranks distinct records by credit, including co-authors, unmapped titles and unknown bylines", () => {
  const nodes: UiNode[] = ["guru:a", "book:b", "method:m", "strategy:v"].map((id, i) => ({
    id, label: i ? id : "Alice", kind: id.split(":")[0] as UiNode["kind"],
    p2: [0, 0], p3: [0, 0, 0], book: i > 1 ? "book:b" : undefined,
  }));
  const ix = indexGraph({ nodes, format: 1, release: "test", edge_types: [], edges: [[0, 2, 3, 0]] });
  const row = (id: string, a: string, cb = "") => ({ id, a, cb, y: "", t: "Title " + id });
  const catalogue = [
    row("1", "Alice; Bob; Bób", "b"), row("1", "Alice; Bob", "b"),
    row("2", "Alice", "b"), row("3", "Zed"), row("4", "Zed"), row("5", "Zed"),
    row("6", ""), row("7", "?"), row("8", "Ada"),
  ];
  const index = bookIndex(ix, { catalogue });
  const root = index.children(undefined, true);
  expect(root.map(x => index.nodes[x.key].label)).toEqual(["Zed", "Alice", "Ada", "Bob", "Author unknown"]);
  expect(root.map(x => index.children(x, true).length)).toEqual([3, 2, 1, 1, 2]);
  expect(index.books.size).toBe(8);
  expect(index.all).toEqual([3]);
  expect(root[1].variants).toEqual([3]);
  expect(index.children(root[3], true)[0]).toEqual(index.children(root[1], true)[0]);
  for (const book of index.books) {
    expect(index.search.has(book)).toBe(true);
    expect(index.locate(book, true).at(-1)?.key).toBe(book);
    expect(index.library?.byId.get(index.nodes[book].id)).toBe(book);
  }
  expect(index.locate(3, true).map(x => index.nodes[x.key].id)).toEqual(["guru:a", "record:1", "method:m", "strategy:v"]);
  expect(ix.g.nodes).toHaveLength(4);
});
