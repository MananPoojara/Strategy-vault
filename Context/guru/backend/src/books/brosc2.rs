//! Walter Bressert, The Power of Oscillator/Cycle Combinations (1991, D050837): the oscillator setup + price trigger cards
//! (R4 #1313). Book id `brosc`; the 3-10 oscillator sell card stays in brosc.rs. One shared engine: a Setup on the close of
//! day u rests a stop beyond day u's high or low until the oscillator turns back. Lane K5, 31 Dec 2026.
use crate::connors::{rsi, Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::msws::sma;
use super::tselhs::Book;

const BOND: &str = "brosc_bond_rsi3";

const BOND_RULES: &[&str] = &[
    "F|Oscillator: the 3-day RSI smoothed with a 3-day average (p.139). Daily Treasury bonds; Buy Line 30, Sell Line 70 for a top (p.146), 75 for leaving a long (p.139)",
    "E|Long: the oscillator drops below 30 and turns up; buy above the high of the upturn day (p.142). Short: it rises above 70 and turns down; sell below the low of that day, not less than 5 days from the cycle low (p.146)",
    "X|Long: stop at the lowest low of the Trading Cycle; exit when the oscillator has been above 75, turns down, and price breaks that day's low (p.143). Short: the mirror (stop at the cycle high, exit on a buy Setup plus its trigger)",
];
const BOND_NOTE: &str = "Bressert's table of 15 Trading Cycles (p.142-143, 1989-90 bonds: 8 profitable) was judged by eye, so it is not reproduced. Unstated in the book, our choices (3): (1) the Trading Cycle low is the lowest low since the oscillator last fell below 30, and the cycle high the highest high since it last rose above 70; (2) a resting entry or exit order is withdrawn when the oscillator turns back; (3) the short stop and short exit mirror the long ones (p.143 prints the long side). The optional timing band (p.141) asks for 15 to 30 days between cycle lows before a long. A day that opens between the two levels and trades both is booked as stopped out.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: BOND, name: "Smoothed 3-day RSI Trading Cycle turns on Treasury bonds", group: "Ch.10 Relative Strength Index", session: 0, dir: "Long/Short",
        status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "brosc", rules: BOND_RULES, notes: BOND_NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == BOND).then_some(("brosc_cycle", "Bressert oscillator cycle turns", "Smoothed 3-day RSI, T-bonds"))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == BOND).then(|| vec![ParamDef { key: "band", label: "1 = long only 15-30 days after the last cycle low (p.141)", def: 0., min: 0., max: 1., step: 1. }])
}

/// The oscillator, the lines a Setup needs it beyond (entry), and the lines that arm an exit.
pub struct Lines { pub buy: f64, pub sell: f64, pub exit_long: f64, pub exit_short: f64 }

/// Turned up on day i from below `line` (the day before was the low point).
fn up_turn(o: &[f64], i: usize, line: f64) -> bool { i >= 2 && o[i] > o[i - 1] && o[i - 1] <= o[i - 2] && o[i - 1] < line }
fn down_turn(o: &[f64], i: usize, line: f64) -> bool { i >= 2 && o[i] < o[i - 1] && o[i - 1] >= o[i - 2] && o[i - 1] > line }

/// The engine. `min_short` = days the price high must be from the cycle low; `band` = allowed days between cycle lows.
pub fn engine(x: &Ctx, from: usize, to: usize, osc: &[f64], l: &Lines, min_short: usize, band: Option<(usize, usize)>) -> Vec<Trade> {
    let mut pos = Book::new();
    // cycle low / high as (price, day) since the last time the oscillator crossed below `buy` / above `sell`
    let (mut lo, mut hi, mut prev_lo): (Option<(f64, usize)>, Option<(f64, usize)>, Option<usize>) = (None, None, None);
    // resting orders: (trigger price, protective stop) for entries, trigger price for exits
    let (mut buy, mut sell): (Option<(f64, f64)>, Option<(f64, f64)>) = (None, None);
    let (mut out_long, mut out_short): (Option<f64>, Option<f64>) = (None, None);
    let mut stop = f64::NAN;
    for i in 0..=to {
        if i >= from {
            let held = pos.side();
            // exits first: of two sell levels the higher one trades first (the lower one for buys)
            if held > 0. {
                let lvl = out_long.map_or(stop, |v| v.max(stop));
                if x.l[i] < lvl { pos.exit(i, x.o[i].min(lvl), if lvl > stop { "cycle top trigger" } else { "stop" }); }
            } else if held < 0. {
                let lvl = out_short.map_or(stop, |v| v.min(stop));
                if x.h[i] > lvl { pos.exit(i, x.o[i].max(lvl), if lvl < stop { "cycle bottom trigger" } else { "stop" }); }
            }
            if pos.side() == 0. {
                // a day that could fill both orders takes neither: which came first is unknown
                let b = buy.filter(|&(t, s)| x.h[i] > t && x.o[i] > s);
                let s = sell.filter(|&(t, s)| x.l[i] < t && x.o[i] < s);
                match (b, s) {
                    (Some((t, s)), None) if held <= 0. => {
                        pos.enter(1., i, x.o[i].max(t), "stop"); stop = s; buy = None; out_long = None;
                        if x.l[i] < s { pos.exit(i, s, "stop"); }
                    }
                    (None, Some((t, s))) if held >= 0. => {
                        pos.enter(-1., i, x.o[i].min(t), "stop"); stop = s; sell = None; out_short = None;
                        if x.h[i] > s { pos.exit(i, s, "stop"); }
                    }
                    _ => {}
                }
            }
        }
        // the close of day i: cycle extremes, then the orders for tomorrow
        if i >= 1 && osc[i] < l.buy && !(osc[i - 1] < l.buy) { prev_lo = lo.map(|v| v.1); lo = Some((x.l[i], i)); }
        if i >= 1 && osc[i] > l.sell && !(osc[i - 1] > l.sell) { hi = Some((x.h[i], i)); }
        if let Some(v) = lo.as_mut() { if x.l[i] < v.0 { *v = (x.l[i], i); } }
        if let Some(v) = hi.as_mut() { if x.h[i] > v.0 { *v = (x.h[i], i); } }
        if i >= 1 && osc[i] < osc[i - 1] { buy = None; out_short = None; }
        if i >= 1 && osc[i] > osc[i - 1] { sell = None; out_long = None; }
        if up_turn(osc, i, l.buy) {
            if let Some((p, d)) = lo {
                if band.map_or(true, |(a, b)| prev_lo.map_or(false, |q| d >= q + a && d <= q + b)) { buy = Some((x.h[i], p)); }
            }
        }
        if up_turn(osc, i, l.exit_short) && pos.side() < 0. { out_short = Some(x.h[i]); }
        if down_turn(osc, i, l.sell) {
            if let (Some((p, d)), Some((_, low_day))) = (hi, lo) {
                if d >= low_day + min_short { sell = Some((x.l[i], p)); }
            }
        }
        if down_turn(osc, i, l.exit_long) && pos.side() > 0. { out_long = Some(x.l[i]); }
        // a resting entry keeps its stop at the cycle extreme so far
        if let (Some(b), Some(v)) = (buy.as_mut(), lo) { b.1 = v.0; }
        if let (Some(s), Some(v)) = (sell.as_mut(), hi) { s.1 = v.0; }
    }
    pos.done(to, x.c[to])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != BOND || from >= to || to >= x.r.len() { return None; }
    let osc = sma(&rsi(&x.c, 3), 3);
    let l = Lines { buy: 30., sell: 70., exit_long: 75., exit_short: 30. };
    let band = (p.get("band").copied().unwrap_or(0.) == 1.).then_some((15, 30));
    Some(engine(x, from, to, &osc, &l, 5, band))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn run_on(bars: &[(f64, f64, f64, f64)], osc: &[f64]) -> Vec<Trade> {
        let rows: Vec<Row> = bars.iter().enumerate().map(|(i, b)| Row { date: format!("2000-01-{:02}", i + 1), ticker: "T".into(), open: b.0, high: b.1, low: b.2, close: b.3, volume: None }).collect();
        let x = Ctx::new(&rows, &rows, &[]);
        engine(&x, 0, rows.len() - 1, osc, &Lines { buy: 30., sell: 70., exit_long: 75., exit_short: 30. }, 5, None)
    }
    #[test]
    fn buy_above_upturn_day_stop_at_cycle_low_exit_below_top_downturn() {
        let bars = [(100., 101., 99., 100.), (100., 100., 95., 96.), (96., 98., 96., 97.), // upturn day 2: buy above 98
            (97., 99., 97., 99.), (99., 105., 99., 104.), (104., 106., 103., 104.), // downturn day 5 from 80: sell below 103
            (104., 104., 102., 102.)];
        let t = run_on(&bars, &[50., 20., 25., 40., 80., 70., 50.]);
        assert_eq!(t.len(), 1, "{}", t.len());
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (1.0, 3, 98.0, 6, 103.0));
        // same entry, then the cycle low breaks before any top: stopped at 95
        let mut b = bars; b[4] = (99., 99., 94., 94.);
        let t = run_on(&b, &[50., 20., 25., 40., 45., 50., 55.]);
        assert_eq!((t[0].exit_i, t[0].exit_px, t[0].reason.as_str()), (4, 95.0, "stop"));
    }
}
