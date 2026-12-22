import { useEffect, useMemo, useRef, useSyncExternalStore, useState } from "react";
import { vaultStore } from "../../state/store";
import type { LandingModel } from "../../state/store";
import { useProof } from "./LandingPage";
import gsap from "gsap";
import { ScrollTrigger } from "gsap/ScrollTrigger";
import "../design-palette.css";
import "./landing-alt.css";

/* 22 Dec 2026: the new landing page, /?home=wall. User: keep the cover-wall hero; everything else minimal and professional.
   Hero (covers loop) -> one slim strip of numbers -> a closing section with moving content:
   aurora background, floating covers that follow the cursor (GSAP), a ticker of markets. All shown is real library data. */
gsap.registerPlugin(ScrollTrigger);
const Arrow = () => <svg className="la-arrow" viewBox="0 0 24 24" aria-hidden="true"><path d="M4 12h15m-6-6 6 6-6 6" /></svg>;
const short = (n: string) => n.replace(/\s*\(.*\)/, "").split(/ & |,/)[0];
const still = () => typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;
const fmt = (n: number) => n.toLocaleString("en-US");
/* Words rise out of a mask: on load (hero) or when scrolled into view (rv). */
function Split({ text, rv }: { text: string; rv?: boolean }) {
  return <>{text.split(" ").flatMap((w, i) => [i ? " " : null, <span className="la-wm" key={i}><span className={`la-w${rv ? " rv" : ""}`} style={{ "--i": i } as React.CSSProperties}>{w}</span></span>])}</>;
}

/* Motion: GSAP intro + ScrollTrigger scrubs, cursor-following covers in the closing section, magnetic buttons.
   Page-wide smooth scrolling is Lenis (app/smooth-scroll). */
function useFilm(root: React.RefObject<HTMLDivElement | null>) {
  useEffect(() => {
    const el = root.current;
    if (!el || still()) return;
    const magnet = (e: PointerEvent) => {
      const m = (e.target as Element).closest<HTMLElement>(".la-btn,.la-search button");
      if (m) { const r = m.getBoundingClientRect(); m.style.setProperty("--tx", ((e.clientX - r.left - r.width / 2) * 0.2).toFixed(1) + "px"); m.style.setProperty("--ty", ((e.clientY - r.top - r.height / 2) * 0.3).toFixed(1) + "px"); }
    };
    const out = (e: PointerEvent) => { const m = (e.target as Element).closest<HTMLElement>(".la-btn,.la-search button"); if (m && !m.contains(e.relatedTarget as Node)) { m.style.removeProperty("--tx"); m.style.removeProperty("--ty"); } };
    addEventListener("pointermove", magnet, { passive: true }); addEventListener("pointerout", out);
    const cleanups: (() => void)[] = [];
    const build = () => {
      gsap.timeline({ defaults: { ease: "expo.out" } })
        .from(".wl-col img", { opacity: 0, y: 60, scale: 0.94, duration: 1.6, stagger: { amount: 1.6, from: "random" } }, 0)
        .from(".la-kicker", { opacity: 0, y: 18, duration: 1 }, 0.55)
        .from(".la-search form", { opacity: 0, y: 34, duration: 1.2 }, 1.05)
        .from(".la-try", { opacity: 0, duration: 1 }, 1.4);
      const hero = { trigger: ".wl-hero", start: "top top", end: "bottom top", scrub: 0.8 };
      gsap.fromTo(".wl-wall", { scale: 1 }, { scale: 1.22, ease: "none", scrollTrigger: hero });
      gsap.to(".wl-copy", { y: -90, opacity: 0, ease: "none", scrollTrigger: { ...hero, end: "70% top" } });
      gsap.to(".wl-down", { opacity: 0, ease: "none", scrollTrigger: { ...hero, end: "20% top" } });
      gsap.from(".st dl>div", { opacity: 0, y: 26, duration: 1, stagger: 0.1, ease: "expo.out", scrollTrigger: { trigger: ".st", start: "top 90%" } });
      gsap.from(".uz-head>*", { opacity: 0, y: 28, duration: 1, stagger: 0.1, ease: "expo.out", scrollTrigger: { trigger: ".uz-head", start: "top 85%" } });
      gsap.utils.toArray<HTMLElement>(".uz-item").forEach((it) => {
        gsap.from(it.querySelectorAll(".uz-cap>*"), { opacity: 0, y: 30, duration: 1, stagger: 0.1, ease: "expo.out", scrollTrigger: { trigger: it, start: "top 78%" } });
        gsap.from(it.querySelector(".uz-frame"), { opacity: 0, y: 70, scale: 0.96, duration: 1.3, ease: "expo.out", scrollTrigger: { trigger: it, start: "top 80%" } });
      });
      // closing: aurora drifts on a loop, covers float on a loop and follow the cursor at their own depth
      gsap.utils.toArray<HTMLElement>(".fn-bg i:not(.fn-spot)").forEach((b, i) => gsap.to(b, { x: () => gsap.utils.random(-140, 140), y: () => gsap.utils.random(-90, 90), scale: gsap.utils.random(0.85, 1.25), duration: 9 + i * 3, ease: "sine.inOut", yoyo: true, repeat: -1 }));
      gsap.utils.toArray<HTMLElement>(".fn-cv img").forEach((im, i) => gsap.to(im, { y: gsap.utils.random(-22, 22), rotate: `+=${gsap.utils.random(-4, 4)}`, duration: gsap.utils.random(4, 7), ease: "sine.inOut", yoyo: true, repeat: -1, delay: -i * 0.7 }));
      gsap.from(".fn-cv", { opacity: 0, scale: 0.85, y: 40, duration: 1.4, stagger: 0.08, ease: "expo.out", scrollTrigger: { trigger: ".fn", start: "top 75%" } });
      gsap.from(".fn-copy>*", { opacity: 0, y: 30, duration: 1, stagger: 0.1, ease: "expo.out", scrollTrigger: { trigger: ".fn", start: "top 65%" } });
      const fn = el.querySelector<HTMLElement>(".fn");
      if (fn && matchMedia("(hover:hover)").matches) {
        const cv = gsap.utils.toArray<HTMLElement>(".fn-cv").map((c) => ({ d: Number(c.dataset.d) || 0.5, x: gsap.quickTo(c, "x", { duration: 1, ease: "power3.out" }), y: gsap.quickTo(c, "y", { duration: 1, ease: "power3.out" }) }));
        const sx = gsap.quickTo(".fn-spot", "x", { duration: 0.6, ease: "power3.out" }), sy = gsap.quickTo(".fn-spot", "y", { duration: 0.6, ease: "power3.out" });
        const mv = (e: PointerEvent) => {
          const r = fn.getBoundingClientRect(), nx = (e.clientX - r.left) / r.width - 0.5, ny = (e.clientY - r.top) / r.height - 0.5;
          cv.forEach((c) => { c.x(-nx * c.d * 90); c.y(-ny * c.d * 60); });
          sx(e.clientX - r.left); sy(e.clientY - r.top);
        };
        const enter = () => gsap.to(".fn-spot", { opacity: 1, duration: 0.6 }), leave = () => { gsap.to(".fn-spot", { opacity: 0, duration: 0.8 }); gsap.utils.toArray<HTMLElement>(".fn-cv").forEach((c) => { gsap.to(c, { x: 0, y: 0, duration: 1.2, ease: "power3.out", overwrite: "auto" }); }); };
        fn.addEventListener("pointermove", mv, { passive: true }); fn.addEventListener("pointerenter", enter); fn.addEventListener("pointerleave", leave);
        cleanups.push(() => { fn.removeEventListener("pointermove", mv); fn.removeEventListener("pointerenter", enter); fn.removeEventListener("pointerleave", leave); });
      }
    };
    let ctx: gsap.Context | undefined;
    // the cover and portrait images arrive after the data: build once the wall exists
    const wait = setInterval(() => { if (el.querySelector(".wl-col img")) { clearInterval(wait); ctx = gsap.context(build, el); requestAnimationFrame(() => ScrollTrigger.refresh()); } }, 80);
    return () => { clearInterval(wait); cleanups.forEach((f) => f()); ctx?.revert(); removeEventListener("pointermove", magnet); removeEventListener("pointerout", out); };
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
      <p className="la-try">Or start with <span>{model?.faces.slice(0, 5).map((f) => <a key={f.id} href={f.href}>{short(f.name)}</a>)}</span></p>
    </div>
  );
}

function Hero({ model }: { model: LandingModel | null }) {
  const covers = model?.covers ?? [];
  return (
    <section className="wl-hero" aria-labelledby="la-h1">
      <div className="wl-wall" aria-hidden="true">
        <div className="wl-plane">{[0, 1, 2, 3, 4, 5].map((c) => { const col = covers.filter((_, i) => i % 6 === c); return <div className="wl-col" key={c} style={{ "--c": c } as React.CSSProperties}>{[0, 1].map((s) => <div className="wl-set" key={s}>{col.map((b) => <img key={b.id} src={b.cover} alt="" loading="lazy" />)}</div>)}</div>; })}</div>
      </div>
      <div className="wl-copy">
        <p className="la-kicker">The research library for Indian and US markets</p>
        <h1 id="la-h1" aria-label="Every rule in the trading classics, put to the test."><span aria-hidden="true"><Split text="Every rule in the trading classics, put to the test." /></span></h1>
        <Search model={model} />
      </div>
      <a className="wl-down" href="#how" aria-label="Scroll to how it works"><i /></a>
    </section>
  );
}

const MARKETS = ["Nifty 50", "Bank Nifty", "Nifty Midcap 100", "Nifty 50 stocks", "SPY", "QQQ", "S&P 500 stocks", "IWM", "Dow"];

/* A number that counts up the first time it scrolls into view. */
function Num({ to }: { to?: number }) {
  const ref = useRef<HTMLSpanElement>(null);
  useEffect(() => {
    const el = ref.current;
    if (!el || to === undefined || still()) return;
    el.textContent = "0";
    const st = ScrollTrigger.create({ trigger: el, start: "top 92%", once: true, onEnter: () => { const o = { v: 0 }; gsap.to(o, { v: to, duration: 1.7, ease: "power3.out", onUpdate: () => { el.textContent = fmt(Math.round(o.v)); } }); } });
    return () => st.kill();
  }, [to]);
  return <span ref={ref}>{to === undefined ? "…" : fmt(to)}</span>;
}

/* One slim band of numbers. The authors are a small face-pile in it, not a section of their own. */
function Strip({ model }: { model: LandingModel | null }) {
  const d = useProof();
  const items: [string, number | undefined, string][] = [["Resources read", d.books, "books and courses"], ["Authors", d.authors, "across the library"], ["Strategies coded", d.coded, "complete rules"], ["Backtested", d.tested, "Indian and US markets"]];
  return (
    <section className="st" aria-label="The library in numbers">
      <dl>
        {items.map(([k, v, s], i) => (
          <div key={k}>
            <dt>{k}</dt>
            <dd><Num to={v} /></dd>
            <small>{s}</small>
            {i === 1 ? <span className="st-faces" aria-hidden="true">{model?.faces.slice(0, 5).map((f) => <img key={f.id} src={f.photo} alt="" loading="lazy" />)}</span> : null}
          </div>
        ))}
      </dl>
      {model?.asOf ? <p className="st-note">Counts as of {model.asOf}</p> : null}
    </section>
  );
}

/* "What you can do here": real screen recordings of the live app (img/landing/*.mp4), five ways to present it for the user to choose from. */
function Clip({ name, label }: { name: string; label: string }) {
  const v = useRef<HTMLVideoElement>(null);
  useEffect(() => {
    const el = v.current;
    if (!el || still()) return;
    const io = new IntersectionObserver(([e]) => { if (e.isIntersecting) el.play().catch(() => {}); else el.pause(); }, { threshold: 0.35 });
    io.observe(el);
    // restart with a soft fade so the loop does not jump
    const end = () => { gsap.to(el, { opacity: 0, duration: 0.45, onComplete: () => { el.currentTime = 0; el.play().catch(() => {}); gsap.to(el, { opacity: 1, duration: 0.6 }); } }); };
    el.addEventListener("ended", end);
    return () => { io.disconnect(); el.removeEventListener("ended", end); gsap.killTweensOf(el); };
  }, []);
  return <video ref={v} poster={`/img/landing/${name}.jpg`} muted playsInline preload="none" aria-label={label}><source src={`/img/landing/${name}.webm`} type="video/webm" /><source src={`/img/landing/${name}.mp4`} type="video/mp4" /></video>;
}
const IDEAS: { name: string; tag: string; title: string; text: string; label: string }[] = [
  { name: "find", tag: "Find", title: "Start with a guru.", text: "Search any author or book. Open their page to see every strategy taken from their books, and how many of them have been tested.", label: "Searching for Larry Connors and opening his page" },
  { name: "market", tag: "Test", title: "Run it on your market.", text: "Switch between India and the US and the same rule is tested on that market. Net result, trades, win rate and drawdown update.", label: "Switching the R3 Strategy from India to the US and back" },
  { name: "save", tag: "Keep", title: "Save what you like.", text: "One click keeps a strategy, with its market and settings, in your Saved list in this browser.", label: "Saving a strategy and opening the Saved list" },
  { name: "graph", tag: "Explore", title: "See how it all connects.", text: "The graph maps every guru, book and strategy. Search a name and see everything linked to it.", label: "Searching the graph for Larry Connors and opening his node" },
  { name: "tour", tag: "Four ways in", title: "Come in through any door.", text: "Gurus, all strategies, research and the graph. Start wherever suits you.", label: "Moving between Gurus, All strategies, Research and Graph" },
];
function Uses() {
  return (
    <section className="uz" aria-labelledby="uz-h">
      <div className="uz-head"><p className="la-kicker">What you can do here</p><h2 id="uz-h">Find an idea, test it on your market, keep it.</h2><p className="uz-pre">Preview: five ways to show this. Each plays a real recording of the live site. Tell me which to keep.</p></div>
      {IDEAS.map((d, i) => (
        <article className="uz-item" key={d.name}>
          <div className="uz-cap"><p className="uz-tag"><b>Idea {i + 1}</b> {d.tag}</p><h3>{d.title}</h3><p>{d.text}</p>
            {d.name === "tour" ? <p className="uz-links"><a href="#/gurus">Gurus</a><a href="#/strategies">All strategies</a><a href="#/research">Research</a><a href="#/graph">Graph</a></p> : null}</div>
          <figure className="uz-frame"><div className="uz-bar" aria-hidden="true"><i /><i /><i /><span>Strategy Vault</span></div><Clip name={d.name} label={d.label} /></figure>
        </article>
      ))}
      <p className="uz-note">Recordings of the live site. Results shown are simulated on historical data.</p>
    </section>
  );
}

/* Closing section: aurora background, covers floating on a loop that also follow the cursor, a ticker of markets. */
const FLOAT: [number, number, number, number, number][] = [[3, 8, 118, -9, 1], [14, 40, 90, 7, 0.5], [2, 62, 140, 5, 0.8], [16, 84, 98, -6, 0.4], [84, 6, 126, 8, 0.9], [74, 38, 94, -7, 0.45], [88, 58, 138, -6, 0.85], [76, 82, 104, 7, 0.5], [34, -3, 84, 5, 0.3], [60, 90, 84, -5, 0.3]];
function Finale({ model }: { model: LandingModel | null }) {
  const cvs = model?.covers.slice(12, 22) ?? [];
  return (
    <section className="fn" aria-labelledby="fn-h">
      <div className="fn-bg" aria-hidden="true"><i className="fn-b1" /><i className="fn-b2" /><i className="fn-b3" /><i className="fn-spot" /></div>
      <div className="fn-covers" aria-hidden="true">
        {cvs.map((b, i) => { const [x, y, w, r, d] = FLOAT[i % FLOAT.length]; return <span className="fn-cv" key={b.id} data-d={d} style={{ left: `${x}%`, top: `${y}%`, "--w": `${w}px`, "--r": `${r}deg` } as React.CSSProperties}><img src={b.cover} alt="" loading="lazy" /></span>; })}
      </div>
      <div className="fn-copy">
        <p className="la-kicker">Start reading</p>
        <h2 id="fn-h">Your next trading idea is already on the shelf.</h2>
        <p className="fn-sub">Search the library by book, author or strategy. Every rule is traced to the page it came from.</p>
        <div className="la-ctas"><a className="la-btn p" href="#/gurus">Meet the gurus <Arrow /></a><a className="la-btn s" href="#/strategies">Browse strategies</a></div>
        <ul className="fn-pts"><li>Rules traced to their book page</li><li>Indian and US markets side by side</li><li>Simulated results, clearly labelled</li></ul>
      </div>
      <div className="fn-tick" aria-hidden="true"><div>{[0, 1].map((k) => <span key={k}>{MARKETS.map((m) => <b key={m}>{m}</b>)}</span>)}</div></div>
    </section>
  );
}

function Footer({ model }: { model: LandingModel | null }) {
  return <footer className="la-foot"><span>Strategy Vault, a research library for Indian and US markets. Results are simulated on today's data.</span><span>{model?.asOf ? `Counts as of ${model.asOf}. ` : ""}Covers and author photos from the research library.</span></footer>;
}

export default function LandingAlt({ which }: { which: "wall" }) {
  const snap = useSyncExternalStore(vaultStore.subscribe, vaultStore.getSnapshot);
  const model = useMemo<LandingModel | null>(() => (snap.revision ? window.VaultRuntime.landing?.() ?? null : null), [snap.revision]);
  const root = useRef<HTMLDivElement>(null);
  useFilm(root);
  useEffect(() => { document.title = "Strategy Vault"; document.body.dataset.laPage = which; return () => { delete document.body.dataset.laPage; }; }, [which]);
  return (
    <div className="la dz" ref={root} data-landing data-home={which}>
      <Hero model={model} />
      <Strip model={model} />
      <Uses />
      <Finale model={model} />
      <Footer model={model} />
      <nav className="la-switch" aria-label="Compare landing pages"><span>Preview</span><a href="?home=wall#/" aria-current="true">New page</a><a href={`${location.pathname}#/`}>Current page</a></nav>
    </div>
  );
}
