//! Daniel P. Palomar, "Portfolio Optimization: Theory and Application" (book id `palpo`, catalogue row D060441), Sec.15.5 "Pairs trading" (pdf pp.439-441, 444-449, 453-455): the log-price spread of two
//! stocks (KO and PEP) with a rolling least-squares hedge ratio over the prior two years, a z-score over the prior six months, long the spread below -1, short above +1, flat when the z-score
//! returns to 0. Two-leg spread account (spread.rs); the stock closes are the vvqmm_pairs series. Lane K6 (17 Dec 2026), reference authors/conv-1214/K6/palomar_ref.py. HELD (readings listed in the note).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::spread::{self, Leg};

pub const BOOK: &str = "palpo";
const ID: &str = "palpo_pairs_zscore";
pub const IDS: &[&str] = &[ID];
pub fn is_spread(id: &str) -> bool { IDS.contains(&id) }

const NOTE: &str = "[HELD, R4 #339/#484; no result published] Printed (Sec.15.5, pdf pp.439-441, 444-449, 453-455): the pair KO and PEP; 'the hedge ratio gamma_t: least-squares regression of log KO on log PEP over the prior 2 years (rolling)'; weights w = [1, -gamma]/(1+gamma); spread z_t = w'y_t on log prices; z-score = (z_t - rolling mean)/rolling sd over the prior six months; long the spread when the z-score is below -1, short when above +1, flatten when the z-score reverts to 0; no stop and no target; the position applies from the next bar. Readings, counted one per unstated choice, more than the four allowed: (1) two years and six months as 504 and 126 trading days; (2) the regression has an intercept (the book's gamma is the slope); (3) the six-month mean and deviation (population) are taken over the spread formed with today's weights, the prior 126 days, today excluded; (4) 'reverts to 0' is the z-score crossing from its entry side to the other side (long exits at z >= 0, short at z <= 0); (5) the hedge ratio is frozen at entry for the position's life (the book rebalances daily, the spread account holds fixed quantities); (6) the signal day's close is the fill ('applied from the next bar' read as earning the next bar's return); (7) adjusted closes and the vault's cost setting (the book reports 0, 2, 5 and 10 basis-point variants).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Pairs trading: rolling least-squares hedge ratio and six-month z-score (KO / PEP)", group: "Palomar · Portfolio Optimization (Sec.15.5)", session: 0, dir: "Long/Short",
        status: Status::NotTestable("Withheld: seven unstated choices (more than the four allowed, R4 #339/#484): the window lengths in days, the regression intercept, the z-score window's weights, what 'reverts to 0' tests, the hedge ratio held fixed at entry, the fill bar, and the price adjustment and cost level. Coded with its independent reference and listed as labelled readings, no result is published"),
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
    let mut out = Vec::new();
    let mut cur: Option<(usize, f64, f64)> = None; // (joint index of entry, dir, gamma)
    let mk = |k0: usize, xi: usize, dir: f64, g: f64, why: String, open: bool| {
        let (qa, qb) = (100. / (1. + g) / a[j[k0]], -100. * g / (1. + g) / b[j[k0]]); // money 100 gross-scaled: long the spread = long KO, short gamma of PEP
        let legs = [Leg { qty: qa, px: a, base: a, mult: 1. }, Leg { qty: qb, px: b, base: b, mult: 1. }];
        spread::position(&legs, dir, j[k0], xi, why, open).ok_or_else(|| format!("calculation_unavailable: no positive gross exposure on {}", x.r[j[k0]].date))
    };
    for (k, &i) in j.iter().enumerate() {
        if i > to { break; }
        if i < from || k < ng.max(nz) { continue; }
        let (xs, ys) = (&yb[k - ng..k], &ya[k - ng..k]);
        let (mx, my) = (xs.iter().sum::<f64>() / ng as f64, ys.iter().sum::<f64>() / ng as f64);
        let sxx: f64 = xs.iter().map(|v| (v - mx).powi(2)).sum();
        if !(sxx > 0.) { continue; }
        let g = xs.iter().zip(ys).map(|(u, v)| (u - mx) * (v - my)).sum::<f64>() / sxx;
        let (w1, w2) = (1. / (1. + g), -g / (1. + g));
        let sv: Vec<f64> = (k - nz..k).map(|m| w1 * ya[m] + w2 * yb[m]).collect();
        let mu = sv.iter().sum::<f64>() / nz as f64;
        let sd = (sv.iter().map(|v| (v - mu).powi(2)).sum::<f64>() / nz as f64).sqrt();
        if !(sd > 0.) { continue; }
        let z = (w1 * ya[k] + w2 * yb[k] - mu) / sd;
        match cur {
            None => { if z < -th { cur = Some((k, 1., g)); } else if z > th { cur = Some((k, -1., g)); } }
            Some((k0, dir, g0)) => if (dir > 0. && z >= 0.) || (dir < 0. && z <= 0.) {
                out.push(mk(k0, i, dir, g0, format!("flat at the {} close: z-score {z:.2} reverted to 0", x.r[i].date), false)?);
                cur = None;
            },
        }
    }
    if let Some((k0, dir, g0)) = cur {
        let xi = j.partition_point(|&i| i <= to).checked_sub(1).map(|q| j[q]).unwrap_or(j[k0]);
        out.push(mk(k0, xi, dir, g0, "still open at the last bar (marked at its close)".into(), true)?);
    }
    Ok(out)
}
