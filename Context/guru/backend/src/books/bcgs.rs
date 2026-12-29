//! Thomas Bulkowski, "Getting Started in Chart Patterns" (Wiley, 2nd/3rd ed., catalogue row D010849; book id `bcgs`), ch.5 High and Tight Flag (pdf pp.68-73) and the volatility stop (ch.7, pdf p.229):
//! audit report audit-reads/reports/D010849.md. Daily bars of US stocks. Lane K5 (20 Dec 2026, TA category). Same family as bcep and bcec (Bulkowski group, one card per pattern).
//! Four counted choices (R4 #1152): unverified.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "bcgs";
const ID: &str = "bcgs_hightight";

const NOTE: &str = "[4 counted unstated choices (#339/#400, #1152); UNVERIFIED] Printed (pdf pp.68-73, 229): price climbs at least 90 percent in two months or less and then pauses; wait for a close above the pattern high and buy (the case study buys at the next open); stops below the prior valley, below the pattern, or a volatility stop (average daily high-low range of the last month times 1.5 below the current low); target: half the pattern height (lowest valley of the two months to the top) added to the top of the pattern; do not trade the flag after an extended downturn (p.70). Choices: (1) the pause starts at the peak and is at least 5 days; (2) it is at most 19 days (the book says 5 to 19 days tend to do better, and sets no limit); (3) of the three printed stops the volatility stop is used; (4) extended downturn means the close at the start of the two-month rise is below the close one year (252 bars) earlier. Two months are 42 bars. The stop is taken first when one bar spans stop and target. US stocks only; the held stocks are survivors (#239). The book's own results are not reproduced.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Bulkowski high and tight flag: close above the pattern high after a 90 percent rise, volatility stop, half-height target", group: "Bulkowski · Getting Started in Chart Patterns", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Price should climb at least 90% in two months or less\"; after the rise price pauses in a congestion area (p.54)",
            "E|\"Wait for price to close above the pattern high. Buy the stock.\" (p.57)",
            "X|volatility stop: average daily high-low range of the last month x 1.5 subtracted from the current low (p.215); target: half the pattern height added to the top of the pattern (p.58)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("bcgs_hightight", "Bulkowski high and tight flag", "90 percent in 42 bars, flag 5 to 19 bars, not after a year-long decline")) }
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let (pole, rise, fmin, fmax, vol, year) = (42usize, 0.90, 5usize, 19usize, 21usize, 252usize);
    let mut order: Option<(usize, f64, f64)> = None; // breakout bar, stop, target
    let mut pos: Option<(usize, f64, f64, f64, usize)> = None; // entry bar, fill, stop, target, breakout bar
    let mut out: Vec<Trade> = Vec::new();
    let mk = |e: usize, epx: f64, a: usize, t: usize, tpx: f64, why: &str, open: bool| Trade { dir: 1., legs: vec![Leg { i: e, px: epx, w: 1.0 }], exit_i: t, exit_px: tpx, reason: why.into(), entry_kind: "open", signal_i: a, open, exits: vec![] };
    for t in from.max(pole + fmin)..=to {
        if let Some((a, stop, tgt)) = order.take() { pos = Some((t, x.o[t], stop, tgt, a)); }
        if let Some((e, fill, stop, tgt, a)) = pos {
            let hit = if x.o[t] <= stop { Some((x.o[t], "stop")) } else if x.o[t] >= tgt { Some((x.o[t], "target")) } else if x.l[t] <= stop { Some((stop, "stop")) }
                else if x.h[t] >= tgt { Some((tgt, "target")) } else { None };
            if let Some((px, why)) = hit { out.push(mk(e, fill, a, t, px, why, false)); pos = None; }
        }
        if pos.is_some() { continue; }
        for n in (fmin..=fmax).rev() {
            let p = t - n;
            if p + 1 < pole + year { continue; }
            if x.c[p + 1 - pole] < x.c[p + 1 - pole - year] { continue; } // p.70: not after an extended downturn
            let top = (p..t).map(|k| x.h[k]).fold(f64::MIN, f64::max);
            if x.h[p] < top || x.c[t] <= top { continue; }
            let low = (p + 1 - pole..=p).map(|k| x.l[k]).fold(f64::MAX, f64::min);
            if low <= 0. || (top - low) / low < rise { continue; }
            let range = (t + 1 - vol..=t).map(|k| x.h[k] - x.l[k]).sum::<f64>() / vol as f64;
            order = Some((t, x.l[t] - 1.5 * range, top + (top - low) / 2.));
            break;
        }
    }
    if let Some((e, fill, _, _, a)) = pos { out.push(mk(e, fill, a, to, x.c[to], "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(b: &[(f64, f64, f64, f64)]) -> Vec<Row> {
        b.iter().enumerate().map(|(i, v)| Row { ticker: "basket:us_sp500:XYZ".into(), date: format!("2000-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: v.0, high: v.1, low: v.2, close: v.3, volume: None }).collect()
    }
    fn base() -> Vec<(f64, f64, f64, f64)> {
        let mut b: Vec<_> = (0..345).map(|_| (10., 10.2, 9.8, 10.)).collect();
        for v in [11., 13., 15., 17., 19.] { b.push((v - 1., v + 0.5, v - 1., v)); }        // pole, peak high 19.5 on the last bar (bar 49)
        for _ in 0..6 { b.push((18.5, 19.0, 18.0, 18.4)); }                                  // flag, 6 bars below the peak
        b.push((19., 20., 18.9, 19.8));                                                       // bar 56: close above 19.5
        b
    }
    #[test]
    fn a_close_above_the_flag_high_after_a_doubling_buys_and_the_half_height_target_covers() {
        let mut b = base();
        b.push((20., 24.5, 19.9, 24.4));
        let r = rows(&b);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1, "{:?}", t.iter().map(|t| (t.legs[0].i, t.exit_i, t.reason.clone())).collect::<Vec<_>>());
        assert!(t[0].legs[0].i == 357 && t[0].exit_i == 357 && t[0].reason == "target" && (t[0].exit_px - (19.5 + (19.5 - 9.8) / 2.)).abs() < 1e-9);
    }
    #[test]
    fn the_volatility_stop_sits_one_and_a_half_ranges_below_the_breakout_low() {
        let mut b = base();
        b.push((19.5, 19.6, 15.0, 15.5));
        let r = rows(&b);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        let avg = ((0..21).map(|k| r[356 - k].high - r[356 - k].low).sum::<f64>()) / 21.;
        assert!(t.len() == 1 && t[0].reason == "stop" && (t[0].exit_px - (18.9 - 1.5 * avg)).abs() < 1e-9);
    }
    #[test]
    fn a_rise_of_less_than_ninety_percent_is_not_a_pattern() {
        let mut b: Vec<_> = (0..345).map(|_| (10., 10.2, 9.8, 10.)).collect();
        for v in [10.5, 11.5, 12.5, 13.5, 14.5] { b.push((v - 0.5, v + 0.5, v - 0.5, v)); } // peak 15.0: 53 percent above 9.8
        for _ in 0..6 { b.push((14.2, 14.6, 14.0, 14.3)); }
        b.push((14.7, 15.5, 14.6, 15.3)); // closes above the peak, but the rise is under 90 percent
        b.push((15.4, 20., 15.3, 19.9));
        let r = rows(&b);
        let x = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
    }
}
