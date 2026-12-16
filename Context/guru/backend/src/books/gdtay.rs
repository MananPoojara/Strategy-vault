//! George Douglass Taylor, 'The Taylor Trading Technique' (Traders Press reprint), the Three Day Method of ch.XIII (pdf p.10, 14-15, 55-56, 63-64, 78, 81), long side. Book id `gdtay`.
//! Lane K4 (catalogue-1214, D001222; lead audit 16 Dec 2026 found the rule). The daily 'Book' method (first / last high and low, support, dullness) is tape reading and is not coded;
//! the optional short side is not coded. Independent reference authors/catalog-1214/k4/gdtay_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "gdtay";
const ID: &str = "gdtay_three_day";
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "Taylor applies the Three Day Method to grain futures (May wheat and corn 1947-48) and to active NYSE stocks; it runs on daily bars of actual stocks, ETFs and indices (US and NSE), one per run (R4 #340).",
    basis: "George Douglass Taylor, The Taylor Trading Technique pdf pp.10, 14-15, 55-56, 63-64, 78-81; independent check authors/catalog-1214/k4/gdtay_ref.py.",
};

const NOTE: &str = "[4 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The book prints (pdf p.10, 14-15, 55-56, 63-64, 78, 81): the days are labelled in a fixed rotation that is never changed, starting from the lowest price of the first ten days, 'we designate as a Buying Day. The high of the day before ... make it a Short Sale Day. the high going back one more day ... make it a Selling Day'; 'On a Buying Day buy at or below the low of the previous day'; 'you do your buying on a Buying Day and hold on, even though this low is violated ... wait for your Selling Objective which is the penetration or failure to penetrate the Selling Day High on a Short Sale Day ... At your Selling Objective you must sell out, either way'; no price stop. The book reports 100 three-day swings in May wheat and May corn 1947-48 (89 and 88 gains, 54 and 57 sold through the high), tallied from the Buying Day low to the high of the second Selling Day, not fill-realistic. Unstated: (1) a Buying Day that never trades down to the previous day's low is skipped (no trade); (2) when the Selling Day high is not reached the position is sold at the close of the Short Sale Day; (3) a gap open through the limit fills at the open (buy at the open when it opens at or below the previous low, sell at the open when it opens at or above the previous high); (4) the cycle starts on the lowest low of the first ten bars of the run, and the rotation is Buying Day, Selling Day, Short Sale Day on consecutive bars, so the buy limit is the previous Short Sale Day's low and the sell limit the Selling Day's high. Because the rotation is anchored on the first ten bars of the run, its phase (which bar is a Buying Day) depends on the run's start date: a different start date gives a different set of swings, as in the book (the cycle starts where the trader starts). Long side only; no costs. The run's last bar closes an open trade.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Three Day Method: buy at the prior low on the Buying Day, sell at the Selling Day high on the Short Sale Day", group: "Taylor · Three Day Method", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|Days rotate in a fixed three-day order from the lowest low of the first ten days: Buying Day, Selling Day, Short Sale Day (pdf p.10, 78)",
            "E|\"On a Buying Day buy at or below the low of the previous day\" (pdf p.14, 63)",
            "X|hold through the Selling Day; \"sell out\" at the penetration of the Selling Day high on the Short Sale Day, or that day if it is not reached; no price stop (pdf p.15, 56, 64, 81)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("gdtay_three_day", "Three Day Method", "fixed three-day swing")) }
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    if from + 10 > to || to >= x.r.len() { return Some(Vec::new()); }
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    if (from..=to).any(|i| ![o[i], h[i], l[i], c[i]].iter().all(|v| v.is_finite())) { return Some(Vec::new()); }
    let mut a = from;
    for i in from..from + 10 { if l[i] < l[a] { a = i; } }
    let mut out = Vec::new();
    let mut b = a;
    while b <= to {
        if b > from {
            let lim = l[b - 1];
            let fill = if o[b] <= lim { Some((o[b], "open")) } else if l[b] <= lim { Some((lim, "stop")) } else { None };
            if let Some((px, kind)) = fill {
                let ex = b + 2;
                if ex > to {
                    out.push(Trade { dir: 1., legs: vec![Leg { i: b, px, w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: kind, signal_i: b, open: true, exits: vec![] });
                    break;
                }
                let tgt = h[b + 1];
                let (xp, why) = if o[ex] >= tgt { (o[ex], "Selling Day high (gap)") } else if h[ex] >= tgt { (tgt, "Selling Day high") } else { (c[ex], "Short Sale Day close") };
                out.push(Trade { dir: 1., legs: vec![Leg { i: b, px, w: 1. }], exit_i: ex, exit_px: xp, reason: why.into(), entry_kind: kind, signal_i: b, open: false, exits: vec![] });
            }
        }
        b += 3;
    }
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
    fn buys_the_prior_low_on_the_buying_day_and_sells_the_selling_day_high() {
        // ten flat bars, the lowest low on bar 3 (low 98) -> Buying Days 3, 6, 9, 12
        let mut v: Vec<(f64, f64, f64, f64)> = (0..10).map(|_| (100., 101., 99., 100.)).collect();
        v[3] = (100., 101., 98., 100.);
        v.push((100., 102., 99.5, 101.)); // 10: Selling Day of the 9 cycle (9 is the Buying Day)
        v.push((101., 105., 100., 104.)); // 11: Short Sale Day: high 105 >= 102 -> sell at 102
        let t = ctx_run(&v);
        // the anchor bar 3 is the first Buying Day: previous low 99, bar 3 trades down to 98 -> fill at 99; Selling Day 4 high 101, bar 5 high 101 -> sell at 101
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (3, 99., 5, 101.));
        assert_eq!((t[1].legs[0].i, t[1].legs[0].px, t[1].exit_i, t[1].exit_px), (6, 99., 8, 101.));
        // Buying Day 9: Selling Day 10 high 102; bar 11 high 105 -> sell at 102
        assert_eq!((t[2].legs[0].i, t[2].legs[0].px, t[2].exit_i, t[2].exit_px), (9, 99., 11, 102.));
    }
    #[test]
    fn a_buying_day_that_stays_above_the_prior_low_is_skipped() {
        let mut v: Vec<(f64, f64, f64, f64)> = (0..10).map(|_| (100., 101., 99., 100.)).collect();
        v[3] = (100., 101., 98., 100.);
        v[6] = (101., 102., 100., 101.); // low 100 > prior low 99: skipped
        v[9] = (101., 102., 100., 101.);
        assert!(ctx_run(&v).is_empty());
    }
    /// Dumps the card's trades on one ticker of us_data.csv (GDTAY_CSV, GDTAY_T, GDTAY_DUMP) for authors/catalog-1214/k4/gdtay_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(csv), Ok(tk), Ok(out)) = (std::env::var("GDTAY_CSV"), std::env::var("GDTAY_T"), std::env::var("GDTAY_DUMP")) else { return };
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
