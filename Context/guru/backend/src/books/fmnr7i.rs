//! Lane K5 (29 Dec 2026, R4 #1056): Farley's intraday rules on SPY 1-minute bars (NIFTY futures not run: no roll-aware comparison).
//! - `fmnr7_day_plan` the sample trading plan, Table 4.1 (pdf p.126). `fmnr7_gap_third_bar` pp.155, 196.
//! - `fmnr7_last_hour` pp.201-202. `fmnr7_turnaround_tuesday` p.204. Cards are built in fmnr7.rs's catalogue.
//! Independent reference: authors/code-farley/refi.py.
use crate::books::cbpst::weekday;
use crate::books::fmnr7::BOOK;
use crate::connors::{dm_gt, Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, filled, Bar1};
use crate::intraday_ep::{day_bars, BarN, Fill};

pub const PLAN: &str = "fmnr7_day_plan";
pub const GAP: &str = "fmnr7_gap_third_bar";
pub const HOUR: &str = "fmnr7_last_hour";
pub const TUESDAY: &str = "fmnr7_turnaround_tuesday";

const NOTE_PLAN: &str = "[4 counted unstated choices (#339/#400); UNVERIFIED] Printed (pdf p.126, Table 4.1, a sample personal trading plan): enter on a break of the 2-day high; exit on a touch of the top Bollinger band, a break of the 13-bar average on the 5-minute chart, or a return into the first-hour range; holding period 1-2 hours; no entry from 11:45 to 12:45. Read as: a buy stop above the higher high of the two sessions before; the band is 13 bars of 5 minutes (p.170) and 2 standard deviations (p.51). Choices: (1) all three exits work together, the first one wins, and two hours is the longest hold; (2) no other stop; (3) the band exit counts only while the band, taken from completed bars, is above the entry price; (4) if the first break of the day comes in the lunch window there is no trade that day. The first-hour exit applies only to entries after the first hour and above its high. Left out: the price filter (above $12), the other entries of the table (support and resistance, double bottom, 62 % retracement) and the TICK filter. SPY 1-minute bars; no costs.";
const NOTE_GAP: &str = "[4 counted unstated choices (#339/#400); UNVERIFIED] Printed (pdf pp.155, 196): fade a morning gap after a two-bar thrust well outside short-term Bollinger bands; price often reverses by the third 5-minute bar; use a very quick exit or tight stop. Read as: 13-bar bands of 5-minute closes (p.170) and 2 standard deviations (p.51). Choices: (1) the thrust is the first two bars both closing with the gap, the second beyond the band; (2) the reversal is a third bar closing against the gap, entry at the next open; (3) the stop is the far extreme of the three bars; (4) the target is the prior close (the gap filled), and the trade is closed at the end of the first hour. Not coded: the cross-verification with other central tendency tools. A stop and the target inside one minute count as the stop. SPY 1-minute bars; no costs.";
const NOTE_HOUR: &str = "[2 counted unstated choices (#339/#400); UNVERIFIED] Printed (pdf p.202): \"Odds favor continuation of the intraday trend during the last hour and into the next day's open\". Read as: at 15:00 take the side of the day's move and leave at the next session's open (printed). Choices: (1) the intraday trend is the price at 15:00 against the session open (option trend = 1: against the prior close); (2) the page prints no fill (#1064): entry at the open of the 15:00 minute. No stop is printed or used. Left out: the 2:30 p.m. selling bias (p.201), for which no exit is printed; the TICK and breadth reading; early-close days. SPY 1-minute bars; no costs.";
const NOTE_TUESDAY: &str = "[3 counted unstated choices (#339/#400); UNVERIFIED] Printed (pdf p.204): \"Trends that begin on Friday and persist through Monday frequently reverse during the first hour of this session\" (Tuesday). Read as: Friday and Monday close the same way, so Tuesday takes the other side. Choices: (1) the trend is measured close to close, and it began on Friday when Thursday did not move that way (option begin = 0 drops that test); (2) entry at the Tuesday open; (3) exit at the end of the first hour (10:30). No stop is printed or used. Weeks with a holiday on Thursday, Friday or Monday are skipped. SPY 1-minute bars; no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, dir, rules, notes| StrategyDef { id, name, group: "Day trading", session: 0, dir, status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None };
    vec![
        d(PLAN, "Sample day-trading plan: buy the break of the 2-day high, out at the band, the 13-bar average or in 2 hours", "Long", &[
            "E|\"Enter: break of 2-day high\"; \"No entry from 11:45am EST to 12:45pm EST\" (pdf p.126)",
            "X|\"Touch of top Bollinger Band\", \"Break of 13-Bar MA on 5-minute chart\", \"Return into first hour range\"; \"Holding period: 1-2 hours\" (p.126)"], NOTE_PLAN),
        d(GAP, "Gap fade after a two-bar thrust outside the band, on the third 5-minute bar", "Long/Short", &[
            "E|\"The opening bars must thrust well outside short-term Bollinger Band extremes\"; price \"reverses by the third 5-minute bar\" (pdf p.155)",
            "X|\"a very quick exit or tight stop as price moves into a profit\" (p.155)"], NOTE_GAP),
        d(HOUR, "Last-hour trend continuation: with the day's move at 15:00, out at the next open", "Long/Short", &[
            "E|\"Odds favor continuation of the intraday trend during the last hour and into the next day's open\" (pdf p.202)",
            "X|\"into the next day's open\" (p.202)"], NOTE_HOUR),
        d(TUESDAY, "Turnaround Tuesday: fade a Friday-Monday trend in the first hour", "Long/Short", &[
            "E|\"Trends that begin on Friday and persist through Monday frequently reverse during the first hour of this session\" (pdf p.204)",
            "X|\"during the first hour\" (p.204)"], NOTE_TUESDAY),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        PLAN => Some((PLAN, "Farley sample day plan", "2-day high break, three printed exits")),
        GAP => Some((GAP, "Farley gap third bar", "fade a thrust gap on the third bar")),
        HOUR => Some((HOUR, "Farley last hour", "day's trend into the next open")),
        TUESDAY => Some((TUESDAY, "Farley Turnaround Tuesday", "fade the Friday-Monday trend")),
        _ => None,
    }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    match id {
        PLAN | GAP => Some(vec![]),
        HOUR => Some(vec![ParamDef { key: "trend", label: "Intraday trend at 15:00: 0 = against the session open; 1 = against the prior close", def: 0., min: 0., max: 1., step: 1. }]),
        TUESDAY => Some(vec![ParamDef { key: "begin", label: "1 = the move must begin on Friday (Thursday did not go that way); 0 = Friday and Monday only", def: 1., min: 0., max: 1., step: 1. }]),
        _ => None,
    }
}

fn gt(a: f64, b: f64) -> bool { dm_gt(a, b, b) }
fn side(a: f64, b: f64) -> f64 { if gt(a, b) { 1. } else if gt(b, a) { -1. } else { 0. } }
/// Middle and half-width (2 standard deviations) of the last 13 five-minute closes.
fn band(c: &[f64]) -> Option<(f64, f64)> {
    let w = c.get(c.len().checked_sub(13)?..)?;
    let m = w.iter().sum::<f64>() / 13.;
    Some((m, 2. * (w.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / 13.).sqrt()))
}
fn at(q: &Bar1, px: f64) -> (u16, Fill) { (q.m, if px == q.o { Fill::Open } else { Fill::Touch }) }
fn at_close(q: &Bar1) -> (u16, Fill) { (q.m, Fill::Close) }

struct T<'a> { x: &'a Ctx<'a>, out: Vec<Trade> }
impl T<'_> {
    #[allow(clippy::too_many_arguments)]
    fn push(&mut self, d: f64, i: usize, ep: f64, e: (u16, Fill), xi: usize, xp: f64, xat: (u16, Fill), why: &str, open: bool) {
        self.out.push(filled(&self.x.r[0].ticker, day_trade(d, i, ep, xi, xp, why, "market", open), e, xat));
    }
}

/// The 2-day-high plan and the gap fade: both walk each session's minutes beside the running 5-minute closes.
fn five_minute(x: &Ctx, from: usize, to: usize, plan: bool) -> Vec<Trade> {
    let mut t = T { x, out: vec![] };
    let mut closes: Vec<f64> = vec![];
    let mut before: [Option<(f64, f64)>; 2] = [None, None]; // (high, last close) of the session two back and one back
    for i in from.saturating_sub(3)..=to {
        let Some((_, _, m, b)) = day_bars(x, i, 5) else { before = [before[1], None]; continue };
        if i >= from {
            if plan { day_plan(&mut t, i, &m, &b, &closes, before) } else { gap_fade(&mut t, i, &m, &b, &closes, before[1]) }
        }
        closes.extend(b.iter().map(|z| z.c));
        if closes.len() > 400 { closes.drain(..closes.len() - 100); }
        before = [before[1], Some((m.iter().fold(f64::MIN, |a, q| a.max(q.h)), m[m.len() - 1].c))];
    }
    t.out
}

fn day_plan(t: &mut T, i: usize, m: &[Bar1], b: &[BarN], past: &[f64], before: [Option<(f64, f64)>; 2]) {
    let [Some((h0, _)), Some((h1, _))] = before else { return };
    let level = h0.max(h1);
    let first_hour = m.iter().filter(|q| q.m < 630).fold(f64::MIN, |a, q| a.max(q.h));
    let mut c = past[past.len().saturating_sub(13)..].to_vec();
    let mut pos: Option<(f64, u16, (u16, Fill))> = None; // entry price, entry minute, how it filled
    for z in b {
        let upper = band(&c).map(|(mid, w)| mid + w);
        for q in &m[z.a..z.b] {
            match pos {
                None => {
                    if !gt(q.h, level) { continue; }
                    if (705..765).contains(&q.m) { return; } // the day's break is spent in the lunch window
                    let ep = q.o.max(level);
                    pos = Some((ep, q.m, at(q, ep)));
                }
                Some((ep, em, e)) => {
                    if q.m >= em + 120 { return t.push(1., i, ep, e, i, q.o, at(q, q.o), "two hours", false); }
                    if let Some(u) = upper.filter(|&u| gt(u, ep) && q.h >= u) {
                        let px = q.o.max(u);
                        return t.push(1., i, ep, e, i, px, at(q, px), "top Bollinger band", false);
                    }
                }
            }
        }
        c.push(z.c);
        if let Some((ep, em, e)) = pos {
            let q = &m[z.b - 1];
            if band(&c).is_some_and(|(mid, _)| gt(mid, z.c)) { return t.push(1., i, ep, e, i, z.c, at_close(q), "below the 13-bar average", false); }
            if em >= 630 && gt(ep, first_hour) && gt(first_hour, z.c) { return t.push(1., i, ep, e, i, z.c, at_close(q), "back in the first-hour range", false); }
        }
    }
    if let Some((ep, _, e)) = pos { let q = &m[m.len() - 1]; t.push(1., i, ep, e, i, q.c, at_close(q), "end of day", false); }
}

fn gap_fade(t: &mut T, i: usize, m: &[Bar1], b: &[BarN], past: &[f64], prev: Option<(f64, f64)>) {
    let Some((_, pc)) = prev else { return };
    // the first three 5-minute bars must be there, from the open
    if b.len() < 4 || b[0].s != 570 || b[1].s != 575 || b[2].s != 580 { return; }
    let g = side(b[0].o, pc);
    if g == 0. || side(b[0].c, b[0].o) != g || side(b[1].c, b[1].o) != g || side(b[2].c, b[2].o) != -g { return; }
    let mut c = past[past.len().saturating_sub(11)..].to_vec();
    c.extend([b[0].c, b[1].c]);
    let Some((mid, w)) = band(&c) else { return };
    if side(b[1].c, mid + g * w) != g { return; }
    let q0 = &m[b[3].a];
    let ep = q0.o;
    let stop = if g > 0. { b[..3].iter().fold(f64::MIN, |a, z| a.max(z.h)) } else { b[..3].iter().fold(f64::MAX, |a, z| a.min(z.l)) };
    // no trade when the entry is already past the stop or the gap is already filled
    if side(stop, ep) != g || side(ep, pc) != g { return; }
    let e = (q0.m, Fill::Open);
    for q in &m[b[3].a..] {
        if q.m >= 630 { return t.push(-g, i, ep, e, i, q.o, at(q, q.o), "end of the first hour", false); }
        if g * ((if g > 0. { q.h } else { q.l }) - stop) >= 0. {
            let px = if g > 0. { q.o.max(stop) } else { q.o.min(stop) };
            return t.push(-g, i, ep, e, i, px, at(q, px), "stop", false);
        }
        if g * ((if g > 0. { q.l } else { q.h }) - pc) <= 0. {
            let px = if g > 0. { q.o.min(pc) } else { q.o.max(pc) };
            return t.push(-g, i, ep, e, i, px, at(q, px), "gap filled", false);
        }
    }
    let q = &m[m.len() - 1];
    t.push(-g, i, ep, e, i, q.c, at_close(q), "end of day", false);
}

fn last_hour(x: &Ctx, from: usize, to: usize, prior: bool) -> Vec<Trade> {
    let mut t = T { x, out: vec![] };
    for i in from..=to {
        let Some((_, _, m, _)) = day_bars(x, i, 5) else { continue };
        let Some(k) = m.iter().position(|q| q.m >= 900).filter(|&k| k > 0) else { continue };
        let reference = if prior {
            let Some((_, _, p, _)) = i.checked_sub(1).and_then(|j| day_bars(x, j, 5)) else { continue };
            p[p.len() - 1].c
        } else { m[0].o };
        let d = side(m[k - 1].c, reference);
        if d == 0. { continue; }
        let q = &m[k];
        let e = (q.m, Fill::Open);
        if i == to { let z = &m[m.len() - 1]; t.push(d, i, q.o, e, i, z.c, at_close(z), "open", true); continue; }
        let Some((_, _, n, _)) = day_bars(x, i + 1, 5) else { continue };
        t.push(d, i, q.o, e, i + 1, n[0].o, (n[0].m, Fill::Open), "next open", false);
    }
    t.out
}

fn tuesday(x: &Ctx, from: usize, to: usize, begin: bool) -> Vec<Trade> {
    let mut t = T { x, out: vec![] };
    for i in from.max(4)..=to {
        if [i, i - 1, i - 2].map(|k| weekday(&x.r[k].date)) != [2, 1, 5] || weekday(&x.r[i - 3].date) != 4 { continue; }
        let d = side(x.c[i - 2], x.c[i - 3]);
        if d == 0. || side(x.c[i - 1], x.c[i - 2]) != d || (begin && side(x.c[i - 3], x.c[i - 4]) == d) { continue; }
        let Some((_, _, m, _)) = day_bars(x, i, 5) else { continue };
        let Some(z) = m.iter().rev().find(|q| q.m < 630) else { continue };
        t.push(-d, i, m[0].o, (m[0].m, Fill::Open), i, z.c, at_close(z), "end of the first hour", false);
    }
    t.out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if params(id).is_none() || from > to || to >= x.r.len() { return None; }
    let on = |k: &str, d: f64| p.get(k).copied().unwrap_or(d) >= 0.5;
    Some(match id {
        PLAN => five_minute(x, from, to, true),
        GAP => five_minute(x, from, to, false),
        HOUR => last_hour(x, from, to, on("trend", 0.)),
        _ => tuesday(x, from, to, on("begin", 1.)),
    })
}
