//! Adam White, "The derivative moving average" (Stocks & Commodities, June 1996), as the TradeStation system printed in the Traders' Tips of V15:2 (pp.96-98; research
//! share Trading Knowledge I/Stocks & Commodities DVD 11.26/VOLUMES/V15/C02/TRADERS.pdf, Quick Editor code with the inputs). Book id `dmatai`.
//! Long only: buy on the close when the 28-day average of the close has just turned up from its 4-day low and no position is open; sell on the close when the Trend Analysis
//! Index (the 5-day range of that average, in percent of the close) crosses below 0.4. Stocks. Lane K1 (3 Dec 2026, Q554 tier A, row A2191).
//! Independent reference authors/conv-1123/K1/q554/dmatai_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "dmatai";
const ID: &str = "dmatai_long";

const NOTE: &str = "[Declared readings; 2 card-specific unstated choices] The Traders' Tips page (V15:2 pp.96-98) prints the system as TradeStation code for Adam White's June 1996 article: TAI(Price, AvgLen, TAILen) = (Highest(Average(Price, AvgLen), TAILen) - Lowest(Average(Price, AvgLen), TAILen)) * 100 / Close; Long Entry: MarketPosition = 0 AND Average(Price, AvgLen)[1] = Lowest(Average(Price, AvgLen), LowLen)[1] then Buy This Bar on Close; Long Exit: MarketPosition = 1 AND TAI crosses below ExitLev then ExitLong This Bar on Close; 'the system only includes a long entry and long exit'. Inputs: Price Close, AvgLen 28, LowLen 4, TAILen 5, ExitLev 0.4. Choices: (1) Lowest(..., LowLen)[1] is the lowest of the LowLen averages ending yesterday (LowLen values, yesterday included); (2) both conditions are evaluated with the position at the start of the bar, so a bar that exits does not also enter (the next bar can). White's own article was not extracted: no instrument and no printed result are known; run on actual stocks (US S&P 500 and NSE Nifty 50 baskets).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Derivative moving average (White): buy when the 28-day average turns up from its 4-day low, sell when the Trend Analysis Index falls under 0.4", group: "White · Derivative moving average", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|TAI = (Highest(Average(Price, AvgLen), TAILen) - Lowest(Average(Price, AvgLen), TAILen)) * 100 / Close; inputs AvgLen 28, LowLen 4, TAILen 5, ExitLev .4",
            "E|\"IF: MarketPosition = 0 AND Average(Price, AvgLen)[1] = Lowest(Average(Price, AvgLen), LowLen)[1] then Buy This Bar on Close\"",
            "X|\"IF: MarketPosition = 1 AND TAI(Price, AvgLen, TAILen) Crosses Below ExitLev then ExitLong This Bar on Close\""],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("dmatai_long", "Derivative moving average", "average turn and trend analysis index")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("avglen", "AvgLen: moving average of the close (printed 28)", 28., 10., 80., 2.), p("lowlen", "LowLen: bars of the lowest average the entry compares with (printed 4)", 4., 2., 10., 1.), p("tailen", "TAILen: bars of the Trend Analysis Index range (printed 5)", 5., 2., 15., 1.), p("exitlev", "ExitLev: Trend Analysis Index level the exit waits for (printed 0.4)", 0.4, 0.1, 2., 0.1)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (al, ll, tl, lev) = (g("avglen", 28.).round() as usize, g("lowlen", 4.).round() as usize, g("tailen", 5.).round() as usize, g("exitlev", 0.4));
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
            if a.is_finite() && b.is_finite() && a < lev && b >= lev {
                out.push(Trade { dir: 1.0, legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: t, exit_px: c[t], reason: "TAI crosses below the exit level".into(), entry_kind: "close", signal_i: t, open: false, exits: vec![] });
                pos = None;
            }
        } else {
            let w = &avg[t - ll..t]; // the LowLen averages ending yesterday
            if w.iter().all(|v| v.is_finite()) && avg[t - 1] <= w.iter().cloned().fold(f64::MAX, f64::min) { pos = Some(t); }
        }
    }
    if let Some(e) = pos { out.push(Trade { dir: 1.0, legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: to, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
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
