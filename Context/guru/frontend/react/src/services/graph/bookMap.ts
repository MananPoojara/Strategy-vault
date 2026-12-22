import { authorCatalogue, type Credit } from "./authorCatalogue";
import type { CatBook } from "../research-catalogue";
import type { Indexed, Detail } from "./model";
import { jaccard } from "./cosmos";

export const models = ["Solar Galaxy", "Cosmic Web", "Original Universe"];
export const charts = ["Focus cards", "Tree map", "Radial hierarchy", "Constellation"];
export const relations = [
  "Shared concepts",
  "Shared indicators",
  "Shared books & co-authors",
  "Similar rules",
  "Backtest correlation",
];
export interface Item {
  key: number;
  variants: number[];
}
export function bookIndex(ix: Indexed, input: Pick<CatBook, "cb" | "t" | "a">[] | { catalogue: Credit[] }) {
  const unassigned = ix.g.nodes.length;
  const nodes: typeof ix.g.nodes = [
    ...ix.g.nodes,
    {
      id: "concept:unassigned",
      kind: "concept",
      label: "No subconcept assigned",
      p2: [0, 0],
      p3: [0, 0, 0],
    },
  ];
  function append(map: Map<number, number[]>, key: number, value: number) {
    const a = map.get(key);
    if (a) a.push(value);
    else map.set(key, [value]);
  }
  function mappedBooks(records: Pick<CatBook, "cb" | "t" | "a">[]) {
    const titles = new Set(
      records
        .filter(
          (r) =>
            r.cb &&
            !/\b(webinar|magazine|seminar|newsletter|articles?|working paper|video course)\b/i.test(r.t),
        )
        .map((r) => "book:" + r.cb),
    );
    const bylines = new Map<number, string[]>();

    const normalize = (name: string) =>
      name
        .normalize("NFD")
        .replace(/\p{M}/gu, "")
        .toLowerCase()
        .replace(/[^a-z0-9]/g, "");
    const ids = new Map<number, string[]>();
    for (const record of records) {
      const b = ix.byId.get("book:" + record.cb);
      if (b === undefined || !record.a) continue;
      const list = record.a
        .split(";")
        .map((a) => a.trim())
        .filter((a) => a && a !== "?");
      if (list.length > (ids.get(b)?.length || 0)) ids.set(b, list);
    }
    const authors = new Map<number, number[]>(),
      books = new Set<number>();
    nodes.forEach((n, i) => {
      if (
        n.kind !== "book" ||
        !titles.has(n.id) ||
        /\b(S&C|TASC|seminar|webinar|handout|articles?|magazine|newsletter|formula pack|video course|working paper|workshop|journals?|papers?|archive of metastock formulas|traders secret code course)\b/i.test(
          n.label,
        )
      )
        return;
      const owners = ix.adj[i].filter((j) => nodes[j].kind === "guru");
      if (!owners.length) return;
      books.add(i);
      const byline = ids.get(i) || [];
      if (byline.length > 1) bylines.set(i, byline);

      for (const owner of owners) append(authors, owner, i);
    });
    // Resolve additional credits only to an existing, unambiguous author profile.
    const profiles = new Map<string, number[]>();
    for (const owner of authors.keys()) {
      const name = normalize(nodes[owner].label);
      profiles.set(name, [...(profiles.get(name) || []), owner]);
    }
    for (const [b, credits] of bylines) {
      for (const credit of credits) {
        const matches = profiles.get(normalize(credit));
        if (matches?.length === 1 && !authors.get(matches[0])!.includes(b)) authors.get(matches[0])!.push(b);
      }
    }
    return { authors, books, bylines };
  }
  const library = Array.isArray(input) ? undefined : authorCatalogue(ix, nodes, input.catalogue);
  const { authors, books, bylines } = library ?? mappedBooks(Array.isArray(input) ? input : []);
  const methods = new Map<number, number[]>();
  const variantsOf = (book: number) => library
    ? [...new Set([...(library.sources.get(book) ?? [])].flatMap(b => ix.strategiesOf.get(b) ?? []))]
    : ix.strategiesOf.get(book) ?? [];
  nodes.forEach((n, i) => {
    if (n.kind === "method" && n.book) {
      const b = ix.byId.get(n.book);
      if (b !== undefined) for (const book of library?.editions.get(b) ?? [b])
        if (books.has(book)) append(methods, book, i);
    }
  });
  const combined = (ids: number[]) => [...new Set(ids.flatMap(variantsOf))];
  const all = combined([...books]);
  const search = new Set([...authors.keys(), ...books, ...Array.from(methods.values()).flat(), ...all]);
  for (const v of all)
    for (const j of ix.adj[v]) if (["style", "concept"].includes(nodes[j].kind)) search.add(j);
  function group(variants: number[], kinds: string[]) {
    const groups = new Map<number, number[]>();
    for (const v of variants)
      for (const j of ix.adj[v]) if (kinds.includes(nodes[j].kind)) append(groups, j, v);
    return groups;
  }
  function children(parent: Item | undefined, byAuthor: boolean): Item[] {
    const pool = parent?.variants ?? all;
    const kind = parent ? nodes[parent.key].kind : "root";
    const items: Item[] = [];
    const allowed = new Set(pool);
    function add(key: number, ids: number[], empty = false) {
      const variants = ids.filter((v) => allowed.has(v));
      if (empty || variants.length) items.push({ key, variants });
    }
    if (kind === "root" && !byAuthor) {
      for (const [key, variants] of group(pool, ["style"])) items.push({ key, variants });
    } else if (kind === "style") {
      const concepts = group(pool, ["concept"]);
      for (const [key, variants] of concepts) items.push({ key, variants });
      const tagged = new Set([...concepts.values()].flat());
      const variants = pool.filter((v) => !tagged.has(v));
      if (variants.length) items.push({ key: unassigned, variants });
    } else if (kind === "root" || kind === "concept") {
      for (const [key, ids] of authors)
        add(key, combined(ids), byAuthor);
    } else if (parent) {
      if (kind === "guru")
        for (const b of authors.get(parent.key) || []) add(b, variantsOf(b), byAuthor);
      if (kind === "book") for (const m of methods.get(parent.key) || []) add(m, ix.adj[m]);
      if (kind === "method") for (const v of pool) items.push({ key: v, variants: [v] });
    }
    if (byAuthor && kind === "root") return items.sort((a, b) =>
      Number(a.key === library?.unknown) - Number(b.key === library?.unknown) ||
      authors.get(b.key)!.length - authors.get(a.key)!.length ||
      nodes[a.key].label.localeCompare(nodes[b.key].label)
    );
    return items.sort(
      (a, b) =>
        Number(a.key === unassigned) - Number(b.key === unassigned) ||
        b.variants.length - a.variants.length ||
        nodes[a.key].label.localeCompare(nodes[b.key].label),
    );
  }
  function locate(key: number, byAuthor: boolean): Item[] {
    const node = nodes[key];
    const item = (k: number, variants: number[]) => ({ key: k, variants });
    if (node.kind === "style" || node.kind === "concept")
      return [
        item(
          key,
          ix.adj[key].filter((i) => search.has(i) && nodes[i].kind === "strategy"),
        ),
      ];
    if (node.kind === "guru")
      return [item(key, combined(authors.get(key) || []))];
    const b = node.kind === "book" ? key : (library?.byId ?? ix.byId).get(node.book!)!;
    const owner = library?.owners.get(b) ?? ix.adj[b].find((i) => authors.has(i))!;
    const path = locate(owner, byAuthor);
    path.push(item(b, variantsOf(b)));
    if (node.kind === "book") return path;
    const m = node.kind === "method" ? key : ix.adj[key].find((i) => nodes[i].kind === "method");
    if (m !== undefined)
      path.push(
        item(
          m,
          ix.adj[m].filter((i) => nodes[i].kind === "strategy"),
        ),
      );
    if (node.kind === "strategy") path.push(item(key, [key]));
    return path;
  }
  function shared(item: Item, mode: string) {
    if (mode === relations[2] && authors.has(item.key)) return authors.get(item.key)!;
    return [
      ...group(
        item.variants,
        mode === relations[0] ? ["style", "concept"] : mode === relations[1] ? ["primitive"] : ["book"],
      ).keys(),
    ];
  }
  return { library, nodes, unassigned, authors, books, bylines, all, children, search, locate, shared };
}
export type BookIndex = ReturnType<typeof bookIndex>;
// Follow real filtered branches. Prefer the trailing-stop example, but keep
// playback usable if the catalogue changes or a book has no mapped methods.
export function trendExample(index: BookIndex): Item[] {
  const root = index
    .children(undefined, false)
    .find((item) => index.nodes[item.key].id === "style:trend_following");
  function descend(item: Item): Item[] {
    const kind = index.nodes[item.key].kind;
    if (kind === "strategy") return [item];
    const choices = index.children(item, false);
    if (kind === "style") {
      const preferred = choices.findIndex((c) => index.nodes[c.key].id === "concept:trailing_stop");
      if (preferred > 0) choices.unshift(...choices.splice(preferred, 1));
    }
    for (const next of choices) {
      const rest = descend(next);
      if (rest.length) return [item, ...rest];
    }
    return [];
  }
  return root ? descend(root) : [];
}
export function compareDetails(a: Detail, b: Detail, rules: boolean) {
  if (rules) {
    if (!a.rules.length || !b.rules.length) return null;
    const words = (d: Detail) =>
      Array.from(new Set(d.rules.flatMap((r) => r.text.toLowerCase().match(/[a-z0-9.]+/g) || [])));
    const first = words(a),
      second = words(b);
    const dict = new Map([...first, ...second].map((w, i) => [w, i]));
    return jaccard(
      first.map((w) => dict.get(w)!).sort((a, b) => a - b),
      second.map((w) => dict.get(w)!).sort((a, b) => a - b),
    );
  }
  // Compare the same zero-cost captures across instruments, never unrelated dates or markets.
  const returns = (d: Detail) =>
    new Map(
      d.runs
        .filter((r) => r.zero_cost && r.cagr != null && r.id.includes("@"))
        .map((r) => [[r.market, r.instrument, r.id.split("@")[1]].join("|"), r.cagr!]),
    );
  const x = returns(a),
    y = returns(b),
    keys = [...x.keys()].filter((k) => y.has(k));
  if (keys.length < 3) return null;
  const center = (m: Map<string, number>) => {
    const avg = keys.reduce((s, k) => s + m.get(k)!, 0) / keys.length;
    return keys.map((k) => m.get(k)! - avg);
  };
  const u = center(x),
    v = center(y),
    scale = Math.hypot(...u) * Math.hypot(...v);
  return scale ? u.reduce((s, t, i) => s + t * v[i], 0) / scale : null;
}
