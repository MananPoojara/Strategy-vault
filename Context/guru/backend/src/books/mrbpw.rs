//! Arthur A. Merrill, "Behavior of Prices on Wall Street" (2nd ed. revised, The Analysis Press 1984; catalogue row D013826). Book id `mrbpw`. Ch20 "Behavior in Trends", Fig. 20.1 The Five Percent Penetration Method (pdf p.33, Appendix B pdf p.40):
//! ignore all swings below 5 percent; "SELL on a Downward Penetration of a Turning Point", "BUY on an Upward Penetration of a Turning Point"; tested on the DJ Industrials 1897-1939, 12.3 percent a year against 3.5 percent buy and hold. Lane K3 (16 Dec 2026).
use crate::books::lc3::Pos;
use crate::books::lwicw::{holiday, Hol};
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "mrbpw";
const ID: &str = "mrbpw_five_pct";
/// R4 #749.3: ch.8 "Behavior through the Seasons", Fig. 8.1 (pdf p.10, printed p.12).
pub const JL: &str = "mrbpw_july_labor";
const JL_NOTE: &str = "UNVERIFIED: the book says the Dow rose in this period in 66.2% of the years 1897-1983. On Dow Jones Industrial Average (Norgate $DJI 1896-2020), choose that series for those years, ours is 57 of 86 years, 66.3%, close but not the printed figure (the 86 leave out 1914: the exchange closed on 31 July 1914, but this card does trade 1914, selling at the last close before the closure, a loss, giving 57 of 87 = 65.5%). Unstated choices, both holidays being closed days: (1) buy at the close of the first trading day after 4 July (the last close before it gives 61.6% or 65.1% with the two sales below, without 1914); (2) sell at the close of the last trading day before Labor Day (the first close after it, with the buy above, gives 58 of 86 = 67.4%, without 1914). The dates are calendar dates known in advance. SPX (from 1983) is a declared application. The Rosh Hashana sale printed beside it (54%, called not statistically significant) is not taken.";

const NOTE: &str = "[Declared adaptation (R4 #340) + 3 counted unstated choices (#339/#400)] Printed (pdf p.33, p.40): Dow's theory put into numbers by ignoring all swings below a specified level; with a 5 percent filter an upper point A is a valid turning point when prices have retreated to 5 percent below A, a low B when prices have reversed 5 percent up from B (Appendix B Fig. B1); BUY on an upward penetration of a (confirmed) turning point, SELL on a downward penetration of one (Fig. 20.1); tested on the DJ Industrials over 43 years, 1897-1939: buy and hold 3.5 percent a year, the 5 percent filter 12.3 percent a year, not adjusted for commissions. Ours runs the daily index series held (DJI, SPX, and others), 2000 onward is not the book's period, so the printed percentages are not compared. Choices: (1) penetration and the 5 percent swings are judged on closes (the DJIA had only closes before 1928); a buy needs a close above the last confirmed peak, a sell a close below the last confirmed trough; (2) SELL means leaving the market (long or flat); p.short = 1 reverses to short (labelled option); (3) the order is filled at the next open after the signal close. Equal values are not a penetration. No costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Five percent penetration method: buy above the last 5 percent peak, sell below the last 5 percent trough", group: "Dow theory filters", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|Ignore all swings below 5 percent: a peak is a valid turning point once prices retreat 5 percent below it, a trough once prices reverse 5 percent up from it (pdf p.40, Fig. B1)",
            "E|\"BUY on an Upward Penetration of a Turning Point\" (Fig. 20.1, pdf p.33)",
            "X|\"SELL on a Downward Penetration of a Turning Point\" (Fig. 20.1, pdf p.33); p.short = 1 goes short instead of flat",
        ],
        notes: NOTE, claim: None },
        StrategyDef { id: JL, name: "Summer rally: buy on July Fourth, sell on Labor Day", group: "Holidays", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &["E|\"Buy on July Fourth and sell on Labor Day and pay your expenses for the year.\" This recommendation has been checked for every year back to 1897 (printed p.12)",
            "X|Sell on Labor Day (same sentence; the exchange is closed, so at the last close before it)"],
        notes: JL_NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { match id { ID => Some(("mrbpw", "Merrill five percent penetration", "5 percent swing filter, turning-point penetration")), JL => Some(("mrbpw_july_labor", "Merrill July Fourth to Labor Day", "summer rally calendar window")), _ => None } }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id == JL { return Some(vec![]); }
    if id != ID { return None; }
    Some(vec![ParamDef { key: "pct", label: "Swing filter, percent (5)", def: 5., min: 1., max: 30., step: 0.5 }, ParamDef { key: "short", label: "1 = go short on a sell signal instead of flat", def: 0., min: 0., max: 1., step: 1. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if (id != ID && id != JL) || from >= to || to >= x.r.len() { return None; }
    if id == JL { return Some(summer(x, from, to)); }
    let f = p.get("pct").copied().unwrap_or(5.) / 100.;
    let neg: i8 = if p.get("short").copied().unwrap_or(0.) >= 0.5 { -1 } else { 0 };
    let c = &x.c;
    let (mut hi, mut lo) = (c[from], c[from]);
    // mode 0 = undecided, 1 = tracking a running high, -1 = tracking a running low
    let mut mode = 0i8;
    let (mut peak, mut trough): (Option<f64>, Option<f64>) = (None, None);
    let mut cur = 0i8;
    let mut tgt = vec![0i8; to + 1];
    for i in from..=to {
        let v = c[i];
        // penetration signals use the turning points confirmed before this close
        if peak.is_some_and(|pk| v > pk) { cur = 1; } else if trough.is_some_and(|tr| v < tr) { cur = neg; }
        tgt[i] = cur;
        // update the swing filter with this close
        match mode {
            0 => {
                if v > hi { hi = v; } if v < lo { lo = v; }
                if v <= hi * (1. - f) { peak = Some(hi); mode = -1; lo = v; }
                else if v >= lo * (1. + f) { trough = Some(lo); mode = 1; hi = v; }
            }
            1 => { if v > hi { hi = v; } else if v <= hi * (1. - f) { peak = Some(hi); mode = -1; lo = v; } }
            _ => { if v < lo { lo = v; } else if v >= lo * (1. + f) { trough = Some(lo); mode = 1; hi = v; } }
        }
    }
    Some(super::rbtie::target_trades(x, &tgt, from, to, true, "five percent penetration signal"))
}

/// Buy the first close after 4 July, sell the last close before Labor Day.
fn summer(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let mut pos = Pos::new();
    for i in from..=to {
        let d = x.r[i].date.as_str();
        let y: i32 = d[0..4].parse().unwrap_or(0);
        let (j4, ld) = (holiday(Hol::July4, y), holiday(Hol::Labor, y));
        let last_before = x.r.get(i + 1).is_some_and(|r| r.date.as_str() >= ld.as_str());
        if pos.side() > 0. { if last_before { pos.exit(i, x.c[i], "Labor Day"); } continue; }
        if d > j4.as_str() && !last_before && d < ld.as_str() && i > 0 && x.r[i - 1].date.as_str() <= j4.as_str() { pos.enter(1., i, x.c[i], "July Fourth"); }
    }
    pos.done(to, x.c[to])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn july_labor_one_holding_a_year() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(JL, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty() && t.iter().all(|t| { let d = &r[t.legs[0].i].date[5..]; d > "07-04" && d < "07-12" }));
    }
    #[test]
    fn mrbpw_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty() && t.iter().all(|t| t.exit_i >= t.legs[0].i));
    }
}
