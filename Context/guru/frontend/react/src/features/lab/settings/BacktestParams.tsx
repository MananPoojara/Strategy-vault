import { useState } from "react";
import type { ReactNode } from "react";
import { NumField } from "../OperandEditor";
import { ChartPopup } from "../ChartPopup";
import { ExecutionPanel } from "../ExecutionPanel";
import { changeExecution } from "../RiskPanel";
import { modeOf, moneyBlocked, sizingKind, supportsMoney, withSizingKind, type InstrumentContext, type SizingKind } from "../execution-model";
import { getAt, setExecution } from "../spec-model";
import type { Catalogue, Spec } from "../types";
import { cashWhy, SettingGroup } from "./common";

export const NEEDS_ENGINE = "Needs the updated engine";
/** The AFL's turnover floor (Volsig; the engine's series.rs turnover_floor) as [from year, minimum] rows: a year uses the last row
 *  at or before it. execution.turnover_floor replaces it; absent means this table. */
export const AFL_TURNOVER_FLOOR: readonly [number, number][] = [[0, 30_000], [2000, 50_000], [2004, 200_000], [2005, 400_000], [2006, 600_000], [2007, 800_000],
  [2010, 1_000_000], [2011, 2_000_000], [2012, 2_500_000], [2013, 3_000_000], [2014, 3_500_000], [2015, 4_000_000], [2017, 5_000_000], [2018, 6_000_000],
  [2019, 7_000_000], [2020, 8_000_000], [2021, 9_000_000], [2022, 10_000_000]];
/** "Up to 1999", "2000–2003", "2004", "2022 on": the years a row covers, up to the next row. */
export function floorYears(rows: readonly [number, number][], i: number): string {
  const from = rows[i][0], next = rows[i + 1]?.[0];
  if (next === undefined) return i === 0 ? "Every year" : `${from} on`;
  if (i === 0) return `Up to ${next - 1}`;
  return next - 1 === from ? `${from}` : `${from}–${next - 1}`;
}
/** The AFL toggles after Penny stock price: [spec field, label, off, on, on listed first]; off = the field is absent. */
const GATES = [["turnover_filter", "Turnover filter", "No", "Yes", false], ["aux1", "Aux1", "Off", "On", true], ["aux2", "Aux2", "Off", "On", true]] as const;
/** The AFL's size Param: a percent of equity, or a number of shares for SHARE. */

/** The AFLs' "BACKTEST PARAMETER" panel, in its order and with its names, the same for an index and a stock:
 *  Initial equity, Position size per, Equity mode, the size, Equity allocation, BROKERAGE, Maximum position,
 *  Dead stock backtest, Penny stock price, Turnover filter, Aux1, Aux2; then SV's own switches and the circuits. Money follows the
 *  instrument (IndicatorsPage).
 *  `unitCosts` are the % mode's brokerage and slippage boxes; `orders` the entry limit / stop orders. */
export function BacktestParams({ spec, catalogue, instrument, onChange, unitCosts, orders }: {
  spec: Spec; catalogue: Catalogue; instrument: InstrumentContext; onChange(spec: Spec): void; unitCosts: ReactNode; orders: ReactNode;
}) {
  if (!catalogue.execution) return null;
  const ex = spec.execution ?? {}, money = modeOf(spec) === "money", caps = catalogue.execution;
  const blocked = moneyBlocked(instrument, spec) ?? (!supportsMoney(catalogue, instrument.kind) ? "Money mode is not supported by this engine yet." : null);
  const [yearsOpen, setYearsOpen] = useState(false);
  const kind = sizingKind(spec), change = (path: string, value: unknown) => onChange(changeExecution(spec, path, value));
  // AFL BKTEST (Equity|SHARE) and bktest1 (% EQUITY|FIXED EQUITY); risk % stays reachable only for a spec that already uses it
  const per = kind === "units" ? "units" : kind === "risk_pct" ? "risk_pct" : "equity", fixed = kind === "value";
  const cash = (k: SizingKind) => !money || !caps.sizing.includes(k);
  // "% of equity" at 100 is the engine's default (no sizing field); any other percent is sizing.pct_equity
  const size = kind === "full" || fixed ? 100 : getAt(ex.sizing, kind) as number | undefined;
  // a portfolio applies each gate to every member on its own bars (rules.rs portfolio_rules)
  const gate = (field: string) => !caps.entry_gates?.includes(field) ? NEEDS_ENGINE : null;
  const noVolume = instrument.hasVolume === false ? "Needs volume; this instrument has no volume in its data." : null;
  // AmiBroker's Param panel, three to a row in its order and with its words (owner, 09-12-2026 Q16/Q17); SV's own switches follow
  const limits = ex.limits ?? {}, setLimit = (key: "prev_bar_equity" | "amibroker_precision", on: boolean) => {
    const next = { ...limits, [key]: on ? true : undefined }; if (!on) delete next[key];
    onChange({ ...spec, execution: { ...ex, limits: Object.keys(next).length ? next : undefined } });
  };
  const prevWhy = spec.portfolio ? null : cashWhy(spec, catalogue, instrument);
  return <SettingGroup title="Backtest parameters">
    <div className="lab-row" data-lab-afl-params>
      <span data-lab-equity><NumField label="Initial equity" value={money ? ex.capital : undefined} min={0} max={1e12} disabled={!money}
        placeholder={money ? undefined : blocked ? "in %" : "10,00,000"} onChange={(n) => n !== undefined && change("capital", n)} /></span>
      <label className="dfield">Position size per<select aria-label="Position size per" value={per}
        onChange={(e) => onChange(withSizingKind(spec, e.target.value === "equity" ? "full" : e.target.value as SizingKind))}>
        <option value="equity">Equity</option>
        <option value="units" disabled={cash("units")}>Share</option>
        {per === "risk_pct" && <option value="risk_pct">Risk % per trade</option>}
      </select></label>
      {/* used only with Equity, as the AFL's bktest1; kept in its place, greyed, for SHARE */}
      <label className="dfield">Equity mode<select aria-label="Equity mode" value={fixed ? "value" : "full"} disabled={per !== "equity"}
        onChange={(e) => onChange(withSizingKind(spec, e.target.value as SizingKind))}>
        <option value="full">% of equity</option>
        <option value="value" disabled={cash("value")}>Fixed equity</option>
      </select></label>
      <NumField label={per === "units" ? "No. of shares" : per === "risk_pct" ? "Risk %" : "% of equity"} value={size} disabled={fixed}
        min={per === "units" ? 1 : 0} max={per === "units" ? 1e9 : 100} step={per === "units" ? 1 : null}
        onChange={(n) => n !== undefined && (per === "equity" ? onChange(changeExecution(spec, "sizing", n === 100 ? undefined : { ...ex.sizing, pct_equity: n })) : change(`sizing.${kind}`, n))} />
      {/* editable from the start: an allocation is only used as Fixed equity (AFL SIZE1 = IIf(BKTYPE==1, ALLO, SIZE)), so typing one switches to it */}
      <NumField label="Equity allocation" value={fixed ? getAt(ex.sizing, "value") as number | undefined : 100_000} min={0} max={1e12} disabled={cash("value")}
        onChange={(n) => n !== undefined && (fixed ? change("sizing.value", n) : onChange(changeExecution(withSizingKind(spec, "value"), "sizing.value", n)))} />
      {money ? <>
        <NumField label="Brokerage (%)" value={ex.costs?.commission?.pct} min={0} max={10} placeholder="0" onChange={(n) => change("costs.commission.pct", n)} />
        {/* the AFL panel has BROKERAGE only; a strategy saved with a slippage keeps its box so the cost is seen and can be cleared */}
        {!!ex.costs?.slippage?.bps && <NumField label="Slippage (bps)" value={ex.costs.slippage.bps} min={0} max={1000} placeholder="0" onChange={(n) => change("costs.slippage.bps", n)} />}
      </> : unitCosts}
      <span data-lab-max-position title={spec.portfolio ? undefined : "One instrument holds one position."}>{spec.portfolio
        ? <NumField label="Maximum position" value={spec.portfolio.max_open ?? 1} min={1} max={catalogue.portfolio?.max_open ?? 50} step={1}
            onChange={(n) => n !== undefined && onChange({ ...spec, portfolio: { ...spec.portfolio!, max_open: n } })} />
        : <NumField label="Maximum position" value={1} min={1} max={1} step={1} disabled onChange={() => {}} />}</span>
      {deadStockSelect()}
      <span title={gate("penny_price") ?? undefined}><NumField label="Penny stock price" value={ex.penny_price ?? 0} min={0} max={1e6} disabled={!!gate("penny_price")}
        onChange={(n) => change("penny_price", n ? n : undefined)} /></span>
      {GATES.map(gateSelect)}
    </div>
    {!money && blocked && <p className="cap" data-lab-money-blocked>{blocked}</p>}
    <div className="lab-row" data-lab-sv-extras>
      {/* AmiBroker's Portfolio tab option, with the sizing (user, 26-11-2026); it sizes a portfolio's entries too (portfolio.rs Book.prev_bar_equity) */}
      <label className="lab-check" title={prevWhy ?? undefined}><input type="checkbox" aria-label="Use previous bar equity for position sizing" checked={!prevWhy && limits.prev_bar_equity === true} disabled={!!prevWhy}
        onChange={(e) => setLimit("prev_bar_equity", e.target.checked)} /> Use previous bar equity for position sizing</label>
      {/* AmiBroker works out share counts and order values in single precision; ticking this makes a portfolio's quantities match it
          to the share (Ritik's RSI Parabolic portfolio, 03-12-2026). Portfolios only, on an engine that offers it. */}
      {spec.portfolio && catalogue.execution?.amibroker_precision && <label className="lab-check" title="Share counts and order values in AmiBroker's single precision (float32), so quantities match AmiBroker's to the share. Cash stays exact.">
        <input type="checkbox" aria-label="AmiBroker precision for share counts" checked={limits.amibroker_precision === true}
          onChange={(e) => setLimit("amibroker_precision", e.target.checked)} /> AmiBroker precision for share counts</label>}
    </div>
    {/* the year-wise minimums open only on request (user, 26-11-2026): the Years button beside Turnover filter */}
    {yearsOpen && ex.turnover_filter === true && <ChartPopup title="Turnover filter · year-wise minimums" wide onClose={() => setYearsOpen(false)}>
      <div className="lab-browser-heading"><h2>Turnover filter · year-wise minimums</h2><button type="button" className="dbtn sm ghost" aria-label="Close year-wise minimums" onClick={() => setYearsOpen(false)}>×</button></div>
      <TurnoverYears rows={ex.turnover_floor} onChange={(rows) => change("turnover_floor", rows)} />
    </ChartPopup>}
    <ExecutionPanel spec={spec} catalogue={catalogue} onChange={onChange} part="circuits" />
    {orders}
  </SettingGroup>;

  /** Dead stock backtest, the AFL's two choices (owner, 09-12-2026 Q19): YES sells a holding on its stock's last bar and buys none
   *  there; NO holds a delisted stock to the end of the test (a portfolio's execution.hold_delisted). A portfolio saved before with
   *  neither flag sells at the last close: that older choice is shown as itself, so its results don't change unseen. */
  function deadStockSelect() {
    const why = gate("dead_stock"), hold = !!spec.portfolio && !!caps.hold_delisted;
    const value = ex.dead_stock === true ? "yes" : hold && ex.hold_delisted !== true ? "sell" : "no";
    const pick = (v: string) => v === "sell" ? undefined : onChange(setExecution(spec, { dead_stock: v === "yes" ? true : undefined, hold_delisted: v === "no" && hold ? true : undefined }));
    return <label key="dead_stock" className="dfield" title={why ?? (value === "sell" ? "Saved before Dead stock backtest had AmiBroker's No: a delisted holding is sold at its last close. Choose No to hold it to the end, as AmiBroker." : undefined)}>
      Dead stock backtest<select aria-label="Dead stock backtest" value={value} disabled={!!why} onChange={(e) => pick(e.target.value)}>
        <option value="yes">Yes</option><option value="no">No</option>
        {value === "sell" && <option value="sell">No · sold at last close (older setting)</option>}
      </select></label>;
  }

  function gateSelect([field, label, off, on, onFirst]: typeof GATES[number]) {
    const why = gate(field) ?? (field === "turnover_filter" ? noVolume : null);
    const choices = [<option key="off" value="off">{off}</option>, <option key="on" value="on">{on}</option>];
    const select = <label key={field} className="dfield" title={why ?? undefined}>{label}<select aria-label={label} value={ex[field] === true ? "on" : "off"} disabled={!!why}
      onChange={(e) => change(field, e.target.value === "on" ? true : undefined)}>
      {onFirst ? choices.reverse() : choices}
    </select></label>;
    if (field !== "turnover_filter") return select;
    return <span key={field} className="lab-gate-with-btn">{select}
      {ex.turnover_filter === true && <button type="button" className="dbtn sm lab-turnover-btn" aria-haspopup="dialog" aria-expanded={yearsOpen} title={`Year-wise minimums (${ex.turnover_floor?.length ? "edited" : "AFL default"})`}
        onClick={() => setYearsOpen((o) => !o)}>Years{ex.turnover_floor?.length ? " ·" : ""}</button>}</span>;
  }
}

/** Turnover filter › year-wise minimums, in a popup from the Years button (user, 26-11-2026): each year band's minimum volume × close can be
 *  changed, a year added (it starts at the minimum that year had) or removed; the AFL's table is the default. */
function TurnoverYears({ rows: saved, onChange }: { rows?: [number, number][]; onChange(rows: [number, number][] | undefined): void }) {
  const rows = saved?.length ? saved : AFL_TURNOVER_FLOOR.map(([y, m]) => [y, m] as [number, number]);
  const edited = !!saved?.length;
  const [year, setYear] = useState<number | undefined>();
  // the AFL's own table again is no table at all, so a reset leaves the strategy as the AFL wrote it
  const save = (next: [number, number][]) => onChange(JSON.stringify(next) === JSON.stringify(AFL_TURNOVER_FLOOR) ? undefined : next);
  const at = (y: number) => rows.filter(([from]) => from <= y).at(-1)?.[1] ?? rows[0][1];
  const add = () => { if (year === undefined || rows.some(([from]) => from === year)) return; save([...rows, [year, at(year)] as [number, number]].sort((p, q) => p[0] - q[0])); setYear(undefined); };
  return <div className="lab-turnover-years" data-lab-turnover-years>
    <p className="cap">A buy needs volume × close above the minimum for its year · {edited ? "edited" : "AFL default"}</p>
    <ul>{rows.map(([from, min], i) => <li key={from}>
      <span>{floorYears(rows, i)}</span>
      <NumField label={`Minimum for ${floorYears(rows, i)}`} hideLabel value={min} min={0} max={1e15} step={null}
        onChange={(n) => n !== undefined && save(rows.map((r, k) => k === i ? [r[0], n] as [number, number] : r))} />
      {rows.length > 1 && <button type="button" className="lab-turnover-x" aria-label={`Remove ${floorYears(rows, i)}`} title="Remove this year"
        onClick={() => save(rows.filter((_, k) => k !== i))}>×</button>}
    </li>)}</ul>
    <div className="lab-turnover-tools">
      <NumField label="Add a year" value={year} min={1900} max={2100} step={1} placeholder="e.g. 2023" onChange={setYear} />
      <button type="button" className="dbtn sm" onClick={add} disabled={year === undefined || rows.some(([from]) => from === year)}>Add year</button>
      {edited && <button type="button" className="dbtn sm" onClick={() => onChange(undefined)}>Reset to AFL values</button>}
    </div>
  </div>;
}
