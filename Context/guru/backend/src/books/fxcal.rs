//! Anduril Analytics, "Opportunities in Forex Calendar Trading Patterns" (Special Research Report, 2006): the calendar hold trades the report states with results,
//! (1) sell USD/JPY from the start to the end of August every year (pdf pp.62, 72, 179: about 2,300 pips 1999-2005, 0 up years in 7, average -329 pips) and
//! (2) buy GBP/USD on Mondays in December, open to close (pdf pp.8, 27: 31 observations, 73 percent right, +40 pips a trade). Research share Forex calendar report;
//! catalogue book D058158, audit report authors/catalog-1214/audit-reads/reports/D058158.md. Book id `fxcal`. Lane K2 (catalogue 1214, 16 Dec 2026).
//! Independent check authors/catalog-1214/K2w/fxcal_ref.py. Daily FX rules run on the Norgate currency futures (back-adjusted), registered in futures.rs.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const REVIEWED: &[&str] = &["fxcal_aug_jpy", "fxcal_dec_mon_gbp"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE_AUG: &str = "[Declared readings; 3 card-specific unstated choices, numbered one per item] (1) Short USD/JPY is long the yen future (dollars per yen, the inverse quote): the card buys the Norgate Japanese Yen future at the open of the first trading day of August and sells at the close of the last trading day of August, every year. (2) The Norgate series is back-adjusted and has a futures session, not the report's spot quote; no spread or commission (the report cites a 5-pip spread for its weekday trades). (3) A year whose August is not complete in the data is marked at the last close (open). No stop, no target (the report states none). The report's result (about 2,300 pips on USD/JPY over 1999-2005 and a drawdown of a bit over 200 pips, average -329 pips a year, 0 up years in 7) is set beside the card's seven-year count in the gate row, as a direction and a year count, not a pip match (R4 #368).";
const NOTE_DEC: &str = "[Declared readings; 3 card-specific unstated choices, numbered one per item] (1) Buy the Norgate British Pound future at the open of every Monday in December and sell at that day's close (a Monday holiday has no bar). (2) The Norgate series is back-adjusted with a futures session, not the report's spot quote; no spread or commission. (3) The book's figures are 31 observations, 73 percent on the right side and +40 pips a shot (pdf pp.8, 27, 1999-2005): the card's count, win rate and average are set beside them in the gate row (R4 #368). No stop, no target.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![
        StrategyDef { id: "fxcal_aug_jpy", name: "Anduril calendar: short USD/JPY (long the yen future) from the first to the last trading day of August", group: "Forex calendar trading patterns (August USD/JPY, pdf pp.62, 72, 179)",
            session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "fxcal", rules: &[
                "E|\"That trade, if initiated at the start of the month and closed at the end, would have netted something around 2300 pips with a maximum in-trade drawdown of a bit over 200 pips.\" (pdf p.179): sell USD/JPY at the start of August",
                "X|closed at the end of August; \"one trading a 100,000 USD short position each year in August would have made 329 pips\" (pdf p.62; table p.72: Up:Dn 0:7)"],
            notes: NOTE_AUG, claim: None },
        StrategyDef { id: "fxcal_dec_mon_gbp", name: "Anduril calendar: buy GBP/USD on Mondays in December, open to close", group: "Forex calendar trading patterns (December Mondays GBP/USD, pdf pp.8, 27)",
            session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "fxcal", rules: &[
                "E|\"Imagine the profits which would have come from being long GBP/USD on Mondays in December over the last seven years ... on the right side of the market 73% of the time and made 40 pips a shot\" (pdf p.8; table p.27, 31 observations)",
                "X|closed the same day (a day trade): the Monday close"],
            notes: NOTE_DEC, claim: None },
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id { "fxcal_aug_jpy" => Some(("fxcal_aug_jpy", "Forex calendar: August yen", "long yen, August")), "fxcal_dec_mon_gbp" => Some(("fxcal_dec_mon_gbp", "Forex calendar: December Mondays pound", "long pound, December Mondays")), _ => None }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id { "fxcal_aug_jpy" => Some(vec![p("month", "Calendar month held (8 = August)", 8., 1., 12., 1.)]),
               "fxcal_dec_mon_gbp" => Some(vec![p("month", "Calendar month (12 = December)", 12., 1., 12., 1.), p("weekday", "Weekday, Monday = 1", 1., 1., 5., 1.)]), _ => None }
}

/// (year, month, day) from "YYYY-MM-DD" and the weekday (Monday = 1).
pub(super) fn ymd(d: &str) -> Option<(i32, u32, u32, u32)> {
    let (y, m, dd) = (d.get(0..4)?.parse::<i32>().ok()?, d.get(5..7)?.parse::<u32>().ok()?, d.get(8..10)?.parse::<u32>().ok()?);
    let (yy, mm) = if m <= 2 { (y - 1, m + 12) } else { (y, m) };
    let (k, j) = (yy.rem_euclid(100) as u32, yy.div_euclid(100) as u32);
    let h = (dd + (13 * (mm + 1)) / 5 + k + k / 4 + j / 4 + 5 * j) % 7; // 0 = Saturday
    Some((y, m, dd, (h + 5) % 7 + 1)) // Monday = 1 .. Sunday = 7
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let month = g("month").round() as u32;
    let (o, c) = (&x.o, &x.c);
    let mut out = vec![];
    if id == "fxcal_dec_mon_gbp" {
        let wd = g("weekday").round() as u32;
        for t in from..=to {
            if let Some((_, m, _, w)) = ymd(&x.r[t].date) { if m == month && w == wd { out.push(mk(1., t, o[t], "open", t, c[t], "same-day close", false, t)); } }
        }
    } else {
        let mut cur: Option<(usize, i32)> = None;
        for t in from..=to {
            let (y, m, _, _) = ymd(&x.r[t].date)?;
            if m == month {
                if cur.is_none() { cur = Some((t, y)); }
            } else if let Some((e, _)) = cur.take() { out.push(mk(1., e, o[e], "open", t - 1, c[t - 1], "last day of the month", false, e)); }
        }
        if let Some((e, _)) = cur { out.push(mk(1., e, o[e], "open", to, c[to], "open", true, e)); }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn days() -> Vec<Row> {
        let mut r = vec![]; let mut dn = 0u32;
        for y in 2000..2004 { for m in 1..=12u32 { for d in 1..=28u32 { dn += 1; let w = ymd(&format!("{y}-{m:02}-{d:02}")).unwrap().3; if w >= 6 { continue; }
            let c = 100. + (dn % 17) as f64; r.push(Row { ticker: "T".into(), date: format!("{y}-{m:02}-{d:02}"), open: c - 0.5, high: c + 1., low: c - 1., close: c, volume: None }); } } }
        r
    }
    #[test]
    fn weekday_and_months_are_right() {
        assert_eq!(ymd("2015-03-30").unwrap().3, 1); assert_eq!(ymd("2000-01-01").unwrap().3, 6); assert_eq!(ymd("2026-12-16").unwrap().3, 3);
        let r = days(); let x = Ctx::new(&r, &r, &[]);
        let a = run("fxcal_aug_jpy", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(a.len(), 4); assert!(a.iter().all(|z| x.r[z.legs[0].i].date[5..7] == *"08" && x.r[z.exit_i].date[5..7] == *"08"));
        let d = run("fxcal_dec_mon_gbp", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!d.is_empty() && d.iter().all(|z| z.exit_i == z.legs[0].i && ymd(&x.r[z.legs[0].i].date).unwrap().3 == 1));
        assert!(run("fxcal_x", &x, 0, 5, &Params::new()).is_none());
    }
}
