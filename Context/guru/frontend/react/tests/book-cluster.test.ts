import { expect, it } from "vitest";
import { clusterStar } from "../src/services/graph/bookCluster";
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
