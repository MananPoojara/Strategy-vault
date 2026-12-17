//! "Forex Supreme Course" (Ethan Wilson, SmashingForex.com; book id `fspip`; catalogue row D050646), the Easy Pip Gainer (printed pp.24-28): MACD with fast EMA 40, slow EMA 50, signal SMA 100;
//! buy when the MACD (or OsMA) value on the current bar is greater than on the previous bar, sell when it is less; "Stop loss and take profit are set at 50 pips" (1-hour chart), and the book endorses
//! the daily, weekly or monthly timeframe. Lane K3 (16 Dec 2026). Reference authors/conv-1123/K3/fspip_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "fspip";
const ID: &str = "fspip_easy_gainer";

const NOTE: &str = "[Declared adaptation (R4 #340) + 4 counted unstated choices (#339/#400)] Printed (pp.24-28): MACD (fast EMA 40, slow EMA 50, signal SMA 100) or its OsMA; long when the value on the current bar is above the previous bar, short when below; stop loss and take profit 50 pips, for the 1-hour timeframe ('adjust accordingly for other timeframes'); the book endorses the daily, weekly or monthly chart for traders without time for intraday; it quotes example results (6 trades in 12 days all winners, 85 percent profitable, 24 trades in a month) that come from hourly charts and are not compared. Ours runs the Norgate daily currency futures. Choices: (1) 50 pips is kept literally on the daily chart (p.pips; one pip 0.0001 in the futures price, so the yen contract, quoted in cents per yen, is left out and so are the AUD and CAD contracts not named by the book); (2) the pair is the held EUR, GBP and CHF futures (USD as the quote currency of the contract; CHF is the inverse of USD/CHF); (3) while a trade is open new signals are ignored, and after a stop or target the next signal on a later bar is taken; (4) the signal is read on a bar close and filled at the next open; if the stop and the target are both inside one bar the stop is taken, a gap through a level exits at the open. The MACD main line (EMA40 minus EMA50) is the default; p.osma = 1 uses the OsMA (MACD minus its 100-bar SMA). The first 100 bars are warm-up. No costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Easy Pip Gainer: MACD(40,50,100) rising or falling versus the previous bar, 50-pip stop and target", group: "Forex Supreme", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|MACD indicator with fast EMA 40, slow EMA 50, signal SMA 100, or the Moving Average of Oscillator (OsMA) (pp.24-25)",
            "E|\"Place a long (buy) trade when the MACD or OSMA value at the current bar is greater than its value at the previous bar\"; short when it is less (p.25)",
            "X|\"Stop loss and take profit are set at 50 pips\" (p.26); the system also works on the daily, weekly or monthly timeframe (pp.26-27)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("fspip", "Forex Supreme Easy Pip Gainer", "MACD slope, 50-pip bracket")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("pips", "Stop loss and take profit, pips (50)", 50., 5., 500., 5.), p("pip", "One pip in price units (0.0001)", 0.0001, 0.00001, 0.01, 0.00001), p("osma", "1 = use the OsMA (MACD minus its 100-bar SMA) instead of the MACD line", 0., 0., 1., 1.)])
}

fn ema(v: &[f64], n: usize) -> Vec<f64> {
    let a = 2. / (n as f64 + 1.);
    let mut o: Vec<f64> = Vec::with_capacity(v.len());
    for (i, &x) in v.iter().enumerate() { o.push(if i == 0 { x } else { a * x + (1. - a) * o[i - 1] }); }
    o
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let d_ = g("pips", 50.) * g("pip", 0.0001);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let (f, s) = (ema(c, 40), ema(c, 50));
    let mut m: Vec<f64> = (0..c.len()).map(|i| f[i] - s[i]).collect();
    if g("osma", 0.) >= 0.5 {
        let mut o2 = vec![f64::NAN; m.len()];
        for i in 99..m.len() { o2[i] = m[i] - m[i - 99..=i].iter().sum::<f64>() / 100.; }
        m = o2;
    }
    let mut out = Vec::new();
    let mut t = from.max(100);
    while t < to {
        let dir = if m[t] > m[t - 1] { 1. } else if m[t] < m[t - 1] { -1. } else { 0. };
        if dir == 0. || !m[t].is_finite() || !m[t - 1].is_finite() { t += 1; continue; }
        let e = t + 1; let ep = o[e];
        let (stp, tgt) = (ep - dir * d_, ep + dir * d_);
        let mut res: Option<(usize, f64, &str)> = None;
        for j in e..=to {
            let st_hit = if dir > 0. { l[j] <= stp } else { h[j] >= stp };
            let tg_hit = if dir > 0. { h[j] >= tgt } else { l[j] <= tgt };
            if j > e && dir * (o[j] - stp) <= 0. { res = Some((j, o[j], "stop (gap)")); break; }
            if st_hit { res = Some((j, stp, "stop")); break; }
            if j > e && dir * (o[j] - tgt) >= 0. { res = Some((j, o[j], "target (gap)")); break; }
            if tg_hit { res = Some((j, tgt, "target")); break; }
        }
        match res {
            Some((j, px, why)) => { out.push(Trade { dir, legs: vec![Leg { i: e, px: ep, w: 1.0 }], exit_i: j, exit_px: px, reason: why.into(), entry_kind: "open", signal_i: t, open: false, exits: vec![] }); t = j; }
            None => { out.push(Trade { dir, legs: vec![Leg { i: e, px: ep, w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "open", signal_i: t, open: true, exits: vec![] }); break; }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fspip_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty() && t.iter().all(|t| t.exit_i >= t.legs[0].i));
    }
}
