//! Colin Alexander, "Timing Techniques for Commodity Futures Markets" (McGraw-Hill 2008; catalogue row D039297, audit report authors/audit-reads/reports/D039297.md), ch.16 Stock Indexes,
//! Table 16-1 "The Presidential Cycle: When to Buy and Sell" (printed pp.167-169, pdf pp.188-190): "Buy the Dow Jones Industrial Average in the last week of October, two years before the next
//! Presidential election. Sell in the first week of January after the Presidential election." Book id `alxtt`. Lane K6 (19 Dec 2026). Independent check authors/conv-1214/K6/alxtt_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "alxtt";
const ID: &str = "alxtt_presidential";

const NOTE: &str = "[Stated rule with a printed table + 3 card-specific unstated choices (R4 #339); UNVERIFIED] Printed (Table 16-1, 1898-2007): buy the Dow Jones Industrial Average in the last week of October two years before the next presidential election (the midterm year, a year that leaves 2 after division by 4), sell in the first week of January after the election; the table lists a buy and a sell price per cycle (1970 buy 754, sell 1973 1,031; 1974 633 to 977 ...). The printed prices are closes of different days inside the two windows (24 to 31 October, 2 to 8 January), so the book fixes no single day. Choices: (1) buy at the close of the last trading day of October (parameter: the n-th last trading day), (2) sell at the close of the first trading day of January of the year after the election (parameter: the n-th trading day), (3) flat between the cycles and a position still open at the end of the data is marked at the last close. No costs. The book states that in real use it waits for technical signals inside the window; that confirmation is not coded. Run on the Dow Jones Industrial Average (and its ETF DIA).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Alexander presidential cycle: buy the Dow in the last week of October of the midterm year, sell in the first week of January after the election", group: "Timing Techniques for Commodity Futures Markets \u{b7} Chapter 16", dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
            "E|\"Buy the Dow Jones Industrial Average in the last week of October, two years before the next Presidential election.\" (Table 16-1 parameter 1, p.168)",
            "X|\"Sell in the first week of January after the Presidential election.\" (Table 16-1 parameter 2)",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((BOOK, "Alexander presidential cycle", "buy last October, sell first January")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("buy_back", "Buy on the n-th last trading day of October of the midterm year (1 = last day; the window is the last week)", 1., 1., 6., 1.), p("sell_day", "Sell on the n-th trading day of January after the election (1 = first day; the window is the first week)", 1., 1., 6., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d).round().max(1.) as usize;
    let (back, sd) = (g("buy_back", 1.), g("sell_day", 1.));
    let ym = |i: usize| -> (i64, u32) { (x.r[i].date[0..4].parse().unwrap_or(0), x.r[i].date[5..7].parse().unwrap_or(0)) };
    let n = x.r.len();
    let mut out: Vec<Trade> = Vec::new();
    let mut cur: Option<usize> = None;
    for i in from..=to {
        let (y, m) = ym(i);
        match cur {
            None if y % 4 == 2 && m == 10 => {
                let later = (i + 1..n).take_while(|&k| ym(k) == (y, 10)).count(); // trading days still to come in October
                if later + 1 == back { cur = Some(i); }
            }
            Some(e) if y % 4 == 1 && m == 1 => {
                let before = (0..i).rev().take_while(|&k| ym(k) == (y, 1)).count();
                if before + 1 == sd {
                    out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: x.c[e], w: 1. }], exit_i: i, exit_px: x.c[i], reason: "first week of January after the election".into(), entry_kind: "close", signal_i: i, open: false, exits: vec![] });
                    cur = None;
                }
            }
            _ => {}
        }
    }
    if let Some(e) = cur { if e < to { out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: x.c[e], w: 1. }], exit_i: to, exit_px: x.c[to], reason: "open".into(), entry_kind: "close", signal_i: to, open: true, exits: vec![] }); } }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn buys_in_october_of_midterm_years_and_sells_in_january_after_the_election() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        let closed = t.iter().filter(|q| !q.open).count();
        let want = (0..r.len()).filter(|&i| r[i].date[0..4].parse::<i64>().unwrap() % 4 == 2 && &r[i].date[5..7] == "10" && (i + 1 == r.len() || &r[i + 1].date[5..7] != "10")
            && (i..r.len()).any(|k| r[k].date[0..4].parse::<i64>().unwrap() == r[i].date[0..4].parse::<i64>().unwrap() + 3 && &r[k].date[5..7] == "01")).count();
        assert!(want >= 2 && closed == want, "closed cycles {closed} vs {want}");
        for q in t.iter().filter(|q| !q.open) {
            let (e, xi) = (q.legs[0].i, q.exit_i);
            assert_eq!((x.r[e].date[0..4].parse::<i64>().unwrap() % 4, &x.r[e].date[5..7]), (2, "10"));
            assert_eq!((x.r[xi].date[0..4].parse::<i64>().unwrap() % 4, &x.r[xi].date[5..7]), (1, "01"));
        }
    }
}
