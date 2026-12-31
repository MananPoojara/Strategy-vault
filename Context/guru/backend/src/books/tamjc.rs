//! Fred Tam, "Investing in KLSE Stocks and Futures with Japanese Candlestick Charting Techniques", ch.4 Bullish / Bearish Engulfing
//! (pdf pp.90-92, printed pp.74-76) with the moving-average trend filter of ch.7 (pdf pp.199-200) and the 24-day average of ch.8 (pdf p.223).
//! Book id `tamjc`. Lane K6, 19 Dec 2026 (audit-found rule D057170, lead 20:52). The book's market is the KLSE (not held): indices, ETFs and stocks.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::msws::sma;
use super::tselhs::Book;

pub const ID: &str = "tamjc_engulf_ma24";
const NOTE: &str = "[Declared readings, 4 card-specific unstated choices; page numbers are pdf pages] (1) Trend filter: the book names the 24-day average only for its P.I. System Trader (p.223) and gives no length or type for the filter of pp.199-200 ('Close > M.A. = trend bullish'); the 24-day simple average of closes is used for both, a label of ours (parameter n, 5 to 100). (2) The 'downtrend in progress' recognition rule (p.90) is replaced by that filter: a bullish engulfing is taken only while candle 3 closes above the average, the mirror short below it, because pp.199-200 tell the trader to take bullish patterns in a bullish trend and ignore the others. (3) Exit: the stop, or the close back across the average ('If trend remains bullish, maintain longs. Ignore candlestick sell signals', p.200). (4) One position at a time; a new signal can be taken on the bar of an exit. Engine conventions, not counted as readings: the entry at the confirming close of candle 3, the stop fill at the stop or at the open when the bar opens beyond it, and the engulfing as printed (candle 1 black and candle 2 white that opens below candle 1's close and closes above its open, mirror for the bearish one). Option dual = 1 takes the trend from the 3-day against the 7-day simple average (p.199 names both lengths, p.200 the rule) for the filter and the trend exit; n is then unused. NOT coded: the book's second exit, an opposite confirmed pattern, and the P.I. System Trader of ch.8. The book trades the KLSE and shows charts only (KLCI weekly, p.92); runs on indices, ETFs and stocks are a declared application.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Engulfing confirmed by candle 3 beyond candles 1-2, with the 24-day average as the trend filter and a stop at the candles' extreme", group: "Ch.4 Reversal patterns \u{b7} Ch.7 Filtering", session: 0, dir: "Long/Short",
        status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "tamjc", claim: None, notes: NOTE, rules: &[
            "F|Bullish Engulfing: candle 1 black, candle 2 white, opening below and closing above candle 1's real body (p.90); bearish: the mirror (p.91). Trend: close above / below the moving average (p.200; 24-day, p.223)",
            "E|\"To confirm a buy, the third candle must close above the highest high of candles 1 and 2.\" (p.91; bearish: close below the lowest low of candles 1 and 2): enter at that close, in the direction of the average's trend (p.200)",
            "X|\"Place sell-stop below the lowest low of candles 1 and 2\" (p.91; bearish: buy-stop above the highest high); \"If trend remains bullish, maintain longs. Ignore candlestick sell signals\" (p.200): otherwise leave when the close crosses the average"] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("tamjc", "Tam engulfing with trend filter", "24-day average, confirmed")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> { (id == ID).then(|| vec![ParamDef { key: "n", label: "Trend average (days; 24, p.223)", def: 24., min: 5., max: 100., step: 1. }, ParamDef { key: "dual", label: "Trend filter: 0 = close against the average; 1 = 3-day against 7-day average (p.199-200)", def: 0., min: 0., max: 1., step: 1. }, crate::connors::fill_param()]) }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let n = p.get("n").copied().unwrap_or(24.).max(2.) as usize;
    // trend = fast against slow: the close against the n-day average, or (dual=1) the 3-day against the 7-day average
    let dual = p.get("dual").is_some_and(|v| *v >= 0.5);
    let (fast, m) = if dual { (sma(&x.c, 3), sma(&x.c, 7)) } else { (x.c.clone(), sma(&x.c, n)) };
    let mut pos = Book::new();
    let mut stop = f64::NAN;
    let close_fill = crate::connors::at_close(p);
    let fill = |i: usize| if close_fill { Some((i, x.c[i], "close")) } else { crate::connors::next_real(x, i, to).map(|j| (j, x.o[j], "open")) };
    let mut held_from = 0usize;
    for i in from.max(2)..=to {
        if !m[i].is_finite() { continue; }
        let s = pos.side();
        if s != 0. && i >= held_from {
            let (o, h, l) = (x.o[i], x.h[i], x.l[i]);
            if s > 0. && l <= stop { pos.exit(i, o.min(stop), "stop"); }
            else if s < 0. && h >= stop { pos.exit(i, o.max(stop), "stop"); }
            else if (s > 0. && fast[i] < m[i]) || (s < 0. && fast[i] > m[i]) { if let Some((j, px, k)) = fill(i) { if k == "open" { pos.exit_next(j, px, "trend turned"); } else { pos.exit(j, px, "trend turned"); } } }
        }
        if pos.side() != 0. { continue; }
        let (a, b) = (i - 2, i - 1);
        let bull = x.c[a] < x.o[a] && x.c[b] > x.o[b] && x.o[b] < x.c[a] && x.c[b] > x.o[a];
        let bear = x.c[a] > x.o[a] && x.c[b] < x.o[b] && x.o[b] > x.c[a] && x.c[b] < x.o[a];
        if bull && x.c[i] > x.h[a].max(x.h[b]) && fast[i] > m[i] { if let Some((j, px, k)) = fill(i) { pos.enter(1., j, px, k); stop = x.l[a].min(x.l[b]); held_from = j; } }
        else if bear && x.c[i] < x.l[a].min(x.l[b]) && fast[i] < m[i] { if let Some((j, px, k)) = fill(i) { pos.enter(-1., j, px, k); stop = x.h[a].max(x.h[b]); held_from = j; } }
    }
    Some(pos.done(to, x.c[to]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn bar(i: usize, o: f64, h: f64, l: f64, c: f64) -> Row { Row { ticker: "T".into(), date: format!("2000-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: None } }
    #[test]
    fn bullish_engulfing_confirmed_then_stopped() {
        // 30 flat bars at 100 with the average near 100, then: black, white engulfing, confirming close, then a gap down through the stop
        let mut r: Vec<Row> = (0..30).map(|i| bar(i, 100., 100.5, 99.5, 100.)).collect();
        r.push(bar(30, 101., 101.5, 99., 99.5));   // candle 1 black
        r.push(bar(31, 99., 102., 98., 101.5));    // candle 2 white, opens below 99.5, closes above 101
        r.push(bar(32, 101.5, 103.5, 101., 103.)); // candle 3 closes above the high of 1 and 2 (102) and the average
        r.push(bar(33, 97., 98., 96., 97.5));      // gap open below the stop 98 -> filled at the open
        let x = Ctx::new(&r, &r, &[]);
        let of = |p: &Params| { let t = run(ID, &x, 0, r.len() - 1, p).unwrap(); assert_eq!(t.len(), 1); (t[0].dir, t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px) };
        assert_eq!(of(&Params::from([("fill".to_string(), 1.)])), (1., 32, 103., 33, 97.));
        // default (R4 #866): filled at bar 33's open, already below the stop
        assert_eq!(of(&Params::new()), (1., 33, 97., 33, 97.));
        assert!(run("tamjc_x", &x, 0, 5, &Params::new()).is_none());
        // dual=1: the same confirmation is taken while the 3-day average is above the 7-day average
        assert_eq!(of(&Params::from([("dual".to_string(), 1.), ("fill".to_string(), 1.)])), (1., 32, 103., 33, 97.));
    }
}

// Instrument admission: Fred Tam, KLSE candlestick book, 2026-12-19 (lane K6).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "tamjc" && (def.id == ID || super::tamjcp::admitted(def.id)),
    label: "Fred Tam's candlestick patterns (engulfing and the named ones) with a moving-average trend filter, shown on KLSE charts (KLCI, UNISEM) with no results. Runs on indices, ETFs and stocks, US and India, are a declared application.",
    basis: "Investing in KLSE Stocks and Futures with Japanese Candlestick Charting Techniques, pp.74-76 (engulfing), ch.7 printed pp.183-184 (moving-average filter) and printed p.207 (24-day average); pdf pages 90-92, 199-200, 223; named patterns pdf pp.37-188 (R4 #1047)",
};
