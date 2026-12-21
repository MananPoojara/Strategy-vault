import { expect, it } from "vitest";
import {
  clusterDensity,
  centeredLabel,
  clusterStar,
  clusterCenter,
  galaxyDistance,
  motionRatio,
  renderRatio,
} from "../src/services/graph/bookCluster";
import { models } from "../src/services/graph/bookMap";
import { dandelion } from "../src/services/graph/cosmos";

it("offers only the three active universe models", () => {
  expect(models).toEqual(["Solar Galaxy", "Cosmic Web", "Original Universe"]);
});

it.each(models)("keeps %s spherical through the core and halo", (model) => {
  for (const halo of [false, true]) {
    const count = 3000;
    const variance = [0, 0, 0];
    let outer = 0;
    for (let i = 0; i < count; i++) {
      const { x, y, z, radius } = clusterStar(model, 347, i, count, halo);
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

it("keeps round systems near a shared plane with an open center", () => {
  for (const n of [2, 9, 11, 96, 512]) {
    const points = Array.from({ length: n }, (_, i) => clusterCenter(i, n, 0.57));
    for (const [x, y, z] of points) {
      expect(Math.hypot(x, z)).toBeGreaterThan(2.44);
      expect(Math.hypot(x, z)).toBeLessThan(4.96);
      expect(Math.abs(y)).toBeLessThanOrEqual(0.24);
    }
    expect(new Set(points.map((p) => p[1])).size).toBeGreaterThan(1);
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
  expect(renderRatio(1200, 850, 1)).toBe(2);
  expect(renderRatio(1920, 1080, 1.25)).toBe(2);
  expect(renderRatio(3840, 2160, 1)).toBe(1);
  expect(renderRatio(1920, 1080, 2)).toBe(2);
  expect(renderRatio(1920, 1080, 3)).toBe(2);
  expect(renderRatio(390, 810, 3)).toBe(3);
});

it("anchors a single name below its limb despite camera rounding and extreme zoom", () => {
  for (const delta of [-1e-8, 0, 1e-8]) {
    expect(centeredLabel(300 + delta, 200 - delta, 110, 32, 400)).toEqual([300, 322]);
    expect(centeredLabel(300 + delta, 200 - delta, 500, 48, 400)).toEqual([300, 346]);
  }
});

it("reduces the motion pixel budget progressively without changing paused resolution", () => {
  for (const [w, h] of [
    [1200, 850],
    [3840, 2160],
  ]) {
    let last = renderRatio(w, h, 2);
    for (const level of [0, 1, 2, 3, 4]) {
      const ratio = motionRatio(w, h, 2, level);
      expect(ratio).toBeLessThan(last);
      expect(w * h * ratio ** 2).toBeLessThanOrEqual(3500001);
      last = ratio;
    }
  }
});
it("mixes grains with bright giants and varies density predictably across clusters", () => {
  const sample = () => Array.from({ length: 1000 }, (_, i) => clusterStar(models[0], 71, i, 1000).size);
  const sizes = sample();
  expect(sizes).toEqual(sample());
  expect(Math.max(...sizes)).toBeGreaterThan(10 * Math.min(...sizes));
  expect(clusterDensity(71)).not.toEqual(clusterDensity(72));
});
