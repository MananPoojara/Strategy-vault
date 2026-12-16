//! "Le tecniche di breakout" (Trading Toolkit Collection, vol. 1; book id `ltbo`; catalogue row D050981; Italian scan, OCR text read in full).
//! The Green Day system (Setup e ingresso, "Green Day, un sistema completo", printed p.1-30 to 1-40) and the automatic stop line
//! ("Come automatizzare il calcolo del livello di stop", p.1-40). Setup (breakout day t, MetaStock): ATR(5) > Mov(ATR(5),5,E)*1.1 and
//! H = HHV(H,21) and VOLUME > Mov(VOLUME,50,E)*1.5 and the day closes at or above its open. Entry (day t+1, "Green Day"): the open is above the
//! low of day t; buy at that open. Exit: the support line = Mov(L,21,VAR) - Mov(L,21,VAR)*(ATR(7)/2)/100; liquidate on a close below it.
//! Lane K3 (15 Dec 2026). Reference authors/conv-1123/K3/ltbo_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "ltbo";
const ID: &str = "ltbo_green_day";

const NOTE: &str = "[Declared adaptation (R4 #340/#364) + 4 counted unstated choices (#339/#400)] The book is written for Italian shares and indices on MetaStock and prints one worked chart, no test results. The setup, the entry condition (open above the previous low) and the formulas are printed (the OCR shows the setup close test as C>=0; the entry formula prints Ref(C,-1)>=Ref(O,-1), so the setup is read as close >= open). (1) The support line uses MetaStock's VAR average, whose internals the book does not print: Chande's variable-index dynamic average, alpha = 2/(dom+1) scaled by |CMO(9)|/100 of the lows, seeded with the first low (the vendor's built-in, ruling R4 #468 d). (2) The averaging length: the text says the lows are averaged over 21 days (utilizzeremo 21 giorni, user choice 5-55) while the printed indicator is Input(Dominio,5,55,14) with default 14; the card runs 21 (option dom; 14 is reachable and was run with the 21-day breakout window). (3) The book liquidates 'on one or two closes below the support line': one close below the line is taken, filled at that close, tested from the entry-day close. (4) MetaStock conventions: ATR is Wilder's average of the true range (ATR[0] = TR[0]), the exponential average has alpha 2/(n+1) seeded with the first value, and no signal is taken before bar 60. A position held at the last bar is marked at that close; no initial stop, no costs; signals need volume.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Green Day breakout: volatility + volume breakout, buy when the next open is above the breakout low", group: "Le tecniche di breakout", dir: "Long", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
        "F|\"ATR(5) > Mov(ATR(5),5,E)*1.1 AND H = HHV(H,21) AND VOLUME > Mov(VOLUME,50,E)*1.5\" with the close at or above the open (Setup e ingresso, Green Day un sistema completo)",
        "E|Next day: buy at the open if it is above the previous day's low (\"O > Ref(L,-1)\")",
        "X|Liquidate on a close below the support line Mov(L,21,VAR) - Mov(L,21,VAR)*(ATR(7)/2)/100 (\"Come automatizzare il calcolo del livello di stop\")",
    ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("ltbo", "Breakout techniques", "Green Day")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("brk", "Breakout window days (HHV)", 21., 5., 55., 1.), p("dom", "Support-line average days (5-55, 21 used)", 21., 5., 55., 1.)])
}

fn ema(v: &[f64], n: usize) -> Vec<f64> {
    let a = 2. / (n as f64 + 1.);
    let mut o: Vec<f64> = Vec::with_capacity(v.len());
    for (i, &x) in v.iter().enumerate() { o.push(if i == 0 { x } else { a * x + (1. - a) * o[i - 1] }); }
    o
}
fn wilder_atr(x: &Ctx, n: usize) -> Vec<f64> {
    let mut o: Vec<f64> = Vec::with_capacity(x.c.len());
    for i in 0..x.c.len() {
        let tr = if i == 0 { x.h[0] - x.l[0] } else { x.h[i].max(x.c[i - 1]) - x.l[i].min(x.c[i - 1]) };
        o.push(if i == 0 { tr } else { (o[i - 1] * (n as f64 - 1.) + tr) / n as f64 });
    }
    o
}
/// Chande's variable-index dynamic average (MetaStock VAR): alpha*k*P + (1 - alpha*k)*prev, k = |CMO(9)|/100.
fn var_avg(v: &[f64], n: usize) -> Vec<f64> {
    let a = 2. / (n as f64 + 1.);
    let mut o: Vec<f64> = Vec::with_capacity(v.len());
    for i in 0..v.len() {
        if i == 0 { o.push(v[0]); continue; }
        let k = if i >= 9 {
            let (mut up, mut dn) = (0., 0.);
            for j in i - 8..=i { let d = v[j] - v[j - 1]; if d > 0. { up += d; } else { dn -= d; } }
            if up + dn > 0. { (up - dn).abs() / (up + dn) } else { 0. }
        } else { 0. };
        o.push(a * k * v[i] + (1. - a * k) * o[i - 1]);
    }
    o
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (brk, dom) = (g("brk", 21.).max(2.) as usize, g("dom", 21.).max(2.) as usize);
    let vol: Vec<f64> = x.r.iter().map(|r| r.volume.unwrap_or(f64::NAN)).collect();
    let volf: Vec<f64> = vol.iter().map(|v| if v.is_nan() { 0. } else { *v }).collect();
    let atr5 = wilder_atr(x, 5);
    let atr5e = ema(&atr5, 5);
    let vema = ema(&volf, 50);
    let atr7 = wilder_atr(x, 7);
    let va = var_avg(&x.l, dom);
    let setup = |t: usize| -> bool {
        t >= 60 && t + 1 >= brk && !vol[t].is_nan() && atr5[t] > atr5e[t] * 1.1 && x.h[t] >= x.h[t + 1 - brk..=t].iter().cloned().fold(f64::MIN, f64::max)
            && vol[t] > vema[t] * 1.5 && x.c[t] >= x.o[t]
    };
    let mut out: Vec<Trade> = Vec::new();
    let mut pos: Option<(usize, usize)> = None; // (entry bar, setup bar); the entry-day close is already tested against the line
    for t in from..=to {
        if pos.is_none() && t >= 1 && t - 1 >= from && setup(t - 1) && x.o[t] > x.l[t - 1] { pos = Some((t, t - 1)); }
        if let Some((e, s)) = pos {
            let sup = va[t] - va[t] * (atr7[t] / 2.) / 100.;
            if x.c[t] < sup {
                out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: x.o[e], w: 1.0 }], exit_i: t, exit_px: x.c[t], reason: "close below the support line".into(), entry_kind: "open", signal_i: s, open: false, exits: vec![] });
                pos = None;
            }
        }
    }
    if let Some((e, s)) = pos { out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: x.o[e], w: 1.0 }], exit_i: to, exit_px: x.c[to], reason: "open".into(), entry_kind: "open", signal_i: s, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ltbo_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().all(|t| t.exit_i >= t.legs[0].i));
    }
}
