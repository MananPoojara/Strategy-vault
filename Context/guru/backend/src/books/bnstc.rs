//! Joseph F. Benning, 'Trading Strategies for Capital Markets' (McGraw-Hill 2007), ch.20 'Pairs Trading', the Dow / S&P 500 cointegration model (pdf pp.392-399, 402).
//! Book id `bnstc`. Lane K4 (catalogue-1214, D001001; lead audit 16 Dec 2026 found the rule). Runs on the two-leg spread account (crate::spread) in the SPX context,
//! the Dow Jones Industrial close being the second leg (futures::INDEX_SERIES, name DJ_INDUSTRIAL). Independent reference authors/catalog-1214/k4/bnstc_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef};
use crate::spread;

pub const BOOK: &str = "bnstc";
const ID: &str = "bnstc_dow_spx_pair";
pub const DJ: &str = "DJ_INDUSTRIAL";
pub fn is_spread(id: &str) -> bool { id == ID }
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<crate::connors::Trade>> { None }

const A: f64 = -4.573449;
const B: f64 = 1.257573;
const NOTE: &str = "[4 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The book prints (pdf pp.392-399, 402): 'ln (S&P) = -4.573449 + 1.257573 * (ln Dow Jones) + e' (daily closes, 2 Jan 2002 - 14 Jul 2006); 'sell the S&P short and buy the Dow when the S&P sells at a significant premium to its predicted value. Conversely, when the S&P sells at a significant discount ... buy the S&P and sell the Dow Jones Industrials short'; 'the areas below the 10th and above the 90th percentiles can be thought of as those opportunity or arbitrage zones'; trade initiation 'when the spread first hits the 95th percentile ... the Dow position is weighted by the cointegration parameter of 1.2576'; 'a few weeks after that, the spread has reverted to its mean of 0, so the trade is ahead by 4.15 percent' (Table 20.1; entries at the 5th and 95th percentiles, p.399). The book assumes either index can be traded at its value with no costs (p.393). Unstated: (1) the percentile is of the residuals seen so far (an expanding window, at least 252 residuals, no look-ahead, R4 #373); parameter insample = 1 takes it over the whole run window as the book's Figure 20.2 does (look-ahead, a labelled reproduction option); a percentile is the nearest-rank value; (2) the fitted coefficients are those printed, fixed (the book says the model must be re-estimated frequently, p.402; after 2006 the residual drifts and entries cluster on one side); (3) the legs are weighted $1 of the S&P to $1.257573 of the Dow, rebalanced daily, filled at the signal day's close, no costs; (4) the exit is the first close at or through the mean 0 on the entry side. Adaptation: the S&P 500 and the Dow cash indices stand for the book's tradable instruments (R4 #340).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Dow / S&P 500 cointegration pair: trade the log residual from the 95th / 5th percentile back to its mean", group: "Benning · Pairs Trading ch.20", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[DJ], book: BOOK,
        rules: &[
            "F|ln(S&P) = -4.573449 + 1.257573 x ln(Dow Jones) + e on daily closes; the residual e is the spread (pdf p.392)",
            "E|\"sell the S&P short and buy the Dow when the S&P sells at a significant premium\" (the residual at the 95th percentile); the reverse at the 5th, the Dow leg weighted 1.2576 (pdf pp.393-396, 399)",
            "X|\"waiting for the spread to revert to the mean\": exit at the residual's mean of 0 (pdf p.396, 402)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("bnstc_dow_spx_pair", "Dow / S&P pair", "cointegration residual")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("hi", "Upper percentile (printed 95; 90 is the aggressive reading)", 95., 80., 99., 1.), p("insample", "1 = percentiles over the whole run window (the book's in-sample Figure 20.2, look-ahead)", 0., 0., 1., 1.), p("min_hist", "Residuals needed before trading (expanding window)", 252., 30., 1000., 1.)])
}

pub fn positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> { (id == ID).then(|| pair(x, from, to, p)) }

fn pct(sorted: &[f64], q: f64) -> f64 {
    let n = sorted.len();
    let r = ((q / 100.) * n as f64).ceil().max(1.) as usize;
    sorted[r.min(n) - 1]
}
fn pair(x: &Ctx, from: usize, to: usize, p: &Params) -> Result<Vec<crate::options::Pos>, String> {
    if x.r.first().map(|r| r.ticker.as_str()) != Some("SPX") { return Err("not_testable: the Dow / S&P pair runs only in the SPX context, with the Dow Jones Industrial close as the second leg".into()); }
    let dj = x.series(DJ).ok_or("needs_data: the Dow Jones Industrial close (Norgate $DJI) is not loaded in this engine")?;
    let g = |k: &str, d: f64| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d);
    let (hi, insample, min_hist) = (g("hi", 95.), g("insample", 0.) >= 0.5, g("min_hist", 252.).round().max(30.) as usize);
    let lo = 100. - hi;
    let j: Vec<usize> = spread::joint(&[&x.c, dj]).into_iter().filter(|&i| i <= to).collect();
    let e: Vec<f64> = j.iter().map(|&i| x.c[i].ln() - (A + B * dj[i].ln())).collect();
    let whole: Vec<f64> = if insample { let mut v: Vec<f64> = j.iter().zip(&e).filter(|(i, _)| **i >= from).map(|(_, v)| *v).collect(); v.sort_by(|a, b| a.total_cmp(b)); v } else { Vec::new() };
    let mut seen: Vec<f64> = Vec::new();
    let mut out = Vec::new();
    let mut pos: Option<(usize, f64, f64)> = None; // bar index into j, dir (+1 long S&P), residual at entry
    let make = |ke: usize, kx: usize, dir: f64, open: bool, why: &str| {
        let side = if dir > 0. { "long the S&P, short the Dow" } else { "short the S&P, long the Dow" };
        let reason = format!("{side} (Dow weighted {B}) at the {} close, residual {:+.4}; {why}", x.r[j[ke]].date, e[ke]);
        spread::rebalanced(&[(&x.c, 1.), (dj, -B)], dir, j[ke], j[kx], reason, open).ok_or_else(|| format!("calculation_unavailable: no price on {}", x.r[j[ke]].date))
    };
    for k in 0..j.len() {
        let i = j[k];
        if i >= from {
            if let Some((ke, dir, _)) = pos {
                if (dir < 0. && e[k] <= 0.) || (dir > 0. && e[k] >= 0.) {
                    out.push(make(ke, k, dir, false, &format!("exit: the residual reached its mean at the {} close", x.r[i].date))?);
                    pos = None;
                    if !insample { let at = seen.partition_point(|v| *v < e[k]); seen.insert(at, e[k]); }
                    continue;
                }
            } else {
                let (u, l) = if insample { if whole.len() < 2 { (f64::NAN, f64::NAN) } else { (pct(&whole, hi), pct(&whole, lo)) } } else if seen.len() >= min_hist { (pct(&seen, hi), pct(&seen, lo)) } else { (f64::NAN, f64::NAN) };
                if e[k] >= u { pos = Some((k, -1., e[k])); } else if e[k] <= l { pos = Some((k, 1., e[k])); }
            }
        }
        if !insample { let at = seen.partition_point(|v| *v < e[k]); seen.insert(at, e[k]); }
    }
    if let Some((ke, dir, _)) = pos { out.push(make(ke, j.len() - 1, dir, true, "still open at the last bar (marked at its close)")?); }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    #[test]
    fn nearest_rank_percentile() { let v: Vec<f64> = (1..=100).map(|i| i as f64).collect(); assert_eq!(pct(&v, 95.), 95.); assert_eq!(pct(&v, 5.), 5.); assert_eq!(pct(&[1., 2., 3.], 95.), 3.); }
    #[test]
    fn refused_outside_the_spx_context() {
        let r = vec![crate::Row { ticker: "SPY".into(), date: "2020-01-02".into(), open: 1., high: 1., low: 1., close: 1., volume: None }; 3];
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert(DJ.into(), vec![1.; 3]);
        assert!(positions(ID, &x, 0, 2, &BTreeMap::new()).unwrap().err().unwrap().starts_with("not_testable"));
    }
    /// Dumps the card's positions on the Norgate $SPX / $DJI files (BNSTC_DIR = norgate-us-indices dir, BNSTC_DUMP, optional BNSTC_INSAMPLE=1, BNSTC_FROM / BNSTC_TO dates) for authors/catalog-1214/k4/bnstc_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(dir), Ok(out)) = (std::env::var("BNSTC_DIR"), std::env::var("BNSTC_DUMP")) else { return };
        let rd = |f: &str| -> BTreeMap<String, f64> {
            std::fs::read_to_string(format!("{dir}/{f}")).unwrap().lines().skip(1).filter_map(|l| {
                let c = crate::parse_csv_fields(l);
                let d = c.first()?; let d = (d.len() == 8).then(|| format!("{}-{}-{}", &d[..4], &d[4..6], &d[6..]))?;
                Some((d, crate::parse_csv_number(c.get(6)?).ok()?))
            }).collect()
        };
        let (spx, djm) = (rd("$SPX.csv"), rd("$DJI.csv"));
        let start = std::env::var("BNSTC_FROM").unwrap_or("0000".into());
        let r: Vec<crate::Row> = spx.iter().filter(|(d, _)| d.as_str() >= start.as_str() && d.as_str() <= std::env::var("BNSTC_TO").unwrap_or("9999".into()).as_str()).map(|(d, c)| crate::Row { ticker: "SPX".into(), date: d.clone(), open: *c, high: *c, low: *c, close: *c, volume: None }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert(DJ.into(), r.iter().map(|w| djm.get(&w.date).copied().unwrap_or(f64::NAN)).collect());
        let mut p = BTreeMap::new();
        if std::env::var("BNSTC_INSAMPLE").is_ok() { p.insert("insample".to_string(), 1.); }
        let pos = positions(ID, &x, 0, r.len() - 1, &p).unwrap().unwrap();
        let mut s = String::new();
        for q in &pos { s += &format!("{}\t{}\t{}\t{}\t{:.8}\n", q.dir, r[q.entry_i].date, r[q.exit_i].date, q.open, q.pnl.last().copied().unwrap_or(0.) / q.s0); }
        std::fs::write(out, s).unwrap();
    }
}
