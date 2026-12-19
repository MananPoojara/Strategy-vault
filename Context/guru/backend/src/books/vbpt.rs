//! Donald L. Jones, "Value Based Power Trading" (1993; book id `vbpt`; catalogue row D057315; text from the lead audit's OCR of the GIF pages, audit-reads/tmp/d057.txt).
//! Ch.5 "Trade Selection", Trading Rules, Day (pdf p.292, printed p.123): responsive and breakout day trades from a TPO (Market Profile) bracket and its octants; Trading Rules for the
//! position trade (pdf pp.324-326, printed pp.139-140); bracket and value-region definitions (pdf p.306, printed p.130). HELD (R4 #339/#400/#484): more than 4 unstated readings, no result published.
//! Lane K4, 19 Dec 2026.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "vbpt";
const ID: &str = "vbpt_bracket_day";
const WHY: &str = "Held (R4 #339/#400/#484): the numbered rules are mechanical but the bracket they start from is not; about 6 unstated readings, over the limit of 4, and no figures are published (see the notes).";
const NOTE: &str = "[HELD, NotTestable; about 6 unstated readings over the R4 #339/#400 limit of 4] Printed (Ch.5, pdf p.292 = printed p.123): 1 the market must be in a bracket (a 5-day Overlay of 30-minute TPO periods whose distribution is single, 'with no TPO counts under three between upper and lower limits', pdf p.306); 2 a responsive long alert when price falls below the lower octant (one eighth of the bracket range above the lower limit), the long is placed when price crosses back above the octant; 3 mirrored for the short; 4 the target is the middle of the bracket and the stop the bracket limit; 5 a breakout trade when price goes above or below the bracket, stopped at the octant, liquidated on the close if not stopped. The position trade (pdf pp.324-326): no target, stop 1.5 octants from entry, kept until the first node forms, then exit when price returns to the mid-point of the prior node. Unstated: (1) the price grid and TPO letter size beyond 'thirty-minute periods, the first ten minutes' (the book trades futures ticks; the held minute data is SPY and NIFTY); (2) the test that a distribution is single and 'well formed' (the book also says 'reasonably well-formed bell', a judgement); (3) the bracket length N (5, 10, 15 or 20 days) and how it is re-found each day; (4) the node definition for the position exit; (5) the fill rule inside a 30-minute bar when price crosses the octant and the target or stop; (6) whether the bracket is frozen at entry or recomputed. No volume (LDB) filter is in the numbered rules. Adaptation named by the audit: SPY and NIFTY minute bars aggregated to 30 minutes (R4 #340/#476). Nothing is run and no figure is published while held.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Jones Value Based Power Trading: responsive and breakout day trades from a 5-day TPO bracket and its octants", group: "Ch.5 · Trade Selection (Trading Rules, Day)", session: 0,
        dir: "Long/Short", status: Status::NotTestable(WHY), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"The market must be in a bracket.\" A 5-day bracket is defined by a minimum of three TPOs; the distribution is single, \"with no TPO counts under three between upper and lower limits\" (printed pp.123, 130); one octant is one eighth of the bracket range (p.123)",
            "E|\"An alert for a responsive long is triggered when price falls below the lower octant (between the lower bracket limit and one octant up). The long is placed when price then crosses above the octant.\" Short mirrored (p.123); \"Breakout trades are taken when price goes above or below the bracket\" (p.123)",
            "X|\"The target price for a responsive trade is the middle of the bracket. The stop-loss price for a responsive trade is the bracket limit.\" Breakout trades: stop at the octant, \"not stopped out are liquidated on the close\" (p.123); position trade: stop 1.5 octants from entry, kept \"until the first node forms\", then exit \"when price returns to the mid-point of the prior node\" (p.140)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("vbpt_bracket_day", "Jones TPO bracket and octant trades", "held, bracket and octants")) }
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

#[cfg(test)]
mod tests {
    #[test]
    fn held_card_publishes_nothing() {
        let c = super::catalogue();
        assert!(matches!(c[0].status, crate::connors::Status::NotTestable(_)) && super::family_of(c[0].id).is_some());
    }
}
