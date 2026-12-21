import { charts } from "./bookMap";

type Point = [number, number];

// Lay out the current page in chart coordinates. Fit the bounds of the actual
// cards, including the parent, so an incomplete last row never shifts the view.
export function focusLayout(chart: string, count: number, width: number, height: number) {
  const mode = charts.indexOf(chart);
  const portrait = width < height || width < 460;
  const compact = height < 340 && count > 4;
  const radial = mode >= 2;
  const tree = mode === 1;
  const cardW = compact ? 150 : Math.round(Math.max(174, Math.min(322, width * (radial ? 0.18 : 0.23))));
  const cardH = compact ? 46 : Math.round(Math.max(68, Math.min(98, height * 0.145)));
  const xStep = cardW + 18,
    yStep = cardH + 14;
  const points: Point[] = [];
  const paths: string[] = [];
  const row = (i: number, n: number, step: number) => (i - (n - 1) / 2) * step;
  const spread = (size: number, n: number, step: number) => Math.max(step, size / Math.max(1, n - 1));
  if (count === 1) {
    points.push(portrait ? [0, Math.max(height * 0.4, yStep)] : [Math.max(width * 0.45, xStep), 0]);
  } else if (compact && !portrait) {
    // On short landscape screens put a row above and below the hub.
    const columns = Math.ceil(count / 2);
    const dx = spread(width * 0.94 - cardW, columns, xStep);
    const dy = Math.max(yStep, (height - cardH - 28) / 2);
    for (let i = 0; i < count; i++) {
      const top = i < columns;
      const x = row(top ? i : i - columns, top ? columns : count - columns, dx);
      const y = top ? -dy : dy;
      points.push([x, y]);
      if (tree) paths.push(`M0 0 V${y / 2} H${x} V${y}`);
    }
  } else if (tree) {
    // A shared spine per column keeps the branches clear of every card.
    const cols = Math.min(
      count,
      Math.max(1, Math.round(Math.sqrt(((count + 1) * width * yStep) / (height * xStep)))),
    );
    const rows = Math.ceil(count / cols);
    const dx = spread(width * 0.9 - cardW, cols, xStep + 24);
    const dy = spread(height * 0.86 - cardH, rows + 1, yStep + 8);
    for (let i = 0; i < count; i++) {
      const x = row(i % cols, cols, dx);
      const y = (1 + Math.floor(i / cols)) * dy;
      points.push([x, y]);
      const spine = x - cardW / 2 - 14;
      paths.push(`M0 0 V${dy / 2} H${spine} V${y} H${x}`);
    }
  } else if (radial && !portrait) {
    // Find an orientation that fits the ellipse without touching cards. Only
    // ten children can be visible at once, so check every pair including the hub.
    let best = Infinity;
    for (let rotation = 0; rotation < 12; rotation++) {
      const candidate: Point[] = [[0, 0]];
      let factor = 1;
      for (let i = 0; i < count; i++) {
        const angle = (2 * Math.PI * (i + rotation / 12)) / count;
        const radius = mode === 3 && i % 2 === 0 && count > 3 ? 0.72 : 1;
        const x = Math.cos(angle) * radius * Math.max(xStep, (width * 0.92 - cardW) / 2);
        const y = Math.sin(angle) * radius * Math.max(yStep, (height * 0.89 - cardH) / 2);
        for (const [a, b] of candidate)
          factor = Math.max(factor, Math.min(xStep / Math.abs(x - a), yStep / Math.abs(y - b)));
        candidate.push([x, y]);
      }
      if (factor < best) {
        best = factor;
        points.length = 0;
        for (const [x, y] of candidate.slice(1)) points.push([x * factor, y * factor]);
      }
    }
  } else {
    const dx = Math.max(xStep, (width * 0.9 - cardW) / 2);
    const dy = Math.min(height * 0.72, (count - 1) * cardH * 1.6);
    for (let i = 0; i < count; i++) {
      const side = i % 2;
      const n = Math.ceil((count - side) / 2);
      const j = Math.floor(i / 2);
      if (portrait) {
        const cols = Math.min(n, 2);
        const rows = Math.ceil(n / cols);
        const x = row(j % cols, Math.min(cols, n - Math.floor(j / cols) * cols), xStep);
        // On phones, route branches through the gutter between the two banks.
        // Stack the outermost pair at a slight angle in the constellation.
        const stagger = mode === 3 && x !== 0 ? Math.sign(x) * 6 : 0;
        const distance = (1 + Math.floor(j / cols)) * Math.max(yStep, (height * 0.9 - cardH) / (2 * rows));
        const y = (side ? distance : -distance) + stagger;
        points.push([x, y]);
        paths.push(radial ? `M0 0 V${y - (Math.sign(y) * cardH) / 2} L${x} ${y}` : `M0 0 V${y} H${x}`);
      } else {
        points.push([side ? dx : -dx, row(j, n, spread(dy, n, yStep))]);
      }
    }
  }
  const xs = [0, ...points.map(([x]) => x)],
    ys = [0, ...points.map(([, y]) => y)];
  const midX = (Math.min(...xs) + Math.max(...xs)) / 2;
  const midY = (Math.min(...ys) + Math.max(...ys)) / 2;
  const w = Math.max(...xs) - Math.min(...xs) + cardW;
  const h = Math.max(...ys) - Math.min(...ys) + cardH;
  const padding = tree ? 36 : 24;
  const fit = Math.min(1.35, (width - padding) / w, (height - 24) / h);
  return { points, paths, cardW, cardH, midX, midY, fit, compact };
}
