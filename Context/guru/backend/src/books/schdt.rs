//! Jack Schannep, "Dow Theory for the 21st Century: Technical Indicators for Improving Your Investment Results" (Wiley 2008), the "official" bull and bear market
//! definitions used as buy and sell signals: pp.70, 78, 102-103, 188, 197-198 (Tables 14.1-14.2); catalogue book D001169, audit report
//! authors/catalog-1214/audit-reads/reports/D001169.md. Book id `schdt`. Lane K2 (catalogue 1214, 16 Dec 2026). Independent check authors/catalog-1214/K2w/schdt_ref.py.
//! Runs on the S&P 500 index (SPX) calendar and reads the Dow Jones Industrial Average (DJI) rows from the engine's own price file (`rotation::PRELOADED`).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;
use std::collections::BTreeMap;

pub const REVIEWED: &[&str] = &["schdt_official", "schdt_jan_feb"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings; 4 card-specific unstated choices, numbered one per item] (1) The rule uses closing prices (the book applies Rhea's 'use of the day's closing prices is a hard-and-fast rule', p.54, to the Dow signals). (2) The reference low is the lowest close of each index since the last sell signal, the reference high the highest close since the last buy signal; the series starts in the bear state (flat) with the first common bar as the first low. (3) The signal needs both indices over the threshold on the same close (not on different days), and is filled at that close ('at the close on that day', p.118). (4) The market is the S&P 500 index (SPX) calendar with the Dow (DJI) read from the same price file; the book buys SPY or DIA (p.186, p.194), which the card does not trade. Cash earns nothing while out (the book's money-market rate is not modelled; labelled, not counted: an engine convention, R4 #479). Long or cash. The book's other signals (Dow Theory buy and sell, the Schannep Timing Indicator, the capitulation indicator) are not coded. Book result: buy to sell 12.8 percent average annual gain, 16.7 percent in the year after a buy signal (Table 14.1, p.197, from 1946). A bull market already under way when the window opens is not entered late: on SPX, window from 2014, the first trade is entered on 4 March 2019.";

const JAN_FEB_NOTE: &str = "[Declared readings; 2 unstated choices] The book states a record, not an order. (1) The record is traded as printed: signal on the last close of February (filled at the next open), sell at the last close of December; flat in all other years. (2) A month closes up when its last close is above the last close of the month before. Needs the December close of the year before, so the first year of the data gives no trade. S&P 500 index (SPX). Book record: the year ended above the February month-end 22 of 23 times (p.153).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "schdt_official", name: "Schannep 'official' bull and bear markets: buy when the Dow and the S&P 500 are both 19% above their lows, sell when both are 16% below their highs", group: "Dow Theory for the 21st Century (pp.70, 78, 188, 197)",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "schdt", rules: &[
            "F|\"A 16 percent drop on both the Dow Jones and the S&P 500 over any time frame\" is a bear market; a \"19 percent rise in both the Dow Jones Industrials and the S&P 500 indices\" is a bull market (pp.78, 102-103)",
            "E|\"The fourth buy signal is when the markets reach the definition of a bull market. When a 19 percent move up from the lows as measured by the Dow Jones Industrial Average (DJIA) and the Standard & Poor's 500 Index (S&P 500) has occurred...\" (p.188)",
            "X|\"The three types of sell signals are the Dow Theory, the Schannep Timing Indicator, and the definition of a bear market having been met.\" (p.188); \"Sell is to 'official' bear status attained\" (Table 14.1 note, p.197)"],
        notes: NOTE, claim: None },
    StrategyDef { id: "schdt_jan_feb", name: "Schannep January and February both up: hold the S&P 500 from the February month-end to year-end", group: "Dow Theory for the 21st Century (p.153)",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "schdt", rules: &[
            "E|\"when both [January and February] close up in the same year ... the S&P 500 has closed the year higher than February month-end 22 of the 23 times, a 95.7 percentage\" (p.153): the signal is read on the last close of February",
            "X|Sell at the year's last close"],
        notes: JAN_FEB_NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        "schdt_official" => Some(("schdt_official", "Schannep official bull and bear", "+19% buy, -16% sell, Dow and S&P 500")),
        "schdt_jan_feb" => Some(("schdt_jan_feb", "Schannep January and February up", "Feb month-end to year-end")),
        _ => None,
    }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    if id == "schdt_jan_feb" { return Some(vec![]); }
    (id == "schdt_official").then(|| vec![p("up", "Rise from the low that makes a bull market (0.19)", 0.19, 0.05, 0.5, 0.01), p("down", "Fall from the high that makes a bear market (0.16)", 0.16, 0.05, 0.5, 0.01)])
}

fn other(x: &Ctx, data: &BTreeMap<String, Vec<crate::Row>>, name: &str) -> Option<Vec<f64>> {
    let m: BTreeMap<&str, f64> = data.get(name)?.iter().map(|r| (r.date.as_str(), r.close)).collect();
    Some(x.r.iter().map(|r| m.get(r.date.as_str()).copied().unwrap_or(f64::NAN)).collect())
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    if x.r.first().map_or(true, |r| r.ticker != "SPX") { return None; }
    if id == "schdt_jan_feb" { return Some(target_trades(x, &jan_feb(x), from, to, false, "year-end")); }
    let d = super::rotation::PRELOADED.get().and_then(|m| other(x, m, "DJI"))?;
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|q| q.key == k).unwrap().def);
    let (up, dn) = (g("up"), g("down"));
    let s = &x.c;
    let n = s.len();
    let mut tgt = vec![0i8; n];
    let (mut bull, mut started) = (false, false);
    let (mut ls, mut ld, mut hs, mut hd) = (0f64, 0f64, 0f64, 0f64);
    for t in 0..n {
        let (a, b) = (s[t], d[t]);
        if !a.is_finite() || !b.is_finite() { tgt[t] = if bull { 1 } else { 0 }; continue; }
        if !started { started = true; ls = a; ld = b; }
        if !bull {
            ls = ls.min(a); ld = ld.min(b);
            if a >= ls * (1. + up) && b >= ld * (1. + up) { bull = true; hs = a; hd = b; }
        } else {
            hs = hs.max(a); hd = hd.max(b);
            if a <= hs * (1. - dn) && b <= hd * (1. - dn) { bull = false; ls = a; ld = b; }
        }
        tgt[t] = if bull { 1 } else { 0 };
    }
    Some(target_trades(x, &tgt, from, to, false, "official bear market"))
}

/// 1 from a February month-end close (January and February both up) up to the bar before the year's last close.
fn jan_feb(x: &Ctx) -> Vec<i8> {
    let n = x.r.len();
    let mut tgt = vec![0i8; n];
    let (mut month_ends, mut held) = (Vec::<(i32, i32, f64)>::new(), false);
    for t in 0..n {
        let d = &x.r[t].date;
        let (y, m): (i32, i32) = (d[..4].parse().unwrap_or(0), d[5..7].parse().unwrap_or(0));
        // the last bar of a month is known by the calendar; data that stops inside a month has no month-end there
        let end = t + 1 < n && x.r[t + 1].date[..7] != d[..7];
        if end {
            let prev = |k: usize, year: i32, month: i32| month_ends.len().checked_sub(k).map(|i| month_ends[i]).filter(|e| e.0 == year && e.1 == month).map(|e| e.2);
            if m == 2 { if let (Some(jan), Some(dec)) = (prev(1, y, 1), prev(2, y - 1, 12)) { held = jan > dec && x.c[t] > jan; } }
            if m == 12 { held = false; }
            month_ends.push((y, m, x.c[t]));
        }
        tgt[t] = held as i8;
    }
    tgt
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn jan_feb_holds_from_february_to_year_end() {
        let months = [("2000-12", 100.), ("2001-01", 110.), ("2001-02", 120.), ("2001-03", 90.), ("2001-12", 130.), ("2002-01", 140.), ("2002-02", 135.), ("2002-03", 150.)];
        let r: Vec<crate::Row> = months.iter().map(|(m, c)| crate::Row { ticker: "SPX".into(), date: format!("{m}-28"), open: *c, high: *c, low: *c, close: *c, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("schdt_jan_feb", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].i, t[0].exit_i, t[0].signal_i, t[0].open), (2, 4, 4, false));
    }
    #[test]
    fn refuses_other_tickers_and_unknown_ids() {
        let r: Vec<crate::Row> = (0..30).map(|i| { let c = 100. + i as f64; crate::Row { ticker: "AAPL".into(), date: format!("{:05}", i), open: c, high: c, low: c, close: c, volume: None } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        assert!(run("schdt_official", &x, 0, 20, &Params::new()).is_none());
        assert!(run("schdt_x", &x, 0, 20, &Params::new()).is_none());
        assert!(params("schdt_official").is_some());
    }
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "schdt" && reviewed(def.id),
    label: "Schannep's rules run on the S&P 500 index (SPX) only; the official bull and bear rule reads the Dow Jones Industrial Average from the same price file beside it.",
    basis: "Jack Schannep, Dow Theory for the 21st Century, pp.70, 78, 153, 188, 197-198; independent check authors/catalog-1214/K2w/schdt_ref.py",
};
