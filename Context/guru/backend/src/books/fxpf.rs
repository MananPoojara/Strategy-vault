//! "Forex Point & Figure Trading Formula" (Forex Impact / Sharptrade Partners, course ebook; catalogue row D044793; book id `fxpf`), the Triple Top and Triple Bottom formations (PDF pp.8-9 construction and objectives,
//! pp.19-24): chart = 5 pip box, 3-box reversal; "The setup for the triple top occurs when the market creates a new high and then tests that high two more times"; "The Triple Top entry occurs when the price breaks the
//! resistance line by one box size"; stop "one box below the lowest low of the columns that make up the Triple Top formation"; exit at the horizontal count (columns in the consolidation) or vertical count (boxes high to
//! low in the consolidation) price objective added to the entry; the Triple Bottom is the mirror. Lane K3 (19 Dec 2026, TA category). Reference authors/conv-1123/K3/fxpf/fxpf_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "fxpf";
const ID: &str = "fxpf_triple";

const NOTE: &str = "[Declared adaptation (R4 #340/#364, box scaling #380) + 4 counted unstated readings (#339/#400)] Printed (PDF pp.8-9, 19-24): a point-and-figure chart of 5 pip boxes with the 3-box reversal (5 x 3 = 15 pips); Triple Top setup: a new high tested two more times, which forms the resistance line; entry when the price breaks the resistance line by one box; stop one box below the lowest low of the columns that make up the formation; price objectives: the horizontal count (the number of columns within the consolidation area before the breakout, added as boxes to the entry) or the vertical count (the boxes from the highest to the lowest within the consolidation, added to the entry); the Triple Bottom is the exact mirror (short). The book is written for spot forex; it prints worked chart examples (HC objective 11 boxes and VC objective 9 boxes in its triple top example) and no trade list or test result, so no figure is compared. Run on the Norgate Euro FX, British pound and Swiss franc continuous futures (1 pip = 0.0001). Unstated, four readings: (1) the box: the book's 5 pip box suits its intraday charts, on daily bars a day moves 60 to 100 pips and the 5 pip chart never repeats a column top (no triple top in 21 years on the euro (measured before the R4 #1051 box-low fix), 1,277 X columns and 12 equal consecutive pairs), so the daily run uses a 50 pip box (option p.pips, 5 pips gives no trades); (2) chart construction: the daily high and low, a column of Xs is extended when the high fills a new box and only otherwise is the low tested for a reversal (mirror in a column of Os), one chart move a day, the box ladder anchored at price 0; (3) the formation is three consecutive X columns (O columns for the bottom) whose tops (bottoms) lie in the same box, and the consolidation area is every column from the first of the three to the last column before the breakout, the horizontal count being that number of columns and the vertical count the boxes from its highest to its lowest box; (4) the exit is the horizontal count objective by default (option p.obj = 1 for the vertical count), the stop is the lower edge of the box one below the lowest box of the consolidation (for a short, the price at which the box above the highest box fills). Engine conventions, not counted: orders fill at their level or at the open if it gaps through, the stop is tested before the target on the same day, and the stop and target act from the day after the entry (on the entry bar itself the stop or target would have been touched in 0 of the 38 entries, measured before the R4 #1051 box-low fix). A trade open at the end of the data is marked at the last close. One unit, no costs. An O box is filled only when the low has reached its price (PDF p.9: with 5 pip boxes and a 3-box reversal, the reversal is plotted at its fifteenth pip; R4 #1051).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Point-and-figure Triple Top / Triple Bottom breakout, 5 pip box, 3-box reversal (Forex Impact)", group: "Forex Impact · Point & Figure Trading Formula", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Using a 5 pip box and a 3 box reversal (5 pip box size * 3 box reversal size = 15 pips).\" (PDF pp.8-9)",
            "E|\"The setup for the triple top chart formation occurs, when the market creates a new high and then test that high two more times. ... The Triple Top entry occurs when the price breaks the resistance line by one box size.\" (PDF pp.20-21); the Triple Bottom mirrors it (PDF p.24)",
            "X|\"The stop loss would be placed one box below the lowest low of the columns that make up the Triple Top formation.\" (PDF p.22); exit at the horizontal count (columns in the consolidation) or vertical count (boxes in the consolidation) price objective from the entry (PDF pp.9, 23)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("fxpf_triple", "P&F triple top and bottom", "5 pip box, 3-box reversal, count objective")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("pips", "Box size in pips (printed 5 for intraday charts; 50 on daily bars, 1 pip = 0.0001)", 50., 1., 200., 1.), p("rev", "Reversal in boxes (printed 3)", 3., 1., 6., 1.), p("obj", "Price objective: 0 = horizontal count, 1 = vertical count", 0., 0., 1., 1.)])
}

struct Col { up: bool, lo: i64, hi: i64, first: usize }

/// Box of a low: an O box counts only when the low has reached its price (PDF p.9, the reversal plots at its fifteenth pip).
fn box_low(v: f64, box_px: f64) -> i64 { (v / box_px - 1e-9).ceil() as i64 }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let box_px = g("pips", 50.).max(1.).round() * 0.0001;
    let rev = g("rev", 3.).round().max(1.0) as i64;
    let vc = g("obj", 0.) >= 0.5;
    let bi = |v: f64| (v / box_px + 1e-9).floor() as i64;
    let bl = |v: f64| box_low(v, box_px);
    let mut cols: Vec<Col> = vec![Col { up: true, lo: bi(x.c[from]), hi: bi(x.c[from]), first: from }];
    // position: (dir, entry bar, entry px, stop, target)
    let mut pos: Option<(f64, usize, f64, f64, f64)> = None;
    let mut out: Vec<Trade> = Vec::new();
    let mk = |d: f64, e: usize, epx: f64, t: usize, tpx: f64, why: &str, kind: &'static str, open: bool| Trade { dir: d, legs: vec![Leg { i: e, px: epx, w: 1.0 }], exit_i: t, exit_px: tpx, reason: why.into(), entry_kind: kind, signal_i: e, open, exits: vec![] };
    for i in from + 1..=to {
        // 1. exits of an open position act from the day after the entry
        if let Some((d, e, epx, stop, tgt)) = pos {
            if i > e {
                let (hit_stop, hit_tgt) = if d > 0. { (x.l[i] <= stop, x.h[i] >= tgt) } else { (x.h[i] >= stop, x.l[i] <= tgt) };
                if hit_stop && !(d * (x.o[i] - tgt) >= 0.) { let px = if d > 0. { x.o[i].min(stop) } else { x.o[i].max(stop) }; out.push(mk(d, e, epx, i, px, "stop below the formation", "stop", false)); pos = None; }
                else if hit_tgt { let px = if d > 0. { x.o[i].max(tgt) } else { x.o[i].min(tgt) }; out.push(mk(d, e, epx, i, px, "price objective reached", "stop", false)); pos = None; }
            }
        }
        // 2. update the chart
        let (hb, lb) = (bi(x.h[i]), bl(x.l[i]));
        let n0 = cols.len();
        let (old_hi, old_lo) = (cols[n0 - 1].hi, cols[n0 - 1].lo);
        let cur = &mut cols[n0 - 1];
        let mut new_col: Option<Col> = None;
        if cur.up {
            if hb > cur.hi { cur.hi = hb; } else if lb <= cur.hi - rev { new_col = Some(Col { up: false, lo: lb, hi: cur.hi - 1, first: i }); }
        } else if lb < cur.lo { cur.lo = lb; } else if hb >= cur.lo + rev { new_col = Some(Col { up: true, lo: cur.lo + 1, hi: hb, first: i }); }
        let created = new_col.is_some();
        if let Some(c) = new_col { cols.push(c); }
        // 3. the day a column breaks one box through the line of a triple top or bottom (flat only)
        if pos.is_some() { continue; }
        let n = cols.len();
        let same: Vec<usize> = (0..n).rev().filter(|&k| cols[k].up == cols[n - 1].up).take(4).collect(); // newest first: the current column and the three before it
        if same.len() < 4 { continue; }
        let (cur_c, a) = (&cols[same[0]], same[3]);
        if cols[n - 1].up {
            let r = cols[same[1]].hi;
            if cols[same[2]].hi == r && cols[a].hi == r && cur_c.hi >= r + 1 && (created || old_hi <= r) {
                let region = &cols[a..=n - 2];
                let lowest = region.iter().map(|c| c.lo).min().unwrap();
                let entry = ((r + 1) as f64) * box_px;
                let boxes = if vc { r - lowest + 1 } else { region.len() as i64 };
                pos = Some((1., i, x.o[i].max(entry), ((lowest - 1) as f64) * box_px, entry + boxes as f64 * box_px));
            }
        } else {
            let s = cols[same[1]].lo;
            if cols[same[2]].lo == s && cols[a].lo == s && cur_c.lo <= s - 1 && (created || old_lo >= s) {
                let region = &cols[a..=n - 2];
                let highest = region.iter().map(|c| c.hi).max().unwrap();
                let entry = ((s - 1) as f64) * box_px;
                let boxes = if vc { highest - s + 1 } else { region.len() as i64 };
                pos = Some((-1., i, x.o[i].min(entry), ((highest + 1) as f64) * box_px, entry - boxes as f64 * box_px));
            }
        }
    }
    if let Some((d, e, epx, _, _)) = pos { out.push(mk(d, e, epx, to, x.c[to], "open", "stop", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn a_triple_top_breaks_out_and_reaches_its_horizontal_count_objective() {
        // 5 pip boxes (0.0005), 3-box reversal, daily (high box, low box), price = box x 0.0005 + 0.0001. Columns: X 99-105, O 102-104, X 103-105 (2nd top 105), O 102-104, X 103-105 (3rd top 105), O 102-104,
        // then day 8 starts an X column that reaches box 106: breakout of the line one box above (entry at 106 x 0.0005 = 0.0530, the open 0.0516 is lower), consolidation = 6 columns, lowest box 99, stop 98 x 0.0005
        let px = |b: i64| b as f64 * 0.0005 + 0.0001;
        // a low that stops short of a box price does not fill it
        assert_eq!((box_low(102.0 * 0.0005, 0.0005), box_low(102.0 * 0.0005 + 0.0001, 0.0005)), (102, 103));
        let days: [(i64, i64); 10] = [(99, 99), (105, 99), (104, 102), (103, 102), (105, 103), (104, 102), (105, 103), (103, 102), (106, 103), (112, 108)];
        let mut r: Vec<Row> = Vec::new();
        for (i, (h, l)) in days.iter().enumerate() {
            let open = if i == 8 { px(103) } else if i == 9 { px(107) } else { px(*l) };
            r.push(Row { ticker: "T".into(), date: format!("2000-01-{:02}", i + 1), open, high: px(*h), low: px(*l) - 0.0002, close: px(*h), volume: None });
        }
        let x = Ctx::new(&r, &r, &[]);
        let mut p = Params::new(); p.insert("pips".into(), 5.);
        let t = run(ID, &x, 0, r.len() - 1, &p).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].i, t[0].exit_i, t[0].dir), (8, 9, 1.0));
        assert!((t[0].legs[0].px - 0.0530).abs() < 1e-9 && (t[0].exit_px - 0.0560).abs() < 1e-9 && !t[0].open); // objective = 106 + 6 columns = box 112
        // vertical count: 105 - 99 + 1 = 7 boxes, objective box 113 is not reached on day 9: the trade stays open and is marked at the last close
        p.insert("obj".into(), 1.);
        let v = run(ID, &x, 0, r.len() - 1, &p).unwrap();
        assert_eq!(v.len(), 1);
        assert!(v[0].open && (v[0].exit_px - px(112)).abs() < 1e-9);
        assert!(run("x", &x, 0, 3, &p).is_none());
    }
}
