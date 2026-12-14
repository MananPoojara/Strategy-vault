import { NumField } from "../OperandEditor";
import { REFERENCE } from "../RiskPanel";
import { setExecution } from "../spec-model";
import type { InstrumentContext } from "../execution-model";
import type { Spec } from "../types";
import { Check, Group, Radio, Row, Unused } from "./common";
import type { ReportMode } from "./run-prefs";

type Rates = NonNullable<NonNullable<Spec["execution"]>["report"]>;
const ALWAYS = "The lab's report always has this.";
const NOT_YET = "Not available in the lab yet.";
/** AmiBroker "Result list shows", in its order, as the portfolio Results views they open. */
const MODES: [ReportMode, string, string][] = [["trades", "Trade list", "Results opens a portfolio run on its Tradesheet."],
  ["log", "Detailed log", "Results opens a portfolio run on its Detailed log (portfolio runs only)."], ["summary", "Summary", "Results opens a portfolio run on Stats & equity."]];
export const DRAWDOWN_WHY = "AmiBroker's portfolio backtester measures drawdowns on closes whatever this says (AmiBroker guide: Known differences between old and new backtester); Strategy Vault does the same, so the results match AmiBroker's.";

/** AmiBroker Analysis settings › Report, placed as AmiBroker. "Result list shows" is the same value as the Results page's portfolio view (run-prefs
 *  `report`); the risk-free rates are execution.report; what the lab's report always contains shows as AmiBroker's ticked boxes, greyed. */
export function ReportTab({ spec, instrument, onChange, mode, onMode }: { spec: Spec; instrument?: InstrumentContext; onChange(spec: Spec): void; mode: ReportMode; onMode(mode: ReportMode): void }) {
  const rates = spec.execution?.report ?? {};
  const set = (key: keyof Rates, n: number | undefined) => {
    const next: Rates = { ...rates, [key]: n };
    if (n === undefined) delete next[key];
    onChange(setExecution(spec, { report: Object.keys(next).length ? next : undefined }));
  };
  const reference = REFERENCE[instrument?.market ?? "in"] ?? "NIFTY 50"; // owner, 09-12-2026 Q8 (AmiBroker's own default is ^DJI)
  // AmiBroker's one Reporting frame in three groups so the tab uses its width; what the lab's report always holds says so; AmiBroker-only options fold away
  return <div className="ab-tab" data-lab-report-tab>
    <Group title="Reporting" data-lab-report-settings>
      <div className="ab-f ab-top"><span className="ab-l">Result list shows</span>
        <div className="ab-stack" role="radiogroup" aria-label="Result list shows">
          {MODES.map(([m, label, why]) => <Radio key={m} name="ab-report-mode" label={label} checked={mode === m} title={why} onPick={() => onMode(m)} />)}
        </div></div>
      {/* empty uses AmiBroker's defaults; a portfolio run's report uses them too (api.rs portfolio_run_json) */}
      <Row label="Risk-free rate for Sharpe ratio:"><NumField hideLabel label="Risk-free rate for Sharpe ratio" value={rates.rf_sharpe} min={0} max={100} placeholder="5" onChange={(n) => set("rf_sharpe", n)} /></Row>
      <Row label="Risk-free rate for UPI:"><NumField hideLabel label="UPI" value={rates.rf_upi} min={0} max={100} placeholder="5.4" onChange={(n) => set("rf_upi", n)} /></Row>
    </Group>
    <Group title="Report contents">
      <Row label="Distribution charts spacing (%)" always><input type="number" aria-label="Distribution charts spacing (%)" value={5} disabled readOnly /></Row>
      <Check label="MAE/MFE distribution charts" always checked title={ALWAYS} />
      <Check label="Include trade list in the report" always checked title={ALWAYS} />
      <Check label="Include formula in the report" always checked title={ALWAYS} />
      <Check label="Include Buy-and-Hold stats" always checked title={ALWAYS} />
      <Row label="Portfolio B&H symbol:" title="A portfolio's buy-and-hold is its reference index; one instrument's is the instrument itself.">
        <input type="text" aria-label="Portfolio B&H symbol" value={reference} disabled readOnly /></Row>
    </Group>
    {/* not on AmiBroker's tabs (behind Old backtester); here at the end of Report (owner, 09-12-2026 Q5) */}
    <Group title="Drawdowns">
      <Row label="Drawdowns based on:" title={DRAWDOWN_WHY}>
        <select aria-label="Drawdowns based on" value="hl" disabled><option value="hl">High/Low prices</option><option value="close">Close prices</option></select></Row>
    </Group>
    {/* one fold per tab, at its foot (UX pass 09-12-2026) */}
    <Unused>
      <Check label="Enable user-definable charts in the reports" checked title={NOT_YET} />
      <Row label="Chart dimensions (in pixels)" title={NOT_YET}><input type="number" aria-label="Chart width" value={800} disabled readOnly /><span className="ab-hint">×</span>
        <input type="number" aria-label="Chart height" value={480} disabled readOnly /></Row>
      <Check label="Generate detailed reports for each symbol in individual backtest (slow)" checked={false} title={NOT_YET} />
      <Check label="Warn before running time-consuming optimizations" checked title="The lab limits an optimization's size instead (see Optimize)." />
      <Row label="Old backtester" title={NOT_YET}><button type="button" className="dbtn sm" disabled>Old backtester &gt;&gt;&gt;</button></Row>
    </Unused>
  </div>;
}
