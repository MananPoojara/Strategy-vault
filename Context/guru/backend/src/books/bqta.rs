//! Howard B. Bandy, "Quantitative Technical Analysis: An Integrated Approach to Trading System Development and Trading Management" (Blue Owl Press 2014), Ch.7 "Model Development -
//! Indicator-Based", Figures 7.8-7.9 (printed p.218-219; research share copy, text layer, catalogue row D010832). Book id `bqta`. The z-score model: z = (close - mean) / standard deviation
//! over a 5-day sequence with a simple moving average; buy at the close when z crosses downward through -1.1; sell at the close when z crosses upward through 1.2; long only. The book's
//! RSI model (lambda 0.47) leans on the RSI of Bandy's earlier mean-reversion book and the PIR and DIPR models are not coded here. Lane K3 (14 Dec 2026). Reference authors/conv-1123/K3/bqta_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "bqta";
const ID: &str = "bqta_zscore";

const NOTE: &str = "[3 counted unstated choices (R4 #339/#400)] The book shows the model on XLF (13 years: 241 trades, 69% winners, average gain 0.95%, 6.7 days held, total profit $22,823) and reports it profitable on 460 of the S&P 500 stocks; those figures cannot be reproduced here (XLF and the S&P 500 constituents are not in the vault), so the run is on the NSE Nifty 50 stocks. (1) The standard deviation of the 5 closes is the population form (divide by 5), as AmiBroker's StDev computes it; the sample form is not used. (2) 'Crosses' is the AmiBroker Cross(): buy on the bar where z is below -1.1 and the bar before it was at or above -1.1; sell where z is above 1.2 and the bar before it was at or below 1.2; a flat 5-day window (zero deviation) gives no signal. (3) Fills are at the close of the signal bar (BuyPrice = SellPrice = Close, no trade delay); a position held at the last bar is marked at that close. One position, long only, no costs here (the book charges $0.005 a share).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Bandy z-score model: buy when the 5-day z-score crosses down through -1.1, sell when it crosses up through 1.2", group: "Bandy · Quantitative Technical Analysis",
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0,
        rules: &[
            "F|\"Compute the z statistic using daily closing bars. Use a 5 day sequence, and simple moving average.\" (Figure 7.9 summary, p.219)",
            "E|\"Buy at the close of the daily bar when z-score crosses downward through -1.1. That is, buy when the close is 1.1 standard deviations below the mean, both of which are based on 5 days.\" (p.219)",
            "X|\"Sell at the close of the daily bar when the 5-day z-score crosses upward through 1.2.\" (p.219; listing Figure 7.8: Buy = Cross(zBuyLevel, z); Sell = Cross(z, zSellLevel); BuyPrice = SellPrice = Close)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("bqta", "Bandy z-score model", "5-day z-score, buy below -1.1, sell above 1.2")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("n", "Lookback days (printed 5)", 5., 2., 20., 1.), p("buy", "Buy level (printed -1.1)", -1.1, -3., 0., 0.1), p("sell", "Sell level (printed 1.2 = buy + 2.3)", 1.2, 0., 3., 0.1)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (n, lb, ls) = (g("n", 5.).max(2.) as usize, g("buy", -1.1), g("sell", 1.2));
    let c = &x.c;
    let z = |t: usize| -> f64 {
        let w = &c[t + 1 - n..=t];
        let m = w.iter().sum::<f64>() / n as f64;
        let sd = (w.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / n as f64).sqrt();
        if sd > 0. { (c[t] - m) / sd } else { f64::NAN }
    };
    let mut out: Vec<Trade> = Vec::new();
    let mut pos: Option<usize> = None;
    let mut zp = f64::NAN;
    for t in from.saturating_sub(1).max(n - 1)..=to {
        let zt = z(t);
        if t >= from.max(n) && zt.is_finite() && zp.is_finite() {
            match pos {
                None if zt < lb && zp >= lb => pos = Some(t),
                Some(e) if zt > ls && zp <= ls => {
                    out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: t, exit_px: c[t], reason: "z crosses up through the sell level".into(), entry_kind: "close", signal_i: t, open: false, exits: vec![] });
                    pos = None;
                }
                _ => {}
            }
        }
        zp = zt;
    }
    if let Some(e) = pos { out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: e, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bqta_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty() && t.iter().all(|t| t.exit_i >= t.legs[0].i));
    }
}
