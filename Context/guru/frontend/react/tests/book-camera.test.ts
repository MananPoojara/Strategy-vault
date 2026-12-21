import { expect, it } from "vitest";
import {
  playbackFrame,
  playbackDuration,
  planetFrame,
  eyeDistance,
  bookShot,
  approachArc,
  entryTime,
  approachDuration,
  flightDuration,
  flightBank,
  homeShot,
  obliqueTilt,
  homeProgress,
  returnBearing,
  homeDuration,
  homeLayer,
  travel,
} from "../src/services/graph/bookCamera";

it("varies sibling paths and preserves timing when rebuilding for Back", () => {
  const shots = Array.from({ length: 32 }, (_, i) => bookShot(i, 2, true, 0.7));
  expect(new Set(shots.map((s) => s.rate)).size).toBe(4);
  for (const [i, shot] of shots.entries()) {
    const reverse = bookShot(i, 2, false);
    expect(reverse.rate).toBe(shot.rate);
    expect(Math.abs(shot.sweep)).toBeGreaterThan(0);

    expect(Math.abs(shot.tilt - 0.7)).toBeGreaterThan(0.2);
    expect(Math.abs(shot.tilt)).toBeGreaterThanOrEqual(0.35);
  }
});

it("accelerates into each arc and settles without overshoot or reversal", () => {
  for (let key = 0; key < 16; key++) {
    const shot = bookShot(key, 1, false);
    const k = shot.rate;
    const samples = Array.from({ length: 11 }, (_, i) => travel(i / 10, k));
    expect(samples[0]).toBe(0);
    expect(samples[10]).toBe(1);
    let speed = 0;
    for (let i = 1; i < samples.length; i++) {
      const next = samples[i] - samples[i - 1];
      expect(next).toBeGreaterThan(0);
      if (i <= 7) expect(next).toBeGreaterThan(speed);
      if (i >= 9) expect(next).toBeLessThan(speed);
      speed = next;
    }
    expect(travel(0.001, k)).toBeLessThan(0.000001);
    expect(1 - travel(0.999, k)).toBeLessThan(0.000001);
  }
});

it("keeps nested arrivals oblique across layers, including automatic drift", () => {
  for (const crowded of [true, false]) {
    let previous = crowded ? -0.47 : 0.47;
    for (let key = 0; key < 100; key++) {
      const { tilt } = bookShot(key, 1 + (key % 6), crowded, previous);
      for (const drift of [-0.095, 0, 0.095]) {
        const angle = obliqueTilt(tilt + drift);
        expect(Math.abs(angle)).toBeLessThan(Math.PI / 4);
        expect(Math.sign(angle)).toBe(Math.sign(previous));
        expect(Math.abs(angle - previous)).toBeGreaterThan(0.04);
      }
      previous = tilt;
    }
  }
  expect(Math.abs(obliqueTilt(-Math.PI / 2))).toBeLessThan(Math.PI / 4);
  expect(obliqueTilt(Math.PI / 2)).toBeLessThan(Math.PI / 4);
});

it("varies the curve and alternates turn direction through nested layers", () => {
  const roots = Array.from({ length: 32 }, (_, key) => bookShot(key, 1, true));
  expect(new Set(roots.map((s) => Math.sign(s.sweep))).size).toBe(2);
  let prior = roots[0];
  for (let depth = 2; depth <= 12; depth++) {
    const next = bookShot(depth * 7, depth, false, prior.tilt, prior.sweep);
    expect(next.sweep * prior.sweep).toBeLessThan(0);
    expect(Math.abs(next.sweep)).not.toBe(Math.abs(prior.sweep));
    prior = next;
  }
});

it("approaches the entity on one arc with a continuous tangent", () => {
  for (const angle of [0, 0.3, 0.86, 1.34, 1.8]) {
    let distance = 1;
    for (let i = 1; i <= 100; i++) {
      const u = i / 100;
      const arc = approachArc(u, angle);
      const x = arc.start + arc.end * Math.cos(angle);
      const y = arc.end * Math.sin(angle);
      expect(Math.atan2(y, x)).toBeCloseTo(u * angle);
      expect(arc.distance).toBeLessThan(distance);
      distance = arc.distance;
    }
    expect(distance).toBe(0);
  }
});
it("pulls back to All in a single direction before easing into orbit at any depth", () => {
  for (const layers of [1, 2, 4, 6]) {
    let prev = 0,
      velocity = 0;
    for (let i = 1; i <= 100; i++) {
      const p = homeProgress((homeDuration(layers) * i) / 100, layers);
      expect(p - prev).toBeGreaterThan(0);
      if (i <= 71) expect(p - prev).toBeGreaterThan(velocity);
      if (i >= 84) expect(p - prev).toBeLessThan(velocity);
      velocity = p - prev;
      prev = p;
    }
    expect(prev).toBe(1);
    expect(homeProgress(2200 + layers * 250, layers)).toBeLessThan(1);
    expect(homeProgress(9999, layers)).toBe(1);
  }
});

it("keeps the establishing shot on the same side of the disk and advances around the orbit", () => {
  for (const layers of [1, 2, 5, 12]) {
    for (const elevation of [-0.69, -0.36, 0.25, 0.7]) {
      const shot = homeShot(6.2, elevation, layers);
      expect(shot.azimuth).toBeGreaterThan(6.2);
      expect(shot.azimuth - 6.2).toBeLessThan(Math.PI / 2);
      expect(Math.sign(shot.tilt)).toBe(Math.sign(elevation));
      expect(Math.abs(shot.tilt)).toBeLessThan(0.64);
      expect(Math.abs(shot.tilt - elevation)).toBeGreaterThan(0.1);
    }
  }
});
it("leans into each turn and settles level with the recorded pose", () => {
  for (const sweep of [-1.2, 0.83]) {
    expect(flightBank(0.08, -0.06, 0, sweep)).toBe(0.08);
    expect(flightBank(0.08, -0.06, 1, sweep)).toBe(-0.06);
    expect(Math.sign(flightBank(0, 0, 0.5, sweep))).toBe(Math.sign(sweep));
    for (let i = 0; i <= 100; i++) {
      expect(Math.abs(flightBank(0.08, -0.06, i / 100, sweep))).toBeLessThan(0.15);
    }
  }
});

it("waits for the camera to enter clusters of different sizes before revealing their contents", () => {
  for (const angle of [0, 0.8, 1.4, 1.8]) {
    for (const distance of [4, 10, 28]) {
      let previous = 0;
      for (const radius of [2.6, 1, 0.14]) {
        const ms = entryTime(distance, radius, angle, 1.05);
        const at = (time: number) =>
          distance * approachArc(travel(time / approachDuration, 1.05), angle).distance;
        expect(ms).toBeGreaterThan(previous);
        expect(at(ms)).toBeLessThanOrEqual(radius * 0.7);
        expect(at(ms - 1)).toBeGreaterThan(radius * 0.7);
        expect(flightDuration - ms).toBeGreaterThanOrEqual(450);
        previous = ms;
      }
    }
  }
});

it("passes every ancestor once with continuous coverage and independent rotations", () => {
  for (const layers of [1, 2, 4, 6]) {
    for (let i = 0; i <= layers; i++) {
      const center = homeLayer(i / layers, i, layers);
      expect(center.opacity).toBe(1);
      expect(center.scale).toBe(1);
      expect(center.rotation).toBeCloseTo(0);
      if (i > 0 && i < layers) {
        const before = homeLayer((i - 0.4) / layers, i, layers);
        const after = homeLayer((i + 0.4) / layers, i, layers);
        expect(before.scale).toBeGreaterThan(after.scale);
        expect(before.rotation * after.rotation).toBeLessThan(0);
        expect(before.rotation * homeLayer((i + 0.6) / layers, i + 1, layers).rotation).toBeLessThan(0);
      }
    }
    for (let frame = 0; frame <= 100; frame++) {
      const stack = Array.from({ length: layers + 1 }, (_, i) => homeLayer(frame / 100, i, layers));
      expect(stack.reduce((sum, l) => sum + l.opacity, 0)).toBeCloseTo(1);
      expect(stack.filter((l) => l.opacity > 0).length).toBeLessThanOrEqual(2);
    }
  }
});

it("carries the current viewing angle through Back without unwinding the orbit", () => {
  for (const offset of [0, -1.7, Math.PI, 8 * Math.PI + 0.9, -12 * Math.PI]) {
    const live = 1.4 + offset;
    const outer = returnBearing(0.2, 1.4, live);
    expect(outer).toBeCloseTo(0.2 + offset);
    expect(live - outer).toBeCloseTo(1.2);
  }
});

it("starts the All pullback on the first frame even at maximum depth", () => {
  for (const layers of [1, 3, 6]) {
    expect(homeProgress(0, layers)).toBe(0);
    expect(homeProgress(16, layers)).toBeGreaterThan(0.001);
  }
});

it("passes through the origin continuously on inward wheel movement", () => {
  const center = 2 * Math.E;
  expect(eyeDistance(12, 1)).toBe(12);
  expect(eyeDistance(12, 2)).toBe(6);
  expect(eyeDistance(12, center)).toBeCloseTo(0);
  expect(eyeDistance(12, 10)).toBeLessThan(0);
});

it("unfolds the explanation after the planet approaches and keeps it in frame", () => {
  for (const [w, h] of [
    [390, 480],
    [1200, 640],
    [1920, 940],
  ]) {
    const halfway = planetFrame(w, h, 0.5, 1);
    expect(halfway.approach).toBeGreaterThan(0.4);
    expect(halfway.panel).toBe(0);
    const end = planetFrame(w, h, 1, 1);
    expect(end.panel).toBe(1);
    expect(end.siblings).toBe(0);
    expect(end.panelWidth / 2 + end.shift).toBeLessThan(w / 2);
    if (w >= 760) {
      expect(end.x - end.radius).toBeGreaterThan(0);
      expect(end.x + end.radius).toBeLessThan((w - end.panelWidth) / 2 + end.shift);
    }
  }
});

it("varies the panel arc by planet and settles at the same reading position", () => {
  const frame = (key: number, t: number) => planetFrame(1200, 640, t, key);
  expect(frame(3, 0.78).lift).toBeLessThan(0);
  expect(frame(5, 0.78).lift).toBeGreaterThan(0);
  for (const key of [3, 4, 5]) {
    const end = frame(key, 1);
    expect(end.shift).toBeCloseTo(210.6);
    expect(end.lift).toBeCloseTo(0);
    expect(end.tilt).toBeCloseTo(0);
    expect(end.yaw).toBeCloseTo(0);
  }
});

it("crossfades the other planets and explanation on the same clock in both directions", () => {
  for (const t of [0, 0.57, 0.65, 0.785, 0.94, 1, 0.94, 0.785, 0.65, 0.57, 0]) {
    const { panel, siblings } = planetFrame(1200, 640, t, 4);
    expect(panel + siblings).toBeCloseTo(1);
    if (t === 0.785) expect(siblings).toBeCloseTo(0.5);
  }
});

it.each([5, 6])("crosses %i playback layers without intermediate camera stops", (layers) => {
  const seen = new Set<number>();
  let previous = playbackFrame(0, layers);
  const duration = playbackDuration(layers);
  expect(duration).toBeGreaterThanOrEqual(15000);
  let lastChapter = 0;
  for (let ms = 0; ms < duration + 16; ms += 16) {
    const frame = playbackFrame(ms, layers);
    if (frame.reached !== previous.reached) {
      expect(ms - lastChapter).toBeGreaterThan(1600);
      lastChapter = ms;
    }
    seen.add(frame.reached);
    if (ms && previous.progress < 1) expect(frame.progress).toBeGreaterThan(previous.progress);
    if (ms && previous.passage < 1) expect(frame.passage).toBeGreaterThan(previous.passage);
    if (frame.planet > 0) expect(frame.passage).toBe(1);
    previous = frame;
  }
  expect([...seen]).toEqual(Array.from({ length: layers + 1 }, (_, i) => i));
  expect(previous).toEqual({ progress: 1, passage: 1, planet: 1, reached: layers });
});
