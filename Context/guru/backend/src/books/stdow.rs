//! Stanzione, "Dow Theory" (Part 3, pdf pp.1-8): each Dow average is in an uptrend after a higher low and a close above the previous reaction high, in a downtrend after a lower high and a close below the
//! previous reaction low (reactions of less than 3% ignored, p.3); the primary trend changes only when BOTH the Industrial and the Transportation averages agree (p.5-6); long while bullish, out (fixed income) while
//! bearish (pp.7-8); catalogue book D068480, audit report authors/catalog-1214/audit-reads/reports/D068480.md. Book id `stdow`. Lane K2 (catalogue 1214, 16 Dec 2026). Independent check authors/catalog-1214/K2w/stdow_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;

pub const BOOK: &str = "stdow";
const ID: &str = "stdow_primary";
pub const SERIES: &[&str] = &["DJ_INDUSTRIAL", "DJ_TRANSPORT"];

const NOTE: &str = "[Declared adaptation (R4 #340) + 4 counted unstated choices (#339)] The book describes the rule in words and reports Brown, Goetzmann and Kumar's 1929-1998 result (about +2% a year over buy-and-hold with less risk, -2.6% a year over the last 18 years), from a study that coded the rules with a neural network: those figures are the book's report, not a test of this reading, and are not compared (R4 #368). The card trades the context's own index or ETF close and reads the Norgate Dow Jones Industrial ($DJI) and Transportation ($DJT) closes (to 2020-09-04). (1) Swings: a reaction high (low) is confirmed when the close falls 3% below (rises 3% above) the running peak (trough) of the move, Hamilton's filter (p.3), on closes (2, p.2-3). Each average is in an UP trend once its last confirmed swing is a low higher than the previous confirmed low and the close exceeds the last confirmed reaction high; in a DOWN trend once its last confirmed swing is a high lower than the previous confirmed high and the close falls below the last confirmed reaction low; otherwise its trend is unchanged (no trend before the first such event); the first swing starts when a close is 3% away from the first close of the series. (3) The primary trend is bullish when both averages are in an up trend, bearish when both are down, otherwise unchanged ('in force until proven otherwise', p.6); there is no limit on how soon the second average must confirm. (4) The order is filled at the next bar's open, long the index while bullish and flat while bearish; the fixed-income leg (T-bills) earns nothing here; flat before the first signal. No costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Dow Theory primary trend: Industrials and Transports both confirm (3% reactions); long while bullish, flat while bearish", group: "Dow Theory (Part 3)", dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: SERIES, book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
            "F|\"A downtrend is considered valid until a higher low forms and the ensuing advance off of the higher low surpasses the previous reaction high.\" \"an uptrend is considered in place until a lower low forms and the ensuing decline exceeds the previous low\" (Part 3 p.1); \"excluding moves of less than 3%\" (p.3)",
            "E|\"for a primary trend buy or sell signal to be valid, both the Industrial Average and the Rail Average must confirm each other\" (p.5); \"When the system identified the primary trend as bullish, a long position was initiated\" (pp.7-8)",
            "X|\"When the system signaled a bearish primary trend, stocks were sold and the money was placed in fixed income instruments\" (pp.7-8)",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("stdow_primary", "Dow Theory primary trend", "Industrials + Transports, 3% reactions")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("swing", "Reaction filter, percent (3)", 3., 1., 10., 0.5)])
}

/// Trend of one average by day: +1 up, -1 down, 0 none yet. Series values that are not finite end the series (the state is kept, no new swing).
pub fn trends(c: &[f64], pct: f64) -> Vec<i8> {
    let mut out = vec![0i8; c.len()];
    let (mut state, mut dir) = (0i8, 0i8); // dir: +1 tracking a peak, -1 tracking a trough, 0 not started
    let (mut ext, mut start) = (f64::NAN, f64::NAN);
    let (mut hi, mut lo): (Vec<f64>, Vec<f64>) = (vec![], vec![]);
    let mut last_is_low = false;
    let f = pct / 100.;
    for i in 0..c.len() {
        let v = c[i];
        if !v.is_finite() { out[i] = state; continue; }
        if dir == 0 { if start.is_nan() { start = v; ext = v; } else if v >= start * (1. + f) { dir = 1; ext = v; } else if v <= start * (1. - f) { dir = -1; ext = v; } else { ext = ext; } }
        else if dir > 0 { if v > ext { ext = v; } else if v <= ext * (1. - f) { hi.push(ext); last_is_low = false; dir = -1; ext = v; } }
        else if v < ext { ext = v; } else if v >= ext * (1. + f) { lo.push(ext); last_is_low = true; dir = 1; ext = v; }
        if last_is_low && lo.len() >= 2 && lo[lo.len() - 1] > lo[lo.len() - 2] && !hi.is_empty() && v > *hi.last().unwrap() { state = 1; }
        else if !last_is_low && hi.len() >= 2 && hi[hi.len() - 1] < hi[hi.len() - 2] && !lo.is_empty() && v < *lo.last().unwrap() { state = -1; }
        out[i] = state;
    }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let sw = p.get("swing").copied().unwrap_or(3.);
    let (ind, tr) = (x.series("DJ_INDUSTRIAL")?, x.series("DJ_TRANSPORT")?);
    if ind.len() != x.c.len() || tr.len() != x.c.len() { return None; }
    let (a, b) = (trends(ind, sw), trends(tr, sw));
    let mut st = 0i8;
    let tgt: Vec<i8> = (0..x.c.len()).map(|i| { if a[i] == 1 && b[i] == 1 { st = 1; } else if a[i] == -1 && b[i] == -1 { st = 0; } st }).collect();
    Some(target_trades(x, &tgt, from, to, true, "primary trend turned bearish"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn higher_low_then_close_above_the_reaction_high_turns_the_trend_up() {
        // 100 -> 110 (peak) -> 105 (3%+ reaction: high 110 confirmed) -> 115: a first low 105 is not yet confirmed until the rise of 3% from it
        let c = [100., 110., 106., 112., 109., 120., 116., 125.];
        let t = trends(&c, 3.);
        assert_eq!(t[0], 0);
        assert_eq!(*t.last().unwrap(), 1);
        let d: Vec<f64> = c.iter().map(|v| 200. - v).collect();
        assert_eq!(*trends(&d, 3.).last().unwrap(), -1);
    }
}
