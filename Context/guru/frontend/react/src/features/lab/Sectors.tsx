import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { sectors, type SectorCell, type SectorRotation, type SectorsResult, type SectorStock } from "./client";
import { DASH, int } from "./format";
import type { SavedMarket } from "./types";
import { ErrorNotice, Segmented } from "./ui";
import "./sectors.css";

/** Sector rotation (the Seasonality dashboard's Sector Rotation, on Vault data): NSE industries as a treemap coloured by the
 *  median stock's return in a calendar month, a sector-by-month table, and a rotation graph against NIFTY 50. */
type View = "map" | "table" | "rotation";
type Metric = "avg" | "win";
const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const MONTH_NAMES = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December", "All months"];
/** Colour steps: |avg %| or |win % − 50| at or above each step darkens one shade (TradingView-style ±0.25 … ±4 scale). */
const STEPS: Record<Metric, number[]> = { avg: [0.25, 0.75, 1.5, 2.5, 4], win: [5, 10, 20, 30, 40] };
const LEGEND: Record<Metric, string[]> = { avg: ["≤−4", "−2.5", "−1.5", "−0.75", "−0.25", "≈0", "+0.25", "+0.75", "+1.5", "+2.5", "≥4"],
  win: ["≤10", "20", "30", "40", "45", "≈50", "55", "60", "70", "80", "≥90"] };
export const shade = (v: number | null | undefined, metric: Metric): number => {
  if (v === null || v === undefined || !Number.isFinite(v)) return 0;
  const x = metric === "avg" ? v : v - 50, k = STEPS[metric].filter((s) => Math.abs(x) >= s).length;
  return x > 0 ? k : -k;
};
const toneClass = (k: number) => (k > 0 ? `up${k}` : k < 0 ? `dn${-k}` : "flat");
const pct = (v: number | null | undefined, d = 1) => (v === null || v === undefined || !Number.isFinite(v) ? DASH : `${v > 0 ? "+" : v < 0 ? "−" : ""}${Math.abs(v).toFixed(d)}%`);
const median = (xs: number[]) => { if (!xs.length) return null; const s = [...xs].sort((a, b) => a - b), n = s.length >> 1; return s.length % 2 ? s[n] : (s[n - 1] + s[n]) / 2; };

/** A sector in a month: the median stock's avg and win rate, how many stocks are up, out of how many with enough years. */
export interface SectorStat { n: number; total: number; avg: number | null; win: number | null; upAvg: number; upWin: number; turnover: number }
export function sectorStat(stocks: SectorStock[], month: number): SectorStat {
  const cells = stocks.map((s) => s.cells[month]).filter((c): c is NonNullable<SectorCell> => !!c);
  return { n: cells.length, total: stocks.length, avg: median(cells.map((c) => c[0])), win: median(cells.map((c) => c[1])),
    upAvg: cells.filter((c) => c[0] > 0).length, upWin: cells.filter((c) => c[1] > 50).length, turnover: stocks.reduce((s, x) => s + x.turnover, 0) };
}
const metricOf = (st: { avg: number | null; win: number | null }, metric: Metric) => (metric === "avg" ? st.avg : st.win);
const strength = (v: number | null, metric: Metric) => (v === null ? (metric === "avg" ? 0.15 : 2) : metric === "avg" ? Math.abs(v) + 0.15 : Math.abs(v - 50) + 2);

/** Squarified treemap (Bruls, Huizing, van Wijk): rectangles close to square, largest first. */
export interface Box<T> { x: number; y: number; w: number; h: number; item: T }
export function squarify<T>(items: { value: number; item: T }[], w: number, h: number): Box<T>[] {
  const total = items.reduce((s, i) => s + Math.max(0, i.value), 0);
  if (!total || w <= 0 || h <= 0) return [];
  const list = items.filter((i) => i.value > 0).sort((a, b) => b.value - a.value).map((i) => ({ a: (i.value / total) * w * h, item: i.item }));
  const out: Box<T>[] = [], r = { x: 0, y: 0, w, h };
  const worst = (row: number[], side: number) => { const s = row.reduce((a, b) => a + b, 0); return Math.max((side * side * Math.max(...row)) / (s * s), (s * s) / (side * side * Math.min(...row))); };
  const place = (row: typeof list) => {
    const s = row.reduce((a, b) => a + b.a, 0);
    if (r.w >= r.h) { const cw = s / r.h; let y = r.y; for (const c of row) { const ch = c.a / cw; out.push({ x: r.x, y, w: cw, h: ch, item: c.item }); y += ch; } r.x += cw; r.w -= cw; }
    else { const rh = s / r.w; let x = r.x; for (const c of row) { const cw = c.a / rh; out.push({ x, y: r.y, w: cw, h: rh, item: c.item }); x += cw; } r.y += rh; r.h -= rh; }
  };
  let row: typeof list = [];
  for (const c of list) {
    const side = Math.min(r.w, r.h);
    if (!row.length || worst([...row.map((x) => x.a), c.a], side) <= worst(row.map((x) => x.a), side)) row.push(c);
    else { place(row); row = [c]; }
  }
  if (row.length) place(row);
  return out;
}
function useSize<E extends HTMLElement>(): [React.RefObject<E | null>, { w: number; h: number }] {
  const ref = useRef<E | null>(null), [size, setSize] = useState({ w: 0, h: 0 });
  useLayoutEffect(() => {
    const el = ref.current; if (!el) return;
    const on = () => setSize({ w: el.clientWidth, h: el.clientHeight });
    on();
    if (typeof ResizeObserver === "undefined") return;
    const ro = new ResizeObserver(on); ro.observe(el); return () => ro.disconnect();
  }, []);
  return [ref, size];
}

function Legend({ metric }: { metric: Metric }) {
  return <div className="sec-legend" role="img" aria-label={`Colour scale, ${LEGEND[metric][0]} to ${LEGEND[metric][10]} ${metric === "avg" ? "percent" : "percent of years up"}`}>
    <div className="sec-legend-sw">{[-5, -4, -3, -2, -1, 0, 1, 2, 3, 4, 5].map((k) => <i key={k} className={`sec-${toneClass(k)}`} />)}</div>
    <div className="sec-legend-lb">{LEGEND[metric].map((l) => <span key={l}>{l}</span>)}</div>
  </div>;
}

function MonthChips({ month, onMonth, latest }: { month: number; onMonth(m: number): void; latest?: number }) {
  return <div className="sec-months" role="group" aria-label="Calendar month">
    {[...MONTHS, "All"].map((m, i) => <button key={m} type="button" aria-pressed={month === i} title={i === 12 ? "All months pooled: every month-year counts once" : MONTH_NAMES[i]}
      className={i === latest ? "now" : undefined} onClick={() => onMonth(i)}>{m}</button>)}
  </div>;
}

interface Tile { name: string; v: number | null; k: number; sub?: string; title: string; metric: Metric; onClick?(): void; onHover?(t: string | null): void }
function Tiles({ boxes, label }: { boxes: Box<Tile>[]; label: string }) {
  return <div className="sec-tiles" role="list" aria-label={label}>
    {boxes.map(({ x, y, w, h, item }) => {
      const big = w > 70 && h > 44, value = big && h > 58, sub = value && h > 76 && w > 80 && !!item.sub;
      return <button key={item.name} type="button" role="listitem" className={`sec-tile sec-${toneClass(item.k)}`} style={{ left: x, top: y, width: w, height: h }}
        title={item.title} aria-label={item.title} onClick={item.onClick} onMouseEnter={() => item.onHover?.(item.title)} onFocus={() => item.onHover?.(item.title)}>
        {big && <span className="sec-tile-in" style={{ fontSize: Math.max(11, Math.min(17, Math.sqrt(w * h) / 13)) }}>
          <b>{item.name}</b>
          {value && <span className="sec-tile-v">{item.metric === "avg" ? pct(item.v) : item.v === null ? DASH : `${item.v.toFixed(0)}%`}</span>}
          {sub && <small>{item.sub}</small>}
        </span>}
      </button>;
    })}
  </div>;
}

function SectorMap({ data, month, metric, onMonth, onOpen }: { data: SectorsResult; month: number; metric: Metric; onMonth(m: number): void; onOpen(industry: string): void }) {
  const [ref, size] = useSize<HTMLDivElement>();
  const [hover, setHover] = useState<string | null>(null);
  const stats = useMemo(() => data.industries.map((i) => ({ industry: i.industry, st: sectorStat(i.stocks, month) })), [data, month]);
  const boxes = useMemo(() => squarify<Tile>(stats.map(({ industry, st }) => {
    const v = metricOf(st, metric), up = metric === "avg" ? st.upAvg : st.upWin, mon = month === 12 ? "all months" : MONTHS[month];
    const title = st.n ? `${industry} · median of ${st.n} stocks ${metric === "avg" ? pct(v) : `${v!.toFixed(0)}% win rate`} · ${up} of ${st.n} stocks ${metric === "avg" ? "usually up" : "rose in most years"} in ${mon} · click to see its stocks`
      : `${industry} · no stock has enough complete ${mon} years in this range · click to see its stocks`;
    return { value: strength(v, metric), item: { name: industry, v, k: shade(v, metric), sub: `${up}/${st.n} up`, title, metric, onClick: () => onOpen(industry), onHover: setHover } };
  }), size.w || 960, size.h || 560), [stats, metric, month, size, onOpen]);
  const total = data.industries.reduce((s, i) => s + i.stocks.length, 0);
  return <div className="sec-map">
    <div className="sec-bar">
      <p className="cap"><b>{data.industries.length} NSE sectors</b> · {int(total)} stocks · colour = median stock's {MONTH_NAMES[month].toLowerCase()} {metric === "avg" ? "avg return" : "win rate"} · size = strength of the move · click a sector to see its stocks</p>
      <MonthChips month={month} onMonth={onMonth} latest={new Date().getMonth()} />
    </div>
    <div className="sec-box" ref={ref} onMouseLeave={() => setHover(null)}><Tiles boxes={boxes} label="Sectors" /></div>
    <div className="sec-foot"><p className="cap">{hover ?? `Hover a sector · complete months ${data.window.start} – ${data.window.end} · box size = strength of the month's move (up or down)`}</p><Legend metric={metric} /></div>
  </div>;
}

function SectorDrawer({ data, industry, month, metric, onMonth, onClose, onOpenStock }: { data: SectorsResult; industry: string; month: number; metric: Metric; onMonth(m: number): void; onClose(): void; onOpenStock?(symbol: string): void }) {
  const stocks = data.industries.find((i) => i.industry === industry)?.stocks ?? [];
  const st = sectorStat(stocks, month);
  const [ref, size] = useSize<HTMLDivElement>();
  const rows = [...stocks].sort((a, b) => (b.cells[month]?.[metric === "avg" ? 0 : 1] ?? -1e9) - (a.cells[month]?.[metric === "avg" ? 0 : 1] ?? -1e9));
  const boxes = squarify<Tile>(stocks.map((s) => {
    const c = s.cells[month], v = c ? (metric === "avg" ? c[0] : c[1]) : null;
    return { value: strength(v, metric), item: { name: s.symbol, v, k: shade(v, metric), title: `${s.symbol} · ${s.name} · ${metric === "avg" ? pct(v, 2) : v === null ? DASH : `${v.toFixed(0)}%`}${c ? ` · up ${c[3]} of ${c[2]} years` : ""}`, metric, onClick: onOpenStock ? () => onOpenStock(s.symbol) : undefined } };
  }), size.w || 520, size.h || 260);
  useEffect(() => { const k = (e: KeyboardEvent) => { if (e.key === "Escape") onClose(); }; window.addEventListener("keydown", k); return () => window.removeEventListener("keydown", k); }, [onClose]);
  const v = metricOf(st, metric);
  return <div className="sec-drawer-back" onClick={onClose}>
    <aside className="sec-drawer" role="dialog" aria-label={`${industry} stocks`} onClick={(e) => e.stopPropagation()}>
      <header><div><h3>{industry}</h3><p className="cap">{MONTH_NAMES[month]} · by {stocks.length} stocks</p></div>
        <button type="button" className="dbtn sm ghost" aria-label="Close" onClick={onClose}>×</button></header>
      <p className="sec-drawer-sum"><span className={`sec-pill sec-${toneClass(shade(v, metric))}`}>Median {metric === "avg" ? pct(v) : v === null ? DASH : `${v.toFixed(0)}%`}</span>
        <span className="cap">{metric === "avg" ? st.upAvg : st.upWin} of {st.n} up {metric === "avg" ? "on average" : "in most years"}</span></p>
      <MonthChips month={month} onMonth={onMonth} />
      <div className="sec-box sec-box-sm" ref={ref}><Tiles boxes={boxes} label={`${industry} stocks`} /></div>
      <div className="tlog"><table className="tbl tl sec-stock-table">
        <thead><tr><th className="n">#</th><th>Stock</th><th className="n">{month === 12 ? "All" : MONTHS[month]} avg</th><th className="n">Median</th><th className="n">Up</th><th className="n">₹ cr/day</th></tr></thead>
        <tbody>{rows.map((s, i) => { const c = s.cells[month]; return <tr key={s.symbol}>
          <td className="n">{i + 1}</td>
          <td>{onOpenStock ? <button type="button" className="sec-sym" onClick={() => onOpenStock(s.symbol)}>{s.symbol}</button> : <b>{s.symbol}</b>} <small>{s.name}</small></td>
          <td className={`n sec-t-${toneClass(shade(c?.[0], "avg"))}`}>{pct(c?.[0], 2)}</td><td className="n">{pct(c?.[4], 2)}</td>
          <td className="n">{c ? `${c[3]}/${c[2]}` : DASH}</td><td className="n">{int(s.turnover / 1e7)}</td></tr>; })}</tbody>
      </table></div>
    </aside>
  </div>;
}

/** Sector-by-month table: each composite's average month return (or % of years up), optionally net of NIFTY 50. */
export function tableCells(series: (number | null)[], months: string[], nifty: (number | null)[], relative: boolean, metric: Metric): (number | null)[] {
  return Array.from({ length: 12 }, (_, m) => {
    const xs = months.map((mo, i) => [Number(mo.slice(5, 7)) - 1, series[i], nifty[i]] as const)
      .filter(([k, s, n]) => k === m && s !== null && (!relative || n !== null)).map(([, s, n]) => (s as number) - (relative ? (n as number) : 0));
    if (!xs.length) return null;
    return metric === "avg" ? xs.reduce((a, b) => a + b, 0) / xs.length : (xs.filter((x) => x > 0).length / xs.length) * 100;
  });
}
function SectorTable({ data, metric, relative }: { data: SectorsResult; metric: Metric; relative: boolean }) {
  const [sort, setSort] = useState<{ m: number; dir: 1 | -1 } | null>(null);
  const rows = useMemo(() => Object.entries(data.table.sectors).map(([name, s]) => ({ name, cells: tableCells(s, data.table.months, data.table.nifty, relative, metric) })), [data, relative, metric]);
  const nifty = useMemo(() => tableCells(data.table.nifty, data.table.months, data.table.nifty, false, metric), [data, metric]);
  const shown = sort ? [...rows].sort((a, b) => ((b.cells[sort.m] ?? -1e9) - (a.cells[sort.m] ?? -1e9)) * sort.dir) : rows;
  const fmt = (v: number | null) => (v === null ? DASH : metric === "avg" ? pct(v) : `${v.toFixed(0)}%`);
  const lead = (m: number, dir: 1 | -1) => rows.filter((r) => r.cells[m] !== null).sort((a, b) => ((b.cells[m] as number) - (a.cells[m] as number)) * dir)[0];
  const k = (v: number | null) => shade(v, metric);
  return <div className="sec-table-wrap">
    <p className="cap"><b>{metric === "avg" ? "Average monthly return, %" : "Years up, %"}{relative ? " · relative to NIFTY 50" : ""}</b> · click a month to rank the sectors by it · sector composites built from their NSE 500 stocks</p>
    <div className="tlog"><table className="tbl tl sec-table">
      <colgroup><col className="sec-c-name" />{MONTHS.map((m) => <col key={m} />)}</colgroup>
      <thead><tr><th>Sector</th>{MONTHS.map((m, i) => <th key={m} className="n" aria-sort={sort?.m === i ? (sort.dir === 1 ? "descending" : "ascending") : "none"}>
        <button type="button" onClick={() => setSort((s) => (s?.m === i ? (s.dir === 1 ? { m: i, dir: -1 } : null) : { m: i, dir: 1 }))}>{m}{sort?.m === i ? (sort.dir === 1 ? " ▼" : " ▲") : ""}</button></th>)}</tr></thead>
      <tbody>
        {shown.map((r) => <tr key={r.name}><th scope="row" title={r.name}>{shortSector(r.name)}</th>{r.cells.map((v, i) => <td key={i} className={`n sec-${toneClass(k(v))}`}>{fmt(v)}</td>)}</tr>)}
        {!relative && <tr className="sec-bench"><th scope="row">NIFTY 50 <small>bench</small></th>{nifty.map((v, i) => <td key={i} className={`n sec-${toneClass(shade(v, metric))}`}>{fmt(v)}</td>)}</tr>}
      </tbody>
      <tfoot>
        <tr><th scope="row" className="sec-lead">▲ Leader</th>{MONTHS.map((_, i) => { const l = lead(i, 1); return <td key={i} className="n"><span className="sec-ll">{l ? shortSector(l.name) : DASH}</span>{l && <b>{fmt(l.cells[i])}</b>}</td>; })}</tr>
        <tr><th scope="row" className="sec-lag">▼ Laggard</th>{MONTHS.map((_, i) => { const l = lead(i, -1); return <td key={i} className="n"><span className="sec-ll">{l ? shortSector(l.name) : DASH}</span>{l && <b>{fmt(l.cells[i])}</b>}</td>; })}</tr>
      </tfoot>
    </table></div>
  </div>;
}

/** Short sector names for the table and the rotation graph (the map keeps NSE's full industry names). */
const SHORT: Record<string, string> = { "Automobile and Auto Components": "Auto", "Fast Moving Consumer Goods": "FMCG", "Information Technology": "IT",
  "Media Entertainment & Publication": "Media", "Metals & Mining": "Metal", "Oil Gas & Consumable Fuels": "Oil & Gas", "Telecommunication": "Telecom",
  "Construction Materials": "Cement & Materials", "Consumer Durables": "Durables", "Consumer Services": "Consumer Services", "Financial Services": "Financial Services",
  "Nifty Bank": "Bank", "Nifty Midcap 100": "Midcap 100" };
export const shortSector = (n: string) => SHORT[n] ?? n;
const PALETTE = ["#2563eb", "#dc2626", "#16a34a", "#d97706", "#7c3aed", "#0891b2", "#db2777", "#65a30d", "#ea580c", "#4f46e5", "#0d9488", "#b91c1c", "#9333ea", "#ca8a04", "#059669", "#be185d", "#1d4ed8", "#c2410c", "#15803d", "#6d28d9"];
const QUADS = [["leading", "Leading", "beating NIFTY and still gaining"], ["weakening", "Weakening", "beating NIFTY but losing steam"], ["lagging", "Lagging", "trailing NIFTY and falling behind"], ["improving", "Improving", "trailing NIFTY but catching up"]] as const;
/** A smooth path through the points (Catmull-Rom as cubic Béziers), as the Seasonality page draws its tails. */
export function smoothPath(pts: [number, number][]): string {
  if (!pts.length) return "";
  if (pts.length < 3) return `M${pts.map((p) => p.join(",")).join(" L")}`;
  const at = (i: number) => pts[Math.max(0, Math.min(pts.length - 1, i))];
  let d = `M${pts[0][0]},${pts[0][1]}`;
  for (let i = 0; i < pts.length - 1; i++) {
    const [p0, p1, p2, p3] = [at(i - 1), at(i), at(i + 1), at(i + 2)];
    d += ` C${p1[0] + (p2[0] - p0[0]) / 6},${p1[1] + (p2[1] - p0[1]) / 6} ${p2[0] - (p3[0] - p1[0]) / 6},${p2[1] - (p3[1] - p1[1]) / 6} ${p2[0]},${p2[1]}`;
  }
  return d;
}
export const quadrant = (ratio: number, mom: number) => (ratio >= 100 ? (mom >= 100 ? "leading" : "weakening") : mom >= 100 ? "improving" : "lagging");
/** Each piece of the smooth tail as its own path, so older pieces can fade. */
export function smoothSegments(pts: [number, number][]): string[] {
  if (pts.length < 2) return [];
  const at = (i: number) => pts[Math.max(0, Math.min(pts.length - 1, i))];
  return pts.slice(0, -1).map((_, i) => {
    const [p0, p1, p2, p3] = [at(i - 1), at(i), at(i + 1), at(i + 2)];
    return `M${p1[0]},${p1[1]} C${p1[0] + (p2[0] - p0[0]) / 6},${p1[1] + (p2[1] - p0[1]) / 6} ${p2[0] - (p3[0] - p1[0]) / 6},${p2[1] - (p3[1] - p1[1]) / 6} ${p2[0]},${p2[1]}`;
  });
}
const ticks = (span: number) => { const step = span <= 0.8 ? 0.25 : span <= 2 ? 0.5 : span <= 5 ? 1 : 2, out: number[] = []; for (let v = Math.ceil((100 - span) / step) * step; v <= 100 + span; v += step) out.push(+v.toFixed(2)); return out; };
const BARS_PER_SECOND = 8;
function Rotation({ rot, names, small, frame: bars }: { rot: SectorRotation; names: string[]; small: Set<string>; frame: "daily" | "weekly" }) {
  const total = rot.dates.length, lastI = Math.max(0, total - 1);
  const [tail, setTail] = useState(6);
  // a "sector" of one or two stocks swings on single names: off until asked for
  const [hidden, setHidden] = useState<Set<string>>(() => new Set(small));
  const [t, setT] = useState(lastI);
  const [playing, setPlaying] = useState(false);
  const [speed, setSpeed] = useState(1);
  const [zoom, setZoom] = useState(1);
  // opening the graph plays the window's history from its start, as the Seasonality page does; a short history shows the latest
  useEffect(() => { if (total > 60) { setT(Math.min(lastI, 6)); setPlaying(true); } else { setT(lastI); setPlaying(false); } }, [rot, lastI, total]);
  // playback: the position moves continuously (requestAnimationFrame) and each dot is drawn between its two bars
  useEffect(() => {
    if (!playing) return;
    let raf = 0, prev = performance.now();
    const step = (now: number) => {
      const dt = Math.min(100, now - prev); prev = now;
      setT((x) => { const nx = x + (dt / 1000) * BARS_PER_SECOND * speed; if (nx >= lastI) { setPlaying(false); return lastI; } return nx; });
      raf = requestAnimationFrame(step);
    };
    raf = requestAnimationFrame(step);
    return () => cancelAnimationFrame(raf);
  }, [playing, speed, lastI]);
  const colour = (n: string) => PALETTE[names.indexOf(n) % PALETTE.length];
  const series = useMemo(() => names.flatMap((n) => (rot.sectors[n] ? [{ name: n, r: rot.sectors[n].ratio, m: rot.sectors[n].mom }] : [])), [rot, names]);
  // one frame for the whole history (the 98th percentile of the distance from 100), so the picture does not rescale while it plays
  const ext = useMemo(() => {
    const dx: number[] = [], dy: number[] = [];
    for (const s of series) s.r.forEach((r, i) => { const m = s.m[i]; if (r !== null && m !== null) { dx.push(Math.abs(r - 100)); dy.push(Math.abs(m - 100)); } });
    const q = (a: number[], floor: number) => { a.sort((x, y) => x - y); return Math.max(floor, a[Math.floor(a.length * 0.98)] ?? floor) * 1.12; };
    return { x: q(dx, 1), y: q(dy, 0.5) };
  }, [series]);
  const sx = ext.x / zoom, sy = ext.y / zoom;
  const [box, size] = useSize<HTMLDivElement>();
  const W = Math.max(320, size.w || 720), H = Math.max(460, Math.min(640, Math.round(W * 0.6))), L = 48, B = 26, PW = W - L - 8, PH = H - B - 8;
  const px = (r: number) => L + ((r - 100 + sx) / (2 * sx)) * PW, py = (m: number) => 8 + PH - ((m - 100 + sy) / (2 * sy)) * PH;
  const i0 = Math.floor(t), f = t - i0;
  const point = (s: (typeof series)[number], i: number): [number, number] | null => (s.r[i] !== null && s.m[i] !== null ? [s.r[i] as number, s.m[i] as number] : null);
  const frame = series.map((s) => {
    const pts: [number, number][] = [];
    for (let k = Math.max(0, i0 - tail + 1); k <= i0; k++) { const p = point(s, k); if (p) pts.push(p); }
    const a = point(s, i0), b = point(s, Math.min(lastI, i0 + 1));
    const head: [number, number] | null = a && b && f > 0 ? [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f] : a;
    if (head && f > 0 && a) pts.push(head);
    return { name: s.name, pts, head };
  }).filter((p): p is { name: string; pts: [number, number][]; head: [number, number] } => !!p.head);
  const shown = frame.filter((p) => !hidden.has(p.name));
  const groups = QUADS.map(([id, label, hint]) => ({ id, label, hint, list: frame.filter((p) => quadrant(...p.head) === id) }));
  const play = () => { if (playing) { setPlaying(false); return; } if (t >= lastI) setT(Math.min(lastI, tail)); setPlaying(true); };
  const unit = bars === "weekly" ? "weeks" : "days";
  return <div className="sec-rot">
    <div className="sec-rot-title"><h3>Relative Rotation Graph — sectors vs Nifty 50</h3>
      <p className="cap">Each trail is the last {tail} {unit}; the big dot is the latest {bars === "weekly" ? "week" : "day"}. Sectors usually move clockwise: Improving → Leading → Weakening → Lagging.</p></div>
    <div className="sec-rot-tools">
      <button type="button" className="dbtn sm primary sec-play" data-lab-rot-play onClick={play}><svg width="12" height="12" viewBox="0 0 12 12" aria-hidden="true">{playing ? <path d="M3 2h2v8H3zM7 2h2v8H7z" fill="currentColor" /> : <path d="M3 1.5v9l7.5-4.5z" fill="currentColor" />}</svg>{playing ? "Pause" : "Play"}</button>
      <button type="button" className="dbtn sm" title="Playback speed" onClick={() => setSpeed(speed === 1 ? 2 : speed === 2 ? 4 : 1)}>{speed}×</button>
      <input type="range" className="sec-scrub" aria-label="Date" min={0} max={lastI} step={1} value={i0} onChange={(e) => { setPlaying(false); setT(Number(e.target.value)); }} />
      <span className="sec-date"><b>{rot.dates[i0] ?? DASH}</b> <small>of {rot.dates[0]} – {rot.dates[lastI]}</small></span>
      <Segmented<string> label="Tail length" value={String(tail)} onChange={(v) => setTail(Number(v))} options={[1, 4, 6, 8, 12, 16].map((n) => ({ value: String(n), label: n === 1 ? "No tail" : `${n}` }))} />
    </div>
    <div className="sec-rot-keys"><button type="button" className="sec-key-all" onClick={() => setHidden(new Set())}>Show all</button><button type="button" className="sec-key-all" onClick={() => setHidden(new Set(names))}>Hide all</button>
      {frame.map((p) => <button key={p.name} type="button" aria-pressed={!hidden.has(p.name)} onClick={() => setHidden((h) => { const n = new Set(h); if (!n.delete(p.name)) n.add(p.name); return n; })}>
        <i style={{ background: colour(p.name) }} />{shortSector(p.name)}</button>)}</div>
    <div className="sec-rot-body">
      <div ref={box} className="sec-rrg-box">
        <div className="sec-zoom" role="group" aria-label="Zoom">
          <button type="button" aria-label="Zoom in" onClick={() => setZoom((z) => Math.min(6, z * 1.4))}>+</button>
          <button type="button" aria-label="Zoom out" onClick={() => setZoom((z) => Math.max(0.4, z / 1.4))}>−</button>
          <button type="button" aria-label="Reset zoom" onClick={() => setZoom(1)}>◎</button>
        </div>
        <svg className="sec-rrg" width={W} height={H} viewBox={`0 0 ${W} ${H}`} role="img" aria-label="Relative rotation graph: sectors against NIFTY 50">
          <defs><clipPath id="sec-plot"><rect x={L} y={8} width={PW} height={PH} /></clipPath></defs>
          <rect x={L} y={8} width={PW / 2} height={PH / 2} className="q-improving" /><rect x={L + PW / 2} y={8} width={PW / 2} height={PH / 2} className="q-leading" />
          <rect x={L + PW / 2} y={8 + PH / 2} width={PW / 2} height={PH / 2} className="q-weakening" /><rect x={L} y={8 + PH / 2} width={PW / 2} height={PH / 2} className="q-lagging" />
          {ticks(sx).map((v) => <g key={`x${v}`}><line x1={px(v)} y1={8} x2={px(v)} y2={8 + PH} className="grid" /><text x={px(v)} y={H - 8} className="tick" textAnchor="middle">{v.toFixed(sx <= 2 ? 1 : 0)}</text></g>)}
          {ticks(sy).map((v) => <g key={`y${v}`}><line x1={L} y1={py(v)} x2={L + PW} y2={py(v)} className="grid" /><text x={L - 6} y={py(v) + 4} className="tick" textAnchor="end">{v.toFixed(sy <= 2 ? 1 : 0)}</text></g>)}
          <line x1={px(100)} y1={8} x2={px(100)} y2={8 + PH} className="axis" /><line x1={L} y1={py(100)} x2={L + PW} y2={py(100)} className="axis" />
          <text x={L + 10} y={28} className="ql q-t-improving">Improving</text><text x={L + PW - 10} y={28} className="ql q-t-leading" textAnchor="end">Leading</text>
          <text x={L + PW - 10} y={PH - 4} className="ql q-t-weakening" textAnchor="end">Weakening</text><text x={L + 10} y={PH - 4} className="ql q-t-lagging">Lagging</text>
          <g clipPath="url(#sec-plot)">{shown.map((p) => { const c = colour(p.name), xy = p.pts.map(([r, m]) => [px(r), py(m)] as [number, number]), segs = smoothSegments(xy);
            return <g key={p.name}>
              {segs.map((d, k) => <path key={k} d={d} fill="none" stroke={c} strokeWidth={2} strokeLinecap="round" strokeOpacity={0.2 + (0.8 * (k + 1)) / segs.length} />)}
              {xy.slice(0, -1).map(([x, y], k) => <circle key={k} cx={x} cy={y} r={2.5} fill={c} opacity={0.25 + (0.55 * (k + 1)) / xy.length} />)}
              <circle cx={px(p.head[0])} cy={py(p.head[1])} r={6} fill={c} stroke="var(--card)" strokeWidth={2}><title>{`${p.name}: RS-Ratio ${p.head[0].toFixed(2)}, RS-Momentum ${p.head[1].toFixed(2)}`}</title></circle>
              <text x={px(p.head[0]) + 10} y={py(p.head[1]) + 4.5} className="pl" fill={c}>{shortSector(p.name).toUpperCase()}</text></g>; })}</g>
          <text x={L + PW - 4} y={py(100) - 6} className="ax" textAnchor="end">RS-Ratio →</text>
          <text x={14} y={8 + PH / 2} className="ax" textAnchor="middle" transform={`rotate(-90 14 ${8 + PH / 2})`}>RS-Momentum →</text>
        </svg>
      </div>
      <div className="sec-rot-list"><div className="sec-rot-h"><span>Sector</span><span>Ratio</span><span>Mom.</span></div>
        {groups.map((g) => <div key={g.id}><h4 className={`rq-${g.id}`}>{g.label} <small>{g.list.length} · {g.hint}</small></h4>
        <ul>{g.list.map((p) => <li key={p.name} className={hidden.has(p.name) ? "off" : undefined}><i style={{ background: colour(p.name) }} />{shortSector(p.name)}<span>{p.head[0].toFixed(2)}</span><span>{p.head[1].toFixed(2)}</span></li>)}</ul></div>)}</div>
    </div>
  </div>;
}

export interface SectorsProps { market: SavedMarket; onOpenStock?(symbol: string): void }
export function SectorsPanel({ market, onOpenStock }: SectorsProps) {
  const [view, setView] = useState<View>("map");
  const [years, setYears] = useState(10);
  const [custom, setCustom] = useState<{ from: string; to: string } | null>(null);
  const [metric, setMetric] = useState<Metric>("avg");
  const [relative, setRelative] = useState(false);
  const [month, setMonth] = useState(() => new Date().getMonth());
  const [exclude, setExclude] = useState<number[]>([]);
  const [frame, setFrame] = useState<"daily" | "weekly">("daily");
  const [open, setOpen] = useState<string | null>(null);
  const [data, setData] = useState<SectorsResult | null>(null);
  const [error, setError] = useState<unknown>(null);
  const [busy, setBusy] = useState(false);
  const ask = useRef(0);
  const run = () => {
    const n = ++ask.current; setBusy(true); setError(null);
    sectors(market, { years, from: custom?.from || undefined, to: custom?.to || undefined, exclude })
      .then((r) => { if (n === ask.current) setData(r); }, (e) => { if (n === ask.current) setError(e); }).finally(() => { if (n === ask.current) setBusy(false); });
  };
  useEffect(() => { if (market !== "in") return; const t = setTimeout(run, 250); return () => clearTimeout(t); }, [market, years, custom?.from, custom?.to, exclude.join(",")]); // eslint-disable-line react-hooks/exhaustive-deps
  if (market !== "in") return <p className="box empty">Sectors are NSE industries: switch the market to India.</p>;
  const yearsIn = data ? Array.from({ length: Number(data.window.end.slice(0, 4)) - Number(data.window.start.slice(0, 4)) + 1 }, (_, i) => Number(data.window.start.slice(0, 4)) + i) : [];
  const names = data ? Object.keys(data.table.sectors) : [];
  return <section className="box lab-sectors" data-lab-sectors>
    <header className="sec-head">
      <div><h2 className="box-h">Sector rotation</h2>
        <p className="cap">{data ? `${data.industries.length} NSE industries · ${data.window.start} – ${data.window.end} · ${data.window.months} complete months` : "NSE industries by calendar month"}{busy ? " · updating…" : ""}</p></div>
      <div className="sec-tools">
        <Segmented<View> label="View" value={view} onChange={setView} options={[{ value: "map", label: "Map" }, { value: "table", label: "Table" }, { value: "rotation", label: "Rotation" }]} />
        {view !== "rotation" && <>
          <Segmented<string> label="Look back" value={custom ? "custom" : String(years)} onChange={(v) => { if (v !== "custom") { setCustom(null); setYears(Number(v)); } else setCustom({ from: data?.window.start ?? "", to: data?.window.end ?? "" }); }}
            options={[{ value: "5", label: "5y" }, { value: "10", label: "10y" }, { value: "20", label: "20y" }, { value: "custom", label: "Custom" }]} />
          {custom && <span className="sec-custom"><label className="dfield">From<input type="month" value={custom.from} onChange={(e) => setCustom({ ...custom, from: e.target.value })} /></label>
            <label className="dfield">To<input type="month" value={custom.to} onChange={(e) => setCustom({ ...custom, to: e.target.value })} /></label></span>}
          <Segmented<Metric> label="Measure" value={metric} onChange={setMetric} options={[{ value: "avg", label: "Avg return" }, { value: "win", label: "Win %" }]} />
          <button type="button" className="dbtn sm" aria-pressed={relative} disabled={view !== "table"} title={view === "map" ? "The map shows each stock's own returns; switch to Table to compare sectors with NIFTY 50" : undefined}
            onClick={() => setRelative(!relative)}>Relative to NIFTY</button>
          <details className="sec-exclude"><summary className="dbtn sm">Exclude{exclude.length ? ` · ${exclude.length}` : ""}</summary>
            <div className="sec-exclude-pop" role="group" aria-label="Exclude years">{yearsIn.map((y) => <label key={y}><input type="checkbox" checked={exclude.includes(y)}
              onChange={(e) => setExclude(e.target.checked ? [...exclude, y].sort() : exclude.filter((x) => x !== y))} />{y}</label>)}
              {!!exclude.length && <button type="button" className="dbtn sm ghost" onClick={() => setExclude([])}>Clear</button>}</div></details>
        </>}
        {view === "rotation" && <Segmented<"daily" | "weekly"> label="Bars" value={frame} onChange={setFrame} options={[{ value: "daily", label: "Daily" }, { value: "weekly", label: "Weekly" }]} />}
      </div>
    </header>
    {error ? <ErrorNotice error={error} market={market} onRetry={run} /> : null}
    {!data && !error && <p className="cap">Loading the NSE sectors…</p>}
    {data && view === "map" && <SectorMap data={data} month={month} metric={metric} onMonth={setMonth} onOpen={setOpen} />}
    {data && view === "table" && <SectorTable data={data} metric={metric} relative={relative} />}
    {data && view === "rotation" && <Rotation key={frame} rot={data.rotation[frame]} names={names} frame={frame}
      small={new Set(data.industries.filter((i) => i.stocks.length < 3).map((i) => i.industry))} />}
    {data && <p className="cap sec-notes" role="note">Data to {data.data_end}.{data.missing.length ? ` No prices for ${data.missing.join(", ")}.` : ""} {data.notes.join(" ")}</p>}
    {data && open && <SectorDrawer data={data} industry={open} month={month} metric={metric} onMonth={setMonth} onClose={() => setOpen(null)} onOpenStock={onOpenStock} />}
  </section>;
}
