// Tradesheets of an optimization's combinations (e.g. one entry, several exits switched on and off): each combination
// is run again as a plain backtest, so a file holds exactly what Apply + Run backtest would show.
import { useEffect, useRef, useState } from "react";
import { withCombination } from "./spec-model";
import { kpiItems, tradeTable } from "./RunResults";
import { portfolioWorkbook } from "./PortfolioResults";
import { saveBytes, xlsx, zip, XLSX_TYPE, type Sheet } from "./xlsx";
import { saveTs } from "./TsDownload";
import type { RunContext } from "./trade-explain";
import type { LabRunResult, Spec } from "./types";
/** A grid dimension: only its spec path matters here. */
type Dim = { path: string };

type Run = (spec: Spec) => Promise<LabRunResult>;

/** "Exit 2 off · RSI length 10": a rule switch reads on/off, any other setting label = value. */
export function comboName(dims: Dim[], values: number[], label: (path: string) => string): string {
  return dims.map((d, i) => d.path.endsWith(".off") ? `${label(d.path).replace(/:? ?switched off.*$/i, "")} ${values[i] ? "off" : "on"}` : `${label(d.path)} ${values[i]}`).join(" · ");
}
export const comboSpec = (ranSpec: Spec, dims: Dim[], values: number[]): Spec => withCombination(ranSpec, dims, values);
const fileSafe = (s: string) => s.replace(/[\\/:*?"<>|]+/g, " ").replace(/\s+/g, " ").trim().slice(0, 90);
const summaryRow = (no: number, name: string, r: LabRunResult) => [no, name, ...kpiItems(r.stats).map((k) => k.value)];
const summaryHead = (r: LabRunResult) => ["No.", "Combination", ...kpiItems(r.stats).map((k) => k.label)];
const sheetsOf = (r: LabRunResult, ctx?: RunContext): Sheet[] => r.kind === "lab_portfolio_simulation"
  ? portfolioWorkbook(r, ctx) : [{ name: "Tradesheet", rows: tradeTable(r).csv }];
const checkedRun = async (spec: Spec, onRun: Run) => {
  const r = await onRun(spec);
  if (spec.portfolio ? r.kind !== "lab_portfolio_simulation" : r.kind !== "lab_simulation")
    throw new Error(`Expected a ${spec.portfolio ? "portfolio" : "one instrument"} backtest for this combination.`);
  return r;
};

export function TradesheetDownloads({ table, dims, ranSpec, label, onRun, ticker, ts }: {
  table: (number | null)[][]; dims: Dim[]; ranSpec: Spec; label(path: string): string; onRun: Run; ticker: string; ts?: Omit<RunContext, "spec" | "own">;
}) {
  const [format, setFormat] = useState<"files" | "book">("files");
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const alive = useRef(true);
  useEffect(() => { alive.current = true; return () => { alive.current = false; }; }, []);
  const combos = table.map((r) => r.slice(0, dims.length) as number[]);
  const all = async () => {
    setError(null);
    try {
      const done: { name: string; sheets: Sheet[]; summary: ReturnType<typeof summaryRow> }[] = [];
      let head: string[] = [];
      for (const [i, values] of combos.entries()) {
        if (!alive.current) return;
        setBusy(`Running ${i + 1} of ${combos.length}…`);
        const spec = comboSpec(ranSpec, dims, values), r = await checkedRun(spec, onRun);
        const name = comboName(dims, values, label);
        head = summaryHead(r);
        done.push({ name, sheets: sheetsOf(r, ts && { ...ts, tf: r.tf ?? "D", spec, own: spec }), summary: summaryRow(i + 1, name, r) });
      }
      if (!alive.current) return;
      const summary: Sheet = { name: "Summary", rows: [head, ...done.map((d) => d.summary)] };
      const no = (i: number) => String(i + 1).padStart(2, "0");
      if (format === "book") {
        const rules: Sheet[] = ranSpec.portfolio ? [{ name: "Rules", autoFilter: true, rows: [["Combination", "Rule or setting", "Value"],
          ...done.flatMap((d, i) => d.sheets[0].rows.filter((row) => row[0]).map((row) => [`${no(i)} ${d.name}`, row[0], row[1] ?? null]))] }] : [];
        saveBytes(xlsx([summary, ...rules, ...done.map((d, i) => ({ ...d.sheets[d.sheets.length - 1], name: `${no(i)} ${d.name}` }))]), `tradesheets ${fileSafe(ticker)}.xlsx`, XLSX_TYPE);
      }
      else saveBytes(zip([{ name: "00 Summary.xlsx", data: xlsx([summary]) },
        ...done.map((d, i) => ({ name: `${no(i)} ${fileSafe(d.name)}.xlsx`, data: xlsx(d.sheets) }))]), `tradesheets ${fileSafe(ticker)}.zip`, "application/zip");
    } catch (e) {
      if (alive.current) setError(e instanceof Error ? e.message : String(e));
    } finally {
      if (alive.current) setBusy(null);
    }
  };
  return <div className="lab-row" data-lab-tradesheets>
    <span className="dfield">Tradesheets</span>
    <select aria-label="Tradesheet format" value={format} onChange={(e) => setFormat(e.target.value === "book" ? "book" : "files")}>
      <option value="files">Separate files (ZIP)</option>
      <option value="book">One file</option>
    </select>
    <button type="button" className="dbtn sm" disabled={!!busy || !combos.length} onClick={() => void all()}>Download all tradesheets</button>
    {busy && <span className="cap" role="status">{busy}</span>}
    {error && <span className="rnote" role="alert">{error}</span>}
  </div>;
}

/** One combination's tradesheet as its own Excel file: with `ts` (catalogue, timeframe, costs), the backtest's Download TS
 *  workbook (Ritik's template); without it, the plain trade list and summary. */
export function TradesheetButton({ dims, values, ranSpec, label, onRun, ticker, ts }: {
  dims: Dim[]; values: number[]; ranSpec: Spec; label(path: string): string; onRun: Run; ticker: string; ts?: Omit<RunContext, "spec" | "own">;
}) {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const name = comboName(dims, values, label);
  const go = async () => {
    setBusy(true); setError(null);
    try {
      const spec = comboSpec(ranSpec, dims, values), r = await checkedRun(spec, onRun);
      if (ts && r.kind === "lab_simulation") await saveTs(r, { ...ts, tf: r.tf ?? "D", spec, own: spec });
      else saveBytes(xlsx([...sheetsOf(r, ts && { ...ts, tf: r.tf ?? "D", spec, own: spec }), { name: "Summary", rows: [summaryHead(r), summaryRow(1, name, r)] }]), `tradesheet ${fileSafe(ticker)} ${fileSafe(name)}.xlsx`, XLSX_TYPE);
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally { setBusy(false); }
  };
  return <><button type="button" className="dbtn sm ghost" aria-label={`Tradesheet: ${name}`} title={`Download the tradesheet of ${name} as an Excel file`} disabled={busy} onClick={() => void go()}>{busy ? "…" : "Tradesheet"}</button>
    {error && <span className="rnote" role="alert">{error}</span>}</>;
}
