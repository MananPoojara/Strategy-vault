//! Harry Browne's Permanent Portfolio, from Bauman (ed.), "Forbidden Knowledge: Information They Don't Want You to Know" (Sovereign Society, 6th ed. 2010), Ch.5 Investments,
//! the Harry Browne interview, printed pp.268-271; catalogue book D016257 (audit text authors/catalog-1214/text/D016257.txt). Book id `fkpp`. Lane K5 (21 Dec 2026).
//! fkpp_permanent_yearly is the same portfolio as described by Mark Tier, "Becoming Rich" (D054986, pdf pp.311-313 = printed pp.296-298, lane K1).
//! A rotation account (books/rotation.rs, SPY calendar): SPY, TLT, GLD and a bill index built from FRED DTB3, 25% each, checked each year end. Reference authors/conv-1214/k5/fkpp/fkpp_ref.py.
use crate::connors::{ParamDef, Params, Status, StrategyDef, Ctx, Trade};

pub const BOOK: &str = "fkpp";

const NOTE: &str = "[Declared adaptation, R4 #339/#340/#400; 4 labelled readings; unverified] Rule as printed (pp.269-271): 25% of the funds in each of stocks (an S&P 500 fund), 25-year Treasury bonds, gold bullion and T-bills; \"at least once a year\" check the values and, if any investment is 35% or more of the portfolio or 15% or less, sell the winners and buy the losers to bring all back to 25%, otherwise do nothing. Unstated choices, numbered one per item (4): (1) the yearly check is at the last close of each calendar year; (2) the 25-year Treasury is TLT (iShares 20+ year Treasury ETF, price only, no coupons; exists from 2002-07); (3) gold bullion is GLD (SPDR Gold Trust, price; exists from 2004-11); (4) the start and every rebalance are filled at the close of the check day (the start: the first bar where all four exist). Declared adaptations, labelled apart and not counted: SPY for the S&P 500 fund (price return, no dividends, as in the other rotation cards); T-bills are a bill index built from the FRED DTB3 3-month rate (100 on the first bar, each bar compounding the print known before the previous close at that rate x calendar days / 360); a rebalance closes and reopens all four holdings, so any trading cost applies to all four. US only: the India legs (a government-bond and a gold series) are not held, so there is no NIFTY run. The book prints about 10% a year since 1970 with three losing years and a worst year of -6.7% in 1981 (pp.269-270); our window (2004-11-18 to 2026-11-13, where the DTB3 series ends) is shorter and price-only, so nothing is compared as a match. A bond-market holiday without a DTB3 print does not stop the run (the bill index carries the last print of the previous eight bars, readiness GAP_FIXED_WINDOW). Faber, Global Asset Allocation (D017647) Ch.5 pp.65-68 describes the same portfolio without a printed rebalance rule or table, so nothing is added from it.";

const NOTE_YEARLY: &str = "[Variant of fkpp_permanent, R4 #567; declared adaptation; unverified] Mark Tier, Becoming Rich (catalogue row D054986), pdf pp.311-313 = printed pp.296-298, describes Browne's Permanent Portfolio with a plain yearly rebalance. Unstated choices, numbered one per item (4): (1) rebalance at the last close of each calendar year; (2) long bonds = TLT, a stand-in for the 30-year or zero-coupon bonds the book advises; (3) start and rebalances fill at that close; (4) the start is the first day all four holdings exist. Declared adaptations, labelled apart and not counted: SPY for the volatile stocks, funds or warrants the book advises; GLD (from 2004-11) for gold; cash is a bill index from FRED DTB3. No stock dividends and no bond coupons are counted. A rebalance closes and reopens all four holdings, so any trading cost is charged on all four (the book puts turnover under about 10% a year). US only. The book prints 9.24% a year for 1970-2002 against 10.07% for the S&P 500; our window (2004-11-18 to 2026-11-13, where the DTB3 series ends) gives about 5.75% a year, and that figure is not comparable with the book's 9.24%.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "fkpp_permanent", name: "Harry Browne Permanent Portfolio: 25% stocks, long bonds, gold and bills, rebalanced when any holding is 35% or more or 15% or less",
        group: "Browne Permanent Portfolio", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["DTB3"], book: BOOK, rules: &[
            "F|\"Simply put 25% of the funds ... into each of the four investments\": stocks (an S&P 500 fund), 25-year Treasury bonds, gold bullion and T-bills (pp.269-270)",
            "E|\"At least once a year you should check the values of the investments\" (p.271)",
            "X|\"If any investment has appreciated to represent 35% or more of the value of the overall portfolio or fallen in value to 15% or less, you should adjust the portfolio by selling enough of the 'winners' and buying enough of the 'losers' to bring the respective percentages back to 25%. Otherwise, you don't need to do anything\" (p.271)"],
        notes: NOTE, claim: None },
    StrategyDef { id: "fkpp_permanent_yearly", name: "Harry Browne Permanent Portfolio: 25% stocks, long bonds, gold and bills, rebalanced every year (Tier)",
        group: "Browne Permanent Portfolio", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["DTB3"], book: BOOK, rules: &[
            "F|25 percent each in stocks, gold, long bonds and cash (Mark Tier, Becoming Rich, pdf pp.311-312 = printed pp.296-297)",
            "E|\"The portfolio only needs to be rebalanced once a year to bring each category back to 25 percent\" (pdf p.312 = printed p.297), whatever the holdings have done",
            "X|No other exit: each holding is kept until the next yearly rebalance (pdf p.312 = printed p.297)"],
        notes: NOTE_YEARLY, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let variant = match id {
        "fkpp_permanent" => "four equal holdings, yearly 35% / 15% check",
        "fkpp_permanent_yearly" => "four equal holdings, rebalanced every year",
        _ => return None,
    };
    Some(("fkpp_permanent", "Browne Permanent Portfolio", variant))
}

pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }

pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }
