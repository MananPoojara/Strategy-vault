//! Aidan J. McNamara & Martha A. Brozyna, "Contrarian Ripple Trading" (Wiley 2008; book id `mcripple`, catalogue row D001549), Chapter 5 "What to Buy, When to Sell" (printed p.62-75, p.72-75):
//! buy a stock "when both the market (the Dow Jones Industrial Average) and the price of our chosen stock are moving down in relation to their previous close", when the stock is "closer to its
//! lows for the year than when it is flirting with its highs"; "buy 100 shares, unless the stock ... is trading at a price of less than $30 or so when we consider buying 200"; no stop loss;
//! "You sell when you make a predetermined profit" of $40 net. Lane K6 (15 Dec 2026). Reference authors/conv-1214/K6/mcripple_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "mcripple";
const ID: &str = "mcripple_dip";
pub const SERIES: &[&str] = &["DJ_INDUSTRIAL"];

const NOTE: &str = "[Declared adaptation (R4 #340) + 4 counted unstated choices (#339/#400)] The book prints the buy and sell rule in words and its own trade list for a handful of stocks (Appendixes A-C, 26 months, not reproducible: the stocks, quantities and add-on purchases are the authors' diary), so nothing is compared (R4 #368). Run on US stocks (S&P 500 basket) with the Norgate $DJI close as the market, which ends on 2020-09-04, so a run stops there. Scaled adaptation of the dollar target: the vault's US prices are split-adjusted, so a fixed dollar amount per share is not the book's; the book's $40 net on a position of 100 shares of a $30-$90 stock (about $4,000 invested) is read as a profit target of 1% of the purchase price ($50 from late 2005 = 1.25%), a declared adaptation. (1) 'Moving down in relation to the previous close' = the close below the previous close for both the stock and the Dow, bought at that close; 'closer to its lows than to its highs' = the close below the midpoint of the 252-session high-low range (the book: 'no hard and fast rule - more art than science'). (2) The target is 1% of the purchase price, costs ignored (the share count, 100 or 200 below $30, drops out of a percentage target). (3) The position is sold at the target when a later bar's high reaches it (at the open if the bar opens above it); there is no stop and no time exit (the book holds for 'weeks or maybe months'), a position still open at the end is marked at the last close. (4) One position per stock at a time; the second and third purchases 'a dollar or two lower' and the ripple re-buy at 'the same or a lower price' are not coded.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Contrarian ripple: buy a stock in the lower half of its year range on a day the Dow and the stock both fall, sell at a 1% profit (the book's $40 scaled), no stop", group: "Contrarian Ripple Trading · Chapter 5", dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: SERIES, book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
            "F|\"an established, large-capitalization stock is a better buy when it is closer to its lows for the year than when it is flirting with its highs\" (the 52-week range, p.201 and Chapter 4)",
            "E|\"we buy when both the market and the price of our chosen stock are moving down in relation to their previous close\" (p.72); \"buy 100 shares, unless the stock ... is trading at a price of less than $30 or so when we consider buying 200\" (p.73)",
            "X|\"You sell when you make a predetermined profit\": $40 net of commissions, $50 from late 2005 (p.74-75), read as 1% of the purchase price (scaled adaptation); no stop loss (p.74)",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("mcripple_dip", "Contrarian ripple", "Dow and stock down, lower half of the year range, fixed profit")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("profit", "Profit target, % of the purchase price (the book's $40 on about $4,000; 1.25 for the $50 of late 2005)", 1., 0.25, 5., 0.25), p("range", "Year range, sessions (52 weeks)", 252., 20., 520., 1.), crate::connors::fill_param()])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let Some(dow) = x.series("DJ_INDUSTRIAL") else { return Some(vec![]) };
    if dow.len() != x.c.len() { return Some(vec![]); }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (profit, yr) = (g("profit", 1.) / 100., g("range", 252.).round().max(5.) as usize);
    let (h, l, c, o) = (&x.h, &x.l, &x.c, &x.o);
    let mut out = Vec::new();
    let mut pos: Option<(usize, f64, f64)> = None; // entry bar, entry price, target price
    let close_fill = crate::connors::at_close(p);
    let kind = if close_fill { "close" } else { "open" };
    for t in from.max(yr)..=to {
        if let Some((e, ep, tp)) = pos {
            if (t > e || (!close_fill && t == e)) && h[t] >= tp {
                let px = o[t].max(tp);
                out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: t, exit_px: px, reason: "profit target".into(), entry_kind: kind, signal_i: if close_fill { e } else { e - 1 }, open: false, exits: vec![] });
                pos = None;
            }
        }
        if pos.is_some() || t < 1 || !(dow[t].is_finite() && dow[t - 1].is_finite()) { continue; }
        let (hi, lo) = (h[t + 1 - yr..=t].iter().cloned().fold(f64::MIN, f64::max), l[t + 1 - yr..=t].iter().cloned().fold(f64::MAX, f64::min));
        if dow[t] < dow[t - 1] && c[t] < c[t - 1] && c[t] < (hi + lo) / 2. {
            let (e, px) = if close_fill { (t, c[t]) } else { match crate::connors::next_real(x, t, to) { Some(j) => (j, o[j]), None => continue } };
            pos = Some((e, px, px * (1. + profit)));
        }
    }
    if let Some((e, ep, _)) = pos { out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: kind, signal_i: if close_fill { e } else { e - 1 }, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn buys_a_down_day_in_the_lower_half_and_sells_at_the_target() {
        let r = super::super::sctraub::tests::bars(600);
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert("DJ_INDUSTRIAL".into(), x.c.iter().enumerate().map(|(i, v)| v * if i % 2 == 0 { 1.0 } else { 0.99 }).collect());
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().all(|t| t.exit_i >= t.legs[0].i && t.dir == 1.));
    }
}
