import { act } from "react";
import { afterEach, expect, it, vi } from "vitest";
import CosmosPanel from "../src/features/lab/cosmos/CosmosPanel";
import { layout } from "../src/features/lab/cosmos/layout";
import { buildGraph } from "../src/features/lab/cosmos/graph";
import { firstRule } from "../src/features/lab/defaults";
import { INDICATOR_RULES } from "../src/features/lab/indicator-rules";
import { catalogueFixture, mount, unmount } from "./fixtures/lab";

afterEach(unmount);
const cat = { ...catalogueFixture, indicators: catalogueFixture.indicators.map((i) => i.id === "macd" ? { ...i, definition: "macd = ema(close, fast) − ema(close, slow); signal = ema(macd, 9)" } : i) };
const type = async (el: HTMLInputElement, value: string) => act(async () => {
  Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(el, value);
  el.dispatchEvent(new Event("input", { bubbles: true }));
});
const choose = async (el: HTMLSelectElement, value: string) => act(async () => { el.value = value; el.dispatchEvent(new Event("change", { bubbles: true })); });
const click = async (el: Element | null | undefined) => { expect(el).toBeTruthy(); await act(async () => (el as HTMLElement).click()); };
const num = (host: HTMLElement, label: string) => [...host.querySelectorAll(".cos-nums dt")].find((d) => d.textContent === label)?.nextElementSibling?.textContent;
const card = (host: HTMLElement, name: string) => host.querySelector<HTMLElement>(`aside[aria-label="${name} details"]`);
const button = (root: HTMLElement | null, name: string) => [...(root?.querySelectorAll("button") ?? [])].find((b) => b.textContent === name || b.getAttribute("aria-label") === name);
const find = async (host: HTMLElement, name: string) => {
  await type(host.querySelector<HTMLInputElement>('input[aria-label="Find an indicator"]')!, name);
  await click(host.querySelector('[aria-label="Matching indicators"] button'));
};

it("shows the headline numbers and, without WebGL, a list; a found indicator opens its card with links and actions", async () => {
  const onChart = vi.fn(() => null), onUse = vi.fn();
  const host = await mount(<CosmosPanel catalogue={cat} onChart={onChart} onUse={onUse} />);
  expect(host.querySelector('[role="alert"]')).toBeNull(); // every gate passed
  expect(num(host, "Indicators")).toBe(String(cat.indicators.length));
  expect(num(host, "Listed only")).toBe(String(cat.indicators.filter((i) => !i.computed).length));
  expect(host.textContent).toMatch(/cannot draw the 3D sky/);
  await find(host, "MACD");
  expect(card(host, "MACD")!.textContent).toMatch(/Built from/);
  await click(button(card(host, "MACD"), "Use as entry"));
  expect(onUse).toHaveBeenCalledWith(expect.objectContaining({ id: "macd" }));
  await click(button(card(host, "MACD"), "Open on chart"));
  expect(onChart).toHaveBeenCalledWith(expect.objectContaining({ id: "macd" }));
  await click(button(card(host, "MACD"), "Exponential Moving Average")); // built from: its own card, with MACD under "Used by"
  const ema = card(host, "Exponential Moving Average")!;
  expect(ema.textContent).toMatch(/Used by/);
  expect(button(ema, "MACD")).toBeTruthy();
});

it("a refused chart add shows why; a listed-only indicator shows no actions; filters narrow the count", async () => {
  const host = await mount(<CosmosPanel catalogue={cat} onChart={() => "Needs volume; this instrument has no volume in its data."} onUse={() => {}} />);
  await find(host, "On-Balance");
  await click(button(card(host, "On-Balance Volume"), "Open on chart"));
  expect(card(host, "On-Balance Volume")!.querySelector('[role="status"]')!.textContent).toMatch(/Needs volume/);
  const listed = cat.indicators.find((i) => !i.computed)!;
  await find(host, listed.name);
  expect(button(card(host, listed.name), "Use as entry")).toBeUndefined();
  await choose(host.querySelector<HTMLSelectElement>('select[aria-label="Rule source"]')!, "listed_only");
  expect(num(host, "Shown")).toBe(String(cat.indicators.filter((i) => !i.computed).length));
});

it("the sky is deterministic, and the Entry & exit view leaves listed-only indicators out", () => {
  const g = buildGraph({ indicators: cat.indicators, rules: INDICATOR_RULES, genericRule: (i) => firstRule(i, {}), presets: [{ id: "green", label: "Nth green candle" }] });
  expect(JSON.stringify(layout(g, "indicators"))).toBe(JSON.stringify(layout(g, "indicators")));
  const rules = layout(g, "rules").stars.filter((s) => s.kind === "indicator").map((s) => s.id.slice(10));
  expect(rules.sort()).toEqual(cat.indicators.filter((i) => i.computed).map((i) => i.id).sort());
  expect(layout(g, "indicators").stars.filter((s) => s.dim).length).toBe(cat.indicators.filter((i) => !i.computed).length);
});
