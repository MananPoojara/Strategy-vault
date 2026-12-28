//! The Options Institute (ed.), Options: Essential Concepts and Trading Strategies, 2nd ed (1995), book id `optecp`, catalogue row D012659,
//! Ch.10 institutional case study, printed pp.333-335 (Exhibit 11): the Russell 2000 insured with three-month at-the-money puts, 1980-92.
//! Real option prices, no pricing model (options phase 2, as `rhoads`). Lane K2 (23 Dec 2026, R4 #570).
//! Reference: authors/catalog-1214/K2w/protput_ref.py (written from the book text).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "optecp";
pub const ID: &str = "optecp_protective_put";

/// A quarterly expiry: March, June, September or December of the monthly chain.
pub fn quarterly(expiry: u32) -> bool { (expiry / 100 % 100) % 3 == 0 }

/// The listed strike nearest the close, only if it is no further from it than one listed strike step.
fn at_the_money(mut ks: Vec<f64>, close: f64) -> Option<f64> {
    ks.sort_by(f64::total_cmp);
    ks.dedup();
    let k = crate::options::nearest(&ks, close)?;
    let n = ks.iter().position(|&v| v == k)?;
    let step = [n.checked_sub(1).map(|m| k - ks[m]), ks.get(n + 1).map(|&v| v - k)].into_iter().flatten().fold(f64::INFINITY, f64::min);
    (step.is_finite() && (k - close).abs() <= step).then_some(k)
}

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef {
        id: ID, name: "Quarterly protective put on small caps: hold the Russell 2000 with a 3-month at-the-money put", group: "Ch 10 · Institutional case studies (p.333-335)",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &["E|Hold the Russell 2000; buy a three-month at-the-money put, one per unit held (p.333, Exhibit 11)",
                 "X|the put is held to expiration (settled at intrinsic value); the next one is bought on the first day the next quarterly put trades, and the account is in cash until then (p.333)",
                 "F|quarterly return = (end value + dividends) / (index + put premium) - 1, the end value being the strike when the put ends in the money (note to Exhibit 11, p.335)"],
        notes: "Declared adaptation (R4 #340): the IWM fund and its real listed puts stand in for the index and for the book's Black-Scholes premiums. The book warns that its premiums are model prices (p.382), so its figures (1980-92: insured +874.50%, index +438.91%) are not comparable in size with ours. [4 counted unstated choices] (1) Roll day: the book says 'at the beginning of each quarter' and holds to expiration; the next quarterly put is not listed on the expiry day, so it is bought at the close of the first day it trades, and the account is in cash (earning nothing) between puts. (2) Strike: the listed strike nearest the close; a tie goes to the lower one. (3) Dividends are not counted (the book adds them to both sides). (4) 'Three-month at-the-money': 75 to 100 calendar days to expiry at purchase, and a strike no further from the close than one listed strike step; otherwise no put and no fund. Engine conventions, not counted: the put is bought and marked at the 16:00 midpoint and needs volume above zero. Result on IWM, 2008-10-06 to 2025-12-15, no costs: 61 puts, 24 winners, compounded +25.2% (60 closed: +26.0%; the last put is still open at the end of the option data and is marked). The insured fund did far worse than the uninsured one, which made +168.5% over the same days (price only) and +321.9% held throughout: the opposite of the book, whose premiums are model prices. The put did limit the worst quarter (-2.8% against -39.0% uninsured, December 2019). In cash: 565 trading days in 60 gaps, 503 of them in one gap from December 2008 to December 2010 when no qualifying put traded; the fund moved +57.1% over the gaps.",
        claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == ID).then_some(("optecp_protect", "Portfolio insurance with puts", "Rule"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> { (id == ID).then(Vec::new) }

pub fn option_positions(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> {
    use crate::options::{self as opt, Contract};
    if id != ID { return None; }
    let Some(chain) = x.options else { return Some(Err(crate::books::oiss::NO_CHAIN.into())) };
    let mut w = opt::Window::new(chain, x, 8);
    let mut out = Vec::new();
    let (mut i, mut armed) = (from, false);
    while i <= to {
        let today = opt::ymd(&x.r[i].date);
        let day = w.at(i);
        // start on the first quarterly expiry day inside the window; after an exit the next put is tried on each day until it fills
        if !armed { armed = opt::expiries(day).iter().any(|&e| quarterly(e) && opt::ltd(x, e) == today); }
        // R4 #574: only a real three-month (75-100 calendar days) at-the-money put; otherwise wait
        let pick = armed.then(|| opt::expiries(day).into_iter().find(|&e| quarterly(e) && (75..=100).contains(&(opt::day_no(e) - opt::day_no(today))))).flatten().and_then(|e| {
            at_the_money(opt::strikes(day, e, true), x.c[i]).map(|strike| Contract { expiry: e, put: true, strike })
        });
        let Some((c, px0)) = pick.and_then(|c| w.quote(i, c).and_then(|q| q.fill_close()).map(|v| (c, v))) else { i += 1; continue };
        let (j, mut pnl, why, open, marks) = opt::follow(&mut w, x, c, 1.0, i, px0, to, &mut |_| None);
        let [a, b] = opt::traded(&[(px0, 1.0, &pnl)]);
        for (k, v) in pnl.iter_mut().enumerate() { *v += x.c[i + k] - x.c[i]; }
        // capital = index + premium, the denominator of the book's return formula
        out.push(opt::Pos { dir: 1.0, s0: x.c[i] + px0, entry_i: i, exit_i: j, pnl, open, traded: [a + x.c[i], b + x.c[j]],
            reason: format!("{why} · long the fund at {:.2}, bought {} put exp {} at {px0:.2} on {} · {}", x.c[i], c.strike, c.expiry, x.r[i].date, marks.text()) });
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
    fn quarterly_months() {
        assert_eq!(at_the_money(vec![215., 205., 210.], 211.77), Some(210.));
        assert_eq!(at_the_money(vec![61.], 69.0), None);
        assert_eq!(at_the_money(vec![55., 56.], 69.0), None);
        assert!(quarterly(20150320) && quarterly(20151219) && !quarterly(20150417));
    }
}
