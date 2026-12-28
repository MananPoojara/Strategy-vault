//! Tom Dorsey, "Dorsey's Trading Tips: A Playbook for Stock Market Success" (Bloomberg Press 2000; catalogue row D051139; book id `dotip`), Ch.1-2 "Building a Foundation: Point and Figure Basics" and the
//! chart patterns (PDF pp.24-47; audit report audit-reads/reports/D051139.md Rule 1, PDF pp.32-40): daily high/low point-and-figure chart, standard box scale (1/4 point from $0 to $5, 1/2 from $5 to $20, 1 from $20 to $100,
//! 2 from $100 to $200, 4 above $200, PDF p.40), 3-box reversal; "An X (up) column exceeds the previous X (up) column. The simplest of all buy signals" (double top); the sell signal is an O column that exceeds the previous
//! O column (double bottom). Lane K3 (19 Dec 2026, TA category, R4 #502). Reference authors/conv-1123/K3/dotip/dotip_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "dotip";
const ID: &str = "dotip_double_top";

const NOTE: &str = "[Declared adaptation (R4 #340/#364) + 4 counted unstated readings (#339/#400)] Printed (PDF pp.32-40): a daily high/low point-and-figure chart on the standard box scale (a quarter point per box up to $5, a half point from $5 to $20, one point from $20 to $100, two points from $100 to $200, four points above $200; the book stresses these changes are not percentages) with the 3-box reversal and at least 3 boxes in a column; buy signal: an X column exceeds the previous X column (a double top, 'the simplest of all buy signals'); sell signal: an O column exceeds (falls below) the previous O column (a double bottom). The book reports 14 signals in the Dow Jones 20 Bond Average since 1992, 11 of them profitable (p.103); the bond average is not in the vault, so that is not compared. Run on the US ETFs in the vault, whose prices are real dollar prices (a fixed dollar scale on split-adjusted stock prices is not read, R4 #166). Unstated: (1) the chart starts with the first close as an X, the box ladder is the table above at each price (a column keeps one box size because boxes are counted on the ladder), and a day is one chart move (a column is extended when the high fills a new box, otherwise the low is tested for a reversal, and mirrored); (2) a signal acts the day a column first passes the previous column of its kind, filled at the price of the first box past it or at the open if it gaps through (a high fills an X box at or above its price, a low fills an O box only at or below its price, D051140 pdf pp.44, 46); (3) long and flat: a buy signal opens a long, a sell signal closes it, shorting on the double bottom is option p.short = 1 (the book also sells short); (4) one unit, no costs, a long open at the end of the data is marked at the last close. The book's second rule (buy the first 3-box reversal up after 18 or more Os straight down, the double bottom as stop), the bullish percent index and the 5-day moving average filters are not coded.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Dorsey point-and-figure: buy when an X column exceeds the previous X column, sell when an O column exceeds the previous O column", group: "Dorsey · Trading Tips", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|Standard scale: \"1/4 point per box from $0 to $5, 1/2 point per box from $5 to $20, 1 point per box from $20 to $100, 2 points per box from $100 to $200, 4 points per box above $200\"; 3-box reversal, daily high and low (PDF pp.32-40)",
            "E|\"An X (up) column exceeds the previous X (up) column. The simplest of all buy signals.\" (p.35, the double top buy signal)",
            "X|The sell signal is an O (down) column that exceeds the previous O column, the double bottom (PDF pp.35-40)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("dotip_double_top", "P&F double top buy / double bottom sell", "standard box scale, 3-box reversal")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("rev", "Reversal in boxes (printed 3)", 3., 1., 6., 1.), p("short", "0 = long and flat; 1 = also sell short on the double bottom", 0., 0., 1., 1.)])
}

/// the box index on the standard ladder: quarter point to $5 (20 boxes), half point to $20 (30), one point to $100 (80), two points to $200 (50), four points above
pub(crate) fn level(p: f64) -> i64 {
    if p < 5. { (p / 0.25 + 1e-9).floor() as i64 }
    else if p < 20. { 20 + ((p - 5.) / 0.5 + 1e-9).floor() as i64 }
    else if p < 100. { 50 + ((p - 20.) + 1e-9).floor() as i64 }
    else if p < 200. { 130 + ((p - 100.) / 2. + 1e-9).floor() as i64 }
    else { 180 + ((p - 200.) / 4. + 1e-9).floor() as i64 }
}
/// box reached by a low: the smallest box whose price is at or above it (a low of 28.875 reads as 29, D051140 pdf pp.44, 46; R4 #1051)
pub(crate) fn level_low(p: f64) -> i64 { let k = level(p); if price_of(k) < p - 1e-9 { k + 1 } else { k } }
/// the lower edge price of a box index
pub(crate) fn price_of(k: i64) -> f64 {
    if k < 20 { k as f64 * 0.25 } else if k < 50 { 5. + (k - 20) as f64 * 0.5 } else if k < 130 { 20. + (k - 50) as f64 } else if k < 180 { 100. + (k - 130) as f64 * 2. } else { 200. + (k - 180) as f64 * 4. }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let rev = p.get("rev").copied().unwrap_or(3.).round().max(1.) as i64;
    let short = p.get("short").copied().unwrap_or(0.) >= 0.5;
    // columns: (up, lo, hi)
    let mut cols: Vec<(bool, i64, i64)> = vec![(true, level(x.c[from]), level(x.c[from]))];
    let mut pos: Option<(f64, usize, f64)> = None;
    let mut out: Vec<Trade> = Vec::new();
    let mk = |d: f64, e: usize, epx: f64, t: usize, tpx: f64, why: &str, open: bool| Trade { dir: d, legs: vec![Leg { i: e, px: epx, w: 1.0 }], exit_i: t, exit_px: tpx, reason: why.into(), entry_kind: "stop", signal_i: e, open, exits: vec![] };
    for i in from + 1..=to {
        let (hb, lb) = (level(x.h[i]), level_low(x.l[i]));
        let n0 = cols.len();
        let (old_hi, old_lo) = (cols[n0 - 1].2, cols[n0 - 1].1);
        let mut created = false;
        let cur = &mut cols[n0 - 1];
        if cur.0 {
            if hb > cur.2 { cur.2 = hb; } else if lb <= cur.2 - rev { let c = (false, lb, cur.2 - 1); cols.push(c); created = true; }
        } else if lb < cur.1 { cur.1 = lb; } else if hb >= cur.1 + rev { let c = (true, cur.1 + 1, hb); cols.push(c); created = true; }
        let n = cols.len();
        let prev_same = (0..n - 1).rev().find(|&k| cols[k].0 == cols[n - 1].0);
        let Some(ps) = prev_same else { continue };
        let cur = cols[n - 1];
        if cur.0 && cur.2 > cols[ps].2 && (created || old_hi <= cols[ps].2) {
            // buy signal: the current X column passes the previous X column's top
            let line = price_of(cols[ps].2 + 1);
            if let Some((d, e, epx)) = pos { if d < 0. { out.push(mk(d, e, epx, i, x.o[i].max(line), "double top buy signal", false)); pos = None; } }
            if pos.is_none() { pos = Some((1., i, x.o[i].max(line))); }
        } else if !cur.0 && cur.1 < cols[ps].1 && (created || old_lo >= cols[ps].1) {
            let line = price_of(cols[ps].1 - 1); // first box below the passed one
            if let Some((d, e, epx)) = pos { if d > 0. { out.push(mk(d, e, epx, i, x.o[i].min(line), "double bottom sell signal", false)); pos = None; } }
            if short && pos.is_none() { pos = Some((-1., i, x.o[i].min(line))); }
        }
    }
    if let Some((d, e, epx)) = pos { out.push(mk(d, e, epx, to, x.c[to], "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn the_standard_scale_ladder() {
        assert_eq!((level(4.99), level(5.0), level(19.99), level(20.0), level(99.99), level(100.0), level(199.99), level(200.0), level(204.0)), (19, 20, 49, 50, 129, 130, 179, 180, 181));
        for k in [0, 19, 20, 49, 50, 129, 130, 179, 180, 200] { assert_eq!(level(price_of(k)), k); }
    }
    #[test]
    fn a_double_top_buys_and_a_double_bottom_sells() {
        // $20-$100 band, one point per box. Day highs and lows in dollars: X 50-55, O 52-54 (low 52 = 55-3), X 53-56 (high 56 passes the previous top 55: buy at the line 56.00),
        // O 53-55 (low 53 = 56-3), X back 54-55 (does not pass 56), O down to 51 (passes the previous O low 52: double bottom sell at 51.00)
        let days: [(f64, f64); 7] = [(50.5, 50.2), (55.5, 50.2), (54.9, 52.0), (56.5, 53.2), (55.9, 53.0), (55.2, 54.1), (54.9, 51.0)];
        let r: Vec<Row> = days.iter().enumerate().map(|(i, (h, l))| Row { ticker: "T".into(), date: format!("2000-01-{:02}", i + 3), open: (*h + *l) / 2.0, high: *h, low: *l, close: *h - 0.1, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1, "{:?}", t.iter().map(|t| (t.legs[0].i, t.exit_i, t.legs[0].px, t.exit_px)).collect::<Vec<_>>());
        assert_eq!((t[0].legs[0].i, t[0].exit_i), (3, 6));
        assert!((t[0].legs[0].px - 56.0).abs() < 1e-9 && (t[0].exit_px - 51.0).abs() < 1e-9);
        // Dorsey's own readings: a low of 28.875 is 29; from a top of 50 the low must reach 47 (pdf pp.44, 46)
        assert_eq!((price_of(level_low(28.875)), price_of(level_low(47.5)), price_of(level_low(47.0)), price_of(level(28.875))), (29.0, 48.0, 47.0, 28.0));
        assert!(run("x", &x, 0, 3, &Params::new()).is_none());
    }
}
