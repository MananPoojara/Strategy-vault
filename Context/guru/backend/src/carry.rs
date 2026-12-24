//! Rollover cost of a spot run (user 24 Dec 2026, the desk's Signals rule): days held / 30 x a rate, a cost for longs and shorts alike.
//! The rate is the user's own setting, not a futures roll: `rollover` (dated contract rolls) stays refused in accounting.rs.
//! Off unless `detail` opened a scope, so lists, sweeps and baskets are unchanged. A return at cost 0 is the gross one and never carries it.
use crate::connors::Trade;
use std::{cell::RefCell, collections::BTreeMap};

struct Carry { days: Vec<i64>, long: f64, short: f64 }
thread_local! { static OPEN: RefCell<Option<Carry>> = const { RefCell::new(None) }; }

/// (long, short) in bps per 30 days; None when the request asks for neither.
pub fn parse(q: &BTreeMap<String, String>) -> Result<Option<(f64, f64)>, String> {
    let rate = |key: &str| match q.get(key) {
        None => Ok(0.),
        Some(raw) => raw.parse::<f64>().ok().filter(|n| n.is_finite() && *n >= 0. && *n <= 5000.).ok_or_else(|| format!("{key} must be a finite number from 0 to 5000 bps per 30 days")),
    };
    let (long, short) = (rate("carry_long")?, rate("carry_short")?);
    Ok((long > 0. || short > 0.).then_some((long, short)))
}

pub struct Scope;
/// `days`: the calendar day number of every bar of the context.
pub fn scope(days: Vec<i64>, (long, short): (f64, f64)) -> Scope { OPEN.with(|c| *c.borrow_mut() = Some(Carry { days, long: long / 1e4, short: short / 1e4 })); Scope }
impl Drop for Scope { fn drop(&mut self) { OPEN.with(|c| *c.borrow_mut() = None); } }
pub fn on() -> bool { OPEN.with(|c| c.borrow().is_some()) }

/// Rollover charged to the trade up to bar `k`, as a fraction of the full allocation: every leg pays from its own fill until its pieces leave.
pub fn charge(t: &Trade, k: usize) -> f64 {
    OPEN.with(|c| {
        let c = c.borrow();
        let Some(c) = c.as_ref() else { return 0. };
        let held = |from: usize, to: usize| if to > from { (c.days[to] - c.days[from]) as f64 } else { 0. };
        let whole = [(t.exit_i, t.exit_px, 1.)];
        let pieces: &[(usize, f64, f64)] = if t.exits.is_empty() { &whole } else { &t.exits };
        let days: f64 = t.legs.iter().map(|l| l.w * pieces.iter().map(|&(i, _, f)| f * held(l.i, i.min(k))).sum::<f64>()).sum();
        days / 30. * if t.dir > 0. { c.long } else { c.short }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::connors::Leg;
    fn trade(dir: f64) -> Trade { Trade { dir, legs: vec![Leg { i: 0, px: 100., w: 1. }], exit_i: 2, exit_px: 110., reason: String::new(), entry_kind: "close", signal_i: 2, open: false, exits: vec![] } }
    fn near(a: f64, b: f64) { assert!((a - b).abs() < 1e-12, "{a} != {b}"); }
    #[test]
    fn days_over_thirty_times_the_side_rate_is_a_cost_both_ways() {
        let (long, short) = (trade(1.), trade(-1.));
        near(long.ret(0.001), 0.098); // nothing open: the plain return
        let s = scope(vec![0, 10, 45], (100., 50.));
        near(charge(&long, 2), 0.015); near(charge(&short, 2), 0.0075); near(charge(&long, 1), 0.01 / 3.);
        near(long.ret(0.001), 0.098 - 0.015); near(short.ret(0.001), -0.102 - 0.0075);
        near(long.ret(0.), 0.1); // gross stays gross
        let zero = crate::accounting::Costs::default(); assert!(zero.side_rate() > 0.); near(long.ret(zero.side_rate()), 0.085); // rollover alone is still a net run
        let eq = crate::equity_curve(&[100., 105., 110.], &[trade(1.)], 0, 2, 0.001);
        near(eq[2], 1. + long.ret(0.001)); near(eq[1], 1. + 0.05 - 0.001 - 0.01 / 3.);
        let half = Trade { exits: vec![(1, 110., 0.5), (2, 110., 0.5)], ..trade(1.) };
        near(charge(&half, 2), (0.5 * 10. + 0.5 * 45.) / 30. * 0.01);
        drop(s);
        assert!(!on()); near(long.ret(0.001), 0.098); assert_eq!(zero.side_rate(), 0.);
    }
    #[test]
    fn only_a_positive_finite_rate_opens_it() {
        let q = |v: &str| BTreeMap::from([("carry_long".to_string(), v.to_string())]);
        assert_eq!(parse(&q("100")).unwrap(), Some((100., 0.))); assert_eq!(parse(&q("0")).unwrap(), None); assert_eq!(parse(&BTreeMap::new()).unwrap(), None);
        for bad in ["-1", "NaN", "5001", "x"] { assert!(parse(&q(bad)).is_err(), "{bad}"); }
    }
}
