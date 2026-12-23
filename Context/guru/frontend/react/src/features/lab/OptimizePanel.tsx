import { Fragment, useEffect, useRef, useState, type ReactNode } from "react";
import { COPY } from "./labels";
import { int, num, pct } from "./format";
import { canonicalJson, comboCount, getAt, setAt, specTooLong, splitDate, valuesCount, withCombination, withOptimize } from "./spec-model";
import { optimizablePaths, type OptimizableSetting } from "./optimize-paths";
import { useFormulaScope } from "./formula";
import {foreignDescription} from "./foreign-model";
import { portfolioGridProblems } from "./portfolio-model";
import { ErrorNotice, HelpTip, isProvisional, Loading, ProvisionalStrip, ServerLabel, tone } from "./ui";
import { WalkForward } from "./WalkForward";
import { WalkForwardTab } from "./settings/WalkForwardTab";
import { TradesheetButton, TradesheetDownloads } from "./TradesheetDownloads";
import { optimizationList, optimizationWorkbook, sheetFileName, withoutAtrOutOfOrder } from "./optimize-sheet";
import { saveBytes, xlsx, XLSX_TYPE, type Sheet } from "./xlsx";
import type { Catalogue, RuleNode, IndividualOptimizeResult, OptimizeDim, LabOptimizeResult, LabRunResult, Role, SavedMarket, Spec, WalkforwardOptions, WalkforwardResult } from "./types";
import { ruleLines, ruleText, rulesSheet, type RunContext } from "./trade-explain";
import "./optimize.css";

type TsContext = Omit<RunContext, "spec" | "own" | "catalogue">;

/** The entry / exit rule an optimized setting sits in, worded as on its card, for the optimization sheet's Rules lines. */
const ruleOf = (spec: Spec, cat: Catalogue) => (path: string) => {
  const atr = /^(?:short_side\.)?exit\.dual_atr(?=\.)/.exec(path)?.[0];
  if (atr) return { key: atr, text: "Dual ATR" }; // joins the ATR stop's line from ruleLines
  const key = /^(?:short_side\.)?(?:entry\.all|exit\.any)\[\d+\]/.exec(path)?.[0], node = key ? getAt(spec, key) : undefined;
  return key && node ? { key, text: ruleText(node as RuleNode, cat) } : undefined;
};

/** Walk-forward in plain words, behind the "?" on its row. */
export const WF_HELP = "Checks whether the best setting keeps working on data it was not picked on. The test period is cut into windows: "
  + "the optimizer picks the best setting on the in-sample part (for example 4 years), then that setting is traded on the next out-of-sample part "
  + "(for example 1 year); the window then moves on by the step and repeats. Only the out-of-sample results are joined, so the result shows how "
  + "optimizing would have done in real time. Example: pick on 2010-2013, trade 2014; pick on 2011-2014, trade 2015; and so on.";
const MAX_VALUES = 1000;
const RANK_LABELS: Record<string, string> = { cagr: "CAGR", sharpe: "Sharpe", monthly_thickness: "Monthly thickness", expectancy_ratio: "Expectancy ratio", mar: "CAR/MDD" };
const SPLIT_STATS: [string, string][] = [["total_return", "Total return"], ["cagr", "CAGR"], ["sharpe", "Sharpe"], ["trades", "Trades"]];
const fmt = (name: string, v: number | null) =>
  /(^|_)(total_return|cagr|monthly_thickness)$/.test(name) ? pct(v) : /(^|_)trades$/.test(name) ? int(v) : num(v);
const dimFmt = (v: number | null | undefined) => (v === undefined || v === null ? "" : Number.isInteger(v) ? int(v) : num(v, 2));
// AmiBroker optimization result-list names for the engine's table columns.
const TABLE_LABELS: Record<string, string> = { total_return: "Net % Profit", exposure: "Exposure %", cagr: "CAR", max_dd: "Max. Sys % Drawdown", mar: "CAR/MDD",
  trades: "# Trades", win_rate: "% of Winners", profit_factor: "Profit Factor", avg_trade: "Avg. % Profit/Loss", sharpe: "Sharpe Ratio" };
const TABLE_PCT = new Set(["total_return", "exposure", "cagr", "max_dd", "win_rate", "avg_trade"]);
const UNSIGNED = new Set(["exposure", "trades", "win_rate", "profit_factor"]);
const PAGE = 100;

/** Value of a metric for a row of `cols` (dims first) or for `base` (cols after the dims). */
export function colValue(result: LabOptimizeResult, values: number[], name: string): number | null {
  const i = result.cols.indexOf(name);
  if (i < 0) return null;
  const j = values.length === result.cols.length ? i : i - result.dims.length;
  return typeof values[j] === "number" ? values[j] : null;
}

export function OptimizePanel(props: {
  spec: Spec; catalogue: Catalogue; market: SavedMarket; role: Role | null; dates: string[];
  onOptimize(spec: Spec, split: string | null): Promise<LabOptimizeResult>;
  onApply(spec: Spec): void; onTried(n: number): void; tried: number; instrumentLabel?: string;
  onWalkforward?(spec: Spec, o: WalkforwardOptions): Promise<WalkforwardResult>;
  /** AmiBroker Individual Optimize (portfolio universe): each symbol optimized alone. */
  onIndividual?(spec: Spec): Promise<IndividualOptimizeResult>;
  /** One backtest of a spec on this instrument: the tradesheet downloads re-run each combination with it. */
  onRun?(spec: Spec): Promise<LabRunResult>; ticker?: string;
  /** Timeframe and costs of the page's backtest: each row's Excel then saves the backtest's Download TS workbook. */
  ts?: TsContext;
}) {
  const { spec, catalogue, market, role, dates, onOptimize, onApply, onTried, tried, instrumentLabel, onWalkforward, onIndividual, onRun, ticker, ts } = props;
  const [individual, setIndividual] = useState(false);
  const each = individual && !!spec.portfolio && !!onIndividual; // portfolio settings do not apply to a symbol run alone
  const { infos } = useFormulaScope();
  const settings = optimizablePaths(spec, catalogue, infos).filter((s) => !s.path.startsWith("execution.sizing.") && s.path !== "portfolio.max_open" && (!each || !s.path.startsWith("portfolio.")));
  const [sel, setSel] = useState<Record<string, OptimizeDim>>({});
  const heldBack = 0; // no Held back choice: the optimizer always ranks the full period
  const [running, setRunning] = useState<number | null>(null); // start time
  const [, setTick] = useState(0);
  const [result, setResult] = useState<LabOptimizeResult | IndividualOptimizeResult | null>(null);
  const [error, setError] = useState<unknown>(null);
  const [retryUntil, setRetryUntil] = useState(0); // 429 deadline; the main button waits for it too
  const [walking, setWalking] = useState(false); // a walk-forward holds the shared optimizer slot
  const last = useRef<{ spec: Spec; go(): Promise<LabOptimizeResult | IndividualOptimizeResult>; onRun?: typeof onRun; ticker?: string; ts?: TsContext } | null>(null);
  const runId = useRef(0);

  const pathsKey = settings.map((s) => s.path).join("|");
  useEffect(() => setSel((cur) => Object.fromEntries(Object.entries(cur).filter(([p]) => settings.some((s) => s.path === p)))), [pathsKey]); // eslint-disable-line react-hooks/exhaustive-deps
  useEffect(() => {
    if (running === null) return;
    const id = setInterval(() => setTick((t) => t + 1), 1000);
    return () => clearInterval(id);
  }, [running]);
  useEffect(() => {
    if (!retryUntil) return;
    const id = setTimeout(() => setRetryUntil(0), Math.max(0, retryUntil - Date.now()));
    return () => clearTimeout(id);
  }, [retryUntil]);
  const contextKey=spec.portfolio?canonicalJson(spec):"single";
  useEffect(()=>{runId.current++;last.current=null;setResult(null);setError(null);setRunning(null);setRetryUntil(0);},[market,contextKey]);
  useEffect(()=>()=>{runId.current++;},[]);

  if (role === null || role === "viewer")
    return <section className="box" data-lab-optimize><h2 className="box-h">Optimization</h2><p className="rnote">{COPY.researcherOnly}</p></section>;

  const dims = settings.filter((s) => sel[s.path]).map((s) => sel[s.path]);
  const combos = comboCount(dims);
  const comboCap=spec.portfolio?catalogue.portfolio?.max_combos??200:catalogue.max_combos;
  const portfolioIssues=portfolioGridProblems(withOptimize(spec,dims),catalogue);
  const tooBig = dims.some((d) => valuesCount(d) > MAX_VALUES) || combos > comboCap;
  const split = !spec.portfolio && heldBack ? splitDate(dates, heldBack) : null;
  const tooLong = dims.length > 0 && specTooLong(withOptimize(spec, dims));
  const disabled = tooLong || running !== null || walking || retryUntil > 0 || combos === 0 || tooBig || portfolioIssues.length > 0 || (!spec.portfolio && heldBack > 0 && split === null);

  const toggle = (s: OptimizableSetting, on: boolean) => setSel((cur) => {
    const next = { ...cur };
    if (on) next[s.path] = { path: s.path, from: s.current, to: Math.min(s.max, s.current + 4 * s.step), step: s.step };
    else delete next[s.path];
    return next;
  });
  const edit = (path: string, key: "from" | "to" | "step", v: string) => setSel((cur) => ({ ...cur, [path]: { ...cur[path], [key]: Number(v) } }));

  const run = async (args: NonNullable<typeof last.current>) => {
    const id = ++runId.current;
    last.current = args;
    setResult(null);
    setError(null);
    setRetryUntil(0);
    setRunning(Date.now());
    try {
      const r = await args.go();
      if (id !== runId.current) return;
      setResult(r);
      onTried(r.kind === "lab_individual_optimization" ? r.info.combos : r.combos);
    } catch (e) {
      if (id !== runId.current) return;
      setError(e);
      const wait = (e as { retryAfter?: number } | null)?.retryAfter;
      if (wait) setRetryUntil(Date.now() + wait * 1000);
    } finally {
      if (id === runId.current) setRunning(null);
    }
  };

  return (
    <section className="box" data-lab-optimize>
      <h2 className="box-h">Optimization</h2>
      <div className="tblwrap">
        <table className="tbl lab-dims">
          <thead><tr><th></th><th>Setting</th><th>From</th><th>To</th><th>Step</th><th>Values</th></tr></thead>
          <tbody>
            {[...new Set(settings.map((s) => s.group))].map((group) => <Fragment key={group}>
              <tr className="lab-dim-group"><th colSpan={6}>{group}</th></tr>
              {settings.filter((s) => s.group === group).map((s) => {
              const d = sel[s.path];
              return (
                <tr key={s.path} data-lab-dim={s.path}>
                  <td><input type="checkbox" aria-label={`Vary ${s.label}`} checked={!!d} onChange={(e) => toggle(s, e.target.checked)} /></td>
                  <td>{s.label}</td>
                  {(["from", "to", "step"] as const).map((k) => (
                    <td key={k}><span className="dfield">
                      <input type="number" aria-label={`${s.label} ${k}`} disabled={!d}
                        value={d ? d[k] : k === "step" ? s.step : s.current} onChange={(e) => edit(s.path, k, e.target.value)} />
                    </span></td>
                  ))}
                  <td className="lab-dim-values">{d ? valuesCount(d).toLocaleString("en-US") : <span className="cap">fixed</span>}</td>
                </tr>
              );
              })}
            </Fragment>)}
          </tbody>
        </table>
      </div>
      {tooBig && <p className="rnote">At most {MAX_VALUES.toLocaleString("en-US")} values per setting and {comboCap.toLocaleString("en-US")} combinations. Narrow the ranges.</p>}
      <div className="lab-row lab-optimize-run">
        <span className="cap">{dims.length ? `${combos.toLocaleString("en-US")} combinations` : COPY.tickOne}</span>
        {spec.portfolio && onIndividual && <label className="lab-check"><input type="checkbox" checked={individual} onChange={(e) => setIndividual(e.target.checked)} />Individual optimize</label>}
        <button type="button" className="dbtn primary" data-lab-action="optimize" disabled={disabled}
          onClick={() => { const s = withOptimize(spec, dims); run({ spec: s, go: () => (each ? onIndividual!(s) : onOptimize(s, split)), onRun, ticker, ts }); }}>Run optimization</button>
        <span className="cap">Variants tried this session: {tried.toLocaleString("en-US")}</span>
      </div>
      {portfolioIssues.map(p=><p className="rnote" key={p}>{p}</p>)}
      {tooLong && <p className="rnote">{COPY.tooLong}</p>}
      {running !== null && <><Loading text={`Optimizing… ${Math.floor((Date.now() - running) / 1000)} s`} /></>}
      {error !== null && <ErrorNotice error={error} market={market} instrumentLabel={instrumentLabel}
        onRetry={() => last.current && run(last.current)} />}
      {result && (result.kind === "lab_individual_optimization" ? <IndividualResults result={result} label={(p) => settings.find((s) => s.path === p)?.label ?? p} />
        : <LabOptimizeResultView result={result} spec={spec} ranSpec={last.current?.spec ?? spec} catalogue={catalogue} settings={settings} market={market} instrumentLabel={instrumentLabel} onApply={onApply} onRun={last.current?.onRun} ticker={last.current?.ticker} ts={last.current?.ts} />)}
      {/* kept but out of the way: closed until opened, with its options inside */}
      {onWalkforward && !spec.portfolio && <details className="lab-wf-fold" data-lab-wf-fold><summary>Walk-forward{" "}
        {/* hover / focus shows the help; a click on it does not open or close the section */}
        <span data-lab-wf-help onClick={(e) => e.preventDefault()}><HelpTip name="Walk-forward" text={WF_HELP} /></span></summary>
        <WalkForwardTab spec={spec} dates={dates} />
        <WalkForward dates={dates} spec={withOptimize(spec, dims)} blocked={tooLong || combos === 0 || tooBig || running !== null || retryUntil > 0}
        onTried={onTried} onRunning={setWalking}
        market={market} instrumentLabel={instrumentLabel} label={(p) => settings.find((s) => s.path === p)?.label ?? p} onRun={onWalkforward} /></details>}
    </section>
  );
}

function LabOptimizeResultView({ result: raw, spec, ranSpec, catalogue, settings, market, instrumentLabel, onApply, onRun, ticker = "", ts }: {
  result: LabOptimizeResult; spec: Spec; ranSpec: Spec; catalogue: Catalogue; settings: OptimizableSetting[]; market: SavedMarket; instrumentLabel?: string; onApply(spec: Spec): void;
  onRun?(spec: Spec): Promise<LabRunResult>; ticker?: string; ts?: TsContext;
}) {
  const result = withoutAtrOutOfOrder(raw, ranSpec);
  const { rank, dims } = result;
  const stats = rank.stats ?? [];
  const phases = result.split ? (["is", "oos"] as const) : [];
  const apply = (values: number[]) =>
    onApply(withCombination(spec, dims, values));
  const setting = (path: string) => settings.find((s) => s.path === path);
  const ranSettings = optimizablePaths(ranSpec, catalogue, useFormulaScope().infos); // "Now" = the spec that was optimized
  const label = (p: string) => setting(p)?.label ?? ranSettings.find((s) => s.path === p)?.label ?? p;
  const sheets = onRun ? { dims, ranSpec, label, onRun, ticker: ranSpec.portfolio?.universe.basket ?? ticker, ts: ts && { ...ts, catalogue } } : null;
  // the team's sheet layout (screen columns); with a held-back split the top rows keep their ranking / held-back columns
  const list = result.kind === "lab_optimization" && result.sheet ? optimizationList(result, ranSpec, label) : null;
  // With a split the backend ranks on the in-sample window and returns those values as is_*.
  const rankCol = (s: string) => (result.split && result.cols.includes(`is_${s}`) ? `is_${s}` : s);
  const rows = [
    { name: "Now", values: result.base, pct: null as number[] | null },
    ...rank.top3.map((c, i) => ({ name: `#${i + 1}`, values: result.picked[String(c.row)] ?? [], pct: c.pct })),
  ];
  return (
    <div data-lab-optimize-result>
      {/* the page title carries the simulated / not-a-book-method notice; the Results tab keeps the label and execution strip */}
      {isProvisional(market) && <ProvisionalStrip note={result.provisional_note} instrumentLabel={("instrument" in result ? result.instrument.label : undefined) ?? instrumentLabel} />}
      {"membership" in result && <p className="rnote">{result.reference.ticker} reference · {result.membership.note}</p>}
      {result.foreign?.map(f=><p className="cap" key={f.ticker}>{foreignDescription(f)}</p>)}
      {rank.eligible === 0 ? <p className="rnote" data-lab-no-eligible>{result.skipped > 0 && !result.table?.length
        ? "Every combination has Initial ATR × above Favour ATR ×. Keep the Initial ATR × range at or below the Favour ATR × range." : COPY.noEligible(rank.min_trades)}</p> : list && !result.split ? (
        <TopSheetRows list={list} nd={dims.length}
          rows={rows.map((r) => ({ name: r.name, best: !!r.pct, settings: dims.map((d, i) => (r.pct ? r.values[i] : ranSettings.find((s) => s.path === d.path)?.current) as number | null | undefined) }))}
          action={(name) => { const r = rows.find((x) => x.name === name)!; return <>
            {r.pct && r.values.length === result.cols.length && dims.every((d) => setting(d.path)) &&
              <button type="button" className="dbtn sm" aria-label={`Stats ${r.name}`} title="Put this setting into your rules and show its backtest stats" onClick={() => apply(r.values)}>Stats</button>}
            {sheets && r.pct && r.values.length === result.cols.length && <TradesheetButton {...sheets} values={r.values.slice(0, dims.length)} />}</>; }} />
      ) : (<>
        <div className="tblwrap">
          <table className="tbl ocmp">
            <thead>
              {result.split && (
                <tr>
                  <th colSpan={1 + dims.length + stats.length}></th>
                  <th colSpan={SPLIT_STATS.length}>Ranking period</th>
                  <th colSpan={SPLIT_STATS.length}>Held back · display only</th>
                  <th></th>
                </tr>
              )}
              <tr>
                <th></th>
                {dims.map((d) => <th className="n" key={d.path}>{setting(d.path)?.label ?? d.path}</th>)}
                {stats.map((s) => <th className="n" key={s}>{RANK_LABELS[s] ?? s}</th>)}
                {phases.map((ph) => SPLIT_STATS.map(([k, l]) => <th className="n" key={`${ph}_${k}`}>{l}</th>))}
                <th></th>
              </tr>
            </thead>
            <tbody>
              {rows.map((r) => (
                <tr key={r.name}>
                  <td>{r.name}</td>
                  {dims.map((d, i) => <td className="n" key={d.path}>{dimFmt(r.pct ? r.values[i] : ranSettings.find((s) => s.path === d.path)?.current)}</td>)}
                  {stats.map((s) => {
                    const x = colValue(result, r.values, rankCol(s));
                    return <td className={tone(x)} key={s}>{fmt(s, x)}</td>;
                  })}
                  {phases.map((ph) => SPLIT_STATS.map(([k]) => { const x = colValue(result, r.values, `${ph}_${k}`); return <td className={k === "trades" ? "n" : tone(x)} key={`${ph}_${k}`}>{fmt(k, x)}</td>; }))}
                  <td>{r.pct && r.values.length === result.cols.length && dims.every((d) => setting(d.path)) &&
                    <button type="button" className="dbtn sm" aria-label={`Stats ${r.name}`} title="Put this setting into your rules and show its backtest stats" onClick={() => apply(r.values)}>Stats</button>}
                    {sheets && r.pct && r.values.length === result.cols.length && <TradesheetButton {...sheets} values={r.values.slice(0, dims.length)} />}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </>)}
      {sheets && result.table && <TradesheetDownloads {...sheets} table={result.table} />}
      {result.kind === "lab_optimization" && result.sheet && result.sheet_cols && <div className="lab-row">
        <button type="button" className="dbtn sm" data-lab-action="optimize-sheet" title="AmiBroker-style optimization workbook: Rules and every combination, sorted on CAR/MDD"
          onClick={() => { const ctx = { ranSpec, label, group: (p: string) => setting(p)?.group ?? ranSettings.find((s) => s.path === p)?.group, instrumentLabel, rule: ruleOf(ranSpec, catalogue), rules: ruleLines(ranSpec, catalogue, result.tf) };
            const book = optimizationWorkbook(result, ctx); if (book) saveBytes(xlsx(book), sheetFileName(result, ctx), XLSX_TYPE); }}>Download optimization sheet</button>
      </div>}
      {list ? <SheetList list={list} nd={dims.length}
        excel={sheets ? (vals) => <TradesheetButton {...sheets} values={vals} /> : undefined} />
        : <AllResults result={result} label={label}
          downloadName={result.kind === "lab_portfolio_optimization" ? `portfolio-optimization-${result.from}-${result.to}.xlsx` : undefined}
          downloadRules={result.kind === "lab_portfolio_optimization" ? { name: "Rules", layout: "form", rows: [
            ...rulesSheet({ ...ts, tf: result.tf ?? "D", spec: ranSpec, own: ranSpec, catalogue }, { instrument: { ticker: result.portfolio.universe.basket ?? "Custom list" }, from: result.from, to: result.to }),
            [], ["Portfolio"], ["Initial equity", result.money.capital], ["Maximum open positions", result.portfolio.max_open],
            [], ["Optimization ranges"], ...dims.map((d) => [label(d.path), d.values.join(", ")]),
          ] } : undefined}
          excel={sheets ? (row) => <TradesheetButton {...sheets} values={row.slice(0, dims.length) as number[]} /> : undefined} />}
    </div>
  );
}

const tableShow = (k: string, v: number | null) => (TABLE_PCT.has(k) ? pct(v, 2) : k === "trades" ? int(v) : num(v));
const BEST_COLS = ["total_return", "cagr", "max_dd", "sharpe", "trades"];

/** Individual optimize: each symbol's best setting (the optimizer's #1), its full table on request, notes and the Info log. */
function IndividualResults({ result, label }: { result: IndividualOptimizeResult; label(path: string): string }) {
  const nd = result.dims.length, shown = BEST_COLS.filter((k) => result.cols.includes(k));
  const best = (r: number[], k: string) => r[result.cols.indexOf(k)] ?? null;
  return (
    <div data-lab-optimize-result data-lab-individual>
      <ServerLabel text={result.label} />
      <p className="cap">{result.universe.symbols.toLocaleString("en-US")} symbols · {result.combos.toLocaleString("en-US")} combinations each · best = #1 of the optimizer's ranking</p>
      <div className="tblwrap">
        <table className="tbl ocmp">
          <thead><tr><th>Symbol</th>{result.dims.map((d) => <th className="n" key={d.path}>{label(d.path)}</th>)}{shown.map((k) => <th className="n" key={k}>{TABLE_LABELS[k] ?? RANK_LABELS[k] ?? k}</th>)}<th className="n">Eligible</th></tr></thead>
          <tbody>{result.results.map((r) => (
            <tr key={r.ticker} data-lab-individual-row={r.ticker}>
              <td>{r.ticker}</td>
              {r.skipped ? <td colSpan={nd + shown.length + 1} className="cap">Skipped: {r.skipped}</td> : r.best ? <>
                {result.dims.map((d, i) => <td className="n" key={d.path}>{dimFmt(r.best![i])}</td>)}
                {shown.map((k) => { const v = best(r.best!, k); return <td key={k} className={k === "trades" ? "n" : tone(v)}>{tableShow(k, v)}</td>; })}
                <td className="n">{int(r.eligible)}</td>
              </> : <td colSpan={nd + shown.length + 1} className="cap">No combination with at least {int(r.min_trades)} trades</td>}
            </tr>
          ))}</tbody>
        </table>
      </div>
      {result.results.filter((r) => r.table && result.table_cols).map((r) => <div key={r.ticker} className="lab-individual-table">
        <AllResults result={{ dims: result.dims, table: r.table, table_cols: result.table_cols, split: null }} label={label} title={`${r.ticker} · all results`} total={r.table_rows} />
      </div>)}
      <ul className="cap lab-individual-notes">{result.notes.map((n) => <li key={n}>{n}</li>)}</ul>
    </div>
  );
}

/** AmiBroker's optimization result list: every combination, click a header to sort. Collapsed until asked for. */
const COUNT_COLS = new Set(["No.", "# Trades", "# of winners", "# of losers"]);
/** The team's AmiBroker optimization sheet on the page: every combination with AmiBroker's columns, the settings and the team's
 *  derived columns (same as the download), sorted on CAR/MDD; a header click sorts, as in AmiBroker's result list. */
type SheetListData = NonNullable<ReturnType<typeof optimizationList>>;
/** A sheet cell on the page: counts as integers, settings as set, the rest with two decimals; class "n" or the sign tone. */
const sheetCell = ({ head, settingsAt: s0 }: SheetListData, nd: number) => {
  const plain = (k: number) => COUNT_COLS.has(head[k]) || (k >= s0 && k < s0 + nd); // settings sit after the AmiBroker columns
  return { cls: (k: number, v: number | null) => (plain(k) ? "n" : tone(v)),
    show: (k: number, v: number | null) => (v === null ? "" : COUNT_COLS.has(head[k]) ? int(v) : k >= s0 && k < s0 + nd ? dimFmt(v) : num(v)) };
};
/** Now / #1 / #2 / #3 with the sheet's screen columns: each row is the result-list row of its settings ("Now" off the grid: settings only). */
function TopSheetRows({ list, nd, rows, action }: { list: SheetListData; nd: number; rows: { name: string; settings: (number | null | undefined)[]; best: boolean }[];
  action(name: string): ReactNode }) {
  const { head, shown, settingsAt: s0 } = list, { cls, show } = sheetCell(list, nd);
  return (
    <div className="tblwrap">
      <table className="tbl ocmp" data-lab-optimize-top>
        <thead><tr><th></th>{shown.map((k) => <th className="n" key={k}>{head[k]}</th>)}<th></th></tr></thead>
        <tbody>{rows.map((r) => {
          const hit = list.rows.find((lr) => r.settings.every((v, i) => lr[s0 + i] === v));
          return <tr key={r.name}><td>{r.name}</td>
            {shown.map((k) => { const v = k >= s0 && k < s0 + nd ? r.settings[k - s0] ?? null : hit?.[k] ?? null; return <td key={k} className={cls(k, v)}>{show(k, v)}</td>; })}
            <td>{action(r.name)}</td></tr>;
        })}</tbody>
      </table>
    </div>
  );
}

function SheetList({ list, nd, excel }: { list: ReturnType<typeof optimizationList>; nd: number; excel?(values: number[]): ReactNode }) {
  const [sort, setSort] = useState<{ col: number; dir: 1 | -1 } | null>(null);
  const [all, setAll] = useState(false);
  if (!list) return null;
  const { head, rows, settingsAt: s0, shown: cols } = list, { cls, show } = sheetCell(list, nd);
  const order = sort === null ? rows : [...rows].sort((a, b) => {
    const x = a[sort.col], y = b[sort.col];
    return x === y ? 0 : x === null ? 1 : y === null ? -1 : (x - y) * sort.dir;
  });
  const shown = all ? order : order.slice(0, PAGE);
  const by = (i: number) => setSort((s) => (s?.col === i ? { col: i, dir: s.dir === 1 ? -1 : 1 } : { col: i, dir: i === 0 ? 1 : -1 }));
  return (
    <div className="lab-opt-all" data-lab-optimize-sheet-list>
      <h4 className="lab-opt-sheet-h">Optimization result list <small>{rows.length.toLocaleString("en-US")} combinations</small></h4>
      <div className="tblwrap">
        <table className="tbl ocmp lab-opt-all-table">
          <thead><tr>{cols.map((i) => (
            <th key={i} className={`n${sort?.col === i ? " on" : ""}`} aria-sort={sort?.col === i ? (sort.dir === 1 ? "ascending" : "descending") : "none"}>
              <button type="button" className="lab-sort" onClick={() => by(i)}>{head[i]}{sort?.col === i ? (sort.dir === 1 ? " ▲" : " ▼") : ""}</button>
            </th>
          ))}{excel && <th>Tradesheet</th>}</tr></thead>
          <tbody>{shown.map((r) => (
            <tr key={r[0]}>{cols.map((k) => <td key={k} className={cls(k, r[k])}>{show(k, r[k])}</td>)}
              {excel && <td>{excel(r.slice(s0, s0 + nd) as number[])}</td>}</tr>
          ))}</tbody>
        </table>
      </div>
      {!all && rows.length > PAGE && <button type="button" className="dbtn sm" onClick={() => setAll(true)}>Show all {rows.length.toLocaleString("en-US")}</button>}
    </div>
  );
}

function AllResults({ result, label, title = "All results", total, excel, downloadName, downloadRules }: {
  result: Pick<LabOptimizeResult, "dims" | "table" | "table_cols" | "split"> & { money?: { capital: number } }; label(path: string): string; title?: string;
  /** Rows the server had before capping the list (Individual optimize). */
  total?: number;
  /** A last column per row, e.g. its tradesheet download. */
  excel?(row: (number | null)[]): ReactNode;
  downloadName?: string;
  downloadRules?: Sheet;
}) {
  const [open, setOpen] = useState(!!downloadName);
  const [all, setAll] = useState(false);
  const [sort, setSort] = useState<{ col: number; dir: 1 | -1 }>({ col: 0, dir: 1 });
  const { table, table_cols: names } = result;
  if (!table || !names) return null;
  const nd = result.dims.length, capital = result.money?.capital, ti = names.indexOf("total_return");
  type Col = { label: string; get(r: (number | null)[], i: number): number | null; show(v: number | null): string; signed: boolean; percent?: boolean };
  const metric = (k: string, j: number): Col => ({ label: TABLE_LABELS[k] ?? k, get: (r) => r[nd + j], signed: !UNSIGNED.has(k),
    show: (v) => tableShow(k, v), percent: TABLE_PCT.has(k) });
  const cols: Col[] = [
    { label: "No.", get: (_, i) => i + 1, show: int, signed: false },
    // AmiBroker's Net Profit is money: ending minus initial capital = capital × Net %.
    ...(capital && ti >= 0 ? [{ label: "Net Profit", get: (r: (number | null)[]) => (typeof r[nd + ti] === "number" ? r[nd + ti]! * capital : null), show: (v: number | null) => num(v), signed: true }] : []),
    ...names.map(metric),
    ...result.dims.map((d, i): Col => ({ label: label(d.path), get: (r) => r[i], show: dimFmt, signed: false })),
  ];
  const c = cols[sort.col] ?? cols[0];
  const order = table.map((_, i) => i).sort((a, b) => {
    const x = c.get(table[a], a), y = c.get(table[b], b);
    return x === y ? a - b : x === null ? 1 : y === null ? -1 : (x - y) * sort.dir; // gaps last either way
  });
  const shown = all ? order : order.slice(0, PAGE);
  const by = (i: number) => setSort((s) => (s.col === i ? { col: i, dir: s.dir === 1 ? -1 : 1 } : { col: i, dir: i === 0 ? 1 : -1 }));
  return (
    <div className="lab-opt-all" data-lab-optimize-all>
      {downloadName && <div className="lab-row"><button type="button" className="dbtn sm" data-lab-action="optimize-sheet" onClick={() => {
        const rows = order.map((i) => cols.map((col) => {
          const v = col.get(table[i], i);
          return col.percent && v !== null ? v * 100 : v;
        }));
        saveBytes(xlsx([...(downloadRules ? [downloadRules] : []), { name: "Optimization", rows: [cols.map((col) => col.label), ...rows], autoFilter: true }]), downloadName, XLSX_TYPE);
      }}>Download optimization sheet</button></div>}
      <button type="button" className="dbtn sm" aria-expanded={open} onClick={() => setOpen(!open)}>
        {open ? "▾" : "▸"} {title} · {table.length.toLocaleString("en-US")}{total && total > table.length ? ` of ${total.toLocaleString("en-US")}` : ""} combinations
      </button>
      {open && <>
        <div className="tblwrap">
          <table className="tbl ocmp lab-opt-all-table">
            <thead><tr>{cols.map((col, i) => (
              <th key={col.label + i} className={`n${i === sort.col ? " on" : ""}`} aria-sort={i === sort.col ? (sort.dir === 1 ? "ascending" : "descending") : "none"}>
                <button type="button" className="lab-sort" onClick={() => by(i)}>{col.label}{i === sort.col ? (sort.dir === 1 ? " ▲" : " ▼") : ""}</button>
              </th>
            ))}{excel && <th>Tradesheet</th>}</tr></thead>
            <tbody>{shown.map((i) => (
              <tr key={i}>{cols.map((col, k) => { const v = col.get(table[i], i); return <td key={k} className={col.signed ? tone(v) : "n"}>{col.show(v)}</td>; })}{excel && <td>{excel(table[i])}</td>}</tr>
            ))}</tbody>
          </table>
        </div>
        {!all && table.length > PAGE && <button type="button" className="dbtn sm" onClick={() => setAll(true)}>Show all {table.length.toLocaleString("en-US")}</button>}
      </>}
    </div>
  );
}
