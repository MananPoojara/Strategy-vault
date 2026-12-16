//! Paul Evans, "Forex Virtuoso" (vir672.pdf), System 2 "Forex Connoisseur", pdf pp.32-43 (examples pp.44-50): daily chart, Accelerator Oscillator green above zero (red below) with the
//! Stochastic (5,3,3) above (below) its midline; five lots, a 100-pip stop, take-profit on lots 1-4 at 50 / 100 / 150 / 200 pips with the stop moved to break-even after the first, the fifth
//! lot to the opposite signal; catalogue book D050641, audit report authors/catalog-1214/audit-reads/reports/D050641.md. Book id `evfv`. Lane K2 (catalogue 1214, 16 Dec 2026).
//! Independent check authors/catalog-1214/K2w/evfv_ref.py. Daily bars of the Norgate currency futures (R4 #471), registered in futures.rs; shares the indicator code of `wsfc` (the SAO cousin).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;
use super::wsfc::sma;

pub const REVIEWED: &[&str] = &["evfv_connoisseur"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings; 4 card-specific unstated choices, numbered one per item] (1) 'Stochastic is above 0 level' is read, as the audit does from the book's chart (p.41: 57.1 and 52.4 at the entry, the window's 20 / 80 levels symmetric about the zero line), as the Stochastic above its midline 50 (below 50 for shorts). (2) The Stochastic line is the main line %K of (5,3,3): the 3-day average of the raw %K of 5 days. (3) The trigger is the first daily bar on which both conditions become true (green or red Accelerator bar beyond zero AND the Stochastic beyond 50), not every bar while they hold; the Accelerator Oscillator is the Awesome Oscillator (5 and 34 averages of the median price) minus its 5-day average, green when above the previous bar, red when below, a flat bar keeping its colour. (4) The entry is the next day's open. A pip is 0.0001 of the held currency-future quote; the Swiss franc and yen futures (&6S, &6J) are the INVERSE quotes of USD/CHF and USD/JPY, the rule runs unchanged on the future's own quote (a long there is a short USD/CHF or USD/JPY and the indicators are those of the inverse series). Five equal lots with a 100-pip stop (the printed 5-lot money-management plan is coded, not the book's alternative 'or as per Money Management' discretion): lots 1 to 4 take profit at +50, +100, +150 and +200 pips, the stop of the rest moves to the entry price after the first target (from the next bar), the fifth lot and any lot still open leave at the next open after the opposite signal, where the new trade enters. On one bar the stop in force at the open is tested first, then the targets in order; a gap fills at the open. One position at a time, no costs. The book's System 1 (5-minute FX) is not coded.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "evfv_connoisseur", name: "Forex Virtuoso Forex Connoisseur: Accelerator Oscillator beyond zero and Stochastic beyond 50; five lots, 100-pip stop, targets at 50 / 100 / 150 / 200 pips, last lot to the opposite signal", group: "Forex Virtuoso, System 2 (pp.32-50)",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "evfv", rules: &[
            "E|\"Enter your long trade position when the following conditions satisfied: Green AC is above 0 level; Stochastic is above 0 level\"; short: \"RED AC is below 0 level; Stochastic is below 0 level\" (pp.40, 42); Stochastic (5, 3, 3) on top of the AC (p.38)",
            "X|\"Do Opposite Buy/Sell signal or as per Money Management. 1. Trade with 5 Lots with Stop Loss 100 pips away 2. Take Profit on 1st Lot at 50 pips. Move Stop Loss to Break Even (BE). 3. Take Profit on 2nd Lot at 100 pips. 4. Take Profit on 3rd Lot at 150 pips. 5. Take Profit on 4th Lot at 200 pips. 6. Let the 5th Lot run until you see an opposite entry signal.\" (p.43)",
            "F|daily chart, \"EUR/USD or any currency pair\" (pp.32, 35)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "evfv_connoisseur").then_some(("evfv_connoisseur", "Forex Virtuoso Forex Connoisseur", "AC + Stochastic 5,3,3, five lots"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("pip", "One pip in quote units (0.0001)", 0.0001, 0.00001, 0.01, 0.00001), p("stop", "Stop, pips (100)", 100., 10., 500., 10.), p("step", "Distance between the four targets, pips (50)", 50., 10., 200., 10.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (_pip, stop_p, step_p) = (g("pip"), g("stop") * g("pip"), g("step") * g("pip"));
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let n = c.len();
    let med: Vec<f64> = (0..n).map(|i| (h[i] + l[i]) / 2.).collect();
    let (m5, m34) = (sma(&med, 5), sma(&med, 34));
    let ao: Vec<f64> = (0..n).map(|i| m5[i] - m34[i]).collect();
    let ao5 = sma(&ao, 5);
    let ac: Vec<f64> = (0..n).map(|i| ao[i] - ao5[i]).collect();
    let mut green = vec![false; n];
    for i in 1..n { green[i] = if ac[i] > ac[i - 1] { true } else if ac[i] < ac[i - 1] { false } else { green[i - 1] }; }
    let raw: Vec<f64> = (0..n).map(|i| if i < 4 { f64::NAN } else {
        let hh = h[i - 4..=i].iter().cloned().fold(f64::MIN, f64::max); let ll = l[i - 4..=i].iter().cloned().fold(f64::MAX, f64::min);
        if hh > ll { (c[i] - ll) / (hh - ll) * 100. } else { 50. } }).collect();
    let k = sma(&raw, 3);
    let cond = |t: usize, d: f64| -> bool { ac[t].is_finite() && k[t].is_finite() && if d > 0. { green[t] && ac[t] > 0. && k[t] > 50. } else { !green[t] && ac[t] < 0. && k[t] < 50. } };
    let sig: Vec<f64> = (0..n).map(|t| if t < 41 { 0. } else if cond(t, 1.) && !cond(t - 1, 1.) { 1. } else if cond(t, -1.) && !cond(t - 1, -1.) { -1. } else { 0. }).collect();
    let mut out = vec![];
    let mut t = from.saturating_sub(1).max(45);
    while t < to {
        let d = sig[t];
        if d == 0. { t += 1; continue; }
        let e = t + 1;
        let ep = o[e];
        let mut stop = ep - d * stop_p;
        let tg: Vec<f64> = (1..=4).map(|q| ep + d * step_p * q as f64).collect();
        let mut ex: Vec<Option<(usize, f64)>> = vec![None; 5];
        let mut next_t = to; // where the scan resumes
        let mut done = false;
        for j in e..=to {
            let hit = if d > 0. { o[j] <= stop || l[j] <= stop } else { o[j] >= stop || h[j] >= stop };
            if hit {
                let gap = if d > 0. { o[j] <= stop } else { o[j] >= stop };
                for q in 0..5 { if ex[q].is_none() { ex[q] = Some((j, if gap { o[j] } else { stop })); } }
                next_t = j; done = true; break;
            }
            let mut first = false;
            for q in 0..4 {
                if ex[q].is_some() { continue; }
                let th = if d > 0. { o[j] >= tg[q] || h[j] >= tg[q] } else { o[j] <= tg[q] || l[j] <= tg[q] };
                if th { let gap = if d > 0. { o[j] >= tg[q] } else { o[j] <= tg[q] }; ex[q] = Some((j, if gap { o[j] } else { tg[q] })); if q == 0 { first = true; } }
            }
            if first { stop = ep; }
            if sig[j] == -d && j + 1 <= to {
                for q in 0..5 { if ex[q].is_none() { ex[q] = Some((j + 1, o[j + 1])); } }
                next_t = j; done = true; break;
            }
        }
        let open = !done;
        let pcs: Vec<(usize, f64)> = (0..5).map(|q| ex[q].unwrap_or((to, c[to]))).collect();
        let avg = pcs.iter().map(|z| z.1).sum::<f64>() / 5.;
        let xi = pcs.iter().map(|z| z.0).max().unwrap();
        let mut tr = mk(d, e, ep, "open", xi, avg, if open { "open" } else { "stop, target or opposite signal" }, open, t);
        let mut pieces: Vec<(usize, f64, f64)> = pcs.iter().map(|&(i, px)| (i, px, 0.2)).collect();
        pieces.sort_by_key(|z| z.0);
        tr.exits = pieces;
        out.push(tr);
        if open { break; }
        t = next_t.max(t + 1);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn five_lots_leave_by_targets_stop_or_the_opposite_signal() {
        let mut st = 21u64;
        let r: Vec<Row> = (0..3000).map(|i| { st = st.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); let u = ((st >> 33) as f64) / (1u64 << 31) as f64;
            let f = i as f64; let c = 1.10 + 0.08 * (f / 40.).sin() + 0.004 * (u - 0.5); let w = 0.0015 + 0.003 * u;
            Row { ticker: "T".into(), date: format!("{:05}", i), open: c + (0.5 - u) * 0.002, high: c + w, low: c - w, close: c, volume: None } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("evfv_connoisseur", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5 && t.iter().any(|z| z.dir > 0.) && t.iter().any(|z| z.dir < 0.));
        for z in &t { assert_eq!(z.exits.len(), 5); assert!((z.exits.iter().map(|e| e.2).sum::<f64>() - 1.).abs() < 1e-12); assert!(z.exit_i >= z.legs[0].i); }
        assert!(run("evfv_x", &x, 0, 5, &Params::new()).is_none());
    }
}
