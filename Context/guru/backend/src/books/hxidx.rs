//! Richard Hexton, 'Technical Analysis in the Options Market: The Effective Use of Computerized Trading Systems' (Wiley, 1994), Chapter 6
//! 'The INDEXIA II Plus System', 'Using three moving averages' and 'Imposing a signal delay' (printed pp.103-105; research share USB HDD 2/tRADING KNO-2/Richard Hexton).
//! Book id `hxidx`. Lane K2 (catalogue 14 Dec 2026, D054275). Independent reference authors/catalog-1214/K2/hxidx_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "hxidx";
const ID: &str = "hxidx_3ma_delay";

const NOTE: &str = "[4 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The book prints (pp.104-105): 'A buy alert is given when the short-term moving average crosses above both the medium- and long-term averages. For the buy alert to be confirmed and converted into a buy signal, the short must remain above the medium and long for the period of the delay'; a fall back through the medium only 'puts the buy alert on hold' and a recross above the medium 'must remain so for the period of the delay'; 'if the short then continues down and crosses back through the long-term average as well, the buy alert is cancelled and the previous sell signal remains in force'; the signal 'can then only be reversed into a sell signal by the short going below the medium and the long for two days'; 'Generally, a signal delay of two days on daily charts ... gives the best results'; 'the 13, 21 and 34 average periods will be used throughout this chapter'. Sell is the mirror. Choices: (1) the averages are simple averages of the daily close (the book also draws exponential averages and the proprietary INDEXIA filter, which is not defined); (2) the alert bar is the first close with the short average above both others, and the alert is confirmed on the close of the second consecutive trading day after it that still has the short above both (a hold or recross restarts that count, a close with the short below the long cancels the alert); (3) the order is filled at the close of the confirming bar and the position is always in the market after the first confirmed signal; (4) a buy alert is only started while the short has been, on the previous close, not above both averages. Adaptation (R4 #340): the book's examples are the FTSE 100 index on weekly and daily charts; the daily rule runs on the Norgate FTSE 100 futures continuous contract (back-adjusted). UNVERIFIED: the book prints charts, no result table. The same daily rule also runs on the admitted index, ETF and stock markets as a declared adaptation (R4 #893 (7)).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Three moving averages 13/21/34 with a two-day signal delay", group: "Hexton · Technical Analysis in the Options Market", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"the 13, 21 and 34 average periods will be used throughout this chapter\"; \"a signal delay of two days on daily charts ... gives the best results\" (pp.104-105)",
            "E|\"A buy alert is given when the short-term moving average crosses above both the medium- and long-term averages\"; confirmed when \"the short must remain above the medium and long for the period of the delay\"; the sell alert is the mirror (p.104)",
            "X|\"reversed into a sell signal by the short going below the medium and the long for two days\"; a fall back through the long cancels the alert and \"the previous sell signal remains in force\" (p.104)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("hxidx_3ma_delay", "Three moving averages with signal delay", "moving average crossover")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("short", "Short average (printed 13)", 13., 2., 60., 1.), p("mid", "Medium average (printed 21)", 21., 3., 100., 1.), p("long", "Long average (printed 34)", 34., 4., 200., 1.), p("delay", "Signal delay in days (printed 2)", 2., 1., 10., 1.)])
}

fn sma(v: &[f64], n: usize) -> Vec<f64> {
    let mut o = vec![f64::NAN; v.len()];
    let mut s = 0.;
    for i in 0..v.len() { s += v[i]; if i >= n { s -= v[i - n]; } if i + 1 >= n { o[i] = s / n as f64; } }
    o
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (a, b, l, delay) = (g("short", 13.).round() as usize, g("mid", 21.).round() as usize, g("long", 34.).round() as usize, g("delay", 2.).round().max(1.) as usize);
    if !(a < b && b < l) { return Some(Vec::new()); }
    let c = &x.c;
    let (s, m, lg) = (sma(c, a), sma(c, b), sma(c, l));
    let side = |t: usize| -> f64 { if s[t] > m[t] && s[t] > lg[t] { 1. } else if s[t] < m[t] && s[t] < lg[t] { -1. } else { 0. } };
    let mut out = Vec::new();
    let mut cur: Option<(f64, usize, f64)> = None;
    let mut alert: Option<(f64, usize)> = None; // (direction, consecutive closes of the short beyond both averages since the alert bar, alert bar included = 1)
    let mut cnt = 0usize;
    for t in from.max(l)..=to {
        let sd = side(t);
        if let Some((d, _)) = alert {
            // cancelled when the short is back through the long average on the wrong side
            let cancelled = if d > 0. { s[t] < lg[t] } else { s[t] > lg[t] };
            if cancelled { alert = None; cnt = 0; } else if sd == d { cnt += 1; } else { cnt = 0; }
            if alert.is_some() && cnt >= delay + 1 {
                alert = None; cnt = 0;
                if cur.map(|q| q.0) != Some(d) {
                    if let Some((cd, e, ep)) = cur { out.push(Trade { dir: cd, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: t, exit_px: c[t], reason: "Opposite signal".into(), entry_kind: "close", signal_i: t, open: false, exits: vec![] }); }
                    cur = Some((d, t, c[t]));
                }
                continue;
            }
        }
        if alert.is_none() && sd != 0. && t > from.max(l) && side(t - 1) != sd && cur.map(|q| q.0) != Some(sd) { alert = Some((sd, t)); cnt = 1; }
    }
    if let Some((d, e, ep)) = cur { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: e, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sma_window() { assert!((sma(&[1., 2., 3., 4.], 3)[3] - 3.).abs() < 1e-12); }
    #[test]
    fn hxidx_alternates() {
        let r = super::super::sctraub::tests::bars(900);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        for w in t.windows(2) { assert!(w[1].dir == -w[0].dir && w[1].legs[0].i == w[0].exit_i); }
    }
}
