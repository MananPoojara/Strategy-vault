//! Gary Antonacci, "Dual Momentum Investing" (McGraw-Hill 2014). Book id `gadm`.
//! Source copy: Books/Gary Antonacci/Gary Antonacci - Dual Momentum Investing ... (2014) (1).epub. Printed page refs
//! from the epub page anchors. Transcription: library/gadm/.
//! Every model switches monthly between total-return indices and needs Treasury bills and/or a bond index, which the
//! vault does not hold. No proxies are used (S&P price index without T-bills/bonds would not be the book's rule), so
//! most entries are NeedsData or NotTestable and `run` returns None. Lane K5 (15 Dec 2026, R4 #340): gadm_gem and gadm_abs_sp500 run as ETF rotations (books/rotation.rs) now that SPY, EFA, AGG and FRED DTB3 are held.
use crate::connors::{ParamDef, Params, Status, StrategyDef, Ctx, Trade};

pub const BOOK: &str = "gadm";

const TB_AGG: &str = "Needs monthly total returns of 90-day US Treasury bills and the Barclays US Aggregate index (investment-grade fixed income) (plus S&P 500 total return); not in the vault (it has only price OHLC for SPX/SPY and no T-bill or fixed-income series).";
const ACWI: &str = "Needs monthly total returns of MSCI ACWI ex-U.S. (MSCI World ex-US before 1988), S&P 500, 90-day US Treasury bills and the Barclays US Aggregate index (investment-grade fixed income); these series are not in the vault (it has S&P price OHLC only).";

/// Lane K4 (17 Dec 2026, lead order 03:51, D039034): the three ETF-rotation cards added to gadm_gem / gadm_abs_sp500.
const ROT_NOTE_REL: &str = "[Declared adaptation, R4 #339/#340/#400; 3 labelled readings; unverified] The same ETF stand-ins as GEM (SPY for the S&P 500, EFA for ACWI ex-U.S., AGG for the aggregate bond index, FRED DTB3 for the bill; price returns; account from 2003-09). Decisions are taken at the month-end close and filled at the open of the second trading day of the next month (R4 #372). Table 8.3 p.98 relative momentum: the stronger of the S&P 500 and ACWI ex-U.S. over the preceding 12 months is held (printed); ACWI is read as its two components SPY and EFA, so the card holds the better 12-month return of the two and is always invested. Counted readings: (1) the 12-month window ends as in GEM (a); (2) month-end decision with a second-trading-day open fill (c); (3) a missing month is skipped (d). Printed result for comparison only (1974-2013 total-return indexes): +556 bp a year over ACWI (p.98); nothing is compared.";
const APPB_NOTE: &str = "[Declared adaptation, R4 #339/#340/#400; 4 labelled readings; unverified] Appendix B single asset: hold the chosen asset while its 12-month return beats U.S. Treasury bills over the same 12 months, else hold bills; reviewed monthly (p.148-149). Setting: SPY for MSCI US, EFA for MSCI EAFE, GLD for gold. EFA's signal uses dividend-adjusted closes, SPY's and GLD's use price only; the account is price only plus DTB3 interest while out (no dividends). Each run starts at the chosen asset's first 12-month signal (SPY 1994-01, EFA 2002-08, GLD 2005-11). The SPY setting has the same timing as gadm_abs_sp500 (Table 8.1), which holds AGG instead of bills. The book's Treasury, credit, high-yield, REIT and GSCI series are not offered: their income is most of the return and no total-return series of them is held. The book deducts 20 bp per switch (set cost to 10 bp a side). Unstated choices, numbered one per item (4): (1) the 12 months run from the last close of the month 12 months earlier to the last close of this month; (2) the bill return is the compounded product of 12 monthly returns, each the DTB3 print of the last business day before that month end divided by 12; (3) decided at the month-end close, filled at the open of the second trading day of the next month; (4) a month with a missing value is skipped and the earlier holding stays. Printed 1974-2012 (Table B.2, total-return indexes, not reproducible here): MSCI US 12.26% a year with a 22.90% maximum month-end drawdown (11.62% and 50.65% without the rule), EAFE 10.39% / 25.14% (11.56% / 56.40%), gold 13.68% / 24.78% (9.44% / 61.78%). SPY calendar (rotation account).";
const ROT_NOTE_MA10: &str = "[Declared adaptation, R4 #339/#340/#400; 3 labelled readings; unverified] The same ETF stand-ins as GEM (SPY for the S&P 500, EFA for ACWI ex-U.S., AGG for the aggregate bond index, FRED DTB3 for the bill; price returns; account from 2003-09). Decisions are taken at the month-end close and filled at the open of the second trading day of the next month (R4 #372). Table 9.1 p.122: the S&P 500 is held while its price is above its 10-month moving average, else the U.S. aggregate bond index. Counted readings: (1) the average is the simple mean of the last ten month-end closes, the current one included; (2) month-end decision with a second-trading-day open fill (c); (3) a month with a missing price is skipped (d). No bill series is used. Printed result for comparison only: 74% of the time in stocks, 49 trades (p.122); nothing is compared.";
const ROT_NOTE_ABS_ACWI: &str = "[Declared adaptation, R4 #339/#340/#400; HELD, 5 counted readings; unverified] The same ETF stand-ins as GEM (SPY for the S&P 500, EFA for ACWI ex-U.S., AGG for the aggregate bond index, FRED DTB3 for the bill; price returns; account from 2003-09). Decisions are taken at the month-end close and filled at the open of the second trading day of the next month (R4 #372). Table 8.3 p.98 absolute momentum applied to ACWI. Counted readings: the four shared GEM readings (a) the 12 months run from the last close of the month 12 months earlier to the last close of this month; (b) the bill return over the 12 months is the compounded product of 12 monthly DTB3 prints (last business day before each month end) divided by 12; (c) month-end decision, fill at the open of the second trading day; (d) a month with a missing price or bill value is skipped and the earlier holding stays the same and (5) ACWI is read as half SPY and half EFA (the book gives no weights). Five is over four (R4 #400, REV-1217f), so the card is held: code and independent reference kept, no result published. Printed result +381 bp a year (pp.98-99) is not compared.";

const ROT_NOTE: &str = "[Declared adaptation, R4 #339/#340/#400; 4 labelled readings; unverified] Antonacci monthly rule: compare the past 12 months, hold the stronger of the S&P 500 and (GEM only) ACWI ex-U.S. if it also beats U.S. Treasury bills over the same 12 months, else the U.S. Aggregate bond index; repeated every month (GEM p.101, Table 8.1 p.95). Printed result for comparison: GEM 1974-2013 41% S&P 500, 29% ACWI ex-U.S., 30% aggregate bonds, 1.35 switches a year, 17.43% a year (p.102-103); the book's total-return indexes and window differ, nothing is compared. Unstated choices, numbered one per item (R4 #400; 4): (1) the 12 months run from the last close of the month 12 months earlier to the last close of this month; (2) the bill return over the 12 months is the compounded product of 12 monthly returns, each the DTB3 print of the last business day before that month end (within six earlier bars; R4 #372, published by the decision date) divided by 12; (3) the decision is made at the month-end close and filled at the open of the second trading day of the next month (the book gives no fill price; R4 #372) and held until the next month's decision; (4) a month with a missing price or bill value is skipped and the earlier holding stays. Declared adaptations, labelled apart and not counted: SPY for the S&P 500, EFA (MSCI EAFE, developed ex-U.S.) for ACWI ex-U.S., AGG for the Barclays Aggregate, FRED DTB3 (3-month bill, secondary market) for the 90-day bill, price returns for total returns (the vault holds no dividend-adjusted series); the account starts when AGG exists (2003-09) and 12 months of history are present. SPY calendar only (rotation account).";
macro_rules! nd {
    ($id:expr, $name:expr, $group:expr, $status:expr, $rules:expr, $notes:expr) => {
        StrategyDef { id: $id, name: $name, group: $group, session: 0, dir: "Long", status: $status, needs_volume: false,
            needs_vix: false, needs_series: if $id == "gadm_appb_abs" { &["DTB3", "ADJ_EFA"] } else if matches!($id, "gadm_gem" | "gadm_abs_sp500" | "gadm_abs_acwi") { &["DTB3"] } else { &[] }, book: BOOK, rules: $rules, notes: $notes, claim: None }
    };
}

pub fn catalogue() -> Vec<StrategyDef> {
    vec![
        nd!("gadm_gem", "Global Equities Momentum (GEM)", "Ch. 8 · Global Equities Momentum", Status::Live,
            &["F|\"We first compare the S&P 500 to the ACWI ex-U.S. over the past year and select whichever one has performed better\" (p.101)",
              "E|\"We then check to see if our selected index has done better than U.S. Treasury bills. If it has, we invest in that index\" (p.101)",
              "X|\"If it has not, we invest instead in U.S. aggregate bonds. We repeat this procedure every month\" (p.101)",
              "F|Look-back 12 months, no skip month (p.94-95); \"Its only parameter is a 12-month look-back period\" (p.112)"],
            ROT_NOTE),
        nd!("gadm_abs_sp500", "S&P 500 absolute momentum (Table 8.1)", "Ch. 8 · Applied absolute momentum", Status::Live,
            &["E|\"if the S&P 500 shows a positive excess return (return less the Treasury bill rate) during the past 12 months, we stay invested in it\" (p.95)",
              "X|\"If the prior 12-month excess return of the S&P 500 is negative, we exit the S&P 500 Index and hold the Barclays U.S. Aggregate Bond Index instead. We stay in aggregate bonds until the excess return of the S&P 500 is again positive\" (p.95)"],
            ROT_NOTE),
        nd!("gadm_rel_acwi", "ACWI relative momentum (Table 8.3)", "Ch. 8 · Relative vs absolute momentum", Status::Live,
            &["E|\"We apply relative momentum to ACWI by selecting the stronger of its two components [S&P 500, ACWI ex-U.S.] based on their relative performance over the preceding 12 months\" (p.98)", "X|Re-evaluated monthly (p.98)"],
            ROT_NOTE_REL),
        nd!("gadm_abs_acwi", "ACWI absolute momentum (Table 8.3)", "Ch. 8 · Relative vs absolute momentum", Status::NotTestable("Withheld (R4 #400 / #484): five counted readings (the four shared GEM readings and ACWI read as half SPY and half EFA); the code and the independent reference are kept, no result is published"),
            &["E|\"apply absolute momentum to ACWI by switching between it and the Barclays U.S. Aggregate Bond Index based on whether the excess return of the S&P 500 has been positive or negative during the past 12 months\" (p.98)",
              "X|When that excess return is negative the position moves from ACWI to the U.S. Aggregate Bond Index, re-evaluated monthly (p.98)"],
            ROT_NOTE_ABS_ACWI),
        nd!("gadm_ma10_sp500", "S&P 500 10-month moving average, bonds when out (Table 9.1)", "Ch. 9 · Trend following with moving averages", Status::Live,
            &["E|\"one holds a long position when the price is above its 10-month moving average and exits the position when the price falls below\" (p.122, Faber's rule as tested)",
              "X|\"When not invested in stocks, all three strategies are in U.S. aggregate bonds\" (p.122)"],
            ROT_NOTE_MA10),
        nd!("gadm_abs_r1000", "Russell 1000 absolute momentum (Table 9.2)", "Ch. 9 · Relative momentum revisited", Status::NeedsData(
            "Russell 1000 and US Aggregate total returns are not held (T-bill rates are)"),
            &["E|\"12-month absolute momentum (with aggregate bonds as a safe harbor) applied to the Russell 1000 Index\" (p.124)"], ""),
        nd!("gadm_gbm", "Global Balanced Momentum (GBM)", "Ch. 9 · Global Balanced Momentum", Status::NotTestable(
            "proprietary model: the dual-momentum selection among the four fixed-income alternatives (how many are held, how T-bills compare) is not specified; also needs fixed-income index data that is not in the vault"),
            &["F|\"70% allocated to the same equities holdings as GEM, but its fixed-income holdings, including a permanent 30% allocation to fixed income, are selected from the previous list of fixed-income alternatives using dual momentum\" (p.129)",
              "F|Fixed-income alternatives: Barclays US Long Treasury, BofA ML Global Government, BofA ML US Cash Pay High Yield, 90-day T-bills (p.129)"],
            "Called proprietary by the author (p.129). Table 9.4 is an image."),
        nd!("gadm_dmsr", "Dual Momentum Sector Rotation (DMSR)", "Ch. 9 · Dual Momentum Sector Rotation", Status::NotTestable(
            "the number of 'top-performing sectors' held is never stated (proprietary); also needs the 11 Morningstar US sector indices and the aggregate fixed-income index"),
            &["E|\"We can select an equally weighted basket of the top-performing sectors using relative strength momentum\" (p.131)",
              "X|\"When the U.S. stock market is in a downtrend, according to absolute momentum, DMSR moves all of its assets into the Barclays Capital U.S. Aggregate Bond Index\" (p.131)"],
            "1993-2013, Table 9.5 (image)."),
        nd!("gadm_appb_abs", "Absolute momentum, single asset vs T-bills (Appendix B)", "Appendix B · Absolute momentum", Status::Live,
            &["E|\"absolute momentum as being positive when the excess return (asset return less the Treasury bill return) over the formation (look-back) period is positive. We hold a long position in our selected assets during these times\" (p.148)",
              "X|\"When absolute momentum turns negative ... exit the asset and switch into 90-day U.S. Treasury bills until absolute momentum again becomes positive\" (p.148)",
              "F|\"We reevaluate and adjust positions monthly\"; 12-month formation period; 20 bp per switch (p.148-149)"],
            APPB_NOTE),
        nd!("gadm_appb_portfolios", "60/40 and parity portfolios with absolute momentum (Appendix B)", "Appendix B · Absolute momentum", Status::NeedsData(
            "Needs total returns (income included) of long US Treasuries, US credit bonds and REITs; only price files are held for those (T-bills and gold are held; stock prices only, without dividends)."),
            &["F|60/40 MSCI US / US Treasury, or equal-weight MSCI US, long Treasury, REITs, credit bonds, gold (p.157-161)", "E|12-month absolute momentum applied to each asset (p.157-161)"], ""),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let f = |v| Some(("gadm", "Dual Momentum (Antonacci)", v));
    match id {
        "gadm_gem" => f("GEM"),
        "gadm_abs_sp500" => f("S&P 500 absolute momentum"),
        "gadm_rel_acwi" => f("ACWI relative momentum"),
        "gadm_abs_acwi" => f("ACWI absolute momentum"),
        "gadm_ma10_sp500" => f("10-month MA"),
        "gadm_abs_r1000" => f("Russell 1000 absolute momentum"),
        "gadm_gbm" => f("GBM · not testable"),
        "gadm_dmsr" => f("DMSR · not testable"),
        "gadm_appb_abs" => f("Appendix B single asset"),
        "gadm_appb_portfolios" => f("Appendix B portfolios"),
        _ => None,
    }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == "gadm_appb_abs").then(|| vec![ParamDef { key: "asset", label: "Asset: 0 = SPY (MSCI US), 1 = EFA (MSCI EAFE), 2 = GLD (gold)", def: 0., min: 0., max: 2., step: 1. }])
}

pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> {
    None
}
