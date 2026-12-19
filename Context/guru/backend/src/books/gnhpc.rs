//! W. D. Gann, "How to Make Profits Trading in Commodities" (1942, with the 1951 additions; book id `gnhpc`; catalogue row D033632), New Rules for Trading in Commodities, "Swing trading most profitable" (printed pp.316-317, PDF p.170):
//! the 7-Day Swing Chart as a stop-and-reverse on the last swing. HELD, NotTestable (lane K3, 19 Dec 2026): see WHY.
use crate::connors::{ParamDef, Params, Status, StrategyDef, Trade, Ctx};

pub const BOOK: &str = "gnhpc";
const ID: &str = "gnhpc_swing7";
const WHY: &str = "Held (R4 0j rule 3, #484): the only printed results are two soybean swings of 1950-51 (July beans 6 Feb 1950 low 219 to 8 May high 321, $10,200 on 10,000 bushels; November beans 16 Oct low 233 to 8 Feb 1951 high 334, $11,050) and the Norgate soybean series starts in 1977, so no printed result can be reproduced; the rule also needs unstated readings (calendar days counted on the highs and lows or on the closes, the fill on the break of the swing extreme, the initial trend state, the continuous back-adjusted contract against the 1950 contract months). The card would be a stop-and-reverse and publishes nothing.";
const NOTE: &str = "[HELD, NotTestable; no results are published] Printed (p.317): 'when the advance or decline runs for 7 calendar days or more, you would move the Swing Chart up or down ... when it reacts 7 days or more, you would move your Swing Chart down to the bottom of the reaction ... should prices decline and break the low of the previous downswing, it would be an indication that the trend has changed. Apply this same rule in a declining market' (the first rally that crosses the high of the previous upswing in a bear market is the change in trend); 'I consider the 7-Day Swing Chart one of the most valuable trend indicators' (June 1950 November beans: the first downswing exceeding the 4 days of the earlier reactions signalled the reversal). Lane K3, 19 Dec 2026.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Gann 7-day swing chart: reverse when the low or high of the previous swing is broken", group: "Gann · How to Make Profits Trading in Commodities", session: 0,
        dir: "Long/Short", status: Status::NotTestable(WHY), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"After the last downswing, when the first rally comes and crosses the high of the previous upswing in a Bear Market, it is an indication of a change in trend\" (p.317)",
            "X|\"should prices decline and break the low of the previous downswing, it would be an indication that the trend has changed. Apply this same rule in a declining market.\" (p.317)",
            "F|\"when the advance or decline runs for 7 calendar days or more, you would move the Swing Chart up or down\" (p.317)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("gnhpc_swing7", "Gann 7-day swing chart", "stop and reverse")) }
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
