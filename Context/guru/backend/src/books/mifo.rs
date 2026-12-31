//! Imad A. Moosa, "International Financial Operations: Arbitrage, Hedging, Speculation, Financing and Investment"
//! (Palgrave Macmillan, 2003), D056647, PDF pp.233-236: speculation on the basis of expectation formation. R4 #1325.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "mifo";
pub const ID: &str = "mifo_adaptive";
pub fn reviewed(id: &str) -> bool { id == ID }

const NOTE: &str = "[Printed rule, our trading of it; unverified] The book states what a trader expects, not a trading test, and prints no result for this rule. The book speaks of spot exchange rates; here it runs on the Norgate continuous currency futures as stand-ins (spot pairs wait). Our choices: (1) the length of a period is not printed: day (default), week, month or quarter; (2) the position follows the expectation and is reversed when it flips; (3) the order is filled at the next open; (4) an unchanged period counts as neither a rise nor a fall, and with no majority the position is kept.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Adaptive expectations: long after two rises in the latest three periods, short after two falls", group: "Ch.8 Speculation (expectation formation)", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"adaptive expectations mean that if the exchange rate rises in at least two of the latest three periods then it should be expected to rise in the coming period\" (eq. 8.14, citing Pilbeam 1995a, PDF p.236); falls mirrored",
            "E|Buy when a rise is expected, sell short when a fall is expected (our trading of the expectation)",
            "X|Stop and reverse when the expectation flips",
            "F|Option, off by default: regressive expectations, \"the exchange rate is expected to rise if it falls in the current period, and vice versa\" (eq. 8.8, PDF p.234): last period only, traded against the move"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some((ID, "Moosa expectation rules", "adaptive / regressive")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    reviewed(id).then(|| vec![
        ParamDef { key: "period", label: "Period: 0 day (default), 1 week, 2 month, 3 quarter", def: 0., min: 0., max: 3., step: 1. },
        ParamDef { key: "regressive", label: "1 = regressive expectations (against the last period) instead", def: 0., min: 0., max: 1., step: 1. }])
}

fn key(date: &str, period: u8) -> i64 {
    let n = |a: usize, b: usize| date.get(a..b).and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
    match period {
        1 => (crate::release::days(date) + 3).div_euclid(7), // Monday-based weeks
        2 => n(0, 4) * 12 + n(5, 7) - 1,
        3 => n(0, 4) * 4 + (n(5, 7) - 1) / 3,
        _ => crate::release::days(date),
    }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(0.).round();
    let (period, against) = (g("period").clamp(0., 3.) as u8, g("regressive") >= 1.);
    let n = x.r.len();
    let (mut tgt, mut closes, mut want) = (vec![0i8; n], vec![], 0i8);
    for i in 0..n {
        // a period ends on the last bar before the calendar moves on
        if i + 1 == n || key(&x.r[i + 1].date, period) != key(&x.r[i].date, period) {
            closes.push(x.c[i]);
            let need = if against { 2 } else { 4 };
            if closes.len() >= need {
                let tail = &closes[closes.len() - need..];
                let up = tail.windows(2).filter(|w| w[1] > w[0]).count();
                let down = tail.windows(2).filter(|w| w[1] < w[0]).count();
                if against { if up == 1 { want = -1; } else if down == 1 { want = 1; } }
                else if up >= 2 { want = 1; } else if down >= 2 { want = -1; }
            }
        }
        tgt[i] = want;
    }
    if let Some(k) = tgt.iter().position(|&t| t != 0) { super::rbtie::drop_first_state(&mut tgt, k); }
    Some(super::rbtie::target_trades(x, &tgt, from, to, true, "expectation reversed"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn two_of_three_reverses_at_the_next_open() {
        // rises: 1 2 3 4, then two falls: 3 2, then two rises
        let c = [1., 2., 3., 4., 3., 2., 2.5, 3., 3.5];
        let r: Vec<Row> = c.iter().enumerate().map(|(i, &v)| Row { ticker: "T".into(), date: format!("2020-01-{:02}", i + 1), open: v, high: v + 1., low: v - 1., close: v, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, 8, &Params::new()).unwrap();
        // the first state (long) is not a signal; short after the 2nd fall, long again after the 2nd rise
        assert_eq!(t.iter().map(|t| (t.dir, t.legs[0].i)).collect::<Vec<_>>(), vec![(-1., 6), (1., 8)]);
        assert_eq!((t[0].exit_i, t[0].signal_i), (8, 7));
        let against = run(ID, &x, 0, 8, &[("regressive".to_string(), 1.)].into_iter().collect()).unwrap();
        assert_eq!((against[0].dir, against[0].legs[0].i), (1., 5));
    }
}
