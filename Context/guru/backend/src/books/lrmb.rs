//! Linda Bradford Raschke, "Special Report: The Advance/Decline Market Buster" (book id `lrmb`; catalogue row D012789; research share text layer), the five rules on page 1:
//! (1) a three-day average of NYSE advances minus declines, (2) its three-period RSI (above 70 overbought, below 30 oversold), (3) sell when the RSI downticks from above 70, the RSI change (thrust)
//! is less than 40 and the market is under its 100-day exponential moving average, (4) buy when the RSI upticks from below 30, the uptick is less than 40 and the market is above its 100-day
//! exponential moving average, (5) exit in three days or on a 2 percent stop. The other chapters of the report are the Street Smarts setups (live as the `ss` cards).
//! Lane K3 (15 Dec 2026). Reference authors/conv-1123/K3/lrmb_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "lrmb";
const ID: &str = "lrmb_ad_buster";

const NOTE: &str = "[Declared adaptation (R4 #340/#364) + 4 counted unstated choices (#339/#400)] The book prints the five rules and a performance remark (better than $700 a trade, a small profit on the short side) with no table; run here on the S&P 500 index (SPX) with the vault's NYSE advances and declines (1965-03 to 2020-02), so the printed dollar figure on futures is not compared (R4 #368). The book prints no fill time, so the signal is read at the close and filled at the NEXT OPEN (R4 #469, #373); the same-close fill is the labelled option fill=1, not tradable; SPX opens are real from 2014-01-01 only, so the published results start there (clamp_open, R4 #166). Standard constructions that count as no choice: Wilder's RSI (first averages = simple means of the first three changes of the three-day average, then avg = (2 avg + x) / 3; a bar without breadth data is skipped), the exponential average with alpha 2/(n+1) seeded with the first close, and the intraday 2 percent stop filled at the stop price or at the open when the bar opens through it, tested before the time exit. Counted choices: (1) 'downticks from the 70 level' = the previous RSI was above 70 and today's is lower, the buy is the mirror below 30; (2) the thrust is the size of that one-day RSI change (below 40); (3) 'exit in three days' = the close of the third session after the entry day, as ss_ad_market_buster; the page does not settle whether the entry day counts, so count=1 is the other reading (the earlier default: the third session counting the entry day); the stop is tested from the entry session; (4) signals while a trade is open are ignored; no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Raschke Advance/Decline Market Buster: RSI(3) of the 3-day NYSE A-D average, trend filter, 3-day exit, 2% stop", group: "Raschke · Advance/Decline Market Buster", dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["NYSE_ADV", "NYSE_DECL"], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
        "F|\"Take a three-day average of the advances minus declines on the NYSE. Plot the three-period RSI (Welles Wilder's Relative Strength Index) of it. If the RSI is above 70, it is overbought and when the RSI is 30, it is over-sold.\"",
        "E|\"Sell the market when the RSI downticks from the above 70 level and the RSI change (thrust) is less than 40 and the market today is under its 100-day exponential moving average.\" \"Buy the market when the RSI upticks from the below 30 level and the uptick is less than 40 and the market is trading above its 100-day exponential moving average.\"",
        "X|\"Exit in three days or on a 2 percent stop.\"",
    ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("lrmb", "Advance/Decline Market Buster", "RSI of the A-D average")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("hold", "Exit after N days (3)", 3., 1., 10., 1.), p("stop", "Stop percent (2)", 2., 0.5, 10., 0.5), p("thrust", "Maximum RSI change (40)", 40., 5., 100., 5.), p("ema", "Trend EMA days (100)", 100., 20., 300., 10.), p("fill", "Fill: 0 = next open (default); 1 = fills at the signal close - not tradable", 0., 0., 1., 1.), p("count", "Days counted: 0 = sessions after the entry day (default); 1 = the entry day counts (the page does not say)", 0., 0., 1., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (hold, stop, thrust, ed) = (g("hold", 3.) as usize, g("stop", 2.) / 100., g("thrust", 40.), g("ema", 100.));
    let close_fill = p.get("fill").copied().unwrap_or(0.) >= 0.5; // labelled option: fills at the signal close, not tradable
    let count_entry = p.get("count").copied().unwrap_or(0.) >= 0.5;
    let (Some(adv), Some(dec)) = (x.series("NYSE_ADV"), x.series("NYSE_DECL")) else { return Some(vec![]) };
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let n = c.len();
    let ad3: Vec<f64> = (0..n).map(|i| if i < 2 { f64::NAN } else { (i - 2..=i).map(|k| adv[k] - dec[k]).sum::<f64>() / 3. }).collect();
    // Wilder RSI(3) over the valid bars of the three-day average
    let mut rsi = vec![f64::NAN; n];
    let (mut last, mut cnt, mut sg, mut sl, mut ag, mut al) = (f64::NAN, 0usize, 0., 0., 0., 0.);
    for i in 0..n {
        if ad3[i].is_nan() { continue; }
        if !last.is_nan() {
            let d = ad3[i] - last;
            let (gn, ls) = (d.max(0.), (-d).max(0.));
            cnt += 1;
            if cnt <= 3 { sg += gn; sl += ls; if cnt == 3 { ag = sg / 3.; al = sl / 3.; } } else { ag = (ag * 2. + gn) / 3.; al = (al * 2. + ls) / 3.; }
            if cnt >= 3 { rsi[i] = if ag + al == 0. { 50. } else { 100. * ag / (ag + al) }; }
        }
        last = ad3[i];
    }
    let a = 2. / (ed + 1.);
    let mut ema: Vec<f64> = Vec::with_capacity(n);
    for i in 0..n { ema.push(if i == 0 { c[0] } else { a * c[i] + (1. - a) * ema[i - 1] }); }
    let mut out: Vec<Trade> = Vec::new();
    let mut t = from.max(1);
    while t <= to {
        let (r0, r1) = (rsi[t - 1], rsi[t]);
        let side = if r0.is_nan() || r1.is_nan() { 0. }
            else if r0 > 70. && r1 < r0 && r0 - r1 < thrust && c[t] < ema[t] { -1. }
            else if r0 < 30. && r1 > r0 && r1 - r0 < thrust && c[t] > ema[t] { 1. } else { 0. };
        if side == 0. || t + 1 > to { t += 1; continue; }
        let (e, entry) = if close_fill { (t, c[t]) } else { (t + 1, o[t + 1]) };
        let lvl = entry * (1. - side * stop);
        let last = if count_entry { t + hold } else { e + hold }; // R4 #1240 (7)
        let mut done: Option<(usize, f64, &str)> = None;
        for k in (if close_fill { t + 1 } else { e })..=last.min(to) {
            if k > e && side * (o[k] - lvl) <= 0. { done = Some((k, o[k], "stop (gap)")); break; }
            if side * ((if side > 0. { l[k] } else { h[k] }) - lvl) <= 0. { done = Some((k, lvl, "stop")); break; }
            if k == last { done = Some((k, c[k], "three days")); }
        }
        let (k, px, why, open) = match done { Some((k, px, w)) => (k, px, w, false), None => (to, c[to], "open", true) };
        out.push(Trade { dir: side, legs: vec![Leg { i: e, px: entry, w: 1.0 }], exit_i: k, exit_px: px, reason: why.into(), entry_kind: if close_fill { "close" } else { "open" }, signal_i: t, open, exits: vec![] });
        t = k + 1;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lrmb_without_series_is_empty() {
        let r = super::super::sctraub::tests::bars(300);
        let x = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
    }
}
