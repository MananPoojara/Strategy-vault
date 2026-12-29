//! Tom Dorsey, "Point and Figure Charting" (4th ed., Wiley 2007; catalogue row D051140; book id `dopfc`), ch.3 "The Long Tail Down" (PDF pp.100-102; audit report audit-reads/reports/D051140.md Rule 2).
//! Daily high/low point-and-figure chart on the standard box scale (PDF p.51, same ladder as `dotip`), 3-box reversal. "To qualify for a Long Tail Down, the stock must have declined 20 or more boxes without a reversal ...
//! you take the first three-box reversal back up the chart as your action point. The stop-loss point is the Double Bottom sell signal that is set up when the stock reverses up into a column of X's ... If the stock rises from
//! your entry point, you can raise your stop to each subsequent sell signal that forms." Rule 1 of the audit (double top buy / double bottom sell, p.62) is the card `dotip_double_top`. Lane K5 (19 Dec 2026, TA category).
//! Reference authors/conv-1214/K5/dopfc/dopfc_ref.py.
use super::dotip::{level, level_low, price_of};
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "dopfc";
const ID: &str = "dopfc_long_tail_down";

const NOTE: &str = "[Declared adaptation (R4 #340/#364) + 4 counted unstated readings (#339/#400)] Printed (PDF pp.100-102, box table p.51): a daily high/low point-and-figure chart on the standard box scale (a quarter point per box up to $5, a half point from $5 to $20, one point from $20 to $100, two points from $100 to $200, four points above $200) with the 3-box reversal; Long Tail Down: the stock has declined 20 or more boxes without a reversal, the first three-box reversal back up is the action point, the stop is the Double Bottom sell signal set up when the stock reverses up into a column of X's, and the stop is raised to each subsequent sell signal that forms (the book plays it for trading, not investing, and prefers calls). The book prints the Apple example only, no trade list or statistics, so nothing is compared. Run on the US ETFs in the vault, whose prices are real dollar prices (a fixed dollar scale on split-adjusted stock prices is not read, R4 #166). Unstated: (1) the chart starts with the first close as an X and a day is one chart move, and 'declined 20 boxes' is read as an O column holding 20 or more boxes (top box to bottom box, both counted) when the reversal up forms; (2) the entry is a stop at the lower edge of the third box of the new X column (the price that makes the 3-box reversal, price_of(bottom + 3)), filled there or at the open if it gaps through; while an X column extends only the day's high counts and the day's low is ignored (the trend takes precedence over the reversal, as in the book), and the entry bar is never tested for the exit, so the same-bar entry-and-exit share is 0 by construction; (3) the stop is the box below the bottom of the last O column (a fall of the current O column below the previous O column's bottom, filled there or at the open if it gaps through), which is the same line as the double bottom sell, so it rises as each new X column is followed by a higher O column; (4) long only, one unit, no costs, no target (the book lets profits run), a long open at the end of the data is marked at the last close.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Dorsey Long Tail Down: after a 20-box fall, buy the first 3-box reversal up, stop at the double bottom sell signal, raised to each later sell signal", group: "Dorsey · Point and Figure Charting", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|Standard scale: \"1/4 point per box from $0 to $5, 1/2 point per box from $5 to $20, 1 point per box from $20 to $100, 2 points per box from $100 to $200, 4 points per box above $200\"; 3-box reversal, daily high and low (PDF p.51)",
            "E|\"When a stock has declined 20 boxes or more, you take the first three-box reversal back up the chart as your action point.\" (PDF p.101)",
            "X|\"The stop-loss point is the Double Bottom sell signal that is set up when the stock reverses up into a column of X's ... you can raise your stop to each subsequent sell signal that forms.\" (PDF pp.101-102)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("dopfc_long_tail_down", "P&F Long Tail Down", "standard box scale, 3-box reversal, 20-box tail")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("rev", "Reversal in boxes (printed 3)", 3., 1., 6., 1.), p("tail", "Boxes in the down column (printed 20)", 20., 5., 40., 1.)])
}

type Cols = Vec<(bool, i64, i64)>; // (is X, lowest box, highest box)

/// Adds a day to the chart; true when it started a new column.
fn step(cols: &mut Cols, hb: i64, lb: i64, rev: i64) -> bool {
    let cur = cols.last_mut().unwrap();
    let new = if cur.0 {
        if hb > cur.2 { cur.2 = hb; None } else { (lb <= cur.2 - rev).then(|| (false, lb, cur.2 - 1)) }
    } else if lb < cur.1 { cur.1 = lb; None } else { (hb >= cur.1 + rev).then(|| (true, cur.1 + 1, hb)) };
    let created = new.is_some();
    cols.extend(new);
    created
}

/// True right after an up reversal whose O column before it had `tail` or more boxes.
fn tail_reversal(cols: &Cols, created: bool, tail: i64) -> bool {
    let n = cols.len();
    created && cols[n - 1].0 && n >= 2 && cols[n - 2].2 - cols[n - 2].1 + 1 >= tail
}

/// Every day a Long Tail Down buy signal prints, whether or not a position is open.
pub(crate) fn tail_buys(x: &Ctx, from: usize, to: usize, rev: i64, tail: i64) -> Vec<usize> {
    let mut cols: Cols = vec![(true, level(x.c[from]), level(x.c[from]))];
    (from + 1..=to).filter(|&i| { let created = step(&mut cols, level(x.h[i]), level_low(x.l[i]), rev); tail_reversal(&cols, created, tail) }).collect()
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let rev = p.get("rev").copied().unwrap_or(3.).round().max(1.) as i64;
    let tail = p.get("tail").copied().unwrap_or(20.).round().max(1.) as i64;
    let mut cols: Vec<(bool, i64, i64)> = vec![(true, level(x.c[from]), level(x.c[from]))];
    let mut pos: Option<(usize, f64)> = None;
    let mut out: Vec<Trade> = Vec::new();
    for i in from + 1..=to {
        let (hb, lb) = (level(x.h[i]), level_low(x.l[i]));
        let n0 = cols.len();
        let old_lo = cols[n0 - 1].1;
        let created = step(&mut cols, hb, lb, rev);
        let n = cols.len();
        let cur = cols[n - 1];
        if pos.is_none() {
            // the first reversal up after an O column of `tail` or more boxes: the entry is the lower edge of the third box (the 3-box reversal price)
            if tail_reversal(&cols, created, tail) {
                let line = price_of(cols[n - 2].1 + rev);
                pos = Some((i, x.o[i].max(line)));
            }
        } else if !cur.0 {
            // a double bottom sell signal: the current O column passes below the previous O column's bottom (the trailing stop)
            if let Some(ps) = (0..n - 1).rev().find(|&k| !cols[k].0) {
                if cur.1 < cols[ps].1 && (created || old_lo >= cols[ps].1) {
                    let (e, epx) = pos.take().unwrap();
                    out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: epx, w: 1.0 }], exit_i: i, exit_px: x.o[i].min(price_of(cols[ps].1 - 1)), reason: "double bottom sell signal (stop)".into(), entry_kind: "stop", signal_i: e, open: false, exits: vec![] });
                }
            }
        }
    }
    if let Some((e, epx)) = pos { out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: epx, w: 1.0 }], exit_i: to, exit_px: x.c[to], reason: "open".into(), entry_kind: "stop", signal_i: e, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(days: &[(f64, f64)]) -> Vec<Row> {
        days.iter().enumerate().map(|(i, (h, l))| Row { ticker: "T".into(), date: format!("2000-01-{:02}", i + 3), open: (*h + *l) / 2.0, high: *h, low: *l, close: *h - 0.1, volume: None }).collect()
    }
    #[test]
    fn a_20_box_fall_then_the_first_reversal_buys_and_the_double_bottom_stops() {
        // $20-$100 band, one point per box. Fall 80.5 -> 59.0 (21 boxes, no reversal), reverse up on 63.5 (past 3 boxes above the low box 59): buy at 62.0 (the lower edge of the third box, the reversal price, is price_of(59+3))
        // then X to 66, O 62.5 (low 62.5 reads 63 = 66-3), X 64.5 (not a new box), O to 58.0: below the first O column's bottom 59 -> double bottom sell at 58.0
        let days = [(80.5, 80.2), (70.5, 65.2), (60.5, 59.0), (61.5, 59.9), (63.5, 60.5), (66.5, 64.5), (65.5, 62.5), (64.5, 63.5), (63.0, 58.0)];
        let r = rows(&days);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1, "{:?}", t.iter().map(|t| (t.legs[0].i, t.exit_i, t.legs[0].px, t.exit_px)).collect::<Vec<_>>());
        assert_eq!(t[0].legs[0].i, 4);
        assert_eq!(tail_buys(&x, 0, r.len() - 1, 3, 20), [4]);
        assert!((t[0].legs[0].px - 62.0).abs() < 1e-9 && (t[0].exit_px - 58.0).abs() < 1e-9 && t[0].exit_i == 8);
        // a 10-box fall is not a tail
        let r2 = rows(&[(80.5, 80.2), (70.5, 70.2), (70.0, 69.5), (73.5, 70.5), (77.5, 73.5)]);
        let x2 = Ctx::new(&r2, &r2, &[]);
        assert!(run(ID, &x2, 0, r2.len() - 1, &Params::new()).unwrap().is_empty());
        assert!(run("x", &x, 0, 3, &Params::new()).is_none());
        // a low between two box lines fills only the box above it (R4 #1051): low 59.5 = box 60, so the reversal price is 63, not 62
        let r3 = rows(&[(80.5, 80.2), (70.5, 65.2), (60.5, 59.5), (61.5, 60.1), (63.5, 60.5)]);
        let x3 = Ctx::new(&r3, &r3, &[]);
        assert!((run(ID, &x3, 0, r3.len() - 1, &Params::new()).unwrap()[0].legs[0].px - 63.0).abs() < 1e-9);
    }
}
