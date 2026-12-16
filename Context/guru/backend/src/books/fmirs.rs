//! Braden Glett, 'Five Minute Investing' (Investopedia University, 2005), Chapter 7 'The Reverse Scale Strategy': equal-dollar purchases at every
//! 50 percent step above the initial purchase, the whole position sold when the price falls back to the previous decision point. Book id `fmirs`.
//! Lane K2 (catalogue 15 Dec 2026, D056587). Reference authors/catalog-1214/K2/fmirs_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "fmirs";
const ID: &str = "fmirs_reverse_scale";

const NOTE: &str = "[4 card-specific unstated choices (R4 #339)] (1) One campaign per run, starting at the close of the run's first bar: the book picks the stock with the stock-picking criteria of its earlier chapters (not in this chapter) and says to 'start over with another more promising issue' after a sell-out, so the card does not buy again. (2) A decision point counts as reached on the first daily close at or above it and the purchase is made at that close (the book gives no fill price); the sell-out is made at the close that is at or below the previous decision point; a close that clears several decision points buys once for each, all at that close. (3) The loss-cutting point below the entry is the entry price divided by 1.5 (the table prints 13 1/4 for an entry of 20; 20/1.5 = 13.33). (4) The unit allocation is split into the example table's 5 equal-dollar purchases (the initial entry and decision points 1-4, each one fifth); there is no purchase beyond decision point 4 because the engine's unit allocation cannot hold more (the book says 'as far as you need to go'). Share counts are not rounded to whole shares.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Reverse Scale Strategy (equal dollars at every 50 percent higher decision point)", group: "Glett · Five Minute Investing", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"our chart begins at the initial purchase price and goes up, each succeeding decision point being 50% higher than the previous one ... We will invest an additional designated number of dollars at each price level as that level is reached - and only if it is reached\"; the amount is \"the same as our initial position in dollars\" (Ch.7, example table: 20, 30, 45, 67 1/2, 101 1/4)",
            "X|\"Whenever our stock increases to reach a decision point and then retreats all the way back to a previous decision point, we will sell out our entire position in the stock\"; the table shows a loss-cutting point below the entry (13 1/4 for an entry of 20)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("fmirs_reverse_scale", "Reverse scale", "pyramiding")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![ParamDef { key: "step", label: "Decision-point multiple (printed 1.5 = 50 percent)", def: 1.5, min: 1.1, max: 3., step: 0.1 }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    let step = p.get("step").copied().unwrap_or(1.5).max(1.01);
    let c = &x.c;
    let p0 = c[from];
    let level = |k: i32| p0 * step.powi(k);
    let mut legs = vec![Leg { i: from, px: p0, w: 0.2 }];
    let mut k: i32 = 0; // highest decision point reached
    let mk = |legs: Vec<Leg>, t: usize, why: &str, open: bool| Trade { dir: 1., legs, exit_i: t, exit_px: c[t], reason: why.into(), entry_kind: "close", signal_i: from, open, exits: vec![] };
    for t in from + 1..=to {
        if k == 0 && c[t] <= p0 / step { return Some(vec![mk(legs, t, "loss-cutting point", false)]); }
        if k >= 1 && c[t] <= level(k - 1) { return Some(vec![mk(legs, t, "back to previous decision point", false)]); }
        while k < 4 && c[t] >= level(k + 1) { k += 1; legs.push(Leg { i: t, px: c[t], w: 0.2 }); }
    }
    Some(vec![mk(legs, to, "open", true)])
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "fmirs",
    label: "The book describes the Reverse Scale Strategy for a portfolio of US stocks; runs on actual stocks, indices and ETFs, US and India, are a declared application, not the author's test.",
    basis: "Braden Glett, Five Minute Investing (Investopedia University, 2005), Chapter 7 The Reverse Scale Strategy: equal-dollar purchases at decision points 50 percent apart, sell out on a retreat to the previous decision point (example table with an entry of 20).",
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_campaign() {
        let r = super::super::sctraub::tests::bars(900);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert!(t[0].legs.windows(2).all(|w| w[1].px > w[0].px));
    }
}
