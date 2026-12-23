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

it("uses the daylight atlas on light app themes and switches with the active theme", async () => {
  const root = document.documentElement;
  const originalTheme = root.getAttribute("data-theme");
  const style = document.createElement("style");
  style.textContent = ':root[data-theme="test-atlas-light"] { --bg: #f2f9fa; } :root[data-theme="test-atlas-dark"] { --bg: #0d1727; }';
  document.head.append(style);
  root.setAttribute("data-theme", "test-atlas-light");
  try {
    const host = await mount(<CosmosPanel catalogue={cat} onChart={() => null} onUse={() => {}} />);
    const panel = host.querySelector(".lab-cosmos")!;
    expect(panel.getAttribute("data-sky")).toBe("light");
    expect(panel.querySelector('nav[aria-label="Categories"]')).not.toBeNull();
    await act(async () => root.setAttribute("data-theme", "test-atlas-dark"));
    expect(panel.getAttribute("data-sky")).toBe("dark");
    await act(async () => root.setAttribute("data-theme", "test-atlas-light"));
    expect(panel.getAttribute("data-sky")).toBe("light");
  } finally {
    style.remove();
    if (originalTheme === null) root.removeAttribute("data-theme"); else root.setAttribute("data-theme", originalTheme);
  }
});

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
  const trail = host.querySelector<HTMLElement>('nav[aria-label="Cosmos navigation"]')!;
  expect(trail.textContent).toContain("MACD");
  expect(trail.querySelector('[aria-current="location"]')?.textContent).toBe("Exponential Moving Average");
  await click(button(trail, "← Back"));
  expect(card(host, "MACD")).toBeTruthy();
  await act(async () => window.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape" })));
  expect(host.querySelector('aside[aria-label="Cluster details"]')).toBeTruthy();
  expect(trail.querySelector('[aria-current="location"]')?.textContent).toBe("Oscillators");
  await click(button(trail, "Whole map"));
  expect(host.querySelector('aside[aria-label="Cosmos guide"]')).toBeTruthy();
  expect((button(trail, "← Back") as HTMLButtonElement).disabled).toBe(true);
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
  const stars = layout(g, "indicators").stars;
  expect(stars.map((star) => star.id.slice(10)).sort()).toEqual(cat.indicators.map((i) => i.id).sort());
  const rules = layout(g, "rules").stars.filter((s) => s.kind === "indicator").map((s) => s.id.slice(10));
  expect(rules.sort()).toEqual(cat.indicators.filter((i) => i.computed).map((i) => i.id).sort());
  expect(layout(g, "indicators").stars.filter((s) => s.dim).length).toBe(cat.indicators.filter((i) => !i.computed).length);
});


it("offers the complete indicator directory, including building blocks and listed-only entries", async () => {
  const host = await mount(<CosmosPanel catalogue={cat} onChart={() => null} onUse={() => {}} />);
  await click(button(host, `Browse all ${cat.indicators.length} indicators →`));
  const entries = [...host.querySelectorAll<HTMLButtonElement>(".cos-directory [data-indicator-id]")];
  expect(entries.map((el) => el.dataset.indicatorId).sort()).toEqual(cat.indicators.map((i) => `indicator:${i.id}`).sort());
  await click(entries.find((el) => el.dataset.indicatorId === "indicator:macd"));
  expect(card(host, "MACD")).toBeTruthy();
});
