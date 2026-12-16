//! Marc Rivalland, "Marc Rivalland on Swing Trading" (modified Gann 3-bar/1-bar swing chart; pdf pp.43-59, 66, 73, 78-84, 92-97, 208) (catalogue row D044396). Book id `rvsw`.
//! Held: the swing chart rests on judgements the book itself flags (complex swings, putative swing points, outside-day treatment, point-and-figure confirmation), so well over 4 details are unstated so nothing is Live and `run` returns None. Lane K3 (17 Dec 2026).
use crate::connors::{claim, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "rvsw";
const WHY: &str = "held, not a data gap (daily indices and large stocks are held): the equity-percent version (App 2, p.208: stop to entry at +6 percent, take profit at +11 percent, 0.5 percent entry buffer) still needs the swing chart, and coding it takes 5 unstated readings (R4 #339 allows 4): (1) complex swings, where two or more days interrupt a 3-day correction (the book says back off if unclear, p.55), (2) the outside-day rule (Mod 2) and the first trend and first swing points of a series, (3) what counts as a nearby swing point for the stop before the 2.5 percent fallback (p.79), (4) which entry wins when a continuation signal and a change-of-trend signal fire on one day, (5) the discretion the author applies in the Rio Tinto trade list (kills a short on a gap that might be a swing high, does not add to a losing position, doubles up in linear phases, RSI extremes), so a coded run would not be the printed one";
const NOTE: &str = "[Held, 7 counted unstated choices (#339), card not runnable] Printed (audit D044396.md; pdf pp.43-59, 78-84, 92-97, 208): up day = higher high and higher low, down day = lower high and lower low, inside days ignored, an outside day on the third day counts as part of the correction, trading days only; change of trend when the last swing low (high) is breached by 1-2 ticks (indices) or about 0.5 percent (equities), entry on the breach; continuation entry after a countertrend move of at least 3 days with a stop order just beyond the previous day low (high) moved each day; stop just beyond the putative swing point (80 NASDAQ 100 points or 2.5 percent if no close swing point); NASDAQ 100 management rules: half profit at +100 points and the rest at +140 (non-linear phases), linear-phase rules with the 14-day average slope and a 5-day RSI exit, stop to entry after 4 days at +100, no new positions while the 5-week RSI is below 18 or above 82 or from 7 to 31 December; equity version stop to entry after +6 percent and profit at +11 percent. Published: FTSE signal counts 1999-2001, a NASDAQ 100 trade list Apr 2001 to Apr 2002 (11 winners, 2 losers, +2624 points), Rio Tinto 2000-2002. Unstated: (1) complex swings when 2 or more days interrupt the correction (the book says back off if unclear); (2) the putative swing point used for the stop; (3) the size of the 1-2 tick breach; (4) the scaling of the point targets to the index level (the book cut NASDAQ 100 targets to 60 and 90 below 900); (5) the 14-day average slope and the 5-week RSI definitions; (6) the 7-31 December blackout; (7) the point-and-figure settlement of entries that are not clear from the swing chart (p.94). K5 recorded this as rules_not_coded swingtr.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "rvsw_swing_chart", name: "Rivalland modified Gann swing chart: change-of-trend and continuation entries with swing stops and NASDAQ 100 point targets", group: "Swing trading", session: 0,
        dir: "Long/Short", status: Status::NotTestable(WHY), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|Up day = higher high and higher low, down day = lower high and lower low; inside days ignored; outside day on the third day is part of the correction (p.43, 47)",
            "E|Change of trend: enter when the last swing low or high is breached by 1-2 ticks; continuation: after a countertrend move of 3 or more days a stop order beyond the previous day low or high (pp.40-59)",
            "X|Stop beyond the putative swing point (80 points if none); half profit at +100 and the rest at +140, stop to entry after 4 days at +100 (pp.78, 92)",
        ],
        notes: NOTE, claim: claim("NASDAQ 100 Apr 2001 to Apr 2002: 13 trades", "n/a", "11 winners, 2 losers, +2624 points (book)", "days to weeks", "NASDAQ 100, 2001-2002") }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == "rvsw_swing_chart").then_some(("rvsw", "Rivalland swing chart", "3-bar/1-bar modified Gann")) }
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

#[cfg(test)]
mod tests {
    #[test]
    fn catalogue_is_nottestable_and_owned() {
        for s in &super::catalogue() {
            assert!(s.id.starts_with("rvsw_") && s.book == super::BOOK);
            assert!(matches!(s.status, crate::connors::Status::NotTestable(_)));
            assert!(super::family_of(s.id).is_some());
        }
    }
}
