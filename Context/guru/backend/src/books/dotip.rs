//! Tom Dorsey, "Dorsey's Trading Tips: A Playbook for Stock Market Success" (Bloomberg Press 2000; catalogue row D051139; book id `dotip`), Ch.1-2 "Building a Foundation: Point and Figure Basics" and the
//! chart patterns (PDF pp.24-47; audit report audit-reads/reports/D051139.md Rule 1, PDF pp.32-40): daily high/low point-and-figure chart, standard box scale (1/4 point from $0 to $5, 1/2 from $5 to $20, 1 from $20 to $100,
//! 2 from $100 to $200, 4 above $200, PDF p.40), 3-box reversal; "An X (up) column exceeds the previous X (up) column. The simplest of all buy signals" (double top); the sell signal is an O column that exceeds the previous
//! O column (double bottom). Lane K3 (19 Dec 2026, TA category, R4 #502). Reference authors/conv-1123/K3/dotip/dotip_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "dotip";
const ID: &str = "dotip_double_top";

const NOTE: &str = "[Declared adaptation (R4 #340/#364) + 4 counted unstated readings (#339/#400)] Printed (PDF pp.32-40): a daily high/low point-and-figure chart on the standard box scale (a quarter point per box up to $5, a half point from $5 to $20, one point from $20 to $100, two points from $100 to $200, four points above $200; the book stresses these changes are not percentages) with the 3-box reversal and at least 3 boxes in a column; buy signal: an X column exceeds the previous X column (a double top, 'the simplest of all buy signals'); sell signal: an O column exceeds (falls below) the previous O column (a double bottom). The book reports 14 signals in the Dow Jones 20 Bond Average since 1992, 11 of them profitable (p.103); the bond average is not in the vault, so that is not compared. Run on the US ETFs in the vault, whose prices are real dollar prices (a fixed dollar scale on split-adjusted stock prices is not read, R4 #166). Unstated: (1) the chart starts with the first close as an X, the box ladder is the table above at each price (a column keeps one box size because boxes are counted on the ladder), and a day is one chart move (a column is extended when the high fills a new box, otherwise the low is tested for a reversal, and mirrored); (2) a signal acts the day a column first passes the previous column of its kind, filled at the price of the first box past it or at the open if it gaps through (a high fills an X box at or above its price, a low fills an O box only at or below its price, D051140 pdf pp.44, 46); (3) long and flat: a buy signal opens a long, a sell signal closes it, shorting on the double bottom is option p.short = 1 (the book also sells short); (4) one unit, no costs, a long open at the end of the data is marked at the last close. The book's second rule (buy the first 3-box reversal up after 18 or more Os straight down, the double bottom as stop), the bullish percent index and the 5-day moving average filters are not coded. The other options come from Jeremy du Plessis, The Definitive Guide to Point and Figure (D016386; R4 #1190), all off by default: percentage boxes, closes only, column averages, the vertical-count target, a second exit chart, the parabolic, the 45-degree line, the band squeeze, a second box size and look-left; his filter by the bullish percent chart is not coded. Readings behind them: fills at the box line (or that close for closes-only and the parabolic turn), with daily high / low every filter sees the current column only up to the signal box and the second box size as it stood at the previous day, the squeeze is judged on the columns before the breakout, the 45-degree line starts one box beyond the extreme so far.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Dorsey point-and-figure: buy when an X column exceeds the previous X column, sell when an O column exceeds the previous O column", group: "Dorsey · Trading Tips", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|Standard scale: \"1/4 point per box from $0 to $5, 1/2 point per box from $5 to $20, 1 point per box from $20 to $100, 2 points per box from $100 to $200, 4 points per box above $200\"; 3-box reversal, daily high and low (PDF pp.32-40)",
            "E|\"An X (up) column exceeds the previous X (up) column. The simplest of all buy signals.\" (p.35, the double top buy signal)",
            "X|The sell signal is an O (down) column that exceeds the previous O column, the double bottom (PDF pp.35-40)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("dotip_double_top", "P&F double top buy / double bottom sell", "standard box scale, 3-box reversal")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("rev", "Reversal in boxes (printed 3)", 3., 1., 6., 1.), p("short", "0 = long and flat; 1 = also sell short on the double bottom", 0., 0., 1., 1.),
        p("box", "Box size in % (du Plessis pp.534-537: 1 = medium term, 0.5 short, 2 longer); 0 = Dorsey's standard dollar scale", 0., 0., 5., 0.1),
        p("data", "0 = daily high / low; 1 = closes only, filled at the signal day's close (du Plessis pp.220, 397)", 0., 0., 1., 1.),
        p("ma", "Exponential average of column mid-points, columns (0 = off; printed 5 with 8, or 13 / 21 alone; du Plessis pp.441, 450)", 0., 0., 50., 1.),
        p("ma_slow", "Long average, columns (8 with ma = 5): buys only while ma is above it, sells only while below; 0 = one average, both X tops above it to buy, both O bottoms below it to sell", 0., 0., 50., 1.),
        p("target", "1 = also take profit at the vertical-count target; dropped if price falls below the count's low (du Plessis p.256). With rr = 3 this is his risk-reward filter (p.287)", 0., 0., 1., 1.),
        p("exit_chart", "Leave on the first opposite column of a second log chart: 1 = 2 % x 5, 2 = 3.3 % x 3 (du Plessis p.366)", 0., 0., 2., 1.),
        p("fast_turn", "With ma: once the short average turns against the trade, any opposite double signal closes it (du Plessis p.449)", 0., 0., 1., 1.),
        p("sar", "Parabolic 0.02 on column highs and lows: 1 = take signals only in its direction, 2 = act when it turns, at that day's close (du Plessis pp.454-455)", 0., 0., 2., 1.),
        p("line45", "1 = open a short only below the rising 45-degree line, a long only above the falling one (du Plessis p.461)", 0., 0., 1., 1.),
        p("squeeze", "Enter only out of the narrowest Bollinger bands so far, this many columns, 2 standard deviations (printed 13, du Plessis p.465; 0 = off)", 0., 0., 50., 1.),
        p("horizon2", "Box size in % of a second chart that must also be on the same signal to enter (printed 0.5 with 1, du Plessis pp.534-535; 0 = off)", 0., 0., 5., 0.1),
        p("look_left", "Enter only on the break of every column top (bottom) this many columns back, not only the previous one (du Plessis pp.162-164; 0 = off)", 0., 0., 50., 1.),
        p("pullback", "1 = buy the first pullback after a signal instead of the breakout (pp.101-102, 120-121)", 0., 0., 1., 1.),
        p("poles", "1 = high pole warning also sells, low pole warning also buys (pp.99-103)", 0., 0., 1., 1.),
        p("rr", "Enter only if the vertical-count reward is at least this many times the risk to the last bottom (pp.134-137 print 2; 0 = off; with pullback = 1 it is judged at the breakout price, not the pullback fill)", 0., 0., 10., 0.5),
        p("thirds", "1 = sell a third at +30 % and a third at +50 % (pp.152, 156; applied to shorts too, though p.152 speaks of owned stock)", 0., 0., 1., 1.)])
}

/// the box index on the standard ladder: quarter point to $5 (20 boxes), half point to $20 (30), one point to $100 (80), two points to $200 (50), four points above
pub(crate) fn level(p: f64) -> i64 {
    if p < 5. { (p / 0.25 + 1e-9).floor() as i64 }
    else if p < 20. { 20 + ((p - 5.) / 0.5 + 1e-9).floor() as i64 }
    else if p < 100. { 50 + ((p - 20.) + 1e-9).floor() as i64 }
    else if p < 200. { 130 + ((p - 100.) / 2. + 1e-9).floor() as i64 }
    else { 180 + ((p - 200.) / 4. + 1e-9).floor() as i64 }
}
/// box reached by a low: the smallest box whose price is at or above it (a low of 28.875 reads as 29, D051140 pdf pp.44, 46; R4 #1051)
pub(crate) fn level_low(p: f64) -> i64 { let k = level(p); if price_of(k) < p - 1e-9 { k + 1 } else { k } }
/// the lower edge price of a box index
pub(crate) fn price_of(k: i64) -> f64 {
    if k < 20 { k as f64 * 0.25 } else if k < 50 { 5. + (k - 20) as f64 * 0.5 } else if k < 130 { 20. + (k - 50) as f64 } else if k < 180 { 100. + (k - 130) as f64 * 2. } else { 200. + (k - 180) as f64 * 4. }
}

/// A second log chart kept beside the main one.
struct Chart { step: f64, rev: i64, cols: Vec<(bool, i64, i64)>, signal: f64 }
impl Chart {
    fn new(step: f64, rev: i64, start: f64) -> Chart { let k = (start.ln() / step + 1e-9).floor() as i64; Chart { step, rev, cols: vec![(true, k, k)], signal: 0. } }
    /// Plot a day; `signal` becomes the side of the last double signal. Returns (new column is X, its reversal price).
    fn add(&mut self, (hi, lo): (f64, f64)) -> Option<(bool, f64)> {
        let (hb, lb) = ((hi.ln() / self.step + 1e-9).floor() as i64, (lo.ln() / self.step - 1e-9).ceil() as i64);
        let cur = self.cols.last_mut()?;
        let mut turned = None;
        if cur.0 {
            if hb > cur.2 { cur.2 = hb; } else if lb <= cur.2 - self.rev { let c = (false, lb, cur.2 - 1); turned = Some((false, cur.2 - self.rev)); self.cols.push(c); }
        } else if lb < cur.1 { cur.1 = lb; } else if hb >= cur.1 + self.rev { let c = (true, cur.1 + 1, hb); turned = Some((true, cur.1 + self.rev)); self.cols.push(c); }
        let n = self.cols.len();
        if n >= 3 {
            let (c, prev) = (self.cols[n - 1], self.cols[n - 3]);
            if c.0 && c.2 > prev.2 { self.signal = 1.; } else if !c.0 && c.1 < prev.1 { self.signal = -1.; }
        }
        turned.map(|(up, k)| (up, (k as f64 * self.step).exp()))
    }
}

/// Wilder's parabolic (step 0.02, cap 0.2) over (high, low) columns: the side it is on at the last one, 0 before two.
fn parabolic(mut bars: impl Iterator<Item = (f64, f64)>) -> f64 {
    let Some((mut h1, mut l1)) = bars.next() else { return 0. };
    let (mut side, mut stop, mut ext, mut af) = (0., 0., 0., 0.02);
    for (h, l) in bars {
        if side == 0. {
            side = if h > h1 { 1. } else { -1. };
            (stop, ext) = if side > 0. { (l1, h) } else { (h1, l) };
        } else if (side > 0. && l < stop) || (side < 0. && h > stop) {
            side = -side; stop = ext; ext = if side > 0. { h } else { l }; af = 0.02;
        } else {
            if (side > 0. && h > ext) || (side < 0. && l < ext) { ext = if side > 0. { h } else { l }; af = f64::min(af + 0.02, 0.2); }
            stop += af * (ext - stop);
            stop = if side > 0. { stop.min(l).min(l1) } else { stop.max(h).max(h1) };
        }
        (h1, l1) = (h, l);
    }
    side
}

/// Are the bands of the last `len` column mid-points (in boxes) as narrow as any before?
fn squeezed(cols: &[(bool, i64, i64)], len: usize) -> bool {
    let mid: Vec<f64> = cols.iter().map(|c| (c.1 + c.2) as f64 / 2.).collect();
    let width = |w: &[f64]| { let m = w.iter().sum::<f64>() / w.len() as f64; (w.iter().map(|v| (v - m).powi(2)).sum::<f64>() / w.len() as f64).sqrt() };
    let mut all = mid.windows(len).map(width);
    let Some(last) = all.next_back() else { return false };
    all.all(|w| last <= w + 1e-9)
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let rev = p.get("rev").copied().unwrap_or(3.).round().max(1.) as i64;
    let on = |k: &str| p.get(k).copied().unwrap_or(0.) >= 0.5;
    let (short, pullback, poles, thirds) = (on("short"), on("pullback"), on("poles"), on("thirds"));
    let rr = p.get("rr").copied().unwrap_or(0.);
    let close = on("data");
    let num = |k: &str| p.get(k).copied().unwrap_or(0.);
    let (target, fast_turn, line45) = (on("target"), on("fast_turn"), on("line45"));
    let (sar, squeeze, look_left) = (num("sar").round() as i64, num("squeeze").round() as usize, num("look_left").round() as usize);
    let second = |pct: f64, rev: i64| (pct > 0.).then(|| Chart::new((1. + pct / 100.).ln(), rev, x.c[from]));
    let mut far = match num("exit_chart").round() as i64 { 1 => second(2., 5), 2 => second(3.3, 3), _ => None };
    let mut near = second(num("horizon2"), 3);
    let mut goal: Option<(f64, f64)> = None; // vertical-count target and the price that cancels it
    let mut sar_was = 0.;
    let (ma, ma_slow) = (p.get("ma").copied().unwrap_or(0.), p.get("ma_slow").copied().unwrap_or(0.));
    // percentage boxes are equal steps of the log price, counted from 1.00
    let step = (1. + p.get("box").copied().unwrap_or(0.).max(0.) / 100.).ln();
    let price_of = |k: i64| if step > 0. { (k as f64 * step).exp() } else { price_of(k) };
    let level = |p: f64| if step > 0. { (p.ln() / step + 1e-9).floor() as i64 } else { level(p) };
    let level_low = |p: f64| { let k = level(p); if price_of(k) < p - 1e-9 { k + 1 } else { k } };
    let data = |i: usize| if close { (x.c[i], x.c[i]) } else { (x.h[i], x.l[i]) };
    let mut armed = 0.0; // pullback: direction of the signal still waiting for its pullback
    let mut base = [0, 0]; // columns of the last sell / buy signal: where the vertical count of the next long / short starts
    // columns: (up, lo, hi)
    let mut cols: Vec<(bool, i64, i64)> = vec![(true, level(x.c[from]), level(x.c[from]))];
    let mut pos: Option<(f64, usize, f64)> = None;
    let mut out: Vec<Trade> = Vec::new();
    let mk = |d: f64, e: usize, epx: f64, t: usize, tpx: f64, why: &str, open: bool| Trade { dir: d, legs: vec![Leg { i: e, px: epx, w: 1.0 }], exit_i: t, exit_px: tpx, reason: why.into(), entry_kind: "stop", signal_i: e, open, exits: vec![] };
    for i in from + 1..=to {
        let (hb, lb) = (level(data(i).0), level_low(data(i).1));
        let buy_at = |line: f64| if close { x.c[i] } else { x.o[i].max(line) };
        let sell_at = |line: f64| if close { x.c[i] } else { x.o[i].min(line) };
        let n0 = cols.len();
        let (old_hi, old_lo) = (cols[n0 - 1].2, cols[n0 - 1].1);
        let mut created = false;
        let cur = &mut cols[n0 - 1];
        if cur.0 {
            if hb > cur.2 { cur.2 = hb; } else if lb <= cur.2 - rev { let c = (false, lb, cur.2 - 1); cols.push(c); created = true; }
        } else if lb < cur.1 { cur.1 = lb; } else if hb >= cur.1 + rev { let c = (true, cur.1 + 1, hb); cols.push(c); created = true; }
        let n = cols.len();
        let cur = cols[n - 1];
        // the resting order at the 3-box reversal fills before anything later that day can happen
        if created && armed != 0. && cur.0 == (armed < 0.) && pos.is_none() {
            let px = if armed > 0. { sell_at(price_of(cur.2 + 1 - rev)) } else { buy_at(price_of(cur.1 - 1 + rev)) };
            pos = Some((armed, i, px));
            armed = 0.;
        }
        let turned = far.as_mut().and_then(|c| c.add(data(i)));
        // high/low: today's whole range can come after the fill, so the second chart is read as it stood yesterday
        let was = near.as_ref().map(|c| c.signal);
        if let Some(c) = near.as_mut() { c.add(data(i)); }
        let second_side = if close { near.as_ref().map(|c| c.signal) } else { was };
        if let Some((pd, e, epx)) = pos {
            if i > e {
                if let Some((at, cancel)) = goal {
                    let (hi, lo) = data(i);
                    if pd * ((if pd > 0. { hi } else { lo }) - at) >= 0. {
                        let px = if pd > 0. { buy_at(at) } else { sell_at(at) };
                        out.push(mk(pd, e, epx, i, px, "vertical count target", false)); pos = None; goal = None;
                    } else if pd * ((if pd > 0. { lo } else { hi }) - cancel) < 0. { goal = None; }
                }
                if let (Some((pd, e, epx)), Some((up, at))) = (pos, turned) {
                    if up != (pd > 0.) { out.push(mk(pd, e, epx, i, if pd > 0. { sell_at(at) } else { buy_at(at) }, "second chart turned", false)); pos = None; goal = None; }
                }
            }
        }
        let prev_same = (0..n - 1).rev().find(|&k| cols[k].0 == cols[n - 1].0);
        let Some(ps) = prev_same else { continue };
        let mut signal: Option<(f64, f64, &str, i64)> = None; // direction, price, reason, signal box
        // look left: an entry must pass every column of that side within the window, an exit only the previous one
        let wide = |up: bool| if look_left == 0 || matches!(pos, Some((pd, _, _)) if (pd > 0.) != up) { ps } else {
            let c = (n - 1).saturating_sub(look_left)..n - 1;
            let same = c.filter(|&k| cols[k].0 == up);
            (if up { same.max_by_key(|&k| cols[k].2) } else { same.min_by_key(|&k| cols[k].1) }).unwrap_or(ps)
        };
        let (pb, psl) = (wide(true), wide(false));
        if cur.0 && cur.2 > cols[pb].2 && (created || old_hi <= cols[pb].2) {
            // buy signal: the current X column passes the previous X column's top
            signal = Some((1., buy_at(price_of(cols[pb].2 + 1)), "double top buy signal", cols[pb].2 + 1));
        } else if !cur.0 && cur.1 < cols[psl].1 && (created || old_lo >= cols[psl].1) {
            // first box below the passed one
            signal = Some((-1., sell_at(price_of(cols[psl].1 - 1)), "double bottom sell signal", cols[psl].1 - 1));
        }
        if poles && signal.is_none() && n >= 4 {
            // a column that beat the one before by 3+ boxes, then more than half of it given back
            let (pole, before) = (cols[n - 2], cols[n - 4]);
            let half = (pole.2 - pole.1 + 1) / 2 + 1;
            if !cur.0 && pole.2 >= before.2 + 3 {
                let at = pole.2 - half;
                if cur.1 <= at && (created || old_lo > at) { signal = Some((-1., sell_at(price_of(at)), "high pole warning", at)); }
            } else if cur.0 && pole.1 <= before.1 - 3 {
                let at = pole.1 + half;
                if cur.2 >= at && (created || old_hi < at) { signal = Some((1., buy_at(price_of(at)), "low pole warning", at)); }
            }
        }
        let turn = if sar > 0 { parabolic(cols.iter().map(|c| (price_of(c.2), price_of(c.1)))) } else { 0. };
        if sar == 2 {
            signal = (sar_was != 0. && turn != sar_was).then(|| (turn, x.c[i], "parabolic turn", if turn > 0. { cur.2 } else { cur.1 }));
        }
        sar_was = turn;
        let Some((d, px, why, at_box)) = signal else { continue };
        // the filters see the current column as it stood at the signal box (closes only: the whole day is that box's close)
        let mut seen = cols.clone();
        if !close { if d > 0. { seen[n - 1].2 = at_box; } else { seen[n - 1].1 = at_box; } }
        let (cols, cur) = (&seen, seen[n - 1]);
        if sar == 1 && d != parabolic(cols.iter().map(|c| (price_of(c.2), price_of(c.1)))) { continue; }
        if ma > 0. {
            let ema_to = |len: f64, m: usize| { let a = 2. / (len + 1.); let mid = |c: &(bool, i64, i64)| (price_of(c.1) + price_of(c.2)) / 2.; cols[1..m].iter().fold(mid(&cols[0]), |e, c| e + a * (mid(c) - e)) };
            let ema = |len: f64| ema_to(len, n);
            let fast = ema(ma);
            let edge = |k: usize| price_of(if d > 0. { cols[k].2 } else { cols[k].1 });
            let ok = if ma_slow > 0. { d * (fast - ema(ma_slow)) > 0. } else { d * (edge(n - 1) - fast) > 0. && d * (edge(ps) - fast) > 0. };
            // fast turn: the short average has turned against the open trade
            let released = fast_turn && matches!(pos, Some((pd, _, _)) if pd != d && d * (fast - ema_to(ma, n - 1)) > 0.);
            if !ok && !released { continue; }
        }
        armed = 0.;
        base[(d > 0.) as usize] = n - 1;
        if let Some((pd, e, epx)) = pos { if pd != d { out.push(mk(pd, e, epx, i, px, why, false)); pos = None; goal = None; } }
        if pos.is_some() || (d < 0. && !short) { continue; }
        if line45 {
            // one box per column from the box beyond the extreme so far
            let k = if d < 0. { (0..n).min_by_key(|&k| cols[k].1) } else { (0..n).max_by_key(|&k| cols[k].2) }.unwrap_or(0);
            let line = if d < 0. { cols[k].1 - 1 + (n - 1 - k) as i64 } else { cols[k].2 + 1 - (n - 1 - k) as i64 };
            if (d < 0. && cur.1 > line) || (d > 0. && cur.2 < line) { continue; }
        }
        if squeeze > 1 && !squeezed(&cols[..n - 1], squeeze) { continue; }
        if second_side.is_some_and(|side| side != d) { continue; }
        goal = None;
        if rr > 0. || target {
            // vertical count: 3 x the boxes of the first column off the base's extreme; risk to the last opposite column
            let ends = (base[(d < 0.) as usize]..n - 1).filter(|&k| cols[k].0 == (d < 0.));
            let k = if d > 0. { ends.min_by_key(|&k| cols[k].1) } else { ends.max_by_key(|&k| cols[k].2) };
            if let Some(k) = k {
                let count = 3 * (cols[k + 1].2 - cols[k + 1].1 + 1);
                let at = price_of(if d > 0. { cols[k].1 + count } else { if step > 0. { cols[k].2 - count } else { (cols[k].2 - count).max(0) } });
                let stop = price_of(if d > 0. { cols[n - 2].1 - 1 } else { cols[n - 2].2 + 1 });
                if rr > 0. && d * (at - px) < rr * d * (px - stop) { continue; }
                // a target already behind the fill is no target
                if target && d * (at - px) > 0. { goal = Some((at, price_of(if d > 0. { cols[k].1 } else { cols[k].2 }))); }
            } else if rr > 0. { continue; }
        }
        if pullback { armed = d; } else { pos = Some((d, i, px)); }
    }
    if let Some((d, e, epx)) = pos { out.push(mk(d, e, epx, to, x.c[to], "open", true)); }
    if thirds {
        for t in &mut out {
            let (d, e, px) = (t.dir, t.legs[0].i, t.legs[0].px);
            let mut pieces = Vec::new();
            for gain in [0.3, 0.5] {
                let at = px * (1. + d * gain);
                // only bars before the exit bar: the order of the two inside one day is not known
                if let Some(j) = (e + 1..t.exit_i).find(|&j| if d > 0. { x.h[j] >= at } else { x.l[j] <= at }) {
                    pieces.push((j, if d > 0. { x.o[j].max(at) } else { x.o[j].min(at) }, 1. / 3.));
                }
            }
            if pieces.is_empty() { continue; }
            pieces.push((t.exit_i, t.exit_px, 1. - pieces.len() as f64 / 3.));
            t.exit_px = pieces.iter().map(|q| q.1 * q.2).sum();
            t.exits = pieces;
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn parabolic_squeeze_and_second_chart() {
        assert_eq!(parabolic([(2., 1.), (3., 2.), (4., 3.)].into_iter()), 1.);
        assert_eq!(parabolic([(2., 1.), (3., 2.), (4., 3.), (3., 0.5)].into_iter()), -1.);
        let c = |lo, hi| (true, lo, hi);
        assert!(squeezed(&[c(0, 8), c(2, 2), c(2, 2), c(2, 2)], 2));
        assert!(!squeezed(&[c(0, 0), c(0, 0), c(5, 9)], 2));
        let mut ch = Chart::new(1.01f64.ln(), 3, 100.);
        for v in [105., 101., 107.] { ch.add((v, v)); }
        assert_eq!(ch.signal, 1.);
    }
    #[test]
    fn the_standard_scale_ladder() {
        assert_eq!((level(4.99), level(5.0), level(19.99), level(20.0), level(99.99), level(100.0), level(199.99), level(200.0), level(204.0)), (19, 20, 49, 50, 129, 130, 179, 180, 181));
        for k in [0, 19, 20, 49, 50, 129, 130, 179, 180, 200] { assert_eq!(level(price_of(k)), k); }
    }
    #[test]
    fn a_double_top_buys_and_a_double_bottom_sells() {
        // $20-$100 band, one point per box. Day highs and lows in dollars: X 50-55, O 52-54 (low 52 = 55-3), X 53-56 (high 56 passes the previous top 55: buy at the line 56.00),
        // O 53-55 (low 53 = 56-3), X back 54-55 (does not pass 56), O down to 51 (passes the previous O low 52: double bottom sell at 51.00)
        let days: [(f64, f64); 7] = [(50.5, 50.2), (55.5, 50.2), (54.9, 52.0), (56.5, 53.2), (55.9, 53.0), (55.2, 54.1), (54.9, 51.0)];
        let r: Vec<Row> = days.iter().enumerate().map(|(i, (h, l))| Row { ticker: "T".into(), date: format!("2000-01-{:02}", i + 3), open: (*h + *l) / 2.0, high: *h, low: *l, close: *h - 0.1, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1, "{:?}", t.iter().map(|t| (t.legs[0].i, t.exit_i, t.legs[0].px, t.exit_px)).collect::<Vec<_>>());
        assert_eq!((t[0].legs[0].i, t[0].exit_i), (3, 6));
        assert!((t[0].legs[0].px - 56.0).abs() < 1e-9 && (t[0].exit_px - 51.0).abs() < 1e-9);
        // Dorsey's own readings: a low of 28.875 is 29; from a top of 50 the low must reach 47 (pdf pp.44, 46)
        assert_eq!((price_of(level_low(28.875)), price_of(level_low(47.5)), price_of(level_low(47.0)), price_of(level(28.875))), (29.0, 48.0, 47.0, 28.0));
        assert!(run("x", &x, 0, 3, &Params::new()).is_none());
        // pullback: bought when the next O column reaches the 3-box reversal, at 53
        let t = run(ID, &x, 0, r.len() - 1, &Params::from([("pullback".into(), 1.0)])).unwrap();
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i), (4, 53.0, 6));
    }
    #[test]
    fn percentage_boxes_on_closes() {
        // 1 % boxes: 100 = box 462, 105 = 467, 101 = 463 (reversal), 104 = 466, 107 = 469 passes the last X column: bought at that close
        let r: Vec<Row> = [100., 105., 101., 104., 107.].iter().enumerate().map(|(i, c)| Row { ticker: "T".into(), date: format!("2000-01-{:02}", i + 3), open: *c, high: c + 10., low: c - 10., close: *c, volume: None }).collect();
        let t = run(ID, &Ctx::new(&r, &r, &[]), 0, 4, &Params::from([("box".into(), 1.), ("data".into(), 1.)])).unwrap();
        assert_eq!((t.len(), t[0].legs[0].i, t[0].legs[0].px, t[0].open), (1, 4, 107., true));
    }
    #[test]
    fn column_averages_filter_signals() {
        // the same closes as percentage_boxes_on_closes: both X tops are above a 20-column average; a pair buys only with the short one above the long
        let r: Vec<Row> = [100., 105., 101., 104., 107.].iter().enumerate().map(|(i, c)| Row { ticker: "T".into(), date: format!("2000-01-{:02}", i + 3), open: *c, high: *c, low: *c, close: *c, volume: None }).collect();
        let go = |ma: f64, slow: f64| run(ID, &Ctx::new(&r, &r, &[]), 0, 4, &Params::from([("box".into(), 1.), ("data".into(), 1.), ("ma".into(), ma), ("ma_slow".into(), slow)])).unwrap().len();
        assert_eq!(go(20., 0.), 1);
        assert_eq!((go(1., 20.), go(20., 1.)), (1, 0));
    }
    #[test]
    fn a_filter_does_not_see_past_the_signal_box() {
        // the buy is at 56; the day runs on to 199, which would lift the 1-column average over the 50-column one
        let days = [(90.0, 89.5), (89.0, 40.0), (55.0, 45.0), (54.0, 50.0), (199.0, 52.0)];
        let r: Vec<Row> = days.iter().enumerate().map(|(i, (h, l))| Row { ticker: "T".into(), date: format!("2000-01-{:02}", i + 3), open: 53., high: *h, low: *l, close: *h - 0.1, volume: None }).collect();
        let go = |p: Params| run(ID, &Ctx::new(&r, &r, &[]), 0, 4, &p).unwrap().len();
        assert_eq!(go(Params::new()), 1);
        assert_eq!(go(Params::from([("ma".into(), 1.), ("ma_slow".into(), 50.)])), 0);
    }
    #[test]
    fn the_double_top_options() {
        let go = |days: &[(f64, f64)], opt: &str, v: f64| {
            let r: Vec<Row> = days.iter().enumerate().map(|(i, (h, l))| Row { ticker: "T".into(), date: format!("2000-01-{:02}", i + 3), open: (*h + *l) / 2.0, high: *h, low: *l, close: *h - 0.1, volume: None }).collect();
            run(ID, &Ctx::new(&r, &r, &[]), 0, r.len() - 1, &Params::from([(opt.to_string(), v)])).unwrap()
        };
        // X from 53 to 60 (5 boxes over the last top), back to 55: more than half given back
        let pole = [(50.5, 50.2), (55.5, 50.2), (54.9, 52.0), (60.5, 53.2), (59.0, 55.0)];
        let t = go(&pole, "poles", 1.);
        assert_eq!((t[0].exit_i, t[0].exit_px, t[0].open), (4, 55.0, false));
        assert!(go(&pole, "poles", 0.)[0].open);
        assert!(go(&pole, "rr", 10.).is_empty());
        // bought at 56, a third out at the open above +30 %, a third at +50 %
        let t = go(&[(50.5, 50.2), (55.5, 50.2), (54.9, 52.0), (56.5, 53.2), (90.0, 60.0), (80.0, 70.0)], "thirds", 1.);
        assert_eq!(t[0].exits.iter().map(|q| (q.0, q.1)).collect::<Vec<_>>(), vec![(4, 75.0), (4, 84.0), (5, t[0].exits[2].1)]);
    }
}
