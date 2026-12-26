//! Kaplan, "The Forex Miracle" (research share copy D044501, fxmir.pdf), System 2, pdf pp.46-49, worked examples pp.50-60: daily bar chart with a 14-day EMA and Heiken Ashi bars.
//! "SHORT TRADES 1. Two consecutive red bars 2. EMA is pointing down 3. First red bar, price crosses EMA and closes below it. Wait for price on the 2nd bar to break first bars low and enter. LONG TRADE 1. Two consecutive white bars 2. EMA should be pointing up 3. First white bar, price crosses EMA and closes above it. Wait for price on the 2nd bar to break first bars high and enter. Stop loss should be 100 pips from entry" (p.49).
//! Book id `fxmir`. Lane K5 (17 Dec 2026). Norgate continuous euro FX (&6E, EUR/USD), British pound (&6B, GBP/USD) and Australian dollar (&6A, AUD/USD) futures, three of the book's four example pairs (futures.rs CARDS_K5FX; USD/CHF has no exact futures series, the Swiss franc future being CHF per USD inverted). Independent reference authors/conv-1214/k5/fxmir/fxmir_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const BOOK: &str = "fxmir";
pub const ID: &str = "fxmir_ha_ema14";
pub fn reviewed(id: &str) -> bool { id == ID }

const NOTE: &str = "[Printed rule on futures stand-ins; unverified] The book trades the spot USD pairs (EUR/USD, GBP/USD, AUD/USD in the examples) on daily bar charts; the Norgate continuous currency futures stand in for the pairs, a pip being 0.0001 of the futures price. Long: the first white Heiken Ashi bar after a non-white one (white = Heiken Ashi close above its open), the 14-day EMA of the closes rising, the bar's low at or below the EMA and its close above it (price crossed the EMA and closed above); buy stop at that bar's high, taken on the next bar only. Short: the mirror (first red bar, falling EMA, high at or above the EMA, close below). Stop 100 pips from the entry. 4 unstated choices (R4 #339), each a labelled reading: (1) the profit target is not in the rules, the worked examples take 100, 150 and 200 pips: 100 pips (1R) by default (params stop, tgt); (2) 'EMA pointing up / down' is the EMA of the signal bar above / below the EMA of the bar before; (3) 'first white (red) bar' of the two consecutive bars is the signal bar being white (red) while the bar before it is not (the colour is the Heiken Ashi colour and the EMA and cross test use the real prices, as the p.46 chart setup states, so that is not a choice); (4) the 'two consecutive bars' condition cannot be known before the entry bar closes, so the second bar is not tested (no look-ahead): the stop order for the bar after the signal bar is the whole rule, and the window is that one bar (the book's first example enters on the third bar after the second failed to break out, p.50, not coded). Fills: the entry at the stop level or at the open when the bar opens through it; the stop and target are watched from the entry bar on, the stop first when one bar reaches both, a bar that opens through a level fills at its open; one position at a time (the book states no overnight rule, so positions are held across nights), an open trade at the data end is marked at the last close. System 1 of the book (15-minute 14:00-16:00 GMT range breakout) needs intraday spot FX and is not coded. The examples give no trade list or statistics, so no result is reproduced.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Forex Miracle System 2: first white (red) Heiken Ashi bar crossing the 14-day EMA, stop order beyond its high (low) on the next bar, 100 pip stop", group: "The Forex Miracle · System 2", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"1. Two consecutive white bars 2. EMA should be pointing up 3. First white bar, price crosses EMA and closes above it\" (p.49); \"Charts: Daily, bar charts - 14 day EMA - Heiken Ashi (standard settings)\" (p.46)",
            "E|\"Wait for price on the 2nd bar to break first bars high and enter\"; short: \"break first bars low\" (p.49)",
            "X|\"Stop loss should be 100 pips from entry\" (p.49); the profit target is not in the rules, the worked examples take 100 to 200 pips (pp.50-60)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some((ID, "Forex Miracle System 2", "Heiken Ashi + 14 EMA")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    reviewed(id).then(|| vec![ParamDef { key: "stop", label: "Stop, pips of 0.0001 (printed 100)", def: 100., min: 10., max: 500., step: 10. }, ParamDef { key: "tgt", label: "Profit target, pips (not printed; examples 100 to 200)", def: 100., min: 10., max: 500., step: 10. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str| p.get(k).copied().filter(|v| v.is_finite() && *v > 0.).unwrap_or_else(|| params(id).unwrap().iter().find(|d| d.key == k).unwrap().def) * 0.0001;
    let (stp, tgt) = (g("stop"), g("tgt"));
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let n = c.len();
    let (mut hao, mut hac, mut white, mut ema) = (vec![0.; n], vec![0.; n], vec![false; n], vec![0.; n]);
    for i in 0..n {
        hac[i] = (o[i] + h[i] + l[i] + c[i]) / 4.;
        hao[i] = if i == 0 { (o[0] + c[0]) / 2. } else { (hao[i - 1] + hac[i - 1]) / 2. };
        white[i] = hac[i] > hao[i];
        ema[i] = if i == 0 { c[0] } else { ema[i - 1] + (c[i] - ema[i - 1]) * 2. / 15. };
    }
    let red = |i: usize| hac[i] < hao[i];
    let mut out = vec![];
    let mut last_exit = 0usize;
    for a in 1..to {
        let b = a + 1;
        if b <= last_exit || b < from { continue; }
        let long = white[a] && !white[a - 1] && ema[a] > ema[a - 1] && l[a] <= ema[a] && c[a] > ema[a];
        let short = red(a) && !red(a - 1) && ema[a] < ema[a - 1] && h[a] >= ema[a] && c[a] < ema[a];
        let d = if long { 1. } else if short { -1. } else { continue };
        let lvl = if d > 0. { h[a] } else { l[a] };
        if !(if d > 0. { h[b] >= lvl } else { l[b] <= lvl }) { continue; }
        let fill = if d > 0. { o[b].max(lvl) } else { o[b].min(lvl) };
        let (sl, tp) = (fill - d * stp, fill + d * tgt);
        let mut ex = None;
        for j in b..=to {
            let (s_hit, t_hit) = if d > 0. { (l[j] <= sl, h[j] >= tp) } else { (h[j] >= sl, l[j] <= tp) };
            if s_hit && !(j > b && d * (o[j] - tp) >= 0.) { let px = if j > b && (if d > 0. { o[j] <= sl } else { o[j] >= sl }) { o[j] } else { sl }; ex = Some((j, px, "stop", false)); break; }
            if t_hit { let px = if j > b && (if d > 0. { o[j] >= tp } else { o[j] <= tp }) { o[j] } else { tp }; ex = Some((j, px, "target", false)); break; }
        }
        let (xi, xp, why, open) = ex.unwrap_or((to, c[to], "open", true));
        out.push(mk(d, b, fill, "stop", xi, xp, why, open, a));
        last_exit = xi;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn trades_both_sides_with_stop_or_target() {
        let c: Vec<f64> = (0..1200).map(|i| 1.2 + 0.08 * (i as f64 / 40.).sin() + 0.01 * (i as f64 / 3.1).cos()).collect();
        let r: Vec<Row> = c.iter().enumerate().map(|(i, &v)| Row { ticker: "T".into(), date: format!("{}", i), open: v - 0.002, high: v + 0.006, low: v - 0.007, close: v, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5 && t.iter().any(|z| z.dir == 1.) && t.iter().any(|z| z.dir == -1.));
        assert!(t.iter().all(|z| z.reason == "stop" || z.reason == "target" || z.reason == "open"));
        assert!(run("fxmir_x", &x, 0, 5, &Params::new()).is_none());
        assert_eq!(params(ID).unwrap().iter().map(|p| p.def).collect::<Vec<_>>(), vec![100., 100.]);
    }
}
