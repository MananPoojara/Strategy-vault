//! R4 #1034/#1035: Kirkpatrick ch.17 reversal patterns and the Crabel stretch breakout on daily bars.
//! Every number the book leaves out is a declared [Choice] on the card.
//! Python reference: authors/conv-1123/k6-kdta/ref_rev.py.
use crate::connors::{Ctx, Leg, Trade};

/// An order or an entry. `limit`: fills on a move against the direction; else a stop order.
#[derive(Clone, Copy)]
struct Order { dir: f64, level: f64, limit: bool, last: usize, stop: f64, target: f64, bars: usize }

fn trade(dir: f64, i: usize, px: f64, xi: usize, xp: f64, why: &str, kind: &'static str, open: bool) -> Trade {
    Trade { dir, legs: vec![Leg { i, px, w: 1.0 }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: kind, signal_i: i, open, exits: vec![] }
}

pub fn trades(id: &str, x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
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
            let (up, dn) = (o[i] + st, o[i] - st);
            if st <= 0.0 || (h[i] >= up) == (l[i] <= dn) { continue; } // neither, or both with the order unknown
            let (d, px) = if h[i] >= up { (1.0, up) } else { (-1.0, dn) };
            out.push(trade(d, i, px, i, c[i], "close of the entry day", "stop", false));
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
                let long_bars = (a..=i).all(|j| d * (c[j] - o[j]) > 0.0 && body(j) > avg && (if d < 0.0 { c[j] - l[j] } else { h[j] - c[j] }) <= 0.25 * (h[j] - l[j]));
                let within = (a + 1..=i).all(|j| o[j] >= o[j - 1].min(c[j - 1]) && o[j] <= o[j - 1].max(c[j - 1]));
                if long_bars && within && d * (c[a - 11] - c[a - 1]) > 0.0 {
                    let stop = (a..=i).map(|j| if d < 0.0 { h[j] } else { l[j] }).fold(c[i], |m: f64, v| if d < 0.0 { m.max(v) } else { m.min(v) });
                    orders = vec![Order { dir: d, level: o[a + 1], limit: true, last: i + 10, stop, target: d * f64::INFINITY, bars: 10 }];
                }
            },
            "kdta_island" if i >= from + 61 => for d in [1.0, -1.0] {
                // d = 1: bottom (gap down, island, gap up at i)
                let gap_up = if d > 0.0 { l[i] > h[i - 1] } else { h[i] < l[i - 1] };
                if !gap_up { continue; }
                let found = (i - 20..i).rev().find(|&a| {
                    let first = if d > 0.0 { h[a] < l[a - 1] } else { l[a] > h[a - 1] };
                    let apart = (a..i).all(|j| if d > 0.0 { h[j] < l[a - 1].min(l[i]) } else { l[j] > h[a - 1].max(h[i]) });
                    first && apart && d * (c[a - 41] - c[a - 1]) > 0.0
                });
                let Some(a) = found else { continue };
                let far = |v: &[f64]| v.iter().copied().fold(v[0], |m: f64, y| if d > 0.0 { m.min(y) } else { m.max(y) });
                let ext = far(if d > 0.0 { &l[a..i] } else { &h[a..i] });
                let before = far(if d > 0.0 { &l[a - 20..a] } else { &h[a - 20..a] });
                if d * (before - ext) > 0.0 {
                    orders = vec![Order { dir: d, level: if d > 0.0 { l[i] } else { h[i] }, limit: true, last: i + 10, stop: ext, target: d * f64::INFINITY, bars: 20 }];
                }
            },
            "kdta_naked_bar" if i >= from + 2 => for d in [1.0, -1.0] {
                let n = i - 1;
                let naked = if d > 0.0 { c[n] < l[n - 1] && c[n] < o[n] } else { c[n] > h[n - 1] && c[n] > o[n] };
                if naked && inside(i) && d * (o[i] - c[n]) > 0.0 {
                    let (level, stop) = if d > 0.0 { (h[i], l[i]) } else { (l[i], h[i]) };
                    orders = vec![Order { dir: d, level, limit: false, last: i + 1, stop, target: d * f64::INFINITY, bars: 5 }];
                }
            },
            "kdta_hook" if i >= from + 3 => for d in [-1.0, 1.0] {
                // d = -1: the hook after a run up
                let run = (i - 2..i).all(|j| d * (h[j - 1] - h[j]) > 0.0 && d * (l[j - 1] - l[j]) > 0.0);
                if run && hook(i, d) {
                    let (level, stop) = if d < 0.0 { (l[i], h[i]) } else { (h[i], l[i]) };
                    orders = vec![Order { dir: d, level, limit: false, last: i + 1, stop, target: d * f64::INFINITY, bars: 5 }];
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
                        cat = None;
                        if pos.is_none() && c[i] > l[m] && top > c[i] {
                            pos = Some((i, c[i], Order { dir: -1.0, level: c[i], limit: false, last: i, stop: top, target: l[m], bars: 20 }, "close"));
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
