//! Eric T. Singer, Trade the Congressional Effect (Wiley 2012), ch.10 "Are Lame Ducks, Impeachments, ... Good for the Market?",
//! printed pp.167-170, book id `singce`, catalogue row D015251. Calendar rule on the US index: no optimiser, no look-ahead
//! (election and convening dates are fixed by law). Lane K2 (23 Dec 2026). Reference: authors/catalog-1214/K2w/singce_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "singce";
pub const ID: &str = "singce_lame_duck";

const NOTE: &str = "[2 counted unstated choices (#339/#400)] The book calls the lame duck period (the new Congress is elected, the old one still sits) 'a particularly good time to invest' and reports a 19.48% average annualised gain for the DJIA since 1928 (printed pp.167-168; Table 10-1 p.169 lists each period). It states no entry or exit day. Our choices: (1) buy at the close of the first trading day after election day; (2) sell at the close of the last trading day before 3 January, when the new Congress convenes. Both congressional elections and presidential ones are used (every even year), as in Table 10-1. Table 10-1 is not reproduced: the book does not print its day convention, and our period returns differ from it in several years, in 2002 and 2008 by a wide margin. One fixed unit, no costs, no dividends. Result here: DJI 1970-2026, 28 closed periods, 20 up, +60.0% compounded (12.8% a year while held against 8.7% for all days); SPX 1984-2026, 21 closed, 13 up, +33.2% (11.1% against 10.6%), a much weaker edge than the book reports from 1928.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Lame duck period: hold the index from election day until the new Congress convenes (Singer, ch.10)", group: "Trade the Congressional Effect · Chapter 10", dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
            "E|\"after the new Congress has been elected, but the old one is still in session\" (p.167): in every even year, buy at the close of the first trading day after election day",
            "X|the period ends when the new Congress takes over: sell at the close of the last trading day before 3 January",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("singce_lame_duck", "Lame duck period (Singer)", "Buy after election day, sell before the new Congress")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> { (id == ID).then(Vec::new) }

/// US election day: the Tuesday after the first Monday of November.
fn election(y: i32) -> String {
    let wd = super::fxcal::ymd(&format!("{y}-11-01")).map_or(1, |v| v.3); // Monday = 1
    format!("{y}-11-{:02}", 2 + (8 - wd) % 7)
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let r = &x.r[..=to];
    let mut out = Vec::new();
    for y in (1788..2200).step_by(2) {
        let e = election(y);
        let end = format!("{}-01-03", y + 1);
        if r[0].date.as_str() > e.as_str() { continue; } // no partial first period
        let i = r.partition_point(|b| b.date.as_str() <= e.as_str());
        if i >= r.len() { break; }
        if i < from || r[i].date >= end { continue; }
        let after = r.partition_point(|b| b.date < end);
        let (xi, open) = (after - 1, after == r.len());
        if xi <= i && !open { continue; }
        out.push(Trade { dir: 1., legs: vec![Leg { i, px: x.c[i], w: 1. }], exit_i: xi, exit_px: x.c[xi], reason: if open { "open: the new Congress has not convened yet" } else { "new Congress convenes on 3 January" }.into(), entry_kind: "close", signal_i: i, open, exits: vec![] });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn election_day_is_the_tuesday_after_the_first_monday() {
        assert_eq!(election(2022), "2022-11-08");
        assert_eq!(election(2024), "2024-11-05");
    }
    #[test]
    fn buys_after_election_day_and_sells_before_the_new_congress() {
        let mut r = super::super::sctraub::tests::bars(300);
        let mut days = (2022..2024).flat_map(|y| (1..=12).flat_map(move |m| (1..=31).map(move |d| format!("{y}-{m:02}-{d:02}"))))
            .filter(|s| s.as_str() >= "2022-06-01")
            .filter(|s| { let (m, d) = (&s[5..7], &s[8..10]); !(d == "31" && ["06", "09", "11", "02", "04"].contains(&m)) && !(m == "02" && d > "28") })
            .filter(|s| super::super::fxcal::ymd(s).is_some_and(|v| v.3 <= 5));
        for b in r.iter_mut() { b.date = days.next().unwrap(); }
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!((r[t[0].legs[0].i].date.as_str(), r[t[0].exit_i].date.as_str(), t[0].open), ("2022-11-09", "2023-01-02", false));
        let cut = r.iter().position(|b| b.date == "2022-12-01").unwrap();
        assert!(run(ID, &x, 0, cut, &Params::new()).unwrap()[0].open);
    }
}
