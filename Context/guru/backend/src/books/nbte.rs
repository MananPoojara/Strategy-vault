//! Grant Noble, "The Trader's Edge" (research share Trading Books/Grant Noble - The Trader's Edge, PDF p.21, 'Your Greatest Enemy'): the 18-day moving average standard system for futures.
//! "Add up the last 18 days of trading in a specific future. Divide by 18. When that specific future closes above the 18-day moving average, buy the next opening. When it closes below the
//! 18-day moving average, sell the next opening." Always in the market after the first signal. Book id `nbte`. Lane K1 (Q560, row Q558T1046, 4 Dec 2026).
//! Independent reference authors/conv-1123/K1/q560/nbte_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "nbte";
const ID: &str = "nbte_ma18";

const NOTE: &str = "[Declared readings; 3 card-specific unstated choices] The book (PDF p.21) proposes a standard futures system: add up the last 18 days of trading in a specific future and divide by 18; 'When that specific future closes above the 18-day moving average, buy the next opening. When it closes below the 18-day moving average, sell the next opening.' Choices: (1) 'sell' reverses to a short (stop and reverse, one position at a time); (2) the rule is read as a state: the first signal at the first close on either side of the average opens that side at the next open, and a close exactly on the average changes nothing; (3) the 18 days include the signal day, and a signal on the last bar is not traded. Declared adaptation (R4 #340): the book rolls by collecting 18 closes of the next contract from 30 days before first delivery; this card runs on the Norgate back-adjusted continuous contract (vendor roll) instead. No printed statistics (the book only says it makes over 100 percent in good years like 1974 and 1980).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Noble 18-day moving average on futures: close above the average buys the next open, close below sells it (stop and reverse)", group: "Noble · The Trader's Edge", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"Add up the last 18 days of trading in a specific future. Divide by 18. When that specific future closes above the 18-day moving average, buy the next opening.\" (PDF p.21)",
            "X|\"When it closes below the 18-day moving average, sell the next opening.\" (PDF p.21)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("nbte_ma18", "Noble 18-day moving average", "close against the average")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![ParamDef { key: "len", label: "Days in the moving average (printed 18)", def: 18., min: 5., max: 60., step: 1. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let n = p.get("len").copied().unwrap_or(18.).round() as usize;
    let (c, o) = (&x.c, &x.o);
    let mut out = Vec::new();
    let mut cur: Option<(f64, usize)> = None;
    for t in from.max(n - 1)..to {
        let avg = c[t + 1 - n..=t].iter().sum::<f64>() / n as f64;
        let gap = c[t] - avg; // a close on the average (within float noise: prices are tick multiples) changes nothing
        let d = if gap > 1e-8 { 1.0 } else if gap < -1e-8 { -1.0 } else { continue };
        if cur.is_some_and(|(q, _)| q == d) { continue; }
        let f = t + 1;
        if let Some((q, e)) = cur { out.push(Trade { dir: q, legs: vec![Leg { i: e, px: o[e], w: 1.0 }], exit_i: f, exit_px: o[f], reason: "Reversal".into(), entry_kind: "open", signal_i: t, open: false, exits: vec![] }); }
        cur = Some((d, f));
    }
    if let Some((q, e)) = cur { out.push(Trade { dir: q, legs: vec![Leg { i: e, px: o[e], w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "open", signal_i: e - 1, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nbte_alternates() {
        let r = super::super::sctraub::tests::bars(600);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5);
        for w in t.windows(2) { assert!(w[1].dir == -w[0].dir && w[1].legs[0].i == w[0].exit_i); }
    }
}
