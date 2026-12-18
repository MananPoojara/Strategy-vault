//! Howard B. Bandy, "Quantitative Technical Analysis: An Integrated Approach to Trading System Development and Trading Management" (Blue Owl Press 2014), Ch.7 "Model Development -
//! Indicator-Based", Figures 7.8-7.9 (printed p.218-219; research share copy, text layer, catalogue row D010832). Book id `bqta`. The z-score model: z = (close - mean) / standard deviation
//! over a 5-day sequence with a simple moving average; buy at the close when z crosses downward through -1.1; sell at the close when z crosses upward through 1.2; long only. The book's
//! RSI model (Figures 7.6-7.7, lambda 0.47, buy below 16, sell above 56; card bqta_rsi, 18 Dec 2026) is coded as a second card; the PIR and DIPR models are not coded here. Lane K3 (14 Dec 2026). Reference authors/conv-1123/K3/bqta_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "bqta";
const ID: &str = "bqta_zscore";
const RSI_ID: &str = "bqta_rsi";

const NOTE: &str = "[3 counted unstated choices (R4 #339/#400)] The book shows the model on XLF (13 years: 241 trades, 69% winners, average gain 0.95%, 6.7 days held, total profit $22,823) and reports it profitable on 460 of the S&P 500 stocks; those figures cannot be reproduced here (XLF and the S&P 500 constituents are not in the vault), so the run is on the NSE Nifty 50 stocks. (1) The standard deviation of the 5 closes is the population form (divide by 5), as AmiBroker's StDev computes it; the sample form is not used. (2) 'Crosses' is the AmiBroker Cross(): buy on the bar where z is below -1.1 and the bar before it was at or above -1.1; sell where z is above 1.2 and the bar before it was at or below 1.2; a flat 5-day window (zero deviation) gives no signal. (3) Fills are at the close of the signal bar (BuyPrice = SellPrice = Close, no trade delay); a position held at the last bar is marked at that close. One position, long only, no costs here (the book charges $0.005 a share).";

const RSI_NOTE: &str = "[3 counted unstated choices (R4 #339/#400)] Printed (Ch.7, Figure 7.6 listing p.216, summary p.217): the custom exponential RSI with lambda 0.47, buy at the close when it crosses downward through 16, sell at the close when it crosses upward through 56 (RSISellLevel = RSIBuyLevel + 40), long only, BuyPrice = SellPrice = Close. The book shows the model on XLF (13 years: 223 trades, 72% winners, average gain 0.75%, 3.8 days held, profit $16,797) and profitable on 432 of the S&P 500 stocks; XLF and the constituents are not in the vault, so the run is on the NSE Nifty 50 stocks and no match is claimed. Unstated: (1) 'Cross' is the AmiBroker Cross(): buy on the bar where RSI is below 16 and the bar before was at or above 16, sell where RSI is above 56 and the bar before was at or below 56; (2) the smoothed moves start from the first price of the series as the listing initialises them (UpMoveSm = p), so the first bars of a run depend on the series start and the first bar has no RSI; (3) fills at the signal-bar close, a position held at the last bar is marked at that close, no costs (the book charges $0.005 a share). The z-score, PIR and DIPR models of the chapter are separate cards or not coded.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Bandy z-score model: buy when the 5-day z-score crosses down through -1.1, sell when it crosses up through 1.2", group: "Bandy · Quantitative Technical Analysis",
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0,
        rules: &[
            "F|\"Compute the z statistic using daily closing bars. Use a 5 day sequence, and simple moving average.\" (Figure 7.9 summary, p.219)",
            "E|\"Buy at the close of the daily bar when z-score crosses downward through -1.1. That is, buy when the close is 1.1 standard deviations below the mean, both of which are based on 5 days.\" (p.219)",
            "X|\"Sell at the close of the daily bar when the 5-day z-score crosses upward through 1.2.\" (p.219; listing Figure 7.8: Buy = Cross(zBuyLevel, z); Sell = Cross(z, zSellLevel); BuyPrice = SellPrice = Close)",
        ],
        notes: NOTE, claim: None },
    StrategyDef { id: RSI_ID, name: "Bandy RSI model: buy when the exponential RSI (lambda 0.47) crosses down through 16, sell when it crosses up through 56", group: "Bandy · Quantitative Technical Analysis",
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0,
        rules: &[
            "F|RSI_Custom(p, lambda): UpMove = max(p - p[1], 0), DnMove = max(p[1] - p, 0), each smoothed as sm[i] = lambda x move[i] + (1 - lambda) x sm[i-1] starting from the price itself; RSI = 100 x UpSm / (UpSm + DnSm), 0.5 when the denominator is not positive (Figure 7.6 listing, p.216)",
            "F|\"The value of lambda is 0.47. This corresponds to a lookback length of about 3.125 days when using a standard (not Wilder's) exponential moving average.\" (p.217)",
            "E|\"Buy at the close of the daily bar when RSI crosses downward through 16.\" (p.217; listing: Buy = Cross(RSIBuyLevel, RSI_C), BuyPrice = SellPrice = Close)",
            "X|\"Sell at the close of the daily bar when the RSI crosses upward through 56.\" (p.217; listing: RSISellLevel = RSIBuyLevel + 40)"],
        notes: RSI_NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id { ID => Some(("bqta", "Bandy z-score model", "5-day z-score, buy below -1.1, sell above 1.2")), RSI_ID => Some(("bqta_rsi", "Bandy RSI model", "RSI lambda 0.47, buy below 16, sell above 56")), _ => None }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    if id == RSI_ID { return Some(vec![p("lambda", "Smoothing weight lambda (printed 0.47)", 0.47, 0.1, 0.9, 0.01), p("buy", "Buy level (printed 16)", 16., 1., 50., 1.), p("sell", "Sell level (printed 56 = buy + 40)", 56., 20., 99., 1.)]); }
    if id != ID { return None; }
    Some(vec![p("n", "Lookback days (printed 5)", 5., 2., 20., 1.), p("buy", "Buy level (printed -1.1)", -1.1, -3., 0., 0.1), p("sell", "Sell level (printed 1.2 = buy + 2.3)", 1.2, 0., 3., 0.1)])
}

/// Bandy's RSI_Custom (Figure 7.6): smoothing of the up and down moves starts from the price itself (the AFL arrays are initialised to p)
fn rsi_custom(c: &[f64], lambda: f64) -> Vec<f64> {
    let (mut up, mut dn) = (c.to_vec(), c.to_vec());
    let mut out = vec![f64::NAN; c.len()];
    for i in 1..c.len() {
        up[i] = lambda * (c[i] - c[i - 1]).max(0.) + (1. - lambda) * up[i - 1];
        dn[i] = lambda * (c[i - 1] - c[i]).max(0.) + (1. - lambda) * dn[i - 1];
        let den = up[i] + dn[i];
        out[i] = 100. * if den <= 0. { 0.5 } else { up[i] / den };
    }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if (id != ID && id != RSI_ID) || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    if id == RSI_ID {
        let (lb, ls) = (g("buy", 16.), g("sell", 56.));
        // shortcut: the smoothing starts at the first bar of the loaded series, as the AFL does, so the first bars of a run depend on the history before `from`
        let r = rsi_custom(&x.c, g("lambda", 0.47));
        let (mut out, mut pos): (Vec<Trade>, Option<usize>) = (Vec::new(), None);
        for t in from.max(2)..=to {
            let (v, vp) = (r[t], r[t - 1]);
            match pos {
                None if v < lb && vp >= lb => pos = Some(t),
                Some(e) if v > ls && vp <= ls => {
                    out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: x.c[e], w: 1.0 }], exit_i: t, exit_px: x.c[t], reason: "RSI crosses up through the sell level".into(), entry_kind: "close", signal_i: t, open: false, exits: vec![] });
                    pos = None;
                }
                _ => {}
            }
        }
        if let Some(e) = pos { out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: x.c[e], w: 1.0 }], exit_i: to, exit_px: x.c[to], reason: "open".into(), entry_kind: "close", signal_i: e, open: true, exits: vec![] }); }
        return Some(out);
    }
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
    fn bqta_rsi_matches_a_hand_computation() {
        // closes 10, 11, 10: up = 10 -> 0.5*1 + 0.5*10 = 5.5, dn = 10 -> 5.0 -> RSI 100 x 5.5 / 10.5; then up 2.75, dn = 0.5*1 + 0.5*5 = 3.0
        let r = rsi_custom(&[10., 11., 10.], 0.5);
        assert!((r[1] - 100. * 5.5 / 10.5).abs() < 1e-9 && (r[2] - 100. * 2.75 / 5.75).abs() < 1e-9);
        let rr = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&rr, &rr, &[]);
        let t = run(RSI_ID, &x, 0, rr.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty() && t.iter().all(|t| t.exit_i >= t.legs[0].i));
    }
    #[test]
    fn bqta_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty() && t.iter().all(|t| t.exit_i >= t.legs[0].i));
    }
}
