import { afterEach, expect, it, vi } from "vitest";
import { act, useState } from "react";
import * as lab from "../src/features/lab/client";
import { OptimizePanel } from "../src/features/lab/OptimizePanel";
import { evalTemplate, optimizationList, optimizationWorkbook, sheetFileName, withoutAtrOutOfOrder } from "../src/features/lab/optimize-sheet";
import { xlsx } from "../src/features/lab/xlsx";
import { defaultSpec } from "../src/features/lab/spec-model";
import type { OptimizeResult, PortfolioOptimizeResult, Spec } from "../src/features/lab/types";
import { catalogueFixture as cat, fetchRouter, flush, jsonResponse, mount, optimizeFixture, unmount } from "./fixtures/lab";
import { portfolioCatalogueFixture, portfolioResultFixture } from "./fixtures/portfolio";

const saved: { name: string; bytes: Uint8Array }[] = [];
vi.mock("../src/features/lab/xlsx", async (orig) => ({ ...(await orig<typeof import("../src/features/lab/xlsx")>()), saveBytes: (bytes: Uint8Array, name: string) => saved.push({ name, bytes }) }));
afterEach(async () => { await unmount(); vi.unstubAllGlobals(); saved.length = 0; });

const P = "entry.all[0].rhs.p.length";
const COLS = ["Net Profit", "Net % Profit", "Exposure %", "CAR", "RAR", "Max. Trade Drawdown", "Max. Trade % Drawdown", "Max. Sys Drawdown", "Max. Sys % Drawdown",
  "Recovery Factor", "CAR/MDD", "RAR/MDD", "Profit Factor", "Payoff Ratio", "Standard Error", "RRR", "Ulcer Index", "Ulcer Perf. Index", "Sharpe Ratio", "K-Ratio",
  "# Trades", "Avg Profit/Loss", "Avg % Profit/Loss", "Avg Bars Held", "# of winners", "% of Winners", "W. Tot. Profit", "W. Avg. Profit", "W. Avg % Profit",
  "W. Avg. Bars Held", "# of losers", "% of Losers", "L. Tot. Loss", "L. Avg. Loss", "L. Avg % Loss", "L. Avg. Bars Held"];
const row = (dim: number, carMdd: number | null) => [dim, ...COLS.map((c, i) => (c === "CAR/MDD" ? carMdd : c === "Net Profit" ? null : i + 0.5))];
const withSheet: OptimizeResult = { ...optimizeFixture, sheet_cols: COLS, sheet: [row(10, 0.2), row(20, 0.9), row(30, null), row(40, 0.5)] };
const spec: Spec = { ...defaultSpec(), name: "EMA cross", direction: "short", optimize: [{ path: P, from: 10, to: 40, step: 10 }] } as Spec;
const base = { spec: defaultSpec(), catalogue: cat, market: "in" as const, role: "researcher" as const, dates: [], onApply: vi.fn(), onTried: vi.fn(), tried: 0 };
const runWith = async (fx: OptimizeResult) => {
  const host = await mount(<OptimizePanel {...base} onOptimize={vi.fn().mockResolvedValue(fx)} />);
  await act(async () => host.querySelector<HTMLInputElement>(`[data-lab-dim="${P}"] input[type=checkbox]`)!.click());
  await act(async () => host.querySelector<HTMLButtonElement>('[data-lab-action="optimize"]')!.click());
  await flush();
  return host;
};

it("single-instrument optimize asks for sheet=1; a portfolio optimize does not", async () => {
  const f = fetchRouter([["/api/", () => jsonResponse({})]]);
  vi.stubGlobal("fetch", f);
  await lab.optimize("in", defaultSpec(), { ticker: "NIFTY 50" });
  await lab.optimize("in", { ...defaultSpec(), portfolio: { universe: { basket: "nifty50" }, mode: "signals", max_open: 2 } } as Spec & { portfolio: NonNullable<Spec["portfolio"]> }, {});
  const [one, many] = f.calls.map((c) => new URL(c.url, "http://x").searchParams);
  expect(one.get("sheet")).toBe("1");
  expect(many.has("sheet")).toBe(false);
});

it("the ranked cells show plain values, as AmiBroker's result list: no pNN suffix, tooltip or caption", async () => {
  const host = await runWith(optimizeFixture);
  const cell = [...host.querySelectorAll("table.ocmp tbody tr")[1].children][2] as HTMLElement;
  expect(cell.textContent).not.toMatch(/· p\d+/);
  expect(cell.title).toBe("");
  expect(host.querySelector("[data-lab-pct-note]")).toBeNull();
});

it("no sheet in the response: no workbook button; with one: the button saves the Optims workbook", async () => {
  let host = await runWith(optimizeFixture);
  expect(host.querySelector('[data-lab-action="optimize-sheet"]')).toBeNull();
  await unmount();
  host = await runWith(withSheet);
  await act(async () => host.querySelector<HTMLButtonElement>('[data-lab-action="optimize-sheet"]')!.click());
  expect(saved.map((s) => s.name)).toEqual(["NIFTY 50 Long Daily Optims.xlsx"]);
  expect(new TextDecoder().decode(saved[0].bytes)).toContain('<sheet name="Optimization"');
});

it("names and labels monthly sheets from the optimizer response and uses calendar holding days", () => {
  const result: OptimizeResult = { ...withSheet, tf: "M", sheet_cols: [...COLS, "Avg Days Held", "W. Avg. Days Held", "L. Avg. Days Held"],
    sheet: withSheet.sheet!.map((values) => [...values, 30, 29, 31]) };
  const context = { ranSpec: spec, label: (p: string) => p, group: () => "entry" };
  const [rules, sheet] = optimizationWorkbook(result, context)!;
  expect(sheetFileName(result, context)).toMatch(/Monthly Optims\.xlsx$/);
  expect(rules.rows).toContainEqual([null, "Timeframe:", "Monthly"]);
  const list = optimizationList(result, spec, context.label)!;
  expect(list.rows[0][list.head.indexOf("Monthly Thickness")]).toEqual(list.rows[0][list.head.indexOf("Avg % Profit/Loss")]);
  const durationAt = list.head.indexOf("Holding Days");
  expect(list.rows[0][durationAt]).toBe(30 * list.rows[0][list.head.indexOf("# Trades")]!);
  expect(sheet.rows[1][durationAt]).toMatchObject({ f: expect.stringMatching(/^IFERROR\(/) });
});

it("portfolio optimization exports each combination's actual portfolio trades, all tradesheets, and the optimization table", async () => {
  const portfolio = { universe: { basket: "nifty50" }, mode: "signals", max_open: 2 } as const;
  const fx: PortfolioOptimizeResult = { ...optimizeFixture, kind: "lab_portfolio_optimization", split: null, ranked_on: "full",
    portfolio: portfolioResultFixture.portfolio, membership: portfolioResultFixture.membership, reference: portfolioResultFixture.reference,
    money: { capital: 1000 }, table_cols: ["total_return", "mar", "trades"], table: [[10, .2, .3, 12], [20, .7, .39, 35], [30, -.1, -.2, 8]] };
  const onRun = vi.fn(async (_spec: Spec) => portfolioResultFixture);
  const changedRun = vi.fn(async (_spec: Spec) => portfolioResultFixture);
  function Harness() {
    const [changed, setChanged] = useState(false);
    return <><button type="button" onClick={() => setChanged(true)}>Change backtest dates</button>
      <OptimizePanel {...base} spec={{ ...defaultSpec(), portfolio, execution: { capital: 1000, aux1: true, dead_stock: true, turnover_filter: true, limits: { prev_bar_equity: true, amibroker_precision: true }, skip_entry_on_circuit: true, circuit: "real" } }} catalogue={portfolioCatalogueFixture}
        onOptimize={async () => fx} onRun={changed ? changedRun : onRun} ticker="NIFTY 50" ts={{ tf: "D" }} /></>;
  }
  const host = await mount(<Harness />);
  await act(async () => host.querySelector<HTMLInputElement>(`[data-lab-dim="${P}"] input[type=checkbox]`)!.click());
  await act(async () => host.querySelector<HTMLButtonElement>('[data-lab-action="optimize"]')!.click());
  await flush();
  expect(host.querySelector('button[aria-label="Stats #1"]')).not.toBeNull();
  await act(async () => host.querySelector<HTMLButtonElement>("button")!.click());
  const rows = host.querySelectorAll("[data-lab-optimize-all] tbody tr");
  expect(rows).toHaveLength(3);
  await act(async () => rows[1].querySelector<HTMLButtonElement>("button")!.click());
  expect(onRun.mock.calls[0][0]).toMatchObject({ portfolio, entry: { all: [{ rhs: { p: { length: 20 } } }] } });
  expect(onRun.mock.calls[0][0].optimize).toBeUndefined();
  expect(changedRun).not.toHaveBeenCalled();
  const contents = (i: number) => new TextDecoder().decode(saved[i].bytes);
  expect(saved[0].name).toMatch(/^tradesheet nifty50 .*20.xlsx$/);
  expect(contents(0)).toContain('<sheet name="Rules"');
  expect(contents(0)).toContain('<sheet name="Trades"');
  expect(contents(0)).toContain("ACTUAL");
  expect(contents(0)).toContain("Dead stock backtest");
  expect(contents(0)).toContain("Aux1");
  expect(contents(0)).toContain("Aux2");
  await act(async () => host.querySelector<HTMLButtonElement>("[data-lab-tradesheets] button")!.click());
  expect(onRun.mock.calls.slice(1).map(([s]) => s.portfolio)).toEqual([portfolio, portfolio, portfolio]);
  expect(saved[1].name).toBe("tradesheets nifty50.zip");
  expect(contents(1).match(/<sheet name="Trades"/g)).toHaveLength(3);
  expect(contents(1).match(/>Aux1</g)).toHaveLength(3);
  const format = host.querySelector<HTMLSelectElement>('[aria-label="Tradesheet format"]')!;
  await act(async () => { format.value = "book"; format.dispatchEvent(new Event("change", { bubbles: true })); });
  await act(async () => host.querySelector<HTMLButtonElement>("[data-lab-tradesheets] button")!.click());
  expect(saved[2].name).toBe("tradesheets nifty50.xlsx");
  expect(contents(2)).toContain('<sheet name="Summary"');
  const worksheets = contents(2).match(/<worksheet\b[\s\S]*?<\/worksheet>/g)!;
  expect(worksheets[0]).not.toContain("Use previous bar equity for position sizing");
  expect(worksheets[1]).toContain("Use previous bar equity for position sizing");
  expect(worksheets[1]).toContain("AmiBroker precision for share counts");
  expect(worksheets[1]).toContain("UC: skip entry on an upper-circuit close");
  expect(worksheets[1]).toContain("LC: hold a long's exit on a lower-circuit close");
  expect(worksheets[1]).toContain("Real circuit only (NSE band)");
  expect(contents(2)).toContain('<sheet name="Rules"');
  expect(contents(2).match(/>Aux1</g)).toHaveLength(3);
  expect(contents(2).match(/>ACTUAL</g)).toHaveLength(3);
  await act(async () => host.querySelector<HTMLButtonElement>('[data-lab-action="optimize-sheet"]')!.click());
  expect(saved[3].name).toBe("portfolio-optimization-2010-01-04-2026-10-14.xlsx");
  expect(contents(3)).toContain('<sheet name="Optimization"');
  expect(contents(3)).toContain('<sheet name="Rules"');
  expect(contents(3)).toContain("Aux1");
  expect(contents(3)).toContain("Net % Profit");
  expect(contents(3)).toContain("<v>70</v>");
});

it("the workbook: Rules rows as the team's, AmiBroker header order, row-relative formulas, sorted on CAR/MDD", () => {
  const book = optimizationWorkbook(withSheet, { ranSpec: spec, label: () => "EMA length", group: () => "Entry", instrumentLabel: "Nifty 50" })!;
  expect(optimizationWorkbook(optimizeFixture, { ranSpec: spec, label: String, group: () => undefined })).toBeNull();
  const [rules, opt] = book;
  expect(rules.rows.slice(0, 18).map((r) => r.slice(1, 3))).toEqual([
    [], ["Timeframe:", "Daily"], ["Index:", "Nifty 50"], ["Period:", "04-01-2010 to 14-10-2026 (ranked on the window before 03-01-2022)"],
    ["Brokerage:", "5 bps per side"], ["Open Position:", 1], ["%Equity:", ""], ["AFL Path:", "Strategy Vault · Indicators lab"],
    ["AFL Final check by:"], ["Done By:"], ["Verified By:"], [], ["Strategy:", "EMA cross"], ["Position:", "Short"],
    ["Filter:", ""], ["Setup:", ""], ["Entry:", "EMA length - 10,40,10"], ["Exit:", ""]]);
  expect(rules.rows).toContainEqual([null, "Aux1:", "Off"]);
  expect(rules.rows).toContainEqual([null, "Dead stock backtest:", "No"]);
  const head = opt.rows[0];
  expect(head.slice(0, 37)).toEqual(["No.", ...COLS]);
  expect(head.slice(37)).toEqual(["EMA length", "Monthly Thickness", "Expectancy Ratio", "Final Avg % Profit/Loss", "Final W Avg", "Final L Avg", "Final M. Thk",
    "Final Expectancy Ratio", "Total Profit", "Total Net Profit", "Holding Days"]);
  // AmiBroker's columns land where the team's files have them (X = Avg % Profit/Loss, Y = Avg Bars Held, V = # Trades), the dim at AL
  expect(opt.rows.slice(1).map((r) => [r[0], r[37]])).toEqual([[2, 20], [4, 40], [1, 10], [3, 30]]); // CAR/MDD 0.9, 0.5, 0.2, blank
  expect(opt.rows[1][1]).toBeNull(); // a value the lab did not compute stays blank
  expect(opt.rows[1][38]).toEqual({ f: "X2/(Y2-1)*21" });
  expect(opt.rows[2][39]).toEqual({ f: "((AD3/ABS(AJ3))*AA3-AG3)/100" });
  expect(opt.rows[1][40]).toEqual({ f: "X2+(((7/5*(Y2-1))*0.0166)-0.3)" });
  expect(opt.rows[1][44]).toEqual({ f: "((AP2*(AA2/100))-(ABS(AQ2)*(AG2/100)))/(ABS(AQ2))" }); // Final W = AP, Final L = AQ after one dim (AQ/AR after two, as the team file)
  expect(opt.rows[1].slice(45)).toEqual([{ f: "V2*X2" }, { f: "V2*AO2" }, { f: "V2*(Y2-1)*7/5" }]); // short Holding Days as the team's short file
  // opens as the team's view: every AmiBroker column hidden except these; the setting and the derived columns all shown
  const shown = head.filter((_, i) => !opt.hidden!.includes(i));
  expect(shown).toEqual(["CAR", "Max. Sys % Drawdown", "CAR/MDD", "# Trades", "Avg % Profit/Loss", "Avg Bars Held", "% of Winners", "W. Avg % Profit", "L. Avg % Loss", ...head.slice(37)]);
  const text = new TextDecoder().decode(xlsx(book));
  // the Optimization sheet's hidden columns keep their fitted width, so unhiding shows them as they are
  const hiddenCols = [...text.matchAll(/<col min="(\d+)" max="\d+" width="\d+" hidden="1"/g)].map((m) => Number(m[1]));
  const visible = [5, 10, 12, 22, 24, 25, 27, 30, 36]; // E, J, L, V, X, Y, AA, AD, AJ as the team's screenshot
  expect(hiddenCols).toEqual(Array.from({ length: 37 }, (_, i) => i + 1).filter((n) => !visible.includes(n)));
  expect(text).toContain('<c r="AM2" s="6"><f>X2/(Y2-1)*21</f></c>'); // a formula as a two-decimal number
  expect(text).toContain('<autoFilter ref="A1:AV5"/>');
  expect(text).toContain('<calcPr fullCalcOnLoad="1"/>');
  expect(sheetFileName(withSheet, { ranSpec: spec, label: String, group: () => undefined, instrumentLabel: "Nifty 50" })).toBe("Nifty 50 Short Daily Optims.xlsx");
});

it("the cost-adjusted columns follow the side: long as in Long Daily.xlsx, long-and-short only the side-free columns", () => {
  const ctx = (direction: string) => ({ ranSpec: { ...spec, direction } as Spec, label: () => "EMA length", group: () => "Entry" });
  const long = optimizationWorkbook(withSheet, ctx("long"))![1];
  expect(long.rows[1][40]).toEqual({ f: "X2-(((7/5*(Y2-1))*0.033)+0.3)" });
  expect(long.rows[1][47]).toEqual({ f: "V2*(Y2-1)*7/5" });
  expect(optimizationWorkbook(withSheet, ctx("both"))![1].rows[0].slice(38)).toEqual(["Monthly Thickness", "Expectancy Ratio", "Total Profit", "Holding Days"]);
  // long and short open on the same team view: the same columns shown, the rest hidden
  const view = (s: ReturnType<typeof optimizationWorkbook>) => s![1].rows[0].filter((_, i) => !s![1].hidden!.includes(i));
  expect(view(optimizationWorkbook(withSheet, ctx("long")))).toEqual(view(optimizationWorkbook(withSheet, ctx("short"))));
});

it("the derived templates evaluate like Excel: arithmetic, ABS, blanks and division by zero stay empty", () => {
  const v: Record<string, number | null> = { a: 2.5, b: 6, l: -1.25, z: null };
  const get = (k: string) => v[k] ?? null;
  expect(evalTemplate("{a}/({b}-1)*21", get)).toBeCloseTo(2.5 / 5 * 21);
  expect(evalTemplate("{a}-(((7/5*({b}-1))*0.033)+0.3)", get)).toBeCloseTo(2.5 - ((7 / 5 * 5) * 0.033 + 0.3));
  expect(evalTemplate("(({a}/ABS({l}))*{b}-{b})/100", get)).toBeCloseTo(((2.5 / 1.25) * 6 - 6) / 100);
  expect(evalTemplate("{z}*2", get)).toBeNull();
  expect(evalTemplate("{a}/({b}-6)", get)).toBeNull();
});

// the team's screen list: the optimized settings first, then only these columns
const SCREEN = ["EMA Period", "CAR", "Max. Sys % Drawdown", "CAR/MDD", "# Trades", "Avg % Profit/Loss", "Avg Bars Held", "% of Winners",
  "Monthly Thickness", "Expectancy Ratio", "Final Avg % Profit/Loss", "Final M. Thk", "Final Expectancy Ratio", "Total Net Profit"];

it("the sheet is on the page too: the team's screen columns, sorted on CAR/MDD, click to sort", async () => {
  const host = await runWith(withSheet);
  const list = host.querySelector("[data-lab-optimize-sheet-list]")!;
  const head = [...list.querySelectorAll("thead th")].map((th) => th.textContent);
  expect(head.map((h) => h!.replace(/^Entry 1: /, ""))).toEqual(SCREEN); // settings first, then the team's screen list
  const settings = () => [...list.querySelectorAll("tbody tr")].map((tr) => tr.children[head.indexOf("Entry 1: EMA Period")].textContent);
  expect(settings()).toEqual(["20", "40", "10", "30"]); // CAR/MDD 0.9, 0.5, 0.2, blank
  const er = head.indexOf("Expectancy Ratio");
  expect(list.querySelector("tbody tr")!.children[er].textContent).not.toBe(""); // a computed value, not a formula
  await act(async () => list.querySelectorAll<HTMLButtonElement>("thead th button")[head.indexOf("Entry 1: EMA Period")].click());
  expect(settings()).toEqual(["40", "30", "20", "10"]); // a setting sorts high to low first
  expect(host.querySelector("[data-lab-optimize-all]")).toBeNull(); // replaces the short All results list
});

it("the top rows (Now, #1-#3) show the same screen columns, each the result-list row of its settings", async () => {
  const fx: OptimizeResult = { ...withSheet, split: null, ranked_on: "full", sheet: [row(10, 0.2), row(20, 0.9), row(30, null), row(40, 0.5), row(50, 0.3)] };
  let host = await runWith(withSheet);
  expect(host.querySelector("[data-lab-optimize-top]")).toBeNull(); // a held-back split keeps its ranking / held-back columns
  await unmount();
  host = await runWith(fx);
  const top = host.querySelector("[data-lab-optimize-top]")!;
  const head = [...top.querySelectorAll("thead th")].map((th) => th.textContent);
  expect(head.slice(1, -1).map((h) => h!.replace(/^Entry 1: /, ""))).toEqual(SCREEN);
  const at = (name: string, col: string) => [...top.querySelectorAll("tbody tr")].find((tr) => tr.children[0].textContent === name)!.children[head.indexOf(col)].textContent;
  // #1 is EMA 20 and #2 EMA 10: each carries its sheet row; "Now" (EMA 50 in the default spec) finds its own row
  expect([at("#1", "Entry 1: EMA Period"), at("#1", "CAR/MDD")]).toEqual(["20", "0.90"]);
  expect([at("#2", "Entry 1: EMA Period"), at("#2", "CAR/MDD")]).toEqual(["10", "0.20"]);
  expect([at("Now", "Entry 1: EMA Period"), at("Now", "CAR/MDD")]).toEqual(["50", "0.30"]);
  expect([...top.querySelectorAll('button[aria-label^="Stats"]')].map((b) => b.textContent)).toEqual(["Stats", "Stats"]);
});

it("xlsx without formulas or a filter is unchanged: no calcPr, no autoFilter", () => {
  const text = new TextDecoder().decode(xlsx([{ name: "A", rows: [["x"], [1]] }]));
  expect(text).not.toContain("calcPr");
  expect(text).not.toContain("autoFilter");
});

it("a date filter is named with its phase in the Rules Filter line and the file name", async () => {
  const { BUILT_IN } = await import("../src/features/lab/builtin-periods");
  const { pairs, phaseWindows } = await import("../src/features/lab/date-sets");
  const ranSpec = { ...spec, direction: "long", date_filter: { windows: pairs(phaseWindows(BUILT_IN[1].windows, "Bear")), set: { name: "Base 2" } } } as Spec;
  const ctx = { ranSpec, label: () => "EMA length", group: () => "Entry", instrumentLabel: "Nifty 50" };
  const rules = optimizationWorkbook(withSheet, ctx)![0];
  expect(rules.layout).toBe("form");
  expect(rules.rows.find((r) => r[1] === "Filter:")![2]).toMatch(/^Dates: Base 2 Bear · \d+ periods$/);
  expect(sheetFileName(withSheet, ctx)).toBe("Nifty 50 Base 2 Bear Long Daily Optims.xlsx");
  expect(sheetFileName(withSheet, { ...ctx, ranSpec: spec })).toBe("Nifty 50 Short Daily Optims.xlsx"); // no date filter: unchanged
});

it("Dual ATR: combinations with Initial ATR × above Favour ATR × are left out of the lists, the sheet and the downloads", () => {
  const dims = [{ path: "exit.dual_atr.initial.mult", values: [2, 4] }, { path: "exit.dual_atr.favour.mult", values: [2, 3] }];
  const grid = [[2, 2, 1], [2, 3, 2], [4, 2, 3], [4, 3, 4]];
  const r = withoutAtrOutOfOrder({ dims, rows: grid, table: grid, sheet: grid }, spec);
  expect([r.rows, r.table, r.sheet]).toEqual([[[2, 2, 1], [2, 3, 2]], [[2, 2, 1], [2, 3, 2]], [[2, 2, 1], [2, 3, 2]]]); // 2 ≤ 2 and 2 ≤ 3 stay
  expect(r.skipped).toBe(2);
  // only the favour multiple optimized: the initial one is the spec's own
  const one = { ...spec, exit: { ...spec.exit, dual_atr: { initial: { period: 5, mult: 3 }, favour: { period: 5, mult: 4 } } } } as Spec;
  expect(withoutAtrOutOfOrder({ dims: [dims[1]], rows: [[2, 1], [3, 2], [4, 3]] }, one).rows).toEqual([[3, 2], [4, 3]]); // initial 3 ≤ favour 3, 4
  // no Dual ATR multiple optimized: nothing is dropped
  expect(withoutAtrOutOfOrder({ dims: [{ path: "entry.all[0].rhs.p.length", values: [1] }], rows: [[1, 1]] }, spec).skipped).toBe(0);
});

it("Dual ATR: when every combination breaks the rule, the page says so instead of 'not enough trades'", async () => {
  const dims = [{ path: "exit.dual_atr.initial.mult", values: [5] }, { path: "exit.dual_atr.favour.mult", values: [4] }];
  const r = { ...optimizeFixture, dims, table: [[5, 4, 0]], rank: { ...optimizeFixture.rank, eligible: 0, top3: [] } } as OptimizeResult;
  const ranSpec = { ...defaultSpec(), exit: { any: [], dual_atr: { initial: { period: 5, mult: 2 }, favour: { period: 5, mult: 4 } } } } as Spec;
  expect(withoutAtrOutOfOrder(r, ranSpec)).toMatchObject({ skipped: 1, table: [] });
});

it("Rules sheet: an optimized setting is listed under its rule, worded as on the card (crosses above / below kept)", () => {
  const rule = (p: string) => (p.startsWith("entry.all[0]") ? { key: "entry.all[0]", text: "RSI(14) crosses above 30" } : undefined);
  const book = optimizationWorkbook(withSheet, { ranSpec: spec, label: () => "Threshold", group: () => "Entry", rule })!;
  expect(book[0].rows.find((r) => r[1] === "Entry:")![2]).toBe(`RSI(14) crosses above 30 · Threshold - 10,40,10`);
  // the rule's own name is not repeated, and a Dual ATR multiple joins the ATR stop's line
  const named = optimizationWorkbook({ ...withSheet, dims: [{ path: P, values: [10, 20, 30, 40] }] },
    { ranSpec: spec, label: () => "Entry 1: RSI threshold", group: () => "Entry", rule })!;
  expect(named[0].rows.find((r) => r[1] === "Entry:")![2]).toBe(`RSI(14) crosses above 30 · RSI threshold - 10,40,10`);
});

it("Rules sheet: every rule is listed, optimized or not; an optimized setting joins its rule's line", () => {
  const rule = (p: string) => (p.startsWith("entry.all[0]") ? { key: "entry.all[0]", text: "RSI(14) crosses above 30" } : undefined);
  const rules = { entry: [{ key: "entry.all[0]", text: "RSI(14) crosses above 30" }, { key: "entry.all[1]", text: "Close is above EMA(200)" }],
    exit: [{ key: "exit.any[0]", text: "Exit rule 1: RSI(14) crosses below 70" }], filter: [{ key: "entry.all[2]", text: "RSI(14) is above 50" }] };
  const book = optimizationWorkbook(withSheet, { ranSpec: spec, label: () => "Threshold", group: () => "Entry", rule, rules })!;
  const at = (k: string) => { const i = book[0].rows.findIndex((r) => r[1] === k); const out = [book[0].rows[i][2]];
    for (let j = i + 1; j < book[0].rows.length && book[0].rows[j][1] == null && book[0].rows[j][2] != null; j++) out.push(book[0].rows[j][2]); return out; };
  expect(at("Entry:")).toEqual(["RSI(14) crosses above 30 · Threshold - 10,40,10", "Close is above EMA(200)"]);
  expect(at("Exit:")).toEqual(["Exit rule 1: RSI(14) crosses below 70"]);
  expect(at("Filter:")).toEqual(["RSI(14) is above 50"]);
});
