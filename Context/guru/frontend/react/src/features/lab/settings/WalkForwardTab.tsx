import { Fragment } from "react";
import { DateField, dayFirst } from "../DateField";
import { NumField } from "../OperandEditor";
import { addMonths, WF_TARGETS, WfPreview, wfWindows } from "../WalkForward";
import type { Spec, WalkforwardOptions, WalkforwardTarget } from "../types";
import { useWfDraft, wfBad } from "./run-prefs";
import { Check, Group, Radio, Row, Why } from "./common";

/** A date AmiBroker types in; here it follows from the test period and the lengths, so it is shown, not edited. */
const shown = (label: string, value: string | undefined) =>
  <label className="dfield">{label.replace(/^\S+ /, "")}<input type="text" aria-label={label} value={value ? dayFirst(value) : ""} placeholder="—" disabled /></label>;

/** AmiBroker Analysis settings › Walk-Forward: easy mode (EOD), the in-sample and out-of-sample windows, the target and the window list. */
export function WalkForwardTab({ spec, dates = [] }: { spec: Spec; /** Bars of the last backtest: the range the windows are previewed over. */ dates?: string[] }) {
  const [o, set] = useWfDraft(); // shared with the walk-forward under Optimize
  const bad = wfBad(o), preview = bad ? { windows: [] } : wfWindows(dates, o);
  const [first, last] = [preview.windows[0], preview.windows[preview.windows.length - 1]];
  const length = (k: "is" | "oos" | "step", label: string) => <label className="dfield">{label.replace(/^\S+ /, "")}
    <input type="number" min={1} step={1} aria-label={label} value={o[k]} onChange={(e) => set({ [k]: Number(e.target.value) } as Partial<WalkforwardOptions>)} /></label>;
  return <div className="lab-wf-tab" data-lab-wf-tab>
    {spec.portfolio && <p className="rnote" role="note">Walk-forward runs on one instrument; these options apply when the strategy trades one.</p>}
    <fieldset className="lab-fieldset" data-lab-wf-is>
      <legend>In-sample data</legend>
      <div className="lab-row">{shown("In-sample Start", first?.is[0])}{shown("In-sample End", first?.is[1])}{length("is", "In-sample Length")}
        <label className="lab-check"><input type="checkbox" aria-label="Anchored" checked={o.anchored} onChange={(e) => set({ anchored: e.target.checked })} /> Anchored</label></div>
      <div className="lab-row">{shown("In-sample Last", last?.is[1])}
        <label className="lab-check"><input type="checkbox" aria-label="In-sample Use today" checked disabled /> Use today</label><Why text="Windows run to the end of the test period (To in Build strategy)" /></div>
      <div className="lab-row">{length("step", "In-sample Step")}
        <label className="dfield">Unit<select aria-label="Walk-forward unit" value={o.unit} onChange={(e) => set({ unit: e.target.value as WalkforwardOptions["unit"] })}>
          <option value="years">year(s)</option><option value="months">month(s)</option></select></label></div>
    </fieldset>
    <fieldset className="lab-fieldset" data-lab-wf-oos>
      <legend>Out-of-sample data</legend>
      <div className="lab-row">{shown("Out-of-sample Start", first?.oos[0])}{shown("Out-of-sample End", first?.oos[1])}{length("oos", "Out-of-sample Length")}
        <label className="lab-check"><input type="checkbox" aria-label="Out-of-sample Anchored" checked={false} disabled /> Anchored</label></div>
      <div className="lab-row">{shown("Out-of-sample Last", last?.oos[1])}
        <label className="lab-check"><input type="checkbox" aria-label="Out-of-sample Use today" checked disabled /> Use today</label></div>
      <div className="lab-row"><label className="dfield">Step<input type="number" aria-label="Out-of-sample Step" value={o.step} disabled /></label>
        <label className="dfield">Unit<select aria-label="Out-of-sample unit" value={o.unit} disabled><option value="years">year(s)</option><option value="months">month(s)</option></select></label></div>
      </fieldset>
    <div className="lab-row">
      <label className="dfield">Optimization target<select aria-label="Walk-forward target" value={o.target} onChange={(e) => set({ target: e.target.value as WalkforwardTarget })}>
        {WF_TARGETS.map(([v, l]) => <option key={v} value={v}>{l}</option>)}</select></label>
    </div>
    {bad ? <p className="rnote" data-lab-wf-bad>Lengths and step are whole numbers of 1 or more, and the step is at least the out-of-sample length; the last valid options are kept until this is fixed.</p>
      : <WfPreview dates={dates} preview={preview} />}
  </div>;
}

const MAX_LISTED = 60; // walkforward.rs MAX_WINDOWS
const today = () => new Date().toISOString().slice(0, 10);
/** AmiBroker Analysis settings › Walk-Forward, placed as AmiBroker (Advance). Easy mode (EOD) only. In-sample Start is the test period's From and Last
 *  its To (Use today = to the last bar), shared with Build strategy; End sets the in-sample length (whole months, years when it is whole years).
 *  The out-of-sample window follows the in-sample one, greyed, as AmiBroker's easy mode. The window list is by calendar, from Start to Last. */
export function WalkForwardSettings({ wf: o, onWf, from, to, latest, onPeriod, portfolio = false }: { wf: WalkforwardOptions; onWf(patch: Partial<WalkforwardOptions>): void;
  from: string; to: string; /** the instrument's last data date: Last when Use today is unticked */ latest?: string; onPeriod(patch: { from?: string; to?: string }): void; portfolio?: boolean }) {
  const u = o.unit === "years" ? 12 : 1, last = to || today(), bad = wfBad(o);
  const isEnd = from ? addMonths(from, o.is * u) : "", oosEnd = isEnd ? addMonths(isEnd, o.oos * u) : "";
  const setEnd = (iso: string) => {
    if (!from || !iso) return;
    const m = Math.max(1, Math.round((Date.parse(iso) - Date.parse(from)) / (86400e3 * 30.4375)));
    onWf(o.unit === "years" && m % 12 === 0 ? { is: m / 12 } : { unit: "months", is: m, ...(o.unit === "years" ? { oos: o.oos * 12, step: o.step * 12 } : {}) });
  };
  const rows: [string, string, string, string][] = [];
  if (from && !bad) for (let k = 0; rows.length < MAX_LISTED; k++) {
    const isFrom = o.anchored ? from : addMonths(from, k * o.step * u), isTo = addMonths(from, (o.is + k * o.step) * u);
    if (isTo >= last) break;
    const oosTo = addMonths(isTo, o.oos * u);
    rows.push([isFrom, isTo, isTo, oosTo < last ? oosTo : last]);
  }
  const unit = (label: string, disabled = false) => <select aria-label={label} value={o.unit} disabled={disabled} onChange={(e) => onWf({ unit: e.target.value as WalkforwardOptions["unit"] })}>
    <option value="years">year(s)</option><option value="months">month(s)</option></select>;
  const EASY = "Not available in the lab yet: walk-forward runs in easy mode on end-of-day bars.";
  const FOLLOWS = "Easy mode: the out-of-sample window follows the in-sample one (its length is set under Optimize › Walk-forward).";
  return <div className="ab-tab lab-wf-tab" data-lab-wf-tab>
    {portfolio && <p className="cap">Walk-forward runs on one instrument; these options apply when the strategy trades one.</p>}
    <div className="ab-f ab-modes">
      <Radio name="ab-wf-mode" label="Easy mode (EOD)" checked onPick={() => {}} />
      <Radio name="ab-wf-mode" label="Easy mode (intraday)" checked={false} disabled title={EASY} onPick={() => {}} />
      <Radio name="ab-wf-mode" label="Advanced mode" checked={false} disabled title={EASY} onPick={() => {}} />
    </div>
    <Group title={<Check label="In-sample data" checked title="Easy mode uses both windows." />} data-lab-wf-is>
      <div className="ab-cols">
        <Row label="Start:" title="The test period's From (Build strategy); empty: from the first bar."><DateField label="In-sample Start" value={from} onChange={(v) => onPeriod({ from: v })} /></Row>
        <Row label="End:" title={from ? "Sets the in-sample length." : "Set Start first."}><DateField label="In-sample End" value={isEnd} disabled={!from} onChange={setEnd} /></Row>
        <Check label="Anchored" checked={o.anchored} onChange={(on) => onWf({ anchored: on })} />
        <div className="ab-f">
          <Row label="Last:" title="The test period's To (Build strategy)."><DateField label="In-sample Last" value={last} disabled={!to} onChange={(v) => onPeriod({ to: v })} /></Row>
          <Check label="Use today" aria="In-sample Use today" checked={!to} onChange={(on) => onPeriod({ to: on ? "" : latest || today() })} />
        </div>
        <span />
        <Row label="Step:"><NumField hideLabel label="In-sample Step" value={o.step} min={1} step={1} onChange={(n) => n !== undefined && onWf({ step: n })} />{unit("Walk-forward unit")}</Row>
      </div>
    </Group>
    <Group title={<Check label="Out-of-sample data" checked title={FOLLOWS} />} className="ab-follows" data-lab-wf-oos>
      <div className="ab-cols" title={FOLLOWS}>
        <Row label="Start:"><DateField label="Out-of-sample Start" value={isEnd} disabled onChange={() => {}} /></Row>
        <Row label="End:"><DateField label="Out-of-sample End" value={oosEnd} disabled onChange={() => {}} /></Row>
        <Check label="Anchored" aria="Out-of-sample Anchored" checked={false} />
        <div className="ab-f">
          <Row label="Last:"><DateField label="Out-of-sample Last" value={last} disabled onChange={() => {}} /></Row>
          <Check label="Use today" aria="Out-of-sample Use today" checked={!to} />
        </div>
        <span />
        <Row label="Step:"><input type="number" aria-label="Out-of-sample Step" value={o.step} disabled readOnly />{unit("Out-of-sample unit", true)}</Row>
      </div>
    </Group>
    <Row label="Optimization target:"><select aria-label="Walk-forward target" value={o.target} onChange={(e) => onWf({ target: e.target.value as WalkforwardTarget })}>
      {WF_TARGETS.map(([v, l]) => <option key={v} value={v}>{l}</option>)}</select></Row>
    {bad ? <p className="rnote" data-lab-wf-bad>Lengths and step are whole numbers of 1 or more, and the step is at least the out-of-sample length.</p>
      : !from ? <p className="cap">Set Start to list the windows.</p>
      : <div className="tblwrap lab-wf-preview ab-wf-list" data-lab-wf-preview>
        <table className="tbl ocmp"><thead><tr><th>Mode</th><th>Start</th><th>End</th></tr></thead>
          <tbody>{rows.map(([a, b, c, d]) => <Fragment key={a + c}>
            <tr data-lab-wf-mode="is"><td>IS</td><td>{dayFirst(a)}</td><td>{dayFirst(b)}</td></tr>
            <tr data-lab-wf-mode="oos"><td>OOS</td><td>{dayFirst(c)}</td><td>{dayFirst(d)}</td></tr>
          </Fragment>)}</tbody></table>
      </div>}
  </div>;
}
