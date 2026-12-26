//! Book id `tgfa`: "A Trader's Guide to Financial Astrology: Forecasting Market Cycles Using Planetary and Lunar Movements" (Wiley 2015; Larry Pesavento and Shane Smoleny; catalogue row D013608), Chapter 8 "Testing the Effect of the New Moon on the Market"
//! (PDF pp.134-137, Table 8.1): the efficiency test of the Dow Jones 1885-2013 around the New Moon (Sun conjunct Moon) finds the strongest
//! period "from -3 days before to +14 days after": "the buy signal occurs 3 days before the New Moon (-3), the sell signal occurs 14 days after the New Moon (+14), a long strategy", 17 days a month in the market.
//! Lane K3 (18 Dec 2026, TA category). Reference authors/conv-1123/K3/tgfa/tgfa_ref.py (own lunation computation).
use crate::books::ctcn::phase_jde;
use crate::books::sctraub::days;
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "tgfa";
const ID: &str = "tgfa_newmoon";

const NOTE: &str = "[Declared adaptation (R4 #340/#364) + 3 counted unstated readings (#339/#400)] Printed (Ch.8, PDF pp.134-137, Table 8.1): the New Moon (Sun conjunct Moon) coincides with the market bottom and the Full Moon 15 days later with the peak; the efficiency test on the Dow Jones 1885-2013 (1,583 cycles) gives the strongest long period from 3 days before to 14 days after the New Moon: buy 3 days before the New Moon, sell 14 days after, 17 days a month (56.7 percent of the time) in the market, 887 winners (56 percent) and 696 losers, largest winner 27.87 percent, largest loser 32.2 percent, efficiency test profit $21,426 (2,142.6 percent) against a buy-and-hold profit of $450,740 (45,074 percent) (the book itself says buy-and-hold was better by a factor of 22). The vault holds the Dow Jones only from 1970, so the printed table is not reproduced; the rule runs on the index and ETF series we hold. Unstated: (1) the days are calendar days from the New Moon date in UT (the instant computed with the Meeus phase series, accurate to minutes), and a date that is not a trading day is taken as the first trading day on or after it, for the buy and for the sell; (2) trades are at the close of the day, as the book charts closing prices; (3) a run ends with an open trade marked at the last close if the sell date is after the data. One unit, no costs, long only. The solar and lunar cycle oscillators of Chapters 10-11 fit their own swings to the data and are not coded.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Long from 3 days before to 14 days after each New Moon (Trader's Guide to Financial Astrology)", group: "Financial astrology · lunar cycle", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|The New Moon is the Sun conjunct Moon; \"the New Moon coincides with the market bottom ... +15 days after the New Moon the market peaks on the Full Moon\" (pdf p.135)",
            "E|\"The buy signal occurs 3 days before the New Moon (-3).\" (pdf p.135, Table 8.1: Buy Days before Aspect -3)",
            "X|\"The sell signal occurs 14 days after the New Moon (+14). The strategy is a long strategy.\" (pdf p.135-136, Table 8.1: Sell Days after Aspect 14; 17 days a month, 56.7 percent)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("tgfa_newmoon", "New Moon window", "buy 3 days before, sell 14 days after the New Moon")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("before", "Buy days before the New Moon (printed 3)", 3., 0., 14., 1.), p("after", "Sell days after the New Moon (printed 14)", 14., 1., 29., 1.)])
}

/// UT dates (days since 1970-01-01) of the New Moons from `d0` to `d1`
fn new_moons(d0: i64, d1: i64) -> Vec<i64> {
    let k0 = ((d0 as f64 / 365.2425 + 1970. - 2000.) * 12.3685).floor() as i64 - 2;
    let k1 = ((d1 as f64 / 365.2425 + 1970. - 2000.) * 12.3685).ceil() as i64 + 2;
    (k0..=k1).map(|k| (phase_jde(k as f64, false) - 2440587.5).floor() as i64).collect()
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d).round() as i64;
    let (before, after) = (g("before", 3.), g("after", 14.));
    let dd: Vec<i64> = x.r.iter().map(|r| days(&r.date)).collect();
    let first_on_or_after = |d: i64| dd.partition_point(|&v| v < d);
    let mut out: Vec<Trade> = Vec::new();
    for nm in new_moons(dd[from], dd[to]) {
        if nm - before < dd[0] { continue; } // R4 #933 ADD.2 / #957 (4): the buy day lies before the data, the signal is not taken
        let (b, s) = (first_on_or_after(nm - before), first_on_or_after(nm + after));
        if b < from || b > to || (!out.is_empty() && b <= out.last().unwrap().exit_i) { continue; }
        let mk = |e: usize, t: usize, why: &str, open: bool| Trade { dir: 1., legs: vec![Leg { i: e, px: x.c[e], w: 1.0 }], exit_i: t, exit_px: x.c[t], reason: why.into(), entry_kind: "close", signal_i: e, open, exits: vec![] };
        if s <= to && s > b { out.push(mk(b, s, "sold 14 days after the New Moon", false)); }
        else if s > to { out.push(mk(b, to, "open", true)); }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn meeus_new_moons_match_the_books_printed_table() {
        // New Moons printed in the book's Appendix A (Eastern Daylight Time converted to UT by +4 h), within 6 minutes (printed seconds, Meeus series in ephemeris time)
        let unix = |y: i64, m: u32, d: u32, h: f64| (crate::books::sctraub::days(&format!("{:04}-{:02}-{:02}", y, m, d)) as f64) + h / 24.0 + 2440587.5;
        for (y, m, d, h) in [(2015, 1, 20, 13. + 12. / 60. + 53. / 3600.), (2015, 2, 18, 23. + 46. / 60. + 24. / 3600.), (2015, 3, 20, 9. + 35. / 60. + 20. / 3600.), (2024, 12, 1, 6. + 20. / 60. + 21. / 3600.), (2024, 12, 30, 22. + 25. / 60. + 43. / 3600.)] {
            let target = unix(y, m, d, h);
            let k = ((target - 2451550.09766) / 29.530588861).round();
            let got = phase_jde(k, false);
            assert!((got - target).abs() * 1440. < 6.0, "{y}-{m}-{d}: {} minutes", (got - target).abs() * 1440.);
        }
    }
    #[test]
    fn new_moon_window_on_known_dates() {
        // new moon 2000-01-06 (18:14 UT): buy 3 Jan, sell 20 Jan; new moon 2000-02-05 (13:03 UT): buy 2 Feb, sell 19 Feb
        let r: Vec<Row> = (0..60).map(|i| { let d = 1 + i; let (m, dd) = if d <= 31 { (1, d) } else { (2, d - 31) }; Row { ticker: "T".into(), date: format!("2000-{:02}-{:02}", m, dd), open: 100., high: 101., low: 99., close: 100. + i as f64, volume: None } }).filter(|r| r.date.as_str() <= "2000-02-29").collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        let ds = |i: usize| r[i].date.as_str();
        assert!(t.iter().any(|t| ds(t.legs[0].i) == "2000-01-03" && ds(t.exit_i) == "2000-01-20"));
        assert!(t.iter().any(|t| ds(t.legs[0].i) == "2000-02-02" && ds(t.exit_i) == "2000-02-19"));
        assert!(run("x", &x, 0, 5, &Params::new()).is_none());
        // data starting after the buy day (3 Jan): that New Moon is not traded
        let late: Vec<Row> = r.iter().filter(|r| r.date.as_str() >= "2000-01-05").cloned().collect();
        let t = run(ID, &Ctx::new(&late, &late, &[]), 0, late.len() - 1, &Params::new()).unwrap();
        assert_eq!(late[t[0].legs[0].i].date, "2000-02-02");
    }
}
