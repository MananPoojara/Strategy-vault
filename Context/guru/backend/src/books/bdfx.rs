//! Lane K4 (18 Dec 2026, D050443; lead assignment 18:51): "Black Diamond Forex" (forexdiamantenegro.com), the English guide pdf pp.3-5 and its MetaTrader files
//! (__MadroGoldenFilter~.mq4, FX_Sniper's_LSMA~.mq4, PriceChannel_Stop_v1~.mq4, Pivot Points Multitimeframe~.mq4). Book id `bdfx`. Daily bars, run on indices, ETFs and stocks (R4 #340/#381).
//! The indicator code is ported line by line from the mq4 files; MetaTrader's own built-ins (iMA, iMACD, iRSI, iADX, iDeMarker, iMomentum, iForce) follow MetaQuotes' published definitions.
//! Independent reference authors/catalog-1214/k4/bdfx_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;

pub const BOOK: &str = "bdfx";
pub const ID: &str = "bdfx_madrid_lsma_pcs";
pub const POLICY_KIND: (&str, &[&str]) = ("index_etf_or_stock", &["index", "etf", "individual_stock"]);
pub const POLICY_BASIS: &str = "Black Diamond Forex guide (forexdiamantenegro.com) pp.3-5: 'any pair ... any timeframe'; run on daily bars of indices, index ETFs and stocks as a declared application (R4 #340/#381), UNVERIFIED";

const NOTE: &str = "[HELD: 6 counted labelled choices (R4 #339, #484) + declared adaptation (R4 #340/#381)] The guide prints (pp.3-5): buy when (1) the Madrid Golden Filter shows a blue arrow (it appears only after the candle closes), (2) at least 3 of its 4 rows are blue and none is red, (3) the current candle is green, (4) the FX Sniper LSMA is green, (5) PriceChannelStop v1 is green and below the candle; sell on the mirror. Stop: the high or low of the last 3 or 4 candles, no more than 25-30 pips (35-40 on volatile pairs). Target: the next Pivot Points Multitimeframe line less the spread (R1 for a buy), or close when an indicator reverses; the author takes a second lot to the reverse signal. Indicators ported from the mq4 files: the golden arrow is a 5/15 EMA cross (fast over slow on the arrow bar, under on the bar before, still over on the bar after: confirmed one bar later); the rows are Momentum(14) over/under 100, DeMarker(14) over 0.5 with Force(14, EMA) over 0 (red when Force is under 0, as the decompiled `l_idemarker < 0.5 < 50` evaluates), and RSI(21) over 50 with MACD(8,17,9) main over its signal and +DI(14) over -DI(14); LSMA(14) of the close is green when it rises; PriceChannelStop(9, risk 0.3) is the file's ratcheting channel. Counted choices: (1) the arrow bar is the bar before the signal bar, the rows, candle, LSMA and channel are read on the signal bar (the bar that confirms the arrow when it closes), the order is filled at the next open; (2) the Madrid rows: the arrow plus at least two blue rows and no red row (a row with no mark counts as neither); (3) 'below / above the candle' is the channel line against the signal bar's low / high; (4) the stop is the extreme of the last 3 candles including the signal bar and the 25-30 pip cap is not applied (pips do not exist on these markets); (5) the pivot lines are the prior calendar week's classic pivots because the bars are daily (the file draws the daily pivots on intraday charts), the target is the first of R1, R2, R3 (S1, S2, S3) beyond the entry, the spread is zero; (6) the guide's rule to check 1H and 4H for an opposite sign is not applied (one time frame). The reverse signal is the opposite entry signal: the trade is closed at the next open and reversed. Not counted (R4 #404): a bar that touches both stop and target fills the level nearer the open first (R4 #240). HELD: more than four counted, so no result is shown.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Black Diamond: Madrid Golden Filter arrow with the 3-of-4 rows, green candle, LSMA and PriceChannelStop; stop at the last candles' extreme, target the weekly pivot line", group: "Black Diamond Forex",
        session: 0, dir: "Long/Short", status: Status::NotTestable("Withheld (R4 #339 / #484): six counted labelled choices (the bar the signal is read on, the 3-of-4 reading of the rows, the channel line against the candle, the stop and the pip cap, the weekly pivot adaptation, the dropped 1H / 4H check)"),
        needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|Madrid Golden Filter: blue arrow (5/15 EMA cross, confirmed on the next bar) with at least 3 of its 4 rows blue and none red (p.3)",
            "E|current candle green, FX Sniper LSMA(14) green, PriceChannelStop(9, 0.3) green below the candle (p.3); sell is the mirror (p.4)",
            "X|stop at the extreme of the last 3 candles (p.4); target the next pivot line (R1 / S1) or the reverse signal (p.5)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((ID, "Black Diamond Forex", "Black Diamond Forex")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![ParamDef { key: "stop_bars", label: "Stop: candles whose extreme sets the stop (printed 3 or 4)", def: 3., min: 3., max: 4., step: 1. }])
}

fn day_number(d: &str) -> i64 {
    let y: i64 = d[0..4].parse().unwrap_or(1970);
    let m: i64 = d[5..7].parse().unwrap_or(1);
    let dd: i64 = d[8..10].parse().unwrap_or(1);
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + dd - 1;
    era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
}

/// MetaTrader EMA (iMA MODE_EMA): seeded with the first price, alpha 2 / (n + 1).
fn ema(v: &[f64], n: usize) -> Vec<f64> {
    let k = 2.0 / (n as f64 + 1.0);
    let mut o = Vec::with_capacity(v.len());
    for (i, &p) in v.iter().enumerate() { o.push(if i == 0 { p } else { o[i - 1] + k * (p - o[i - 1]) }); }
    o
}
fn sma_at(v: &[f64], i: usize, n: usize) -> f64 { if i + 1 < n { f64::NAN } else { v[i + 1 - n..=i].iter().sum::<f64>() / n as f64 } }
/// iRSI: the first average is the simple mean of the first n changes, then Wilder's smoothing.
fn rsi(c: &[f64], n: usize) -> Vec<f64> {
    let m = c.len();
    let mut out = vec![f64::NAN; m];
    if m <= n { return out; }
    let (mut g, mut l) = (0.0, 0.0);
    for i in 1..=n { let d = c[i] - c[i - 1]; if d > 0.0 { g += d } else { l -= d } }
    let (mut ag, mut al) = (g / n as f64, l / n as f64);
    out[n] = if al == 0.0 { 100.0 } else { 100.0 - 100.0 / (1.0 + ag / al) };
    for i in n + 1..m {
        let d = c[i] - c[i - 1];
        ag = (ag * (n as f64 - 1.0) + d.max(0.0)) / n as f64;
        al = (al * (n as f64 - 1.0) + (-d).max(0.0)) / n as f64;
        out[i] = if al == 0.0 { 100.0 } else { 100.0 - 100.0 / (1.0 + ag / al) };
    }
    out
}
/// iADX +DI / -DI (MetaQuotes ADX.mq4): the EMA of 100 x directional movement / true range.
fn di(x: &Ctx, n: usize) -> (Vec<f64>, Vec<f64>) {
    let m = x.c.len();
    let (mut p, mut q) = (vec![0.0; m], vec![0.0; m]);
    for i in 1..m {
        let (mut pd, mut md) = ((x.h[i] - x.h[i - 1]).max(0.0), (x.l[i - 1] - x.l[i]).max(0.0));
        if crate::connors::dm_gt(md, pd, x.h[i]) { pd = 0.0; } else if crate::connors::dm_gt(pd, md, x.h[i]) { md = 0.0; } else { pd = 0.0; md = 0.0; }
        let tr = (x.h[i] - x.l[i]).max((x.h[i] - x.c[i - 1]).abs()).max((x.l[i] - x.c[i - 1]).abs());
        if tr != 0.0 { p[i] = 100.0 * pd / tr; q[i] = 100.0 * md / tr; }
    }
    (ema(&p, n), ema(&q, n))
}

struct Ind { ema5: Vec<f64>, ema15: Vec<f64>, mom: Vec<f64>, dem: Vec<f64>, force: Vec<f64>, rsi: Vec<f64>, macd: Vec<f64>, msig: Vec<f64>, pdi: Vec<f64>, mdi: Vec<f64>, lsma: Vec<f64>, pcs_up: Vec<f64>, pcs_dn: Vec<f64> }

/// FX_Sniper's_LSMA (Rperiod 14, Type 3 = close): sum over j = 1..n of (j - (n + 1) / 3) x Close[shift + n - j], times 6 / (n (n + 1)).
fn lsma(c: &[f64], n: usize) -> Vec<f64> {
    let mut out = vec![f64::NAN; c.len()];
    for i in n - 1..c.len() {
        let mut s = 0.0;
        for j in 1..=n { s += (j as f64 - (n as f64 + 1.0) / 3.0) * c[i + j - n]; }
        out[i] = 6.0 * s / (n as f64 * (n as f64 + 1.0));
    }
    out
}
/// PriceChannel_Stop_v1 (ChannelPeriod 9, Risk 0.3): returns (up line = the lower channel line while the trend is up, down line = the upper while down); NaN where the other trend holds.
fn pcs(x: &Ctx, n: usize, risk: f64) -> (Vec<f64>, Vec<f64>) {
    let m = x.c.len();
    let (mut up, mut dn) = (vec![f64::NAN; m], vec![f64::NAN; m]);
    let (mut l44, mut l48) = (vec![0.0; m], vec![0.0; m]);
    let mut t = 0i32;
    for i in n..m {
        let hi = x.h[i + 1 - n..=i].iter().cloned().fold(f64::MIN, f64::max);
        let lo = x.l[i + 1 - n..=i].iter().cloned().fold(f64::MAX, f64::min);
        l44[i] = hi - (hi - lo) * risk;
        l48[i] = lo + (hi - lo) * risk;
        if x.c[i] > l44[i - 1] { t = 1; }
        if x.c[i] < l48[i - 1] { t = -1; }
        if t > 0 && l48[i] < l48[i - 1] { l48[i] = l48[i - 1]; }
        if t < 0 && l44[i] > l44[i - 1] { l44[i] = l44[i - 1]; }
        if t > 0 { up[i] = l48[i]; }
        if t < 0 { dn[i] = l44[i]; }
    }
    (up, dn)
}

fn indicators(x: &Ctx) -> Ind {
    let m = x.c.len();
    let (ema5, ema15) = (ema(&x.c, 5), ema(&x.c, 15));
    let mom: Vec<f64> = (0..m).map(|i| if i >= 14 { x.c[i] / x.c[i - 14] * 100.0 } else { f64::NAN }).collect();
    let (mut dmax, mut dmin) = (vec![0.0; m], vec![0.0; m]);
    for i in 1..m { dmax[i] = (x.h[i] - x.h[i - 1]).max(0.0); dmin[i] = (x.l[i - 1] - x.l[i]).max(0.0); }
    let dem: Vec<f64> = (0..m).map(|i| { if i < 14 { f64::NAN } else { let (a, b) = (sma_at(&dmax, i, 14), sma_at(&dmin, i, 14)); if a + b > 0.0 { a / (a + b) } else { f64::NAN } } }).collect();
    let e14 = ema(&x.c, 14);
    let force: Vec<f64> = (0..m).map(|i| match x.r[i].volume { Some(v) if i > 0 && v > 0.0 => v * (e14[i] - e14[i - 1]), _ => f64::NAN }).collect();
    let (ef, es) = (ema(&x.c, 8), ema(&x.c, 17));
    let macd: Vec<f64> = ef.iter().zip(&es).map(|(a, b)| a - b).collect();
    let msig: Vec<f64> = (0..m).map(|i| sma_at(&macd, i, 9)).collect();
    let (pdi, mdi) = di(x, 14);
    let (pcs_up, pcs_dn) = pcs(x, 9, 0.3);
    Ind { ema5, ema15, mom, dem, force, rsi: rsi(&x.c, 21), macd, msig, pdi, mdi, lsma: lsma(&x.c, 14), pcs_up, pcs_dn }
}

/// +1 buy, -1 sell, 0 none, decided at the close of bar k (the bar that confirms the arrow of bar k - 1).
fn signal(x: &Ctx, v: &Ind, k: usize) -> i32 {
    if k < 60 { return 0; }
    let (f, s) = (&v.ema5, &v.ema15);
    let up_arrow = f[k - 1] > s[k - 1] && f[k - 2] < s[k - 2] && f[k] > s[k];
    let dn_arrow = f[k - 1] < s[k - 1] && f[k - 2] > s[k - 2] && f[k] < s[k];
    if !up_arrow && !dn_arrow { return 0; }
    let blue = [v.mom[k] > 100.0, v.dem[k] > 0.5 && v.force[k] > 0.0, v.rsi[k] > 50.0 && v.macd[k] > v.msig[k] && v.pdi[k] > v.mdi[k]];
    let red = [v.mom[k] <= 100.0, v.force[k] < 0.0, v.rsi[k] < 50.0 && v.macd[k] < v.msig[k] && v.pdi[k] < v.mdi[k]];
    let lup = v.lsma[k] > v.lsma[k - 1];
    let ldn = v.lsma[k] < v.lsma[k - 1];
    if up_arrow && red.iter().all(|r| !r) && blue.iter().filter(|b| **b).count() >= 2 && x.c[k] > x.o[k] && lup && v.pcs_up[k].is_finite() && v.pcs_up[k] < x.l[k] { return 1; }
    if dn_arrow && blue.iter().all(|b| !b) && red.iter().filter(|r| **r).count() >= 2 && x.c[k] < x.o[k] && ldn && v.pcs_dn[k].is_finite() && v.pcs_dn[k] > x.h[k] { return -1; }
    0
}

/// Classic pivot lines [S3, S2, S1, P, R1, R2, R3] of the prior calendar week (Mon-Sun) for every bar; None before the second week.
pub(crate) fn weekly_pivots(x: &Ctx) -> Vec<Option<[f64; 7]>> {
    let m = x.c.len();
    let wk: Vec<i64> = x.r.iter().map(|r| (day_number(&r.date) + 3).div_euclid(7)).collect();
    let mut out = vec![None; m];
    let (mut ph, mut pl, mut pc) = (f64::NAN, f64::NAN, f64::NAN);
    let (mut ch, mut cl, mut cc) = (x.h[0], x.l[0], x.c[0]);
    for i in 0..m {
        if i > 0 {
            if wk[i] != wk[i - 1] { ph = ch; pl = cl; pc = cc; ch = x.h[i]; cl = x.l[i]; } else { ch = ch.max(x.h[i]); cl = cl.min(x.l[i]); }
            cc = x.c[i];
        }
        if ph.is_finite() {
            let p = (ph + pl + pc) / 3.0;
            out[i] = Some([2.0 * p - (2.0 * ph - pl), p - (ph - pl), 2.0 * p - ph, p, 2.0 * p - pl, p + (ph - pl), 2.0 * p + (ph - 2.0 * pl)]);
        }
    }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || to >= x.c.len() || from > to { return None; }
    let sb = super::jb624::getp(id, p, "stop_bars").round() as usize;
    let v = indicators(x);
    let piv = weekly_pivots(x);
    let mut out = vec![];
    // (dir, entry bar, entry price, stop, target)
    let mut pos: Option<(f64, usize, f64, f64, f64)> = None;
    let mut pend: Option<(i32, f64)> = None; // signal direction and stop, filled at the next open
    let mut rev = false; // close the open trade at this bar's open
    for k in from..=to {
        if rev {
            if let Some((d, ei, ep, _, _)) = pos.take() { out.push(day_trade(d, ei, ep, k, x.o[k], "reverse signal", "open", false)); }
            rev = false;
        }
        if let Some((dir, stop)) = pend.take() {
            let d = dir as f64;
            let ep = x.o[k];
            let ok = if dir > 0 { ep > stop } else { ep < stop };
            if ok && pos.is_none() {
                let lines = piv[k].map(|l| if dir > 0 { [l[4], l[5], l[6]] } else { [l[2], l[1], l[0]] });
                let target = lines.and_then(|a| a.into_iter().find(|t| if dir > 0 { *t > ep } else { *t < ep })).unwrap_or(f64::NAN);
                pos = Some((d, k, ep, stop, target));
            }
        }
        if let Some((d, ei, ep, stop, target)) = pos {
            let hit_stop = if d > 0.0 { x.l[k] <= stop } else { x.h[k] >= stop };
            let hit_tgt = target.is_finite() && if d > 0.0 { x.h[k] >= target } else { x.l[k] <= target };
            let stop_px = if d > 0.0 { x.o[k].min(stop) } else { x.o[k].max(stop) };
            let tgt_px = if d > 0.0 { x.o[k].max(target) } else { x.o[k].min(target) };
            let gap_stop = if d > 0.0 { x.o[k] <= stop } else { x.o[k] >= stop };
            let gap_tgt = target.is_finite() && if d > 0.0 { x.o[k] >= target } else { x.o[k] <= target };
            let stop_first = if hit_stop && hit_tgt { if gap_stop { true } else if gap_tgt { false } else { (x.o[k] - stop).abs() <= (target - x.o[k]).abs() } } else { hit_stop };
            if hit_stop && stop_first { out.push(day_trade(d, ei, ep, k, stop_px, "stop", "open", false)); pos = None; }
            else if hit_tgt { out.push(day_trade(d, ei, ep, k, tgt_px, "pivot target", "open", false)); pos = None; }
        }
        if k == to { break; }
        let s = signal(x, &v, k);
        if s != 0 {
            let a = k + 1 - sb;
            let stop = if s > 0 { x.l[a..=k].iter().cloned().fold(f64::MAX, f64::min) } else { x.h[a..=k].iter().cloned().fold(f64::MIN, f64::max) };
            match pos { Some((d, ..)) if d * (s as f64) < 0.0 => { rev = true; pend = Some((s, stop)); } None => pend = Some((s, stop)), _ => {} }
        }
    }
    if let Some((d, ei, ep, _, _)) = pos { out.push(day_trade(d, ei, ep, to, x.c[to], "open at the end of the data", "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(b: &[(f64, f64, f64, f64)]) -> Vec<Row> {
        b.iter().enumerate().map(|(i, &(o, h, l, c))| Row { ticker: "T".into(), date: format!("20{:02}-{:02}-{:02}", 10 + i / 360, (i / 28) % 12 + 1, i % 28 + 1), open: o, high: h, low: l, close: c, volume: Some(1000.0) }).collect()
    }
    #[test]
    fn the_lsma_of_a_straight_line_is_its_last_value_and_a_flat_market_has_no_signal() {
        let c: Vec<f64> = (0..40).map(|i| 100.0 + 2.0 * i as f64).collect();
        let l = lsma(&c, 14);
        assert!((l[30] - c[30]).abs() < 1e-9, "{} {}", l[30], c[30]);
        let b: Vec<(f64, f64, f64, f64)> = (0..200).map(|i| { let p = 100.0 + (i % 2) as f64; (p, p + 1.0, p - 1.0, p) }).collect();
        let r = rows(&b);
        let x = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &x, 0, 199, &Params::new()).unwrap().is_empty());
    }
    #[test]
    fn the_weekly_pivots_use_the_prior_week() {
        // Mon-Fri week 1 (2020-01-06..10): highs 10..14, lows 0..4, last close 3; week 2 starts 2020-01-13
        let mut r = Vec::new();
        for (i, d) in ["2020-01-06", "2020-01-07", "2020-01-08", "2020-01-09", "2020-01-10", "2020-01-13"].iter().enumerate() {
            r.push(Row { ticker: "T".into(), date: d.to_string(), open: 5.0, high: 10.0 + i as f64, low: i as f64, close: if i == 4 { 3.0 } else { 5.0 }, volume: Some(1.0) });
        }
        let x = Ctx::new(&r, &r, &[]);
        let p = weekly_pivots(&x);
        assert!(p[4].is_none());
        let l = p[5].unwrap(); // H 14, L 0, C 3 -> P 17/3
        assert!((l[3] - 17.0 / 3.0).abs() < 1e-9 && (l[4] - (34.0 / 3.0)).abs() < 1e-9 && (l[2] - (34.0 / 3.0 - 14.0)).abs() < 1e-9);
    }
    #[test]
    fn the_channel_line_ratchets_and_a_forced_signal_needs_every_condition() {
        // a steady rise: the up line exists, sits under the low and never falls
        let b: Vec<(f64, f64, f64, f64)> = (0..80).map(|i| { let p = 100.0 + i as f64; (p, p + 1.0, p - 1.0, p + 0.5) }).collect();
        let r = rows(&b);
        let x = Ctx::new(&r, &r, &[]);
        let (up, dn) = pcs(&x, 9, 0.3);
        assert!(dn[79].is_nan() && up[79].is_finite() && up[79] < x.l[79]);
        for i in 20..79 { assert!(up[i + 1] >= up[i], "the up line fell at {i}"); }
        // forced indicators at k = 70: arrow, two blue rows, green candle, rising LSMA, channel under the low
        let k = 70;
        let m = 80;
        let mut v = Ind { ema5: vec![1.0; m], ema15: vec![2.0; m], mom: vec![f64::NAN; m], dem: vec![f64::NAN; m], force: vec![f64::NAN; m], rsi: vec![f64::NAN; m], macd: vec![0.0; m], msig: vec![0.0; m], pdi: vec![0.0; m], mdi: vec![0.0; m], lsma: vec![0.0; m], pcs_up: vec![f64::NAN; m], pcs_dn: vec![f64::NAN; m] };
        v.ema5[k - 2] = 1.0; v.ema15[k - 2] = 2.0; v.ema5[k - 1] = 3.0; v.ema15[k - 1] = 2.0; v.ema5[k] = 3.0; v.ema15[k] = 2.0;
        v.mom[k] = 101.0; v.dem[k] = 0.6; v.force[k] = 1.0;
        v.lsma[k] = 1.0; v.pcs_up[k] = x.l[k] - 1.0;
        assert_eq!(signal(&x, &v, k), 1);
        v.force[k] = -1.0; // a red row cancels the entry
        assert_eq!(signal(&x, &v, k), 0);
        v.force[k] = 1.0; v.lsma[k] = -1.0; // LSMA falling
        assert_eq!(signal(&x, &v, k), 0);
        v.lsma[k] = 1.0; v.pcs_up[k] = x.l[k] + 1.0; // channel line not under the candle
        assert_eq!(signal(&x, &v, k), 0);
    }
    /// K4_CSV=<csv> K4_T=<ticker> K4_DUMP=<out>: trades on one ticker, for authors/catalog-1214/k4/bdfx_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(csv), Ok(tk), Ok(out)) = (std::env::var("K4_CSV"), std::env::var("K4_T"), std::env::var("K4_DUMP")) else { return };
        let mut r: Vec<Row> = Vec::new();
        for l in std::fs::read_to_string(csv).unwrap().lines().skip(1) {
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != tk { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            r.push(Row { ticker: tk.clone(), date: format!("{}-{}-{}", d[2], d[1], d[0]), open: c[2].parse().unwrap(), high: c[3].parse().unwrap(), low: c[4].parse().unwrap(), close: c[5].parse().unwrap(), volume: c.get(6).and_then(|v| v.parse().ok()) });
        }
        r.sort_by(|a, b| a.date.cmp(&b.date));
        let x = Ctx::new(&r, &r, &[]);
        let mut s = String::new();
        for (tag, kv) in [("", ""), ("|stop_bars=4", "stop_bars=4")] {
            let mut p = Params::new();
            if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
            for tr in run(ID, &x, 0, r.len() - 1, &p).unwrap() { s += &format!("{ID}{tag}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.legs[0].px, tr.exit_px, tr.open); }
        }
        std::fs::write(out, s).unwrap();
    }
}
