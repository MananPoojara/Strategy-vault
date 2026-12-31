//! Lane K6 (28 Dec 2026, R4 #1026 and its addendum): eighteen more rules from Hill, Pruitt & Hill, "The Ultimate Trading Guide"
//! (book id `putg`). Sixteen run on daily bars, two on SPY minutes. A signal is decided at a close; one position per rule.
//! Entry at that close, or a stop/limit order with a short life; stop and target work from the bar after entry, stop first.
//! `lotso_ma_20_200` (same engine) is Tony Loton, "Stop Orders" (D043146).
//! Independent references: authors/conv-1123/k6-hill/ref.py and ref_min.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, Bar1};

pub const DAILY: &[&str] = &["putg_spring", "putg_trend_confirmed", "putg_tl4c", "putg_keltner_modified", "putg_three_bar_thrust", "putg_narrow_after_demand",
    "putg_pattern_gap", "putg_l_formation", "putg_yum_yum", "putg_two_day_flip", "putg_counter_rally", "putg_bollinger_a", "putg_stochastic", "putg_rsi_test",
    "putg_macd_test", "lotso_ma_20_200"];
pub const MINUTE: &[&str] = &["putg_morning_tails", "putg_clear_out"];

const NOTE: &str = "The book prints this as a chart pattern or a table of futures results, not as this exact test; the choices listed above are ours. Index, one unit, percent returns, no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id: &'static str, name: &'static str, rules: &'static [&'static str]| StrategyDef { id, name, group: "Patterns, indicators and channel tests", session: 0, dir: "Long/Short",
        status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "putg", rules, notes: NOTE, claim: None };
    let mut v = vec![
        d("putg_spring", "Spring / upthrust reversal", &[
            "E|new low under a pivot low after a rally; within 4 days a wide up bar closing above two prior closes: buy stop at its high (pp.105-106)",
            "X|stop half an entry-bar range under the entry bar, target the prior pivot high",
            "F|Where the prior pivot high is already behind the entry (29 of 124 SPY trades) the target fills on the next bar",
            "F|[Choice] rally = 2 average ranges; order lives 3 bars; stop at 0.5 (book: 0.5-1.0); newest pivot below which price broke"]),
        d("putg_trend_confirmed", "Trend up confirmed (four steps)", &[
            "E|low under the prior bar, strength above its high, a test, then a close above the last reaction bar's high (p.104)",
            "X|stop one entry-bar range under its low; swing target; two closes below the last pivot with a down close",
            "F|[Choice] each step within 3 bars; target = half the thrust above the high; exit at the second close"]),
        d("putg_tl4c", "Trendline and four closes (TL4C)", &[
            "E|close up through the line of the last two pivot highs, above the four prior closes, range above average (p.80)",
            "X|stop at the last pivot low; to under the entry day after a half-range gain; out on a wide reversal bar",
            "F|The book's three profit-taking suggestions are not coded",
            "F|[Choice] trend = close above 50 days ago; average = 10 days; reversal = wide down bar with a lower close"]),
        d("putg_keltner_modified", "Modified Keltner channel: buy the lower channel in an up trend", &[
            "E|10-bar average of closes rising (displaced 1): limit buy at the 3-bar average of lows while it is under that average (pp.118-119)",
            "X|stop one entry-bar range under the entry, moved to the entry bar's low once its high is passed; target the 3-bar average of highs, or the trend turns",
            "X|after a stop no new entry on that side until a close back above the 3- or 10-bar average",
            "F|[Choice] third of the three printed entries; trend = slope of the 10 average"]),
        d("putg_three_bar_thrust", "Three bars up: fade the third thrust", &[
            "E|third up thrust closing below its open: sell the close; or a limit half a first-bar range above bar one's high on the third day (p.124)",
            "X|stop one first-bar range beyond the entry, moved to the third day's far end once its near end is broken; target the middle of the first bar",
            "F|[Choice] strong = higher high, higher close, up body; 0.5 (book: 0.5-1.0); range = bar one's; inside days ignored"]),
        d("putg_narrow_after_demand", "Narrow range after strong demand", &[
            "E|rising 10-day average, 1-3 bar correction, a bar below the 10-day average range: buy stop at its high (p.66)",
            "X|stop under the narrow bar, trailed to the 3-bar low",
            "F|[Choice] strong demand = a wide up bar in the last 10; order good one bar; 3-bar trail"]),
        d("putg_pattern_gap", "Pattern gap with a wide up bar", &[
            "E|low above the prior close, range above two prior ranges, close above open and two closes: buy the close (pp.59-60)",
            "X|stop at the prior close (the book gives none), out at the close two days later",
            "F|[Choice] strongest form of the pattern; stop; two-day exit"]),
        d("putg_l_formation", "L formation continuation", &[
            "E|thrust, three smaller bars holding the gain: buy the third close if above its open (pp.109-110)",
            "X|stop one entry-bar range under its low, target half the thrust above its high",
            "F|[Choice] thrust = 1.5 average ranges; smaller = below the thrust bar and the third below the first; hold = above the thrust's middle"]),
        d("putg_yum_yum", "Yum-yum: wide break of a pivot high, confirmed", &[
            "E|wide bar breaks the last pivot high and closes near its high: buy stop at that bar's high within 3 bars (p.108)",
            "X|the book gives none: stop under the breakout bar, out after 10 bars",
            "F|[Choice] near the high = top quarter; stop; 10 bars"]),
        d("putg_two_day_flip", "Two-day flip", &[
            "E|wide up day, next day opens lower and closes down on a wide range: sell that close; mirror long (p.127)",
            "X|no stop; out at the close three days later",
            "F|[Choice] wide = above the 10-day average; strong = closes in the upper half; three-day exit (R4 #1026)"]),
        d("putg_counter_rally", "Three-bar counter rally in a down trend", &[
            "E|two rally days in a down trend: sell limit at the second day's high; mirror long (p.90)",
            "X|the book gives none: stop one average range above, out after 3 bars",
            "F|[Choice] down trend = below 50 days ago; rally = higher high and close; stop; exit"]),
        d("putg_bollinger_a", "Bollinger test A: buy the lower band", &[
            "E|20 days, 2 deviations: limit buy at the lower band, sell at the upper (p.178; the book's table is losing)",
            "X|$1500 stop; out when price goes through the average and comes back through it (p.178)",
            "F|[Choice] the nearer band's order rests; $1500 = 0.6% of price ($250,000 contract)"]),
        d("putg_stochastic", "Stochastic test: 14-day slow, 30 / 70", &[
            "E|buy when the slow stochastic comes back above 30, sell when it comes back below 70 (p.172; printed losing)",
            "X|the opposite signal (always in the market)",
            "F|[Choice] slow = raw %K averaged over 3 days twice; retrace = crossing back over the level"]),
        d("putg_rsi_test", "RSI test as printed: buy after 70, sell after 30", &[
            "E|BUY when the 14-day RSI reaches 70 and comes back, SELL when it reaches 30 and comes back (pp.172, 174; printed losing)",
            "X|the opposite signal",
            "F|Exactly as printed; the stochastic beside it buys after 30, so this may be a misprint",
            "F|[Choice] 14 days (Wilder); retrace = crossing back over the level"]),
        d("putg_macd_test", "MACD signal-line test", &[
            "E|buy when MACD crosses its signal line from below, sell from above (pp.173, 175; printed losing)",
            "X|the opposite signal",
            "F|[Choice] 12 / 26 / 9 (the book prints no lengths); at the close"]),
        d("lotso_ma_20_200", "20 / 200-day moving average cross", &[
            "E|long when the 20-day average crosses above the 200-day, short on the cross below (p.82, \"Moving Average Stops\"; no result printed)",
            "X|the opposite cross",
            "F|[Choice] simple averages; at the close"]),
        d("putg_morning_tails", "Small morning tails (SPY minutes)", &[
            "E|up trend, small dip in the morning: buy stop above the morning high after noon (p.111)",
            "X|stop 5 cents under the day's low, else the close",
            "F|[Choice] noon; trend = above 50 days ago; 5 cents (book: 3-8 ticks); exit at the close"]),
        d("putg_clear_out", "Clear out: one-day spring (SPY minutes)", &[
            "E|open above the prior day's low, a dip under it by less than half a range, then a cross of the open: buy (p.114)",
            "X|the book gives none: stop at the day's low, else the close",
            "F|[Choice] the open, not the high; stop; exit at the close"]),
    ];
    // the 20/200 cross is Loton's (Stop Orders, D043146), not Hill's
    v.iter_mut().filter(|d| d.id.starts_with("lotso_")).for_each(|d| d.book = "lotso");
    v
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let d = catalogue().into_iter().find(|d| d.id == id)?;
    Some((d.id, d.name, if d.book == "lotso" { "Stop Orders" } else { "The Ultimate Trading Guide" }))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id == "putg_spring" {
        return Some(vec![ParamDef { key: "trigger", label: "Trigger bar: 0 = wide up bar (the card); 1 = engulfing candle; 2 = doji, body at most 10% of the range (Gujral and Khemariya p.83-85)", def: 0., min: 0., max: 2., step: 1. }]);
    }
    (DAILY.contains(&id) || MINUTE.contains(&id)).then(Vec::new)
}

/// Prices for one side; side -1 is the mirrored series (high = -low), so every rule is written for longs.
struct V { d: f64, o: Vec<f64>, h: Vec<f64>, l: Vec<f64>, c: Vec<f64> }

struct S { trigger: u8, x: [V; 2], h: Vec<f64>, l: Vec<f64>, c: Vec<f64>, r: Vec<f64>, ar: Vec<f64>,
    /// pivots (p.40) as (confirmed at bar, pivot bar): tops and bottoms
    tops: Vec<(usize, usize)>, bots: Vec<(usize, usize)>,
    m10: Vec<f64>, k: Vec<f64>, rsi: Vec<f64>, md: Vec<f64>, sg: Vec<f64>, a20: Vec<f64>, a200: Vec<f64>, bb: Vec<(f64, f64)> }

fn avg(v: &[f64], i: usize, n: usize) -> f64 { v[i + 1 - n..=i].iter().sum::<f64>() / n as f64 }
fn sma(v: &[f64], n: usize) -> Vec<f64> { (0..v.len()).map(|i| if i + 1 >= n { avg(v, i, n) } else { 0. }).collect() }
fn ema(v: &[f64], n: f64) -> Vec<f64> {
    let mut o: Vec<f64> = Vec::with_capacity(v.len());
    for &x in v { o.push(o.last().map_or(x, |p| p + 2. / (n + 1.) * (x - p))); }
    o
}

impl S {
    fn new(o: &[f64], h: &[f64], l: &[f64], c: &[f64]) -> S {
        let n = c.len();
        let neg = |v: &[f64]| v.iter().map(|q| -q).collect::<Vec<_>>();
        let x = [V { d: 1., o: o.to_vec(), h: h.to_vec(), l: l.to_vec(), c: c.to_vec() }, V { d: -1., o: neg(o), h: neg(l), l: neg(h), c: neg(c) }];
        let r: Vec<f64> = (0..n).map(|i| h[i] - l[i]).collect();
        let ar = sma(&r, 10);
        let (mut tops, mut bots, mut top, mut b) = (vec![], vec![], true, 0);
        for i in 1..n {
            if top {
                if h[i] > h[b] { b = i; } else if l[i] < l[b] {
                    tops.push((i, b)); top = false;
                    b = (b + 1..=i).fold(b + 1, |m, k| if l[k] < l[m] { k } else { m });
                }
            } else if l[i] < l[b] { b = i; } else if h[i] > h[b] {
                bots.push((i, b)); top = true;
                b = (b + 1..=i).fold(b + 1, |m, k| if h[k] > h[m] { k } else { m });
            }
        }
        let mut raw = vec![0.; n];
        for i in 13..n {
            let lo = l[i - 13..=i].iter().fold(f64::MAX, |a, &q| a.min(q));
            let hi = h[i - 13..=i].iter().fold(f64::MIN, |a, &q| a.max(q));
            raw[i] = if hi > lo { 100. * (c[i] - lo) / (hi - lo) } else { 50. };
        }
        // slow stochastics: the raw value smoothed twice (p.172)
        let k1: Vec<f64> = (0..n).map(|i| if i >= 15 { avg(&raw, i, 3) } else { 50. }).collect();
        let k = (0..n).map(|i| if i >= 17 { avg(&k1, i, 3) } else { 50. }).collect();
        let (mut rsi, mut up, mut dn) = (vec![50.; n], 0., 0.);
        for i in 1..n {
            let (g, q) = ((c[i] - c[i - 1]).max(0.), (c[i - 1] - c[i]).max(0.));
            if i <= 14 { up += g / 14.; dn += q / 14.; } else { up = (up * 13. + g) / 14.; dn = (dn * 13. + q) / 14.; }
            if i >= 14 { rsi[i] = if up + dn > 0. { 100. * up / (up + dn) } else { 50. }; }
        }
        let md: Vec<f64> = ema(c, 12.).iter().zip(ema(c, 26.)).map(|(a, b)| a - b).collect();
        let sg = ema(&md, 9.);
        let bb = (0..n).map(|i| if i < 19 { (0., 0.) } else {
            let m = avg(c, i, 20);
            (m, (c[i - 19..=i].iter().map(|q| (q - m).powi(2)).sum::<f64>() / 20.).sqrt())
        }).collect();
        S { trigger: 0, x, h: h.to_vec(), l: l.to_vec(), c: c.to_vec(), r, ar, tops, bots, m10: sma(c, 10), k, rsi, md, sg, a20: sma(c, 20), a200: sma(c, 200), bb }
    }
    /// The last `keep` pivots confirmed by bar i, oldest first. up = tops.
    fn pivots(&self, up: bool, i: usize) -> Vec<usize> {
        let (v, keep) = if up { (&self.tops, 3) } else { (&self.bots, 4) };
        let n = v.partition_point(|p| p.0 <= i);
        v[n.saturating_sub(keep)..n].iter().map(|p| p.1).collect()
    }
    fn wide(&self, i: usize) -> bool { self.r[i] > self.ar[i - 1] }
}

#[derive(Clone, Copy, PartialEq)]
enum Kind { Close, Stop, Limit }
/// Stop rule, resolved on the entry bar j at entry price e.
#[derive(Clone, Copy)]
enum St { None, Fixed(f64), BarEnd(f64), EntryRange, Dist(f64), AvgRange, Dollar }
#[derive(Clone, Copy)]
struct Sig { d: f64, kind: Kind, px: f64, win: usize, st: St, tg: Option<f64> }
fn at_close(d: f64, st: St, tg: Option<f64>) -> Option<Sig> { Some(Sig { d, kind: Kind::Close, px: 0., win: 0, st, tg }) }

fn stop_at(s: &S, st: St, d: f64, j: usize, e: f64) -> Option<f64> {
    Some(match st {
        St::None => return None,
        St::Fixed(p) => p,
        // k entry-bar ranges beyond the entry bar's own low (high for shorts)
        St::BarEnd(k) => if d > 0. { s.l[j] - k * s.r[j] } else { s.h[j] + k * s.r[j] },
        St::EntryRange => e - d * s.r[j],
        St::Dist(x) => e - d * x,
        St::AvgRange => e - d * s.ar[j - 1],
        St::Dollar => e * (1. - d * 1500. / 250000.),
    })
}

fn prev_outside(s: &S, k: usize) -> usize {
    let mut j = k - 1;
    while j > 0 && s.h[j] <= s.h[j - 1] && s.l[j] >= s.l[j - 1] { j -= 1; }
    j
}

fn signal(id: &str, s: &S, i: usize) -> Option<Sig> {
    let cross = |a: &[f64], b: &[f64]| {
        if a[i] > b[i] && a[i - 1] <= b[i - 1] { at_close(1., St::None, None) } else if a[i] < b[i] && a[i - 1] >= b[i - 1] { at_close(-1., St::None, None) } else { None }
    };
    let (r, ar) = (&s.r, &s.ar);
    match id {
        "putg_keltner_modified" => for v in &s.x {
            let d = v.d;
            let low = avg(&v.l, i, 3); // in this side's coordinates
            let m = d * s.m10[i]; // displaced one bar: this is the value plotted on the order's bar
            if m > d * s.m10[i - 1] && low < m && v.c[i] > low {
                return Some(Sig { d, kind: Kind::Limit, px: d * low, win: 1, st: St::EntryRange, tg: Some(d * avg(&v.h, i, 3)) });
            }
        },
        "putg_bollinger_a" => {
            let (m, sd) = s.bb[i];
            let (lo, hi) = (m - 2. * sd, m + 2. * sd);
            let (d, px) = if s.c[i] - lo < hi - s.c[i] { (1., lo) } else { (-1., hi) };
            return Some(Sig { d, kind: Kind::Limit, px, win: 1, st: St::Dollar, tg: None });
        }
        "putg_stochastic" => {
            if s.k[i - 1] <= 30. && s.k[i] > 30. { return at_close(1., St::None, None); }
            if s.k[i - 1] >= 70. && s.k[i] < 70. { return at_close(-1., St::None, None); }
        }
        "putg_rsi_test" => {
            if s.rsi[i - 1] >= 70. && s.rsi[i] < 70. { return at_close(1., St::None, None); }
            if s.rsi[i - 1] <= 30. && s.rsi[i] > 30. { return at_close(-1., St::None, None); }
        }
        "putg_macd_test" => return cross(&s.md, &s.sg),
        "lotso_ma_20_200" => return cross(&s.a20, &s.a200),
        "putg_three_bar_thrust" => {
            if s.h[i] <= s.h[i - 1] && s.l[i] >= s.l[i - 1] { return None; }
            let b2 = prev_outside(s, i);
            let b1 = prev_outside(s, b2);
            let b0 = prev_outside(s, b1);
            let mid = |b: usize| Some((s.h[b] + s.l[b]) / 2.);
            let up = |v: &V, k: usize, p: usize| v.h[k] > v.h[p] && v.c[k] > v.c[p] && v.c[k] > v.o[k];
            for v in &s.x {
                if v.h[i] > v.h[b2] && v.c[i] < v.o[i] && up(v, b2, b1) && up(v, b1, b0) { return at_close(-v.d, St::Dist(r[b1]), mid(b1)); }
            }
            let (b1, b0) = (b2, b1);
            for v in &s.x {
                if up(v, i, b1) && up(v, b1, b0) {
                    return Some(Sig { d: -v.d, kind: Kind::Limit, px: v.d * (v.h[b1] + 0.5 * r[b1]), win: 1, st: St::Dist(r[b1]), tg: mid(b1) });
                }
            }
        }
        _ => for v in &s.x {
            let (d, o, h, l, c) = (v.d, &v.o, &v.h, &v.l, &v.c);
            let (tops, bots) = (d > 0., d < 0.); // which pivot list is this side's high / low
            let max = |a: usize, b: usize| h[a..b].iter().fold(f64::MIN, |m, &q| m.max(q));
            let min = |a: usize, b: usize| l[a..b].iter().fold(f64::MAX, |m, &q| m.min(q));
            match id {
                "putg_spring" => for b in (i - 4..i).rev() {
                    let Some(&p) = s.pivots(bots, b - 1).iter().filter(|&&p| l[p] > l[b]).last() else { continue };
                    if p + 1 < b && min(p + 1, b) < l[p] { continue; }
                    let rally = if p + 1 < b { max(p + 1, b) } else { h[p] };
                    if rally - l[p] < 2. * ar[b - 1] { continue; }
                    let bar = |k: usize| c[k] > c[k - 1].max(c[k - 2]) && r[k] > r[k - 1].max(r[k - 2]) && c[k] > o[k] && c[k] > (h[k] + l[k]) / 2.;
                    let bar = |k: usize| match s.trigger {
                        1 => c[k] > o[k] && c[k - 1] < o[k - 1] && c[k] >= o[k - 1] && o[k] <= c[k - 1],
                        2 => r[k] > 0. && (c[k] - o[k]).abs() <= 0.1 * r[k],
                        _ => bar(k),
                    };
                    if !bar(i) || (b + 1..i).any(bar) { continue; }
                    let tg = s.pivots(tops, b - 1).last().map(|&t| d * h[t]);
                    return Some(Sig { d, kind: Kind::Stop, px: d * h[i], win: 3, st: St::BarEnd(0.5), tg });
                },
                "putg_trend_confirmed" => {
                    if c[i] <= h[i - 1] { continue; }
                    for a in (i.saturating_sub(16).max(2) + 1..=i - 3).rev() {
                        if l[a] >= l[a - 1] { continue; }
                        let Some(st) = (a + 1..a + 4).find(|&k| k < i && h[k] > h[a]) else { continue };
                        let done = (st..(st + 4).min(i - 1)).any(|u| {
                            if c[u] <= o[u] { return false; }
                            let Some(p) = (u + 1..u + 4).find(|&k| k < i && l[k] < l[u]) else { return false };
                            i - p <= 3 && min(a + 1, i) > l[a] && !(p + 1..i).any(|k| c[k] > h[k - 1])
                        });
                        if !done { continue; }
                        let t = max(a, i);
                        let tg = t + 0.5 * (t - l[a]);
                        if tg <= c[i] { continue; }
                        return at_close(d, St::BarEnd(1.), Some(d * tg));
                    }
                }
                "putg_tl4c" => {
                    let (t, b) = (s.pivots(tops, i - 1), s.pivots(bots, i - 1));
                    if t.len() < 2 || b.len() < 2 || c[i] <= c[i - 50] { continue; }
                    let (h1, h2) = (t[t.len() - 2], t[t.len() - 1]);
                    let line = |k: usize| h[h2] + (h[h2] - h[h1]) / (h2 - h1) as f64 * (k - h2) as f64;
                    let lows: Vec<usize> = b.iter().copied().filter(|&p| i - p <= 20).collect();
                    if lows.len() < 2 || l[lows[lows.len() - 1]] < l[lows[lows.len() - 2]] { continue; }
                    if c[i] > o[i] && c[i] > max_of(&c[i - 4..i]) && r[i] > ar[i - 1] && c[i] > line(i) && c[i - 1] <= line(i - 1) {
                        let st = l[b[b.len() - 1]];
                        if c[i] <= st { continue; }
                        return at_close(d, St::Fixed(d * st), None);
                    }
                }
                "putg_narrow_after_demand" => {
                    let strong = (i - 9..i).any(|k| s.wide(k) && c[k] > c[k - 1].max(c[k - 2]) && c[k] > o[k]);
                    let top = (i - 9..=i).fold(i - 9, |m, k| if h[k] >= h[m] { k } else { m });
                    if strong && d * s.m10[i] > d * s.m10[i - 1] && i > top && i - top <= 3 && r[i] < ar[i] {
                        return Some(Sig { d, kind: Kind::Stop, px: d * h[i], win: 1, st: St::Fixed(d * l[i]), tg: None });
                    }
                }
                "putg_pattern_gap" => if l[i] > c[i - 1] && r[i] > r[i - 1].max(r[i - 2]) && c[i] > o[i] && c[i] > c[i - 1].max(c[i - 2]) {
                    return at_close(d, St::Fixed(s.c[i - 1]), None);
                },
                "putg_l_formation" => {
                    let t = i - 3;
                    if r[t] > 1.5 * ar[t - 1] && c[t] > o[t] && (t + 1..=i).all(|k| r[k] < r[t]) && r[i] < r[t + 1] && min(t + 1, i + 1) > (h[t] + l[t]) / 2. && c[i] > o[i] {
                        let tg = h[t] + 0.5 * r[t];
                        if tg <= c[i] { continue; }
                        return at_close(d, St::BarEnd(1.), Some(d * tg));
                    }
                }
                "putg_yum_yum" => {
                    let Some(&p) = s.pivots(tops, i - 1).last() else { continue };
                    let first = p + 1 >= i || max(p + 1, i) <= h[p];
                    if h[i] > h[p] && first && r[i] > ar[i - 1] && c[i] > o[i] && c[i] >= h[i] - 0.25 * r[i] {
                        return Some(Sig { d, kind: Kind::Stop, px: d * h[i], win: 3, st: St::Fixed(d * l[i]), tg: None });
                    }
                }
                "putg_two_day_flip" => if s.wide(i - 1) && c[i - 1] > o[i - 1] && c[i - 1] >= (h[i - 1] + l[i - 1]) / 2. && o[i] < c[i - 1] && c[i] < o[i] && s.wide(i) {
                    return at_close(-d, St::None, None);
                },
                "putg_counter_rally" => if c[i] < c[i - 50] && h[i] > h[i - 1] && h[i - 1] > h[i - 2] && c[i] > c[i - 1] && c[i - 1] > c[i - 2] && !(c[i - 2] > c[i - 3] && h[i - 2] > h[i - 3]) {
                    return Some(Sig { d: -d, kind: Kind::Limit, px: d * h[i], win: 1, st: St::AvgRange, tg: None });
                },
                _ => {}
            }
        },
    }
    None
}

fn max_of(v: &[f64]) -> f64 { v.iter().fold(f64::MIN, |m, &q| m.max(q)) }

struct Pos { d: f64, ei: usize, e: f64, st: Option<f64>, tg: Option<f64>, kind: &'static str, went: bool }
enum Out { Stay, Leave(&'static str), Move(f64) }

/// The rule's own exit at the close of bar i.
fn leave(id: &str, s: &S, i: usize, p: &mut Pos) -> Out {
    let v = &s.x[if p.d > 0. { 0 } else { 1 }];
    // the entry bar's high taken out: stop to the entry bar's low (this side's coordinates)
    let to_entry_bar = |under: f64| if max_of(&v.h[p.ei + 1..=i]) > v.h[p.ei] && p.st.is_some_and(|st| p.d * st < under) { Out::Move(p.d * under) } else { Out::Stay };
    let after = |n: usize| if i - p.ei >= n { Out::Leave("time") } else { Out::Stay };
    match id {
        "putg_pattern_gap" => after(2),
        "putg_two_day_flip" | "putg_counter_rally" => after(3),
        "putg_yum_yum" => after(10),
        "putg_trend_confirmed" => match s.pivots(p.d < 0., i).last() {
            Some(&q) if v.c[i] < v.l[q] && v.c[i - 1] < v.l[q] && v.c[i] < v.o[i] => Out::Leave("two closes below the pivot"),
            _ => Out::Stay,
        },
        "putg_tl4c" => {
            if s.r[i] > s.ar[i - 1] && v.c[i] < v.o[i] && v.c[i] < v.c[i - 1] { return Out::Leave("wide reversal"); }
            let under = v.l[p.ei]; // this side's coordinates
            if max_of(&v.h[p.ei + 1..=i]) > v.h[p.ei] + 0.5 * s.r[p.ei] && p.st.is_some_and(|st| p.d * st < under) { Out::Move(p.d * under) } else { Out::Stay }
        }
        "putg_keltner_modified" => if p.d * (s.m10[i - 1] - s.m10[i - 2]) < 0. { Out::Leave("trend turned") } else { to_entry_bar(v.l[p.ei]) },
        // p.124: the stop moves to the third day's high (for a short) once that bar's low is penetrated
        "putg_three_bar_thrust" => to_entry_bar(v.l[p.ei]),
        "putg_narrow_after_demand" => {
            let q = if p.d > 0. { s.l[i - 2..=i].iter().fold(f64::MAX, |m, &x| m.min(x)) } else { max_of(&s.h[i - 2..=i]) };
            if p.st.map_or(true, |st| p.d * (q - st) > 0.) { Out::Move(q) } else { Out::Stay }
        }
        // p.217: price goes through the average, then comes back through it
        "putg_bollinger_a" => {
            let m = p.d * s.bb[i - 1].0;
            if !p.went { p.went = v.h[i] > m; Out::Stay } else if v.l[i] <= m { Out::Leave("back through the average") } else { Out::Stay }
        }
        _ => Out::Stay,
    }
}

fn trade(p: &Pos, j: usize, px: f64, why: &str, open: bool) -> Trade {
    Trade { dir: p.d, legs: vec![Leg { i: p.ei, px: p.e, w: 1. }], exit_i: j, exit_px: px, reason: why.into(), entry_kind: p.kind, signal_i: j, open, exits: vec![] }
}

fn daily(id: &str, x: &Ctx, from: usize, to: usize, trigger: u8) -> Vec<Trade> {
    let mut s = S::new(&x.o, &x.h, &x.l, &x.c);
    s.trigger = trigger;
    let reverse = matches!(id, "putg_stochastic" | "putg_rsi_test" | "putg_macd_test" | "lotso_ma_20_200");
    let mut out = vec![];
    let mut pos: Option<Pos> = None;
    let mut pend: Option<(Sig, usize)> = None; // order and its last bar
    let mut stopped = [false; 2]; // Keltner (p.119): no re-entry on a stopped side until price is back over an average
    for i in from.max(200)..=to {
        let o = x.o[i];
        if let Some(mut p) = pos.take() {
            let (worse, better) = if p.d > 0. { (x.l[i], x.h[i]) } else { (x.h[i], x.l[i]) };
            let mut done = None;
            if let Some(st) = p.st.filter(|st| p.d * (worse - st) <= 0.) {
                done = Some((if p.d * (o - st) <= 0. { o } else { st }, "stop"));
            } else if let Some(tg) = p.tg.filter(|tg| p.d * (better - tg) >= 0.) {
                done = Some((if p.d * (o - tg) >= 0. { o } else { tg }, "target"));
            } else {
                match leave(id, &s, i, &mut p) {
                    Out::Leave(why) => done = Some((x.c[i], why)),
                    Out::Move(st) => p.st = Some(st),
                    Out::Stay => {}
                }
            }
            if id == "putg_keltner_modified" && done.is_some_and(|q| q.1 == "stop") { stopped[usize::from(p.d < 0.)] = true; }
            match done { Some((px, why)) => out.push(trade(&p, i, px, why, false)), None => pos = Some(p) }
        }
        if pos.is_none() {
            if let Some((g, last)) = pend {
                let up = (g.kind == Kind::Stop) == (g.d > 0.); // the order fills from below
                if if up { x.h[i] >= g.px } else { x.l[i] <= g.px } {
                    let e = if if up { o > g.px } else { o < g.px } { o } else { g.px };
                    pos = Some(Pos { d: g.d, ei: i, e, st: stop_at(&s, g.st, g.d, i, e), tg: g.tg, kind: if g.kind == Kind::Stop { "stop" } else { "limit" }, went: false });
                    pend = None;
                } else if i >= last { pend = None; }
            }
        }
        for (k, v) in s.x.iter().enumerate() {
            if stopped[k] && (v.c[i] > avg(&v.c, i, 3) || v.c[i] > v.d * s.m10[i]) { stopped[k] = false; }
        }
        if let Some(g) = signal(id, &s, i).filter(|g| !stopped[usize::from(g.d < 0.)]) {
            if reverse && pos.as_ref().is_some_and(|p| p.d != g.d) {
                if let Some(p) = pos.take() { out.push(trade(&p, i, x.c[i], "reverse", false)); }
            }
            if pos.is_none() {
                if g.kind == Kind::Close {
                    let e = x.c[i];
                    pos = Some(Pos { d: g.d, ei: i, e, st: stop_at(&s, g.st, g.d, i, e), tg: g.tg, kind: "close", went: false });
                    pend = None;
                } else {
                    pend = Some((g, i + g.win));
                }
            }
        }
    }
    if let Some(p) = pos { out.push(trade(&p, to, x.c[to], "open", true)); }
    out
}

/// One minute session for side d (mirrored prices for shorts).
fn mirror(m: &[Bar1], d: f64) -> Vec<Bar1> {
    m.iter().map(|z| if d > 0. { *z } else { Bar1 { m: z.m, o: -z.o, h: -z.l, l: -z.h, c: -z.c } }).collect()
}
/// (first minute after noon over the morning high, fill, stop)
fn tails(b: &[Bar1], d: f64, ar: f64, trend: f64) -> Option<(usize, f64, f64)> {
    if d * trend <= 0. { return None; }
    let am: Vec<&Bar1> = b.iter().take_while(|z| z.m < 720).collect();
    let o = am.first()?.o;
    let top = am.iter().fold(f64::MIN, |m, z| m.max(z.h));
    let bot = am.iter().fold(f64::MAX, |m, z| m.min(z.l));
    let dip = o - bot;
    if !(dip > 0. && dip < 0.5 * ar && dip < top - o && am[am.len() - 1].c < o) { return None; }
    let mut low = bot;
    for (k, z) in b.iter().enumerate().skip(am.len()) {
        if z.h > top { return Some((k, z.o.max(top), low - 0.05)); }
        low = low.min(z.l);
    }
    None
}
/// (first minute back over the open after taking out the prior low `pl`, fill, stop)
fn clear(b: &[Bar1], ar: f64, pl: f64) -> Option<(usize, f64, f64)> {
    let o = b.first()?.o;
    if o <= pl { return None; }
    let (mut low, mut broke) = (o, false);
    for (k, z) in b.iter().enumerate() {
        if broke && z.h > o { return Some((k, z.o.max(o), low)); }
        low = low.min(z.l);
        if low < pl - 0.5 * ar { return None; }
        broke = broke || low < pl;
    }
    None
}

/// `past`: (high, low, close) of at least 51 earlier sessions, oldest first.
fn minute_day(id: &str, m: &[Bar1], past: &[(f64, f64, f64)], i: usize) -> Option<Trade> {
    let n = past.len();
    if n < 51 { return None; }
    let ar = past[n - 10..].iter().map(|q| q.0 - q.1).sum::<f64>() / 10.;
    let mut hit: Option<(usize, f64, f64, f64)> = None; // minute, side, fill, stop
    for d in [1., -1.] {
        let b = mirror(m, d);
        let h = if id == "putg_morning_tails" { tails(&b, d, ar, past[n - 1].2 - past[n - 51].2) } else { clear(&b, ar, if d > 0. { past[n - 1].1 } else { -past[n - 1].0 }) };
        if let Some((k, e, st)) = h { if hit.map_or(true, |q| k < q.0) { hit = Some((k, d, e, st)); } }
    }
    let (k, d, e, stop) = hit?;
    let b = mirror(m, d);
    let (mut px, mut why) = (b[b.len() - 1].c, "square-off");
    for z in &b[k + 1..] { if z.l <= stop { px = z.o.min(stop); why = "stop"; break; } }
    Some(day_trade(d, i, d * e, i, d * px, why, "stop", false))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if DAILY.contains(&id) { return Some(daily(id, x, from, to, p.get("trigger").map_or(0, |v| v.round() as u8))); }
    if !MINUTE.contains(&id) { return None; }
    let mut out = vec![];
    if x.minutes.is_none() { return Some(out); }
    let mut past = vec![];
    // earlier sessions give the average range and the 50-day trend
    for i in from.saturating_sub(80)..=to {
        let Some(mut m) = crate::intraday_w2b::day(x, i) else { continue };
        m.retain(|z| (570..960).contains(&z.m));
        if m.is_empty() { continue; }
        if i >= from { out.extend(minute_day(id, &m, &past, i)); }
        past.push((m.iter().fold(f64::MIN, |a, z| a.max(z.h)), m.iter().fold(f64::MAX, |a, z| a.min(z.l)), m[m.len() - 1].c));
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pivots_and_the_clear_out() {
        let h = [10., 11., 12., 11.5, 11., 11.8];
        let l = [9., 10., 11., 10.5, 10., 10.9];
        let c = [9.5, 10.5, 11.5, 11., 10.5, 11.7];
        let s = S::new(&c, &h, &l, &c);
        assert_eq!((s.pivots(true, 5), s.pivots(false, 5)), (vec![2], vec![4]));
        let b = |m, o, h, l, c| Bar1 { m, o, h, l, c };
        let day = [b(570, 100., 100.1, 99.4, 99.5), b(571, 99.5, 100.2, 99.5, 100.2)];
        assert_eq!(clear(&day, 2., 99.6), Some((1, 100., 99.4)));
        assert_eq!(clear(&day, 0.2, 99.6), None);
    }
}
