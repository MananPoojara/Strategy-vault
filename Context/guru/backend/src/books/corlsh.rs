//! Ben Corcoran / Charles Corcoran, "Long/Short Market Dynamics: Trading Strategies for Bull and Bear Markets" (Wiley 2007; catalogue row D041856). Book id `corlsh`.
//! Ch.8 Correlation and Convergence, the GM/Ford pairs trade (printed pp.188-190, note 10 p.331): ratio = the weekly closing price of GM divided by that of Ford, with a 50-week simple moving average and Bollinger
//! bands at two 50-week standard deviations; "when the ratio falls below the -2 STD band ... the cheaper of the pair, GM, should be purchased as a long holding and the more expensive, Ford, should be taken as a short
//! position"; the exit is "the crossover point" of the ratio and its moving average, the mirror trade above +2 STD; equal dollar amounts ($100 000) in each leg. Lane K3 (16 Dec 2026).
//! Runs on the two-leg spread account (crate::spread), the stocks read from the vault's S&P 500 basket files through books::vanvliet::PAIRS.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef};
use crate::spread::{self, Leg};

pub const BOOK: &str = "corlsh";
pub const PAIR: &str = "corlsh_gmf_pair";
const A: &str = "GM";
const B: &str = "F";

const NOTE: &str = "[4 counted unstated choices (#339/#400) + declared data adaptation (#340)] Printed: the ratio of the weekly closes GM / Ford, its 50-week simple moving average and bands at two 50-week standard deviations; enter long GM and short Ford when the ratio first falls below the lower band, the mirror (short GM, long Ford) above the upper band; exit when the ratio crosses back through its moving average; equal dollars in each leg ($100 000, p.189). Chosen: (1) a week is the last common trading day of each calendar week and every decision and fill is at that weekly close (the book's fills are weekly closes: GM $44.56 and Ford $14.61 on 19 April 2004); (2) the standard deviation is the population standard deviation of the last 50 weekly ratios (Bollinger's), the bands use the current week's ratio in the window; (3) among the book's exits the moving-average crossover is run (the printed alternative is the fixed 2.5 / 3.5 ratio levels, which are chart readings of a 2004-06 chart and not a rule for other years); (4) one position at a time, equal dollars at the entry close with no rebalancing, no costs. Declared adaptation: the vault holds Ford from 1956 but General Motors only as the post-bankruptcy company from 2010-11-18 (the 2004-06 company of the book's trade is not in the data), so the pair runs from 2010-11-18 on the SPY calendar with the stocks read from the S&P 500 basket files; the book's own 2004 trade cannot be reproduced.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: PAIR, name: "GM/Ford weekly price ratio pairs trade: enter beyond +/-2 STD of the 50-week average, exit at the average", group: "Correlation and convergence", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|Ratio = the weekly closing price of GM divided by that of Ford, with its 50-week simple moving average and Bollinger bands at plus and minus two 50-week standard deviations (p.189)",
            "E|\"when the ratio falls below the -2 STD band it suggests that the cheaper of the pair, in this case GM, should be purchased as a long holding and the more expensive of the pair, Ford, should be taken as a short position\"; the mirror: short GM and buy Ford above the +2 STD band (p.189-190)",
            "X|Exit \"at the crossover point of the moving averages\" (the ratio crossing its moving average); $100 000 committed to each leg (p.190, note 10 p.331)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == PAIR).then_some(("corlsh", "Corcoran GM/Ford pairs", "ratio beyond 2 STD, exit at the average")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != PAIR { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("n", "Weeks of the moving average and the standard deviation (printed 50)", 50., 10., 100., 5.), p("k", "Band width in standard deviations (printed 2)", 2., 1., 3., 0.5)])
}
pub fn is_pair(id: &str) -> bool { id == PAIR }

fn num(p: &Params, k: &str, d: f64) -> f64 { p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d) }

pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<crate::connors::Trade>> { None }

/// Spread positions (None = not this rule; Err = not on this context or data missing).
pub fn positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> { (id == PAIR).then(|| pair(x, from, to, p)) }

fn days(d: &str) -> Option<i64> {
    let y: i64 = d.get(0..4)?.parse().ok()?; let m: i64 = d.get(5..7)?.parse().ok()?; let dd: i64 = d.get(8..10)?.parse().ok()?;
    let (yy, mm) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let era = yy.div_euclid(400); let yoe = yy - era * 400; let doy = (153 * mm + 2) / 5 + dd - 1; let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146097 + doe - 719468)
}

fn pair(x: &Ctx, from: usize, to: usize, p: &Params) -> Result<Vec<crate::options::Pos>, String> {
    if x.r.first().map(|r| r.ticker.as_str()) != Some("SPY") {
        return Err("not_testable: the GM/Ford pairs trade holds two actual stocks and runs only on the SPY calendar (the index ETF is the calendar and the benchmark, the trades are GM and Ford)".into());
    }
    let miss = |s: &str| format!("needs_data: the {s} stock prices are not loaded in this engine (pair {A}/{B}); no price is filled in");
    let (pa, pb) = (x.series(&super::vanvliet::pair_key(A)).ok_or_else(|| miss(A))?, x.series(&super::vanvliet::pair_key(B)).ok_or_else(|| miss(B))?);
    let (n, kk) = (num(p, "n", 50.).round().max(2.) as usize, num(p, "k", 2.));
    let j = spread::joint(&[pa, pb, &x.c]);
    // weekly closes: the last common day of each Monday-based week
    let wk = |i: usize| (days(&x.r[i].date).unwrap_or(0) + 3).div_euclid(7);
    let mut wi: Vec<usize> = Vec::new(); // bar index of each week's last common day
    for (q, &i) in j.iter().enumerate() { if q + 1 == j.len() || wk(j[q + 1]) != wk(i) { wi.push(i); } }
    let ratio: Vec<f64> = wi.iter().map(|&i| pa[i] / pb[i]).collect();
    let mut out = Vec::new();
    let mut pos: Option<(usize, f64, f64)> = None; // (bar, dir, ratio at entry)
    let mk = |e: usize, xi: usize, dir: f64, why: String, open: bool| {
        let legs = [Leg { qty: 100. / pa[e], px: pa, base: pa, mult: 1. }, Leg { qty: -100. / pb[e], px: pb, base: pb, mult: 1. }];
        let side = if dir > 0. { format!("long {A} {:.2}, short {B} {:.2}", pa[e], pb[e]) } else { format!("short {A} {:.2}, long {B} {:.2}", pa[e], pb[e]) };
        let reason = format!("{side} at the {} weekly close; {why}", x.r[e].date);
        spread::position(&legs, dir, e, xi, reason, open).ok_or_else(|| format!("calculation_unavailable: no positive exposure on {}", x.r[e].date))
    };
    for w in n - 1..wi.len() {
        let i = wi[w];
        if i > to { break; }
        let win = &ratio[w + 1 - n..=w];
        let m = win.iter().sum::<f64>() / n as f64;
        let sd = (win.iter().map(|v| (v - m).powi(2)).sum::<f64>() / n as f64).sqrt();
        let r = ratio[w];
        if let Some((e, dir, r0)) = pos {
            if (dir > 0. && r >= m) || (dir < 0. && r <= m) {
                out.push(mk(e, i, dir, format!("closed at the {} weekly close, the ratio {r:.3} crossed its average {m:.3} (entry ratio {r0:.3})", x.r[i].date), false)?);
                pos = None;
            }
            continue;
        }
        if i < from { continue; }
        if r < m - kk * sd { pos = Some((i, 1., r)); } else if r > m + kk * sd { pos = Some((i, -1., r)); }
    }
    if let Some((e, dir, _)) = pos {
        let xi = wi[..wi.partition_point(|&i| i <= to)].last().copied().unwrap_or(e);
        out.push(mk(e, xi, dir, "still open at the last weekly close (marked at its close)".into(), true)?);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn corlsh_weekdays_and_wrong_context() {
        assert_eq!(days("1970-01-05").map(|d| (d + 3).div_euclid(7)), days("1970-01-09").map(|d| (d + 3).div_euclid(7)));
        let r = super::super::sctraub::tests::bars(300);
        let x = Ctx::new(&r, &r, &[]);
        assert!(pair(&x, 0, 299, &Params::new()).is_err());
    }
}
