import { useState } from "react";
import { ChartPopup } from "./ChartPopup";
import { DateField, dayFirst } from "./DateField";
import type { LabChartApi } from "./globals";

export type DateBar = { from: string; to: string };
type LogicalRange = { from: number; to: number };

/** Dates are inclusive. Non-trading days jump forward to the next available bar. */
export function dateNavigationRange(bars: DateBar[], from: string, to: string | null, width: number): LogicalRange | null {
  if (!bars.length || from < bars[0].from || from > bars[bars.length - 1].to || (to !== null && (to < from || to > bars[bars.length - 1].to))) return null;
  const first = bars.findIndex((bar) => bar.to >= from);
  if (first < 0) return null;
  if (to !== null) {
    const after = bars.findIndex((bar) => bar.from > to);
    const last = after < 0 ? bars.length - 1 : after - 1;
    if (last < first) return null;
    return first === last ? { from: first - 0.5, to: last + 0.5 } : { from: first, to: last };
  }
  const span = Math.min(Math.max(1, width), bars.length);
  const left = Math.max(-0.5, Math.min(first - span / 2, bars.length - 0.5 - span));
  return { from: left, to: left + span };
}

export function ChartDateNavigation({ bars, chart, plotWidth, onNavigate, onClose }: {
  bars: DateBar[]; chart: LabChartApi; plotWidth: number;
  onNavigate(range: LogicalRange): void; onClose(): void;
}) {
  const first = bars[0].from, last = bars[bars.length - 1].to;
  const view = chart.timeScale().getVisibleLogicalRange?.();
  const barAt = (index: number) => bars[Math.min(bars.length - 1, Math.max(0, Math.round(index)))];
  const [mode, setMode] = useState<"date" | "range">("date");
  const [date, setDate] = useState(() => barAt(view ? (view.from + view.to) / 2 : bars.length - 1).to);
  const [from, setFrom] = useState(() => view ? barAt(view.from).from : first);
  const [to, setTo] = useState(() => view ? barAt(view.to).to : last);
  const [error, setError] = useState("");
  const field = (label: string, value: string, change: (value: string) => void) => <div key={label}><span>{label}</span>
    <DateField label={label} value={value} min={first} max={last} required onChange={(next) => { change(next); setError(""); }} />
  </div>;
  return <ChartPopup title="Go to date" onClose={onClose}>
    <div className="lab-browser-heading"><h2>Go to</h2><button type="button" className="dbtn sm ghost" aria-label="Close Go to date" onClick={onClose}>×</button></div>
    <form className="lab-date-navigation" onSubmit={(event) => {
      event.preventDefault();
      const invalid = event.currentTarget.querySelector<HTMLInputElement>('input[aria-invalid="true"]');
      if (invalid) { invalid.focus(); return; }
      const width = view ? view.to - view.from : 0;
      const zoom = width > 0 && width < bars.length ? width : Math.max(1, plotWidth / 6);
      const selected = dateNavigationRange(bars, mode === "date" ? date : from, mode === "range" ? to : null, zoom);
      if (selected) { onNavigate(selected); onClose(); }
      else if (mode === "range" && from > to) setError("The end date must be on or after the start date.");
      else setError("Choose dates within the available history that include at least one chart bar.");
    }}>
      <div className="lab-date-navigation-tabs" role="group" aria-label="Navigation mode">
        <button type="button" aria-pressed={mode === "date"} onClick={() => { setMode("date"); setError(""); }}>Date</button>
        <button type="button" aria-pressed={mode === "range"} onClick={() => { setMode("range"); setError(""); }}>Custom range</button>
      </div>
      <div className="lab-date-navigation-fields">{mode === "date" ? field("Date", date, setDate) : <>{field("From", from, setFrom)}{field("To", to, setTo)}</>}</div>
      <p className="cap">Available history {dayFirst(first)} – {dayFirst(last)}</p>
      {error && <p className="lab-date-navigation-error" role="alert">{error}</p>}
      <div className="lab-date-navigation-actions"><button type="button" className="dbtn" onClick={onClose}>Cancel</button><button type="submit" className="dbtn primary">Go to</button></div>
    </form>
  </ChartPopup>;
}
