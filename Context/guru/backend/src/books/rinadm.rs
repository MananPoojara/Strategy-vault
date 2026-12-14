//! RINA Systems (David Stendahl), 'Portfolio Analysis and Money Management Workshop Companion Guide' (research share
//! USB HDD 1/TradeStation/_Rina (rinafinancial.com)/_Manuals & Articles/Rina Systems Misc Articles/VideoGuide.doc),
//! Chapter 1 Exhibits 5-6 (the Deutsche Mark moving-average crossover system, long and short sides coded separately),
//! Chapter 2 (the chosen inputs) and Chapter 3 Table 1 (the Maximum Adverse Excursion stop of $1,500 per contract).
//! Book id `rinadm`. Lane K6 (catalogue 14 Dec 2026, D070225). Independent reference authors/catalog-1214/K6/rinadm_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "rinadm";
const LONG: &str = "rinadm_long";
const SHORT: &str = "rinadm_short";

const NOTE_COMMON: &str = "The guide prints the TradeStation code (Exhibit 5): 'IF CurrentBar > 1 and Average(Close,Length1) crosses over Average(Close,Length2) Then Buy on Close; IF ... Average(Close,Length3) crosses below Average(Close,Length4) Then Exitlong on Close' and the mirror (Exhibit 6, Sell on Close / ExitShort on Close), with the inputs chosen in Chapter 2 (long 8, 20, 5, 23; short 5, 20, 12, 15) and the Maximum Adverse Excursion protective stop of $1,500 per contract (Chapter 3 Table 1: 'when a trade experiences a drawdown of at least $1500 it typically continues to lose ... For our Deutsche Mark System that stop level is approximately $1500'). [4 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] (1) A cross is judged on the daily close and filled at that close ('on Close'); 'crosses over' means the fast average was at or below the slow one on the previous close and is above it on this one (the mirror for 'crosses below'). (2) The $1,500 stop is measured from the entry price against the daily high or low (adverse excursion is an intraday figure); it is filled at the stop price, or at the open when the bar opens beyond it, and the signal exit on the same bar is then not used. (3) After a stop-out the side waits for its next entry cross (no re-entry on the same signal), and an entry cross while the side is already in a trade is ignored. (4) The long and short sides are two separate systems (the guide builds them separately and combines them into a portfolio afterwards), so each card trades one side only; the printed combined results (59 trades, net $35,375) need both sides together and are not matched. Adaptation: the Deutsche Mark is not held (Norgate has no DM series), so it runs on the euro, yen, pound and Swiss franc futures (back-adjusted continuous contracts); the $1,500 is converted to price points with the contract size in force on the entry date (the DM contract is 125,000 marks, 0.0120 per mark). UNVERIFIED: the guide prints a combined ten-year result (59 trades, net profit $35,375, gross profit $65,625, gross loss about $30,250, 45.76 percent profitable) on an unnamed Deutsche Mark window, so nothing is compared.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![
        StrategyDef { id: LONG, name: "Deutsche Mark moving-average crossover, long side (8/20 in, 5/23 out, $1,500 MAE stop)", group: "RINA Systems · Money Management Workshop", session: 0,
            dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
            rules: &[
                "E|\"IF CurrentBar > 1 and Average(Close,Length1) crosses over Average(Close,Length2) Then Buy on Close\"; long inputs Length1 8, Length2 20 (Exhibit 5, Chapter 2)",
                "X|\"IF CurrentBar > 1 and Average(Close,Length3) crosses below Average(Close,Length4) Then Exitlong on Close\"; Length3 5, Length4 23",
                "X|MAE protective stop placed at $1,500 per contract (Chapter 3, Table 1)"],
            notes: NOTE_COMMON, claim: None },
        StrategyDef { id: SHORT, name: "Deutsche Mark moving-average crossover, short side (5/20 in, 12/15 out, $1,500 MAE stop)", group: "RINA Systems · Money Management Workshop", session: 0,
            dir: "Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
            rules: &[
                "E|\"IF CurrentBar > 1 and Average(Close,Length1) crosses below Average(Close,Length2) Then Sell on Close\"; short inputs Length1 5, Length2 20 (Exhibit 6, Chapter 2)",
                "X|\"IF CurrentBar > 1 and Average(Close,Length3) crosses over Average(Close,Length4) Then ExitShort on Close\"; Length3 12, Length4 15",
                "X|MAE protective stop placed at $1,500 per contract (Chapter 3, Table 1)"],
            notes: NOTE_COMMON, claim: None },
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == LONG || id == SHORT).then_some(("rinadm_ma_cross", "Moving-average crossover with an MAE stop", "moving average crossover"))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let (a, b, c, d) = match id { LONG => (8., 20., 5., 23.), SHORT => (5., 20., 12., 15.), _ => return None };
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("len1", "Entry fast average (printed)", a, 2., 60., 1.), p("len2", "Entry slow average (printed)", b, 3., 100., 1.),
        p("len3", "Exit first average (printed)", c, 2., 60., 1.), p("len4", "Exit second average (printed)", d, 3., 100., 1.),
        p("stop_usd", "MAE stop, US$ per contract (printed 1,500; 0 = none)", 1500., 0., 5000., 100.),
        p("pt_usd", "US$ per 1.00 of price when the series is not a futures contract (Deutsche Mark 125,000)", 125000., 1000., 1_000_000., 1000.)])
}

fn sma(c: &[f64], n: usize, i: usize) -> f64 { c[i + 1 - n..=i].iter().sum::<f64>() / n as f64 }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let long = match id { LONG => true, SHORT => false, _ => return None };
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (d1, d2, d3, d4) = if long { (8., 20., 5., 23.) } else { (5., 20., 12., 15.) };
    let n = |k: &str, d: f64| g(k, d).round().max(1.) as usize;
    let (l1, l2, l3, l4) = (n("len1", d1), n("len2", d2), n("len3", d3), n("len4", d4));
    let stop_usd = g("stop_usd", 1500.);
    let dir = if long { 1. } else { -1. };
    let (o, h, lo, c) = (&x.o, &x.h, &x.l, &x.c);
    let warm = l1.max(l2).max(l3).max(l4); // an average needs its full length; 'CurrentBar > 1' is then always met
    let crosses = |a: usize, b: usize, t: usize, up: bool| -> bool {
        let (now, prev) = (sma(c, a, t) - sma(c, b, t), sma(c, a, t - 1) - sma(c, b, t - 1));
        if up { prev <= 1e-12 && now > 1e-12 } else { prev >= -1e-12 && now < -1e-12 }
    };
    let mut out = Vec::new();
    let mut cur: Option<(usize, f64, f64)> = None; // entry bar, entry price, stop price (NaN = none)
    let push = |out: &mut Vec<Trade>, e: usize, ep: f64, t: usize, px: f64, why: &str| out.push(Trade { dir, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: t, exit_px: px, reason: why.into(), entry_kind: "close", signal_i: t, open: false, exits: vec![] });
    for t in from.max(warm)..=to {
        if let Some((e, ep, sp)) = cur {
            // the stop first: it is touched during the bar, the signal exit is read at the close
            let hit = sp.is_finite() && if long { lo[t] <= sp + 1e-12 } else { h[t] >= sp - 1e-12 };
            if hit {
                let px = if long { o[t].min(sp) } else { o[t].max(sp) };
                push(&mut out, e, ep, t, px, "MAE stop");
                cur = None;
                continue; // a stopped-out bar does not re-enter on the same bar
            }
            if crosses(l3, l4, t, !long) { push(&mut out, e, ep, t, c[t], "MA cross exit"); cur = None; }
            else { continue; }
        }
        if crosses(l1, l2, t, long) {
            let sp = if stop_usd > 0. {
                let pts = if crate::futures::ctx_market(x).is_some() { crate::futures::usd_points(x, t, stop_usd)? } else { stop_usd / g("pt_usd", 125000.) };
                c[t] - dir * pts
            } else { f64::NAN };
            cur = Some((t, c[t], sp));
        }
    }
    if let Some((e, ep, _)) = cur { out.push(Trade { dir, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: e, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rinadm_sides_do_not_overlap() {
        let r = super::super::sctraub::tests::bars(900);
        let x = Ctx::new(&r, &r, &[]);
        for id in [LONG, SHORT] {
            let t = run(id, &x, 0, r.len() - 1, &Params::new()).unwrap();
            assert!(!t.is_empty());
            for w in t.windows(2) { assert!(w[1].legs[0].i >= w[0].exit_i); }
            for q in &t { assert!(q.exit_i >= q.legs[0].i); }
        }
    }
    #[test]
    fn rinadm_stop_caps_the_loss() {
        let r = super::super::sctraub::tests::bars(900);
        let x = Ctx::new(&r, &r, &[]);
        let pts = 1500. / 125000.;
        for id in [LONG, SHORT] {
            for q in run(id, &x, 0, r.len() - 1, &Params::new()).unwrap() {
                if q.reason == "MAE stop" { assert!(((q.exit_px - q.legs[0].px) * q.dir + pts).abs() < 1e-9 || (q.exit_px - q.legs[0].px) * q.dir < -pts); }
            }
        }
    }
}
