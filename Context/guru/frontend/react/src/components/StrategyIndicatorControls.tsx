import type { StrategyIndicators } from "../services/strategy-indicators";
import "./strategy-indicators.css";

/** Native React markup used by the research presenter. Checkbox changes are
 * connected to the chart controller after the immutable page has committed. */
export function StrategyIndicatorControls({ result }: { result: StrategyIndicators }) {
  const panes = new Map<string, StrategyIndicators["series"]>();
  for (const s of result.series) if (s.placement === "pane") panes.set(s.pane ?? s.key, [...(panes.get(s.pane ?? s.key) ?? []), s]);
  return (
    <div className="strategy-indicators" data-strategy-indicators data-indicator-status={result.status}>
      {result.status === "ready" && (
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
