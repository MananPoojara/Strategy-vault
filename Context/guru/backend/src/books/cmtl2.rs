//! The Market Technicians Association, 'CMT Level II: Theory and Analysis' (2016), Ch.10 'Trading Systems', p.333 (PDF p.333): Woodshedder's long-term indicator, the 'ROC method'.
//! Buy when the 5-day ROC is below the 252-day ROC for two consecutive days; exit the long when the 5-day ROC is above the 252-day ROC for two consecutive days.
//! Also the Ch.14 single indicators of R4 #1022. Book id `cmtl2`. Lane K1 (catalogue-1214, D041908). Independent reference authors/conv-1123/K1/cat1214/cmtl2_ref.py.
use super::apwms::NYSE_AD;
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "cmtl2";
const ID: &str = "cmtl2_roc_woodshedder";

// ---- R4 #1022: Ch.14 "Fab Five" single indicators (PDF pp.547-608) ----
const SD: &str = "cmtl2_supply_demand_volume";
const EY: &str = "cmtl2_earnings_yield_rates";
const BAA: &str = "cmtl2_baa_yield_roc";
const T10: &str = "cmtl2_t10_regression";
const RES: &str = "cmtl2_free_reserves";
const ADV: &str = "cmtl2_adv_volume_brackets";
const VIX: &str = "cmtl2_vix_brackets";
const ZW: &str = "cmtl2_zweig_bond_model";
pub const CARDS: [&str; 8] = [SD, EY, BAA, T10, RES, ADV, VIX, ZW];
pub const BASIS: &str = "CMT Level II, Ch.14 (PDF pp.547-608): market-timing indicators the book plots against the S&P 500; run on SPX and SPY with US data, a declared adaptation (R4 #1022); UNVERIFIED";
const NYSE_VOL: &[&str] = &["NYSE_ADV_DEC.AdvVolume", "NYSE_ADV_DEC.DecVolume"];

// ---- R4 #1027 (lane K4): four trading rules of other chapters; signals on the close, filled at the next open ----
const DI: &str = "cmtl2_divergence_index";
const ADR: &str = "cmtl2_ad_ratio_fade";
const TIME: &str = "cmtl2_80day_rsi_timing";
const VOL: &str = "cmtl2_volume_confirmed_trend";
// R4 #1032: two more entries on the 80-day trend of TIME (p.1359-1362)
const AVG: &str = "cmtl2_80day_average_in";
const WAIT: &str = "cmtl2_80day_better_price";
pub const RULES_1027: [&str; 6] = [DI, ADR, TIME, VOL, AVG, WAIT];
const NYSE_ISSUES: &[&str] = &["NYSE_ADV_DEC.Advances", "NYSE_ADV_DEC.Declines"];

fn sd(w: &[f64]) -> f64 {
    let m = w.iter().sum::<f64>() / w.len() as f64;
    (w.iter().map(|a| (a - m) * (a - m)).sum::<f64>() / w.len() as f64).sqrt()
}

/// p.374-375: DI = (fast - slow average) / sd(daily price change, slow)^2; band = factor x sd(DI, slow).
fn divergence(c: &[f64], fast: usize, slow: usize, factor: f64) -> Vec<i8> {
    let (f, m) = (crate::connors::sma(c, fast), crate::connors::sma(c, slow));
    let diff: Vec<f64> = (0..c.len()).map(|i| if i == 0 { f64::NAN } else { c[i] - c[i - 1] }).collect();
    let di: Vec<f64> = (0..c.len()).map(|i| if i < slow { f64::NAN } else { (f[i] - m[i]) / sd(&diff[i + 1 - slow..=i]).powi(2) }).collect();
    let mut pos = 0i8;
    (0..c.len()).map(|i| {
        if i + 1 < slow * 2 || !di[i].is_finite() { return 0; }
        if (pos == 1 && di[i] >= 0.) || (pos == -1 && di[i] <= 0.) { pos = 0; }
        let band = factor * sd(&di[i + 1 - slow..=i]);
        if pos == 0 && di[i] < -band && m[i] > m[i - 1] { pos = 1; }
        if pos == 0 && di[i] > band && m[i] < m[i - 1] { pos = -1; }
        pos
    }).collect()
}

/// Direction of the n-day average: +1 rising, -1 falling; unchanged keeps the last one, 0 before the first.
fn direction(c: &[f64], n: usize) -> Vec<i8> {
    let m = crate::connors::sma(c, n);
    let mut d = 0i8;
    (0..c.len()).map(|i| {
        if i > 0 && m[i] > m[i - 1] { d = 1; } else if i > 0 && m[i] < m[i - 1] { d = -1; }
        d
    }).collect()
}

/// p.519: short above `hi`, long below `lo`, held to the opposite signal (`days` > 0: out after that many sessions).
fn ad_fade(adv: &[f64], dec: &[f64], hi: f64, lo: f64, days: usize) -> Vec<i8> {
    let (mut pos, mut age) = (0i8, 0usize);
    adv.iter().zip(dec).map(|(a, d)| {
        let r = a / d;
        age += 1;
        if days > 0 && age >= days { pos = 0; }
        if r > hi { pos = -1; age = 0; } else if r < lo { pos = 1; age = 0; }
        pos
    }).collect()
}

/// R4 #1032: the shared 80-day trend: +1 close above its n-day simple average, -1 below; equal keeps the last side.
fn side(c: &[f64], n: usize) -> Vec<i8> {
    let m = crate::connors::sma(c, n);
    let mut d = 0i8;
    (0..c.len()).map(|i| {
        if c[i] > m[i] { d = 1; } else if c[i] < m[i] { d = -1; }
        d
    }).collect()
}

/// The first bar after `s` (up to `to`) on whose close the trend is no longer that of `s`.
fn turn(dir: &[i8], s: usize, to: usize) -> Option<usize> { (s + 1..=to).find(|&i| dir[i] != dir[s]) }

/// Close a position of signal `s`: at the open after the turn, else marked at the last close.
fn leave(x: &Ctx, dir: &[i8], s: usize, to: usize, legs: Vec<Leg>, kind: &'static str, why: &str) -> Trade {
    let t = turn(dir, s, to).filter(|&t| t < to);
    let (exit_i, exit_px, signal_i) = t.map_or((to, x.c[to], to), |t| (t + 1, x.o[t + 1], t));
    let reason = if t.is_some() { why.into() } else { "open".into() };
    Trade { dir: dir[s] as f64, legs, exit_i, exit_px, reason, entry_kind: kind, signal_i, open: t.is_none(), exits: vec![] }
}

/// p.1359: five fifths, the first after the signal, then every `every` days; no further part once the trend has turned.
fn average_in(x: &Ctx, dir: &[i8], from: usize, to: usize, every: usize) -> Vec<Trade> {
    (from.max(1)..to).filter(|&s| dir[s] != 0 && dir[s] != dir[s - 1]).map(|s| {
        let last = turn(dir, s, to).unwrap_or(to);
        let legs = (0..5).map(|k| s + 1 + k * every).filter(|&f| f <= last && f <= to).map(|f| Leg { i: f, px: x.o[f], w: 0.2 }).collect();
        leave(x, dir, s, to, legs, "open", "80-day trend turned (position averaged in)")
    }).collect()
}

/// p.1361-1362: within five days of the signal, in at a price better than the signal close by `by`, else at the fifth
/// day's close; no trade if the trend turns before either.
fn better_price(x: &Ctx, dir: &[i8], from: usize, to: usize, by: f64) -> Vec<Trade> {
    (from.max(1)..to).filter(|&s| dir[s] != 0 && dir[s] != dir[s - 1]).filter_map(|s| {
        let d = dir[s] as f64;
        let level = x.c[s] - d * by;
        for f in s + 1..=(s + 5).min(to) {
            let reached = if d > 0. { x.l[f] <= level + 1e-9 } else { x.h[f] >= level - 1e-9 };
            if reached {
                let px = if d > 0. { x.o[f].min(level) } else { x.o[f].max(level) };
                // the fill day's own close may already have turned the trend: leave at the next open
                return Some(leave(x, dir, s, to, vec![Leg { i: f, px, w: 1. }], "limit", "80-day trend turned"));
            }
            if dir[f] != dir[s] { return None; }
            if f == s + 5 { return Some(leave(x, dir, s, to, vec![Leg { i: f, px: x.c[f], w: 1. }], "close", "80-day trend turned")); }
        }
        None
    }).collect()
}

/// p.1363: flat when the trend turns; in on the first RSI extreme against it, at the latest `window` sessions after the turn.
fn timed(dir: &[i8], rsi: &[f64], low: f64, window: usize) -> Vec<i8> {
    let (mut pos, mut turn) = (0i8, 0usize);
    (0..dir.len()).map(|i| {
        let d = dir[i];
        if i > 0 && d != dir[i - 1] { pos = 0; turn = i; }
        if pos == 0 && d != 0 && ((d > 0 && rsi[i] < low) || (d < 0 && rsi[i] > 100. - low) || i - turn >= window) { pos = d; }
        pos
    }).collect()
}

/// p.476-477: the position moves to the trend's side only on a day whose volume beats the average of the `n` days before it.
fn confirmed(dir: &[i8], vol: &[f64], n: usize, above: f64) -> Vec<i8> {
    let mut pos = 0i8;
    (0..dir.len()).map(|i| {
        if i >= n && dir[i] != pos && vol[i] > (1. + above) * vol[i - n..i].iter().sum::<f64>() / n as f64 { pos = dir[i]; }
        pos
    }).collect()
}

/// +1 above mean + k standard deviations of the last `n` values (this one included), -1 below mean - k, else 0.
fn brackets(v: &[f64], n: usize, k: f64) -> Vec<i8> {
    (0..v.len()).map(|i| {
        if i + 1 < n { return 0; }
        let w = &v[i + 1 - n..=i];
        let m = w.iter().sum::<f64>() / n as f64;
        let sd = (w.iter().map(|a| (a - m) * (a - m)).sum::<f64>() / n as f64).sqrt();
        if v[i] > m + k * sd { 1 } else if v[i] < m - k * sd { -1 } else { 0 }
    }).collect()
}

/// Contrary reading of two printed z-score lines: -1 above the upper bracket (`up` SD), +1 below the lower one (`down` SD), else 0.
fn contrary(v: &[f64], n: usize, up: f64, down: f64) -> Vec<i8> {
    brackets(v, n, up).into_iter().zip(brackets(v, n, down)).map(|(a, b)| if a == 1 { -1 } else if b == -1 { 1 } else { 0 }).collect()
}

/// Percent difference of each value from the end point of the straight line fitted to the last `n` values (Figure 14.23).
fn off_line(v: &[f64], n: usize) -> Vec<f64> {
    let (xm, nf) = ((n as f64 - 1.0) / 2.0, n as f64);
    let sxx: f64 = (0..n).map(|j| (j as f64 - xm) * (j as f64 - xm)).sum();
    (0..v.len()).map(|i| {
        if i + 1 < n { return f64::NAN; }
        let w = &v[i + 1 - n..=i];
        let ym = w.iter().sum::<f64>() / nf;
        let b = w.iter().enumerate().map(|(j, y)| (j as f64 - xm) * (y - ym)).sum::<f64>() / sxx;
        100.0 * (v[i] / (ym + b * (n as f64 - 1.0 - xm)) - 1.0)
    }).collect()
}

/// Monthly series (month-end dates): the values of the months that ended strictly before `date`, the newest last.
/// None when fewer than `n` are held or the newest is more than 45 days old (the series has ended).
fn months(m: &std::collections::BTreeMap<String, f64>, date: &str, n: usize) -> Option<Vec<f64>> {
    let mut it = m.range(..date.to_string()).rev().peekable();
    if crate::release::days(date) - crate::release::days(it.peek()?.0) > 45 { return None; }
    let v: Vec<f64> = it.take(n).map(|a| *a.1).collect();
    (v.len() == n).then(|| v.into_iter().rev().collect())
}

/// R4 #1077: cut date for month m-2 (the publication day of the reserves is not proven).
fn two_back(date: &str) -> String {
    let (y, m): (i32, u32) = (date[..4].parse().unwrap_or(0), date[5..7].parse().unwrap_or(1));
    if m == 1 { format!("{}-12-01", y - 1) } else { format!("{y}-{:02}-01", m - 1) }
}

/// R4 #372: month m-1 is known from the 2nd trading day of month m, so the first one looks up as of the bar before.
fn cut<'a>(prev: &'a str, date: &'a str) -> &'a str { if prev.get(..7) == date.get(..7) { date } else { prev } }

/// `state` over the rows where every column is finite; a gap of up to five bars keeps the last state, a longer one is flat.
fn daily(cols: &[&[f64]], state: impl FnOnce(&[Vec<f64>]) -> Vec<i8>) -> Vec<i8> {
    let own = super::own_rows(cols, None, |c| state(c).into_iter().map(Some).collect());
    let (mut last, mut gap) = (0i8, 0usize);
    own.into_iter().map(|s| match s {
        Some(s) => { last = s; gap = 0; s }
        None => { gap += 1; if gap <= 5 { last } else { 0 } }
    }).collect()
}

/// Weekly indicator: `value` at each week's last bar (NaN = not known), `state` over the known weeks; held until the next one.
fn weekly(x: &Ctx, to: usize, value: impl Fn(usize) -> f64, state: impl FnOnce(&[f64]) -> Vec<i8>) -> Vec<i8> {
    let we: Vec<usize> = crate::books::swsp::week_ends(x).into_iter().filter(|&i| i <= to).collect();
    let v: Vec<f64> = we.iter().map(|&i| value(i)).collect();
    let first = v.iter().position(|a| a.is_finite()).unwrap_or(v.len());
    let last = v.iter().rposition(|a| a.is_finite()).map_or(first, |k| k + 1);
    // a blank week inside the data repeats the week before it; after the series ends the card is flat
    let mut filled = v[first..last].to_vec();
    for k in 1..filled.len() { if !filled[k].is_finite() { filled[k] = filled[k - 1]; } }
    let s = state(&filled);
    let mut tgt = vec![0i8; x.c.len()];
    for (k, &i) in we.iter().enumerate() {
        let now = if k >= first && k < last { s[k - first] } else { 0 };
        let end = we.get(k + 1).copied().unwrap_or(to + 1);
        tgt[i..end].iter_mut().for_each(|t| *t = now);
    }
    tgt
}

fn targets(id: &str, x: &Ctx, to: usize, p: &Params) -> Option<(Vec<i8>, &'static str)> {
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let len = |k: &str, d: f64| g(k, d).round().max(2.0) as usize;
    Some(match id {
        SD => {
            let n = len("days", 30.);
            let (up, down) = (x.series(NYSE_VOL[0])?, x.series(NYSE_VOL[1])?);
            (daily(&[up, down], |c| (0..c[0].len()).map(|i| {
                if i + 1 < n { return 0; }
                let sum = |v: &[f64]| v[i + 1 - n..=i].iter().sum::<f64>();
                (sum(&c[0]) > sum(&c[1])) as i8
            }).collect()), "advancing volume summed above declining volume")
        }
        ADV => {
            let (n, hi, lo) = (len("days", 200.), g("upper", 0.8), g("lower", 1.));
            let (up, down) = (x.series(NYSE_VOL[0])?, x.series(NYSE_VOL[1])?);
            (daily(&[up, down], |c| {
                let pct: Vec<f64> = c[0].iter().zip(&c[1]).map(|(u, d)| 100.0 * u / (u + d)).collect();
                contrary(&pct, n, hi, lo)
            }), "advancing volume percent outside its bracket")
        }
        VIX => {
            let (n, hi, lo) = (len("days", 200.), g("upper", 1.3), g("lower", 1.));
            (daily(&[x.series("VIX.Close")?], |c| {
                // Figure 14.19: 1 / VIX, 3-day smoothing; the first two rows have no average
                let s: Vec<f64> = c[0].windows(3).map(|w| w.iter().map(|a| 1.0 / a).sum::<f64>() / 3.0).collect();
                let mut out = vec![0i8; c[0].len() - s.len()];
                out.extend(contrary(&s, n, hi, lo));
                out
            }), "inverted VIX outside its bracket")
        }
        EY => {
            let (n, k) = (len("weeks", 60.), g("width", 1.3));
            let (eps, bill, note) = (x.series("SHIL_EPS4Q")?, x.series("DTB3_PREV")?, x.series("DGS10_PREV")?);
            let baa = super::full_series("BAA_M")?;
            (weekly(x, to, |i| {
                let b = months(baa, cut(&x.r[i.saturating_sub(1)].date, &x.r[i].date), 1).map_or(f64::NAN, |v| v[0]);
                (100.0 * eps[i] / x.c[i]) / ((bill[i] + note[i] + b) / 3.0)
            }, |v| brackets(v, n, k)), "earnings yield against interest rates outside its bracket")
        }
        BAA => {
            let (n, buy, sell) = (len("weeks", 26.), g("buy", -3.), g("sell", 6.));
            let baa = super::full_series("BAA_M")?;
            (weekly(x, to, |i| months(baa, cut(&x.r[i.saturating_sub(1)].date, &x.r[i].date), 1).map_or(f64::NAN, |v| v[0]),
                |v| (0..v.len()).map(|i| {
                    if i < n { return 0; }
                    let r = 100.0 * (v[i] / v[i - n] - 1.0);
                    if r < buy { 1 } else if r > sell { -1 } else { 0 }
                }).collect()), "26-week change of the Baa yield")
        }
        T10 => {
            let (reg, n, k) = (len("line", 70.), len("weeks", 156.), g("width", 0.4));
            let note = x.series("DGS10_PREV")?;
            (weekly(x, to, |i| note[i], |v| {
                let d = off_line(v, reg);
                let from = (reg - 1).min(d.len());
                let mut s = vec![0i8; from];
                s.extend(brackets(&d[from..], n, k).into_iter().map(|a| -a));
                s
            }), "10-year yield against its regression line")
        }
        RES => {
            let (n, buy, sell) = (len("months", 12.), g("buy", 200.), g("sell", 180.));
            let (ex, bor) = (super::full_series("EXCRESNS_M")?, super::full_series("BORROW_M")?);
            // in $ million: excess reserves are held in $ billion, borrowings in $ million
            (weekly(x, to, |i| match (months(ex, &two_back(&x.r[i].date), n), months(bor, &two_back(&x.r[i].date), n)) {
                (Some(e), Some(b)) => {
                    let free: Vec<f64> = e.iter().zip(&b).map(|(e, b)| 1000.0 * e - b).collect();
                    free[n - 1] - free.iter().sum::<f64>() / n as f64
                }
                _ => f64::NAN,
            }, |v| v.iter().map(|&a| if a > buy { 1 } else if a < -sell { -1 } else { 0 }).collect()), "free reserves against their 52-week trend")
        }
        DI => (divergence(&x.c, len("fast", 10.), len("slow", 40.), g("factor", 1.)), "divergence index outside its band with the trend"),
        ADR => {
            let (hi, lo, days) = (g("upper", 2.), g("lower", 0.5), g("days", 0.).round().max(0.) as usize);
            let (adv, dec) = (x.series(NYSE_ISSUES[0])?, x.series(NYSE_ISSUES[1])?);
            (daily(&[adv, dec], |c| ad_fade(&c[0], &c[1], hi, lo, days)), "advance/decline ratio extreme, faded")
        }
        TIME => {
            let rsi = crate::connors::rsi(&x.c, len("rsi", 8.));
            (timed(&side(&x.c, len("trend", 80.)), &rsi, g("low", 30.), g("window", 5.).round().max(0.) as usize), "80-day trend, entry timed by RSI")
        }
        VOL => {
            let vol: Vec<f64> = x.r.iter().map(|r| r.volume.unwrap_or(0.)).collect();
            (confirmed(&direction(&x.c, len("trend", 20.)), &vol, len("days", 10.), g("above", 0.) / 100.), "20-day trend confirmed by volume")
        }
        _ => return None,
    })
}

const NOTE: &str = "[3 card-specific unstated choices] The text prints (p.333): 'Another classic method for trading the major index is Woodshedder's long-term indicator. The rules are: Buy when the 5-day ROC (rate-of-change) is below the 252-day ROC for two consecutive days. Exit the long when the 5-day ROC is above the 252-day ROC for two consecutive days. When there is no position, the system earns one-half of the cash 3-month T-bill rate.' Figure 10.4 compares it with the Golden Cross on SPY from 15 April 1994 to September 2011 (no costs) and the text prints an annualized volatility of 14.1% (Golden Cross 10.5%); no trade list or return figure is printed in the text. Unstated: (1) ROC is the ratio close / close n days ago - 1 (the ordering of the two ROCs is the same for the percent form); (2) the second consecutive day is read on its close and the trade fills at that close; (3) the interest on the cash while out (one-half of the T-bill rate) is not applied, trade returns are price returns. Long only, as printed. Run on US index / ETF closes as printed (SPY, SPX); NSE indices are a declared adaptation (R4 #340).";

/// R4 #1005: id, name, needs_volume, series, note, rules.
const MORE: &[(&str, &str, bool, &[&str], &str, &[&str])] = &[
    ("cmtl2_stoch85", "85-day stochastic with 11 / 65 reverse brackets (Ned Davis, CMT Level II)", false, &[],
        "[Adaptation] The book runs it on Ned Davis's equal-weighted index, which is not held: it runs on the chart symbol. Stochastic of closes; negative and neutral ('oops') readings are both flat. The book reports the indicator positive 56% of the time, neutral 25%, negative 19%. Printed for the book's index, 30 Sep 1980 to 1 Jul 2014 (Figure 14.3, pdf p.547): 85% of long trades profitable, 11.9% a year against 8.5% buy and hold.",
        &["E|buy when the 5-day average of the 85-day stochastic dips below 11 and rises above it (pdf p.546)",
          "X|out when it crosses above and then below 65; neutral when it falls back below 11 first (pdf p.546)"]),
    ("cmtl2_breadth_thrust", "Breadth thrust: 10-day advances / declines above 1.9, hold 80 days (CMT Level II)", false, NYSE_AD,
        "[Adaptation] The book uses the NDR Multi-Cap advance/decline data (NYSE data for the early years); NYSE advances and declines are used here. A new signal inside the 80 days is ignored, as printed. The book prints a table of signal dates and S&P 500 gains (Figure 14.5, pdf p.550): its 7 signals of 1967-1976, when it also uses NYSE data, have the same dates and ratios here; after 1980 it uses another universe and no match is claimed. US markets only.",
        &["E|\"When the advance/decline ratio exceeds 1.9, we call that a breadth thrust\" (10-day sums, pdf p.549)",
          "X|80 market days (pdf p.550)"]),
    ("cmtl2_force_spike", "Force Index spike: buy the recoil from a down spike (CMT Level II)", true, &[],
        "[3 unstated] usual depth = average of the negative readings of the last 100 days; recoil = the first day the 2-day EMA rises; only the long side is printed. If the 2-day EMA is already positive on the recoil day, the exit is the next close where it is positive. Force Index = (close - previous close) x volume.",
        &["E|\"Whenever the 2-day EMA of Force Index spikes down to five times or more its usual depth and then recoils from that low, expect prices to rally\" (pdf p.937)",
          "X|a short-term trader sells when the 2-day EMA turns positive (pdf p.937)"]),
    ("cmtl2_above50", "Stocks above their 50-day average, 25% / 75% turns (Elder, CMT Level II)", false, &[ABOVE50],
        "[Adaptation, 3 unstated] The share is counted from the vault's S&P 500 stocks (every ever-member with a price file, to 11 Sep 2020), not the whole US market. Every ever-member is counted on every date it has prices, also before it joined the index (selection bias). Unstated: the exit (the opposite signal), acting short on the upper turn, and requiring a cross below 25% or above 75% where the book says the share falls below or even near 25% (pdf p.980). The book views this line weekly; this card is daily. US markets only.",
        &["E|buy when the share of stocks above their 50-day average falls below 25% and rises back above it (pdf p.979-980)",
          "X|reverse to short when it rises above 75% and falls back below it (pdf p.979-980)"]),
];

/// R4 #1005: rules whose printed breadth universe is not held (NYSE and NASDAQ highs/lows only, no AMEX).
const NO_DATA: &[(&str, &str, &str, &[&str])] = &[
    ("cmtl2_nhnl_week", "Weekly New High - New Low spike below -4,000 (Elder, CMT Level II)",
        "weekly new highs and new lows for NYSE, AMEX and NASDAQ together: AMEX is not held, and -4,000 cannot be run on a smaller universe",
        &["E|\"When it drops below minus 4,000 and then rallies above that level, it delivers major buy signals\" (pdf p.975-976); no exit is printed"]),
];

pub const ABOVE50: &str = "SP500_PCT_ABOVE50";
/// R4 #1056 (masmt p.93-94): the same count over 200 days.
pub const ABOVE200: &str = "SP500_PCT_ABOVE200";

/// Percent of the basket's stocks closing above their own n-day average, on days with at least `min` stocks counted.
fn share_above(stocks: impl Iterator<Item = Vec<(String, f64)>>, n: usize, min: u32) -> std::collections::BTreeMap<String, f64> {
    let mut count = std::collections::BTreeMap::<String, (u32, u32)>::new();
    for rows in stocks {
        let mut sum = 0.;
        for (i, (date, c)) in rows.iter().enumerate() {
            sum += c;
            if i >= n { sum -= rows[i - n].1; }
            if i + 1 < n { continue; }
            let e = count.entry(date.clone()).or_insert((0, 0));
            e.0 += (*c > sum / n as f64) as u32;
            e.1 += 1;
        }
    }
    count.into_iter().filter(|(_, v)| v.1 >= min).map(|(d, v)| (d, 100. * v.0 as f64 / v.1 as f64)).collect()
}

pub fn above_series(cat: &crate::baskets::Catalogue, n: usize) -> Option<std::collections::BTreeMap<String, f64>> {
    let members = cat.members("us_sp500_past");
    let stocks = members.iter().filter_map(|m| match cat.adjusted_rows(&m.key) {
        Ok(r) => Some(r.iter().map(|r| (r.date.clone(), r.close)).collect()),
        Err(e) => { eprintln!("warning: share above {n}-day average: {} left out: {e}", m.key); None }
    });
    Some(share_above(stocks, n, 100)).filter(|s| !s.is_empty())
}

fn above50(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let Some((past, v)) = super::history(x, &[ABOVE50]) else { return vec![] };
    let v = &v[0];
    let mut out: Vec<Trade> = vec![];
    let mut cur: Option<(f64, usize)> = None;
    let close = |d: f64, e: usize, i: usize, open: bool| Trade { dir: d, legs: vec![Leg { i: e, px: x.c[e], w: 1.0 }], exit_i: i, exit_px: x.c[i], reason: if open { "open" } else { "opposite turn" }.into(), entry_kind: "close", signal_i: e, open, exits: vec![] };
    for i in from..=to {
        let k = past + i;
        if k == 0 { continue; }
        let side = if v[k - 1] < 25. && v[k] >= 25. { 1. } else if v[k - 1] > 75. && v[k] <= 75. { -1. } else { continue };
        if cur.is_some_and(|(d, _)| d == side) { continue; }
        if let Some((d, e)) = cur.take() { out.push(close(d, e, i, false)); }
        if i < to { cur = Some((side, i)); }
    }
    if let Some((d, e)) = cur { out.push(close(d, e, to, true)); }
    out
}

fn long_trades(c: &[f64], from: usize, to: usize, why: &str, enter: impl Fn(usize) -> bool, leave: impl Fn(usize, usize) -> bool) -> Vec<Trade> {
    let t = |e: usize, x: usize, reason: &str, open: bool| Trade { dir: 1.0, legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: x, exit_px: c[x], reason: reason.into(), entry_kind: "close", signal_i: e, open, exits: vec![] };
    let (mut out, mut cur) = (Vec::new(), None);
    for i in from..=to {
        match cur {
            None if i < to && enter(i) => cur = Some(i),
            Some(e) if leave(e, i) => { out.push(t(e, i, why, false)); cur = None; }
            _ => {}
        }
    }
    if let Some(e) = cur { out.push(t(e, to, "open", true)); }
    out
}

fn stoch85(c: &[f64], from: usize, to: usize) -> Vec<Trade> {
    let mut k = vec![f64::NAN; to + 1];
    for i in 84..=to {
        let w = &c[i - 84..=i];
        let (lo, hi) = w.iter().fold((f64::MAX, f64::MIN), |(a, b), &v| (a.min(v), b.max(v)));
        if hi > lo { k[i] = 100. * (c[i] - lo) / (hi - lo); }
    }
    let mut v = vec![f64::NAN; to + 1];
    for i in 4..=to { v[i] = k[i - 4..=i].iter().sum::<f64>() / 5.; }
    // long after a cross up through 11; ended by a cross down through 65, or back below 11 before 65 is reached
    let up = |i: usize, level: f64| i > 0 && v[i - 1] < level && v[i] >= level;
    let down = |i: usize, level: f64| i > 0 && v[i - 1] > level && v[i] <= level;
    long_trades(c, from.max(1), to, "stochastic signal off", |i| up(i, 11.), |e, i| down(i, 65.) || (down(i, 11.) && !(e..i).any(|j| v[j] > 65.)))
}

fn breadth_thrust(x: &Ctx, from: usize, to: usize) -> Option<Vec<Trade>> {
    let (a, d) = (x.series(NYSE_AD[0])?, x.series(NYSE_AD[1])?);
    let thrust = |i: usize| i >= 9 && i < x.c.len() && { let s = |v: &[f64]| v[i - 9..=i].iter().sum::<f64>(); s(a) / s(d) > 1.9 };
    Some(long_trades(&x.c, from.max(10), to, "80 market days", |i| thrust(i) && !thrust(i - 1), |e, i| i - e >= 80))
}

fn force_spike(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let mut f = vec![f64::NAN; to + 1];
    let mut ema = f64::NAN;
    for i in 1..=to {
        let raw = (x.c[i] - x.c[i - 1]) * x.r[i].volume.unwrap_or(f64::NAN);
        if raw.is_finite() { ema = if ema.is_finite() { ema + (raw - ema) * 2. / 3. } else { raw }; f[i] = ema; }
    }
    let spike = |i: usize| i > 100 && {
        let neg: Vec<f64> = f[i - 100..i].iter().copied().filter(|v| *v < 0.).collect();
        !neg.is_empty() && f[i] <= 5. * neg.iter().sum::<f64>() / neg.len() as f64
    };
    long_trades(&x.c, from.max(2), to, "Force Index positive", |i| f[i] > f[i - 1] && spike(i - 1), |_, i| f[i] > 0.)
}
// R4 #1049 (lane K4): the two breadth rules of the same book. Exit and count choices are labelled in the notes.
const FOSBACK: &str = "cmtl2_fosback_logic";
const ELDER: &str = "cmtl2_elder_weekly_nhnl";
const FOSBACK_SERIES: &[&str] = &["NYSE_NEW_HIGHS", "NYSE_NEW_LOWS", "NYSE_ADVANCES", "NYSE_DECLINES"];
const ELDER_SERIES: &[&str] = &["NYSE_NEW_HIGHS", "NYSE_NEW_LOWS", "NASDAQ_NEW_HIGHS", "NASDAQ_NEW_LOWS"];
const FOSBACK_NOTE: &str = "[3 card-specific unstated choices] Fosback's high-low logic index (pp.551-552): the smaller of new 52-week highs and lows over the issues traded, 10-week exponential average; low = in gear (bullish), high = divergent (bearish); the levels 2.5 and 4.05 are read from Fig. 14.6. NYSE counts only (the figure adds NASDAQ and AMEX, whose issue counts are not held). Unstated: (1) the weekly value is the mean of the week's daily ratios; (2) issues traded = advances + declines (unchanged not held); (3) long on a cross below 2.5, out on a cross above 4.05. Daily new-high counts run lower than weekly ones, so the printed levels are an adaptation. Very few trades: 1 on SPY, too few to judge.";
const ELDER_NOTE: &str = "[2 card-specific unstated choices] Elder's weekly new highs - new lows (pp.975-976): a 5-day running total of new 52-week highs minus lows; buy when it falls below -4000 and rallies back above. NYSE + NASDAQ counts (AMEX not held), so -4000 is reached a little less often than in the book. No exit is printed for the signal. Unstated: (1) out when the total falls back below -4000 (failed spike); (2) out when it falls back below zero after being above it (p.973: below the centerline favours the short side).";

pub fn catalogue() -> Vec<StrategyDef> {
    let mut out = vec![StrategyDef { id: ID, name: "Woodshedder long-term indicator (CMT Level II): long while the 5-day ROC sits below the 252-day ROC", group: "CMT · Level II Trading Systems", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"Buy when the 5-day ROC (rate-of-change) is below the 252-day ROC for two consecutive days.\" (p.333)",
            "X|\"Exit the long when the 5-day ROC is above the 252-day ROC for two consecutive days.\""],
        notes: NOTE, claim: None },
    StrategyDef { id: FOSBACK, name: "Fosback high-low logic index (CMT Level II)", group: "CMT · Level II Trading Systems", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: FOSBACK_SERIES, book: BOOK,
        rules: &["E|the 10-week average of min(new highs, new lows) / issues falls below 2.5% (pp.551-552).", "X|rises above 4.05%."],
        notes: FOSBACK_NOTE, claim: None },
    StrategyDef { id: ELDER, name: "Elder weekly new highs - new lows spike (CMT Level II)", group: "CMT · Level II Trading Systems", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: ELDER_SERIES, book: BOOK,
        rules: &["E|\"When it drops below minus 4,000 and then rallies above that level, it delivers major buy signals.\" (p.975)", "X|no exit printed: out below -4,000 again, or below zero after being above it."],
        notes: ELDER_NOTE, claim: None }];
    let c = |id, name, dir, status, needs_vix, needs_series: &'static [&'static str], rules: &'static [&'static str], notes| StrategyDef { id, name, group: "CMT · Level II Fab Five indicators", session: 0, dir, status, needs_volume: false, needs_vix, needs_series, book: BOOK, rules, notes, claim: None };
    use Status::{Live, NeedsData};
    out.push(c(SD, "Supply and demand volume (CMT Level II): long while summed advancing volume is above declining volume", "Long", Live, false, NYSE_VOL, &[
        "E|Long while the advancing volume summed over the last days is above the summed declining volume (p.547-548: \"+1 when demand is above supply and -1 otherwise\").",
        "X|Out when the summed declining volume is as large or larger."],
        "UNVERIFIED. Choices: (1) sum of 30 days (the book says \"days to months\"); (2) NYSE advancing and declining volume (1965 to February 2020) stands in for the NDR All-Cap index; (3) -1 is flat, not short."));
    out.push(c(EY, "Earnings yield against interest rates (CMT Level II): 60-week brackets of 1.3 standard deviations", "Long/Short", Live, false, &["SHIL_EPS4Q", "DTB3", "DGS10"], &[
        "E|Long when the S&P 500 earnings yield divided by the average of the 91-day bill, 10-year note and Baa yields is above its 60-week average plus 1.3 standard deviations; short below the average minus 1.3 (p.562-564).",
        "X|Flat between the two brackets."],
        "UNVERIFIED, S&P 500 index only. Choices: (1) weekly, filled at the week's last close; (2) Shiller's trailing four-quarter earnings, used from one quarter after the quarter ends; daily rates lagged one day, the monthly Baa average from the month after; (3) 0 is flat."));
    out.push(c(BAA, "Baa yield 26-week change (CMT Level II): long below -3%, short above +6%", "Long/Short", Live, false, &[], &[
        "E|\"+1 below -3 percent, 0 between -3 and 6 percent, and -1 above 6 percent\" (p.575): long below -3, short above 6.",
        "X|Flat between -3 and 6 percent."],
        "UNVERIFIED. Choices: (1) Moody's monthly Baa average, used from the month after, stands in for weekly yields; (2) 0 is flat."));
    out.push(c(T10, "10-year yield against its 70-week regression line (CMT Level II)", "Long/Short", Live, false, &["DGS10"], &[
        "E|Long when the 10-year yield minus its 70-week linear-regression value is below the 156-week average of that difference minus 0.4 standard deviations; short above the average plus 0.4 (p.577-578).",
        "X|Flat between the two brackets."],
        "UNVERIFIED. Weekly; the yield is lagged one day. Choice: 0 is flat. The difference is taken in percent of the line, as Figure 14.23 prints it."));
    out.push(c(RES, "Free reserves against their trend (CMT Level II): long above +$200m, short below -$180m", "Long/Short", Live, false, &[], &[
        "E|Long when free reserves (excess less borrowed), short average minus 52-week average, exceed +$200 million; short when below -$180 million (p.582-583).",
        "X|Flat between -$180 million and +$200 million."],
        "UNVERIFIED; the series ends in May 2013. Choices: (1) monthly data: the latest month stands for the 3-week average and 12 months for 52 weeks; (2) a month is used from the second month after it (month m-2), because its publication day is not proven (R4 #1077); (3) 0 is flat. Figure 14.26 excludes extended credit; the held borrowings series is not adjusted for it."));
    out.push(c(ADV, "Advancing volume percent in 200-day brackets (CMT Level II), contrary", "Long/Short", Live, false, NYSE_VOL, &[
        "E|Short when advancing volume as a percentage of advancing plus declining volume is above its upper standard-deviation bracket (p.571: \"typically negative for the market\"); long below the lower bracket. Figure 14.18 prints the brackets at +0.8 and -1 standard deviations.",
        "X|Flat between the brackets."],
        "UNVERIFIED. No smoothing is printed, so none is used. Choices: (1) 200-day mean and deviation window, borrowed from the chapter's broker/dealer index (p.581); (2) NYSE volume (1965 to February 2020) for the NDR Multi-Cap universe; (3) flat between the brackets."));
    out.push(c(VIX, "Inverted VIX in 200-day brackets (CMT Level II): long when volatility is high, short when low", "Long/Short", Live, true, &[], &[
        "E|1 / VIX, 3-day average, as a z-score: short above +1.3 standard deviations (low volatility), long below -1 (high volatility) (Figure 14.19; p.571: \"bearish during low volatility periods and bullish during high volatility periods\").",
        "X|Flat between the brackets."],
        "UNVERIFIED. Choices: (1) 200-day mean and deviation window, borrowed from the chapter's broker/dealer index (p.581); (2) the printed 3-day smoothing is a simple average; (3) flat between the brackets."));
    out.push(c(ZW, "Zweig bond model with the 50-day option (CMT Level II)", "Long", NeedsData("the Dow Jones 20 Bond Average, which two of the model's parts read, is not held"), false, &[], &[
        "F|Parts (p.598-608): Dow Jones 20 Bond Average reversals of 0.6% and 1.8%, the discount rate / fed funds target, and AAA yield minus 90-day commercial paper (0.6 and -0.2); signals at +1 and -1.",
        "F|Option (p.603): the Dow Jones 20 Bond Average against its 50-day average with a 1% band."],
        "No bond fund is used in place of the bond average (R4 #1022)."));
    out.extend(MORE.iter().map(|m| StrategyDef { id: m.0, name: m.1, group: "CMT · Level II", session: 0, dir: if m.0 == "cmtl2_above50" { "Long/Short" } else { "Long" }, status: Status::Live, needs_volume: m.2, needs_vix: false, needs_series: m.3, book: BOOK, rules: m.5, notes: m.4, claim: None }));
    out.extend(NO_DATA.iter().map(|m| StrategyDef { id: m.0, name: m.1, group: "CMT · Level II", session: 0, dir: "Long/Short", status: Status::NeedsData(m.2), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: m.3, notes: "", claim: None }));
    let t = |id, name, needs_volume, needs_series: &'static [&'static str], rules: &'static [&'static str], notes| StrategyDef { id, name, group: "CMT · Level II Trading Systems", session: 0, dir: "Long/Short", status: Live, needs_volume, needs_vix: false, needs_series, book: BOOK, rules, notes, claim: None };
    out.push(t(DI, "Divergence index (CMT Level II): fade a 10/40-day average gap beyond its band, with the trend", false, &[], &[
        "E|\"Buy when the DI moves below the lower band while in an uptrend. Sell when the DI moves above the upper band while in a downtrend\" (p.375); DI = (10-day less 40-day average) / (40-day standard deviation of daily price changes) squared, bands 1.0 standard deviations of DI over 40 days (p.374).",
        "X|\"Exit longs and shorts when the DI crosses zero\" (p.375)."],
        "UNVERIFIED, no result table printed. Choices: (1) uptrend means the 40-day average is above the day before; (2) orders fill at the next open; (3) the book charts S&P futures, run on the indexes and funds we hold."));
    out.push(t(ADR, "Connors breadth countertrend (CMT Level II): sell when advances/declines is above 2, buy when below 0.5", false, NYSE_ISSUES, &[
        "E|\"Sell the index when AD > 2.0. Buy the index when AD < 0.50\" (p.519).",
        "X|Held to the opposite signal, as the book's test does; option days = 5 is Connors's printed 5-day exit."],
        "UNVERIFIED; the book prints a profit chart, no figures. Choices: (1) NYSE advancing and declining issues (the held series); (2) orders fill at the next open."));
    out.push(t(TIME, "80-day trend entry timed with an 8-day RSI (CMT Level II)", false, &[], &[
        "E|At a new 80-day moving-average trend, buy at the signal or later once the 8-day RSI is below 30 (sell short once above 70); without one, enter at the end of a 5-day window (p.1361-1363).",
        "X|Out when the trend turns."],
        "UNVERIFIED; the book's 20-year table (p.1363: bonds 90 trades, S&P 124, gold 105) is on futures and point values, not comparable. Choices: (1) the trend is the close above or below its 80-day simple average (R4 #1032); (2) the position is closed at the turn and the new side waits for its own timing; (3) Wilder RSI; (4) orders fill at the next open, the window counts 5 sessions after the signal."));
    out.push(t(AVG, "80-day trend, position averaged in over five parts (CMT Level II)", false, &[], &[
        "E|Five equal parts, the first on the signal, the others every 2 days (p.1359-1361, Table 46.9).",
        "X|Out and reversed when the trend turns, also before the position is full (p.1359)."],
        "UNVERIFIED; the book's table (bonds, e-mini S&P, gold, 1990 to mid-2011) is not compared. Choices: (1) the trend is the close above or below its 80-day simple average; (2) always in the market, reversal as exit; (3) orders fill at the next open."));
    out.push(t(WAIT, "80-day trend entered at a better price within five days (CMT Level II)", false, &[], &[
        "E|Enter at a price better than the signal price by the threshold, otherwise at the close of the fifth day (p.1361); no trade if the trend turns first (p.1362).",
        "X|Out when the trend turns."],
        "UNVERIFIED; bonds, e-mini S&P and gold futures only, the markets with printed thresholds (Table 46.10, which leaves out the open last trade). Choices: (1) the trend is the close above or below its 80-day simple average; (2) signal price = that day's close, exit at the next open; (3) default threshold = one tick (the Min row)."));
    out.push(t(VOL, "20-day trend confirmed by volume (CMT Level II)", true, &[], &[
        "E|Take the side of the 20-day trend only on a day whose volume is greater than the average of the past 10 days (p.476-477).",
        "X|Held until the opposite trend is confirmed the same way. Option above = 20 is Waxenberg's 20% volume margin (p.477)."],
        "UNVERIFIED, no result printed. Choices: (1) the trend is the direction of the 20-day average; (2) a trend not confirmed on its first day can be confirmed later; (3) always in the market after the first signal; (4) orders fill at the next open."));
    out
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id { FOSBACK => return Some(("cmtl2_breadth", "CMT breadth", "high-low logic index")), ELDER => return Some(("cmtl2_breadth", "CMT breadth", "weekly new highs - new lows")), _ => {} }
    if let Some(c) = CARDS.iter().find(|c| **c == id) { return Some((c, "Fab Five indicators", "single indicator")); }
    if let Some(c) = RULES_1027.iter().find(|c| **c == id) { return Some((c, "Trading system rules", "single rule")); }
    (id == ID).then_some(("cmtl2_roc_woodshedder", "Woodshedder ROC method", "short ROC against long ROC"))
    .or_else(|| MORE.iter().find(|m| m.0 == id).map(|m| (m.0, m.1, "")))
        .or_else(|| NO_DATA.iter().find(|m| m.0 == id).map(|m| (m.0, m.1, "")))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    if id == FOSBACK { return Some(vec![p("weeks", "Exponential average, weeks (printed 10)", 10., 2., 30., 1.), p("lo", "Buy below (%)", 2.5, 0.5, 5., 0.05), p("hi", "Sell above (%)", 4.05, 2., 10., 0.05)]); }
    if id == ELDER { return Some(vec![p("days", "Running total, days (printed 5)", 5., 2., 20., 1.), p("level", "Spike level below zero (printed 4000)", 4000., 500., 8000., 100.)]); }
    match id {
        SD => return Some(vec![p("days", "Days summed (not printed)", 30., 5., 250., 5.)]),
        EY => return Some(vec![p("weeks", "Bracket weeks (printed 60)", 60., 20., 156., 1.), p("width", "Standard deviations (printed 1.3)", 1.3, 0.2, 3., 0.1)]),
        BAA => return Some(vec![p("weeks", "Change weeks (printed 26)", 26., 4., 104., 1.), p("buy", "Long below % (printed -3)", -3., -15., 0., 0.5), p("sell", "Short above % (printed 6)", 6., 0., 25., 0.5)]),
        T10 => return Some(vec![p("line", "Regression weeks (printed 70)", 70., 20., 156., 1.), p("weeks", "Bracket weeks (printed 156)", 156., 52., 260., 1.), p("width", "Standard deviations (printed 0.4)", 0.4, 0.1, 2., 0.1)]),
        RES => return Some(vec![p("months", "Long average, months (printed 52 weeks)", 12., 3., 36., 1.), p("buy", "Long above $m (printed 200)", 200., 0., 2000., 10.), p("sell", "Short below minus $m (printed 180)", 180., 0., 2000., 10.)]),
        ADV => return Some(vec![p("days", "Bracket days (not printed)", 200., 20., 500., 10.), p("upper", "Upper deviations (printed 0.8)", 0.8, 0.2, 3., 0.1), p("lower", "Lower deviations (printed 1)", 1., 0.2, 3., 0.1)]),
        VIX => return Some(vec![p("days", "Bracket days (not printed)", 200., 20., 500., 10.), p("upper", "Upper deviations (printed 1.3)", 1.3, 0.2, 3., 0.1), p("lower", "Lower deviations (printed 1)", 1., 0.2, 3., 0.1)]),
        ZW => return Some(vec![]),
        DI => return Some(vec![p("fast", "Fast average days (printed 10)", 10., 3., 30., 1.), p("slow", "Slow average days (printed 40)", 40., 20., 100., 1.), p("factor", "Band deviations (printed 1)", 1., 0.2, 3., 0.1)]),
        ADR => return Some(vec![p("upper", "Sell above ratio (printed 2)", 2., 1.2, 5., 0.1), p("lower", "Buy below ratio (printed 0.5)", 0.5, 0.2, 0.9, 0.05), p("days", "Exit after days; 0 = opposite signal (printed 5)", 0., 0., 20., 1.)]),
        TIME => return Some(vec![p("trend", "Trend average days (printed 80)", 80., 20., 200., 5.), p("rsi", "RSI days (printed 8)", 8., 2., 14., 1.), p("low", "RSI level; short at 100 minus this (printed 30)", 30., 10., 50., 5.), p("window", "Longest wait, days (printed 5)", 5., 0., 20., 1.)]),
        AVG => return Some(vec![p("trend", "Trend average days (printed 80)", 80., 20., 200., 5.), p("every", "Days between the five parts (printed 1-5; 2 improved all three markets)", 2., 1., 5., 1.)]),
        WAIT => return Some(vec![p("trend", "Trend average days (printed 80)", 80., 20., 200., 5.), p("by", "Better by, points; 0 = one tick, the Min row (printed bonds 1/32-16/32, e-mini 0.5-10, gold 1-20)", 0., 0., 20., 0.03125)]),
        VOL => return Some(vec![p("trend", "Trend average days (printed 20)", 20., 5., 100., 5.), p("days", "Volume average days (printed 10)", 10., 3., 50., 1.), p("above", "Volume above average, % (option 20)", 0., 0., 100., 5.)]),
        _ => {}
    }
    if MORE.iter().any(|m| m.0 == id) { return Some(vec![]); }
    if id != ID { return None; }
    Some(vec![p("fast", "Short ROC days (printed 5)", 5., 2., 30., 1.), p("slow", "Long ROC days (printed 252)", 252., 60., 400., 1.), p("days", "Consecutive days (printed 2)", 2., 1., 5., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if from >= to || to >= x.r.len() { return None; }
    if id == FOSBACK || id == ELDER { return Some(breadth(id, x, from, to, p)); }
    if id == AVG || id == WAIT {
        let dir = side(&x.c, p.get("trend").copied().unwrap_or(80.).round().max(2.) as usize);
        if id == AVG { return Some(average_in(x, &dir, from, to, p.get("every").copied().unwrap_or(2.).round().max(1.) as usize)); }
        // thresholds are printed for bonds, e-mini S&P and gold only (Table 46.10): no result elsewhere
        let Some(m) = crate::futures::ctx_market(x).filter(|m| matches!(m.sym, "&ZB" | "&ES" | "&GC")) else { return Some(vec![]) };
        let by = p.get("by").copied().filter(|v| *v > 0.).unwrap_or(m.tick);
        return Some(better_price(x, &dir, from, to, by));
    }
    if CARDS.contains(&id) || RULES_1027.contains(&id) {
        return Some(targets(id, x, to, p).map_or(vec![], |(tgt, why)| crate::books::rbtie::target_trades(x, &tgt, from, to, RULES_1027.contains(&id), why)));
    }
    match id {
        "cmtl2_stoch85" => return Some(stoch85(&x.c, from, to)),
        "cmtl2_breadth_thrust" => return breadth_thrust(x, from, to),
        "cmtl2_force_spike" => return Some(force_spike(x, from, to)),
        "cmtl2_above50" => return Some(above50(x, from, to)),
        ID => {}
        _ => return None,
    }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d).round().max(1.0) as usize;
    let (nf, ns, k) = (g("fast", 5.), g("slow", 252.), g("days", 2.));
    let c = &x.c;
    let roc = |t: usize, n: usize| c[t] / c[t - n] - 1.0;
    let (mut below, mut above) = (0usize, 0usize);
    let mut out = Vec::new();
    let mut cur: Option<usize> = None;
    for t in ns.max(nf)..=to {
        let (a, b) = (roc(t, nf), roc(t, ns));
        below = if a < b { below + 1 } else { 0 };
        above = if a > b { above + 1 } else { 0 };
        if t < from { continue; }
        match cur {
            None if below >= k => cur = Some(t),
            Some(e) if above >= k => {
                out.push(Trade { dir: 1.0, legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: t, exit_px: c[t], reason: format!("{nf}-day ROC above the {ns}-day ROC for {k} days"), entry_kind: "close", signal_i: e, open: false, exits: vec![] });
                cur = None;
            }
            _ => {}
        }
    }
    if let Some(e) = cur { out.push(Trade { dir: 1.0, legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: e, open: true, exits: vec![] }); }
    Some(out)
}

/// Long / cash at the close; the state runs over the series' own history, a position standing before `from` is not entered.
fn breadth(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let names = if id == FOSBACK { FOSBACK_SERIES } else { ELDER_SERIES };
    let Some((past, y)) = super::history(x, names) else { return vec![] };
    let dates = super::history_dates(x, names[0]);
    let g = |k: &str, d: f64| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d);
    let week = |j: usize| (crate::day_number(&dates[j]) + 3).div_euclid(7);
    let n = past + to + 1;
    // Some(true) = buy signal on this close, Some(false) = sell signal
    let mut signal: Vec<Option<bool>> = vec![None; n];
    if id == FOSBACK {
        let (weeks, lo, hi) = (g("weeks", 10.).max(1.0), g("lo", 2.5), g("hi", 4.05));
        let a = 2.0 / (weeks + 1.0);
        let (mut sum, mut days, mut ema, mut seen) = (0.0, 0usize, f64::NAN, 0usize);
        for j in 0..n {
            let (h, l, issues) = (y[0][j], y[1][j], y[2][j] + y[3][j]);
            if h.is_finite() && l.is_finite() && issues > 0.0 { sum += 100.0 * h.min(l) / issues; days += 1; }
            // the week ends on a Friday, or (holiday week) on the last row before the next week
            let last = crate::books::cbpst::weekday(&dates[j]) == 5 || (j + 1 < dates.len() && week(j + 1) != week(j));
            if !last || days == 0 { continue; }
            let v = sum / days as f64;
            (sum, days, seen) = (0.0, 0, seen + 1);
            let prev = ema;
            ema = if prev.is_nan() { v } else { prev + a * (v - prev) };
            if seen > weeks as usize { if ema < lo && prev >= lo { signal[j] = Some(true); } else if ema > hi && prev <= hi { signal[j] = Some(false); } }
        }
    } else {
        let (len, level) = (g("days", 5.).max(1.0) as usize, -g("level", 4000.).abs());
        let mut last: Vec<f64> = Vec::new();
        let mut prev = f64::NAN;
        for j in 0..n {
            let v = y[0][j] - y[1][j] + y[2][j] - y[3][j];
            if !v.is_finite() { continue; }
            last.push(v);
            if last.len() < len { continue; }
            let s: f64 = last[last.len() - len..].iter().sum();
            if prev < level && s >= level { signal[j] = Some(true); }
            else if (prev >= level && s < level) || (prev >= 0.0 && s < 0.0) { signal[j] = Some(false); }
            prev = s;
        }
    }
    let mut out = Vec::new();
    let mut cur: Option<usize> = None;
    let trade = |e: usize, t: usize, why: &str, open: bool| Trade { dir: 1.0, legs: vec![Leg { i: e, px: x.c[e], w: 1.0 }], exit_i: t, exit_px: x.c[t], reason: why.into(), entry_kind: "close", signal_i: e, open, exits: vec![] };
    for t in from..=to {
        match (cur, signal[past + t]) {
            (None, Some(true)) => cur = Some(t),
            (Some(e), Some(false)) => { out.push(trade(e, t, "sell signal", false)); cur = None; }
            _ => {}
        }
    }
    if let Some(e) = cur { out.push(trade(e, to, "open", true)); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn brackets_line_and_month_lookup() {
        assert_eq!(brackets(&[1., 1., 1., 5., 5., -3.], 4, 1.), [0, 0, 0, 1, 0, -1]);
        assert!(off_line(&[2., 4., 6., 8.], 3)[3].abs() < 1e-9);
        assert!((off_line(&[1., 1., 4.], 3)[2] - 100.0 * (4.0 / 3.5 - 1.0)).abs() < 1e-9);
        assert_eq!(contrary(&[1., 1., 1., 5., 5., -3.], 4, 1., 1.), [0, 0, 0, -1, 0, 1]);
        let m: std::collections::BTreeMap<String, f64> = [("2000-01-31".to_string(), 1.0), ("2000-02-29".to_string(), 2.0)].into();
        assert_eq!(months(&m, "2000-02-29", 1), Some(vec![1.0]));
        assert_eq!(months(&m, "2000-03-01", 2), Some(vec![1.0, 2.0]));
        assert_eq!(months(&m, "2000-06-01", 1), None);
        assert_eq!(months(&m, cut("2000-02-29", "2000-03-01"), 1), Some(vec![1.0]));
        assert_eq!(months(&m, cut("2000-03-01", "2000-03-02"), 1), Some(vec![2.0]));
        assert_eq!(daily(&[&[1., f64::NAN, 1.]], |c| vec![1; c[0].len()]), [1, 1, 1]);
    }
    #[test]
    fn rules_of_1027() {
        assert_eq!(ad_fade(&[3., 1., 1., 1.], &[1., 1., 3., 1.], 2., 0.5, 0), [-1, -1, 1, 1]);
        assert_eq!(ad_fade(&[3., 1., 1., 1.], &[1., 1., 1., 1.], 2., 0.5, 2), [-1, -1, 0, 0]);
        // trend turns up on bar 1: RSI below 30 lets it in on bar 2; turns down on bar 3: no extreme, in after 2 sessions
        assert_eq!(timed(&[0, 1, 1, -1, -1, -1], &[50., 50., 20., 50., 50., 50.], 30., 2), [0, 0, 1, 0, 0, -1]);
        assert_eq!(confirmed(&[1, 1, 1, -1, -1], &[10., 10., 11., 9., 12.], 2, 0.), [0, 0, 1, 1, -1]);
        assert_eq!(direction(&[1., 2., 2., 1.], 1), [0, 1, 1, -1]);
        let r = super::super::sctraub::tests::bars(700);
        let x = Ctx::new(&r, &r, &[]);
        assert_eq!(side(&[1., 3., 2., 1.], 2), [0, 1, -1, -1]);
        let mut b = super::super::sctraub::tests::bars(12);
        for (i, r) in b.iter_mut().enumerate() { (r.open, r.high, r.low, r.close) = (100., 101., 99., 100. + i as f64 * 0.01); }
        b[3].low = 90.;
        let y = Ctx::new(&b, &b, &[]);
        let dir = [0, 1, 1, 1, 1, 1, -1, -1, -1, -1, -1, -1];
        let a = average_in(&y, &dir, 0, 11, 2);
        assert_eq!(a[0].legs.iter().map(|l| l.i).collect::<Vec<_>>(), [2, 4, 6]); // turn at bar 6: no part after it
        assert_eq!((a[0].exit_i, a[0].signal_i, a[1].legs.len()), (7, 6, 3));
        let w = better_price(&y, &dir, 0, 11, 5.);
        assert_eq!((w[0].legs[0].i, w[0].exit_i), (3, 7)); // bar 3 reaches the level
        assert_eq!((w[1].legs[0].i, w[1].entry_kind, w[1].open), (11, "close", true)); // never reached: fifth day's close
        for id in [DI, TIME, VOL, AVG] { assert!(run(id, &x, 0, r.len() - 1, &Params::new()).unwrap().iter().all(|t| t.exit_i >= t.legs[0].i)); }
    }
    #[test]
    fn cmtl2_is_long_only_and_alternates() {
        let r = super::super::sctraub::tests::bars(700);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().all(|q| q.dir > 0.0));
        for w in t.windows(2) { assert!(w[1].legs[0].i > w[0].exit_i); }
    }
    #[test]
    fn share_above_counts_stocks_over_their_average() {
        let stock = |c: [f64; 3]| (0..3).map(|i| (format!("2000-01-0{}", i + 1), c[i])).collect::<Vec<_>>();
        let s = share_above([stock([1., 2., 3.]), stock([3., 2., 1.])].into_iter(), 2, 2);
        assert_eq!(s.values().copied().collect::<Vec<_>>(), vec![50., 50.]);
    }
    #[test]
    fn us_breadth_cards_are_refused_on_indian_indices() {
        for id in ["cmtl2_breadth_thrust", "cmtl2_above50"] {
            let d = catalogue().into_iter().find(|d| d.id == id).unwrap();
            for t in ["NIFTY 50", "NIFTYBANK"] { assert!(crate::instrument_policy::check(&d, t, false).unwrap().note.contains("US markets only"), "{id} {t}"); }
            assert!(crate::instrument_policy::check(&d, "SPY", false).is_none(), "{id}");
        }
    }
    fn closes(c: &[f64]) -> Vec<crate::Row> {
        c.iter().enumerate().map(|(i, &c)| crate::Row { ticker: "SPY".into(), date: format!("2000-{:02}-{:02}", i / 28 + 1, i % 28 + 1), open: c, high: c, low: c, close: c, volume: Some(1.) }).collect()
    }
    fn entries(id: &str, c: &[f64]) -> Vec<(usize, usize)> {
        let r = closes(c);
        run(id, &Ctx::new(&r, &r, &[]), 0, r.len() - 1, &Params::new()).unwrap().iter().map(|t| (t.legs[0].i, t.exit_i)).collect()
    }
    #[test]
    fn stoch85_enters_above_11_and_leaves_below_65_or_back_below_11() {
        let falling: Vec<f64> = (0..90).map(|i| 200. - i as f64).collect();
        // 5-day average 20 on bar 90; 80 then 60 on bars 96-97: out below 65
        let c: Vec<f64> = falling.iter().copied().chain([300.; 6]).chain([0.; 6]).collect();
        assert_eq!(entries("cmtl2_stoch85", &c), vec![(90, 97)]);
        // never above 65: out when it falls back below 11
        let c: Vec<f64> = falling.iter().copied().chain([300.]).chain([0.; 8]).collect();
        assert_eq!(entries("cmtl2_stoch85", &c), vec![(90, 95)]);
    }
    #[test]
    fn force_spike_buys_the_recoil_and_sells_when_positive() {
        let mut c: Vec<f64> = (0..120).map(|i| if i % 2 == 1 { 99. } else { 100. }).collect();
        c.extend([89., 90., 91., 91., 91.]);
        assert_eq!(entries("cmtl2_force_spike", &c), vec![(121, 122)]);
    }
    #[test]
    fn a_thrust_is_held_eighty_days() {
        let r = super::super::sctraub::tests::bars(120);
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert(NYSE_AD[0].into(), (0..120).map(|i| if i >= 5 { 2000. } else { 500. }).collect());
        x.extra.insert(NYSE_AD[1].into(), vec![1000.; 120]);
        let t = run("cmtl2_breadth_thrust", &x, 0, 119, &Params::new()).unwrap();
        assert_eq!((t[0].legs[0].i, t[0].exit_i, t[0].open), (14, 94, false));
    }
}

#[cfg(test)]
mod reserve_lag_tests {
    #[test]
    fn reserves_read_two_months_back() {
        assert_eq!(super::two_back("2008-01-02"), "2007-12-01");
        assert_eq!(super::two_back("2008-03-31"), "2008-02-01");
    }
}
