//! Joe Ross, Electronic Trading TNT III (D001113), R4 #1272: chapter 24 gap bar and weekly reversal, and the breakout on the other side.
//! Daily bars; a stop entry is not filled when the bar opens beyond it (pdf 309); exits follow the joe_ross_rules conventions.
use crate::connors::{Ctx, Leg, Trade};

#[derive(Clone, Copy)]
struct Pos { dir: f64, e: usize, px: f64, stop: f64 }

fn trade(p: Pos, k: usize, px: f64, why: &str, open: bool) -> Trade {
    Trade { dir: p.dir, legs: vec![Leg { i: p.e, px: p.px, w: 1.0 }], exit_i: k, exit_px: px, reason: why.into(), entry_kind: "stop", signal_i: k, open, exits: vec![] }
}
/// Stop entry of direction d at `level` on bar k.
fn fill(x: &Ctx, k: usize, d: f64, level: f64) -> bool {
    if d > 0.0 { x.o[k] < level && x.h[k] >= level } else { x.o[k] > level && x.l[k] <= level }
}
fn past(d: f64, v: f64, stop: f64) -> bool { d * (v - stop) <= 0.0 }
/// Resting stop on a bar after the entry bar: the open first, then the bar's range.
fn stopped(x: &Ctx, k: usize, p: Pos) -> Option<f64> {
    if past(p.dir, x.o[k], p.stop) { return Some(x.o[k]); }
    past(p.dir, if p.dir > 0.0 { x.l[k] } else { x.h[k] }, p.stop).then_some(p.stop)
}

/// pdf 306-309: a second bar that gaps away and closes in the far half is traded back through its extreme on the next bar.
pub fn gap_bar(x: &Ctx, from: usize, to: usize, tick: &dyn Fn(usize) -> f64) -> Vec<Trade> {
    let mut out = vec![];
    for k in from.max(2)..=to {
        let s = k - 1;
        let mid = (x.h[s] + x.l[s]) / 2.0;
        let d = if x.o[s] > x.h[s - 1] && x.c[s] < mid { -1.0 } else if x.o[s] < x.l[s - 1] && x.c[s] > mid { 1.0 } else { continue };
        let level = if d > 0.0 { x.h[s] + tick(k) } else { x.l[s] - tick(k) };
        if !fill(x, k, d, level) { continue; }
        let p = Pos { dir: d, e: k, px: level, stop: if d > 0.0 { x.l[s] - tick(k) } else { x.h[s] + tick(k) } };
        // on the entry bar only the close proves the stop came after the fill
        out.push(if past(d, x.c[k], p.stop) { trade(p, k, p.stop, "stop", false) } else { trade(p, k, x.c[k], "close of the entry day", false) });
    }
    out
}

/// pdf 310-312: weekly reversal bar, entry and breakeven stop on daily bars, out at the end of the entry week.
pub fn weekly_reversal(x: &Ctx, from: usize, to: usize, tick: &dyn Fn(usize) -> f64, look: usize) -> Vec<Trade> {
    let (w, last) = crate::books::btp::weekly(&x.r[..=to]);
    let (mut out, mut pos): (Vec<Trade>, Option<Pos>) = (vec![], None);
    let mut j = 0; // week of bar k
    let mut done = usize::MAX; // signal week already traded
    for k in 0..=to {
        while last[j] < k { j += 1; }
        // the week is over when the next row starts a new one
        let week_end = k == last[j] && (k < to || x.r.get(k + 1).map_or(false, |n| crate::books::btp::weekly(&[x.r[k].clone(), n.clone()]).0.len() == 2));
        if let Some(p) = pos {
            if let Some(px) = stopped(x, k, p) { out.push(trade(p, k, px, "breakeven stop", false)); pos = None; }
            else if week_end { out.push(trade(p, k, x.c[k], "end of the entry week", false)); pos = None; }
            continue;
        }
        if k < from || j < look + 1 || done == j { continue; }
        let s = &w[j - 1];
        let mid = (s.high + s.low) / 2.0;
        let before = w[j - 1 - look].close;
        let d = if s.close > before && s.close < s.open && s.close < mid { -1.0 } else if s.close < before && s.close > s.open && s.close > mid { 1.0 } else { continue };
        let level = if d > 0.0 { s.high + tick(k) } else { s.low - tick(k) };
        if !fill(x, k, d, level) { continue; }
        done = j;
        let first = Pos { dir: d, e: k, px: level, stop: if d > 0.0 { s.low - tick(k) } else { s.high + tick(k) } };
        if past(d, x.c[k], first.stop) { out.push(trade(first, k, first.stop, "initial stop", false)); }
        else if week_end { out.push(trade(first, k, x.c[k], "end of the entry week", false)); }
        // the trade-through has shown a profit, so from the next bar the stop is breakeven
        else { pos = Some(Pos { stop: level, ..first }); }
    }
    if let Some(p) = pos { out.push(trade(p, to, x.c[to], "open", true)); }
    out
}

/// pdf 319-321 (congestion: pdf 99-100): take the first breakout of the measuring bar's range, reverse on the other side.
pub fn second_break(x: &Ctx, from: usize, to: usize, tick: &dyn Fn(usize) -> f64, hold: usize) -> Vec<Trade> {
    let (mut out, mut pos): (Vec<Trade>, Option<Pos>) = (vec![], None);
    let mut range: Option<(f64, f64)> = None; // both sides armed
    let mut other: Option<(f64, f64, f64)> = None; // after the first breakout: (direction, level, its stop) of the other side
    for k in from..=to {
        let mut entered = false;
        if let Some((hi, lo)) = range {
            let (up, down) = (x.h[k] >= hi, x.l[k] <= lo);
            if up || down {
                range = None;
                // a bar through both sides, or opening beyond one, gives no trade
                let d = if up { 1.0 } else { -1.0 };
                let level = if up { hi } else { lo };
                if !(up && down) && fill(x, k, d, level) {
                    let back = if up { lo } else { hi };
                    pos = Some(Pos { dir: d, e: k, px: level, stop: back });
                    other = Some((-d, back, level));
                    entered = true;
                }
            }
        }
        if let Some((d, level, stop)) = other.filter(|_| !entered) {
            let through = if d > 0.0 { x.h[k] >= level } else { x.l[k] <= level };
            if through {
                let px = if d > 0.0 { x.o[k].max(level) } else { x.o[k].min(level) };
                if let Some(p) = pos { out.push(trade(p, k, px, "reversed", false)); }
                pos = Some(Pos { dir: d, e: k, px, stop });
                other = None;
                if past(d, x.c[k], stop) { out.push(trade(pos.take().unwrap(), k, stop, "stop", false)); }
                continue;
            }
        }
        if let Some(p) = pos {
            if !entered {
                // the first trade's stop is the reversing order above, so only the reversed trade has one left
                if other.is_none() { if let Some(px) = stopped(x, k, p) { out.push(trade(p, k, px, "stop", false)); pos = None; continue; } }
                if k >= p.e + hold { out.push(trade(p, k, x.c[k], &format!("{hold} bars held"), false)); pos = None; }
            }
        }
        if pos.is_none() && range.is_none() && k >= from + 4 {
            let m = k - 4;
            if (m + 1..=k).all(|i| x.c[i] <= x.h[m] && x.c[i] >= x.l[m]) {
                range = Some((x.h[m] + tick(k), x.l[m] - tick(k)));
                other = None;
            }
        }
    }
    if let Some(p) = pos { out.push(trade(p, to, x.c[to], "open", true)); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rows(v: &[(f64, f64, f64, f64)]) -> Vec<crate::Row> {
        v.iter().enumerate().map(|(i, &(o, h, l, c))| crate::Row { ticker: "SPY".into(), date: format!("2020-01-{:02}", i + 6), open: o, high: h, low: l, close: c, volume: None }).collect()
    }
    fn t(v: &Trade) -> (f64, usize, f64, usize, f64) { (v.dir, v.legs[0].i, v.legs[0].px, v.exit_i, v.exit_px) }

    #[test]
    fn gap_bar_sells_the_trade_through_and_never_a_gap() {
        let r = rows(&[(10., 11., 9., 10.), (12., 13., 11.5, 11.6), (12., 12.2, 11., 11.2)]);
        assert_eq!(gap_bar(&Ctx::new(&r, &r, &[]), 0, 2, &|_| 0.5).iter().map(t).collect::<Vec<_>>(), vec![(-1.0, 2, 11.0, 2, 11.2)]);
        let r = rows(&[(10., 11., 9., 10.), (12., 13., 11.5, 11.6), (10.5, 12., 10., 11.)]); // opens below the level
        assert!(gap_bar(&Ctx::new(&r, &r, &[]), 0, 2, &|_| 0.5).is_empty());
    }

    #[test]
    fn weekly_reversal_trades_through_and_leaves_at_the_week_end() {
        let mut r = rows(&[(10., 11., 9., 10.), (14., 15., 11., 11.5), (12., 12., 10.5, 10.8), (10., 10.2, 9.5, 9.8), (9.8, 9.9, 9.7, 9.8)]);
        for (row, d) in r.iter_mut().zip(["2020-01-06", "2020-01-13", "2020-01-20", "2020-01-21", "2020-01-27"]) { row.date = d.into(); }
        let v = weekly_reversal(&Ctx::new(&r, &r, &[]), 0, 4, &|_| 0.5, 1);
        assert_eq!(v.iter().map(t).collect::<Vec<_>>(), vec![(-1.0, 2, 10.5, 3, 9.8)]);
    }

    #[test]
    fn second_break_reverses_at_the_other_side() {
        let r = rows(&[(10., 11., 9., 10.), (10., 10.5, 9.5, 10.), (10., 10.5, 9.5, 10.), (10., 10.5, 9.5, 10.), (10., 10.5, 9.5, 10.),
            (10., 12., 9.8, 11.5), // up through 11.5
            (11., 11., 8., 8.2),   // down through 8.5: reverse
            (8.2, 8.4, 7., 7.5)]);
        let v = second_break(&Ctx::new(&r, &r, &[]), 0, 7, &|_| 0.5, 5);
        assert_eq!(v.iter().map(t).collect::<Vec<_>>(), vec![(1.0, 5, 11.5, 6, 8.5), (-1.0, 6, 8.5, 7, 7.5)]);
        assert!(v[1].open);
    }
}
