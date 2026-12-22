import { expect, it } from "vitest";
import { readLandingData } from "../src/services/landing-data";
const good = { schema: 1, asOf: "int-1 22 Dec 2026, 15:53 IST", reader: [], faces: [], covers: [{ id: "a", cover: "data/covers/a.jpg" }], proof: { books: 3, authors: 2, coded: 2, tested: 1 } };
it("accepts a complete landing file and sends anything else to the full library", () => {
  expect(readLandingData(good)).toBe(good);
  for (const bad of [null, {}, { ...good, schema: 2 }, { ...good, covers: [] }, { ...good, faces: undefined }, { ...good, asOf: undefined }, { ...good, proof: undefined }, { ...good, proof: { ...good.proof, tested: 0 } }, { ...good, proof: { ...good.proof, coded: "2" } }]) expect(readLandingData(bad)).toBeNull();
});
