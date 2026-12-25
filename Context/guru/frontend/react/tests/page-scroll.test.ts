import { readFileSync } from "node:fs";
import { expect, it } from "vitest";
import { isBacktestPage } from "../src/app/smooth-scroll";
it("backtest pages scroll natively, the other pages keep the smooth scroll", () => {
  expect(["#/s/ats_1234", "#/s/ats_1234?side=long", "#/s/ats_1234/optim"].every(isBacktestPage)).toBe(true);
  expect(["", "#/", "#/strategies", "#/guru/connors", "#/saved"].some(isBacktestPage)).toBe(false);
});
it("every chart leaves the wheel to the page", () => {
  for (const file of ["src/compat/runtime.js", "src/components/PristineStrategyReport.tsx", "src/components/RulesVisualGuide.tsx"]) {
    for (const call of readFileSync(file, "utf8").split(".createChart(").slice(1)) expect(call.slice(0, 1100), file).toMatch(/PAGE_KEEPS_WHEEL|handleScroll:false/);
  }
});
