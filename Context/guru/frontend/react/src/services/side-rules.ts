// Strategies whose book prints separate long and short rules (user 24 Dec 2026: 1-2-3-4 first, others after it is approved).
// The words are the book's; the group (F Setup, E Entry, X Exit) of each rule is the one recorded in the engine's rule list.
export interface SideRules {source: string; long: string[]; short: string[]}
export const SIDE_RULES: Record<string, SideRules> = {
  ats_1234: {
    source: "Connors on Advanced Trading Strategies, chapter 8, PDF p.54 (For buys) and p.55 (For sells)",
    long: [
      "F|Identify a market whose 14-day ADX is greater than 30. The higher the ADX, the better.",
      "F|The 14-day +DI reading must be greater than the 14-day -DI reading.",
      "E|Wait for the market to have a 1-2-3 correction. This means that the market must make three consecutive intraday lower lows or any combination of two lower lows and an inside day.",
      "E|On day four only, buy 1 tick (1/8 for equities) above the day-three high.",
      "X|When filled, your initial protective stop should be near the day-three low.",
      "X|As the position moves in your favor, you should trail your stops.",
    ],
    short: [
      "F|ADX > 30. The higher the ADX, the better.",
      "F|The -DI must be greater than the +DI.",
      "E|Wait for a 1-2-3 rally. Three higher highs or any combination [of] two higher highs and an inside day.",
      "E|On day four only, sell (short for equities) 1 tick (1/8) below the day-three low.",
      "X|Your initial protective stop should be near the day-three high.",
      "X|As the position moves in your favor, trail your stops.",
    ],
  },
};
/** What the vault adds for both sides, taken from the recorded rules. */
export const addedRules = (rules: string[] = []) => rules.map(r => r.slice(r.indexOf("|") + 1)).filter(r => r.startsWith("[Not from the book]"));
