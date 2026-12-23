//! Rouah and Vainberg, "Option Pricing Models and Volatility Using Excel-VBA" (Wiley 2007), ch.13 'Straddle Rebalancing' (printed pp.380-383,
//! pdf pp.395-398): each day buy the zero-beta straddle closest to the money, sell it the next day at the market, deduct one day of interest.
//! Book id `rouvai`. Lane K2 (23 Dec 2026, D057237, R4 #541). Independent reference authors/catalog-1214/K2w/rouvai_ref.py.
use crate::books::otvt::ncdf;
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "rouvai";
pub const ID: &str = "rouvai_zb_straddle";
/// Yearly risk-free rate for the delta and the interest charge: 5% reproduces the book's printed weights (pdf pp.393-395).
const R: f64 = 0.05;
const RETURNS: usize = 500;

const NOTE: &str = "[4 card-specific unstated choices (R4 #339/#541/#550)] (1) expiry and roll: each day the nearest monthly expiry whose last trading day is after today (the book holds one IBM expiry 17 days out for a week); (2) sample length: the 500 daily log returns up to the day; (3) refit: GARCH(1,1) is re-estimated on the first trading day of each calendar month (past data only; the book pastes one set 'for illustration only'); (4) a missing quote: a day with no traded price in either leg is not entered and is counted; an unsold leg waits for its next traded close, is settled at intrinsic value if none comes by the contract's last trading day, and is shown as still open at the end of the data. Followed from the book: estimation by its Nelder-Mead on omega, alpha and beta, start values 0.000002 / 0.10 / 0.85, seed = sample variance (ch.1, pdf pp.183-186; the shrink step follows the printed rule, not the listed code, and never fires on this data; 9 of the 305 monthly fits give alpha + beta of 1 or more and the book's volatility formula is applied to them as printed); risk-free rate 5 percent, the rate its printed weights imply (3.049672 puts per call). Conventions: a tie between two strikes takes the lower; interest is calendar days / 365 on the whole straddle cost until the last leg is sold; the last bar is not entered. Declared adaptation (R4 #340): NIFTY 50 monthly options at real NSE closes in place of IBM options. Black-Scholes is used only for the weights: one call and delta / (1 - delta) puts, the same ratio as the book's theta / C calls and (1 - theta) / P puts on another money scale. Trade returns are percent of the index close at entry (engine sizing), NOT percent of the straddle cost, so they are not comparable with the book's 35.40 percent. The one-week IBM example (profit 0.35) cannot be reproduced.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Daily rebalanced zero-beta straddle: buy the near-the-money call and delta-weighted puts, sell them next day", group: "Rouah & Vainberg · Option Pricing Models",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"This entails buying a zero-beta straddle constructed with options closest to the money every day\" (printed p.381); calls theta / C, puts (1 - theta) / P with theta from the Black-Scholes deltas and GARCH volatility for the days left (pp.377-380)",
            "X|\"and then selling it the next day to buy a new zero-beta closest to the money straddle.\" (p.381) \"A daily interest charge is deducted from the straddle\"",
            "F|A long option position (long volatility)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("rouvai", "Zero-beta straddle", "daily rebalanced")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> { (id == ID).then(Vec::new) }

/// Sample variance of the returns (eq. 6.1, the sheet's VAR).
fn sample_var(r: &[f64]) -> f64 {
    let mean = r.iter().sum::<f64>() / r.len() as f64;
    r.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / (r.len() - 1) as f64
}
fn returns(c: &[f64], i: usize) -> Vec<f64> { (i + 1 - RETURNS..=i).map(|k| (c[k] / c[k - 1]).ln()).collect() }
/// GARCHMLE (pdf p.185): minus the likelihood (6.9), 9999 for a negative parameter, seeded with the sample variance.
fn neg_loglik(r: &[f64], v: f64, [w, a, b]: [f64; 3]) -> f64 {
    if w < 0.0 || a < 0.0 || b < 0.0 { return 9999.0; }
    let (mut h, mut s) = (v, -v.ln() - r[0] * r[0] / v);
    for t in 1..r.len() { h = w + a * r[t - 1] * r[t - 1] + b * h; s = s - h.ln() - r[t] * r[t] / h; }
    -s
}
/// The book's Nelder-Mead (ch.1, pp.37-41): reflect 1, expand 2, contract and shrink 1/2, tolerance 1e-10, 1000 iterations.
/// The shrink follows the printed rule 5 (the listed VBA writes x1(1) for x1(i)).
fn nelder_mead(f: impl Fn([f64; 3]) -> f64, start: [f64; 3]) -> [f64; 3] {
    let at = |p: [f64; 3]| (f(p), p);
    let mix = |m: [f64; 3], k: f64, p: [f64; 3]| [0, 1, 2].map(|i| m[i] + k * (p[i] - m[i]));
    let mut s: [(f64, [f64; 3]); 4] = std::array::from_fn(|j| { let mut p = start; if j > 0 { p[j - 1] *= 1.05; } at(p) });
    for _ in 0..1000 {
        s.sort_by(|a, b| a.0.total_cmp(&b.0));
        if (s[0].0 - s[3].0).abs() < 1e-10 { break; }
        let (best, fnx, (fw, xw)) = (s[0], s[2].0, s[3]);
        let mid = [0, 1, 2].map(|i| (s[0].1[i] + s[1].1[i] + s[2].1[i]) / 3.0);
        let r = at([0, 1, 2].map(|i| mid[i] + (mid[i] - xw[i])));
        let new = if r.0 >= best.0 && r.0 < fnx { Some(r) }
            else if r.0 < best.0 { let e = at(mix(mid, 2.0, r.1)); Some(if e.0 < r.0 { e } else { r }) }
            else if r.0 < fw { let c = at(mix(mid, 0.5, r.1)); (c.0 <= r.0).then_some(c) }
            else { let c = at([0, 1, 2].map(|i| mid[i] - 0.5 * (mid[i] - xw[i]))); (c.0 < fw).then_some(c) };
        match new {
            Some(p) => s[3] = p,
            None => for k in 1..4 { s[k] = at(mix(best.1, 0.5, s[k].1)); },
        }
    }
    s.sort_by(|a, b| a.0.total_cmp(&b.0));
    s[0].1
}
/// (alpha, beta, omega) by maximum likelihood on the 500 log returns ending at bar i, from the book's start values.
fn garch(c: &[f64], i: usize) -> (f64, f64, f64) {
    let r = returns(c, i);
    let v = sample_var(&r);
    let [w, a, b] = nelder_mead(|p| neg_loglik(&r, v, p), [0.000002, 0.10, 0.85]);
    (a, b, w)
}
/// The daily variance of bar i: the recursion over the 500 returns ending at i, seeded with their sample variance.
fn variance(c: &[f64], i: usize, (a, b, w): (f64, f64, f64)) -> f64 {
    let r = returns(c, i);
    r[..RETURNS - 1].iter().fold(sample_var(&r), |h, x| w + a * x * x + b * h)
}
/// The book's YearVol(T, alpha, beta, omega, V0): annualised volatility over T days.
fn year_vol(t: f64, a: f64, b: f64, w: f64, v0: f64) -> f64 {
    let long = w / (1.0 - a - b);
    let k = -(a + b).ln();
    (252.0 * (long + (1.0 - (-k * t).exp()) / (k * t) * (v0 - long))).sqrt()
}
/// Puts bought per call so the straddle has no delta: call delta / (1 - call delta).
fn puts_per_call(s: f64, k: f64, t: f64, sigma: f64) -> Option<f64> {
    let d = ncdf(((s / k).ln() + (R + sigma * sigma / 2.0) * t) / (sigma * t.sqrt()));
    (d > 0.0 && d < 1.0).then(|| d / (1.0 - d))
}

pub fn option_positions(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> {
    use crate::options::{self as opt, Contract};
    if id != ID { return None; }
    let Some(chain) = x.options else { return Some(Err(crate::books::oiss::NO_CHAIN.into())) };
    let mut w = opt::Window::new(chain, x, 64);
    let mut out = Vec::new();
    let (mut fit, mut month, mut skipped) = (None, String::new(), 0usize);
    let start = chain.first().to_string();
    for i in from.max(RETURNS)..to {
        if x.r[i].date < start { continue; }
        let m = x.r[i].date[..7].to_string();
        if m != month {
            // refit on the first trading day of the calendar month, whatever day the run starts on
            let m0 = x.r[..i].iter().rposition(|r| r.date[..7] != m).map_or(0, |k| k + 1);
            fit = (m0 >= RETURNS).then(|| garch(&x.c, m0));
            month = m;
        }
        let Some(f) = fit else { continue };
        let today = opt::ymd(&x.r[i].date);
        let day = w.at(i).to_vec();
        let Some(e) = opt::expiries(&day).into_iter().find(|&e| opt::ltd(x, e) > today) else { skipped += 1; continue };
        let puts = opt::strikes(&day, e, true);
        let both: Vec<f64> = opt::strikes(&day, e, false).into_iter().filter(|k| puts.contains(k)).collect();
        let Some(k) = opt::nearest(&both, x.c[i]) else { skipped += 1; continue };
        let legs = [Contract { expiry: e, put: false, strike: k }, Contract { expiry: e, put: true, strike: k }];
        let px: Vec<f64> = legs.iter().filter_map(|&l| opt::find(&day, l).and_then(|q| q.fill_close())).collect();
        if px.len() < 2 { skipped += 1; continue; }
        let days = (opt::day_no(e) - opt::day_no(today)) as f64;
        let sigma = year_vol(days, f.0, f.1, f.2, variance(&x.c, i, f));
        let Some(n) = puts_per_call(x.c[i], k, days / 365.0, sigma) else { skipped += 1; continue };
        let qty = [1.0, n];
        // hold to the next bar; an untraded leg waits for its next traded close
        let res: Vec<_> = legs.iter().zip(&px).zip(qty).map(|((&l, &p0), q)| opt::follow(&mut w, x, l, q, i, p0, to, &mut |_| Some((opt::Exit::Close, "sold the next day".into())))).collect();
        let j = res.iter().map(|r| r.0).max().unwrap_or(i);
        let cost = px[0] + n * px[1];
        let open = res.iter().any(|r| r.3);
        let pnl: Vec<f64> = (i..=j).map(|b| res.iter().map(|r| r.1[(b - i).min(r.1.len() - 1)]).sum::<f64>() - cost * R * (opt::day_no(opt::ymd(&x.r[b].date)) - opt::day_no(today)) as f64 / 365.0).collect();
        out.push(opt::Pos { dir: 1.0, s0: x.c[i], entry_i: i, exit_i: j, pnl, open,
            reason: format!("{} · bought 1 {k} call and {n:.3} puts exp {e} for {cost:.2} (volatility {:.1}%) · {}{}", res[0].2, sigma * 100.0, res[0].4.text(),
                if skipped > 0 { format!(" · {skipped} days before this not entered (no traded quote)") } else { String::new() }) });
        skipped = 0;
    }
    Some(Ok(out))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    option_positions(id, x, from, to, p).map(|r| crate::options::account(r.unwrap_or_default(), from, to, 0.0).trades)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn weights_match_the_books_ibm_example() {
        // pdf pp.393-395: S 82.06, K 80, 17 days, volatility 0.1939 -> 3.049672 puts per call
        let n = puts_per_call(82.06, 80.0, 17.0 / 365.0, 0.1939).unwrap();
        assert!((n - 3.049672).abs() < 0.002, "{n}");
        // and the printed GARCH parameters give that volatility
        let v = year_vol(17.0, 0.350389, 0.481114, 0.000031, 0.0000732);
        assert!((v - 0.1939).abs() < 0.002, "{v}");
        // the estimator finds the minimum of a plain bowl
        let p = nelder_mead(|p| (p[0] - 1.0).powi(2) + (p[1] - 2.0).powi(2) + (p[2] - 3.0).powi(2), [0.5, 0.5, 0.5]);
        assert!((p[0] - 1.0).abs() + (p[1] - 2.0).abs() + (p[2] - 3.0).abs() < 1e-3, "{p:?}");
    }
}
