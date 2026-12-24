import type { StrategyIndicators } from "../services/strategy-indicators";
import "./strategy-indicators.css";

/** Native React markup used by the research presenter. Checkbox changes are
 * connected to the chart controller after the immutable page has committed.
 * `collapsible`: the switches and the note start folded (user 24 Dec 2026); the lines and panes always stay in view. */
export function StrategyIndicatorControls({ result, collapsible = false }: { result: StrategyIndicators; collapsible?: boolean }) {
  const panes = new Map<string, StrategyIndicators["series"]>(), ready = result.status === "ready";
  for (const s of result.series) if (s.placement === "pane") panes.set(s.pane ?? s.key, [...(panes.get(s.pane ?? s.key) ?? []), s]);
  const controls = <>
    {ready && (
      <div className="indicator-controls" role="group" aria-label="Strategy indicators">
        <span className="indicator-controls-label">Indicators</span>
        {result.series.map((series) => {
          const available = series.points.some((point) => point.value !== null);
          return (
            <label key={series.key} className="indicator-toggle" data-indicator-kind={series.kind}>
              <input type="checkbox" defaultChecked={available} disabled={!available}
                data-indicator-toggle={series.key} />
              <i aria-hidden="true" className={`indicator-swatch indicator-swatch-${series.color == null ? series.key : `plot${series.color}`}`} />
              {series.label}
              <output data-indicator-value={series.key}>{available ? "" : "Warmup incomplete"}</output>
            </label>
          );
        })}
      </div>
    )}
    <p className="indicator-note">{result.note}</p>
  </>;
  return (
    <div className="strategy-indicators" data-strategy-indicators data-indicator-status={result.status}>
      {collapsible && ready ? (
        <details className="indicator-disclosure" data-indicator-disclosure>
          <summary>
            <strong>Indicators</strong>
            <span>{result.series.map((series) => series.label).join(" · ")}</span>
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" aria-hidden="true"><path d="m9 5 7 7-7 7" /></svg>
          </summary>
          {controls}
        </details>
      ) : controls}
      {[...panes].map(([pane, lines]) => (
        <div className="indicator-pane-wrap" key={pane} data-indicator-pane-wrap={pane}>
          <div className="indicator-pane-caption">
            <strong>{lines.map((line) => line.label).join(" · ")}</strong>
            <span>{lines.flatMap((line) => line.thresholds).map((line) => `${line.label} ${line.value}`).join(" · ")}</span>
          </div>
          <div className="indicator-pane" data-indicator-pane={pane}
            aria-label={`${lines.map((line) => line.label).join(", ")} indicator chart`} />
        </div>
      ))}
    </div>
  );
}
