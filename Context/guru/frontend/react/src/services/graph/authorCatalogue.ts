import type { CatBook } from "../research-catalogue";
import type { Indexed, UiNode } from "./model";

export type Credit = Pick<CatBook, "id" | "t" | "a" | "y" | "cb">;

function identity(name: string) {
  // Ignore accents and punctuation in initials. Keep non-Latin names.
  return name.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase().replace(/[^\p{L}\p{N}]/gu, "") || name;
}

// A record can occur in multiple subject groups. Conversely several editions
// can point to the same strategy source. Neither group nor cb is a book ID.
export function authorCatalogue(ix: Indexed, nodes: UiNode[], rows: Credit[]) {
  const authors = new Map<number, number[]>(), books = new Set<number>();
  const bylines = new Map<number, string[]>(), byId = new Map(ix.byId);
  const sources = new Map<number, Set<number>>(), editions = new Map<number, number[]>();
  const owners = new Map<number, number>(), records = new Map<number, Credit>();
  const profiles = new Map<string, number>();
  function insert(id: string, kind: "book" | "guru", label: string) {
    const key = nodes.length;
    nodes.push({ id, kind, label, p2: [0, 0], p3: [0, 0, 0] });
    byId.set(id, key);
    return key;
  }
  for (const row of rows) {
    const id = "record:" + row.id;
    const book = byId.get(id) ?? insert(id, "book", row.t);
    if (!books.has(book)) {
      books.add(book);
      records.set(book, row);
      sources.set(book, new Set());
      bylines.set(book, []);
    }
    const credits = row.a.split(";").map(x => x.trim()).filter(x => x && x !== "?");
    for (const credit of credits.length ? credits : [""]) {
      const name = identity(credit);
      const key = profiles.get(name) ?? insert("credit:" + encodeURIComponent(name), "guru", credit || "Author unknown");
      profiles.set(name, key);
      const list = authors.get(key) ?? [];
      if (list.includes(book)) continue;
      list.push(book);
      authors.set(key, list);
      if (!owners.has(book)) owners.set(book, key);
      bylines.get(book)!.push(nodes[key].label);
    }
    const source = row.cb ? ix.byId.get("book:" + row.cb) : undefined;
    if (source === undefined || sources.get(book)!.has(source)) continue;
    sources.get(book)!.add(source);
    const copies = editions.get(source) ?? [];
    copies.push(book);
    editions.set(source, copies);
    byId.set(nodes[source].id, copies[0]);
  }
  // Retain existing profile links where a catalogue name matches.
  ix.g.nodes.forEach((node, key) => {
    if (node.kind !== "guru") return;
    const profile = profiles.get(identity(node.label));
    if (profile !== undefined) {
      byId.set(node.id, profile);
      nodes[profile] = { ...nodes[profile], id: nodes[key].id };
    }
  });
  return { authors, books, bylines, byId, sources, editions, owners, records, unknown: profiles.get("") };
}
