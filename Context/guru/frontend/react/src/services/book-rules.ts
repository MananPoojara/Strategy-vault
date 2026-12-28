// The rules of a strategy show only what the book says (user 24 Dec 2026). What the vault added, marked "[Not from the book]" in the
// recorded rules, is taken out here once for every screen; it stays in the parameters and under "How this is calculated".
const MARK = /\[\s*Not from the (?:book|article|source)\b/i, NO_ENTRY = "E|The book gives no entry rule.", NO_EXIT = "X|The book gives no exit rule.", NO_EXACT = "X|The book does not give an exact exit.";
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
// Our other notes: how an unclear rule was read, what the book leaves open, fill conventions, options.
const OURS = String.raw`(?:declared|unstated|adapted|book silent|labelled option|vault|coded\b|convention|reading\s*[\]:,]|lane [a-z]\d|decisions? #?\d|r4 #)`;
const LINE = new RegExp(String.raw`^(?:\[\s*|\(\s*)?${OURS}|^read\s*[:(\[]|^[^.:"]{0,40}\[convention\]\s*:`, "i"), LABEL = new RegExp(String.raw`\[\s*${OURS}[^\]]*\]`, "i"),
  // Whole notes recorded under the scale-in tag: data used, fill conventions, numbered readings, the same rule in another book (user 28 Dec 2026).
  ASIDE = /^(?:real (?:bank)?nifty\b|minute path\b|data substitution\b|(?:engine-wide )?lag\b|counted \d|staggered rounds\b|settled by\b|detail \d|not stated\b|card-specific\b|(?:two|three|four|five|six) (?:unstated|readings)\b|option\b|the run ends\b|cash earns\b|from \d{1,2} [a-z]+ \d{4}|\[(?:second|third) sources?\b|\[publication lag\b)/i,
  REF = /\s*\((?:(?:lane [A-Z]\d+|decisions? #?\d+|R4 #\d+)[^()"]*)\)/g, TAIL = /(^|[.;"”)]\s+)((?:unstated in|vault (?:reading|convention)|not coded:|coded:|declared (?:reading|convention|adaptation|implementation))[^]*)$/i;
const QUOTED = /["“”]|\(p\.? ?\d|\(pp\./, NONE = /\bno (?:exits?|sell rule)\b/i;
/** Takes our notes out of one rule text. A clause that quotes the book or names its page is never taken out with a label. */
export function splitNotes(text: string): {book: string; added: string[]} {
  const added: string[] = [], cut = (from: number, to: number) => { added.push(text.slice(from, to).trim().replace(/^[;(\s]+/, "")); text = join(text.slice(0, from), text.slice(to)); };
  for (let m = LABEL.exec(text); m; m = LABEL.exec(text)) {
    const at = m.index, end = at + m[0].length, from = clause(text.slice(0, at).trimEnd()), own = QUOTED.test(text.slice(from, at)) ? at : from, after = text.slice(end);
    if (/^\s*:/.test(after)) cut(own, text.length); // "level_mode = 1 [labelled option]: …"
    else if (/^\[\s*(?:declared|unstated)/i.test(m[0]) && /^\s*[^\s.;,)]/.test(after)) cut(at, text.length); // "[Unstated choices, 2] (1) … (2) …"
    else if (/^\[\s*declared[^\]]*:/i.test(m[0])) cut(at, end); // a full note inside the brackets
    else cut(own, end + (own < at && /^\s*[.;]/.test(after) ? after.search(/[.;]/) + 1 : 0)); // a label behind our own clause
  }
  const tail = TAIL.exec(text), from = tail ? tail.index + tail[1].length : 0; let to = text.length;
  if (tail) { // inside brackets only up to the closing one
    const open = text.slice(0, from).split("(").length - text.slice(0, from).split(")").length;
    if (open > 0) for (let i = from, depth = 1; i < text.length; i++) { if (text[i] === "(") depth++; else if (text[i] === ")" && !--depth) { to = i; break; } }
    cut(from, to);
  }
  text = text.replace(REF, x => { added.push(x.trim()); return ""; });
  return {book: text, added};
}
export function bookRules(recorded: string[] = []): {rules: string[]; added: string[]} {
  const rules: string[] = [], added: string[] = [], whole: {at: number; raw: string}[] = []; let noExact = false, exits = false;
  for (const raw of recorded) {
    const cut = raw.indexOf("|"), tag = raw.slice(0, cut), part = splitBookText(raw.slice(cut + 1));
    if (tag === "X" && part.added.length) { exits = true; noExact ||= /the book gives none/i.test(part.added.join(" ")); }
    const note = LINE.test(part.book) || tag === "A" && ASIDE.test(part.book) ? {book: "", added: [part.book]} : splitNotes(part.book);
    if (part.book && note.added.length && !/[a-z]{3}/i.test(note.book)) { whole.push({at: rules.length, raw: `${tag}|${part.book}`}); added.push(...part.added); continue; }
    added.push(...part.added, ...note.added);
    if (note.book) rules.push(part.added.length || note.added.length ? `${tag}|${note.book}` : raw);
  }
  // A line that is all ours leaves, unless it is the strategy's only entry or exit line: then it stays as recorded, or says the book has no exit.
  const has = (tag: string) => rules.some(r => r.startsWith(tag + "|"));
  const kept = whole.filter(w => /^[EX]\|/.test(w.raw) && !has(w.raw[0]) && !(w.raw[0] === "X" && NONE.test(w.raw)));
  for (const w of whole) if (!kept.includes(w)) { added.push(w.raw.slice(2)); exits ||= w.raw[0] === "X"; }
  for (const w of kept.reverse()) rules.splice(w.at, 0, w.raw);
  if (recorded.some(r => r.startsWith("E|")) && !has("E")) rules.splice(rules.findIndex(r => r.startsWith("X|")) >>> 0, 0, NO_ENTRY);
  if (exits && !has("X")) rules.push(NO_EXIT); else if (noExact) rules.push(NO_EXACT);
  return {rules, added};
}
