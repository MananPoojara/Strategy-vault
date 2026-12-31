//! Andrew Aziz, "How to Day Trade for a Living" (research share copy D012838), Strategy 9 "Opening Range Breakouts", pp.173-178 (summary p.177-178): the 5-minute opening range, break of it after its close, stop a close beyond VWAP, exit on a new 5-minute low (high), no overnight holding (rule 3, p.227).
//! "The opening range must be significantly smaller than the stock's Average True Range (ATR). ... After the close of the first five minutes of trading ... if I see the stock is breaking the opening range, I enter the trade according to the direction of the breakout: long for an upward breakout and short for a downward move. My stop loss is a close below VWAP for the long positions and a break above VWAP for the short positions. ... If there was no obvious technical level for the exit and profit target, I exit when a stock shows signs of weakness (if I am long) or strength (if I am short). For example, if the price makes a new 5-minute low ... If I am short and the stock makes a new 5-minute high" (p.178).
//! Book id `adtfl`. Lane K5 (16 Dec 2026): 5-minute NIFTY 50 / NIFTYBANK futures bars (helper books::k4x), a labelled R4 #340 / #476 adaptation of a US single-stock rule. Independent reference authors/conv-1214/k5/adtfl/adtfl_ref.py.
use super::k4x::fut_bars;
use super::k4x::Fb;
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::Bar1;

pub const BOOK: &str = "adtfl";
pub const ID: &str = "adtfl_orb5";
pub const REV: &str = "adtfl_reversal5";
pub const VWAP: &str = "adtfl_vwap5";
pub const R2G: &str = "adtfl_red_green5";

const COMMON: &str = "[Declared adaptation, R4 #1299, #340 and #476 (a US 'Stocks in Play' rule run on the NIFTY 50 and NIFTYBANK futures 5-minute bars); unverified; EMAs, RSI and the previous close are read from the unadjusted FUT1 series across contract rolls, labelled; flat at the close, no overnight; one position at a time] VWAP is the session's running sum of typical price (high + low + close)/3 times volume over volume on the 5-minute bars. When one 5-minute bar reaches both the target and a stop level the 1-minute bars decide which came first (same minute: the stop). The book shows worked single-stock trades only, no statistics, so no result is reproduced.";
const REV_NOTE: &str = "Strategies 3 and 4, reversal trading (p.133, p.143). Printed: at least five 5-minute candles one way, RSI below 10 (above 90), an indecision candle or a strong opposite candle, at an intraday support level; buy the new 5-minute high, stop the low of the previous red candle or of the day, target VWAP or the 9 / 20 EMA, whichever is closer, or out on a new 5-minute low. Mirror for the short. Our readings: (1) RSI is Wilder's over 14 bars, below the level on the confirming candle or on the last candle of the run; (2) five or more red candles (close below open) end just before the confirming candle; indecision = body at most 1/3 of the range; strong opposite = a candle the other way with a body at least 2/3 of its range; (3) support level = the day's low: the confirming candle or the one before it holds it; (4) stop = the day's low at entry (the new 5-minute low exit is always at or above it, so it never fills on its own); entry is the first later bar that trades above the high of the bar before it, cancelled when the day's low breaks before the entry level trades (read on the 1-minute bars of the entry bar); when the entry level trades first and the day's low breaks later in that bar (or in the same minute), the trade is filled and stopped there; target = the nearest of VWAP, 9 EMA and 20 EMA (values of the bar before) above the entry price; the target and the new 5-minute low are watched from the bar after the entry bar. It trades very rarely: 9 times on NIFTY 50 and 6 on NIFTYBANK over the held futures history; the 10 / 90 levels are not loosened (R4 #1299).";
const VWAP_NOTE: &str = "Strategy 6, VWAP trading (p.159). Printed: a confirmed VWAP support (long) or break (short), entry near VWAP, stop a 5-minute close across VWAP, half off near the target and stop to break-even. Our readings: (1) confirmation = a bar that touches VWAP and closes back on its side after the previous close was on that side; (2) the first such bar of the session after the first 15 minutes, one trade a day, entry at its close; (3) target = the day's extreme so far (no trade when the confirming bar closes at it); (4) half leaves at the target, the rest on a break-even stop, on a 5-minute close across VWAP or at the close.";
const R2G_NOTE: &str = "Strategy 8, red-to-green (and green-to-red) trading (p.170-172). Printed: a stock moving toward the previous day's close on high volume, the previous close as target, sell all there, VWAP, a moving average or a support level as stop. Our readings: (1) trigger = a 5-minute close across VWAP toward the previous close with the previous close still ahead, entry at that close; (2) high volume = above the mean volume of the 20 bars before; (3) stop = a 5-minute close back across VWAP. The book's later move of the stop to break-even is not coded.";

const NOTE: &str = "[Declared adaptation, R4 #340 and #476 (a US 'Stocks in Play' rule run on the NIFTY 50 and NIFTYBANK futures 5-minute bars); unverified; EMAs, ATR, prior highs and daily closes are read from the unadjusted FUT1 series across contract rolls, labelled] Opening range = the first 5-minute bar of the session. Filter: its high-low range is below param atr (1.0) times the daily ATR. After its close the first later 5-minute bar that trades one tick (0.05, param tick) above its high enters long, or one tick below its low enters short, filled at that level or at the open when the bar opens through it. Stop: a 5-minute close below the session VWAP (long) or above it (short). Exit: a new 5-minute low (long) or high (short), that is a bar trading through the low or high of the bar before it, filled at that level or at the open when it opens through it, else the close of the session's last bar. 4 unstated choices (R4 #339), each a labelled reading: (1) 'significantly smaller than the ATR' is the opening-range size below the daily ATR(14), the plain mean of the true ranges of the 14 sessions before the day (true range with the prior session close, from the futures bars); (2) the stop wording differs on p.174 and p.178 (a close beyond VWAP, a break beyond VWAP): both sides use a 5-minute close, and VWAP is the session's running sum of typical price (high + low + close)/3 times volume over volume on the 5-minute bars; (3) the profit target 'the next important technical level' (p.178 step 5: important intraday daily levels identified pre-market, moving averages on a daily chart with no length given, and/or the previous day's close) is not coded, none of the three, only the book's own fallback exit of step 6, the new 5-minute extreme; (4) one trade a day, the first break, one tick beyond the range; a bar that breaks both sides is skipped, and the exit and stop are watched from the bar after the entry bar (the new-extreme test first, then the VWAP close test). The 15- and 30-minute variants (p.178) are not coded. The book shows worked single-stock trades only (ELF 9 Mar 2017, PG 15 Feb 2017, TSN), no statistics, so no result is reproduced.";

pub fn catalogue() -> Vec<StrategyDef> {
    let card = |id, name, rules, note: &'static str| StrategyDef { id, name, group: "How to Day Trade for a Living", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK, rules, notes: note, claim: None };
    let note = |n: &str| -> &'static str { Box::leak(format!("{COMMON} {n}").into_boxed_str()) };
    static NOTES: std::sync::OnceLock<[&str; 3]> = std::sync::OnceLock::new();
    let n = NOTES.get_or_init(|| [note(REV_NOTE), note(VWAP_NOTE), note(R2G_NOTE)]);
    vec![StrategyDef { id: ID, name: "Aziz 5-minute opening range breakout: break of the first 5-minute bar on a small-range day, stop a close beyond VWAP, out on a new 5-minute extreme (5-minute NIFTY / BANKNIFTY futures)", group: "How to Day Trade for a Living", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &["F|\"The opening range must be significantly smaller than the stock's Average True Range (ATR)\" (p.177-178)",
            "E|\"After the close of the first five minutes of trading ... if I see the stock is breaking the opening range, I enter the trade according to the direction of the breakout: long for an upward breakout and short for a downward move\" (p.178)",
            "X|\"My stop loss is a close below VWAP for the long positions and a break above VWAP for the short positions\"; \"if the price makes a new 5-minute low ... If I am short and the stock makes a new 5-minute high\" (p.178); no overnight holding (p.227)"],
        notes: NOTE, claim: None },
        card(REV, "Aziz reversal: five candles one way, RSI below 10 (above 90) at the day's extreme, entry on the new 5-minute high (low), out at VWAP or the 9 / 20 EMA (5-minute NIFTY / BANKNIFTY futures)",
            &["F|\"At least five candlesticks on a 5-minute chart moving upward or downward\"; \"An RSI above 90 or below 10\" (p.133)",
              "E|\"When I see the stock make a new 1-minute or 5-minute high, I buy the stock\" (p.143)",
              "X|\"My stop loss is the low of the previous red candlestick or the low of the day\"; VWAP or the 9 / 20 EMA \"whichever is closer\", or \"a new 5-minute low\" (p.143)"], n[0]),
        card(VWAP, "Aziz VWAP trade: first confirmed VWAP support (break) of the day, half off at the day's high (low), stop a 5-minute close across VWAP (5-minute NIFTY / BANKNIFTY futures)",
            &["E|\"I wait until a confirmation of the VWAP break (for short selling) or VWAP support (for going long)\" (p.159)",
              "X|\"My stop will be a break and a close 5-minute close below VWAP\"; \"I usually sell half-positions near the profit target ... and move my stop up to my entry point or break-even\" (p.159)"], n[1]),
        card(R2G, "Aziz red-to-green: VWAP cross on high volume toward the previous close, sell all at the previous close (5-minute NIFTY / BANKNIFTY futures)",
            &["E|\"If a stock moves toward the previous day close with high volume, I consider going long with the profit target of the previous day close\" (p.171)",
              "X|\"If I buy near VWAP, my stop loss will be the break of VWAP\"; \"I usually sell all at the profit target\" (p.171-172)"], n[2])]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let t = match id { ID => (ID, "Aziz 5-minute ORB"), REV => (REV, "Aziz reversal"), VWAP => (VWAP, "Aziz VWAP trade"), R2G => (R2G, "Aziz red-to-green"), _ => return None };
    Some((t.0, t.1, "5-minute NIFTY / BANKNIFTY futures"))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        ID => Some(vec![p("atr", "Opening range must be below this multiple of the daily ATR(14)", 1.0, 0.1, 2., 0.1), p("tick", "Tick beyond the opening range (NIFTY futures 0.05)", 0.05, 0.01, 1., 0.01)]),
        REV => Some(vec![p("rsi", "RSI(14) below this for a long, above 100 minus this for a short", 10., 5., 30., 1.), p("run", "Candles one way before the confirming candle", 5., 3., 10., 1.)]),
        VWAP => Some(vec![p("wait", "Minutes after the open before a confirming bar counts", 15., 0., 120., 5.)]),
        R2G => Some(vec![p("vol", "Bars in the volume average", 20., 5., 60., 1.)]),
        _ => None,
    }
}

/// The five-minute bars `s..=e` of each session.
fn sessions(fb: &Fb) -> Vec<(usize, usize)> {
    let (n, mut s, mut out) = (fb.c.len(), 0, vec![]);
    while s < n { let mut e = s; while e + 1 < n && fb.day[e + 1] == fb.day[s] { e += 1; } out.push((s, e)); s = e + 1; }
    out
}
/// Running VWAP, restarted at each session.
fn vwap(fb: &Fb, ss: &[(usize, usize)]) -> Vec<f64> {
    let mut out = vec![f64::NAN; fb.c.len()];
    for &(a, e) in ss {
        let (mut pv, mut vv) = (0.0, 0.0);
        for k in a..=e { pv += (fb.h[k] + fb.l[k] + fb.c[k]) / 3.0 * fb.v[k]; vv += fb.v[k]; if vv > 0.0 { out[k] = pv / vv; } }
    }
    out
}
/// Do the minutes reach the target `t` before they trade beyond the stop `s`? Same minute: the stop.
fn target_first(m: &[Bar1], d: f64, t: f64, s: f64) -> bool {
    for z in m {
        let (fav, adv) = if d > 0.0 { (z.h, z.l) } else { (z.l, z.h) };
        if d * (s - adv) > 0.0 { return false; }
        if d * (fav - t) >= 0.0 { return true; }
    }
    false
}

/// The entry bar's minutes: the entry trades above (`d` > 0) `level`, `stop` is the day's extreme. None = no trade (the stop broke
/// first, or the level never traded); Some(None) = filled and held; Some(Some(px)) = filled and stopped in the same bar (same minute: stopped).
fn entry_bar(m: &[Bar1], d: f64, level: f64, stop: f64) -> Option<Option<f64>> {
    let mut filled = false;
    for z in m {
        let (fav, adv) = if d > 0.0 { (z.h, z.l) } else { (z.l, z.h) };
        if !filled {
            if d * (stop - z.o) > 0.0 { return None; }
            if d * (fav - level) > 0.0 { filled = true; } else if d * (stop - adv) > 0.0 { return None; }
        }
        if filled && d * (stop - adv) > 0.0 { return Some(Some(if d * (stop - z.o) > 0.0 { z.o } else { stop })); }
    }
    filled.then_some(None)
}

/// R4 #1299 adtfl_reversal5.
fn reversal(fb: &Fb, level: f64, len: usize) -> Vec<Trade> {
    let ss = sessions(fb);
    let vw = vwap(fb, &ss);
    let (rsi, e9, e20) = (super::as51ts::rsi(&fb.c, 14), super::as51ts::ema(&fb.c, 9), super::as51ts::ema(&fb.c, 20));
    let mut out = vec![];
    for &(a, e) in &ss {
        let mut k = a + len;
        'bar: while k < e {
            for d in [1.0, -1.0] {
                // d > 0: a long after red candles at the day's low
                let fav = |i: usize| if d > 0.0 { fb.h[i] } else { fb.l[i] };
                let adv = |i: usize| if d > 0.0 { fb.l[i] } else { fb.h[i] };
                let beyond_adv = |x: f64, y: f64| d * (y - x) > 0.0;
                if !(k - len..k).all(|i| d * (fb.o[i] - fb.c[i]) > 0.0) { continue; }
                let (body, range) = ((fb.c[k] - fb.o[k]).abs(), fb.h[k] - fb.l[k]);
                if !(body <= range / 3.0 || (d * (fb.c[k] - fb.o[k]) > 0.0 && body >= range * 2.0 / 3.0)) { continue; }
                let extreme = |r: f64| if d > 0.0 { r < level } else { r > 100.0 - level };
                if !(extreme(rsi[k - 1]) || extreme(rsi[k])) { continue; }
                let stop = (a..=k).map(adv).fold(adv(a), |x, y| if beyond_adv(y, x) { y } else { x });
                if adv(k) != stop && adv(k - 1) != stop { continue; }
                // the first bar that trades beyond the bar before it; the day's extreme broken first cancels
                let Some(j) = (k + 1..=e).find(|&i| d * (fav(i) - fav(i - 1)) > 0.0 || beyond_adv(adv(i), stop)) else { continue };
                let Some(stopped) = entry_bar(&fb.m[j], d, fav(j - 1), stop) else { continue };
                let fill = if d * (fb.o[j] - fav(j - 1)) > 0.0 { fb.o[j] } else { fav(j - 1) };
                let (mut xp, mut why, mut xk, mut xc) = (fb.c[e], "end of day", e, true);
                if let Some(px) = stopped { (xp, why, xk, xc) = (px, "stop at the day's extreme", j, false); }
                for i in (j + 1..=e).take_while(|_| stopped.is_none()) {
                    // levels of the bar before, so the orders rest in the market
                    let target = [vw[i - 1], e9[i - 1], e20[i - 1]].into_iter().filter(|&t| d * (t - fill) > 0.0).map(|t| d * t).fold(f64::INFINITY, f64::min) * d;
                    let low = adv(i - 1);
                    let out_stop = beyond_adv(adv(i), low);
                    let hit = target.is_finite() && d * (fav(i) - target) >= 0.0;
                    if hit && (d * (fb.o[i] - target) >= 0.0 || !out_stop || target_first(&fb.m[i], d, target, low)) {
                        xp = if d * (fb.o[i] - target) > 0.0 { fb.o[i] } else { target };
                        why = "target (VWAP or EMA)";
                        (xk, xc) = (i, false);
                        break;
                    }
                    if out_stop {
                        xp = if beyond_adv(fb.o[i], low) { fb.o[i] } else { low };
                        why = if d > 0.0 { "new 5-minute low" } else { "new 5-minute high" };
                        (xk, xc) = (i, false);
                        break;
                    }
                }
                out.push(fb.emit(crate::intraday::day_trade(d, fb.day[j], fill, fb.day[j], xp, why, "close", false), j, false, xk, xc));
                k = xk + 1;
                continue 'bar;
            }
            k += 1;
        }
    }
    out
}

/// R4 #1299 adtfl_vwap5.
fn vwap_trade(fb: &Fb, wait: usize) -> Vec<Trade> {
    let ss = sessions(fb);
    let vw = vwap(fb, &ss);
    let mut out = vec![];
    for &(a, e) in &ss {
        let found = (a + (wait / 5).max(1)..e).find_map(|k| [1.0, -1.0].into_iter().find(|&d| {
            let touch = if d > 0.0 { fb.l[k] <= vw[k] } else { fb.h[k] >= vw[k] };
            touch && d * (fb.c[k] - vw[k]) > 0.0 && d * (fb.c[k - 1] - vw[k - 1]) > 0.0
        }).map(|d| (k, d)));
        let Some((j, d)) = found else { continue };
        let fill = fb.c[j];
        let target = (a..=j).map(|i| d * if d > 0.0 { fb.h[i] } else { fb.l[i] }).fold(f64::MIN, f64::max) * d;
        if !(d * (target - fill) > 0.0) { continue; }
        let mut half: Option<f64> = None;
        let (mut xp, mut why, mut xk, mut xc) = (fb.c[e], "end of day", e, true);
        for i in j + 1..=e {
            let fav = if d > 0.0 { fb.h[i] } else { fb.l[i] };
            let mut be_from = 0;
            if half.is_none() && d * (fav - target) >= 0.0 {
                half = Some(if d * (fb.o[i] - target) > 0.0 { fb.o[i] } else { target });
                // break-even watched from the minute after the target fill
                be_from = fb.m[i].iter().position(|z| d * (if d > 0.0 { z.h } else { z.l } - target) >= 0.0).map_or(fb.m[i].len(), |p| p + 1);
            }
            if half.is_some() {
                let back = fb.m[i][be_from..].iter().find(|z| d * (fill - if d > 0.0 { z.l } else { z.h }) >= 0.0);
                if let Some(z) = back {
                    xp = if d * (fill - z.o) > 0.0 { z.o } else { fill };
                    why = "break-even stop";
                    (xk, xc) = (i, false);
                    break;
                }
            }
            if d * (vw[i] - fb.c[i]) > 0.0 { xp = fb.c[i]; why = "close across VWAP"; (xk, xc) = (i, true); break; }
        }
        let mut t = crate::intraday::day_trade(d, fb.day[j], fill, fb.day[j], xp, why, "close", false);
        if let Some(h) = half {
            t.exits = vec![(fb.day[j], h, 0.5), (fb.day[j], xp, 0.5)];
            t.exit_px = 0.5 * h + 0.5 * xp;
        }
        out.push(fb.emit(t, j, true, xk, xc));
    }
    out
}

/// R4 #1299 adtfl_red_green5.
fn red_green(fb: &Fb, len: usize) -> Vec<Trade> {
    let ss = sessions(fb);
    let vw = vwap(fb, &ss);
    let mut out = vec![];
    for (n, &(a, e)) in ss.iter().enumerate().skip(1) {
        // the previous close only from the session of the day before
        let prev = ss[n - 1].1;
        if fb.day[prev] + 1 != fb.day[a] { continue; }
        let pc = fb.c[prev];
        let mut k = a + 1;
        while k < e {
            let side = [1.0, -1.0].into_iter().find(|&d| d * (fb.c[k] - vw[k]) > 0.0 && d * (fb.c[k - 1] - vw[k - 1]) <= 0.0 && d * (pc - fb.c[k]) > 0.0);
            let high_volume = k >= len && fb.v[k] > fb.v[k - len..k].iter().sum::<f64>() / len as f64;
            let Some(d) = side.filter(|_| high_volume) else { k += 1; continue };
            let fill = fb.c[k];
            let (mut xp, mut why, mut xk, mut xc) = (fb.c[e], "end of day", e, true);
            for i in k + 1..=e {
                if d * (if d > 0.0 { fb.h[i] } else { fb.l[i] } - pc) >= 0.0 {
                    xp = if d * (fb.o[i] - pc) > 0.0 { fb.o[i] } else { pc };
                    why = "previous close";
                    (xk, xc) = (i, false);
                    break;
                }
                if d * (vw[i] - fb.c[i]) > 0.0 { xp = fb.c[i]; why = "close across VWAP"; (xk, xc) = (i, true); break; }
            }
            out.push(fb.emit(crate::intraday::day_trade(d, fb.day[k], fill, fb.day[k], xp, why, "close", false), k, true, xk, xc));
            k = xk + 1;
        }
    }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let defs = params(id)?;
    if to >= x.c.len() || from > to { return None; }
    let g = |k: &str| *p.get(k).unwrap_or(&defs.iter().find(|d| d.key == k).unwrap().def);
    if id != ID {
        let Some(fb) = fut_bars(x, from, to, 5) else { return Some(vec![]) };
        return Some(match id { REV => reversal(&fb, g("rsi"), g("run") as usize), VWAP => vwap_trade(&fb, g("wait") as usize), _ => red_green(&fb, g("vol") as usize) });
    }
    let (atrf, tick) = (g("atr"), g("tick"));
    let Some(fb) = fut_bars(x, from, to, 5) else { return Some(vec![]) };
    let n = fb.c.len();
    let mut ss: Vec<(usize, usize)> = vec![];
    let mut s = 0;
    while s < n { let mut e = s; while e + 1 < n && fb.day[e + 1] == fb.day[s] { e += 1; } ss.push((s, e)); s = e + 1; }
    let hi: Vec<f64> = ss.iter().map(|&(a, e)| fb.h[a..=e].iter().cloned().fold(f64::MIN, f64::max)).collect();
    let lo: Vec<f64> = ss.iter().map(|&(a, e)| fb.l[a..=e].iter().cloned().fold(f64::MAX, f64::min)).collect();
    let cl: Vec<f64> = ss.iter().map(|&(_, e)| fb.c[e]).collect();
    let tr = |i: usize| (hi[i] - lo[i]).max((hi[i] - cl[i - 1]).abs()).max((lo[i] - cl[i - 1]).abs());
    let mut out = vec![];
    for (i, &(a, e)) in ss.iter().enumerate() {
        if i < 15 || e < a + 2 { continue; }
        let atr = (i - 14..i).map(tr).sum::<f64>() / 14.0;
        let (orh, orl) = (fb.h[a], fb.l[a]);
        if !(orh - orl < atrf * atr) { continue; }
        let (up, dn) = (orh + tick, orl - tick);
        let Some(j) = (a + 1..=e).find(|&k| fb.h[k] >= up || fb.l[k] <= dn) else { continue };
        if fb.h[j] >= up && fb.l[j] <= dn { continue; }
        let dir = if fb.h[j] >= up { 1.0 } else { -1.0 };
        let fill = if dir > 0.0 { fb.o[j].max(up) } else { fb.o[j].min(dn) };
        // running VWAP over the session's 5-minute bars
        let (mut pv, mut vv) = (0.0, 0.0);
        let mut vw = vec![0.0; e - a + 1];
        for k in a..=e { pv += (fb.h[k] + fb.l[k] + fb.c[k]) / 3.0 * fb.v[k]; vv += fb.v[k]; vw[k - a] = if vv > 0.0 { pv / vv } else { f64::NAN }; }
        let (mut xp, mut why, mut xk, mut xc) = (fb.c[e], "end of day", e, true);
        for k in j + 1..=e {
            if dir > 0.0 {
                if fb.l[k] < fb.l[k - 1] { xp = fb.o[k].min(fb.l[k - 1]); why = "new 5-minute low"; (xk, xc) = (k, false); break; }
                if fb.c[k] < vw[k - a] { xp = fb.c[k]; why = "close below VWAP"; (xk, xc) = (k, true); break; }
            } else {
                if fb.h[k] > fb.h[k - 1] { xp = fb.o[k].max(fb.h[k - 1]); why = "new 5-minute high"; (xk, xc) = (k, false); break; }
                if fb.c[k] > vw[k - a] { xp = fb.c[k]; why = "close above VWAP"; (xk, xc) = (k, true); break; }
            }
        }
        out.push(fb.emit(crate::intraday::day_trade(dir, fb.day[a], fill, fb.day[a], xp, why, "close", false), j, false, xk, xc));
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn params_defaults() {
        let d: Vec<f64> = params(ID).unwrap().iter().map(|p| p.def).collect();
        assert_eq!(d, vec![1.0, 0.05]);
        assert!(params("x").is_none());
    }
    #[test]
    fn entry_bar_order() {
        let m = |o, h, l| Bar1 { m: 600, o, h, l, c: o };
        let (up, low) = (m(100., 102., 100.), m(100., 100.5, 97.));
        assert_eq!(entry_bar(&[up, low], 1., 101., 98.), Some(Some(98.)), "level first, then the low breaks");
        assert_eq!(entry_bar(&[low, up], 1., 101., 98.), None, "the low breaks first");
        assert_eq!(entry_bar(&[m(100., 102., 97.)], 1., 101., 98.), Some(Some(98.)), "same minute");
        assert_eq!(entry_bar(&[up], 1., 101., 98.), Some(None));
        assert_eq!(entry_bar(&[m(100., 100., 98.)], -1., 99., 101.), Some(None));
    }
    #[test]
    fn minutes_decide_target_or_stop() {
        let m = |h, l| Bar1 { m: 600, o: 100., h, l, c: 100. };
        assert!(target_first(&[m(103., 100.), m(100., 95.)], 1., 102., 98.));
        assert!(!target_first(&[m(100., 97.), m(103., 100.)], 1., 102., 98.));
        assert!(!target_first(&[m(103., 97.)], 1., 102., 98.), "same minute: the stop");
        assert!(target_first(&[m(100., 97.)], -1., 98., 102.));
    }
}
