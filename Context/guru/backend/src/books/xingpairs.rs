//! Xing et al., "optimal pairs trading with transaction costs", Journal of Risk and Financial Management 2022, 15, 147, reprinted in "Frontiers of Asset Pricing" (catalogue D034063, book id `xingfap`), the BENCHMARK rule
//! (pdf pp.154-156, Tables 3-4): six named pairs, spread = residual of the log-price regression of Q on P over the past three years, unit-root test, open beyond two standard deviations, close on convergence or maturity, one share
//! each. R4 #679(1). Lane K2, 24 Dec 2026. Reference: authors/catalog-1214/K2w/xing_ref.py. Two-leg spread account (crate::spread) on the SPY calendar.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef};
use crate::spread::{self, Leg};

pub const BOOK: &str = "xingfap";
pub const ID: &str = "xingfap_pairs_2sd";
/// (stock Q, stock P) as in the paper's Table 3.
pub const PAIRS: [(&str, &str); 6] = [("AAPL", "PG"), ("KO", "PEP"), ("GOOGL", "MSFT"), ("T", "VZ"), ("BA", "GE"), ("GS", "JPM")];
/// Dickey-Fuller 5 percent critical value, regression with a constant and no lags.
const DF_CRIT: f64 = -2.86;
pub fn is_spread(id: &str) -> bool { id == ID }

pub const NOTE: &str = "[4 card-specific unstated choices (R4 #339), numbered one per item; the paper's comparison rule, not its optimal-control strategy] Book rule (pp.154-156): for each pair, the past three years of prices give the spread (regression of the log price of stock Q on the log price of stock P); a unit-root test decides whether the spread is stationary, and if not nothing is traded; the strategy 'opens a position when the spread exceeds twice the standard deviation of the spread process, and closes the position when either price converges or the maturity is reached', one share of each stock. The six pairs are the paper's own (AAPL/PG, KO/PEP, GOOGL/MSFT, T/VZ, BA/GE, GS/JPM). Four counted choices: (1) the unit-root test is Dickey-Fuller with a constant and no lags at 5 percent (critical value -2.86); (2) the spread is the regression residual and its standard deviation is that of the three estimation years, coefficients and deviation held for the whole test year; (3) 'converges' = the first close at which the spread is back at or across zero; (4) signals fill at the same close. Each calendar year is one test period (the paper's Year column; maturity = the year's last close). Each open pair takes one sixth of the account (the paper trades one share and states no capital; with the whole equity on every open pair the overlapping 2008-09 trades would exhaust the account), so trade returns are per pair and the equity curve is six side-by-side pairs. Prices are the vault's split-adjusted closes, so one 'share' is one adjusted share. The paper tests 2014-2016 only; the run applies the same yearly procedure to every year with three full years of history.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Xing pairs benchmark: six stock pairs, 2 standard deviations in, mean or year end out", group: "Xing · Frontiers of Asset Pricing",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|spread = residual of the regression of log price Q on log price P over the past three years; traded only if a unit-root test calls it stationary (p.156)",
            "E|\"the strategy opens a position when the spread exceeds twice the standard deviation of the spread process\" (p.154), one share of each stock",
            "X|\"and closes the position when either price converges or the maturity is reached\" (p.154); maturity = the last close of the calendar year"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { is_spread(id).then_some(("xingfap", "Xing pairs benchmark", "2 sd in, mean or year end out, 3 years")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    is_spread(id).then(|| vec![ParamDef { key: "sd", label: "Entry, standard deviations (2)", def: 2., min: 0.5, max: 4., step: 0.1 }, ParamDef { key: "years", label: "Estimation years (3)", def: 3., min: 1., max: 6., step: 1. }])
}

/// The twelve stocks' daily closes from the US basket files (exact date, no fill).
pub fn pair_series(cat: &crate::baskets::Catalogue) -> Vec<((String, String), std::collections::BTreeMap<String, f64>)> {
    let mut out = Vec::new();
    for sym in PAIRS.iter().flat_map(|(q, p)| [*q, *p]) {
        let key = format!("basket:us_sp500:{sym}");
        if !cat.contains(&key) { continue; }
        match cat.rows(&key) {
            Ok(rows) => out.push((("SPY".to_string(), super::vanvliet::pair_key(sym)), rows.into_iter().map(|r| (r.date, r.close)).collect())),
            Err(e) => eprintln!("warning: xingfap stock {key} not loaded: {e}"),
        }
    }
    out
}

/// OLS of y on x: (intercept, slope, slope's standard error).
fn ols(y: &[f64], x: &[f64]) -> (f64, f64, f64) {
    let n = y.len() as f64;
    let (mx, my) = (x.iter().sum::<f64>() / n, y.iter().sum::<f64>() / n);
    let sxx = x.iter().map(|a| (a - mx).powi(2)).sum::<f64>();
    let b = x.iter().zip(y).map(|(u, v)| (u - mx) * (v - my)).sum::<f64>() / sxx;
    let a = my - b * mx;
    let sse = x.iter().zip(y).map(|(u, v)| (v - a - b * u).powi(2)).sum::<f64>();
    (a, b, (sse / (n - 2.) / sxx).sqrt())
}
/// Dickey-Fuller t statistic: d(s) on a constant and s[t-1].
fn df_t(s: &[f64]) -> f64 {
    let d: Vec<f64> = s.windows(2).map(|w| w[1] - w[0]).collect();
    let (_, b, se) = ols(&d, &s[..s.len() - 1]);
    b / se
}

/// The spread rule returns no single-instrument trades; it runs on `account`.
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<crate::connors::Trade>> { None }
pub fn positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> {
    is_spread(id).then(|| all(x, from, to, p))
}
fn all(x: &Ctx, from: usize, to: usize, p: &Params) -> Result<Vec<crate::options::Pos>, String> {
    if x.r.first().map(|r| r.ticker.as_str()) != Some("SPY") {
        return Err("not_testable: the pairs rule holds actual stocks and runs only on the SPY calendar; the index is the calendar and the benchmark, never a stand-in for the stocks".into());
    }
    let get = |s: &str| x.series(&super::vanvliet::pair_key(s)).ok_or_else(|| format!("needs_data: the {s} stock prices are not loaded in this engine; no price is filled in"));
    let g = |k: &str, d: f64| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d);
    let (mult, years) = (g("sd", 2.), g("years", 3.).round().clamp(1., 6.) as i32);
    let year = |i: usize| x.r[i].date[..4].parse::<i32>().unwrap_or(0);
    let mut out = Vec::new();
    for (qs, ps) in PAIRS {
        let (q, pp) = (get(qs)?, get(ps)?);
        let j: Vec<usize> = spread::joint(&[q, pp, &x.c]).into_iter().filter(|&i| i <= to).collect();
        let mut a = 0;
        while a < j.len() {
            let y = year(j[a]);
            let b = a + j[a..].iter().take_while(|&&i| year(i) == y).count();
            let est: Vec<usize> = j[..a].iter().copied().filter(|&i| year(i) >= y - years).collect();
            let test = &j[a..b];
            // the year is complete when a later bar exists anywhere in the run
            let done = test.last().map_or(false, |&l| (l + 1..x.r.len()).any(|i| year(i) > y));
            a = b;
            // full estimation years only (a stock that starts inside them is left out)
            if est.len() < 247 * years as usize { continue; }
            let (ly, lx): (Vec<f64>, Vec<f64>) = est.iter().map(|&i| (q[i].ln(), pp[i].ln())).unzip();
            let (ic, sl, _) = ols(&ly, &lx);
            let res: Vec<f64> = ly.iter().zip(&lx).map(|(u, v)| u - ic - sl * v).collect();
            let sd = (res.iter().map(|v| v * v).sum::<f64>() / (res.len() - 1) as f64).sqrt();
            if !(sd > 0. && df_t(&res) < DF_CRIT) { continue; }
            let mut open: Option<(usize, f64)> = None; // (entry bar, +1 = long Q / short P)
            for (k, &t) in test.iter().enumerate() {
                if t < from { continue; }
                let s = q[t].ln() - ic - sl * pp[t].ln();
                let last = k + 1 == test.len();
                let close = |e: usize, d: f64, why: &str, still: bool| {
                    let legs = [Leg { qty: 1., px: q, base: q, mult: 1. }, Leg { qty: -1., px: pp, base: pp, mult: 1. }];
                    let side = if d > 0. { format!("long 1 {qs}, short 1 {ps}") } else { format!("short 1 {qs}, long 1 {ps}") };
                    spread::position(&legs, d, e, t, format!("{side} at the {} close; {why}", x.r[e].date), still).ok_or_else(|| format!("calculation_unavailable: no positive exposure on {}", x.r[e].date))
                };
                match open {
                    Some((e, d)) if s * d >= 0. => { out.push(close(e, d, "closed: spread back at its mean", false)?); open = None; }
                    Some((e, d)) if last => out.push(close(e, d, if done { "closed at the year's last close (maturity)" } else { "still open at the last bar (marked at its close)" }, !done)?),
                    None if !(last && done) && s.abs() > mult * sd => open = Some((t, -s.signum())),
                    _ => {}
                }
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unit_root_statistic_separates_reverting_from_drifting() {
        let back: Vec<f64> = (0..200).map(|i| if i % 2 == 0 { 1. } else { -1. } + (i % 7) as f64 * 0.01).collect();
        let drift: Vec<f64> = (0..200).map(|i| i as f64 + (i % 3) as f64 * 0.1).collect();
        assert!(df_t(&back) < DF_CRIT);
        assert!(df_t(&drift) > DF_CRIT);
    }
}
