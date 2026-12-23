import { expect, it } from "vitest";
import { defaultRulesSpec, newStrategySpec } from "../src/features/lab/spec-model";
import { DEFAULT_EXIT, defaultExitNodes } from "../src/features/lab/defaults";
import type { RuleNode } from "../src/features/lab/types";

const buy = { lhs: { s: "rsi" }, op: "crosses_above", rhs: { value: 30 } } as RuleNode;
const sell = { lhs: { s: "rsi" }, op: "crosses_below", rhs: { value: 70 } } as RuleNode;
const filter = { lhs: { s: "close" }, op: ">", rhs: { s: "ema", p: { length: 200 } }, filter: true } as unknown as RuleNode;

it("'Use as my rules' gives exactly the Default rules: no ATR band or stop left over, filters kept", () => {
  const start = newStrategySpec();
  expect(start.exit).toHaveProperty("dual_atr"); // a new strategy starts with the widening ATR stop (the Exit card's default)
  const s = { ...start, entry: { ...start.entry, all: [...start.entry.all, filter] }, exit: { ...start.exit, stop_loss: { pct: 3 } } } as typeof start;
  const out = defaultRulesSpec(s, buy, [sell]);
  expect(out.exit).toEqual({ any: [sell] });
  expect(out.entry.all).toEqual([buy, filter]);
  // no exit of its own: the default exit the panel names (1st up close, 4th down close), nothing else
  expect(defaultRulesSpec(s, buy, defaultExitNodes(DEFAULT_EXIT, false)).exit).toEqual({ any: defaultExitNodes(DEFAULT_EXIT, false) });
});
