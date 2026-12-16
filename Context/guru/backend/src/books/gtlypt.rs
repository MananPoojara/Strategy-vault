//! Ed Gately, "Forecasting Profits Using Price & Time" (Wiley Trader's Exchange 1998), Ch.5 "The Monday Phenomenon", book p.86.
//! Book id `gtlypt`. One rule: on each of the two Mondays before monthly options expiration (third Friday) buy at the open and sell
//! at the same day's close, no stop. Lane K1 (16 Dec 2026). Independent check authors/titles-1030/K1w/k1_gately_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;
use super::lwlts::dow;

pub const REVIEWED: &[&str] = &["gtlypt_monday_exp"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings] (1) 'The two Mondays before options expiration' = the Monday of expiration week (4 days before the third Friday) and the Monday one week earlier (11 days before). (2) A Monday that is not a trading day is skipped (no substitute day). (3) Run on the instrument's own daily open and close; no commission, slippage or contract roll is added. The book gives the 62% up-Monday figure for these days and 50% for the first two weeks after expiration (Ted Gately's study); it prints no trade results for the rule.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "gtlypt_monday_exp", name: "Monday phenomenon: buy the open and sell the close on the two Mondays before monthly options expiration", group: "Gately Forecasting Profits Using Price & Time, Ch.5",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "gtlypt", rules: &[
            "F|\"Options expiration, which occurs every third Friday of the month\" (p.86)",
            "E|\"on the two Mondays before options expiration to buy an S&P futures contract on the open\" (p.86)",
            "X|\"and sell it on the close. Krutsinger suggests doing it without a stop\" (p.86)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "gtlypt_monday_exp").then_some(("gtlypt_monday_exp", "Gately Monday before options expiration", "buy open, sell close"))
}
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }

/// Third Friday (day of month) of the month of YYYY-MM-DD.
fn third_friday(d: &str) -> i64 { let first = dow(&format!("{}-01", &d[..7])) as i64; 1 + (5 - first + 7) % 7 + 14 }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from > to || to >= x.r.len() { return None; }
    let mut out = vec![];
    for i in from..=to {
        let d = &x.r[i].date;
        if dow(d) != 1 { continue; }
        let day: i64 = d[8..10].parse().ok()?;
        let fri = third_friday(d);
        if day != fri - 4 && day != fri - 11 { continue; }
        out.push(mk(1., i, x.o[i], "open", i, x.c[i], "sold at the close", false, i));
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn row(date: &str, o: f64, c: f64) -> Row { Row { ticker: "T".into(), date: date.into(), open: o, high: o.max(c) + 1., low: o.min(c) - 1., close: c, volume: None } }
    #[test]
    fn mondays_before_third_friday() {
        // March 2024: third Friday = 15th -> Mondays 4th (11 days before) and 11th (4 days before); 18th and 25th are not
        let r: Vec<Row> = ["2024-03-04", "2024-03-11", "2024-03-18", "2024-03-25"].iter().enumerate().map(|(i, d)| row(d, 100. + i as f64, 101. + i as f64)).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("gtlypt_monday_exp", &x, 0, 3, &Params::new()).unwrap();
        assert_eq!(t.iter().map(|t| t.legs[0].i).collect::<Vec<_>>(), vec![0, 1]);
        assert_eq!((t[0].legs[0].px, t[0].exit_px), (100., 101.));
    }
    #[test]
    fn matches_independent_reference() {
        let txt = include_str!("../../testdata/gtlypt_ref.txt");
        let (mut r, mut want) = (vec![], vec![]);
        for l in txt.lines() {
            let f: Vec<&str> = l.split('\t').collect();
            if f[0] == "B" { let v: Vec<f64> = f[2..].iter().map(|s| s.parse().unwrap()).collect(); r.push(Row { ticker: "T".into(), date: f[1].into(), open: v[0], high: v[1], low: v[2], close: v[3], volume: None }); }
            else { want.push((f[2].parse::<usize>().unwrap(), f[3].parse::<f64>().unwrap(), f[5].parse::<f64>().unwrap())); }
        }
        let x = Ctx::new(&r, &r, &[]);
        let t = run("gtlypt_monday_exp", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), want.len());
        assert!(want.len() > 40);
        for (a, w) in t.iter().zip(&want) { assert_eq!(a.legs[0].i, w.0); assert!((a.legs[0].px - w.1).abs() < 1e-9 && (a.exit_px - w.2).abs() < 1e-9); }
    }
}

// Instrument admission: Gately (lane K1, 16 Dec 2026). A declared application on S&P futures proxies: actual US indices and ETFs.
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "gtlypt" && crate::books::gtlypt::reviewed(def.id),
    label: "A calendar day trade the book states for S&P 500 futures with no printed results; actual US indices and ETFs are a declared application (the third-Friday US options calendar; no stocks, no NSE instruments).",
    basis: "Ed Gately, Forecasting Profits Using Price & Time, Ch.5 The Monday Phenomenon, book p.86",
};
