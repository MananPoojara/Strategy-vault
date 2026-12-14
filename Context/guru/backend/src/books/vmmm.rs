//! Ralph Vince, "The Mathematics of Money Management" (Wiley 1992). Book id `vmmm`. Source: research share
//! "USB HDD 2/tRADING KNO-2/Ralph Vince - The Mathematics of Money Management/" (text via booktext.py, PDF p.42 = book p.60).
//! The one mechanical system the book prints (ch.1, "The Fundamental Equation of Trading", used to compare trading the
//! underlying with trading at-the-money options on the 1987 OEX): a "simple 20-day channel breakout. Each day we calculate
//! the highest high and lowest low of the last 20 days. Then, throughout the day if the market comes up and touches the
//! high point, we enter long on a stop. If the system comes down and touches the low point, we go short on a stop. If the
//! daily opens are through the entry points, we enter on the open. The system is always in the market."
//! The option-pricing half of the example (Black-Scholes at-the-money options on the same entries) is not coded.
use crate::books::lg3k::reversal;
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "vmmm";
const ID: &str = "vmmm_ch20_sar";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "20-day channel breakout, always in the market (OEX example)", group: "Ch.1 The fundamental equation of trading",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &["F|\"Each day we calculate the highest high and lowest low of the last 20 days\" (p.60); read: the 20 completed days before the day the order works (no look-ahead)",
            "E|\"throughout the day if the market comes up and touches the high point, we enter long on a stop. If the system comes down and touches the low point, we go short on a stop\" (p.60)",
            "E|\"If the daily opens are through the entry points, we enter on the open\" (p.60)",
            "X|\"The system is always in the market\" (p.60): the opposite stop is the exit and the reversal; no other exit",
            "X|Read: a day that touches both levels takes the level nearer the open first (daily bars carry no intraday order); the first trade is the first touch after the 20-day window exists"],
        notes: "Book example: 1987 OEX (S&P 100), 6 trades, geometric mean at optimal f 1.12445, TWR 2.02 (p.61). The book prints the 6 trades only as a table without dates in the text we hold, so no figure is compared. Declared adaptation (R4 #340): the S&P 500 index (SPX, also index ETFs) stands in for the OEX and the test runs on the years the vault holds, not 1987. The options half of the example is not coded.",
        claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == ID).then_some(("vmmm_ch20", "20-day channel breakout (Vince)", "Always in the market · stop and reverse"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![ParamDef { key: "n", label: "Channel days (book: 20)", def: 20., min: 5., max: 60., step: 5. }])
}

/// Highest high / lowest low of the n bars before bar i.
pub(crate) fn levels(x: &Ctx, i: usize, n: usize) -> (f64, f64) {
    if i < n { return (f64::NAN, f64::NAN); }
    (x.h[i - n..i].iter().copied().fold(f64::NEG_INFINITY, f64::max), x.l[i - n..i].iter().copied().fold(f64::INFINITY, f64::min))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    if from > to || to >= x.c.len() { return None; }
    let n = p.get("n").copied().filter(|v| v.is_finite()).unwrap_or(20.).round().max(1.) as usize;
    Some(reversal(x, from, to, "20-day channel", |i| levels(x, i, n)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows() -> Vec<Row> {
        (0..40).map(|i| Row { ticker: "T".into(), date: format!("{:04}-01-01", 2000 + i), open: 100., high: 101., low: 99., close: 100., volume: None }).collect()
    }
    #[test]
    fn stop_entry_gap_open_and_reversal() {
        let mut r = rows();
        for b in r.iter_mut().skip(20) { b.high = 100.5; b.low = 99.5; } // inside the first 20-day channel (101 / 99)
        r[25].high = 102.;                                  // touches 101 -> long at 101 (window of bars 5..24 = 101)
        r[30].open = 98.; r[30].low = 97.; r[30].high = 99.; // gap through the 99 sell stop (channel low of bars 10..29) -> reverse at the open 98
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, 39, &Params::new()).unwrap();
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px), (1., 25, 101.));
        assert_eq!((t[0].exit_i, t[0].exit_px), (30, 98.));
        assert_eq!((t[1].dir, t[1].legs[0].i, t[1].legs[0].px), (-1., 30, 98.));
        assert!(t.last().unwrap().open);
    }
}

// Declared adaptation: an index rule runs on indices and index ETFs only.
pub const ADMISSION_VMMM: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "Ralph Vince showed this 20-day channel breakout on the 1987 OEX index; it runs on the S&P 500 index and index ETFs, as a declared adaptation (the OEX is not held), on the years the vault holds; stocks are not admitted.",
    basis: "Ralph Vince, The Mathematics of Money Management (1992), ch.1 'The Fundamental Equation of Trading', book p.60 (PDF p.42): simple 20-day channel breakout, stop entries, gap entries at the open, always in the market.",
};
