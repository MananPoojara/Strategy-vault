//! Mebane T. Faber and Eric W. Richardson, "The Ivy Portfolio: How to Invest Like the Top Endowments and Avoid Bear Markets" (Wiley 2009), Ch.7 "Winning by Not Losing" (printed p.143,
//! research share copy, text layer, catalogue row D017653). Book id `fivy`. The timing model: buy when the monthly price is above its 10-month SMA, sell and move to cash when below;
//! all entries and exits on the close of the last day of the month, nothing else in the month matters (p.143). Lane K3 (14 Dec 2026). The 5- and 10-asset Ivy portfolios of Ch.4 and the
//! leveraged variants are allocation methods over ETFs and are not coded here. Independent reference authors/conv-1123/K3/fivy_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "fivy";
const ID: &str = "fivy_sma10";

const NOTE: &str = "[Declared adaptation (R4 #340/#364) + 3 counted unstated choices (the book's S&P 500 is run here as the SPX price index, 1983 on, as well)] The book tests total-return series for the S&P 500 and 20+ asset classes back to 1900; the run uses the SPX, NIFTY 50 and NIFTYBANK price index series only (no dividends; SPX starts in 1983, so the printed 1900-2008 total-return Table 7.2 is not matched, R4 #368). (1) 'Monthly price' is the close of the last trading day of the calendar month in the series, and the 10-month SMA is the mean of the last 10 such month-end closes including the current one (the book's 'monthly price > 10-month SMA'). (2) A close exactly equal to the SMA changes nothing (the position stays as it is); the first signal needs ten month-ends. (3) The last month of the series is never a month-end (the book ignores what happens during the rest of the month, so an unfinished month gives no signal). Cash earns nothing here (the book uses 90-day T-bills); a position still held at the last bar is marked at that close. Long only, one position, no costs (the book excludes taxes, commissions and slippage).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Faber timing model: long while the month-end close is above its 10-month SMA, cash otherwise", group: "Faber · The Ivy Portfolio",
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0,
        rules: &[
            "E|\"Buy Rule: Buy when monthly price > 10-month SMA.\" (p.143)",
            "X|\"Sell Rule: Sell and move to cash when monthly price < 10-month SMA.\" (p.143)",
            "F|\"All entry and exit prices are on the day of the signal at the close. The model is only updated once a month on the last day of the month. Anything going on during the rest of the month is ignored.\" (p.143)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("fivy", "Faber 10-month SMA timing", "month-end close vs 10-month SMA, long or cash")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![ParamDef { key: "n", label: "SMA length in months (printed 10)", def: 10., min: 3., max: 24., step: 1. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let n = p.get("n").copied().unwrap_or(10.).max(2.) as usize;
    let len = x.r.len();
    // month-end bars: the last bar of each calendar month that is followed by a bar of the next month (the final, possibly unfinished, month never counts: "anything going on during the rest of the month is ignored")
    let mut me: Vec<usize> = Vec::new();
    for i in 0..len {
        let last = i + 1 < len && x.r[i].date.get(..7) != x.r[i + 1].date.get(..7);
        if last { me.push(i); }
    }
    let mut out: Vec<Trade> = Vec::new();
    let mut pos: Option<usize> = None;
    for (k, &t) in me.iter().enumerate() {
        if t > to { break; }
        if k + 1 < n { continue; }
        let sma = me[k + 1 - n..=k].iter().map(|&j| x.c[j]).sum::<f64>() / n as f64;
        if !sma.is_finite() || !x.c[t].is_finite() { continue; }
        match pos {
            None if x.c[t] > sma && t >= from => pos = Some(t),
            Some(e) if x.c[t] < sma => {
                out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: x.c[e], w: 1.0 }], exit_i: t, exit_px: x.c[t], reason: "month-end close below the SMA".into(), entry_kind: "close", signal_i: t, open: false, exits: vec![] });
                pos = None;
            }
            _ => {}
        }
    }
    if let Some(e) = pos { out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: x.c[e], w: 1.0 }], exit_i: to, exit_px: x.c[to], reason: "open".into(), entry_kind: "close", signal_i: e, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fivy_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().all(|t| t.exit_i >= t.legs[0].i));
    }
}
