//! William J. Bernstein, "The Intelligent Asset Allocator" (McGraw-Hill 2001), the "simpleton's portfolio" of the Preface and Introduction (pdf pp.8-10): one quarter each in US large stocks,
//! US small stocks, foreign stocks and a short-term US bond fund, rebalanced back to equal size at the end of every year. catalogue book D050778 (audit text authors/catalog-1214/text/D050778.txt). Book id `iaa`.
//! A rotation account (books/rotation.rs, SPY calendar): SPY, IWM, EFA, SHY at 25% each. Reference authors/conv-1123/iaa/iaa_ref.py.
use crate::connors::{ParamDef, Params, Status, StrategyDef, Ctx, Trade};

pub const BOOK: &str = "iaa";

const NOTE: &str = "[Declared adaptation, R4 #339/#340/#400; 3 labelled readings; unverified] Rule as printed (Introduction): \"purchase ... index funds one quarter each of U.S. large and small stocks, foreign stocks, and a short-term U.S. bond fund ... At the end of each year, rebalance your accounts so that each of the four parts are again of equal size.\" Labelled: (1) the four index funds are SPY (large), IWM (small), EFA (foreign developed stocks) and SHY (short-term Treasuries), price only; (2) the year-end rebalance is at the last close of each calendar year, closing and reopening all four holdings; (3) the start and every rebalance fill at the close, the start on the first bar where all four exist (EFA from 2001-08, SHY from 2002-07). The book prints no result for this exact mix, so nothing is compared.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "iaa_simpleton", name: "Bernstein simpleton's portfolio: US large, US small, foreign stocks and short bonds, 25% each, rebalanced yearly",
        group: "Simpleton's portfolio", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"a 'simpleton's portfolio' consisting of one quarter each U.S. large stocks, U.S. small stocks, foreign stocks, and U.S. high-quality bonds\" (Preface)",
            "E|\"index funds one quarter each of U.S. large and small stocks, foreign stocks, and a short-term U.S. bond fund\" (Introduction)",
            "X|\"At the end of each year, rebalance your accounts so that each of the four parts are again of equal size.\" (Introduction)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "iaa_simpleton").then_some(("iaa_simpleton", "Bernstein simpleton's portfolio", "four funds 25% each, yearly rebalance"))
}

pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }

pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }
