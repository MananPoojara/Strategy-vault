//! Chiente Hsu, "Rule Based Investing: Designing Effective Quantitative Strategies for Foreign Exchange, Interest Rates, Emerging Markets, Equity Indices, and
//! Volatility" (FT Press 2014), chapter 2 FX momentum (printed pp.83-84, universe p.76): each month, long each currency against the dollar whose three-month return is
//! above its one-year return, short each whose three-month return is below. Research share; catalogue book D010796, audit report authors/catalog-1214/audit-reads/reports/D010796.md.
//! Book id `rbifx`. Lane K2 (catalogue 1214, 16 Dec 2026). Independent check authors/catalog-1214/K2w/rbifx_ref.py. Run per currency on the Norgate currency futures
//! (back-adjusted), registered in futures.rs; the basket figures are reproduced in the reference, not by the card.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;

pub const REVIEWED: &[&str] = &["rbifx_mom"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings; 4 card-specific unstated choices, numbered one per item] (1) The three-month and one-year returns are raw period returns of the month-end closes (3 and 12 months back), the literal reading; the position is long when the three-month return is above the one-year return, otherwise short. (2) A currency future is an excess-return series (it embeds the forward points), not spot; a return over a window is the chain of daily returns, each the day's change of the back-adjusted close divided by the unadjusted close of the day before (lead ruling: no ratio of additively back-adjusted closes). (3) Equal weight: each currency is run on its own with one unit; the book's portfolio is the equal-dollar basket of nine G10 currencies against USD (AUD, CAD, CHF, EUR, GBP, JPY, NOK, NZD, SEK); the engine lists six of them on Norgate futures (AUD, CAD, CHF, EUR, GBP, JPY); NOK and SEK are not held and NZD (&6N, held as a file) is not a listed market, a labelled adaptation. (4) The signal is read at the last trading day of each month and filled at that close, held until the next month-end; the last month of the data is not a month-end. No transaction cost (the book's results are not net of it). Book result 2001-2013 (January 2001 to June 2013): annualised return 3.7 percent, volatility under 6 percent, Sharpe 0.64 for the nine-currency basket (p.84); the reference sets the six-currency basket beside it in the gate row (R4 #368). The carry, volatility-premium and emerging-market rules of the book need rates, implied volatility, CDS and macro data we do not hold.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "rbifx_mom", name: "Hsu FX momentum: each month long a currency against the dollar if its three-month return is above its one-year return, short if below", group: "Rule Based Investing (G10 FX momentum, pp.83-84)",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "rbifx", rules: &[
            "E|\"Each month you go long those currencies against the U.S. Dollar whose three-month returns are higher than their one-year returns, against selling those currencies with a three-month return lower than the one-year return.\" (p.83)",
            "F|\"over the period between January 2001 and June 2013, this momentum portfolio achieved an annualized return of 3.7%, volatility under 6%, and a Sharpe ratio of 0.64\" (p.84)",
            "X|Monthly re-evaluation: held one month, then the next month-end signal (\"revisit your investment decisions on a monthly basis\", p.18)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "rbifx_mom").then_some(("rbifx_mom", "Hsu FX momentum", "3-month vs 12-month return"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("short_m", "Short return window, months (3)", 3., 1., 11., 1.), p("long_m", "Long return window, months (12)", 12., 2., 36., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (a, b) = (g("short_m").round().max(1.) as usize, g("long_m").round().max(2.) as usize);
    let n = x.c.len();
    // Lead ruling (REV-1216f): a return over 3 or 12 months is the chain of daily returns, each = the day's change of the back-adjusted close over the unadjusted close of the day before
    // (the % return of the contract held), never a ratio of additively back-adjusted closes (wrong % and can change sign).
    // on a futures run the unadjusted close is always loaded; on any other series (no back-adjustment) the series itself is the unadjusted close
    let raw: &[f64] = crate::futures::raw_close(x).unwrap_or(&x.c[..]);
    let mut cum = vec![1.0f64; n];
    for i in 1..n { cum[i] = cum[i - 1] * (1. + (x.c[i] - x.c[i - 1]) / raw[i - 1]); }
    let me: Vec<usize> = (0..n - 1).filter(|&i| x.r[i].date.get(0..7) != x.r[i + 1].date.get(0..7)).collect(); // month-end bars (not the last bar)
    let mut tgt = vec![0i8; n];
    let mut cur = 0i8;
    let mut k = 0;
    for i in 0..n {
        if k < me.len() && me[k] == i {
            if k >= b { let (r_s, r_l) = (cum[i] / cum[me[k - a]] - 1., cum[i] / cum[me[k - b]] - 1.); cur = if r_s > r_l { 1 } else { -1 }; }
            k += 1;
        }
        tgt[i] = cur;
    }
    Some(target_trades(x, &tgt, from, to, false, "monthly re-evaluation"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn goes_long_or_short_each_month_end() {
        let mut r = vec![]; let mut c = 100.;
        for y in 2000..2006 { for m in 1..=12u32 { for d in 1..=20u32 { c *= 1. + 0.004 * (((y as u32 * 13 + m * 7 + d * 3) % 11) as f64 - 5.) / 5.; r.push(Row { ticker: "Euro FX (Norgate &6E)".into(), date: format!("{y}-{m:02}-{d:02}"), open: c, high: c + 1., low: c - 1., close: c, volume: None }); } } }
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert("RAW.Close".into(), r.iter().map(|z| z.close + 5.).collect());
        let t = run("rbifx_mom", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5 && t.iter().any(|z| z.dir > 0.) && t.iter().any(|z| z.dir < 0.));
        for z in &t { assert!(x.r[z.legs[0].i].date[0..7] != x.r[(z.legs[0].i + 1).min(r.len() - 1)].date[0..7] || z.legs[0].i == r.len() - 1); }
        assert!(run("rbifx_x", &x, 0, 5, &Params::new()).is_none());
    }
}
