//! Vince Stanzione, "Making Money from Financial Spread Trading" (First Information, 2002 edition; catalogue row D050923). Book id `stspread`.
//! Part 2 "My Moving Average Rules" (printed p.63, pdf p.72): enter long tomorrow when the price goes up past the 40-day SMA, exit long tomorrow when it goes below the 20-day SMA;
//! enter short tomorrow when the price goes below the 40-day SMA, exit short when it moves above the 20-day SMA. Reference authors/conv-1123/K2/stspread_ref.py (written from the page).
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "stspread";
const ID: &str = "stspread_ma4020";

const NOTE: &str = "[Counted unstated choices, 4 (R4 #339/#373/#400)] (1) 'The price' is the daily close and the signals are read at the close, filled at the next open ('tomorrow'). (2) 'Goes past' is a cross: the close moves from one side of the average to the other (a close already beyond the 40-day average gives no entry, a position is re-entered only by a fresh cross). (3) When one close crosses the exit average and the entry average of the opposite side together, the trade reverses at that open. (4) Simple averages of the closes over the printed 40 and 20 days; no stop, target or sizing is printed. The book's spread-betting stakes and the 'stop loss, controlled risk bet' are not part of this rule and are not run.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Moving average rules: long above the 40-day SMA, out below the 20-day SMA (short mirrored)", group: "Stanzione · Financial spread trading", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"Enter long/buy tomorrow when the price goes past (UP) the 40 day SMA.\" \"Enter short/sell tomorrow when the price goes past (BELOW) the 40 day SMA.\" (My Moving Average Rules, p.63)",
            "X|\"Exit long/sell tomorrow when the price goes past (BELOW) the 20 day SMA.\" \"Exit short or buy to close when the price moves up past (ABOVE) the 20 day SMA.\" (p.63)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == ID).then_some(("stspread", "Stanzione moving average rules", "40-day SMA entry, 20-day SMA exit"))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![
        ParamDef { key: "entry", label: "Entry average (days, printed 40)", def: 40., min: 5., max: 200., step: 1. },
        ParamDef { key: "exit", label: "Exit average (days, printed 20)", def: 20., min: 3., max: 100., step: 1. },
    ])
}

fn sma(c: &[f64], n: usize) -> Vec<f64> {
    let mut out = vec![f64::NAN; c.len()];
    let mut s = 0.;
    for i in 0..c.len() { s += c[i]; if i >= n { s -= c[i - n]; } if i + 1 >= n { out[i] = s / n as f64; } }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d).max(2.) as usize;
    let (ne, nx) = (g("entry", 40.), g("exit", 20.));
    let (o, c) = (&x.o, &x.c);
    let (se, sx) = (sma(c, ne), sma(c, nx));
    let mut out: Vec<Trade> = Vec::new();
    let mut pos: Option<(f64, usize, f64)> = None; // dir, entry bar, entry price
    let mut want: Option<f64> = None; // direction to hold from the next open (0 = flat)
    let first = ne.max(nx);
    for t in 1..=to {
        // the open: act on the last close's signal
        if let Some(w) = want.take() {
            if let Some((d, e, px)) = pos { if d != w { out.push(Trade { dir: d, legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: t, exit_px: o[t], reason: "20-day average exit".into(), entry_kind: "open", signal_i: t - 1, open: false, exits: vec![] }); pos = None; } }
            if pos.is_none() && w != 0. && t > from { pos = Some((w, t, o[t])); }
        }
        // the close: crosses of the closes with the two averages
        if t < first || !se[t].is_finite() || !sx[t].is_finite() || !se[t - 1].is_finite() || !sx[t - 1].is_finite() { continue; }
        let up40 = c[t] > se[t] && c[t - 1] <= se[t - 1];
        let dn40 = c[t] < se[t] && c[t - 1] >= se[t - 1];
        let up20 = c[t] > sx[t] && c[t - 1] <= sx[t - 1];
        let dn20 = c[t] < sx[t] && c[t - 1] >= sx[t - 1];
        match pos {
            Some((d, ..)) if d > 0. => { if dn20 { want = Some(if dn40 { -1. } else { 0. }); } }
            Some((d, ..)) if d < 0. => { if up20 { want = Some(if up40 { 1. } else { 0. }); } }
            _ => { if up40 { want = Some(1.); } else if dn40 { want = Some(-1.); } }
        }
    }
    if let Some((d, e, px)) = pos { out.push(Trade { dir: d, legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "open", signal_i: e, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sma_is_the_plain_average() {
        let s = sma(&[1., 2., 3., 4., 5.], 3);
        assert!(s[1].is_nan()); assert_eq!((s[2], s[4]), (2., 4.));
    }
    #[test]
    fn long_on_40_cross_out_on_20_cross() {
        let rows = |c: &[f64]| -> Vec<crate::Row> { c.iter().enumerate().map(|(i, &v)| crate::Row { ticker: "T".into(), date: format!("2001-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: v, high: v + 0.5, low: v - 0.5, close: v, volume: Some(1e6) }).collect() };
        // 12 flat bars at 10, a rise (cross above both averages), then a fall back through the exit average (3-day entry, 2-day exit)
        let r = rows(&[10., 10., 10., 10., 10., 12., 14., 15., 15., 14., 11., 9., 8.]);
        let x = Ctx::new(&r, &r, &[]);
        let mut p = Params::new(); p.insert("entry".into(), 3.); p.insert("exit".into(), 2.);
        let t = run(ID, &x, 0, r.len() - 1, &p).unwrap();
        assert!(!t.is_empty()); assert_eq!(t[0].dir, 1.); assert_eq!(t[0].legs[0].i, 6);
        assert!(t[0].exit_i > t[0].legs[0].i);
    }
    #[test]
    fn short_on_40_cross_covered_on_20_cross() {
        let rows = |c: &[f64]| -> Vec<crate::Row> { c.iter().enumerate().map(|(i, &v)| crate::Row { ticker: "T".into(), date: format!("2001-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: v, high: v + 0.5, low: v - 0.5, close: v, volume: Some(1e6) }).collect() };
        // flat at 10, then a drop (close crosses below the 3-day average at bar 5: short filled at bar 6 open 6), a slide, then a rally whose close crosses above the 2-day average at bar 9: cover at bar 10 open
        let r = rows(&[10., 10., 10., 10., 10., 8., 6., 5., 5., 9., 12., 12.]);
        let x = Ctx::new(&r, &r, &[]);
        let mut p = Params::new(); p.insert("entry".into(), 3.); p.insert("exit".into(), 2.);
        let t = run(ID, &x, 0, r.len() - 1, &p).unwrap();
        assert_eq!(t[0].dir, -1.);
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px), (6, 6.));
        assert_eq!((t[0].exit_i, t[0].exit_px, t[0].reason.as_str()), (10, 12., "20-day average exit"));
    }
}
