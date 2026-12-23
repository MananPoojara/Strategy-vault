// What a tradesheet is about: short exit reasons named as in the Exit card, and a plain Rules sheet for the Excel download.
import { candleCount, friendlyReason, ruleWords } from "./spec-model";
import { stopsOn, changedSettings } from "./defaults";
import { describeNode, nodeKind } from "./rule-tree";
import { bandWords, crossOfFresh } from "./BandRule";
import { isSupertrendExit, nCandleOf } from "./ExitChoice";
import type { Catalogue, RuleNode, RunResult, Spec } from "./types";
import { dateFilterName } from "./date-sets";

/** The test behind a result: the spec that ran, the user's own rules, and the run settings. */
export interface RunContext { spec: Spec; own: Spec; catalogue: Catalogue; tf?: string; fees?: string | number; slippage?: string | number }

type Obj = Record<string, unknown>;
type Side = { entry: { all: RuleNode[] }; exit: { any: RuleNode[] } & Obj };
const TF: Record<string, string> = { D: "Daily", W: "Weekly", M: "Monthly", Q: "Quarterly", Y: "Yearly" };
const bare = (n: RuleNode) => { const { off: _o, filter: _f, filter_exit: _e, ...x } = n as Obj; return x as RuleNode; };
/** A rule in the words the rule cards use ("RSI(14) crosses above 30"). */
export const ruleText = (n: RuleNode | undefined, cat: Catalogue) => words(n, cat);
const words = (n: RuleNode | undefined, cat: Catalogue): string => {
  if (!n) return "";
  // a fresh cross reads as its crossing plus the AFL flag, as Plain rules words it
  const cross = crossOfFresh(bare(n));
  if (cross) return `${words(cross, cat)} (fresh: only after it was on the other side on a bar with no position, as the AmiBroker AFL)`;
  return bandWords(bare(n), cat) ?? ruleWords(bare(n), cat)?.text ?? describeNode(bare(n), cat);
};
const sides = (s: Spec): { pre: string; side: Side; short: boolean }[] =>
  [{ pre: "", side: s as unknown as Side, short: s.direction === "short" },
    ...(s.short_side ? [{ pre: "short_side.", side: s.short_side as unknown as Side, short: true }] : [])];

/** An exit rule's short name, as the Exit card calls it: N candle, Supertrend, Band setup, or Exit rule N for an indicator rule. */
const exitName = (n: RuleNode | undefined, i: number) => {
  const x = n && bare(n);
  return !x ? `Exit rule ${i + 1}` : nCandleOf(x) || candleCount(x) || (x as Obj).lhs && ((x as Obj).lhs as Obj).s === "bars_held" ? "N candle"
    : isSupertrendExit(x) ? "Supertrend" : nodeKind(x) === "setup" ? "Band setup" : `Exit rule ${i + 1}`;
};
const STOPS: Record<string, string> = { stop_loss: "HSL", target: "Profit booking", trailing: "Trailing stop", breakeven: "Breakeven stop" };

/** "exit.any[0]: …" → "N candle"; "exit.stop_loss" → "HSL"; the date window, filters and the open trade in a few words. */
export function reasonLabeler(ctx: RunContext): (reason: string) => string {
  return (reason) => {
    if (reason === "open") return "Open";
    const rule = /^(short_side\.)?exit\.any\[(\d+)\]/.exec(reason);
    if (rule) return `${rule[1] ? "Short: " : ""}${exitName(((rule[1] ? ctx.spec.short_side : ctx.spec)?.exit.any ?? [])[Number(rule[2])], Number(rule[2]))}`;
    const stop = /^(short_side\.)?exit\.(stop_loss|target|trailing|breakeven)( \(gap at the open\))?$/.exec(reason);
    if (stop) return `${stop[1] ? "Short: " : ""}${STOPS[stop[2]]}${stop[3] ? " (gap)" : ""}`;
    if (/^(short_side\.)?exit\.dual_atr$/.test(reason)) return "ATR";
    if (/^(short_side\.)?exit\.dual_line$/.test(reason)) return "Supertrend";
    if (reason.startsWith("date_filter")) return "Date window ended";
    if (reason.endsWith(": window started")) return `${reason.slice(0, -": window started".length)} window`; // a short's no-trade window (Master 5DP, QTR …)
    if (/entry\.all\[\d+\]: filter turned false/.test(reason)) return "Filter exit";
    return friendlyReason(reason);
  };
}

const yes = (on: boolean | undefined) => on ? "Yes" : "No";
/** The Backtest parameters switches and position limits, including their off/default values. */
export function backtestParameterRows(spec: Spec, cat?: Catalogue): [string, string][] {
  const ex = spec.execution ?? {}, limits = ex.limits ?? {};
  const deadStock = ex.dead_stock ? "Yes" : spec.portfolio && cat?.execution?.hold_delisted && !ex.hold_delisted
    ? "No · sold at last close (older setting)" : "No";
  const rows: [string, string][] = [
    ["Dead stock backtest", deadStock], ["Penny stock price", String(ex.penny_price ?? 0)],
    ["Turnover filter", yes(ex.turnover_filter)], ["Aux1", ex.aux1 ? "On" : "Off"], ["Aux2", ex.aux2 ? "On" : "Off"],
    ["Use previous bar equity for position sizing", yes(limits.prev_bar_equity)], ["AmiBroker precision for share counts", yes(limits.amibroker_precision)],
    ["UC: skip entry on an upper-circuit close", yes(ex.skip_entry_on_circuit)],
    ["LC: hold a long's exit on a lower-circuit close", yes(ex.defer_exit_on_circuit)],
    ["Circuit test", ex.circuit === "real" ? "Real circuit only (NSE band)" : "AFL rule (close at the low / high)"],
  ];
  if (ex.turnover_filter) rows.push(["Turnover floor", ex.turnover_floor?.length ? ex.turnover_floor.map(([year, value]) => `${year}: ${value}`).join(" · ") : "AFL default"]);
  if (ex.capital !== undefined || spec.portfolio) {
    const c = ex.costs?.commission;
    rows.push(["Brokerage (%)", String(c?.pct ?? 0)], ["Slippage (bps)", String(ex.costs?.slippage?.bps ?? 0)],
      ["Allow position size shrinking", yes(limits.shrink ?? (!!spec.portfolio || ex.limits === undefined))],
      ["Minimum shares", String(limits.min_shares ?? 0)], ["Round lot", String(limits.round_lot ?? 1)],
      ["Minimum position value", String(limits.min_value ?? 0)], ["Maximum position value", String(limits.max_value ?? 0)],
      ["Limit trade size (% of bar volume)", String(limits.max_volume_pct ?? 0)]);
    if (c?.per_order !== undefined) rows.push(["Brokerage per order", String(c.per_order)]);
    if (c?.per_unit !== undefined) rows.push(["Brokerage per share", String(c.per_unit)]);
  }
  return rows;
}

/** The Rules sheet, in the research team's layout: a title, then Item | Value under Strategy, Entry and Exit. */
export function rulesSheet(ctx: RunContext, r: Pick<RunResult, "from" | "to"> & { instrument?: Pick<RunResult["instrument"], "ticker"> }): (string | number | null)[][] {
  const { spec, catalogue: cat } = ctx, dir = spec.direction ?? "long";
  const rows: (string | number | null)[][] = [["STRATEGY RULES"]];
  const head = (title: string) => rows.push([], [title]), add = (item: string, value: string) => rows.push([item, value]);
  head("Strategy");
  add("Instrument", r.instrument?.ticker ?? "");
  if (spec.portfolio) {
    const universe = spec.portfolio.universe, basket = cat.portfolio?.baskets.find((b) => b.id === universe.basket);
    add("Database", basket?.database ?? "Vault lists");
    add("Watchlist", basket ? `${basket.label ?? basket.id} · ${basket.members} names` : universe.basket ?? `Custom list · ${universe.tickers?.length ?? 0} names`);
  }
  add("Backtest date range", `${dmy(r.from)} → ${dmy(r.to)}`);
  add("Timeframe", TF[ctx.tf ?? "D"] ?? String(ctx.tf));
  add("Positions", dir === "short" ? "Short only" : dir === "both" ? "Long and short" : "Long only");
  if (Number(ctx.fees)) add("Fees", `${Number(ctx.fees)} bps per side`);
  const changed = changedSettings(spec);
  if (changed.length) add("AmiBroker settings changed", changed.join(", "));
  // With / without filter, and which: the date periods and the indicator filter rows that were switched on
  const df = spec.date_filter, used = [
    ...(df && !df.off && df.windows.length ? [`Dates: ${dateFilterName(df)} · ${df.windows.length} periods${df.reentry ? ` · ${df.reentry === "running" ? "Running" : "Fresh"}` : ""}`] : []),
    ...(spec.blackouts ?? []).map((b) => `No short in: ${b.name} · ${b.windows.length} windows · ${b.reentry === "running" ? "Running" : "Fresh"}`),
    ...sides(spec).flatMap(({ pre, side }) => side.entry.all.filter((n) => (n as Obj).filter === true && (n as Obj).off !== true)
      .map((n) => `${pre ? "Short " : ""}Indicator: ${words(n, cat)}${(n as Obj).filter_exit === true ? " (also exits when it turns false)" : ""}`)),
  ];
  add("Filter", used.length ? `With filter — ${used.join("; ")}` : "Without filter");
  for (const { pre, side, short } of sides(spec)) {
    const tag = pre ? "Short " : "";
    head(`${tag}Entry`);
    // the filter rows are named in Strategy › Filter; Entry lists the buy rules only
    side.entry.all.filter((n) => (n as Obj).filter !== true).forEach((n, i) => add(`Entry ${i + 1}${(n as Obj).off === true ? " (off)" : ""}`, words(n, cat)));
    head(`${tag}Exit`);
    side.exit.any.forEach((n, i) => add(`${exitName(n, i)}${(n as Obj).off === true ? " (off)" : ""}`, words(n, cat)));
    for (const s of stopsOn(side.exit as Obj, undefined, ctx.tf)) add("Stop / target", s);
  }
  head("Backtest parameters");
  rows.push(...backtestParameterRows(spec, cat));
  return rows;
}

const dmy = (iso: string) => (/^\d{4}-\d{2}-\d{2}$/.test(iso) ? `${iso.slice(8, 10)}-${iso.slice(5, 7)}-${iso.slice(0, 4)}` : iso);
/** The research team's index codes in tradesheet tab names (NF_…, BN_…, MD_…). */
const INDEX_CODE: Record<string, string> = { "NIFTY 50": "NF", "NIFTY BANK": "BN", NIFTYBANK: "BN", "NIFTY MIDCAP 100": "MD", NIFTYMIDCAP100: "MD" };
const SHORT_IND: Record<string, string> = { supertrend: "ST", bb: "BB", bbpct: "%B", rsi: "RSI", ema: "EMA", sma: "SMA", atr: "ATR", macd: "MACD", roc: "ROC" };
/** A rule in a few characters for a tab name: the first indicator and its numbers ("ST 5,1"), or the exit's short name. */
function shortRule(n: RuleNode | undefined, exit: boolean, i: number): string {
  if (!n) return "";
  if (exit) {
    const nc = nCandleOf(bare(n));
    if (nc) return `Ncandle-${nc.n}${nc.tf === "D" ? "" : ` ${nc.tf}`}`;
    // other candle counts (green / red candles since entry): the count is the rule's number
    if (exitName(n, i) === "N candle") { const v = JSON.stringify(n).match(/"value":(\d+)/); return `Ncandle-${v?.[1] ?? ""}`; }
  }
  let found: Obj | undefined;
  const visit = (x: unknown) => { if (found || !x || typeof x !== "object") return; const o = x as Obj; if (typeof o.s === "string" && o.p && typeof o.p === "object") { found = o; return; } Object.values(o).forEach(visit); };
  visit(n);
  if (!found) return exit ? exitName(n, i) : "Price";
  const p = Object.values(found.p as Record<string, number>).slice(0, 2).join(",");
  return `${SHORT_IND[found.s as string] ?? String(found.s).toUpperCase()}${p ? ` ${p}` : ""}`;
}
/** The trade tab's name, as the team names theirs: index code, entry and exit ("NF_En_ST 5,1_EX_ST 5,1"); ts-workbook trims it to Excel's 31. */
export function tsTabName(ctx: RunContext, r: RunResult): string {
  const ticker = r.instrument?.ticker ?? "", code = INDEX_CODE[ticker.toUpperCase()] ?? ticker.replace(/\s+/g, "").slice(0, 6);
  const own = (ctx.spec.entry.all ?? []).filter((n) => (n as Obj).filter !== true && (n as Obj).off !== true), ex = (ctx.spec.exit.any ?? []).filter((n) => (n as Obj).off !== true);
  return `${code}_En_${shortRule(own[0], false, 0)}_EX_${shortRule(ex[0], true, 0) || stopTab(ctx.spec.exit as Obj)}`;
}
/** With no exit rule, the stop that exits, named as Download all exits names its sheets: "ATR 5-2,4", "ST 5-1,2", "HSL5", "PB10". */
function stopTab(x: Obj): string {
  const TAB: Record<string, string> = { W: " W", M: " M" };
  type Leg = { period?: number; mult?: number; p?: { atr_length?: number; factor?: number } };
  const da = x.dual_atr as { initial?: Leg; favour?: Leg; tf?: string } | undefined;
  if (da) {
    const [i, f] = [da.initial ?? {}, da.favour ?? {}];
    return `ATR ${i.period === f.period ? `${i.period}-${i.mult},${f.mult}` : `${i.period}-${i.mult},${f.period}-${f.mult}`}${TAB[da.tf ?? ""] ?? ""}`;
  }
  const dl = x.dual_line as { initial?: Leg & { s?: string; tf?: string }; favour?: Leg } | undefined;
  if (dl?.initial?.s === "supertrend") return `ST ${dl.initial.p?.atr_length}-${dl.initial.p?.factor},${dl.favour?.p?.factor}${TAB[dl.initial.tf ?? ""] ?? ""}`;
  const pct = (k: string) => (x[k] as { pct?: number } | undefined)?.pct;
  return [["stop_loss", "HSL"], ["target", "PB"], ["trailing", "TSL"]].filter(([k]) => x[k] !== undefined).map(([k, t]) => `${t}${pct(k) ?? ""}`).join(" ");
}
/** Every rule switched on, worded as on its card, keyed by its spec path ("entry.all[0]"): the optimization sheet's Rules lines. */
export function ruleLines(spec: Spec, cat: Catalogue, tf?: string) {
  const out = { entry: [] as { key: string; text: string }[], exit: [] as { key: string; text: string }[], filter: [] as { key: string; text: string }[] };
  for (const { pre, side } of sides(spec)) {
    const tag = pre ? "Short " : "";
    side.entry.all.forEach((n, i) => { if ((n as Obj).off === true) return;
      ((n as Obj).filter === true ? out.filter : out.entry).push({ key: `${pre}entry.all[${i}]`, text: `${tag}${words(n, cat)}` }); });
    side.exit.any.forEach((n, i) => { if ((n as Obj).off !== true) out.exit.push({ key: `${pre}exit.any[${i}]`, text: `${tag}${exitName(n, i)}: ${words(n, cat)}` }); });
    // the Dual ATR stop's line is keyed by its path, so its optimized multiples and periods join it
    for (const s of stopsOn(side.exit as Obj, undefined, tf)) out.exit.push({ key: side.exit.dual_atr && /^ATR \(/.test(s) ? `${pre}exit.dual_atr` : `${pre}stop ${s}`, text: `${tag}${s}` });
  }
  return out;
}
/** The template's Rules sheet fields, worded as in the Excel Rules list. */
export function tsRules(ctx: RunContext, r: RunResult) {
  const rows = rulesSheet(ctx, r), get = (k: string) => rows.find((x) => x[0] === k)?.[1] as string | undefined;
  const dir = ctx.spec.direction ?? "long";
  const entry = sides(ctx.spec).flatMap(({ side }) => side.entry.all.filter((n) => (n as Obj).filter !== true && (n as Obj).off !== true).map((n) => words(n, ctx.catalogue)));
  const exit = sides(ctx.spec).flatMap(({ side }) => [...side.exit.any.filter((n) => (n as Obj).off !== true).map((n, i) => `${exitName(n, i)}: ${words(n, ctx.catalogue)}`),
    ...stopsOn(side.exit as Obj, undefined, ctx.tf)]);
  // the last trade may still be open: the tradesheet values it at the last close, and says so here
  const open = r.trades?.find((t) => t.open);
  if (open) exit.push(`Last trade still open: valued at the close on ${dmy(open.exit || r.to)}`);
  const setup = sides(ctx.spec).flatMap(({ side }) => [...side.entry.all, ...side.exit.any]).filter((n) => nodeKind(bare(n)) === "setup").map((n) => words(n, ctx.catalogue));
  return { timeframe: TF[ctx.tf ?? "D"] ?? String(ctx.tf), index: r.instrument?.ticker ?? "", period: `${dmy(r.from)} to ${dmy(r.to)}`, strategy: tsTabName(ctx, r),
    position: dir === "short" ? "Short" : dir === "both" ? "Long & Short" : "Long", filter: get("Filter") ?? "Without filter", setup: setup.join("; ") || "—", entry, exit, settings: backtestParameterRows(ctx.spec, ctx.catalogue) };
}
