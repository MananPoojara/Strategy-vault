//! Robert A. Jaeger, "All About Hedge Funds" (McGraw-Hill 2003), ch.16 'Systematic Managers' (pdf pp.253-257). Book id `jaeg`.
//! The 1-day versus 20-day moving-average reversal system on the 90-day Eurodollar contract. Lane K2 (23 Dec 2026, D054031, R4 #556).
//! Independent reference authors/catalog-1214/K2w/jaeg_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "jaeg";
const ID: &str = "jaeg_ed_ma20";

const NOTE: &str = "[4 card-specific unstated choices (R4 #339/#556)] (1) the 20-day average includes today's close (the book: 'the average price over the past 20 trading days'); (2) the order fills at the next day's open; (3) rolls: Norgate continuous &GE, back-adjusted, roll method not stated by the vendor, ends 2020-09-11 (the book's Bloomberg series and roll are not stated); (4) a close equal to its average keeps the current position. Book: Figure 16-2 (p.255) draws the cumulative profit for 2000-2001 on an axis printed in dollars, read here as points of price (our reading); it ends at about +2.5 (highest point about +3.8 in late 2001). The book says the 6/21-day pair did better in 2000 but lagged in 2001 and over both years (p.256); the pair is set with the two parameters. Printed against ours (R4 #368), in points of price from 3 January 2000 to 31 December 2001: two years +2.45 here against about +2.5 read off the chart; the split by year does NOT match (2000 +0.38 here against about +1.7 on the chart, 2001 by difference +2.07 here (+1.92 when 2001 is run from flat) against about +0.8 on the chart). The 6/21 pair gives -0.12 in 2000, +1.85 in 2001 by difference (+1.70 when 2001 is run from flat) and +1.73 over both: it lags the 1/20 system in 2001 and over both years as the book says, but is NOT the better one in 2000 here. The book's series is Bloomberg's and its roll is not stated; its price chart reads about 1 point below the nearby contract held here (about 92.8 against 93.8 on 3 January 2000), so it is probably a different contract. Verdict unverified.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Jaeger trend system: Eurodollar futures long above its 20-day average, short below", group: "Jaeger · All About Hedge Funds",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"we compare today's price with the average price over the past 20 trading days\" (p.254): long above it, short below",
            "X|\"the system will always be either long or short\" (p.256): the position reverses when the close crosses the average",
            "F|Run by the book on the 90-day Eurodollar contract, 3 January 2000 to 31 December 2001 (Figures 16-1 and 16-2)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("jaeg", "Jaeger moving-average system", "1-day versus 20-day")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![
        ParamDef { key: "short", label: "Days in the short average (book: 1 = today's close; it also quotes 6)", def: 1., min: 1., max: 10., step: 1. },
        ParamDef { key: "long", label: "Days in the long average (book: 20; it also quotes 21)", def: 20., min: 11., max: 100., step: 1. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d).round() as usize;
    let (s, n) = (g("short", 1.), g("long", 20.));
    if s == 0 || s >= n { return None; }
    let mean = |t: usize, k: usize| x.c[t + 1 - k..=t].iter().sum::<f64>() / k as f64;
    let mut out = Vec::new();
    let mut cur: Option<(f64, usize)> = None;
    let trade = |dir: f64, e: usize, xi: usize, px: f64, open: bool| Trade { dir, legs: vec![Leg { i: e, px: x.o[e], w: 1.0 }], exit_i: xi, exit_px: px,
        reason: if open { "open" } else { "reverse" }.into(), entry_kind: "open", signal_i: e - 1, open, exits: vec![] };
    for t in from.max(n - 1)..to {
        let gap = mean(t, s) - mean(t, n);
        let d = if gap > 1e-8 { 1.0 } else if gap < -1e-8 { -1.0 } else { continue }; // equal within float noise
        if cur.is_some_and(|(q, _)| q == d) { continue; }
        if let Some((q, e)) = cur { out.push(trade(q, e, t + 1, x.o[t + 1], false)); }
        cur = Some((d, t + 1));
    }
    if let Some((q, e)) = cur { out.push(trade(q, e, to, x.c[to], true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn reverses_at_the_open_after_the_cross() {
        let r: Vec<Row> = (0..30).map(|i| {
            let px = if i < 25 { 90.0 + i as f64 * 0.1 } else { 80.0 };
            Row { ticker: "T".into(), date: format!("2000-01-{:02}", i + 1), open: px, high: px, low: px, close: px, volume: None }
        }).collect();
        let t = run(ID, &Ctx::new(&r, &r, &[]), 0, 29, &Params::new()).unwrap();
        // first 20 closes end at bar 19 (above -> long at bar 20); bar 25 falls below -> short at bar 26
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].exit_i), (1.0, 20, 26));
        assert_eq!((t[1].dir, t[1].open), (-1.0, true));
    }
}
