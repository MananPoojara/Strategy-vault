import { useEffect, useRef, useState } from "react";
import { translateAlong, type Point3, type Projection } from "../../components/iso/iso-kit";
import type { LandingBook } from "../../state/store";
import "../../components/iso/iso.css";

// Fig 1, the rule reader (design home-concepts/reader, built with the anatomy kit; an original drawing). A bridge scans an
// open book line by line, a punch turns each complete rule into a card, the card runs down a rail and drops into the
// front tray (backtested) or the back tray (held). The readout cycles through real books with their live counts.
const P: Projection = { origin: [364.57702257322944, 252.4192338602987], scale: 1.4693359107935233, azimuth: 38, elevation: 30 };
const LINES = [-36, -28, -20, -12, 8, 16, 24, 32, 38], SLOTS = 11, CARD_T = 1.1, TRAY_H = 15;
const START: Point3 = [54, -1, 3.4], TURN: Point3 = [121, -1, 3.4], CENTER = { A: [131, 45], B: [131, -45] } as const;
const TRIPS = 8, TRIP = 1.15, PAUSE = 2.4;
const ease = (t: number) => (t < 0.5 ? 2 * t * t : 1 - Math.pow(-2 * t + 2, 2) / 2), lerp = (a: number, b: number, t: number) => a + (b - a) * t;
const clamp = (v: number, a: number, b: number) => Math.min(b, Math.max(a, v));
const label = (b: LandingBook) => `${b.title}, ${b.author}${b.year ? ` (${b.year})` : ""}`;

export function ReaderFigure({ books }: { books: LandingBook[] }) {
  const root = useRef<HTMLElement>(null), [svg, setSvg] = useState("");
  const [shown, setShown] = useState({ book: 0, found: books[0]?.strategies ?? 0, tested: books[0]?.backtested ?? 0 });
  // The drawing (130 kB of paths) is its own chunk, fetched after the page text has painted.
  useEffect(() => { let live = true; import("./reader-figure.svg?raw").then((m) => live && setSvg(m.default)); return () => { live = false; }; }, []);
  const next = useRef<() => void>(() => {});
  useEffect(() => {
    const el = root.current?.querySelector("svg");
    if (!el || !books.length) return;
    const $ = (s: string) => el.querySelector<SVGElement>(s);
    const bridge = $('[data-part="bridge"]'), card = $('[data-part="card"]'), piston = $('[data-part="piston"]'), lamp = $('[data-part="lamp"]');
    const slots = { A: [...Array(SLOTS)].map((_, i) => $(`[data-slot="A${i}"]`)), B: [...Array(SLOTS)].map((_, i) => $(`[data-slot="B${i}"]`)) };
    const still = matchMedia("(prefers-reduced-motion: reduce)");
    const biggest = Math.max(...books.map((b) => b.strategies), 1);
    let bi = 0, frame = 0, visible = false, last = 0, clock = 0, prev = "";
    const routeOf = (b: LandingBook, j: number) => ((j + 0.5) / TRIPS <= b.backtested / Math.max(1, b.strategies) ? "A" : "B");
    const pose = (t: number) => {
      const book = books[bi], total = TRIPS * TRIP, j = Math.min(TRIPS - 1, Math.floor(t / TRIP)), u = clamp((t - j * TRIP) / TRIP, 0, 1), done = t >= total;
      const by = done ? LINES[(TRIPS - 1) % LINES.length] : lerp(LINES[Math.max(0, j - 1) % LINES.length], LINES[j % LINES.length], ease(clamp(u / 0.25, 0, 1)));
      bridge?.setAttribute("transform", translateAlong(P, [0, by, 0]));
      piston?.setAttribute("transform", translateAlong(P, [0, 0, -7 * (done ? 0 : Math.sin(Math.PI * clamp((u - 0.22) / 0.16, 0, 1)))]));
      const route = routeOf(book, j), [cx, cy] = CENTER[route];
      let a = 0, b = 0;
      const trips = done ? TRIPS : j + (u >= 0.97 ? 1 : 0);
      for (let i = 0; i < trips; i++) routeOf(book, i) === "A" ? a++ : b++;
      let p: Point3 | null = null, op = 1;
      if (!done && u >= 0.3) {
        if (u < 0.62) { const s = ease((u - 0.3) / 0.32); p = [lerp(START[0], TURN[0], s), START[1], START[2]]; op = clamp((u - 0.3) / 0.06, 0, 1); }
        else if (u < 0.82) { const s = ease((u - 0.62) / 0.2); p = [TURN[0], lerp(TURN[1], cy, s), START[2] + lerp(0, TRAY_H + 2 - START[2], Math.min(1, s * 1.6))]; }
        else { const s = ease((u - 0.82) / 0.18), top = 2 + Math.min(SLOTS - 1, route === "A" ? a : b) * CARD_T; p = [cx, cy, lerp(TRAY_H + 2, top, s)]; op = 1 - clamp((u - 0.97) / 0.03, 0, 1); }
      }
      if (card) { card.style.opacity = p ? String(op) : "0"; if (p) card.setAttribute("transform", translateAlong(P, p)); }
      const fillA = Math.round((a / TRIPS) * SLOTS * (book.strategies / biggest) + (a ? 1 : 0)), fillB = Math.round((b / TRIPS) * SLOTS * (book.strategies / biggest) + (b ? 1 : 0));
      slots.A.forEach((s, i) => s && (s.style.opacity = i < fillA ? "1" : "0"));
      slots.B.forEach((s, i) => s && (s.style.opacity = i < fillB ? "1" : "0"));
      const found = Math.round((book.strategies * trips) / TRIPS), tested = Math.min(found, Math.round((book.backtested * trips) / TRIPS));
      const key = `${bi}|${found}|${tested}`;
      if (key !== prev) { prev = key; setShown({ book: bi, found, tested }); }
      lamp?.classList.toggle("on", !done && route === "A" && u > 0.86);
      return t >= total + PAUSE;
    };
    const tick = (now: number) => {
      const dt = last ? Math.min((now - last) / 1000, 1 / 30) : 1 / 60;
      last = now; clock += dt;
      if (pose(clock)) { clock = 0; bi = (bi + 1) % books.length; }
      frame = visible ? requestAnimationFrame(tick) : 0;
    };
    const run = () => { if (!frame && visible && !still.matches && !document.hidden) { last = 0; frame = requestAnimationFrame(tick); } };
    const io = new IntersectionObserver((e) => { visible = e[e.length - 1].isIntersecting; run(); }, { rootMargin: "80px 0px" });
    io.observe(el);
    const onVis = () => { if (document.hidden) { cancelAnimationFrame(frame); frame = 0; } else run(); };
    document.addEventListener("visibilitychange", onVis);
    next.current = () => { clock = 0; bi = (bi + 1) % books.length; if (still.matches) pose(TRIPS * TRIP); };
    pose(TRIPS * TRIP); // final frame first (and the only frame under reduced motion)
    return () => { io.disconnect(); cancelAnimationFrame(frame); document.removeEventListener("visibilitychange", onVis); };
  }, [svg, books]);
  const book = books[shown.book];
  return (
    <figure ref={root} className="lp-bench iso" data-theme="light" data-reader tabIndex={0} role="button"
      aria-label="Fig 1, the rule reader. Press to load the next book."
      onClick={() => next.current()} onKeyDown={(e) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); next.current(); } }}>
      <span className="lp-bench-hint">Fig 1, the rule reader. Click for the next book.</span>
      <div className="lp-bench-art" dangerouslySetInnerHTML={{ __html: svg }} />
      <figcaption className="lp-bench-bar" aria-live="polite">
        <span className="now"><small>Now reading</small><b data-r-title>{book ? label(book) : "Loading the library…"}</b></span>
        {book ? <span className="cnt"><span><b data-r-found>{shown.found}</b>rules found</span><span className="t"><b data-r-tested>{shown.tested}</b>backtested</span></span> : null}
      </figcaption>
    </figure>
  );
}
