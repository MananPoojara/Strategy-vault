//! Lawrence G. McMillan, seminar slides 'McMillan NYSE Oscillator, A Short-Term Trading Indicator' (research share Trading Courses,Seminars,Videos, New Option Strategies Course manual, 'Trading Systems' section).
//! M = 0.9 M + 0.1 (NYSE advances - declines); sell when M falls below 180 after having been above 200, buy when it rises above -180 after having been below -200; stop when the alert repeats.
//! Book id `mcnyo`. Lane K1 (Q565 sample, row 225). Independent reference authors/conv-1123/K1/q565/mcnyo_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "mcnyo";
const ID: &str = "mcnyo_osc";

const NOTE: &str = "[Declared readings; 3 card-specific unstated choices] The slides print: 'New M = 0.9 * M + 0.1 * (Today's advances - declines)'; 'Market is overbought when M > 200', 'oversold when M < -200'; 'Sell signal: when M falls below 180 after having been overbought'; 'Buy signal: when M rises above -180 after having been oversold'; 'STOP YOURSELF IF SIGNAL GOES ON ALERT AGAIN, e.g., if on a sell and M rises above 200 or if on a buy and M falls below -200'; 'Prefer to buy OEX options with this signal'. NYSE_ADV / NYSE_DECL = NYSE advancing / declining issues per day. Breadth is known after the close, so orders fill at the next open. Choices: (1) a position is held until its stop or the opposite signal (no other exit is printed); (2) M starts at 0 on the first day with breadth and no order is taken in the first 60 such days; a day without breadth leaves M unchanged; (3) the signal is traded on the index itself, long or short, instead of the preferred OEX options (adaptation, R4 #340). No performance figures are printed.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "McMillan NYSE breadth oscillator: sell when it falls back below 180 from above 200, buy when it climbs above -180 from below -200, stopped on a new alert", group: "McMillan · Option Strategies Course (NYSE Oscillator)", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["NYSE_ADV", "NYSE_DECL"], book: BOOK,
        rules: &[
            "F|\"New M = 0.9 * M + 0.1 * (Today's advances - declines)\". \"Market is overbought when M > 200. Market is oversold when M < -200.\"",
            "E|\"Sell signal: when M falls below 180 after having been overbought. Buy signal: when M rises above -180 after having been oversold.\"",
            "X|\"Stop yourself if signal goes on alert again, e.g., if on a sell and M rises above 200 or if on a buy and M falls below -200.\""],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("mcnyo_osc", "McMillan NYSE oscillator", "breadth overbought / oversold reversal")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("alpha", "Weight of today's advances - declines (printed 0.1)", 0.1, 0.02, 0.5, 0.01), p("alert", "Alert level (printed 200)", 200., 50., 600., 10.), p("fire", "Signal level on the way back (printed 180)", 180., 40., 590., 10.)])
}

/// The oscillator's bars after the 60-day warm-up, before `to`: (bar, M, sell signal, buy signal). Also read by mcmop_autumn.
pub fn turns(adv: &[f64], dec: &[f64], alpha: f64, alert: f64, fire: f64, to: usize) -> Vec<(usize, f64, bool, bool)> {
    let (mut m, mut seen, mut high, mut low) = (0.0_f64, 0usize, false, false);
    let mut out = vec![];
    for t in 0..to {
        let v = adv[t] - dec[t];
        if !v.is_finite() { continue; }
        m = (1.0 - alpha) * m + alpha * v;
        seen += 1;
        let (mut sell, mut buy) = (false, false);
        if m > alert { high = true; } else if high && m < fire { sell = true; high = false; }
        if m < -alert { low = true; } else if low && m > -fire { buy = true; low = false; }
        if seen > 60 { out.push((t, m, sell, buy)); }
    }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (alpha, alert, fire) = (g("alpha", 0.1), g("alert", 200.), g("fire", 180.));
    let (Some(adv), Some(dec)) = (x.series("NYSE_ADV"), x.series("NYSE_DECL")) else { return Some(vec![]) };
    let (o, c) = (&x.o, &x.c);
    let mut out = Vec::new();
    let mut cur: Option<(f64, usize)> = None;
    for (t, m, sell, buy) in turns(adv, dec, alpha, alert, fire, to) {
        if t < from { continue; }
        let f = t + 1;
        let stop = cur.is_some_and(|(d, _)| (d < 0.0 && m > alert) || (d > 0.0 && m < -alert));
        let want = if sell { -1.0 } else if buy { 1.0 } else { 0.0 };
        let reverse = want != 0.0 && cur.is_some_and(|(d, _)| d != want);
        if stop || reverse {
            let (d, e) = cur.take().unwrap();
            out.push(Trade { dir: d, legs: vec![Leg { i: e, px: o[e], w: 1.0 }], exit_i: f, exit_px: o[f], reason: if stop { "stop: alert again".into() } else { "Reversal".into() }, entry_kind: "open", signal_i: e - 1, open: false, exits: vec![] });
        }
        if want != 0.0 && cur.is_none() { cur = Some((want, f)); }
    }
    if let Some((d, e)) = cur { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: o[e], w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "open", signal_i: e - 1, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcnyo_sells_after_the_overbought_turns_down() {
        let r = super::super::sctraub::tests::bars(120);
        let mut x = Ctx::new(&r, &r, &[]);
        let mut adv = vec![0.0; 120];
        for t in 70..80 { adv[t] = 600.0; } // M climbs above 200, then decays below 180
        x.extra.insert("NYSE_ADV".into(), adv);
        x.extra.insert("NYSE_DECL".into(), vec![0.0; 120]);
        let t = run(ID, &x, 0, 119, &Params::new()).unwrap();
        assert!(t.len() == 1 && t[0].dir < 0.0 && t[0].open);
    }
}
