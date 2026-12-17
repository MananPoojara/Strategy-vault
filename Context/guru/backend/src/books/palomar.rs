//! Daniel P. Palomar, "Portfolio Optimization: Theory and Application" (book id `palpo`, catalogue row D060441), Sec.15.5 "Pairs trading" (pdf pp.439-441, 444-449, 453-455): the log-price spread of two
//! stocks (KO and PEP) with a rolling least-squares hedge ratio over the prior two years, a z-score over the prior six months, long the spread below -1, short above +1, flat when the z-score
//! returns to 0. Two-leg spread account (spread.rs); the stock closes are the vvqmm_pairs series. Lane K6 (17 Dec 2026), reference authors/conv-1214/K6/palomar_ref.py. HELD (readings listed in the note).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::spread::{self, Leg};

pub const BOOK: &str = "palpo";
const ID: &str = "palpo_pairs_zscore";
pub const IDS: &[&str] = &[ID];
pub fn is_spread(id: &str) -> bool { IDS.contains(&id) }

const NOTE: &str = "[Stated rule, audit row D060441 (rules_found, lead 05:56 order, R4 #474; REV-1217j: the printed daily hedge-ratio rebalance is coded); 4 counted unstated choices (R4 #339/#400)] Printed (Sec.15.5, pdf pp.439-441, 444-449, 453-455): the pair KO and PEP; 'the hedge ratio gamma_t: least-squares regression of log KO on log PEP over the prior 2 years (rolling)', recomputed every day; weights w_t = [1, -gamma_t]/(1+gamma_t); spread z_t = w_t'y_t on log prices; z-score = (z_t - rolling mean)/rolling sd of the spread over the prior six months; long the spread when the z-score is below -1, short when above +1, flatten when the z-score reverts to 0; no stop and no target; 'the position is applied from the next bar'. The card rebalances daily as printed: every day in a position is its own spread position from that day's close to the next close, held in that day's weights (money 100: 100/(1+gamma) in KO and -100 gamma/(1+gamma) in PEP, short when the spread is short), so a campaign is a chain of one-day trades (on KO-PEP 2013-2020 the 1,707 one-day trades are 11 campaigns; the reference checks the campaign dates and every day's hedge ratio). Counted readings: (1) the windows: two years and six months as 504 and 126 trading days, the regression with an intercept, and the z-score's mean and population standard deviation over the 126 daily spread values z_t (each formed with its own day's weights) before today, today excluded; (2) 'reverts to 0' is the z-score crossing from its entry side to the other side (a long spread ends at z >= 0, a short at z <= 0); (3) adjusted closes (the vault's split-adjusted files; the log spread is scale-free); (4) costs: the vault's per-side cost setting (0 by default; the book prints 0, 2, 5 and 10 basis-point variants) charged on every one-day segment, which over-counts the turnover of a daily rebalance when a cost is set. The signal day's close is the fill ('applied from the next bar' read as earning the next bar's return). The book prints cumulative-return charts, not a trade table; no figure is reproduced here.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Pairs trading: rolling least-squares hedge ratio and six-month z-score (KO / PEP)", group: "Palomar · Portfolio Optimization (Sec.15.5)", session: 0, dir: "Long/Short",
        status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, notes: NOTE, claim: None, rules: &[
            "F|Spread = log KO minus gamma x log PEP over (1 + gamma); gamma by a rolling least-squares regression over the prior 2 years; z-score over the prior 6 months (Sec.15.5).",
            "E|Long the spread when the z-score is below -1, short when above +1.",
            "X|Flatten when the z-score reverts to 0; no stop, no target.",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { is_spread(id).then_some(("palpo", "Pairs trading", "z-score")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    is_spread(id).then(|| vec![ParamDef { key: "ng", label: "Hedge-ratio regression window (trading days; two years = 504)", def: 504., min: 60., max: 1000., step: 21. },
        ParamDef { key: "nz", label: "Z-score window (trading days; six months = 126)", def: 126., min: 20., max: 500., step: 21. },
        ParamDef { key: "z", label: "Entry z-score", def: 1., min: 0.5, max: 3., step: 0.25 }])
}
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

fn num(p: &Params, k: &str, d: f64) -> f64 { p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d) }
pub fn positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> { is_spread(id).then(|| pairs(x, from, to, p)) }

fn pairs(x: &Ctx, from: usize, to: usize, p: &Params) -> Result<Vec<crate::options::Pos>, String> {
    if x.r.first().map(|r| r.ticker.as_str()) != Some("SPY") { return Err("not_testable: this pairs rule trades two actual stocks (KO and PEP) and runs only on the SPY calendar; the index is the calendar and the benchmark, never a stand-in for the stocks".into()); }
    let miss = |s: &str| format!("needs_data: the {s} stock prices are not loaded in this engine; no price is filled in");
    let (a, b) = (x.series("PAIR.KO.Close").ok_or_else(|| miss("KO"))?, x.series("PAIR.PEP.Close").ok_or_else(|| miss("PEP"))?);
    let (ng, nz, th) = (num(p, "ng", 504.).round().max(10.) as usize, num(p, "nz", 126.).round().max(5.) as usize, num(p, "z", 1.));
    let j = spread::joint(&[a, b, &x.c]);
    let (ya, yb): (Vec<f64>, Vec<f64>) = (j.iter().map(|&i| a[i].ln()).collect(), j.iter().map(|&i| b[i].ln()).collect());
    // daily hedge ratio gamma_t (regression of log KO on log PEP over the prior ng days, with an intercept) and the spread value z_t = w_t'y_t
    let m = j.len();
    let (mut gam, mut zt) = (vec![f64::NAN; m], vec![f64::NAN; m]);
    for k in ng..m {
        let (xs, ys) = (&yb[k - ng..k], &ya[k - ng..k]);
        let (mx, my) = (xs.iter().sum::<f64>() / ng as f64, ys.iter().sum::<f64>() / ng as f64);
        let sxx: f64 = xs.iter().map(|v| (v - mx).powi(2)).sum();
        if !(sxx > 0.) { continue; }
        let g = xs.iter().zip(ys).map(|(u, v)| (u - mx) * (v - my)).sum::<f64>() / sxx;
        gam[k] = g; zt[k] = ya[k] / (1. + g) - g * yb[k] / (1. + g);
    }
    let mut out = Vec::new();
    let mut cur: Option<(usize, f64)> = None; // (joint index where the position began, dir)
    let seg = |out: &mut Vec<crate::options::Pos>, k0: usize, k1: usize, dir: f64, open: bool| -> Result<(), String> {
        for q in k0..k1 {
            let g = gam[q];
            let legs = [Leg { qty: 100. / (1. + g) / a[j[q]], px: a, base: a, mult: 1. }, Leg { qty: -100. * g / (1. + g) / b[j[q]], px: b, base: b, mult: 1. }];
            let why = format!("daily rebalance, gamma {g:.4}: {} spread from the {} close", if dir > 0. { "long" } else { "short" }, x.r[j[q]].date);
            out.push(spread::position(&legs, dir, j[q], j[q + 1], why, open && q + 1 == k1).ok_or_else(|| format!("calculation_unavailable: no positive gross exposure on {}", x.r[j[q]].date))?);
        }
        Ok(())
    };
    for (k, &i) in j.iter().enumerate() {
        if i > to { break; }
        if i < from || k < ng + nz || !zt[k].is_finite() { continue; }
        let w = &zt[k - nz..k];
        if w.iter().any(|v| !v.is_finite()) { continue; }
        let mu = w.iter().sum::<f64>() / nz as f64;
        let sd = (w.iter().map(|v| (v - mu).powi(2)).sum::<f64>() / nz as f64).sqrt();
        if !(sd > 0.) { continue; }
        let z = (zt[k] - mu) / sd;
        match cur {
            None => { if z < -th { cur = Some((k, 1.)); } else if z > th { cur = Some((k, -1.)); } }
            Some((k0, dir)) => if (dir > 0. && z >= 0.) || (dir < 0. && z <= 0.) { seg(&mut out, k0, k, dir, false)?; cur = None; },
        }
    }
    if let Some((k0, dir)) = cur {
        let k1 = j.partition_point(|&i| i <= to).saturating_sub(1).max(k0);
        seg(&mut out, k0, k1, dir, true)?;
    }
    Ok(out)
}
