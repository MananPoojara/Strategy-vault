//! Indicators whose rules turned up in the second search (2026-12-23): owner's code, owner's text, or worked out from the owner's
//! chart. Each definition says which of the three it is and names our own choices.
use super::bars::Bars;
use super::catalogue::{int, len, n, p, real, IndicatorDef, Needs, Output, ParamSpec, Params, Placement};
use super::resample::{key, Tf};
use super::ta::{self, NA};

#[allow(clippy::too_many_arguments)]
const fn def(id: &'static str, name: &'static str, category: &'static str, params: &'static [ParamSpec], outputs: &'static [&'static str], placement: Placement,
             needs: Needs, definition: &'static str, first: &'static [usize], f: fn(&Bars, &Params) -> Output) -> IndicatorDef {
    IndicatorDef { id, name, category, params, outputs, placement, needs, definition, first, sparse: true, compute: Some(f), note: "" }
}
const PR: Placement = Placement::Price;
const PN: Placement = Placement::Pane;
const NO: Needs = Needs::NONE;
const VOL: Needs = Needs { volume: true, ..Needs::NONE };
const LATE: usize = usize::MAX;

fn map(b: &Bars, f: impl FnMut(usize) -> f64) -> Vec<f64> { (0..b.len()).map(f).collect() }
fn flag(x: bool) -> f64 { if x { 1. } else { 0. } }
fn body(b: &Bars, i: usize) -> f64 { b.close[i] - b.open[i] }
fn range(b: &Bars, i: usize) -> f64 { b.high[i] - b.low[i] }

// ---------------------------------------------------------------- candle size
const SRI: &[ParamSpec] = &[len("length", "Length", 20.), len("signal", "Signal length", 10.)];
const NRI: &[ParamSpec] = &[len("length", "Length", 14.), len("signal", "Signal length", 10.)];
fn shadow_rate_indicator(b: &Bars, prm: &Params) -> Output {
    let k = n(prm, "length");
    let (r, a) = (ta::sma(&map(b, |i| range(b, i)), k), ta::rma(&ta::tr(b, true), k));
    let sri = map(b, |i| if a[i] > 0. { 100. * r[i] / a[i] } else { NA });
    let sig = ta::sma(&sri, n(prm, "signal"));
    Ok(vec![sri, sig])
}
fn noise_rate(b: &Bars, prm: &Params) -> Output {
    let nri = ta::sma(&map(b, |i| 100. * range(b, i) / b.low[i] - 100. * body(b, i).abs() / b.open[i]), n(prm, "length"));
    let sig = ta::sma(&nri, n(prm, "signal"));
    Ok(vec![nri, sig])
}
const WICK: &[ParamSpec] = &[len("length", "Length", 5.), int("type", "Average (0 simple, 1 exponential)", 0., 0., 1.)];
fn wick_oscillator(b: &Bars, prm: &Params) -> Output {
    let avg = |x: Vec<f64>| if n(prm, "type") == 1 { ta::ema(&x, n(prm, "length")) } else { ta::sma(&x, n(prm, "length")) };
    let up = avg(map(b, |i| b.high[i] - b.open[i].max(b.close[i])));
    let dn: Vec<f64> = avg(map(b, |i| b.open[i].min(b.close[i]) - b.low[i])).iter().map(|x| -x).collect();
    let line = map(b, |i| up[i] + dn[i]);
    Ok(vec![up, dn, line])
}
fn cdl_judas(b: &Bars, _: &Params) -> Output {
    Ok(vec![map(b, |i| {
        if i == 0 { return 0.; }
        let (drop, r) = (-body(b, i - 1), range(b, i - 1));
        flag(drop > 0. && drop / r >= 0.60 && body(b, i) > 0. && body(b, i) < 0.55 * drop && b.open[i] - b.low[i] >= 0.70 * r && b.close[i] < b.open[i - 1])
    })])
}

// ---------------------------------------------------------------- point and figure columns and Renko bricks on a percentage grid
/// (box at or below the price, box at or above it, log size of a box): box k stands at exp(k × size).
fn boxes(c: f64, percent: f64) -> (i64, i64, f64) {
    let g = (percent / 100.).ln_1p();
    ((c.ln() / g + 1e-9).floor() as i64, (c.ln() / g - 1e-9).ceil() as i64, g)
}
#[derive(Clone, Copy)]
struct Col { x: bool, bot: i64, top: i64 }
impl Col {
    fn boxes(&self) -> f64 { (self.top - self.bot + 1) as f64 }
    fn end(&self) -> i64 { if self.x { self.top } else { self.bot } }
}
/// Builds the columns from the closes and calls `each` on every bar with all columns so far, the unfinished one last.
fn columns(b: &Bars, prm: &Params, mut each: impl FnMut(usize, &[Col])) {
    let (q, rev) = (p(prm, "percent"), n(prm, "reversal") as i64);
    let mut col: Vec<Col> = Vec::new();
    for (i, &c) in b.close.iter().enumerate() {
        if c > 0. {
            let (u, w, _) = boxes(c, q);
            match col.last_mut() {
                None => col.push(Col { x: true, bot: u, top: u }),
                Some(k) if k.x => if u > k.top { k.top = u } else if w <= k.top - rev { let top = k.top - 1; col.push(Col { x: false, bot: w, top }) },
                Some(k) => if w < k.bot { k.bot = w } else if u >= k.bot + rev { let bot = k.bot + 1; col.push(Col { x: true, bot, top: u }) },
            }
        }
        if !col.is_empty() { each(i, &col); }
    }
}
/// (X boxes, O boxes) of the last `k` columns.
fn tally(col: &[Col], k: usize) -> Option<(f64, f64)> {
    let w = &col[col.len().checked_sub(k)?..];
    let t = |x: bool| w.iter().filter(|c| c.x == x).map(Col::boxes).sum::<f64>();
    Some((t(true), t(false)))
}
const BOX: ParamSpec = real("percent", "Box size (%)", 0.25, 0.05, 50., 0.05);
const REV: ParamSpec = int("reversal", "Reversal (boxes)", 3., 1., 20.);
const COLS: ParamSpec = int("columns", "Columns", 20., 1., 200.);
const XOC: &[ParamSpec] = &[COLS, int("average", "Signal: average of (columns)", 10., 1., 200.), BOX, REV];
fn xo_count(b: &Bars, prm: &Params) -> Output {
    let (k, avg) = (n(prm, "columns"), n(prm, "average"));
    let (mut done, mut out): (Vec<f64>, _) = (Vec::new(), vec![vec![NA; b.len()]; 2]);
    let at = |c: &[Col]| tally(c, k).map_or(NA, |(x, o)| x + o);
    columns(b, prm, |i, c| {
        while done.len() + 1 < c.len() { done.push(at(&c[..done.len() + 1])); }
        out[0][i] = at(c);
        if done.len() + 1 >= avg { out[1][i] = (done[done.len() + 1 - avg..].iter().sum::<f64>() + out[0][i]) / avg as f64; }
    });
    Ok(out)
}
fn xo_indicator(b: &Bars, prm: &Params) -> Output {
    let mut out = vec![vec![NA; b.len()]; 2];
    columns(b, prm, |i, c| if let Some((x, o)) = tally(c, n(prm, "columns")) { out[0][i] = x; out[1][i] = o; });
    Ok(out)
}
const TXO: &[ParamSpec] = &[int("short", "Short (columns)", 6., 1., 200.), int("medium", "Medium (columns)", 10., 1., 200.), int("long", "Long (columns)", 20., 1., 200.), BOX, REV];
fn triple_xo(b: &Bars, prm: &Params) -> Output {
    let k = ["short", "medium", "long"].map(|x| n(prm, x));
    let mut out = vec![vec![NA; b.len()]; 3];
    columns(b, prm, |i, c| for (o, k) in out.iter_mut().zip(k) { if let Some((x, y)) = tally(c, k) { o[i] = x - y; } });
    Ok(out)
}
/// A running average that starts with the simple mean of its first n values (ta::rma, ta::ema), advanced one value at a time.
#[derive(Clone, Copy)]
struct Avg { n: f64, alpha: f64, seen: f64, v: f64 }
impl Avg {
    fn new(n: usize, alpha: f64) -> Self { Avg { n: n as f64, alpha, seen: 0., v: 0. } }
    fn add(mut self, x: f64) -> Self {
        if x.is_nan() { return self; }
        self.seen += 1.;
        if self.seen <= self.n { self.v += x / self.n; } else { self.v += self.alpha * (x - self.v); }
        self
    }
    fn get(&self) -> f64 { if self.seen >= self.n { self.v } else { NA } }
}
const XOS: &[ParamSpec] = &[len("length", "Length (columns)", 14.), len("signal", "Signal length (columns)", 9.), BOX, REV];
fn xo_strength(b: &Bars, prm: &Params) -> Output {
    let (k, s) = (n(prm, "length"), n(prm, "signal"));
    let step = |(g, l, e): (Avg, Avg, Avg), c: &Col| {
        let (g, l) = (g.add(if c.x { c.boxes() } else { 0. }), l.add(if c.x { 0. } else { c.boxes() }));
        let v = 100. * g.get() / (g.get() + l.get());
        ((g, l, e.add(v)), v)
    };
    let (mut st, mut done) = ((Avg::new(k, 1. / k as f64), Avg::new(k, 1. / k as f64), Avg::new(s, 2. / (s as f64 + 1.))), 0);
    let mut out = vec![vec![NA; b.len()]; 2];
    columns(b, prm, |i, c| {
        while done + 1 < c.len() { st = step(st, &c[done]).0; done += 1; }
        let (now, v) = step(st, &c[done]);
        out[0][i] = v;
        out[1][i] = now.2.get();
    });
    Ok(out)
}
const XOL: &[ParamSpec] = &[int("length", "Columns back", 6., 1., 200.), BOX, REV];
fn xo_line(b: &Bars, prm: &Params) -> Output {
    let (k, g) = (n(prm, "length"), boxes(1., p(prm, "percent")).2);
    let step = |last: Option<(bool, i64)>, c: &[Col], j: usize| {
        if j < k { return None; }
        let (e, back) = (c[j].end(), c[j - k].end());
        let up = if e == back { last?.0 } else { e > back };
        Some((up, match last { Some((was, line)) if was == up => if up { line.max(back) } else { line.min(back) }, _ => back }))
    };
    let (mut last, mut done) = (None, 0);
    let mut out = vec![vec![NA; b.len()]; 2];
    columns(b, prm, |i, c| {
        while done + 1 < c.len() { last = step(last, c, done); done += 1; }
        if let Some((up, line)) = step(last, c, done) { out[0][i] = (line as f64 * g).exp(); out[1][i] = if up { 1. } else { -1. }; }
    });
    Ok(out)
}
const TBR: &[ParamSpec] = &[int("short", "Short (bricks)", 40., 1., 2000.), int("medium", "Medium (bricks)", 80., 1., 2000.), int("long", "Long (bricks)", 100., 1., 2000.),
    real("percent", "Brick size (%)", 1., 0.05, 50., 0.05), int("reversal", "Reversal (bricks)", 2., 1., 20.)];
fn triple_brick(b: &Bars, prm: &Params) -> Output {
    let (k, q, rev) = (["short", "medium", "long"].map(|x| n(prm, x)), p(prm, "percent"), n(prm, "reversal") as i64);
    let mut net = vec![0i64]; // up minus down bricks after 0, 1, 2, ... bricks
    let (mut edge, mut up) = (None, true); // the top while rising, the bottom while falling
    let mut out = vec![vec![NA; b.len()]; 3];
    for i in 0..b.len() {
        if b.close[i] > 0. {
            let (u, w, _) = boxes(b.close[i], q);
            let e = edge.get_or_insert(u);
            let mut lay = |count: i64, s: i64| for _ in 0..count { net.push(net[net.len() - 1] + s); };
            if up && u > *e { lay(u - *e, 1); *e = u; }
            else if up && w <= *e - rev { lay(*e - 1 - w, -1); *e = w; up = false; }
            else if !up && w < *e { lay(*e - w, -1); *e = w; }
            else if !up && u >= *e + rev { lay(u - *e - 1, 1); *e = u; up = true; }
        }
        for (o, k) in out.iter_mut().zip(k) { if net.len() > k { o[i] = (net[net.len() - 1] - net[net.len() - 1 - k]) as f64; } }
    }
    Ok(out)
}

// ---------------------------------------------------------------- stops, levels and channels
fn super_swing_line(b: &Bars, prm: &Params) -> Output {
    let (k, c) = (p(prm, "percent") / 100., &b.close);
    let (mut up, mut line) = (true, NA);
    let mut out = vec![vec![NA; b.len()]; 2];
    for i in 0..b.len() {
        let (lo, hi) = (c[i] * (1. - k), c[i] * (1. + k));
        if up { if c[i] < line { up = false; line = hi } else { line = line.max(lo) } } else if c[i] > line { up = true; line = lo } else { line = line.min(hi) }
        out[0][i] = line;
        out[1][i] = if up { 1. } else { -1. };
    }
    Ok(out)
}
const XBR: &[ParamSpec] = &[int("bars", "Bars (inside bars not counted)", 3., 1., 100.), real("offset", "Distance beyond the bars (%)", 0., 0., 50., 0.01)];
fn xbar_trailing_stop(b: &Bars, prm: &Params) -> Output {
    let (k, off, h, l) = (n(prm, "bars"), p(prm, "offset") / 100., &b.high, &b.low);
    let mut out = vec![vec![NA; b.len()]; 2];
    let mut seen: Vec<usize> = Vec::new(); // bars that are not inside bars
    let (mut long, mut stop) = (true, NA);
    for i in 0..b.len() {
        if seen.len() >= k {
            let w = &seen[seen.len() - k..];
            let under = w.iter().map(|&j| l[j]).fold(f64::MAX, f64::min) * (1. - off);
            let over = w.iter().map(|&j| h[j]).fold(f64::MIN, f64::max) * (1. + off);
            stop = if long { under.max(stop) } else { over.min(stop) };
            if long && l[i] <= stop { long = false; stop = over } else if !long && h[i] >= stop { long = true; stop = under }
            out[0][i] = stop;
            out[1][i] = if long { 1. } else { -1. };
        }
        if i == 0 || h[i] > h[i - 1] || l[i] < l[i - 1] { seen.push(i); }
    }
    Ok(out)
}
const NSC: &[ParamSpec] = &[int("length", "Narrow bars", 15., 2., 200.), real("margin", "Margin around the bar", 1., 0., 1e9, 0.1), real("range", "Largest bar range", 1., 0., 1e9, 0.1),
    int("unit", "Unit (0 ATR(14) of the bar before, 1 points)", 0., 0., 1.)];
fn narrow_sideways_channel(b: &Bars, prm: &Params) -> Output {
    let (k, m, r, pts) = (n(prm, "length"), p(prm, "margin"), p(prm, "range"), n(prm, "unit") == 1);
    let (a, h, l) = (ta::rma(&ta::tr(b, true), 14), &b.high, &b.low);
    let mut out = vec![vec![NA; b.len()], vec![NA; b.len()], vec![0.; b.len()], vec![0.; b.len()]];
    let (mut last, mut up, mut dn) = (0, NA, NA);
    for i in 0..b.len() {
        let q = if pts { 1. } else if i > 0 { a[i - 1] } else { NA };
        if i > k && range(b, i) < r * q {
            let (mut x, mut y) = (0, 0);
            for j in i - k - 1..=i {
                let ok = j + 1 > last;
                if ok && h[j] < h[i] + m * q { x += 1 } else { x = 0; y = 0 }
                if ok && l[j] > l[i] - m * q { y += 1 } else { x = 0; y = 0 }
            }
            if x == k && y == k { up = h[i] + m * q; dn = l[i] - m * q; out[2][i] = 1.; last = i + 1; }
            out[3][i] = if h[i] > up && h[i - 1] <= up { 1. } else if l[i] < dn && l[i - 1] >= dn { -1. } else { 0. };
        }
        out[0][i] = up;
        out[1][i] = dn;
    }
    Ok(out)
}
const RAM: &[ParamSpec] = &[int("period", "Period (1 week, 2 month, 3 quarter, 4 year)", 2., 1., 4.)];
fn raman_sr_bands(b: &Bars, prm: &Params) -> Output {
    let tf = [Tf::W, Tf::M, Tf::Q, Tf::Y][n(prm, "period") - 1];
    let (mut at, mut hi, mut lo, mut now) = (None, NA, NA, [NA; 5]);
    let mut out = vec![vec![NA; b.len()]; 5];
    for i in 0..b.len() {
        let k = Some(key(&b.date[i], tf));
        if k != at {
            let (q, r) = ((hi + lo + b.close[i]) / 3., hi - lo);
            if at.is_some() { now = [q + r, 2. * q - lo, q, 2. * q - hi, q - r]; }
            (at, hi, lo) = (k, b.high[i], b.low[i]);
        } else { hi = hi.max(b.high[i]); lo = lo.min(b.low[i]); }
        for (o, x) in out.iter_mut().zip(now) { o[i] = x; }
    }
    Ok(out)
}
const PER: &[ParamSpec] = &[int("period", "Pivots of the previous (0 bar, 1 week, 2 month)", 0., 0., 2.), real("threshold", "Neutral zone around the average (points)", 0.0025, 0., 1e6, 0.0005)];
fn persons_pivots(b: &Bars, prm: &Params) -> Output {
    let (tf, t) = ([None, Some(Tf::W), Some(Tf::M)][n(prm, "period")], p(prm, "threshold"));
    let (mut at, mut cur, mut past, mut now) = (None, [NA; 3], Vec::<f64>::new(), [NA; 4]);
    let mut out = vec![vec![NA; b.len()]; 4];
    for i in 0..b.len() {
        let k = Some(tf.map_or(i as i64, |tf| key(&b.date[i], tf)));
        if k != at {
            if at.is_some() {
                let [h, l, c] = cur;
                let x = (h + l + c) / 3.;
                past.push(x);
                if let [.., u, v, w] = past[..] {
                    let avg = (u + v + w) / 3.;
                    let m = if x > avg + t { 1. } else if x < avg - t { -1. } else { 0. };
                    now = [x, if m < 0. { x - (h - l) } else { 2. * x - h }, if m > 0. { x + (h - l) } else { 2. * x - l }, m];
                }
            }
            (at, cur) = (k, [b.high[i], b.low[i], b.close[i]]);
        } else { cur = [cur[0].max(b.high[i]), cur[1].min(b.low[i]), b.close[i]]; }
        for (o, x) in out.iter_mut().zip(now) { o[i] = x; }
    }
    Ok(out)
}
const KEYS: &[ParamSpec] = &[int("anchor", "Period (0 day, 1 week, 2 month)", 0., 0., 2.), int("rows", "Rows", 100., 2., 500.), real("value_area_pct", "Value area %", 70., 1., 100., 1.)];
fn auto_key_levels(b: &Bars, prm: &Params) -> Output {
    let m = b.minutes.as_deref().ok_or_else(|| "needs intraday data".to_string())?;
    let tf = [Tf::D, Tf::W, Tf::M][n(prm, "anchor")];
    let (mut at, mut held, mut now, mut prev) = (None, Vec::new(), [NA; 3], [NA; 3]);
    let mut out = vec![vec![NA; b.len()]; 6];
    for i in 0..b.len() {
        let g = Some(key(&b.date[i], tf));
        if g != at { at = g; held.clear(); prev = now; now = [NA; 3]; }
        if let Some(d) = &m.volume()[i] {
            held.extend(d.c.iter().map(|x| (x.l * d.k, x.h * d.k, x.v)));
            now = super::x_intra::profile(&held, n(prm, "rows"), p(prm, "value_area_pct"), 1.).unwrap_or([NA; 3]);
        }
        for (o, x) in out.iter_mut().zip(now.into_iter().chain(prev)) { o[i] = x; }
    }
    Ok(out)
}

// ---------------------------------------------------------------- swings of different size
/// One running swing: `start` = the last turning price, `ext` = its furthest price so far (on bar `at`), `prev` = the finished leg before it.
#[derive(Clone)]
struct Swing { dir: f64, start: f64, ext: f64, at: usize, prev: (f64, f64), turns: [Option<usize>; 2], level: f64, hold: bool }
impl Swing {
    /// `hold`: the price that turns the swing may only come closer while the swing runs.
    fn new(hold: bool) -> Self { Swing { dir: 0., start: NA, ext: NA, at: 0, prev: (0., 0.), turns: [None; 2], level: NA, hold } }
    fn begin(&mut self, up: bool, start: f64, b: &Bars, i: usize) { (self.dir, self.start, self.ext, self.at) = (if up { 1. } else { -1. }, start, if up { b.high[i] } else { b.low[i] }, i); }
    fn extend(&mut self, b: &Bars, i: usize) {
        let x = if self.dir > 0. { b.high[i] } else { b.low[i] };
        if (x - self.ext) * self.dir > 0. { self.ext = x; self.at = i; }
    }
    fn turn(&mut self, b: &Bars, i: usize) {
        self.extend(b, i);
        self.prev = (self.start, self.ext);
        self.turns = [self.turns[1], Some(self.at)];
        self.level = NA;
        self.begin(self.dir < 0., self.ext, b, i);
    }
    /// Size of the latest leg in direction `dir`.
    fn leg(&self, dir: f64) -> f64 { if self.dir == dir { (self.ext - self.start).abs() } else { (self.prev.1 - self.prev.0).abs() } }
    /// One bar against the extremes of the bars before it, `f` beyond which the swing turns.
    fn step(&mut self, b: &Bars, i: usize, hh: f64, ll: f64, f: f64) {
        if hh.is_nan() { return; }
        if self.dir == 0. {
            if b.high[i] > hh { self.begin(true, ll, b, i) } else if b.low[i] < ll { self.begin(false, hh, b, i) }
            return;
        }
        let up = self.dir > 0.;
        let now = if up { ll - f } else { hh + f };
        self.level = if !self.hold { now } else if up { now.max(self.level) } else { now.min(self.level) };
        if if up { b.low[i] < self.level } else { b.high[i] > self.level } { self.turn(b, i) } else { self.extend(b, i) }
    }
}
/// (highest high, lowest low) of the `k` bars before each bar.
fn before(b: &Bars, k: usize) -> Vec<(f64, f64)> {
    let (h, l) = (ta::highest(&b.high, k), ta::lowest(&b.low, k));
    (0..b.len()).map(|i| if i == 0 { (NA, NA) } else { (h[i - 1], l[i - 1]) }).collect()
}
const SW: [ParamSpec; 4] = [int("initial", "Initial swing (bars)", 3., 1., 500.), int("mid", "Mid swing (bars)", 5., 1., 500.), int("final", "Final swing (bars)", 18., 1., 500.),
    real("filter", "Extra distance to turn (% of the smaller swing)", 10., 0., 100., 1.)];
const HART: &[ParamSpec] = &SW;
fn hart_swing_chart(b: &Bars, prm: &Params) -> Output {
    let (w, k) = (["initial", "mid", "final"].map(|x| before(b, n(prm, x))), p(prm, "filter") / 100.);
    let mut s = [(); 3].map(|_| Swing::new(false));
    let mut out = vec![vec![NA; b.len()]; 6];
    for i in 0..b.len() {
        for j in [2, 1, 0] { // the larger swings use the Initial swing as it stood on the bar before
            let f = if j == 0 { 0. } else { k * s[0].leg(s[j].dir) };
            s[j].step(b, i, w[j][i].0, w[j][i].1, f);
            if s[j].dir != 0. { out[j][i] = s[j].dir; out[j + 3][i] = s[j].start; }
        }
    }
    Ok(out)
}
const BSV: &[ParamSpec] = &[int("swing", "Swing (0 initial, 1 mid, 2 final)", 2., 0., 2.), SW[0], SW[1], SW[2], SW[3]];
fn barros_swing_average_volume(b: &Bars, prm: &Params) -> Output {
    let v = b.volume.as_ref().ok_or_else(|| "needs volume".to_string())?;
    let (w, k, pick) = (["initial", "mid", "final"].map(|x| before(b, n(prm, x))), p(prm, "filter") / 100., n(prm, "swing") + 1);
    let mut s = [(); 4].map(|_| Swing::new(true)); // the one-bar swing, then initial, mid and final
    let mut wide: Option<(f64, f64)> = None; // high and low of an outside bar that has not been broken yet
    let mut sum = vec![(0., 0.)]; // running volume and number of bars that have one
    let mut out = vec![vec![NA; b.len()]; 3];
    for i in 0..b.len() {
        let l = sum[i];
        sum.push(if v[i].is_nan() { l } else { (l.0 + v[i], l.1 + 1.) });
        for j in [3, 2, 1] {
            let f = k * s[j - 1].leg(s[j].dir);
            s[j].step(b, i, w[j - 1][i].0, w[j - 1][i].1, f);
        }
        if i > 0 {
            let (h, l) = wide.unwrap_or((b.high[i - 1], b.low[i - 1]));
            let (hi, lo) = (b.high[i] > h, b.low[i] < l);
            if hi && lo { wide = Some((b.high[i], b.low[i])); } else if hi || lo { wide = None; }
            let one = &mut s[0];
            if hi == lo { if one.dir != 0. { one.extend(b, i); } }
            else if one.dir == 0. { one.begin(hi, if hi { b.low[i - 1] } else { b.high[i - 1] }, b, i) }
            else if hi == (one.dir > 0.) { one.extend(b, i) } else { one.turn(b, i) }
        }
        let mean = |a: usize, z: usize| (sum[z + 1].0 - sum[a + 1].0) / (sum[z + 1].1 - sum[a + 1].1); // bars after a up to z
        let [older, last] = s[pick].turns;
        if let Some(z) = last { out[0][i] = mean(z, i); if let Some(a) = older { out[1][i] = mean(a, z); } }
        if s[pick].dir != 0. { out[2][i] = s[pick].dir; }
    }
    Ok(out)
}

// ---------------------------------------------------------------- momentum and gaps
fn relative_range_index(b: &Bars, prm: &Params) -> Output {
    let (h, l, c, k) = (&b.high, &b.low, &b.close, n(prm, "length"));
    let mv = |i: usize| (h[i] - h[i - 2], l[i] - l[i - 2]);
    let num = ta::sma(&map(b, |i| {
        if i < 8 { return NA; }
        let a = h[i] >= l[i - 5] || h[i] >= l[i - 6] || h[i - 2] >= c[i - 7] || h[i - 2] >= c[i - 8];
        let z = l[i] <= h[i - 5] || l[i] <= h[i - 6] || l[i - 2] <= c[i - 7] || l[i - 2] <= c[i - 8];
        if a && z { mv(i).0 + mv(i).1 } else { 0. }
    }), k);
    let den = ta::sma(&map(b, |i| if i < 8 { NA } else { mv(i).0.abs() + mv(i).1.abs() }), k);
    Ok(vec![map(b, |i| if den[i] > 0. { 100. * num[i] / den[i] } else { NA })])
}
const DIV: &[ParamSpec] = &[int("strength", "Pivot: bars on each side", 5., 1., 100.), len("rsi_length", "RSI length", 10.)];
fn divergence_index(b: &Bars, prm: &Params) -> Output {
    let (k, r) = (n(prm, "strength"), super::x_tvc::rsi(&b.close, n(prm, "rsi_length")));
    let side = |x: &[f64], high: bool| {
        let pv = super::price::pivots(x, k, k, high);
        let grow = |t: [f64; 4], i: usize| [t[0].max(x[i]), t[1].min(x[i]), t[2].max(r[i]), t[3].min(r[i])];
        const FRESH: [f64; 4] = [f64::MIN, f64::MAX, f64::MIN, f64::MAX];
        let (mut t, mut last, mut v): (_, Option<(f64, f64)>, f64) = (FRESH, None, NA); // highest and lowest price and RSI since the last pivot
        map(b, |i| {
            if r[i].is_nan() { return NA; }
            if !pv[i].is_nan() && !r[i - k].is_nan() {
                let (x1, r1) = (pv[i], r[i - k]);
                if let Some((x0, r0)) = last {
                    if t[0] > t[1] && t[2] > t[3] {
                        let d = (x1 - x0) / (t[0] - t[1]) - (r1 - r0) / (t[2] - t[3]);
                        v = 50. * if high { d } else { -d };
                    }
                }
                last = Some((x1, r1));
                t = (i - k..=i).fold(FRESH, grow);
            } else { t = grow(t, i); }
            v
        })
    };
    Ok(vec![side(&b.high, true), side(&b.low, false)])
}
const GAP: &[ParamSpec] = &[int("days", "Bars before the gap", 3., 1., 100.), real("consol", "Smallest move (average ranges)", 2.25, 0., 100., 0.05),
    real("final_range", "Range of the last bar (average ranges)", 1., 0., 100., 0.05), real("gap", "Smallest gap (ranges of the last bar)", 0.2, 0., 100., 0.05)];
fn gap_and_reverse(b: &Bars, prm: &Params) -> Output {
    let (k, idx, fin, gap) = (n(prm, "days"), p(prm, "consol"), p(prm, "final_range"), p(prm, "gap"));
    let (t, o, h, l, c) = (ta::tr(b, true), &b.open, &b.high, &b.low, &b.close);
    let mut out = vec![vec![NA; b.len()]; 3];
    for i in k + 1..b.len() {
        let w = i - k..i;
        let atr = t[w.clone()].iter().sum::<f64>() / k as f64;
        let top = w.clone().map(|j| h[j].max(c[j - 1])).fold(f64::MIN, f64::max);
        let low = w.map(|j| l[j].min(c[j - 1])).fold(f64::MAX, f64::min);
        let (y, move_) = (i - 1, c[i - 1] - c[i - k - 1]);
        let ext = if (top - low) / atr >= idx && t[y] >= fin * atr && move_ != 0. { move_.signum() } else { 0. };
        out[0][i] = 0.;
        out[2][i] = ext;
        if ext > 0. && o[i] > h[y] && o[i] - h[y] >= gap * t[y] && l[i] <= h[y] { out[0][i] = -1.; out[1][i] = h[y]; }
        if ext < 0. && o[i] < l[y] && l[y] - o[i] >= gap * t[y] && h[i] >= l[y] { out[0][i] = 1.; out[1][i] = l[y]; }
    }
    Ok(out)
}

const DS: &str = "Drawings & display";
const PF: &str = "Price functions";
pub const DEFS: &[IndicatorDef] = &[
    def("shadow_rate_indicator", "Shadow Rate Indicator (SRI)", "Momentum", SRI, &["sri", "signal"], PN, NO,
        "Definedge publishes no equation; this rule was worked out from the owner's charts and gives their printed values. sri = 100 × the 20-bar average of high − low ÷ Wilder's 20-bar average true range. signal = its 10-bar simple average. Near 100 = candles without gaps, lower = part of the movement happens as gaps between bars",
        &[19, 28], shadow_rate_indicator),
    def("noise_rate", "Noise Rate Indicator", "Statistics", NRI, &["nri", "signal"], PN, NO,
        "Definedge publishes no equation; this rule was worked out from the owner's chart and gives its printed values. For every bar: (high − low) ÷ low in %, minus |close − open| ÷ open in % (the chart does not settle which price each part is divided by). nri = the 14-bar simple average, signal = the 10-bar simple average of nri. High = long shadows and small bodies",
        &[13, 22], noise_rate),
    def("wick_oscillator", "Wick Oscillator (TrendSpider)", "Momentum", WICK, &["upper", "lower", "line"], PN, NO,
        "TrendSpider's text: upper = the 5-bar average of the upper wick (high − the higher of open and close), lower = minus the 5-bar average of the lower wick, line = upper + lower, so above zero = longer upper wicks. TrendSpider does not name the average; simple is our choice, exponential can be selected. In price points",
        &[4, 4, 4], wick_oscillator),
    def("cdl_judas", "Judas Candle (zero-sdo, community version)", "Candlestick patterns", &[], &["signal"], PN, NO,
        "Community version by zero-sdo (MetaTrader 5); no official definition was found. signal 1 on a rising candle after a falling one when: the falling body is at least 60% of its range; the rising body is smaller than 55% of the falling body; the lower wick of the rising candle is at least 70% of the falling candle's range; and the close stays below the falling candle's open. There is no bearish version",
        &[0], cdl_judas),
    def("xo_count", "XO Count (Prashant Shah)", PF, XOC, &["count", "signal"], PN, NO,
        "Definedge text, checked against the owner's chart: count = all X and O boxes in the last 20 point and figure columns, the running column included. signal = the average count of the last 10 columns. High = tall columns = volatile. Columns: daily closes, boxes of 0.25% on a percentage grid, 3-box reversal, as on the owner's chart. The running column can still grow; a past value never changes",
        &[LATE, LATE], xo_count),
    def("xo_indicator", "XO Indicator (Prashant Shah)", PF, &[COLS, BOX, REV], &["x", "o"], PN, NO,
        "Definedge text, checked against the owner's chart: x = X boxes and o = O boxes in the last 20 point and figure columns, the running column included. x above o = more rising than falling boxes. Columns: daily closes, boxes of 0.25% on a percentage grid, 3-box reversal",
        &[LATE, LATE], xo_indicator),
    def("xo_line", "XO Line (Prashant Shah)", PF, XOL, &["line", "direction"], PR, NO,
        "Definedge publishes no equation; this rule was worked out from the owner's chart, where it fits all 56 readable columns. Compare the end of the running point and figure column with the end of the column 6 back: higher = up (direction 1), lower = down (−1). On a change of direction the line starts at the end of the column 6 back; while up it only rises to a higher such end, while down it only falls to a lower one. Our choice: if both ends are equal, the direction stays. Columns: daily closes, 0.25% boxes, 3-box reversal",
        &[LATE, LATE], xo_line),
    def("xo_strength", "XO Strength (Prashant Shah)", PF, XOS, &["strength", "signal"], PN, NO,
        "Definedge publishes no equation; this rule was worked out from the owner's chart and gives its printed values. An RSI on point and figure columns: an X column counts its boxes as gain, an O column as loss; both are smoothed with Wilder's 14-column average, strength = 100 × gain ÷ (gain + loss). signal = the 9-column exponential average. Columns: daily closes, 0.25% boxes, 3-box reversal, the running column included",
        &[LATE, LATE], xo_strength),
    def("triple_xo", "Triple XO (Prashant Shah)", "Trend", TXO, &["short", "medium", "long"], PN, NO,
        "Definedge text, checked against the owner's chart: X boxes minus O boxes in the last 6, 10 and 20 point and figure columns, the running column included. Definedge reads the short line above the other two as bullish, below both as strongly bearish. Columns: daily closes, 0.25% boxes, 3-box reversal",
        &[LATE, LATE, LATE], triple_xo),
    def("triple_brick", "Triple Brick (Prashant Shah)", "Trend", TBR, &["short", "medium", "long"], PN, NO,
        "Definedge text, checked against the owner's chart: rising minus falling Renko bricks among the last 40, 80 and 100 bricks. Definedge reads the short line above the other two as bullish, below both as strongly bearish. Bricks: daily closes, 1% on a percentage grid, 2-brick reversal",
        &[LATE, LATE, LATE], triple_brick),
    def("relative_range_index", "Relative Range Index", "Volatility", &[len("length", "Length", 6.)], &["rri"], PN, NO,
        "thinkorswim names this study but shows no code; its description matches Thomas DeMark's Range Expansion Index, which is calculated here with thinkorswim's length of 6. Move = (high − high 2 bars ago) + (low − low 2 bars ago); it counts only if today's high reaches the low of 5 or 6 bars ago, or the high 2 bars ago the close of 7 or 8 bars ago, and the lows do the same from above (against the highs, and the closes). rri = 100 × sum of the counted moves ÷ sum of all moves without sign, −100 to 100. It comes near, but does not equal, the one value thinkorswim prints (9.46 against 10.25)",
        &[13], relative_range_index),
    def("super_swing_line", "Super Swing Line", "Trend", &[real("percent", "Percent", 3., 0.1, 50., 0.1)], &["line", "direction"], PR, NO,
        "Definedge publishes no equation; this rule was worked out from the owner's chart. A trailing stop on the close: while up, the line is the highest value so far of close − 3%; while down, the lowest value so far of close + 3%. A close beyond the line of the bar before turns it, and the line starts again on the other side on the same bar. Our choice: the first bar starts as up. direction 1 = up, −1 = down",
        &[0, 0], super_swing_line),
    def("narrow_sideways_channel", "Narrow Sideways Channel (Omega Research)", "Bands & channels", NSC, &["upper", "lower", "new", "breakout"], PR, NO,
        "Omega Research's 1997 code: when a run of exactly 15 bars lies within a margin around the high and low of a narrow last bar, a channel starts: upper = that high + margin, lower = that low − margin. new 1 = found today. breakout 1 = a narrow bar's high passes upper, −1 = its low passes lower. The code uses 3 points for both the margin and the largest bar range, which fits only one price level; our adaptation uses 1 × ATR(14) of the bar before for both (points can be selected with unit 1). As in the code, the run counts only when the bar before it fell out at the low side or belongs to the channel before. The code draws the channel back over the 15 bars; here it counts from the day it is known. It is rare: 5 to 12 times in 20 to 30 years on daily bars",
        &[LATE, LATE, 0, 0], narrow_sideways_channel),
    def("barros_swing_average_volume", "Barros Swing Average Volume", "Volume", BSV, &["current", "previous", "direction"], PN, VOL,
        "Average volume per bar inside Ray Barros's swings (swing rules: Barros; volume tool: Optuma). current = since the last turning point, previous = the swing before it. Swings of 3, 5 and 18 bars are nested: an up swing starts when the high passes the highest high of the previous 3, 5 or 18 bars by more than 10% of the last leg of the next smaller swing, a down swing in the same way (the leg that runs in the direction that ends); while a swing runs, the price that turns it may only come closer. The source also wants the Mid swing to turn with the weekly and the Final swing with the monthly one-bar swing; it does not say how a week or month still running counts, so that rule is left out and those turns can come later. Our choices: the Final swing is shown first, the bar of the turning point belongs to the swing it ends, and there is no value before the first turn",
        &[LATE, LATE, LATE], barros_swing_average_volume),
    def("raman_sr_bands", "Raman Support & Resistance Bands", PF, RAM, &["r2", "r1", "pivot", "s1", "s2"], PR, NO,
        "Ed Raman's bands (Optuma). The formula is not printed; it was worked out from the four prices of Optuma's one sample, which it gives exactly. Our reading: calendar months, other periods in the same way. Pivot P = (high + low of the previous month + close of the first day of this month) ÷ 3; r1 = 2P − low, r2 = P + (high − low), s1 = 2P − high, s2 = P − (high − low). The levels stay for the whole month and are known at the close of its first day",
        &[LATE, LATE, LATE, LATE, LATE], raman_sr_bands),
    def("hart_swing_chart", "Hart Swing Chart", PF, HART, &["initial", "mid", "final", "initial_point", "mid_point", "final_point"], PR, NO,
        "Joseph Hart's three swings (Optuma), worked out from its text and example chart. Initial: turns up when the high passes the highest high of the previous 3 bars, down when the low passes the lowest low. Mid and Final do the same with 5 and 18 bars, but the price must pass by a further 10% of the Initial swing's latest leg in the direction that ends. 1 = up, −1 = down; the points = the price where the running swing began. The page leaves open which leg gives the 10%; ours fits its example chart except for one swing in autumn 2015. Our choices: the first direction comes from the first break, and a bar that breaks both sides turns the swing once",
        &[LATE, LATE, LATE, LATE, LATE, LATE], hart_swing_chart),
    def("xbar_trailing_stop", "X-Bar Trailing Stop (Beck)", "Trend", XBR, &["stop", "direction"], PR, NO,
        "Ross Beck's stop (Optuma), partly read from its chart: for a long trade the lowest low of the previous 3 bars, for a short trade the highest high; inside bars are not counted. The source adds a fixed 0.010 to the price; ours is a percentage, 0 at first. Our choices: the stop only moves in the direction of the trade, the first trade is long, touching the stop is enough, and the trade then turns to the other side on the same bar. direction 1 = long, −1 = short",
        &[LATE, LATE], xbar_trailing_stop),
    def("divergence_index", "Divergence Index (Storz)", "Momentum", DIV, &["peak", "trough"], PN, NO,
        "Matt Storz's index from the code in Stocks & Commodities, January 1996. At each new pivot high (not lower than the 5 bars before, higher than the 5 bars after): peak = 50 × (change of price from the last pivot high ÷ the price range since then − change of RSI(10) ÷ the RSI range since then). trough is the mirror image on pivot lows. High values = the price made a new extreme that the RSI did not confirm. The value is known 5 bars after the pivot and stays until the next one",
        &[LATE, LATE], divergence_index),
    def("gap_and_reverse", "Gap and Reverse", PF, GAP, &["signal", "price", "extension"], PR, NO,
        "TradeStation's description with its defaults. The last 3 bars together moved at least 2.25 average true ranges and the true range of the last bar is at least 1; today opens beyond that bar in the direction of the move, by at least 20% of its true range, and then comes back to its high (low). signal −1 = reversal down after a rise, 1 = reversal up after a fall; price = the level that triggers it. TradeStation leaves parts open; our choices: extension = direction of the close over those 3 bars, the gap is measured from the high (low), and touching the level is enough",
        &[4, LATE, 4], gap_and_reverse),
    def("persons_pivots", "Persons Pivots", PF, PER, &["pivot", "support", "resistance", "market"], PR, NO,
        "John Person's pivots with thinkorswim's rules: pivot P = (high + low + close) ÷ 3 of the previous bar, week or month. market 1 (bullish) = P above the average of the last three pivots by more than 0.0025, −1 = below by more than that, else 0. Bullish shows S1 and R2, bearish S2 and R1, neutral S1 and R1. The 0.0025 is in price points as in the source (one copy applies it to high + low + close, a third of ours on the pivot), so at stock and index prices neutral is rare. thinkorswim reads the next bar for the period change; ours uses finished periods only",
        &[3, 3, 3, 3], persons_pivots),
    def("auto_key_levels", "Auto key levels (Anuban, community version)", DS, KEYS, &["poc", "vah", "val", "previous_poc", "previous_vah", "previous_val"], PR, Needs { intraday: true, ..Needs::NONE },
        "Community version after Auto Key Levels by Anuban (TradingView), built from the method described there; the code is protected. Volume profile of the current day, week or month so far, and of the one before: 100 rows between low and high, each candle's volume spread evenly over its range. poc = the row with the most volume, vah and val = top and bottom of the area around it: row by row, the side with more volume is added until at least 70% of the volume is inside. Our choices: a candle counts in each row by the part of its range that lies there, equal sides are added together, and poc is the middle of its row. Needs candles inside the day; an index uses the volume of its futures",
        &[LATE, LATE, LATE, LATE, LATE, LATE], auto_key_levels),
];
/// (id, platform names, AmiBroker names): the rows of the placeholders these entries replace.
pub const SOURCES: &[(&str, &str, &str)] = &[
    ("shadow_rate_indicator", "Definedge: Shadow Rate Indicator (rule worked out from its chart)", ""),
    ("noise_rate", "Definedge: Noise Rate Indicator (rule worked out from its chart)", ""),
    ("wick_oscillator", "TrendSpider: Wick Oscillator", ""),
    ("cdl_judas", "MetaTrader 5 (community): Judas Candle by zero-sdo", ""),
    ("xo_count", "Prashant Shah / Definedge: XO Count", ""),
    ("xo_indicator", "Prashant Shah / Definedge: XO Indicator", ""),
    ("xo_line", "Prashant Shah / Definedge: XO Line (rule worked out from its chart)", ""),
    ("xo_strength", "Prashant Shah / Definedge: XO Strength (rule worked out from its chart)", ""),
    ("triple_xo", "Prashant Shah / Definedge: Triple XO", ""),
    ("triple_brick", "Prashant Shah / Definedge: Triple Brick", ""),
    ("relative_range_index", "thinkorswim: RelativeRangeIndex", ""),
    ("super_swing_line", "Definedge: Super Swing Line (rule worked out from its chart)", ""),
    ("narrow_sideways_channel", "MultiCharts: Narrow Sideways Channel (Omega Research, 1997)", ""),
    ("barros_swing_average_volume", "Optuma: Barros Swing Average Volume", ""),
    ("raman_sr_bands", "Optuma: Raman Support & Resistance Bands", ""),
    ("hart_swing_chart", "Optuma: Hart Swings", ""),
    ("xbar_trailing_stop", "Optuma: X-Bar Trailing Stop (Ross Beck)", ""),
    ("divergence_index", "MultiCharts / Stocks & Commodities 1996: Divergence Index (Matt Storz)", ""),
    ("gap_and_reverse", "TradeStation: Gap & Reverse Up / Dn", ""),
    ("persons_pivots", "thinkorswim: PersonsPivots", ""),
    ("auto_key_levels", "TradingView (community): Auto Key Levels by Anuban", ""),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab::testdata::{assert_series, close_eq, closes, from_ohlc, go, walk};
    const N: f64 = NA;
    /// Closes that stand exactly on box k of a 50% grid.
    fn grid(k: &[i32]) -> Bars { closes(&k.iter().map(|&k| 1.5f64.powi(k)).collect::<Vec<_>>()) }

    #[test] fn candle_size_measures() {
        let b = from_ohlc(&[(10., 12., 8., 11.)]);
        let one = [("length", 1.), ("signal", 1.)];
        assert_series(&go("shadow_rate_indicator", &b, &one)[0], &[100.]);
        assert_series(&go("noise_rate", &b, &one)[0], &[40.]); // 4/8 − 1/10
        let o = go("wick_oscillator", &from_ohlc(&[(10., 13., 9., 11.)]), &[("length", 1.)]);
        assert_eq!((o[0][0], o[1][0], o[2][0]), (2., -1., 1.));
        // falling body 7 of range 10; rising body 3 (< 3.85), lower wick 7, close 6 below the open 9
        let judas = |c: f64| go("cdl_judas", &from_ohlc(&[(9., 10., 0., 2.), (3., 6., -4., c)]), &[])[0][1];
        assert_eq!((judas(6.), judas(7.), judas(2.)), (1., 0., 0.));
    }
    #[test] fn columns_are_counted_with_the_running_one() {
        // boxes: X 0..3 (4), O 2..0 (3), X 1..3 (3), then X 1..4 (4)
        let b = grid(&[0, 3, 0, 3, 4]);
        let with = |id: &str, kv: &[(&str, f64)]| go(id, &b, &[kv, &[("percent", 50.)]].concat());
        let o = with("xo_indicator", &[("columns", 2.)]);
        assert_series(&o[0], &[N, N, 4., 3., 4.]); assert_series(&o[1], &[N, N, 3., 3., 3.]);
        let o = with("xo_count", &[("columns", 1.), ("average", 2.)]);
        assert_series(&o[0], &[1., 4., 3., 3., 4.]); assert_series(&o[1], &[N, N, 3.5, 3., 3.5]);
        let o = with("triple_xo", &[("short", 1.), ("medium", 2.), ("long", 3.)]);
        assert_series(&o[1], &[N, N, 1., 0., 1.]); assert_series(&o[2], &[N, N, N, 4., 5.]);
        let o = with("xo_line", &[("length", 1.)]);
        assert_series(&o[0], &[N, N, 3.375, 1., 1.]); assert_series(&o[1], &[N, N, -1., 1., 1.]);
        let o = with("xo_strength", &[("length", 2.), ("signal", 1.)]);
        assert_series(&o[0], &[N, N, 200. / 3.5, 250. / 3.25, 300. / 3.75]);
    }
    #[test] fn bricks_need_two_boxes_to_turn() {
        let o = go("triple_brick", &grid(&[0, 2, 1, 0, 2]), &[("short", 1.), ("medium", 2.), ("long", 3.), ("percent", 50.)]);
        assert_series(&o[0], &[N, 1., 1., -1., 1.]); assert_series(&o[1], &[N, 2., 2., 0., 0.]); assert_series(&o[2], &[N, N, N, 1., 1.]);
    }
    #[test] fn stops_turn_on_the_same_bar() {
        let o = go("super_swing_line", &closes(&[100., 110., 106., 100., 104.]), &[]);
        assert_series(&o[0], &[97., 106.7, 109.18, 103., 100.88]); assert_series(&o[1], &[1., 1., -1., -1., 1.]);
        // bar 3 is an inside bar: it does not count for bars 4 and 5
        let r = |h: f64, l: f64| (l, h, l, h);
        let o = go("xbar_trailing_stop", &from_ohlc(&[r(10., 9.), r(11., 10.), r(12., 11.), r(11.5, 11.2), r(12., 9.5), r(12.5, 11.)]), &[("bars", 2.)]);
        assert_series(&o[0], &[N, N, 9., 10., 12., 9.5]); assert_series(&o[1], &[N, N, 1., 1., -1., 1.]);
    }
    #[test] fn narrow_channel_needs_exactly_the_run() {
        let r = |h: f64, l: f64| (l, h, l, h);
        let b = from_ohlc(&[r(20., 5.), r(20., 5.), r(10.5, 9.5), r(10.5, 9.5), r(12., 11.)]);
        let o = go("narrow_sideways_channel", &b, &[("length", 2.), ("range", 2.), ("unit", 1.)]);
        assert_series(&o[0], &[N, N, N, 11.5, 11.5]); assert_series(&o[1], &[N, N, N, 8.5, 8.5]);
        assert_series(&o[2], &[0., 0., 0., 1., 0.]); assert_series(&o[3], &[0., 0., 0., 0., 1.]);
    }
    #[test] fn period_levels() {
        // Optuma's sample: MSFT, 2 March 2020
        let mut b = from_ohlc(&[(170., 190.70, 152., 160.), (172.79, 172.79, 172.79, 172.79)]);
        b.date = vec!["2020-02-28".into(), "2020-03-02".into()];
        let o = go("raman_sr_bands", &b, &[]);
        for (k, x) in [(1, 191.66), (0, 210.53), (3, 152.96), (4, 133.13)] { assert!((o[k][1] - x).abs() < 0.01, "{k} {}", o[k][1]); assert!(o[k][0].is_nan()); }
        let o = go("persons_pivots", &from_ohlc(&[(9., 10., 8., 9.), (11., 12., 10., 11.), (13., 14., 12., 13.), (1., 1., 1., 1.)]), &[]);
        assert_eq!([o[0][3], o[1][3], o[2][3], o[3][3]], [13., 12., 15., 1.]);
        assert!(o[0][2].is_nan());
    }
    #[test] fn larger_swings_need_the_extra_distance() {
        // the first leg is 2 long, so the Mid swing asks for 0.2 more than the Initial one
        let o = go("hart_swing_chart", &closes(&[10., 12., 11.9, 11.6]), &[("initial", 1.), ("mid", 1.), ("final", 1.)]);
        assert_series(&o[0], &[N, 1., -1., -1.]); assert_series(&o[1], &[N, 1., 1., -1.]); assert_series(&o[4], &[N, 10., 10., 12.]);
        let mut b = closes(&[10., 12., 11., 13.]);
        b.volume = Some(vec![1., 2., 3., 4.]);
        let o = go("barros_swing_average_volume", &b, &[("swing", 0.), ("initial", 1.), ("filter", 0.)]);
        assert_series(&o[0], &[N, N, 3., 4.]); assert_series(&o[1], &[N, N, N, 3.]); assert_series(&o[2], &[N, 1., -1., 1.]);
    }
    #[test] fn momentum_and_gap_rules() {
        let b = walk(300, 7, false);
        assert_series(&go("relative_range_index", &b, &[])[0], &go("range_expansion_index", &b, &[("length", 6.)])[0]);
        // pivot highs 3 and 5 while the RSI is 100 at both; range since the first pivot 5 − 2
        let o = go("divergence_index", &closes(&[1., 3., 2., 5., 4.]), &[("strength", 1.), ("rsi_length", 1.)]);
        assert!(o[0][3].is_nan() && close_eq(o[0][4], 100. / 3.) && o[1][4].is_nan());
        let gap = |open: f64| go("gap_and_reverse", &from_ohlc(&[(10., 10., 10., 10.), (10., 14., 10., 14.), (open, 16., 13., 15.)]), &[("days", 1.), ("consol", 1.)]);
        let o = gap(15.);
        assert_eq!((o[0][2], o[1][2], o[2][2]), (-1., 14., 1.));
        assert_eq!(gap(14.5)[0][2], 0.);
    }
    #[test] fn the_value_area_reaches_its_share() {
        // rows of 40, 35 and 25: the area grows past 70% instead of stopping before it
        let got = crate::lab::x_intra::profile(&[(100., 101., 40.), (101., 102., 35.), (102., 103., 25.)], 3, 70., 1.).unwrap();
        assert_eq!(got, [100.5, 102., 100.]);
    }
    #[test] fn a_candle_on_a_row_edge_counts_for_the_row_above() {
        let k = 10524. / 10648.25; // the futures of 5 November 2018, scaled to the index
        for j in 0..100 {
            let x = (10600. + 0.6 * j as f64) * k;
            let got = crate::lab::x_intra::profile(&[(10600. * k, 10600. * k, 1.), (10660. * k, 10660. * k, 1.), (x, x, 5.)], 100, 70., 1.).unwrap();
            assert!((got[0] - (10600. + 0.6 * (j as f64 + 0.5)) * k).abs() < 1e-6, "row {j}: {}", got[0]);
        }
    }
}
