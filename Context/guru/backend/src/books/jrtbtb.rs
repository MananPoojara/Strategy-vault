//! Joe Ross, Trading by the Book (D016452), R4 #1196: offset-average double penetration (pdf 89-90) and the
//! second side breakout (pdf 148-149). Daily bars. Lane K6.
use crate::connors::{Ctx, Trade};
use crate::intraday::day_trade;
use crate::intraday_ep6::{mark, Day};

/// Side of each close against the 3-bar average of closes moved 3 bars forward (1 above, -1 below; a tie keeps the side).
fn sides(c: &[f64]) -> Vec<i8> {
    let mut last = 0;
    (0..c.len()).map(|i| {
        if i >= 5 {
            let avg = (c[i - 5] + c[i - 4] + c[i - 3]) / 3.0;
            if c[i] > avg { last = 1 } else if c[i] < avg { last = -1 }
        }
        last
    }).collect()
}

/// Steep = 5 closes on one side; a close through, and back within 3 bars: trade that side at the next open.
/// Out at the next open after a close through the average against the trade.
pub fn double_cross(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let s = sides(&x.c);
    let mut out = vec![];
    let mut free = from;
    for b in from.max(6)..to {
        if b < free || s[b] == 0 || s[b - 1] != -s[b] { continue; }
        let d = s[b];
        // a = the first close through the average, at most 3 bars before the close back
        let Some(a) = (b.saturating_sub(3).max(5)..b).rev().find(|&a| s[a - 1] == d) else { continue };
        if s[a - 5..a].iter().any(|&v| v != d) { continue; }
        let e = b + 1;
        let exit = (e..to).find(|&k| s[k] == -d);
        let (j, px) = exit.map_or((to, x.c[to]), |k| (k + 1, x.o[k + 1]));
        let mut t = day_trade(d as f64, e, x.o[e], j, px, if exit.is_some() { "close through the average" } else { "open" }, "open", exit.is_none());
        t.signal_i = exit.unwrap_or(to);
        out.push(t);
        if exit.is_none() { break; }
        free = j;
    }
    out
}

/// A congestion (four closes inside a measuring bar) breaks one way: no trade. A later bar through the other side is
/// entered on a stop. Out on the close `hold` bars later; the book prints no stop.
pub fn second_side(x: &Ctx, from: usize, to: usize, tick: &dyn Fn(usize) -> f64, hold: usize) -> Vec<Trade> {
    let mut out = vec![];
    let mut pos: Option<(f64, usize, f64)> = None; // direction, entry bar, price
    let mut range: Option<(f64, f64)> = None; // not yet broken
    let mut other: Option<(f64, f64)> = None; // direction and level of the second side
    let trade = |(d, e, px): (f64, usize, f64), k: usize, why: &str, open: bool| {
        let mut t = day_trade(d, e, px, k, x.c[k], why, "stop", open);
        t.signal_i = k;
        t
    };
    for k in from..=to {
        if let Some((d, level)) = other {
            if pos.is_none() && d * ((if d > 0.0 { x.h[k] } else { x.l[k] }) - level) >= 0.0 {
                pos = Some((d, k, if d * (x.o[k] - level) >= 0.0 { x.o[k] } else { level }));
                other = None;
            }
        }
        if let Some((hi, lo)) = range {
            let (up, down) = (x.h[k] >= hi, x.l[k] <= lo);
            if up || down {
                range = None;
                // a bar through both sides leaves no first side to skip
                other = (up != down).then(|| if up { (-1.0, lo) } else { (1.0, hi) });
            }
        }
        if let Some(p) = pos {
            if k >= p.1 + hold { out.push(trade(p, k, &format!("{hold} bars held"), false)); pos = None; }
        }
        if pos.is_none() && range.is_none() && k >= from + 4 {
            let m = k - 4;
            if (m + 1..=k).all(|i| x.c[i] <= x.h[m] && x.c[i] >= x.l[m]) {
                range = Some((x.h[m] + tick(k + 1), x.l[m] - tick(k + 1)));
                other = None;
            }
        }
    }
    if let Some(p) = pos { out.push(trade(p, to, "open", true)); }
    out
}

/// pdf 248-250. The range is the high and low of its first 10 bars; it lives while closes stay inside, up to bar 24.
/// From bar 11, a bar that enters an inner envelope (14.6% inside an extreme) arms a stop one tick back inside that line
/// for the next day; initial stop one tick beyond the range extreme. Objective half way across the inner envelope, then the
/// stop follows each higher low; out at the opposite inner line. Exits work from the day after entry, the stop first.
pub fn inner_envelope(x: &Ctx, from: usize, to: usize, tick: &dyn Fn(usize) -> f64, on: bool) -> Vec<Trade> {
    let mut out = vec![];
    let mut range: Option<(usize, f64, f64)> = None; // first bar, high, low
    let mut armed: Option<(f64, f64, f64, f64, f64)> = None; // direction, entry level, stop, objective, final exit
    // direction, entry bar, price, stop, objective, final exit, trailing
    let mut pos: Option<(f64, usize, f64, f64, f64, f64, bool)> = None;
    let mut first = Day::Plain;
    let trade = |d: f64, e: usize, px: f64, k: usize, v: f64, why: &str, open: bool, day: Day| {
        let mut t = day_trade(d, e, px, k, v, why, "stop", open);
        t.signal_i = k;
        mark(&mut t, day);
        t
    };
    for k in from..=to {
        if let Some((d, e, px, stop, mid, last, trail)) = pos {
            let (worst, best, prior) = if d > 0.0 { (x.l[k], x.h[k], x.l[k - 1]) } else { (x.h[k], x.l[k], x.h[k - 1]) };
            let exit = if d * (x.o[k] - stop) <= 0.0 { Some((x.o[k], "stop (gap)")) }
                else if d * (worst - stop) <= 0.0 { Some((stop, "stop")) }
                else if d * (x.o[k] - last) >= 0.0 { Some((x.o[k], "opposite inner line (gap)")) }
                else if d * (best - last) >= 0.0 { Some((last, "opposite inner line")) }
                else { None };
            match exit {
                Some((v, why)) => { out.push(trade(d, e, px, k, v, why, false, first)); pos = None; }
                None => {
                    let reached = !trail && d * (best - mid) >= 0.0;
                    let higher = trail && d * (worst - prior) > 0.0;
                    let stop = if (reached || higher) && d * (worst - stop) > 0.0 { worst } else { stop };
                    pos = Some((d, e, px, stop, mid, last, trail || reached));
                }
            }
        } else if let Some((d, level, stop, mid, last)) = armed {
            if d * ((if d > 0.0 { x.h[k] } else { x.l[k] }) - level) >= 0.0 {
                let (px, hit, day) = super::jrtnt3::same_day(x, k, d, level, stop, on);
                match hit {
                    Some(v) => out.push(trade(d, k, px, k, v, "stop", false, day)),
                    None => { pos = Some((d, k, px, stop, mid, last, false)); first = day; }
                }
            }
        }
        armed = None;
        if let Some((s, hi, lo)) = range {
            if x.c[k] > hi || x.c[k] < lo || k - s + 1 > 24 { range = None; }
        }
        if range.is_none() && k >= from + 9 {
            let s = k - 9;
            range = Some((s, x.h[s..=k].iter().fold(f64::MIN, |a, &b| a.max(b)), x.l[s..=k].iter().fold(f64::MAX, |a, &b| a.min(b))));
        }
        let Some((s, hi, lo)) = range else { continue };
        if pos.is_some() || k - s + 1 < 11 || k >= to { continue; }
        let (low_line, high_line) = (lo + 0.146 * (hi - lo), hi - 0.146 * (hi - lo));
        let t = tick(k + 1);
        armed = match (x.l[k] < low_line, x.h[k] > high_line) {
            (true, false) => Some((1.0, low_line + t, lo - t, (low_line + high_line) / 2.0, high_line)),
            (false, true) => Some((-1.0, high_line - t, hi + t, (low_line + high_line) / 2.0, low_line)),
            _ => None,
        };
    }
    if let Some((d, e, px, ..)) = pos { out.push(trade(d, e, px, to, x.c[to], "open", true, first)); }
    out
}

/// pdf 136-138: 10 minus 20 week average of the closes, smoothed over 10. Per day, with the week taken to date:
/// 1 when the smoothed line is above last week's, -1 below, 0 flat or not yet defined.
fn segments(x: &Ctx, to: usize) -> Vec<i8> {
    let (w, last) = crate::books::btp::weekly(&x.r[..=to]);
    let closes: Vec<f64> = w.iter().map(|b| b.close).collect();
    let diff = |j: usize, now: f64| {
        let sum = |n: usize| closes[j + 1 - n..j].iter().sum::<f64>() + now;
        sum(10) / 10.0 - sum(20) / 20.0
    };
    let mut k = 0;
    (0..=to).map(|i| {
        while last[k] < i { k += 1; }
        if k < 29 { return 0; }
        // the 10-term average moves by (newest difference - the one that drops out) / 10
        let step = diff(k, x.c[i]) - diff(k - 10, closes[k - 10]);
        if step > 1e-9 { 1 } else if step < -1e-9 { -1 } else { 0 }
    }).collect()
}

/// %D: the 3-day mean of the 5-day raw %K, in percent (pdf 152).
fn percent_d(x: &Ctx) -> Vec<f64> {
    let k: Vec<f64> = (0..x.c.len()).map(|i| if i < 4 { f64::NAN } else {
        let lo = x.l[i - 4..=i].iter().fold(f64::MAX, |a, &b| a.min(b));
        let hi = x.h[i - 4..=i].iter().fold(f64::MIN, |a, &b| a.max(b));
        if hi > lo { 100.0 * (x.c[i] - lo) / (hi - lo) } else { 50.0 }
    }).collect();
    (0..k.len()).map(|i| if i < 2 { f64::NAN } else { (k[i] + k[i - 1] + k[i - 2]) / 3.0 }).collect()
}

/// pdf 152-158: trade with the weekly segment when %D leaves the other zone (or, on a new weekly signal, when %D was
/// there last). Day order one tick beyond the signal day, stop one tick beyond its other end; breakeven after a close
/// in profit, then one tick beyond each new three-bar pivot (point 3).
pub fn three_test(x: &Ctx, from: usize, to: usize, tick: &dyn Fn(usize) -> f64, on: bool) -> Vec<Trade> {
    let (seg, d) = (segments(x, to), percent_d(x));
    let mut out = vec![];
    let mut pos: Option<(f64, usize, f64, f64)> = None; // direction, entry bar, price, stop
    let mut armed: Option<(f64, f64, f64)> = None; // direction, entry level, stop
    let mut last_zone = 0i8; // 1 = %D was last at or below 30, -1 = at or above 70
    let mut first = Day::Plain;
    let trade = |(dir, e, px, _): (f64, usize, f64, f64), k: usize, v: f64, why: &str, open: bool, day: Day| {
        let mut t = day_trade(dir, e, px, k, v, why, "stop", open);
        t.signal_i = k;
        mark(&mut t, day);
        t
    };
    for k in 0..=to {
        if let Some(p) = pos {
            let (dir, e, px, stop) = p;
            let worst = if dir > 0.0 { x.l[k] } else { x.h[k] };
            if dir * (worst - stop) <= 0.0 {
                let v = if dir * (x.o[k] - stop) <= 0.0 { x.o[k] } else { stop };
                out.push(trade(p, k, v, "stop", false, first));
                pos = None;
            } else {
                let mut stop = stop;
                if dir * (x.c[k] - px) > 0.0 && dir * (px - stop) > 0.0 { stop = px; }
                // bar k confirms a pivot at k-1
                let m = k - 1;
                let pivot = if dir > 0.0 { x.l[m] < x.l[m - 1] && x.l[m] < x.l[k] } else { x.h[m] > x.h[m - 1] && x.h[m] > x.h[k] };
                if m > e && pivot {
                    let beyond = if dir > 0.0 { x.l[m] - tick(k) } else { x.h[m] + tick(k) };
                    if dir * (beyond - stop) > 0.0 { stop = beyond; }
                }
                pos = Some((dir, e, px, stop));
            }
        } else if let Some((dir, level, stop)) = armed {
            if dir * ((if dir > 0.0 { x.h[k] } else { x.l[k] }) - level) >= 0.0 {
                let (px, hit, day) = super::jrtnt3::same_day(x, k, dir, level, stop, on);
                let p = (dir, k, px, stop);
                match hit {
                    Some(v) => out.push(trade(p, k, v, "stop", false, day)),
                    None => { pos = Some(p); first = day; }
                }
            }
        }
        armed = None;
        if d[k] <= 30.0 { last_zone = 1 } else if d[k] >= 70.0 { last_zone = -1 }
        if pos.is_some() || k < from.max(1) || k >= to || seg[k] == 0 { continue; }
        let dir = seg[k] as f64;
        // mirrored view of %D: for a short, 100 - %D
        let (now, before) = if dir > 0.0 { (d[k], d[k - 1]) } else { (100.0 - d[k], 100.0 - d[k - 1]) };
        let turned = before <= 30.0 && now > before;
        let new_signal = seg[k - 1] != seg[k] && last_zone == seg[k];
        if !(now < 70.0 && (turned || new_signal)) { continue; }
        let t = tick(k + 1);
        armed = Some(if dir > 0.0 { (dir, x.h[k] + t, x.l[k] - t) } else { (dir, x.l[k] - t, x.h[k] + t) });
    }
    if let Some(p) = pos { out.push(trade(p, to, x.c[to], "open", true, first)); }
    out
}

/// pdf 118-128: in an established trend (rising swing highs and lows) a limit order at the 0.618 retracement of the latest
/// leg; once price turns back before it, at the 4-day average of the lows moved one day forward (mirror for shorts).
/// Out at the next open after a close beyond 0.618 or through the 7-day average moved 5 days forward.
pub fn trend(x: &Ctx, from: usize, to: usize, n: usize) -> Vec<Trade> {
    let mut out = vec![];
    let (mut lows, mut highs): (Vec<usize>, Vec<usize>) = (vec![], vec![]); // confirmed swing bars
    let mut order: Option<(f64, f64, f64, usize)> = None; // direction, level, 0.618 point, swing the leg starts from
    let mut pos: Option<(f64, usize, f64, f64)> = None; // direction, entry bar, price, 0.618 point
    let mut leave: Option<&str> = None;
    let mut used = (0.0, 0);
    // close against the average: 7 closes ending 5 bars back
    let side = |k: usize| x.c[k] - x.c[k - 11..=k - 5].iter().sum::<f64>() / 7.0;
    for k in 0..=to {
        if let (Some((d, e, px, _)), Some(why)) = (pos, leave) {
            let mut t = day_trade(d, e, px, k, x.o[k], why, "limit", false);
            t.signal_i = k - 1;
            out.push(t);
            (pos, leave) = (None, None);
        }
        if let Some((d, level, fep, j)) = order.take() {
            if d * ((if d > 0.0 { x.l[k] } else { x.h[k] }) - level) <= 1e-9 { // an average of prices can miss an exact touch by rounding
                let px = if d * (x.o[k] - level) <= 0.0 { x.o[k] } else { level };
                pos = Some((d, k, px, fep));
                used = (d, j);
            }
        }
        if let Some((d, _, _, fep)) = pos {
            if d * (x.c[k] - fep) < 0.0 { leave = Some("close beyond 0.618") }
            else if k >= 12 && d * side(k) < 0.0 && d * side(k - 1) >= 0.0 { leave = Some("close through the average") }
        }
        if k >= 2 * n {
            let m = k - n;
            if (m - n..m).all(|i| x.l[m] < x.l[i]) && (m + 1..=k).all(|i| x.l[m] <= x.l[i]) { lows.push(m) }
            if (m - n..m).all(|i| x.h[m] > x.h[i]) && (m + 1..=k).all(|i| x.h[m] >= x.h[i]) { highs.push(m) }
        }
        if pos.is_some() || k + 1 < from.max(4) || k >= to || lows.len() < 2 || highs.len() < 2 { continue; }
        let (l1, l0) = (lows[lows.len() - 1], lows[lows.len() - 2]);
        let (h1, h0) = (highs[highs.len() - 1], highs[highs.len() - 2]);
        let d = if x.l[l1] > x.l[l0] && x.h[h1] > x.h[h0] { 1.0 } else if x.l[l1] < x.l[l0] && x.h[h1] < x.h[h0] { -1.0 } else { continue };
        let (j, start, far): (usize, f64, &[f64]) = if d > 0.0 { (l1, x.l[l1], &x.h) } else { (h1, x.h[h1], &x.l) };
        if used == (d, j) { continue; }
        let e = (j + 1..=k).fold(j, |a, i| if d * (far[i] - far[a]) > 0.0 { i } else { a });
        if e == j { continue; }
        let ext = far[e];
        let fep = ext - 0.618 * (ext - start);
        if (e..=k).any(|i| d * (x.c[i] - fep) < 0.0) { continue; }
        let turned = (e + 1..=k).any(|i| d * (far[i] - far[i - 1]) > 0.0);
        let aep = (k - 3..=k).map(|i| if d > 0.0 { x.l[i] } else { x.h[i] }).sum::<f64>() / 4.0;
        let level = if turned && d * (aep - fep) > 0.0 && d * (ext - aep) > 0.0 { aep } else { fep };
        order = Some((d, level, fep, j));
    }
    if let Some((d, e, px, _)) = pos {
        let mut t = day_trade(d, e, px, to, x.c[to], "open", "limit", true);
        t.signal_i = to;
        out.push(t);
    }
    out
}

/// pdf 19-38: the range is fixed when 21 bars have two swings; a close .236 of that height outside is a breakout.
/// Back into the range on attempts 1-3 exits at once and widens the range; from the fourth the stop is the .618
/// retracement. Objective B - A + C of the last swing (1.618 times the leg if already passed).
pub fn envelope(x: &Ctx, from: usize, to: usize, tick: &dyn Fn(usize) -> f64, at_line: bool, on: bool) -> Vec<Trade> {
    struct Range { hi: f64, lo: f64, h: f64, up: u32, down: u32 }
    struct P { d: f64, e: usize, px: f64, stop: f64, target: Option<f64>, far: f64, attempt: u32, day: Day }
    let mut out = vec![];
    let mut range: Option<Range> = None;
    let mut pos: Option<P> = None;
    let mut since = from; // first bar a new range may use
    let (mut lows, mut highs): (Vec<usize>, Vec<usize>) = (vec![], vec![]); // confirmed 3-bar swing bars
    let trade = |p: &P, k: usize, v: f64, why: &str, open: bool| {
        let mut t = day_trade(p.d, p.e, p.px, k, v, why, if at_line { "stop" } else { "close" }, open);
        t.signal_i = k;
        mark(&mut t, p.day);
        t
    };
    // B - A + C of the last swing in direction d, if it lies beyond the entry price
    let target = |d: f64, px: f64, lows: &[usize], highs: &[usize]| -> Option<f64> {
        let (with, against) = if d > 0.0 { (lows, highs) } else { (highs, lows) };
        let at = |i: usize, trough: bool| if trough == (d > 0.0) { x.l[i] } else { x.h[i] };
        let c = *with.last()?;
        let b = *against.iter().rev().find(|&&i| i < c)?;
        let a = *with.iter().rev().find(|&&i| i < b)?;
        let leg = at(b, false) - at(a, true);
        if d * leg <= 0.0 { return None; }
        [1.0, 1.618].iter().map(|f| at(c, true) + f * leg).find(|&v| d * (v - px) > 0.0)
    };
    let stop_for = |d: f64, r: &Range, attempt: u32, t: f64| match (attempt, d > 0.0) {
        (1..=3, true) => r.hi, (1..=3, false) => r.lo,
        (_, true) => r.hi - 0.618 * (r.hi - r.lo) - t, (_, false) => r.lo + 0.618 * (r.hi - r.lo) + t,
    };
    for k in from..=to {
        if let Some(p) = pos.as_mut() {
            p.far = if p.d > 0.0 { p.far.max(x.h[k]) } else { p.far.min(x.l[k]) };
            let (worst, best) = if p.d > 0.0 { (x.l[k], x.h[k]) } else { (x.h[k], x.l[k]) };
            let d = p.d;
            let exit = if d * (x.o[k] - p.stop) <= 0.0 { Some((x.o[k], false, "stop (gap)")) }
                else if d * (worst - p.stop) <= 0.0 { Some((p.stop, false, if p.attempt < 4 { "back into the range" } else { "stop at 0.618" })) }
                else if let Some(v) = p.target.filter(|&v| d * (best - v) >= 0.0) { Some((if d * (x.o[k] - v) >= 0.0 { x.o[k] } else { v }, true, "objective")) }
                else { None };
            if let Some((v, done, why)) = exit {
                out.push(trade(p, k, v, why, false));
                match range.as_mut() {
                    Some(r) if !done && p.attempt < 4 => if d > 0.0 { r.hi = r.hi.max(p.far) } else { r.lo = r.lo.min(p.far) },
                    _ => { range = None; since = k + 1; }
                }
                pos = None;
            }
        }
        if k >= 6 {
            let m = k - 3;
            if (m - 3..m).all(|i| x.l[m] < x.l[i]) && (m + 1..=k).all(|i| x.l[m] <= x.l[i]) { lows.push(m) }
            if (m - 3..m).all(|i| x.h[m] > x.h[i]) && (m + 1..=k).all(|i| x.h[m] >= x.h[i]) { highs.push(m) }
        }
        let mut broke = None; // direction and price of a new breakout on this bar
        if let Some(r) = range.as_mut() {
            let (up, down) = (r.hi + 0.236 * r.h, r.lo - 0.236 * r.h);
            if at_line && pos.is_none() {
                let (u, d) = (x.h[k] >= up, x.l[k] <= down);
                if u != d { broke = Some(if u { (1.0, x.o[k].max(up)) } else { (-1.0, x.o[k].min(down)) }) }
            } else if !at_line {
                if x.c[k] >= up { broke = Some((1.0, x.c[k])) } else if x.c[k] <= down { broke = Some((-1.0, x.c[k])) }
            }
        }
        if let Some((d, level)) = broke {
            if pos.as_ref().map_or(true, |p| p.d != d) {
                if let Some(p) = pos.take() { out.push(trade(&p, k, x.c[k], "breakout of the other side", false)); }
                let r = range.as_mut().unwrap();
                let attempt = { let n = if d > 0.0 { &mut r.up } else { &mut r.down }; *n += 1; *n };
                let stop = stop_for(d, r, attempt, tick(k.max(1)));
                let mut p = P { d, e: k, px: level, stop, target: None, far: if d > 0.0 { x.h[k] } else { x.l[k] }, attempt, day: Day::Plain };
                if at_line {
                    let line = if d > 0.0 { r.hi + 0.236 * r.h } else { r.lo - 0.236 * r.h };
                    let (px, hit, day) = super::jrtnt3::same_day(x, k, d, line, stop, on);
                    (p.px, p.day) = (px, day);
                    p.target = target(d, px, &lows, &highs);
                    match hit { Some(v) => out.push(trade(&p, k, v, "back into the range", false)), None => pos = Some(p) }
                } else {
                    p.target = target(d, level, &lows, &highs);
                    pos = Some(p);
                }
            }
        }
        if range.is_none() && pos.is_none() && k + 1 >= since + 21 {
            let s = k - 20;
            let hi = x.h[s..=k].iter().fold(f64::MIN, |a, &b| a.max(b));
            let lo = x.l[s..=k].iter().fold(f64::MAX, |a, &b| a.min(b));
            let above: Vec<bool> = x.c[s..=k].iter().filter(|&&c| c != (hi + lo) / 2.0).map(|&c| c > (hi + lo) / 2.0).collect();
            if above.windows(2).filter(|w| w[0] != w[1]).count() >= 2 { range = Some(Range { hi, lo, h: hi - lo, up: 0, down: 0 }) }
        }
    }
    if let Some(p) = pos { out.push(trade(&p, to, x.c[to], "open", true)); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rows(v: &[(f64, f64, f64, f64)]) -> Vec<crate::Row> {
        v.iter().enumerate().map(|(i, &(o, h, l, c))| crate::Row { ticker: "SPY".into(), date: format!("2020-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: None }).collect()
    }
    fn t(v: &Trade) -> (f64, usize, f64, usize, f64, usize) { (v.dir, v.legs[0].i, v.legs[0].px, v.exit_i, v.exit_px, v.signal_i) }

    #[test]
    fn double_cross_needs_a_steep_run_and_a_quick_return() {
        let flat = |c: &[f64]| rows(&c.iter().map(|&c| (c, c + 1., c - 1., c)).collect::<Vec<_>>());
        // rising (closes 5..=9 above), down through at 10, back up at 11: long at 12, out after the close below at 13
        let r = flat(&[10., 11., 12., 13., 14., 15., 16., 17., 18., 19., 12., 25., 26., 5., 6.]);
        let v = double_cross(&Ctx::new(&r, &r, &[]), 0, 14);
        assert_eq!(v.iter().map(t).collect::<Vec<_>>(), vec![(1.0, 12, 26., 14, 6., 13)]);
        // back up only 4 bars after the break: no trade
        let r = flat(&[10., 11., 12., 13., 14., 15., 16., 17., 18., 19., 12., 11., 10., 9., 30., 31.]);
        assert!(double_cross(&Ctx::new(&r, &r, &[]), 0, 15).is_empty());
    }

    #[test]
    fn second_side_skips_the_first_breakout() {
        let q = (10., 10.5, 9.5, 10.);
        let r = rows(&[(10., 11., 9., 10.), q, q, q, q, (10., 12., 9.8, 11.5), (11., 11., 8., 8.2), (8.2, 8.4, 7., 7.5), (7.5, 7.6, 7., 7.2)]);
        let v = second_side(&Ctx::new(&r, &r, &[]), 0, 8, &|_| 0.5, 2);
        assert_eq!(v.iter().map(t).collect::<Vec<_>>(), vec![(-1.0, 6, 8.5, 8, 7.2, 8)]);
    }

    #[test]
    fn inner_envelope_buys_the_way_back_and_leaves_at_the_far_line() {
        // range 100-200 in ten bars: inner lines 114.6 and 185.4, half way 150
        let mut v = vec![(150., 200., 100., 150.); 10];
        v.push((130., 135., 110., 130.)); // bar 11 dips below 114.6
        v.push((120., 130., 112., 125.)); // opens above 115.6: filled at the open
        v.push((130., 160., 128., 155.)); // half way: stop to 128
        v.push((160., 190., 150., 180.)); // far line
        let r = rows(&v);
        let t_ = inner_envelope(&Ctx::new(&r, &r, &[]), 0, 13, &|_| 1.0, false);
        assert_eq!(t_.iter().map(t).collect::<Vec<_>>(), vec![(1.0, 11, 120., 13, 185.4, 13)]);
    }

    #[test]
    fn weekly_segment_follows_the_smoothed_line_and_percent_d_is_a_three_day_mean() {
        // 40 one-day weeks: flat, then rising
        let mut r = rows(&(0..40).map(|i| { let c = if i < 31 { 100. } else { 100. + (i - 30) as f64 }; (c, c + 1., c - 1., c) }).collect::<Vec<_>>());
        for (i, row) in r.iter_mut().enumerate() { row.date = format!("{}-{:02}-{:02}", 2000 + i / 12, i % 12 + 1, 3); }
        let x = Ctx::new(&r, &r, &[]);
        let s = segments(&x, 39);
        assert_eq!((s[28], s[29], s[31], s[39]), (0, 0, 1, 1));
        assert!((percent_d(&x)[10] - 50.0).abs() < 1e-9);
    }

    #[test]
    fn trend_buys_the_retracement_and_scratches_on_a_close_beyond_it() {
        // highs 13, 15 and lows 11, 12 rise; leg 12 to 18, 0.618 point 14.292
        let r = rows(&[(10.5, 11., 10., 10.5), (12.5, 13., 12., 12.5), (11.5, 12., 11., 11.5), (13.5, 15., 13., 14.5), (13., 14., 12., 12.5),
            (15., 18., 14., 17.), (16., 16.5, 14., 15.), (14., 15., 12.5, 13.), (13.5, 14., 13., 13.5)]);
        let v = trend(&Ctx::new(&r, &r, &[]), 0, 8, 1);
        assert_eq!(v.len(), 1);
        let (d, e, px, j, out, s) = t(&v[0]);
        assert_eq!((d, e, j, out, s), (1.0, 6, 8, 13.5, 7));
        assert!((px - 14.292).abs() < 1e-9);
    }

    #[test]
    fn envelope_takes_the_close_beyond_the_line_to_its_objective_or_out_at_the_range() {
        // 24 bars swinging 101..109 (range 100-110, lines 97.64 and 112.36), then a close at 113
        let mut v: Vec<(f64, f64, f64, f64)> = (0..24).map(|i| { let c = [105., 107., 109., 107., 105., 103., 101., 103.][i % 8]; (c, c + 1., c - 1., c) }).collect();
        v.push((111., 113.5, 110.5, 113.));
        let run = |last| { let mut w = v.clone(); w.push(last); let r = rows(&w); envelope(&Ctx::new(&r, &r, &[]), 0, 25, &|_| 0.1, false, false) };
        let a = run((114., 117., 113., 116.));
        assert_eq!((a.len(), a[0].dir, a[0].legs[0].i, a[0].legs[0].px, a[0].exit_i), (1, 1.0, 24, 113., 25));
        assert!((a[0].exit_px - 116.18).abs() < 1e-9); // 1.618 x 10 + 100: the plain 110 is already passed
        let b = run((112., 112.5, 109., 111.));
        assert_eq!((b[0].exit_px, b[0].reason.as_str()), (110., "back into the range"));
    }

    #[test]
    fn both_cards_run_with_their_own_default_params() {
        let r = rows(&[(10., 11., 9., 10.); 12]);
        for id in ["jr_tbtb_double_cross", "jr_tbtb_second_side", "jr_tbtb_inner_envelope", "jr_tbtb_three_test", "jr_tbtb_trend", "jr_tbtb_envelope"] {
            let p = super::super::params(id).unwrap().iter().map(|d| (d.key.into(), d.def)).collect();
            assert!(super::super::run(id, &Ctx::new(&r, &r, &[]), 0, 11, &p).is_some(), "{id}");
        }
    }
}
