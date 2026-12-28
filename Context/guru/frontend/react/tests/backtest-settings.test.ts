import {describe, expect, it} from "vitest";
import {readFileSync} from "node:fs";
import {draftErrors, draftPatch} from "../src/components/StrategySettings";
import {returnDisplay} from "../src/services/return-display";

const run = {trades: [{open: false, ret: 0.1}, {open: false, ret: -0.05}, {open: true, ret: 0.2}]};
const draft = {equity: "1000000", sizeMode: "compound", sizePct: "50", alloc: "1000000", brokerage: "0.03", slippage: "0.3", rollLong: "1", rollShort: "0.5", deadStock: "1", penny: "10", maxPos: "1"};

describe("backtest settings", () => {
  it("full account = today's numbers", () => {
    expect(returnDisplay(run, "fixed", null, null, {weight: 1}).value).toBeCloseTo(0.05, 12);
    expect(returnDisplay(run, "compound", null, null, {weight: 1}).value).toBeCloseTo(1.1 * 0.95 - 1, 12);
  });
  it("% of equity compounds the used share; fixed amount scales the sum", () => {
    expect(returnDisplay(run, "compound", null, null, {weight: 0.5}).value).toBeCloseTo(1.05 * 0.975 - 1, 12);
    expect(returnDisplay(run, "fixed", null, null, {weight: 0.1}).value).toBeCloseTo(0.005, 12);
  });
  it("brokerage % becomes engine bps; bad values are named", () => {
    expect(draftPatch(draft as never)).toMatchObject({report_mode: "compound", cost: "3", slip: "0.3", roll_long: "1", roll_short: "0.5", dead_stock: "1", penny: "10", size_pct: "50"});
    // the cost buttons start off; a typed amount switches its button on, an untouched or default amount does not
    expect(draftPatch(draft as never)).not.toHaveProperty("slip_on");
    expect(draftPatch({...draft, slippage: "0.5"} as never, false, draft as never)).toMatchObject({slip: "0.5", slip_on: "1"});
    expect(draftPatch(draft as never, false, {...draft, slippage: "0.5"} as never)).not.toHaveProperty("slip_on");
    expect(draftErrors(draft as never)).toEqual({});
    expect(Object.keys(draftErrors({...draft, sizeMode: "fixed", alloc: "2000000", brokerage: "6", sizePct: "0"} as never))).toEqual(["alloc", "brokerage"]);
  });
  it("the period bar changes only the dates; costs, filters and sizing stay as set in the popup", () => {
    const runtime = readFileSync("src/compat/runtime.js", "utf8");
    const submit = runtime.slice(runtime.indexOf("if (e.target.id !== 'period') return;"), runtime.indexOf("document.addEventListener('click', e => { const b = e.target.closest('[data-period]')"));
    expect(submit).toContain("go(R.path, { ...S, from: from <= t.first ? '' : from, to: to >= t.last ? '' : to }); });");
    expect(submit).not.toMatch(/cost\s*=|slippage\s*=|rollover\s*=|penny|dead_stock/);
    expect(runtime).not.toContain('name="slippage" value="${esc(S.slippage)}"');
    expect(runtime).not.toContain('data-react-slot="strategy-params"');
  });
});

