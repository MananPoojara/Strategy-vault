import { hash01 } from "./universe";

// A small exponent moves that axis earlier. Staggering the axes bends the
// orbit without reversing any component of the camera motion.
const shots = [
  // High approach, wide orbit, below the disk, low tracking pass.
  { sweep: 0.72, tilt: 1.13, bank: -0.08, turn: 3.1, lift: 1.1 },
  { sweep: 1.94, tilt: 0.76, bank: 0.21, turn: 1.4, lift: 3.4 },
  { sweep: 1.24, tilt: -0.86, bank: -0.16, turn: 2.9, lift: 1.35 },
  { sweep: 1.56, tilt: 0.32, bank: 0.12, turn: 1.65, lift: 3.1 },
];

export function bookShot(key: number, depth: number, crowded: boolean, previousTilt?: number) {
  const index = Math.floor(hash01(key, depth + 31) * shots.length);
  const shot = shots[index];
  const variation = hash01(key, depth + 53) - 0.5;
  let tilt = shot.tilt + variation * 0.22;
  if (crowded && Math.abs(tilt) < 0.6) tilt += 0.32;
  // Adjacent levels should still change the viewing angle when their seeds coincide.
  if (previousTilt !== undefined && Math.abs(tilt - previousTilt) < 0.25) {
    tilt = Math.abs(previousTilt) > 0.88 ? Math.sign(tilt) * 0.58 : Math.sign(tilt) * 1.18;
  }
  return { ...shot, tilt, sweep: shot.sweep + variation * 0.42, bank: shot.bank + variation * 0.14 };
}

export function travel(t: number, acceleration: number) {
  return Math.expm1(acceleration * t) / Math.expm1(acceleration);
}
