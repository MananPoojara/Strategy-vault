//! Zura Kakushadze and Juan Andres Serur, "151 Trading Strategies" (SSRN 3247865, 2018; book id `ks151`; catalogue row D012191;
//! research share copy, text layer). Section 3.12 "Two moving averages" (printed p.50, PDF p.51: lengths T' < T, "e.g., T' = 10 and T = 30", long
//! when MA(T') > MA(T), short when below) and 3.13 "Three moving averages" (T1 < T2 < T3, "e.g., T1 = 3, T2 = 10, T3 = 21", open long
//! when MA(T1) > MA(T2) > MA(T3), liquidate when MA(T1) <= MA(T2); mirror for short). Not coded: 3.11 single MA and 3.15 channel (no
//! length printed), the optional stop-loss variation of 3.12 (eq. 323: liquidate a long if P < (1 - Delta) x P1, a short if P > (1 + Delta) x P1, "Delta is some predefined percentage, e.g., Delta = 2%"; printed as an optional variation with an example value, not coded), 3.14 pivots (more than four unstated choices), and the
//! cross-sectional, factor, option and fundamental strategies of the catalogue (hundreds of stocks, factor or option data).
//! Lane K3 (15 Dec 2026). Reference authors/conv-1123/K3/ks151_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "ks151";
const TWO: &str = "ks151_two_ma";
const THREE: &str = "ks151_three_ma";
const NOTE: &str = "[Declared adaptation (R4 #340/#364) + 4 counted unstated choices (#339/#400)] The book is a formula catalogue for stocks (single-stock, no cross-sectional interaction, long-only, short-only or both) and prints no test results; here one index is traded at a fixed unit, long and short as the formulas are written. (1) The averages are simple averages of the daily close (the book allows SMA or EMA). (2) The lengths are the printed examples, 10 and 30 (3.12) and 3, 10, 21 (3.13), not prescribed values; they are options. (3) A signal is read from the closes up to and including the day and the position is taken, reversed or closed at that day's close; in 3.13 a liquidation and a new stacked entry on the same close are both taken, and equal averages change nothing. (4) The first position is taken on the first run day the rule is on and a position at the last bar is marked at that close. The stop-loss variation of 3.12 (eq. 323, example Delta = 2%, printed as an optional variation) is not coded; no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    let mk = |id: &'static str, name: &'static str, rules: &'static [&'static str]| StrategyDef { id, name, group: "Kakushadze & Serur · 151 Trading Strategies", dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, rules, notes: NOTE, claim: None };
    vec![
        mk(TWO, "151 Strategies 3.12: long above, short below the 10/30-day moving-average crossover", &[
            "F|\"we have 2 moving averages with lengths T' and T, where T' < T (e.g., T' = 10 and T = 30)\" (3.12, p.51)",
            "E|Establish long / liquidate short when MA(T') > MA(T); establish short / liquidate long when MA(T') < MA(T) (eq. 322)",
            "X|Reverse at the close on which the order of the averages changes",
        ]),
        mk(THREE, "151 Strategies 3.13: three moving averages 3/10/21 (stacked entry, short-pair exit)", &[
            "F|\"using 3 moving averages with lengths T1 < T2 < T3 (e.g., T1 = 3, T2 = 10, T3 = 21) can help filter false signals\" (3.13)",
            "E|Establish long if MA(T1) > MA(T2) > MA(T3); establish short if MA(T1) < MA(T2) < MA(T3) (eq. 324)",
            "X|Liquidate a long if MA(T1) <= MA(T2); liquidate a short if MA(T1) >= MA(T2) (eq. 324)",
        ]),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == TWO || id == THREE).then_some(("ks151", "Moving-average strategies", "151 Trading Strategies 3.12-3.13")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        TWO => Some(vec![p("fast", "Short average T' days (e.g. 10)", 10., 2., 100., 1.), p("slow", "Long average T days (e.g. 30)", 30., 3., 300., 1.)]),
        THREE => Some(vec![p("t1", "T1 days (e.g. 3)", 3., 2., 50., 1.), p("t2", "T2 days (e.g. 10)", 10., 3., 100., 1.), p("t3", "T3 days (e.g. 21)", 21., 4., 300., 1.)]),
        _ => None,
    }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if (id != TWO && id != THREE) || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let c = &x.c;
    let sma = |t: usize, n: usize| c[t + 1 - n..=t].iter().sum::<f64>() / n as f64;
    let (n1, n2, n3) = if id == TWO { (g("fast", 10.) as usize, g("slow", 30.) as usize, 0) } else { (g("t1", 3.) as usize, g("t2", 10.) as usize, g("t3", 21.) as usize) };
    if n1 < 2 || n2 <= n1 || (id == THREE && n3 <= n2) { return Some(vec![]); }
    let warm = if id == TWO { n2 } else { n3 } - 1;
    let mut out: Vec<Trade> = Vec::new();
    let mut pos: Option<(usize, f64)> = None;
    let close_out = |out: &mut Vec<Trade>, e: usize, d: f64, t: usize, why: &str, open: bool| out.push(Trade { dir: d, legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: t, exit_px: c[t], reason: why.into(), entry_kind: "close", signal_i: e, open, exits: vec![] });
    for t in from.max(warm)..=to {
        let (a, b) = (sma(t, n1), sma(t, n2));
        let want = if id == TWO {
            if a > b { 1. } else if a < b { -1. } else { pos.map_or(0., |q| q.1) }
        } else {
            let cc = sma(t, n3);
            // liquidate on the short pair (eq. 324), then look for a stacked entry on the same close
            let held = match pos { Some((_, d)) if d > 0. && a > b => 1., Some((_, d)) if d < 0. && a < b => -1., _ => 0. };
            if held != 0. { held } else if a > b && b > cc { 1. } else if a < b && b < cc { -1. } else { 0. }
        };
        match pos {
            Some((e, d)) if d != want => { close_out(&mut out, e, d, t, "moving-average rule closed the position", false); pos = if want != 0. { Some((t, want)) } else { None }; }
            None if want != 0. => pos = Some((t, want)),
            _ => {}
        }
    }
    if let Some((e, d)) = pos { close_out(&mut out, e, d, to, "open", true); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ks151_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        for id in [TWO, THREE] {
            let t = run(id, &x, 0, r.len() - 1, &Params::new()).unwrap();
            assert!(!t.is_empty() && t.iter().all(|t| t.exit_i >= t.legs[0].i));
        }
    }
}
