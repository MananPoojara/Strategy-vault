import type { AuthorCard as Model } from "../state/store";

// UI 16 Dec 2026: the author card of the user-confirmed gurus design (home-concepts/gurus.html), on live library data.
// A portrait when the app holds one, else the name plate: the name in bold on a plain tone (never a likeness).
export const hash = (s: string) => [...s].reduce((h, c) => (h * 31 + c.charCodeAt(0)) >>> 0, 7);

// UI 21 Dec 2026 (user: "minimal, the name in bold"): no identity image, so the name is the picture: a deep tone and
// an accent rule picked by the name, the name set large and bold.
export const TONES = [["#2B2340", "#E0A458"], ["#1F3A3D", "#E9C46A"], ["#3D2C2E", "#D98E73"], ["#22313F", "#F28F3B"], ["#4A2C40", "#F0B67F"], ["#1E2A44", "#9FB4C7"]];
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
    <span className="gc-ph gc-plate" style={{ "--tint": TONES[hash(name) % TONES.length][0], "--acc": TONES[hash(name) % TONES.length][1] } as React.CSSProperties} aria-hidden="true">
      <i />
      {year ? <span className="yr">{year}</span> : null}
      <b className={size}>{head}</b>
      {rest ? <small>{rest}</small> : null}
    </span>
  );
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
