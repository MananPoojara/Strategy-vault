import { expect, it } from "vitest";
import {
  actAt,
  chapterAt,
  departure,
  fade,
  filmFlight,
  filmStart,
  landing,
  credits,
} from "../src/services/graph/film";
import { homeProgress, playbackFrame } from "../src/services/graph/bookCamera";
import lines from "../src/services/graph/filmLines.json";

it("keeps the real camera and six narrated chapters on the same clock", () => {
  expect(actAt(filmStart - 0.01)).toBe("opening");
  expect(actAt(filmStart)).toBe("inbound");
  expect(actAt(landing)).toBe("inbound");
  expect(actAt(departure)).toBe("return");
  expect([15, 18.5, 22.6, 25.8, 29.2, 32.5].map((t) => chapterAt(t, 6))).toEqual([1, 2, 3, 4, 5, 6]);
  expect(playbackFrame(filmFlight(landing, 6, true), 6).planet).toBe(1);
  expect(homeProgress(filmFlight(departure, 6, false), 6)).toBe(0);
  expect(homeProgress(filmFlight(credits - 1, 6, false), 6)).toBe(1);
});

it("preserves the welcome and leaves room for each line and the closing fade", () => {
  expect(lines[0][1]).toBe("Welcome to Strategy Vault.");
  lines.forEach(([start, text], i) => {
    expect(text).toBeTruthy();
    expect(Number(start)).toBeGreaterThan(Number(lines[i - 1]?.[0] ?? -1));
    expect(Number(start)).toBeLessThan(credits);
  });
  expect(fade(0, 0.45, 5.95, 1.2)).toBe(0);
  expect(fade(2.5, 0.45, 5.95, 1.2)).toBe(1);
  expect(fade(credits, 49.6, 55.6, 1.45)).toBe(0);
});
