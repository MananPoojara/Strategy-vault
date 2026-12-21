// UI 21 Dec 2026: the vault's loader, shared by the React BookLoader and the runtime's HTML pages. An open book: rule
// lines write themselves on the left page and one is marked, the page turns, and a backtest sweeps across the new
// page leaving candles and a rising equity line (book → rules → backtested strategy). Decorative only (aria-hidden);
// the CSS (styles.css "vault loader") animates transform/opacity and shows the finished frame under reduced motion.
const candles: [number, number, number, number, number][] = [
  // x, open, close, high, low (SVG y: smaller is higher)
  [8, 62, 56, 54, 64], [15, 56, 51, 48, 58], [22, 51, 54, 49, 57], [29, 54, 46, 44, 56],
  [36, 46, 41, 38, 48], [43, 41, 44, 39, 46], [50, 44, 34, 31, 45],
];
const candleSvg = candles.map(([x, o, c, h, l]) =>
  `<g class="${c < o ? "up" : "dn"}"><path d="M${x} ${h}V${l}"/><rect x="${x - 2}" y="${Math.min(o, c)}" width="4" height="${Math.abs(o - c)}" rx=".6"/></g>`).join("");

export const LOADER_ART = `<div class="vl" aria-hidden="true"><i class="vl-cv"></i>`
  + `<div class="vl-pg vl-l"><i class="vl-hl"></i><i></i><i></i><i></i><i></i><i></i><i></i></div>`
  + `<div class="vl-pg vl-r"><svg viewBox="0 0 60 80"><path class="vl-ax" d="M5 68H55"/>${candleSvg}`
  + `<path class="vl-eq" d="M6 50C11 47 13 44 17 44S22 46 25 43 31 35 35 34 41 36 44 33 50 24 54 21"/>`
  + `<circle class="vl-dot" cx="54" cy="21" r="2.2"/><g class="vl-wipe"><rect x="0" y="0" width="60" height="80"/><path d="M.5 22V72"/></g><path class="vl-tx" d="M7 10H31M7 15.5H22"/></svg></div>`
  + `<div class="vl-pg vl-turn"><i></i><i></i><i></i><i></i><i></i></div></div>`;
