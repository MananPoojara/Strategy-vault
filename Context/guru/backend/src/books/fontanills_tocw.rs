//! George Fontanills, The Options Course, 2nd ed. (2005; catalogue row D042838), printed p.194-200: a long straddle bought on the
//! Wednesday before the monthly employment report and sold after it. Real option quotes, buy at the ask, sell at the bid. Lane K1 (29 Dec 2026).
//! Reference: authors/conv-1123/codes1208/straddle_ref.py (written from the book text).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "fontanills_tocw";
pub const JOBS: &str = "fontanills_jobs_straddle";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef {
        id: JOBS, name: "Jobs-report straddle: buy the at-the-money call and put the Wednesday before the report, sell on the report day", group: "Straddles (p.194-200)",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["EMPSIT"], book: BOOK,
        rules: &["E|\"the first Friday of each month when the employment report is released ... I often place a straddle on the previous Wednesday\" (p.194)",
                 "E|\"Purchase an ATM call and an ATM put with the same strike price and the same expiration date.\" (p.196)",
                 "X|\"Allow at least 30 days to still be remaining after exiting the straddle position. This is usually right after the key announcement has been made.\" (p.199-200)"],
        notes: "Real option quotes, no pricing model: both legs bought at the ask and sold (and marked) at the bid of the 16:00 snapshot. Choices (3): (1) expiry = the first listed one at least 30 days after the report day; (2) sold at the close of the report day; (3) strike = the listed one nearest the underlying's close at entry. Labelled, not counted: SPY and its options stand in for the stock market; report dates come from the held release calendar (published in advance), which ends 4 December 2020, so there are no later trades; with no two-sided quote on a day the order waits for the next one (entry is skipped). The book's selection screen for single stocks (low implied volatility, tight range, p.199) is not applied to the report straddle. The book gives no result table. Unverified.",
        claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == JOBS).then_some(("fontanills_straddle", "Report straddles", "Rule"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> { (id == JOBS).then(Vec::new) }

pub fn option_positions(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> {
    use crate::options::{self as opt, Contract};
    if id != JOBS { return None; }
    let Some(chain) = x.options else { return Some(Err(crate::books::oiss::NO_CHAIN.into())) };
    let Some(rel) = x.series("EMPSIT") else { return Some(Err("needs the employment report dates (EMPSIT)".into())) };
    let day = |i: usize| opt::day_no(opt::ymd(&x.r[i].date));
    let mut w = opt::Window::new(chain, x, 12);
    let mut out = Vec::new();
    let mut free = from;
    for r in from + 1..=to {
        // the first bar carrying a new release date is the report day
        if !(rel[r].is_finite() && rel[r] != rel[r - 1]) { continue; }
        let report = opt::day_no(rel[r] as u32);
        let back = (report - opt::day_no(20201202)).rem_euclid(7); // 2 Dec 2020 was a Wednesday
        let wednesday = report - if back == 0 { 7 } else { back };
        let mut i = r;
        while i > from && day(i) > wednesday { i -= 1; }
        if i < free || day(i) > wednesday { continue; }
        let chain_i = w.at(i);
        let Some(expiry) = opt::expiries(chain_i).into_iter().find(|&e| opt::day_no(e) - day(r) >= 30) else { continue };
        let mut strikes = opt::strikes(chain_i, expiry, false);
        strikes.sort_by(|a, b| (a - x.c[i]).abs().total_cmp(&(b - x.c[i]).abs()).then(a.total_cmp(b)));
        let Some(&strike) = strikes.first() else { continue };
        let legs = [Contract { expiry, put: false, strike }, Contract { expiry, put: true, strike }];
        // (bid, ask) of both legs added up; None without a two-sided quote on either leg
        let mut pair = |k: usize| -> Option<(f64, f64)> {
            let mut sum = (0.0, 0.0);
            for c in legs { let q = w.quote(k, c)?; if !(q.ask > 0.0 && q.ask >= q.bid && q.bid >= 0.0) { return None; } sum = (sum.0 + q.bid, sum.1 + q.ask); }
            Some(sum)
        };
        let Some((_, paid)) = pair(i) else { continue };
        let (mut pnl, mut bid, mut j, mut open) = (vec![0.0], paid, i, true);
        for k in i + 1..=to {
            let q = pair(k);
            if let Some((b, _)) = q { bid = b; }
            pnl.push(bid - paid);
            j = k;
            if k >= r && q.is_some() { open = false; break; }
        }
        free = j + 1;
        out.push(opt::Pos { dir: 1.0, s0: x.c[i], entry_i: i, exit_i: j, pnl, traded: [paid, bid], open,
            reason: format!("{} · bought the {strike} call and put exp {expiry} at {paid:.2} (ask) on {} (underlying {:.2}), {} at {bid:.2} (bid)", if open { "open" } else { "report day" }, x.r[i].date, x.c[i], if open { "marked" } else { "sold" }) });
    }
    Some(Ok(out))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    option_positions(id, x, from, to, p).map(|r| crate::options::account(r.unwrap_or_default(), from, to, 0.0).trades)
}
