//! 'Systems Trading for Spread Betting' (Gary Ford, 2008; catalogue D039033), Chapter 14 'Strategy Development - Putting It All Together',
//! printed pp.150-152 (strategy definition, Tables 14.1-14.3 default parameters), pp.179-185 (optimised parameters). Channel crossover: long when the close crosses above SMA(High, 200),
//! short when it crosses below SMA(Low, 200); exit when EMA(5) crosses EMA(10) against the position or the close is back inside the channel.
//! Book id `ssbcc`. Lane K2 (catalogue 14 Dec 2026, D039033). Independent reference authors/catalog-1214/K2/ssbcc_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "ssbcc";
const ID: &str = "ssbcc_channel";

const NOTE: &str = "[3 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The book prints (Tables 14.1-14.2, pp.151-152): Open Long 'Close[0] crosses above SMA(High, ChannelPeriod)'; Open Short 'Close[0] crosses below SMA(Low, ChannelPeriod)'; Close Long 'EMA(FastEMA) crosses below EMA(SlowEMA)' or 'Close[0] < SMA(High, ChannelPeriod) (the price has moved back inside the channel)'; Close Short 'EMA(FastEMA) crosses above EMA(SlowEMA)' or 'Close[0] > SMA(Low, ChannelPeriod)'; defaults ChannelPeriod 200, FastEMA 5, SlowEMA 10 (Table 14.3, p.155); the optimiser then picks per-instrument values (190/7/10 for GBPUSD, p.181; basket mean 185/3/13, Table 14.10), which are curve fits and are not used. Choices: (1) a cross is the previous bar's close not above the average of highs and this bar's close above it (strictly), the order is filled at that bar's close; (2) the EMAs start at the first close with the standard 2/(n+1) smoothing and an EMA cross is the sign of fast minus slow changing strictly; (3) the channel averages and the EMAs are read on closed bars, a long exited by the channel rule cannot re-enter before a fresh cross and a short mirrors it. Adaptation (R4 #340): the book runs 60-minute spread-betting charts on forex pairs, indices and commodities; the same rules run on daily closes of the Norgate currency futures (held currency series). UNVERIFIED: the book prints per-pair backtests on its own 60-minute data (Tables 14.5, 14.9, 14.11) that this data cannot reproduce.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Channel crossover (SMA of highs / lows 200, EMA 5/10 exit)", group: "Spread betting systems · Systems Trading for Spread Betting", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|Open long: Close crosses above SMA(High, ChannelPeriod); open short: Close crosses below SMA(Low, ChannelPeriod) (Table 14.1, p.151)",
            "X|Close long: EMA(Fast) crosses below EMA(Slow), or Close < SMA(High, ChannelPeriod); close short: EMA(Fast) crosses above EMA(Slow), or Close > SMA(Low, ChannelPeriod) (Table 14.2, p.152)",
            "F|Defaults ChannelPeriod 200, FastEMA 5, SlowEMA 10 (Table 14.3, p.155)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("ssbcc_channel", "Channel crossover", "channel breakout")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("chan", "ChannelPeriod (printed default 200)", 200., 20., 400., 10.), p("fast", "FastEMA (printed default 5)", 5., 2., 30., 1.), p("slow", "SlowEMA (printed default 10)", 10., 3., 60., 1.)])
}

fn sma(v: &[f64], n: usize) -> Vec<f64> {
    let mut o = vec![f64::NAN; v.len()];
    let mut s = 0.;
    for i in 0..v.len() { s += v[i]; if i >= n { s -= v[i - n]; } if i + 1 >= n { o[i] = s / n as f64; } }
    o
}
fn ema(v: &[f64], n: usize) -> Vec<f64> {
    let a = 2. / (n as f64 + 1.);
    let mut o = Vec::with_capacity(v.len());
    for i in 0..v.len() { o.push(if i == 0 { v[0] } else { a * v[i] + (1. - a) * o[i - 1] }); }
    o
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (n, f, s) = (g("chan", 200.).round().max(2.) as usize, g("fast", 5.).round().max(1.) as usize, g("slow", 10.).round().max(2.) as usize);
    let c = &x.c;
    let (hi, lo, ef, es) = (sma(&x.h, n), sma(&x.l, n), ema(c, f), ema(c, s));
    let mut out = Vec::new();
    let mut cur: Option<(f64, usize, f64)> = None;
    for t in from.max(n)..=to {
        let (up, dn) = (c[t] > hi[t] && c[t - 1] <= hi[t - 1], c[t] < lo[t] && c[t - 1] >= lo[t - 1]);
        if let Some((d, e, ep)) = cur {
            let cross = if d > 0. { ef[t] < es[t] && ef[t - 1] >= es[t - 1] } else { ef[t] > es[t] && ef[t - 1] <= es[t - 1] };
            let inside = if d > 0. { c[t] < hi[t] } else { c[t] > lo[t] };
            if cross || inside {
                out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: t, exit_px: c[t], reason: if cross { "EMA cross".into() } else { "back inside the channel".into() }, entry_kind: "close", signal_i: t, open: false, exits: vec![] });
                cur = None;
            }
            continue;
        }
        if up { cur = Some((1., t, c[t])); } else if dn { cur = Some((-1., t, c[t])); }
    }
    if let Some((d, e, ep)) = cur { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: e, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sma_and_ema_basics() {
        assert!((sma(&[1., 2., 3., 4.], 2)[3] - 3.5).abs() < 1e-12);
        assert!((ema(&[1., 1., 1.], 3)[2] - 1.).abs() < 1e-12);
    }
    #[test]
    fn ssbcc_runs_in_order() {
        let r = super::super::sctraub::tests::bars(900);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        for w in t.windows(2) { assert!(w[1].legs[0].i >= w[0].exit_i); }
    }
}
