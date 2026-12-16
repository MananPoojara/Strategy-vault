//! Stephen Eckett, 'The UK Stock Market Almanac' (Harriman House; the 2014 and 2016 editions carry the same rules, catalogue ids D013817 and D041119):
//! the Six-Month Strategy (2016 pp.159-163, 2014 s34), its MACD(24,52,18) exit variant (2016 pp.193-196), 'Tuesday reverses Monday' (2016 p.74, 2014 s41/s43) and the
//! day-of-week switching strategy (2016 pp.126-128, 2014 s59). Book id `ukalm`. Lane K4 (catalogue-1214; lead audit 16 Dec 2026 found the rules). The sector, portfolio, political and
//! switching strategies need constituent or sector data and are not coded. Independent reference authors/catalog-1214/k4/ukalm_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "ukalm";
const SIX: &str = "ukalm_six_month";
const SIXM: &str = "ukalm_six_macd";
const TUE: &str = "ukalm_tue_reverses_mon";
const DOW: &str = "ukalm_day_of_week";

/// Index-only (#364): the rules are the almanac's index rules for the FTSE All-Share / FTSE 100.
pub fn index_only() -> &'static str { "Stephen Eckett, The UK Stock Market Almanac: calendar and MACD rules for the FTSE All-Share and FTSE 100 indices (the index is not held); run on actual indices only (SPX, NDX, DJI and the NSE indices) as a declared adaptation (R4 #340); UNVERIFIED" }

const NOTE_SIX: &str = "[3 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The almanac prints (2016 pp.159-163, 193): 'investing in the stock market during the period 1 November-30 April, and then selling up and putting the cash in a deposit account or buying sterling T-bills for the other six months'; 'The system enters the market at close on 31 October'. Result printed (p.163): GBP 100 in 1994 grew to GBP 617 by 2015 against GBP 459 for the FTSE 100 Total Return index, with the deposit interest and dividends, not compared. Unstated: (1) the buy is the close of the last trading day of October and the sale the close of the last trading day of April; (2) out of the market is cash with no interest; (3) price return, no costs. Adaptation: the FTSE index is not held, the rule runs on actual indices (R4 #340).";
const NOTE_SIXM: &str = "[3 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The almanac prints (2016 p.193): 'The system enters the market at close on 31 October. The system exits the market on the first MACD sell signal after 1 April. The parameters of the MACD indicator were increased from the usual default values to 24, 52, 18.' FTSE All-Share from 30 Oct 1999, start 1000: market 1295, Six-Month 1784, MACD variant 1975 (p.196), with the deposit interest, not compared. Unstated: (1) a sell signal is the MACD line crossing below its signal line (an EMA of 18 days of the MACD, each average seeded with the simple average of its first values), on a day from 1 April to 31 October; if none occurs the position is carried into the next year; (2) the buy is the close of the last trading day of October and the sale the close of the signal day; (3) out of the market is cash with no interest, price return, no costs. Adaptation: runs on actual indices (R4 #340).";
const NOTE_TUE: &str = "[3 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The almanac prints (2016 p.74, Portfolio 2 and 3): 'if the market is down on Monday this portfolio goes long the market at the end of Monday and closes the position at the end of Tuesday'; Portfolio 3 'goes short the market on Tuesday if Monday was up'. FTSE 100 from 2000, base 100 to mid-2015: Portfolio 2 155, Portfolio 3 198, the index 101, not compared. Unstated: (1) Monday up or down is Monday's close against the previous trading day's close, a flat day does nothing; (2) the position is taken at Monday's close and closed at the close of the next trading day, which must be a Tuesday (a Tuesday holiday cancels the trade); (3) the default is Portfolio 3 (long after a down Monday, short after an up Monday), parameter short = 0 gives Portfolio 2; no costs. Adaptation: runs on actual indices (R4 #340).";
const NOTE_DOW: &str = "[3 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The almanac prints (2016 pp.126-128): short the FTSE 100 from Friday close through Monday, long on Tuesday, short on Wednesday, long on Thursday and on Friday, with a 1-point spread cost per transaction; 2012 to mid-2015 +54 percent against +20 percent for the index, not compared. Unstated: (1) each day is a separate position from the previous trading day's close to that day's close, short on a Monday and a Wednesday, long on the other days (so the Friday-close-to-Monday-close position is the Monday trade); (2) the day is the weekday of the bar; (3) no spread or costs (the 1-point cost is a FTSE 100 amount and is not carried over). Adaptation: runs on actual indices (R4 #340).";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, dir, rules, notes| StrategyDef { id, name, group: "Eckett · UK Stock Market Almanac", session: 0, dir, status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None };
    vec![
        d(SIX, "Six-Month Strategy: in the index from the end of October to the end of April", "Long", &[
            "E|\"investing in the stock market during the period 1 November-30 April\"; \"The system enters the market at close on 31 October\" (2016 pp.159, 193)",
            "X|selling up at the end of April and holding cash for the other six months (2016 p.159)"], NOTE_SIX),
        d(SIXM, "Six-Month Strategy with the MACD(24,52,18) exit: buy at the October close, sell on the first MACD sell signal after 1 April", "Long", &[
            "E|\"The system enters the market at close on 31 October\" (2016 p.193)",
            "X|\"The system exits the market on the first MACD sell signal after 1 April\"; MACD parameters 24, 52, 18 (2016 p.193)"], NOTE_SIXM),
        d(TUE, "Tuesday reverses Monday: long Monday's close to Tuesday's close after a down Monday, short after an up Monday", "Long/Short", &[
            "E|\"if the market is down on Monday this portfolio goes long the market at the end of Monday\"; Portfolio 3 \"goes short the market on Tuesday if Monday was up\" (2016 p.74)",
            "X|\"closes the position at the end of Tuesday\" (2016 p.74)"], NOTE_TUE),
        d(DOW, "Day-of-week switching: short Monday and Wednesday, long Tuesday, Thursday and Friday", "Long/Short", &[
            "E|short from Friday close through Monday, long on Tuesday, short on Wednesday, long on Thursday and Friday (2016 pp.126-128)",
            "X|each day's position is closed at that day's close and the next day's position opened (2016 pp.126-128)"], NOTE_DOW),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id { SIX | SIXM => Some(("ukalm_six_month", "Six-Month Strategy", "calendar seasonal")), TUE | DOW => Some(("ukalm_day_of_week", "Day-of-week rules", "calendar day of week")), _ => None }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != TUE { return None; }
    Some(vec![ParamDef { key: "short", label: "Short after an up Monday (1 = Portfolio 3, 0 = long only, Portfolio 2)", def: 1., min: 0., max: 1., step: 1. }])
}

fn ymd(d: &str) -> (i64, i64, i64) { (d[0..4].parse().unwrap_or(0), d[5..7].parse().unwrap_or(0), d[8..10].parse().unwrap_or(0)) }
/// 0 = Sunday .. 6 = Saturday.
fn weekday(d: &str) -> i64 {
    let (y, m, dd) = ymd(d);
    let (y2, m2) = if m <= 2 { (y - 1, m + 12) } else { (y, m) };
    let days = 365 * y2 + y2 / 4 - y2 / 100 + y2 / 400 + (153 * (m2 - 3) + 2) / 5 + dd;
    (days + 2).rem_euclid(7)
}
fn mk(dir: f64, e: usize, ep: f64, t: usize, xp: f64, why: &str, open: bool) -> Trade {
    Trade { dir, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: t, exit_px: xp, reason: why.into(), entry_kind: "close", signal_i: e, open, exits: vec![] }
}
fn ema(c: &[f64], n: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; c.len()];
    if c.len() < n { return out; }
    let mut e = c[..n].iter().sum::<f64>() / n as f64;
    out[n - 1] = Some(e);
    for t in n..c.len() { e += 2. / (n as f64 + 1.) * (c[t] - e); out[t] = Some(e); }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if ![SIX, SIXM, TUE, DOW].contains(&id) { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    let (r, c) = (&x.r, &x.c);
    if !c[from..=to].iter().all(|v| v.is_finite()) { return Some(Vec::new()); }
    let month = |i: usize| ymd(&r[i].date).1;
    // the last trading day of a month: the next bar is in another month (the run's last bar is not one unless it is the data's last)
    let last_of = |i: usize, m: i64| month(i) == m && i + 1 < r.len() && month(i + 1) != m;
    let mut out = Vec::new();
    match id {
        SIX => {
            let mut pos: Option<(usize, f64)> = None;
            for t in from..=to {
                if let Some((e, ep)) = pos { if last_of(t, 4) { out.push(mk(1., e, ep, t, c[t], "end of April", false)); pos = None; } }
                if pos.is_none() && last_of(t, 10) && t < to { pos = Some((t, c[t])); }
            }
            if let Some((e, ep)) = pos { out.push(mk(1., e, ep, to, c[to], "open", true)); }
        }
        SIXM => {
            let all: Vec<f64> = c.iter().map(|v| if v.is_finite() { *v } else { 0. }).collect();
            let (e24, e52) = (ema(&all, 24), ema(&all, 52));
            let macd: Vec<Option<f64>> = (0..all.len()).map(|i| e24[i].zip(e52[i]).map(|(a, b)| a - b)).collect();
            let first = macd.iter().position(|v| v.is_some()).unwrap_or(all.len());
            let mut sig: Vec<Option<f64>> = vec![None; all.len()];
            if first + 18 <= all.len() {
                let mv: Vec<f64> = macd[first..].iter().map(|v| v.unwrap()).collect();
                for (k, v) in ema(&mv, 18).into_iter().enumerate() { sig[first + k] = v; }
            }
            let mut pos: Option<(usize, f64)> = None;
            for t in from..=to {
                if let Some((e, ep)) = pos {
                    let m = month(t);
                    if (4..=10).contains(&m) && t > 0 {
                        if let (Some(a), Some(b), Some(pa), Some(pb)) = (macd[t], sig[t], macd[t - 1], sig[t - 1]) {
                            if pa >= pb && a < b { out.push(mk(1., e, ep, t, c[t], "MACD sell signal", false)); pos = None; }
                        }
                    }
                }
                if pos.is_none() && last_of(t, 10) && t < to { pos = Some((t, c[t])); }
            }
            if let Some((e, ep)) = pos { out.push(mk(1., e, ep, to, c[to], "open", true)); }
        }
        TUE => {
            let short = p.get("short").copied().unwrap_or(1.) >= 0.5;
            for t in from.max(1)..to {
                if weekday(&r[t].date) != 1 || weekday(&r[t + 1].date) != 2 { continue; }
                if c[t] < c[t - 1] { out.push(mk(1., t, c[t], t + 1, c[t + 1], "Tuesday close", false)); }
                else if c[t] > c[t - 1] && short { out.push(mk(-1., t, c[t], t + 1, c[t + 1], "Tuesday close", false)); }
            }
        }
        _ => {
            for t in from.max(1)..=to {
                let dir = match weekday(&r[t].date) { 1 | 3 => -1., 2 | 4 | 5 => 1., _ => continue };
                out.push(mk(dir, t - 1, c[t - 1], t, c[t], "close", false));
            }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    fn ctx_run(id: &str, v: &[(&str, f64)], p: &Params) -> Vec<Trade> {
        let r: Vec<crate::Row> = v.iter().map(|(d, c)| crate::Row { ticker: "T".into(), date: d.to_string(), open: *c, high: *c, low: *c, close: *c, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        run(id, &x, 0, r.len() - 1, p).unwrap()
    }
    #[test]
    fn weekday_is_right() { assert_eq!(weekday("2020-01-06"), 1); assert_eq!(weekday("2020-01-07"), 2); assert_eq!(weekday("2024-02-29"), 4); assert_eq!(weekday("2000-01-01"), 6); }
    #[test]
    fn six_month_buys_the_last_october_close_and_sells_the_last_april_close() {
        let v = [("2019-10-30", 100.), ("2019-10-31", 101.), ("2019-11-01", 102.), ("2020-04-29", 110.), ("2020-04-30", 111.), ("2020-05-01", 105.), ("2020-10-30", 106.), ("2020-10-31", 107.), ("2020-11-02", 108.)];
        let t = ctx_run(SIX, &v, &BTreeMap::new());
        assert_eq!(t.len(), 2);
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px, t[0].open), (1, 101., 4, 111., false));
        assert_eq!((t[1].legs[0].i, t[1].open), (7, true)); // bought at the 2020 October close, still held at the last bar
    }
    #[test]
    fn tuesday_reverses_monday() {
        // 2020-01-03 Fri 100, Mon 06 99 (down) -> long, Tue 07 101; Fri 10 102, Mon 13 103 (up) -> short, Tue 14 100
        let v = [("2020-01-03", 100.), ("2020-01-06", 99.), ("2020-01-07", 101.), ("2020-01-10", 102.), ("2020-01-13", 103.), ("2020-01-14", 100.)];
        let t = ctx_run(TUE, &v, &BTreeMap::new());
        assert_eq!(t.len(), 2);
        assert_eq!((t[0].dir, t[0].legs[0].px, t[0].exit_px, t[1].dir, t[1].legs[0].px, t[1].exit_px), (1., 99., 101., -1., 103., 100.));
        let mut p = BTreeMap::new(); p.insert("short".to_string(), 0.);
        assert_eq!(ctx_run(TUE, &v, &p).len(), 1);
    }
    #[test]
    fn day_of_week_is_short_monday_and_wednesday() {
        let v = [("2020-01-03", 100.), ("2020-01-06", 99.), ("2020-01-07", 101.), ("2020-01-08", 100.)];
        let t = ctx_run(DOW, &v, &BTreeMap::new());
        assert_eq!(t.iter().map(|x| x.dir).collect::<Vec<_>>(), vec![-1., 1., -1.]);
    }
    /// Dumps one card's trades on one ticker of us_data.csv (UKALM_CSV, UKALM_T, UKALM_ID, UKALM_DUMP) for authors/catalog-1214/k4/ukalm_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(csv), Ok(tk), Ok(out), Ok(id)) = (std::env::var("UKALM_CSV"), std::env::var("UKALM_T"), std::env::var("UKALM_DUMP"), std::env::var("UKALM_ID")) else { return };
        let mut r: Vec<crate::Row> = Vec::new();
        for l in std::fs::read_to_string(csv).unwrap().lines().skip(1) {
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != tk { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            r.push(crate::Row { ticker: tk.clone(), date: format!("{}-{}-{}", d[2], d[1], d[0]), open: c[2].parse().unwrap(), high: c[3].parse().unwrap(), low: c[4].parse().unwrap(), close: c[5].parse().unwrap(), volume: None });
        }
        r.sort_by(|a, b| a.date.cmp(&b.date));
        let x = Ctx::new(&r, &r, &[]);
        let t = run(&id, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap();
        let mut s = String::new();
        for tr in &t { s += &format!("{}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.reason, tr.legs[0].px, tr.exit_px, tr.open); }
        std::fs::write(out, s).unwrap();
    }
}
