import { it, expect } from "vitest";
import { focusLayout } from "../src/services/graph/bookFocus";
import { charts } from "../src/services/graph/bookMap";

it.each(charts)("centers %s with every page size and keeps cards separate", (chart) => {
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
