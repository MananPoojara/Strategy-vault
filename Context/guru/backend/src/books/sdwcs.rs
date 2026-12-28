//! Sidewitz, How I Double My Money Annually in the Market (S&P 500 index option credit spreads; book id `sdwcs`, catalogue row D054404),
//! "Tying It All Together" pp.57-60 (pdf pp.58-61). At the start of each option month, take the previous month-end close C. PUT spread: sell the put at
//! 94.5 percent of C and buy the put 10 points lower; CALL spread: sell the call at 106.5 percent of C and buy the call 10 points higher. Rule #2: collect
//! at least 2 points (wait for it if it is less); Rule #1: close the whole position if the index equals or passes the short strike; otherwise hold to expiry.
//! Real option prices, no pricing model (options phase 2, as `rhoads`/`fotol`). Lane K1 (22 Dec 2026). Reference: authors/conv-1123/sdwcs_ref.py.
//! The "playing both sides" iron condor of p.63 (3 points for both spreads) is not coded: it adds a fifth reading (Rule #1 per spread or for the pair).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "sdwcs";
pub const PUT: &str = "sdwcs_put_spread";
pub const CALL: &str = "sdwcs_call_spread";

/// Listed strike nearest `target` (a tie goes up, as the book rounds 1039.5 to 1040).
pub fn nearest_listed(strikes: &[f64], target: f64) -> Option<f64> {
    strikes.iter().copied().min_by(|a, b| {
        let (da, db) = ((a - target).abs(), (b - target).abs());
        da.partial_cmp(&db).unwrap().then(b.partial_cmp(a).unwrap())
    })
}
/// Entry month of bar i is new when the previous bar lies in another calendar month.
pub fn month_starts(dates: &[&str], from: usize, to: usize) -> Vec<usize> {
    (from.max(1)..=to).filter(|&i| dates[i][..7] != dates[i - 1][..7]).collect()
}

const NOTE: &str = "Options phase 2: real option prices, no pricing model. [4 counted unstated choices, numbered singly (#339/#400/#404): (1) the SPY option chain stands in for the S&P 500 index options (SPX is not held) and one SPY dollar stands for the book's 10 index points, so the spread is 1 dollar wide and the Rule #2 minimum credit is 0.20 dollars (2 points); (2) the short strike is the listed strike nearest 94.5 percent (put) / 106.5 percent (call) of the previous month-end close, a tie going up as the book rounds 1039.5 to 1040; (3) the spread is opened on the first day of the new month on which both legs trade and the net credit (sold leg minus bought leg, each at the 16:00 mid) is at least the minimum, and on no day from the expiry's last trading day on, so a month with no such day is skipped; the option month is the monthly expiry that falls in the entry month; (4) Rule #1 is read on closes: the position is closed at that day's closing mids when the SPY close is at or beyond the short strike (put: at or below; call: at or above). Engine conventions, not counted: fills at the 16:00 mid of a traded contract, final settlement at intrinsic value on the last trading day, 0 cost. Printed (book, not ours): 94.5 percent / 106.5 percent from the author's monthly excursion statistics 1982-June 1998 (about one month in nine moves further adversely), 2 points credit on a 10 point maximum risk, about 15 percent a month on the maximum risk in the book's arithmetic (an expectation, not a result).]";

pub fn catalogue() -> Vec<StrategyDef> {
    let rules = |side: &'static str| -> &'static [&'static str] {
        if side == "put" {
            &["E|\"We sell a March 1040 put and we buy a March 1030 put\": at the start of the option month, 94.5 percent of the previous month-end close (1100 x .945 = 1039.5, rounded to 1040) is the short put, the put 10 points lower is bought (p.59)",
              "F|Rule #2: collect at least 2 points of net credit, waiting for the premium to widen if it is less (p.59)",
              "X|Rule #1: close out the entire position if the index equals or falls through the strike price of the option; otherwise hold to expiry (p.57)"]
        } else {
            &["E|\"Take 1100, add 6.5 percent or 71.5 points ... we sell an 1170 call and buy an 1180\": 106.5 percent of the previous month-end close is the short call, the call 10 points higher is bought (p.60)",
              "F|Rule #2: collect at least 2 points of net credit, waiting for the premium to widen if it is less (p.59)",
              "X|Rule #1: close out the entire position if the index equals or exceeds the strike price of the option; otherwise hold to expiry (p.57)"]
        }
    };
    vec![
        StrategyDef { id: PUT, name: "Monthly put credit spread: sell the put at 94.5% of the last month-end close, buy 10 points lower, 2 point minimum credit", group: "Ch 5 · Tying it all together (pp.57-60)",
            session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: rules("put"), notes: NOTE, claim: None },
        StrategyDef { id: CALL, name: "Monthly call credit spread: sell the call at 106.5% of the last month-end close, buy 10 points higher, 2 point minimum credit", group: "Ch 5 · Tying it all together (pp.57-60)",
            session: 0, dir: "Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: rules("call"), notes: NOTE, claim: None },
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == PUT || id == CALL).then_some(("sdwcs_spreads", "Monthly credit spreads", "Rule"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> { (id == PUT || id == CALL).then(Vec::new) }

pub fn option_positions(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> {
    use crate::options::{self as opt, Contract, Exit};
    if id != PUT && id != CALL { return None; }
    let put = id == PUT;
    let Some(chain) = x.options else { return Some(Err(crate::books::oiss::NO_CHAIN.into())) };
    let mut w = opt::Window::new(chain, x, 8);
    let dates: Vec<&str> = x.r.iter().map(|b| b.date.as_str()).collect();
    let mut out = Vec::new();
    let mut resume = from;
    for i0 in month_starts(&dates, from, to) {
        if i0 < resume { continue; }
        let month = &dates[i0][..7];
        let refc = x.c[i0 - 1];
        // the monthly expiry that falls in the entry month
        let day0 = w.at(i0).to_vec();
        let Some(e) = opt::expiries(&day0).into_iter().find(|&e| { let l = opt::ltd(x, e); format!("{:04}-{:02}", l / 10000, l / 100 % 100) == month }) else { continue };
        let Some(end) = opt::last_day(x, e) else { continue };
        let target = if put { 0.945 * refc } else { 1.065 * refc };
        let mut entered: Option<(usize, Contract, Contract, f64, f64)> = None;
        for i in i0..end.min(to + 1) {
            let day = w.at(i).to_vec();
            let Some(short_k) = nearest_listed(&opt::strikes(&day, e, put), target) else { continue };
            let long_k = if put { short_k - 1.0 } else { short_k + 1.0 };
            let (sc, lc) = (Contract { expiry: e, put, strike: short_k }, Contract { expiry: e, put, strike: long_k });
            let (Some(sp), Some(lp)) = (w.quote(i, sc).and_then(|q| q.fill_close()), w.quote(i, lc).and_then(|q| q.fill_close())) else { continue };
            if sp - lp >= 0.20 - 1e-9 { entered = Some((i, sc, lc, sp, lp)); break; }
        }
        let Some((i, sc, lc, sp, lp)) = entered else { continue };
        let k = sc.strike;
        let mut rule = |b: usize| ((put && x.c[b] <= k) || (!put && x.c[b] >= k)).then(|| (Exit::Close, format!("Rule #1: SPY close {:.2} reached the short strike {k}", x.c[b])));
        let rs = opt::follow(&mut w, x, sc, -1.0, i, sp, to, &mut rule);
        let rl = opt::follow(&mut w, x, lc, 1.0, i, lp, to, &mut rule);
        let j = rs.0.max(rl.0);
        let pnl: Vec<f64> = (i..=j).map(|b| rs.1[(b - i).min(rs.1.len() - 1)] + rl.1[(b - i).min(rl.1.len() - 1)]).collect();
        let open = rs.3 || rl.3;
        out.push(opt::Pos { dir: if put { 1.0 } else { -1.0 }, s0: x.c[i], entry_i: i, exit_i: j, pnl, open, traded: opt::traded(&[(sp, -1.0, &rs.1), (lp, 1.0, &rl.1)]),
            reason: format!("sold {} {} {k} at {sp:.2}, bought {} at {lp:.2} on {} (net credit {:.2}, previous month-end close {refc:.2}) · short leg: {} ({}) · long leg: {} ({})",
                if put { "put" } else { "call" }, e, lc.strike, x.r[i].date, sp - lp, rs.2, rs.4.text(), rl.2, rl.4.text()) });
        if open { break; }
        resume = j + 1;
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
    fn book_rounding_ties_go_up() {
        let s = [1030.0, 1039.0, 1040.0, 1041.0];
        assert_eq!(nearest_listed(&s, 1039.5), Some(1040.0)); // 1100 x .945 = 1039.5 -> 1040
        assert_eq!(nearest_listed(&s, 1038.2), Some(1039.0));
        assert_eq!(nearest_listed(&[], 1.0), None);
    }
    #[test]
    fn month_starts_are_first_bars_of_a_month() {
        let d = ["2020-01-30", "2020-01-31", "2020-02-03", "2020-02-04", "2020-03-02"];
        assert_eq!(month_starts(&d, 0, 4), vec![2, 4]);
    }
}
