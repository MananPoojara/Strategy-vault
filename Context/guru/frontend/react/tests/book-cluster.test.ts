import { expect, it } from "vitest";
import { clusterStar, clusterCenter, galaxyDistance, renderRatio } from "../src/services/graph/bookCluster";
import { models } from "../src/services/graph/bookMap";
import { dandelion } from "../src/services/graph/cosmos";

it.each(models)("keeps %s spherical through the core and halo", (model) => {
  for (const halo of [false, true]) {
    const count = 3000;
    const variance = [0, 0, 0];
    let outer = 0;
    for (let i = 0; i < count; i++) {
      const { x, y, z, radius } = clusterStar(models.indexOf(model), 347, i, count, halo);
      outer = Math.max(outer, radius);
      variance[0] += x * x;
      variance[1] += y * y;
      variance[2] += z * z;
    }
    expect(outer).toBeGreaterThan(0.97);
    expect(outer).toBeLessThanOrEqual(halo ? 1.12 : 1);
    expect(Math.max(...variance) / Math.min(...variance)).toBeLessThan(1.09);
  }
});
it("preserves the vertical extent of book spokes in the spherical view", () => {
  const { book } = dandelion([3, 4, 5, 6], 1, 42, 1);
  const [x, y, z] = book[0];
  expect(y / Math.hypot(x, y, z)).toBeCloseTo(0.75);
});

it("packs cluster centers closer vertically while retaining depth", () => {
  for (const n of [9, 96, 512]) {
    const points = Array.from({ length: n }, (_, i) => clusterCenter(i, n, 0.57));
    const r = n <= 12 ? 3.6 : 4.3;
    for (const [x, y, z] of points) expect(Math.hypot(x, y / 0.72, z)).toBeCloseTo(r);
    for (const axis of [0, 1, 2]) {
      expect(Math.max(...points.map((p) => p[axis]))).toBeGreaterThan(r * 0.62);
      expect(Math.min(...points.map((p) => p[axis]))).toBeLessThan(-r * 0.62);
    }
  }
  expect(clusterCenter(0, 1, 0)).toEqual([0, 0, 0]);
});
it("gives deeper galaxies progressively less parallax during camera travel", () => {
  const shift = (i: number) => Math.atan2(3.5, galaxyDistance(i));
  for (let i = 1; i < 84; i += 3) {
    expect(shift(i)).toBeGreaterThan(shift(i + 1));
    expect(shift(i + 1)).toBeGreaterThan(shift(i + 2));
  }
});

it("supports a native UHD buffer at normal and high display density", () => {
  expect(renderRatio(3840, 2160, 1)).toBe(1);
  expect(renderRatio(1920, 1080, 2)).toBe(2);
  expect(renderRatio(1920, 1080, 3)).toBe(2);
  expect(renderRatio(390, 810, 3)).toBe(3);
});
