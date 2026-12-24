// Strategy settings in plain words (user sheet items 35 and 41, 24 Dec 2026). The meaning of a number is read from the engine's own
// label ("0 both, 1 long only, -1 short only"); a setting whose label does not explain its numbers stays a number.
export interface ParamDef {key: string; label: string; def: number; min?: number; max?: number; step?: number}
export interface ParamChoice {value: number; text: string}
export interface ParamView {name: string; choices: ParamChoice[] | null}

const NUM = "([-−]?\\d+)";
const EACH = new RegExp(`(?:^|[\\s(:,;.])${NUM}\\s*=\\s*([^;,()=]+)`, "g"); // "1 = long only"
const LIST = new RegExp(`(?:^|(?<!\\d)[:(,;]|\\bdefault)\\s*${NUM}:?\\s+([a-z][^;,()=]*)`, "gi"); // "0 both, 1 long only", "default 0: long and short"
const AFTER = /([a-z][^();,=]*?)\s*\((\d)\)/gi; // "reverses (1) or is ignored (0)"
/** The engine's most used labels in the desk's words, unit in brackets. Only the wording changes. */
const PLAIN: [RegExp, string][] = [[/^TRIN change % vs yesterday$/, "Thrust (TRIN change vs yesterday, %)"], [/^Exit on the close after N bars$/, "Hold for (bars)"],
  [/^Exit on the close N (trading )?days after entry$/, "Hold for (trading days)"], [/^Hold \(trading days after entry\)$/, "Hold for (trading days)"], [/^(Protective stop %|Stop-loss \(% of entry\))$/, "Stop-loss (%)"], [/^Profit target \(% of entry\)$/, "Profit target (%)"]];
const int = (s: string) => +s.replace("−", "-");
const cap = (s: string) => s.charAt(0).toUpperCase() + s.slice(1);
const side = (t: string): string | null => /^(both\b|long\s*(and|\+)\s*short|long\+short|stop and reverse)/i.test(t) ? "Both"
  : /^long( (side|half|pattern|entries))?( only)?$|^long (strategy|below \d+)$|^long ?(or|\/) ?(cash|flat)$/i.test(t) ? "Long Only"
  : /^short( (side|half))?( only)?$|^short (strategy|mirror|above \d+)$/i.test(t) ? "Short Only" : null;
const ORDER = ["Long Only", "Short Only", "Both"];

/** The values a whole-number setting can take, when its label names every one of them. */
function named(p: ParamDef, values: number[]): Map<number, string> {
  const out = new Map<number, string>(), add = (v: number, text: string) => { const t = text.replace(/[\s.:/]+$/, "").trim(); if (values.includes(v) && !out.has(v) && t.length > 1 && !/[<>=]$|^eq$/i.test(t)) out.set(v, t); };
  for (const m of p.label.matchAll(EACH)) add(int(m[1]), m[2]);
  if (out.size < values.length) for (const m of p.label.matchAll(LIST)) add(int(m[1]), m[2]);
  if (!out.size) for (const m of p.label.matchAll(AFTER)) add(+m[2], m[1].replace(/^\s*(or|and)\s+/i, ""));
  return out;
}

export function paramView(p: ParamDef): ParamView {
  const {min, max, step} = p, plain: ParamView = {name: PLAIN.find(([re]) => re.test(p.label))?.[1] ?? cap(p.label), choices: null};
  if (min === undefined || max === undefined || !step || ![min, max, step].every(Number.isInteger) || max <= min || (max - min) / step > 4) return plain;
  const values = Array.from({length: Math.floor((max - min) / step) + 1}, (_, i) => min + i * step), binary = min === 0 && max === 1, texts = named(p, values);
  if (binary && /^rev(erse)?$/.test(p.key) && /^opposite (signal|enter|entry signal)\b/i.test(p.label) && !/exit/i.test(p.label)) // 1 = reverses in every one of these labels
    return {name: "Reverse on opposite signal", choices: [{value: 1, text: "On"}, {value: 0, text: "Off"}]};
  if (texts.size === values.length) {
    const sides = values.map(v => side(texts.get(v)!));
    if (sides.every(Boolean) && new Set(sides).size === values.length) return {name: "Side", choices: values.map((value, i) => ({value, text: sides[i]!})).sort((a, b) => ORDER.indexOf(a.text) - ORDER.indexOf(b.text))};
    const head = p.label.match(/^([^:=()\d]{3,60}):/)?.[1];
    return {name: head ? cap(head.trim()) : plain.name, choices: values.map(value => ({value, text: cap(texts.get(value)!)}))};
  }
  if (binary && !/(^|[\s(])0\s*[=:,)]|= 0\b/.test(p.label)) return {name: cap(p.label.replace(/^1\s*=\s*/, "").replace(/\s*\(1\)/, "")), choices: [{value: 1, text: "On"}, {value: 0, text: "Off"}]};
  return plain;
}
/** One value as the reader sees it: the option's name, or the number. */
export const paramText = (p: ParamDef, value: number) => paramView(p).choices?.find(c => c.value === value)?.text ?? String(value);
