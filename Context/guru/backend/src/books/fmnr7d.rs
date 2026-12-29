//! Lane K5 (29 Dec 2026, R4 #1056): six more Farley setups on daily bars.
//! `fmnr7_38_62_dip` pdf pp.228-229, `fmnr7_first_pullback` pp.234-236 and 354, `fmnr7_breakdown_spike` pp.281-284,
//! `fmnr7_pullback_spike` pp.284-286, `fmnr7_swing_watch` p.316, `fmnr7_six_out` pp.329-330.
//! Independent reference: authors/code-farley/refd.py.
use crate::books::fmnr7::BOOK;
use crate::connors::{dm_gt, Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;

pub const DIP: &str = "fmnr7_38_62_dip";
pub const PULL: &str = "fmnr7_first_pullback";
pub const DOWN: &str = "fmnr7_breakdown_spike";
pub const SPIKE: &str = "fmnr7_pullback_spike";
pub const WATCH: &str = "fmnr7_swing_watch";
pub const SIX: &str = "fmnr7_six_out";
/// The page's 1/8 point as a share of the price: 1/8 on a 50 dollar stock (#380/#457).
const SIX_UNDER: f64 = 0.0025;

const NOTE_DIP: &str = "[4 counted unstated choices (#339/#400); UNVERIFIED] Printed (pdf pp.228-229): the 62% retracement of the last rally leg lines up with the 38% retracement of the whole rally; buy there, stop just under, exit as price nears the smaller leg's 38% retracement. Choices: (1) swing points are highs and lows with 5 bars on each side, and the rally starts at the lowest low of the 250 bars before its high; (2) the two levels agree when the leg starts within 3% of the rally's size from the rally's 62% retracement; (3) a resting buy limit at the rally's 38% retracement (the book's blind entry); (4) stop 1.25% under that level (the example: 19 3/4 under 20). The exit at the leg's 38% retracement is read from the text's smaller 38%. Left out: the other cross-checks (prior highs, averages, candles). Long only; a stop and target on one bar count as the stop; no costs.";
const NOTE_PULL: &str = "[4 counted unstated choices (#339/#400); UNVERIFIED] Printed (pdf pp.234-235, 354): buy the first pullback after a breakout to an intermediate high, where support gathers at the breakout level. Choices: (1) the breakout is a high above the highest high of the 126 bars before; (2) once a bar has stayed wholly above that level, a resting buy limit waits at it (first return only; a newer breakout replaces the level, which otherwise waits without time limit); (3) target: the high of the run before the pullback; (4) give up after a day that closes below the level, at the next open. Left out: the thrust away from prior resistance on good participation (p.234), the Fibonacci and volume cross-checks, the intraday version. Long only; no costs.";
const NOTE_DOWN: &str = "[4 counted unstated choices (#339/#400); UNVERIFIED] Printed (pdf pp.281-283): support that lasted months breaks on volume of at least 3 times the 50-day average; sell short the pullback to the broken level, stop at the top of the hidden gap, take profit at a test of a prior low. Choices: (1) support is the lowest low of the 126 bars before, set at least 42 bars earlier; (2) a resting sell limit at that level, placed once a bar has stayed wholly below it (it waits without time limit; a newer breakdown replaces it); (3) stop at the high of the breakdown bar (standing in for the hidden gap); (4) cover at the lowest low made between the breakdown and the entry. Left out, both printed: the exit on an expansion bar (p.284) and the second volume form, 2 times the average for two days in a row (p.281). Short only; a stop and target on one bar count as the stop; no costs.";
const NOTE_SPIKE: &str = "[4 counted unstated choices (#339/#400); UNVERIFIED] Printed (pdf pp.281, 284-285): a wide bar gaps above a long stable base on at least 3 times the 50-day average volume and closes above its middle; the next bar does not exceed its high; price pulls back to the 62% retracement of the rally; buy as it jumps back above, stop under the low, exit into the spike high. Choices: (1) the base is the 63 bars before the spike; (2) stable: its range is at most 25% of its low; (3) the pullback and the recovery must both come within 20 bars of the spike; (4) a wide bar has a range above the average of the 20 before. The page gives this first, high-risk entry the exit at a test of the gap from below, which is not coded; the exit used here, a test of the spike high, is the one it pairs with the later, lower-risk entry. Left out: the pullback that keeps some volatility while volume declines (p.285). Long only; no costs.";
const NOTE_SWING: &str = "[3 counted unstated choices (#339/#400); UNVERIFIED] Printed (pdf p.316): a failed double top across 5 to 10 sessions, a pullback of no more than 62%, a breakout to new highs; target: the distance from the base low to the resistance. The book uses 60-minute charts; this card uses daily bars. Choices: (1) the two tops are highs with 2 bars on each side, within 1% of each other, and the base low is the lowest low of the 20 bars before the first; (2) entry: a resting buy stop at the higher top; (3) stop under the pullback's low. A pullback past 62% cancels the setup. A low under the stop on the entry bar counts as stopped, even if it may have come before the buy stop filled. Long only; no costs.";
const NOTE_SIX: &str = "[4 counted unstated choices (#339/#400); UNVERIFIED] Printed (pdf p.330): count from the first bar below the thrust's extension; the next leg should begin by the sixth bar; buy with a limit deep in the small pattern on bar 4 or 5; sell 1/8 under the high. The book uses 5-minute charts; this card uses daily bars. Choices: (1) the thrust is a new 20-bar high on a range at least 1.5 times the average of the 20 before; (2) the limit is at a quarter of the pattern's height above its low; (3) stop under the pattern's low, and leave at the next open after the sixth bar unless that bar tops the bar before; (4) target under the extension high: the page's 1/16 or 1/8 point is taken as 0.25% of that high (1/8 point on a 50 dollar stock), so it scales with the price. Long only; no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, group, dir, volume, rules, notes| StrategyDef { id, name, group, session: 0, dir, status: Status::Live,
        needs_volume: volume, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None };
    vec![
        d(DIP, "38-62 dip: buy where a short leg's 62% meets the whole rally's 38%", "Pullbacks", "Long", false, &[
            "E|\"Look for the 62% retracement of a shorter trend to align with the 38% pullback of a longer one\" (pdf p.228)",
            "X|\"The bounce faces resistance as it approaches the smaller 38% retracement\"; stop loss just under the entry (p.228)"], NOTE_DIP),
        d(PULL, "First pullback after a breakout: buy the first return to the breakout level", "Pullbacks", "Long", false, &[
            "E|\"The first countertrend after a breakout to an intermediate high offers a low-risk entry\"; \"support at the breakout level\" (pdf pp.234-235)",
            "X|The first pullback \"has greater odds of moving quickly to new highs\" (p.235)"], NOTE_PULL),
        d(DOWN, "Breakdown spike: short the pullback to support broken on three times the usual volume", "Breakouts", "Short", true, &[
            "F|\"volume equals or exceeds three times the 50-day VMA\" (pdf p.281)",
            "E|\"Price pulls back to the broken horizontal support\" (p.283)",
            "X|Stop at the top of the hidden gap; \"Consider exit as price approaches each test of a prior low or prints an expansion bar\" (pp.283-284; the expansion-bar exit is not coded)"], NOTE_DOWN),
        d(SPIKE, "Pullback spike: after a volume gap out of a long base, buy the recovery of the 62% retracement", "Pullbacks", "Long", true, &[
            "F|A wide bar \"gaps above the base on very high volume\", \"closes above the midpoint\", \"The next bar does not exceed the high\" (pdf p.285)",
            "E|\"Enter a high-risk position as price jumps back above the 62% retracement\" (p.285)",
            "X|\"Place a stop loss under the low\"; exit into \"a test of the spike high\" (p.285)"], NOTE_SPIKE),
        d(WATCH, "Swing watch: breakout over a failed double top after a shallow pullback", "Breakouts", "Long", false, &[
            "E|A failed double top across 5-10 sessions, a pullback \"no further than 62%\", a breakout to new highs (pdf p.316)",
            "X|\"The vertical distance from the base low to high resistance measures a price target\" (p.316)"], NOTE_SWING),
        d(SIX, "6-out first pullback: limit buy on the fourth or fifth bar after a thrust", "Pullbacks", "Long", false, &[
            "E|\"execute on the fourth or fifth bar with a limit order deep within the small pattern\" (pdf p.330)",
            "X|\"The next leg should begin no later than the sixth\" bar; sell \"1/16 or 1/8 below the double top\" (p.330)"], NOTE_SIX),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        DIP => Some((DIP, "Farley 38-62 dip", "two retracement levels that agree")),
        PULL => Some((PULL, "Farley first pullback", "first return to a breakout level")),
        DOWN => Some((DOWN, "Farley breakdown spike", "short the pullback to volume-broken support")),
        SPIKE => Some((SPIKE, "Farley pullback spike", "62% recovery after a volume gap")),
        WATCH => Some((WATCH, "Farley swing watch", "breakout over a failed double top")),
        SIX => Some((SIX, "Farley 6-out", "first pullback by the bar count")),
        _ => None,
    }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> { family_of(id).map(|_| vec![]) }

fn gt(a: f64, b: f64) -> bool { dm_gt(a, b, a.abs().max(b.abs())) }
fn ge(a: f64, b: f64) -> bool { !gt(b, a) }
fn top(v: &[f64]) -> f64 { v.iter().fold(f64::MIN, |a, &b| a.max(b)) }
fn bottom(v: &[f64]) -> f64 { v.iter().fold(f64::MAX, |a, &b| a.min(b)) }
/// Bar q is a swing high (`up`) or low with `n` bars on each side.
fn pivot(v: &[f64], q: usize, n: usize, up: bool) -> bool {
    q >= n && q + n < v.len() && (q - n..=q + n).all(|k| k == q || if up { gt(v[q], v[k]) } else { gt(v[k], v[q]) })
}

#[derive(Clone, Copy)]
struct Pos { e: usize, ep: f64, stop: f64, target: f64 }
/// Stop first, then target. On the entry bar only the stop is looked at; a buy already below it leaves at the entry price (#1143).
fn exit_on(x: &Ctx, i: usize, d: f64, q: Pos) -> Option<(f64, &'static str)> {
    let (adverse, good) = if d > 0. { (x.l[i], x.h[i]) } else { (x.h[i], x.l[i]) };
    let worse = |a: f64, b: f64| if d > 0. { a.min(b) } else { a.max(b) };
    let better = |a: f64, b: f64| if d > 0. { a.max(b) } else { a.min(b) };
    if ge(d * q.stop, d * adverse) { return Some((worse(if i == q.e { q.ep } else { x.o[i] }, q.stop), "stop")); }
    if i > q.e && ge(d * good, d * q.target) { return Some((better(x.o[i], q.target), "target")); }
    None
}

fn dip(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let mut out = vec![];
    let mut pos: Option<Pos> = None;
    let mut order: Option<(f64, f64, f64)> = None; // limit, the rally high, target
    for i in 0..=to {
        if let Some(q) = pos {
            if let Some((px, why)) = exit_on(x, i, 1., q) { out.push(day_trade(1., q.e, q.ep, i, px, why, "limit", false)); pos = None; }
        }
        if let Some((level, high, target)) = order {
            if pos.is_none() && i >= from && ge(level, x.l[i]) {
                order = None;
                let q = Pos { e: i, ep: x.o[i].min(level), stop: level * 0.9875, target };
                match exit_on(x, i, 1., q) { Some((px, why)) => out.push(day_trade(1., i, q.ep, i, px, why, "limit", false)), None => pos = Some(q) }
            } else if gt(x.h[i], high) || ge(level, x.l[i]) { order = None; }
        }
        if i < 255 { continue; }
        let h = i - 5;
        if !pivot(&x.h[..=i], h, 5, true) { continue; }
        let high = x.h[h];
        let start = h.saturating_sub(250);
        let low = bottom(&x.l[start..h]);
        let Some(a) = (start..h).rev().find(|&k| x.l[k] == low) else { continue };
        let Some(b) = (a + 1..h.saturating_sub(5)).rev().find(|&k| pivot(&x.l[..h], k, 5, false)) else { continue };
        let span = high - low;
        if !ge(0.03 * span, (x.l[b] - (high - 0.62 * span)).abs()) { continue; }
        let (level, target) = (high - 0.38 * span, high - 0.38 * (high - x.l[b]));
        // not already back at the level, or above the high, while the swing high was being confirmed
        if ge(level, bottom(&x.l[h + 1..=i])) || !gt(target, level) { continue; }
        order = Some((level, high, target));
    }
    if let Some(q) = pos { out.push(day_trade(1., q.e, q.ep, to, x.c[to], "open", "limit", true)); }
    out
}

fn first_pullback(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let mut out = vec![];
    let mut pos: Option<Pos> = None; // stop holds the breakout level
    let mut wait: Option<(f64, f64, bool)> = None; // level, run high, a bar has stayed above
    let mut leave = false;
    for i in 126..=to {
        if let Some(q) = pos {
            if leave { out.push(day_trade(1., q.e, q.ep, i, x.o[i], "close below the breakout level", "limit", false)); pos = None; }
            else if ge(x.h[i], q.target) { out.push(day_trade(1., q.e, q.ep, i, x.o[i].max(q.target), "run high", "limit", false)); pos = None; }
            leave = pos.is_some() && gt(q.stop, x.c[i]);
        }
        if let Some((level, run, armed)) = wait {
            if armed && ge(level, x.l[i]) {
                wait = None;
                if pos.is_none() && i >= from {
                    let ep = x.o[i].min(level);
                    pos = Some(Pos { e: i, ep, stop: level, target: run });
                    leave = gt(level, x.c[i]);
                }
            } else { wait = Some((level, run.max(x.h[i]), armed || gt(x.l[i], level))); }
        }
        // a newer breakout replaces a level still waiting
        let level = top(&x.h[i - 126..i]);
        if pos.is_none() && gt(x.h[i], level) && !gt(x.h[i - 1], top(&x.h[i.saturating_sub(127)..i - 1])) { wait = Some((level, x.h[i], gt(x.l[i], level))); }
    }
    if let Some(q) = pos { out.push(day_trade(1., q.e, q.ep, to, x.c[to], "open", "limit", true)); }
    out
}

/// Volume of bar i against the average of the 50 bars before it.
fn spike_volume(x: &Ctx, i: usize) -> bool {
    let v = |k: usize| x.r[k].volume.unwrap_or(0.);
    let avg = (i - 50..i).map(v).sum::<f64>() / 50.;
    avg > 0. && v(i) >= 3. * avg
}

fn breakdown(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let mut out = vec![];
    let mut pos: Option<Pos> = None;
    let mut wait: Option<(f64, f64, f64, bool)> = None; // level, stop, lowest low since, a bar has stayed below
    for i in 126..=to {
        if let Some(q) = pos {
            if let Some((px, why)) = exit_on(x, i, -1., q) { out.push(day_trade(-1., q.e, q.ep, i, px, why, "limit", false)); pos = None; }
        }
        if let Some((level, stop, low, armed)) = wait {
            if armed && ge(x.h[i], level) {
                wait = None;
                if pos.is_none() && i >= from {
                    let q = Pos { e: i, ep: x.o[i].max(level), stop, target: low };
                    if gt(stop, q.ep) {
                        match exit_on(x, i, -1., q) { Some((px, why)) => out.push(day_trade(-1., i, q.ep, i, px, why, "limit", false)), None => pos = Some(q) }
                    }
                }
            } else { wait = Some((level, stop, low.min(x.l[i]), armed || gt(level, x.h[i]))); }
        }
        let level = bottom(&x.l[i - 126..i]);
        let old = bottom(&x.l[i - 126..i - 41]) == level; // set at least 42 bars ago
        if old && gt(level, x.c[i]) && ge(x.c[i - 1], level) && spike_volume(x, i) && gt(x.h[i], level) { wait = Some((level, x.h[i], x.l[i], false)); }
    }
    if let Some(q) = pos { out.push(day_trade(-1., q.e, q.ep, to, x.c[to], "open", "limit", true)); }
    out
}

fn pullback_spike(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let mut out = vec![];
    let mut pos: Option<Pos> = None;
    let mut wait: Option<(usize, f64, f64, Option<f64>)> = None; // spike bar, base low, spike high, pullback low once under the 62% level
    for i in 64..=to {
        if let Some(q) = pos {
            if let Some((px, why)) = exit_on(x, i, 1., q) { out.push(day_trade(1., q.e, q.ep, i, px, why, "limit", false)); pos = None; }
        }
        if let Some((s, base, high, under)) = wait {
            let level = high - 0.62 * (high - base);
            match under {
                _ if i == s + 1 && gt(x.h[i], high) => wait = None,
                Some(_) if i > s + 20 => wait = None,
                Some(low) if ge(x.h[i], level) => {
                    wait = None;
                    let q = Pos { e: i, ep: x.o[i].max(level), stop: low, target: high };
                    if pos.is_none() && i >= from && gt(q.ep, low) {
                        match exit_on(x, i, 1., q) { Some((px, why)) => out.push(day_trade(1., i, q.ep, i, px, why, "limit", false)), None => pos = Some(q) }
                    }
                }
                Some(low) => wait = Some((s, base, high, Some(low.min(x.l[i])))),
                None if gt(level, x.l[i]) && i > s + 1 && i <= s + 20 => wait = Some((s, base, high, Some(x.l[i]))),
                None if i >= s + 20 => wait = None,
                None => {}
            }
        }
        if i >= to || i < 63 { continue; }
        let (lo, hi) = (bottom(&x.l[i - 63..i]), top(&x.h[i - 63..i]));
        let wide = x.h[i] - x.l[i] > (i - 20..i).map(|k| x.h[k] - x.l[k]).sum::<f64>() / 20.;
        if gt(x.l[i], hi) && ge(0.25 * lo, hi - lo) && wide && gt(x.c[i], (x.h[i] + x.l[i]) / 2.) && spike_volume(x, i) { wait = Some((i, lo, x.h[i], None)); }
    }
    if let Some(q) = pos { out.push(day_trade(1., q.e, q.ep, to, x.c[to], "open", "limit", true)); }
    out
}

fn swing_watch(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let mut out = vec![];
    let mut pos: Option<Pos> = None;
    let mut wait: Option<(f64, f64, f64)> = None; // resistance, base low, pullback low
    for i in 30..=to {
        if let Some(q) = pos {
            if let Some((px, why)) = exit_on(x, i, 1., q) { out.push(day_trade(1., q.e, q.ep, i, px, why, "limit", false)); pos = None; }
        }
        if let Some((r, base, low)) = wait {
            if ge(x.h[i], r) {
                wait = None;
                let q = Pos { e: i, ep: x.o[i].max(r), stop: low, target: r + (r - base) };
                if pos.is_none() && i >= from && gt(q.ep, low) && gt(q.target, q.ep) {
                    match exit_on(x, i, 1., q) { Some((px, why)) => out.push(day_trade(1., i, q.ep, i, px, why, "limit", false)), None => pos = Some(q) }
                }
            } else if gt(r - 0.62 * (r - base), x.l[i]) { wait = None; }
            else { wait = Some((r, base, low.min(x.l[i]))); }
        }
        // the second top is confirmed two bars later
        let b = i - 2;
        if !pivot(&x.h[..=i], b, 2, true) { continue; }
        let Some(a) = (b - 10..=b - 5).rev().find(|&a| pivot(&x.h[..=i], a, 2, true) && ge(0.01 * x.h[a], (x.h[a] - x.h[b]).abs())) else { continue };
        if a < 20 { continue; }
        let r = x.h[a].max(x.h[b]);
        let base = bottom(&x.l[a - 20..a]);
        let low = bottom(&x.l[b + 1..=i]);
        if gt(top(&x.h[a + 1..=i]), r) || !gt(r, base) || gt(r - 0.62 * (r - base), low) { continue; }
        wait = Some((r, base, low));
    }
    if let Some(q) = pos { out.push(day_trade(1., q.e, q.ep, to, x.c[to], "open", "limit", true)); }
    out
}

fn six_out(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let mut out = vec![];
    let mut pos: Option<(Pos, usize)> = None; // with the pattern's first bar
    let mut wait: Option<(f64, Option<(usize, f64)>)> = None; // extension high; (first pullback bar, pattern low)
    let mut leave = false;
    for i in 20..=to {
        let sixth = |first: usize| i >= first + 5;
        if let Some((q, first)) = pos {
            if leave { out.push(day_trade(1., q.e, q.ep, i, x.o[i], "no new leg by bar 6", "limit", false)); pos = None; leave = false; }
            else if let Some((px, why)) = exit_on(x, i, 1., q) { out.push(day_trade(1., q.e, q.ep, i, px, why, "limit", false)); pos = None; }
            else { leave = i == first + 5 && !gt(x.h[i], x.h[i - 1]); }
        }
        match wait {
            Some((high, None)) if gt(x.h[i], high) => wait = Some((x.h[i], None)),
            Some((high, None)) if gt(high, x.h[i]) => wait = Some((high, Some((i, x.l[i])))),
            Some((high, Some((first, low)))) => {
                let bar = i - first + 1;
                let limit = low + 0.25 * (high - low);
                if (bar == 4 || bar == 5) && ge(limit, x.l[i]) {
                    wait = None;
                    let q = Pos { e: i, ep: x.o[i].min(limit), stop: low, target: high * (1. - SIX_UNDER) };
                    if pos.is_none() && i >= from && gt(q.ep, low) && gt(q.target, q.ep) {
                        match exit_on(x, i, 1., q) { Some((px, why)) => out.push(day_trade(1., i, q.ep, i, px, why, "limit", false)), None => pos = Some((q, first)) }
                    }
                } else if gt(x.h[i], high) || sixth(first) { wait = None; }
                else { wait = Some((high, Some((first, low.min(x.l[i]))))); }
            }
            _ => {}
        }
        if wait.is_none() && pos.is_none() {
            let range = |k: usize| x.h[k] - x.l[k];
            if i >= 21 && gt(x.h[i], top(&x.h[i - 20..i])) && ge(range(i), 1.5 * (i - 20..i).map(range).sum::<f64>() / 20.) { wait = Some((x.h[i], None)); }
        }
    }
    if let Some((q, _)) = pos { out.push(day_trade(1., q.e, q.ep, to, x.c[to], "open", "limit", true)); }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    params(id)?;
    if from > to || to >= x.r.len() { return None; }
    Some(match id {
        DIP => dip(x, from, to),
        PULL => first_pullback(x, from, to),
        DOWN => breakdown(x, from, to),
        SPIKE => pullback_spike(x, from, to),
        WATCH => swing_watch(x, from, to),
        _ => six_out(x, from, to),
    })
}
