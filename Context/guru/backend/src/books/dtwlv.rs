//! DayTradeToWin.com, "Day Trade to Win" e-course bonus (ecoursebonus_FT.pdf, 59 pp.): the 250-tick E-mini S&P odd-number price action levels (catalogue row D042550). Book id `dtwlv`.
//! Held: the levels are on a 250-tick E-mini S&P 500 chart (a line on every odd number, every 2 index points); the vault holds no E-mini tick or minute bars (minute data only for SPY, SPX and the NSE indices), the offset, targets and stop are E-mini index-point amounts with no SPY or NIFTY equivalent in the book, and the entry gate is a visual pause so nothing is Live and `run` returns None. Lane K3 (17 Dec 2026).
use crate::connors::{claim, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "dtwlv";
const WHY: &str = "held: needs 250-tick bars of the E-mini S&P 500 (not held; minute data only for SPY, SPX and NSE indices), the 0.25-point offset, the 3, 7 and 10 tick targets and the 3-point stop are E-mini amounts (US only, R4 mandate on dollar amounts), and the entry gate is a visual pause; rescaling to SPY would be a different strategy under the book name";
const NOTE: &str = "[Held, 4 counted unstated choices (#339), card not runnable] Printed (pdf pp.19-20, 26, 35-38): horizontal lines on every odd number, every 2 points (1401, 1403, 1405 ...); when price has come from the previous level and penetrated the next one and paused, fade it: sell at the level plus 0.25 to 0.50, buy at the level minus 0.25 to 0.50; the next bar must not continue through (p.38 wait for the next bar to close); targets 3, 7 and 10 ticks on one half, one quarter and one quarter of the position, with a 2 to 3 point stop. No results printed. Unstated: (1) the penetration and pause test (how far through and for how many bars); (2) the fill model for the 0.25 to 0.50 offset limit; (3) the exact stop (2 versus 3 points) and whether a 9:40 to 12:00 ET window applies; (4) what happens to the unfilled limit when the next bar runs on. The rule needs 250-tick E-mini data; K1 recorded the ledger row as rules_not_coded daytradetowin_es_odd_point.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "dtwlv_es_odd_levels", name: "E-mini S&P odd-number levels: fade the next 2-point level with a limit 0.25 beyond, 3/7/10 tick targets", group: "E-mini intraday", session: 0,
        dir: "Long/Short", status: Status::NeedsData(WHY), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|A horizontal line on every odd number, every 2 points (1401, 1403, ...), on a 250-tick E-mini chart (p.26)",
            "E|After price has come from the previous level, penetrated the next one and paused, sell 0.25 to 0.50 above it (buy below) (pp.35-38)",
            "X|Targets 3, 7 and 10 ticks on half, a quarter and a quarter of the position; 2 to 3 point stop (pp.19-20)",
        ],
        notes: NOTE, claim: claim("none printed", "n/a", "n/a", "intraday", "E-mini S&P 500, 250-tick bars") }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == "dtwlv_es_odd_levels").then_some(("dtwlv", "Odd-number level fade", "250-tick E-mini levels")) }
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

#[cfg(test)]
mod tests {
    #[test]
    fn catalogue_is_needsdata_and_owned() {
        for s in &super::catalogue() {
            assert!(s.id.starts_with("dtwlv_") && s.book == super::BOOK);
            assert!(matches!(s.status, crate::connors::Status::NeedsData(_)));
            assert!(super::family_of(s.id).is_some());
        }
    }
}
