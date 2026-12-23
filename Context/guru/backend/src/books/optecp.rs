//! The Options Institute (ed.), Options: Essential Concepts and Trading Strategies, 2nd ed (1995), book id `optecp`, catalogue row D012659,
//! Ch.10 institutional case study, printed pp.333-335 (Exhibit 11): the Russell 2000 insured with three-month at-the-money puts, 1980-92.
//! Real option prices, no pricing model (options phase 2, as `rhoads`). Lane K2 (23 Dec 2026, R4 #570).
//! Reference: authors/catalog-1214/K2w/protput_ref.py (written from the book text).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "optecp";
pub const ID: &str = "optecp_protective_put";

/// A quarterly expiry: March, June, September or December of the monthly chain.
pub fn quarterly(expiry: u32) -> bool { (expiry / 100 % 100) % 3 == 0 }

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef {
        id: ID, name: "Quarterly protective put on small caps: hold the Russell 2000 with a 3-month at-the-money put", group: "Ch 10 · Institutional case studies (p.333-335)",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &["E|Hold the Russell 2000; buy a three-month at-the-money put, one per unit held (p.333, Exhibit 11)",
                 "X|the put is held to expiration (settled at intrinsic value), then the next three-month put is bought at that close (p.333)",
                 "F|quarterly return = (end value + dividends) / (index + put premium) - 1, the end value being the strike when the put ends in the money (note to Exhibit 11, p.335)"],
        notes: "Declared adaptation (R4 #340): the IWM fund and its real listed puts stand in for the index and for the book's Black-Scholes premiums. The book warns that its premiums are model prices (p.382), so its figures (1980-92: insured +874.50%, index +438.91%) are not comparable in size with ours. [3 counted unstated choices] (1) Roll day: the book says 'at the beginning of each quarter'; a listed three-month put held to expiration is rolled on the quarterly expiry day (third Friday of March, June, September, December), so the holding is always insured. (2) Strike: the listed strike nearest the close; a tie goes to the lower one. (3) Dividends are not counted (the book adds them to both sides).",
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
        let pick = armed.then(|| opt::expiries(day).into_iter().find(|&e| quarterly(e) && opt::ltd(x, e) > today)).flatten().and_then(|e| {
            opt::nearest(&opt::strikes(day, e, true), x.c[i]).map(|strike| Contract { expiry: e, put: true, strike })
        });
        let Some((c, px0)) = pick.and_then(|c| w.quote(i, c).and_then(|q| q.fill_close()).map(|v| (c, v))) else { i += 1; continue };
        let (j, mut pnl, why, open, marks) = opt::follow(&mut w, x, c, 1.0, i, px0, to, &mut |_| None);
        for (k, v) in pnl.iter_mut().enumerate() { *v += x.c[i + k] - x.c[i]; }
        // capital = index + premium, the denominator of the book's return formula
        out.push(opt::Pos { dir: 1.0, s0: x.c[i] + px0, entry_i: i, exit_i: j, pnl, open,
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
        assert!(quarterly(20150320) && quarterly(20151219) && !quarterly(20150417));
    }
}
