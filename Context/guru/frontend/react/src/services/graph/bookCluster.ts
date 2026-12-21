import { sphereDir } from "./cosmos";
import { hash01 } from "./universe";

// Use the same spherical envelope in every view. The radial density changes
// by model, independently of the direction, so rotation preserves the silhouette.
export function clusterStar(mode: number, key: number, i: number, count: number, halo = false) {
  const seed = key * 100003 + i;
  const f = hash01(seed, halo ? 71 : 3);
  let radius: number;
  if (halo) radius = 0.96 + 0.12 * f;
  else if (i % 5 === 0) radius = 0.94 + 0.06 * f;
  else if (mode === 1) radius = i % 3 === 0 ? 0.47 + 0.12 * f : 0.91 + 0.09 * f;
  else if (mode === 2) radius = Math.sqrt(f);
  else if (mode === 3) radius = 0.67 + 0.33 * f * f;
  else if (mode === 4) radius = f ** 0.83;
  else radius = i % 4 === 0 ? f : Math.cbrt(f);
  const [x, y, z] = sphereDir(i, count, key + (halo ? 1 : 0) + 0.17 * hash01(seed, 9));
  return { x: x * radius, y: y * radius, z: z * radius, radius };
}

// Keep a clear central opening and a slight rise and fall around the orbit.
// Larger groups fill an annulus in equal-area increments along a golden spiral.
export function clusterCenter(index: number, count: number, bearing: number): [number, number, number] {
  if (count === 1) return [0, 0, 0];
  const ring = count <= 10;
  const angle = bearing + index * (ring ? (2 * Math.PI) / count : Math.PI * (3 - Math.sqrt(5)));
  const radius = ring ? 4.08 : Math.sqrt(2.45 ** 2 + ((4.95 ** 2 - 2.45 ** 2) * index) / (count - 1));
  const height = 0.24 * Math.sin(index * 2.4 + 0.8);
  return [radius * Math.sin(angle), height, radius * Math.cos(angle)];
}

// Stagger distances across the sky and keep them stable during camera flights.
export function galaxyDistance(index: number) {
  return (108 + 25 * hash01(index, 90)) * 1.8 ** ((index + 2) % 3);
}

// Allow high-density displays to use their native resolution up to a UHD
// frame. Use two samples per axis on standard displays to resolve small stars.
export function renderRatio(width: number, height: number, dpr: number) {
  return Math.min(Math.max(2, dpr), 3, Math.sqrt((3840 * 2160) / (width * height)));
}

// At the optical center the radial direction is undefined. Anchor the name
// below the visible limb instead of following floating-point camera jitter.
export function centeredLabel(px: number, py: number, radius: number, height: number, h: number) {
  return [Math.round(px), Math.round(Math.max(4, Math.min(py + radius + 12, h - height - 6)))];
}

// Reduce fill cost in motion, while retaining full resolution for still frames.
export function motionRatio(w: number, h: number, dpr: number, level: number) {
  const ceiling = [1.65, 1.3, 1, 0.92, 0.85][level];
  const budget = [3500000, 2400000, 1800000, 1500000, 1200000][level];
  return Math.min(renderRatio(w, h, dpr), ceiling, Math.sqrt(budget / (w * h)));
}
