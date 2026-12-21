import { hash01 } from "./universe";

// Use a single rate per shot so pitch and heading never run ahead of the approach.
const shots = [
  // Crane up through the plane, wide orbit, descending approach, low tracking pass.
  { sweep: 0.55, tilt: 0.63, bank: -0.044, rate: 1.05 },
  { sweep: 1.11, tilt: 0.47, bank: 0.055, rate: 0.87 },
  { sweep: 0.78, tilt: -0.52, bank: -0.068, rate: 1.26 },
  { sweep: 0.96, tilt: 0.31, bank: 0.038, rate: 1.14 },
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
    // Keep sibling framings distinct even when changing pitch from a similar shot.
    const margin = (variation + 0.5) * 0.045;
    inclination = Math.abs(previousTilt) < (low + 0.66) / 2 ? 0.66 - margin : low + margin;
  }
  const tilt = Math.sign(previousTilt || shot.tilt) * inclination;
  const direction = previousSweep ? -Math.sign(previousSweep) : hash01(key, depth + 73) < 0.5 ? -1 : 1;
  return {
    ...shot,
    tilt,
    sweep: direction * (shot.sweep + variation * 0.42),
    bank: direction * (shot.bank + variation * 0.055),
  };
}

// Integrate a smoothstep velocity ramp. The middle keeps the exponential
// acceleration, but velocity and acceleration reach zero at both endpoints.
function ramp(t: number) {
  return t * t * t * (1 - 0.5 * t);
}

export function travel(t: number, acceleration: number, launch = 0.11) {
  if (t <= 0 || t >= 1) return t <= 0 ? 0 : 1;
  const settle = 0.29;
  const length = 1 - (launch + settle) / 2;
  let distance = t - launch / 2;
  if (t < launch) distance = launch * ramp(t / launch);
  if (t > 1 - settle) distance = length - settle * ramp((1 - t) / settle);
  const phase = distance / length;
  return acceleration === 0 ? phase : Math.expm1(acceleration * phase) / Math.expm1(acceleration);
}

// Roll a few degrees into the turn and level out for the reveal. The same
// function evaluated backwards gives exactly the same bank on the return.
export function flightBank(from: number, to: number, progress: number, sweep: number) {
  if (progress <= 0) return from;
  if (progress >= 1) return to;
  const weight = progress * progress * (3 - 2 * progress);
  const lean = 16 * progress * progress * (1 - progress) * (1 - progress);
  return from + (to - from) * weight + 0.069 * Math.sin(sweep) * lean;
}

// Leave the current plane in a broad continuous turn. Low shots rise for
// the establishing view, and higher shots glide down to a low horizon.
export function homeShot(azimuth: number, elevation: number, layers: number) {
  const depth = Math.min(6, Math.max(1, layers));
  return {
    azimuth: azimuth + 0.68 + 0.094 * depth,
    tilt: (elevation < 0 ? -1 : 1) * (Math.abs(elevation) < 0.49 ? 0.612 : 0.346),
    bank: -0.03,
  };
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

// Carry the orbit offset into the parent frame. Keeping angles unwrapped
// prevents a return from replaying rotations made while reading a layer.
export function returnBearing(parent: number, child: number, live: number) {
  return parent + (live - child);
}

// A separate, uninterrupted pullback. Depth affects duration, never direction.
export function homeDuration(layers: number) {
  return 3850 + Math.min(layers, 6) * 900;
}

export function homeProgress(ms: number, layers: number) {
  const duration = homeDuration(layers);
  // Begin withdrawing on the first frame while retaining the slow final ease.
  return travel(ms / duration, 0.66, 0);
}

// Allow time to read each chapter while the camera keeps moving.
export function playbackDuration(layers: number) {
  return 4200 + layers * 2300;
}

// Reserve the last part of one continuous sweep for the planet and its panel.
// The layer clock has no per-level easing or dwell.
export function playbackFrame(ms: number, layers: number) {
  const duration = playbackDuration(layers);
  const progress = travel(ms / duration, 0.15, 0.095);
  const phase = progress * (layers + 1);
  const systems = layers - 1;
  return {
    progress,
    passage: systems > 0 ? Math.min(1, phase / systems) : 1,
    planet: Math.max(0, (phase - systems) / 2),
    reached: Math.min(layers, Math.floor(phase + 0.5)),
  };
}

export const approachDuration = 3350;
export const flightDuration = approachDuration + 700;

// Find the instant the eye crosses into the dense part of this particular
// cluster. Solve on the recorded arc so Back uses the identical threshold.
export function entryTime(distance: number, radius: number, angle: number, rate: number) {
  let lo = 0,
    hi = 1;
  for (let i = 0; i < 16; i++) {
    const mid = (lo + hi) / 2;
    const remaining = distance * approachArc(travel(mid, rate), angle).distance;
    if (remaining > radius * 0.7) lo = mid;
    else hi = mid;
  }
  return hi * approachDuration;
}

// One continuous outward movement. Neighbouring layers share the same
// crossing and spin independently of the camera's uninterrupted heading.
export function homeLayer(progress: number, index: number, layers: number) {
  const phase = Math.max(-1, Math.min(1, progress * layers - index));
  const edge = Math.abs(phase);
  const direction = (layers - index) % 2 === 0 ? -1 : 1;
  return {
    opacity: 1 - edge * edge * (3 - 2 * edge),
    scale: Math.exp(-1.72 * phase),
    rotation: direction * phase * (0.68 + 0.09 * (index % 3)),
  };
}

// Continue inward at a constant distance per wheel tick past 2x.
// The two curves share a slope at the join and keep the same viewing direction.
export function eyeDistance(fit: number, zoom: number) {
  return zoom <= 2 ? fit / zoom : fit * 0.5 * (1 - Math.log(zoom / 2));
}

// The planet reaches its reading position as the explanation unfolds from its limb.
// Drive both motions from the same reversible flight clock, including interrupted visits.
export function planetFrame(width: number, height: number, t: number, key: number) {
  const ease = (phase: number) => {
    const x = Math.max(0, Math.min(1, phase));
    return x * x * (3 - 2 * x);
  };
  const compact = width < 760;
  const panelWidth = Math.min(660, width * (compact ? 0.92 : 0.59));
  const shift = compact ? 0 : (width - panelWidth) * 0.39;
  const left = (width - panelWidth) / 2 + shift;
  const radius = compact ? Math.min(width * 0.29, height * 0.31) : Math.min(left * 0.46, height * 0.36);
  // Keep the arc tied to this variant so Back retraces it even halfway through.
  const arc = [-1, 0.38, 1][key % 3];
  const panel = ease((t - 0.57) / 0.43);
  const bend = 4 * panel * (1 - panel);
  const gap = Math.min(32, left * 0.04);
  return {
    panelWidth,
    shift,
    radius,
    x: compact ? width * 0.81 : left - radius - gap,
    y: compact ? height * 0.18 : height / 2,
    approach: travel(t / 0.89, 0.6),
    panel,
    lift: arc * bend * Math.min(84, height * 0.13),
    tilt: arc * bend * 5,
    yaw: (1 - panel) * (22 + 18 * hash01(key, 32)),
    siblings: 1 - panel,
  };
}
