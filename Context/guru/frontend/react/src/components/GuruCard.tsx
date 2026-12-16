import type { AuthorCard as Model } from "../state/store";

// UI 16 Dec 2026: the author card of the user-confirmed gurus design (home-concepts/gurus.html), on live library data.
// A portrait when the app holds one, else the engraved name plate (a guilloche rosette seeded by the name; an original drawing).
const TINTS = ["#4A3B63", "#6A2E5E", "#2F5866", "#7B4B3A", "#3F5A3C", "#5C5F6E", "#80344A", "#2E4A72"];
const hash = (s: string) => [...s].reduce((h, c) => (h * 31 + c.charCodeAt(0)) >>> 0, 7);

function rosette(seed: number) {
  let h = seed;
  const r = () => (h = (h * 1103515245 + 12345) >>> 0) / 4294967296;
  const cx = 20 + r() * 60, cy = 10 + r() * 40, rings: { d: string; o: number }[] = [];
  for (let k = 0; k < 3; k++) {
    const R = 34 + k * 15 + r() * 8, a = 4 + r() * 6, m = 5 + Math.floor(r() * 9), ph = r() * 6.283;
    let d = "";
    for (let i = 0; i <= 360; i++) { const t = (i / 360) * 6.2832, rr = R + a * Math.sin(m * t + ph); d += (i ? "L" : "M") + (cx + rr * Math.cos(t)).toFixed(1) + " " + (cy + rr * 0.86 * Math.sin(t)).toFixed(1); }
    rings.push({ d, o: 0.13 + k * 0.05 });
  }
  return (
    <svg viewBox="0 0 100 150" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
      {rings.map((x, i) => <path key={i} d={x.d} fill="none" stroke="#fff" strokeOpacity={x.o} strokeWidth=".55" />)}
      {[...Array(14)].map((_, i) => <line key={"l" + i} x1="0" x2="100" y1={96 + i * 3.2} y2={96 + i * 3.2} stroke="#fff" strokeOpacity=".07" strokeWidth=".5" />)}
    </svg>
  );
}
function plateNames(name: string, person: boolean) {
  const clean = name.replace(/\(.*?\)/g, "").trim();
  if (!person) return { head: clean.split(/\s+/).slice(0, 3).join(" ").replace(/[,&]+$/, ""), rest: "" };
  const people = clean.split(/\s*(?:,|&| and )\s*/).filter(Boolean);
  if (!people.length) return { head: clean, rest: "" };
  const sur = (w: string) => w.split(/\s+/).filter((x) => !/^(jr\.?|sr\.?|iii|ii)$/i.test(x)).pop() || w;
  const main = people.length > 1 ? people.map(sur) : [sur(people[0])];
  const head = main.length > 2 ? main.slice(0, 2).join(" & ") : main.join(" & ");
  const rest = people.length > 1 ? (main.length > 2 ? `and ${main.length - 2} more` : "") : people[0].split(/\s+/).slice(0, -1).join(" ");
  return { head, rest };
}
export function NamePlate({ name, year, person }: { name: string; year?: number | null; person: boolean }) {
  const { head, rest } = plateNames(name, person), size = head.length > 16 ? "xs" : head.length > 10 ? "s" : "";
  return (
    <span className="gc-ph gc-plate" style={{ "--tint": TINTS[hash(name) % 8] } as React.CSSProperties} aria-hidden="true">
      {rosette(hash(name))}
      {year ? <span className="yr">{year}</span> : null}
      <b className={size}>{head}</b>
      {rest ? <small>{rest}</small> : null}
    </span>
  );
}
function Cover({ c }: { c: { title: string; src: string } }) {
  return c.src
    ? <span className="gc-cv"><img src={c.src} alt="" loading="lazy" /></span>
    : <span className="gc-cv t" style={{ background: TINTS[hash(c.title) % 8] }}>{c.title}</span>;
}

export function GuruCard({ author }: { author: Model }) {
  const pct = author.families ? Math.min(100, (100 * author.available) / author.families) : 0;
  return (
    <a href={author.href} className="gc" data-library-author={author.id} data-author-availability={author.status}
      title={author.statusText}
      aria-label={`${author.name}: ${author.entries} books, ${author.families} strategies, ${author.available} backtested`}>
      <div className="gc-top">
        {author.photo
          ? <span className="gc-ph"><img src={author.photo} alt="" loading="lazy" /></span>
          : <NamePlate name={author.name} year={author.firstYear} person={!!author.person} />}
        <div className="gc-who">
          <h3>{author.name}</h3>
          <div className="gc-era">
            {author.years || "Undated"}
            {author.person === false ? <span className="gc-tag">Research house</span> : null}
            {!author.curated ? <span className="gc-tag">Source credit · identity review</span> : null}
          </div>
          <p className="gc-d">{author.tagline || author.preview}</p>
          <button type="button" className="gc-more" onClick={(event) => {
            event.preventDefault(); event.stopPropagation(); window.VaultRuntime.openAuthor(author.id, event);
          }}>About this author</button>
        </div>
      </div>
      {author.availableContext && author.contextChanged ? (
        <p className="gc-ctx" data-backtest-context={author.id}>Results on {author.availableContext}</p>
      ) : null}
      <div className="gc-low">
        <div className="gc-covs">{(author.covers || []).map((c) => <Cover key={c.id} c={c} />)}</div>
        <div className="gc-nums">
          <span title={`${author.catalogue} catalogue titles and ${author.reading} additional indexed sources. Editions, courses and articles stay labelled; source identities remain under review.`}>
            <b data-library-entry-count={author.id}>{author.entries}</b><span>books</span>
          </span>
          <span><b>{author.families}</b><span>strategies</span></span>
          <span className="t" title="Distinct strategies with available computed results across supported instruments; original book performance is not certified">
            <b>{author.available}</b><span>backtested</span>
          </span>
        </div>
      </div>
      <div className="gc-meter" aria-hidden="true"><u style={{ width: `${pct.toFixed(1)}%` }} /></div>
      <span className="sr-only">{author.statusText}</span>
    </a>
  );
}
