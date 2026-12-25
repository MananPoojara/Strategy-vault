import { useEffect, useState } from "react";
import type { CatBook, CatReply } from "../services/research-catalogue";

/* User 21 Dec 2026: a verifier can check the books we marked "Coded, result held", "Rules need data" and "Read, no proper
   rules", and the page says which data a "needs data" book is waiting for. Checks are saved through the existing notes
   API (key verify.<book id>: history and audit log on the server, researcher role needed to write). */
export const VERIFY = new Set(["coded_held", "rules_need_data", "read_no_rules", "verified_no_rules"]);

const ASK: Record<string, { q: string; agree: string; disagree: string; need?: string }> = {
  coded_held: { q: "Is the coded strategy right, and is holding its result justified?", agree: "Agree: keep it held", disagree: "Disagree" },
  rules_need_data: { q: "Does this book really need data we do not hold?", agree: "Agree: data is missing", disagree: "Disagree: we can run it",
    need: "Data that would unlock it, or where we already have it" },
  read_no_rules: { q: "Do you agree the book has no complete trading rule?", agree: "Agree: no proper rules", disagree: "Disagree: it has rules (say which pages)" },
};
ASK.verified_no_rules = ASK.read_no_rules; // agreed books stay open to a changed check
const ASK_REPLY = { q: "Do you agree with Claude's reply?", agree: "Agree", disagree: "Disagree (say why, with the page)", need: undefined };
const VERDICT = { agree: "Agreed", disagree: "Disagreed", unsure: "Not sure" } as const;
type Check = { v: keyof typeof VERDICT; note: string; need?: string; by: string; at: string };

/** The data phrase from a "needs data" note ("Still needs 1-minute spot FX bars; ..."), or "" when the note has none. */
export function dataNeeded(note: string): string {
  const m = /\b(?:still needs|needs)\s+(.+?)(?:;|\.\s|\s\(|$)/i.exec(note || "");
  return m ? m[1].trim() : "";
}
const KINDS: [string, RegExp][] = [
  ["Intraday forex (spot FX bars)", /\b(fx|forex|gbp|eur|jpy|aud|chf|pip|currenc)/i],
  ["Option chains / implied volatility", /option|implied vol|\bvix\b/i],
  ["Fundamentals, dividends, earnings, index membership", /fundamental|book-value|dividend|earning|membership|market cap|merger|announcement|insider|short interest/i],
  ["Futures contract months or tick data", /futures|contract-month|contract month|\btick/i],
  ["Intraday stock or index bars", /minute|intraday|hourly|\bhour\b/i],
  ["Market breadth, volume or sentiment series", /breadth|advance|decline|trin|put\/call|sentiment|cot\b|commitment/i],
  ["Bonds, rates, funds or economic series", /bond|treasury|yield|rate|mutual fund|\bnav\b|economic|gdp|cpi/i],
];
export function dataKind(note: string): string {
  const t = dataNeeded(note) || note || "";
  return KINDS.find(([, re]) => re.test(t))?.[0] ?? "Other data";
}

/** "What data would unlock these books": the category's needs-data books grouped by kind of data. */
export function NeedsSummary({ books }: { books: CatBook[] }) {
  const need = books.filter(b => b.b === "rules_need_data");
  if (!need.length) return null;
  const by = new Map<string, number>();
  for (const b of need) by.set(dataKind(b.n), (by.get(dataKind(b.n)) ?? 0) + 1);
  return (
    <div className="rc-needs" data-rc-needs>
      <b>Data we need for the {need.length.toLocaleString("en-IN")} books waiting on data</b>
      <ul>{[...by].sort((a, b) => b[1] - a[1]).map(([k, n]) => <li key={k}><span>{k}</span><b>{n.toLocaleString("en-IN")}</b></li>)}</ul>
      <p className="rp-muted rp-small">Grouped from each book's note; open a book's row for the exact data it names.</p>
    </div>
  );
}

const when = (iso: string) => { const d = new Date(iso); return isNaN(+d) ? "" : d.toLocaleString("en-IN", { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" }); };

export function VerifyBox({ id, status, me, reply }: { id: string; status: string; me: { name: string; canWrite: boolean } | null; reply?: CatReply }) {
  const ask = ASK[status] ?? (reply ? ASK_REPLY : undefined), key = `verify.${id}`;
  const [saved, setSaved] = useState<Check | null | undefined>(undefined);
  const [open, setOpen] = useState(false), [v, setV] = useState<Check["v"]>("agree"), [note, setNote] = useState(""), [need, setNeed] = useState("");
  const [msg, setMsg] = useState(""), [busy, setBusy] = useState(false);
  useEffect(() => {
    let live = true;
    fetch(`/api/app/notes?key=${encodeURIComponent(key)}`, { credentials: "same-origin" })
      .then(r => (r.ok ? r.text() : "")).then(t => { if (!live) return; try { setSaved(t ? JSON.parse(t) as Check : null); } catch { setSaved(null); } }, () => live && setSaved(null));
    return () => { live = false; };
  }, [key]);
  if (!ask) return null;
  const answered = !!saved && !!reply?.at && +new Date(saved.at) > +new Date(reply.at), toAnswer = !!reply?.ask && !answered;
  // an answer to a reply starts with an empty note, so the old note is not sent again as the answer (the server keeps its history)
  const start = () => { setV(saved?.v ?? "agree"); setNote(toAnswer ? "" : saved?.note ?? ""); setNeed(saved?.need ?? ""); setMsg(""); setOpen(true); };
  const save = async () => {
    if (v !== "agree" && !note.trim()) { setMsg("Say why in the note."); return; }
    const body: Check = { v, note: note.trim(), ...(ask.need && need.trim() ? { need: need.trim() } : {}), by: me?.name || "", at: new Date().toISOString() };
    setBusy(true);
    try {
      const r = await fetch(`/api/app/notes?key=${encodeURIComponent(key)}`, { method: "POST", credentials: "same-origin", headers: { "Content-Type": "text/plain" }, body: JSON.stringify(body) });
      if (r.ok) { setSaved(body); setOpen(false); setMsg(""); }
      else setMsg(r.status === 403 ? "Researcher access is needed to save a check." : `Could not save (${r.status}).`);
    } catch { setMsg("Could not save: connection lost."); } finally { setBusy(false); }
  };
  return (
    <div className="rc-verify" data-rc-verify={id}>
      {saved ? (
        <p className={`rc-vdone ${saved.v}`}>
          <b>{saved.v === "agree" ? "✓" : saved.v === "disagree" ? "✗" : "?"} {VERDICT[saved.v]}</b>
          {saved.by ? ` · ${saved.by}` : ""}{saved.at ? ` · ${when(saved.at)}` : ""}
          {saved.note ? <span className="rc-vnote">“{saved.note}”</span> : null}
          {saved.need ? <span className="rc-vnote">Data: {saved.need}</span> : null}
        </p>
      ) : saved === null ? <p className="rp-muted rp-small rc-vnone">Not verified yet</p> : null}
      {reply && saved !== undefined && (
        <div className="rc-reply" data-rc-reply>
          {reply.text ? <><b>Claude's reply</b>{reply.at ? ` · ${when(reply.at)}` : ""}<p>{reply.text}</p>{reply.ask && <small>{answered ? "The verifier has answered this reply." : "Waiting for the verifier to check again."}</small>}</>
            : <small>Claude has not replied yet.</small>}
        </div>
      )}
      {!open && me?.canWrite && saved !== undefined && <button type="button" className="rc-vbtn" onClick={start}>{toAnswer ? "Check again and answer" : saved ? "Change check" : "Verify"}</button>}
      {open && (
        <fieldset className="rc-vform">
          <legend>{ask.q}</legend>
          <div className="rc-vopts">
            {(["agree", "disagree", "unsure"] as const).map(k => (
              <label key={k}><input type="radio" name={`v-${id}`} checked={v === k} onChange={() => setV(k)} />{k === "agree" ? ask.agree : k === "disagree" ? ask.disagree : "Not sure"}</label>
            ))}
          </div>
          {ask.need && <label className="rc-vfield">{ask.need}<input value={need} onChange={e => setNeed(e.target.value)} maxLength={300} /></label>}
          <label className="rc-vfield">Note{v !== "agree" ? " (required)" : ""}<textarea value={note} onChange={e => setNote(e.target.value)} rows={2} maxLength={1500} /></label>
          <div className="rc-vact">
            <button type="button" className="rc-vsave" disabled={busy} onClick={save}>{busy ? "Saving…" : "Save check"}</button>
            <button type="button" className="rc-vcancel" onClick={() => setOpen(false)}>Cancel</button>
            {msg && <span className="rc-vmsg" role="alert">{msg}</span>}
          </div>
        </fieldset>
      )}
    </div>
  );
}
