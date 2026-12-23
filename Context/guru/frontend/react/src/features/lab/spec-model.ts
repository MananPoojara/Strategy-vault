import { COPY } from "./labels";
import { formulaLabel, isFormulaOperand } from "./formula";
import { describeOperand } from "./rule-tree"; // call-time only (rule-tree imports this module)
import type { Catalogue, Cond, Dist, IndicatorParam, Operand, OptimizeDim, RuleNode, SeriesOperand, Spec, ValueOperand } from "./types";

/** A calculation choice rather than a number: a variant, or a small integer list such as "Mode (0 TradingView, 1 AmiBroker)". */
export const isChoice = (p: IndicatorParam) => p.key === "variant" || (p.integer && p.max - p.min <= 10 && /\(0 .+, 1 .+\)\s*$/.test(p.label));

export type Side = "entry" | "exit";
/** Operands that are not catalogue series. Phase 7 adds entries here (or the catalogue starts listing them). */
export const SPECIAL_OPERANDS: { s: string; label: string; sides: Side[] }[] = [{ s: "bars_held", label: "Bars held", sides: ["exit"] }];
export interface PriceOrder { key: "limit" | "stop_loss" | "target" | "trailing"; side: Side; label: string; pct: [number, number]; zeroOk: boolean }
/** Price orders the engine accepts (rules.rs bounds). Phase 7 order types are added here. */
export const PRICE_ORDERS: PriceOrder[] = [
  { key: "limit", side: "entry", label: "Limit entry", pct: [0, 50], zeroOk: true },
  { key: "stop_loss", side: "exit", label: "Stop-loss", pct: [0, 99], zeroOk: false },
  { key: "target", side: "exit", label: "Target", pct: [0, 1000], zeroOk: false },
  { key: "trailing", side: "exit", label: "Trailing stop", pct: [0, 99], zeroOk: false },
];
export const OPERATOR_LABELS: Record<string, string> = {
  "=": "equals", "!=": "is not", crosses: "crosses", between: "is between", outside: "is outside", rising: "is rising for", falling: "is falling for",
  crosses_above: "crosses above", crosses_below: "crosses below", ">": "is above", "<": "is below", ">=": "is at least", "<=": "is at most",
};

export const defaultSpec = (): Spec => ({
  v: 1,
  entry: { all: [{ lhs: { s: "close" }, op: ">", rhs: { s: "ema", p: { length: 50 } } }] },
  exit: { any: [{ lhs: { s: "bars_held" }, op: ">=", rhs: { value: 5 } }] },
});
/** The blank base: one indicator buy rule (RSI 14 crosses above 30), no sell rule, trades at the signal bar's close. */
export const starterSpec = (): Spec => ({ v: 1, entry: { all: [{ lhs: { s: "rsi", p: { length: 14, variant: 2 } }, op: "crosses_above", rhs: { value: 30 } }] }, exit: { any: [] }, execution: { fill: "close" } });

export const isValue = (o: unknown): o is ValueOperand =>
  typeof o === "object" && o !== null && Object.keys(o).length === 1 && typeof (o as ValueOperand).value === "number";
export const isSeries = (o: unknown): o is SeriesOperand => typeof o === "object" && o !== null && typeof (o as SeriesOperand).s === "string";

export const isCond = (n: unknown): n is Cond => typeof n === "object" && n !== null && "lhs" in n && "rhs" in n &&
  typeof (n as Cond).op === "string" && !["between", "outside", "rising", "falling"].includes((n as Cond).op);

export const conds = (spec: Spec, side: Side): RuleNode[] => (side === "entry" ? spec.entry.all : spec.exit.any);
const withConds = (spec: Spec, side: Side, list: RuleNode[]): Spec =>
  side === "entry" ? { ...spec, entry: { ...spec.entry, all: list } } : { ...spec, exit: { ...spec.exit, any: list } };
export const setCond = (spec: Spec, side: Side, i: number, cond: RuleNode) => withConds(spec, side, conds(spec, side).map((c, j) => (j === i ? cond : c)));
export const addCond = (spec: Spec, side: Side, cond: RuleNode) => withConds(spec, side, [...conds(spec, side), cond]);
export const removeCond = (spec: Spec, side: Side, i: number) => withConds(spec, side, conds(spec, side).filter((_, j) => j !== i));
export const conditionCount = (spec: Spec) => spec.entry.all.length + spec.exit.any.length;

const without = <T extends object>(obj: T, key: string): T => {
  const copy = { ...obj } as Record<string, unknown>;
  delete copy[key];
  return copy as T;
};
export const orderOf = (spec: Spec, key: PriceOrder["key"]): Dist | undefined => {
  const d = key === "limit" ? spec.entry.limit : spec.exit[key];
  return d && !("at" in d) ? d : undefined;
};

export function setExecution(spec: Spec, patch: Partial<NonNullable<Spec["execution"]>>): Spec {
  let execution: Record<string, unknown> = { ...(spec.execution ?? {}) };
  for (const [k, v] of Object.entries(patch)) execution = v === undefined ? without(execution, k) : { ...execution, [k]: v };
  return Object.keys(execution).length ? { ...spec, execution } : without(spec, "execution");
}

export function setOrder(spec: Spec, key: PriceOrder["key"], dist: Dist | undefined): Spec {
  if (key === "limit") {
    const entry = dist ? { ...spec.entry, limit: dist } : without(spec.entry, "limit");
    // The engine refuses execution.fill with a limit entry; fill also set exit fills, so keep that as exit_fill.
    const ex = spec.execution;
    return dist ? setExecution({ ...spec, entry }, { fill: undefined, ...(ex?.fill !== undefined && ex.exit_fill === undefined ? { exit_fill: ex.fill } : {}) }) : { ...spec, entry };
  }
  return { ...spec, exit: dist ? { ...spec.exit, [key]: dist } : without(spec.exit, key) };
}
export const setDirection = (spec: Spec, dir: NonNullable<Spec["direction"]>): Spec => (dir === "long" ? without(spec, "direction") : { ...spec, direction: dir });

function parsePath(path: string): (string | number)[] {
  return path.split(".").flatMap((part) => {
    const match = /^([^[\]]+)((?:\[\d+\])*)$/.exec(part);
    if (!match) throw new Error(`Unreadable setting path ${path}`);
    return [match[1], ...[...match[2].matchAll(/\[(\d+)\]/g)].map((x) => Number(x[1]))];
  });
}
export const getAt = (obj: unknown, path: string): unknown =>
  parsePath(path).reduce<unknown>((o, k) => (o == null ? undefined : (o as Record<string | number, unknown>)[k]), obj);
export function setAt<T>(obj: T, path: string, value: unknown): T {
  const keys = parsePath(path);
  const go = (o: unknown, i: number): unknown => {
    if (i === keys.length) return value;
    const copy = (Array.isArray(o) ? [...o] : { ...((o as object) ?? {}) }) as Record<string | number, unknown>;
    copy[keys[i]] = go((o as Record<string | number, unknown> | undefined)?.[keys[i]], i + 1);
    return copy;
  };
  return go(obj, 0) as T;
}

/** One optimizer combination on a spec: a rule switch (`….off`) becomes off: true or no key (rules.rs takes only true/false). */
export const withCombination = (spec: Spec, dims: { path: string }[], values: number[]): Spec =>
  dims.reduce((s, d, i) => (d.path.endsWith(".off") ? (values[i] ? setAt(s, d.path, true) : removeAt(s, d.path)) : setAt(s, d.path, values[i])), withOptimize(spec, []));

export function removeAt<T>(obj: T, path: string): T {
  const keys = parsePath(path);
  const go = (o: unknown, i: number): unknown => {
    const key = keys[i];
    if (!o || typeof o !== "object" || !Object.hasOwn(o, key)) return o;
    if (Array.isArray(o)) {
      if (typeof key !== "number") return o;
      const copy = [...o];
      if (i === keys.length - 1) copy.splice(key, 1);
      else {
        const next = go(o[key], i + 1);
        if (next === o[key]) return o;
        copy[key] = next;
      }
      return copy;
    }
    const record = o as Record<string | number, unknown>;
    const copy = { ...record };
    if (i === keys.length - 1) delete copy[key];
    else {
      const next = go(record[key], i + 1);
      if (next === record[key]) return o;
      copy[key] = next;
    }
    return copy;
  };
  return go(obj, 0) as T;
}
export const putAt = <T,>(obj: T, path: string, value: unknown): T => value === undefined ? removeAt(obj, path) : setAt(obj, path, value);

export interface OptimizableSetting { path: string; label: string; current: number; min: number; max: number; step: number; integer: boolean }
const orderPath = (key: PriceOrder["key"]) => (key === "limit" ? "entry.limit" : `exit.${key}`);
export function optimizablePaths(spec: Spec, cat: Catalogue): OptimizableSetting[] {
  const out: OptimizableSetting[] = [];
  for (const side of ["entry", "exit"] as const)
    conds(spec, side).forEach((cond, i) => {
      if (!isCond(cond)) return;
      for (const slot of ["lhs", "rhs"] as const) {
        const o = cond[slot];
        const base = `${side === "entry" ? "entry.all" : "exit.any"}[${i}].${slot}`;
        const tag = `${side === "entry" ? "Entry" : "Exit"} ${i + 1}`;
        if (isValue(o)) {
          const span = Math.max(Math.abs(o.value) * 0.5, 1);
          out.push({ path: `${base}.value`, label: `${tag} · number`, current: o.value, min: o.value - span, max: o.value + span, step: 1, integer: Number.isInteger(o.value) });
        } else if (isSeries(o)) {
          const ind = cat.indicators.find((x) => x.id === o.s);
          for (const p of ind?.params ?? [])
            out.push({ path: `${base}.p.${p.key}`, label: `${tag} · ${ind!.name} ${p.label}`, current: o.p?.[p.key] ?? p.default,
              min: p.min, max: p.max, step: p.step ?? (p.integer ? 1 : (p.max - p.min) / 100), integer: p.integer });
        }
      }
    });
  for (const order of PRICE_ORDERS) {
    const d = orderOf(spec, order.key);
    if (!d || !("pct" in d || "atr" in d)) continue;
    const isPct = "pct" in d;
    out.push({ path: `${orderPath(order.key)}.${isPct ? "pct" : "atr"}`, label: `${order.label} · ${isPct ? "%" : "ATR ×"}`,
      current: isPct ? d.pct : d.atr, min: isPct ? (order.zeroOk ? order.pct[0] : 0.5) : 0.25, max: isPct ? order.pct[1] : 50, step: isPct ? 0.5 : 0.25, integer: false });
  }
  return out;
}
export const valuesCount = (d: OptimizeDim) => (d.step > 0 && d.to >= d.from ? Math.floor((d.to - d.from) / d.step + 1e-9) + 1 : 0);
export const comboCount = (dims: OptimizeDim[]) => dims.reduce((n, d) => n * valuesCount(d), dims.length ? 1 : 0);
export const withOptimize = (spec: Spec, dims: OptimizeDim[]): Spec => (dims.length ? { ...spec, optimize: dims } : without(spec, "optimize"));

export const specBytes = (spec: Spec) => new TextEncoder().encode(JSON.stringify(spec)).length;
// Engine cap 8192 bytes; the gateway caps the URL-encoded query at 16384, so keep margins for ticker/dates.
export const SPEC_BYTE_BUDGET = 7500;
const MAX_ENCODED = 15000;
export const specTooLong = (spec: Spec) => specBytes(spec) > SPEC_BYTE_BUDGET || new URLSearchParams({ spec: JSON.stringify(spec) }).toString().length > MAX_ENCODED;

function distProblems(label: string, d: Dist, [lo, hi]: [number, number], zeroOk: boolean): string[] {
  if ("pct" in d)
    return (zeroOk ? d.pct >= lo : d.pct > lo) && d.pct <= hi ? [] : [`${label}: % must be ${zeroOk ? `from ${lo}` : `above ${lo}`} and at most ${hi}.`];
  if ("points" in d) return Number.isFinite(d.points) && (zeroOk ? d.points >= 0 : d.points > 0) && d.points <= 1e9
    ? [] : [`${label}: points must be ${zeroOk ? "from" : "above"} 0 and at most 1000000000.`];
  if ("profit_pct" in d) return d.profit_pct > 0 && d.profit_pct < 100 ? [] : [`${label}: % of profit must be above 0 and below 100.`];
  const out: string[] = [];
  if (!(d.atr > 0 && d.atr <= 50)) out.push(`${label}: ATR multiplier must be above 0 and at most 50.`);
  if (d.atr_length !== undefined && !(Number.isInteger(d.atr_length) && d.atr_length >= 1 && d.atr_length <= 500))
    out.push(`${label}: ATR length must be a whole number from 1 to 500.`);
  return out;
}

/** UX pre-checks only; the engine stays the authority (unknown series ids are left to it). */
export function specProblems(spec: Spec, cat: Catalogue): string[] {
  const out: string[] = [];
  if (!spec.entry.all.length && spec.portfolio?.mode!=="rotation") out.push(COPY.emptyEntry);
  if (spec.portfolio && spec.date_filter && !spec.date_filter.off) out.push("A date filter works on a single instrument only; switch it off (Settings → Date filter) for a portfolio.");
  const alwaysIn = spec.direction === "both" && (spec.execution?.opposite ?? "reverse") === "reverse" &&
    !spec.exit.any.length && !spec.short_side?.exit.any.length;
  const sides = [{ side: spec, prefix: "", title: "" },
    ...(spec.short_side ? [{ side: spec.short_side, prefix: "short_side.", title: "Short side: " }] : [])];
  for (const { side, prefix, title } of sides) {
    // rules.rs DateFilter::exits: the window-change exit closes trades; with Fresh / Running the rules' own exits end the paper trade
    const dated = !!spec.date_filter && !spec.date_filter.off && spec.date_filter.exit_at_change !== false && !spec.date_filter.reentry;
    const filterExit = side.entry.all.some((n) => { const x = n as Record<string, unknown>; return x.filter_exit === true && x.off !== true; }); // rules.rs filter_exits
    const priceExit = ["stop_loss", "target", "trailing", "breakeven", "dual_atr", "dual_line", "month_hold"].some((k) => side.exit[k] !== undefined) || !!side.exit.take_profits?.length || dated || filterExit;
    if (spec.portfolio?.mode!=="rotation" && !alwaysIn && !side.exit.any.length && !priceExit)
      out.push(`${prefix ? "Short side: p" : "P"}ick an exit in the Exit card.`);
    if (side.entry.all.length + side.exit.any.length > cat.max_conditions)
      out.push(`${title}${title ? "use" : "Use"} at most ${cat.max_conditions} conditions in total.`);
  }
  for (const side of ["entry", "exit"] as const)
    conds(spec, side).forEach((c, i) => {
      if (!isCond(c)) return;
      const tag = `${side === "entry" ? "Entry" : "Exit"} ${i + 1}`;
      if (isValue(c.lhs) && isValue(c.rhs)) out.push(`${tag}: a condition cannot compare two numbers; one side must be a series.`);
      for (const o of [c.lhs, c.rhs]) {
        const special = isSeries(o) ? SPECIAL_OPERANDS.find((x) => x.s === o.s && !x.sides.includes(side)) : undefined;
        if (special) out.push(`${tag}: ${special.label} can only be used in ${special.sides.join(" or ")} conditions.`);
        const ind = isSeries(o) ? cat.indicators.find((x) => x.id === o.s && !x.computed) : undefined;
        if (ind) out.push(`${tag}: ${ind.name} is listed only and cannot be used in rules. ${ind.note}`.trim());
      }
    });
  for (const order of PRICE_ORDERS) {
    const d = orderOf(spec, order.key);
    if (d) out.push(...distProblems(order.label, d, order.pct, order.zeroOk));
  }
  if (specTooLong(spec)) out.push(COPY.tooLong);
  return out;
}

/** The engine refuses a cost query that differs from execution.cost_bps, so only one is ever sent. */
export function runQuery(spec: Spec, fees: string, slippage: string): { cost?: number; slippage?: number } {
  if (spec.execution?.capital !== undefined) return {};
  const q: { cost?: number; slippage?: number } = {};
  if (spec.execution?.cost_bps === undefined && fees.trim() !== "" && Number.isFinite(Number(fees))) q.cost = Number(fees);
  if (slippage.trim() !== "" && Number.isFinite(Number(slippage))) q.slippage = Number(slippage);
  return q;
}

/** The engine needs more than 20 bars on each side of the split. */
export function splitDate(dates: string[], heldBackPct: number): string | null {
  if (heldBackPct <= 0) return null;
  const i = Math.floor(dates.length * (1 - heldBackPct / 100));
  return i > 20 && dates.length - i > 20 ? dates[i] : null;
}

export function friendlyReason(reason: string): string {
  if (reason === "open") return "Still open at the end";
  const order = /^exit\.(stop_loss|target|trailing|breakeven)( \(gap at the open\))?$/.exec(reason);
  if (order) return ({ stop_loss: "Stop-loss", target: "Target", trailing: "Trailing stop", breakeven: "Breakeven stop" } as const)[order[1] as "stop_loss"] + (order[2] ?? "");
  const rule = /^(short_side\.)?exit\.any\[(\d+)\]: (.*)$/.exec(reason);
  if (rule) return `${rule[1] ? "Short exit" : "Exit"} rule ${Number(rule[2]) + 1}: ${rule[3]}`;
  const filter = /^(short_side\.)?entry\.all\[\d+\]: filter turned false: (.*)$/.exec(reason);
  if (filter) return `${filter[1] ? "Short filter" : "Filter"} turned false: ${filter[2]}`;
  const fixed: Record<string, string> = { "reverse to long": "Reversed to long", "reverse to short": "Reversed to short", "opposite entry": "Opposite signal",
    expiry: "Contract expiry", margin_call: "Margin call", roll: "Contract roll", "exit.dual_atr": "Dual ATR stop", "exit.dual_line": "Two-line exit" };
  return fixed[reason] ?? reason;
}

export const canonicalJson = (value: unknown): string =>
  JSON.stringify(value, (_key, x) =>
    x && typeof x === "object" && !Array.isArray(x) ? Object.fromEntries(Object.entries(x).sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0))) : x);

/** The since-entry candle counts of the ready-made exits and the default exit ("the 1st up close after entry");
 *  rules.rs counts from the bar after the entry bar. */
export const CANDLES = {
  up: { word: "up close", when: { lhs: { s: "close" }, op: ">", rhs: { s: "close", offset: 1 } } },
  down: { word: "down close", when: { lhs: { s: "close" }, op: "<", rhs: { s: "close", offset: 1 } } },
  green: { word: "green candle", when: { lhs: { s: "close" }, op: ">", rhs: { s: "open" } } },
  red: { word: "red candle", when: { lhs: { s: "close" }, op: "<", rhs: { s: "open" } } },
} satisfies Record<string, { word: string; when: Cond }>;
export type CandleKind = keyof typeof CANDLES;
export const candleCountNode = (kind: CandleKind, n: number): RuleNode => ({ lhs: { since_entry: "count", when: structuredClone(CANDLES[kind].when) }, op: ">=", rhs: { value: n } });
/** The kind and count of an "Nth up close after entry" row (an `off` switch allowed), else undefined. */
export function candleCount(node: RuleNode): { kind: CandleKind; n: number } | undefined {
  const x = node as Record<string, unknown>, lhs = x.lhs as Record<string, unknown> | undefined;
  if (Object.keys(x).some((k) => !["lhs", "op", "rhs", "off"].includes(k)) || x.op !== ">=" || !isValue(x.rhs) || !Number.isInteger(x.rhs.value) || x.rhs.value < 1) return undefined;
  if (!lhs || lhs.since_entry !== "count" || Object.keys(lhs).length !== 2) return undefined;
  const when = canonicalJson(lhs.when), kind = (Object.keys(CANDLES) as CandleKind[]).find((k) => canonicalJson(CANDLES[k].when) === when);
  return kind && { kind, n: x.rhs.value };
}
export const ordinal = (n: number) => `${n}${n % 100 >= 11 && n % 100 <= 13 ? "th" : ["th", "st", "nd", "rd"][n % 10] ?? "th"}`;

export function operandLabel(o: Operand, cat: Catalogue): string {
  if (isValue(o)) return String(o.value);
  if (isFormulaOperand(o)) return [formulaLabel(o), o.tf && o.tf !== "D" ? o.tf : "", o.offset ? `${o.offset} bar${o.offset === 1 ? "" : "s"} ago` : ""].filter(Boolean).join(" · ");
  if (!isSeries(o)) return "kept as is";
  const special = SPECIAL_OPERANDS.find((x) => x.s === o.s);
  if (special) return special.label;
  const ind = cat.indicators.find((x) => x.id === o.s);
  // the numbers only: a calculation choice (variant, Supertrend mode / Avg Val) is not part of the name ("Supertrend(5, 1)")
  const params = ind && o.p ? `(${ind.params.filter((p) => o.p![p.key] !== undefined && !isChoice(p)).map((p) => o.p![p.key]).join(", ")})` : "";
  return [`${ind?.name ?? o.s}${params}${o.out ? `.${o.out}` : ""}`, o.tf && o.tf !== "D" ? o.tf : "",
    o.offset ? `${o.offset} bar${o.offset === 1 ? "" : "s"} ago` : ""].filter(Boolean).join(" · ");
}

// ---- plain-language rules (Customize panel). One model for the summary text and the inline number inputs.
/** An editable number inside a phrase; `path` is a setAt path into the spec. */
export interface NumSlot { path: string; value: number; label: string; min?: number; max?: number; step?: number; integer?: boolean }
export type Phrase = (string | NumSlot)[];
export const phraseText = (p: Phrase) => p.map((x) => (typeof x === "string" ? x : String(x.value))).join("");

const UNIT: Record<string, string> = { D: "day", W: "week", M: "month" };
const PERIOD: Record<string, string> = { W: "weekly ", M: "monthly " };
const plural = (word: string, n: number) => (n === 1 ? word : `${word}s`);
const SHORT: Record<string, string> = { bbpct: "Bollinger %B" };
const OUT_SHORT: Record<string, string> = { plus_di: "+DI", minus_di: "−DI" };
const shortName = (id: string, name?: string) => SHORT[id] ?? (id.length <= 4 || !name ? id.toUpperCase() : name);

/** A value read from another instrument names it: "the close of NIFTYBANK". */
function operandPhrase(o: Operand, base: string, cat: Catalogue): Phrase {
  const symbol = (o as { symbol?: unknown }).symbol;
  const own = ownPhrase(o, base, cat);
  return typeof symbol === "string" && symbol ? [...own, ` of ${symbol.split(":").pop()}`] : own;
}
function ownPhrase(o: Operand, base: string, cat: Catalogue): Phrase {
  if (isValue(o)) return [{ path: `${base}.value`, value: o.value, label: "Threshold" }];
  if (!isSeries(o)) return [describeOperand(o, cat)]; // a formula: "(the close · 1 bar ago × 1.03)", "count(…, 3)"
  const tf = o.tf ?? "D";
  const unit = UNIT[tf] ?? "bar";
  const ago: Phrase = o.offset
    ? [" ", { path: `${base}.offset`, value: o.offset, label: `${plural(unit, 2)} ago`, min: 1, step: 1, integer: true }, ` ${plural(unit, o.offset)} ago`] : [];
  if (cat.price_sources.includes(o.s)) return [`the ${PERIOD[tf] ?? ""}${o.s}`, ...ago];
  const ind = cat.indicators.find((x) => x.id === o.s);
  // numbers only: a calculation choice (variant, Supertrend mode / Avg Val) is not part of the sentence ("Supertrend(5, 1)")
  const params = ind ? ind.params.filter((p) => (!o.p || o.p[p.key] !== undefined) && !isChoice(p)) : Object.keys(o.p ?? {}).map((key) => ({ key, label: key }));
  const slots: NumSlot[] = params.map((p) => {
    const meta = p as Partial<IndicatorParam>;
    return { path: `${base}.p.${p.key}`, value: o.p?.[p.key] ?? meta.default ?? 0, label: `${ind?.name ?? o.s} ${p.label}`,
      min: meta.min, max: meta.max, step: meta.step ?? (meta.integer ? 1 : undefined), integer: meta.integer };
  });
  const name = shortName(o.s, ind?.name);
  if (slots.length === 1 && params[0].key === "length" && (ind?.category === "Moving averages" || o.s === "lowest" || o.s === "highest")) {
    const n = slots[0].value;
    if (o.s === "lowest" || o.s === "highest") return [`the ${o.s} ${o.s === "lowest" ? "low" : "high"} of the last `, slots[0], ` ${plural(unit, n)}`, ...ago];
    return ["the ", slots[0], `-${unit} ${name}`, ...ago];
  }
  const label = o.out && OUT_SHORT[o.out] ? OUT_SHORT[o.out] : o.out && ind && ind.outputs.length > 1 ? `${name} ${o.out.replace(/_/g, " ")}` : name;
  return [`${PERIOD[tf] ?? ""}${label}`, ...(slots.length ? ["(", ...slots.flatMap((s, i) => (i ? [", ", s] : [s])), ")"] : []), ...ago];
}

/** The engine's AmiBroker rule (rules.rs follow_timeframe): a side with no tf, symbol or vs of its own (a price or an indicator) beside an
 *  indicator on a higher timeframe is read on that timeframe; its Timeframe box shows it as "Same as indicator". */
const PRICES = new Set(["open", "high", "low", "close", "hl2", "hlc3", "ohlc4", "oc2", "volume"]);
export function followTf(self: Operand, other: Operand | undefined): string | undefined {
  const a = self as Record<string, unknown>, b = (other ?? {}) as Record<string, unknown>, series = (o: Record<string, unknown>) => typeof o.s === "string" && o.s !== "bars_held";
  const free = series(a) && a.tf === undefined && a.symbol === undefined && a.vs === undefined;
  // only an indicator leads: today's close against a past quarter's close keeps its meaning
  return free && series(b) && !PRICES.has(b.s as string) && typeof b.tf === "string" && b.tf !== "D" ? b.tf : undefined;
}

function condPhrase(c: RuleNode, base: string, cat: Catalogue): { phrase: Phrase; when: boolean } {
  if (!isCond(c)) return { when: true, phrase: ["a rule shown only in Strategy rules"] };
  const candle = candleCount(c);
  if (candle) return { when: false, phrase: ["at the ", { path: `${base}.rhs.value`, value: candle.n, label: `${CANDLES[candle.kind].word}s after entry`, min: 1, step: 1, integer: true },
    `${ordinal(candle.n).replace(/^\d+/, "")} ${CANDLES[candle.kind].word} after entry`] };
  if (isSeries(c.lhs) && c.lhs.s === "bars_held" && isValue(c.rhs) && c.op === ">=")
    return { when: false, phrase: ["after ", { path: `${base}.rhs.value`, value: c.rhs.value, label: "Days held", min: 1, step: 1, integer: true }, ` ${plural("day", c.rhs.value)}`] };
  // a side that follows the other side's timeframe (followTf) is named with it: "crosses above the monthly close"
  const side = (o: Operand, slot: string, other: Operand) => {
    if (isSeries(o) && o.s === "bars_held") return ["the days held"];
    const tf = followTf(o, other);
    return operandPhrase(tf ? { ...o, tf } as Operand : o, `${base}.${slot}`, cat);
  };
  return { when: true, phrase: [...side(c.lhs, "lhs", c.rhs), ` ${OPERATOR_LABELS[c.op] ?? c.op} `, ...side(c.rhs, "rhs", c.lhs)] };
}

const ORDER_WORDS: Record<PriceOrder["key"], string> = { limit: "limit order", stop_loss: "stop-loss", target: "profit target", trailing: "trailing stop" };
function orderPhrase(spec: Spec, order: PriceOrder): Phrase | null {
  const d = orderOf(spec, order.key);
  if (!d) return null;
  const path = orderPath(order.key);
  const size: Phrase = "pct" in d
    ? [{ path: `${path}.pct`, value: d.pct, label: `${order.label} %`, min: order.pct[0], max: order.pct[1], step: 0.5 }, "%"]
    : "points" in d ? [{ path: `${path}.points`, value: d.points, label: `${order.label} points`, min: 0, step: 1 }, " points"]
    : "profit_pct" in d ? [{ path: `${path}.profit_pct`, value: d.profit_pct, label: `${order.label} % of profit`, min: 1, max: 99, step: 1 }, "% of open profit"]
    : [{ path: `${path}.atr`, value: d.atr, label: `${order.label} ATR multiple`, min: 0.25, max: 50, step: 0.25 }, " × ATR(",
       { path: `${path}.atr_length`, value: d.atr_length ?? 14, label: `${order.label} ATR length`, min: 1, max: 500, step: 1, integer: true }, ")"];
  if (order.key === "limit") return ["using a limit order ", ...size, ` ${spec.direction === "short" ? "above" : "below"} the signal close`];
  return ["at a ", ...size, ` ${ORDER_WORDS[order.key]}`];
}

/** One rule as a phrase whose number slots are paths inside the rule ("RSI(", lhs.p.length, ") is below ", rhs.value):
 *  `when` is true for a condition read after "when", false for "at the 1st up close after entry" or "after 5 days";
 *  undefined for a group. */
export function rulePhrase(node: RuleNode, cat: Catalogue): { phrase: Phrase; when: boolean } | undefined {
  if (!isCond(node)) return undefined;
  const { phrase, when } = condPhrase(node, "@", cat);
  return { when, phrase: phrase.map((x) => (typeof x === "string" ? x : { ...x, path: x.path.replace(/^@\./, "") })) };
}
export function ruleWords(node: RuleNode, cat: Catalogue): { text: string; when: boolean } | undefined {
  const r = rulePhrase(node, cat);
  return r && { text: phraseText(r.phrase), when: r.when };
}

const tagged = (tag: string, p: Phrase): Phrase => p.map((x) => (typeof x === "string" ? x : { ...x, label: `${tag} · ${x.label}` }));
export interface SpecPhrases { buy: string; sell: string; entry: Phrase[]; entryOrder: Phrase | null; exitWhen: Phrase[]; exitOther: Phrase[] }
export function describeSpec(spec: Spec, cat: Catalogue): SpecPhrases {
  const short = spec.direction === "short";
  const exits = conds(spec, "exit").map((c, i) => { const x = condPhrase(c, `exit.any[${i}]`, cat); return { ...x, phrase: tagged(`Exit ${i + 1}`, x.phrase) }; });
  return {
    buy: short ? "Sell short" : "Buy", sell: short ? "Cover" : "Sell",
    entry: conds(spec, "entry").map((c, i) => tagged(`Entry ${i + 1}`, condPhrase(c, `entry.all[${i}]`, cat).phrase)),
    entryOrder: orderPhrase(spec, PRICE_ORDERS[0]),
    exitWhen: exits.filter((x) => x.when).map((x) => x.phrase),
    exitOther: [...exits.filter((x) => !x.when).map((x) => x.phrase),
      ...PRICE_ORDERS.slice(1).map((o) => orderPhrase(spec, o)).filter((p): p is Phrase => p !== null)],
  };
}

const joinList = (items: string[], word: string) => (items.length < 2 ? items.join("") : `${items.slice(0, -1).join(", ")} ${word} ${items[items.length - 1]}`);
/** e.g. "Buy when the close is above the 200-day SMA and RSI(2) is below 4. Sell when RSI(2) is above 65." */
export function specSummary(spec: Spec, cat: Catalogue): string {
  const d = describeSpec(spec, cat);
  const entry = d.entry.length ? `${d.buy} when ${joinList(d.entry.map(phraseText), "and")}` : `${d.buy} (no entry rule yet)`;
  const exitParts = [...(d.exitWhen.length ? [`when ${joinList(d.exitWhen.map(phraseText), "or")}`] : []), ...d.exitOther.map(phraseText)];
  return `${entry}${d.entryOrder ? `, ${phraseText(d.entryOrder)}` : ""}. ${exitParts.length ? `${d.sell} ${exitParts.join(" or ")}.` : "No exit rule yet."}`;
}

/** A new strategy on the page, ready to change: the starter buy rule, no filter (Filters › Indicator adds close above EMA 200)
 *  and the ATR exit at the Exit card's own defaults (AmiBroker dual ATR, initial 5 × 2, favour 5 × 4
 *  on (H+L)/2). */
/** "Use as my rules": the indicator's buy rule (keeping the user's filters) and the sell rules the Default rules panel shows
 *  (its own exit, or the default exit) as the whole sell side. Any earlier stop, target or ATR band goes (Mahek BR01-05 P8). */
export const defaultRulesSpec = (spec: Spec, buy: RuleNode, sells: RuleNode[]): Spec => ({ ...spec,
  entry: { ...spec.entry, all: [buy, ...spec.entry.all.filter((n) => (n as Record<string, unknown>).filter === true)] },
  exit: { any: sells } });
export const newStrategySpec = (): Spec => {
  const s = starterSpec();
  return { ...s,
    // UC / LC circuits start off: most team AFLs leave them out (the Supertrend AFLs comment them out), so they are ticked per
    // strategy when its AFL uses them, as RSI_Setup_Entry does (05-11-2026: on by default broke NIFTY 50 trades on closes at
    // the day's low / high, Ritik "TS_NF_En_ST 1,5_EX_ST 5,1 (4)")
    exit: { ...s.exit, dual_atr: { initial: { period: 5, mult: 2, price: "hl2" }, favour: { period: 5, mult: 4, price: "hl2" } } } as Spec["exit"] };
};
