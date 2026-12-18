//! Paul Lemal, "Beneath the Waves: BottomSpringers Bottom-Plays" (2007; catalogue row D042269, third course of the series, key-EMA section printed pp.141-153). Book id `lmbsp`.
//! Held: the key-EMA entry applies to a prospective high-momentum stock picked with the author's proprietary BMI and TSS indicators and basement-supply judgement, none of which is defined; the 10/50 EMA convergence or crossover alone would be a different strategy under the book name, so nothing is Live and `run` returns None. Lane K3 (17 Dec 2026).
use crate::connors::{claim, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "lmbsp";
const WHY: &str = "held: the 10/50 EMA entry is applied to a prospective high-momentum stock chosen with the author's BMI and TSS indicators and chart judgement (Baffle spikes, dojis and hammers near the 10-day EMA), none defined with numbers (more than 4 unstated choices, R4 #339); coding only the plain 10/50 EMA cross would be a different strategy under the book name";
const NOTE: &str = "[Held, 5 counted unstated choices (#339), card not runnable] Printed (pp.134-136 and 141-153, Figures 135-152): after picking a prospective high-momentum stock, enter on the 10/50 EMA convergence or crossover; exit when the 10 EMA crosses back below the 50 EMA, when price violates the 10 EMA, or at a 100 percent gain target; examples are hindsight single stocks (ERS 450 percent versus 650 percent with swing exits; FTEK 70 percent; HANS 70 versus 150 percent). The Holy Grail play (first Doji or Hammer near the 10-day EMA in a pullback after an Earthquake move) has no printed exit. Unstated: (1) the stock filter (BMI and TSS, basement supply); (2) what convergence means in numbers; (3) which of the three exits; (4) the Baffle spike size and volume multiple, and the Doji and Hammer definitions; (5) the universe (low-priced stocks not held). K1 recorded this as rules_not_coded; a later reviewer who accepts the plain 10/50 EMA cross with the reverse cross as a declared reading can code it.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "lmbsp_key_ema", name: "Key EMA play: enter on the 10/50 EMA convergence or crossover of a high-momentum stock, exit on the reverse cross or a 10 EMA violation", group: "Stock swing plays", session: 0,
        dir: "Long/Short", status: Status::NeedsData(WHY), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|A prospective high-momentum stock picked with the BMI and TSS indicators (not defined with numbers) (pp.141-153)",
            "E|Enter on the 10/50 EMA convergence or crossover (Figures 135-152)",
            "X|Exit when the 10 EMA crosses back below the 50 EMA, when price violates the 10 EMA, or at a 100 percent gain target",
        ],
        notes: NOTE, claim: claim("hindsight single-stock examples, Figures 135-152", "n/a", "ERS 450 percent, FTEK 70 percent, HANS 70 percent (illustrations)", "weeks to months", "low-priced momentum stocks, 2000s") }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == "lmbsp_key_ema").then_some(("lmbsp", "Lemal key EMA play", "10/50 EMA convergence or cross")) }
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

#[cfg(test)]
mod tests {
    #[test]
    fn catalogue_is_needsdata_and_owned() {
        for s in &super::catalogue() {
            assert!(s.id.starts_with("lmbsp_") && s.book == super::BOOK);
            assert!(matches!(s.status, crate::connors::Status::NeedsData(_)));
            assert!(super::family_of(s.id).is_some());
        }
    }
}
