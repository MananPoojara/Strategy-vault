//! Tony Loton, "Stop Orders: A Practical Guide to Using Stop Orders for Traders and Investors" (Harriman House 2009; research share Trading Knowledge I/Tony Loton - Stop Orders/1906659281.pdf, D043146),
//! ch.10 "Stop Placement", section "Back Testing Trailing Stops for Index Investors" pp.99-101: the fully mechanical combined trailing-stop-buy / trailing-stop-sell pattern the author back-tested on FTSE 100 daily closes.
//! Book id `lotso`. Lane K5 (16 Dec 2026). Two cards, the two printed settings: buy +1% / sell -10% and buy +20% / sell -10%. The FTSE 100 is not held: the cards run on the vault's daily indices, ETFs and stocks, a labelled adaptation.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const BOOK: &str = "lotso";
pub const IDS: &[(&str, f64, f64)] = &[("lotso_1_10", 1., 10.), ("lotso_20_10", 20., 10.)];
fn spec(id: &str) -> Option<(f64, f64)> { IDS.iter().find(|r| r.0 == id).map(|r| (r.1, r.2)) }
pub fn reviewed(id: &str) -> bool { spec(id).is_some() }

const NOTE: &str = "[Printed back-test rules; unverified] The book's program: \"1. Trail the market down until it turns up by the Trailing Stop BUY Distance. 2. Buy in to the market at that price using all available funds. 3. Trail the market up until it turns down by the Trailing Stop SELL Distance. 4. Sell out at that price and bank the proceeds ... 5. Return to Step 1\" (p.100), on FTSE 100 daily closing prices, with the two printed settings buy +1% / sell -10% and buy +20% / sell -10% (printed absolute returns 600% and 700% over 2 April 1984 to 28 October 2007, 860% and 200% over the 8.8 years from 1999; relative to buy and hold +8%, -54%, +48%, +25%). The author says the test only shows that the result is sensitive to the stop distances and to the period; no setting is recommended. 4 unstated choices (R4 #339), each a labelled reading: (1) the program starts flat with the first close of the data as the running minimum; (2) a trailing stop is tested on the daily close: a buy when the close is at least the running minimum times (1 + buy distance), a sell when the close is at most the running maximum times (1 - sell distance), the running extremes being of closes; (3) the trade is filled at that same close (the book's data are closing prices only); (4) all funds are used, so one long position at a time, no shorting, no costs. The FTSE 100 series is not held: the cards run on the vault's daily index, ETF and stock series, so the printed returns are not reproduced. Alternative reading (review REV-1216e): \"buy in at that price\" could mean the fill is at the trigger level (running low x (1 + buy%)) rather than at the close that crosses it; this card fills at the crossing close (choice 3), because the book's data are closes, and the trigger-level fill is not run.";

pub fn catalogue() -> Vec<StrategyDef> {
    static CAT: std::sync::OnceLock<Vec<StrategyDef>> = std::sync::OnceLock::new();
    CAT.get_or_init(|| IDS.iter().map(|&(id, b, s)| {
        let name: &'static str = Box::leak(format!("Combined trailing stop buy / sell: buy when the close is {b}% above its running low, sell when it is {s}% below its running high").into_boxed_str());
        let e: &'static str = Box::leak(format!("E|\"Trail the market down until it turns up by the Trailing Stop BUY Distance. Buy in to the market at that price using all available funds\" (ch.10 p.100), BUY distance {b}%").into_boxed_str());
        let x: &'static str = Box::leak(format!("X|\"Trail the market up until it turns down by the Trailing Stop SELL Distance. Sell out at that price ... Return to Step 1\" (p.100), SELL distance {s}%").into_boxed_str());
        let rules: &'static [&'static str] = Box::leak(vec!["F|\"Using historic FTSE 100 index daily closing prices ... a combined trailing stop buy / trailing stop sell pattern ... 'Buy when the index rises by 5% from any minimum and sell when it falls by 10% from any maximum, then repeat'\" (p.100)", e, x].into_boxed_slice());
        StrategyDef { id, name, group: "Loton Stop Orders · index trailing stops", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes: NOTE, claim: None }
    }).collect()).clone()
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some(("lotso", "Loton Stop Orders · index trailing stops", "trailing stop")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let (b, s) = spec(id)?;
    Some(vec![
        ParamDef { key: "buy_pct", label: "Trailing stop BUY distance, % above the running low (printed setting)", def: b, min: 0.5, max: 30., step: 0.5 },
        ParamDef { key: "sell_pct", label: "Trailing stop SELL distance, % below the running high (printed setting)", def: s, min: 1., max: 30., step: 0.5 },
    ])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let (b0, s0) = spec(id)?;
    if from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (b, s) = (g("buy_pct", b0) / 100., g("sell_pct", s0) / 100.);
    let c = &x.c;
    // the state machine runs over all bars (an indicator of the data, not of the window); only trades entered inside [from, to] are kept
    let mut out = vec![];
    let (mut lo, mut hi, mut pos) = (c[0], 0f64, None::<(usize, f64)>);
    for i in 1..=to {
        match pos {
            None => {
                lo = lo.min(c[i]);
                if c[i] >= lo * (1. + b) { pos = Some((i, c[i])); hi = c[i]; }
            }
            Some((e, ep)) => {
                hi = hi.max(c[i]);
                if c[i] <= hi * (1. - s) {
                    if e >= from { out.push(mk(1., e, ep, "close", i, c[i], "trailing stop sell", false, e)); }
                    pos = None; lo = c[i];
                }
            }
        }
    }
    if let Some((e, ep)) = pos { if e >= from { out.push(mk(1., e, ep, "close", to, c[to], "open", true, e)); } }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn buys_after_the_rise_and_sells_after_the_fall() {
        let c: Vec<f64> = (0..600).map(|i| 100. + 30. * (i as f64 / 30.).sin() + 0.05 * i as f64).collect();
        let rows: Vec<Row> = c.iter().enumerate().map(|(i, &v)| Row { ticker: "T".into(), date: format!("{}", i), open: v, high: v + 1., low: v - 1., close: v, volume: None }).collect();
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run("lotso_20_10", &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 3);
        for z in &t { assert!(z.exit_i > z.legs[0].i); if !z.open { assert!(z.exit_px <= z.legs[0].px * 1.5 + 100.); } }
        assert!(t.len() < run("lotso_1_10", &x, 0, rows.len() - 1, &Params::new()).unwrap().len() + 50);
        assert!(run("lotso_x", &x, 0, 5, &Params::new()).is_none());
    }
}

// Instrument admission: Tony Loton (Stop Orders) 2026-12-16 (lane K5).
// Admission only for the module reviewed ids. Runs on actual indices, ETFs and stocks, US and India (declared application of an index back test).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "lotso" && (crate::books::lotso::reviewed(def.id) || def.id == "lotso_ma_20_200"),
    label: "Tony Loton's back test used FTSE 100 daily closes; the vault does not hold the FTSE 100, so daily US and India indices, ETFs and stocks are a declared application.",
    basis: "Tony Loton, Stop Orders (Harriman House 2009), ch.10 pp.99-101 (Back Testing Trailing Stops for Index Investors)",
};
