import { useEffect, useMemo, useRef, useState, useSyncExternalStore } from "react";
import { vaultStore } from "../../state/store";
import type { LandingBook, LandingModel } from "../../state/store";
import { ReaderFigure } from "./ReaderFigure";
import "../design-palette.css";
import "./landing.css";

// UI 16 Dec 2026: the user-confirmed home design (home-concepts/reader/home.html) on live data. Books, portraits, covers
// and counts come from the loaded catalogue + library progress (VaultRuntime.landing); the Nifty line from data/ohlc-NIFTY50-M.json.
// Motion without extra libraries: CSS for the intro, IntersectionObserver for reveals, one rAF-throttled scroll handler
// for the shelf parallax and the statement; everything is static under prefers-reduced-motion.
const Arrow = () => <svg className="lp-arrow" viewBox="0 0 24 24" aria-hidden="true"><path d="M4 12h15m-6-6 6 6-6 6" /></svg>;
// The space sits between the clipping boxes (a space inside an inline-block collapses).
const words = (text: string) => text.split(" ").flatMap((w, i) => [i ? " " : null, <span className="lp-wm" key={i}><span className="lp-w" style={{ "--i": i } as React.CSSProperties}>{w}</span></span>]);
const short = (n: string) => n.replace(/\s*\(.*\)/, "").split(/ & |,/)[0];
const still = () => typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;

function useNiftyArt() {
  const [art, setArt] = useState<{ path: string; from: number; to: number } | null>(null);
  useEffect(() => {
    let live = true;
    fetch("data/ohlc-NIFTY50-M.json").then((r) => (r.ok ? r.json() : null)).then((j: { d?: string[]; c?: number[] } | null) => {
      const d = j?.d || [], c = j?.c || [];
      if (!live || c.length < 12 || d.length !== c.length) return;
      const lg = c.map((v) => Math.log(v)), lo = Math.min(...lg), hi = Math.max(...lg);
      const path = lg.map((v, i) => `${i ? "L" : "M"}${((i / (lg.length - 1)) * 1600).toFixed(1)} ${(560 - ((v - lo) / (hi - lo || 1)) * 500).toFixed(1)}`).join(" ");
      setArt({ path, from: +d[0].slice(0, 4), to: +d[d.length - 1].slice(0, 4) });
    }).catch(() => {});
    return () => { live = false; };
  }, []);
  return art;
}

function Cover({ b }: { b: LandingBook }) {
  return (
    <a href={b.href}>
      <img src={b.cover} alt="" loading="lazy" />
      <span className="tip">{b.title}<br />{b.author}</span>
      <span className="sr-only">{b.title} by {b.author}</span>
    </a>
  );
}

export default function LandingPage() {
  const snap = useSyncExternalStore(vaultStore.subscribe, vaultStore.getSnapshot);
  const model = useMemo<LandingModel | null>(() => (snap.revision ? window.VaultRuntime.landing?.() ?? null : null), [snap.revision]);
  const art = useNiftyArt();
  useEffect(() => { document.title = "Strategy Vault"; }, []);
  const page = useRef<HTMLDivElement>(null);
  const rows = model ? [model.covers.filter((_, i) => i % 2 === 0), model.covers.filter((_, i) => i % 2 === 1)] : [[], []];

  // Reveals: headings rise once when they enter the screen.
  useEffect(() => {
    const el = page.current;
    if (!el) return;
    if (still()) { el.querySelectorAll("[data-reveal]").forEach((n) => n.classList.add("in")); return; }
    const io = new IntersectionObserver((es) => es.forEach((e) => { if (e.isIntersecting) { e.target.classList.add("in"); io.unobserve(e.target); } }), { rootMargin: "0px 0px -12% 0px" });
    el.querySelectorAll("[data-reveal]").forEach((n) => io.observe(n));
    return () => io.disconnect();
  }, [model]);

  // Scroll-linked layers: Nifty line, faces and the two cover rows move at different speeds; the statement lights up word by word.
  useEffect(() => {
    const el = page.current;
    if (!el || still()) return;
    const shelf = el.querySelector<HTMLElement>(".lp-shelf"), say = el.querySelector<HTMLElement>("[data-words]");
    const artEl = el.querySelector<HTMLElement>(".lp-art"), faces = el.querySelector<HTMLElement>(".lp-faces"), line = el.querySelector<SVGPathElement>(".lp-art .ln");
    const r1 = el.querySelector<HTMLElement>("#lp-row1"), r2 = el.querySelector<HTMLElement>("#lp-row2"), chips = el.querySelector<HTMLElement>(".lp-markets");
    const sayWords = say ? [...say.querySelectorAll<HTMLElement>(".w")] : [];
    const L = line?.getTotalLength?.() || 0;
    if (line && L) line.style.strokeDasharray = `${L}`;
    let raf = 0;
    const span = (r: HTMLElement | null) => (r ? Math.max(0, r.scrollWidth - innerWidth) : 0);
    const update = () => {
      raf = 0;
      const vh = innerHeight, wide = innerWidth > 980;
      if (shelf) {
        const b = shelf.getBoundingClientRect(), p = Math.min(1, Math.max(0, (vh - b.top) / (vh + b.height)));
        if (artEl) artEl.style.transform = `translateY(${-8 + 16 * p}px)`; // a small drift; the line stays in its corner
        if (faces) faces.style.transform = `translateX(${40 - 100 * p}px)`;
        if (wide && r1) r1.style.transform = `translateX(${-span(r1) * 0.45 * p}px)`;
        if (wide && r2) r2.style.transform = `translateX(${-span(r2) * 0.45 * (1 - p)}px)`;
        if (line && L) { const q = Math.min(1, Math.max(0, (vh * 0.85 - b.top) / (vh * 0.85 - (vh / 2 - b.height / 2)))); line.style.strokeDashoffset = `${L * (1 - q)}`; }
      }
      if (say && sayWords.length) {
        const b = say.getBoundingClientRect(), start = vh * 0.8, end = vh * 0.45;
        const p = Math.min(1, Math.max(0, (start - b.top) / (start - end + b.height)));
        sayWords.forEach((w, i) => { w.style.opacity = String(Math.min(1, Math.max(0.15, 0.15 + (p * sayWords.length - i) * 0.85))); });
      }
      if (chips && say) { const b = chips.getBoundingClientRect(), p = Math.min(1, Math.max(0, (vh - b.top) / (vh + b.height))); chips.style.transform = `translateY(${12 - 24 * p}px)`; } // small drift: never onto the note below
    };
    const on = () => { if (!raf) raf = requestAnimationFrame(update); };
    addEventListener("scroll", on, { passive: true }); addEventListener("resize", on);
    update();
    return () => { removeEventListener("scroll", on); removeEventListener("resize", on); cancelAnimationFrame(raf); };
  }, [model, art]);

  const statement: [string, boolean][] = [["We read the book. We write the rule down.", false], ["If it is vague, we say so and leave it out.", true], ["Then we run it on the markets you trade.", false]];
  return (
    <div className="lp dz" ref={page} data-landing>
      <section className="lp-hero" aria-labelledby="lp-h1">
        <div>
          <h1 id="lp-h1" aria-label="Every rule in the trading classics, put to the test." className="lp-intro">
            <span aria-hidden="true">{words("Every rule in the trading classics, put to the test.")}</span>
          </h1>
          <p className="lp-sub lp-rise">We read the books, write down each complete rule, and run it on Indian and US markets. You see what holds up.</p>
          <div className="lp-ctas lp-rise">
            <a className="lp-btn p" href="#/gurus">Meet the gurus <Arrow /></a>
            <a className="lp-btn s" href="#/strategies">Browse strategies</a>
          </div>
        </div>
        <div className="lp-rise">
          <ReaderFigure books={model?.reader || []} />
        </div>
      </section>

      <section className="lp-shelf lp-bleed" aria-labelledby="lp-sh">
        <div className="lp-art" aria-hidden="true">
          {art ? (
            <svg viewBox="0 0 1600 600" preserveAspectRatio="none">
              <defs><pattern id="lp-hatch" width="7" height="7" patternUnits="userSpaceOnUse" patternTransform="rotate(35)"><line x1="0" y1="0" x2="0" y2="7" /></pattern></defs>
              <g className="grid">{[120, 240, 360, 480].map((y) => <line key={y} x1="0" x2="1600" y1={y} y2={y} />)}</g>
              <path className="fill" d={`${art.path} L1600 600 L0 600 Z`} />
              <path className="ln" d={art.path} />
            </svg>
          ) : null}
        </div>
        {art ? <span className="lp-art-cap" aria-hidden="true">Nifty 50, monthly close {art.from} to {art.to} (log scale)</span> : null}
        <div className="lp-shelf-in">
          <div className="lp-shelf-head">
            <div>
              <h2 id="lp-sh" data-reveal className="lp-reveal" aria-label="Start with a guru."><span aria-hidden="true">{words("Start with a guru.")}</span></h2>
              <p>Pick an author and open every book we read from them, with the strategies we took out and what they did on the market.</p>
            </div>
            <a href="#/gurus">All gurus <Arrow /></a>
          </div>
          <div className="lp-faces">
            {model ? model.faces.map((f) => (
              <a className="lp-face" href={f.href} key={f.id}><img src={f.photo} alt="" loading="lazy" />{short(f.name)}</a>
            )) : <span className="lp-loading">Loading the library…</span>}
          </div>
        </div>
        <div className="lp-rows" aria-label="Books by these gurus">
          <div className="lp-crow" id="lp-row1">{rows[0].map((b) => <Cover b={b} key={b.id} />)}</div>
          <div className="lp-crow" id="lp-row2">{rows[1].map((b) => <Cover b={b} key={b.id} />)}</div>
        </div>
      </section>

      <section className="lp-say" aria-labelledby="lp-say-h">
        <h2 id="lp-say-h" className="sr-only">What we do</h2>
        <p data-words aria-label={statement.map(([t]) => t).join(" ")}>
          {statement.flatMap(([t, dim], k) => t.split(" ").map((w, i) => <span key={`${k}-${i}`}><span className={`w${dim ? " dim" : ""}`} aria-hidden="true">{w}</span> </span>))}
        </p>
        <div className="lp-markets"><span>Nifty 50</span><span>Bank Nifty</span><span>Nifty Midcap 100</span><span>Nifty 50 stocks</span><span>SPY</span><span>QQQ</span><span>S&amp;P 500 stocks</span><span>IWM</span><span>Dow</span></div>
        <p className="small">Results are simulated on today's data. Where a strategy reproduces the figures printed in its book, its page says so, and where it does not, that is said too.</p>
      </section>

      <section className="lp-end lp-bleed" aria-labelledby="lp-end-h">
        <div className="lp-end-row">
          <div>
            <h2 id="lp-end-h" data-reveal className="lp-reveal" aria-label="Your next idea is already on the shelf."><span aria-hidden="true">{words("Your next idea is already on the shelf.")}</span></h2>
            <p>Open a guru, pick a book, and see each of its rules run on Nifty and SPY.</p>
            <div className="lp-ring">{model?.faces.slice(0, 7).map((f) => <img key={f.id} src={f.photo} alt={f.name} loading="lazy" />)}</div>
          </div>
          <a className="lp-btn p" href="#/gurus">Meet the gurus <Arrow /></a>
        </div>
      </section>
      <footer className="lp-foot">
        <span>Strategy Vault, a research library for Indian and US markets.</span>
        <span>{model?.asOf ? `Counts as of ${model.asOf}. ` : ""}Covers and author photos from the research library.</span>
      </footer>
    </div>
  );
}
