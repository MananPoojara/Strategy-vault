/** The rule-pattern classifier (docs/kg/KG_SCHEMA.md §4): one entry or exit rule of indicator `id` → its pattern, with the
 *  level, bars or output it uses. Deterministic; the first matching step wins; anything else is unclassified (quarantine). */
import type { RuleNode } from "../types";
import { ONTOLOGY, type PatternId } from "./ontology";

export interface Classified { pattern: PatternId; level?: string; bars?: number; output?: string }
export interface Unclassified { error: string }

const PRICE: ReadonlySet<string> = new Set(ONTOLOGY.price_sources);
const ALIAS = ONTOLOGY.operator_aliases as Record<string, string>;
const isPattern = (p: string): p is PatternId => p in ONTOLOGY.rule_patterns;
/** A level as its shortest decimal that reads back to the same number ("0.5", "-1", "70"): one ID per value (gate G5). */
export const canonLevel = (v: number): string => String(Number(v));

type Obj = Record<string, unknown>;
const series = (o: unknown) => (o && typeof o === "object" && typeof (o as Obj).s === "string" ? (o as Obj) : undefined);

export function classify(id: string, node: RuleNode | null): Classified | Unclassified {
  if (node === null) return { pattern: "no_exit" };
  const x = node as unknown as Obj;
  if (x.op === "rising" || x.op === "falling") return { pattern: x.op === "rising" ? "rising_bars" : "falling_bars", bars: Number(x.bars) };
  if (Array.isArray(x.then)) return { pattern: "sequence" };
  if (Array.isArray(x.any)) return { pattern: "any_of" };
  const op = ALIAS[String(x.op)];
  if (!op) return { error: `operator ${String(x.op)} has no alias` };
  const lhs = series(x.lhs), rhs = x.rhs as Obj | undefined, rs = series(rhs);
  const pick = (p: string, extra: Omit<Classified, "pattern"> = {}): Classified | Unclassified => isPattern(p) ? { pattern: p, ...extra } : { error: `no pattern ${p}` };
  if (rhs && typeof rhs.value === "number") return pick(`${op}_level`, { level: canonLevel(rhs.value) });
  if (lhs && PRICE.has(String(lhs.s)) && rs?.s === id) return pick(`price_${op}_line`, rs.out ? { output: String(rs.out) } : {});
  if (lhs?.s === id && rs?.s === id && (op === "cross_above" || op === "cross_below")) return pick(`${op}_own_output`, rs.out ? { output: String(rs.out) } : {});
  if (lhs?.s === id && rs && PRICE.has(String(rs.s)) && op === "equals") return pick("equals_price");
  return { error: "rule shape matches no pattern" };
}
export const isClassified = (c: Classified | Unclassified): c is Classified => "pattern" in c;
