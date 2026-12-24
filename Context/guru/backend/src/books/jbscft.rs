//! Jake Bernstein, 'Seasonal Concepts in Futures Trading' (Wiley 1986), ch.6 'Key Seasonal Date Trading', Figure 6-3 (list of illustrations p.xvii; table printed on pp.72-73 of the scan): the key date trade in July oats,
//! sell short on 2/13, cover on 3/23, with an 11% closing-basis stop loss of the entry price (printed 1967-1984 trade table, cumulated profit 88.70 cents).
//! Book id `jbscft`. Lane K1 (catalogue-1214, D015906). Independent reference authors/conv-1123/K1/cat1214/jbscft_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "jbscft";
const ID: &str = "jbscft_oats_0213";
const ID_CU: &str = "jbscft_copper_0123";
const ID_LB: &str = "jbscft_lumber_1115";
/// Lane K6 (R4 #736 (2)): another book (Cycles of Profit, book id jbcop) on the same key-date engine.
const ID_FEB: &str = "jbcop_copper_0207";
/// (id, entry month-day, exit month-day, direction, printed stop %): Figures 6-3 (oats, short) and 6-4 (copper, long) of the book.
const KEYS: &[(&str, &str, &str, f64, f64)] = &[(ID, "02-13", "03-23", -1.0, 11.0), (ID_CU, "01-23", "02-21", 1.0, 8.0), (ID_LB, "11-15", "12-23", 1.0, 10.0), (ID_FEB, "02-07", "02-18", 1.0, 6.0)];
pub const NOTE_FEB: &str = "[Declared adaptation (R4 #340) + 1 card-specific unstated choice] The book prints (Figure 6.3, printed p.79): 'Long March Copper on the close of trading 02/07 with a 6% stop loss close only, or exit on close 02/18', with a table of 24 years (1966-1989): 18 winners, 6 losers, average trade 1.84, cumulative 44.15 cents ($11,037.50). Run on the Norgate copper continuous contract (&HG, data from 1978-04-27), the nearby contract, not the March contract the book trades. The 1980-1989 entry prices and profits equal the print to the cent; 1979 does not (entry 86.10 against 86.70, +4.00 against +3.00). A date that is not a trading day moves to the next one (as the printed table does). The one unstated choice: the 6% is taken on the unadjusted entry close and laid below the back-adjusted entry. No costs.";
pub const NOTE_CU: &str = "[Declared adaptation (R4 #340) + 1 card-specific unstated choice] The book prints (Figure 6-4, p.73, pdf p.101; the caption reads 'July Copper') a key seasonal date trade: buy at the close of 1/23, sell at the close of 2/21, 8% stop loss of the entry price (closing basis, p.74), with a table of 20 years (1966-1985; buy price, sell price, profit, running total 89.05 cents). Run on the Norgate copper continuous contract (&HG, data from 1978-04-27), the nearby contract, not the July contract the book trades: the printed prices cannot be reproduced; printed vs ours is recorded in the gate text (R4 #368). Same engine as the oats card: the stop is on a closing basis, the trade is sold at the first close after entry at or below the entry close minus 8% of the unadjusted entry close, and the entry and the 2/21 exit are at the close. A date that is not a trading day moves to the next trading day (printed on p.74 as the rule, not counted). Unstated, labelled (1): the 8% is taken on the unadjusted entry close and laid on the back-adjusted entry (engine bars are back-adjusted) Series: the engine bars are back-adjusted, so a profit in points equals the unadjusted profit while no roll falls inside the window; copper does not reproduce the printed profits because the book trades the July contract and the held series is the nearby contract (no roll-free match, 1985 differs in sign). The reference checks the code (entry, stop and exit mechanics), not the labelled stop-base reading, which it shares. Entry, stop test and exit are all closes, so there is no same-bar both-levels case (R4 #175). The stop fires on a close strictly beyond the level (the book: 'must close below stop loss').";

pub const NOTE: &str = "[Declared adaptation (R4 #340) + 2 card-specific unstated choices] The book prints (Figure 6-3): 'Key Seasonal Date Trade in July Oats, Selling Short on 2/13 and Covering Short on 3/23 with an 11% Stop Loss of Entry Price', with a table of 18 years (1967-1984) giving sell price, buy price, profit and a running total (88.70 cents). Run on the Norgate Oats continuous contract (data from 1978-04-26), which is the nearby contract, not the July contract the book trades: the printed prices cannot be reproduced and the printed profits are not compared. The stop is on a closing basis as printed on p.74 ('STOP LOSS IS CLOSING BASIS'): the trade is covered at the first close on or after the day after entry that is at or above the entry close plus 11%, filled at that close, and the entry and the cover on 3/23 are also at the close. Unstated, labelled (2): (1) a date that is not a trading day moves to the next trading day (the printed 1980 cover is 3/24, the Monday after the Sunday 3/23); (2) the 11% is taken on the unadjusted entry close (the engine's bars are back-adjusted) and laid on the adjusted entry Series: the engine bars are back-adjusted, so a profit in points equals the unadjusted profit while no roll falls inside the window; oats uses the nearby contract, not the July contract the book trades, so the printed profits differ by the contract spread. The reference checks the code (entry, stop and exit mechanics), not the labelled stop-base reading, which it shares. Entry, stop test and exit are all closes, so there is no same-bar both-levels case (R4 #175). The stop fires on a close strictly beyond the level (the book: 'must close below stop loss'); the oats card, as first published, also fires on an exact tie (K1's reference).";

pub const NOTE_LB: &str = "[Declared adaptation (R4 #340) + 1 card-specific unstated choice] The book prints (Figure 6-6, p.74, pdf p.102): 'Key Seasonal Date Trade\u{2014}January Lumber', START DATE 11/15, END DATE 12/23, STOP LOSS 10.00%, buy at the close of the entry date, sell at the close of the exit date, closing-basis stop (p.74 rules), with a printed table of 1970-1983 trades (the scan prints the January contract of the following year). Run on the Norgate random length lumber continuous contract (&LBS, data from 1979-03-21), the nearby contract, not the January contract the book trades: the printed prices cannot be reproduced; printed vs ours is in the gate text (R4 #368). The stop is on a closing basis: the trade is sold at the first close after entry at or below the entry close minus 10% of the unadjusted entry close, and the entry and the 12/23 exit are at the close. A date that is not a trading day moves to the next trading day (printed on p.74 as the rule, not counted). Unstated, labelled (1): the 10% is taken on the unadjusted entry close and laid below the back-adjusted entry (engine bars are back-adjusted) Series: the engine bars are back-adjusted, so a profit in points equals the unadjusted profit while no roll falls inside the window; lumber reproduces the printed 1979-83 profits to the cent because the nearby contract in 15 Nov-23 Dec is the January contract the book trades (no roll in the window). The reference checks the code (entry, stop and exit mechanics), not the labelled stop-base reading, which it shares. Entry, stop test and exit are all closes, so there is no same-bar both-levels case (R4 #175). The stop fires on a close strictly beyond the level (the book: 'must close below stop loss').";

pub fn catalogue() -> Vec<StrategyDef> {
    let mut v = vec![StrategyDef { id: ID, name: "Bernstein key seasonal date trade in oats: short 13 February, cover 23 March, 11% stop", group: "Bernstein · Seasonal Concepts in Futures Trading", session: 0,
        dir: "Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"Key Seasonal Date Trade in July Oats, Selling Short on 2/13\" (Figure 6-3)",
            "X|\"Covering Short on 3/23 with an 11% Stop Loss of Entry Price\""],
        notes: NOTE, claim: None }];
    v.push(StrategyDef { id: ID_CU, name: "Bernstein key seasonal date trade in copper: buy 23 January, sell 21 February, 8% stop", group: "Bernstein · Seasonal Concepts in Futures Trading", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"Key Seasonal Date Trade\u{2014}July Copper\", START DATE 1/23 (Figure 6-4, p.73): trade entered on the close of the ideal entry date (p.74 rule 1)",
            "X|END DATE 2/21 on the close; \"STOP LOSS = 8.00%\", closing basis (p.74 rules 2-3)"],
        notes: NOTE_CU, claim: None });
    v.push(StrategyDef { id: ID_LB, name: "Bernstein key seasonal date trade in January lumber: buy 15 November, sell 23 December, 10% stop", group: "Bernstein \u{b7} Seasonal Concepts in Futures Trading", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"Key Seasonal Date Trade\u{2014}January Lumber\", START DATE 11/15 (Figure 6-6, p.74): trade entered on the close of the ideal entry date (p.74 rule 1)",
            "X|END DATE 12/23 on the close; \"STOP LOSS = 10.00%\", closing basis (p.74 rules 2-3)"],
        notes: NOTE_LB, claim: None });
    v.push(StrategyDef { id: ID_FEB, name: "Bernstein key date trade in March copper: buy 7 February, sell 18 February, 6% stop", group: "Cycles of Profit (ch.6 key date seasonals)", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "jbcop",
        rules: &[
            "E|\"Long March Copper on the close of trading 02/07\" (Figure 6.3, p.79)",
            "X|\"with a 6% stop loss close only, or exit on close 02/18\""],
        notes: NOTE_FEB, claim: None });
    v
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { if id == ID_FEB { return Some((ID_FEB, "Bernstein February copper key date", "calendar trade with a percent stop")); } KEYS.iter().any(|k| k.0 == id).then_some((if id == ID { "jbscft_oats_0213" } else if id == ID_CU { "jbscft_copper_0123" } else { "jbscft_lumber_1115" }, "Bernstein key seasonal date trade", "calendar trade with a percent stop")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let k = KEYS.iter().find(|k| k.0 == id)?;
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("stop", if id == ID { "Stop loss, % of the entry price (printed 11)" } else if id == ID_CU { "Stop loss, % of the entry price (printed 8)" } else if id == ID_FEB { "Stop loss, % of the entry price (printed 6)" } else { "Stop loss, % of the entry price (printed 10)" }, k.4, 1., 30., 0.5)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let k = KEYS.iter().find(|k| k.0 == id)?;
    if from >= to || to >= x.r.len() { return None; }
    let stop_pct = p.get("stop").copied().unwrap_or(k.4) / 100.0;
    let d = |i: usize| x.r[i].date.as_str();
    let mut out = Vec::new();
    let years: Vec<i32> = { let (a, b) = (d(from)[..4].parse::<i32>().ok()?, d(to)[..4].parse::<i32>().ok()?); (a..=b).collect() };
    for y in years {
        let (s, e) = (format!("{y}-{}", k.1), format!("{y}-{}", k.2));
        let Some(i) = (from..=to).find(|&i| d(i) >= s.as_str()) else { continue };
        let Some(j) = (from..=to).find(|&i| d(i) >= e.as_str()) else { continue };
        if i >= j || d(i)[..4] != *y.to_string() { continue; }
        let entry = x.c[i];
        // the engine's futures bars are back-adjusted (oats 559 vs 149 in 1980): the stop distance is 11% of the unadjusted entry price (RAW.Close), laid on the adjusted entry
        let raw = x.series("RAW.Close").map_or(entry, |r| r[i]);
        let stop = entry - k.3 * stop_pct * raw; // short: above the entry, long: below
        let end = format!("{}/{}", &k.2[..2].trim_start_matches('0'), &k.2[3..].trim_start_matches('0'));
        let mut exit = (j, x.c[j], format!("{} on {}", if k.3 < 0.0 { "cover" } else { "sell" }, end));
        for m in i + 1..=j {
            // oats keeps K1's at-or-beyond tie (its 5% variant has one tie); the book says "close below"
            if k.3 * (x.c[m] - stop) < 0.0 || (id == ID && x.c[m] == stop) { exit = (m, x.c[m], format!("{}% stop (close)", stop_pct * 100.0)); break; }
        }
        out.push(Trade { dir: k.3, legs: vec![Leg { i, px: entry, w: 1.0 }], exit_i: exit.0, exit_px: exit.1, reason: exit.2, entry_kind: "close", signal_i: i, open: false, exits: vec![] });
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
