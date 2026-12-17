//! Richard Smitten, 'Trade Like Jesse Livermore' (Wiley 2005), Ch.11 'Livermore Secret Market Key' (printed pp.169-177 and the worksheets pp.178-209; PDF pp.187-222): the six-column
//! record of Natural Rally / Natural Reaction / Secondary Rally / Secondary Reaction / Upward Trend / Downward Trend with a six-point (stocks above about $30) swing, a three-point pivotal-point
//! confirmation and a twelve-point Key Price of two stocks. Book id `smljl`. Lane K3 (catalogue-1214, D001119, TA category 17 Dec 2026).
//! WITHHELD, not coded: the rule needs six unstated readings (list in WHY), over the limit of four (R4 #339, #491). No result is published.
use crate::connors::{claim, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "smljl";
const ID: &str = "smljl_market_key";

const WHY: &str = "withheld (R4 #339, #491, K3 17 Dec 2026): the printed Market Key (pp.170-177) is a six-column record with printed transitions (Explanatory Rules 1-10), but the book gives no trading order and needs six unstated readings, over the limit of four: (1) which price is recorded each day (the text says 'the extreme price made any day' and 'prices registered in the day's trading', the worksheets list one price a day, not whether it is the close, the high or the low); (2) how exactly 'approximately six points' and 'three or more points' are applied (a move of 5 1/8 points counts when its pair moved 7, so the single-stock six is not exact); (3) what the trade is: Rule 9 says 'you may be given a signal to buy near that point', the worksheets say 'became a buy at 43' by Rule 10, and no sell, stop or exit order is printed; (4) the fill: at the pivotal point plus three, at the close or at the next open; (5) the starting state of the six columns on the first day; (6) the Key Price (Rule 7: twelve points on the combined movement of two stocks of a group, the book's example is U.S. Steel with Bethlehem Steel) needs a chosen pair, and the book says a single stock must not be taken to change the group's trend, so a single-stock run departs from the print. The rule is not coded; a Kramer TradeStation coding of the same six columns is the card jlmms, which carries its own readings.";
const NOTE: &str = "Printed rules (Explanatory Rules 1-10, PDF pp.191-195): record prices in six columns; a rally or reaction of approximately six points from the last recorded price (stocks above about $30; twelve for the Key Price of two stocks) starts the Natural Rally or Natural Reaction column; the last price of the Upward or Downward Trend column becomes a Pivotal Point; a price three points (six for the Key Price) beyond the Pivotal Point resumes the trend, and a reaction of three points or more through it ends the trend. Withheld: see the reasons; no result is published.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Livermore Secret Market Key (six columns, 6 and 3 point rules)", group: "Livermore · Market Key", session: 0,
        dir: "Long/Short", status: Status::NotTestable(WHY), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"a stock selling around $30.00 or higher would have to rally or react from an extreme point to the extent of approximately six points before I could recognize that a Natural Rally or Natural Reaction was in the making\" (p.171)",
            "E|\"(5)(a) When recording in the Natural Rally column and a price is reached that is three or more points above the last price recorded in the Natural Rally column (with black lines underneath), then that price should be entered ... in the Upward Trend column.\" (p.174)",
            "E|\"(5)(b) ... three or more points below the last price recorded in the Natural Reaction column ... entered ... in the Downward Trend column.\" (p.174)",
            "X|\"(10)(b) If the stock fails to do this and in a reaction sells three points or more below the last Pivotal Point ... it would indicate that the Upward Trend in the stock is over.\" (p.176)",
            "F|\"(7) The same rules apply when recording the Key Price - except that you use twelve points as a basis instead of six points used in individual stocks.\" (p.176)"],
        notes: NOTE, claim: claim("worksheets of U.S. Steel and Bethlehem Steel, 1938-1940", "n/a", "no trade list, no result", "weeks to months", "stocks above about $30") }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("smljl", "Livermore Market Key", "six columns, 6 and 3 point rules")) }
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None } // withheld, see WHY

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn card_is_withheld_with_six_readings() {
        let c = catalogue();
        assert_eq!(c.len(), 1);
        assert!(matches!(c[0].status, Status::NotTestable(w) if w.contains("(6)") && w.contains("six unstated readings")));
    }
}
