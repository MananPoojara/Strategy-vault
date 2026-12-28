//! W. D. Gann, "The W.D. Gann Master Stock Market Course" (compiled 2004; book id `gmsmc`; catalogue row D033645; text layer read), Chapter 8 "Form reading and rules for
//! determining trend" (printed p.240-261; the Trend Line Indications on p.243, "same rules on a daily chart" p.255): the Green Trend Line is moved up to the top of
//! the first week that makes a higher bottom AND a higher top than the previous week and stays green while that continues; the first week with a lower bottom than the
//! previous week turns the line red; "BUY WHEN THE RED TREND LINE CHANGES TO GREEN, SELL WHEN THE GREEN TREND LINE CHANGES TO RED". Lane K6 (16 Dec 2026).
//! Reference authors/conv-1214/K6/gmsmc_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "gmsmc";
const ID: &str = "gmsmc_trendline";
const ON_ID: &str = "gmsmc_overnight";
const JAN_ID: &str = "gmsmc_january";
const WHEEL_ID: &str = "gmsmc_put_call";
const HALF_ID: &str = "gmsmc_half_high";
const MID_ID: &str = "gmsmc_half_way";
const FOUR_ID: &str = "gmsmc_four_weeks";

const MID_NOTE: &str = "[Declared adaptation (R4 #340/#380) + 4 counted unstated choices (#339/#400), R4 #1021] Printed (pdf p.265): 'To get this point, add the extreme low of any move to the extreme high of that move and divide by 2. When a stock advances or declines to this half-way point, you should sell or buy with a stop loss order of 1,2, or 3 points'; 'the next point above the half-way point is the 5/8 point'. Choices: (1) the move is the range of the 252 sessions before the day; (2) stop 2 percent of the half-way price (1 point on a stock near $50); (3) target at the 5/8 point for a buy, the 3/8 point for a sale; (4) the weekly trend line the book says to watch is not checked. One position, no costs, no tested result printed.";
const FOUR_NOTE: &str = "[Declared adaptation (R4 #340) + 3 counted unstated choices (#339/#400), R4 #1021] Printed (pdf p.286): 'As a general rule, when any stock closes higher the 4th consecutive week, it will go higher.' Choices: (1) sold at the next open after the first week that closes lower; (2) no stop; (3) run on the price series we hold. Bought at the open after the fourth higher weekly close. No costs, no tested result printed.";

const JAN_NOTE: &str = "[Trend reading; declared adaptation (R4 #340) + 4 counted unstated choices (#339/#400), R4 #1017] Printed (pdf p.222 and p.286): 'Watch these periods each year and note the high and low prices made. Until these high prices are crossed or low prices broken, consider the trend up or down.' Periods: January 2nd to 7th and 15th to 21st. Long when the high is crossed, short when the low is broken, always one unit, no costs. The book shows U.S. Steel 1930 and prints no tested result. Choices: (1) the two periods are used one after the other, each pair in force once its period has ended (option each = 0: one pair from both, after 21 January); (2) crossed means any trade beyond the level, no margin, filled at the level or at the open beyond it; (3) the old levels stay in force until the new ones are complete, and the position is carried over the year end; (4) with no position, a day that touches both levels is skipped, its order unknown.";
const WHEEL_NOTE: &str = "[Declared adaptation (R4 #340) + 3 counted unstated choices (#339/#400), R4 #1017] Printed (pdf p.461-463, dated 1941): sell a put good 30 days below the market until the stock is delivered, then sell calls good 30 days until it is called away, then puts again. SPY and its real listed options stand in for U.S. Steel. Choices: (1) put strike: the highest listed strike at or below 94 % of the close (the book says 2-3 to as much as 10-15 points under; its examples are about 6 %); (2) call strike: the lowest listed strike at or above 106 % of the close (example 67 at 63); (3) the monthly expiry nearest 30 days stands for '30 days'. Assignment only at expiry, on the close. Option short = 1 is the mirrored side of p.462 (calls until delivered short, then puts). No dividends, no interest on the cash. No tested result is printed.";
const HALF_NOTE: &str = "[Declared adaptation (R4 #340) + 2 counted unstated choices (#339/#400), R4 #1017] Printed (pdf p.24): 50 % of the highest price ever sold; 'when once these points are exceeded, you should reverse the position'. Long when the close crosses that level upwards, short when it crosses downwards, filled at that close, no costs. Choices: (1) the highest price is the highest in the data we hold up to the previous bar, later than the true history of most series: prices before our data start are not known; (2) crossing means by the close. Option point = 1: the second printed level, half-way between the extreme low and the extreme high. Signals are very rare: the independent reference gives 6 trades on SPY and 12 on NIFTY 50. Book example (p.24): Celanese high 58 in 1951, 50 % is 29; it broke 29 in April 1953, never sold 2 points higher and declined to 16 in 1954. No tested result is printed.";

const ON_NOTE: &str = "[Declared adaptation (R4 #340/#364, #380) + 4 counted unstated readings (#339/#400)] Printed (Chapter 3, pp.72-75 = printed pp.69-72, 'purely mechanical ... you use no judgement but simply follow rules and reverse your position when the Overnight Chart indicates it'): the Overnight Chart is taken from the daily high and low chart; 'as long as a stock makes higher bottoms each day, you move the Overnight Chart up, but the first day it makes 1/4 point or more under a previous day's bottom you move the Overnight Chart down to this level, but always recording the highest top reached before the Overnight Chart turns. Then as long as the Overnight Chart makes lower bottoms, you continue to move it down. Should it make a higher bottom and a lower top the same day, you would move it up to the top of that day because the Overnight Chart is based on bottoms'; a wide day is taken high first, then low. Rule 4/7: when the chart reverses, reverse the position and go with the trend. Coded: always in the market, short when the chart turns down, long when it turns up. The printed record of the highest top reached before the chart turns, and the 'higher bottom and lower top the same day: move it up to the top of that day' step, only fix the chart\'s drawn level and are NOT coded: the position follows the turn of direction alone, so no trade depends on them. Unstated: (1) the 1/4 point of a 1915 stock around $50 is a fixed price amount, scaled to a percentage of the chart bottom (0.5 percent, 0.25 / 50), option p.pct; (2) fills: the short at the break level (1/4 point under the previous bottom, the day's open if it gaps below), the long at the next open because a higher bottom is only known when the day is complete; (3) in a down chart the first day with a higher bottom than the previous chart bottom turns it up, whatever its top; a day inside the 1/4 point band changes nothing; (4) no position until the first turn of the chart, which starts up on the first bar of the run. Not coded: the stop orders of 1 or 3 points, buying or selling on double and triple tops or bottoms, the Resistance Levels (half-way points), doubling up and pyramiding (Rules 1-9) and the capital rule: they need discretion about which bottoms count or sizing the unit method does not give. The printed U.S. Steel record 1915-1930 (pp.76-115) is a discretionary use of those rules and is not reproduced; no printed figure is compared. One unit, no costs.";

const NOTE: &str = "[Declared adaptation (R4 #340/#364) + 3 counted unstated choices (#339/#400)] The book studies the Dow-Jones 20 Railroad averages 1896-1914 weekly; the rule is run on the index series we hold, one fixed unit, no costs. A week is Monday to Sunday, its bar is the high and low of its trading days. (1) The line changes at the week's last close and the order is filled at the next open (the causal default, R4 #373/#469; NIFTY 50 entries start at the real-open date 2011-01-01); (2) a week with a higher bottom but not a higher top, or a higher top but not a higher bottom, leaves the colour unchanged (the book names only the two changes), and a position needs a red line first (no trade before the first red week, so no guess at the starting colour); (3) the sell is an exit to flat (long only), the book says SELL and prints no short rule; the labelled option short = 1 reverses and sells short at the change to red. The 1 to 3 point stop of the book's buying-point rules (p.244) is not used: it belongs to the old-top/old-bottom rules, not to the trend line rule.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Gann: buy when the weekly trend line changes red to green, sell when green to red", group: "W.D. Gann Master Stock Market Course", dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
        "E|\"BUY WHEN THE RED TREND LINE CHANGES TO GREEN\" (p.243): the first week that makes a higher bottom and a higher top than the previous week turns the line green",
        "X|\"SELL WHEN THE GREEN TREND LINE CHANGES TO RED\" (p.243): the first week with a lower bottom than the previous week turns the line red",
    ] },
    StrategyDef { id: ON_ID, name: "Gann Overnight Chart: reverse long and short when the bottoms-based chart turns (1/4 point break)", group: "W.D. Gann Master Stock Market Course", dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: ON_NOTE, claim: None, rules: &[
        "F|\"As long as a stock makes higher bottoms each day, you move the Overnight Chart up, but the first day it makes 1/4 point or more under a previous day's bottom you move the Overnight Chart down to this level\" (p.72)",
        "F|\"Then as long as the Overnight Chart makes lower bottoms, you continue to move it down. Should it make a higher bottom and a lower top the same day, you would move it up to the top of that day because the Overnight Chart is based on bottoms.\" (p.72)",
        "E|\"You use no judgement but simply follow rules and reverse your position when the Overnight Chart indicates it.\" (p.72; Rule 4 p.73: when the chart has reversed, reverse position)",
        "X|\"every time the trend changes or a stop loss order is caught, we reverse position. If the trend has changed and it is time to sell out longs, it is also time to go short, and vice versa.\" (Rule 7, p.74)",
    ] },
    StrategyDef { id: JAN_ID, name: "Gann: January 2-7 and 15-21 high and low, long above, short below", group: "W.D. Gann Master Stock Market Course", dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: JAN_NOTE, claim: None, rules: &[
        "F|\"Watch these periods each year and note the high and low prices made.\" January 2nd to 7th and 15th to 21st (pdf p.222)",
        "E|\"Until these high prices are crossed or low prices broken, consider the trend up or down.\": buy when the January high is crossed, sell short when the January low is broken (pdf p.222)",
        "X|The opposite level reverses the position",
    ] },
    StrategyDef { id: WHEEL_ID, name: "Gann: sell 30-day puts until the stock is delivered, then 30-day calls until it is called", group: "W.D. Gann Master Stock Market Course", dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: WHEEL_NOTE, claim: None, rules: &[
        "E|Sell a put good 30 days below the market; if the stock is not delivered, sell another (pdf p.461)",
        "F|Once the stock is delivered: \"it is nearly always to your advantage to sell CALLS good 30 days until your stock is called\" (pdf p.462)",
        "X|The stock is called away at the strike; start again with puts (pdf p.461-462)",
    ] },
    StrategyDef { id: HALF_ID, name: "Gann: reverse when price crosses 50 % of the highest price ever", group: "W.D. Gann Master Stock Market Course", dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: HALF_NOTE, claim: None, rules: &[
        "E|Buy when the price crosses 50 % of the highest price ever sold (pdf p.24)",
        "E|Sell short when the price breaks 50 % of the highest price ever sold (pdf p.24)",
        "X|\"when once these points are exceeded, you should reverse the position\" (pdf p.24)",
    ] },
    StrategyDef { id: MID_ID, name: "Gann: buy or sell at the half-way point of the yearly range, stop just beyond it", group: "W.D. Gann Master Stock Market Course", dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: MID_NOTE, claim: None, rules: &[
        "E|\"When a stock advances or declines to this half-way point, you should sell or buy\" (pdf p.265)",
        "X|\"with a stop loss order of 1,2, or 3 points\" (pdf p.265); target at the 5/8 (3/8) point, the next level the page names",
    ] },
    StrategyDef { id: FOUR_ID, name: "Gann: buy after the fourth higher weekly close in a row", group: "W.D. Gann Master Stock Market Course", dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: FOUR_NOTE, claim: None, rules: &[
        "E|\"when any stock closes higher the 4th consecutive week, it will go higher\" (pdf p.286)",
        "X|Not printed: sold after the first lower weekly close",
    ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { match id { ID => Some(("gmsmc", "Weekly trend line", "Green/Red trend line on weekly highs and lows")), ON_ID => Some(("gmsmc_overnight", "Overnight Chart", "daily bottoms chart, 1/4 point break reverses")), JAN_ID => Some(("gmsmc_january", "January periods", "high and low of 2-7 and 15-21 January")), WHEEL_ID => Some(("gmsmc_put_call", "Puts then calls", "sell puts until delivered, then calls")), HALF_ID => Some(("gmsmc_half_high", "50 percent of the high", "reverse at half the highest price")), MID_ID => Some(("gmsmc_half_way", "Half-way point", "half of the 252-day range")), FOUR_ID => Some(("gmsmc_four_weeks", "Four higher weeks", "fourth higher weekly close")), _ => None } }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    if id == ON_ID { return Some(vec![p("pct", "Break distance, percent of the chart bottom (printed 1/4 point on a stock near $50 = 0.5)", 0.5, 0.05, 5., 0.05), p("swing", "0 = reverse on every turn of the chart; 1 = only when the previous swing top or bottom is broken (p.74, Rules 4 and 6)", 0., 0., 1., 1.), p("margin", "Swing version: break of the old top or bottom, points on a $50 stock (printed 1 or 3)", 1., 1., 3., 2.)]); }
    if id == MID_ID || id == FOUR_ID { return Some(vec![]); }
    if id == JAN_ID { return Some(vec![p("each", "0 = one pair of levels from both periods (from 22 Jan); 1 = each period sets its own", 1., 0., 1., 1.)]); }
    if id == WHEEL_ID { return Some(vec![p("put", "Put strike, percent below the close", 6., 0., 25., 1.), p("call", "Call strike, percent above the close", 6., 0., 25., 1.), p("short", "1 = the mirrored short side of p.462", 0., 0., 1., 1.)]); }
    if id == HALF_ID { return Some(vec![p("point", "0 = 50 % of the highest price; 1 = half-way between extreme low and high", 0., 0., 1., 1.)]); }
    if id != ID { return None; }
    Some(vec![p("short", "0 = long only (sell exits); 1 = sell short at the change to red", 0., 0., 1., 1.)])
}

fn real_open_from(ticker: &str) -> Option<&'static str> { match ticker { "NIFTY 50" => Some("2011-01-01"), "NIFTYMIDCAP100" => Some("2013-04-01"), _ => None } }

/// Gann's Overnight Chart (Ch.3 p.72): up while bottoms rise, down on a 1/4-point break of the previous bottom, up again on the first higher bottom; the position follows the chart
fn overnight(x: &Ctx, from: usize, to: usize, pct: f64) -> Vec<Trade> {
    let mk = |d: f64, e: usize, epx: f64, t: usize, tpx: f64, why: &str, kind: &'static str, open: bool| Trade { dir: d, legs: vec![Leg { i: e, px: epx, w: 1.0 }], exit_i: t, exit_px: tpx, reason: why.into(), entry_kind: kind, signal_i: t, open, exits: vec![] };
    let (mut up, mut bot) = (true, x.l[from]);
    let mut pos: Option<(f64, usize, f64, &'static str)> = None; // dir, entry bar, entry price, entry kind
    let mut out: Vec<Trade> = Vec::new();
    for t in from + 1..=to {
        if up {
            let trig = bot * (1.0 - pct / 100.0);
            if x.l[t] <= trig { // the chart turns down: reverse at the break level, or the open if it gaps below
                let px = x.o[t].min(trig);
                if let Some((d, e, epx, k)) = pos.take() { out.push(mk(d, e, epx, t, px, "Overnight Chart turned down", k, false)); }
                pos = Some((-1., t, px, "stop")); up = false; bot = x.l[t];
            } else if x.l[t] > bot { bot = x.l[t]; }
        } else if x.l[t] < bot { bot = x.l[t]; }
        else if x.l[t] > bot { // a higher bottom: the chart turns up; the long is taken at the next open
            if t + 1 > to { break; }
            let px = x.o[t + 1];
            if let Some((d, e, epx, k)) = pos.take() { out.push(mk(d, e, epx, t + 1, px, "Overnight Chart turned up", k, false)); }
            pos = Some((1., t + 1, px, "open")); up = true; bot = x.l[t];
        }
    }
    if let Some((d, e, epx, k)) = pos { out.push(mk(d, e, epx, to, x.c[to], "open", k, true)); }
    out
}

/// p.74: the Overnight Chart's last swing top and bottom; reverse only when one is broken by `margin` percent.
fn overnight_swing(x: &Ctx, from: usize, to: usize, pct: f64, margin: f64) -> Vec<Trade> {
    let (mut up, mut bot, mut peak, mut low) = (true, f64::MAX, f64::MIN, f64::MAX);
    let (mut top, mut floor) = (None::<f64>, None::<f64>);
    let mut seen = from;
    reverse_at(x, from, to, "old swing level broken", move |t| {
        if t < from { return None; }
        while seen < t { // the chart through the bar before t
            let (h, l) = (x.h[seen], x.l[seen]);
            if up {
                peak = peak.max(h);
                if l <= bot * (1. - pct / 100.) && bot < f64::MAX { top = Some(peak); up = false; bot = l; low = l; } else if l > bot || bot == f64::MAX { bot = l; }
            } else if l > bot { floor = Some(low); up = true; bot = l; peak = h; } else { bot = l; low = low.min(l); }
            seen += 1;
        }
        let buy = top.map_or(f64::MAX, |v| v * (1. + margin / 100.));
        let sell = floor.map_or(f64::MIN, |v| v * (1. - margin / 100.));
        Some((buy, sell, true, true))
    })
}

/// p.265: half of the prior 252 sessions' range; buy a fall to it, sell a rise to it, stop 2 percent beyond, target 5/8 or 3/8.
fn half_way(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let mk = |d: f64, e: usize, epx: f64, t: usize, tpx: f64, why: &str, open: bool| Trade { dir: d, legs: vec![Leg { i: e, px: epx, w: 1.0 }], exit_i: t, exit_px: tpx, reason: why.into(), entry_kind: "limit", signal_i: t, open, exits: vec![] };
    let mut pos: Option<(f64, usize, f64, f64, f64)> = None; // dir, entry bar, price, stop, target
    let mut out = Vec::new();
    for t in from.max(252)..=to {
        if let Some((d, e, epx, st, tg)) = pos {
            let (hit_st, hit_tg) = if d > 0. { (x.l[t] <= st, x.h[t] >= tg) } else { (x.h[t] >= st, x.l[t] <= tg) };
            if hit_st { out.push(mk(d, e, epx, t, if d > 0. { x.o[t].min(st) } else { x.o[t].max(st) }, "stop", false)); pos = None; }
            else if hit_tg { out.push(mk(d, e, epx, t, if d > 0. { x.o[t].max(tg) } else { x.o[t].min(tg) }, "next resistance point", false)); pos = None; }
            continue;
        }
        let hi = (t - 252..t).map(|k| x.h[k]).fold(f64::MIN, f64::max);
        let lo = (t - 252..t).map(|k| x.l[k]).fold(f64::MAX, f64::min);
        let mid = (hi + lo) / 2.;
        let d: f64 = if x.c[t - 1] > mid && x.l[t] <= mid { 1. } else if x.c[t - 1] < mid && x.h[t] >= mid { -1. } else { continue };
        let px = if d > 0. { x.o[t].min(mid) } else { x.o[t].max(mid) };
        let (st, tg) = (mid * (1. - d * 0.02), mid + d * (hi - lo) / 8.);
        // the stop can be hit on the entry day; the target is not used that day (order inside the day unknown)
        if if d > 0. { x.l[t] <= st } else { x.h[t] >= st } { out.push(mk(d, t, px, t, if d > 0. { px.min(st) } else { px.max(st) }, "stop", false)); }
        else { pos = Some((d, t, px, st, tg)); }
    }
    if let Some((d, e, epx, ..)) = pos { out.push(mk(d, e, epx, to, x.c[to], "open", true)); }
    out
}

/// p.286: buy after the fourth higher weekly close in a row, sell after the first lower one; both at the next open.
fn four_weeks(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let wk = |i: usize| (crate::books::sctraub::days(&x.r[i].date) + 3).div_euclid(7);
    let (mut prev, mut run, mut pos) = (None::<f64>, 0, None::<(usize, f64)>);
    let mut out = Vec::new();
    for t in from..to {
        if wk(t + 1) == wk(t) { continue; }
        if let Some(pc) = prev {
            run = if x.c[t] > pc { run + 1 } else { 0 };
            let fill = t + 1;
            if run >= 4 && pos.is_none() { pos = Some((fill, x.o[fill])); }
            else if x.c[t] < pc { if let Some((e, epx)) = pos.take() { let mut tr = crate::books::lg3k::tr(1., e, epx, fill, x.o[fill], "lower weekly close", "open", false); tr.signal_i = t; out.push(tr); } }
        }
        prev = Some(x.c[t]);
    }
    if let Some((e, epx)) = pos { out.push(crate::books::lg3k::tr(1., e, epx, to, x.c[to], "open", "open", true)); }
    out
}

/// Stop-and-reverse at two levels. `levels(t)` = (buy above, sell below, may buy, may sell) known before bar t; the last two
/// only matter while flat. A flat bar that touches both is skipped.
fn reverse_at(x: &Ctx, from: usize, to: usize, why: &str, mut levels: impl FnMut(usize) -> Option<(f64, f64, bool, bool)>) -> Vec<Trade> {
    let mk = |d: f64, e: usize, epx: f64, t: usize, tpx: f64, why: &str, open: bool| Trade { dir: d, legs: vec![Leg { i: e, px: epx, w: 1.0 }], exit_i: t, exit_px: tpx, reason: why.into(), entry_kind: "stop", signal_i: t, open, exits: vec![] };
    let mut pos: Option<(f64, usize, f64)> = None;
    let mut out: Vec<Trade> = Vec::new();
    for t in 0..=to {
        let Some((up, dn, may_up, may_dn)) = levels(t) else { continue };
        if t < from { continue; }
        let d = pos.map_or(0.0, |p| p.0);
        let buy = x.h[t] > up && (d < 0.0 || (d == 0.0 && may_up));
        let sell = x.l[t] < dn && (d > 0.0 || (d == 0.0 && may_dn));
        if buy == sell { continue; }
        let (nd, px) = if buy { (1.0, x.o[t].max(up)) } else { (-1.0, x.o[t].min(dn)) };
        if let Some((d, e, epx)) = pos.take() { out.push(mk(d, e, epx, t, px, why, false)); }
        pos = Some((nd, t, px));
    }
    if let Some((d, e, epx)) = pos { out.push(mk(d, e, epx, to, x.c[to], "open", true)); }
    out
}

/// High and low of January 2-7 and 15-21; `each` = every period replaces the levels when it ends, else both make one pair.
fn january(x: &Ctx, from: usize, to: usize, each: bool) -> Vec<Trade> {
    let mut pending: Option<(u32, u32, f64, f64)> = None; // (year, last day of the period, high, low)
    let mut level: Option<(f64, f64)> = None;
    reverse_at(x, from, to, "January level broken", move |t| {
        let date = x.r[t].date.as_str();
        let (y, m, d): (u32, u32, u32) = (date[..4].parse().ok()?, date[5..7].parse().ok()?, date[8..10].parse().ok()?);
        if let Some((py, end, h, l)) = pending { if (y, m, d) > (py, 1, end) { level = Some((h, l)); pending = None; } }
        let end = match (m, d) { (1, 2..=7) => Some(if each { 7 } else { 21 }), (1, 15..=21) => Some(21), _ => None };
        let out = level.map(|(h, l)| (h, l, true, true));
        if let Some(end) = end { // this bar joins the period after its own levels are read
            let (h, l) = pending.map_or((f64::MIN, f64::MAX), |p| (p.2, p.3));
            pending = Some((y, end, h.max(x.h[t]), l.min(x.l[t])));
        }
        out
    })
}

/// Half of the highest high of all bars before t (p.24), or with `mid` half-way between the extreme low and high before t.
/// Crossing by the close (R4 #1017), filled at that close. Flat: only a close that crosses the level opens.
fn half_high(x: &Ctx, from: usize, to: usize, mid: bool) -> Vec<Trade> {
    let mk = |d: f64, e: usize, t: usize, why: &str, open: bool| Trade { dir: d, legs: vec![Leg { i: e, px: x.c[e], w: 1.0 }], exit_i: t, exit_px: x.c[t], reason: why.into(), entry_kind: "close", signal_i: t, open, exits: vec![] };
    let (mut top, mut low) = (f64::MIN, f64::MAX);
    let mut pos: Option<(f64, usize)> = None;
    let mut out = Vec::new();
    for t in 0..=to {
        let lv = if mid { (top + low) / 2. } else { top / 2. };
        top = top.max(x.h[t]);
        low = low.min(x.l[t]);
        if t == 0 || t < from { continue; }
        let d = pos.map_or(0., |p| p.0);
        let buy = x.c[t] > lv && (d < 0. || (d == 0. && x.c[t - 1] <= lv));
        let sell = x.c[t] < lv && (d > 0. || (d == 0. && x.c[t - 1] >= lv));
        if !buy && !sell { continue; }
        if let Some((d, e)) = pos.take() { out.push(mk(d, e, t, "crossed the half level", false)); }
        pos = Some((if buy { 1. } else { -1. }, t));
    }
    if let Some((d, e)) = pos { out.push(mk(d, e, to, "open", true)); }
    out
}

/// Puts until the fund is delivered, then calls against it until it is called (p.461-462); one position per option month.
/// `short` = the mirror on p.462: calls until the fund is delivered short, then puts until it is bought back.
pub fn option_positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> {
    use crate::options::{self as opt, Contract};
    if id != WHEEL_ID { return None; }
    let Some(chain) = x.options else { return Some(Err(crate::books::oiss::NO_CHAIN.into())) };
    let (put_pct, call_pct) = (p.get("put").copied().unwrap_or(6.) / 100., p.get("call").copied().unwrap_or(6.) / 100.);
    let short = p.get("short").copied().unwrap_or(0.) >= 0.5;
    let side = if short { -1. } else { 1. };
    // the fund held over sessions with no option to sell: its own P&L, charged only for a delivery
    let bare = |s: usize, e: usize, fresh: bool, open: bool| opt::Pos { dir: side, s0: x.c[s], entry_i: s, exit_i: e,
        pnl: (s..=e).map(|k| side * (x.c[k] - x.c[s])).collect(), open, traded: [if fresh { x.c[s] } else { 0. }, 0.],
        reason: format!("fund held, no option quoted from {}", x.r[s].date) };
    let mut w = opt::Window::new(chain, x, 8);
    let mut out = Vec::new();
    let (mut i, mut held, mut fresh, mut gap) = (from, false, false, None::<usize>);
    while i <= to {
        let today = opt::day_no(opt::ymd(&x.r[i].date));
        let day = w.at(i);
        let is_put = held == short;
        let pick = opt::expiries(day).into_iter().filter(|&e| opt::day_no(e) > today).min_by_key(|&e| (opt::day_no(e) - today - 30).abs()).and_then(|e| {
            let strikes = opt::strikes(day, e, is_put);
            let strike = if is_put { strikes.into_iter().rev().find(|s| *s <= x.c[i] * (1. - put_pct)) } else { strikes.into_iter().find(|s| *s >= x.c[i] * (1. + call_pct)) };
            strike.map(|strike| Contract { expiry: e, put: is_put, strike })
        });
        let Some((c, px0)) = pick.and_then(|c| w.quote(i, c).and_then(|q| q.fill_close()).map(|v| (c, v))) else {
            if held { gap.get_or_insert(i); }
            i += 1;
            continue;
        };
        if let Some(s) = gap.take() { out.push(bare(s, i, fresh, false)); fresh = false; }
        let (j, mut pnl, why, open, marks) = opt::follow(&mut w, x, c, -1.0, i, px0, to, &mut |_| None);
        let [a, b] = opt::traded(&[(px0, -1.0, &pnl)]);
        // at expiry on the close: a put takes the fund below the strike, a call at or above it
        let assigned = !open && if c.put { x.c[j] < c.strike } else { x.c[j] >= c.strike };
        let next = if held { !assigned } else { assigned };
        let traded = if held {
            for (k, v) in pnl.iter_mut().enumerate() { *v += side * (x.c[i + k] - x.c[i]); }
            // the fund is charged once in and once out, not on every option month
            [a + if fresh { x.c[i] } else { 0. }, b + if assigned { x.c[j] } else { 0. }]
        } else { [a, b] };
        let what = match (held, short) { (false, false) => "sold put", (false, true) => "sold call", (true, false) => "long the fund, sold call", (true, true) => "short the fund, sold put" };
        out.push(opt::Pos { dir: side, s0: x.c[i], entry_i: i, exit_i: j, pnl, open, traded,
            reason: format!("{why} · {what} {} exp {} at {px0:.2} on {} (fund {:.2}) · {}", c.strike, c.expiry, x.r[i].date, x.c[i], marks.text()) });
        if open || j == i { break; }
        fresh = !held && next;
        held = next;
        i = j;
    }
    if let Some(s) = gap { out.push(bare(s, to, fresh, true)); }
    Some(Ok(out))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if ![ID, ON_ID, JAN_ID, WHEEL_ID, HALF_ID, MID_ID, FOUR_ID].contains(&id) || from >= to || to >= x.r.len() { return None; }
    if id == JAN_ID { return Some(january(x, from, to, p.get("each").copied().unwrap_or(1.) >= 0.5)); }
    if id == HALF_ID { return Some(half_high(x, from, to, p.get("point").copied().unwrap_or(0.) >= 0.5)); }
    if id == WHEEL_ID { return option_positions(id, x, from, to, p).map(|r| crate::options::account(r.unwrap_or_default(), from, to, 0.0).trades); }
    if id == MID_ID { return Some(half_way(x, from, to)); }
    if id == FOUR_ID { return Some(four_weeks(x, from, to)); }
    if id == ON_ID {
        let pct = p.get("pct").copied().unwrap_or(0.5).max(0.01);
        // 1 point on a $50 stock = 2 percent
        return Some(if p.get("swing").copied().unwrap_or(0.) >= 0.5 { overnight_swing(x, from, to, pct, 2. * p.get("margin").copied().unwrap_or(1.)) } else { overnight(x, from, to, pct) });
    }
    let rev = p.get("short").copied().unwrap_or(0.) >= 0.5;
    let wk = |i: usize| (crate::books::sctraub::days(&x.r[i].date) + 3).div_euclid(7);
    let cut = x.r.first().and_then(|r| real_open_from(&r.ticker));
    let mut out: Vec<Trade> = Vec::new();
    let mut pos: Option<(f64, usize, f64)> = None; // (dir, entry bar, entry px)
    let mk = |d: f64, e: usize, epx: f64, t: usize, tpx: f64, sig: usize, why: &str, open: bool| { let mut tr = crate::books::lg3k::tr(d, e, epx, t, tpx, why, "open", open); tr.signal_i = sig; tr };
    let mut red: Option<bool> = None; // None until the first red week
    let mut prev: Option<(f64, f64)> = None; // (high, low) of the previous complete week
    let (mut wh, mut wl) = (f64::MIN, f64::MAX);
    for t in from..=to {
        if t == from || wk(t) != wk(t - 1) { wh = f64::MIN; wl = f64::MAX; } // a new week starts
        wh = wh.max(x.h[t]); wl = wl.min(x.l[t]);
        if t == to || wk(t + 1) == wk(t) { continue; } // not the last bar of a complete week (the data's last week has no fill bar)
        // t is the last bar of a complete week; the order is filled at the next bar's open
        if let Some((ph, pl)) = prev {
            let new = if wl < pl { Some(true) } else if wl > pl && wh > ph { Some(false) } else { red };
            let (sig, fill) = (t, t + 1);
            let ok_fill = !cut.is_some_and(|d| x.r[fill].date.as_str() < d);
            if red == Some(true) && new == Some(false) && ok_fill { // red -> green: buy
                if let Some((d, e, epx)) = pos.take() { out.push(mk(d, e, epx, fill, x.o[fill], sig, "change to green", false)); }
                pos = Some((1., fill, x.o[fill]));
            } else if red == Some(false) && new == Some(true) { // green -> red: sell
                if let Some((d, e, epx)) = pos.take() { out.push(mk(d, e, epx, fill, x.o[fill], sig, "change to red, sold at the next open", false)); }
                if rev && ok_fill { pos = Some((-1., fill, x.o[fill])); }
            }
            red = new;
        }
        prev = Some((wh, wl));
    }
    if let Some((d, e, epx)) = pos { out.push(mk(d, e, epx, to, x.c[to], to, "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overnight_chart_reverses_on_the_quarter_point_break() {
        use crate::Row;
        let b = |d: u32, o: f64, h: f64, l: f64, c: f64| Row { ticker: "T".into(), date: format!("2000-01-{:02}", d), open: o, high: h, low: l, close: c, volume: None };
        // bottoms rise 100, 101, 102; day 4 breaks 102 by more than 0.5 percent -> short at the break 101.49; day 5 low 103 is a higher bottom -> long at day 6 open
        let r = vec![b(3, 101., 103., 100., 102.), b(4, 102., 104., 101., 103.), b(5, 103., 105., 102., 104.), b(6, 103., 103.5, 100., 101.), b(7, 101., 106., 103., 105.), b(10, 105.5, 107., 104., 106.)];
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ON_ID, &x, 0, 5, &Params::new()).unwrap();
        assert_eq!(t.len(), 2);
        assert!(t[0].dir < 0. && (t[0].legs[0].px - 101.49).abs() < 1e-9 && t[0].legs[0].i == 3 && t[0].exit_i == 5 && (t[0].exit_px - 105.5).abs() < 1e-9);
        assert!(t[1].dir > 0. && t[1].open);
    }
    #[test]
    fn january_levels_reverse_and_half_high() {
        use crate::Row;
        let b = |date: &str, o: f64, h: f64, l: f64, c: f64| Row { ticker: "T".into(), date: date.into(), open: o, high: h, low: l, close: c, volume: None };
        // second window replaces the first: levels 105/96; long above 105, reversed below 96
        let r = vec![b("2000-01-03", 100., 110., 95., 100.), b("2000-01-17", 100., 105., 96., 100.), b("2000-01-24", 100., 111., 99., 108.), b("2000-02-01", 95., 96., 85., 88.)];
        let t = run(JAN_ID, &Ctx::new(&r, &r, &[]), 0, 3, &Params::new()).unwrap();
        assert_eq!(t.iter().map(|t| (t.dir, t.legs[0].px)).collect::<Vec<_>>(), vec![(1., 105.), (-1., 95.)]);
        // top 200, half 100: break down on bar 1, cross up on bar 2
        let r = vec![b("2000-01-03", 150., 200., 140., 150.), b("2000-01-04", 120., 121., 99., 99.5), b("2000-01-05", 99., 104., 98., 103.)];
        let t = run(HALF_ID, &Ctx::new(&r, &r, &[]), 0, 2, &Params::new()).unwrap();
        assert_eq!(t.iter().map(|t| (t.dir, t.legs[0].px)).collect::<Vec<_>>(), vec![(-1., 99.5), (1., 103.)]);
    }
    #[test]
    fn four_higher_weeks_buys_and_a_lower_week_sells() {
        use crate::Row;
        // one bar a week (Mondays): four higher closes, then a lower one
        let r: Vec<Row> = [("2000-01-03", 10.), ("2000-01-10", 11.), ("2000-01-17", 12.), ("2000-01-24", 13.), ("2000-01-31", 14.), ("2000-02-07", 13.5), ("2000-02-14", 13.)].iter()
            .map(|&(d, c)| Row { ticker: "T".into(), date: d.into(), open: c, high: c, low: c, close: c, volume: None }).collect();
        let t = run(FOUR_ID, &Ctx::new(&r, &r, &[]), 0, 6, &Params::new()).unwrap();
        assert_eq!((t.len(), t[0].legs[0].i, t[0].exit_i), (1, 5, 6));
    }
    #[test]
    fn delivered_fund_is_carried_while_no_call_is_quoted() {
        use crate::Row;
        let days = [("2004-01-02", 100.), ("2004-01-05", 90.), ("2004-01-06", 91.), ("2004-01-07", 92.), ("2004-01-08", 100.)];
        let r: Vec<Row> = days.iter().map(|&(d, c)| Row { ticker: "T".into(), date: d.into(), open: c, high: c, low: c, close: c, volume: None }).collect();
        // a put on day 0, nothing while the delivered fund falls under the next strike, a call on day 3
        let lines = [("2004-01-02", "20040105,P,94,1.0,1.2,1.1,10"), ("2004-01-07", "20040108,C,98,1.0,1.2,1.1,10")];
        let (mut csv, mut idx) = (String::from("Date,Expiry,Type,Strike,Bid,Ask,Last,Volume\n"), String::from("Date,offset,bytes\n"));
        for (d, l) in lines { let at = csv.len(); csv += &format!("{d},{l}\n"); idx += &format!("{d},{at},{}\n", csv.len() - at); }
        let dir = std::env::temp_dir().join(format!("gmsmc-fixture-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("T.opt.csv"), csv).unwrap();
        std::fs::write(dir.join("T.optidx.csv"), idx).unwrap();
        let chain: &'static _ = Box::leak(Box::new(crate::options::Chain::load(dir.to_str().unwrap(), "T").unwrap()));
        let mut x = Ctx::new(&r, &r, &[]);
        x.options = Some(chain);
        let p = option_positions(WHEEL_ID, &x, 0, 4, &Params::new()).unwrap().unwrap();
        assert_eq!(p.iter().map(|p| (p.entry_i, p.exit_i)).collect::<Vec<_>>(), vec![(0, 1), (1, 3), (3, 4)]);
        assert_eq!((p[1].pnl.clone(), p[1].traded), (vec![0., 1., 2.], [90., 0.]));
    }
    #[test]
    fn new_gann_cards_run() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        for (id, p) in [(MID_ID, Params::new()), (ON_ID, [("swing".to_string(), 1.)].into_iter().collect())] {
            assert!(run(id, &x, 0, r.len() - 1, &p).unwrap().iter().all(|t| t.exit_i >= t.legs[0].i));
        }
    }
    #[test]
    fn gmsmc_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty() && t.iter().all(|t| t.exit_i >= t.legs[0].i));
    }
}
