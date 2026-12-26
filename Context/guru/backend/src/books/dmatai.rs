//! Adam White, "The derivative moving average" (Stocks & Commodities V14:6, pp.253-257; research share Trading Courses,Seminars,Videos/Stocks & Commodities Magazine
//! S&C on DVD 11.26/VOLUMES/V14/C06/THEDERI.pdf). Default entry = the author's rule (R4 #977); the TradeStation line of the Traders' Tips page (V15:2 pp.96-98) is the
//! labelled option `vendor`. Book id `dmatai`.
//! Long only: buy on the close when the 28-day average of the close has just turned up from its 4-day low and no position is open; sell on the close when the Trend Analysis
//! Index (the 5-day range of that average, in percent of the close) crosses below 0.4. Stocks. Lane K1 (3 Dec 2026, Q554 tier A, row A2191).
//! Independent reference authors/conv-1123/K1/q554/dmatai_ref.py.
use crate::connors::{dm_ge, dm_gt, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "dmatai";
const ID: &str = "dmatai_long";

const NOTE: &str = "[Declared readings; 1 card-specific unstated choice] Adam White's article (S&C V14:6 pp.253-257, read 26 Dec 2026): 'Enter long when the moving average's previous value is the lowest value in the last four bars', the most recent bar being higher than the previous one (a V); exit when the Trend Analysis Index, TAI = the 5-bar range of the 28-bar average in percent of the close, crosses below 0.40. Default follows that: the four bars include today and today is above yesterday (averages within 1e-9 of the close count as equal). The article's MetaStock line also includes today, but it enters when today's average equals yesterday's too; the card does not. The TradeStation code on the Traders' Tips page (V15:2 pp.96-98) takes the lowest of the four averages ending yesterday and so also buys while the average is still falling (labelled option vendor = 1). Choice: both conditions use the position at the start of the bar, so a bar that exits does not also enter (the next bar can). The article illustrates the rule on the daily S&P 500 index; its Figure 5 table (threshold 0.40: 15 wins, 6 losses) is optimised on 'recent' data with no period stated, so no comparison is made. Run on actual stocks (US S&P 500 and NSE Nifty 50 baskets).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Derivative moving average (White): buy when the 28-day average turns up from its 4-day low, sell when the Trend Analysis Index falls under 0.4", group: "White · Derivative moving average", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|TAI = (Highest(Average(Price, AvgLen), TAILen) - Lowest(Average(Price, AvgLen), TAILen)) * 100 / Close; inputs AvgLen 28, LowLen 4, TAILen 5, ExitLev .4",
            "E|\"Enter long when the moving average's previous value is the lowest value in the last four bars\" and today's value is higher (White, S&C V14:6); buy on the close",
            "X|\"IF: MarketPosition = 1 AND TAI(Price, AvgLen, TAILen) Crosses Below ExitLev then ExitLong This Bar on Close\""],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("dmatai_long", "Derivative moving average", "average turn and trend analysis index")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("avglen", "AvgLen: moving average of the close (printed 28)", 28., 10., 80., 2.), p("lowlen", "LowLen: bars of the lowest average the entry compares with (printed 4)", 4., 2., 10., 1.), p("tailen", "TAILen: bars of the Trend Analysis Index range (printed 5)", 5., 2., 15., 1.), p("exitlev", "ExitLev: Trend Analysis Index level the exit waits for (printed 0.4)", 0.4, 0.1, 2., 0.1), p("vendor", "Entry: 0 = White's article (the average has turned up), 1 = as in the printed TradeStation code: buys while the average may still be falling", 0., 0., 1., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (al, ll, tl, lev) = (g("avglen", 28.).round() as usize, g("lowlen", 4.).round() as usize, g("tailen", 5.).round() as usize, g("exitlev", 0.4));
    let vendor = g("vendor", 0.) >= 0.5;
    let c = &x.c;
    let n = c.len();
    let mut avg = vec![f64::NAN; n];
    for t in al - 1..n { avg[t] = c[t + 1 - al..=t].iter().sum::<f64>() / al as f64; }
    let tai = |t: usize| -> f64 { if t + 1 < al + tl { return f64::NAN; } let w = &avg[t + 1 - tl..=t]; (w.iter().cloned().fold(f64::MIN, f64::max) - w.iter().cloned().fold(f64::MAX, f64::min)) * 100.0 / c[t] };
    let mut out = Vec::new();
    let mut pos: Option<usize> = None;
    for t in from.max(al + ll + tl)..=to {
        if let Some(e) = pos {
            let (a, b) = (tai(t), tai(t - 1));
            // a TAI within 1e-9 of the level is equal to it (R4 #924, #977)
            if a.is_finite() && b.is_finite() && dm_gt(lev, a, 1.0) && dm_ge(b, lev, 1.0) {
                out.push(Trade { dir: 1.0, legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: t, exit_px: c[t], reason: "TAI crosses below the exit level".into(), entry_kind: "close", signal_i: t, open: false, exits: vec![] });
                pos = None;
            }
        } else {
            let w = if vendor { &avg[t - ll..t] } else { &avg[t + 1 - ll..=t] }; // vendor: the LowLen averages ending yesterday
            let lowest = w.iter().all(|v| v.is_finite()) && !dm_gt(avg[t - 1], w.iter().cloned().fold(f64::MAX, f64::min), c[t]);
            if lowest && (vendor || dm_gt(avg[t], avg[t - 1], c[t])) { pos = Some(t); }
        }
    }
    if let Some(e) = pos { out.push(Trade { dir: 1.0, legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: to, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dmatai_enters_only_after_the_turn() {
        // R4 #977: with a 1-bar average the average is the close. Falling closes: no entry; the first higher close after them: entry on that bar
        let mut r = super::super::sctraub::tests::bars(20);
        for (i, b) in r.iter_mut().enumerate() { let c = if i == 15 { 95.0 } else { 100.0 - i as f64 * 0.5 }; (b.open, b.high, b.low, b.close) = (c, c, c, c); }
        let p = Params::from([("avglen".to_string(), 1.0)]);
        let x = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &x, 0, 14, &p).unwrap().is_empty());
        let mut v = p.clone();
        v.insert("vendor".to_string(), 1.0);
        assert!(!run(ID, &x, 0, 14, &v).unwrap().is_empty()); // the printed code buys while still falling
        assert_eq!(run(ID, &x, 0, 19, &p).unwrap()[0].legs[0].i, 15);
    }
    #[test]
    fn a_tai_exactly_on_the_exit_level_is_not_below_it() {
        // 1-bar average, 2-bar TAI: entry on the V at bar 15; bar 17 moves 0.101 on a close of 25.25 = exactly 0.40%, computed as 0.39999999999999
        let mut r = super::super::sctraub::tests::bars(18);
        for (i, b) in r.iter_mut().enumerate() { let c = match i { 15 => 24.0, 16 => 25.149, 17 => 25.25, _ => 30.0 - i as f64 * 0.5 }; (b.open, b.high, b.low, b.close) = (c, c, c, c); }
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, 17, &Params::from([("avglen".to_string(), 1.0), ("tailen".to_string(), 2.0)])).unwrap();
        assert!(t[0].legs[0].i == 15 && t[0].open, "{}", t[0].reason);
    }
    #[test]
    fn dmatai_orders_are_sane() {
        let r = super::super::sctraub::tests::bars(2000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5);
        for z in &t { assert!(z.exit_i >= z.legs[0].i); }
        for w in t.windows(2) { assert!(w[1].legs[0].i > w[0].exit_i - 1); }
    }
}
