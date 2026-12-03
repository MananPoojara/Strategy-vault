import { lazy, Suspense, useCallback, useEffect, useMemo, useRef, useState, type KeyboardEvent } from "react";
import graphCss from "./Graph.css?inline";
import { loadDetail, loadPack, type LoadedPack } from "../../services/graph/data";
import {
  DEFAULT_FILTERS, findPath, LENS_DOMAIN, LENSES, matchMask, num, pageLink, pct, runLink,
  type Detail, type Filters, type Indexed, type Kind, type Lens, type Market, type MarketRollup, type UiNode,
} from "../../services/graph/model";
import { readTokens, type Tokens } from "../../services/graph/visual";
import { importances, keyLine, keyNumbers, modeCounts, modeVis, parseMode, UNIVERSE_MODES, VIS_HIDDEN, type UniverseMode } from "../../services/graph/universe";
import { Explorer } from "./Explorer";
import { KIND_LABEL, MarketStats, NodeSearch, Segmented } from "./parts";
import { PathPanel } from "./PathFinder";
import { ConceptDiff } from "./ConceptDiff";

/* The universe is its own chunk; three.js itself is the vendored /vendor/three-0.149.min.js, injected only when it opens. */
const Universe = lazy(() => import("./Universe"));

/** "cosmos" is the universe (default, kept as the id so older links work); "path" is the universe with the path panel open. */
export type Tab = "cosmos" | "path" | "explorer" | "diff";
const VIEWS: {id: Tab; label: string}[] = [{id: "cosmos", label: "Universe"}, {id: "explorer", label: "2D Explorer"}, {id: "diff", label: "Concept Diff"}];
const MARKETS: {id: Market; label: string}[] = [{id: "all", label: "All"}, {id: "india", label: "India"}, {id: "us", label: "US"}];
const LENS_SHORT: Record<Lens, string> = {kind: "Galaxy", cagr: "CAGR", sharpe: "Sharpe", max_dd: "Max DD", win_rate: "Win rate", sig: "Significant %"};
const LENS_OPTIONS = LENSES.map(l => ({id: l.id, label: LENS_SHORT[l.id]}));

// ---------------------------------------------------------------- hash state (#/graph?tab=…&focus=…)

/** `u` is the universe mode (All | Books | Authors | Categories), shareable as #/graph?u=books. */
export interface GraphState { tab: Tab; focus: string; lens: Lens; market: Market; from: string; to: string; u: UniverseMode }
function readState(): GraphState {
  const q = new URLSearchParams(location.hash.split("?")[1] || "");
  // older links: tab=path or ?fly=1 with from/to both open the universe with the path panel
  const tab = (q.get("fly") === "1" && q.get("from") && q.get("to") ? "path" : ["cosmos", "path", "explorer", "diff"].includes(q.get("tab") || "") ? q.get("tab") : "cosmos") as Tab;
  const lens = (LENSES.some(l => l.id === q.get("lens")) ? q.get("lens") : "kind") as Lens;
  const market = (["all", "india", "us"].includes(q.get("market") || "") ? q.get("market") : "all") as Market;
  return {tab, focus: q.get("focus") || "", lens, market, from: q.get("from") || "", to: q.get("to") || "", u: parseMode(q.get("u"))};
}
function writeState(s: GraphState, push: boolean) {
  const q = new URLSearchParams();
  if (s.tab !== "cosmos") q.set("tab", s.tab);
  if (s.u !== "all") q.set("u", s.u);
  if (s.focus) q.set("focus", s.focus);
  if (s.lens !== "kind") q.set("lens", s.lens);
  if (s.market !== "all") q.set("market", s.market);
  if (s.from) q.set("from", s.from);
  if (s.to) q.set("to", s.to);
  const hash = "#/graph" + (q.toString() ? "?" + q : "");
  if (hash === location.hash) return;
  if (push) location.hash = hash;
  else { history.replaceState(null, "", location.pathname + location.search + hash); dispatchEvent(new HashChangeEvent("hashchange")); }
}
function useGraphState(): [GraphState, (patch: Partial<GraphState>, push?: boolean) => void] {
  const [s, set] = useState(readState);
  useEffect(() => {
    const sync = () => set(readState());
    addEventListener("hashchange", sync);
    return () => removeEventListener("hashchange", sync);
  }, []);
  const update = useCallback((patch: Partial<GraphState>, push = false) => writeState({...readState(), ...patch}, push), []);
  return [s, update];
}

function useTokens(): Tokens {
  const [t, set] = useState(readTokens);
  useEffect(() => {
    const o = new MutationObserver(() => set(readTokens()));
    o.observe(document.documentElement, {attributes: true, attributeFilter: ["data-theme"]});
    return () => o.disconnect();
  }, []);
  return t;
}

/* The page's CSS travels inside this chunk and is injected on mount, so the entry bundle needs no CSS-preload helper. */
function useGraphCss() {
  useEffect(() => {
    if (document.getElementById("kg-css")) return;
    const el = document.createElement("style");
    el.id = "kg-css"; el.textContent = graphCss;
    document.head.appendChild(el);
  }, []);
}

// ---------------------------------------------------------------- page

export default function GraphPage() {
  useGraphCss();
  const [pack, setPack] = useState<LoadedPack | null>(null), [error, setError] = useState("");
  const [s, update] = useGraphState();
  const [filters, setFilters] = useState<Filters>(DEFAULT_FILTERS);
  const [showFilters, setShowFilters] = useState(false);
  const filtersOpen = useRef(false);
  filtersOpen.current = showFilters;
  const tokens = useTokens();
  useEffect(() => { document.title = "Graph · Strategy Vault"; }, []);
  useEffect(() => { loadPack().then(setPack, (e: Error) => setError(e.message)); }, []);
  const f = useMemo(() => ({...filters, market: s.market}), [filters, s.market]);
  const mask = useMemo(() => (pack ? matchMask(pack.ix, f) : []), [pack, f]);
  const imp = useMemo(() => (pack ? importances(pack.ix, s.market) : []), [pack, s.market]);
  // An author card may be a collection: links from the author page always say guru:<id>.
  const focusIndex = pack && s.focus ? pack.ix.byId.get(s.focus) ?? pack.ix.byId.get(s.focus.replace(/^guru:/, "collection:")) ?? -1 : -1;
  const pathMode = s.tab === "path";
  const path = useMemo(() => {
    if (!pack || !pathMode) return null;
    const a = pack.ix.byId.get(s.from), b = pack.ix.byId.get(s.to);
    return a === undefined || b === undefined ? null : findPath(pack.ix, a, b);
  }, [pack, pathMode, s.from, s.to]);
  // a node that the current universe mode does not show (e.g. a strategy in Categories) opens in the full universe
  const select = useCallback((id: string) => {
    const i = id ? pack?.ix.byId.get(id) : undefined, u = readState().u;
    update(i !== undefined && modeVis(u, pack!.ix.g.nodes[i].kind) === VIS_HIDDEN ? {focus: id, u: "all"} : {focus: id}, true);
  }, [update, pack]);
  const counts2 = useMemo(() => (pack ? modeCounts(pack.ix) : null), [pack]);
  const search = useRef<HTMLDivElement>(null);
  /** After a floating panel closes, keep keyboard users on the universe instead of dropping focus to <body>. */
  const returnFocus = () => requestAnimationFrame(() => {
    const a = document.activeElement;
    if (!a || a === document.body || !a.isConnected) (document.querySelector(".kg-space") as HTMLElement | null)?.focus();
  });
  // "/" jumps to search; Escape steps back (card first, then the path panel)
  useEffect(() => {
    const key = (e: globalThis.KeyboardEvent) => {
      const typing = e.target instanceof HTMLElement && (/^(INPUT|TEXTAREA|SELECT)$/.test(e.target.tagName) || e.target.isContentEditable);
      if (e.key === "/" && !typing) { const el = search.current?.querySelector("input"); if (el) { e.preventDefault(); el.focus(); } }
      else if (e.key === "Escape" && !typing) {
        const st = readState();
        if (filtersOpen.current) { setShowFilters(false); return; }
        // in path mode the card is not shown, so Escape closes the panel (and any focus) in one step
        if (st.tab === "path") update({tab: "cosmos", focus: ""}, true);
        else if (st.focus) update({focus: ""}, true);
        else setShowFilters(false);
        returnFocus();
      }
    };
    addEventListener("keydown", key);
    return () => removeEventListener("keydown", key);
  }, [update]);
  if (error) return <div className="kg"><div className="empty" role="alert"><b>Graph unavailable</b>{error}</div></div>;
  if (!pack) return <div className="kg"><div className="empty" role="status">Loading the graph…</div></div>;
  const {ix} = pack, counts = countKinds(ix);
  const universe = s.tab === "cosmos" || s.tab === "path";
  // the path finder works on the full universe; so does a focus the chosen mode cannot show
  const mode: UniverseMode = pathMode || (focusIndex >= 0 && modeVis(s.u, ix.g.nodes[focusIndex].kind) === VIS_HIDDEN) ? "all" : s.u;
  const matched = ix.g.nodes.reduce((a, x, i) => a + (x.kind === "strategy" && mask[i] ? 1 : 0), 0);
  const filtersOn = JSON.stringify({...filters, market: "all"}) !== JSON.stringify(DEFAULT_FILTERS);
  const card = focusIndex >= 0 && (
    <NodeCard pack={pack} index={focusIndex} market={s.market} lens={s.lens} imp={imp} onSelect={select} floating={universe}
      onClose={() => { update({focus: ""}, true); returnFocus(); }} onDiff={() => update({tab: "diff"}, true)}
      onPathFrom={() => update({tab: "path", from: ix.g.nodes[focusIndex].id, to: s.from && s.from !== ix.g.nodes[focusIndex].id ? s.from : "", focus: ""}, true)} />
  );
  return (
    <div className="kg">
      <header className="kg-head">
        <div className="kg-title">
          <h1>Graph</h1>
          <p className="kg-sub"><b>{counts.method.toLocaleString("en-IN")}</b> strategies · <b>{counts.strategy.toLocaleString("en-IN")}</b> variants · <b>{counts.book.toLocaleString("en-IN")}</b> books · <b>{(counts.guru + counts.collection).toLocaleString("en-IN")}</b> gurus &amp; collections · simulated results, not book figures</p>
        </div>
        <ViewTabs tab={universe ? "cosmos" : s.tab} onChange={tab => update({tab}, true)} />
      </header>
      <p className="sr-only" aria-live="polite">{focusIndex >= 0 ? `${ix.g.nodes[focusIndex].label}, ${KIND_LABEL[ix.g.nodes[focusIndex].kind]}: ${keyLine(ix, focusIndex, s.market, imp)}.` : ""}</p>
      {s.focus && focusIndex < 0 && <p className="kg-hint" role="status">“{s.focus}” is not in the current graph pack.</p>}

      {universe && (
        <Suspense fallback={<div className="kg-stage kg-stage-wait"><div className="kg-loading" role="status">Loading the universe…</div></div>}>
          <Universe ix={ix} lens={s.lens} market={s.market} mask={mask} tokens={tokens} focus={focusIndex} imp={imp} onSelect={select}
            path={path && path.nodes.length > 1 ? path.nodes : null} mode={mode}>
            <ModeSwitch value={mode} counts={counts2!} onChange={u => update({u, focus: "", tab: "cosmos"}, true)} />
            <div className="kg-ov kg-find" ref={search}>
              <NodeSearch ix={ix} label="Find in the graph" placeholder="Find a guru, book, strategy or indicator   /" onPick={select} />
            </div>
            <div className="kg-ov kg-dock" role="toolbar" aria-label="View">
              <Segmented label="Lens" value={s.lens} options={LENS_OPTIONS} onChange={lens => update({lens})} bare />
              <Segmented label="Market" value={s.market} options={MARKETS} onChange={market => update({market})} bare />
              <button type="button" className={`kg-pill ${showFilters || filtersOn ? "on" : ""}`} aria-expanded={showFilters} onClick={() => setShowFilters(v => !v)}>
                Filters{filtersOn && <b> {matched.toLocaleString("en-IN")}</b>}
              </button>
              <button type="button" className={`kg-pill ${pathMode ? "on" : ""}`} aria-pressed={pathMode} onClick={() => update({tab: pathMode ? "cosmos" : "path"}, true)}>Find a path</button>
            </div>
            {showFilters && (
              <div className="kg-ov kg-filterpop">
                <FilterPanel ix={ix} filters={filters} onChange={setFilters} matched={matched} />
                <button type="button" className="kg-x" aria-label="Close filters" onClick={() => setShowFilters(false)}>×</button>
              </div>
            )}
            <LensKey lens={s.lens} mode={mode} counts={counts2!} />
            {pathMode ? (
              <PathPanel pack={pack} from={s.from} to={s.to} path={path} onChange={update} onSelect={select} onClose={() => { update({tab: "cosmos", focus: ""}, true); returnFocus(); }} />
            ) : card}
          </Universe>
        </Suspense>
      )}

      {!universe && (
        <>
          <div className="kg-toolbar">
            <Segmented label="Market" value={s.market} options={MARKETS} onChange={market => update({market})} />
            {s.tab === "explorer" && <Segmented label="Lens" value={s.lens} options={LENS_OPTIONS} onChange={lens => update({lens})} />}
            {s.tab === "explorer" && s.lens !== "kind" && <LensLegend lens={s.lens} />}
            <NodeSearch ix={ix} placeholder="Find a guru, book, strategy or indicator" onPick={select} />
          </div>
          <div className={`kg-body ${s.tab === "explorer" ? "with-filters" : ""} ${focusIndex >= 0 ? "with-drawer" : ""}`}>
            {s.tab === "explorer" && <FilterPanel ix={ix} filters={filters} onChange={setFilters} matched={matched} />}
            <main className="kg-view" aria-label={VIEWS.find(t => t.id === s.tab)?.label}>
              {s.tab === "explorer" && <Explorer ix={ix} lens={s.lens} market={s.market} mask={mask} tokens={tokens} focus={focusIndex} onSelect={select} />}
              {s.tab === "diff" && <ConceptDiff pack={pack} focus={focusIndex} market={s.market} onSelect={select} />}
            </main>
            {card}
          </div>
        </>
      )}
      <details className="kg-how">
        <summary>How this is calculated</summary>
        <ul>
          <li>Built from the vault&apos;s own records (catalogue rules, measured backtests, author cards) by a deterministic builder; no AI-generated links. Pack <code>{pack.packId}</code>.</li>
          <li>Indicators, concepts and styles are matched in each strategy&apos;s rule lines with a fixed dictionary; every match cites its rule line. Unmatched strategies are &quot;Unclassified&quot;.</li>
          <li>Verdict per run, exactly as on the strategy lists: fewer than 30 trades = THIN DATA; otherwise t-stat ≥ 2 = SIGNIFICANT; otherwise NO EDGE. Roll-ups always show &quot;X/Y significant&quot;.</li>
          <li>Medians use zero-cost runs only; a missing value is left out and counted. &quot;Best&quot; is one single run, which is optimistic. Max DD is negative; closer to 0 is better.</li>
          <li>In the universe, a point&apos;s size is its weight: strategies for a guru, collection or book; linked strategies for an indicator, concept or style; zero-cost runs for a strategy. Only the links of the node you point at are drawn; the faint threads join each galaxy to the three hubs its strategies use most.</li>
          <li>Pre- vs post-publication performance is not computed yet.</li>
          <li>Find a path prefers specific links: passing through a busy hub (e.g. SMA) costs more, and Market and Verdict hubs are never used.</li>
        </ul>
      </details>
    </div>
  );
}

function LensLegend({lens}: {lens: Exclude<Lens, "kind">}) {
  const [lo, hi] = LENS_DOMAIN[lens], f = (v: number) => (lens === "sharpe" ? num(v, 1) : pct(v, 0));
  return (
    <span className="kg-legend" aria-label={`Colour scale ${f(lo)} to ${f(hi)}; grey = no value`}>
      <b>{f(lo)}</b><i aria-hidden="true" /><b>{f(hi)}</b><em>median{lens === "max_dd" ? ", closer to 0 is better" : ""} · grey = none</em>
    </span>
  );
}

type ModeCounts = ReturnType<typeof modeCounts>;
const n0 = (v: number) => v.toLocaleString("en-IN");
/** What a mode shows, in the vault's own counts (straight from the pack). */
const MODE_NOTE: Record<Exclude<UniverseMode, "all">, (c: ModeCounts) => [string, string]> = {
  books: c => [`${n0(c.books)} books in ${n0(c.galaxiesWithBooks)} author galaxies`, "Size = strategies per book · click a book for its author and strategies"],
  authors: c => [`${n0(c.guru)} gurus · ${n0(c.collection)} collections`, "Size = strategies per author · click for books and strategies"],
  categories: c => [`${n0(c.primitive)} indicators · ${n0(c.concept)} concepts · ${n0(c.style)} styles`, "Size = strategies that use it"],
};

/** The universe switch: All | Books | Authors | Categories, each with its count from the pack. */
function ModeSwitch({value, counts, onChange}: {value: UniverseMode; counts: ModeCounts; onChange: (u: UniverseMode) => void}) {
  return (
    <div className="kg-ov kg-modes" role="group" aria-label="Universe">
      {UNIVERSE_MODES.map(m => (
        <button key={m.id} type="button" aria-pressed={value === m.id} className={value === m.id ? "on" : ""} onClick={() => onChange(m.id)}
          title={m.id === "all" ? "The whole vault" : MODE_NOTE[m.id](counts)[0]}>
          {m.label}{m.id !== "all" && <b>{n0(counts[m.id])}</b>}
        </button>
      ))}
    </div>
  );
}

/** Bottom-left key on the universe: kinds for the galaxy lens, the colour scale for a metric lens; a mode says what it shows. */
function LensKey({lens, mode, counts}: {lens: Lens; mode: UniverseMode; counts: ModeCounts}) {
  if (lens === "kind" && mode !== "all") {
    const [a, b] = MODE_NOTE[mode](counts);
    return (
      <div className="kg-ov kg-key2" aria-label="Key" data-mode={mode}>
        <span><i className={mode === "categories" ? "c" : "g"} />{a}</span>
        <span className="kg-key2-n">{b}</span>
      </div>
    );
  }
  if (lens === "kind") {
    return (
      <div className="kg-ov kg-key2" aria-label="Key">
        <span><i className="g" />Galaxy: a guru or collection with its books and strategies</span>
        <span><i className="c" />Core: indicators, concepts, styles</span>
        <span className="kg-key2-n">Size = strategies or runs</span>
      </div>
    );
  }
  const [lo, hi] = LENS_DOMAIN[lens], f = (v: number) => (lens === "sharpe" ? num(v, 1) : pct(v, 0));
  return (
    <div className="kg-ov kg-key2" aria-label={`${LENS_SHORT[lens]}: colour from ${f(lo)} to ${f(hi)}; grey means no zero-cost runs`} data-lens={lens}>
      <span className="kg-scale"><b>{f(lo)}</b><i aria-hidden="true" /><b>{f(hi)}</b></span>
      <span className="kg-key2-n">{lens === "sig" ? "significant runs / zero-cost runs" : `median ${LENS_SHORT[lens]}${lens === "max_dd" ? ", closer to 0 is better" : ""}`} · grey = no runs</span>
    </div>
  );
}

function countKinds(ix: Indexed) {
  const c: Record<string, number> = {strategy: 0, book: 0, guru: 0, collection: 0};
  for (const x of ix.g.nodes) c[x.kind] = (c[x.kind] || 0) + 1;
  return c;
}

// ---------------------------------------------------------------- controls

function ViewTabs({tab, onChange}: {tab: Tab; onChange: (t: Tab) => void}) {
  const refs = useRef<(HTMLButtonElement | null)[]>([]);
  const key = (e: KeyboardEvent, i: number) => {
    const n = e.key === "ArrowRight" ? (i + 1) % VIEWS.length : e.key === "ArrowLeft" ? (i + VIEWS.length - 1) % VIEWS.length : null;
    if (n === null) return;
    e.preventDefault(); onChange(VIEWS[n].id); refs.current[n]?.focus();
  };
  return (
    <div className="kg-tabs" role="tablist" aria-label="Graph views">
      {VIEWS.map((t, i) => (
        <button key={t.id} ref={el => { refs.current[i] = el; }} type="button" role="tab" aria-selected={tab === t.id} tabIndex={tab === t.id ? 0 : -1}
          className={tab === t.id ? "on" : ""} onClick={() => onChange(t.id)} onKeyDown={e => key(e, i)}>{t.label}</button>
      ))}
    </div>
  );
}

const KIND_GROUPS: {label: string; kinds: Kind[]}[] = [
  {label: "Gurus & collections", kinds: ["guru", "collection"]}, {label: "Books", kinds: ["book"]}, {label: "Methods", kinds: ["method"]},
  {label: "Strategies", kinds: ["strategy"]}, {label: "Hubs", kinds: ["primitive", "concept", "style", "holding_bucket", "direction", "verdict", "market"]},
];
const CAGR_RANGE = {min: -0.2, max: 0.3, step: 0.01}, SHARPE_RANGE = {min: -1, max: 2, step: 0.05};

function FilterPanel({ix, filters, onChange, matched}: {ix: Indexed; filters: Filters; onChange: (f: Filters) => void; matched: number}) {
  const [wideOnce] = useState(() => typeof matchMedia !== "function" || matchMedia("(min-width: 861px)").matches);
  const set = (p: Partial<Filters>) => onChange({...filters, ...p});
  const styles = ix.g.nodes.filter(x => x.kind === "style");
  const total = ix.g.nodes.filter(x => x.kind === "strategy").length;
  return (
    <aside className="kg-filters" aria-label="Filters">
      <details open={wideOnce} className="kg-fold">
        <summary><b>{matched.toLocaleString("en-IN")}</b> of {total.toLocaleString("en-IN")} strategies</summary>
        <fieldset>
          <legend>Kind</legend>
          {KIND_GROUPS.map(gr => {
            const on = gr.kinds.every(k => filters.kinds.includes(k));
            return (
              <label key={gr.label} className="kg-check">
                <input type="checkbox" checked={on} onChange={() => set({kinds: on ? filters.kinds.filter(k => !gr.kinds.includes(k)) : [...filters.kinds, ...gr.kinds]})} />
                {gr.label}
              </label>
            );
          })}
          <p className="kg-hint">{filters.kinds.length ? "Only the ticked kinds are highlighted." : "All kinds shown."}</p>
        </fieldset>
        <label className="kg-field">Verdict
          <select value={filters.verdict} onChange={e => set({verdict: e.target.value as Filters["verdict"]})}>
            <option value="">Any</option><option value="significant">Has a SIGNIFICANT run</option>
            <option value="no_edge">Has a NO EDGE run</option><option value="thin_data">Has a THIN DATA run</option>
          </select>
        </label>
        <label className="kg-field">Holding period
          <select value={filters.holding} onChange={e => set({holding: e.target.value as Filters["holding"]})}>
            <option value="">Any</option><option value="le5">≤ 5 bars</option><option value="6to20">6–20 bars</option><option value="gt20">&gt; 20 bars</option>
          </select>
        </label>
        <label className="kg-field">Style
          <select value={filters.style} onChange={e => set({style: e.target.value})}>
            <option value="">Any</option>
            {styles.map(x => <option key={x.id} value={x.id.split(":")[1]}>{x.label}</option>)}
          </select>
        </label>
        <Slider label="Min median CAGR" value={filters.minCagr} range={CAGR_RANGE} fmt={v => pct(v, 0)} onChange={minCagr => set({minCagr})} />
        <Slider label="Min median Sharpe" value={filters.minSharpe} range={SHARPE_RANGE} fmt={v => num(v, 2)} onChange={minSharpe => set({minSharpe})} />
        <button type="button" className="dbtn sm" onClick={() => onChange({...DEFAULT_FILTERS})}>Reset filters</button>
      </details>
    </aside>
  );
}

function Slider({label, value, range, fmt, onChange}: {label: string; value: number | null; range: {min: number; max: number; step: number}; fmt: (v: number) => string; onChange: (v: number | null) => void}) {
  const v = value ?? range.min;
  return (
    <label className="kg-field kg-slider">
      <span>{label} <b>{value === null ? "Any" : fmt(value)}</b></span>
      <input type="range" min={range.min} max={range.max} step={range.step} value={v}
        aria-valuetext={value === null ? "Any" : fmt(value)}
        onChange={e => { const x = +e.target.value; onChange(x <= range.min ? null : Math.round(x / range.step) * range.step); }} />
    </label>
  );
}

// ---------------------------------------------------------------- the node card

function Best({r, market}: {r: MarketRollup; market: Market}) {
  if (r.best_cagr === null && r.best_sharpe === null) return null;
  const mk = market === "all" ? undefined : market;
  const link = (id: string | null) => runLink(id, undefined, mk);
  const run = (id: string | null) => (id ? decodeURIComponent(id.split("@")[1] || "") : "");
  return (
    <p className="kg-best">
      Single best run (optimistic): CAGR <b>{pct(r.best_cagr)}</b>{r.best_cagr_run && <> · <a href={link(r.best_cagr_run) || "#"} title={run(r.best_cagr_run)}>open run</a></>}
      {" "}· Sharpe <b>{num(r.best_sharpe)}</b>{r.best_sharpe_run && <> · <a href={link(r.best_sharpe_run) || "#"} title={run(r.best_sharpe_run)}>open run</a></>}
    </p>
  );
}

function NodeCard({pack, index, market, lens, imp, onSelect, onClose, onDiff, onPathFrom, floating}: {
  pack: LoadedPack; index: number; market: Market; lens: Lens; imp: number[]; onSelect: (id: string) => void; onClose: () => void;
  onDiff: () => void; onPathFrom: () => void; floating: boolean;
}) {
  const {ix} = pack, x = ix.g.nodes[index];
  const [detail, setDetail] = useState<Detail | null>(null);
  useEffect(() => {
    setDetail(null);
    if (x.kind === "strategy") loadDetail(pack.base, x.id).then(setDetail, () => setDetail(null));
  }, [pack.base, x.id, x.kind]);
  const link = pageLink(ix, x);
  const nb = ix.adj[index].map(i => ix.g.nodes[i]);
  const hubs = nb.filter(n => ["primitive", "concept", "style", "direction"].includes(n.kind));
  const parents = nb.filter(n => ["guru", "collection", "book"].includes(n.kind));
  const isHub = ["primitive", "concept", "style"].includes(x.kind);
  const r = x.rollups?.[market];
  const nums = keyNumbers(ix, index, market, lens, imp);
  return (
    <aside className={`kg-drawer ${floating ? "kg-ov kg-card" : ""}`} aria-label={`${KIND_LABEL[x.kind]}: ${x.label}`}>
      <header>
        <span className="kg-kind">{KIND_LABEL[x.kind]}{x.pub_year ? ` · ${x.pub_year}` : ""}</span>
        <h2>{x.label}</h2>
        <button type="button" className="kg-x" aria-label="Close details" onClick={onClose}>×</button>
      </header>
      <dl className="kg-stats kg-nums">
        {nums.map(n => <div key={n.label}><dt>{n.label}</dt><dd className={n.cls}>{n.value}</dd></div>)}
      </dl>
      {r && <Best r={r} market={market} />}
      <p className="kg-actions">
        {link && <a className="dbtn sm primary" href={link}>Open {KIND_LABEL[x.kind].toLowerCase()} page</a>}
        {isHub && <button type="button" className="dbtn sm" onClick={onDiff}>Compare across gurus</button>}
        <button type="button" className="dbtn sm" onClick={onPathFrom}>Path from here</button>
      </p>
      <details className="kg-more" open={!floating}>
        <summary>{x.kind === "strategy" ? "Rules, runs and links" : "All figures and links"}</summary>
        {r && <MarketStats r={r} market={market} />}
        {parents.length > 0 && <Chips label="In" nodes={parents} onSelect={onSelect} />}
        {hubs.length > 0 && <Chips label="Uses" nodes={hubs} onSelect={onSelect} />}
        {x.kind === "strategy" && detail && (
          <>
            <h3>Rules</h3>
            <ol className="kg-rules">{detail.rules.map(rl => <li key={rl.index}><em>{rl.kind}</em> {rl.text.replace(/^[FEAX]\|/, "")}</li>)}</ol>
            {detail.runs.length > 0 && <Runs runs={detail.runs} market={market} variant={x.id.split(":")[1]} />}
          </>
        )}
        {x.kind === "strategy" && !detail && <p className="kg-hint">Loading rules and runs…</p>}
      </details>
    </aside>
  );
}

function Chips({label, nodes, onSelect}: {label: string; nodes: UiNode[]; onSelect: (id: string) => void}) {
  return (
    <div className="kg-chips"><span>{label}</span>
      {nodes.map(n => <button key={n.id} type="button" className="kg-chip" onClick={() => onSelect(n.id)}>{n.label}</button>)}
    </div>
  );
}

/** "basket:us_sp500:AAPL" -> "AAPL · S&P 500"; "Crude Oil (Norgate &CL)" -> "Crude Oil". Display only. */
const BASKETS: Record<string, string> = {us_sp500: "S&P 500", nifty50: "Nifty 50"};
export const instrumentLabel = (s: string) => {
  const b = /^basket:([^:]+):(.+)$/.exec(s);
  return b ? `${b[2]} · ${BASKETS[b[1]] || b[1]}` : s.replace(/\s*\(Norgate [^)]*\)$/, "");
};
const VERDICT_LABEL = {significant: "SIGNIFICANT", no_edge: "NO EDGE", thin_data: "THIN DATA"} as const;
function Runs({runs, market, variant}: {runs: Detail["runs"]; market: Market; variant: string}) {
  const [all, setAll] = useState(false);
  const rows = runs.filter(r => market === "all" || r.market === market).sort((a, b) => (b.sharpe ?? -9) - (a.sharpe ?? -9));
  const shown = all ? rows : rows.slice(0, 8);
  if (!rows.length) return <p className="kg-hint">No runs in this market.</p>;
  return (
    <>
      <h3>Runs <small>{rows.filter(r => r.verdict === "significant").length}/{rows.length} significant</small></h3>
      <div className="kg-tablewrap">
        <table className="tbl kg-runs">
          <thead><tr><th>Instrument</th><th className="n">Sharpe</th><th className="n">CAGR</th><th>Verdict</th></tr></thead>
          <tbody>{shown.map(r => (
            <tr key={r.id}>
              <td><a href={runLink(r.id, r.instrument, r.market) || `#/s/${variant}`} title={`${r.instrument} · ${r.trades ?? "–"} trades`}>{instrumentLabel(r.instrument)}</a>{!r.zero_cost && <em> (with costs)</em>}</td>
              <td className="n">{num(r.sharpe)}</td><td className="n">{pct(r.cagr)}</td>
              <td className={`kg-v ${r.verdict}`}>{VERDICT_LABEL[r.verdict]}</td>
            </tr>
          ))}</tbody>
        </table>
      </div>
      {rows.length > 8 && <button type="button" className="link" onClick={() => setAll(a => !a)}>{all ? "Show fewer" : `Show all ${rows.length}`}</button>}
    </>
  );
}
