//! Teweles, Jones and Warwick, "The Futures Game" (3rd ed., McGraw-Hill 1999; book id `tfg`, catalogue row D012544), Chapter 4 "Basics of the Game" (printed p.118-119, PDF p.152-153):
//! Alexander's x percent filter (always in the market, the same mechanics as the `acatr` Chang-Osler filter, which this module calls; family acatr_filter) and Cootner's 40-week moving-average rule with the 5 percent threshold, on US stocks (the 0 percent threshold is the live `tekm_sma40w` rule and is linked there).
//! Lane K6 (20 Dec 2026). Reference authors/conv-1214/K6/tfg_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "tfg";
const IDS: &[&str] = &["tfg_alexander_5", "tfg_alexander_10", "tfg_alexander_20", "tfg_alexander_30", "tfg_cootner_5", SOY];
pub const SOY: &str = "tfg_cootner_soy";
pub fn reviewed(id: &str) -> bool { IDS.contains(&id) }
/// The Alexander cards only; the Cootner card has its own stock-only policy line in instrument_policy.rs.
pub fn alexander(id: &str) -> bool { id.starts_with("tfg_alexander_") }

const AL: &[&str] = &[
    "E|\"As soon as the closing price moves up x percent from some initial point, the security is bought\" (p.118): the initial point is the first close of the test window",
    "X|\"held until its price moves down x percent from a high subsequent to the first purchase, at which time the long position is abandoned and a short position instituted\" (p.119)",
    "X|\"the short position is maintained until the closing price again rises x percent above a low subsequent to the previous sell, at which time the short position is covered and a long position is entered\" (p.119)",
];
const CO: &[&str] = &[
    "E|\"Buy the stock when the price exceeds a 40-week moving average by more than a given percentage (threshold amount)\" (p.119): the weekly close against the 40-week simple average of weekly closes (this week included)",
    "X|\"and sell the stock whenever the price dips below the moving average by any amount\" (p.119)",
    "E|\"sell the stock short whenever it falls below the moving average by more than the threshold amount, and cover the short sale whenever the price rises above the moving average by any amount\" (p.119)",
];
const AL_NOTE: &str = "[Quoted study rule (Alexander 1961, as described by the book) + 4 counted unstated choices (#339/#400)] The book prints no number for it: Alexander tried x = 1 to 50 percent on US industrial averages 1897-1959 and found positive results for x = 5 to 30 percent. Choices, one each: (1) x = 5, 10, 20 and 30 (the book prints only that range as positive); (2) the first close of the window is the initial point; (3) the first position is whichever x percent move comes first, so it can be a short where the book starts with a purchase (acatr filter code, counted not changed); (4) fills at the close (printed 'closing price'). Same rule as acatr_filter_05/1/2 (Chang and Osler, FX), other x values; this card runs that code. Run on index price series, the book's own test object (stock price averages); declared application. The code takes the high (low) as the running high (low) since the initial point, not only since the purchase (sale) as the book words it.";
const CO_NOTE: &str = "[Quoted study rule (Cootner 1962, as described by the book) + 2 counted unstated choices (#339/#400)] Cootner's weekly closes of 45 NYSE stocks 1956-60 are summarised only in words (both thresholds beat buy-and-hold gross, neither after commissions; no numbers), so there is no printed result to compare. Only the 5 percent threshold is on this card: the 0 percent threshold is the same rule and market as tekm_sma40w (Shrader), which cites this book as a second source. Choices: (1) the average is the simple mean of the last 40 weekly closes including the current week; (2) the weekly close is the last trading day of the week and fills there. Flat between the two bands is printed. Runs on actual US stocks, the book's own object; an index does not substitute for a stock universe.";

const SOY_RULES: &[&str] = &[
    "E|\"Long from October 20 to April 30\" (Table 4-4, p.130, after Cootner 1967)",
    "E|\"and short from April 30 to September 20\" (Table 4-4)",
    "X|No position from 20 September to 20 October; the first position of a run is taken at the first of these dates inside it",
];
pub const SOY_NOTE: &str = "[Printed calendar rule + 2 counted unstated choices (#339); unverified] Teweles, Jones and Warwick, The Futures Game, Table 4-4 (Cootner 1967): soybeans long 20 October to 30 April, short 30 April to 20 September; printed average 38.7 cents a bushel a year, 1949-1960. Counted choices: (1) Norgate &ZS back-adjusted continuous futures (from November 1977) stand in for the May contract (long) and the September contract (short; November in 1949-50 and 1950-51); (2) each switch is made at the close of the first session on or after the printed date. The printed years are before the data, so the printed figure cannot be checked. Our run to 4 September 2020 is 84 closed trades plus one short still open at the data end, marked at the last close; the 1978-1999 and 2000-2010 sub-period figures also mark an open position at their end.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id: &'static str, name: &'static str, rules: &'static [&'static str], notes: &'static str| StrategyDef { id, name, group: "The Futures Game · Chapter 4 filter and moving-average rules", dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes, claim: None, rules };
    vec![
        d("tfg_alexander_5", "Alexander filter, x = 5 percent (always in)", AL, AL_NOTE),
        d("tfg_alexander_10", "Alexander filter, x = 10 percent (always in)", AL, AL_NOTE),
        d("tfg_alexander_20", "Alexander filter, x = 20 percent (always in)", AL, AL_NOTE),
        d("tfg_alexander_30", "Alexander filter, x = 30 percent (always in)", AL, AL_NOTE),
        d("tfg_cootner_5", "Cootner 40-week moving average, 5 percent band (weekly, flat between)", CO, CO_NOTE),
        d(SOY, "Cootner soybean season: long 20 Oct to 30 Apr, short to 20 Sep", SOY_RULES, SOY_NOTE),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "tfg_alexander_5" => ("acatr_filter", "Filter rule (Chang & Osler)", "x = 5%"),
        "tfg_alexander_10" => ("acatr_filter", "Filter rule (Chang & Osler)", "x = 10%"),
        "tfg_alexander_20" => ("acatr_filter", "Filter rule (Chang & Osler)", "x = 20%"),
        "tfg_alexander_30" => ("acatr_filter", "Filter rule (Chang & Osler)", "x = 30%"),
        "tfg_cootner_soy" => ("tfg_cootner_soy", "Cootner soybean season", "20 Oct / 30 Apr / 20 Sep"),
        "tfg_cootner_5" => ("tfg_cootner", "Cootner 40-week moving average", "5% band"),
        _ => return None,
    })
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let al = |def| Some(vec![p("x", "Filter size x (percent; the book tried 1 to 50, positive for 5 to 30)", def, 1., 50., 1.)]);
    let co = |th| Some(vec![p("weeks", "Moving-average length in weeks (printed: 40)", 40., 5., 100., 1.), p("th", "Band in percent (this card: 5; the 0 percent band is tekm_sma40w)", th, 0., 10., 0.5)]);
    match id { "tfg_alexander_5" => al(5.), "tfg_alexander_10" => al(10.), "tfg_alexander_20" => al(20.), "tfg_alexander_30" => al(30.), "tfg_cootner_5" => co(5.), SOY => Some(vec![]), _ => None }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let schema = params(id)?;
    if from > to || to >= x.c.len() { return None; }
    if id == SOY {
        let season = |i: usize| match &x.r[i].date[5..10] { d if d >= "10-20" || d < "04-30" => 1., d if d < "09-20" => -1., _ => 0. };
        let first = season(from);
        let start = (from..=to).find(|&i| season(i) != first).unwrap_or(to + 1); // no entry in the middle of a season
        return Some(super::acatr::at_close(x, from, to, |i| (i >= start).then(|| season(i))));
    }
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    if id.starts_with("tfg_alexander") {
        let mut q = Params::new();
        q.insert("x".into(), g("x"));
        return super::acatr::run("acatr_filter_1", x, from, to, &q);
    }
    let (n, th) = (g("weeks").round().max(2.) as usize, g("th") / 100.);
    let we: Vec<usize> = super::swsp::week_ends(x).into_iter().filter(|&i| i <= to).collect();
    let mut want: Vec<Option<f64>> = vec![None; x.c.len()];
    let mut pos = 0f64;
    for (k, &i) in we.iter().enumerate() {
        if k + 1 < n { continue; }
        let ma = we[k + 1 - n..=k].iter().map(|&j| x.c[j]).sum::<f64>() / n as f64;
        let px = x.c[i];
        pos = if px > ma * (1. + th) { 1. } else if px < ma * (1. - th) { -1. } else if (pos > 0. && px < ma) || (pos < 0. && px > ma) { 0. } else { pos };
        want[i] = Some(pos);
    }
    Some(super::acatr::at_close(x, from, to, |i| want[i]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn fridays(cl: &[f64]) -> Vec<Row> {
        let d = ["2000-01-07", "2000-01-14", "2000-01-21", "2000-01-28", "2000-02-04", "2000-02-11", "2000-02-18", "2000-02-25", "2000-03-03", "2000-03-10"];
        cl.iter().enumerate().map(|(i, &c)| Row { ticker: "T".into(), date: d[i].into(), open: c, high: c, low: c, close: c, volume: None }).collect()
    }
    #[test]
    fn cootner_three_week_average_by_hand() {
        let r = fridays(&[10., 10., 10., 11., 12., 9., 8., 12., 13.]);
        let x = Ctx::new(&r, &r, &[]);
        let mut p = Params::new();
        p.insert("weeks".into(), 3.);
        p.insert("th".into(), 0.);
        let t = run("tfg_cootner_5", &x, 0, 8, &p).unwrap();
        // 11 > mean(10,10,11): long at bar 3; 9 < mean(11,12,9): reverse to short at bar 5; 12 > mean(9,8,12): reverse to long at bar 7, open at the end
        assert_eq!(t.iter().map(|q| (q.dir, q.legs[0].i, q.exit_i)).collect::<Vec<_>>(), vec![(1., 3, 5), (-1., 5, 7), (1., 7, 8)]);
        assert!(t[2].open);
    }
    #[test]
    fn cootner_threshold_goes_flat_between_the_bands() {
        let r = fridays(&[10., 10., 10., 11., 12., 11.5, 11.9, 8., 9.]);
        let x = Ctx::new(&r, &r, &[]);
        let mut p = Params::new();
        p.insert("weeks".into(), 3.);
        p.insert("th".into(), 5.);
        let t = run("tfg_cootner_5", &x, 0, 8, &p).unwrap();
        // long at 11 (> 10.33*1.05 = 10.85), 12 holds; 11.5 < mean(11,12,11.5) = 11.5? equal, holds; 11.9 holds; 8 < mean(11.5,11.9,8) = 10.47*0.95 = 9.94: close the long and short at 8; 9 vs mean(11.9,8,9) = 9.63: not below 9.15? 9 < 9.15 so the short holds
        assert_eq!(t[0].legs[0].i, 3);
        assert_eq!((t[0].exit_i, t[1].dir, t[1].legs[0].i), (7, -1., 7));
    }
    #[test]
    fn soybean_season_switches_on_the_first_session_on_or_after_each_date() {
        let mut r = fridays(&[1.; 9]);
        for (b, d) in r.iter_mut().zip(["2000-03-01", "2000-05-01", "2000-09-19", "2000-09-21", "2000-10-20", "2001-04-27", "2001-04-30", "2001-09-20", "2001-09-21"]) { b.date = d.into(); }
        let x = Ctx::new(&r, &r, &[]);
        let t = run(SOY, &x, 0, 8, &Params::new()).unwrap();
        assert_eq!(t.iter().map(|q| (q.dir, q.legs[0].i, q.exit_i)).collect::<Vec<_>>(), vec![(-1., 1, 3), (1., 4, 6), (-1., 6, 7)]);
    }
    #[test]
    fn alexander_runs_the_filter() {
        let r = fridays(&[100., 106., 110., 104., 99., 107.]);
        let x = Ctx::new(&r, &r, &[]);
        let t = run("tfg_alexander_5", &x, 0, 5, &Params::new()).unwrap();
        // long at 106 (>= 105), max 110, short at 104 (<= 104.5), min 99, long at 107 on the last bar is not opened
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].exit_i, t[1].dir), (1., 1, 3, -1.));
    }
}

// Alexander cards only: runs on actual indices, ETFs and stocks, US and India (declared application, R4 #340/#364): the book's Alexander test object is stock price averages. Cootner is stock-only (instrument_policy.rs).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| matches!(def.book, "tfg") && crate::books::tfg::alexander(def.id),
    label: "Teweles, Jones and Warwick describe Alexander's study rule (1961, US industrial averages 1897-1959) in a futures textbook without a printed trade list; runs on indices, ETFs and stocks, US and India, are a declared application, not the authors' test.",
    basis: "Teweles, Jones and Warwick, The Futures Game, 3rd ed. (1999), Chapter 4, printed p.118-119 (PDF p.152-153): Alexander's x percent filter rule (always in, x = 1 to 50 percent tried, positive for 5 to 30). Signals and fills on the close. No printed result to compare.",
};
