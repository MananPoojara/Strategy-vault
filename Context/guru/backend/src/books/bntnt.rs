//! Mr Naked Trader (Robbie Burns), "The Naked Trader" (Harriman House, 2nd edition printed 2007; D054093): "First (and I do this most years): I buy the FTSE 100 Index in early/mid December and I sell in early January to take advantage of the fact the FTSE usually rises in this time period"
//! (Part 4 "Trading Strategies / Trading Tips - Times Of The Year", p.174, pdf p.185); the worked example is "in 2005, I bought the FTSE at 5495 on 15 December and sold on 12 January at 5735 for an excellent profit of 240 points".
//! Book id `bntnt`. Lane K5 (16 Dec 2026). One card on the Norgate continuous FTSE 100 future (futures.rs CARDS_K5BN).
use crate::connors::{Ctx, Leg, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "bntnt";
pub const ID: &str = "bntnt_ftse_dec_jan";
pub fn reviewed(id: &str) -> bool { id == ID }

const NOTE: &str = "[Printed calendar rule; unverified] \"I buy the FTSE 100 Index in early/mid December and I sell in early January to take advantage of the fact the FTSE usually rises in this time period. I usually just make a simple FTSE 100 spread bet long, with a stop loss in place\"; example: \"in 2005, I bought the FTSE at 5495 on 15 December and sold on 12 January at 5735 for an excellent profit of 240 points\" (p.174). 3 unstated choices (R4 #339), each a labelled reading: (1) the entry is the close of 15 December and the exit the close of 12 January, the book's own example dates, each the first session on or after the date; (2) no stop loss is applied, because the author gives no stop level for this trade (a 'stop loss in place' is stated but never sized); (3) the future is the Norgate continuous FTSE 100 contract (the author trades a spread bet on the index), close to close, no costs. The one printed trade (2005, 5495 to 5735) is a spread bet on the cash index and is not reproduced exactly.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Naked Trader Christmas trade: long the FTSE 100 from 15 December to 12 January", group: "Naked Trader · times of the year", session: 0, dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "E|\"I buy the FTSE 100 Index in early/mid December\" (p.174); the example buys on 15 December (\"in 2005, I bought the FTSE at 5495 on 15 December\")",
            "X|\"and I sell in early January\"; the example sells on 12 January (\"sold on 12 January at 5735 ... a profit of 240 points\"); the stop loss the author mentions is not sized, so none is used"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some((ID, "Naked Trader · times of the year", "calendar")) }
pub fn params(_id: &str) -> Option<Vec<crate::connors::ParamDef>> { None }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let n = x.r.len();
    let first_from = |date: &str, lo: usize| -> usize { lo + x.r[lo..].partition_point(|r| r.date.as_str() < date) };
    let y0: i32 = x.r[0].date[..4].parse().ok()?;
    let y1: i32 = x.r[n - 1].date[..4].parse().ok()?;
    let mut out = Vec::new();
    for y in y0..=y1 {
        let d0 = format!("{y:04}-12-15");
        let e = first_from(&d0, 0);
        if e >= n || x.r[e].date[..4] != format!("{y:04}") || e < from || e >= to { continue; }
        if crate::day_number(&x.r[e].date) - crate::day_number(&d0) > 7 { continue; } // the file starts later: not the printed trade
        let xi = first_from(&format!("{:04}-01-12", y + 1), e);
        if xi >= n { continue; }
        let (xi, open) = if xi <= to { (xi, false) } else { (to, true) };
        out.push(Trade { dir: 1.0, legs: vec![Leg { i: e, px: x.c[e], w: 1. }], exit_i: xi, exit_px: x.c[xi], reason: if open { "open".into() } else { "12 January close".into() },
            entry_kind: "close", signal_i: e, open, exits: vec![] });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn buys_mid_december_and_sells_mid_january() {
        let mut rows = vec![]; let (mut y, mut m, mut d) = (2000, 1u32, 3u32);
        for i in 0..3000 { rows.push(Row { ticker: "T".into(), date: format!("{y:04}-{m:02}-{d:02}"), open: 100. + i as f64, high: 101. + i as f64, low: 99. + i as f64, close: 100. + i as f64, volume: None }); d += 1; if d > 28 { d = 1; m += 1; if m > 12 { m = 1; y += 1; } } }
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(ID, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5);
        for z in &t { assert!(x.r[z.legs[0].i].date[5..] >= *"12-15" && z.exit_i > z.legs[0].i && (z.open || x.r[z.exit_i].date[5..] >= *"01-12")); }
        assert!(run("bntnt_x", &x, 0, 5, &Params::new()).is_none());
    }
}
