//! Bysshe, "Trading the 10 O'clock Bulls" (research share copy D001227), the 10 O'clock Bulls method, Ch.5 and Ch.7, pp.35, 43-44, 54, 60-61: after the 30-minute opening range, buy the first break above the opening-range high when the stock is up on the day, the opening range traded on heavy volume and the daily trend is up.
//! "The objective is to buy the stock as soon as it breaks the OR high. ... your risk is defined by the low of the last swing prior to the breakout" and "your maximum risk point for an OR breakout is the low of the OR" (p.35); "The daily trend should be positive. Both the 20-day and the 50-day moving averages are positively sloped and the stock is trading above the 20-day moving average. The stock is trading above the prior day's high" (p.44); "the stock must be trading higher than the prior day's close ... at least 100% greater-than-average volume during the 30-minute OR" compared with "the 30-day average volume for the current 30-minute period" (p.54, 60).
//! Book id `bytob`. Lane K5 (16 Dec 2026): 5-minute NIFTY 50 / NIFTYBANK futures bars (helper books::k4x), a labelled R4 #340 adaptation of a single-stock US rule. Independent reference authors/conv-1214/k5/bytob/bytob_ref.py.
use super::k4x::fut_bars;
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "bytob";
pub const ID: &str = "bytob_ten_oclock_bulls";

const NOTE: &str = "[Declared adaptation, R4 #340 (a US single-stock rule run on index futures minute bars); unverified; EMAs, ATR, prior highs and daily closes are read from the unadjusted FUT1 series across contract rolls, labelled] Long only. The opening range (OR) is the first 30 minutes of the session (six 5-minute bars). After it, buy the first break one tick (0.05) above the OR high, filled at that level or at the open when a bar opens above it, if: the close of the OR period is above the prior session's close; the OR volume is at least twice (param vol, '100% greater than average') its average over the previous 30 sessions; the 20-day and 50-day averages of the daily close are both rising (read at the prior session's close against the session before) and the OR-period close is above the 20-day average; and the entry level is above the prior session's high. The stop is the low of the last 3-bar swing low before the breakout bar, never lower than the OR low (the book's maximum risk point). 4 unstated choices (R4 #339), each a labelled reading: (1) winners have no stated exit, so the position is closed at the last bar's close of the session (day trade); (2) the swing low is a 3-bar swing on the 5-minute bars (a bar with a lower low than the bars before and after it), bars of the OR included, and the OR low when none exists; (3) 'positively sloped' is today's value above the one before; (4) the volume threshold is twice the average (the scan's 100% greater), not the 200% the author prefers to focus on (param vol). The daily closes, highs and the 30-day volume average come from the futures minute bars themselves (the futures price domain), a touched stop fills at the stop or at the open when the bar opens through it, and the stop works from the bar after the entry bar. At most one trade a day. The book gives worked single-stock trades only (QLGC, AVID, LEXR, GTK, SEBL), no statistics, so no result is reproduced.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "10 O'clock Bulls: buy the first break of the 30-minute opening-range high on an up day with heavy opening volume and a rising daily trend (5-minute NIFTY / BANKNIFTY futures)", group: "Trading the 10 O'clock Bulls", session: 0,
        dir: "Long", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &["F|\"the stock must be trading higher than the prior day's close. Second, the stock must have had at least 100% greater-than-average volume during the 30-minute OR\" (p.60); \"The daily trend should be positive. Both the 20-day and the 50-day moving averages are positively sloped and the stock is trading above the 20-day moving average. The stock is trading above the prior day's high\" (p.44)",
            "E|\"The objective is to buy the stock as soon as it breaks the OR high\" (p.35); \"monitor them for a breakout above the OR high. ... Do not trade them until they break out\" (p.61)",
            "X|\"your risk is defined by the low of the last swing prior to the breakout\"; \"your maximum risk point for an OR breakout is the low of the OR\" (p.35); winners: no stated exit, read as the session close"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((ID, "10 O'clock Bulls", "5-minute NIFTY / BANKNIFTY futures")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == ID).then(|| vec![p("vol", "Opening-range volume as a multiple of its 30-session average (printed 100% greater = 2)", 2., 1., 5., 0.25), p("tick", "Tick above the OR high (NIFTY futures 0.05)", 0.05, 0.01, 1., 0.01)])
}
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || to >= x.c.len() || from > to { return None; }
    let g = |k: &str| *p.get(k).unwrap_or(&params(id).unwrap().iter().find(|d| d.key == k).unwrap().def);
    let (vmul, tick) = (g("vol"), g("tick"));
    let Some(fb) = fut_bars(x, from, to, 5) else { return Some(vec![]) };
    let n = fb.c.len();
    // sessions: (first bar, last bar)
    let mut ss: Vec<(usize, usize)> = vec![];
    let mut s = 0;
    while s < n { let mut e = s; while e + 1 < n && fb.day[e + 1] == fb.day[s] { e += 1; } ss.push((s, e)); s = e + 1; }
    let close: Vec<f64> = ss.iter().map(|&(_, e)| fb.c[e]).collect();
    let high: Vec<f64> = ss.iter().map(|&(a, e)| fb.h[a..=e].iter().cloned().fold(f64::MIN, f64::max)).collect();
    let orv: Vec<f64> = ss.iter().map(|&(a, e)| if e >= a + 5 { fb.v[a..a + 6].iter().sum() } else { f64::NAN }).collect();
    let sma = |i: usize, k: usize| close[i + 1 - k..=i].iter().sum::<f64>() / k as f64;
    let mut out = vec![];
    for (i, &(a, e)) in ss.iter().enumerate() {
        if i < 51 || e < a + 6 { continue; }
        let (orh, orl) = (fb.h[a..a + 6].iter().cloned().fold(f64::MIN, f64::max), fb.l[a..a + 6].iter().cloned().fold(f64::MAX, f64::min));
        let avg = orv[i - 30..i].iter().sum::<f64>() / 30.0;
        if !(avg > 0.0) || !(orv[i] >= vmul * avg) { continue; }
        let c1 = close[i - 1];
        let (s20, s20p, s50, s50p) = (sma(i - 1, 20), sma(i - 2, 20), sma(i - 1, 50), sma(i - 2, 50));
        let level = orh + tick;
        if !(fb.c[a + 5] > c1 && s20 > s20p && s50 > s50p && fb.c[a + 5] > s20 && level > high[i - 1]) { continue; }
        let Some(j) = (a + 6..=e).find(|&j| fb.h[j] >= level) else { continue };
        let fill = fb.o[j].max(level);
        let swing = (a + 1..j.saturating_sub(1)).rev().find(|&k| fb.l[k] < fb.l[k - 1] && fb.l[k] < fb.l[k + 1]).map(|k| fb.l[k]);
        let stop = swing.map_or(orl, |v| v.max(orl));
        let (mut xp, mut why) = (fb.c[e], "end of day");
        let mut xk = e;
        for k in j + 1..=e { if fb.l[k] <= stop { xp = fb.o[k].min(stop); why = "stop"; xk = k; break; } }
        out.push(fb.emit(crate::intraday::day_trade(1.0, fb.day[a], fill, fb.day[a], xp, why, "stop", false), j, false, xk, why == "end of day"));
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn params_defaults() {
        let d: Vec<f64> = params(ID).unwrap().iter().map(|p| p.def).collect();
        assert_eq!(d, vec![2., 0.05]);
        assert!(params("x").is_none());
    }
}
