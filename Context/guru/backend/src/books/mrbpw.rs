//! Arthur A. Merrill, "Behavior of Prices on Wall Street" (2nd ed. revised, The Analysis Press 1984; catalogue row D013826). Book id `mrbpw`. Ch20 "Behavior in Trends", Fig. 20.1 The Five Percent Penetration Method (pdf p.33, Appendix B pdf p.40):
//! ignore all swings below 5 percent; "SELL on a Downward Penetration of a Turning Point", "BUY on an Upward Penetration of a Turning Point"; tested on the DJ Industrials 1897-1939, 12.3 percent a year against 3.5 percent buy and hold. Lane K3 (16 Dec 2026).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "mrbpw";
const ID: &str = "mrbpw_five_pct";

const NOTE: &str = "[Declared adaptation (R4 #340) + 3 counted unstated choices (#339/#400)] Printed (pdf p.33, p.40): Dow's theory put into numbers by ignoring all swings below a specified level; with a 5 percent filter an upper point A is a valid turning point when prices have retreated to 5 percent below A, a low B when prices have reversed 5 percent up from B (Appendix B Fig. B1); BUY on an upward penetration of a (confirmed) turning point, SELL on a downward penetration of one (Fig. 20.1); tested on the DJ Industrials over 43 years, 1897-1939: buy and hold 3.5 percent a year, the 5 percent filter 12.3 percent a year, not adjusted for commissions. Ours runs the daily index series held (DJI, SPX, and others), 2000 onward is not the book's period, so the printed percentages are not compared. Choices: (1) penetration and the 5 percent swings are judged on closes (the DJIA had only closes before 1928); a buy needs a close above the last confirmed peak, a sell a close below the last confirmed trough; (2) SELL means leaving the market (long or flat); p.short = 1 reverses to short (labelled option); (3) the order is filled at the next open after the signal close. Equal values are not a penetration. No costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Five percent penetration method: buy above the last 5 percent peak, sell below the last 5 percent trough", group: "Dow theory filters", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|Ignore all swings below 5 percent: a peak is a valid turning point once prices retreat 5 percent below it, a trough once prices reverse 5 percent up from it (pdf p.40, Fig. B1)",
            "E|\"BUY on an Upward Penetration of a Turning Point\" (Fig. 20.1, pdf p.33)",
            "X|\"SELL on a Downward Penetration of a Turning Point\" (Fig. 20.1, pdf p.33); p.short = 1 goes short instead of flat",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("mrbpw", "Merrill five percent penetration", "5 percent swing filter, turning-point penetration")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![ParamDef { key: "pct", label: "Swing filter, percent (5)", def: 5., min: 1., max: 30., step: 0.5 }, ParamDef { key: "short", label: "1 = go short on a sell signal instead of flat", def: 0., min: 0., max: 1., step: 1. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mrbpw_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty() && t.iter().all(|t| t.exit_i >= t.legs[0].i));
    }
}
