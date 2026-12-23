//! Indicators read from the candles inside the day (minutes.rs), one value per daily bar, known at that day's close (or at the
//! chosen time of day). TradingView's own rules where it publishes them; otherwise the platform named in the definition.
use super::bars::Bars;
use super::catalogue::{int, len, n, p, real, IndicatorDef, Needs, Output, ParamSpec, Params, Placement};
use super::minutes::{Candle, Minutes, Session};
use super::resample::{key, Tf};
use super::ta::{self, NA};
use super::x_orderflow::{poc, value_area};

const ID: Needs = Needs { intraday: true, ..Needs::NONE };
const CAT: &str = "Intraday & order flow";
const PR: Placement = Placement::Price;
const PN: Placement = Placement::Pane;
const fn def(id: &'static str, name: &'static str, params: &'static [ParamSpec], outputs: &'static [&'static str], placement: Placement,
             definition: &'static str, f: fn(&Bars, &Params) -> Output) -> IndicatorDef {
    // where the first value falls depends on the ticker's intraday file
    const NONE_YET: &[usize] = &[usize::MAX; 7];
    IndicatorDef { id, name, category: CAT, params, outputs, placement, needs: ID, definition, first: NONE_YET.split_at(outputs.len()).0, sparse: true, compute: Some(f), note: "" }
}
const TICK: f64 = 0.05;
const TOL: f64 = 1e-7;

fn mins(b: &Bars) -> Result<&Minutes, String> { b.minutes.as_deref().ok_or_else(|| "needs intraday data".to_string()) }
/// HHMM → minutes after midnight.
fn hhmm(x: f64) -> i32 { let x = x as i32; x / 100 * 60 + (x % 100).min(59) }
/// The candles finished by the time `until`.
fn upto(s: &Session, step: i32, until: i32) -> &[Candle] { &s.c[..s.c.partition_point(|c| c.t + step <= until)] }
fn hl(c: &[Candle]) -> (f64, f64) { c.iter().fold((f64::MIN, f64::MAX), |(h, l), x| (h.max(x.h), l.min(x.l))) }
fn sum(c: &[Candle]) -> f64 { c.iter().map(|x| x.v).sum() }
/// One candle per `size` minutes, counted from minute `from`.
fn group(c: &[Candle], from: i32, size: i32) -> Vec<Candle> {
    let mut out: Vec<Candle> = Vec::new();
    for x in c {
        let t = from + (x.t - from).div_euclid(size) * size;
        match out.last_mut() {
            Some(g) if g.t == t => { g.h = g.h.max(x.h); g.l = g.l.min(x.l); g.c = x.c; g.v += x.v; }
            _ => out.push(Candle { t, ..*x }),
        }
    }
    out
}
/// `k` outputs filled day by day; a day whose closure gives None stays blank.
fn daily(len: usize, k: usize, mut f: impl FnMut(usize) -> Option<Vec<f64>>) -> Output {
    let mut out = vec![vec![NA; len]; k];
    for i in 0..len { if let Some(v) = f(i) { for (o, x) in out.iter_mut().zip(v) { o[i] = x; } } }
    Ok(out)
}
/// TradingView's Up/Down Volume side of a candle: its body, else its move from the previous close, else the last side.
struct Side { s: f64, prev: f64 }
impl Side {
    fn new() -> Self { Side { s: 1., prev: NA } }
    fn of(&mut self, c: &Candle) -> f64 {
        if c.c > c.o { self.s = 1. } else if c.c < c.o { self.s = -1. } else if c.c > self.prev { self.s = 1. } else if c.c < self.prev { self.s = -1. }
        self.prev = c.c;
        self.s
    }
}

// ---------------------------------------------------------------- volume by time of day
const UNTIL: ParamSpec = int("until", "Time of day (HHMM, 1545 = whole session)", 1545., 916., 1545.);
const VWAP: &[ParamSpec] = &[int("anchor", "Anchor (0 session, 1 week, 2 month, 3 quarter, 4 year)", 0., 0., 4.), real("mult", "Bands multiplier", 1., 0., 20., 0.5), UNTIL];
fn vwap(b: &Bars, prm: &Params) -> Output {
    let (m, mult, until) = (mins(b)?, p(prm, "mult"), hhmm(p(prm, "until")));
    let tf = [Tf::D, Tf::W, Tf::M, Tf::Q, Tf::Y][n(prm, "anchor")];
    let (mut at, mut s) = (None, [0.; 3]);
    let add = |s: [f64; 3], c: &[Candle], k: f64| c.iter().fold(s, |s, x| { let q = (x.h + x.l + x.c) / 3. * k; [s[0] + x.v, s[1] + x.v * q, s[2] + x.v * q * q] });
    daily(b.len(), 3, |i| {
        let d = m.volume()[i].as_ref()?;
        let g = Some(key(&b.date[i], tf));
        if g != at { at = g; s = [0.; 3]; }
        let c = upto(d, m.step, until);
        let now = add(s, c, d.k);
        s = add(s, &d.c, d.k);
        if c.is_empty() || !(now[0] > 0.) { return None; }
        let w = now[1] / now[0];
        let sd = (now[2] / now[0] - w * w).max(0.).sqrt();
        Some(vec![w, w + mult * sd, w - mult * sd])
    })
}
fn net_volume(b: &Bars, _: &Params) -> Output {
    let (m, mut side) = (mins(b)?, Side::new());
    daily(b.len(), 1, |i| Some(vec![group(&m.volume()[i].as_ref()?.c, 0, 5).iter().map(|c| side.of(c) * c.v).sum()]))
}
fn volume_24h(b: &Bars, _: &Params) -> Output {
    let (m, mut q) = (mins(b)?, std::collections::VecDeque::new());
    daily(b.len(), 1, |i| {
        let d = m.volume()[i].as_ref()?;
        for c in group(&d.c, 0, 5) {
            let t = d.day * 1440 + c.t as i64;
            q.push_back((t, c.c * c.v));
            while q.len() > 1 && t - q[0].0 >= 1440 { q.pop_front(); }
        }
        Some(vec![q.iter().map(|x| x.1).sum()])
    })
}
fn cumulative_daily_volume(b: &Bars, prm: &Params) -> Output {
    let (m, until) = (mins(b)?, hhmm(p(prm, "until")));
    daily(b.len(), 1, |i| { let c = upto(m.volume()[i].as_ref()?, m.step, until); (!c.is_empty()).then(|| vec![sum(c)]) })
}
/// (volume now, average of the previous `length` sessions at the same time after the open): TradingView's ta.relativeVolume.
fn at_time(b: &Bars, prm: &Params, cumulative: bool) -> Result<Vec<Option<(f64, f64)>>, String> {
    let (m, length, until) = (mins(b)?, n(prm, "length"), hhmm(p(prm, "until")));
    let take = |c: &[Candle]| if cumulative { sum(c) } else { c.last().map_or(0., |x| x.v) };
    let mut past: std::collections::VecDeque<&Session> = Default::default();
    Ok((0..b.len()).map(|i| {
        let d = m.volume()[i].as_ref()?;
        let c = upto(d, m.step, until);
        let out = (!c.is_empty() && past.len() == length).then(|| {
            let off = c[c.len() - 1].t - d.c[0].t;
            let mean = past.iter().map(|s| take(&s.c[..s.c.partition_point(|x| x.t <= s.c[0].t + off)])).sum::<f64>() / length as f64;
            (take(c), mean)
        });
        past.push_back(d);
        if past.len() > length { past.pop_front(); }
        out
    }).collect())
}
const RVOL: &[ParamSpec] = &[len("length", "Length (sessions)", 10.), int("mode", "Calculation (0 cumulative, 1 one candle)", 0., 0., 1.), UNTIL];
fn rvol_at_time(b: &Bars, prm: &Params) -> Output {
    let r = at_time(b, prm, p(prm, "mode") == 0.)?;
    daily(b.len(), 1, |i| r[i].filter(|x| x.1 > 0.).map(|x| vec![x.0 / x.1]))
}
fn projected_volume_at_time(b: &Bars, prm: &Params) -> Output {
    let r = at_time(b, prm, true)?;
    daily(b.len(), 1, |i| r[i].map(|x| vec![x.1]))
}
const PAV: &[ParamSpec] = &[int("length", "Lookback (sessions)", 30., 5., 100.), ParamSpec { default: 1230., ..UNTIL }];
fn projected_aggregate_volume(b: &Bars, prm: &Params) -> Output {
    let (m, length, until) = (mins(b)?, n(prm, "length"), hhmm(p(prm, "until")));
    let mut past: std::collections::VecDeque<Vec<f64>> = Default::default(); // cumulative volume after 0, 1, 2, ... candles
    daily(b.len(), 1, |i| {
        let d = m.volume()[i].as_ref()?;
        let c = upto(d, m.step, until);
        let out = (!c.is_empty() && past.len() >= 5).then(|| {
            let mut counts: Vec<f64> = past.iter().map(|x| (x.len() - 1) as f64).collect();
            counts.sort_by(f64::total_cmp);
            let h = counts.len() / 2;
            let med = if counts.len() % 2 == 1 { counts[h] } else { (counts[h - 1] + counts[h]) / 2. };
            let e = (c.len() as f64 / med).min(1.);
            let f: Vec<f64> = past.iter().filter(|x| { let k = (x.len() - 1) as f64; k >= 0.9 * med && k <= 1.1 * med }).map(|x| {
                let at = e * (x.len() - 1) as f64;
                let j = at.floor() as usize;
                (x[j] + (at - j as f64) * (x[(j + 1).min(x.len() - 1)] - x[j])) / x[x.len() - 1]
            }).collect();
            vec![if f.is_empty() { NA } else { sum(c) / (f.iter().sum::<f64>() / f.len() as f64).max(0.0001) }]
        });
        let cum: Vec<f64> = std::iter::once(0.).chain(d.c.iter().scan(0., |s, x| { *s += x.v; Some(*s) })).collect();
        if cum[cum.len() - 1] > 0. { past.push_back(cum); }
        if past.len() > length { past.pop_front(); }
        out
    })
}

// ---------------------------------------------------------------- parts of the session
fn opening_range(b: &Bars, prm: &Params) -> Output {
    let (m, minutes) = (mins(b)?, n(prm, "minutes") as i32);
    daily(b.len(), 2, |i| {
        let d = m.price[i].as_ref()?;
        let c = upto(d, m.step, d.c[0].t + minutes);
        let (h, l) = hl(c);
        (!c.is_empty()).then(|| vec![h * d.k, l * d.k])
    })
}
const SESSION: &[ParamSpec] = &[int("start", "Session start (HHMM)", 915., 915., 1529.), int("end", "Session end (HHMM)", 1530., 916., 1530.)];
fn trading_sessions(b: &Bars, prm: &Params) -> Output {
    let (m, a, z) = (mins(b)?, hhmm(p(prm, "start")), hhmm(p(prm, "end")));
    daily(b.len(), 6, |i| {
        let d = m.price[i].as_ref()?;
        let c = upto(d, m.step, z);
        let c = &c[c.partition_point(|x| x.t < a)..];
        let ((h, l), k) = (hl(c), d.k);
        (!c.is_empty()).then(|| vec![c[0].o * k, h * k, l * k, c[c.len() - 1].c * k, c.iter().map(|x| x.c).sum::<f64>() / c.len() as f64 * k, (h - l) * k])
    })
}
const SMI: &[ParamSpec] = &[int("rule", "Rule (0 Hays: first and last part of the day; 1 HPotter's TradingView script)", 0., 0., 1.), int("first", "First minutes (rule 0)", 30., 5., 180.),
    int("last", "Last minutes (rule 0)", 60., 5., 180.), len("length", "Average length", 18.)];
fn smart_money_index(b: &Bars, prm: &Params) -> Output {
    let (m, rule, first, last, length) = (mins(b)?, p(prm, "rule"), n(prm, "first") as i32, n(prm, "last") as i32, n(prm, "length"));
    let (mut s, mut seen) = (rule, Vec::new()); // the script's nz(previous, 1); Hays' index starts at 0
    daily(b.len(), 2, |i| {
        let d = m.price[i].as_ref()?;
        let (open, close) = (d.c[0].o, d.c[d.c.len() - 1]);
        s += if rule == 0. {
            let a = upto(d, m.step, d.c[0].t + first).last()?.c;
            let z = upto(d, m.step, close.t + m.step - last).last()?.c;
            (close.c - z - (a - open)) * d.k
        } else {
            let g = group(&d.c, d.c[0].t, 60);
            let g = g[g.len() - 1];
            b.close[i] - b.open[i] + (g.o - g.c) * d.k
        };
        seen.push(s);
        let avg = if seen.len() >= length { seen[seen.len() - length..].iter().sum::<f64>() / length as f64 } else { NA };
        Some(vec![s, avg])
    })
}
fn rotation_factor(b: &Bars, prm: &Params) -> Output {
    let (m, period) = (mins(b)?, n(prm, "period") as i32);
    let sign = |x: f64| if x > 0. { 1. } else if x < 0. { -1. } else { 0. };
    daily(b.len(), 1, |i| { let d = m.price[i].as_ref()?; Some(vec![group(&d.c, d.c[0].t, period).windows(2).map(|w| sign(w[1].h - w[0].h) + sign(w[1].l - w[0].l)).sum()]) })
}
fn rob_booker_intraday_pivots(b: &Bars, prm: &Params) -> Output {
    let (m, period) = (mins(b)?, n(prm, "period") as i32);
    let mut level = NA;
    daily(b.len(), 3, |i| {
        let d = m.price[i].as_ref()?;
        let (mut pivot, mut missed) = (NA, NA);
        for g in group(&d.c, d.c[0].t, period) {
            pivot = level;
            if g.l * d.k > pivot + TOL || g.h * d.k < pivot - TOL { missed = pivot; }
            level = (g.h + g.l + g.c) / 3. * d.k;
        }
        Some(vec![pivot, level, missed])
    })
}

// ---------------------------------------------------------------- profiles
const TPO: &[ParamSpec] = &[int("block", "Block size (minutes)", 30., 5., 240.), int("row_ticks", "Row size (ticks of 0.05; 0 = TradingView's Auto)", 0., 0., 1_000_000.),
    real("value_area_pct", "Value area %", 70., 1., 100., 1.)];
fn market_profile_tpo(b: &Bars, prm: &Params) -> Output {
    let (m, block, ticks, pct) = (mins(b)?, n(prm, "block") as i32, p(prm, "row_ticks"), p(prm, "value_area_pct"));
    let mut all: Vec<(f64, f64)> = Vec::new();
    daily(b.len(), 5, |i| {
        let d = m.price[i].as_ref()?;
        let today = group(&d.c, d.c[0].t, block);
        all.extend(today.iter().map(|g| (g.h * d.k, g.l * d.k)));
        let ib = hl(upto(d, m.step, d.c[0].t + 60));
        let t = if ticks > 0. { ticks } else {
            if all.len() < 300 { return Some(vec![NA, NA, NA, ib.0 * d.k, ib.1 * d.k]); }
            let (h, l) = all[all.len() - 300..].iter().fold((f64::MIN, f64::MAX), |(h, l), x| (h.max(x.0), l.min(x.1)));
            let r = (h - l) / TICK / 80.;
            let inc = if r < 1. { 1. } else if r <= 100. { 5. } else if r <= 1000. { 50. } else if r <= 10_000. { 500. } else { 5000. };
            ((r / inc).round() * inc).max(1.)
        };
        let step = t * TICK;
        let row = |x: f64| (x / step + 1e-9).floor() as i64;
        let blocks = &all[all.len() - today.len()..];
        let lo = blocks.iter().map(|x| row(x.1)).min()?;
        let hi = blocks.iter().map(|x| row(x.0)).max()?;
        if hi - lo > 200_000 { return None; } // a one-tick row on a very high price: too fine to draw
        let mut v = vec![0.; (hi - lo + 1) as usize];
        for x in blocks { for r in row(x.1)..=row(x.0) { v[(r - lo) as usize] += 1.; } }
        let pc = poc(&v)?;
        let (target, mut acc, mut l, mut h) = (v.iter().sum::<f64>() * pct / 100., v[pc], pc, pc);
        while acc < target && (l > 0 || h + 1 < v.len()) {
            let up = l == 0 || (h + 1 < v.len() && (v[h + 1] > v[l - 1] || (v[h + 1] == v[l - 1] && h + 1 - pc <= pc - (l - 1))));
            if up { h += 1; acc += v[h]; } else { l -= 1; acc += v[l]; }
        }
        let at = |r: usize| (lo + r as i64) as f64 * step;
        Some(vec![at(pc) + step / 2., at(h + 1), at(l), ib.0 * d.k, ib.1 * d.k])
    })
}
const DEVELOPING: &[ParamSpec] = &[int("anchor", "Profile of (0 session, 1 week so far, 2 month so far)", 0., 0., 2.), int("rows", "Rows", 24., 2., 500.),
    real("value_area_pct", "Value area %", 70., 1., 100., 1.), UNTIL];
/// Volume profile of candles (low, high, volume), each spread evenly over its range: [POC, value area high, value area low]; `method` as in value_area.
pub(super) fn profile(now: &[(f64, f64, f64)], rows: usize, pct: f64, method: f64) -> Option<[f64; 3]> {
    let (lo, hi) = now.iter().fold((f64::MAX, f64::MIN), |(l, h), x| (l.min(x.0), h.max(x.1)));
    if now.is_empty() { return None; }
    if !(hi > lo) { return Some([lo; 3]); }
    let w = (hi - lo) / rows as f64;
    let mut v = vec![0.; rows];
    for &(l, h, q) in now {
        let r = |x: f64| (((x - lo) / w + 1e-9) as usize).min(rows - 1); // a price on a row's edge belongs to the row above, whatever the rounding
        if h > l { for j in r(l)..=r(h) {
            let (a, z) = (lo + j as f64 * w, lo + (j + 1) as f64 * w);
            v[j] += q * (h.min(z) - l.max(a)).max(0.) / (h - l);
        } } else { v[r(l)] += q; }
    }
    let pc = poc(&v)?;
    let (l, h) = value_area(&v, pc, pct, method);
    Some([lo + (pc as f64 + 0.5) * w, lo + (h + 1) as f64 * w, lo + l as f64 * w])
}
fn developing_value_area(b: &Bars, prm: &Params) -> Output {
    let (m, rows, pct, until) = (mins(b)?, n(prm, "rows"), p(prm, "value_area_pct"), hhmm(p(prm, "until")));
    let tf = [Tf::D, Tf::W, Tf::M][n(prm, "anchor")];
    let (mut at, mut held): (_, Vec<(f64, f64, f64)>) = (None, Vec::new()); // the period's candles: low, high, volume
    daily(b.len(), 3, |i| {
        let d = m.volume()[i].as_ref()?;
        let g = Some(key(&b.date[i], tf));
        if g != at { at = g; held.clear(); }
        let c = upto(d, m.step, until);
        let kept = held.len() + c.len();
        held.extend(d.c.iter().map(|x| (x.l * d.k, x.h * d.k, x.v)));
        if c.is_empty() { return None; }
        let now = &held[..kept];
        profile(now, rows, pct, 0.).map(|x| x.to_vec())
    })
}
fn true_bar_average(b: &Bars, _: &Params) -> Output {
    let m = mins(b)?;
    daily(b.len(), 1, |i| {
        let d = m.price[i].as_ref()?;
        let mut r: Vec<(f64, f64)> = d.c.iter().map(|x| (x.l, x.h)).collect();
        r.sort_by(|x, y| x.0.total_cmp(&y.0));
        let mut u: Vec<(f64, f64)> = Vec::new();
        for x in r { match u.last_mut() { Some(y) if x.0 <= y.1 => y.1 = y.1.max(x.1), _ => u.push(x) } }
        let size: f64 = u.iter().map(|x| x.1 - x.0).sum();
        let mid = |x: &(f64, f64)| (x.0 + x.1) / 2.;
        Some(vec![d.k * if size > 0. { u.iter().map(|x| (x.1 - x.0) * mid(x)).sum::<f64>() / size } else { u.iter().map(mid).sum::<f64>() / u.len() as f64 }])
    })
}

// ---------------------------------------------------------------- bars built from the price path
/// A bar under construction or completed; `s` is the size it opened with.
#[derive(Clone, Copy)]
struct Bar { o: f64, h: f64, l: f64, c: f64, s: f64, dir: f64 }
impl Bar {
    fn at(q: f64, s: f64) -> Self { Bar { o: q, h: q, l: q, c: q, s, dir: 0. } }
    fn add(&mut self, q: f64) { self.h = self.h.max(q); self.l = self.l.min(q); self.c = q; }
}
const MODE: ParamSpec = int("mode", "Size (0 % of the previous close, 1 points)", 0., 0., 1.);
const PERCENT: ParamSpec = real("percent", "Size (%, mode 0)", 0.25, 0.02, 50., 0.01);
const POINTS: ParamSpec = real("points", "Size (points, mode 1)", 10., 0.05, 1e6, 0.05);
const SIZE: &[ParamSpec] = &[MODE, PERCENT, POINTS];
const REVERSAL: &[ParamSpec] = &[MODE, PERCENT, POINTS, real("min_percent", "Minimum bar length (%, in the size's unit)", 0., 0., 50., 0.01)];
const FLEX: &[ParamSpec] = &[MODE, PERCENT, POINTS, real("trend_offset", "Trend offset (% of the bar)", 50., 0., 99., 1.), real("reversal_offset", "Reversal offset (% of the bar)", 50., 0., 99., 1.)];
const INVERSE: &[ParamSpec] = &[MODE, PERCENT, POINTS, real("trend", "Trend bar offset (% of the bar)", 100., 1., 500., 1.), real("reversal", "Reversal bar trigger (% of the bar)", 200., 2., 1000., 1.)];
const LAST: &[&str] = &["bar_open", "bar_high", "bar_low", "bar_close", "direction", "bars"];
fn size(b: &Bars, prm: &Params, i: usize) -> f64 {
    if p(prm, "mode") == 1. { return p(prm, "points"); }
    let c = if i == 0 { b.open[0] } else { b.close[i - 1] };
    ((p(prm, "percent") / 100. * c / TICK + 0.5 + TOL).floor() * TICK).max(TICK)
}
/// TradingView's assumed path inside a candle: open, the nearer extreme, the other one, close.
fn path(c: &Candle, k: f64) -> [f64; 4] {
    if c.h - c.o <= c.o - c.l + TOL { [c.o * k, c.h * k, c.l * k, c.c * k] } else { [c.o * k, c.l * k, c.h * k, c.c * k] }
}
/// Runs `day` over every session; it pushes completed bars, of which the last one and the day's count are the outputs.
fn built(b: &Bars, sessions: &[Option<Session>], mut day: impl FnMut(usize, &Session, &mut Vec<Bar>)) -> Output {
    let (mut done, mut last): (Vec<Bar>, Option<Bar>) = (Vec::new(), None);
    daily(b.len(), 6, |i| {
        done.clear();
        day(i, sessions[i].as_ref()?, &mut done);
        last = done.last().copied().or(last);
        let x = last?;
        Some(vec![x.o, x.h, x.l, x.c, x.dir, done.len() as f64])
    })
}
#[derive(Default)]
struct Range(Option<Bar>);
impl Range {
    /// `moving`: the price travelled from the last tick to q (every level in between traded); otherwise it jumped there.
    fn tick(&mut self, q: f64, moving: bool, s: f64, done: &mut Vec<Bar>) {
        loop {
            let Some(b) = &mut self.0 else { self.0 = Some(Bar::at(q, s)); return };
            let (up, dn) = (b.l + b.s, b.h - b.s);
            let end = if q >= up - TOL { b.dir = 1.; up } else if q <= dn + TOL { b.dir = -1.; dn } else { b.add(q); return };
            b.add(end);
            done.push(*b);
            *b = Bar::at(if moving { end } else { q }, s);
            if !moving { return; }
        }
    }
    fn session(&mut self, d: &Session, s: f64, done: &mut Vec<Bar>) {
        for c in &d.c { for (j, q) in path(c, d.k).into_iter().enumerate() { self.tick(q, j > 0, s, done); } }
    }
}
fn range_bars(b: &Bars, prm: &Params) -> Output {
    let mut r = Range::default();
    built(b, &mins(b)?.price, |i, d, done| r.session(d, size(b, prm, i), done))
}
fn range_bar_predictor(b: &Bars, prm: &Params) -> Output {
    let (m, mut r, mut done) = (mins(b)?, Range::default(), Vec::new());
    daily(b.len(), 2, |i| {
        done.clear();
        r.session(m.price[i].as_ref()?, size(b, prm, i), &mut done);
        r.0.map(|x| vec![x.l + x.s, x.h - x.s])
    })
}
const CCI: &[ParamSpec] = &[MODE, PERCENT, POINTS, ParamSpec { min: 2., ..len("length", "CCI length", 14.) }];
fn cci_predictor(b: &Bars, prm: &Params) -> Output {
    let (m, mut r, mut done, length) = (mins(b)?, Range::default(), Vec::new(), n(prm, "length"));
    daily(b.len(), 2, |i| {
        r.session(m.price[i].as_ref()?, size(b, prm, i), &mut done);
        if done.len() > length { done.drain(..done.len() - length); }
        let x = r.0?;
        if done.len() + 1 < length { return None; }
        let past: Vec<f64> = done[done.len() + 1 - length..].iter().map(|x| (x.h + x.l + x.c) / 3.).collect();
        let cci = |tp: f64| {
            let mean = (past.iter().sum::<f64>() + tp) / length as f64;
            let dev = (past.iter().map(|x| (x - mean).abs()).sum::<f64>() + (tp - mean).abs()) / length as f64;
            if dev > 0. { (tp - mean) / (0.015 * dev) } else { 0. }
        };
        Some(vec![cci((2. * (x.l + x.s) + x.l) / 3.), cci((2. * (x.h - x.s) + x.h) / 3.)])
    })
}
fn momentum_bars(b: &Bars, prm: &Params) -> Output {
    let mut cur: Option<Bar> = None;
    built(b, &mins(b)?.price, |i, d, done| {
        let s = size(b, prm, i);
        for c in &d.c {
            let q = c.c * d.k;
            loop {
                let Some(x) = &mut cur else { cur = Some(Bar::at(q, s)); break };
                let (up, dn) = (x.l + x.s, x.h - x.s);
                let (end, dir) = if q > up + TOL { (up, 1.) } else if q < dn - TOL { (dn, -1.) } else { x.add(q); break };
                x.add(end);
                x.dir = dir;
                done.push(*x);
                *x = Bar::at(end + dir * TICK, s);
            }
        }
    })
}
fn kase_bars(b: &Bars, prm: &Params) -> Output {
    let (mut cur, mut prev): (Option<Bar>, f64) = (None, NA);
    built(b, &mins(b)?.price, |i, d, done| {
        let s = size(b, prm, i);
        for q in d.c.iter().flat_map(|c| path(c, d.k)) {
            let x = cur.get_or_insert(Bar::at(q, s));
            x.add(q);
            if x.h.max(prev) - x.l.min(prev) >= x.s - TOL { // f64::max and min ignore the missing first close
                let from = if prev.is_nan() { x.o } else { prev };
                x.dir = if q > from { 1. } else if q < from { -1. } else { 0. };
                prev = q;
                done.push(*x);
                cur = None;
            }
        }
    })
}
fn reversal_bars(b: &Bars, prm: &Params) -> Output {
    let mut cur: Option<Bar> = None; // dir: +1 waits for a reversal from its high, −1 from its low, 0 either
    let least = p(prm, "min_percent") / if p(prm, "mode") == 0. { p(prm, "percent") } else { 100. };
    built(b, &mins(b)?.price, |i, d, done| {
        let s = size(b, prm, i);
        for c in &d.c { for (j, q) in path(c, d.k).into_iter().enumerate() {
            loop {
                let Some(x) = &mut cur else { cur = Some(Bar::at(q, s)); break };
                let need = least * x.s;
                let short = x.h - x.l < need - TOL;
                if short && j == 0 { x.add(q); } // a gap price still belongs to a bar below the minimum length
                // where the bar completes: the first price at which it has turned back by the size and has the minimum length
                let test = |from_high: bool| {
                    let long = x.h - x.l >= need - TOL;
                    if from_high {
                        let e = if long || j == 0 { x.h - x.s } else { (x.h - x.s).min(x.h - need) };
                        if q > e + TOL || (j == 0 && !long) { None } else { Some(if j == 0 { q } else { e.min(x.c) }) }
                    } else {
                        let e = if long || j == 0 { x.l + x.s } else { (x.l + x.s).max(x.l + need) };
                        if q < e - TOL || (j == 0 && !long) { None } else { Some(if j == 0 { q } else { e.max(x.c) }) }
                    }
                };
                let hit = if x.dir >= 0. { test(true).map(|e| (e, 1.)) } else { None };
                let hit = hit.or_else(|| if x.dir <= 0. { test(false).map(|e| (e, -1.)) } else { None });
                let Some((e, dir)) = hit else { x.add(q); break };
                if j > 0 { x.add(e); }
                x.dir = dir;
                done.push(*x);
                *x = Bar { dir: -dir, ..Bar::at(e, s) };
                if (e - q).abs() <= TOL { break; }
            }
        } }
    })
}
/// Renko bricks of size s: the next one completes `trend`·s beyond the last close, or `reversal`·s against it.
fn renko(b: &Bars, prm: &Params, trend: f64, reversal: f64) -> Output {
    let (mut c, mut dir) = (NA, 0.);
    built(b, &mins(b)?.price, |i, d, done| {
        let s = size(b, prm, i);
        for q in d.c.iter().flat_map(|c| path(c, d.k)) {
            if c.is_nan() { c = q; }
            loop {
                let step = |to: f64| s * if dir == 0. { 1. } else if dir == to { trend } else { reversal };
                let to = if q >= c + step(1.) - TOL { 1. } else if q <= c - step(-1.) + TOL { -1. } else { break };
                c += to * step(to);
                dir = to;
                let o = c - to * s;
                done.push(Bar { o, h: c.max(o), l: c.min(o), c, s, dir });
            }
        }
    })
}
fn flex_renko(b: &Bars, prm: &Params) -> Output { renko(b, prm, 1. - p(prm, "trend_offset") / 100., 2. - p(prm, "reversal_offset") / 100.) }
fn flex_renko_inverse(b: &Bars, prm: &Params) -> Output { renko(b, prm, p(prm, "trend") / 100., p(prm, "reversal") / 100.) }
/// Bars that end once they hold a share of the usual day's volume (`delta`: of its buying minus selling).
fn by_volume(b: &Bars, prm: &Params, delta: bool) -> Output {
    let (v, share) = (mins(b)?.volume(), p(prm, "percent") / 100.);
    let (mut days, mut cur, mut held, mut side): (Vec<f64>, Option<Bar>, f64, Side) = (Vec::new(), None, 0., Side::new());
    built(b, v, |_, d, done| {
        let usual = (days.len() >= 20).then(|| days[days.len() - 20..].iter().sum::<f64>() / 20. * share);
        days.push(sum(&d.c));
        for c in &d.c {
            let sign = side.of(c);
            let Some(q) = usual.filter(|q| *q > 0.) else { continue };
            let x = cur.get_or_insert_with(|| { held = 0.; Bar::at(c.o * d.k, q) });
            for z in [c.h, c.l, c.c] { x.add(z * d.k); }
            held += if delta { sign * c.v } else { c.v };
            if held.abs() >= x.s - TOL {
                let up = if delta { held } else { x.c - x.o };
                x.dir = if up > 0. { 1. } else if up < 0. { -1. } else { 0. };
                done.push(*x);
                cur = None;
            }
        }
    })
}
fn volume_bars(b: &Bars, prm: &Params) -> Output { by_volume(b, prm, false) }
fn delta_bars(b: &Bars, prm: &Params) -> Output { by_volume(b, prm, true) }

// ---------------------------------------------------------------- spread estimate from daily highs and lows
fn bid_ask_spread(b: &Bars, prm: &Params) -> Output {
    let q = 3. - 2. * std::f64::consts::SQRT_2;
    let s: Vec<f64> = (0..b.len()).map(|i| {
        if i == 0 { return NA; }
        let (h1, l1, c1, mut h, mut l) = (b.high[i - 1], b.low[i - 1], b.close[i - 1], b.high[i], b.low[i]);
        if c1 < l { h -= l - c1; l = c1; } else if c1 > h { l += c1 - h; h = c1; } // the overnight move is not spread
        let sq = |x: f64| x * x;
        let beta = sq((h1 / l1).ln()) + sq((h / l).ln());
        let gamma = sq((h.max(h1) / l.min(l1)).ln());
        let a = ((2. * beta).sqrt() - beta.sqrt()) / q - (gamma / q).sqrt();
        (2. * (a.exp() - 1.) / (1. + a.exp())).max(0.)
    }).collect();
    let pct: Vec<f64> = ta::sma(&s, n(prm, "length")).iter().map(|x| x * 100.).collect();
    let points = pct.iter().zip(&b.close).map(|(x, c)| x / 100. * c).collect();
    Ok(vec![pct, points])
}

pub const DEFS: &[IndicatorDef] = &[
    def("vwap", "VWAP", VWAP, &["vwap", "upper", "lower"], PR,
        "TradingView VWAP (built-in source): Σ hlc3 × volume ÷ Σ volume of the day's candles, restarted every session (default), week, month, quarter or year; bands = VWAP ± multiplier × the volume-weighted standard deviation. One value per day: at the close, or at the time of day you set. An index has no volume of its own: its nearest futures contract is used, moved to the index's level by the two 15:30 closes. TradingView's line on a daily chart is only each day's hlc3; ours is the intraday line's value", vwap),
    def("net_volume", "Net Volume", &[], &["net"], PN,
        "TradingView Net volume (built-in source): the day's 5-minute candles (TradingView's own choice on a daily chart), each candle's whole volume added when it closes above its open and subtracted when below; an unchanged candle follows its move from the previous close, else the previous side. An estimate, not trades; an index uses its nearest future", net_volume),
    def("volume_24h", "24-hour Volume", &[], &["turnover"], PN,
        "TradingView 24-hour volume (built-in source): Σ close × volume (money, not units) of the 5-minute candles in the 24 hours up to the day's last candle; on NSE that is the day's own trading. An index uses its nearest future", volume_24h),
    def("cumulative_daily_volume", "Cumulative Daily Volume", &[UNTIL], &["volume"], PN,
        "The volume traded from the open up to the time of day you set (the whole day at 1545: futures trade past 15:30). An index uses its nearest future", cumulative_daily_volume),
    def("rvol_at_time", "Relative Volume at Time", RVOL, &["ratio"], PN,
        "TradingView Relative volume at time (built-in source, ta.relativeVolume, anchor 1 day): volume from the open up to the chosen time ÷ the average volume of the previous 10 sessions up to the same time after their open; mode 1 compares only the one candle at that time. Above 1 = busier than usual. Blank until the full length of sessions exists. An index uses its nearest future", rvol_at_time),
    def("projected_volume_at_time", "Projected Volume at Time", &[len("length", "Length (sessions)", 10.), UNTIL], &["expected"], PN,
        "The volume normally traded by this time of day: the average cumulative volume of the previous sessions at the same time after the open (the denominator of TradingView's Relative volume at time). No platform publishes a rule under this exact name", projected_volume_at_time),
    def("projected_aggregate_volume", "Projected Aggregate Volume", PAV, &["projected"], PN,
        "The full day's volume expected from the volume so far, as in the open TradingView script Projected Volume (Intraperiod Estimate) by brzcap: volume up to the chosen time ÷ the average share of a day's volume that the previous 30 sessions had traded at that point (sessions within 10% of the usual number of candles; at least 5). The script reads the shares from 48 slices, ours from the candles. An index uses its nearest future", projected_aggregate_volume),
    def("opening_range", "Opening Range", &[int("minutes", "Minutes", 5., 5., 120.)], &["high", "low"], PR,
        "High and low of the session's first minutes (default 5, 09:15 to 09:20, as in the open TradingView script ORB by zzzcrypto123). Stocks have 5-minute candles, so their range uses whole multiples of 5", opening_range),
    def("trading_sessions", "Trading Sessions", SESSION, &["open", "high", "low", "close", "average", "range"], PR,
        "TradingView Trading sessions (built-in source) for a part of the day you choose, in Indian time (default the whole NSE session): its open, high, low, close, the average of its candle closes, and high − low. TradingView's Tokyo session is 0530 to 1130 in Indian time", trading_sessions),
    def("smart_money_index", "Smart Money Index", SMI, &["smi", "average"], PN,
        "Smart Money Index (Don Hays): previous value − the change over the first 30 minutes + the change over the last hour, starting from 0. Rule 1 is HPotter's open TradingView script, which differs from that description: previous value (from 1) + the day's close − open, minus the change over the last hourly candle. average = simple average, 18", smart_money_index),
    def("rotation_factor", "Rotation Factor", &[int("period", "Period (minutes)", 30., 5., 120.)], &["rotation"], PN,
        "Rotation Factor (Dalton, Mind Over Markets): over the session's half-hour periods, +1 for a higher and −1 for a lower high, and +1 for a higher and −1 for a lower low, than the previous period; summed over the day", rotation_factor),
    def("rob_booker_intraday_pivots", "Rob Booker Intraday Pivot Points", &[int("period", "Period (minutes: 60, 240 or 480)", 60., 30., 480.)], &["pivot", "next", "missed"], PR,
        "Rob Booker Intraday Pivot Points (TradingView help: pivots of 1-, 4- or 8-hour periods; a pivot that no candle touches during its period is a missed pivot, a price target). Level = (high + low + close) ÷ 3 of the previous period, the classic pivot; TradingView does not show the code of its version. pivot = the level of the day's last period, next = the level that applies after the close, missed = the day's latest untouched level", rob_booker_intraday_pivots),
    def("market_profile_tpo", "Market Profile (TPO)", TPO, &["poc", "vah", "val", "ib_high", "ib_low"], PR,
        "TradingView TPO (published rules): every 30-minute block puts one mark on each price row it traded in; POC = the row with most marks, value area = rows added one at a time from the POC, the fuller side first (equal: nearer the POC, then above) until 70% of the marks. Auto row size: the range of the last 300 blocks ÷ 80, rounded as TradingView does (it uses the 300 candles on your screen, so its rows can differ). ib_high and ib_low = the first hour's range. Equal POC rows: the one nearest the middle", market_profile_tpo),
    def("developing_value_area", "Developing POC / VAH / VAL (estimated)", DEVELOPING, &["poc", "vah", "val"], PR,
        "The volume profile as it stands at the close or at the time of day you set, for the session, the week so far or the month so far: 24 equal rows, value area 70% with TradingView's published rule. Estimated: each candle's volume is spread evenly over its own range. An index uses its nearest future, moved to the index's level", developing_value_area),
    def("true_bar_average", "True Bar Average (estimated)", &[], &["average"], PR,
        "Sierra Chart True Bar Average: the plain average of the price levels traded in the bar. Estimated: every level inside a candle's high and low counts as traded, so it differs from (high + low) ÷ 2 only when the price jumped over levels during the day", true_bar_average),
    def("range_bars", "Range bars", SIZE, LAST, PR,
        "Range chart (TradingView; Sierra Chart Range Per Bar): a bar ends as soon as its high − low reaches the size, at that price, and the next one opens there (after a price jump: at the new price; no phantom bars). Outputs: the last completed bar at the day's close, its direction, and how many bars completed that day. The path inside a candle is TradingView's assumption: open, the nearer extreme, the other extreme, close. Size: % of the previous close, or points", range_bars),
    def("reversal_bars", "Reversal bars", REVERSAL, LAST, PR,
        "Sierra Chart Reversal Bar: a new bar starts when the price turns back by the size from the bar's high or low (alternating after the first bar), once the bar has the minimum length. The bar ends and the next one opens at the reversal price (Sierra Chart does not state it). Outputs as in range_bars; direction +1 = the bar rose and reversed from its high", reversal_bars),
    def("momentum_bars", "Momentum bars", SIZE, LAST, PR,
        "TradeStation Momentum Bars (its help pages): built from closes; every bar has exactly the size, ends at its high or low when the size is exceeded, and the next opens one tick (0.05) beyond; gaps are filled with virtual bars. Outputs as in range_bars", momentum_bars),
    def("kase_bars", "Kase bars", SIZE, LAST, PR,
        "TradeStation Kase Bars (its help pages): a bar ends when its true range, counting the gap from the previous bar's close, reaches the target; only traded prices are used, so a jump gives a longer bar. The traded prices here are each candle's open, high, low and close. Outputs as in range_bars", kase_bars),
    def("flex_renko", "Flex Renko / Hybrid Renko", FLEX, LAST, PR,
        "Sierra Chart Flex Renko (BarSize-TrendOffset-ReversalOffset): the next brick opens inside the last one by the trend offset, or by the reversal offset when it turns. Defaults 50% and 50% = Hybrid Renko; 0 and 0 = classic Renko. Outputs as in range_bars, from the intraday price path", flex_renko),
    def("flex_renko_inverse", "Flex Renko Inverse", INVERSE, LAST, PR,
        "Sierra Chart Flex Renko Inverse: a brick in the trend closes the trend bar offset beyond the last close, a turning brick the reversal bar trigger against it. Defaults 100% and 200% of the bar = classic Renko. Outputs as in range_bars", flex_renko_inverse),
    def("volume_bars", "Volume bars", &[real("percent", "Volume per bar (% of a usual day)", 10., 0.5, 500., 0.5)], LAST, PR,
        "Volume bars (Sierra Chart Volume Per Bar, NinjaTrader, AmiBroker): a new bar after a set volume, here a share of the previous 20 sessions' average. Built from whole candles, so a bar can run a little over. Outputs as in range_bars; an index uses its nearest future", volume_bars),
    def("delta_bars", "Delta volume bars (estimated)", &[real("percent", "Buying minus selling per bar (% of a usual day's volume)", 2., 0.1, 100., 0.1)], LAST, PR,
        "Delta bars (Sierra Chart Delta Volume Per Bar, ATAS Delta): a new bar once buying − selling reaches a set amount, here a share of the previous 20 sessions' average volume. Estimated: each candle counts as all buying or all selling under TradingView's volume delta rule. direction +1 = buying. Outputs as in range_bars", delta_bars),
    def("range_bar_predictor", "Range Bar Predictor", SIZE, &["closes_up", "closes_down"], PR,
        "Sierra Chart Range Bar Predictor: the prices at which the range bar still forming at the day's close would complete upwards (its low + the size) and downwards (its high − the size)", range_bar_predictor),
    def("cci_predictor", "CCI Predictor (Sierra Chart)", CCI, &["proj_high", "proj_low"], PN,
        "Sierra Chart CCI Predictor on range bars: the CCI if the bar forming at the day's close completed at its high, with typical price (2(L + R) + L) ÷ 3, or at its low, (2(H − R) + H) ÷ 3", cci_predictor),
    IndicatorDef { id: "bid_ask_spread", name: "Bid-Ask Spread (estimated)", category: CAT, params: &[len("length", "Average (days)", 21.)], outputs: &["percent", "points"], placement: PN, needs: Needs::NONE,
        definition: "Corwin and Schultz (2012) spread estimate from two days' highs and lows, with their overnight adjustment and negative values set to 0, averaged over 21 days; points = percent of the close. An estimate for periods without recorded quotes: it reads too high on very liquid instruments (real NIFTY spreads are far smaller). Not the lab's spread id, which is price minus a second instrument",
        first: &[21, 21], sparse: false, compute: Some(bid_ask_spread), note: "" },
];
/// (id, platform names, AmiBroker names): one row per id in DEFS whose row is not in sources.rs.
pub const SOURCES: &[(&str, &str, &str)] = &[
    ("projected_aggregate_volume", "Projected Aggregate Volume (PAV)", ""),
    ("projected_volume_at_time", "Projected Volume at Time (PVAT)", ""),
    ("cumulative_daily_volume", "Cumulative Daily Volume", ""),
    ("smart_money_index", "Don Hays: Smart Money Index", ""),
    ("rotation_factor", "James Dalton (Mind Over Markets): Rotation Factor", ""),
    ("range_bar_predictor", "Sierra Chart: Range Bar Predictor", ""),
    ("bid_ask_spread", "Bid-Ask Spread", ""),
    ("cci_predictor", "Sierra Chart: CCI Predictor", ""),
    ("true_bar_average", "Sierra Chart: True Bar Average", ""),
    ("market_profile_tpo", "Sierra Chart / GoCharting: Market Profile (TPO)", ""),
    ("developing_value_area", "Session Volume Profile: Developing POC/VA", ""),
    ("range_bars", "TradingView: Range chart; AmiBroker: nR range intervals; Sierra Chart: Range Per Bar", ""),
    ("reversal_bars", "Sierra Chart: Reversal Bar; MotiveWave: Reversal; ATAS: Reversal", ""),
    ("momentum_bars", "TradeStation: Momentum Bar (.MBar)", ""),
    ("kase_bars", "TradeStation: Kase Bar (.KBar)", ""),
    ("flex_renko", "Sierra Chart: Flex Renko Bar; MotiveWave: Hybrid Renko", ""),
    ("flex_renko_inverse", "Sierra Chart: Flex Renko Inverse Settings", ""),
    ("volume_bars", "Sierra Chart: Volume Per Bar; NinjaTrader 8: Volume; AmiBroker: N-volume bars", ""),
    ("delta_bars", "Sierra Chart: Delta Volume Per Bar; ATAS: Delta", ""),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab::catalogue::{get, run};
    use crate::lab::minutes::align;
    use crate::lab::testdata::assert_series;

    fn day(i: usize) -> String { crate::lab::resample::civil(20_000 + i as i64) }
    /// Daily bars built from each day's candles (t, open, high, low, close, volume).
    fn bars(step: i32, days: &[&[(i32, f64, f64, f64, f64, f64)]]) -> Bars {
        let rows: Vec<crate::Row> = days.iter().enumerate().map(|(i, d)| crate::Row { ticker: "T".into(), date: day(i), open: d[0].1,
            high: d.iter().map(|x| x.2).fold(f64::MIN, f64::max), low: d.iter().map(|x| x.3).fold(f64::MAX, f64::min), close: d[d.len() - 1].4, volume: Some(d.iter().map(|x| x.5).sum()) }).collect();
        let mut b = Bars::from_rows(&rows);
        let c = days.iter().enumerate().map(|(i, d)| (20_000 + i as i64, d.iter().map(|x| Candle { t: x.0, o: x.1, h: x.2, l: x.3, c: x.4, v: x.5 }).collect())).collect();
        b.minutes = Some(std::sync::Arc::new(align(&b, step, c, None)));
        b
    }
    fn go(id: &str, b: &Bars, kv: &[(&str, f64)]) -> Vec<Vec<f64>> { run(&get(id).unwrap(), b, &kv.iter().map(|(k, v)| (k.to_string(), *v)).collect()).unwrap() }
    const N: f64 = NA;
    const A: &[(i32, f64, f64, f64, f64, f64)] = &[(555, 10., 12., 9., 12., 100.), (560, 12., 13., 11., 11., 300.)];
    const B: &[(i32, f64, f64, f64, f64, f64)] = &[(555, 11., 11., 10., 11., 50.), (560, 11., 14., 11., 14., 150.)];

    #[test] fn volume_family_by_hand() {
        let b = bars(5, &[A, B]);
        // A: hlc3 11 × 100 and 35/3 × 300 → 11.5; the 0920 value is the first candle's
        let o = go("vwap", &b, &[]);
        assert_series(&o[0], &[11.5, (32. / 3. * 50. + 13. * 150.) / 200.]);
        assert!((o[1][0] - 11.5 - (1f64 / 12.).sqrt()).abs() < 1e-9); // deviations 0.5 (¼ of the volume) and 1/6 (¾)
        assert_series(&go("vwap", &b, &[("until", 920.)])[0], &[11., 32. / 3.]);
        assert_series(&go("net_volume", &b, &[])[0], &[-200., 100.]); // 100 − 300; the unchanged first candle keeps the last side: −50 + 150
        assert_series(&go("volume_24h", &b, &[])[0], &[12. * 100. + 11. * 300., 11. * 50. + 14. * 150.]); // yesterday's 0920 candle is 24 h old: out
        assert_series(&go("cumulative_daily_volume", &b, &[("until", 920.)])[0], &[100., 50.]);
        assert_series(&go("rvol_at_time", &b, &[("length", 1.)])[0], &[N, 0.5]);
        assert_series(&go("rvol_at_time", &b, &[("length", 1.), ("mode", 1.), ("until", 920.)])[0], &[N, 0.5]);
        assert_series(&go("projected_volume_at_time", &b, &[("length", 1.), ("until", 920.)])[0], &[N, 100.]);
        let six = bars(5, &[A, A, A, A, A, B]);
        assert_series(&go("projected_aggregate_volume", &six, &[("until", 920.)])[0], &[N, N, N, N, N, 200.]); // a quarter is usually done: 50 ÷ 0.25
    }
    #[test] fn session_parts_by_hand() {
        let b = bars(5, &[A, B]);
        let o = go("opening_range", &b, &[]);
        assert_series(&o[0], &[12., 11.]); assert_series(&o[1], &[9., 10.]);
        let o = go("trading_sessions", &b, &[("start", 920.)]);
        assert_series(&o[0], &[12., 11.]); assert_series(&o[4], &[11., 14.]); assert_series(&o[5], &[2., 3.]);
        let o = go("smart_money_index", &b, &[("first", 5.), ("last", 5.), ("length", 2.)]);
        assert_series(&o[0], &[-3., 0.]); // −(12 − 10) + (11 − 12); then −0 + 3
        assert_series(&o[1], &[N, -1.5]);
        assert_series(&go("smart_money_index", &b, &[("rule", 1.)])[0], &[1., 1.]); // one hourly candle a day: the terms cancel
        assert_series(&go("rotation_factor", &b, &[("period", 5.)])[0], &[2., 2.]);
        let o = go("rob_booker_intraday_pivots", &b, &[("period", 30.)]);
        assert_series(&o[0], &[N, 11.]); assert_series(&o[1], &[11., 13. - 1. / 3.]); assert_series(&o[2], &[N, N]);
        assert_series(&go("true_bar_average", &b, &[])[0], &[11., 12.]);
    }
    #[test] fn profiles_by_hand() {
        let b = bars(5, &[A]);
        // rows of 1: block 1 marks 9-12, block 2 marks 11-13 → counts 1 1 2 2 1; the row 11 is the middle one
        let o = go("market_profile_tpo", &b, &[("block", 5.), ("row_ticks", 20.), ("value_area_pct", 50.)]);
        assert_eq!([o[0][0], o[1][0], o[2][0], o[3][0], o[4][0]], [11.5, 13., 11., 13., 9.]);
        // 2 rows over 9-13: the first candle puts 2/3 of 100 below 11, the second all of 300 above
        let o = go("developing_value_area", &b, &[("rows", 2.)]);
        assert_eq!([o[0][0], o[1][0], o[2][0]], [12., 13., 11.]);
    }
    #[test] fn price_path_bars_by_hand() {
        const P: &[(&str, f64)] = &[("mode", 1.), ("points", 2.)];
        // path 10 9 12 12 (low first) | 12 13 11 11 (high first)
        let b = bars(5, &[A]);
        let last = |o: Vec<Vec<f64>>| -> Vec<f64> { o.iter().map(|x| x[0]).collect() };
        // 10→9→11 completes 9-11; from 11 to 12, to 13 completes 11-13; from 13 back to 11 completes 13-11
        assert_eq!(last(go("range_bars", &b, P)), [13., 13., 11., 11., -1., 3.]);
        assert_eq!(last(go("range_bar_predictor", &b, P)), [13., 9.]);
        assert_eq!(last(go("flex_renko", &b, &[("mode", 1.), ("points", 2.), ("trend_offset", 0.), ("reversal_offset", 0.)])), [10., 12., 10., 12., 1., 1.]);
        // hybrid: 10→12 closes the first brick, the next one only 1 further at 13; back to 11 is 2 of the 3 needed to turn
        assert_eq!(last(go("flex_renko", &b, P)), [11., 13., 11., 13., 1., 2.]);
        // 10 9 12: range 3 ≥ 2 → ends at 12; then |11 − 12| < 2 but 13 − 11 = 2 → ends at 11
        assert_eq!(last(go("kase_bars", &b, P)), [12., 13., 11., 11., -1., 2.]);
        // 10→9→11: turned 2 up from the low 9; high 13, turned 2 down at 11
        assert_eq!(last(go("reversal_bars", &b, P)), [11., 13., 11., 11., 1., 2.]);
        let c: &[(i32, f64, f64, f64, f64, f64)] = &[(555, 10., 10., 10., 10., 1.), (560, 10., 14.5, 10., 14.5, 1.)];
        assert_series(&go("momentum_bars", &bars(5, &[c]), P).iter().map(|x| x[0]).collect::<Vec<_>>(), &[12.05, 14.05, 12.05, 14.05, 1., 2.]);
    }
    #[test] fn volume_and_delta_bars_wait_for_twenty_sessions() {
        let days: Vec<&[(i32, f64, f64, f64, f64, f64)]> = std::iter::repeat_n(A, 20).chain([B]).collect();
        let b = bars(5, &days);
        let o = go("volume_bars", &b, &[("percent", 10.)]); // 40 a bar: both candles of the last day complete one
        assert!(o[0][19].is_nan());
        assert_eq!(o.iter().map(|x| x[20]).collect::<Vec<_>>(), [11., 14., 11., 14., 1., 2.]);
        let o = go("delta_bars", &b, &[("percent", 25.)]); // −50, then +150: |100| ≥ 100
        assert_eq!(o.iter().map(|x| x[20]).collect::<Vec<_>>(), [11., 14., 10., 14., 1., 1.]);
    }
    #[test] fn a_missing_session_stays_blank_and_a_split_is_scaled() {
        let mut b = bars(5, &[A, A, B]);
        let m = std::sync::Arc::make_mut(b.minutes.as_mut().unwrap());
        m.price[1] = None;
        m.price[2].as_mut().unwrap().k = 0.5;
        let o = go("opening_range", &b, &[]);
        assert_series(&o[0], &[12., N, 5.5]);
        for d in DEFS.iter().filter(|d| d.needs.intraday) {
            let o = run(d, &b, &Params::new()).unwrap();
            assert_eq!(o.len(), d.outputs.len(), "{}", d.id);
            assert!(o.iter().all(|s| s.len() == 3 && s[1].is_nan() && s.iter().all(|x| !x.is_infinite())), "{}", d.id);
        }
    }
    #[test] fn corwin_schultz_spread() {
        let r = |o, h, l, c| (o, h, l, c);
        let b = crate::lab::testdata::from_ohlc(&[r(100., 101., 99., 100.), r(100., 101., 99., 100.)]);
        // equal days: β = 2x², γ = x² with x = ln(101/99) → a = x, spread = 2(e^x − 1)/(1 + e^x) = 2/100
        assert_series(&go("bid_ask_spread", &b, &[("length", 1.)])[0], &[N, 2.]);
        assert_series(&go("bid_ask_spread", &b, &[("length", 1.)])[1], &[N, 2.]);
    }
}
