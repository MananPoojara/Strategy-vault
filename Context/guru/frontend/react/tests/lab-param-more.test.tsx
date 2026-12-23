import { afterEach, expect, it, vi } from "vitest";
import { act } from "react";
import { ParamRule } from "../src/features/lab/ParamRule";
import { ForeignProvider } from "../src/features/lab/ForeignFields";
import type { RuleNode } from "../src/features/lab/types";
import { catalogueFixture as cat, mount, unmount } from "./fixtures/lab";

afterEach(async () => { await unmount(); });
const keys = (host: HTMLElement) => [...host.querySelectorAll(".lab-param-k")].map((k) => k.textContent);
const rule = (node: RuleNode) => mount(<ParamRule node={node} catalogue={cat} label="Entry 1" onChange={vi.fn()} onLhs={vi.fn()} />);

it("an AmiBroker calculation stays on screen without opening More; Bars ago and the symbol wait behind More (AFL Ref(x, -n))", async () => {
  const host = await rule({ lhs: { s: "stoch", p: { length: 14, variant: 1 } }, op: ">", rhs: { value: 80 } } as RuleNode);
  expect(keys(host)).toContain("Calculation");
  expect(keys(host)).not.toContain("Bars ago");
  const more = host.querySelector<HTMLButtonElement>("[data-lab-param-more]")!;
  expect(more.textContent).toBe("More ▾");
  await act(async () => more.click());
  expect(keys(host)).toContain("Bars ago");
});

it("a rule that already reads n bars ago opens with Bars ago shown", async () => {
  const host = await rule({ lhs: { s: "stoch", p: { length: 14 }, offset: 2 }, op: ">", rhs: { value: 80 } } as RuleNode);
  expect(keys(host)).toContain("Bars ago");
  expect(host.querySelector("[data-lab-param-more]")).toBeNull();
});

it("Foreign ticker is always on screen where another instrument can be read; Bars ago stays behind More", async () => {
  const catalogue = { ...cat, max_foreign: 4 };
  const host = await mount(<ForeignProvider value={{ catalogue, market: "in", ticker: "RELIANCE", options: [{ ticker: "NIFTY 50", label: "NIFTY 50", disabled: false, hasVolume: false }] }}>
    <ParamRule node={{ lhs: { s: "close" }, op: ">", rhs: { value: 1 } } as RuleNode} catalogue={catalogue} label="Entry 1" onChange={vi.fn()} onLhs={vi.fn()} />
  </ForeignProvider>);
  expect(keys(host)).toContain("Foreign ticker");
  expect(keys(host)).not.toContain("Bars ago");
  const pick = host.querySelector<HTMLSelectElement>('select[aria-label="Entry 1 check symbol"]')!;
  expect([...pick.options].map((o) => o.text)).toEqual(["This instrument (RELIANCE)", "NIFTY 50"]);
});

it("RSI starts on AmiBroker's calculation and keeps it behind More, as Wilder used to be; Wilder chosen stays on screen", async () => {
  const variant = { key: "variant", label: "Variant (0 Wilder/TradingView/AmiBroker after warm-up, 1 Cutler/TradeStation RSI JP, 2 AmiBroker from bar 1)", default: 0, min: 0, max: 2, step: 1, integer: true };
  const catalogue = { ...cat, indicators: cat.indicators.map((i) => i.id === "rsi" ? { ...i, params: [...i.params, variant] } : i) };
  const card = (v: number) => mount(<ParamRule node={{ lhs: { s: "rsi", p: { length: 14, variant: v } }, op: "crosses_above", rhs: { value: 30 } } as RuleNode} catalogue={catalogue} label="Entry 1" onChange={vi.fn()} onLhs={vi.fn()} />);
  const host = await card(2);
  expect(keys(host)).not.toContain("Calculation");
  await act(async () => host.querySelector<HTMLButtonElement>("[data-lab-param-more]")!.click());
  expect(keys(host)).toContain("Calculation");
  expect(host.querySelector<HTMLSelectElement>('select[aria-label="Entry 1 check calculation"]')!.selectedOptions[0].text).toBe("AmiBroker (from bar 1)");
  await unmount();
  expect(keys(await card(0))).toContain("Calculation");
});

it("a rule on an indicator whose setting names its values shows a list, not a number box", async () => {
  const base = cat.indicators.find((i) => i.computed)!;
  const anchored = { ...base, id: "twap", name: "TWAP", outputs: ["twap"], params: [{ key: "anchor", label: "Anchor (1 week, 2 month, 3 quarter, 4 year)", default: 1, min: 1, max: 4, step: 1, integer: true }] };
  const onChange = vi.fn(), node = { lhs: { s: "close" }, op: ">", rhs: { s: "twap" } } as RuleNode;
  const host = await mount(<ParamRule node={node} catalogue={{ ...cat, indicators: [...cat.indicators, anchored] }} label="Buy 1" onChange={onChange} onLhs={vi.fn()} />);
  const pick = [...host.querySelectorAll("select")].find((s) => [...s.options].some((o) => o.textContent === "Quarter"))!;
  expect([...pick.options].map((o) => o.textContent)).toEqual(["Week", "Month", "Quarter", "Year"]);
  await act(async () => { pick.value = "3"; pick.dispatchEvent(new Event("change", { bubbles: true })); });
  expect(JSON.stringify(onChange.mock.lastCall![0])).toContain('"p":{"anchor":3}');
});
