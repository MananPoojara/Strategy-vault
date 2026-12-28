// Page figures of the full backtest page (user's sheet "Full Backtest Page Changes", 23 Dec 2026). Display only: everything is
// read from the engine's own trades, dates and equity; nothing here changes a rule, a fill or a statistic.
import {monthlyReturns, type Kind} from "./desk-stats";

type Mode = "fixed" | "compound";
interface Trade {open?: boolean; entry?: string; exit?: string; ret?: number; ret_full_precision?: number; accounting?: {gross_ret?: unknown; mae_ret_observed?: unknown}}
interface Run {dates?: string[]; equity?: number[]; trades?: Trade[]; trades_page?: unknown}
const fin = (v: unknown): v is number => typeof v === "number" && Number.isFinite(v);
const netOf = (t: Trade) => Object.hasOwn(t, "ret_full_precision") ? t.ret_full_precision : t.ret;

export interface RuleColumn {title: "Setup" | "Entry" | "Exit"; items: string[]}
/** Hides page/slide numbers and AmiBroker code; the recorded wording is kept in the Rules (i) window. */
export const plainRule = (rule: string) => {
  const text = rule.replace(/\s*\((?:AFL|AmiBroker)\b[^()]*(?:\([^()]*\)[^()]*)*\)/gi, "")
    .replace(/\s*\((?:[A-Z][\w ]{0,20} )?(?:pp?\.? ?\d[^()]{0,24}|slides? ?\d[^()]{0,24}|s\d{1,3}(?:, ?s\d{1,3})*|pdf pp?\.? ?\d[^()]{0,24})\)/g, "")
    .replace(/(?:\s*=)?\s*"[^"]*(?:\b(?:Ref|HHV|LLV|StDev|ExRem) ?\(|\b(?:BuyPrice|SellPrice|SellSignal) ?=)[^"]*",?/g, "")
    .replace(/(["”'.;])\s+pp?\. ?\d+(?:\s?[-–,]\s?\d+)*(?=$|[\s;,.])/g, "$1").replace(/[;,]\s*=\s+/g, "; ").replace(/^[\s=;,]+|[\s;,]+$/g, "").replace(/\s{2,}/g, " ").trim();
  return text || rule;
};
/** An "A" line is a scale-in only when its words add to or re-enter a position; anything else recorded there is a note. */
export const addLine = (text: string) => `${/\b(?:add(?:s|ed|ing)?|additional|another|again|more|scale|sizing|units?|contracts?|positions?|re-?ent\w+|reentrada|second (?:long|short|entry)|buy|short \d+)\b/i.test(text) ? "Scale-in" : "Note"}: ${text}`;
/** A long catalogue name as a short title and its remaining words as steps: "6.2 Multi-time selling: sell …; stop …; out …". */
export function titleParts(name: string): {title: string; steps: string[]} {
  const m = name.length > 60 ? /^((?:[^:]|:(?! )){6,70}): (.+)$/s.exec(name) : null;
  if (!m || m[1].split("(").length !== m[1].split(")").length) return {title: name, steps: []};
  return {title: m[1], steps: splitTop(m[2], CLAUSE).map(s => s[0].toUpperCase() + s.slice(1))};
}
/** Splits where the sticky `at` matches outside brackets and quotes; one piece when they do not close. */
function splitTop(text: string, at: RegExp): string[] {
  const out: string[] = []; let depth = 0, quoted = false, from = 0;
  for (let i = 0; i < text.length; i++) {
    const c = text[i];
    if (!depth && !quoted) { at.lastIndex = i; const cut = at.exec(text); if (cut && i > from) { out.push(text.slice(from, i)); from = i + cut[0].length; i = from - 1; continue; } }
    if (c === '"') quoted = !quoted; else if (c === "“") quoted = true; else if (c === "”") quoted = false;
    else if ("([".includes(c)) depth++; else if (")]".includes(c)) depth--;
  }
  return depth || quoted ? [text] : [...out, text.slice(from)].map(s => s.trim()).filter(Boolean);
}
// A new sentence, a printed number ("2. …") or the next quote; "Rs. 42" and "9:16 a.m. on" are neither.
const CLAUSE = /;\s+/y, SENTENCE = /(?<=(?:[a-z]{3}|\d|[%)])[.?!]["”]?)(?<!(?:^|["“.;:] ?)\(?\d{1,2}\.) (?=["“(]?[A-Z])|(?<=(?:[a-z]{3}|\d|[%)])[.;:])(?<!(?:^|["“.;:] ?)\(?\d{1,2}\.) (?=\(?\d{1,2}[.)] )|(?<=[.?!]["”]) (?=["“])/;
const TOP_SENTENCE = new RegExp(SENTENCE.source, "y");
/** A long recorded rule as short steps, one per quote or sentence. Only the breaks are new: no word is changed or dropped. */
export function ruleSteps(rule: string): string[] {
  if (rule.length <= 140) return [rule];
  return splitTop(rule, CLAUSE).flatMap(part => part.length > 140 ? splitTop(part, TOP_SENTENCE) : [part]).flatMap(part => {
    const q = part.length > 140 ? /^["“]([^"“”]+)["”]([.,]?)$/.exec(part) : null;
    if (!q) return [part];
    const steps = q[1].split(SENTENCE).flatMap(s => s.length > 200 ? s.split(/(?<=;) /) : [s]);
    return steps.map((s, i) => `"${s}"${i === steps.length - 1 ? q[2] : ""}`);
  });
}
export function ruleColumns(rules: string[] = []): RuleColumn[] {
  const out: Record<RuleColumn["title"], string[]> = {Setup: [], Entry: [], Exit: []};
  for (const raw of rules) {
    const cut = raw.indexOf("|"), tag = raw.slice(0, cut), text = raw.slice(cut + 1);
    if (tag === "F") out.Setup.push(text); // as recorded and verified: no guess from the words which of them is a "filter" (user 24 Dec 2026)
    else if (tag === "X") out.Exit.push(text);
    else out.Entry.push(tag === "A" ? addLine(text) : text);
  }
  return (["Setup", "Entry", "Exit"] as const).map(title => ({title, items: out[title]}));
}
/** One or two lines from the recorded first entry and exit rules. */
export function ruleSummary(rules: string[] = []): string {
  const clip = (s: string) => s.length > 150 ? s.slice(0, 147).replace(/\s+\S*$/, "") + "…" : s, [, entry, exit] = ruleColumns(rules);
  return [["Entry", entry.items[0]], ["Exit", exit.items[0]]].filter(([, x]) => x).map(([k, x]) => `${k}: ${clip(ruleSteps(plainRule(x!))[0].replace(/^["“'](.*?)["”']\.?$/, "$1"))}`).join(" · ");
}

/** Closed-trade return before costs, on the same sizing as the Net P&L tile; null when a trade has no gross return. */
export function grossClosedReturn(trades: Trade[] = [], mode: Mode, weight: number): number | null {
  let v = mode === "compound" ? 1 : 0;
  for (const t of trades) if (!t.open) { const r = t.accounting?.gross_ret; if (!fin(r)) return null; v = mode === "compound" ? v * (1 + weight * r) : v + weight * r; }
  return mode === "compound" ? v - 1 : v;
}

export type UnderwaterMode = "daily" | "mae" | "booked";
/** Booked account value (1 = start) on every run date: a trade counts from its exit date, so the last point equals the Net P&L tile. */
export function bookedAccount(d: Run, mode: Mode, weight: number): number[] | null {
  if (!d.dates?.length || !d.trades || d.trades_page) return null;
  const closed = d.trades.filter(t => !t.open), at = new Map<string, number[]>(), days = new Set(d.dates);
  for (const t of closed) { const r = netOf(t); if (!fin(r) || !t.exit || !days.has(t.exit)) return null; at.set(t.exit, [...(at.get(t.exit) || []), r]); }
  let v = 1;
  return d.dates.map(day => { for (const r of at.get(day) || []) v = mode === "compound" ? v * (1 + weight * r) : v + weight * r; return v; });
}
export function underwater(d: Run, view: UnderwaterMode, mode: Mode, weight: number): number[] | null {
  const base = view === "daily" ? d.equity || null : bookedAccount(d, mode, weight);
  if (!base?.length) return null;
  let peak = 1;
  const dd = base.map(v => { peak = Math.max(peak, v); return v / peak - 1; });
  if (view !== "mae") return dd;
  // Booked value at entry, less the worst adverse move the trade lived through, on every day it was held.
  const index = new Map(d.dates!.map((x, i) => [x, i])), out = [...dd];
  for (const t of d.trades!) {
    const mae = t.accounting?.mae_ret_observed, a = index.get(t.entry || ""), b = index.get(t.exit || "") ?? (t.open ? d.dates!.length - 1 : undefined);
    if (!fin(mae) || a === undefined || b === undefined) return null;
    const start = a ? base[a - 1] : 1, top = Math.max(1, ...base.slice(0, a)), low = (mode === "compound" ? start * (1 + weight * Math.min(0, mae)) : start + weight * Math.min(0, mae)) / top - 1;
    for (let i = a; i <= b; i++) out[i] = Math.min(out[i], low);
  }
  return out;
}
export function monthExtremes(d: Run): {best: number | null; worst: number | null} {
  const m = monthlyReturns(d.dates, d.equity);
  return m.length ? {best: Math.max(...m), worst: Math.min(...m)} : {best: null, worst: null};
}
/** Losses in brackets, a month without a position blank. */
export const bracketPct = (v: number | null | undefined) => v == null || !Number.isFinite(v) || v === 0 ? "" : v < 0 ? `(${(-v * 100).toFixed(2)}%)` : `${(v * 100).toFixed(2)}%`;

export interface CompareColumn {name: string; active?: boolean; range?: string; note?: string; stats?: Record<string, unknown>; value?: number | null; hold?: {total: unknown; cagr: unknown; dd: unknown}}
/** Compare Strategies: one column per index. Return % is the Net P&L tile's figure, so the two always agree. */
export function compareTable(cols: CompareColumn[], equity: number | null): Array<[string, (number | null)[], Kind | "money"]> {
  const n = (v: unknown) => fin(v) ? v : null, s = (k: string) => cols.map(c => n(c.stats?.[k])), h = (k: "total" | "cagr" | "dd") => cols.map(c => n(c.hold?.[k]));
  const div = (a: number | null, b: number | null) => a == null || !b ? null : a / Math.abs(b);
  const hc = h("cagr"), hd = h("dd"), value = cols.map(c => n(c.value));
  return [["Return %", value, "percent"], ["Ending Capital", value.map(v => v == null || equity == null ? null : equity * (1 + v)), "money"], ["CAGR", s("cagr"), "percent"], ["Trades", s("trades"), "count"],
    ["Win Rate", s("win_rate"), "percent"], ["Expectancy", s("expectancy_ratio"), "ratio"], ["Monthly Thickness", s("monthly_thickness"), "percent"], ["Risk Reward", s("payoff"), "ratio"],
    ["Exposure", s("exposure"), "percent"], ["Max DD", s("max_dd"), "percent"], ["CAR/MDD", cols.map(c => n(c.stats?.car_mdd ?? c.stats?.mar)), "ratio"],
    ["B&H Return %", h("total"), "percent"], ["B&H CAGR", hc, "percent"], ["B&H DD", hd, "percent"], ["B&H CAR/MDD", hc.map((v, i) => div(v, hd[i])), "ratio"]];
}

/** Round axis steps covering lo..hi, zero always included. */
export function niceTicks(lo: number, hi: number, about = 6): number[] {
  const span = hi - lo;
  if (!(span > 0)) return [0];
  const raw = span / about, p = 10 ** Math.floor(Math.log10(raw)), step = [1, 2, 2.5, 5, 10].map(x => x * p).find(x => x >= raw * 0.999)!;
  const out: number[] = [];
  for (let i = Math.ceil(lo / step - 1e-9); i * step <= hi + step * 1e-9; i++) out.push(i * step || 0);
  return out;
}
/** Points to draw for a long series: the lowest and highest of every slice, so no trough or peak is lost. */
export function drawPoints(vals: number[], slices = 400): number[] {
  const size = Math.max(1, vals.length / slices), keep = new Set<number>([0, vals.length - 1]);
  if (size <= 2) return vals.map((_, i) => i);
  for (let a = 0; a < vals.length; a += size) {
    let lo = Math.floor(a), hi = lo;
    for (let i = lo; i < Math.min(vals.length, Math.floor(a + size)); i++) { if (vals[i] < vals[lo]) lo = i; if (vals[i] > vals[hi]) hi = i; }
    keep.add(lo).add(hi);
  }
  return [...keep].sort((a, b) => a - b);
}
