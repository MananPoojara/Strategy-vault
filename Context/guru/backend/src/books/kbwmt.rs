//! Chris Kobewka, "60 Minute Trader" (71 pp.; the Open Trade method, pdf pp.52-55, 57, 70) (catalogue row D057782). Book id `kbwmt`.
//! Held: the Open Trade is defined on 1-minute and 2-minute bars of the Dow cash index INDU and the YM future from 9:30 EST, with Dow-point targets and stops; the vault holds 1-minute SPX and SPY bars and only daily YM, and the 6 and 17 point amounts do not rescale to the S&P so nothing is Live and `run` returns None. Lane K3 (17 Dec 2026).
use crate::connors::{claim, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "kbwmt";
const WHY: &str = "held: needs 1-minute and 2-minute INDU cash and YM bars with EST time stamps (the vault holds 1-minute SPX and SPY only, and daily YM), the 6-point target and 17-point stop are Dow points (US only, dollar and point amounts do not rescale), and 6 details are unstated (R4 #339, listed in the note)";
const NOTE: &str = "[Held, 6 counted unstated choices (#339), card not runnable] Printed (pp.52-55, 57, 70): from 9:30 EST watch the first leg (move) of the open and trade the other way (down first = buy, up first = sell); enter on the Dow (INDU and YM, 1-minute charts) as soon as the ADX (10,4 on INDU, 10,8 on YM), which must have risen above 20, turns down while the Williams %R (10) has been in its bottom 20 percent (-80 to -100) in the last two minutes for a buy, or in the top 20 percent (0 to -20) for a sell; exit at the opposite 20 percent zone of the Williams %R or a limit for 6 points profit; maximum stop 17 points; the book describes a 6 minute rule and an optional time exit. Published: chart examples (Dow 24 June 2004, 14 June) and claims, no trade list. Unstated: (1) what the initial leg is (how far and for how long); (2) the target option (zone or 6 points); (3) the ADX turn-down test and the two-minute zone window; (4) the Dow-point stop and target scaling to any other index; (5) the ADX period per instrument; (6) the optional time stop. K1 recorded this as rules_not_coded kobewka_60min_open_trade and the audit as rules_need_data.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "kbwmt_open_trade", name: "60 Minute Trader Open Trade: trade against the first leg of the open, enter when the ADX turns down in the Williams %R zone, 6 point target, 17 point stop", group: "Dow open trade", session: 0,
        dir: "Long/Short", status: Status::NeedsData(WHY), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|Initial leg of the open from 9:30 EST taken the other way: down = buy, up = sell (pp.52-53)",
            "E|ADX above 20 and turning down, Williams %R in -80 to -100 (buy) or 0 to -20 (sell) in the last two minutes (pp.53-54)",
            "X|Opposite Williams %R zone or a 6 point limit; stop at most 17 points (pp.55, 57)",
        ],
        notes: NOTE, claim: claim("chart examples only", "n/a", "no trade list", "intraday", "INDU and YM, 2004") }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == "kbwmt_open_trade").then_some(("kbwmt", "Kobewka open trade", "first leg contra, ADX turn-down")) }
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

#[cfg(test)]
mod tests {
    #[test]
    fn catalogue_is_needsdata_and_owned() {
        for s in &super::catalogue() {
            assert!(s.id.starts_with("kbwmt_") && s.book == super::BOOK);
            assert!(matches!(s.status, crate::connors::Status::NeedsData(_)));
            assert!(super::family_of(s.id).is_some());
        }
    }
}
