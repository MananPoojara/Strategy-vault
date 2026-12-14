import { useRef, useState } from "react";
import { NumField } from "../OperandEditor";
import { changeExecution, GeneralData, MARGIN_NOTE, RiskPanel, TICK_NOTE } from "../RiskPanel";
import { FUTURES_NOTE } from "../labels";
import { Segmented } from "../ui";
import { directionOf, withDirection, type Direction, type InstrumentContext } from "../execution-model";
import { getAt, setExecution } from "../spec-model";
import type { Catalogue, ShortSide, Spec } from "../types";
import { cashWhy, Check, Group, Hint, Linked, NOT_IN_LAB, portfolioWhy, Radio, Row, Unused } from "./common";
import "./settings.css";

const BOTH_ONLY = "Only with Long and short positions.";
type Commission = "table" | "pct" | "per_order" | "per_unit";
const COMMISSIONS: [Commission, string][] = [["table", "commission table"], ["pct", "percent"], ["per_order", "$ per trade"], ["per_unit", "$ per share/contract"]];

/** AmiBroker Analysis settings › General, placed as AmiBroker: Data, Backtest, Commissions & rates (two columns each), then the lab's own options in
 *  "Strategy Vault extras". Initial equity is Backtest parameters' Initial equity (execution.capital); percent commission is its BROKERAGE
 *  (costs.commission.pct). `onDefine` opens the commission table dialog. */
export function GeneralTab({ spec, catalogue, instrument, onChange, bars = "Daily", onDefine }: { spec: Spec; catalogue: Catalogue; instrument: InstrumentContext; onChange(spec: Spec): void;
  /** The run's bar period ("Daily"): the backtest runs on the chart's bars. */ bars?: string; onDefine?(): void }) {
  const kept = useRef<ShortSide | undefined>(undefined);
  const [picked, setPicked] = useState<Commission>(); // a radio picked before its amount is typed
  if (!catalogue.execution) return null;
  const ex = spec.execution ?? {}, lim = ex.limits ?? {}, dir = directionOf(spec), both = dir === "both", port = !!spec.portfolio;
  const cash = cashWhy(spec, catalogue, instrument), not = (key: string) => portfolioWhy(spec, catalogue, key);
  const futures = (ex.instrument as { kind?: string } | undefined)?.kind === "futures";
  const change = (path: string, value: unknown) => onChange(changeExecution(spec, path, value));
  const num = (label: string, path: string, why: string | null, o: { value?: number; min?: number; max?: number; placeholder?: string; step?: number; set?(n: number | undefined): void } = {}) =>
    <NumField hideLabel label={label} value={why ? undefined : o.value ?? getAt(ex, path) as number | undefined} min={o.min ?? 0} max={o.max ?? 1e12} step={o.step ?? null} placeholder={o.placeholder ?? "0"}
      disabled={!!why} onChange={o.set ?? ((n) => change(path, n))} />;
  // the engine's values when unset (rules.rs Limits): whole lots of 1, and a buy shrunk to the cash left (Limits::none, and always in a portfolio),
  // as the team AFLs (RoundLotSize = 1, AllowPositionShrinking True) and AmiBroker's report of those runs
  const shrink = lim.shrink ?? (port || ex.limits === undefined);
  const commission = ex.costs?.commission ?? {};
  const saved = COMMISSIONS.find(([k]) => k !== "table" && commission[k as Exclude<Commission, "table">] !== undefined)?.[0] ?? "table";
  const mode = saved === "table" ? picked ?? "table" : saved, amount = mode === "table" ? undefined : commission[mode];
  const pick = (m: Commission) => {
    setPicked(m);
    if (m === "table") change("costs.commission", undefined);
    else if (amount !== undefined) change("costs.commission", { [m]: amount }); // one amount, as AmiBroker: it moves to the chosen kind
  };
  const rates = cash ?? not("interest"), margin = cash ?? not("margin"), tick = not("tick_size");
  return <div className="ab-tab" data-lab-general-tab>
    <Group title="Data">
      <div className="ab-cols">
        <Row label="Periodicity:" title="The backtest runs on the chart's bars (Backtest bars on Build strategy)."><select aria-label="Periodicity" value={bars} disabled><option>{bars}</option></select></Row>
      </div>
      <GeneralData spec={spec} instrument={instrument} onChange={onChange} tick={false} why={not("pad_align")} />
    </Group>
    <Group title="Backtest" data-lab-general-limits>
      <div className="ab-cols">
        {/* one box per value: Initial equity is edited in Backtest parameters, shown here in AmiBroker's place */}
        {cash ? <Row label="Initial equity:" title={cash}>{num("Initial equity", "capital", cash)}</Row>
          : <Linked label="Initial equity" value={ex.capital?.toLocaleString("en-IN") ?? "—"} target="Initial equity" where="Backtest parameters" />}
        <Check label="Allow position size shrinking" checked={!cash && shrink} disabled={!!cash} onChange={(on) => change("limits.shrink", on)}
          title={cash ?? "AmiBroker's dialog default is unticked. Unset, this engine shrinks a buy to the cash left, as the team AFLs (AllowPositionShrinking on)."} />
        <Row label="Positions:" title={port ? "A portfolio trades long only." : "The same choice as Positions on the Entry rules card."}>
          <select aria-label="Positions" value={dir} onChange={(e) => { if (spec.short_side) kept.current = spec.short_side; onChange(withDirection(spec, e.target.value as Direction, kept.current, catalogue)); }}>
            <option value="long">Long</option>
            <option value="short" disabled={port}>Short</option>
            <option value="both" disabled={port || !catalogue.execution.direction.includes("both")}>Long and short</option>
          </select></Row>
        <Check label="Allow same bar exit / entry signal" checked={ex.allow_same_bar_exit ?? true}
          title={not("allow_same_bar_exit") ?? "Ticked (default): an exit and a new entry may fill on one bar, except a close fill or a limit/stop order after a stop or close exit inside that bar. Unticked: no entry fills on a bar where a position closed, and no position exits on its entry bar."}
          onChange={not("allow_same_bar_exit") ? undefined : (on) => onChange(setExecution(spec, { allow_same_bar_exit: on ? undefined : false }))} />
        <Row label="Min. shares:" title={cash ?? "AmiBroker's default 1; the engine never buys part of a share, so 0 and 1 work the same."}>{num("Min. shares", "limits.min_shares", cash, { value: lim.min_shares ?? 1, max: 1e9 })}</Row>
        {/* AmiBroker's ReverseSignalForcesExit: off = an opposite entry signal is ignored while a position is open */}
        <Check label="Reverse entry signal forces exit" checked={(ex.opposite ?? "reverse") !== "ignore"} title={!both && BOTH_ONLY}
          onChange={both ? (on) => onChange(setExecution(spec, { opposite: on ? undefined : "ignore" })) : undefined} />
        <Row label="Min. pos. value:" title={cash}>{num("Min. pos. value", "limits.min_value", cash)}</Row>
        <Check label="Futures mode" checked={futures} title={futures ? FUTURES_NOTE : "Futures runs need contract data, which is not admitted yet."} />
        <Row label={<>Max. pos. value<Hint>(zero means no maximum)</Hint></>} title={cash}>{num("Max. pos. value", "limits.max_value", cash)}</Row>
        {/* the engine takes whole lots (1 and up): 0 or 1 leaves the field unset */}
        <Row label={<>Round lot size<Hint>(zero means allow fractional # of shares)</Hint></>} title={cash ?? "AmiBroker's dialog default is 0 (fractional shares). This engine trades whole lots: unset means 1, as the team AFLs (RoundLotSize = 1)."}>
          {num("Round lot size", "limits.round_lot", cash, { value: lim.round_lot ?? 1, min: 1, max: 1e9, step: 1, set: (n) => change("limits.round_lot", n !== undefined && n > 1 ? n : undefined) })}</Row>
        <Row label={<>Tick size<Hint>(zero means no minimum change)</Hint></>} title={tick ?? (futures ? "Futures use the contract tick." : ex.tick_size ? TICK_NOTE : undefined)}>
          <NumField hideLabel label="Tick size" value={futures || tick ? undefined : ex.tick_size} min={0} max={1e6} placeholder={futures ? "contract" : "0"} disabled={futures || !!tick}
            onChange={(n) => change("tick_size", n || undefined)} /></Row>
      </div>
    </Group>
    <Group title="Commissions & rates" data-lab-commissions>
      <div className="ab-cols ab-top">
        <div className="ab-stack" role="radiogroup" aria-label="Commissions" title={cash ?? undefined}>
          {COMMISSIONS.map(([k, label]) => <div className="ab-f" key={k}>
            <Radio name="ab-commission" label={label} checked={!cash && mode === k} disabled={!!cash} onPick={() => pick(k)} />
            {k === "table" && <button type="button" className="dbtn sm" disabled={!!cash} aria-haspopup="dialog" onClick={onDefine}>Define...</button>}
            {k === "per_order" && <NumField hideLabel label="Commission amount" value={amount} min={0} max={1e9} placeholder="0" disabled={!!cash || mode === "table"}
              onChange={(n) => mode !== "table" && change(`costs.commission.${mode}`, n)} />}
          </div>)}
        </div>
        <div className="ab-stack">
          <Row label="Fixed annual interest [%]:" title={rates}>{num("Fixed annual interest [%]", "limits.interest_pct", rates, { max: 100 })}</Row>
          <Row label="Margin rate [%]:" title={margin}>{num("Margin rate [%]", "limits.margin_rate_pct", margin, { max: 100 })}</Row>
          <Row label={<>Account margin<Hint>(100 means no margin account)</Hint></>} title={margin}>{num("Account margin", "limits.margin_pct", margin, { min: 1, max: 100, placeholder: "100" })}</Row>
        </div>
      </div>
    </Group>
    {/* the lab's own options, below every AmiBroker group (owner, 09-12-2026 Q13) */}
    <Group title="Strategy Vault extras" className="ab-extras" data-lab-sv-extras="general">
      <Check label="Re-enter on the exit bar" checked={ex.reenter_on_exit_bar === true}
        title={not("reenter_on_exit_bar") ?? "As an AFL bar loop that runs its sell block before its buy block: a trade that closes on a bar may be followed by a new buy on that same bar. Off: no new entry on a bar a position closed."}
        onChange={not("reenter_on_exit_bar") ? undefined : (on) => onChange(setExecution(spec, { reenter_on_exit_bar: on ? true : undefined }))} />
      {both && <Row label="When the other side signals:"><Segmented label="When the other side signals" value={ex.opposite ?? "reverse"}
        options={[{ value: "reverse", label: "Reverse" }, { value: "exit", label: "Exit only" }, { value: "ignore", label: "Ignore" }]}
        onChange={(o) => onChange(setExecution(spec, { opposite: o === "reverse" ? undefined : o }))} /></Row>}
      <RiskPanel spec={spec} catalogue={catalogue} instrument={instrument} onChange={onChange} />
      {!!ex.tick_size && !tick && <p className="cap" data-lab-tick-note>{TICK_NOTE}</p>}
      {lim.margin_pct !== undefined && lim.margin_pct < 100 && !margin && <p className="cap" data-lab-margin-note>{MARGIN_NOTE}</p>}
    </Group>
    {/* one fold per tab, at its foot (UX pass 09-12-2026): AmiBroker's options the lab never uses, in AmiBroker's order; the Portfolio tab's went here when it was removed */}
    <Unused>
        <Check label="Use QuickAFL" checked={false} title={`${NOT_IN_LAB}: the lab always computes every bar.`} />
        <Check label="Add artificial future bar (allows to see tomorrow's trade picks)" checked={false} title={`${NOT_IN_LAB}: today's signals are on the Screener.`} />
        <Check label="Enable custom backtest procedure" checked={false} title={`${NOT_IN_LAB}: the backtest procedure is the lab's own.`} />
        <div className="ab-f ab-path" title={`${NOT_IN_LAB}: the backtest procedure is the lab's own.`}><span className="ab-l">Custom backtest procedure path</span>
          <input type="text" aria-label="Custom backtest procedure path" value="" disabled readOnly /><button type="button" className="dbtn sm" disabled>Pick…</button></div>
        <div className="ab-f" title={`${NOT_IN_LAB}: interest is a fixed rate.`}><span className="ab-l">Dynamic interest symbol</span><input type="text" aria-label="Dynamic interest symbol" value="" disabled readOnly /></div>
    </Unused>
  </div>;
}
