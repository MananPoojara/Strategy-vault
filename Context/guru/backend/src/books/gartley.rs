//! Jea Yu, "Trading Full Circle" (book id `tfcyu`, catalogue row D000732), Appendix A "Harmonic Patterns" by Suri Duddella (pdf pp.239, 245-247): the daily Bullish / Bearish Gartley.
//! Swing points are 1-bar pivots (p.239); X-A-B-C-D with B at 0.382-0.618 of XA, C at 0.618 of AB, D at 0.618-0.786 of XA or 1.27-1.62 of BC (p.245-246); entry one tick beyond the confirmation
//! bar; stop a few ticks beyond X; first target the level A (p.247). R4 #1260 (29 Dec 2026): SPY and indexes with the market tick; AB=CD, ABC and Butterfly added. Lane K6 (17 Dec 2026), reference authors/conv-1214/K6/gartley_ref.py. Replaces no existing card (smcv1_patterns is catalogue-only).
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

use crate::books::k4x::Fb;
pub const BOOK: &str = "tfcyu";
const ID: &str = "tfcyu_gartley";
const GAP: &str = "tfcyu_gap_overnight";
const HAMMER: &str = "tfcyu_hammer";
const PUP: &str = "tfcyu_pup";
const MINIPUP: &str = "tfcyu_minipup";
const DAILY: [(&str, &str); 3] = [
    (HAMMER, "[3 counted unstated choices (R4 #1260, #1270); UNVERIFIED, no printed trade list or statistic] Printed (Yu, D000732 pdf p.99-101 and 224-225): a hammer (tail at least twice the body) after three or more red candles; the next candle must close at or above the high of the hammer candle: buy at that close. Target the 5-day average, or the lower Bollinger band (20, 2) when the hammer closed below it; stop the low of the hammer body. Short = the shooting star mirror (close at or below the low of the star). This is the close-confirmed form of pdf 101: the form of pdf 224-225 (an intraday trigger above the hammer body) is not run, because on daily bars the order of entry and stop inside the bar is unknown for more than a third of its fills (R4 #240, #1270). A day that touches both the stop and the target counts as the stop. Choices: (1) the tail is also longer than the other wick; (2) 'way below' the band = a hammer close below it; (3) of the two printed stops (hammer body low, or the lower band) the body low is used."),
    (PUP, "[4 counted unstated choices (R4 #1260); UNVERIFIED, no printed trade list or statistic] Printed (Yu, D000732 pdf p.104, 114-121): with the 5- and 15-day averages in a trend, the 5-average goes flat, the stochastics (15, 3, 5) cross back up and a candle closes through the 5-average: buy that close; trail by a close under the 5-average; inverse pup = the mirror. Run on daily bars ('any time frame'). Choices: (1) flat = the 5-average moved less than the 15-average over the 3 bars before; (2) the 15-average still trends = it moved in the trend's direction over those 3 bars; (3) the stochastic cross is on this bar or one of the 2 before; (4) volume = above the average of the 20 bars before."),
    (MINIPUP, "[4 counted unstated choices (R4 #1260); UNVERIFIED, no printed trade list or statistic] Printed (Yu, D000732 pdf p.104, 116-118, 121-123): with the averages rising, %D (15, 3) stalls while the slow line (5) rises, the pullback holds the 5-average and %D turns up again instead of crossing down: buy; the break of the 5-average is the stop (read as a close), the upper Bollinger band (20, 2) the target; mirror for the short. Run on daily bars. Choices: (1) stall = %D did not rise on the bar before while the slow line did; (2) holds = that bar reached the 5-average and both closes stayed on the trend side; (3) volume = above the average of the 20 bars before; (4) rising = both the 5- and 15-day average rose on the entry bar."),
];
const FILL: &str = "tfcyu_gapfill";
const STOCH: &str = "tfcyu_stoch";
const CROSS: &str = "tfcyu_cross";
const PANIC: &str = "tfcyu_panic";
const SQZ: &str = "tfcyu_squeeze20";
const TIGHT: &str = "tfcyu_tighten";
const TIGHT_NOTE: &str = "[3 counted unstated choices (R4 #1338); UNVERIFIED, no printed trade list or statistic] Printed (Yu, D000732 pdf p.193, Channel Tightening Play): a downtrending stock bounces off the 5-minute lower Bollinger band; the 5-minute 5-average slopes up to form a stochastic (15, 3, 5) mini pup and a candle closes above that average; enter on the 1-minute stochastic cross up. Primary targets: the 1- or 5-minute upper Bollinger band (20 periods, 2 standard deviations, p.104 and p.110), whichever comes first. Stop: violation of the 5-minute 5-average. Short side mirrored. Choices: (1) downtrend = the 15-average fell over the 3 bars before and the 5-average is below it; (2) the bounce (a 5-minute low at the band) and the return of %D through 20 are on the signal bar or the three before; (3) violation = a 5-minute close beyond the average. Targets use the bands of the last completed bars; no entry when the close is already there. The pivots and sticky 2.50 levels the page also lists are not used. Volume is not read (index minutes carry none). One trade per 5-minute setup bar; fill at the signal close; flat at the close.";

/// 5-minute channel tightening entered on a 1-minute stochastic cross.
fn tighten(one: &Fb, five: &Fb, from: usize) -> Vec<Trade> {
    let st = |b: &Fb| crate::books::ws5::stoch(&b.h, &b.l, &b.c, 15, 3, 5);
    let ((k1, s1), (k5, s5), a5, a15) = (st(one), st(five), sma(&five.c, 5), sma(&five.c, 15));
    // the nearer of the 1- and 5-minute bands of the bars completed before minute t (`done` 5-minute bars)
    let near = |d: f64, t: usize, done: usize| { let (a, b) = (band2(&one.c, t - 1, d), band2(&five.c, done - 1, d)); if d > 0.0 { a.min(b) } else { a.max(b) } };
    let mut out = vec![];
    let mut pos: Option<(f64, usize)> = None;
    let (mut j, mut used) = (0, usize::MAX);
    for t in 1..one.c.len() {
        let was = j;
        while j < five.c.len() && (five.day[j], five.stamp[j]) <= (one.day[t], one.stamp[t]) { j += 1; }
        if j < 24 { continue; }
        let q = j - 1;
        if let Some((d, e)) = pos {
            let tgt = near(d, t, was);
            let best = if d > 0.0 { one.h[t] } else { one.l[t] };
            let (px, why, at_close) = if d * (best - tgt) >= 0.0 { (if d * (one.o[t] - tgt) >= 0.0 { one.o[t] } else { tgt }, "target (Bollinger band)", false) }
                else if j > was && d * gap(five.c[q], a5[q]) < 0.0 { (one.c[t], "close beyond the 5-bar average", true) }
                else if one.last[t] { (one.c[t], "day end", true) }
                else { continue };
            out.push(one.emit(crate::intraday::day_trade(d, one.day[e], one.c[e], one.day[t], px, why, "close", false), e, true, t, at_close));
            pos = None;
            continue;
        }
        if one.day[t] < from || one.last[t] || q == used || five.day[q] != one.day[t] { continue; }
        for d in [1.0f64, -1.0] {
            let m = |v: f64| if d > 0.0 { v } else { 100.0 - v };
            let setup = d * gap(a15[q - 1], a15[q - 4]) < 0.0 && d * gap(a5[q], a15[q]) < 0.0 && d * gap(a5[q], a5[q - 1]) > 0.0 && d * gap(five.c[q], a5[q]) > 0.0
                && (q - 3..=q).any(|i| d * gap(if d > 0.0 { five.l[i] } else { five.h[i] }, band2(&five.c, i, -d)) <= 0.0)
                && m(k5[q]) >= 20.0 && (q - 3..q).any(|i| m(k5[i]) < 20.0) && d * gap(k5[q], s5[q]) > 0.0;
            if setup && d * gap(k1[t], s1[t]) > 0.0 && d * gap(k1[t - 1], s1[t - 1]) <= 0.0 && d * gap(near(d, t + 1, j), one.c[t]) > 0.0 {
                pos = Some((d, t));
                used = q;
                break;
            }
        }
    }
    out
}
const PANIC_NOTE: &str = "[4 counted unstated choices (R4 #1260); UNVERIFIED, no printed trade list or statistic] Printed (Yu, D000732 pdf p.106, 195-196): a one-minute hammer closing at or above the lower Bollinger band and the one-minute stochastic (15, 3, 5) crossing up through 20: buy; targets the one-minute 20-average, then the upper band; stop a violation of the hammer body low (no wait for the close) or a one-minute close below the lower band. Momentum top short = the mirror. Option range = 1 (p.199-202, range scalp): only the close beyond the band stops. Choices: (1) the hammer's low reaches the band; (2) the stochastic crosses on the hammer bar or within the three bars after it; (3) hammer = tail at least twice the body and longer than the other wick; (4) half out at each target. Volume is not read (index minutes carry none). Entry at the signal close; a minute touching stop and target counts as the stop; flat at the close.";
const SQZ_NOTE: &str = "[4 counted unstated choices (R4 #1260); UNVERIFIED, no printed trade list or statistic] Printed (Yu, D000732 pdf p.107, 197-199): buy stop 0.20 above the upper daily Bollinger band (option band60 = 1: the 60-minute band), stop on the slip back through that level, out before the one-minute stochastic slips under 80; mirror 0.20 below the lower band. 0.20 is a dollar amount, so SPY only. Choices: (1) the band of the completed bars, not the forming one; (2) slip back = a one-minute close back inside the level; (3) stochastic slip = %K (15, 3) goes from 80 or above to below 80 (mirror 20); (4) first trigger of each side per day. Flat at the close.";

/// Mean and 2 standard deviations of the 20 values ending before `i`, moved to `side`.
fn band_before(v: &[f64], i: usize, side: f64) -> f64 {
    if i < 20 { return f64::NAN; }
    let w = &v[i - 20..i];
    let m = w.iter().sum::<f64>() / 20.;
    m + side * 2. * (w.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / 20.).sqrt()
}

/// One-minute hammer at the band with the stochastic back through 20 (mirror at 80).
fn panic_bottom(b: &Fb, from: usize, range: bool) -> Vec<Trade> {
    let (k, _) = crate::books::ws5::stoch(&b.h, &b.l, &b.c, 15, 3, 5);
    let mut out = vec![];
    // side, entry bar, hammer body low, parts already sold
    let mut pos: Option<(f64, usize, f64, Vec<(usize, f64, f64)>)> = None;
    let mut arm: [Option<(usize, f64)>; 2] = [None, None];
    for t in 20..b.c.len() {
        if b.day[t - 1] != b.day[t] { arm = [None, None]; }
        if let Some((d, e, stop, parts)) = pos.as_mut() {
            let (d, e, stop) = (*d, *e, *stop);
            let (worst, best) = if d > 0.0 { (b.l[t], b.h[t]) } else { (b.h[t], b.l[t]) };
            let mut ex: Option<(f64, &str)> = None;
            if !range && d * (b.o[t] - stop) <= 0.0 { ex = Some((b.o[t], "stop (hammer body)")); }
            else if !range && d * (worst - stop) <= 0.0 { ex = Some((stop, "stop (hammer body)")); }
            else {
                // targets as they stood before this bar: the average, then the far band
                loop {
                    let w = &b.c[t - 20..t];
                    let tgt = if parts.is_empty() { w.iter().sum::<f64>() / 20. } else { band_before(&b.c, t, d) };
                    if !(d * (best - tgt) >= 0.0) { break; }
                    let px = if d * (b.o[t] - tgt) >= 0.0 { b.o[t] } else { tgt };
                    if parts.is_empty() { parts.push((b.day[t], px, 0.5)); } else { ex = Some((px, "target (band)")); break; }
                }
                if ex.is_none() && d * (b.c[t] - band_before(&b.c, t + 1, -d)) < 0.0 { ex = Some((b.c[t], "close beyond the band")); }
            }
            if ex.is_none() && b.last[t] { ex = Some((b.c[t], "day end")); }
            if let Some((px, why)) = ex {
                let mut parts = std::mem::take(parts);
                let left = 1.0 - parts.iter().map(|p| p.2).sum::<f64>();
                parts.push((b.day[t], px, left));
                let avg = parts.iter().map(|p| p.1 * p.2).sum();
                let mut tr = crate::intraday::day_trade(d, b.day[e], b.c[e], b.day[t], avg, why, "close", false);
                if parts.len() > 1 { tr.exits = parts; }
                out.push(b.emit(tr, e, true, t, why == "day end" || why == "close beyond the band"));
                pos = None;
            }
            continue;
        }
        for (side, d) in [(0, 1.0f64), (1, -1.0)] {
            let up = d > 0.0;
            let body = (b.c[t] - b.o[t]).abs();
            let tail = if up { b.o[t].min(b.c[t]) - b.l[t] } else { b.h[t] - b.o[t].max(b.c[t]) };
            let other = if up { b.h[t] - b.o[t].max(b.c[t]) } else { b.o[t].min(b.c[t]) - b.l[t] };
            let edge = band_before(&b.c, t + 1, -d);
            if tail > 0.0 && tail >= 2.0 * body - 1e-9 && tail > other && d * (if up { b.l[t] } else { b.h[t] } - edge) <= 0.0 && d * (b.c[t] - edge) >= 0.0 {
                arm[side] = Some((t, if up { b.o[t].min(b.c[t]) } else { b.o[t].max(b.c[t]) }));
            }
            let Some((h, stop)) = arm[side] else { continue };
            if t - h > 3 || d * (b.c[t] - stop) < 0.0 { arm[side] = None; continue; }
            let m = |v: f64| if up { v } else { 100.0 - v };
            if !(m(k[t - 1]) < 20.0 && m(k[t]) >= 20.0) { continue; }
            arm[side] = None;
            let mid = b.c[t - 19..=t].iter().sum::<f64>() / 20.;
            if pos.is_some() || b.day[t] < from || b.last[t] || !(d * (mid - b.c[t]) > 0.0) || !(d * (b.c[t] - stop) > 0.0 || range) { continue; }
            pos = Some((d, t, stop, vec![]));
        }
    }
    out
}

/// Stop entry 0.20 beyond the daily (or 60-minute) band on 1-minute bars.
fn squeeze(x: &Ctx, b: &Fb, hour: Option<&Fb>, from: usize) -> Vec<Trade> {
    let (k, _) = crate::books::ws5::stoch(&b.h, &b.l, &b.c, 15, 3, 5);
    let mut out = vec![];
    let mut pos: Option<(f64, usize, f64, f64)> = None; // side, entry bar, price, level
    let mut used = [false; 2];
    let mut j = 0;
    for t in 1..b.c.len() {
        if b.day[t - 1] != b.day[t] { used = [false; 2]; }
        if let Some(h) = hour { while j < h.c.len() && (h.day[j], h.stamp[j]) < (b.day[t], b.stamp[t]) { j += 1; } }
        for (side, d) in [(0, 1.0f64), (1, -1.0)] {
            if pos.is_some() || used[side] || b.day[t] < from { continue; }
            let level = d * 0.20 + match hour { Some(h) => band_before(&h.c, j, d), None => band_before(&x.c, b.day[t], d) };
            let (best, o) = (if d > 0.0 { b.h[t] } else { b.l[t] }, b.o[t]);
            if !(d * (best - level) >= 0.0) { continue; }
            used[side] = true;
            pos = Some((d, t, if d * (o - level) > 0.0 { o } else { level }, level));
        }
        let Some((d, e, px, level)) = pos else { continue };
        let m = |v: f64| if d > 0.0 { v } else { 100.0 - v };
        let why = if d * (b.c[t] - level) < 0.0 { Some("back through the level") } else if t > e && m(k[t - 1]) >= 80.0 && m(k[t]) < 80.0 { Some("stochastic slips") } else if b.last[t] { Some("day end") } else { None };
        if let Some(why) = why {
            out.push(b.emit(crate::intraday::day_trade(d, b.day[e], px, b.day[t], b.c[t], why, "stop", false), e, false, t, true));
            pos = None;
        }
    }
    out
}
const STOCH_NOTE: &str = "[4 counted unstated choices (R4 #1258); UNVERIFIED, no printed trade list or statistic] Printed (Yu, D001140 pdf p.33-36, 80-81): 1-minute stochastic 15, 5, slow 2; buy when %D falls under 20 and goes back through it crossing %Dslow, short mirror above 80; out when the lines cross back; \"at least two of the requirements\" before entry, of which the zero (100) band (10 / 90), the 3-minute futures stochastic and the 3-minute 5/15 trend can be measured (option need, default 2; 0 = none). The Tier 1 stock and the market maker are not held. Choices: (1) the 3-minute futures stochastic is the instrument's own, met when %D was under 20 in the last five 3-minute bars and is above %Dslow (mirror); (2) 3-minute trend = 5-bar average above the 15-bar average; (3) fill at the close of the crossing minute; (4) index or index futures minutes instead of the stocks the page trades. Flat at the close (day trade).";
const CROSS_NOTE: &str = "[4 counted unstated choices (R4 #1258); UNVERIFIED, no printed trade list or statistic] Printed (Yu, D001140 pdf p.36-38, 80-81): 3-minute chart, the 5-bar average turns up and crosses above the 15-bar average, the 15-bar average is the trailing stop, short mirror; at least two requirements, of which one hour of consolidation and the rising 3-minute stochastic (15, 5, 2) can be measured, so both are asked. Option entry = 1: buy the close through the top of the consolidation instead of waiting for the cross. Choices: (1) consolidation = both averages stay within 0.2 percent of price over the 20 bars of the hour before, same day; (2) rising = %D above its previous bar; (3) turns up = the 5-bar average above its previous bar; (4) the trail acts on a 3-minute close beyond the 15-bar average. Index or index futures minutes; fill at the signal close; flat at the close.";

fn sma(v: &[f64], n: usize) -> Vec<f64> { (0..v.len()).map(|i| if i + 1 < n { f64::NAN } else { v[i + 1 - n..=i].iter().sum::<f64>() / n as f64 }).collect() }
fn stoch152(b: &Fb) -> (Vec<f64>, Vec<f64>) { crate::books::ws5::stoch(&b.h, &b.l, &b.c, 15, 5, 2) }
/// One day trade between two bars of `b`, both filled at their close.
fn scalp_trade(b: &Fb, d: f64, e: usize, k: usize, why: &str) -> Trade {
    b.emit(crate::intraday::day_trade(d, b.day[e], b.c[e], b.day[k], b.c[k], why, "close", false), e, true, k, true)
}

/// a - b, with rounding noise between equal lines read as no difference.
fn gap(a: f64, b: f64) -> f64 { let v = a - b; if v.abs() < 1e-8 { 0. } else { v } }

/// 1-minute stochastic scalp; `three` = the same sessions in 3-minute bars (stamps are bar ends).
fn scalp(one: &Fb, three: &Fb, from: usize, need: usize) -> Vec<Trade> {
    let (k, ks) = stoch152(one);
    let (k3, ks3) = stoch152(three);
    let (a5, a15) = (sma(&three.c, 5), sma(&three.c, 15));
    let mut out = vec![];
    let (mut j, mut pos, mut arm): (usize, Option<(f64, usize)>, [Option<f64>; 2]) = (0, None, [None, None]);
    for t in 0..one.c.len() {
        while j < three.c.len() && (three.day[j], three.stamp[j]) <= (one.day[t], one.stamp[t]) { j += 1; }
        if t == 0 || one.day[t - 1] != one.day[t] { arm = [None, None]; }
        if let Some((d, e)) = pos {
            if d * gap(k[t], ks[t]) < 0.0 || one.last[t] { out.push(scalp_trade(one, d, e, t, if one.last[t] { "day end" } else { "lines cross back" })); pos = None; }
        }
        for (side, d) in [(0, 1.0), (1, -1.0)] {
            // the short side is the long side on 100 - %K
            let m = |v: f64| if d > 0.0 { v } else { 100.0 - v };
            let v = m(k[t]);
            if v < 20.0 { arm[side] = Some(arm[side].map_or(v, |a: f64| a.min(v))); continue; }
            let Some(low) = arm[side] else { continue };
            if !(gap(v, m(ks[t])) > 0.0) { continue; }
            arm[side] = None;
            if pos.is_some() || one.last[t] || one.day[t] < from || j == 0 { continue; }
            let q = j - 1;
            let fut = q >= 4 && d * gap(k3[q], ks3[q]) > 0.0 && (q - 4..=q).any(|i| m(k3[i]) < 20.0);
            let met = (low <= 10.0) as usize + fut as usize + (d * gap(a5[q], a15[q]) > 0.0) as usize;
            if met >= need { pos = Some((d, t)); }
        }
    }
    out
}

/// 3-minute 5/15 average cross (or, `early`, the break of the consolidation).
fn avg_cross(b: &Fb, from: usize, early: bool) -> Vec<Trade> {
    let (a5, a15) = (sma(&b.c, 5), sma(&b.c, 15));
    let (k, _) = stoch152(b);
    let mut out = vec![];
    let mut pos: Option<(f64, usize)> = None;
    for t in 1..b.c.len() {
        if let Some((d, e)) = pos {
            if d * gap(b.c[t], a15[t]) < 0.0 || b.last[t] { out.push(scalp_trade(b, d, e, t, if b.last[t] { "day end" } else { "close beyond the 15-bar average" })); pos = None; }
            continue;
        }
        if b.day[t] < from || b.last[t] || t < 20 || b.day[t - 20] != b.day[t] { continue; }
        let band = a5[t - 20..t].iter().chain(&a15[t - 20..t]);
        let (lo, hi) = band.fold((f64::MAX, f64::MIN), |(lo, hi), &v| (lo.min(v), hi.max(v)));
        if !(hi - lo <= 0.002 * b.c[t].abs()) { continue; }
        for d in [1.0, -1.0] {
            let trigger = if early { d * gap(b.c[t], if d > 0.0 { hi } else { lo }) > 0.0 }
                else { d * gap(a5[t], a15[t]) > 0.0 && d * gap(a5[t - 1], a15[t - 1]) <= 0.0 && d * gap(a5[t], a5[t - 1]) > 0.0 };
            if trigger && d * gap(k[t], k[t - 1]) > 0.0 { pos = Some((d, t)); break; }
        }
    }
    out
}

/// The two intraday cards on daily rows from..=to, with two sessions of warm-up.
fn yu_intraday(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let bars = |n| crate::books::k4x::fut_bars_prices(x, from.saturating_sub(5), to, n);
    let flag = |k: &str| p.get(k).copied().unwrap_or(0.) >= 0.5;
    if id == PANIC { return bars(1).map_or(vec![], |b| panic_bottom(&b, from, flag("range"))); }
    if id == TIGHT { return match (bars(1), bars(5)) { (Some(a), Some(b)) => tighten(&a, &b, from), _ => vec![] }; }
    if id == SQZ {
        // 0.20 is in dollars of the SPY price (R4 #1260)
        if x.r[from].ticker != "SPY" { return vec![]; }
        let hour = if flag("band60") { bars(60) } else { None };
        return bars(1).map_or(vec![], |b| squeeze(x, &b, hour.as_ref(), from));
    }
    if id == CROSS { return bars(3).map_or(vec![], |b| avg_cross(&b, from, p.get("entry").copied().unwrap_or(0.) >= 0.5)); }
    match (bars(1), bars(3)) { (Some(a), Some(b)) => scalp(&a, &b, from, p.get("need").copied().unwrap_or(2.).round() as usize), _ => vec![] }
}
const FILL_NOTE: &str = "[2 counted unstated choices (R4 #1258); UNVERIFIED, no printed trade list or statistic] Printed (Yu, D001140 pdf p.37-38, 93): a stock gaps above the previous close, hits the day's high on the open and sells off; buy when it breaks the opening high again (the gap is filled: cup and handle). A day trade, out at the close. No stop is printed, so none is added. Choices: (1) the open = the first 5 minutes; (2) sells off = trades below the low of those minutes. A day that passes the opening high before it sells off gives no trade. The page trades stocks: run here on SPY 1-minute bars and the NIFTY 50 / NIFTYBANK futures 1-minute bars as a declared application (a complete futures session with no volume column counts, the card reads no volume). On a futures roll day the previous close is moved to the new contract by the exchange roll difference; no costs.";

/// Gap and trap: gap up, sell-off below the opening range, buy stop at the opening high, out at the close.
fn gap_fill(x: &Ctx, from: usize, to: usize, open_min: u16) -> Vec<Trade> {
    let Some(fb) = crate::books::k4x::fut_bars_prices(x, from.saturating_sub(1), to, 1) else { return vec![] };
    let mut out = vec![];
    let (mut s, mut prev): (usize, Option<(usize, f64)>) = (0, None);
    while s < fb.c.len() {
        let mut z = s; while z + 1 < fb.c.len() && fb.day[z + 1] == fb.day[s] { z += 1; }
        let (a, i) = (s, fb.day[s]);
        s = z + 1;
        // the previous close: the future's own last minute, the official daily close otherwise
        let before = prev.filter(|p| p.0 + 1 == i).and_then(|p| match x.fut {
            // on a roll day the old contract's close is moved to the new contract; no exchange pair = no trade
            Some(f) => crate::fut1::roll_between(f, &x.r[i - 1].date, &x.r[i].date).map(|g| p.1 + g),
            None => Some(x.c[i - 1]),
        });
        prev = Some((i, fb.c[z]));
        let Some(pc) = before else { continue };
        if i < from || fb.o[a] <= pc { continue; }
        let end = crate::intraday::session_open(&x.r[i].ticker, &x.r[i].date) + open_min;
        let n = (a..=z).take_while(|&k| fb.stamp[k] <= end).count();
        if n == 0 { continue; }
        let hi = fb.h[a..a + n].iter().copied().fold(f64::MIN, f64::max);
        let lo = fb.l[a..a + n].iter().copied().fold(f64::MAX, f64::min);
        let mut sold = false;
        for k in a + n..=z {
            if fb.h[k] > hi {
                if sold {
                    out.push(fb.emit(crate::intraday::day_trade(1., i, fb.o[k].max(hi), i, fb.c[z], "close", "stop", false), k, false, z, true));
                }
                break;
            }
            sold |= fb.l[k] < lo;
        }
    }
    out
}

const GAP_NOTE: &str = "[3 counted unstated choices (R4 #1260); UNVERIFIED, no printed trade list or statistic] Printed (Yu, D001140 pdf p.61-62, 96-97): when a stock closes at or just short of its intraday high on volume, hold it overnight for the gap and sell the next morning. The day is a gain day (the page sizes the risk as a 50 percent retracement of the day's gain; that is a loss to bear, not a stop, so no stop is added). Choices: (1) just short = the close within 10 percent of the day's range from the high; (2) on volume = above the average of the 20 days before; (3) next morning = the next open. jenkbr_close_high is another rule (it needs a 20-day breakout on a double range, no volume). One stock at a time, daily bars, no costs. Run on a single stock, not as a scan.";

const COMMON: &str = "Appendix A (Duddella, pdf p.239-252). Printed: swing points are 1-bar pivots (a swing high has a lower high before and after, a swing low a higher low; the printed words 'lower-low' for the low swing are read as a misprint). Consecutive pivots of one side keep the more extreme. Bearish = the mirror image. Run on SPY and indexes with the tick of the market (0.01, NSE 0.05); US stocks are refused because the tick offsets are fixed amounts and our stock closes are split-adjusted (R4 #166, #488a, #1260). A stop or target fills at the open when the market opens beyond it; the stop is taken first when one bar reaches both. No performance table is printed. UNVERIFIED.";

const NOTES: [(&str, &str); 4] = [
    (ID, "Gartley: B 0.382-0.618 of XA, C at 0.618 of AB, D 0.618-0.786 of XA or 1.27-1.62 of BC (p.245-246); entry one tick beyond the confirmation bar, stop a few ticks beyond X, first target A (p.247). Counted choices: (1) C accepted at 0.568-0.668 of AB; (2) the confirmation bar is the first bar within three bars of D making a higher high without breaking D, its order works three bars; (3) 'a few ticks' = three; (4) one exit, at A (the second target is not modelled). Option d=1: D at the 0.786-0.886 of XA that p.246 calls usual."),
    ("tfcyu_butterfly", "Butterfly (p.249-252, Figure A.10): B 0.786-0.886 of XA, BC 0.382-0.886 of AB, D beyond X at 1.27 of XA, CD at least AB and at least 1.618 of BC; entry one tick beyond the confirmation bar, stop below the lowest point of the pattern, target 100 percent of AD (the level A). Counted choices: (1) D accepted from 1.27 to 1.618 of XA from A (the page's second reversal zone); (2) confirmation bar as on the Gartley card; (3) stop three ticks beyond D; (4) one target, A."),
    ("tfcyu_abc", "ABC (p.244-245): after point C (BC 0.382-0.886 of AB, Figure A.4) price above the two-bar high = long, stop below C, targets 0.62 and 1.0 of AB from C. Counted choices: (1) the retracement range is the one of Figure A.4; (2) the order works for three bars or until a newer ABC forms, one tick above the highest high of the two bars before; (3) stop three ticks beyond C; (4) one target, 0.62 of AB; option tgt=1: the 1.0 AB target."),
    ("tfcyu_abcd", "AB=CD (p.242-243, Figure A.4): BC 0.382-0.886 of AB, BD 1.232-2.618 of BC, CD equal to AB, trade entered at D against the last leg. Entry rule printed, exit not printed for this pattern. Counted choices: (1) CD equal to AB within 0.95-1.05; (2) entry at the close of the bar that confirms the D pivot; (3) stop three ticks beyond D (the chapter puts every stop beyond the pattern); (4) target the level C (the chapter's first target for its patterns)."),
];

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, rules| {
        let notes: &'static str = Box::leak(format!("{} {COMMON}", NOTES.iter().find(|n| n.0 == id).unwrap().1).into_boxed_str());
        StrategyDef { id, name, group: "Yu · Trading Full Circle (App. A)", session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, notes, claim: None, rules }
    };
    vec![
        d(ID, "Gartley pattern (daily): enter beyond the confirmation bar after the D point, stop beyond X, exit at A", &[
            "F|1-bar swing pivots; bullish X-A-B-C-D: B 0.382-0.618 of XA, C 0.618 of AB, D 0.618-0.786 of XA or 1.27-1.62 of BC (App. A p.245-246); the bearish pattern is the mirror image.",
            "E|\"Enter a long trade one tick above the high of the confirmation bar (higher-high bar or wide range bar)\"; short one tick below the low of the confirmation bar (p.247).",
            "X|\"Place your trade a few ticks below the low of the X\"; the first target is the level A (p.247).",
        ]),
        d("tfcyu_butterfly", "Butterfly pattern (daily): D beyond X, enter beyond the confirmation bar, exit at A", &[
            "F|B 0.786-0.886 of XA, BC 0.382-0.886 of AB, XD 1.27 XA, CD at least AB and at least 1.618 of BC (p.249-250).",
            "E|\"Enter a long trade one tick above the high of the confirmation bar (higher-high bar or wide range bar)\" (p.250).",
            "X|\"place a stop a few ticks below the lowest of the pattern\"; \"Targets are set at 100% of AD and 162% of XA from D levels\" (p.250).",
        ]),
        d("tfcyu_abc", "ABC pattern (daily): after C, enter beyond the two-bar high, stop below C, target 0.62 of AB", &[
            "F|A, B, C pivots; BC 0.382 to 0.886 of AB (Figure A.4, p.243).",
            "E|\"After the completion of the C pivot ... price traded above a two-bar high to signal a reversal\" (p.245).",
            "X|\"A stop was placed at $46.5. The first target is placed at 0.62 AB level ($53), and second target was placed at $58\" (p.245).",
        ]),
        d("tfcyu_abcd", "AB=CD pattern (daily): enter at D against the last leg", &[
            "F|AC 0.382 to 0.886 AB, BD 1.232 to 2.618 BC, CD = AB (Figure A.4, p.243).",
            "E|\"The trades are entered after the completion of the D level in the countertrend direction of the last leg of the pattern\" (p.243).",
            "X|No exit is printed for this pattern: stop beyond D and target C are labelled readings.",
        ]),
        StrategyDef { id: FILL, name: "Gap and trap: gap up, sell-off, buy the break of the opening high (day trade)", group: "Yu · Underground Level 2 (day trades)", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "E|A stock gaps above the previous close, hits the day's high on the open and sells off; buy when the opening high is broken again (D001140 pdf p.37-38, 93).",
            "X|Out by the close; the page prints no stop.",
        ], notes: FILL_NOTE, claim: None },
        StrategyDef { id: STOCH, name: "1-minute stochastic scalp: back through 20 with a line cross (mirror at 80)", group: "Yu · Underground Level 2 (day trades)", session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "E|\"The buy signal triggers when the %d falls under the 20 band and reverses, going back through the 20 band with a crossover through the %dslow band\" (D001140 pdf p.80); short above 80.",
            "X|Out when the %d and %dslow lines cross again (p.35); flat at the close.",
        ], notes: STOCH_NOTE, claim: None },
        StrategyDef { id: CROSS, name: "3-minute 5/15 average cross after an hour of consolidation", group: "Yu · Underground Level 2 (day trades)", session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "E|\"The buy signal triggers when the 5- and 15-period lines cross over to the upside (breakout) led by the 5 period\" after at least 1 hour of consolidation, 3-minute stochastics rising (D001140 pdf p.80); short mirror.",
            "X|The 15-period average is the trailing stop (p.80); flat at the close.",
        ], notes: CROSS_NOTE, claim: None },
        StrategyDef { id: PANIC, name: "Panic bottom slingshot / momentum top: one-minute hammer at the band with the stochastic back through 20 (80)", group: "Yu · Underground Level 2 (day trades)", session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "E|\"Hammer candle close at or above the lower Bollinger bands\" with a 1-minute stochastics cross up through the 20 band (D000732 pdf p.195); short mirror.",
            "X|Targets the 1-minute 20-period average, then the upper band; stop \"the violation of the hammer body low\" or a 1-minute close below the lower band (p.195).",
        ], notes: PANIC_NOTE, claim: None },
        StrategyDef { id: SQZ, name: "+0.20 short squeeze beyond the daily band (trap door mirror)", group: "Yu · Underground Level 2 (day trades)", session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "E|\"+0.20 above the 60-minute or daily upper Bollinger bands is the only trigger needed\" (D000732 pdf p.197); short 0.20 below the lower band. SPY only.",
            "X|A break back through the level stops; out before the 1-minute stochastic slips through the 80 band (p.197).",
        ], notes: SQZ_NOTE, claim: None },
        StrategyDef { id: TIGHT, name: "Channel tightening: bounce off the 5-minute band, 1-minute trigger, target the opposite band", group: "Yu · Underground Level 2 (day trades)", session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "E|\"The downtrending stock bounces off the 5-minute lower Bollinger bands and the 1-minute stochastics cross up\" (D000732 pdf p.193); short mirror.",
            "E|\"Watch for the 5-period moving average to slope up to form a mini pup, and then enter on the 1-minute cross\" (p.193).",
            "X|Primary targets: the 1- and 5-minute upper Bollinger bands, whichever comes first; stop on the violation of the 5-minute 5-period average (p.193).",
        ], notes: TIGHT_NOTE, claim: None },
        StrategyDef { id: GAP, name: "Gap play: buy a close at the day's high on volume, sell the next open", group: "Yu · Trading Full Circle (gap plays)", session: 0, dir: "Long", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK, notes: GAP_NOTE, claim: None, rules: &[
            "E|\"When a stock closes at or just short of its intraday high on volume, then we consider it a potential gap play\" (D001140 pdf p.61): buy at that close.",
            "X|Sell the next morning, at the next open (p.61-62).",
        ] },
        daily(HAMMER, "Daily hammer / shooting star, confirmed by the next close", &[
            "E|\"The next candle needs to close at or above the high of the hammer candle to trigger\" (p.101); after at least three red candles. Short: a close below the low of the shooting star (p.100).",
            "X|Target the 5-period daily average, or the lower band when the hammer formed way below it; stop the daily hammer body low (p.225).",
        ]),
        daily(PUP, "PUP breakout (daily): flat 5-average, stochastic cross, close through the 5-average", &[
            "E|\"When the stochastics cross back up, this triggers the buyers, who push the stock back up through the 5-period moving average with a candle close\" (p.120).",
            "X|\"Trail the 5-period moving average candle close\" (p.120).",
        ]),
        daily(MINIPUP, "Mini pup (daily): %D stalls and turns up, the 5-average holds", &[
            "E|\"When the 5-period moving average holds firmly, this causes the %d to slope up instead of crossing down\" (p.123).",
            "X|\"The 5-period moving average is the line in the sand and trail stop on breaks. The Bollinger bands are the nominal targets\" (p.123).",
        ]),
    ]
}
fn daily(id: &'static str, name: &'static str, rules: &'static [&'static str]) -> StrategyDef {
    StrategyDef { id, name, group: "Yu · Trading Full Circle (daily setups)", session: 0, dir: "Long/Short", status: Status::Live, needs_volume: id != HAMMER, needs_vix: false, needs_series: &[], book: BOOK, notes: DAILY.iter().find(|n| n.0 == id).unwrap().1, claim: None, rules }
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { if id == FILL { return Some((FILL, "Gap and trap", "day trade")); } if id == STOCH { return Some((STOCH, "1-minute stochastic scalp", "day trade")); } if id == PANIC { return Some((PANIC, "Panic bottom at the band", "day trade")); } if id == SQZ { return Some((SQZ, "+0.20 short squeeze", "day trade")); } if id == TIGHT { return Some((TIGHT, "Channel tightening", "day trade")); } if id == CROSS { return Some((CROSS, "3-minute average cross", "day trade")); } if id == GAP { return Some((GAP, "Gap play", "daily overnight")); } if id == HAMMER { return Some((HAMMER, "Hammer / shooting star", "daily")); } if id == PUP { return Some((PUP, "PUP breakout", "daily")); } if id == MINIPUP { return Some((MINIPUP, "Mini pup", "daily")); } NOTES.iter().find(|n| n.0 == id).map(|n| match n.0 { "tfcyu_butterfly" => (n.0, "Butterfly pattern", "daily"), "tfcyu_abc" => (n.0, "ABC pattern", "daily"), "tfcyu_abcd" => (n.0, "AB=CD pattern", "daily"), _ => ("tfcyu", "Harmonic patterns", "daily Gartley") }) }

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    match id {
        PANIC => Some(vec![ParamDef { key: "range", label: "1 = range scalp stop: only a close beyond the band", def: 0., min: 0., max: 1., step: 1. }]),
        SQZ => Some(vec![ParamDef { key: "band60", label: "1 = 60-minute band instead of the daily band", def: 0., min: 0., max: 1., step: 1. }]),
        STOCH => Some(vec![ParamDef { key: "need", label: "Requirements asked before entry (zero band, 3-minute stochastic, 3-minute trend)", def: 2., min: 0., max: 2., step: 1. }]),
        CROSS => Some(vec![ParamDef { key: "entry", label: "1 = enter on the break of the consolidation (p.36-38)", def: 0., min: 0., max: 1., step: 1. }]),
        GAP => Some(vec![ParamDef { key: "near", label: "Close within this share of the day's range from the high", def: 0.1, min: 0., max: 0.3, step: 0.01 }, ParamDef { key: "vol", label: "Volume above this multiple of the 20-day average", def: 1., min: 0., max: 5., step: 0.25 }]),
        ID => Some(vec![ParamDef { key: "d", label: "1 = D at 0.786-0.886 of XA (p.246 'usually')", def: 0., min: 0., max: 1., step: 1. }]),
        "tfcyu_abc" => Some(vec![ParamDef { key: "tgt", label: "1 = target 1.0 of AB instead of 0.62 (p.245)", def: 0., min: 0., max: 1., step: 1. }]),
        _ => None,
    }
}

fn gap_overnight(x: &Ctx, from: usize, to: usize, near: f64, vol: f64) -> Vec<Trade> {
    let mut out = Vec::new();
    for i in from.max(20)..=to {
        let (h, l, c) = (x.h[i], x.l[i], x.c[i]);
        if !(h > l && h - c <= near * (h - l) + 1e-9 && c > x.c[i - 1]) { continue; }
        let Some(v) = x.r[i].volume else { continue };
        let Some(sum) = (i - 20..i).map(|k| x.r[k].volume).sum::<Option<f64>>() else { continue };
        if !(v > vol * sum / 20.) { continue; }
        let open = i == to;
        let (exit_i, exit_px) = if open { (to, x.c[to]) } else { (i + 1, x.o[i + 1]) };
        out.push(Trade { dir: 1., legs: vec![Leg { i, px: c, w: 1. }], exit_i, exit_px, reason: if open { "open" } else { "next open" }.into(), entry_kind: "close", signal_i: i, open, exits: vec![] });
    }
    out
}

/// Bollinger band (20, 2) of the values ending on bar i.
fn band2(c: &[f64], i: usize, side: f64) -> f64 { band_before(c, i + 1, side) }

/// Hammer (confirmed by the next close), pup and mini pup; one position at a time, entries and trail exits at the close.
fn daily_setups(id: &str, x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let n = to + 1; let (o, h, l, c) = (&x.o[..n], &x.h[..n], &x.l[..n], &x.c[..n]);
    let (ma5, ma15) = (crate::connors::sma(c, 5), crate::connors::sma(c, 15));
    let raw: Vec<f64> = (0..n).map(|i| {
        if i < 14 { return f64::NAN; }
        let hi = h[i - 14..=i].iter().copied().fold(f64::MIN, f64::max);
        let lo = l[i - 14..=i].iter().copied().fold(f64::MAX, f64::min);
        if hi == lo { 50. } else { 100. * (c[i] - lo) / (hi - lo) }
    }).collect();
    let k = crate::connors::sma(&raw, 3); let slow = crate::connors::sma(&k, 5);
    let band = |i: usize, side: f64| -> f64 {
        let w = &c[i - 19..=i];
        let m = w.iter().sum::<f64>() / 20.;
        m + side * 2. * (w.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / 20.).sqrt()
    };
    let loud = |i: usize| -> bool {
        let Some(v) = x.r[i].volume else { return false };
        (i - 20..i).map(|q| x.r[q].volume).sum::<Option<f64>>().is_some_and(|sum| v > sum / 20.)
    };
    let mut out = Vec::new();
    let mut held: Option<(f64, usize, f64)> = None; // side, entry bar, stop (hammer)
    let mk = |s: f64, e: usize, i: usize, px: f64, why: &str, open: bool| Trade { dir: s, legs: vec![Leg { i: e, px: c[e], w: 1. }], exit_i: i, exit_px: px, reason: why.into(), entry_kind: "close", signal_i: i, open, exits: vec![] };
    for i in 30..n {
        if let Some((s, e, stop)) = held {
            let mut ex: Option<(f64, &str)> = None;
            if id == HAMMER {
                let far = s * (c[e - 1] - band(e - 1, -s)) < 0.;
                let tgt = if far { band(i - 1, -s) } else { ma5[i - 1] };
                let why = if far { "target (band)" } else { "target (5-day average)" };
                if s * (o[i] - stop) <= 0. { ex = Some((o[i], "stop (hammer body)")); }
                else if if s > 0. { l[i] <= stop } else { h[i] >= stop } { ex = Some((stop, "stop (hammer body)")); }
                else if s * (o[i] - tgt) >= 0. { ex = Some((o[i], why)); }
                else if if s > 0. { h[i] >= tgt } else { l[i] <= tgt } { ex = Some((tgt, why)); }
            } else {
                if id == MINIPUP {
                    let tgt = band(i - 1, s);
                    if s * (o[i] - tgt) >= 0. { ex = Some((o[i], "target (band)")); }
                    else if if s > 0. { h[i] >= tgt } else { l[i] <= tgt } { ex = Some((tgt, "target (band)")); }
                }
                if ex.is_none() && s * (c[i] - ma5[i]) < 0. { ex = Some((c[i], "close through the 5-day average")); }
            }
            if let Some((px, why)) = ex { out.push(mk(s, e, i, px, why, false)); held = None; }
        }
        if held.is_some() || i < from { continue; }
        for s in [1.0f64, -1.0] {
            let up = s > 0.;
            if id == HAMMER {
                let j = i - 1;
                let body = (c[j] - o[j]).abs();
                let tail = if up { o[j].min(c[j]) - l[j] } else { h[j] - o[j].max(c[j]) };
                let other = if up { h[j] - o[j].max(c[j]) } else { o[j].min(c[j]) - l[j] };
                if !(tail > 0. && tail >= 2. * body - 1e-9 && tail > other) { continue; }
                if !(j - 3..j).all(|q| s * (c[q] - o[q]) < 0.) { continue; }
                if s * (c[i] - if up { h[j] } else { l[j] }) < 0. { continue; }
                let stop = if up { o[j].min(c[j]) } else { o[j].max(c[j]) };
                let tgt = if s * (c[j] - band(j, -s)) < 0. { band(i, -s) } else { ma5[i] };
                if s * (tgt - c[i]) <= 0. || s * (c[i] - stop) <= 0. { continue; }
                held = Some((s, i, stop));
                break;
            }
            if !loud(i) || s * (ma5[i] - ma15[i]) <= 0. { continue; }
            let ok = if id == PUP {
                let (d5, d15) = (ma5[i - 1] - ma5[i - 4], ma15[i - 1] - ma15[i - 4]);
                s * d15 > 0. && d5.abs() < d15.abs()
                    && s * (c[i] - ma5[i]) > 0. && s * (c[i - 1] - ma5[i - 1]) <= 0.
                    && s * (k[i] - slow[i]) > 0. && (i - 3..i).any(|q| s * (k[q] - slow[q]) <= 0.)
            } else {
                s * (ma5[i] - ma5[i - 1]) > 0. && s * (ma15[i] - ma15[i - 1]) > 0.
                    && s * (k[i - 1] - k[i - 2]) <= 0. && s * (slow[i - 1] - slow[i - 2]) > 0.
                    && s * (k[i - 1] - slow[i - 1]) >= 0. && s * (k[i] - slow[i]) >= 0.
                    && if up { l[i - 1] <= ma5[i - 1] } else { h[i - 1] >= ma5[i - 1] }
                    && s * (c[i - 1] - ma5[i - 1]) >= 0. && s * (c[i] - ma5[i]) >= 0.
                    && s * (k[i] - k[i - 1]) > 0.
                    && s * (band(i, s) - c[i]) > 0.
            };
            if ok { held = Some((s, i, 0.)); break; }
        }
    }
    if let Some((s, e, _)) = held { out.push(mk(s, e, to, c[to], "open", true)); }
    out
}

struct Setup { side: i8, x: f64, d: usize, dp: f64, a: f64 }
// x = level beyond which the waiting order is void
struct Pend { side: i8, lvl: f64, k: usize, stop: f64, tgt: f64, x: f64 }

fn bands(side: i8, p: &[(bool, usize, f64)], usual_d: bool) -> bool {
    let (xx, a, b, c, d) = (p[0].2, p[1].2, p[2].2, p[3].2, p[4].2);
    let s = side as f64;
    let (xa, ab, bc) = (s * (a - xx), s * (a - b), s * (c - b));
    if xa <= 0. || ab <= 0. || bc <= 0. { return false; }
    let (br, cr) = (ab / xa, bc / ab);
    if !(0.382..=0.618).contains(&br) || !(0.568..=0.668).contains(&cr) { return false; }
    if !(s * (c - a) < 0. && s * (d - xx) > 0. && s * (b - xx) > 0.) { return false; }
    let dret = s * (a - d) / xa; let ext = s * (c - d) / bc;
    if usual_d { return (0.786..=0.886).contains(&dret); }
    (0.618..=0.786).contains(&dret) || (1.27..=1.62).contains(&ext)
}

fn butterfly(side: i8, p: &[(bool, usize, f64)]) -> bool {
    let (xx, a, b, c, d) = (p[0].2, p[1].2, p[2].2, p[3].2, p[4].2);
    let s = side as f64;
    let (xa, ab, bc, cd) = (s * (a - xx), s * (a - b), s * (c - b), s * (c - d));
    if xa <= 0. || ab <= 0. || bc <= 0. || cd <= 0. { return false; }
    (0.786..=0.886).contains(&(ab / xa)) && (0.382..=0.886).contains(&(bc / ab)) && (1.27..=1.618).contains(&(s * (a - d) / xa)) && cd >= ab && cd / bc >= 1.618
}

/// A, B, C for the long side: A low, B high, C a higher low (mirror for short).
fn abc(side: i8, p: &[(bool, usize, f64)]) -> bool {
    let s = side as f64;
    let (ab, bc) = (s * (p[1].2 - p[0].2), s * (p[1].2 - p[2].2));
    ab > 0. && (0.382..=0.886).contains(&(bc / ab))
}

/// A, B, C, D for the long side: A high, B low, C a lower high, D below B.
fn abcd(side: i8, p: &[(bool, usize, f64)]) -> bool {
    let s = side as f64;
    let (ab, bc, cd) = (s * (p[0].2 - p[1].2), s * (p[2].2 - p[1].2), s * (p[2].2 - p[3].2));
    ab > 0. && bc > 0. && cd > 0. && (0.382..=0.886).contains(&(bc / ab)) && (1.232..=2.618).contains(&(cd / bc)) && (0.95..=1.05).contains(&(cd / ab))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if from >= to || to >= x.r.len() { return None; }
    if id == FILL { return Some(gap_fill(x, from, to, 5)); }
    if [STOCH, CROSS, PANIC, SQZ, TIGHT].contains(&id) { return Some(yu_intraday(id, x, from, to, p)); }
    if id == GAP { return Some(gap_overnight(x, from, to, p.get("near").copied().unwrap_or(0.1), p.get("vol").copied().unwrap_or(1.))); }
    if DAILY.iter().any(|n| n.0 == id) { return Some(daily_setups(id, x, from, to)); }
    if !NOTES.iter().any(|n| n.0 == id) { return None; }
    let tick: f64 = if x.r[0].ticker.starts_with("NIFTY") { 0.05 } else { 0.01 };
    let flag = |k: &str| p.get(k).copied().unwrap_or(0.) >= 0.5;
    let (usual_d, far) = (flag("d"), flag("tgt"));
    let (bfly, is_abc, is_abcd) = (id == "tfcyu_butterfly", id == "tfcyu_abc", id == "tfcyu_abcd");
    let points = if is_abc { 3 } else if is_abcd { 4 } else { 5 };
    let mut arm: Option<(i8, f64, f64, usize)> = None; // ABC: side, C, target, C's confirming bar
    let why_stop = if is_abc { "stop beyond C" } else if is_abcd || bfly { "stop beyond D" } else { "stop beyond X" };
    let why_tgt = if is_abc { "target (AB projection)" } else if is_abcd { "target C" } else { "target A" };
    let n = to + 1; let (o, h, l) = (&x.o[..n], &x.h[..n], &x.l[..n]);
    let mut piv: Vec<(bool, usize, f64)> = Vec::new(); // (is_high, bar, price), alternating
    let (mut setup, mut pend): (Option<Setup>, Option<Pend>) = (None, None);
    let mut pos = 0i8; let mut ent = (0usize, 0.0f64); let (mut stop, mut tgt) = (0.0f64, 0.0f64);
    let mut out: Vec<Trade> = Vec::new();
    let kind: &str = if is_abcd { "close" } else { "stop" };
    let mk = |d: i8, e: (usize, f64), i: usize, px: f64, why: &str, open: bool| Trade { dir: d as f64, legs: vec![Leg { i: e.0, px: e.1, w: 1. }], exit_i: i, exit_px: px, reason: why.into(), entry_kind: kind, signal_i: i, open, exits: vec![] };
    for i in 1..n {
        if pos != 0 && i > ent.0 {
            if pos > 0 {
                if l[i] <= stop && !(o[i] >= tgt) { out.push(mk(1, ent, i, o[i].min(stop), why_stop, false)); pos = 0; }
                else if h[i] >= tgt { out.push(mk(1, ent, i, o[i].max(tgt), why_tgt, false)); pos = 0; }
            } else if h[i] >= stop && !(o[i] <= tgt) { out.push(mk(-1, ent, i, o[i].max(stop), why_stop, false)); pos = 0; }
            else if l[i] <= tgt { out.push(mk(-1, ent, i, o[i].min(tgt), why_tgt, false)); pos = 0; }
        }
        if let Some((side, c, tgt_lvl, k)) = arm {
            // ABC: the level is the two-bar high (low) before this bar
            let dead = i > k + 3 || (side > 0 && l[i - 1] < c) || (side < 0 && h[i - 1] > c);
            if dead { arm = None; pend = None; }
            else if i > k {
                let lvl = if side > 0 { h[i - 1].max(h[i - 2]) + tick } else { l[i - 1].min(l[i - 2]) - tick };
                pend = ((side as f64) * (tgt_lvl - lvl) > 0.).then(|| Pend { side, lvl, k, stop: c - side as f64 * 3. * tick, tgt: tgt_lvl, x: c });
                // the same bar breaking C voids an unfilled order only after the fill test below
            }
        }
        if let Some(q) = &pend {
            let fill = if q.side > 0 { h[i] >= q.lvl } else { l[i] <= q.lvl };
            // a bar that reaches the entry and also breaks the level fills (stop checked below); only an open beyond it cancels first
            let dead = if q.side > 0 { l[i] <= q.x && (!fill || o[i] <= q.x) } else { h[i] >= q.x && (!fill || o[i] >= q.x) };
            if dead || i > q.k + 3 { pend = None; }
            else {
                if fill && pos == 0 && i > from {
                    arm = None;
                    let px = if q.side > 0 { o[i].max(q.lvl) } else { o[i].min(q.lvl) };
                    pos = q.side; ent = (i, px); stop = q.stop; tgt = q.tgt; pend = None;
                    if (pos > 0 && l[i] <= stop) || (pos < 0 && h[i] >= stop) { out.push(mk(pos, ent, i, stop, why_stop, false)); pos = 0; }
                } else if fill { pend = None; }
            }
        }
        // pivot at bar i-1, confirmed by bar i
        let j = i - 1; let mut newpiv = false;
        if j >= 1 {
            let sh = h[j] > h[j - 1] && h[j] > h[i]; let sl = l[j] < l[j - 1] && l[j] < l[i];
            if sh != sl {
                let (is_h, price) = if sh { (true, h[j]) } else { (false, l[j]) };
                match piv.last_mut() {
                    Some(last) if last.0 == is_h => { if (is_h && price > last.2) || (!is_h && price < last.2) { *last = (is_h, j, price); newpiv = true; } }
                    _ => { piv.push((is_h, j, price)); newpiv = true; }
                }
            }
        }
        if newpiv && piv.len() >= points {
            // pivots alternate, so the last one gives the side: a low (D, or C of ABC) is the long side
            let w = &piv[piv.len() - points..];
            let side: i8 = if !w[points - 1].0 { 1 } else { -1 };
            if is_abc {
                if abc(side, w) { let tgt_lvl = w[2].2 + side as f64 * if far { 1.0 } else { 0.618 } * (w[1].2 - w[0].2).abs(); arm = Some((side, w[2].2, tgt_lvl, i)); pend = None; }
            } else if is_abcd {
                if abcd(side, w) && pos == 0 && i > from && (side as f64) * (w[2].2 - x.c[i]) > 0. && (side as f64) * (x.c[i] - w[3].2) > 0. {
                    pos = side; ent = (i, x.c[i]); stop = w[3].2 - side as f64 * 3. * tick; tgt = w[2].2;
                }
            } else if if bfly { butterfly(side, w) } else { bands(side, w, usual_d) } {
                setup = Some(Setup { side, x: if bfly { w[4].2 } else { w[0].2 }, d: w[4].1, dp: w[4].2, a: w[1].2 });
            }
        }
        if let Some(s) = &setup {
            if i > s.d + 3 || (s.side > 0 && l[i] < s.x) || (s.side < 0 && h[i] > s.x) { setup = None; }
            else {
                let ok = if s.side > 0 { h[i] > h[i - 1] && l[i] >= s.dp } else { l[i] < l[i - 1] && h[i] <= s.dp };
                if ok && i > s.d {
                    let lvl = if s.side > 0 { h[i] + tick } else { l[i] - tick };
                    if (s.side > 0 && lvl < s.a) || (s.side < 0 && lvl > s.a) {
                        pend = Some(Pend { side: s.side, lvl, k: i, stop: if s.side > 0 { s.x - 3. * tick } else { s.x + 3. * tick }, tgt: s.a, x: s.x });
                    }
                    setup = None;
                }
            }
        }
    }
    if pos != 0 { out.push(mk(pos, ent, to, x.c[to], "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gap_overnight_buys_a_high_close_on_volume_and_sells_the_next_open() {
        let bar = |k: usize, o: f64, h: f64, l: f64, c: f64, v: f64| crate::Row { ticker: "AAA".into(), date: format!("2020-01-{:02}", k + 1), open: o, high: h, low: l, close: c, volume: Some(v) };
        let mut r: Vec<crate::Row> = (0..20).map(|k| bar(k, 10., 10.5, 9.5, 10., 100.)).collect();
        r.push(bar(20, 10., 11., 10., 10.9, 101.)); // 10 percent short of the high, volume above 100
        r.push(bar(21, 11.2, 12., 11., 11.99, 100.)); // volume not above the average: no entry
        r.push(bar(22, 12., 13., 12., 12.8, 500.)); // 20 percent short: no entry
        let t = gap_overnight(&Ctx::new(&r, &r, &[]), 0, 22, 0.1, 1.);
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px, t[0].open), (20, 10.9, 21, 11.2, false));
    }
    #[test]
    fn yu_intraday_cards_enter_on_signals_and_leave_the_same_day() {
        let dir = std::env::temp_dir().join(format!("tfcyu_intra{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (mut body, mut idx) = (String::from("Date,Time,Open,High,Low,Close\n"), String::from("Date,offset,bytes\n"));
        // two flat hours, a climb, a slide; then a day of 20-minute waves
        for (d, wave) in [("2020-01-02", false), ("2020-01-03", true)] {
            let start = body.len();
            for m in 570..960 {
                let v = if wave { 100.0 + ((m - 570) as f64 / 20.0 * std::f64::consts::TAU).sin() }
                    else if m < 690 { 100.0 } else if m < 750 { 100.0 + 0.05 * (m - 690) as f64 } else { 103.0 - 0.05 * (m - 750) as f64 };
                body.push_str(&format!("{d},{:02}:{:02},{v},{v},{v},{v}\n", m / 60, m % 60));
            }
            idx.push_str(&format!("{d},{start},{}\n", body.len() - start));
        }
        std::fs::write(dir.join("T.m1.csv"), &body).unwrap();
        std::fs::write(dir.join("T.m1idx.csv"), &idx).unwrap();
        let bar = |d: &str| crate::Row { ticker: "SPY".into(), date: d.into(), open: 100., high: 103., low: 90., close: 100., volume: None };
        let r = vec![bar("2020-01-02"), bar("2020-01-03")];
        let mut x = Ctx::new(&r, &r, &[]);
        x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(dir.to_str().unwrap(), "T").unwrap())));
        let ok = |t: &[Trade]| t.iter().all(|t| t.legs[0].i == t.exit_i && t.signal_i == t.exit_i);
        for early in [0., 1.] {
            let p: Params = [("entry".to_string(), early)].into_iter().collect();
            let t = run(CROSS, &x, 0, 1, &p).unwrap();
            assert!(!t.is_empty() && ok(&t) && t[0].dir > 0. && t[0].exit_px > t[0].legs[0].px, "{early}: {:?}", t.iter().map(|t| (t.dir, t.legs[0].px, t.exit_px)).collect::<Vec<_>>());
        }
        let all = |need: f64| run(STOCH, &x, 0, 1, &[("need".to_string(), need)].into_iter().collect()).unwrap();
        let (none, two) = (all(0.), all(2.));
        assert!(none.len() > 5 && two.len() <= none.len() && ok(&none) && none.iter().any(|t| t.dir > 0.) && none.iter().any(|t| t.dir < 0.), "{} {}", none.len(), two.len());
    }
    #[test]
    fn yu_panic_and_squeeze_trade_their_triggers() {
        let dir = std::env::temp_dir().join(format!("tfcyu_panic{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut body = String::from("Date,Time,Open,High,Low,Close\n");
        let mut push = |m: usize, o: f64, h: f64, l: f64, c: f64| body.push_str(&format!("2020-02-03,{:02}:{:02},{o},{h},{l},{c}\n", m / 60, m % 60));
        for m in 570..960 {
            let i = m - 570;
            let flat = if i % 2 == 0 { 99.5 } else { 100.5 };
            match i {
                0..=59 => push(m, flat, flat, flat, flat),
                60 => push(m, 99.6, 99.6, 99.6, 99.6),
                61 => push(m, 99.3, 99.3, 99.3, 99.3),
                62 => push(m, 99.1, 99.1, 99.1, 99.1),
                63 => push(m, 99.2, 99.22, 98.5, 99.2),
                64 => push(m, 99.6, 99.6, 99.6, 99.6),
                65..=99 => { let v = 99.6 + 0.1 * (i - 64) as f64; push(m, v, v, v, v) }
                _ => push(m, 101.0, 101.0, 101.0, 101.0),
            }
        }
        let idx = format!("Date,offset,bytes\n2020-02-03,{},{}\n", body.find('\n').unwrap() + 1, body.len() - body.find('\n').unwrap() - 1);
        std::fs::write(dir.join("T.m1.csv"), &body).unwrap();
        std::fs::write(dir.join("T.m1idx.csv"), &idx).unwrap();
        let bar = |d: String, c: f64| crate::Row { ticker: "SPY".into(), date: d, open: c, high: c, low: c, close: c, volume: None };
        let mut r: Vec<crate::Row> = (1..=20).map(|d| bar(format!("2020-01-{d:02}"), if d % 2 == 0 { 99.0 } else { 100.0 })).collect();
        r.push(bar("2020-02-03".into(), 101.0));
        let mut x = Ctx::new(&r, &r, &[]);
        x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(dir.to_str().unwrap(), "T").unwrap())));
        let t = run(PANIC, &x, 1, 20, &Params::new()).unwrap();
        assert!(t.len() == 1 && t[0].dir > 0. && t[0].legs[0].px == 99.6 && t[0].exits.len() == 2 && t[0].signal_i == t[0].exit_i, "{:?}", t.iter().map(|t| (t.dir, t.legs[0].px, t.exit_px, t.reason.clone())).collect::<Vec<_>>());
        // daily band 99.5 + 2 x 0.5 = 100.5, trigger 100.7 (one-price bars: the fill may be the next bar open)
        let t = run(SQZ, &x, 1, 20, &Params::new()).unwrap();
        assert!(t.len() == 1 && (100.7 - 1e-9..=100.8 + 1e-9).contains(&t[0].legs[0].px) && t[0].signal_i == t[0].exit_i, "{:?}", t.iter().map(|t| (t.dir, t.legs[0].px, t.exit_px, t.reason.clone())).collect::<Vec<_>>());
    }
    #[test]
    fn equal_lines_are_no_cross() {
        // 0.1 + 0.2 and 0.3 are the same average written two ways
        assert_eq!(gap(0.1 + 0.2, 0.3), 0.);
        assert!(gap(11861.31, 11861.3) > 0.);
    }
    #[test]
    fn every_card_passes_the_instrument_policy() {
        for d in catalogue() { assert_ne!(crate::instrument_policy::policy(&d).requirement, "source_review_required", "{}", d.id); }
    }
    #[test]
    fn yu_tighten_trades_exit_the_same_day() {
        let dir = std::env::temp_dir().join(format!("tfcyu_tight{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (mut body, mut idx) = (String::from("Date,Time,Open,High,Low,Close\n"), String::from("Date,offset,bytes\n"));
        let start = body.len();
        // a long slide, then a turn with small one-minute wiggles
        for m in 570..960 {
            let i = (m - 570) as f64;
            let v = if i < 200.0 { 120.0 - 0.05 * i } else { 110.0 + 0.04 * (i - 200.0) } + 0.15 * (i * 1.3).sin() - if (190.0..200.0).contains(&i) { 1.5 } else { 0.0 };
            body.push_str(&format!("2020-01-02,{:02}:{:02},{v},{},{},{v}\n", m / 60, m % 60, v + 0.02, v - 0.02));
        }
        idx.push_str(&format!("2020-01-02,{start},{}\n", body.len() - start));
        std::fs::write(dir.join("T.m1.csv"), &body).unwrap();
        std::fs::write(dir.join("T.m1idx.csv"), &idx).unwrap();
        let r = vec![crate::Row { ticker: "SPY".into(), date: "2020-01-02".into(), open: 120., high: 120., low: 110., close: 115., volume: None }; 2];
        let mut x = Ctx::new(&r, &r, &[]);
        x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(dir.to_str().unwrap(), "T").unwrap())));
        let t = run(TIGHT, &x, 0, 1, &Params::new()).unwrap();
        assert!(!t.is_empty() && t.iter().all(|t| t.legs[0].i == t.exit_i && t.signal_i == t.exit_i) && t[0].dir > 0., "{:?}", t.iter().map(|t| (t.dir, t.legs[0].px, t.exit_px, t.reason.clone())).collect::<Vec<_>>());
    }
    #[test]
    fn gap_fill_needs_the_sell_off_before_the_break() {
        let days: [(&str, &[&str]); 3] = [
            ("2020-01-02", &["09:30,10,10,10,10"]),
            ("2020-01-03", &["09:30,11,11.5,10.9,11", "09:40,11,11,10.5,10.6", "09:50,11,11.6,11,11.6", "15:59,11.6,11.8,11.6,11.7"]),
            ("2020-01-06", &["09:30,12,12.5,11.9,12", "09:40,12,12.6,12,12.6", "09:50,12,12,11,11.5"]), // high passed before any sell-off
        ];
        let dir = std::env::temp_dir().join(format!("tfcyu_gapfill{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (mut body, mut idx) = (String::from("Date,Time,Open,High,Low,Close\n"), String::from("Date,offset,bytes\n"));
        for (d, lines) in days {
            let start = body.len();
            for l in lines { body.push_str(&format!("{d},{l}\n")); }
            idx.push_str(&format!("{d},{start},{}\n", body.len() - start));
        }
        std::fs::write(dir.join("T.m1.csv"), &body).unwrap();
        std::fs::write(dir.join("T.m1idx.csv"), &idx).unwrap();
        let bar = |d: &str, o: f64, h: f64, l: f64, c: f64| crate::Row { ticker: "SPY".into(), date: d.into(), open: o, high: h, low: l, close: c, volume: None };
        let r = vec![bar("2020-01-02", 10., 10., 10., 10.), bar("2020-01-03", 11., 11.8, 10.5, 11.7), bar("2020-01-06", 12., 12.6, 11., 11.5)];
        let mut x = Ctx::new(&r, &r, &[]);
        x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(dir.to_str().unwrap(), "T").unwrap())));
        let t = gap_fill(&x, 0, 2, 5);
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (1, 11.5, 1, 11.7));
    }
    #[test]
    fn gap_fill_trades_a_blank_volume_futures_session() {
        let dir = std::env::temp_dir().join(format!("tfcyu_blank{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut body = String::from("Date,Time,Open,High,Low,Close,Volume,OI\n2022-01-31,09:15,100,100,100,100,5,0\n"); // the file needs one day with volume
        for (d, open) in [("2022-02-01", 100.), ("2022-02-02", 110.)] {
            for m in 555..930 {
                // second day: first 5 minutes 109..111, a sell-off at 09:25, the break at 09:35
                let (h, l) = match (open > 100., m) { (true, 565) => (open, 108.), (true, 575) => (112., open), (true, _) if m < 560 => (111., 109.), _ => (open, open) };
                body.push_str(&format!("{d},{:02}:{:02},{open},{h},{l},{open},,0\n", m / 60, m % 60));
            }
        }
        let path = dir.join("T.FUT1.m1.csv");
        std::fs::write(&path, body).unwrap();
        std::fs::write(dir.join("T.FUT1.days.csv"), "Date,Expiry\n2022-02-01,2022-02-24\n2022-02-02,2022-02-24\n").unwrap();
        let bar = |d: &str| crate::Row { ticker: "NIFTY 50".into(), date: d.into(), open: 100., high: 112., low: 99., close: 100., volume: None };
        let r = vec![bar("2022-02-01"), bar("2022-02-02")];
        let mut x = Ctx::new(&r, &r, &[]);
        x.fut = Some(Box::leak(Box::new(crate::intraday::Minutes::scan_fut(path.to_str().unwrap()).unwrap())));
        let t = gap_fill(&x, 0, 1, 5);
        assert_eq!(t.iter().map(|t| (t.legs[0].i, t.legs[0].px, t.exit_px)).collect::<Vec<_>>(), vec![(1, 111., 110.)]);
    }
    #[test]
    fn hammer_enters_at_the_confirming_close_and_stops_at_the_body_low() {
        let bar = |k: usize, o: f64, h: f64, l: f64, c: f64| crate::Row { ticker: "AAA".into(), date: format!("2020-{:02}-{:02}", k / 28 + 1, k % 28 + 1), open: o, high: h, low: l, close: c, volume: Some(100.) };
        let mut r: Vec<crate::Row> = (0..30).map(|k| bar(k, 20., 20.5, 19.5, 20.)).collect();
        for (k, o) in [(30, 20.), (31, 19.), (32, 18.)] { r.push(bar(k, o, o, o - 1., o - 1.)); } // three red candles
        r.push(bar(33, 16., 16.3, 15., 16.2)); // hammer: tail 1.0, body 0.2
        r.push(bar(34, 16.2, 16.5, 16.1, 16.3)); // closes at the hammer high 16.3
        r.push(bar(35, 16.3, 16.35, 15.5, 15.6)); // trades through the body low 16.0
        let t = daily_setups(HAMMER, &Ctx::new(&r, &r, &[]), 0, 35);
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (34, 16.3, 35, 16.));
        assert_eq!(t[0].signal_i, 35); // the exit bar
    }
}
