//! Ashwani Gujral, "How to Make Money Trading with Charts" (Vision Books, 2nd ed.; book id `ggcharts`; PDF pages of the text layer).
//! Reading: claude-continuation-20261020/authors/gujral (agents/ggcharts) and authors/lanec/admission3/lanec3_ref.py. Admitted: the 23-30 EMA band
//! (Ch.9 p.220, a method the book credits to George Kleinman) and the MACD histogram turn for trading markets (Ch.10 summary, p.260).
//! Not added (duplicates already live): close vs the 20/50-day EMA = apsmts_pen (p.n, p.kind=2), 20/50 EMA cross = fgtofd_ema20_50,
//! MACD 12/26/9 signal cross = hbiab_macd_example. Railway-Line Theory: coded with four declared readings (R4 #1263). Pullbacks, patterns: judgement. Book: Indian stocks.
use crate::books::lc3::{ema, sma, Pos};
use crate::intraday::Bar1;
use crate::intraday_ep::{day_bars, BarN, Book, Fill};
use crate::connors::{rsi, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const REVIEWED: &[&str] = &["ggcharts_railway", "ggcharts_rsi4060", "ggcharts_stoch5", "ggcharts_band", "ggcharts_mhist"];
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
        d("ggcharts_stoch5", "Five-minute slow stochastic divergence at the day's extreme (momentum setup)", "Ch.10 Oscillators · Momentum setup (pp.254-257, 262)",
          &["E|\"Buy setup: Slow stochastic makes a low for the day, but the market does not make a new low for the day.\" Buy when the momentum turns (pp.254, 262); shorts mirrored",
            "X|\"The low of the day should be used as a stop for such buy setups\" (p.255); the high of the day for sell setups (p.256)",
            "X|\"use the crossing of the price above its 20-period EMA either as stop or as exit point\" (p.257)",
            "F|Option (p.256): fast stochastic overbought with the price above the 20-period EMA = sell; mirrored buy"],
          "[Declared readings, not from the book] 4 unstated choices: (1) stochastic of 14 five-minute bars, slow line = 3-bar average; (2) the momentum turns = the slow line is higher (lower) than on the bar before, and the day's low (high) of the stochastic is below 20 (above 80), the level the book names as oversold (overbought); (3) orders decided on a closed five-minute bar fill at the next bar's open; (4) day trade, flat at the session close. NIFTY 50 and NIFTYBANK run on the futures minutes."),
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
    let f = match id { "ggcharts_railway" => "Railway-Line theory", "ggcharts_rsi4060" => "RSI 40/60 with the trend", "ggcharts_stoch5" => "Five-minute stochastic divergence", "ggcharts_band" => "23-30 EMA band", "ggcharts_mhist" => "MACD histogram turn", _ => return None };
    let id = REVIEWED.iter().copied().find(|r| *r == id)?;
    Some((id, "Gujral Trading with Charts", f))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| if id == "ggcharts_mhist" {
        vec![ParamDef { key: "turn", label: "1 = act on any turn of the histogram, no zero-line condition (Jobman, Handbook of Technical Analysis p.172)", def: 0., min: 0., max: 1., step: 1. }]
    } else if id == "ggcharts_rsi4060" {
        vec![p("len", "RSI length in days", 7., 2., 30., 1.)]
    } else if id == "ggcharts_stoch5" {
        vec![p("len", "Stochastic length, five-minute bars", 14., 5., 30., 1.), p("slow", "Slow line: average of this many bars", 3., 1., 10., 1.),
             p("fast", "Fast stochastic entry of p.256 (0 = off)", 0., 0., 1., 1.)]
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
    let close = |out: &mut Vec<Trade>, p: (f64, usize, f64, f64, f64, Option<(usize, f64)>, bool, f64), i: usize, px: f64, why: &str, open: bool, sig: usize| {
        let exits = p.5.map_or_else(Vec::new, |(k, v)| vec![(k, v, 0.5), (i, px, 0.5)]);
        let px = p.5.map_or(px, |(_, v)| 0.5 * v + 0.5 * px);
        out.push(Trade { dir: p.0, legs: vec![Leg { i: p.1, px: p.2, w: 1. }], exit_i: i, exit_px: px, reason: why.into(), entry_kind: "open", signal_i: sig, open, exits });
    };
    for i in from..=to {
        if leave { leave = false; if let Some(p) = pos.take() { close(&mut out, p, i, o[i], "8-day average", false, i - 1); } }
        if let Some((d, stop, top, ext)) = pend.take() {
            if pos.is_none() && beyond(d, o[i], stop) { pos = Some((d, i, o[i], stop, top, None, false, ext)); }
        }
        if let Some(mut p) = pos {
            let d = p.0;
            if !beyond(d, near(d, i), p.3) {
                let px = if beyond(d, o[i], p.3) { p.3 } else { o[i] };
                close(&mut out, p, i, px, "stop", false, i);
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
    if let Some(p) = pos { close(&mut out, p, to, c[to], "open", true, to); }
    out
}

/// pp.260-261: RSI crossing back through 40 (60) with the 20/50 EMA trend; out when the trend turns; next-open fills.
fn rsi4060(x: &Ctx, from: usize, to: usize, len: usize) -> Vec<Trade> {
    let (r, f, s) = (rsi(&x.c, len), ema(&x.c, 20), ema(&x.c, 50));
    let mut pos = Pos::new();
    let (mut leave, mut pend) = (false, None);
    for i in from.max(1)..=to {
        if leave { pos.exit(i, x.o[i], "trend turned"); if let Some(t) = pos.out.last_mut() { t.signal_i = i - 1; } leave = false; }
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

/// The day's minutes and five-minute bars: NIFTY on the futures (R4 #472, #476), everything else on its own minutes.
fn session5(x: &Ctx, i: usize) -> Option<(Vec<Bar1>, Vec<BarN>)> {
    let r = &x.r[i];
    if !r.ticker.starts_with("NIFTY") { return day_bars(x, i, 5).map(|(_, _, m, b)| (m, b)); }
    let m = x.fut?.cut_at(15 * 60 + 30).day(&r.date)?;
    let b = crate::intraday_ep::nbars(&m, crate::intraday::session_open(&r.ticker, &r.date), 5, crate::intraday_ep::session_close(&r.ticker));
    (!b.is_empty()).then_some((m, b))
}

/// Stochastic and 20 EMA of the five-minute closes, carried across days.
#[derive(Default)]
struct Line { bars: Vec<(f64, f64)>, raw: Vec<f64>, seed: Vec<f64>, ema: Option<f64> }
impl Line {
    /// (fast %K, slow %K, EMA 20) after this bar; NaN until there is enough history.
    fn push(&mut self, b: &BarN, len: usize, slow: usize) -> (f64, f64, f64) {
        self.bars.push((b.h, b.l));
        if self.bars.len() > len { self.bars.remove(0); }
        let hi = self.bars.iter().fold(f64::MIN, |a, z| a.max(z.0));
        let lo = self.bars.iter().fold(f64::MAX, |a, z| a.min(z.1));
        let fast = if self.bars.len() == len && hi > lo { 100. * (b.c - lo) / (hi - lo) } else { f64::NAN };
        self.raw.push(fast);
        if self.raw.len() > slow { self.raw.remove(0); }
        // rounded: equal windows in another order must not read as a turn or a new extreme
        let k = if self.raw.len() == slow { (self.raw.iter().sum::<f64>() / slow as f64 * 1e9).round() / 1e9 } else { f64::NAN };
        self.ema = match self.ema {
            Some(e) => Some(e + (b.c - e) * 2. / 21.),
            None => { self.seed.push(b.c); (self.seed.len() == 20).then(|| self.seed.iter().sum::<f64>() / 20.) }
        };
        (fast, k, self.ema.unwrap_or(f64::NAN))
    }
}

/// pp.254-257, 262. One day at a time; `fast_entry` is the p.256 fast-stochastic option instead of the divergence.
fn stoch_day(bk: &mut Book, line: &mut Line, ticker: &str, i: usize, m: &[Bar1], bars: &[BarN], len: usize, slow: usize, fast_entry: bool, trade: bool) {
    // previous bar: fast, slow, close, EMA
    let (mut pf, mut pk, mut pc, mut pe) = (f64::NAN, f64::NAN, f64::NAN, f64::NAN);
    let (mut lo, mut hi, mut klo, mut khi) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    let (mut arm_buy, mut arm_sell) = (false, false);
    let mut pend: Option<(f64, f64)> = None; // side, stop
    let (mut stop, mut leave) = (0f64, false);
    for (j, b) in bars.iter().enumerate() {
        let (f, k, e) = line.push(b, len, slow);
        if leave && bk.dir() != 0. { bk.at(ticker, m[b.a].m, Fill::Open); bk.exit(i, b.o, "20 EMA"); }
        leave = false;
        if let Some((d, s)) = pend.take() {
            if d * (b.o - s) > 0. { stop = s; bk.at(ticker, m[b.a].m, Fill::Open); bk.enter(d, i, b.o, "open", "setup"); }
        }
        let d = bk.dir();
        if d != 0. {
            if let Some(z) = m[b.a..b.b].iter().find(|z| d * (if d > 0. { z.l } else { z.h } - stop) <= 0.) {
                let px = if d * (z.o - stop) <= 0. { z.o } else { stop };
                bk.at_touch(ticker, z, px);
                bk.exit(i, px, "stop");
            }
        }
        let last = j + 1 == bars.len();
        let new_lo = b.l <= lo;
        let new_hi = b.h >= hi;
        // the previous day's bars are not "today": the first bar of the day has nothing to compare with
        if j > 0 {
            if new_lo { arm_buy = false; } else if k < klo && k < 20. { arm_buy = true; }
            if new_hi { arm_sell = false; } else if k > khi && k > 80. { arm_sell = true; }
        }
        let (buy, sell) = if fast_entry {
            (j > 0 && f < 20. && pf >= 20. && b.c < e, j > 0 && f > 80. && pf <= 80. && b.c > e)
        } else {
            (arm_buy && k > pk, arm_sell && k < pk)
        };
        if buy { arm_buy = false; }
        if sell { arm_sell = false; }
        lo = lo.min(b.l);
        hi = hi.max(b.h);
        if k.is_finite() { klo = klo.min(k); khi = khi.max(k); }
        let d = bk.dir();
        if d != 0. && d * (b.c - e) < 0. && d * (pc - pe) >= 0. { leave = true; }
        if d != 0. && last { bk.at(ticker, m[b.b - 1].m, Fill::Close); bk.exit(i, b.c, "session close"); }
        if bk.dir() == 0. && trade && !last {
            if buy { pend = Some((1., lo)); } else if sell { pend = Some((-1., hi)); }
        }
        (pf, pk, pc, pe) = (f, k, b.c, e);
    }
}

fn stoch5(x: &Ctx, from: usize, to: usize, len: usize, slow: usize, fast_entry: bool) -> Vec<Trade> {
    let (mut bk, mut line) = (Book::default(), Line::default());
    for i in from.saturating_sub(5)..=to {
        let Some((m, bars)) = session5(x, i) else { continue };
        stoch_day(&mut bk, &mut line, &x.r[i].ticker, i, &m, &bars, len, slow, fast_entry, i >= from);
    }
    if let Some(r) = x.r.first().filter(|r| r.ticker.starts_with("NIFTY")) { bk.out.iter().for_each(|t| crate::intraday::mark_fut(&r.ticker, t)); }
    bk.out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    if id == "ggcharts_stoch5" {
        let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
        return Some(stoch5(x, from, to, g("len", 14.).round().clamp(5., 30.) as usize, g("slow", 3.).round().clamp(1., 10.) as usize, g("fast", 0.) >= 0.5));
    }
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
        let turn = p.get("turn").is_some_and(|v| *v >= 0.5);
        for i in from.max(2)..=to {
            let (h0, h1, h2) = (hst[i], hst[i - 1], hst[i - 2]);
            if !(h0.is_finite() && h1.is_finite() && h2.is_finite()) { continue; }
            if (turn || h1 < 0.) && h1 <= h2 && h0 > h1 { pos.enter(1., i, c[i], "close"); }
            else if (turn || h1 > 0.) && h1 >= h2 && h0 < h1 { pos.enter(-1., i, c[i], "close"); }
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
        // the same entry, then a close under the 8-day average that holds the stop: out at the next open
        let mut r = r[..85].to_vec();
        r.extend([(85, 182., 182., 171., 172.), (86, 172., 173., 171., 172.)].map(|(i, o, h, l, c)| Row { ticker: "T".into(), date: format!("{i:05}"), open: o, high: h, low: l, close: c, volume: None }));
        let x = Ctx::new(&r, &r, &[]);
        let t = run("ggcharts_railway", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!((t[0].reason.as_str(), t[0].signal_i + 1), ("8-day average", t[0].exit_i));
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
        assert_eq!(t[0].signal_i + 1, t[0].exit_i);
    }
    #[test]
    fn stoch5_equal_windows_give_an_equal_slow_line() {
        let mut l = Line { raw: vec![0.3, 0.1], ..Line::default() };
        let b = |c: f64| BarN { s: 0, e: 5, o: 0., h: 1., l: 0., c, a: 0, b: 0 };
        let mut m = Line { raw: vec![0.2, 0.3], ..Line::default() };
        assert_eq!(l.push(&b(0.002), 1, 3).1, m.push(&b(0.001), 1, 3).1);
    }
    #[test]
    fn stoch5_buys_when_the_slow_line_makes_the_days_low_and_the_price_does_not() {
        let mut m = vec![];
        // five-minute closes: a fall, a bounce, a fall that holds above the first low, then a turn
        let closes = [100., 98., 96., 90., 96., 99., 101., 102., 101., 99., 95., 92., 94., 97., 99.];
        for (j, c) in closes.iter().enumerate() {
            let prev = if j == 0 { 100. } else { closes[j - 1] };
            let low = if j == 3 { 80. } else { f64::min(prev, *c) };
            m.push(Bar1 { m: 570 + 5 * j as u16, o: prev, h: f64::max(prev, *c), l: low, c: *c });
        }
        let bars = crate::intraday_ep::nbars(&m, 570, 5, 960);
        let (mut bk, mut line) = (Book::default(), Line::default());
        stoch_day(&mut bk, &mut line, "SPY", 0, &m, &bars, 5, 1, false, true);
        assert_eq!(bk.out.iter().map(|t| (t.dir, t.legs[0].px)).collect::<Vec<_>>().first(), Some(&(1., 94.)));
    }
}
