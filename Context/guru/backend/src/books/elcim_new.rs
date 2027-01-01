//! Elder, "The New Trading for a Living" (2014, D080816): the twelve CODE rows of R4 #1183 (READ2 rows 2515-2551)
//! and elcim_thermo_quiet (row 2497, Come Into My Trading Room pp.174-176, R4 #1180).
//! Page numbers are BOOK pages. Daily bars; one position at a time. Weekly values are those of the last completed week.
//! Lane K3. Reference: authors/conv-1123/K3-elcim/ref.py.
use crate::books::elcim::{ema, force, macd_hist, tick, weekly};
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

/// (id, name, group, direction, needs volume, printed rules, unstated choices)
type Card = (&'static str, &'static str, &'static str, &'static str, bool, &'static [&'static str], &'static [&'static str]);

const CARDS: &[Card] = &[
    ("elcim_atr_pullback", "ATR channel pullback: buy at EMA minus 1 ATR, out in thirds", "Ch 24 · ATR channels", "Long/Short", false,
     &["E|Buy a pullback near the 21-day EMA minus 1 ATR (13 days); mirror short (p.93-94, chart p.94)", "X|Stop at least 1 ATR from the entry; a third out at +1, +2 and +3 ATR (p.94)"],
     &["the trend is up while the 21-day EMA rises (down for shorts)", "an open already past the limit fills at the open"]),
    ("elcim_atr3", "Three-ATR extreme: buy the rejected low, sell when +2 ATR fails", "Ch 41 · Channels", "Long", false,
     &["E|A false downside breakout reaches -3 ATR and rejects that low: buy (21-day EMA, p.169 area E)", "X|Prices stabbed outside +3 ATR and could not hold above +2 ATR: take profits (p.169)"],
     &["rejected = the same day closes back above the -3 ATR line", "cannot hold = the first close below +2 ATR after a high above +3 ATR", "fill at the next open"]),
    ("elcim_stoch_range", "Stochastic reference lines in a trading range", "Ch 26 · Stochastic", "Long/Short", false,
     &["F|5-day slow Stochastic, reference lines 20 and 80 (p.96-97)", "E|Buy when it rises above the lower line, sell when it sinks below the upper (p.97), in a trading range: the EMA has not made a new high or low in a month (p.63)", "X|Use protective stops in a range (p.97): none is printed, so the opposite signal closes"],
     &["the line read is slow %D", "a month is 22 bars, the EMA 22 days", "a position is closed by the opposite signal", "fill at the next open"]),
    ("elcim_vol_direction", "Rising volume: today's trend continues", "Ch 29 · Volume", "Long/Short", true,
     &["E|If today's volume is higher than yesterday's, today's trend is likely to continue (p.106)", "X|[Not from the book] No exit is printed; see the unstated choices"],
     &["today's trend is the close against the previous close", "held one day: out at the next day's close", "fill at the next open"]),
    ("elcim_vol_spike", "Volume spike in a downtrend: buy the reversal", "Ch 29 · Volume", "Long", true,
     &["E|Volume spikes are more likely to signal a reversal of a downtrend than of an uptrend (p.106)", "X|[Not from the book] No exit is printed; see the unstated choices"],
     &["a spike is twice the average volume of the 10 days before", "downtrend = the 22-day EMA is falling", "out on the first close at or above the 22-day EMA", "fill at the next open"]),
    ("elcim_lowvol_break", "Low-volume breakout: fade it back into the range", "Ch 29 · Volume", "Long/Short", true,
     &["F|Low volume is at least 25 % below the two-week average (p.107); range = the EMA has not made a new high or low in a month (p.63)", "E|A breakout on low volume is likely to return into its trading range (p.106)", "X|[Not from the book] No target is printed; see the unstated choices"],
     &["a month is 22 bars, the EMA 22 days", "breakout = a close beyond the highest high or lowest low of that month", "target = the middle of that range", "fill at the next open"]),
    ("elcim_fi_spike", "Force Index down spike: buy the recoil", "Ch 30 · Force Index", "Long", true,
     &["E|The 2-day EMA of Force Index spikes down to five times or more its usual depth and recoils: expect a rally (p.115); not mirrored", "X|[Not from the book] No exit is printed; see the unstated choices"],
     &["usual depth = average of its negative readings of the 22 days before", "recoil = the next day's reading is higher", "out when the 2-day EMA is above zero", "fill at the next open"]),
    ("elcim_fi_weekly_atr", "Weekly Force Index outside its ATR channel: fade it", "Ch 30 · Force Index", "Long/Short", true,
     &["F|ATR channels on the weekly Force Index, 13-week EMA (p.94, p.117, chart p.128)", "E|An extreme deviation beyond the channel warns of a price reversal (p.117)", "X|[Not from the book] No exit is printed; see the unstated choices"],
     &["channel = zero line plus and minus 3 times the 13-week average change of the raw index", "trigger = the 13-week EMA comes back inside after being outside", "out when the 13-week EMA crosses zero", "fill at the next open"]),
    ("elcim_impulse_turn", "Impulse turn: buy when red disappears", "Ch 40 · The Impulse system", "Long/Short", false,
     &["E|Buy when neither the weekly nor the daily Impulse is red any more; short when neither is green (p.164-165); 13 EMA and MACD-Histogram 12-26-9", "X|[Not from the book] No exit is printed for this entry; see the unstated choices"],
     &["the weekly colour is that of the last completed week", "out when one of the two turns back to the old colour", "fill at the next open"]),
    ("elcim_impulse_momentum", "Impulse momentum: both green in, one blue out", "Ch 40 · The Impulse system", "Long/Short", false,
     &["E|Buy as soon as both timeframes turn green, take profits as soon as one fades to blue; mirror short (p.164)", "X|Take profits as soon as one of them fades to blue (p.164)"],
     &["the weekly colour is that of the last completed week", "fill at the next open"]),
    ("elcim_fb_div", "False breakout with MACD-Histogram divergence", "Ch 55 · Trading plans", "Long/Short", false,
     &["E|A new low with a shallower histogram bottom, the histogram having crossed above zero between; buy the first non-red bar closing back above the old low, weekly Impulse not red (p.229)",
       "X|Stop below the low; take profits near the upper channel line (26-day EMA, 6 % envelope, p.229)"],
     &["the old low is the lowest low of the earlier below-zero stretch of the histogram", "fill at that bar's close", "stop one tick below the new low", "the whole position leaves at the channel line"]),
    ("elcim_thermo_quiet", "Quiet market: Thermometer low for five days, go with the trend", "Ch 38 · Market Thermometer", "Long/Short", false,
     &["F|Temperature: 0 on an inside day, else the larger extension of yesterday's range; 22-day EMA (p.163-164, Come Into My Trading Room)", "E|Thermometer below its EMA for five to seven days: get ready for an explosive move, trade with the trend (p.164-165)", "X|Take profits when the Thermometer rises to triple its average (p.163). No protective stop is printed for this trade, so a position can stay open for a long time"],
     &["five days (the book prints five to seven)", "trend = the close against its 22-day EMA, one entry per quiet spell", "fill at the next open (entry and exit)"]),
    ("elcim_fallen_angel", "Fallen angels: down 90 %, weekly average turning up", "Ch 53 · Profit targets", "Long", false,
     &["E|Stocks that fell over 90 % from their peaks, stopped declining, with a rising weekly EMA (p.218-219)", "X|Stop near the latest bottom; first target the previous intermediate rally high, the next one the one before it (p.218-219)"],
     &["stopped declining = no new low for 13 weeks", "rally high = a weekly high that tops the 8 weeks on each side; half leaves at the latest one above the price, half at the one before it that is higher (all at the first if there is none)", "stop one tick below the lowest low since the peak", "fill at the next open"]),
];

pub const ANGEL: &str = "elcim_fallen_angel";

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &StrategyDef| def.book == crate::books::elcim::BOOK && def.id != ANGEL && CARDS.iter().any(|c| c.0 == def.id),
    label: "Elder writes about stocks, futures and currencies; runs on indices, ETFs and India stocks are a declared application.",
    basis: "Alexander Elder, The New Trading for a Living (2014), book pp.63, 93-117, 164-170, 218-229 (R4 #1183).",
};

fn note(c: &Card) -> &'static str {
    let list: Vec<String> = c.6.iter().enumerate().map(|(i, s)| format!("({}) {s}", i + 1)).collect();
    Box::leak(format!("[{} unstated choices, UNVERIFIED: no result printed] {}. No costs. Elder, The New Trading for a Living (2014); page numbers are book pages.", c.6.len(), list.join("; ")).into_boxed_str())
}

pub fn catalogue() -> Vec<StrategyDef> {
    static DEFS: std::sync::LazyLock<Vec<StrategyDef>> = std::sync::LazyLock::new(|| CARDS.iter().map(|c| StrategyDef {
        id: c.0, name: c.1, group: c.2, session: 0, dir: c.3, status: Status::Live, needs_volume: c.4, needs_vix: false, needs_series: &[],
        book: crate::books::elcim::BOOK, rules: c.5, notes: note(c), claim: None,
    }).collect());
    DEFS.clone()
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    CARDS.iter().find(|c| c.0 == id).map(|c| (c.0, c.1, "The New Trading for a Living"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> { CARDS.iter().any(|c| c.0 == id).then(Vec::new) }

fn sma_back(v: &[f64], i: usize, n: usize) -> f64 { if i < n { f64::NAN } else { v[i - n..i].iter().sum::<f64>() / n as f64 } }

/// Market Thermometer (p.174 formula): 0 on an inside day, else the larger extension beyond yesterday's range.
fn thermometer(h: &[f64], l: &[f64]) -> Vec<f64> {
    (0..h.len()).map(|i| if i == 0 { f64::NAN } else if h[i] < h[i - 1] && l[i] > l[i - 1] { 0. }
        else if h[i] - h[i - 1] > l[i - 1] - l[i] { (h[i] - h[i - 1]).abs() } else { (l[i - 1] - l[i]).abs() }).collect()
}

/// +1 green, -1 red, 0 blue: slopes of the 13 EMA and of MACD-Histogram 12-26-9.
fn impulse(c: &[f64]) -> Vec<i8> {
    let (e, h) = (ema(c, 13), macd_hist(c, 12, 26, 9));
    (0..c.len()).map(|i| if i == 0 { 0 } else if e[i] > e[i - 1] && h[i] > h[i - 1] { 1 } else if e[i] < e[i - 1] && h[i] < h[i - 1] { -1 } else { 0 }).collect()
}

/// The EMA made no new 22-bar high or low during the last 22 bars.
fn ranging(e: &[f64]) -> Vec<bool> {
    let new: Vec<bool> = (0..e.len()).map(|i| i >= 22 && e[i - 22..i].iter().all(|v| v.is_finite()) &&
        (e[i - 22..i].iter().all(|&v| e[i] > v) || e[i - 22..i].iter().all(|&v| e[i] < v))).collect();
    (0..e.len()).map(|i| i >= 43 && e[i - 43].is_finite() && !new[i - 21..=i].iter().any(|&v| v)).collect()
}

fn made(d: f64, i: usize, px: f64, kind: &'static str) -> Trade {
    Trade { dir: d, legs: vec![Leg { i, px, w: 1. }], exit_i: i, exit_px: px, reason: "open".into(), entry_kind: kind, signal_i: i, open: true, exits: vec![] }
}

fn close(mut t: Trade, i: usize, px: f64, why: &str, signal: usize) -> Trade {
    (t.exit_i, t.exit_px, t.reason, t.open, t.signal_i) = (i, px, why.into(), false, signal);
    t
}

/// Signals read at a close, filled at the next open. `entry` gives the side, `exit` closes a side.
fn next_open(x: &Ctx, from: usize, to: usize, entry: impl Fn(usize) -> f64, exit: impl Fn(usize, &Trade) -> bool) -> Vec<Trade> {
    let (mut out, mut cur): (Vec<Trade>, Option<Trade>) = (vec![], None);
    for i in from..=to {
        let out_now = cur.as_ref().is_some_and(|t| exit(i, t));
        if out_now && i < to { out.push(close(cur.take().unwrap(), i + 1, x.o[i + 1], "exit signal", i)); }
        let d = entry(i);
        if cur.is_none() && d != 0. && i < to { cur = Some(made(d, i + 1, x.o[i + 1], "open")); }
    }
    if let Some(t) = cur { out.push(Trade { exit_i: to, exit_px: x.c[to], signal_i: to, ..t }); }
    out
}

fn atr_pullback(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let (e, a) = (ema(&x.c, 21), crate::connors::atr(x.r, 13));
    let mut out = vec![];
    let mut cur: Option<(Trade, f64, usize)> = None; // trade, stop, thirds taken
    for i in from.max(2)..=to {
        let (mid, w) = (e[i - 1], a[i - 1]);
        let mut fresh = false;
        if cur.is_none() {
            let d = if e[i - 1] > e[i - 2] { 1. } else if e[i - 1] < e[i - 2] { -1. } else { 0. };
            let limit = mid - d * w;
            if d != 0. && w > 0. && if d > 0. { x.l[i] <= limit } else { x.h[i] >= limit } {
                let px = if d > 0. { x.o[i].min(limit) } else { x.o[i].max(limit) };
                cur = Some((made(d, i, px, "limit"), px - d * w, 0));
                fresh = true;
            }
        }
        let Some((t, stop, taken)) = cur.as_mut() else { continue };
        let d = t.dir;
        if if d > 0. { x.l[i] <= *stop } else { x.h[i] >= *stop } {
            let px = if fresh { *stop } else if d > 0. { x.o[i].min(*stop) } else { x.o[i].max(*stop) };
            let left = 1. - t.exits.iter().map(|p| p.2).sum::<f64>();
            t.exits.push((i, px, left));
        } else if !fresh {
            // targets: the day's best price is not ordered against the entry fill, so not on the entry day
            while *taken < 3 {
                let target = mid + d * (*taken + 1) as f64 * w;
                if !(if d > 0. { x.h[i] >= target } else { x.l[i] <= target }) { break; }
                *taken += 1;
                let left = 1. - t.exits.iter().map(|p| p.2).sum::<f64>();
                let part = if *taken == 3 { left } else { 1. / 3. };
                t.exits.push((i, if d > 0. { x.o[i].max(target) } else { x.o[i].min(target) }, part));
            }
        }
        if 1. - t.exits.iter().map(|p| p.2).sum::<f64>() < 1e-9 {
            let (mut t, _, taken) = cur.take().unwrap();
            let px = t.exits.iter().map(|p| p.1 * p.2).sum();
            let why = if taken == 3 { "third target" } else { "stop" };
            t = close(t, i, px, why, i);
            out.push(t);
        }
    }
    if let Some((mut t, ..)) = cur {
        let left = 1. - t.exits.iter().map(|p| p.2).sum::<f64>();
        let px = t.exits.iter().map(|p| p.1 * p.2).sum::<f64>() + left * x.c[to];
        if !t.exits.is_empty() { t.exits.push((to, x.c[to], left)); }
        (t.exit_i, t.exit_px, t.signal_i) = (to, px, to);
        out.push(t);
    }
    out
}

fn fb_div(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let (h, e, color) = (macd_hist(&x.c, 12, 26, 9), ema(&x.c, 26), impulse(&x.c));
    let wk = weekly(x);
    let wcolor = impulse(&wk.close);
    // per side: (price low, histogram low) of the last finished stretch beyond zero and of the running one (in side units)
    let mut last: [Option<(f64, f64)>; 2] = [None, None];
    let mut run: [Option<(f64, f64)>; 2] = [None, None];
    let (mut out, mut cur): (Vec<Trade>, Option<(Trade, f64)>) = (vec![], None);
    for i in 0..=to {
        let mut entered = false;
        if let Some((t, stop)) = cur.take() {
            let d = t.dir;
            let target = e[i - 1] * (1. + d * 0.06);
            if if d > 0. { x.l[i] <= stop } else { x.h[i] >= stop } {
                out.push(close(t, i, if d > 0. { x.o[i].min(stop) } else { x.o[i].max(stop) }, "stop", i));
            } else if if d > 0. { x.h[i] >= target } else { x.l[i] <= target } {
                out.push(close(t, i, if d > 0. { x.o[i].max(target) } else { x.o[i].min(target) }, "channel line", i));
            } else {
                cur = Some((t, stop));
            }
        }
        for (s, d) in [(0usize, 1.), (1, -1.)] {
            let price = if d > 0. { x.l[i] } else { -x.h[i] };
            let v = d * h[i];
            if v < 0. {
                let r = run[s].get_or_insert((price, v));
                *r = (r.0.min(price), r.1.min(v));
                let (Some(a), c) = (last[s], *r) else { continue };
                let divergence = c.0 < a.0 && c.1 > a.1;
                let back = d * x.c[i] > a.0;
                let not_against = wk.at[i].is_some_and(|k| wcolor[k] as f64 != -d);
                if !entered && cur.is_none() && i >= from && divergence && back && not_against && color[i] as f64 != -d {
                    let stop = d * c.0 - d * x.dollars(i, tick(x));
                    cur = Some((made(d, i, x.c[i], "close"), stop));
                    entered = true;
                }
            } else if v >= 0. {
                if let Some(r) = run[s].take() { last[s] = Some(r); }
            }
        }
    }
    if let Some((t, _)) = cur { out.push(Trade { exit_i: to, exit_px: x.c[to], signal_i: to, ..t }); }
    out
}

fn fallen_angel(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let wk = weekly(x);
    let avg = ema(&wk.close, 26);
    let (mut whigh, mut hi) = (vec![], f64::MIN);
    for i in 0..=to {
        hi = hi.max(x.h[i]);
        if wk.at[i] == Some(whigh.len()) { whigh.push(hi); hi = f64::MIN; }
    }
    let (mut peak, mut low, mut low_week) = (f64::MIN, f64::MAX, 0usize);
    let (mut highs, mut out, mut cur): (Vec<f64>, Vec<Trade>, Option<(Trade, f64, Vec<f64>)>) = (vec![], vec![], None);
    for i in 0..=to {
        if let Some((mut t, stop, mut targets)) = cur.take() {
            let left = |t: &Trade| 1. - t.exits.iter().map(|p| p.2).sum::<f64>();
            let mut why = "rally high";
            if x.l[i] <= stop {
                let w = left(&t);
                t.exits.push((i, x.o[i].min(stop), w));
                why = "stop";
            } else {
                while targets.first().is_some_and(|&v| x.h[i] >= v) {
                    let v = targets.remove(0);
                    let w = if targets.is_empty() { left(&t) } else { 0.5 };
                    t.exits.push((i, x.o[i].max(v), w));
                }
            }
            if left(&t) < 1e-9 {
                let px = t.exits.iter().map(|p| p.1 * p.2).sum();
                out.push(close(t, i, px, why, i));
            } else {
                cur = Some((t, stop, targets));
            }
        }
        if x.h[i] > peak { (peak, low) = (x.h[i], f64::MAX); }
        let week_end = wk.at[i].is_some() && wk.at[i] != i.checked_sub(1).and_then(|j| wk.at[j]);
        if x.l[i] < low { (low, low_week) = (x.l[i], wk.at[i].map_or(0, |k| if week_end { k } else { k + 1 })); }
        if !week_end { continue; }
        let k = wk.at[i].unwrap();
        if k >= 16 {
            let m = k - 8;
            if (k - 16..=k).all(|j| j == m || whigh[j] < whigh[m]) { highs.push(whigh[m]); }
        }
        let rising = k >= 1 && avg[k] > avg[k - 1];
        if cur.is_none() && i >= from && i < to && low <= peak * 0.1 && k >= low_week + 13 && rising {
            let (px, stop) = (x.o[i + 1], low - x.dollars(i, tick(x)));
            // the order starts on the next day's open, the exits from that bar on
            let mut targets: Vec<f64> = vec![];
            for &h in highs.iter().rev() {
                if targets.len() < 2 && h > targets.last().copied().unwrap_or(px) { targets.push(h); }
            }
            if !targets.is_empty() && px > stop { cur = Some((made(1., i + 1, px, "open"), stop, targets)); }
        }
    }
    if let Some((mut t, ..)) = cur {
        let w = 1. - t.exits.iter().map(|p| p.2).sum::<f64>();
        let px = t.exits.iter().map(|p| p.1 * p.2).sum::<f64>() + w * x.c[to];
        if !t.exits.is_empty() { t.exits.push((to, x.c[to], w)); }
        (t.exit_i, t.exit_px, t.signal_i) = (to, px, to);
        out.push(t);
    }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    CARDS.iter().find(|c| c.0 == id)?;
    if from > to || to >= x.c.len() { return None; }
    let n = x.c.len();
    let vol: Vec<f64> = x.r.iter().map(|r| r.volume.filter(|&v| v > 0.).unwrap_or(f64::NAN)).collect();
    let c = &x.c;
    Some(match id {
        "elcim_atr_pullback" => atr_pullback(x, from, to),
        "elcim_atr3" => {
            let (e, a) = (ema(c, 21), crate::connors::atr(x.r, 13));
            let entry = |i: usize| if x.l[i] <= e[i] - 3. * a[i] && c[i] > e[i] - 3. * a[i] { 1. } else { 0. };
            let exit = |i: usize, t: &Trade| c[i] < e[i] + 2. * a[i] && (t.legs[0].i..=i).any(|j| x.h[j] > e[j] + 3. * a[j]);
            next_open(x, from, to, entry, exit)
        }
        "elcim_stoch_range" => {
            let raw: Vec<(f64, f64)> = (0..n).map(|i| if i < 4 { (f64::NAN, f64::NAN) } else {
                let lo = x.l[i - 4..=i].iter().copied().fold(f64::MAX, f64::min);
                (c[i] - lo, x.h[i - 4..=i].iter().copied().fold(f64::MIN, f64::max) - lo) }).collect();
            let k: Vec<f64> = (0..n).map(|i| if i < 6 { f64::NAN } else {
                let (a, b) = raw[i - 2..=i].iter().fold((0., 0.), |s, v| (s.0 + v.0, s.1 + v.1));
                if b > 0. { 100. * a / b } else { f64::NAN } }).collect();
            let d: Vec<f64> = (0..n).map(|i| if i < 8 { f64::NAN } else { (k[i] + k[i - 1] + k[i - 2]) / 3. }).collect();
            let flat = ranging(&ema(c, 22));
            let signal = |i: usize| if i > 0 && d[i - 1] <= 20. && d[i] > 20. { 1. } else if i > 0 && d[i - 1] >= 80. && d[i] < 80. { -1. } else { 0. };
            next_open(x, from, to, |i| if flat[i] { signal(i) } else { 0. }, |i, t| signal(i) == -t.dir)
        }
        "elcim_vol_direction" => {
            let d = |i: usize| if i > 0 && vol[i] > vol[i - 1] && c[i] != c[i - 1] { (c[i] - c[i - 1]).signum() } else { 0. };
            let mut out = vec![];
            let mut free = from;
            for i in from..to {
                if i < free || d(i) == 0. { continue; }
                let t = made(d(i), i + 1, x.o[i + 1], "open");
                // out at the close of the day after the signal
                out.push(close(t, i + 1, c[i + 1], "one day", i + 1));
                free = i + 1;
            }
            out
        }
        "elcim_vol_spike" => {
            let e = ema(c, 22);
            next_open(x, from, to, |i| if i > 0 && vol[i] >= 2. * sma_back(&vol, i, 10) && e[i] < e[i - 1] { 1. } else { 0. }, |i, _| c[i] >= e[i])
        }
        "elcim_lowvol_break" => {
            let flat = ranging(&ema(c, 22));
            let edges = |i: usize| (x.h[i - 22..i].iter().copied().fold(f64::MIN, f64::max), x.l[i - 22..i].iter().copied().fold(f64::MAX, f64::min));
            let mut mid = vec![f64::NAN; n];
            let mut side = vec![0.; n];
            for i in 22..n {
                if !(flat[i - 1] && vol[i] <= 0.75 * sma_back(&vol, i, 10)) { continue; }
                let (hi, lo) = edges(i);
                side[i] = if c[i] > hi { -1. } else if c[i] < lo { 1. } else { 0. };
                mid[i] = (hi + lo) / 2.;
            }
            next_open(x, from, to, |i| side[i], |i, t| {
                let s = t.legs[0].i - 1;
                if t.dir > 0. { c[i] >= mid[s] } else { c[i] <= mid[s] }
            })
        }
        "elcim_fi_spike" => {
            let fi = ema(&force(x), 2);
            let spike = |j: usize| {
                if j < 22 { return false; }
                let neg: Vec<f64> = fi[j - 22..j].iter().copied().filter(|&v| v < 0.).collect();
                !neg.is_empty() && fi[j] <= 5. * neg.iter().sum::<f64>() / neg.len() as f64
            };
            next_open(x, from, to, |i| if i > 0 && fi[i] > fi[i - 1] && spike(i - 1) { 1. } else { 0. }, |i, _| fi[i] > 0.)
        }
        "elcim_fi_weekly_atr" => {
            let wk = weekly(x);
            let mut wv = vec![];
            let mut sum = 0.;
            for i in 0..n {
                sum += if vol[i].is_finite() { vol[i] } else { 0. };
                if wk.at[i] == Some(wv.len()) { wv.push(sum); sum = 0.; }
            }
            let raw: Vec<f64> = (0..wk.close.len()).map(|k| if k == 0 || wv[k] <= 0. { f64::NAN } else { wv[k] * (wk.close[k] - wk.close[k - 1]) }).collect();
            let line = ema(&raw, 13);
            let change: Vec<f64> = (0..raw.len()).map(|k| if k == 0 { f64::NAN } else { (raw[k] - raw[k - 1]).abs() }).collect();
            let band: Vec<f64> = (0..raw.len()).map(|k| 3. * sma_back(&change, k + 1, 13)).collect();
            let new = |i: usize| wk.at[i].filter(|&k| k > 0 && (i == 0 || wk.at[i - 1] != Some(k)));
            let entry = |i: usize| new(i).map_or(0., |k| if line[k - 1] < -band[k - 1] && line[k] >= -band[k] { 1. } else if line[k - 1] > band[k - 1] && line[k] <= band[k] { -1. } else { 0. });
            next_open(x, from, to, entry, |i, t| new(i).is_some_and(|k| t.dir * line[k] > 0.))
        }
        "elcim_impulse_turn" | "elcim_impulse_momentum" => {
            let (day, wk) = (impulse(c), weekly(x));
            let week = impulse(&wk.close);
            let pair = |i: usize| wk.at[i].filter(|&k| k >= 34 && i > 0).map(|k| (day[i] as f64, week[k] as f64));
            if id == "elcim_impulse_momentum" {
                let both = |i: usize, d: f64| pair(i) == Some((d, d));
                let entry = |i: usize| [1., -1.].into_iter().find(|&d| both(i, d) && !both(i - 1, d)).unwrap_or(0.);
                next_open(x, from, to, entry, |i, t| !both(i, t.dir))
            } else {
                // free = neither timeframe shows the colour against the side
                let free = |i: usize, d: f64| pair(i).is_some_and(|p| p.0 != -d && p.1 != -d);
                let entry = |i: usize| [1., -1.].into_iter().find(|&d| free(i, d) && pair(i - 1).is_some() && !free(i - 1, d)).unwrap_or(0.);
                next_open(x, from, to, entry, |i, t| !free(i, t.dir))
            }
        }
        "elcim_thermo_quiet" => {
            let t = thermometer(&x.h, &x.l);
            let (line, trend) = (ema(&t, 22), ema(c, 22));
            let mut run = 0;
            let quiet: Vec<usize> = (0..n).map(|i| { run = if t[i] < line[i] { run + 1 } else { 0 }; run }).collect();
            next_open(x, from, to, |i| if quiet[i] != 5 { 0. } else if c[i] > trend[i] { 1. } else if c[i] < trend[i] { -1. } else { 0. }, |i, _| t[i] >= 3. * line[i])
        }
        "elcim_fb_div" => fb_div(x, from, to),
        _ => fallen_angel(x, from, to),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn atr_pullback_is_refused_on_series_over_five_percent() {
        let d = catalogue().into_iter().find(|d| d.id == "elcim_atr_pullback").unwrap();
        assert!(crate::instrument_policy::check(&d, "SPY", false).is_none());
        assert!(crate::instrument_policy::check(&d, "QQQ", false).is_some());
        assert!(crate::instrument_policy::check(&d, "AAPL", true).is_some());
    }
    #[test]
    fn a_flat_average_is_a_range_and_a_trend_is_not() {
        let flat: Vec<f64> = (0..100).map(|i| 100. + (i % 5) as f64).collect();
        let up: Vec<f64> = (0..100).map(|i| i as f64).collect();
        assert!(ranging(&flat)[99] && !ranging(&up)[99]);
    }
    #[test]
    fn every_card_counts_at_most_four_choices() {
        assert_eq!(CARDS.len(), 13);
        assert_eq!(&thermometer(&[10., 12., 11., 11.], &[8., 9., 9.5, 7.])[1..], &[2., 0., 2.5]);
        assert!(CARDS.iter().all(|c| !c.6.is_empty() && c.6.len() <= 4));
        assert!(catalogue().iter().all(|d| family_of(d.id).is_some() && params(d.id).is_some()));
    }
}
