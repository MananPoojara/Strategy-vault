//! Edwards, Magee and Bassetti, "Technical Analysis of Stock Trends" (9th ed.; book ids `dowch`, catalogue rows D012578 and D042147, same text), Ch.5.1 (pdf p.100, printed p.54):
//! Colby's Dow-Theory channel-breakout algorithm: enter long when INDU makes a new 9-day high and TRAN a new 39-day high; close long and enter short when INDU makes a new 22-day low and TRAN a
//! new 166-day low; cover when INDU makes a new 36-day high and TRAN a new 32-day high. Lane K4, 19 Dec 2026. Reference authors/catalog-1214/k4/dowch_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::{mk, target_trades};

pub const BOOK: &str = "dowch";
const ID: &str = "dowch_colby";
pub const SERIES: &[&str] = &["DJ_TRANSPORT"];

const NOTE: &str = "[Declared adaptation (R4 #340) + 4 counted unstated choices (#339/#400)] Printed (Ch.5.1, printed p.54, quoting Colby): 1 enter long when INDU rises to a new 9-trading day high and TRAN to a new 39-trading day high; 2 close long when INDU falls to a new 22-day low and TRAN to a new 166-day low; 3 enter short on the same 22-day and 166-day lows; 4 cover when INDU rises to a new 36-day high and TRAN to a new 32-day high. The book prints no result for it (it quotes the rules 'without further comment', pdf p.100), so nothing is compared (R4 #368). Ours: (1) the test is on closes, and a new N-day high is a close above the highest of the previous N closes (a low likewise); (2) the signal is on the close and the fill is the next open (engine convention); (3) after a cover the card is flat and takes a new entry only from the next bar's signal, never on the cover bar (the long exit and the short entry are one printed condition, so they happen together); (4) one unit, run on the Norgate Dow Jones Industrial Average with the Dow Jones Transportation Average ($DJT) as TRAN, both ending 2020-09-04, DJI only. The 150-day moving average rule of Ch.36 Fig.227 (pdf p.557, same text in D012578 and D042147) is the card mgsys_ma150 (D055460); it is not recoded here. Independent reference: authors/catalog-1214/k4/dowch_ref.py. Missing transport bars: a day on which the DJT file has no bar is NaN in the transport series and a NaN inside a window blocks that signal (the 166-day low waits until the window is clean).";

pub fn catalogue() -> Vec<StrategyDef> {
    let mut v = vec![StrategyDef { id: ID, name: "Colby Dow-Theory channel breakout: INDU 9/22 and TRAN 39/166-day highs and lows, long and short", group: "Ch.5.1 · Dow Theory (Colby algorithm)", dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: SERIES, book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
            "E|\"Enter Long (Buy) when INDU rises to a new 9-trading day high and TRAN rises to a new 39-trading day high\"; \"Enter Short (Sell Short) when INDU falls to a new 22-trading day low and TRAN falls to a new 166-trading day low\" (pdf p.100)",
            "X|\"Close Long (Sell) when INDU falls to a new 22-trading day low and TRAN falls to a new 166-trading day low\"; \"Close Short (Cover) when INDU rises to a new 36-trading day high and TRAN rises to a new 32-trading day high\" (pdf p.100)",
        ] }];
    v.extend(MORE.iter().map(|m| StrategyDef { id: m.0, name: m.1, group: "Trend and oscillator rules", dir: m.2, status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: m.3, claim: None, rules: m.4 }));
    v
}

macro_rules! common { () => { " No result is printed, so nothing is compared (R4 #368). Lane K5, 28 Dec 2026, R4 #1027." } }
type More = (&'static str, &'static str, &'static str, &'static str, &'static [&'static str]);
const MORE: &[More] = &[
    ("dowch_ma200", "Price crosses its 200-day moving average, long and short", "Long/Short",
        concat!("Stop-and-reverse on the close against the simple average; next-open fills. 3 unstated: average type (simple), penetration filter (0; p.415 gives 2% as an example), the buy-on-approach cases b-d are not coded.", common!()),
        &["E|\"When the price line intersects or penetrates the Moving Average Line on the upside, it activates a buy signal\"; \"Short positions are held as long as the price trend remains below the Moving Average\" (pdf p.555)"]),
    ("dowch_ema50", "50-day EMA cross with the average pointing the same way", "Long/Short",
        concat!("Stop-and-reverse; next-open fills. 2 unstated: direction = today's EMA against yesterday's; EMA started with the simple average (p.695).", common!()),
        &["E|\"A buy signal is given when price crosses above the Moving Average and the Moving Average is directed upward. A sell signal is given when price drops below the Moving Average and the Moving Average is directed downward\" (pdf p.693)"]),
    ("dowch_wma5", "5-day weighted moving average changes direction", "Long/Short",
        concat!("Weights 1 to 5; stop-and-reverse; next-open fills; an unchanged average keeps the position. 2 unstated: that reading of a flat day, and the fill.", common!()),
        &["E|\"With a Weighted Moving Average, a buy or sell signal is given when the Weighted Moving Average changes direction\" (pdf p.694)"]),
    ("dowch_macd", "MACD with 8/17/9 to buy and 12/26/9 to sell", "Long/Short",
        concat!("Long when the 8/17 line crosses above its 9-day signal; short when the 12/26 line crosses below its own. Next-open fills. 2 unstated: EMA start, reversal instead of exit only.", common!()),
        &["E|\"two differing sets of values be used, one for the buy-side and another for the sell-side. Both use a 9-period (0.20) signal line\"; buy side 8 and 17, sell side the standard 12 and 26 (pdf p.696-697)"]),
    ("dowch_appel", "Appel MACD overbought/oversold levels (printed 2.5 for the S&P, 1.2 for the NYSE)", "Long/Short",
        concat!("The levels are S&P index points of the 1990s, used as printed (R4 #1027); on a higher index they are reached far more often and on other instruments they have no meaning. 3 unstated: buy when the 12/26 line falls to -level and sell when it rises to +level, reversal as the exit, EMA start.", common!()),
        &["E|\"Gerald Appel ... sets the overbought and oversold signals for the S&P Index as a plus or minus 2.50 on the MACD scale. With the NYSE Index he recommends plus or minus 1.20. When the Differential Line crosses into these areas, a signal is generated for buy or sell\" (pdf p.697)"]),
    ("dowch_keyrev", "Key Reversal Day short: new high, close below the prior close", "Short",
        concat!("Short at that close; buy stop at the reversal day's high (at the open if it gaps over); cover at the close of an opposite Key Reversal Day. 2 unstated: a new high is above the highest high of the last 20 days (a new low likewise); the stop is exactly the high (the book allows slightly above).", common!()),
        &["E|\"a new high in an upmove and then a close below the close of the previous day\"; \"the trader shorts the stock on the close with a stop at the high of the reversal day\" (pdf p.229)",
          "X|\"He may then exit on the profit side on the occurrence of a Key Reversal Day in the opposite direction\" (pdf p.229)"]),
];

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &StrategyDef| def.book == BOOK && def.id != ID,
    label: "The book states these rules for stocks, indices and commodities and prints no result; daily bars of stocks, ETFs and indices are a declared application (the Appel levels are S&P 500 points).",
    basis: "Edwards, Magee and Bassetti, Technical Analysis of Stock Trends, 9th ed., pdf p.229, p.555, p.693-697",
};
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    if id == ID { return Some(("dowch_colby", "Colby Dow-Theory channel breakout", "INDU and TRAN channel breakouts")); }
    MORE.iter().find(|m| m.0 == id).map(|m| (m.0, m.1, m.2))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        "dowch_ma200" => return Some(vec![p("n", "Average length in days (printed 200; 50 also named)", 200., 5., 300., 1.), p("filt", "Penetration filter in per cent (p.415 example 2)", 0., 0., 5., 0.5)]),
        "dowch_ema50" => return Some(vec![p("n", "EMA length in days (printed 50)", 50., 5., 200., 1.)]),
        "dowch_appel" => return Some(vec![p("level", "MACD level (S&P 2.5, NYSE 1.2)", 2.5, 0.1, 100., 0.1)]),
        "dowch_keyrev" => return Some(vec![p("look", "Days for a new high or low", 20., 2., 250., 1.)]),
        "dowch_wma5" | "dowch_macd" => return Some(vec![]),
        _ => {}
    }
    if id != ID { return None; }
    Some(vec![p("li", "Long entry: INDU high days (printed 9)", 9., 2., 100., 1.), p("lt", "Long entry: TRAN high days (printed 39)", 39., 2., 300., 1.),
        p("si", "Short entry and long exit: INDU low days (printed 22)", 22., 2., 100., 1.), p("st", "Short entry and long exit: TRAN low days (printed 166)", 166., 2., 400., 1.),
        p("ci", "Cover: INDU high days (printed 36)", 36., 2., 100., 1.), p("ct", "Cover: TRAN high days (printed 32)", 32., 2., 300., 1.)])
}

/// A close above (hi) or below (!hi) every one of the previous n closes.
fn brk(c: &[f64], i: usize, n: usize, hi: bool) -> bool {
    i >= n && c[i].is_finite() && c[i - n..i].iter().all(|v| v.is_finite() && if hi { c[i] > *v } else { c[i] < *v })
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if from >= to || to >= x.r.len() { return None; }
    if id != ID { return more(id, x, from, to, p); }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d).round().max(2.) as usize;
    let (li, lt, si, st, ci, ct) = (g("li", 9.), g("lt", 39.), g("si", 22.), g("st", 166.), g("ci", 36.), g("ct", 32.));
    let Some(tr) = x.series("DJ_TRANSPORT") else { return Some(vec![]) };
    if tr.len() != x.c.len() { return Some(vec![]); }
    let (mut pos, mut tgt) = (0i8, vec![0i8; x.c.len()]);
    for i in 0..x.c.len() {
        let long = brk(&x.c, i, li, true) && brk(tr, i, lt, true);
        let down = brk(&x.c, i, si, false) && brk(tr, i, st, false);
        let cover = brk(&x.c, i, ci, true) && brk(tr, i, ct, true);
        if pos == 1 && down { pos = -1; } else if pos == -1 { if cover { pos = 0; } } else if pos == 0 { if down { pos = -1; } else if long { pos = 1; } }
        tgt[i] = pos;
    }
    Some(target_trades(x, &tgt, from, to, true, "Colby exit"))
}

/// EMA with exponent 2/(n+1), started with the simple average of the first n values (p.695).
fn ema(v: &[f64], n: usize) -> Vec<f64> {
    let mut out = vec![f64::NAN; v.len()];
    let Some(s) = v.iter().position(|x| x.is_finite()) else { return out };
    if s + n > v.len() { return out; }
    let k = 2. / (n as f64 + 1.);
    let mut e = v[s..s + n].iter().sum::<f64>() / n as f64;
    for i in s + n - 1..v.len() { if i >= s + n { e += k * (v[i] - e); } out[i] = e; }
    out
}

/// +1 when a crosses above b on bar i, -1 when it crosses below, else 0 (NaN never crosses).
fn cross(a: &[f64], b: &[f64], i: usize) -> i8 {
    if a[i - 1] <= b[i - 1] && a[i] > b[i] { 1 } else if a[i - 1] >= b[i - 1] && a[i] < b[i] { -1 } else { 0 }
}

/// Target position per bar for the stop-and-reverse cards.
fn targets(id: &str, c: &[f64], p: &Params) -> Option<Vec<i8>> {
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let n = c.len();
    let line = |a: usize, b: usize| -> Vec<f64> { let (x, y) = (ema(c, a), ema(c, b)); x.iter().zip(&y).map(|(x, y)| x - y).collect() };
    let mut tgt = vec![0i8; n];
    let mut pos = 0i8;
    let mut walk = |sig: &dyn Fn(usize) -> i8| for i in 1..n { let s = sig(i); if s != 0 { pos = s; } tgt[i] = pos; };
    match id {
        "dowch_ma200" => {
            let len = (g("n", 200.).round() as usize).max(2);
            let (m, f) = (crate::connors::sma(c, len), g("filt", 0.) / 100.);
            walk(&|i| if c[i] > m[i] * (1. + f) { 1 } else if c[i] < m[i] * (1. - f) { -1 } else { 0 });
            // R4 #930: the side on the first known bar is not a signal
            super::rbtie::drop_first_state(&mut tgt, m.iter().position(|v| v.is_finite()).unwrap_or(n));
        }
        "dowch_ema50" => {
            let m = ema(c, (g("n", 50.).round() as usize).max(2));
            walk(&|i| { let s = cross(c, &m, i); if (s == 1 && m[i] > m[i - 1]) || (s == -1 && m[i] < m[i - 1]) { s } else { 0 } });
        }
        "dowch_wma5" => {
            let w: Vec<f64> = (0..n).map(|i| if i < 4 { f64::NAN } else { (0..5).map(|k| c[i - 4 + k] * (k + 1) as f64).sum::<f64>() / 15. }).collect();
            // +1 rising, -1 falling; a signal only where the direction turns
            let mut dir = vec![0i8; n];
            for i in 1..n { dir[i] = if w[i] > w[i - 1] { 1 } else if w[i] < w[i - 1] { -1 } else { dir[i - 1] }; }
            walk(&|i| if dir[i - 1] != 0 && dir[i] != dir[i - 1] { dir[i] } else { 0 });
        }
        "dowch_macd" => {
            let (buy, sell) = (line(8, 17), line(12, 26));
            let (bs, ss) = (ema(&buy, 9), ema(&sell, 9));
            walk(&|i| if cross(&buy, &bs, i) == 1 { 1 } else if cross(&sell, &ss, i) == -1 { -1 } else { 0 });
        }
        "dowch_appel" => {
            let (m, l) = (line(12, 26), g("level", 2.5));
            walk(&|i| if m[i - 1] > -l && m[i] <= -l { 1 } else if m[i - 1] < l && m[i] >= l { -1 } else { 0 });
        }
        _ => return None,
    }
    Some(tgt)
}

fn more(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != "dowch_keyrev" { return targets(id, &x.c, p).map(|t| target_trades(x, &t, from, to, true, "opposite signal")); }
    let look = (p.get("look").copied().unwrap_or(20.).round() as usize).max(2);
    let top = |i: usize| i >= look && x.c[i] < x.c[i - 1] && x.h[i - look..i].iter().all(|v| x.h[i] > *v);
    let bottom = |i: usize| i >= look && x.c[i] > x.c[i - 1] && x.l[i - look..i].iter().all(|v| x.l[i] < *v);
    let (mut out, mut cur) = (vec![], None::<usize>);
    for i in from..=to {
        if let Some(e) = cur {
            let stop = x.h[e];
            if x.h[i] >= stop { out.push(mk(-1., e, x.c[e], "close", i, x.o[i].max(stop), "stop at the reversal day's high", false, e)); cur = None; }
            else if bottom(i) { out.push(mk(-1., e, x.c[e], "close", i, x.c[i], "opposite Key Reversal Day", false, e)); cur = None; }
            else { continue; }
        }
        if top(i) { cur = Some(i); }
    }
    if let Some(e) = cur { out.push(mk(-1., e, x.c[e], "close", to, x.c[to], "open", true, e)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn a_joint_new_high_goes_long_and_a_joint_new_low_reverses() {
        let n = 400;
        let path: Vec<f64> = (0..n).map(|i| if i < 200 { 100. + i as f64 } else { 300. - (i - 200) as f64 * 1.5 }).collect();
        let r: Vec<Row> = (0..n).map(|i| Row { ticker: "DJI".into(), date: format!("{}-{:02}-{:02}", 1990 + i / 300, 1 + (i % 300) / 25, 1 + i % 25), open: path[i], high: path[i], low: path[i], close: path[i], volume: None }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert("DJ_TRANSPORT".into(), path.clone());
        let t = run(ID, &x, 0, n - 1, &Params::new()).unwrap();
        assert!(t.iter().any(|t| t.dir == 1.0) && t.iter().any(|t| t.dir == -1.0), "{t:?}");
    }
    fn ctx(bars: &[(f64, f64, f64)]) -> Vec<Row> {
        bars.iter().enumerate().map(|(i, &(h, l, c))| Row { ticker: "X".into(), date: format!("2000-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: c, high: h, low: l, close: c, volume: None }).collect()
    }
    #[test]
    fn key_reversal_shorts_the_close_and_stops_at_the_high() {
        let r = ctx(&[(10., 9., 10.), (11., 10., 11.), (12., 10., 10.5), (11., 10., 10.), (13., 10., 12.5)]);
        let x = Ctx::new(&r, &r, &[]);
        let mut p = Params::new();
        p.insert("look".into(), 2.);
        let t = run("dowch_keyrev", &x, 0, 4, &p).unwrap();
        assert_eq!((t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (10.5, 4, 12.5));
    }
    #[test]
    fn a_turn_down_then_up_reverses_the_trend_cards() {
        let path: Vec<f64> = (0..600).map(|i| if i < 300 { 1000. - i as f64 } else { 700. + (i - 300) as f64 * 2. }).collect();
        for id in ["dowch_ma200", "dowch_ema50", "dowch_wma5", "dowch_macd"] {
            let t = targets(id, &path, &Params::new()).unwrap();
            assert_eq!(t[340], 1, "{id}"); // soon after the turn, before rounding noise decides a converged MACD
        }
        let fall: Vec<f64> = (0..100).map(|i| if i < 50 { 500. } else { 500. - (i - 50) as f64 * 3. }).collect();
        assert_eq!(targets("dowch_appel", &fall, &Params::new()).unwrap()[99], 1);
    }
    /// K4_DJI=<DJI csv> K4_DJT=<DJT csv> K4_DUMP=<out>: Norgate files, trades for authors/catalog-1214/k4/dowch_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(out), Ok(a), Ok(b)) = (std::env::var("K4_DUMP"), std::env::var("K4_DJI"), std::env::var("K4_DJT")) else { return };
        let rd = |f: String| -> Vec<(String, f64, f64, f64, f64)> { std::fs::read_to_string(f).unwrap().lines().skip(1).map(|l| { let c: Vec<f64> = l.split(',').skip(3).take(4).map(|v| v.trim_matches('"').parse().unwrap()).collect(); let d = l.split(',').next().unwrap().trim_matches('"'); (format!("{}-{}-{}", &d[0..4], &d[4..6], &d[6..8]), c[0], c[1], c[2], c[3]) }).collect() };
        let (ji, jt) = (rd(a), rd(b));
        let tm: std::collections::HashMap<&str, f64> = jt.iter().map(|r| (r.0.as_str(), r.4)).collect();
        let rows: Vec<Row> = ji.iter().filter(|r| tm.contains_key(r.0.as_str())).map(|r| Row { ticker: "DJI".into(), date: r.0.clone(), open: r.1, high: r.2, low: r.3, close: r.4, volume: None }).collect();
        let tr: Vec<f64> = rows.iter().map(|r| tm[r.date.as_str()]).collect();
        let mut x = Ctx::new(&rows, &rows, &[]);
        x.extra.insert("DJ_TRANSPORT".into(), tr);
        let mut s = String::new();
        for t in run(ID, &x, 0, rows.len() - 1, &Params::new()).unwrap().into_iter().filter(|t| !t.open) { s += &format!("{}\t{}\t{}\t{:.6}\t{:.6}\n", t.dir, rows[t.legs[0].i].date, rows[t.exit_i].date, t.legs[0].px, t.exit_px); }
        std::fs::write(out, s).unwrap();
    }
}
