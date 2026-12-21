import type { AuthorCard as Model } from "../state/store";

// UI 16 Dec 2026: the author card of the user-confirmed gurus design (home-concepts/gurus.html), on live library data.
// A portrait when the app holds one, else a seeded art poster (see poster(); an original drawing, never a likeness).
const hash = (s: string) => [...s].reduce((h, c) => (h * 31 + c.charCodeAt(0)) >>> 0, 7);

// UI 21 Dec 2026 (user: "make it look artistic"): no-photo cards get a seeded art poster: a striped sun, a colour
// band and a faint candlestick run, with paper grain. Abstract by design: it never stands in for a person's likeness.
const PALETTES = [
  ["#2B2340", "#E0A458", "#C8553D", "#F2E8CF"], ["#1F3A3D", "#E9C46A", "#2A9D8F", "#F4F1DE"],
  ["#3D2C2E", "#D98E73", "#7A9E7E", "#F3E9DC"], ["#22313F", "#F28F3B", "#588B8B", "#FFE8C2"],
  ["#4A2C40", "#F0B67F", "#B0413E", "#FAF3E3"], ["#1E2A44", "#9FB4C7", "#E76F51", "#F1FAEE"],
];
function poster(seed: number) {
  let h = seed;  // murmur3 finaliser per draw: neighbouring names must not give neighbouring posters
  const r = () => { h = (h + 0x9e3779b9) >>> 0; let z = h; z = Math.imul(z ^ (z >>> 16), 0x85ebca6b); z = Math.imul(z ^ (z >>> 13), 0xc2b2ae35); return ((z ^ (z >>> 16)) >>> 0) / 4294967296; };
  const [bg, sun, band, ink] = PALETTES[Math.floor(r() * PALETTES.length)], id = "pp" + seed.toString(36);
  const cx = 12 + r() * 76, cy = 16 + r() * 62, R = 16 + r() * 22, by = 40 + r() * 50, bh = 9 + r() * 9, tilt = -12 + r() * 24;
  let y = 84 + r() * 10;
  const candles = [...Array(11)].map((_, i) => {
    const o = y, c = y + (r() - 0.55) * 9, hi = Math.min(o, c) - 1 - r() * 3, lo = Math.max(o, c) + 1 + r() * 3; y = c;
    return { x: 7 + i * 8.6, o, c, hi, lo };
  });
  return (
    <svg viewBox="0 0 100 150" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
      <defs>
        <clipPath id={id + "c"}><circle cx={cx} cy={cy} r={R} /></clipPath>
        <linearGradient id={id + "g"} x1="0" y1="0" x2="0" y2="1"><stop offset=".5" stopColor={bg} stopOpacity="0" /><stop offset="1" stopColor={bg} stopOpacity=".92" /></linearGradient>
        <filter id={id + "n"}><feTurbulence type="fractalNoise" baseFrequency=".85" numOctaves="2" seed={seed % 97} /><feColorMatrix values="0 0 0 0 1  0 0 0 0 1  0 0 0 0 1  0 0 0 .09 0" /></filter>
      </defs>
      <rect width="100" height="150" fill={bg} />
      <circle cx={cx} cy={cy} r={R} fill={sun} />
      <g clipPath={`url(#${id}c)`}>{[...Array(7)].map((_, i) => <rect key={i} x="0" y={cy - R + i * (R / 3.5) + R / 7} width="100" height={R / 14} fill={bg} opacity=".35" />)}</g>
      <rect x="-20" y={by} width="140" height={bh} fill={band} opacity=".9" transform={`rotate(${tilt} 50 ${by})`} />
      <circle cx={100 - cx * 0.6} cy={by + 26} r={6 + r() * 6} fill="none" stroke={ink} strokeOpacity=".45" strokeWidth=".8" />
      {candles.map((k, i) => (
        <g key={i} stroke={ink} strokeOpacity=".5" fill={k.c < k.o ? ink : "none"} fillOpacity=".5" strokeWidth=".7">
          <line x1={k.x} x2={k.x} y1={k.hi} y2={k.lo} />
          <rect x={k.x - 2} y={Math.min(k.o, k.c)} width="4" height={Math.max(0.8, Math.abs(k.c - k.o))} />
        </g>
      ))}
      <rect width="100" height="150" fill={`url(#${id}g)`} />
      <rect width="100" height="150" filter={`url(#${id}n)`} />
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
    <span className="gc-ph gc-plate" aria-hidden="true">
      {poster(hash(name))}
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
