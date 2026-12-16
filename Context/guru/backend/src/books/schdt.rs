//! Jack Schannep, "Dow Theory for the 21st Century: Technical Indicators for Improving Your Investment Results" (Wiley 2008), the "official" bull and bear market
//! definitions used as buy and sell signals: pp.70, 78, 102-103, 188, 197-198 (Tables 14.1-14.2); catalogue book D001169, audit report
//! authors/catalog-1214/audit-reads/reports/D001169.md. Book id `schdt`. Lane K2 (catalogue 1214, 16 Dec 2026). Independent check authors/catalog-1214/K2w/schdt_ref.py.
//! Runs on the S&P 500 index (SPX) calendar and reads the Dow Jones Industrial Average (DJI) rows from the engine's own price file (`rotation::PRELOADED`).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;
use std::collections::BTreeMap;

pub const REVIEWED: &[&str] = &["schdt_official"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings; 4 card-specific unstated choices, numbered one per item] (1) The rule uses closing prices (the book applies Rhea's 'use of the day's closing prices is a hard-and-fast rule', p.54, to the Dow signals). (2) The reference low is the lowest close of each index since the last sell signal, the reference high the highest close since the last buy signal; the series starts in the bear state (flat) with the first common bar as the first low. (3) The signal needs both indices over the threshold on the same close (not on different days), and is filled at that close ('at the close on that day', p.118). (4) The market is the S&P 500 index (SPX) calendar with the Dow (DJI) read from the same price file; the book buys SPY or DIA (p.186, p.194), which the card does not trade. Cash earns nothing while out (the book's money-market rate is not modelled; labelled, not counted: an engine convention, R4 #479). Long or cash. The book's other signals (Dow Theory buy and sell, the Schannep Timing Indicator, the capitulation indicator) are not coded. Book result: buy to sell 12.8 percent average annual gain, 16.7 percent in the year after a buy signal (Table 14.1, p.197, from 1946).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "schdt_official", name: "Schannep 'official' bull and bear markets: buy when the Dow and the S&P 500 are both 19% above their lows, sell when both are 16% below their highs", group: "Dow Theory for the 21st Century (pp.70, 78, 188, 197)",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "schdt", rules: &[
            "F|\"A 16 percent drop on both the Dow Jones and the S&P 500 over any time frame\" is a bear market; a \"19 percent rise in both the Dow Jones Industrials and the S&P 500 indices\" is a bull market (pp.78, 102-103)",
            "E|\"The fourth buy signal is when the markets reach the definition of a bull market. When a 19 percent move up from the lows as measured by the Dow Jones Industrial Average (DJIA) and the Standard & Poor's 500 Index (S&P 500) has occurred...\" (p.188)",
            "X|\"The three types of sell signals are the Dow Theory, the Schannep Timing Indicator, and the definition of a bear market having been met.\" (p.188); \"Sell is to 'official' bear status attained\" (Table 14.1 note, p.197)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "schdt_official").then_some(("schdt_official", "Schannep official bull and bear", "+19% buy, -16% sell, Dow and S&P 500"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("up", "Rise from the low that makes a bull market (0.19)", 0.19, 0.05, 0.5, 0.01), p("down", "Fall from the high that makes a bear market (0.16)", 0.16, 0.05, 0.5, 0.01)])
}

fn other(x: &Ctx, data: &BTreeMap<String, Vec<crate::Row>>, name: &str) -> Option<Vec<f64>> {
    let m: BTreeMap<&str, f64> = data.get(name)?.iter().map(|r| (r.date.as_str(), r.close)).collect();
    Some(x.r.iter().map(|r| m.get(r.date.as_str()).copied().unwrap_or(f64::NAN)).collect())
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    // not the S&P 500 index context, or the Dow rows are not loaded: no trades (the card needs both indices)
    if x.r.first().map_or(true, |r| r.ticker != "SPX") { return Some(vec![]); }
    let Some(d) = super::rotation::PRELOADED.get().and_then(|m| other(x, m, "DJI")) else { return Some(vec![]) };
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gives_no_trades_off_the_index_and_refuses_unknown_ids() {
        let r: Vec<crate::Row> = (0..30).map(|i| { let c = 100. + i as f64; crate::Row { ticker: "AAPL".into(), date: format!("{:05}", i), open: c, high: c, low: c, close: c, volume: None } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        assert!(run("schdt_official", &x, 0, 20, &Params::new()).unwrap().is_empty());
        assert!(run("schdt_x", &x, 0, 20, &Params::new()).is_none());
        assert!(params("schdt_official").is_some());
    }
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "schdt" && reviewed(def.id),
    label: "Schannep's rule needs the Dow Jones Industrial Average and the S&P 500 together; it runs on the S&P 500 index (SPX) with the Dow read from the same price file; no other instrument.",
    basis: "Jack Schannep, Dow Theory for the 21st Century, pp.70, 78, 188, 197-198; independent check authors/catalog-1214/K2w/schdt_ref.py",
};
