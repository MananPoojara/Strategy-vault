//! Greg Shrader, "The Encrypted Key to the Markets: A Look at the Master Trading Course, Level One" (2008), ch.1 pp.9, 11.
//! Book id `tekm`. Source: research drive `Trading Knowledge I/Greg Shrader - Encrypted Key to the Markets (cosmoeconomics.com)`.
//! Lane K6, 19 Dec 2026 (audit-found rule, lead assignment 20:18). Only chapter 1 is mechanical; the Fibonacci count chapters are not.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::lc3::bars;
use super::msws::sma;
use super::tselhs::Book;

pub const REVIEWED: &[&str] = &["tekm_sma40w"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings] Weekly bars (Monday-based calendar weeks, each week's last trading day; the last week of a run may be partial). 'Trading bars below / above the moving average' is read as the weekly close against the simple 40-week average of weekly closes (p.9: 'I type n 40 ... SMA'). A close equal to the average changes nothing. Orders fill at the signal week's close (the page names no fill). The author trades the QQQQ; the same rule is run on other indices, ETFs and stocks (declared application). Related, not the same: kfgei_sys_e (40-week average with a 5-week breakout stop, long or cash). No stop or target; the book gives no results, only charts of the QQQQ (3, 5 and 10 years). Second source: Teweles, Jones and Warwick, The Futures Game, 3rd ed. (1999), Chapter 4, printed p.119 (PDF p.153): Cootner's 40-week moving-average rule at a 0 percent threshold (long above the average, short below, weekly closes of 45 NYSE stocks about 1956-60) is this rule; the book prints no number for it (gross better than buy-and-hold, not after commissions); its 5 percent band is the card tfg_cootner_5.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "tekm_sma40w", name: "40-week SMA stop-and-reverse: long above the average, short below", group: "Ch.1 Bull or Bear market", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: "tekm", claim: None, notes: NOTE, rules: &[
            "F|Weekly chart with the 40-week simple moving average (p.9: \"I type n 40 there, and then press SMA\")",
            "E|\"if the market is above the moving average line, you should be trading long, and if the market is below the moving average line, then you should be selling the market short\" (p.11)",
            "X|Stop-and-reverse: the opposite weekly close vs the average closes and reverses (p.9: above the bars = bear market, below = bull; the author allows 30 to 50 weeks as variation, labelled option n = 30 to 50)"] }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let id = REVIEWED.iter().find(|r| **r == id)?;
    Some((*id, "Shrader 40-week average", "40-week SMA reversal"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == "tekm_sma40w").then(|| vec![ParamDef { key: "n", label: "Average length (weeks; the book uses 40, allows 30 to 50)", def: 40., min: 20., max: 60., step: 1. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let n = p.get("n").copied().unwrap_or(40.).max(2.) as usize;
    let w = bars(x, to, true);
    let wc: Vec<f64> = w.iter().map(|b| b.5).collect();
    let m = sma(&wc, n);
    let mut pos = Book::new();
    for j in 0..w.len() {
        let i = w[j].1;
        if i < from || !m[j].is_finite() || (wc[j] - m[j]).abs() <= 1e-9 * m[j].abs() { continue; }
        pos.enter(if wc[j] > m[j] { 1. } else { -1. }, i, x.c[i], "close");
    }
    Some(pos.done(to, x.c[to]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn long_above_short_below_and_reverses() {
        let r: Vec<Row> = (0..3000).map(|i| { let f = i as f64; let c = 100. + 25. * (f / 300.).sin();
            let date = format!("{:04}-{:02}-{:02}", 2000 + i / 336, i % 336 / 28 + 1, i % 28 + 1);
            Row { ticker: "T".into(), date, open: c, high: c + 1., low: c - 1., close: c, volume: None } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("tekm_sma40w", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() >= 3 && t.iter().any(|z| z.dir > 0.) && t.iter().any(|z| z.dir < 0.));
        for k in t.windows(2) { assert_eq!(k[0].exit_i, k[1].legs[0].i); assert_eq!(k[0].dir, -k[1].dir); } // always in, reverses on the same bar
        assert!(run("tekm_x", &x, 0, 5, &Params::new()).is_none());
    }
}

// Instrument admission: Greg Shrader, The Encrypted Key to the Markets, 2026-12-19 (lane K6).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "tekm" && reviewed(def.id),
    label: "Greg Shrader's weekly 40-week average rule, shown on QQQQ charts with no results. Runs on indices, ETFs and stocks, US and India, are a declared application.",
    basis: "The Encrypted Key to the Markets ch.1 pp.9 and 11 (weekly 40-week SMA, long above, short below)",
};
