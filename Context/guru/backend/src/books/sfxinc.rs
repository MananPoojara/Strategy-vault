//! 'Secret Forex Income: The Easiest Way To Instant Cash From Forex Trading' (Ryan Williamson, secretforexincome.com; research share
//! Trading Knowledge I/Ryan Williamson - Secret Forex Income Strategy (secretforexincome.com)/sfxforexrevolution.pdf), Chapter 6 'Fire Away Pip Gainer', pp.25-29.
//! Book id `sfxinc`. Lane K6 (catalogue 14 Dec 2026, D043494). Independent reference authors/catalog-1214/K6/sfxinc_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "sfxinc";
const ID: &str = "sfxinc_fire_away";

const NOTE: &str = "The book prints (Chapter 6, pp.25-26): 'we will be using the moving average and the OSMA set at 14, 24, and 8. FastEMA - 14, SlowEMA - 24, SignalEMA - 8. Set the moving average to period 60. 1. The moving average must be on an up slope in order for you to buy. 2. The OSMA must show positive in order for you to buy. 3. The same for selling, the moving average must be on a down slope for you to sell. 4. The OSMA must be negative in order for you to sell.' and, for the exit (p.28-29): 'The second the slope leveled out we started to watch closely and sold it on the first sign of down slope' (the mirror for a short). [4 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] (1) The book names no timeframe, so daily bars are used and every signal is read on the close and filled at that close. (2) The moving average is a simple average of the close and its slope is up when today's value is above yesterday's (down when below; level is neither). (3) OSMA = the MACD line (EMA 14 minus EMA 24 of the close) minus its 8-day exponential average, each average seeded with the first close of the series, positive or negative on that bar. (4) A long is opened when the slope is up and the OSMA positive, closed on the first bar whose slope is down, and the short is the mirror; when that same bar also meets the opposite entry test the position reverses at the close, otherwise the side waits flat. Not applied: the 'stay out when OSMA action is low' remark (no number) and the Chapter 5 'Pip Predictor' (ATR 'above 50' has no unit or timeframe). Adaptation: spot forex is not held, so it runs on the Norgate currency futures (back-adjusted continuous contracts). [R4 #723] Side choice, within (4): p.26 prints selling rules for currency pairs; that a sell also opens a short is our reading (option side=1: long only). UNVERIFIED: the book shows winning charts (EUR/CHF, CHF/JPY) but prints no result figure.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Fire Away Pip Gainer: 60-period average slope with the OSMA(14,24,8) sign", group: "Williamson · Secret Forex Income", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"we will be using the moving average and the OSMA set at 14, 24, and 8. FastEMA - 14, SlowEMA - 24, SignalEMA - 8. Set the moving average to period 60.\" (p.25)",
            "E|\"The moving average must be on an up slope in order for you to buy. The OSMA must show positive in order for you to buy.\" Sell: down slope and OSMA negative (p.25-26)",
            "X|\"sold it on the first sign of down slope\" (p.28); the mirror closes a short on the first up slope"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("sfxinc_fire_away", "Moving average slope with OSMA", "moving average and MACD histogram")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("ma", "Moving average period (printed 60)", 60., 5., 200., 1.), p("fast", "OSMA fast EMA (printed 14)", 14., 2., 50., 1.),
        p("slow", "OSMA slow EMA (printed 24)", 24., 3., 100., 1.), p("sig", "OSMA signal EMA (printed 8)", 8., 2., 50., 1.),
        p("side", "0 = long and short; 1 = long only (\"sell\" read as closing a currency holding)", 0., 0., 1., 1.)])
}

fn ema(v: &[f64], n: usize) -> Vec<f64> {
    let a = 2. / (n as f64 + 1.);
    let mut o = Vec::with_capacity(v.len());
    for (i, &x) in v.iter().enumerate() { o.push(if i == 0 { x } else { a * x + (1. - a) * o[i - 1] }); }
    o
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d).round().max(1.) as usize;
    let (n, f, s, sg) = (g("ma", 60.), g("fast", 14.), g("slow", 24.), g("sig", 8.));
    if f >= s { return Some(Vec::new()); }
    let c = &x.c;
    let macd: Vec<f64> = ema(c, f).iter().zip(ema(c, s)).map(|(a, b)| a - b).collect();
    let sigl = ema(&macd, sg);
    let mut out = Vec::new();
    let mut cur: Option<(f64, usize, f64)> = None;
    for t in from.max(n)..=to {
        let ma = |i: usize| c[i + 1 - n..=i].iter().sum::<f64>() / n as f64;
        let (a, b) = (ma(t), ma(t - 1));
        let os = macd[t] - sigl[t];
        let (up, dn) = (a > b, a < b);
        if let Some((d, e, ep)) = cur {
            if (d > 0. && dn) || (d < 0. && up) {
                out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: t, exit_px: c[t], reason: "slope turned".into(), entry_kind: "close", signal_i: t, open: false, exits: vec![] });
                cur = None;
            } else { continue; }
        }
        if up && os > 0. { cur = Some((1., t, c[t])); } else if dn && os < 0. { cur = Some((-1., t, c[t])); }
    }
    if let Some((d, e, ep)) = cur { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: e, open: true, exits: vec![] }); }
    if p.get("side").copied().unwrap_or(0.) >= 0.5 { out.retain(|t| t.dir > 0.); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sfxinc_trades_do_not_overlap() {
        let r = super::super::sctraub::tests::bars(900);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty());
        for w in t.windows(2) { assert!(w[1].legs[0].i >= w[0].exit_i); }
    }
    #[test]
    fn ema_seeds_with_first_value() {
        let e = ema(&[10., 10., 10.], 5);
        assert!(e.iter().all(|v| (v - 10.).abs() < 1e-12));
    }
}
