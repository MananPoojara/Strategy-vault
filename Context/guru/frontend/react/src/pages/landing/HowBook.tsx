import { useEffect, useMemo, useRef, useState } from "react";
import gsap from "gsap";
import type { LandingModel } from "../../state/store";
import "./how-book.css";

/* 22 Dec 2026: "How we work". A book is only the resource: a 3D book (three.js, loaded when the section is near) opens and a
   condition is found; the condition then becomes code on a workbench card, is checked against the book, and finally the book
   appears as an entry in a website window. Loops through five books. Real per book: cover, title, author, year, rules found and
   backtested. The bars and tokens are drawn shapes, not rule text or results. */
type Book = LandingModel["covers"][number];
const still = () => typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;
const fmt = (n: number) => n.toLocaleString("en-US");
const cl = (v: number) => Math.min(1, Math.max(0, v));
const clean = (t: string) => t.replace(/\s*\(.*\)/, "");
const SERIF = '"Iowan Old Style","Palatino Linotype",Palatino,Georgia,serif', MONO = "ui-monospace,Menlo,Consolas,monospace";
const PW = 512, PH = 720;

type P = { enter: number; open: number; exit: number; hl: number };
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

const BARS = [86, 70, 92, 64, 80, 58];
const TOKS: [string, number][][] = [[["k", 40], ["n", 90]], [["k", 56], ["v", 60], ["o", 20]], [["n", 70], ["o", 24], ["v", 50]], [["k", 38], ["n", 110]], [["n", 60], ["o", 24], ["v", 76]], [["k", 44]]];

export default function HowBook({ model }: { model: LandingModel | null }) {
  const books = useMemo(() => (model?.covers ?? []).filter((b) => b.strategies > 0 && b.backtested > 0).sort((a, b) => b.backtested - a.backtested).slice(0, 5), [model]);
  const host = useRef<HTMLDivElement>(null);
  const [phase, setPhase] = useState(still() ? 4 : 0), [bi, setBi] = useState(0), [flat, setFlat] = useState(still());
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
      const rc = mkCanvas(), lc = mkCanvas(), rctx = rc.getContext("2d")!, lctx = lc.getContext("2d")!;
      const rt = mkTex(rc), lt = mkTex(lc);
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

      const P: P = { enter: 0, open: 0, exit: 0, hl: 0 };
      let idx = 0, tl: gsap.core.Timeline | null = null, vis = true, raf = 0, last = "", aspect = 1;
      const paint = () => { r.render(scene, cam); };
      const setBook = (i: number) => { idx = i; setBi(i); coverMat.map = covers[i]; coverMat.needsUpdate = true; drawTitle(lctx, books[i]); lt.needsUpdate = true; Object.assign(P, { enter: 0, open: 0, exit: 0, hl: 0 }); last = ""; setPhase(0); };
      const build = () => {
        const t = gsap.timeline({ onComplete: () => { setBook((idx + 1) % books.length); build(); } });
        t.to(P, { enter: 1, duration: 1.3, ease: "expo.out" }, 0).to(P, { open: 1, duration: 1.2, ease: "power3.inOut" }, 1.0)
          .to(P, { hl: 3, duration: 2, ease: "none" }, 2.4)
          .call(() => setPhase(1), undefined, 5.0).call(() => setPhase(2), undefined, 7.6).call(() => setPhase(3), undefined, 10.2).call(() => setPhase(4), undefined, 12.8);
        t.to({}, { duration: 3.4 }, 12.8); tl = t; if (!vis) t.pause();
      };
      const size = () => { const w = el.clientWidth, h = el.clientHeight; r.setSize(w, h, false); r.domElement.style.cssText = "width:100%;height:100%;display:block"; aspect = w / h; cam.aspect = aspect; cam.updateProjectionMatrix(); };
      const frame = (ms: number) => {
        raf = 0;
        const o = P.open, e = P.enter, sway = Math.sin(ms / 1500) * 0.03;
        root.position.x = -W / 2 * (1 - o) + (1 - e) * 3.2;
        root.position.y = Math.sin(ms / 1300) * 0.05;
        root.rotation.y = (1 - o) * -0.55 + o * -0.14 + (1 - e) * 0.9 + sway;
        root.rotation.x = 0.06; root.scale.setScalar(0.82 + 0.18 * e);
        const z = Math.max(9, 5 / (0.4985 * aspect)); cam.position.set(0, 0.1, z - o * 0.5); cam.lookAt(0, 0, 0);
        pivot.rotation.y = -o * Math.PI * 0.985;
        const k = `${P.hl.toFixed(3)}|${idx}`;
        if (k !== last) { last = k; drawRules(rctx, P as unknown as Parameters<typeof drawRules>[1]); rt.needsUpdate = true; }
        paint();
        if (vis) raf = requestAnimationFrame(frame);
      };
      const io = new IntersectionObserver(([e]) => { vis = e.isIntersecting; if (vis) { tl?.play(); if (!raf) raf = requestAnimationFrame(frame); } else tl?.pause(); }, { threshold: 0.15 });
      io.observe(el);
      const ro = new ResizeObserver(() => { size(); paint(); }); ro.observe(el);
      size(); setBook(0); build(); raf = requestAnimationFrame(frame);
      off = () => { cancelAnimationFrame(raf); io.disconnect(); ro.disconnect(); tl?.kill(); [rt, lt, ...covers].forEach((t) => t.dispose()); r.dispose(); r.domElement.remove(); };
    }).catch(() => setFlat(true));
    return () => { dead = true; near.disconnect(); off(); };
  }, [books, flat]);
  const b = books[bi], cls = (n: number) => `hb-slide s${n} ${phase === n ? "is-on" : phase > n ? "is-past" : "is-next"}`;
  return (
    <section className="hb" aria-labelledby="hb-h">
      <div className="hb-left">
        <p className="la-kicker">How we work</p>
        <h2 id="hb-h">A book is where it starts.</h2>
        <p className="hb-p">We read it and find each <strong>condition</strong> the author actually states. We write it as <strong>code</strong>, <strong>check</strong> the result against the book&rsquo;s own figures, and only then does it go on the <strong>website</strong>.</p>
        <p className="hb-p2">Every rule comes from a page you can point to, so you can read the original yourself. Results are simulated on today&rsquo;s data, and where they match the figures printed in the book, its page says so.</p>
        <p className="hb-s">If a rule is vague, we leave it out.</p>
      </div>
      <div className="hb-stage" data-p={phase} role="img" aria-label="A book opens and a condition is found. It is written as code, checked against the book, and then appears on the website.">
        <div className={cls(0)}><div className="hb-book" ref={host}>{flat && b ? <img className="hb-flat" src={b.cover} alt="" /> : null}</div></div>
        <div className={cls(1)} aria-hidden="true"><div className="hb-card"><span className="hb-chip">1 · Condition found</span>
          <div className="hb-layer l1">{BARS.map((w, i) => <i key={i} className={[1, 2, 4].includes(i) ? "hl" : ""} style={{ "--w": `${w}%`, "--i": i } as React.CSSProperties} />)}<b className="t1">R1</b><b className="t2">R2</b><b className="t3">R3</b></div></div></div>
        <div className={cls(2)} aria-hidden="true"><div className="hb-card"><span className="hb-chip">2 · Written as code</span>
          <div className="hb-layer l2">{TOKS.map((row, i) => <div key={i} className="row" style={{ "--i": i, paddingLeft: [0, 14, 28, 14, 28, 0][i] } as React.CSSProperties}>{row.map(([c, w], j) => <i key={j} className={`tk ${c}`} style={{ "--w": `${w}px` } as React.CSSProperties} />)}</div>)}</div></div></div>
        <div className={cls(3)} aria-hidden="true"><div className="hb-card"><span className="hb-chip">3 · Checked against the book</span>
          <div className="hb-layer l3"><p className="vh"><span>The book</span><span>Our run</span></p>{[0, 1, 2, 3].map((i) => <div key={i} className="vr" style={{ "--i": i } as React.CSSProperties}><i className="a" /><s /><i className="b" /><em /></div>)}</div></div></div>
        <div className={cls(4)} aria-hidden="true">
          <div className="hb-site">
            <div className="hb-sbar"><i /><i /><i /><span>Strategy Vault</span></div>
            <div className="hb-rows"><i />
              {b ? <div className="hb-entry" key={bi}><img src={b.cover} alt="" /><div><b>{clean(b.title)}</b><span>{b.author}</span><em>{fmt(b.backtested)} of {fmt(b.strategies)} rules backtested</em></div><u>Live</u></div> : null}
              <i /><i /></div>
          </div>
          <p className="hb-cap">4 · On the website</p>
        </div>
        <div className="hb-dots" aria-hidden="true">{["Find", "Code", "Check", "Publish"].map((d, i) => <span key={d} className={[phase <= 1, phase === 2, phase === 3, phase === 4][i] ? "on" : ""}>{d}</span>)}</div>
      </div>
    </section>
  );
}
