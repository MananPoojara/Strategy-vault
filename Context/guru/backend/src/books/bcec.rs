//! Thomas Bulkowski, "Encyclopedia of Candlestick Charts" (Wiley 2008, catalogue row D010801; book id `bcec`), ch.3 Eight New Price Lines (pdf pp.51-61): audit report
//! audit-reads/reports/D010801.md. Daily bars of US stocks. Lane K5 (20 Dec 2026, TA category). Only this chapter is coded; Below the Stomach (ch.11, pp.132-138) needs a "tall" white candle
//! and a market-regime table that the book does not define in numbers, so it is not coded.
//! Four counted choices (R4 #1152): unverified.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "bcec";
const ID: &str = "bcec_eight";

const NOTE: &str = "[4 counted unstated choices (#339/#400, #1152); UNVERIFIED] Printed (pdf pp.52-55, 59-60): eight consecutively higher highs, no pattern inside another; the breakout is a close above the pattern's highest high (upward) or below the low of the last candle line (downward), with no time limit; upward target = highest high + height/6, downward target = highest high - height/3, height = highest high - lowest low of the pattern. Choices: (1) of a longer run only the first eight bars are the pattern; (2) the fill is the close of the breakout day, the page prints no entry order; (3) the book gives no exit if the target is missed, so a stop sits at the other side of the breakout (the last candle low for a long, the pattern high for a short); (4) no trade when the breakout close is already at or past the target. US stocks only; the held stocks are survivors (#239). The book's own target-hit rates are not reproduced.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Bulkowski eight new price lines: breakout close, measure-rule target (height/6 up, height/3 down)", group: "Bulkowski · Encyclopedia of Candlestick Charts", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Look for a series of eight consecutively higher highs (each shadow is above the prior one)\"; no pattern inside another (pp.52-53)",
            "E|close above the pattern's highest high (long) or below the low of the last candle line (short) (p.53)",
            "X|measure rule: upward target = highest high + height/6, downward target = highest high - height/3, height = highest high - lowest low of the pattern (p.55, sample trade p.60)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("bcec_eight", "Bulkowski eight new price lines", "8 bars, breakout close, stop at the other side")) }
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let mut pend: Option<(f64, f64, f64)> = None; // highest high, lowest low, last candle low
    let mut pos: Option<(f64, usize, f64, f64, f64)> = None; // dir, entry bar, fill, stop, target
    let mut out: Vec<Trade> = Vec::new();
    let mk = |d: f64, e: usize, epx: f64, t: usize, tpx: f64, why: &str, open: bool| Trade { dir: d, legs: vec![Leg { i: e, px: epx, w: 1.0 }], exit_i: t, exit_px: tpx, reason: why.into(), entry_kind: "close", signal_i: e, open, exits: vec![] };
    for t in from.max(8)..=to {
        if let Some((d, e, fill, stop, tgt)) = pos.filter(|p| p.1 < t) {
            let hit = if d < 0. {
                if x.o[t] >= stop { Some((x.o[t], "stop")) } else if x.o[t] <= tgt { Some((x.o[t], "target")) } else if x.h[t] >= stop { Some((stop, "stop")) }
                else if x.l[t] <= tgt { Some((tgt, "target")) } else { None }
            } else {
                if x.o[t] <= stop { Some((x.o[t], "stop")) } else if x.o[t] >= tgt { Some((x.o[t], "target")) } else if x.l[t] <= stop { Some((stop, "stop")) }
                else if x.h[t] >= tgt { Some((tgt, "target")) } else { None }
            };
            if let Some((px, why)) = hit { out.push(mk(d, e, fill, t, px, why, false)); pos = None; }
        }
        if pos.is_none() {
            if let Some((hh, ll, lastlow)) = pend {
                if x.c[t] > hh {
                    let tgt = hh + (hh - ll) / 6.;
                    if tgt > x.c[t] { pos = Some((1., t, x.c[t], lastlow, tgt)); }
                    pend = None;
                }
                else if x.c[t] < lastlow {
                    let tgt = hh - (hh - ll) / 3.;
                    if tgt < x.c[t] { pos = Some((-1., t, x.c[t], hh, tgt)); }
                    pend = None;
                }
            }
        }
        if pos.is_none() && pend.is_none() && (t - 7..=t).skip(1).all(|k| x.h[k] > x.h[k - 1]) && x.h[t - 7] <= x.h[t - 8] {
            let hh = x.h[t];
            let ll = (t - 7..=t).map(|k| x.l[k]).fold(f64::MAX, f64::min);
            pend = Some((hh, ll, x.l[t]));
        }
    }
    if let Some((d, e, fill, _, _)) = pos { out.push(mk(d, e, fill, to, x.c[to], "open", true)); }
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
        let mut b: Vec<_> = (0..4).map(|_| (10., 10.3, 9.7, 10.)).collect();
        for i in 0..8 { let v = 10. + 0.5 * i as f64; b.push((v, v + 0.3, v - 0.3, v + 0.2)); } // highs 10.3 (equal, no new high), 10.8 ... 13.8
        b
    }
    #[test]
    fn eight_new_highs_then_a_close_above_the_high_buys_and_the_height_over_six_target_covers() {
        let mut b = base();
        b.push((13.9, 14.1, 13.8, 14.0));  // breakout close 14.0 > 13.8
        b.push((14.1, 14.6, 14.0, 14.5));  // target 13.8 + 4.1/6 = 14.483
        let r = rows(&b);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1, "{:?}", t.iter().map(|t| (t.dir, t.legs[0].i, t.exit_i, t.reason.clone())).collect::<Vec<_>>());
        assert!(t[0].dir > 0. && t[0].legs[0].i == 12 && t[0].exit_i == 13 && t[0].reason == "target" && (t[0].exit_px - (13.8 + 4.1 / 6.)).abs() < 1e-9);
    }
    #[test]
    fn a_close_below_the_last_low_sells_with_the_height_over_three_target_below_the_high() {
        let mut b = base();
        b.push((13.4, 13.5, 12.9, 13.0));  // close 13.0 < last low 13.2: short; target 13.8 - 4.1/3 = 12.433
        b.push((12.9, 13.0, 12.3, 12.5));  // low 12.3 <= target
        let r = rows(&b);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() == 1 && t[0].dir < 0. && t[0].reason == "target" && (t[0].exit_px - (13.8 - 4.1 / 3.)).abs() < 1e-9);
    }
    #[test]
    fn a_ninth_new_high_does_not_make_a_second_pattern() {
        let mut b = base();
        b.push((13.9, 14.0, 13.7, 13.8)); // ninth new high 14.0 > 13.8, close inside: no breakout
        let r = rows(&b);
        let x = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
    }
}
