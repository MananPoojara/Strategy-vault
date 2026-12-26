//! "Secret Forex Code" (Wilson), System 2 "SAO" (Stochastic, Awesome Oscillator, 200 SMA), pdf pp.29, 34-35 (parameters also on pp.49-50); catalogue book D050495,
//! audit report authors/catalog-1214/audit-reads/reports/D050495.md. Book id `wsfc`. Lane K2 (catalogue 1214, 16 Dec 2026). Independent check authors/catalog-1214/K2w/wsfc_ref.py.
//! Daily bars of the Norgate currency futures (R4 #471), registered in futures.rs; the trade is two equal units shown as one trade with two exit pieces.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const REVIEWED: &[&str] = &["wsfc_sao"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings; 4 card-specific unstated choices, numbered one per item] (1) The three conditions are read on the signal day's close: the close is above (below) the 200-day simple average, the Awesome Oscillator bar has just changed colour to green (red) (green = above the previous bar, red = below it, a flat bar keeps its colour), and the Stochastic (5,3,3) main line, the 3-day average of the raw %K of 5 days, is above (below) 50 and rising (falling); the book's 'goes up above the 50 line' is read as that state, as its own example does (p.37). (2) The entry is the next day's open after the end-of-day check. (3) A pip is 0.0001 of the held currency-future quote (0.0001 dollars per euro, pound or franc; on the yen future, quoted in cents per yen, 0.0001 cents, about 0.01 percent): 100 pips = 0.0100, 50 pips = 0.0050; there is no EUR/JPY future. The Swiss franc and yen futures (&6S, &6J) are the INVERSE quotes of USD/CHF and USD/JPY (dollars per franc, cents per yen): the rule is run unchanged on the future's own quote, so a long on them is a short USD/CHF or USD/JPY and the SMA200, Awesome Oscillator and Stochastic are those of the inverse series, not of the book's USD-base chart (the euro and pound futures are the same direction as EUR/USD and GBP/USD). (4) On one daily bar the stop, at the level in force at the bar's open, is tested first, then the +100 pip target of unit 1; the move of both stops to break-even after +50 pips takes effect from the next bar (the same day when unit 1 fills at the open, which is past +50 pips); a gap fills at the open. The two units are equal halves of one position: unit 1 exits at +100 pips, unit 2 exits at the close of the day the Awesome Oscillator changes colour back (unit 1 has no such exit), both with a 100-pip stop. One position at a time; no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "wsfc_sao", name: "Secret Forex Code SAO: 200 SMA, Awesome Oscillator colour change and Stochastic through 50; two units, 100-pip stop, +100-pip target, AO exit, break-even at +50", group: "Secret Forex Code, System 2 (pp.29-35)",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "wsfc", rules: &[
            "E|\"Enter long (buy) order when: The current price is above the 200 SMA AND The AO has changed to green AND The Stochastic's main line goes up above the 50 line. Enter short order when: The current price is below the 200 SMA AND The AO has changed to red AND The Stochastic's main line goes down over the 50 line.\" (p.35)",
            "X|\"Set the S/L to 100 pips (to both 2 trades). Set a take profit at +100 pips for trade 1. Allow trade 2 to run until the Awesome Oscillator is showing a reverse signal.\" (p.35)",
            "F|\"For both Trades, when you reach +50 pips, set the stop loss for both trades to 0. (Break even)\" (p.34); daily chart, checked once at the end of the day (p.28)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "wsfc_sao").then_some(("wsfc_sao", "Secret Forex Code SAO", "SMA200 + AO + Stochastic 5,3,3"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("pip", "One pip in quote units (0.0001)", 0.0001, 0.00001, 0.01, 0.00001), p("stop", "Stop, pips (100)", 100., 10., 500., 10.), p("target", "Target of unit 1, pips (100)", 100., 10., 500., 10.), p("be", "Break-even trigger, pips (50)", 50., 10., 500., 10.)])
}

pub fn sma(v: &[f64], n: usize) -> Vec<f64> {
    let mut o = vec![f64::NAN; v.len()];
    for i in n.saturating_sub(1)..v.len() { if i + 1 >= n { let s: f64 = v[i + 1 - n..=i].iter().sum(); o[i] = s / n as f64; } }
    o
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (pip, stop_p, tgt_p, be_p) = (g("pip"), g("stop") * g("pip"), g("target") * g("pip"), g("be") * g("pip"));
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let n = c.len();
    let med: Vec<f64> = (0..n).map(|i| (h[i] + l[i]) / 2.).collect();
    let (m5, m34) = (sma(&med, 5), sma(&med, 34));
    let ao: Vec<f64> = (0..n).map(|i| m5[i] - m34[i]).collect();
    let mut green = vec![false; n];
    for i in 1..n { green[i] = if ao[i] > ao[i - 1] { true } else if ao[i] < ao[i - 1] { false } else { green[i - 1] }; }
    let raw: Vec<f64> = (0..n).map(|i| if i < 4 { f64::NAN } else {
        let hh = h[i - 4..=i].iter().cloned().fold(f64::MIN, f64::max); let ll = l[i - 4..=i].iter().cloned().fold(f64::MAX, f64::min);
        if hh > ll { (c[i] - ll) / (hh - ll) * 100. } else { 50. } }).collect();
    let k = sma(&raw, 3);
    let ma = sma(c, 200);
    let _ = pip;
    let mut out = vec![];
    let mut t = from.saturating_sub(1).max(205); // the signal may be the day before the window; the entry is inside it
    while t < to {
        let valid = ao[t].is_finite() && ao[t - 1].is_finite() && k[t].is_finite() && k[t - 1].is_finite() && ma[t].is_finite();
        let d = if !valid { 0. }
            else if c[t] > ma[t] && green[t] && !green[t - 1] && k[t] > 50. && k[t] > k[t - 1] { 1. }
            else if c[t] < ma[t] && !green[t] && green[t - 1] && k[t] < 50. && k[t] < k[t - 1] { -1. }
            else { 0. };
        if d == 0. { t += 1; continue; }
        let e = t + 1;
        let ep = o[e];
        let mut stop = ep - d * stop_p;
        let tgt = ep + d * tgt_p;
        let (mut u1, mut u2): (Option<(usize, f64)>, Option<(usize, f64)>) = (None, None);
        for j in e..=to {
            // the stop in force at the bar's open first (it takes every unit still open), then unit 1's target
            // R4 #910: unit 1's resting target fills at an open beyond it, before the stop takes the rest
                if u1.is_none() && j > e && d * (o[j] - tgt) >= 0. { u1 = Some((j, o[j])); stop = ep; } // R4 #910 (3): +50 is passed at the open
                let hit = if d > 0. { o[j] <= stop || l[j] <= stop } else { o[j] >= stop || h[j] >= stop };
            if hit {
                let gap = if d > 0. { o[j] <= stop } else { o[j] >= stop };
                let px = if gap { o[j] } else { stop };
                if u1.is_none() { u1 = Some((j, px)); }
                if u2.is_none() { u2 = Some((j, px)); }
                break;
            }
            if u1.is_none() {
                let th = if d > 0. { o[j] >= tgt || h[j] >= tgt } else { o[j] <= tgt || l[j] <= tgt };
                if th { let gap = if d > 0. { o[j] >= tgt } else { o[j] <= tgt }; u1 = Some((j, if gap { o[j] } else { tgt })); }
            }
            let reached = if d > 0. { h[j] >= ep + be_p } else { l[j] <= ep - be_p };
            if reached { stop = ep; }
            // unit 2 leaves at the close of the day the Awesome Oscillator changes colour back; unit 1 has no such exit
            let flip = if d > 0. { !green[j] && green[j - 1] } else { green[j] && !green[j - 1] };
            if flip && u2.is_none() { u2 = Some((j, c[j])); }
            if u1.is_some() && u2.is_some() { break; }
        }
        let open = u1.is_none() || u2.is_none();
        let (i1, p1) = u1.unwrap_or((to, c[to]));
        let (i2, p2) = u2.unwrap_or((to, c[to]));
        let (xi, last) = if i1 >= i2 { (i1, p1) } else { (i2, p2) };
        let _ = last;
        let mut tr = mk(d, e, ep, "open", xi, 0.5 * (p1 + p2), if open { "open" } else { "stop, target or AO reversal" }, open, t);
        tr.exits = if i1 <= i2 { vec![(i1, p1, 0.5), (i2, p2, 0.5)] } else { vec![(i2, p2, 0.5), (i1, p1, 0.5)] };
        out.push(tr);
        if open { break; }
        t = xi.max(t + 1);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn two_units_leave_by_target_stop_or_the_ao_flip() {
        let mut st = 11u64;
        let r: Vec<Row> = (0..3000).map(|i| { st = st.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); let u = ((st >> 33) as f64) / (1u64 << 31) as f64;
            let f = i as f64; let c = 1.10 + 0.08 * (f / 40.).sin() + 0.004 * (u - 0.5); let w = 0.0015 + 0.003 * u;
            Row { ticker: "T".into(), date: format!("{:05}", i), open: c + (0.5 - u) * 0.002, high: c + w, low: c - w, close: c, volume: None } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("wsfc_sao", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5 && t.iter().any(|z| z.dir > 0.) && t.iter().any(|z| z.dir < 0.));
        for z in &t { assert_eq!(z.exits.len(), 2); assert!((z.exits[0].2 + z.exits[1].2 - 1.).abs() < 1e-12); assert!(z.exit_i >= z.legs[0].i); }
        assert!(run("wsfc_x", &x, 0, 5, &Params::new()).is_none());
    }
}

#[cfg(test)]
mod be_tests {
    use super::*;
    use crate::Row;
    fn walk(n: usize) -> Vec<Row> {
        let mut st = 11u64;
        (0..n).map(|i| { st = st.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); let u = ((st >> 33) as f64) / (1u64 << 31) as f64;
            let c = 1.10 + 0.08 * (i as f64 / 40.).sin() + 0.004 * (u - 0.5); let w = 0.0015 + 0.003 * u;
            Row { ticker: "T".into(), date: format!("{:05}", i), open: c + (0.5 - u) * 0.002, high: c + w, low: c - w, close: c, volume: None } }).collect()
    }
    /// R4 #910 (3): the day after entry opens past the first target and trades back through entry: half at the open, the rest at break-even.
    #[test]
    fn half_at_the_open_moves_the_stop_that_day() {
        let mut r = walk(3000);
        let run1 = |r: &[Row]| { let x = Ctx::new(r, &[], &[]); run("wsfc_sao", &x, 0, r.len() - 1, &Params::new()).unwrap() };
        let z = run1(&r).into_iter().find(|t| t.dir > 0. && t.legs[0].i + 1 < r.len() && t.exit_i > t.legs[0].i && t.exits.iter().all(|v| v.0 > t.legs[0].i)).unwrap();
        let (i, e) = (z.legs[0].i, z.legs[0].px);
        let o = e + 0.05;
        r[i + 1] = Row { open: o, high: o, low: e - 0.05, close: e - 0.04, ..r[i + 1].clone() };
        let t = run1(&r).into_iter().find(|t| t.legs[0].i == i).unwrap();
        assert_eq!(t.exits.iter().map(|v| (v.0, v.1, v.2)).collect::<Vec<_>>(), vec![(i + 1, o, 0.5), (i + 1, e, 0.5)]);
    }
}
