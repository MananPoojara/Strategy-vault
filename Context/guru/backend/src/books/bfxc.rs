//! "Blazing Forex Trading System: Underground Trading Secrets Exposed" (Impact Forex System; book id `bfxc`; catalogue row D049252),
//! System Charlie-1 (printed p.3-4 and the worked buy and sell examples, Figures 1-12): EMA7 and EMA21; strong uptrend = EMA7 above EMA21,
//! EMA21 rising or flat, price above both; wait for a pull-back into the EMA band until one or more bars touch EMA21; buy order 1 pip above the
//! high of the last bar; stop 1 pip below the lowest price of the pull-back; exit strategy 1: target = two times the risk; exit strategy 2:
//! exit at market when the EMA7 line turns down. Sells are the mirror. Two cards: bfxc_charlie1_2r (exit 1) and bfxc_charlie1_ema7 (exit 2).
//! Lane K3 (15 Dec 2026). Reference authors/conv-1123/K3/bfxc_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "bfxc";
const R2: &str = "bfxc_charlie1_2r";
const E7: &str = "bfxc_charlie1_ema7";

const NOTE: &str = "[Declared adaptation (R4 #340/#364) + 4 counted unstated choices (#339/#400)] The book trades spot forex pairs on charts and prints worked examples only (no test results). The book names five pairs (p.5 section 1.5: EUR/USD, GBP/USD, USD/CHF, EUR/JPY, USD/JPY); run here on the Norgate back-adjusted futures for EUR/USD (&6E), GBP/USD (&6B) and USD/CHF as its inverse (&6S, CHF in US dollars), yen pairs left out, one pip = 0.0001 of the quoted price (option pip). (1) Pull-back: the run of bars since the last close above both averages (EMA7 above EMA21) in which EMA21 is rising or flat; a bar touches when its low is at or below EMA21 (sells: its high at or above EMA21), the order is placed after every touching bar, is good for the next bar only, and the stop uses the lowest low of the run through that bar. (2) Intrabar order is unknown on daily bars: a buy stop fills at the level, or at the open when the bar opens through it; the stop is tested before the target in the same bar (pessimistic), a bar that opens through the stop exits at the open. (3) Averages are exponential with alpha 2/(n+1) seeded with the first close; flat means EMA21 >= its previous value; the first 40 bars are not traded. (4) Exit 2 exits at the close of the first bar on which EMA7 is below its previous value (sells: above), the initial stop still applies, and a position at the last bar is marked at that close; no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    let mk = |id: &'static str, name: &'static str, rules: &'static [&'static str]| StrategyDef { id, name, group: "Blazing Forex · System Charlie-1", dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, rules, notes: NOTE, claim: None };
    vec![
        mk(R2, "Charlie-1 EMA7/EMA21 pull-back, exit at two times the risk", &[
            "F|\"The EMA7 line is above EMA21 line. The EMA21 line is either rising or flat. Price must be trading above both EMA7 and EMA21\" (p.3)",
            "E|\"one or more bars touch EMA21 (or decline slightly below EMA21), we place a Buy order 1 pip above the High of the last bar\" (p.3)",
            "X|\"protective stop loss 1 pip below the Lowest Price of the Pull-Back\"; \"Exit Strategy 1: ... potential profit is two times our potential loss\" (p.3-4)",
        ]),
        mk(E7, "Charlie-1 EMA7/EMA21 pull-back, exit when the EMA7 turns down", &[
            "F|\"The EMA7 line is above EMA21 line. The EMA21 line is either rising or flat. Price must be trading above both EMA7 and EMA21\" (p.3)",
            "E|\"one or more bars touch EMA21 (or decline slightly below EMA21), we place a Buy order 1 pip above the High of the last bar\" (p.3)",
            "X|Protective stop 1 pip below the lowest price of the pull-back; \"Exit Strategy 2: ... When the line EMA7 line changes from up to down (EMA7 points downward), we exit the trade at market price\" (p.4)",
        ]),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == R2 || id == E7).then_some(("bfxc", "Blazing Forex Charlie-1", "EMA7/EMA21 pull-back")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != R2 && id != E7 { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let mut v = vec![p("pip", "One pip in price units (forex pairs 0.0001)", 0.0001, 0.00001, 0.01, 0.00001)];
    if id == R2 { v.push(p("rr", "Target as a multiple of the risk (2)", 2., 1., 5., 0.5)); }
    Some(v)
}

fn ema(v: &[f64], n: usize) -> Vec<f64> {
    let a = 2. / (n as f64 + 1.);
    let mut o: Vec<f64> = Vec::with_capacity(v.len());
    for (i, &x) in v.iter().enumerate() { o.push(if i == 0 { x } else { a * x + (1. - a) * o[i - 1] }); }
    o
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if (id != R2 && id != E7) || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (pip, rr) = (g("pip", 0.0001), g("rr", 2.));
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let (e7, e21) = (ema(c, 7), ema(c, 21));
    let mut out: Vec<Trade> = Vec::new();
    // pending order for the next bar: (dir, level, stop, signal bar)
    let mut pend: Option<(f64, f64, f64, usize)> = None;
    // open position: (dir, entry bar, entry px, stop, target, signal bar)
    let mut pos: Option<(f64, usize, f64, f64, f64, usize)> = None;
    // pull-back runs: Some(extreme of the pull-back so far)
    let (mut run_l, mut run_s): (Option<f64>, Option<f64>) = (None, None);
    let close_out = |out: &mut Vec<Trade>, q: (f64, usize, f64, f64, f64, usize), t: usize, px: f64, why: &str, open: bool| out.push(Trade { dir: q.0, legs: vec![Leg { i: q.1, px: q.2, w: 1.0 }], exit_i: t, exit_px: px, reason: why.into(), entry_kind: "stop", signal_i: q.5, open, exits: vec![] });
    for t in 1..=to {
        // 1. the order placed after bar t-1 meets bar t
        if pos.is_none() && t >= from {
            if let Some((d, lvl, stp, s)) = pend.take() {
                let fill = if d > 0. { if o[t] >= lvl { Some(o[t]) } else if h[t] >= lvl { Some(lvl) } else { None } } else if o[t] <= lvl { Some(o[t]) } else if l[t] <= lvl { Some(lvl) } else { None };
                if let Some(f) = fill {
                    let risk = (f - stp) * d;
                    if risk > 0. { pos = Some((d, t, f, stp, if id == R2 { f + d * rr * risk } else { f64::NAN }, s)); }
                }
            }
        }
        pend = None;
        // 2. manage the position on bar t
        if let Some(q) = pos {
            let (d, e, _, stp, tgt, _) = q;
            let entry_bar = t == e;
            let mut done = false;
            // stop first (pessimistic), a bar that opens through it exits at the open
            if !entry_bar && d * (o[t] - stp) <= 0. { close_out(&mut out, q, t, o[t], "stop (gap)", false); done = true; }
            else if d * ((if d > 0. { l[t] } else { h[t] }) - stp) <= 0. { close_out(&mut out, q, t, stp, "stop", false); done = true; }
            else if id == R2 {
                if !entry_bar && d * (o[t] - tgt) >= 0. { close_out(&mut out, q, t, o[t], "target (gap)", false); done = true; }
                else if d * ((if d > 0. { h[t] } else { l[t] }) - tgt) >= 0. { close_out(&mut out, q, t, tgt, "target", false); done = true; }
            } else if d * (e7[t] - e7[t - 1]) < 0. { close_out(&mut out, q, t, c[t], "EMA7 turned", false); done = true; }
            pos = if done { None } else { Some(q) };
        }
        // 3. pull-back state and the next order (decided on the close of bar t)
        let up_all = c[t] > e7[t] && c[t] > e21[t] && e7[t] > e21[t];
        let dn_all = c[t] < e7[t] && c[t] < e21[t] && e7[t] < e21[t];
        if up_all { run_l = Some(f64::INFINITY); } else if let Some(m) = run_l {
            if e7[t] <= e21[t] { run_l = None; } else {
                let m = m.min(l[t]); run_l = Some(m);
                if t >= 40 && t + 1 <= to && pos.is_none() && l[t] <= e21[t] && e21[t] >= e21[t - 1] { pend = Some((1., h[t] + pip, m - pip, t)); }
            }
        }
        if dn_all { run_s = Some(f64::NEG_INFINITY); } else if let Some(m) = run_s {
            if e7[t] >= e21[t] { run_s = None; } else {
                let m = m.max(h[t]); run_s = Some(m);
                if t >= 40 && t + 1 <= to && pos.is_none() && h[t] >= e21[t] && e21[t] <= e21[t - 1] { pend = Some((-1., l[t] - pip, m + pip, t)); }
            }
        }
    }
    if let Some(q) = pos { close_out(&mut out, q, to, c[to], "open", true); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bfxc_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        for id in [R2, E7] {
            let t = run(id, &x, 0, r.len() - 1, &Params::new()).unwrap();
            assert!(t.iter().all(|t| t.exit_i >= t.legs[0].i));
        }
    }
}
