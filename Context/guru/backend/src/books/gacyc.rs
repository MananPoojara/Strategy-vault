//! Lane K4 (17 Dec 2026, D015920; lead order 02:16): Al Gietzen, "Advanced Cycle Trading" (Probus 1995), the reactivity indicator system: reactivity = momentum x (range / average range) /
//! (volume / average volume) (ch.2.6, pdf 82-85, App. B pdf 227-228), Rule 1 (turn of the indicator, pdf 119), the computed volatility stop (ch.4.3, pdf 133-135, 231), trade at the close (pdf 120).
//! Book id `gacyc`. HELD: more than four counted labelled choices (R4 #339); the code and the independent reference (authors/catalog-1214/k4/gacyc_ref.py) are kept, no result is published.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::tselhs::Book;

pub const BOOK: &str = "gacyc";
const ID: &str = "gacyc_reactivity";

const NOTE: &str = "[HELD: 6 counted labelled choices (R4 #339, #403)] The book prints (pdf 83-85, 113, 133-135): midpoint P = (high + low) / 2; momentum M = P - P(m days ago); aspect factor f = (R / Rbar) / (V / Vbar) with R the m-day high-low range, V the m-day volume total and Rbar, Vbar their trailing exponential averages over three and a half to four cycles (smoothing constant 2 / 101 = 0.02 for a 12-day indicator); reactivity rho = f x M; a smoothed line with constant 0.4 (4-8 day), 0.33 (12-15 day) or 0.2 (longer); 'In the case of the short-cycle indicator, the trade signal is given by the data point crossing the smoothed line'. Rule 1 (p.95): 'Buy (go long) the commodity when the primary indicator turns up from its low, and sell (go short) the commodity when the indicator turns down from its top'; trades 'late in the day (near the close)' (p.96). Wheat: a 29-day cycle with a 12-day primary reactivity (ch.5.1, pdf 139-140). Stop (pp.109-111): S(long) = M - D, S(short) = M + D with M the exponential average of the daily midpoint (constant 0.4), D = Rd / 2 + k x sigma, Rd the exponential average of the daily range (0.13 for a 30-day cycle), sigma the standard deviation of the daily range over the half-period, k 1.8-2.75 (2.0), the stop smoothed again with constant 0.5. Counted choices: (1) the 'turn' is the reactivity data point crossing its smoothed line (the book prints that test for the short cycle only); (2) Rule 2 (the critical-range holds, pp.95, 84-85) and the Rule 4 gap adjunct are not applied, the system reverses at every turn; (3) the half-period for sigma is 15 days and k = 2.0; (4) all averages start at the first value defined (no warm-up), the stop is checked on the next day with an open beyond it filling at the open, a stopped-out position stays flat until the next turn; (5) volume is the file's daily volume with no roll or open-interest handling (the book uses the highest open-interest contract); (6) the detrending cycle analysis and the divergence and money-flow checks are dropped. Price return, no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Gietzen reactivity indicator: 12-day reactivity turn reverses the position at the close, computed volatility stop", group: "Gietzen · Advanced Cycle Trading",
        session: 0, dir: "Long/Short", status: Status::NotTestable("Withheld (R4 #339 / #403): six counted labelled choices (the turn definition, the omitted Rule 2 holds, the stop parameters, averaging starts and the stop-out handling, the volume and roll, the dropped detrending and divergence checks); the code and the independent reference are kept, no result is published"),
        needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|reactivity = (R / Rbar) / (V / Vbar) x (P - P(m ago)), smoothed line constant 0.33 (pdf 83-85, 113)",
            "E|\"Buy (go long) the commodity when the primary indicator turns up from its low, and sell (go short) ... when the indicator turns down from its top\"; trade near the close (pp.95-96)",
            "X|reverse at the next turn; stop = extended midpoint -/+ (half the average daily range + k x sigma of the range), smoothed 0.5 (pp.109-111)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((ID, "Gietzen reactivity indicator", "Advanced Cycle Trading")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == ID).then(|| vec![pd("m", "Half-cycle length of the primary indicator (wheat 12)", 12., 4., 30., 1.), pd("sa", "Smoothing constant of the reactivity line (0.33 for 12-15 days)", 0.33, 0.1, 0.6, 0.01), pd("k", "Stop factor k (1.8-2.75)", 2.0, 1., 3., 0.05)])
}

fn ema(v: &[f64], a: f64, start: usize) -> Vec<f64> {
    let mut o = vec![f64::NAN; v.len()];
    for t in start..v.len() { o[t] = if t == start { v[t] } else { a * v[t] + (1.0 - a) * o[t - 1] }; }
    o
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || to >= x.c.len() || from > to { return None; }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (m, sa, kf) = (g("m").round() as usize, g("sa"), g("k"));
    let n = x.c.len();
    let vol: Vec<f64> = x.r.iter().map(|r| r.volume.filter(|v| *v > 0.0).unwrap_or(f64::NAN)).collect();
    let pm: Vec<f64> = (0..n).map(|i| (x.h[i] + x.l[i]) / 2.0).collect();
    let rng: Vec<f64> = (0..n).map(|i| x.h[i] - x.l[i]).collect();
    if n <= m + 2 { return Some(vec![]); }
    let mut rm = vec![f64::NAN; n];
    let mut vm = vec![f64::NAN; n];
    for t in m..n {
        rm[t] = x.h[t + 1 - m..=t].iter().cloned().fold(f64::MIN, f64::max) - x.l[t + 1 - m..=t].iter().cloned().fold(f64::MAX, f64::min);
        vm[t] = vol[t + 1 - m..=t].iter().sum();
    }
    let a = 2.0 / 101.0;
    let (rb, vb) = (ema(&rm, a, m), ema(&vm, a, m));
    let rho: Vec<f64> = (0..n).map(|t| if t < m { f64::NAN } else { (pm[t] - pm[t - m]) * (rm[t] / rb[t]) / (vm[t] / vb[t]) }).collect();
    let sm = ema(&rho, sa, m);
    // computed stops, known after the close of day t for day t + 1
    let (mx, rd) = (ema(&pm, 0.4, 0), ema(&rng, 0.13, 0));
    let h = 15usize;
    let (mut raw_l, mut raw_s) = (vec![f64::NAN; n], vec![f64::NAN; n]);
    for t in h - 1..n {
        let w = &rng[t + 1 - h..=t];
        let mean = w.iter().sum::<f64>() / h as f64;
        let sd = (w.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / h as f64).sqrt();
        let d = rd[t] / 2.0 + kf * sd;
        raw_l[t] = mx[t] - d; raw_s[t] = mx[t] + d;
    }
    let (stl, sts) = (ema(&raw_l, 0.5, h - 1), ema(&raw_s, 0.5, h - 1));
    let mut b = Book::new();
    for t in (m + 1)..=to {
        let side = b.side();
        if side != 0.0 {
            let s = if side > 0.0 { stl[t - 1] } else { sts[t - 1] };
            if s.is_finite() {
                let hit = if side > 0.0 { if x.o[t] <= s { Some(x.o[t]) } else if x.l[t] <= s { Some(s) } else { None } }
                          else if x.o[t] >= s { Some(x.o[t]) } else if x.h[t] >= s { Some(s) } else { None };
                if let Some(px) = hit { b.exit(t, px, "computed stop"); }
            }
        }
        if t < from || !(rho[t].is_finite() && sm[t].is_finite() && rho[t - 1].is_finite() && sm[t - 1].is_finite()) { continue; }
        if rho[t] > sm[t] && rho[t - 1] <= sm[t - 1] { b.enter(1.0, t, x.c[t], "close"); }
        if rho[t] < sm[t] && rho[t - 1] >= sm[t - 1] { b.enter(-1.0, t, x.c[t], "close"); }
    }
    Some(b.done(to, x.c[to]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(n: usize) -> Vec<Row> {
        (0..n).map(|i| { let f = i as f64; let c = 100.0 + 12.0 * (f / 9.0).sin() + 3.0 * (f / 2.7).cos() + 0.03 * f;
            Row { ticker: "T".into(), date: format!("2020-{:02}-{:02}", i / 28 % 12 + 1, i % 28 + 1), open: c - 0.5 * (f / 2.3).sin(), high: c + 1.5 + (f / 4.0).sin().abs(), low: c - 1.3, close: c, volume: Some(1e5 * (2.0 + (f / 5.0).cos())) } }).collect()
    }
    #[test]
    fn the_card_is_held_reverses_and_needs_volume() {
        assert!(matches!(catalogue()[0].status, Status::NotTestable(_)) && catalogue()[0].needs_volume);
        let r = rows(400);
        let x = Ctx::new(&r, &r, &[]);
        assert!(run("other", &x, 0, 399, &Params::new()).is_none());
        let t = run(ID, &x, 0, 399, &Params::new()).unwrap();
        assert!(t.len() > 8 && t.iter().any(|z| z.dir > 0.0) && t.iter().any(|z| z.dir < 0.0));
        for w in t.windows(2) { assert!(w[0].exit_i <= w[1].legs[0].i); }
        // no volume: no reactivity, no trades
        let mut r2 = rows(400);
        for z in r2.iter_mut() { z.volume = None; }
        let x2 = Ctx::new(&r2, &r2, &[]);
        assert!(run(ID, &x2, 0, 399, &Params::new()).unwrap().is_empty());
    }
    #[test]
    fn ema_starts_at_the_first_value() {
        let e = ema(&[f64::NAN, 2.0, 4.0], 0.5, 1);
        assert!(e[0].is_nan() && e[1] == 2.0 && e[2] == 3.0);
    }
    /// GACYC_CSV=<stocks csv> GACYC_T=<ticker> GACYC_DUMP=<out>: trades of the card on one ticker, for authors/catalog-1214/k4/gacyc_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(csv), Ok(tk), Ok(out)) = (std::env::var("GACYC_CSV"), std::env::var("GACYC_T"), std::env::var("GACYC_DUMP")) else { return };
        let mut r: Vec<Row> = Vec::new();
        for l in std::fs::read_to_string(csv).unwrap().lines().skip(1) {
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != tk { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            r.push(Row { ticker: tk.clone(), date: format!("{}-{}-{}", d[2], d[1], d[0]), open: c[2].parse().unwrap(), high: c[3].parse().unwrap(), low: c[4].parse().unwrap(), close: c[5].parse().unwrap(), volume: c.get(6).and_then(|v| v.parse().ok()) });
        }
        r.sort_by(|a, b| a.date.cmp(&b.date));
        let x = Ctx::new(&r, &r, &[]);
        let mut s = String::new();
        for (tag, kv) in [("", ""), ("|m=14", "m=14"), ("|k=1.8", "k=1.8")] {
            let mut p = Params::new();
            if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
            for tr in run(ID, &x, 0, r.len() - 1, &p).unwrap() { s += &format!("{ID}{tag}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\t{}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.legs[0].px, tr.exit_px, tr.reason, tr.open); }
        }
        std::fs::write(out, s).unwrap();
    }
}
