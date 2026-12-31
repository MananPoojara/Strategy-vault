//! R4 #1034/#1035: Kirkpatrick ch.15 chart patterns (p.323-349 PDF) on daily bars. The book draws them by eye,
//! so the open numbers are declared [Choice]s on the cards. Swing points: two bars each side (p.239), = bwntd_fractal. kdta_flag refused (R4 #1042): see authors/conv-1123/k6-kdta/.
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
fn setup(id: &str, p: &[P], tol: f64, form: u8) -> Vec<Order> {
    let n = p.len();
    let same = |a: f64, b: f64| (a - b).abs() <= tol * a.abs().min(b.abs());
    let flat = |dir: f64, at: f64, stop: f64, height: f64| Order { dir, at, slope: 0.0, from: 0, stop, height };
    match id {
        // trough-peak-trough (or mirrored), entered from beyond the middle point
        "kdta_double" if n >= 4 => {
            let (before, a, mid, b) = (p[n - 4].1, p[n - 3], p[n - 2].1, p[n - 1]);
            let d = if b.2 { -1.0 } else { 1.0 }; // +1 double bottom
            // Person p.140-141: point 3 is higher (lower) than point 1 and holds the 0.618 retracement of leg 1-2
            // form 2 = Jobman pdf 58-59 (M / W): the second extreme falls short of the first, no retracement limit
            let shape = match form { 1 => d * (b.1 - a.1) > 0.0 && (mid - b.1) / (mid - a.1) <= 0.618, 2 => d * (b.1 - a.1) > 0.0, _ => same(a.1, b.1) };
            if !shape || d * (before - mid) <= 0.0 { return vec![]; }
            let ext = if d > 0.0 { a.1.min(b.1) } else { a.1.max(b.1) };
            vec![flat(d, mid, ext, (mid - ext).abs())]
        }
        "kdta_rectangle" if n >= 4 => {
            let (mut hs, mut ls) = (vec![], vec![]);
            for q in &p[n - 4..] { if q.2 { hs.push(q.1) } else { ls.push(q.1) } }
            if !same(hs[0], hs[1]) || !same(ls[0], ls[1]) { return vec![]; }
            let (top, bot) = (hs[0].max(hs[1]), ls[0].min(ls[1]));
            if top <= bot { return vec![]; }
            // form 1 on the rectangle = stop at the middle of the range (Jobman pdf 77)
            let mid = (top + bot) / 2.0;
            let (sl, ss) = if form == 1 { (mid, mid) } else { (bot, top) };
            vec![flat(1.0, top, sl, top - bot), flat(-1.0, bot, ss, top - bot)]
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
            // second order (R4 #1232, used only with dir=break): the other line, stop at the last swing across from it
            let (at2, from2) = if three { (q[1].1, q[1].0) } else { (q[0].1, q[0].0) };
            let stop2 = if q[4].2 == (d > 0.0) { q[4].1 } else { q[3].1 };
            vec![Order { dir: d, at, slope: brk, from, stop, height }, Order { dir: -d, at: at2, slope: other, from: from2, stop: stop2, height }]
        }
        _ => vec![],
    }
}

/// `stop`, `entry`, `range`: the Chua options (R4 #1068 rows 1638, 1640, 1643; authors/conv-1123/k2-chua/ref_kdta.py), all off by default.
/// stop: double = stop at the second extreme, no target, trailed; hns = neckline order only. entry: hns / rectangle wait for the pullback to
/// the broken line, until filled, the target is reached or a close beyond the stop. range: rectangle trades inside, with the earlier trend.
pub fn trades(id: &str, x: &Ctx, from: usize, to: usize, tol: f64, stop_opt: bool, entry: bool, range: bool, no_target: bool, form: u8) -> Vec<Trade> {
    let two = form == 1 && id != "kdta_rectangle";
    let form = if range && id == "kdta_rectangle" { 0 } else { form }; // range mode reads the stop as the other line
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    // swings by the bar that confirms them
    let mut at: Vec<Vec<P>> = vec![vec![]; to + 1];
    for m in from..=to {
        for (v, up) in [(h, true), (l, false)] {
            if let Some(k) = confirm(&v[..=to], m, up) { at[k].push((m, v[m], up)); }
        }
    }
    let (mut p, mut orders): (Vec<P>, Vec<Order>) = (vec![], vec![]);
    // open position: (dir, entry bar, entry px, stop, target, entry kind)
    let mut pos: Option<(f64, usize, f64, f64, f64, &'static str)> = None;
    let mut out = vec![];
    // entry: the broken line waiting for its pullback, with stop and target
    let mut armed: Option<(usize, Order, f64, f64)> = None; // break bar, line, stop, target
    // trail (double, stop): latest swing low and high as known at each close
    let (mut sup, mut res) = (f64::NAN, f64::NAN);
    let trail = (stop_opt || form == 2) && id == "kdta_double";
    let mut second = f64::NAN;
    // "just beyond" a line = 1 % (declared)
    let just = |d: f64, lv: f64| lv * (1.0 - d * 0.01);
    let done = |d: f64, i: usize, px: f64, xi: usize, xp: f64, why: &str, kind: &'static str, open: bool| {
        Trade { dir: d, legs: vec![Leg { i, px, w: 1.0 }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: kind, signal_i: i, open, exits: vec![] }
    };
    for i in from..=to {
        let res_before = (sup, res);
        for &(_, v, up) in &at[i] { if up { res = v } else { sup = v } }
        if let Some((d, e, ep, stop, tgt, kind)) = pos {
            let (worst, best) = if d > 0.0 { (l[i], h[i]) } else { (h[i], l[i]) };
            let x_ = if d * (o[i] - stop) <= 0.0 { Some((o[i], "stop")) }
                else if d * (o[i] - tgt) >= 0.0 { Some((o[i], "target")) }
                else if d * (worst - stop) <= 0.0 { Some((stop, "stop")) } // both in one bar: the stop counts
                else if d * (best - tgt) >= 0.0 { Some((tgt, "target")) }
                else { None };
            if let Some((xp, why)) = x_ { out.push(done(d, e, ep, i, xp, why, kind, false)); pos = None; }
            else if trail && i > 0 {
                // Chua p.83-88: after a close beyond a swing high (low) the stop moves to the swing low (high)
                let (line, new) = if d > 0.0 { (res, sup) } else { (sup, res) };
                if d * (c[i] - line) > 0.0 && d * (c[i - 1] - if d > 0.0 { res_before.1 } else { res_before.0 }) <= 0.0 && d * (c[i] - new) > 0.0 && d * (new - stop) > 0.0 { pos = Some((d, e, ep, new, tgt, kind)); }
            }
        } else {
            // a new entry: (dir, price, stop, target, kind)
            let mut hit: Vec<(f64, f64, f64, f64, &'static str)> = vec![];
            if range && id == "kdta_rectangle" {
                for q in &orders {
                    // setup() lists the long order (at the top) first; inside the range the long is bought at the bottom
                    let d = q.dir;
                    let (line, far) = (q.stop, q.at);
                    let px = if d * (o[i] - line) <= 0.0 { o[i] } else if d * (if d > 0.0 { l[i] } else { h[i] } - line) <= 0.0 { line } else { continue };
                    hit.push((d, px, just(d, line), far, "limit"));
                }
                if !hit.is_empty() { orders.clear(); }
                hit.truncate(1);
            } else if id == "kdta_hns" && entry {
                if let Some(q) = orders.first().copied() {
                    let lv = q.level(i);
                    if q.dir * (if q.dir > 0.0 { h[i] } else { l[i] } - lv) >= 0.0 { armed = Some((i, q, q.stop, lv + q.dir * q.height)); orders.clear(); }
                }
            } else if id == "kdta_hns" {
                for q in orders.iter().take(if stop_opt { 1 } else { 2 }) {
                    let lv = q.level(i);
                    let stop = if q.stop.is_nan() { orders[0].level(i) } else { q.stop };
                    let px = if q.dir * (o[i] - lv) >= 0.0 { o[i] } else if q.dir * (if q.dir > 0.0 { h[i] } else { l[i] } - lv) >= 0.0 { lv } else { continue };
                    hit.push((q.dir, px, stop, px + q.dir * q.height, "stop"));
                }
                if !hit.is_empty() { orders.clear(); }
                if hit.len() > 1 { hit.clear(); } // order of the two stops unknown
            } else if let Some(q) = orders.iter().find(|q| q.dir * (c[i] - q.level(i)) > 0.0 && (!two || q.dir * (c[i - 1] - q.level(i - 1)) > 0.0)).copied() {
                orders.clear();
                if entry && id == "kdta_rectangle" {
                    armed = Some((i, q, just(q.dir, q.level(i)), q.level(i) + q.dir * q.height));
                } else {
                    let tgt = if id == "kdta_wedge" { c[i] + q.dir * q.height } else if trail { f64::NAN } else { q.level(i) + q.dir * q.height };
                    hit.push((q.dir, c[i], if trail { second } else { q.stop }, tgt, "close"));
                }
            }
            // the pullback: a limit at the broken line from the bar after the break
            if let Some((_, q, stop, tgt)) = armed.filter(|a| a.0 < i) {
                let (d, lv) = (q.dir, q.level(i));
                if d * (o[i] - lv) <= 0.0 { armed = None; hit = vec![(d, o[i], stop, tgt, "limit")]; }
                else if d * (if d > 0.0 { l[i] } else { h[i] } - lv) <= 0.0 { armed = None; hit = vec![(d, lv, stop, tgt, "limit")]; }
                else if d * (c[i] - stop) < 0.0 || d * (if d > 0.0 { h[i] } else { l[i] } - tgt) >= 0.0 { armed = None; }
            }
            // no trade when the price is already past the target or the stop
            if let Some(&(d, px, stop, tgt, kind)) = hit.first() {
                let tgt = if no_target { f64::NAN } else { tgt };
                if (tgt.is_nan() || d * (tgt - px) > 0.0) && d * (px - stop) > 0.0 {
                    // R4 #1114: a stop entry reaches a target beyond it only after the fill; with the stop also in the bar the order is unknown
                    let (worst, best) = if d > 0.0 { (l[i], h[i]) } else { (h[i], l[i]) };
                    if kind == "stop" && d * (best - tgt) >= 0.0 && d * (worst - stop) > 0.0 { out.push(done(d, i, px, i, tgt, "target", kind, false)); }
                    else if kind == "limit" && d * (worst - stop) <= 0.0 { out.push(done(d, i, px, i, stop, "stop", kind, false)); } // the stop lies beyond the fill
                    else { pos = Some((d, i, px, stop, tgt, kind)); }
                }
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
            orders = setup(id, &p, tol, form);
            // wedge: `entry` = dir=1, either line may break; otherwise only the line against the wedge
            if id == "kdta_wedge" && !entry { orders.truncate(1); }
            if !orders.is_empty() {
                second = p[p.len() - 1].1;
                if range && (id == "kdta_rectangle" || id == "kdta_wedge") {
                    // trend = the close at the pattern's first point against the close 50 bars earlier (declared)
                    let f = p[p.len() - if id == "kdta_wedge" { 5 } else { 4 }].0;
                    let up = f >= 50 && c[f] > c[f - 50];
                    orders.retain(|q| f >= 50 && c[f] != c[f - 50] && (q.dir > 0.0) == up);
                }
            }
        }
    }
    if let Some((d, e, ep, _, _, kind)) = pos { out.push(done(d, e, ep, to, c[to], "open", kind, true)); }
    out
}
