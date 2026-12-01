import { useEffect, useMemo, useRef, useState } from "react";
import { screen, type ScreenResult } from "./client";
import { shortName } from "./catalogue";
import { DateField, dayFirst } from "./DateField";
import { ResultTable, text, type Cell, type Fmt } from "./Explore";
import { DASH, int, num } from "./format";
import { NodeEditor } from "./NodeEditor";
import { OperandEditor } from "./OperandEditor";
import { amibrokerChoices } from "./ParamsDialog";
import { words } from "./PlainRules";
import { scratchList } from "./PortfolioPanel";
import { operandLabel } from "./spec-model";
import type { InstrumentOption } from "./instruments";
import type { Catalogue, Operand, RuleNode, SavedMarket, SeriesOperand } from "./types";
import { ErrorNotice, Segmented } from "./ui";
import "./explore.css";
import "./screener.css";

/** Stock screener (TradingView's Screener, AmiBroker's Exploration on the last bar): one row per watchlist stock on the screen
 *  date, a column set of indicator values, and filters written as the strategy builder's rule conditions. */
const S = (s: string, p?: Record<string, number>, out?: string): SeriesOperand => ({ s, ...(p ? { p } : {}), ...(out ? { out } : {}) });
const RSI = S("rsi", { length: 14, variant: 2 }), CLOSE = S("close"), CHG = S("roc", { length: 1, variant: 0 });
type Column = { name?: string; o: Operand };
type SetId = "overview" | "performance" | "technicals";
const col = (name: string, o: Operand): Column => ({ name, o });
export const COLUMN_SETS: Record<SetId, Column[]> = {
  overview: [col("Close", CLOSE), col("Chg %", CHG), col("Volume", S("volume")), col("Rel vol 10", S("rvol", { length: 10, variant: 0 })),
    col("RSI 14", RSI), col("ATR % 14", S("natr", { length: 14 })), col("Tech rating", S("tech_ratings", undefined, "all"))],
  performance: [col("Close", CLOSE), col("Chg %", CHG), col("Perf % 1W", S("roc", { length: 5, variant: 0 })), col("Perf % 1M", S("roc", { length: 21, variant: 0 })),
    col("Perf % 3M", S("roc", { length: 63, variant: 0 })), col("Perf % 6M", S("roc", { length: 126, variant: 0 })), col("Perf % 1Y", S("roc", { length: 252, variant: 0 })),
    col("52W high", S("highest", { length: 252 })), col("52W low", S("lowest", { length: 252 }))],
  technicals: [col("Tech rating", S("tech_ratings", undefined, "all")), col("MA rating", S("tech_ratings", undefined, "ma")), col("Osc rating", S("tech_ratings", undefined, "osc")),
    col("RSI 14", RSI), col("Mom 10", S("mom", { length: 10, variant: 0 })), col("CCI 20", S("cci", { length: 20 })),
    col("Stoch %K 14,3,3", S("stoch", { k: 14, smooth_k: 3, d: 3, variant: 0 }, "k")), col("Stoch %D 14,3,3", S("stoch", { k: 14, smooth_k: 3, d: 3, variant: 0 }, "d")),
    col("MACD 12,26", S("macd", { fast: 12, slow: 26, signal: 9 }, "macd")), col("MACD signal 9", S("macd", { fast: 12, slow: 26, signal: 9 }, "signal")),
    col("ADX 14", S("dmi", { di_length: 14, adx_smoothing: 14 }, "adx")), col("ATR 14", S("atr", { length: 14 }))],
};
const SET_LABELS: { value: SetId; label: string }[] = [{ value: "overview", label: "Overview" }, { value: "performance", label: "Performance" }, { value: "technicals", label: "Technicals" }];
const cond = (lhs: Operand, op: string, rhs: Operand): RuleNode => ({ lhs, op, rhs });
const v = (value: number): Operand => ({ value });
/** Ready-made screens: technical only (prices and volume; no fundamentals are in the data). */
export const SCREENS: { id: string; label: string; filters: RuleNode[] }[] = [
  { id: "all", label: "All stocks", filters: [] },
  { id: "oversold", label: "RSI oversold", filters: [cond(RSI, "<", v(30))] },
  { id: "overbought", label: "RSI overbought", filters: [cond(RSI, ">", v(70))] },
  { id: "above200", label: "Above 200-day average", filters: [cond(CLOSE, ">", S("sma", { length: 200 }))] },
  { id: "high52", label: "New 52-week high", filters: [cond(S("high"), ">=", S("highest", { length: 252 }))] },
  { id: "low52", label: "New 52-week low", filters: [cond(S("low"), "<=", S("lowest", { length: 252 }))] },
  { id: "volume", label: "Volume spike", filters: [cond(S("rvol", { length: 20, variant: 0 }), ">", v(2))] },
  { id: "golden", label: "Golden cross", filters: [cond(S("sma", { length: 50 }), "crosses_above", S("sma", { length: 200 }))] },
  { id: "strong", label: "Strong buy rating", filters: [cond(S("tech_ratings", undefined, "all"), ">", v(0.5))] },
];
const NEW_FILTER = cond(RSI, "<", v(30)), NEW_COLUMN: Operand = S("sma", { length: 20 });

/** TradingView's rating words for a value from −1 to 1. */
export const ratingWord = (x: number) => (x > 0.5 ? "Strong buy" : x > 0.1 ? "Buy" : x >= -0.1 ? "Neutral" : x >= -0.5 ? "Sell" : "Strong sell");
const rating: Fmt = (x) => (typeof x === "number" ? `${num(x, 2)} ${ratingWord(x)}` : DASH);
const value: Fmt = (x) => num(x, 2), whole: Fmt = (x) => int(x);
/** Colour for direction: a change or momentum below / above 0, a rating's Buy / Sell side (TradingView's ±0.1 neutral band). */
const SIGNED = new Set(["roc", "change", "mom"]);
const toneOf = (columns: Column[]) => (v: Cell, col: number): "up" | "down" | undefined => {
  const s = col > 0 ? (columns[col - 1]?.o as SeriesOperand).s : undefined;
  if (typeof v !== "number" || !s) return undefined;
  const band = s === "tech_ratings" ? 0.1 : SIGNED.has(s) ? 0 : null;
  return band === null ? undefined : v > band ? "up" : v < -band ? "down" : undefined;
};
const fmtOf = (o: Operand): Fmt => { const s = (o as SeriesOperand).s; return s === "volume" ? whole : s === "tech_ratings" ? rating : value; };
/** A choice the user did not set is AmiBroker's (the lab default since 30-11-2026), as a new rule's. */
function withDefaults(o: Operand, cat: Catalogue): Operand {
  const r = o as SeriesOperand, ind = typeof r.s === "string" ? cat.indicators.find((i) => i.id === r.s) : undefined;
  const ab = ind ? amibrokerChoices(ind) : {};
  return ind && Object.keys(ab).length ? { ...r, p: { ...ab, ...r.p } } : o;
}
function columnName(c: Column, cat: Catalogue): string {
  if (c.name) return c.name;
  const r = c.o as SeriesOperand, ind = cat.indicators.find((i) => i.id === r.s);
  return ind ? operandLabel(c.o, cat).replace(ind.name, shortName(ind)) : operandLabel(c.o, cat);
}

/** The chart's instrument for a watchlist symbol: the same ticker, else that stock's NSE 500, NIFTY 50 or any basket copy. */
export function chartTickerOf(options: readonly InstrumentOption[], symbol: string): string | undefined {
  const ok = options.filter((o) => !o.disabled), same = ok.find((o) => o.ticker === symbol);
  if (same) return same.ticker;
  const copies = ok.filter((o) => o.ticker.endsWith(`:${symbol}`));
  return (copies.find((o) => o.ticker.startsWith("basket:nse500:")) ?? copies.find((o) => o.ticker.startsWith("basket:nifty50:")) ?? copies[0])?.ticker;
}

type Saved = { universe: string; to: string; set: SetId; extra: Operand[]; filters: RuleNode[]; screen: string };
const KEY = "sv.lab.screener.v1";
function restore(): Partial<Saved> { try { return JSON.parse(localStorage.getItem(KEY) ?? "{}") as Partial<Saved>; } catch { return {}; } }

/** `chartTicker`: the chart's instrument for a list's symbol (lists name a stock ADANIENT, the chart basket:nse500:ADANIENT),
 *  undefined when the chart has no such stock; `onOpen` receives that instrument. */
export interface ScreenerProps { catalogue: Catalogue; market: SavedMarket; chartTicker?(symbol: string): string | undefined; onOpen?(ticker: string): void }

export function ScreenerPanel({ catalogue: cat, market, chartTicker, onOpen }: ScreenerProps) {
  const lists = useMemo(() => (cat.portfolio?.baskets ?? []).filter((b) => b.supported !== false && !scratchList(b.label ?? b.id)), [cat]);
  const groups = useMemo(() => {
    const by = new Map<string, typeof lists>();
    for (const b of lists) { const g = b.database ?? "Vault lists"; by.set(g, [...(by.get(g) ?? []), b]); }
    return [...by.entries()].sort(([a], [b]) => Number(a !== "Vault lists") - Number(b !== "Vault lists") || a.localeCompare(b))
      .map(([g, bs]) => [g, bs.sort((x, y) => (x.label ?? x.id).localeCompare(y.label ?? y.id))] as const);
  }, [lists]);
  const first = useRef(restore()).current;
  const [universe, setUniverse] = useState(() => lists.some((b) => b.id === first.universe) ? first.universe! : (lists.find((b) => b.id === "nifty50_cp") ?? lists[0])?.id ?? "");
  const [to, setTo] = useState(first.to ?? "");
  const [set, setSet] = useState<SetId>(first.set && first.set in COLUMN_SETS ? first.set : "overview");
  const [extra, setExtra] = useState<Operand[]>(first.extra ?? []);
  const [filters, setFilters] = useState<RuleNode[]>(first.filters ?? []);
  const [screenId, setScreenId] = useState(first.screen ?? "all");
  const [editing, setEditing] = useState<{ kind: "filter" | "column"; i: number } | null>(null);
  const [result, setResult] = useState<{ r: ScreenResult; columns: Column[] } | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<unknown>(null);
  const columns = useMemo(() => [...COLUMN_SETS[set], ...extra.map((o) => ({ o }))].map((c) => ({ ...c, o: withDefaults(c.o, cat) })), [set, extra, cat]);
  const key = JSON.stringify([universe, to, columns.map((c) => c.o), filters]);
  useEffect(() => { try { localStorage.setItem(KEY, JSON.stringify({ universe, to, set, extra, filters, screen: screenId } satisfies Saved)); } catch { /* per-viewer convenience only */ } }, [universe, to, set, extra, filters, screenId]);

  // re-screen on every change, as TradingView does; a later answer replaces an earlier one, never the reverse
  const ask = useRef(0);
  const run = () => {
    if (!universe) return;
    const n = ++ask.current, cols = columns;
    setBusy(true); setError(null);
    screen(market, { universe, columns: cols.map((c) => c.o), filters, to: to || undefined })
      .then((r) => { if (n === ask.current) setResult({ r, columns: cols }); }, (e) => { if (n === ask.current) setError(e); })
      .finally(() => { if (n === ask.current) setBusy(false); });
  };
  useEffect(() => { const t = setTimeout(run, 450); return () => clearTimeout(t); }, [key, market]); // eslint-disable-line react-hooks/exhaustive-deps

  const pickScreen = (id: string) => { const s = SCREENS.find((x) => x.id === id); if (!s) return; setScreenId(id); setFilters(s.filters.map((f) => structuredClone(f))); setEditing(null); };
  const setFilter = (i: number, n: RuleNode) => { setFilters(filters.map((f, k) => (k === i ? n : f))); setScreenId(""); };
  const dropFilter = (i: number) => { setFilters(filters.filter((_, k) => k !== i)); setScreenId(""); setEditing(null); };
  const addFilter = () => { setFilters([...filters, structuredClone(NEW_FILTER)]); setScreenId(""); setEditing({ kind: "filter", i: filters.length }); };
  const addColumn = () => { setExtra([...extra, NEW_COLUMN]); setEditing({ kind: "column", i: extra.length }); };
  const dropColumn = (i: number) => { setExtra(extra.filter((_, k) => k !== i)); setEditing(null); };
  const picked = lists.find((b) => b.id === universe), listName = picked?.label ?? picked?.id ?? universe;
  const table = useMemo(() => result && {
    header: ["Symbol", ...result.columns.map((c) => columnName(c, cat))],
    fmt: [text, ...result.columns.map((c) => fmtOf(c.o))],
    rows: result.r.rows as Cell[][],
  }, [result, cat]);
  const caps = { leaves: false, nodes: false, top: false };

  if (!lists.length) return <p className="box empty">The screener runs on a market's watchlists; this market has none.</p>;
  return (
    <section className="box lab-explore lab-screener" data-lab-screener>
      <div className="lab-explore-body">
        <div className="lab-row">
          <label className="dfield">Watchlist
            <select aria-label="Watchlist" value={universe} onChange={(e) => setUniverse(e.target.value)}>
              {groups.map(([g, bs]) => <optgroup key={g} label={g}>{bs.map((b) => <option key={b.id} value={b.id}>{b.label ?? b.id} ({int(b.members)})</option>)}</optgroup>)}
            </select>
          </label>
          <DateField label="As of" value={to} onChange={setTo} title="The screen date; blank is each list's latest quote" />
          <button type="button" className="dbtn" data-lab-screen-refresh disabled={busy} onClick={run}>{busy ? "Screening…" : "Refresh"}</button>
        </div>
        <div className="lab-screen-presets" role="group" aria-label="Screens">
          {SCREENS.map((s) => <button key={s.id} type="button" className={`lab-screen-preset${screenId === s.id ? " on" : ""}`} aria-pressed={screenId === s.id} onClick={() => pickScreen(s.id)}>{s.label}</button>)}
        </div>
        <div className="lab-chips lab-screen-filters" role="group" aria-label="Filters">
          <span className="lab-screen-h">Filters</span>
          {filters.map((f, i) => <span key={i} className={`chip${editing?.kind === "filter" && editing.i === i ? " on" : ""}`} data-lab-screen-filter>
            <button type="button" className="lab-chip-open" onClick={() => setEditing(editing?.kind === "filter" && editing.i === i ? null : { kind: "filter", i })}>{words(f, cat).text}</button>
            <button type="button" aria-label={`Remove filter ${i + 1}`} onClick={() => dropFilter(i)}>×</button>
          </span>)}
          {!filters.length && <span className="cap">None: every stock in the list.</span>}
          <button type="button" className="dbtn sm" data-lab-screen-add-filter onClick={addFilter}>+ Filter</button>
        </div>
        {editing?.kind === "filter" && filters[editing.i] && <div className="lab-screen-edit" data-lab-screen-editor>
          <NodeEditor node={filters[editing.i]} onChange={(n) => setFilter(editing.i, n)} catalogue={cat} side="entry" top={false} switchable={false} caps={caps} label={`Filter ${editing.i + 1}`} />
          <button type="button" className="dbtn sm" onClick={() => setEditing(null)}>Done</button>
        </div>}
        <div className="lab-chips lab-screen-columns" role="group" aria-label="Columns">
          <span className="lab-screen-h">Columns</span>
          <Segmented<SetId> label="Column set" value={set} options={SET_LABELS} onChange={(x) => { setSet(x); setEditing(null); }} />
          {extra.map((o, i) => <span key={i} className={`chip${editing?.kind === "column" && editing.i === i ? " on" : ""}`} data-lab-screen-column>
            <button type="button" className="lab-chip-open" onClick={() => setEditing(editing?.kind === "column" && editing.i === i ? null : { kind: "column", i })}>{columnName({ o: withDefaults(o, cat) }, cat)}</button>
            <button type="button" aria-label={`Remove column ${columnName({ o }, cat)}`} onClick={() => dropColumn(i)}>×</button>
          </span>)}
          <button type="button" className="dbtn sm" data-lab-screen-add-column onClick={addColumn}>+ Column</button>
        </div>
        {editing?.kind === "column" && extra[editing.i] && <div className="lab-screen-edit" data-lab-screen-editor>
          <OperandEditor operand={extra[editing.i]} side="entry" catalogue={cat} heldOk={false} label="Column" onChange={(o) => setExtra(extra.map((x, k) => (k === editing.i ? o : x)))}
            renderNode={(node, change, label) => <NodeEditor node={node} onChange={change} label={label} catalogue={cat} side="entry" top={false} caps={caps} />} />
          <button type="button" className="dbtn sm" onClick={() => setEditing(null)}>Done</button>
        </div>}
        {error ? <ErrorNotice error={error} market={market} onRetry={run} /> : null}
        {result && table && <>
          <p className="cap lab-screen-summary" data-lab-screen-summary>
            <b>{listName}</b> · {dayFirst(result.r.date)} · {int(result.r.symbols)} screened · <b className="lab-screen-match">{int(result.r.rows.length)} match</b>{busy ? " · updating…" : ""}
            <span className="lab-screen-note">{result.r.membership.note}</span>
          </p>
          {!!result.r.missing.length && <p className="cap" data-lab-screen-missing>No quote on {dayFirst(result.r.date)}: {result.r.missing.slice(0, 12).join(", ")}{result.r.missing.length > 12 ? ` and ${result.r.missing.length - 12} more` : ""}.</p>}
          {!!result.r.refused.length && <p className="cap" data-lab-screen-refused>Not screened: {result.r.refused.slice(0, 8).map((r) => `${r.ticker} (${r.reason})`).join("; ")}{result.r.refused.length > 8 ? ` and ${result.r.refused.length - 8} more` : ""}.</p>}
          <ResultTable name="screen" {...table} sheet="Screener" file={`Screener ${listName} ${dayFirst(result.r.date)}.xlsx`} count={false} tone={toneOf(result.columns)}
            symbolLink={onOpen && chartTicker ? (s) => { const t = chartTicker(s); return t ? () => onOpen(t) : undefined; } : undefined} />
          <p className="cap" role="note">{result.r.notes.join(" ")}</p>
        </>}
        {!result && busy && <p className="cap">Screening {listName}…</p>}
      </div>
    </section>
  );
}
