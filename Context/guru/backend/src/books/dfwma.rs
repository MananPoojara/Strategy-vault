//! 'Secret of DebtFreedom Forex' (DebtFreedomFx.com Team, 2006; research share Trading Knowledge I/Secrets of Forex 1.1 Course (debtfreedomfx.com)/Forex master.pdf),
//! Chapter 6 Weighted Moving Average, pp.26-31: WMA5 / WMA20 crossover, stop and reverse.
//! Book id `dfxsec` (the same course e-book as books/dfxsec.rs: two cards of one book, card id kept `dfwma_wma5_20`). Lane K2 (catalogue 14 Dec 2026, D043158). Independent reference authors/catalog-1214/K2/dfwma_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "dfxsec"; // one catalogue book with K4's dfxsec_rsi (same Forex master.pdf, int-1215d lead 20:36)
const ID: &str = "dfwma_wma5_20";

const NOTE: &str = "[4 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The book prints (p.29-31): 'Make sure you open BUY position after WMA5 crosses with WMA20 ... when WMA20 crosses with WMA5 you need to CLOSE your BUY position', and the mirror for SELL ('open SELL position after WMA20 crosses with WMA5 ... when WMA5 crosses with WMA20 you must choose CLOSED position SELL'). WMA(n) = (n*p1 + (n-1)*p2 + ... + pn) / (n(n+1)/2), newest price weighted n (p.26). Not applied: the WMA100 hold hint and the RSI / Stochastic filter the author recommends are advice without a rule. Choices: (1) prices are daily closes and a cross is judged on the close of the bar, filled at that close (the book names no timeframe); (2) a cross needs a change of sign of WMA5 minus WMA20, a tie is no cross; (3) the first position opens at the first cross after 20 closes; (4) always in, a cross closes one side and opens the other. Adaptation: spot forex is not held, so it runs on the Norgate currency futures (back-adjusted continuous contracts) as a declared adaptation. UNVERIFIED: the book prints no result.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Weighted moving average 5 / 20 crossover, stop and reverse", group: "DebtFreedomFx · Secret of DebtFreedom Forex", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|WMA(n) = (n*p1 + (n-1)*p2 + ... + 2*p(n-1) + pn) / (n + (n-1) + ... + 1) (p.26)",
            "E|\"Make sure you open BUY position after WMA5 (red) crosses with WMA20 (yellow)\"; \"open SELL position after WMA20 (yellow) crosses with WMA5 (red)\" (p.29-30)",
            "X|\"when WMA20 (yellow) crosses with WMA5 (red) you need to CLOSE your BUY position\"; the next WMA5 cross closes the SELL (p.29-30)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("dfwma_wma5_20", "WMA 5/20 crossover", "moving average crossover")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("fast", "Fast weighted average (printed 5)", 5., 2., 50., 1.), p("slow", "Slow weighted average (printed 20)", 20., 3., 200., 1.),
        p("loss", "Maximum loss stop, % of the entry price; 0 = none (Kilon, D050224 PDF p.220)", 0., 0., 10., 1.)])
}

fn wma(c: &[f64], n: usize, i: usize) -> f64 {
    let den = (n * (n + 1) / 2) as f64;
    (0..n).map(|k| (n - k) as f64 * c[i - k]).sum::<f64>() / den
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (f, s) = (g("fast", 5.).round().max(1.) as usize, g("slow", 20.).round().max(2.) as usize);
    if f >= s { return Some(Vec::new()); }
    let c = &x.c;
    let loss = g("loss", 0.).max(0.) / 100.;
    let mut out = Vec::new();
    let mut cur: Option<(f64, usize, f64)> = None;
    let sg = |t: usize| { let v = wma(c, f, t) - wma(c, s, t); if v > 1e-9 { 1. } else if v < -1e-9 { -1. } else { 0. } };
    let mut last = sg(from.max(s) - 1); // last non-zero side; a tie keeps the previous side (no cross)
    for t in from.max(s)..=to {
        // R4 #1236 row 5041: a standing stop from the bar after the entry; flat until the next cross
        if let Some((d, e, ep)) = cur.filter(|&(_, e, _)| loss > 0. && t > e) {
            let stop = ep - d * loss * (ep - crate::fut1::offset(e));
            let px = if d * (x.o[t] - stop) <= 0. { Some(x.o[t]) } else if d * (if d > 0. { x.l[t] } else { x.h[t] } - stop) <= 0. { Some(stop) } else { None };
            if let Some(px) = px { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: t, exit_px: px, reason: "maximum loss stop".into(), entry_kind: "close", signal_i: t, open: false, exits: vec![] }); cur = None; }
        }
        let dir = sg(t);
        if dir == 0. { continue; }
        let crossed = last != 0. && dir != last;
        last = dir;
        if !crossed { continue; }
        if let Some((d, e, ep)) = cur { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: t, exit_px: c[t], reason: "WMA cross".into(), entry_kind: "close", signal_i: t, open: false, exits: vec![] }); }
        cur = Some((dir, t, c[t]));
    }
    if let Some((d, e, ep)) = cur { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: e, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wma_weights_newest_most() {
        let c = [1., 2., 3.];
        assert!((wma(&c, 3, 2) - (3. * 3. + 2. * 2. + 1.) / 6.).abs() < 1e-12);
    }
    #[test]
    fn dfwma_alternates() {
        let r = super::super::sctraub::tests::bars(600);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        for w in t.windows(2) { assert!(w[1].dir == -w[0].dir && w[1].legs[0].i == w[0].exit_i); }
    }
}
