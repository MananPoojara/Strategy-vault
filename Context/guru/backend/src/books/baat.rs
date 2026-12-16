//! Earik Beann, "Techniques of an Astrotrader" (82 pp.; Ch.9 buy-the-open demonstration) (catalogue row D013619). Book id `baat`.
//! Held: the author method needs an ephemeris and intraday E-mini reading by judgement, and the one mechanical demonstration (buy the open with a 2 point stop and 4 point target) is a coin-flip illustration the author says is not the Holy Grail, on E-mini points so nothing is Live and `run` returns None. Lane K3 (17 Dec 2026).
use crate::connors::{claim, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "baat";
const WHY: &str = "held: the astro timing method needs an ephemeris and judged intraday E-mini charts (not held, and not rules); the one mechanical demonstration, buy the E-mini S&P open with a 2-point stop, 4-point target and exit at the close, is an illustration of a 2:1 win to loss ratio, needs 1-minute E-mini bars for the stop and target order and its 2 and 4 point amounts are E-mini points (US only), so it is not run";
const NOTE: &str = "[Held, 3 counted unstated choices (#339), card not runnable] Printed (Ch.9): buy the open of the E-mini S&P every day with a 2-point protective stop, a 4-point profit target and an exit on the close (July 2007: 18 trades, 8 winners, net +7.25 points, 62.50 dollars a contract); selling the open with the same rules gave 7 winners of 18 and +6.75 points. The author uses it to show a 2:1 win to loss ratio profits from any direction and calls it not the Holy Grail, so it is an illustration, not his method. The astro method forecasts turning points from planetary aspects and an energy measure, entered on a reversal or breakout on 5-minute bars, and is not coded (needs an ephemeris and judgement). Unstated: (1) the order of the stop and the target inside a bar (minute bars needed); (2) E-mini points to a held index; (3) the data. K1 recorded this as rules_not_coded for the illustration only.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "baat_open_2_4", name: "Astrotrader demonstration: buy (or sell) the open, 2 point stop, 4 point target, exit at the close", group: "E-mini open demonstration", session: 0,
        dir: "Long/Short", status: Status::NeedsData(WHY), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|Buy the open of the E-mini S&P every day (the sell version mirrors) (Ch.9)",
            "X|2 point protective stop, 4 point profit target, exit on the close (Ch.9)",
        ],
        notes: NOTE, claim: claim("18 trades July 2007", "n/a", "+7.25 points, 8 winners of 18 (buy); +6.75 points, 7 of 18 (sell)", "intraday", "E-mini S&P, July 2007") }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == "baat_open_2_4").then_some(("baat", "Astrotrader open demonstration", "2 point stop, 4 point target")) }
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

#[cfg(test)]
mod tests {
    #[test]
    fn catalogue_is_needsdata_and_owned() {
        for s in &super::catalogue() {
            assert!(s.id.starts_with("baat_") && s.book == super::BOOK);
            assert!(matches!(s.status, crate::connors::Status::NeedsData(_)));
            assert!(super::family_of(s.id).is_some());
        }
    }
}
