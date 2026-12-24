//! Yao and Tan, "Neural Networks for Technical Forecasting of Foreign Exchange Rates" (ch. XII of Smith (ed.), Neural Networks in
//! Business; D055324, pdf pp.214-216), "Benchmark II": buy US dollars after two rising weeks, sell after one falling week, USD/CHF,
//! Fridays. R4 #669. Run on the Swiss franc future (&6S, dollars per franc), so long dollars = short the future.
//! Reference: authors/catalog-1214/K2w/chftrend_ref.py.
use crate::books::jbcdt2::days;
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "yaotan";
const ID: &str = "yaotan_chf_trend";
const NOTE: &str = "[Unverified; declared adaptation (R4 #340/#471) + 4 counted unstated choices (#339)] The authors use this rule as a comparison for their neural network and do not recommend it. The book trades USD/CHF; run here on the Norgate back-adjusted Swiss franc future (&6S, dollars per franc), so buying dollars is selling the future, and the future's prices carry the interest-rate difference that the spot rate does not. (1) 'Sell' closes to flat (not short dollars); the card starts flat. (2) A week is rising when the last close of the week is better for the dollar than the last close of the week before (normally Friday to Friday), and 'continually up for two weeks' is two such rises in a row (three weekly closes). (3) Fill at that same close. (4) The book's 1% transaction cost is not applied. 'Sell' as flat follows pp.208-209 (the seed money buys the other currency on a predicted rise and is turned back into the seed currency, 'buy else sell'). The nearest live card is scpanag_2close (two weekly closes beyond the prior range, 8-week exit), a different rule. The book's printed half-years (Table 5, p.215) are not reproduced: see the card's evidence.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Swiss franc weekly trend-follow: two dollar-up weeks in, one down week out", group: "Yao and Tan · Benchmark II", dir: "Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
        "E|\"Benchmark II's strategy is to buy when the market is continually up for two weeks\" (pdf p.214; buy = buy US dollars = sell the franc future)",
        "X|\"and sell when it is down for one week\" ... \"All trade takes place on Fridays.\" (pdf p.214)",
    ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("yaotan", "Yao and Tan weekly trend-follow", "Two weeks up in, one week down out")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> { (id == ID).then(Vec::new) }

/// Indices of the last bar of each week; the final bar counts only when it is a Friday (the week may be unfinished).
fn week_ends(dates: &[&str]) -> Vec<usize> {
    let d: Vec<i64> = dates.iter().map(|d| days(d)).collect();
    let week = |x: i64| (x + 3).div_euclid(7); // weeks start on Monday
    (0..d.len()).filter(|&i| match d.get(i + 1) { Some(&n) => week(n) != week(d[i]), None => (d[i] + 3).rem_euclid(7) >= 4 }).collect()
}

/// (entry bar, exit bar, open) of each sale of the franc; `c` is in dollars per franc, so a falling close is a rising dollar.
fn spans(c: &[f64], ends: &[usize], from: usize, to: usize) -> Vec<(usize, usize, bool)> {
    let mut out = Vec::new();
    let mut pos: Option<usize> = None;
    for k in 1..ends.len() {
        let t = ends[k];
        if t > to { break; }
        match pos {
            Some(e) if c[t] > c[ends[k - 1]] => { out.push((e, t, false)); pos = None; }
            None if k >= 2 && t >= from && t < to && c[t] < c[ends[k - 1]] && c[ends[k - 1]] < c[ends[k - 2]] => pos = Some(t),
            _ => {}
        }
    }
    if let Some(e) = pos { out.push((e, to, true)); }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let ends = week_ends(&x.r.iter().map(|r| r.date.as_str()).collect::<Vec<_>>());
    Some(spans(&x.c, &ends, from, to).into_iter().map(|(e, t, open)| Trade { dir: -1.0, legs: vec![Leg { i: e, px: x.c[e], w: 1.0 }], exit_i: t, exit_px: x.c[t],
        reason: if open { "open".into() } else { "down week for the dollar".into() }, entry_kind: "close", signal_i: e, open, exits: vec![] }).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_weeks_in_one_week_out() {
        // Mon 2020-01-06 is a holiday-free week start; Thursday 9th closes its week only because the next bar is the 13th.
        assert_eq!(week_ends(&["2020-01-06", "2020-01-09", "2020-01-13", "2020-01-17", "2020-01-20"]), vec![1, 3]);
        let ends: Vec<usize> = (0..7).collect();
        let c = [1.0, 0.9, 0.8, 0.7, 0.75, 0.74, 0.73];
        assert_eq!(spans(&c, &ends, 0, 6), vec![(2, 4, false)]); // in after two falls, out on the first rise; week 6 is the last bar
        assert_eq!(spans(&c, &ends, 3, 6), vec![(3, 4, false)]);
    }
}
