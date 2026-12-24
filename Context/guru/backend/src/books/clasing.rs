//! Henry K. Clasing Jr., The Dow Jones-Irwin Guide to Put and Call Options, revised edition (catalogue D056695): the "Market
//! Barometer" (printed pp.93-104, construction in note 2 pp.101-102, results Table 5-7). Book id `clmkb`. Lane K1 (24 Dec 2026).
//! Reference and date test: authors/conv-1123/clasing/. The monthly breadth file is built by scripts/clasing_breadth.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "clmkb";
pub const ID: &str = "clmkb_breadth_turn";

const NOTE: &str = "[Stated rule, 4 labelled readings, R4 #609; UNVERIFIED] Printed (Table 5-7, 1953-1975): six trades, average +40.5%, 20.2 months. Printed buy/sell months against ours: 1953-08/1955-10 v 1953-12/1957-01; 1957-12/1959-08 v 1958-03/1960-01; 1962-07/1965-08 v 1962-11/1966-10; 1966-11/1967-12 v 1967-01/1968-03; 1970-07/1971-08 v 1970-09/1971-12; 1974-10/1975-10 v 1974-12/1976-02. The same six trades, each late: 0 of the 12 printed months is met. Readings: (1) the sample is the 100 held stocks with the largest 12-month dollar volume each month, from the current and past S&P 500 files (the book: the 100 largest NYSE companies by market value); (2) 'two months' = 9 weeks; (3) first improvement = the 4-month average of % uptrends rises, or that of % downtrends falls (requiring both gives the same dates for 1953-1976; the 1988 buy moves by a month); (4) a month uses only weeks that ended inside it. 39 readings were tried: 32 (two samples, 8 or 9 weeks, four kinds of improvement, two month ends), 3 shorter averages (1 to 3 months) and 4 on the 100 most traded. Not met: the 2020 S&P 500 files alone or all held current and past files (no buy or sell month met; the date test used the 1,052 files with data before 1977, the card's breadth uses all 1,802), 8 weeks, counting the month-end close as a week, a shorter or no average. The reading was chosen on the printed dates only, never on returns. Survivors: the files hold stocks that were in the S&P 500 in or before 2020; 58 to 84 (mean 75) of each month's 100 in 1953-1976 come from the past-members list. Signal at month end, fill at the next session's open. On the Dow series the open equals the close only in the early years (through 1928); the 1953-1976 opens are real. On the DJI, SPX and NDX files the open often repeats the previous close before 2016, 2014 and 2001, so many of those fills are the month-end close. The book prices at month end. Data ends August 2020. Long only, no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Clasing Market Barometer: buy the Dow at the first improvement after a washed-out market, sell when uptrends fall back below 40%", group: "Clasing · Market Barometer", dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &["CLASING_BREADTH.Month", "CLASING_BREADTH.Up", "CLASING_BREADTH.Down"], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
            "F|For 100 large stocks: the slope of the 30-week moving average over the last two months, extended to a year; above +10% = uptrend, below -10% = downtrend. Percent of each, smoothed with a 4-month average (note 2, pp.101-102)",
            "E|Buy the Dow Jones Industrials at the first month's improvement after fewer than 15% of the stocks are in uptrends and more than 50% in downtrends",
            "X|Sell the first time the percent of uptrends drops back below 40%",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((BOOK, "Clasing Market Barometer", "trend breadth turn")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> { (id == ID).then(Vec::new) }

/// Month rows (bar, up %, down %) -> (buy signal bar, sell signal bar if any). Values are averaged over 4 months here.
fn signals(rows: &[(usize, f64, f64)]) -> Vec<(usize, Option<usize>)> {
    let avg: Vec<(usize, f64, f64)> = rows.windows(4).map(|w| (w[3].0, w.iter().map(|r| r.1).sum::<f64>() / 4., w.iter().map(|r| r.2).sum::<f64>() / 4.)).collect();
    let mut out = Vec::new();
    let (mut armed, mut held, mut above) = (false, None::<usize>, false);
    for w in avg.windows(2) {
        let ((_, pu, pd), (i, u, d)) = (w[0], w[1]);
        match held {
            None if armed && (u > pu || d < pd) => { held = Some(i); armed = false; above = u >= 40.; }
            None => armed |= u < 15. && d > 50.,
            Some(_) if u >= 40. => above = true,
            Some(e) if above => { out.push((e, Some(i))); held = None; }
            Some(_) => {}
        }
    }
    if let Some(e) = held { out.push((e, None)); }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let (m, u, d) = (x.series("CLASING_BREADTH.Month")?, x.series("CLASING_BREADTH.Up")?, x.series("CLASING_BREADTH.Down")?);
    // the run ends with the breadth file
    let end = (0..=to).rev().find(|&i| m[i].is_finite())?;
    // the first bar carrying a new month value is the first session on or after that month's end
    let rows: Vec<(usize, f64, f64)> = (0..=end).filter(|&i| m[i].is_finite() && (i == 0 || m[i] != m[i - 1])).map(|i| (i, u[i], d[i])).collect();
    let mut out = Vec::new();
    for (buy, sell) in signals(&rows) {
        let i = buy + 1;
        if i > end || i < from { continue; }
        let (j, px, signal_i, open, reason) = match sell {
            Some(s) if s < to => (s + 1, x.o[s + 1], s, false, "uptrends back below 40%"),
            _ => (end, x.c[end], end, end == to, if sell.is_some() { "sell signal on the last bar, not filled yet" } else if end == to { "open" } else { "the breadth file ends" }),
        };
        out.push(Trade { dir: 1., legs: vec![Leg { i, px: x.o[i], w: 1. }], exit_i: j, exit_px: px, reason: reason.into(), entry_kind: "open", signal_i, open, exits: vec![] });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arms_in_a_washout_buys_the_first_improvement_and_sells_under_40() {
        // four equal months make the average equal the month; then up, then above 40, then back under
        let mut rows: Vec<(usize, f64, f64)> = (0..5).map(|i| (i, 10., 60.)).collect();
        rows.extend([(5, 14., 60.), (6, 90., 5.), (7, 90., 5.), (8, 0., 90.), (9, 0., 90.), (10, 0., 90.)]);
        let t = signals(&rows);
        assert_eq!(t.len(), 1);
        assert_eq!(t[0], (5, Some(10)));
        assert!(signals(&rows[..5]).is_empty());
    }
}
