//! Lane K6 (28 Dec 2026, R4 #1021): ten more Brooks day trades from "Trading Price Action Trends" (D016319, book id `brooks`) and
//! "Trading Price Action Reversals" (D033596, book id `brooksh2`). SPY only: the printed distances are read as SPY cents.
//! 5-minute bars 09:30-16:00 from the minute file. Entry minute: only the protective stop can fill; target from the next minute;
//! out at the session's last close; one position per rule at a time.
//! Independent references: authors/conv-1123/k6-brooks2/ref.py and ref2.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, Bar1};

pub const IDS: &[&str] = &["brooks_first_bear_bar", "brooks_exhaustion", "brooks_large_bear_bar", "brooks_breakout_mode", "brooks_small_pullback",
    "brooks_trending_range", "brooks_late_breakout", "brooks_failed_swing", "brooks_breakout_test", "brooks_ema90_1m"];

const NOTE: &str = "Brooks gives price-action guidance and prints no results for this setup; nothing here is a reported figure. The tests of trend, bar size and the other choices are ours and are listed above. SPY 1-minute bars; no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id: &'static str, name: &'static str, rules: &'static [&'static str]| {
        let book = if matches!(id, "brooks_first_bear_bar" | "brooks_exhaustion" | "brooks_small_pullback" | "brooks_trending_range" | "brooks_late_breakout") { "brooks" } else { "brooksh2" };
        let group = if book == "brooks" { "Brooks Trading Price Action Trends · day trades" } else { "Brooks Trading Price Action Reversals · day trades" };
        StrategyDef { id, name, group, session: 0, dir: "Both",
            status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book, rules, notes: NOTE, claim: None }
    };
    vec![
        d("brooks_first_bear_bar", "Brooks: in a strong trend buy the close of the first bear bar below the average", &[
            "E|buy the close of the first bear trend bar closing below the 20 EMA, once a day; mirror short (PDF p.323)",
            "X|stop one bar height away, target the trend's extreme, else the close",
            "F|[Choice] stop and target are ours (the page prints neither); trend = 7 of the last 10 closes beyond the EMA; trend bar = body at least half the range; no entry before 11:10 (20-bar warm-up)"]),
        d("brooks_exhaustion", "Brooks: fade two large trend bars late on a small-pullback day", &[
            "E|14:00-15:00 New York, two large trend bars to a new high on a small-pullback day: short the close; mirror long (PDF pp.417-418)",
            "X|35 cent stop, 40 cent target, else the close",
            "F|[Choice] small pullback = at most 0.3 average daily range; large = 1.5 x the last 20 bars; 3-4 points read as 35 cents; target 40 cents = middle of the printed 3-5 point pullback"]),
        d("brooks_large_bear_bar", "Brooks: buy the close of a large bear bar in a bull trend", &[
            "E|buy the close of a large bear trend bar closing on its low; mirror short (PDF pp.76, 92)",
            "X|stop one bar height away, target the bar's other end, else the close",
            "F|[Choice] trend = 7 of 10 closes beyond the EMA; large = 1.5 x the last 20 bars; on its low = within a tenth"]),
        d("brooks_breakout_mode", "Brooks breakout mode: ii / ioi stop entry, reverse at double size", &[
            "E|after ii or ioi, stops one cent beyond the last bar, good for the next bar (PDF p.379 breakout mode on opening-range spikes; D033596 p.15 ii as a breakout mode setup)",
            "X|the other side is the stop; stopped once, reverse with double size; out at the close",
            "F|[Choice] applying the p.379 stops and reversal to ii / ioi is our combination",
            "F|[Choice] a minute bar that spans both levels is read stop first, which also stops the double-size reversal inside that minute; minute data cannot order the two"]),
        d("brooks_small_pullback", "Brooks small-pullback trend day: limit buy about one pullback below the high", &[
            "E|limit below the trend high by about the day's pullback size; mirror short; once a day per side (PDF pp.322, 416-420)",
            "X|stop one pullback below the fill, else the close",
            "F|[Choice] after one hour; largest pullback at most 0.3 average daily range; offset 0.75 of it (printed 5-7 ticks when 8, PDF p.420); the stop one pullback below the fill is ours"]),
        d("brooks_trending_range", "Brooks trending trading range day: opening range breakout to a measured move", &[
            "E|first hour's range a third to half of the average daily range: stop entry one cent beyond it (PDF pp.391-395)",
            "X|stop at the other side, target one range beyond the fill, else the close",
            "F|[Choice] opening range = 12 bars; average of 20 days; first breakout only; the stop at the other side is ours"]),
        d("brooks_late_breakout", "Brooks: range still very small at the final hour, trade the breakout", &[
            "E|day range at 15:00 New York at most 5/12 of the average: stop entry one cent beyond it (PDF p.395)",
            "X|stop at the other side, else the close",
            "F|[Choice] 5/12 from the printed example (5 points against 12); average of 20 days; the entry stops and protective stop are ours"]),
        d("brooks_failed_swing", "Brooks failed swing: in a range day sell the new high on a trailed stop", &[
            "E|new day high (the page: above a prior swing high) on a day without a trend: sell stop one cent under the last bar, moved up each bar; mirror long (PDF p.242)",
            "X|stop one cent above the extreme, target the 20 EMA, else the close",
            "F|[Choice] after 20 bars; no trend = neither side has 7 of 10 closes; the order lives 5 bars; the 20 EMA target is ours and is dropped when the fill is already past it"]),
        d("brooks_breakout_test", "Brooks breakout test: the pullback misses the entry by cents and turns", &[
            "E|price returns to the breakout entry, misses it by a few cents and turns: buy above that bar; mirror short (PDF p.242)",
            "X|stop under the turning bar, else the close",
            "F|[Choice] entry = one cent over the old day high; earlier move at least 0.15 average daily range; miss 0-5 cents; the first such level is kept until used or broken"]),
        d("brooks_ema90_1m", "Brooks 1-minute chart: pullback to the 90-bar EMA with the trend", &[
            "E|1-minute bar touches the 90 EMA in a trend: stop entry beyond the bar with the trend (PDF pp.281-285)",
            "X|risk the bar's height, target the day's extreme, else the close",
            "F|[Choice] trend = 72 of the last 90 closes beyond the EMA; order good for one minute; every touch is taken; the day-extreme target is ours and is dropped when the fill is already past it"]),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let d = catalogue().into_iter().find(|d| d.id == id)?;
    Some((d.id, d.name, if d.book == "brooks" { "Trading Price Action Trends" } else { "Trading Price Action Reversals" }))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    IDS.contains(&id).then(Vec::new)
}

/// One session: the minutes of 09:30-15:59 and the 5-minute bars as (open, high, low, close, first minute index, one past last).
struct Day { m: Vec<Bar1>, b: Vec<(f64, f64, f64, f64, usize, usize)>, ema: Vec<f64> }

/// Levels are built as price +/- cents: an exact touch must not fail on float rounding.
const EPS: f64 = 1e-9;
/// Price `p` reached `level` coming from below (s > 0) or from above.
fn touch(s: f64, p: f64, level: f64) -> bool { (p - level) * s >= -EPS }

impl Day {
    fn new(mut m: Vec<Bar1>) -> Option<Day> {
        m.retain(|z| (570..960).contains(&z.m));
        let mut b: Vec<(f64, f64, f64, f64, usize, usize)> = vec![];
        let mut slot = u16::MAX;
        for (n, z) in m.iter().enumerate() {
            let s = (z.m - 570) / 5;
            if s == slot {
                let q = b.last_mut()?;
                (q.1, q.2, q.3, q.5) = (q.1.max(z.h), q.2.min(z.l), z.c, n + 1);
            } else {
                slot = s;
                b.push((z.o, z.h, z.l, z.c, n, n + 1));
            }
        }
        let mut ema = Vec::with_capacity(b.len());
        for q in &b { ema.push(ema.last().map_or(q.3, |e: &f64| e + 2.0 / 21.0 * (q.3 - e))); }
        (!b.is_empty()).then_some(Day { m, b, ema })
    }
    fn range(&self) -> f64 {
        self.b.iter().map(|q| q.1).fold(f64::MIN, f64::max) - self.b.iter().map(|q| q.2).fold(f64::MAX, f64::min)
    }
    /// From minute n: (exit price, exit minute, reason). `inside`: the position was opened inside minute n.
    fn exit(&self, n: usize, inside: bool, s: f64, stop: f64, tgt: Option<f64>) -> (f64, usize, &'static str) {
        for (j, z) in self.m.iter().enumerate().skip(n) {
            let first = inside && j == n;
            if touch(-s, if s > 0.0 { z.l } else { z.h }, stop) {
                return (if first { stop } else if s > 0.0 { z.o.min(stop) } else { z.o.max(stop) }, j, "stop");
            }
            if let Some(t) = tgt.filter(|_| !first) {
                if touch(s, if s > 0.0 { z.h } else { z.l }, t) { return (if s > 0.0 { z.o.max(t) } else { z.o.min(t) }, j, "target"); }
            }
        }
        (self.m[self.m.len() - 1].c, self.m.len() - 1, "square-off")
    }
    /// First minute in [a, b) that triggers a stop order of side `s` at `px`, with its fill.
    fn hit(&self, a: usize, b: usize, s: f64, px: f64) -> Option<(usize, f64)> {
        (a..b.min(self.m.len())).find_map(|n| {
            let z = self.m[n];
            touch(s, if s > 0.0 { z.h } else { z.l }, px).then(|| (n, if s > 0.0 { z.o.max(px) } else { z.o.min(px) }))
        })
    }
    fn trend(&self, i: usize, s: f64) -> bool {
        i >= 10 && (i - 10..i).filter(|&j| (self.b[j].3 - self.ema[j]) * s > 0.0).count() >= 7
    }
    fn trend_bar(&self, j: usize, s: f64) -> bool {
        let q = self.b[j];
        let body = (q.3 - q.0) * s;
        q.1 > q.2 && body >= 0.5 * (q.1 - q.2)
    }
}

/// The trades of one rule on one day. `adr` = mean range of the 20 sessions before (None: not yet held).
fn day_trades(id: &str, d: &Day, i: usize, adr: Option<f64>, out: &mut Vec<Trade>) {
    let n5 = d.b.len();
    let mut free = 0usize; // first minute (or bar) at which the rule may trade again
    // `$at` = the minute the signal starts (a close entry: the signal bar's first minute, so not the bar of the last exit)
    macro_rules! take {
        ($at:expr, $n:expr, $inside:expr, $s:expr, $fill:expr, $stop:expr, $tgt:expr, $kind:expr) => {{
            if $at >= free {
                let (xp, j, why) = d.exit($n, $inside, $s, $stop, $tgt);
                out.push(day_trade($s, i, $fill, i, xp, why, $kind, false));
                free = j + 1;
            }
        }};
    }
    match id {
        "brooks_first_bear_bar" | "brooks_large_bear_bar" | "brooks_exhaustion" => {
            let (mut used, mut pull, mut ext) = ([false; 2], [0.0f64; 2], [d.b[0].1, d.b[0].2]);
            for k in 0..n5 {
                let (_, h, l, c, a, z) = d.b[k];
                for (side, s) in [1.0f64, -1.0].into_iter().enumerate() {
                    let (hi, lo) = if s > 0.0 { (h, l) } else { (l, h) };
                    let new = (hi - ext[side]) * s > 0.0;
                    if new { ext[side] = hi; } else if k >= 6 { pull[side] = pull[side].max((ext[side] - lo) * s); }
                    if k < 20 || k + 1 >= n5 { continue; }
                    let rng = h - l;
                    let avg = d.b[k - 20..k].iter().map(|q| q.1 - q.2).sum::<f64>() / 20.0;
                    let trend = d.trend(k, s);
                    match id {
                        "brooks_first_bear_bar" if trend && d.trend_bar(k, -s) && (c - d.ema[k]) * s < 0.0 && !used[side] => {
                            used[side] = true;
                            take!(a, z, false, s, c, c - s * rng, Some(ext[side]), "close");
                        }
                        "brooks_large_bear_bar" if trend && d.trend_bar(k, -s) && rng >= 1.5 * avg && (c - if s > 0.0 { l } else { h }).abs() <= 0.1 * rng => {
                            take!(a, z, false, s, c, c - s * rng, Some(if s > 0.0 { h } else { l }), "close");
                        }
                        "brooks_exhaustion" if adr.is_some_and(|a| pull[side] <= 0.3 * a) && new && (54..66).contains(&k)
                            && d.trend_bar(k, s) && d.trend_bar(k - 1, s) && rng >= 1.5 * avg && d.b[k - 1].1 - d.b[k - 1].2 >= 1.5 * avg => {
                            take!(a, z, false, -s, c, c + s * 0.35, Some(c - s * 0.40), "close");
                        }
                        _ => {}
                    }
                }
            }
        }
        "brooks_breakout_mode" => {
            for k in 2..n5.saturating_sub(1) {
                let (a, b, c) = (d.b[k - 2], d.b[k - 1], d.b[k]);
                let inside = |x: (f64, f64, f64, f64, usize, usize), y: (f64, f64, f64, f64, usize, usize)| x.1 <= y.1 && x.2 >= y.2;
                let ii = inside(c, b) && (inside(b, a) || (b.1 >= a.1 && b.2 <= a.2));
                if !ii || k < free { continue; }
                let (up, dn) = (c.1 + 0.01, c.2 - 0.01);
                let next = d.b[k + 1];
                let Some(n) = (c.5..d.m.len()).find(|&n| touch(1.0, d.m[n].h, up) || touch(-1.0, d.m[n].l, dn)) else { continue };
                if n >= next.5 { continue; }
                let z = d.m[n];
                let mut s: f64 = if touch(-1.0, z.l, dn) { -1.0 } else { 1.0 };
                if touch(1.0, z.h, up) && touch(-1.0, z.l, dn) { s = if touch(1.0, z.o, up) { 1.0 } else { -1.0 }; }
                let mut fill = if s > 0.0 { z.o.max(up) } else { z.o.min(dn) };
                let stop = if s > 0.0 { dn } else { up };
                let stopped = (n..d.m.len()).find(|&j| touch(-s, if s > 0.0 { d.m[j].l } else { d.m[j].h }, stop));
                let mut last = d.m.len() - 1;
                match stopped {
                    None => out.push(day_trade(s, i, fill, i, d.m[last].c, "square-off", "stop", false)),
                    Some(j) => {
                        let px = if j == n { stop } else if s > 0.0 { d.m[j].o.min(stop) } else { d.m[j].o.max(stop) };
                        out.push(day_trade(s, i, fill, i, px, "stop", "stop", false));
                        (s, fill) = (-s, px);
                        let back = if s > 0.0 { dn } else { up };
                        let (xp, why) = match (j..d.m.len()).find(|&q| touch(-s, if s > 0.0 { d.m[q].l } else { d.m[q].h }, back)) {
                            Some(q) => { last = q; (if q == j { back } else if s > 0.0 { d.m[q].o.min(back) } else { d.m[q].o.max(back) }, "stop") }
                            None => (d.m[last].c, "square-off"),
                        };
                        let mut t = day_trade(s, i, fill, i, xp, why, "stop", false);
                        t.legs[0].w = 2.0; // the reversal is taken at double size
                        out.push(t);
                    }
                }
                free = d.b.iter().position(|q| last < q.5).unwrap_or(n5 - 1) + 1;
            }
        }
        "brooks_trending_range" | "brooks_late_breakout" => {
            let Some(adr) = adr else { return };
            let first = id == "brooks_trending_range";
            let cut = 570 + 5 * if first { 12 } else { 66 };
            let Some(n0) = d.m.iter().position(|z| z.m >= cut) else { return };
            let hi = d.m[..n0].iter().map(|z| z.h).fold(f64::MIN, f64::max);
            let lo = d.m[..n0].iter().map(|z| z.l).fold(f64::MAX, f64::min);
            let (min, max) = if first { (1.0 / 3.0, 0.5) } else { (0.0, 5.0 / 12.0) };
            if !(min * adr..=max * adr).contains(&(hi - lo)) { return; }
            for n in n0..d.m.len() {
                let z = d.m[n];
                let (up, dn) = (touch(1.0, z.h, hi + 0.01), touch(-1.0, z.l, lo - 0.01));
                if !(up || dn) { continue; }
                let s: f64 = if up && (!dn || touch(1.0, z.o, hi + 0.01)) { 1.0 } else { -1.0 };
                let fill = if s > 0.0 { z.o.max(hi + 0.01) } else { z.o.min(lo - 0.01) };
                take!(n, n, true, s, fill, if s > 0.0 { lo - 0.01 } else { hi + 0.01 }, first.then(|| fill + s * (hi - lo)), "stop");
                break;
            }
        }
        "brooks_small_pullback" | "brooks_failed_swing" | "brooks_breakout_test" => {
            let Some(adr) = adr else { return };
            let (mut done, mut pull, mut ext) = ([false; 2], [0.0f64; 2], [d.b[0].1, d.b[0].2]);
            let mut level: [Option<(f64, usize)>; 2] = [None; 2];
            let mut order: Option<(usize, usize)> = None; // (side of the new extreme, its bar)
            for k in 0..n5 {
                let (o, h, l, c, a, z) = d.b[k];
                let next_end = d.b.get(k + 1).map(|q| q.5);
                for (side, s) in [1.0f64, -1.0].into_iter().enumerate() {
                    let (hi, lo) = if s > 0.0 { (h, l) } else { (l, h) };
                    if id == "brooks_small_pullback" && k >= 12 && !done[side] && d.trend(k, s) && pull[side] > 0.0 && pull[side] <= 0.3 * adr {
                        let px = ext[side] - s * 0.75 * pull[side];
                        if let Some(n) = (a..z).find(|&n| touch(-s, if s > 0.0 { d.m[n].l } else { d.m[n].h }, px)) {
                            let fill = if s > 0.0 { d.m[n].o.min(px) } else { d.m[n].o.max(px) };
                            done[side] = true;
                            take!(n, n, true, s, fill, fill - s * pull[side], None, "limit");
                        }
                    }
                    let new = (hi - ext[side]) * s > 0.0;
                    if id == "brooks_failed_swing" && new && k > 20 && !d.trend(k, 1.0) && !d.trend(k, -1.0) { order = Some((side, k)); }
                    if id == "brooks_breakout_test" && new && level[side].is_none() && d.trend(k, s) { level[side] = Some((ext[side] + s * 0.01, k)); }
                    if new { ext[side] = hi; } else if k >= 6 { pull[side] = pull[side].max((ext[side] - lo) * s); }
                    if let (Some((e, at)), Some(end)) = (level[side], next_end) {
                        if k <= at { continue; }
                        let miss = (lo - e) * s;
                        if (ext[side] - e) * s >= 0.15 * adr && (-EPS..=0.05 + EPS).contains(&miss) && (c - o) * s > 0.0 {
                            if let Some((n, fill)) = d.hit(z, end, s, hi + s * 0.01) {
                                take!(n, n, true, s, fill, lo - s * 0.01, None, "stop");
                                level[side] = None;
                            }
                        } else if miss < -EPS {
                            level[side] = None;
                        }
                    }
                }
                if let (Some((side, at)), Some(end)) = (order, next_end) {
                    if (at..at + 5).contains(&k) {
                        let s = if side == 0 { 1.0 } else { -1.0 }; // new high: sell
                        if let Some((n, fill)) = d.hit(z, end, -s, if s > 0.0 { l } else { h } - s * 0.01) {
                            take!(n, n, true, -s, fill, ext[side] + s * 0.01, Some(d.ema[k]).filter(|t| (fill - t) * s > 0.0), "stop");
                            order = None;
                        }
                    }
                }
            }
        }
        "brooks_ema90_1m" => {
            let mut e: Option<f64> = None;
            let mut side: Vec<i8> = vec![];
            let (mut top, mut bot) = (d.m[0].h, d.m[0].l);
            for (n, z) in d.m.iter().enumerate() {
                if let Some(e) = e.filter(|_| side.len() >= 90 && n + 1 < d.m.len()) {
                    for s in [1.0f64, -1.0] {
                        if side[side.len() - 90..].iter().filter(|&&v| f64::from(v) == s).count() >= 72 && z.l <= e && e <= z.h {
                            if let Some((q, fill)) = d.hit(n + 1, n + 2, s, if s > 0.0 { z.h } else { z.l } + s * 0.01) {
                                take!(q, q, true, s, fill, if s > 0.0 { z.l } else { z.h }, Some(if s > 0.0 { top } else { bot }).filter(|t| (t - fill) * s > 0.0), "stop");
                            }
                        }
                    }
                }
                let v = e.map_or(z.c, |e| e + 2.0 / 91.0 * (z.c - e));
                e = Some(v);
                side.push(if z.c > v { 1 } else if z.c < v { -1 } else { 0 });
                (top, bot) = (top.max(z.h), bot.min(z.l));
            }
        }
        _ => {}
    }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if !IDS.contains(&id) || to >= x.c.len() || from > to { return None; }
    if x.minutes.is_none() { return Some(vec![]); }
    let (mut out, mut ranges) = (vec![], Vec::<f64>::new());
    for i in from.saturating_sub(40)..=to {
        let Some(d) = crate::intraday_w2b::day(x, i).and_then(Day::new) else { continue };
        let adr = (ranges.len() >= 20).then(|| ranges[ranges.len() - 20..].iter().sum::<f64>() / 20.0);
        if i >= from { day_trades(id, &d, i, adr, &mut out); }
        ranges.push(d.range());
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(n: usize, p: f64) -> Vec<Bar1> { (0..n).map(|k| Bar1 { m: 570 + k as u16, o: p, h: p, l: p, c: p }).collect() }

    /// 100.29 - 0.01 is not exactly 100.28 in floating point: an exact touch still counts, a cent short does not.
    #[test]
    fn one_cent_levels_survive_float_rounding() {
        assert!(touch(1.0, 100.28, 100.29 - 0.01) && touch(-1.0, 100.3, 100.29 + 0.01));
        assert!(!touch(1.0, 100.27, 100.29 - 0.01));
    }

    /// A $1 first hour against a $2.50 average day: the break of the range buys one cent above it and takes one range as profit.
    #[test]
    fn opening_range_break_takes_the_measured_move() {
        let mut m = flat(60, 100.0);
        m[1].h = 101.0;
        m.push(Bar1 { m: 630, o: 100.5, h: 101.2, l: 100.5, c: 101.1 });
        m.push(Bar1 { m: 631, o: 101.1, h: 102.5, l: 101.1, c: 102.4 });
        let mut out = vec![];
        day_trades("brooks_trending_range", &Day::new(m).unwrap(), 3, Some(2.5), &mut out);
        assert_eq!(out.len(), 1);
        assert!((out[0].legs[0].px - 101.01).abs() < 1e-9 && (out[0].exit_px - 102.01).abs() < 1e-9 && out[0].reason == "target");
    }
}
