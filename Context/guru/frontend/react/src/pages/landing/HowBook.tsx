import { useEffect, useMemo, useRef, useState } from "react";
import gsap from "gsap";
import type { LandingModel } from "../../state/store";
import "./how-book.css";

/* 22 Dec 2026: "How we work": a 3D book (three.js, loaded when the section is near) opens, its rules are highlighted, written as
   tests, checked against the book and shown as a result. It loops through five books. Real per book: cover, title, author, year,
   rules found and rules backtested (the landing data). The page art (text bars, code tokens, tick rows) is drawn, not data. */
type Book = LandingModel["covers"][number];
const still = () => typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;
const fmt = (n: number) => n.toLocaleString("en-US");
const cl = (v: number) => Math.min(1, Math.max(0, v));
const clean = (t: string) => t.replace(/\s*\(.*\)/, "");
const SERIF = '"Iowan Old Style","Palatino Linotype",Palatino,Georgia,serif', MONO = "ui-monospace,Menlo,Consolas,monospace";
const STEPS = [
  { t: "Highlight the rules", p: "We read every page and mark each rule the author actually states." },
  { t: "Write the test", p: "Each complete rule becomes code that can run on market data." },
  { t: "Check against the book", p: "We compare our run with the figures the book reports." },
  { t: "See the result", p: "Backtested on Indian and US markets, with the rules beside the results." },
];
const T0 = [2.3, 5.9, 9.1, 12.1], T1 = [4.7, 7.9, 10.9, 13.7]; // step windows on the book timeline (seconds)
const PW = 512, PH = 720;

type P = { enter: number; open: number; flip: number; exit: number; hl: number; code: number; vf: number; ring: number };
const rr = (c: CanvasRenderingContext2D, x: number, y: number, w: number, h: number, r: number) => { c.beginPath(); c.roundRect(x, y, w, h, r); };
function paper(c: CanvasRenderingContext2D) {
  c.fillStyle = "#FBF7EE"; c.fillRect(0, 0, PW, PH);
  c.strokeStyle = "#EADFCB"; c.lineWidth = 2; c.beginPath(); c.moveTo(46, 0); c.lineTo(46, PH); c.stroke();
}
const LINES = [0.92, 0.86, 0.95, 0.7, 0.9, 0.82, 0.94, 0.6, 0.88, 0.93, 0.8, 0.72, 0.91, 0.85, 0.5];
const HL: [number, number][] = [[3, 4], [8, 8], [11, 12]];
function drawRules(c: CanvasRenderingContext2D, p: P) {
  paper(c);
  c.fillStyle = "#C9BFAA"; rr(c, 62, 54, 150, 12, 6); c.fill();
  LINES.forEach((f, i) => { c.fillStyle = "#DCD3C2"; rr(c, 62, 112 + i * 38, f * 390, 10, 5); c.fill(); });
  HL.forEach(([a, b], k) => {
    const pr = cl(p.hl - k);
    if (pr <= 0) return;
    const y0 = 112 + a * 38 - 9, y1 = 112 + b * 38 + 19, w = 400;
    c.fillStyle = "#6A2E5E3a"; rr(c, 56, y0, w * pr, y1 - y0, 6); c.fill();
    c.fillStyle = "#6A2E5E"; rr(c, 56, y0, 4, y1 - y0, 2); c.fill();
    if (pr >= 1) { c.fillStyle = "#6A2E5E"; c.beginPath(); c.arc(478, (y0 + y1) / 2, 17, 0, 7); c.fill(); c.fillStyle = "#fff"; c.font = `700 14px ${MONO}`; c.textAlign = "center"; c.textBaseline = "middle"; c.fillText("R" + (k + 1), 478, (y0 + y1) / 2 + 1); c.textAlign = "left"; }
  });
}
const CODE: [number, [number, string][]][] = [
  [0, [[40, "k"], [110, "n"], [26, "o"]]], [0, [[60, "k"], [70, "v"], [20, "o"], [90, "n"]]], [1, [[50, "n"], [30, "o"], [96, "v"]]],
  [1, [[70, "k"], [120, "n"]]], [2, [[40, "n"], [26, "o"], [60, "v"], [26, "o"], [70, "n"]]], [2, [[90, "n"], [30, "o"], [50, "v"]]], [1, [[34, "k"], [150, "n"]]],
  [0, []], [0, [[40, "k"], [90, "n"], [26, "o"]]], [1, [[60, "n"], [26, "o"], [104, "v"]]], [1, [[50, "k"], [60, "n"], [26, "o"], [60, "v"]]],
  [2, [[110, "n"], [30, "o"], [44, "v"]]], [1, [[44, "k"], [130, "n"]]], [0, [[30, "k"]]],
];
const TOK: Record<string, string> = { k: "#6A2E5E", n: "#3B3446", v: "#1E7B8C", o: "#A79FB5" };
function drawCode(c: CanvasRenderingContext2D, p: P) {
  paper(c);
  c.fillStyle = "#F1ECF8"; rr(c, 24, 60, 464, 620, 14); c.fill();
  c.fillStyle = "#D9D0E6"; [0, 1, 2].forEach((i) => { c.beginPath(); c.arc(52 + i * 18, 88, 5, 0, 7); c.fill(); });
  const vis = p.code * CODE.length;
  CODE.forEach(([ind, toks], i) => {
    const y = 134 + i * 36, f = cl(vis - i);
    if (f <= 0) return;
    c.fillStyle = "#B7AEC6"; c.font = `600 13px ${MONO}`; c.fillText(String(i + 1).padStart(2, " "), 40, y + 9);
    const total = toks.reduce((a, [w]) => a + w + 10, 0), lim = 70 + ind * 26 + total * f;
    c.save(); c.beginPath(); c.rect(0, y - 12, lim, 30); c.clip();
    let x = 70 + ind * 26;
    toks.forEach(([w, t]) => { c.fillStyle = TOK[t]; rr(c, x, y, w, 11, 5); c.fill(); x += w + 10; });
    c.restore();
    if (f < 1 || i === Math.floor(vis)) { c.fillStyle = "#6A2E5E"; c.fillRect(lim + 2, y - 3, 9, 17); }
  });
}
function drawVerify(c: CanvasRenderingContext2D, p: P) {
  paper(c);
  c.fillStyle = "#8E899A"; c.font = `700 12px ${MONO}`; c.fillText("THE BOOK", 70, 96); c.fillText("OUR RUN", 296, 96);
  for (let i = 0; i < 5; i++) {
    const y = 150 + i * 96, pr = cl(p.vf * 5.2 - i);
    c.fillStyle = "#DCD3C2"; rr(c, 70, y, 150, 14, 7); c.fill(); rr(c, 70, y + 26, 100, 10, 5); c.fill();
    c.fillStyle = "#6A2E5E55"; rr(c, 296, y, 150 * Math.min(1, pr * 1.3), 14, 7); c.fill(); rr(c, 296, y + 26, 100 * Math.min(1, pr * 1.3), 10, 5); c.fill();
    c.strokeStyle = "#B7AEC6"; c.lineWidth = 3; c.beginPath(); c.moveTo(238, y + 4); c.lineTo(278, y + 4); c.moveTo(238, y + 14); c.lineTo(278, y + 14); c.stroke();
    if (pr > 0) {
      const cx = 468, cy = y + 16, s = cl(pr * 1.4);
      c.fillStyle = "#1E7B4B"; c.beginPath(); c.arc(cx, cy, 15 * s, 0, 7); c.fill();
      c.strokeStyle = "#fff"; c.lineWidth = 3.2; c.lineCap = "round"; c.beginPath(); c.moveTo(cx - 6 * s, cy); c.lineTo(cx - 1.5 * s, cy + 5 * s); c.lineTo(cx + 7 * s, cy - 5 * s); c.stroke();
    }
  }
}
function drawResult(c: CanvasRenderingContext2D, p: P, b: Book) {
  paper(c);
  const cx = 270, cy = 270, r = 125, frac = b.strategies ? b.backtested / b.strategies : 0;
  c.lineWidth = 24; c.lineCap = "round"; c.strokeStyle = "#E8E0F0"; c.beginPath(); c.arc(cx, cy, r, 0, 7); c.stroke();
  c.strokeStyle = "#6A2E5E"; c.beginPath(); c.arc(cx, cy, r, -Math.PI / 2, -Math.PI / 2 + 2 * Math.PI * frac * p.ring); c.stroke();
  c.textAlign = "center"; c.textBaseline = "alphabetic";
  c.fillStyle = "#1E1B24"; c.font = `700 88px ${SERIF}`; c.fillText(fmt(Math.round(b.backtested * p.ring)), cx, cy + 22);
  c.fillStyle = "#575264"; c.font = `500 26px ${SERIF}`; c.fillText(`of ${fmt(b.strategies)}`, cx, cy + 62);
  c.fillStyle = "#6A2E5E"; c.font = `700 14px ${MONO}`; c.fillText("RULES BACKTESTED", cx, 470);
  ["Indian markets", "US markets"].forEach((t, i) => { const x = 130 + i * 140; c.fillStyle = "#fff"; rr(c, x, 510, 128, 40, 20); c.fill(); c.strokeStyle = "#DDD6E6"; c.lineWidth = 2; c.stroke(); c.fillStyle = "#3B3446"; c.font = `600 15px ${MONO}`; c.fillText(t, x + 64, 535); });
  c.textAlign = "left";
}
function wrap(c: CanvasRenderingContext2D, t: string, w: number) {
  const out: string[] = []; let cur = "";
  t.split(" ").forEach((x) => { const n = cur ? cur + " " + x : x; if (c.measureText(n).width > w && cur) { out.push(cur); cur = x; } else cur = n; });
  if (cur) out.push(cur); return out;
}
function drawTitle(c: CanvasRenderingContext2D, b: Book) {
  paper(c);
  c.strokeStyle = "#6A2E5E"; c.lineWidth = 2; c.strokeRect(54, 54, 404, 612); c.lineWidth = 1; c.strokeRect(62, 62, 388, 596);
  c.textAlign = "center"; c.fillStyle = "#6A2E5E"; c.font = `700 12px ${MONO}`; c.fillText("STRATEGY VAULT LIBRARY", 256, 130);
  c.fillStyle = "#1E1B24"; c.font = `600 40px ${SERIF}`;
  const ls = wrap(c, clean(b.title), 330).slice(0, 4);
  ls.forEach((l, i) => c.fillText(l, 256, 250 + i * 50));
  const y = 250 + ls.length * 50 + 24;
  c.fillStyle = "#6A2E5E"; c.fillRect(226, y, 60, 2);
  c.fillStyle = "#575264"; c.font = `italic 400 24px ${SERIF}`; c.fillText(b.author, 256, y + 50);
  if (b.year) { c.font = `600 14px ${MONO}`; c.fillText(String(b.year), 256, y + 86); }
  c.textAlign = "left";
}

export default function HowBook({ model }: { model: LandingModel | null }) {
  const books = useMemo(() => (model?.covers ?? []).filter((b) => b.strategies > 0 && b.backtested > 0).sort((a, b) => b.backtested - a.backtested).slice(0, 5), [model]);
  const host = useRef<HTMLDivElement>(null), list = useRef<HTMLOListElement>(null);
  const [step, setStep] = useState(0), [bi, setBi] = useState(0), [flat, setFlat] = useState(still());
  useEffect(() => {
    const el = host.current;
    if (!el || books.length < 2 || flat) return;
    let off = () => {}, dead = false;
    const near = new IntersectionObserver(([e]) => { if (e.isIntersecting) { near.disconnect(); start(); } }, { rootMargin: "1000px 0px" });
    near.observe(el);
    const start = () => import("three").then((THREE) => {
      if (dead) return;
      let r: InstanceType<typeof THREE.WebGLRenderer>;
      try { r = new THREE.WebGLRenderer({ alpha: true, antialias: true }); } catch { setFlat(true); return; }
      r.setPixelRatio(Math.min(devicePixelRatio, 2));
      el.appendChild(r.domElement);
      const scene = new THREE.Scene(), cam = new THREE.PerspectiveCamera(28, 1, 0.1, 60);
      scene.add(new THREE.AmbientLight(0xffffff, 1.25));
      const key = new THREE.DirectionalLight(0xfff1e0, 2.1); key.position.set(-3, 5, 7); scene.add(key);
      const rim = new THREE.DirectionalLight(0xe6d0ff, 1); rim.position.set(5, 2, -3); scene.add(rim);
      const mkCanvas = () => { const c = document.createElement("canvas"); c.width = PW; c.height = PH; return c; };
      const mkTex = (c: HTMLCanvasElement) => { const t = new THREE.CanvasTexture(c); t.colorSpace = THREE.SRGBColorSpace; t.anisotropy = 8; return t; };
      const rc = mkCanvas(), lc = mkCanvas(), fc = mkCanvas();
      const rctx = rc.getContext("2d")!, lctx = lc.getContext("2d")!, fctx = fc.getContext("2d")!;
      const rt = mkTex(rc), lt = mkTex(lc), ft = mkTex(fc);
      const loader = new THREE.TextureLoader();
      const covers = books.map((b) => { const t = loader.load(b.cover, () => paint()); t.colorSpace = THREE.SRGBColorSpace; t.anisotropy = 8; return t; });
      const W = 2.2, H = 3.3, T = 0.36;
      const pm = new THREE.MeshStandardMaterial({ color: 0xf3ebdc, roughness: 0.9 }), ink = new THREE.MeshStandardMaterial({ color: 0x4a2342, roughness: 0.65 });
      const coverMat = new THREE.MeshStandardMaterial({ map: covers[0], roughness: 0.5 }), leftMat = new THREE.MeshStandardMaterial({ map: lt, roughness: 0.85 }), rightMat = new THREE.MeshStandardMaterial({ map: rt, roughness: 0.85 });
      const root = new THREE.Group(); scene.add(root);
      const back = new THREE.Mesh(new THREE.BoxGeometry(W, H, 0.05), ink); back.position.set(W / 2, 0, -T / 2 - 0.025); root.add(back);
      const spine = new THREE.Mesh(new THREE.BoxGeometry(0.05, H, T + 0.1), ink); spine.position.set(-0.02, 0, 0); root.add(spine);
      const block = new THREE.Mesh(new THREE.BoxGeometry(W - 0.12, H - 0.12, T), [pm, pm, pm, pm, rightMat, pm]); block.position.set(W / 2, 0, 0); root.add(block);
      const lblock = new THREE.Mesh(new THREE.BoxGeometry(W - 0.12, H - 0.12, T * 0.55), pm); lblock.position.set(-W / 2, 0, -T * 0.22); root.add(lblock);
      const pivot = new THREE.Group(); pivot.position.set(0, 0, T / 2 + 0.03); root.add(pivot);
      const front = new THREE.Mesh(new THREE.BoxGeometry(W, H, 0.05), [ink, ink, ink, ink, coverMat, leftMat]); front.position.set(W / 2, 0, 0); pivot.add(front);
      const fp = new THREE.Group(); fp.position.set(0, 0, T / 2 + 0.012); root.add(fp);
      const fm = new THREE.Mesh(new THREE.BoxGeometry(W - 0.12, H - 0.12, 0.012), [pm, pm, pm, pm, new THREE.MeshStandardMaterial({ map: ft, roughness: 0.85 }), new THREE.MeshStandardMaterial({ map: lt, roughness: 0.85 })]); fm.position.set((W - 0.12) / 2, 0, 0); fp.add(fm); fp.visible = false;

      const P: P = { enter: 0, open: 0, flip: 0, exit: 0, hl: 0, code: 0, vf: 0, ring: 0 };
      let idx = 0, cur = 0, tl: gsap.core.Timeline | null = null, vis = true, raf = 0, last = "";
      const paintRight = () => { const b = books[idx]; [drawRules, drawCode, drawVerify][cur]?.(rctx, P); if (cur === 3) drawResult(rctx, P, b); rt.needsUpdate = true; };
      const paint = () => { r.render(scene, cam); };
      const setBook = (i: number) => { idx = i; setBi(i); coverMat.map = covers[i]; coverMat.needsUpdate = true; drawTitle(lctx, books[i]); lt.needsUpdate = true; Object.assign(P, { enter: 0, open: 0, flip: 0, exit: 0, hl: 0, code: 0, vf: 0, ring: 0 }); cur = 0; setStep(0); last = ""; };
      const flipTo = (t: gsap.core.Timeline, at: number, n: number) => {
        t.call(() => { fctx.drawImage(rc, 0, 0); ft.needsUpdate = true; cur = n; setStep(n); last = ""; }, undefined, at).to(P, { flip: 1, duration: 0.95, ease: "power2.inOut" }, at).set(P, { flip: 0 }, at + 0.96);
      };
      const build = () => {
        const t = gsap.timeline({ onComplete: () => { setBook((idx + 1) % books.length); build(); } });
        t.to(P, { enter: 1, duration: 1.3, ease: "expo.out" }, 0).to(P, { open: 1, duration: 1.2, ease: "power3.inOut" }, 1.0)
          .to(P, { hl: 3, duration: T1[0] - T0[0], ease: "none" }, T0[0]);
        flipTo(t, 5.0, 1); t.to(P, { code: 1, duration: T1[1] - T0[1], ease: "none" }, T0[1]);
        flipTo(t, 8.2, 2); t.to(P, { vf: 1, duration: T1[2] - T0[2], ease: "none" }, T0[2]);
        flipTo(t, 11.2, 3); t.to(P, { ring: 1, duration: T1[3] - T0[3], ease: "power2.out" }, T0[3]);
        t.to(P, { open: 0, duration: 1.1, ease: "power3.inOut" }, 14.8).to(P, { exit: 1, duration: 1, ease: "power2.in" }, 15.6);
        tl = t; if (!vis) t.pause();
      };
      const size = () => { const w = el.clientWidth, h = el.clientHeight; r.setSize(w, h, false); r.domElement.style.cssText = "width:100%;height:100%;display:block"; cam.aspect = w / h; cam.updateProjectionMatrix(); };
      const frame = (ms: number) => {
        raf = 0;
        const o = P.open, e = P.enter, x = P.exit, sway = Math.sin(ms / 1500) * 0.03;
        root.position.x = -W / 2 * (1 - o) + (1 - e) * 3.4 - x * 4.4;
        root.position.y = Math.sin(ms / 1300) * 0.05;
        root.rotation.y = (1 - o) * -0.55 + o * -0.1 + (1 - e) * 0.9 - x * 0.7 + sway;
        root.rotation.x = 0.06; root.scale.setScalar(0.82 + 0.18 * e);
        cam.position.set(0, 0.1, 11.2 - o * 1.4); cam.lookAt(0, 0, 0);
        pivot.rotation.y = -o * Math.PI * 0.985;
        fp.rotation.y = -P.flip * Math.PI * 0.985; fp.visible = P.flip > 0.002 && P.flip < 0.998;
        const k = `${cur}|${P.hl.toFixed(3)}|${P.code.toFixed(3)}|${P.vf.toFixed(3)}|${P.ring.toFixed(3)}|${idx}`;
        if (k !== last) { last = k; paintRight(); }
        const tm = tl?.time() ?? 0, s = T0[cur] !== undefined ? cl((tm - T0[cur]) / (T1[cur] - T0[cur])) : 0;
        list.current?.style.setProperty("--sp", s.toFixed(3));
        paint();
        if (vis) raf = requestAnimationFrame(frame);
      };
      const io = new IntersectionObserver(([e]) => { vis = e.isIntersecting; if (vis) { tl?.play(); if (!raf) raf = requestAnimationFrame(frame); } else tl?.pause(); }, { threshold: 0.15 });
      io.observe(el);
      const ro = new ResizeObserver(() => { size(); paint(); }); ro.observe(el);
      size(); setBook(0); build(); raf = requestAnimationFrame(frame);
      off = () => { cancelAnimationFrame(raf); io.disconnect(); ro.disconnect(); tl?.kill(); [rt, lt, ft, ...covers].forEach((t) => t.dispose()); r.dispose(); r.domElement.remove(); };
    }).catch(() => setFlat(true));
    return () => { dead = true; near.disconnect(); off(); };
  }, [books, flat]);
  const b = books[bi];
  return (
    <section className="hb" aria-labelledby="hb-h">
      <div className="hb-left">
        <p className="la-kicker">How we work</p>
        <h2 id="hb-h">From the page to a tested rule.</h2>
        <ol className="hb-steps" ref={list}>
          {STEPS.map((s, i) => <li key={s.t} className={!flat && step === i ? "on" : ""}><i>{i + 1}</i><div><h3>{s.t}</h3><p>{s.p}</p></div><span className="hb-bar" /></li>)}
        </ol>
        {b ? <p className="hb-now"><span>Now showing</span><b>{clean(b.title)}</b>{b.author}<em>{fmt(b.backtested)} of {fmt(b.strategies)} rules backtested</em></p> : null}
      </div>
      <div className="hb-stage" ref={host} role="img" aria-label="A book opens, its rules are highlighted, written as tests, checked against the book and shown as a result">
        {flat && b ? <img className="hb-flat" src={b.cover} alt="" /> : null}
      </div>
    </section>
  );
}
