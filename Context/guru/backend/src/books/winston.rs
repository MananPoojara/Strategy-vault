//! Wayne L. Winston, "Microsoft Excel Data Analysis and Business Modeling" (catalogue D050827), chapter 12, Figure 12-3 (.chm text page 58):
//! the 15-month moving-average rule on the S&P index (R4 #753.3). Book id `winston`. Lane K1. Reference: authors/conv-1123/winston/ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "winston";
pub const ID: &str = "winston_ma15m";

const NOTE: &str = "UNVERIFIED: the book's result (profit of 1,319.75 index points against 849.45 for buy and hold, April 1872 to October 2002, no costs) is not reproduced: the daily S&P series before 1928 is not held. Unstated choices: (1) the page says only \"monthly value of the S&P Index\"; here a month's value is the average of its daily closes, because the sheet's last value fits the October 2002 average (854.63 = 849.45 + the April 1872 value 5.18, both in Shiller's monthly-average file) and not that month's last close (885.76); parameter value = 1 takes the month-end close instead; (2) the buy or sell fills at the next session's open after the month's last trading day (the $SPX file has no real opens before 1962, where the open is that day's close, so there the fill is the next close; its open repeats the previous close on 94% of days in 1962-1981 and 58% in 1982-2020); (3) the card starts invested at the first month with 15 months before it, as the book's sheet does in April 1872 (\"Let's assume we first owned the stock\"). A value equal to the average changes nothing, as printed. Over the full files the rule TRAILS buy and hold (index points, no costs or dividends, from the first purchase): S&P 500 Index (Norgate $SPX) 1929-2020 2,723.98 against 3,400.97; SPX 1984-2026 6,256.85 against 7,211.54; SPY 1994-2026 599.94 against 686.94. It is ahead only up to the book's end date on the $SPX file (1,263.77 against 859.77, May 1929 to October 2002). Choose the $SPX series for the long history (it ends 4 September 2020). A run on SPX starts where its opens are real (2014, R4 #844); the SPX 1984-2026 figure above was measured before that limit. A chosen start date inside an invested stretch waits for the next switch.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "S&P 500 against its 15-month average: buy above, sell below", group: "Winston · 15-month moving average", dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
            "E|\"we'll buy the stock during a month if and only if we don't own the stock at the beginning of the month and the current month's price is larger than the 15-month moving average\" (ch.12): the month's price is the average of its daily closes (choice 1), the moving average is of the 15 months before, AVERAGE(B9:B23) for row 24",
            "X|\"The stock is sold if and only if we owned the S&P share at the beginning of the month and the current value of the S&P share is below the 15-month moving average.\" (ch.12)",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((BOOK, "Winston 15-month moving average", "monthly moving average")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> { (id == ID).then(|| vec![ParamDef { key: "value", label: "A month's value: 0 = average of its daily closes; 1 = month-end close", def: 0., min: 0., max: 1., step: 1. }]) }

/// Position after each bar, switched only at month ends: `ends` = the last bar of each completed month, `v` = its value.
fn targets(ends: &[usize], v: &[f64], c: &[f64]) -> Vec<i8> {
    let mut tgt = vec![0i8; c.len()];
    let mut state = 1i8;
    for (j, &k) in ends.iter().enumerate().skip(15) {
        let avg = v[j - 15..j].iter().sum::<f64>() / 15.0;
        if v[j] > avg { state = 1 } else if v[j] < avg { state = 0 }
        tgt[k..].fill(state);
    }
    tgt
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let ends: Vec<usize> = (0..x.r.len() - 1).filter(|&k| x.r[k].date[..7] != x.r[k + 1].date[..7]).collect();
    let close = super::jb624::getp(id, p, "value").round() as i32 == 1;
    let mut first = 0;
    let v: Vec<f64> = ends.iter().map(|&k| { let m = &x.c[first..=k]; first = k + 1; if close { x.c[k] } else { m.iter().sum::<f64>() / m.len() as f64 } }).collect();
    Some(crate::books::rbtie::target_trades(x, &targets(&ends, &v, &x.c), from.max(1), to, true, "monthly value below the 15-month average"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn starts_invested_sells_below_and_buys_above_the_prior_fifteen() {
        // one bar per month: 15 at 10, then equal (stays in), lower (out), equal to the average (stays out), higher (in)
        let mut c = vec![10.0; 16];
        c.extend([9.0, (13.0 * 10.0 + 10.0 + 9.0) / 15.0, 12.0]);
        let ends: Vec<usize> = (0..c.len()).collect();
        assert_eq!(&super::targets(&ends, &c, &c)[14..], &[0, 1, 0, 0, 1]);
    }
}
