//! DayTradeToWin.com, "Day Trade to Win" e-course bonus (ecoursebonus_FT.pdf, 59 pp.): the 250-tick E-mini S&P odd-number price action levels (catalogue row D042550). Book id `dtwlv`.
//! Held: five details are unstated once the level grid is moved to a held instrument (the audit counts four plus the scaling), so nothing is Live and `run` returns None. Lane K3 (17 Dec 2026).
use crate::connors::{claim, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "dtwlv";
const WHY: &str = "held: 5 counted unstated choices (R4 #339): the 4 the audit lists (what counts as penetrated, the fill and target-versus-stop order on minute bars, the news blackout, the plain 3-point stop versus the averaging variant) plus the scaling of the 2-point level grid and the 0.25 offset to SPY (R4 #380/#457); the 250-tick chart is not needed (only the optional pause filter uses it) and the rule would run on SPY 1-minute bars as a labelled adaptation, so the count, not the data, is the reason";
const NOTE: &str = "[Held, 5 counted unstated choices (#339), card not runnable] Printed (pdf pp.26, 29-31, 40-41, 47, 51; audit D042550.md): horizontal lines on every odd number, every 2 points (1401, 1403, ...); after price has come from and penetrated the previous level, fade the next level with a limit 0.25 beyond it (sell at 1487.25, buy at 1486.75); the main exit is 2 ticks profit (0.50) on the full position, with an alternative 3/7/10 tick split and break-even stop (pp.20-21, 42); automatic 3-point stop on every trade (p.47), 6-point hard stop if the stop was moved; trade about 9:40 to 12:00 ET, at most 3 or 4 trades a day, news blackout of 10 to 15 minutes; the recommended pause filter on the 250-tick chart (pp.37-38) is by eye and optional (some students enter unfiltered, p.40). No results printed, annotated chart examples only. Unstated: (1) what counts as penetrated; (2) the fill and the target-versus-stop order on 1-minute bars; (3) the news blackout without a release calendar; (4) the plain 3-point stop versus the averaging-in variant; (5) the scaling of the 2-point grid, the 0.25 offset, the 2-tick target and the 3-point stop to SPY. Held for the count (5 is more than 4), not for data. K1 recorded daytradetowin_es_odd_point as rules_not_coded.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "dtwlv_es_odd_levels", name: "E-mini S&P odd-number levels: fade the next 2-point level with a limit 0.25 beyond, 3/7/10 tick targets", group: "E-mini intraday", session: 0,
        dir: "Long/Short", status: Status::NeedsData(WHY), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|A horizontal line on every odd number, every 2 points (1401, 1403, ...), (p.26)",
            "E|After price has come from and penetrated the previous level, fade the next level with a limit 0.25 beyond it (pp.29-31, 40)",
            "X|Main exit 2 ticks (0.50) on the full position, automatic 3-point stop (pp.41, 47); alternative 3/7/10 tick split (pp.20-21)",
        ],
        notes: NOTE, claim: claim("none printed", "n/a", "annotated chart examples only", "intraday", "E-mini S&P 500, 2009") }]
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
