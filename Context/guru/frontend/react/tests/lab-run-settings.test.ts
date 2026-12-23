import { afterEach, describe, expect, it } from "vitest";
import { createElement } from "react";
import { mount, unmount } from "./fixtures/lab";
import { rulesSheet } from "../src/features/lab/trade-explain";
import { indicatorLines, runSettingLines, StrategyRunSummary } from "../src/features/lab/RunSettings";
import type { Catalogue, Spec } from "../src/features/lab/types";

const cat = {
  price_sources: ["close", "open", "high", "low", "volume"],
  indicators: [{ id: "supertrend", name: "Supertrend", category: "trend", placement: "price", computed: true, outputs: ["supertrend", "direction"], first: [], sparse: false, needs: {},
    params: [{ key: "atr_length", label: "ATR length", default: 10, min: 1, max: 500, step: 1, integer: true }, { key: "factor", label: "Factor", default: 3, min: 0.5, max: 20, step: 0.5, integer: false },
      { key: "mode", label: "Mode (0 TradingView, 1 AmiBroker, 2 AmiBroker + crossed-band rule)", default: 0, min: 0, max: 2, step: 1, integer: true }] }],
  portfolio: { baskets: [{ id: "ami-n50-nifty50cp141", label: "Nifty 50 C&P 141", members: 142, database: "NIFTY 50 C&P (With Aux On - Off)_Updated Till 11-11-2026" }] },
} as unknown as Catalogue;
const st = { s: "supertrend", p: { atr_length: 5, factor: 1, mode: 2 } };
const spec = {
  v: 1, entry: { all: [{ lhs: { s: "close" }, op: "crosses_above", rhs: { ...st, out: "supertrend", offset: 1 } }] }, exit: { any: [{ lhs: { ...st, out: "direction" }, op: "crosses_above", rhs: { value: 0 } }] },
  execution: { capital: 10000000, sizing: { pct_equity: 10 }, limits: { prev_bar_equity: true }, dead_stock: true, turnover_filter: true, aux1: true, skip_entry_on_circuit: true },
  portfolio: { universe: { basket: "ami-n50-nifty50cp141" }, mode: "signals", max_open: 10 },
} as unknown as Spec;

describe("Results › Rules & settings", () => {
  it("names each indicator's calculation in words", () => {
    expect(indicatorLines(spec, cat)).toEqual(["Supertrend 5, 1 · Calculation AmiBroker + crossed-band rule"]);
  });
  it("lists the portfolio and AFL settings the run used", () => {
    const rows = Object.fromEntries(runSettingLines(spec, cat, { from: "2000-01-03", to: "2026-10-12" }));
    expect(rows).toMatchObject({ Watchlist: "Nifty 50 C&P 141 · 142 names", "Maximum positions": "10", "Use previous bar equity for position sizing": "Yes", "Dead stock backtest": "Yes",
      "Turnover filter": "Yes", Aux1: "On", "UC: skip entry on an upper-circuit close": "Yes", "LC: hold a long's exit on a lower-circuit close": "No", "Position size": "10% of equity" });
    expect(rows.Database).toMatch(/NIFTY 50 C&P/);
    expect(rows["Position limits"]).toBeUndefined();
  });
});


afterEach(async () => { await unmount(); });
it("shows the selected AmiBroker database and watchlist in the narrow on-screen reminder and retains flags in Excel Rules", async () => {
  const period = { from: "2000-01-03", to: "2026-10-12" };
  const host = await mount(createElement(StrategyRunSummary, { spec, catalogue: cat, period, tested: period }));
  expect(host.textContent).toContain("NIFTY 50 C&P (With Aux On - Off) · till 11-11-2026");
  expect(host.textContent).toContain("Nifty 50 C&P 141 · 142 names");
  expect(host.textContent).not.toContain("Use previous bar equity");
  expect(host.textContent).not.toContain("UC: skip entry");
  const rows = Object.fromEntries(rulesSheet({ spec, own: spec, catalogue: cat }, { ...period, instrument: { ticker: spec.portfolio!.universe.basket! } }).filter(r => r.length === 2) as [string, string][]);
  expect(rows.Database).toBe("NIFTY 50 C&P (With Aux On - Off)_Updated Till 11-11-2026");
  expect(rows.Watchlist).toBe("Nifty 50 C&P 141 · 142 names");
  expect(rows["Use previous bar equity for position sizing"]).toBe("Yes");
  expect(rows["UC: skip entry on an upper-circuit close"]).toBe("Yes");
});
