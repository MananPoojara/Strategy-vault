//! Tim Ord, "The Secret Science of Price and Volume" (Wiley 2008), the weekly Price Momentum Oscillator crossover (printed pp.34-35 and 139-141, Figures 2.5, 2.6, 6.13, 6.14, 6.17):
//! "bullish and bearish crossovers of the 10-day exponential moving average generate buy and sell signals for the PMO", marked on weekly Nasdaq, S&P 500 and NYSE charts.
//! Book id `ordspv`. Catalogue D012469, audit report authors/catalog-1214/audit-reads/reports/D012469.md. Lane K1 (19 Dec 2026). Independent check authors/catalog-1214/K1w/ordspv_cmp.py.
//! PMO is the DecisionPoint indicator of Carl Swenlin (built-in published definition, R4 #339): PMO = 20-period custom smoothing of 10 x the 35-period custom smoothing of the 1-bar percent change, multiplier 2 / n.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "ordspv";
const ID: &str = "ordspv_pmo_cross";
pub fn reviewed(id: &str) -> bool { id == ID }
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "The book marks the weekly PMO crossover on the Nasdaq Composite, S&P 500 and NYSE weekly charts (pp.34-35, 139-141); here the printed weekly rule runs on daily bars of actual indices and ETFs (US and NSE) rolled into calendar weeks, long and flat (R4 #340).",
    basis: "Tim Ord, The Secret Science of Price and Volume pp.34-35 and 139-141; independent check authors/catalog-1214/K1w/ordspv_cmp.py.",
};

const NOTE: &str = "[4 counted unstated readings, one per item] (1) the PMO smoothing: the book does not print the formula, so the published DecisionPoint definition is used, a 35-period custom smoothing of the 1-week percent change times 10 and then a 20-period custom smoothing of that (multiplier 2 / n, started from the first weekly value); (2) the book's '10-day exponential moving average' of the PMO, drawn on weekly charts, is read as 10 weekly periods (multiplier 2 / 11); (3) the fill: a crossover seen at a week-end close is filled at the open of the first trading day of the next week; (4) a bearish crossover ends the long and no short is taken (the book gives buy and sell signals and the author prefers long only, p.26). Engine conventions, not counted: weekly bars are the calendar weeks (Monday to Sunday) of the daily rows with the last trading day close as the weekly close, and a crossover is the first week-end with the PMO above (below) its average after one where it was not. The book shows the signals on weekly charts and says they lasted several months, with no result table; the volume-swing rules of the book are not coded (the swings are undefined).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Weekly Price Momentum Oscillator crossing its 10-week exponential average: buy on the up cross, sell on the down cross", group: "Ord · weekly momentum crossovers",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "E|\"Bullish and bearish crossovers of the 10-day exponential moving average generate buy and sell signals for the PMO\" (pp.34-35); on the weekly charts of the Nasdaq Composite, S&P 500 and NYSE (pp.139-141)",
            "X|The bearish crossover is the sell signal: the long is closed (no short, the author prefers long only, p.26)",
            "F|PMO: DecisionPoint Price Momentum Oscillator (Swenlin), a built-in indicator: 20-period custom smoothing of 10 x the 35-period custom smoothing of the 1-bar rate of change, multiplier 2 / n"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == ID).then_some((ID, "Weekly PMO crossover", "PMO against its 10-week exponential average"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == ID).then(|| vec![p("s1", "First smoothing weeks (DecisionPoint 35)", 35., 5., 60., 1.), p("s2", "Second smoothing weeks (DecisionPoint 20)", 20., 5., 40., 1.), p("sig", "Signal EMA weeks (printed 10)", 10., 3., 30., 1.)])
}

fn custom(v: &[f64], n: usize) -> Vec<f64> {
    let k = 2. / n as f64; let mut out = Vec::with_capacity(v.len());
    for (i, &x) in v.iter().enumerate() { out.push(if i == 0 { x } else { out[i - 1] + (x - out[i - 1]) * k }); }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d).round().max(2.) as usize;
    let (s1, s2, sg) = (g("s1", 35.), g("s2", 20.), g("sig", 10.));
    // calendar weeks of the daily rows: first and last bar index of each week
    let mut wk: Vec<(usize, usize)> = Vec::new(); let mut key = i64::MIN;
    for (i, r) in x.r.iter().enumerate() {
        let k = crate::options::week_of(crate::options::ymd(&r.date));
        if k != key { wk.push((i, i)); key = k; } else { wk.last_mut().unwrap().1 = i; }
    }
    let wc: Vec<f64> = wk.iter().map(|w| x.c[w.1]).collect();
    if wc.len() < 3 { return Some(vec![]); }
    let roc: Vec<f64> = (0..wc.len()).map(|i| if i == 0 { 0. } else { (wc[i] / wc[i - 1] * 100. - 100.) }).collect();
    let a: Vec<f64> = custom(&roc, s1).iter().map(|v| v * 10.).collect();
    let pmo = custom(&a, s2);
    let sig = { let k = 2. / (sg as f64 + 1.); let mut o: Vec<f64> = Vec::with_capacity(pmo.len()); for (i, &v) in pmo.iter().enumerate() { o.push(if i == 0 { v } else { o[i - 1] + (v - o[i - 1]) * k }); } o };
    let (o, c) = (&x.o, &x.c);
    let mut out = Vec::new();
    let mut pos: Option<(usize, f64)> = None;
    for w in 1..wk.len() {
        let end = wk[w].1;
        if end < from || end >= to { continue; }
        let (up, dn) = (pmo[w] > sig[w] && pmo[w - 1] <= sig[w - 1], pmo[w] < sig[w] && pmo[w - 1] >= sig[w - 1]);
        let nb = end + 1; // the first trading day of the next week
        if up && pos.is_none() { pos = Some((nb, o[nb])); }
        else if dn { if let Some((e, px)) = pos { out.push(Trade { dir: 1., legs: vec![Leg { i: e, px, w: 1. }], exit_i: nb, exit_px: o[nb], reason: "bearish PMO crossover".into(), entry_kind: "open", signal_i: end, open: false, exits: vec![] }); pos = None; } }
    }
    if let Some((e, px)) = pos { out.push(Trade { dir: 1., legs: vec![Leg { i: e, px, w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "open", signal_i: e.saturating_sub(1), open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn weekly_pmo_cross_buys_at_a_week_open_and_sells_at_a_week_open() {
        let r = super::super::sctraub::tests::bars(2500);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5);
        for w in t.windows(2) { assert!(w[1].legs[0].i >= w[0].exit_i); }
        for z in t.iter().filter(|z| !z.open) { assert!(z.dir > 0.); assert_eq!(z.exit_px, x.o[z.exit_i]); assert_eq!(z.legs[0].px, x.o[z.legs[0].i]); }
        assert!(run("ordspv_x", &x, 0, 5, &Params::new()).is_none());
    }
}
