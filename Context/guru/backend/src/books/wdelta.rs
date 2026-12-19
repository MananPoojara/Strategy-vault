//! J. Welles Wilder, "The Delta Phenomenon or the Hidden Order in All Markets" (Delta Society 1991; catalogue row D001364; book id `wdelta`), Part VII Super Long Term Delta (SLTD), printed pp.156-159 (PDF pp.160-163):
//! "if one had bought T-Bonds anytime during the month of every low SLTD average point and sold the bonds anytime during the month of every high SLTD average point that he would have had a profit 100% of the time ...
//! on every trade", and the printed list of the projected BUY and SELL months 1990-1999 (given to Delta members to buy Zero Coupon bonds on each projected low and sell on each projected high, "so far this has continued to work").
//! One card, a dated-trades card like hca13_dated_trades (R4 #492a): the book-printed dates, no rule beyond the list. Lane K3 (19 Dec 2026, TA category).
use crate::connors::{Ctx, Leg, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "wdelta";
pub const ID: &str = "wdelta_sltd_tbond";

const NOTE: &str = "[Book-printed dates, no rule beyond the list; R4 #492a, #502] The book gives no signal rule: the Delta Phenomenon is a calendar of projected turning months computed from the author's patented dates (Part VII: the SLTD turning points of T-Bonds, an average month for every high and low projected from 1990 to 2000) and the card is that list. Printed (PDF pp.160-163): the BUY months Nov 1990, Apr 1992, Feb 1993, Jun 1994, Mar 1995, Jul 1996, Jun 1997, Jul 1998 and the SELL months Mar 1991, Aug 1992, Jan 1994, Nov 1994, Jun 1995, Mar 1997, Nov 1997, Jan 1999 (published in April 1990 with the accuracy of each date), alternating buy, sell, buy, sell: eight round trips; the claim is that bonds bought anytime during the month of every low SLTD average point and sold anytime during the month of every high one give a profit 100 percent of the time on every trade (shown for 1981-1989 by overlay on a monthly chart, projected 1990-2000, 'so far this has continued to work'). The book trades zero coupon bonds; the held series is the Norgate back-adjusted T-bond future (&ZB). Unstated: (1) the day: 'anytime during the month' is read as the close of the first session of the buy month and of the sell month; (2) the instrument: the T-bond future instead of zero coupon bonds; (3) costs: none. The general Delta method is not a system (the author says so). Results are kept apart: the card is withheld in the gate because the printed claim of a profit on every trade is contradicted by the data.";

/// (buy year, buy month, sell year, sell month) in the printed order
pub const ROWS: &[(i32, u32, i32, u32)] = &[(1990, 11, 1991, 3), (1992, 4, 1992, 8), (1993, 2, 1994, 1), (1994, 6, 1994, 11), (1995, 3, 1995, 6), (1996, 7, 1997, 3), (1997, 6, 1997, 11), (1998, 7, 1999, 1)];

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Wilder Delta: T-bond SLTD, buy and sell on the printed months 1990-1999", group: "Wilder · Delta Phenomenon", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|BUY (PDF p.163): November 1990, April 1992, February 1993, June 1994, March 1995, July 1996, June 1997, July 1998",
            "X|SELL (PDF p.163): March 1991, August 1992, January 1994, November 1994, June 1995, March 1997, November 1997, January 1999",
            "F|\"if one had bought T-Bonds anytime during the month of every low SLTD average point and sold the bonds anytime during the month of every high SLTD average point that he would have had a profit 100% of the time ... on every trade.\" (printed p.156)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("wdelta_sltd_tbond", "Delta SLTD T-bond dates", "printed buy and sell months 1990-1999")) }
pub fn params(_id: &str) -> Option<Vec<crate::connors::ParamDef>> { None }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let n = x.r.len();
    let first_of = |y: i32, m: u32| x.r.partition_point(|r| r.date.as_str() < format!("{y:04}-{m:02}-01").as_str());
    let in_month = |i: usize, y: i32, m: u32| i < n && x.r[i].date.starts_with(&format!("{y:04}-{m:02}"));
    let mut out = Vec::new();
    for &(by, bm, sy, sm) in ROWS {
        let (b, s) = (first_of(by, bm), first_of(sy, sm));
        // a month missing from the data (the file starts later or ends earlier) is not the printed trade
        if !in_month(b, by, bm) || b < from || b > to { continue; }
        if !in_month(s, sy, sm) || s > to { continue; }
        out.push(Trade { dir: 1.0, legs: vec![Leg { i: b, px: x.c[b], w: 1.0 }], exit_i: s, exit_px: x.c[s], reason: "printed SELL month: first session close".into(), entry_kind: "close", signal_i: b, open: false, exits: vec![] });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn the_eight_printed_round_trips_on_the_first_sessions_of_the_months() {
        let mut r: Vec<Row> = Vec::new();
        for y in 1990..=1999 { for m in 1..=12u32 { for d in [2u32, 15] { r.push(Row { ticker: "T".into(), date: format!("{y:04}-{m:02}-{d:02}"), open: 100., high: 101., low: 99., close: 100. + (y - 1990) as f64 * 12. + m as f64 + d as f64 / 100., volume: None }); } } }
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 8);
        let ds = |i: usize| r[i].date.as_str();
        assert_eq!((ds(t[0].legs[0].i), ds(t[0].exit_i)), ("1990-11-02", "1991-03-02"));
        assert_eq!((ds(t[7].legs[0].i), ds(t[7].exit_i)), ("1998-07-02", "1999-01-02"));
        assert!(t.iter().all(|t| t.exit_i > t.legs[0].i));
        assert!(run("x", &x, 0, 5, &Params::new()).is_none());
    }
}
