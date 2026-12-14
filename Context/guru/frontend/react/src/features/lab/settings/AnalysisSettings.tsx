import { Fragment, useEffect, useRef, useState } from "react";
import { ChartPopup } from "../ChartPopup";
import { SettingsTabs } from "../RuleBuilder";
import { nBarStop, withNBarStop } from "../AmiSettings";
import { getAt, putAt, removeAt } from "../spec-model";
import type { InstrumentContext, SidePre } from "../execution-model";
import type { Catalogue, Spec, WalkforwardOptions } from "../types";
import { readPrefs, setMc, setReport, setWf, useRunPrefs, wfBad, type McPrefs, type ReportMode } from "./run-prefs";
import { GeneralTab } from "./GeneralTab";
import { TradesTab } from "./TradesTab";
import { StopsTab } from "./StopsTab";
import { ReportTab } from "./ReportTab";
import { WalkForwardSettings } from "./WalkForwardTab";
import { MonteCarloTab } from "./MonteCarloTab";
import "./settings.css";

// AmiBroker's window less its Portfolio tab: Maximum position and previous-bar equity are Backtest parameters', the volume limit the Portfolio card's (user, 09-12-2026)
export const TABS = ["General", "Trades", "Stops", "Report", "Walk-Forward", "Monte Carlo"];
const MANUAL = "https://www.amibroker.com/guide/w_settings.html";
const HELP: Record<string, string> = {
  General: "Initial equity, positions, position limits, commissions and interest. Initial equity is the same value as Backtest parameters › Initial equity, and the percent commission is its Brokerage (%).",
  Trades: "When orders fill and at what price. A scenario sets the fills for you; Custom (consult the manual) lets you set the price and delay of each side.",
  Stops: "AmiBroker's four built-in stops. One set applies to long and short trades; Exit at stop? says where a triggered stop fills.",
  Report: "What the report shows. Result list shows is the same choice as the view a portfolio run opens on in Results.",
  "Walk-Forward": "The in-sample and out-of-sample windows of a walk-forward run (Optimize › Walk-forward). Start and Last are the test period's From and To.",
  "Monte Carlo": "How the Monte Carlo panel under Results › Stats & equity resamples a run's closed trades.",
};
/** The execution settings this panel controls (a preset file holds these, nothing else). */
const PRESET_KEYS = ["capital", "costs", "limits", "tick_size", "pad_align", "allow_same_bar_exit", "reenter_on_exit_bar", "opposite", "fill", "exit_fill", "delay_bars", "entry_on",
  "intrabar", "bars_held_from", "prices", "delays", "exit_at_stop", "activate_stops_immediately", "nbar_has_priority", "reentry", "report", "cooldown", "max_trades", "risk", "shadow"];
const PRESET_KIND = "strategy-vault-analysis-settings";
const STOPS = ["stop_loss", "target", "trailing"] as const;

type Obj = Record<string, unknown>;
const plain = (v: unknown): v is Obj => !!v && typeof v === "object" && !Array.isArray(v);
/** The leaf paths where `b` differs from `a`, through plain objects (a missing side counts as empty), each with its new value. */
export function changedLeaves(a: unknown, b: unknown, path = "", out: [string, unknown][] = []): [string, unknown][] {
  if (JSON.stringify(a) === JSON.stringify(b)) return out;
  const x = plain(a) ? a : a === undefined ? {} : null, y = plain(b) ? b : b === undefined ? {} : null;
  const keys = x && y ? [...new Set([...Object.keys(x), ...Object.keys(y)])] : [];
  if (path && (!x || !y || keys.some((k) => !/^\w+$/.test(k)))) out.push([path, b]);
  else for (const k of keys) changedLeaves(x![k], y![k], path ? `${path}.${k}` : k, out);
  return out;
}
/** The strategy with the panel's edits laid over it; objects a removal leaves empty go too (an empty execution.limits is not "no limits"). */
export function overlay(spec: Spec, edits: [string, unknown][]): Spec {
  let s = spec;
  for (const [path, v] of edits) {
    s = putAt(s, path, v);
    if (v === undefined) for (let parts = path.split("."); parts.length > 1;) {
      parts = parts.slice(0, -1);
      const node = getAt(s, parts.join("."));
      if (!plain(node) || Object.keys(node).length) break;
      s = removeAt(s, parts.join("."));
    }
  }
  return s;
}

type Prefs = { wf?: WalkforwardOptions; mc?: McPrefs; report?: ReportMode; from?: string; to?: string };

/** AmiBroker's Analysis settings window, six of its seven tabs on a strip (no Portfolio tab, user 09-12-2026), with Load · Save · OK · Cancel · Help (owner, 09-12-2026 Q11/Q12). Edits go to a
 *  draft: only the fields changed here are kept apart, every other value is read live from the strategy (so Backtest parameters' shared fields show
 *  their current value); OK applies the draft, Cancel drops it. The panel stays open after either (it is part of the page, not a window). */
export function AnalysisSettings({ spec, catalogue, instrument, onChange, period, onPeriod, bars, onDirty }: { spec: Spec; catalogue: Catalogue; instrument: InstrumentContext;
  onChange(spec: Spec): void; period: { from: string; to: string; latest?: string }; onPeriod(patch: { from?: string; to?: string }): void; bars?: string; onDirty?(dirty: boolean): void }) {
  const [edits, setEdits] = useState<[string, unknown][]>([]);
  const [prefs, setPrefs] = useState<Prefs>({});
  const [gen, setGen] = useState(0); // remounts the tabs after Cancel / Load so no field keeps a half-typed value
  const [tab, setTab] = useState(0);
  const [dialog, setDialog] = useState<"help" | "table" | null>(null);
  const [note, setNote] = useState("");
  const file = useRef<HTMLInputElement>(null);
  const stored = useRunPrefs();
  const view = overlay(spec, edits);
  const wf = prefs.wf ?? stored.wf, mc = prefs.mc ?? stored.mc, report = prefs.report ?? stored.report;
  const from = prefs.from ?? period.from, to = prefs.to ?? period.to;
  const specDirty = JSON.stringify(view) !== JSON.stringify(spec);
  const dirty = specDirty || (prefs.wf && JSON.stringify(wf) !== JSON.stringify(stored.wf)) || (prefs.mc && JSON.stringify(mc) !== JSON.stringify(stored.mc))
    || report !== stored.report || from !== period.from || to !== period.to;
  useEffect(() => { onDirty?.(!!dirty); }, [dirty]);
  useEffect(() => () => onDirty?.(false), []);

  const draft = (next: Spec) => setEdits((e) => {
    const changes = changedLeaves(overlay(spec, e), next);
    return changes.length ? [...e.filter(([p]) => !changes.some(([c]) => p === c || p.startsWith(`${c}.`))), ...changes] : e;
  });
  const reset = () => { setEdits([]); setPrefs({}); setGen((g) => g + 1); setNote(""); };
  const ok = () => {
    if (specDirty) onChange(view);
    if (prefs.wf) setWf(prefs.wf);
    if (prefs.mc) setMc(prefs.mc);
    if (prefs.report) setReport(prefs.report);
    if (from !== period.from || to !== period.to) onPeriod({ ...(from !== period.from ? { from } : {}), ...(to !== period.to ? { to } : {}) });
    reset();
  };
  const save = () => {
    const ex = (view.execution ?? {}) as Obj, side = (pre: SidePre) => (pre && !view.short_side ? undefined
      : { ...Object.fromEntries(STOPS.map((k) => [k, getAt(view, `${pre}exit.${k}`)])), nbar: nBarStop(view, pre) });
    const preset = { kind: PRESET_KIND, version: 1, execution: Object.fromEntries(PRESET_KEYS.filter((k) => ex[k] !== undefined).map((k) => [k, ex[k]])),
      stops: { long: side(""), short: side("short_side.") }, max_open: view.portfolio?.max_open, wf, mc, report };
    const url = URL.createObjectURL(new Blob([JSON.stringify(preset, null, 2)], { type: "application/json" }));
    const a = document.createElement("a"); a.href = url; a.download = "analysis-settings.json"; a.click(); URL.revokeObjectURL(url);
  };
  // a preset file is untrusted: only the keys this panel controls are read, each a plain value; the engine checks the values when the strategy runs
  const load = async (f: File) => {
    try {
      const p = JSON.parse(await f.text()) as Obj;
      if (!plain(p) || p.kind !== PRESET_KIND || !plain(p.execution)) throw new Error("not a preset");
      const ex: Obj = { ...view.execution };
      for (const k of PRESET_KEYS) { const v = (p.execution as Obj)[k]; if (v === undefined || v === null || typeof v === "function") delete ex[k]; else ex[k] = v; }
      let s: Spec = Object.keys(ex).length ? { ...view, execution: ex } : removeAt(view, "execution");
      const stops = plain(p.stops) ? p.stops : {};
      for (const [pre, key] of [["", "long"], ["short_side.", "short"]] as [SidePre, string][]) {
        if (pre && !s.short_side) continue;
        const src = plain(stops[key]) ? stops[key] as Obj : {};
        for (const k of STOPS) s = putAt(s, `${pre}exit.${k}`, plain(src[k]) ? src[k] : undefined);
        s = withNBarStop(s, pre, Number.isInteger(src.nbar) && (src.nbar as number) > 0 ? src.nbar as number : undefined);
      }
      if (s.portfolio && Number.isInteger(p.max_open) && (p.max_open as number) >= 1) s = { ...s, portfolio: { ...s.portfolio, max_open: p.max_open as number } };
      const read = readPrefs({ wf: p.wf, mc: p.mc, report: p.report });
      draft(s); setPrefs((x) => ({ ...x, wf: read.wf, mc: read.mc, report: read.report })); setGen((g) => g + 1);
      setNote(`Loaded ${f.name}: press OK to apply.`);
    } catch { setNote(`${f.name} is not a Strategy Vault settings file.`); }
  };

  const tabs = [
    <GeneralTab spec={view} catalogue={catalogue} instrument={instrument} onChange={draft} bars={bars} onDefine={() => setDialog("table")} />,
    <TradesTab spec={view} catalogue={catalogue} onChange={draft} />,
    <StopsTab spec={view} catalogue={catalogue} onChange={draft} />,
    <ReportTab spec={view} instrument={instrument} onChange={draft} mode={report} onMode={(m) => setPrefs((x) => ({ ...x, report: m }))} />,
    <WalkForwardSettings wf={wf} onWf={(patch) => setPrefs((x) => ({ ...x, wf: { ...(x.wf ?? stored.wf), ...patch } }))} from={from} to={to} latest={period.latest}
      onPeriod={(patch) => setPrefs((x) => ({ ...x, ...patch }))} portfolio={!!spec.portfolio} />,
    <MonteCarloTab spec={view} mc={mc} onMc={(patch) => setPrefs((x) => ({ ...x, mc: { ...(x.mc ?? stored.mc), ...patch } }))} />,
  ];
  const badWf = wfBad(wf);
  return <div className="ab-panel" data-lab-analysis-settings data-dirty={dirty || undefined}>
    <SettingsTabs labels={TABS} onSelect={setTab}>{tabs.map((t, i) => <Fragment key={`${TABS[i]}-${gen}`}>{t}</Fragment>)}</SettingsTabs>
    <div className="ab-foot" data-lab-ab-footer>
      <span className="cap ab-status" role="status">{note || (dirty ? "Changed: press OK to apply, or Cancel." : "")}</span>
      <button type="button" className="dbtn" onClick={() => file.current?.click()}>Load</button>
      <input ref={file} type="file" accept=".json,application/json" hidden aria-label="Load settings file" onChange={(e) => { const f = e.target.files?.[0]; e.target.value = ""; if (f) void load(f); }} />
      <button type="button" className="dbtn" onClick={save}>Save</button>
      <button type="button" className="dbtn primary" data-lab-ab-ok disabled={!dirty || badWf} title={badWf ? "Fix the walk-forward lengths first." : undefined} onClick={ok}>OK</button>
      <button type="button" className="dbtn" data-lab-ab-cancel disabled={!dirty && !note} onClick={reset}>Cancel</button>
      <button type="button" className="dbtn" aria-haspopup="dialog" onClick={() => setDialog("help")}>Help</button>
    </div>
    {dialog === "help" && <ChartPopup title={`Help · ${TABS[tab]}`} onClose={() => setDialog(null)}>
      <div className="lab-browser-heading"><h2>{TABS[tab]} settings</h2><button type="button" className="dbtn sm ghost" aria-label="Close help" onClick={() => setDialog(null)}>×</button></div>
      <p>{HELP[TABS[tab]]}</p>
      <p className="cap">Changes wait in this panel until OK; Cancel undoes them. Save downloads these settings as a file; Load reads one back (then press OK). A greyed control is one the lab cannot use here: the reason is written under its group's title.</p>
      <p><a href={MANUAL} target="_blank" rel="noreferrer">AmiBroker's guide: the settings window</a></p>
    </ChartPopup>}
    {dialog === "table" && <ChartPopup title="Commission table" onClose={() => setDialog(null)}>
      <div className="lab-browser-heading"><h2>Commission table</h2><button type="button" className="dbtn sm ghost" aria-label="Close commission table" onClick={() => setDialog(null)}>×</button></div>
      <p>AmiBroker's commission table charges by trade-size bands. Strategy Vault has no table yet: with "commission table" chosen, no commission is charged.</p>
      <p className="cap">Choose percent, $ per trade or $ per share/contract on the General tab to charge a commission.</p>
    </ChartPopup>}
  </div>;
}
