//! W. D. Gann, "45 Years in Wall Street" (1949; book id `gnyw`; catalogue rows D067551 English and D033659 Italian edition, one card for both): the 3-Day Chart and the 9-Point Swing Chart
//! (English text p.12 Rule 10, p.43 9-point chart; the 3-Day Chart is not coded) as a stop-and-reverse on the last swing. Lane K3, 19 Dec 2026 (engine shared with gnhpc).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "gnyw";
const ID: &str = "gnyw_swing_charts";
const NOTE: &str = "[4 counted unstated readings (R4 #339/#400, #380); engine conventions not counted (#493)] Printed: the 9-point chart (p.43) 'continues to move up until there is a reaction of 9 points or more ... down until there is a rally of at least 9 points or more, which is a reversal on the 9-Point Chart'; Rule 10 (p.12): breaking the last low on the 9-Point Swing Chart indicates the trend is changing, and crossing the top of the last upswing is the first signal for a change in trend. Four counted unstated readings, one choice each (R4 #400, #380): (1) the 9 Dow points of 1912 to 1949 (index level near 130) are scaled to 7 percent of the swing extreme (option pct); (2) swings and breaks are measured on the highs and lows, not the closes; (3) the trade fills at the broken swing level, at the open on a gap; (4) flat until the first pair of swings exists, then always in the market. A bar that breaks both swing levels takes the first break only (low before high): 0 of the 84 reversals at 7 percent (1 of 154 at 5 percent) on the DJI (#175, measured on the data, stored in authors/conv-1123/K3/gnsw/bothlevels_share.txt). Not coded: the 3-Day Chart (p.37, a separate chart with its own construction, one choice per card) and the moves of less than 9 points the author records near extremes. Book comparison: the printed tables list the 464 nine-point moves of the Dow-Jones 30 Industrials 1912 to 1949; the vault holds no Dow series before 1970, so they are not reproduced and the printed moves are kept apart from ours. Lane K3, 19 Dec 2026.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Gann 9-point swing chart: reverse when the last swing is broken", group: "Gann · 45 Years in Wall Street", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|Crossing the top of the last upswing on a 9-Point Chart is the first signal for a change in trend (Rule 10, p.12)",
            "X|Breaking the last low on a 9-Point Swing Chart indicates the trend is changing (Rule 10, p.12)",
            "F|9-point chart (p.43): \"the chart continues to move up until there is a reaction of 9 points or more ... down until there is a rally of at least 9 points or more, which is a reversal on the 9-Point Chart\""],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("gnyw_swing_charts", "Gann 9-point swing chart", "stop and reverse")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> { (id == ID).then(|| vec![ParamDef { key: "pct", label: "Reaction or rally in percent that records a swing (9 Dow points of 1912-49)", def: 7., min: 2., max: 15., step: 0.5 }]) }
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    Some(super::gnhpc::swing_sar(x, from, to, super::gnhpc::Rule::Pct(p.get("pct").copied().unwrap_or(7.) / 100.)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    #[test]
    fn the_nine_point_card_runs_and_is_flat_before_two_swings() {
        let r: Vec<crate::Row> = (0..3).map(|i| crate::Row { ticker: "T".into(), date: format!("2020-01-{:02}", i + 1), open: 10., high: 11., low: 9., close: 10., volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &x, 0, 2, &BTreeMap::new()).unwrap().is_empty() && run("x", &x, 0, 2, &BTreeMap::new()).is_none() && catalogue()[0].rules.len() == 3);
    }
}
