//! Mario Singh, '17 Proven Currency Trading Strategies' (Wiley 2013; research share Futures and Forex Collection/17 Proven Currency Trading Strategies (2013)),
//! ch.10 Strategy 17 'Good Morning Asia', PDF pp.250-255 (printed pp.228-233): USD/JPY D1, enter at the next open after a bull (bear) candle, stop at that candle's low (high)
//! but at least 30 pips from entry, target half the stop distance. Book id `msgma`. Lane K4 (catalogue-1214, D080558).
//! Strategies 1-11, 15, 16 are intraday and 12-14 need swap rates / an oil chart / a news calendar: not coded.
//! Run on the Norgate Japanese yen future (quoted US$ per 100 yen). The rule is evaluated in USD/JPY terms (yen per dollar = 100 / quote) on the
//! UNADJUSTED bars; levels are shifted back to the back-adjusted series by the entry bar's roll offset (futures.rs #293 (2)). Long USD/JPY = short 6J.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "msgma";
const ID: &str = "msgma_good_morning_asia";

const NOTE: &str = "[4 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The book prints (PDF p.252-254): 'Ensure that the previous day's candle is a bull candle (the closing price is higher than the opening price)'; 'Enter at the opening of the next candle'; 'Set the stop loss at the low of the previous day's candle ... If the number of pips is less than 30, shift the stop loss lower to make sure it is at least 30 pips from the entry price. The profit target is half that number of pips'; the short side mirrors it with a bear candle and the high. Unstated: (1) the trade stays open until the stop or the target is hit, with no time exit; (2) a day that reaches both the stop and the target is taken as the stop (daily bars carry no order); (3) a gap through the stop or the target fills at the open; (4) a signal that appears while a trade is open is skipped. Adaptation: no spot USD/JPY series is held, so the rule runs on the Norgate Japanese yen future (US$ per 100 yen), converted to USD/JPY = 100 / quote on the unadjusted bars (1 pip = 0.01 yen); the book's 5 pm New York daily candle is the future's daily bar. A long USD/JPY is a short yen future. A doji (close = open) gives no trade (a silent fifth reading). A trade that spans a roll is valued at the entry bar's roll offset (back-adjusted levels shifted by that one offset). Futures roll costs and the swap are not modelled. Norgate continuous futures, ends 2020-09-11; roll method not stated by the vendor.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Good Morning Asia (USD/JPY, previous candle direction, 30-pip minimum stop, half-stop target)", group: "Mario Singh · 17 Proven Currency Trading Strategies", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"Ensure that the previous day's candle is a bull candle (i.e., the closing price of the candle is higher than the opening price)\"; \"Enter at the opening of the next candle\" (PDF p.252); short: a bear candle (PDF p.253)",
            "X|\"Set the stop loss at the low of the previous day's candle ... If the number of pips is less than 30, shift the stop loss lower to make sure it is at least 30 pips from the entry price\" (PDF p.252); short: the high, shifted higher (PDF p.253)",
            "X|\"The profit target is half that number of pips\" (PDF p.253)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("msgma_good_morning_asia", "Good Morning Asia", "previous candle direction")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("min_pips", "Minimum stop distance in pips (printed 30)", 30., 1., 500., 1.), p("target_frac", "Target as a fraction of the stop distance (printed 0.5)", 0.5, 0.1, 5., 0.1)])
}

/// USD/JPY (yen per dollar) from the yen-future quote (US$ per 100 yen).
fn usdjpy(q: f64) -> f64 { 100. / q }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    let (Some(ro), Some(rh), Some(rl), Some(rc)) = (x.series("RAW.Open"), x.series("RAW.High"), x.series("RAW.Low"), x.series("RAW.Close")) else { return Some(Vec::new()) }; // not a futures context: no unadjusted bars, no trades (the card is admitted only on &6J, futures.rs)
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (min_pips, frac) = (g("min_pips", 30.), g("target_frac", 0.5));
    let pip = 0.01;
    let mut out = Vec::new();
    let mut t = from.max(1);
    while t <= to {
        let (po, pc) = (usdjpy(ro[t - 1]), usdjpy(rc[t - 1]));
        let (phi, plo) = (usdjpy(rl[t - 1]), usdjpy(rh[t - 1]));
        let dir = if pc > po { 1. } else if pc < po { -1. } else { 0. };
        if dir == 0. || ![ro[t], rh[t], rl[t], rc[t], ro[t - 1], rh[t - 1], rl[t - 1], rc[t - 1]].iter().all(|v| v.is_finite() && *v > 0.) { t += 1; continue; }
        let e = usdjpy(ro[t]);
        let dist = if dir > 0. { (e - plo).max(min_pips * pip) } else { (phi - e).max(min_pips * pip) };
        let (stop, target) = (e - dir * dist, e + dir * dist * frac);
        let off = ro[t] - x.o[t]; // unadjusted - back-adjusted at the entry bar (same for open/close of that bar)
        let adj = |u: f64| 100. / u - off; // USD/JPY level -> back-adjusted yen-future price
        let mut exit: Option<(usize, f64, &str)> = None;
        for k in t..=to {
            let (o, hi, lo) = (usdjpy(ro[k]), usdjpy(rl[k]), usdjpy(rh[k])); // USD/JPY open, high, low
            if !(o.is_finite() && hi.is_finite() && lo.is_finite()) { continue; }
            let (hit_stop, hit_tgt) = if dir > 0. { (lo <= stop, hi >= target) } else { (hi >= stop, lo <= target) };
            if hit_stop && !(k > t && dir * (o - target) >= 0.) { let px = if k > t && ((dir > 0. && o <= stop) || (dir < 0. && o >= stop)) { o } else { stop }; exit = Some((k, px, "stop")); break; }
            if hit_tgt { let px = if k > t && ((dir > 0. && o >= target) || (dir < 0. && o <= target)) { o } else { target }; exit = Some((k, px, "target")); break; }
        }
        let (k, px, reason, open) = match exit { Some((k, px, r)) => (k, adj(px), r, false), None => (to, x.c[to], "open", true) };
        out.push(Trade { dir: -dir, legs: vec![Leg { i: t, px: adj(e), w: 1. }], exit_i: k, exit_px: px, reason: reason.into(), entry_kind: "open", signal_i: t - 1, open, exits: vec![] });
        if open { break; }
        t = k + 1;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    fn bars(v: &[(f64, f64, f64, f64)]) -> Vec<crate::Row> {
        v.iter().enumerate().map(|(i, b)| crate::Row { ticker: "Japanese Yen (Norgate &6J)".into(), date: format!("2020-01-{:02}", i + 1), open: b.0, high: b.1, low: b.2, close: b.3, volume: Some(0.) }).collect()
    }
    fn ctx_run(v: &[(f64, f64, f64, f64)]) -> Vec<Trade> {
        let r = bars(v);
        let mut x = Ctx::new(&r, &r, &[]);
        for (k, f) in [("Open", 0usize), ("High", 1), ("Low", 2), ("Close", 3)] { x.extra.insert(format!("RAW.{k}"), v.iter().map(|b| [b.0, b.1, b.2, b.3][f]).collect()); }
        run(ID, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap()
    }
    fn q(u: f64) -> f64 { 100. / u }
    /// A bar given in USD/JPY terms (open, high, low, close) as the yen-future quote (US$ per 100 yen; high and low swap).
    fn b(o: f64, h: f64, l: f64, c: f64) -> (f64, f64, f64, f64) { (q(o), q(l), q(h), q(c)) }
    #[test]
    fn bull_candle_buys_dollar_and_hits_half_stop_target() {
        // bar0 bull (100 -> 101, low 99.5); bar1 opens 101: stop 99.5 (1.5 yen), target 101.75; bar2 high 101.9 hits the target
        let t = ctx_run(&[b(100., 101.2, 99.5, 101.), b(101., 101.3, 100.9, 100.95), b(100.95, 101.9, 100.8, 101.5)]);
        assert_eq!(t.len(), 1);
        assert_eq!(t[0].dir, -1.); // short yen future = long USD/JPY
        assert_eq!(t[0].reason, "target");
        assert!((t[0].exit_px - q(101.75)).abs() < 1e-9);
    }
    #[test]
    fn stop_wins_when_both_levels_trade_in_a_day() {
        let t = ctx_run(&[b(100., 101.2, 99.5, 101.), b(101., 101.3, 100.9, 100.95), b(100.95, 102.5, 98., 101.5)]);
        assert_eq!(t[0].reason, "stop");
        assert!((t[0].exit_px - q(99.5)).abs() < 1e-9);
    }
    #[test]
    fn minimum_thirty_pips_widens_a_tight_stop() {
        // prior low only 0.1 yen below the entry -> the stop moves to entry - 0.30
        let t = ctx_run(&[b(100., 101.2, 100.9, 101.), b(101., 101.1, 100.9, 100.95), b(100.95, 101.1, 100.6, 100.7)]);
        assert_eq!(t[0].reason, "stop");
        assert!((t[0].exit_px - q(100.7)).abs() < 1e-9);
    }
    #[test]
    fn bear_candle_sells_dollar_and_gap_fills_at_open() {
        // bar0 bear (101 -> 100, high 101.4): entry 100 at bar1 open, stop 101.4 (1.4), target 99.3; bar2 gaps open 99.0 below the target -> fill 99.0
        let t = ctx_run(&[b(101., 101.4, 99.9, 100.), b(100., 100.2, 99.8, 99.9), b(99., 99.2, 98.5, 98.8)]);
        assert_eq!(t[0].dir, 1.);
        assert_eq!(t[0].reason, "target");
        assert!((t[0].exit_px - q(99.)).abs() < 1e-9);
    }
    /// Dumps the card's trades on the real Norgate &6J files (MSGMA_DUMP=<out.tsv>, MSGMA_DIR=<norgate dir>) for the independent reference authors/catalog-1214/k4/msgma_ref.py.
    #[test]
    fn dump_real_6j() {
        let (Ok(out), Ok(dir)) = (std::env::var("MSGMA_DUMP"), std::env::var("MSGMA_DIR")) else { return };
        let rd = |f: &str| -> std::collections::BTreeMap<String, [f64; 4]> {
            std::fs::read_to_string(format!("{dir}/{f}")).unwrap().lines().skip(1).filter_map(|l| {
                let c: Vec<&str> = l.split(',').map(|s| s.trim_matches('"')).collect();
                Some((c[0].to_string(), [c[3].parse().ok()?, c[4].parse().ok()?, c[5].parse().ok()?, c[6].parse().ok()?]))
            }).collect()
        };
        let (raw, adj) = (rd("&6J.csv"), rd("&6J_CCB.csv"));
        let dates: Vec<String> = adj.keys().filter(|d| raw.contains_key(*d)).cloned().collect();
        let r: Vec<crate::Row> = dates.iter().map(|d| { let a = adj[d]; crate::Row { ticker: "Japanese Yen (Norgate &6J)".into(), date: d.clone(), open: a[0], high: a[1], low: a[2], close: a[3], volume: Some(0.) } }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        for (k, f) in [("Open", 0usize), ("High", 1), ("Low", 2), ("Close", 3)] { x.extra.insert(format!("RAW.{k}"), dates.iter().map(|d| raw[d][f]).collect()); }
        let t = run(ID, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap();
        let mut s = String::new();
        for tr in &t { s += &format!("{}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", tr.dir, dates[tr.legs[0].i], dates[tr.exit_i], tr.reason, tr.legs[0].px, tr.exit_px, tr.open); }
        std::fs::write(out, s).unwrap();
    }
}
