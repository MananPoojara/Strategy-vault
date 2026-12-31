//! Rhoads, Trading Weekly Options (Wiley 2013; book id `rhoads`, catalogue row D013514), Chapter 9, printed p.58: the CBOE S&P 500 PutWrite index (PUT).
//! "hold T-bills in cash; on the third Friday each month sell the at-the-money put (the closest strike below the index) expiring the third Friday
//! of the following month, hold it to expiry, repeat". Real option prices, no pricing model (options phase 2, as `mahrs`). Lane K6 (20 Dec 2026).
//! The BuyWrite (BXM) of p.65-66 is the live `mahrs_covered_calls`. Reference: authors/conv-1214/K6/putwrite_ref.py (written from the book text).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "rhoads";
pub const PUTWRITE: &str = "rhoads_putwrite";

/// Highest listed strike at or below `close` (the book's "closest strike below the index"; a strike equal to the close counts).
pub fn strike_at_or_below(strikes: &[f64], close: f64) -> Option<f64> { strikes.iter().copied().filter(|k| *k <= close).last() }
/// T-bill interest on `collateral` for `days` calendar days at `rate_pct` a year (actual/365, labelled).
pub fn accrual(collateral: f64, rate_pct: f64, days: i64) -> f64 { collateral * rate_pct / 100.0 * days as f64 / 365.0 }

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef {
        id: PUTWRITE, name: "CBOE PutWrite (PUT): sell the at-the-money 1-month S&P 500 put monthly, T-bill collateral", group: "Ch 9 · Selling options (p.58)",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["DTB3"], book: BOOK, // DTB3 is also read inside option_positions (last published value on bond-market holidays)
       
        rules: &["E|\"On the third Friday of each month ... sell the at-the-money put\", the strike closest below the index, expiring the third Friday of the following month (p.58)",
                 "X|held to expiry (settled at intrinsic value on the last trading day), then the next month's put is sold at that close (p.58)",
                 "F|the cash that secures the put is held in 3-month T-bills and earns their rate (p.58, CBOE PUT index)",
                 "F|p.second = 1 is another book's rule (Thomsett, Put Option Strategies, p.192 'the closest out-of-the-money position', two months): first strike below the price, second monthly expiry"],
        notes: "Options phase 2: real option prices, no pricing model. [4 counted unstated choices, numbered singly (#339/#400/#404): (1) collateral = the strike held in T-bills; (2) the T-bill rate = FRED DTB3 of the previous bar; (3) simple actual/365 interest; (4) a strike equal to the close counts as 'below'. Engine conventions, not counted (options.rs rule of 24 Oct 2026): the sale and the marks use the 16:00 mid ((bid+ask)/2, volume > 0), the next day when untraded; selling at the mid credits half the bid/ask spread each month (not measured).] Labelled, not counted: the S&P 500 index options (SPX) are not held, so the card sells the SPY put (SPY option data 2008/2011-2025; declared application, R4 #340); the first put is written on the first expiry day inside the test window; the expiring put settles at intrinsic value on the SPY close (SPY pays dividends, SPX options settle on the index). Dividends are not in the underlying move (not used: the put has no underlying leg). Each month is one trade; return = (premium kept - intrinsic at expiry + T-bill interest on the strike) / underlying close at entry. Printed (labelled printed, not ours): $100 grew to just under $200 against about $124 for the S&P 500 total return, 1 Jan 2000 to 31 Dec 2012 (p.58); SPY options start 2008, so that period is not reproducible here. Ours on SPY puts (labelled, run 20 Dec 2026, 0.00 cost): 1 Jan 2008 to 31 Dec 2012, 59 trades, $100 grew to about $130 (5.4 percent a year, worst drawdown 34.0 percent) against SPY price-only -1.7 percent in total, 2008-2012; 2008 to 12 Dec 2025, 214 closed trades, 79.9 percent winners, $100 to about $335 (7.0 percent a year, worst drawdown 34.0 percent) against SPY price-only $471 (9.0 percent a year, worst drawdown 53.0 percent). The printed 2000-2012 figures cover other years, SPX options and the total-return index, so they are not a like-for-like check.",
        claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == PUTWRITE).then_some(("rhoads_options", "Option-writing indexes", "Rule"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == PUTWRITE).then(|| vec![ParamDef { key: "second", label: "Thomsett's put (Put Option Strategies p.192): first strike below the price, second monthly expiry (0 = off)", def: 0., min: 0., max: 1., step: 1. }])
}

pub fn option_positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> {
    use crate::options::{self as opt, Contract};
    if id != PUTWRITE { return None; }
    let Some(chain) = x.options else { return Some(Err(crate::books::oiss::NO_CHAIN.into())) };
    let Some(rate) = x.series("DTB3") else { return Some(Err("needs the 3-month T-bill rate (DTB3)".into())) };
    let mut w = opt::Window::new(chain, x, 8);
    let second = p.get("second").copied().unwrap_or(0.0) >= 0.5;
    let mut out = Vec::new();
    let (mut i, mut armed) = (from, false);
    while i <= to {
        let today = opt::ymd(&x.r[i].date);
        let day = w.at(i);
        // start on the first expiry day (the third Friday) inside the window; after an exit the next put is tried on each day until it fills
        if !armed { armed = opt::expiries(day).iter().any(|&e| opt::ltd(x, e) == today); }
        let pick = armed.then(|| opt::expiries(day).into_iter().filter(|&e| opt::ltd(x, e) > today).nth(second as usize)).flatten().and_then(|e| {
            let ks = opt::strikes(day, e, true);
            let strike = if second { ks.iter().copied().filter(|k| *k < x.c[i]).last() } else { strike_at_or_below(&ks, x.c[i]) };
            strike.map(|strike| Contract { expiry: e, put: true, strike })
        });
        let Some((c, px0)) = pick.and_then(|c| w.quote(i, c).and_then(|q| q.fill_close()).map(|v| (c, v))) else { i += 1; continue };
        let (j, mut pnl, why, open, marks) = opt::follow(&mut w, x, c, -1.0, i, px0, to, &mut |_| None);
        let traded = opt::traded(&[(px0, -1.0, &pnl)]);
        let (mut cum, mut last_rate) = (0.0, f64::NAN);
        for k in 1..pnl.len() {
            let r = rate[i + k - 1];
            if r.is_finite() { last_rate = r; }
            if !last_rate.is_finite() { return Some(Err("needs the 3-month T-bill rate (DTB3) before the first put".into())); }
            let days = opt::day_no(opt::ymd(&x.r[i + k].date)) - opt::day_no(opt::ymd(&x.r[i + k - 1].date));
            cum += accrual(c.strike, last_rate, days);
            pnl[k] += cum;
        }
        out.push(opt::Pos { dir: 1.0, s0: x.c[i], entry_i: i, exit_i: j, pnl, traded, open,
            reason: format!("{why} · sold {} put exp {} at {px0:.2} on {} (underlying {:.2}) · T-bill interest {cum:.2} · {}", c.strike, c.expiry, x.r[i].date, x.c[i], marks.text()) });
        if open || j == i { break; }
        i = j;
    }
    Some(Ok(out))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    option_positions(id, x, from, to, p).map(|r| crate::options::account(r.unwrap_or_default(), from, to, 0.0).trades)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strike_is_closest_at_or_below() {
        let s = [100.0, 101.0, 102.0, 103.0];
        assert_eq!(strike_at_or_below(&s, 102.4), Some(102.0));
        assert_eq!(strike_at_or_below(&s, 102.0), Some(102.0));
        assert_eq!(strike_at_or_below(&s, 99.9), None);
    }
    #[test]
    fn interest_is_actual_365() {
        assert!((accrual(100.0, 5.0, 73) - 1.0).abs() < 1e-12); // 100 x 5% x 73/365
        assert_eq!(accrual(100.0, 0.0, 30), 0.0);
    }
}
