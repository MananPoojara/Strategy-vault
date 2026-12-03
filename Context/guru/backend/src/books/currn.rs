//! Chris Curran, "Trading the Curran 3-Line Break Method" (TradingMarkets course module; research share Trading Knowledge II/@TradingMarkets.com &
//! TradersLibrary.com/Chris Curran - Trading The Curran 3-Line Break Method A Professional Strategy For Daytrading The Eminis/Curran/text/maindoc.htm): the one-minute E-mini
//! day system, "Always In" management (strategy #1). Book id `currn`. Lane K1 (Q565, other-document row 91). Independent reference authors/conv-1123/K1/q565/currn_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, session_open, Bar1};

pub const BOOK: &str = "currn";
const ID: &str = "currn_3lb_alwaysin";

const NOTE: &str = "[Declared adaptation (R4 #340, #380) + 3 card-specific unstated choices] The module trades the E-mini S&P 500 on one-minute 3-Line Break charts, a 'pure daytrading strategy'. Entry rules summary: for longs, 'Count back 3 lines ... Identify the Break Price at the high of the 3rd line. Watch as the ES reverses and closes above the Break Price and place a limit order for a long entry at 0.25 above the Break Price' (shorts mirrored, 0.25 below). 'Place your initial stop either at the new Break Price or at 2 points below the entry whichever is less'; the trailing stop 'uses the same logic' with each new line; 'the price has to CLOSE above or below the Break Price for a new trade to be entered, or a stop to be taken'. Strategy #1 'Always In' reverses on each new break. Adaptation: E-mini minutes are not held, so it runs on the NSE index one-minute series, with the point values (0.25 and 2) scaled by the day's first price / 1,000 (the E-mini level of the module's examples, about 975-1,010). Choices: (1) the lines are built from one-minute closes and run continuously over earlier days; (2) the entry limit rests from the next minute until it fills, the opposite break, or the day's end (a marketable limit fills at the open); (3) the 2-point trail is measured from the best close since entry, the stop is the nearer of that and the Break Price and is never loosened. A close through the stop exits at the next minute's open; after a stop the card waits for the next break. All positions close at the last minute's close. Strategies #2-#4 (Fibonacci line scale-outs, TRIN filter, retracements) are not coded.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Curran 3-Line Break day system (one-minute): limit entry just beyond a broken Break Price, stop at the new Break Price or 2 points, always in until the close", group: "Curran · 3-Line Break Method (TradingMarkets)", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"First of all, I trade on the 1-minute time frame.\" A new opposite line is drawn only when the close breaks \"the prior 3 high lines or above the previous 3 low lines\".",
            "E|\"Watch as the ES reverses and closes above the Break Price and place a limit order for a long entry at 0.25 above the Break Price.\" Shorts: closes below, limit 0.25 below.",
            "X|\"Place your initial stop either at the new Break Price or at 2 points below the entry whichever is less.\" \"the price has to CLOSE above or below the Break Price for a new trade to be entered, or a stop to be taken.\" Day trading: flat at the close."],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("currn_3lb", "Curran 3-Line Break day system", "line-break reversal with a limit entry")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("lines", "Lines counted back for the Break Price (printed 3)", 3., 2., 6., 1.), p("off", "Entry limit beyond the Break Price, E-mini points (printed 0.25)", 0.25, 0., 2., 0.25), p("stop", "Maximum stop distance, E-mini points (printed 2)", 2., 0.5, 10., 0.5), p("ref", "E-mini level the point values are scaled from", 1000., 800., 1500., 10.)])
}

/// A 3-line-break chart: only the last `n` lines (low, high) matter.
struct Chart { n: usize, base: Option<f64>, lines: Vec<(f64, f64)>, up: bool }
impl Chart {
    fn top(&self) -> f64 { self.lines.iter().map(|l| l.1).fold(f64::MIN, f64::max) }
    fn bot(&self) -> f64 { self.lines.iter().map(|l| l.0).fold(f64::MAX, f64::min) }
    fn push(&mut self, l: (f64, f64), up: bool) { self.lines.push(l); if self.lines.len() > self.n { self.lines.remove(0); } self.up = up; }
    /// Adds a close; returns (direction, broken Break Price) when it draws a reversal line.
    fn add(&mut self, c: f64) -> Option<(f64, f64)> {
        let Some(&(lo, hi)) = self.lines.last() else {
            match self.base { None => self.base = Some(c), Some(b) if c != b => self.push((b.min(c), b.max(c)), c > b), _ => {} }
            return None;
        };
        let (top, bot) = (self.top(), self.bot());
        if self.up {
            if c > hi { self.push((hi, c), true); None } else if c < bot { self.push((c, lo), false); Some((-1.0, bot)) } else { None }
        } else if c < lo { self.push((c, lo), false); None } else if c > top { self.push((hi, c), true); Some((1.0, top)) } else { None }
    }
}

#[derive(Clone, Copy)]
struct Pos { d: f64, px: f64, em: u16, best: f64, stop: f64 }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (n, off, width, reference) = (g("lines", 3.).round().max(1.0) as usize, g("off", 0.25), g("stop", 2.), g("ref", 1000.));
    let Some(mm) = x.minutes else { return Some(vec![]) };
    let mut chart = Chart { n, base: None, lines: Vec::new(), up: true };
    let mut out = Vec::new();
    for i in 0..=to {
        let (date, ticker) = (&x.r[i].date, &x.r[i].ticker);
        let Some(min) = mm.day(date) else { continue };
        let open = session_open(ticker, date);
        let day: Vec<Bar1> = min.iter().filter(|b| b.m >= open).copied().collect();
        if day.is_empty() { continue; }
        let trade = i >= from;
        let s = day[0].o / reference;
        let mut pos: Option<Pos> = None;
        let mut pending: Option<(f64, f64)> = None; // (direction, limit)
        let mut leave = false; // a close went through the stop
        let mut close = |t: Pos, xp: f64, why: &str, xm: u16, at_close: bool| {
            let tr = day_trade(t.d, i, t.px, i, xp, why, "limit", false);
            crate::intraday::note_fill(&x.r[0].ticker, &tr, (t.em, xm, at_close));
            out.push(tr);
        };
        for (j, m) in day.iter().enumerate() {
            let last = j + 1 == day.len();
            if leave { if let Some(t) = pos.take() { close(t, m.o, "stop (close through it)", m.m, false); } leave = false; }
            if trade && !last && pos.is_none() {
                if let Some((d, lim)) = pending {
                    let fill = if d > 0.0 { (m.l <= lim).then(|| m.o.min(lim)) } else { (m.h >= lim).then(|| m.o.max(lim)) };
                    if let Some(px) = fill {
                        let brk = if d > 0.0 { chart.bot() } else { chart.top() };
                        let cap = px - d * width * s;
                        pos = Some(Pos { d, px, em: m.m, best: px, stop: if d > 0.0 { brk.max(cap) } else { brk.min(cap) } });
                        pending = None;
                    }
                }
            }
            if let Some(t) = pos { if (m.c - t.stop) * t.d < 0.0 { leave = true; } }
            let event = chart.add(m.c);
            if let Some(t) = pos.as_mut() {
                if !leave {
                    t.best = if t.d > 0.0 { t.best.max(m.c) } else { t.best.min(m.c) };
                    let cap = t.best - t.d * width * s;
                    t.stop = if t.d > 0.0 { t.stop.max(chart.bot()).max(cap) } else { t.stop.min(chart.top()).min(cap) };
                }
            }
            if let Some((d, brk)) = event { pending = Some((d, brk + d * off * s)); }
            if last { if let Some(t) = pos.take() { close(t, m.c, "closed at the end of the day", m.m, true); } }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn currn_without_minutes_is_empty() {
        let r = super::super::sctraub::tests::bars(300);
        let x = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
    }
    #[test]
    fn currn_reversal_needs_a_close_beyond_three_lines() {
        let mut c = Chart { n: 3, base: None, lines: Vec::new(), up: true };
        for v in [10.0, 11.0, 12.0, 13.0, 14.0] { assert!(c.add(v).is_none()); }
        assert!(c.add(11.0).is_none()); // equal to the low of the 3rd line back: no new line
        assert_eq!(c.add(10.5), Some((-1.0, 11.0)));
    }
}
