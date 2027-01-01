//! Elder, "Sell and Sell Short" (2008), PDF pp.93-94 (printed 67-68): buy below value on the weekly chart, sell in the value zone.
//! R4 #1188 (row 2557). Lane K6. Reference: authors/conv-1123/k6-elsss/ref_value.py. (The catalogue-only entries are in elsss.rs.)
use crate::books::elcim::{ema, weekly};
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::options::{self as opt, Contract, Q};

pub const RALLY: &str = "elsss_value_rally";
pub const REVIEWED: &[&str] = &[RALLY];
pub const PUT: &str = "elsss_put_write"; // option card: admitted through options_p2, not through REVIEWED

const PUT_NOTE: &str = "[4 unstated choices, UNVERIFIED: no result table] (1) \"Stopped going down\": the daily MACD-Histogram (12, 26, 9) is not below the day before after having fallen. (2) The low touched the lower Bollinger band (20 days, 2 deviations) that day or in the 4 days before. (3) Strike: the first listed one below the close. (4) If no listed expiry bids 10% of the strike, no put is sold. Engine conventions: sold at the bid of a contract that traded that day (R4 #1214); held to expiry and settled at intrinsic value; one position at a time, the next no earlier than the day after. No stop printed, none added. The book sells puts on single stocks: The code reads SPY / QQQ / IWM chains only, which does not test the book's single-stock rule, so no result is published (R4 #1383). The held chains list expiries up to about 3 months, where a put just below the price pays 10% only after a sharp fall: very few trades.";

const NOTE: &str = "[4 unstated choices, UNVERIFIED: no result printed] (1) \"The average flattens\": the 26-week average was falling and this completed week is not below the week before. (2) Entry on the daily chart (the page: decide on the weekly chart, act on the daily): the first daily close below both the 13-week and 26-week averages before the 26-week average falls again, one buy for each turn. (An exponential average cannot stop falling in a week that closes below it.) (3) Target: the lower edge of the value zone (the nearer of the two weekly averages), renewed each completed week. (4) Fill: the next day's open, skipped if it is already at the target. The page prints no stop and none is added, so a position stays open until the target is reached.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: RALLY, name: "Buy below weekly value once the average flattens, sell back in the value zone", group: "Ch.4 Selling at a Target", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "elsss",
        rules: &[
            "E|\"When prices stop declining and the moving average flattens out we need to become alert to the possibility that the bear may be dead.\" (p.67)",
            "X|\"This approach to buying below value and setting the profit target in the value zone works especially well with the weekly charts.\" (p.67-68)",
        ],
        notes: NOTE, claim: None },
    StrategyDef { id: PUT, name: "Sell a put for about 10% once a falling market stops going down", group: "Ch.8 Writing options", session: 0,
        dir: "Long", status: Status::NeedsData("no published result (R4 #1383): the book sells puts on single stocks and single-stock option prices are not loaded"), needs_volume: false, needs_vix: false, needs_series: &[], book: "elsss",
        rules: &[
            "E|\"When they stop going down I sell their puts and collect a 10% premium.\" (p.221)",
            "F|\"ATI hit the bottom of the Bollinger band on March 5th and was rebounding: The MACD had stopped going down\" (p.222); the month is as far \"as I had to go to make 10%\"",
            "X|no stop or buy-back printed: the put runs to expiry.",
        ],
        notes: PUT_NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        RALLY => Some((RALLY, "Elder value-zone rally", "Buy below weekly value")),
        PUT => Some((PUT, "Elder put writing", "Stopped falling")),
        _ => None,
    }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> { (id == RALLY || id == PUT).then(Vec::new) }

/// Armed at week k: Some(true) the slow average has just stopped falling, Some(false) it falls again, None no change.
fn turn(k: usize, slow: &[f64]) -> Option<bool> {
    if k < 2 { return None; }
    if slow[k] < slow[k - 1] { Some(false) } else if slow[k - 1] < slow[k - 2] { Some(true) } else { None }
}

/// Signal days: the histogram stops falling and a low has touched the lower band in the last 5 days.
fn put_signals(c: &[f64], low: &[f64], h: &[f64]) -> Vec<bool> {
    let touch: Vec<bool> = (0..c.len()).map(|i| i >= 19 && {
        let s = &c[i - 19..=i];
        let m = s.iter().sum::<f64>() / 20.;
        low[i] <= m - 2. * (s.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / 20.).sqrt()
    }).collect();
    (0..c.len()).map(|i| i >= 2 && h[i] >= h[i - 1] && h[i - 1] < h[i - 2] && touch[i.saturating_sub(4)..=i].contains(&true)).collect()
}

fn dealable(q: &Q) -> bool { q.traded() && q.bid > 0. && q.ask >= q.bid }

pub fn option_positions(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Result<Vec<opt::Pos>, String>> {
    if id != PUT { return None; }
    let Some(chain) = x.options else { return Some(Err(crate::books::oiss::NO_CHAIN.into())) };
    let signal = put_signals(&x.c, &x.l, &crate::books::elcim::macd_hist(&x.c, 12, 26, 9));
    let mut w = opt::Window::new(chain, x, 8);
    let (mut out, mut free) = (Vec::new(), from);
    for i in from..to {
        if i < free || !signal[i] { continue; }
        let today = w.at(i).to_vec();
        let found = opt::expiries(&today).into_iter().find_map(|e| {
            let strike = opt::strikes(&today, e, true).into_iter().filter(|&k| k < x.c[i]).fold(None, |a: Option<f64>, k| Some(a.map_or(k, |v| v.max(k))))?;
            let c = Contract { expiry: e, put: true, strike };
            let bid = w.quote(i, c).filter(dealable)?.bid;
            (bid >= 0.10 * strike).then_some((c, bid))
        });
        let Some((c, px0)) = found else { continue };
        let end = opt::last_day(x, c.expiry);
        let (mut pnl, mut marks, mut last, mut j, mut open) = (vec![0.0], opt::Marks::default(), px0, i, true);
        let (mut paid, mut why) = (0.0, "open".to_string());
        for k in i + 1..=to {
            j = k;
            let m = w.quote(k, c).and_then(|q| q.mark());
            marks.add(m.map(|m| m.1));
            if let Some((v, _)) = m { last = v; }
            if end == Some(k) {
                paid = opt::intrinsic(c, x.c[k]);
                (why, open) = (format!("final settlement {paid:.2} on the last trading day"), false);
                pnl.push(px0 - paid);
                break;
            }
            pnl.push(px0 - last);
        }
        out.push(opt::Pos { dir: 1., s0: x.c[i], entry_i: i, exit_i: j, pnl, open, traded: [px0, if open { last } else { paid }],
            reason: format!("{why} · sold put {} exp {} at {px0:.2} (bid) · {}", c.strike, c.expiry, marks.text()) });
        if open { break; }
        free = j + 1;
    }
    Some(Ok(out))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id == PUT { return option_positions(id, x, from, to, p).map(|r| opt::account(r.unwrap_or_default(), from, to, 0.0).trades); }
    if id != RALLY { return None; }
    let week = weekly(x);
    let (fast, slow) = (ema(&week.close, 13), ema(&week.close, 26));
    let target = |i: usize| week.at[i].map_or(f64::NAN, |k| fast[k].min(slow[k]));
    let mut out = Vec::new();
    let (mut free, mut armed) = (from, false);
    for i in 1..to {
        let Some(k) = week.at[i] else { continue };
        if week.at[i - 1] != Some(k) { armed = turn(k, &slow).unwrap_or(armed); }
        if i < free || !armed || !(x.c[i] < target(i)) { continue; }
        let (s, px) = (i + 1, x.o[i + 1]);
        if !(px < target(i)) { continue; }
        armed = false;
        let done = (s..=to).find_map(|j| {
            let t = target(j - 1);
            if x.o[j] >= t { Some((j, x.o[j], "value zone (gap)")) } else if x.h[j] >= t { Some((j, t, "value zone")) } else { None }
        });
        let open = done.is_none();
        let (j, v, why) = done.unwrap_or((to, x.c[to], "open"));
        out.push(crate::intraday::day_trade(1., s, px, j, v, why, "open", open));
        if open { break; }
        free = j;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_put_needs_a_recent_band_touch_and_a_turn_up_of_the_histogram() {
        let c = [10.; 30];
        let mut low = [11.; 30];
        low[24] = 9.;
        let mut h = [0.; 30];
        (h[26], h[27]) = (-1., -0.5);
        assert_eq!(put_signals(&c, &low, &h).iter().enumerate().filter(|v| *v.1).map(|v| v.0).collect::<Vec<_>>(), [27]);
        low[24] = 11.;
        low[22] = 9.;
        assert!(!put_signals(&c, &low, &h).contains(&true));
    }
    #[test]
    fn the_average_arms_when_it_stops_falling_and_disarms_when_it_falls() {
        let slow = [10., 9., 9., 9.5, 9.4];
        assert_eq!((turn(2, &slow), turn(3, &slow), turn(4, &slow)), (Some(true), None, Some(false)));
        assert_eq!(crate::intraday::day_trade(1., 1, 8., 5, 9., "x", "open", false).signal_i, 5);
    }
}
