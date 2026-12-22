//! Justin Mamis, "The Nature of Risk" (Addison-Wesley 1991), "Chart 13" breadth signal (printed p.170; research share copy, OCR text layer, catalogue row D016269).
//! Book id `mamis`. Rule: plot the 10-day and 30-day moving averages of the daily net NYSE advance-decline differential; a buy (sell) signal is given when the 10-day
//! crosses above (below) the 30-day, "with the added rule that both lines must be moving in the same direction when crossing". Lane K2 (22 Dec 2026).
//! Independent reference authors/conv-1123/K2/mamis_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "mamis";
const ID: &str = "mamis_adma";
const NYSE: &[&str] = &["NYSE_ADV_DEC.Advances", "NYSE_ADV_DEC.Declines"];

const NOTE: &str = "[Declared adaptation (R4 #340/#364) + 4 counted unstated choices (R4 #339)] Printed (p.170, Chart 13): the 10-day and the 30-day moving averages of the daily net advance-decline differential (NYSE advances minus declines); a signal is given when the 10-day crosses the 30-day, and both lines must be moving in the same direction when crossing. The book marks a sell on 23 July 1990 and a buy on 18 January 1991 against the Dow Jones Industrial Average and prints no trade list or statistics, so nothing is compared (UNVERIFIED). The remark that the best signals follow a prior extreme near minus 6000 is a quality of the signals, not a condition, and is left out. (1) A sell signal exits to cash (the book gives buy and sell signals and does not say to sell short); (2) 'moving in the same direction' is read as each average above (buy) or below (sell) its own value of the day before, on the crossing day, and a cross without it gives no signal and is not retried; (3) the signal is known at the close, so the fill is at the next day's open (the book names no price); (4) the traded index is chosen by the run (the book charts the DJIA; NYSE breadth drives the signal on any US index). Chart 13 check on NYSE_ADV_DEC (vault data): the sell of 23 July 1990 is reproduced (both averages falling that day; the fill is the next open, 24 July). The buy of 18 January 1991 is the day the 10-day average crosses above the 30-day, but the 30-day was still falling (minus 30.0 to minus 44.8), so the strict reading above gives no signal that day and the next entry is 3 April 1991; the plain cross (same_dir = 0) reproduces it. The book's own breadth data may differ from the vault's. A day without breadth data leaves its average undefined until 30 (10) fresh days exist. Simple averages. No costs. The Indian breadth twin (NSE advances and declines) is not coded.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Mamis NYSE advance-decline differential: 10-day average crosses the 30-day, both moving the same way", group: "Mamis · The Nature of Risk, Chart 13",
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: NYSE, book: BOOK, session: 0,
        rules: &[
            "F|\"the 10-day and 30-day moving averages of the daily net advance-decline differential\" (p.170)",
            "E|buy when the 10-day average crosses above the 30-day, \"with the added rule that both lines must be moving in the same direction when crossing\" (p.170, Chart 13)",
            "X|sell when the 10-day average crosses below the 30-day, both lines falling (p.170, Chart 13)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("mamis", "Mamis breadth cross", "10/30-day average of NYSE net advances")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![
        ParamDef { key: "fast", label: "Fast average in days (printed 10)", def: 10., min: 2., max: 60., step: 1. },
        ParamDef { key: "slow", label: "Slow average in days (printed 30)", def: 30., min: 5., max: 120., step: 1. },
        ParamDef { key: "same_dir", label: "Both averages must move the same way on the crossing day (1 = printed rule, 0 = plain cross)", def: 1., min: 0., max: 1., step: 1. }])
}

/// Simple average of `v` over n days; NaN until n finite values exist.
fn sma(v: &[f64], n: usize) -> Vec<f64> {
    (0..v.len()).map(|i| if i + 1 < n { f64::NAN } else { v[i + 1 - n..=i].iter().sum::<f64>() / n as f64 }).collect()
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let (Some(a), Some(d)) = (x.series(NYSE[0]), x.series(NYSE[1])) else { return Some(vec![]) };
    let n = p.get("fast").copied().unwrap_or(10.).round().max(1.) as usize;
    let m = p.get("slow").copied().unwrap_or(30.).round().max(1.) as usize;
    let sd = p.get("same_dir").copied().unwrap_or(1.) >= 0.5;
    let diff: Vec<f64> = (0..x.r.len()).map(|i| a[i] - d[i]).collect();
    let (f, s) = (sma(&diff, n), sma(&diff, m));
    let mut out: Vec<Trade> = Vec::new();
    let mut cur: Option<Trade> = None;
    for t in 1..to { // the signal at t fills at the open of t+1, so t+1 <= to
        let (g, g0) = (f[t] - s[t], f[t - 1] - s[t - 1]);
        if !(g.is_finite() && g0.is_finite() && f[t - 1].is_finite() && s[t - 1].is_finite()) { continue; }
        let (up, dn) = (g0 <= 0. && g > 0. && (!sd || f[t] > f[t - 1] && s[t] > s[t - 1]), g0 >= 0. && g < 0. && (!sd || f[t] < f[t - 1] && s[t] < s[t - 1]));
        let fill = x.o[t + 1];
        if up && cur.is_none() && t + 1 >= from && fill.is_finite() {
            cur = Some(Trade { dir: 1., legs: vec![Leg { i: t + 1, px: fill, w: 1.0 }], exit_i: t + 1, exit_px: fill, reason: String::new(), entry_kind: "open", signal_i: t, open: false, exits: vec![] });
        } else if dn && fill.is_finite() {
            if let Some(mut tr) = cur.take() { tr.exit_i = t + 1; tr.exit_px = fill; tr.signal_i = t; tr.reason = "10-day average crossed below the 30-day, both falling".into(); out.push(tr); }
        }
    }
    if let Some(mut tr) = cur { tr.exit_i = to; tr.exit_px = x.c[to]; tr.signal_i = to; tr.reason = "open".into(); tr.open = true; out.push(tr); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mamis_runs_without_breadth() {
        let r = super::super::sctraub::tests::bars(300);
        let x = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
    }
    #[test]
    fn sma_needs_full_window() {
        let s = sma(&[1., 2., 3., f64::NAN, 5.], 2);
        assert!(s[0].is_nan() && s[1] == 1.5 && s[2] == 2.5 && s[3].is_nan() && s[4].is_nan());
    }
    /// `MAMIS_DUMP=out.tsv MAMIS_DATA=<data dir> cargo test --release mamis_dump -- --ignored`: SPX (us_data.csv) with NYSE_ADV_DEC, params from MAMIS_FAST / MAMIS_SLOW.
    #[test]
    #[ignore]
    fn mamis_dump() {
        let (Ok(out), Ok(dir)) = (std::env::var("MAMIS_DUMP"), std::env::var("MAMIS_DATA")) else { return };
        let num = |s: &str| s.replace(',', "").parse::<f64>().unwrap_or(f64::NAN);
        let rows: Vec<crate::Row> = std::fs::read_to_string(format!("{dir}/us_data.csv")).unwrap().lines().skip(1).filter_map(|l| {
            let f: Vec<&str> = l.split(',').collect();
            if f[0] != "SPX" { return None; }
            let (dd, mm, yy) = { let d: Vec<&str> = f[1].split('-').collect(); (d[0], d[1], d[2]) };
            Some(crate::Row { ticker: "SPX".into(), date: format!("{yy}-{mm}-{dd}"), open: num(f[2]), high: num(f[3]), low: num(f[4]), close: num(f[5]), volume: None })
        }).collect();
        let ab: std::collections::BTreeMap<String, (f64, f64)> = std::fs::read_to_string(format!("{dir}/extra_data/us/NYSE_ADV_DEC.csv")).unwrap().lines().skip(1).filter_map(|l| { let f: Vec<&str> = l.split(',').collect(); Some((f[0].to_string(), (f[1].parse().ok()?, f[2].parse().ok()?))) }).collect();
        let mut x = Ctx::new(&rows, &rows, &[]);
        x.extra.insert(NYSE[0].into(), rows.iter().map(|r| ab.get(&r.date).map_or(f64::NAN, |v| v.0)).collect());
        x.extra.insert(NYSE[1].into(), rows.iter().map(|r| ab.get(&r.date).map_or(f64::NAN, |v| v.1)).collect());
        let mut p = Params::new();
        for (k, e) in [("fast", "MAMIS_FAST"), ("slow", "MAMIS_SLOW"), ("same_dir", "MAMIS_SD")] { if let Ok(v) = std::env::var(e) { p.insert(k.into(), v.parse().unwrap()); } }
        let t = run(ID, &x, 0, rows.len() - 1, &p).unwrap();
        let mut o = String::new();
        for z in &t { o += &format!("{}\t{}\t{}\t{}\t{}\n", rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.open); }
        std::fs::write(out, o).unwrap();
    }
}
