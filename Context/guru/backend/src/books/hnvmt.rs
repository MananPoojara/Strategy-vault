//! Grant Henning, "The Value and Momentum Trader: Dynamic Stock Selection Models to Beat the Market" (Wiley Trading 2009; catalogue row D012178). Book id `hnvmt`.
//! Chapter 4, the technical-momentum selection score (pdf 61-67, 114-115, 121; Table 4.1 and 4.2): screens (price over 5 dollars, average volume over 10,000, 52-week multiple over 2, 3-month gain of 30 percent or more), then one point each
//! for percent lag 3 percent or less, Inv Value 100 or more, 3-month gain above 100 percent and Rank below 1.5 (3 points buy, 4 strong buy, 2 hold, below hold candidates for sale). The Rank column is an Excel RANK of Inv Value across the
//! screened universe (a 50-row range), so the score is a cross-sectional ranking of the whole market's doubled stocks and the single-symbol engine cannot compute it: nothing is Live and `run` returns None (as fqmom, cghms). Lane K3 (16 Dec 2026).
use crate::connors::{claim, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "hnvmt";
const XS: &str = "needs the whole market's stocks screened each day (price over 5 dollars, volume over 10,000, doubled in 52 weeks, up 30 percent in 3 months) because the Rank column is the Excel RANK of Inv Value across that screened list (a 50-row range) divided by the 3-month gain; the vault engine tests one symbol at a time and has no dated all-stock universe";
const NOTE: &str = "[4 counted unstated choices (#339), card not runnable] Printed (pdf 61-67): screens: price over 5 dollars, average daily volume over 10,000 shares, 52-week multiple (price over the 52-week low) over 2, 3-month gain (price minus the 3-month low, over that low, times 100) of at least 30 percent; % Lag = (52-week high minus price) over the high, with 2 cents taken off a price equal to the high; Inv Value = (3 times Mltp) over (2 times % Lag); Rank = (RANK(Inv Value among the list, ascending) times 2 plus 100) over the 3-month gain. Tally: one point each for % Lag at 3 percent or lower, Inv Value 100 or above, 3-month gain above 100 percent, Rank below 1.50; 4 = strong buy, 3 = buy, 2 = hold; hold stocks are kept if already owned, stocks below hold are candidates for sale, not dropped quickly while near the 52-week high (p.41); 10 to 12 stocks; calculated at the close each day. Published: Table 4.1 (1/2008) on ten stocks (TWRT strong buy; QSC and DGLY buy) and the claim of about 20 percent a month in one bull market; no trade list. Unstated, chosen if it is ever run: (1) the rank range (the list rather than a fixed 50 rows); (2) the sale is automatic when the tally falls below 2 (the book leaves it to the trader); (3) a stock leaving the screen is sold; (4) order of filling when more buys than slots. The hybrid chapter 6 and 19 variants need fundamentals; not coded.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "hnvmt_momentum_score", name: "Technical-momentum selection score (screens, lag, Inv Value, 3-month gain, Rank), buy at 3 points", group: "Ch 4 · Stock selection: a technical-momentum system", session: 0,
        dir: "Long/Short", status: Status::NeedsData(XS), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|Screens: price over 5 dollars, average volume over 10,000, 52-week multiple over 2, 3-month gain of at least 30 percent (pdf 61-63)",
            "E|One point each for % Lag at 3 percent or lower, Inv Value = 3 Mltp / (2 % Lag) at 100 or above, 3-month gain above 100 percent, Rank below 1.5; 3 points = buy, 4 = strong buy (pdf 63-65)",
            "X|Stocks that fall below the hold rating (2 points) are candidates for sale (pdf 67)",
        ],
        notes: NOTE, claim: claim("Table 4.1: ten stocks, 1/2008", "n/a", "TWRT strong buy, QSC and DGLY buy; about 20 percent a month in one bull market", "daily", "2008") }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == "hnvmt_momentum_score").then_some(("hnvmt_score", "Henning technical-momentum score", "buy at 3 points")) }
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

#[cfg(test)]
mod tests {
    #[test]
    fn catalogue_is_needsdata_and_owned() {
        for s in &super::catalogue() {
            assert!(s.id.starts_with("hnvmt_") && s.book == super::BOOK);
            assert!(matches!(s.status, crate::connors::Status::NeedsData(_)));
            assert!(super::family_of(s.id).is_some());
        }
    }
}
