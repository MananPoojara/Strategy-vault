import { useEffect, useLayoutEffect, useMemo, useRef, useSyncExternalStore, useState } from "react";
import { vaultStore } from "../../state/store";
import type { LandingModel } from "../../state/store";
import { useProof } from "./LandingPage";
import { landingData, type LandingData } from "../../services/landing-data";
import HowBook from "./HowBook";
import gsap from "gsap";
import { ScrollTrigger } from "gsap/ScrollTrigger";
import "../design-palette.css";
import "./landing-alt.css";

/* 22 Dec 2026: the default landing page. User: keep the cover-wall hero; everything else minimal and professional.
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
    const build = () => {
      const hero = { trigger: ".wl-hero", start: "top top", end: "bottom top", scrub: 0.8 };
      gsap.fromTo(".wl-wall", { scale: 1 }, { scale: 1.22, ease: "none", scrollTrigger: hero });
      gsap.to(".wl-copy", { y: -90, opacity: 0, ease: "none", scrollTrigger: { ...hero, end: "70% top" } });
      gsap.to(".wl-down", { opacity: 0, ease: "none", scrollTrigger: { ...hero, end: "20% top" } });
      gsap.from(".st dl>div", { opacity: 0, y: 26, duration: 1, stagger: 0.1, ease: "expo.out", scrollTrigger: { trigger: ".st", start: "top 90%" } });
      // closing: aurora drifts on a loop (its covers: useFloaters)
      gsap.utils.toArray<HTMLElement>(".fn-bg i:not(.fn-spot)").forEach((b, i) => gsap.to(b, { x: () => gsap.utils.random(-140, 140), y: () => gsap.utils.random(-90, 90), scale: gsap.utils.random(0.85, 1.25), duration: 9 + i * 3, ease: "sine.inOut", yoyo: true, repeat: -1 }));
      gsap.fromTo(".fn-w", { opacity: 0.16 }, { opacity: 1, ease: "none", stagger: 0.12, scrollTrigger: { trigger: ".fn-say", start: "top 78%", end: "bottom 48%", scrub: 0.6 } });
      gsap.from(".fn-copy>*:not(.fn-say)", { opacity: 0, y: 30, duration: 1, stagger: 0.1, ease: "expo.out", scrollTrigger: { trigger: ".fn", start: "top 65%" } });
    };
    let ctx: gsap.Context | undefined;
    // the cover and portrait images arrive after the data: build once the wall exists
    // Start the intro once the covers on screen have arrived (or after 2.2 s), so the wall drops in whole instead of popping in piece by piece.
    let seen = 0;
    const onScreen = (i: HTMLImageElement) => { const r = i.getBoundingClientRect(); return r.bottom > 0 && r.top < innerHeight && r.right > 0 && r.left < innerWidth; };
    const wait = setInterval(() => {
      const imgs = [...el.querySelectorAll<HTMLImageElement>(".wl-col img")];
      if (!imgs.length) return;
      seen += 80;
      const need = imgs.filter(onScreen);
      if (need.every((i) => i.complete) || seen > 2200) { clearInterval(wait); ctx = gsap.context(build, el); requestAnimationFrame(() => ScrollTrigger.refresh()); }
    }, 80);
    return () => { clearInterval(wait); ctx?.revert(); removeEventListener("pointermove", magnet); removeEventListener("pointerout", out); };
  }, [root]);
}

/* The closing section's covers come with the library data, later than the hero, so their motion starts when they do:
   they float on a loop and follow the cursor at their own depth. */
function useFloaters(root: React.RefObject<HTMLDivElement | null>, ready: boolean) {
  useLayoutEffect(() => {
    const el = root.current;
    if (!el || !ready || still()) return;
    let cleanup = () => {};
    const ctx = gsap.context(() => {
      gsap.utils.toArray<HTMLElement>(".fn-cv img").forEach((im, i) => gsap.to(im, { y: gsap.utils.random(-22, 22), rotate: `+=${gsap.utils.random(-4, 4)}`, duration: gsap.utils.random(4, 7), ease: "sine.inOut", yoyo: true, repeat: -1, delay: -i * 0.7 }));
      gsap.from(".fn-cv", { opacity: 0, scale: 0.85, y: 40, duration: 1.4, stagger: 0.08, ease: "expo.out", scrollTrigger: { trigger: ".fn", start: "top 75%" } });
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
        cleanup = () => { fn.removeEventListener("pointermove", mv); fn.removeEventListener("pointerenter", enter); fn.removeEventListener("pointerleave", leave); };
      }
    }, el);
    return () => { cleanup(); ctx.revert(); };
  }, [root, ready]);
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

/* more, smaller covers at once: 10 columns on a wide screen, 7 on a tablet, 4 on a phone */
function useCols() {
  const f = () => (innerWidth < 700 ? 4 : innerWidth < 1200 ? 7 : 10);
  const [n, setN] = useState(f);
  useEffect(() => { const r = () => setN(f()); addEventListener("resize", r); return () => removeEventListener("resize", r); }, []);
  return n;
}
// The wall's cover list is kept from the last visit, so a returning visitor sees real covers at once while the library loads
// (the fresh list is saved for the next visit; the wall on screen never swaps). First visit: the small covers index, not the full library.
type Light = LandingData | null | undefined; // undefined: still loading; null: no landing file, so the full library is used
type WallCover = { id: string; cover: string };
const WALL_KEY = "sv-landing-wall";
const readWall = (): WallCover[] => { try { const v = JSON.parse(localStorage.getItem(WALL_KEY) || "[]"); return Array.isArray(v) ? v.filter((x) => x && typeof x.id === "string" && /^data\/covers\//.test(x.cover)) : []; } catch { return []; } };
function Hero({ model, light }: { model: LandingModel | null; light: Light }) {
  const [kept, setKept] = useState(readWall), [ready] = useState(() => model?.covers.length ? model.covers : null);
  const covers: WallCover[] = ready ?? (kept.length ? kept : model?.covers ?? []), cols = useCols();
  useEffect(() => {
    if (light !== null || covers.length) return; // only when the page has no landing file
    let off = false;
    fetch("data/covers/covers.json").then((r) => (r.ok ? r.json() : null)).then((j: { books?: Record<string, { file?: string }> } | null) => {
      const list = Object.entries(j?.books ?? {}).filter(([, b]) => /^covers\//.test(b?.file ?? "")).slice(0, 48).map(([id, b]) => ({ id, cover: `data/${b.file}` }));
      if (!off && list.length) setKept((k) => (k.length ? k : list));
    }).catch(() => { /* the wall falls back to the library's own list */ });
    return () => { off = true; };
  }, [light]);
  useEffect(() => { if (model?.covers.length) try { localStorage.setItem(WALL_KEY, JSON.stringify(model.covers.map((b) => ({ id: b.id, cover: b.cover })))); } catch { /* storage full or blocked: the wall just loads normally */ } }, [model]);
  return (
    <section className="wl-hero" aria-labelledby="la-h1">
      <div className="wl-wall" aria-hidden="true">
        <div className="wl-plane">{Array.from({ length: cols }, (_, c) => { const col = covers.length ? covers.filter((_, i) => i % cols === c) : Array.from({ length: Math.ceil((48 - c) / cols) }, (_, k) => ({ id: `ph${k}`, cover: "" })); return <div className="wl-col" key={c} style={{ "--c": c } as React.CSSProperties}>{[0, 1, 2].map((s) => <div className="wl-set" key={s}>{col.map((b, k) => !b.cover ? <i key={b.id} className="wl-ph" style={{ "--k": (c * 3 + k) % 7 } as React.CSSProperties} /> : <img key={b.id} src={b.cover} alt="" style={{ "--k": (c * 3 + k * 5) % 9 } as React.CSSProperties} decoding="async" loading={s === 0 ? "eager" : "lazy"} fetchPriority={s === 0 && k < 4 ? "high" : "auto"} onError={(e) => { e.currentTarget.style.visibility = "hidden"; }} />)}</div>)}</div>; })}</div>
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

// the date only: the release id in front of it is for the team, not visitors
const when = (asOf: string) => asOf.replace(/^int-\S+ /, "");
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
function Strip({ model, light }: { model: LandingModel | null; light: Light }) {
  const full = useProof(light === null), d = light?.proof ?? full;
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
      {model?.asOf ? <p className="st-note">Counts as of {when(model.asOf)}</p> : null}
    </section>
  );
}

/* Closing section: aurora background, covers floating on a loop that also follow the cursor, a ticker of markets. */
const SAY = "We read the trading classics, write each rule down, and test it on Indian and US markets.";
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
        <p className="la-kicker">What we do</p>
        <h2 id="fn-h" className="fn-say" aria-label={SAY}>{SAY.split(" ").map((w, i) => <span key={i} aria-hidden="true"><span className="fn-w">{w}</span> </span>)}</h2>
        <p className="fn-sub">Where a result matches the figures printed in the book, its page says so. Where it does not, we say that too.</p>
        <div className="la-ctas"><a className="la-btn p" href="#/gurus">Meet the gurus <Arrow /></a><a className="la-btn s" href="#/strategies">Browse strategies</a></div>
        <ul className="fn-pts"><li>Every rule traced to a book page</li><li>India and US markets side by side</li><li>Simulated results, honestly labelled</li></ul>
      </div>
      <div className="fn-tick" aria-hidden="true"><div>{[0, 1].map((k) => <span key={k}>{MARKETS.map((m) => <b key={m}>{m}</b>)}</span>)}</div></div>
    </section>
  );
}

const LINKS = [["Gurus", "#/gurus"], ["All strategies", "#/strategies"], ["Saved", "#/saved"], ["Research", "#/research"], ["Graph", "#/graph"]];
function Footer({ model }: { model: LandingModel | null }) {
  const asOf = model && /^int-/.test(model.asOf) ? when(model.asOf) : ""; // no release recorded: no date line
  return (
    <footer className="ft">
      <div className="ft-top">
        <div className="ft-brand"><b>Strategy Vault</b><p>A research library for Indian and US markets.</p></div>
        <nav aria-label="Footer"><h2>Explore</h2><ul>{LINKS.map(([t, h]) => <li key={h}><a href={h}>{t}</a></li>)}</ul></nav>
        <div><h2>India</h2><ul>{MARKETS.slice(0, 4).map((m) => <li key={m}>{m}</li>)}</ul></div>
        <div><h2>United States</h2><ul>{MARKETS.slice(4).map((m) => <li key={m}>{m}</li>)}</ul></div>
      </div>
      <div className="ft-end"><span>Results are simulated on today's data. Covers and author photos from the research library.</span>{asOf ? <span>Counts as of {asOf}</span> : null}</div>
    </footer>
  );
}

/* Loops stop while their section is off screen: the cover wall, and the closing section's ticker. */
function usePause(root: React.RefObject<HTMLDivElement | null>) {
  useEffect(() => {
    const io = new IntersectionObserver((es) => es.forEach((e) => e.target.classList.toggle("la-off", !e.isIntersecting)));
    root.current?.querySelectorAll(".wl-hero,.fn").forEach((s) => io.observe(s));
    return () => io.disconnect();
  }, [root]);
}

/** Header nav on this page only: a plum pill glides to the hovered link (user picked idea 2, 22 Dec 2026). */
function useNavPill() {
  useEffect(() => {
    const nav = document.querySelector<HTMLElement>(".hdr .topnav");
    if (!nav) return;
    const pill = document.createElement("i");
    pill.className = "hdr-pill"; pill.setAttribute("aria-hidden", "true");
    nav.prepend(pill);
    const move = (a: HTMLElement | null) => {
      if (!a) { pill.classList.remove("on"); return; }
      pill.style.left = `${a.offsetLeft - 13}px`; pill.style.width = `${a.offsetWidth + 26}px`; pill.classList.add("on");
      nav.querySelectorAll("a.hi").forEach((x) => x.classList.remove("hi")); a.classList.add("hi");
    };
    const over = (e: Event) => { const a = (e.target as HTMLElement).closest<HTMLElement>("a:not(.off)"); if (a && nav.contains(a)) move(a); };
    const out = () => { pill.classList.remove("on"); nav.querySelectorAll("a.hi").forEach((x) => x.classList.remove("hi")); };
    nav.addEventListener("mouseover", over); nav.addEventListener("focusin", over); nav.addEventListener("mouseleave", out); nav.addEventListener("focusout", out);
    return () => { nav.removeEventListener("mouseover", over); nav.removeEventListener("focusin", over); nav.removeEventListener("mouseleave", out); nav.removeEventListener("focusout", out); pill.remove(); };
  }, []);
}

export default function LandingAlt({ which }: { which: "wall" }) {
  const snap = useSyncExternalStore(vaultStore.subscribe, vaultStore.getSnapshot);
  const [light, setLight] = useState<Light>();
  useEffect(() => { let on = true; void landingData().then((d) => { if (on) setLight(d); }); return () => { on = false; }; }, []);
  const library = useMemo<LandingModel | null>(() => (light === null && snap.revision ? window.VaultRuntime.landing?.() ?? null : null), [light, snap.revision]);
  const model = light ?? library;
  const root = useRef<HTMLDivElement>(null);
  useFilm(root);
  useFloaters(root, !!model?.covers.length);
  useNavPill();
  usePause(root);
  useEffect(() => { document.title = "Strategy Vault"; document.body.dataset.laPage = which; return () => { delete document.body.dataset.laPage; }; }, [which]);
  return (
    <div className="la dz" ref={root} data-landing data-home={which}>
      <Hero model={model} light={light} />
      <Strip model={model} light={light} />
      <HowBook model={model} />
      <Finale model={model} />
      <Footer model={model} />
    </div>
  );
}
