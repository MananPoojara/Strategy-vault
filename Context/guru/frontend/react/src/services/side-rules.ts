// Strategies whose book prints separate long and short rules (user 24 Dec 2026).
// The words are the book's. Strategies whose recorded lines already name their side need no entry here: see splitSides.
export interface SideRules {source?: string; long: string[]; short: string[]}
// One file per book: src/catalogue/side-rules/<book>.json, {strategy id: {source, long, short}}.
const FILES = import.meta.glob<Record<string, SideRules>>("../catalogue/side-rules/*.json", {import: "default"});
const SIDE_RULES: Record<string, SideRules> = {};
/** Loads the file of the opened strategy's book; without one, or when it cannot be fetched, the recorded list is shown. */
export async function loadSideRules(book = ""): Promise<void> {
  try { Object.assign(SIDE_RULES, await FILES[`../catalogue/side-rules/${book}.json`]?.()); } catch { /* the recorded rules stay */ }
}
/** The two lists of a strategy that trades both ways, or null when it trades one way or its lines are not separated yet. */
export const sideRules = (v: {id: string; dir?: string; rules?: string[]}): SideRules | null =>
  SIDE_RULES[v.id] ?? (/both|\/|\bor\b|mirror/i.test(v.dir || "") ? splitSides(v.rules) : null);

const Q = `^["“'(\\s]*`, re = (s: string) => new RegExp(Q + s, "i");
const IN = {long: re("(enter long|long entr(y|ies)|go long|open long|buys?|longs?)\\b(?!-)"), short: re("(enter short|short entr(y|ies)|go short|open short|sell ?short|shorts?|sells?)\\b(?!-)")};
const OUT = {long: re("((close|exit|sell) long|long exits?|longs?\\b|buys:|sell\\b(?! ?short))"), short: re("((close|exit|cover) shorts?|short exits?|shorts?\\b|sells:|cover\\b|buy ?to ?cover)")};
const LONG_WORD = /\b(buys?|buying|longs?)\b(?!-)/i, SHORT_WORD = /\b(sells?|selling|sellshort|shorts?|cover|mirror\w*|revers\w+ for)\b(?!-)/i, BOTH_WAYS = re("(long entry and short exit|short entry and long exit)\\b");
/** Long and short lists from recorded lines that each name one side ("Enter Long: …", "Close Short: …"). The words are not changed and a line
 * that names no side goes to both. Null when any line speaks of both sides: such a strategy keeps its recorded list until its book is read. */
export function splitSides(rules: string[] = []): SideRules | null {
  const long: string[] = [], short: string[] = []; let inLong = 0, inShort = 0;
  for (const raw of rules) {
    const cut = raw.indexOf("|"), tag = raw.slice(0, cut), text = raw.slice(cut + 1), both = text.match(BOTH_WAYS);
    if (both && tag === "E") { const l = /^long entry/i.test(both[1]); (l ? long : short).push(raw); (l ? short : long).push("X|" + text); l ? inLong++ : inShort++; continue; }
    if (!LONG_WORD.test(text) && !SHORT_WORD.test(text)) { long.push(raw); short.push(raw); continue; }
    const by = tag === "X" ? OUT : IN, s = by.short.exec(text), l = s ? null : by.long.exec(text), rest = text.slice((s || l)?.[0].length ?? 0);
    if (l && !SHORT_WORD.test(rest)) { long.push(raw); if (tag === "E") inLong++; }
    else if (s && !LONG_WORD.test(rest)) { short.push(raw); if (tag === "E") inShort++; }
    else return null;
  }
  return inLong && inShort ? {long, short} : null;
}
