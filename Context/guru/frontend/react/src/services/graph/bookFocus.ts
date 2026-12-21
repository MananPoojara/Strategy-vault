import { charts } from "./bookMap";

type Point = [number, number];

// Lay out the current page in chart coordinates. Fit the bounds of the actual
// cards, including the parent, so an incomplete last row never shifts the view.
export function focusLayout(chart: string, count: number, width: number, height: number) {
  const mode = charts.indexOf(chart);
  if (count > 10) return packedLayout(mode, count, width, height);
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
    // Try rotations of a single ring for small layers.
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

// Fit a complete large layer at once. Try nearby row counts and choose the
// arrangement that gives the text the most room in this viewport.
function packedLayout(mode: number, count: number, width: number, height: number) {
  const tree = mode === 1;
  const areaW = width - 16,
    areaH = height - 16;
  const compact = (areaW * areaH) / count < 19000;
  const minW = compact ? 136 : 184,
    minH = compact ? 40 : 68;
  const gapX = tree ? 16 : 9,
    gapY = tree ? 10 : 6;
  const target = Math.min(count, Math.sqrt((count * areaH * (minW + gapX)) / (areaW * (minH + gapY))));
  let best = 0;
  let lengths: number[] = [];
  const maxRows = Math.min(count, Math.ceil(target) + 6);
  // Three rows also give a valid fallback for extremely tall, narrow frames.
  const candidates = new Set<number>([3]);
  for (let n = Math.max(2, Math.floor(target) - 6); n <= maxRows; n++) candidates.add(n);
  for (const rows of candidates) {
    if (!tree && rows % 2 === 0) continue;
    const middle = Math.floor(rows / 2);
    const weights = Array.from({ length: rows }, (_, i) => {
      if (mode === 2) return Math.sqrt(1 - ((2 * i + 1) / rows - 1) ** 2);
      if (mode === 3) return i % 2 ? 0.84 : 1;
      return 1;
    });
    const total = weights.reduce((a, b) => a + b, 0);
    let sum = 0,
      used = 0;
    const sizes = weights.map((weight) => {
      sum += weight;
      const end = Math.round((sum / total) * (tree ? count : count + 1));
      const size = end - used;
      used = end;
      return size;
    });
    // Reserve the exact middle cell for the parent, keeping all rows centered.
    if (!tree && sizes[middle] % 2 === 0) {
      const neighbor = sizes[0] <= sizes[rows - 1] ? 0 : rows - 1;
      sizes[middle]--;
      sizes[neighbor]++;
    }
    if (sizes.some((size) => size < 1)) continue;
    const cols = Math.max(...sizes);
    const fit = Math.min(areaW / (cols * (minW + gapX)), areaH / ((rows + Number(tree)) * (minH + gapY)));
    if (fit > best) {
      best = fit;
      lengths = sizes;
    }
  }
  const fit = Math.min(best, 1.18);
  const cols = Math.max(...lengths);
  const dx = areaW / (cols * fit),
    dy = areaH / ((lengths.length + Number(tree)) * fit);
  const cardW = Math.min(dx - gapX, minW * 1.48);
  const cardH = Math.min(dy - gapY, minH * 1.42);
  const points: Point[] = [],
    paths: string[] = [];
  const midY = tree ? (lengths.length * dy) / 2 : 0;
  lengths.forEach((size, r) => {
    const y = tree ? (r + 1) * dy : (r - (lengths.length - 1) / 2) * dy;
    for (let c = 0; c < size; c++) {
      const x = (c - (size - 1) / 2) * dx;
      if (!x && !y) continue;
      points.push([x, y]);
      if (tree) paths.push(`M0 0 V${dy / 2} H${x - dx / 2} V${y} H${x}`);
      else if (mode === 0) paths.push(`M0 0 V${y} H${x}`);
      else paths.push(`M0 0 L${x} ${y}`);
    }
  });
  return { points, paths, cardW, cardH, midX: 0, midY, fit, compact };
}

// Font sizes use the same local coordinates as the cards. Reserve two name
// lines and (on roomy cards) a separate line for the kind and variant count.
export function focusType(count: number, width: number, height: number, compact: boolean) {
  const packed = compact && count > 10;
  const floor = packed ? 14 : 15;
  const emphasis = Math.max(0, Math.min(1, (48 - count) / 40));
  const caption = 12 + Math.min(3, Math.max(0, (width - 180) / 20)) * emphasis;
  const available = height - (packed ? 6 : 8) - (compact ? 0 : 2 + caption * 1.2);
  const ceiling = Math.min(22, width / 10 + 0.5, available / 2.2);
  return { name: floor + Math.max(0, ceiling - floor) * emphasis, caption };
}
