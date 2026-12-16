//! John Sweeney, "Maximum Adverse Excursion: Analyzing Price Fluctuations for Trading Management" (Wiley 1996; D016360), Appendix J pp.153-154 (pdf p.162-163): the Excel position formula of the book's crude oil trend trade
//! "F64 =IF(E64>E52, IF(E64>E4,1,0), IF(E64<E4,-1,0))" (E = the close, E52 = 12 rows back, E4 = 60 rows back), with the maximum adverse excursion stop of .31 (ch.3 pp.20-30, "stop at .31 would cut off 83 losers").
//! Book id `swmae`. Lane K5 (16 Dec 2026). One card on the Norgate continuous crude oil (futures.rs CARDS_K5SW). Not the `jswct` rule (a two-average both-up / both-down rule of Campaign Trading).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const BOOK: &str = "swmae";
pub const ID: &str = "swmae_crude_trend";
pub fn reviewed(id: &str) -> bool { id == ID }

const NOTE: &str = "[Printed formula; unverified] Appendix J: the position cell \"F = IF(close > close 12 rows back, IF(close > close 60 rows back, 1, 0), IF(close < close 60 rows back, -1, 0))\": long (1) when the close is above its level 12 and 60 days earlier, short (-1) when it is at or below its level 12 days earlier and below its level 60 days earlier, otherwise flat (0); the trade changes at the close on which the state changes. The book's crude oil data are 3,069 days of one contract (\"over twelve years\", ch.3 p.19); the stop is the maximum adverse excursion stop of .31 (a stop at .31 \"would cut off 83 losers and convert seven winners to losers\", ch.3; .31 in crude is $310 a contract). 4 unstated choices (R4 #339), each a labelled reading: (1) the series is the daily close of the Norgate continuous (back-adjusted) crude oil, 0.31 = 0.31 dollars a barrel; (2) the stop is .31 from the entry price, touched intrabar from the day after entry, filled at the stop or at a worse open (gap); (3) after a stop the trade stays flat until the position state changes; (4) no costs, entries and exits at the close. Also stated (review REV-1216f): the book calls this trade a \"dual moving average\" system (pdf 38, 75) while the printed Appendix J cell compares the close with the closes 12 and 60 rows back, and the card follows the printed cell; the spreadsheet books a stopped trade at -.31 on the trade's close, whereas this card fills the stop intrabar (choice 2); the secondary add-on rule of the book (pdf 85) is not coded.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Crude oil trend trade: close vs the close 12 and 60 days ago, with the .31 MAE stop", group: "Sweeney Maximum Adverse Excursion · Appendix J", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "E|Appendix J: \"F64 =IF(E64>E52,IF(E64>E4,1,0),IF(E64<E4,-1,0))\" (E = close, E52 = 12 rows back, E4 = 60 rows back): long when the close is above both earlier closes, short when below the close 60 days earlier and not above the one 12 days earlier, else flat",
            "X|the trade changes on the close when that position state changes; a stop at the maximum adverse excursion of .31 from the entry price (ch.3: \"a stop at .31 would cut off 83 losers\")"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some((ID, "Sweeney Maximum Adverse Excursion · Appendix J", "close comparison")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    reviewed(id).then(|| vec![
        ParamDef { key: "short", label: "Short look-back, days (printed 12)", def: 12., min: 2., max: 60., step: 1. },
        ParamDef { key: "long", label: "Long look-back, days (printed 60)", def: 60., min: 20., max: 250., step: 1. },
        ParamDef { key: "stop", label: "MAE stop from the entry price, in price units (printed .31)", def: 0.31, min: 0.05, max: 5., step: 0.01 },
    ])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (ns, nl, stop_d) = (g("short", 12.).round().max(1.) as usize, g("long", 60.).round().max(2.) as usize, g("stop", 0.31).max(0.));
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let n = c.len();
    let st = |i: usize| -> i8 { if i < nl.max(ns) { 0 } else if c[i] > c[i - ns] { if c[i] > c[i - nl] { 1 } else { 0 } } else if c[i] < c[i - nl] { -1 } else { 0 } };
    // state over all bars (an indicator of the data, not of the window); trades whose entry bar lies in [from, to]
    let state: Vec<i8> = (0..n).map(st).collect();
    let mut out = vec![];
    let mut i = nl.max(ns).max(1);
    while i <= to {
        if state[i] != 0 && state[i] != state[i - 1] {
            let d = state[i] as f64; let e = i; let ep = c[e]; let stop = ep - d * stop_d;
            let mut j = e + 1; let mut ex = None;
            while j <= to.min(n - 1) {
                let (gap, hit) = if d > 0. { (o[j] <= stop, l[j] <= stop) } else { (o[j] >= stop, h[j] >= stop) };
                if gap { ex = Some((j, o[j], "MAE stop (gap)")); break; }
                if hit { ex = Some((j, stop, "MAE stop")); break; }
                if state[j] != state[e] { ex = Some((j, c[j], "state changed")); break; }
                j += 1;
            }
            // the next segment start is where the state changes (the trade, if still open, ends there)
            if e >= from {
                match ex { Some((j, px, why)) => out.push(mk(d, e, ep, "close", j, px, why, false, e)), None => out.push(mk(d, e, ep, "close", to, c[to], "open", true, e)) }
            }
            // continue scanning from the exit bar (a stop leaves the state unchanged, so the next entry needs a new state change)
            i = ex.map_or(to + 1, |(j, _, _)| j);
            if i <= e { i = e + 1; }
            continue;
        }
        i += 1;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn state_changes_open_trades_and_the_stop_is_031() {
        let c: Vec<f64> = (0..1500).map(|i| 50. + 12. * (i as f64 / 70.).sin() + 1.5 * (i as f64 / 5.).cos()).collect();
        let rows: Vec<Row> = c.iter().enumerate().map(|(i, &v)| Row { ticker: "T".into(), date: format!("{}", i), open: v, high: v + 0.2, low: v - 0.2, close: v, volume: None }).collect();
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(ID, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 10);
        for z in &t { let e = z.legs[0].i; assert!(e >= 60 && z.exit_i > e); }
        assert!(t.iter().any(|z| z.reason == "MAE stop") && t.iter().any(|z| z.reason == "state changed"));
        assert!(run("swmae_x", &x, 0, 5, &Params::new()).is_none());
    }
}
