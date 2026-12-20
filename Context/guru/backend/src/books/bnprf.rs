//! Benner, "Benner's Prophecies of Future Ups and Downs in Prices" (3rd ed. 1884; research share, D053868), the hog and corn price cycles (printed pp.64-68 hogs, p.75 advice, pp.79-80 corn, pp.140-143 "Prophecies Verified").
//! Printed years: hog and corn HIGH-priced years 1853, 1858, 1864, 1869, 1875, then 1880, 1886, 1891 (future); LOW-priced years 1850, 1855, 1861, 1866, 1872, then 1877, 1883, 1888 (future); the short cycles "alternately six and five years" and "eleven year cycles", each high year three years after a low year.
//! Book id `bnprf`. Lane K5 (20 Dec 2026). A dated-list card, long only, on the Norgate continuous lean hogs (&HE) and corn (&ZC) (futures.rs CARDS_K5BP).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;

pub const BOOK: &str = "bnprf";
pub const ID: &str = "bnprf_hog_corn_cycle";
pub fn reviewed(id: &str) -> bool { id == ID }

const NOTE: &str = "[Printed dated cycle; hindsight dates, unverified] Benner prints the hog and corn price cycle as dated years: low-priced years 1850, 1855, 1861, 1866, 1872 and (future) 1877, 1883, 1888, high-priced years 1853, 1858, 1864, 1869, 1875 and (future) 1880, 1886, 1891, \"alternately six and five years\" inside \"eleven year cycles\" (hogs pp.64-68, corn pp.79-80; \"prophecies verified\" pp.140-143); of a low year he writes that on \"the periodical advance after a year of good crops and low prices ... it would pay you to hold for a rise\" (p.75). The card buys at the start of each low-priced year and sells at the end of the high-priced year three years later (audit-read rule, buy low year / exit high year). 4 labelled choices (R4 #339/#502): (1) instrument: Norgate continuous lean hogs (&HE) and corn (&ZC) stand for the book's hog and corn prices (the book's series are 1800s annual averages, not held; pig-iron is not run); (2) the dates beyond the last printed year 1891 extend the printed 5/6-year alternation (a low year every 11 years from 1872 and from 1877, the high year three years after each), so the years in the held data (1982, 1987, 1993, 1998, 2004, 2009, 2015, 2020) are computed, not printed, and the dates are hindsight; (3) the trade is entered at the close of the first trading day of the low year and exited at the close of the last trading day of the high year (the book gives years only); (4) long only, no short in high years (the book advises selling, not shorting). A position that would have been open on the first held bar is not opened mid-signal; the last trade is marked open. The book's own annual-average prices are not held, so no result is compared with the book; no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Benner hog and corn price cycle: long from the low-priced year to the end of the high-priced year (dated list)", group: "Benner Prophecies · Hog and corn cycle", session: 0, dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|Low-priced years 1850, 1855, 1861, 1866, 1872, then 1877, 1883, 1888; high-priced years 1853, 1858, 1864, 1869, 1875, then 1880, 1886, 1891: \"alternately six and five years\" in \"eleven year cycles\" (hogs pp.64-68, corn pp.79-80)",
            "E|\"on the periodical advance after a year of good crops and low prices ... pay you to hold for a rise\" (p.75): buy at the start of a low-priced year, the high-priced year coming three years later",
            "X|Sell at the end of the high-priced year (\"on the periodical decline, after a year of short crops and high prices ... then would be the time to sell\", p.75)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some((ID, "Benner Prophecies · Hog and corn cycle", "dated price cycle")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> { reviewed(id).then(Vec::new) }

/// Held in the cycle: a low year (year % 11 is 2 or 7: 1872, 1877, 1883, 1888 ...) through the high year three years later.
fn in_cycle(y: i32) -> bool { matches!(y.rem_euclid(11), 2..=5 | 7..=10) }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let yr = |i: usize| x.r[i].date.get(..4).and_then(|s| s.parse::<i32>().ok());
    // flat on the last bar of the high year, so that the close-fill exit is that bar's close (the target changes one bar early)
    // a cycle is entered only at the first bar of a low year, never mid-way (a series that starts in a high year skips that cycle)
    let mut on = false;
    let tgt: Vec<i8> = (0..x.r.len()).map(|i| {
        let y = yr(i);
        if y.is_some_and(|y| matches!(y.rem_euclid(11), 2 | 7)) && (i == 0 || yr(i - 1) != y) { on = true; }
        if !y.is_some_and(in_cycle) { on = false; }
        (on && (i + 1 >= x.r.len() || yr(i + 1).is_some_and(in_cycle))) as i8
    }).collect();
    Some(target_trades(x, &tgt, from, to, false, "end of the high-priced year"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn the_cycle_reproduces_every_printed_year() {
        let low = |y: i32| matches!(y.rem_euclid(11), 2 | 7);
        let high = |y: i32| matches!(y.rem_euclid(11), 5 | 10);
        for y in [1850, 1855, 1861, 1866, 1872, 1877, 1883, 1888] { assert!(low(y), "low {y}"); }
        for y in [1853, 1858, 1864, 1869, 1875, 1880, 1886, 1891] { assert!(high(y), "high {y}"); }
        assert!(!low(1880) && !in_cycle(1881) && !in_cycle(1882) && !in_cycle(1887) && in_cycle(1883) && in_cycle(1886));
    }
    #[test]
    fn buys_the_first_bar_of_a_low_year_and_sells_the_last_bar_of_the_high_year() {
        let mut rows: Vec<Row> = vec![];
        for y in 1981..=1992 { for m in 1..=12 { rows.push(Row { ticker: "T".into(), date: format!("{y}-{m:02}-15"), open: 100., high: 101., low: 99., close: 100. + rows.len() as f64 * 0.1, volume: None }); } }
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(ID, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        let d = |i: usize| rows[i].date.clone();
        assert_eq!(t.len(), 2, "1982-1985 and 1987-1990");
        assert_eq!((d(t[0].legs[0].i), d(t[0].exit_i)), ("1982-01-15".to_string(), "1985-12-15".to_string()));
        assert_eq!((d(t[1].legs[0].i), d(t[1].exit_i)), ("1987-01-15".to_string(), "1990-12-15".to_string()));
        assert!(run("bnprf_x", &x, 0, 5, &Params::new()).is_none());
    }
}
