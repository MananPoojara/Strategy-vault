//! Joe Ross, Trading by the Book (D016452), R4 #1196: offset-average double penetration (pdf 89-90) and the
//! second side breakout (pdf 148-149). Daily bars. Lane K6.
use crate::connors::{Ctx, Trade};
use crate::intraday::day_trade;

/// Side of each close against the 3-bar average of closes moved 3 bars forward (1 above, -1 below; a tie keeps the side).
fn sides(c: &[f64]) -> Vec<i8> {
    let mut last = 0;
    (0..c.len()).map(|i| {
        if i >= 5 {
            let avg = (c[i - 5] + c[i - 4] + c[i - 3]) / 3.0;
            if c[i] > avg { last = 1 } else if c[i] < avg { last = -1 }
        }
        last
    }).collect()
}

/// Steep = 5 closes on one side; a close through, and back within 3 bars: trade that side at the next open.
/// Out at the next open after a close through the average against the trade.
pub fn double_cross(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let s = sides(&x.c);
    let mut out = vec![];
    let mut free = from;
    for b in from.max(6)..to {
        if b < free || s[b] == 0 || s[b - 1] != -s[b] { continue; }
        let d = s[b];
        // a = the first close through the average, at most 3 bars before the close back
        let Some(a) = (b.saturating_sub(3).max(5)..b).rev().find(|&a| s[a - 1] == d) else { continue };
        if s[a - 5..a].iter().any(|&v| v != d) { continue; }
        let e = b + 1;
        let exit = (e..to).find(|&k| s[k] == -d);
        let (j, px) = exit.map_or((to, x.c[to]), |k| (k + 1, x.o[k + 1]));
        let mut t = day_trade(d as f64, e, x.o[e], j, px, if exit.is_some() { "close through the average" } else { "open" }, "open", exit.is_none());
        t.signal_i = exit.unwrap_or(to);
        out.push(t);
        if exit.is_none() { break; }
        free = j;
    }
    out
}

/// A congestion (four closes inside a measuring bar) breaks one way: no trade. A later bar through the other side is
/// entered on a stop. Out on the close `hold` bars later; the book prints no stop.
pub fn second_side(x: &Ctx, from: usize, to: usize, tick: &dyn Fn(usize) -> f64, hold: usize) -> Vec<Trade> {
    let mut out = vec![];
    let mut pos: Option<(f64, usize, f64)> = None; // direction, entry bar, price
    let mut range: Option<(f64, f64)> = None; // not yet broken
    let mut other: Option<(f64, f64)> = None; // direction and level of the second side
    let trade = |(d, e, px): (f64, usize, f64), k: usize, why: &str, open: bool| {
        let mut t = day_trade(d, e, px, k, x.c[k], why, "stop", open);
        t.signal_i = k;
        t
    };
    for k in from..=to {
        if let Some((d, level)) = other {
            if pos.is_none() && d * ((if d > 0.0 { x.h[k] } else { x.l[k] }) - level) >= 0.0 {
                pos = Some((d, k, if d * (x.o[k] - level) >= 0.0 { x.o[k] } else { level }));
                other = None;
            }
        }
        if let Some((hi, lo)) = range {
            let (up, down) = (x.h[k] >= hi, x.l[k] <= lo);
            if up || down {
                range = None;
                // a bar through both sides leaves no first side to skip
                other = (up != down).then(|| if up { (-1.0, lo) } else { (1.0, hi) });
            }
        }
        if let Some(p) = pos {
            if k >= p.1 + hold { out.push(trade(p, k, &format!("{hold} bars held"), false)); pos = None; }
        }
        if pos.is_none() && range.is_none() && k >= from + 4 {
            let m = k - 4;
            if (m + 1..=k).all(|i| x.c[i] <= x.h[m] && x.c[i] >= x.l[m]) {
                range = Some((x.h[m] + tick(k + 1), x.l[m] - tick(k + 1)));
                other = None;
            }
        }
    }
    if let Some(p) = pos { out.push(trade(p, to, "open", true)); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rows(v: &[(f64, f64, f64, f64)]) -> Vec<crate::Row> {
        v.iter().enumerate().map(|(i, &(o, h, l, c))| crate::Row { ticker: "SPY".into(), date: format!("2020-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: None }).collect()
    }
    fn t(v: &Trade) -> (f64, usize, f64, usize, f64, usize) { (v.dir, v.legs[0].i, v.legs[0].px, v.exit_i, v.exit_px, v.signal_i) }

    #[test]
    fn double_cross_needs_a_steep_run_and_a_quick_return() {
        let flat = |c: &[f64]| rows(&c.iter().map(|&c| (c, c + 1., c - 1., c)).collect::<Vec<_>>());
        // rising (closes 5..=9 above), down through at 10, back up at 11: long at 12, out after the close below at 13
        let r = flat(&[10., 11., 12., 13., 14., 15., 16., 17., 18., 19., 12., 25., 26., 5., 6.]);
        let v = double_cross(&Ctx::new(&r, &r, &[]), 0, 14);
        assert_eq!(v.iter().map(t).collect::<Vec<_>>(), vec![(1.0, 12, 26., 14, 6., 13)]);
        // back up only 4 bars after the break: no trade
        let r = flat(&[10., 11., 12., 13., 14., 15., 16., 17., 18., 19., 12., 11., 10., 9., 30., 31.]);
        assert!(double_cross(&Ctx::new(&r, &r, &[]), 0, 15).is_empty());
    }

    #[test]
    fn second_side_skips_the_first_breakout() {
        let q = (10., 10.5, 9.5, 10.);
        let r = rows(&[(10., 11., 9., 10.), q, q, q, q, (10., 12., 9.8, 11.5), (11., 11., 8., 8.2), (8.2, 8.4, 7., 7.5), (7.5, 7.6, 7., 7.2)]);
        let v = second_side(&Ctx::new(&r, &r, &[]), 0, 8, &|_| 0.5, 2);
        assert_eq!(v.iter().map(t).collect::<Vec<_>>(), vec![(-1.0, 6, 8.5, 8, 7.2, 8)]);
    }

    #[test]
    fn both_cards_run_with_their_own_default_params() {
        let r = rows(&[(10., 11., 9., 10.); 12]);
        for id in ["jr_tbtb_double_cross", "jr_tbtb_second_side"] {
            let p = super::super::params(id).unwrap().iter().map(|d| (d.key.into(), d.def)).collect();
            assert!(super::super::run(id, &Ctx::new(&r, &r, &[]), 0, 11, &p).is_some(), "{id}");
        }
    }
}
