//! Javaheri, "Inside Volatility Arbitrage", ch.3, book id `javivol` (catalogue row D058251), "An Example of the Skewness Trade"
//! (printed pp.203-209, pdf pp.231-237): buy a 10% out-of-the-money call, sell a 10% out-of-the-money put, delta-hedge.
//! Real option prices; Black-Scholes is used only for the hedge ratio, as the book does. Lane K2 (23 Dec 2026).
//! Reference: authors/catalog-1214/K2w/javivol_ref.py (written from the book text).
use super::rubpi::ncdf;
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "javivol";
pub const ID: &str = "javivol_skew_trade";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef {
        id: ID, name: "Skewness trade: buy the 110% call, sell the 90% put, delta-hedged", group: "Ch 3 · An example of the skewness trade (p.203-209)",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["DTB3"], book: BOOK,
        rules: &["E|Take the maturity closest to today plus three months; buy the call whose strike is closest to 1.10 x the index at the ask and sell the put closest to 0.90 x the index at the bid (p.203)",
                 "F|Delta-hedge every day: short (call delta - put delta) of the index, using the implied volatilities of the entry-day midpoints for the whole trade; the cash earns interest (p.204)",
                 "X|unwind around 20 business days before expiry, selling the call at the bid and buying the put back at the ask (p.206, p.209)"],
        notes: "Declared adaptation (R4 #340): the SPY fund and its real listed options stand in for the S&P 500 index and its options; the book's 40 trades are 2002-03, the option data here start in 2008. [2 counted unstated choices] (1) Entry dates: the book says it put on forty trades in thirteen months but not when; here one trade is held at a time and the next starts on the day the last one is closed. (2) Dividend yield in the hedge ratio: the book's formula has one but gives no value; 0 is used, and dividends on the short index position are not charged. Listed expiries here are at most about 96 days, so the maturity closest to three months is 55 to 96 days away (book: about three months). The interest rate is the 90-day T-bill (DTB3) of the previous day, used as a continuous rate. The book reports a loss at bid and ask and a profit at midpoint; the 'mid' setting 1 trades at the midpoint. 'unwind' 0 holds to expiry, as in the single example. A fill needs a contract that traded that day, otherwise the next day is tried; a call with no bid at the unwind is given up for nothing. The hedge is traded at the close with no cost. No costs. Result here, 2 Jan 2008 to 12 Dec 2025: 113 trades (112 closed, 1 open), 78 up, -5.0% compounded at bid and ask, -2.0% at midpoint; held to expiry instead, 105 trades, +8.9%. Strikes were within 2.2% of the index level of the book's 110% and 90%.",
        claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == ID).then_some(("javivol_skew", "Skewness trade", "Rule"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![
        ParamDef { key: "unwind", label: "Business days before expiry at which the options are closed (book 20; 0 = hold to expiry)", def: 20., min: 0., max: 40., step: 1. },
        ParamDef { key: "mid", label: "Trade the options at the midpoint (1) or buy at the ask and sell at the bid (0, the book's example)", def: 0., min: 0., max: 1., step: 1. }])
}

/// Black-Scholes price without dividends; delta is N(d1) for the call, N(d1) - 1 for the put.
fn bs(put: bool, s: f64, k: f64, t: f64, r: f64, v: f64) -> (f64, f64) {
    let d1 = ((s / k).ln() + (r + 0.5 * v * v) * t) / (v * t.sqrt());
    let call = s * ncdf(d1) - k * (-r * t).exp() * ncdf(d1 - v * t.sqrt());
    if put { (call - s + k * (-r * t).exp(), ncdf(d1) - 1.0) } else { (call, ncdf(d1)) }
}

/// Implied volatility by bisection; None when the price is outside the model's range.
fn implied(put: bool, px: f64, s: f64, k: f64, t: f64, r: f64) -> Option<f64> {
    let (mut lo, mut hi) = (0.001, 5.0);
    if px <= bs(put, s, k, t, r, lo).0 || px >= bs(put, s, k, t, r, hi).0 { return None; }
    for _ in 0..60 {
        let m = 0.5 * (lo + hi);
        if bs(put, s, k, t, r, m).0 < px { lo = m } else { hi = m }
    }
    Some(0.5 * (lo + hi))
}

/// Mondays to Fridays after day number `a` up to and including `b`.
fn weekdays(a: i64, b: i64) -> i64 { (a + 1..=b).filter(|d| (d + 2).rem_euclid(7) < 5).count() as i64 }

pub fn option_positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> {
    use crate::options::{self as opt, Contract, Q};
    if id != ID { return None; }
    let Some(chain) = x.options else { return Some(Err(crate::books::oiss::NO_CHAIN.into())) };
    let Some(tb) = x.extra.get("DTB3") else { return Some(Err("the 90-day T-bill series (DTB3) is not available".into())) };
    let unwind = p.get("unwind").copied().unwrap_or(20.).max(0.) as i64;
    let at_mid = p.get("mid").copied().unwrap_or(0.) >= 0.5;
    let mut w = opt::Window::new(chain, x, 8);
    let no = |i: usize| opt::day_no(opt::ymd(&x.r[i].date));
    // rate printed before bar i
    let rate = |i: usize| (i.saturating_sub(10)..i).rev().map(|k| tb[k]).find(|r| r.is_finite()).map(|r| r / 100.0);
    let mid = |q: &Q| 0.5 * (q.bid + q.ask);
    let usable = |q: &Q| q.fill_close().is_some() && q.bid > 0.0 && q.ask >= q.bid;
    let buy = |q: &Q| if at_mid { mid(q) } else { q.ask };
    let sell = |q: &Q| if at_mid { mid(q) } else { q.bid };
    let mut out = Vec::new();
    let mut i = from.max(1);
    while i < to {
        let (today, s0) = (no(i), x.c[i]);
        let day = w.at(i);
        let pick = opt::expiries(day).into_iter().min_by_key(|&e| (crate::books::leglien::friday(e) - today - 91).abs()).and_then(|e| {
            let kc = opt::nearest(&opt::strikes(day, e, false), 1.10 * s0)?;
            let kp = opt::nearest(&opt::strikes(day, e, true), 0.90 * s0)?;
            let c = *opt::find(day, Contract { expiry: e, put: false, strike: kc })?;
            let pt = *opt::find(day, Contract { expiry: e, put: true, strike: kp })?;
            (usable(&c) && usable(&pt)).then_some((e, c, pt))
        });
        let Some((e, c, pt)) = pick else { i += 1; continue };
        let fri = crate::books::leglien::friday(e);
        let t0 = (fri - today) as f64 / 365.0;
        let ivs = rate(i).and_then(|r| Some((implied(false, mid(&c), s0, c.strike, t0, r)?, implied(true, mid(&pt), s0, pt.strike, t0, r)?)));
        let Some((vc, vp)) = ivs else { i += 1; continue };
        let (cc, cp) = (Contract { expiry: e, put: false, strike: c.strike }, Contract { expiry: e, put: true, strike: pt.strike });
        let (paid, got) = (buy(&c), sell(&pt));
        let (mut lc, mut lp, mut hedge, mut interest) = (mid(&c), mid(&pt), 0.0, 0.0);
        let (end, mut pnl, mut j, mut open) = (opt::last_day(x, e), vec![0.0], i, true);
        let mut why = String::from("open");
        for k in i + 1..=to {
            // hedge held from the previous close: short (call delta - put delta)
            let h = k - 1;
            let (t, r) = ((fri - no(h)) as f64 / 365.0, rate(h).unwrap_or(0.0));
            let delta = if t > 0.0 { bs(false, x.c[h], c.strike, t, r, vc).1 - bs(true, x.c[h], pt.strike, t, r, vp).1 } else { 0.0 };
            hedge -= delta * (x.c[k] - x.c[h]);
            interest += delta * ((r * (no(k) - no(h)) as f64 / 365.0).exp() - 1.0) * x.c[h];
            let (qc, qp) = (w.quote(k, cc), w.quote(k, cp));
            if let Some((m, _)) = qc.and_then(|q| q.mark()) { lc = m; }
            if let Some((m, _)) = qp.and_then(|q| q.mark()) { lp = m; }
            j = k;
            let out_now = unwind > 0 && weekdays(no(k), fri) <= unwind;
            // a call nobody bids for is given up for nothing; otherwise both legs need a contract that traded that day
            let call_out = qc.and_then(|a| if a.bid <= 0.0 { Some(0.0) } else { usable(&a).then(|| sell(&a)) });
            let done = match (out_now, call_out, qp) {
                (true, Some(a), Some(b)) if usable(&b) => Some((a, buy(&b), format!("unwound within {unwind} business days of expiry"))),
                _ if end == Some(k) => Some((opt::intrinsic(cc, x.c[k]), opt::intrinsic(cp, x.c[k]), "settled at expiry".into())),
                _ => None,
            };
            if let Some((cv, pv, text)) = done {
                pnl.push((cv - paid) - (pv - got) + hedge + interest);
                (open, why) = (false, text);
                break;
            }
            pnl.push((lc - paid) - (lp - got) + hedge + interest);
        }
        out.push(opt::Pos { dir: 1.0, s0, entry_i: i, exit_i: j, pnl, open,
            reason: format!("{why} · bought {} call at {paid:.2} (IV {:.1}%), sold {} put at {got:.2} (IV {:.1}%), exp {e}, on {} at {s0:.2} · hedge {hedge:+.2}, interest {interest:+.2}",
                c.strike, vc * 100.0, pt.strike, vp * 100.0, x.r[i].date) });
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
    fn implied_volatility_round_trips_and_weekdays() {
        for put in [false, true] {
            let k = if put { 90.0 } else { 110.0 };
            let (px, _) = bs(put, 100.0, k, 0.25, 0.02, 0.2);
            assert!((implied(put, px, 100.0, k, 0.25, 0.02).unwrap() - 0.2).abs() < 1e-6);
        }
        // Friday 2026-12-18 to Friday 2026-12-25: five weekdays
        assert_eq!(weekdays(crate::options::day_no(20261218), crate::options::day_no(20261225)), 5);
    }
}
