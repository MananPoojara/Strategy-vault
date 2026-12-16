//! François-Serge Lhabitant, "Hedge Funds: Quantitative Insights" (Wiley 2004; book id `lhqi`; catalogue row D057175; OCR text read), section 8.5.2
//! (OCR page 114, text lines 12450-12480): "if the price goes up and crosses the 30-day moving average, this is a buy signal. The long position is
//! closed as soon as the price goes down and crosses the 5-day moving average. A similar rule can be implemented on the short side": a short is sold
//! when the price goes down and crosses the 30-day average and closed when the price goes up and crosses the 5-day average. The book calls it "a typical
//! (simplified) trading rule" on a stock index and prints no result. Lane K3 (15 Dec 2026). Reference authors/conv-1123/K3/lhqi_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "lhqi";
const ID: &str = "lhqi_ma30_5";

const NOTE: &str = "[Declared adaptation (R4 #340/#364) + 3 counted unstated choices (#339/#400)] The book illustrates the rule on a stock index and prints no test result. (1) 'Crosses' is read on daily closes: the close was at or below the average on the previous day and is above it today (sells mirrored), simple averages of the close that include the day, and the order is filled at that close. (2) Exits are tested before entries on the same close, so one close can close a long and open a short; with no position the rule waits for the next 30-day cross. (3) The first signal is a cross seen on the first run day or later, and a position at the last bar is marked at that close; no sizing, no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Lhabitant: enter on a cross of the 30-day average, exit on a cross of the 5-day average", group: "Lhabitant · Hedge Funds: Quantitative Insights", dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
        "E|\"if the price goes up and crosses the 30-day moving average, this is a buy signal\"; the short side: price goes down and crosses the 30-day moving average (section 8.5.2)",
        "X|\"The long position is closed as soon as the price goes down and crosses the 5-day moving average\"; the short is closed when the price goes up and crosses the 5-day average",
    ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("lhqi", "Moving-average rule", "30-day entry, 5-day exit")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("entry", "Entry average days (30)", 30., 5., 200., 1.), p("exit", "Exit average days (5)", 5., 2., 100., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (ne, nx) = (g("entry", 30.).max(2.) as usize, g("exit", 5.).max(2.) as usize);
    let c = &x.c;
    let sma = |t: usize, n: usize| c[t + 1 - n..=t].iter().sum::<f64>() / n as f64;
    let mut out: Vec<Trade> = Vec::new();
    let mut pos: Option<(usize, f64)> = None;
    let close_out = |out: &mut Vec<Trade>, e: usize, d: f64, t: usize, why: &str, open: bool| out.push(Trade { dir: d, legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: t, exit_px: c[t], reason: why.into(), entry_kind: "close", signal_i: e, open, exits: vec![] });
    for t in from.max(ne.max(nx))..=to {
        let (a30, a30p, a5, a5p) = (sma(t, ne), sma(t - 1, ne), sma(t, nx), sma(t - 1, nx));
        let (up30, dn30) = (c[t - 1] <= a30p && c[t] > a30, c[t - 1] >= a30p && c[t] < a30);
        let (up5, dn5) = (c[t - 1] <= a5p && c[t] > a5, c[t - 1] >= a5p && c[t] < a5);
        if let Some((e, d)) = pos {
            if (d > 0. && dn5) || (d < 0. && up5) { close_out(&mut out, e, d, t, "price crossed the exit average", false); pos = None; }
        }
        if pos.is_none() { if up30 { pos = Some((t, 1.)); } else if dn30 { pos = Some((t, -1.)); } }
    }
    if let Some((e, d)) = pos { close_out(&mut out, e, d, to, "open", true); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lhqi_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty() && t.iter().all(|t| t.exit_i >= t.legs[0].i));
    }
}
