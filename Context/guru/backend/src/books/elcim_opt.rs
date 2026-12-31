//! Elder, "Come Into My Trading Room" (2002), book pp.198-202 (pdf 209-213): writing far out-of-the-money options. R4 #1180 (row 2504), with the
//! exits of Angell (R4 #1214, rows 4528, 4530, 4531) as options. Real option quotes only. Lane K6.
//! Reference: authors/conv-1123/k6-elopt/ref_elopt.py.
use crate::books::elcim::{ema, weekly};
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::options::{self as opt, Contract, Q};

pub const WRITE: &str = "elcim_naked_write";
pub const PUT: &str = "elcim_reversal_put";

const PUT_NOTE: &str = "[3 unstated choices, UNVERIFIED: no result table] The \"major reversal signal\" is read as the book's strongest one, a bearish divergence of the daily MACD-Histogram (12, 26, 9; pp.106-107; R4 #1180). (1) The two peaks are the histogram's highest bars of two neighbouring stretches above zero; price must reach a higher high in the second. (2) \"Cheap, far-out-of-the-money\": going down from the first strike below the close, the first put whose next lower strike is at most 0.05 cheaper at the ask. (3) Month: the latest monthly expiry at most 62 days away. Engine conventions: bought at the ask and sold at the bid of a contract that traded that day (R4 #1214); sold on the first day the bid is at least ten times the price paid, else held to expiry at intrinsic value; no stop (none is possible, p.197); one position at a time. Puts only (p.196: uptrends are better traded with stocks). SPY / QQQ / IWM options only.";

const WRITE_NOTE: &str = "[3 unstated choices, UNVERIFIED: no result table] (1) How far out: the trend is the slope of the 26-week average (completed weeks); the level where it would change is that average itself, so the strike is the first listed one beyond it and it is also the underlying stop. (2) Bands are \"tight\" when the 20-day, 2-deviation Bollinger width is below its own 125-day average; nothing is written then. (3) Month: the first monthly expiry 30 to 60 days away. Engine conventions: sold at the bid and bought back at the ask of a contract that traded that day (R4 #1214); a day without such a quote leaves the exit waiting (counted in the trade's reason); the stop is read on the underlying's daily high / low and filled at that day's closing quote, never at the moment of the touch; one position at a time, the next no earlier than the day after the exit; held to expiry it settles at intrinsic value. SPY / QQQ / IWM options only. Not applied: the 10 % insurance account and position sizing.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: WRITE, name: "Write far out-of-the-money puts in an uptrend, calls in a downtrend", group: "Ch 6 · Writing options", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: crate::books::elcim::BOOK,
        rules: &[
            "E|\"When the trend is up, sell the hope that it will turn down, and when it's down, sell the hope it'll turn up. Do not write options when markets are flat and Bollinger bands are tight\" (p.200)",
            "F|\"Estimate how far, with a generous safety margin, the market would have to move in order to change its trend, and write an option beyond that zone\"; \"no more than two months to the expiration\" (pp.200-201)",
            "X|\"Set a stop on the underlying stock, future, or index and not on the price of your option. Buy back that option if the underlying security reaches your stop level\" (p.201); otherwise it expires",
        ],
        notes: WRITE_NOTE, claim: None },
    StrategyDef { id: PUT, name: "Buy cheap far out-of-the-money puts on a major reversal signal", group: "Ch 6 · Buying options", session: 0,
        dir: "Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: crate::books::elcim::BOOK,
        rules: &[
            "E|\"MACD-Histogram flashes a signal to go short when it ticks down from its second peak\" after it \"falls below its zero line\" between the peaks while price makes a higher high (pp.106-107)",
            "F|\"Avoid puts with more than two months of life\"; \"Look for cheap puts whose price reflects no hope\" (p.197)",
            "X|\"Aim for a 10-fold gain or better\"; \"You can't place a stop on it\" (p.197)",
        ],
        notes: PUT_NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        WRITE => Some(("elcim_naked_write", "Elder option writing", "Far out-of-the-money")),
        PUT => Some(("elcim_reversal_put", "Elder reversal puts", "MACD-Histogram divergence")),
        _ => None,
    }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id == PUT { return Some(Vec::new()); }
    (id == WRITE).then(|| vec![
        ParamDef { key: "buyback", label: "Take profit: buy back once the option costs at most this share of the premium (0 = off; 0.10 Elder p.199, 0.50 Angell, Sure-Thing Options Trading, p.113)", def: 0., min: 0., max: 0.5, step: 0.05 },
        ParamDef { key: "stop", label: "Stop: 0 = trend level (Elder), 1 = underlying reaches the strike (Angell p.111), 2 = option closes a third above the premium (Angell p.109, his example)", def: 0., min: 0., max: 2., step: 1. },
    ])
}

/// A quote that can be dealt on: it traded and has both sides.
fn dealable(q: &Q) -> bool { q.traded() && q.bid > 0. && q.ask >= q.bid }

/// Bollinger width (4 sd / mean, 20 days) below its own 125-day average; None while warming up.
fn tight(c: &[f64]) -> Vec<Option<bool>> {
    let width: Vec<f64> = (0..c.len()).map(|i| if i < 19 { f64::NAN } else {
        let s = &c[i - 19..=i];
        let m = s.iter().sum::<f64>() / 20.;
        4. * (s.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / 20.).sqrt() / m
    }).collect();
    (0..c.len()).map(|i| (i >= 143).then(|| width[i] < width[i - 124..=i].iter().sum::<f64>() / 125.)).collect()
}

/// Bearish divergence (pp.106-107): true on the first downtick of a stretch above zero whose top is below the previous
/// stretch's top while its price high is above that stretch's price high. The value is that latest price high.
/// Bullish: pass the negated histogram and lows. Shared with schmacd_mhist_div zero=1.
pub(crate) fn bear_div(h: &[f64], high: &[f64]) -> Vec<Option<f64>> {
    let mut out = vec![None; h.len()];
    let (mut prev, mut now, mut done) = (None::<(f64, f64)>, None::<(f64, f64)>, false);
    for t in 1..h.len() {
        if h[t] > 0. {
            let (a, b) = now.unwrap_or((h[t], high[t]));
            now = Some((a.max(h[t]), b.max(high[t])));
            if !done && h[t] < h[t - 1] && prev.is_some_and(|(a, b)| now.is_some_and(|(c, d)| c < a && d > b)) { (out[t], done) = (now.map(|v| v.1), true); }
        } else if h[t] < 0. && now.is_some() {
            (prev, now, done) = (now.take(), None, false);
        }
    }
    out
}

fn put_positions(x: &Ctx, from: usize, to: usize) -> Result<Vec<opt::Pos>, String> {
    let Some(chain) = x.options else { return Err(crate::books::oiss::NO_CHAIN.into()) };
    let hist = crate::books::elcim::macd_hist(&x.c, 12, 26, 9);
    let signal = bear_div(&hist, &x.h);
    let day = |i: usize| opt::day_no(opt::ymd(&x.r[i].date));
    let mut w = opt::Window::new(chain, x, 8);
    let (mut out, mut free) = (Vec::new(), from);
    for i in from..to {
        if i < free || signal[i].is_none() { continue; }
        let today = w.at(i);
        let Some(e) = opt::expiries(today).into_iter().filter(|&e| (1..=62).contains(&(opt::day_no(opt::ltd(x, e)) - day(i)))).max() else { continue };
        let mut ks: Vec<f64> = opt::strikes(today, e, true).into_iter().filter(|&k| k < x.c[i]).collect();
        ks.sort_by(|a, b| b.total_cmp(a));
        let ask = |w: &mut opt::Window, k: f64| w.quote(i, Contract { expiry: e, put: true, strike: k }).filter(dealable).map(|q| q.ask);
        let Some((strike, paid)) = ks.windows(2).find_map(|p| {
            let (a, b) = (ask(&mut w, p[0])?, ask(&mut w, p[1])?);
            (a - b <= 0.05 + 1e-9).then_some((p[0], a))
        }) else { continue };
        let c = Contract { expiry: e, put: true, strike };
        let end = opt::last_day(x, e);
        let (mut pnl, mut marks, mut last, mut j, mut open) = (vec![0.0], opt::Marks::default(), paid, i, true);
        let (mut got, mut why) = (0.0, "open".to_string());
        for k in i + 1..=to {
            j = k;
            let q = w.quote(k, c);
            let m = q.and_then(|q| q.mark());
            marks.add(m.map(|m| m.1));
            if let Some((v, _)) = m { last = v; }
            if let Some(q) = q.filter(dealable).filter(|q| q.bid >= 10. * paid - 1e-9) {
                (got, why, open) = (q.bid, "tenfold".to_string(), false);
                pnl.push(got - paid);
                break;
            }
            if end == Some(k) {
                got = opt::intrinsic(c, x.c[k]);
                (why, open) = (format!("final settlement {got:.2} on the last trading day"), false);
                pnl.push(got - paid);
                break;
            }
            pnl.push(last - paid);
        }
        out.push(opt::Pos { dir: -1., s0: x.c[i], entry_i: i, exit_i: j, pnl, open, traded: [paid, if open { last } else { got }],
            reason: format!("{why} · bought put {strike} exp {e} at {paid:.2} (ask) · {}", marks.text()) });
        if open { break; }
        free = j + 1;
    }
    Ok(out)
}

pub fn option_positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<opt::Pos>, String>> {
    if id == PUT { return Some(put_positions(x, from, to)); }
    if id != WRITE { return None; }
    let Some(chain) = x.options else { return Some(Err(crate::books::oiss::NO_CHAIN.into())) };
    let get = |k: &str| p.get(k).copied().unwrap_or(0.0);
    let (buyback, stop) = (get("buyback"), get("stop").round() as i64);
    let (week, narrow) = (weekly(x), tight(&x.c));
    let slow = ema(&week.close, 26);
    let day = |i: usize| opt::day_no(opt::ymd(&x.r[i].date));
    let mut w = opt::Window::new(chain, x, 8);
    let (mut out, mut free) = (Vec::new(), from);
    for i in from..to {
        if i < free || narrow[i] != Some(false) { continue; }
        let Some(level) = week.at[i].map(|k| slow[k]).filter(|v| v.is_finite()) else { continue };
        let put = match week.slope(&slow, i) { 1 if x.c[i] > level => true, -1 if x.c[i] < level => false, _ => continue };
        let today = w.at(i);
        let Some(e) = opt::expiries(today).into_iter().find(|&e| (30..=60).contains(&(opt::day_no(opt::ltd(x, e)) - day(i)))) else { continue };
        let ks = opt::strikes(today, e, put);
        let beyond = ks.into_iter().filter(|&k| if put { k < level } else { k > level });
        let Some(strike) = (if put { beyond.fold(None, |a: Option<f64>, k| Some(a.map_or(k, |v| v.max(k)))) } else { beyond.fold(None, |a: Option<f64>, k| Some(a.map_or(k, |v| v.min(k)))) }) else { continue };
        let c = Contract { expiry: e, put, strike };
        let Some(px0) = w.quote(i, c).filter(dealable).map(|q| q.bid) else { continue };
        let guard = if stop == 1 { strike } else { level };
        let end = opt::last_day(x, e);
        let (mut pnl, mut marks, mut last, mut j, mut open) = (vec![0.0], opt::Marks::default(), px0, i, true);
        let (mut pending, mut why) = (None::<&str>, "open".to_string());
        let (mut paid, mut waited) = (0.0, 0);
        for k in i + 1..=to {
            j = k;
            let q = w.quote(k, c);
            let m = q.and_then(|q| q.mark());
            marks.add(m.map(|m| m.1));
            if let Some((v, _)) = m { last = v; }
            let deal = q.filter(dealable);
            let hit = stop != 2 && if put { x.l[k] <= guard } else { x.h[k] >= guard };
            let lost = stop == 2 && deal.and_then(|q| q.fill_close()).is_some_and(|v| v >= px0 * 4. / 3.);
            if pending.is_none() {
                pending = if hit { Some("underlying stop") } else if lost { Some("option a third above the premium") }
                    else if buyback > 0. && deal.is_some_and(|q| q.ask <= buyback * px0) { Some("bought back, premium nearly earned") } else { None };
            }
            if let (Some(reason), Some(q)) = (pending, deal) {
                (paid, why, open) = (q.ask, reason.to_string(), false);
                pnl.push(px0 - paid);
                break;
            }
            waited += usize::from(pending.is_some());
            if end == Some(k) {
                paid = opt::intrinsic(c, x.c[k]);
                (why, open) = (format!("final settlement {paid:.2} on the last trading day"), false);
                pnl.push(px0 - paid);
                break;
            }
            pnl.push(px0 - last);
        }
        out.push(opt::Pos { dir: if put { 1. } else { -1. }, s0: x.c[i], entry_i: i, exit_i: j, pnl, open, traded: [px0, if open { last } else { paid }],
            reason: format!("{why} · sold {} {strike} exp {e} at {px0:.2} (bid), trend level {level:.2} · {waited} days waited for a quote · {}", if put { "put" } else { "call" }, marks.text()) });
        if open { break; }
        free = j + 1;
    }
    Some(Ok(out))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    option_positions(id, x, from, to, p).map(|r| opt::account(r.unwrap_or_default(), from, to, 0.0).trades)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn divergence_needs_the_zero_cross_and_a_higher_price() {
        let h = [1., 3., 2., -1., 1., 2., 1.];
        let up = [10., 11., 11., 9., 12., 12., 12.];
        assert_eq!(bear_div(&h, &up).iter().position(Option::is_some), Some(6));
        assert_eq!(bear_div(&h, &up)[6], Some(12.));
        assert!(bear_div(&h, &[10.; 7]).iter().all(Option::is_none));
        assert!(bear_div(&[1., 3., 2., 1., 1., 2., 1.], &up).iter().all(Option::is_none));
    }

    #[test]
    fn narrowing_swings_are_tight_and_widening_are_not() {
        let wave = |a: fn(usize) -> f64| (0..300).map(|i| 100. + a(i) * if i % 2 == 0 { 1. } else { -1. }).collect::<Vec<_>>();
        assert_eq!(tight(&wave(|i| 1. + (300 - i) as f64 / 100.))[299], Some(true));
        assert_eq!(tight(&wave(|i| 1. + i as f64 / 100.))[299], Some(false));
        assert_eq!(tight(&wave(|_| 1.))[100], None);
    }
}
