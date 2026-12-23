//! Rouah and Vainberg, "Option Pricing Models and Volatility Using Excel-VBA" (Wiley 2007), ch.13 'Straddle Rebalancing' (printed pp.380-383,
//! pdf pp.395-398): each day buy the zero-beta straddle closest to the money, sell it the next day at the market, deduct one day of interest.
//! Book id `rouvai`. Lane K2 (23 Dec 2026, D057237, R4 #541). Independent reference authors/catalog-1214/K2w/rouvai_ref.py.
use crate::books::otvt::ncdf;
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "rouvai";
pub const ID: &str = "rouvai_zb_straddle";
/// Labelled choice (4): yearly risk-free rate used for the delta and the daily interest charge.
const R: f64 = 0.06;
const RETURNS: usize = 500;

const NOTE: &str = "[4 card-specific unstated choices (R4 #339/#541)] (1) expiry and roll: each day the nearest monthly expiry whose last trading day is after today (the book holds one IBM expiry 17 days out for a week); (2) GARCH(1,1) parameters: maximum likelihood over a fixed grid (alpha 0.02 to 0.30, beta 0.50 to 0.98, step 0.02) with the long-run variance set to the sample variance, on the 500 daily log returns up to the day, refitted on the first trading day of each month (past data only; the book's figures are 'for illustration only'); (3) a day with no traded price in either leg is not entered and is counted; an untraded exit waits for the next traded close; (4) risk-free rate 6 percent a year (the book's rate cell is not printed). Declared adaptation (R4 #340): NIFTY 50 monthly options at real NSE closes in place of IBM options. Black-Scholes is used only for the weights, as the book does: one call and delta / (1 - delta) puts, per one unit of the index (engine sizing). The book's one-week IBM example (profit 0.35) cannot be reproduced.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Daily rebalanced zero-beta straddle: buy the near-the-money call and delta-weighted puts, sell them next day", group: "Rouah & Vainberg · Option Pricing Models",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"This entails buying a zero-beta straddle constructed with options closest to the money every day\" (printed p.381); calls theta / C, puts (1 - theta) / P with theta from the Black-Scholes deltas and GARCH volatility for the days left (pp.377-380)",
            "X|\"and then selling it the next day to buy a new zero-beta closest to the money straddle.\" (p.381) \"A daily interest charge is deducted from the straddle\"",
            "F|A long option position: it loses when the index moves less than the premium decays"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("rouvai", "Zero-beta straddle", "daily rebalanced")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> { (id == ID).then(Vec::new) }

/// (alpha, beta, omega, variance of the last bar) from the log returns ending at bar i.
fn garch(c: &[f64], i: usize) -> (f64, f64, f64, f64) {
    let r: Vec<f64> = (i + 1 - RETURNS..=i).map(|k| (c[k] / c[k - 1]).ln()).collect();
    let mean = r.iter().sum::<f64>() / r.len() as f64;
    let v = r.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / r.len() as f64;
    let mut best = (f64::NEG_INFINITY, 0.0, 0.0);
    for a in 1..=15 {
        for b in 25..=49 {
            let (a, b) = (a as f64 / 50.0, b as f64 / 50.0);
            if a + b > 0.999 { continue; }
            let (w, mut h, mut ll) = (v * (1.0 - a - b), v, 0.0);
            for x in &r { ll -= h.ln() + x * x / h; h = w + a * x * x + b * h; }
            if ll > best.0 { best = (ll, a, b); }
        }
    }
    (best.1, best.2, v * (1.0 - best.1 - best.2), v)
}
/// The daily variance of bar i: the recursion run over the same window with the fitted parameters.
fn variance(c: &[f64], i: usize, (a, b, w, v): (f64, f64, f64, f64)) -> f64 {
    (i + 1 - RETURNS..i).fold(v, |h, k| { let x = (c[k] / c[k - 1]).ln(); w + a * x * x + b * h })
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
        if m != month { fit = Some(garch(&x.c, i)); month = m; }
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
        // pdf pp.393-395: S 82.06, K 80, 17 days, volatility 0.1939 -> 3.049672 puts per call (rate not printed)
        let n = puts_per_call(82.06, 80.0, 17.0 / 365.0, 0.1939).unwrap();
        assert!((n - 3.0497).abs() < 0.06, "{n}");
        // YearVol: a variance already at its long run is flat in T
        assert!((year_vol(17.0, 0.1, 0.8, 0.00001, 0.0001) - (252.0f64 * 0.0001).sqrt()).abs() < 1e-12);
    }
}
