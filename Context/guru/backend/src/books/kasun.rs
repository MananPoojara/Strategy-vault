//! Jeffrey Owen Katz and Donna McCormick, "Sunspots and Market Activity" (Stocks & Commodities V15:9, Sept 1997, pp.401-406; research share
//! Trading Knowledge I/Stocks & Commodities DVD 11.26/VOLUMES/V15/C09/SUNSPOT.pdf, text layer, Figure 2 gives the EasyLanguage code). Book id `kasun`.
//! The S&P 500 system: Data2 = the daily sunspot number; a sunspot number above the highest of the previous L1 numbers (and none of the previous five bars was such a
//! breakout) with no position -> sell at market; below the lowest of the previous L1 -> buy at market; exit at market once BarsSinceEntry > L2.
//! Index-only. Needs extra_data/SUNSPOTS.csv (WDC-SILSO daily sunspot number; the US engine holds it, the India engine's extra_data does not: it refuses there).
//! Lane K1 (2 Dec 2026, Q548 row A2242). Independent reference authors/conv-1123/K1/q548/kasun_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "kasun";
const ID: &str = "kasun_sunspot";
const SPOTS: &str = "SUNSPOTS";

const NOTE: &str = "[Declared readings; 4 card-specific unstated choices] The article (V15:9 pp.401-406) prints the EasyLanguage code (Figure 2): Value1 = Highest(Data2 close, L1)[1]; Value2 = 1 when the sunspot number is above Value1; Value3 = Lowest(...)[1]; Value4 = 1 when it is below Value3; sell at market when Highest(Value2, 5)[1] = 0, Value2 = 1 and MarketPosition = 0; buy at market on the Value4 mirror; ExitLong / ExitShort at market when BarsSinceEntry(0) > L2. The text: best in-sample values L1 = 40 and L2 = 5 (stepped 5-50 and 5-15, 1 Jan 1984 to 1 Jan 1993), a fixed $1,000 money-management stop on the S&P 500 future; the code's own Inputs are L1(20), L2(10). Choices: (1) defaults are the printed best values L1 = 40, L2 = 5 (p.ratio of the text), the code's inputs 20 / 10 are one parameter step away; (2) publication lag (R4 #374): SILSO publishes a day's count the day after, so the default acts on the count of the PREVIOUS bar (p.lag = 1); p.lag = 0 is the article's same-day mapping, 'not available in real time'; (3) 'At Market' is the open of the bar after the signal bar and BarsSinceEntry(0) > L2 is read as in TradeStation (0 on the entry bar): the exit order is given at the close of the bar L2 + 1 bars after the entry bar and filled at the next open, so the position is held L2 + 2 bars from its entry open (the text says 'hold it for L2 days', the printed code is followed); (4) the $1,000 stop is a futures-contract amount and is not applied to an index series. The sunspot value is the one dated on the bar's date (weekend counts are not used: Data2 aligned to the tradable's bars, as a TradeStation multi-data chart). Index-only: run on SPX / NDX / DJI and US index ETFs where the series is held; the India engine has no SUNSPOTS file, so it refuses there.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Katz Sunspot System: sell an index when the sunspot number spikes above its L1-bar high, buy when it drops below its low, out after L2 bars", group: "Katz · Sunspots and Market Activity", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[SPOTS], book: BOOK,
        rules: &[
            "F|\"If the current sunspot number is greater than the highest of the last L1 sunspot numbers and the previous five sunspot numbers are all lower than their respective L1 sunspot numbers, and no position is being held currently, then we go short. Conversely, if ... less than the lowest ... then we go long\" (Figure 2 caption)",
            "E|EasyLanguage: Value1 = Highest(C Of Data2, L1)[1]; Value2 = 1 if C Of Data2 > Value1; If Highest(Value2, 5)[1] = 0 And Value2 = 1 And MarketPosition = 0 Then Sell At Market; the Value3 / Value4 mirror Buy At Market",
            "X|\"If MarketPosition > 0 And BarsSinceEntry(0) > L2 Then ExitLong At Market\" (and the short mirror); best in-sample L1 = 40, L2 = 5"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("kasun_sunspot", "Katz sunspot system", "sunspot-number breakout")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("l1", "L1: lookback of the sunspot-number high / low (printed best 40; the code's input 20)", 40., 5., 50., 5.), p("l2", "L2: BarsSinceEntry the exit waits for (printed best 5; the code's input 10)", 5., 5., 15., 5.), p("lag", "Bars the sunspot count is delayed: 1 = published the next day (default), 0 = the article's same-day count", 1., 0., 2., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (l1, l2, lag) = (g("l1", 40.).round() as usize, g("l2", 5.).round() as usize, g("lag", 1.).round() as usize);
    let Some(sp) = x.series(SPOTS) else { return Some(vec![]) };
    let (o, c) = (&x.o, &x.c);
    let n = c.len();
    let s: Vec<f64> = (0..n).map(|t| if t >= lag { sp[t - lag] } else { f64::NAN }).collect();
    // Value2 / Value4 on every bar (TradeStation computes them whether or not a position is open)
    let (mut v2, mut v4) = (vec![false; n], vec![false; n]);
    for t in l1..n {
        let w = &s[t - l1..t];
        if !s[t].is_finite() || w.iter().any(|v| !v.is_finite()) { continue; }
        v2[t] = s[t] > w.iter().cloned().fold(f64::MIN, f64::max);
        v4[t] = s[t] < w.iter().cloned().fold(f64::MAX, f64::min);
    }
    let mut out: Vec<Trade> = Vec::new();
    let mut b = from.max(l1 + 6);
    while b + 1 <= to {
        let short = v2[b] && !v2[b - 5..b].iter().any(|v| *v);
        let long = v4[b] && !v4[b - 5..b].iter().any(|v| *v);
        if !(short || long) { b += 1; continue; }
        let d = if short { -1.0 } else { 1.0 };
        let e = b + 1;
        let xo = e + l2 + 2; // order given at the close of bar e + l2 + 1, filled at the next open
        let (xi, xp, open) = if xo <= to { (xo, o[xo], false) } else { (to, c[to], true) };
        out.push(Trade { dir: d, legs: vec![Leg { i: e, px: o[e], w: 1.0 }], exit_i: xi, exit_px: xp, reason: if open { "open".into() } else { "BarsSinceEntry > L2".into() }, entry_kind: "open", signal_i: b, open, exits: vec![] });
        if open { break; }
        b = xi; // flat again at the close of the exit bar
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kasun_orders_are_sane() {
        let r = super::super::sctraub::tests::bars(3000);
        let mut x = Ctx::new(&r, &r, &[]);
        let sun: Vec<f64> = (0..r.len()).map(|i| 50. + 40. * ((i as f64) / 37.).sin() + if i % 211 == 0 { 60. } else { 0. }).collect();
        x.extra.insert(SPOTS.to_string(), sun);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty());
        for z in &t { assert!(z.exit_i >= z.legs[0].i); }
        for w in t.windows(2) { assert!(w[1].legs[0].i > w[0].exit_i - 1); }
    }
}
