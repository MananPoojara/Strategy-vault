//! Mark Jurik, "Neural Networks & Financial Forecasting: Application Notes" (Jurik Research, 1993-2000). Book id `jurik`. Lane K4 (catalogue-1214, D042504).
//! Application Notes 1 and 2 (pdf pp.66-70): the crossover of two exponential moving averages, advanced in phase by adding a multiple of the slope of
//! their difference ("optimal phase"). The adaptive-EMA (AEMA) version of Note 2 is Jurik's proprietary filter and its formula is not printed, so it is not coded.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "jurik";
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "The Application Note spreadsheet trades 100 days of crude oil futures closes and prints no result table. The card runs on daily closes of one stock, ETF or index at a time from the vault data (US and India) as a declared adaptation (R4 #340); the book says the best mixture ratio depends on the market.",
    basis: "Jurik, Application Notes 1 and 2 (pdf pp.66-70) with the printed first rows of Table 1; independent check authors/catalog-1214/k4/jurik_ref.py.",
};

pub const NOTE: &str = "[4 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The book prints (Application Notes 1 and 2): two EMAs with 'EMA(n) = EMA(n-1) + sensitivity x (Price(n) - EMA(n-1))', a slow one with sensitivity 0.10 and a fast one with 0.30; 'Oscillator(n) = Difference(n) + Ratio x Slope(n)' with Ratio 5, where Difference is fast minus slow and Slope is the change of the difference; 'the trade is to buy long when the curve is above the zero line and go short when below' (a stop-and-reverse system). Table 1 prints the first rows (closes 18.11, 18.00, 18.12, 18.30: slow EMA 18.11, 18.10, 18.10, 18.12; fast 18.11, 18.08, 18.09, 18.15; oscillator -0.13, 0.04 and 0.25 on rows two to four), which the unit test reproduces. Unstated: (1) the oscillator is read on a bar's close and the position changes at the next bar's open (the spreadsheet only marks the row); (2) the EMAs start at the first close of the series (as the table does) and the first 60 bars, in which the 0.10 EMA has not converged, are not traded; (3) the printed spreadsheet values (0.10, 0.30, Ratio 5) are used (Note 1's figure uses 0.2 and 0.1 and says the best Ratio has to be found per market); (4) an oscillator of exactly zero keeps the current position. Run on daily index, ETF or stock closes as a declared adaptation. The AEMA version (smoothness factors 60 and 3) is a proprietary filter whose formula is not printed and is not coded.";

const ID: &str = "jurik_phase";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Optimal-phase EMA crossover: oscillator = (fast EMA - slow EMA) + 5 x its slope, long above zero, short below", group: "Application Notes 1-2 · Crossover moving averages", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"EMA(n) = EMA(n-1) + sensitivity * (Price(n) - EMA(n-1))\"; slow sensitivity 0.10, fast 0.30; Difference = fast - slow, Slope = change of the Difference (Application Note 2, Table 1)",
            "E|\"Oscillator(n) = Difference(n) + Ratio x Slope(n)\" with Ratio 5; \"buy long when the curve is above the zero line and go short when below\" (Application Note 1, figure 3)",
            "X|Stop and reverse: the position changes sign when the oscillator crosses the zero line (\"a new buy/sell order\", Application Note 2)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("jurik_phase", "Jurik: optimal-phase crossover", "Application Notes 1-2")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("slow", "Slow EMA sensitivity (book 0.10)", 0.10, 0.02, 0.5, 0.01), p("fast", "Fast EMA sensitivity (book 0.30)", 0.30, 0.05, 0.9, 0.01), p("ratio", "Mixture ratio of the slope (book 5)", 5., 0., 20., 0.5)])
}

/// Oscillator series of the printed spreadsheet: EMAs seeded at the first close, Difference = fast - slow, Slope = change of Difference.
pub fn oscillator(c: &[f64], slow: f64, fast: f64, ratio: f64) -> Vec<f64> {
    let mut o = Vec::with_capacity(c.len());
    let (mut es, mut ef, mut pd) = (0.0, 0.0, 0.0);
    for (i, &x) in c.iter().enumerate() {
        if i == 0 { es = x; ef = x; } else { es += slow * (x - es); ef += fast * (x - ef); }
        let d = ef - es;
        o.push(d + ratio * (d - pd));
        pd = d;
    }
    o
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (o, c) = (&x.o, &x.c);
    let osc = oscillator(c, g("slow", 0.10), g("fast", 0.30), g("ratio", 5.));
    let start = from.max(60);
    let mut out: Vec<Trade> = Vec::new();
    let mut cur: Option<Trade> = None;
    let mut dir = 0.0f64;
    for t in start..to {
        let want = if osc[t] > 0. { 1. } else if osc[t] < 0. { -1. } else { dir };
        if want == dir { continue; }
        if let Some(mut tr) = cur.take() { tr.exit_i = t + 1; tr.exit_px = o[t + 1]; tr.reason = "oscillator crossed zero, next open".into(); tr.signal_i = t; out.push(tr); }
        dir = want;
        cur = Some(Trade { dir, legs: vec![Leg { i: t + 1, px: o[t + 1], w: 1. }], exit_i: t + 1, exit_px: o[t + 1], reason: String::new(), entry_kind: "open", signal_i: t, open: false, exits: vec![] });
    }
    if let Some(mut tr) = cur.take() { tr.exit_i = to; tr.exit_px = c[to]; tr.reason = "open".into(); tr.signal_i = to; tr.open = true; out.push(tr); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn printed_table_one_rows() {
        let o = oscillator(&[18.11, 18.00, 18.12, 18.30], 0.10, 0.30, 5.);
        assert!((o[1] + 0.13).abs() < 0.006 && (o[2] - 0.04).abs() < 0.006 && (o[3] - 0.25).abs() < 0.006, "{:?}", o);
    }
    #[test]
    fn jurik_trades_are_ordered() {
        let r = super::super::sctraub::tests::bars(900);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty());
        for w in t.windows(2) { assert!(w[1].legs[0].i >= w[0].exit_i && w[1].dir == -w[0].dir); }
    }
}
