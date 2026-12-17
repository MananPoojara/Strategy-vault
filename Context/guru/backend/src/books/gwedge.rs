//! Lane K1 (17 Dec 2026, D044244): Ned Gandevani, "Winning Edge Trading" (Wiley 2009), ch.10-13, pdf pp.133-149, 153, 162-165.
//! Book id `gwedge`. Entry on a divergence of price and the detrended price oscillator DPO(4) at two consecutive pivots with the RSI(14) crossing the 30 (70) line between them; a two-point stop beyond the
//! pivot and an exit when the 9-bar average crosses the 18-bar average (1-minute bars); the daily variant exits and reverses on the opposite signal. HELD (more than four counted choices).
//! Independent reference: authors/titles-1030/K1w/k1_gw_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "gwedge";

const NOTE: &str = "[Declared readings] The book reports one e-mini trade each way (Table 11.4, p.149: +$587.50 long and short) and a few daily examples; none is shown as a result of this card. HELD (R4 #404): six counted unstated choices (the SPY swap is a labelled adaptation, not counted, R4 #476), over the limit of four: (1) a pivot is a bar whose low (high) is strictly below (above) the two bars on each side, confirmed two bars later; (2) the two pivots are consecutive ones at most 60 one-minute bars (30 daily bars) apart; (3) the RSI(14) (Wilder, from the first 14 changes of the session) must have crossed under 30 (over 70) on a bar after the first pivot up to the confirmation of the second; (4) DPO(4) = the close three bars back less the 4-bar average of closes ending at the bar (the TradeStation form); (5) the entry fills at the open of the bar after the second pivot is confirmed, and the exit on the average cross at the next open; (6) the two-point stop is scaled to SPY by price (2 x entry open / 800, the e-mini level of the book's example; R4 #380 / #457) and is placed beyond the second pivot; SPY minutes replace the e-mini (labelled adaptation, R4 #476), indicators restart each session and every trade closes at the session's last close (conventions). The daily variant (stop-and-reverse on the opposite signal, no stop) is run on the daily bars of SPY and QQQ. Plus engine conventions (#404), not counted: a signal is ignored while a position is open; a minute that opens beyond the stop fills at its open.";

const R1: &[&str] = &[
    "F|\\\"a bullish divergence between the price bars and DPO ... confirmed by the RSI crossing under the oversold 30 percent boundary\\\" (p.145); DPO length 4, RSI length 14 (Tables 11.1-11.2)",
    "E|the entry on the divergence of the second pivot, with \\\"two points below the lower low for a long signal\\\" as the stop (p.148)",
    "X|\\\"if the fast moving average crosses under the slow one\\\" exit longs; fast 9, slow 18 (p.145, Table 11.3)"];
const R2: &[&str] = &[
    "F|\\\"a bullish divergence between the price bars and DPO ... confirmed by the RSI crossing under the oversold 30 percent boundary\\\" (p.145); DPO length 4, RSI length 14 (Tables 11.1-11.2)",
    "E|the same entry signal on daily bars (pp.135-137, 162-165)",
    "X|\\\"we sell two contracts to exit one long position and initiate a new short position\\\" (p.164)"];

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id: &'static str, name: &'static str, rules: &'static [&'static str]| StrategyDef { id, name, group: "Gandevani Winning Edge Trading · DPO/RSI divergence",
        session: 0, dir: "Both", status: Status::NotTestable("held (R4 #404): six counted choices, over the limit of four (the pivot, the pivot spacing, the RSI window, the DPO form, the fills, the scaled stop); no result is published; the card keeps the rule and the reference check"), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules,
        notes: NOTE, claim: None };
    vec![d("gandevani_edge_1min", "Gandevani Winning Edge on 1-minute bars: DPO/RSI divergence, stop beyond the pivot, exit on the 9/18 average cross", R1),
        d("gandevani_edge_daily", "Gandevani Winning Edge daily variant: DPO/RSI divergence, exit and reverse on the opposite signal", R2)]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    matches!(id, "gandevani_edge_1min" | "gandevani_edge_daily").then_some(("gandevani_edge", "Gandevani Winning Edge", "Winning Edge Trading"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        "gandevani_edge_1min" => Some(vec![pd("s", "Pivot strength, bars each side (2) [labelled]", 2., 1., 5., 1.), pd("sep", "Largest distance between the pivots, bars (60) [labelled]", 60., 10., 200., 5.)]),
        "gandevani_edge_daily" => Some(vec![pd("s", "Pivot strength, bars each side (2) [labelled]", 2., 1., 5., 1.), pd("sep", "Largest distance between the pivots, bars (30) [labelled]", 30., 10., 200., 5.)]),
        _ => None,
    }
}

fn rsi14(c: &[f64]) -> Vec<f64> {
    let mut r = vec![f64::NAN; c.len()];
    if c.len() <= 14 { return r; }
    let (mut ag, mut al) = (0.0, 0.0);
    for t in 1..=14 { let d = c[t] - c[t - 1]; if d > 0.0 { ag += d } else { al -= d } }
    ag /= 14.0; al /= 14.0;
    r[14] = if al == 0.0 { 100.0 } else { 100.0 - 100.0 / (1.0 + ag / al) };
    for t in 15..c.len() {
        let d = c[t] - c[t - 1];
        ag = (ag * 13.0 + d.max(0.0)) / 14.0; al = (al * 13.0 + (-d).max(0.0)) / 14.0;
        r[t] = if al == 0.0 { 100.0 } else { 100.0 - 100.0 / (1.0 + ag / al) };
    }
    r
}
fn dpo4(c: &[f64]) -> Vec<f64> {
    (0..c.len()).map(|t| if t < 3 { f64::NAN } else { c[t - 3] - (c[t - 3] + c[t - 2] + c[t - 1] + c[t]) / 4.0 }).collect()
}
fn sma(c: &[f64], k: usize) -> Vec<f64> { (0..c.len()).map(|t| if t + 1 < k { f64::NAN } else { c[t + 1 - k..=t].iter().sum::<f64>() / k as f64 }).collect() }

/// Signals (confirmation bar, direction, the pivot's extreme price) over one run of bars.
fn signals(h: &[f64], l: &[f64], c: &[f64], s: usize, sep: usize) -> Vec<(usize, f64, f64)> {
    let (rsi, dpo) = (rsi14(c), dpo4(c));
    let mut out = vec![];
    let (mut pl, mut ph): (Option<usize>, Option<usize>) = (None, None);
    for q in 2 * s..c.len() {
        let p = q - s;
        if p < s { continue; }
        let is_lo = (1..=s).all(|k| l[p] < l[p - k] && l[p] < l[p + k]);
        let is_hi = (1..=s).all(|k| h[p] > h[p - k] && h[p] > h[p + k]);
        if is_lo {
            if let Some(a) = pl {
                let crossed = (a + 1..=q).any(|t| t >= 1 && rsi[t - 1] >= 30.0 && rsi[t] < 30.0);
                if p - a <= sep && l[p] < l[a] && dpo[p] > dpo[a] && crossed { out.push((q, 1.0, l[p])); }
            }
            pl = Some(p);
        }
        if is_hi {
            if let Some(a) = ph {
                let crossed = (a + 1..=q).any(|t| t >= 1 && rsi[t - 1] <= 70.0 && rsi[t] > 70.0);
                if p - a <= sep && h[p] > h[a] && dpo[p] < dpo[a] && crossed { out.push((q, -1.0, h[p])); }
            }
            ph = Some(p);
        }
    }
    out
}

fn intraday(x: &Ctx, from: usize, to: usize, s: usize, sep: usize) -> Vec<Trade> {
    let mut out = vec![];
    for i in from..=to {
        let Some(m) = crate::intraday_w2b::day(x, i) else { continue };
        let (o, h, l, c): (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>) = (m.iter().map(|b| b.o).collect(), m.iter().map(|b| b.h).collect(), m.iter().map(|b| b.l).collect(), m.iter().map(|b| b.c).collect());
        let n = c.len();
        if n < 20 { continue; }
        let (f9, s18) = (sma(&c, 9), sma(&c, 18));
        let sig = signals(&h, &l, &c, s, sep);
        let mut busy = 0usize; // first bar a new entry may be taken from
        for &(q, d, ext) in &sig {
            if q + 1 >= n || q + 1 < busy { continue; }
            let ep = o[q + 1];
            let stop = ext - d * 2.0 * ep / 800.0;
            if (ep - stop) * d <= 0.0 { continue; }
            let (mut xi, mut xp, mut why) = (n - 1, c[n - 1], "close");
            for t in q + 1..n {
                if (o[t] - stop) * d <= 0.0 && t > q + 1 { xi = t; xp = o[t]; why = "stop"; break; }
                if (if d > 0.0 { l[t] <= stop } else { h[t] >= stop }) { xi = t; xp = stop; why = "stop"; break; }
                if t + 1 < n && t >= 18 && (if d > 0.0 { f9[t] < s18[t] && f9[t - 1] >= s18[t - 1] } else { f9[t] > s18[t] && f9[t - 1] <= s18[t - 1] }) { xi = t + 1; xp = o[t + 1]; why = "average cross"; break; }
            }
            busy = xi + 1;
            out.push(crate::intraday::day_trade(d, i, ep, i, xp, why, "close", false));
        }
    }
    out
}

fn daily(x: &Ctx, from: usize, to: usize, s: usize, sep: usize) -> Vec<Trade> {
    let n = to + 1;
    let sig = signals(&x.h[..n], &x.l[..n], &x.c[..n], s, sep);
    let mut out = vec![];
    let mut pos: Option<(f64, usize, f64)> = None;
    let mut push = |d: f64, ei: usize, ep: f64, xi: usize, xp: f64, open: bool| if ei >= from {
        out.push(Trade { dir: d, legs: vec![Leg { i: ei, px: ep, w: 1.0 }], exit_i: xi, exit_px: xp, reason: if open { "open".into() } else { "reverse".into() }, entry_kind: "close", signal_i: xi, open, exits: vec![] });
    };
    for &(q, d, _) in &sig {
        if q + 1 >= n { continue; }
        match pos { Some((pd, _, _)) if pd == d => continue, Some((pd, ei, ep)) => { push(pd, ei, ep, q + 1, x.o[q + 1], false); } None => {} }
        pos = Some((d, q + 1, x.o[q + 1]));
    }
    if let Some((pd, ei, ep)) = pos { push(pd, ei, ep, to, x.c[to], true); }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if to >= x.c.len() || from > to { return None; }
    let g = |k: &str| super::jb624::getp(id, p, k);
    match id {
        "gandevani_edge_1min" => Some(if x.minutes.is_none() { vec![] } else { intraday(x, from, to, g("s").round() as usize, g("sep").round() as usize) }),
        "gandevani_edge_daily" => Some(daily(x, from, to, g("s").round() as usize, g("sep").round() as usize)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rsi_and_dpo_follow_their_definitions() {
        let c: Vec<f64> = (0..20).map(|k| 100.0 + k as f64).collect();
        assert_eq!(rsi14(&c)[14], 100.0);
        assert!((dpo4(&c)[5] - (102.0 - (102.0 + 103.0 + 104.0 + 105.0) / 4.0)).abs() < 1e-12);
    }
    #[test]
    fn a_monotone_fall_has_no_pivot_and_no_signal() {
        // falling run, a pivot low, a bounce, a lower pivot low with the RSI having crossed under 30
        let mut c = vec![100.0; 3];
        for k in 1..=20 { c.push(100.0 - k as f64 * 1.0); }
        let l: Vec<f64> = c.iter().map(|v| v - 0.2).collect();
        let h: Vec<f64> = c.iter().map(|v| v + 0.2).collect();
        // no pivot in a monotone fall: no signal
        assert!(signals(&h, &l, &c, 2, 60).is_empty());
    }
    /// K1_GW_OUT=<csv> VAULT_US=.. VAULT_IDX=.. VAULT_M1_DIR=.. cargo test --release k1_gw_dump -- --ignored; then
    /// authors/titles-1030/K1w/cmp_ref.py k1_gw_ref. Every trade of the rule (default and two labelled options) on the minute tickers.
    #[test]
    #[ignore]
    fn k1_gw_dump() {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K1_GW_OUT").unwrap()).unwrap());
        for (file, t, ids) in [("VAULT_US", "SPY", vec![("gandevani_edge_1min", ""), ("gandevani_edge_1min", "s=3"), ("gandevani_edge_1min", "sep=40"), ("gandevani_edge_daily", ""), ("gandevani_edge_daily", "s=3")]), ("VAULT_US", "QQQ", vec![("gandevani_edge_daily", ""), ("gandevani_edge_daily", "s=3")])] {
            let rows = crate::load_csv(&std::env::var(file).unwrap()).unwrap().remove(t).unwrap();
            let mut x = Ctx::new(&rows, &rows, &[]);
            let mut from = 0;
            if t == "SPY" { x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(&std::env::var("VAULT_M1_DIR").unwrap(), t).unwrap()))); }
            for (id, kv) in ids {
                if id.ends_with("1min") { from = rows.partition_point(|r| r.date.as_str() < x.minutes.unwrap().first()); } else { from = 0; }
                let mut p = Params::new();
                if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
                for z in run(id, &x, from, rows.len() - 1, &p).unwrap() {
                    writeln!(f, "{id}{}{kv},{t},{},{},{},{},{},\"{}\",{}", if kv.is_empty() { "" } else { "|" }, z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap();
                }
            }
        }
    }
}
