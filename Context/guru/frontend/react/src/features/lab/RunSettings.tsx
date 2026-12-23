import { pickName, ruleIndicators, words } from "./PlainRules";
import { settingsLines } from "./Report";
import { variantOptions } from "./ParamsDialog";
import { isChoice } from "./spec-model";
import { dbName } from "./PortfolioPanel";
import { dayFirst } from "./DateField";
import { backtestParameterRows, ruleLines } from "./trade-explain";
import { DUAL_PRICES } from "./OrdersPanel";
import { ruleTimeframe, TF_LABELS } from "./labels";
import type { Catalogue, RuleNode, Spec } from "./types";
import "./run-settings.css";

type Obj = Record<string, unknown>;
const name = (label: string) => { const n = label.replace(/\s*\(.*$/, ""); return /^(mode|variant)$/i.test(n) ? "Calculation" : n; };

/** Each indicator the rules use with its numbers and its choices in words: "Supertrend 5, 1 · Calculation AmiBroker + crossed-band rule". */
export function indicatorLines(spec: Spec, cat: Catalogue): string[] {
  return ruleIndicators(spec, cat).map(({ ind, p }) => [pickName(ind, p),
    ...ind.params.filter(isChoice).map((q) => `${name(q.label)} ${variantOptions(q).find(([v]) => v === p[q.key])?.[1] ?? p[q.key]}`)].join(" · "));
}

/** The settings rows of a run: the report's Settings lines, then the portfolio and AFL gates the Strategy settings step sets. */
export function runSettingLines(spec: Spec, cat: Catalogue, run: { from: string; to: string }): [string, string][] {
  const pf = spec.portfolio, out = settingsLines(spec, run).filter(([k]) => k !== "Position limits");
  if (pf) {
    const b = cat.portfolio?.baskets.find((x) => x.id === pf.universe.basket);
    if (b?.database) out.push(["Database", dbName(b.database)]);
    out.push(["Watchlist", b ? `${b.label ?? b.id} · ${b.members} names` : String(pf.universe.basket ?? "—")], ["Maximum positions", String(pf.max_open)]);
  }
  out.push(...backtestParameterRows(spec, cat));
  return out;
}

/** Results › Rules & settings: the rules and settings of the run on screen (the spec sent with Run), so they read without going back. */
export function RunSettings({ spec, catalogue, run }: { spec: Spec; catalogue: Catalogue; run: { from: string; to: string } }) {
  const on = (n: RuleNode) => (n as Obj).off !== true;
  const buy = spec.entry.all.filter(on).map((n) => words(n, catalogue).text);
  const sell = spec.exit.any.filter(on).map((n) => words(n, catalogue)).map((w) => (w.when ? `when ${w.text}` : w.text));
  const inds = indicatorLines(spec, catalogue);
  return <section className="box lab-run-settings" data-lab-run-settings aria-label="Rules and settings of this run">
    <h3 className="box-h">Rules and settings of this run</h3>
    <table className="tbl"><tbody>
      <tr><td className="lab-report-key">Buy</td><td>{buy.length ? `when ${buy.join(" and ")}` : "—"}</td></tr>
      <tr><td className="lab-report-key">Sell</td><td>{sell.length ? sell.join(" or ") : "—"}</td></tr>
      {inds.map((t, i) => <tr key={t}><td className="lab-report-key">{i ? "" : "Indicators"}</td><td>{t}</td></tr>)}
      {runSettingLines(spec, catalogue, run).map(([k, v]) => <tr key={k}><td className="lab-report-key">{k}</td><td>{v}</td></tr>)}
    </tbody></table>
  </section>;
}

/** A read-only reminder above Settings and Results, with the rules and dates of the selected test. */
export function StrategyRunSummary({ spec, catalogue, period, tested, tf = "D" }: {
  spec: Spec; catalogue: Catalogue; period: { from: string; to: string }; tested?: { from: string; to: string }; tf?: string;
}) {
  const lines = ruleLines(spec, catalogue, tf);
  const entry = lines.entry.map((r) => r.text);
  const exit = lines.exit.map((r) => {
    const dual = r.key === "exit.dual_atr" ? spec.exit.dual_atr : r.key === "short_side.exit.dual_atr" ? spec.short_side?.exit.dual_atr : undefined;
    if (!dual) return r.text;
    const band = (b: typeof dual.initial) => `${b.period} × ${b.mult}, ${DUAL_PRICES.find(([key]) => key === (b.price ?? "hl2"))?.[1] ?? b.price}`;
    const resolved = ruleTimeframe(dual.tf, tf);
    const timeframe = TF_LABELS[resolved]?.toLowerCase() ?? resolved;
    return `${r.key.startsWith("short_side") ? "Short " : ""}Dual ATR · Initial ${band(dual.initial)} · Favour ${band(dual.favour)} · ${timeframe}${dual.period_end_only ? ", period-end exit" : ""}`;
  });
  const filters = lines.filter.map((r) => r.text);
  const dateFilter = settingsLines(spec).find(([label]) => label === "Date filter");
  if (dateFilter) filters.push(dateFilter[1]);
  const universe = spec.portfolio?.universe;
  const basket = catalogue.portfolio?.baskets.find((b) => b.id === universe?.basket);
  const adjusted = tested && (period.from !== tested.from || period.to !== tested.to);
  return <section className="lab-run-summary" data-lab-run-summary data-portfolio={universe ? "true" : undefined} aria-label={tested ? "Strategy tested" : "Selected strategy"}>
    <dl>
      <div><dt>Date range</dt><dd>From {dayFirst(period.from) || "First available bar"}</dd><dd>To {dayFirst(period.to) || "Last available bar"}</dd>
        {adjusted && <dd className="cap">Tested {dayFirst(tested.from)} – {dayFirst(tested.to)}</dd>}</div>
      {universe && <div><dt>Database</dt><dd>{basket?.database ? dbName(basket.database) : "Vault lists"}</dd>
        <dt>Watchlist</dt><dd>{basket ? `${basket.label ?? basket.id} · ${basket.members} names` : universe.basket ?? `Custom list · ${universe.tickers?.length ?? 0} names`}</dd></div>}
      <div><dt>Entry rules</dt>{entry.length ? entry.map((text, i) => <dd key={i}>{text}</dd>) : <dd>{spec.portfolio?.mode === "rotation" ? "Ranked rotation" : "No entry rule selected"}</dd>}</div>
      <div><dt>Exit rules</dt>{exit.length ? exit.map((text, i) => <dd key={i}>{text}</dd>) : <dd>{spec.portfolio?.mode === "rotation" ? "Rank-based exits" : "No exit rule selected"}</dd>}</div>
      {filters.length > 0 && <div className="lab-run-summary-filters"><dt>Filters</dt>{filters.map((text, i) => <dd key={i}>{text}</dd>)}</div>}
    </dl>
  </section>;
}
