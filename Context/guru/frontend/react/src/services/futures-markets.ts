/** Futures markets a strategy has a measured result on (user 24 Dec 2026). The list comes from data/futures-markets.json,
 * written from the measured results at each release by scripts/futures-markets.mjs; nothing is inferred from the rule. */
interface Rule { id: string; instrument_policy?: {allowed_types?: string[]}; gate?: {allowed?: string[] | null} }
export const isFutures = (ticker?: string | null) => /\(Norgate &[^)]+\)$/.test(ticker || '');
export const futuresOnly = (rule?: Rule | null) => {
  const types = rule?.instrument_policy?.allowed_types || [];
  return types.length > 0 && types.every(type => type === 'futures');
};
/** "Gold (Norgate &GC)" -> "Gold futures" */
export const futuresLabel = (ticker: string) => ticker.replace(/ \(Norgate &[^)]+\)$/, ' futures');
/** Measured markets first; a rule newer than the file falls back to the markets its own gate publishes on.
 * `selected` keeps a market named in a link, so the engine's own answer is shown instead of another market. */
export function futuresChoices<T extends {ticker: string}>(rule: Rule | null | undefined, measured: Record<string, string[]>, pool: T[], selected = ''): T[] {
  if (!rule) return [];
  const names = new Set([...(measured[rule.id] || rule.gate?.allowed || []), selected].filter(isFutures));
  return pool.filter(t => names.has(t.ticker)).sort((a, b) => a.ticker.localeCompare(b.ticker));
}
/** What the prices are, on every futures run: the series ends long before the index data does. */
export const futuresNote = (last?: string) => `Futures prices: Norgate continuous contract, months joined and price-adjusted by the vendor${last ? `; data ends ${last.split('-').reverse().join('/')}` : ''}. The list shows only markets this strategy has a result on.`;
/** The joined series is shifted at every roll and can pass through zero, so a percentage return of holding it means nothing. */
export const noFuturesHold = 'Buy & hold is not shown for futures: the joined contract prices are adjusted at every roll, so a percentage return from holding them would be misleading.';
