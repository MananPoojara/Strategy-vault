//! Bill Kraft, 'Trade Your Way to Wealth: Earn Big Profits with No-Risk, Low-Risk, and Measured-Risk Strategies' (Wiley, 2008), Chapter 8 'Getting an Edge with
//! Exchange-Traded Funds', printed p.114 and Figure 8.1: the QQQQ 15-day / 30-day exponential moving average crossover, long and short. Book id `tywew`.
//! Lane K2 (catalogue 14 Dec 2026, D058172). Independent reference authors/catalog-1214/K2/tywew_ref.py.
//! R4 #1053 (lane K6): sector funds above their 50-day average (runs in books::rotation), naked puts below support and
//! credit spreads / iron condor beyond support and resistance. Reference authors/conv-1123/tywew/tywew_1053_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "tywew";
const ID: &str = "tywew_ema15_30";
pub const SECTOR: &str = "tywew_sector_sma50";
pub const NAKED: &str = "tywew_naked_put";
pub const SPREAD: &str = "tywew_credit_spread";

const SECTOR_NOTE: &str = "[3 card-specific unstated choices] The book (pp.126-127, 136-137) says to move money out of a weakening sector into a strengthening one, leaving on a broken trend line or ascending moving average; the nine Select Sector SPDRs are printed on p.127 and the 50-day average on pp.24/41. Choices: (1) a sector is rising while its close is above its 50-day simple average; (2) every rising sector is held, each bought with one ninth of the account (capped by free cash), the rest stays in cash, no rebalancing; (3) checked at every close, filled at that close. Not coded: the trend-line exit (drawn by eye). Price-only closes. UNVERIFIED: no result table.";
const NAKED_NOTE: &str = "[4 card-specific unstated choices] The book (pp.69-71, 188-189): sell an out-of-the-money put with a month or less left, strike below support, close if support breaks, otherwise let it expire. Choices: (1) support is measured as a lowest daily low (the book draws it by eye); (2) over the last 20 sessions including the entry day; (3) entry on the first session on which the monthly expiry is 21 to 28 calendar days away and the put trades (the book's trades had 24 and 21 days), one position at a time; (4) the implied-volatility percentile filter is not applied (no percentile is printed). Printed: the strike is the first listed one below support; support breaks on a close below that level. SPY / QQQ / IWM options stand in for the author's single stocks (declared). Engine conventions: fills at the 16:00 mid of a traded contract, settlement at intrinsic value on the last trading day, 0 cost; the % return is on the underlying's value, not on margin. UNVERIFIED: no result table.";
const SPREAD_NOTE: &str = "[4 card-specific unstated choices] The book (pp.73-77, 96-98, 107-109, 177-181): sell the first strike beyond support (puts) or resistance (calls), buy the next strike further out, five to six weeks at most; the iron condor is both spreads on a stock moving sideways in a channel for more than a month; a side whose short strike is passed is closed. Choices: (1) support / resistance are the lowest low / highest high (the book draws them by eye); (2) over the last 25 sessions including the entry day; (3) sideways (condor only): the close moved less than half the channel height over those 25 sessions; (4) entry on the first session on which the monthly expiry is 21 to 42 calendar days away and every leg trades for a positive credit, one position at a time. 'Passed' is read on closes. No market-direction filter (none is given as a rule). SPY / QQQ / IWM options stand in for the author's single stocks (declared). Engine conventions: fills at the 16:00 mid of a traded contract, settlement at intrinsic value on the last trading day, 0 cost; the % return is on the underlying's value, not on the amount at risk. UNVERIFIED: no result table.";

const NOTE: &str = "[3 card-specific unstated choices (R4 #339)] The book prints (p.114): 'One relatively simple strategy I have employed with QQQQ is to enter the ETF when the 15-day exponential moving average crosses above the 30-day exponential moving average. I remain in the position as long as the 15-day average stays above the 30. When the 15 crosses below the 30, I sell the stock I own and can then short the stock. If I am short the stock, I wait until the 15-day moving average crosses back above the 30-day, and then I buy to cover my short position'; 'You do not need to confine yourself to the 15- and 30-day averages' (not applied: the author's own number is used). Not applied: the author's advice to 'simply abandon the play' when the ETF stops trending (no rule). Choices: (1) the order is filled at the close of the bar that completes the cross; (2) the exponential averages are seeded at the first close with the standard 2/(n+1) smoothing and a cross is a strict change of sign of the 15-day minus the 30-day average (a tie is no cross, and the first state after the seeding is not one either: the first trade is the first real change of side); (3) the short side is taken (the book says the trader 'can then short'), so the position is always in the market and every cross closes one trade and opens the other. Instrument: the actual QQQ ETF (the book's QQQQ) as the declared ETF application. UNVERIFIED: the book prints a chart (Figure 8.1), no result table.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "QQQQ 15-day / 30-day exponential average crossover, stop and reverse", group: "Kraft · Trade Your Way to Wealth", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"enter the ETF when the 15-day exponential moving average crosses above the 30-day exponential moving average\"; \"When the 15 crosses below the 30, I sell the stock I own and can then short the stock\" (p.114)",
            "X|\"If I am short the stock, I wait until the 15-day moving average crosses back above the 30-day, and then I buy to cover my short position\" (p.114)"],
        notes: NOTE, claim: None },
    card(SECTOR, "Sector rotation: hold each Select Sector fund while it closes above its 50-day average", "Long", SECTOR_NOTE, &[
        "E|\"the ability to move money into a strengthening sector and out of a weakening sector can be quite advantageous\": buy a sector fund when it closes above its 50-day average (p.127, p.41)",
        "X|Leave when it closes back below the average and move the money to a rising sector (pp.136-137)"]),
    card(NAKED, "Sell a naked put below support, three to four weeks to expiry; close if support breaks", "Long", NAKED_NOTE, &[
        "E|\"I sell only naked puts that are out-of-the-money and below some level of support\", with \"a month or less remaining to expiration\" (p.189)",
        "X|Buy the put back if support breaks, otherwise keep the premium at expiry (p.71)"]),
    card(SPREAD, "Credit spread beyond support / resistance: put spread, call spread or iron condor", "Long/Short", SPREAD_NOTE, &[
        "E|\"a bearish call spread where the call I was selling is just above resistance\" and \"a bullish put spread where the put I was selling would be just below a support\" (p.107); the next strike further out is bought (p.76)",
        "F|Iron condor: a stock \"running sideways or consolidating in a relatively flat channel\" (p.107)",
        "X|Close the side whose short strike is passed; otherwise hold to expiry (p.109)"])]
}
fn card(id: &'static str, name: &'static str, dir: &'static str, notes: &'static str, rules: &'static [&'static str]) -> StrategyDef {
    StrategyDef { id, name, group: "Kraft · Trade Your Way to Wealth", session: 0, dir, status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None }
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        ID => Some(("tywew_ema15_30", "EMA 15/30 crossover", "moving average crossover")),
        SECTOR => Some(("tywew_sector_sma50", "Kraft sector rotation", "50-day average")),
        NAKED => Some(("tywew_naked_put", "Kraft naked puts", "below support")),
        SPREAD => Some(("tywew_credit_spread", "Kraft credit spreads", "support / resistance")),
        _ => None,
    }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        SECTOR => return Some(vec![p("len", "Simple average length (printed 50)", 50., 5., 250., 1.)]),
        NAKED => return Some(vec![p("window", "Sessions whose lowest low is the support", 20., 5., 100., 1.)]),
        SPREAD => return Some(vec![p("side", "0 put spread, 1 call spread, 2 iron condor", 0., 0., 2., 1.), p("window", "Sessions of the support / resistance channel", 25., 21., 100., 1.)]),
        ID => {}
        _ => return None,
    }
    Some(vec![p("fast", "Fast exponential average (printed 15)", 15., 2., 100., 1.), p("slow", "Slow exponential average (printed 30)", 30., 3., 300., 1.)])
}

fn ema(v: &[f64], n: usize) -> Vec<f64> {
    let a = 2. / (n as f64 + 1.);
    let mut o = Vec::with_capacity(v.len());
    for i in 0..v.len() { o.push(if i == 0 { v[0] } else { a * v[i] + (1. - a) * o[i - 1] }); }
    o
}

/// Sector card: at each close where the set of funds above their average changes, (bar, the funds to hold).
pub fn sector_plan(closes: &[Vec<f64>], len: usize, from: usize, to: usize) -> Vec<(usize, Vec<usize>)> {
    let above = |c: &[f64], k: usize| k + 1 >= len && c[k] > c[k + 1 - len..=k].iter().sum::<f64>() / len as f64;
    let (mut out, mut held) = (Vec::new(), Vec::new());
    for k in from..=to {
        let now: Vec<usize> = (0..closes.len()).filter(|&a| above(&closes[a], k)).collect();
        if now != held { held = now.clone(); out.push((k, now)); }
    }
    out
}

/// (lowest low, highest high) of the `n` sessions ending at bar i.
fn channel(x: &Ctx, i: usize, n: usize) -> (f64, f64) {
    x.r[i + 1 - n..=i].iter().fold((f64::MAX, f64::MIN), |(lo, hi), b| (lo.min(b.low), hi.max(b.high)))
}

pub fn option_positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> {
    use crate::options::{self as opt, Contract, Exit};
    if id != NAKED && id != SPREAD { return None; }
    let naked = id == NAKED;
    let Some(chain) = x.options else { return Some(Err(crate::books::oiss::NO_CHAIN.into())) };
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let n = g("window", if naked { 20. } else { 25. }).round().max(2.) as usize;
    let side = if naked { 0 } else { g("side", 0.).round() as i64 };
    let max_days = if naked { 28 } else { 42 };
    let day = |i: usize| opt::day_no(opt::ymd(&x.r[i].date));
    let mut w = opt::Window::new(chain, x, 8);
    let mut out = Vec::new();
    let mut resume = from;
    for i in from.max(n - 1)..to {
        if i < resume { continue; }
        let (lo, hi) = channel(x, i, n);
        if side == 2 && (x.c[i] - x.c[i + 1 - n]).abs() >= (hi - lo) / 2. { continue; }
        let today = w.at(i).to_vec();
        let Some(e) = opt::expiries(&today).into_iter().find(|&e| (21..=max_days).contains(&(opt::day_no(opt::ltd(x, e)) - day(i)))) else { continue };
        // (contract, +1 bought / -1 sold, fill, level whose break closes this side)
        let mut legs: Vec<(Contract, f64, f64, f64)> = Vec::new();
        let mut complete = true;
        for put in [true, false] {
            if (put && side == 1) || (!put && (naked || side == 0)) { continue; }
            let ks = opt::strikes(&today, e, put);
            // first strike beyond the level, then the next one further out
            let beyond: Vec<f64> = if put { ks.iter().rev().copied().filter(|&k| k < lo).collect() } else { ks.iter().copied().filter(|&k| k > hi).collect() };
            let want = if naked { 1 } else { 2 };
            if beyond.len() < want { complete = false; break; }
            let level = if naked { lo } else { beyond[0] };
            let mut credit = 0.;
            for (j, &k) in beyond[..want].iter().enumerate() {
                let c = Contract { expiry: e, put, strike: k };
                let q = if j == 0 { -1. } else { 1. };
                let Some(px) = w.quote(i, c).and_then(|v| v.fill_close()) else { complete = false; break };
                credit -= q * px;
                legs.push((c, q, px, level));
            }
            if credit <= 1e-9 { complete = false; }
        }
        if !complete || legs.is_empty() { continue; }
        let mut runs = Vec::new();
        for &(c, q, px, level) in &legs {
            let mut rule = |b: usize| ((c.put && x.c[b] < level) || (!c.put && x.c[b] > level))
                .then(|| (Exit::Close, format!("close {:.2} passed {level:.2}", x.c[b])));
            runs.push(opt::follow(&mut w, x, c, q, i, px, to, &mut rule));
        }
        let j = runs.iter().map(|r| r.0).max().unwrap_or(i);
        let pnl: Vec<f64> = (i..=j).map(|b| runs.iter().map(|r| r.1[(b - i).min(r.1.len() - 1)]).sum()).collect();
        let open = runs.iter().any(|r| r.3);
        let paid: Vec<(f64, f64, &[f64])> = legs.iter().zip(&runs).map(|(l, r)| (l.2, l.1, r.1.as_slice())).collect();
        let text: Vec<String> = legs.iter().zip(&runs).map(|(l, r)| format!("{} {} {} at {:.2}: {} ({})",
            if l.1 < 0. { "sold" } else { "bought" }, if l.0.put { "put" } else { "call" }, l.0.strike, l.2, r.2, r.4.text())).collect();
        let traded = opt::traded(&paid);
        out.push(opt::Pos { dir: if side == 1 { -1. } else { 1. }, s0: x.c[i], entry_i: i, exit_i: j, pnl, open, traded,
            reason: format!("expiry {e}, support {lo:.2}, resistance {hi:.2} · {}", text.join(" · ")) });
        if open { break; }
        resume = j + 1;
    }
    Some(Ok(out))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id == NAKED || id == SPREAD { return option_positions(id, x, from, to, p).map(|r| crate::options::account(r.unwrap_or_default(), from, to, 0.0).trades); }
    if id != ID { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (f, s) = (g("fast", 15.).round().max(1.) as usize, g("slow", 30.).round().max(2.) as usize);
    if f >= s { return Some(Vec::new()); }
    let c = &x.c;
    let (ef, es) = (ema(c, f), ema(c, s));
    let mut out = Vec::new();
    let mut cur: Option<(f64, usize, f64)> = None;
    // R4 #951 (2), #930: the first state of the two averages (both seeded with the first close) is not a cross.
    let first = (0..=to).find(|&i| ef[i] != es[i]).unwrap_or(to);
    for t in from.max(first + 1)..=to {
        let (a, b) = (ef[t] - es[t], ef[t - 1] - es[t - 1]);
        let dir = if a > 0. && b <= 0. { 1. } else if a < 0. && b >= 0. { -1. } else { continue };
        if let Some((d, e, ep)) = cur { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: t, exit_px: c[t], reason: "EMA cross".into(), entry_kind: "close", signal_i: t, open: false, exits: vec![] }); }
        cur = Some((dir, t, c[t]));
    }
    if let Some((d, e, ep)) = cur { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: e, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ema_constant_series() { assert!((ema(&[2., 2., 2.], 5)[2] - 2.).abs() < 1e-12); }
    #[test]
    fn first_state_is_no_cross() {
        let mut r = super::super::sctraub::tests::bars(600);
        for (i, b) in r.iter_mut().enumerate() { b.close = 100. + i as f64; }
        let x = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
    }
    #[test]
    fn sector_plan_changes_only_with_the_set() {
        let up = vec![1., 2., 3., 4., 5.];
        let turn = vec![1., 2., 3., 1., 0.5];
        assert_eq!(sector_plan(&[up, turn], 3, 0, 4), vec![(2, vec![0, 1]), (3, vec![0])]);
    }
    #[test]
    fn tywew_alternates() {
        let r = super::super::sctraub::tests::bars(600);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        for w in t.windows(2) { assert!(w[1].dir == -w[0].dir && w[1].legs[0].i == w[0].exit_i); }
    }
}
