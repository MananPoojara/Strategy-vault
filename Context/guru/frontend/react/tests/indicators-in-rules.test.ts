import {expect, it} from "vitest";
import {buildStrategyIndicators, indicatorsInRules} from "../src/services/strategy-indicators";

it("reads the RSI and moving-average lengths a daily rule names, and nothing else", () => {
  expect(indicatorsInRules(['F|"Close > 200MA"', 'E|"2 Period RSI < 10"', 'X|RSI(2) > 70'])).toEqual({rsi: [2], sma: [200]});
  expect(indicatorsInRules(['F|The SPY is above its 200-day moving average'])).toEqual({rsi: [], sma: [200]});
  expect(indicatorsInRules(['E|Weekly RSI(2) < 10'])).toEqual({rsi: [], sma: []});
  expect(indicatorsInRules(['E|the 10-day exponential moving average', 'E|VIX RSI(2) > 90'])).toEqual({rsi: [], sma: []});
});
it("draws them only from a full history, and keeps the awaiting note when a rule names none", () => {
  const n = 30, c = Array.from({length: n}, (_, i) => 100 + (i % 5)), d = Array.from({length: n}, (_, i) => `2026-01-${String(i + 1).padStart(2, "0")}`);
  const prices = {d, o: c, h: c.map(x => x + 1), l: c.map(x => x - 1), c} as never, base = {id: "zz_new", prices, fullHistory: true, parameters: {}};
  expect(buildStrategyIndicators({...base, rules: ["E|RSI(2) < 10"]})).toMatchObject({status: "ready", series: [{key: "rsi-2", placement: "pane"}]});
  expect(buildStrategyIndicators({...base, fullHistory: false, rules: ["E|RSI(2) < 10"]}).status).toBe("unavailable");
  expect(buildStrategyIndicators({...base, rules: ["E|Buy the open"]}).status).toBe("unsupported");
});
