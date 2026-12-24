//! Jack Schwager, "Schwager on Futures: Fundamental Analysis" (Wiley, 1995), Ch. 33 "Forecasting the Stock Market", printed pp.590-591 (Figure 33.9
//! and the text under "Translating market indicators into timing signals"). Book id `sgfun`. Lane K5 (D056245, audit-found rule, 20 Dec 2026).
//! Only the prime-rate rule is coded; the copper composite index (Ch. 28) needs world stock/consumption, housing and auto series that are not held.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;

pub const BOOK: &str = "sgfun";
pub const REVIEWED: &[&str] = &["sgfun_prime_dow"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Held, R4 #772: this card reads the daily prime rate although the figure prints a monthly average; with that corrected it is the same rule as ndbrm_prime_reversal (Ned Davis chart 4-8), which carries the result. The earlier count of six unstated readings is corrected: peak, trough and restart are one tracking method and commercial paper is a return measure; no results published] Schwager (Ch. 33, pp.590-591, Figure 33.9 from Ned Davis Research): 'Buy when the prime rate falls from a peak by more than 3.9 percent, and sell (i.e., liquidate long stock position and switch into commercial paper) when the prime rate rises by more than 7.5 percent from a trough'; the percentages are percentages of the rate (peak 12.0 -> buy below 12.0 - 12.0 x 0.039 = 11.53). Printed result on the Dow Jones Industrial Average, about 1960-1994, monthly average prime rate: 11.6% a year against 6.3% for buy-and-hold, 93% profitable long trades. The author states that 3.9 and 7.5 are the computer-optimised values, derived with hindsight, and that they overstate the rule. Unstated, each counted: (1) 'peak' = the highest prime rate since the last sell signal; (2) 'trough' = the lowest since the last buy signal; (3) after a signal the tracking restarts from the rate on that day; (4) the first position is flat; (5) the prime series is the held daily FRED DPRIME (effective dates), not the monthly average of the figure; (6) 'commercial paper' is not modelled: out of the market earns nothing. Declared, not counted: a change dated t is acted on from the close of t+1 (R4 #372, as mzwws_prime_rate); p.fill = 1 or 2 are look-ahead options; #175 n/a: close-based, no same-bar level.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "sgfun_prime_dow", name: "Schwager: buy the Dow after a 3.9% fall in the prime rate, sell after a 7.5% rise", group: "Schwager on Futures: Fundamental Analysis · Ch. 33", session: 0, dir: "Long",
        status: Status::NotTestable("held: reads the daily prime rate for a monthly-average figure; corrected, it is the ndbrm_prime_reversal rule (R4 #772)"), needs_volume: false, needs_vix: false, needs_series: &["DPRIME"], book: BOOK,
        rules: &[
            "E|\"Buy when the prime rate falls from a peak by more than 3.9 percent\" (Ch. 33, p.590; percentages of the rate: 12.0 -> 11.53, p.591)",
            "X|\"sell (i.e., liquidate long stock position and switch into commercial paper) when the prime rate rises by more than 7.5 percent from a trough\" (p.590)",
            "F|Published, Dow Jones Industrial Average, Figure 33.9 (monthly average prime rate): 11.6% a year against 6.3% buy-and-hold, 93% profitable long trades. The values 3.9 and 7.5 are optimised with hindsight (the book says so, p.591)",
        ], notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some(("sgfun", "Schwager prime-rate rule", "prime rate -3.9% / +7.5%")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    reviewed(id).then(|| vec![
        ParamDef { key: "fall_pct", label: "Buy when the prime rate has fallen from its peak by more than, % of the rate", def: 3.9, min: 1., max: 10., step: 0.1 },
        ParamDef { key: "rise_pct", label: "Sell when the prime rate has risen from its trough by more than, % of the rate", def: 7.5, min: 1., max: 15., step: 0.1 },
        ParamDef { key: "fill", label: "[Options, not the default] 1 = fill at the open after the change date (looks one day ahead, R4 #372); 2 = fill at the change date's close (looks ahead)", def: 0., min: 0., max: 2., step: 1. },
    ])
}

/// 1 = long after a buy signal, 0 = flat. Strict "more than"; peak/trough tracking restarts from the signal day's rate.
pub fn prime_mode(px: &[f64], fall: f64, rise: f64) -> Vec<i8> {
    let (mut out, mut mode, mut ext) = (vec![0i8; px.len()], 0i8, f64::NAN);
    for (i, &v) in px.iter().enumerate() {
        if v.is_finite() {
            if !ext.is_finite() { ext = v; }
            if mode == 0 {
                if v > ext { ext = v; } // peak
                if v < ext * (1.0 - fall) { mode = 1; ext = v; }
            } else {
                if v < ext { ext = v; } // trough
                if v > ext * (1.0 + rise) { mode = 0; ext = v; }
            }
        }
        out[i] = mode;
    }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from > to || to >= x.c.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let Some(px) = x.extra.get("DPRIME") else { return Some(vec![]) };
    let mut tgt = prime_mode(px, g("fall_pct", 3.9) / 100.0, g("rise_pct", 7.5) / 100.0);
    let f = g("fill", 0.0).round() as i32;
    if f == 0 { tgt = std::iter::once(0).chain(tgt.iter().cloned()).take(x.c.len()).collect(); } // R4 #372: usable from the close of t+1
    Some(target_trades(x, &tgt, from, to, f < 2, "prime-rate sell signal"))
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && reviewed(def.id),
    label: "Schwager tests the Dow Jones Industrial Average against the US prime rate: the card runs on the DJIA (the book's index) where held and on SPX (labelled); an index market-timing rule, not run on ETFs or stocks; the US prime rate is a US series, so no NIFTY run; one unit per trade, out of the market earns nothing",
    basis: "Jack Schwager, Schwager on Futures: Fundamental Analysis (Wiley, 1995), Ch. 33, pp.590-591",
};

#[cfg(test)]
mod tests {
    use super::prime_mode;
    #[test]
    fn peak_trough_percent_of_rate() {
        // peak 12.0: buy only below 11.532 (strict); then trough 11.0: sell only above 11.825
        let m = prime_mode(&[10.0, 12.0, 11.6, 11.53, 11.0, 11.8, 11.83], 0.039, 0.075);
        assert_eq!(m, vec![0, 0, 0, 1, 1, 1, 0]);
    }
}
