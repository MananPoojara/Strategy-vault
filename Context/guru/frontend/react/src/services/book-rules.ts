// The rules of a strategy show only what the book says (user 24 Dec 2026). What the vault added, marked "[Not from the book]" in the
// recorded rules, is taken out here once for every screen; it stays in the parameters and under "How this is calculated".
const MARK = /\[\s*Not from the (?:book|article|source)\b/i, NO_EXIT = "X|The book gives no exit rule.", NO_EXACT = "X|The book does not give an exact exit.";
const clause = (s: string) => Math.max(s.lastIndexOf(". "), s.lastIndexOf("; "), s.lastIndexOf(".\" ")) + 1; // where the last sentence or clause starts
/** The two ends of a cut, joined without touching the book's words around it. */
const join = (a: string, b: string) => { const l = a.replace(/[\s;,]+$/, ""), r = b.trimStart(); return !r ? l : !l ? r : l + (/^[).,;]/.test(r) ? "" : " ") + r; };

/** One rule text without the vault's own words, and those words. */
export function splitBookText(text: string): {book: string; added: string[]} {
  const added: string[] = [];
  for (let m = MARK.exec(text); m; m = MARK.exec(text)) {
    const at = m.index, before = text.slice(0, at), close = text.indexOf("]", at);
    let open = -1; for (let i = at, depth = 0; i-- > 0;) { if (text[i] === ")") depth++; else if (text[i] === "(" && !depth--) { open = i; break; } }
    let from = at, to = text.length;
    if (open >= 0) { // inside brackets: from the last ; (or the bracket itself) to the closing bracket
      from = Math.max(open, before.lastIndexOf(";"));
      let depth = 1; for (to = open + 1; to < text.length; to++) { if (text[to] === "(") depth++; else if (text[to] === ")" && !--depth) break; }
      if (from === open) to = Math.min(text.length, to + 1);
    } else if (close >= 0 && /^\s*(\.|$)/.test(text.slice(close + 1)) && !/^\[[^\]]*:/.test(text.slice(at)) && before.trim()) { // a label behind its own clause: "p.path=0 = the old daily reading [Not from the book]."
      from = clause(before.trimEnd()); to = close + 1; if (text[to] === ".") to++;
    } else if (/[=:]\s*$/.test(before)) from = clause(before.trimEnd()); // "mode = 1: [Not from the book] …"
    added.push(text.slice(from, to).replace(/^[\s;(]+|\s+$/g, ""));
    text = join(text.slice(0, from), text.slice(to));
  }
  return {book: text, added};
}
export function bookRules(recorded: string[] = []): {rules: string[]; added: string[]} {
  const rules: string[] = [], added: string[] = []; let noExact = false, exits = false;
  for (const raw of recorded) {
    const cut = raw.indexOf("|"), tag = raw.slice(0, cut), part = splitBookText(raw.slice(cut + 1));
    added.push(...part.added);
    if (tag === "X" && part.added.length) { exits = true; noExact ||= /the book gives none/i.test(part.added.join(" ")); }
    if (part.book) rules.push(part.added.length ? `${tag}|${part.book}` : raw);
  }
  if (exits && !rules.some(r => r.startsWith("X|"))) rules.push(NO_EXIT); else if (noExact) rules.push(NO_EXACT);
  return {rules, added};
}
