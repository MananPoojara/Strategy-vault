import { sphereDir } from "./cosmos";
import { hash01 } from "./universe";

// Use the same spherical envelope in every view. The radial density changes
// by model, independently of the direction, so rotation preserves the silhouette.
export function clusterStar(mode: number, key: number, i: number, count: number, halo = false) {
  const seed = key * 100003 + i;
  const f = hash01(seed, halo ? 71 : 3);
  let radius: number;
  if (halo) radius = 0.91 + 0.21 * f;
  else if (mode === 1) radius = i % 3 === 0 ? 0.47 + 0.12 * f : 0.91 + 0.09 * f;
  else if (mode === 2) radius = Math.sqrt(f);
  else if (mode === 3) radius = 0.67 + 0.33 * f * f;
  else if (mode === 4) radius = f ** 0.83;
  else radius = i % 4 === 0 ? f : Math.cbrt(f);
  const [x, y, z] = sphereDir(i, count, key + (halo ? 1 : 0) + 0.17 * hash01(seed, 9));
  return { x: x * radius, y: y * radius, z: z * radius, radius };
}
