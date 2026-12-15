//! Gagari Chakrabarti and Chitrakalpa Sen, "Momentum Trading on the Indian Stock Market" (Springer 2013; book id `mtism`; catalogue row D012174; text layer read),
//! Chapter 4 (PDF p.84-122): section 4.5 builds the buy signal "a dummy variable taking a value of 1 if the price is above the nth day moving average of historical
//! prices and zero otherwise", regressed on the next day's return (BUY60(-1)); sections 4.7.2 (BSE sectors) and 4.8.2 (NSE sectors) conclude, index by index, "the
//! optimal trading rule is that the investor must buy whenever the price is higher than the 60 days moving average and do not hold whenever it is below the 60 days
//! moving average" (13 BSE indices; NSE IT is the one printed 14-day rule). Lane K6 (15 Dec 2026). Reference authors/conv-1214/K6/mtism_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "mtism";
const ID: &str = "mtism_ma60";

const NOTE: &str = "[Declared adaptation (R4 #340/#364) + 3 counted unstated choices (#339/#400)] The book regresses each BSE and NSE sector index's daily return on the lagged buy signal and prints regression coefficients (e.g. BUY60(-1) 0.004-0.005 per cent a day), which are not trades, so no printed figure is compared (R4 #368). The vault does not hold the BSE sector series; the rule is run on the NSE index series we hold (NIFTY 50, NIFTYBANK, NIFTYIT) at one fixed unit. The default is the 60-day average printed for 13 BSE indices and most NSE indices (NSE IT prints 14 days: parameter ma = 14). (1) The average is the simple average of the last n closes including today's. (2) A close equal to the average is not above it, so no position. (3) A signal on the close is held from that close: the book regresses the daily return on BUY(-1), the signal known at the previous close, so the position earns the next day's return from the close that produced the signal; the book prints no execution time, so this same-close fill is the book's own regression form and an explicit exception to the next-open convention (R4 #373) that the lead may rule on; a position at the last bar is marked at that close; no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Chakrabarti/Sen: hold the index while its close is above the 60-day average", group: "Momentum Trading on the Indian Stock Market", dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
        "E|\"buy whenever the price is higher than the 60 days moving average\" (sections 4.7.2.1-4.7.2.13, 4.8.2); the buy signal is 1 \"if the price is above the nth day moving average of historical prices and zero otherwise\" (section 4.5)",
        "X|\"do not hold whenever it is below the 60 days moving average\": sold at the close on which the close is no longer above the average",
    ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("mtism", "Moving-average rule", "Hold above the 60-day average")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("ma", "Moving average days (60; NSE IT prints 14)", 60., 3., 200., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let n = p.get("ma").copied().unwrap_or(60.).max(2.) as usize;
    let c = &x.c;
    let sma = |t: usize| c[t + 1 - n..=t].iter().sum::<f64>() / n as f64;
    let mut out: Vec<Trade> = Vec::new();
    let mut pos: Option<usize> = None;
    let close_out = |out: &mut Vec<Trade>, e: usize, t: usize, why: &str, open: bool| out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: t, exit_px: c[t], reason: why.into(), entry_kind: "close", signal_i: e, open, exits: vec![] });
    for t in from.max(n - 1)..=to {
        let above = c[t] > sma(t);
        match pos {
            Some(e) if !above => { close_out(&mut out, e, t, "close no longer above the average", false); pos = None; }
            None if above => pos = Some(t),
            _ => {}
        }
    }
    if let Some(e) = pos { close_out(&mut out, e, to, "open", true); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mtism_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty() && t.iter().all(|t| t.exit_i >= t.legs[0].i));
    }
}
