//! Anthony J. Cataldo II and Arline A. Savage, "The January Effect and Other Seasonal Anomalies: A Common Theoretical Framework" (JAI Press 2000; book id `cataldo`,
//! catalogue row D015926), Chapter 11 "End-of-the-month and turn-of-the-month effects" (PDF p.211, epigraph quoting Merrill 1966, p.13): "try to buy for profit before the last
//! three days of a month, and sell for profit after the first three days of a month". The book's own DJIA statistics for the same window are on PDF p.218 and p.255.
//! Lane K6 (16 Dec 2026). Reference authors/conv-1214/K6/cataldo_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "cataldo";
const ID: &str = "cataldo_merrill_tom";

const NOTE: &str = "[Quoted practitioner rule (Merrill 1966) + 3 counted unstated choices (#339/#400)] The authors quote the rule as a chapter epigraph and do not trade it; their own contribution is the DJIA turn-of-the-month regression (last trading day and trading days 1 to 3 of the month earn more than an average day, PDF p.218, p.255), so no printed trade result exists and nothing is compared (R4 #368). Run on the US indices the vault holds (SPX, DJI daily; the book uses the DJIA 1885-1998), one fixed unit, no costs. (1) 'Before the last three days of a month' = bought at the close of the 4th-to-last trading day of the month (the last three trading days then fall inside the holding period); (2) 'after the first three days' = sold at the close of the 3rd trading day of the next month (not the open of the 4th); (3) a month is entered only when the next month has bars (the data's last month is not entered) and when it is not the first, possibly partial, month of the data; trades are kept when entry and exit lie inside the run window. One position at a time (the holding period of one month never overlaps the next); no stop and no target (a pure calendar rule, the book states none). Trading days are the bars of the series (index holidays are not bars).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Merrill turn-of-the-month: buy before the last three days of a month, sell after the first three days of the next (Cataldo and Savage, ch.11)", group: "The January Effect and Other Seasonal Anomalies · Chapter 11", dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
            "E|\"try to buy for profit before the last three days of a month\" (Merrill 1966 p.13, quoted at the head of Chapter 11, PDF p.211): bought at the close of the 4th-to-last trading day",
            "X|\"and sell for profit after the first three days of a month\" (same quotation): sold at the close of the 3rd trading day of the next month",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("cataldo_tom", "Turn of the month (Merrill)", "Buy 4th-to-last day, sell 3rd day of the next month")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("before", "Buy at the close of the Nth-to-last trading day (printed: before the last 3 days, so 4th-to-last)", 4., 2., 10., 1.), p("after", "Sell at the close of the Nth trading day of the next month (printed: after the first 3 days)", 3., 1., 10., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d).round().max(1.) as usize;
    let (before, after) = (g("before", 4.), g("after", 3.));
    let ym = |i: usize| x.r[i].date[..7].to_string();
    // month groups over the whole series (trading-day counts need the full month); trades are kept when entry and exit lie inside [from, to]
    let mut months: Vec<(String, Vec<usize>)> = Vec::new();
    for i in 0..x.r.len() { let m = ym(i); match months.last_mut() { Some((k, v)) if *k == m => v.push(i), _ => months.push((m, vec![i])) } }
    let mut out = Vec::new();
    for w in 1..months.len() {
        let (cur, nxt) = (&months[w - 1].1, &months[w].1);
        if months[w - 1].1[0] == 0 || cur.len() < before || nxt.len() < after { continue; } // the first month of the data may start mid-month
        let (e, xi) = (cur[cur.len() - before], nxt[after - 1]);
        if e < from || xi > to { continue; }
        out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: x.c[e], w: 1. }], exit_i: xi, exit_px: x.c[xi], reason: "after the first three days of the month".into(), entry_kind: "close", signal_i: e, open: false, exits: vec![] });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn buys_the_fourth_to_last_day_and_sells_the_third_day_of_the_next_month() {
        let r = super::super::sctraub::tests::bars(300);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5);
        for q in &t {
            let (e, xi) = (q.legs[0].i, q.exit_i);
            assert_eq!(r[xi].date[..7] != r[e].date[..7], true);
            // exactly three trading days of the entry month remain after the entry bar
            assert_eq!(r[e + 1..].iter().take_while(|b| b.date[..7] == r[e].date[..7]).count(), 3);
            assert_eq!(r[..=xi].iter().rev().take_while(|b| b.date[..7] == r[xi].date[..7]).count(), 3);
        }
    }
}
