import { hash01 } from "./universe";

// Use a single rate per shot so pitch and heading never run ahead of the approach.
const shots = [
  { sweep: 0.65, tilt: 0.6, bank: -0.08, rate: 1.3 },
  { sweep: 1.04, tilt: 0.44, bank: 0.14, rate: 1.1 },
  { sweep: 0.82, tilt: -0.5, bank: -0.12, rate: 1.5 },
  { sweep: 0.94, tilt: 0.32, bank: 0.1, rate: 1.2 },
];

export function bookShot(
  key: number,
  depth: number,
  crowded: boolean,
  previousTilt?: number,
  previousSweep?: number,
) {
  const index = Math.floor(hash01(key, depth + 31) * shots.length);
  const shot = shots[index];
  const variation = hash01(key, depth + 53) - 0.5;
  const low = crowded ? 0.35 : 0.29;
  let inclination = Math.max(low, Math.abs(shot.tilt) + variation * 0.1);
  // Vary the pitch without crossing the disk while the new layer unfolds.
  if (previousTilt !== undefined && Math.abs(inclination - Math.abs(previousTilt)) < 0.21) {
    inclination = Math.abs(previousTilt) < (low + 0.66) / 2 ? 0.66 : low;
  }
  const tilt = Math.sign(previousTilt || shot.tilt) * inclination;
  const direction = previousSweep ? -Math.sign(previousSweep) : hash01(key, depth + 73) < 0.5 ? -1 : 1;
  return {
    ...shot,
    tilt,
    sweep: direction * (shot.sweep + variation * 0.42),
    bank: direction * (shot.bank + variation * 0.14),
  };
}

export function travel(t: number, acceleration: number) {
  return Math.expm1(acceleration * t) / Math.expm1(acceleration);
}

// Keep the 3D camera within 42 degrees of the disk, including orbit drift.
export function obliqueTilt(angle: number) {
  const limit = (42 * Math.PI) / 180;
  return Math.max(-limit, Math.min(limit, angle));
}

// A single circular approach in the plane through the initial sightline
// and the arrival tangent. Distance is measured in units of the initial chord.
export function approachArc(progress: number, angle: number) {
  const sine = Math.sin(angle);
  if (sine < 1e-5) return { start: 1 - progress, end: progress, distance: 1 - progress };
  const start = Math.sin((1 - progress) * angle) / sine;
  return {
    start,
    end: Math.sin(progress * angle) / sine,
    distance: angle < Math.PI / 2 ? start : 1 - progress,
  };
}

// A separate, uninterrupted pullback. Depth affects duration, never direction.
export function homeProgress(ms: number, layers: number) {
  const duration = 2200 + Math.min(layers, 6) * 250;
  return travel(Math.min(1, Math.max(0, ms / duration)), 1.15);
}
