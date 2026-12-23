import {portfolioCatalogueFixture,portfolioResultFixture} from "./fixtures/portfolio";
import {resetRunPrefs,setReport} from "../src/features/lab/settings/run-prefs";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { act } from "react";
import { IndicatorsPage } from "../src/pages/IndicatorsPage";
import { clearLabCache } from "../src/features/lab/client";
import {
  catalogueFixture, catalogue7Fixture, fetchRouter, flush, glInstrumentsFixture, jsonResponse, mount, optimizeFixture, publishedFixture, runFixture,
  seriesFixture, templateFixture, templatesFixture, tickersFixture, unavailableTemplateFixture, unmount, pickIndicator,
} from "./fixtures/lab";

const me = (role: string) => jsonResponse({ user: { id: "u1", name: "N", email: "n@x", role }, settings: { theme: "aqua" } });
const series = (url: string) => { const id = new URL(url, "http://x").searchParams.get("id")!; return jsonResponse(seriesFixture(id, [id], { [id]: [1, 2, 3, 4, 5, 6] })); };
let catalogueAnswer = catalogueFixture;
let runAnswer: () => Response | Promise<Response>;
let usTickers = tickersFixture;
let templateAnswer = templateFixture;
const routes = (role = "researcher") => fetchRouter([
  ["/api/app/me", () => me(role)],
  ["/api/app/lab/strategies/published", () => jsonResponse(publishedFixture)],
  ["/api/app/lab/strategies/review", () => jsonResponse([])],
  ["/api/app/lab/strategies", () => jsonResponse({ error: "Saved strategies need the auth service; this local dev proxy has none." }, 503)],
  [/\/api\/(in|us|gl)\/lab\/catalogue/, () => jsonResponse(catalogueAnswer)],
  ["/api/us/tickers", () => jsonResponse(usTickers)],
  ["/api/in/tickers", () => jsonResponse(tickersFixture)],
  ["/api/gl/lab/instruments", () => jsonResponse(glInstrumentsFixture)],
  [/\/lab\/series/, (url) => series(url)],
  [/\/lab\/templates/, () => jsonResponse(templatesFixture)],
  [/\/lab\/template\?/, () => jsonResponse(templateAnswer)],
  [/\/lab\/run/, () => runAnswer()],
  [/\/lab\/optimize/, () => jsonResponse(optimizeFixture)],
]);
beforeEach(() => { catalogueAnswer = catalogueFixture; clearLabCache(); runAnswer = () => jsonResponse(runFixture); usTickers = tickersFixture; templateAnswer = templateFixture; });
afterEach(async () => { await unmount(); vi.unstubAllGlobals(); history.replaceState(null, "", "/"); });
/** A new strategy starts with no rules; these tests begin from the old starter rows instead: close above EMA 50, plus
 *  "bars held ≥ 5" on an engine without the rule tree (the rule tree falls back to the default exit). */
const starterRows = async (host: HTMLElement) => {
  const tree = host.querySelector<HTMLButtonElement>('[data-lab-list="entry.all"] [data-lab-add-cond]');
  if (tree) return act(async () => tree.click());
  for (const b of host.querySelectorAll<HTMLButtonElement>(".lab-side > button")) await act(async () => b.click());
};
const go = async (hash: string, role = "researcher", { empty = false } = {}) => {
  history.replaceState(null, "", `/${hash}`);
  const f = routes(role);
  vi.stubGlobal("fetch", f);
  const host = await mount(<IndicatorsPage />);
  await flush(); await flush();
  if (!empty && !/[?&](customize|strategy|published)=/.test(hash)) await starterRows(host);
  return { host, f };
};
const pick = async (host: HTMLElement, tk: string) => {
  await act(async () => host.querySelector<HTMLButtonElement>("#lab-tab-chart")!.click());
  await act(async () => host.querySelector<HTMLButtonElement>('[aria-label="Symbol search"]')!.click());
  const dialog = host.querySelector('[role="dialog"][aria-label="Symbol search"]')!;
  const search = dialog.querySelector<HTMLInputElement>('[aria-label="Search instruments"]')!;
  await act(async () => {
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(search, tk);
    search.dispatchEvent(new Event("input", { bubbles: true }));
  });
  const result = [...dialog.querySelectorAll<HTMLButtonElement>('.lab-symbol-results button')].find(button => button.querySelector('b')?.textContent === tk)!;
  expect(result.disabled).toBe(false);
  await act(async () => result.click());
  await flush();
  expect(host.querySelector('[role="dialog"][aria-label="Symbol search"]')).toBeNull();
  expect(host.querySelector('[aria-label="Symbol search"]')?.textContent).toContain(tk);
};
/** A portfolio cannot read since-entry values: its exit is an indicator row (Exit card › Indicator). */
const exitRow = async (host: HTMLElement) => act(async () => host.querySelector<HTMLButtonElement>('[data-lab-exit="indicator"]')!.click());
/** A portfolio cannot run the dual ATR exit a new strategy starts with: switch it off as a portfolio user does. */
const atrOff = async (host: HTMLElement) => act(async () => { const b = host.querySelector<HTMLButtonElement>('[data-lab-exit="atr"]'); if (b?.getAttribute("aria-pressed") !== "false") b?.click(); });
/** There is no hidden default exit: a run without one first picks N candle in the Exit card. */
const run = async (host: HTMLElement) => {
  if (host.textContent?.includes("Pick an exit in the Exit card.")) await act(async () => host.querySelector<HTMLButtonElement>('[data-lab-exit="ncandle"]')!.click());
  await act(async () => host.querySelector<HTMLButtonElement>('[data-lab-action="run"]')!.click()); await flush();
};

it("renders the library and default instrument without a header label; saved-strategy errors stay local", async () => {
  const { host } = await go("#/indicators");
  expect(host.querySelector('[data-lab-page="indicators"]')).not.toBeNull();
  expect(host.querySelector("header [data-server-label]")).toBeNull(); // no "simulated · not a book method" line beside the title (user, 23-11-2026); results keep it
  expect(host.querySelector("[data-lab-side-rail] [data-lab-item]")).not.toBeNull(); // the indicator rail shows by default (user, 01-12-2026)
  await act(async () => [...host.querySelectorAll(".lab-chart-actions button")].find((b) => b.textContent === "Indicators")!.dispatchEvent(new MouseEvent("click", { bubbles:true })));
  expect(host.querySelectorAll(".lab-indicator-picker [data-lab-item]")).toHaveLength(catalogueFixture.indicators.length);
  expect(host.querySelector('[aria-label="Symbol search"]')?.textContent).toBe("NIFTY 50");
  expect(host.querySelector("[data-lab-saved] [data-lab-error]")?.textContent).toContain("auth service");
  expect(host.querySelector("[data-lab-saved] [data-lab-error]")?.textContent).toContain("Could not load");
  expect(host.querySelector("[data-lab-saved] [data-lab-error]")?.textContent).not.toContain("Not saved");
});

it("an unknown ?tf= falls back to daily once the catalogue loads", async () => {
  await go("#/indicators?tf=Q");
  expect(location.hash).not.toContain("tf=");
});

it("the chart is its own tab; Strategy & backtest opens on Your idea, with Your idea, Settings and Results as tabs; a run opens Results", async () => {
  catalogueAnswer = catalogue7Fixture;
  const { host } = await go("#/indicators?tk=NIFTY%2050");
  expect([...host.querySelectorAll(".lab-tabs [role=tab]")].map((t) => [t.textContent, t.getAttribute("aria-selected")])).toEqual([
    ["Chart", "true"], ["Strategy & backtest", "false"], ["Explore", "false"], ["Screener", "false"], ["Sectors", "false"], ["Cosmos", "false"], ["Customize", "false"], ["Saved strategies", "false"]]); // Explore is its own workspace; Optimize is on every step
  expect(host.querySelector<HTMLElement>("#lab-panel-chart")!.hidden).toBe(false);
  expect(host.querySelector<HTMLElement>("#lab-panel-strategy")!.hidden).toBe(true);
  expect(host.querySelector("[data-lab-side-rail]")).not.toBeNull(); // the indicator rail shows beside the chart by default; the toolbar icon hides it (user, 01-12-2026)
  // docked inside the chart workspace like TradingView: drawing tools, then the library, then the chart (user, 01-12-2026)
  expect([...host.querySelector("#lab-panel-chart .lab-chart-body")!.children].map((el) => el.matches(".lab-draw-rail") ? "draw" : el.matches("[data-lab-side-rail]") ? "library" : "chart")).toEqual(["draw", "library", "chart"]);
  await act(async () => host.querySelector<HTMLButtonElement>("[data-lab-build]")!.click()); // Build a strategy ›
  expect(host.querySelector<HTMLElement>("#lab-panel-strategy")!.hidden).toBe(false);
  const steps = [...host.querySelectorAll<HTMLButtonElement>("[data-lab-steps] [data-lab-step]")];
  expect(steps.map((b) => b.textContent)).toEqual(["1Build strategy", "2Strategy settings", "3Results"]);
  expect(steps[0].getAttribute("aria-current")).toBe("step");
  const panel = (i: number) => host.querySelectorAll<HTMLElement>("#lab-panel-strategy .lab-step")[i];
  expect(panel(0).hidden).toBe(false);
  expect(panel(1).hidden && panel(2).hidden).toBe(true);
  expect(panel(0).querySelector(".lab-rules [data-lab-list]")).not.toBeNull();
  expect(panel(1).querySelector('[aria-label="Analysis settings"]')).not.toBeNull(); // settings live in step 2
  expect(panel(0).querySelector('[aria-label="Analysis settings"]')).toBeNull();
  // Entry, Filters and Exit side by side; a plain condition is a parameter list with its timeframe; More options opens every control
  expect([...panel(0).querySelectorAll("[data-lab-card]")].map((c) => c.getAttribute("data-lab-card"))).toEqual(["entry", "exit", "filters"]);
  const param = panel(0).querySelector<HTMLElement>("[data-lab-param]")!;
  expect(param.querySelector<HTMLSelectElement>('select[aria-label="Timeframe"]')!.value).toBe("D");
  expect(param.querySelector("[data-lab-node-menu]")).toBeNull();
  expect(param.querySelector('input[aria-label="Entry 1 check bars ago"]')).toBeNull(); // the extras sit behind More
  await act(async () => param.querySelector<HTMLButtonElement>("[data-lab-param-more]")!.click());
  expect(param.querySelector<HTMLInputElement>('input[aria-label="Entry 1 check bars ago"]')!.value).toBe("0");
  expect(panel(0).querySelector("[data-lab-caps]")).toBeNull(); // counters only near a limit
  expect(panel(2).querySelector("[data-lab-no-result]")).not.toBeNull();
  let release!: (r: Response) => void;
  runAnswer = () => new Promise<Response>((resolve) => { release = resolve; });
  await run(host);
  expect(panel(2).hidden).toBe(false);
  expect(panel(2).querySelector("[role=status]")?.textContent).toBe("Running backtest…");
  await act(async () => release(jsonResponse(runFixture)));
  await flush();
  expect(panel(2).querySelector("[data-lab-result]")).not.toBeNull();
  await act(async () => host.querySelector<HTMLButtonElement>("[data-lab-see-chart]")!.click()); // the trades are drawn on the chart
  expect(host.querySelector<HTMLElement>("#lab-panel-chart")!.hidden).toBe(false);
});

it("shows the chosen dates and rules above Settings and preserves the actual run's reminder above Results", async () => {
  catalogueAnswer = catalogue7Fixture;
  const { host } = await go("#/indicators?tk=NIFTY%2050");
  const changeDate = async (label: string, value: string) => {
    const input = host.querySelector<HTMLInputElement>(`[data-lab-period] input[aria-label="${label}"]`)!;
    await act(async () => {
      Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(input, value);
      input.dispatchEvent(new Event("input", { bubbles: true }));
    });
  };
  await changeDate("From", "01-01-2015");
  await changeDate("To", "31-12-2025");
  const selected = host.querySelector('[data-lab-run-summary][aria-label="Selected strategy"]')!;
  expect(selected.textContent).toContain("From 01-01-2015");
  expect(selected.textContent).toContain("To 31-12-2025");
  expect(selected.textContent).toContain("RSI(14) crosses above 30");
  expect(selected.textContent).toMatch(/Exit rulesDual ATR.*Initial 5 × 2.*Favour 5 × 4/);
  expect(selected.textContent).not.toContain("UC: skip entry on an upper-circuit close");
  await run(host);
  const tested = host.querySelector('[data-lab-results-tabs] [aria-label="Strategy tested"]')!;
  expect(tested.textContent).toContain("From 01-01-2015");
  expect(tested.textContent).toContain("To 31-12-2025");
  expect(tested.textContent).toContain("Dual ATR");
  expect(tested.textContent).toContain("Tested");
  expect(tested.textContent).not.toContain("Use previous bar equity");
  await changeDate("From", "01-01-2020");
  const threshold = host.querySelector<HTMLInputElement>('input[aria-label="Entry 1 compare with threshold"]')!;
  await act(async () => {
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(threshold, "40");
    threshold.dispatchEvent(new Event("input", { bubbles: true }));
  });
  expect(selected.textContent).toContain("From 01-01-2020");
  expect(selected.textContent).toContain("RSI(14) crosses above 40");
  expect(tested.textContent).toContain("From 01-01-2015");
  expect(tested.textContent).toContain("RSI(14) crosses above 30");
});

it("a failed run clears the previous result", async () => {
  const { host } = await go("#/indicators?tk=NIFTY%2050");
  await run(host);
  expect(host.querySelector("[data-lab-result]")).not.toBeNull();
  const tables = host.querySelector("[data-lab-result-tables]")!;
  expect(tables).not.toBeNull();
  expect(tables.closest("[data-lab-results-tabs]")).not.toBeNull(); // every result view is a tab of the Results box under Run backtest
  const tabs = [...host.querySelectorAll<HTMLElement>('[data-lab-results-tabs] [role=tab]')].map((t) => t.textContent);
  expect(tabs).toEqual(["1 · Tradesheet", "2 · Stats & equity", "3 · YOY-Monthly"]); // the user's reading order, then what the run used (14-12-2026); Explore is its own workspace tab
  expect(host.querySelector('[data-lab-results-tabs] [role=tab][aria-selected=true]')?.textContent).toBe("1 · Tradesheet"); // the default view
  expect(host.querySelector("[data-lab-step-results] [data-lab-result]")).not.toBeNull();
  runAnswer = () => jsonResponse({ status: "needs_data", error: "NIFTY 50: invalid OHLC bar on 2001-03-02", label: catalogueFixture.label }, 400);
  await run(host);
  expect(host.querySelector("[data-lab-result]")).toBeNull();
  expect(host.querySelector("[data-lab-result-tables]")).toBeNull();
  expect(host.textContent).toContain("NIFTY 50: invalid OHLC bar on 2001-03-02");
});

it("gl shows the provisional strip and hides Customize", async () => {
  const { host } = await go("#/indicators?region=gl");
  expect(host.querySelector(".lab-main [data-lab-provisional]")?.textContent).toContain("Provisional · TradingView export CRYPTO:BTCUSD, daily");
  expect(host.textContent).toContain("Customize runs on India and US book methods only.");
});

it("viewers cannot optimize", async () => {
  const { host } = await go("#/indicators", "viewer");
  expect(host.textContent).toContain("Researcher access is required for optimization.");
  expect(host.querySelector('[data-lab-action="optimize"]')).toBeNull();
});

it("customize loads the template and runs with its origin", async () => {
  const { host, f } = await go("#/indicators?customize=rsi2_4&tk=NIFTY%2050");
  expect(host.textContent).toContain("Book template · declared adaptation into lab rules · not a verification");
  await run(host);
  const runCall = f.calls.find((c) => c.url.includes("/lab/run"))!;
  const spec = JSON.parse(new URL(runCall.url, "http://x").searchParams.get("spec")!);
  expect(spec.origin).toEqual({ book: "ststw", method: "rsi2_4", template_version: 1 });
});

it("customize: an inline number edits the shared rules, runs with the origin, and step 4 prefills the save name", async () => {
  const { host, f } = await go("#/indicators?customize=rsi2_4&tk=NIFTY%2050");
  const inline = host.querySelector<HTMLInputElement>('[data-lab-phrases] input[aria-label="Entry 1 · Threshold"]')!;
  await act(async () => {
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(inline, "3");
    inline.dispatchEvent(new Event("input", { bubbles: true }));
  });
  // The Strategy rules builder above shows the same number: one spec.
  expect([...host.querySelectorAll<HTMLInputElement>(".lab-rules input[type=number]")].some((i) => i.value === "3")).toBe(true);
  await act(async () => host.querySelector<HTMLButtonElement>('[data-lab-action="customize-run"]')!.click());
  await flush();
  const spec = JSON.parse(new URL(f.calls.find((c) => c.url.includes("/lab/run"))!.url, "http://x").searchParams.get("spec")!);
  expect(spec.entry.all[0].rhs).toEqual({ value: 3 });
  expect(spec.origin).toEqual({ book: "ststw", method: "rsi2_4", template_version: 1 });
  await act(async () => host.querySelector<HTMLButtonElement>('[data-lab-action="customize-save"]')!.click());
  const name = host.querySelector<HTMLInputElement>('[data-lab-saved] input[aria-label="Strategy name"]')!;
  expect(name.value).toBe("My RSI 2 · 4");
  expect(document.activeElement).toBe(name);
});

const spy = { ticker: "SPY", first: "2000-01-03", last: "2026-10-14", has_volume: true, series: [] };

it("a published snapshot opens as an unsaved draft on its own market and instrument", async () => {
  usTickers = [...tickersFixture, spy];
  const { host, f } = await go("#/indicators?published=12");
  expect(host.querySelector('[aria-label="Symbol search"]')?.textContent).toBe("SPY");
  expect(host.querySelector("[data-lab-swap]")).toBeNull();
  await run(host);
  const url = new URL(f.calls.find((c) => c.url.includes("/lab/run"))!.url, "http://x");
  expect(url.pathname).toBe("/api/us/lab/run");
  expect(url.searchParams.get("ticker")).toBe("SPY");
  expect(JSON.parse(url.searchParams.get("spec")!).origin.method).toBe("rsi2_4");
  expect(host.querySelector('[data-lab-action="save"]')).toBeNull();
});

it("a snapshot whose instrument is missing says which one replaced it", async () => {
  const { host } = await go("#/indicators?published=12");
  expect(host.querySelector('[aria-label="Symbol search"]')?.textContent).toBe("NIFTY 50");
  expect(host.querySelector("[data-lab-swap]")?.textContent).toBe("SPY is not available here; showing NIFTY 50.");
  await pick(host, "NIFTYBANK");
  expect(host.querySelector("[data-lab-swap]")).toBeNull();
});

it("changing the instrument clears the run result", async () => {
  const { host } = await go("#/indicators?tk=NIFTY%2050");
  await run(host);
  expect(host.querySelector("[data-lab-result]")).not.toBeNull();
  await pick(host, "NIFTYBANK");
  expect(host.querySelector("[data-lab-result]")).toBeNull();
});

it("a run answer that arrives after the instrument changed is dropped", async () => {
  let answer!: (r: Response) => void;
  runAnswer = () => new Promise<Response>((r) => { answer = r; });
  const { host } = await go("#/indicators?tk=NIFTY%2050");
  await run(host);
  await pick(host, "NIFTYBANK");
  await act(async () => answer(jsonResponse(runFixture)));
  await flush();
  expect(host.querySelector("[data-lab-result]")).toBeNull();
  expect(host.querySelector<HTMLButtonElement>('[data-lab-action="run"]')!.textContent).toBe("Run backtest");
});

it("exit defaults follow the backtest bars while an explicit ATR timeframe stays selected", async () => {
  catalogueAnswer = catalogue7Fixture;
  runAnswer = () => jsonResponse({ ...runFixture, tf: "W" });
  const { host, f } = await go("#/indicators?tk=NIFTY%2050");
  await act(async () => host.querySelector<HTMLButtonElement>("#lab-tab-strategy")!.click());
  const card = host.querySelector('[data-lab-list="exit.any"]')!;
  for (const kind of ["atr", "ncandle", "supertrend"]) {
    const toggle = card.querySelector<HTMLButtonElement>(`[data-lab-exit="${kind}"]`)!;
    if (toggle.getAttribute("aria-pressed") === "false") await act(async () => toggle.click());
  }
  const timeframe = (label: string) => card.querySelector<HTMLSelectElement>(`select[aria-label="${label}"]`)!;
  const label = (select: HTMLSelectElement) => select.selectedOptions[0]?.textContent;
  const atr = timeframe("ATR: timeframe");
  const chooseBars = (name: string) => act(async () =>
    host.querySelector<HTMLButtonElement>(`[data-lab-idea-market] button[aria-label="${name}"]`)!.click());
  const chooseAtr = (value: "M" | "D") => act(async () => {
    atr.value = value;
    atr.dispatchEvent(new Event("change", { bubbles: true }));
  });
  expect(label(atr)).toBe("Daily");
  await chooseBars("Monthly");
  expect(label(atr)).toBe("Backtest (Monthly)");
  expect(label(timeframe("N candle: timeframe"))).toBe("Backtest (Monthly)");
  expect(label(timeframe("Supertrend: timeframe"))).toBe("Backtest (Monthly)");
  expect(host.querySelector("[data-lab-words-sell]")!.textContent).toContain("ATR (5, 2) (5, 4) monthly");
  await chooseAtr("M");
  await chooseBars("Weekly");
  expect(label(atr)).toBe("Monthly");
  expect(host.querySelector("[data-lab-words-sell]")!.textContent).toContain("ATR (5, 2) (5, 4) monthly");
  await chooseAtr("D");
  expect(label(atr)).toBe("Backtest (Weekly)");
  expect(host.querySelector("[data-lab-words-sell]")!.textContent).toContain("ATR (5, 2) (5, 4) weekly");
  await run(host);
  const request = new URL(f.calls.find((c) => c.url.includes("/lab/run?"))!.url, "http://x").searchParams;
  expect(request.get("tf")).toBe("W");
  expect(JSON.parse(request.get("spec")!).exit.dual_atr.tf).toBeUndefined();
  expect(host.querySelector('[aria-label="Strategy tested"]')!.textContent).toContain("weekly");
});

it("optimizes and downloads a tradesheet on the selected backtest bars", async () => {
  runAnswer = () => jsonResponse({ ...runFixture, tf: "M" });
  const { host, f } = await go("#/indicators?tk=NIFTY%2050&tf=M");
  await act(async () => host.querySelector<HTMLButtonElement>("#lab-tab-strategy")!.click());
  const exit = host.querySelector<HTMLButtonElement>('[data-lab-exit="ncandle"]');
  if (exit?.getAttribute("aria-pressed") === "false") await act(async () => exit.click());
  await act(async () => host.querySelector<HTMLButtonElement>("[data-lab-open-optimize]")!.click());
  expect(host.querySelector<HTMLElement>("#lab-panel-optimization")!.hidden).toBe(false);
  await act(async () => host.querySelector<HTMLInputElement>("[data-lab-dim] input[type=checkbox]")!.click());
  await act(async () => host.querySelector<HTMLButtonElement>('[data-lab-action="optimize"]')!.click());
  await flush();
  const fetchTf = (path: string) => f.calls.filter((c) => c.url.includes(path)).map((c) => new URL(c.url, "http://x").searchParams.get("tf"));
  expect(fetchTf("/lab/optimize?")).toEqual(["M"]);
  await act(async () => host.querySelector<HTMLButtonElement>('button[aria-label^="Tradesheet:"]')!.click());
  expect(fetchTf("/lab/run?")).toEqual(["M"]);
  await act(async () => host.querySelector<HTMLButtonElement>('[data-lab-market-row] button[aria-label="Daily"]')!.click());
  expect(host.querySelector("[data-lab-optimize-result]")).toBeNull();
});

it("changing the instrument clears the optimization result", async () => {
  const { host } = await go("#/indicators?tk=NIFTY%2050");
  await act(async () => host.querySelector<HTMLInputElement>("[data-lab-dim] input[type=checkbox]")!.click());
  await act(async () => host.querySelector<HTMLButtonElement>('[data-lab-action="optimize"]')!.click());
  await flush();
  expect(host.querySelector("[data-lab-optimize-result]")).not.toBeNull();
  await pick(host, "NIFTYBANK");
  expect(host.querySelector("[data-lab-optimize-result]")).toBeNull();
});

it.each([["From", "01-01-2010"], ["To", "01-01-2020"], ["Brokerage (bps / side)", "4"]])("changing %s clears optimization results and their downloads", async (label, value) => {
  const { host } = await go("#/indicators?tk=NIFTY%2050");
  await act(async () => host.querySelector<HTMLInputElement>("[data-lab-dim] input[type=checkbox]")!.click());
  await act(async () => host.querySelector<HTMLButtonElement>('[data-lab-action="optimize"]')!.click());
  await flush();
  expect(host.querySelector("[data-lab-optimize-result]")).not.toBeNull();
  const input = host.querySelector<HTMLInputElement>(`input[aria-label="${label}"]`)!;
  await act(async () => {
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(input, value);
    input.dispatchEvent(new Event("input", { bubbles: true }));
  });
  expect(host.querySelector("[data-lab-optimize-result]")).toBeNull();
  expect(host.querySelector("[data-lab-tradesheets]")).toBeNull();
});

it("an unavailable template leaves the open snapshot named in the URL", async () => {
  templateAnswer = unavailableTemplateFixture;
  usTickers = [...tickersFixture, spy];
  const { host } = await go("#/indicators?published=12");
  // picking a method previews it: the unavailable reason shows and the open snapshot stays open (nothing was loaded)
  await act(async () => host.querySelector<HTMLButtonElement>('[data-lab-method="rsi2_4"]')!.click());
  await flush();
  expect(host.textContent).toContain(unavailableTemplateFixture.status === "unavailable" ? unavailableTemplateFixture.reason : "");
  expect(location.hash).toContain("published=12");
  expect(location.hash).not.toContain("customize=rsi2_4");
  expect(host.querySelector<HTMLButtonElement>('[data-lab-action="customize-load"]')).toBeNull(); // nothing to load
});


it("an index runs in money from the AFL's Initial equity by default, at 100 % of equity (an engine that admits index money)", async () => {
  catalogueAnswer = { ...catalogue7Fixture, execution: { ...catalogue7Fixture.execution!, sizing: [...catalogue7Fixture.execution!.sizing, "units", "value"], entry_gates: ["dead_stock", "penny_price", "turnover_filter", "aux1", "aux2"] } };
  const { host, f } = await go("#/indicators?tk=NIFTY%2050");
  await flush();
  const equity = host.querySelector<HTMLInputElement>('input[aria-label="Initial equity"]')!;
  expect(equity.disabled).toBe(false);
  expect(equity.value).toBe("1000000");
  expect(host.querySelector("[data-lab-money-blocked]")).toBeNull();
  await run(host);
  const url = new URL(f.calls.find((c) => c.url.includes("/lab/run"))!.url, "http://x");
  const ex = JSON.parse(url.searchParams.get("spec")!).execution;
  expect(ex.capital).toBe(1_000_000);
  expect(ex).not.toHaveProperty("sizing"); // 100 % of equity
});
it("an index stays in % when the engine has no money sizing", async () => {
  catalogueAnswer = catalogue7Fixture;
  const { host, f } = await go("#/indicators?tk=NIFTY%2050");
  expect(host.querySelector<HTMLInputElement>('input[aria-label="Initial equity"]')!.disabled).toBe(true);
  expect(host.querySelector("[data-lab-money-blocked]")!.textContent).toBe("Money mode is not supported by this engine yet.");
  expect(f.calls.some((c) => c.url.includes("/lab/run"))).toBe(false);
});
it("Phase7 money requests omit legacy cost and slippage transport", async () => {
  catalogueAnswer = { ...catalogue7Fixture, execution: { ...catalogue7Fixture.execution!, sizing: [...catalogue7Fixture.execution!.sizing, "units", "value"] } };
  usTickers = [...tickersFixture, { ticker: "SPY", native: true, asset_type: "etf", has_volume: true } as typeof tickersFixture[number]];
  // an ETF runs in money from the AFLs' Initial equity without any toggle
  const { host, f } = await go("#/indicators?region=us&tk=SPY");
  await flush();
  expect(host.querySelector('[aria-label="Results in"]')).toBeNull();
  expect(host.querySelector('input[aria-label="Brokerage (bps / side)"]')).toBeNull(); // money charges General › Commissions instead
  expect(host.querySelector<HTMLInputElement>('input[aria-label="Initial equity"]')!.value).toBe("1000000");
  await run(host);
  const url = new URL(f.calls.find((c) => c.url.includes("/lab/run"))!.url, "http://x");
  expect(url.searchParams.has("cost")).toBe(false);
  expect(url.searchParams.has("slippage")).toBe(false);
  expect(JSON.parse(url.searchParams.get("spec")!).execution.capital).toBe(1_000_000);
});

it("Phase7 nested constant comparisons block the request without losing the loaded template", async () => {
  catalogueAnswer = catalogue7Fixture;
  if (templateFixture.status !== "available") throw new Error("template fixture required");
  templateAnswer = { ...templateFixture, template: { ...templateFixture.template, spec: { ...templateFixture.template.spec,
    entry: { all: [{ any: [{ lhs: { value: 1 }, op: ">", rhs: { value: 2 } }] }] } } } };
  const { host, f } = await go("#/indicators?customize=rsi2_4&tk=NIFTY%2050");
  expect(host.textContent).toContain("one side must be a series");
  expect(host.querySelector<HTMLButtonElement>('[data-lab-action="run"]')!.disabled).toBe(true);
  expect(f.calls.some((c) => c.url.includes("/lab/run"))).toBe(false);
});


it("workspace tabs separate optimization and customize while keeping edits and results", async () => {
  const { host } = await go("#/indicators?tk=NIFTY%2050");
  const panel = (id: string) => host.querySelector<HTMLElement>(`#lab-panel-${id}`)!;
  const choose = async (id: string) => { await act(async () => host.querySelector<HTMLButtonElement>(`#lab-tab-${id}`)!.click()); };
  expect(panel("chart").hidden).toBe(false); // the page opens on the chart
  await choose("strategy");
  expect(panel("strategy").hidden).toBe(false);
  expect(panel("optimization").hidden).toBe(true);
  expect(panel("customize").hidden).toBe(true);
  expect(host.querySelector("#lab-tab-optimization")).toBeNull(); // no Optimization tab: the Optimize button beside Run backtest opens it
  await run(host);
  const result = host.querySelector("[data-lab-result]");
  await choose("strategy");
  await act(async () => host.querySelector<HTMLButtonElement>("[data-lab-open-optimize]")!.click());
  expect(panel("strategy").hidden).toBe(true);
  expect(panel("optimization").hidden).toBe(false);
  const checked = host.querySelector<HTMLInputElement>("[data-lab-dim] input[type=checkbox]")!;
  await act(async () => checked.click());
  await choose("customize");
  expect(panel("customize").hidden).toBe(false);
  expect(host.querySelector("[data-lab-side-rail]")).toBeNull(); // the indicator rail is the chart's: other tabs do not show it (user, 01-12-2026)
  await choose("strategy");
  expect(host.querySelector("[data-lab-result]")).toBe(result);
  await act(async () => host.querySelector<HTMLButtonElement>("[data-lab-open-optimize]")!.click());
  expect(checked.checked).toBe(true);
  await act(async () => host.querySelector("#lab-tab-strategy")!.dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowRight", bubbles: true })));
  expect(host.querySelector("#lab-tab-explore")?.getAttribute("aria-selected")).toBe("true"); // Strategy & backtest › Explore
  expect(document.activeElement).toBe(host.querySelector("#lab-tab-explore"));
});

it("customize jump and save actions open their destination tabs", async () => {
  const { host } = await go("#/indicators?customize=rsi2_4&tk=NIFTY%2050");
  await act(async () => host.querySelector<HTMLButtonElement>("#lab-tab-customize")!.click());
  await act(async () => host.querySelector<HTMLButtonElement>('[data-lab-action="jump-rules"]')!.click());
  expect(host.querySelector("#lab-tab-strategy")?.getAttribute("aria-selected")).toBe("true");
  await vi.waitFor(() => expect(document.activeElement).toBe(host.querySelector(".lab-rules")));
  await run(host);
  await act(async () => host.querySelector<HTMLButtonElement>("#lab-tab-customize")!.click());
  await act(async () => host.querySelector<HTMLButtonElement>('[data-lab-action="jump-result"]')!.click());
  await vi.waitFor(() => expect(document.activeElement).toBe(host.querySelector("[data-lab-result]")));
  await act(async () => host.querySelector<HTMLButtonElement>("#lab-tab-customize")!.click());
  await act(async () => host.querySelector<HTMLButtonElement>('[data-lab-action="customize-save"]')!.click());
  expect(host.querySelector("#lab-tab-saved")?.getAttribute("aria-selected")).toBe("true");
  expect((host.querySelector('[data-lab-saved] input[aria-label="Strategy name"]') as HTMLInputElement).value).toBe("My RSI 2 · 4");
});


it("a book variant can replace an indicator through the full editor and retain its origin", async () => {
  const { host, f } = await go("#/indicators?customize=rsi2_4&tk=NIFTY%2050");
  await act(async () => host.querySelector<HTMLButtonElement>("#lab-tab-customize")!.click());
  const edit = host.querySelector<HTMLButtonElement>('[data-lab-action="jump-rules"]')!;
  expect(edit.textContent).toBe("Edit indicators & rules");
  await act(async () => edit.click());
  const left = host.querySelector('.lab-rules [aria-label="Entry 1 left"]')!;
  expect(left.querySelector('button[aria-label="Indicator"]')).not.toBeNull();
  await pickIndicator(left, "ema");
  await run(host);
  const spec = JSON.parse(new URL(f.calls.find((c) => c.url.includes("/lab/run"))!.url, "http://x").searchParams.get("spec")!);
  expect(spec.entry.all[0].lhs.s).toBe("ema");
  expect(spec.origin).toEqual({book:"ststw", method:"rsi2_4", template_version:1});
});

it("exposes foreign source choices only for an advertised engine and sends the edited rule", async () => {
  catalogueAnswer={...catalogue7Fixture,max_foreign:4} as typeof catalogueFixture;
  const {host,f}=await go("#/indicators?tk=NIFTY%2050");
  await act(async()=>host.querySelector<HTMLButtonElement>("[data-lab-param-more]")!.click()); // Symbol sits behind More
  const source=host.querySelector<HTMLSelectElement>('select[aria-label="Entry 1 check symbol"]');
  expect(source).not.toBeNull();
  const other=[...source!.options].find(o=>o.value&&o.value!=="NIFTY 50")!.value;
  await act(async()=>{source!.value=other;source!.dispatchEvent(new Event("change",{bubbles:true}));});await run(host);
  const request=f.calls.find(c=>c.url.includes("/lab/run"));expect(request).toBeDefined();
  expect(new URL(request!.url,"http://x").searchParams.get("spec")).toContain(`"symbol":"${other}"`);
});

it("keeps foreign controls absent on older engines and blocks a saved invalid foreign spec before HTTP", async () => {
  const old=await go("#/indicators");expect(old.host.querySelector('[aria-label$="· Read from"]')).toBeNull();await unmount();clearLabCache();
  catalogueAnswer={...catalogue7Fixture,max_foreign:4} as typeof catalogueFixture;
  if(templateFixture.status!=="available")throw new Error("fixture must be available");
  templateAnswer={...templateFixture,template:{...templateFixture.template,spec:{...templateFixture.template.spec,entry:{all:[{lhs:{s:"close",symbol:"UNKNOWN"},op:">",rhs:{value:1}}]}}}} as typeof templateFixture;
  const {host,f}=await go("#/indicators?customize=rsi2_4&tk=NIFTY%2050");
  expect(host.textContent).toContain("UNKNOWN is not listed");expect(host.querySelector<HTMLButtonElement>('[data-lab-action="run"]')!.disabled).toBe(true);
  await run(host);expect(f.calls.filter(c=>c.url.includes("/lab/run"))).toHaveLength(0);
});

// the portfolio panel's controls: a select, the Backtest on buttons (by mode) or the watchlist radios (by basket id)
const MODE_NAMES:Record<string,string>={off:"Single instrument",signals:"Portfolio · entry and exit signals"};
function pickPortfolio(host:HTMLElement,label:string,value:string){const el=host.querySelector(`[aria-label="${label}"]`)!;
 if(el instanceof HTMLSelectElement){el.value=value;el.dispatchEvent(new Event("change",{bubbles:true}));return;}
 const b=[...el.querySelectorAll("button")].find(x=>x.textContent===MODE_NAMES[value]);(b??el.querySelector<HTMLInputElement>(`input[value="${value}"]`)!).click();}
it("runs a shared-money portfolio while leaving the chart instrument as reference context",async()=>{
 catalogueAnswer=portfolioCatalogueFixture;runAnswer=()=>jsonResponse(portfolioResultFixture);
 const {host,f}=await go("#/indicators?tk=NIFTY%2050");
 const choose=async(label:string,value:string)=>act(async()=>pickPortfolio(host,label,value));
 await choose("Strategy mode","signals");await choose("Portfolio universe","nifty50");await atrOff(host);await exitRow(host);
 await flush();expect(host.querySelector<HTMLInputElement>('input[aria-label="Initial equity"]')!.value).toBe("10000000"); // a portfolio runs in money from the AFL's 1,00,00,000
 expect(host.querySelector<HTMLButtonElement>('[data-lab-action="run"]')!.disabled).toBe(false);await run(host);
 const call=f.calls.find(c=>c.url.includes("/lab/run"))!;const q=new URL(call.url,"http://x").searchParams;expect(q.has("ticker")).toBe(false);expect(q.has("cost")).toBe(false);
 expect(host.querySelector('[data-lab-portfolio-result]')).not.toBeNull();expect(host.querySelector('[data-lab-result]')).toBeNull();expect(host.textContent).toContain("ACTUAL");
 const summary=host.querySelector('[data-lab-results-tabs] [aria-label="Strategy tested"]')!;
 expect(summary.textContent).toContain("Entry rules");expect(summary.textContent).toContain("Exit rules");expect(summary.textContent).toContain("Date range");
 expect(summary.textContent).toContain("DatabaseVault lists");expect(summary.textContent).toContain("Watchlistnifty50 · 50 names");expect(summary.textContent).not.toContain("Circuits");
 // AmiBroker's "Result list shows" (Advance › Report) is the view a portfolio run opens on, one value both ways
 const resultTab=(n:string)=>[...host.querySelectorAll<HTMLButtonElement>('[aria-label="Backtest results"] [role=tab]')].find(t=>t.textContent!.includes(n))!;
 expect(resultTab("Tradesheet").getAttribute("aria-selected")).toBe("true");
 await act(async()=>resultTab("Stats & equity").click());expect(JSON.parse(localStorage.getItem("lab.runPrefs")!).report).toBe("summary");
 await act(async()=>setReport("log"));expect(resultTab("Tradesheet").getAttribute("aria-selected")).toBe("true"); // no detailed log in this run
 await act(async()=>setReport("summary"));expect(resultTab("Stats & equity").getAttribute("aria-selected")).toBe("true");
 act(resetRunPrefs);
});
it("an old portfolio run cannot land after its universe changes",async()=>{
 catalogueAnswer=portfolioCatalogueFixture;let release!:(r:Response)=>void;runAnswer=()=>new Promise<Response>(resolve=>{release=resolve;});
 const {host}=await go("#/indicators?tk=NIFTY%2050");const choose=async(label:string,value:string)=>act(async()=>pickPortfolio(host,label,value));
 await choose("Strategy mode","signals");await choose("Portfolio universe","nifty50");await atrOff(host);await exitRow(host);await flush();await run(host);
 await choose("Portfolio universe","list");await act(async()=>release(jsonResponse(portfolioResultFixture)));await flush();
 expect(host.querySelector('[data-lab-portfolio-result]')).toBeNull();expect(host.querySelector('[data-lab-no-result]')).not.toBeNull();
});

it("the indicator rail is the Chart tab's: shown there by default, hidden and shown from the chart toolbar, absent on other tabs", async () => {
  const { host } = await go("#/indicators");
  const rail = () => host.querySelector("[data-lab-side-rail]");
  const toggle = () => host.querySelector<HTMLButtonElement>("#lab-panel-chart [data-lab-rail-toggle]")!;
  expect(rail()).not.toBeNull();
  expect(toggle().getAttribute("aria-pressed")).toBe("true");
  await act(async () => toggle().click());
  expect(rail()).toBeNull();
  await act(async () => toggle().click());
  expect(rail()).not.toBeNull();
  for (const id of ["strategy", "explore", "screener", "sectors", "customize", "saved"]) {
    await act(async () => host.querySelector<HTMLButtonElement>(`#lab-tab-${id}`)!.click());
    expect(rail()).toBeNull();
    expect(host.querySelector(`#lab-panel-${id} [data-lab-rail-toggle], [data-lab-market-row] [data-lab-rail-toggle]`)).toBeNull();
  }
  await act(async () => host.querySelector<HTMLButtonElement>("#lab-tab-chart")!.click());
  expect(rail()).not.toBeNull();
});
