import {expect, it} from "vitest";
import {bookedAccount, bracketPct, compareTable, grossClosedReturn, plainRule, ruleColumns, ruleSummary, underwater} from "../src/services/backtest-layout";
import {splitSides, type SideRules} from "../src/services/side-rules";
import {bookRules, splitBookText} from "../src/services/book-rules";
import {returnDisplay} from "../src/services/return-display";

const dates = ["2020-01-01", "2020-01-02", "2020-01-03", "2020-01-06", "2020-01-07"];
const t = (entry: string, exit: string, ret: number, mae: number, open = false) => ({entry, exit, ret, open, accounting: {gross_ret: ret + 0.01, mae_ret_observed: mae}});
const run = {dates, equity: [1, 1.1, 1.05, 0.9, 1], trades: [t(dates[0], dates[1], 0.1, -0.02), t(dates[2], dates[3], -0.2, -0.3), t(dates[4], dates[4], 0.5, -0.1, true)]};

it("the booked curve ends exactly on the Net P&L tile, for both sizings", () => {
  for (const mode of ["fixed", "compound"] as const) for (const weight of [1, 0.4])
    expect(bookedAccount(run, mode, weight)!.at(-1)! - 1).toBeCloseTo(returnDisplay(run, mode, null, null, {weight}).value!, 12);
  expect(bookedAccount({...run, trades_page: {}}, "fixed", 1)).toBeNull();
});
it("underwater: daily closes, booked, and booked with each open trade's worst move", () => {
  expect(underwater(run, "daily", "fixed", 1)![3]).toBeCloseTo(0.9 / 1.1 - 1, 12);
  expect(underwater(run, "booked", "fixed", 1)!.map(x => +x.toFixed(4))).toEqual([0, 0, 0, -0.1818, -0.1818]);
  expect(underwater(run, "mae", "fixed", 1)!.map(x => +x.toFixed(4))).toEqual([-0.02, -0.02, -0.2727, -0.2727, -0.2727]);
  expect(underwater({...run, trades: [{...run.trades[0], accounting: {}}]}, "mae", "fixed", 1)).toBeNull();
});
it("rules stay in their recorded group: a volatility or ADX rule is not moved out of Setup", () => {
  const cols = ruleColumns(['F|(p76) "Close above the 200-day average"', "F|100-day historical volatility above 30", "E|Buy on the close", "A|Add on the next low", "X|Sell | cover"]);
  expect(cols.map(c => [c.title, c.items.length])).toEqual([["Setup", 2], ["Entry", 2], ["Exit", 1]]);
  expect(cols[2].items[0]).toBe("Sell | cover");
  expect(plainRule('(p76) "Above the average" (AFL: Buy = RSI(2) < 10 AND C > MA(C,200))')).toBe('"Above the average"');
  expect(plainRule('"3 Down Days" (s98) = "C < Ref(C, -1) AND Ref(C, -1) < Ref(C, -2)" (s100)')).toBe('"3 Down Days"');
  expect(plainRule('"Buy = Ref(Setup, -1) ... BuyPrice = O" (s97) = buy at the next open')).toBe("buy at the next open");
  expect(plainRule('"exit the position on the 3rd day." p.11')).toBe('"exit the position on the 3rd day."');
  expect(plainRule("Buy when RSI(2) is below 10 (lowest close of 7)")).toBe("Buy when RSI(2) is below 10 (lowest close of 7)");
  expect(ruleSummary(["E|Buy on the close", "X|Sell at a high"])).toBe("Entry: Buy on the close · Exit: Sell at a high");
});
it("every book-read split has its source page and an entry and exit on both sides", () => {
  const SIDE_RULES: Record<string, SideRules> = Object.assign({}, ...Object.values(import.meta.glob("../src/catalogue/side-rules/*.json", {eager: true, import: "default"})));
  expect(Object.keys(SIDE_RULES)).toContain("ats_1234");
  for (const [id, x] of Object.entries(SIDE_RULES)) for (const list of [x.long, x.short]) {
    expect(x.source, id).toMatch(/\bpp?\.|page/);
    const [, entry, exit] = ruleColumns(list);
    expect([entry.items.length > 0, exit.items.length > 0, list.every(r => /^[FEAX]\|\S/.test(r))], id).toEqual([true, true, true]);
  }
});
it("lines that name one side split without a word changed; a line for both sides stops it", () => {
  const rules = ["F|Weekly bars", "E|Enter Long: Cross(RSI(14),30)", "X|Close Long: Cross(70,RSI(14))", "E|Enter Short: Cross(70,RSI(14))", "X|Close Short: Cross(RSI(14),30)"];
  expect(splitSides(rules)).toEqual({long: [rules[0], rules[1], rules[2]], short: [rules[0], rules[3], rules[4]]});
  expect(splitSides(["E|Buy above the high (sells: below the low)", "E|Sell below", "X|After 5 days"])).toBeNull();
  expect(splitSides(["E|Buy at the open", "X|Sell after 5 days"])).toBeNull();
});
it("the vault's own words leave the rules and are kept apart", () => {
  expect(bookRules(["E|Buy", "X|[Not from the book] standard exits (user rule, the book gives none): 10 bars"])).toEqual({rules: ["E|Buy", "X|The book gives no exit rule."], added: ["[Not from the book] standard exits (user rule, the book gives none): 10 bars"]});
  expect(splitBookText('sell .10 points below ([Not from the book] ties: coded >= 400)').book).toBe("sell .10 points below");
  expect(splitBookText("(rule: 1 = every day; 0 = average [Not from the book]), #5 above .80").book).toBe("(rule: 1 = every day), #5 above .80");
  expect(splitBookText("Stop at the open. p.path=0 = the old daily reading [Not from the book]. A minute counts.").book).toBe("Stop at the open. A minute counts.");
});
it("our notes leave the rules; book words, page quotes and the only exit line stay", () => {
  expect(bookRules(["F|\"2. C > 200MA\"", "E|\"Buy the open\" (p.4) [Declared reading 2] average type: simple", "X|Exit the Monday close [reading: the table gives no order type]"])).toEqual({
    rules: ["F|\"2. C > 200MA\"", "E|\"Buy the open\" (p.4)", "X|Exit the Monday close [reading: the table gives no order type]"], added: ["[Declared reading 2] average type: simple"]});
  expect(bookRules(["E|Buy", "X|[Declared adaptation] The basic page prints no exit. Coded: a trailing stop"]).rules).toEqual(["E|Buy", "X|The book gives no exit rule."]);
  expect(bookRules(["E|Buy (symmetrical system; vault reading: they reverse) at once", "X|Sell"])).toEqual({rules: ["E|Buy (symmetrical system) at once", "X|Sell"], added: ["vault reading: they reverse"]});
});
it("comparison, gross return and bracketed losses", () => {
  const rows = compareTable([{name: "A", value: 0.165, stats: {total_return: 0.1765, cagr: 0.02, max_dd: -0.1}, hold: {total: 1, cagr: 0.1, dd: -0.5}}, {name: "B", note: "no data"}], 1e6);
  const row = (k: string) => rows.find(r => r[0] === k)![1];
  expect(row("Return %")).toEqual([0.165, null]); expect(row("Ending Capital")[0]).toBeCloseTo(1165000, 6); expect(row("B&H CAR/MDD")).toEqual([0.2, null]);
  expect(grossClosedReturn(run.trades, "fixed", 1)).toBeCloseTo(-0.08, 12);
  expect([bracketPct(-0.003), bracketPct(0), bracketPct(null), bracketPct(0.0123)]).toEqual(["(0.30%)", "", "", "1.23%"]);
});
