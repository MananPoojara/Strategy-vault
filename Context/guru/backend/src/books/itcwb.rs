//! Fontanills & Gentile, 'The Index Trading Course Workbook' (research share USB HDD 2/tRADING KNO-2/George A.Fontanills & Tom Gentile - The Index Trading Course WorkBook/the index trading course workbook.pdf),
//! Chapter 9 'System Trading' p.119: 'DIA Monthly Expiration System' (the book's worked example): short DIA at the close the day before expiration Friday
//! when the Dow Jones Industrial Average and DIA both closed lower that day; buy back at the next close or when the shares climb more than 1 percent.
//! Book id `itcwb`. Lane K2 (catalogue 14 Dec 2026, D056918). Independent reference authors/catalog-1214/K2/itcwb_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use crate::Row;
use std::collections::BTreeMap;

pub const BOOK: &str = "itcwb";
const ID: &str = "itcwb_dia_expiry";

const NOTE: &str = "[4 card-specific unstated choices (R4 #339)] The workbook prints: 'Enter a $2,000 short position in DIA at the close of trading the day before (usually Thursday) DIA options' last trading day prior to expiration (usually Friday). Close the DIA position by buying back the DIA shares at the close the next day or if the shares climb more than 1 percent during the day.' Condition: the $INDU Index and the DIA ETF close lower the day before expiration. The book says the system was 'created for this exercise (but not implemented)'. Choices: (1) 'close lower' = the close is below the previous close (the text's 'marginally lower' sets no size); the Dow index is the held DJI series on the same date, a day without a DJI bar makes no signal; (2) expiration = the last bar on or before the month's third Friday within that week, so a holiday Friday moves it to Thursday and the entry to Wednesday; (3) the 1 percent is measured from the entry price (the entry-day close); a rise to that level fills at the level, a day that opens above it fills at the open (the book says the stop does not protect against a gap); (4) the $2,000 size changes no percentage return and is not modelled. Run on the DIA ETF only. UNVERIFIED: the book prints no result.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "DIA monthly expiration system: short the close before expiry after a lower Dow close", group: "Fontanills & Gentile · Index Trading Course Workbook", session: 0,
        dir: "Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"when the INDU Index and DIA ETF close lower the day prior to expiration\" (p.119)",
            "E|\"Enter a $2,000 short position in DIA at the close of trading the day before (usually Thursday) DIA options' last trading day prior to expiration (usually Friday).\"",
            "X|\"Close the DIA position by buying back the DIA shares at the close the next day or if the shares climb more than 1 percent during the day.\""],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("itcwb_dia_expiry", "DIA monthly expiration system", "calendar system")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![ParamDef { key: "stop", label: "Buy-back if the shares climb more than this percent (printed 1)", def: 1., min: 0.25, max: 5., step: 0.25 }])
}

fn dow(d: &str) -> i64 {
    let (y, m, dd): (i64, i64, i64) = (d[0..4].parse().unwrap_or(0), d[5..7].parse().unwrap_or(1), d[8..10].parse().unwrap_or(1));
    let t = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if m < 3 { y - 1 } else { y };
    (y + y / 4 - y / 100 + y / 400 + t[(m - 1) as usize] + dd) % 7
}
fn third_friday(d: &str) -> i64 { let first = dow(&format!("{}-01", &d[..7])); 1 + (5 - first + 7) % 7 + 14 }
/// Expiration bar: the last bar on or before the month's third Friday, within that week.
fn is_expiration(r: &[Row], i: usize) -> bool {
    let d = &r[i].date;
    let (fri, dd): (i64, i64) = (third_friday(d), d[8..10].parse().unwrap_or(0));
    if dd > fri || dd <= fri - 7 { return false; }
    if dd == fri { return true; }
    match r.get(i + 1) { Some(n) => n.date[..7] != d[..7] || n.date[8..10].parse::<i64>().unwrap_or(99) > fri, None => false }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    // the rule is the DIA ETF's (gate `allowed` and the instrument policy keep other tickers out); any other series simply has no signal
    if from >= to || to >= x.r.len() || x.r[0].ticker != "DIA" { return Some(Vec::new()); }
    let Some(data) = crate::books::rotation::PRELOADED.get() else { return Some(Vec::new()) };
    let Some(dj_rows) = data.get("DJI") else { return Some(Vec::new()) };
    let dji: BTreeMap<&str, f64> = dj_rows.iter().map(|r| (r.date.as_str(), r.close)).collect();
    let stop = p.get("stop").copied().unwrap_or(1.) / 100.;
    let mut out = Vec::new();
    for t in from.max(1)..=to {
        let dj = |k: usize| dji.get(x.r[k].date.as_str()).copied();
        // t is the day before the expiration bar t + 1
        if t + 1 >= x.r.len() || !is_expiration(&x.r, t + 1) { continue; }
        let (Some(a), Some(b)) = (dj(t), dj(t - 1)) else { continue };
        if !(a < b && x.c[t] < x.c[t - 1]) { continue; }
        let e = t + 1;
        let ep = x.c[t];
        if e > to { out.push(Trade { dir: -1., legs: vec![Leg { i: t, px: ep, w: 1. }], exit_i: to, exit_px: x.c[to], reason: "open".into(), entry_kind: "close", signal_i: t, open: true, exits: vec![] }); continue; }
        let lvl = ep * (1. + stop);
        let (px, why) = if x.o[e] > lvl { (x.o[e], "gap above the 1 percent level: buy back at the open") } else if x.h[e] > lvl { (lvl, "shares climbed more than 1 percent: buy back") } else { (x.c[e], "expiration day close") };
        out.push(Trade { dir: -1., legs: vec![Leg { i: t, px: ep, w: 1. }], exit_i: e, exit_px: px, reason: why.into(), entry_kind: "close", signal_i: t, open: false, exits: vec![] });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rows(dates: &[&str]) -> Vec<Row> { dates.iter().map(|d| Row { ticker: "DIA".into(), date: d.to_string(), open: 1., high: 1., low: 1., close: 1., volume: None }).collect() }
    #[test]
    fn expiration_bar_moves_to_thursday_on_a_holiday_friday() {
        // 2008-03-21 (third Friday) was Good Friday: no bar, so Thursday 2008-03-20 is the expiration bar
        let r = rows(&["2008-03-18", "2008-03-19", "2008-03-20", "2008-03-24"]);
        assert!(is_expiration(&r, 2) && !is_expiration(&r, 1));
        let r = rows(&["2024-06-19", "2024-06-20", "2024-06-21", "2024-06-24"]);
        assert!(is_expiration(&r, 2) && !is_expiration(&r, 1));
        assert_eq!(third_friday("2024-06-03"), 21);
    }
}
