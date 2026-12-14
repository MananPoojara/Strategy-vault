import { act } from "react";
import { expect, it, vi } from "vitest";
import { toTradePrices } from "../src/features/lab/AmiSettings";
import { withDirection, withEntryOrder } from "../src/features/lab/execution-model";
import { StopsTab } from "../src/features/lab/settings/StopsTab";
import { TradesTab } from "../src/features/lab/settings/TradesTab";
import { PORTFOLIO_NOT_YET } from "../src/features/lab/settings/common";
import { defaultSpec, setExecution, starterSpec } from "../src/features/lab/spec-model";
import type { Catalogue, Spec } from "../src/features/lab/types";
import { catalogueFixture, mount } from "./fixtures/lab";

const pick = (host: HTMLElement, selector: string, v: string) => act(async () => {
  const el = host.querySelector<HTMLSelectElement>(selector)!; el.value = v; el.dispatchEvent(new Event("change", { bubbles: true }));
});
const portfolio = (s: Spec) => ({ ...s, portfolio: { universe: { basket: "nifty50" } } }) as Spec;
/** The keys the portfolio engine lists (catalogue.portfolio.accepts), mocked. */
const ACCEPTS = ["prices", "delays", "exit_at_stop", "activate_stops_immediately", "nbar_has_priority", "allow_same_bar_exit", "reentry", "reenter_on_exit_bar", "bars_held_from"];
const listed = { ...catalogueFixture, portfolio: { modes: ["signals"], max_universe: 120, max_open: 50, accepts: ACCEPTS } } as unknown as Catalogue;
const titleOf = (el: Element | null) => el?.closest("[title]")?.getAttribute("title");
const radio = (host: HTMLElement, stop: string, label: string) => host.querySelector<HTMLInputElement>(`[data-lab-stop="${stop}"] input[aria-label="${label}"]`)!;
const type = async (el: Element, value: string) => act(async () => {
  Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(el, value);
  el.dispatchEvent(new Event("input", { bubbles: true }));
});

it("Trades keeps both groups visible: short fields greyed with a reason on a long-only strategy", async () => {
  const onChange = vi.fn();
  const host = await mount(<TradesTab spec={toTradePrices(defaultSpec())} catalogue={catalogueFixture} onChange={onChange} />);
  const groups = [...host.querySelectorAll<HTMLFieldSetElement>("[data-lab-trade-group]")];
  expect(groups.map((g) => [g.querySelector("legend")!.textContent, g.disabled])).toEqual([["Long trades", false], ["Short trades", true]]);
  expect(groups[1].title).toBe("This strategy takes long trades only.");
  expect(host.querySelector<HTMLSelectElement>('select[aria-label="Cover price"]')).not.toBeNull();
  await pick(host, 'select[aria-label="Sell price"]', "close");
  expect(onChange.mock.calls.at(-1)![0].execution.prices).toEqual({ buy: "open", sell: "close" });
});

it("Trades greys the grid under a scenario, the buy row of a limit entry, and the grid in a portfolio whose engine does not take prices", async () => {
  let host = await mount(<TradesTab spec={setExecution(defaultSpec(), { fill: "close" })} catalogue={catalogueFixture} onChange={vi.fn()} />);
  expect(host.querySelector<HTMLSelectElement>('select[aria-label="Buy price"]')!.value).toBe("close"); // the scenario as prices
  expect(titleOf(host.querySelector('select[aria-label="Buy price"]'))).toBe("Set by the scenario; choose Custom (consult the manual) to edit.");
  host = await mount(<TradesTab spec={withEntryOrder(toTradePrices(withDirection(defaultSpec(), "both")), "", "limit")} catalogue={catalogueFixture} onChange={vi.fn()} />);
  expect(host.querySelector<HTMLSelectElement>('select[aria-label="Buy price"]')!.disabled).toBe(true);
  expect(host.querySelector<HTMLSelectElement>('select[aria-label="Sell price"]')!.disabled).toBe(false);
  expect(host.querySelector<HTMLSelectElement>('select[aria-label="Scenario"]')!.disabled).toBe(true);
  expect(titleOf(host.querySelector('select[aria-label="Buy price"]'))).toContain("Enters by a limit or stop order");
  host = await mount(<TradesTab spec={portfolio(defaultSpec())} catalogue={catalogueFixture} onChange={vi.fn()} />);
  expect([...host.querySelectorAll<HTMLFieldSetElement>("[data-lab-trade-group]")].every((g) => g.disabled && g.title === PORTFOLIO_NOT_YET)).toBe(true);
  // the engine lists prices and delays: the long side edits, with the portfolio's one rule in the tooltip
  host = await mount(<TradesTab spec={portfolio(toTradePrices(defaultSpec()))} catalogue={listed} onChange={vi.fn()} />);
  const long = host.querySelector<HTMLFieldSetElement>('[data-lab-trade-group="Long trades"]')!;
  expect([long.disabled, long.title]).toEqual([false, "In a portfolio: Close with delay 0, or Open with delay 1."]);
});

it("Scenario: AmiBroker's Custom first; a portfolio offers only what its engine takes; saved settings it refuses are named with a Remove", async () => {
  let host = await mount(<TradesTab spec={defaultSpec()} catalogue={catalogueFixture} onChange={vi.fn()} />);
  const options = () => [...host.querySelectorAll<HTMLOptionElement>('select[aria-label="Scenario"] option')];
  expect(options()[0].textContent).toBe("Custom (consult the manual)");
  expect(options().map((o) => o.value)).toEqual(["prices", "next_open", "next_open_stops_close", "next_open_stops_open", "close", "close_stops_close", "close_stops_open"]);
  host = await mount(<TradesTab spec={portfolio(defaultSpec())} catalogue={catalogueFixture} onChange={vi.fn()} />);
  expect(options().filter((o) => !o.disabled).map((o) => o.value)).toEqual(["next_open", "close"]);
  host = await mount(<TradesTab spec={portfolio(defaultSpec())} catalogue={listed} onChange={vi.fn()} />);
  expect(options().every((o) => !o.disabled)).toBe(true);
  const onChange = vi.fn();
  host = await mount(<TradesTab spec={portfolio(setExecution(toTradePrices(defaultSpec()), { tick_size: 0.05 }))} catalogue={listed} onChange={onChange} />);
  expect(host.querySelector("[data-lab-portfolio-stray]")!.textContent).toContain("tick_size.");
  await act(async () => host.querySelector<HTMLButtonElement>("[data-lab-portfolio-stray] button")!.click());
  const ex = onChange.mock.calls.at(-1)![0].execution;
  expect([ex.tick_size, ex.prices]).toEqual([undefined, { buy: "open", sell: "open" }]);
});

it("Stops shows what a run uses: a strategy with a stop and no saved setting runs intraday with Activate on", async () => {
  const host = await mount(<StopsTab spec={defaultSpec()} catalogue={catalogueFixture} onChange={vi.fn()} />);
  expect([...host.querySelectorAll("legend")].map((l) => l.textContent)).toEqual(["Maximum loss stop", "Profit target", "Trailing stop", "N-bar stop", "Strategy Vault extras"]);
  expect(host.querySelector<HTMLInputElement>('input[aria-label="Activate stops immediately"]')!.checked).toBe(true);
  expect(host.querySelector<HTMLSelectElement>('select[aria-label="Stop-loss exit mode"]')!.value).toBe("1");
  // percent of profit only on the trailing stop, as in AmiBroker; the amount box is always there
  expect(radio(host, "stop_loss", "percent of profit")).toBeNull();
  expect(radio(host, "trailing", "percent of profit")).not.toBeNull();
  expect(host.querySelector<HTMLInputElement>('input[aria-label="Stop-loss loss"]')!.disabled).toBe(true);
});

it("Stops on a strategy with no stop shows AmiBroker's defaults and writes them with the first stop (owner Q6)", async () => {
  const onChange = vi.fn();
  let host = await mount(<StopsTab spec={starterSpec()} catalogue={catalogueFixture} onChange={onChange} />);
  expect(host.querySelector<HTMLInputElement>('input[aria-label="Activate stops immediately"]')!.checked).toBe(false);
  expect([...host.querySelectorAll<HTMLSelectElement>('select[aria-label$="exit mode"]')].map((s) => s.value)).toEqual(["0", "0", "0"]); // N-bar has none, as AmiBroker
  await act(async () => radio(host, "stop_loss", "percent").click());
  let next = onChange.mock.calls.at(-1)![0] as Spec;
  expect(next.exit.stop_loss).toEqual({ pct: 5 });
  expect([next.execution?.activate_stops_immediately, next.execution?.exit_at_stop]).toEqual([false, { stop_loss: 0, target: 0, trailing: 0, bars: 0 }]);
  // a saved choice is kept
  host = await mount(<StopsTab spec={setExecution(starterSpec(), { activate_stops_immediately: true, exit_at_stop: { target: 2 } })} catalogue={catalogueFixture} onChange={onChange} />);
  await act(async () => radio(host, "n_bar", "bars").click());
  next = onChange.mock.calls.at(-1)![0] as Spec;
  expect([next.execution?.activate_stops_immediately, next.execution?.exit_at_stop]).toEqual([true, { stop_loss: 0, target: 2, trailing: 0, bars: 0 }]);
});

it("Stops edits the Exit card's fields: stop kind and amount, exit mode, re-entry delay, N-bar and Has priority", async () => {
  const onChange = vi.fn();
  let host = await mount(<StopsTab spec={defaultSpec()} catalogue={catalogueFixture} onChange={onChange} />);
  await act(async () => radio(host, "trailing", "percent of profit").click());
  expect(onChange.mock.calls.at(-1)![0].exit.trailing).toEqual({ profit_pct: 40 });
  await pick(host, 'select[aria-label="Target exit mode"]', "0");
  expect(onChange.mock.calls.at(-1)![0].execution.exit_at_stop).toEqual({ target: 0 });
  await act(async () => radio(host, "n_bar", "disabled").click());
  expect(onChange.mock.calls.at(-1)![0].exit.any).toEqual([]);
  await act(async () => host.querySelector<HTMLInputElement>('input[aria-label="Has priority"]')!.click());
  expect(onChange.mock.calls.at(-1)![0].execution.nbar_has_priority).toBe(true);
  const spec: Spec = { ...defaultSpec(), exit: { ...defaultSpec().exit, stop_loss: { pct: 3 } } };
  host = await mount(<StopsTab spec={spec} catalogue={catalogueFixture} onChange={onChange} />);
  expect(host.querySelector<HTMLInputElement>('input[aria-label="Stop-loss loss"]')!.value).toBe("3");
  await type(host.querySelector('input[aria-label="Stop-loss loss"]')!, "4");
  expect(onChange.mock.calls.at(-1)![0].exit.stop_loss).toEqual({ pct: 4 });
  await type(host.querySelector('input[aria-label="Stop-loss re-entry delay"]')!, "2");
  expect(onChange.mock.calls.at(-1)![0].execution.reentry).toEqual({ stop_loss: 2 });
});

it("Stops: one set for long and short (the short side's own amounts under extras), an entry-candle stop kept as is, portfolio greying by capability", async () => {
  const onChange = vi.fn();
  let host = await mount(<StopsTab spec={withDirection(defaultSpec(), "both")} catalogue={catalogueFixture} onChange={onChange} />);
  expect(host.querySelector('[data-lab-short-stops] [aria-label="Short stop-loss type"]')).not.toBeNull();
  await act(async () => radio(host, "stop_loss", "percent").click());
  const both = onChange.mock.calls.at(-1)![0] as Spec;
  expect([both.exit.stop_loss, both.short_side!.exit.stop_loss]).toEqual([{ pct: 5 }, { pct: 5 }]);
  host = await mount(<StopsTab spec={{ ...defaultSpec(), exit: { ...defaultSpec().exit, stop_loss: { candle: "low" } } } as unknown as Spec} catalogue={catalogueFixture} onChange={vi.fn()} />);
  expect(host.querySelector('[data-lab-stop="stop_loss"]')!.textContent).toContain('"candle":"low"');
  // not listed: greyed with the engine's own values (active, intraday); the stop itself still runs
  host = await mount(<StopsTab spec={portfolio(starterSpec())} catalogue={catalogueFixture} onChange={vi.fn()} />);
  const activate = host.querySelector<HTMLInputElement>('input[aria-label="Activate stops immediately"]')!;
  expect([activate.disabled, activate.checked, titleOf(activate)]).toEqual([true, true, PORTFOLIO_NOT_YET]);
  const mode = host.querySelector<HTMLSelectElement>('select[aria-label="Stop-loss exit mode"]')!;
  expect([mode.disabled, mode.value, mode.title]).toEqual([true, "1", PORTFOLIO_NOT_YET]);
  expect(radio(host, "stop_loss", "percent").disabled).toBe(false);
  expect(host.querySelector<HTMLInputElement>('input[aria-label="Has priority"]')!.disabled).toBe(true);
  // listed: editable, AmiBroker's defaults while no stop is set
  host = await mount(<StopsTab spec={portfolio(starterSpec())} catalogue={listed} onChange={vi.fn()} />);
  expect(host.querySelector<HTMLInputElement>('input[aria-label="Activate stops immediately"]')!.disabled).toBe(false);
  expect(host.querySelector<HTMLSelectElement>('select[aria-label="Stop-loss exit mode"]')!.disabled).toBe(false);
  expect(host.querySelector<HTMLInputElement>('input[aria-label="Stop-loss re-entry delay"]')!.disabled).toBe(false);
});
