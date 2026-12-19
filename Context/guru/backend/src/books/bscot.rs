//! Briese, "The Commitments of Traders Bible" (catalogue row D053738), Ch.9 The Trading Rules (printed pp.98-101, Table 9.1): two simple moving averages of the large-speculator COT Index, buy on the open after the fast average rises through the slow, reverse on the opposite cross, always in the market, no stop.
//! HELD (R4 #339/#400/#484): the rule is readable and the S&P 500 COT series is held (extra_data/us/COT_138741.csv, 1986-01 to 2021-09), but the book leaves more than four choices open, so no run is written and no figure is published. Book id `bscot`. Lane K2, 19 Dec 2026.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "bscot";
const ID: &str = "bscot_cot_ma";

const NOTE: &str = "[HELD, more than 4 unstated choices (R4 #339/#400), no result published] Printed: moving averages of the large speculator (fund) COT Index, on daily points of the weekly data, the fast rising through the slow from below is a buy on the next open, the reverse a sell, always in, no stop; the S&P 500 pair is 5 and 14 (best of the pairs tried, Table 9.1: $321,200 over 137 trades, window not stated). Counted separately: (a) the look-back of the COT Index in this test (the book names 36 months as the common one and says other look-backs are better, but gives none for Table 9.1); (b) which held group is the large speculator, non-commercial with or without spreading; (c) the day each weekly report becomes usable (the held file has no release date before the 1990s and the book says reports are usually wrongly dated, Appendix B); (d) simple averages over days or over weeks; (e) the test window and the futures series the $ result is taken on. That is 5 readings, and the 5 and 14 are the in-sample best of a search the book does not print. The S&P 500 COT series is held (COT_138741), so the card could run on it, but it is not run.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Briese COT crossover: fast over slow average of the large-speculator COT Index, always in the market", group: "Briese · The Commitments of Traders Bible (Ch.9)", session: 0,
        dir: "Long/Short", status: Status::NotTestable("HELD: the rule is readable and the S&P 500 COT series is held, but the COT Index look-back, the large-speculator group, the report release day, daily against weekly averages and the test window are five separate unstated choices, more than the four R4 #339 allows; no result is published (R4 #484)"), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"I create two moving averages of the large speculator COT Index ... using daily data points, although the COT data changes only on a weekly basis\" (p.98)",
            "E|\"Cover short and buy long on the open of the day following the faster COT moving average rising above the slower moving average from below\" (p.99)",
            "X|\"Cover long and sell short on the open of the day following the faster-moving average dropping beneath the slower-moving average from above. The model is always in the market, with no stop loss.\" (p.99)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("bscot", "Briese COT crossover", "fast over slow average of the large-speculator COT Index")) }
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }
