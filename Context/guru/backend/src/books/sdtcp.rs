//! Suri Duddella, "Trade Chart Patterns Like The Pros" (surinotes.com, 2007; research share Trading Knowledge I/Suri Duddella -
//! Trade Chart Patterns Like The Pros (Included TS Code) (surinotes.com)/). Book id `sdtcp`. Three rules with their own entry,
//! stop and target or time exit: n-Bar Rallies/Declines (p.27-30), NR7ID with previous-bar breakout (p.31-34) and the Donchian
//! 4-week channel with an ATR target (p.123-126). Lane K8 (titles loop, 1 Nov 2026); independent check
//! authors/titles-1030/K8w/k8_ref.py (header). The book's other patterns are held (see the notes).
use crate::connors::{atr, Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

/// Admitted ids (authors/titles-1030/K8w/k8_ref.py (header)).
pub const REVIEWED: &[&str] = &["sdtcp_nbar", "sdtcp_nr7id", "sdtcp_donchian",
    "sdtcp_3lpb", "sdtcp_market_structure", "sdtcp_bar_groups", "sdtcp_matching", "sdtcp_wr7od"];
const PATTERNS: [&str; 5] = ["sdtcp_3lpb", "sdtcp_market_structure", "sdtcp_bar_groups", "sdtcp_matching", "sdtcp_wr7od"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

macro_rules! common { () => { " One position at a time; exits are tested from the bar after the entry bar (daily bars cannot show the order of moves inside the entry bar); when a stop and a target are both inside one bar, the stop is taken. Stop entries fill at the level or at the open when the bar gaps through it; the same for stop exits and targets. One tick = 0.01 on US prices, 0.05 on NSE. The book's examples are Russell 2000 e-mini tick charts and daily/weekly US stocks ('any time-frame'): daily ETFs, US/India indices and stocks are a declared application. No printed results. The book's other patterns have their own cards or are not yet coded." } }
const NBAR: &str = concat!("[Declared readings] A new-low bar = a low below the lowest low of the 21 bars before it ('at least a 21-bar new high and new-low'); the setup = a streak of at least 3 such bars in a row ('at least 3 new highs or 3 new lows successively'), the whole streak counted. Buy stop one tick above the high of the last new-low bar, valid on the next bar only ('After an exhaustion move, enter a long one tick ... above the last falling bar's high'). Stop one tick below the lowest low of the streak; target = entry + 62% of the streak's range (highest high to lowest low of its bars; 'a target 62% to 100%'; 100% is an option). Short mirror on new-high streaks; long only is an option; when a bar ends both streaks the long setup is used.", common!());
const NR7: &str = concat!("[Declared readings] NR7 = a daily range narrower than each of the 6 days before; inside day = high below the previous high and low above the previous low (p.31). 'enter a long trade on the next day if the price trades 10 cents above the previous days high or enter a short if the price trades 10 cents below the previous days' low' (the GOOG daily version, p.33): 0.10 above or below, the next day only; a day that trades both levels is skipped (the order is unknown on daily bars). 'Trade stops are placed on the other end of NR7ID against the trade'; 'should be closed within 1-3 bars (days)': out at the close of the 3rd day counting the entry day (1 and 2 are options). The ORB version (10-bar open-to-high/low distances) is not coded.", common!());
const LPB: &str = "[Declared readings] Three line break drawn on daily closes (a new box on a close beyond the last box; a reversal only on a close beyond the last three boxes). A trade is taken on the close that draws a reversal box, at that close (the box edge); a stop order beyond the box is not used because 5 to 10% of its trades also reached the stop on the entry day, an order daily bars cannot show. Stop one tick beyond the other end of that box; target twice the box length from the entry. Both sides. One position at a time; when a stop and a target are both inside one bar, the stop is taken. One tick = 0.01 on US prices, 0.05 on NSE.";
const MS: &str = "[Declared readings] Market Structure Low: a close below the 20 closes before it (the downtrend test, not printed), then a lower close, then a higher close. Long on the first close within the next 3 bars above the highest close of the three candles (p.33; the p.36 trigger, the third candle's high, is a setting), at that close. The structure is dropped if price trades below its low first. Stop one tick below the structure's low; out on the close that triggers the opposite (High) structure, which also reverses the trade. No 'key level' filter. When a bar opens beyond the stop the exit is at the open. One tick = 0.01 on US prices, 0.05 on NSE.";
const BG: &str = "[Declared readings] The printed three- and four-bar groups (p.40-41, pictures; group 1 by default, 2, 3, 4, 7 and 8 as settings; groups 5 and 6 are not coded). Stop order one tick beyond the printed bar, live for 3 bars (p.17), filled at the open when the bar gaps through it. Stop one tick beyond the group. Target = the last major swing beyond the entry level, a swing being a high (low) with 5 bars each side that are not beyond it (not printed); no trade without one. Exits are tested from the bar after entry; when a stop and a target are both inside one bar, the stop is taken. Groups 2 and 4 put more of their trades' stops inside the entry bar than group 1 on some markets.";
const MT: &str = "[Declared readings] Three or more bars in a row with lows (highs) within 0.1% of each other (not printed). The breakout bar is the first close above the highest high (below the lowest low) of those bars within 3 bars. Stop order one tick beyond that bar, live 3 bars; stop one tick beyond the pattern; half out at one breakout-bar length, half at two (the split is not printed). Both sides. When a stop and a target are both inside one bar, the stop is taken.";
const WR: &str = "[Declared readings] A daily range wider than each of the 6 before that is also an outside bar. Trend = the close against its 50-day average (not printed; 0 takes either side). Stop order one tick beyond the bar in the trend's direction, live 3 bars (p.17); stop one tick beyond the other end; target 50% of the bar's range from the entry level (50 to 100% printed). When a stop and a target are both inside one bar, the stop is taken. On QQQ, NDX, NIFTY 50 and Indian stocks 5.1 to 5.9% of trades had both on one day, so no results are published there.";
const DON: &str = concat!("[Declared readings] 4 weeks = 20 trading days. Long on a stop at the highest high of the 20 bars before today ('Enter long ... when price exceeds the highest high of a 4-week range'), short at the 20-bar lowest low; a day that crosses both is skipped. Target = 2 x Wilder ATR(14) from the entry price (the book: '1.5 to 2 Average True Ranges'; the ATR period is not printed; 1.5 is an option), using the ATR known at the previous close. Stop = the channel's mid-point when the trade is entered ('Protect trades at mid-channel level'; the 10-day low/high alternative is not used). The mid-channel is fixed when the order is placed, as in the worked example (\"Place a 'stop' order at mid channel above the trade entry bar\"); the general text names the channel line, so this is one more unstated choice. After an exit the next breakout re-enters.", common!());

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, rules, notes| StrategyDef { id, name, group: "Duddella Trade Chart Patterns", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: "sdtcp", rules, notes, claim: None };
    vec![
        d("sdtcp_nbar", "n-Bar Decline / Rally: after 3+ successive 21-bar new lows, buy a tick above the last bar's high; 62% target, stop under the run", &[
            "F|\"Prices must make at least a 21-bar new high and new-low, and at least 3 new highs or 3 new lows successively\" (p.27)",
            "E|\"After an exhaustion move, enter a long one tick or 5 cents above the last falling bar's high, or enter a short one tick below the last rising bar's low\" (p.27)",
            "X|\"Place a stop order one tick below the low of the falling bar in a long setup\"; \"Place a target 62% to 100% of the entire range of n-bar Rally/Declines\" (p.27)"], NBAR),
        d("sdtcp_nr7id", "NR7 inside day: next day 10 cents beyond its high or low, stop at the other end, out within 3 days", &[
            "F|\"NR7 is defined as the daily range which is narrower than the prior 6-Day range\"; inside day \"completely encompassed by the previous days' range\" (p.31)",
            "E|\"enter a long trade on the next day if the price trades 10 cents above the previous days high or enter a short if the price trades 10 cents below the previous days' low\" (p.33)",
            "X|\"Trade stops are placed on the other end of NR7ID against the trade ... should be closed within 1-3 bars (days)\" (p.33)"], NR7),
        d("sdtcp_donchian", "Donchian 4-week breakout with a 2-ATR target and a mid-channel stop", &[
            "E|\"Enter long or cover short when price exceeds the highest high of a 4-week range. Enter a short when price falls below the lowest-low of a 4-week range\" (p.123)",
            "X|\"Exit trades when prices reach 1.5 to 2 Average True Ranges from the entry\"; \"Protect trades at mid-channel level\" (p.123)"], DON),
        d("sdtcp_3lpb", "Three line price break reversal: enter on the reversal box, stop at its other end, target twice its length", &[
            "E|\"A 'long' entry is placed at 831 level\", on the candle that \"closed above the high of the three candles\" (p.29)",
            "X|\"A stop order is placed at the low of this breakout candle\"; \"use 2 times the length of the bar as the target\" (p.29)"], LPB),
        d("sdtcp_market_structure", "Market Structure Low / High: buy the close above the three-candle structure, stop under it", &[
            "F|\"A new low, lower low, higher low of CLOSE\" (p.33)",
            "E|\"A MSL based long is triggered when prices close above the highest close value\" (p.33)",
            "X|\"Place a 'stop' order one-tick below the low of the MSL\"; \"Target a reversal MSH formation\" (p.36)"], MS),
        d("sdtcp_bar_groups", "Three-bar groups: trade beyond the printed bar, stop beyond the group, target the last major swing", &[
            "E|\"Trade above H[3]\" after H[3]>H[2], C[2]<C[1], L[1]>L[2], H[1]>H[2] (group 1, p.40)",
            "X|\"targets are usually at a major swing high or major swing low\"; \"place a stop order below the lowest low of the three bars\" (p.39)"], BG),
        d("sdtcp_matching", "Matching highs / lows: enter beyond the breakout bar, targets one and two bar lengths", &[
            "E|\"a 'long' trade may be entered above the high of the breakout bar\" (p.43)",
            "X|\"Place a 'stop' order below the low of the pattern\"; targets at one and two times the length of the breakout bar (p.43)"], MT),
        d("sdtcp_wr7od", "Widest-range-of-7 outside day, traded with the trend", &[
            "F|\"the widest range in the last 7 bars\" and an outside bar; \"Trades are only entered in the direction of the current trend\" (p.55)",
            "E|\"trade only 'long' one tick above the high of the WR7OD bar\" (p.55)",
            "X|\"'stop' order one-tick below the low\"; \"targets of 50% to 100% of the WR7OD range\" (p.55)"], WR),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        "sdtcp_nbar" => Some(("sdtcp_nbar", "Duddella n-Bar Rally/Decline", "21-bar, 3 bars, 62%")),
        "sdtcp_nr7id" => Some(("sdtcp_nr7id", "Duddella NR7ID breakout", "10 cents, 3 days")),
        "sdtcp_donchian" => Some(("sdtcp_donchian", "Duddella Donchian 4-week", "20 days, 2 ATR")),
        "sdtcp_3lpb" => Some(("sdtcp_3lpb", "Duddella three line break", "3 lines, 2x box")),
        "sdtcp_market_structure" => Some(("sdtcp_market_structure", "Duddella Market Structure", "20-close low")),
        "sdtcp_bar_groups" => Some(("sdtcp_bar_groups", "Duddella three-bar groups", "group 1")),
        "sdtcp_matching" => Some(("sdtcp_matching", "Duddella matching highs/lows", "3 bars, 0.1%")),
        "sdtcp_wr7od" => Some(("sdtcp_wr7od", "Duddella WR7 outside day", "50-day trend, 50%")),
        _ => None,
    }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        "sdtcp_nbar" => Some(vec![p("min", "New-low (new-high) bars in a row, at least (3)", 3., 2., 10., 1.),
            p("pct", "Target, % of the run's range (62; up to 100)", 62., 20., 100., 1.), p("side", "1 = long only (default 0: long and short)", 0., 0., 1., 1.)]),
        "sdtcp_nr7id" => Some(vec![p("off", "Entry offset beyond the NR7ID bar (0.10 = '10 cents')", 0.10, 0., 5., 0.05),
            p("days", "Close the trade at the close of this day, entry day = 1 (3; 1-3)", 3., 1., 3., 1.)]),
        "sdtcp_donchian" => Some(vec![p("mult", "Target in ATR(14) from the entry (2; 1.5 option)", 2., 1., 4., 0.5)]),
        "sdtcp_3lpb" => Some(vec![p("lines", "Lines that a reversal must break (3)", 3., 2., 4., 1.), p("mult", "Target, box lengths (2)", 2., 1., 4., 0.5)]),
        "sdtcp_market_structure" => Some(vec![p("lb", "New low (high) close = beyond this many closes (20)", 20., 5., 60., 5.),
            p("trigger", "0 = close beyond the highest close (p.33), 1 = beyond the third candle's high (p.36)", 0., 0., 1., 1.)]),
        "sdtcp_bar_groups" => Some(vec![p("group", "Bar group (1; also 2, 3, 4, 7, 8)", 1., 1., 8., 1.), p("swing", "Major swing: bars each side (5)", 5., 2., 20., 1.)]),
        "sdtcp_matching" => Some(vec![p("tol", "Lows (highs) match within, % (0.1)", 0.1, 0., 1., 0.05)]),
        "sdtcp_wr7od" => Some(vec![p("pct", "Target, % of the bar's range (50; up to 100)", 50., 50., 100., 10.),
            p("trend", "Trend average, days (50; 0 = either side)", 50., 0., 200., 10.)]),
        _ => None,
    }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(f64::NAN, |d| d.def));
    if PATTERNS.contains(&id) { return Some(run_orders(x, from, to, signals(id, x, &g))); }
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let tick = x.market_tick();
    let a = atr(x.r, 14);
    let strict = id == "sdtcp_donchian";
    // pending entry: (side 1/-1/0 = both, (long level, short level), (long stop, short stop), target distance)
    let mut pend: Option<(i8, (f64, f64), (f64, f64), Option<f64>)> = None;
    // position: (dir, entry bar, entry price, stop, target, last bar)
    let mut pos: Option<(f64, usize, f64, f64, Option<f64>, Option<usize>)> = None;
    let mut out = vec![];
    let new_low = |k: usize| k >= 21 && l[k] < l[k - 21..k].iter().copied().fold(f64::INFINITY, f64::min);
    let new_high = |k: usize| k >= 21 && h[k] > h[k - 21..k].iter().copied().fold(f64::NEG_INFINITY, f64::max);
    for i in from..=to {
        if let (None, Some((d, lvl, stp, rng))) = (pos, pend) {
            let (mut hl, mut hs) = if strict { (h[i] > lvl.0, l[i] < lvl.1) } else { (h[i] >= lvl.0, l[i] <= lvl.1) };
            if d == 0 && hl && hs { hl = false; hs = false; }
            if d >= 0 && hl { let ep = o[i].max(lvl.0); pos = Some((1., i, ep, stp.0, rng.map(|r| ep + r), None)); }
            else if d <= 0 && hs { let ep = o[i].min(lvl.1); pos = Some((-1., i, ep, stp.1, rng.map(|r| ep - r), None)); }
            if let Some(q) = pos.as_mut() {
                if id == "sdtcp_nr7id" { q.5 = Some(i + g("days").round().max(1.) as usize - 1); }
                if id == "sdtcp_donchian" { let m = g("mult") * a[i - 1]; q.4 = Some(if q.0 > 0. { q.2 + m } else { q.2 - m }); }
            }
        }
        pend = None;
        if let Some((d, e, ep, stp, tg, _)) = pos {
            if i > e {
                // R4 #934: a target the open has passed fills at the open, before the stop
                let px = if tg.is_some_and(|t| d * (o[i] - t) >= 0.) { Some(o[i]) }
                    else if d > 0. && l[i] <= stp { Some(o[i].min(stp)) } else if d < 0. && h[i] >= stp { Some(o[i].max(stp)) }
                    else if let Some(t) = tg.filter(|&t| (d > 0. && h[i] >= t) || (d < 0. && l[i] <= t)) { Some(if d > 0. { o[i].max(t) } else { o[i].min(t) }) }
                    else { None };
                if let Some(px) = px { out.push(mk(d, e, ep, "stop", i, px, "stop or target", false, i)); pos = None; }
            }
        }
        if let Some((d, e, ep, _, _, Some(last))) = pos {
            if i >= last { out.push(mk(d, e, ep, "stop", i, c[i], "time exit", false, i)); pos = None; }
        }
        if pos.is_none() && i < to {
            match id {
                "sdtcp_nbar" => {
                    let (mn, pct) = (g("min").round().max(1.) as usize, g("pct") / 100.);
                    let sides: &[i8] = if g("side") >= 1. { &[1] } else { &[1, -1] };
                    for &d in sides {
                        let f = |k: usize| if d > 0 { new_low(k) } else { new_high(k) };
                        let mut k = i as i64;
                        while k >= 0 && f(k as usize) { k -= 1; }
                        let run = (k + 1) as usize..=i;
                        if i as i64 - k >= mn as i64 {
                            let hi = h[run.clone()].iter().copied().fold(f64::NEG_INFINITY, f64::max);
                            let lo = l[run].iter().copied().fold(f64::INFINITY, f64::min);
                            pend = Some((d, (h[i] + tick, l[i] - tick), (lo - tick, hi + tick), Some(pct * (hi - lo))));
                            break;
                        }
                    }
                }
                "sdtcp_nr7id" => {
                    if i >= 7 && (i - 6..i).all(|j| h[i] - l[i] < h[j] - l[j]) && h[i - 1] > h[i] && l[i - 1] < l[i] {
                        let off = g("off");
                        pend = Some((0, (h[i] + off, l[i] - off), (l[i], h[i]), None));
                    }
                }
                _ => {
                    if i >= 19 {
                        let hh = h[i - 19..=i].iter().copied().fold(f64::NEG_INFINITY, f64::max);
                        let ll = l[i - 19..=i].iter().copied().fold(f64::INFINITY, f64::min);
                        pend = Some((0, (hh, ll), ((hh + ll) / 2., (hh + ll) / 2.), None));
                    }
                }
            }
        }
    }
    if let Some((d, e, ep, ..)) = pos { out.push(mk(d, e, ep, "stop", to, c[to], "open", true, to)); }
    Some(out)
}

/// An order placed at the close of its signal bar. `lvl` None = filled at that close, else a stop entry live for 3 bars.
#[derive(Clone, Copy)]
struct Ord3 { d: f64, lvl: Option<f64>, stp: f64, tg: Option<f64>, rng: Option<f64>, two: bool }

/// Per bar: the orders placed at its close, and the directions whose open positions close at it (opposite structure).
type Signals = (Vec<Vec<Ord3>>, Vec<Vec<f64>>);

fn signals(id: &str, x: &Ctx, g: &dyn Fn(&str) -> f64) -> Signals {
    let (o, h, l, c, n, t) = (&x.o, &x.h, &x.l, &x.c, x.r.len(), x.market_tick());
    let (mut out, mut ex): Signals = (vec![vec![]; n], vec![vec![]; n]);
    let max = |v: &[f64]| v.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let min = |v: &[f64]| v.iter().copied().fold(f64::INFINITY, f64::min);
    let q = |d: f64, lvl: Option<f64>, stp: f64| Ord3 { d, lvl, stp, tg: None, rng: None, two: false };
    match id {
        "sdtcp_3lpb" => {
            let (k, mult) = (g("lines").round().max(1.) as usize, g("mult"));
            let (mut boxes, mut up): (Vec<(f64, f64)>, bool) = (vec![], false);
            for i in 1..n {
                let Some(&(a, z)) = boxes.last() else {
                    if c[i] != c[0] { boxes.push((c[0].min(c[i]), c[0].max(c[i]))); up = c[i] > c[0]; }
                    continue;
                };
                let last = &boxes[boxes.len().saturating_sub(k)..];
                let lo = last.iter().fold(f64::INFINITY, |m, b| m.min(b.0));
                let hi = last.iter().fold(f64::NEG_INFINITY, |m, b| m.max(b.1));
                let new = if up && c[i] > z { Some((z, c[i], true)) } else if up && c[i] < lo { Some((c[i], a, false)) }
                    else if !up && c[i] < a { Some((c[i], a, false)) } else if !up && c[i] > hi { Some((z, c[i], true)) } else { None };
                if let Some((bl, bh, nu)) = new {
                    boxes.push((bl, bh));
                    if nu != up {
                        let (d, stp) = if nu { (1., bl - t) } else { (-1., bh + t) };
                        out[i].push(Ord3 { rng: Some(mult * (bh - bl)), ..q(d, None, stp) });
                    }
                    up = nu;
                }
            }
        }
        "sdtcp_market_structure" => {
            let (lb, third) = (g("lb").round().max(1.) as usize, g("trigger") >= 1.);
            // per side: (bar formed, trigger price, structure extreme)
            let mut wait: [Option<(usize, f64, f64)>; 2] = [None, None];
            for i in lb + 2..n {
                for (s, d) in [(0, 1.), (1, -1.)] {
                    let Some((j, trg, ext)) = wait[s] else { continue };
                    let broke = if d > 0. { l[i] < ext } else { h[i] > ext };
                    if broke || i - j > 3 { wait[s] = None; continue; }
                    if (c[i] - trg) * d > 0. {
                        wait[s] = None;
                        ex[i].push(d);
                        out[i] = vec![q(d, None, ext - d * t)];
                    }
                }
                let a = i - 2;
                let prev = &c[a - lb..a];
                for (s, d) in [(0, 1.), (1, -1.)] {
                    let new = if d > 0. { c[a] < min(prev) } else { c[a] > max(prev) };
                    if new && (c[i - 1] - c[a]) * d < 0. && (c[i] - c[i - 1]) * d > 0. {
                        let trg = if third { if d > 0. { h[i] } else { l[i] } } else if d > 0. { max(&c[a..=i]) } else { min(&c[a..=i]) };
                        wait[s] = Some((i, trg, if d > 0. { min(&l[a..=i]) } else { max(&h[a..=i]) }));
                    }
                }
            }
        }
        "sdtcp_bar_groups" => {
            let (grp, s) = (g("group").round() as i32, g("swing").round().max(1.) as usize);
            let (mut sh, mut sl): (Vec<f64>, Vec<f64>) = (vec![], vec![]);
            for i in 0..n {
                if i >= 2 * s {
                    let k = i - s;
                    if h[k] > max(&h[k - s..k]) && h[k] >= max(&h[k + 1..=i]) { sh.push(h[k]); }
                    if l[k] < min(&l[k - s..k]) && l[k] <= min(&l[k + 1..=i]) { sl.push(l[k]); }
                }
                if i < 3 { continue; }
                // bar 1 is the newest (the book's O[1])
                let (op, hi, lo, cl) = (|j: usize| o[i + 1 - j], |j: usize| h[i + 1 - j], |j: usize| l[i + 1 - j], |j: usize| c[i + 1 - j]);
                let (sides, size): (Vec<(f64, f64)>, usize) = match grp {
                    1 if hi(3) > hi(2) && cl(2) < cl(1) && lo(1) > lo(2) && hi(1) > hi(2) => (vec![(1., hi(3))], 3),
                    2 if hi(3) > hi(2) && cl(2) < cl(1) && lo(2) < lo(3) && op(1) < cl(2) && cl(1) > cl(2) && lo(1) < lo(2) => (vec![(1., hi(2))], 3),
                    3 if hi(3) > hi(2) && cl(2) < cl(3) && op(1) > cl(2) && hi(1) > hi(3) => (vec![(1., hi(1))], 3),
                    4 if hi(3) > hi(2) && hi(2) > hi(1) && lo(3) < lo(2) && lo(2) < lo(1) => (vec![(1., hi(3)), (-1., lo(3))], 3),
                    7 if hi(4) < hi(3) && cl(3) > cl(2) && op(1) < cl(2) && cl(1) > cl(2) => (vec![(1., hi(3))], 4),
                    8 if hi(3) < hi(4) && cl(3) > cl(4) && hi(2) > hi(3) && cl(2) < cl(3) && lo(1) < lo(3) && cl(1) > cl(3) => (vec![(1., hi(2))], 4),
                    _ => continue,
                };
                for (d, at) in sides {
                    let lvl = at + d * t;
                    let pool = if d > 0. { &sh } else { &sl };
                    let Some(&tg) = pool.iter().rev().find(|&&v| (v - lvl) * d > 0.) else { continue };
                    let stp = if d > 0. { min(&l[i + 1 - size..=i]) - t } else { max(&h[i + 1 - size..=i]) + t };
                    out[i].push(Ord3 { tg: Some(tg), ..q(d, Some(lvl), stp) });
                }
            }
        }
        "sdtcp_matching" => {
            let tol = g("tol") / 100.;
            // per side: (last matching bar, pattern high, pattern low)
            let mut wait: [Option<(usize, f64, f64)>; 2] = [None, None];
            for i in 2..n {
                for (s, d) in [(0, 1.), (1, -1.)] {
                    let Some((j, ph, pl)) = wait[s] else { continue };
                    if (if d > 0. { l[i] < pl } else { h[i] > ph }) || i - j > 3 { wait[s] = None; continue; }
                    if if d > 0. { c[i] > ph } else { c[i] < pl } {
                        wait[s] = None;
                        let (lvl, stp) = if d > 0. { (h[i] + t, pl - t) } else { (l[i] - t, ph + t) };
                        out[i].push(Ord3 { rng: Some(h[i] - l[i]), two: true, ..q(d, Some(lvl), stp) });
                    }
                }
                for (s, v) in [(0, l), (1, h)] {
                    let mut k = i;
                    while k > 0 && max(&v[k - 1..=i]) - min(&v[k - 1..=i]) <= tol * min(&v[k - 1..=i]) { k -= 1; }
                    if i - k + 1 >= 3 { wait[s] = Some((i, max(&h[k..=i]), min(&l[k..=i]))); }
                }
            }
        }
        _ => {
            let (tn, pct) = (g("trend").round().max(0.) as usize, g("pct") / 100.);
            for i in 6.max(tn.saturating_sub(1))..n {
                let r = h[i] - l[i];
                if !((i - 6..i).all(|j| r > h[j] - l[j]) && h[i] > h[i - 1] && l[i] < l[i - 1]) { continue; }
                let m = if tn > 0 { c[i + 1 - tn..=i].iter().sum::<f64>() / tn as f64 } else { 0. };
                for d in [1., -1.] {
                    if tn > 0 && (c[i] - m) * d <= 0. { continue; }
                    let (lvl, stp) = if d > 0. { (h[i] + t, l[i] - t) } else { (l[i] - t, h[i] + t) };
                    out[i].push(Ord3 { tg: Some(lvl + d * pct * r), ..q(d, Some(lvl), stp) });
                }
            }
        }
    }
    (out, ex)
}

/// One position at a time; stop entries live 3 bars (p.17) and an order pair hit on both sides in one bar is dropped;
/// exits from the bar after entry, stop before target unless the open has passed the target (R4 #934).
fn run_orders(x: &Ctx, from: usize, to: usize, (sig, ex): Signals) -> Vec<Trade> {
    struct Pos { d: f64, e: usize, ep: f64, stp: f64, tg: Option<f64>, tg2: Option<f64>, half: Option<(usize, f64)>, kind: &'static str }
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let done = |p: &Pos, i: usize, px: f64, why: &str, open: bool| {
        let avg = p.half.map_or(px, |(_, a)| 0.5 * a + 0.5 * px);
        let mut t = mk(p.d, p.e, p.ep, p.kind, i, avg, why, open, i);
        if let Some((k, a)) = p.half { t.exits = vec![(k, a, 0.5), (i, px, 0.5)]; }
        t
    };
    let enter = |q: Ord3, i: usize, ep: f64| Pos { d: q.d, e: i, ep, stp: q.stp, tg: q.rng.map(|r| ep + q.d * r).or(q.tg),
        tg2: q.rng.filter(|_| q.two).map(|r| ep + q.d * 2. * r), half: None, kind: if q.lvl.is_some() { "stop" } else { "close" } };
    let (mut pos, mut pend, mut out): (Option<Pos>, Option<(usize, &[Ord3])>, Vec<Trade>) = (None, None, vec![]);
    for i in from..=to {
        if let (None, Some((last, orders))) = (&pos, pend) {
            if i <= last {
                let mut hit = orders.iter().filter(|q| q.lvl.is_some_and(|v| if q.d > 0. { h[i] >= v } else { l[i] <= v }));
                if let Some(&q) = hit.next() {
                    pend = None;
                    let lvl = q.lvl.unwrap_or(c[i]);
                    if hit.next().is_none() { pos = Some(enter(q, i, if q.d > 0. { o[i].max(lvl) } else { o[i].min(lvl) })); }
                }
            }
        }
        if let Some(mut p) = pos.take() {
            let mut gone = false;
            if i > p.e {
                let d = p.d;
                let stopped = if d > 0. { l[i] <= p.stp } else { h[i] >= p.stp };
                while let Some(tg) = p.tg {
                    let passed = d * (o[i] - tg) >= 0.;
                    if !(passed || (!stopped && if d > 0. { h[i] >= tg } else { l[i] <= tg })) { break; }
                    let px = if passed { o[i] } else { tg };
                    match p.tg2.take() {
                        Some(next) => { p.half = Some((i, px)); p.tg = Some(next); }
                        None => { out.push(done(&p, i, px, "target", false)); gone = true; break; }
                    }
                }
                if !gone && stopped {
                    // the open may have filled a first target above; the rest then leaves at the stop level
                    let px = if p.half.is_some_and(|(k, _)| k == i) { p.stp } else if d > 0. { o[i].min(p.stp) } else { o[i].max(p.stp) };
                    out.push(done(&p, i, px, "stop", false));
                    gone = true;
                }
                if !gone && ex[i].contains(&-d) { out.push(done(&p, i, c[i], "opposite structure", false)); gone = true; }
            }
            if !gone { pos = Some(p); }
        }
        if pos.is_none() && i < to {
            if let Some(&q) = sig[i].last() {
                if q.lvl.is_none() { pos = Some(enter(q, i, c[i])); pend = None; } else { pend = Some((i + 3, &sig[i][..])); }
            }
        }
    }
    if let Some(p) = pos { out.push(done(&p, to, c[to], "open", true)); }
    out
}

/// Test helper (R4 #934): random bars with large gaps, and the check that a trade whose target the open has passed leaves
/// there, including on days that also trade the stop (at least one such day must occur).
#[cfg(test)]
pub(crate) mod passed {
    use crate::{connors::Trade, Row};
    pub fn rows(n: usize) -> Vec<Row> {
        let (mut s, mut c) = (7u64, 100.0f64);
        let mut rnd = move || { s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (s >> 33) as f64 / (1u64 << 31) as f64 - 0.5 };
        (0..n).map(|i| {
            let o = c * (1. + 0.14 * rnd());
            // mostly quiet bars (a trade lives past its entry day) with some large moves against the gap
            let big = rnd() > 0.2;
            c = o * (1. + if big { 0.24 } else { 0.004 } * rnd() + 0.006 * (i as f64 / 90.).sin());
            let (h, l) = (o.max(c) * (1.002 + 0.002 * rnd()), o.min(c) * (0.998 + 0.002 * rnd()));
            Row { ticker: "T".into(), date: format!("{:05}", i), open: o, high: h, low: l, close: c, volume: None }
        }).collect()
    }
    /// `levels(trade)` = (target, stop)
    pub fn check(r: &[Row], t: &[Trade], levels: impl Fn(&Trade) -> (f64, f64)) {
        let mut both = 0;
        for z in t.iter().filter(|z| !z.open) {
            let (tg, st) = levels(z);
            let Some(k) = (z.legs[0].i + 1..=z.exit_i).find(|&k| z.dir * (r[k].open - tg) >= 0.) else { continue };
            assert_eq!((z.exit_i, z.exit_px), (k, r[k].open), "entry bar {}", z.legs[0].i);
            let adverse = if z.dir > 0. { r[k].low } else { r[k].high };
            if (adverse - st) * z.dir <= 0. { both += 1; }
        }
        assert!(both > 0, "no day with the open beyond the target and the stop traded ({} trades)", t.len());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(b: &[(f64, f64, f64, f64)]) -> Vec<Row> {
        b.iter().enumerate().map(|(i, &(o, h, l, c))| Row { ticker: "T".into(), date: format!("2001-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: o, high: h, low: l, close: c, volume: None }).collect()
    }
    #[test]
    fn patterns_signal_on_their_own_bar_and_targets_scale_out() {
        let r = passed::rows(1500);
        let x = Ctx::new(&r, &r, &[]);
        for id in PATTERNS {
            let t = run(id, &x, 0, r.len() - 1, &Params::new()).unwrap();
            for z in &t { assert_eq!(z.signal_i, z.exit_i, "{id}"); }
        }
        // matching lows: three bars at 99, a close above them (bar 3), long at its high + tick, half at each target
        let mut b = vec![(100., 101., 99., 100.); 3];
        b.extend([(100., 102., 100., 101.5), (101.5, 104.2, 101., 104.), (104., 106.5, 103., 106.)]);
        let r = rows(&b);
        let x = Ctx::new(&r, &r, &[]);
        let t = run("sdtcp_matching", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!((t[0].legs[0].i, t[0].exit_i, t[0].exits.len()), (4, 5, 2));
    }
    #[test]
    fn wr7od_is_refused_where_the_day_order_decides() {
        let d = catalogue().into_iter().find(|d| d.id == "sdtcp_wr7od").unwrap();
        for t in ["QQQ", "NDX", "NIFTY 50"] { assert_eq!(crate::instrument_policy::check(&d, t, false).unwrap().status, "not_testable", "{t}"); }
        assert!(crate::instrument_policy::check(&d, "SPY", false).is_none());
    }
    #[test]
    fn a_target_passed_at_the_open_fills_before_the_stop() {
        // 25 quiet bars, a break of the 4-week high (long at 101), then a day that opens at 110 and falls to 90
        let mut b = vec![(100., 101., 99., 100.); 25];
        b.extend([(100., 102., 99.5, 101.5), (110., 111., 90., 91.)]);
        let r = rows(&b);
        let x = Ctx::new(&r, &r, &[]);
        let t = run("sdtcp_donchian", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (25, 101., 26, 110.));
    }
    #[test]
    fn nr7id_breakout_stop_and_time_exit() {
        let mut b = vec![(100., 101., 99., 100.); 6];
        b.extend([(100., 101.5, 98.5, 100.), (100., 100.6, 99.6, 100.2), (100.3, 101., 100., 100.8), (100.8, 101.2, 100.4, 101.), (101., 101.5, 100.8, 101.3)]);
        let r = rows(&b);
        let x = Ctx::new(&r, &r, &[]);
        let t = run("sdtcp_nr7id", &x, 0, r.len() - 1, &Params::new()).unwrap();
        // bar 7 is NR7 and inside bar 6; bar 8 trades 100.7 = 100.6 + 0.10: long at 100.7, out at bar 10's close (3rd day)
        assert_eq!(t.iter().map(|z| (z.dir, z.legs[0].i, z.legs[0].px, z.exit_i, z.exit_px)).collect::<Vec<_>>(), vec![(1., 8, 100.69999999999999, 10, 101.3)]);
    }
}

// Instrument admission: Suri Duddella (Trade Chart Patterns Like The Pros) 2026-11-01 (titles lane K8).
// Admission only for the module REVIEWED lists (authors/titles-1030/K8w/k8_ref.py (header)).
// Runs on actual indices, ETFs and stocks, US and India (index_etf_or_stock, nifty50 basket, declared application).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "sdtcp" && crate::books::sdtcp::reviewed(def.id),
    label: "Pattern setups shown on e-mini tick charts and US stock charts with no results; daily ETFs, US/India indices and stocks are a declared application.",
    basis: "Suri Duddella, Trade Chart Patterns Like The Pros (2007) p.27-34, 123-126 (independent check authors/titles-1030/K8w/k8_ref.py); p.28-29, 33-37, 39-45, 55-57 (authors/conv-1123/codes-sdtcp/ref1.py)",
};
