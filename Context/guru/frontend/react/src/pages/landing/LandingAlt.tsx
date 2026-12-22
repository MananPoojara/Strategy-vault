import { useEffect, useMemo, useRef, useState, useSyncExternalStore } from "react";
import { vaultStore } from "../../state/store";
import type { LandingModel } from "../../state/store";
import { useProof } from "./LandingPage";
import "../design-palette.css";
import "./landing-alt.css";

/* 22 Dec 2026: the new landing page, /?home=wall (user: cover wall as the hero, light theme, cinematic animated sections).
   Hero = the library's covers scrolling in a loop; then the numbers, a pinned "read → write → run" story, a pinned
   horizontal gallery of the gurus, a scroll-lit statement and the closing call. Everything shown is real library data
   (covers, portraits, counts). Scroll-linked motion needs no library: one rAF handler sets CSS variables. */
const Arrow = () => <svg className="la-arrow" viewBox="0 0 24 24" aria-hidden="true"><path d="M4 12h15m-6-6 6 6-6 6" /></svg>;
const short = (n: string) => n.replace(/\s*\(.*\)/, "").split(/ & |,/)[0];
const still = () => typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;
const fmt = (n: number) => n.toLocaleString("en-US");
const clamp = (v: number) => Math.min(1, Math.max(0, v));
const MARKETS = ["Nifty 50", "Bank Nifty", "Nifty Midcap 100", "Nifty 50 stocks", "SPY", "QQQ", "S&P 500 stocks", "IWM", "Dow"];
const SAY: [string, boolean][] = [["We read the book. We write the rule down.", false], ["If it is vague, we say so and leave it out.", true], ["Then we run it on the markets you trade.", false]];

/* Words rise out of a mask: on load (hero) or when scrolled into view (rv). */
function Split({ text, rv }: { text: string; rv?: boolean }) {
  return <>{text.split(" ").flatMap((w, i) => [i ? " " : null, <span className="la-wm" key={i}><span className={`la-w${rv ? " rv" : ""}`} style={{ "--i": i } as React.CSSProperties}>{w}</span></span>])}</>;
}

function CountUp({ to }: { to?: number }) {
  const ref = useRef<HTMLSpanElement>(null);
  const [v, setV] = useState(0);
  useEffect(() => {
    const el = ref.current;
    if (!el || to === undefined) return;
    if (still()) { setV(to); return; }
    let raf = 0;
    const io = new IntersectionObserver(([e]) => {
      if (!e.isIntersecting) return;
      io.disconnect();
      const t0 = performance.now();
      const tick = (t: number) => { const p = Math.min(1, (t - t0) / 1800); setV(Math.round(to * (1 - Math.pow(1 - p, 4)))); if (p < 1) raf = requestAnimationFrame(tick); };
      raf = requestAnimationFrame(tick);
    }, { threshold: 0.4 });
    io.observe(el);
    return () => { io.disconnect(); cancelAnimationFrame(raf); };
  }, [to]);
  return <span ref={ref}>{to === undefined ? "…" : fmt(v)}</span>;
}

/* Scroll-in reveals, scroll-linked variables (hero zoom, pinned-section progress, lit statement) and magnetic buttons. */
const RV = ".la-head h2,.la-end h2,.fs-num dl>div,.la-end .la-ctas,.la-end .la-ring,.fs-say .la-markets span,.la-head>a";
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
    let raf = 0;
    const measure = () => el.querySelectorAll<HTMLElement>("[data-track]").forEach((t) => {
      const host = t.closest<HTMLElement>("[data-pin]");
      if (host) host.style.setProperty("--dx", Math.max(0, t.scrollWidth - innerWidth) + "px");
    });
    const update = () => {
      raf = 0;
      el.style.setProperty("--sy", clamp(scrollY / innerHeight).toFixed(3));
      el.querySelectorAll<HTMLElement>("[data-pin]").forEach((h) => {
        const r = h.getBoundingClientRect(), p = clamp(-r.top / Math.max(1, r.height - innerHeight));
        h.style.setProperty("--p", p.toFixed(4));
        const steps = Number(h.dataset.steps || 0);
        if (steps) { const s = String(Math.min(steps - 1, Math.floor(p * steps))); if (h.dataset.step !== s) h.dataset.step = s; }
      });
      const say = el.querySelector<HTMLElement>("[data-words]");
      if (say) {
        const ws = [...say.querySelectorAll<HTMLElement>(".w")], b = say.getBoundingClientRect(), vh = innerHeight, start = vh * 0.85, end = vh * 0.4;
        const p = clamp((start - b.top) / (start - end + b.height));
        ws.forEach((w, i) => { w.style.opacity = String(Math.min(1, Math.max(0.14, 0.14 + (p * ws.length - i) * 0.86))); });
      }
    };
    const sched = () => { if (!raf) raf = requestAnimationFrame(update); };
    const magnet = (e: PointerEvent) => {
      const m = (e.target as Element).closest<HTMLElement>(".la-btn,.la-search button");
      if (m) { const r = m.getBoundingClientRect(); m.style.setProperty("--tx", ((e.clientX - r.left - r.width / 2) * 0.2).toFixed(1) + "px"); m.style.setProperty("--ty", ((e.clientY - r.top - r.height / 2) * 0.3).toFixed(1) + "px"); }
    };
    const out = (e: PointerEvent) => { const m = (e.target as Element).closest<HTMLElement>(".la-btn,.la-search button"); if (m && !m.contains(e.relatedTarget as Node)) { m.style.removeProperty("--tx"); m.style.removeProperty("--ty"); } };
    const onResize = () => { measure(); sched(); };
    addEventListener("scroll", sched, { passive: true }); addEventListener("resize", onResize); addEventListener("pointermove", magnet, { passive: true }); addEventListener("pointerout", out);
    const ro = new MutationObserver(() => { measure(); sched(); });
    ro.observe(el, { childList: true, subtree: true });
    measure(); update();
    return () => { removeEventListener("scroll", sched); removeEventListener("resize", onResize); removeEventListener("pointermove", magnet); removeEventListener("pointerout", out); cancelAnimationFrame(raf); io.disconnect(); mo.disconnect(); ro.disconnect(); };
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

function Numbers({ asOf }: { asOf?: string }) {
  const d = useProof();
  const tiles: [string, number | undefined, string][] = [
    ["Resources read", d.books, "books and courses in the catalogue"], ["Authors", d.authors, "names across the library"],
    ["Strategies coded", d.coded, "complete rules written down"], ["Backtested", d.tested, "run on Indian and US markets"],
  ];
  return (
    <section className="fs-num" aria-label="The library in numbers">
      <dl>{tiles.map(([k, v, s], i) => <div key={k}><dt><i>{String(i + 1).padStart(2, "0")}</i>{k}</dt><dd><CountUp to={v} /></dd><small>{s}</small></div>)}</dl>
      {asOf ? <p className="la-note">Counts as of {asOf}</p> : null}
    </section>
  );
}

/* Pinned story: while the section scrolls, the stage on the right moves read → write → run. */
function Story({ model }: { model: LandingModel | null }) {
  const b = model?.reader[0] ?? model?.covers[0], d = useProof();
  const lines = [88, 72, 94, 60, 80];
  return (
    <section className="fs-story" id="how" data-pin data-steps="3" data-step="0" aria-label="How a book becomes a tested rule">
      <div className="fs-pin">
        <div className="fs-steps">
          <div className="fs-step"><i>01 — Read</i><h2>We read the book.</h2><p>Every page and table. We note each rule the author actually states.</p></div>
          <div className="fs-step"><i>02 — Write</i><h2>We write the rule down.</h2><p>Only when it is complete. If it is vague, we say so and leave it out.</p></div>
          <div className="fs-step"><i>03 — Run</i><h2>Then we run it on the markets you trade.</h2><p>Where a result matches the figures printed in the book, its page says so. Where it does not, that is said too.</p></div>
          <div className="fs-bar" aria-hidden="true"><b /></div>
        </div>
        <div className="fs-stage" aria-hidden="true">
          <div className="fs-layer fs-l1">
            {b ? <><div className="fs-cover"><img src={b.cover} alt="" /><span className="fs-scan" /></div>
              <p className="fs-cap"><b>{b.title.replace(/\s*\(.*\)/, "")}</b>{b.author}</p>
              <p className="fs-chips"><span>{fmt(b.strategies)} rules found</span><span>{fmt(b.backtested)} backtested</span></p></> : null}
          </div>
          <div className="fs-layer fs-l2">
            <div className="fs-paper">
              {lines.map((w, i) => <span className="ln" key={i} style={{ "--w": `${w}%`, "--i": i } as React.CSSProperties} />)}
              <span className="ln vague" style={{ "--w": "64%", "--i": 5 } as React.CSSProperties} />
              <em className="fs-stamp">Complete rule</em><em className="fs-out">Vague, left out</em>
            </div>
          </div>
          <div className="fs-layer fs-l3">
            <div className="fs-mk">{MARKETS.map((m, i) => <span className="fs-mkt" key={m} style={{ "--i": i } as React.CSSProperties}>{m}</span>)}</div>
            <p className="fs-big"><b>{d.tested !== undefined ? fmt(d.tested) : "…"}</b> strategies backtested</p>
          </div>
        </div>
      </div>
    </section>
  );
}

/* Pinned horizontal gallery: vertical scroll slides the row of gurus sideways. */
function Gallery({ model }: { model: LandingModel | null }) {
  return (
    <section className="fs-gal" data-pin aria-labelledby="fs-g">
      <div className="fs-pin">
        <div className="la-head"><h2 id="fs-g" aria-label="Start with a guru."><span aria-hidden="true"><Split rv text="Start with a guru." /></span></h2><a href="#/gurus">All gurus <Arrow /></a></div>
        <div className="fs-track" data-track>
          {model?.faces.map((f) => (
            <a className="fs-card" key={f.id} href={f.href}><img src={f.photo} alt="" loading="lazy" /><span><b>{short(f.name)}</b>{fmt(f.strategies)} strategies</span></a>
          ))}
        </div>
        <div className="fs-prog" aria-hidden="true"><b /></div>
      </div>
    </section>
  );
}

function Statement() {
  return (
    <section className="fs-say" aria-labelledby="fs-say-h">
      <h2 id="fs-say-h" className="sr-only">What we do</h2>
      <p data-words aria-label={SAY.map(([t]) => t).join(" ")}>
        {SAY.flatMap(([t, dim], k) => t.split(" ").map((w, i) => <span key={`${k}-${i}`}><span className={`w${dim ? " dim" : ""}`} aria-hidden="true">{w}</span> </span>))}
      </p>
      <div className="la-markets">{MARKETS.map((m) => <span key={m}>{m}</span>)}</div>
      <small>Results are simulated on today's data. Where a strategy reproduces the figures printed in its book, its page says so, and where it does not, that is said too.</small>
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
      </section>
      <footer className="la-foot"><span>Strategy Vault, a research library for Indian and US markets.</span><span>{model?.asOf ? `Counts as of ${model.asOf}. ` : ""}Covers and author photos from the research library.</span></footer>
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
      <Numbers asOf={model?.asOf} />
      <Story model={model} />
      <Gallery model={model} />
      <Statement />
      <Closing model={model} />
      <nav className="la-switch" aria-label="Compare landing pages"><span>Preview</span><a href="?home=wall#/" aria-current="true">New page</a><a href={`${location.pathname}#/`}>Current page</a></nav>
    </div>
  );
}
