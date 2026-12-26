//! John Ehlers, "Modeling the market" (Stocks & Commodities V24:8, Aug 2006), as the TradeStation strategy 'Ehlers-InstTrend' printed in the issue's Traders' Tips (pp.72-80;
//! research share Trading Knowledge I/Stocks & Commodities DVD 11.26/VOLUMES/V24/C08/158TIPS.pdf). Book id `ehitl`.
//! ITrend = SMA(MedianPrice, 20) + 0.5 * SmoothMom, Mom = Price - Price[19], SmoothMom = (Mom + 2 Mom[1] + 2 Mom[2] + Mom[3]) / 6; ITrend crossing over ITrend[2] = buy next bar at
//! market, crossing under = sell short next bar at market (always in the market). Lane K1 (3 Dec 2026, Q554 tier A, row A4201). Independent reference authors/conv-1123/K1/q554/ehitl_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "ehitl";
const ID: &str = "ehitl_cross";

const NOTE: &str = "[Declared readings; 3 card-specific unstated choices] The Traders' Tips page (V24:8) prints the TradeStation strategy 'Ehlers-InstTrend' for Ehlers' instantaneous trendline: inputs Price = MedianPrice ((High + Low) / 2), Length 20, Delay 2; SMA = Average(Price, Length); Mom = Momentum(Price, Length - 1) = Price - Price[Length - 1]; SmoothMom = (Mom + 2 * Mom[1] + 2 * Mom[2] + Mom[3]) / 6; ITrend = SMA + 0.5 * SmoothMom; 'if ITrend crosses over ITrend[Delay] then Buy next bar market, else if ITrend crosses under ITrend[Delay] then Sell short next bar at market' (always in the market; the sample chart is described as trades 'generated ... by crosses of instantaneous trend and its two-bar delay line'). Orders fill at the next bar's open. Choices: (1) a cross over = ITrend above ITrend[Delay] on this bar and at or below it on the bar before (the EasyLanguage crosses over); (2) the first signal is taken once ITrend and ITrend[Delay] both exist (bar Length + 4 + Delay); (3) a signal on the last bar has no next bar and is not traded. Run on actual stocks (US S&P 500 and NSE Nifty 50 baskets). The trading rule here is the code of the vendor's Traders' Tips, not the author's advice (R4 #983).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Ehlers instantaneous trendline: stop and reverse when ITrend crosses its 2-bar delay, next open", group: "Ehlers · Instantaneous trendline (S&C V24:8)", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|ITrend = Average(Price, 20) + 0.5 * SmoothMom; Mom = Momentum(Price, 19); SmoothMom = (Mom + 2 Mom[1] + 2 Mom[2] + Mom[3]) / 6; Price = MedianPrice",
            "E|\"if ITrend crosses over ITrend[Delay] then Buy next bar market else if ITrend crosses under ITrend[Delay] then Sell short next bar at market\" (Delay 2)",
            "X|No separate exit: the opposite cross reverses the position at the next open"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("ehitl_cross", "Ehlers instantaneous trendline cross", "ITrend against its delay")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("length", "Length of the average and the momentum (printed 20)", 20., 8., 60., 1.), p("delay", "Delay: bars back of the line ITrend crosses (printed 2)", 2., 1., 6., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (len, dl) = (g("length", 20.).round() as usize, g("delay", 2.).round() as usize);
    let n = x.c.len();
    let pr: Vec<f64> = (0..n).map(|i| (x.h[i] + x.l[i]) / 2.).collect();
    let first = len + 3 + dl; // Mom needs Length - 1 back, SmoothMom 3 more, ITrend[Delay] Delay more
    let mut it = vec![f64::NAN; n];
    for t in len + 2..n {
        let sma = pr[t + 1 - len..=t].iter().sum::<f64>() / len as f64;
        let m = |k: usize| pr[k] - pr[k - (len - 1)];
        it[t] = sma + 0.5 * (m(t) + 2. * m(t - 1) + 2. * m(t - 2) + m(t - 3)) / 6.;
    }
    let mut out = Vec::new();
    let mut cur: Option<(f64, usize)> = None;
    for t in from.max(first + 1)..to {
        let up = it[t] > it[t - dl] && it[t - 1] <= it[t - 1 - dl];
        let dn = it[t] < it[t - dl] && it[t - 1] >= it[t - 1 - dl];
        let d = if up { 1.0 } else if dn { -1.0 } else { continue };
        let f = t + 1; // next bar's open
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
    fn ehitl_alternates() {
        let r = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5);
        for w in t.windows(2) { assert!(w[1].dir == -w[0].dir && w[1].legs[0].i == w[0].exit_i); }
    }
}
