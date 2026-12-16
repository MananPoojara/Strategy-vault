//! Jeffrey A. Hirsch and John L. Person, "Commodity Trader's Almanac 2011" (the 56 dated seasonal trades of the weekly calendar pages 14-96) (catalogue row D013811). Book id `hca11`.
//! Held: the 56 trades are printed only as Start lines inside the weekly calendar and their start dates cannot be recovered from the text layer, so no entry date can be taken without re-extracting the layout so nothing is Live and `run` returns None. Lane K3 (17 Dec 2026).
use crate::connors::{claim, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "hca11";
const WHY: &str = "held: the start date of each of the 56 trades is lost in the weekly calendar text layer (the Start line sits in a week block without its weekday and the yearly tables show entries varying by year, for example 1/3, 1/4 and 1/5), so the rules cannot be read without a layout-aware re-extraction or OCR; this is an extraction gap, not unstated choices";
const NOTE: &str = "[Held, extraction gap, card not runnable] Printed: about 56 trades in the form Start Long or Short, market (contract month), accuracy since a year, End date, Page, for example Start Short S&P 500 (H), 57.1 percent accuracy since 1983, End Jan. 21, page 14; each has a year-by-year table of entry date, entry price, exit date, exit price and profit that can be compared with a run. The weekly calendar text does not show which weekday holds the Start line and the flattened text of the garbled-font pages loses it, so the start dates are not recoverable here. The same family of dated seasonal trades is coded from the 2013 edition prose as hca13 (D037826, 37 cards); the 2011 edition has different years and dates, so those cards are not a substitute. Not coded; needs the 56 start dates re-extracted from the page images. K5 recorded this as rules_not_coded.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "hca11_calendar_trades", name: "Commodity Trader's Almanac 2011: the 56 dated seasonal calendar trades (start dates not recoverable from the text)", group: "Seasonal trades", session: 0,
        dir: "Long/Short", status: Status::NeedsData(WHY), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|Start Long or Short the printed market and contract month on the calendar start date (weekly calendar pages 14-96)",
            "X|Exit on the printed End date (for example End Jan. 21 for the S&P 500 short)",
        ],
        notes: NOTE, claim: claim("about 56 dated trades", "n/a", "accuracy since the 1970s printed per trade (for example 57.1 percent S&P 500 short)", "days to weeks", "futures, 2011 edition") }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == "hca11_calendar_trades").then_some(("hca11", "Almanac 2011 calendar trades", "56 dated trades")) }
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

#[cfg(test)]
mod tests {
    #[test]
    fn catalogue_is_needsdata_and_owned() {
        for s in &super::catalogue() {
            assert!(s.id.starts_with("hca11_") && s.book == super::BOOK);
            assert!(matches!(s.status, crate::connors::Status::NeedsData(_)));
            assert!(super::family_of(s.id).is_some());
        }
    }
}
