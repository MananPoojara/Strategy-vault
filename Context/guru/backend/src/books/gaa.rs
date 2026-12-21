//! The 60/40 benchmark portfolio from Faber, "Global Asset Allocation: A Survey of the World's Top Investment Strategies" (2015, The Idea Farm), Ch.2 "The Benchmark Portfolio: 60/40", printed pp.32-34;
//! catalogue book D017647 (audit text authors/catalog-1214/text/D017647.txt). Book id `gaa`. Lane K1 (22 Dec 2026).
//! A rotation account (books/rotation.rs, SPY calendar): SPY and IEF, 60% / 40%, rebalanced to 60/40 at every month end. Reference authors/conv-1123/gaa/gaa_ref.py.
use crate::connors::{ParamDef, Params, Status, StrategyDef, Ctx, Trade};

pub const BOOK: &str = "gaa";

const NOTE: &str = "[Declared adaptation, R4 #339/#340/#400; 3 labelled readings; unverified] Rule as printed (p.32): \"The portfolio simply invests 60% in stocks (S&P 500) and 40% in 10-year U.S. government bonds\"; the book runs it \"rebalanced monthly\" (stated in prose on p.32; Figure 11 is an image). Unstated choices, numbered one per item (3): (1) the monthly rebalance is made at the last close of each calendar month; (2) the 10-year government bond is IEF (iShares 7-10 year Treasury ETF, price only, no coupons; exists from 2002-07); (3) the start and every rebalance are filled at the close of the day (the start: the first bar where SPY and IEF both exist). Declared adaptations, labelled apart and not counted: SPY for the S&P 500 (price return, no dividends, as in the other rotation cards); a rebalance closes and reopens both holdings, so any trading cost applies to both legs every month. IEF is price only, so the bond leg misses its coupon income (about 2-4% a year in this window) and the account understates the book's total-return 60/40. US only: no India government-bond series is held, so there is no NIFTY run. The book prints the 1913-2013 total-return 60/40 on Global Financial Data indexes (Figure 11-12, a chart without a table); our window (2002-07 on) is price-only and shorter, so nothing is compared as a match.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "gaa_6040", name: "Faber 60/40 benchmark: 60% stocks and 40% 10-year Treasuries, rebalanced monthly",
        group: "60/40 benchmark", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"The portfolio simply invests 60% in stocks (S&P 500) and 40% in 10-year U.S. government bonds\" (p.32)",
            "E|\"the U.S. 60/40 portfolio back to 1913, rebalanced monthly\" (p.32)",
            "X|none printed: the two holdings are kept and brought back to 60/40 at each month end"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "gaa_6040").then_some(("gaa_6040", "Faber 60/40 benchmark", "stocks 60% / bonds 40%, monthly rebalance"))
}

pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }

pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }
