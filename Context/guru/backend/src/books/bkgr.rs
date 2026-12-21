//! J. Anthony Boeckh, "The Great Reflation" (Wiley 2010), Ch.8 "The Stock Market", statistical tools, printed pp.162-164 (PDF pp.187-188);
//! catalogue book D044664 (audit text authors/catalog-1214/text/D044664.txt lines ~7325-7440). Book id `bkgr`. Lane K2 (22 Dec 2026).
//! Independent reference authors/catalog-1214/K2w/bkgr_ref.py (driver bkgr_drive.sh).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;
use crate::options::{week_of, ymd};

pub const REVIEWED: &[&str] = &["bkgr_ma3_ma9"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared adaptation, long-only, R4 #340; 4 counted unstated details; unverified] Rule as printed (pp.162-164): the author follows a three-month and a nine-month moving average of the S&P 500; \"the investor could have a rule that he buys every time the three-month average rises above the nine-month average\"; to avoid whipsaws \"you could use a rule that the three-month moving average has to be at least 1 percent above or below the nine-month moving average before a signal is given\". The book calls this an illustration, not a definitive model, prints no result for the rule and gives no cash or short leg. Coded: buy when the 3-month average is at least 1% above the 9-month average, sell to cash when it is at least 1% below, in between keep the previous state. Unstated details, numbered: (1) 3 and 9 months = 13 and 39 weekly closes (the book's own illustration of the average is a 13-week one; weekly closes keep 3 and 9 months at exactly 13 and 39 weeks whatever the holidays, 63 and 189 daily bars would differ by a few days), a weekly close = the last trading close of a calendar week, each average is the simple mean of the last 13 / 39 weekly closes including the current week's; (2) the signal is read on the last trading close of each week and filled at the next trading day's open, state unchanged on the other days; (3) long-only: the sell goes to cash at 0%, no short leg (the book gives none); (4) the 1% is measured against the 9-month average (3m >= 1.01 x 9m buys, 3m <= 0.99 x 9m sells), a tie counts as a signal, and nothing is traded until 39 weekly closes exist, the engine window starts flat. The S&P 500 is run as SPY or the vault's SPX series, price only, no costs, no dividends.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "bkgr_ma3_ma9", name: "Boeckh: buy when the 3-month average is 1% above the 9-month average, sell when 1% below (S&P 500, long-only, weekly)",
        group: "Ch.8 · The stock market: statistical tools", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "bkgr", rules: &[
            "F|\"the three-month and nine-month moving averages of the S&P 500\" (Ch.8, p.162); 13-week and 39-week simple averages of weekly closes (declared reading)",
            "E|\"the investor could have a rule that he buys every time the three-month average rises above the nine-month average\"; \"you could use a rule that the three-month moving average has to be at least 1 percent above or below the nine-month moving average before a signal is given\" (pp.163-164)",
            "X|Mirror of the buy (3-month average at least 1% below the 9-month average) sells to cash; the book gives no cash or short leg (declared adaptation, long-only); between the two bands the previous state holds",
        ],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "bkgr_ma3_ma9").then_some(("bkgr_ma3_ma9", "Boeckh 3m/9m average crossover", "13/39 weekly closes, 1% band"))
}

pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }

/// Target state per bar (1 long, 0 cash): updated on the last bar of each calendar week from the 13- and 39-week means of weekly closes, carried otherwise.
pub fn target(dates: &[u32], c: &[f64]) -> Vec<i8> {
    let (mut wk, mut st, mut out) = (Vec::<f64>::new(), 0i8, vec![0i8; c.len()]);
    for i in 0..c.len() {
        if i + 1 < c.len() && week_of(dates[i]) != week_of(dates[i + 1]) {
            wk.push(c[i]);
            if wk.len() >= 39 {
                let m = |n: usize| wk[wk.len() - n..].iter().sum::<f64>() / n as f64;
                let (a, b) = (m(13), m(39));
                if a >= b * 1.01 { st = 1 } else if a <= b * 0.99 { st = 0 }
            }
        }
        out[i] = st;
    }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let dates: Vec<u32> = x.r.iter().map(|r| ymd(&r.date)).collect();
    Some(target_trades(x, &target(&dates, &x.c), from, to, true, "3m average 1% below the 9m average"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn buys_after_the_band_opens_holds_inside_it_and_sells_below() {
        // Mon 2020-01-06 onward, weekdays only; up 60 weeks, down 60 weeks; dates as yyyymmdd via day numbers
        let dates: Vec<u32> = (0..600u32).map(|i| { let d = i / 5 * 7 + i % 5; let (mut y, mut m, mut day) = (2020u32, 1u32, 6 + d); loop { let dim = [31, if y % 4 == 0 { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][m as usize - 1]; if day <= dim { break; } day -= dim; m += 1; if m > 12 { m = 1; y += 1; } } y * 10000 + m * 100 + day }).collect();
        let c: Vec<f64> = (0..600).map(|i| if i < 300 { 100. + i as f64 } else { 400. - (i - 300) as f64 * 1.5 }).collect();
        let t = target(&dates, &c);
        assert_eq!(t[100], 0, "no signal before 39 weekly closes"); // 39 weeks = 195 bars, so bar 100 is warm-up
        assert_eq!(t[250], 1, "long in the uptrend"); assert_eq!(t[599], 0, "cash after the fall");
        let flips: Vec<usize> = (1..600).filter(|&i| t[i] != t[i - 1]).collect();
        assert_eq!(flips.len(), 2, "one buy and one sell");
        for i in flips { assert!(week_of(dates[i]) != week_of(dates[i + 1]), "state changes only on a week's last bar"); }
    }
}

// Instrument admission: J. Anthony Boeckh (The Great Reflation) 2026-12-22 (lane K2, R4 #340).
// Admission only for the module REVIEWED list. Indices and ETFs, US and India, a declared application: the book applies it to the S&P 500.
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "bkgr" && crate::books::bkgr::reviewed(def.id),
    label: "J. Anthony Boeckh illustrates a three-month and a nine-month moving average of the S&P 500 and prints no cash or short leg; here it is a long-or-cash rule on 13 and 39 weekly closes, a declared adaptation. Indices and ETFs only (the S&P 500 as SPY or SPX); the book prints no result for it.",
    basis: "J. Anthony Boeckh, The Great Reflation (2010), Ch.8 'The Stock Market', statistical tools, pp.162-164 (three-month and nine-month moving averages of the S&P 500, 1% band against whipsaws)",
};
