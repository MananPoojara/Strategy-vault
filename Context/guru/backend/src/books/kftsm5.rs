//! Perry J. Kaufman, Trading Systems and Methods, 5th ed. (2013), D016390 = D010791. Book id `kftsm`, rules the 4th-edition
//! module (kftsm.rs) does not hold. Lane K1, R4 #1008 (28 Dec 2026). Page numbers are PDF pages (printed + 20).
use crate::connors::{rsi, Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::tselhs::Book;

pub const REVIEWED: &[&str] = &["kftsm5_force13", "kftsm5_vwmacd", "kftsm5_stokes_rsi2d", "kftsm5_fade_fast"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const GROUP: &str = "Kaufman, Trading Systems and Methods 5th ed.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, dir, needs_volume, rules, notes| StrategyDef { id, name, group: GROUP, session: 0, dir, status: Status::Live, needs_volume, needs_vix: false, needs_series: &[], book: "kftsm", rules, notes, claim: None };
    vec![
        d("kftsm5_force13", "Kaufman / Elder Force Index, 13-day average: long above zero, short below", "Both", true, &[
            "F|\"Force Index = (Close_t - Close_t-1) x Volume_t\"; \"for longer-term analysis, a 13-day EMA (smoothing constant 0.1428) should be used\" (5th ed., PDF p.556)",
            "E|\"the 13-day value is treated as a trend, giving a buy signal when it crosses above zero and a sell when it crosses below zero\" (5th ed., PDF p.556)",
            "X|\"Signals remain in effect until the smoothed Force Index crosses the zero line in the other direction\" (5th ed., PDF p.556)"],
          "[Declared readings] The order is filled at the close of the crossing day. The average starts at the first day's value with the printed constant 0.1428. No position before the first crossing inside the window. NDX has no volume before 1998-10-07 and from 2026-09-25 (data of 28 Dec 2026): on those days the card gives no new signal and keeps the side it holds."),
        d("kftsm5_vwmacd", "Kaufman volume-weighted MACD (12, 26) crossing its signal line", "Both", true, &[
            "F|\"the closing prices for each day are multiplied by the corresponding volume, and each moving average is normalized by the average volume over the same period. The recommended calculation periods are 12 and 26 days\" (5th ed., PDF p.563)",
            "F|The signal line is \"the exponentially smoothed VWMACD line using a 0.20 smoothing constant\" (5th ed., PDF p.563-564)",
            "E|\"enter a new long position when the VWMACD crosses above the signal line, and the opposite for shorts\" (5th ed., PDF p.564)",
            "X|\"and the opposite for shorts\" (5th ed., PDF p.564): the opposite crossing closes the trade and reverses it"],
          "[Declared readings] Each average is sum(close x volume) / sum(volume), as in the printed formula. The order is filled at the close of the crossing day. The signal line starts at the first VWMACD value. No position before the first crossing inside the window. NDX has no volume before 1998-10-07 and from 2026-09-25 (data of 28 Dec 2026): on those days the card gives no new signal and keeps the side it holds."),
        d("kftsm5_stokes_rsi2d", "Kaufman / Stokes RSI of 2-day changes: fade 10 and 90, one day", "Both", false, &[
            "F|The 2-day RSI \"replaces each 1-day closing price change with a 2-day change; otherwise, the calculations and the number of data points are the same\" (5th ed., PDF p.409)",
            "E|\"Buy on the next close when the 2-day RSI penetrates the threshold of 10 moving lower. Sell short on the next close when the 2-day RSI penetrates the threshold of 90 moving higher\" (5th ed., PDF p.409)",
            "X|\"Exit one day later on the close\" (5th ed., PDF p.409)"],
          "[Declared readings] One unstated choice: the RSI length, 14 (Wilder), read from \"otherwise the same\"; \"2-day\" is the span of each price change, not the RSI length. A signal while a trade is open or waiting is ignored. The page's scaling-in table is not coded. Very few trades at 14: 5 on SPY, 3 on QQQ, 7 on NDX over the full daily history (data of 28 Dec 2026); no conclusion follows from so few. Text and figure differ: Figure 9.12a (5th ed., PDF p.410) is labelled RSI(2)<10 / RSI(2)>90 for this rule; set the RSI length to 2 to run it as labelled (2-day changes kept; the figure does not say)."),
        d("kftsm5_fade_fast", "Kaufman: fade the fast average inside the slow average's trend", "Both", false, &[
            "E|\"Buy when the slow average is up and the fast average turns down. Sell short when the slow average is down and the fast average turns up\" (5th ed., PDF p.970)",
            "X|\"Exit the long position when the slow average turns down. Cover the short position when the slow average turns up\" (5th ed., PDF p.970)",
            "A|PDF p.971 prints for NASDAQ futures: 72 trades, 47% profitable, profit factor 2.26 (moving average alone: 212 trades, 35%, 1.51), with no lengths stated."],
          "[Declared readings] Two unstated choices: fast length 5 and slow length 40 (the pairing the book uses on PDF p.438); they were not fitted to the printed table. Simple averages; an average is up or down by its last one-day change (no change keeps the direction). Orders at the close."),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "kftsm5_force13" => ("kftsm5_force13", "Kaufman / Elder Force Index trend", "13-day"),
        "kftsm5_vwmacd" => ("kftsm5_vwmacd", "Kaufman volume-weighted MACD", "12 / 26"),
        "kftsm5_stokes_rsi2d" => ("kftsm5_stokes_rsi2d", "Kaufman / Stokes 2-day-change RSI", "10 / 90"),
        "kftsm5_fade_fast" => ("kftsm5_fade_fast", "Kaufman fade-the-fast-trend", "5 / 40"),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(match id {
        "kftsm5_force13" => vec![p("n", "Average days", 13., 2., 100., 1.)],
        "kftsm5_vwmacd" => vec![p("fast", "Fast days", 12., 2., 100., 1.), p("slow", "Slow days", 26., 3., 300., 1.), p("k", "Signal smoothing constant", 0.20, 0.01, 1., 0.01)],
        "kftsm5_stokes_rsi2d" => vec![p("n", "RSI length (14; 2 = RSI(2) as labelled in Figure 9.12a, 5th ed. PDF p.410)", 14., 2., 100., 1.), p("low", "Buy below", 10., 1., 49., 1.), p("high", "Sell above", 90., 51., 99., 1.)],
        "kftsm5_fade_fast" => vec![p("fast", "Fast average days", 5., 2., 100., 1.), p("slow", "Slow average days", 40., 3., 300., 1.)],
        _ => return None,
    })
}

/// Exponential average that starts at the first finite value.
fn smooth(v: &[f64], a: f64) -> Vec<f64> {
    let mut last = f64::NAN;
    v.iter().map(|&x| { if x.is_finite() { last = if last.is_nan() { x } else { last + a * (x - last) }; } last }).collect()
}

/// Always-in: at the close where `v` changes sign, take that side. Zero keeps the previous side.
fn sign_cross(x: &Ctx, v: &[f64], from: usize, to: usize) -> Vec<Trade> {
    let mut pos = Book::new();
    let mut side = 0.0;
    for t in 0..=to {
        let s = if v[t] > 0.0 { 1.0 } else if v[t] < 0.0 { -1.0 } else { side };
        if s != side && side != 0.0 && t >= from { pos.enter(s, t, x.c[t], "close"); }
        side = s;
    }
    pos.done(to, x.c[to])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(0., |d| d.def));
    let len = |k: &str| g(k).round().max(1.) as usize;
    let n = x.r.len();
    let vol = |t: usize| x.r[t].volume.unwrap_or(f64::NAN);
    Some(match id {
        "kftsm5_force13" => {
            let raw: Vec<f64> = (0..n).map(|t| if t == 0 { f64::NAN } else { (x.c[t] - x.c[t - 1]) * vol(t) }).collect();
            // The printed constant for 13 days is 0.1428, a truncation of 2/(13+1).
            let a = if len("n") == 13 { 0.1428 } else { 2.0 / (len("n") as f64 + 1.0) };
            sign_cross(x, &smooth(&raw, a), from, to)
        }
        "kftsm5_vwmacd" => {
            let vw = |t: usize, m: usize| {
                if t + 1 < m { return f64::NAN; }
                let (pv, v) = (t + 1 - m..=t).fold((0.0, 0.0), |(pv, v), i| (pv + x.c[i] * vol(i), v + vol(i)));
                if v > 0.0 { pv / v } else { f64::NAN }
            };
            let line: Vec<f64> = (0..n).map(|t| vw(t, len("fast")) - vw(t, len("slow"))).collect();
            let signal = smooth(&line, g("k"));
            let diff: Vec<f64> = line.iter().zip(&signal).map(|(a, b)| a - b).collect();
            sign_cross(x, &diff, from, to)
        }
        "kftsm5_stokes_rsi2d" => {
            // Differences of this series are the 2-day changes c[t] - c[t-2].
            let pair: Vec<f64> = (0..n).map(|t| x.c[t] + x.c[t.saturating_sub(1)]).collect();
            let r = rsi(&pair, len("n"));
            let (low, high) = (g("low"), g("high"));
            let mut pos = Book::new();
            let mut pend = 0.0;
            for t in from.max(1)..=to {
                if pos.entry_bar().is_some_and(|e| t > e) { pos.exit(t, x.c[t], "one day later"); }
                if pend != 0.0 { pos.enter(pend, t, x.c[t], "close"); pend = 0.0; continue; }
                if t == to { break; }
                if pos.side() == 0.0 {
                    if r[t - 1] >= low && r[t] < low { pend = 1.0; } else if r[t - 1] <= high && r[t] > high { pend = -1.0; }
                }
            }
            pos.done(to, x.c[to])
        }
        _ => {
            let (fast, slow) = (crate::connors::sma(&x.c, len("fast")), crate::connors::sma(&x.c, len("slow")));
            let dir = |m: &[f64], t: usize, was: f64| if m[t] > m[t - 1] { 1.0 } else if m[t] < m[t - 1] { -1.0 } else { was };
            let (mut df, mut ds) = (0.0, 0.0);
            let mut pos = Book::new();
            for t in 1..=to {
                let was = df;
                df = dir(&fast, t, df);
                ds = dir(&slow, t, ds);
                if t < from { continue; }
                if pos.side() != 0.0 && ds == -pos.side() { pos.exit(t, x.c[t], "slow average turned"); }
                if ds != 0.0 && was == ds && df == -ds { pos.enter(ds, t, x.c[t], "close"); }
            }
            pos.done(to, x.c[to])
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kaufman5_first_four() {
        let mut r = super::super::sctraub::tests::bars(3000);
        for (i, b) in r.iter_mut().enumerate() { b.volume = Some(1000. + (i % 7) as f64 * 100.); }
        let x = Ctx::new(&r, &r, &[]);
        for id in REVIEWED {
            let t = run(id, &x, 100, r.len() - 1, &Params::new()).unwrap();
            assert!(!t.is_empty() || *id == "kftsm5_stokes_rsi2d", "{id}");
            assert!(t.iter().all(|z| z.legs[0].i >= 100 && z.exit_i >= z.legs[0].i), "{id}");
            if *id == "kftsm5_stokes_rsi2d" { assert!(t.iter().all(|z| z.open || z.exit_i == z.legs[0].i + 1)); }
        }
    }
    /// Reference dump for the lane's Python check: KF5_CSV=<file of one ticker: date,close,volume> KF5_OUT=<dir>.
    #[test]
    #[ignore]
    fn dump() {
        let csv = std::fs::read_to_string(std::env::var("KF5_CSV").unwrap()).unwrap();
        let r: Vec<crate::Row> = csv.lines().map(|l| { let f: Vec<&str> = l.split(',').collect(); let c = f[1].parse().unwrap(); crate::Row { ticker: "T".into(), date: f[0].into(), open: c, high: c, low: c, close: c, volume: f[2].parse().ok() } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        for id in REVIEWED {
            let t = run(id, &x, 0, r.len() - 1, &Params::new()).unwrap();
            let s: String = t.iter().map(|z| format!("{},{},{},{}\n", z.dir as i8, r[z.legs[0].i].date, r[z.exit_i].date, z.open as u8)).collect();
            std::fs::write(format!("{}/{id}.csv", std::env::var("KF5_OUT").unwrap()), s).unwrap();
        }
    }
}

// Instrument admission: Kaufman 5th ed. (R4 #1008, lane K1).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "kftsm" && reviewed(def.id),
    label: "Kaufman states these rules for price series in general (NASDAQ futures for the printed fade table). Runs on indices, ETFs and stocks, US and India, are a declared application.",
    basis: "Perry J. Kaufman, Trading Systems and Methods, 5th ed., PDF pp.409, 556, 563-564, 970-971, read from the page images (R4 #1008, lane K1)",
};
