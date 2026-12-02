import { Fragment, useCallback, useEffect, useMemo, useState, type FormEvent, type ReactNode } from "react";
import "./ResearchPortal.css";
import { VerificationView } from "./VerificationView";
import { DailyWorkSection, SnapshotModal } from "./SnapshotModal";
import {
  research, snapshotDetail, VERDICTS, NOTE_TYPES, SITE, fmtDate, fmtStamp, fmtBytes, fmtBytesBoth, csvCell, ago, dayKey, readHashParams, hashWith,
  type Card, type Employee, type Me, type Note, type NoteType, type Page, type ShareFolder, type ShareInventory, type ShareSource, type Site, type Strategy,
  type TimelineItem, type Verdict,
} from "../services/research";

/* Research page: employees enter with their name and the team PIN, then browse author → book → strategy cards,
   mark each strategy against the book and leave notes. The admin password shows every employee's card and work. */

const num = (n: number | undefined) => (n ?? 0).toLocaleString("en-IN");

function useHash() {
  const [p, setP] = useState(() => readHashParams());
  useEffect(() => {
    const sync = () => setP(readHashParams());
    addEventListener("hashchange", sync);
    return () => removeEventListener("hashchange", sync);
  }, []);
  return p;
}
const go = (patch: Record<string, string | undefined>, keep = false) => {
  location.hash = keep ? hashWith(patch) : hashWith({ v: undefined, author: undefined, book: undefined, s: undefined, emp: undefined, q: undefined, page: undefined, ...patch });
};

function useLoad<T>(load: () => Promise<T>, deps: unknown[]) {
  const [state, setState] = useState<{ data?: T; error?: string }>({});
  const [tick, setTick] = useState(0);
  useEffect(() => {
    let live = true;
    load().then(data => live && setState({ data }), (e: Error) => live && setState({ error: e.message }));
    return () => { live = false; };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [...deps, tick]);
  return { ...state, reload: useCallback(() => setTick(t => t + 1), []) };
}

export function ResearchPortal() {
  const me = useLoad(research.me, []), view = useHash().get("v");
  useEffect(() => { document.title = "Research · Strategy Vault"; }, []);
  if (me.error) return <div className="rp"><Problem error={me.error} retry={me.reload} /></div>;
  if (!me.data) return <div className="rp"><p className="rp-loading">Loading…</p></div>;
  // The verification tracker is read-only, so every signed-in user sees it without the reviewer PIN.
  if (!me.data.employee && !me.data.admin) return (
    <div className="rp">
      {view === "verify" ? <>
        <header className="rp-bar"><a className="rp-brand" href="#/research">Research</a><nav><a href={hashWith({ v: "verify" }, "#/research")} aria-current="page">Verification</a></nav>
          <span className="rp-who"><a href="#/research">Enter as a reviewer</a></span></header>
        <VerificationView />
      </> : <Gate me={me.data} done={me.reload} />}
    </div>
  );
  return <div className="rp"><Signed me={me.data} reload={me.reload} /></div>;
}

/* ---------------------------------------------------------------- entry */

function Gate({ me, done }: { me: Me; done: () => void }) {
  const [admin, setAdmin] = useState(false);
  const [name, setName] = useState(""), [pin, setPin] = useState(""), [error, setError] = useState(""), [busy, setBusy] = useState(false);
  const submit = async (e: FormEvent) => {
    e.preventDefault(); setBusy(true); setError("");
    try { if (admin) await research.admin(pin); else await research.enter(name, pin); done(); }
    catch (err) { setError((err as Error).message); setBusy(false); }
  };
  return (
    <form className="rp-gate" onSubmit={submit}>
      <h1>{admin ? "Admin" : "Who is reviewing?"}</h1>
      <p className="rp-muted">{admin ? "Enter the admin password to see every employee's work." : "Type your name and the team PIN. Your checks and notes are saved under your name."}</p>
      {!admin && <label className="rp-field"><span>Your name</span><input autoFocus value={name} onChange={e => setName(e.target.value)} placeholder="e.g. Manan" autoComplete="name" required minLength={2} maxLength={60} /></label>}
      <label className="rp-field"><span>{admin ? "Admin password" : "PIN"}</span><input autoFocus={admin} type="password" value={pin} onChange={e => setPin(e.target.value)} required autoComplete="off" /></label>
      {!me.ready && !admin && <p className="rp-problem">The PIN is not set up on the server yet.</p>}
      {error && <p className="rp-problem" role="alert">{error}</p>}
      <button className="rp-primary" type="submit" disabled={busy}>{busy ? "Checking…" : "Enter"}</button>
      <button type="button" className="rp-link" onClick={() => { setAdmin(!admin); setPin(""); setError(""); }}>{admin ? "Back to employee entry" : "I am the admin"}</button>
      <a className="rp-small" href={hashWith({ v: "verify" }, "#/research")}>Only looking? Open the verification tracker</a>
    </form>
  );
}

/* ---------------------------------------------------------------- signed in */

function Signed({ me, reload }: { me: Me; reload: () => void }) {
  const p = useHash(), v = p.get("v") || "";
  const who = me.employee?.name;
  const leave = async () => { await research.leave(); go({}); reload(); };
  let body: ReactNode;
  if (p.get("s")) body = <StrategyView key={p.get("s")} sKey={p.get("s")!} me={me} />;
  else if (v === "mine" && who) body = <WorkView person={who} title="My work" admin={false} />;
  else if (v === "team" && me.admin) body = <TeamView />;
  else if (v === "share" && me.admin) body = <ShareView />;
  else if (v === "claude") body = <ClaudeView />;
  else if (v === "verify") body = <VerificationView />;
  else if (v === "emp" && me.admin && p.get("emp")) body = <WorkView person={p.get("emp")!} title={`${p.get("emp")}'s work`} admin />;
  else if (p.get("book")) body = <BookView author={p.get("author") || ""} book={p.get("book")!} />;
  else if (p.get("author")) body = <AuthorView author={p.get("author")!} />;
  else body = <Home me={me} />;
  return (
    <>
      <header className="rp-bar">
        <a className="rp-brand" href="#/research">Research</a>
        <nav>
          <a href="#/research" aria-current={!v && !p.get("author") && !p.get("s") ? "page" : undefined}>Authors</a>
          {who && <a href={hashWith({ v: "mine" }, "#/research")} aria-current={v === "mine" ? "page" : undefined}>My work</a>}
          <a href={hashWith({ v: "verify" }, "#/research")} aria-current={v === "verify" ? "page" : undefined}>Verification</a>
          <a href={hashWith({ v: "claude" }, "#/research")} aria-current={v === "claude" ? "page" : undefined}>Claude's work</a>
          {me.admin && <a href={hashWith({ v: "team" }, "#/research")} aria-current={v === "team" || v === "emp" ? "page" : undefined}>Employees</a>}
          {me.admin && <a href={hashWith({ v: "share" }, "#/research")} aria-current={v === "share" ? "page" : undefined}>Research share</a>}
        </nav>
        <span className="rp-who">{who ? <>Hi, <b>{who}</b></> : null}{me.admin && <span className="rp-tag">Admin</span>}
          <button type="button" className="rp-link" onClick={leave}>Switch person</button></span>
      </header>
      {body}
    </>
  );
}

function Problem({ error, retry }: { error?: string; retry?: () => void }) {
  if (!error) return null;
  return <div className="rp-problem" role="alert">{error} {retry && <button type="button" onClick={retry}>Try again</button>}</div>;
}
const Crumbs = ({ items }: { items: [string, string?][] }) => (
  <nav className="rp-crumbs" aria-label="Where you are">
    {items.map(([label, href], i) => <span key={i}>{href ? <a href={href}>{label}</a> : <b>{label}</b>}</span>)}
  </nav>
);
function Bar({ c }: { c: Pick<Card, "strategies" | "verified" | "held" | "unreviewed"> }) {
  const w = (n: number) => `${(100 * n) / Math.max(1, c.strategies)}%`;
  return (
    <div className="rp-bar3" role="img" aria-label={`${c.verified} backtested, ${c.held} held, ${c.unreviewed} waiting`}>
      <i className="ok" style={{ width: w(c.verified) }} /><i className="held" style={{ width: w(c.held) }} /><i className="todo" style={{ width: w(c.unreviewed) }} />
    </div>
  );
}
const Legend = () => (
  <p className="rp-legend"><span><i className="ok" />Backtested</span><span><i className="held" />Held (reason given)</span><span><i className="todo" />Waiting for review</span></p>
);
function Pager({ page, set }: { page: Pick<Page<unknown>, "page" | "pages">; set: (n: number) => void }) {
  if (page.pages <= 1) return null;
  return (
    <nav className="rp-pager" aria-label="Pages">
      <button type="button" disabled={page.page <= 1} onClick={() => set(page.page - 1)}>Previous</button>
      <span>Page {page.page} of {page.pages}</span>
      <button type="button" disabled={page.page >= page.pages} onClick={() => set(page.page + 1)}>Next</button>
    </nav>
  );
}
const PER = 24;
function usePage(): [number, (n: number) => void] {
  const p = useHash(), n = Math.max(1, Number(p.get("page")) || 1);
  return [n, (x: number) => { go({ page: x > 1 ? String(x) : undefined }, true); scrollTo({ top: 0 }); }];
}
const SiteBadge = ({ site }: { site: Site }) => <span className={`rp-pill site-${site}`}>{SITE[site]}</span>;
const VerdictBadge = ({ v }: { v: Verdict }) => <span className={`rp-pill v-${v}`}>{v === "not_checked" ? "Not checked by team" : VERDICTS[v]}</span>;

/* ---------------------------------------------------------------- home: author cards */

function Home({ me }: { me: Me }) {
  const sum = useLoad(research.summary, []);
  const cards = useLoad(() => research.browse(), []);
  const [q, setQ] = useState(""), [page, setPage] = usePage();
  const t = sum.data?.totals;
  const list = (cards.data?.items || []).filter(c => !q || c.name.toLowerCase().includes(q.toLowerCase()));
  const pages = Math.max(1, Math.ceil(list.length / PER));
  return (
    <section>
      {t && (
        <div className="rp-stats">
          <Stat n={t.verified} label="Backtested" cls="ok" />
          <Stat n={t.held} label="Held with a reason" cls="held" />
          <Stat n={t.unreviewed} label="Waiting for review" cls="todo" />
          <Stat n={(sum.data!.team.verdicts.matches || 0) + (sum.data!.team.verdicts.mismatch || 0) + (sum.data!.team.verdicts.unclear || 0)} label="Checked by the team" cls="team" />
        </div>
      )}
      {me.employee && <p className="rp-muted">Pick an author, then a book, then a strategy. Mark whether the backtest matches the book and write a note if something is wrong.</p>}
      <div className="rp-tools">
        <input type="search" placeholder="Find an author…" value={q} onChange={e => { setQ(e.target.value); setPage(1); }} aria-label="Find an author" />
        <Legend />
      </div>
      <Problem error={cards.error || sum.error} retry={cards.reload} />
      {!cards.data ? <p className="rp-loading">Loading authors…</p> : (
        <>
          <div className="rp-grid">
            {list.slice((page - 1) * PER, page * PER).map(c => (
              <a key={c.id} className="rp-card" href={hashWith({ author: c.id }, "#/research")}>
                <h2>{c.name}</h2>
                <p className="rp-muted">{num(c.books)} {c.books === 1 ? "book" : "books"} · {num(c.strategies)} strategies</p>
                <Bar c={c} />
                <p className="rp-small">{num(c.verified)} backtested · {num(c.unreviewed)} waiting · <b>{num(c.checked)}</b> checked by team</p>
              </a>
            ))}
          </div>
          {!list.length && <p className="rp-empty">No author matches “{q}”.</p>}
          <Pager page={{ page, pages }} set={setPage} />
        </>
      )}
    </section>
  );
}
const Stat = ({ n, label, cls }: { n: number; label: string; cls: string }) => (
  <div className={`rp-stat ${cls}`}><b>{num(n)}</b><span>{label}</span></div>
);

/* ---------------------------------------------------------------- author: book cards */

function AuthorView({ author }: { author: string }) {
  const books = useLoad(() => research.browse(author), [author]);
  const name = books.data?.items[0]?.author || author;
  return (
    <section>
      <Crumbs items={[["All authors", "#/research"], [name]]} />
      <h1>{name}</h1>
      <Legend />
      <Problem error={books.error} retry={books.reload} />
      {!books.data ? <p className="rp-loading">Loading books…</p> : (
        <div className="rp-grid">
          {books.data.items.map(b => (
            <a key={b.id} className="rp-card" href={hashWith({ author, book: b.id }, "#/research")}>
              <h2>{b.name}</h2>
              <p className="rp-muted">{num(b.strategies)} strategies</p>
              <Bar c={b} />
              <p className="rp-small">{num(b.verified)} backtested · {num(b.held)} held · {num(b.unreviewed)} waiting · <b>{num(b.checked)}</b> checked</p>
            </a>
          ))}
        </div>
      )}
    </section>
  );
}

/* ---------------------------------------------------------------- book: strategy cards */

function BookView({ author, book }: { author: string; book: string }) {
  const [page, setPage] = usePage();
  const [verdict, setVerdict] = useState("");
  const list = useLoad(() => research.strategies({ author, book, verdict, page, size: PER }), [author, book, verdict, page]);
  const first = list.data?.items[0];
  return (
    <section>
      <Crumbs items={[["All authors", "#/research"], [first?.author || author, hashWith({ author }, "#/research")], [first?.book || book]]} />
      <h1>{first?.book || "Book"}</h1>
      <div className="rp-chips" role="group" aria-label="Show">
        {[["", "All"], ["not_checked", "Not checked yet"], ["matches", "Matches"], ["mismatch", "Mismatch"], ["unclear", "Unclear"]].map(([k, l]) => (
          <button key={k} type="button" aria-pressed={verdict === k} onClick={() => { setVerdict(k); setPage(1); }}>{l}</button>
        ))}
      </div>
      <Problem error={list.error} retry={list.reload} />
      {!list.data ? <p className="rp-loading">Loading strategies…</p> : (
        <>
          <div className="rp-grid">
            {list.data.items.map(s => <StrategyCard key={s.key} s={s} />)}
          </div>
          {!list.data.items.length && <p className="rp-empty">Nothing here with this filter.</p>}
          <Pager page={list.data} set={setPage} />
        </>
      )}
    </section>
  );
}
const StrategyCard = ({ s }: { s: Strategy }) => (
  <a className={`rp-card rp-s v-${s.verdict}`} href={hashWith({ s: s.key }, "#/research")}>
    <h2>{s.name}</h2>
    <p className="rp-pills"><SiteBadge site={s.site} /><VerdictBadge v={s.verdict} /></p>
    {s.site === "held" && s.reason && <p className="rp-small rp-muted">{s.reason}</p>}
    <p className="rp-small">{s.notes ? `${s.notes} ${s.notes === 1 ? "note" : "notes"}` : "No notes"}{s.verdict_by && ` · checked by ${s.verdict_by}`}</p>
  </a>
);

/* ---------------------------------------------------------------- one strategy */

function StrategyView({ sKey, me }: { sKey: string; me: Me }) {
  const d = useLoad(() => research.strategy(sKey), [sKey]);
  const [busy, setBusy] = useState(false), [error, setError] = useState("");
  if (d.error) return <Problem error={d.error} retry={d.reload} />;
  if (!d.data) return <p className="rp-loading">Loading…</p>;
  const s = d.data.strategy, v = d.data.verdict;
  const mark = async (x: Verdict) => {
    setBusy(true); setError("");
    try { await research.setVerdict(sKey, x); d.reload(); } catch (e) { setError((e as Error).message); } finally { setBusy(false); }
  };
  return (
    <section className="rp-one">
      {s && <Crumbs items={[["All authors", "#/research"], [s.author, hashWith({ author: s.author_id }, "#/research")], [s.book, hashWith({ author: s.author_id, book: s.book_id }, "#/research")], [s.name]]} />}
      <h1>{s?.name || sKey}</h1>
      {s && <p className="rp-pills"><SiteBadge site={s.site} />{s.url && <a href={s.url.replace(/^https?:\/\/[^/#]+/, "")}>Open the backtest →</a>}</p>}
      {s?.site === "held" && <p className="rp-reason"><b>Why it is held:</b> {s.reason}</p>}
      <div className="rp-cols">
        <div className="rp-panel">
          <h2>Rules from the book</h2>
          {s?.rules?.length ? <ul className="rp-rules">{s.rules.map((r, i) => <li key={i}><span>{r.kind}</span>{r.text}</li>)}</ul>
            : <p className="rp-muted">{s?.coding_notes || "No rules listed."}</p>}
        </div>
        <div className="rp-panel">
          <h2>Does the backtest match the book?</h2>
          <div className="rp-verdicts">
            {(["matches", "mismatch", "unclear"] as Verdict[]).map(x => (
              <button key={x} type="button" className={`v-${x}`} aria-pressed={v.verdict === x} disabled={busy || !me.employee} onClick={() => mark(v.verdict === x ? "not_checked" : x)}>
                {{ matches: "✓ Matches", mismatch: "✗ Mismatch", unclear: "? Unclear", not_checked: "" }[x]}
              </button>
            ))}
          </div>
          <p className="rp-small rp-muted">{v.verdict === "not_checked" ? "Nobody has checked this yet." : `${VERDICTS[v.verdict]} — ${v.author_name}, ${v.updated_at ? fmtStamp(v.updated_at) : ""}`}</p>
          {!me.employee && <p className="rp-small rp-muted">Enter with your name to mark or write notes.</p>}
          {error && <p className="rp-problem">{error}</p>}
          <h2>Notes</h2>
          {me.employee && <NoteForm sKey={sKey} done={d.reload} />}
          <Notes notes={d.data.notes} reload={d.reload} />
        </div>
      </div>
    </section>
  );
}

function NoteForm({ sKey, done }: { sKey: string; done: () => void }) {
  const [type, setType] = useState<NoteType>("question"), [body, setBody] = useState(""), [error, setError] = useState(""), [busy, setBusy] = useState(false);
  const save = async (e: FormEvent) => {
    e.preventDefault(); setBusy(true); setError("");
    try { await research.addNote({ target_type: "strategy", target_key: sKey, note_type: type, body }); setBody(""); done(); }
    catch (err) { setError((err as Error).message); } finally { setBusy(false); }
  };
  return (
    <form className="rp-noteform" onSubmit={save}>
      <div className="rp-chips" role="group" aria-label="Kind of note">
        {(Object.keys(NOTE_TYPES) as NoteType[]).map(t => <button key={t} type="button" aria-pressed={type === t} onClick={() => setType(t)}>{NOTE_TYPES[t]}</button>)}
      </div>
      <textarea value={body} onChange={e => setBody(e.target.value)} placeholder="What did you find? (time and your name are added automatically)" rows={3} required maxLength={10000} />
      {error && <p className="rp-problem">{error}</p>}
      <button className="rp-primary" type="submit" disabled={busy || !body.trim()}>Save note</button>
    </form>
  );
}

function Notes({ notes, reload }: { notes: Note[]; reload: () => void }) {
  const live = notes.filter(n => !n.deleted_at);
  if (!live.length) return <p className="rp-muted rp-small">No notes yet.</p>;
  return <ul className="rp-notes">{live.map(n => <NoteItem key={n.id} n={n} reload={reload} />)}</ul>;
}
function NoteItem({ n, reload }: { n: Note; reload: () => void }) {
  const [edit, setEdit] = useState(false), [text, setText] = useState(n.body), [error, setError] = useState("");
  const save = async () => { try { await research.editNote(n.id, { body: text }); setEdit(false); reload(); } catch (e) { setError((e as Error).message); } };
  return (
    <li className={`t-${n.note_type}`}>
      <p className="rp-meta"><span className="rp-type">{NOTE_TYPES[n.note_type]}</span> <b>{n.author_name}</b> · <time dateTime={n.created_at} title={fmtStamp(n.created_at)}>{ago(n.created_at)}</time>{n.edits > 0 && " · edited"}</p>
      {edit ? <textarea value={text} onChange={e => setText(e.target.value)} rows={3} /> : <p className="rp-body">{n.body}</p>}
      {error && <p className="rp-problem">{error}</p>}
      <p className="rp-actions">
        {n.can_edit && (edit ? <><button type="button" onClick={save}>Save</button><button type="button" onClick={() => setEdit(false)}>Cancel</button></> : <button type="button" onClick={() => setEdit(true)}>Edit</button>)}
        {n.can_delete && !edit && <Remove label="Delete" run={() => research.removeNote(n.id, "").then(reload)} />}
      </p>
    </li>
  );
}
/** Two-step delete: the first click asks, the second does it. */
function Remove({ label, run }: { label: string; run: () => Promise<unknown> }) {
  const [ask, setAsk] = useState(false);
  return ask
    ? <span className="rp-confirm">Sure? <button type="button" className="danger" onClick={() => run().catch(() => setAsk(false))}>Yes, {label.toLowerCase()}</button><button type="button" onClick={() => setAsk(false)}>No</button></span>
    : <button type="button" onClick={() => setAsk(true)}>{label}</button>;
}

/* ---------------------------------------------------------------- one person's work */

function WorkView({ person, title, admin }: { person: string; title: string; admin: boolean }) {
  const [page, setPage] = usePage();
  const list = useLoad(() => research.timeline({ person, page, size: 30 }), [person, page]);
  const days = new Map<string, TimelineItem[]>();
  for (const it of list.data?.items || []) { const k = dayKey(it.at); days.set(k, [...(days.get(k) || []), it]); }
  return (
    <section>
      {admin && <Crumbs items={[["Employees", hashWith({ v: "team" }, "#/research")], [person]]} />}
      <h1>{title}</h1>
      <PersonWork person={person} />
      <h2 className="rp-section">Timeline</h2>
      <p className="rp-muted">Every check and note, newest first.</p>
      <Problem error={list.error} retry={list.reload} />
      {!list.data ? <p className="rp-loading">Loading…</p> : !list.data.items.length ? <p className="rp-empty">Nothing yet. Open a strategy and mark it or write a note.</p> : (
        <>
          {[...days].map(([day, items]) => (
            <div key={day} className="rp-day">
              <h3>{fmtDate(items[0].at)}</h3>
              <ul className="rp-feed">
                {items.map((it, i) => (
                  <li key={i} className={`k-${it.kind}`}>
                    <time>{new Date(it.at).toLocaleTimeString("en-IN", { timeZone: "Asia/Kolkata", hour: "2-digit", minute: "2-digit", hour12: false })}</time>
                    <div>
                      {it.kind === "verdict" ? <p>Marked <b>{VERDICTS[it.detail as Verdict] || it.detail}</b></p>
                        : <p><span className="rp-type">{NOTE_TYPES[it.detail as NoteType] || it.detail}</span> {it.action === "created" ? "note" : it.action === "edited" ? "note edited" : "note removed"}{it.removed && it.action !== "deleted" && " (removed later)"}</p>}
                      {it.target_key && <p className="rp-small"><a href={hashWith({ s: it.target_key }, "#/research")}>{it.target_label}</a></p>}
                      {it.kind === "note" && it.text && <p className="rp-body">{it.text}</p>}
                      {admin && it.kind === "note" && it.action === "created" && !it.removed && it.ref && <Remove label="Delete note" run={() => research.removeNote(it.ref!, "").then(list.reload)} />}
                    </div>
                  </li>
                ))}
              </ul>
            </div>
          ))}
          <Pager page={list.data} set={setPage} />
        </>
      )}
    </section>
  );
}

/** What one person checked, as author cards with each book's strategies and their verdict. */
function PersonWork({ person }: { person: string }) {
  const w = useLoad(() => research.work(person), [person]);
  if (w.error) return <Problem error={w.error} retry={w.reload} />;
  if (!w.data) return <p className="rp-loading">Loading…</p>;
  const t = w.data.totals;
  if (!t.strategies) return null;
  return (
    <>
      <div className="rp-stats">
        <Stat n={t.strategies} label="Strategies looked at" cls="team" />
        <Stat n={t.matches} label="Matches the book" cls="ok" />
        <Stat n={t.mismatch} label="Mismatch" cls="bad" />
        <Stat n={t.unclear} label="Unclear" cls="held" />
        <Stat n={t.notes} label="Notes" cls="todo" />
      </div>
      <div className="rp-grid rp-work">
        {w.data.items.map(a => (
          <div key={a.author_id} className="rp-card">
            <h2>{a.author}</h2>
            {a.books.map(b => (
              <div key={b.book_id} className="rp-wbook">
                <p className="rp-small rp-muted">{b.book}</p>
                <ul>
                  {b.strategies.map(s => (
                    <li key={s.key}>
                      <a href={hashWith({ s: s.key }, "#/research")}>{s.name}</a>
                      {s.verdict && s.verdict !== "not_checked" ? <VerdictBadge v={s.verdict} /> : null}
                      {s.notes > 0 && <span className="rp-small rp-muted">{s.notes} {s.notes === 1 ? "note" : "notes"}{s.errors ? ` · ${s.errors} rule error` : ""}</span>}
                    </li>
                  ))}
                </ul>
              </div>
            ))}
          </div>
        ))}
      </div>
    </>
  );
}

/* ---------------------------------------------------------------- Claude's work: the platform timeline */

function ClaudeView() {
  const [page, setPage] = usePage();
  const detail = useLoad(snapshotDetail, []);
  const [open, setOpen] = useState<TimelineItem | null>(null);
  const closeSnap = useCallback(() => setOpen(null), []);
  const isSnap = (it: TimelineItem) => it.detail === "Live snapshot";
  const snapEv = (it: TimelineItem) => Object.values(detail.data?.events || {}).find(e => Date.parse(e.at) === Date.parse(it.at)) || null;
  const list = useLoad(() => research.timeline({ kind: "platform", page, size: 30 }), [page]);
  const days = new Map<string, TimelineItem[]>();
  for (const it of list.data?.items || []) { const k = dayKey(it.at); days.set(k, [...(days.get(k) || []), it]); }
  return (
    <section>
      <h1>Claude's work</h1>
      <p className="rp-muted">What Claude, Codex and the author loop built, deploy by deploy, newest first. The number is how many strategies were backtested on the site after that step.</p>
      <DailyWorkSection />
      <Problem error={list.error} retry={list.reload} />
      {!list.data ? <p className="rp-loading">Loading…</p> : (
        <>
          {[...days].map(([day, items]) => (
            <div key={day} className="rp-day">
              <h3>{fmtDate(items[0].at)}</h3>
              <ul className="rp-feed rp-claude">
                {items.map((it, i) => (
                  <li key={i} className={`w-${it.who.toLowerCase().replace(/\W+/g, "-")}`}
                    {...(isSnap(it) ? { role: "button", tabIndex: 0, style: { cursor: "pointer" }, title: "Open the detail of this snapshot",
                      onClick: () => setOpen(it), onKeyDown: (e: React.KeyboardEvent) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); setOpen(it); } } } : {})}>
                    <span className="rp-count">{it.backtested != null ? <><b>{num(it.backtested)}</b><small>backtested</small></> : null}</span>
                    <div>
                      <p className="rp-meta"><span className="rp-pill">{it.who}</span>{it.detail && it.detail !== day && <span> {it.detail}</span>}</p>
                      <p>{it.text}</p>
                      {it.proof && <p className="rp-small rp-muted">Proof: {it.proof}</p>}
                    </div>
                  </li>
                ))}
              </ul>
            </div>
          ))}
          <Pager page={list.data} set={setPage} />
        </>
      )}
      {open && <SnapshotModal ev={snapEv(open)} at={fmtStamp(open.at)} healthStarts={detail.data?.health_starts_ist} onClose={closeSnap}
        stats={snapEv(open)?.stats ?? snapStats(open)} />}
    </section>
  );
}
/** Numbers from the timeline row itself when no detail file is served: "N of M strategies backtested, H held ... (B books)". */
function snapStats(it: TimelineItem) {
  const m = /(\d+) of (\d+) strategies backtested, (\d+) held.*\((\d+) books\)/.exec(it.text || "");
  return m ? { backtested: +m[1], total: +m[2], held: +m[3], books: +m[4] } : it.backtested != null ? { backtested: it.backtested, total: 0, held: 0, books: 0 } : null;
}

/* ---------------------------------------------------------------- admin: employee cards */

function TeamView() {
  const list = useLoad(research.employees, []);
  return (
    <section>
      <h1>Employees</h1>
      <p className="rp-muted">Everyone who has entered with the PIN. Open a card to see their work and remove notes.</p>
      <Problem error={list.error} retry={list.reload} />
      {!list.data ? <p className="rp-loading">Loading…</p> : !list.data.length ? <p className="rp-empty">Nobody has entered yet.</p> : (
        <div className="rp-grid">
          {list.data.map((e: Employee) => (
            <div key={e.id} className={`rp-card rp-emp${e.removed_at ? " removed" : ""}`}>
              <a href={hashWith({ v: "emp", emp: e.name }, "#/research")}><h2>{e.name}</h2></a>
              <p className="rp-nums"><span><b>{num(e.checks)}</b> checks</span><span><b>{num(e.notes)}</b> notes</span><span><b>{num(e.mismatches)}</b> mismatches</span></p>
              <p className="rp-small rp-muted">Since {fmtDate(e.created_at)} · last seen {ago(e.last_seen_at)}</p>
              {e.removed_at ? <p className="rp-small">Removed {fmtDate(e.removed_at)}</p> : <Remove label="Remove employee" run={() => research.removeEmployee(e.id).then(list.reload)} />}
            </div>
          ))}
        </div>
      )}
    </section>
  );
}

/* ---------------------------------------------------------------- admin: what the research share holds */

const KIND_ORDER = ["author", "company", "website", "magazine", "publisher", "course", "platform", "unknown"];
const Check = ({ ok, children }: { ok: boolean; children: ReactNode }) => (
  <p className={`rp-check ${ok ? "ok" : "bad"}`}><b aria-hidden="true">{ok ? "✓" : "✗"}</b> <span className="rp-visually-hidden">{ok ? "Check passed:" : "Check failed:"}</span> {children}</p>
);
type SortKey = "name" | "kind" | "files" | "titles" | "bytes" | "opened" | "strategies" | "backtested";
const SHARE_PER = 50;

function ShareView() {
  const inv = useLoad(research.share, []);
  if (inv.error) return <section><h1>Research share</h1><Problem error={inv.error} retry={inv.reload} /></section>;
  if (!inv.data) return <p className="rp-loading">Counting…</p>;
  return <ShareBody d={inv.data} />;
}

function ShareBody({ d }: { d: ShareInventory }) {
  const L = d.listing, c = d.claude;
  const typeSum = d.types.reduce((a, t) => a + t.files, 0), typeBytes = d.types.reduce((a, t) => a + t.bytes, 0);
  const srcSum = d.sources.reduce((a, s) => a + s.files, 0), kindSum = d.kinds.reduce((a, k) => a + k.files, 0);
  const strategiesOnSources = d.sources.reduce((a, s) => a + s.strategies, 0);
  const listed = fmtDate(L.date);
  const cov = L.coverage;
  return (
    <section className="rp-share">
      <h1>Research share</h1>
      <p className="rp-muted">What <code>{L.root}</code> holds, counted file by file from the read-only listing of <b>{fmtStamp(L.date)}</b>, and what Claude has done with it so far.</p>
      <div className="rp-stats">
        <Stat n={L.files} label="Files" cls="team" />
        <div className="rp-stat team" title={`${L.bytes.toLocaleString("en-IN")} bytes`}><b>{fmtBytesBoth(L.bytes)}</b><span>Total size</span></div>
        <Stat n={L.folders} label="Folders" cls="team" />
      </div>
      <Totals c={c} />
      {cov && <p className="rp-small rp-muted" data-share-volume>
        The NAS volume at 192.168.4.50 is {fmtBytesBoth(cov.volume.size_bytes)}, {fmtBytesBoth(cov.volume.used_bytes)} used, shared with the other shares on this NAS (e.g. share); the research share is {fmtBytesBoth(L.bytes)} of it. SMB reports one size for the whole volume, so it cannot be read per share. Volume read {fmtStamp(cov.volume.as_of)}.
      </p>}
      <ShareCount />
      <div className="rp-checks">
        {cov && <Check ok={cov.listed >= cov.top_level.length - cov.unreadable.length}>Whole share covered: {cov.listed === cov.top_level.length - cov.unreadable.length ? `all ${cov.listed} top-level folders and files` : `${cov.listed} of ${cov.top_level.length} top-level entries`} are in the listing{cov.unreadable.length ? ` (${cov.unreadable.join(", ")}${cov.unreadable.includes("#recycle") ? ", the share's recycle bin," : ""} ${cov.unreadable.length > 1 ? "are" : "is"} not readable to this account)` : ""}.</Check>}
        <Check ok={typeSum === L.files && typeBytes === L.bytes}>Every file is in exactly one resource type: {d.types.length} types add up to {num(typeSum)} files and {typeBytes.toLocaleString("en-IN")} bytes (listing: {num(L.files)} files, {L.bytes.toLocaleString("en-IN")} bytes).</Check>
        <Check ok={srcSum === L.files && kindSum === L.files}>Every file has exactly one source: {num(d.sources.length)} sources in {d.kinds.length} kinds add up to {num(srcSum)} files.</Check>
        {c.strategies != null && <Check ok={strategiesOnSources + c.unmatched.strategies === c.strategies}>Strategies: {num(strategiesOnSources)} sit on a share source + {num(c.unmatched.strategies)} whose site author has no matching share name = {num(c.strategies)} on the site.</Check>}
        {d.compare && <Check ok={d.compare.base_files + d.compare.added - d.compare.removed === L.files}>
          Since the listing of {fmtDate(d.compare.base_date)} ({num(d.compare.base_files)} files): <b>{num(d.compare.added)}</b> added, <b>{num(d.compare.removed)}</b> removed, {num(d.compare.size_changed)} changed size; {num(d.compare.base_files)} + {num(d.compare.added)} − {num(d.compare.removed)} = {num(L.files)}.
        </Check>}
      </div>

      <h2 className="rp-section">Where the reading stands</h2>
      <BacktestPie strategies={c.strategies} backtested={c.backtested} variants={c.variants} variantsWithResult={c.variants_with_result} />

      {L.top_folders.length > 0 && <>
        <h2 className="rp-section">By folder</h2>
        <FolderView d={d} />
      </>}

      <h2 className="rp-section">By resource type</h2>
      <TypeBars d={d} />

      <h2 className="rp-section">By author or source</h2>
      <SourceTable d={d} />

      <h2 className="rp-section">What Claude has done</h2>
      <ClaudeDone d={d} />

      <h2 className="rp-section">How these numbers are counted</h2>
      <div className="rp-panel rp-how">
        <p><b>The listing.</b> One read-only <code>find</code> run over the whole share on {fmtStamp(L.date)} ({L.file}): every file with its size. Nothing on the share is changed. Folders: {L.folders_method}. Sizes are binary (1 GiB = 1024³ bytes, shown by Windows Explorer as GB); the share total also shows decimal TB. Hover a size for the exact bytes.</p>
        <p><b>Copies.</b> {num(L.duplicate_copies)} of the {num(L.files)} files are extra copies (same file name and size somewhere else, mostly the USB HDD backups); every count on this page includes them, so the totals match what Explorer shows. Without the copies: {num(L.unique_files)} files.</p>
        <p><b>Resource types.</b> {d.rules.types}</p>
        <table className="rp-table rp-rules-table">
          <thead><tr><th>Type</th><th>Rule</th></tr></thead>
          <tbody>{d.types.map(t => <tr key={t.id}><td>{t.label}</td><td>{t.rule}</td></tr>)}</tbody>
        </table>
        <p><b>Sources.</b></p>
        <ul>{d.rules.sources.map((r, i) => <li key={i}>{r}</li>)}</ul>
        <p><b>Claude's work.</b></p>
        <ul>{d.rules.claude.map((r, i) => <li key={i}>{r}</li>)}</ul>
        <p><b>Reconciliation.</b> The generator stops without writing the page data if the types, the sources, or the source kinds do not add up to the listing's file and byte totals, or the strategies do not add up to the site's count. The green ticks above repeat that check in your browser.</p>
        <p className="rp-small rp-muted">Listing {listed}; page data generated {fmtStamp(d.generated_at)}{c.as_of ? `; counts as of ${c.run} ${fmtStamp(c.as_of)} IST` : ""}.</p>
      </div>
    </section>
  );
}

/* Backtest possibility of every unique share resource (user 23 Nov 2026): books, papers, articles, magazines, courses and code,
   no videos and no duplicate copies. Data: data/research-backtest-pie.json, generated from lane C1's ledger by
   authors/cover-1123/pie_data.py. Inner ring = possible / not possible / still to decide; outer ring = the reason (hover for why). */
interface BtSlice { group: "possible" | "not" | "pending"; key: string; label: string; why: string; count: number; kinds: Record<string, number>; examples: string[]; items_file?: string; title_only?: number }
interface BtData { generated_at: string; total: number; ledger_rows: number; skipped: Record<string, number>; slices: BtSlice[]; method: string; ledger_entries?: number; distinct_share_paths?: number; distinct_share_files?: number; distinct_path_kinds?: Record<string, number>; release_id?: string; counts_as_of?: string; decided_total?: number; decided_basis?: Record<'coded' | 'opened' | 'unreadable' | 'title' | 'author' | 'unstated', number>; not_decided?: number; converted_split?: Record<string, number> }
const BT_GROUPS = { possible: "Rules and backtest possible", not: "Backtest not possible", pending: "Still to decide" } as const;
/* Done-so-far view (user 24 Nov 2026: "show what we have done till now, no projections, good layout"). Four factual stages, each a
   group of the ledger's reason slices; nothing here is an estimate. Data and slice lists are unchanged (pie_data.py). */
const BT_STAGES = [
  { id: "conv", label: "Converted, with a live backtest", note: "Ledger entries whose decision names a live strategy that has at least one simulated result: share items plus site catalogue books (the split is shown below). Open the strategy pages for results.", keys: ["converted"], tone: "ok" },
  { id: "coded", label: "Coded, held or not found", note: "Coded but held (no backtest result), or marked converted with no live strategy named. Not counted as converted.", keys: ["conv_held", "conv_unmapped"], tone: "held" },
  { id: "norule", label: "Decided: no testable rule", note: "No complete entry + exit found on reading so far. An audit sample found some of these codable on a closer read; a re-read is planned. Some were classified from the title, path or author without opening the file (see the line above).", keys: ["unclassified", "education", "not_trading", "vendor", "column", "idea", "discretionary", "research", "incomplete"], tone: "bad" },
  { id: "nodata", label: "Decided: needs data we do not hold", note: "Rules found (completeness not checked), but the market data they need is not in the Indian or US data sets.", keys: ["fx", "commodity", "fundamental", "cot", "tick", "other"], tone: "held" },
  { id: "open", label: "In progress", note: "Being coded, queued to run on Indian data, or still being read, per the latest lane decisions. These move into the stages above as lanes finish them.", keys: ["to_code", "india", "shallow", "unread"], tone: "todo" },
] as const;
const BT_RELABEL: Record<string, string> = { to_code: "Rules found, being coded", india: "Rules read, queued to run on Indian data", shallow: "Partly read, full read queued", unread: "Not read yet" };
type Stage = { id: string; label: string; note: string; tone: string; count: number; slices: BtSlice[] };
function BacktestPie({ strategies, backtested, variants, variantsWithResult }: { strategies?: number | null; backtested?: number | null; variants?: number | null; variantsWithResult?: number | null }) {
  const pie = useLoad<BtData>(async () => { const r = await fetch("data/research-backtest-pie.json", { cache: "no-store" }); if (!r.ok) throw new Error(`HTTP ${r.status}`); return r.json(); }, []);
  const [open, setOpen] = useState<string | null>(null);
  if (pie.error) return <Problem error={pie.error} retry={pie.reload} />;
  if (!pie.data) return <p className="rp-loading">Counting…</p>;
  const d = pie.data, total = d.total;
  const placed = new Set<string>();
  const stages: Stage[] = BT_STAGES.map(st => {
    const sl = d.slices.filter(s => (st.keys as readonly string[]).includes(s.key)).map(s => ({ ...s, label: BT_RELABEL[s.key] ?? s.label })).sort((x, y) => y.count - x.count);
    sl.forEach(s => placed.add(s.key));
    return { id: st.id, label: st.label, note: st.note, tone: st.tone, count: sl.reduce((a, s) => a + s.count, 0), slices: sl };
  });
  const rest = d.slices.filter(s => !placed.has(s.key));  // a new reason key from the generator lands in "In progress" until it is mapped
  if (rest.length) { const o = stages[stages.length - 1]; o.slices.push(...rest); o.count += rest.reduce((a, s) => a + s.count, 0); }
  const done = total - stages[stages.length - 1].count - (stages.find(s => s.id === "coded")?.slices.find(x => x.key === "conv_unmapped")?.count ?? 0);
  const decided = d.decided_total ?? done;
  const bb = d.decided_basis, exact = !!bb;
  const BASIS: [keyof NonNullable<typeof bb>, string, string][] = [
    ["coded", "coded in the vault", "converted to a strategy, or coded but held"],
    ["opened", "opened", "the note records the file was opened, read or text-scanned"],
    ["unreadable", "not readable as text", "compiled code, installer, image-only or media file"],
    ["title", "title/path only", "decided from the title, path, folder or author without opening the file"],
    ["author", "author-decision reuse", "the verdict on another title by the same author was reused"],
    ["unstated", "basis not stated", "the entry's note does not say how it was decided"],
  ];
  const skipped = Object.entries(d.skipped).map(([k, n]) => `${num(n)} ${k}`).join(", ");
  return (
    <div className="rp-panel rp-st">
      <p className="rp-st-lead"><b>{num(decided)}</b> of <b>{num(total)}</b> ledger entries are decided ({pct(decided, total)}); <b>{num(total - decided)}</b> are not decided.</p>
      {bb && <div className="rp-buckets" data-buckets>
        <p><b>Decided {num(decided)}</b> = {BASIS.map(([k, l], i) => <span key={k}>{i ? " + " : ""}{l} <b>{num(bb[k])}</b></span>)} <Check ok={BASIS.reduce((a, [k]) => a + bb[k], 0) === decided}>{BASIS.map(([k]) => num(bb[k])).join(" + ")} = {num(decided)}</Check></p>
        <p><b>Not decided {num(total - decided)}</b>: rules found and being coded, partly read, still to read, unreadable, or marked converted with no live strategy named. <Check ok={decided + (total - decided) === total}>{num(decided)} + {num(total - decided)} = {num(total)} entries</Check></p>
        <ul className="rp-small rp-muted">
          {BASIS.map(([k, l, def]) => <li key={k}><b>{l[0].toUpperCase() + l.slice(1)}</b>: {def}.</li>)}
          <li>Each decided entry is in exactly one class, first match wins in the order listed, applied to the entry’s own reviewer note.</li>
        </ul>
      </div>}
      <p className="rp-small">{d.distinct_share_paths != null && <>The entries name <b>{num(d.distinct_share_paths)}</b> distinct share paths{d.distinct_path_kinds ? <> ({num(d.distinct_path_kinds.file ?? 0)} files, {num(d.distinct_path_kinds.folder ?? 0)} folders, {num(Object.entries(d.distinct_path_kinds).filter(([k]) => k !== "file" && k !== "folder").reduce((a, [, n]) => a + n, 0))} archive members, annotated or not located)</> : null}; the rest are site catalogue entries.</>}</p>
      <div className="rp-st-bar" role="img" aria-label={stages.map(s => `${s.label} ${s.count}`).join(", ")}>
        {stages.filter(s => s.count > 0).map(s => <span key={s.id} className={`t-${s.tone}`} style={{ flexGrow: s.count }} title={`${s.label}: ${num(s.count)} (${pct(s.count, total)})`} />)}
      </div>
      <div className="rp-st-tiles">
        {stages.map(s => (
          <div key={s.id} className={`rp-st-tile t-${s.tone}`}>
            <p className="rp-st-k"><i />{s.label}</p>
            <p className="rp-st-n">{num(s.count)} <span>{pct(s.count, total)}</span></p>
            {s.id === "conv" && strategies != null && <p className="rp-small">Of these entries: {num(d.converted_split?.["share entry"] ?? 0)} share items and {num(d.converted_split?.["catalogue book"] ?? 0)} site catalogue books. Whole site catalogue (not only these entries): {num(strategies)} strategies ({num(backtested ?? 0)} backtested) and {variants != null ? num(variants) : "not counted"} variants ({variantsWithResult != null ? num(variantsWithResult) : "not counted"} with a result).</p>}
            <p className="rp-small rp-muted">{s.note}</p>
          </div>))}
      </div>
      <div className="rp-st-groups">
        {stages.filter(s => s.slices.length > 1 || s.id !== "conv").map(s => (
          <div key={s.id} className={`rp-st-group t-${s.tone}`}>
            <h3>{s.label} <span>{num(s.count)}</span></h3>
            <table className="rp-st-table"><tbody>
              {s.slices.map(sl => (
                <tr key={sl.key} className={open === sl.key ? "on" : ""} onClick={() => setOpen(sl.key)} onKeyDown={e => { if (e.key === "Enter") setOpen(sl.key); }} tabIndex={0} title={sl.why}>
                  <td>{sl.label}</td>
                  <td className="rp-st-bars"><span style={{ width: `${Math.max(2, (100 * sl.count) / Math.max(1, s.count))}%` }} /></td>
                  <td className="rp-num">{num(sl.count)}</td>
                  <td className="rp-num rp-muted">{pct(sl.count, total)}</td>
                </tr>))}
            </tbody></table>
          </div>))}
      </div>
      <p className="rp-small rp-muted" data-counts-as-of>Counts as of {d.release_id ?? "unknown release"} {fmtStamp(d.counts_as_of ?? d.generated_at)} IST. Click a row to list every resource in it. Counts are ledger entries (books, papers, articles, magazine issues, courses, code, catalogue books; no videos), not strategies and not exactly files: one book can hold many strategies. Sub-reasons come from each entry's own note; where the note gives none the entry is "unclassified". From the {num(d.ledger_rows)}-row share ledger; left out: {skipped}. Generated {fmtStamp(d.generated_at)}.</p>
      {open && (() => { const sl = d.slices.find(x => x.key === open); return sl ? <BtItems key={sl.key} slice={{ ...sl, label: BT_RELABEL[sl.key] ?? sl.label }} close={() => setOpen(null)} /> : null; })()}
    </div>
  );
}

const BT_PER = 50;
function BtItems({ slice, close }: { slice: BtSlice; close: () => void }) {
  const list = useLoad<{ items: string[][] }>(async () => {
    const r = await fetch(`data/${slice.items_file ?? `research-backtest/${slice.key}.json`}`, { cache: "no-store" });
    if (!r.ok) throw new Error(`HTTP ${r.status}`); return r.json();
  }, [slice.key]);
  const [q, setQ] = useState(""), [page, setPage] = useState(1);
  const rows = useMemo(() => {
    const all = list.data?.items ?? [], t = q.trim().toLowerCase();
    return t ? all.filter(r => r.some(c => c.toLowerCase().includes(t))) : all;
  }, [list.data, q]);
  const pages = Math.max(1, Math.ceil(rows.length / BT_PER)), p = Math.min(page, pages);
  return (
    <div className={`rp-bt-list bt-${slice.group}`} data-bt-list={slice.key}>
      <div className="rp-bt-list-h">
        <div><p className="rp-bt-k">{BT_GROUPS[slice.group]}</p><h3>{slice.label} <span className="rp-muted">· {num(slice.count)}</span></h3><p className="rp-small">{slice.why}</p></div>
        <button type="button" onClick={close}>Close</button>
      </div>
      <input type="search" placeholder="Search title, author, folder or note" value={q} onChange={e => { setQ(e.target.value); setPage(1); }} aria-label="Search this list" />
      {list.error ? <Problem error={list.error} retry={list.reload} /> : !list.data ? <p className="rp-loading">Loading the list…</p> : <>
        <p className="rp-small rp-muted">{q ? `${num(rows.length)} of ${num(list.data.items.length)} match` : `${num(rows.length)} resources, A to Z`}</p>
        <div className="rp-scroll"><table className="rp-table rp-bt-table">
          <thead><tr><th>Title</th><th>Author</th><th>Type</th><th>Where</th><th>Reviewer's note</th></tr></thead>
          <tbody>{rows.slice((p - 1) * BT_PER, p * BT_PER).map((r, i) => <tr key={i}><td>{r[0]}</td><td>{r[1]}</td><td>{r[2]}</td><td className="rp-small rp-muted">{r[3]}</td><td className="rp-small">{r[4]}</td></tr>)}</tbody>
        </table></div>
        <Pager page={{ page: p, pages }} set={setPage} />
      </>}
    </div>
  );
}

/* Research share by top-level folder (17 Nov 2026): a pie of files per folder (largest six + Other) and a table of every folder
   with its resource types, Claude's progress and its largest subfolders. Slice colours are the validated categorical slots 1-6;
   the light-theme contrast warning is relieved by the legend and the table, which carry every figure. */
const PIE_TOP = 6;
const pct = (n: number, of: number) => {
  const r = n / Math.max(1, of);
  return n > 0 && r < 0.0001 ? "<0.01%" : `${(100 * r).toLocaleString("en-IN", { maximumFractionDigits: r < 0.01 ? 2 : 1 })}%`;
};
function arc(cx: number, cy: number, r0: number, r1: number, a0: number, a1: number) {
  const pt = (r: number, a: number) => `${(cx + r * Math.sin(a)).toFixed(2)} ${(cy - r * Math.cos(a)).toFixed(2)}`;
  const big = a1 - a0 > Math.PI ? 1 : 0;
  return `M ${pt(r1, a0)} A ${r1} ${r1} 0 ${big} 1 ${pt(r1, a1)} L ${pt(r0, a1)} A ${r0} ${r0} 0 ${big} 0 ${pt(r0, a0)} Z`;
}
function FolderPie({ slices, total }: { slices: { name: string; files: number; bytes: number; cls: string }[]; total: number }) {
  const [hover, setHover] = useState<number | null>(null);
  let a = 0;
  const parts = slices.map((sl, i) => {
    const a0 = a, a1 = a + (2 * Math.PI * sl.files) / Math.max(1, total); a = a1;
    return { ...sl, i, d: sl.files >= total ? "" : arc(100, 100, 58, 96, a0, a1) };
  });
  const h = hover == null ? null : parts[hover];
  return (
    <div className="rp-pie">
      <svg viewBox="0 0 200 200" role="img" aria-label={`Files per folder: ${parts.map(p => `${p.name} ${p.files}`).join(", ")}`}>
        {parts.map(p => p.d
          ? <path key={p.name} d={p.d} className={`rp-slice ${p.cls}${hover === p.i ? " on" : ""}`} onMouseEnter={() => setHover(p.i)} onMouseLeave={() => setHover(null)}
              onFocus={() => setHover(p.i)} onBlur={() => setHover(null)} tabIndex={0}><title>{`${p.name}: ${num(p.files)} files (${pct(p.files, total)}), ${fmtBytes(p.bytes)}`}</title></path>
          : <circle key={p.name} cx={100} cy={100} r={77} className={`rp-slice ${p.cls}`} style={{ strokeWidth: 38, fill: "none" }} />)}
        <text x={100} y={94} className="rp-pie-n">{h ? num(h.files) : num(total)}</text>
        <text x={100} y={112} className="rp-pie-l">{h ? `${pct(h.files, total)} · ${h.name.length > 22 ? h.name.slice(0, 21) + "…" : h.name}` : "files"}</text>
      </svg>
      <ul className="rp-pie-legend">
        {parts.map(p => (
          <li key={p.name} className={hover === p.i ? "on" : ""} onMouseEnter={() => setHover(p.i)} onMouseLeave={() => setHover(null)}>
            <i className={p.cls} /><span>{p.name}</span><b>{num(p.files)}</b><span className="rp-muted">{pct(p.files, total)}</span><span className="rp-small rp-muted">{fmtBytes(p.bytes)}</span>
          </li>
        ))}
      </ul>
    </div>
  );
}
function FolderView({ d }: { d: ShareInventory }) {
  const L = d.listing, folders: ShareFolder[] = L.top_folders, total = L.files;
  const label = useMemo(() => new Map(d.types.map(t => [t.id, t.label])), [d.types]);
  const [open, setOpen] = useState<string | null>(null);
  const top = folders.slice(0, PIE_TOP), rest = folders.slice(PIE_TOP);
  const slices = [...top.map((f, i) => ({ name: f.name, files: f.files, bytes: f.bytes, cls: `c${i + 1}` })),
    ...(rest.length ? [{ name: `Other ${rest.length} folders`, files: rest.reduce((a, f) => a + f.files, 0), bytes: rest.reduce((a, f) => a + f.bytes, 0), cls: "c0" }] : [])];
  const sum = folders.reduce((a, f) => a + f.files, 0), bytes = folders.reduce((a, f) => a + f.bytes, 0);
  const detailed = folders.some(f => f.claude);
  return (
    <>
      <div className="rp-panel rp-folders">
        <FolderPie slices={slices} total={total} />
        <Check ok={sum === total && bytes === L.bytes}>{num(folders.length)} top-level folders add up to {num(sum)} files and {fmtBytesBoth(bytes)} (listing: {num(total)} files).</Check>
      </div>
      <div className="rp-panel rp-scroll">
        <table className="rp-table rp-folder-table">
          <thead><tr><th>Folder</th><th className="n">Files</th><th className="n">Share</th><th className="n">Size</th><th>Main resource types</th>{detailed && <><th className="n">Opened</th><th>Claude's progress</th></>}</tr></thead>
          <tbody>
            {folders.map((f, i) => {
              const c = f.claude, decided = c ? c.title + c.stated : 0;
              const types = f.types ? Object.entries(f.types).sort((a, b) => b[1] - a[1]).slice(0, 3) : [];
              const subs = f.largest_subfolders || [];
              return (
                <Fragment key={f.name}>
                  <tr>
                    <td>{i < PIE_TOP ? <i className={`rp-swatch c${i + 1}`} /> : <i className="rp-swatch c0" />}
                      {subs.length > 1 ? <button className="rp-linkbtn" aria-expanded={open === f.name} onClick={() => setOpen(open === f.name ? null : f.name)}>{f.name}</button> : f.name}
                      {f.subfolders ? <span className="rp-small rp-muted"> · {num(f.subfolders)} subfolder{f.subfolders === 1 ? "" : "s"}</span> : null}</td>
                    <td className="n">{num(f.files)}</td><td className="n">{pct(f.files, total)}</td><td className="n" title={`${f.bytes.toLocaleString("en-IN")} bytes`}>{fmtBytes(f.bytes)}</td>
                    <td className="rp-small">{types.map(([k, n]) => `${label.get(k) || k} ${num(n)}`).join(" · ") || "–"}</td>
                    {detailed && <><td className="n">{c ? num(c.opened) : "–"}</td>
                      <td>{c ? <div className="rp-bar3 rp-bar5 rp-thin" role="img" title={`Opened ${num(c.opened)} · decided from title or record ${num(decided)} · folder-level decision ${num(c.folder)} · no record yet ${num(c.none)}`}
                        aria-label={`Opened ${c.opened}, decided ${decided}, folder-level ${c.folder}, no record ${c.none}`}>
                        <i className="ok" style={{ width: pct(c.opened, f.files) }} /><i className="held" style={{ width: pct(decided, f.files) }} />
                        <i className="fold" style={{ width: pct(c.folder, f.files) }} /><i className="todo" style={{ width: pct(c.none, f.files) }} /></div> : "–"}</td></>}
                  </tr>
                  {open === f.name && subs.map(s => (
                    <tr key={f.name + "/" + s.name} className="rp-subrow">
                      <td>{s.other ? <span className="rp-muted">{s.name}</span> : s.name}</td><td className="n">{num(s.files)}</td><td className="n">{pct(s.files, f.files)} of folder</td>
                      <td className="n">{fmtBytes(s.bytes)}</td><td />{detailed && <><td /><td /></>}
                    </tr>
                  ))}
                </Fragment>
              );
            })}
          </tbody>
        </table>
        {detailed && <ul className="rp-legend rp-legend5"><li><i className="ok" />Opened (text read)</li><li><i className="held" />Decided from the title or a record</li><li><i className="fold" />Covered by a folder-level decision</li><li><i className="todo" />No record yet</li></ul>}
        <p className="rp-small rp-muted">Click a folder name to see its largest subfolders. “Share” is the folder's part of all {num(total)} files; the USB HDD folders are backup drives copied onto the share and hold most of the extra copies.</p>
      </div>
    </>
  );
}

function TypeBars({ d }: { d: ShareInventory }) {
  const max = Math.max(1, ...d.types.map(t => t.files));
  const groups = [...new Set(d.types.map(t => t.group))];
  return (
    <div className="rp-panel">
      {groups.map(g => {
        const rows = d.types.filter(t => t.group === g);
        return (
          <div key={g} className="rp-hgroup">
            <h3>{g} <span className="rp-muted">· {num(rows.reduce((a, t) => a + t.files, 0))} files</span></h3>
            <ul className="rp-hbars">
              {rows.map(t => (
                <li key={t.id} title={t.rule}>
                  <span className="rp-hlabel">{t.label}</span>
                  <span className="rp-htrack"><i style={{ width: `${(100 * t.files) / max}%` }} /></span>
                  <b>{num(t.files)}</b>
                  <span className="rp-small rp-muted" title={`${t.bytes.toLocaleString("en-IN")} bytes`}>{fmtBytes(t.bytes)}</span>
                </li>
              ))}
            </ul>
          </div>
        );
      })}
    </div>
  );
}

function topTypes(s: ShareSource, label: Map<string, string>) {
  return Object.entries(s.types).sort((a, b) => b[1] - a[1]).map(([k, n]) => `${label.get(k) || k} ${n.toLocaleString("en-IN")}`);
}

function SourceTable({ d }: { d: ShareInventory }) {
  const [q, setQ] = useState(""), [kind, setKind] = useState(""), [page, setPage] = useState(1);
  const [sort, setSort] = useState<{ key: SortKey; desc: boolean }>({ key: "files", desc: true });
  const label = useMemo(() => new Map(d.types.map(t => [t.id, t.label])), [d]);
  const kindLabel = useMemo(() => new Map(d.kinds.map(k => [k.kind, k.label])), [d]);
  const rows = useMemo(() => {
    const words = q.toLowerCase().split(/\s+/).filter(Boolean);
    const list = d.sources.filter(s => (!kind || s.kind === kind) && words.every(w => s.name.toLowerCase().includes(w) || s.aliases.some(a => a.toLowerCase().includes(w))));
    const k = sort.key, dir = sort.desc ? -1 : 1;
    return list.sort((a, b) => (k === "name" || k === "kind" ? a[k].localeCompare(b[k]) : a[k] - b[k]) * dir || a.name.localeCompare(b.name));
  }, [d, q, kind, sort]);
  const pages = Math.max(1, Math.ceil(rows.length / SHARE_PER)), at = Math.min(page, pages);
  const head = (key: SortKey, text: string, numeric = true) => (
    <th aria-sort={sort.key === key ? (sort.desc ? "descending" : "ascending") : undefined} className={numeric ? "n" : undefined}>
      <button type="button" onClick={() => { setSort({ key, desc: sort.key === key ? !sort.desc : numeric }); setPage(1); }}>{text}{sort.key === key ? (sort.desc ? " ↓" : " ↑") : ""}</button>
    </th>
  );
  const download = () => {
    const cols = ["Source", "Kind", "Files", "Bytes", "Titles", "Files opened by Claude", "Files with a Claude decision", "Strategies", "Strategies backtested", "Held", "Not reviewed", "Resource types", "Other spellings"];
    const lines = [cols, ...rows.map(s => [s.name, kindLabel.get(s.kind) || s.kind, s.files, s.bytes, s.titles, s.opened, s.decided, s.strategies, s.backtested, s.held, s.unreviewed, topTypes(s, label).join("; "), s.aliases.join("; ")])];
    const blob = new Blob(["﻿" + lines.map(r => r.map(csvCell).join(",")).join("\r\n") + "\r\n"], { type: "text/csv;charset=utf-8" });
    const a = document.createElement("a");
    a.href = URL.createObjectURL(blob); a.download = `research-share-sources-${d.listing.date.slice(0, 10)}.csv`;
    document.body.append(a); a.click(); a.remove(); setTimeout(() => URL.revokeObjectURL(a.href), 1000);
  };
  const kinds = [...d.kinds].sort((a, b) => KIND_ORDER.indexOf(a.kind) - KIND_ORDER.indexOf(b.kind));
  return (
    <>
      <div className="rp-panel">
        <table className="rp-table">
          <thead><tr><th>Kind</th><th className="n">Sources</th><th className="n">Files</th><th className="n">Titles</th><th className="n">Size</th></tr></thead>
          <tbody>
            {kinds.map(k => (
              <tr key={k.kind}><td>{k.label}</td><td className="n">{num(k.sources)}</td><td className="n">{num(k.files)}</td><td className="n">{num(k.titles)}</td><td className="n" title={`${k.bytes.toLocaleString("en-IN")} bytes`}>{fmtBytes(k.bytes)}</td></tr>
            ))}
          </tbody>
          <tfoot><tr><td>Total</td><td className="n">{num(d.sources.length)}</td><td className="n">{num(kinds.reduce((a, k) => a + k.files, 0))}</td><td className="n">{num(kinds.reduce((a, k) => a + k.titles, 0))}</td><td className="n">{fmtBytes(kinds.reduce((a, k) => a + k.bytes, 0))}</td></tr></tfoot>
        </table>
      </div>
      <div className="rp-tools">
        <input type="search" placeholder="Find an author or source…" value={q} onChange={e => { setQ(e.target.value); setPage(1); }} aria-label="Find an author or source" />
        <div className="rp-chips" role="group" aria-label="Kind of source">
          <button type="button" aria-pressed={!kind} onClick={() => { setKind(""); setPage(1); }}>All</button>
          {kinds.map(k => <button key={k.kind} type="button" aria-pressed={kind === k.kind} onClick={() => { setKind(k.kind); setPage(1); }}>{k.label.replace(/ \(.*\)$/, "")}</button>)}
        </div>
        <button type="button" onClick={download}>Download CSV ({num(rows.length)} rows)</button>
      </div>
      <div className="rp-panel rp-scroll">
        <table className="rp-table rp-sources">
          <thead><tr>{head("name", "Source", false)}{head("kind", "Kind", false)}{head("files", "Files")}{head("titles", "Titles")}{head("bytes", "Size")}<th>Resource types</th>{head("opened", "Opened")}{head("strategies", "Strategies")}{head("backtested", "Backtested")}</tr></thead>
          <tbody>
            {rows.slice((at - 1) * SHARE_PER, at * SHARE_PER).map(s => (
              <tr key={s.id}>
                <td><b>{s.name}</b>{s.aliases.length > 0 && <span className="rp-small rp-muted"> also {s.aliases.slice(0, 3).join(", ")}</span>}</td>
                <td className="rp-small">{(kindLabel.get(s.kind) || s.kind).replace(/ \(.*\)$/, "")}</td>
                <td className="n">{num(s.files)}</td><td className="n">{num(s.titles)}</td>
                <td className="n" title={`${s.bytes.toLocaleString("en-IN")} bytes`}>{fmtBytes(s.bytes)}</td>
                <td className="rp-small rp-muted">{topTypes(s, label).slice(0, 3).join(" · ")}{Object.keys(s.types).length > 3 ? " …" : ""}</td>
                <td className="n">{num(s.opened)}</td><td className="n">{s.strategies ? num(s.strategies) : "–"}</td><td className="n">{s.strategies ? num(s.backtested) : "–"}</td>
              </tr>
            ))}
          </tbody>
        </table>
        {!rows.length && <p className="rp-empty">No source matches “{q}”.</p>}
      </div>
      <p className="rp-small rp-muted">{num(rows.length)} of {num(d.sources.length)} sources · {num(rows.reduce((a, s) => a + s.files, 0))} files. “Opened” = files Claude's records say were read; “–” = no strategy on the site for this source.</p>
      <Pager page={{ page: at, pages }} set={setPage} />
    </>
  );
}

/* Why the counts move slowly (17 Nov 2026, user: explain what is happening and why it takes time). Figures come from the page data. */
function WhySlow({ d }: { d: ShareInventory }) {
  const f = d.claude.files, t = new Map(d.types.map(x => [x.id, x.files]));
  const g = (ids: string[]) => ids.reduce((a, id) => a + (t.get(id) || 0), 0);
  return (
    <details className="rp-why">
      <summary>Why these numbers grow slowly, and what is happening</summary>
      <p>The share holds <b>{num(f.total)}</b> files, but most of them are not strategy text: {num(g(["image"]))} images, {num(g(["web"]))} saved web pages, {num(g(["video", "audio"]))} video and audio files and {num(g(["data"]))} data files. Those are judged a folder at a time ({num(f.folder)} files so far) instead of being read one by one; {num(f.opened)} files with rule text have been opened and read.</p>
      <p>Each strategy then goes through the same steps before it counts as backtested:</p>
      <ol>
        <li><b>Read the rule</b> in the book or article. Many are scanned pages that first need text recognition (OCR).</li>
        <li><b>Code it</b> in the Rust engine, exactly as printed.</li>
        <li><b>Check it independently</b>: a second program, written from the book's text alone, must reproduce every single trade (0 mismatches).</li>
        <li><b>Review</b>: a separate reviewer compares the code with the book, counts any detail the book leaves out, and holds the strategy if more than four are missing or the book gives no entry or exit.</li>
        <li><b>Release</b>: the whole site (every stored result) is recomputed and compared value by value with the live site; a release goes live only if no existing result changed or disappeared. One build and refresh takes about 45 minutes, and builds run one at a time so the PC does not run out of memory.</li>
      </ol>
      <p>Strategies grow faster than backtested ones because many books describe a rule without everything needed to trade it (no exit, “use your judgement”, parameters left unstated). Those are held with the reason written down rather than guessed. The work runs continuously, so these numbers keep rising.</p>
    </details>
  );
}

const counted = (n: number | undefined) => (n == null ? "not counted" : num(n));
/* Q534 (2 Dec 2026): the two totals, always both, with the user's definitions; "Counts as of" comes from the release metadata in the page data (run id + as_of), never typed. */
function Totals({ c }: { c: { strategies?: number; backtested?: number; variants?: number; variants_with_result?: number; as_of?: string; run?: string } }) {
  if (c.strategies == null) return null;
  return (
    <div className="rp-totals" data-totals>
      <div className="rp-stat held"><b>{num(c.strategies)}</b><span>Strategies</span><small>{counted(c.backtested)} backtested. Distinct trading methods from the books. Backtested = at least one simulated result on the live site (published result).</small></div>
      <div className="rp-stat ok"><b>{c.variants != null ? num(c.variants) : "not counted"}</b><span>Variants</span><small>{counted(c.variants_with_result)} with a result. Every coded setting/version of those strategies. With a result = at least one simulated result on the live site (published result).</small></div>
      {c.as_of && <p className="rp-small rp-muted" data-counts-as-of>Counts as of {c.run} {fmtStamp(c.as_of)} IST</p>}
    </div>
  );
}
/* Q534 scope add (2 Dec 2026): research-share resource count, generated by authors/audit-1201/share-count (make_page_data.py -> data/research-share-count.json);
   every number is copied from that file, the buckets are re-added here. One definition line each. */
interface ShareCountData { release: string; results_as_of: string; share_inventory_generated: string; resources_total: number; by_type: [string, number][]; convertible_total: number; by_status: [string, number][];
  bridge: [string, number][]; bridge_result: number; authors: { resources_with_named_author: number; resources_without: number; distinct_author_names: number }; unnamed_by_source: [string, number][]; files: number }
const TYPE_DEF: Record<string, string> = { "Book": "a book (a title folder or file; chapters count with it)", "Article": "a magazine article (Stocks & Commodities and other)", "Code file": "a code file or package (EasyLanguage, MetaStock, AmiBroker, other)",
  "Other convertible document": "a course, handout or manual that could hold a rule", "Non-convertible": "an item that cannot hold a rule (installers, media, fonts, data files)" };
const STATUS_DEF: Record<string, string> = { "Converted, with a live backtest": "names a live strategy with a published result", "Coded, held (no backtest result)": "coded, but held with a reason, so no result",
  "In progress": "being coded or partly live", "Remaining to convert (complete rules, not yet coded)": "complete rules found, not yet coded", "Not convertible: no testable rule": "read or judged, no complete entry and exit",
  "Needs data we do not hold": "rules found, the market data is not held", "Not yet read": "no reading decision yet", "Unresolved: recorded as converted, no live strategy named": "marked converted, but no live strategy is named" };
function ShareCount() {
  const q = useLoad<ShareCountData>(async () => { const r = await fetch("data/research-share-count.json", { cache: "no-store" }); if (!r.ok) throw new Error(`HTTP ${r.status}`); return r.json(); }, []);
  if (q.error) return <Problem error={q.error} retry={q.reload} />;
  if (!q.data) return <p className="rp-loading">Counting…</p>;
  const d = q.data, sum = (r: [string, number][]) => r.reduce((a, [, n]) => a + n, 0);
  return (
    <div className="rp-panel rp-sharecount" data-share-count>
      <h2 className="rp-section">Resources on the research share</h2>
      <p className="rp-big"><b>{num(d.resources_total)}</b> resources (one resource = one book, article, code file or course; video files excluded; the {num(d.files)} files of the share reduce to these).</p>
      <h3>By type</h3>
      <table className="rp-table"><tbody>{d.by_type.map(([t, n]) => <tr key={t}><td>{t}</td><td className="n"><b>{num(n)}</b></td><td className="rp-muted">{TYPE_DEF[t]}</td></tr>)}</tbody></table>
      <Check ok={sum(d.by_type) === d.resources_total}>{d.by_type.map(([, n]) => num(n)).join(" + ")} = {num(d.resources_total)}</Check>
      <h3>By status ({num(d.convertible_total)} convertible resources, one status each)</h3>
      <table className="rp-table"><tbody>{d.by_status.map(([t, n]) => <tr key={t}><td>{t}</td><td className="n"><b>{num(n)}</b></td><td className="rp-muted">{STATUS_DEF[t]}</td></tr>)}</tbody></table>
      <Check ok={sum(d.by_status) === d.convertible_total}>{d.by_status.map(([, n]) => num(n)).join(" + ")} = {num(d.convertible_total)} (+ {num(d.resources_total - d.convertible_total)} non-convertible = {num(d.resources_total)})</Check>
      <h3>From the research panel’s converted tile to the share count</h3>
      <table className="rp-table"><tbody>{d.bridge.map(([t, n]) => <tr key={t}><td>{t}</td><td className="n"><b>{n > 0 && d.bridge[0][1] !== n ? "+" : ""}{num(n)}</b></td></tr>)}
        <tr><td><b>= share resources converted, with a live backtest</b></td><td className="n"><b>{num(d.bridge_result)}</b></td></tr></tbody></table>
      <Check ok={sum(d.bridge) === d.bridge_result}>{d.bridge.map(([, n]) => num(n)).join(" ")} = {num(d.bridge_result)}</Check>
      <h3>Authors</h3>
      <p><b>{num(d.authors.distinct_author_names)}</b> distinct author names (names as written in the article byline, the ledger author field or the “Name - Title” path, case and punctuation ignored, Jr./PhD dropped; not a count of people: spelling variants and non-person names remain). <b>{num(d.authors.resources_with_named_author)}</b> resources have a named author and <b>{num(d.authors.resources_without)}</b> have none <Check ok={d.authors.resources_with_named_author + d.authors.resources_without === d.resources_total}>{num(d.authors.resources_with_named_author)} + {num(d.authors.resources_without)} = {num(d.resources_total)}</Check></p>
      <details><summary>Resources without a named author, by source ({num(d.unnamed_by_source.length)} sources)</summary>
        <table className="rp-table"><tbody>{d.unnamed_by_source.slice(0, 30).map(([s, n]) => <tr key={s}><td>{s}</td><td className="n">{num(n)}</td></tr>)}</tbody></table>
        <p className="rp-small rp-muted">The 30 largest of {num(d.unnamed_by_source.length)} sources, {num(d.unnamed_by_source.slice(0, 30).reduce((a, [, n]) => a + n, 0))} of the {num(d.authors.resources_without)}; the full list adds up to {num(sum(d.unnamed_by_source))}.</p></details>
      <p className="rp-small rp-muted" data-counts-as-of>Counts as of {d.release} {fmtStamp(d.results_as_of)} IST (share listing {fmtStamp(d.share_inventory_generated)} IST).</p>
    </div>
  );
}
function ClaudeDone({ d }: { d: ShareInventory }) {
  const c = d.claude, f = c.files;
  return (
    <>
      <div className="rp-panel">
        <p className="rp-big"><b>{counted(c.strategies)}</b> strategies ({counted(c.backtested)} backtested) and <b>{counted(c.variants)}</b> variants ({counted(c.variants_with_result)} with a result).</p>
        <WhySlow d={d} />
        {c.strategies != null && (
          <>
            <h3>Strategies on the site</h3>
            <p>{num(c.strategies)} strategies (distinct trading methods from the books) and {counted(c.variants)} variants (every coded setting/version, {counted(c.variants_with_result)} with a result). Of the strategies: <b>{num(c.backtested)}</b> backtested, <b>{num(c.held)}</b> held with a reason, <b>{num(c.unreviewed)}</b> not reviewed yet (counts as of {c.run} {fmtStamp(c.as_of!)} IST).</p>
            {c.reasons && <ul className="rp-reasons">{c.reasons.map(r => <li key={r.reason}><span>{r.reason}</span><b>{num(r.count)}</b></li>)}</ul>}
            {c.unmatched.strategies > 0 && <p className="rp-small rp-muted">{num(c.unmatched.strategies)} strategies ({num(c.unmatched.backtested)} backtested) belong to {num(c.unmatched.authors.length)} site authors whose name is not a source name in the share (for example company packs or book co-authors filed under another name): {c.unmatched.authors.slice(0, 12).join(", ")}{c.unmatched.authors.length > 12 ? "…" : ""}. They are counted in the totals, not on a source row.</p>}
          </>
        )}
      </div>
      <div className="rp-panel rp-scroll">
        <h3>By batch of work</h3>
        <table className="rp-table">
          <thead><tr><th>Batch</th><th>Last record</th><th className="n">Records</th><th className="n">Files named</th><th className="n">Opened</th><th className="n">From title</th><th className="n">In folder decisions</th><th className="n">Paths not in today's listing</th></tr></thead>
          <tbody>
            {c.batches.map(b => (
              <tr key={b.id} title={b.record_files.join("\n")}>
                <td>{b.label}</td><td>{b.date ? fmtDate(b.date) : "not counted"}</td><td className="n">{num(b.records)}</td><td className="n">{num(b.files)}</td>
                <td className="n">{num(b.opened)}</td><td className="n">{num(b.title)}</td><td className="n">{num(b.folder_files)}</td><td className="n">{num(b.paths_not_found)}</td>
              </tr>
            ))}
            {c.ocr.map(o => (
              <tr key={o.file}><td>OCR of scanned rule pages ({o.file.split("/").pop()})</td><td>{fmtDate(o.date)}</td><td className="n">{num(o.methods)}</td><td className="n" colSpan={5}>records name methods and pages, not files: files not counted</td></tr>
            ))}
          </tbody>
        </table>
        <p className="rp-small rp-muted">A file can appear in more than one batch, so the batch rows do not add up to the file total above; the total counts each file once, with its strongest evidence.</p>
      </div>
    </>
  );
}
