import { expect, it } from "vitest";
import { bookShot, travel } from "../src/services/graph/bookCamera";

it("varies sibling paths and preserves timing when rebuilding for Back", () => {
  const shots = Array.from({ length: 32 }, (_, i) => bookShot(i, 2, true, 0.7));
  expect(new Set(shots.map((s) => s.turn)).size).toBe(4);
  for (const [i, shot] of shots.entries()) {
    const reverse = bookShot(i, 2, false);
    expect([reverse.turn, reverse.lift]).toEqual([shot.turn, shot.lift]);
    expect(shot.sweep).toBeGreaterThan(0);
    expect(Math.abs(shot.tilt - 0.7)).toBeGreaterThan(0.2);
    expect(Math.abs(shot.tilt)).toBeGreaterThan(0.5);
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
