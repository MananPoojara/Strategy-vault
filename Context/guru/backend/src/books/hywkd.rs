//! Hoyle, "The Game in Wall Street and How to Play It Successfully" (catalogue row D044672). Book id `hywkd`. Hint Number Twenty-Six (pdf p.73): "During the bull campaign, stocks generally sell lowest for the week on Thursday afternoon; on Fridays and Saturdays they advance and reach top
//! either on Monday or Tuesday morning. In the bull campaign buy Thursday night and Friday morning; sell Monday and Tuesday morning. Reverse this rule for a bear campaign." The campaign comes from Hint Twenty-One (p.69): "get on the bull side in the late Spring and stay there until Fall. Then reverse and take the bear side." Lane K3 (16 Dec 2026).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;

pub const BOOK: &str = "hywkd";
const ID: &str = "hywkd_hint26";

const NOTE: &str = "[4 counted unstated choices (#339/#400)] Printed (Hint 26, p.73, with Hint 21, p.69): in a bull campaign buy Thursday night and Friday morning and sell Monday and Tuesday morning; reverse for a bear campaign; the bull campaign runs from the late Spring to the Fall and the bear campaign from the Fall (the book adds a small bull campaign from mid-December to the latter part of January, not coded). Chosen: (1) the campaign calendar of Hint 21 = bull when the Thursday falls in June, July, August or September, bear in the other months (options `bs` and `be`, first and last bull month); (2) the entry is the Friday open after the Thursday ('Thursday night and Friday morning', next-open fill) and the exit is the following Monday open ('Monday and Tuesday morning'); a week without a Friday bar or a Monday bar next is skipped; (3) the bear side is the mirror: sell short at the Friday open and cover at the Monday open; (4) one position at a time, no stop (the book gives none), no costs. Declared application of the book stock rule to index, ETF or stock daily bars (R4 #340). The Simple Scale System (pdf pp.52-56) is a multi-lot grid and is not coded.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Hint 26 weekday rule: bull season buy the Friday open, sell the Monday open; bear season the reverse", group: "Calendar rules", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"As a general rule get on the bull side in the late Spring and stay there until Fall. Then reverse and take the bear side\" (Hint 21, p.69)",
            "E|\"In the bull campaign buy Thursday night and Friday morning\" (Hint 26, p.73)",
            "X|\"Sell Monday and Tuesday morning. Reverse this rule for a bear campaign\" (p.73)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("hywkd", "Hoyle weekday rule", "Thursday-buy Monday-sell by season")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("bs", "First bull-campaign month (late Spring)", 6., 4., 8., 1.), p("be", "Last bull-campaign month (to the Fall)", 9., 8., 11., 1.)])
}

fn days(d: &str) -> i64 {
    let (y, m, dd): (i64, i64, i64) = (d[0..4].parse().unwrap_or(0), d[5..7].parse().unwrap_or(1), d[8..10].parse().unwrap_or(1));
    let (yy, mm) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let era = yy.div_euclid(400); let yoe = yy - era * 400; let doy = (153 * mm + 2) / 5 + dd - 1; let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (bs, be) = (g("bs", 6.), g("be", 9.));
    let wd = |i: usize| (days(&x.r[i].date) + 3).rem_euclid(7); // 0 = Monday
    let mut out = Vec::new();
    for t in from..to {
        if wd(t) != 3 { continue; } // Thursday
        let (f, m) = (t + 1, t + 2);
        if wd(f) != 4 { continue; }
        let month: f64 = x.r[t].date[5..7].parse().unwrap_or(1.);
        let dir = if month >= bs && month <= be { 1. } else { -1. };
        // the Monday test, also for a Monday past `to` when the file has it (only its date is read)
        if m < x.r.len() && (wd(m) != 0 || days(&x.r[m].date) - days(&x.r[f].date) != 3) { continue; }
        if m > to { // the window ends on the entry Friday: still open, marked at that close (R4 #929)
            out.push(day_trade(dir, f, x.o[f], to, x.c[to], "open", "open", true));
            continue;
        }
        out.push(crate::connors::Trade { signal_i: m - 1, ..day_trade(dir, f, x.o[f], m, x.o[m], "monday open", "open", false) }); // decided on the prior close (#561)
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hywkd_days_and_runs() {
        assert_eq!(days("1970-01-01"), 0);
        let rows = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(ID, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().all(|t| t.dir == 1. || t.dir == -1.));
    }
    #[test]
    fn a_next_open_exit_signals_on_the_bar_before() {
        let rows = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(ID, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        let done: Vec<_> = t.iter().filter(|t| !t.open).collect();
        assert!(!done.is_empty() && done.iter().all(|t| t.signal_i + 1 == t.exit_i), "{done:?}");
    }
    #[test]
    fn the_window_end_keeps_the_last_trade() { // R4 #929
        let rows = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&rows, &rows, &[]);
        let all = run(ID, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        let w = all.iter().rev().find(|t| !t.open).unwrap();
        let cut = |to| run(ID, &x, 0, to, &Params::new()).unwrap().pop().unwrap();
        let (monday, friday) = (cut(w.exit_i), cut(w.legs[0].i));
        assert!(!monday.open && monday.legs[0].i == w.legs[0].i && monday.exit_i == w.exit_i);
        assert!(friday.open && friday.legs[0].i == w.legs[0].i && friday.exit_i == w.legs[0].i);
    }
    #[test]
    fn a_window_ending_before_a_holiday_monday_takes_no_trade() { // R4 #929, K1 review
        let full = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&full, &full, &[]);
        let w = run(ID, &x, 0, full.len() - 1, &Params::new()).unwrap().into_iter().rev().find(|t| !t.open).unwrap();
        let mut rows = full.clone();
        rows.remove(w.exit_i); // the Monday is now a holiday
        let x = Ctx::new(&rows, &rows, &[]);
        let cut = run(ID, &x, 0, w.legs[0].i, &Params::new()).unwrap();
        assert!(cut.iter().all(|t| t.legs[0].i != w.legs[0].i), "{:?}", cut.last());
    }
}
