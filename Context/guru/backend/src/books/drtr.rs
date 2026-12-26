//! Charles Drummond, "How to Make Money in Futures ... and Lots of It" (1979; catalogue row D057839), the T.R. system (P&L chapter, pdf pp.250-254 and the phantom explanation p.598): an uptrend begins
//! when the last isolated or phantom high of a down market is passed on the upside and stays until prices fall below an isolated or phantom low; "everytime prices go thru a T.R. I'll enter the market just a tick
//! beyond the T.R.", stop buy and sell orders a tick above or below the T.R., always in the market, reversing at the opposite T.R. Book id `drtr`. Reference authors/conv-1123/K2/drtr_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "drtr";
pub const ID: &str = "drtr_tr_sar";

const NOTE: &str = "[HELD by R4 #175: the reversal stop is reached inside the entry bar in more than 5 percent of the trades on the 13 markets (authors/conv-1123/K2/drtr_diff.txt), over the 5 percent limit; the card publishes no figures] [Counted unstated choices, 5 (R4 #339/#373/#400/#974)] (1) Isolated highs and lows are the printed daily definitions (a daily high above the highs of the day before and after; lows mirrored). A phantom high is the high of a day whose low is below the lows of the day before and after and whose high is not isolated; a phantom low is the low of a day whose high is above both neighbours and whose low is not isolated (p.598: the day is hit low first, then crawls up to its high). The book draws phantoms from the intraday order, daily bars cannot show it, so this daily reading is a declared adaptation. (2) A T.R. is known from the close of the day after it; the trigger is the most recent known T.R. high (to buy) or low (to sell short), one market tick beyond it, as a stop order; a gap through the level fills at the open; both orders are live while flat. (3) Always in the market, one contract: the opposite T.R. reverses the position at the stop price, and if the same bar also reaches the new opposite trigger the reversal happens again in that bar. (4) No pyramid (the book calls the 1-2-4-5-7 pyramid 'a study', not a recommendation), no commission or slippage ('no accommodation was made for bad fills or commissions'). (5) Two orders equally near the open: the buy side. Run on the Norgate back-adjusted continuous contracts; the tick is the market tick of the futures table.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "T.R. stop-and-reverse: stop one tick beyond the last isolated or phantom high or low", group: "Drummond · How to Make Money in Futures", session: 0,
        dir: "Long/Short", status: Status::NotTestable("held by R4 #175: on the 13 Norgate markets the position is reversed inside the entry bar in more than 5 percent of the trades (limit 5%), so the order of the stop entry and the opposite stop inside a daily bar decides those trades and daily bars cannot settle it; the printed 1975 table also lies before the data and its OCR is garbled"), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Isolated high: is any daily high that has a lower daily high the day before it and a lower daily high the day after it\"; the isolated low mirrored; phantom highs and lows from the day's intraday sequence (pp.250-251, p.598)",
            "E|\"an uptrend begins when the last isolated/phantom high in a down market is penetrated on the upside\"; \"everytime prices go thru a T.R. I'll enter the market just a tick beyond the T.R.\", the stop buy or sell order \"a tick above/below the T.R.\" (pp.251-252)",
            "X|\"stays in effect until prices fall below an isolated/or phantom low, whereupon the new downtrend will stay in effect\" (p.251): reverse at the opposite T.R.",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == ID).then_some(("drtr", "Drummond T.R. stop-and-reverse", "isolated and phantom highs and lows"))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![ParamDef { key: "tick", label: "Ticks beyond the T.R. (1 tick of the market)", def: 1., min: 0., max: 10., step: 1. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let mk = crate::futures::MARKETS.iter().find(|m| crate::futures::ticker(m) == x.r[0].ticker.as_str());
    let tk = mk.map(|m| m.tick).unwrap_or(0.0) * p.get("tick").copied().unwrap_or(1.);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out: Vec<Trade> = Vec::new();
    let (mut tr_hi, mut tr_lo): (Option<f64>, Option<f64>) = (None, None); // most recent known T.R. high and low
    let mut pos: Option<(f64, usize, f64)> = None; // dir, entry bar, entry price
    let push = |out: &mut Vec<Trade>, d: f64, e: usize, px: f64, t: usize, f: f64| out.push(Trade { dir: d, legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: t, exit_px: f, reason: "opposite T.R.".into(), entry_kind: "stop", signal_i: t, open: false, exits: vec![] });
    for t in 2..=to {
        // orders from the state at the close of t-1: up to two fills in the bar (a reversal and the reversal back)
        for _ in 0..2 {
            let buy = tr_hi.map(|v| v + tk); let sell = tr_lo.map(|v| v - tk);
            let long_ok = pos.map_or(true, |q| q.0 < 0.);
            let short_ok = pos.map_or(true, |q| q.0 > 0.);
            let hit_b = long_ok && buy.map_or(false, |b| h[t] >= b);
            let hit_s = short_ok && sell.map_or(false, |s| l[t] <= s);
            // both reached in one bar while flat or reversing: the one nearer the open first
            let take_buy = match (hit_b, hit_s) { (true, true) => crate::intraday_ep6::open_side(o[t], o[t] + (buy.unwrap() - o[t]).abs(), o[t] - (o[t] - sell.unwrap()).abs()) != std::cmp::Ordering::Greater, (b, _) => b }; // equal distances: buy (R4 #974)
            if !hit_b && !hit_s { break; }
            let (d, lvl) = if take_buy { (1., buy.unwrap()) } else { (-1., sell.unwrap()) };
            let px = if d > 0. { o[t].max(lvl) } else { o[t].min(lvl) };
            if let Some((pd, e, ppx)) = pos { if pd != d { push(&mut out, pd, e, ppx, t, px); pos = None; } }
            pos = Some((d, t, px));
        }
        // the close: T.R.s completed by bar t (the pivot day is t-1)
        let d = t - 1;
        let iso_h = h[d] > h[d - 1] && h[d] > h[t];
        let iso_l = l[d] < l[d - 1] && l[d] < l[t];
        if iso_h || (l[d] < l[d - 1] && l[d] < l[t]) { tr_hi = Some(h[d]); }
        if iso_l || (h[d] > h[d - 1] && h[d] > h[t]) { tr_lo = Some(l[d]); }
    }
    if let Some((d, e, px)) = pos { out.push(Trade { dir: d, legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "stop", signal_i: e, open: true, exits: vec![] }); }
    out.retain(|q| q.legs[0].i >= from);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rows(b: &[(f64, f64, f64, f64)]) -> Vec<crate::Row> { b.iter().enumerate().map(|(i, &(o, h, l, c))| crate::Row { ticker: "T".into(), date: format!("2001-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: Some(1e6) }).collect() }
    #[test]
    fn long_through_an_isolated_high_then_reverse_through_the_phantom_low() {
        // bar 2 is an isolated high (12 above 11 and 11.5): the T.R. high 12 is known from bar 4, bar 4 trades to 12.5 and buys at 12 (tick 0 on an unknown market).
        // Bar 4 is itself an isolated high (12.5 above 11.5 and 12.2) whose low 11.2 is not isolated: a phantom low, so the sell stop is 11.2 and bar 6 opens through it at 10.8, reversing short there.
        let r = rows(&[(10., 11., 9.5, 10.5), (10.5, 11., 10., 10.8), (10.8, 12., 10.5, 11.5), (11.2, 11.5, 10.8, 11.),
            (11.4, 12.5, 11.2, 12.4), (12., 12.2, 11., 11.), (10.8, 11., 10., 10.5), (10.6, 11., 10.2, 10.8), (10.5, 10.9, 9.5, 9.8), (9.8, 10., 9.4, 9.6)]);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px), (1., 4, 12.));
        assert_eq!((t[0].exit_i, t[0].exit_px), (6, 10.8));
        assert_eq!((t[1].dir, t[1].legs[0].i, t[1].legs[0].px), (-1., 6, 10.8));
    }

    #[test]
    fn equal_distances_to_both_stops_take_the_buy() {
        // one pivot gives T.R. high 1.3 and low 1.1; bar 3 opens at 1.2 and reaches both (1.3 - 1.2 > 1.2 - 1.1 as raw floats)
        let r = rows(&[(1.2, 1.25, 1.15, 1.2), (1.2, 1.3, 1.1, 1.2), (1.2, 1.25, 1.15, 1.2), (1.2, 1.35, 1.05, 1.2)]);
        let t = run(ID, &Ctx::new(&r, &r, &[]), 0, 3, &Params::new()).unwrap();
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px), (1., 3, 1.3));
    }
}
