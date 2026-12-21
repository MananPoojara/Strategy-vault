import { hash01 } from "./universe";

// A small exponent moves that axis earlier. Staggering the axes bends the
// orbit without reversing any component of the camera motion.
const shots = [
  // Rising approach, wide orbit, below the disk, low tracking pass.
  { sweep: 0.72, tilt: 0.6, bank: -0.08, turn: 3.1, lift: 1.1 },
  { sweep: 1.94, tilt: 0.44, bank: 0.21, turn: 1.4, lift: 3.4 },
  { sweep: 1.24, tilt: -0.5, bank: -0.16, turn: 2.9, lift: 1.35 },
  { sweep: 1.56, tilt: 0.32, bank: 0.12, turn: 1.65, lift: 3.1 },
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
    bend: 0.58 + 0.44 * hash01(key, depth + 85),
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

// Measure the entire return in layers. Keep velocity continuous at every boundary.
export function rewindDistance(elapsedMs: number, layers: number) {
  const duration = 1050 + 1050 * layers;
  const fraction = Math.min(1, Math.max(0, elapsedMs / duration));
  const initial = duration / 2750;
  return fraction * (initial + (layers - initial) * fraction);
}

// The recorded forward flight accelerates. Undo its easing on a multi-layer
// return so it doesn't brake to a crawl at the end of every segment.
export function rewindPhase(distance: number, initialProgress: number) {
  const remaining = 1 - Math.max(0, Math.min(1, distance));
  return Math.log1p(remaining * Math.expm1(1.65 * initialProgress)) / 1.65;
}

// Traverse a circular arc from the selected point to screen center. The
// tangent already turns at departure, while distance to center only shrinks.
export function entryArc(progress: number, bend: number, direction: number) {
  const phase = (1 - 2 * progress) * bend;
  const diameter = 1 / Math.sin(bend);
  return {
    along: (1 + Math.sin(phase) * diameter) / 2,
    across: (direction * (Math.cos(phase) - Math.cos(bend)) * diameter) / 2,
  };
}
