import { expect, it } from "vitest";
import {
  bookShot,
  entryArc,
  obliqueTilt,
  rewindDistance,
  rewindPhase,
  travel,
} from "../src/services/graph/bookCamera";

it("varies sibling paths and preserves timing when rebuilding for Back", () => {
  const shots = Array.from({ length: 32 }, (_, i) => bookShot(i, 2, true, 0.7));
  expect(new Set(shots.map((s) => s.turn)).size).toBe(4);
  for (const [i, shot] of shots.entries()) {
    const reverse = bookShot(i, 2, false);
    expect([reverse.turn, reverse.lift]).toEqual([shot.turn, shot.lift]);
    expect(Math.abs(shot.sweep)).toBeGreaterThan(0);
    expect(reverse.bend).toBe(shot.bend);
    expect(Math.abs(shot.tilt - 0.7)).toBeGreaterThan(0.2);
    expect(Math.abs(shot.tilt)).toBeGreaterThanOrEqual(0.35);
  }
});

it("accelerates along each axis with no overshoot or reversal", () => {
  for (let key = 0; key < 16; key++) {
    const shot = bookShot(key, 1, false);
    for (const k of [shot.turn, shot.lift]) {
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
    expect(next.bend).not.toBe(prior.bend);
    prior = next;
  }
});

it("accelerates through layer boundaries without resetting its clock", () => {
  const layers = 4;
  let last = 0,
    speed = 0;
  for (let ms = 50; ms <= 5250; ms += 50) {
    const distance = rewindDistance(ms, layers);
    expect(distance - last).toBeGreaterThan(speed);
    speed = distance - last;
    last = distance;
  }
  expect(last).toBe(layers);
  expect(rewindDistance(9999, layers)).toBe(layers);
  expect(rewindDistance(-1, layers)).toBe(0);
});
it("starts a continuous return from the current frame and ends at the parent", () => {
  for (const start of [0.31, 0.8, 1]) {
    expect(rewindPhase(0, start)).toBeCloseTo(start);
    expect(rewindPhase(0.5, start)).toBeLessThan(start);
    expect(rewindPhase(1, start)).toBe(0);
    expect(rewindPhase(1.01, start)).toBe(0);
  }
});

it("turns immediately and stays on a consistent arc all the way inward", () => {
  for (const direction of [-1, 1]) {
    for (const bend of [0.58, 0.8, 1.02]) {
      let distance = 1;
      for (let i = 1; i <= 100; i++) {
        const { along, across } = entryArc(i / 100, bend, direction);
        const next = Math.hypot(along, across);
        expect(next).toBeLessThan(distance);
        if (i < 100) expect(across * direction).toBeGreaterThan(0);
        distance = next;
      }
      expect(distance).toBeCloseTo(0);
    }
  }
});
