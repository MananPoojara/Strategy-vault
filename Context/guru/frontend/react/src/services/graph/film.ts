import type { BookIndex } from "./bookMap";
import type { Indexed } from "./model";

export const credits = 69;
export const portraits = [32.6, 37.2, 41.8];
export const cutTimes = [9.4, 16, ...portraits, 46.6, 61.8];

export function fade(t: number, from: number, to: number, edge: number) {
  const u = Math.max(0, Math.min(1, (t - from) / edge, (to - t) / edge));
  return u * u * (3 - 2 * u);
}

// Count by book ID. Multiple rules and bylines must not inflate the finding.
export function filmData(index: BookIndex, ix: Indexed, catalogue: number) {
  const { nodes, books, authors } = index;
  const tag = ix.byId.get("concept:time_exit");
  if (tag === undefined || catalogue <= 4000) return;
  const connected = [...books].filter((b) => ix.strategiesOf.get(b)?.some((v) => ix.adj[v].includes(tag)));
  const profiles = [...authors].map(([key, titles]) => ({
    key,
    name: nodes[key].label,
    titles,
    linked: titles.some((b) => connected.includes(b)),
  }));
  const cast = [
    ["Jeff Cooper", "The 5 Day Momentum Method"],
    ["Dave Landry", "Dave Landry on Swing Trading"],
    ["Larry Williams", "Long-Term Secrets to Short-Term Trading"],
  ].flatMap(([name, title]) => {
    const book = profiles
      .find((p) => p.name === name)
      ?.titles.find((b) => nodes[b].label === title && connected.includes(b));
    return book === undefined ? [] : [{ name, title, book }];
  });
  // Never pair a recorded author with an unrelated title after a pack change.
  if (cast.length !== 3) return;
  return {
    profiles,
    connected,
    cast,
    catalogue,
    books: books.size,
    variants: new Set(index.all).size,
    strategies: [...index.search].filter((i) => nodes[i].kind === "method").length,
    linked: profiles.filter((p) => p.linked).length,
  };
}
export type Archive = NonNullable<ReturnType<typeof filmData>>;
