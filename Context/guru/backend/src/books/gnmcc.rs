//! W. D. Gann, "The W.D. Gann Master Commodities Course" (compiled 2009; book id `gnmcc`; catalogue row D033606), Chapter 2 "Rules for trading in commodities", Rule 1 "Trading on trend line indications only" (printed pp.40-43):
//! the daily Trend Line (swing chart of the daily highs and lows) with a stop 1 cent under the last Trend Line bottom (above the last top for a short), reverse when the stop is caught.
//! Lane K3, 19 Dec 2026. Reference authors/conv-1123/K3/gnmcc/gnmcc_ref.py (written from the printed text).
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "gnmcc";
const ID: &str = "gnmcc_trendline_stop";
const WHY: &str = "Held (R4 #175): after a stop reversal the new stop, 1 cent beyond the last Trend Line top (bottom), is touched on the very same bar on 6.5 percent of the reversals on soybeans (4.4 percent corn, 5.1 percent wheat), and the order of the high and the low inside the bar is unknown, so those trades are ambiguous (above the 5 percent limit); resolving it needs further readings beyond the about 7 counted. No results are published.";
const NOTE: &str = "[HELD, NotTestable; about 7 unstated choices in 4 numbered readings (reading 1 holds three (the turn day as the entry day, the previous day's high or low as the fill, the previous day's high and low as the first top and bottom; the open on a gap is an engine convention, not counted), reading 4 two), over the R4 #339/#400 limit of 4; engine conventions not counted (#493)] Printed (Rule 1, pp.40-43, and 'Chart for the Trend Line Indicator', p.41): the Trend Line moves up each day to the highest price while the market makes higher bottoms and higher tops; 'the first day that the option reverses and makes a lower bottom by 1/4 cent or more, you move the Trend Line down to that bottom' and keeps moving down on lower bottoms; 'the first day that the option records a higher bottom and a higher top, you move the Trend Line up again to the top of that day'; a 'within day' (inside the previous day's range) is not recorded; 'buy ... and place a stop loss order 1 cent under the last Trend Line bottom; then follow up with a stop loss order 1 cent under the last Trend Line bottom and never use any other indication to sell out until the Trend Line breaks 1 cent under the previous Trend Line bottom, where your stop is caught. Then reverse, selling ... and following that down with a stop loss order 1 cent above each Trend Line top until your stop loss order is caught. Then reverse and go long again.' The 1 cent and the 1/4 cent are cents per bushel: the Norgate back-adjusted series is adjusted by additive offsets (checked against the unadjusted series), so the cent amounts are unchanged. Readings: (1) the first entry is on the day the Trend Line turns (higher bottom and higher top), filled at the previous day's high (low for a short), at the open on a gap, the chart starting from the previous day's high and low as the first top and bottom; (2) a day inside the previous day's range is not recorded, even after a prolonged move ('unless after a prolonged decline in a fast-moving market' is discretionary and not used); (3) a day that makes a higher top and a lower bottom moves the line to the high and then to the low, the stop being tested on the levels known before the bar; (4) after a stop reversal the new stop sits 1 cent beyond the last Trend Line top (bottom) and is tested from the next bar, the fill of the stop is at the stop price or the open on a gap. Book comparison: the printed dated examples (Rules for Trading in Soy Beans, Corn, Wheat, Oats and Rye, Sept and Oct 1950) are single contract months of 1950 and the Norgate series start in 1977-78, so none is reproduced; the book's profit claims are book-reported and kept apart from ours. Lane K3.";

// The seven further cards of R4 #1217 (lane K5, 1 Jan 2027). Reference authors/code-k5cr/gann_ref.py. Book page = PDF page - 3.
const RUN7: &str = "gnmcc_run7";
const DAY3: &str = "gnmcc_day3";
const SIGNAL: &str = "gnmcc_signal_day";
const DAY2: &str = "gnmcc_day2";
const GAP: &str = "gnmcc_gap";
const ANGLE: &str = "gnmcc_angle45";
const COTTON: &str = "gnmcc_cotton_season";
const EPS: f64 = 1e-6;
const RUN7_WHY: &str = "Held (R4 #1217, #175): when the stop of the 7 to 10 day rule is caught and the trade reverses, the new stop is touched on the same bar on 16.9 percent of the trades on soybeans (18.9 percent corn, 12.1 percent wheat), above the 5 percent limit, and the order of the high and the low inside the bar is unknown. No results are published.";
/// (id, name, direction, rules, notes)
const MORE: [(&str, &str, &str, &[&str], &str); 7] = [
    (RUN7, "Gann 7 to 10 day rule: stop 1 cent beyond each day's extreme after a run of 7 days", "Long/Short",
        &["E|\"after is has declined 7 days or more, you should make your stop loss order 1\u{a2} above each day's top, and when your stops are caught, reverse position and buy, placing stop loss order 1\u{a2} under the previous day's bottom.\" (p.44, printed as written)"],
        "[HELD, NotTestable] The same-bar order is unknown above the 5 percent limit on all three grains. Lane K5."),
    (DAY3, "Gann 3-day chart: stop and reverse 1 cent through the last 3-day top or bottom", "Long/Short",
        &["F|\"When an option starts to advance and makes higher bottoms and higher tops for 3 consecutive days, you move the line on the 3-day Chart up to the top of the 3rd day\" (p.51)",
          "E|\"Breaking 1\u{a2} under the last 3-day bottom or crossing the last 3-day top by 1\u{a2} in slow or semi-active markets is enough to show a change in the trend.\" (p.51)",
          "X|The opposite signal: stop and reverse."],
        "UNVERIFIED. Choices: a day runs towards the 3 only if it makes a higher top (lower bottom for a decline) than the day before; always reversing. The wide-range exception printed on p.51 is not coded. Options: third reaction (p.52), and a turn confirmed by a longer and larger reaction (p.59); both off. Lane K5."),
    (SIGNAL, "Gann signal day: reverse at the close of a signal top or bottom day after a run of 7 days", "Long/Short",
        &["E|\"On the day that extreme high price of a move is reached after a big advance, if option closes near the low of the day or closes below the halfway point of the day's range or closes below the opening ... you should sell out and go short without waiting, placing a stop loss order on the shorts 1\u{a2} above the final day's high.\" (p.48; the bottom day is the mirror, pp.48-49, 79)",
          "X|The stop 1 cent beyond the signal day, or the opposite signal day."],
        "UNVERIFIED. Choices: a big advance = 7 days or more without breaking the previous day's low (decline: 7 days of lower tops and bottoms, p.79); the close tests joined by 'or'; a winner ends on the opposite signal day. No printed trade can be reproduced (single 1950 contracts not held). Soybeans and corn only: on wheat the engine refuses the run (back-adjusted price below zero). Lane K5."),
    (DAY2, "Gann 2-day chart: stop and reverse 1 cent through the last 2-day top or bottom", "Long/Short",
        &["F|\"The first time prices reverse and make lower bottoms for two consecutive days, the chart moves down on the line to the extreme low\" (p.68)",
          "E|\"buy when the top of the 2-day chart is crossed and follow up with a stop-loss order 1 to 2\u{a2} below the last bottom on the 2-day chart ... when the 2-day bottom is broken, you reverse positions.\" (p.70)",
          "X|The opposite signal: stop and reverse."],
        "UNVERIFIED. Choice: a day runs towards the 2 only if it makes a higher top (lower bottom for a decline) than the day before. The stop distance (1 to 2 cents) is a setting, default 1. The buy on a 10-14 day reaction (p.69) is not coded: more than 4 open points. Lane K5."),
    (GAP, "Gann gap rule: reverse 1 cent beyond the low or high of the last gap day", "Long/Short",
        &["E|\"The last day a GAP occurs, and the price declines 1\u{a2} below the lowest price on the day the GAP was made, is an indication that the market has reached top, at least temporarily, and you should sell out Grains and go short.\" (p.86)",
          "X|\"When you are short of the market and a GAP occurs, you pull the stop-loss order down 1\u{a2} above the highest price made on the day the GAP occurred.\" (p.88); stop and reverse."],
        "UNVERIFIED. Choices: no test of a 'prolonged' advance; a level stands until a newer gap or until price trades through it; the mirror side also reverses. Same bar order unknown: 0.9 percent soybeans, 0.6 percent corn, none on wheat. Lane K5."),
    (ANGLE, "Gann 45 degree angle: buy or sell on the 1 cent a day line, stop 1 cent beyond it", "Long/Short",
        &["E|\"You can buy every time it rests on the 45 degree angle with a stop-loss order 1\u{a2}, 2\u{a2} or 3\u{a2} under the 45 degree angle ... I always use a stop-loss order 1\u{a2} under the 45 degree angle.\" (p.114; from a top the mirror, pp.115, 123)",
          "X|The stop under (over) the angle."],
        "UNVERIFIED. Choices: the angle starts at the last bottom or top of the 3-day chart, known when the chart turns; 1 cent per trading day; the order rests at the line; a winner ends only when the angle is broken. Option: stop when a penetration exceeds the previous one (The Handbook of Technical Analysis, catalogue row D057617, p.377), off. Lane K5."),
    (COTTON, "Gann cotton season: short 6 September, cover and buy 10 December", "Long/Short",
        &["E|\"Selling short in September and buying in December for the Spring rise will average out a large profit.\" (p.236; windows September 6-20 and December 10-15, pp.235-236)",
          "X|The next September short (the page gives no other end for the spring long)."],
        "UNVERIFIED, no stop. Choices: entry at the close of the first trading day of each window; the long runs to the next September. Lane K5."),
];

pub fn catalogue() -> Vec<StrategyDef> {
    let more = MORE.iter().map(|&(id, name, dir, rules, notes)| StrategyDef { id, name, group: "W.D. Gann Master Commodities Course", session: 0, dir,
        status: if id == RUN7 { Status::NotTestable(RUN7_WHY) } else { Status::Live }, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None });
    let first = vec![StrategyDef { id: ID, name: "Gann Master Commodities Course Rule 1: reverse on a stop 1 cent beyond the last Trend Line bottom or top", group: "W.D. Gann Master Commodities Course", session: 0,
        dir: "Long/Short", status: Status::NotTestable(WHY), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"As long as the option is advancing and making higher bottoms and higher tops, the Indicator or Trend Line moves up each day to the highest price ... The first day that the option reverses and makes a lower bottom by 1/4 cent or more, you move the Trend Line down to that bottom ... the first day that the option records a higher bottom and a higher top, you move the Trend Line up again to the top of that day.\" (p.41)",
            "E|\"buy ... and place a stop loss order 1 cent under the last Trend Line bottom\" (Rule 1, p.43)",
            "X|\"until the Trend Line breaks 1 cent under the previous Trend Line bottom, where your stop is caught. Then reverse, selling ... and following that down with a stop loss order 1 cent above each Trend Line top until your stop loss order is caught. Then reverse and go long again.\" (Rule 1, p.43)"],
        notes: NOTE, claim: None }];
    first.into_iter().chain(more).collect()
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        ID => ("gnmcc_trendline_stop", "Gann commodities Trend Line stop and reverse", "daily Trend Line, 1 cent stop"),
        RUN7 => (RUN7, "Gann 7 to 10 day rule", "daily extreme stop"),
        DAY3 => (DAY3, "Gann 3-day chart", "3-day swing, 1 cent"),
        SIGNAL => (SIGNAL, "Gann signal day", "signal day after a run of 7"),
        DAY2 => (DAY2, "Gann 2-day chart", "2-day swing, 1 cent"),
        GAP => (GAP, "Gann gap rule", "last gap day, 1 cent"),
        ANGLE => (ANGLE, "Gann 45 degree angle", "1 cent a day line"),
        COTTON => (COTTON, "Gann cotton season", "September short, December buy"),
        _ => return None,
    })
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let margin = || p("stop", "Distance beyond the top, bottom or line (cents)", 1., 0.25, 3., 0.25);
    Some(match id {
        ID => vec![p("stop", "Stop distance beyond the last Trend Line bottom or top (cents per bushel)", 1., 0.25, 5., 0.25), p("move", "Lower bottom needed to move the Trend Line down (cents)", 0.25, 0., 2., 0.25)],
        DAY3 => vec![margin(), p("third", "Turn only on the third 3-day reaction (0 off, 1 on)", 0., 0., 1., 1.), p("confirm", "Turn only if the reaction is longer and larger than the last one (0 off, 1 on)", 0., 0., 1., 1.)],
        SIGNAL => vec![margin(), p("run", "Days in the run before the signal day", 7., 5., 14., 1.)],
        DAY2 | GAP => vec![margin()],
        ANGLE => vec![margin(), p("penetration", "Stop when a penetration exceeds the previous one (0 off, 1 on)", 0., 0., 1., 1.)],
        COTTON => vec![],
        _ => return None,
    })
}

fn trade(dir: f64, e: usize, px: f64, xi: usize, xp: f64, why: &str, open: bool, kind: &'static str) -> Trade { Trade { dir, legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: kind, signal_i: e, open, exits: vec![] } }

/// The position and the closed trades of one card.
struct Book { out: Vec<Trade>, pos: Option<(f64, usize, f64)>, kind: &'static str }
impl Book {
    fn close(&mut self, i: usize, px: f64, why: &str) { if let Some((d, e, ep)) = self.pos.take() { self.out.push(trade(d, e, ep, i, px, why, false, self.kind)); } }
    fn enter(&mut self, d: f64, i: usize, px: f64) { self.close(i, px, "opposite signal"); self.pos = Some((d, i, px)); }
    fn side(&self) -> f64 { self.pos.map_or(0., |p| p.0) }
}

/// k-day swing chart: after each bar (last recorded bottom, last recorded top, +1/-1 if it turned on this bar).
fn chart(h: &[f64], l: &[f64], k: usize) -> Vec<(Option<f64>, Option<f64>, i8)> {
    let (mut d, mut up, mut dn) = (0i8, 0usize, 0usize);
    let (mut hi, mut lo) = (h[0], l[0]);
    let (mut bot, mut top) = (None, None);
    let mut out = vec![(None, None, 0)];
    for i in 1..h.len() {
        up = if h[i] > h[i - 1] { up + 1 } else { 0 };
        dn = if l[i] < l[i - 1] { dn + 1 } else { 0 };
        let mut turned = 0;
        if d >= 0 { hi = hi.max(h[i]); }
        if d <= 0 { lo = lo.min(l[i]); }
        if d >= 0 && dn >= k && !(d == 0 && up >= k) {
            top = Some(hi); lo = l[i + 1 - k..=i].iter().copied().fold(f64::INFINITY, f64::min); d = -1; turned = -1;
        } else if d <= 0 && up >= k {
            bot = Some(lo); hi = h[i + 1 - k..=i].iter().copied().fold(f64::NEG_INFINITY, f64::max); d = 1; turned = 1;
        }
        out.push((bot, top, turned));
    }
    out
}

/// Stop-and-reverse on the k-day chart (day2, day3 and its two options).
fn swing(x: &Ctx, from: usize, to: usize, k: usize, m: f64, third: bool, confirm: bool) -> Book {
    let (o, h, l) = (&x.o[from..=to], &x.h[from..=to], &x.l[from..=to]);
    let ch = chart(h, l, k);
    let mut b = Book { out: vec![], pos: None, kind: "stop" };
    // side index 0 = long, 1 = short: turns against it, the last completed reaction against it (days, cents), the extreme the running one starts from
    let mut turns = [0usize; 2];
    let mut last: [Option<(usize, f64)>; 2] = [None, None];
    let (mut ph, mut pl) = (0usize, 0usize);
    let low_of = |a: usize, z: usize| (a..z).fold(a, |j, q| if l[q] <= l[j] { q } else { j });
    let high_of = |a: usize, z: usize| (a..z).fold(a, |j, q| if h[q] >= h[j] { q } else { j });
    for i in 1..h.len() {
        let (bot, top, t) = ch[i - 1];
        if t > 0 { let j = low_of(ph, i); last[0] = Some((j - ph, h[ph] - l[j])); pl = j; ph = high_of(j, i); turns[1] += 1; }
        else if t < 0 { let j = high_of(pl, i); last[1] = Some((j - pl, h[j] - l[pl])); ph = j; pl = low_of(j, i); turns[0] += 1; }
        if i > 1 { if h[i - 1] >= h[ph] { ph = i - 1; } if l[i - 1] <= l[pl] { pl = i - 1; } }
        let (mut lv_b, mut lv_s) = (top.map(|v| v + m), bot.map(|v| v - m));
        let (mut ok_b, mut ok_s) = (true, true);
        if confirm {
            if let (Some(v), Some((days, cents))) = (lv_s, last[0]) { lv_s = Some(v.min(h[ph] - cents - 0.25)); ok_s = i - ph > days; }
            if let (Some(v), Some((days, cents))) = (lv_b, last[1]) { lv_b = Some(v.max(l[pl] + cents + 0.25)); ok_b = i - pl > days; }
        }
        let side = b.side();
        if third && side != 0. { ok_b = turns[(side < 0.) as usize] >= 3; ok_s = ok_b; }
        let buy = lv_b.filter(|&v| ok_b && side <= 0. && h[i] >= v - EPS).map(|v| o[i].max(v));
        let sell = lv_s.filter(|&v| ok_s && side >= 0. && l[i] <= v + EPS).map(|v| o[i].min(v));
        if side == 0. && buy.is_some() && sell.is_some() { continue; } // order unknown inside the bar
        if let Some(px) = buy { b.enter(1., i + from, px); turns[0] = 0; } else if let Some(px) = sell { b.enter(-1., i + from, px); turns[1] = 0; }
    }
    b
}

/// Entry at the close of a signal day after a run; stop beyond that day.
fn signal(x: &Ctx, from: usize, to: usize, m: f64, need: usize) -> Book {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut b = Book { out: vec![], pos: None, kind: "close" };
    let (mut dec, mut adv) = (0usize, 0usize);
    for i in from + 1..=to {
        if let Some((d, e, _)) = b.pos {
            if d < 0. && h[i] >= h[e] + m - EPS { b.close(i, o[i].max(h[e] + m), "stop"); }
            else if d > 0. && l[i] <= l[e] - m + EPS { b.close(i, o[i].min(l[e] - m), "stop"); }
        }
        let mid = (h[i] + l[i]) / 2.;
        let top = adv >= need && h[i] > h[i - 1] && (c[i] < mid - EPS || c[i] < o[i] - EPS);
        let bot = dec >= need && l[i] < l[i - 1] && (c[i] > mid + EPS || c[i] > o[i] + EPS);
        if top != bot { let d = if top { -1. } else { 1. }; if b.side() != d { b.enter(d, i, c[i]); } }
        dec = if h[i] < h[i - 1] && l[i] < l[i - 1] { dec + 1 } else { 0 };
        adv = if l[i] >= l[i - 1] { adv + 1 } else { 0 };
    }
    b
}

fn gap(x: &Ctx, from: usize, to: usize, m: f64) -> Book {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut b = Book { out: vec![], pos: None, kind: "stop" };
    let (mut sell, mut buy): (Option<f64>, Option<f64>) = (None, None);
    for i in from + 1..=to {
        let side = b.side();
        let up = buy.filter(|&v| side <= 0. && h[i] >= v - EPS).map(|v| o[i].max(v));
        let dn = sell.filter(|&v| side >= 0. && l[i] <= v + EPS).map(|v| o[i].min(v));
        match (up, dn) {
            (Some(px), None) => { b.enter(1., i, px); buy = None; }
            (None, Some(px)) => { b.enter(-1., i, px); sell = None; }
            _ => {
                if sell.is_some_and(|v| l[i] <= v + EPS) { sell = None; }
                if buy.is_some_and(|v| h[i] >= v - EPS) { buy = None; }
            }
        }
        if o[i] > c[i - 1] && l[i] > h[i - 1] { sell = Some(l[i] - m); }
        if o[i] < l[i - 1] && h[i] < l[i - 1] { buy = Some(h[i] + m); }
    }
    b
}

/// A 1 cent a day line from a 3-day chart bottom (up) or top (down): start bar, start price, last finished penetration, running one.
#[derive(Clone, Copy)]
struct Line { start: usize, price: f64, prev: Option<f64>, run: f64 }

fn angle(x: &Ctx, from: usize, to: usize, m: f64, pen: bool) -> Book {
    let (o, h, l) = (&x.o[from..=to], &x.h[from..=to], &x.l[from..=to]);
    let ch = chart(h, l, 3);
    let mut b = Book { out: vec![], pos: None, kind: "limit" };
    // index 0 = rising line (long), 1 = falling line (short)
    let mut lines: [Option<Line>; 2] = [None, None];
    let sign = [1.0f64, -1.0];
    let at = |s: usize, a: &Line, i: usize| a.price + sign[s] * (i - a.start) as f64;
    let depth = |s: usize, a: &Line, i: usize| sign[s] * (at(s, a, i) - if s == 0 { l[i] } else { h[i] });
    let stop_at = |a: &Line| a.prev.filter(|_| pen).unwrap_or(m);
    let broken = |s: usize, a: &Line, i: usize| { let d = depth(s, a, i); if pen && a.prev.is_some() { d > stop_at(a) + EPS } else { d >= m - EPS } };
    let note = |s: usize, a: &mut Line, i: usize| { let d = depth(s, a, i); if d > EPS { a.run = a.run.max(d); } else if a.run > 0. { a.prev = Some(a.run); a.run = 0.; } };
    for i in 1..h.len() {
        if b.pos.is_none() {
            let mut fills = [None, None];
            for s in 0..2 {
                let Some(a) = lines[s] else { continue };
                let ln = at(s, &a, i);
                if sign[s] * (o[i] - ln) < -m - EPS { lines[s] = None; }
                else if if s == 0 { l[i] <= ln + EPS } else { h[i] >= ln - EPS } { fills[s] = Some(if s == 0 { o[i].min(ln) } else { o[i].max(ln) }); }
            }
            match fills { [Some(px), None] => b.enter(1., i + from, px), [None, Some(px)] => b.enter(-1., i + from, px), _ => {} }
        }
        if let Some((d, e, ep)) = b.pos {
            let s = (d < 0.) as usize;
            if let Some(a) = lines[s].filter(|a| broken(s, a, i)) {
                let lvl = at(s, &a, i) - d * stop_at(&a);
                // on the entry bar the stop cannot fill better than the entry
                let px = if e < i + from { if d > 0. { o[i].min(lvl) } else { o[i].max(lvl) } } else if d > 0. { lvl.min(ep) } else { lvl.max(ep) };
                b.close(i + from, px, "stop"); lines[s] = None;
            }
        }
        let side = b.side();
        for s in 0..2 {
            if side != sign[s] && lines[s].is_some_and(|a| broken(s, &a, i)) { lines[s] = None; }
            if let Some(a) = lines[s].as_mut() { note(s, a, i); }
        }
        let t = ch[i].2;
        if t != 0 && side != t as f64 {
            let s = (t < 0) as usize;
            let Some(price) = (if t > 0 { ch[i].0 } else { ch[i].1 }) else { continue };
            let start = (0..=i).rev().find(|&k| if t > 0 { l[k] == price } else { h[k] == price }).unwrap_or(i);
            let mut a = Line { start, price, prev: None, run: 0. };
            let mut alive = true;
            for k in start + 1..=i { if broken(s, &a, k) { alive = false; break; } note(s, &mut a, k); }
            lines[s] = alive.then_some(a);
        }
    }
    b
}

fn cotton(x: &Ctx, from: usize, to: usize) -> Book {
    let mut b = Book { out: vec![], pos: None, kind: "close" };
    let md = |i: usize| { let d = &x.r[i].date; (d.get(5..7).and_then(|v| v.parse::<u32>().ok()).unwrap_or(0), d.get(8..10).and_then(|v| v.parse::<u32>().ok()).unwrap_or(0)) };
    for i in from + 1..=to {
        let ((mo, day), (pm, pd)) = (md(i), md(i - 1));
        let first = |a: u32, z: u32, month: u32| mo == month && (a..=z).contains(&day) && !(pm == month && pd >= a);
        let d = if first(6, 20, 9) { -1. } else if first(10, 15, 12) { 1. } else { continue };
        if b.side() != d { b.enter(d, i, x.c[i]); }
    }
    b
}

fn run_more(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let m = g("stop", 1.);
    let mut b = match id {
        DAY2 => swing(x, from, to, 2, m, false, false),
        DAY3 => swing(x, from, to, 3, m, g("third", 0.) >= 1., g("confirm", 0.) >= 1.),
        SIGNAL => signal(x, from, to, m, g("run", 7.) as usize),
        GAP => gap(x, from, to, m),
        ANGLE => angle(x, from, to, m, g("penetration", 0.) >= 1.),
        COTTON => cotton(x, from, to),
        _ => return None,
    };
    if let Some((d, e, ep)) = b.pos { b.out.push(trade(d, e, ep, to, x.c[to], "open", true, b.kind)); }
    Some(b.out)
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if from >= to || to >= x.r.len() { return None; }
    if id != ID { return run_more(id, x, from, to, p); }
    let stop_d = p.get("stop").copied().unwrap_or(1.);
    let mv = p.get("move").copied().unwrap_or(0.25);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mk = |dir: f64, e: usize, px: f64, xi: usize, xp: f64, why: &str, open: bool| Trade { dir, legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: "stop", signal_i: e, open, exits: vec![] };
    let mut out = Vec::new();
    // Trend Line state: 0 undecided, 1 up, -1 down; the running extreme of the current leg and the last recorded bottom and top
    let (mut t, mut leg_hi, mut leg_lo) = (0i8, f64::NAN, f64::NAN);
    let (mut bottom, mut top) = (f64::NAN, f64::NAN);
    let mut pos: Option<(f64, usize, f64)> = None;
    let mut armed_from = from + 1; // a stop set on bar i is tested from bar i + 1
    for i in from + 1..=to {
        if ![o[i], h[i], l[i], c[i], h[i - 1], l[i - 1]].iter().all(|v| v.is_finite()) { continue; }
        // the stop, on levels known before this bar
        if let Some((d, e, ep)) = pos {
            if i >= armed_from {
                let lvl = if d > 0. { bottom - stop_d } else { top + stop_d };
                let hit = bottom.is_finite() && top.is_finite() && if d > 0. { l[i] <= lvl } else { h[i] >= lvl };
                if hit {
                    let px = if d > 0. { if o[i] < lvl { o[i] } else { lvl } } else if o[i] > lvl { o[i] } else { lvl };
                    out.push(mk(d, e, ep, i, px, "stop", false));
                    pos = Some((-d, i, px)); armed_from = i + 1;
                }
            }
        }
        // the Trend Line
        let (hh, ll) = (h[i] > h[i - 1], l[i] < l[i - 1]);
        let mut flip = 0i8;
        match t {
            0 => { if hh && !ll { t = 1; flip = 1; leg_hi = h[i]; leg_lo = l[i - 1]; bottom = l[i - 1]; top = h[i - 1]; } else if ll && !hh { t = -1; flip = -1; leg_lo = l[i]; leg_hi = h[i - 1]; top = h[i - 1]; bottom = l[i - 1]; } }
            1 => {
                if hh { leg_hi = leg_hi.max(h[i]); }
                if l[i] <= l[i - 1] - mv && ll { t = -1; flip = -1; top = leg_hi; leg_lo = l[i]; }
            }
            _ => {
                if ll { leg_lo = leg_lo.min(l[i]); }
                if hh && l[i] > l[i - 1] { t = 1; flip = 1; bottom = leg_lo; leg_hi = h[i]; }
            }
        }
        // the first entry: the day the Trend Line turns, once a bottom and a top are known
        if pos.is_none() && bottom.is_finite() && top.is_finite() {
            if flip == 1 { let px = if o[i] > h[i - 1] { o[i] } else { h[i - 1] }; pos = Some((1., i, px)); armed_from = i + 1; }
            else if flip == -1 { let px = if o[i] < l[i - 1] { o[i] } else { l[i - 1] }; pos = Some((-1., i, px)); armed_from = i + 1; }
        }
    }
    if let Some((d, e, ep)) = pos { if e <= to && !(out.last().map(|q| q.legs[0].i == e).unwrap_or(false)) { out.push(mk(d, e, ep, to, c[to], "open", true)); } }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    fn rows(v: &[(f64, f64)]) -> Vec<crate::Row> { v.iter().enumerate().map(|(i, b)| crate::Row { ticker: "T".into(), date: format!("2020-01-{:02}", i + 1), open: (b.0 + b.1) / 2., high: b.0, low: b.1, close: (b.0 + b.1) / 2., volume: None }).collect() }
    #[test]
    fn a_long_is_stopped_one_cent_under_the_last_trend_line_bottom_and_reverses() {
        // down to 96, up (higher bottom and top: Trend Line up, bottom 96 recorded), then down through 94.5 (95.5 - 1): long stopped at 94.5
        let r = rows(&[(100., 98.), (99., 96.), (98., 95.5), (101., 97.), (103., 99.), (102., 98.), (100., 94.)]);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap();
        assert!(t.iter().any(|q| q.dir > 0. && q.reason == "stop" && (q.exit_px - 94.5).abs() < 1e-9), "{:?}", t.iter().map(|q| (q.dir, q.legs[0].i, q.exit_i, q.exit_px)).collect::<Vec<_>>());
        assert!(run("x", &x, 0, 3, &BTreeMap::new()).is_none());
    }
    #[test]
    fn the_two_day_chart_reverses_and_the_run_card_is_held() {
        // two higher tops (bottom 96 recorded), two lower bottoms (top 103 recorded), then through 104: long
        let r = rows(&[(100., 96.), (101., 97.), (103., 99.), (102., 98.), (101., 97.), (105., 99.)]);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(DAY2, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap();
        assert!(t.iter().any(|q| q.dir > 0. && q.legs[0].i == 5 && (q.legs[0].px - 104.).abs() < 1e-9), "{}", t.len());
        assert!(run(RUN7, &x, 0, 5, &BTreeMap::new()).is_none());
        assert_eq!(catalogue().len(), 8);
    }
}
