//! "A Better Way to Make Money" (Triple Zone Trading System), D044894, chapters "The Triple Zone System" and "The Triple Zones Charted" (printed pp.61-79) and the wheat chapter: the centre line is the middle of the last major advance, the normal zone is one third of that advance wide, below it a stock is always a purchase, above it always a sale.
//! Book id `tzone`. HELD (lead 23:55, R4 #339): more than four unstated readings, each coded and listed in NOTE. Independent check authors/catalog-1214/K2w/tzone_ref.py. Lane K2 (catalogue 1214, 17 Dec 2026). Long only ("the policy of this book is against short-selling").
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const BOOK: &str = "tzone";
pub const ID: &str = "tzone_zones";
pub fn reviewed(id: &str) -> bool { id == ID }

pub const NOTE: &str = "[HELD: more than four unstated readings (R4 #339), each coded and listed; declared adaptation R4 #340] The book draws the zones by eye on a 3-point reversal chart: the centre line is \"the center level between the top and bottom of each major advance\", the normal zone is \"one-third of the major advance from bottom to top\", \"below the normal zone the stock is always a purchase, and above the normal zone it is always a sale\"; scale into three lots 3 points apart; policy against short selling. Readings coded: (1) the 3-point reversal chart is a percentage zigzag of 10 percent of the running extreme on closes (3 points on a stock of about 30); (2) a major advance (or decline) is a zigzag leg of at least 40 percent of its start, taken the moment the opposite reversal is confirmed, and the zone is only reset then (no look-ahead); (3) centre line = middle of the last major leg, width = one third of its size, no rounding to the dollar or to an even width; (4) buy when the close is at or below the lower edge of the normal zone (centre minus half the width), sell when the close is at or above the upper edge; (5) one lot, fully invested, no scaling in 3 points apart and no sell-in-parts; (6) signal at the close, fill at the next open. The market filter (U.S. Steel), the 3-4 cent stop of the wheat chapter and the short side are not coded. Labelled engine conventions, not counted: one position, no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Triple Zone System: buy below the normal zone, sell above it (HELD)", group: "Triple Zone Trading System",
        session: 0, dir: "Long", status: Status::NotTestable("HELD (lead 23:55): coded with six labelled readings, more than the four R4 #339 allows (the major advances are picked by eye on a 3-point chart, the zone width and reset, the one-lot scale, the order timing); not counted and no result published; see the note and authors/catalog-1214/K2w/tzone_ref.py"),
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"The dotted center line ... is nothing more than the center level between the top and bottom of each major advance.\" \"How wide is the zone? It is one-third of the major advance from bottom to top.\"",
            "E|\"below the normal zone the stock is always a purchase\"",
            "X|\"above the normal zone it is always a sale\""],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some(("tzone", "Triple Zone", "centre line and normal zone of the last major advance")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    reviewed(id).then(|| vec![ParamDef { key: "swing", label: "Reversal that turns the chart (0.10 of price)", def: 0.10, min: 0.03, max: 0.3, step: 0.01 }, ParamDef { key: "major", label: "Smallest major leg (0.40 of its start)", def: 0.40, min: 0.1, max: 1.0, step: 0.05 }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (rev, major) = (g("swing"), g("major"));
    let (o, c) = (&x.o, &x.c);
    let mut out = vec![];
    // zigzag on closes
    let (mut dir, mut ext, mut start) = (0i8, c[from], c[from]); // start = price at the start of the leg in progress
    let (mut lo, mut hi) = (c[from], c[from]);
    let mut zone: Option<(f64, f64)> = None; // (lower edge, upper edge)
    let mut inpos: Option<(usize, f64, usize)> = None; // (entry bar, entry price, signal bar)
    for j in from..to {
        // leg update with bar j's close (zone known at the close of j)
        if dir == 0 {
            if c[j] > hi { hi = c[j]; } if c[j] < lo { lo = c[j]; }
            if c[j] <= hi * (1. - rev) && hi > lo { dir = -1; start = hi; ext = c[j]; }
            else if c[j] >= lo * (1. + rev) { dir = 1; start = lo; ext = c[j]; }
        } else if dir > 0 {
            if c[j] > ext { ext = c[j]; }
            if c[j] <= ext * (1. - rev) {
                if (ext - start) / start >= major { let w = (ext - start) / 3.; let ce = (ext + start) / 2.; zone = Some((ce - w / 2., ce + w / 2.)); }
                dir = -1; start = ext; ext = c[j];
            }
        } else {
            if c[j] < ext { ext = c[j]; }
            if c[j] >= ext * (1. + rev) {
                if (start - ext) / start >= major { let w = (start - ext) / 3.; let ce = (start + ext) / 2.; zone = Some((ce - w / 2., ce + w / 2.)); }
                dir = 1; start = ext; ext = c[j];
            }
        }
        if let Some((lo_e, hi_e)) = zone {
            match inpos {
                None if c[j] <= lo_e => { inpos = Some((j + 1, o[j + 1], j)); }
                Some((e, ep, s)) if c[j] >= hi_e && j + 1 > e => { out.push(mk(1., e, ep, "open", j + 1, o[j + 1], "zone", false, s)); inpos = None; }
                _ => {}
            }
        }
    }
    if let Some((e, ep, s)) = inpos { out.push(mk(1., e, ep, "open", to, c[to], "open", true, s)); }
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
