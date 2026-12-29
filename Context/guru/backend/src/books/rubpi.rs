//! Mark Rubinstein, "Rubinstein on Derivatives" (Risk Books 1999; catalogue row D054999). Book id `rubpi`. Sections 7.2-7.3 (pdf pp.357-377): one-year, zero-percent-floor portfolio insurance by
//! dynamic replication, run by the book on the S&P 500 and a one-year T-bill for 1981, 1982 and 1985. Lane K1 (R4 #540).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "rubpi";
const ID: &str = "rubpi_floor0";
/// R4 #1071: the two arbitrage spreads, on real NIFTY / NIFTYBANK option prices (src/options.rs).
const BOX: &str = "rubpi_box_spread";
const SMILE: &str = "rubpi_smile_spread";
const BOUNDS: &str = "rubpi_price_bounds";
const REPO: &str = crate::books::kpdr::SERIES;
/// RBI repo rate in force on the first row of RBI_REPO_RATE.csv (HB44-2019); the series holds only the changes.
const REPO_START: (&str, f64) = ("2003-03-03", 7.5);
const BOX_NOTE: &str = "[Declared readings, R4 #1071; unverified] Printed (p.151, pdf p.168): when C(K1) - P(K1) - C(K2) + P(K2) exceeds (K2 - K1) discounted at the riskless rate, sell C(K1) and P(K2), buy C(K2) and P(K1). Three choices the book leaves open: the strike pair (K1 the listed strike nearest the close, K2 one listed step above), the expiry (nearest monthly) and the fill (next open). The RBI repo rate stands for the riskless rate. No cost threshold is added. Four daily option prices are not simultaneous, so a gap seen here need not have been tradable. Interest on the premium received is not credited, so the result is the premium received less (K2 - K1).";
const SMILE_NOTE: &str = "[Declared readings, R4 #1071; unverified] Printed (p.317, pdf p.342): of two European calls on one asset with one expiry and different strikes, sell the one with the higher Black-Scholes implied volatility and hedge it by buying the other; p.318 calls it a neutral bull or bear spread, so the calls are held in the delta-neutral ratio. Four choices the book leaves open: the strike pair (the strike nearest the close and one listed step above), the expiry (nearest monthly), the exit (held to expiry) and the fill (next open). Any difference in implied volatility counts, as printed. The RBI repo rate stands for the riskless rate, dividends are ignored, and the hedge is not rebalanced.";

const BOUNDS_NOTE: &str = "[Declared readings, R4 #1071; unverified] Printed (pp.192-194 of the pdf, Table 3.9): a bull spread is worth no more than the present value of the strike gap, an equally spaced butterfly is never worth less than zero, and the longer option is worth at least the shorter one. The book prints these as relations that hold without arbitrage; selling or buying what breaks them follows from its proofs. Options: relation 0 = bull spread, 1 = butterfly, 2 = time spread; puts = 1 uses puts. Three choices the book leaves open: the strikes (the one nearest the close and one or two listed steps above), the expiry (nearest monthly; the time spread also uses the next one) and the fill (next open). The time spread is closed when the shorter option expires. The book says the time relation need not hold for European calls on an asset with payouts, or for puts, so a breach there is not a sure profit. The RBI repo rate stands for the riskless rate, no cost threshold is added, and daily option prices of different contracts are not simultaneous.";

const NOTE: &str = "[Declared readings, R4 #339/#554; unverified] Printed (pdf pp.357-377): each one-year policy starts with a 0% floor; the upside capture comes from Black-Scholes on the volatility relative to cash and is recalculated, with a new volatility estimate, before every trade; the S&P 500 share is delta x index / insured value and the rest is held in one-year T-bills; trade when the index return divided by the bill return since the last trade is close to 1.04 or 0.96, or after 32 trading days; if cash alone only just reaches the floor, hold 100% cash to the payoff date. Four choices the book leaves open: (1) the relative volatility is the standard deviation of the daily index-over-bill log returns of the trailing 504 trading days, annualised with 252 (the book says 'based on the last couple of years'; this measures its relative volatility of p.368 directly, so the cash volatility and correlation are not separate inputs); (2) 'close to 1.04 or 0.96' = the first close at or beyond them; (3) the plan restarts at each year's last close; (4) the 32-day clause fires on the 32nd trading day after the last trade (the book's printed dates are mostly 33 days apart, one is 32). The 0% floor is an aim and is not held: 14 of the 31 calendar years 1996-2026 end below zero, the worst 2020 at -1.32%. Data adaptations (#340): the bill leg is the held 3-month DTB3 bill index (actual/360), with the same print discounting the floor (the previous day's print is not yet out at the close), in place of the one-year bill; time to the payoff date is calendar days / 365; runs on SPY only; SPY closes carry no reinvested dividends, so results are below the book's S&P 500 fund. The 4% and 32-day tests and the share use the account really held, from the fill prices (p.371). In years with bill yields near zero there is almost no room for risk, so the plan sits in cash. The book assumes no costs; the engine's costs are charged on the whole position at each revision.";

fn spread(id: &'static str, name: &'static str, rules: &'static [&'static str], notes: &'static str) -> StrategyDef {
    StrategyDef { id, name, group: "Option arbitrage", session: 0, dir: "Market neutral", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[REPO], book: BOOK, rules, notes, claim: None }
}

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Portfolio insurance: one-year 0% floor by dynamic replication (4% moves or 32 days)", group: "Portfolio insurance", session: 0,
        dir: "Long only", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["DTB3"], book: BOOK,
        rules: &[
            "F|At each year's last close start a new one-year plan that aims not to lose money (0% floor); the Black-Scholes formula sets how much goes into the S&P 500 fund, the rest earns bill interest (pdf pp.367-371)",
            "E|Recalculate and trade when the fund has gained or lost 4% against bills since the last trade, or after 32 trading days (p.367)",
            "X|Stop-out: all cash to year end once cash alone only just reaches the floor (p.363); otherwise out at the year's last close",
        ],
        notes: NOTE, claim: None },
        spread(BOX, "Box spread: sell the overpriced box, hold to expiry", &[
            "E|\"Therefore, C(K1) - P(K1) - C(K2) + P(K2) > (K2 - K1)r^-t. The recipe for arbitrage profits is thus to sell C(K1) and P(K2) and buy C(K2) and P(K1).\" (p.151)",
            "X|All four European options run to expiry"], BOX_NOTE),
        spread(SMILE, "Volatility smile spread: sell the higher implied volatility call, hedge with the other", &[
            "E|\"the first option must be overpriced relative to the second ... a profitable trading strategy would be to sell the first option, hedging it by a purchase of the second option\" (p.317)",
            "X|Both calls run to expiry (our choice)"], SMILE_NOTE),
        spread(BOUNDS, "Option price bounds: trade a bull spread, butterfly or time spread that breaks them", &[
            "E|\"the spread can be worth no more than the present value of this\"; \"C(K1) - 2C(K2) + C(K3) > 0\"; \"C(t2) >= C(t1)\" (pdf pp.192-194): take the other side of whichever is broken",
            "X|Held to expiry; the time spread is closed when the shorter option expires"], BOUNDS_NOTE)]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        ID => Some(("rubpi", "Rubinstein portfolio insurance", "dynamic floor replication")),
        BOX => Some(("rubpi_arb", "Rubinstein option spreads", "Box spread")),
        SMILE => Some(("rubpi_arb", "Rubinstein option spreads", "Smile spread")),
        BOUNDS => Some(("rubpi_arb", "Rubinstein option spreads", "Price bounds")),
        _ => None,
    }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id == BOX || id == SMILE || id == BOUNDS {
        let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
        let mut v = vec![p("steps", "Listed strikes between the two options (K1 is the one nearest the close)", 1., 1., 10., 1.),
            p("expiry", "Which monthly expiry (1 = nearest)", 1., 1., 3., 1.), crate::connors::fill_param()];
        if id == SMILE { v.push(p("exit", "1 = close as soon as the sold call no longer has the higher implied volatility", 0., 0., 1., 1.)); }
        if id == BOUNDS { v.extend([p("relation", "0 = bull spread, 1 = butterfly, 2 = time spread", 0., 0., 2., 1.), p("puts", "1 = use puts", 0., 0., 1., 1.)]); }
        return Some(v);
    }
    if id != ID { return None; }
    Some(vec![
        ParamDef { key: "window", label: "Volatility look-back, trading days (two years)", def: 504., min: 63., max: 1260., step: 21. },
        ParamDef { key: "move", label: "Relative move that triggers a trade, %", def: 4., min: 1., max: 15., step: 0.5 },
        ParamDef { key: "days", label: "Maximum trading days between trades", def: 32., min: 5., max: 128., step: 1. },
        ParamDef { key: "floor_steps", label: "1 = ask for a +0.6% floor and lower it to 0.4, 0.2, 0% on each stop-out (pp.375-376)", def: 0., min: 0., max: 1., step: 1. },
        crate::connors::fill_param(),
    ])
}

pub(crate) fn ncdf(x: f64) -> f64 {
    let t = 1.0 / (1.0 + 0.231_641_9 * x.abs());
    let poly = t * (0.319_381_530 + t * (-0.356_563_782 + t * (1.781_477_937 + t * (-1.821_255_978 + t * 1.330_274_429))));
    let tail = (-0.5 * x * x).exp() / (2.0 * std::f64::consts::PI).sqrt() * poly;
    if x >= 0.0 { 1.0 - tail } else { tail }
}

/// Target fraction in the index: value v = pv + call(z, pv) with z = upside capture x index; mix = z N(d1) / v.
fn mix(v: f64, pv: f64, sd: f64) -> f64 {
    if v <= pv { return 0.0; }
    if sd <= 1e-9 { return 1.0; }
    let (mut lo, mut hi) = (0.0f64, 4.0 * v + 4.0 * pv);
    for _ in 0..80 {
        let z = 0.5 * (lo + hi);
        let d1 = (z / pv).ln() / sd + 0.5 * sd;
        if z * ncdf(d1) - pv * ncdf(d1 - sd) > v - pv { hi = z } else { lo = z }
    }
    (lo * ncdf((lo / pv).ln() / sd + 0.5 * sd) / v).clamp(0.0, 1.0)
}

/// Revisions as (bar, share in the index, reason); the rest of the account is in bills. `s` = index closes, `bill` = the bill index
/// (rotation.rs bills()), `tb` = the raw DTB3 prints used to discount the floor. A revision at bar k uses nothing after k.
pub fn events(x: &Ctx, s: &[f64], o: Option<(&[f64], &[f64])>, bill: &[f64], tb: &[f64], from: usize, to: usize, p: &Params) -> Vec<(usize, f64, String)> {
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (n, mv, maxd) = (g("window", 504.).max(2.) as usize, g("move", 4.) / 100., g("days", 32.) as usize);
    let year_end = |i: usize| i + 1 < x.r.len() && x.r[i + 1].date[..4] != x.r[i].date[..4];
    let vol = |k: usize| -> f64 {
        if k < n { return f64::NAN; }
        let r: Vec<f64> = (k + 1 - n..=k).map(|i| (s[i] / s[i - 1]).ln() - (bill[i] / bill[i - 1]).ln()).collect();
        let m = r.iter().sum::<f64>() / n as f64;
        (r.iter().map(|v| (v - m).powi(2)).sum::<f64>() / (n - 1) as f64 * 252.).sqrt()
    };
    // share for insured value v (the floor is 1) at bar k, with the day count to 31 December of the payoff year
    let steps: &[f64] = if g("floor_steps", 0.) > 0.5 { &[1.006, 1.004, 1.002, 1.] } else { &[1.] };
    let target = |k: usize, v: f64, end: i64, floor: f64| -> Option<(f64, bool, f64)> {
        let rate = (k.saturating_sub(9)..k.saturating_sub(1)).rev().map(|i| tb[i]).find(|r| r.is_finite())? / 100.; // same print as rotation::bills(): k-1's is not out by the close of k
        let days = (end - crate::day_number(&x.r[k].date)).max(0) as f64;
        let pv = floor * (1. + rate / 360.).powf(-days);
        let sd = vol(k);
        if !sd.is_finite() { return None; }
        Some((mix(v, pv, sd * (days / 365.).sqrt()), v <= pv, sd))
    };
    let mut out = Vec::new();
    let mut step = 0;
    // a stop-out above the last floor lowers the floor instead of leaving the index
    let lowering = |k: usize, v: f64, end: i64, step: &mut usize| {
        let mut t = target(k, v, end, steps[*step]);
        while t.is_some_and(|t| t.1) && *step + 1 < steps.len() { *step += 1; t = target(k, v, end, steps[*step]); }
        t
    };
    // R4 #893 (3), p.371: the account really held. v = its value when the holdings (share w) were last traded, at prices sr / br;
    // an order decided at one close is filled at the next real open (at the close itself when `o` is None).
    let (mut v, mut w, mut sr, mut br, mut last, mut end, mut live, mut held) = (1.0, 0.0, 1.0, 1.0, 0usize, 0i64, false, false);
    let mut pending: Option<(usize, f64)> = None;
    for k in from..=to {
        if let (Some((f, share)), Some((so, bo))) = (pending, o) {
            if f <= k { v *= if held { w * so[f] / sr + (1. - w) * bo[f] / br } else { 1. }; (w, sr, br, last, held, pending) = (share, so[f], bo[f], f, true, None); }
        }
        if pending.is_some() { continue; }
        let now = if held { v * (w * s[k] / sr + (1. - w) * bill[k] / br) } else { 1.0 };
        let (order, why) = if year_end(k) && k < to {
            // restart: a new one-year policy from this close, the account at this close = 1
            end = crate::day_number(&format!("{}-12-31", &x.r[k + 1].date[..4]));
            v /= now;
            live = false;
            step = 0;
            let Some((share, _, sd)) = lowering(k, 1., end, &mut step) else { continue };
            live = true;
            (share, format!("new one-year policy, volatility {:.1}%, {:.1}% in the index", sd * 100., share * 100.))
        } else {
            if !live { continue; }
            let ratio = (s[k] / sr) / (bill[k] / br);
            let was = step;
            let Some((share, stop, sd)) = lowering(k, now, end, &mut step) else { continue };
            if !(stop || step > was || ratio >= 1. + mv || ratio <= 1. - mv || k - last >= maxd) { continue; }
            live = !stop;
            if stop { (0., "stop-out: all cash until the payoff date".into()) } else { (share, format!("revision, volatility {:.1}%, {:.1}% in the index", sd * 100., share * 100.)) }
        };
        out.push((k, order, why));
        match o {
            None => { v *= if held { w * s[k] / sr + (1. - w) * bill[k] / br } else { 1. }; (w, sr, br, last, held) = (order, s[k], bill[k], k, true); }
            Some(_) => match crate::connors::next_real(x, k, to) { Some(f) => pending = Some((f, order)), None => break },
        }
    }
    out
}

/// The account is simulated by books/rotation.rs (two legs: the fund and the bill index).
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

/// Black-Scholes value and delta of a European call without dividends; `r` = annual rate (compounded once a year).
fn call(s: f64, k: f64, t: f64, r: f64, vol: f64) -> (f64, f64) {
    let pv = k * (1. + r).powf(-t);
    let sd = vol * t.sqrt();
    let d1 = (s / pv).ln() / sd + 0.5 * sd;
    (s * ncdf(d1) - pv * ncdf(d1 - sd), ncdf(d1))
}

/// (implied volatility, delta); None when the price is outside what any volatility can give.
fn implied(px: f64, s: f64, k: f64, t: f64, r: f64) -> Option<(f64, f64)> {
    let (mut lo, mut hi) = (1e-3, 5.0);
    if !(t > 0.) || px <= call(s, k, t, r, lo).0 || px >= call(s, k, t, r, hi).0 { return None; }
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if call(s, k, t, r, mid).0 > px { hi = mid } else { lo = mid }
    }
    Some((lo, call(s, k, t, r, lo).1))
}

fn repo(date: &str) -> Option<f64> {
    let changes = crate::books::full_series(REPO)?;
    (date >= REPO_START.0).then(|| (REPO_START.1 + changes.range(REPO_START.0.to_string()..=date.to_string()).map(|c| c.1).filter(|v| v.is_finite()).sum::<f64>() / 100.) / 100.)
}

pub fn option_positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> {
    use crate::options::{self as opt, Contract, Q};
    if id != BOX && id != SMILE && id != BOUNDS { return None; }
    let Some(chain) = x.options else { return Some(Err(crate::books::oiss::NO_CHAIN.into())) };
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (steps, nth) = (g("steps", 1.).round().max(1.) as usize, g("expiry", 1.).round().max(1.) as usize);
    let at_close = crate::connors::at_close(p);
    let gap_exit = id == SMILE && g("exit", 0.) >= 0.5;
    let relation = if id == BOUNDS { g("relation", 0.).round() as i64 } else { -1 };
    let puts = g("puts", 0.) >= 0.5;
    let mut w = opt::Window::new(chain, x, 8);
    let mut out = Vec::new();
    let mut i = from;
    while i <= to {
        // the signal is read on bar i; the fill is on bar j
        let j = if at_close { i } else { i + 1 };
        if j > to { break; }
        let today = opt::ymd(&x.r[i].date);
        let Some(rate) = repo(&x.r[i].date) else { i += 1; continue };
        let day = w.at(i).to_vec();
        let Some(expiry) = opt::expiries(&day).into_iter().filter(|&e| opt::ltd(x, e) > opt::ymd(&x.r[j].date)).nth(nth - 1) else { i += 1; continue };
        let t = (opt::day_no(expiry) - opt::day_no(today)) as f64 / 365.;
        let mut ks = opt::strikes(&day, expiry, false);
        ks.sort_by(f64::total_cmp);
        let pair = opt::nearest(&ks, x.c[i]).and_then(|k1| ks.iter().position(|&k| k == k1)).and_then(|n| Some((*ks.get(n)?, *ks.get(n + steps)?)));
        let Some((k1, k2)) = pair else { i += 1; continue };
        let c = |put, strike| Contract { expiry, put, strike };
        let px = |c: Contract| opt::find(&day, c).and_then(Q::fill_close);
        // legs as (contract, quantity: -1 sold, +hedge bought)
        let legs: Option<Vec<(Contract, f64)>> = if id == BOUNDS {
            (|| {
                let pv = (1. + rate).powf(-t);
                match relation {
                    // bull spread worth more than the discounted strike gap: sell it
                    0 => {
                        let (dear, cheap) = if puts { (c(true, k2), c(true, k1)) } else { (c(false, k1), c(false, k2)) };
                        (px(dear)? - px(cheap)? > (k2 - k1) * pv).then(|| vec![(dear, -1.), (cheap, 1.)])
                    }
                    // equally spaced butterfly below zero: buy it
                    1 => {
                        let n = ks.iter().position(|&k| k == k1)?;
                        let k3 = *ks.get(n + 2 * steps)?;
                        if ((k3 - k2) - (k2 - k1)).abs() > 1e-9 { return None; }
                        (px(c(puts, k1))? - 2. * px(c(puts, k2))? + px(c(puts, k3))? < 0.).then(|| vec![(c(puts, k1), 1.), (c(puts, k2), -2.), (c(puts, k3), 1.)])
                    }
                    // longer option cheaper than the shorter one: buy longer, sell shorter
                    _ => {
                        let far = opt::expiries(&day).into_iter().find(|&e| e > expiry)?;
                        let (near, far) = (c(puts, k1), Contract { expiry: far, put: puts, strike: k1 });
                        (px(far)? < px(near)?).then(|| vec![(far, 1.), (near, -1.)])
                    }
                }
            })()
        } else if id == BOX {
            (|| {
                let v = px(c(false, k1))? - px(c(true, k1))? - px(c(false, k2))? + px(c(true, k2))?;
                (v > (k2 - k1) * (1. + rate).powf(-t)).then(|| vec![(c(false, k1), -1.), (c(true, k2), -1.), (c(false, k2), 1.), (c(true, k1), 1.)])
            })()
        } else {
            (|| {
                let a = implied(px(c(false, k1))?, x.c[i], k1, t, rate)?;
                let b = implied(px(c(false, k2))?, x.c[i], k2, t, rate)?;
                if a.0 == b.0 { return None; }
                let ((sold, sd), (bought, bd)) = if a.0 > b.0 { ((c(false, k1), a.1), (c(false, k2), b.1)) } else { ((c(false, k2), b.1), (c(false, k1), a.1)) };
                (bd > 1e-3).then(|| vec![(sold, -1.), (bought, sd / bd)])
            })()
        };
        let Some(legs) = legs else { i += 1; continue };
        let fills: Option<Vec<f64>> = legs.iter().map(|l| w.quote(j, l.0).and_then(|q| if at_close { q.fill_close() } else { q.fill_open() })).collect();
        let Some(fills) = fills else { i += 1; continue };
        // exit = 1: the first close at which the sold call no longer has the higher implied volatility
        let gone = if gap_exit {
            let last = opt::last_day(x, expiry).map_or(to, |k| k.min(to));
            (j + 1..=last).find(|&k| {
                let t = (opt::day_no(expiry) - opt::day_no(opt::ymd(&x.r[k].date))) as f64 / 365.;
                let iv: Vec<Option<f64>> = legs.iter().map(|l| w.quote(k, l.0).and_then(|q| q.fill_close()).and_then(|v| implied(v, x.c[k], l.0.strike, t, repo(&x.r[k].date)?)).map(|v| v.0)).collect();
                matches!((iv[0], iv[1]), (Some(a), Some(b)) if a <= b)
            })
        } else { None };
        // time spread: the longer option is closed on the shorter one's last trading day
        let near_end = if relation == 2 { opt::last_day(x, expiry).filter(|&k| k <= to) } else { None };
        let (mut pnl, mut traded, mut exit, mut why, mut open, mut marks) = (Vec::new(), [0.0, 0.0], j, String::new(), false, Vec::new());
        for (&(leg, q), &px0) in legs.iter().zip(&fills) {
            let (k, mut leg_pnl, reason, o, m) = opt::follow(&mut w, x, leg, q, j, px0, to, &mut |k| {
                if leg.expiry != expiry && Some(k) == near_end { return Some((opt::Exit::Close, "the shorter option expired".to_string())); }
                // seen at a close: filled at that close only with fill = 1, else at the next open
                (gone.map(|g| if at_close { g } else { g + 1 }) == Some(k)).then(|| (if at_close { opt::Exit::Close } else { opt::Exit::Open }, "implied volatility gap closed".to_string()))
            });
            // a fill at the open earns the rest of that day
            if !at_close { if let Some(last) = w.quote(j, leg).and_then(|v| v.mark()) { leg_pnl[0] = q * (last.0 - px0); } }
            traded[0] += q.abs() * px0;
            traded[1] += q.abs() * (px0 + leg_pnl.last().copied().unwrap_or(0.) / q).max(0.);
            if pnl.len() < leg_pnl.len() { let end = pnl.last().copied().unwrap_or(0.); pnl.resize(leg_pnl.len(), end); }
            let end = leg_pnl.last().copied().unwrap_or(0.);
            for (n, v) in pnl.iter_mut().enumerate() { *v += leg_pnl.get(n).copied().unwrap_or(end); }
            if k >= exit { exit = k; why = reason; open = o; }
            marks.push(format!("{}{} {}{:.0} at {px0:.2}, {}", if q < 0. { "sold " } else { "bought " }, format!("{:.2}", q.abs()), if leg.put { "P" } else { "C" }, leg.strike, m.text()));
        }
        out.push(opt::Pos { dir: 1.0, s0: if at_close { x.c[j] } else { x.o[j] }, entry_i: j, exit_i: exit, pnl, traded, reason: format!("expiry {expiry}: {}; {why}", marks.join("; ")), open });
        if open { break; }
        i = exit.max(i + 1);
    }
    Some(Ok(out))
}

#[cfg(test)]
mod tests {
    use crate::Row;
    #[test]
    fn mix_matches_the_books_1985_trades() {
        // start (p.370): 9.4% bill, 11.3% volatility, one year -> 0.746
        assert!((super::mix(1.0, 1.0 / 1.094, 0.113) - 0.746).abs() < 0.002);
        // first trade (p.371): value 1,039, 9.1% for 49 weeks, volatility 12.0% -> 0.835
        let t = 49.0_f64 / 52.0;
        assert!((super::mix(1.039, 1.091_f64.powf(-t), 0.120 * t.sqrt()) - 0.835).abs() < 0.003);
        assert_eq!(super::mix(0.9, 0.91, 0.1), 0.0);
    }
    /// R4 #893 (3), p.371: the triggers and the share use the account really held, so "since the last trade" starts at the fill.
    #[test]
    fn a_move_is_measured_from_the_fill_not_from_the_signal_close() {
        let rows: Vec<Row> = (0..720).map(|i| { let c = if i < 672 { 100. + 0.3 * (i % 2) as f64 } else { 110. + 0.3 * (i % 2) as f64 };
            Row { ticker: "SPY".into(), date: format!("20{:02}-{:02}-{:02}", 10 + i / 336, (i / 28) % 12 + 1, i % 28 + 1), open: c, high: c + 1., low: c - 1., close: c, volume: None } }).collect();
        let mut x = crate::connors::Ctx::new(&rows, &rows, &[]);
        x.extra.insert("DTB3".into(), vec![5.0; rows.len()]);
        let data = std::collections::BTreeMap::from([("SPY".to_string(), rows.clone())]);
        let acc = crate::books::rotation::account(super::ID, &x, 0, rows.len() - 1, 0., &crate::connors::Params::new(), Some(&data)).unwrap().unwrap();
        let mut fills: Vec<usize> = acc.trades.iter().map(|t| t.legs[0].i).collect();
        fills.sort();
        fills.dedup();
        assert!(fills[0] == 672 && fills[1] - fills[0] >= 32, "{fills:?}");
    }
    /// R4 #1056, pp.375-376: with cash at 0.5% a year a 0.6% floor cannot be bought, so the plan drops to 0.4% and holds less than the 0% plan.
    #[test]
    fn floor_steps_lower_an_unaffordable_floor() {
        let s: Vec<f64> = (0..200).map(|i| 100. + (i % 2) as f64).collect();
        let rows: Vec<Row> = (0..200).map(|i| Row { ticker: "SPY".into(), date: format!("20{:02}-{:02}-{:02}", 10 + i / 100, i / 10 % 10 + 1, i % 10 + 1), open: s[i], high: s[i], low: s[i], close: s[i], volume: None }).collect();
        let x = crate::connors::Ctx::new(&rows, &rows, &[]);
        let (bill, tb) = (vec![1.0; 200], vec![0.5; 200]);
        let first = |steps: f64| super::events(&x, &s, None, &bill, &tb, 0, 199, &crate::connors::Params::from([("window".into(), 63.), ("floor_steps".into(), steps)]))[0].1;
        assert!(first(1.) > 0. && first(1.) < first(0.), "{} {}", first(1.), first(0.));
    }
    #[test]
    #[ignore]
    fn rubpi_dump() {
        let Ok(out) = std::env::var("RUBPI_DUMP") else { return };
        let num = |s: &str| s.trim().parse::<f64>().unwrap_or(f64::NAN);
        let mut rows: Vec<Row> = Vec::new();
        for l in std::fs::read_to_string("/home/server/.cache/strategy-vault-webapp/data/us_data.csv").unwrap().lines().skip(1) {
            let mut q = false;
            let l: String = l.chars().filter_map(|ch| match ch { '"' => { q = !q; None } ',' if q => None, _ => Some(ch) }).collect();
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != "SPY" { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            let date = if d[0].len() == 4 { c[1].to_string() } else { format!("{}-{}-{}", d[2], d[1], d[0]) };
            rows.push(Row { ticker: "SPY".into(), date, open: num(c[2]), high: num(c[3]), low: num(c[4]), close: num(c[5]), volume: None });
        }
        rows.sort_by(|a, b| a.date.cmp(&b.date));
        let bill: std::collections::HashMap<String, f64> = std::fs::read_to_string("/home/server/.cache/strategy-vault-webapp/data/extra_data/us/DTB3.csv").unwrap()
            .lines().skip(1).filter_map(|l| l.split_once(',').map(|(d, v)| (d.to_string(), num(v)))).collect();
        let mut x = crate::connors::Ctx::new(&rows, &rows, &[]);
        x.extra.insert("DTB3".into(), rows.iter().map(|r| bill.get(&r.date).copied().unwrap_or(f64::NAN)).collect());
        let data = std::collections::BTreeMap::from([("SPY".to_string(), rows.clone())]);
        let acc = crate::books::rotation::account(super::ID, &x, 0, rows.len() - 1, 0., &crate::connors::Params::new(), Some(&data)).unwrap().unwrap();
        let b = crate::books::rotation::bills(&x).unwrap();
        let ev = super::events(&x, &x.c, Some((&x.o, &b)), &b, x.extra.get("DTB3").unwrap(), 0, rows.len() - 1, &crate::connors::Params::new());
        let mut o = String::new();
        for (k, w, why) in ev { o += &format!("W\t{}\t{:.6}\t{}\n", rows[k].date, w, why.starts_with("stop") as u8); }
        for (k, v) in acc.equity.iter().enumerate() { o += &format!("E\t{}\t{:.6}\n", rows[k].date, v); }
        std::fs::write(out, o).unwrap();
    }
    #[test]
    fn implied_volatility_returns_the_volatility_it_was_priced_at() {
        let (px, delta) = super::call(100., 105., 0.25, 0.06, 0.3);
        let (iv, d) = super::implied(px, 100., 105., 0.25, 0.06).unwrap();
        assert!((iv - 0.3).abs() < 1e-6 && (d - delta).abs() < 1e-6, "{iv} {d}");
        assert!(super::implied(0.0, 100., 105., 0.25, 0.06).is_none());
    }
}
