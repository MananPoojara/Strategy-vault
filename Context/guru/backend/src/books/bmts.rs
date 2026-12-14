//! Matthew R. Kratter, "Bear Market Trading Strategies" (2nd edition, Little Cash Machines LLC, 2020; trader.university). Book id `bmts`.
//! Chapter 4 "An Automated Trading Strategy That Makes Big Money in a Bear Market" (the Monday panic / Wednesday recovery system, with its TradeStation code
//! and annual return list 2000-2017). Lane K4 (catalogue-1214, D000562). Chapters 5-7 (short momentum stocks, bear market end, stocks to buy) are judgement.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "bmts";
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "The book trades the S&P 500 (SPY or futures). The rule is a weekday and a 3-day %R reading on daily bars; it runs on any index or ETF held with daily bars, a declared application beyond the S&P 500.",
    basis: "Kratter, Bear Market Trading Strategies, 2nd ed. (2020), Chapter 4 (rule text and TradeStation code); independent check authors/catalog-1214/k4/bmts_ref.py; annual returns 2000-2017 listed in the chapter compared.",
};

pub const NOTE: &str = "[3 card-specific unstated choices (R4 #339)] (1) %R orientation: the chapter prints '%R = 100 x (highest price over the last 3 days - today's close) / (highest - lowest)', which is 0 when the close is at the high, but the same text says '%R below 10 is panic selling' and buys at %R <= 10. The card uses the oversold orientation 100 x (close - lowest low of 3 days) / (highest high - lowest low of 3 days), highest and lowest from the daily high and low including today. That reading reproduces the chapter's annual returns for 2004-2006 and 2009-2016 to within 0.02 of a percentage point (sum of trade returns per year on SPY); the printed formula does not (it makes 2008 -18.6 where the book lists +31.6). 2000-2003, 2007, 2008 and 2017 differ by 0.1 to 6 points (vendor data or futures versus SPY). (2) The code buys 'this bar on close' on a Monday and sells on the close of a bar with dayofweek = 3: when the Wednesday is a holiday the position stays open until the next Wednesday, as the code would; Monday is the weekday of the bar's date (a holiday Monday has no entry). (3) One position at a time (TradeStation default: no pyramiding); trades are not sized.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "bmts_monday_wr", name: "Monday panic: buy the Monday close when 3-day %R is 10 or below, sell the Wednesday close", group: "Ch.4 · Automated bear-market system", session: 0, dir: "Long",
        status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"You want to buy the S&P 500 (SPY or futures) at the end of the day on Monday ... And you only want to do it on Mondays when there is a real panic ... When %R is below 10, it is a sign that we are experiencing panic selling.\" Code: x = percentR(3); if dayofweek(date) = 1 then if x <= 10 then buy this bar on close (Ch.4)",
            "X|\"... then you want to sell it at the end of the day on Wednesday.\" Code: if dayofweek(date) = 3 then if marketposition = 1 then sell this bar on close (Ch.4)"], notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == "bmts_monday_wr").then_some(("bmts_monday_wr", "Kratter: Monday panic system", "Bear Market Trading Strategies")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != "bmts_monday_wr" { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("lookback", "%R lookback in days (book 3)", 3., 2., 10., 1.), p("level", "Buy when %R is at or below (book 10)", 10., 1., 30., 1.)])
}

/// ISO weekday 1 = Monday .. 7 = Sunday for a YYYY-MM-DD date (Sakamoto's method).
fn weekday(date: &str) -> u32 {
    let (y, m, d) = (date[0..4].parse::<i32>().unwrap_or(2000), date[5..7].parse::<usize>().unwrap_or(1), date[8..10].parse::<i32>().unwrap_or(1));
    let t = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if m < 3 { y - 1 } else { y };
    let w = (y + y / 4 - y / 100 + y / 400 + t[m - 1] + d).rem_euclid(7) as u32; // 0 = Sunday
    if w == 0 { 7 } else { w }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != "bmts_monday_wr" || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (lb, lvl) = (g("lookback", 3.).round().max(2.) as usize, g("level", 10.));
    let mut out = Vec::new();
    let mut cur: Option<Trade> = None;
    for i in from.max(lb)..=to {
        let w = weekday(&x.r[i].date);
        if w == 3 {
            if let Some(mut t) = cur.take() { t.exit_i = i; t.exit_px = x.c[i]; t.reason = "Wednesday close".into(); t.signal_i = i; out.push(t); }
        }
        if cur.is_none() && w == 1 {
            let hh = x.h[i + 1 - lb..=i].iter().cloned().fold(f64::MIN, f64::max);
            let ll = x.l[i + 1 - lb..=i].iter().cloned().fold(f64::MAX, f64::min);
            if hh > ll && 100. * (x.c[i] - ll) / (hh - ll) <= lvl {
                cur = Some(Trade { dir: 1., legs: vec![Leg { i, px: x.c[i], w: 1. }], exit_i: i, exit_px: x.c[i], reason: String::new(), entry_kind: "close", signal_i: i, open: false, exits: vec![] });
            }
        }
    }
    if let Some(mut t) = cur.take() { t.exit_i = to; t.exit_px = x.c[to]; t.reason = "open".into(); t.signal_i = to; t.open = true; out.push(t); }
    Some(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn weekday_known_dates() {
        assert_eq!(super::weekday("2008-09-29"), 1); // Monday
        assert_eq!(super::weekday("2008-10-01"), 3); // Wednesday
        assert_eq!(super::weekday("2000-02-29"), 2);
        assert_eq!(super::weekday("2026-12-13"), 7); // Sunday
    }
}
