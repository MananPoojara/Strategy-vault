import {PristineStrategyReport} from '../components/PristineStrategyReport';
import "./design-palette.css";
import "./GuruPage.css";
import "./BacktestPage.css";
import "./StrategiesPage.css";
import type { ViewSnapshot } from "../state/store";
import { ResearchMarkup } from "../components/ResearchMarkup";
import { StrategySettings } from "../components/StrategySettings";
import {SourceAccountNotice} from "../components/SourceAccountNotice";
import {UnitExposureNotice} from '../components/UnitExposureNotice';
import {RulesVisualGuide} from "../components/RulesVisualGuide";
// These presenters preserve reviewed rules, admission notices, charts and exports.
// The React-owned page boundary remounts when the immutable result revision changes.
export function AuthorPage({ snapshot }: { snapshot: ViewSnapshot }) {
  return <ResearchMarkup html={snapshot.html} />;
}
export function StrategiesPage({ snapshot }: { snapshot: ViewSnapshot }) {
  return <ResearchMarkup html={snapshot.html} />;
}
export function StrategyPage({ snapshot }: { snapshot: ViewSnapshot }) {
  return snapshot.strategyPristine ? <PristineStrategyReport key={snapshot.revision} snapshot={snapshot.strategyPristine} chrome={snapshot.html}/> : <LegacyStrategyPage snapshot={snapshot}/>;
}
function LegacyStrategyPage({ snapshot }: { snapshot: ViewSnapshot }) {
  const mode = snapshot.state.report_mode === "compound" ? "compound" : "fixed";
  const basket = snapshot.state.run_scope === "basket";
  return <ResearchMarkup html={snapshot.html} slots={{
    "visual-rules": snapshot.strategyRules ? <RulesVisualGuide model={snapshot.strategyRules} /> : null,
    "strategy-settings": <StrategySettings
      mode={mode}
      sourceAccount={snapshot.strategyAccount || false}
      unitExposure={Boolean(snapshot.strategyUnit)}
      disabledReason={basket
        ? "Basket returns use the equal-slot portfolio calculation. Closed-trade compounding applies only to one instrument."
        : undefined}
      settings={snapshot.strategySettings}
      onApply={(report_mode, p, settings) => window.VaultRuntime.patch({...(basket ? {} : {report_mode}), ...(p === undefined ? {} : {p}), ...settings})}
    />,
    "source-account-notice": snapshot.strategyAccount ? <SourceAccountNotice account={snapshot.strategyAccount} /> : null,
    "unit-exposure-notice": snapshot.strategyUnit ? <UnitExposureNotice view={snapshot.strategyUnit} /> : null,
  }} />;
}
export function OptimizationPage({ snapshot }: { snapshot: ViewSnapshot }) {
  if (snapshot.strategyPristine) return <PristineStrategyReport key={snapshot.revision} snapshot={snapshot.strategyPristine} chrome={snapshot.html}/>;
  return <ResearchMarkup html={snapshot.html} slots={{
    "source-account-notice": snapshot.strategyAccount ? <SourceAccountNotice account={snapshot.strategyAccount} /> : null,
    "unit-exposure-notice": snapshot.strategyUnit ? <UnitExposureNotice view={snapshot.strategyUnit} /> : null,
  }} />;
}
export function ReadingPage({ snapshot }: { snapshot: ViewSnapshot }) {
  return <ResearchMarkup html={snapshot.html} />;
}
