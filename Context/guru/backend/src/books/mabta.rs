//! Mashood Ahmad and Syed Babar Ali, 'Technical Analysis in the Stock Markets of Pakistan: A Case of Commercial Banks' (MPRA Paper 64521, June 2008), the MACD(12,26) / 9-day SMA signal
//! crossover (pdf pp.27-29, 43) and the dual moving average 10 / 50 with the price cross (pdf pp.26-27, 43). Book id `mabta`. Lane K4 (catalogue-1214, D025652; lead audit 16 Dec 2026 found
//! the rules). RSI, MFI, Bollinger and support / resistance were set by eye and are not coded. Independent reference authors/catalog-1214/k4/mabta_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "mabta";
const MACD: &str = "mabta_macd";
const DUAL: &str = "mabta_sma1050";
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "The paper tests ten Karachi Stock Exchange bank stocks in 2007-08; the Karachi prices are not held, so the same daily rules run on daily bars of actual stocks, ETFs and indices (US and NSE), one per run (R4 #340).",
    basis: "Ahmad and Ali, Technical Analysis in the Stock Markets of Pakistan pdf pp.26-29, 43; independent check authors/catalog-1214/k4/mabta_ref.py.",
};

const NOTE: &str = "[4 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The paper prints (pdf pp.26-29, 43): 'MACD = EMA(CLOSE, 12) - EMA(CLOSE, 26) / SIGNAL = SMA(MACD, 9)'; 'when Signal Line intersects MACD line from down it means buy the stock ... from up it means sell'; the dual average rule: with the 10-day average below the 50-day average, a price that crosses the 10-day average from below is a buy, with the 10-day above the 50-day, a price crossing it from above is a sell; long only, one stock at a time, 'compulsory sale on 31-March' at the end of the test (assumption 6, p.43). The paper reports dated trades and annualised returns for ten Karachi bank stocks (e.g. MCB 12.4 percent in a month, p.46). The paper is not consistent about the signal line: the text says 'A 9 day exponential moving average called the signal line' (pdf p.26) while the printed formula and worked example say 'SIGNAL = SMA(MACD, 9)' / 'Signal = MA of 9 Days MACD' (pdf pp.28-29); the card follows the printed formula, a 9-day simple average (unstated choice 2), not the sentence. Unstated: (1) the fill is the close of the signal day (the paper's tables give a day's price per trade); (2) the EMAs start from the simple average of the first n closes (p.27) and the signal line is a 9-day simple average of the MACD; (3) a cross is a change of sign, the previous bar at or on the other side (touching counts as before); (4) the test-end sale is the run's last bar, shown as an open trade. No costs coded. Adaptation: the Karachi stocks are not held; the rules run on daily bars of stocks, ETFs and indices, one per run.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, rules| StrategyDef { id, name, group: "Ahmad & Ali · KSE commercial banks", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes: NOTE, claim: None };
    vec![
        d(MACD, "MACD(12,26) crossing its 9-day SMA signal: buy on the cross up, sell on the cross down", &[
            "F|\"MACD = EMA(CLOSE, 12)-EMA(CLOSE, 26) / SIGNAL = SMA(MACD, 9)\" (pdf p.28)",
            "E|\"when Signal Line intersects MACD line from down it means buy the stock\" (pdf p.29); long only",
            "X|sell when the signal line intersects the MACD line from up (pdf p.29); compulsory sale at the end of the test (p.43)"]),
        d(DUAL, "Dual moving average 10 / 50 with the price cross: buy below / sell above the 10-day average", &[
            "E|10-day average below the 50-day average and the price intersects the 10-day average from down = buy (pdf p.27)",
            "X|10-day average above the 50-day average and the price intersects the 10-day average from top = sell (pdf p.27); compulsory sale at the end of the test (p.43)"]),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { match id { MACD => Some(("mabta_macd", "MACD / SMA signal crossover", "12 / 26 / 9")), DUAL => Some(("mabta_sma1050", "Dual moving average with price cross", "10 / 50")), _ => None } }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        MACD => Some(vec![p("fast", "Fast EMA days (printed 12)", 12., 2., 50., 1.), p("slow", "Slow EMA days (printed 26)", 26., 3., 100., 1.), p("sig", "Signal SMA days (printed 9)", 9., 2., 30., 1.)]),
        DUAL => Some(vec![p("fast", "Short average days (printed 10)", 10., 2., 50., 1.), p("slow", "Long average days (printed 50)", 50., 5., 200., 1.)]),
        _ => None,
    }
}
fn ema(c: &[f64], n: usize) -> Vec<f64> {
    let mut out = vec![f64::NAN; c.len()];
    if c.len() < n { return out; }
    let k = 2. / (n as f64 + 1.);
    let mut e = c[..n].iter().sum::<f64>() / n as f64;
    out[n - 1] = e;
    for t in n..c.len() { e = c[t] * k + e * (1. - k); out[t] = e; }
    out
}
fn sma(c: &[f64], n: usize, t: usize) -> f64 { if t + 1 < n { f64::NAN } else { c[t + 1 - n..=t].iter().sum::<f64>() / n as f64 } }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != MACD && id != DUAL { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    let g = |k: &str, d: f64| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d);
    let c = &x.c;
    let (a, b) = if id == MACD { (g("fast", 12.).round().max(2.) as usize, g("slow", 26.).round().max(3.) as usize) } else { (g("fast", 10.).round().max(2.) as usize, g("slow", 50.).round().max(3.) as usize) };
    let sg = g("sig", 9.).round().max(2.) as usize;
    let macd: Vec<f64> = if id == MACD { let (e1, e2) = (ema(c, a), ema(c, b)); (0..c.len()).map(|t| e1[t] - e2[t]).collect() } else { Vec::new() };
    let sigl: Vec<f64> = if id == MACD { (0..c.len()).map(|t| if t + 1 >= sg && macd[t + 1 - sg..=t].iter().all(|v| v.is_finite()) { macd[t + 1 - sg..=t].iter().sum::<f64>() / sg as f64 } else { f64::NAN }).collect() } else { Vec::new() };
    let mut out = Vec::new();
    let mut pos: Option<(usize, f64)> = None;
    for t in from.max(b + sg).max(1)..=to {
        if !c[t].is_finite() || !c[t - 1].is_finite() { continue; }
        let (up, dn) = if id == MACD {
            if !(macd[t].is_finite() && sigl[t].is_finite() && macd[t - 1].is_finite() && sigl[t - 1].is_finite()) { continue; }
            (macd[t - 1] <= sigl[t - 1] && macd[t] > sigl[t], macd[t - 1] >= sigl[t - 1] && macd[t] < sigl[t])
        } else {
            let (fa, fb, pa, pb) = (sma(c, a, t), sma(c, b, t), sma(c, a, t - 1), sma(c, b, t - 1));
            if !(fa.is_finite() && fb.is_finite() && pa.is_finite() && pb.is_finite()) { continue; }
            (fa < fb - 1e-9 && c[t - 1] <= pa + 1e-9 && c[t] > fa + 1e-9, fa > fb + 1e-9 && c[t - 1] >= pa - 1e-9 && c[t] < fa - 1e-9) // ties to rounding are not crossings
        };
        match pos {
            None if up && t < to => pos = Some((t, c[t])),
            Some((e, ep)) if dn => {
                out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: t, exit_px: c[t], reason: "sell cross".into(), entry_kind: "close", signal_i: e, open: false, exits: vec![] });
                pos = None;
            }
            _ => {}
        }
    }
    if let Some((e, ep)) = pos { out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: to, exit_px: c[to], reason: "end of test".into(), entry_kind: "close", signal_i: e, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    fn run_c(id: &str, v: &[f64]) -> Vec<Trade> {
        let r: Vec<crate::Row> = v.iter().enumerate().map(|(i, &c)| crate::Row { ticker: "T".into(), date: format!("2020-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: c, high: c, low: c, close: c, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        run(id, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap()
    }
    #[test]
    fn macd_buys_on_the_cross_up_and_sells_on_the_cross_down() {
        let mut v: Vec<f64> = (0..60).map(|i| 100. - i as f64 * 0.5).collect();
        v.extend((0..25).map(|i| 70. + i as f64 * 1.5));
        v.extend((0..25).map(|i| 107. - i as f64 * 1.5));
        let t = run_c(MACD, &v);
        assert!(!t.is_empty() && t[0].legs[0].i > 60 && t[0].dir == 1.);
        assert!(t[0].exit_i > t[0].legs[0].i && (t[0].reason == "sell cross" || t[0].open));
    }
    #[test]
    fn dual_average_buys_when_the_price_crosses_up_through_the_ten_day_average_under_the_fifty() {
        let mut v: Vec<f64> = (0..70).map(|i| 100. - i as f64 * 0.4).collect(); // 10-day under 50-day, price under both
        v.push(80.); // price jumps over the 10-day average (about 73)
        v.push(82.);
        let t = run_c(DUAL, &v);
        assert_eq!(t.len(), 1);
        assert_eq!(t[0].legs[0].i, 70);
        assert!(t[0].open);
    }
    /// Dumps the card's trades on one ticker of us_data.csv (MABTA_CSV, MABTA_T, MABTA_DUMP) for authors/catalog-1214/k4/mabta_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(csv), Ok(tk), Ok(out)) = (std::env::var("MABTA_CSV"), std::env::var("MABTA_T"), std::env::var("MABTA_DUMP")) else { return };
        let mut r: Vec<crate::Row> = Vec::new();
        for l in std::fs::read_to_string(csv).unwrap().lines().skip(1) {
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != tk { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            r.push(crate::Row { ticker: tk.clone(), date: format!("{}-{}-{}", d[2], d[1], d[0]), open: c[2].parse().unwrap(), high: c[3].parse().unwrap(), low: c[4].parse().unwrap(), close: c[5].parse().unwrap(), volume: None });
        }
        r.sort_by(|a, b| a.date.cmp(&b.date));
        let x = Ctx::new(&r, &r, &[]);
        let t = run(&std::env::var("MABTA_ID").unwrap_or("mabta_macd".into()), &x, 0, r.len() - 1, &BTreeMap::new()).unwrap();
        let mut s = String::new();
        for tr in &t { s += &format!("{}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.reason, tr.legs[0].px, tr.exit_px, tr.open); }
        std::fs::write(out, s).unwrap();
    }
}
