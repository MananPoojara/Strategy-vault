import { expect, it } from "vitest";
import { existsSync } from "node:fs";
import { credits, cutTimes, fade, filmData } from "../src/services/graph/film";
import type { BookIndex } from "../src/services/graph/bookMap";
import type { Indexed } from "../src/services/graph/model";
import lines from "../src/services/graph/filmLines.json";

it("counts distinct books across several credits and several tagged rules", () => {
  const names = [
    "Jeff Cooper",
    "Dave Landry",
    "Larry Williams",
    "The 5 Day Momentum Method",
    "Dave Landry on Swing Trading",
    "Long-Term Secrets to Short-Term Trading",
  ];
  const b = {
    nodes: names.map((label) => ({ label })),
    books: new Set([3, 4, 5]),
    authors: new Map([
      [0, [3, 4]],
      [1, [4]],
      [2, [5]],
    ]),
    all: [6, 7, 8, 9, 9],
    search: new Set(),
  } as unknown as BookIndex;
  const ix = {
    byId: new Map([["concept:time_exit", 10]]),
    strategiesOf: new Map([
      [3, [6, 7]],
      [4, [8]],
      [5, [9]],
    ]),
    adj: Array.from({ length: 10 }, () => [10]),
  } as unknown as Indexed;
  const data = filmData(b, ix, 4726);
  expect(data?.connected).toEqual([3, 4, 5]);
  expect(data?.variants).toBe(4);
  expect(data?.linked).toBe(3);
  expect(data?.cast.map((c) => c.book)).toEqual([3, 4, 5]);
  ix.adj[8] = [];
  expect(filmData(b, ix, 4726)).toBeUndefined();
});

it("orders the shots and narration inside the film", () => {
  expect(lines[0][1]).toBe("Welcome to Strategy Vault.");
  for (const times of [cutTimes, lines.map(([n]) => Number(n))]) {
    expect(times).toEqual([...times].sort((a, b) => a - b));
    expect(times.at(-1)).toBeLessThan(credits);
  }
  expect(fade(11, 9.4, 16, 1)).toBe(1);
  expect(fade(16, 9.4, 16, 1)).toBe(0);
});

it("keeps the film audio in the repository so Play film is not hidden", () => {
  // BookAtlas hides Play film when vault-film.mp3 is absent; fail the build instead.
  for (const f of ["vault-film.mp3", "adrift.mp3"])
    expect(existsSync(`src/pages/graph/${f}`)).toBe(true);
});
