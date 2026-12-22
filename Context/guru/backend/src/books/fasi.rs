//! The naive 60/40 portfolio from Frank Armstrong, "Investment Strategies for the 21st Century" (Brill's Mutual Funds Interactive web book), ch.12 "Building Your Portfolio", printed p.194 (pdf p.194; also p.283: yearly rebalance);
//! catalogue book D057201 (audit text authors/catalog-1214/text/D057201.txt). Book id `fasi`. Lane K1 (22 Dec 2026).
//! A rotation account (books/rotation.rs, SPY calendar): SPY and AGG, 60% / 40%, rebalanced to 60/40 at the last close of every calendar year. Reference authors/conv-1123/fasi/fasi_ref.py.
use crate::connors::{ParamDef, Params, Status, StrategyDef, Ctx, Trade};

pub const BOOK: &str = "fasi";

const NOTE: &str = "[Declared adaptation, R4 #339/#340/#400; 3 labelled readings; unverified] Rule as printed (p.194): \"buy the S&P 500 index for 60 percent and the Lehman Brothers Corp/Government Index for 40 percent. Once a year we could rebalance the funds to account for withdrawals and the natural market value fluctuations.\" Unstated choices, numbered one per item (3): (1) the yearly rebalance is made at the last close of each calendar year (the book says only 'once a year'); (2) the Lehman Corp/Government index is AGG (iShares Core US Aggregate Bond ETF, price only, no coupons; exists from 2003-09, which forces the start); (3) the start and every rebalance are filled at the close of the day (the start: the first bar where SPY and AGG both exist). Declared adaptations, labelled apart and not counted: SPY for the S&P 500 (price return, no dividends); AGG is a broader aggregate index than Lehman Corp/Government, not the same index; withdrawals are not modelled (none stated as an amount); a rebalance closes and reopens both holdings, so any trading cost applies to both legs every year. AGG is price only, so the bond leg misses its coupon income and the account understates a total-return 60/40. US only: no India bond series is held. The book's only result is 'during the five-year period ending December 1993 ... would have outperformed 29 of the largest 30 pensions' (p.194), a 1989-1993 ranking against pension plans that this window cannot reproduce; it is quoted as book-reported, nothing is compared. Distinct from gaa_6040 (Faber: 10-year Treasuries, monthly rebalance).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "fasi_6040", name: "Armstrong naive 60/40: 60% S&P 500 and 40% corporate/government bonds, rebalanced yearly",
        group: "60/40 yearly", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"buy the S&P 500 index for 60 percent and the Lehman Brothers Corp/Government Index for 40 percent\" (p.194)",
            "E|\"Once a year we could rebalance the funds to account for withdrawals and the natural market value fluctuations\" (p.194)",
            "X|none printed: the two holdings are kept and brought back to 60/40 at each year end"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "fasi_6040").then_some(("fasi_6040", "Armstrong naive 60/40", "stocks 60% / bonds 40%, yearly rebalance"))
}

pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }

pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }
