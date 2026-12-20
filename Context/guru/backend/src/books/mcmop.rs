//! Lawrence G. McMillan, "McMillan on Options" (2nd ed., Wiley 2004), Ch.5 Trading Systems and Strategies, "Other Seasonal Tendencies":
//! the late-October buy point (Table 5.7) and the late-January buy point (Tables 5.8 and 5.9). Book id `mcmop`. Lane K1 (20 Dec 2026, ledger D016961).
//! Printed pages: late October pp.434-436 (pdf p.457-459), late January pp.436-439. The book S&P 500 cash index is the vault SPX (index rule, SPX only).
//! Independent check: authors/conv-1123/K1/mcmop/mcmop_ref.py (plain Python csv/datetime, written from the book text).
use super::jb624::{finish, mark_open, new_trade};
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "mcmop";
const IDS: [&str; 3] = ["mcmop_oct27", "mcmop_jan_d5", "mcmop_jan_d4"];

const NOTE_OCT: &str = "[Adapted: 1 unstated detail] Printed (p.434): buy the S&P at the close on October 27 and sell at the close on November 2 (Table 5.7, S&P cash index 1978-2003, average +11.95 points, 1.84%); 'if October 27 falls on a weekend, you buy the S&Ps at close of trading on the Friday before October 27. However, if November 2 falls on a weekend, you don't sell until the close of trading on the Monday after'. A Friday November 1 exit reproduces the printed 1985 (+4.01 vs +4.00) and 1991 (+7.12 exact) results, so the printed table seems to have used a Friday exit, but the text says Monday after a weekend, and the card keeps the text rule (October 27 to November 2); 2003 and 1984 (+2.20 vs +2.13) stay unexplained. A weekday exchange holiday on either date is not covered by the weekend sentence: the entry moves to the last trading day on or before October 27 and the exit to the first trading day on or after November 2 (same direction as the printed weekend rule). The optional trailing stop and partial profit at three points ('I would use a trailing stop ... you might want to take partial profits', p.435) are advice, not part of Table 5.7, and are not coded. Book: S&P cash index and futures; SPY and the India index are a labelled application of the same dates.";
const NOTE_JAN: &str = "[Adapted: 1 unstated detail] Printed (p.436): 'buy \"the market\" on the eighteenth trading day of January, and sell your position out at the close of trading, five days later'. Table 5.8 lists the SPX buy level (the 18th trading day's close, 2004: 1128.4 on January 28) and the level five days later (1126.5 on February 4, the fifth trading day after the buy), 1986-2004. Fills on the closes. Unstated: which bar counts as the 18th trading day when the data calendar differs from the book's (the vault SPX January calendar has bars on closed days 1984-01-02 and 1986-01-01 and lacks 1995-01-19/20; the card counts the bars it is given and the data is not edited). The author's later advice (p.438) to use options and exit after day 4 is the separate card mcmop_jan_d4 (Table 5.9, 1999-2004). Run on the SPX close.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id: &'static str, name: &'static str, rules: &'static [&'static str], notes: &'static str| StrategyDef { id, name, group: "Ch.5 Trading Systems and Strategies · Other Seasonal Tendencies", session: 0, dir: "Long",
        status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None };
    vec![
        d(IDS[0], "S&P late-October buy point: long the close of October 27, sell the close of November 2", &[
            "E|\"if you buy the S&P futures on the close of trading on October 27 and sell them on November 2\" (p.434); \"if October 27 falls on a weekend, you buy the S&Ps at close of trading on the Friday before October 27\" (p.434)",
            "X|\"if November 2 falls on a weekend, you don't sell until the close of trading on the Monday after that weekend\" (p.434): exit on the close"], NOTE_OCT),
        d(IDS[1], "S&P late-January buy point: long the close of the 18th trading day of January, sell five days later", &[
            "E|\"buy 'the market' on the eighteenth trading day of January\" (p.436): buy on that day's close",
            "X|\"sell your position out at the close of trading, five days later\" (p.436; Table 5.8 'Five Days Later'): exit on the close of the 5th trading day after the buy"], NOTE_JAN),
        d(IDS[2], "S&P late-January buy point, preferred version: exit at the end of day 4", &[
            "E|\"buy 'the market' on the eighteenth trading day of January\" (p.436): buy on that day's close",
            "X|\"the preferred system is now to be adjusted to exit after four days\" (p.439; Table 5.9 'Result at End of Day 4'): exit on the close of the 4th trading day after the buy"], NOTE_JAN),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        "mcmop_oct27" => Some(("mcmop_seasonal", "McMillan on Options: seasonal buy points", "Late October (Oct 27 - Nov 2)")),
        "mcmop_jan_d5" => Some(("mcmop_seasonal", "McMillan on Options: seasonal buy points", "Late January, exit day 5")),
        "mcmop_jan_d4" => Some(("mcmop_seasonal", "McMillan on Options: seasonal buy points", "Late January, exit day 4")),
        _ => None,
    }
}
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }

fn md(d: &str) -> (u32, u32) { (d[5..7].parse().unwrap_or(0), d[8..10].parse().unwrap_or(0)) }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if !IDS.contains(&id) || from > to || to >= x.c.len() { return None; }
    let (mut out, mut cur): (Vec<Trade>, Option<(Trade, usize)>) = (vec![], None);
    for i in from.max(1)..=to {
        let (m, dd) = md(&x.r[i].date);
        let year = &x.r[i].date[0..4];
        // trading-day number inside January, counted back from this bar so it does not depend on `from`
        let jan_n = if m == 1 { let mut k = i; while k > 0 && x.r[k - 1].date[0..7] == x.r[i].date[0..7] { k -= 1; } i - k + 1 } else { 0 };
        if let Some((_, e)) = cur.as_ref() {
            let done = match id {
                "mcmop_oct27" => (m, dd) >= (11, 2) || x.r[*e].date[0..4] != *year,
                "mcmop_jan_d5" => i >= e + 5,
                _ => i >= e + 4,
            };
            if done { let (t, _) = cur.take().unwrap(); out.push(finish(t, i, x.c[i], i, "Exit (close)")); }
            continue;
        }
        let enter = match id {
            "mcmop_oct27" => (m, dd) <= (10, 27) && m == 10 && x.r.get(i + 1).map_or(false, |n| n.date[0..4] == *year && md(&n.date) > (10, 27)),
            _ => jan_n == 18,
        };
        if enter && i < to { cur = Some((new_trade(1.0, i, x.c[i], "close", i), i)); }
    }
    mark_open(&mut out, cur.map(|c| c.0), x, to);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn bar(d: &str, c: f64) -> Row { Row { ticker: "T".into(), date: d.into(), open: c, high: c, low: c, close: c, volume: None } }
    #[test]
    fn october_weekend_rolls_back_for_entry_and_forward_for_exit() {
        // 1986: Oct 27 is a Monday (trade that day); 1980: Oct 27 Monday too. 2002: Oct 27 Sunday -> buy Friday Oct 25; Nov 2 Saturday -> sell Monday Nov 4.
        let r = vec![bar("2002-10-24", 10.), bar("2002-10-25", 11.), bar("2002-10-28", 12.), bar("2002-10-31", 12.5), bar("2002-11-01", 13.), bar("2002-11-04", 14.), bar("2002-11-05", 15.)];
        let x = Ctx::new(&r, &r, &[]);
        let t = run("mcmop_oct27", &x, 0, 6, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].i, t[0].exit_i, t[0].exit_px), (1, 5, 14.));
    }
    #[test]
    fn january_buys_the_eighteenth_trading_day_and_exits_four_or_five_days_later() {
        // 20 weekday-only January bars (Jan 1 holiday style: start Jan 2)
        let days: Vec<String> = (2..=31).filter(|d| { let w = (d + 2) % 7; w != 0 && w != 6 }).map(|d| format!("2004-01-{:02}", d)).collect();
        let mut r: Vec<Row> = days.iter().enumerate().map(|(k, d)| bar(d, 100. + k as f64)).collect();
        r.push(bar("2004-02-02", 200.));
        let x = Ctx::new(&r, &r, &[]);
        let t5 = run("mcmop_jan_d5", &x, 0, r.len() - 1, &Params::new()).unwrap();
        let t4 = run("mcmop_jan_d4", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t5[0].legs[0].i, 17);
        assert_eq!(t5[0].exit_i, 22.min(r.len() - 1));
        assert_eq!(t4[0].exit_i, 21);
    }
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "McMillan prints these dates on the S&P 500 cash index and futures. SPY and the other US and India indices, ETFs and stocks are a declared application of the same calendar dates, not the author's test.",
    basis: "McMillan on Options (2nd ed., 2004), Ch.5 Other Seasonal Tendencies, Tables 5.7-5.9, reviewed in authors/rev/REV-1220i.md with an independent plain-Python reference (K1/mcmop/mcmop_ref.py)",
};
