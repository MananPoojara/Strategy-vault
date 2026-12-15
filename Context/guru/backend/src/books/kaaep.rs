//! Perry Kaufman, 'Alpha Trading: Profitable Strategies That Remove Directional Risk' (Wiley 2011), Chapter 3 (the stochastic-difference pairs
//! rules, pdf pp.49-60) applied to the energy futures pairs of Chapter 4 (pdf pp.111-131: 'The rules for trading will be exactly the same
//! as in Chapter 3'; Table 4.4 and Table 4.5: calculation period 10, entry threshold +-60, exit 0; the three natural gas pairs are the ones that
//! made money after costs). Book id `kfat`. Lane K2 (catalogue 15 Dec 2026, D010792). Reference authors/catalog-1214/K2/kaaep_ref.py.
//! Runs on the two-leg spread account (crate::spread); leg 1 is the traded contract's context, leg 2 is attached by futures::LEG2.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::spread::{self, Leg};

pub const BOOK: &str = "kfat";
/// (card id, leg 1, leg 2, name). Leg 1 is the leg with the fixed 10 contracts (Table 4.3 order: Crude-Natural gas, Unleaded-Natural gas,
/// Natural gas-Heating).
const PAIRS: &[(&str, &str, &str, &str)] = &[
    ("kaaep_cl_ng", "&CL", "&NG", "Crude oil / natural gas energy pair (stochastic difference)"),
    ("kaaep_rb_ng", "&RB", "&NG", "Unleaded gasoline (RBOB) / natural gas energy pair (stochastic difference)"),
    ("kaaep_ng_ho", "&NG", "&HO", "Natural gas / heating oil energy pair (stochastic difference)"),
];
pub fn is_spread(id: &str) -> bool { PAIRS.iter().any(|p| p.0 == id) }
fn pair(id: &str) -> Option<&'static (&'static str, &'static str, &'static str, &'static str)> { PAIRS.iter().find(|p| p.0 == id) }
/// futures::LEG2 attaches each pair's second leg to the first leg's context (kept in step by the test below).

const NOTE: &str = "[4 card-specific unstated choices (R4 #339)] (1) the true range is the standard largest of high minus low, high minus the previous close and the previous close minus low (the printed sentence says 'the high minus the previous low', pdf p.56, which is not a true range); (2) the second leg's contracts, 10 x ATR of leg 1 / ATR of leg 2 in dollars, are rounded to the nearest whole contract (the book's own example gives 12 heating oil against 10 natural gas, pdf p.114) and are never fewer than 1; (3) the ATR is the average of the last n true ranges ending on the signal day (n = the stochastic period, 'we use the same period as the stochastic calculation', pdf p.114) and sets the size at that day's close; (4) the book's pit-session continuous contracts are replaced by the one Norgate back-adjusted continuous contract of each market (R4 #293 (1)), so the stochastic uses the back-adjusted highs and lows. Not counted (#404): fill at the signal day's close is printed (pdf p.114); the $25 round-turn cost is the vault's cost setting, not a card detail.";

pub fn catalogue() -> Vec<StrategyDef> {
    PAIRS.iter().map(|&(id, _, _, name)| StrategyDef { id, name, group: "Kaufman · Alpha Trading", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"We calculate the stochastic momentum values of the two futures markets separately over the same time period, subtract the two values, and test that difference against an entry threshold\" (pdf p.123): raw stochastic = (close - lowest low of n days) / (highest high - lowest low); sell the leg with the higher stochastic and buy the other when the difference passes the threshold, 'a short sale signal will occur when the stochastic difference moves above 40, and a buy on the first day that the stochastic falls below -40' (pdf p.54, Chapter 3); energy pairs use a calculation period of 10 and an entry threshold of +-60 (Table 4.5, pdf p.125)",
            "X|\"our nominal exit should always be at a stochastic difference of zero\" (pdf p.53); \"Exits will initially be at retracements to zero\" (pdf p.54); both legs are entered and exited on the same close (entry at the day's closing prices, pdf p.114)",
            "E|size: leg 1 is 10 contracts; \"the second will then be adjusted in the same way as with stocks\" (pdf p.116): the leg with the lower average true range gets more contracts so that both legs carry the same dollar volatility, ATR over the stochastic period (pdf pp.56, 114)"],
        notes: NOTE, claim: None }).collect()
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { is_spread(id).then_some(("kaaep", "Kaufman energy pairs, stochastic difference", "10 / +-60 / 0")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if !is_spread(id) { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("n", "Stochastic and ATR period, days (Table 4.5: 10; example Table 4.1: 14)", 10., 3., 60., 1.),
        p("th", "Entry threshold, stochastic difference (Table 4.5: 60)", 60., 10., 95., 1.),
        p("ex", "Exit threshold (book 0; the Table 4.1 example uses 10)", 0., 0., 50., 1.),
        p("q", "Contracts of leg 1 (book 10)", 10., 1., 100., 1.)])
}
/// The spread rules return no single-instrument trades; they run on the spread account.
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

fn num(p: &Params, k: &str, d: f64) -> f64 { p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d) }

/// Raw n-day stochastic (0..100) at joint position `k` from the joint high, low and close arrays; None before n bars or on a zero range.
pub fn stochastic(h: &[f64], l: &[f64], c: &[f64], k: usize, n: usize) -> Option<f64> {
    if n == 0 || k + 1 < n { return None; }
    let hi = h[k + 1 - n..=k].iter().cloned().fold(f64::MIN, f64::max);
    let lo = l[k + 1 - n..=k].iter().cloned().fold(f64::MAX, f64::min);
    (hi > lo).then(|| (c[k] - lo) / (hi - lo) * 100.)
}
/// Average true range of the last n joint bars ending at `k` (the true range of a bar uses the previous joint bar's close); None before n+1 bars.
pub fn atr(h: &[f64], l: &[f64], c: &[f64], k: usize, n: usize) -> Option<f64> {
    if n == 0 || k < n { return None; }
    Some((k + 1 - n..=k).map(|t| (h[t] - l[t]).max(h[t] - c[t - 1]).max(c[t - 1] - l[t])).sum::<f64>() / n as f64)
}

/// Spread positions of a two-leg rule (None = not one of these rules; Err = not on this context or data missing).
pub fn positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> {
    let &(_, a, b, _) = pair(id)?;
    Some(trade(x, a, b, from, to, p))
}
fn trade(x: &Ctx, a: &str, b: &str, from: usize, to: usize, p: &Params) -> Result<Vec<crate::options::Pos>, String> {
    let ma = crate::futures::ctx_market(x).filter(|m| m.sym == a)
        .ok_or_else(|| format!("not_testable: this pair runs only in the Norgate {a} context, with {b} as the second leg"))?;
    let mb = crate::futures::MARKETS.iter().find(|m| m.sym == b).ok_or_else(|| format!("needs_data: the {b} contract is not defined"))?;
    let miss = || format!("needs_data: the {b} leg (back-adjusted high, low, close and unadjusted close) is not loaded");
    let (c1, h1, l1) = (&x.c[..], &x.h[..], &x.l[..]);
    let raw1 = x.series("RAW.Close").ok_or_else(miss)?;
    let (c2, h2, l2, raw2) = (x.series(&format!("{b}.Close")).ok_or_else(miss)?, x.series(&format!("{b}.High")).ok_or_else(miss)?,
        x.series(&format!("{b}.Low")).ok_or_else(miss)?, x.series(&format!("{b}.RAW.Close")).ok_or_else(miss)?);
    let (n, th, ex, q1) = (num(p, "n", 10.).round().max(2.) as usize, num(p, "th", 60.), num(p, "ex", 0.), num(p, "q", 10.).round().max(1.));
    let j = spread::joint(&[c1, h1, l1, raw1, c2, h2, l2, raw2]);
    let (jh1, jl1, jc1): (Vec<f64>, Vec<f64>, Vec<f64>) = (j.iter().map(|&i| h1[i]).collect(), j.iter().map(|&i| l1[i]).collect(), j.iter().map(|&i| c1[i]).collect());
    let (jh2, jl2, jc2): (Vec<f64>, Vec<f64>, Vec<f64>) = (j.iter().map(|&i| h2[i]).collect(), j.iter().map(|&i| l2[i]).collect(), j.iter().map(|&i| c2[i]).collect());
    let mut out = Vec::new();
    let mut pos: Option<(usize, f64, f64, f64, f64)> = None; // (joint index of entry, dir, stochastic difference, contracts leg 1, contracts leg 2)
    let mk = |e: usize, xi: usize, dir: f64, d0: f64, q2: f64, why: String, open: bool| {
        let (Some(ua), Some(ub)) = (crate::futures::usd_per_point(ma, &x.r[e].date), crate::futures::usd_per_point(mb, &x.r[e].date)) else {
            return Err(format!("needs_data: no contract multiplier on {}", x.r[e].date)) };
        let legs = [Leg { qty: q1, px: c1, base: raw1, mult: ua }, Leg { qty: -q2, px: c2, base: raw2, mult: ub }];
        let side = if dir > 0. { format!("long the spread: buy {q1} {a}, sell {q2} {b}") } else { format!("short the spread: sell {q1} {a}, buy {q2} {b}") };
        let reason = format!("{side} at the {} close (stochastic difference {a} - {b} = {d0:.2}, {n}-day); {why}", x.r[e].date);
        spread::position(&legs, dir, e, xi, reason, open).ok_or_else(|| format!("calculation_unavailable: no positive gross exposure on {}", x.r[e].date))
    };
    for (k, &i) in j.iter().enumerate() {
        if i > to { break; }
        let Some(d) = stochastic(&jh1, &jl1, &jc1, k, n).zip(stochastic(&jh2, &jl2, &jc2, k, n)).map(|(s1, s2)| s1 - s2) else { continue };
        if let Some((ke, dir, d0, _, q2)) = pos {
            let done = if dir < 0. { d <= ex } else { d >= -ex };
            if done {
                out.push(mk(j[ke], i, dir, d0, q2, format!("exit: the difference returned to {d:.2} (threshold {ex}) at the {} close", x.r[i].date), false)?);
                pos = None;
            }
            continue;
        }
        if i < from { continue; }
        let dir = if d > th { -1. } else if d < -th { 1. } else { continue };
        let Some((ta, tb)) = atr(&jh1, &jl1, &jc1, k, n).zip(atr(&jh2, &jl2, &jc2, k, n)) else { continue };
        let (Some(ua), Some(ub)) = (crate::futures::usd_per_point(ma, &x.r[i].date), crate::futures::usd_per_point(mb, &x.r[i].date)) else { continue };
        let (da, db) = (ta * ua, tb * ub);
        if !(da > 0. && db > 0.) { continue; }
        let q2 = (q1 * da / db).round().max(1.);
        pos = Some((k, dir, d, q1, q2));
    }
    if let Some((ke, dir, d0, _, q2)) = pos {
        let xi = j[..j.partition_point(|&i| i <= to)].last().copied().unwrap_or(j[ke]);
        out.push(mk(j[ke], xi, dir, d0, q2, "still open at the last bar (marked at its close)".into(), true)?);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_pair_has_its_second_leg_attached() {
        for (id, a, b, _) in PAIRS { assert!(crate::futures::LEG2.contains(&(*a, *b)), "{id}"); }
    }
    #[test]
    fn raw_stochastic_positions_the_close_in_the_range() {
        // the book's example (pdf p.49): range 22 to 18, close 19 -> 25
        let (h, l, c) = ([22., 21., 20.], [19., 18., 18.5], [20., 19.5, 19.]);
        assert!((stochastic(&h, &l, &c, 2, 3).unwrap() - 25.).abs() < 1e-12);
        assert_eq!(stochastic(&h, &l, &c, 1, 3), None);
        assert_eq!(stochastic(&[5., 5.], &[5., 5.], &[5., 5.], 1, 2), None);
    }
    #[test]
    fn atr_uses_the_previous_close() {
        let (h, l, c) = ([10., 12., 11.], [9., 10., 9.5], [9.5, 11., 10.]);
        // tr1 = max(2, 12-9.5, 9.5-10) = 2.5; tr2 = max(1.5, 11-11, 11-9.5) = 1.5
        assert!((atr(&h, &l, &c, 2, 2).unwrap() - 2.).abs() < 1e-12);
        assert_eq!(atr(&h, &l, &c, 1, 2), None);
    }
}
