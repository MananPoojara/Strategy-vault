//! Braden Glett, 'Five Minute Investing' (Investopedia University, 2005), Chapter 7 'The Reverse Scale Strategy': equal-dollar purchases at every
//! 50 percent step above the initial purchase, the whole position sold when the price falls back to the previous decision point. Book id `fmirs`.
//! Lane K2 (catalogue 15 Dec 2026, D056587). Reference authors/catalog-1214/K2/fmirs_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "fmirs";
const ID: &str = "fmirs_reverse_scale";

const NOTE: &str = "[4 card-specific unstated choices (R4 #339)] (1) One campaign per run, starting at the close of the run's first bar: the book picks the stock with the stock-picking criteria of its earlier chapters (not in this chapter) and says to 'start over with another more promising issue' after a sell-out, so the card does not buy again. (2) A decision point counts as reached on the first daily close at or above it and the purchase is made at that close (the book gives no fill price); the sell-out is made at the close that is at or below the previous decision point; a close that clears several decision points buys once for each, all at that close. (3) The loss-cutting point below the entry is the entry price divided by 1.5 (the table prints 13 1/4 for an entry of 20; 20/1.5 = 13.33). The decision points start at the price paid for the first purchase (the next open; the signal close with fill = 1) and go on rising for as long as the price does, so the sell point keeps moving up after point 4 (p.6). (4) The unit allocation is split into the example table's 5 equal-dollar purchases (the initial entry and decision points 1-4, each one fifth); there is no purchase beyond decision point 4 because the engine's unit allocation cannot hold more (the book says 'as far as you need to go'); the sell point still rises. Share counts are not rounded to whole shares.";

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
    // R4 #893 (5), p.5: decision points are counted from the price actually paid; the leg stays at the signal close for the fill step to move
    let p0 = if crate::connors::at_close(p) { c[from] } else { match crate::connors::next_real(x, from, to) { Some(f) => x.o[f], None => return Some(Vec::new()) } };
    let level = |k: i32| p0 * step.powi(k);
    let mut legs = vec![Leg { i: from, px: c[from], w: 0.2 }];
    let mut k: i32 = 0; // highest decision point reached
    let mk = |legs: Vec<Leg>, t: usize, why: &str, open: bool| Trade { dir: 1., legs, exit_i: t, exit_px: c[t], reason: why.into(), entry_kind: "close", signal_i: t, open, exits: vec![] };
    let mut out = None;
    for t in from + 1..=to {
        if k == 0 && c[t] <= p0 / step { out = Some(mk(legs.clone(), t, "loss-cutting point", false)); break; }
        if k >= 1 && c[t] <= level(k - 1) { out = Some(mk(legs.clone(), t, "back to previous decision point", false)); break; }
        while c[t] >= level(k + 1) { k += 1; if legs.len() < 5 { legs.push(Leg { i: t, px: c[t], w: 0.2 }); } }
    }
    let mut out = vec![out.unwrap_or_else(|| mk(legs, to, "open", true))];
    // filled here, not by the engine's NEXT_OPEN step: the module needs the fill choice for p0, and every leg must enter that step at its signal close
    if !crate::connors::at_close(p) { crate::connors::next_open(x, &mut out, to, true, true); }
    Some(out)
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "fmirs",
    label: "The book describes the Reverse Scale Strategy for a portfolio of US stocks; runs on actual stocks, indices and ETFs, US and India, are a declared application, not the author's test.",
    basis: "Braden Glett, Five Minute Investing (Investopedia University, 2005), Chapter 7 The Reverse Scale Strategy: equal-dollar purchases at decision points 50 percent apart, sell out on a retreat to the previous decision point (example table with an entry of 20).",
};

#[cfg(test)]
mod tests {
    use super::*;
    fn path(v: &[(f64, f64)]) -> Vec<Trade> {
        let r: Vec<crate::Row> = v.iter().enumerate().map(|(i, &(o, c))| crate::Row { ticker: "T".into(), date: format!("2020-01-{:02}", i + 1), open: o, high: o.max(c), low: o.min(c), close: c, volume: Some(1.) }).collect();
        served(&r, Params::new())
    }
    fn served(r: &[crate::Row], p: Params) -> Vec<Trade> { crate::connors::run(ID, &Ctx::new(r, r, &[]), 0, r.len() - 1, &p).unwrap() }
    /// K6 review of 601f8dbed: through the served entry point every leg and the exit carry the price of their own fill bar.
    #[test]
    fn served_fills_are_priced_on_their_own_bar() {
        let v = [(100., 100.), (110., 112.), (150., 160.), (160., 166.), (168., 167.), (167., 110.), (105., 104.)];
        let r: Vec<crate::Row> = v.iter().enumerate().map(|(i, &(o, c))| crate::Row { ticker: "T".into(), date: format!("2020-01-{:02}", i + 1), open: o, high: o.max(c), low: o.min(c), close: c, volume: Some(1.) }).collect();
        let t = served(&r, Params::new());
        assert_eq!(t[0].legs.iter().map(|g| (g.i, g.px)).collect::<Vec<_>>(), vec![(1, 110.), (4, 168.)]);
        assert_eq!((t[0].signal_i, t[0].exit_i, t[0].exit_px, t[0].entry_kind), (5, 6, 105., "open"));
        let t = served(&r, Params::from([("fill".to_string(), 1.)]));
        assert_eq!(t[0].legs.iter().map(|g| (g.i, g.px)).collect::<Vec<_>>(), vec![(0, 100.), (2, 160.)]);
        assert_eq!((t[0].signal_i, t[0].exit_i, t[0].exit_px), (6, 6, 104.));
    }
    /// R4 #893 (5), p.5: the chart begins at the initial purchase price (the next open), not at the signal close.
    #[test]
    fn levels_start_at_the_purchase_price() {
        let t = path(&[(100., 100.), (110., 112.), (150., 160.), (160., 166.), (166., 167.)]);
        assert_eq!(t[0].legs.iter().map(|g| g.i).collect::<Vec<_>>(), vec![1, 4]);
    }
    /// R4 #893 (5), p.6: the decision points go on "as far as you need to go"; five purchases, the sell point keeps rising.
    #[test]
    fn the_sell_point_rises_past_point_four() {
        let t = path(&[(100., 100.), (100., 100.), (100., 800.), (800., 1200.), (1200., 750.), (750., 750.)]);
        assert!(t[0].legs.len() == 5 && !t[0].open && t[0].exit_i == 5, "{:?}", (t[0].legs.len(), t[0].exit_i, t[0].open));
    }
    #[test]
    fn one_campaign() {
        let r = super::super::sctraub::tests::bars(900);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert!(t[0].legs.windows(2).all(|w| w[1].px > w[0].px));
    }
}
