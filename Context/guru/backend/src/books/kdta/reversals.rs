//! R4 #1034/#1035, corrected by R4 #1199: Kirkpatrick ch.17 reversal patterns (daily bars) and the Crabel stretch breakout
//! (1-minute bars). No stop the book does not name; an order with no printed life works until a newer signal replaces it (#1061).
//! Python reference: authors/conv-1123/k6-kdta/ref_1199.py.
use crate::connors::{Ctx, Leg, Trade};
use crate::intraday::Bar1;

/// An order or an entry. `limit`: fills on a move against the direction; else a stop order.
#[derive(Clone, Copy)]
struct Order { dir: f64, level: f64, limit: bool, last: usize, stop: f64, target: f64, bars: usize }

fn trade(dir: f64, i: usize, px: f64, xi: usize, xp: f64, why: &str, kind: &'static str, open: bool) -> Trade {
    Trade { dir, legs: vec![Leg { i, px, w: 1.0 }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: kind, signal_i: i, open, exits: vec![] }
}

/// First level touched on the day's minutes; `None` when neither is, or one minute bar reaches both (order unknown).
fn first_touch(m: &[Bar1], st: f64) -> Option<(f64, f64)> {
    let open = m.first()?.o;
    let (up, dn) = (open + st, open - st);
    let z = m.iter().find(|z| z.h >= up || z.l <= dn)?;
    match (z.h >= up, z.l <= dn) {
        (true, false) => Some((1.0, up.max(z.o))),
        (false, true) => Some((-1.0, dn.min(z.o))),
        _ => None,
    }
}

/// `alt`: hook = the second hook; three crows = entry inside the first bar. `long`: three crows, long bodies only.
pub fn trades(id: &str, x: &Ctx, from: usize, to: usize, alt: bool, long: bool) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let body = |j: usize| (c[j] - o[j]).abs();
    let inside = |i: usize| h[i] < h[i - 1] && l[i] > l[i - 1];
    // a hook day: opens beyond the previous extreme, closes back against it, narrower than the day before
    let hook = |i: usize, d: f64| (if d < 0.0 { o[i] > h[i - 1] && c[i] < c[i - 1] } else { o[i] < l[i - 1] && c[i] > c[i - 1] }) && h[i] - l[i] < h[i - 1] - l[i - 1];
    let mut out = vec![];
    if id == "kdta_crabel_stretch" {
        for i in from + 10..=to {
            let s = i - 1;
            let nr4 = (s - 3..s).all(|j| h[s] - l[s] < h[j] - l[j]);
            if !(nr4 || inside(s) || hook(s, 1.0) || hook(s, -1.0)) { continue; }
            let st = (s - 9..=s).map(|j| (h[j] - o[j]).min(o[j] - l[j])).sum::<f64>() / 10.0;
            if st <= 0.0 || x.minutes.is_none() { continue; }
            let open = crate::intraday::session_open(&x.r[i].ticker, &x.r[i].date);
            let Some(m) = crate::intraday_w2b::day(x, i) else { continue };
            let m: Vec<Bar1> = m.into_iter().filter(|z| z.m >= open).collect();
            let Some((d, px)) = first_touch(&m, st) else { continue };
            out.push(crate::intraday::day_trade(d, i, px, i, m[m.len() - 1].c, "close of the entry day", "stop", false));
        }
        return out;
    }
    let mut orders: Vec<Order> = vec![];
    let mut cat: Option<usize> = None; // dead cat: bar of the low after an event decline
    let mut pos: Option<(usize, f64, Order, &'static str)> = None; // entry bar, price, order, kind
    for i in from..=to {
        if let Some((e, px, q, kind)) = pos {
            let d = q.dir;
            let (worst, best) = if d > 0.0 { (l[i], h[i]) } else { (h[i], l[i]) };
            let hit = if d * (o[i] - q.stop) <= 0.0 { Some((o[i], "stop")) }
                else if d * (o[i] - q.target) >= 0.0 { Some((o[i], "target")) }
                else if d * (worst - q.stop) <= 0.0 { Some((q.stop, "stop")) } // both in one bar: the stop counts
                else if d * (best - q.target) >= 0.0 { Some((q.target, "target")) }
                else if i >= e + q.bars { Some((c[i], "time")) }
                else { None };
            if let Some((xp, why)) = hit { out.push(trade(d, e, px, i, xp, why, kind, false)); pos = None; }
        } else {
            // working orders from earlier bars
            let mut fills = vec![];
            for q in &orders {
                if i > q.last { continue; }
                let touch = if (q.dir > 0.0) != q.limit { h[i] >= q.level } else { l[i] <= q.level };
                if !touch { continue; }
                let gap = if q.limit { q.dir * (o[i] - q.level) <= 0.0 } else { q.dir * (o[i] - q.level) >= 0.0 };
                fills.push((*q, if gap { o[i] } else { q.level }));
            }
            if let Some(&(q, px)) = fills.first() {
                orders.clear();
                if q.dir * (px - q.stop) > 0.0 {
                    // a limit fills before the stop beyond it can trade, so a stop reached on the entry bar is certain (REV-1228 F3)
                    if q.limit && q.dir * ((if q.dir > 0.0 { l[i] } else { h[i] }) - q.stop) <= 0.0 { out.push(trade(q.dir, i, px, i, q.stop, "stop", "limit", false)); }
                    else { pos = Some((i, px, q, if q.limit { "limit" } else { "stop" })); }
                }
            }
        }
        orders.retain(|q| q.last > i);
        match id {
            "kdta_three_crows" if i >= from + 13 => for d in [-1.0, 1.0] {
                // d = -1: three black crows after a rise; +1: three white soldiers after a fall
                let a = i - 2;
                let avg = (a - 10..a).map(body).sum::<f64>() / 10.0;
                let bars = (a..=i).all(|j| d * (c[j] - o[j]) > 0.0 && (!long || body(j) > avg) && (if d < 0.0 { c[j] - l[j] } else { h[j] - c[j] }) <= 0.25 * (h[j] - l[j]));
                let within = (a + 1..=i).all(|j| o[j] >= o[j - 1].min(c[j - 1]) && o[j] <= o[j - 1].max(c[j - 1]));
                if bars && within && d * (c[a - 11] - c[a - 1]) > 0.0 {
                    orders = vec![Order { dir: d, level: o[if alt { a } else { a + 1 }], limit: true, last: usize::MAX, stop: -d * f64::INFINITY, target: d * f64::INFINITY, bars: 10 }];
                }
            },
            "kdta_island" if i >= from + 42 => for d in [1.0, -1.0] {
                // d = 1: bottom (gap down, island, gap up at i)
                let gap_up = if d > 0.0 { l[i] > h[i - 1] } else { h[i] < l[i - 1] };
                if !gap_up { continue; }
                // walk back over the island; every bar stays beyond both gap edges, however long it lasts
                let (mut a, mut top, mut found) = (i, -d * f64::INFINITY, None);
                while a > from + 41 {
                    a -= 1;
                    let far_side = if d > 0.0 { h[a] } else { l[a] };
                    if d * (far_side - top) > 0.0 { top = far_side; }
                    if d * (top - if d > 0.0 { l[i] } else { h[i] }) >= 0.0 { break; }
                    let first = if d > 0.0 { h[a] < l[a - 1] } else { l[a] > h[a - 1] };
                    if first && d * (top - if d > 0.0 { l[a - 1] } else { h[a - 1] }) < 0.0 && d * (c[a - 41] - c[a - 1]) > 0.0 { found = Some(a); break; }
                }
                let Some(a) = found else { continue };
                let far = |v: &[f64]| v.iter().copied().fold(v[0], |m: f64, y| if d > 0.0 { m.min(y) } else { m.max(y) });
                let ext = far(if d > 0.0 { &l[a..i] } else { &h[a..i] });
                let before = far(if d > 0.0 { &l[a - 40..a] } else { &h[a - 40..a] });
                if d * (before - ext) > 0.0 {
                    orders = vec![Order { dir: d, level: if d > 0.0 { l[i] } else { h[i] }, limit: true, last: usize::MAX, stop: ext, target: d * f64::INFINITY, bars: 20 }];
                }
            },
            "kdta_naked_bar" if i >= from + 12 => for d in [1.0, -1.0] {
                let n = i - 1;
                let naked = if d > 0.0 { c[n] < l[n - 1] && c[n] < o[n] } else { c[n] > h[n - 1] && c[n] > o[n] };
                // the trend it reverses: the close before the naked bar against 10 bars earlier
                if naked && d * (c[n - 11] - c[n - 1]) > 0.0 && inside(i) && d * (o[i] - c[n]) > 0.0 {
                    orders = vec![Order { dir: d, level: if d > 0.0 { h[i] } else { l[i] }, limit: false, last: usize::MAX, stop: -d * f64::INFINITY, target: d * f64::INFINITY, bars: 5 }];
                }
            },
            "kdta_hook" if i >= from + 3 => for d in [-1.0, 1.0] {
                // d = -1: the hook after a run up (second hook: the bar that looks like a top, bought back above the previous close)
                let order = |dir: f64, level: f64| Order { dir, level, limit: false, last: usize::MAX, stop: -dir * f64::INFINITY, target: dir * f64::INFINITY, bars: 5 };
                if alt {
                    let against = if d < 0.0 { c[i] < o[i] } else { c[i] > o[i] };
                    if hook(i, d) && against { orders = vec![order(-d, c[i - 1])]; }
                } else if (i - 2..i).all(|j| d * (h[j - 1] - h[j]) > 0.0 && d * (l[j - 1] - l[j]) > 0.0) && hook(i, d) {
                    orders = vec![order(d, if d < 0.0 { l[i] } else { h[i] })];
                }
            },
            "kdta_dead_cat" if i >= from + 3 => {
                // a drop of 20% or more within three days starts (or restarts) the watch
                if l[i] <= 0.8 * c[i - 3].max(c[i - 2]).max(c[i - 1]) && cat.map_or(true, |m| l[i] < l[m]) { cat = Some(i); }
                if let Some(m) = cat {
                    if l[i] < l[m] { cat = Some(i); }
                    else if i > m + 10 { cat = None; }
                    else if i >= m + 2 && c[i] < l[i - 1] {
                        let top = (m + 1..=i).map(|j| h[j]).fold(l[m], f64::max);
                        let vol = |a: usize, b: usize| (a..b).map(|j| x.r[j].volume.filter(|v| *v > 0.0).unwrap_or(f64::NAN)).sum::<f64>() / (b - a) as f64;
                        cat = None;
                        // p.390: the rally comes on lesser volume than the sell-off (the three bars ending at the low)
                        if pos.is_none() && top > c[i] && vol(m + 1, i) < vol(m.saturating_sub(2), m + 1) {
                            pos = Some((i, c[i], Order { dir: -1.0, level: c[i], limit: false, last: i, stop: top, target: f64::NEG_INFINITY, bars: 20 }, "close"));
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if let Some((e, px, q, kind)) = pos { out.push(trade(q.dir, e, px, to, c[to], "open", kind, true)); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn b(m: u16, o: f64, h: f64, l: f64, c: f64) -> Bar1 { Bar1 { m, o, h, l, c } }
    #[test]
    fn stretch_takes_the_first_level_and_skips_a_bar_that_reaches_both() {
        let open = b(570, 100.0, 100.5, 99.5, 100.0);
        assert_eq!(first_touch(&[open, b(571, 100.0, 101.2, 100.0, 101.0), b(572, 101.0, 101.0, 98.0, 98.0)], 1.0), Some((1.0, 101.0)));
        assert_eq!(first_touch(&[open, b(571, 98.5, 98.6, 98.0, 98.2)], 1.0), Some((-1.0, 98.5)));
        assert_eq!(first_touch(&[open, b(571, 100.0, 101.5, 98.5, 100.0)], 1.0), None);
    }
}
