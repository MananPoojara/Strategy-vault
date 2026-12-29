import {useEffect, useId, useRef, useState, type ReactNode} from "react";
import {createPortal} from "react-dom";
import {sourceAccountCopy,type SourceAccountView} from "../services/source-account";
import type {ReturnDisplayMode} from "../services/return-display";
import {PRISTINE_CLOSED_BASIS} from '../services/pristine-presenter';
import {UNIT_CLOSED_BASIS} from '../services/unit-exposure-presenter';
import {paramText, paramView} from "../services/param-labels";
import "./StrategySettings.css";

export interface StrategyParameter {key: string; label: string; def: number; min?: number; max?: number; step?: number; value: number}
/** Built by the runtime from the parameter schema, the selection and the run result. */
export interface StrategySettingsModel {
  params: StrategyParameter[];
  assumptions: [string, string][];
  /** Set when the reviewed configuration is fixed (source account / unit exposure): values are shown read-only. */
  fixedNote?: string;
  /** Money, costs and trade filters of this run (absent for a reviewed fixed account). */
  backtest?: BacktestSettings | null;
}
export interface BacktestSettings {
  currency: string; equity: number; sizeMode: ReturnDisplayMode; sizePct: number; alloc: number;
  /** % per side */ brokerage: number; /** % per trade, both sides together */ slippage: number; /** % per 30 days held */ rollLong: number; rollShort: number; deadStock: boolean; penny: number;
  maxPositions: number; basket: boolean; fixedPositions?: boolean;
}
type Draft = Record<"equity" | "sizeMode" | "sizePct" | "alloc" | "maxPos" | "brokerage" | "slippage" | "rollLong" | "rollShort" | "deadStock" | "penny", string>;
const draftOf = (b: BacktestSettings): Draft => ({equity: String(b.equity), sizeMode: b.sizeMode, sizePct: String(b.sizePct), alloc: String(b.alloc), maxPos: String(b.maxPositions),
  brokerage: String(b.brokerage), slippage: String(b.slippage), rollLong: String(b.rollLong), rollShort: String(b.rollShort), deadStock: b.deadStock ? "1" : "0", penny: String(b.penny)});
/** The desk's own rates, as on Signals (user 24 Dec 2026). */
const DEFAULT_COSTS = {slippage: "0.3", rollLong: "1", rollShort: "0.5"};
const BOOK_DRAFT = (b: BacktestSettings): Draft => ({...draftOf(b), sizeMode: "fixed", sizePct: "100", alloc: String(b.equity), brokerage: "0", ...DEFAULT_COSTS, deadStock: "0", penny: "0"});
const num = (raw: string, lo: number, hi: number, open = false) => raw.trim() !== "" && Number.isFinite(+raw) && (open ? +raw > lo : +raw >= lo) && +raw <= hi;
/** The first problem in a draft, by field; empty when every value can be run. */
export function draftErrors(d: Draft): Partial<Record<keyof Draft, string>> {
  const e: Partial<Record<keyof Draft, string>> = {};
  if (!num(d.equity, 0, 1e12, true)) e.equity = "Enter an amount above 0.";
  if (d.sizeMode === "compound" && !num(d.sizePct, 0, 100, true)) e.sizePct = "Enter a percentage above 0 and at most 100.";
  if (d.sizeMode === "fixed" && !num(d.alloc, 0, 1e12, true)) e.alloc = "Enter an amount above 0.";
  else if (d.sizeMode === "fixed" && !e.equity && +d.alloc > +d.equity) e.alloc = "At most the initial equity (no borrowing).";
  if (!num(d.brokerage, 0, 5)) e.brokerage = "Enter 0 to 5%.";
  if (!num(d.slippage, 0, 10)) e.slippage = "Enter 0 to 10%.";
  for (const k of ["rollLong", "rollShort"] as const) if (!num(d[k], 0, 50)) e[k] = "Enter 0 to 50%.";
  if (!num(d.penny, 0, 1e6)) e.penny = "Enter a price of 0 or more.";
  if (!num(d.maxPos, 1, 100) || !Number.isInteger(+d.maxPos)) e.maxPos = "Enter a whole number from 1 to 100.";
  return e;
}
/** URL-state keys of a draft. Brokerage is stored as the engine's fee in bps per side; open positions apply to basket runs only.
 * The page's Slippage and Rollover buttons start off: an amount typed here (changed from `was`, not the default) switches its button on. */
export function draftPatch(d: Draft, basket = false, was: Draft = d): Record<string, string> {
  const typed = (k: keyof typeof DEFAULT_COSTS) => +d[k] > 0 && +d[k] !== +was[k] && +d[k] !== +DEFAULT_COSTS[k];
  return {...(typed("slippage") ? {slip_on: "1"} : {}), ...(typed("rollLong") || typed("rollShort") ? {roll_on: "1"} : {}),
    ...(basket ? {max_positions: String(+d.maxPos), position_choice: ["10", "20"].includes(String(+d.maxPos)) ? String(+d.maxPos) : "custom"} : {}), report_mode: d.sizeMode, equity: String(+d.equity), size_pct: String(+d.sizePct), alloc: String(+d.alloc),
    cost: String(+(+d.brokerage * 100).toFixed(6)), slip: String(+d.slippage), roll_long: String(+d.rollLong), roll_short: String(+d.rollShort), dead_stock: d.deadStock, penny: String(+d.penny)};
}
const RERUN: (keyof Draft)[] = ["maxPos", "brokerage", "slippage", "rollLong", "rollShort", "deadStock", "penny"];
const valid = (p: StrategyParameter, raw: string) => raw.trim() !== "" && Number.isFinite(+raw)
  && (p.min === undefined || +raw >= p.min) && (p.max === undefined || +raw <= p.max);
/** Same encoding as the optimizer's Apply: every key when any differs from the book, empty for the book rule. */
export function encodeSettings(params: StrategyParameter[], values: Record<string, number>) {
  return params.some(p => values[p.key] !== p.def) ? params.map(p => `${p.key}:${values[p.key]}`).join(",") : "";
}

export function StrategySettings({mode = "fixed", onApply, disabledReason, sourceAccount = false, unitExposure = false, pristine = false, settings: fullSettings, hideParameters = false}: {
  mode?: ReturnDisplayMode;
  /** Hide the parameter list (none of the current callers do). */
  hideParameters?: boolean;
  /** `params` is passed only when the strategy settings changed (the encoded S.p); `patch` carries the backtest settings. */
  onApply: (mode: ReturnDisplayMode, params?: string, patch?: Record<string, string>) => void;
  settings?: StrategySettingsModel | null;
  /** Portfolio reports have their own chronological accounting; they must not
   * multiply the returns of overlapping positions in closing order. */
  disabledReason?: string;
  sourceAccount?: boolean | SourceAccountView;
  unitExposure?: boolean;
  /** Pristine reads its own audited closed fields, not the index adapter. */
  pristine?: boolean;
}) {
  const settings = fullSettings && hideParameters ? {...fullSettings, params: []} : fullSettings;
  const [open, setOpen] = useState(false);
  const [draft, setDraft] = useState<ReturnDisplayMode>(mode);
  const params = settings?.params || [];
  const current = () => Object.fromEntries(params.map(p => [p.key, String(p.value)]));
  const [values, setValues] = useState<Record<string, string>>(current);
  const editable = !settings?.fixedNote;
  const invalid = params.some(p => !valid(p, values[p.key] ?? ""));
  const encoded = invalid ? null : encodeSettings(params, Object.fromEntries(params.map(p => [p.key, +values[p.key]])));
  const paramsChanged = encoded !== null && encoded !== encodeSettings(params, Object.fromEntries(params.map(p => [p.key, p.value])));
  const bt = settings?.backtest || null;
  const [draftBt, setDraftBt] = useState<Draft | null>(bt && draftOf(bt));
  const errors = draftBt ? draftErrors(draftBt) : {};
  const btChanged = Boolean(bt && draftBt && (Object.keys(draftBt) as (keyof Draft)[]).some(k => draftBt[k] !== draftOf(bt)[k]));
  const rerun = Boolean(bt && draftBt && RERUN.some(k => +draftBt[k] !== +draftOf(bt)[k]));
  const trigger = useRef<HTMLButtonElement>(null);
  const panel = useRef<HTMLDivElement>(null);
  const id = useId();
  const close = () => setOpen(false);

  useEffect(() => {
    if (!open) return;
    const initial = panel.current?.querySelector<HTMLElement>("input:checked:not(:disabled)")
      || panel.current?.querySelector<HTMLElement>("button:not([disabled])");
    initial?.focus();
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        event.preventDefault(); event.stopPropagation(); setOpen(false);
        return;
      }
      if (event.key !== "Tab" || !panel.current) return;
      const controls = [...panel.current.querySelectorAll<HTMLElement>(
        "button, input, select, [tabindex='0']",
      )].filter(control => !control.matches(":disabled"));
      const first = controls[0], last = controls.at(-1);
      if (!first || !last) return;
      if (!panel.current.contains(document.activeElement)
        || (event.shiftKey && document.activeElement === first)
        || (!event.shiftKey && document.activeElement === last)) {
        event.preventDefault(); (event.shiftKey ? last : first).focus();
      }
    };
    document.addEventListener("keydown", onKeyDown, true);
    return () => {
      document.removeEventListener("keydown", onKeyDown, true);
      if (trigger.current?.isConnected) trigger.current.focus();
    };
  }, [open]);

  return <>
    <button ref={trigger} type="button" className="strategy-settings-trigger"
      aria-label="Backtest settings" title="Backtest settings" aria-haspopup="dialog"
      aria-expanded={open} aria-controls={open ? `${id}-dialog` : undefined}
      onClick={() => {setDraft(mode); setValues(current()); setDraftBt(bt && draftOf(bt)); setOpen(true);}}>
      <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor"
        strokeWidth="1.75" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
        <path d="M21 4h-7M10 4H3M21 12h-9M8 12H3M21 20h-5M12 20H3M14 2v4M8 10v4M16 18v4" />
      </svg>
    </button>
    {open && createPortal(
      <div className="strategy-settings-backdrop" data-strategy-settings-backdrop
        onClick={event => {if (event.target === event.currentTarget) {event.stopPropagation(); close();}}}>
        <div ref={panel} id={`${id}-dialog`} className="strategy-settings-dialog"
          role="dialog" aria-modal="true" aria-labelledby={`${id}-title`}
          aria-describedby={`${id}-description`} tabIndex={-1}>
          <header className="strategy-settings-heading">
            <h2 id={`${id}-title`}>Backtest settings</h2>
            <button type="button" className="strategy-settings-close" aria-label="Close backtest settings" onClick={close}>
              <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor"
                strokeWidth="1.75" strokeLinecap="round" aria-hidden="true"><path d="m6 6 12 12M18 6 6 18" /></svg>
            </button>
          </header>
          <p id={`${id}-description`} className="strategy-settings-intro">{bt ? "Account settings only change Net P&L. The rest runs the backtest again." : settings && !hideParameters ? "The settings and assumptions this backtest used. Change a setting and Apply to re-run it on the same instrument and period." : settings ? "How this backtest calculates Net Profit, and the assumptions it used." : "Choose how closed-trade returns are displayed."}</p>
          {settings && !hideParameters && !bt && <section className="strategy-settings-group" data-settings-group="parameters" aria-labelledby={`${id}-params`}>
            <h3 id={`${id}-params`} className="strategy-settings-legend">Strategy settings used in this backtest</h3>
            {params.length ? <>
              <table className="strategy-settings-params">
                <thead><tr><th scope="col">Setting</th><th scope="col">Book default</th><th scope="col">Used</th></tr></thead>
                <tbody>{params.map(p => {
                  const raw = values[p.key] ?? "", ok = valid(p, raw), changed = ok && +raw !== p.def;
                  return <tr key={p.key} data-param={p.key} className={changed ? "changed" : undefined}>
                    <th scope="row"><label htmlFor={`${id}-p-${p.key}`}>{p.label}</label>
                      {changed && <span className="strategy-settings-marker" data-not-default>Not the book default</span>}
                      {!ok && <span className="strategy-settings-marker invalid" role="alert">Enter a number{p.min !== undefined && p.max !== undefined ? ` from ${p.min} to ${p.max}` : ""}</span>}</th>
                    <td className="n">{p.def}</td>
                    <td className="n"><input id={`${id}-p-${p.key}`} type="number" value={raw} readOnly={!editable}
                      min={p.min} max={p.max} step={p.step || "any"} aria-invalid={!ok || undefined}
                      onChange={event => setValues(v => ({...v, [p.key]: event.target.value}))} /></td>
                  </tr>;
                })}</tbody>
              </table>
              {settings.fixedNote ? <p className="strategy-settings-note">{settings.fixedNote}</p>
                : <button type="button" className="strategy-settings-reset" onClick={() => setValues(Object.fromEntries(params.map(p => [p.key, String(p.def)])))}>Reset to book defaults</button>}
            </> : <p className="strategy-settings-note">This rule has no adjustable settings; it runs exactly as written in the book.</p>}
          </section>}
          {bt && draftBt ? <BacktestForm id={id} bt={bt} draft={draftBt} errors={errors} set={(k, v) => setDraftBt(d => d && {...d, [k]: v})} paramRows={hideParameters ? null : <>
            {!params.length && <p className="bt-locked">This rule has no adjustable settings; it runs exactly as written in the book.</p>}
            {params.map(p => {
              const raw = values[p.key] ?? "", ok = valid(p, raw), changed = ok && +raw !== p.def;
              const {name, choices} = paramView(p), long = choices && choices.reduce((n, c) => n + c.text.length, 0) > 34, set = (v: string) => setValues(x => ({...x, [p.key]: v}));
              return <div key={p.key} data-param={p.key} className={`bt-row${ok ? "" : " bad"}${changed ? " changed" : ""}`} title={name === p.label ? undefined : p.label}>
                <label id={`${id}-l-${p.key}`} htmlFor={choices && !long ? undefined : `${id}-p-${p.key}`}>{name}</label>
                {choices && long ? <select id={`${id}-p-${p.key}`} value={raw} onChange={event => set(event.target.value)}>{choices.map(c => <option key={c.value} value={c.value}>{c.text}</option>)}</select>
                : choices ? <span className="bt-seg" role="group" aria-labelledby={`${id}-l-${p.key}`}>{choices.map(c => <button key={c.value} type="button" aria-pressed={+raw === c.value} onClick={() => set(String(c.value))}>{c.text}</button>)}</span>
                : <span className="bt-input"><input id={`${id}-p-${p.key}`} type="number" value={raw} min={p.min} max={p.max} step={p.step || "any"}
                  aria-invalid={!ok || undefined} onChange={event => set(event.target.value)} /></span>}
                <small>{!ok ? <span role="alert">Enter a number{p.min !== undefined && p.max !== undefined ? ` from ${p.min} to ${p.max}` : ""}</span>
                  : changed ? <><b>Changed</b> · book default {paramText(p, p.def)}</> : `Book default ${paramText(p, p.def)}`}</small>
              </div>;
            })}
            </>} /> : <>
          <fieldset className="strategy-settings-group" data-settings-group="return-display" disabled={Boolean(disabledReason)}>
            <legend>{pristine ? 'Closed Pristine-return display' : unitExposure ? 'Closed unit-return display' : sourceAccount ? "Closed weighted-return display" : "Net Profit calculation"}</legend>
            <label className={`strategy-settings-option ${draft === "fixed" ? "selected" : ""}`}>
              <input type="radio" name={`${id}-return-mode`} value="fixed" checked={draft === "fixed"} onChange={() => setDraft("fixed")} />
              <span><strong>{pristine || unitExposure || sourceAccount ? "Closed return sum" : "Fixed quantity"}</strong><small>{pristine
                ? 'Use the Pristine engine’s audited closed-return sum; no funded quantity is assumed.' : unitExposure
                ? 'Add audited closed net fractions; no funded share quantity is assumed.' : sourceAccount
                ? "Add accepted closed net fractions of each actual entry equity."
                : "Additive trade-return view. No share quantity supplied."}</small></span>
            </label>
            <label className={`strategy-settings-option ${draft === "compound" ? "selected" : ""}`}>
              <input type="radio" name={`${id}-return-mode`} value="compound" checked={draft === "compound"} onChange={() => setDraft("compound")} />
              <span><strong>{pristine || unitExposure ? 'Compounded closed model' : sourceAccount ? "Hypothetical closed compounding" : "Compounding"}</strong><small>{pristine
                ? 'Use the Pristine engine’s audited closed-compound return; terminal-open marks stay excluded.' : unitExposure
                ? 'Use engine equity at the last closed exit; terminal-open marks stay excluded.' : sourceAccount
                ? "Multiply accepted closed weighted-return factors; this does not resize positions."
                : "Multiply each closed trade’s net return factor."}</small></span>
            </label>
          </fieldset>
          <p className="strategy-settings-note">{disabledReason || (pristine ? PRISTINE_CLOSED_BASIS : unitExposure ? UNIT_CLOSED_BASIS : sourceAccount
            ? sourceAccountCopy(typeof sourceAccount === "object" ? sourceAccount : {model:"elder_protected_impulse_fractional_cash_v1"}).settingsNote
            : "Percentage report using closed trades only. Open-position marks are excluded.")}</p>
          {settings && <section className="strategy-settings-group" data-settings-group="assumptions" aria-labelledby={`${id}-assumptions`}>
            <h3 id={`${id}-assumptions`} className="strategy-settings-legend">Backtest assumptions</h3>
            <dl className="strategy-settings-assumptions">{settings.assumptions.map(([term, text]) => <div key={term}><dt>{term}</dt><dd>{text}</dd></div>)}</dl>
          </section>}
          </>}
          <footer className="strategy-settings-actions">
            {bt && draftBt && <>
              <button type="button" className="strategy-settings-link" onClick={() => {setDraftBt(BOOK_DRAFT(bt)); setValues(Object.fromEntries(params.map(p => [p.key, String(p.def)])));}}>Reset to defaults</button>
              <span className="strategy-settings-status" role="status">{Object.keys(errors).length ? "Fix the marked setting." : rerun || paramsChanged ? "Apply re-runs the backtest." : btChanged ? "Apply recalculates Net P&L." : ""}</span>
            </>}
            <button type="button" onClick={close}>Cancel</button>
            <button type="button" className="strategy-settings-apply" disabled={invalid || Object.keys(errors).length > 0 || (bt ? !btChanged && !paramsChanged : Boolean(disabledReason) && !paramsChanged)}
              onClick={() => {close(); const patch = bt && draftBt && btChanged ? draftPatch(draftBt, bt.basket && !bt.fixedPositions, draftOf(bt)) : undefined;
                if (patch) onApply(patch.report_mode as ReturnDisplayMode, paramsChanged ? encoded! : undefined, patch);
                else if (paramsChanged) onApply(draft, encoded!); else onApply(draft);}}>{bt && (rerun || paramsChanged) ? "Run backtest" : "Apply"}</button>
          </footer>
        </div>
      </div>, document.body,
    )}
  </>;
}

/** Money, costs and trade filters, one row per setting (user request 25 Nov 2026). */
function BacktestForm({id, bt, draft, errors, set, paramRows}: {id: string; bt: BacktestSettings; draft: Draft; errors: Partial<Record<keyof Draft, string>>; set: (k: keyof Draft, v: string) => void; paramRows: ReactNode}) {
  const sizing = bt.basket ? "Basket runs give each open position an equal slot of the portfolio; set how many below." : "";
  const filters = bt.basket ? "Not available for basket runs." : "";
  const row = (k: keyof Draft, label: string, help: string, control: ReactNode) => <div className={`bt-row${errors[k] ? " bad" : ""}`} data-bt={k}>
    <label htmlFor={`${id}-bt-${k}`}>{label}</label>{control}
    <small>{errors[k] ? <span role="alert">{errors[k]}</span> : help}</small></div>;
  const input = (k: keyof Draft, props: {min?: number; max?: number; step?: number | "any"; unit?: string; disabled?: boolean}) => <span className="bt-input">
    {props.unit === "cur" && <i aria-hidden="true">{bt.currency}</i>}
    <input id={`${id}-bt-${k}`} type="number" inputMode="decimal" value={draft[k]} min={props.min} max={props.max} step={props.step ?? "any"} disabled={props.disabled}
      aria-invalid={errors[k] ? true : undefined} onChange={e => set(k, e.target.value)} />
    {props.unit && props.unit !== "cur" && <i aria-hidden="true">{props.unit}</i>}</span>;
  const money = (raw: string) => Number.isFinite(+raw) && +raw > 0 ? `${bt.currency}${(+raw).toLocaleString(bt.currency === "₹" ? "en-IN" : "en-US")} · ` : "";
  return <div className="bt-form">
    <fieldset className="bt-section" disabled={Boolean(sizing)}>
      <legend>Account</legend>
      {row("equity", "Initial equity", money(draft.equity) + "what you start with", input("equity", {min: 1, unit: "cur"}))}
      {row("sizeMode", "Position size", draft.sizeMode === "compound" ? "Profits are reinvested." : "Profits are not reinvested.",
        <select id={`${id}-bt-sizeMode`} value={draft.sizeMode} onChange={e => set("sizeMode", e.target.value)}>
          <option value="compound">% of equity (compounding)</option><option value="fixed">Fixed amount per trade</option></select>)}
      {draft.sizeMode === "compound"
        ? row("sizePct", "Equity per trade", "100% puts the whole account in each trade.", input("sizePct", {min: 0.01, max: 100, unit: "%"}))
        : row("alloc", "Amount per trade", money(draft.alloc) + "up to the initial equity", input("alloc", {min: 1, unit: "cur"}))}
      {sizing && <p className="bt-locked">{sizing}</p>}
    </fieldset>
    <fieldset className="bt-section bt-costs">
      <legend>Costs</legend>
      {row("brokerage", "Brokerage", "On the traded value, at entry and exit.", input("brokerage", {min: 0, max: 5, step: 0.01, unit: "% per side"}))}
      {row("slippage", "Slippage", "Charged once per trade: half at entry, half at exit.", input("slippage", {min: 0, max: 10, step: 0.05, unit: "% per trade"}))}
      {row("rollLong", "Rollover cost, long", "Days held ÷ 30 × this rate. Spot runs only.", input("rollLong", {min: 0, max: 50, step: 0.1, unit: "% per 30 days", disabled: bt.basket}))}
      {row("rollShort", "Rollover cost, short", "Days held ÷ 30 × this rate. Also a cost.", input("rollShort", {min: 0, max: 50, step: 0.1, unit: "% per 30 days", disabled: bt.basket}))}
      <p className="bt-note">The Slippage and Rollover buttons above the tradesheet switch these amounts on and off.</p>
    </fieldset>
    <fieldset className="bt-section bt-third">
      <legend>Open positions</legend>
      {row("maxPos", "Maximum open positions", bt.fixedPositions ? "Fixed by the book: 20 long and 20 short." : bt.basket ? "Stocks held at once, each with an equal share." : "One at a time here. Run on a basket to change it.",
        input("maxPos", {min: 1, max: 100, step: 1, disabled: !bt.basket || bt.fixedPositions}))}
    </fieldset>
    <fieldset className="bt-section bt-two-thirds" disabled={Boolean(filters)}>
      <legend>Trade filters</legend>
      {row("deadStock", "Dead stock backtest", draft.deadStock === "1" ? "A trade still open at the end is sold at the last close and counted; no entry on the last bar." : "A trade still open at the end is left out of the results.",
        <select id={`${id}-bt-deadStock`} value={draft.deadStock} onChange={e => set("deadStock", e.target.value)}><option value="0">No</option><option value="1">Yes</option></select>)}
      {row("penny", "Penny stock price", "Skips a trade if the close before entry (or the entry close itself) is at or below this. 0 = off.", input("penny", {min: 0, unit: "cur"}))}
      {filters && <p className="bt-locked">{filters}</p>}
    </fieldset>
    <fieldset className="bt-section bt-params" data-settings-group="parameters">
      <legend>Parameters</legend>
      {paramRows}
    </fieldset>
  </div>;
}
