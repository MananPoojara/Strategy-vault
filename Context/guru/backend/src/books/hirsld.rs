//! Yale Hirsch, "Don't Sell Stocks on Monday" (1986; D013827), p.148 and Table 68 (pdf p.160), the Labor Day week forecaster.
//! Book id `hirsld`. Lane K4 (R4 #614 d). Independent reference and the printed-table comparison: authors/code-1123/k4hirs/labor.py.
use super::cbpst::{day_number, weekday};
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "hirsld";
pub const ID: &str = "hirsld_labor_week";

pub const BASIS: &str = "Hirsch, Don't Sell Stocks on Monday, Table 68: a study of the Dow Jones Industrial Average; runs on US indices, and on US ETFs as a declared application; UNVERIFIED";

const NOTE: &str = "[Unverified] When Labor Day week closes above the close before the holiday, buy at that week's last close and sell at the close of the first session on or after 30 calendar days from that week's Friday. A losing week: no position (the book says postpone purchases for thirty days; it gives no short sale). PRINTED, 1960-1985 on the Dow: right in 20 of 26 years = 9 of 12 rising weeks followed by a higher Dow one month later plus 11 of 14 falling weeks followed by a lower one. THIS CARD on the same 12 rising weeks: 8 up, not 9. The differing year is 1981: the book's 'one month later' close, 873.00, is Friday 9 October; Friday + 30 days reaches Monday 12 October, which closed at 869.48, below the week's close of 872.81. Table 68's closes recomputed on the Norgate $DJI: previous week 26 of 26, Labor Day week 24 of 26, one month later 22 of 26 to the cent (the book's own dates are Friday + 28 in the other 4 years, Monday in the 22). 3 unstated choices (R4 #339, #618): (1) the sale itself (the book gives a forecast, not a sell order); (2) the day of 'thirty days later'; (3) buying at the signal close ('at once'). Price return, no dividends, no interest on cash, no costs. US indices and ETFs; the book studies the Dow, so a run on an ETF is our application. The exchange also traded on Saturdays until 1952; our price history has no Saturday rows, so before 1952 the week ends on Friday here.";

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
    let (r, c) = (&x.r, &x.c);
    let day: Vec<i64> = r[..=to].iter().map(|r| day_number(&r.date)).collect();
    let mut out = vec![];
    let years = r[from].date[..4].parse::<i32>().ok()?..=r[to].date[..4].parse::<i32>().ok()?;
    for y in years {
        let sep1 = format!("{y}-09-01");
        let labor = day_number(&sep1) + ((8 - weekday(&sep1) as i64) % 7);
        let start = day.partition_point(|&d| d < labor);
        let after = day.partition_point(|&d| d <= labor + 4);
        // the week needs its own bars and the close before the holiday, and must be over (its Friday bar or a later bar)
        if start == 0 || after == start || day[start - 1] < labor - 7 || (after > to && day[after - 1] < labor + 4) { continue; }
        let sig = after - 1;
        if sig < from || c[sig] <= c[start - 1] { continue; }
        let t = day.partition_point(|&d| d < labor + 4 + 30);
        let (exit_i, why, open) = if t <= to { (t, "30 days · close", false) } else { (to, "open", true) };
        out.push(Trade { dir: 1., legs: vec![Leg { i: sig, px: c[sig], w: 1. }], exit_i, exit_px: c[exit_i], reason: why.into(), entry_kind: "close", signal_i: exit_i, open, exits: vec![] });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn buys_the_close_of_a_rising_labor_day_week_and_sells_the_close_thirty_days_after_its_friday() {
        // weekdays of Aug-Oct 2001 (Labor Day 3 Sep, a holiday): flat 100, then the week closes at 101
        let rows: Vec<Row> = (8..=10).flat_map(|m| (1..=30).map(move |d| format!("2001-{m:02}-{d:02}"))).filter(|d| (1..6).contains(&weekday(d)) && d != "2001-09-03")
            .map(|date| { let v = if date.as_str() < "2001-09-07" { 100. } else { 101. }; Row { ticker: "T".into(), date, open: v, high: v, low: v, close: v, volume: None } }).collect();
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(ID, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!((rows[t[0].signal_i].date.as_str(), rows[t[0].legs[0].i].date.as_str(), rows[t[0].exit_i].date.as_str()), ("2001-10-08", "2001-09-07", "2001-10-08"));
        // R4 #561: close exits and the trade still open at the end both carry signal_i = exit_i
        let open = run(ID, &x, 0, t[0].legs[0].i, &Params::new()).unwrap();
        assert!(t[0].signal_i == t[0].exit_i && open.len() == 1 && open[0].open && open[0].signal_i == open[0].exit_i && open[0].exit_i == t[0].legs[0].i);
        assert!(run(ID, &x, 0, t[0].legs[0].i - 1, &Params::new()).unwrap().is_empty()); // week not over
        let down: Vec<Row> = rows.iter().map(|r| { let mut r = r.clone(); if r.date == "2001-09-07" { r.close = 99. } r }).collect();
        assert!(run(ID, &Ctx::new(&down, &down, &[]), 0, rows.len() - 1, &Params::new()).unwrap().is_empty());
    }
}
