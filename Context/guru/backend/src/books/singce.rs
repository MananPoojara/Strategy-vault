//! Eric T. Singer, Trade the Congressional Effect (Wiley 2012), ch.10 "Are Lame Ducks, Impeachments, ... Good for the Market?",
//! printed pp.167-170, book id `singce`, catalogue row D015251. Calendar rule on the US index: no optimiser, no look-ahead
//! (election and convening dates are fixed by law). Lane K2 (23 Dec 2026). Reference: authors/catalog-1214/K2w/singce_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "singce";
pub const ID: &str = "singce_lame_duck";

const NOTE: &str = "[2 counted unstated choices (#339/#400)] The book calls the lame duck period (the new Congress is elected, the old one still sits) 'a particularly good time to invest' and reports a 19.48% average annualised gain for the DJIA since 1928 (printed pp.167-168; Table 10-1 p.169 lists 42 periods, 1928-2010). It prints no entry or exit day. Our choices: (1) buy at the close of election day, or the last close before it when the exchange was shut that day (1972, 1976, 1980); (2) sell at the last close of that calendar year. These two days were chosen because they reproduce Table 10-1, not for their return: annualised as (1+r)^(365/days)-1, days from election day to 31 December, 20 of the 21 periods 1970-2010 are within 0.1 point of the book (1998: ours 41.63%, book 39.72%). Both congressional and presidential elections are used (every even year), as in Table 10-1. The same measure as the book's 19.48% (plain mean of the annualised periods) is 15.09% for our DJIA periods 1970-2024 and 13.35% for the S&P 500 1984-2024; on 1970-2010 the book's own table averages 13.67% and ours 13.77%. One fixed unit, no costs, no dividends. Result here: DJI 1970-2026, 28 closed periods, 20 up, +50.1% compounded; SPX 1984-2026, 21 closed, 13 up, +24.2%. A year while held (average daily close-to-close return on held days x 252): DJI 11.2% against 8.7% for all days, SPX 8.8% against 10.6% (below all days).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Lame duck period: hold the index from election day to the end of the year (Singer, ch.10)", group: "Trade the Congressional Effect · Chapter 10", dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
            "E|\"after the new Congress has been elected, but the old one is still in session\" (p.167): in every even year, buy at the close of election day (exchange shut that day: the last close before it)",
            "X|sell at the last close of that calendar year (our reading: it reproduces Table 10-1)",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("singce_lame_duck", "Lame duck period (Singer)", "Buy at election day, sell at the end of the year")) }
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
        let end = format!("{y}-12-31");
        if r[0].date.as_str() > e.as_str() { continue; } // no partial first period
        if r[r.len() - 1].date < e { break; }
        let i = r.partition_point(|b| b.date <= e) - 1;
        if i < from { continue; }
        let after = r.partition_point(|b| b.date <= end);
        let (xi, open) = (after - 1, after == r.len() && r[after - 1].date < end);
        if xi <= i && !open { continue; }
        let t = Trade { dir: 1., legs: vec![Leg { i, px: x.c[i], w: 1. }], exit_i: xi, exit_px: x.c[xi], reason: if open { "open: the data ends before the end of the year" } else { "last close of the year" }.into(), entry_kind: "close", signal_i: i, open, exits: vec![] };
        out.push(if open { t } else { crate::intraday::at_close(&r[i].ticker, t) });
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
    fn buys_at_election_day_and_sells_at_the_last_close_of_the_year() {
        let mut r = super::super::sctraub::tests::bars(7600);
        let mut days = (1980..2010).flat_map(|y| (1..=12).flat_map(move |m| (1..=31).map(move |d| (y, m, d))))
            .filter(|&(_, m, d)| !(d == 31 && [2, 4, 6, 9, 11].contains(&m)) && !(m == 2 && d > 28) && !(m == 1 && d == 1))
            .map(|(y, m, d)| format!("{y}-{m:02}-{d:02}"))
            .filter(|s| s != "1980-11-04" && super::super::fxcal::ymd(s).is_some_and(|v| v.3 <= 5));
        for b in r.iter_mut() { b.date = days.next().unwrap(); }
        let x = Ctx::new(&r, &r, &[]);
        let dates = |to: usize| run(ID, &x, 0, to, &Params::new()).unwrap().iter().map(|t| (r[t.legs[0].i].date.clone(), r[t.exit_i].date.clone(), t.open)).collect::<Vec<_>>();
        let has = |v: &[(String, String, bool)], a: &str, z: &str, open: bool| v.iter().any(|t| t.0 == a && t.1 == z && t.2 == open);
        let t = dates(r.len() - 1);
        assert!(has(&t, "1980-11-03", "1980-12-31", false)); // shut on election day
        assert!(has(&t, "2002-11-05", "2002-12-31", false)); // out before any January bar
        assert!(has(&t, "2008-11-04", "2008-12-31", false));
        let cut = r.iter().position(|b| b.date == "2008-12-01").unwrap();
        assert!(has(&dates(cut), "2008-11-04", "2008-12-01", true));
    }
}
