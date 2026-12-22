import { existsSync, readFileSync } from "node:fs";
import { expect, it } from "vitest";
import { portraitFiles, portraitOf, sharedPortraits } from "../src/services/portraits";
const dir = `${process.cwd()}/../img/gurus/`; // vitest runs in frontend/react
it("has a picture file behind every listed author and every shared card", () => {
  expect(portraitFiles().filter((id) => !existsSync(`${dir}${id}.jpg`))).toEqual([]);
  expect(sharedPortraits().filter(([, file]) => !portraitFiles().includes(file))).toEqual([]);
});
it("gives an author without an identified photo no picture", () => {
  expect(portraitOf("lien")).toBe("img/gurus/lien.jpg");
  expect(portraitOf("p-kathy-lien")).toBe("img/gurus/lien.jpg");
  expect(portraitOf("vcode")).toBe("");
  expect(portraitOf("toString")).toBe("");
});
it("credits a source page for the photos added on 22 Dec 2026", () => {
  expect(readFileSync(`${dir}SOURCES.md`, "utf8")).toContain("(lien.jpg)");
});
