//! Pritchard, "Trading Flat Base Breakouts", Technical Analysis of Stocks & Commodities, January 2006 (pp.46-49; catalogue row D064259; the catalogued file 017TRES is only the vendor directory, the rule is in the article file 009PRIT). Book id `pbfbb`.
//! Held: the scan is defined on low-volume NASDAQ stocks under $50 and the buy stop sits a fixed 25 cents above the previous high; neither the universe nor unadjusted prices are held, so nothing is Live and `run` returns None. Lane K3 (16 Dec 2026).
use crate::connors::{claim, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "pbfbb";
const WHY: &str = "held: the scan is defined on NASDAQ stocks under $50 whose 63-day average volume is at most 500,000 shares, a population the vault does not hold (the stock baskets are current and former S&P 500 members, quotes to 2020), and the buy stop is a fixed 25 cents above the previous high, a dollar amount that would sit on split-adjusted prices (R4 #166); coding it on S&P 500 names would be a different strategy under the book name";
const NOTE: &str = "[Held, 2 counted unstated choices (#339), card not runnable] Printed (S&C pp.47-48): for NASDAQ stocks, today's close above the maximum close of the previous 60 days, close under $50, close above the open and above yesterday's close, close at least $2, 63-day average volume at most 500,000 shares, today's volume at least 5 times the lowest volume of the last 60 days and at least 3 times yesterday's; place a buy stop for the next day 25 cents above that day's high; after the fill a sell stop 7 percent below the execution price; sell the next day at the market when the 3-day EMA of the close turns down and crosses below the 6-day EMA (Fig. 4 lists three trades: CALM, IPIX, MAGS). Choices if built: (1) all scan hits are traded, the article's ranking by industry group and shares outstanding is omitted; (2) the market-condition and flat-base chart checks are omitted, the EMA exit applies from entry. Nothing is compared and no result is claimed.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "pbfbb_flat_base", name: "Flat base breakout: 60-day close breakout with a volume surge, buy stop at the high plus 25 cents, 7 percent stop, 3/6 EMA exit", group: "Stock breakouts", session: 0,
        dir: "Long", status: Status::NeedsData(WHY), needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|Close above the maximum close of the previous 60 days; volume at least 5 times its 60-day minimum and 3 times yesterday's; close under $50, 63-day average volume at most 500,000 (S&C p.47)",
            "E|Buy stop for the next day 25 cents above the day's high (p.47)",
            "X|Sell stop 7 percent below the fill; sell the next day when the 3-day EMA crosses below the 6-day EMA (p.48)",
        ],
        notes: NOTE, claim: claim("three reported trades, Nov 2003 to Apr 2004", "n/a", "see Fig. 4", "days to weeks", "NASDAQ small caps, 2003-2004") }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == "pbfbb_flat_base").then_some(("pbfbb", "Flat base breakout", "60-day breakout with volume surge")) }
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

#[cfg(test)]
mod tests {
    #[test]
    fn catalogue_is_needsdata_and_owned() {
        for s in &super::catalogue() {
            assert!(s.id.starts_with("pbfbb_") && s.book == super::BOOK);
            assert!(matches!(s.status, crate::connors::Status::NeedsData(_)));
            assert!(super::family_of(s.id).is_some());
        }
    }
}
