//! David Sepiashvili, "The Self-Adjusting RSI" (Stocks & Commodities V24:2, Feb 2006), as the TradeStation strategy '_SelfAdjRSI' printed in the issue's Traders' Tips
//! (pp.82-87; research share Trading Knowledge I/Stocks & Commodities DVD 11.26/VOLUMES/V24/C02/037TIPS.pdf). Book id `sarsi`.
//! RSI(Close, 14) with bands 50 +/- K * StdDev(RSI, 14), K = 2: RSI crossing over the lower band = buy next bar at market, crossing under the upper band = sell short next bar at market
//! (always in the market). Lane K1 (3 Dec 2026, Q554 tier A, row A4080). Independent reference authors/conv-1123/K1/q554/sarsi_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "sarsi";
const ID: &str = "sarsi_cross";

const NOTE: &str = "[Declared readings; 3 card-specific unstated choices] The trading rule is the vendor's Traders' Tips code; the article gives none. The article's own settings differ: k = 1.8 and an RSI on simple averages. The Traders' Tips page (V24:2) prints the TradeStation strategy '_SelfAdjRSI' (inputs Length 14, K 2) for Sepiashvili's self-adjusting RSI: MyRSI = RSI(Close, Length); KSDMyRSI = K * StdDev(MyRSI, Length); OverBought = 50 + KSDMyRSI; OverSold = 50 - KSDMyRSI; 'if MyRSI crosses over OverSold then Buy next bar market; if MyRSI crosses under OverBought then Sell short next bar at market' (always in the market). Orders fill at the next bar's open. Choices: (1) RSI uses Wilder smoothing seeded with the simple average of the first Length changes; (2) StdDev is the population standard deviation of the last Length RSI values (TradeStation's StdDev); (3) a cross = above the band now and at or below it on the bar before (the bands of each bar), the first signal once both bars have a band, and a signal on the last bar is not traded. Run on actual stocks (US S&P 500 and NSE Nifty 50 baskets).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Self-adjusting RSI (Sepiashvili): buy when RSI crosses over 50 - 2 sigma, sell short when it crosses under 50 + 2 sigma, next open", group: "Sepiashvili · Self-adjusting RSI (S&C V24:2)", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|OverBought = 50 + K * StdDev(RSI(Close, Length), Length); OverSold = 50 - K * StdDev(RSI(Close, Length), Length); Length 14, K 2",
            "E|\"if MyRSI crosses over OverSold then Buy next bar market; if MyRSI crosses under OverBought then Sell short next bar at market\"",
            "X|No separate exit: the opposite cross reverses the position at the next open"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("sarsi_cross", "Self-adjusting RSI cross", "RSI against its own sigma bands")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("length", "Length of the RSI and of the standard deviation (printed 14)", 14., 5., 50., 1.), p("k", "K: multiplier of the RSI standard deviation (printed 2)", 2., 0.5, 4., 0.1)])
}

pub fn rsi(c: &[f64], n: usize) -> Vec<f64> {
    let mut o = vec![f64::NAN; c.len()];
    if c.len() <= n { return o; }
    let (mut au, mut ad) = (0.0, 0.0);
    for i in 1..=n { let d = c[i] - c[i - 1]; au += d.max(0.0); ad += (-d).max(0.0); }
    au /= n as f64; ad /= n as f64;
    o[n] = if ad == 0.0 { 100.0 } else { 100.0 - 100.0 / (1.0 + au / ad) };
    for i in n + 1..c.len() { let d = c[i] - c[i - 1]; au = (au * (n as f64 - 1.0) + d.max(0.0)) / n as f64; ad = (ad * (n as f64 - 1.0) + (-d).max(0.0)) / n as f64; o[i] = if ad == 0.0 { 100.0 } else { 100.0 - 100.0 / (1.0 + au / ad) }; }
    o
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (n, k) = (g("length", 14.).round() as usize, g("k", 2.));
    let m = x.c.len();
    let r = rsi(&x.c, n);
    let mut lo = vec![f64::NAN; m];
    let mut hi = vec![f64::NAN; m];
    for t in 2 * n - 1..m {
        let w = &r[t + 1 - n..=t];
        let mean = w.iter().sum::<f64>() / n as f64;
        let sd = (w.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / n as f64).sqrt();
        lo[t] = 50.0 - k * sd; hi[t] = 50.0 + k * sd;
    }
    let mut out = Vec::new();
    let mut cur: Option<(f64, usize)> = None;
    for t in from.max(2 * n)..to {
        let up = r[t] > lo[t] && r[t - 1] <= lo[t - 1];
        let dn = r[t] < hi[t] && r[t - 1] >= hi[t - 1];
        let d = if up { 1.0 } else if dn { -1.0 } else { continue };
        let f = t + 1;
        if let Some((cd, e)) = cur { if cd == d { continue; } out.push(Trade { dir: cd, legs: vec![Leg { i: e, px: x.o[e], w: 1.0 }], exit_i: f, exit_px: x.o[f], reason: "Reversal".into(), entry_kind: "open", signal_i: t, open: false, exits: vec![] }); }
        cur = Some((d, f));
    }
    if let Some((d, e)) = cur { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: x.o[e], w: 1.0 }], exit_i: to, exit_px: x.c[to], reason: "open".into(), entry_kind: "open", signal_i: e - 1, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sarsi_alternates() {
        let r = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5);
        for w in t.windows(2) { assert!(w[1].dir == -w[0].dir && w[1].legs[0].i == w[0].exit_i); }
    }
}
