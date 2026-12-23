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
import { createScene, type CameraPose, type SceneApi } from "./scene";
import { createDrone } from "./sound";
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
type Stop = { group: string | null; star: string | null; pose?: CameraPose };
const overview = (): Stop => ({ group: null, star: null });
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
    const mo = new MutationObserver(() => { setTheme(readTheme()); setSkyPick(null); });
    mo.observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });
    return () => mo.disconnect();
  }, []);
  const mode: SkyMode = skyPick ?? (theme.dark ? "dark" : "light");
  const themeKey = JSON.stringify([theme, mode]);
  const sky = useMemo(() => layout(graph, view, colourBy, { ...theme, mode }), [graph, view, colourBy, themeKey]); // eslint-disable-line react-hooks/exhaustive-deps
  const skyVars = { "--cz-sky": css(sky.theme.sky), "--cz-accent": css(sky.theme.accent), "--cz-glow": css(sky.theme.glow), "--cz-ink": css(sky.theme.plain), "--cz-muted": css(sky.theme.muted) } as CSSProperties;
  const groupOf = useMemo(() => new Map(sky.stars.map((s) => [s.id, s.group])), [sky]);
  const [query, setQuery] = useState(""), [need, setNeed] = useState(""), [placement, setPlacement] = useState(""), [ruleSrc, setRuleSrc] = useState("");
  const [trail, setTrail] = useState<Stop[]>(() => [overview()]);
  const activeStop = trail[trail.length - 1];
  const { group: galaxy, star: selected } = activeStop;
  const visualSelected = selected && groupOf.has(selected) ? selected : null;
  const navigation = useRef<{ pick(id: string): void; category(id: string): void }>({ pick: () => {}, category: () => {} });
  const [hover, setHover] = useState<{ id: string; x: number; y: number } | null>(null);
  const [refusal, setRefusal] = useState(""), [noGl, setNoGl] = useState(false), [rotate, setRotate] = useState(true), [moved, setMoved] = useState(false);
  const host = useRef<HTMLDivElement>(null), labels = useRef<HTMLDivElement>(null), stage = useRef<HTMLDivElement>(null), scene = useRef<SceneApi | null>(null);
  const shownView = useRef<View | null>(null), shownStop = useRef<Stop | null>(null);
  const [collapsed, setCollapsed] = useState(false), [menu, setMenu] = useState(false), [source, setSourceOpen] = useState<string | null>(null);
  const cosmosRoot = useRef<HTMLElement>(null), frame = useRef<HTMLDivElement>(null), wasCollapsed = useRef(false);
  const [directory, setDirectory] = useState(false);
  const sideBody = useRef<HTMLDivElement>(null);
  useEffect(() => { if (sideBody.current) sideBody.current.scrollTop = 0; }, [directory, galaxy, selected]);
  const [presenting, setPresenting] = useState(false);
  useEffect(() => {
    const root = cosmosRoot.current, area = frame.current;
    if (!root || !area || presenting) return;
    const fit = () => {
      const top = Math.max(0, area.getBoundingClientRect().top);
      root.style.setProperty("--cos-available-height", `${Math.max(420, window.innerHeight - top - 8)}px`);
    };
    fit();
    const observer = typeof ResizeObserver === "function" ? new ResizeObserver(fit) : null;
    observer?.observe(root);
    window.addEventListener("resize", fit);
    return () => { observer?.disconnect(); window.removeEventListener("resize", fit); };
  }, [presenting, galaxy, selected, mode]);
  const present = () => {
    if (presenting) {
      setPresenting(false); setCollapsed(wasCollapsed.current);
      if (document.fullscreenElement === cosmosRoot.current) void document.exitFullscreen().catch(() => {});
      return;
    }
    wasCollapsed.current = collapsed; setCollapsed(true); setPresenting(true);
    // A fixed, viewport-sized view is the fallback when the fullscreen API is unavailable.
    void cosmosRoot.current?.requestFullscreen?.().catch(() => {});
  };
  useEffect(() => {
    const changed = () => {
      if (presenting && !document.fullscreenElement) { setPresenting(false); setCollapsed(wasCollapsed.current); }
    };
    document.addEventListener("fullscreenchange", changed);
    return () => document.removeEventListener("fullscreenchange", changed);
  }, [presenting]);
  const [lines, setLines] = useState({ threads: true, relatives: true, arches: false }), [sound, setSound] = useState(false);
  const drone = useRef<ReturnType<typeof createDrone> | null>(null);

  const needsOf = useMemo(() => {
    const m = new Map<string, Set<string>>();
    for (const e of graph.edges) if (e.type === "needs_data") (m.get(e.from) ?? m.set(e.from, new Set()).get(e.from)!).add(e.to.slice(5));
    return m;
  }, [graph]);
  const filtering = !!(query.trim() || need || placement || ruleSrc);
  const matches = useMemo(() => {
    const q = query.trim().toLowerCase();
    // exact id or name first ("rsi" finds RSI itself), then names that start with the text, then the rest
    const rank = (x: GNode) => { const name = x.name.toLowerCase(), id = x.id.slice(10); return id === q || name === q ? 0 : id.startsWith(q) || name.startsWith(q) ? 1 : 2; };
    const found = graph.nodes.filter((x) => x.kind === "indicator" && (!q || x.name.toLowerCase().includes(q) || x.id.slice(10).includes(q))
      && (!placement || x.attrs.placement === placement) && (!ruleSrc || x.attrs.rule_source === ruleSrc)
      && (!need || (need === "none" ? !needsOf.has(x.id) : needsOf.get(x.id)?.has(need))));
    return q ? found.map((x) => [rank(x), x] as const).sort((a, b) => a[0] - b[0]).map(([, x]) => x) : found;
  }, [graph, query, need, placement, ruleSrc, needsOf]);
  const near = useMemo(() => {
    const s: string[] = [];
    if (selected) for (const l of sky.links) { if (l.from === selected) s.push(l.to); if (l.to === selected) s.push(l.from); }
    return [...new Set(s)];
  }, [selected, sky]);

  const captureTrail = () => trail.map((step, i) => i === trail.length - 1 ? { ...step, pose: scene.current?.captureView() } : step);
  const returnTo = (index: number) => {
    if (index === trail.length - 1) return;
    setHover(null); setSourceOpen(null); setTrail(trail.slice(0, index + 1));
  };
  const goBack = () => { if (trail.length > 1) returnTo(trail.length - 2); };
  const toGalaxy = (id: string | null) => {
    setHover(null); setSourceOpen(null);
    const root = captureTrail()[0];
    setTrail(id ? [root, { group: id, star: null }] : [root]);
  };
  const pickAndFly = (id: string) => {
    if (id === selected || !nodes.has(id)) return;
    const group = groupOf.get(id) ?? galaxy;
    const path = captureTrail();
    if (!galaxy && !selected && group) path.push({ group, star: null });
    setHover(null); setSourceOpen(null);
    setTrail([...path, { group, star: id }]);
  };
  navigation.current = { pick: pickAndFly, category: toGalaxy };
  const switchView = (v: View) => { if (v !== view) { setTrail([overview()]); setHover(null); setView(v); } };

  // the scene lives as long as the panel; a new view replaces the sky, a colour or theme change keeps the camera
  useEffect(() => {
    if (!host.current || !labels.current || failed.length) return;
    const s = createScene(host.current, labels.current, { hover: (id, x, y) => setHover(id ? { id, x, y } : null), pick: (id) => { if (id) navigation.current.pick(id); },
      pickGalaxy: (id) => navigation.current.category(id) });
    if (!s) { setNoGl(true); return; }
    scene.current = s;
    return () => { s.dispose(); scene.current = null; shownView.current = null; shownStop.current = null; };
  }, [failed.length]);
  useEffect(() => { scene.current?.setSky(sky, shownView.current === view); shownView.current = view; }, [sky, noGl, failed.length]); // eslint-disable-line react-hooks/exhaustive-deps
  useEffect(() => {
    if (shownStop.current === activeStop) return;
    if (shownStop.current || galaxy || selected) scene.current?.setStage(galaxy, visualSelected, near, activeStop.pose);
    shownStop.current = activeStop;
  }, [activeStop, near, galaxy, selected, visualSelected, failed.length]);
  useEffect(() => {
    const match = new Set(matches.map((x) => x.id)), dimOf = new Map(sky.stars.map((s) => [s.id, s.dim])), close = new Set(near);
    scene.current?.setEmphasis((id) => {
      const daylight = mode === "light", base = dimOf.get(id) ? (daylight ? 0.72 : 0.58) : 1;
      if (visualSelected) {
        if (id === visualSelected) return 1;
        if (close.has(id)) return Math.max(base, 0.94);
        return 0;
      }
      if (galaxy && groupOf.get(id) !== galaxy) return 0;
      if (galaxy && groupOf.get(id) === galaxy) return filtering && id.startsWith("indicator:") && !match.has(id) ? 0.06 : Math.max(base, daylight ? 0.84 : 0.70);
      return filtering && id.startsWith("indicator:") && !match.has(id) ? 0.06 : base;
    }, visualSelected, near);
  }, [sky, matches, filtering, visualSelected, near, galaxy, groupOf, mode]);
  useEffect(() => scene.current?.setRotate(rotate), [rotate]);
  useEffect(() => scene.current?.setPresentation(presenting), [presenting]); // the selected stars hold still while ambient motion continues
  useEffect(() => scene.current?.setLines(lines), [lines, sky]);
  useEffect(() => { drone.current ??= createDrone(); if (sound) drone.current.start(); else drone.current.stop(); }, [sound]);
  useEffect(() => () => drone.current?.stop(), []);
  useEffect(() => { if (source && source !== selected) setSourceOpen(null); }, [selected]); // eslint-disable-line react-hooks/exhaustive-deps
  useEffect(() => setRefusal(""), [selected]);
  // the selected indicator's twins: the cluster lines that touch it, with what they share
  const twins = useMemo(() => selected ? sky.links.filter((l) => l.kind === "sib" && (l.from === selected || l.to === selected))
    .map((l) => ({ id: l.from === selected ? l.to : l.from, shared: l.shared ?? [] })) : [], [selected, sky]);
  useEffect(() => {
    const esc = (e: KeyboardEvent) => {
      if (e.key !== "Escape" || e.defaultPrevented) return;
      if (presenting && !document.fullscreenElement) { setPresenting(false); setCollapsed(wasCollapsed.current); return; }
      if (source) setSourceOpen(null);
      else if (menu) setMenu(false);
      else goBack();
    };
    window.addEventListener("keydown", esc);
    return () => window.removeEventListener("keydown", esc);
  }, [presenting, source, menu, trail]); // eslint-disable-line react-hooks/exhaustive-deps

  const opened = useRef(false);
  useEffect(() => { // open a shared category or indicator address, with a navigable parent
    if (opened.current || !sky.stars.length) return; opened.current = true;
    const q = new URLSearchParams(location.hash.split("?")[1] ?? ""), cz = q.get("cz"), cf = q.get("cf");
    const group = cz && (cz === "core" || sky.galaxies.some((g) => g.id === cz)) ? cz : cf ? groupOf.get(cf) : null;
    const next = [overview()];
    if (group) next.push({ group, star: null });
    if (cf && nodes.has(cf)) next.push({ group: groupOf.get(cf) ?? group ?? null, star: cf });
    if (next.length > 1) setTrail(next);
  }, [sky]); // eslint-disable-line react-hooks/exhaustive-deps
  useEffect(() => {
    if (!opened.current) return;
    const [path, qs = ""] = location.hash.split("?"), q = new URLSearchParams(qs);
    if (galaxy) q.set("cz", galaxy); else q.delete("cz");
    if (selected) q.set("cf", selected); else q.delete("cf");
    const next = `${path}${q.toString() ? `?${q}` : ""}`;
    if (next !== location.hash) history.replaceState(history.state, "", next); // no hashchange: the page does not re-route
  }, [galaxy, selected]);
  useEffect(() => () => { // leaving the tab: the address forgets the cosmos
    const [path, qs = ""] = location.hash.split("?"), q = new URLSearchParams(qs); q.delete("cz"); q.delete("cf");
    history.replaceState(history.state, "", `${path}${q.toString() ? `?${q}` : ""}`);
  }, []);
  // the ticker tape: the core's members by how many are built on (or rules sit at) each, like a quote board
  const ticker = useMemo(() => {
    const count = new Map<string, number>(); for (const l of sky.links) if (l.kind !== "sib") count.set(l.to, (count.get(l.to) ?? 0) + 1);
    return sky.stars.filter((s) => s.hub).map((s) => ({ id: s.id, name: s.name, n: count.get(s.id) ?? 0, sym: s.kind === "level" ? `LVL ${s.name.replace(/^Level /, "")}` : s.id.slice(10).toUpperCase() }))
      .sort((a, b) => b.n - a.n || a.sym.localeCompare(b.sym));
  }, [sky]);
  const needs = useMemo(() => graph.nodes.filter((x) => x.kind === "data_need").map((x) => x.name).sort(), [graph]);
  const counts = useMemo(() => {
    const inds = graph.nodes.filter((x) => x.kind === "indicator"), c = new Map<string, number>();
    const add = (k: string) => c.set(k, (c.get(k) ?? 0) + 1);
    for (const x of inds) {
      add(`p:${x.attrs.placement}`); add(`r:${x.attrs.rule_source}`);
      const ns = needsOf.get(x.id); if (!ns) add("n:none"); else for (const k of ns) add(`n:${k}`);
    }
    return c;
  }, [graph, needsOf]);
  const galaxies = useMemo(() => [...sky.galaxies].sort((a, b) => total(b) - total(a) || a.name.localeCompare(b.name)), [sky]);
  const selNode = selected ? nodes.get(selected) : undefined;
  const rulesView = view === "rules";
  const nums: [string, number][] = [["Indicators", h.H1_catalogue_entries], ["Computed", h.H2.computed], ["Listed only", h.H2.listed_only],
    ["Own rule", h.H3.own_rule], ["Generic rule", h.H3.generic_rule], ["With an exit", h.H4.has_exit], ["No exit", h.H4.no_exit],
    ["Built-from links", h.H6_built_from], ["Common levels", h.H7_level_nodes]];

  const dark = mode === "dark", openG = galaxy ? sky.galaxies.find((g) => g.id === galaxy) : undefined;
  const clusterName = (id: string | null) => id === "core" ? sky.core.name : sky.galaxies.find((g) => g.id === id)?.name ?? "Whole map";
  const stageName = selNode?.name ?? (galaxy ? clusterName(galaxy) : null);
  const stageMembers = selected ? near.length : galaxy ? sky.stars.filter((s) => s.group === galaxy).length : galaxies.length;
  const linkCount = selected ? near.length : galaxy ? sky.links.filter((l) => groupOf.get(l.from) === galaxy && groupOf.get(l.to) === galaxy).length : sky.links.length;
  return (
    <section ref={cosmosRoot} className={`lab-cosmos${presenting ? " is-present" : ""}`} data-sky={mode} data-level={selected ? "indicator" : galaxy ? "category" : "overview"} aria-labelledby="cos-title" style={skyVars}>
      <div className="cos-head">
        <div>
          {dark && <p className="cos-kicker">3D cosmos</p>}
          <h2 id="cos-title" className="box-h">{stageName ?? <>Indicator cosmos{dark && <em> · all {galaxies.length} {rulesView ? "entry patterns" : "categories"}</em>}</>}</h2>
          {!dark && <p className="cap">{rulesView ? "Explore the entry patterns and levels indicators share." : "Explore indicator families and the building blocks they share."}</p>}
        </div>
        <div className="cos-tools">
          {!dark && <><Segmented<View> label="View" value={view} onChange={switchView} options={[{ value: "indicators", label: "Indicators" }, { value: "rules", label: "Entry & exit" }]} />
          <Segmented<ColourBy> label="Colour" value={colourBy} onChange={setColourBy} options={[{ value: "category", label: "By category" }, { value: "rule", label: "By rule" }]} /></>}
          {(!dark || noGl) && <Segmented<SkyMode> label="Sky" value={mode} onChange={setSkyPick} options={[{ value: "light", label: "Light" }, { value: "dark", label: "Dark" }]} />}
          <button type="button" className="dbtn sm" aria-pressed={rotate} title="Start or pause the revolving clusters" onClick={() => setRotate((r) => !r)}>Revolve</button>
          <button type="button" className="dbtn sm" aria-pressed={sound} title="A soft drone on D (Sa · Pa · Sa), made in your browser. Off by default." onClick={() => setSound((v) => !v)}>♪ Sound</button>
          <button type="button" className="dbtn sm" aria-pressed={collapsed} onClick={() => setCollapsed(v => !v)} title="Expand the sky or restore its details panel">Full sky</button>
          <button type="button" className="dbtn sm" onClick={() => { setTrail([overview()]); setHover(null); }}>Reset view</button>
          {!noGl && <button type="button" className="dbtn sm cos-present-btn" aria-pressed={presenting} onClick={present}>{presenting ? "Exit presentation" : "Present"}</button>}
        </div>
      </div>
      <nav className="cos-trail" aria-label="Cosmos navigation">
        <button type="button" className="cos-return" onClick={goBack} disabled={trail.length === 1}><span aria-hidden="true">←</span> Back</button>
        <ol>
          {trail.map((step, i) => <li key={i}>
            {i > 0 && <span className="cos-trail-sep" aria-hidden="true">/</span>}
            <button type="button" aria-current={i === trail.length - 1 ? "location" : undefined} onClick={() => returnTo(i)}>
              {i === 0 ? "Whole map" : step.star ? nodes.get(step.star)?.name ?? step.star : clusterName(step.group)}
            </button>
          </li>)}
        </ol>
        <span className="cos-trail-count">{!galaxy && !selected && <>{n(sky.stars.length)} stars · </>}{n(stageMembers)} {selected ? "connections" : galaxy ? "members" : rulesView ? "patterns" : "categories"}</span>
      </nav>
      <nav className="cos-pills" hidden={trail.length > 1} aria-label={rulesView ? "Entry patterns" : "Categories"}>
        <button type="button" aria-pressed={trail.length === 1} onClick={() => toGalaxy(null)}>All {galaxies.length}</button>
        {sky.core.count > 0 && <button type="button" aria-pressed={galaxy === "core"} onClick={() => toGalaxy("core")}><i style={{ background: css(sky.theme.accent) }} />{sky.core.name}</button>}
        {galaxies.map((g) => <button key={g.id} type="button" aria-pressed={(galaxy ?? (selected ? groupOf.get(selected) : null)) === g.id} onClick={() => toGalaxy(g.id)}><i style={{ background: css(g.color) }} />{g.name}</button>)}
      </nav>
      <dl className="cos-nums" aria-label="Headline numbers" hidden={dark || (!!galaxy && !filtering)}>
        {nums.slice(0, 3).map(([k, v]) => <div key={k}><dt>{k}</dt><dd>{n(v)}</dd></div>)}
        {filtering && <div className="cos-shown"><dt>Shown</dt><dd>{n(matches.length)}</dd></div>}
      </dl>
      <div ref={frame} className={`cos-frame${collapsed ? " is-collapsed" : ""}`}>
        <div className="cos-stage" ref={stage} onPointerDown={() => setMoved(true)} onWheel={() => setMoved(true)}>
          <div className="cos-canvas" ref={host} hidden={noGl || !!failed.length} />
          <div className="cos-labels" ref={labels} aria-hidden="true" hidden={noGl} />
          {failed.length > 0 && <div className="cos-fail" role="alert">The cosmos is not shown: check {failed.map((r) => `${r.gate} (${r.detail})`).join("; ")} did not pass.</div>}
          {noGl && <NoGlList matches={matches.filter((x) => selected ? x.id === selected || near.includes(x.id) : !galaxy || groupOf.get(x.id) === galaxy)} filtering={filtering || !!galaxy} onPick={pickAndFly} />}
          {!noGl && !failed.length && dark && menu && <ViewMenu counts={counts} needs={needs} need={need} setNeed={setNeed} placement={placement} setPlacement={setPlacement}
            rule={ruleSrc} setRule={setRuleSrc} lines={lines} setLines={setLines} rulesView={rulesView} shown={filtering ? matches.length : null} />}
          {!noGl && !failed.length && dark && <div className="cos-viewbar" role="group" aria-label="View">
            <button type="button" className={`cos-menu-btn${menu ? " on" : ""}`} aria-expanded={menu} onClick={() => setMenu((m) => !m)}>☰ View {menu ? "▾" : "▴"}{(need || placement || ruleSrc) ? " ·" : ""}</button>
            <Segmented<View> label="View" value={view} onChange={switchView} options={[{ value: "indicators", label: "Indicators" }, { value: "rules", label: "Entry & exit" }]} />
            <span className="cos-k">Colour</span>
            <Segmented<ColourBy> label="Colour" value={colourBy} onChange={setColourBy} options={[{ value: "category", label: rulesView ? "Pattern" : "Category" }, { value: "rule", label: "Rule" }]} />
            <span><b>{n(selected ? near.length + 1 : galaxy ? stageMembers : sky.stars.length)}</b> {galaxy ? "in this view" : "stars"}</span>
            <span><b>{n(linkCount)}</b> links</span>
            {!galaxy && <span><b>{sky.core.count}</b> {rulesView ? "common levels" : "building blocks"} at the centre</span>}
            <Segmented<SkyMode> label="Sky" value={mode} onChange={setSkyPick} options={[{ value: "light", label: "Light" }, { value: "dark", label: "Dark" }]} />
          </div>}
          {!noGl && !failed.length && !dark && <ul className="cos-legend" aria-label="Legend">
            <li><i className="dot" />{rulesView ? "Indicator, in its entry pattern" : "Indicator"}</li>
            <li><i className="hub" />{rulesView ? "Common level" : "Building block"}</li>
            {rulesView ? <li><i className="ring" />Generic rule</li> : <li><i className="faint" />Listed only</li>}
            <li><i className="arc" />{rulesView ? "Rule at that level" : "Built from"}</li>
            <li><i className="sib" />Close relatives</li>
          </ul>}
          {!noGl && !failed.length && !moved && !selected && !galaxy && <p className="cos-hint">Drag to turn the sky · scroll to zoom · select a constellation to explore</p>}
          {hover && !galaxy && !selected && stage.current && (() => { const group = groupOf.get(hover.id); const r = stage.current!.getBoundingClientRect();
            return <div className="cos-tip cos-cluster-tip" style={{ left: Math.max(8, Math.min(hover.x - r.left + 14, r.width - 205)), top: Math.max(8, hover.y - r.top + 12) }}><b>{clusterName(group ?? null)}</b><span>Explore constellation →</span></div>; })()}
          {hover && dark && galaxy && !selected && stage.current && nodes.get(hover.id) && (() => { const r = stage.current!.getBoundingClientRect(), x = nodes.get(hover.id)!;
            return <div className="cos-tip" style={{ left: hover.x - r.left + 12, top: hover.y - r.top - 10 }}><b>{x.name}</b><span>{x.kind === "indicator" ? `${x.attrs.computed ? "Indicator" : "Listed only"} · ${String(x.attrs.category)}` : x.kind === "level" ? "Common level" : x.kind.replace("_", " ")}</span></div>; })()}
          {!noGl && !failed.length && !dark && !galaxy && ticker.length > 0 && (
            <div className="cos-ticker" aria-label={`${sky.core.name}: how many are built on each`}>
              <div className="track">{[...ticker, ...ticker].map((x, k) => {
                const copy = k >= ticker.length; // the second copy only makes the tape loop seamlessly
                return <button key={k} type="button" tabIndex={copy ? -1 : 0} aria-hidden={copy || undefined} title={x.name} onClick={() => pickAndFly(x.id)}><b>{x.sym}</b><span>{x.n.toLocaleString("en-IN")}</span></button>;
              })}</div>
            </div>)}
          {/* the crosshair is for the overview; an unfolded cluster or a selection already names what matters */}
          {collapsed && <button type="button" className="cos-reopen" aria-label="Show the panel" onClick={() => setCollapsed(false)}>‹</button>}
          {selected && source === selected && nodes.get(selected) && <SourceDrawer node={nodes.get(selected)!} ind={byId.get(selected.slice(10))} graph={graph} nodes={nodes} catalogue={catalogue}
            onPick={pickAndFly} onClose={() => setSourceOpen(null)} />}
          {hover && galaxy && !noGl && !selected && !dark && <Crosshair node={nodes.get(hover.id)} x={hover.x} y={hover.y} stage={stage.current} />}
        </div>

        <aside className="cos-side" aria-label={selNode ? `${selNode.name} details` : galaxy ? "Cluster details" : "Cosmos guide"} hidden={collapsed}>
          {dark && <div className="cos-side-top"><span>{selNode ? "About" : galaxy ? "Cluster" : "3D cosmos"}</span>
            <button type="button" className="dbtn sm ghost" aria-label="Collapse this panel" onClick={() => setCollapsed(true)}>›</button>
            {selNode && <button type="button" className="dbtn sm ghost" aria-label="Clear selection" onClick={goBack}>✕</button>}</div>}
          <div className="cos-find">
            <input type="search" aria-label="Find an indicator" placeholder="Find an indicator" value={query} onChange={(e) => setQuery(e.target.value)}
              onKeyDown={(e) => { if (e.key === "Enter" && matches[0]) { pickAndFly(matches[0].id); setQuery(""); } else if (e.key === "Escape" && query) { e.preventDefault(); setQuery(""); } }} />
            {query.trim() && (
              <ul className="cos-hits" role="listbox" aria-label="Matching indicators">
                {matches.slice(0, 8).map((x) => <li key={x.id}><button type="button" role="option" aria-selected={selected === x.id} onClick={() => { pickAndFly(x.id); setQuery(""); }}>{x.name}<small>{String(x.attrs.category)}</small></button></li>)}
                {!matches.length && <li className="cos-none">No indicator matches.</li>}
              </ul>)}
            {!galaxy && !selected && <button type="button" className="dbtn sm cos-directory-btn" aria-expanded={directory} onClick={() => setDirectory((open) => !open)}>
              {directory ? "Return to atlas" : `Browse all ${n(h.H1_catalogue_entries)} indicators`} <span aria-hidden="true">{directory ? "←" : "→"}</span>
            </button>}
            {(!dark || noGl) && <details className="cos-filters-fold" open={!dark || noGl || !!(need || placement || ruleSrc) || undefined}><summary>Filters{need || placement || ruleSrc ? " · on" : ""}</summary><div className="cos-filters">
              <select aria-label="Data need" value={need} onChange={(e) => setNeed(e.target.value)}><option value="">Any data</option><option value="none">Price only</option>{needs.map((c) => <option key={c} value={c}>Needs {c.replace(/_/g, " ")}</option>)}</select>
              <select aria-label="Placement" value={placement} onChange={(e) => setPlacement(e.target.value)}><option value="">Price or pane</option><option value="price">On price</option><option value="pane">Own pane</option></select>
              <select aria-label="Rule source" value={ruleSrc} onChange={(e) => setRuleSrc(e.target.value)}><option value="">Any rule</option>{SOURCES.map(([v, l]) => <option key={v} value={v}>{l}</option>)}</select>
            </div></details>}
          </div>
          <div className="cos-side-body" ref={sideBody}>
            {selNode ? <>
              <div className="cos-card-h">
                <span className="cos-kind">{kindWord(selNode, sky.stars.find((s) => s.id === selNode.id)?.hub)}</span>
                {!dark && <button type="button" className="dbtn sm ghost" aria-label="Close details" onClick={goBack}>×</button>}
              </div>
              <Card node={selNode} graph={graph} nodes={nodes} catalogue={catalogue} ind={byId.get(selNode.id.slice(10))} twins={twins} twinLabel="Closest relatives"
                refusal={refusal} onPick={pickAndFly} onChart={(ind) => setRefusal(onChart(ind) ?? "")} onUse={onUse} onSource={() => setSourceOpen(selNode.id)} />
            </> : openG
              ? <GalaxyCard g={openG} sky={sky} nodes={nodes} rulesView={rulesView} onPick={pickAndFly} onBack={goBack} />
              : galaxy === "core" ? <>
                <h3 className="cos-title cos-big">{sky.core.name}</h3>
                <p className="cos-sub">{n(sky.core.count)} {rulesView ? "levels shared by entry rules" : "indicators used to build other indicators"}</p>
                <ul className="cos-rows">{ticker.map((x) => <li key={x.id}><div><b>{x.name}</b><span>{n(x.n)} connections</span></div><button type="button" className="dbtn sm" aria-label={`Open ${x.name}`} onClick={() => pickAndFly(x.id)}>Open →</button></li>)}</ul>
              </>
              : directory ? <IndicatorDirectory matches={matches} onPick={pickAndFly} />
              : <Guide rulesView={rulesView} core={sky.core} galaxies={galaxies} galaxy={galaxy} gates={gates} onGalaxy={toGalaxy} nums={dark ? nums : undefined} />}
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

function Guide({ rulesView, core, galaxies, galaxy, gates, onGalaxy, nums }: {
  rulesView: boolean; core: { name: string; count: number }; galaxies: Galaxy[];
  galaxy: string | null; gates: ReturnType<typeof verify>; onGalaxy(id: string | null): void; nums?: [string, number][];
}) {
  return <>
    {nums && <>
      <h3 className="cos-title cos-big">Indicator atlas</h3>
      <dl className="cos-atlas-stats">{nums.slice(0, 3).map(([k, v]) => <div key={k}><dd>{n(v)}</dd><dt>{k}</dt></div>)}</dl>
    </>}
    <h3 className="cos-h">How to read it</h3>
    <ul className="cos-bullets">
      {rulesView ? <>
        <li>Each constellation is an <b>entry pattern</b>; its selectable stars are the indicators that enter a trade that way. Lines inside a cluster join indicators with the <b>same exit and level</b> (or the same blocks).</li>
        <li>The centre holds the <b>{core.count} common levels</b> (used by {ONTOLOGY.level_node_min_uses}+ rules); each line ties a rule to its level.</li>
        <li>A <b>ringed star</b> has no rule of its own: it uses the lab's generic rule and has no exit of its own.</li>
      </> : <>
        <li>Each coloured point is one indicator. <b>{n(galaxies.reduce((sum, g) => sum + g.count, 0))}</b> stars are in the categories and <b>{core.count}</b> are at the centre. Select a category to reveal its members.</li>
        <li>The centre holds the <b>{core.count} building blocks</b> (SMA, EMA, Highest, ...). Dots flow out along each line to the indicators built on that block.</li>
        <li><b>Faint indicator stars</b> are listed only: the engine does not compute them yet.</li>
      </>}
      {!nums && <li><b>Revolve</b> starts or pauses the clusters on their orbital paths.</li>}
      {!nums && <li><b>Drag</b> to turn, <b>scroll</b> to zoom, <b>right-drag</b> to move. <kbd>Esc</kbd> returns one level.</li>}
    </ul>
    {nums && <>
      <details className="cos-how cos-atlas-details"><summary>Navigation and catalogue details</summary>
        <ul className="cos-bullets">
          <li>Drag to orbit, scroll or pinch to zoom, and right-drag to pan. <kbd>Esc</kbd> returns one level.</li>
          <li><b>Revolve</b> pauses or resumes orbital motion. <b>Present</b> expands the galaxy view.</li>
        </ul>
        <dl className="cos-stats">{nums.slice(3).map(([k, v]) => <div key={k}><dt>{k}</dt><dd>{n(v)}</dd></div>)}</dl>
      </details>
    </>}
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
        <li>Milky Way sky imagery adapted from <a href="https://play.solarsystemscope.com/textures/" target="_blank" rel="noreferrer">Solar System Scope</a>, <a href="https://creativecommons.org/licenses/by/4.0/" target="_blank" rel="noreferrer">CC BY 4.0</a>. The spiral layout represents indicator categories.</li>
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

function IndicatorDirectory({ matches, onPick }: { matches: GNode[]; onPick(id: string): void }) {
  const groups = new Map<string, GNode[]>();
  for (const node of matches) {
    const category = String(node.attrs.category);
    (groups.get(category) ?? groups.set(category, []).get(category)!).push(node);
  }
  return <div className="cos-directory">
    <h3 className="cos-title">Indicator directory</h3>
    <p className="cos-sub">{n(matches.length)} indicators · {groups.size} categories</p>
    {[...groups].sort(([a], [b]) => a.localeCompare(b)).map(([category, members]) => <details key={category}>
      <summary>{category}<span>{n(members.length)}</span></summary>
      <ul>{[...members].sort((a, b) => a.name.localeCompare(b.name)).map((node) => <li key={node.id}>
        <button type="button" data-indicator-id={node.id} onClick={() => onPick(node.id)}><span>{node.name}</span>{!node.attrs.computed && <small>Listed only</small>}</button>
      </li>)}</ul>
    </details>)}
  </div>;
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

function Card({ node, graph, nodes, catalogue, ind, twins, twinLabel, refusal, onPick, onChart, onUse, onSource }: {
  node: GNode; graph: Graph; nodes: Map<string, GNode>; catalogue: Catalogue; ind?: Indicator; twins: { id: string; shared: string[] }[]; twinLabel: string; refusal: string;
  onPick(id: string): void; onChart(ind: Indicator): void; onUse(ind: Indicator): void; onSource(): void;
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
    const blocks = out.filter((e) => e.type === "built_from").map((e) => e.to), elsewhere = sameBlocksElsewhere(graph, nodes, node, blocks);
    const linkCount = out.filter((e) => e.type === "built_from").length + into.filter((e) => e.type === "built_from").length + twins.length;
    return <>
      <div className="cos-acts cos-acts-top">
        {ind.computed && <button type="button" className="dbtn sm primary" onClick={() => onChart(ind)}>Open on chart</button>}
        {ind.computed && <button type="button" className="dbtn sm" onClick={() => onUse(ind)}>Use as entry</button>}
        <button type="button" className="dbtn sm" onClick={onSource}>Source &amp; formula</button>
      </div>
      {refusal && <p className="cos-note" role="status">{refusal}</p>}
      <h3 className="cos-title cos-huge">{ind.name}</h3>
      <p className="cos-sub">{ind.placement === "price" ? "On price" : "Own pane"} · {ind.computed ? "computed" : "listed only"}</p>
      {elsewhere.length > 0 && <div className="cos-elsewhere">
        <p className="cos-k">In other categories <small>{elsewhere.length} built on the same blocks</small></p>
        <p className="cos-pill-gold">Built on {blocks.map((b) => nodes.get(b)?.name ?? b).join(" · ")}</p>
        <ul className="cos-rows">{elsewhere.map((x) => <li key={x.id}><div><b><small className="cos-tag">Same blocks</small>{nodes.get(x.id)?.name ?? x.id} <em>{String(nodes.get(x.id)?.attrs.category)}</em></b>
          <span>shares {x.shared.map((b) => nodes.get(b)?.name ?? b).join(", ")}</span></div>
          <button type="button" className="dbtn sm" aria-label={`Open ${nodes.get(x.id)?.name ?? x.id}`} onClick={() => onPick(x.id)}>Open →</button></li>)}</ul></div>}
      <dl className="cos-factlist">
        <div><dt>Links</dt><dd>{n(linkCount)}</dd></div>
        <div><dt>Placement</dt><dd>{ind.placement === "price" ? "On price" : "Own pane"}</dd></div>
        <div><dt>Status</dt><dd>{ind.computed ? "Computed by the engine" : "Listed only"}</dd></div>
        <div><dt>Rule</dt><dd>{SOURCES.find(([v]) => v === node.attrs.rule_source)?.[1] ?? String(node.attrs.rule_source)}</dd></div>
        <div><dt>Reference id</dt><dd><code>{ind.id}</code></dd></div>
      </dl>
      {ind.definition && <p className="cos-def">{ind.definition}</p>}
      {!ind.computed && ind.note && <p className="cos-note">{ind.note}</p>}
      {rule("entry")}{rule("exit")}
      {note && <p className="cos-ref">Rule note: {note}</p>}
      {chips(out.filter((e) => e.type === "built_from").map((e) => e.to), "Built from")}
      {chips(into.filter((e) => e.type === "built_from").map((e) => e.from), "Used by")}
      {twins.length > 0 && <div className="cos-twins"><p className="cos-k">{twinLabel} <small>{twins.length}</small></p>
        <ul className="cos-rows">{twins.map((t) => <li key={t.id}><div><b>{nodes.get(t.id)?.name ?? t.id}</b><span>{t.shared.join(" · ")}</span></div>
          <button type="button" className="dbtn sm" aria-label={`Open ${nodes.get(t.id)?.name ?? t.id}`} onClick={() => onPick(t.id)}>Open →</button></li>)}</ul></div>}
    </>;
  }
  const by = (t: string) => [...new Set(into.filter((e) => e.type === t).map((e) => e.from))];
  return <>
    <h3 className="cos-title">{node.name}</h3>
    {chips(by("uses_level"), "Rules at this level")}
    {chips(by("enters_on"), "Entries")}{chips(by("exits_on"), "Exits")}
  </>;
}

/** A cluster's card (opened by its name or the list): what it holds, its most connected stars to open, and the building
 *  blocks its indicators are made from, each a link that flies to that star. */
function GalaxyCard({ g, sky, nodes, rulesView, onPick, onBack }: {
  g: Galaxy; sky: ReturnType<typeof layout>; nodes: Map<string, GNode>; rulesView: boolean; onPick(id: string): void; onBack(): void;
}) {
  const members = sky.stars.filter((st) => st.group === g.id), ids = new Set(members.map((st) => st.id));
  const degree = new Map<string, number>(), blocks = new Map<string, number>();
  for (const l of sky.links) {
    for (const id of [l.from, l.to]) if (ids.has(id)) degree.set(id, (degree.get(id) ?? 0) + 1);
    if (l.kind !== "sib" && ids.has(l.from) && !ids.has(l.to)) blocks.set(l.to, (blocks.get(l.to) ?? 0) + 1);
  }
  const top = [...members].sort((a, b) => (degree.get(b.id) ?? 0) - (degree.get(a.id) ?? 0) || a.name.localeCompare(b.name)).slice(0, 12);
  const computed = members.filter((st) => nodes.get(st.id)?.attrs.computed).length;
  const own = members.filter((st) => nodes.get(st.id)?.attrs.rule_source === "explicit").length;
  const coreMembers = sky.stars.filter((st) => st.group === "core" && nodes.get(st.id)?.attrs.category === g.id);
  const used = [...blocks].sort((a, b) => b[1] - a[1]).slice(0, 10);
  return <>
    <div className="cos-card-h"><span className="cos-kind"><i className="cos-swatch" style={{ background: css(g.color) }} />{rulesView ? "Entry pattern" : "Category"}</span>
      <button type="button" className="dbtn sm ghost" onClick={onBack}>← Whole map</button></div>
    <h3 className="cos-title cos-big">{g.name}</h3>
    <p className="cos-sub">{n(g.count + (g.atCentre ?? 0))} indicators{g.atCentre ? ` · ${g.atCentre} at the centre` : ""}</p>
    <dl className="cos-facts">
      <div><dt>Computed</dt><dd>{n(computed)}</dd></div><div><dt>Listed only</dt><dd>{n(members.length - computed)}</dd></div>
      <div><dt>Own rule</dt><dd>{n(own)}</dd></div><div><dt>Links</dt><dd>{n([...degree.values()].reduce((a, b) => a + b, 0))}</dd></div>
    </dl>
    {top.length > 0 && <div className="cos-twins"><p className="cos-k">Most connected <small>{top.length} of {members.length}</small></p>
      <ul className="cos-rows">{top.map((st) => <li key={st.id}><div><b><i className="cos-swatch" style={{ background: css(st.color) }} />{st.name}</b><span>{degree.get(st.id) ?? 0} links{st.dim ? " · listed only" : ""}</span></div>
        <button type="button" className="dbtn sm" aria-label={`Open ${st.name}`} onClick={() => onPick(st.id)}>Open →</button></li>)}</ul></div>}
    {members.length > top.length && <details className="cos-how"><summary>All {n(members.length)} members</summary>
      <ul className="cos-rows">{[...members].sort((a, b) => a.name.localeCompare(b.name)).map((st) => <li key={st.id}><div><b>{st.name}</b></div><button type="button" className="dbtn sm" aria-label={`Explore ${st.name}`} onClick={() => onPick(st.id)}>Open →</button></li>)}</ul>
    </details>}
    {coreMembers.length > 0 && <div className="cos-chips"><p className="cos-k">Building blocks in this category <small>{coreMembers.length}</small></p>
      <p>{coreMembers.map((st) => <button key={st.id} type="button" onClick={() => onPick(st.id)}>{st.name}</button>)}</p></div>}
    {used.length > 0 && <div className="cos-chips"><p className="cos-k">{rulesView ? "Levels its rules use" : "Built from"} <small>{used.length}</small></p>
      <p>{used.map(([id, k]) => <button key={id} type="button" onClick={() => onPick(id)}>{nodes.get(id)?.name ?? id} <small>{k}</small></button>)}</p></div>}
  </>;
}

/** Indicators in other categories built on any of the same building blocks, most shared first (up to 6). */
function sameBlocksElsewhere(graph: Graph, nodes: Map<string, GNode>, node: GNode, blocks: string[]) {
  if (!blocks.length) return [];
  const mine = new Set(blocks), cat = node.attrs.category, shared = new Map<string, string[]>();
  for (const e of graph.edges) if (e.type === "built_from" && mine.has(e.to) && e.from !== node.id && nodes.get(e.from)?.attrs.category !== cat)
    (shared.get(e.from) ?? shared.set(e.from, []).get(e.from)!).push(e.to);
  return [...shared].map(([id, list]) => ({ id, shared: list })).sort((a, b) => b.shared.length - a.shared.length || (nodes.get(a.id)?.name ?? "").localeCompare(nodes.get(b.id)?.name ?? "")).slice(0, 6);
}

/** The View menu (bottom left): filter chips with counts, one choice per row (click again to clear), and the line switches. */
function ViewMenu({ counts, needs, need, setNeed, placement, setPlacement, rule, setRule, lines, setLines, rulesView, shown }: {
  counts: Map<string, number>; needs: string[]; need: string; setNeed(v: string): void; placement: string; setPlacement(v: string): void;
  rule: string; setRule(v: string): void; lines: { threads: boolean; relatives: boolean; arches: boolean };
  setLines(f: (l: { threads: boolean; relatives: boolean; arches: boolean }) => { threads: boolean; relatives: boolean; arches: boolean }): void; rulesView: boolean; shown: number | null;
}) {
  const chip = (on: boolean, label: string, k: number | undefined, set: () => void, key: string) =>
    <button key={key} type="button" aria-pressed={on} onClick={set}>{label}<small>{n(k ?? 0)}</small></button>;
  const line = (k: "threads" | "relatives" | "arches", label: string) =>
    <button type="button" aria-pressed={lines[k]} onClick={() => setLines((l) => ({ ...l, [k]: !l[k] }))}><i className={`ln ln-${k}`} />{label}</button>;
  return (
    <div className="cos-viewmenu" role="group" aria-label="What to show">
      <div className="row"><span className="cos-k">Data</span>
        {chip(need === "none", "Price only", counts.get("n:none"), () => setNeed(need === "none" ? "" : "none"), "none")}
        {needs.map((c) => chip(need === c, `Needs ${c.replace(/_/g, " ")}`, counts.get(`n:${c}`), () => setNeed(need === c ? "" : c), c))}</div>
      <div className="row"><span className="cos-k">Placement</span>
        {chip(placement === "price", "On price", counts.get("p:price"), () => setPlacement(placement === "price" ? "" : "price"), "price")}
        {chip(placement === "pane", "Own pane", counts.get("p:pane"), () => setPlacement(placement === "pane" ? "" : "pane"), "pane")}</div>
      <div className="row"><span className="cos-k">Rule</span>
        {SOURCES.map(([v, l]) => chip(rule === v, l, counts.get(`r:${v}`), () => setRule(rule === v ? "" : v), v))}</div>
      <div className="row lines"><span className="cos-k">Lines</span>
        {line("threads", rulesView ? "Rules to their levels" : "Threads to building blocks")}
        {line("relatives", "Closest relatives")}
        {line("arches", "Arches between clusters")}</div>
      {shown !== null && <p className="cos-shown-n">{n(shown)} shown</p>}
    </div>
  );
}

/** Web links in a note become links (new tab); the rest stays text. */
const linked = (text: string) => text.split(/(https?:\/\/[^\s)]+)/g).map((part, k) => /^https?:\/\//.test(part)
  ? <a key={k} href={part} target="_blank" rel="noopener noreferrer">{part.replace(/^https?:\/\/(www\.)?/, "").slice(0, 60)}</a> : part);

/** The source drawer: everything the indicator rests on (formula, note and its sources, the rules with their receipts) and the
 *  building blocks it names, each a chip that flies there. Slides in over the panel; Esc or ✕ closes it. */
function SourceDrawer({ node, ind, graph, nodes, catalogue, onPick, onClose }: {
  node: GNode; ind?: Indicator; graph: Graph; nodes: Map<string, GNode>; catalogue: Catalogue; onPick(id: string): void; onClose(): void;
}) {
  const out = graph.edges.filter((e) => e.from === node.id);
  const rule = (side: "entry" | "exit") => {
    const e = out.find((x) => x.type === (side === "entry" ? "enters_on" : "exits_on"));
    if (!e || !ind) return null;
    const own = INDICATOR_RULES[ind.id], r: RuleNode | null | undefined = own ? own[side] : side === "entry" ? firstRule(ind, {}) : null;
    return <div className="cos-src-rule"><p className="cos-k">{side === "entry" ? "Entry" : "Exit"}</p>
      <p className="txt">{r ? describeNode(r, catalogue) : "No exit of its own."}</p>
      {e.receipt.verbatim_quote && !/^[[{]/.test(e.receipt.verbatim_quote.trim()) && <blockquote>“{e.receipt.verbatim_quote}”</blockquote>}
      <p className="cos-ref">{e.receipt.source_ref.replace(/^frontend\/react\/src\/features\/lab\//, "")}</p></div>;
  };
  const named = out.filter((e) => e.type === "built_from" || e.type === "uses_level").map((e) => e);
  return (
    <aside className="cos-drawer" aria-label={`${node.name}: source`}>
      <div className="cos-drawer-h"><span className="cos-k">Source</span><button type="button" className="dbtn sm ghost" aria-label="Close source" onClick={onClose}>✕</button></div>
      <p className="cos-drawer-id"><code>{node.id.slice(10)}</code> <i className="cos-swatch" /> {String(node.attrs.category)}</p>
      <h3 className="cos-title">{node.name}</h3>
      {ind?.definition && <><p className="cos-k">Formula</p><p className="cos-formula">{ind.definition}</p></>}
      {ind?.note && <><p className="cos-k">Notes and sources</p><p className="cos-notefull">{linked(ind.note)}</p></>}
      {(ind?.tv || ind?.ab) && <dl className="cos-factlist">{ind.tv && <div><dt>TradingView</dt><dd>{ind.tv}</dd></div>}{ind.ab && <div><dt>AmiBroker</dt><dd>{ind.ab}</dd></div>}</dl>}
      {rule("entry")}{rule("exit")}
      {named.length > 0 && <><p className="cos-k">What it is made from</p>
        <p className="cos-named">{named.map((e) => <span key={e.to}><em>{e.type === "built_from" ? "built from" : "rule at"}</em>
          <button type="button" onClick={() => onPick(e.to)}>◇ {nodes.get(e.to)?.name ?? e.to}</button></span>)}</p></>}
    </aside>
  );
}
