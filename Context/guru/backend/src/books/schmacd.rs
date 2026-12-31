//! Sammy Chua, "Sammy Chua's Day Trade Your Way to Financial Freedom" (Wiley 2005), chapter 9 "Spotting Trends", MACD crossover
//! (printed pp.158-159, PDF pp.167-168; backtest of the same rule Fig. 6.1, p.63); research share Trading Knowledge; catalogue book
//! D041863, audit report authors/catalog-1214/audit-reads/reports/D041863.md. Book id `schmacd`. Lane K2 (catalogue 1214, 16 Dec 2026).
//! Independent check authors/catalog-1214/K2w/schmacd_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;

pub const REVIEWED: &[&str] = &["schmacd_x", "schmacd_sr_break", "schmacd_123",
    "schmacd_line_pullback", "schmacd_breakaway_gap", "schmacd_cont_gap", "schmacd_exhaust_gap",
    "schmacd_triangle", "schmacd_cup", "schmacd_climax",
    "schmacd_common_gap", "schmacd_candle_long", "schmacd_candle_short", "schmacd_engulf_harami_short",
    "schmacd_ma_pullback", "schmacd_macd_div", "schmacd_mhist_div", "schmacd_rsi_levels", "schmacd_rsi_div", "schmacd_stoch_x", "schmacd_stoch_div",
    "schmacd_obv_break", "schmacd_obv_div", "schmacd_ad_break", "schmacd_ad_div"];
// schmacd_rank stays off REVIEWED: the ranking is the rule (p.178, R4 #1193); it runs on a ranked basket only.
pub fn basket_only(id: &str) -> bool { id == "schmacd_rank" }
pub const BASKET_ONLY: &str = "Runs on a stock basket only: the rule ranks the stocks against each other every day and trades the 20 most bullish and 20 most bearish (p.178). One instrument on its own score is not that rule.";
/// (signal bar, net score) of every bar that gives an order for the next day.
pub fn rank_scores(x: &Ctx, p: &Params) -> Vec<(usize, f64)> {
    let g = rank_params(p);
    let (sup, res) = swing_levels(x, g("k").round().max(1.) as usize);
    rank_signals(x, &sup, &res, &g).iter().enumerate().filter_map(|(t, s)| s.map(|s| (t, s.1))).collect()
}
/// The card for one basket member: orders only after the signal bars `allow` accepts (the days it made the ranked list).
pub fn run_ranked(x: &Ctx, from: usize, to: usize, p: &Params, allow: &dyn Fn(usize) -> bool) -> Vec<Trade> {
    let g = rank_params(p);
    let (sup, res) = swing_levels(x, g("k").round().max(1.) as usize);
    let mut sig = rank_signals(x, &sup, &res, &g);
    for (t, s) in sig.iter_mut().enumerate() { if !allow(t) { *s = None; } }
    sr_trades(x, from, to, &sig, &sup, &res, 0.0, 0.0, false)
}
fn rank_params<'a>(p: &'a Params) -> impl Fn(&str) -> f64 + 'a {
    let schema = params("schmacd_rank").unwrap();
    move |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def)
}
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings; 3 card-specific unstated choices, numbered one per item] Exponential averages use a = 2/(n+1) and start from the simple average of their first n values, as p.154 prints (EMA 12 and 26 from closes, EMA 9 from the first MACD values). (1) The book enters 'only when it closes above the line', so the signal is the bar's close; by default the order is filled at the next open (R4 #838). The option fill = 1 fills at the signal close, not tradable. The stored meaning of fill changed on 25 Dec 2026: before, 0 was the signal close and 1 the next open, so an old saved fill = 0 now gives the next open. (2) A cross = the MACD line is above the signal line now and was at or below it on the previous bar (a sell the mirror); signals are not taken until slow + signal bars (35) have passed, and the position is always in, long or short, reversing on the opposite cross; the very first position is taken at the first cross. (3) Daily bars (the KLAC example). Related cards: jsgsta_macd (Schwager, simple 9-day signal line) and lkqts_macd (MACD 12/26/9 crossover, another book). The book's other MACD signals (histogram slope, divergence, over-bought and over-sold) are separate rules and are not coded. No stop is printed for this rule.";

const SR_NOTE: &str = "[Declared readings; 4 card-specific unstated choices, numbered one per item] (1) Support / resistance = the latest swing low / high: a low (high) strictly below (above) the k bars on each side, default k = 2, known k bars later (the book draws them by eye, p.83). (2) A break is a daily close beyond the level, the previous close not beyond it. (3) The entry is filled at the next session's open. (4) When several levels exist, the most recent one counts. The stop is a resting order (filled at the level, or at the open that gaps through it) and also works on the entry day; an open already beyond the initial stop exits at that open (R4 #427). The book trades US stocks intraday; here daily bars.";

/// Latest confirmed swing low and swing high as known at each close (strictly beyond the k bars on each side).
fn swing_levels(x: &Ctx, k: usize) -> (Vec<f64>, Vec<f64>) {
    let n = x.c.len();
    let (mut sup, mut res) = (vec![f64::NAN; n], vec![f64::NAN; n]);
    let (mut s, mut r) = (f64::NAN, f64::NAN);
    for t in 0..n {
        if t >= 2 * k {
            let j = t - k;
            if (j - k..=t).all(|i| i == j || x.l[j] < x.l[i]) { s = x.l[j]; }
            if (j - k..=t).all(|i| i == j || x.h[j] > x.h[i]) { r = x.h[j]; }
        }
        (sup[t], res[t]) = (s, r);
    }
    (sup, res)
}

/// A signal read on a close: side and the protective stop.
#[derive(Clone, Copy)]
struct Sig { dir: f64, stop: f64, tgt: f64, at: f64 }
/// Next-open entry, no target.
fn sig_open(dir: f64, stop: f64) -> Sig { Sig { dir, stop, tgt: f64::NAN, at: f64::NAN } }

/// A level signal (dir `d`): stop at the last support / resistance. With none on the stop side of the close the signal still
/// closes the opposite position and opens nothing (p.171, R4 #1182 (1)): its target is already passed.
fn level_sig(d: f64, stop: f64, close: f64) -> Sig {
    if d * (close - stop) > 0.0 { sig_open(d, stop) } else { Sig { tgt: -d * f64::INFINITY, ..sig_open(d, f64::NAN) } }
}

/// The book's trade handling (p.83-88): enter at the next open (opposite position closed there), resting stop, stop moved to the
/// support (resistance) after each further close beyond a resistance (support). `chase` > 0: no entry further than that fraction
/// beyond the signal level, a limit waits there until filled or a close beyond the stop. `at`: a stop order at that price, good for
/// the next bar only. `tgt`: resting sale (cover) of the whole position. `risk` > 0: weight = risk / stop distance, at most 1.
fn sr_trades(x: &Ctx, from: usize, to: usize, sig: &[Option<(Sig, f64)>], sup: &[f64], res: &[f64], chase: f64, risk: f64, hold: bool) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let done = |mut t: Trade, i: usize, px: f64, why: &str, signal_i: usize| { (t.exit_i, t.exit_px, t.reason, t.signal_i, t.open) = (i, px, why.into(), signal_i, false); t };
    let (mut out, mut cur, mut stop, mut pend, mut tgt) = (vec![], None::<Trade>, 0.0, None::<(Sig, f64)>, f64::NAN);
    for t in from..=to {
        if let Some((s, level)) = pend {
            // the opposite break closes the old position at the next open, also while a chased entry waits (p.83)
            if s.at.is_nan() { if let Some(tr) = cur.take() { out.push(done(tr, t, o[t], "opposite break", t - 1)); } }
            let lim = level * (1.0 + s.dir * chase);
            let beyond = chase > 0.0 && s.dir * (o[t] - lim) > 0.0;
            let px = if s.at.is_finite() {
                if s.dir * (o[t] - s.at) >= 0.0 { Some((o[t], "open")) } else if (s.dir > 0.0 && h[t] >= s.at) || (s.dir < 0.0 && l[t] <= s.at) { Some((s.at, "stop")) } else { pend = None; None }
            } else if !beyond { Some((o[t], "open")) } else if (s.dir > 0.0 && l[t] <= lim) || (s.dir < 0.0 && h[t] >= lim) { Some((lim, "limit")) } else { None };
            if let Some((px, kind)) = px {
                pend = None;
                if let Some(tr) = cur.take() { out.push(done(tr, t, px, "opposite break", t - 1)); }
                let dist = s.dir * (px - s.stop) / px;
                let w = if risk > 0.0 && dist > 0.0 { (risk / dist).min(1.0) } else { 1.0 };
                let tr = Trade { dir: s.dir, legs: vec![Leg { i: t, px, w }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: kind, signal_i: to, open: true, exits: vec![] };
                if s.dir * (px - s.tgt) >= 0.0 {} // already at or past the target (no target = NaN): no entry
                else if dist <= 0.0 { out.push(done(tr, t, px, "open beyond the stop", t)); } else { (cur, stop, tgt) = (Some(tr), s.stop, if hold { f64::NAN } else { s.tgt }); }
            }
        }
        if let Some(d) = cur.as_ref().map(|tr| tr.dir) {
            if (d > 0.0 && l[t] < stop) || (d < 0.0 && h[t] > stop) {
                let px = if d > 0.0 { o[t].min(stop) } else { o[t].max(stop) };
                out.push(done(cur.take().unwrap(), t, px, "stop", t));
            } else if (d > 0.0 && h[t] >= tgt) || (d < 0.0 && l[t] <= tgt) {
                let px = if d > 0.0 { o[t].max(tgt) } else { o[t].min(tgt) };
                out.push(done(cur.take().unwrap(), t, px, "target", t));
            } else if t > 0 {
                let broke = if d > 0.0 { c[t] > res[t] && c[t - 1] <= res[t] } else { c[t] < sup[t] && c[t - 1] >= sup[t] };
                let level = if d > 0.0 { sup[t] } else { res[t] };
                if broke && d * (c[t] - level) > 0.0 && d * (level - stop) > 0.0 { stop = level; }
            }
        }
        if pend.is_some_and(|(s, _)| s.dir * (c[t] - s.stop) < 0.0) { pend = None; }
        if t < to { if let Some(s) = sig[t] { if cur.as_ref().map_or(true, |tr| tr.dir != s.0.dir) { pend = Some(s); } } }
    }
    out.extend(cur);
    out
}

const NOTE_123: &str = "[Declared readings; 4 card-specific unstated choices, numbered one per item] (1) A swing high / low stands above / below the k = 2 bars on each side. (2) The trend is the last n = 100 bars: C is its lowest low, A the highest high before C, B the last swing high between A and C that lies below A; no high from A to C lies above the line A-B. (3) A successful test = the first swing low confirmed after the break of the line that holds above C. (4) A break is a daily close beyond the line or level, and D is the highest high between C and the test. Short mirrored. Daily bars (the book trades intraday). Stop and trail: the book's general rule (p.83-88).";

fn swing_at(v: &[f64], j: usize, k: usize, up: bool) -> bool { j >= k && j + k < v.len() && (j - k..=j + k).all(|i| i == j || if up { v[i] < v[j] } else { v[i] > v[j] }) }

/// p.92-93, downtrend seen from close t: (C = lowest low of the last n bars, first close above the line A-B after C, the line).
fn line_break(h: &[f64], l: &[f64], c: &[f64], k: usize, n: usize, t: usize) -> Option<(usize, usize, (usize, f64, f64))> {
    let w = t + 1 - n;
    let cc = (w..=t).fold(w, |m, i| if l[i] <= l[m] { i } else { m });
    let a = (w..=cc).fold(w, |m, i| if h[i] > h[m] { i } else { m });
    let b = (a + 1..cc).rev().find(|&j| swing_at(h, j, k, true) && h[j] < h[a])?;
    let slope = (h[b] - h[a]) / (b - a) as f64;
    let line = |i: usize| h[a] + slope * (i - a) as f64;
    if (a..=cc).any(|i| h[i] > line(i) + 1e-9) { return None; }
    let brk = (cc + 1..=t).find(|&i| c[i] > line(i))?;
    Some((cc, brk, (a, h[a], slope)))
}

const NOTE_LP: &str = "[Declared readings; 4 card-specific unstated choices, numbered one per item] (1) Swing strength k = 2 bars on each side. (2) The up trend is the last n = 100 bars: C its highest high, A the lowest low before C, B the last swing low between them above A; no low from A to C under the line A-B. (3) The break is a daily close below the line. (4) Close to the line = within 0.5 %; only the first such return counts, and only if that close is not above the line. Entry next open.";
const NOTE_BG: &str = "[Declared readings; 4 card-specific unstated choices, numbered one per item] (1) Volume increase is against the average of the 20 days before. (2) Congestion = the 10 days before the gap span no more than (3) 10 %, and the gap opens beyond all of them. (4) Swing strength of the trail k = 2. Volume is known at the close: entry next open. Daily bars.";
const NOTE_CG: &str = "[Declared readings; 4 card-specific unstated choices, numbered one per item] (1) Volume increase is against the average of the 20 days before. (2) The base of the move is the last swing low (high) with k = 2, the swing strength of the trail too. (3) Several days = 2 days of higher highs (lower lows) with the gap unfilled; entry next open. (4) The leg is measured from the base to the gap's near rim and projected from that rim; the position is sold there: p.102 calls the point the \"profit-taking point\". p.103's example says to tighten the stop there instead: option at_target = 1 holds past it and the trailing stop decides. Daily bars. No entry is made when the next open is already at or past the target (our reading).";
const NOTE_EG: &str = "[Declared readings; 4 card-specific unstated choices, numbered one per item] (1) A trend before the gap = the close before it is beyond the close 20 days earlier. (2) The return into the gap must come within 5 days: a stop order at the gap day's far extreme. (3) High volume = above the average of the 20 days before. (4) Swing strength of the trail k = 2. The protective stop also counts on the entry day. Daily bars.";

const NOTE_TR: &str = "[Declared readings; 4 card-specific unstated choices, numbered one per item] (1) Swing strength k = 2; the lines run through the last two swing highs and the last two swing lows. (2) A flat side = the two points within 1 %. (3) Prior trend = the close at the pattern's first point against the close 50 bars earlier. (4) A break is a daily close across the line, entry next open. Daily bars. No entry is made when the next open is already at or past the target (our reading).";
const HELD_CUP: &str = "HELD: counted unstated choices are five, more than the four R4 #339 allows (R4 #1111 (2), #1148).";
const NOTE_CUP: &str = "[Declared readings; 5 card-specific unstated choices, numbered one per item] (1) The cup is looked for in the last 120 bars: B their lowest low, the left rim the highest high before B, the right rim the highest high after it. (2) The prior advance starts at the lowest low of the 120 bars before the left rim. (3) The rims are within 3 % of each other. (4) U not V: at least 20 % of the bars from rim to rim have their low in the bottom third of the cup. (5) Swing strength of the trail k = 2. Long only, daily bars. No entry is made when the next open is already at or past the target (our reading).";
const NOTE_CL: &str = "[Declared readings; 4 card-specific unstated choices, numbered one per item] (1) Average volume = the 20 days before. (2) The end of a run = 8 lower closes in a row (the printed example, p.123), the signal day one of them; short mirrored. (3) Exit: stop beyond the signal day's far extreme, then the general trail (p.87). (4) Swing strength of the trail k = 2. Entry next open.";

/// Signals of the triangle, cup and climax cards, one per close.
fn pattern_signals(id: &str, x: &Ctx, g_: &dyn Fn(&str) -> f64) -> Vec<Option<(Sig, f64)>> {
    let (h, l, c) = (&x.h, &x.l, &x.c);
    let mut sig: Vec<Option<(Sig, f64)>> = vec![None; c.len()];
    let k = g_("k").round().max(1.) as usize;
    let lowest = |a: usize, b: usize| (a..=b).fold(a, |m, i| if l[i] < l[m] { i } else { m });
    let highest = |a: usize, b: usize| (a..=b).fold(a, |m, i| if h[i] > h[m] { i } else { m });
    // the last two confirmed swing highs and lows
    let (mut hs, mut ls) = ([None::<usize>; 2], [None::<usize>; 2]);
    for t in 1..c.len() {
        if t >= 2 * k {
            if swing_at(h, t - k, k, true) { hs = [hs[1], Some(t - k)]; }
            if swing_at(l, t - k, k, false) { ls = [ls[1], Some(t - k)]; }
        }
        if id == "schmacd_triangle" {
            let (kind, tol, len) = (g_("type").round() as i64, g_("flat") / 100.0, g_("trend").round().max(0.) as usize);
            let ([Some(h1), Some(h2)], [Some(l1), Some(l2)]) = (hs, ls) else { continue };
            let first = h1.min(l1);
            if first < len { continue; }
            let (up, dn) = (len == 0 || c[first] > c[first - len], len == 0 || c[first] <= c[first - len]);
            let line = |v: &[f64], a: usize, b: usize, i: usize| v[a] + (v[b] - v[a]) * (i - a) as f64 / (b - a) as f64;
            let flat = |v: &[f64], a: usize, b: usize| (v[b] - v[a]).abs() / v[a] <= tol;
            let (hi, lo) = (line(h, h1, h2, t), line(l, l1, l2, t));
            let above = c[t] > hi && c[t - 1] <= line(h, h1, h2, t - 1);
            let below = c[t] < lo && c[t - 1] >= line(l, l1, l2, t - 1);
            let target = |d: f64, v: f64| if d * (v - c[t]) > 0.0 { v } else { f64::NAN };
            let broad = g_("shape") >= 0.5;
            let want = |n: i64| !broad && (kind == 0 || kind == n);
            let s = if broad && h[h2] > h[h1] && l[l2] < l[l1] && up && above { Some((1.0, l[l2], f64::NAN)) }
                else if broad && h[h2] > h[h1] && l[l2] < l[l1] && dn && below { Some((-1.0, h[h2], f64::NAN)) }
                else if want(3) && h[h2] < h[h1] && l[l2] > l[l1] && hi > lo && up && above { Some((1.0, l[l2], target(1.0, h[h1]))) }
                else if want(3) && h[h2] < h[h1] && l[l2] > l[l1] && hi > lo && dn && below { Some((-1.0, h[h2], target(-1.0, l[l1]))) }
                else if want(1) && flat(h, h1, h2) && l[l2] > l[l1] && up && c[t] > h[h1].max(h[h2]) && c[t - 1] <= h[h1].max(h[h2]) { Some((1.0, l[l2], f64::NAN)) }
                else if want(2) && flat(l, l1, l2) && h[h2] < h[h1] && dn && c[t] < l[l1].min(l[l2]) && c[t - 1] >= l[l1].min(l[l2]) { Some((-1.0, h[h2], f64::NAN)) }
                else { None };
            if let Some((d, stop, tgt)) = s { let tgt = if g_("target") < 0.5 { f64::NAN } else { tgt };
                if d * (c[t] - stop) > 0.0 { sig[t] = Some((Sig { tgt, ..sig_open(d, stop) }, 0.0)); } }
        } else if id == "schmacd_cup" {
            let (len, depth, tol, u) = (g_("n").round().max(20.) as usize, g_("depth") / 100.0, g_("tol") / 100.0, g_("u") / 100.0);
            if t < 2 * len { continue; }
            let b = lowest(t - len, t - 1);
            if b == t - len || b == t - 1 { continue; }
            let (a, r) = (highest(t - len, b - 1), highest(b + 1, t - 1));
            if r + 1 >= t || (h[r] / h[a] - 1.0).abs() > tol { continue; }
            let cup = h[a] - l[b];
            let base = l[lowest(a.saturating_sub(len), a)];
            if cup <= 0.0 || cup > depth * (h[a] - base) { continue; }
            let handle = l[lowest(r + 1, t - 1)];
            if handle >= h[r] || h[r] - handle > 0.38 * cup { continue; }
            let round = (a..=r).filter(|&i| l[i] <= l[b] + cup / 3.0).count() as f64 >= u * (r - a + 1) as f64;
            if round && c[t] > h[r] && c[t - 1] <= h[r] {
                let tgt = h[r] + cup;
                sig[t] = Some((Sig { tgt: if tgt > c[t] { tgt } else { f64::NAN }, ..sig_open(1.0, handle) }, 0.0));
            }
        } else {
            let (days, mult) = (g_("days").round().max(1.) as usize, 1.0 + g_("vol") / 100.0);
            if t < 20.max(days) { continue; }
            let vol = |i: usize| x.r[i].volume.filter(|&v| v > 0.0);
            let Some(sum) = (t - 20..t).map(vol).sum::<Option<f64>>() else { continue };
            if !vol(t).is_some_and(|v| v >= mult * sum / 20.0) { continue; }
            if (t + 1 - days..=t).all(|i| c[i] < c[i - 1]) && c[t] > l[t] { sig[t] = Some((sig_open(1.0, l[t]), 0.0)); }
            else if (t + 1 - days..=t).all(|i| c[i] > c[i - 1]) && c[t] < h[t] { sig[t] = Some((sig_open(-1.0, h[t]), 0.0)); }
        }
    }
    sig
}

const NOTE_CA: &str = "[Declared readings; at most 4 card-specific unstated choices per pattern, numbered one per item] (1) Prior trend: the close before the pattern is beyond the close 20 days earlier. (2) Body and tail limits: long (small) body = at least (under) the average body of the 20 days before; a short upper tail of a hammer is no longer than the body; the same price of a doji = within 10 % of the range. (3) Heavy volume, where printed (hanging man, shooting star, inverted hammer) = above the 20-day average. (4) Swing strength k = 2 of the stop level; where the last swing level is not beyond the close, the extreme of pattern and confirmation. Engulfing harami short: a break = a close below. Marubozu = open and close in the outer 20 % (p.117). Confirmation = a gap or a marubozu within 1 to 3 days (p.130, p.140), for a doji a follow-through close; the two stars need none; the general 1 to 3 days is used over the next period of p.125/p.127. Piercing also needs volume above the bar before (p.133 prints strong or increasing volume; the increasing one is coded). Three soldiers / crows close one beyond the other; the preference for equal ranges (p.136) is not coded. No price target. Patterns 10 and 11 are single candles: white marubozu (short: black) after the prior trend, the printed 20 % limits (p.117); spinning top = small body that is no doji with both shadows at least as long as the body (p.120); both confirmed like the engulfing.";

/// Candle cards, long side only: the short cards run it on negated prices. `break_low` = the engulfing harami short of p.159.
fn candle_signals(o: &[f64], h: &[f64], l: &[f64], c: &[f64], v: &[Option<f64>], sup: &[f64], pat: i64, short: bool, break_low: bool, upvol: bool, depth: f64) -> Vec<Option<(Sig, f64)>> {
    let n = c.len();
    let body = |i: usize| (c[i] - o[i]).abs();
    let avg = |i: usize| (i - 20..i).map(body).sum::<f64>() / 20.0;
    let white = |i: usize| c[i] > o[i];
    let black = |i: usize| c[i] < o[i];
    let range = |i: usize| h[i] - l[i];
    // R4 #923: within 1e-9 relative of a limit is that limit
    let e = |i: usize| 1e-9 * o[i].abs();
    let le = |i: usize, a: f64, b: f64| a <= b + e(i);
    let large = |i: usize| le(i, avg(i), body(i));
    let wm = |i: usize| white(i) && le(i, o[i], l[i] + 0.2 * range(i)) && le(i, h[i] - 0.2 * range(i), c[i]);
    let bm = |i: usize| black(i) && le(i, h[i] - 0.2 * range(i), o[i]) && le(i, c[i], l[i] + 0.2 * range(i));
    let inside = |i: usize, j: usize| o[j].max(c[j]) <= o[i].max(c[i]) && o[j].min(c[j]) >= o[i].min(c[i]) && !le(i, body(i), body(j));
    let engulfs = |i: usize| black(i - 1) && white(i) && o[i] < c[i - 1] && c[i] > o[i - 1];
    let upper = |i: usize| h[i] - o[i].max(c[i]);
    let lower = |i: usize| o[i].min(c[i]) - l[i];
    let heavy = |i: usize| {
        let pos = |j: usize| v[j].filter(|&q| q > 0.0);
        (i - 20..i).map(pos).sum::<Option<f64>>().is_some_and(|s| pos(i).is_some_and(|q| q > s / 20.0))
    };
    let rising = |i: usize| v[i - 1].is_some_and(|a| a > 0.0 && v[i].is_some_and(|b| b > a));
    let mut sig = vec![None; n];
    for p in 23..n {
        // the first bar of the pattern ending on p
        let start = match pat {
            0 => engulfs(p).then_some(p - 1),
            1 => (bm(p - 1) && large(p - 1) && wm(p) && o[p] < c[p - 1] && !le(p, c[p], c[p - 1] + depth * (o[p - 1] - c[p - 1])) && c[p] < o[p - 1] && (!short || large(p))).then_some(p - 1), // dark cloud: both bodies large (p.142)
            2 => (large(p - 1) && inside(p - 1, p)).then_some(p - 1),
            3 => (wm(p - 2) && wm(p - 1) && wm(p) && c[p - 1] > c[p - 2] && c[p] > c[p - 1]).then_some(p - 2),
            // surge, two or three days of consolidation (the first inside it), engulfing marubozu
            4 => [3, 4].into_iter().map(|d| p - d).find(|&s| wm(s) && large(s) && inside(s, s + 1) && wm(p) && engulfs(p) && (!short || le(p, c[s], c[p]))), // back to the first close (p.150)
            5 => (black(p - 2) && large(p - 2) && !large(p - 1) && o[p - 1] < c[p - 2] && white(p) && large(p)).then_some(p - 2),
            // hammer (short: shooting star) and inverted hammer (short: hanging man)
            6 => (!large(p) && le(p, 2.0 * body(p), lower(p)) && le(p, upper(p), body(p)) && range(p) > 0.0 && (!short || !le(p, l[p - 1], o[p]))).then_some(p), // star opens above the high (p.127)
            7 => (!large(p) && le(p, 2.0 * body(p), upper(p)) && le(p, lower(p), body(p)) && range(p) > 0.0).then_some(p),
            // dragonfly / gravestone doji (short: the two change places)
            8 => (range(p) > 0.0 && le(p, body(p), 0.1 * range(p)) && le(p, upper(p), 0.1 * range(p))).then_some(p),
            9 => (range(p) > 0.0 && le(p, body(p), 0.1 * range(p)) && le(p, lower(p), 0.1 * range(p))).then_some(p),
            // marubozu (printed pp.117-118); spinning top (p.120): small body but no doji, both shadows at least the body
            10 => wm(p).then_some(p),
            11 => (!large(p) && !le(p, body(p), 0.1 * range(p)) && le(p, body(p), upper(p)) && le(p, body(p), lower(p))).then_some(p),
            _ => None,
        };
        let Some(s) = start else { continue };
        if c[s - 1] >= c[s - 21] { continue; }
        let needs_vol = if short { pat == 6 || pat == 7 } else { pat == 7 };
        let confirmed = |t: usize| if break_low { c[t] > h[s] }
            else if pat == 5 { true }
            else if matches!(pat, 8 | 9) { c[t] > c[p] && (!(short && pat == 9) || white(t)) } // bearish dragonfly: a closed candle (p.124)
            else {
                // hanging man: a long black candle, not a marubozu (p.125); piercing: rising volume (p.133)
                let body_ok = if short && pat == 7 { white(t) && large(t) } else { wm(t) };
                (o[t] > h[t - 1] || body_ok) && (!needs_vol || heavy(t)) && (short || pat != 1 || rising(t))
                    || upvol && !short && pat == 6 && c[t] > c[t - 1] && rising(t)
            };
        let (first, last) = if pat == 5 { (p, p) } else if matches!(pat, 8 | 9) { (p + 1, p + 1) } else { (p + usize::from(!break_low), p + 3) };
        let Some(t) = (first..=last.min(n - 1)).find(|&t| confirmed(t)) else { continue };
        let stop = if sup[t] < c[t] { sup[t] } else { l[s..=t].iter().copied().fold(f64::MAX, f64::min) };
        if stop < c[t] { sig[t] = Some((sig_open(1.0, stop), 0.0)); }
    }
    sig
}

fn candle_trades(x: &Ctx, from: usize, to: usize, pat: i64, k: usize, short: bool, break_low: bool, upvol: bool, depth: f64) -> Vec<Trade> {
    let (sup, res) = swing_levels(x, k);
    let v: Vec<Option<f64>> = x.r.iter().map(|r| r.volume).collect();
    let neg = |a: &[f64]| a.iter().map(|q| -q).collect::<Vec<f64>>();
    let sig = if short {
        candle_signals(&neg(&x.o), &neg(&x.l), &neg(&x.h), &neg(&x.c), &v, &neg(&res), pat, true, break_low, upvol, depth).into_iter()
            .map(|s| s.map(|(s, a)| (sig_open(-1.0, -s.stop), a))).collect()
    } else {
        candle_signals(&x.o, &x.h, &x.l, &x.c, &v, &sup, pat, false, break_low, upvol, depth)
    };
    sr_trades(x, from, to, &sig, &sup, &res, 0.0, 0.0, false)
}

const NOTE_MA: &str = "[Declared readings; 4 card-specific unstated choices, numbered one per item] (1) The line is the 20 EMA (of the 10 to 200 named). (2) The pullback must touch the line (option tol). (3) A break of the line only exits (option reverse = 1 also goes short, the printed sentence). (4) The page prints no fill: entry at the next open. Daily bars (the book trades intraday).";
const NOTE_MACD_DIV: &str = "[Declared readings; 3 card-specific unstated choices, numbered one per item] (1) A swing high / low stands above / below the k = 2 bars on each side. (2) An opposite signal closes the position and opens the other side. (3) The page prints no fill: entry at the next open. Daily bars (the book trades intraday).";
const NOTE_MHIST_DIV: &str = "[Declared readings; 3 card-specific unstated choices, numbered one per item] (1) A swing high / low stands above / below the k = 2 bars on each side. (2) An opposite signal closes the position and opens the other side. (3) The page prints no fill: entry at the next open. Daily bars (the book trades intraday).";
const NOTE_RSI_DIV: &str = "[Declared readings; 3 card-specific unstated choices, numbered one per item] (1) A swing high / low stands above / below the k = 2 bars on each side. (2) An opposite signal closes the position and opens the other side. (3) The page prints no fill: entry at the next open. RSI uses the plain averages p.167 prints. Daily bars (the book trades intraday).";
const NOTE_STOCH_DIV: &str = "[Declared readings; 3 card-specific unstated choices, numbered one per item] (1) A swing high / low stands above / below the k = 2 bars on each side. (2) An opposite signal closes the position and opens the other side. (3) The page prints no fill: entry at the next open. The divergence is read on %K. Daily bars (the book trades intraday).";
const NOTE_OBV_DIV: &str = "[Declared readings; 3 card-specific unstated choices, numbered one per item] (1) A swing high / low stands above / below the k = 2 bars on each side. (2) Entry when the indicator first turns after the second swing is confirmed; the page prints no entry bar here. (3) The page prints no fill: entry at the next open. Daily bars (the book trades intraday).";
const NOTE_AD_DIV: &str = "[Declared readings; 3 card-specific unstated choices, numbered one per item] (1) A swing high / low stands above / below the k = 2 bars on each side. (2) Entry when the indicator first turns after the second swing is confirmed; the page prints no entry bar here. (3) The page prints no fill: entry at the next open. Daily bars (the book trades intraday).";
const NOTE_OBV_BREAK: &str = "[Declared readings; 3 card-specific unstated choices, numbered one per item] (1) A new high / low of the indicator is beyond the 20 bars before (option len). (2) Support / resistance for the stop and trail: a swing low / high with k = 2 bars on each side. (3) The page prints no fill: entry at the next open. Daily bars (the book trades intraday).";
const NOTE_AD_BREAK: &str = "[Declared readings; 4 card-specific unstated choices, numbered one per item] (1) A new high / low of the indicator is beyond the 20 bars before (option len). (2) Price confirms when the close is beyond its own 20 closes before. (3) Support / resistance for the stop and trail: a swing low / high with k = 2 bars on each side. (4) The page prints no fill: entry at the next open. Daily bars (the book trades intraday).";
const NOTE_RSI_LEVELS: &str = "[Declared readings; 3 card-specific unstated choices, numbered one per item] (1) Support / resistance for the stop and trail: a swing low / high with k = 2 bars on each side. (2) An opposite signal closes the position and opens the other side. (3) The page prints no fill: entry at the next open. RSI uses the plain averages p.167 prints. The weekly (for intraday, daily) trend filter of p.168 is not coded: the page does not say how the trend is measured. Daily bars (the book trades intraday).";
const NOTE_STOCH_X: &str = "[Declared readings; 1 card-specific unstated choice, numbered one per item] (1) The page prints no fill: entry at the next open. Always in the market: no stop and no trail. Daily bars (the book trades intraday).";

fn rsi_simple(c: &[f64], n: usize) -> Vec<f64> {
    let mut out = vec![f64::NAN; c.len()];
    for t in n..c.len() {
        let (mut u, mut d) = (0.0, 0.0);
        for i in t + 1 - n..=t { let q = c[i] - c[i - 1]; if q > 0.0 { u += q } else { d -= q } }
        if u + d > 0.0 { out[t] = 100.0 * u / (u + d); }
    }
    out
}

/// %K over n bars and %D = its 3-bar mean (p.163-164).
fn stoch(x: &Ctx, n: usize, sm: usize) -> (Vec<f64>, Vec<f64>) {
    let len = x.c.len();
    let (mut k, mut d) = (vec![f64::NAN; len], vec![f64::NAN; len]);
    for t in n - 1..len {
        let lo = x.l[t + 1 - n..=t].iter().fold(f64::MAX, |a, &b| a.min(b));
        let hi = x.h[t + 1 - n..=t].iter().fold(f64::MIN, |a, &b| a.max(b));
        if hi > lo { k[t] = 100.0 * (x.c[t] - lo) / (hi - lo); }
        if t + 1 >= sm {
            let mean = k[t + 1 - sm..=t].iter().sum::<f64>() / sm as f64;
            // equal is equal: a rounding difference is not a cross
            d[t] = if (mean - k[t]).abs() < 1e-9 { k[t] } else { mean };
        }
    }
    (k, d)
}

/// p.155-156 position per close: +1 / -1 entered on a pullback to `line` in the trend, out (or reversed) on a close through it.
fn pullback_state(h: &[f64], l: &[f64], c: &[f64], line: &[f64], up: &[i8], tol: f64, reverse: bool) -> Vec<i8> {
    let mut s = vec![0i8; c.len()];
    for t in 1..c.len() {
        let d = s[t - 1];
        s[t] = d;
        if d != 0 && f64::from(d) * (c[t] - line[t]) < 0.0 { s[t] = if reverse { -d } else { 0 }; continue; }
        if d != 0 && up[t] != -d { continue; }
        if up[t] == 1 && c[t - 1] > line[t - 1] && l[t] <= line[t] * (1.0 + tol) && c[t] >= line[t] { s[t] = 1; }
        else if up[t] == -1 && c[t - 1] < line[t - 1] && h[t] >= line[t] * (1.0 - tol) && c[t] <= line[t] { s[t] = -1; }
    }
    s
}

/// Bullish divergence on lows `l` and indicator `ind` (call with negated series for bearish): per bar, the stop of a signal.
/// `zone` finite: first indicator low under it, second above it. `double`: the pair before diverged too (p.172).
pub(crate) fn divergence(l: &[f64], ind: &[f64], k: usize, zone: f64, inside: bool, double: bool) -> Vec<Option<f64>> {
    let mut out = vec![None; l.len()];
    let diverges = |a: usize, b: usize| l[b] < l[a] && ind[b] > ind[a];
    let (mut a, mut a0, mut armed) = (None::<usize>, None::<usize>, None::<usize>);
    for t in 2 * k..l.len() {
        let j = t - k;
        if swing_at(l, j, k, false) {
            armed = a.filter(|&a| diverges(a, j) && (zone.is_nan() || (ind[a] < zone && (!inside || ind[j] > zone))) && (!double || a0.is_some_and(|z| diverges(z, a)))).map(|_| j);
            (a0, a) = (a, Some(j));
        }
        if let Some(b) = armed {
            if l[b + 1..=t].iter().any(|&v| v < l[b]) { armed = None; }
            else if ind[t] > ind[t - 1] { out[t] = Some(l[b]); armed = None; }
        }
    }
    out
}

fn osc_signals(id: &str, x: &Ctx, sup: &[f64], res: &[f64], g_: &dyn Fn(&str) -> f64) -> Vec<Option<(Sig, f64)>> {
    let n = x.c.len();
    let int = |key: &str| g_(key).round().max(2.0) as usize;
    let neg = |a: &[f64]| a.iter().map(|q| -q).collect::<Vec<f64>>();
    let at_level = |t: usize, long: bool| Some((level_sig(if long { 1.0 } else { -1.0 }, if long { sup[t] } else { res[t] }, x.c[t]), 0.0));
    let mut sig = vec![None; n];
    if id == "schmacd_rsi_levels" {
        let r = rsi_simple(&x.c, int("len"));
        for t in 1..n {
            if r[t] > g_("lo") && r[t - 1] <= g_("lo") { sig[t] = at_level(t, true); }
            else if r[t] < g_("hi") && r[t - 1] >= g_("hi") { sig[t] = at_level(t, false); }
        }
        return sig;
    }
    let vol = |t: usize| x.r[t].volume.unwrap_or(0.0);
    let flow = |ad: bool| {
        let mut a = vec![0.0; n];
        for t in 1..n {
            let part = if !ad { if x.c[t] > x.c[t - 1] { 1.0 } else if x.c[t] < x.c[t - 1] { -1.0 } else { 0.0 } }
                else if x.h[t] > x.l[t] { ((x.c[t] - x.l[t]) - (x.h[t] - x.c[t])) / (x.h[t] - x.l[t]) } else { 0.0 };
            a[t] = a[t - 1] + part * vol(t);
        }
        a
    };
    if id == "schmacd_obv_break" || id == "schmacd_ad_break" {
        let (ad, m) = (id == "schmacd_ad_break", int("len"));
        let a = flow(ad);
        let above = |v: &[f64], t: usize| v[t - m..t].iter().all(|&q| v[t] > q);
        let below = |v: &[f64], t: usize| v[t - m..t].iter().all(|&q| v[t] < q);
        let mut armed = 0i8;
        for t in m..n {
            if above(&a, t) { armed = 1 } else if below(&a, t) { armed = -1 }
            // A/D waits for the close to make a new extreme too (p.172); OBV acts on the indicator alone
            if armed == 1 && (if ad { above(&x.c, t) } else { above(&a, t) }) { sig[t] = at_level(t, true); }
            if armed == -1 && (if ad { below(&x.c, t) } else { below(&a, t) }) { sig[t] = at_level(t, false); }
        }
        return sig;
    }
    let ind: Vec<f64> = match id {
        "schmacd_macd_div" | "schmacd_mhist_div" => {
            let macd: Vec<f64> = ema(&x.c, 12).iter().zip(&ema(&x.c, 26)).map(|(a, b)| a - b).collect();
            let line = ema(&macd, 9);
            if id == "schmacd_macd_div" && g_("osc") >= 0.5 {
                let sma = |t: usize, m: usize| x.c[t + 1 - m..=t].iter().sum::<f64>() / m as f64;
                (0..n).map(|t| if t < 9 { f64::NAN } else { sma(t, 5) - sma(t, 10) }).collect()
            } else {
            (0..n).map(|t| if t < 35 { f64::NAN } else if id == "schmacd_macd_div" { macd[t] } else { macd[t] - line[t] }).collect()
            }
        }
        "schmacd_rsi_div" => rsi_simple(&x.c, int("len")),
        "schmacd_stoch_div" => stoch(x, int("len"), 1).0,
        "schmacd_obv_div" if g_("avg") >= 0.5 => {
            let a = flow(false);
            let sma = |t: usize, m: usize| a[t + 1 - m..=t].iter().sum::<f64>() / m as f64;
            (0..n).map(|t| if t < 24 { f64::NAN } else { sma(t, 10) - sma(t, 25) }).collect()
        }
        "schmacd_obv_div" => flow(false),
        _ => flow(true),
    };
    let k = g_("k").round().max(1.0) as usize;
    let zoned = (id == "schmacd_rsi_div" || id == "schmacd_stoch_div") && g_("zone") >= 0.5;
    let (lo, hi) = if id == "schmacd_rsi_div" { (30.0, 70.0) } else { (20.0, 80.0) };
    let double = id == "schmacd_mhist_div" && g_("double") >= 0.5;
    // R4 #1363: Elder's peaks (rows 2171/2172) = the histogram crosses zero between them; off by default
    let (up, down) = if id == "schmacd_mhist_div" && g_("zero") >= 0.5 {
        use crate::books::elcim_opt::bear_div;
        (bear_div(&neg(&ind), &neg(&x.l)).into_iter().map(|v| v.map(|l| -l)).collect::<Vec<_>>(), bear_div(&ind, &x.h).into_iter().map(|v| v.map(|h| -h)).collect())
    } else {
        (divergence(&x.l, &ind, k, if zoned { lo } else { f64::NAN }, true, double),
         divergence(&neg(&x.h), &neg(&ind), k, if zoned { -hi } else { f64::NAN }, id != "schmacd_rsi_div", double))
    };
    for t in 0..n {
        if let Some(stop) = up[t] { sig[t] = Some((sig_open(1.0, stop), 0.0)); }
        else if let Some(stop) = down[t] { sig[t] = Some((sig_open(-1.0, -stop), 0.0)); }
    }
    sig
}

const NOTE_RANK: &str = "[Declared readings; 4 card-specific unstated choices, numbered one per item (R4 #1189 (5))] Points as p.178 prints: +1 each for a close breaking out above resistance, a close above the 20-day (simple) average and RSI(14) crossing up over 30, +5 for a bullish RSI divergence, the mirror negative; one indicator per type (p.178-179); net score above 0 = buy candidate, below 0 = sell candidate, entry on a break of that day's high (low) on the next bar (p.179). The book ranks a watch list of stocks by this score, so the card runs on a stock basket: the 20 highest long and the 20 lowest short each day; a single instrument is refused. (1) Swing strength k = 2 of the breakout, divergence and stop levels. (2) A breakout, RSI cross or divergence keeps its points for its own day only (option days). (3) A mixed score uses the stop of its net side: support for a long, resistance for a short; no such level beyond the close, no entry. (4) Tie at place 20: the book prints no order; alphabetical by symbol is our choice. In the reverse order the share of entries that differ is 17% on the Dow 30 and 74% on the Nasdaq 100; on the S&P 500 it is not measured (the run passes the basket time budget). The exit is the printed trail (pp.77-79, 182-183), and a filled entry of the other side reverses. Daily bars.";

/// p.178-182: net score of the signals that still hold, entry by a stop order at the signal day's far extreme.
fn rank_signals(x: &Ctx, sup: &[f64], res: &[f64], g_: &dyn Fn(&str) -> f64) -> Vec<Option<(Sig, f64)>> {
    let (h, l, c, n) = (&x.h, &x.l, &x.c, x.c.len());
    let k = g_("k");
    let osc = |id: &str| osc_signals(id, x, sup, res, &|key: &str| match key { "len" => 14., "lo" => 30., "hi" => 70., "zone" => 0., _ => k });
    let (cross, div) = (osc("schmacd_rsi_levels"), osc("schmacd_rsi_div"));
    let events: Vec<f64> = (0..n).map(|t| {
        let brk = if t == 0 { 0. } else if c[t] > res[t] && c[t - 1] <= res[t] { 1. } else if c[t] < sup[t] && c[t - 1] >= sup[t] { -1. } else { 0. };
        brk + cross[t].map_or(0., |s| s.0.dir) + 5. * div[t].map_or(0., |s| s.0.dir)
    }).collect();
    let days = g_("days").round().max(1.) as usize;
    let mut sig = vec![None; n];
    for t in 19..n {
        let avg = c[t - 19..=t].iter().sum::<f64>() / 20.;
        let trend = if c[t] > avg { 1. } else if c[t] < avg { -1. } else { 0. };
        let score = trend + events[(t + 1).saturating_sub(days)..=t].iter().sum::<f64>();
        let (d, stop, at) = if score > 0. { (1., sup[t], h[t]) } else if score < 0. { (-1., res[t], l[t]) } else { continue };
        // .1 = the score; sr_trades reads .1 only when chasing, which this card never does.
        if d * (c[t] - stop) > 0. { sig[t] = Some((Sig { at, ..sig_open(d, stop) }, score)); }
    }
    sig
}

const NOTE_CM: &str = "[Declared readings; 2 card-specific unstated choices, numbered one per item (R4 #1099)] (1) Volume reference = the average of the 20 days before; default allows no increase (shrank or stayed the same, p.99). (2) Swing strength k = 2 of the level and of the stop. Default confirmation = break of support / resistance, the other printed one (1-2-3) is an option. The setup ends when the gap has closed; the closed gap is the profit. Entry next open, daily bars. No entry is made when the next open is already at or past the target (our reading).";

/// Common gap fade: every gap stays a setup until price has closed it; the first confirmation against it is traded, target = the rim.
fn common_gap_signals(x: &Ctx, sup: &[f64], res: &[f64], g_: &dyn Fn(&str) -> f64) -> Vec<Option<(Sig, f64)>> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let (k, len, more) = (g_("k").round().max(1.) as usize, g_("len").round().max(1.) as usize, g_("more") / 100.0);
    // 1-2-3 (option): long and short signals of the reversal card
    let neg = |v: &[f64]| v.iter().map(|a| -a).collect::<Vec<f64>>();
    let rev = (g_("confirm") >= 0.5).then(|| (one_two_three(h, l, c, k, 100, false), one_two_three(&neg(l), &neg(h), &neg(c), k, 100, false)));
    let vol = |i: usize| x.r[i].volume.filter(|&v| v > 0.0);
    let mut open: Vec<(usize, f64, f64)> = vec![]; // gap day, gap side, rim
    let mut sig = vec![None; c.len()];
    for t in 1..c.len() {
        open.retain(|&(_, d, rim)| if d > 0.0 { l[t] > rim } else { h[t] < rim });
        // newest gap first
        for &(g, d, _) in open.iter().rev() {
            let stop = match &rev {
                Some((long, short)) => if d > 0.0 { short[t].map(|s| -s) } else { long[t] },
                None => {
                    let broke = if d > 0.0 { c[t] < sup[t] && c[t - 1] >= sup[t] } else { c[t] > res[t] && c[t - 1] <= res[t] };
                    let level = if d > 0.0 { res[t] } else { sup[t] };
                    let ext = || if d > 0.0 { h[g..=t].iter().copied().fold(f64::MIN, f64::max) } else { l[g..=t].iter().copied().fold(f64::MAX, f64::min) };
                    broke.then(|| if d * (level - c[t]) > 0.0 { level } else { ext() })
                }
            };
            if let Some(stop) = stop.filter(|&stop| d * (stop - c[t]) > 0.0) {
                let rim = if d > 0.0 { h[g - 1] } else { l[g - 1] };
                sig[t] = Some((Sig { tgt: rim, ..sig_open(-d, stop) }, 0.0));
                break;
            }
        }
        let d = if o[t] > h[t - 1] { 1.0 } else if o[t] < l[t - 1] { -1.0 } else { continue };
        if t < len { continue; }
        let Some(sum) = (t - len..t).map(vol).sum::<Option<f64>>() else { continue };
        let rim = if d > 0.0 { h[t - 1] } else { l[t - 1] };
        if vol(t).is_some_and(|v| v <= (1.0 + more) * sum / len as f64) && (if d > 0.0 { l[t] > rim } else { h[t] < rim }) { open.push((t, d, rim)); }
    }
    sig
}

/// Full gap (p.98) on bar g: +1 up, -1 down, 0 none. With it the volume against the average of the 20 days before.
fn gap(x: &Ctx, g: usize) -> Option<(f64, f64)> {
    if g < 21 { return None; }
    let d = if x.o[g] > x.h[g - 1] { 1.0 } else if x.o[g] < x.l[g - 1] { -1.0 } else { return None };
    let vol = |i: usize| x.r[i].volume.filter(|&v| v > 0.0);
    let avg = (g - 20..g).map(vol).sum::<Option<f64>>()? / 20.0;
    Some((d, vol(g)? / avg))
}

/// Signals of the pullback and gap cards, one per close.
fn gap_signals(id: &str, x: &Ctx, sup: &[f64], res: &[f64], g_: &dyn Fn(&str) -> f64) -> Vec<Option<(Sig, f64)>> {
    let n = x.c.len();
    let mut sig: Vec<Option<(Sig, f64)>> = vec![None; n];
    let (h, l, c) = (&x.h, &x.l, &x.c);
    // the side's rim before the gap, and the far side of bar i
    let rim = |d: f64, g: usize| if d > 0.0 { h[g - 1] } else { l[g - 1] };
    for t in 0..n {
        if id == "schmacd_line_pullback" {
            let (k, len, tol) = (g_("k").round().max(1.) as usize, g_("n").round().max(10.) as usize, g_("tol") / 100.0);
            if t < len { continue; }
            // up trend = down trend of the negated prices
            let neg = |v: &[f64]| v[t + 1 - len..=t].iter().map(|a| -a).collect::<Vec<f64>>();
            let (nh, nl, nc) = (neg(l), neg(h), neg(c));
            let Some((_, br, (a, ha, slope))) = line_break(&nh, &nl, &nc, k, len, len - 1) else { continue };
            let line = |i: usize| ha + slope * (i - a) as f64;
            let first = (br + 1..len).find(|&i| nl[i] <= line(i) + tol * line(i).abs());
            if first == Some(len - 1) && nc[len - 1] >= line(len - 1) {
                let stop = if res[t] > c[t] { res[t] } else { -nl[(0..len).fold(0, |m, i| if nl[i] < nl[m] { i } else { m })] };
                sig[t] = Some((sig_open(-1.0, stop), 0.0));
            }
        } else if id == "schmacd_breakaway_gap" {
            let Some((d, v)) = gap(x, t) else { continue };
            let m = g_("days").round().max(2.) as usize;
            if t < m { continue; }
            let hi = h[t - m..t].iter().copied().fold(f64::MIN, f64::max);
            let lo = l[t - m..t].iter().copied().fold(f64::MAX, f64::min);
            let out = if d > 0.0 { x.o[t] > hi } else { x.o[t] < lo };
            if v >= 1.0 + g_("vol") / 100.0 && (hi - lo) / lo <= g_("range") / 100.0 && out && d * (c[t] - rim(d, t)) > 0.0 { sig[t] = Some((sig_open(d, rim(d, t)), 0.0)); }
        } else if id == "schmacd_cont_gap" {
            let m = g_("days").round().max(1.) as usize;
            if t < m + 1 { continue; }
            let g = t - m;
            let Some((d, v)) = gap(x, g) else { continue };
            let base = if d > 0.0 { sup[g - 1] } else { res[g - 1] };
            let new = (g + 1..=t).all(|i| if d > 0.0 { h[i] > h[i - 1] && l[i] > rim(d, g) } else { l[i] < l[i - 1] && h[i] < rim(d, g) });
            let tgt = rim(d, g) + (rim(d, g) - base);
            if v >= 1.0 + g_("vol") / 100.0 && d * (rim(d, g) - base) > 0.0 && new && d * (tgt - c[t]) > 0.0 && d * (c[t] - rim(d, g)) > 0.0 {
                sig[t] = Some((Sig { tgt, ..sig_open(d, rim(d, g)) }, 0.0));
            }
        } else {
            // exhaustion: an order for the next bar while the gap of the last `days` bars is still untouched
            let days = g_("days").round().max(1.) as usize;
            for g in (t.saturating_sub(days - 1)..=t).rev() {
                let Some((d, v)) = gap(x, g) else { continue };
                if v <= 1.0 || d * (c[g - 1] - c[g - 21]) <= 0.0 { continue; }
                // d = direction of the gap; the trade is -d, the order at the gap day's extreme nearest the old close
                let at = if d > 0.0 { l[g] } else { h[g] };
                if (g + 1..=t).any(|i| if d > 0.0 { l[i] <= at } else { h[i] >= at }) { continue; }
                let stop = if d > 0.0 { h[g..=t].iter().copied().fold(f64::MIN, f64::max) } else { l[g..=t].iter().copied().fold(f64::MAX, f64::min) };
                sig[t] = Some((Sig { at, ..sig_open(-d, stop) }, 0.0));
                break;
            }
        }
    }
    sig
}

/// Long side of the 1-2-3 reversal (p.92-93): per close, the low of the successful test if the entry is signalled on that close.
/// The short side is the same scan on negated prices.
fn one_two_three(h: &[f64], l: &[f64], c: &[f64], k: usize, n: usize, brk: bool) -> Vec<Option<f64>> {
    let swing = |v: &[f64], j: usize, up: bool| swing_at(v, j, k, up);
    let mut out = vec![None; c.len()];
    for t in n..c.len() {
        let Some((cc, brk_i, _)) = line_break(h, l, c, k, n, t) else { continue };
        // the test must be a swing low that is already confirmed on close t
        let Some(m) = (brk_i + 1..=t.saturating_sub(k)).find(|&m| swing(l, m, false) && l[m] > l[cc]) else { continue };
        let fire = if brk {
            let d = h[cc..=m].iter().copied().fold(f64::MIN, f64::max);
            c[t] > d && c[m + k..t].iter().all(|&x| x <= d)
        } else { t == m + k };
        if fire { out[t] = Some(l[m]); }
    }
    out
}

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "schmacd_x", name: "Chua MACD (12, 26, 9) crossover, stop and reverse: buy when MACD closes above its signal line, sell and sell short when it closes below", group: "Day Trade Your Way to Financial Freedom (MACD crossover)",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "schmacd", rules: &[
            "F|\"Calculate a 12-period EMA of the closing prices. Calculate a 26-period EMA ... Subtract ... MACD line. Calculate a 9-period EMA of the MACD line ... signal line.\" (p.158)",
            "E|\"A buy signal is generated when the MACD line crosses over the signal line from below to close above the signal line ... Only when it closes above the line will the entry be triggered.\" (p.159)",
            "X|\"A sell order is triggered only when the MACD line crosses the signal line and closes below it. This indicates a sell-to-close or sell-short-to-open position.\" (p.159); while the MACD line stays on one side, do not enter or exit"],
        notes: NOTE, claim: None },
    StrategyDef { id: "schmacd_sr_break", name: "Chua support / resistance breakout: buy the close above the last resistance, stop under the last support, move the stop up after every further break (short mirrored)", group: "Day Trade Your Way to Financial Freedom",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "schmacd", rules: &[
            "E|\"A break of a key resistance level is a sign that buyers have become aggressive ... Exit short positions and enter long positions\"; \"A break of a key support level ... we need to exit the position ... start considering a short position\" (p.83)",
            "X|\"The only time you want to move your stop-loss point is after prices break out of a resistance level ... your stop-loss point should be moved to the support level below it\" (p.87); short: \"the first place to put your stop-loss order would be the prior resistance\", moved down as each support breaks (p.87). No price target (p.87-88)",
            "F|Option size=1: \"Divide the maximum loss per trade by the possible loss per share\", 2 % of the account (p.66-67); the position is capped at the account value",
            "F|Option chase: \"Our plan was to chase the entry by no more than $0.25\" (p.38), \"If the stock runs up quickly, I will cancel the order and wait for a pullback\" (p.44, stock at $35 = 0.71 %)"],
        notes: SR_NOTE, claim: None },
    StrategyDef { id: "schmacd_123", name: "Chua 1-2-3 reversal: trend line broken, old low tested and held: buy the test, or the break of the last swing high (short mirrored)", group: "Day Trade Your Way to Financial Freedom",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "schmacd", rules: &[
            "E|\"A successful test at point 2 of that high set at resistance level C ... This is a good place to go short on the security\" (p.92); long: \"a successful test (2) of the support of the lowest low (C). This is good place to be long\" (p.93)",
            "E|Option entry=break: \"A break of support level D at point 3 confirms that the trend has, in fact, reversed\" (p.92, p.93 mirrored)",
            "X|\"The only time you want to move your stop-loss point is after prices break out of a resistance level\" (p.87); first stop at the low (high) of the test. No price target (p.87-88)"],
        notes: NOTE_123, claim: None },
    StrategyDef { id: "schmacd_line_pullback", name: "Chua pullback to a broken trend line: short the rebound to the line after the up trend line breaks", group: "Day Trade Your Way to Financial Freedom",
        session: 0, dir: "Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "schmacd", rules: &[
            "E|\"wait until there is a trendline break before going short. I would then wait for the price to rebound back or just close to the trendline and then enter the short position\" (p.94)",
            "X|Stop at the last resistance, moved down after each further support break (p.87). No price target"],
        notes: NOTE_LP, claim: None },
    StrategyDef { id: "schmacd_breakaway_gap", name: "Chua breakaway gap: full gap out of a tight range on double volume, go with it, stop at the gap rim, trail", group: "Day Trade Your Way to Financial Freedom",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: "schmacd", rules: &[
            "E|\"prices take off from an area of congestion and start a new trend\"; \"a minimum 100 percent increase in volume\"; \"go long early and place a protective stop at the lower rim of the gap\" (p.99-100), down gap mirrored",
            "X|\"Once it is profitable, use a trailing stop to exit\" (p.100): the general trail of p.87"],
        notes: NOTE_BG, claim: None },
    StrategyDef { id: "schmacd_cont_gap", name: "Chua continuation gap: gap in mid-trend on 50 % more volume, confirmed by new extremes, target = first leg projected", group: "Day Trade Your Way to Financial Freedom",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: "schmacd", rules: &[
            "E|\"A stock with a 50 percent increase in volume qualifies\"; confirmation \"when prices reach new highs or new lows for several days after a gap\" (p.102)",
            "X|\"A stop-loss order is placed just under the high of the previous day\" (p.103, down gap mirrored); \"measure the initial move from the base of the reversal to the gap. Then project this from the gap\" (p.102); trail of p.87"],
        notes: NOTE_CG, claim: None },
    StrategyDef { id: "schmacd_exhaust_gap", name: "Chua exhaustion gap: gap at the end of a trend on high volume, trade against it when price comes back into the gap", group: "Day Trade Your Way to Financial Freedom",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: "schmacd", rules: &[
            "E|\"the trader would go long once prices break back into the gap\" (p.104), up gap mirrored; \"Volume comes in at a high level\" (p.104)",
            "X|\"A protective stop should be placed slightly below the most recent low\" (p.104); trail of p.87. No price target"],
        notes: NOTE_EG, claim: None },
    StrategyDef { id: "schmacd_triangle", name: "Chua triangles (symmetrical, ascending, descending): trade the break with the prior trend, stop at the last swing", group: "Day Trade Your Way to Financial Freedom",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "schmacd", rules: &[
            "E|\"With an uptrend, enter on a break of the trendline. The stop-loss point should be at the last support\"; downtrend mirrored (p.108-109)",
            "E|\"Unless it was on an uptrend, it is best not to trade this pattern\" (ascending, p.109); descending only after a downtrend (p.110)",
            "X|Symmetrical: \"The initial target is a break of the highest resistance\" (lowest support for shorts, p.108). Ascending / descending: no target, trail of p.87"],
        notes: NOTE_TR, claim: None },
    StrategyDef { id: "schmacd_cup", name: "Chua cup with handle: buy the breakout above the right rim, stop under the handle, target = cup depth", group: "Day Trade Your Way to Financial Freedom",
        session: 0, dir: "Long", status: Status::NotTestable(HELD_CUP), needs_volume: false, needs_vix: false, needs_series: &[], book: "schmacd", rules: &[
            "E|\"Ideally, the depth of the cup should be no more than 38 percent of the prior advance. In extreme cases ... 62 percent\"; \"It should resemble the letter U\" (p.119); handle \"Maximum depth is about 38 percent\" (p.120)",
            "E|\"go long on the breakout. The initial stop should be at the last support\" (p.120)",
            "X|Target = the cup depth projected from the breakout (p.120-121); trail of p.87"],
        notes: NOTE_CUP, claim: None },
    StrategyDef { id: "schmacd_climax", name: "Chua climactic volume: after a long run a day on double volume, trade the reversal", group: "Day Trade Your Way to Financial Freedom",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: "schmacd", rules: &[
            "E|\"Climactic volume is at least 100 percent more than the average daily volume ... confirm a possible reversal of the short-term trend\" (p.122); \"eight prior days of decline before heavy volume came in\" (p.123)",
            "X|Stop beyond the signal day, then the trail of p.87. No price target"],
        notes: NOTE_CL, claim: None },
    StrategyDef { id: "schmacd_common_gap", name: "Chua common gap fade: a full gap on no extra volume, trade against it after a support / resistance break, profit = the closed gap", group: "Day Trade Your Way to Financial Freedom",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: "schmacd", rules: &[
            "E|\"On all the common gaps, volume either shrank or stayed the same\" (p.99); \"wait for confirmation of the directional change ... Use the 1-2-3- reversal method or the break of support or resistance levels\"; \"If the gap is up, then your trade should be to go short\" (p.98)",
            "X|\"Because prices tend to return and close the gap, a nice profit can be made\" (p.98): sold (covered) at the gap rim",
            "X|Stop at the last resistance (support), moved as each further level breaks (p.87)"],
        notes: NOTE_CM, claim: None },
    StrategyDef { id: "schmacd_candle_long", name: "Chua bullish candle patterns after a decline, bought on confirmation", group: "Day Trade Your Way to Financial Freedom",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "schmacd", rules: &[
            "E|\"With all bullish patterns, a bullish confirmation has to occur ... within one to three days\" (p.130); patterns p.124-127 and p.130-139",
            "X|Stop at the last support, moved up as each resistance breaks (p.87)"],
        notes: NOTE_CA, claim: None },
    StrategyDef { id: "schmacd_candle_short", name: "Chua bearish candle patterns after an advance, sold short on confirmation", group: "Day Trade Your Way to Financial Freedom",
        session: 0, dir: "Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "schmacd", rules: &[
            "E|\"Bearish confirmation has to occur within one to three days\" (p.140); patterns p.124-127 and p.139-150",
            "X|Stop at the last resistance, moved down as each support breaks (p.87)"],
        notes: NOTE_CA, claim: None },
    StrategyDef { id: "schmacd_engulf_harami_short", name: "Chua bearish engulfing harami: short when the low of its first candle breaks", group: "Day Trade Your Way to Financial Freedom",
        session: 0, dir: "Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "schmacd", rules: &[
            "E|\"a short position after it breaks the low of the first candle\"; \"No confirmation is necessary after this pattern is completed\" (p.150)",
            "X|Stop at the last resistance, moved down as each support breaks (p.87)"],
        notes: NOTE_CA, claim: None },
    StrategyDef { id: "schmacd_macd_div", name: "Chua MACD divergence with price, entry when the MACD line turns", group: "Day Trade Your Way to Financial Freedom",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "schmacd", rules: &[
            r#"E|"A bullish divergence occurs when a new low is established and the indicator fails to confirm the move"; entry as the MACD slope turns (p.160)"#,
            r#"X|Initial stop at the second divergence low (high), then moved after each break (p.83-88); reversed on the opposite signal"#],
        notes: NOTE_MACD_DIV, claim: None },
    StrategyDef { id: "schmacd_mhist_div", name: "Chua MACD histogram divergence, entry on the slope turn", group: "Day Trade Your Way to Financial Freedom",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "schmacd", rules: &[
            r#"E|"bullish divergences occur when the MACD histogram fails to confirm a new low in price" (p.162); stop "slightly below the low of point B""#,
            r#"X|Initial stop at the second divergence low (high), then moved after each break (p.83-88); reversed on the opposite signal"#],
        notes: NOTE_MHIST_DIV, claim: None },
    StrategyDef { id: "schmacd_rsi_levels", name: "Chua RSI back through 30 / 70", group: "Day Trade Your Way to Financial Freedom",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "schmacd", rules: &[
            r#"E|"Buy signals are generated when RSI declines below the lower reference line and then rises above it" (p.168), sells mirrored"#,
            r#"X|Initial stop at the last support (resistance), moved after each break (p.83-88); reversed on the opposite signal, only closed when there is no support (resistance) on the stop side"#],
        notes: NOTE_RSI_LEVELS, claim: None },
    StrategyDef { id: "schmacd_rsi_div", name: "Chua RSI divergence, entry when RSI turns", group: "Day Trade Your Way to Financial Freedom",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "schmacd", rules: &[
            r#"E|"enter long as soon as RSI turns up from the second bottom" (p.169-170), mirrored"#,
            r#"X|Initial stop at the second divergence low (high), then moved after each break (p.83-88); reversed on the opposite signal"#],
        notes: NOTE_RSI_DIV, claim: None },
    StrategyDef { id: "schmacd_rank", name: "Chua signal ranking: trade the net score on a break of the previous day's high / low", group: "Day Trade Your Way to Financial Freedom",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "schmacd", rules: &[
            r#"F|"Each signal is assigned a value depending on the strength of those signals ... I add everything together" (p.178)"#,
            r#"E|"A break of the previous day's high triggers a signal to go long. A break of the previous day's low triggers a signal to go short" (p.179), on the side of the net score"#,
            r#"X|Initial stop at the last support (resistance), moved after each break (pp.77-79, 182-183); reversed by a filled entry of the other side"#],
        notes: NOTE_RANK, claim: None },
    StrategyDef { id: "schmacd_ma_pullback", name: "Chua pullback to the 20-day EMA in the trend", group: "Day Trade Your Way to Financial Freedom",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "schmacd", rules: &[
            r#"F|Uptrend: 20 EMA above 50 EMA (p.156, Fig. 9.3); option trend = 1: the slope of the 20 EMA (p.154, Fig. 9.1)"#,
            r#"E|"a pullback to this line could be a chance to add to a long position" (p.156), shorts mirrored"#,
            r#"X|"A break below the moving average line could be a trigger to exit long positions and go short" (p.156). By default the card only EXITS and leaves out "and go short"; option reverse = 1 is the printed sentence in full. The same line used alone as stop-and-reverse (p.154-156) is the card capttm_price_ma with short = 1"#],
        notes: NOTE_MA, claim: None },
    StrategyDef { id: "schmacd_stoch_x", name: "Chua stochastic %K / %D crossover, stop and reverse", group: "Day Trade Your Way to Financial Freedom",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "schmacd", rules: &[
            r#"E|"A long entry is generated when the %K line rises above the %D line, and a short is generated when the %K line drops below" (p.164)"#,
            r#"X|Always in the market: reversed on the opposite cross (p.164-165). No stop"#],
        notes: NOTE_STOCH_X, claim: None },
    StrategyDef { id: "schmacd_stoch_div", name: "Chua stochastic divergence, entry when %K turns", group: "Day Trade Your Way to Financial Freedom",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "schmacd", rules: &[
            r#"E|"A strong buy signal is given as soon as stochastic turns up from its second bottom" (p.165-166), mirrored"#,
            r#"X|Initial stop at the second divergence low (high), then moved after each break (p.83-88); reversed on the opposite signal"#],
        notes: NOTE_STOCH_DIV, claim: None },
    StrategyDef { id: "schmacd_obv_break", name: "Chua on-balance volume breaks to a new high or low", group: "Day Trade Your Way to Financial Freedom",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: "schmacd", rules: &[
            r#"E|"A buy signal is generated if OBV breaks out and reaches a new high" (p.171), sells mirrored"#,
            r#"X|Initial stop at the last support (resistance), moved after each break (p.83-88); reversed on the opposite signal, only closed when there is no support (resistance) on the stop side"#],
        notes: NOTE_OBV_BREAK, claim: None },
    StrategyDef { id: "schmacd_obv_div", name: "Chua on-balance volume divergence", group: "Day Trade Your Way to Financial Freedom",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: "schmacd", rules: &[
            r#"E|"A bearish divergence" / "an OBV bullish divergence" (p.171); long "once OBV turned up", stop below the low"#,
            r#"X|Initial stop at the second divergence low (high), then moved after each break (p.83-88); reversed on the opposite signal"#],
        notes: NOTE_OBV_DIV, claim: None },
    StrategyDef { id: "schmacd_ad_break", name: "Chua accumulation / distribution breakout confirmed by price", group: "Day Trade Your Way to Financial Freedom",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: "schmacd", rules: &[
            r#"E|"A break out of the A/D line to a new high ... Go long as soon as price action confirms the signal" (p.172)"#,
            r#"X|Initial stop at the last support (resistance), moved after each break (p.83-88); reversed on the opposite signal, only closed when there is no support (resistance) on the stop side"#],
        notes: NOTE_AD_BREAK, claim: None },
    StrategyDef { id: "schmacd_ad_div", name: "Chua accumulation / distribution divergence", group: "Day Trade Your Way to Financial Freedom",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: "schmacd", rules: &[
            r#"E|"a stronger signal occurs when the A/D line diverges from prices" (p.173)"#,
            r#"X|Initial stop at the second divergence low (high), then moved after each break (p.83-88); reversed on the opposite signal"#],
        notes: NOTE_AD_DIV, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        "schmacd_x" => Some(("schmacd_x", "Chua MACD crossover", "MACD 12/26/9, stop and reverse")),
        "schmacd_sr_break" => Some(("schmacd_sr_break", "Chua support / resistance breakout", "swing levels, trailing stop")),
        "schmacd_123" => Some(("schmacd_123", "Chua 1-2-3 reversal", "trend line, failed test, trailing stop")),
        "schmacd_line_pullback" => Some(("schmacd_line_pullback", "Chua pullback to a broken trend line", "trend line, short the rebound")),
        "schmacd_breakaway_gap" => Some(("schmacd_breakaway_gap", "Chua breakaway gap", "gap with volume")),
        "schmacd_cont_gap" => Some(("schmacd_cont_gap", "Chua continuation gap", "gap with volume")),
        "schmacd_exhaust_gap" => Some(("schmacd_exhaust_gap", "Chua exhaustion gap", "gap with volume")),
        "schmacd_triangle" => Some(("schmacd_triangle", "Chua triangles", "triangle break")),
        "schmacd_cup" => Some(("schmacd_cup", "Chua cup with handle", "breakout, measured target")),
        "schmacd_climax" => Some(("schmacd_climax", "Chua climactic volume", "volume reversal")),
        "schmacd_candle_long" => Some(("schmacd_candle_long", "Chua bullish candle patterns", "candle pattern, confirmed")),
        "schmacd_candle_short" => Some(("schmacd_candle_short", "Chua bearish candle patterns", "candle pattern, confirmed")),
        "schmacd_engulf_harami_short" => Some(("schmacd_engulf_harami_short", "Chua bearish engulfing harami", "break of the first low")),
        "schmacd_common_gap" => Some(("schmacd_common_gap", "Chua common gap fade", "gap with volume")),
        "schmacd_macd_div" => Some(("schmacd_macd_div", "Chua MACD divergence", "divergence, trailing stop")),
        "schmacd_mhist_div" => Some(("schmacd_mhist_div", "Chua MACD histogram divergence", "divergence, trailing stop")),
        "schmacd_rank" => Some(("schmacd_rank", "Chua signal ranking", "net score, previous day break")),
        "schmacd_rsi_levels" => Some(("schmacd_rsi_levels", "Chua RSI levels", "recross, trailing stop")),
        "schmacd_rsi_div" => Some(("schmacd_rsi_div", "Chua RSI divergence", "divergence, trailing stop")),
        "schmacd_ma_pullback" => Some(("schmacd_ma_pullback", "Chua pullback to the EMA", "trend, pullback entry")),
        "schmacd_stoch_x" => Some(("schmacd_stoch_x", "Chua stochastic crossover", "stop and reverse")),
        "schmacd_stoch_div" => Some(("schmacd_stoch_div", "Chua stochastic divergence", "divergence, trailing stop")),
        "schmacd_obv_break" => Some(("schmacd_obv_break", "Chua OBV breakout", "volume line, new high")),
        "schmacd_obv_div" => Some(("schmacd_obv_div", "Chua OBV divergence", "volume line divergence")),
        "schmacd_ad_break" => Some(("schmacd_ad_break", "Chua A/D breakout", "volume line, price confirms")),
        "schmacd_ad_div" => Some(("schmacd_ad_div", "Chua A/D divergence", "volume line divergence")),
        _ => None,
    }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    if id == "schmacd_sr_break" {
        return Some(vec![p("k", "Swing strength: bars on each side of a swing low / high", 2., 1., 10., 1.), p("size", "1 = risk 2 % of the account per trade (p.66-67), 0 = full position", 0., 0., 1., 1.),
            p("chase", "Entry limit: percent beyond the broken level, 0 = no limit (p.38, p.44: 0.71)", 0., 0., 5., 0.01)]);
    }
    if id == "schmacd_123" {
        return Some(vec![p("k", "Swing strength: bars on each side of a swing low / high", 2., 1., 10., 1.), p("n", "Bars in which the trend and its extremes are looked for", 100., 20., 500., 10.),
            p("entry", "0 = at the successful test (p.92-93), 1 = at the break of the last swing level (point 3)", 0., 0., 1., 1.)]);
    }
    let k = || p("k", "Swing strength: bars on each side of a swing low / high", 2., 1., 10., 1.);
    let vol = |d| p("vol", "Volume above the 20-day average, percent", d, 0., 500., 10.);
    match id {
        "schmacd_candle_long" => return Some(vec![p("pattern", "0 = engulfing, 1 = piercing, 2 = harami, 3 = three white soldiers, 4 = engulfing harami, 5 = morning star / abandoned baby, 6 = hammer, 7 = inverted hammer, 8 = dragonfly doji, 9 = gravestone doji, 10 = white marubozu, 11 = spinning top", 0., 0., 11., 1.), k(), p("upvol", "Hammer only: 1 = rising volume on the way up also confirms (p.125)", 0., 0., 1., 1.), p("depth", "Piercing / dark cloud only: 0 = any close inside the body before, instead of beyond its middle (Rotella pdf 322-323)", 1., 0., 1., 1.)]),
        "schmacd_candle_short" => return Some(vec![p("pattern", "0 = engulfing, 1 = dark cloud cover, 2 = harami, 3 = three black crows, 4 = engulfing harami, 5 = evening star / abandoned baby, 6 = shooting star, 7 = hanging man, 8 = gravestone doji, 9 = dragonfly doji, 10 = black marubozu, 11 = spinning top", 0., 0., 11., 1.), k(), p("depth", "Piercing / dark cloud only: 0 = any close inside the body before, instead of beyond its middle (Rotella pdf 322-323)", 1., 0., 1., 1.)]),
        "schmacd_engulf_harami_short" => return Some(vec![k()]),
        "schmacd_line_pullback" => return Some(vec![k(), p("n", "Bars in which the trend and its extremes are looked for", 100., 20., 500., 10.), p("tol", "Close to the line: percent", 0.5, 0., 5., 0.1)]),
        "schmacd_breakaway_gap" => return Some(vec![k(), vol(100.), p("days", "Days of congestion before the gap", 10., 2., 60., 1.), p("range", "Widest congestion, percent", 10., 1., 50., 1.)]),
        "schmacd_cont_gap" => return Some(vec![k(), vol(50.), p("days", "Confirming days of new extremes", 2., 1., 10., 1.), p("at_target", "1 = no sale at the projected point, the trail decides (p.103)", 0., 0., 1., 1.)]),
        "schmacd_exhaust_gap" => return Some(vec![k(), p("days", "Days for price to come back into the gap", 5., 1., 20., 1.)]),
        "schmacd_triangle" => return Some(vec![p("type", "0 = all three, 1 = ascending, 2 = descending, 3 = symmetrical", 0., 0., 3., 1.), k(), p("flat", "Flat side: points within percent", 1., 0., 5., 0.1), p("trend", "Bars for the prior trend (0 = no prior-trend condition, Rotella pdf 203)", 50., 0., 250., 5.), p("target", "0 = no profit target (Rotella pdf 203-205)", 1., 0., 1., 1.), p("shape", "1 = broadening formation instead of a triangle; Rotella calls it particularly dangerous (pdf 213)", 0., 0., 1., 1.)]),
        "schmacd_cup" => return Some(vec![p("n", "Bars the cup is looked for in", 120., 30., 500., 10.), p("depth", "Deepest cup, percent of the prior advance (38; extreme 62)", 38., 10., 62., 1.), p("tol", "Rims within percent", 3., 0., 15., 0.5), p("u", "Percent of cup bars in the bottom third", 20., 0., 60., 5.), k()]),
        "schmacd_climax" => return Some(vec![vol(100.), p("days", "Closes in a row in the run", 8., 2., 20., 1.), k()]),
        "schmacd_common_gap" => return Some(vec![k(), p("len", "Days of the volume average", 20., 5., 100., 1.), p("more", "Volume increase still allowed, percent", 0., 0., 100., 5.), p("confirm", "0 = support / resistance break, 1 = 1-2-3 reversal", 0., 0., 1., 1.)]),
        "schmacd_macd_div" => return Some(vec![k(), p("osc", "1 = 5-day less 10-day simple average instead of MACD (Rotella pdf 251)", 0., 0., 1., 1.)]),
        "schmacd_mhist_div" => return Some(vec![k(), p("double", "1 = double divergence only (p.163)", 0., 0., 1., 1.),
            p("zero", "1 = Elder's form: the histogram crosses zero between the two peaks, stop at the latest extreme (Come Into My Trading Room pp.106-107); swing strength and double are then not used", 0., 0., 1., 1.)]),
        "schmacd_rank" => return Some(vec![k(), p("days", "Days a breakout, RSI cross or divergence keeps its points (book silent)", 1., 1., 20., 1.)]),
        "schmacd_rsi_levels" => return Some(vec![k(), p("len", "RSI days (14; 9, 25, 7 named)", 14., 2., 50., 1.), p("lo", "Lower line (30; bear 20, bull 40)", 30., 5., 50., 5.), p("hi", "Upper line (70; bear 60, bull 80)", 70., 50., 95., 5.)]),
        "schmacd_rsi_div" => return Some(vec![k(), p("len", "RSI days (9 in the example)", 9., 2., 50., 1.), p("zone", "1 = first bottom below 30 and second above it; sells: first top above 70 (p.169-170)", 0., 0., 1., 1.)]),
        "schmacd_ma_pullback" => return Some(vec![p("len", "Line: EMA days (20; 10, 50, 100, 200 named)", 20., 2., 250., 1.), p("slow", "Long EMA of the trend (50)", 50., 5., 250., 5.),
            p("tol", "How close the pullback must come, percent above (below) the line; 0 = touch", 0., 0., 5., 0.1), p("reverse", "1 = a break of the line also opens the opposite position (p.156)", 0., 0., 1., 1.),
            p("trend", "0 = 20 EMA against 50 EMA; 1 = slope of the line (p.154)", 0., 0., 1., 1.), crate::connors::fill_param()]),
        "schmacd_stoch_x" => return Some(vec![p("len", "%K days (5; 10 and 14 named)", 5., 2., 50., 1.), p("smooth", "%D days (3; 14/8 named, p.164)", 3., 2., 20., 1.), crate::connors::fill_param()]),
        "schmacd_stoch_div" => return Some(vec![k(), p("len", "%K days (5; 10 and 14 named)", 5., 2., 50., 1.), p("zone", "1 = first extreme beyond 20 / 80, second inside (p.165-166)", 0., 0., 1., 1.)]),
        "schmacd_obv_break" | "schmacd_ad_break" => return Some(vec![k(), p("len", "Bars the new high / low is measured over", 20., 5., 250., 5.)]),
        "schmacd_obv_div" => return Some(vec![k(), p("avg", "1 = divergence read on the 10-day minus the 25-day average of the volume line (Gujral and Khemariya p.197-198 chart; off by default)", 0., 0., 1., 1.)]),
        "schmacd_ad_div" => return Some(vec![k()]),
        _ => {}
    }
    reviewed(id).then(|| vec![p("fast", "Fast EMA days (12)", 12., 2., 50., 1.), p("slow", "Slow EMA days (26)", 26., 5., 100., 1.), p("sig", "Signal EMA days (9)", 9., 2., 50., 1.),
        crate::connors::fill_param()])
}

/// EMA started from the simple average of its first n values, as p.154 prints (R4 #1181); leading NaN are skipped, NaN until then.
fn ema(v: &[f64], n: usize) -> Vec<f64> {
    let mut o = vec![f64::NAN; v.len()];
    let f = v.iter().position(|x| !x.is_nan()).unwrap_or(v.len());
    if v.len() - f < n { return o; }
    o[f + n - 1] = v[f..f + n].iter().sum::<f64>() / n as f64;
    for i in f + n..v.len() { o[i] = o[i - 1] + 2. / (n as f64 + 1.) * (v[i] - o[i - 1]); }
    o
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if (!reviewed(id) && !basket_only(id)) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    if id == "schmacd_sr_break" {
        let (sup, res) = swing_levels(x, g("k").round().max(1.) as usize);
        let mut sig = vec![None; x.c.len()];
        for t in 1..x.c.len() {
            if x.c[t] > res[t] && x.c[t - 1] <= res[t] && sup[t] < x.c[t] { sig[t] = Some((sig_open(1.0, sup[t]), res[t])); }
            else if x.c[t] < sup[t] && x.c[t - 1] >= sup[t] && res[t] > x.c[t] { sig[t] = Some((sig_open(-1.0, res[t]), sup[t])); }
        }
        return Some(sr_trades(x, from, to, &sig, &sup, &res, g("chase") / 100.0, if g("size") >= 0.5 { 0.02 } else { 0.0 }, false));
    }
    if id == "schmacd_123" {
        let (k, n, brk) = (g("k").round().max(1.) as usize, g("n").round().max(10.) as usize, g("entry") >= 0.5);
        let (sup, res) = swing_levels(x, k);
        let neg = |v: &[f64]| v.iter().map(|a| -a).collect::<Vec<f64>>();
        let long = one_two_three(&x.h, &x.l, &x.c, k, n, brk);
        let short = one_two_three(&neg(&x.l), &neg(&x.h), &neg(&x.c), k, n, brk);
        let sig: Vec<_> = long.iter().zip(&short).map(|(l, s)| match (l, s) {
            (Some(stop), _) => Some((sig_open(1.0, *stop), 0.0)),
            (_, Some(stop)) => Some((sig_open(-1.0, -stop), 0.0)),
            _ => None,
        }).collect();
        return Some(sr_trades(x, from, to, &sig, &sup, &res, 0.0, 0.0, false));
    }
    if ["schmacd_line_pullback", "schmacd_breakaway_gap", "schmacd_cont_gap", "schmacd_exhaust_gap"].contains(&id) {
        let (sup, res) = swing_levels(x, g("k").round().max(1.) as usize);
        let sig = gap_signals(id, x, &sup, &res, &g);
        let hold = id == "schmacd_cont_gap" && g("at_target") >= 0.5;
        return Some(sr_trades(x, from, to, &sig, &sup, &res, 0.0, 0.0, hold));
    }
    if ["schmacd_candle_long", "schmacd_candle_short", "schmacd_engulf_harami_short"].contains(&id) {
        let brk = id == "schmacd_engulf_harami_short";
        let pat = if brk { 4 } else { g("pattern").round() as i64 };
        return Some(candle_trades(x, from, to, pat, g("k").round().max(1.) as usize, id != "schmacd_candle_long", brk, id == "schmacd_candle_long" && g("upvol") >= 0.5, if !brk && g("depth") < 0.5 { 0.0 } else { 0.5 }));
    }
    if ["schmacd_triangle", "schmacd_cup", "schmacd_climax"].contains(&id) {
        let (sup, res) = swing_levels(x, g("k").round().max(1.) as usize);
        return Some(sr_trades(x, from, to, &pattern_signals(id, x, &g), &sup, &res, 0.0, 0.0, false));
    }
    if id == "schmacd_ma_pullback" {
        let line = ema(&x.c, g("len").round().max(2.) as usize);
        let slow = ema(&x.c, g("slow").round().max(2.) as usize);
        let slope = g("trend") >= 0.5;
        let up: Vec<i8> = (0..x.c.len()).map(|t| {
            let d = if t == 0 { f64::NAN } else if slope { line[t] - line[t - 1] } else { line[t] - slow[t] };
            if d > 0. { 1 } else if d < 0. { -1 } else { 0 }
        }).collect();
        let tgt = pullback_state(&x.h, &x.l, &x.c, &line, &up, g("tol") / 100.0, g("reverse") >= 0.5);
        return Some(target_trades(x, &tgt, from, to, false, "close through the average"));
    }
    if id == "schmacd_stoch_x" {
        let (k, d) = stoch(x, g("len").round().max(2.) as usize, g("smooth").round().max(2.) as usize); // 1 day: %D = %K, never a cross
        let mut tgt = vec![0i8; x.c.len()];
        for t in 1..x.c.len() {
            tgt[t] = tgt[t - 1];
            if k[t] > d[t] && k[t - 1] <= d[t - 1] { tgt[t] = 1; } else if k[t] < d[t] && k[t - 1] >= d[t - 1] { tgt[t] = -1; }
        }
        return Some(target_trades(x, &tgt, from, to, false, "opposite crossover"));
    }
    if id == "schmacd_rank" {
        let (sup, res) = swing_levels(x, g("k").round().max(1.) as usize);
        return Some(sr_trades(x, from, to, &rank_signals(x, &sup, &res, &g), &sup, &res, 0.0, 0.0, false));
    }
    if ["schmacd_macd_div", "schmacd_mhist_div", "schmacd_rsi_levels", "schmacd_rsi_div", "schmacd_stoch_div", "schmacd_obv_break", "schmacd_obv_div", "schmacd_ad_break", "schmacd_ad_div"].contains(&id) {
        let (sup, res) = swing_levels(x, g("k").round().max(1.) as usize);
        return Some(sr_trades(x, from, to, &osc_signals(id, x, &sup, &res, &g), &sup, &res, 0.0, 0.0, false));
    }
    if id == "schmacd_common_gap" {
        let (sup, res) = swing_levels(x, g("k").round().max(1.) as usize);
        return Some(sr_trades(x, from, to, &common_gap_signals(x, &sup, &res, &g), &sup, &res, 0.0, 0.0, false));
    }
    let (f, s, sg) = (g("fast").round().max(2.) as usize, g("slow").round().max(3.) as usize, g("sig").round().max(2.) as usize);
    let (ef, es) = (ema(&x.c, f), ema(&x.c, s));
    let macd: Vec<f64> = ef.iter().zip(&es).map(|(a, b)| a - b).collect();
    let sl = ema(&macd, sg);
    let warm = s + sg;
    let mut tgt = vec![0i8; x.c.len()];
    for t in 1..x.c.len() {
        tgt[t] = tgt[t - 1];
        if t < warm { continue; }
        let (d, d0) = (macd[t] - sl[t], macd[t - 1] - sl[t - 1]);
        if d > 0. && d0 <= 0. { tgt[t] = 1; } else if d < 0. && d0 >= 0. { tgt[t] = -1; }
    }
    Some(target_trades(x, &tgt, from, to, false, "opposite crossover"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn rank_enters_only_on_a_break_of_the_signal_days_extreme() {
        let r = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&r, &r, &[]);
        let t = run("schmacd_rank", &x, 0, 1499, &Params::new()).unwrap();
        assert!(!t.is_empty());
        for t in &t {
            let (i, d) = (t.legs[0].i, t.dir);
            assert!(if d > 0. { r[i].high >= r[i - 1].high } else { r[i].low <= r[i - 1].low });
        }
    }
    #[test]
    fn stoch_x_takes_smooth_1_as_2() {
        let r = super::super::sctraub::tests::bars(300);
        let x = Ctx::new(&r, &r, &[]);
        let t = |v: f64| run("schmacd_stoch_x", &x, 0, 299, &Params::from([("smooth".to_string(), v)])).unwrap().iter().map(|t| (t.legs[0].i, t.exit_i)).collect::<Vec<_>>();
        assert!(!t(1.).is_empty() && t(1.) == t(2.));
    }
    #[test]
    fn ema_starts_from_the_simple_average() {
        let e = ema(&[f64::NAN, 1., 2., 6., 7.], 3);
        assert!(e[..3].iter().all(|x| x.is_nan()));
        assert_eq!(&e[3..], &[3., 5.]);
    }
    #[test]
    fn reverses_on_each_crossover() {
        let r: Vec<Row> = (0..800).map(|i| { let f = i as f64; let c = 100. + 9. * (f / 7.).sin() + 4. * (f / 2.1).cos() + 0.02 * f;
            Row { ticker: "T".into(), date: format!("{:05}", i), open: c + 0.3, high: c + 1.5, low: c - 1.5, close: c, volume: None } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("schmacd_x", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 10);
        for w in t.windows(2) { assert!(w[1].dir == -w[0].dir); }
        assert!(run("schmacd_y", &x, 0, 5, &Params::new()).is_none());
    }
    #[test]
    fn bullish_engulfing_confirmed_by_a_gap() {
        // falling closes, black 70 -> 69, white engulfing it, then a gap above its high
        let mut q: Vec<(f64, f64, f64, f64)> = (0..30).map(|i| { let c = 100. - i as f64; (c + 0.5, c + 1., c - 0.5, c) }).collect();
        q.extend([(70., 70.5, 68.5, 69.), (68.5, 71., 68., 70.5), (72., 73., 71.5, 72.5), (73., 74., 72., 73.5)]);
        let r: Vec<Row> = q.iter().enumerate().map(|(i, q)| Row { ticker: "T".into(), date: format!("{i:05}"), open: q.0, high: q.1, low: q.2, close: q.3, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("schmacd_candle_long", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!((t.len(), t[0].dir, t[0].legs[0].i, t[0].legs[0].px), (1, 1.0, 33, 73.));
        assert!(run("schmacd_candle_short", &x, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
    }
    #[test]
    fn shooting_star_opens_above_the_previous_high() {
        let go = |open: f64| {
            let mut q: Vec<(f64, f64, f64, f64)> = (0..30).map(|i| { let c = 70. + i as f64; (c - 0.5, c + 1., c - 0.5, c) }).collect();
            q.extend([(open, 103., open - 0.1, open + 0.1), (99., 99.2, 97., 97.5), (97.4, 97.6, 96., 96.5)]);
            let r: Vec<Row> = q.iter().enumerate().map(|(i, q)| Row { ticker: "T".into(), date: format!("{i:05}"), open: q.0, high: q.1, low: q.2, close: q.3, volume: Some(if i == 31 { 2000. } else { 1000. }) }).collect();
            let x = Ctx::new(&r, &r, &[]);
            run("schmacd_candle_short", &x, 0, r.len() - 1, &Params::from([("pattern".to_string(), 6.)])).unwrap().len()
        };
        assert_eq!((go(100.5), go(100.)), (1, 0));
    }
    #[test]
    fn breakout_stop_and_trail() {
        let q = [(10., 11., 9., 10.), (10., 10.5, 8., 9.), (9., 12., 9., 11.), (11., 11.5, 10., 11.), (11., 13., 11., 12.5), (12.6, 14., 12., 13.), (13., 13., 7., 7.5)];
        let r: Vec<Row> = q.iter().enumerate().map(|(i, q)| Row { ticker: "T".into(), date: format!("{i:05}"), open: q.0, high: q.1, low: q.2, close: q.3, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        // k = 1: support 8 (bar 1), resistance 12 (bar 2); bar 4 closes above it, entry at bar 5's open, stopped at 8 on bar 6
        let t = run("schmacd_sr_break", &x, 0, 6, &Params::from([("k".to_string(), 1.)])).unwrap();
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i), (1.0, 5, 12.6, 6));
        assert_eq!(t[0].exit_px, 8.0);
    }
    #[test]
    fn one_two_three_long() {
        // A = high 20, B = swing high 16, C = low 8, close 13 breaks the line, test low 10 confirmed one bar later
        let h = [18., 20., 15., 16., 12., 10., 14., 12., 13.];
        let l = [17., 18., 13., 14., 10., 8., 11., 10., 11.];
        let c = [17.5, 19., 14., 15., 11., 9., 13., 11., 12.];
        let s = one_two_three(&h, &l, &c, 1, 8, false);
        assert_eq!(s[8], Some(10.));
    }
    #[test]
    fn climax_after_a_falling_run() {
        let mut q: Vec<(f64, f64)> = (0..21).map(|i| (130. - i as f64, 100.)).collect();
        q.extend([(109., 300.), (110., 100.)]);
        let r: Vec<Row> = q.iter().enumerate().map(|(i, q)| Row { ticker: "T".into(), date: format!("{i:05}"), open: q.0, high: q.0 + 0.5, low: q.0 - 0.5, close: q.0, volume: Some(q.1) }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("schmacd_climax", &x, 0, 22, &Params::new()).unwrap();
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px), (1.0, 22, 110.0));
    }
    #[test]
    fn exhaustion_gap_stop_order() {
        // 21 falling days, a gap down on double volume, next bar trades back up through the gap day's high
        let mut q: Vec<(f64, f64, f64, f64, f64)> = (0..21).map(|i| { let c = 130. - i as f64; (c, c + 0.5, c - 0.5, c, 100.) }).collect();
        q.extend([(105., 106., 104., 105., 300.), (105., 108., 104.5, 107., 100.)]);
        let r: Vec<Row> = q.iter().enumerate().map(|(i, q)| Row { ticker: "T".into(), date: format!("{i:05}"), open: q.0, high: q.1, low: q.2, close: q.3, volume: Some(q.4) }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("schmacd_exhaust_gap", &x, 0, 22, &Params::new()).unwrap();
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px), (1.0, 22, 106.0));
    }

    #[test]
    fn divergence_needs_a_lower_low_and_a_higher_indicator() {
        // lows 8 (bar 2) then 7 (bar 6), indicator higher at the second: signal on the bar that confirms it, stop 7
        let l = [10., 9., 8., 9., 10., 9., 7., 9., 10.];
        let ind = [5., 4., 1., 4., 5., 4., 2., 4., 5.];
        let s = divergence(&l, &ind, 1, f64::NAN, true, false);
        assert_eq!((s[7], s.iter().flatten().count()), (Some(7.), 1));
        assert!(divergence(&l, &[5., 4., 3., 4., 5., 4., 2., 4., 5.], 1, f64::NAN, true, false).iter().flatten().next().is_none());
    }

    #[test]
    fn flat_percent_k_equals_percent_d() {
        for close in 1..97 {
            let r: Vec<Row> = (0..8).map(|i| Row { ticker: "T".into(), date: format!("{i:05}"), open: 1., high: 97., low: 0., close: close as f64, volume: None }).collect();
            let (k, d) = stoch(&Ctx::new(&r, &r, &[]), 5, 3);
            assert_eq!(k[7], d[7]);
        }
    }

    #[test]
    fn opposite_signal_without_a_stop_still_closes() {
        // long then an exit-only short, and the mirror: closed at the next open, nothing opened
        for d in [1.0, -1.0] {
            let c = [10., 11., 12., 12.];
            let r: Vec<Row> = (0..4).map(|i| Row { ticker: "T".into(), date: format!("{i:05}"), open: [10., 10., 12., 12.][i], high: 13., low: 8., close: c[i], volume: None }).collect();
            let x = Ctx::new(&r, &r, &[]);
            let (sup, res) = ([f64::NAN; 4], [f64::NAN; 4]);
            let sig = [Some((sig_open(d, if d > 0. { 7. } else { 14. }), 0.)), Some((level_sig(-d, f64::NAN, 11.), 0.)), None, None];
            let t = sr_trades(&x, 0, 3, &sig, &sup, &res, 0.0, 0.0, false);
            assert_eq!((t.len(), t[0].dir, t[0].exit_i, t[0].exit_px, t[0].open), (1, d, 2, 12., false));
        }
    }

    #[test]
    fn pullback_enters_in_the_trend_and_leaves_on_a_break() {
        let line = [10.; 5];
        let (h, l, c) = ([12., 12., 12., 12., 12.], [11., 11., 10., 9., 9.], [11., 11.5, 10.5, 9.5, 9.]);
        assert_eq!(pullback_state(&h, &l, &c, &line, &[1; 5], 0., false), [0, 0, 1, 0, 0]);
        assert_eq!(pullback_state(&h, &l, &c, &line, &[1; 5], 0., true), [0, 0, 1, -1, -1]);
    }

    #[test]
    fn marubozu_and_spinning_top_after_a_decline() {
        // 23 falling bars with bodies of 4, then the single candle, then a gap up as the confirmation
        let mut b: Vec<[f64; 4]> = (0..23).map(|i| { let o = 200. - 3. * i as f64; [o, o + 1., o - 5., o - 4.] }).collect();
        let run = |b: &[[f64; 4]], pat| {
            let col = |k: usize| b.iter().map(|r| r[k]).collect::<Vec<f64>>();
            let (o, h, l, c) = (col(0), col(1), col(2), col(3));
            super::candle_signals(&o, &h, &l, &c, &vec![None; b.len()], &vec![0.; b.len()], pat, false, false, false, 0.5).iter().position(Option::is_some)
        };
        b.extend([[130., 140.5, 129.5, 140.], [142., 144., 141., 143.]]);
        assert_eq!((run(&b, 10), run(&b, 11)), (Some(24), None));
        b[23] = [130., 134., 127., 131.];
        assert_eq!((run(&b, 10), run(&b, 11)), (None, Some(24)));
        // p.130/140: a higher close with no gap and no marubozu does not confirm (it would confirm a doji)
        b[24] = [133., 137., 132., 134.5];
        assert_eq!(run(&b, 11), None);
        b[23] = [130., 140.5, 129.5, 140.];
        b[24] = [139., 145., 138., 141.];
        assert_eq!(run(&b, 10), None);
    }
}


pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "schmacd" && (reviewed(def.id) || basket_only(def.id)),
    label: "Chua shows these rules on US stocks (the MACD crossover on daily KLAC); they run on stocks, indices and ETFs, US and India.",
    basis: "Sammy Chua, Day Trade Your Way to Financial Freedom, ch.7 pp.66-67, 83-88, ch.9 pp.158-159 and Fig. 6.1; independent check authors/catalog-1214/K2w/schmacd_ref.py",
};
