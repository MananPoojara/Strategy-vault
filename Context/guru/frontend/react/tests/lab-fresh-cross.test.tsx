import { afterEach, expect, it, vi } from "vitest";
import { act, useState } from "react";
import { RuleBuilder } from "../src/features/lab/RuleBuilder";
import { crossOfFresh, defaultBand, freshOf } from "../src/features/lab/BandRule";
import { words } from "../src/features/lab/PlainRules";
import { defaultSpec } from "../src/features/lab/spec-model";
import type { Catalogue, RuleNode, Spec } from "../src/features/lab/types";
import { catalogue7Fixture, mount, unmount } from "./fixtures/lab";

afterEach(unmount);
const base = catalogue7Fixture.indicators[0];
const bbParams = [{ key: "length", label: "Length", default: 20, min: 1, max: 500, step: 1, integer: true }, { key: "mult", label: "Multiplier", default: 2, min: 0.1, max: 10, step: 0.1, integer: false }];
const cat: Catalogue = { ...catalogue7Fixture, indicators: [...catalogue7Fixture.indicators,
  { ...base, id: "bb", name: "Bollinger Bands", category: "Volatility", outputs: ["basis", "upper", "lower"], params: bbParams },
  { ...base, id: "bbpct", name: "Bollinger %B", category: "Volatility", placement: "pane", outputs: ["pct_b"], params: bbParams }] };
const pctB = { s: "bbpct", p: { length: 20, mult: 2 } };
const cross = { lhs: pctB, op: "crosses_below", rhs: { value: 0 } } as unknown as RuleNode;

it("a fresh cross is the Below %B AFL's freshb: setup on the side before the cross while flat, trigger past it; it round-trips", () => {
  const f = freshOf(cross)!;
  expect(f).toEqual({ setup: { lhs: pctB, op: ">", rhs: { value: 0 } }, trigger: { lhs: pctB, op: "<", rhs: { value: 0 } }, when_flat: true });
  expect(crossOfFresh(f)).toEqual(cross);
  expect(crossOfFresh(freshOf({ ...(cross as object), op: "crosses_above" } as RuleNode)!)).toMatchObject({ op: "crosses_above" });
  expect(freshOf({ ...(cross as object), op: "<" } as RuleNode)).toBeUndefined(); // only a crossing
  const { when_flat: _w, ...plain } = f as unknown as Record<string, unknown>;
  expect(crossOfFresh(plain as unknown as RuleNode)).toBeUndefined(); // an ordinary setup is not a fresh cross
  expect(crossOfFresh(defaultBand({ s: "bbpct", p: { length: 20, mult: 2 } }, false))).toBeUndefined();
  expect(words(f, cat).text).toMatch(/crosses below 0 \(fresh: only after it was on the other side on a bar with no position/);
});

it("an entry crossing offers Fresh cross; it stays one parameter list and Compare turns it back into the crossing", async () => {
  const onChange = vi.fn();
  const start: Spec = { ...defaultSpec(), entry: { all: [cross] } };
  function Host() {
    const [spec, setSpec] = useState(start);
    return <RuleBuilder spec={spec} catalogue={cat} onChange={(s) => { onChange(s); setSpec(s); }} settings={{ from: "", to: "", fees: "", slippage: "" }}
      onSettings={() => {}} problems={[]} running={false} onRun={() => {}} />;
  }
  const host = await mount(<Host />), last = () => onChange.mock.calls.at(-1)![0] as Spec;
  const button = (text: string) => [...host.querySelectorAll<HTMLButtonElement>("[data-lab-card=entry] button")].find((b) => b.textContent === text);
  await act(async () => button("Fresh cross")!.click());
  expect(last().entry.all[0]).toEqual(freshOf(cross));
  expect(host.querySelector("[data-lab-card=entry] [data-lab-param]")).not.toBeNull();
  expect(button("Fresh cross")!.getAttribute("aria-pressed") ?? button("Fresh cross")!.getAttribute("aria-checked")).toBe("true");
  await act(async () => button("Compare")!.click());
  expect(last().entry.all[0]).toEqual(cross);
  // exit rules never offer it (when_flat arms while the position is flat)
  expect([...host.querySelectorAll("[data-lab-card=exit] button")].some((b) => b.textContent === "Fresh cross")).toBe(false);
});
