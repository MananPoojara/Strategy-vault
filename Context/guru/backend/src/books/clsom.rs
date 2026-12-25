//! Andreas F. Clenow, "Stocks on the Move: Beating the Market with Hedge Fund Momentum Strategies" (2015; catalogue row D012934). Book id `clsom`.
//! Chapter 10 "The Exact Trading Rules" (pdf 82-84, flow chart Figure 10 1) with the ranking of ch.7 (p.68) and the ATR sizing of ch.8 (p.73): a weekly (Wednesday) momentum portfolio of S&P 500 stocks, run on the basket engine of
//! books::rotation (clsom_stocks_on_the_move is in BASKET_IDS; US only, SPY carries the calendar). Independent reference: authors/conv-1123/K3/clsom_ref.py. Lane K3 (17 Dec 2026, audit order D012934).
use crate::connors::{claim, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "clsom";
const WHY: &str = "withheld (R4 #484, #491, REV-1217h): the rule needs five unstated readings, over the limit of four: (1) fill at the next open with sizing at the Wednesday close, (2) whether buys are made every Wednesday (text, pdf 82-83) or only after the every-second-Wednesday gate (flow chart, pdf 84), (3) the definition of a 15 percent gap, (4) whether the last purchase of a Wednesday takes the cash left, and (5) the threshold for a significant size deviation at the every-second-Wednesday rebalance (printed without a number). The rule is coded and checked against an independent reference, but a run without the printed rebalance departs from the print, so no result is published.";
const NOTE: &str = "[WITHHELD under R4 #484/#491 (REV-1217h): 5 counted unstated readings; the card is coded and checked but not published] [Declared adaptations (R4 #340) + 5 counted unstated choices (#339)] Printed (pdf 82-84, p.68, p.73): trade only on Wednesdays; rank the S&P 500 stocks by the annualised exponential-regression slope of the last 90 days (exp of the daily slope to the power 250, less 1) times R squared of the same regression; a stock below its 100-day moving average or with a move over 15 percent in the past 90 days is disqualified; position size = AccountValue x 0.001 / ATR20 (ATR = simple average of 20 true ranges, p.73); new positions only while the S&P 500 index is above its 200-day moving average; buy from the top of the list (flow chart: Top 100 = 20 percent of 500) until the cash is used; every Wednesday sell a stock that is no longer in the top 20 percent, is below its 100-day average, had a 15 percent gap, or left the index. Counted unstated choices: (1) fill: the rules are calculated on the Wednesday close and filled at the next bar's open, the position being sized at the Wednesday close as a share of the account; (2) buys are made every Wednesday as the text says (pdf 82-83), although the flow chart (pdf 84) puts them after the every-second-Wednesday gate; (3) a gap is any close-to-close move of more than 15 percent, up or down, among the last 90 daily changes; (4) the last purchase of a Wednesday takes whatever cash is left instead of being skipped; (5) how large a deviation of a position's size from its target is 'significant' enough to be reset at the every-second-Wednesday rebalance (the book prints the rebalance and says 'if the difference is minor, there's no need to rebalance' without a threshold, pdf 82). Declared adaptations: the S&P 500 index is not a stock, so SPY carries the calendar and its 200-day average is the index filter; membership is every stock ever in the S&P 500 with prices (p.members = 1: today's members only, survivorship bias, labelled); a stock whose price file ends has left the index and is sold at its last close; the printed every-second-Wednesday rebalance of position sizes is NOT coded in the run that was checked (a position kept its entry size), which is a departure from the print (R4 #486a), so no result of that run is published; coding it needs the fifth reading above, which puts the card over the limit of four. No costs, cash earns nothing. A week without a Wednesday bar has no trading.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "clsom_stocks_on_the_move", name: "Stocks on the Move: weekly S&P 500 momentum portfolio (regression slope x R2, ATR sizing, 200-day index filter)", group: "Ch 10 · The complete momentum strategy", session: 0,
        dir: "Long", status: Status::NotTestable(WHY), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|Wednesdays only; rank S&P 500 stocks by annualised 90-day exponential-regression slope x R squared; disqualify below the 100-day average or with a move over 15 percent in 90 days (pdf 68, 82)",
            "E|Buy from the top 100 of the list while the S&P 500 is above its 200-day average, each sized AccountValue x 0.001 / ATR20, until the cash is used (pdf 82-84)",
            "X|Each Wednesday sell a stock outside the top 100, below its 100-day average, with a 15 percent gap, or that left the index (pdf 82)",
        ],
        notes: NOTE, claim: claim("Ch.13: annualised return since 1999 of 24.3 percent after 2 years, 14.8 percent to 2005, 12.3 percent to 2014 (book data, point-in-time S&P 500 members)", "n/a", "see the gate row", "daily", "1999-2014") }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == "clsom_stocks_on_the_move").then_some(("clsom_momentum", "Clenow weekly momentum portfolio", "Wednesday ranking")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == "clsom_stocks_on_the_move").then(|| vec![
        ParamDef { key: "top", label: "Ranks bought and kept (the book's top 20 percent of 500)", def: 100., min: 20., max: 250., step: 10. },
        ParamDef { key: "members", label: "Universe: 0 = every stock ever in the S&P 500 (default), 1 = today's members only (survivorship bias)", def: 0., min: 0., max: 1., step: 1. }])
}
/// The basket account runs clsom_stocks_on_the_move (books::rotation::basket_account); there is no single-instrument run.
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

#[cfg(test)]
mod tests {
    #[test]
    fn catalogue_is_withheld_and_owned() {
        for s in &super::catalogue() {
            assert!(s.id.starts_with("clsom_") && s.book == super::BOOK);
            assert!(matches!(s.status, crate::connors::Status::NotTestable(_)));
            assert!(super::family_of(s.id).is_some());
        }
    }
}
