//! Robert Krausz, 'The Trading Edge (with Symmetrics)' (course notes), the fulcrum projected high / low and Rule #1 'Close past rule' (pdf p.17-18, 28, 36). Book id `krtep`.
//! Lane K4 (catalogue-1214, D042259; lead audit 16 Dec 2026 found the rule). The intraday 'Dips and Pokes' entries (pp.38-39), the time line and the validated-marker rules
//! are not coded (the squares and the profit exit are unstated). Independent reference authors/catalog-1214/k4/krtep_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "krtep";
const ID: &str = "krtep_close_past";
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "The course teaches the rule on daily charts of any market (futures, stocks, indices); it runs on daily bars of actual stocks, ETFs and indices (US and NSE), one per run (R4 #340).",
    basis: "Robert Krausz, The Trading Edge (with Symmetrics) pdf pp.17-18, 28, 36; independent check authors/catalog-1214/k4/krtep_ref.py.",
};

const NOTE: &str = "[4 card-specific unstated choices (R4 #339)] The notes print (pdf p.17-18, 36): Fulcrum F = (H + L + C) / 3 of the previous day; Projected High PH = 2F - L; Projected Low PL = 2F - H; 'Rule #10 ... if CLOSE Above the PH line THEN be LONG O.C. ... If CLOSE Below the PL line = BE S.O.C.' (O.C. = on close), repeated as Rule #1 'If the Close is above the PH = be long' (p.28). The notes place Rule #1 under the heading '69 Day Rules' (with validated markers and the time line); the card runs it alone, on every day, as a labelled reading. Unstated: (1) the fill is the close of the signal day; (2) the position is held, always in the market after the first signal, until the opposite line is closed past (stop and reverse; no stop or profit exit is printed for this rule); (3) a close exactly on the line is not past it (compared to 1e-9); (4) the lines of day t are those of day t-1's high, low and close, compared with day t's close; the last bar closes the run as an open trade. No costs. Adaptation: daily bars of stocks, ETFs and indices (R4 #340).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Close past the Projected High / Low (fulcrum lines), stop and reverse on the close", group: "Krausz · The Trading Edge", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|Fulcrum F = (H + L + C) / 3 of the previous day; Projected High PH = 2F - L; Projected Low PL = 2F - H (pdf p.17-18)",
            "E|\"if CLOSE Above the PH line THEN be LONG O.C.\"; \"If CLOSE Below the PL line = BE S.O.C.\" (pdf p.36; Rule #1 p.28)",
            "X|the opposite close past a line reverses the position on that close (stop and reverse, no other exit printed)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("krtep_close_past", "Fulcrum close-past rule", "projected high / low reversal")) }
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    let (h, l, c) = (&x.h, &x.l, &x.c);
    let mut out = Vec::new();
    let mut cur: Option<(f64, usize, f64)> = None; // dir, entry bar, entry price
    for t in from.max(1)..=to {
        if ![h[t - 1], l[t - 1], c[t - 1], c[t]].iter().all(|v| v.is_finite()) { continue; }
        let f = (h[t - 1] + l[t - 1] + c[t - 1]) / 3.;
        let (ph, pl) = (2. * f - l[t - 1], 2. * f - h[t - 1]);
        let dir = if c[t] > ph + 1e-9 { 1. } else if c[t] < pl - 1e-9 { -1. } else { continue };
        match cur {
            Some((d, _, _)) if d == dir => {}
            Some((d, e, ep)) => {
                out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: t, exit_px: c[t], reason: "opposite line".into(), entry_kind: "close", signal_i: e, open: false, exits: vec![] });
                cur = Some((dir, t, c[t]));
            }
            None => cur = Some((dir, t, c[t])),
        }
    }
    if let Some((d, e, ep)) = cur { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: e, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    fn ctx_run(v: &[(f64, f64, f64, f64)]) -> Vec<Trade> {
        let r: Vec<crate::Row> = v.iter().enumerate().map(|(i, b)| crate::Row { ticker: "T".into(), date: format!("2020-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: b.0, high: b.1, low: b.2, close: b.3, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        run(ID, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap()
    }
    #[test]
    fn a_close_past_the_projected_high_goes_long_and_a_close_below_the_low_reverses() {
        // day 0: H 12 L 8 C 10 -> F 10, PH 12, PL 8
        let t = ctx_run(&[(10., 12., 8., 10.), (10., 14., 10., 13.), (13., 14., 12., 13.), (13., 13., 6., 7.)]);
        assert_eq!(t.len(), 2);
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (1., 1, 13., 3, 7.));
        assert_eq!((t[1].dir, t[1].legs[0].i, t[1].open), (-1., 3, true));
    }
    #[test]
    fn a_close_inside_the_lines_does_nothing() {
        assert!(ctx_run(&[(10., 12., 8., 10.), (10., 11., 9., 10.5), (10., 11., 9., 10.)]).is_empty());
    }
    /// Dumps the card's trades on one ticker of us_data.csv (KRTEP_CSV, KRTEP_T, KRTEP_DUMP) for authors/catalog-1214/k4/krtep_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(csv), Ok(tk), Ok(out)) = (std::env::var("KRTEP_CSV"), std::env::var("KRTEP_T"), std::env::var("KRTEP_DUMP")) else { return };
        let mut r: Vec<crate::Row> = Vec::new();
        for l in std::fs::read_to_string(csv).unwrap().lines().skip(1) {
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != tk { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            r.push(crate::Row { ticker: tk.clone(), date: format!("{}-{}-{}", d[2], d[1], d[0]), open: c[2].parse().unwrap(), high: c[3].parse().unwrap(), low: c[4].parse().unwrap(), close: c[5].parse().unwrap(), volume: None });
        }
        r.sort_by(|a, b| a.date.cmp(&b.date));
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap();
        let mut s = String::new();
        for tr in &t { s += &format!("{}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.reason, tr.legs[0].px, tr.exit_px, tr.open); }
        std::fs::write(out, s).unwrap();
    }
}
