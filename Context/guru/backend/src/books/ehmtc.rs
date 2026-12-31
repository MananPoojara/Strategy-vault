//! John F. Ehlers, 'MESA and Trading Market Cycles' (Wiley 1992; research share copy), ch.6 'How Cycles Help Trading' (Ehlers Leading Indicator, printed pp.68-70) and ch.7 'Setting Stops'
//! (accelerating stop, printed pp.73-75); dominant cycle by maximum-entropy (Burg) spectral analysis, ch.4-5. Book id `ehmtc` (the existing catalogue book). Lane K4 (catalogue-1214, D038850; lead audit 16 Dec 2026 found the rule).
//! The chapter 11-12 discretionary MESA procedures stay NotTestable. Independent reference authors/catalog-1214/k4/eheli_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "ehmtc";
const ID: &str = "ehmtc_eli";
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "The book's examples are daily S&P 500, T-bond and Deutschemark futures; here the rule runs on daily bars of actual stocks, ETFs and indices (US and NSE) (R4 #340).",
    basis: "John F. Ehlers, MESA and Trading Market Cycles, ELI printed pp.68-70 and the accelerating stop pp.73-75; independent check authors/catalog-1214/k4/eheli_ref.py.",
};

const NOTE: &str = "[4 card-specific unstated choices (R4 #339)] The book prints (pp.68-75): the detrended synthetic price (DSP) is the EMA with twice the smoothing of 3 / (dominant cycle) (the faster) less the EMA with smoothing 3 / (dominant cycle); the ELI is the DSP less an EMA of the DSP with the second smoothing, divided by .682; 'When the indicator crosses the synthetic price from the top, sell on the next period ... buy when the indicator crosses the synthetic price from the bottom'; entries at the open, or by stop-and-reverse; the initial stop is the entry day's low (high) less (plus) the average daily range over half the dominant cycle, none on the entry day, then Stop(D+1) = Low(D) - (1 - 2 * Age / DC) * (Low(D) - Stop(D)) (mirror for shorts); a stop hit reverses. The dominant cycle is measured by maximum-entropy spectral analysis over 8 to 50 days with a data length equal to the previous cycle length. Unstated: (1) the dominant cycle is the period of 8 to 50 days with the largest Burg all-pole power, from the last N closes (N = the previous day's cycle rounded, 16 to 100, first 20), linearly detrended, with floor(N / 4) poles (4 to 15); (2) the cycle and half-cycle are rounded to whole days and Age = bars since the entry bar; (3) the book's trend-mode gate (trend-following in trending markets) is not applied: the card trades cycle mode only, always in the market by stop-and-reverse; (4) a signal at the previous close reverses at the next open before the stop is tested, a stop hit fills at the stop or at a gap open and reverses there, a stop that sits above the day's low after the half cycle is hit on the next bar. Daily stock, ETF and index bars are the data adaptation (R4 #340).";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, group, status, rules, notes| StrategyDef { id, name, group, session: 0, dir: "Long/Short", status,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None };
    vec![
        d(ID, "Ehlers Leading Indicator (ELI) crossing stop-and-reverse with the accelerating stop", "Ch. 6-7 \u{b7} Leading indicator and stops", Status::Live,
          &["F|DSP = EMA(smoothing 6 / DC) - EMA(smoothing 3 / DC) of price (fast less slow); ELI = (DSP - EMA(DSP, 6 / DC)) / .682 (p.68-70)",
            "E|\"When the indicator crosses the synthetic price from the top, sell on the next period ... Conversely, buy when the indicator crosses the synthetic price from the bottom\" (p.68)",
            "X|\"Stop (D + 1) = Low (D) - (1 - 2 * Age/DC) * (Low (D) - Stop (D))\"; initial stop one average daily range (half-cycle average) beyond the entry day's low or high; a stop hit reverses (p.73-75)"], NOTE),
        d("ehmtc_half_cycle", "Half-cycle against full-cycle moving average", "Ch. 4 \u{b7} Moving averages", Status::Live,
          &["E|\"You would buy when the half-cycle moving average crosses the full-cycle moving average from top to bottom\" (p.39)",
            "E|\"You would sell when the half-cycle moving average crosses the full-cycle moving average from bottom to top\" (p.39)",
            "X|Stop and reverse: the opposite cross closes the trade and opens the other side; no stop (p.39)"],
          "[4 choices] No printed result: the book draws the rule on a perfect sine wave only (pp.38-39) and it is the opposite of a trend-following crossover. (1) The dominant cycle is this card's own Burg estimate (the same as the ELI card, first cycle 20 days, 100 bars of warm-up); (2) simple averages of the close over the rounded half cycle and full cycle; (3) a cross is filled at the next open; (4) stop-and-reverse, no stop or other exit."),
        d("ehmtc_accel_stop", "Accelerating cycle stop", "Ch. 7 \u{b7} Setting stops", Status::NotTestable("exit only; it is coded as part of ehmtc_eli (the book attaches it to its MESA entries)"),
          &["X|Initial stop: entry-day low less the average daily range over half the dominant cycle (long). (p.72)",
            "X|Stop(D+1) = Low(D) - (1 - 2*Age/DC)*(Low(D) - Stop(D)). (p.73)"], ""),
        d("ehmtc_mode_trading", "Trend-mode / cycle-mode trading with MESA", "Ch. 11-12 \u{b7} Putting it all together / Trading with MESA",
          Status::NotTestable("judgement: daily procedure reads the MESA spectrum, prediction quality and SAR choice (pp.110-123)"),
          &["E|Trend Mode if price has not touched the instantaneous trendline within the last half dominant cycle; use a trend-following technique such as a double moving average or parabolic SAR.",
            "E|Cycle Mode: trade turning points predicted by MESA when backtested predictions are consistent."], ""),
        d("ehmtc_osc", "Cycle-tuned RSI / Stochastic / MACD", "Ch. 6 \u{b7} How cycles help trading", Status::NotTestable("indicator tuning advice; no entry/exit rule"),
          &["F|Set the RSI/Stochastic observation period to half the dominant cycle."], ""),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { id.starts_with("ehmtc_").then_some(("ehmtc", "Ehlers MESA & Trading Market Cycles (1992)", "cycle stop-and-reverse")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID && id != "ehmtc_half_cycle" { return None; }
    Some(vec![ParamDef { key: "dc0", label: "First dominant cycle in days (unstated; 20)", def: 20., min: 8., max: 50., step: 1. }])
}

/// Burg all-pole power at period `per` for the series `x` (mean removed, linear trend removed), `m` poles.
fn burg_power(x: &[f64], m: usize, pers: &[usize]) -> Vec<f64> {
    let n = x.len();
    let (mut f, mut b) = (x.to_vec(), x.to_vec());
    let mut a = vec![1.0f64];
    let mut e = x.iter().map(|v| v * v).sum::<f64>() / n as f64;
    for k in 0..m {
        let (mut num, mut den) = (0., 0.);
        for i in k + 1..n { num += f[i] * b[i - 1]; den += f[i] * f[i] + b[i - 1] * b[i - 1]; }
        if den <= 0. { break; }
        let r = -2. * num / den;
        let mut na = vec![0.; k + 2];
        for j in 0..=k + 1 { let l = if j <= k { a[j] } else { 0. }; let rr = if k + 1 - j <= k { a[k + 1 - j] } else { 0. }; na[j] = l + r * rr; }
        let (of, ob) = (f.clone(), b.clone());
        for i in k + 1..n { f[i] = of[i] + r * ob[i - 1]; b[i] = ob[i - 1] + r * of[i]; }
        a = na; e *= 1. - r * r;
    }
    pers.iter().map(|&p| {
        let w = 2. * std::f64::consts::PI / p as f64;
        let (mut re, mut im) = (0., 0.);
        for (j, aj) in a.iter().enumerate() { re += aj * (w * j as f64).cos(); im -= aj * (w * j as f64).sin(); }
        e / (re * re + im * im).max(1e-300)
    }).collect()
}

fn dominant_cycle(c: &[f64], t: usize, prev: f64) -> f64 {
    let n = (prev.round() as usize).clamp(16, 100);
    if t + 1 < n { return prev; }
    let w = &c[t + 1 - n..=t];
    let nf = n as f64;
    let (mx, my) = ((nf - 1.) / 2., w.iter().sum::<f64>() / nf);
    let (mut sxy, mut sxx) = (0., 0.);
    for (i, v) in w.iter().enumerate() { sxy += (i as f64 - mx) * (v - my); sxx += (i as f64 - mx) * (i as f64 - mx); }
    let slope = sxy / sxx;
    let x: Vec<f64> = w.iter().enumerate().map(|(i, v)| v - my - slope * (i as f64 - mx)).collect();
    let pers: Vec<usize> = (8..=50).collect();
    let pw = burg_power(&x, (n / 4).clamp(4, 15), &pers);
    let mut best = 0;
    for i in 1..pw.len() { if pw[i] > pw[best] { best = i; } }
    pers[best] as f64
}

/// Printed pp.38-39: long when the half-cycle average falls below the full-cycle one, short when it rises above.
fn half_cycle(x: &Ctx, from: usize, to: usize, dc0: f64) -> Vec<Trade> {
    let c = &x.c;
    let mut dc = dc0.round().clamp(8., 50.);
    let (mut half, mut full) = (vec![f64::NAN; to + 1], vec![f64::NAN; to + 1]);
    for t in from..=to {
        if !c[t].is_finite() { continue; }
        dc = dominant_cycle(c, t, dc);
        let (n, m) = (dc.round() as usize, (dc / 2.).round() as usize);
        if t + 1 >= n && t >= from + 100 {
            full[t] = c[t + 1 - n..=t].iter().sum::<f64>() / n as f64;
            half[t] = c[t + 1 - m..=t].iter().sum::<f64>() / m as f64;
        }
    }
    full.resize(c.len(), f64::NAN);
    half.resize(c.len(), f64::NAN);
    crate::books::gtlypt::cross_reverse(x, &full, &half, from, to)
}

struct Pos { dir: f64, e: usize, px: f64, stop: f64, sig: usize }
fn finish(p: &Pos, k: usize, px: f64, why: &str, open: bool) -> Trade {
    Trade { dir: p.dir, legs: vec![Leg { i: p.e, px: p.px, w: 1. }], exit_i: k, exit_px: px, reason: why.into(), entry_kind: "open", signal_i: k, open, exits: vec![] }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id == "ehmtc_half_cycle" { return (from <= to && to < x.r.len()).then(|| half_cycle(x, from, to, p.get("dc0").copied().unwrap_or(20.))); }
    if id != ID { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut dc = p.get("dc0").copied().unwrap_or(20.).round().clamp(8., 50.);
    let (mut e1, mut e2, mut ed) = (f64::NAN, f64::NAN, f64::NAN);
    let mut out = Vec::new();
    let mut pos: Option<Pos> = None;
    let mut pending: Option<(f64, usize)> = None; // signal at the previous close
    let mut prev_diff = f64::NAN;
    for t in from..=to {
        if ![o[t], h[t], l[t], c[t]].iter().all(|v| v.is_finite()) { continue; }
        // 1. signal from the previous close executes at this open
        if let Some((dir, s)) = pending.take() {
            if pos.as_ref().map_or(true, |q| q.dir != dir) {
                if let Some(q) = pos.take() { out.push(Trade { signal_i: s, ..finish(&q, t, o[t], "ELI crossing", false) }); }
                let half = ((dc / 2.).round() as usize).max(1);
                let avg = (1..=half).filter(|k| t >= *k).map(|k| h[t - k] - l[t - k]).sum::<f64>() / half as f64;
                let stop = if dir > 0. { l[t] - avg } else { h[t] + avg };
                pos = Some(Pos { dir, e: t, px: o[t], stop, sig: s });
            }
        }
        // 2. the stop of an open trade (none on the entry bar)
        if let Some(q) = pos.as_ref() {
            if t > q.e {
                let hit = if q.dir > 0. { l[t] <= q.stop } else { h[t] >= q.stop };
                if hit {
                    let gap = if q.dir > 0. { o[t] <= q.stop } else { o[t] >= q.stop };
                    let px = if gap { o[t] } else { q.stop };
                    let (d, s) = (q.dir, q.sig);
                    if let Some(q) = pos.take() { out.push(finish(&q, t, px, "stop and reverse", false)); }
                    let half = ((dc / 2.).round() as usize).max(1);
                    let avg = (1..=half).filter(|k| t >= *k).map(|k| h[t - k] - l[t - k]).sum::<f64>() / half as f64;
                    let ns = if d > 0. { h[t] + avg } else { l[t] - avg };
                    pos = Some(Pos { dir: -d, e: t, px, stop: ns, sig: s });
                }
            }
        }
        // 3. indicators at this close
        dc = dominant_cycle(c, t, dc);
        let k1 = (3. / dc).min(1.); let k2 = (2. * k1).min(1.);
        e1 = if e1.is_nan() { c[t] } else { e1 + k1 * (c[t] - e1) };
        e2 = if e2.is_nan() { c[t] } else { e2 + k2 * (c[t] - e2) };
        let dsp = e2 - e1;
        ed = if ed.is_nan() { dsp } else { ed + k2 * (dsp - ed) };
        let eli = (dsp - ed) / 0.682;
        let diff = eli - dsp;
        if t >= from + 100 && prev_diff.is_finite() {
            if prev_diff > 0. && diff < 0. { pending = Some((-1., t)); } else if prev_diff < 0. && diff > 0. { pending = Some((1., t)); }
        }
        if diff != 0. { prev_diff = diff; }
        // 4. the next stop of the open trade
        if let Some(q) = pos.as_mut() {
            if t >= q.e {
                let age = (t - q.e) as f64;
                let f = 1. - 2. * age / dc.round();
                q.stop = if q.dir > 0. { l[t] - f * (l[t] - q.stop) } else { h[t] + f * (q.stop - h[t]) };
            }
        }
    }
    if let Some(q) = pos { out.push(finish(&q, to, c[to], "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    #[test]
    fn half_cycle_trades_a_sine_after_warm_up() {
        let c: Vec<f64> = (0..300).map(|i| 100. + 10. * (i as f64 * std::f64::consts::TAU / 20.).sin()).collect();
        let r: Vec<crate::Row> = c.iter().enumerate().map(|(i, &c)| crate::Row { ticker: "T".into(), date: format!("d{i:03}"), open: c, high: c + 1., low: c - 1., close: c, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = half_cycle(&x, 0, 299, 20.);
        assert!(t.len() > 5 && t.iter().all(|t| t.legs[0].i > 100));
        assert!(t.windows(2).all(|w| w[0].dir == -w[1].dir));
    }
    #[test]
    fn burg_finds_a_pure_cycle_of_twenty_days() {
        let x: Vec<f64> = (0..60).map(|i| (2. * std::f64::consts::PI * i as f64 / 20.).sin()).collect();
        let pers: Vec<usize> = (8..=50).collect();
        let pw = burg_power(&x, 15, &pers);
        let best = (0..pw.len()).max_by(|a, b| pw[*a].partial_cmp(&pw[*b]).unwrap()).unwrap();
        assert!((pers[best] as i32 - 20).abs() <= 1);
    }
    #[test]
    fn dominant_cycle_of_a_trending_sine_is_still_found() {
        let c: Vec<f64> = (0..120).map(|i| 100. + 0.3 * i as f64 + 5. * (2. * std::f64::consts::PI * i as f64 / 24.).sin()).collect();
        assert!((dominant_cycle(&c, 119, 48.) - 24.).abs() <= 3.);
    }
    /// Dumps the card's trades on one ticker of us_data.csv (EHELI_CSV, EHELI_T, EHELI_DUMP) for authors/catalog-1214/k4/eheli_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(csv), Ok(tk), Ok(out)) = (std::env::var("EHELI_CSV"), std::env::var("EHELI_T"), std::env::var("EHELI_DUMP")) else { return };
        let mut r: Vec<crate::Row> = Vec::new();
        for l in std::fs::read_to_string(csv).unwrap().lines().skip(1) {
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != tk { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            r.push(crate::Row { ticker: tk.clone(), date: format!("{}-{}-{}", d[2], d[1], d[0]), open: c[2].parse().unwrap(), high: c[3].parse().unwrap(), low: c[4].parse().unwrap(), close: c[5].parse().unwrap(), volume: None });
        }
        r.sort_by(|a, b| a.date.cmp(&b.date));
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap();
        let mut s = String::new();
        for tr in &t { s += &format!("{}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.reason, tr.legs[0].px, tr.exit_px, tr.open); }
        std::fs::write(out, s).unwrap();
    }
}
