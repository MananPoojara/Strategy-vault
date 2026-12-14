import { afterEach, expect, it, vi } from "vitest";
vi.mock("../src/features/lab/client", async (orig) => ({ ...(await orig<typeof import("../src/features/lab/client")>()),
  // the market's instrument list the Reference symbol box offers: indices first
  tickers: vi.fn(async () => [{ ticker: "NIFTY 50" }, { ticker: "NIFTYBANK" }]),
  labInstruments: vi.fn(async () => ({ instruments: [] })) }));
import { act, useState } from "react";
import { createRoot, type Root } from "react-dom/client";
import { defaultSpec } from "../src/features/lab/spec-model";
import { withDirection, withMode, type InstrumentContext } from "../src/features/lab/execution-model";
import { GeneralTab } from "../src/features/lab/settings/GeneralTab";
import { CASH_BLOCKED, CASH_ONLY, PORTFOLIO_NOT_YET } from "../src/features/lab/settings/common";
import type { Catalogue, Spec } from "../src/features/lab/types";
import { catalogue7Fixture, catalogueFixture } from "./fixtures/lab";
import { portfolioCatalogueFixture } from "./fixtures/portfolio";

const usEtf: InstrumentContext = { kind: "etf", market: "us" };
const moneyCat = { ...catalogue7Fixture, execution: { ...catalogue7Fixture.execution!, sizing: ["pct_equity", "risk_pct", "units", "value"] } };

const active: { root: Root; host: HTMLElement }[] = [];
afterEach(async () => { for (const { root, host } of active) { await act(async () => root.unmount()); host.remove(); } active.length = 0; });
/** The tab on a strategy that takes each change, as the panel's draft does. */
async function setup(spec: Spec, instrument: InstrumentContext = usEtf, catalogue: Catalogue = moneyCat) {
  Object.assign(globalThis, { IS_REACT_ACT_ENVIRONMENT: true });
  const host = document.createElement("div"); document.body.append(host);
  const root = createRoot(host); active.push({ root, host });
  const onChange = vi.fn();
  function Harness() {
    const [s, setS] = useState(spec);
    return <GeneralTab spec={s} catalogue={catalogue} instrument={instrument} onChange={(n) => { onChange(n); setS(n); }} />;
  }
  await act(async () => root.render(<Harness />));
  return { host, last: () => onChange.mock.calls.at(-1)![0] as Spec };
}
const input = (host: HTMLElement, label: string) => host.querySelector<HTMLInputElement>(`[aria-label="${label}"]`)!;
const why = (host: HTMLElement, label: string) => input(host, label).closest("[title]")?.getAttribute("title");
const type = async (el: Element, value: string) => act(async () => {
  Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(el, value);
  el.dispatchEvent(new Event("input", { bubbles: true }));
});

it("is absent until the engine lists execution options; AmiBroker's groups in order, every AmiBroker control in place", async () => {
  expect((await setup(defaultSpec(), usEtf, catalogueFixture)).host.innerHTML).toBe("");
  const { host } = await setup(defaultSpec());
  expect([...host.querySelectorAll(".ab-group > legend")].map((h) => h.textContent)).toEqual(["Data", "Backtest", "Commissions & rates", "Strategy Vault extras"]);
  // what the lab cannot do stays where AmiBroker has it, greyed, the reason on screen once per group; options it never uses fold away
  for (const label of ["Periodicity", "Use QuickAFL", "commission table", "Dynamic interest symbol", "Futures mode"]) expect(input(host, label)).not.toBeNull();
  for (const label of ["Use QuickAFL", "Dynamic interest symbol"]) expect(input(host, label).closest("[data-ab-unused]")).not.toBeNull();
  expect([...host.querySelectorAll("[data-ab-why]")].map((w) => w.textContent).join(" ")).toContain("Only with Long and short positions.");
  for (const label of ["Periodicity", "Use QuickAFL", "Dynamic interest symbol", "Futures mode"]) {
    expect(input(host, label).disabled).toBe(true);
    expect(why(host, label)).toBeTruthy();
  }
  expect((input(host, "Periodicity") as unknown as HTMLSelectElement).value).toBe("Daily");
  // AmiBroker's words and hints
  for (const text of ["Initial equity", "Pad and align all data to reference symbol:", "(zero means no maximum)", "(zero means allow fractional # of shares)", "(100 means no margin account)"])
    expect(host.textContent).toContain(text);
});

it("money-only fields stay visible but disabled with the reason in % returns, and the block's reason on crypto", async () => {
  const etf = await setup(defaultSpec());
  for (const label of ["Initial equity", "Min. shares", "Round lot size", "percent", "Commission amount", "Account margin", "Allow position size shrinking"]) {
    expect(input(etf.host, label).disabled).toBe(true);
    expect(why(etf.host, label)).toBe(CASH_ONLY);
  }
  const crypto = await setup(defaultSpec(), { kind: "crypto", market: "gl" }); // an index now runs in money; crypto is still blocked
  expect(why(crypto.host, "Min. shares")).toBe(CASH_BLOCKED);
});

it("in money mode writes the AmiBroker limits, commissions and rates; round lot and shrinking show the engine's values", async () => {
  const { host, last } = await setup(withMode(defaultSpec(), "money"));
  // unset: whole lots of 1, and a buy shrunk to the cash left (the engine's values); AmiBroker's dialog defaults are in the tooltip
  expect(input(host, "Round lot size").value).toBe("1");
  expect(why(host, "Round lot size")).toContain("AmiBroker's dialog default is 0");
  expect(input(host, "Allow position size shrinking").checked).toBe(true);
  // Initial equity has its box in Backtest parameters: here its value and a link
  expect(host.querySelector("[data-ab-linked]")!.textContent).toContain("Edit in Backtest parameters");
  await type(input(host, "Min. shares"), "0.1");
  expect(last().execution?.limits).toEqual({ min_shares: 0.1 });
  await type(input(host, "Round lot size"), "5");
  expect(last().execution?.limits).toEqual({ min_shares: 0.1, round_lot: 5 });
  await type(input(host, "Round lot size"), "1"); // 1 is the engine's own: the field goes
  expect(last().execution?.limits).toEqual({ min_shares: 0.1 });
  await type(input(host, "Margin rate [%]"), "8");
  expect(last().execution?.limits).toEqual({ min_shares: 0.1, margin_rate_pct: 8 });
  await act(async () => input(host, "Allow position size shrinking").click());
  expect(last().execution?.limits).toEqual({ min_shares: 0.1, margin_rate_pct: 8, shrink: true });
});

it("Commissions: one radio and one amount; the amount moves with the radio, commission table charges none", async () => {
  const { host, last } = await setup(withMode(defaultSpec(), "money"));
  expect(input(host, "commission table").checked).toBe(true);
  expect(input(host, "Commission amount").disabled).toBe(true);
  await act(async () => input(host, "percent").click());
  await type(input(host, "Commission amount"), "0.05");
  expect(last().execution?.costs).toEqual({ commission: { pct: 0.05 } });
  await act(async () => input(host, "$ per trade").click());
  expect(last().execution?.costs).toEqual({ commission: { per_order: 0.05 } });
  expect(input(host, "Commission amount").value).toBe("0.05");
  await act(async () => input(host, "commission table").click());
  expect(last().execution?.costs).toBeUndefined();
});

it("Reverse entry signal forces exit: disabled long-only, unticked = ignore the opposite signal", async () => {
  const long = await setup(defaultSpec());
  expect(input(long.host, "Reverse entry signal forces exit").disabled).toBe(true);
  expect(why(long.host, "Reverse entry signal forces exit")).toBe("Only with Long and short positions.");
  const both = await setup(withDirection(defaultSpec(), "both"));
  expect(input(both.host, "Reverse entry signal forces exit").checked).toBe(true);
  await act(async () => input(both.host, "Reverse entry signal forces exit").click());
  expect(both.last().execution?.opposite).toBe("ignore");
});

it("a portfolio greys what its engine does not list in catalogue.portfolio.accepts; the position limits apply to each buy", async () => {
  const spec = { ...withMode(defaultSpec(), "money"), portfolio: { universe: { basket: "nifty50" } } } as Spec, inPort: InstrumentContext = { kind: "portfolio", market: "in" };
  const none = await setup(spec, inPort);
  for (const label of ["Pad and align all data to reference symbol", "Tick size", "Fixed annual interest [%]", "Margin rate [%]", "Account margin", "Allow same bar exit / entry signal", "Re-enter on the exit bar"]) {
    expect(input(none.host, label).disabled).toBe(true);
    expect(why(none.host, label)).toBe(PORTFOLIO_NOT_YET);
  }
  for (const label of ["Min. shares", "Min. pos. value", "Max. pos. value", "Round lot size"]) expect(input(none.host, label).disabled).toBe(false);
  // the engine's list (tick size, pad & align, interest and margin are not on it)
  const listed = { ...moneyCat, portfolio: { ...portfolioCatalogueFixture.portfolio, accepts: ["prices", "delays", "exit_at_stop", "activate_stops_immediately", "nbar_has_priority", "allow_same_bar_exit", "reentry", "reenter_on_exit_bar", "bars_held_from"] } } as Catalogue;
  const { host, last } = await setup(spec, inPort, listed);
  for (const label of ["Allow same bar exit / entry signal", "Re-enter on the exit bar"]) expect(input(host, label).disabled).toBe(false);
  for (const label of ["Tick size", "Margin rate [%]", "Pad and align all data to reference symbol"]) expect(input(host, label).disabled).toBe(true);
  await act(async () => input(host, "Allow same bar exit / entry signal").click());
  expect(last().execution?.allow_same_bar_exit).toBe(false);
  // the portfolio has always shrunk a buy to the cash left: ticked while unset, unticking writes shrink false
  const shrink = input(host, "Allow position size shrinking");
  expect([shrink.disabled, shrink.checked]).toEqual([false, true]);
  await act(async () => shrink.click());
  expect(last().execution?.limits).toEqual({ shrink: false });
});
