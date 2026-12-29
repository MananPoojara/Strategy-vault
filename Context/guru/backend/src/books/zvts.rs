//! Zerodha Varsity, "Module 10: Trading Systems" (146 pp.; the pair trading chapters, pdf pp.96-114) (catalogue row D000735). Book id `zvts`.
//! LIVE (R4 #489a, K3 17 Dec 2026): the regression and residual pair rule on the held Nifty 50 bank stocks, two-leg spread account (crate::spread), the stocks read from the vault's nifty50 basket files.
use crate::connors::{claim, Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::spread::{self, Leg};

pub const BOOK: &str = "zvts";
pub const ID: &str = "zvts_pairs_zscore";
/// The held Nifty 50 bank stocks that stand for the book's banking list (its own list also has PNB, Federal, RBL, Yes Bank, South Indian Bank, which the vault does not hold).
pub const SYMS: &[&str] = &["HDFCBANK", "ICICIBANK", "KOTAKBANK", "AXISBANK", "SBIN"];
const NOTE: &str = "[Survivorship: the 5 stocks are today's Nifty 50 members, long-lived banks and large caps, so a result on them is flattered by hindsight selection; no claim of out-of-sample performance.] [Declared substitution (R4 #340) + 4 counted unstated readings (#339/#489a)] Printed (Module 10, pair trading chapters; pdf pp.96-114): regress one stock (Y) on another (X) over the last 200 trading days of closing prices, every day (\"the look back period ... is 200 trading days\"); the stock with the lower error ratio (standard error of the intercept / standard error of the regression) is Y; keep the pair only if the ADF p-value of the residual is 0.05 or lower; the daily trigger is today's residual divided by the regression's standard error; long the pair (buy Y, sell X, beta-neutral: one Y against beta X) when the trigger reaches -2.5 and short when it reaches +2.5 (\"2 SD ... I generally prefer 2.5 SD\"), stop at -3 or +3, target at -1 or +1. The book prints a data sheet of pairs and one live Tata Motors / Tata Motors DVR example, no trade list. Substitution: the vault holds the Nifty 50 bank stocks HDFC Bank, ICICI Bank, Kotak, Axis and SBI but not the book's PNB, Federal, RBL, Yes Bank or South Indian Bank, so every pair of the five (10 pairs) is scanned, each pair's positions independent, equal money per position on the account. Counted readings: (1) the pair universe above; (2) the ADF form: the statsmodels default family, a constant and one lagged difference (lag 1, no automatic lag choice), the tau statistic taken to the MacKinnon p-value approximation (constant case); (3) fill: the signal is read on the close and the trade is filled at that close (the author traded the next morning at a worse rate); (4) an open pair is followed with the daily refit in its entry orientation whatever the ADF p-value has become, and leaves only at the target or the stop (the book says nothing about a pair whose p-value rises). Conventions: the regression uses the pair's last 200 common closing prices; the hedge (units of X per unit of Y) is the slope at entry and stays fixed; stop and target are tested on the closing trigger; a position still open on the last bar is marked at its close. NSE bank stocks only (the NIFTY 50 calendar). No costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Varsity pair trading: regress two stocks, trade the residual z-score at plus or minus 2.5, stop at 3, target at 1", group: "Pair trading", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|Regress Y on X over the last 200 days of closes (Y = the lower error ratio); keep the pair if the residual ADF p-value is 0.05 or lower",
            "E|Daily residual over the regression's standard error: long the pair (buy Y, sell X) at -2.5, short at +2.5",
            "X|Stop at -3 or +3, target at -1 or +1",
        ],
        notes: NOTE, claim: claim("data sheet and one live example, no trade list", "n/a", "no trade list", "days", "NSE stocks") }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("zvts", "Varsity pair trading", "residual z-score 2.5")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("n", "Look-back days (printed 200)", 200., 60., 400., 20.), p("entry", "Entry trigger (printed 2.5)", 2.5, 1.5, 3., 0.5), p("stop", "Stop trigger (printed 3)", 3., 2.5, 4., 0.5), p("target", "Target trigger (printed 1)", 1., 0., 2., 0.5), p("adf", "ADF p-value limit (printed 0.05)", 0.05, 0.01, 0.1, 0.01)])
}
pub fn is_pair(id: &str) -> bool { id == ID }
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

fn num(p: &Params, k: &str, d: f64) -> f64 { p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d) }
/// Standard normal CDF (Abramowitz-Stegun 26.2.17, |error| < 7.5e-8).
pub(crate) fn ncdf(x: f64) -> f64 {
    let t = 1.0 / (1.0 + 0.231_641_9 * x.abs());
    let poly = t * (0.319_381_530 + t * (-0.356_563_782 + t * (1.781_477_937 + t * (-1.821_255_978 + t * 1.330_274_429))));
    let tail = (-0.5 * x * x).exp() / (2.0 * std::f64::consts::PI).sqrt() * poly;
    if x >= 0.0 { 1.0 - tail } else { tail }
}
/// OLS of y on x with an intercept over equal-length slices: (intercept, slope, standard error of the regression, standard error of the intercept).
pub fn ols(y: &[f64], x: &[f64]) -> Option<(f64, f64, f64, f64)> {
    let n = y.len() as f64;
    let (mx, my) = (x.iter().sum::<f64>() / n, y.iter().sum::<f64>() / n);
    let sxx: f64 = x.iter().map(|v| (v - mx).powi(2)).sum();
    if !(sxx > 0.) { return None; }
    let b = x.iter().zip(y).map(|(a, c)| (a - mx) * (c - my)).sum::<f64>() / sxx;
    let a = my - b * mx;
    let sse: f64 = x.iter().zip(y).map(|(xx, yy)| (yy - a - b * xx).powi(2)).sum();
    let se = (sse / (n - 2.)).sqrt();
    Some((a, b, se, se * (1. / n + mx * mx / sxx).sqrt()))
}
/// ADF p-value of a series: constant, one lagged difference, tau = the t statistic of the lagged level, MacKinnon approximation for the constant case.
pub fn adf_p(e: &[f64]) -> Option<f64> {
    let n = e.len();
    if n < 20 { return None; }
    // rows t = 2..n: dep = e[t]-e[t-1]; regressors 1, e[t-1], e[t-1]-e[t-2]
    let m = n - 2;
    let (mut xtx, mut xty) = ([[0.0f64; 3]; 3], [0.0f64; 3]);
    let rows: Vec<([f64; 3], f64)> = (2..n).map(|t| ([1.0, e[t - 1], e[t - 1] - e[t - 2]], e[t] - e[t - 1])).collect();
    for (r, d) in &rows { for i in 0..3 { xty[i] += r[i] * d; for j in 0..3 { xtx[i][j] += r[i] * r[j]; } } }
    // invert xtx (3x3, Gauss-Jordan)
    let mut a = [[0.0f64; 6]; 3];
    for i in 0..3 { for j in 0..3 { a[i][j] = xtx[i][j]; } a[i][3 + i] = 1.0; }
    for c in 0..3 {
        let p = (c..3).max_by(|&i, &j| a[i][c].abs().partial_cmp(&a[j][c].abs()).unwrap())?;
        if a[p][c].abs() < 1e-14 { return None; }
        a.swap(c, p);
        let d = a[c][c];
        for j in 0..6 { a[c][j] /= d; }
        for i in 0..3 { if i != c { let f = a[i][c]; for j in 0..6 { a[i][j] -= f * a[c][j]; } } }
    }
    let inv = |i: usize, j: usize| a[i][3 + j];
    let beta: Vec<f64> = (0..3).map(|i| (0..3).map(|j| inv(i, j) * xty[j]).sum()).collect();
    let sse: f64 = rows.iter().map(|(r, d)| (d - beta[0] - beta[1] * r[1] - beta[2] * r[2]).powi(2)).sum();
    let s2 = sse / (m as f64 - 3.);
    let se = (s2 * inv(1, 1)).sqrt();
    if !(se > 0.) || !se.is_finite() { return None; }
    let tau = beta[1] / se;
    let (tmax, tmin, tstar) = (2.74, -18.83, -1.61);
    if tau > tmax { return Some(1.0); }
    if tau < tmin { return Some(0.0); }
    let z = if tau <= tstar { 2.1659 + 1.4412 * tau + 0.038269 * tau * tau } else { 1.7339 + 0.93202 * tau - 0.12745 * tau * tau - 0.010368 * tau * tau * tau };
    Some(ncdf(z))
}
/// Fit of one orientation on the window: (intercept, slope, se, error ratio, residuals).
fn fit(y: &[f64], x: &[f64]) -> Option<(f64, f64, f64, f64, Vec<f64>)> {
    let (a, b, se, sei) = ols(y, x)?;
    if !(se > 0.) { return None; }
    Some((a, b, se, sei / se, x.iter().zip(y).map(|(xx, yy)| yy - a - b * xx).collect()))
}

/// Spread positions (None = not this rule; Err = not on this context or data missing).
pub fn positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> { (id == ID).then(|| pairs(x, from, to, p)) }

fn pairs(x: &Ctx, from: usize, to: usize, p: &Params) -> Result<Vec<crate::options::Pos>, String> {
    if x.r.first().map(|r| r.ticker.as_str()) != Some("NIFTY 50") {
        return Err("not_testable: the Varsity pair rule trades actual NSE bank stocks and runs only on the NIFTY 50 calendar (the index is the calendar and the benchmark, the trades are the stocks)".into());
    }
    let (n, ent, stp, tgt, lim) = (num(p, "n", 200.).round().max(30.) as usize, num(p, "entry", 2.5), num(p, "stop", 3.), num(p, "target", 1.), num(p, "adf", 0.05));
    let mut ser: Vec<(&str, &[f64])> = Vec::new();
    for s in SYMS { match x.series(&super::vanvliet::pair_key(s)) { Some(v) => ser.push((s, v)), None => return Err(format!("needs_data: the {s} stock prices are not loaded in this engine; no price is filled in")) } }
    let mut out = Vec::new();
    for a in 0..ser.len() { for b in a + 1..ser.len() {
        let (na, pa) = ser[a]; let (nb, pb) = ser[b];
        let j = spread::joint(&[pa, pb, &x.c]);
        // (y is a: true), entry bar, direction, hedge slope
        let mut pos: Option<(bool, usize, f64, f64, f64)> = None;
        let mk = |ya: bool, e: usize, xi: usize, dir: f64, beta: f64, why: String, open: bool| {
            let (py, px) = if ya { (pa, pb) } else { (pb, pa) };
            let legs = [Leg { qty: 1., px: py, base: py, mult: 1. }, Leg { qty: -beta, px, base: px, mult: 1. }];
            let (ny, nx) = if ya { (na, nb) } else { (nb, na) };
            let side = if dir > 0. { format!("long the pair: buy {ny}, sell {beta:.3} {nx}") } else { format!("short the pair: sell {ny}, buy {beta:.3} {nx}") };
            spread::position(&legs, dir, e, xi, format!("{side} at the {} close; {why}", x.r[e].date), open).ok_or_else(|| format!("calculation_unavailable: no positive exposure on {}", x.r[e].date))
        };
        let mut q = n - 1;
        while q < j.len() {
            let i = j[q];
            if i > to { break; }
            let w = &j[q + 1 - n..=q];
            let (wa, wb): (Vec<f64>, Vec<f64>) = (w.iter().map(|&k| pa[k]).collect(), w.iter().map(|&k| pb[k]).collect());
            let (fa, fb) = (fit(&wa, &wb), fit(&wb, &wa));
            let (Some(fa), Some(fb)) = (fa, fb) else { q += 1; continue };
            let pick = |ya: bool| if ya { &fa } else { &fb };
            if let Some((ya, e, dir, beta, _)) = pos {
                let f = pick(ya);
                let z = f.4[n - 1] / f.2;
                let hit = if dir > 0. { if z >= -tgt { Some("target") } else if z <= -stp { Some("stop") } else { None } } else if z <= tgt { Some("target") } else if z >= stp { Some("stop") } else { None };
                if let Some(h) = hit {
                    out.push(mk(ya, e, i, dir, beta, format!("closed at the {} close, trigger {z:.2}: {h}", x.r[i].date), false)?);
                    pos = None;
                }
            } else if i >= from {
                let ya = fa.3 <= fb.3; // the lower error ratio is Y
                let f = pick(ya);
                let z = f.4[n - 1] / f.2;
                if (z <= -ent || z >= ent) && adf_p(&f.4).map_or(false, |pv| pv <= lim) {
                    pos = Some((ya, i, if z < 0. { 1. } else { -1. }, f.1, z));
                }
            }
            q += 1;
        }
        if let Some((ya, e, dir, beta, _)) = pos {
            let xi = j[..j.partition_point(|&i| i <= to)].last().copied().unwrap_or(e);
            out.push(mk(ya, e, xi, dir, beta, "still open at the last bar (marked at its close)".into(), true)?);
        }
    } }
    out.sort_by_key(|q| q.entry_i);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ols_and_adf_basics() {
        let x: Vec<f64> = (0..50).map(|i| 100. + i as f64 + ((i * 7) % 5) as f64).collect();
        let y: Vec<f64> = x.iter().enumerate().map(|(i, v)| 3. + 0.5 * v + ((i * 3) % 4) as f64 * 0.1).collect();
        let (a, b, se, sei) = ols(&y, &x).unwrap();
        assert!((b - 0.5).abs() < 0.01 && (a - 3.).abs() < 1.5 && se > 0. && sei > 0.);
        // a stationary alternating series gives a tiny p; a random walk does not
        let st: Vec<f64> = (0..100).map(|i| if i % 2 == 0 { 1.0 } else { -1.0 } + ((i * 13) % 7) as f64 * 0.01).collect();
        assert!(adf_p(&st).unwrap() < 0.01);
        let (mut w, mut r) = (vec![0.0f64], 12345u64); for i in 1..100 { r = r.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); let s = ((r >> 33) as f64 / (1u64 << 31) as f64) - 0.5; let l = w[i - 1]; w.push(l + s); }
        assert!(adf_p(&w).unwrap() > 0.05);
    }
    #[test]
    fn wrong_context_is_refused() {
        let r = super::super::sctraub::tests::bars(300);
        let x = Ctx::new(&r, &r, &[]);
        assert!(pairs(&x, 0, 299, &Params::new()).is_err());
    }
    #[test]
    fn catalogue_is_live_and_owned() {
        for s in &super::catalogue() {
            assert!(s.id.starts_with("zvts_") && s.book == super::BOOK && matches!(s.status, crate::connors::Status::Live));
            assert!(super::family_of(s.id).is_some() && super::params(s.id).is_some());
        }
    }
}
