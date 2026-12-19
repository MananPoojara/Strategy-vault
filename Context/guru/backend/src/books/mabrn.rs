//! Steve Burns and Holly Burns, "Moving Averages 101" (Stolly Media 2015), chapter 9 Moving Average Crossover Systems (printed p.60, QQQ charts pp.62-63):
//! "The 10 day EMA / 30 day EMA crossover signal in both directions. You go long when the 10 day EMA crosses over the 30 day, and exit the long and go short when the 10 day goes back under the 30 day."
//! Book id `mabrn`. Catalogue D038068, audit report authors/catalog-1214/audit-reads/reports/D038068.md. Lane K1 (19 Dec 2026). Daily bars, the book market is QQQ.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "mabrn";
const ID: &str = "mabrn_ema10_30";
pub fn reviewed(id: &str) -> bool { id == ID }
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "The book shows the 10 / 30 day EMA crossover on QQQ daily charts (pp.62-63); here the printed rule runs on daily bars of actual ETFs, indices and stocks (US and NSE) with the short side as printed (R4 #340).",
    basis: "Steve and Holly Burns, Moving Averages 101 ch.9 p.60, QQQ charts pp.62-63; independent check authors/catalog-1214/K1w/mabrn_ref.py.",
};

const NOTE: &str = "[3 counted unstated readings, one per item] (1) the exponential averages are seeded with the first close and use 2 / (n + 1), the 10 and 30 day values of the close; (2) a cross is the first close with the 10 day strictly above (below) the 30 day after it was not above (below), taken at that close and filled at the next open; (3) the first signal in the window starts the position and the position is always long or short after it (the exit of the long is the entry of the short, as printed). The book reports the QQQ charts of 2008 (cash before the fall, the reversal short follows the trend, p.62) and 2015 (range-bound, paper profits given back, p.63) and no result table.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "10 / 30 day EMA crossover, always in the market: long on the cross up, reverse on the cross down", group: "Moving Averages 101 · crossover systems",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "E|\"You go long when the 10 day EMA crosses over the 30 day\" (p.60)",
            "X|\"exit the long and go short when the 10 day goes back under the 30 day\" (p.60): the opposite cross reverses the position"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == ID).then_some((ID, "10 / 30 day EMA crossover", "EMA 10 over EMA 30, always in"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![ParamDef { key: "fast", label: "Fast EMA days (printed 10)", def: 10., min: 3., max: 50., step: 1. }, ParamDef { key: "slow", label: "Slow EMA days (printed 30)", def: 30., min: 10., max: 200., step: 1. }])
}

fn ema(c: &[f64], n: usize) -> Vec<f64> {
    let k = 2. / (n as f64 + 1.);
    let mut v = Vec::with_capacity(c.len());
    for (i, &x) in c.iter().enumerate() { v.push(if i == 0 { x } else { v[i - 1] + k * (x - v[i - 1]) }); }
    v
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let (nf, ns) = (p.get("fast").copied().unwrap_or(10.).round().max(1.) as usize, p.get("slow").copied().unwrap_or(30.).round().max(2.) as usize);
    let (o, c) = (&x.o, &x.c);
    let (f, s) = (ema(c, nf), ema(c, ns));
    let mut out = Vec::new();
    let mut pos: Option<(f64, usize, f64)> = None;
    for t in from.max(1)..to {
        let (up, dn) = (f[t] > s[t] && f[t - 1] <= s[t - 1], f[t] < s[t] && f[t - 1] >= s[t - 1]);
        let sig = if up { 1. } else if dn { -1. } else { continue };
        if let Some((d, e, px)) = pos { if d != sig { out.push(Trade { dir: d, legs: vec![Leg { i: e, px, w: 1. }], exit_i: t + 1, exit_px: o[t + 1], reason: "opposite EMA cross".into(), entry_kind: "open", signal_i: t, open: false, exits: vec![] }); pos = None; } }
        if pos.is_none() { pos = Some((sig, t + 1, o[t + 1])); }
    }
    if let Some((d, e, px)) = pos { out.push(Trade { dir: d, legs: vec![Leg { i: e, px, w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "open", signal_i: e - 1, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ema_cross_reverses_at_the_next_open() {
        let r = super::super::sctraub::tests::bars(600);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5);
        for w in t.windows(2) { assert_eq!(w[1].legs[0].i, w[0].exit_i); assert!(w[1].dir == -w[0].dir); assert_eq!(w[0].exit_px, x.o[w[0].exit_i]); }
        assert!(run("mabrn_x", &x, 0, 5, &Params::new()).is_none());
    }
}
