//! Amin Sadak, 'The Affluent Desktop Currency Trader' (shifttrading.com, 2006; research share USB HDD 2/tRADING KNO-2/Amin Sadak - The Affluent Desktop Currency Trader/...pdf).
//! Book id `sadak`. Module 5 'Systems', System C (pdf p.58-60, printed p.59-60) and Module 4 exits (printed p.47-48). Lane K4 (catalogue-1214, D058239).
//! Systems A (all-indicator breakout, no stop or target rule), B (inner bar 'only at key levels'), D (candle pattern + stochastic, 'poetic licence') and E (Bollinger back-trade) are judgement or incomplete and are not coded.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "sadak";
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "System C is taught on 1 hour forex charts with stops in pips. No forex series is held: it runs on daily bars of actual indices and ETFs (US and NSE) as a declared adaptation (R4 #340): a daily bar for the 1 hour bar and 1 pip = 0.05% of the entry price (20 pip stop = 1%, 10 pip bank = 0.5%), both settable.",
    basis: "Amin Sadak, The Affluent Desktop Currency Trader, Module 5 System C (printed p.59-60); independent check authors/catalog-1214/k4/sadak_ref.py.",
};

pub const NOTE: &str = "[3 card-specific unstated choices (R4 #339)] The book prints (System C): 'Use a 1 Hour chart. Fast MA = 10, Close, EMA; Slow MA = 40, Close, EMA; RSI default (14); MACD Histogram default (9, 12, 26, Close, Exponential). When the fast MA crosses the slow MA, look for confirmation from the RSI and the MACD in the direction of the crossover. To confirm a long trade, the RSI must be above 50 and the MACD Histogram has to be sloping upwards ... The opposite applies for short trades. When you see a crossover, wait for the candle to finish and then enter on a breakout of that candle if the indicators have provided confirmation. Initially, keep your stop loss 20 pips away. When you are 10 pips in profit, either bank it or move your stop to breakeven.' Choices: (1) of the two printed options at +10 pips the card banks the profit (the other, a stop at breakeven with 'trailing ... at regular price intervals', names no interval); (2) the breakout of the crossover candle is waited for on the next bar only (a long fills at the crossover bar's high, or at the open if it gaps above; a short at its low) and the signal lapses if that bar does not break it; (3) when one bar reaches both the stop and the 10 pip target, the stop is taken first (the intrabar order is unknown). 'Sloping upwards' = this bar's histogram above the previous bar's; RSI is Wilder's, EMAs start at the first close. Declared adaptation (R4 #340): daily bar for the 1 hour bar; 1 pip = 0.05% of the entry price. UNVERIFIED: the book prints no result for System C.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "sadak_sysc", name: "System C: EMA10 / EMA40 cross with RSI and MACD histogram confirmation, breakout entry, 20 pip stop, bank 10 pips", group: "Module 5 · System C", session: 0, dir: "Long/Short",
        status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"When the fast MA (10) crosses the slow MA (40), look for confirmation from the RSI and the MACD in the direction of the crossover. To confirm a long trade, the RSI must be above 50 and the MACD Histogram has to be sloping upwards\" (System C, p.59); \"The opposite applies for short trades\"",
            "E|\"When you see a crossover, wait for the candle to finish and then enter on a breakout of that candle if the indicators have provided confirmation\" (p.60)",
            "X|\"Initially, keep your stop loss 20 pips away. When you are 10 pips in profit, either bank it or move your stop to breakeven\" (p.60); the card banks the 10 pips"], notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    if id == "sadak_sysc" { Some(("sadak_sysc", "System C", "The Affluent Desktop Currency Trader")) } else { None }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != "sadak_sysc" { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("fast", "Fast EMA (printed 10)", 10., 2., 30., 1.), p("slow", "Slow EMA (printed 40)", 40., 10., 100., 1.),
        p("stop_pips", "Stop, pips (printed 20)", 20., 5., 60., 1.), p("bank_pips", "Bank at, pips (printed 10)", 10., 5., 40., 1.),
        p("pip_pct", "1 pip as % of price (declared adaptation)", 0.05, 0.01, 0.2, 0.01)])
}

fn ema(c: &[f64], n: usize) -> Vec<f64> {
    let k = 2. / (n as f64 + 1.);
    let mut o = Vec::with_capacity(c.len());
    for (i, &x) in c.iter().enumerate() { o.push(if i == 0 { x } else { o[i - 1] + k * (x - o[i - 1]) }); }
    o
}
fn rsi_wilder(c: &[f64], n: usize) -> Vec<f64> {
    let mut o = vec![f64::NAN; c.len()];
    if c.len() <= n { return o; }
    let (mut g, mut l) = (0., 0.);
    for i in 1..=n { let d = c[i] - c[i - 1]; if d > 0. { g += d } else { l -= d } }
    let (mut ag, mut al) = (g / n as f64, l / n as f64);
    let f = |ag: f64, al: f64| if al == 0. { if ag == 0. { 50. } else { 100. } } else { 100. - 100. / (1. + ag / al) };
    o[n] = f(ag, al);
    for i in n + 1..c.len() {
        let d = c[i] - c[i - 1];
        ag = (ag * (n as f64 - 1.) + d.max(0.)) / n as f64; al = (al * (n as f64 - 1.) + (-d).max(0.)) / n as f64;
        o[i] = f(ag, al);
    }
    o
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != "sadak_sysc" || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (nf, ns) = (g("fast", 10.).round().max(1.) as usize, g("slow", 40.).round().max(2.) as usize);
    let pip = g("pip_pct", 0.05) / 100.;
    let (stop_f, bank_f) = (g("stop_pips", 20.) * pip, g("bank_pips", 10.) * pip);
    let c = &x.c;
    let (ef, es) = (ema(c, nf), ema(c, ns));
    let (e12, e26) = (ema(c, 12), ema(c, 26));
    let macd: Vec<f64> = e12.iter().zip(&e26).map(|(a, b)| a - b).collect();
    let sig = ema(&macd, 9);
    let hist: Vec<f64> = macd.iter().zip(&sig).map(|(a, b)| a - b).collect();
    let rsi = rsi_wilder(c, 14);
    let mut out = Vec::new();
    let mut t = from.max(ns).max(30);
    while t < to {
        let (d0, d1) = (ef[t - 1] - es[t - 1], ef[t] - es[t]);
        let dir = if d1 > 0. && d0 <= 0. && rsi[t] > 50. && hist[t] > hist[t - 1] { 1. }
            else if d1 < 0. && d0 >= 0. && rsi[t] < 50. && hist[t] < hist[t - 1] { -1. } else { t += 1; continue };
        let i = t + 1;
        let lvl = if dir > 0. { x.h[t] } else { x.l[t] };
        let broke = if dir > 0. { x.h[i] >= lvl } else { x.l[i] <= lvl };
        if !broke { t += 1; continue; }
        let ep = if dir > 0. { x.o[i].max(lvl) } else { x.o[i].min(lvl) };
        let (stop, tgt) = (ep * (1. - dir * stop_f), ep * (1. + dir * bank_f));
        let mut j = i;
        let (mut xi, mut xp, mut why, mut open) = (to, c[to], "open".to_string(), true);
        while j <= to {
            let (lo, hi) = (x.l[j], x.h[j]);
            let hit_stop = if dir > 0. { lo <= stop } else { hi >= stop };
            let hit_tgt = if dir > 0. { hi >= tgt } else { lo <= tgt };
            if hit_stop && !(j > i && dir * (x.o[j] - tgt) >= 0.) { xi = j; xp = if dir > 0. { stop.min(x.o[j]) } else { stop.max(x.o[j]) }; if j == i { xp = stop; } why = "stop 20 pips".into(); open = false; break; }
            if hit_tgt { xi = j; xp = tgt; if j > i { xp = if dir > 0. { tgt.max(x.o[j]) } else { tgt.min(x.o[j]) }; } why = "banked 10 pips".into(); open = false; break; }
            j += 1;
        }
        out.push(Trade { dir, legs: vec![Leg { i, px: ep, w: 1. }], exit_i: xi, exit_px: xp, reason: why, entry_kind: "stop", signal_i: if open { to } else { xi }, open, exits: vec![] });
        t = if open { to } else { xi.max(t + 1) };
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wilder_rsi_and_ema_basics() {
        let c: Vec<f64> = (0..20).map(|i| 100. + i as f64).collect();
        assert_eq!(rsi_wilder(&c, 14)[14], 100.);
        let e = ema(&[10., 12., 14.], 3);
        assert!((e[1] - 11.).abs() < 1e-12 && (e[2] - 12.5).abs() < 1e-12);
    }
}
