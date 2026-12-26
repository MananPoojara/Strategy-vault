//! Jon Leizman, "Short-Term Trading, Long-Term Profits" (catalogue row D055490), Ch.6 "Low-Volume Resume Trend" (pdf pp.152-154; printed pp.133-135): "focus on stocks which, at the end of the day, have made a low which is equal to or lower than the day before, and then have finished the day with a gain. In addition,
//! the stock must have had volume larger than the previous day's and was in an uptrend higher than the 50-day moving average ... place a buy stop above the previous day's high ... If the stock opens higher than the previous day's close or if the stock makes a lower low than the previous day, cancel the trade ... Use a 1/4 to 3/8 point
//! stop loss ... If the stock makes a quick one-point gain, sell at least half your holding ... Use breakeven stops ... for any position which moves up 3/8". Book id `lzlvr`. Lane K3 (16 Dec 2026).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;

pub const BOOK: &str = "lzlvr";
const ID: &str = "lzlvr_resume_trend";

const NOTE: &str = "56 in 100 of this card's trades depend on the order of prices inside one day, which daily bars do not show (25 to 73 on AAPL, MSFT, IBM, KO and RELIANCE, measured 26 Dec 2026, R4 #967). [4 counted unstated choices (#339/#400)] Printed: a stock that closed with a gain after a low equal to or below the previous day's, on volume above the previous day's, above its 50-day average; a buy stop above the previous day's high; cancel the trade if the stock opens above the previous close or makes a lower low than the previous day; a stop loss of 1/4 to 3/8 of a point; sell at least half on a quick one-point gain; a breakeven stop once the position is up 3/8 (fixed at 3/8, not tied to the `st` option); stay in the trade as long as possible. Chosen: (1) the buy stop is 1/8 (0.125) above the previous day's high (option `inc`); (2) the stop loss is 3/8 (0.375) of a point below the entry (option `st`); (3) daily-bar ordering: the entry-day lower low cancels the trade whether or not it came before the trigger, the stop is checked before any target or breakeven move on the same bar, the breakeven stop acts from the bar after the 3/8 move, the half sale is a limit order at entry plus one point filled on the first bar whose high reaches it (after that bar's stop check), and the trade's exit price is the average of the two halves; (4) the book gives no profit target or time limit for the rest, so the remaining half is stopped out by the breakeven stop or closed at the close of the 20th day (option `hold`). The book's preference for listed stocks under 200,000 shares a day is not applied (declared; the vault's stock files carry the large-cap S&P 500 names, R4 #340); point amounts are dollars on the prices as stored; one position at a time; no costs. Three points of the book are not in this card (printed pp.133-135): (a) buying again at the previous buy point after being stopped out (pp.134-135); (b) the secondary case of a stock below its 50-day average but above its 150- or 200-day average; (c) after a gain of 1/8 or 1/4, \"sell half or all\".";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Low-Volume Resume Trend: gain day on a lower low and higher volume above the 50-day average, buy stop over the high, 3/8 stop, half off at +1 point, breakeven stop", group: "Resume trend", session: 0,
        dir: "Long", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"stocks which, at the end of the day, have made a low which is equal to or lower than the day before, and then have finished the day with a gain ... volume larger than the previous day's and was in an uptrend higher than the 50-day moving average\" (pdf p.152)",
            "E|\"place a buy stop above the previous day's high. If the stock opens higher than the previous day's close or if the stock makes a lower low than the previous day, cancel the trade\" (pdf p.153)",
            "X|\"Use a 1/4 to 3/8 point stop loss\"; \"If the stock makes a quick one-point gain, sell at least half your holding\"; \"breakeven stops ... for any position which moves up 3/8\" (pdf pp.153-154)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("lzlvr", "Leizman Low-Volume Resume Trend", "gain day on a lower low, buy stop over the high, point stop, breakeven")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("inc", "Buy stop above the previous high, points (book: above)", 0.125, 0.01, 0.5, 0.005), p("st", "Stop loss below the entry, points (book 1/4 to 3/8)", 0.375, 0.25, 0.5, 0.125), p("hold", "Time exit for the remainder, days", 20., 5., 60., 5.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (inc, st, hold) = (g("inc", 0.125), g("st", 0.375), g("hold", 20.).round().max(1.) as usize);
    let n = to + 1;
    let v = |i: usize| x.r[i].volume.unwrap_or(0.);
    let mut sma = vec![f64::NAN; n]; let mut s = 0.;
    for i in 0..n { s += x.c[i]; if i >= 50 { s -= x.c[i - 50]; } if i + 1 >= 50 { sma[i] = s / 50.; } }
    let mut out = Vec::new();
    let mut free = from;
    for t in from.max(51)..to {
        if t < free { continue; }
        if !(x.l[t] <= x.l[t - 1] && x.c[t] > x.c[t - 1] && v(t) > v(t - 1) && x.c[t] > sma[t]) { continue; }
        let e = t + 1;
        if x.o[e] > x.c[t] || x.l[e] < x.l[t] { continue; }
        let trig = x.h[t] + inc;
        if x.h[e] < trig { continue; }
        let ep = trig;
        let mut stop = ep - st;
        let mut be_next = false;
        let mut half_px: Option<f64> = None;
        let mut last = e; let mut rest = x.c[e]; let mut why = "time exit";
        let end = to.min(e + hold - 1);
        let mut done = false;
        for j in e..=end {
            last = j;
            if be_next { stop = stop.max(ep); }
            if x.l[j] <= stop { rest = if j == e { stop } else { x.o[j].min(stop) }; why = "stop"; done = true; break; }
            if half_px.is_none() && x.h[j] >= ep + 1. { half_px = Some(ep + 1.); }
            if x.h[j] >= ep + 0.375 { be_next = true; } // book-literal 3/8, not tied to the stop-size option
            rest = x.c[j];
        }
        if !done && end == to && e + hold - 1 > to { why = "open"; }
        let xp = match half_px { Some(h) => 0.5 * h + 0.5 * rest, None => rest };
        out.push(day_trade(1., e, ep, last, xp, why, "stop", !done && why == "open"));
        free = last + 1;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lzlvr_runs_long_only() {
        let rows = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(ID, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().all(|t| t.dir == 1.));
    }
}
