import { afterEach, expect, it, vi } from "vitest";
vi.mock("../src/features/lab/client", async (orig) => ({ ...(await orig<typeof import("../src/features/lab/client")>()),
  tickers: vi.fn(async () => (await import("./fixtures/lab")).tickersFixture) }));
import { act } from "react";
import { ReportTab } from "../src/features/lab/settings/ReportTab";
import { CASH_BLOCKED, NOT_IN_LAB, ONE_INSTRUMENT } from "../src/features/lab/settings/common";
import { PortfolioTab } from "../src/features/lab/settings/PortfolioTab";
import { BacktestParams } from "../src/features/lab/settings/BacktestParams";
import { defaultSpec } from "../src/features/lab/spec-model";
import { withPortfolioMode } from "../src/features/lab/portfolio-model";
import { withMode, type InstrumentContext } from "../src/features/lab/execution-model";
import type { Spec } from "../src/features/lab/types";
import { mount, unmount } from "./fixtures/lab";
import { portfolioCatalogueFixture } from "./fixtures/portfolio";

afterEach(async () => { await unmount(); });
const stock: InstrumentContext = { kind: "individual_stock", market: "in" }, index: InstrumentContext = { kind: "index", market: "in" };
// found by attribute value: the test DOM's selector parser trips on "&" (Portfolio B&H symbol)
const input = (host: HTMLElement, name: string) => [...host.querySelectorAll<HTMLInputElement>("[aria-label]")].find((e) => e.getAttribute("aria-label") === name)!;
const row = (host: HTMLElement, name: string) => input(host, name).closest(".lab-row")!.textContent;
const type = async (el: HTMLInputElement, value: string) => act(async () => {
  Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(el, value);
  el.dispatchEvent(new Event("input", { bubbles: true }));
});
const portfolio: Spec = { ...withMode(defaultSpec(), "money"), portfolio: { universe: { basket: "nifty50" }, mode: "signals", max_open: 2 } };

it("Report tab: AmiBroker's options in order; Result list shows is the shared mode, the rates edit execution.report, the rest greyed with the reason", async () => {
  const onChange = vi.fn(), onMode = vi.fn();
  const host = await mount(<ReportTab spec={defaultSpec()} instrument={index} onChange={onChange} mode="trades" onMode={onMode} />);
  const labels = [...host.querySelectorAll("[aria-label]")].map((e) => e.getAttribute("aria-label"));
  // AmiBroker's Reporting frame as three groups (Reporting, Report contents, Drawdowns); the options the lab never uses fold at the end
  expect(labels).toEqual(["Result list shows", "Trade list", "Detailed log", "Summary", "Risk-free rate for Sharpe ratio", "UPI", "Distribution charts spacing (%)",
    "MAE/MFE distribution charts", "Include trade list in the report", "Include formula in the report", "Include Buy-and-Hold stats", "Portfolio B&H symbol", "Drawdowns based on",
    "Enable user-definable charts in the reports", "Chart width", "Chart height", "Generate detailed reports for each symbol in individual backtest (slow)",
    "Warn before running time-consuming optimizations"]);
  expect(input(host, "Chart width").closest("[data-ab-unused]")).not.toBeNull();
  // only the mode and the rates edit; AmiBroker's defaults show on the greyed boxes, each with its reason
  expect([...host.querySelectorAll<HTMLInputElement>("input, select")].filter((e) => !e.disabled).map((e) => e.getAttribute("aria-label")))
    .toEqual(["Trade list", "Detailed log", "Summary", "Risk-free rate for Sharpe ratio", "UPI"]);
  expect(["Include trade list in the report", "Include Buy-and-Hold stats", "MAE/MFE distribution charts"].every((l) => input(host, l).checked)).toBe(true);
  expect(input(host, "Generate detailed reports for each symbol in individual backtest (slow)").checked).toBe(false);
  expect(input(host, "Portfolio B&H symbol").value).toBe("NIFTY 50");
  expect([...host.querySelectorAll("button")].find((b) => b.textContent === "Old backtester >>>")!.disabled).toBe(true);
  expect(input(host, "Trade list").checked).toBe(true);
  await act(async () => input(host, "Summary").click());
  expect(onMode).toHaveBeenLastCalledWith("summary");
  await type(input(host, "UPI"), "3");
  expect((onChange.mock.lastCall![0] as Spec).execution?.report).toEqual({ rf_upi: 3 });
  await type(input(host, "UPI"), "");
  expect((onChange.mock.lastCall![0] as Spec).execution?.report).toBeUndefined();
});

it("Drawdowns based on: AmiBroker's High/Low, greyed; its portfolio backtester and the lab both measure on closes", async () => {
  const host = await mount(<ReportTab spec={portfolio} instrument={stock} onChange={vi.fn()} mode="log" onMode={vi.fn()} />);
  const dd = input(host, "Drawdowns based on") as unknown as HTMLSelectElement;
  expect([dd.disabled, dd.selectedOptions[0].textContent]).toEqual([true, "High/Low prices"]);
  expect(dd.closest("[title]")!.getAttribute("title")).toContain("Known differences between old and new backtester");
  expect(input(host, "Detailed log").checked).toBe(true);
  expect(input(host, "Risk-free rate for Sharpe ratio").disabled).toBe(false);
});

it("Portfolio tab on one instrument: only the single-instrument settings; % returns keeps them visible but disabled with the reason; crypto cannot use cash", async () => {
  const host = await mount(<PortfolioTab spec={defaultSpec()} catalogue={portfolioCatalogueFixture} instrument={{ kind: "crypto", market: "gl" }} onChange={vi.fn()} portfolio={<div data-mode-picker />} />);
  expect(host.querySelector(".lab-portfolio-card-body")!.firstElementChild!.hasAttribute("data-mode-picker")).toBe(true); // strategy mode stays at the top
  expect(host.querySelector("[data-lab-portfolio-tab] legend")!.textContent).toBe("Trade size");
  const labels = [...host.querySelectorAll("[data-lab-portfolio-tab] [aria-label]")].map((e) => e.getAttribute("aria-label"));
  expect(labels).toEqual(["Limit trade size as % of entry bar volume (zero means no-limit)", "Disable trade size limit when bar volume is zero"]); // Maximum position and previous-bar equity are in Backtest parameters
  expect(input(host, "Disable trade size limit when bar volume is zero").checked).toBe(true); // AmiBroker's default, the engine's only behaviour
  expect([...host.querySelectorAll<HTMLInputElement>("[data-lab-portfolio-tab] input")].every((e) => e.disabled)).toBe(true);
  expect(row(host, "Limit trade size as % of entry bar volume (zero means no-limit)")).toContain(CASH_BLOCKED);
});

it("Portfolio tab in Cash amounts on one stock: the volume limit (0 = none) writes execution.limits", async () => {
  const onChange = vi.fn(), money = setLimits({ round_lot: 10 });
  const host = await mount(<PortfolioTab spec={money} catalogue={portfolioCatalogueFixture} instrument={stock} onChange={onChange} />);
  await type(input(host, "Limit trade size as % of entry bar volume (zero means no-limit)"), "2.5");
  expect((onChange.mock.lastCall![0] as Spec).execution?.limits).toEqual({ round_lot: 10, max_volume_pct: 2.5 });
  await unmount();
  const host2 = await mount(<PortfolioTab spec={setLimits({ max_volume_pct: 2.5 })} catalogue={portfolioCatalogueFixture} instrument={stock} onChange={onChange} />);
  await type(input(host2, "Limit trade size as % of entry bar volume (zero means no-limit)"), "0");
  expect((onChange.mock.lastCall![0] as Spec).execution?.limits).toBeUndefined();
});

it("Portfolio tab on a portfolio: the volume limit for each buy under the watchlist settings (Maximum position and previous-bar equity are in Backtest parameters)", async () => {
  const onChange = vi.fn();
  const host = await mount(<PortfolioTab spec={portfolio} catalogue={portfolioCatalogueFixture} instrument={{ kind: "portfolio", market: "in" }} onChange={onChange} portfolio={<div data-mode-picker />} />);
  expect(host.querySelector("[data-mode-picker]")).not.toBeNull();
  expect(host.querySelector("[data-lab-portfolio-tab] legend")!.textContent).toBe("Trade size");
  await type(input(host, "Limit trade size as % of entry bar volume (zero means no-limit)"), "5");
  expect((onChange.mock.lastCall![0] as Spec).execution?.limits).toEqual({ max_volume_pct: 5 });
});

it("Backtest parameters: previous-bar equity writes execution.limits, for a portfolio and in Cash amounts on one stock; % returns greys it", async () => {
  const onChange = vi.fn();
  const host = await mount(<BacktestParams spec={portfolio} catalogue={portfolioCatalogueFixture} instrument={{ kind: "portfolio", market: "in" }} onChange={onChange} unitCosts={null} orders={null} />);
  await type(input(host, "Maximum position"), "7");
  expect((onChange.mock.lastCall![0] as Spec).portfolio?.max_open).toBe(7);
  await act(async () => input(host, "Use previous bar equity for position sizing").click());
  expect((onChange.mock.lastCall![0] as Spec).execution?.limits).toEqual({ prev_bar_equity: true });
  await unmount();
  const host2 = await mount(<BacktestParams spec={setLimits({ round_lot: 10 })} catalogue={portfolioCatalogueFixture} instrument={stock} onChange={onChange} unitCosts={null} orders={null} />);
  await act(async () => input(host2, "Use previous bar equity for position sizing").click());
  expect((onChange.mock.lastCall![0] as Spec).execution?.limits).toEqual({ round_lot: 10, prev_bar_equity: true });
  await unmount();
  const host3 = await mount(<BacktestParams spec={defaultSpec()} catalogue={portfolioCatalogueFixture} instrument={{ kind: "crypto", market: "gl" }} onChange={onChange} unitCosts={null} orders={null} />);
  expect(input(host3, "Use previous bar equity for position sizing").disabled).toBe(true);
});

it("Backtest parameters: AmiBroker precision is offered for a portfolio on an engine that has it, writes execution.limits.amibroker_precision, and leaving portfolio mode drops it", async () => {
  const onChange = vi.fn();
  const ami = { ...portfolioCatalogueFixture, execution: { ...portfolioCatalogueFixture.execution!, amibroker_precision: true } };
  const host = await mount(<BacktestParams spec={portfolio} catalogue={ami} instrument={{ kind: "portfolio", market: "in" }} onChange={onChange} unitCosts={null} orders={null} />);
  await act(async () => input(host, "AmiBroker precision for share counts").click());
  const on = onChange.mock.lastCall![0] as Spec;
  expect(on.execution?.limits).toEqual({ amibroker_precision: true });
  expect(withPortfolioMode(on, "off").execution?.limits).toBeUndefined();
  expect(withPortfolioMode({ ...on, execution: { ...on.execution, limits: { prev_bar_equity: true, amibroker_precision: true } } }, "off").execution?.limits).toEqual({ prev_bar_equity: true });
  await unmount();
  // an engine without it, or a single instrument: no checkbox
  const older = await mount(<BacktestParams spec={portfolio} catalogue={portfolioCatalogueFixture} instrument={{ kind: "portfolio", market: "in" }} onChange={onChange} unitCosts={null} orders={null} />);
  expect(input(older, "AmiBroker precision for share counts")).toBeUndefined();
  await unmount();
  const single = await mount(<BacktestParams spec={withMode(defaultSpec(), "money")} catalogue={ami} instrument={stock} onChange={onChange} unitCosts={null} orders={null} />);
  expect(input(single, "AmiBroker precision for share counts")).toBeUndefined();
});

it("Backtest parameters: Dead stock backtest has AmiBroker's YES / NO; a portfolio's NO holds a delisted stock to the end, and an older 'sold at the last close' shows as itself (owner, 09-12-2026 Q19)", async () => {
  const onChange = vi.fn();
  const eng = { ...portfolioCatalogueFixture, execution: { ...portfolioCatalogueFixture.execution!, hold_delisted: true } };
  const pick = async (h: HTMLElement, v: string) => { const el = h.querySelector<HTMLSelectElement>('select[aria-label="Dead stock backtest"]')!;
    await act(async () => { Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, "value")!.set!.call(el, v); el.dispatchEvent(new Event("change", { bubbles: true })); }); };
  const opts = (h: HTMLElement) => [...h.querySelectorAll<HTMLOptionElement>('select[aria-label="Dead stock backtest"] option')].map((o) => [o.value, o.selected]);
  expect(input(await mount(<BacktestParams spec={portfolio} catalogue={eng} instrument={{ kind: "portfolio", market: "in" }} onChange={onChange} unitCosts={null} orders={null} />), "Hold delisted stocks to the end")).toBeUndefined(); // merged into NO
  await unmount();
  // a portfolio saved with neither flag: sold at the last close, shown as its own choice until changed
  const host = await mount(<BacktestParams spec={portfolio} catalogue={eng} instrument={{ kind: "portfolio", market: "in" }} onChange={onChange} unitCosts={null} orders={null} />);
  expect(opts(host)).toEqual([["yes", false], ["no", false], ["sell", true]]);
  await pick(host, "no");
  expect((onChange.mock.lastCall![0] as Spec).execution).toMatchObject({ hold_delisted: true });
  expect((onChange.mock.lastCall![0] as Spec).execution).not.toHaveProperty("dead_stock");
  await unmount();
  const held: Spec = { ...portfolio, execution: { ...portfolio.execution, hold_delisted: true } };
  const host2 = await mount(<BacktestParams spec={held} catalogue={eng} instrument={{ kind: "portfolio", market: "in" }} onChange={onChange} unitCosts={null} orders={null} />);
  expect(opts(host2)).toEqual([["yes", false], ["no", true]]);
  await pick(host2, "yes");
  const yes = onChange.mock.lastCall![0] as Spec;
  expect([yes.execution?.dead_stock, yes.execution?.hold_delisted]).toEqual([true, undefined]);
  await unmount();
  // an engine without hold_delisted, or one instrument: YES / NO, NO being no field
  for (const [spec, cat, inst] of [[portfolio, portfolioCatalogueFixture, { kind: "portfolio", market: "in" }], [withMode(defaultSpec(), "money"), eng, stock]] as [Spec, typeof portfolioCatalogueFixture, InstrumentContext][]) {
    const h = await mount(<BacktestParams spec={spec} catalogue={cat} instrument={inst} onChange={onChange} unitCosts={null} orders={null} />);
    expect(opts(h)).toEqual([["yes", false], ["no", true]]);
    await unmount();
  }
});

function setLimits(limits: NonNullable<NonNullable<Spec["execution"]>["limits"]>): Spec {
  const money = withMode(defaultSpec(), "money");
  return { ...money, execution: { ...money.execution, limits } };
}

it("Backtest parameters: Turnover filter Yes adds a Years button opening the year-wise minimums (AFL's by default); edits, an added year and a reset write execution.turnover_floor", async () => {
  const onChange = vi.fn();
  const on: Spec = { ...defaultSpec(), execution: { ...defaultSpec().execution, turnover_filter: true } };
  const host = await mount(<BacktestParams spec={on} catalogue={portfolioCatalogueFixture} instrument={stock} onChange={onChange} unitCosts={null} orders={null} />);
  expect(host.querySelector("[data-lab-turnover-years]")).toBeNull(); // hidden until the user asks for it
  const years = () => [...host.querySelectorAll<HTMLButtonElement>("button")].find((b) => b.textContent!.startsWith("Years"))!;
  await act(async () => years().click());
  const box = host.querySelector("[role=dialog] [data-lab-turnover-years]")!;
  expect(box.textContent).toContain("AFL default");
  const cells = [...box.querySelectorAll("li > span")].map((x) => x.textContent);
  expect(cells).toEqual(["Up to 1999", "2000–2003", "2004", "2005", "2006", "2007–2009", "2010", "2011", "2012", "2013", "2014", "2015–2016", "2017", "2018", "2019", "2020", "2021", "2022 on"]);
  expect(input(host, "Minimum for 2004").value).toBe("200000");
  await type(input(host, "Minimum for 2004"), "250000");
  const edited = (onChange.mock.lastCall![0] as Spec).execution?.turnover_floor!;
  expect(edited[2]).toEqual([2004, 250000]);
  expect(edited).toHaveLength(18);
  await unmount();
  // an added year starts at that year's minimum and sorts into place
  const host2 = await mount(<BacktestParams spec={on} catalogue={portfolioCatalogueFixture} instrument={stock} onChange={onChange} unitCosts={null} orders={null} />);
  await act(async () => [...host2.querySelectorAll<HTMLButtonElement>("button")].find((b) => b.textContent!.startsWith("Years"))!.click());
  await type(input(host2, "Add a year"), "2008");
  await act(async () => [...host2.querySelectorAll<HTMLButtonElement>("button")].find((b) => b.textContent === "Add year")!.click());
  const added = (onChange.mock.lastCall![0] as Spec).execution?.turnover_floor!;
  expect(added.slice(5, 8)).toEqual([[2007, 800000], [2008, 800000], [2010, 1000000]]);
  await unmount();
  // a saved table shows as edited; Reset removes it
  const mine: Spec = { ...on, execution: { ...on.execution, turnover_floor: [[0, 1000], [2010, 5000]] } };
  const host3 = await mount(<BacktestParams spec={mine} catalogue={portfolioCatalogueFixture} instrument={stock} onChange={onChange} unitCosts={null} orders={null} />);
  await act(async () => [...host3.querySelectorAll<HTMLButtonElement>("button")].find((b) => b.textContent!.startsWith("Years"))!.click());
  expect([...host3.querySelectorAll("[data-lab-turnover-years] li > span")].map((x) => x.textContent)).toEqual(["Up to 2009", "2010 on"]);
  await act(async () => [...host3.querySelectorAll<HTMLButtonElement>("button")].find((b) => b.textContent === "Reset to AFL values")!.click());
  expect((onChange.mock.lastCall![0] as Spec).execution?.turnover_floor).toBeUndefined();
  await unmount();
  const off = await mount(<BacktestParams spec={defaultSpec()} catalogue={portfolioCatalogueFixture} instrument={stock} onChange={vi.fn()} unitCosts={null} orders={null} />);
  expect(off.querySelector("[data-lab-turnover-years]")).toBeNull();
  expect([...off.querySelectorAll("button")].some((b) => b.textContent!.startsWith("Years"))).toBe(false); // no Years button while the filter is off
});
