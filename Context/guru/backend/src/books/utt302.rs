//! Jesse Thompson (ed.), Trend Dynamics "Unorthodox Trading Tactics 302", Part II Line Extension Failure ("Swing Trading Using P/L Filters", Mar/Apr 1999):
//! (1) the Donchian breakout method of Table 13 (4 weeks in, 2 weeks out, 2N volatility stop; printed pp.33-34) and (2) Tushar Chande's pullback after a 20-day high
//! (new 5-day low within 7 days of the 20-day high, buy the next open, $1,500 stop, exit on the close of the nth day; printed pp.37-38). Book id `utt302`.
//! Catalogue D050961, audit report authors/catalog-1214/audit-reads/reports/D050961.md. Lane K1 (18 Dec 2026). Independent check authors/catalog-1214/K1w/utt302_ref.py.
//! Daily futures rules on the Norgate continuous contracts (futures.rs); the $ stop needs the contract multiplier (futures::usd_points).
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "utt302";
const DON: &str = "utt302_donchian_4w2w";
const CHP: &str = "utt302_chande_pb";
pub fn reviewed(id: &str) -> bool { id == DON || id == CHP }

pub const NOTE: &str = "Unorthodox Trading Tactics 302 (Trend Dynamics, 1999), printed pp.33-34 (Table 13) and 37-38 (Tables 16-17): run on the Norgate continuous futures (R4 #340 adaptation). Declared readings are listed on each card.";
const NOTE_DON: &str = "[HELD: 6 counted unstated readings, more than four (R4 #339, #484); code and reference kept, no result published (R4 #486c). Near-twin: the Turtle System 1 card lwcmc_turtle_20_10 (20-day breakout in, 10-day exit), which has no 2N stop.] The six readings, one per item: (1) N = the average daily range (high minus low) of the 10 days before the entry (the book says the last 10 or 15 days; 15 is a parameter); (2) 4 weeks = 20 and 2 weeks = 10 trading days; (3) a breakout is a high above (low below) the previous 20-day extreme and the exit a low below (high above) the previous 10-day extreme, each filled at that level or at the open if it gaps beyond; (4) when both the long and the short 20-day breakout fall on the same day no trade is taken; (5) the 2N stop (entry minus or plus twice N) is also tested on the entry day, whose order of entry and stop inside the bar daily data cannot show; (6) one position at a time, and a new breakout is taken only on a later day than the exit. The pages print only part of (1) and (2) (4 weeks, 2 weeks, the last 10 or 15 days, p.33); none of (3)-(6) is printed. The book P/L filter is not applied (the book says so).";
const NOTE_CHP: &str = "[4 counted unstated readings, one per item] (1) 'a new 5D low within 7 days of the past 20D high' = today's low is below the lowest low of the previous 5 bars while the highest high of the previous 20 bars is less than 7 bars old (age 0 to 6, the latest occurrence on ties); (2) the buy is at the next day's open, only when flat; (3) the $1,500 stop is converted to quote points with the contract multiplier in force (futures::usd_points), applies from the entry day (the open comes first) and fills at the stop or at the open on a gap; (4) the exit is the close of the nth bar after entry, n = 5 (the book tables 5 to 20 in steps of five; n is a parameter, not an optimisation). The book's $100 slippage and commission per trade (Table 17) is not charged here, and the stock-index or bond runs of Table 17 are run on the same contracts.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![
        StrategyDef { id: DON, name: "Donchian breakout: 4-week breakout in, 2-week breakout out, 2N volatility stop (Table 13)", group: "Unorthodox Trading Tactics 302 · Donchian and Chande",
            session: 0, dir: "Long/Short", status: Status::NotTestable("Withheld (R4 #484, REV-1218b): six counted unstated readings, more than four: (1) N = 10-day average range (10 or 15 printed); (2) 4 weeks = 20 and 2 weeks = 10 trading days; (3) fills at the channel level or the gap open; (4) no trade when both channels break on one day; (5) the 2N stop is tested on the entry day; (6) no re-entry on the exit day. Code and reference (authors/catalog-1214/K1w/utt302_ref.py, 0 mismatches) are kept. Near-twin: lwcmc_turtle_20_10 (Turtle System 1)."), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
                "E|\"entering on 4-week breakouts\" (p.33): long above the 20-day high, short below the 20-day low",
                "X|\"exiting on 2-week breakouts\" (p.33): out on the opposite 10-day extreme",
                "X|\"employing a 2N volatility stop. (This is a stop set at twice the average daily range from the entry point; the average is that of the last 10 or 15 days.)\" (p.33)"],
            notes: NOTE_DON, claim: None },
        StrategyDef { id: CHP, name: "Chande pullback: buy the next open after a new 5-day low within 7 days of the 20-day high, $1,500 stop, exit on the close of day n", group: "Unorthodox Trading Tactics 302 · Donchian and Chande",
            session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
                "E|\"If price made a new 5D low within 7 days of the past 20D high ... then he would buy on the opening of the day after that 5D low was triggered\" (p.37)",
                "X|\"He used a $1500 stop ... exiting on the close of the nth day after entry\" (p.37; n from 5 to 20)"],
            notes: NOTE_CHP, claim: None },
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id { DON => Some((DON, "Donchian 4-week in, 2-week out", "20-day breakout, 10-day exit, 2N stop")), CHP => Some((CHP, "Chande pullback", "5-day low within 7 days of the 20-day high, $1,500 stop")), _ => None }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        DON => Some(vec![p("nlen", "Days averaged for N (printed 10 or 15)", 10., 5., 20., 5.)]),
        CHP => Some(vec![p("hold", "Exit on the close of the nth bar after entry (printed 5 to 20)", 5., 5., 20., 5.), p("stop", "Initial stop in dollars per contract (printed 1500)", 1500., 500., 3000., 500.)]),
        _ => None,
    }
}

/// The $-stop and time exit of one Chande trade: (bar, price, why), None when the data end first. A gap open at or under the stop fills at the open.
fn chande_exit(o: &[f64], l: &[f64], c: &[f64], e: usize, last_bar: usize, last: usize, stop: f64) -> Option<(usize, f64, &'static str)> {
    for k in e..=last_bar {
        if k == e && o[k] <= stop { return Some((k, o[k], "stop at the open")); }
        if l[k] <= stop { return Some((k, stop.min(o[k]), "$ stop")); }
        if k == last { return Some((k, c[k], "time exit")); }
    }
    None
}

fn trade(d: f64, e: usize, px: f64, xi: usize, xp: f64, why: &str, open: bool) -> Trade {
    Trade { dir: d, legs: vec![Leg { i: e, px, w: 1. }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: "stop", signal_i: e, open, exits: vec![] }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out = Vec::new();
    if id == DON {
        let nl = g("nlen", 10.).round().max(1.) as usize;
        let mut pos: Option<(f64, usize, f64, f64)> = None; // dir, entry bar, entry price, stop
        for t in from.max(20.max(nl))..=to {
            let hh = |n: usize| h[t - n..t].iter().cloned().fold(f64::MIN, f64::max);
            let ll = |n: usize| l[t - n..t].iter().cloned().fold(f64::MAX, f64::min);
            if let Some((d, e, px, stop)) = pos {
                // exit level: the tighter of the stop and the 10-day opposite extreme
                let (lvl, why) = if d > 0. { let ch = ll(10); if stop >= ch { (stop, "2N stop") } else { (ch, "2-week low") } } else { let ch = hh(10); if stop <= ch { (stop, "2N stop") } else { (ch, "2-week high") } };
                let hit = if d > 0. { l[t] <= lvl } else { h[t] >= lvl };
                if hit { let xp = if d > 0. { o[t].min(lvl) } else { o[t].max(lvl) }; out.push(trade(d, e, px, t, xp, why, false)); pos = None; }
                continue; // no re-entry on the exit day
            }
            {
                let (up, dn) = (h[t] > hh(20), l[t] < ll(20));
                if up == dn { continue; }
                let d = if up { 1. } else { -1. };
                let lvl = if up { hh(20) } else { ll(20) };
                let px = if up { o[t].max(lvl) } else { o[t].min(lvl) };
                let n = (t - nl..t).map(|i| h[i] - l[i]).sum::<f64>() / nl as f64;
                let stop = px - d * 2. * n;
                let stopped = if up { l[t] <= stop } else { h[t] >= stop };
                if stopped { out.push(trade(d, t, px, t, stop, "2N stop", false)); } else { pos = Some((d, t, px, stop)); }
            }
        }
        if let Some((d, e, px, _)) = pos { out.push(trade(d, e, px, to, c[to], "open", true)); }
    } else {
        let (n, usd) = (g("hold", 5.).round().max(1.) as usize, g("stop", 1500.));
        let mut busy = 0usize;
        for t in from.max(20)..to {
            if t < busy { continue; }
            // signal bar t, buy at the open of t + 1
            let hi = (t - 20..t).map(|i| h[i]).enumerate().fold((f64::MIN, 0usize), |a, (k, v)| if v >= a.0 { (v, k) } else { a });
            let age = 19 - hi.1; // bars since the latest highest high of the previous 20 bars (0 = yesterday)
            if !(age < 7 && l[t] < l[t - 5..t].iter().cloned().fold(f64::MAX, f64::min)) { continue; }
            let e = t + 1;
            let Some(pts) = crate::futures::usd_points(x, e, usd) else { continue };
            let (px, stop) = (o[e], o[e] - pts);
            let last = e + n;
            let done = chande_exit(o, l, c, e, last.min(to), last, stop);
            match done {
                Some((k, xp, why)) => { out.push(trade(1., e, px, k, xp, why, false)); busy = k + 1; }
                None => { out.push(trade(1., e, px, to, c[to], "open", true)); busy = to + 1; }
            }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn utt302_runs_and_chande_needs_a_futures_dollar_value() {
        let r = super::super::sctraub::tests::bars(600);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(DON, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty());
        for z in t.iter().filter(|z| !z.open) { assert!(z.exit_i >= z.legs[0].i); }
        assert!(run(CHP, &x, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
        assert!(run("utt302_x", &x, 0, 5, &Params::new()).is_none());
    }
    #[test]
    fn chande_exit_gap_stop_intraday_stop_and_time_exit() {
        let (o, l, c) = ([10., 10., 10., 10., 10.], [9.5, 9.5, 9.5, 9.5, 9.5], [10., 10., 10., 10., 11.]);
        assert_eq!(chande_exit(&o, &l, &c, 0, 4, 4, 9.0), Some((4, 11., "time exit"))); // never touched: the close of the nth bar
        assert_eq!(chande_exit(&o, &[9.5, 9.5, 8.5, 9.5, 9.5], &c, 0, 4, 4, 9.0), Some((2, 9., "$ stop"))); // intraday touch fills at the stop
        assert_eq!(chande_exit(&[10., 10., 8., 10., 10.], &[9.5, 9.5, 7.5, 9.5, 9.5], &c, 0, 4, 4, 9.0), Some((2, 8., "$ stop"))); // gap through the stop fills at the open
        assert_eq!(chande_exit(&[8.5, 10., 10., 10., 10.], &l, &c, 0, 4, 4, 9.0), Some((0, 8.5, "stop at the open"))); // opens under the stop
        assert_eq!(chande_exit(&o, &l, &c, 0, 3, 4, 9.0), None); // data end before the exit bar: left open
    }
}
