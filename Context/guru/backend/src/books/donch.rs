//! Trend Following Manifesto, "The Donchian 5 & 20 Trading System" (trendfollowing.com system sheet, 4 pages; book id `donch`, catalogue row D072696; live since R4 #1207): Donchian's computerized 5 and 20 day
//! moving-average reversal system, Rules A, B, C (reverse), F (exit to flat), G (re-enter), the signal-timing rules 1-4 and the unit table. Coded by lane K6 (17 Dec 2026), reference authors/k4-build/wait-ref/donch.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "donch";
const ID: &str = "donch_5_20";

const NOTE: &str = "[2 unstated choices, R4 #1207] (1) the first basic signal at the start of the data: flat until a close is one full unit across the 20-day average, after 60 bars; (2) the printed price units are futures units, applied to the held back-adjusted prices. Settled from the two books that print the same rules (Luca pp.255-256; Following the Trend pdf 161-163): Rule F looks back 25 sessions, the unit at 400 and above is 0.40 (0.002 is a misprint). The 60-day clause compares the last 15 closes with the 45 before them. No results are printed.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Donchian 5 & 20 system: 20-day average reversal rules A-C, exit to flat Rule F, re-entry Rule G", group: "Trend Following Manifesto · Donchian", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, notes: NOTE, claim: None, rules: &[
            "E|Rule A: \"Has TC crossed the 20 DMA and penetrated by one full unit or more the maximum of the previous 20 DMA crossing in the same direction no matter how long ago? Yes = Reverse current position or if currently out take new position in direction of crossing.\" Rule B: crossing within the previous twenty days, TC exceeds by one full unit the previous fifteen closes; Rule C: otherwise the previous twenty-five closes.",
            "X|Rule F \"out\": TC crossed the 5 DMA opposite the CBS and exceeded by one full unit any previous 5 DMA penetration of the previous twenty-five days, unless the 20-day and 5-day exception clauses say no signal; Rule G re-enters in the CBS direction on a five-day penetration of one full unit more than any in the last twenty-five days.",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("donch", "Donchian 5 & 20", "20-day reversal, 5-day exit and re-entry")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![
        p("unit400", "One full unit for prices of 400 and above (0.40; the sheet misprints 0.002)", 0.40, 0.002, 1.0, 0.002),
        p("fdays", "Rule F truncated look-back in trading days (25)", 25., 10., 60., 1.),
    ])
}

fn days(d: &str) -> i64 {
    let (y, m, dd): (i64, i64, i64) = (d[..4].parse().unwrap_or(0), d[5..7].parse().unwrap_or(1), d[8..10].parse().unwrap_or(1));
    let (y, m) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let era = y.div_euclid(400); let yoe = y - era * 400;
    let doy = (153 * m + 2) / 5 + dd - 1; let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}
fn unit(px: f64, u400: f64) -> f64 {
    if px < 2. { 0.002 } else if px < 4. { 0.01 } else if px < 15. { 0.03 } else if px < 40. { 0.05 } else if px < 120. { 0.10 } else if px < 400. { 0.20 } else { u400 }
}
const EPS: f64 = 1e-9; // ties at exactly one unit are met (floating-point noise must not decide them)
fn sign(v: f64) -> i32 { if v > EPS { 1 } else if v < -EPS { -1 } else { 0 } } // a close on its average is on neither side

/// Runs of consecutive closes on one side of a moving average: (side, start, peak distance, peak bar, length so far) per bar's run.
struct Runs { side: Vec<i32>, start: Vec<usize> }
fn runs(c: &[f64], ma: &[f64]) -> Runs {
    let n = c.len(); let mut side = vec![0; n]; let mut start = vec![0; n];
    for i in 0..n {
        side[i] = if ma[i].is_finite() { sign(c[i] - ma[i]) } else { 0 };
        start[i] = if i > 0 && side[i] != 0 && side[i] == side[i - 1] { start[i - 1] } else { i };
    }
    Runs { side, start }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let u400 = p.get("unit400").copied().unwrap_or(0.40);
    let fd = p.get("fdays").copied().unwrap_or(25.).round().max(5.) as usize;
    let n = to + 1; let c = &x.c[..n];
    let sma = |w: usize| -> Vec<f64> { (0..n).map(|i| if i + 1 < w { f64::NAN } else { c[i + 1 - w..=i].iter().sum::<f64>() / w as f64 }).collect() };
    let (m5, m20) = (sma(5), sma(20));
    let (r5, r20) = (runs(c, &m5), runs(c, &m20));
    let dist = |ma: &[f64], i: usize| (c[i] - ma[i]).abs();
    // counted previous penetrations of side `d` in runs that ended before bar t's own run; `lo` = earliest peak bar allowed
    let counted = |r: &Runs, ma: &[f64], t: usize, d: i32, lo: usize, last: bool| -> f64 {
        let mut best = 0.0f64; let mut i = 0usize;
        let cur = r.start[t];
        while i < t {
            if r.side[i] == d {
                let s = r.start[i]; let mut e = i; while e + 1 < n && r.side[e + 1] == d && r.start[e + 1] == s { e += 1; }
                if e < cur {
                    let (mut pk, mut pb) = (0.0f64, s); for k in s..=e { let dd = dist(ma, k); if dd > pk { pk = dd; pb = k; } }
                    let len = e - s + 1; let u = x.dollars(pb, unit(x.printed(pb, c[pb]), u400));
                    let ok = if len == 1 { pk + EPS >= 3. * u } else { pk + EPS >= u };
                    if ok && pb >= lo && (last || pk > best) { best = pk; }
                }
                i = e + 1;
            } else { i += 1; }
        }
        best
    };
    let maxdist = |ma: &[f64], a: usize, b: usize| -> f64 { (a..=b).map(|k| dist(ma, k)).fold(0.0, f64::max) };
    // week structure for the timing rules
    let wk: Vec<i64> = (0..n).map(|i| (days(&x.r[i].date) + 3).div_euclid(7)).collect();
    let dy: Vec<i64> = (0..n).map(|i| days(&x.r[i].date)).collect();
    let (mut pos, mut cbs) = (0i32, 0i32); let mut cbs_start = 0usize;
    let mut orders: Vec<(usize, bool, i32)> = Vec::new(); // (fill bar, at close, new position)
    for t in 60.max(from)..to {
        let (u, dd20, dd5) = (x.dollars(t, unit(x.printed(t, c[t]), u400)), dist(&m20, t), dist(&m5, t));
        let s20 = r20.side[t]; let s5 = r5.side[t];
        if s20 == 0 { continue; }
        let mut newpos: Option<i32> = None; let mut to_a = pos == 0; let mut to_f = false;
        if pos != 0 {
            if sign(c[t] - c[t - 1]) == cbs { continue; }
            if s20 == cbs { if s5 == cbs { continue; } to_a = true; }
            else if dd20 + EPS >= u { to_a = true; } else { to_f = true; }
        }
        let mut done = false;
        if to_a {
            // Rule A
            let thr = counted(&r20, &m20, t, s20, 0, true); // "the previous crossing", not the largest ever
            if dd20 + EPS >= thr + u && (pos != s20) { newpos = Some(s20); done = true; }
            if !done {
                // Rules B / C: direction against the CBS when in a position, with the crossing when out
                let d = if pos != 0 { -cbs } else { s20 };
                if cbs != 0 || pos == 0 {
                    let recent = cbs != 0 && t - cbs_start <= 20 + 0 && cbs_start < t;
                    let w = if recent { 15 } else { 25 };
                    if d != 0 && d == s20 && t >= w { // Rules B and C act on a close across the 20-day average
                        let prev = &c[t - w..t];
                        let hit = if d > 0 { c[t] + EPS >= prev.iter().cloned().fold(f64::MIN, f64::max) + u } else { c[t] - EPS <= prev.iter().cloned().fold(f64::MAX, f64::min) - u };
                        if hit && pos != d { newpos = Some(d); done = true; }
                    }
                }
            }
            if !done && pos != 0 { to_f = true; }
        }
        if !done && to_f && pos != 0 {
            // Rule F
            let thr = counted(&r5, &m5, t, -cbs, t.saturating_sub(fd), false);
            if s5 == -cbs && dd5 + EPS >= thr + u {
                let p15 = maxdist(&m20, t - 14, t); let p60 = maxdist(&m20, t - 59, t - 15);
                if p15 + EPS >= p60 + u {
                    let p5 = maxdist(&m5, t - fd, t - 1);
                    if dd5 + EPS >= p5 + u { newpos = Some(0); done = true; } // else exception: no signal
                } else { newpos = Some(0); done = true; }
            } else {
                // Rule G applies only when out; in a position there is no signal
            }
        }
        if !done && pos == 0 && cbs != 0 {
            // Rule G
            let thr = counted(&r5, &m5, t, cbs, t.saturating_sub(fd), false);
            if s5 == cbs && dd5 + EPS >= thr + u { newpos = Some(cbs); }
        }
        if let Some(np) = newpos {
            if np != 0 { if cbs != np || pos == 0 { cbs_start = r20.start[t]; } cbs = np; }
            pos = np;
            // timing rules 1-4
            let last_of_week = t + 1 >= n || wk[t + 1] != wk[t];
            let before_last = t + 2 < n && wk[t + 1] == wk[t] && wk[t + 2] != wk[t + 1];
            let gap = t + 1 < n && wk[t + 1] == wk[t] && dy[t + 1] - dy[t] > 1;
            let fill = if before_last { Some((t + 1, true)) }
                else if last_of_week { Some((t + 1, false)) }
                else if gap { if np < 0 || (np == 0 && cbs < 0) { Some((t + 1, false)) } else { Some((t + 2, false)) } }
                else { Some((t + 2, false)) };
            if let Some((fi, atc)) = fill { if fi <= to { orders.push((fi, atc, np)); } }
        }
    }
    orders.sort_by_key(|o| (o.0, o.1));
    let mut out = Vec::new(); let mut sim = 0i32; let mut cur: Option<(usize, f64, i32)> = None;
    for (fi, atc, np) in orders {
        if np == sim { continue; }
        let px = if atc { c[fi] } else { x.o[fi] };
        if let Some((ei, ep, d)) = cur.take() {
            out.push(Trade { dir: d as f64, legs: vec![Leg { i: ei, px: ep, w: 1. }], exit_i: fi, exit_px: px, reason: "rule".into(), entry_kind: "rule", signal_i: ei, open: false, exits: vec![] });
        }
        sim = np;
        if np != 0 { cur = Some((fi, px, np)); }
    }
    if let Some((ei, ep, d)) = cur { if ei < to { out.push(Trade { dir: d as f64, legs: vec![Leg { i: ei, px: ep, w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "rule", signal_i: to, open: true, exits: vec![] }); } }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn rule_a_measures_against_the_previous_crossing_only() {
        // above the 20-day average: a big run, a small run, then a close beating only the small one
        let mut px = vec![100.; 60];
        px.extend([110., 110., 90., 90., 102., 102., 90., 90., 90., 105., 105., 105., 105.]);
        let r: Vec<Row> = px.iter().enumerate().map(|(i, &v)| Row { ticker: "T".into(), date: format!("2000-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: v, high: v, low: v, close: v, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().any(|t| t.dir > 0. && t.legs[0].i >= 69), "no buy on the last run");
    }
}
