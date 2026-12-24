//! Lane K4 (19 Dec 2026, D056710; lead assignment 00:36): Harry S. Dent Jr., "The Next Great Bubble Boom" (2004), the presidential-cycle calendar rule (pdf pp.88-90, Figures 3.3-3.5): hold the S&P 500 and be out of stocks, in
//! T-bills, from May through September of every midterm year. Book id `dnbb`. Daily bars on the S&P 500 and its ETF (declared application, R4 #340). Independent reference authors/catalog-1214/k4/dnbb_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;

pub const BOOK: &str = "dnbb";
pub const ID: &str = "dnbb_midterm_out";
/// R4 #742: the decennial switch (printed pp.77-81), a second card of the same book. Lane K1. Reference: authors/conv-1123/dent/ref.py.
pub const DEC: &str = "dent_decennial";
const DEC_NOTE: &str = "UNVERIFIED: the book prints 9.42% a year against 7.43% for the S&P 500 over 1952-2002 (inflation-adjusted, with dividends); ours on S&P 500 Index (Norgate $SPX) is price only, not adjusted for inflation: 8.69% against 7.34%. For 1900-2002 (without dividends or inflation) the book prints both 8.94% and 9.88% for the same rule, and page 79 gives two end values for it, 6,066.86 in the text and 6600.86 in the figure. Unstated choices: (1) each switch is made at the close of the last trading day of the month before (end of year 9, end of June of year 2, end of July and end of October of year 7); (2) cash earns nothing while out, not Treasury bills; (3) the first holding starts at the first bar of the data allowed by the calendar and the last is marked open; a chosen start date inside an invested stretch waits for the next switch.";
const DEC_BASIS: &str = "Dent, The Next Great Bubble Boom (2004) printed pp.77-81: the S&P 500 held except years 0 and 1, January to June of year 2 and August to October of year 7; run on the S&P 500 and its ETF as a declared application (R4 #340), UNVERIFIED";
/// in the market during this month: not year 0 or 1, not January-June of year 2, not August-October of year 7
fn dec_invested(d: &str) -> bool { let (y, m) = ym(d); let y = y.rem_euclid(10); !(y <= 1 || (y == 2 && m <= 6) || (y == 7 && (8..=10).contains(&m))) }
pub fn basis(id: &str) -> &'static str { if id == DEC { DEC_BASIS } else { POLICY_BASIS } }
pub const POLICY_KIND: (&str, &[&str]) = ("index_or_etf", &["index", "etf"]);
pub const POLICY_BASIS: &str = "Dent, The Next Great Bubble Boom (2004) pp.88-90: the S&P 500 held except from May through September of every midterm year, 1952-2002; run on the S&P 500 and its ETF as a declared application (R4 #340), UNVERIFIED";

const NOTE: &str = "[Illustrated rule with printed results that cannot be reproduced; 4 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The book prints (pp.88-90, Figures 3.3-3.5): hold the S&P 500; every second year of the presidential cycle (the midterm years 1954 ... 2002) be out of stocks and in T-bills for May through September and back in at the end of September ('better to get out at the end of September ... for testing'); results 1952-2002: $1 grows to $89.29 against $41.60 for buy and hold, 9.02% a year against 7.43%. Counted choices: (1) a midterm year is a calendar year divisible by 4 with remainder 2 (1954, 1958 ... 2002, 2006 ...); (2) the exit is at the close of the last trading day of April and the re-entry at the close of the last trading day of September (the book's 'end of September'); (3) the T-bill return of the out months (DTB3) is NOT credited: the card's trades are the in-market stretches only, so the card's equity is lower than the book's by the bills; (4) the first stretch starts at the first bar of the data and the last one is marked open. The printed figures are not reproduced by this card, which cannot credit bills: a rotation-style account (as ftfed and gadm use with DTB3) would be needed. OFFLINE reference, not the published engine (authors/catalog-1214/k4/dnbb_offline.py, Norgate $SPX closes from 1928 and DTB3 from 1954, the previous business day's print): over 1952-01-02 to 2002-12-31 the switch with bills gives $99.62 against $36.97 for buy and hold (9.44% against 7.34% a year; 8.84% without bills), against the book's $89.29 against $41.60 (9.02% against 7.43%): the same direction, not the same levels, and the buy-and-hold figures differ by 12% (the book's index series is not identified), so the printed numbers are not reproduced.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Dent midterm-year switch: hold the S&P 500, out from May through September of every midterm year", group: "Dent · The Next Great Bubble Boom",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|a midterm year of the presidential cycle (1954, 1958 ... 2002), May through September (pp.88-90)",
            "E|buy the S&P 500 at the close of the last trading day of September of a midterm year (and at the start of the data)",
            "X|sell at the close of the last trading day of April of the next midterm year, into T-bills for May through September"],
        notes: NOTE, claim: None },
        StrategyDef { id: DEC, name: "Dent decennial switch: out for years 0, 1 and half of 2, and August-October of year 7", group: "Dent · The Next Great Bubble Boom",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "E|\"reinvesting on June 30 of the '2' year and then being out from August through October of the '7' year, and then being back in until the end of the '9' year\" (printed p.78): buy at the end of June of year 2 and at the end of October of year 7",
            "X|\"being out from the beginning of the '0' year\" (p.78): sell at the last close of year 9, and at the last close of July of year 7"],
        notes: DEC_NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { match id { ID => Some((ID, "Dent midterm-year switch", "Dent")), DEC => Some((DEC, "Dent decennial switch", "Dent")), _ => None } }
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }

fn ym(d: &str) -> (i32, u32) { (d[0..4].parse().unwrap_or(0), d[5..7].parse().unwrap_or(0)) }
/// in the market on this bar: not May through September of a midterm year
fn invested(d: &str) -> bool { let (y, m) = ym(d); !(y.rem_euclid(4) == 2 && (5..=9).contains(&m)) }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if to >= x.c.len() || from > to { return None; }
    if id == DEC {
        let n = x.r.len();
        let tgt: Vec<i8> = (0..n).map(|i| i8::from(dec_invested(&x.r[(i + 1).min(n - 1)].date))).collect();
        return Some(crate::books::rbtie::target_trades(x, &tgt, from, to, false, "decennial out period"));
    }
    if id != ID { return None; }
    let mut out = vec![];
    let mut pos: Option<(usize, f64)> = None;
    for k in from..=to {
        let inv = invested(&x.r[k].date);
        if pos.is_none() && inv {
            // the entry is the close of the bar before the first invested bar, or the first bar of the data
            if k == from { pos = Some((k, x.c[k])); } else if !invested(&x.r[k - 1].date) { pos = Some((k - 1, x.c[k - 1])); } else { pos = Some((k, x.c[k])); }
        }
        if let Some((ei, ep)) = pos {
            let next_out = k + 1 <= to && !invested(&x.r[k + 1].date);
            if next_out && inv { out.push(day_trade(1.0, ei, ep, k, x.c[k], "end of April of a midterm year", "close", false)); pos = None; }
        }
    }
    if let Some((ei, ep)) = pos { out.push(day_trade(1.0, ei, ep, to, x.c[to], "open at the end of the data", "close", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(n: usize) -> Vec<Row> {
        // 12 months of 28 days a year from January 2010 (a midterm year)
        (0..n).map(|i| { let p = 100.0 + i as f64 * 0.1; Row { ticker: "T".into(), date: format!("{}-{:02}-{:02}", 2010 + i / 336, (i % 336) / 28 + 1, i % 28 + 1), open: p, high: p + 0.5, low: p - 0.5, close: p, volume: None } }).collect()
    }
    #[test]
    fn the_midterm_year_is_out_from_may_through_september_and_back_in_at_the_end_of_september() {
        let r = rows(336 * 3);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() == 2, "{t:?}");
        // first stretch: January 2010 to the last day of April 2010
        assert_eq!(t[0].legs[0].i, 0);
        assert_eq!(r[t[0].exit_i].date, "2010-04-28");
        // second: the close of 2010-09-28 (the last September bar) on, still open at the end of the data (2012 is no midterm year)
        assert_eq!(r[t[1].legs[0].i].date, "2010-09-28");
        assert!(t[1].open);
        assert!(!invested("2010-05-01") && !invested("2010-09-15") && invested("2010-10-01") && invested("2011-06-01") && invested("2012-05-01") && !invested("2014-05-01") && !invested("2014-07-01"));
    }
    #[test]
    fn decennial_out_periods() {
        for d in ["2020-01-02", "2021-12-31", "2022-06-30", "2027-08-02", "2027-10-29"] { assert!(!dec_invested(d), "{d}"); }
        for d in ["2022-07-01", "2027-07-30", "2027-11-01", "2029-12-31", "2023-01-03"] { assert!(dec_invested(d), "{d}"); }
    }
    /// K4_CSV=<csv> K4_T=<ticker> K4_DUMP=<out>: trades on one ticker, for authors/catalog-1214/k4/dnbb_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(csv), Ok(tk), Ok(out)) = (std::env::var("K4_CSV"), std::env::var("K4_T"), std::env::var("K4_DUMP")) else { return };
        let mut r: Vec<Row> = Vec::new();
        for l in std::fs::read_to_string(csv).unwrap().lines().skip(1) {
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != tk { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            r.push(Row { ticker: tk.clone(), date: format!("{}-{}-{}", d[2], d[1], d[0]), open: c[2].parse().unwrap(), high: c[3].parse().unwrap(), low: c[4].parse().unwrap(), close: c[5].parse().unwrap(), volume: None });
        }
        r.sort_by(|a, b| a.date.cmp(&b.date));
        let x = Ctx::new(&r, &r, &[]);
        let mut s = String::new();
        for tr in run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap() { s += &format!("{ID}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.legs[0].px, tr.exit_px, tr.open); }
        std::fs::write(out, s).unwrap();
    }
}
