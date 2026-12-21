//! Martin D. Weiss, "The Ultimate Safe Money Guide" (Wiley 2002), Ch.5 Approach 3 "Eliminate the Volatile Funds in Your 401(k), Then Rotate among the Others", printed pp.83-85 (PDF pp.99-101);
//! catalogue book D044366 (audit text authors/catalog-1214/text/D044366.txt). Book id `mwusmg`. Lane K2 (21 Dec 2026). Approach 4 (pp.102-107) is not coded here.
//! A rotation account (books/rotation.rs, SPY calendar): the book's fund menu is unspecified, so six US ETFs and a DTB3 bill index stand in for it (declared adaptation, R4 #340). Reference authors/catalog-1214/K2w/mwusmg_ref.py.
use crate::connors::{ParamDef, Params, Status, StrategyDef, Ctx, Trade};

pub const BOOK: &str = "mwusmg";

const NOTE: &str = "[Declared adaptation, R4 #339/#340; 4 labelled readings; unverified] Rule as printed (pp.83-85): from the funds in your 401(k), drop those with a beta above 1.5 (Morningstar, done once a year); keep those trading above their 50-day simple moving average; rank the rest by the trailing 1-month return and put 100% in the best; each weekend repeat: hold while it is number 1 or 2, sell when it falls to number 3 or lower, sell on a loss of more than 5% from the purchase to the most recent Friday close, then buy the new number 1. Declared adaptation: the menu is not printed (a balanced, growth, small-cap, bond, international and index fund plus a money market fund are listed as typical, p.83), so SPY (index), QQQ (growth), IWM (small cap), EFA (international), AGG (bond) and a money-market stand-in are the menu; price-only ETF closes, no dividends, no fees. The book prints no result for this approach, so nothing is compared. Four unstated details, numbered: (1) beta = daily-return beta against SPY over the last 756 trading days (3 years, Morningstar's MPT window), measured at each calendar year's last close and used for the next year (the book says once a year), a fund is kept when beta <= 1.5, and the account starts once every fund has its 756-day beta window (2007-01, AGG starts 2003-09); a held fund that leaves the list (below its 50-day SMA or beta above 1.5) is sold per Step 3 'set it aside' (literal reading, not counted); (2) the trailing 1-month return is 21 trading days; (3) the weekend repeat uses the week's last trading close for the 50-day average, the 1-month return and the 5% test, and every buy or sell is filled at the next trading day's open (the Monday); the 5% is measured from that fill price; (4) the money market fund is a bill index built from FRED DTB3 (100 on the first bar, compounding the print known before the previous close, actual/360), treated like any other menu fund: it is ranked and tested like the rest, so it is bought when no stock or bond fund is above its 50-day average with a higher 1-month return. Reading, not counted as unstated: a fund sold on the 5% rule that is still number 1 is bought again (\"check to see which fund is the new number 1, and buy it\"); in the run this happens once (IWM, 2020-06-15), so it moves no other trade.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "mwusmg_401k_rotation", name: "401(k) rotation: drop funds with beta above 1.5, keep those above the 50-day average, hold the best 1-month fund, sell at rank 3 or a 5% loss",
        group: "Ch.5 · Approach 3: 401(k) rotation", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["DTB3"], book: BOOK, rules: &[
            "F|\"Get from your HR or benefits manager the names and ticker symbols of all the mutual funds that are available to you in your 401(k).\" (Step 1, p.99); declared stand-in menu: SPY, QQQ, IWM, EFA, AGG and a DTB3 bill index",
            "F|\"If the beta of the fund is greater than 1.5, forget it ... If it is 1.5 or less, put it on your list of buy candidates.\" \"Steps 1 and 2 only have to be done once a year.\" (Step 2, p.100)",
            "F|\"Is my fund ... now trading above the SMA?\" \"Simple Moving Average ... 50\"; if it is not, set it aside (Step 3, p.100)",
            "E|\"Pick out the fund with the best performance over the last month\" (1-month trailing return); \"Rank your funds, from the highest return to the lowest, investing 100 percent of your money in the fund with the highest return.\" (Steps 4-5, p.101)",
            "X|\"Next weekend, repeat steps 3 through 5. As long as that fund stays in the number 1 or number 2 position, hold. As soon as that fund falls to number 3 or lower, sell. If you have a loss of more than 5 percent in the fund from the time you bought to the most recent Friday close, sell. Then ... check to see which fund is the new number 1, and buy it.\" (Step 6, p.101)",
            "F|[Read, B] Beta vs SPY over 756 trading days at each year end; 1 month = 21 trading days; decisions on the week's last close, fills at the next open; money market = DTB3 bill index ranked like any fund.",
        ],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "mwusmg_401k_rotation").then_some(("mwusmg_401k_rotation", "Weiss 401(k) rotation", "beta, 50-day average, 1-month rank"))
}

pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }

pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }
