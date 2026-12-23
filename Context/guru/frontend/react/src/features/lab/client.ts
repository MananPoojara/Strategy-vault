import { ApiError } from "../../services/api";
import { parseFormulaInfo } from "./formula";
import type {
  Catalogue, DateSet, DateWindow, EngineStatus, FormulaInfo, IndicatorDraft, SavedIndicator, ForeignDisclosure, IndividualOptimizeResult, Provisional, FidelityResult, InstrumentsResponse, LabErrorFields, LabStrategy, OptimizeResult,
  PublishedStrategy, PortfolioSpec, PortfolioRunResult, PortfolioOptimizeResult, LabRunResult, LabOptimizeResult, RunResult, SavedMarket, SeriesResponse, Spec, StrategyDraft, StrategyStatus, TemplateResponse,
  TemplatesResponse, TickerRow, WalkforwardOptions, WalkforwardResult, Operand, RuleNode,
} from "./types";

export class LabError extends ApiError implements LabErrorFields {
  constructor(
    message: string, status: number,
    readonly kind: LabErrorFields["kind"],
    readonly engineStatus?: EngineStatus, readonly label?: string,
    readonly provisionalNote?: string, readonly retryAfter?: number, readonly read = false,
  ) {
    super(message, status);
    this.name = "LabError";
  }
}

export const engineBase = (m: SavedMarket) => (m === "in" ? "/api/in" : m === "us" ? "/api/us" : "/api/gl");

/** Same rules as apiJson (same-origin cookie, /api/ only) plus engine error fields, Retry-After and 204. */
export async function labRequest<T>(path: string, init: RequestInit = {}): Promise<T> {
  if (!path.startsWith("/api/")) throw new Error("Only same-origin application API requests are supported.");
  const response = await fetch(path, { ...init, credentials: "same-origin", headers: { Accept: "application/json", ...init.headers } });
  if (response.status === 204) return null as T;
  let body: Record<string, unknown> | null = null;
  try { body = (await response.json()) as Record<string, unknown>; } catch { /* non-JSON: keep the status */ }
  if (!response.ok) {
    const engineStatus = typeof body?.status === "string" ? (body.status as EngineStatus) : undefined;
    const header = Number(response.headers.get("Retry-After"));
    const retryAfter = header > 0 ? header : response.status === 429 ? 5 : undefined;
    throw new LabError(
      typeof body?.error === "string" ? body.error : `Request failed (${response.status}).`, response.status,
      path.startsWith("/api/app/") ? "auth" : engineStatus ? "engine" : "gateway",
      engineStatus, typeof body?.label === "string" ? body.label : undefined,
      typeof body?.provisional_note === "string" ? body.provisional_note : undefined, retryAfter,
      (init.method ?? "GET").toUpperCase() === "GET",
    );
  }
  if (body === null) throw new LabError("The server returned an unreadable response.", response.status, "gateway");
  return body as T;
}

// The gateway shares 4 read slots; never queue more than that from one page.
let active = 0;
const waiting: (() => void)[] = [];
async function slot<T>(task: () => Promise<T>): Promise<T> {
  while (active >= 4) await new Promise<void>((resolve) => waiting.push(resolve));
  active++;
  try { return await task(); } finally { active--; waiting.shift()?.(); }
}

type QueryValue = string | number | null | undefined;
const qs = (params: Record<string, QueryValue>) =>
  new URLSearchParams(Object.entries(params).filter(([, v]) => v !== undefined && v !== null && v !== "").map(([k, v]) => [k, String(v)])).toString();
const engine = <T>(m: SavedMarket, path: string, params: Record<string, QueryValue> = {}) => {
  const query = qs(params);
  return slot(() => labRequest<T>(`${engineBase(m)}/${path}${query ? `?${query}` : ""}`));
};

const cache = new Map<string, Promise<unknown>>();
function cached<T>(key: string, load: () => Promise<T>): Promise<T> {
  if (!cache.has(key)) cache.set(key, load().catch((error) => { cache.delete(key); throw error; }));
  return cache.get(key) as Promise<T>;
}
export const clearLabCache = () => cache.clear();

export interface RunQuery { ticker: string; from?: string; to?: string; cost?: number; slippage?: number; /** AmiBroker Periodicity: W/M/… backtests on period bars (one instrument or a portfolio; nD one instrument only); unset = daily */ tf?: string }

export const catalogue = (m: SavedMarket) => cached(`cat:${engineBase(m)}`, () => engine<Catalogue>(m, "lab/catalogue"));
/** A formula chip sends `formula` and `name` instead of `id`, and its Params as `<Param>=<value>` (custom indicators contract §2). */
/** `breadth`: the C&P list a breadth indicator counts (the strategy's execution.breadth), so the chart shows what the test reads. */
export function series(m: SavedMarket, q: { id: string; ticker: string; tf?: string; p?: Record<string, number>; vs?: string; formula?: string; name?: string; breadth?: string }) {
  const params: Record<string, QueryValue> = q.formula !== undefined
    ? { formula: q.formula, name: q.name, ticker: q.ticker, tf: q.tf }
    : { id: q.id, ticker: q.ticker, tf: q.tf, vs: q.vs, breadth: q.breadth };
  for (const [k, v] of Object.entries(q.p ?? {})) params[q.formula !== undefined ? k : `p.${k}`] = v;
  return engine<SeriesResponse>(m, "lab/series", params);
}
/** Check a formula (lab/formula): its Params, Plots and placement; a refusal is a LabError "line L, col C: …". Cached per text. */
export const formulaInfo = (m: SavedMarket, formula: string): Promise<FormulaInfo> =>
  cached(`formula:${engineBase(m)}:${formula}`, () => engine<unknown>(m, "lab/formula", { formula }).then(parseFormulaInfo));
export type PortfolioRunQuery = Omit<RunQuery,"ticker"|"cost"|"slippage">;
const executionQuery = (spec: Spec, q: (RunQuery | PortfolioRunQuery) & {split?: string | null}) => spec.portfolio ? {from:q.from,to:q.to,tf:q.tf} : q;
export function run(m:SavedMarket,spec:Spec&{portfolio:PortfolioSpec},q:PortfolioRunQuery):Promise<PortfolioRunResult>;
export function run(m:SavedMarket,spec:Spec,q:RunQuery):Promise<LabRunResult>;
export function run(m:SavedMarket,spec:Spec,q:RunQuery|PortfolioRunQuery):Promise<LabRunResult>{return engine<LabRunResult>(m,"lab/run",{spec:JSON.stringify(spec),...executionQuery(spec,q)});}
/** slim=1 always: the page reads `picked`, never `rows` (full rows can reach the 64 MB gateway cap); table=1 adds the compact all-results list;
 *  sheet=1 (single instrument only) adds AmiBroker's optimization columns for the workbook download. Not slot-limited: it has its own server slot. */
export function optimize(m:SavedMarket,spec:Spec&{portfolio:PortfolioSpec},q:PortfolioRunQuery):Promise<PortfolioOptimizeResult>;
export function optimize(m:SavedMarket,spec:Spec,q:RunQuery&{split?:string|null}):Promise<LabOptimizeResult>;
export function optimize(m:SavedMarket,spec:Spec,q:(RunQuery|PortfolioRunQuery)&{split?:string|null}):Promise<LabOptimizeResult>{return labRequest<LabOptimizeResult>(`${engineBase(m)}/lab/optimize?${qs({spec:JSON.stringify(spec),...executionQuery(spec,q),slim:"1",table:"1",sheet:spec.portfolio?undefined:"1"})}`);}
/** One optimizer run per window, so it shares the optimization slot and role check; slim on the server side. */
export const walkforward = (m: SavedMarket, spec: Spec, q: RunQuery & WalkforwardOptions) =>
  labRequest<WalkforwardResult>(`${engineBase(m)}/lab/walkforward?${qs({ spec: JSON.stringify(spec), ...q, anchored: q.anchored ? "1" : "0" })}`);
/** AmiBroker Individual Optimize: each symbol of the portfolio universe optimized alone (same /lab/optimize route, mode=individual). */
export const optimizeIndividual = (m: SavedMarket, spec: Spec, q: PortfolioRunQuery) =>
  labRequest<IndividualOptimizeResult>(`${engineBase(m)}/lab/optimize?${qs({ spec: JSON.stringify(spec), from: q.from, to: q.to, mode: "individual", table: "1" })}`);
/** AmiBroker Analysis Scan / Explore (/lab/scan): raw rule signals, not filled trades. Rows are [symbol, date, trade, close]. */
export interface ScanBase extends Provisional { label: string; apply: "current" | "all"; from: string | null; to: string | null; notes: string[]; foreign?: ForeignDisclosure[] }
export interface ScanResult extends ScanBase { kind: "lab_scan"; symbols: number; rows: [string, string, "Buy" | "Sell" | "Short" | "Cover", number | null][]; refused: { ticker: string; reason: string }[]; membership?: { kind: string; note: string } }
export interface ExploreResult extends ScanBase { kind: "lab_explore"; /** bar timeframe the rows are on (D, W, M …) */ tf?: string; dates: string[]; open: (number | null)[]; high: (number | null)[]; low: (number | null)[]; close: (number | null)[]; volume: (number | null)[] | null; signals: Record<"buy" | "sell" | "short" | "cover", (0 | 1)[]>;
  /** The backtest's position after each row (+1 long, −1 short, 0 flat) and the exit levels it tests, only those the spec sets. */
  position?: number[]; levels?: Record<string, (number | null)[]> }
export interface ScanQuery { ticker?: string; from?: string; to?: string; apply?: "current" | "all" }
export const scan = (m: SavedMarket, spec: Spec, q: ScanQuery) =>
  engine<ScanResult>(m, "lab/scan", { spec: JSON.stringify(spec), mode: "scan", apply: q.apply ?? "current", ticker: q.apply === "all" ? undefined : q.ticker, from: q.from, to: q.to });
/** `tf`: AmiBroker Periodicity — W/M/… explore one row per period (dated its last session); D or none is daily. */
export const explore = (m: SavedMarket, spec: Spec, q: Omit<ScanQuery, "apply"> & { tf?: string }) =>
  engine<ExploreResult>(m, "lab/scan", { spec: JSON.stringify(spec), mode: "explore", ticker: q.ticker, from: q.from, to: q.to, tf: q.tf && q.tf !== "D" ? q.tf : undefined });
/** Screener (/lab/scan, mode=screen): each watchlist stock's bar on the screen date (`to`, blank = latest quote), its column
 *  values, kept when every filter holds there. Rows are [symbol, ...one value per column]. The filters travel as a spec's entry
 *  rules (its exit is not read), so the gateway bounds them as it bounds a run's rules. */
/** `from` set: scan history, every session from it to `date` (`days` of them), one row per day a stock matched, each row
 *  starting with its date ([date, symbol, ...columns]), oldest first. */
export interface ScreenResult extends Provisional { label: string; kind: "lab_screen"; universe: string; date: string; from?: string | null; days?: number; membership: { kind: string; note: string }; notes: string[];
  columns: string[]; symbols: number; rows: [string, ...(string | number | null)[]][]; missing: string[]; refused: { ticker: string; reason: string }[]; foreign?: ForeignDisclosure[] }
export const screen = (m: SavedMarket, q: { universe: string; columns: Operand[]; filters: RuleNode[]; to?: string; from?: string }) =>
  engine<ScreenResult>(m, "lab/scan", { mode: "screen", universe: q.universe, columns: JSON.stringify(q.columns), to: q.to, from: q.from,
    spec: JSON.stringify({ v: 1, entry: { all: q.filters }, exit: { any: [{ lhs: { s: "bars_held" }, op: ">=", rhs: { value: 1 } }] } }) });
/** Sectors (/lab/scan, mode=sectors): NSE industries from NSE's NIFTY 500 list, prices from the C&P database. A stock cell is
 *  one calendar month (index 0-11, 12 = all months pooled): [avg %, % of years up, years, years up, median %], null when too
 *  few years. Table and Rotation read equal-weight sector composites (not the official NSE sector indices). The scan route's
 *  spec is a placeholder: the gateway asks every lab/scan call for one. */
export type SectorCell = [number, number, number, number, number] | null;
export interface SectorStock { symbol: string; name: string; turnover: number; cells: SectorCell[] }
export interface SectorRotation { dates: string[]; sectors: Record<string, { ratio: (number | null)[]; mom: (number | null)[] }> }
export interface SectorsResult extends Provisional { label: string; kind: "lab_sectors"; data_end: string;
  window: { start: string; end: string; months: number; years: number; min_years: number; latest: string }; exclude: number[]; stocks: number;
  industries: { industry: string; stocks: SectorStock[] }[]; table: { months: string[]; nifty: (number | null)[]; sectors: Record<string, (number | null)[]> };
  rotation: { daily: SectorRotation; weekly: SectorRotation }; missing: string[]; notes: string[] }
export const sectors = (m: SavedMarket, q: { years?: number; from?: string; to?: string; exclude?: number[] }) =>
  engine<SectorsResult>(m, "lab/scan", { mode: "sectors", spec: '{"v":1}', years: q.from ? undefined : q.years, from: q.from, to: q.to, exclude: q.exclude?.length ? q.exclude.join(",") : undefined });
export const tickers = (m: "in" | "us") => cached(`tickers:${m}`, () => engine<TickerRow[]>(m, "tickers"));
export const labInstruments = () => cached("gl:instruments", () => engine<InstrumentsResponse>("gl", "lab/instruments"));
export const templates = (m: SavedMarket) => cached(`templates:${engineBase(m)}`, () => engine<TemplatesResponse>(m, "lab/templates"));
/** Cached: card summaries and the selected method share one answer per method. */
export const template = (m: SavedMarket, method: string) =>
  cached(`template:${engineBase(m)}:${method}`, () => engine<TemplateResponse>(m, "lab/template", { method }));
export const fidelity = (m: SavedMarket, method: string, ticker: string, from?: string, to?: string) =>
  engine<FidelityResult>(m, "lab/fidelity", { method, ticker, from, to });

const BASE = "/api/app/lab/strategies";
const send = (method: string, body?: unknown): RequestInit =>
  body === undefined ? { method } : { method, headers: { "Content-Type": "application/json" }, body: JSON.stringify(body) };
export const strategies = {
  list: (status?: StrategyStatus) => labRequest<LabStrategy[]>(BASE + (status ? `?status=${status}` : "")),
  published: () => labRequest<PublishedStrategy[]>(`${BASE}/published`),
  review: () => labRequest<LabStrategy[]>(`${BASE}/review`),
  get: (id: number) => labRequest<LabStrategy>(`${BASE}/${id}`),
  create: (draft: StrategyDraft) => labRequest<LabStrategy>(BASE, send("POST", draft)),
  update: (id: number, version: number, draft: StrategyDraft) => labRequest<LabStrategy>(`${BASE}/${id}`, send("PUT", { ...draft, version })),
  remove: (id: number, version: number) => labRequest<null>(`${BASE}/${id}?version=${version}`, send("DELETE")),
  duplicate: (id: number) => labRequest<LabStrategy>(`${BASE}/${id}/duplicate`, send("POST")),
  action: (id: number, action: "submit" | "withdraw" | "publish" | "reject", version: number, note?: string) =>
    labRequest<LabStrategy>(`${BASE}/${id}/${action}`, send("POST", note === undefined ? { version } : { version, note })),
};
export type StrategiesApi = typeof strategies;

const IND = "/api/app/lab/indicators";
/** The user's own formulas ("My indicators"); the server keeps text only, the engine is the authority on the formula. */
export const indicators = {
  list: () => labRequest<SavedIndicator[]>(IND),
  create: (draft: IndicatorDraft) => labRequest<SavedIndicator>(IND, send("POST", draft)),
  update: (id: number, version: number, draft: IndicatorDraft) => labRequest<SavedIndicator>(`${IND}/${id}`, send("PUT", { ...draft, version })),
  remove: (id: number, version: number) => labRequest<null>(`${IND}/${id}?version=${version}`, send("DELETE")),
};
export type IndicatorsApi = typeof indicators;
const DATES = "/api/app/lab/date-sets";
/** Custom date filters: the user's own sets plus every shared set; admins may share and edit shared ones. */
export const dateSets = {
  list: () => labRequest<DateSet[]>(DATES),
  create: (draft: { name: string; windows: DateWindow[]; shared?: boolean }) => labRequest<DateSet>(DATES, send("POST", draft)),
  update: (id: number, version: number, draft: { name: string; windows: DateWindow[] }) => labRequest<DateSet>(`${DATES}/${id}`, send("PUT", { ...draft, version })),
  remove: (id: number, version: number) => labRequest<null>(`${DATES}/${id}?version=${version}`, send("DELETE")),
};
export type DateSetsApi = typeof dateSets;
