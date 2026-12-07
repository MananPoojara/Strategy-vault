//! Callum Henderson, "Currency Strategy: The Practitioner's Guide to Currency Investing, Hedging and Forecasting" (Wiley 2002), sections 8.7.2 and 10.10.6 'Trend-Following Strategy'
//! (research share USB HDD 2/tRADING KNO-2/Callum Henderson - Currency Strategy, PDF pages 186-188 and 220-221): the Lequeux-Acar 32 / 61 / 117-day moving-average hedge ratio.
//! Book id `hndcs`. Lane K1 (row Q558T3592). Independent reference authors/conv-1123/K1/t3592/hndcs_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "hndcs";
const ID: &str = "hndcs_trend_hedge";

const NOTE: &str = "[Declared readings + adaptation (R4 #340); 3 card-specific unstated choices] Section 8.7.2: 'an equally weighted portfolio based on three moving averages of 32, 61 and 117 days ... if the spot exchange rate is above all three moving averages, hedge the foreign currency exposure 100%. If it is above only two out of the three moving averages, hedge one-third of the position. In all other cases, leave the position unhedged.' The example (p.169 of the book) is a euro-based manager with US assets hedging when euro-dollar is above the averages, so the hedge is held long the currency: weight 1, 1/3 or 0. Adaptation: spot rates are not held; it runs on the Norgate currency futures continuous contracts (US dollars per unit, back-adjusted); the underlying assets and the forward points are not modelled, only the hedge position. Choices: (1) simple averages of daily closes including the day, 'above' meaning strictly above; (2) the ratio is read every close and changed at the next open; (3) a cut from 100% to one third is booked as closing the position and reopening one third at the same open (so costs include that third's round trip), an increase adds the extra two thirds at the open. No performance figures are printed for this rule.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Henderson / Lequeux-Acar currency trend hedge: 100% above the 32, 61 and 117-day averages, one third above two, else none", group: "Henderson · Currency Strategy", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"an equally weighted portfolio based on three moving averages of 32, 61 and 117 days\" (section 8.7.2)",
            "E|\"if the spot exchange rate is above all three moving averages, hedge the foreign currency exposure 100%. If it is above only two out of the three moving averages, hedge one-third of the position.\"",
            "X|\"In all other cases, leave the position unhedged.\""],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("hndcs_trend_hedge", "Henderson currency trend hedge", "three-average hedge ratio")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("ma1", "First moving average, days (printed 32)", 32., 5., 100., 1.), p("ma2", "Second moving average (printed 61)", 61., 10., 150., 1.), p("ma3", "Third moving average (printed 117)", 117., 20., 250., 1.), p("part", "Hedge ratio above two of the three (printed one third)", 1.0 / 3.0, 0., 1., 0.01)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let len = [g("ma1", 32.), g("ma2", 61.), g("ma3", 117.)].map(|v| v.round().max(1.0) as usize);
    let part = g("part", 1.0 / 3.0);
    let (c, o) = (&x.c, &x.o);
    let longest = len.into_iter().max().unwrap();
    let mut out = Vec::new();
    let mut cur: Option<(Trade, f64)> = None; // open position and its hedge ratio
    let open = |i: usize, w: f64| Trade { dir: 1.0, legs: vec![Leg { i, px: o[i], w }], exit_i: i, exit_px: o[i], reason: "open".into(), entry_kind: "open", signal_i: i - 1, open: true, exits: vec![] };
    for t in from.max(longest - 1)..to {
        let above = len.iter().filter(|&&n| c[t] - c[t + 1 - n..=t].iter().sum::<f64>() / n as f64 > 1e-8).count();
        let want = match above { 3 => 1.0, 2 => part, _ => 0.0 };
        let have = cur.as_ref().map_or(0.0, |q| q.1);
        if (want - have).abs() < 1e-12 { continue; }
        let f = t + 1;
        if want > have {
            match cur.as_mut() { Some((tr, w)) => { tr.legs.push(Leg { i: f, px: o[f], w: want - have }); *w = want; } None => cur = Some((open(f, want), want)) }
        } else {
            let (mut tr, _) = cur.take().unwrap();
            tr.exit_i = f; tr.exit_px = o[f]; tr.open = false; tr.reason = if want > 0.0 { "cut to the lower ratio".into() } else { "unhedged".into() };
            out.push(tr);
            if want > 0.0 { cur = Some((open(f, want), want)); }
        }
    }
    if let Some((mut tr, _)) = cur { tr.exit_i = to; tr.exit_px = c[to]; out.push(tr); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hndcs_ratio_never_exceeds_one() {
        let r = super::super::sctraub::tests::bars(900);
        let x = Ctx::new(&r, &r, &[]);
        for t in run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap() { assert!(t.legs.iter().map(|l| l.w).sum::<f64>() <= 1.0 + 1e-9 && t.exit_i >= t.legs[0].i); }
    }
}
