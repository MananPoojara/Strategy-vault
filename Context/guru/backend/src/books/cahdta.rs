//! Philippe Cahen, "Dynamic Technical Analysis" (Wiley 2001; catalogue row D012625). Book id `cahdta`. The investor/manager rule (printed p.23 and p.61, exit pp.66-67): "You must not take a position before a crossover observed
//! on the stochastic has been confirmed by a crossover on the MACD" on the major unit of time, with the control unit (the next unit down) and the principal unit (the next unit up) in agreement; the trend continues "for as
//! long as the MACD is not overbought/oversold", the position is unwound when the MACD crosses back. Stochastic 14 periods with %K and %D smoothed over 3 with a modified moving average (p.27); MACD 19, 9, 6 "regardless of
//! the unit of time" (p.29). Lane K3 (16 Dec 2026).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;

pub const BOOK: &str = "cahdta";
const ID: &str = "cahdta_stoch_macd";

const NOTE: &str = "[HELD, 5 counted unstated choices (#339/#400) + a declared change of time units (#340)] Printed: stochastic (14; %K and %D smoothed over 3 with a modified moving average) and MACD (19, 9, 6) on the major unit; a stochastic crossover (%K through %D) must be confirmed by a MACD crossover (MACD through its 6-period average) before a position is taken; the control unit (next unit down) and the principal unit (next unit up) must agree (the book's triptych); the position is held while the MACD is not overbought/oversold and is unwound when the MACD crosses back (pp.66-67). Declared adaptation: the book's examples use daily-major triptychs with an hourly control unit; the stock/ETF store has daily bars only, so the major unit is the WEEK, the control unit the DAY and the principal unit the MONTH (the same triptych one step up). Chosen: (1) the confirming MACD crossover must come within `lag` weeks (default 3) after the stochastic crossover (the book gives no maximum); (2) the control-unit confirmation is that the daily MACD (19, 9, 6) is on the same side of its average at the confirming week's close (the book also accepts a judged 'the stochastic will not cross in the next 3 periods'); (3) the principal unit agrees when the book's trend indicator for it, the Bollinger moving average of 20 periods on the typical price (H+L+C)/3 (audit reading of the book's p.35 definition), is not falling (long) or not rising (short) against the previous month, completed months only (the book gives no flatness threshold); (4) no stop-loss is run: the book says a stop is placed on the control unit but gives no level, so the only exit is the MACD crossing back (the exit is the next open). MACD = EMA(9) of closes minus EMA(19), signal EMA(6) (the text prints only '19, 9 and 6' and never names fast, slow and signal: this order is a LABELLED READING, the fifth declared detail, so the card is HELD if the lead counts it above 4) of the MACD; the modified moving average is Wilder's smoothing x = x + (raw - x)/3 seeded with the first raw value; orders fill at the next trading day's open after the week's close; one position at a time, long and short (the book says to do the opposite for the other side). No costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Investor rule: stochastic crossover confirmed by a MACD(19,9,6) crossover on the major unit (week), control unit (day) and principal unit (month) agreeing, out on the opposite MACD crossover", group: "Investor rule", session: 0,
        dir: "Long/Short", status: Status::NotTestable("Held (REV-1216e lead ruling, R4 #339): the card is coded and reference-checked, but the printed rule leaves 5 details unstated: (1) the longest wait for the MACD confirmation after the stochastic crossover (3 weeks); (2) what counts as control-unit agreement (daily MACD on the same side at the week close); (3) what counts as principal-unit agreement (the 20-period Bollinger average of (H+L+C)/3 not falling or rising, no flatness threshold); (4) no stop (the book gives no level); (5) the order of '19, 9 and 6' as fast, slow and signal. More than 4, so it is not offered as a live test."), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"You must not take a position before a crossover observed on the stochastic has been confirmed by a crossover on the MACD\" (p.23); stochastic 14 with %K and %D smoothed over 3 by a modified moving average (p.27), MACD 19, 9, 6 on every unit of time (p.29); the control unit (next unit down) and the principal unit (next unit up) must agree (p.13, p.61)",
            "E|\"On the major unit of time, at the start of the period, wait until you see a crossover between the MACD and its moving average which confirms the one observed between the stochastic and its moving average\" (p.61); shorts are the opposite",
            "X|\"The trend will continue for as long as the MACD is not overbought/oversold\": unwind when the MACD crosses back through its moving average (pp.66-67)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("cahdta", "Cahen investor rule", "stochastic crossover confirmed by MACD, triptych")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![ParamDef { key: "lag", label: "Weeks allowed between the stochastic crossover and the confirming MACD crossover (no maximum printed)", def: 3., min: 1., max: 8., step: 1. }])
}

fn mma(raw: &[f64], n: f64) -> Vec<f64> { let mut o = vec![f64::NAN; raw.len()]; let mut p = f64::NAN; for i in 0..raw.len() { if raw[i].is_nan() { continue; } p = if p.is_nan() { raw[i] } else { p + (raw[i] - p) / n }; o[i] = p; } o }
fn ema(v: &[f64], n: f64) -> Vec<f64> { let a = 2. / (n + 1.); let mut o = vec![f64::NAN; v.len()]; let mut p = f64::NAN; for i in 0..v.len() { if v[i].is_nan() { continue; } p = if p.is_nan() { v[i] } else { p + a * (v[i] - p) }; o[i] = p; } o }
/// (macd, signal) of 19, 9, 6
fn macd(c: &[f64]) -> (Vec<f64>, Vec<f64>) { let (f, s) = (ema(c, 9.), ema(c, 19.)); let m: Vec<f64> = f.iter().zip(&s).map(|(a, b)| a - b).collect(); let g = ema(&m, 6.); (m, g) }
/// %K, %D of the stochastic 14, 3, 3
fn stoch(h: &[f64], l: &[f64], c: &[f64]) -> (Vec<f64>, Vec<f64>) {
    let mut raw = vec![f64::NAN; c.len()];
    for i in 13..c.len() { let hh = h[i - 13..=i].iter().cloned().fold(f64::MIN, f64::max); let ll = l[i - 13..=i].iter().cloned().fold(f64::MAX, f64::min); raw[i] = if hh > ll { 100. * (c[i] - ll) / (hh - ll) } else { 50. }; }
    let k = mma(&raw, 3.); let d = mma(&k, 3.); (k, d)
}
fn days(d: &str) -> Option<i64> {
    let y: i64 = d.get(0..4)?.parse().ok()?; let m: i64 = d.get(5..7)?.parse().ok()?; let dd: i64 = d.get(8..10)?.parse().ok()?;
    let (yy, mm) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let era = yy.div_euclid(400); let yoe = yy - era * 400; let doy = (153 * mm + 2) / 5 + dd - 1; let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146097 + doe - 719468)
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let lag = p.get("lag").copied().unwrap_or(3.) as usize;
    let n = to + 1;
    let dk: Vec<i64> = (0..n).map(|i| days(&x.r[i].date).unwrap_or(0)).collect();
    let wk: Vec<i64> = dk.iter().map(|d| (d + 3).div_euclid(7)).collect(); // weeks start on Monday
    let mk: Vec<i64> = (0..n).map(|i| { let s = &x.r[i].date; s[0..4].parse::<i64>().unwrap_or(0) * 12 + s[5..7].parse::<i64>().unwrap_or(0) }).collect();
    // weekly bars: (last daily index, high, low, close)
    let mut wb: Vec<(usize, f64, f64, f64)> = Vec::new();
    for i in 0..n { if i == 0 || wk[i] != wk[i - 1] { wb.push((i, x.h[i], x.l[i], x.c[i])); } else { let b = wb.last_mut().unwrap(); b.0 = i; b.1 = b.1.max(x.h[i]); b.2 = b.2.min(x.l[i]); b.3 = x.c[i]; } }
    // monthly closes: (last daily index, close)
    let mut mb: Vec<(usize, i64, f64)> = Vec::new();
    for i in 0..n { if i == 0 || mk[i] != mk[i - 1] { mb.push((i, mk[i], x.c[i])); } else { let b = mb.last_mut().unwrap(); b.0 = i; b.2 = x.c[i]; } }
    let wh: Vec<f64> = wb.iter().map(|b| b.1).collect(); let wl: Vec<f64> = wb.iter().map(|b| b.2).collect(); let wc: Vec<f64> = wb.iter().map(|b| b.3).collect();
    let (k, d) = stoch(&wh, &wl, &wc);
    let (m, g) = macd(&wc);
    let (dm, dg) = macd(&x.c[..n]);
    // principal-unit trend indicator, book-literal: the Bollinger moving average of 20 periods on the typical price (H+L+C)/3 of each completed month
    let mut mh: Vec<f64> = Vec::new(); let mut ml: Vec<f64> = Vec::new();
    for i in 0..n { if i == 0 || mk[i] != mk[i - 1] { mh.push(x.h[i]); ml.push(x.l[i]); } else { let k = mh.len() - 1; mh[k] = mh[k].max(x.h[i]); ml[k] = ml[k].min(x.l[i]); } }
    let mc: Vec<f64> = mb.iter().enumerate().map(|(k, b)| (mh[k] + ml[k] + b.2) / 3.).collect();
    let mut out = Vec::new();
    let mut pos: Option<(f64, usize, f64)> = None; // dir, entry bar, entry px
    let (mut last_up, mut last_dn): (Option<usize>, Option<usize>) = (None, None); // week of the last stochastic cross up / down
    for w in 1..wb.len() {
        let end = wb[w].0;
        if k[w].is_nan() || d[w].is_nan() || k[w - 1].is_nan() || d[w - 1].is_nan() { continue; }
        if k[w - 1] <= d[w - 1] && k[w] > d[w] { last_up = Some(w); }
        if k[w - 1] >= d[w - 1] && k[w] < d[w] { last_dn = Some(w); }
        let (mu, md) = (m[w - 1] <= g[w - 1] && m[w] > g[w], m[w - 1] >= g[w - 1] && m[w] < g[w]);
        let ei = end + 1;
        if ei > to { break; }
        if let Some((dir, ebar, ep)) = pos {
            if (dir > 0. && md) || (dir < 0. && mu) {
                if ei >= from { out.push(day_trade(dir, ebar, ep, ei, x.o[ei], "macd cross", "open", false)); }
                pos = None;
            }
        }
        if pos.is_none() && end >= from && (mu || md) {
            let dir = if mu { 1. } else { -1. };
            let st = if mu { last_up } else { last_dn };
            if !matches!(st, Some(s) if w - s <= lag) { continue; }
            // control unit: the daily MACD on the same side at the week's close
            if !((dir > 0. && dm[end] > dg[end]) || (dir < 0. && dm[end] < dg[end])) { continue; }
            // principal unit: 20-month Bollinger average of (H+L+C)/3 of completed months, not falling (long) / not rising (short)
            let nm = mb.iter().rposition(|b| b.1 < mk[end]);
            let Some(nm) = nm else { continue };
            if nm < 20 { continue; }
            let a1: f64 = mc[nm - 19..=nm].iter().sum::<f64>() / 20.; let a0: f64 = mc[nm - 20..nm].iter().sum::<f64>() / 20.;
            if !((dir > 0. && a1 >= a0) || (dir < 0. && a1 <= a0)) { continue; }
            pos = Some((dir, ei, x.o[ei]));
        }
    }
    if let Some((dir, ebar, ep)) = pos { out.push(day_trade(dir, ebar, ep, to, x.c[to], "open", "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cahdta_indicators_and_runs() {
        assert_eq!(days("1970-01-01"), Some(0));
        let c: Vec<f64> = (0..60).map(|i| 100. + (i as f64 * 0.4).sin() * 6.).collect();
        let (m, g) = macd(&c);
        assert!(m[59].is_finite() && g[59].is_finite());
        let rows = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(ID, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().all(|t| t.dir == 1. || t.dir == -1.));
    }
}
