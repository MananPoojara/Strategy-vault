import { expect, it } from "vitest";
import { bookShot, approachArc, obliqueTilt, homeProgress, travel } from "../src/services/graph/bookCamera";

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

it("accelerates along each axis with no overshoot or reversal", () => {
  for (let key = 0; key < 16; key++) {
    const shot = bookShot(key, 1, false);
    const k = shot.rate;
    const samples = Array.from({ length: 11 }, (_, i) => travel(i / 10, k));
    expect(samples[0]).toBe(0);
    expect(samples[10]).toBe(1);
    let speed = 0;
    for (let i = 1; i < samples.length; i++) {
      const next = samples[i] - samples[i - 1];
      expect(next).toBeGreaterThan(speed);
      speed = next;
    }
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
it("pulls back directly to All at increasing speed for any depth", () => {
  for (const layers of [1, 2, 4, 6]) {
    let prev = 0,
      velocity = 0;
    for (let i = 1; i <= 100; i++) {
      const p = homeProgress(((2200 + layers * 250) * i) / 100, layers);
      expect(p - prev).toBeGreaterThan(velocity);
      velocity = p - prev;
      prev = p;
    }
    expect(prev).toBe(1);
    expect(homeProgress(9999, layers)).toBe(1);
  }
});
