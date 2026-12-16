//! Zerodha Varsity, "Module 10: Trading Systems" (146 pp.; the pair trading chapters) (catalogue row D000735). Book id `zvts`.
//! Held (NotTestable, R4 #487b): the book's own pairs use stocks the vault does not hold, so running it means a screen over other pairs with 5 unstated readings (more than the 4 allowed), see WHY; `run` returns None. Lane K3 (17 Dec 2026).
use crate::connors::{claim, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "zvts";
const WHY: &str = "held, not a data gap: the vault does hold the Nifty 50 bank stocks (HDFC Bank, ICICI Bank, Kotak, Axis, SBI), but the book's pairs (Kotak-PNB, HDFC-PNB, Yes Bank-South Indian Bank, Tata Motors-DVR) use stocks it does not hold, so the card would be run on different pairs found by a screen; that needs 5 unstated readings (R4 #339 allows 4): (1) which stocks are screened and how often the pair list is refreshed (the author refreshes it every 15-20 days by hand), (2) the ADF test form (constant or trend, lag choice, p-value table) behind the 0.05 filter, (3) the regression window and how often it is refitted, (4) which stock is Y (the book picks by the lower error ratio of the intercept), (5) the fill price and day after a trigger (the author traded the next morning, at a worse rate); plus a two-leg spread runner on NSE stocks (#480)";
const NOTE: &str = "[Held, 5 counted unstated choices (#339), card not runnable] Printed (pair trading chapters): regress Y on X over a trailing window of about 200 trading days (log or closing prices, the dependent leg chosen by the lower intercept to error ratio); keep the pair only if the ADF test of the residual gives a p-value of 0.05 or lower; each day the trigger is the residual divided by its standard error: go long the pair (buy Y, sell X) at -2.5 and short at +2.5 (\"2 SD, I generally prefer 2.5 SD or thereabouts\"), stop at -3 or +3, target at -1 or +1. The module also sketches a delta-hedged volatility trade, calendar spreads and a ranked momentum portfolio of 10 stocks, each explicitly not the only way, and is not coded. Published: a data sheet of intercept, beta, ADF, standard error and sigma per pair, no trade list. Unstated (5): (1) the screened universe and the pair-list refresh cadence; (2) the ADF test form and lag; (3) the regression window and refit cadence; (4) which stock is Y; (5) the fill day and price after a trigger. The vault holds the Nifty 50 bank stocks but not the book's PNB, Yes Bank or South Indian Bank pairs, so it is not a data gap: five readings exceed the four allowed (R4 #339), and a two-leg spread runner on NSE stocks is also missing. K1 recorded this as rules_not_coded.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "zvts_pairs_zscore", name: "Varsity pair trading: regress two stocks, trade the residual z-score at plus or minus 2.5, stop at 3, target at 1", group: "Pair trading", session: 0,
        dir: "Long/Short", status: Status::NotTestable(WHY), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|Regress Y on X over about 200 days; keep the pair if the residual ADF p-value is 0.05 or lower",
            "E|Daily residual over its standard error: long the pair at -2.5, short at +2.5",
            "X|Stop at -3 or +3, target at -1 or +1",
        ],
        notes: NOTE, claim: claim("data sheet only", "n/a", "no trade list", "days", "NSE stocks") }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == "zvts_pairs_zscore").then_some(("zvts", "Varsity pair trading", "residual z-score 2.5")) }
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

#[cfg(test)]
mod tests {
    #[test]
    fn catalogue_is_nottestable_and_owned() {
        for s in &super::catalogue() {
            assert!(s.id.starts_with("zvts_") && s.book == super::BOOK);
            assert!(matches!(s.status, crate::connors::Status::NotTestable(_)));
            assert!(super::family_of(s.id).is_some());
        }
    }
}
