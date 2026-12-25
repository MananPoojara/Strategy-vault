import { useEffect, useMemo, useRef, useState } from "react";
import "./ResearchCatalogue.css";
import { dataNeeded, NeedsSummary, VERIFY, VerifyBox } from "./CatalogueVerify";
import { getAccount } from "../services/api";
import { fmtDate } from "../services/research";
import { allBooks, authorIndex, checkGroup, doneKeys, filterBooks, inTalk, loadCatalogue, LETTERS, openKeys, pct, QUEUED, sumOf, type CatAuthor, type CatBook, type CatBucket, type CatGroup, type Catalogue } from "../services/research-catalogue";

/* Research catalogue (14 Dec 2026). Lazy-loaded at the top of the Research share tab. Categories and books are the Book Record
   catalogue's; each book's status comes from the page data and every number is recounted here (see services/research-catalogue). */

const num = (n: number) => n.toLocaleString("en-IN");
const TONE: Record<string, string> = {
  converted: "t-conv", coded_held: "t-held", rules_need_data: "t-data", read_no_rules: "t-norule", verified_no_rules: "t-verif", unreadable: "t-unread",
  rules_not_coded: "t-rem", awaiting_check: "t-chk", other_edition: "t-ed", not_reviewed: "t-todo", queued: "t-todo",
};
const PER = 50;

/* Copies the full share path (\\192.168.4.50\...) for pasting into File Explorer. The site is plain http on the LAN,
   where navigator.clipboard is missing, so it falls back to a hidden textarea and execCommand("copy"). */
async function copyText(text: string): Promise<boolean> {
  try { if (window.isSecureContext && navigator.clipboard) { await navigator.clipboard.writeText(text); return true; } } catch { /* fall back */ }
  const ta = document.createElement("textarea");
  ta.value = text; ta.setAttribute("readonly", ""); ta.style.position = "fixed"; ta.style.opacity = "0";
  document.body.appendChild(ta); ta.select();
  try { return document.execCommand("copy"); } catch { return false; } finally { ta.remove(); }
}

export function CopyPath({ path }: { path: string }) {
  const [state, setState] = useState<"" | "ok" | "fail">("");
  const copy = async () => { setState(await copyText(path) ? "ok" : "fail"); setTimeout(() => setState(""), 1600); };
  const tip = state === "ok" ? "Copied" : state === "fail" ? "Copy failed: select the path and press Ctrl+C" : "Copy share path";
  return (
    <button type="button" className={`rc-copy ${state}`} onClick={copy} title={tip} aria-label={tip}>
      {state === "ok" ? "✓" : <svg viewBox="0 0 16 16" width="13" height="13" aria-hidden="true"><rect x="5" y="5" width="9" height="9" rx="1.5" fill="none" stroke="currentColor" strokeWidth="1.4" /><path d="M11 5V3.5A1.5 1.5 0 0 0 9.5 2h-6A1.5 1.5 0 0 0 2 3.5v6A1.5 1.5 0 0 0 3.5 11H5" fill="none" stroke="currentColor" strokeWidth="1.4" /></svg>}
      <span className="rc-copy-msg" aria-live="polite">{state === "ok" ? "Copied" : state === "fail" ? "Copy failed" : ""}</span>
    </button>
  );
}

export default function ResearchCatalogue() {
  const [d, setD] = useState<Catalogue | null>(null), [err, setErr] = useState("");
  const [pick, setPick] = useState(""), [view, setView] = useState<"category" | "author">("category");
  useEffect(() => { let live = true; loadCatalogue().then(c => live && setD(c), (e: Error) => live && setErr(e.message)); return () => { live = false; }; }, []);
  if (err) return <div className="rp-problem" role="alert">The catalogue could not be loaded: {err}</div>;
  if (!d) return <p className="rp-loading">Loading the catalogue…</p>;
  const first = d.groups.find(g => g.started) ?? d.groups[0];
  const g = d.groups.find(x => x.key === pick) ?? first;
  return (
    <div className="rc" data-research-catalogue>
      <h2 className="rp-section">Research catalogue</h2>
      <p className="rp-muted rc-src">
        Categories from <a href={d.source.url} target="_blank" rel="noreferrer">{d.source.name}</a> (catalogue of {fmtDate(d.source.catalogue_generated)}):{" "}
        <b>{num(d.source.books + (d.source.ours ?? 0))}</b> books in {d.groups.length} main categories. Counted in <b>books</b>, not strategies. We finish one category at a time.
      </p>
      <div className="rc-views" role="group" aria-label="Show the books by">
        {(["category", "author"] as const).map(v => <button type="button" key={v} aria-pressed={view === v} onClick={() => setView(v)}>{v === "category" ? "Category view" : "Author view"}</button>)}
      </div>
      {view === "author" ? <AuthorView d={d} /> : <>
      <div className="rc-groups" role="list">
        {d.groups.map(x => <GroupCard key={x.key} g={x} buckets={d.buckets} on={x.key === g.key} pick={() => setPick(x.key)} />)}
      </div>
      {g.started ? <GroupDetail key={g.key} d={d} g={g} /> : <Queued g={g} first={first} />}
      <p className="rp-small rp-muted">Page data built {fmtDate(d.generated_at)}. Each book counts once, in one main category, so the {d.groups.length} numbers add up to {num(d.groups.reduce((a, x) => a + x.n, 0))}. Inside a category, a book in two subcategories shows in both.{d.source.other ? ` Not counted as books: ${num(d.source.other.article)} converted articles and ${num(d.source.other.code)} program codes.` : ""}</p>
      </>}
    </div>
  );
}

function Bar({ counts, buckets, n }: { counts: Record<string, number>; buckets: CatBucket[]; n: number }) {
  return (
    <span className="rc-bar" aria-hidden="true">
      {buckets.filter(b => counts[b.key]).map(b => <i key={b.key} className={TONE[b.key]} style={{ width: `${(100 * counts[b.key]) / n}%` }} />)}
    </span>
  );
}

function GroupCard({ g, buckets, on, pick }: { g: CatGroup; buckets: CatBucket[]; on: boolean; pick: () => void }) {
  const done = g.counts ? sumOf(g.counts, doneKeys(buckets)) : 0;
  return (
    <button type="button" role="listitem" className={`rc-card${on ? " on" : ""}${g.started ? "" : " queued"}`} aria-pressed={on} onClick={pick}>
      <span className="rc-card-name">{g.key}</span>
      <span className="rc-card-n"><b>{num(g.n)}</b> books</span>
      {g.started && g.counts ? (
        <>
          <Bar counts={g.counts} buckets={buckets} n={g.n} />
          <span className="rc-card-done"><b>{num(done)}</b> of {num(g.n)} finished ({pct(done, g.n)}%)</span>
        </>
      ) : <span className="rc-card-done rp-muted">Queued, not started</span>}
    </button>
  );
}

function Queued({ g, first }: { g: CatGroup; first: CatGroup }) {
  return (
    <div className="rp-panel rc-detail">
      <h3>{g.key} <span className="rp-muted">· {num(g.n)} books</span></h3>
      <p>Queued. This category starts after <b>{first.key}</b> is finished; its books get a status then.</p>
      <ul className="rc-subs-plain">{g.subs.map(s => <li key={s.key}>{s.key} <span className="rp-muted">{num(s.n)}</span></li>)}</ul>
    </div>
  );
}

function GroupDetail({ d, g }: { d: Catalogue; g: CatGroup }) {
  const chk = useMemo(() => checkGroup(g, d.books, d.buckets), [d, g]);
  const dlg = useRef<HTMLDialogElement>(null);
  const [q, setQ] = useState(""), [status, setStatus] = useState(""), [sub, setSub] = useState(""), [page, setPage] = useState(1);
  const rows = useMemo(() => filterBooks(chk.books, d.buckets, q, status, sub), [chk, d.buckets, q, status, sub]);
  useEffect(() => setPage(1), [q, status, sub]);
  const me = useMe();
  const talk = ([["reply", "Claude's reply"], ["vrules", "Verifier says rules are there"]] as const).map(([k, l]) => [k, l, chk.books.filter(b => inTalk(b, k)).length] as const).filter(t => t[2] || t[0] === status);
  const done = sumOf(chk.recount, doneKeys(d.buckets)), open = sumOf(chk.recount, openKeys(d.buckets));
  const pages = Math.max(1, Math.ceil(rows.length / PER)), shown = rows.slice((page - 1) * PER, page * PER);
  return (
    <div className="rp-panel rc-detail">
      <h3>{g.key}</h3>
      <button type="button" className="rc-big" onClick={() => dlg.current?.showModal()} aria-haspopup="dialog" title="What finished and remaining mean">
        <b>{num(done)}</b> of <b>{num(g.n)}</b> books finished · <b>{num(open)}</b> remaining <span className="rc-info" aria-hidden="true">i</span>
      </button>
      <Meaning ref={dlg} g={g} d={d} counts={chk.recount} done={done} open={open} />
      <Bar counts={chk.recount} buckets={d.buckets} n={g.n} />
      <div className="rc-tiles">
        {d.buckets.map(b => (
          <button type="button" key={b.key} className={`rc-tile ${TONE[b.key]}${status === b.key ? " on" : ""}`} aria-pressed={status === b.key}
            onClick={() => setStatus(status === b.key ? "" : b.key)} title={b.explain}>
            <b>{num(chk.recount[b.key] ?? 0)}</b><span>{b.label}</span><small>{b.done ? "finished" : "remaining"}</small>
          </button>
        ))}
      </div>
      <div className="rp-checks">
        <p className={`rp-check ${chk.adds ? "ok" : "bad"}`}><b aria-hidden="true">{chk.adds ? "✓" : "✗"}</b>{" "}
          Every book has exactly one status: {d.buckets.map(b => num(chk.recount[b.key] ?? 0)).join(" + ")} = {num(chk.total)}{chk.adds ? "" : ` (category has ${num(g.n)})`} books.</p>
        <p className={`rp-check ${chk.sameAsFile ? "ok" : "bad"}`}><b aria-hidden="true">{chk.sameAsFile ? "✓" : "✗"}</b>{" "}
          Recounted in the browser from the {num(chk.books.length)} book rows: {chk.sameAsFile ? "equal to the page data's counts" : "differs from the page data's counts"}.</p>
        <p className={`rp-check ${chk.subs.every(s => s.adds) ? "ok" : "bad"}`}><b aria-hidden="true">{chk.subs.every(s => s.adds) ? "✓" : "✗"}</b>{" "}
          Each of the {chk.subs.length} subcategories adds up to its number of books.</p>
      </div>
      <div className="rp-scroll">
        <table className="rp-table rc-subtable">
          <thead><tr><th>Subcategory</th><th className="n">Books</th><th className="n">Finished</th><th className="n">Converted</th><th className="n">Remaining</th><th aria-label="Progress" /></tr></thead>
          <tbody>
            {chk.subs.map(s => (
              <tr key={s.key} className={sub === s.key ? "on" : undefined}>
                <td><button type="button" className="rp-link" onClick={() => setSub(sub === s.key ? "" : s.key)}>{s.key}</button></td>
                <td className="n">{num(s.n)}</td><td className="n">{num(sumOf(s.counts, doneKeys(d.buckets)))}</td>
                <td className="n">{num(s.counts.converted ?? 0)}</td><td className="n">{num(sumOf(s.counts, openKeys(d.buckets)))}</td>
                <td className="rc-subbar"><Bar counts={s.counts} buckets={d.buckets} n={s.n} /></td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <h4 className="rc-list-h">Books</h4>
      <div className="rc-filters">
        <input type="search" placeholder="Search title, author, year or path" value={q} onChange={e => setQ(e.target.value)} aria-label="Search books" />
        <select value={status} onChange={e => setStatus(e.target.value)} aria-label="Status">
          <option value="">Every status</option><option value="done">Finished ({num(done)})</option><option value="open">Remaining ({num(open)})</option>
          {d.buckets.map(b => <option key={b.key} value={b.key}>{b.label} ({num(chk.recount[b.key] ?? 0)})</option>)}
          {talk.length > 0 && <optgroup label="Verifier and Claude">{talk.map(([k, l, n]) => <option key={k} value={k}>{l} ({num(n)})</option>)}</optgroup>}
        </select>
        <select value={sub} onChange={e => setSub(e.target.value)} aria-label="Subcategory">
          <option value="">Every subcategory</option>
          {g.subs.map(s => <option key={s.key} value={s.key}>{s.key} ({num(s.n)})</option>)}
        </select>
        <span className="rp-muted rp-small" data-rc-shown>{num(rows.length)} of {num(chk.books.length)} books</span>
      </div>
      {status === "rules_need_data" && <NeedsSummary books={chk.books} />}
      <div className="rp-scroll">
        <BookTable d={d} rows={shown} me={me} />
      </div>
      {pages > 1 && (
        <div className="rc-pages">
          <button type="button" disabled={page <= 1} onClick={() => setPage(page - 1)}>Previous</button>
          <span className="rp-small rp-muted">Page {page} of {pages}</span>
          <button type="button" disabled={page >= pages} onClick={() => setPage(page + 1)}>Next</button>
        </div>
      )}
    </div>
  );
}

/* The headline's explanation (user, 14 Dec 2026: clicking the numbers opens a popup that says what they mean). Built from the page data. */
function Meaning({ ref, g, d, counts, done, open }: { ref: React.Ref<HTMLDialogElement>; g: CatGroup; d: Catalogue; counts: Record<string, number>; done: number; open: number }) {
  const fin = d.buckets.filter(b => b.done), rem = d.buckets.filter(b => !b.done);
  const close = (e: React.MouseEvent<HTMLDialogElement>) => { if (e.target === e.currentTarget) e.currentTarget.close(); };
  const Row = ({ b }: { b: CatBucket }) => (
    <li className={TONE[b.key]}><b>{num(counts[b.key] ?? 0)}</b><div><span>{b.label}</span><p>{b.explain}</p>{!b.done && b.next && <p className="rc-next">Next: {b.next}</p>}</div></li>
  );
  return (
    <dialog ref={ref} className="rc-dialog" aria-labelledby="rc-dialog-h" onClick={close}>
      <div className="rc-dialog-in">
        <h3 id="rc-dialog-h" tabIndex={-1} autoFocus>What “{num(done)} finished · {num(open)} remaining” means</h3>
        <p>Every one of the <b>{num(g.n)}</b> books in <b>{g.key}</b> (Book Record's list{g.ours ? ` and ${num(g.ours)} added by us` : ""}) has exactly one status. Counted in books, not strategies.</p>
        <h4>Finished: {fin.map(b => num(counts[b.key] ?? 0)).join(" + ")} = {num(done)} books</h4>
        <ul className="rc-means">{fin.map(b => <Row key={b.key} b={b} />)}</ul>
        <h4>Remaining: {rem.map(b => num(counts[b.key] ?? 0)).join(" + ")} = {num(open)} books</h4>
        <ul className="rc-means">{rem.map(b => <Row key={b.key} b={b} />)}</ul>
        <h4>How a book gets its status</h4>
        <p className="rp-small">A book counts as worked on only when it is clearly the same book as our work: the same file as a book in our catalogue, a share copy of
          a catalogue book, the same file (same path or same file name) in the share audit, or the same title and author as a catalogue book. Identical copies listed
          by Book Record count too; other editions and parts do not. When it is not certain, the book stays “Not read yet”. Each book's row shows which match was used.</p>
        <p className="rp-small">The work goes category by category: this category's remaining books are finished first, then the next category starts.</p>
        <form method="dialog"><button type="submit">Close</button></form>
      </div>
    </dialog>
  );
}

function useMe() {
  const [me, setMe] = useState<{ name: string; canWrite: boolean } | null>(null);
  useEffect(() => { let live = true; getAccount().then(a => live && setMe({ name: a.user.name, canWrite: a.user.role !== "viewer" }), () => {}); return () => { live = false; }; }, []);
  return me;
}

function BookTable({ d, rows, me, showGroup = false }: { d: Catalogue; rows: CatBook[]; me: ReturnType<typeof useMe>; showGroup?: boolean }) {
  const label = (k: string) => (k === QUEUED ? "Queued" : d.buckets.find(b => b.key === k)?.label ?? k);
  return (
    <table className="rp-table rc-books">
      <thead><tr><th>Book</th><th>Status</th><th>Why</th><th>On the share</th></tr></thead>
      <tbody>
        {rows.map(b => (
          <tr key={b.id} data-book={b.id}>
            <td><b>{b.t}</b><div className="rp-small rp-muted">{b.a || "author not recorded"}{b.y ? ` · ${b.y}` : ""}{b.o ? ` · added by us (${b.o})` : ""}{showGroup ? ` · ${b.g}` : ""}</div></td>
            <td><span className={`rc-pill ${TONE[b.b]}`}>{label(b.b)}</span></td>
            <td className="rp-small">{b.b === "rules_need_data" && dataNeeded(b.n) && <div className="rc-need"><b>Data needed:</b> {dataNeeded(b.n)}</div>}{b.n || (b.b === QUEUED ? "This category has not started." : d.buckets.find(x => x.key === b.b)?.explain)}{b.e && <div className="rp-muted">Matched by: {b.e}{b.c ? ` · ${b.c} identical ${b.c === 1 ? "copy" : "copies"} on the shares` : ""}</div>}{(VERIFY.has(b.b) || b.r) && <VerifyBox id={b.id} status={b.b} me={me} reply={b.r} />}</td>
            <td className="rc-path">{b.p ? <><code title={b.p}>{b.p.replace(/^\\\\192\.168\.4\.50\\/, "")}</code><CopyPath path={b.p} /></> : <span className="rp-muted">Not in Book Record</span>}</td>
          </tr>
        ))}
        {!rows.length && <tr><td colSpan={4} className="rp-muted">No book matches these filters.</td></tr>}
      </tbody>
    </table>
  );
}

/* Author view (user, 25 Dec 2026: like Book Record): A–Z, then the authors of a letter, then one author's books. */
const LIMIT = 300;
const count = (n: number, one: string) => `${num(n)} ${n === 1 ? one : one + "s"}`;
function AuthorView({ d }: { d: Catalogue }) {
  const { authors, unnamed } = useMemo(() => authorIndex(d), [d]), me = useMe();
  const [letter, setLetter] = useState(""), [who, setWho] = useState<CatAuthor | null>(null), [q, setQ] = useState("");
  const title = useRef<HTMLHeadingElement>(null), moved = useRef(false);
  useEffect(() => { if (moved.current) title.current?.focus(); moved.current = true; }, [letter, who]);
  const words = q.toLowerCase().split(/\s+/).filter(Boolean);
  const list = authors.filter(a => (!letter || a.letter === letter) && words.every(w => a.name.toLowerCase().includes(w)));
  const total = allBooks(d).length, heading = who ? who.name : letter ? `Authors under ${letter}` : "Authors A–Z";
  return (
    <div className="rp-panel rc-detail" data-author-view>
      {(letter || who) && (
        <nav className="rc-crumbs" aria-label="Author view">
          <button type="button" className="rp-link" onClick={() => { setWho(null); setLetter(""); setQ(""); }}>Books by author</button>
          {letter && who && <><span aria-hidden="true">›</span><button type="button" className="rp-link" onClick={() => setWho(null)}>Authors under {letter}</button></>}
        </nav>
      )}
      <h3 ref={title} tabIndex={-1}>{heading} <span className="rp-muted">· {who ? count(who.books.length, "book") : letter ? count(authors.filter(a => a.letter === letter).length, "author") : `${num(authors.length)} authors and co-authors · ${num(total)} books`}</span></h3>
      {who ? <div className="rp-scroll"><BookTable d={d} rows={who.books} me={me} showGroup /></div> : <>
        <div className="rc-filters"><input type="search" placeholder={letter ? `Search the names under ${letter}` : "Search every author"} aria-label="Search authors" value={q} onChange={e => setQ(e.target.value)} /></div>
        {letter || words.length ? <>
          <div className="rc-authors">
            {list.slice(0, letter ? undefined : LIMIT).map(a => {
              const conv = a.books.filter(b => b.b === "converted").length;
              return <button type="button" key={a.key} className="rc-author" onClick={() => setWho(a)}><b>{a.name}</b><span>{count(a.books.length, "book")}{conv ? <em> · {num(conv)} converted</em> : null}</span></button>;
            })}
          </div>
          {!list.length && <p className="rp-muted">No author matches this search.</p>}
          {!letter && list.length > LIMIT && <p className="rp-small rp-muted">Showing the first {num(LIMIT)} of {num(list.length)} names. Type more to narrow it.</p>}
        </> : (
          <div className="rc-letters">
            {LETTERS.map(l => { const n = authors.filter(a => a.letter === l).length; return n ? <button type="button" key={l} onClick={() => setLetter(l)}><b>{l}</b><span>{count(n, "author")}</span></button> : null; })}
            {unnamed.length > 0 && <button type="button" onClick={() => setWho({ key: "", name: "No author recorded", letter: "", books: unnamed })}><b>?</b><span>{count(unnamed.length, "book")}, no author</span></button>}
          </div>
        )}
        <p className="rp-small rp-muted">Sorted by first name, as in {d.source.name}. A book with two authors shows under both, so the authors' numbers add up to more than {num(total)}. Spellings that differ only in dots, accents or “(ed.)” are joined.</p>
      </>}
    </div>
  );
}
