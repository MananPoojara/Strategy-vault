//! Linda Wainman, "Keep It Simple Day Trading System: System One" (57 pp.; pdf pp.34-37, 39-40, 51) (catalogue row D055131). Book id `lwksd`.
//! Held: every bar is a count of 70 or 150 trades (tick bars) of the Russell 2000 or S&P e-mini, which the vault does not hold, the stops and targets are e-mini tick amounts, and 7 details are unstated so nothing is Live and `run` returns None. Lane K3 (17 Dec 2026).
use crate::connors::{claim, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "lwksd";
const WHY: &str = "held: needs 70-tick and 150-tick bars of the Russell 2000 and S&P 500 e-minis (not held; minute data only for SPY, SPX and the NSE indices), the 4 to 16 tick stops and targets are e-mini amounts (US only), and 7 details are unstated (R4 #339, listed in the note)";
const NOTE: &str = "[Held, 7 counted unstated choices (#339), card not runnable] Printed (pp.4-10, 34-40, 51): Russell 2000 e-mini: watch the 150-tick chart whose candles are green above and red below the 20-bar simple average; to go long the 150-tick chart must be trending down and make a higher low with the 20-average slanting up, then enter on the 70-tick chart when the 5-bar average crosses above the 20-bar average (a green candle closes above it); stop 8 ticks, target 16 ticks, stop to entry after 8 ticks; with 2 or more contracts the first target is 8 ticks and the second 2 points or a trailing stop. S&P e-mini variant: 70-tick chart only, enter at the close of a green candle above the 20-average, 4-tick stop, 4-tick first target, 8-tick second target. Shorts mirrored. Published: example trades, no trade list. Unstated: (1) the slope measure of slanting up; (2) the test of the 20-average; (3) 70-tick bars versus minute bars; (4) the limit-order life; (5) e-mini point to SPY scaling; (6) the scale-out split and the trail option; (7) the caution filter. K1 recorded this as rules_not_coded wainman_system_one and the audit as rules_need_data.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "lwksd_system_one", name: "Keep It Simple System One: 150-tick trend and higher low with the 20-bar average, enter on the 70-tick 5/20 average cross, 8 tick stop, 16 tick target", group: "E-mini tick scalping", session: 0,
        dir: "Long/Short", status: Status::NeedsData(WHY), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|150-tick chart trending down, a higher low, 20-bar simple average slanting up (pp.4-10)",
            "E|On the 70-tick chart enter when the 5-bar average crosses above the 20-bar average (a green candle closes above it)",
            "X|Stop 8 ticks, target 16 ticks, stop to entry after 8 ticks; two contracts: first target 8 ticks, second 2 points or a trail",
        ],
        notes: NOTE, claim: claim("example trades only", "n/a", "no trade list", "intraday", "e-mini tick bars") }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == "lwksd_system_one").then_some(("lwksd", "Wainman System One", "150-tick trend, 70-tick cross")) }
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

#[cfg(test)]
mod tests {
    #[test]
    fn catalogue_is_needsdata_and_owned() {
        for s in &super::catalogue() {
            assert!(s.id.starts_with("lwksd_") && s.book == super::BOOK);
            assert!(matches!(s.status, crate::connors::Status::NeedsData(_)));
            assert!(super::family_of(s.id).is_some());
        }
    }
}
