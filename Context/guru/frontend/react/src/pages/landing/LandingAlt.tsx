import { useEffect, useMemo, useRef, useState, useSyncExternalStore } from "react";
import { vaultStore } from "../../state/store";
import type { LandingModel } from "../../state/store";
import { Proof, useProof } from "./LandingPage";
import "../design-palette.css";
import "./landing-alt.css";

/* 22 Dec 2026 (user: "I don't like the hero section ... give me whole new landing pages"). Three complete pages on the real
   library: covers, portraits, per-book and per-guru strategy counts and the headline numbers. Nothing here is invented.
   /?home=wall (search-first cover wall) · ledger (numbers-first ticker) · portraits (people-first mosaic). */
type Which = "wall" | "ledger" | "portraits";
const Arrow = () => <svg className="la-arrow" viewBox="0 0 24 24" aria-hidden="true"><path d="M4 12h15m-6-6 6 6-6 6" /></svg>;
const short = (n: string) => n.replace(/\s*\(.*\)/, "").split(/ & |,/)[0];
const still = () => typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;
const fmt = (n: number) => n.toLocaleString("en-US");
const NAMES: Record<Which, string> = { wall: "Cover wall", ledger: "Ledger", portraits: "Portraits" };

/* Headline words rise out of a mask: on load (h1) or when scrolled into view (rv). */
function Split({ text, rv }: { text: string; rv?: boolean }) {
  return <>{text.split(" ").flatMap((w, i) => [i ? " " : null, <span className="la-wm" key={i}><span className={`la-w${rv ? " rv" : ""}`} style={{ "--i": i } as React.CSSProperties}>{w}</span></span>])}</>;
}

/* The big number rolls in digit by digit, like an odometer. */
function Odo({ value }: { value?: number }) {
  const [go, setGo] = useState(false);
  useEffect(() => { if (value === undefined) return; const t = setTimeout(() => setGo(true), 300); return () => clearTimeout(t); }, [value]);
  let k = 0;
  return (
    <span className={`la-od-wrap${go || still() ? " rolled" : ""}`} aria-hidden="true">
      {[...(value === undefined ? "0,000" : fmt(value))].map((ch, i) => /\d/.test(ch)
        ? <span className="la-od" key={i} style={{ "--d": +ch, "--k": k++ } as React.CSSProperties}><span className="la-od-col">{[0, 1, 2, 3, 4, 5, 6, 7, 8, 9].map((n) => <span key={n}>{n}</span>)}</span></span>
        : <span className="la-od-sep" key={i}>{ch}</span>)}
    </span>
  );
}

/* Interaction layer, shared by the three pages: cursor spotlight + parallax variables, scroll-in reveals, 3D tilt with glare
   on portraits, covers and cards, magnetic buttons. Everything is skipped under prefers-reduced-motion. */
const RV = ".la-head h2,.la-end h2,.wl-faces a,.lg-board li,.la-promise>*,.la-end .la-ctas,.la-end .la-ring,.pt-books a,.lp-proof dl>div,.lg-sub>div,.la-head>a";
const TILT = ".pt-tile,.pt-books a,.wl-faces a";
function useFx(root: React.RefObject<HTMLDivElement | null>) {
  useEffect(() => {
    const el = root.current;
    if (!el) return;
    const calm = still();
    const io = new IntersectionObserver((es) => es.forEach((e) => { if (e.isIntersecting) { e.target.classList.add("in"); io.unobserve(e.target); } }), { rootMargin: "0px 0px -8% 0px" });
    const mark = () => el.querySelectorAll<HTMLElement>(RV).forEach((n) => {
      if (n.dataset.rv) return;
      n.dataset.rv = "1";
      n.style.setProperty("--s", String(n.parentElement ? [...n.parentElement.children].indexOf(n) % 8 : 0));
      if (calm) n.classList.add("in"); else io.observe(n);
    });
    mark();
    const mo = new MutationObserver(mark);
    mo.observe(el, { childList: true, subtree: true });
    if (calm) return () => { io.disconnect(); mo.disconnect(); };
    let raf = 0, px = innerWidth / 2, py = innerHeight * 0.3;
    const apply = () => {
      raf = 0;
      el.style.setProperty("--mx", px + "px"); el.style.setProperty("--my", py + "px");
      el.style.setProperty("--nx", (px / innerWidth - 0.5).toFixed(3)); el.style.setProperty("--ny", (py / innerHeight - 0.5).toFixed(3));
      el.style.setProperty("--sy", Math.min(1, scrollY / innerHeight).toFixed(3));
    };
    const sched = () => { if (!raf) raf = requestAnimationFrame(apply); };
    const move = (e: PointerEvent) => {
      px = e.clientX; py = e.clientY; sched();
      const t = (e.target as Element).closest<HTMLElement>(TILT);
      if (t) {
        const r = t.getBoundingClientRect(), x = (e.clientX - r.left) / r.width, y = (e.clientY - r.top) / r.height;
        t.style.setProperty("--rx", ((0.5 - y) * 12).toFixed(2) + "deg"); t.style.setProperty("--ry", ((x - 0.5) * 14).toFixed(2) + "deg");
        t.style.setProperty("--gx", (x * 100).toFixed(0) + "%"); t.style.setProperty("--gy", (y * 100).toFixed(0) + "%");
      }
      const m = (e.target as Element).closest<HTMLElement>(".la-btn,.la-search button");
      if (m) { const r = m.getBoundingClientRect(); m.style.setProperty("--tx", ((e.clientX - r.left - r.width / 2) * 0.22).toFixed(1) + "px"); m.style.setProperty("--ty", ((e.clientY - r.top - r.height / 2) * 0.32).toFixed(1) + "px"); }
    };
    const out = (e: PointerEvent) => {
      const t = (e.target as Element).closest<HTMLElement>(TILT + ",.la-btn,.la-search button");
      if (t && !t.contains(e.relatedTarget as Node)) ["--rx", "--ry", "--tx", "--ty"].forEach((k) => t.style.removeProperty(k));
    };
    addEventListener("pointermove", move, { passive: true }); addEventListener("pointerout", out); addEventListener("scroll", sched, { passive: true });
    apply();
    return () => { removeEventListener("pointermove", move); removeEventListener("pointerout", out); removeEventListener("scroll", sched); cancelAnimationFrame(raf); io.disconnect(); mo.disconnect(); };
  }, [root]);
}

function Search({ model }: { model: LandingModel | null }) {
  const [q, setQ] = useState(""), [n, setN] = useState(0);
  const terms = useMemo(() => [...(model?.faces.map((f) => short(f.name)) ?? []), ...(model?.covers.slice(0, 8).map((b) => b.title.replace(/\s*\(.*\)/, "")) ?? [])], [model]);
  useEffect(() => { if (still() || terms.length < 2) return; const t = setInterval(() => setN((v) => v + 1), 2600); return () => clearInterval(t); }, [terms]);
  const go = (term: string) => { location.hash = term.trim() ? `#/gurus?library_q=${encodeURIComponent(term.trim())}` : "#/gurus"; };
  return (
    <div className="la-search">
      <form role="search" onSubmit={(e) => { e.preventDefault(); go(q); }}>
        <input value={q} onChange={(e) => setQ(e.target.value)} placeholder={terms.length ? `Try “${terms[n % terms.length]}”` : "Search a book, an author or a strategy"} aria-label="Search the library" />
        <button type="submit">Search <Arrow /></button>
      </form>
      <p className="la-try">Try <span>{model?.faces.slice(0, 5).map((f) => <a key={f.id} href={f.href}>{short(f.name)}</a>)}</span></p>
    </div>
  );
}

function Closing({ model }: { model: LandingModel | null }) {
  return (
    <>
      <section className="la-promise">
        <p>We read the book. We write the rule down. <em>If it is vague, we say so and leave it out.</em> Then we run it on the markets you trade.</p>
        <div className="la-markets"><span>Nifty 50</span><span>Bank Nifty</span><span>Nifty Midcap 100</span><span>Nifty 50 stocks</span><span>SPY</span><span>QQQ</span><span>S&amp;P 500 stocks</span><span>IWM</span><span>Dow</span></div>
        <small>Results are simulated on today's data. Where a strategy reproduces the figures printed in its book, its page says so, and where it does not, that is said too.</small>
      </section>
      <section className="la-end">
        <div className="la-ring">{model?.faces.slice(0, 7).map((f) => <img key={f.id} src={f.photo} alt={f.name} loading="lazy" />)}</div>
        <h2 aria-label="Your next idea is already on the shelf."><span aria-hidden="true"><Split rv text="Your next idea is already on the shelf." /></span></h2>
        <div className="la-ctas"><a className="la-btn p" href="#/gurus">Meet the gurus <Arrow /></a><a className="la-btn s" href="#/strategies">Browse strategies</a></div>
      </section>
      <footer className="la-foot"><span>Strategy Vault, a research library for Indian and US markets.</span><span>{model?.asOf ? `Counts as of ${model.asOf}. ` : ""}Covers and author photos from the research library.</span></footer>
    </>
  );
}

/* 1 · Cover wall: the library is the hero. */
function Wall({ model }: { model: LandingModel | null }) {
  const covers = model?.covers ?? [];
  return (
    <>
      <section className="wl-hero" aria-labelledby="la-h1">
        <div className="wl-wall" aria-hidden="true"><div className="wl-plane">{[0, 1, 2, 3, 4, 5].map((c) => { const col = covers.filter((_, i) => i % 6 === c); return <div className="wl-col" key={c} style={{ "--c": c } as React.CSSProperties}>{[...col, ...col].map((b, i) => <img key={`${b.id}-${i}`} src={b.cover} alt="" loading="lazy" />)}</div>; })}</div></div>
        <div className="wl-copy">
          <p className="la-kicker">The research library for Indian and US markets</p>
          <h1 id="la-h1" aria-label="Every rule in the trading classics, put to the test."><span aria-hidden="true"><Split text="Every rule in the trading classics, put to the test." /></span></h1>
          <Search model={model} />
        </div>
      </section>
      <Proof asOf={model?.asOf} />
      <section className="wl-gurus" aria-labelledby="wl-g">
        <div className="la-head"><h2 id="wl-g" aria-label="Start with a guru"><span aria-hidden="true"><Split rv text="Start with a guru" /></span></h2><a href="#/gurus">All gurus <Arrow /></a></div>
        <div className="wl-faces">{model?.faces.map((f) => <a key={f.id} href={f.href}><img src={f.photo} alt="" loading="lazy" /><b>{short(f.name)}</b><span>{fmt(f.strategies)} strategies</span></a>)}</div>
      </section>
    </>
  );
}

/* 2 · Ledger: the numbers are the hero, a ticker of real books runs under them. */
function Ledger({ model }: { model: LandingModel | null }) {
  const d = useProof();
  const covers = model?.covers ?? [];
  const top = useMemo(() => [...(model?.faces ?? [])].sort((a, b) => b.strategies - a.strategies).slice(0, 8), [model]);
  const max = top[0]?.strategies || 1;
  const tape = covers.map((b) => <span key={b.id}><i>{short(b.author)}</i> {b.title.replace(/\s*\(.*\)/, "")} <b>{b.strategies}</b> rules <b>{b.backtested}</b> tested</span>);
  return (
    <>
      <section className="lg-hero" aria-labelledby="la-h1">
        <p className="la-kicker">Strategy Vault · ledger</p>
        <h1 id="la-h1" aria-label={`${d.tested !== undefined ? fmt(d.tested) : ""} strategies backtested from the trading classics`}>
          <span className="lg-big" aria-hidden="true"><Odo value={d.tested} /></span>
          <span className="lg-cap" aria-hidden="true"><Split text="strategies from the trading classics, backtested on Indian and US markets." /></span>
        </h1>
        <dl className="lg-sub">
          <div><dt>Coded</dt><dd>{d.coded !== undefined ? fmt(d.coded) : "…"}</dd></div>
          <div><dt>Resources read</dt><dd>{d.books !== undefined ? fmt(d.books) : "…"}</dd></div>
          <div><dt>Authors</dt><dd>{d.authors !== undefined ? fmt(d.authors) : "…"}</dd></div>
        </dl>
        <div className="la-ctas"><a className="la-btn p" href="#/gurus">Meet the gurus <Arrow /></a><a className="la-btn s" href="#/strategies">Browse strategies</a></div>
      </section>
      <div className="lg-tape" aria-label="Books in the library with their rule and backtest counts"><div className="lg-tape-in">{tape}{tape}</div></div>
      <section className="lg-board" aria-labelledby="lg-b">
        <div className="la-head"><h2 id="lg-b" aria-label="Where the rules came from"><span aria-hidden="true"><Split rv text="Where the rules came from" /></span></h2><a href="#/gurus">All gurus <Arrow /></a></div>
        <ol>{top.map((f, i) => (
          <li key={f.id} style={{ "--r": i } as React.CSSProperties}><a href={f.href}><span className="r">{String(i + 1).padStart(2, "0")}</span><img src={f.photo} alt="" loading="lazy" /><b>{short(f.name)}</b><span className="bar"><i style={{ width: `${(f.strategies / max) * 100}%` }} /></span><span className="n">{fmt(f.strategies)}</span></a></li>
        ))}</ol>
        <p className="la-note">Strategies coded per author, from the library.</p>
      </section>
    </>
  );
}

/* 3 · Portraits: the people are the hero. */
function Portraits({ model }: { model: LandingModel | null }) {
  const faces = model?.faces ?? [];
  const span = (i: number) => (i === 0 ? "big" : i === 5 || i === 14 ? "tall" : "");
  return (
    <>
      <section className="pt-hero" aria-labelledby="la-h1">
        <div className="pt-mosaic">
          <div className="pt-title">
            <p className="la-kicker">Read · coded · tested</p>
            <h1 id="la-h1" aria-label="The people who wrote the rules."><span aria-hidden="true"><Split text="The people who wrote the rules." /></span></h1>
            <p className="pt-sub">We read their books, write down every complete rule, and run it on the markets you trade.</p>
            <div className="la-ctas"><a className="la-btn p" href="#/gurus">Meet the gurus <Arrow /></a><a className="la-btn s" href="#/strategies">Browse strategies</a></div>
          </div>
          {faces.map((f, i) => (
            <a key={f.id} className={`pt-tile ${span(i)}`} href={f.href} style={{ "--i": i } as React.CSSProperties}>
              <img src={f.photo} alt="" loading={i < 8 ? "eager" : "lazy"} /><span><b>{short(f.name)}</b>{fmt(f.strategies)} strategies</span>
            </a>
          ))}
        </div>
      </section>
      <Proof asOf={model?.asOf} />
      <section className="pt-shelf" aria-labelledby="pt-s">
        <div className="la-head"><h2 id="pt-s" aria-label="And the books behind them"><span aria-hidden="true"><Split rv text="And the books behind them" /></span></h2><a href="#/gurus?library_view=books">All books <Arrow /></a></div>
        <div className="pt-books">{model?.covers.slice(0, 24).map((b) => <a key={b.id} href={b.href}><img src={b.cover} alt="" loading="lazy" /><span className="sr-only">{b.title} by {b.author}</span></a>)}</div>
      </section>
    </>
  );
}

export default function LandingAlt({ which }: { which: Which }) {
  const snap = useSyncExternalStore(vaultStore.subscribe, vaultStore.getSnapshot);
  const model = useMemo<LandingModel | null>(() => (snap.revision ? window.VaultRuntime.landing?.() ?? null : null), [snap.revision]);
  const root = useRef<HTMLDivElement>(null);
  useFx(root);
  useEffect(() => { document.title = "Strategy Vault"; document.body.dataset.laPage = which; return () => { delete document.body.dataset.laPage; }; }, [which]);
  return (
    <div className={`la dz la-${which}`} ref={root} data-landing data-home={which}>
      <div className="la-spot" aria-hidden="true" /><div className="la-grain" aria-hidden="true" />
      {which === "wall" ? <Wall model={model} /> : which === "ledger" ? <Ledger model={model} /> : <Portraits model={model} />}
      <Closing model={model} />
      <nav className="la-switch" aria-label="Compare landing pages"><span>Page</span>
        {(Object.keys(NAMES) as Which[]).map((k) => <a key={k} href={`?home=${k}#/`} aria-current={which === k ? "true" : undefined}>{NAMES[k]}</a>)}
        <a href={`${location.pathname}#/`}>Current</a></nav>
    </div>
  );
}
