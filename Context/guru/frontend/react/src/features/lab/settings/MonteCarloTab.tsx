import type { ReactNode } from "react";
import { modeOf } from "../execution-model";
import { MAX_RUNS } from "../monte-carlo";
import { MAX_BROOM } from "../MonteCarlo";
import type { Spec } from "../types";
import { setMc, useRunPrefs, type McPrefs } from "./run-prefs";
import { CASH_ONLY, Check, Group, Radio, Row } from "./common";

/** AmiBroker Analysis settings › Monte Carlo, placed as AmiBroker: the options the Monte Carlo panel (Results › Stats & equity) uses on a run's
 *  closed trades. `mc` / `onMc`: the panel's draft (Advance applies it on OK); without them the shared store, live. */
export function MonteCarloTab({ spec, mc: draft, onMc }: { spec: Spec; mc?: McPrefs; onMc?(patch: Partial<McPrefs>): void }) {
  const stored = useRunPrefs().mc, mc = draft ?? stored, put = onMc ?? setMc;
  const off = !mc.enabled, money = modeOf(spec) === "money", bars = mc.source === "equity";
  const runs = Number(mc.runs), badRuns = !Number.isInteger(runs) || runs < 1 || runs > MAX_RUNS;
  const check = (k: "enabled" | "curves" | "logFinal" | "negativeDd" | "logDd", label: string) =>
    <Check label={label} checked={mc[k]} onChange={k !== "enabled" && off ? undefined : (on) => put({ [k]: on } as Partial<McPrefs>)} />;
  const text = (k: "runs" | "shares" | "value" | "percent" | "broom", label: string, disabled: boolean, max?: number) =>
    <input type="number" aria-label={label} min={0} max={max} step={k === "runs" || k === "broom" ? 1 : "any"} value={mc[k]} disabled={disabled} onChange={(e) => put({ [k]: e.target.value } as Partial<McPrefs>)} />;
  // money-only sizes stay in place, greyed with the reason, in % returns mode; AmiBroker greys position sizing when it resamples equity changes
  const sizing = (v: McPrefs["sizing"], label: string, amount?: ReactNode) => {
    const why = (v === "shares" || v === "value") && !money ? CASH_ONLY : null;
    return <div className="ab-f" key={v} title={why ?? undefined}><Radio name="lab-mc-sizing" label={label} checked={mc.sizing === v} disabled={off || bars || !!why} onPick={() => put({ sizing: v })} />{amount}</div>;
  };
  const cash = off || bars || !money;
  // AmiBroker's one Monte Carlo page in three groups (simulation, position sizing, charts) so it reads in columns, not one long indented list
  return <div className="ab-tab lab-mc-tab" data-lab-mc-tab>
    <Group title="Simulation">
      {check("enabled", "Enable Monte Carlo simulation")}
      {off && <p className="ab-why" data-lab-mc-off><span>Monte Carlo is off: the panel under Results › Stats &amp; equity will not run until this is ticked.</span></p>}
      <Row label="Number of runs:" title={badRuns && !off ? `Runs must be a whole number from 1 to ${MAX_RUNS}.` : undefined}>{text("runs", "Number of runs", off, MAX_RUNS)}
        {badRuns && !off && <span className="rnote">Runs must be a whole number from 1 to {MAX_RUNS}.</span>}</Row>
      <Radio name="lab-mc-source" label="Simulate using portfolio equity changes" checked={bars} disabled={off} onPick={() => put({ source: "equity" })} />
      <Radio name="lab-mc-source" label="Simulate using trade list" checked={!bars} disabled={off} onPick={() => put({ source: "trades" })} />
    </Group>
    <Group title="Position sizing" data-lab-mc-sizing>
      <div className="ab-stack ab-mc-sizing">
        {sizing("none", "Don't change")}
        {sizing("shares", "Fixed size", <span className="ab-amount">{text("shares", "Shares per trade", cash)}<span className="ab-hint">shares/contracts</span></span>)}
        {sizing("value", "Constant Value", text("value", "Value per trade", cash))}
        {sizing("fraction", "Percent of Equity", text("percent", "Percent of equity", off || bars))}
      </div>
    </Group>
    <Group title="Charts" data-lab-mc-curves>
      {check("curves", "Enable MC Equity curves (Min/Max/Avg)")}
      <div className="ab-stack ab-indent" title={!mc.curves && !off ? "Tick Enable MC Equity curves to draw them" : undefined}>
        <Radio name="lab-mc-scale" label="Show Absolute values in linear scale" checked={mc.scale === "linear"} disabled={off || !mc.curves} onPick={() => put({ scale: "linear" })} />
        <Radio name="lab-mc-scale" label="Show Absolute values in logarithmic scale" checked={mc.scale === "log"} disabled={off || !mc.curves} onPick={() => put({ scale: "log" })} />
        <Radio name="lab-mc-scale" label="Show Percent change" checked={mc.scale === "percent"} disabled={off || !mc.curves} onPick={() => put({ scale: "percent" })} />
        <Row label="Straw broom chart plots:" title={`Single runs drawn over the curves; 0 = none, at most ${MAX_BROOM}.`}>{text("broom", "Straw broom chart plots", off || !mc.curves, MAX_BROOM)}</Row>
      </div>
      {check("logFinal", "Use logarithmic scale for Final equity")}
      {check("logDd", "Use logarithmic scale for $ Drawdown")}
      {check("negativeDd", "Use negative numbers for Drawdown (reverse Drawdown CDF)")}
    </Group>
  </div>;
}
