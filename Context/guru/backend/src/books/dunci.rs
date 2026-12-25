//! Dunsby, Eckstein, Gaspar, Mulholland, "Commodity Investing: Maximizing Returns through Fundamental Analysis" (Wiley 2008; research share Trading Books 2/Adam Dunsby - Commodity Investing, D012343),
//! ch.20 "Some Building Blocks of a Commodity Futures Trading System", Trend Following (printed p.235-237, pdf 251-253): "Whenever the price is above its n-day moving average, the strategy is long, and whenever the price is
//! below its n-day moving average, the strategy is short ... a simple 100-day moving average strategy is run on a wide selection of commodities" (1 Jan 1984 to April 2007, continuous price, Table 20.1 monthly Sharpe ratios).
//! Book id `dunci`. Lane K5 (20 Dec 2026). One card on the Norgate continuous contract of each printed market that is held (futures.rs CARDS_K5DU).
//! The Lean Hog system of the same chapter (p.239-241) needs USDA cash hog prices (not held) and is not coded.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;

pub const BOOK: &str = "dunci";
pub const ID: &str = "dunci_ma100";
pub fn reviewed(id: &str) -> bool { id == ID }

const NOTE: &str = "[Printed trend rule; unverified] \"One simple trend-following strategy is a moving average strategy. The rule is: Whenever the price is above its n-day moving average, the strategy is long, and whenever the price is below its n-day moving average, the strategy is short ... a simple 100-day moving average strategy is run on a wide selection of commodities\", on \"the continuous price\" with profit \"the price at which a trade was closed minus the price at which the trade was opened\", 1 January 1984 (or the first available date) to early April 2007 (printed p.235-236). Printed result: Table 20.1, the monthly Sharpe ratio of each commodity (average -0.002, \"very weak\"). 4 unstated choices (R4 #339): (1) the average is the simple average of the daily closes including today; (2) the signal is read at the close; (3) the trade is filled at that close (the book gives no fill rule); (4) a close equal to the average keeps the position. Data convention, not a reading of the book: on crude the run ends 2020-04-17 because the unadjusted WTI close of 2020-04-20 is negative (no percentage return), as for the other crude cards. No costs (the book charges \"reasonable slippage and commission\" it does not print) and no sizing; the first signal comes after 100 closes. The book's canola, Kuala palm oil and LME aluminum, zinc and nickel are not held, and its NYMEX unleaded gasoline is not held (RBOB starts in 2005), so those are not run; the printed Sharpe ratio is a ratio of monthly means and deviations that the book does not define exactly, so the engine's trade list is not compared with it. The same daily rule also runs on the admitted index, ETF and stock markets as a declared adaptation (R4 #893 (7)).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Trend following: long above and short below the 100-day moving average, always in (commodity futures)", group: "Dunsby Commodity Investing · Trend following", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"The rule is: Whenever the price is above its n-day moving average, the strategy is long, and whenever the price is below its n-day moving average, the strategy is short.\" (ch.20 p.235)",
            "E|\"a simple 100-day moving average strategy is run on a wide selection of commodities\" (p.235): long when the close is above the 100-day simple average of closes, short when it is below",
            "X|The strategy is always in the market: the position is reversed at the close on which the close crosses to the other side of the average (\"the price at which a trade was closed minus the price at which the trade was opened\", p.235)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some((ID, "Dunsby Commodity Investing · Trend following", "price against its moving average")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    reviewed(id).then(|| vec![ParamDef { key: "n", label: "Moving average days (printed 100)", def: 100., min: 5., max: 300., step: 5. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let n = p.get("n").copied().unwrap_or(100.).round().max(2.) as usize;
    let c = &x.c; let len = c.len();
    let mut tgt = vec![0i8; len];
    for i in n.saturating_sub(1)..len {
        let a = c[i + 1 - n..=i].iter().sum::<f64>() / n as f64; // direct sum, not a running one: a tie must not depend on rounding drift
        tgt[i] = if c[i] > a { 1 } else if c[i] < a { -1 } else if i > 0 { tgt[i - 1] } else { 0 };
    }
    Some(target_trades(x, &tgt, from, to, false, "close crossed the moving average"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn always_in_and_reverses_when_the_close_crosses_the_average() {
        let c: Vec<f64> = (0..800).map(|i| 100. + 20. * (i as f64 / 15.).sin() + 0.02 * i as f64).collect();
        let rows: Vec<Row> = c.iter().enumerate().map(|(i, &v)| Row { ticker: "T".into(), date: format!("{}", i), open: v, high: v + 1., low: v - 1., close: v, volume: None }).collect();
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(ID, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5);
        for z in &t {
            let e = z.legs[0].i;
            let a: f64 = c[e + 1 - 100..=e].iter().sum::<f64>() / 100.;
            assert_eq!(z.dir > 0., c[e] > a, "entry bar {} direction", e);
            assert!(e >= 99);
        }
        assert!(t.windows(2).all(|w| w[1].legs[0].i == w[0].exit_i && w[1].dir == -w[0].dir));
        assert!(run("dunci_x", &x, 0, 5, &Params::new()).is_none());
    }
}
