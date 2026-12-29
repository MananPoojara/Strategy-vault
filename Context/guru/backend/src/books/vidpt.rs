//! Ganapathy Vidyamurthy, "Pairs Trading: Quantitative Methods and Analysis" (Wiley 2004; catalogue row D057137; book id `vidpt`), Ch.5 "A trading strategy" (printed pp.94-96), Ch.7 the regression
//! approach to the cointegration coefficient and the premium (pp.119-121) and Ch.8 the band design (pp.131-136). Printed: the spread of two cointegrated stocks is log p(A) - gamma x log p(B) with
//! equilibrium (premium) mu; "the trades are put on and unwound on a deviation of Delta on either direction from the long-run equilibrium: we buy the portfolio (long A and short B) when the time
//! series is Delta below the mean and sell the portfolio (sell A and buy B) when the time series is Delta above the mean"; for a white-noise spread the optimal Delta is 0.75 sigma (pp.120-121,
//! simulation p.134). The book prints only a hypothetical numbers example (p.96, gamma 1.5, Delta 0.045), no results. Lane K5 (17 Dec 2026, lead audit result 04:58). Runs on the two-leg spread account
//! (crate::spread) on the SPY calendar with the vault's declared stock pairs (books::vanvliet::PAIRS). Reference authors/conv-1123/k6-held/vidpt_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef};
use crate::spread::{self, Leg};

pub const BOOK: &str = "vidpt";
pub const PAIR: &str = "vidpt_pairs_delta";

const NOTE: &str = "[4 card-specific unstated choices, at the limit, R4 #1094] Printed: spread = log p(A) - gamma log p(B) minus the premium mu (regression approach, ch.7); regress both ways and take the larger of the two coefficients, which fixes the independent stock ('We suggest going with the larger of the two', pdf p.120); long A and short B when the spread is Delta below its mean, short A and long B when it is Delta above it, unwound on the deviation of Delta in the other direction (p.95), Delta = 0.75 sigma for a white-noise spread (pp.120-121). 90 days of closes as in the printed example (pdf p.121; 250 is an option). Unstated: (1) the pairs, the vault's same-sector US pairs, not the book's: the book's tradability check ('if we are satisfied') has no threshold and is not run, nor is its bootstrap test; (2) the regression is refreshed daily on the closes before the signal day, the open position keeping the orientation chosen at entry; (3) Delta is the white-noise 0.75 sigma instead of the book's nonparametric estimate, whose smoothing is not printed; (4) fill at the signal close.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: PAIR, name: "Cointegration pairs: long A / short B at Delta below the regression mean, unwound at Delta above (Delta = 0.75 sigma)", group: "Pairs trading · Ch.5 and Ch.8", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|spread = log p(A) - gamma x log p(B) with equilibrium mu (the regression approach, pp.119-121); Delta = 0.75 sigma for a white-noise spread (pp.120-121)",
            "E|\"We buy the portfolio (long A and short B) when the time series is Delta below the mean and sell the portfolio (sell A and buy B) when the time series is Delta above the mean\" (p.95)",
            "X|\"the trades are put on and unwound on a deviation of Delta on either direction\": unwound at the opposite deviation (p.95)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == PAIR).then_some(("vidpt", "Vidyamurthy pairs, Delta bands", "0.75 sigma, 90-day regression")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != PAIR { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("k", "Delta in standard deviations of the regression residual (printed 0.75 for white noise)", 0.75, 0.25, 3., 0.25), p("window", "Trading days of the regression before the signal day (printed example 90)", 90., 60., 750., 10.), p("pair", "Declared pair (0 Coca-Cola / Pepsi, 1 Exxon / Chevron, 2 General Motors / Ford)", 0., 0., 2., 1.)])
}
pub fn is_pair(id: &str) -> bool { id == PAIR }
fn num(p: &Params, k: &str, d: f64) -> f64 { p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d) }
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<crate::connors::Trade>> { None }
pub fn positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> { (id == PAIR).then(|| pair(x, from, to, p)) }

/// OLS of y on x with intercept over the slices: (gamma, mu, residual standard deviation), None for a flat x.
fn ols(y: &[f64], x: &[f64]) -> Option<(f64, f64, f64)> {
    let n = y.len() as f64;
    let (mx, my) = (x.iter().sum::<f64>() / n, y.iter().sum::<f64>() / n);
    let sxx: f64 = x.iter().map(|v| (v - mx).powi(2)).sum();
    if !(sxx > 0.) { return None; }
    let g = x.iter().zip(y).map(|(a, b)| (a - mx) * (b - my)).sum::<f64>() / sxx;
    let mu = my - g * mx;
    let sd = (x.iter().zip(y).map(|(a, b)| (b - g * a - mu).powi(2)).sum::<f64>() / n).sqrt();
    (sd > 0. && sd.is_finite()).then_some((g, mu, sd))
}

fn pair(x: &Ctx, from: usize, to: usize, p: &Params) -> Result<Vec<crate::options::Pos>, String> {
    if x.r.first().map(|r| r.ticker.as_str()) != Some("SPY") {
        return Err("not_testable: the cointegration pairs rule holds two actual stocks and runs only on the SPY calendar (the index ETF is the calendar and the benchmark, the trades are the two stocks)".into());
    }
    let (a, b) = { let (_, _, list) = super::vanvliet::PAIRS[0]; list[(num(p, "pair", 0.).round().clamp(0., (list.len() - 1) as f64)) as usize] };
    let miss = |s: &str| format!("needs_data: the {s} stock prices are not loaded in this engine (pair {a}/{b}); no price is filled in");
    let (pa, pb) = (x.series(&super::vanvliet::pair_key(a)).ok_or_else(|| miss(a))?, x.series(&super::vanvliet::pair_key(b)).ok_or_else(|| miss(b))?);
    let (k, w) = (num(p, "k", 0.75), num(p, "window", 90.).round().max(30.) as usize);
    let j = spread::joint(&[pa, pb, &x.c]);
    let (la, lb): (Vec<f64>, Vec<f64>) = (j.iter().map(|&i| pa[i].ln()).collect(), j.iter().map(|&i| pb[i].ln()).collect());
    let mut out = Vec::new();
    let mut pos: Option<(usize, f64, f64, f64, f64, bool)> = None; // (joint entry, dir, gamma, mu, delta, B is the dependent stock)
    // the regression in one orientation: dependent on independent over the w closes before q, and the spread at q
    let fit = |q: usize, swap: bool| -> Option<(f64, f64, f64, f64)> {
        let (y, z) = if swap { (&lb, &la) } else { (&la, &lb) };
        let (g, mu, sd) = ols(&y[q - w..q], &z[q - w..q])?;
        Some((g, mu, sd, y[q] - g * z[q]))
    };
    let mk = |ke: usize, kx: usize, dir: f64, g: f64, mu: f64, d: f64, swap: bool, why: String, open: bool| {
        let (e, xi) = (j[ke], j[kx]);
        let (a, b, pa, pb) = if swap { (b, a, pb, pa) } else { (a, b, pa, pb) };
        let legs = [Leg { qty: 100. / pa[e], px: pa, base: pa, mult: 1. }, Leg { qty: -100. * g / pb[e], px: pb, base: pb, mult: 1. }];
        let side = if dir > 0. { format!("long {a} {:.2}, short {b} {:.2}", pa[e], pb[e]) } else { format!("short {a} {:.2}, long {b} {:.2}", pa[e], pb[e]) };
        let reason = format!("{side} at the {} close (gamma {g:.3}, mean {mu:.4}, Delta {d:.4}); {why}", x.r[e].date);
        spread::position(&legs, dir, e, xi, reason, open).ok_or_else(|| format!("calculation_unavailable: no positive exposure on {}", x.r[e].date))
    };
    for q in w..j.len() {
        let i = j[q];
        if i > to { break; }
        if i < from && pos.is_none() { continue; }
        if let Some((ke, dir, g, mu, d, swap)) = pos {
            let Some((_, mu1, sd1, sv)) = fit(q, swap) else { continue };
            let d1 = k * sd1;
            let hit = if dir > 0. { sv >= mu1 + d1 } else { sv <= mu1 - d1 };
            if !hit { continue; }
            out.push(mk(ke, q, dir, g, mu, d, swap, format!("unwound at the {} close, the spread {:.4} reached the opposite deviation {:.4}", x.r[i].date, sv, if dir > 0. { mu1 + d1 } else { mu1 - d1 }), false)?);
            pos = None;
            // the opposite deviation is also an entry signal: judged on the same fresh estimates below
        }
        if i < from { continue; }
        let (Some(u), Some(v)) = (fit(q, false), fit(q, true)) else { continue };
        let swap = v.0 > u.0; // the larger coefficient (pdf p.120)
        let (g, mu, sd, sv) = if swap { v } else { u };
        let d = k * sd;
        if sv <= mu - d { pos = Some((q, 1., g, mu, d, swap)); } else if sv >= mu + d { pos = Some((q, -1., g, mu, d, swap)); }
    }
    if let Some((ke, dir, g, mu, d, swap)) = pos {
        let kx = j.partition_point(|&i| i <= to).saturating_sub(1).max(ke);
        out.push(mk(ke, kx, dir, g, mu, d, swap, "still open at the last bar (marked at its close)".into(), true)?);
    }
    Ok(out)
}

pub const POLICY_TEXT: &str = "Vidyamurthy, Pairs Trading, Ch.5, Ch.7 and Ch.8 (pp.94-96, 119-121, 131-136): the cointegration pairs rule on the two-leg spread engine (books::vidpt, lane K5): two actual stocks of a same-sector pair declared by the vault, read from the S&P 500 basket files on the SPY calendar (SPY is the calendar and the benchmark, never a stand-in); the pairs are the vault's choice, not the book's; UNVERIFIED.";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(t: &str, c: &[f64]) -> Vec<Row> {
        c.iter().enumerate().map(|(i, &v)| Row { ticker: t.into(), date: format!("{:04}-{:02}-{:02}", 2001 + i / 336, 1 + (i / 28) % 12, 1 + i % 28), open: v, high: v, low: v, close: v, volume: None }).collect()
    }
    #[test]
    fn a_dip_in_the_spread_buys_a_and_the_opposite_deviation_reverses() {
        let n = 400;
        let pb: Vec<f64> = (0..n).map(|i| 10. * (1. + 0.001 * i as f64)).collect();
        let mut pa: Vec<f64> = pb.iter().enumerate().map(|(i, v)| 2. * v * (1. + 0.01 * ((i * 7) % 5) as f64 / 5.)).collect();
        pa[300] *= 0.8; // the spread drops far below its mean: long A, short B
        pa[330] *= 1.25; // far above: the opposite deviation
        let r = rows("SPY", &vec![100.; n]);
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert(super::super::vanvliet::pair_key("KO"), pa);
        x.extra.insert(super::super::vanvliet::pair_key("PEP"), pb);
        // 3 sigma keeps the small saw-tooth noise inside the band, so only the two shocks trade
        let pos = pair(&x, 0, n - 1, &Params::from([("k".to_string(), 3.)])).unwrap();
        assert!(!pos.is_empty());
        let first = pos.iter().find(|q| q.entry_i == 300).unwrap();
        assert_eq!(first.dir, 1.);
        assert!(first.exit_i == 330 && !first.open);
        let q = rows("QQQ", &vec![100.; n]);
        assert!(pair(&Ctx::new(&q, &q, &[]), 0, n - 1, &Params::new()).err().unwrap().starts_with("not_testable"));
    }
    #[test]
    fn ols_recovers_a_line() {
        let x: Vec<f64> = (0..50).map(|i| i as f64 * 0.1).collect();
        let y: Vec<f64> = x.iter().enumerate().map(|(i, v)| 1.5 * v + 0.3 + if i % 2 == 0 { 0.01 } else { -0.01 }).collect();
        let (g, mu, sd) = ols(&y, &x).unwrap();
        assert!((g - 1.5).abs() < 0.01 && (mu - 0.3).abs() < 0.02 && (sd - 0.01).abs() < 0.003);
    }
}
