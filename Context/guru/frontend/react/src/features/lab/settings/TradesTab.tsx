import { PRICE_FIELDS } from "../AmiSettings";
import { ExecutionPanel } from "../ExecutionPanel";
import { NumField } from "../OperandEditor";
import { directionOf, MAX_TRADE_DELAY, SIDE_LABEL, toTradePrices, tradeKeys, tradePriceProblems, usesTradePrices, withTradeKeys } from "../execution-model";
import { setExecution } from "../spec-model";
import type { Catalogue, Execution, PositionLimits, Spec, TradePrice, TradeSide } from "../types";
import { PORTFOLIO_LIMITS, portfolioPriceProblems } from "../portfolio-model";
import { accepts, Group, portfolioWhy, Row } from "./common";
import { ScenarioPreset } from "./StopsTab";

export { ordered, ScenarioPreset } from "./StopsTab";

/** Execution settings a portfolio may refuse, by the name catalogue.portfolio.accepts lists them under; limits are checked key by key. */
const PORTFOLIO_KEYS: [keyof Execution, string][] = [["prices", "prices"], ["delays", "delays"], ["reentry", "reentry"], ["exit_at_stop", "exit_at_stop"],
  ["activate_stops_immediately", "activate_stops_immediately"], ["nbar_has_priority", "nbar_has_priority"], ["allow_same_bar_exit", "allow_same_bar_exit"],
  ["bars_held_from", "bars_held_from"], ["reenter_on_exit_bar", "reenter_on_exit_bar"], ["tick_size", "tick_size"], ["pad_align", "pad_align"]];
const LIMIT_KEYS: Record<string, string> = { interest_pct: "interest", margin_pct: "margin", margin_rate_pct: "margin" };

const GROUPS: [string, [TradeSide, TradeSide]][] = [["Long trades", ["buy", "sell"]], ["Short trades", ["short", "cover"]]];
/** AmiBroker Analysis settings › Trades, placed as AmiBroker: Scenario, then Long trades and Short trades with price and delay, entry side left and
 *  exit side right. Sides that do not apply stay in place, greyed, the reason in the tooltip; the lab's own fill options follow in Strategy Vault extras. */
export function TradesTab({ spec, catalogue, onChange }: { spec: Spec; catalogue: Catalogue; onChange(spec: Spec): void }) {
  const ex = spec.execution ?? {}, custom = usesTradePrices(ex), keys = tradeKeys(spec), dir = directionOf(spec);
  // a scenario shows its fills as the equivalent prices and delays
  const shown = custom ? ex : toTradePrices(spec).execution ?? {};
  // a long-only scenario has no short keys: short and cover show the scenario's entry and exit, as AmiBroker shows one scenario for both sides
  const twin = (k: TradeSide): TradeSide => (custom ? k : k === "short" ? "buy" : k === "cover" ? "sell" : k);
  const set = (k: TradeSide, patch: { price?: TradePrice; delay?: number }) => onChange(withTradeKeys(setExecution(spec, {
    prices: { ...ex.prices, ...(patch.price ? { [k]: patch.price } : {}) },
    delays: { ...ex.delays, ...(patch.delay !== undefined ? { [k]: patch.delay } : {}) },
  })));
  const groupWhy = (title: string) => portfolioWhy(spec, catalogue, "prices") ?? portfolioWhy(spec, catalogue, "delays")
    ?? (title === "Short trades" && dir === "long" ? "This strategy takes long trades only."
    : title === "Long trades" && dir === "short" ? "This strategy takes short trades only."
    : !custom ? "Set by the scenario; choose Custom (consult the manual) to edit." : null);
  // the settings this portfolio engine refuses, still saved on the strategy: named, with one button to remove them
  const refused: (keyof Execution)[] = spec.portfolio ? PORTFOLIO_KEYS.filter(([k, cap]) => ex[k] !== undefined && !accepts(catalogue, cap)).map(([k]) => k) : [];
  const limits = Object.entries(ex.limits ?? {}).filter(([k]) => !PORTFOLIO_LIMITS.includes(k) && !accepts(catalogue, LIMIT_KEYS[k] ?? ""));
  const stray = !!spec.portfolio && (refused.length > 0 || limits.length > 0);
  const kept: PositionLimits | undefined = (() => { const l = Object.fromEntries(Object.entries(ex.limits ?? {}).filter(([k]) => !limits.some(([x]) => x === k))); return Object.keys(l).length ? l : undefined; })();
  return <div className="ab-tab lab-trades-tab" data-lab-trades-tab>
    <ScenarioPreset spec={spec} catalogue={catalogue} onChange={onChange} />
    {/* the lab's own fill options (no AmiBroker equivalent): first under the Scenario, as they are the fills a scenario run uses (critique 09-12-2026) */}
    <Group title="Strategy Vault extras" className="ab-extras" data-lab-sv-extras="trades">
      <ExecutionPanel spec={spec} catalogue={catalogue} onChange={onChange} part="fills" />
      {stray && <p className="rnote" role="note" data-lab-portfolio-stray>
        Saved settings the portfolio engine does not take: {[...refused, ...limits.map(([k]) => k)].join(", ")}.{" "}
        <button type="button" className="dbtn sm" onClick={() => onChange(setExecution(spec, { ...Object.fromEntries(refused.map((k) => [k, undefined])), limits: kept }))}>Remove them</button>
      </p>}
    </Group>
    <div className="ab-trade-prices" data-lab-trade-prices={custom ? "custom" : "preset"}>
      {GROUPS.map(([title, sides]) => {
        const why = groupWhy(title), off = !!why;
        const cell = (k: TradeSide, what: "price" | "delay") => {
          // a limit or stop entry fills at its order level, not at a trade price
          const rowWhy = !off && !keys.includes(k) ? "Enters by a limit or stop order, which fills at its own level." : undefined;
          return <Row label={`${SIDE_LABEL[k]} ${what}:`} title={rowWhy}>{what === "price"
            ? <select aria-label={`${SIDE_LABEL[k]} price`} disabled={!!rowWhy} value={shown.prices?.[k] ?? shown.prices?.[twin(k)] ?? "open"} onChange={(e) => set(k, { price: e.target.value as TradePrice })}>
              {PRICE_FIELDS.map(([v, label]) => <option key={v} value={v}>{label}</option>)}</select>
            : <NumField hideLabel label={`${SIDE_LABEL[k]} delay`} disabled={!!rowWhy} value={shown.delays?.[k] ?? shown.delays?.[twin(k)] ?? 1} min={0} max={MAX_TRADE_DELAY} step={1}
              onChange={(n) => n !== undefined && set(k, { delay: n })} />}</Row>;
        };
        // the portfolio engine buys and sells at Close with delay 0 or Open with delay 1 only (portfolioProblems names any other pair)
        return <Group key={title} title={title} disabled={off} tip={why ?? (spec.portfolio ? "In a portfolio: Close with delay 0, or Open with delay 1." : undefined)} data-lab-trade-group={title}>
          <div className="ab-cols">{cell(sides[0], "price")}{cell(sides[0], "delay")}{cell(sides[1], "price")}{cell(sides[1], "delay")}</div>
        </Group>;
      })}
      {custom && [...tradePriceProblems(spec), ...(spec.portfolio ? portfolioPriceProblems(ex) : [])].map((p) => <p className="rnote" role="note" key={p}>{p}</p>)}
    </div>
  </div>;
}
