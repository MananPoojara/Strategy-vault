//! Dave Gagné, "Trading Master Plan" (Deluxe online edition, 2005, tradingmasterplan.com; book id `dgtmp`; printed
//! pages = PDF - 5). Reading: lane B 29 Oct (laneb/b3/triage-301-360.json) and day lane A1 30 Oct (text layer
//! authors/gagne/text/tmp.txt; admission/spring_ref.py). Live: the spring buy / sell setup (p.112-116) with the book's
//! entry rule (p.165), initial stop (p.115-116) and management rules (p.165-166: 20 MA - 20 ATR - $0.05 trailing stop,
//! half out at the 5Xma extreme 20 MA + 5 ATR). Option `pattern`: sentiment switch / NRB /
//! hammer after the setup (p.112-115). `dgtmp_climactic`: p.128-129. Not coded: the 30-minute high entry (intraday),
//! points scoring (refinement), the time stop (no value), the gap rules (5- and 30-minute lows).
//! Book: US stocks; dollar amounts -> US indices, ETFs and stocks only.
use crate::connors::{atr, sma, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
/// Admitted ids (authors/gagne/admission/spring_ref.py (header)).
pub const REVIEWED: &[&str] = &["dgtmp_spring", "dgtmp_climactic"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const CLIMAX_NOTE: &str = "[Declared readings] Setup on the daily bars (p.128; short side mirrored, p.129): five or more consecutive red bars ending at the signal bar or at the bar before it; the signal bar is a narrow range bar (range below its 20-day average range) or a bottoming candle (hammer: lower shadow at least twice the body, upper shadow not longer than the body, p.61-63; topping candle = the mirrored shooting star); the volume of the signal bar and of the bar before are each above the 20-day average volume; the close is at least one 20-day ATR (Wilder) under the 20-day average. Buy stop $0.05 above the signal bar next day only, at the open if it gaps above; no trade when the fill is more than $0.25 above the stop (p.165). Stop $0.05 under the entry bar's low, active from the next day. Target: 40 % of the decline (from the high of the first red bar to the lowest low through the signal bar) added to that low, or the 20-day average of the previous close, whichever comes first; it counts on the entry day too, a gap past it fills at the open. No trade when the fill is already at or past the target. A day touching both stop and target is read stop first. No time exit (none printed). The 30-minute high entry is not coded (intraday). Card-specific choices: (1) narrow range = below the 20-day average range; (2) volume of the last two bars above the 20-day average; (3) well below = one ATR under the 20-day average; (4) target = 40 % of the decline or the 20-day average, whichever first. One position at a time; a position open at the end is marked at the last close. Book: US stocks; dollar amounts -> US indices, ETFs and stocks only.";

const NOTE: &str = "[Declared readings] Setup on the daily close (p.114-115): the last three bars each have a lower high and a lower low than the bar before and closed below their open (red); sell setup: three higher lows, higher highs and green bars. The book wants this pullback inside a 'phase two' uptrend (p.113, 115), a chart judgement; declared convention [not from the book]: the 20-day and the 40-day simple averages (the book's core averages, p.84) both rose on the setup day (both fell for a sell setup); option 1 = no trend filter. Entry next day on a buy stop one cent above the setup day's high ('trades above the prior day's high'), filled at the stop or at the open if it gaps above; no trade when the fill is more than $0.25 above the stop (p.165 'never buy a stock that has moved more than $0.25 above the ideal entry price'). Initial stop $0.05 below the lower of the entry day's and the setup day's low (p.115), live from the day after entry. Each close sets the next day's levels: trailing stop 20-day SMA - 20-day ATR (Wilder) - $0.05, used once above the stop, never lowered (p.165, rule 3 p.164); 5Xma extreme = 20-day SMA + 5 x ATR: the first day the high reaches it, half the position is sold there (or at the open if above), the other half on a later day that reaches the level again, or on the stop (p.166). A day that touches both the stop and the 5Xma level is read stop first [not from the book]. A gap through the stop exits at the open. Shorts mirror every level. Option: the '$1 rule' refinement (stop to break-even once the trade is $1 in profit, p.165-166). The $12 / $0.03 substitutions are not applied. Card-specific unstated choices (R4 #400/#404/#408): (1) the phase-two filter: the 20-day and 40-day simple averages both rising on the setup day [declared convention]; (2) the buy stop one cent above the setup day's high; (3) no trade when the fill is more than $0.25 above the stop (the book's ideal entry price read as the buy-stop level); (4) a day touching both the stop and the 5Xma level is read stop first; (5) half is sold at the first 5Xma touch and the other half on a later day that reaches the level again, or on the stop. Honest total: 5 card-specific choices. Engine-wide defaults / declared adaptations (labelled, not counted, R4 #404): stops fill at the level or the open on gaps and are live from the day after entry, Wilder ATR, one position at a time, no costs, the data window. One position at a time; trades open inside the test window; a position still open at the end is marked at the last close. Option `pattern` (p.112-115, off by default): the setup must be followed by 1 = a sentiment switch (a green bar after 3-5 red bars), 2 = a narrow range bar (range below its 20-day average range), 3 = a hammer (lower shadow at least twice the body, upper shadow not longer than the body, p.61-63; shooting star for shorts); the buy stop is $0.05 above that candle the next day. Stops as above, except the hammer: $0.05 under the entry day's bar (p.115).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "dgtmp_spring", name: "Spring buy / sell setup: three lower highs, lower lows and red bars in an uptrend, buy above the prior high; 20 MA - 20 ATR trail, half out at 20 MA + 5 ATR",
        group: "Gagné Trading Master Plan", session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "dgtmp",
        rules: &[
            "E|\"Spring buy setup entry criteria: Setup - Three or more consecutive lower highs with emphasis on the highs. Three or more consecutive lower lows. Three or more consecutive dark or red bars.\" (p.114); \"Action - Buy when the stock trades above the prior day's high\" (p.115)",
            "F|\"Don't forget you're looking for this pattern during an overall phase two\" (p.115); \"Uptrend: Defined by a series of higher highs and higher lows (phase two of the cycle)\" (p.35); \"Rising major moving averages represent positive market action or strength\" (p.84) - convention: rising 20- and 40-day averages",
            "E|\"Never buy a stock that has moved more than $0.25 above the ideal entry price\" (p.165)",
            "X|\"Place your initial stop $0.05 below the entry day's low or the prior day's low, whichever is lower\" (p.115); \"Trailing stop is used once the formula is greater then the initial stop. The formula is 20 MA - 20 ATR - $0.05.\" (p.165); \"The stop loss can never be lowered - only raised.\" (p.164)",
            "X|\"Use the 5Xma extreme profit rule ... The formula for taking profits is 5 times the ATR value + 20 MA.\" \"I always sell half of my position the first time it hits my extreme exit point ... and the back half again several days later using the 5Xma rule\" (p.166)",
            "E|Spring sell setup: \"Three or more consecutive higher lows ... higher highs ... green bars. Short when the stock trades below the prior day's low ... initial stop $0.05 below [above] the entry day's high or the prior day's high, whichever is higher\" (p.116)"],
        notes: NOTE, claim: None },
    StrategyDef { id: "dgtmp_climactic", name: "Climactic buy / sell setup: five red bars, reversal bar on high volume far under the 20 MA; buy above it, exit on a 40 % retracement or the 20 MA",
        group: "Gagné Trading Master Plan", session: 0, dir: "Long/Short", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: "dgtmp",
        rules: &[
            "E|\"Five or more consecutive red bars. A narrow range bar or bottoming candle signifying a reversal is at hand. Above-average volume, especially the last two bars. Extended well below the 20-period MA.\" (p.128)",
            "E|\"Buy $0.05 above the NRB or bottoming candle.\" (p.128)",
            "X|\"Place initial stop $0.05 below the entry bar's low. Sell after a 40-50 percent retracement in price or at or very near the 20-period MA.\" (p.128)",
            "E|Climactic sell setup: five or more green bars, narrow-range or topping candle, above-average volume, extended well above the 20-period MA; short $0.05 below it, stop $0.05 above the entry bar's high (p.129)"],
        notes: CLIMAX_NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        "dgtmp_spring" => Some(("dgtmp_spring", "Gagné spring setup", "3 lower highs/lows/red, 20MA-20ATR trail")),
        "dgtmp_climactic" => Some(("dgtmp_climactic", "Gagné climactic setup", "5 red bars, reversal bar far from the 20 MA")),
        _ => None,
    }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let side = p("side", "Sides: 0 = long and short (book), 1 = long only, 2 = short only", 0., 0., 2., 1.);
    if id == "dgtmp_climactic" { return Some(vec![side]); }
    (id == "dgtmp_spring").then(|| vec![
        p("trend", "Phase-two filter: 0 = 20- and 40-day averages both rising (declared convention), 1 = none", 0., 0., 1., 1.),
        p("be1", "$1 rule: 0 = off (book: optional refinement), 1 = stop to break-even after a $1 move", 0., 0., 1., 1.),
        p("pattern", "Entry candle after the setup: 0 = none (buy above the prior high), 1 = sentiment switch, 2 = narrow range bar, 3 = hammer / shooting star", 0., 0., 3., 1.),
        side])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(0., |d| d.def));
    let (trend, be1, side) = (g("trend").round() < 1., g("be1").round() >= 1., g("side").round() as i64);
    if id == "dgtmp_climactic" { return Some(climactic(x, from, to, side)); }
    let pattern = g("pattern").round() as i64;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let (m20, m40, a20) = (sma(c, 20), sma(c, 40), atr(x.r, 20));
    let setup = |t: usize, d: f64| -> bool {
        if t < 3 { return false; }
        let pat = (0..3).all(|j| { let k = t - j; d * (h[k - 1] - h[k]) > 0. && d * (l[k - 1] - l[k]) > 0. && d * (o[k] - c[k]) > 0. });
        pat && (!trend || (d * (m20[t] - m20[t - 1]) > 0. && d * (m40[t] - m40[t - 1]) > 0.))
    };
    // option `pattern` (R4 #1288): the candle at `t` that follows the setup at `t - 1`
    let candle = |t: usize, d: f64| -> bool {
        match pattern {
            1 => d * (c[t] - o[t]) > 0. && run_len(o, c, t - 1, d) <= 5,
            2 => narrow(h, l, t),
            _ => hammer(x, t, d),
        }
    };
    let mut out = vec![];
    // (dir, entry bar, entry px, kind, stop, half sold: (bar, px))
    let mut pos: Option<(f64, usize, f64, &'static str, f64, Option<(usize, f64)>)> = None;
    let close = |ps: &(f64, usize, f64, &'static str, f64, Option<(usize, f64)>), i: usize, px: f64, why: &str, open: bool| {
        let (exits, xp) = match ps.5 { Some((hi, hp)) => (vec![(hi, hp, 0.5), (i, px, 0.5)], (hp + px) / 2.), None => (vec![], px) };
        Trade { dir: ps.0, legs: vec![Leg { i: ps.1, px: ps.2, w: 1. }], exit_i: i, exit_px: xp, reason: why.into(), entry_kind: ps.3, signal_i: i, open, exits }
    };
    for t in 1..=to {
        if let Some(ps) = pos.as_mut() {
            let d = ps.0;
            if t > ps.1 {
                let tg = m20[t - 1] + d * 5. * a20[t - 1];
                let (fx, ax) = if d > 0. { (h[t], l[t]) } else { (l[t], h[t]) };
                let hit = if d * (o[t] - ps.4) <= 0. { Some(o[t]) } else if d * (ax - ps.4) <= 0. { Some(ps.4) } else { None };
                if let Some(px) = hit { let tr = close(ps, t, px, "Stop", false); out.push(tr); pos = None; }
                else if tg.is_finite() && d * (fx - tg) >= 0. {
                    let px = if d * (o[t] - tg) >= 0. { o[t] } else { tg };
                    match ps.5 { None => ps.5 = Some((t, px)), Some(_) => { let tr = close(ps, t, px, "5Xma extreme", false); out.push(tr); pos = None; } }
                }
            }
            // next day's stop from this close
            if let Some(ps) = pos.as_mut() {
                let d = ps.0;
                let tr = m20[t] - d * (a20[t] + x.dollars(t, 0.05));
                if tr.is_finite() && d * (tr - ps.4) > 0. { ps.4 = tr; }
                if be1 && d * ((if d > 0. { h[t] } else { l[t] }) - ps.2) >= x.dollars(t, 1.) && d * (ps.2 - ps.4) > 0. { ps.4 = ps.2; }
            }
            continue;
        }
        if t < from { continue; }
        for d in [1., -1.] {
            let ready = if pattern == 0 { setup(t - 1, d) } else { t >= 2 && setup(t - 2, d) && candle(t - 1, d) };
            if (d > 0. && side == 2) || (d < 0. && side == 1) || !ready { continue; }
            let off = x.dollars(t - 1, if pattern == 0 { 0.01 } else { 0.05 });
            let stp = if d > 0. { h[t - 1] + off } else { l[t - 1] - off };
            if d * ((if d > 0. { h[t] } else { l[t] }) - stp) < 0. { continue; }
            let gap = d * (o[t] - stp) > 0.;
            let fill = if gap { o[t] } else { stp };
            if d * (fill - stp) > x.dollars(t, 0.25) + 1e-9 { continue; }
            // hammer: stop under the entry day's bar only (p.115)
            let k = if pattern == 3 { t } else { t - 1 };
            let st = if d > 0. { l[t].min(l[k]) - x.dollars(t, 0.05) } else { h[t].max(h[k]) + x.dollars(t, 0.05) };
            let mut ps = (d, t, fill, if gap { "open" } else { "stop" }, st, None);
            let tr = m20[t] - d * (a20[t] + x.dollars(t, 0.05));
            if tr.is_finite() && d * (tr - ps.4) > 0. { ps.4 = tr; }
            if be1 && d * ((if d > 0. { h[t] } else { l[t] }) - fill) >= x.dollars(t, 1.) && d * (fill - ps.4) > 0. { ps.4 = fill; }
            pos = Some(ps);
            break;
        }
    }
    if let Some(ps) = pos { out.push(close(&ps, to, c[to], "open", true)); }
    Some(out)
}

/// Consecutive bars against direction `d` (red for a buy, green for a sell) ending at `t`.
fn run_len(o: &[f64], c: &[f64], t: usize, d: f64) -> usize {
    (0..=t).rev().take_while(|&k| d * (o[k] - c[k]) > 0.).count()
}

/// Range below its 20-day average range.
fn narrow(h: &[f64], l: &[f64], t: usize) -> bool {
    t >= 19 && h[t] - l[t] < (t - 19..=t).map(|k| h[k] - l[k]).sum::<f64>() / 20.
}

/// Hammer for d = 1, shooting star for d = -1 (p.61-63).
fn hammer(x: &Ctx, t: usize, d: f64) -> bool {
    let (o, h, l, c) = (x.o[t], x.h[t], x.l[t], x.c[t]);
    let (body, up, down) = ((c - o).abs(), h - o.max(c), o.min(c) - l);
    let (long, short) = if d > 0. { (down, up) } else { (up, down) };
    h > l && long > 0. && long >= 2. * body && short <= body
}

/// p.128-129. Entry on a stop $0.05 beyond the reversal bar; stop from the day after entry, target from the entry day.
fn climactic(x: &Ctx, from: usize, to: usize, side: i64) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let (m20, a20) = (sma(c, 20), atr(x.r, 20));
    let vol = |k: usize| x.r[k].volume.unwrap_or(f64::NAN);
    // the decline (advance) behind a setup on bar `s`: (its low (high), its size)
    let setup = |s: usize, d: f64| -> Option<(f64, f64)> {
        if s < 20 || !(d * (m20[s] - c[s]) >= a20[s]) || !(narrow(h, l, s) || hammer(x, s, d)) { return None; }
        let avg = (s - 19..=s).map(vol).sum::<f64>() / 20.;
        if !(vol(s) > avg && vol(s - 1) > avg) { return None; }
        let end = if run_len(o, c, s, d) >= 5 { s } else if run_len(o, c, s - 1, d) >= 5 { s - 1 } else { return None };
        let first = end + 1 - run_len(o, c, end, d);
        let (start, ext) = if d > 0. { (h[first], (first..=s).map(|k| l[k]).fold(f64::MAX, f64::min)) }
            else { (l[first], (first..=s).map(|k| h[k]).fold(f64::MIN, f64::max)) };
        Some((ext, d * (start - ext)))
    };
    let mut out = vec![];
    // (dir, entry bar, entry px, kind, stop, decline low, decline size)
    let mut pos: Option<(f64, usize, f64, &'static str, f64, f64, f64)> = None;
    let trade = |ps: (f64, usize, f64, &'static str, f64, f64, f64), i: usize, px: f64, why: &str, open: bool| Trade {
        dir: ps.0, legs: vec![Leg { i: ps.1, px: ps.2, w: 1. }], exit_i: i, exit_px: px, reason: why.into(), entry_kind: ps.3, signal_i: i, open, exits: vec![] };
    for t in 1..=to {
        if pos.is_none() {
            if t < from { continue; }
            for d in [1., -1.] {
                if (d > 0. && side == 2) || (d < 0. && side == 1) { continue; }
                let Some((ext, size)) = setup(t - 1, d) else { continue };
                let stp = if d > 0. { h[t - 1] + x.dollars(t - 1, 0.05) } else { l[t - 1] - x.dollars(t - 1, 0.05) };
                if d * ((if d > 0. { h[t] } else { l[t] }) - stp) < 0. { continue; }
                let gap = d * (o[t] - stp) > 0.;
                let fill = if gap { o[t] } else { stp };
                let tg = if d > 0. { (ext + 0.4 * size).min(m20[t - 1]) } else { (ext - 0.4 * size).max(m20[t - 1]) };
                if d * (fill - stp) > x.dollars(t, 0.25) + 1e-9 || d * (tg - fill) <= 0. { continue; }
                let st = if d > 0. { l[t] - x.dollars(t, 0.05) } else { h[t] + x.dollars(t, 0.05) };
                pos = Some((d, t, fill, if gap { "open" } else { "stop" }, st, ext, size));
                break;
            }
        }
        let Some(ps) = pos else { continue };
        let (d, entry_day) = (ps.0, t == ps.1);
        let tg = if d > 0. { (ps.5 + 0.4 * ps.6).min(m20[t - 1]) } else { (ps.5 - 0.4 * ps.6).max(m20[t - 1]) };
        let (fx, ax) = if d > 0. { (h[t], l[t]) } else { (l[t], h[t]) };
        let exit = if !entry_day && d * (o[t] - ps.4) <= 0. { Some((o[t], "Stop")) }
            else if !entry_day && d * (ax - ps.4) <= 0. { Some((ps.4, "Stop")) }
            else if !entry_day && d * (o[t] - tg) >= 0. { Some((o[t], "Target")) }
            else if d * (fx - tg) >= 0. { Some((tg, "Target")) }
            else { None };
        if let Some((px, why)) = exit { out.push(trade(ps, t, px, why, false)); pos = None; }
    }
    if let Some(ps) = pos { out.push(trade(ps, to, c[to], "open", true)); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn narrow_bar_and_hammer() {
        let row = |o: f64, h: f64, l: f64, c: f64| crate::Row { ticker: "X".into(), date: "2020-01-01".into(), open: o, high: h, low: l, close: c, volume: None };
        let mut r: Vec<_> = (0..19).map(|_| row(10., 12., 8., 9.)).collect();
        r.push(row(10., 10.2, 9., 10.1)); // small body, long lower shadow, range under the average
        let x = Ctx::new(&r, &r, &[]);
        assert!(narrow(&x.h, &x.l, 19) && hammer(&x, 19, 1.) && !hammer(&x, 19, -1.) && !hammer(&x, 18, 1.));
        assert_eq!(run_len(&x.o, &x.c, 18, 1.), 19);
    }
    #[test]
    fn climax_buys_the_hammer_and_keeps_the_trade_at_the_window_end() {
        let row = |o: f64, h: f64, l: f64, c: f64, v: f64| crate::Row { ticker: "X".into(), date: "2020-01-01".into(), open: o, high: h, low: l, close: c, volume: Some(v) };
        let mut r: Vec<_> = (0..30).map(|_| row(100., 101., 99., 100., 100.)).collect();
        for k in 0..5 { let p = 99. - 3. * k as f64; r.push(row(p, p + 0.2, p - 3., p - 2.5, 100. + 100. * k as f64)); }
        r.push(row(84., 84.3, 82., 84.2, 900.)); // green hammer after five red bars
        r.push(row(84., 85., 83.8, 84.9, 100.)); // entry day: buy stop 84.35
        let x = Ctx::new(&r, &r, &[]);
        let t = run("dgtmp_climactic", &x, 20, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() == 1 && t[0].dir == 1. && t[0].legs[0].i == 36 && (t[0].legs[0].px - 84.35).abs() < 1e-9 && t[0].open, "{:?}", t.len());
    }
    #[test]
    fn ids_and_params() {
        assert!(reviewed("dgtmp_spring") && !reviewed("dgtmp_x") && params("dgtmp_spring").unwrap().len() == 4);
        assert!(reviewed("dgtmp_climactic") && params("dgtmp_climactic").unwrap().len() == 1);
    }
}
