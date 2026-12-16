//! R. S. Dhankar (with M. Chakravarty), "Calendar Anomalies in Stock Markets" (chapter 6 of Capital Markets and Investment Decision Making, Springer India 2019,
//! reprint of Finance India XX(3) 2006; book id `dhankar`, catalogue row D014881). Printed p.111-121: the turn of the month (TOM) is calendar days 30, 31, 1, 2 (pdf p.7-8);
//! the SENSEX TOM mean daily return is 0.2827% against 0.0175% on the other days (t 2.06, Table 6.3); the conclusion (pdf p.10) says traders may earn more
//! "by the strategy of making purchases during the second half of a month and executing sales in the first half, especially during the turn of the month".
//! Lane K6 (16 Dec 2026). Reference authors/conv-1214/K6/dhankar_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "dhankar";
const ID: &str = "dhankar_india_tom";

const NOTE: &str = "[Stated trading strategy, India (pdf p.10) + 4 counted unstated choices (#339/#400)] The authors report no trade list: their evidence is the SENSEX 1991-2001 daily mean return of 0.2827% on turn-of-the-month days (calendar days 30, 31, 1, 2) against 0.0175% on the rest (Table 6.3, t 2.06), and they conclude that traders may buy in the second half of a month and sell in the first half, especially around the turn of the month. Nothing is compared with a printed result. The turn-of-the-month window (buy before calendar day 30, sell by day 2) is this lane's reading of the printed advice to buy in the second half of a month and sell in the first half, especially around the turn of the month. Counted choices: (1) the entry is the close of the last trading day on or before calendar day 29, so that the close-to-close returns of days 30 and 31 and of days 1 and 2 (the printed return definition, p.3) are all held; (2) the exit is the close of the last trading day on or before calendar day 2 of the next month (this can be the last day of the old month when days 1 and 2 are not trading days; a month whose entry and exit are the same bar is skipped), option exit_day 14 is the book's first-half window of Table 6.2; (3) February and months with holidays use the same calendar-day tests, no day is moved; (4) the first, possibly partial, month of the data is not entered. Declared application (not counted): the SENSEX is not held, run on the NSE index series (NIFTY 50, NIFTYBANK, NIFTYIT, NIFTYMIDCAP100) at one fixed unit, no costs (the authors say costs matter, p.10, and give none).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "India turn of the month: buy before calendar day 30, sell by calendar day 2 of the next month (Dhankar & Chakravarty)", group: "Calendar Anomalies in Stock Markets · India", dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
            "E|\"traders may earn higher returns by the strategy of making purchases during the second half of a month\" (pdf p.10); the window is calendar days 30, 31, 1, 2 (pdf p.7-8): bought at the close of the last trading day on or before day 29",
            "X|\"executing sales in the first half, especially during the turn of the month\" (pdf p.10): sold at the close of the last trading day on or before calendar day 2 of the next month (option exit_day 14 for the first-half window)",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("dhankar_tom", "India turn of the month", "Buy day 29, sell day 2")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("exit_day", "Sell at the close of the last trading day on or before this calendar day of the next month (printed turn of the month: 2; first half: 14)", 2., 1., 20., 1.)])
}

fn dom(d: &str) -> u32 { d[8..10].parse().unwrap_or(0) }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let exit_day = p.get("exit_day").copied().unwrap_or(2.).round().clamp(1., 28.) as u32;
    let ym = |i: usize| x.r[i].date[..7].to_string();
    let mut months: Vec<(String, Vec<usize>)> = Vec::new();
    for i in 0..x.r.len() { let m = ym(i); match months.last_mut() { Some((k, v)) if *k == m => v.push(i), _ => months.push((m, vec![i])) } }
    let mut out = Vec::new();
    for w in 1..months.len() {
        let (cur, nxt) = (&months[w - 1].1, &months[w].1);
        if cur[0] == 0 { continue; } // the first month of the data may start mid-month
        let Some(&e) = cur.iter().rev().find(|&&i| dom(&x.r[i].date) <= 29) else { continue };
        let xi = nxt.iter().rev().find(|&&i| dom(&x.r[i].date) <= exit_day).copied().unwrap_or(*cur.last().unwrap());
        if xi <= e || e < from || xi > to { continue; }
        out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: x.c[e], w: 1. }], exit_i: xi, exit_px: x.c[xi], reason: "calendar day 2 of the next month".into(), entry_kind: "close", signal_i: e, open: false, exits: vec![] });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn buys_on_or_before_day_29_and_sells_on_or_before_day_2() {
        let r = super::super::sctraub::tests::bars(300);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5);
        for q in &t {
            let (e, xi) = (q.legs[0].i, q.exit_i);
            assert!(dom(&r[e].date) <= 29);
            // no later bar of the entry month is still on or before day 29
            assert!(r[e + 1..].iter().take_while(|b| b.date[..7] == r[e].date[..7]).all(|b| dom(&b.date) > 29));
            assert!(xi > e);
        }
    }
}
