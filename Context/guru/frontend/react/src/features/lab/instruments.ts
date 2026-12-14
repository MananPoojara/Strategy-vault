import type { InstrumentsResponse, Market, SavedMarket, TickerRow } from "./types";

export interface InstrumentOption {
  ticker: string; label: string; disabled: boolean; reason?: string; type?: string; hasVolume: boolean;
  market?: SavedMarket; instrumentLabel?: string; first?: string; last?: string;
  /** AmiBroker database id (cp, n50, mid100…) and its name, for a stock picked by database as in AmiBroker. */
  database?: string; databaseLabel?: string;
}

/** "NIFTY 50 C&P (With Aux On - Off)_Updated Till 11-11-2026" -> "NIFTY 50 C&P": the database name without its drop date. */
export const databaseName = (folder: string) =>
  folder.replace(/[_\s]*updated till.*$/i, "").replace(/\(.*?\)/g, "").replace(/DATABASE DATABASE/, "DATABASE").replace(/\s+/g, " ").trim();

const notAdmitted = (type: string | undefined, allowed?: string[]) =>
  allowed && type && !allowed.includes(type) ? `Not admitted for this method (needs ${allowed.join(", ")})` : undefined;

/** in/us rows. Index rows carry no client-side type, so they stay selectable (spec §3.1). */
export function optionsFromTickers(rows: TickerRow[], allowedTypes?: string[], metadata: readonly {ticker:string;type:string;market:Market}[] = []): InstrumentOption[] {
  return rows.map((r) => {
    const declared=metadata.find(m=>m.ticker===r.ticker);
    const type = r.native ? r.asset_type : declared?.type;
    const reason = notAdmitted(type, allowedTypes);
    const databaseLabel = r.database ? databaseName(r.database) : undefined;
    return {
      ticker: r.ticker, label: r.native ? [r.symbol ?? r.ticker, databaseLabel ?? r.basket].filter(Boolean).join(" · ") : r.ticker,
      ...(r.database ? { database: r.basket, databaseLabel } : {}),
      disabled: !!reason, reason, type, hasVolume: r.has_volume, market: r.trusted_market ?? r.market ?? declared?.market, first: r.first, last: r.last,
    };
  });
}

export function optionsFromGl(res: InstrumentsResponse, allowedTypes?: string[]): InstrumentOption[] {
  return res.instruments.map((row) => {
    const i = row.instrument;
    const reason = row.status === "needs_data" ? row.reason : notAdmitted(i.type, allowedTypes);
    return {
      ticker: i.ticker, label: i.name ?? i.ticker, disabled: !!reason, reason, type: i.type, hasVolume: false,
      market: i.market ?? undefined, instrumentLabel: i.label,
      ...(row.status === "ready" ? { first: row.first, last: row.last } : {}),
    };
  });
}

/** India lists repeat a stock once per list (basket:nse500:ABB, basket:allfo:ABB…). nse500 and allfo share one
 *  file per stock; nifty50/midcap100 copies come from their own AmiBroker databases. Show each stock once, from
 *  the first list in this order; a saved non-preferred copy stays selectable under its own label. */
const IN_LIST_ORDER = ["nse500", "allfo", "nifty50", "midcap100"];
export interface OptionGroup { label: string; options: InstrumentOption[] }
const DATABASE_ORDER = ["cp", "n50", "mid100", "midsel", "alv"];
/** The AmiBroker databases the engine serves stocks from, in AmiBroker's order (C&P DATABASE first). */
export function databasesOf(options: readonly InstrumentOption[]): { value: string; label: string }[] {
  const seen = new Map<string, string>();
  for (const o of options) if (o.database && !seen.has(o.database)) seen.set(o.database, o.databaseLabel ?? o.database);
  const rank = (d: string) => { const i = DATABASE_ORDER.indexOf(d); return i < 0 ? DATABASE_ORDER.length : i; };
  return [...seen].sort((a, b) => rank(a[0]) - rank(b[0])).map(([value, label]) => ({ value, label }));
}

/** India with AmiBroker databases: indices, then the chosen database's stocks only (named by symbol), never a stock mixed
 *  from another database or an old list; a saved old-list stock stays selectable under its own label (user, 14-12-2026). */
export function groupedOptions(options: readonly InstrumentOption[], selected: string, market: Market, database?: string): OptionGroup[] {
  const dbs = market === "in" ? databasesOf(options) : [];
  if (dbs.length) {
    const db = database ?? options.find((o) => o.ticker === selected)?.database ?? dbs[0].value;
    const name = dbs.find((d) => d.value === db)?.label ?? db;
    const old = options.find((o) => o.ticker === selected && o.ticker.startsWith("basket:"));
    const groups: OptionGroup[] = [
      { label: "Indices", options: options.filter((o) => !o.type) },
      { label: `Stocks · ${name}`, options: options.filter((o) => o.database === db).map((o) => ({ ...o, label: o.ticker.split(":")[2] ?? o.label })) },
      { label: "Other", options: options.filter((o) => o.type && !o.database && !o.ticker.startsWith("basket:")) },
      { label: "Selected (old list)", options: old ? [{ ...old, label: `${old.ticker.split(":")[2]} (old ${old.ticker.split(":")[1]} list)` }] : [] },
    ];
    return groups.filter((g) => g.options.length);
  }
  const part = (t: string) => t.startsWith("basket:") ? t.split(":") : undefined;
  const rank = (t: string) => { const i = IN_LIST_ORDER.indexOf(part(t)?.[1] ?? ""); return i < 0 ? IN_LIST_ORDER.length : i; };
  const best = new Map<string, InstrumentOption>();
  if (market === "in") for (const o of options) { const p = part(o.ticker); if (!p) continue; const cur = best.get(p[2]); if (!cur || rank(o.ticker) < rank(cur.ticker)) best.set(p[2], o); }
  const shown = options.flatMap((o) => {
    const p = market === "in" ? part(o.ticker) : undefined;
    if (!p) return [o];
    if (best.get(p[2]) === o) return [{ ...o, label: p[2] }];
    return o.ticker === selected ? [{ ...o, label: `${p[2]} (${p[1]} data)` }] : [];
  });
  const groups: OptionGroup[] = [
    { label: "Indices", options: shown.filter((o) => !o.type) },
    { label: "Stocks", options: shown.filter((o) => o.type === "individual_stock") },
    { label: "ETFs", options: shown.filter((o) => o.type === "etf") },
    { label: "Other", options: shown.filter((o) => o.type && !["individual_stock", "etf"].includes(o.type)) },
  ];
  return groups.filter((g) => g.options.length);
}

export function defaultTicker(market: Market, options: InstrumentOption[]): string | undefined {
  if (market === "in" && options.some((o) => o.ticker === "NIFTY 50" && !o.disabled)) return "NIFTY 50";
  return options.find((o) => !o.disabled)?.ticker;
}

export const savedMarket = (market: Market, option?: InstrumentOption): SavedMarket =>
  market === "gl" && option?.market === "crypto" ? "crypto" : market;
