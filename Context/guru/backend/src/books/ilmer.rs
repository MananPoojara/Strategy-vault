//! Antti Ilmanen, "Expected Returns: An Investor's Guide to Harvesting Market Rewards" (Wiley 2011), section 14.2 (pdf p.119) with
//! Table 14.1 (printed as an image in the EPUB; it names the nine commodities). Book id `ilmer`. Lane K2 (23 Dec 2026, D080923).
//! Independent reference authors/catalog-1214/K2w/ilmer_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "ilmer";
const ID: &str = "ilmer_mom12";

const NOTE: &str = "[4 card-specific unstated choices (R4 #339)] (1) the 12-month moving average is taken over month-end closes (the book says only 'the past 12 months' moving average'); (2) those 12 closes include the month just ended, which is also the 'current value'; (3) the book's nearby futures contract is read from the vendor's continuous back-adjusted series; (4) a month-end close equal to the average keeps the position. Each futures market runs on its own, one unit; the book's composite and volatility-weighted composite are not reproduced, nor is its 1990-2009 table (excess returns including roll, no costs). Signal at the month-end close, filled at the next open. Crude oil, natural gas and wheat (the book's best three by Sharpe: 0.54, 0.45, 0.50) are not run: in each, one trade priced on the contract held at entry (R4 #293 (2)) ends at or below zero (e.g. natural gas short 2008-08-01 to 2012-10-01, 9.123 to -2.195), so the engine publishes no result. Norgate continuous futures, ends 2020-09-11; roll method not stated by the vendor. The signal is a price difference on the additive back-adjusted series (its sign differs from the unadjusted series in 6-20% of month-ends on these markets); the % return is the point result / raw entry price and includes roll offsets.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Ilmanen commodity trend: long or short by the month-end close against its 12-month average", group: "Ilmanen · Expected Returns",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"We go either long or short one unit of the nearby futures contract of each commodity for the next month depending on whether its current value is above or below the past 12 months' moving average.\" (section 14.2, pdf p.119)",
            "X|\"a simple rule uses just the sign of current price minus the 12-month moving average to determine whether to go long or short a commodity for the next month.\" (pdf p.119): the position is reviewed each month and reversed when the sign changes",
            "F|Table 14.1 names the nine: crude oil, heating oil, natural gas, gold, silver, copper, wheat, corn, soybeans"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("ilmer", "Ilmanen commodity trend", "12-month average")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![ParamDef { key: "months", label: "Month-end closes in the average (book 12; it reports 3 to 12 as similar)", def: 12., min: 3., max: 12., step: 1. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let n = p.get("months").copied().unwrap_or(12.).round() as usize;
    if !(3..=12).contains(&n) { return None; }
    let mut samples: Vec<f64> = vec![];
    let mut out = Vec::new();
    let mut cur: Option<(f64, usize)> = None;
    let trade = |dir: f64, e: usize, xi: usize, px: f64, open: bool| Trade { dir, legs: vec![Leg { i: e, px: x.o[e], w: 1.0 }], exit_i: xi, exit_px: px,
        reason: if open { "open" } else { "reverse" }.into(), entry_kind: "open", signal_i: e - 1, open, exits: vec![] };
    for t in 0..to {
        if x.r[t].date.get(..7) == x.r[t + 1].date.get(..7) { continue; }
        samples.push(x.c[t]);
        if t < from || samples.len() < n { continue; }
        let gap = x.c[t] - samples[samples.len() - n..].iter().sum::<f64>() / n as f64;
        let d = if gap > 1e-8 { 1.0 } else if gap < -1e-8 { -1.0 } else { continue }; // equal within float noise
        if cur.is_some_and(|(q, _)| q == d) { continue; }
        if let Some((q, e)) = cur { out.push(trade(q, e, t + 1, x.o[t + 1], false)); }
        cur = Some((d, t + 1));
    }
    if let Some((q, e)) = cur { out.push(trade(q, e, to, x.c[to], true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn reverses_at_the_open_after_the_month_end() {
        let r: Vec<Row> = (0..16u32).flat_map(|m| (1..=2u32).map(move |d| {
            let px = if m < 13 { 100.0 + m as f64 } else { 80.0 };
            Row { ticker: "T".into(), date: format!("{}-{:02}-{:02}", 2000 + m / 12, m % 12 + 1, d), open: px, high: px, low: px, close: px, volume: None }
        })).collect();
        let t = run(ID, &Ctx::new(&r, &r, &[]), 0, r.len() - 1, &Params::new()).unwrap();
        // 12th month end is bar 23 -> long at bar 24; month 14 ends at bar 27 at 80 -> short at bar 28
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].exit_i), (1.0, 24, 28));
        assert_eq!((t[1].dir, t[1].open), (-1.0, true));
    }
}
