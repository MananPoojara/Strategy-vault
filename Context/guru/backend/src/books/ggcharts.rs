//! Ashwani Gujral, "How to Make Money Trading with Charts" (Vision Books, 2nd ed.; book id `ggcharts`; PDF pages of the text layer).
//! Reading: claude-continuation-20261020/authors/gujral (agents/ggcharts) and authors/lanec/admission3/lanec3_ref.py. Admitted: the 23-30 EMA band
//! (Ch.9 p.220, a method the book credits to George Kleinman) and the MACD histogram turn for trading markets (Ch.10 summary, p.260).
//! Not added (duplicates already live): close vs the 20/50-day EMA = apsmts_pen (p.n, p.kind=2), 20/50 EMA cross = fgtofd_ema20_50,
//! MACD 12/26/9 signal cross = hbiab_macd_example. Railway-Line Theory: coded with four declared readings (R4 #1263). Pullbacks, patterns: judgement. Book: Indian stocks.
use crate::books::lc3::{ema, sma, Pos};
use crate::connors::{rsi, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const REVIEWED: &[&str] = &["ggcharts_railway", "ggcharts_rsi4060", "ggcharts_band", "ggcharts_mhist"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings] EMA = exponential average of closes, smoothing 2/(n+1), started from the simple average of the first n closes. Signals on the daily close, filled at that close (the book gives no order type). The book gives the two opposite signals only, so a position is held until the opposite signal reverses it (always in after the first signal). No costs.";

fn d(id: &'static str, name: &'static str, group: &'static str, rules: &'static [&'static str], notes: &'static str) -> StrategyDef {
    StrategyDef { id, name, group, session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "ggcharts", rules, notes, claim: None }
}

pub fn catalogue() -> Vec<StrategyDef> {
    vec![
        d("ggcharts_railway", "Railway-Line theory: parallel 20 and 50 day averages, big candle off the average", "Ch.13 Railway-Line Theory (pp.317-332)",
          &["E|\"We use the 20-day moving average and 50-day moving average lines\"; both slope the same way, \"almost parallel to each other\" (p.318); enter on a pull-back to the line when a bigger candle breaks \"the highs (lows) of the previous few days\" (p.318)",
            "X|\"the initial stop should be placed right below the support\"; at the previous high \"you may book out half your position\"; trail the rest below the 8DMA line (p.327)",
            "F|Shorts are the mirror image"],
          "[Declared readings, not from the book] 4 unstated choices: (1) parallel = both averages moved the same way over the last 5 days and neither moved more than twice as far as the other; (2) support = a low within 1% of the 20-day average in the signal day or the days before it, no close beyond the 50-day average, and a close back on the trend side of the 20-day; (3) 'previous few days' = 3: the signal candle's body is bigger than each of theirs and it closes beyond their highs (lows); (4) entry at the next open. The previous high is the highest high since the averages crossed; if the entry is already beyond it no half is sold. The rest leaves at the next open after a close beyond the 8-day average, once price has made a new high (low). Averages are simple. The book picks trending stocks of trending sectors and a rising Nifty (p.313): neither selection is applied. No costs."),
        d("ggcharts_rsi4060", "RSI 40/60 in the trend: buy when RSI climbs back above 40 in an up trend (short 60)", "Ch.10 Oscillators · RSI summary (pp.260-261)",
          &["E|\"In a trending market take signals only in the direction of the trend\": \"Go long, in an up trend, when RSI falls below 40 and rises back above it.\" (p.260)",
            "E|\"In a down trend, go short, when RSI rises above 60 and falls back below it.\" (p.261)",
            "X|\"exit using a trend indicator like EMA\" (p.260)"],
          "[Declared readings, not from the book] 4 unstated choices: (1) RSI of 7 days (\"advisable\", p.252; 14 is the setting's other use); (2) up trend = the 20-day EMA above the 50-day EMA, the pair the book reads on p.252 (down trend mirrored); (3) exit when that pair crosses back; (4) entry and exit at the next open. No stop is given with this rule. RSI is Wilder's. No costs."),
        d("ggcharts_band", "23-30 EMA band: close beyond the band, then a higher (lower) close the next day", "Ch.9 Moving Averages · Use of EMA Band (p.220)",
          &["E|\"On a daily chart of a stock, the 23-30 EMA are plotted and a buy (sell) signal is generated only when the price closes above (below) this band and closes the next day higher (lower) than the previous day.\" (p.220)",
            "X|Opposite signal (stop and reverse) - the book states only the two signals",
            "F|Read: 'above the band' = close above both the 23- and the 30-day EMA; the confirming close is the very next day; the signal is taken at that day's close"],
          NOTE),
        d("ggcharts_mhist", "MACD histogram turn: up from below zero (long), down from above zero (short)", "Ch.10 Oscillators · MACD summary (p.260)",
          &["E|\"If you use MACD in a trading market: Go long when the MACD Histogram turns up from below zero. Exit when there is a signal to go short.\" (p.260)",
            "X|\"Go short when MACD Histogram turns down above zero. Exit the position when there is a signal to go long.\" (p.260)",
            "F|MACD = 12-day EMA - 26-day EMA; signal = 9-day EMA of MACD (p.221); histogram = MACD - signal. Read: 'turns up from below zero' = the histogram was below zero and at or below the bar before, and today it is higher; 'turns down above zero' mirrored"],
          "The book places this rule in a 'trading market' (ADX falling, below 30, p.260); that regime call is not applied here. [Declared readings] EMA = exponential average of closes, smoothing 2/(n+1), started from the simple average of the first n values. Signals at the daily close, filled at that close. Always in after the first signal. No costs."),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let f = match id { "ggcharts_railway" => "Railway-Line theory", "ggcharts_rsi4060" => "RSI 40/60 with the trend", "ggcharts_band" => "23-30 EMA band", "ggcharts_mhist" => "MACD histogram turn", _ => return None };
    let id = REVIEWED.iter().copied().find(|r| *r == id)?;
    Some((id, "Gujral Trading with Charts", f))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| if id == "ggcharts_rsi4060" {
        vec![p("len", "RSI length in days", 7., 2., 30., 1.)]
    } else if id != "ggcharts_railway" { vec![] } else {
        vec![p("days", "Previous few days (candle size and breakout)", 3., 1., 10., 1.), p("tol", "Support: distance from the 20-day average, percent", 1., 0., 5., 0.25),
             p("look", "Parallel test: days of slope", 5., 2., 20., 1.), p("ratio", "Parallel test: largest ratio of the two slopes", 2., 1., 5., 0.25)]
    })
}

/// Ch.13 (pp.317-332). `d` = +1 long, -1 short: every price test is the long test on the mirrored side.
fn railway(x: &Ctx, from: usize, to: usize, n: usize, tol: f64, look: usize, ratio: f64) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let (a8, a20, a50) = (sma(c, 8), sma(c, 20), sma(c, 50));
    let far = |d: f64, i: usize| if d > 0. { h[i] } else { l[i] };
    let near = |d: f64, i: usize| if d > 0. { l[i] } else { h[i] };
    let beyond = |d: f64, a: f64, b: f64| d * (a - b) > 0.;
    let signal = |d: f64, t: usize| -> Option<(f64, f64)> {
        if t < 50 + look.max(n) || !beyond(d, a20[t], a50[t]) || !beyond(d, c[t], o[t]) || !beyond(d, c[t], a20[t]) { return None; }
        let (s, m) = (d * (a20[t] - a20[t - look]), d * (a50[t] - a50[t - look]));
        if !(s > 0. && m > 0. && s <= ratio * m && m <= ratio * s) { return None; }
        // stored prices carry float noise: two equal bodies must not count as "bigger" (SBIN 19 Jun 2024)
        if !(t - n..t).all(|k| (c[t] - o[t]).abs() - (c[k] - o[k]).abs() > 1e-6 * c[t].abs() && beyond(d, c[t], far(d, k))) { return None; }
        if !(t - n..=t).any(|k| d * (near(d, k) - a20[k] * (1. + d * tol)) <= 0.) || (t - n..=t).any(|k| beyond(-d, c[k], a50[k])) { return None; }
        let stop = (t - n..=t).map(|k| near(d, k)).fold(near(d, t), |a, b| if beyond(d, a, b) { b } else { a });
        let mut k = t - 1; // the previous high: since the averages crossed
        let mut top = far(d, k);
        while k > 49 && beyond(d, a20[k - 1], a50[k - 1]) { k -= 1; if beyond(d, far(d, k), top) { top = far(d, k); } }
        Some((stop, top))
    };
    let mut out: Vec<Trade> = Vec::new();
    // (side, entry bar, entry, stop, previous high, half sale, new high made, signal bar extreme)
    let mut pos: Option<(f64, usize, f64, f64, f64, Option<(usize, f64)>, bool, f64)> = None;
    let mut pend: Option<(f64, f64, f64, f64)> = None; // next-open entry: side, stop, previous high, signal extreme
    let mut leave = false;
    let close = |out: &mut Vec<Trade>, p: (f64, usize, f64, f64, f64, Option<(usize, f64)>, bool, f64), i: usize, px: f64, why: &str, open: bool| {
        let exits = p.5.map_or_else(Vec::new, |(k, v)| vec![(k, v, 0.5), (i, px, 0.5)]);
        let px = p.5.map_or(px, |(_, v)| 0.5 * v + 0.5 * px);
        out.push(Trade { dir: p.0, legs: vec![Leg { i: p.1, px: p.2, w: 1. }], exit_i: i, exit_px: px, reason: why.into(), entry_kind: "open", signal_i: i, open, exits });
    };
    for i in from..=to {
        if leave { leave = false; if let Some(p) = pos.take() { close(&mut out, p, i, o[i], "8-day average", false); } }
        if let Some((d, stop, top, ext)) = pend.take() {
            if pos.is_none() && beyond(d, o[i], stop) { pos = Some((d, i, o[i], stop, top, None, false, ext)); }
        }
        if let Some(mut p) = pos {
            let d = p.0;
            if !beyond(d, near(d, i), p.3) {
                let px = if beyond(d, o[i], p.3) { p.3 } else { o[i] };
                close(&mut out, p, i, px, "stop", false);
                pos = None;
            } else {
                if p.5.is_none() && beyond(d, p.4, p.2) && !beyond(-d, far(d, i), p.4) { p.5 = Some((i, if beyond(d, o[i], p.4) { o[i] } else { p.4 })); }
                if beyond(d, far(d, i), if beyond(d, p.4, p.7) { p.4 } else { p.7 }) { p.6 = true; }
                if p.6 && beyond(-d, c[i], a8[i]) && i < to { leave = true; }
                pos = Some(p);
            }
        }
        if pos.is_none() && i < to {
            pend = [1., -1.].into_iter().find_map(|d| signal(d, i).map(|(stop, top)| (d, stop, top, far(d, i))));
        }
    }
    if let Some(p) = pos { close(&mut out, p, to, c[to], "open", true); }
    out
}

/// pp.260-261: RSI crossing back through 40 (60) with the 20/50 EMA trend; out when the trend turns; next-open fills.
fn rsi4060(x: &Ctx, from: usize, to: usize, len: usize) -> Vec<Trade> {
    let (r, f, s) = (rsi(&x.c, len), ema(&x.c, 20), ema(&x.c, 50));
    let mut pos = Pos::new();
    let (mut leave, mut pend) = (false, None);
    for i in from.max(1)..=to {
        if leave { pos.exit(i, x.o[i], "trend turned"); leave = false; }
        if let Some(d) = pend.take() { pos.enter(d, i, x.o[i], "open"); }
        if i == to || !(f[i].is_finite() && s[i].is_finite()) { continue; }
        leave = pos.side() * (f[i] - s[i]) < 0.;
        if pos.side() == 0. || leave {
            if f[i] > s[i] && r[i - 1] < 40. && r[i] > 40. { pend = Some(1.); }
            else if f[i] < s[i] && r[i - 1] > 60. && r[i] < 60. { pend = Some(-1.); }
        }
    }
    pos.done(to, x.c[to])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    if id == "ggcharts_railway" {
        let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
        return Some(railway(x, from, to, g("days", 3.).round().max(1.) as usize, g("tol", 1.) / 100., g("look", 5.).round().max(1.) as usize, g("ratio", 2.)));
    }
    if id == "ggcharts_rsi4060" { return Some(rsi4060(x, from, to, p.get("len").copied().unwrap_or(7.).round().max(2.) as usize)); }
    let c = &x.c;
    let mut pos = Pos::new();
    if id == "ggcharts_band" {
        let (a, b) = (ema(c, 23), ema(c, 30));
        for i in from.max(1)..=to {
            let j = i - 1;
            if !(a[j].is_finite() && b[j].is_finite()) { continue; }
            if c[j] > a[j].max(b[j]) && c[i] > c[j] { pos.enter(1., i, c[i], "close"); }
            else if c[j] < a[j].min(b[j]) && c[i] < c[j] { pos.enter(-1., i, c[i], "close"); }
        }
    } else {
        let (f, s) = (ema(c, 12), ema(c, 26));
        let m: Vec<f64> = (0..c.len()).map(|i| f[i] - s[i]).collect();
        let sg = ema(&m, 9);
        let hst: Vec<f64> = (0..c.len()).map(|i| m[i] - sg[i]).collect();
        for i in from.max(2)..=to {
            let (h0, h1, h2) = (hst[i], hst[i - 1], hst[i - 2]);
            if !(h0.is_finite() && h1.is_finite() && h2.is_finite()) { continue; }
            if h1 < 0. && h1 <= h2 && h0 > h1 { pos.enter(1., i, c[i], "close"); }
            else if h1 > 0. && h1 >= h2 && h0 < h1 { pos.enter(-1., i, c[i], "close"); }
        }
    }
    Some(pos.done(to, c[to]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;

    #[test]
    fn railway_buys_the_big_candle_off_the_line_and_stops_under_support() {
        // a steady rise, one dip to the 20-day average, a big green candle, then a collapse
        let mut v: Vec<(f64, f64, f64, f64)> = (0..80).map(|i| { let c = 100. + i as f64; (c - 0.5, c + 0.2, c - 0.7, c) }).collect();
        v.extend([(178., 178.2, 172., 173.), (173., 173.2, 169., 170.), (170., 170.2, 169.5, 170.), (170., 182., 169.8, 181.5),
                  (182., 183., 181., 182.5), (182., 182., 150., 151.)]);
        let r: Vec<Row> = v.iter().enumerate().map(|(i, &(o, h, l, c))| Row { ticker: "T".into(), date: format!("{i:05}"), open: o, high: h, low: l, close: c, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("ggcharts_railway", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px, t[0].reason.as_str()), (1., 84, 182., 85, 169., "stop"));
    }

    #[test]
    fn rsi4060_buys_the_dip_in_an_up_trend_and_leaves_when_the_trend_turns() {
        // a steady rise, three down days (RSI 7 under 40), one up day, then a long fall
        let mut c: Vec<f64> = (0..80).map(|i| 100. + i as f64).collect();
        c.extend([176., 173., 170., 174., 175.]);
        c.extend((1..=40).map(|i| 175. - 2. * i as f64));
        let r: Vec<Row> = c.iter().enumerate().map(|(i, &v)| Row { ticker: "T".into(), date: format!("{i:05}"), open: v, high: v, low: v, close: v, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("ggcharts_rsi4060", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!((t.len(), t[0].dir, t[0].legs[0].i, t[0].reason.as_str()), (1, 1., 84, "trend turned"));
    }
}
