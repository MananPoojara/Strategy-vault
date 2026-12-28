//! Bodie, Kane & Marcus, Essentials of Investments (5th ed., 2003; D053741), ch.19 technical analysis. Lane K2, 28 Dec 2026, R4 #1021.
//! The age-mix card of the same book is in bkmei_mix.rs. One card here: Barron's confidence index, with Moody's Aaa and Baa monthly yields as the two bond yields (extra_data AAA_M, BAA_M).
use super::jb624::{finish, mark_open, new_trade};
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "bkmei";
pub const ID: &str = "bkmei_confidence";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Barron's confidence index: long while top-rated over intermediate bond yields is rising", group: "Bodie, Kane & Marcus · Technical indicators", session: 0, dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"The confidence index is the ratio of the average yield on 10 top-rated corporate bonds divided by the average yield on 10 intermediate-grade corporate bonds\" (pdf p.666)",
            "E|\"higher values of the confidence index are bullish signals\" (pdf p.666): long when the index is above the month before",
            "X|Out when it is below the month before"],
        notes: "[4 unstated choices, UNVERIFIED; the book describes the indicator and gives no trading rule] (1) Moody's Aaa and Baa average yields stand for Barron's two lists of ten bonds; (2) rising or falling is this month against the month before (no change keeps the position); (3) long while rising, flat while falling, no short side; (4) traded on the chosen index or stock. A month's figure is used from the first bar after the month ends, next-open fill. No result is printed.", claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((ID, "Barron's confidence index", "Aaa over Baa, monthly")) }
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from > to || to >= x.c.len() { return None; }
    let (Some(aaa), Some(baa)) = (super::full_series("AAA_M"), super::full_series("BAA_M")) else { return Some(vec![]) };
    let ratio: Vec<(&str, f64)> = aaa.iter().filter_map(|(d, a)| baa.get(d).filter(|b| **b > 0.0).map(|b| (d.as_str(), a / b))).collect();
    Some(trades(&ratio, x, from, to))
}

/// `ratio`: (month-end date, index), oldest first. At the close of bar t the last two months ended before that date decide.
fn trades(ratio: &[(&str, f64)], x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let mut out = vec![];
    let mut cur: Option<Trade> = None;
    for t in from..to {
        let n = ratio.partition_point(|m| m.0 < x.r[t].date.as_str());
        if n < 2 { continue; }
        let (now, before) = (ratio[n - 1].1, ratio[n - 2].1);
        let f = t + 1;
        if now < before {
            if let Some(c) = cur.take() { out.push(finish(c, f, x.o[f], t, "Confidence index fell")); }
        } else if now > before && cur.is_none() {
            cur = Some(new_trade(1.0, f, x.o[f], "open", t));
        }
    }
    mark_open(&mut out, cur, x, to);
    out
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.id == ID,
    label: "Bodie, Kane and Marcus describe Barron's confidence index for the US stock market. Indices, ETFs and stocks, US and India, are a declared application of the US bond yields.",
    basis: "Bodie, Kane & Marcus, Essentials of Investments, 5th ed., ch.19, pdf p.666 (lane K2, R4 #1021)",
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn long_after_a_rising_month_and_out_after_a_falling_one() {
        let dates = ["2020-02-27", "2020-02-28", "2020-03-02", "2020-03-03", "2020-03-31", "2020-04-01", "2020-04-02"];
        let r: Vec<Row> = dates.iter().enumerate().map(|(i, d)| Row { ticker: "SPY".into(), date: d.to_string(), open: 100.0 + i as f64, high: 110.0, low: 90.0, close: 100.0, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let got = trades(&[("2020-01-31", 0.80), ("2020-02-29", 0.85), ("2020-03-31", 0.75)], &x, 0, 6);
        // February's figure is first seen at the 2 March close, March's at the 1 April close
        assert_eq!(got.len(), 1);
        assert_eq!((got[0].legs[0].i, got[0].exit_i), (3, 6));
    }
}
