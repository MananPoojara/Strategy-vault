//! Jake Bernstein, 'Seasonal Concepts in Futures Trading' (Wiley 1986), ch.6 'Key Seasonal Date Trading', Figure 6-3 (list of illustrations p.xvii; table printed on pp.72-73 of the scan): the key date trade in July oats,
//! sell short on 2/13, cover on 3/23, with an 11% closing-basis stop loss of the entry price (printed 1967-1984 trade table, cumulated profit 88.70 cents).
//! Book id `jbscft`. Lane K1 (catalogue-1214, D015906). Independent reference authors/conv-1123/K1/cat1214/jbscft_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "jbscft";
const ID: &str = "jbscft_oats_0213";

pub const NOTE: &str = "[Declared adaptation (R4 #340) + 3 card-specific unstated choices] The book prints (Figure 6-3): 'Key Seasonal Date Trade in July Oats, Selling Short on 2/13 and Covering Short on 3/23 with an 11% Stop Loss of Entry Price', with a table of 18 years (1967-1984) giving sell price, buy price, profit and a running total (88.70 cents). Run on the Norgate Oats continuous contract (data from 1978-04-26), which is the nearby contract, not the July contract the book trades: the printed prices cannot be reproduced and the printed profits are not compared. The stop is on a closing basis as printed on p.74 ('STOP LOSS IS CLOSING BASIS'): the trade is covered at the first close on or after the day after entry that is at or above the entry close plus 11%, filled at that close, and the entry and the cover on 3/23 are also at the close. Unstated, labelled (2): (1) a date that is not a trading day moves to the next trading day (the printed 1980 cover is 3/24, the Monday after the Sunday 3/23); (2) the 11% is taken on the unadjusted entry close (the engine's bars are back-adjusted) and laid on the adjusted entry";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Bernstein key seasonal date trade in oats: short 13 February, cover 23 March, 11% stop", group: "Bernstein · Seasonal Concepts in Futures Trading", session: 0,
        dir: "Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"Key Seasonal Date Trade in July Oats, Selling Short on 2/13\" (Figure 6-3)",
            "X|\"Covering Short on 3/23 with an 11% Stop Loss of Entry Price\""],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("jbscft_oats_0213", "Bernstein oats key date", "calendar short with a percent stop")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("stop", "Stop loss, % of the entry price (printed 11)", 11., 1., 30., 0.5)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let stop_pct = p.get("stop").copied().unwrap_or(11.0) / 100.0;
    let d = |i: usize| x.r[i].date.as_str();
    let mut out = Vec::new();
    let years: Vec<i32> = { let (a, b) = (d(from)[..4].parse::<i32>().ok()?, d(to)[..4].parse::<i32>().ok()?); (a..=b).collect() };
    for y in years {
        let (s, e) = (format!("{y}-02-13"), format!("{y}-03-23"));
        let Some(i) = (from..=to).find(|&i| d(i) >= s.as_str()) else { continue };
        let Some(j) = (from..=to).find(|&i| d(i) >= e.as_str()) else { continue };
        if i >= j || d(i)[..4] != *y.to_string() { continue; }
        let entry = x.c[i];
        // the engine's futures bars are back-adjusted (oats 559 vs 149 in 1980): the stop distance is 11% of the unadjusted entry price (RAW.Close), laid on the adjusted entry
        let raw = x.series("RAW.Close").map_or(entry, |r| r[i]);
        let stop = entry + stop_pct * raw;
        let mut exit = (j, x.c[j], format!("cover on {}", "3/23"));
        for k in i + 1..=j {
            if x.c[k] >= stop { exit = (k, x.c[k], format!("{}% stop (close)", stop_pct * 100.0)); break; }
        }
        out.push(Trade { dir: -1.0, legs: vec![Leg { i, px: entry, w: 1.0 }], exit_i: exit.0, exit_px: exit.1, reason: exit.2, entry_kind: "close", signal_i: i, open: false, exits: vec![] });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn jbscft_one_short_per_year() {
        let r = super::super::sctraub::tests::bars(1200);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty() && t.iter().all(|q| q.dir < 0.0 && q.legs[0].i < q.exit_i));
    }
}
