//! Leggio & Lien, "Is Covered Call Investing Wise?", ch.11 of Advances in Quantitative Analysis of Finance and Accounting, New Series Vol 2
//! (ed. Cheng-Few Lee), book id `leglien`, catalogue row D057804, printed pp.192-197 (pdf pp.207-212): the "just in the money" one-month
//! covered call on the S&P 500. Real option prices, no pricing model. Lane K2 (23 Dec 2026).
//! Reference: authors/catalog-1214/K2w/leglien_ref.py (written from the book text).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "leglien";
pub const ID: &str = "leglien_itm_covered_call";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef {
        id: ID, name: "Covered call just in the money, one month, Tuesday to Tuesday", group: "Ch 11 · Is covered call investing wise? (p.192-197)",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &["E|On the Tuesday 31 days before the option expiry Friday (the book: 32 to 35 days before expiry), hold the S&P 500 and sell one call just in the money at the bid (p.192-193, note 1)",
                 "X|the position is valued and closed on the Tuesday before the expiry Friday (note 1, p.192); the next one-month call is then sold (p.193-194)",
                 "F|return = (dividends + index at exit + premium - index at entry - call value) / (index at entry - premium) (p.194)"],
        notes: "Declared adaptation (R4 #340): the SPY fund and its real listed calls stand in for the S&P 500 index and its options. Result here, 15 Jan 2008 to 12 Dec 2025: 209 holding periods (208 closed, 1 open), 167 up, +135.4% compounded. The covered call did NOT beat the fund alone, which made +189.5% over the same periods (in the book, 1987-1995, it did: 1.0868% a month against 0.9521%, a difference the authors call not significant). [4 counted unstated choices] (1) Strike: the book's 'just in the money' allows up to $5 below the index; on SPY we take the highest listed strike below the close, and only if no more than one listed strike step below it (largest distance here $1.87; at most 0.96% of the close). (2) Exit: the text says 'holds until the call expires', note 1 says valued on the Tuesday before expiry; note 1 is followed, the call bought back at the 16:00 midpoint. (3) Dividends are not counted (the book adds them to both sides). SPY calls are American style and the book's are European, so early exercise around a dividend, not modelled here, could take the fund away. (4) Returns are per holding period, as in the book; between one exit and the next sale the account holds cash, although the book says the investor continues to hold the index: 78 such gaps, 466 trading days, during which the fund rose 70.4% compounded. A month with no usable quote on its sale day is skipped whole: 6 of 215 months. Engine conventions, not counted: the 16:00 snapshot, volume above zero, the next trading day when a Tuesday is a holiday, and settlement at intrinsic value when the call does not trade again. The book's six-month versions are not coded (the option data reach only about 96 days); its just-out-of-the-money one-month version is close to the card mahrs_covered_calls.",
        claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == ID).then_some(("leglien_cc", "In-the-money covered call", "Rule"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> { (id == ID).then(Vec::new) }

/// Day number of the expiry Friday (the pre-2015 chain dates monthly expiries on the Saturday).
fn friday(e: u32) -> i64 {
    let n = crate::options::day_no(e);
    if (n - crate::options::day_no(20150321)).rem_euclid(7) == 0 { n - 1 } else { n }
}

/// The highest listed strike below the close, only if no further from it than one listed step (R4 #574 (1)).
fn just_in_the_money(mut ks: Vec<f64>, close: f64) -> Option<f64> {
    ks.sort_by(f64::total_cmp);
    ks.dedup();
    let n = ks.iter().rposition(|&k| k < close)?;
    let k = ks[n];
    let step = [n.checked_sub(1).map(|m| k - ks[m]), ks.get(n + 1).map(|&v| v - k)].into_iter().flatten().fold(f64::INFINITY, f64::min);
    (step.is_finite() && close - k <= step).then_some(k)
}

pub fn option_positions(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> {
    use crate::options::{self as opt, Contract, Exit};
    if id != ID { return None; }
    let Some(chain) = x.options else { return Some(Err(crate::books::oiss::NO_CHAIN.into())) };
    let mut w = opt::Window::new(chain, x, 8);
    let mut out = Vec::new();
    let no = |i: usize| opt::day_no(opt::ymd(&x.r[i].date));
    let mut i = from.max(1);
    while i <= to {
        let day = w.at(i);
        // the first trading day on or after the Tuesday 31 days before an expiry Friday
        let pick = opt::expiries(day).into_iter().find(|&e| { let t = friday(e) - 31; no(i) >= t && no(i - 1) < t }).and_then(|e| {
            just_in_the_money(opt::strikes(day, e, false), x.c[i]).map(|strike| Contract { expiry: e, put: false, strike })
        });
        let Some((c, px0)) = pick.and_then(|c| w.quote(i, c).and_then(|q| (q.fill_close().is_some() && q.bid > 0.0).then_some(q.bid)).map(|v| (c, v))) else { i += 1; continue };
        let exit = friday(c.expiry) - 3;
        let (j, mut pnl, why, open, marks) = opt::follow(&mut w, x, c, -1.0, i, px0, to, &mut |k| (no(k) >= exit).then(|| (Exit::Close, "Tuesday before expiry".into())));
        for (k, v) in pnl.iter_mut().enumerate() { *v += x.c[i + k] - x.c[i]; }
        // capital = index - premium, the denominator of the book's return formula
        out.push(opt::Pos { dir: 1.0, s0: x.c[i] - px0, entry_i: i, exit_i: j, pnl, open,
            reason: format!("{why} · long the fund at {:.2}, sold {} call exp {} at {px0:.2} (bid) on {} · {}", x.c[i], c.strike, c.expiry, x.r[i].date, marks.text()) });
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
    fn strike_within_one_step() {
        assert_eq!(just_in_the_money(vec![372.0, 370.0, 374.0], 373.87), Some(372.0));
        assert_eq!(just_in_the_money(vec![619.0, 620.0, 625.0], 622.14), None);
    }
    #[test]
    fn saturday_expiry_counts_as_friday() {
        assert_eq!(friday(20150320), friday(20150321));
        assert_eq!(friday(20100320), crate::options::day_no(20100319));
    }
}
