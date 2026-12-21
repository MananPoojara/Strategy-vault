import { it, expect } from "vitest";
import { focusLayout, focusType } from "../src/services/graph/bookFocus";
import { charts } from "../src/services/graph/bookMap";

it.each(charts)("centers %s with small branches and keeps cards separate", (chart) => {
  for (const [width, height] of [
    [320, 270],
    [390, 550],
    [844, 175],
    [1200, 650],
    [1920, 880],
  ]) {
    for (let count = 1; count <= 10; count++) {
      const { points, cardW, cardH, midX, midY, fit } = focusLayout(chart, count, width, height);
      const cells = [[0, 0], ...points];
      expect(points.length).toBe(count);
      expect(fit).toBeGreaterThan(0);
      for (const [axis, center, size, limit] of [
        [0, midX, cardW, width],
        [1, midY, cardH, height],
      ]) {
        const offsets = cells.map((point) => (point[axis] - center) * fit);
        expect(Math.min(...offsets)).toBeCloseTo(-Math.max(...offsets));
        expect(Math.max(...offsets) + (size * fit) / 2).toBeLessThan(limit);
      }
      for (const [i, [x, y]] of cells.entries()) {
        for (const [a, b] of cells.slice(i + 1)) {
          expect(Math.abs(a - x) > cardW || Math.abs(b - y) > cardH).toBe(true);
        }
      }
    }
  }
});

it.each(charts)("fits complete large layers in %s, with no hidden or overlapping cards", (chart) => {
  for (const [w, h] of [
    [1366, 560],
    [390, 540],
    [320, 270],
    [844, 180],
    [100, 1400],
  ]) {
    for (const count of [11, 12, 17, 25, 48, 70, 109, 155, 513]) {
      const { points, cardW, cardH, midX, midY, fit } = focusLayout(chart, count, w, h);
      expect(points).toHaveLength(count);
      expect(fit).toBeGreaterThan(0);
      const all = [[0, 0], ...points];
      expect(
        all.every(
          ([x, y]) =>
            (Math.abs(x - midX) + cardW / 2) * fit < w / 2 && (Math.abs(y - midY) + cardH / 2) * fit < h / 2,
        ),
      ).toBe(true);
      const sorted = all.sort((a, b) => a[1] - b[1] || a[0] - b[0]);
      expect(
        sorted.every(
          ([x, y], i) =>
            !i || y - sorted[i - 1][1] > cardH || (y === sorted[i - 1][1] && x - sorted[i - 1][0] > cardW),
        ),
      ).toBe(true);
    }
  }
});

it("enlarges small groups and tapers to the existing subcard sizes", () => {
  const size = (count: number) => focusType(count, 260, 98, false);
  expect(size(1)).toEqual(size(8));
  expect(size(8)).toEqual({ name: 22, caption: 15 });
  for (let count = 9; count <= 48; count++) {
    expect(size(count).name).toBeLessThan(size(count - 1).name);
    expect(size(count).caption).toBeLessThan(size(count - 1).caption);
  }
  expect(size(155)).toEqual({ name: 15, caption: 12 });
  expect(focusType(155, 136, 40, true).name).toBe(14);
  expect(focusType(8, 150, 46, true).name).toBeGreaterThan(15);
});
