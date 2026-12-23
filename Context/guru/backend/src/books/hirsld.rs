//! Yale Hirsch, "Don't Sell Stocks on Monday" (1986; D013827), p.148 and Table 68 (pdf p.160), the Labor Day week forecaster.
//! Book id `hirsld`. Lane K4 (R4 #614 d). Independent reference and the printed-table comparison: authors/code-1123/k4hirs/labor.py.
use super::cbpst::{day_number, weekday};
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "hirsld";
pub const ID: &str = "hirsld_labor_week";

pub fn index_only() -> &'static str { "Hirsch, Don't Sell Stocks on Monday, Table 68: a study of the Dow Jones Industrial Average, run on actual indices only; UNVERIFIED" }

const NOTE: &str = "[Unverified] When the four-day week after Labor Day closes above the close before the holiday, buy at the next session's open and sell at the open of the first session on or after 30 calendar days from that week's Friday. A losing week: no position (the book says postpone purchases for thirty days; it gives no short sale). PRINTED, 1960-1985 on the Dow: right in 20 of 26 years = 9 of 12 rising weeks followed by a higher Dow one month later plus 11 of 14 falling weeks followed by a lower one; only the 9 of 12 are this card's trades. Table 68's closes recomputed on the Norgate $DJI: previous week 26 of 26, Labor Day week 24 of 26, one month later 22 of 26 to the cent. 1 unstated choice (R4 #339): the day of 'thirty days later'. Price return, no dividends, no interest on cash, no costs. The exchange also traded on Saturdays until 1952; our price history has no Saturday rows, so before 1952 the week ends on Friday here.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Hirsch Labor Day week: buy after a rising week, hold one month", group: "Hirsch Don't Sell Stocks on Monday · Seasonal", session: 0, dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "E|\"If there is a net gain that week, buy at once\" (p.148)",
            "X|\"knowing the market will probably be higher thirty days later\" (p.148); Table 68 \"One Month Later\"",
            "F|\"Should the market decline that week, postpone your purchases for thirty days\" (p.148): no position"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == ID).then_some((ID, "Hirsch Labor Day week", "buy after a rising week"))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> { (id == ID).then(Vec::new) }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let (r, o, c) = (&x.r, &x.o, &x.c);
    let day: Vec<i64> = r[..=to].iter().map(|r| day_number(&r.date)).collect();
    let mut out = vec![];
    let years = r[from].date[..4].parse::<i32>().ok()?..=r[to].date[..4].parse::<i32>().ok()?;
    for y in years {
        let sep1 = format!("{y}-09-01");
        let labor = day_number(&sep1) + ((8 - weekday(&sep1) as i64) % 7);
        let start = day.partition_point(|&d| d < labor);
        let after = day.partition_point(|&d| d <= labor + 4);
        // the week needs its own bars, the close before the holiday, and a later bar to fill on
        if start == 0 || after == start || after > to || day[start - 1] < labor - 7 { continue; }
        let sig = after - 1;
        if sig < from || c[sig] <= c[start - 1] { continue; }
        let t = day.partition_point(|&d| d < labor + 4 + 30);
        let (exit_i, exit_px, why, open) = if t <= to { (t, o[t], "30 days", false) } else { (to, c[to], "open", true) };
        out.push(Trade { dir: 1., legs: vec![Leg { i: after, px: o[after], w: 1. }], exit_i, exit_px, reason: why.into(), entry_kind: "open", signal_i: sig, open, exits: vec![] });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn buys_only_after_a_rising_labor_day_week_and_sells_thirty_days_after_its_friday() {
        // weekdays of Aug-Oct 2001 (Labor Day 3 Sep, a holiday): flat 100, then the week closes at 101
        let rows: Vec<Row> = (8..=10).flat_map(|m| (1..=30).map(move |d| format!("2001-{m:02}-{d:02}"))).filter(|d| (1..6).contains(&weekday(d)) && d != "2001-09-03")
            .map(|date| { let v = if date.as_str() < "2001-09-07" { 100. } else { 101. }; Row { ticker: "T".into(), date, open: v, high: v, low: v, close: v, volume: None } }).collect();
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(ID, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!((rows[t[0].signal_i].date.as_str(), rows[t[0].legs[0].i].date.as_str(), rows[t[0].exit_i].date.as_str()), ("2001-09-07", "2001-09-10", "2001-10-08"));
        let down: Vec<Row> = rows.iter().map(|r| { let mut r = r.clone(); if r.date == "2001-09-07" { r.close = 99. } r }).collect();
        assert!(run(ID, &Ctx::new(&down, &down, &[]), 0, rows.len() - 1, &Params::new()).unwrap().is_empty());
    }
}
