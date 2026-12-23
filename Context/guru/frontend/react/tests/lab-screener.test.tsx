import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { act } from "react";
import { ScreenerPanel, chartTickerOf, ratingWord } from "../src/features/lab/Screener";
import type { InstrumentOption } from "../src/features/lab/instruments";
import type { ScreenResult } from "../src/features/lab/client";
import type { Catalogue } from "../src/features/lab/types";
import { catalogueFixture, flush, mount, unmount } from "./fixtures/lab";

const calls = vi.hoisted(() => ({ q: [] as { universe: string; columns: unknown[]; filters: unknown[]; to?: string; from?: string }[] }));
vi.mock("../src/features/lab/client", async (orig) => ({ ...(await orig<typeof import("../src/features/lab/client")>()),
  screen: (_m: string, q: { universe: string; columns: unknown[]; filters: unknown[]; to?: string; from?: string }) => {
    calls.q.push(q);
    if (q.from) return Promise.resolve({ label: "x", kind: "lab_screen", universe: q.universe, date: "2026-11-30", from: q.from, days: 21, membership: { kind: "dated_aux", note: "Members by date." },
      notes: [], columns: q.columns.map(String), symbols: 3, missing: [], refused: [],
      rows: [["2026-11-03", "TCS", ...q.columns.map((_, i) => 1 + i)], ["2026-11-27", "RELIANCE", ...q.columns.map((_, i) => 2 + i)]] } satisfies ScreenResult);
    const r: ScreenResult = { label: "x", kind: "lab_screen", universe: q.universe, date: "2026-11-30", membership: { kind: "dated_aux", note: "Members by date." }, notes: ["On the screen date."],
      columns: q.columns.map(String), symbols: 3, missing: ["OLDCO"], refused: [],
      rows: [["RELIANCE", ...q.columns.map((_, i) => 10 + i)], ["TCS", ...q.columns.map((_, i) => 0.7 + i)]] };
    return Promise.resolve(r);
  } }));
const cat: Catalogue = { ...catalogueFixture, portfolio: { modes: ["signals"], max_universe: 120, max_universe_list: 50, max_open: 100, max_combos: 10, max_work: 100, rebalance: [],
  baskets: [{ id: "nifty50_cp", label: "NIFTY 50 (members by date)", members: 128, membership_kind: "dated_aux" }, { id: "ami-x", label: "Temp_", database: "DB", members: 5, membership_kind: "ami_watchlist" },
    { id: "nse500", members: 500, membership_kind: "current_snapshot", supported: false }] } };
const settle = () => act(async () => { await new Promise((r) => setTimeout(r, 500)); });
const click = (el: Element | null | undefined) => act(async () => { (el as HTMLElement).click(); });
const button = (host: HTMLElement, label: string) => [...host.querySelectorAll<HTMLButtonElement>("button")].find((b) => b.textContent === label);

beforeEach(() => { calls.q = []; localStorage.clear(); });
afterEach(async () => { await unmount(); });

it("screens the default watchlist with the Overview columns and opens a symbol on the chart", async () => {
  const onOpen = vi.fn();
  const chartTicker = (s: string) => (s === "RELIANCE" ? "basket:nse500:RELIANCE" : undefined);
  const host = await mount(<ScreenerPanel catalogue={cat} market="in" chartTicker={chartTicker} onOpen={onOpen} />);
  await settle(); await flush();
  expect(calls.q.at(-1)!.universe).toBe("nifty50_cp");
  expect(calls.q.at(-1)!.filters).toEqual([]);
  // unsupported and scratch lists are not offered
  expect([...host.querySelectorAll("option")].map((o) => o.value)).toEqual(["nifty50_cp"]);
  const heads = [...host.querySelectorAll('[data-lab-analysis="screen"] th')].map((th) => th.textContent);
  expect(heads.slice(0, 4)).toEqual(["Symbol", "Close", "Chg %", "Volume"]);
  expect(host.querySelector("[data-lab-screen-summary]")!.textContent).toContain("30-11-2026 · 3 screened · 2 match");
  expect(host.querySelector("[data-lab-screen-missing]")!.textContent).toContain("OLDCO");
  // a symbol the chart has opens there; one it lacks stays plain text
  expect([...host.querySelectorAll(".lab-screen-sym")].map((b) => b.textContent)).toEqual(["RELIANCE"]);
  await click(host.querySelector(".lab-screen-sym"));
  expect(onOpen).toHaveBeenCalledWith("basket:nse500:RELIANCE");
});

it("maps a list's symbol to the chart's own instrument, preferring the NSE 500 copy", () => {
  const o = (ticker: string, disabled = false) => ({ ticker, label: ticker, disabled, hasVolume: true }) as InstrumentOption;
  const options = [o("basket:allfo:TCS"), o("basket:nse500:TCS"), o("basket:nifty50:INFY"), o("NIFTY 50"), o("basket:nse500:GONE", true)];
  expect(chartTickerOf(options, "TCS")).toBe("basket:nse500:TCS");
  expect(chartTickerOf(options, "INFY")).toBe("basket:nifty50:INFY");
  expect(chartTickerOf(options, "NIFTY 50")).toBe("NIFTY 50");
  expect(chartTickerOf(options, "GONE")).toBeUndefined();
});

it("a ready-made screen sets its filters (AmiBroker RSI), and removing the filter screens the whole list", async () => {
  const host = await mount(<ScreenerPanel catalogue={cat} market="in" />);
  await settle();
  await click(button(host, "RSI oversold"));
  await settle();
  expect(calls.q.at(-1)!.filters).toEqual([{ lhs: { s: "rsi", p: { length: 14, variant: 2 } }, op: "<", rhs: { value: 30 } }]);
  expect(host.querySelectorAll("[data-lab-screen-filter]")).toHaveLength(1);
  await click(host.querySelector('[aria-label="Remove filter 1"]'));
  await settle();
  expect(calls.q.at(-1)!.filters).toEqual([]);
  // + Filter opens the rule editor on a new condition
  await click(host.querySelector("[data-lab-screen-add-filter]"));
  expect(host.querySelector("[data-lab-screen-editor]")).not.toBeNull();
});

it("the Technicals set reads TradingView-style ratings and shows them in words", async () => {
  const host = await mount(<ScreenerPanel catalogue={cat} market="in" />);
  await settle();
  await click(button(host, "Technicals"));
  await settle(); await flush();
  expect(calls.q.at(-1)!.columns[0]).toEqual({ s: "tech_ratings", out: "all" });
  expect(host.querySelector('[data-lab-analysis="screen"] tbody tr td:nth-child(2)')!.textContent).toBe("10.00 Strong buy");
  expect([0.6, 0.2, 0, -0.2, -0.6].map(ratingWord)).toEqual(["Strong buy", "Buy", "Neutral", "Sell", "Strong sell"]);
});

it("scan history lists each day a stock matched, dated, with the symbol still opening the chart", async () => {
  localStorage.setItem("sv.lab.screener.v1", JSON.stringify({ from: "2026-11-01" }));
  const onOpen = vi.fn();
  const host = await mount(<ScreenerPanel catalogue={cat} market="in" chartTicker={(s) => `basket:nse500:${s}`} onOpen={onOpen} />);
  await settle(); await flush();
  expect(calls.q.at(-1)!.from).toBe("2026-11-01");
  const heads = [...host.querySelectorAll('[data-lab-analysis="screen"] th')].map((th) => th.textContent);
  expect(heads.slice(0, 3)).toEqual(["Date", "Symbol", "Close"]);
  expect(host.querySelector("[data-lab-screen-summary]")!.textContent).toContain("01-11-2026 to 30-11-2026 · 21 sessions · 3 screened · 2 matches");
  const first = host.querySelector('[data-lab-analysis="screen"] tbody tr')!;
  expect(first.textContent).toContain("03-11-2026");
  await click(first.querySelector(".lab-screen-sym"));
  expect(onOpen).toHaveBeenCalledWith("basket:nse500:TCS");
});

it("Chartink-style screens use Count and arithmetic: 3 up days on rising volume, gap up 3%", async () => {
  const host = await mount(<ScreenerPanel catalogue={cat} market="in" />);
  await settle();
  await click(button(host, "3 up days on rising volume"));
  await settle();
  expect(calls.q.at(-1)!.filters).toEqual([
    { lhs: { count: { lhs: { s: "close" }, op: ">", rhs: { ref: { s: "close" }, bars: 1 } }, bars: 3 }, op: ">=", rhs: { value: 3 } },
    { lhs: { count: { lhs: { s: "volume" }, op: ">", rhs: { ref: { s: "volume" }, bars: 1 } }, bars: 3 }, op: ">=", rhs: { value: 3 } },
  ]);
  await click(button(host, "Gap up 3%"));
  await settle();
  expect(calls.q.at(-1)!.filters).toEqual([{ lhs: { s: "open" }, op: ">", rhs: { mul: [{ ref: { s: "close" }, bars: 1 }, { value: 1.03 }] } }]);
});
