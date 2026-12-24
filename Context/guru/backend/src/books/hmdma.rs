//! Michael Heydt, "Mastering pandas for Finance" (Packt 2015), chapter 7 'Algorithmic trading', the Zipline DualMovingAverage algorithm on AAPL (printed pp.192-194): a 100-day and a 400-day moving average of the price; when the short average is
//! above the long one and the algorithm is not invested it orders a target of +100 shares and sets invested; when it is below and invested it orders a target of -100 shares and clears invested. Catalogue book D000737, text D000737.txt.
//! Book id `hmdma`. Lane K2 (catalogue 1214, 17 Dec 2026). Independent check authors/catalog-1214/K2w/hmdma_cmp.py. The chapter's second algorithm (PEP / KO pairs trade, pp.198-201) is a two-stock spread and is not coded here.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;
use super::wsfc::sma;

pub const BOOK: &str = "hmdma";
pub const ID: &str = "hmdma_dual";
pub fn reviewed(id: &str) -> bool { id == ID }

pub const NOTE: &str = "[4 card-specific unstated choices (R4 #339), numbered one per item; a textbook demonstration algorithm: the book prints 'buy up to 100 shares' and 'sell it all' and runs 1990-2001 on AAPL with no result figures that can be compared] Printed code: short = 100-day average of the price, long = 400-day average; if short > long and not invested: order_target(+100), invested = True; elif short < long and invested: order_target(-100), invested = False. (1) The printed order_target(-100) is a target of MINUS 100 shares although the comment says 'sell it all': [R4 #723] the card follows the prose ('we will sell all of our stock') and the comment and goes flat, and side = 0 runs the code as printed (reverse to short); the first trade waits for the first bar with short above long. (2) Zipline fills an order placed in the handle_data of bar t at the next bar, which the card reads as the close of bar t+1 (the daily Zipline price). (3) The price is the close of the series. (4) The average windows are full (no signal before 400 bars exist). Labelled engine conventions, not counted: one position, fully invested in the allocation (the 100 shares are a demo size), no costs, a position still open is marked at the last close.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Heydt dual moving average crossover (Zipline demo): 100-day over 400-day average, long or flat", group: "Heydt · Mastering pandas for Finance",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|short = 100-day moving average of the price, long = 400-day moving average (ch.7, pp.192-194)",
            "E|\"if short_mavg > long_mavg and not self.invested: order_target('AAPL', 100)\" (buy up to 100 shares)",
            "X|\"elif short_mavg < long_mavg and self.invested: order_target('AAPL', -100)\" (\"we will sell all of our stock\": the card goes flat; the printed target of minus 100 is the option side = 0)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some(("hmdma", "Heydt dual moving average", "100 / 400 day crossover")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    reviewed(id).then(|| vec![ParamDef { key: "fast", label: "Short average, days (100)", def: 100., min: 5., max: 200., step: 5. }, ParamDef { key: "slow", label: "Long average, days (400)", def: 400., min: 20., max: 800., step: 10. },
        ParamDef { key: "side", label: "1 = long or flat ('sell all'); 0 = as the printed code runs, target -100 (short)", def: 1., min: 0., max: 1., step: 1. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (f, s) = (g("fast").round() as usize, g("slow").round() as usize);
    let c = &x.c;
    let (sf, ss) = (sma(c, f), sma(c, s));
    // events: (signal bar, direction); invested starts false at `from`
    let mut ev: Vec<(usize, f64)> = vec![];
    let mut invested = false;
    for t in from..to {
        if !(sf[t].is_finite() && ss[t].is_finite()) { continue; }
        if sf[t] > ss[t] && !invested { ev.push((t, 1.)); invested = true; }
        else if sf[t] < ss[t] && invested { ev.push((t, -1.)); invested = false; }
    }
    let mut out = vec![];
    for (k, &(t, d)) in ev.iter().enumerate() {
        let e = t + 1;
        match ev.get(k + 1) {
            Some(&(t2, _)) => out.push(mk(d, e, c[e], "close", t2 + 1, c[t2 + 1], "reverse", false, t)),
            None => out.push(mk(d, e, c[e], "close", to, c[to], "open", true, t)),
        }
    }
    if g("side") >= 0.5 { // R4 #723: trades never overlap, so long or flat = the longs of the reversing run
        out.retain(|t| t.dir > 0.);
        for t in &mut out { if t.reason == "reverse" { t.reason = "sell signal".into(); } }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unknown_id_is_refused() {
        let r: Vec<crate::Row> = (0..40).map(|i| crate::Row { ticker: "X".into(), date: format!("{:05}", i), open: 100., high: 101., low: 99., close: 100., volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        assert!(run("hmdma_x", &x, 0, 30, &Params::new()).is_none());
    }
}
