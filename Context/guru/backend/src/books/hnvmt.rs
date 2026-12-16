//! Grant Henning, "The Value and Momentum Trader: Dynamic Stock Selection Models to Beat the Market" (Wiley Trading 2009; catalogue row D012178). Book id `hnvmt`.
//! Chapter 4, the technical-momentum selection score (pdf 61-67, 114-115, 121; Table 4.1 and 4.2): screens (price over 5 dollars, average volume over 10,000, 52-week multiple over 2, 3-month gain of 30 percent or more), then one point each
//! for percent lag 3 percent or less, Inv Value 100 or more, 3-month gain above 100 percent and Rank below 1.5 (3 points buy, 4 strong buy, 2 hold, below hold candidates for sale). The Rank column is an Excel RANK of Inv Value across the
//! screened universe (a 50-row range), so the score is a cross-sectional ranking on the basket engine of books::rotation (hnvmt_momentum_score is in BASKET_IDS; daily screen, US only: 5 dollar and 10,000 share rules, R4 #480).
//! Independent reference: authors/conv-1123/K3/hnvmt_ref.py. Lane K3 (16 Dec 2026).
use crate::connors::{claim, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "hnvmt";
const NOTE: &str = "[Declared adaptation (R4 #340) + 4 counted unstated choices (#339)] Printed (pdf 61-67): screens: price over 5 dollars, average daily volume over 10,000 shares, 52-week multiple (price over the 52-week low) over 2, 3-month gain (price minus the 3-month low, over that low, times 100) of at least 30 percent; % Lag = (52-week high minus price) over the high, with 2 cents taken off a price equal to the high; Inv Value = (3 times Mltp) over (2 times % Lag); Rank = (RANK(Inv Value among the list, order 0 = descending, so the highest Inv Value has rank 1) times 2 plus 100) over the 3-month gain. Tally: one point each for % Lag at 3 percent or lower, Inv Value 100 or above, 3-month gain above 100 percent, Rank below 1.50; 4 = strong buy, 3 = buy, 2 = hold; hold stocks are kept if already owned, stocks below hold are candidates for sale, not dropped quickly while near the 52-week high (p.41); 10 to 12 stocks; calculated at the close each day. Published: Table 4.1 (1/2008) on ten stocks (TWRT strong buy; QSC and DGLY buy); no trade list. Unstated choices: (1) the rank range is the whole screened list of the day (the book's 50-row spreadsheet range is a spreadsheet limit); (2) the sale is automatic at the next open when the tally falls below 2 points (the book leaves it to the trader); (3) a stock that leaves the screen is sold; (4) when more stocks reach 3 points than there are free slots, the lowest Rank is bought first (ticker breaks ties). Declared adaptations: the screened list is every stock ever in the S&P 500 with prices (the all-market screen is not held; membership dates unknown), SPY calendar; the 3-month and 52-week windows are 63 and 252 trading days of the stock's own closes (the 52-week high and low are closing prices); average volume is the 63-day mean of the shares traded and a stock without a volume on every one of the 63 days is not screened; the 5 dollar test, Mltp, the 52-week and 3-month extremes all use the vault close, which is split-adjusted (stricter than the book on old dates for the 5 dollar test), not an unadjusted price; at most 12 stocks (the book's 10 to 12) at an equal 1/12 of the account each, the rest in cash earning nothing; decided at each close, filled at the next open; no costs; the printed Table 4.1 figures (ten stocks, 1/2008) are a snapshot and are not compared. The hybrid chapter 6 and 19 variants need fundamentals; not coded. A held stock that has no bar on a day (not on the calendar or no longer listed) falls off the screen and is sold at the next open with the reason left the screen.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "hnvmt_momentum_score", name: "Technical-momentum selection score (screens, lag, Inv Value, 3-month gain, Rank), buy at 3 points", group: "Ch 4 · Stock selection: a technical-momentum system", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|Screens: price over 5 dollars, average volume over 10,000, 52-week multiple over 2, 3-month gain of at least 30 percent (pdf 61-63)",
            "E|One point each for % Lag at 3 percent or lower, Inv Value = 3 Mltp / (2 % Lag) at 100 or above, 3-month gain above 100 percent, Rank below 1.5; 3 points = buy, 4 = strong buy (pdf 63-65)",
            "X|Stocks that fall below the hold rating (2 points) are candidates for sale (pdf 67)",
        ],
        notes: NOTE, claim: claim("Table 4.1: ten stocks, 1/2008", "n/a", "TWRT strong buy, QSC and DGLY buy (illustration, no trade list)", "daily", "2008") }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == "hnvmt_momentum_score").then_some(("hnvmt_score", "Henning technical-momentum score", "buy at 3 points")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == "hnvmt_momentum_score").then(|| vec![
        ParamDef { key: "slots", label: "Most stocks held, equal weight (the book's 10 to 12)", def: 12., min: 10., max: 12., step: 1. },
        ParamDef { key: "members", label: "Universe: 0 = every stock ever in the S&P 500 (default), 1 = today's members only (survivorship bias)", def: 0., min: 0., max: 1., step: 1. }])
}
/// The basket account runs hnvmt_momentum_score (books::rotation::basket_account); there is no single-instrument run.
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

#[cfg(test)]
mod tests {
    #[test]
    fn catalogue_is_live_and_owned() {
        for s in &super::catalogue() {
            assert!(s.id.starts_with("hnvmt_") && s.book == super::BOOK);
            assert!(matches!(s.status, crate::connors::Status::Live));
            assert!(super::family_of(s.id).is_some());
        }
    }
}
