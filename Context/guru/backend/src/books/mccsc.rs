//! Thomas McCafferty, "Understanding Hedged Scale Trading: Using Options to Control Risk" (Irwin Trader Edge, 2001; catalogue row D051134). Book id `mccsc`.
//! Ch.3 traditional scale trading (pdf pp.74-76, Table 3-1), ch.4 hedged scale (put insurance), ch.10 timing (pdf p.138-139), ch.12 rules (pdf p.216). Held: the ladder is printed but stacks lots beyond the engine's 100 percent exposure cap, needs a range and market picked by the reader, and has more than 4 unstated details, so nothing is Live and `run` returns None. Lane K3 (17 Dec 2026).
use crate::connors::{claim, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "mccsc";
const WHY: &str = "held: the ladder stacks up to 13 contracts of one future (Table 3-1), which the engine's 100 percent exposure cap refuses; the 10-year range levels need unadjusted prices on a rolled contract; and the hedge needs prices of put options on futures that are not held; more than 4 details are unstated (R4 #339, listed in the note)";
const NOTE: &str = "[Held, 5 counted unstated choices (#339), card not runnable] Printed (ch.3, pdf p.74, Table 3-1; ch.12 summing up): corn example. Take the 10-year high and low (4.00 and 2.00, a 2.00 range); the scale starts when price trades in the lowest quarter of that range (2.50); buy one 5,000 bushel contract at 2.50 and at every 4 cents below (2.46, 2.42, ... 2.02, 13 positions); sell each position 6 cents above its own purchase (300 dollars each); the book illustrates 15,600 dollars of drawdown at 2.02 and 3,900 dollars of profit if all 13 close, about 18 percent gross on equity (the book's own illustration of the theory, not a test result); the hedged version buys put options on the futures as insurance (strikes a dime apart, bought when price first reaches the lowest 30 percent) so that the losing longs are covered. Published: the worked corn arithmetic only, no historical test. Unstated: (1) which commodity and which contract month and how the roll is done; (2) the range basis on a rolled continuous series (raw unadjusted levels needed); (3) a depth or capital cap and the restart after a full unwind; (4) the order of a scale buy and a scale sell inside one daily bar; (5) the treatment of the put premium and strikes (no option prices held). The 10-year range, the 4 and 6 cent steps and the 500 dollar margin per contract are chosen per market by the reader. US only.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "mccsc_scale_ladder", name: "Traditional scale trading: buy every 4 cents down in the lower quarter of the 10-year range, sell each lot 6 cents above its buy", group: "Futures scale trading", session: 0,
        dir: "Long", status: Status::NeedsData(WHY), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|Start when the future trades in the lowest quarter of its 10-year range (corn example: 2.50 on a 2.00 to 4.00 range) (ch.3, pdf p.74)",
            "E|Buy one contract at the start level and at every further 4 cents down (2.50, 2.46, 2.42 ... 2.02 = 13 positions)",
            "X|Sell each contract 6 cents above its own buy price (300 dollars on a 5,000 bushel corn contract); hedged version buys put options on the futures as insurance (ch.4)",
        ],
        notes: NOTE, claim: claim("worked example: 13 corn lots, 3,900 dollars on 22,100 dollars of capital", "n/a", "about 18 percent gross on equity (illustration)", "weeks to months", "corn, hypothetical") }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == "mccsc_scale_ladder").then_some(("mccsc", "Scale trading ladder", "buy every N down, sell each lot M above")) }
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

#[cfg(test)]
mod tests {
    #[test]
    fn catalogue_is_needsdata_and_owned() {
        for s in &super::catalogue() {
            assert!(s.id.starts_with("mccsc_") && s.book == super::BOOK);
            assert!(matches!(s.status, crate::connors::Status::NeedsData(_)));
            assert!(super::family_of(s.id).is_some());
        }
    }
}
