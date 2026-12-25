//! John F. Ehlers, "Cycle Analytics for Traders: Advanced Technical Trading Concepts" (Wiley 2013; catalogue row D080833; book id `ehcat`), Chapter 7 (the roofing filter and the modified Stochastic, Code Listing 7-4) and
//! Chapter 17 "Swing-Trading Strategies", "Anticipating the Turning Point": "the Stochastic indicator anticipation of the turning point trading rule would be 'make a long position trade when the oscillator crosses below 20
//! percent, and reverse to a short position trade when the oscillator crosses above 80 percent'", with the two-pole Stochastic of Chapter 7 on 10 years of S&P futures, the 10-bar period 'selected for demonstration purposes', no stop,
//! entry the day after the signal. Lane K3 (19 Dec 2026, TA category). Reference authors/conv-1123/K3/ehcat/ehcat_ref.py (an own transcription of the EasyLanguage code).
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "ehcat";
const ID: &str = "ehcat_stoch_anticipation";

const NOTE: &str = "[Declared adaptation (R4 #340/#364) + 3 counted unstated readings (#339/#400)] Printed (Ch.7 Code Listing 7-4 and Ch.17 pp.112-113): the modified Stochastic: a two-pole high-pass filter that removes periods longer than 48 bars (alpha1 = (cos(.707 x 360/48) + sin(.707 x 360/48) - 1)/cos(.707 x 360/48), HP = (1 - alpha1/2)^2 (C - 2 C[1] + C[2]) + 2 (1 - alpha1) HP[1] - (1 - alpha1)^2 HP[2]), a Super Smoother of 10 bars (a1 = exp(-1.414 pi/10), b1 = 2 a1 cos(1.414 x 180/10), c2 = b1, c3 = -a1^2, c1 = 1 - c2 - c3, Filt = c1 (HP + HP[1])/2 + c2 Filt[1] + c3 Filt[2]), the Stochastic of Filt over Length bars, smoothed again with the same Super Smoother (MyStochastic). The anticipation rule: make a long position trade when the oscillator crosses below 20 percent and reverse to a short position when it crosses above 80 percent, the entry made the day after the signal, Length 10 'selected for demonstration purposes', no stop-loss, 'not intended to be a complete trading system'. The book shows the equity curve on 10 years of S&P futures (Figure 17.2) and prints no number, so nothing is compared. Run on the Norgate S&P continuous futures (back-adjusted daily bars). Unstated, three readings: (1) the entry is the open of the bar after the signal bar (the book says only the day after the signal); (2) the position starts flat and the first cross below 20 percent (long) or above 80 percent (short) opens it, and the position is then always in the market; (3) the filter recursion starts at the first bar with zero history and the first 100 bars give no signal (the high-pass filter needs a warm-up). Printed and therefore not readings: Length 10 is the demonstration length of Chapter 17 (the default Length in Code Listing 7-4 is 20, option p.len) and the 20 and 80 percent levels; one unit and no costs are scope. The cycle-measurement chapters (dominant cycle, MESA, band-pass) are not coded. The same daily rule also runs on the admitted index, ETF and stock markets as a declared adaptation (R4 #893 (7)).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Ehlers two-pole Stochastic: anticipate the turning point, long below 20 percent, reverse short above 80 percent", group: "Ehlers · Cycle Analytics", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|Roofing filter (48-bar two-pole high-pass, 10-bar Super Smoother) then the Stochastic of Filt over Length bars (10), smoothed with the Super Smoother (Ch.7, Code Listing 7-4)",
            "E|\"make a long position trade when the oscillator crosses below 20 percent, and reverse to a short position trade when the oscillator crosses above 80 percent\" (Ch.17, Anticipating the Turning Point)",
            "X|The trade is reversed by the opposite crossing; \"we cannot make a trade entry until the day after the signals are given\"; no stop-loss (Ch.17)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("ehcat_stoch_anticipation", "Two-pole Stochastic anticipation", "cross below 20 percent long, above 80 percent short")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("len", "Stochastic length (printed 10 for the demonstration)", 10., 3., 40., 1.), p("lo", "Long below this percent (printed 20)", 20., 5., 45., 1.), p("hi", "Short above this percent (printed 80)", 80., 55., 95., 1.)])
}

/// the modified Stochastic of Code Listing 7-4, 0..1
pub fn my_stochastic(c: &[f64], len: usize) -> Vec<f64> {
    let n = c.len();
    let deg = |x: f64| x.to_radians();
    let alpha1 = ((deg(0.707 * 360.0 / 48.0)).cos() + (deg(0.707 * 360.0 / 48.0)).sin() - 1.0) / (deg(0.707 * 360.0 / 48.0)).cos();
    let a1 = (-1.414 * std::f64::consts::PI / 10.0).exp();
    let b1 = 2.0 * a1 * deg(1.414 * 180.0 / 10.0).cos();
    let (c2, c3) = (b1, -a1 * a1);
    let c1 = 1.0 - c2 - c3;
    let (mut hp, mut filt, mut stoc, mut my) = (vec![0.0; n], vec![0.0; n], vec![0.0; n], vec![0.0; n]);
    let g = |v: &Vec<f64>, i: usize, k: usize| if i >= k { v[i - k] } else { 0.0 };
    for i in 0..n {
        let (c1p, c2p) = (if i >= 1 { c[i - 1] } else { c[i] }, if i >= 2 { c[i - 2] } else { c[0] });
        hp[i] = (1.0 - alpha1 / 2.0).powi(2) * (c[i] - 2.0 * c1p + c2p) + 2.0 * (1.0 - alpha1) * g(&hp, i, 1) - (1.0 - alpha1).powi(2) * g(&hp, i, 2);
        filt[i] = c1 * (hp[i] + g(&hp, i, 1)) / 2.0 + c2 * g(&filt, i, 1) + c3 * g(&filt, i, 2);
        let (mut hi, mut lo) = (filt[i], filt[i]);
        for k in 0..len { let v = g(&filt, i, k); if v > hi { hi = v; } if v < lo { lo = v; } }
        stoc[i] = if hi > lo { (filt[i] - lo) / (hi - lo) } else { 0.0 };
        my[i] = c1 * (stoc[i] + g(&stoc, i, 1)) / 2.0 + c2 * g(&my, i, 1) + c3 * g(&my, i, 2);
    }
    my
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (len, lo, hi) = (g("len", 10.).round().max(2.) as usize, g("lo", 20.) / 100.0, g("hi", 80.) / 100.0);
    let m = my_stochastic(&x.c, len);
    let warm = from.max(100);
    let mut out: Vec<Trade> = Vec::new();
    let mut pos: Option<(f64, usize)> = None; // dir, entry bar
    let mk = |d: f64, e: usize, t: usize, why: &str, open: bool| Trade { dir: d, legs: vec![Leg { i: e, px: x.o[e], w: 1.0 }], exit_i: t, exit_px: if open { x.c[t] } else { x.o[t] }, reason: why.into(), entry_kind: "open", signal_i: e - 1, open, exits: vec![] };
    for i in warm + 1..to {
        let sig = if m[i] < lo && m[i - 1] >= lo { 1.0 } else if m[i] > hi && m[i - 1] <= hi { -1.0 } else { 0.0 };
        if sig == 0.0 { continue; }
        let b = i + 1; // the open of the next bar
        match pos { Some((d, e)) if d == sig => { let _ = e; } Some((d, e)) => { out.push(mk(d, e, b, "reversed by the opposite crossing", false)); pos = Some((sig, b)); } None => pos = Some((sig, b)) }
    }
    if let Some((d, e)) = pos { out.push(mk(d, e, to, "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn stochastic_stays_in_range_and_the_rule_reverses() {
        let r: Vec<Row> = (0..600).map(|i| { let v = 100.0 + 10.0 * (i as f64 * 0.35).sin() + 0.02 * i as f64; Row { ticker: "T".into(), date: format!("{:04}-{:02}-{:02}", 2000 + i / 336, 1 + (i / 28) % 12, 1 + i % 28), open: v, high: v + 1., low: v - 1., close: v, volume: None } }).collect();
        let c: Vec<f64> = r.iter().map(|x| x.close).collect();
        let m = my_stochastic(&c, 10);
        assert!(m.iter().skip(60).all(|v| *v > -0.6 && *v < 1.6));
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() >= 3 && t.windows(2).all(|w| w[0].dir != w[1].dir && w[1].legs[0].i == w[0].exit_i));
        assert!(run("x", &x, 0, 5, &Params::new()).is_none());
    }
}
