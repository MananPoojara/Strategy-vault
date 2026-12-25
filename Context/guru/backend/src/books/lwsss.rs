//! Larry Williams, "The Secret of Selecting Stocks for Immediate and Substantial Gains" (Windsor Books, 1972; 1986 preface).
//! Book id `lwsss`. Source (read in place; COPY PENDING): research drive "Trading Books/Larry Williams - The Secret of Selecting
//! Stocks for Immediate and Substantial Gains/...pdf" (text, 114 pp, read in full). Chapter one is lwmds. Catalogue, plus the moving average penetration card (lane K4, D080687).
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "lwsss";
const MA: &str = "lwsss_ma_penetration";
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && def.id == MA,
    label: "The book describes the moving average penetration method for stocks (pdf pp.13-14) and cites a test of 30 NYSE issues 1960-66; it runs on daily bars of actual stocks, ETFs and indices (US and NSE), one per run (R4 #340).",
    basis: "Larry Williams, The Secret of Selecting Stocks pdf pp.13-14; independent check authors/catalog-1214/k4/lwsss_ref.py.",
};
const MA_NOTE: &str = "[4 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The book prints (pdf p.13-14), as the method Williams criticises and not as his own: 'if a stock's price rises above its 10 week moving average, a buy signal is given and when it falls below a 10 week moving average, a sell signal is produced'; a cited study of 30 NYSE issues 1960-66 tested 100, 150 and 200 day averages 'by either an absolute penetration of the moving average or a percentage greater than the moving average - a filter' of 2, 5, 10 and 15 percent; the 100 day average with no filter lost 57 percent of capital and the 200 day average 34 percent. Unstated: (1) 10 weeks = the simple average of the last 50 daily closes (daily bars); (2) the signal and the fill are the close of the day it is seen; (3) the sell signal reverses to short (stop and reverse, always in after the first signal), long and short alike; (4) the default filter is 0 (absolute penetration), a band of f percent above / below the average is the printed option, and a close exactly on the band is not past it (1e-9); the last bar closes the run as an open trade. No costs. Book figures (-57 percent, -34 percent) are the cited study's, on stocks and years not held, and are not compared.";

pub fn catalogue() -> Vec<StrategyDef> {
    use Status::{NeedsData, NotTestable};
    let d = |id, name, group, status, rules, notes| StrategyDef { id, name, group, session: 0, dir: "Long/Short", status, needs_volume: false,
        needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None };
    vec![
        d("lwsss_ad_line", "Stock accumulation/distribution line, basic buy/sell divergence, immediate profit signal", "Ch 2-4 · Stock selection",
            NotTestable("The A/D line formula is exact, but the signals are chart divergences (\"a new price low not confirmed by a new A/D low\", p.34) and a \"tremendous surge\" out of a base (p.39), with no levels, order or exit; stock selection by comparing tracings of the stock and the Dow (p.15-20)."),
            &["F|Net daily A/D = (close - open) / (high - low) x volume, added to a running line (p.30-31)"], "Overlaps lwmds_accumulation_pattern (chapter one)."),
        d("lwsss_breadth_timing", "Short and intermediate timing: 10-day A/D net, 10-day Trading Index, Will-Go, 20 most actives", "Ch 5 · Market timing",
            NeedsData("Missing: the weekly stock/bond yield spread (Barron's) and the weekly 20 most active stocks. NYSE breadth and the Trading Index are held, but the entries are read by eye (a reversal in the trend of the momentum index, trend-line breaks) and no exit rule of their own is given."),
            &["F|\"An oversold market is indicated when this index falls below 2,000. An overbought market is signaled by the index rising above - and then falling back below - 1,000\" (p.48)", "F|10-day Trading Index: oversold above .99, overbought below .90 (p.48)",
              "F|Will-Go: cumulative 5-week change of the stock/bond yield spread, plotted 10 weeks ahead (p.51-52)"], ""),
        d("lwsss_long_term", "Selling climax, S&P yield < 2.8%, money supply, short interest, fund cash, secondaries, 37-year cycle, presidential cycle", "Ch 6-7 · Long-term timing",
            NeedsData("Needs monthly short interest, mutual fund cash/redemptions, NYSE member short sales, secondary offerings, S&P dividend yield and money supply; the indices are combined by majority vote; no entry order or exit."),
            &["F|\"a Bear market to begin anytime the yield on the S&P 500 falls below 2.8%\" (p.66)", "F|first presidential year averages -1.2%, third year +16% (p.61)"], "The 37-year 'master pattern' and the cycle counts are forecasts, not rules."),
        d("lwsss_hints", "Stops (3 points / 5%), 4-day time stop, buy on down days, Friday sells, 3-hour cycle", "Ch 8-12 · Hints",
            NotTestable("Exits and order tactics for stocks picked by the A/D work and the check-list (judgement); no stand-alone entry."),
            &["X|\"place a stop loss order 3 points above a short or 3 points below a long ... on stocks selling for more than $90 ... 5% below your cost\" (p.110)", "X|\"If the stock has not begun its move within 4 trading days, close out the position\" (p.111)",
              "F|\"Fridays are up days about 65% of the time\"; the day before a holiday up about 70% (p.89)"], ""),
        StrategyDef { id: MA, name: "Moving average penetration (the usual method the book criticises): close beyond the 10-week (50-day) average, stop and reverse", group: "Ch 1 · Moving averages", session: 0, dir: "Long/Short", status: Status::Live,
            needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
            rules: &["E|\"if a stock's price rises above its 10 week moving average, a buy signal is given\" (pdf p.13); optional filter: \"a percentage greater than the moving average\" (p.14)",
                     "X|\"when it falls below a 10 week moving average, a sell signal is produced\" (pdf p.13); the sell reverses to short, a labelled reading"],
            notes: MA_NOTE, claim: None },
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    if id == MA { return Some(("lwsss_ma_penetration", "Moving average penetration", "stop and reverse")); }
    id.starts_with("lwsss_").then_some(("lwsss", "Secret of Selecting Stocks", if id.contains("breadth") || id.contains("long_term") { "Needs data" } else { "Not testable" }))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != MA { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("n", "Average length in days (10 weeks = 50)", 50., 5., 250., 1.), p("filter", "Filter band in percent above / below the average (printed options 2, 5, 10, 15; default 0)", 0., 0., 15., 1.)])
}
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != MA { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (n, f) = (g("n", 50.).round().max(2.) as usize, g("filter", 0.) / 100.);
    let c = &x.c;
    let mut out = Vec::new();
    let mut cur: Option<(f64, usize, f64)> = None;
    let mut sum = 0.;
    for t in 0..=to {
        if !c[t].is_finite() { return Some(Vec::new()); }
        sum += c[t];
        if t >= n { sum -= c[t - n]; }
        if t < from.max(n - 1) { continue; }
        let m = sum / n as f64;
        let dir = if c[t] - m * (1. + f) > 1e-9 { 1. } else if m * (1. - f) - c[t] > 1e-9 { -1. } else { continue };
        match cur {
            Some((d, _, _)) if d == dir => {}
            Some((d, e, ep)) => {
                out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: t, exit_px: c[t], reason: "opposite penetration".into(), entry_kind: "close", signal_i: e, open: false, exits: vec![] });
                cur = Some((dir, t, c[t]));
            }
            None => cur = Some((dir, t, c[t])),
        }
    }
    if let Some((d, e, ep)) = cur { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: e, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    fn ctx_run(cl: &[f64], p: &Params) -> Vec<Trade> {
        let r: Vec<crate::Row> = cl.iter().enumerate().map(|(i, &c)| crate::Row { ticker: "T".into(), date: format!("2020-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: c, high: c, low: c, close: c, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        run(MA, &x, 0, r.len() - 1, p).unwrap()
    }
    #[test]
    fn a_close_above_the_average_buys_and_a_close_below_reverses() {
        let mut cl = vec![100.; 10];
        cl.push(110.); // above the 5-day average: long
        cl.extend([111., 112.]);
        cl.push(90.); // below: reverse to short
        let mut p = BTreeMap::new(); p.insert("n".to_string(), 5.);
        let t = ctx_run(&cl, &p);
        assert_eq!(t.len(), 2);
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].exit_i), (1., 10, 13));
        assert_eq!((t[1].dir, t[1].open), (-1., true));
    }
    #[test]
    fn a_filter_band_delays_the_signal() {
        let mut cl = vec![100.; 10];
        cl.push(101.); // 0.8 percent above the 5-day average of 100.2? no: average (100*4+101)/5 = 100.2, band 2 percent = 102.2
        let mut p = BTreeMap::new(); p.insert("n".to_string(), 5.); p.insert("filter".to_string(), 2.);
        assert!(ctx_run(&cl, &p).is_empty());
    }
    /// Dumps the card's trades on one ticker of us_data.csv (LWSSS_CSV, LWSSS_T, LWSSS_DUMP, optional LWSSS_FILTER) for authors/catalog-1214/k4/lwsss_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(csv), Ok(tk), Ok(out)) = (std::env::var("LWSSS_CSV"), std::env::var("LWSSS_T"), std::env::var("LWSSS_DUMP")) else { return };
        let mut r: Vec<crate::Row> = Vec::new();
        for l in std::fs::read_to_string(csv).unwrap().lines().skip(1) {
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != tk { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            r.push(crate::Row { ticker: tk.clone(), date: format!("{}-{}-{}", d[2], d[1], d[0]), open: c[2].parse().unwrap(), high: c[3].parse().unwrap(), low: c[4].parse().unwrap(), close: c[5].parse().unwrap(), volume: None });
        }
        r.sort_by(|a, b| a.date.cmp(&b.date));
        let mut p = BTreeMap::new();
        if let Ok(f) = std::env::var("LWSSS_FILTER") { p.insert("filter".to_string(), f.parse().unwrap()); }
        let x = Ctx::new(&r, &r, &[]);
        let t = run(MA, &x, 0, r.len() - 1, &p).unwrap();
        let mut s = String::new();
        for tr in &t { s += &format!("{}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.reason, tr.legs[0].px, tr.exit_px, tr.open); }
        std::fs::write(out, s).unwrap();
    }
}
