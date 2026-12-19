//! Thomas Bulkowski, "Getting Started in Chart Patterns" (Wiley, 2nd/3rd ed., catalogue row D010849; book id `bcgs`), ch.5 High and Tight Flag (pdf pp.68-73) and the volatility stop (ch.7, pdf p.229):
//! audit report audit-reads/reports/D010849.md. Daily bars of US stocks. Lane K5 (20 Dec 2026, TA category). Same family as bcep and bcec (Bulkowski group, one card per pattern).
//! WITHHELD: at least six counted readings (R4 #484), no figures published.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "bcgs";
const ID: &str = "bcgs_hightight";

const NOTE: &str = "[Declared adaptation (R4 #340/#364); WITHHELD, at least six counted readings > 4 (R4 #484), no figures] Printed (pdf pp.68-73, 229): price climbs at least 90 percent in two months or less, then pauses in a congestion area (flag); buy on a close above the pattern high (the highest peak); stop below the prior valley, below the pattern, or a volatility stop (average daily high-low range of the last month times 1.5 subtracted from the current low); target by the measure rule: half the pattern height (lowest valley in the two months to the top of the pattern) added to the top of the pattern. Counted readings: (1) two months = 42 trading bars, the pole low is the lowest low in the 42 bars up to the peak; (2) the flag runs 5 to 19 bars from the peak to the breakout close (the book prefers 5 to 19 days, and gives no limit); (3) of the three stops the volatility stop is used, with a 21-bar range and the low of the breakout bar; (4) the fill is the close of the breakout bar (the book's case study bought at the next open); (5) the book prints no time exit, so an open trade is closed at the close 60 bars after entry; (6) the book's example adds half the height to the flag's lowest valley (26.19 + 13.69 = 39.88) while its bullet says to add it to the top of the pattern: the bullet is used; (7) after an exit the same flag can trigger again on any later close above the same peak while that peak is 5 to 19 bars back, and no cap on re-entries is coded. Not coded: the downtrend warning (no flag after a long decline), the falling-volume requirement and any limit on how deep the flag falls. Stop and target are first checked the bar after the entry, so nothing exits on the entry bar; when one later bar spans both stop and target the stop is taken first, and that share is not measured and must be measured before any un-hold. Daily bars of held US stocks (survivorship #239).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Bulkowski high and tight flag: close above the pattern high after a 90 percent rise, volatility stop, half-height target", group: "Bulkowski · Getting Started in Chart Patterns", session: 0,
        dir: "Long", status: Status::NotTestable("withheld: at least six counted readings (R4 #484), no figures"), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Price should climb at least 90% in two months or less\"; after the rise price pauses in a congestion area (p.54)",
            "E|\"Wait for price to close above the pattern high. Buy the stock.\" (p.57)",
            "X|volatility stop: average daily high-low range of the last month x 1.5 subtracted from the current low (p.215); target: half the pattern height added to the top of the pattern (p.58)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("bcgs_hightight", "Bulkowski high and tight flag", "90 percent in 42 bars, flag 5 to 19 bars, time exit 60 bars")) }
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let (pole, rise, fmin, fmax, vol, hold) = (42usize, 0.90, 5usize, 19usize, 21usize, 60usize);
    let mut pos: Option<(usize, f64, f64, f64)> = None; // entry bar, fill, stop, target
    let mut out: Vec<Trade> = Vec::new();
    let mk = |e: usize, epx: f64, t: usize, tpx: f64, why: &str, open: bool| Trade { dir: 1., legs: vec![Leg { i: e, px: epx, w: 1.0 }], exit_i: t, exit_px: tpx, reason: why.into(), entry_kind: "close", signal_i: e, open, exits: vec![] };
    for t in from.max(pole + fmin)..=to {
        if let Some((e, fill, stop, tgt)) = pos.filter(|p| p.0 < t) {
            let hit = if x.o[t] <= stop { Some((x.o[t], "stop")) } else if x.l[t] <= stop { Some((stop, "stop")) }
                else if x.o[t] >= tgt { Some((x.o[t], "target")) } else if x.h[t] >= tgt { Some((tgt, "target")) }
                else if t >= e + hold { Some((x.c[t], "time")) } else { None };
            if let Some((px, why)) = hit { out.push(mk(e, fill, t, px, why, false)); pos = None; }
        }
        if pos.is_some() { continue; }
        for n in (fmin..=fmax).rev() {
            let p = t - n;
            if p + 1 < pole { continue; }
            let top = (p..t).map(|k| x.h[k]).fold(f64::MIN, f64::max);
            if x.h[p] < top || x.c[t] <= top { continue; }
            let low = (p + 1 - pole..=p).map(|k| x.l[k]).fold(f64::MAX, f64::min);
            if low <= 0. || (top - low) / low < rise { continue; }
            let range = (t + 1 - vol..=t).map(|k| x.h[k] - x.l[k]).sum::<f64>() / vol as f64;
            let (fill, stop, tgt) = (x.c[t], x.l[t] - 1.5 * range, top + (top - low) / 2.);
            if stop < fill { pos = Some((t, fill, stop, tgt)); }
            break;
        }
    }
    if let Some((e, fill, _, _)) = pos { out.push(mk(e, fill, to, x.c[to], "open", true)); }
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
        let mut b: Vec<_> = (0..45).map(|_| (10., 10.2, 9.8, 10.)).collect();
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
        assert!(t[0].legs[0].i == 56 && t[0].exit_i == 57 && t[0].reason == "target" && (t[0].exit_px - (19.5 + (19.5 - 9.8) / 2.)).abs() < 1e-9);
    }
    #[test]
    fn the_volatility_stop_sits_one_and_a_half_ranges_below_the_breakout_low() {
        let mut b = base();
        b.push((19.5, 19.6, 15.0, 15.5));
        let r = rows(&b);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        let avg = ((0..21).map(|k| r[56 - k].high - r[56 - k].low).sum::<f64>()) / 21.;
        assert!(t.len() == 1 && t[0].reason == "stop" && (t[0].exit_px - (18.9 - 1.5 * avg)).abs() < 1e-9);
    }
    #[test]
    fn a_rise_of_less_than_ninety_percent_is_not_a_pattern() {
        let mut b: Vec<_> = (0..45).map(|_| (10., 10.2, 9.8, 10.)).collect();
        for v in [10.5, 11.5, 12.5, 13.5, 14.5] { b.push((v - 0.5, v + 0.5, v - 0.5, v)); } // peak 15.0: 53 percent above 9.8
        for _ in 0..6 { b.push((14.2, 14.6, 14.0, 14.3)); }
        b.push((14.7, 15.5, 14.6, 15.3)); // closes above the peak, but the rise is under 90 percent
        b.push((15.4, 20., 15.3, 19.9));
        let r = rows(&b);
        let x = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
    }
}
