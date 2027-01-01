//! William J. O'Neil - CANSLIM. Book id `canslim` (How to Make Money in Stocks, 2nd ed. 1995; the canslim_* cards: 4th ed. 2009); the short-selling book
//! (with Gil Morales, 2005), 24 Essential Lessons, The Successful Investor and the 1999 AAII sell-rules article restate it.
//! Reading: claude-continuation-20261020/authors/oneil/agents/. Catalogue only: base breakouts are read on charts, the
//! C-A-N-S-L-I screens need fundamentals and the IBD relative-strength rank, and market direction (follow-through day,
//! distribution) uses total NYSE volume with the sell signal described rather than defined.
use crate::connors::{at_close, fill_param, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

// Lane K2 (1 Jan 2027, rows 2084-2101; R4 #1166): the price rules of the 4th edition (2009), read from D080671.
// A week is 5 sessions. The 10-week line is the 50-day average of closes.
macro_rules! exits { () => { "X|Sell when 20% up from the purchase price; a stock up 20% within three weeks is held at least eight weeks; cut every loss at 8% below the purchase price (pdf pp.265-266)" }; }
macro_rules! common { () => { " Shared rules (R4 #1166): bought at the next open after the breakout day (option fill = 1: at that close, not tradable); no purchase more than 5% past the pivot; breakout volume at least 50% above its 50-day average; one position per stock. A volume test cannot pass when a day it reads has no volume. The book's earnings, sponsorship, relative-strength and group screens pick the stocks before the chart rule: their data is not held, so no result is compared with the book's figures. Actual stocks, current membership (survivorship)." }; }
const CARDS: &[(&str, &str, &[&str], &str)] = &[
    ("canslim_cup", "Cup with handle: breakout above the handle peak on volume",
     &["E|After a rise of 30% or more, a cup of 7 to 65 weeks, 12% to 33% deep, with a handle of one week or more in its upper half, above the 10-week line and no more than 12% deep; buy at the handle peak on volume 50% above average (pdf pp.117-125)", exits!()],
     concat!("[4 counted unstated choices: the 30% rise is measured from the lowest low of the 252 sessions before the left peak; the handle starts at the highest high after the cup low; fill; sold at the end of week 8 (option 26).] The left peak is the highest high of the last 65 weeks. The handle's downward drift and tight closes are chart judgement and are not coded. Option max_depth 50 allows the book's deeper cups.", common!())),
    ("canslim_double_bottom", "Double bottom: breakout above the middle peak of the W",
     &["E|A W-shaped base of 7 weeks or more whose second low matches or undercuts the first; buy above the middle peak, which is below the base high, on volume 50% above average (pdf pp.130-131); depth and length as for the cup", exits!()],
     concat!("[4 counted unstated choices: the middle peak is the highest one-week swing high (no higher high 5 sessions either side) between the left peak and the second low; the 30% rise is measured from the lowest low of the 252 sessions before the left peak; fill; sold at the end of week 8 (option 26).] The left peak is the highest high of the last 65 weeks; the second low is the lowest low since it. Handles on double bottoms are not coded.", common!())),
    ("canslim_flat_base", "Flat base: breakout after five weeks no more than 15% deep",
     &["E|After an advance of 20% or more, a sideways base of at least five weeks that does not correct more than 15% (pdf p.134); buy the breakout above its high on volume 50% above average", exits!()],
     concat!("[3 counted unstated choices: the 20% advance is the base high over the lowest low of the 126 sessions before it; fill; sold at the end of week 8 (option 26).] The base is the longest stretch ending the day before the breakout whose range is no more than 15% of its high.", common!())),
    ("canslim_high_tight_flag", "High, tight flag: doubling in 4 to 8 weeks, then a 3 to 5 week flag",
     &["E|A rise of 100% or more in 4 to 8 weeks, then 3 to 5 weeks correcting no more than 25% (pdf p.138); buy the breakout above the flag high on volume 50% above average", exits!()],
     concat!("[3 counted unstated choices: the flag high is the top of the rise (read from the book's charts); fill; sold at the end of week 8 (option 26).]", common!())),
    ("canslim_ascending", "Ascending base: three pullbacks of 10 to 20% with higher lows",
     &["E|Three pullbacks of 10% to 20%, each low higher than the one before (pdf p.145); buy the breakout above the last high on volume 50% above average", exits!()],
     concat!("[4 counted unstated choices: the pivot is the high before the third pullback; 'after a breakout' = the first of the three highs is a 52-week high; fill; sold at the end of week 8 (option 26).] A pullback starts when the low is 10% under the running high and ends when a close is above that high.", common!())),
    ("canslim_ten_week_return", "Buy back above the 10-week line after three weeks below it",
     &["E|Buy after 3 weeks below the 10-week moving average line, when volume picks up and price moves back up through the line (pdf p.28; pp.26, 89)", exits!()],
     concat!("[3 counted unstated choices: the stock is a leader, with a 52-week high in the 26 weeks before it went below; fill; sold at the end of week 8 (option 26).] Calendar weeks; three or more weekly closes below the average of the last 10 weekly closes, then a weekly close above it on more volume than the week before. No pivot, so no 5% limit and no 50% volume test.", common!())),
];
const BEAR: &str = "canslim_bear_buy";
const BEAR_NOTE: &str = "[4 counted unstated choices: a broad index or index ETF stands for the growth fund; the recession condition is left out; one purchase until a new high; fill (next open; option fill = 1: at that close, not tradable).] The peak is the highest close so far. Held two years (option years = 3), the book's 'up nicely in two or three years'. No stop: the text is about holding fund shares through bear markets. Borrowing to buy more is not coded.";

pub fn catalogue() -> Vec<StrategyDef> {
    use Status::*;
    let d = |id, name, group, dir, st, rules| StrategyDef { id, name, group, session: 0, dir, status: st, needs_volume: false,
        needs_vix: false, needs_series: &[], book: "canslim", rules, notes: "Read 2026-10-24 (authors/oneil/agents).", claim: None };
    let mut out = vec![
        d("onc_base_breakout", "CANSLIM base breakout (cup with handle) with earnings, RS and sponsorship screens", "C-A-N-S-L-I chapters", "Long",
          NotTestable("bases and pivots are read on charts; the screens need quarterly earnings, institutional ownership and the IBD relative-strength rank of all stocks"),
          &["E|Buy a breakout from a sound base on volume well above average in a stock meeting the C-A-N-S-L-I criteria"]),
        d("onc_market_direction", "M: follow-through day to buy, distribution to sell", "M = Market Direction (p.48-59)", "Long",
          NotTestable("the follow-through is 'day 3 to 10 of an attempted rally, total market volume up, Dow or S&P up 1% or more' (p.58-59), but the rally start, the distribution sell signal and the exit are described, not defined, and the volume is total NYSE volume"),
          &["E|Follow-through on rally day 3-10: volume above the day before and index up 1%+ (p.58-59)", "X|Heavy volume without further price progress on one or two days (p.50-51)"]),
        d("onc_sell_rules", "7-8% loss rule and 20-25% profit-taking", "Selling chapters; AAII 1999 article", "Long",
          NotTestable("exits for the discretionary base-breakout entry; no entry of their own"), &["X|Sell 7-8% below cost; take most profits at 20-25%"]),
        d("onc_short", "Short former leaders on the second break below the 50-day line", "How to Make Money Selling Stocks Short (2005)", "Short",
          NotTestable("'former big leader', 'abnormal break' and the 5-7 month wait are judgement; no exit rule"), &["E|Short a heavy-volume break back below the 50-day average after 2-4 rallies above it"]),
    ];
    let card = |id, name, rules, notes, volume| StrategyDef { id, name, group: "O'Neil · CANSLIM base patterns", session: 0, dir: "Long",
        status: Live, needs_volume: volume, needs_vix: false, needs_series: &[], book: "canslim", rules, notes, claim: None };
    for &(id, name, rules, note) in CARDS {
        out.push(card(id, name, rules, note, true));
    }
    out.push(card(BEAR, "Buy the market 30% off its peak and hold two years", &[
        "E|Consider adding to your fund when it is 30% or more off its peak (pdf p.403)",
        "X|If you're patient, the price should be up nicely in two or three years (pdf p.403)"], BEAR_NOTE, false));
    out
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    if id == BEAR { return Some(("canslim_bear_buy", "O'Neil bear-market buying", "30% off the peak")); }
    if id == "canslim_ten_week_return" { return Some(("canslim_10w", "O'Neil 10-week line buy-back", "3 weeks below")); }
    if id.starts_with("canslim_") { return Some(("canslim_base", "O'Neil base breakouts", "20% / 8% / 8 weeks")); }
    id.starts_with("onc_").then_some(("onc_nt", "O'Neil CANSLIM (held)", "-"))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    if id == BEAR { return Some(vec![p("off", "Percent off the peak (printed 30)", 30., 10., 60., 5.), p("years", "Years held (printed two or three)", 2., 1., 5., 1.), fill_param()]); }
    if !CARDS.iter().any(|c| c.0 == id) { return None; }
    let mut v = vec![p("weeks", "Weeks a fast 20% winner is held (printed at least 8; 26 = six months)", 8., 8., 52., 1.), fill_param()];
    if id == "canslim_cup" || id == "canslim_double_bottom" { v.push(p("max_depth", "Deepest base, percent (printed 33; up to 50 in bear-market recoveries)", 33., 15., 60., 1.)); }
    Some(v)
}

fn hi(x: &Ctx, a: usize, b: usize) -> usize { (a..b).fold(a, |m, i| if x.h[i] > x.h[m] { i } else { m }) }
fn lo(x: &Ctx, a: usize, b: usize) -> usize { (a..b).fold(a, |m, i| if x.l[i] < x.l[m] { i } else { m }) }
fn vol(x: &Ctx, i: usize) -> f64 { x.r[i].volume.unwrap_or(f64::NAN) }
fn week(date: &str) -> i64 {
    let n = |a: usize, b: usize| date.get(a..b).and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
    let (m, d) = (n(5, 7), n(8, 10));
    let y = n(0, 4) - i64::from(m <= 2);
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    (y * 365 + y / 4 - y / 100 + y / 400 + doy + 2).div_euclid(7) // Monday-based
}
/// The left peak A of a base ending before `t`: highest high of 65 weeks, at least 7 weeks back, after a 30% rise, depth in range.
fn base(x: &Ctx, t: usize, deep: f64) -> Option<(usize, usize)> {
    if t < 326 { return None; }
    let a = hi(x, t - 325, t);
    if t - a < 35 { return None; }
    let b = lo(x, a + 1, t);
    let depth = (x.h[a] - x.l[b]) / x.h[a];
    let before = lo(x, a.saturating_sub(252), a.max(1));
    (a >= 252 && depth >= 0.12 && depth <= deep && x.h[a] >= 1.3 * x.l[before]).then_some((a, b))
}
fn cup(x: &Ctx, t: usize, deep: f64, ma: &[f64]) -> Option<f64> {
    let (a, b) = base(x, t, deep)?;
    if b + 1 >= t { return None; }
    let c = hi(x, b + 1, t);
    let low = x.l[lo(x, c, t)];
    let ok = t - c >= 5 && low >= (x.h[a] + x.l[b]) / 2. && (x.h[c] - low) / x.h[c] <= 0.12 && (c..t).all(|i| x.c[i] - ma[i] > 1e-9 * ma[i]);
    ok.then_some(x.h[c])
}
fn double_bottom(x: &Ctx, t: usize, deep: f64) -> Option<f64> {
    let (a, b2) = base(x, t, deep)?;
    // the middle peak: highest one-week swing high between the left peak and the second low
    let m = (a + 6..b2.saturating_sub(5)).filter(|&k| (k - 5..=k + 5).all(|i| x.h[i] <= x.h[k])).fold(None::<usize>, |m, k| if m.is_some_and(|m| x.h[m] >= x.h[k]) { m } else { Some(k) })?;
    let pivot = x.h[m];
    (pivot < x.h[a] && (b2 + 1..t).all(|i| x.c[i] <= pivot)).then_some(pivot)
}
fn flat_base(x: &Ctx, t: usize) -> Option<f64> {
    if t == 0 { return None; }
    let (mut top, mut low, mut s) = (f64::MIN, f64::MAX, t);
    for k in (0..t).rev() {
        let (nt, nl) = (top.max(x.h[k]), low.min(x.l[k]));
        if (nt - nl) / nt > 0.15 { break; }
        if x.h[k] >= top { s = k; }
        (top, low) = (nt, nl);
    }
    if s == t || t - s < 25 || s < 126 { return None; }
    (top >= 1.2 * x.l[lo(x, s - 126, s)]).then_some(top)
}
fn high_tight_flag(x: &Ctx, t: usize) -> Option<f64> {
    if t < 65 { return None; }
    let p = hi(x, t - 25, t);
    if t - p < 15 || p < 40 { return None; }
    let top = x.h[p];
    let pole = x.l[lo(x, p - 40, p - 19)];
    (top >= x.h[hi(x, p - 40, p)] && top >= 2. * pole && (top - x.l[lo(x, p + 1, t)]) / top <= 0.25).then_some(top)
}
fn ascending(x: &Ctx, to: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; to + 1];
    let (mut peak, mut low) = (0usize, None::<f64>); // running high; the low of the pullback under it
    let mut done: Vec<(usize, f64, f64)> = Vec::new(); // high bar, low, depth
    for t in 1..=to {
        if let Some(l) = low {
            let l = l.min(x.l[t]);
            low = Some(l);
            if x.c[t] > x.h[peak] {
                done.push((peak, l, (x.h[peak] - l) / x.h[peak]));
                if done.len() >= 3 {
                    let w = &done[done.len() - 3..];
                    let first = w[0].0;
                    if w.iter().all(|v| v.2 <= 0.20) && w[0].1 < w[1].1 && w[1].1 < w[2].1 && x.h[w[0].0] < x.h[w[1].0] && x.h[w[1].0] < x.h[w[2].0]
                        && first >= 252 && x.h[first] >= x.h[hi(x, first - 252, first)] { out[t] = Some(x.h[peak]); }
                }
                (peak, low) = (t, None);
            }
        } else if x.h[t] > x.h[peak] { peak = t; }
        else if x.l[t] <= 0.9 * x.h[peak] { low = Some(x.l[t]); }
    }
    out
}
/// Marks the last session of a week whose close is back above the 10-week line (known once the next week's first bar exists).
fn ten_week(x: &Ctx, to: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; to + 1];
    let mut weeks: Vec<(usize, f64, bool)> = Vec::new(); // last bar, volume, closed below the line
    let (mut closes, mut sum, mut below) = (Vec::<f64>::new(), 0.0, 0usize);
    for t in 0..=to {
        sum += vol(x, t);
        if x.r.get(t + 1).is_none_or(|n| week(&n.date) == week(&x.r[t].date)) { continue; }
        closes.push(x.c[t]);
        let line = (closes.len() >= 10).then(|| closes[closes.len() - 10..].iter().sum::<f64>() / 10.);
        let under = line.is_some_and(|m| m - x.c[t] > 1e-9 * m);
        if under { below += 1; } else {
            if below >= 3 && line.is_some_and(|m| x.c[t] - m > 1e-9 * m) && weeks.last().is_some_and(|w| sum > w.1) {
                let first = weeks.len().checked_sub(below + 1).map(|i| weeks[i].0 + 1);
                // 26 weeks before the first week below, each high compared with the 252 sessions before it
                if let Some(first) = first.filter(|f| *f >= 382) {
                    if (first - 130..first).any(|k| x.h[k] >= x.h[hi(x, k - 252, k)]) { out[t] = Some(x.c[t]); }
                }
            }
            below = 0;
        }
        weeks.push((t, sum, under));
        sum = 0.0;
    }
    out
}

fn bear_buy(x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let g = |k: &str, d: f64| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d);
    let (off, hold, close) = (g("off", 30.) / 100., (g("years", 2.) * 252.).round() as usize, at_close(p));
    let (mut peak, mut armed) = (f64::MIN, true);
    let mut pos: Option<(usize, usize, f64)> = None; // signal bar, entry bar, fill
    let mut out = Vec::new();
    for t in 0..=to {
        if let Some((a, e, px)) = pos {
            if t >= e + hold { out.push(long(a, e, px, t, x.c[t], "time", close, false)); pos = None; }
        }
        if x.c[t] > peak { peak = x.c[t]; armed = true; }
        if armed && x.c[t] <= peak * (1. - off) {
            armed = false;
            if pos.is_none() && t >= from {
                if close { pos = Some((t, t, x.c[t])); } else if t < to { pos = Some((t, t + 1, x.o[t + 1])); }
            }
        }
    }
    if let Some((a, e, px)) = pos { out.push(long(a, e, px, to, x.c[to], "open", close, true)); }
    out
}
#[allow(clippy::too_many_arguments)]
fn long(a: usize, e: usize, epx: f64, t: usize, tpx: f64, why: &str, close: bool, open: bool) -> Trade {
    Trade { dir: 1., legs: vec![Leg { i: e, px: epx, w: 1.0 }], exit_i: t, exit_px: tpx, reason: why.into(), entry_kind: if close { "close" } else { "open" }, signal_i: a, open, exits: vec![] }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != BEAR && !CARDS.iter().any(|c| c.0 == id) { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    if id == BEAR { return Some(bear_buy(x, from, to, p)); }
    let g = |k: &str, d: f64| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d);
    let (hold, deep, close) = (g("weeks", 8.).round() as usize * 5, g("max_depth", 33.) / 100., at_close(p));
    let weekly = id == "canslim_ten_week_return";
    let ma: Vec<f64> = (0..=to).map(|i| if i < 49 { f64::NAN } else { x.c[i - 49..=i].iter().sum::<f64>() / 50. }).collect();
    let pre = match id { "canslim_ascending" => ascending(x, to), "canslim_ten_week_return" => ten_week(x, to), _ => Vec::new() };
    let signal = |t: usize| -> Option<f64> {
        let pivot = match id {
            "canslim_cup" => cup(x, t, deep, &ma),
            "canslim_double_bottom" => double_bottom(x, t, deep),
            "canslim_flat_base" => flat_base(x, t),
            "canslim_high_tight_flag" => high_tight_flag(x, t),
            _ => pre[t],
        }?;
        if weekly { return Some(pivot); }
        if t < 50 || !(x.c[t] > pivot && x.c[t] <= pivot * 1.05) { return None; }
        let avg = (t - 50..t).map(|i| vol(x, i)).sum::<f64>() / 50.;
        (avg > 0. && vol(x, t) >= 1.5 * avg).then_some(pivot)
    };
    let mut pos: Option<(usize, usize, f64, usize, bool)> = None; // signal bar, entry bar, fill, first session held, 8-week rule on
    let mut order: Option<(usize, f64)> = None;
    let mut out: Vec<Trade> = Vec::new();
    for t in from..=to {
        if let Some((a, pivot)) = order.take() {
            if weekly || x.o[t] <= pivot * 1.05 { pos = Some((a, t, x.o[t], t, false)); }
        }
        if let Some((a, e, fill, first, mut fast)) = pos {
            if t >= first {
                let (stop, tgt, n) = (fill * 0.92, fill * 1.2, t - first);
                let mut exit = None;
                if x.o[t] <= stop { exit = Some((x.o[t], "stop")); }
                else if !fast && x.o[t] >= tgt && n >= 15 { exit = Some((x.o[t], "target")); }
                else if x.l[t] <= stop { exit = Some((stop, "stop")); }
                else if !fast && x.h[t] >= tgt { if n < 15 { fast = true; } else { exit = Some((tgt, "target")); } }
                if exit.is_none() && fast && n + 1 >= hold { exit = Some((x.c[t], "time")); }
                match exit {
                    Some((px, why)) => { out.push(long(a, e, fill, t, px, why, close, false)); pos = None; }
                    None => pos = Some((a, e, fill, first, fast)),
                }
            }
        }
        if pos.is_some() { continue; }
        if let Some(pivot) = signal(t) {
            if close { pos = Some((t, t, x.c[t], t + 1, false)); } else if t < to { order = Some((t, pivot)); }
        }
    }
    if let Some((a, e, fill, _, _)) = pos { out.push(long(a, e, fill, to, x.c[to], "open", close, true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    /// (high, low, close, volume); the open is the close. Weekdays from Monday 3 Jan 2000.
    fn rows(b: &[(f64, f64, f64, f64)]) -> Vec<Row> {
        b.iter().enumerate().map(|(i, v)| { let d = i / 5 * 7 + i % 5; Row { ticker: "XYZ".into(), date: format!("{}-{:02}-{:02}", 2000 + d / 336, 1 + d % 336 / 28, 1 + d % 28), open: v.2, high: v.0, low: v.1, close: v.2, volume: Some(v.3) } }).collect()
    }
    fn go(id: &str, b: &[(f64, f64, f64, f64)]) -> Vec<Trade> {
        let r = rows(b);
        run(id, &Ctx::new(&r, &r, &[]), 0, r.len() - 1, &Params::new()).unwrap()
    }
    fn flat(n: usize, px: f64) -> Vec<(f64, f64, f64, f64)> { vec![(px * 1.01, px * 0.99, px, 100.); n] }
    #[test]
    fn a_volume_breakout_from_a_flat_base_buys_the_next_open_and_a_fast_winner_is_held_eight_weeks() {
        let mut b = flat(130, 10.);
        b.extend(flat(30, 13.));            // 30% advance, then six quiet weeks
        b.push((13.4, 13.0, 13.3, 200.));   // close above 13.13 on double volume
        b.push((13.4, 13.2, 13.3, 100.));   // bought at this open, 13.3
        b.extend(flat(50, 17.));            // +20% at once
        let t = go("canslim_flat_base", &b);
        assert!(t.len() == 1 && t[0].legs[0].i == 161 && t[0].legs[0].px == 13.3 && t[0].exit_i == 161 + 39 && t[0].reason == "time");
        b[160].3 = 140.;
        assert!(go("canslim_flat_base", &b).is_empty(), "volume under 50% above average");
    }
    #[test]
    fn a_fall_of_eight_percent_below_the_fill_stops_out() {
        let mut b = flat(130, 10.);
        b.extend(flat(30, 13.));
        b.extend([(13.4, 13.0, 13.3, 200.), (13.4, 13.2, 13.3, 100.), (13.3, 12.0, 12.5, 100.)]);
        let t = go("canslim_flat_base", &b);
        assert!(t.len() == 1 && t[0].reason == "stop" && (t[0].exit_px - 13.3 * 0.92).abs() < 1e-9);
    }
    #[test]
    fn a_market_thirty_percent_off_its_peak_is_bought_once_and_held_two_years() {
        let mut b = flat(10, 100.);
        b.extend(flat(600, 69.));
        let t = go(BEAR, &b);
        assert!(t.len() == 1 && t[0].legs[0].i == 11 && t[0].exit_i == 11 + 504);
    }
}
