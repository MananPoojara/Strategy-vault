import { useEffect, useMemo, useRef, useState, useSyncExternalStore } from "react";
import { vaultStore } from "../../state/store";
import type { LandingModel } from "../../state/store";
import { useProof } from "./LandingPage";
import gsap from "gsap";
import { ScrollTrigger } from "gsap/ScrollTrigger";
import "../design-palette.css";
import "./landing-alt.css";

/* 22 Dec 2026: the new landing page, /?home=wall (user: cover wall hero, light theme, cinematic and artistic sections).
   Hero = the library's covers scrolling in a loop. Then, as chapters of one magazine: kinetic numbers, a sticky stack of
   three chapter cards (read / write / run), a typographic index of the gurus with a framed plate, and a final colour field.
   Design directions from mengto/skills (MIT): cinematic-scroll-storytelling, book-serif-index, editorial-portfolio-chapters.
   Everything shown is real library data. Scroll-linked motion needs no library: one rAF handler sets CSS variables. */
gsap.registerPlugin(ScrollTrigger);
const Arrow = () => <svg className="la-arrow" viewBox="0 0 24 24" aria-hidden="true"><path d="M4 12h15m-6-6 6 6-6 6" /></svg>;
const short = (n: string) => n.replace(/\s*\(.*\)/, "").split(/ & |,/)[0];
const still = () => typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;
const fmt = (n: number) => n.toLocaleString("en-US");
const clamp = (v: number) => Math.min(1, Math.max(0, v));
const MARKETS = ["Nifty 50", "Bank Nifty", "Nifty Midcap 100", "Nifty 50 stocks", "SPY", "QQQ", "S&P 500 stocks", "IWM", "Dow"];
/* Words rise out of a mask: on load (hero) or when scrolled into view (rv). */
function Split({ text, rv }: { text: string; rv?: boolean }) {
  return <>{text.split(" ").flatMap((w, i) => [i ? " " : null, <span className="la-wm" key={i}><span className={`la-w${rv ? " rv" : ""}`} style={{ "--i": i } as React.CSSProperties}>{w}</span></span>])}</>;
}

/* Motion: GSAP timelines for the intro and ScrollTrigger scrubs (hero zoom, kinetic numbers, card stack, folio lines), plus
   IntersectionObserver reveals for headings and magnetic buttons. Page-wide smooth scrolling is Lenis (app/smooth-scroll). */
const RV = ".la-head h2,.la-end h2,.la-end .la-ctas,.la-end .la-ring,.la-head>a,.ix-head>*";
function useFilm(root: React.RefObject<HTMLDivElement | null>) {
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
    const magnet = (e: PointerEvent) => {
      const m = (e.target as Element).closest<HTMLElement>(".la-btn,.la-search button");
      if (m) { const r = m.getBoundingClientRect(); m.style.setProperty("--tx", ((e.clientX - r.left - r.width / 2) * 0.2).toFixed(1) + "px"); m.style.setProperty("--ty", ((e.clientY - r.top - r.height / 2) * 0.3).toFixed(1) + "px"); }
    };
    const out = (e: PointerEvent) => { const m = (e.target as Element).closest<HTMLElement>(".la-btn,.la-search button"); if (m && !m.contains(e.relatedTarget as Node)) { m.style.removeProperty("--tx"); m.style.removeProperty("--ty"); } };
    addEventListener("pointermove", magnet, { passive: true }); addEventListener("pointerout", out);
    const build = () => {
      // intro: the covers drop in one by one, then the copy
      gsap.timeline({ defaults: { ease: "expo.out" } })
        .from(".wl-col img", { opacity: 0, y: 60, scale: 0.94, duration: 1.6, stagger: { amount: 1.6, from: "random" } }, 0)
        .from(".la-kicker", { opacity: 0, y: 18, duration: 1 }, 0.55)
        .from(".la-search form", { opacity: 0, y: 34, duration: 1.2 }, 1.05)
        .from(".la-try", { opacity: 0, duration: 1 }, 1.4);
      // hero: the wall zooms toward you while the copy lifts away
      const hero = { trigger: ".wl-hero", start: "top top", end: "bottom top", scrub: 0.8 };
      gsap.fromTo(".wl-wall", { scale: 1 }, { scale: 1.22, ease: "none", scrollTrigger: hero });
      gsap.to(".wl-copy", { y: -90, opacity: 0, ease: "none", scrollTrigger: { ...hero, end: "70% top" } });
      gsap.to(".wl-down", { opacity: 0, ease: "none", scrollTrigger: { ...hero, end: "20% top" } });
      // kinetic numbers: rows slide against each other
      gsap.utils.toArray<HTMLElement>(".kin-row").forEach((r) => {
        const dir = Number(getComputedStyle(r).getPropertyValue("--dir")) || 1;
        gsap.fromTo(r, { xPercent: -33, x: () => -dir * innerWidth * 0.26 }, { x: () => dir * innerWidth * 0.26, ease: "none", scrollTrigger: { trigger: r, start: "top bottom", end: "bottom top", scrub: 1, invalidateOnRefresh: true } });
      });
      // chapters: each card recedes as the next one slides over it
      const cards = gsap.utils.toArray<HTMLElement>(".ch-card");
      cards.forEach((c, i) => {
        const nx = cards[i + 1];
        if (!nx) return;
        gsap.to(c, { scale: 0.93, filter: "brightness(0.95)", transformOrigin: "50% 0", ease: "none", scrollTrigger: { trigger: nx, start: "top bottom", end: () => `top ${parseFloat(getComputedStyle(nx).top) || 0}px`, scrub: true, invalidateOnRefresh: true } });
      });
      const fol = ".ch-folio";
      gsap.from(`${fol} .ln`, { scaleX: 0, transformOrigin: "0 50%", duration: 1.1, stagger: 0.13, ease: "expo.out", scrollTrigger: { trigger: fol, start: "top 78%" } });
      gsap.from(`${fol} .fs-stamp,${fol} .fs-out`, { opacity: 0, scale: 1.7, duration: 0.5, stagger: 0.35, delay: 0.9, ease: "back.out(1.4)", scrollTrigger: { trigger: fol, start: "top 78%" } });
      gsap.from(`${fol} .ch-note,${fol} .ch-drop`, { opacity: 0, y: 14, duration: 0.9, stagger: 0.2, delay: 0.5, scrollTrigger: { trigger: fol, start: "top 78%" } });
      gsap.from(".ch-mk .fs-mkt", { opacity: 0, y: 24, scale: 0.9, duration: 0.8, stagger: 0.09, ease: "expo.out", scrollTrigger: { trigger: ".ch-mk", start: "top 80%" } });
      gsap.from(".la-strip", { y: 70, opacity: 0, duration: 1.4, ease: "expo.out", scrollTrigger: { trigger: ".la-strip", start: "top 98%" } });
    };
    let ctx: gsap.Context | undefined;
    // the cover and portrait images arrive after the data: build once the wall exists
    const wait = setInterval(() => { if (el.querySelector(".wl-col img")) { clearInterval(wait); ctx = gsap.context(build, el); requestAnimationFrame(() => ScrollTrigger.refresh()); } }, 80);
    return () => { clearInterval(wait); ctx?.revert(); removeEventListener("pointermove", magnet); removeEventListener("pointerout", out); io.disconnect(); mo.disconnect(); };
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

/* Chapter I: the real cover on a 3D book (three.js, loaded on demand). It turns with the scroll; no mouse tilt. */
function Book3D({ src, alt }: { src: string; alt: string }) {
  const host = useRef<HTMLDivElement>(null);
  const [flat, setFlat] = useState(still());
  useEffect(() => {
    const el = host.current;
    if (!el || flat) return;
    let off = () => {};
    let dead = false;
    // three.js (540 KB) is fetched only when the chapters are about to come into view
    const near = new IntersectionObserver(([e]) => { if (e.isIntersecting) { near.disconnect(); start(); } }, { rootMargin: "1200px 0px" });
    near.observe(el);
    const start = () => import("three").then((THREE) => {
      if (dead) return;
      let r: InstanceType<typeof THREE.WebGLRenderer>;
      try { r = new THREE.WebGLRenderer({ alpha: true, antialias: true }); } catch { setFlat(true); return; }
      r.setPixelRatio(Math.min(devicePixelRatio, 2));
      el.appendChild(r.domElement);
      const scene = new THREE.Scene(), cam = new THREE.PerspectiveCamera(30, 1, 0.1, 50);
      cam.position.set(0, 0.1, 9.2);
      scene.add(new THREE.AmbientLight(0xffffff, 1.15));
      const key = new THREE.DirectionalLight(0xfff3e6, 2.2); key.position.set(-4, 5, 6); scene.add(key);
      const rim = new THREE.DirectionalLight(0xe9c8ff, 1.1); rim.position.set(5, 1, -4); scene.add(rim);
      const tex = new THREE.TextureLoader().load(src, () => draw());
      tex.colorSpace = THREE.SRGBColorSpace; tex.anisotropy = 8;
      const paper = new THREE.MeshStandardMaterial({ color: 0xf1e8d6, roughness: 0.9 }), ink = new THREE.MeshStandardMaterial({ color: 0x4a2342, roughness: 0.7 });
      const mats = [paper, ink, paper, paper, new THREE.MeshStandardMaterial({ map: tex, roughness: 0.55, metalness: 0.02 }), ink];
      const book = new THREE.Mesh(new THREE.BoxGeometry(2.2, 3.3, 0.42), mats);
      const pivot = new THREE.Group(); pivot.add(book); pivot.rotation.set(0.08, -0.7, 0.02); scene.add(pivot);
      const size = () => { const w = el.clientWidth, h = el.clientHeight; r.setSize(w, h, false); r.domElement.style.cssText = "width:100%;height:100%;display:block"; cam.aspect = w / h; cam.updateProjectionMatrix(); };
      size();
      let vis = true, raf = 0;
      const draw = () => { r.render(scene, cam); };
      const loop = (t: number) => { raf = 0; book.position.y = Math.sin(t / 1100) * 0.07; draw(); if (vis) raf = requestAnimationFrame(loop); };
      const io = new IntersectionObserver(([e]) => { vis = e.isIntersecting; if (vis && !raf) raf = requestAnimationFrame(loop); });
      io.observe(el);
      const ro = new ResizeObserver(() => { size(); draw(); }); ro.observe(el);
      const tw = gsap.to(pivot.rotation, { y: 0.55, x: -0.05, ease: "none", scrollTrigger: { trigger: ".ch-card:nth-child(1)", start: "top 90%", end: "bottom 10%", scrub: 1 } });
      off = () => { cancelAnimationFrame(raf); io.disconnect(); ro.disconnect(); tw.scrollTrigger?.kill(); tw.kill(); tex.dispose(); book.geometry.dispose(); mats.forEach((m) => m.dispose()); r.dispose(); r.domElement.remove(); };
    }).catch(() => setFlat(true));
    return () => { dead = true; near.disconnect(); off(); };
  }, [src, flat]);
  return flat ? <div className="ch-book"><img src={src} alt="" /><span className="fs-scan" /></div> : <div className="ch-3d" ref={host} role="img" aria-label={alt} />;
}

const pad = (n: number) => String(n).padStart(2, "0");

/* Kinetic numbers: three huge lines slide sideways against each other as you scroll. */
function Kinetic({ asOf }: { asOf?: string }) {
  const d = useProof(), f = (v?: number) => (v === undefined ? "…" : fmt(v));
  const rows: [string, string, number][] = [[f(d.books), "resources read", 1], [f(d.coded), "rules written down", -1], [f(d.tested), "put to the test", 1]];
  return (
    <section className="kin" aria-label="The library in numbers">
      {rows.map(([n, w, dir], i) => (
        <div className="kin-row" key={i} data-kin style={{ "--dir": dir } as React.CSSProperties} aria-hidden={i ? "true" : undefined}>
          {[0, 1, 2].map((k) => <span className="kin-seg" key={k}><b>{n}</b> <span>{w}</span> <i>✦</i></span>)}
        </div>
      ))}
      <p className="sr-only">{f(d.books)} resources read, {f(d.coded)} rules written down, {f(d.tested)} put to the test.</p>
      {asOf ? <p className="la-note kin-as">Counts as of {asOf}</p> : null}
    </section>
  );
}

/* Three chapters as a sticky stack: each card settles, then recedes as the next arrives. */
function Chapters({ model }: { model: LandingModel | null }) {
  const b = model?.reader[0] ?? model?.covers[0], d = useProof();
  const lines = [92, 78, 96, 64, 84];
  return (
    <section className="ch" id="how" aria-label="How a book becomes a tested rule">
      <p className="la-kicker">How it works</p>
      <div className="ch-stack">
        <article className="ch-card" style={{ "--n": 0, "--bg": "#F4EBDD" } as React.CSSProperties}>
          <div className="ch-text"><p className="ch-no">Chapter I</p><h2>We <em>read</em> the book.</h2><p>Every page and every table. We note each rule the author actually states, and where on the page it is.</p></div>
          <div className="ch-art ch-art1" aria-hidden="true">
            {b ? <><Book3D src={b.cover} alt={`Cover of ${b.title.replace(/\s*\(.*\)/, "")}`} />
              <p className="ch-meta"><b>{b.title.replace(/\s*\(.*\)/, "")}</b>{b.author}{b.year ? ` · ${b.year}` : ""}<span>{fmt(b.strategies)} rules found · {fmt(b.backtested)} backtested</span></p></> : null}
          </div>
        </article>
        <article className="ch-card" style={{ "--n": 1, "--bg": "#ECE4F4" } as React.CSSProperties}>
          <div className="ch-text"><p className="ch-no">Chapter II</p><h2>We <em>write</em> the rule down.</h2><p>Only when it is complete. If it is vague, we say so and leave it out.</p></div>
          <div className="ch-art" aria-hidden="true">
            <div className="ch-folio">
              <span className="ch-drop">R</span>
              {lines.map((w, i) => <span className="ln" key={i} style={{ "--w": `${w}%` } as React.CSSProperties} />)}
              <span className="ln vague" style={{ "--w": "62%" } as React.CSSProperties} />
              <em className="fs-stamp">Complete rule</em><em className="fs-out">Vague, left out</em>
              <q className="ch-note">A rule only counts when it is complete.</q>
            </div>
          </div>
        </article>
        <article className="ch-card" style={{ "--n": 2, "--bg": "#F9E4D8" } as React.CSSProperties}>
          <div className="ch-text"><p className="ch-no">Chapter III</p><h2>Then we <em>run</em> it on the markets you trade.</h2><p>Where a result matches the figures printed in the book, its page says so. Where it does not, that is said too.</p></div>
          <div className="ch-art" aria-hidden="true">
            <div className="ch-mk">{MARKETS.map((m, i) => <span className="fs-mkt" key={m} style={{ "--i": i } as React.CSSProperties}>{m}</span>)}</div>
            <p className="ch-big"><b>{d.tested !== undefined ? fmt(d.tested) : "…"}</b>strategies backtested</p>
          </div>
        </article>
      </div>
    </section>
  );
}

/* The gurus as a typographic index: the name in the middle of the screen lights up, and its portrait is framed on the right. */
function Index({ model }: { model: LandingModel | null }) {
  const faces = model?.faces ?? [];
  const [on, setOn] = useState(0);
  const sec = useRef<HTMLElement>(null);
  useEffect(() => {
    if (still() || !faces.length) return;
    let raf = 0;
    const pick = () => {
      raf = 0;
      const rows = sec.current?.querySelectorAll<HTMLElement>(".ix-row");
      if (!rows?.length) return;
      const mid = innerHeight * 0.5;
      let best = 0, bd = Infinity;
      rows.forEach((r, i) => { const b = r.getBoundingClientRect(), dd = Math.abs(b.top + b.height / 2 - mid); if (dd < bd) { bd = dd; best = i; } });
      setOn(best);
    };
    const f = () => { if (!raf) raf = requestAnimationFrame(pick); };
    addEventListener("scroll", f, { passive: true }); pick();
    return () => { removeEventListener("scroll", f); cancelAnimationFrame(raf); };
  }, [faces.length]);
  const cur = faces[on];
  return (
    <section className="ix" ref={sec} aria-labelledby="ix-h">
      <div className="ix-head la-head"><div><p className="la-kicker">The index</p><h2 id="ix-h" aria-label="Start with a guru."><span aria-hidden="true"><Split rv text="Start with a guru." /></span></h2></div><a href="#/gurus">All gurus <Arrow /></a></div>
      <div className="ix-grid">
        <div className="ix-list">
          {faces.map((f, i) => (
            <a key={f.id} href={f.href} className={`ix-row${on === i ? " on" : ""}`} onPointerEnter={() => setOn(i)} onFocus={() => setOn(i)}>
              <i>{pad(i + 1)}</i><img className="ix-thumb" src={f.photo} alt="" loading="lazy" /><span className="ix-name">{f.name}</span><em>{fmt(f.strategies)} strategies</em>
            </a>
          ))}
        </div>
        <figure className="ix-plate" aria-hidden="true">
          <div className="ix-frame">{faces.map((f, i) => <img key={f.id} src={f.photo} alt="" loading={i < 3 ? "eager" : "lazy"} className={on === i ? "ix-on" : undefined} />)}</div>
          <figcaption>{cur ? <><span>Plate {pad(on + 1)}</span><b>{cur.name}</b>{fmt(cur.strategies)} strategies coded</> : null}</figcaption>
        </figure>
      </div>
    </section>
  );
}

function Closing({ model }: { model: LandingModel | null }) {
  return (
    <>
      <section className="la-end">
        <div className="la-ring">{model?.faces.slice(0, 7).map((f) => <img key={f.id} src={f.photo} alt={f.name} loading="lazy" />)}</div>
        <h2 aria-label="Your next idea is already on the shelf."><span aria-hidden="true"><Split rv text="Your next idea is already on the shelf." /></span></h2>
        <div className="la-ctas"><a className="la-btn p" href="#/gurus">Meet the gurus <Arrow /></a><a className="la-btn s" href="#/strategies">Browse strategies</a></div>
        <div className="la-strip" aria-hidden="true"><div>{[0, 1].map((s) => <div className="la-strip-set" key={s}>{model?.covers.slice(0, 24).map((b) => <img key={b.id} src={b.cover} alt="" loading="lazy" />)}</div>)}</div></div>
      </section>
      <footer className="la-foot"><span>Strategy Vault, a research library for Indian and US markets. Results are simulated on today's data.</span><span>{model?.asOf ? `Counts as of ${model.asOf}. ` : ""}Covers and author photos from the research library.</span></footer>
    </>
  );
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
      <Kinetic asOf={model?.asOf} />
      <Chapters model={model} />
      <Index model={model} />
      <Closing model={model} />
      <nav className="la-switch" aria-label="Compare landing pages"><span>Preview</span><a href="?home=wall#/" aria-current="true">New page</a><a href={`${location.pathname}#/`}>Current page</a></nav>
    </div>
  );
}
