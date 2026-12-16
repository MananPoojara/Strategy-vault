//! Ryan Watts, "Scalping the Nasdaq Emini Futures Method" (NQ system manual, 37 pp.) (catalogue row D043497). Book id `rwnq`.
//! Held: the rules are written for the 1-minute chart of the Nasdaq-100 e-mini (89 SMA, 22-period Keltner channel, MACD 5/34/5, Stochastic Momentum), data and point amounts the vault does not hold, with more than 4 unstated details so nothing is Live and `run` returns None. Lane K3 (17 Dec 2026).
use crate::connors::{claim, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "rwnq";
const WHY: &str = "held: needs 1-minute bars of the Nasdaq-100 e-mini (not held; minute data only for SPY, SPX and NSE indices), the stops and targets are NQ point amounts (3 points, 1.5 to 3 points, US only), and more than 4 details are unstated (R4 #339, listed in the note)";
const NOTE: &str = "[Held, 7 counted unstated choices (#339), card not runnable] Printed (pdf pp.4-13, 31-32): long when price is above or testing the 89-period moving average on the 1-minute chart; price within the Keltner channel (22-period) or closely above or below it; the MACD (5/34/5) histogram below zero; the Stochastic Momentum approaching or below -40; the 1-period moving average of the MACD turns up and crosses its 5-period average; go long at the open of the next bar if price is still near the channel; stop at the lowest of one tick outside the channel, one tick beyond the 89 or 445 average, or 3 points; scalp target 1.5 to 3 points above entry; shorts mirrored. No results printed. Unstated: (1) the Keltner ATR length and multiple and the average type; (2) the Stochastic Momentum third parameter; (3) approaching -40; (4) closely above or below the channel and testing the 89; (5) which of the 3 stops; (6) the target inside the 1.5 to 3 point range; (7) the larger-trend exit (a little more subjectivity). K1 recorded the ledger row as rules_not_coded nq_macd_scalp_1min.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "rwnq_macd_scalp", name: "Nasdaq e-mini 1-minute scalp: 89 SMA side, Keltner channel, MACD 5/34/5 histogram, Stochastic Momentum -40, MACD average cross", group: "E-mini intraday", session: 0,
        dir: "Long/Short", status: Status::NeedsData(WHY), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|Price above or testing the 89 SMA on the 1-minute chart, within or near the 22-period Keltner channel (p.11)",
            "E|MACD (5/34/5) histogram below zero, Stochastic Momentum approaching or below -40, MACD 1-period average crosses back over its 5-period average; buy the open of the next bar (p.11-12)",
            "X|Stop 1 tick outside the Keltner channel, 1 tick beyond the 89 or 445 average, or 3 points; target 1.5 to 3 points (p.12)",
        ],
        notes: NOTE, claim: claim("none printed", "n/a", "n/a", "intraday", "Nasdaq-100 e-mini, 1-minute bars") }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == "rwnq_macd_scalp").then_some(("rwnq", "Watts NQ scalp", "1-minute NQ e-mini")) }
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

#[cfg(test)]
mod tests {
    #[test]
    fn catalogue_is_needsdata_and_owned() {
        for s in &super::catalogue() {
            assert!(s.id.starts_with("rwnq_") && s.book == super::BOOK);
            assert!(matches!(s.status, crate::connors::Status::NeedsData(_)));
            assert!(super::family_of(s.id).is_some());
        }
    }
}
