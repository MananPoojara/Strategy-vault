//! Mr Naked Trader (Robbie Burns), "The Naked Trader" (Harriman House, 2nd edition printed 2007; D054093): "First (and I do this most years): I buy the FTSE 100 Index in early/mid December and I sell in early January to take advantage of the fact the FTSE usually rises in this time period"
//! (Part 4 "Trading Strategies / Trading Tips - Times Of The Year", p.174, pdf p.185); the worked example is "in 2005, I bought the FTSE at 5495 on 15 December and sold on 12 January at 5735 for an excellent profit of 240 points".
//! Book id `bntnt`. Lane K5 (16 Dec 2026): the FTSE Christmas card. Lane K2 (R4 #1028): three more remarks on times of the year (FTSE cards: futures.rs CARDS_K5BN; retail card: the XLY ETF).
use crate::connors::{Ctx, Leg, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "bntnt";
pub const ID: &str = "bntnt_ftse_dec_jan";
pub const RETAIL: &str = "bntnt_retail_december";
pub const APRIL: &str = "bntnt_ftse_april";
pub const SEPT: &str = "bntnt_ftse_september_short";
pub const POLICY_BASIS: &str = "Burns, The Naked Trader p.174: retail stocks in December. UK retailers are not held; run on the XLY consumer discretionary ETF as a declared adaptation.";

/// (id, direction, entry "MM-DD", entry is the session before it, exit "MM-DD", exit year offset, exit is the session before it, exit label)
const CALENDAR: [(&str, f64, &str, bool, &str, i32, bool, &str); 4] = [
    (ID, 1.0, "12-15", false, "01-12", 1, false, "12 January close"),
    (RETAIL, 1.0, "12-01", false, "01-05", 1, false, "early January close"),
    (APRIL, 1.0, "03-15", false, "05-01", 0, true, "end of April close"),
    (SEPT, -1.0, "09-01", true, "10-01", 0, true, "end of September close"),
];
pub fn reviewed(id: &str) -> bool { CALENDAR.iter().any(|c| c.0 == id) }
const REMARK: &str = "A remark of the author without a printed test or record of this trade.";

const NOTE: &str = "[Printed calendar rule; unverified] \"I buy the FTSE 100 Index in early/mid December and I sell in early January to take advantage of the fact the FTSE usually rises in this time period. I usually just make a simple FTSE 100 spread bet long, with a stop loss in place\"; example: \"in 2005, I bought the FTSE at 5495 on 15 December and sold on 12 January at 5735 for an excellent profit of 240 points\" (p.174). 3 unstated choices (R4 #339), each a labelled reading: (1) the entry is the close of 15 December and the exit the close of 12 January, the book's own example dates, each the first session on or after the date; (2) no stop loss is applied, because the author gives no stop level for this trade (a 'stop loss in place' is stated but never sized); (3) the future is the Norgate continuous FTSE 100 contract (the author trades a spread bet on the index), close to close, no costs. The one printed trade (2005, 5495 to 5735) is a spread bet on the cash index and is not reproduced exactly.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Naked Trader Christmas trade: long the FTSE 100 from 15 December to 12 January", group: "Naked Trader · times of the year", session: 0, dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "E|\"I buy the FTSE 100 Index in early/mid December\" (p.174); the example buys on 15 December (\"in 2005, I bought the FTSE at 5495 on 15 December\")",
            "X|\"and I sell in early January\"; the example sells on 12 January (\"sold on 12 January at 5735 ... a profit of 240 points\"); the stop loss the author mentions is not sized, so none is used"],
        notes: NOTE, claim: None },
        StrategyDef { id: RETAIL, name: "Naked Trader retail stocks in December (XLY)", group: "Naked Trader · times of the year", session: 0, dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "E|\"I also like buying retail stocks short-term, only in December\" (p.174); buy the 1 December close",
            "X|\"I\'m normally out by early January\"; sell the close of 5 January"],
        notes: "[Unverified; declared adaptation] A remark of the author without a printed test or record of this trade. 3 unstated choices (R4 #339): (1) the entry day, read as the first session on or after 1 December; (2) the exit day, the first session on or after 5 January; (3) which retailers: UK retail shares are not held, so the US consumer discretionary ETF XLY is used.", claim: None },
        StrategyDef { id: APRIL, name: "Naked Trader April lift: long the FTSE 100 from mid March through April", group: "Naked Trader · times of the year", session: 0, dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "E|\"it may be worth thinking about buying in mid March to catch the April lift\" (p.171); buy the 15 March close",
            "X|Sell the last close of April (our reading of \"the April lift\")"],
        notes: "[Unverified] A remark of the author without a printed test of this trade; the print gives only April positive 78% of years since 1971. 2 unstated choices (R4 #339): (1) entry on the first session on or after 15 March; (2) exit at the last close of April. Run on the Norgate continuous FTSE 100 future, close to close, no costs.", claim: None },
        StrategyDef { id: SEPT, name: "Naked Trader September short of the FTSE 100", group: "Naked Trader · times of the year", session: 0, dir: "Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "E|\"If you ever want to try shorting, this is the month\" (p.172); sell short the last close of August",
            "X|Cover at the last close of September"],
        notes: "[Unverified] A remark of the author without a printed test of this trade; the print gives only the September average of -1.4%. 1 unstated choice (R4 #339): which index, read as the FTSE 100 (the Norgate continuous future, close to close, no costs); entry and exit are the month itself.", claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { CALENDAR.iter().find(|c| c.0 == id).map(|c| (c.0, "Naked Trader · times of the year", "calendar")) }
pub fn params(_id: &str) -> Option<Vec<crate::connors::ParamDef>> { None }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    let &(_, dir, ein, before, xin, xyear, xbefore, label) = CALENDAR.iter().find(|c| c.0 == id)?;
    if from >= to || to >= x.r.len() { return None; }
    let n = x.r.len();
    let first_from = |date: &str, lo: usize| -> usize { lo + x.r[lo..].partition_point(|r| r.date.as_str() < date) };
    let y0: i32 = x.r[0].date[..4].parse().ok()?;
    let y1: i32 = x.r[n - 1].date[..4].parse().ok()?;
    let mut out = Vec::new();
    for y in y0..=y1 {
        let d0 = format!("{y:04}-{ein}");
        let first = first_from(&d0, 0);
        if first >= n || x.r[first].date[..4] != format!("{y:04}") || (before && first == 0) { continue; }
        if crate::day_number(&x.r[first].date) - crate::day_number(&d0) > 7 { continue; } // the file starts later: not the printed trade
        let e = if before { first - 1 } else { first };
        if e < from || e >= to { continue; }
        let after = first_from(&format!("{:04}-{xin}", y + xyear), e);
        if after >= n { continue; }
        let xi = if xbefore { after - 1 } else { after };
        let (xi, open) = if xi <= to { (xi, false) } else { (to, true) };
        out.push(Trade { dir, legs: vec![Leg { i: e, px: x.c[e], w: 1. }], exit_i: xi, exit_px: x.c[xi], reason: if open { "open".into() } else { label.into() },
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
        let month = |i: usize| &x.r[i].date[5..7];
        for (id, sign, m_in, m_out) in [(RETAIL, 1.0, "12", "01"), (APRIL, 1.0, "03", "04"), (SEPT, -1.0, "08", "09")] {
            let t = run(id, &x, 0, rows.len() - 1, &Params::new()).unwrap();
            assert!(t.len() > 5, "{id}");
            assert!(t.iter().all(|z| z.dir == sign && month(z.legs[0].i) == m_in && (z.open || month(z.exit_i) == m_out)), "{id}");
        }
        assert!(run("bntnt_x", &x, 0, 5, &Params::new()).is_none());
    }
}
