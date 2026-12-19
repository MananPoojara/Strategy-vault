//! W. D. Gann, "45 Years in Wall Street" (1949; book id `gnyw`; catalogue rows D067551 English and D033659 Italian edition, one card for both): the 3-Day Chart and the 9-Point Swing Chart
//! (English text pp.12-13 Rules 9-11, p.37 "Rule for Keeping Up 3-Day Chart", p.43 9-point chart) as a stop-and-reverse on the last swing. HELD, NotTestable (lane K3, 19 Dec 2026): see WHY.
use crate::connors::{ParamDef, Params, Status, StrategyDef, Trade, Ctx};

pub const BOOK: &str = "gnyw";
const ID: &str = "gnyw_swing_charts";
const WHY: &str = "Held (R4 #484, 0j rule 3): the printed 464 nine-point swings and the 3-day moves of the Dow-Jones 30 Industrials 1912 to July 1949 cannot be reproduced because the vault holds no Dow series before 1970 (the book's Table is unavailable to test against), and a card needs more than 4 unstated readings: (1) the 9 points are 1912 to 1949 Dow points (a level near 100 to 200) with no scaling for later index levels, (2) breach of the last swing by the intraday extreme or the close and the fill price, (3) the moves of less than 9 points that the author records 'near the top or bottom or when an important change in trend is indicated', (4) what a 3-day swing records on the 2-day reactions and the 'except near extremes' exceptions, (5) the stop distance (3 to 5 points) and the book's own statement that the break is only an indication ('at least temporarily') and 'all other rules must be applied'.";
const NOTE: &str = "[HELD, NotTestable; no results are published] Printed: 'when any 3-day Bottom is broken, it indicates lower prices and when the top, or high levels, of a 3-day level is crossed, it is an indication of higher prices. However, all other rules must be applied' (p.37); Rule 10 (p.12): breaking the last low on a 9-Point Swing Chart or on a 3-Day Chart indicates the trend is changing, 'at least temporarily', and crossing the top of the last upswing is the first signal for a change in trend; 9-point chart (p.43): the chart moves up until a reaction of 9 points or more and down until a rally of 9 points or more, which is a reversal. The author's own text keeps these as indications, to be combined with the time and percentage rules. The card would be the stop-and-reverse on the last swing; it is held for the reasons in the status line. Lane K3, 19 Dec 2026.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Gann 3-day and 9-point swing charts: reverse when the last swing is broken", group: "Gann · 45 Years in Wall Street", session: 0,
        dir: "Long/Short", status: Status::NotTestable(WHY), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"when the top, or high levels, of a 3-day level is crossed, it is an indication of higher prices\" (p.37); crossing the top of the last upswing on a 9-Point or 3-Day Chart is the first signal for a change in trend (Rule 10, p.12)",
            "X|\"when any 3-day Bottom is broken, it indicates lower prices\" (p.37); breaking the last low on a 9-Point Swing Chart or 3-Day Chart indicates the trend is changing (Rule 10, p.12)",
            "F|9-point chart (p.43): \"the chart continues to move up until there is a reaction of 9 points or more ... down until there is a rally of at least 9 points or more, which is a reversal on the 9-Point Chart\""],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("gnyw_swing_charts", "Gann swing charts", "3-day and 9-point")) }
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn held_card_is_not_testable_and_has_no_run() {
        let c = catalogue();
        assert!(matches!(c[0].status, Status::NotTestable(_)) && c[0].rules.len() == 3);
        assert!(family_of(ID).is_some() && family_of("x").is_none());
    }
}
