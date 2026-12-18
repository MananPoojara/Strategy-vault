//! "A Better Way to Make Money" (Triple Zone Trading System), D044894, chapters "The Triple Zone System" and "The Triple Zones Charted" (printed pp.61-79) and the wheat chapter: the centre line is the middle of the last major advance, the normal zone is one third of that advance wide, below it a stock is always a purchase, above it always a sale.
//! Book id `tzone`. Four counted unstated readings, listed in NOTE. Independent check authors/catalog-1214/K2w/tzone_ref.py. Lane K2 (catalogue 1214, 17 Dec 2026). Long only ("the policy of this book is against short-selling").
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const BOOK: &str = "tzone";
pub const ID: &str = "tzone_zones";
pub fn reviewed(id: &str) -> bool { id == ID }

pub const NOTE: &str = "[Four counted unstated readings (R4 #339); declared adaptation R4 #340] The book draws the zones by eye on a 3-point reversal chart: the centre line is \"the center level between the top and bottom of each major advance\", placed \"on the nearest dollar line\", the normal zone is \"one-third of the major advance from bottom to top\" with a width that divides half and half (22, 24, 26), \"below the normal zone the stock is always a purchase, and above the normal zone it is always a sale\"; buy one third first, the next third 3 points lower and the final third another 3 down; policy against short selling. Coded as printed: nearest-dollar centre, even-dollar width, three lots, buy at or below the lower edge, sell everything at or above the upper edge, long only. Counted unstated readings: (1) the 3-point reversal chart is a percentage zigzag of 10 percent on closes (3 points on a stock of about 30); (2) a major advance or decline is a zigzag leg of at least 40 percent of its start; (3) 3 points between lots is 10 percent of the previous lot price, the next lot bought only on a close at or below that level; (4) a zone is reset only when the opposite reversal is confirmed (no look-ahead). Labelled engine conventions, not counted: signal at the close and fill at the next open, one position, no costs; a partly filled position holds the unbought thirds in cash. The dollar rounding is applied to the split-adjusted series, so a low-priced adjusted stock gets the 2-dollar minimum width and few signals (AAPL 1980-2020: 4 trades). Declared omissions (not coded, uncounted): the U.S. Steel market filter, the 3-4 cent stop of the wheat chapter and the short side.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Triple Zone System: buy below the normal zone, sell above it", group: "Triple Zone Trading System",
        session: 0, dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"The dotted center line ... is nothing more than the center level between the top and bottom of each major advance.\" \"How wide is the zone? It is one-third of the major advance from bottom to top.\"",
            "E|\"below the normal zone the stock is always a purchase\"",
            "X|\"above the normal zone it is always a sale\""],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some(("tzone", "Triple Zone", "centre line and normal zone of the last major advance")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    reviewed(id).then(|| vec![ParamDef { key: "swing", label: "Reversal that turns the chart (0.10 of price)", def: 0.10, min: 0.03, max: 0.3, step: 0.01 }, ParamDef { key: "major", label: "Smallest major leg (0.40 of its start)", def: 0.40, min: 0.1, max: 1.0, step: 0.05 }, ParamDef { key: "round", label: "1 = centre line on the nearest dollar line, width on an even number of dollars (book, p.68-69); 0 = unrounded", def: 1., min: 0., max: 1., step: 1. }, ParamDef { key: "lots", label: "Lots: one third at the first buy, each next third one step (3 points, 10 percent of the price) lower (book p.77); 1 = a single lot", def: 3., min: 1., max: 3., step: 1. }])
}

/// centre line on the nearest dollar line and the width on an even number of dollars (at least 2), as the book prints; unrounded when `rnd` is false
fn zn(ce: f64, w: f64, rnd: bool) -> (f64, f64) { if rnd { (ce.round(), ((w / 2.).round() * 2.).max(2.)) } else { (ce, w) } }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (rev, major, rnd, nl) = (g("swing"), g("major"), g("round") >= 0.5, g("lots").round().clamp(1., 3.) as usize);
    let (o, c) = (&x.o, &x.c);
    let mut out = vec![];
    // zigzag on closes
    let (mut dir, mut ext, mut start) = (0i8, c[from], c[from]); // start = price at the start of the leg in progress
    let (mut lo, mut hi) = (c[from], c[from]);
    let mut zone: Option<(f64, f64)> = None; // (lower edge, upper edge)
    let mut inpos: Option<(Vec<(usize, f64)>, usize)> = None; // (lots (bar, price), signal bar)
    let trade = |lots: &[(usize, f64)], sig: usize, xi: usize, xp: f64, why: &str, open: bool| Trade { dir: 1., legs: lots.iter().map(|&(i, px)| Leg { i, px, w: 1. / nl as f64 }).collect(), exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: "open", signal_i: sig, open, exits: vec![] };
    for j in from..to {
        // leg update with bar j's close (zone known at the close of j)
        if dir == 0 {
            if c[j] > hi { hi = c[j]; } if c[j] < lo { lo = c[j]; }
            if c[j] <= hi * (1. - rev) && hi > lo { dir = -1; start = hi; ext = c[j]; }
            else if c[j] >= lo * (1. + rev) { dir = 1; start = lo; ext = c[j]; }
        } else if dir > 0 {
            if c[j] > ext { ext = c[j]; }
            if c[j] <= ext * (1. - rev) {
                if (ext - start) / start >= major { let (ce, w) = zn((ext + start) / 2., (ext - start) / 3., rnd); zone = Some((ce - w / 2., ce + w / 2.)); }
                dir = -1; start = ext; ext = c[j];
            }
        } else {
            if c[j] < ext { ext = c[j]; }
            if c[j] >= ext * (1. + rev) {
                if (start - ext) / start >= major { let (ce, w) = zn((start + ext) / 2., (start - ext) / 3., rnd); zone = Some((ce - w / 2., ce + w / 2.)); }
                dir = 1; start = ext; ext = c[j];
            }
        }
        if let Some((lo_e, hi_e)) = zone {
            let first = inpos.as_ref().map(|q| q.0[0].0);
            match inpos.as_mut() {
                None if c[j] <= lo_e => { inpos = Some((vec![(j + 1, o[j + 1])], j)); }
                Some(q) if c[j] >= hi_e && j >= q.0[0].0 => { let (l, s_) = (q.0.clone(), q.1); out.push(trade(&l, s_, j + 1, o[j + 1], "zone", false)); inpos = None; }
                Some(q) if q.0.len() < nl && c[j] <= q.0[q.0.len() - 1].1 * (1. - rev) && Some(j + 1) > first => { q.0.push((j + 1, o[j + 1])); }
                _ => {}
            }
        }
    }
    if let Some((l, s_)) = inpos { out.push(trade(&l, s_, to, c[to], "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unknown_id_is_refused() {
        let r: Vec<crate::Row> = (0..40).map(|i| crate::Row { ticker: "X".into(), date: format!("{:05}", i), open: 100., high: 101., low: 99., close: 100., volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        assert!(run("tzone_x", &x, 0, 30, &Params::new()).is_none());
    }
}
