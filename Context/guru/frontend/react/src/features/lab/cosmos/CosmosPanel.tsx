/** The Cosmos tab (docs/kg/KG_ARCHITECTURE.md §3): the indicator catalogue as a 3D map, built in the browser from the live
 *  catalogue and the lab's rule table, shown only when every gate passes. Loaded lazily with three.js.
 *  Laid out like the lab's other tabs (a header row of the lab's controls, the numbers, then the work area with a side card),
 *  in the active theme's colours: a light star atlas on light themes, a night sky on dark ones, switchable. */
import { useEffect, useMemo, useRef, useState, type CSSProperties } from "react";
import { INDICATOR_RULES } from "../indicator-rules";
import { firstRule } from "../defaults";
import { describeNode, EXIT_PRESETS } from "../rule-tree";
import type { Catalogue, Indicator, RuleNode } from "../types";
import { Segmented } from "../ui";
import { buildGraph, headlines, type GNode, type Graph } from "./graph";
import { verify } from "./verify";
import { css, hex, layout, luminance, type ColourBy, type Galaxy, type SkyMode, type ThemeInput, type View } from "./layout";

/** A category's full size: its cluster plus its building blocks drawn at the centre. */
const total = (g: Galaxy) => g.count + (g.atCentre ?? 0);
import { ONTOLOGY, type PatternId } from "./ontology";
import { createScene, type SceneApi } from "./scene";
import "./cosmos.css";

export interface CosmosProps {
  catalogue: Catalogue;
  /** Adds the indicator to the chart; returns why it cannot be added, or null when it was. */
  onChart(ind: Indicator): string | null;
  /** Makes the indicator's own rules (or the lab's generic first rule) the strategy. */
  onUse(ind: Indicator): void;
}
const SOURCES = [["explicit", "Own rule"], ["generic", "Generic rule"], ["listed_only", "Listed only"]] as const;
const n = (v: number) => v.toLocaleString("en-IN");
const ddmmyyyy = (d: Date) => `${String(d.getDate()).padStart(2, "0")}-${String(d.getMonth() + 1).padStart(2, "0")}-${d.getFullYear()}`;
/** The active theme's tokens. Unreadable (tests): the sky's defaults. */
function readTheme(): Omit<ThemeInput, "mode"> & { dark: boolean } {
  const cs = getComputedStyle(document.documentElement), tok = (k: string) => hex(cs.getPropertyValue(k)) ?? undefined;
  const night = tok("--bg");
  return { accent: tok("--blue"), paper: tok("--card"), ink: tok("--ink"), night, dark: !!night && luminance(night) < 0.2 };
}

export default function CosmosPanel({ catalogue, onChart, onUse }: CosmosProps) {
  const byId = useMemo(() => new Map(catalogue.indicators.map((i) => [i.id, i])), [catalogue]);
  const { graph, gates } = useMemo(() => {
    const g = buildGraph({ indicators: catalogue.indicators, rules: INDICATOR_RULES, genericRule: (i) => firstRule(i, {}),
      presets: EXIT_PRESETS.map((p) => ({ id: p.id, label: p.label(false) })) });
    const scope = new Set(catalogue.indicators.map((i) => i.id)), computed = new Set(catalogue.indicators.filter((i) => i.computed).map((i) => i.id));
    return { graph: g, gates: verify(g, { scope, computed }) };
  }, [catalogue]);
  const failed = gates.filter((r) => !r.pass);
  const h = useMemo(() => headlines(graph), [graph]);
  const nodes = useMemo(() => new Map(graph.nodes.map((x) => [x.id, x])), [graph]);
  const [view, setView] = useState<View>("indicators"), [colourBy, setColourBy] = useState<ColourBy>("category");
  // the theme can change while the tab is open (the theme dots in the top bar): follow it; the sky mode follows it unless chosen
  const [theme, setTheme] = useState(readTheme), [skyPick, setSkyPick] = useState<SkyMode | null>(null);
  useEffect(() => {
    // a new theme opens in its own mode (only data-theme: the page's scroll library toggles classes on <html> as you scroll)
    const mo = new MutationObserver((list) => { setTheme(readTheme()); if (list.some((m) => m.attributeName === "data-theme")) setSkyPick(null); });
    mo.observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme", "data-mode"] });
    return () => mo.disconnect();
  }, []);
  const mode: SkyMode = skyPick ?? (theme.dark ? "dark" : "light");
  const themeKey = JSON.stringify([theme, mode]);
  const sky = useMemo(() => layout(graph, view, colourBy, { ...theme, mode }), [graph, view, colourBy, themeKey]); // eslint-disable-line react-hooks/exhaustive-deps
  const skyVars = { "--cz-sky": css(sky.theme.sky), "--cz-accent": css(sky.theme.accent), "--cz-glow": css(sky.theme.glow), "--cz-ink": css(sky.theme.plain), "--cz-muted": css(sky.theme.muted) } as CSSProperties;
  const groupOf = useMemo(() => new Map(sky.stars.map((s) => [s.id, s.group])), [sky]);
  const [query, setQuery] = useState(""), [need, setNeed] = useState(""), [placement, setPlacement] = useState(""), [source, setSource] = useState("");
  const [selected, setSelected] = useState<string | null>(null), [galaxy, setGalaxy] = useState<string | null>(null);
  const [hover, setHover] = useState<{ id: string; x: number; y: number } | null>(null);
  const [refusal, setRefusal] = useState(""), [noGl, setNoGl] = useState(false), [rotate, setRotate] = useState(false), [moved, setMoved] = useState(false);
  const host = useRef<HTMLDivElement>(null), labels = useRef<HTMLDivElement>(null), stage = useRef<HTMLDivElement>(null), scene = useRef<SceneApi | null>(null);
  const shownView = useRef<View | null>(null);

  const needsOf = useMemo(() => {
    const m = new Map<string, Set<string>>();
    for (const e of graph.edges) if (e.type === "needs_data") (m.get(e.from) ?? m.set(e.from, new Set()).get(e.from)!).add(e.to.slice(5));
    return m;
  }, [graph]);
  const filtering = !!(query.trim() || need || placement || source);
  const matches = useMemo(() => {
    const q = query.trim().toLowerCase();
    // exact id or name first ("rsi" finds RSI itself), then names that start with the text, then the rest
    const rank = (x: GNode) => { const name = x.name.toLowerCase(), id = x.id.slice(10); return id === q || name === q ? 0 : id.startsWith(q) || name.startsWith(q) ? 1 : 2; };
    const found = graph.nodes.filter((x) => x.kind === "indicator" && (!q || x.name.toLowerCase().includes(q) || x.id.slice(10).includes(q))
      && (!placement || x.attrs.placement === placement) && (!source || x.attrs.rule_source === source)
      && (!need || (need === "none" ? !needsOf.has(x.id) : needsOf.get(x.id)?.has(need))));
    return q ? found.map((x) => [rank(x), x] as const).sort((a, b) => a[0] - b[0]).map(([, x]) => x) : found;
  }, [graph, query, need, placement, source, needsOf]);
  const near = useMemo(() => {
    const s: string[] = [];
    if (selected) for (const l of sky.links) { if (l.from === selected) s.push(l.to); if (l.to === selected) s.push(l.from); }
    return [...new Set(s)];
  }, [selected, sky]);

  // the scene lives as long as the panel; a new view replaces the sky, a colour or theme change keeps the camera
  useEffect(() => {
    if (!host.current || !labels.current || failed.length) return;
    const s = createScene(host.current, labels.current, { hover: (id, x, y) => setHover(id ? { id, x, y } : null), pick: setSelected,
      pickGalaxy: (id) => { setSelected(null); setGalaxy(id); scene.current?.focusGalaxy(id); } });
    if (!s) { setNoGl(true); return; }
    scene.current = s;
    return () => { s.dispose(); scene.current = null; shownView.current = null; };
  }, [failed.length]);
  useEffect(() => { scene.current?.setSky(sky, shownView.current === view); shownView.current = view; }, [sky, noGl]); // eslint-disable-line react-hooks/exhaustive-deps
  useEffect(() => {
    const match = new Set(matches.map((x) => x.id)), dimOf = new Map(sky.stars.map((s) => [s.id, s.dim])), close = new Set(near);
    scene.current?.setEmphasis((id) => {
      const base = dimOf.get(id) ? 0.3 : 1;
      if (selected) return id === selected || close.has(id) ? Math.max(base, 0.75) : 0.2 * base;
      if (galaxy && groupOf.get(id) !== galaxy && groupOf.get(id) !== "core") return 0.08;
      return filtering && id.startsWith("indicator:") && !match.has(id) ? 0.06 : base;
    }, selected, near);
  }, [sky, matches, filtering, selected, near, galaxy, groupOf]);
  useEffect(() => scene.current?.setRotate(rotate), [rotate]);
  useEffect(() => setRefusal(""), [selected]);
  const wasSelected = useRef<string | null>(null);
  useEffect(() => { if (wasSelected.current && !selected) scene.current?.back(); wasSelected.current = selected; }, [selected]);
  // the selected indicator's twins: the cluster lines that touch it, with what they share
  const twins = useMemo(() => selected ? sky.links.filter((l) => l.kind === "sib" && (l.from === selected || l.to === selected))
    .map((l) => ({ id: l.from === selected ? l.to : l.from, shared: l.shared ?? [] })) : [], [selected, sky]);
  useEffect(() => {
    const esc = (e: KeyboardEvent) => { if (e.key === "Escape") setSelected(null); };
    window.addEventListener("keydown", esc);
    return () => window.removeEventListener("keydown", esc);
  }, []);

  const pickAndFly = (id: string) => setSelected(id);
  // a selection (click, name, search, chip) frames the star with all its links; clearing it eases back to the view before
  useEffect(() => {
    if (!selected) return;
    const near = sky.links.filter((l) => l.from === selected || l.to === selected).map((l) => (l.from === selected ? l.to : l.from));
    scene.current?.frame(selected, near);
  }, [selected]); // eslint-disable-line react-hooks/exhaustive-deps
  // the ticker tape: the core's members by how many are built on (or rules sit at) each, like a quote board
  const ticker = useMemo(() => {
    const count = new Map<string, number>(); for (const l of sky.links) if (l.kind !== "sib") count.set(l.to, (count.get(l.to) ?? 0) + 1);
    return sky.stars.filter((s) => s.hub).map((s) => ({ id: s.id, name: s.name, n: count.get(s.id) ?? 0, sym: s.kind === "level" ? `LVL ${s.name.replace(/^Level /, "")}` : s.id.slice(10).toUpperCase() }))
      .sort((a, b) => b.n - a.n || a.sym.localeCompare(b.sym));
  }, [sky]);
  const toGalaxy = (id: string | null) => { setSelected(null); setGalaxy(id); scene.current?.focusGalaxy(id); };
  const switchView = (v: View) => { setView(v); setSelected(null); setGalaxy(null); };
  const needs = useMemo(() => graph.nodes.filter((x) => x.kind === "data_need").map((x) => x.name).sort(), [graph]);
  const galaxies = useMemo(() => [...sky.galaxies].sort((a, b) => total(b) - total(a) || a.name.localeCompare(b.name)), [sky]);
  const selNode = selected ? nodes.get(selected) : undefined;
  const rulesView = view === "rules";
  const nums: [string, number][] = [["Indicators", h.H1_catalogue_entries], ["Computed", h.H2.computed], ["Listed only", h.H2.listed_only],
    ["Own rule", h.H3.own_rule], ["Generic rule", h.H3.generic_rule], ["With an exit", h.H4.has_exit], ["No exit", h.H4.no_exit],
    ["Built-from links", h.H6_built_from], ["Common levels", h.H7_level_nodes]];

  return (
    <section className="lab-cosmos" data-sky={mode} aria-labelledby="cos-title" style={skyVars}>
      <div className="cos-head">
        <div>
          <h2 id="cos-title" className="box-h">Indicator cosmos</h2>
          <p className="cap">{rulesView ? "Each indicator sits in the pattern it enters on; the centre holds the levels rules share." : "Each category is a cluster; the centre holds the building blocks other indicators are made from."} As of {ddmmyyyy(new Date())}.</p>
        </div>
        <div className="cos-tools">
          <Segmented<View> label="View" value={view} onChange={switchView} options={[{ value: "indicators", label: "Indicators" }, { value: "rules", label: "Entry & exit" }]} />
          <Segmented<ColourBy> label="Colour" value={colourBy} onChange={setColourBy} options={[{ value: "category", label: "By category" }, { value: "rule", label: "By rule" }]} />
          <Segmented<SkyMode> label="Sky" value={mode} onChange={setSkyPick} options={[{ value: "light", label: "Light" }, { value: "dark", label: "Dark" }]} />
          <button type="button" className="dbtn sm" aria-pressed={rotate} onClick={() => setRotate((r) => !r)}>Rotate</button>
          <button type="button" className="dbtn sm" onClick={() => toGalaxy(null)}>Reset view</button>
        </div>
      </div>
      <dl className="cos-nums" aria-label="Headline numbers">
        {nums.map(([k, v]) => <div key={k}><dt>{k}</dt><dd>{n(v)}</dd></div>)}
        {filtering && <div className="cos-shown"><dt>Shown</dt><dd>{n(matches.length)}</dd></div>}
      </dl>
      <div className="cos-frame">
        <div className="cos-stage" ref={stage} onPointerDown={() => setMoved(true)} onWheel={() => setMoved(true)}>
          <div className="cos-canvas" ref={host} hidden={noGl || !!failed.length} />
          <div className="cos-labels" ref={labels} aria-hidden="true" hidden={noGl} />
          {failed.length > 0 && <div className="cos-fail" role="alert">The cosmos is not shown: check {failed.map((r) => `${r.gate} (${r.detail})`).join("; ")} did not pass.</div>}
          {noGl && <NoGlList matches={matches} filtering={filtering} onPick={setSelected} />}
          {!noGl && !failed.length && <ul className="cos-legend" aria-label="Legend">
            <li><i className="dot" />{rulesView ? "Indicator, in its entry pattern" : "Indicator"}</li>
            <li><i className="hub" />{rulesView ? "Common level" : "Building block"}</li>
            {rulesView ? <li><i className="ring" />Generic rule</li> : <li><i className="faint" />Listed only</li>}
            <li><i className="arc" />{rulesView ? "Rule at that level" : "Built from"}</li>
            <li><i className="sib" />Close relatives</li>
          </ul>}
          {!noGl && !failed.length && !moved && !selected && !galaxy && <p className="cos-hint">Drag to turn · scroll to zoom · click a star or a cluster name</p>}
          {!noGl && !failed.length && ticker.length > 0 && (
            <div className="cos-ticker" aria-label={`${sky.core.name}: how many are built on each`}>
              <div className="track">{[...ticker, ...ticker].map((x, k) => {
                const copy = k >= ticker.length; // the second copy only makes the tape loop seamlessly
                return <button key={k} type="button" tabIndex={copy ? -1 : 0} aria-hidden={copy || undefined} title={x.name} onClick={() => pickAndFly(x.id)}><b>{x.sym}</b><span>{x.n.toLocaleString("en-IN")}</span></button>;
              })}</div>
            </div>)}
          {/* the crosshair is for the overview; an unfolded cluster or a selection already names what matters */}
          {hover && !noGl && !selected && !galaxy && <Crosshair node={nodes.get(hover.id)} x={hover.x} y={hover.y} stage={stage.current} />}
        </div>

        <aside className="cos-side" aria-label={selNode ? `${selNode.name} details` : "Cosmos guide"}>
          <div className="cos-find">
            <input type="search" aria-label="Find an indicator" placeholder="Find an indicator" value={query} onChange={(e) => setQuery(e.target.value)}
              onKeyDown={(e) => { if (e.key === "Enter" && matches[0]) { pickAndFly(matches[0].id); setQuery(""); } else if (e.key === "Escape") setQuery(""); }} />
            {query.trim() && (
              <ul className="cos-hits" role="listbox" aria-label="Matching indicators">
                {matches.slice(0, 8).map((x) => <li key={x.id}><button type="button" role="option" aria-selected={selected === x.id} onClick={() => { pickAndFly(x.id); setQuery(""); }}>{x.name}<small>{String(x.attrs.category)}</small></button></li>)}
                {!matches.length && <li className="cos-none">No indicator matches.</li>}
              </ul>)}
            <div className="cos-filters">
              <select aria-label="Data need" value={need} onChange={(e) => setNeed(e.target.value)}><option value="">Any data</option><option value="none">Price only</option>{needs.map((c) => <option key={c} value={c}>Needs {c.replace(/_/g, " ")}</option>)}</select>
              <select aria-label="Placement" value={placement} onChange={(e) => setPlacement(e.target.value)}><option value="">Price or pane</option><option value="price">On price</option><option value="pane">Own pane</option></select>
              <select aria-label="Rule source" value={source} onChange={(e) => setSource(e.target.value)}><option value="">Any rule</option>{SOURCES.map(([v, l]) => <option key={v} value={v}>{l}</option>)}</select>
            </div>
          </div>
          <div className="cos-side-body">
            {selNode ? <>
              <div className="cos-card-h">
                <span className="cos-kind">{kindWord(selNode, sky.stars.find((s) => s.id === selNode.id)?.hub)}</span>
                <button type="button" className="dbtn sm ghost" aria-label="Close details" onClick={() => setSelected(null)}>×</button>
              </div>
              <Card node={selNode} graph={graph} nodes={nodes} catalogue={catalogue} ind={byId.get(selNode.id.slice(10))} twins={twins} twinLabel="Closest relatives"
                refusal={refusal} onPick={pickAndFly} onChart={(ind) => setRefusal(onChart(ind) ?? "")} onUse={onUse} />
            </> : <Guide rulesView={rulesView} core={sky.core} galaxies={galaxies} galaxy={galaxy} gates={gates} onGalaxy={toGalaxy} />}
          </div>
        </aside>
      </div>
    </section>
  );
}

function kindWord(node: GNode, hub?: boolean) {
  if (node.kind === "level") return "Common level";
  if (node.kind !== "indicator") return node.kind.replace("_", " ");
  return `${hub ? "Building block" : "Indicator"} · ${String(node.attrs.category)}`;
}

function Guide({ rulesView, core, galaxies, galaxy, gates, onGalaxy }: {
  rulesView: boolean; core: { name: string; count: number }; galaxies: Galaxy[];
  galaxy: string | null; gates: ReturnType<typeof verify>; onGalaxy(id: string | null): void;
}) {
  return <>
    <h3 className="cos-h">How to read it</h3>
    <ul className="cos-bullets">
      {rulesView ? <>
        <li>Each cluster is an <b>entry pattern</b>; its stars are the indicators that enter a trade that way. Lines inside a cluster join indicators with the <b>same exit and level</b> (or the same blocks).</li>
        <li>The centre holds the <b>{core.count} common levels</b> (used by {ONTOLOGY.level_node_min_uses}+ rules); each line ties a rule to its level.</li>
        <li>A <b>ringed star</b> has no rule of its own: it uses the lab's generic rule and has no exit of its own.</li>
      </> : <>
        <li>Each cluster is a <b>category</b>; a star is one indicator, larger when it is made from more building blocks. Lines inside a cluster join each indicator to its <b>closest relatives</b>: the same building blocks first, then the same entry, exit and level, then the same data and placement. Click a cluster to <b>unfold</b> it.</li>
        <li>The centre holds the <b>{core.count} building blocks</b> (SMA, EMA, Highest, ...). Dots flow out along each line to the indicators built on that block.</li>
        <li><b>Faint stars</b> are listed only: the engine does not compute them yet.</li>
      </>}
      <li><b>Drag</b> to turn, <b>scroll</b> to zoom, <b>right-drag</b> to move. Click a star for its details; <kbd>Esc</kbd> clears it.</li>
    </ul>
    <h3 className="cos-h">{galaxies.length} {rulesView ? "entry patterns" : "categories"}</h3>
    <ul className="cos-groups">
      <li><button type="button" aria-pressed={galaxy === null} onClick={() => onGalaxy(null)}>Whole map<span /></button></li>
      {galaxies.map((g) => <li key={g.id}><button type="button" aria-pressed={galaxy === g.id} onClick={() => onGalaxy(g.id)}
        style={{ "--w": `${(100 * total(g)) / Math.max(1, galaxies[0] ? total(galaxies[0]) : 1)}%`, "--c": css(g.color) } as CSSProperties}><i style={{ background: css(g.color) }} />{g.name}
        {!!g.atCentre && <small>{g.atCentre} at the centre</small>}<span>{n(total(g))}</span></button></li>)}
    </ul>
    {!rulesView && <p className="cos-sum">{n(galaxies.reduce((s, g) => s + total(g), 0))} in all: {n(galaxies.reduce((s, g) => s + g.count, 0))} in the clusters + {core.count} building blocks at the centre</p>}
    <details className="cos-how">
      <summary>How this is calculated</summary>
      <ul>
        <li>Built in your browser from the engine catalogue and the lab's rule table (<code>indicator-rules.ts</code>); nothing is inferred or estimated.</li>
        <li><b>Built from</b>: a definition that calls another catalogue indicator by name, written as <code>name(</code>. Every indicator called this way sits in the centre.</li>
        <li><b>Entry pattern</b>: each rule sorted into one of {Object.keys(ONTOLOGY.rule_patterns).length} fixed patterns. Rules are long-side; shorts mirror them.</li>
        <li>Checks: {gates.map((r) => `${r.gate} ${r.pass ? "pass" : "FAIL"}`).join(" · ")}. Quote grounding (G4) and the rebuild check (G8) run in the test suite.</li>
      </ul>
    </details>
  </>;
}

/** A chart crosshair snapped to the hovered star: dashed lines across the map, its name tagged on the right edge like a price,
 *  its category on the bottom edge like a time. */
function Crosshair({ node, x, y, stage }: { node?: GNode; x: number; y: number; stage: HTMLElement | null }) {
  if (!node || !stage) return null;
  const r = stage.getBoundingClientRect(), left = x - r.left, top = y - r.top;
  if (!Number.isFinite(left) || !Number.isFinite(top)) return null;
  const sub = node.kind === "indicator" ? String(node.attrs.category) : node.kind === "level" ? "Common level" : node.kind.replace("_", " ");
  return (
    <div className="cos-cross" aria-hidden="true">
      <i className="h" style={{ top }} /><i className="v" style={{ left }} />
      <span className="tag-y" style={{ top }}>{node.name}</span>
      <span className="tag-x" style={{ left }}>{sub}</span>
    </div>
  );
}

function NoGlList({ matches, filtering, onPick }: { matches: GNode[]; filtering: boolean; onPick(id: string): void }) {
  const shown = matches.slice(0, 60);
  return (
    <div className="cos-list">
      <p>This browser cannot draw the 3D sky (no WebGL). {filtering ? "Matching indicators:" : "Use the search or filters, or pick one here:"}</p>
      <ul>{shown.map((x) => <li key={x.id}><button type="button" onClick={() => onPick(x.id)}>{x.name}</button> <small>{String(x.attrs.category)}</small></li>)}</ul>
      {matches.length > shown.length && <p>and {matches.length - shown.length} more</p>}
    </div>
  );
}

function Card({ node, graph, nodes, catalogue, ind, twins, twinLabel, refusal, onPick, onChart, onUse }: {
  node: GNode; graph: Graph; nodes: Map<string, GNode>; catalogue: Catalogue; ind?: Indicator; twins: { id: string; shared: string[] }[]; twinLabel: string; refusal: string;
  onPick(id: string): void; onChart(ind: Indicator): void; onUse(ind: Indicator): void;
}) {
  const out = graph.edges.filter((e) => e.from === node.id), into = graph.edges.filter((e) => e.to === node.id);
  const chip = (id: string) => <button key={id} type="button" onClick={() => onPick(id)}>{nodes.get(id)?.name ?? id}</button>;
  // up to 12: chips; more (SMA is used by 119): a breakdown by category, each row a bar that opens to its indicators
  const chips = (ids: string[], label: string) => {
    if (!ids.length) return null;
    if (ids.length <= 12) return <div className="cos-chips"><p className="cos-k">{label} <small>{ids.length}</small></p><p>{ids.map(chip)}</p></div>;
    const by = new Map<string, string[]>();
    for (const id of ids) { const c = String(nodes.get(id)?.attrs.category ?? "Other"); (by.get(c) ?? by.set(c, []).get(c)!).push(id); }
    const groups = [...by].sort((a, b) => b[1].length - a[1].length || a[0].localeCompare(b[0])), top = groups[0][1].length;
    return <div className="cos-groups-list"><p className="cos-k">{label} <small>{ids.length} in {groups.length} categories</small></p>
      {groups.map(([c, list]) => <details key={c}><summary style={{ "--w": `${(100 * list.length) / top}%` } as CSSProperties}><span>{c}</span><b>{list.length}</b></summary>
        <p className="cos-chips-in">{[...list].sort((a, b) => (nodes.get(a)?.name ?? a).localeCompare(nodes.get(b)?.name ?? b)).map(chip)}</p></details>)}</div>;
  };
  const rule = (side: "entry" | "exit") => {
    const e = out.find((x) => x.type === (side === "entry" ? "enters_on" : "exits_on"));
    if (!e || !ind) return null;
    const own = INDICATOR_RULES[ind.id], r: RuleNode | null | undefined = own ? own[side] : side === "entry" ? firstRule(ind, {}) : null;
    const pattern = ONTOLOGY.rule_patterns[e.to.slice(8) as PatternId]?.name ?? e.to;
    return <div className="cos-rule"><p className="cos-k">{side === "entry" ? "Entry" : "Exit"} <small>{pattern}{e.attrs.rule_source === "generic" ? " · generic" : ""}</small></p>
      <p>{r ? describeNode(r, catalogue) : "No exit of its own; a ready-made exit or a stop closes the trade."}</p>
      <p className="cos-ref" title={e.receipt.verbatim_quote}>Source: {e.receipt.source_ref.replace(/^frontend\/react\/src\/features\/lab\//, "")}</p></div>;
  };
  if (node.kind === "indicator" && ind) {
    const note = INDICATOR_RULES[ind.id]?.tv;
    return <>
      <h3 className="cos-title">{ind.name}</h3>
      <p className="cos-sub">{ind.placement === "price" ? "On price" : "Own pane"} · {ind.computed ? "computed" : "listed only"}</p>
      {ind.definition && <p className="cos-def">{ind.definition}</p>}
      {!ind.computed && ind.note && <p className="cos-note">{ind.note}</p>}
      {rule("entry")}{rule("exit")}
      {note && <p className="cos-ref">Rule note: {note}</p>}
      {chips(out.filter((e) => e.type === "built_from").map((e) => e.to), "Built from")}
      {chips(into.filter((e) => e.type === "built_from").map((e) => e.from), "Used by")}
      {twins.length > 0 && <div className="cos-twins"><p className="cos-k">{twinLabel} <small>{twins.length}</small></p>
        <ul>{twins.map((t) => <li key={t.id}><button type="button" onClick={() => onPick(t.id)}>{nodes.get(t.id)?.name ?? t.id}</button><span>{t.shared.join(" · ")}</span></li>)}</ul></div>}
      {ind.computed && <div className="cos-acts">
        <button type="button" className="dbtn sm" onClick={() => onChart(ind)}>Open on chart</button>
        <button type="button" className="dbtn sm primary" onClick={() => onUse(ind)}>Use as entry</button>
      </div>}
      {refusal && <p className="cos-note" role="status">{refusal}</p>}
    </>;
  }
  const by = (t: string) => [...new Set(into.filter((e) => e.type === t).map((e) => e.from))];
  return <>
    <h3 className="cos-title">{node.name}</h3>
    {chips(by("uses_level"), "Rules at this level")}
    {chips(by("enters_on"), "Entries")}{chips(by("exits_on"), "Exits")}
  </>;
}
