import {readFileSync} from "node:fs";
import {afterEach, expect, it, vi} from "vitest";
import {act} from "react";
import {createRoot, type Root} from "react-dom/client";
import {StrategyPage} from "../src/pages/ResearchPages";
import {compareTable} from "../src/services/backtest-layout";
import {strategyMetricRows} from "../src/services/desk-stats";
import {sourceAccount, sourceAccountView} from "../src/services/source-account";
import {simpleAccountFixture, simpleAdmissionFixture} from "./helpers/bandy-simple-account-fixture";
import type {ViewSnapshot} from "../src/state/store";

const runtime = readFileSync("src/compat/runtime.js", "utf8");
let root: Root | undefined, host: HTMLDivElement;
afterEach(async () => {if (root) await act(async () => root!.unmount()); host?.remove(); root = undefined;});
async function mount(html: string, extra: Partial<ViewSnapshot> = {}) {
  Object.assign(globalThis, {IS_REACT_ACT_ENVIRONMENT: true});
  window.VaultRuntime = {patch: vi.fn()} as unknown as Window["VaultRuntime"];
  host = document.createElement("div"); document.body.append(host); root = createRoot(host);
  await act(async () => root!.render(<StrategyPage snapshot={{revision: 1, html, loading: false, error: null, route: null, status: "Strategy", state: {}, home: null, reading: null, ...extra} as ViewSnapshot} />));
}

const NAMES = ["signals", "costs", "trades", "metrics", "equity", "note", "monthly", "underwater", "yearly", "risk", "worst", "compare", "conclusions"];
const sections = (book: string, over = {}): string => {
  const a = runtime.indexOf("const TABBED_BOOKS="), code = runtime.slice(a, runtime.indexOf("function showReportTab(", a));
  return new Function("esc", `${code};return reportSections;`)((x: string) => x.replaceAll("&", "&amp;"))({book}, {...Object.fromEntries(NAMES.map(n => [n, `<i>${n}</i> `])), ...over});
};
it("sections follow the user's order (sheet 'Full Backtest Page Changes', points 5-28)", () => {
  const single = runtime.slice(runtime.indexOf("async function viewStrategy()"), runtime.indexOf("let RULE_VISUAL=null;"));
  const page = single.slice(single.lastIndexOf("data-settings-box"));
  const order = ["data-settings-box", "rules-box", "bookLine(cl)", "tilesHTML(tiles)", "variantRow(v,tk)", "reportSections("];
  const at = order.map(x => page.indexOf(x));
  expect(at.every(x => x >= 0)).toBe(true); expect(at).toEqual([...at].sort((a, b) => a - b));
  expect(sections("rsi2").replace(/<[^>]+>/g, " ").trim().split(/\s+/)).toEqual(["signals", "costs", "trades", "metrics", "Detailed", "Stats", "equity", "note", "monthly", "underwater", "yearly", "risk", "worst", "compare", "conclusions"]);
});
it("a book on the tabbed page keeps every section once, one tab open, charts and trades in one card", () => {
  document.body.innerHTML = sections("ats");
  const tabs = [...document.querySelectorAll('[role="tab"]')], panels = [...document.querySelectorAll<HTMLElement>('[role="tabpanel"]')];
  expect(tabs.map(t => t.getAttribute("aria-controls"))).toEqual(panels.map(p => p.id));
  expect(tabs.filter(t => t.getAttribute("aria-selected") === "true").map(t => t.textContent)).toEqual(["Equity Curve"]);
  expect(panels.filter(p => !p.hidden).map(p => p.id)).toEqual(["report-panel-equity"]);
  for (const name of NAMES.filter(x => x !== "note")) expect(document.body.textContent!.split(name + " ").length - 1, name).toBe(1);
  const card = document.querySelector("[data-report-card]")!; // metrics, compare and conclusions stand under the card (user, 25 Dec 2026)
  for (const name of ["metrics", "compare", "conclusions"]) expect(card.textContent).not.toContain(name);
  document.body.innerHTML = sections("ats", {signals: "", conclusions: ""}); // a basket has neither
  expect(document.querySelectorAll('[role="tab"]')).toHaveLength(4); document.body.innerHTML = "";
});
it("outside the tabbed books every section is on the page at once, and widgets stay where they are", async () => {
  await mount('<section class="box"><div id="c-px"></div></section><section class="box" data-tradesheet></section><section class="box"><div id="c-eq"></div></section>');
  expect(host.querySelector('[role="tab"]')).toBeNull();
  expect([...host.querySelectorAll("section")].every(x => !x.hidden)).toBe(true);
  expect(host.querySelectorAll("#c-px, #c-eq")).toHaveLength(2);
});
it("a withheld run shows its reason only", async () => {
  await mount('<section class="box" data-withheld>Data missing: membership dates unresolved</section>');
  expect(host.textContent).toContain("membership dates unresolved");
});
it("the reviewed-account notice keeps its own wording", async () => {
  const account = sourceAccount(simpleAccountFixture(), "hbiab_simple_ma25", "hbiab", "basket:us_sp500:AAPL", simpleAdmissionFixture())!;
  await mount('<div data-react-slot="source-account-notice"></div>', {strategyAccount: sourceAccountView(account)});
  const notice = host.querySelector("[data-source-account-notice]")!;
  expect(notice.textContent).toContain("100%"); expect(notice.textContent).toContain("not five bars from entry"); expect(notice.textContent).not.toMatch(/2%|6%|SafeZone|₹/);
});
const fnBody = (from: string, to: string) => {const a = runtime.indexOf(from), b = runtime.indexOf(to, a); expect(a).toBeGreaterThan(-1); expect(b).toBeGreaterThan(a); return runtime.slice(a, b);};
it("the Compare box downloads the table shown on the page", () => {
  const compareSheet = new Function("compareTable", `${fnBody(" function compareSheet(", " const REPORT_KINDS=")};return compareSheet;`)(compareTable);
  const cols = [{name: "NIFTY 50", active: true, range: "2010 to 2020", stats: {cagr: 0.1}, value: 0.5}, {name: "BANK", note: "Not available on this index"}];
  const [, rows, types] = compareSheet({cols, equity: 100});
  expect(rows.slice(0, 5)).toEqual([["Metric", "NIFTY 50 (Active)", "BANK"], ["Period", "2010 to 2020", "Not available on this index"], ["Return %", 0.5, null], ["Ending Capital", 150, null], ["CAGR", 0.1, null]]);
  expect(types).toHaveLength(rows.length);
  expect(runtime).toContain("if(kind==='benchmark'&&currentCompare)");
});
it("gross return is withheld when only an unsized engine total exists for a sized run", () => {
  const metricMoney = new Function("sizingOf", "grossClosedReturn", "moneyOf", `${fnBody("function metricMoney(", "function equityBox(")};return metricMoney;`)(() => ({weight: 0.25}), () => null, String);
  const d = {stats: {net_profit: 0.4}, gross_stats: {net_profit: 0.5}, trades: []}, total = (net: number) => strategyMetricRows(d, metricMoney(d, {value: net}, {}, false)).find(r => r[0] === "Total Return %")!.slice(1, 3);
  expect(total(0.1)).toEqual([null, 0.1]); expect(total(0.4)).toEqual([0.5, 0.4]);
});
