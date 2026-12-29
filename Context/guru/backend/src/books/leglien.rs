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
        notes: "Declared adaptation (R4 #340): the SPY fund and its real listed calls stand in for the S&P 500 index and its options. Result here, 15 Jan 2008 to 12 Dec 2025: 210 holding periods (209 closed, 1 open), 168 up, +141.6% compounded. The covered call did NOT beat the fund alone, which made +197.9% over the same periods (in the book, 1987-1995, it did: 1.0868% a month against 0.9521%, a difference the authors call not significant). [4 counted unstated choices] (1) Strike: the book's 'just in the money' allows up to $5 below the index; on SPY we take the highest listed strike below the close, and only if its distance to the close is no more than the smaller gap to the listed strikes just below and above it (largest distance here $1.87; at most 0.96% of the close). (2) Exit: the text says 'holds until the call expires', note 1 says valued on the Tuesday before expiry; note 1 is followed. The call is sold at the bid and bought back at the 16:00 midpoint; bought back at the ask instead, the 209 closed periods make +124.1% against +136.2%. 6 of the 209 exits are not on the Tuesday, because the call could not be bought back then: 5 settle at intrinsic value on the expiry Friday (one of them March 2020, -30.96%) and 1 closes on a Wednesday. (3) Dividends are not counted (the book adds them to both sides). SPY calls are American style and the book's are European, so early exercise around a dividend, not modelled here, could take the fund away. (4) Returns are per holding period, as in the book; between one exit and the next sale the account holds cash, although the book says the investor continues to hold the index: 77 such gaps, 446 trading days, during which the fund rose 65.6% compounded. The book's own example sells the next call on the exit day; that also happens here when expiries are four weeks apart (132 of 210 sales). A month is skipped whole when the strike cap leaves no call (August 2025) or the previous call is still held on the sale day (September 2011, October 2015, April 2020, and April 2025, whose previous call was settled on Friday 21 March): 5 of 215 months. The sale day is 31 days before the expiry Friday, as in the book's example; that is 32 days to the Saturday expiry for the 84 sales before 2015, 31 days for 124 later ones and 30 for 2 Thursday expiries, so the book's 32 to 35 days is not met after 2015. Engine conventions, not counted: the 16:00 snapshot, volume above zero, the next trading day when a Tuesday is a holiday, and settlement at intrinsic value when the call does not trade again. The book's six-month versions are not coded (the option data reach only about 96 days); its just-out-of-the-money one-month version is similar to the card mahrs_covered_calls, which sells on expiry day where this book sells on a Tuesday. Options, both off by default (George Angell, Sure-Thing Options Trading, printed for covered writes on stocks; applied here to the SPY card): buyback=0.10 buys the call back at a close where it costs at most a tenth of the premium received and writes the next month's just-in-the-money call the same day (pp.117, 122 print 'more than 90 per cent' earned and 'write a longer duration' call; the strike keeps this card's rule); stop=1 sells the fund and buys the call back when a daily close is at or below the price paid minus the premium (pp.120-121 print a stop order; option quotes are end of day, so the close is used), then waits for the next scheduled entry. UNVERIFIED.",
        claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == ID).then_some(("leglien_cc", "In-the-money covered call", "Rule"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![
        ParamDef { key: "buyback", label: "Buy the call back and write the next month once it keeps this share of the premium (0 = off; 0.10 = Angell pp.117, 122)", def: 0., min: 0., max: 0.5, step: 0.05 },
        ParamDef { key: "stop", label: "1 = sell the fund and buy the call back at a close at or below purchase price minus premium (Angell pp.120-121)", def: 0., min: 0., max: 1., step: 1. },
    ])
}

/// Day number of the expiry week's Friday (chain dates: Saturday before 2015, Thursday when that Friday is Good Friday).
pub(crate) fn friday(e: u32) -> i64 {
    let n = crate::options::day_no(e);
    match (n - crate::options::day_no(20150321)).rem_euclid(7) { 0 => n - 1, 5 => n + 1, _ => n }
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

pub fn option_positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> {
    use crate::options::{self as opt, Contract, Exit};
    if id != ID { return None; }
    let Some(chain) = x.options else { return Some(Err(crate::books::oiss::NO_CHAIN.into())) };
    let mut w = opt::Window::new(chain, x, 8);
    let mut seen = opt::Window::new(chain, x, 8); // the buy-back trigger reads quotes while `w` is being followed
    let get = |k: &str| p.get(k).copied().unwrap_or(0.0);
    let (buyback, stop) = (get("buyback"), get("stop") > 0.5);
    let mut rewrite: Option<u32> = None; // expiry of the call just bought back: write the next one the same day
    let mut out = Vec::new();
    let no = |i: usize| opt::day_no(opt::ymd(&x.r[i].date));
    let mut i = from.max(1);
    while i <= to {
        let day = w.at(i);
        // the first trading day on or after the Tuesday 31 days before an expiry Friday
        let next = rewrite.take();
        let pick = opt::expiries(day).into_iter().find(|&e| match next {
            Some(old) => friday(e) > friday(old),
            None => { let t = friday(e) - 31; no(i) >= t && no(i - 1) < t }
        }).and_then(|e| {
            just_in_the_money(opt::strikes(day, e, false), x.c[i]).map(|strike| Contract { expiry: e, put: false, strike })
        });
        let Some((c, px0)) = pick.and_then(|c| w.quote(i, c).and_then(|q| (q.fill_close().is_some() && q.bid > 0.0).then_some(q.bid)).map(|v| (c, v))) else { i += 1; continue };
        let exit = friday(c.expiry) - 3;
        let level = x.c[i] - px0;
        let mut bought = false;
        let (j, mut pnl, why, open, marks) = opt::follow(&mut w, x, c, -1.0, i, px0, to, &mut |k| {
            let why = if stop && x.c[k] <= level { "stock stop (close at or below price paid minus premium)" }
                else if no(k) >= exit { "Tuesday before expiry" }
                else if buyback > 0.0 && seen.quote(k, c).and_then(|q| q.fill_close()).is_some_and(|v| v <= buyback * px0) { bought = true; "call bought back, premium nearly earned" }
                else { return None };
            Some((Exit::Close, why.into()))
        });
        let [a, b] = opt::traded(&[(px0, -1.0, &pnl)]);
        for (k, v) in pnl.iter_mut().enumerate() { *v += x.c[i + k] - x.c[i]; }
        // capital = index - premium, the denominator of the book's return formula
        out.push(opt::Pos { dir: 1.0, s0: x.c[i] - px0, entry_i: i, exit_i: j, pnl, open, traded: [a + x.c[i], b + x.c[j]],
            reason: format!("{why} · long the fund at {:.2}, sold {} call exp {} at {px0:.2} (bid) on {} · {}", x.c[i], c.strike, c.expiry, x.r[i].date, marks.text()) });
        if open || j == i { break; }
        if bought { rewrite = Some(c.expiry); }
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
    fn saturday_and_thursday_expiries_count_as_friday() {
        assert_eq!(friday(20220414), crate::options::day_no(20220415));
        assert_eq!(friday(20150320), friday(20150321));
        assert_eq!(friday(20100320), crate::options::day_no(20100319));
    }
}
