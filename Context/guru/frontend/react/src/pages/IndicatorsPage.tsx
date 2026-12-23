import "../features/lab/rhythm.css";
import "../features/lab/builder-studio.css";
import { lazy, Suspense, useCallback, useEffect, useMemo, useReducer, useRef, useState, type CSSProperties, type ReactNode } from "react";
import { ChartPaneDivider } from "../features/lab/ChartPaneDivider";
import { getAccount } from "../services/api";
import { vaultStore } from "../state/store";
import * as lab from "../features/lab/client";
import { COPY } from "../features/lab/labels";
import { readLabQuery, writeLabQuery } from "../features/lab/url-state";
import { editorState, initialLabState, labReducer, runKey } from "../features/lab/lab-state";
import { canonicalJson, defaultRulesSpec, runQuery, specProblems } from "../features/lab/spec-model";
import { treeProblems, walkSpec } from "../features/lab/rule-tree";
import { FormulaContext, formulaIndicator, isFormulaOperand, myId, type FormulaCheck } from "../features/lab/formula";
import { FormulaEditor } from "../features/lab/FormulaEditor";
import { FormulaBlocks } from "../features/lab/FormulaBlocks";
import { executionProblems, instrumentContext, modeOf, moneyBlocked, supportsMoney, withMode } from "../features/lab/execution-model";
import { PortfolioPanel } from "../features/lab/PortfolioPanel";
import { PortfolioResults } from "../features/lab/PortfolioResults";
import { StrategyRunSummary } from "../features/lab/RunSettings";
import { portfolioProblems, portfolioGridProblems } from "../features/lab/portfolio-model";
import { ForeignProvider } from "../features/lab/ForeignFields";
import { foreignDescription, foreignOptions, foreignProblems, type ForeignScope } from "../features/lab/foreign-model";
import { availability } from "../features/lab/catalogue";
import { defaultTicker, optionsFromGl, optionsFromTickers, savedMarket } from "../features/lab/instruments";
import { ErrorNotice, LabErrorBoundary, Loading } from "../features/lab/ui";
import { Toolbar } from "../features/lab/Toolbar";
import { LibraryRail } from "../features/lab/LibraryRail";

const LIBRARY_WIDTH = 264; // the docked indicator library's default width, px
import { IndicatorDetail } from "../features/lab/IndicatorDetail";
import { ChartPopup } from "../features/lab/ChartPopup";
import { Workbench } from "../features/lab/Workbench";
import { RuleBuilder, SettingsTabs, type RunSettings, TestDates } from "../features/lab/RuleBuilder";
import { DateFilterPanel } from "../features/lab/DateFilterPanel";
import { withBlackouts, withCurrentDateSet } from "../features/lab/date-sets";
import { loadRegimeSets, regimeSets, type RegimeSet } from "../features/lab/master5dp";
import { ShortWindowsPanel } from "../features/lab/ShortWindowsPanel";
import { RunResults, RunTables, tradeTable, YoyMonthly } from "../features/lab/RunResults";
import { NoTradesHelp } from "../features/lab/NoTrades";
import { DEFAULT_FROM, defaultExitNodes, firstRule, loadDefaultExit, ownExit } from "../features/lab/defaults";
import { ChartMatch, pickName, ruleIndicators, type ChartPick } from "../features/lab/PlainRules";
import { BacktestBarsContext } from "../features/lab/OperandEditor";
import { ReportPanel } from "../features/lab/Report";
import { ExplorePanel } from "../features/lab/Explore";
import { ScreenerPanel, chartTickerOf } from "../features/lab/Screener";
import { SectorsPanel } from "../features/lab/Sectors";
import { OptimizePanel } from "../features/lab/OptimizePanel";
import { CustomizePanel } from "../features/lab/CustomizePanel";
import { SavedStrategies } from "../features/lab/SavedStrategies";
import { ReviewQueue } from "../features/lab/ReviewQueue";
import { CompactContext, LabModeContext, ModeSwitch, type LabMode } from "../features/lab/simple";
import { setReport, useRunPrefs, type ReportMode } from "../features/lab/settings/run-prefs";
import { OPENING } from "../features/lab/opening";
import type {
  Catalogue, DateSet, DateWindow, FormulaInfo, Indicator, InstrumentsResponse, SavedIndicator, LabStrategy, Market, Role, LabRunResult, Spec, TemplateResponse, TemplatesResponse, TickerRow,
  RuleNode,
} from "../features/lab/types";
import "../features/lab/typography.css";
import "../features/lab/colour-pass.css";
import "../features/lab/build-polish.css";
import "../features/lab/chart-dock.css";

const TF_BARS: Record<string, string> = { W: "Weekly", M: "Monthly", Q: "Quarterly", Y: "Yearly" };
export function IndicatorsPage() {
  return <LabErrorBoundary><IndicatorsLab /></LabErrorBoundary>;
}

/** Everything loaded for one market, tagged so a late answer for another market is never used. */
type MarketData = { market: Market; cat: Catalogue; rows?: TickerRow[]; gl?: InstrumentsResponse } | { market: Market; error: unknown };

const LAB_TABS = [{ id: "chart", label: "Chart" }, { id: "strategy", label: "Strategy & backtest" }, { id: "explore", label: "Explore" }, { id: "screener", label: "Screener" }, { id: "sectors", label: "Sectors" }, { id: "cosmos", label: "Cosmos" }, { id: "optimization", label: "Optimization" }, { id: "customize", label: "Customize" }, { id: "saved", label: "Saved strategies" }] as const;
type LabTab = typeof LAB_TABS[number]["id"];

/** The Strategy & backtest tab as three plain-language steps, each a tab (the chart has its own tab). */
const STEPS = [
  { id: "idea", label: "Build strategy" },
  { id: "settings", label: "Strategy settings" },
  { id: "results", label: "Results" },
] as const;
type Step = typeof STEPS[number]["id"];

const Part = ({ children }: { children: ReactNode }) => <LabErrorBoundary>{children}</LabErrorBoundary>;
// the Cosmos tab carries three.js, so it loads only when opened
const CosmosPanel = lazy(() => import("../features/lab/cosmos/CosmosPanel"));

function IndicatorsLab() {
  const query = useMemo(() => readLabQuery(), []);
  const [state, dispatch] = useReducer(labReducer, undefined, () =>
    initialLabState(query, /[?&]region=/.test(location.hash) ? undefined : vaultStore.getSnapshot().state?.region));
  const [tab, setTab] = useState<LabTab>(() => (/[?&]c[zf]=/.test(location.hash) ? "cosmos" : "chart")); // the chart first; Strategy & backtest opens on Your idea
  const [mode, setModeState] = useState<LabMode>(() => OPENING.mode);
  const simple = mode === "simple";
  // Optimization opens from the Optimize button beside Run backtest, not from the tab bar
  const tabs = LAB_TABS.filter((t) => t.id !== "optimization");
  // Simple / Advanced is a Settings choice (its switch is in the Settings heading); the rules and the chart always show everything
  const setMode = setModeState;
  const reportMode = useRunPrefs().report; // Advance › Report › Result list shows: the view a portfolio run opens on
  const [settingsPending, setSettingsPending] = useState(false); // Advance has unapplied changes: Run waits on Build strategy too
  const [step, setStep] = useState<Step>("idea");
  const [fromOptimize, setFromOptimize] = useState(false); // Stats on an optimizer row: Results offers the way back
  const stepIndex = STEPS.findIndex((s) => s.id === step);
  const showStrategy = (selector = ".lab-rules") => {
    setTab("strategy");
    requestAnimationFrame(() => {
      const target = document.querySelector<HTMLElement>(selector);
      target?.focus({ preventScroll: true });
      target?.scrollIntoView?.({ behavior: "smooth", block: "start" });
    });
  };
  const [role, setRole] = useState<Role | null>(null);
  const [data, setData] = useState<MarketData | null>(null);
  const [result, setResult] = useState<LabRunResult | null>(null);
  const [ranOwn, setRanOwn] = useState<Spec | null>(null); // the user's own rules behind `result` (ranSpec adds the default exit)
  const [ranSpec, setRanSpec] = useState<Spec | null>(null); // the spec behind `result`, for the report's Settings block
  const [ranPeriod, setRanPeriod] = useState<{ from: string; to: string } | null>(null);
  const [runError, setRunError] = useState<unknown>(null);
  const [running, setRunning] = useState(false);
  const [settings, setSettings] = useState<RunSettings>({ from: DEFAULT_FROM, to: "", fees: "", slippage: "" }); // tests start in 2000 unless cleared
  // the exit a test uses when no sell rule is on (defaults.ts): the user's two numbers, kept per browser
  const [reading, setReading] = useState<Indicator | null>(null);
  // the Chart tab's indicator rail is shown by default (user, 01-12-2026), except on a phone, where it would push the chart down;
  // the chart toolbar's sidebar icon hides and shows it. The width is followed live (a tab reloaded in the background can report
  // a narrow window for a moment); railChoice null = the user has not chosen yet
  const [narrow, setNarrow] = useState(() => !!window.matchMedia?.("(max-width: 900px)").matches);
  useEffect(() => {
    const mq = window.matchMedia?.("(max-width: 900px)");
    if (!mq) return;
    const on = () => setNarrow(mq.matches);
    on(); mq.addEventListener("change", on);
    return () => mq.removeEventListener("change", on);
  }, []);
  const [railChoice, setRailChoice] = useState<boolean | null>(null);
  const railOpen = railChoice ?? !narrow;
  // the docked library's width: dragged at its right edge, kept per browser (user, 15-12-2026)
  const [libWidth, setLibWidth] = useState(() => Number(localStorage.getItem("sv.lab.libraryWidth")) || LIBRARY_WIDTH);
  useEffect(() => { localStorage.setItem("sv.lab.libraryWidth", String(libWidth)); }, [libWidth]);
  const [added, setAdded] = useState("");
  useEffect(() => setAdded(""), [tab]);
  const [templates, setTemplates] = useState<TemplatesResponse | null>(null);
  const [templatesError, setTemplatesError] = useState<unknown>(null);
  const [customize, setCustomize] = useState(query.customize);
  const [template, setTemplate] = useState<TemplateResponse | null>(null);
  const [templateError, setTemplateError] = useState<unknown>(null);
  const [openError, setOpenError] = useState<unknown>(null);
  const runSeq = useRef(0);
  const opened = useRef<string | null>(null); // instrument of the row or snapshot just opened
  const [swapNote, setSwapNote] = useState("");
  const [savePrefill, setSavePrefill] = useState<{ name: string; seq: number } | undefined>();
  const { market, ticker } = state;
  // "My indicators": saved formulas, their chart indicators (by saved id) and the check result per formula text in the spec.
  const [mine, setMine] = useState<SavedIndicator[]>([]);
  const [dateSetList, setDateSetList] = useState<DateSet[] | null>(null);
  const [dateSetError, setDateSetError] = useState<unknown>(undefined);
  const reloadDateSets = useCallback(() => lab.dateSets.list().then((l) => { setDateSetList(l); setDateSetError(undefined); return l; }, (e) => { setDateSetError(e); return undefined; }), []);
  useEffect(() => { void reloadDateSets(); }, [reloadDateSets]);
  // A strategy that uses a saved date filter picks up the set's current dates (re-uploads, renames) once the sets load.
  useEffect(() => { if (dateSetList) { const next = withCurrentDateSet(state.spec, dateSetList); if (next !== state.spec) dispatch({ type: "spec", spec: next }); } }, [dateSetList, state.spec]);
  // Master 5DP and QTR (a short's no-trade windows), generated from India index bars (master5dp.ts); a strategy using one picks up newly settled windows.
  const [generatedSets, setGeneratedSets] = useState<RegimeSet[]>(() => regimeSets({ midcap: [] }));
  useEffect(() => { // a failed midcap load (e.g. during a deploy) keeps Master 5DP and retries for QTR
    if (market !== "in") return;
    let live = true, timer: ReturnType<typeof setTimeout> | undefined;
    const load = (left: number): void => void loadRegimeSets().then((s) => { if (live) setGeneratedSets(s); },
      () => { if (live && left > 0) timer = setTimeout(() => load(left - 1), 5000); });
    load(12);
    return () => { live = false; clearTimeout(timer); };
  }, [market]);
  useEffect(() => { const next = withBlackouts(state.spec, generatedSets); if (next !== state.spec) dispatch({ type: "spec", spec: next }); }, [generatedSets, state.spec]);
  const [mineError, setMineError] = useState<unknown>(null);
  const [myInds, setMyInds] = useState<Record<number, Indicator>>({});
  const [infos, setInfos] = useState<Record<string, FormulaCheck>>({});
  const [editing, setEditing] = useState<SavedIndicator | "new" | null>(null);
  const portfolioContext=canonicalJson([market,state.spec.portfolio??null]);
  const currentContext=useRef(portfolioContext);currentContext.current=portfolioContext;
  const issuedContext=useRef(portfolioContext);

  useEffect(() => { getAccount().then((a) => setRole(a.user.role), () => {}); }, []); // the App shell handles sign-in
  useEffect(() => { lab.indicators.list().then(setMine, setMineError); }, []);
  // Every formula operand in the spec is checked once per text (cached in the client), for its fields and optimize paths.
  const infosRef = useRef(infos); infosRef.current = infos;
  useEffect(() => {
    const texts = new Set<string>();
    walkSpec(state.spec, (x) => { if (x.t === "operand" && isFormulaOperand(x.operand)) texts.add(x.operand.formula); });
    for (const text of texts) if (!(text in infosRef.current)) lab.formulaInfo(market, text).then(
      (info) => setInfos((s) => ({ ...s, [text]: info })),
      (e: unknown) => setInfos((s) => ({ ...s, [text]: { error: e instanceof Error ? e.message : String(e) } })));
  }, [state.spec, market]);
  const formulaScope = useMemo(() => ({ mine, infos }), [mine, infos]);

  useEffect(() => {
    let cancelled = false;
    const instruments = market === "gl" ? lab.labInstruments().then((gl) => ({ gl })) : lab.tickers(market).then((rows) => ({ rows }));
    Promise.all([lab.catalogue(market), instruments]).then(
      ([cat, inst]) => !cancelled && setData({ market, cat, ...inst }),
      (error: unknown) => !cancelled && setData({ market, error }),
    );
    return () => { cancelled = true; };
  }, [market]);

  const allowedTypes = template?.status === "available" ? template.instrument.allowed_types : undefined;
  const loaded = data?.market === market ? data : null;
  const cat = loaded && "cat" in loaded ? loaded.cat : null;
  /** What a test runs: the edited rules as they are (the Exit card sets how a trade closes; there is no hidden default exit). */
  const runSpec = state.spec;
  const options = useMemo(() => {
    if (!loaded || !("cat" in loaded)) return null;
    return loaded.gl ? optionsFromGl(loaded.gl, allowedTypes) : optionsFromTickers(loaded.rows ?? [], allowedTypes, loaded.cat.portfolio?.instruments);
  }, [loaded, allowedTypes]);
  // Signal sources are not constrained by a selected book template's execution types.
  const signalOptions = useMemo(() => !loaded || !("cat" in loaded) ? [] : loaded.gl ? optionsFromGl(loaded.gl) : optionsFromTickers(loaded.rows ?? [], undefined, loaded.cat.portfolio?.instruments), [loaded]);
  const foreignScope = useMemo<ForeignScope | null>(() => cat ? { catalogue: cat, ticker:state.spec.portfolio?"":ticker, market, options: signalOptions, spec: state.spec, portfolio:!!state.spec.portfolio } : null, [cat, ticker, market, signalOptions, state.spec]);
  const comparisonOptions = useMemo(() => foreignScope ? foreignOptions(foreignScope) : [], [foreignScope]);
  const option = options?.find((o) => o.ticker === ticker);
  // To shows the instrument's latest data date and follows the instrument until the user types a date of their own
  const latest = option?.last ?? "";
  const autoTo = useRef(true);
  useEffect(() => { if (autoTo.current) setSettings((s) => (s.to === latest ? s : { ...s, to: latest })); }, [latest]); // "" = the last bar
  const changeSettings = (patch: Partial<RunSettings>) => { if (patch.to !== undefined) autoTo.current = patch.to === latest; setSettings((s) => ({ ...s, ...patch })); };
  const runSettings = useMemo(() => ({ ...settings, latest }), [settings, latest]);
  const savedMarketValue = savedMarket(market, option);
  const instrument = useMemo(() => state.spec.portfolio?{kind:"portfolio",market}:{...instrumentContext(market, option),ticker}, [market, option, ticker, state.spec.portfolio]);
  // money follows the instrument (no % / cash toggle): a stock, ETF, index, futures contract or portfolio runs from the initial equity (AFL Initial Equity);
  // waits for the instrument row, so a saved strategy's own equity is kept while the list loads
  useEffect(() => {
    if (!cat || (!option && !state.spec.portfolio)) return;
    const want = !moneyBlocked(instrument, state.spec) && supportsMoney(cat, instrument.kind) ? "money" : "unit";
    if (modeOf(state.spec) !== want) dispatch({ type: "spec", spec: withMode(state.spec, want) });
  }, [cat, option, instrument, state.spec]);

  useEffect(() => {
    if (!options || options.some((o) => o.ticker === ticker && !o.disabled)) return;
    const next = defaultTicker(market, options);
    if (next === undefined || next === ticker) return;
    if (opened.current === ticker) setSwapNote(`${ticker} is not available here; showing ${next || "no instrument"}.`);
    opened.current = null;
    dispatch({ type: "ticker", ticker: next });
  }, [options, ticker, market]);

  useEffect(() => { // an unknown ?tf= falls back to daily once the catalogue is known
    if (cat && !cat.timeframes.includes(state.tf)) dispatch({ type: "tf", tf: "D" });
  }, [cat, state.tf]);

  useEffect(() => {
    writeLabQuery({ region: market, tk: ticker, tf: state.tf, range: state.range });
  }, [market, ticker, state.tf, state.range]);

  // A result belongs to one market and instrument: its numbers never stay on screen for another one.
  const clearRun = () => { runSeq.current++; setResult(null); setRunError(null); setRunning(false); };
  const runTf = state.tf;
  const queryTf = runTf === "D" ? undefined : runTf;
  useEffect(clearRun, [market, ticker, runTf]);
  useEffect(()=>{if(issuedContext.current!==portfolioContext)clearRun();},[portfolioContext]);

  useEffect(() => {
    setTemplates(null); setTemplatesError(null);
    if (market === "gl") return;
    let cancelled = false;
    lab.templates(market).then((t) => !cancelled && setTemplates(t), (e: unknown) => !cancelled && setTemplatesError(e));
    return () => { cancelled = true; };
  }, [market]);

  useEffect(() => {
    setTemplate(null); setTemplateError(null);
    if (!customize || market === "gl") return;
    let cancelled = false;
    lab.template(market, customize).then((t) => {
      if (cancelled) return;
      setTemplate(t);
      if (t.status === "available") {
        clearRun(); dispatch({ type: "open", row: null, spec: t.template.spec });
        writeLabQuery({ strategy: "", published: "" }); // only now has the template replaced the open row
      }
    }, (e: unknown) => !cancelled && setTemplateError(e));
    return () => { cancelled = true; };
  }, [market, customize]);

  const openRow = useCallback((row: LabStrategy) => {
    setTab("strategy"); opened.current = row.spec.portfolio?null:row.instrument; setSwapNote("");
    dispatch({ type: "market", market: row.market === "crypto" ? "gl" : row.market });
    if(!row.spec.portfolio)dispatch({ type: "ticker", ticker: row.instrument });
    dispatch({ type: "open", row, spec: row.spec });
    setCustomize(""); setOpenError(null); setReading(null); clearRun();
    writeLabQuery({ strategy: String(row.id), published: "", customize: "" });
  }, []);

  useEffect(() => {
    let cancelled = false;
    if (query.strategy) {
      lab.strategies.get(Number(query.strategy)).then((row) => !cancelled && openRow(row), (e: unknown) => !cancelled && setOpenError(e));
    } else if (query.published) {
      lab.strategies.published().then((list) => {
        if (cancelled) return;
        const snap = list.find((p) => p.snapshotId === Number(query.published));
        if (!snap) { setOpenError(new Error(`Published strategy ${query.published} was not found.`)); return; }
        opened.current = snap.instrument; setSwapNote("");
        dispatch({ type: "market", market: snap.market });
        if(!snap.spec.portfolio)dispatch({ type: "ticker", ticker: snap.instrument });
        dispatch({ type: "open", row: null, spec: snap.spec });
      }, (e: unknown) => !cancelled && setOpenError(e));
    }
    return () => { cancelled = true; };
  }, [query, openRow]);

  const changeMarket = (m: Market) => {
    if (m === market) return;
    opened.current = null; setSwapNote(state.chips.some((chip) => chip.vs) ? "Chart comparisons were cleared for the new market; choose new instruments. Strategy source fields are kept for review." : "");
    dispatch({ type: "market", market: m });
    setCustomize(""); setReading(null); setOpenError(null);
    writeLabQuery({ customize: "", strategy: "", published: "" });
  };

  const problemsFor = (spec: Spec) => cat ? [...specProblems(spec, cat), ...(cat.execution ? [...treeProblems(spec, cat), ...executionProblems(spec, cat, instrument)] : []), ...(foreignScope ? foreignProblems(spec, { ...foreignScope, spec }) : []), ...portfolioProblems(spec, cat, market, signalOptions), ...portfolioGridProblems(spec, cat)].filter((p, i, all) => all.indexOf(p) === i) : ["The engine catalogue is still loading."];
  const assertRunnable = (spec: Spec) => { const issues = problemsFor(spec); if (issues.length) throw new Error(issues.join("\n")); };

  const run = async (current: Spec = state.spec) => {
    const spec = withBlackouts(dateSetList ? withCurrentDateSet(current, dateSetList) : current, generatedSets); // a re-uploaded date filter reaches the run
    if (!ticker && !spec.portfolio) return; // no selectable instrument on this market
    const n = ++runSeq.current;
    const sentContext=canonicalJson([market,spec.portfolio??null]);issuedContext.current=sentContext;currentContext.current=sentContext;
    setResult(null); setRunError(null); setRunning(true); setTab("strategy"); setStep("results");
    try {
      assertRunnable(spec);
      const r = await lab.run(market, spec, {
        ticker, from: settings.from || undefined, to: settings.to || undefined, ...runQuery(spec, settings.fees, settings.slippage), tf: queryTf,
      });
      if (n !== runSeq.current || sentContext!==currentContext.current) return;
      setResult(r); setRanSpec(spec); setRanOwn(current); setRanPeriod({ from: settings.from, to: settings.to });
      dispatch({ type: "ran", key: runKey(spec, savedMarketValue, ticker), combos: 0 });
    } catch (e) {
      if (n === runSeq.current) setRunError(e);
    } finally {
      if (n === runSeq.current) setRunning(false);
    }
  };

  // `q.ticker`: another instrument (the chart's Compare); else the chosen one
  // a breadth line counts the strategy's breadth basket (execution.breadth), so the chart shows what the backtest reads
  const basket = market === "in" && !state.spec.portfolio ? state.spec.execution?.breadth : undefined;
  const loadSeries = useCallback((q: { id: string; tf: string; p?: Record<string, number>; vs?: string; formula?: string; name?: string; ticker?: string }) =>
    lab.series(market, { ...q, ticker: q.ticker ?? ticker, breadth: basket && cat?.indicators.find((i) => i.id === q.id)?.needs.breadth ? basket : undefined }), [market, ticker, basket, cat]);
  const problems = problemsFor(runSpec);
  const methodNames = useMemo(() => Object.fromEntries(templates?.templates.map((t) => [t.method.id, t.method.name]) ?? []), [templates]);
  const glNote = loaded && "gl" in loaded ? loaded.gl?.provisional_note : undefined;
  const hasVolume = !!option?.hasVolume;
  // daily indicators drawn on the chart, offered as first buy rules with the same settings
  const chartPicks = useMemo<ChartPick[]>(() => !cat ? [] : state.chips.flatMap((chip) => {
    const indicator = cat.indicators.find((i) => i.id === chip.id);
    return indicator?.computed && !chip.vs && (!chip.tf || chip.tf === "D") && availability(indicator, { market, hasVolume, tf: state.tf, maxForeign: cat.max_foreign }).ok
      ? [{ indicator, params: chip.params }] : [];
  }), [cat, state.chips, market, hasVolume, state.tf]);
  const scanSignals = useCallback((spec: Spec) => lab.scan(market, spec, { ticker, apply: "current", from: settings.from || undefined, to: settings.to || undefined }), [market, ticker, settings.from, settings.to]);
  /** A fix offered with a 0-trade result: change the edited rules and test again. */
  const fixAndRun = (change: (spec: Spec) => Spec) => { const next = change(state.spec); dispatch({ type: "spec", spec: next }); void run(next); };

  const backtestShown = !!(result || running || runError);
  const canEditMine = role === "admin" || role === "researcher";
  const chartCat = useMemo(() => cat && { ...cat, indicators: [...cat.indicators, ...Object.values(myInds)] }, [cat, myInds]);
  const addMine = (row: SavedIndicator) => lab.formulaInfo(market, row.formula).then((info) => {
    const ind = formulaIndicator(row, info);
    setMyInds((m) => ({ ...m, [row.id]: ind }));
    dispatch({ type: "chip-add", indicator: ind });
  }, () => setEditing(row)); // a formula the engine refuses opens in the editor with its error
  const mineSaved = (row: SavedIndicator, info: FormulaInfo) => {
    setMine((list) => [...list.filter((r) => r.id !== row.id), row].sort((a, b) => a.name.localeCompare(b.name)));
    setInfos((s) => ({ ...s, [row.formula]: info }));
    if (!myInds[row.id]) return;
    // chips of this indicator redraw with the saved formula; settings kept where the Param still exists
    setMyInds((m) => ({ ...m, [row.id]: formulaIndicator(row, info) }));
    for (const chip of state.chips) if (chip.id === myId(row.id))
      dispatch({ type: "chip-set", key: chip.key, params: Object.fromEntries(info.params.map((p) => [p.key, chip.params[p.key] ?? p.default])) });
  };
  const mineDeleted = (id: number) => {
    setMine((list) => list.filter((r) => r.id !== id)); setEditing(null);
    for (const chip of state.chips) if (chip.id === myId(id)) dispatch({ type: "chip-remove", key: chip.key });
  };

  // AmiBroker AFL layout: the date windows (Base 1 / Base 2) sit with the filters on the rules' Filters tab, else in Settings
  const datesPanel = <DateFilterPanel spec={state.spec} onChange={(spec) => dispatch({ type: "spec", spec })}
    sets={{ list: dateSetList, error: dateSetError, reload: reloadDateSets, canSave: canEditMine, canShare: role === "admin" }} />;
  const shortWindows = <ShortWindowsPanel spec={state.spec} onChange={(spec) => dispatch({ type: "spec", spec })} sets={market === "in" ? generatedSets : []} />;
  const portfolioPanel = cat && <PortfolioPanel spec={state.spec} catalogue={cat} market={market} options={signalOptions} onChange={(spec)=>{clearRun();dispatch({type:"spec",spec});}}/>;
  const libraryProps = cat && { catalogue: cat, market, hasVolume, tf: state.tf,
    onAdd: (ind: Indicator) => { if (availability(ind, { market, hasVolume, tf: state.tf, maxForeign: cat.max_foreign }).ok) { dispatch({ type: "chip-add", indicator: ind }); setAdded(ind.name); } },
    onRead: (ind: Indicator) => setReading((cur) => (cur?.id === ind.id ? null : ind)),
    mine: { list: mine, error: mineError ?? undefined, canEdit: canEditMine, onAdd: (row: SavedIndicator) => void addMine(row), onEdit: (row: SavedIndicator | null) => setEditing(row ?? "new") } };
  // an indicator's default rules become the strategy (mirrored for a short one); filters stay
  const applyRules = (ind: Indicator, entry: RuleNode, exit?: RuleNode) => {
    const short = state.spec.direction === "short";
    const [buy, sell] = short ? [firstRule(ind, {}, true), undefined] : [entry, exit];
    dispatch({ type: "spec", spec: defaultRulesSpec(state.spec, buy, sell ? [sell] : defaultExitNodes(loadDefaultExit(), short)) });
    setTab("strategy"); setStep("idea");
  };
  const indicatorLibrary = libraryProps && <div className="lab-library-slot"><Part><LibraryRail docked {...libraryProps} /></Part></div>;
  // the indicator library on the Chart tab only: the library adds to the chart, so other tabs do not show it (user, 01-12-2026);
  // docked inside the chart workspace like TradingView's panels, between the drawing tools and the chart (user, 01-12-2026);
  // the sidebar icon that starts the chart toolbar shows and hides it
  const sideRail = libraryProps && tab === "chart" && railOpen && <div className="lab-side-dock" data-lab-side-rail><div className="lab-library-slot lab-side-rail">
    {added && <p className="cap lab-side-added" role="status">{added} added to the chart</p>}
    <Part><LibraryRail {...libraryProps} /></Part>
  </div>{!narrow && <ChartPaneDivider vertical label="Indicator library width" height={libWidth} onChange={setLibWidth} defaultHeight={LIBRARY_WIDTH} min={200} max={640} />}</div>;
  const railToggle = libraryProps && <button type="button" className="lab-rail-toggle" data-lab-rail-toggle aria-pressed={railOpen}
    aria-label={railOpen ? "Hide indicator library" : "Show indicator library"} title={railOpen ? "Hide indicator library" : "Show indicator library"} onClick={() => setRailChoice(!railOpen)}>
    <svg width="18" height="18" viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.5" aria-hidden="true"><rect x="2.5" y="3.5" width="15" height="13" rx="2" /><path d="M7.5 3.5v13" /></svg></button>;
  const chartToolbar = (controls: ReactNode, tfLabel?: string) => (<Toolbar lead={tab === "chart" ? railToggle : undefined} chartWorkspace={tab === "chart"} tfLabel={tfLabel} market={market} onMarket={changeMarket} options={options ?? []} ticker={ticker}
        onTicker={(t) => { opened.current = null; setSwapNote(""); dispatch({ type: "ticker", ticker: t }); }} tf={state.tf} timeframes={cat?.timeframes ?? ["D", "W", "M", "Q", "Y"]}
        onTf={(tf) => dispatch({ type: "tf", tf })} range={state.range} onRange={(range) => dispatch({ type: "range", range })}
        provisionalNote={glNote}>{controls}</Toolbar>);
  // Opening the chart with rule indicators missing from it asks once per version of the rules: add them, or keep the chart as it is
  const askedFor = useRef("");
  const [askChart, setAskChart] = useState<ReturnType<typeof ruleIndicators>>([]);
  const missingOnChart = () => cat ? ruleIndicators(state.spec, cat).filter((r) => !state.chips.some((c) => c.id === r.ind.id && Object.keys(r.p).every((k) => (c.params[k] ?? r.p[k]) === r.p[k]))) : [];
  const openTab = (id: LabTab) => {
    if (id === "chart" && tab !== "chart") {
      const key = JSON.stringify(state.spec), missing = missingOnChart();
      if (missing.length && askedFor.current !== key) { askedFor.current = key; setAskChart(missing); }
    }
    setTab(id);
  };
  const quietChips = useRef(new Set<string>());
  const addAsked = () => {
    askChart.forEach((r, i) => { quietChips.current.add(`c${state.nextChip + i}`); dispatch({ type: "chip-add", indicator: r.ind }); dispatch({ type: "chip-set", key: `c${state.nextChip + i}`, params: r.p }); });
    setAskChart([]);
  };
  let work: ReactNode;
  if (loaded && "error" in loaded) work = <ErrorNotice error={loaded.error} market={market} />;
  else if (!cat || !options) work = <Loading text="Loading the Indicators lab…" />;
  else work = (
    <LabModeContext.Provider value={mode}><CompactContext.Provider value={true}><ForeignProvider value={foreignScope!}><FormulaContext.Provider value={formulaScope}>
    <div className="lab-grid lab-grid-focused" style={{ "--lab-lib-w": `${libWidth}px` } as CSSProperties} data-lab-rail={libraryProps && tab === "chart" ? (railOpen ? "open" : "hidden") : undefined}>
      <div className="lab-main">
        <LabModeContext.Provider value="advanced">
        <div role="tabpanel" id="lab-panel-chart" aria-labelledby="lab-tab-chart" hidden={tab !== "chart"} className="lab-tab-panel">
        <Part>
          {ticker ? (
            <Workbench quietKeys={quietChips.current} toolbar={(controls) => chartToolbar(<>{controls}
              {/* the next step sits at the trailing end of the chart's own toolbar, so the chart keeps the whole screen */}
              <button type="button" className="dbtn primary lab-build-cta" data-lab-build title={chartPicks.length ? "Your indicators are on the chart. Turn them into buy and sell rules and test them." : "Add indicators to the chart, or go straight to buy and sell rules."}
                onClick={() => { setTab("strategy"); setStep("idea"); }}>Build a strategy ›</button></>)} onRange={(range) => dispatch({ type: "range", range })} library={indicatorLibrary} side={sideRail || undefined} market={savedMarketValue} ticker={ticker} tf={state.tf} range={state.range} catalogue={chartCat!} chips={state.chips}
              trades={result?.kind==="lab_simulation"?result.trades:undefined} loadSeries={loadSeries} instrumentLabel={option?.instrumentLabel}
              onChipChange={(key, params) => dispatch({ type: "chip-set", key, params })}
              onChipRemove={(key) => dispatch({ type: "chip-remove", key })} onChipLook={(key, looks) => dispatch({ type: "chip-look", key, looks })} comparisonOptions={comparisonOptions}
              onChipVsChange={(key, vs) => dispatch({ type: "chip-vs", key, vs })} onChipTfChange={(key, tf) => dispatch({ type: "chip-tf", key, tf })} onChipLevels={(key, levels) => dispatch({ type: "chip-levels", key, levels })} />
          ) : <div className="box empty">No instrument is available on this market.</div>}
        </Part>
        {/* Reference and formula windows leave the chart in place. */}
        {reading && <Part><ChartPopup wide title="Indicator reference" onClose={() => setReading(null)}><div className="lab-browser-heading"><h2>{reading.name}</h2><button type="button" className="dbtn sm ghost" aria-label="Close reference window" onClick={() => setReading(null)}>×</button></div><IndicatorDetail indicator={reading} catalogue={cat} indiaTicker={market === "in" ? ticker : undefined} onClose={() => setReading(null)}
          onUse={(entry, exit) => { applyRules(reading, entry, exit); setReading(null); }} /></ChartPopup></Part>}
        {editing && <Part><ChartPopup wide title="Formula editor" onClose={() => setEditing(null)}><div className="lab-browser-heading"><h2>{editing === "new" ? "New indicator" : editing.name}</h2><button type="button" className="dbtn sm ghost" aria-label="Close formula window" onClick={() => setEditing(null)}>×</button></div><FormulaEditor key={editing === "new" ? "new" : editing.id} row={editing === "new" ? null : editing} functions={cat.formula_functions ?? []}
          canEdit={canEditMine} check={(text) => lab.formulaInfo(market, text)} api={lab.indicators}
          onSaved={mineSaved} onDeleted={mineDeleted} onClose={() => setEditing(null)}
          blocksEditor={(p) => <FormulaBlocks {...p} indicators={cat.indicators} check={(text) => lab.formulaInfo(market, text)} readOnly={!canEditMine} />} /></ChartPopup></Part>}
        </div>
        </LabModeContext.Provider>
        <div role="tabpanel" id="lab-panel-strategy" aria-labelledby="lab-tab-strategy" hidden={tab !== "strategy"} className="lab-tab-panel">
        <nav className="lab-stepbar" aria-label="Steps" data-lab-steps>
          {STEPS.map((s, i) => <button key={s.id} type="button" className="lab-step-btn" aria-current={step === s.id ? "step" : undefined} data-lab-step={s.id}
            onClick={() => setStep(s.id)}><span className="lab-step-n">{i + 1}</span>{s.label}</button>)}
        </nav>
        <LabModeContext.Provider value="advanced">
        <div className="lab-step" hidden={step !== "idea"}>
        <div className="lab-tabs-row" data-lab-idea-market>{chartToolbar(<TestDates settings={runSettings} onSettings={changeSettings} />, state.spec.portfolio ? undefined : "Backtest bars")}</div>
        <Part>
          <div className="lab-rules-col">
          {openError ? <ErrorNotice error={openError} market={savedMarketValue} instrumentLabel={option?.instrumentLabel} /> : null}
          {/* the tree builder shows the portfolio controls on its Portfolio settings tab (AmiBroker layout) */}
          {!cat.execution && portfolioPanel}
          <RuleBuilder spec={state.spec} catalogue={cat} instrument={instrument} onChange={(spec) => dispatch({ type: "spec", spec })}
            settings={runSettings} onSettings={changeSettings}
            problems={problems} running={running} onRun={() => void run()} onOptimize={() => setTab("optimization")} portfolio={portfolioPanel} part="rules" dates={datesPanel} settingsPending={settingsPending} shortWindows={shortWindows} barsLabel={`${TF_BARS[runTf] ?? "Daily"} bars`}
            chartMatch={<ChartMatch spec={state.spec} catalogue={cat} chips={state.chips} onSpec={(spec) => dispatch({ type: "spec", spec })}
              onChartSet={(key, params) => dispatch({ type: "chip-set", key, params })}
              onChartAdd={(ind, params) => { const key = `c${state.nextChip}`; dispatch({ type: "chip-add", indicator: ind }); dispatch({ type: "chip-set", key, params }); }} />} />
          </div>
        </Part>
        </div>
        </LabModeContext.Provider>
        <div className="lab-step" hidden={step !== "settings"}>
        <Part>
          <StrategyRunSummary spec={state.spec} catalogue={cat} period={runSettings} tf={runTf} />
          <RuleBuilder spec={state.spec} catalogue={cat} instrument={instrument} onChange={(spec) => dispatch({ type: "spec", spec })}
            settings={runSettings} onSettings={changeSettings}
            problems={problems} running={running} onRun={() => void run()} onOptimize={() => setTab("optimization")} portfolio={portfolioPanel} part="settings" dates={datesPanel}
            settingsAside={<ModeSwitch mode={mode} onChange={setMode} />} barsLabel={`${TF_BARS[runTf] ?? "Daily"} bars`} onSettingsPending={setSettingsPending} />
        </Part>
        </div>
        <div className="lab-step" hidden={step !== "results"} data-lab-step-results>
        {fromOptimize && <div className="lab-step-nav lab-opt-back"><button type="button" className="dbtn" data-lab-back-optimize onClick={() => setTab("optimization")}>‹ Back to optimization</button></div>}
        {/* WealthLab/AmiBroker style: one Results box, every view a tab instead of a long scroll */}
        {backtestShown ? <Part>
          {runError ? <ErrorNotice error={runError} market={savedMarketValue} instrumentLabel={option?.instrumentLabel} />
            : !result ? <Loading text="Running backtest…" />
            : <section className="box lab-results-tabs" data-lab-results-tabs>{/* Simple and Advanced show the same Results tabs */}
              <h2 className="box-h">Results{result.kind === "lab_simulation" && result.tf ? <span className="cap" data-lab-run-tf> · {TF_BARS[result.tf] ?? `${result.tf}`} bars</span> : null}</h2>
              {ranSpec && <StrategyRunSummary spec={ranSpec} catalogue={cat} period={ranPeriod ?? result} tested={result} tf={result.tf} />}
              {(() => {
                const tabs: [string, ReactNode][] = result.kind === "lab_portfolio_simulation"
                  ? [["1 · Tradesheet", <PortfolioResults result={result} part="trades" explain={ranSpec && ranOwn && cat ? { spec: ranSpec, own: ranOwn, catalogue: cat, tf: state.tf, fees: settings.fees, slippage: settings.slippage } : undefined} />],
                    ["2 · Stats & equity", <PortfolioResults result={result} part="stats" />],
                    ["3 · YOY-Monthly", <section className="box lab-result-tables"><YoyMonthly dates={result.dates} equity={result.equity} name="Portfolio" empty /></section>],
                    ...(result.log?.length ? [["4 · Detailed log", <PortfolioResults result={result} part="log" />] as [string, ReactNode]] : []),]
                  : [
                    // trades first (the default tab), then tiles, equity and underwater, and the AmiBroker statistics
                    ["1 · Tradesheet", <RunTables result={result} part="trades" explain={ranSpec && ranOwn && cat ? { spec: ranSpec, own: ranOwn, catalogue: cat, tf: state.tf, fees: settings.fees, slippage: settings.slippage } : undefined} />],
                    ["2 · Stats & equity", <><RunResults result={result} market={savedMarketValue} chartsOnly={!!result.report} />
                      {result.report && <ReportPanel report={result.report} trades={result.trades} spec={ranSpec ?? undefined} run={result} tradeRows={tradeTable(result).csv} />}</>],
                    ["3 · YOY-Monthly", <RunTables result={result} part="monthly" />],
                  ];
                // a portfolio run opens on AmiBroker's "Result list shows" (Advance › Report), one value with these tabs: Trade list, Summary, Detailed log
                const portfolioRun = result.kind === "lab_portfolio_simulation", views: (ReportMode | undefined)[] = ["trades", "summary", undefined, ...(result.kind === "lab_portfolio_simulation" && result.log?.length ? ["log" as const] : [])];
                const shown = portfolioRun ? Math.max(0, views.indexOf(reportMode === "log" && !result.log?.length ? "trades" : reportMode)) : undefined;
                return <SettingsTabs ariaLabel="Backtest results" labels={tabs.map(([l]) => l)} next={(l) => l.replace(/^\d · /, "")} select={shown}
                  onSelect={portfolioRun ? (i) => { const m = views[i]; if (m) setReport(m); } : undefined}>{tabs.map(([, el]) => el)}</SettingsTabs>;
              })()}
            </section>}
        </Part> : <div className="box empty lab-row" data-lab-no-result><span>No test yet. Set up your idea and settings, then run it.</span>
          <button type="button" className="dbtn sm primary" disabled={running || (!ticker && !state.spec.portfolio)} onClick={() => void run()}>▶ Run backtest</button></div>}
        {result?.kind === "lab_simulation" && !result.trades.length && !runError && ranSpec && cat && ticker
          ? <NoTradesHelp spec={ranSpec} catalogue={cat} market={savedMarketValue} ticker={ticker} period={runSettings} scan={scanSignals} onFix={fixAndRun} /> : null}
        {result?.kind === "lab_simulation" && !runError && result.trades.length > 0 && <button type="button" className="dbtn sm" data-lab-see-chart onClick={() => openTab("chart")}>See the trades on the chart ›</button>}
        {result?.foreign?.length && !runError ? <div className="rnote" role="note" data-lab-foreign-disclosure>{result.foreign.map((source) => <p key={source.ticker}>{foreignDescription(source)}</p>)}</div> : null}
        </div>
        <div className="lab-step-nav">
          {stepIndex > 0 && <button type="button" className="dbtn" onClick={() => setStep(STEPS[stepIndex - 1].id)}>‹ Back: {STEPS[stepIndex - 1].label}</button>}
          {stepIndex < STEPS.length - 1 && <button type="button" className="dbtn primary" data-lab-next onClick={() => setStep(STEPS[stepIndex + 1].id)}>Next: {STEPS[stepIndex + 1].label} ›</button>}
          {/* the optimizer is reachable from every step, not only from Your idea */}
          <button type="button" className="dbtn" data-lab-step-optimize disabled={problems.length > 0} title={problems[0]} onClick={() => setTab("optimization")}>Optimize ›</button>
        </div>
        </div>
        <div role="tabpanel" id="lab-panel-explore" aria-labelledby="lab-tab-explore" hidden={tab !== "explore"} className="lab-tab-panel">
        {/* Explore: every indicator's value, date by date (its own workspace, not a step of the backtest) */}
        {tab === "explore" && (ticker ? <Part key={`explore|${market}|${ticker}`}><ExplorePanel ticker={ticker} trades={result?.kind === "lab_simulation" ? result.trades : undefined} tf={state.tf} spec={runSpec} catalogue={chartCat!} chips={state.chips} portfolio={!!state.spec.portfolio} market={savedMarketValue} loadSeries={loadSeries}
          onScan={(apply) => { assertRunnable(runSpec); return lab.scan(market, runSpec, { ticker, apply, from: settings.from || undefined, to: settings.to || undefined }); }}
          onExplore={() => { assertRunnable(runSpec); return lab.explore(market, runSpec, { ticker, tf: state.tf, from: settings.from || undefined, to: settings.to || undefined }); }} /></Part>
          : <p className="box empty">Pick one instrument above to explore its indicator values date by date.</p>)}
        </div>
        <div role="tabpanel" id="lab-panel-screener" aria-labelledby="lab-tab-screener" hidden={tab !== "screener"} className="lab-tab-panel">
        {/* Screener: every stock of a watchlist on one date, filtered by rule conditions (a symbol opens on the chart) */}
        {tab === "screener" && (cat ? <Part key={`screener|${market}`}><ScreenerPanel catalogue={chartCat ?? cat} market={savedMarketValue} chartTicker={(sym) => chartTickerOf(options ?? [], sym)}
          onOpen={(t) => { opened.current = null; setSwapNote(""); dispatch({ type: "ticker", ticker: t }); setTab("chart"); }} /></Part>
          : <p className="box empty">Loading the market…</p>)}
        </div>
        <div role="tabpanel" id="lab-panel-cosmos" aria-labelledby="lab-tab-cosmos" hidden={tab !== "cosmos"} className="lab-tab-panel">
        {tab === "cosmos" && (cat ? <Part><Suspense fallback={<div className="box empty">Loading the cosmos…</div>}><CosmosPanel catalogue={cat}
          onChart={(ind) => { const a = availability(ind, { market, hasVolume, tf: state.tf, maxForeign: cat.max_foreign }); if (!a.ok) return a.reason ?? "Not available here.";
            dispatch({ type: "chip-add", indicator: ind }); setTab("chart"); return null; }}
          onUse={(ind) => applyRules(ind, firstRule(ind, {}), ownExit(ind, {}))} /></Suspense></Part> : <div className="box empty">Loading the catalogue…</div>)}
        </div>
        <div role="tabpanel" id="lab-panel-sectors" aria-labelledby="lab-tab-sectors" hidden={tab !== "sectors"} className="lab-tab-panel">
        {/* Sectors: NSE industries as a treemap by calendar month, a sector-by-month table and a rotation graph vs NIFTY 50 */}
        {tab === "sectors" && <Part key={`sectors|${market}`}><SectorsPanel market={savedMarketValue}
          onOpenStock={(sym) => { const t = chartTickerOf(options ?? [], sym); if (t) { opened.current = null; setSwapNote(""); dispatch({ type: "ticker", ticker: t }); setTab("chart"); } }} /></Part>}
        </div>
        <div role="tabpanel" id="lab-panel-optimization" aria-labelledby="lab-tab-optimization" hidden={tab !== "optimization"} className="lab-tab-panel">
        <div className="lab-step-nav lab-opt-back"><button type="button" className="dbtn" data-lab-back-strategy onClick={() => { setTab("strategy"); setStep("idea"); }}>‹ Back to your strategy</button></div>
        <Part key={JSON.stringify([market, ticker, runTf, settings.from, settings.to, settings.fees, settings.slippage])}>{/* Results and exports belong to the same instrument, timeframe, dates and costs. */}
          <OptimizePanel spec={runSpec} catalogue={cat} market={savedMarketValue} role={role} dates={result?.dates ?? []}
            onOptimize={(spec, split) => { assertRunnable(spec); return lab.optimize(market, spec, {
              ticker, from: settings.from || undefined, to: settings.to || undefined, ...runQuery(spec, settings.fees, settings.slippage), tf: queryTf, split,
            }); }}
            onWalkforward={(spec, o) => { assertRunnable(spec); return lab.walkforward(market, spec, {
              ticker, from: settings.from || undefined, to: settings.to || undefined, ...runQuery(spec, settings.fees, settings.slippage), tf: queryTf, ...o,
            }); }}
            onIndividual={(spec) => { assertRunnable(spec); return lab.optimizeIndividual(market, spec, { from: settings.from || undefined, to: settings.to || undefined, tf: queryTf }); }}
            onApply={(spec) => { setFromOptimize(true); setTab("strategy"); dispatch({ type: "spec", spec }); void run(spec); }}
            onTried={(n) => dispatch({ type: "tried", n })} tried={state.tried} instrumentLabel={option?.instrumentLabel}
            onRun={(spec) => { assertRunnable(spec); return lab.run(market, spec, {
              ticker, from: settings.from || undefined, to: settings.to || undefined, ...runQuery(spec, settings.fees, settings.slippage), tf: queryTf,
            }); }} ticker={ticker} ts={{ tf: state.tf, fees: settings.fees, slippage: settings.slippage }} />
        </Part>
        </div>
        <div role="tabpanel" id="lab-panel-customize" aria-labelledby="lab-tab-customize" hidden={tab !== "customize"} className="lab-tab-panel">
        <Part>
          <CustomizePanel market={savedMarketValue} ticker={ticker} selected={customize} instrumentType={option?.type}
            catalogue={cat} spec={state.spec} onSpec={(spec) => dispatch({ type: "spec", spec })}
            templates={templates} templatesError={templatesError} template={template} templateError={templateError}
            onSelect={(id) => { setCustomize(id); writeLabQuery({ customize: id }); }}
            onClear={() => { setCustomize(""); writeLabQuery({ customize: "" }); }}
            loadTemplate={(id) => lab.template(market, id)}
            loadFidelity={(id, tk) => lab.fidelity(market, id, tk, settings.from || undefined, settings.to || undefined)}
            running={running} canRun={!!ticker && problems.length === 0} resultReady={!!result && !runError} onRun={() => { setTab("strategy"); void run(); }} onShowRules={() => showStrategy()} onShowResult={() => showStrategy("[data-lab-result]")}
            onSaveVariant={(name) => { setTab("saved"); setSavePrefill((p) => ({ name, seq: (p?.seq ?? 0) + 1 })); }} />
        </Part>
        </div>
        <div role="tabpanel" id="lab-panel-saved" aria-labelledby="lab-tab-saved" hidden={tab !== "saved"} className="lab-tab-panel">
        <Part>
          <SavedStrategies role={role} api={lab.strategies} editor={editorState({ ...state, spec: runSpec }, savedMarketValue)} methodNames={methodNames} prefill={savePrefill}
            onOpen={openRow} onSaved={(row) => dispatch({ type: "row", row })} />
        </Part>
        {role === "admin" && <Part><ReviewQueue api={lab.strategies} onOpen={openRow} /></Part>}
        </div>
      </div>
    </div>
    </FormulaContext.Provider></ForeignProvider></CompactContext.Provider></LabModeContext.Provider>
  );

  return (
    <div className="lab-page" data-lab-page="indicators" data-chart-workspace={tab === "chart" || undefined}>
      <header>
        <h1 className="st">Indicators</h1>
        <p>{COPY.lead}</p>
      </header>
      <div className="lab-tabs-row">
      <div className="lab-tabs" role="tablist" aria-label="Indicators workspace">
        {tabs.map((item, i) => <button key={item.id} id={`lab-tab-${item.id}`} type="button" role="tab" aria-selected={tab === item.id} aria-controls={`lab-panel-${item.id}`} tabIndex={tab === item.id ? 0 : -1}
          onClick={() => openTab(item.id)} onKeyDown={(event) => {
            const next = event.key === "ArrowRight" ? (i + 1) % tabs.length : event.key === "ArrowLeft" ? (i + tabs.length - 1) % tabs.length : event.key === "Home" ? 0 : event.key === "End" ? tabs.length - 1 : undefined;
            if (next !== undefined) { event.preventDefault(); openTab(tabs[next].id); document.getElementById(`lab-tab-${tabs[next].id}`)?.focus(); }
          }}>{item.label}</button>)}
      </div>
      </div>
      {/* the tabs share the title row; the market bar takes its own row (on Strategy & backtest it opens Build strategy instead) */}
      {tab !== "chart" && tab !== "strategy" && tab !== "cosmos" && <div className="lab-tabs-row" data-lab-market-row>{chartToolbar(null)}</div>}
      {swapNote && <p className="rnote" data-lab-swap>{swapNote}</p>}
      <BacktestBarsContext.Provider value={runTf}>{work}</BacktestBarsContext.Provider>
      {askChart.length > 0 && tab === "chart" && <ChartPopup title="Show the strategy's indicators on the chart?" onClose={() => setAskChart([])}>
        <div className="lab-browser-heading"><h2>Show the strategy's indicators on the chart?</h2><button type="button" className="dbtn sm ghost" aria-label="Close" onClick={() => setAskChart([])}>×</button></div>
        <div className="lab-ask-chart" data-lab-ask-chart>
          <p>Your strategy uses {askChart.length === 1 ? "this indicator, which is" : "these indicators, which are"} not on the chart:</p>
          <ul>{askChart.map((r) => <li key={`${r.ind.id}:${JSON.stringify(r.p)}`}><b>{pickName(r.ind, r.p)}</b></li>)}</ul>
          <div className="lab-row"><button type="button" className="dbtn primary" data-lab-ask-chart-add onClick={addAsked}>Add to chart</button>
            <button type="button" className="dbtn" data-lab-ask-chart-keep onClick={() => setAskChart([])}>Keep chart as it is</button></div>
        </div>
      </ChartPopup>}
    </div>
  );
}
