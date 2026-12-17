//! James Dalton, Eric Jones, Robert Dalton, "Mind Over Markets" (Traders Press / Wiley; research share VIKAS/Study Material; catalogue row D001154). Book id `dtmom`.
//! Special Situations, "Gaps" (printed pp.292-293, pdf 305-306; day-trader flat-at-close p.326): "A gap is an opening outside the previous day's range ... The Special Situation rule for trading gaps is to trade
//! with the initiative activity that caused the gap, placing stops at the point where a price rotation would effectively erase the gap by trading completely through it." Lane K3 (16 Dec 2026).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;

pub const BOOK: &str = "dtmom";
const ID: &str = "dtmom_gap";

const NOTE: &str = "[3 counted unstated choices (#339/#400)] Printed: a gap is an opening outside the previous day's range; trade with the initiative activity that caused the gap (long above, short below); the stop is the gap-erasure point, where a rotation trades completely through the gap. (1) Entry at the day's open (the book allows 'the first half hour' and advises waiting on extreme gaps, which is judgement and is not applied: every gap is treated alike, as the book says it does for the Special Situation properties). (2) The erasure point is the previous day's high (for an up gap) or low (for a down gap); the stop fills at that level, or at the open when the day opened through it (cannot, since a gap opens beyond it). 'Completely through it' is run as touching the level; the option `tk` adds hundredths of a percent of the previous close beyond it (default 0). (3) The book gives no profit exit for the trade itself; the day-timeframe trader is flat at the close (p.326), so the exit is the day's close. Daily OHLC is a declared application of a day-timeframe rule from futures (R4 #340); no costs. Rows without a previous bar are skipped.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Gap special situation: trade the direction of an opening gap, stop at the gap-erasure point, out at the close", group: "Special Situations", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"A gap is an opening outside the previous day's range, signifying a market out of balance\" (p.292); the long case is an open above the previous high, the short case an open below the previous low",
            "E|\"The Special Situation rule for trading gaps is to trade with the initiative activity that caused the gap\": buy a gap up, sell short a gap down, at the open (p.293)",
            "X|\"placing stops at the point where a price rotation would effectively erase the gap by trading completely through it\": stop at the previous day's high (long) or low (short); flat at the close (day timeframe, p.326)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("dtmom", "Dalton gap special situation", "gap with the initiative, stop at the erasure point")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![ParamDef { key: "tk", label: "Hundredths of a percent of the previous close beyond the erasure point for 'completely through' (default 0)", def: 0., min: 0., max: 1., step: 0.05 }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let tk = p.get("tk").copied().unwrap_or(0.);
    let mut out = Vec::new();
    for i in from.max(1)..=to {
        let (o, ph, pl) = (x.o[i], x.h[i - 1], x.l[i - 1]);
        let slack = tk * 0.01 * x.c[i - 1];
        if o > ph {
            let st = ph - slack;
            let (xp, why) = if x.l[i] <= st { (st, "stop") } else { (x.c[i], "day end") };
            out.push(day_trade(1., i, o, i, xp, why, "open", false));
        } else if o < pl {
            let st = pl + slack;
            let (xp, why) = if x.h[i] >= st { (st, "stop") } else { (x.c[i], "day end") };
            out.push(day_trade(-1., i, o, i, xp, why, "open", false));
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dtmom_runs_on_synthetic_bars() {
        let r = super::super::sctraub::tests::bars(300);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().all(|t| t.dir == 1. || t.dir == -1.));
    }
}
