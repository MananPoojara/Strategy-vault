import { expect, it } from "vitest";
import { readFileSync } from "node:fs";

// PROTECTED (user, 25 Dec 2026): "Open in Vault" must switch pages smoothly. A merge that drops this froze every click for 4 s.
it("keeps the smooth graph → Strategy Vault page switch", () => {
  const atlas = readFileSync("src/pages/graph/BookAtlas.tsx", "utf8");
  const open = atlas.slice(atlas.indexOf("function openReport"), atlas.indexOf("function Atlas("));
  expect(open).toContain("startViewTransition");
  expect(open).toContain("MutationObserver");
  expect(open).toContain('classList.add("vt-open-vault")');
  // Frames are paused inside the transition callback, so waiting for one deadlocks until Chrome's timeout.
  expect(open).not.toMatch(/requestAnimationFrame\s*\(/);
  expect(atlas).toContain("onClick={openReport}");
  const css = readFileSync("src/styles.css", "utf8");
  expect(css).toContain(".vt-open-vault::view-transition-old(root)");
  expect(css).toContain(".vt-open-vault::view-transition-new(root)");
});
