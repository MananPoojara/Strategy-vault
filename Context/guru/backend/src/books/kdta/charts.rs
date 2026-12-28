//! R4 #1034/#1035: Kirkpatrick ch.15 chart patterns (p.323-349 PDF) on daily bars. The book draws them by eye,
//! so every number here is a declared [Choice]. Swing points: the 5-bar fractal of the live card bwntd_fractal.
//! Python reference: authors/conv-1123/k6-kdta/ref_charts.py.
use crate::books::bwntd::confirm;
use crate::connors::{Ctx, Leg, Trade};

/// (middle bar, price, is a high)
type P = (usize, f64, bool);

#[derive(Clone, Copy)]
struct Order { dir: f64, at: f64, slope: f64, from: usize, stop: f64, height: f64 }
impl Order {
    fn level(&self, i: usize) -> f64 { self.at + self.slope * (i as f64 - self.from as f64) }
}

/// Orders that become live after the swing list changed. `tol`: how close "the same price" is (fraction).
fn setup(id: &str, p: &[P], tol: f64) -> Vec<Order> {
    let n = p.len();
    let same = |a: f64, b: f64| (a - b).abs() <= tol * a.abs().min(b.abs());
    let flat = |dir: f64, at: f64, stop: f64, height: f64| Order { dir, at, slope: 0.0, from: 0, stop, height };
    match id {
        // trough-peak-trough (or mirrored), entered from beyond the middle point
        "kdta_double" if n >= 4 => {
            let (before, a, mid, b) = (p[n - 4].1, p[n - 3], p[n - 2].1, p[n - 1]);
            let d = if b.2 { -1.0 } else { 1.0 }; // +1 double bottom
            if !same(a.1, b.1) || d * (before - mid) <= 0.0 { return vec![]; }
            let ext = if d > 0.0 { a.1.min(b.1) } else { a.1.max(b.1) };
            vec![flat(d, mid, ext, (mid - ext).abs())]
        }
        "kdta_rectangle" if n >= 4 => {
            let (mut hs, mut ls) = (vec![], vec![]);
            for q in &p[n - 4..] { if q.2 { hs.push(q.1) } else { ls.push(q.1) } }
            if !same(hs[0], hs[1]) || !same(ls[0], ls[1]) { return vec![]; }
            let (top, bot) = (hs[0].max(hs[1]), ls[0].min(ls[1]));
            if top <= bot { return vec![]; }
            vec![flat(1.0, top, bot, top - bot), flat(-1.0, bot, top, top - bot)]
        }
        // left shoulder, trough, head, trough, right shoulder; an order outside the neckline and one outside the shoulder
        "kdta_hns" if n >= 5 => {
            let q = &p[n - 5..];
            let d = if q[4].2 { -1.0 } else { 1.0 }; // -1: top
            if d * (q[0].1 - q[2].1) <= 0.0 || d * (q[4].1 - q[2].1) <= 0.0 { return vec![]; }
            let slope = (q[3].1 - q[1].1) / (q[3].0 - q[1].0) as f64;
            let neck = Order { dir: d, at: q[1].1, slope, from: q[1].0, stop: q[4].1, height: 0.0 };
            let height = (neck.level(q[2].0) - q[2].1) * d;
            if height <= 0.0 { return vec![]; }
            vec![Order { height, ..neck }, flat(-d, q[4].1, f64::NAN, height)] // stop NaN: the neckline on the entry bar
        }
        // five swings, both sides moving the same way and converging; act on the close beyond the line against them
        "kdta_wedge" if n >= 5 => {
            let q = &p[n - 5..];
            let d = if q[2].1 > q[0].1 { -1.0 } else { 1.0 }; // -1: rising wedge, breaks down
            if (1..4).any(|j| (q[j + 1].1 - q[j - 1].1) * -d <= 0.0) { return vec![]; }
            // q[0], q[2], q[4] are one side; q[1], q[3] the other
            let s3 = (q[4].1 - q[0].1) / (q[4].0 - q[0].0) as f64;
            let s2 = (q[3].1 - q[1].1) / (q[3].0 - q[1].0) as f64;
            // the line to be broken is the lows of a rising wedge, the highs of a falling one; it must be the steeper
            let three = q[0].2 == (d > 0.0);
            let (brk, other, at, from) = if three { (s3, s2, q[0].1, q[0].0) } else { (s2, s3, q[1].1, q[1].0) };
            if -d * (brk - other) <= 0.0 { return vec![]; }
            let height = (q[0].1 - q[1].1).abs();
            let stop = if q[4].2 == (d < 0.0) { q[4].1 } else { q[3].1 };
            vec![Order { dir: d, at, slope: brk, from, stop, height }]
        }
        _ => vec![],
    }
}

pub fn trades(id: &str, x: &Ctx, from: usize, to: usize, tol: f64) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    // swings by the bar that confirms them
    let mut at: Vec<Vec<P>> = vec![vec![]; to + 1];
    for m in from..=to {
        for (v, up) in [(h, true), (l, false)] {
            if let Some(k) = confirm(&v[..=to], m, up) { at[k].push((m, v[m], up)); }
        }
    }
    let (mut p, mut orders): (Vec<P>, Vec<Order>) = (vec![], vec![]);
    let mut flags: [Option<(usize, f64, f64)>; 2] = [None, None]; // (pole-end bar, its price, pole start) long, short
    // open position: (dir, entry bar, entry px, stop, target, entry kind)
    let mut pos: Option<(f64, usize, f64, f64, f64, &'static str)> = None;
    let mut out = vec![];
    let done = |d: f64, i: usize, px: f64, xi: usize, xp: f64, why: &str, kind: &'static str, open: bool| {
        Trade { dir: d, legs: vec![Leg { i, px, w: 1.0 }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: kind, signal_i: i, open, exits: vec![] }
    };
    for i in from..=to {
        if let Some((d, e, ep, stop, tgt, kind)) = pos {
            let (worst, best) = if d > 0.0 { (l[i], h[i]) } else { (h[i], l[i]) };
            let x_ = if d * (o[i] - stop) <= 0.0 { Some((o[i], "stop")) }
                else if d * (o[i] - tgt) >= 0.0 { Some((o[i], "target")) }
                else if d * (worst - stop) <= 0.0 { Some((stop, "stop")) } // both in one bar: the stop counts
                else if d * (best - tgt) >= 0.0 { Some((tgt, "target")) }
                else { None };
            if let Some((xp, why)) = x_ { out.push(done(d, e, ep, i, xp, why, kind, false)); pos = None; }
        } else {
            // a new entry: (dir, price, stop, target, kind)
            let mut hit: Vec<(f64, f64, f64, f64, &'static str)> = vec![];
            if id == "kdta_hns" {
                for q in &orders {
                    let lv = q.level(i);
                    let stop = if q.stop.is_nan() { orders[0].level(i) } else { q.stop };
                    let px = if q.dir * (o[i] - lv) >= 0.0 { o[i] } else if q.dir * (if q.dir > 0.0 { h[i] } else { l[i] } - lv) >= 0.0 { lv } else { continue };
                    hit.push((q.dir, px, stop, px + q.dir * q.height, "stop"));
                }
                if !hit.is_empty() { orders.clear(); }
                if hit.len() > 1 { hit.clear(); } // order of the two stops unknown
            } else if id == "kdta_flag" {
                for (s, d) in [(0usize, 1.0), (1, -1.0)] {
                    let Some((m, top, base)) = flags[s] else { continue };
                    if i > m + 15 || d * (c[i] - (top + base) / 2.0) < 0.0 { flags[s] = None; continue; }
                    if d * (c[i] - top) <= 0.0 { continue; }
                    flags[s] = None;
                    if i < m + 5 { continue; } // a breakout this soon is no flag
                    let stop = (m + 1..i).map(|j| if d > 0.0 { l[j] } else { h[j] }).fold(top, |a: f64, b| if d > 0.0 { a.min(b) } else { a.max(b) });
                    hit.push((d, c[i], stop, c[i] + (top - base), "close"));
                }
            } else if let Some(q) = orders.iter().find(|q| q.dir * (c[i] - q.level(i)) > 0.0).copied() {
                orders.clear();
                let tgt = if id == "kdta_wedge" { c[i] + q.dir * q.height } else { q.level(i) + q.dir * q.height };
                hit.push((q.dir, c[i], q.stop, tgt, "close"));
            }
            // no trade when the price is already past the target or the stop
            if let Some(&(d, px, stop, tgt, kind)) = hit.first() {
                if d * (tgt - px) > 0.0 && d * (px - stop) > 0.0 { pos = Some((d, i, px, stop, tgt, kind)); }
            }
        }
        for &(m, v, up) in &at[i] {
            match p.last() {
                Some(&(_, lv, lup)) if lup == up => {
                    if (up && v <= lv) || (!up && v >= lv) { continue; }
                    *p.last_mut().unwrap() = (m, v, up);
                }
                _ => p.push((m, v, up)),
            }
            orders = setup(id, &p, tol);
            if id == "kdta_flag" && m >= from + 20 {
                let d = if up { 1.0 } else { -1.0 };
                let base = (m - 20..m).map(|j| if up { l[j] } else { h[j] }).fold(v, |a: f64, b| if up { a.min(b) } else { a.max(b) });
                flags[if up { 0 } else { 1 }] = (d * (v - base) >= 0.15 * base).then_some((m, v, base));
            }
        }
    }
    if let Some((d, e, ep, _, _, kind)) = pos { out.push(done(d, e, ep, to, c[to], "open", kind, true)); }
    out
}
