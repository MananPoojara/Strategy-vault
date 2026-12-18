//! Saunders, "Forex Powerband Dominator", the 'B setup', pdf pp.21-22, 24-29, 34-36: price touches or pierces the Bollinger Band (20, 2), the Stochastic (9,3,3) is beyond 80 / 20 and an engulfing candle forms;
//! entry at the candle's close, stop 15 pips beyond the candle, half out at the band's middle line (stop to entry), the rest at the opposite band; catalogue book D044787, audit report
//! authors/catalog-1214/audit-reads/reports/D044787.md. Book id `fpbd`. Lane K2 (catalogue 1214, 16 Dec 2026). Independent check authors/catalog-1214/K2w/fpbd_ref.py.
//! Daily bars of the Norgate currency futures (R4 #471), registered in futures.rs.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;
use super::wsfc::sma;

pub const REVIEWED: &[&str] = &["fpbd_bsetup"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared adaptation (R4 #340, #471) + 4 card-specific unstated choices, numbered one per item] The book trades 4-hour and daily FX charts (pp.43-45): here the DAILY bars of the Norgate currency futures. (1) The three conditions of the 'B setup' (touch of the band, Stochastic beyond 80 / 20, candle) are required on the SAME bar (the book says the Stochastic is usually extreme at the same time, p.27); 'touch or pierce' = the bar's low at or below the lower band (high at or above the upper band for sells). (2) The candle formation is the engulfing pattern only, which the book defines objectively (p.21: for a buy a red candle followed by a green one that completely engulfs it, mirrored for sells), read on the candle BODIES (open and close, equal edges allowed); pin bars, railroad tracks and doji, which have no numbers, are not coded. (3) The stop is 15 pips beyond the signal bar's low (buys) or high (sells), inside both stated ranges (10-15 pips for sells, 15-20 for buys, p.35); a pip is 0.0001 of the future's quote; the Swiss franc and yen futures (&6S, &6J) are the INVERSE quotes of USD/CHF and USD/JPY, the rule runs unchanged on the future's own quote. (4) The book's soft quality filters ('we need movement', 'make sure it sticks out', 'very clear candle', pp.22-23) are not applied. Labelled engine conventions, not counted: Bollinger Bands on the close with the population standard deviation; Stochastic %K = 3-day average of the 9-day raw %K (slowing 3), the rule reads that main line; entry at the signal bar's close (p.34); half the position leaves when the bar reaches the middle line and the stop then moves to the entry price (p.35), the other half at the opposite band (p.36), both levels taken from the previous bar's bands (no look-ahead), tested after the stop in force at the bar's open, a gap fills at the open; one position at a time; no costs. The optional A-setup and discretionary overrides (pp.37-39) are not coded.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "fpbd_bsetup", name: "Forex Powerband Dominator 'B setup': Bollinger (20,2) touch + Stochastic (9,3,3) beyond 80 / 20 + engulfing candle; half out at the middle band, rest at the opposite band", group: "Forex Powerband Dominator (pp.21-36)",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "fpbd", rules: &[
            "F|Bollinger Bands period 20, deviation 2, on close; Stochastic %K 9, %D 3, slowing 3 (p.24)",
            "E|\"'B setup' rules - sell: 1. Price must touch or pierce the upper BB. 2. Stochastic must be above the 80 line. 3. A valid candle formation preferably touching or piercing the upper BB.\" buy: lower BB, below the 20 line (p.29); \"you enter on the close of the candle formation\" (p.34)",
            "X|stop 10-15 pips above the high (sell) / 15-20 pips below the low (buy) (p.35); \"The first target is ... the centre line between the BB's. At the first target I like to close half of my position ... My second target is the opposite BB\", stop to break-even at the centre line (pp.35-36)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "fpbd_bsetup").then_some(("fpbd_bsetup", "Forex Powerband Dominator B setup", "BB(20,2) + Stochastic 9,3,3 + engulfing"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("pip", "One pip in quote units (0.0001)", 0.0001, 0.00001, 0.01, 0.00001), p("stop", "Stop beyond the candle, pips (15)", 15., 5., 60., 1.), p("bb", "Bollinger period (20)", 20., 5., 60., 1.), p("dev", "Bollinger deviations (2)", 2., 1., 4., 0.5), p("lo", "Stochastic buy level (20)", 20., 5., 40., 1.), p("hi", "Stochastic sell level (80)", 80., 60., 95., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (stop_p, bbn, dev, lo, hi) = (g("stop") * g("pip"), g("bb").round() as usize, g("dev"), g("lo"), g("hi"));
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let n = c.len();
    let mid = sma(c, bbn);
    let sd: Vec<f64> = (0..n).map(|i| if i + 1 < bbn { f64::NAN } else { (c[i + 1 - bbn..=i].iter().map(|v| (v - mid[i]).powi(2)).sum::<f64>() / bbn as f64).sqrt() }).collect();
    let (up, dn): (Vec<f64>, Vec<f64>) = (0..n).map(|i| (mid[i] + dev * sd[i], mid[i] - dev * sd[i])).unzip();
    let raw: Vec<f64> = (0..n).map(|i| if i < 8 { f64::NAN } else {
        let hh = h[i - 8..=i].iter().cloned().fold(f64::MIN, f64::max); let ll = l[i - 8..=i].iter().cloned().fold(f64::MAX, f64::min);
        if hh > ll { (c[i] - ll) / (hh - ll) * 100. } else { 50. } }).collect();
    let k = sma(&raw, 3);
    let first = (bbn + 1).max(12);
    let mut out = vec![];
    let mut t = from.max(first);
    while t < to {
        let buy = l[t] <= dn[t] && k[t] < lo && c[t] > o[t] && c[t - 1] < o[t - 1] && o[t] <= c[t - 1] && c[t] >= o[t - 1];
        let sell = h[t] >= up[t] && k[t] > hi && c[t] < o[t] && c[t - 1] > o[t - 1] && o[t] >= c[t - 1] && c[t] <= o[t - 1];
        let d = if buy { 1. } else if sell { -1. } else { t += 1; continue };
        let ep = c[t];
        let mut stop = if d > 0. { l[t] - stop_p } else { h[t] + stop_p };
        let mut lots: [Option<(usize, f64)>; 2] = [None, None];
        let mut resume = None;
        for j in t + 1..=to {
            if (d > 0. && l[j] <= stop) || (d < 0. && h[j] >= stop) {
                let gap = (d > 0. && o[j] <= stop) || (d < 0. && o[j] >= stop);
                let px = if gap { o[j] } else { stop };
                for q in 0..2 { if lots[q].is_none() { lots[q] = Some((j, px)); } }
                resume = Some(j); break;
            }
            let (t1, t2) = (mid[j - 1], if d > 0. { up[j - 1] } else { dn[j - 1] });
            let mut first_hit = false;
            if lots[0].is_none() && ((d > 0. && h[j] >= t1) || (d < 0. && l[j] <= t1)) { let gap = (d > 0. && o[j] >= t1) || (d < 0. && o[j] <= t1); lots[0] = Some((j, if gap { o[j] } else { t1 })); first_hit = true; }
            if lots[0].is_some() && lots[1].is_none() && ((d > 0. && h[j] >= t2) || (d < 0. && l[j] <= t2)) { let gap = (d > 0. && o[j] >= t2) || (d < 0. && o[j] <= t2); lots[1] = Some((j, if gap { o[j] } else { t2 })); }
            if first_hit { stop = ep; }
            if lots[1].is_some() { resume = Some(j); break; }
        }
        let open = resume.is_none();
        let pcs: Vec<(usize, f64)> = lots.iter().map(|z| z.unwrap_or((to, c[to]))).collect();
        let xi = pcs.iter().map(|z| z.0).max().unwrap();
        let mut tr = mk(d, t, ep, "close", xi, (pcs[0].1 + pcs[1].1) / 2., if open { "open" } else { "middle band, upper band or stop" }, open, t);
        let mut pieces: Vec<(usize, f64, f64)> = pcs.iter().map(|&(i, px)| (i, px, 0.5)).collect();
        pieces.sort_by_key(|z| z.0);
        tr.exits = pieces;
        out.push(tr);
        match resume { Some(j) => t = j.max(t + 1), None => break }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn two_halves_leave_and_the_pattern_is_found_both_ways() {
        let mut st = 5u64;
        let r: Vec<Row> = (0..4000).map(|i| { st = st.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); let u = ((st >> 33) as f64) / (1u64 << 31) as f64;
            let f = i as f64; let c = 1.10 + 0.05 * (f / 25.).sin() + 0.01 * (u - 0.5); let o = c + 0.01 * (0.5 - ((st >> 20) & 1023) as f64 / 1024.);
            Row { ticker: "T".into(), date: format!("{:05}", i), open: o, high: c.max(o) + 0.004 * u, low: c.min(o) - 0.004 * u, close: c, volume: None } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("fpbd_bsetup", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5 && t.iter().any(|z| z.dir > 0.) && t.iter().any(|z| z.dir < 0.));
        for z in &t { assert_eq!(z.exits.len(), 2); assert!((z.exits.iter().map(|e| e.2).sum::<f64>() - 1.).abs() < 1e-12); assert!(z.exit_i > z.legs[0].i || z.open); }
        assert!(run("fpbd_x", &x, 0, 5, &Params::new()).is_none());
    }
}
