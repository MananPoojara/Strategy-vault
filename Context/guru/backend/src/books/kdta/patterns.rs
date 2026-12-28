//! R4 #1034/#1035: Kirkpatrick ch.17 short-term patterns (p.383-407) on daily bars.
//! Python reference: authors/conv-1123/k6-kdta/ref.py.
use crate::connors::{Ctx, Leg, Trade};

fn trade(dir: f64, i: usize, px: f64, xi: usize, xp: f64, why: &str, kind: &'static str, open: bool) -> Trade {
    Trade { dir, legs: vec![Leg { i, px, w: 1.0 }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: kind, signal_i: xi, open, exits: vec![] }
}

/// `nr`: the NR-n length of kdta_crabel_nr (4 or 7). `k`: the STARC band width in ATRs.
pub fn trades(id: &str, x: &Ctx, from: usize, to: usize, nr: usize, k: f64) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let inside = |s: usize| h[s] < h[s - 1] && l[s] > l[s - 1];
    let body = |j: usize| (c[j] - o[j]).abs();
    let day = |out: &mut Vec<Trade>, dir: f64, i: usize, px: f64, kind: &'static str| out.push(trade(dir, i, px, i, c[i], "close of the entry day", kind, false));
    let mut out = vec![];
    match id {
        "kdta_crabel_4day" => for i in from.max(3)..=to {
            let s = i - 1;
            if !inside(s) { continue; }
            if l[s - 1] > l[s - 2] && o[i] < (h[s] + l[s]) / 2.0 && o[i] < c[s] { day(&mut out, -1.0, i, o[i], "open"); }
            else if h[s - 1] < h[s - 2] && o[i] > c[s] { day(&mut out, 1.0, i, o[i], "open"); }
        },
        "kdta_crabel_nr" => {
            let nr = nr.max(2);
            let mut lv: Option<(f64, f64, usize)> = None; // buy stop, sell stop, last bar the orders work
            for i in from..=to {
                if let Some((up, dn, last)) = lv {
                    if i <= last {
                        let e = if o[i] >= up { Some((1.0, o[i])) }
                            else if o[i] <= dn { Some((-1.0, o[i])) }
                            // both sides reached: one stops out the other; which was first is not known, the level nearer the open is taken
                            else if h[i] >= up && l[i] <= dn { Some(if up - o[i] <= o[i] - dn { (1.0, up) } else { (-1.0, dn) }) }
                            else if h[i] >= up { Some((1.0, up)) }
                            else if l[i] <= dn { Some((-1.0, dn)) }
                            else { None };
                        if let Some((dir, px)) = e {
                            // p.404: the opposite entry level is the protective stop, else out at the close
                            let (stop, hit) = if dir > 0.0 { (dn, l[i] <= dn) } else { (up, h[i] >= up) };
                            if hit { out.push(trade(dir, i, px, i, stop, "stop", "stop", false)); } else { day(&mut out, dir, i, px, "stop"); }
                            lv = None;
                        }
                    }
                }
                if i + 1 >= nr && (i + 1 - nr..i).all(|j| h[i] - l[i] < h[j] - l[j]) { lv = Some((h[i], l[i], i + 2)); }
            }
        }
        "kdta_hikkake" => for s in from.max(1)..to.saturating_sub(1) {
            let b = s + 1;
            if !inside(s) { continue; }
            let (up, dn) = (h[b] > h[s], l[b] < l[s]);
            if up == dn { continue; }
            for i in b + 1..=(b + 3).min(to) {
                if up && l[i] <= l[s] { day(&mut out, -1.0, i, o[i].min(l[s]), "stop"); break; }
                if dn && h[i] >= h[s] { day(&mut out, 1.0, i, o[i].max(h[s]), "stop"); break; }
            }
        },
        "kdta_breakaway_gap" => {
            let mut free = 0;
            for g in from.max(20)..to {
                let w = g + 1;
                if w < free { continue; }
                let dir: f64 = if l[g] > h[g - 1] && (g - 20..g).all(|j| h[g] > h[j]) { 1.0 }
                    else if h[g] < l[g - 1] && (g - 20..g).all(|j| l[g] < l[j]) { -1.0 }
                    else { continue };
                let fill = if dir > 0.0 { h[g - 1] } else { l[g - 1] };
                let filled = if dir > 0.0 { l[w] <= fill } else { h[w] >= fill };
                let (t, px, stop) = if filled {
                    (-dir, if dir > 0.0 { o[w].min(fill) } else { o[w].max(fill) }, if dir > 0.0 { l[g] } else { h[g] })
                } else { (dir, c[w], fill) };
                if w == to && !filled { continue; } // no entry at the close of the last bar
                let (mut xi, mut xp, mut open, mut why) = (to, c[to], true, "open");
                for j in w + 1..=to {
                    if if t > 0.0 { l[j] <= stop } else { h[j] >= stop } { (xi, xp, open, why) = (j, if t > 0.0 { o[j].min(stop) } else { o[j].max(stop) }, false, "stop at the gap edge"); break; }
                    if j == w + 20 { (xi, xp, open, why) = (j, c[j], false, "held 20 bars"); break; }
                }
                out.push(trade(t, w, px, xi, xp, why, if filled { "stop" } else { "close" }, open));
                free = xi;
            }
        }
        "kdta_three_inside" | "kdta_three_outside" => {
            let outside = id == "kdta_three_outside";
            let mut free = 0;
            for i in from.max(12)..to {
                let (a, b) = (i - 2, i - 1);
                if i < free { continue; }
                let m = (a - 10..a).map(body).sum::<f64>() / 10.0;
                for dir in [1.0, -1.0] {
                    let col = |j: usize| (c[j] - o[j]) * dir;
                    if !(col(a) < 0.0 && col(b) > 0.0 && col(i) > 0.0 && (c[a] - c[a - 10]) * dir < 0.0) { continue; }
                    let ok = if outside {
                        body(a) < m && body(b) > m && (o[b] - c[a]) * dir <= 0.0 && (c[b] - o[a]) * dir >= 0.0 && (c[i] - c[b]) * dir > 0.0
                            && if dir > 0.0 { h[i] > h[a].max(h[b]) } else { l[i] < l[a].min(l[b]) }
                    } else {
                        body(a) > m && o[b].max(c[b]) < o[a].max(c[a]) && o[b].min(c[b]) > o[a].min(c[a])
                            && body(i) > m && (c[i] - o[a]) * dir > 0.0
                    };
                    if !ok { continue; }
                    let xi = (i + 5).min(to);
                    let open = i + 5 > to;
                    out.push(trade(dir, i, c[i], xi, c[xi], if open { "open" } else { "held 5 bars" }, "close", open));
                    free = xi;
                    break;
                }
            }
        }
        "kdta_starc" => {
            let tr = |j: usize| if j == 0 { h[0] - l[0] } else { h[j].max(c[j - 1]) - l[j].min(c[j - 1]) };
            let mut pos: Option<(usize, f64)> = None;
            for i in from.max(5)..=to {
                let mid = c[i - 4..=i].iter().sum::<f64>() / 5.0;
                let band = k * (i - 4..=i).map(tr).sum::<f64>() / 5.0;
                let eps = 1e-9 * mid.abs(); // an exact tie is not "beyond"
                let dir = if c[i] > mid + band + eps { 1.0 } else if c[i] < mid - band - eps { -1.0 } else { continue };
                if pos.is_some_and(|(_, d)| d == dir) { continue; }
                if let Some((e, d)) = pos { out.push(trade(d, e, c[e], i, c[i], "close beyond the other band", "close", false)); }
                pos = (i < to).then_some((i, dir));
            }
            if let Some((e, d)) = pos { out.push(trade(d, e, c[e], to, c[to], "open", "close", true)); }
        }
        _ => {}
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crabel_nr_stop_at_the_opposite_level() {
        // four bars with the fourth the narrowest (101-99), then a day reaching both levels, open nearer 101
        let rows: Vec<crate::Row> = [(100., 105., 95., 100.), (100., 105., 95., 100.), (100., 105., 95., 100.), (100., 101., 99., 100.), (100.5, 102., 98., 100.)]
            .iter().enumerate().map(|(k, &(o, h, l, c))| crate::Row { ticker: "SPY".into(), date: format!("2020-01-0{}", k + 1), open: o, high: h, low: l, close: c, volume: None }).collect();
        let x = Ctx::new(&rows, &rows, &[]);
        let t = trades("kdta_crabel_nr", &x, 0, 4, 4, 1.0);
        assert_eq!((t[0].dir, t[0].legs[0].px, t[0].exit_px, t[0].reason.as_str()), (1.0, 101.0, 99.0, "stop"));
    }
}
