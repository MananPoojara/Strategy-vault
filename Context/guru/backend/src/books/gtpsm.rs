//! Gartley, "Profits in the Stock Market" (Lambert-Gann 1981 reprint of the 1935 course; catalogue row D056717), Ch.XI Moving Averages, printed pp.259-262 (pdf pp.281-283) and Appendix III Tables 1-8:
//! the 25-day moving average of the Dow Jones Industrials plotted on the 28th day (a lead of three days above the minimum); "any penetration of the moving average by the base data ... was regarded as a buying
//! or selling signal. Long holdings were sold and a short position taken when the base data line crossed from above to below the moving average line, and short positions were covered and long holdings
//! were acquired when [it] crossed from below to above", orders at the closing price of the penetration day, one-half point per trade for costs. Book id `gtpsm`. Lane K2, 19 Dec 2026.
//! Independent reference authors/conv-1123/K2/gtpsm/gtpsm_cmp.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;

pub const BOOK: &str = "gtpsm";
const ID: &str = "gtpsm_ma_sar";

const NOTE: &str = "[Declared adaptation (R4 #340) + 3 counted unstated choices (R4 #339/#400)] The book trades the Dow Jones Industrial Average as if it were a stock, always in the market, at the closing price of the day on which the close crosses the average (its own paper-trading convention, p.262; a next-open fill is mentioned but not used in its tables). Printed: the 25-day average is plotted opposite the base data of the 28th day, so the close of day t is compared with the average of the 25 closes ending on day t-3 (a lead of three days above the minimum); stop and reverse on every crossing; the average is of closes (p.259). Counted: (1) a simple (equal-weight) average, (2) a close exactly equal to the average changes nothing, (3) run on the closes of the index context (SPX, DJI) over its whole history, first position when the first average exists. The book's own 1919-1933 Dow tables (Table 5: 25-day on the 28th day, 94 + 88 trades, net 196.87 + 481.11 points after 0.5 point a trade) are not reproduced by the independent reference on the Norgate $DJI closes (see the gate row). No costs here (the printed 0.5 point is a 1919 price amount).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Gartley 25-day moving average plotted three days ahead: stop and reverse when the close crosses it", group: "Gartley · Profits in the Stock Market (Ch.XI)", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"the 25-day moving average being plotted opposite the base data of the 28th day\": the average of 25 closes plotted three days later (a lead of three days above the minimum) (p.261, Appendix III Table 5)",
            "E|\"Any penetration of the moving average by the base data ... was regarded as a buying or selling signal ... short positions were covered and long holdings were acquired when the base data line crossed from below to above the moving average line\" (p.261)",
            "X|\"Long holdings were sold and a short position taken when the base data line crossed from above to below the moving average line\"; \"orders were theoretically consummated at the closing price on the day on which penetration ... occurred\" (pp.261-262)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("gtpsm", "Gartley moving average", "25-day average, three-day lead, stop and reverse")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("n", "Average length in days (25)", 25., 5., 200., 1.), p("lead", "Lead: the average is plotted this many days later (3)", 3., 0., 10., 1.)])
}

/// Target position per bar: +1 when the close is above the average of the n closes ending `lead` bars earlier, -1 below, unchanged on a tie, 0 before the first average.
pub fn targets(c: &[f64], n: usize, lead: usize) -> Vec<i8> {
    let mut out = vec![0i8; c.len()];
    let mut st = 0i8;
    for t in 0..c.len() {
        if t + 1 >= n + lead {
            let ma = c[t - lead + 1 - n..=t - lead].iter().sum::<f64>() / n as f64;
            if c[t] > ma { st = 1; } else if c[t] < ma { st = -1; }
        }
        out[t] = st;
    }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let n = p.get("n").copied().unwrap_or(25.).round().max(1.) as usize;
    let lead = p.get("lead").copied().unwrap_or(3.).round().max(0.) as usize;
    let tgt = targets(&x.c, n, lead);
    Some(target_trades(x, &tgt, from, to, false, "close crossed the moving average"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn close_above_the_lagged_average_is_long_below_is_short() {
        // n = 2, lead = 1: at t=3 the average is of c[1], c[2]
        let c = [10., 10., 10., 12., 5.];
        let t = targets(&c, 2, 1);
        assert_eq!(t, vec![0, 0, 0, 1, -1]);
    }
}
