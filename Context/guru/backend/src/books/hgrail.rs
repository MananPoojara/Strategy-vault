//! James Windsor ('Soultrader'), 'The Holy Grail Trading System' (2013; research share copy 'The Holy Grail Trading System.pdf', 113 pages;
//! the epub 'The Holy Grail Forex Trading System' is the same text). Book id `hgrail`. Appendix 1 'The Grail System' (printed p.92-93). Lane K4 (catalogue-1214, D080580, D080578).
//! The book's rule is a GBP/USD day trade: at 8 am UK time place a buy stop 40 pips above and a sell stop 40 pips below the price, stop loss 80, take profit 240,
//! trailing stop 60, delete the other order when one fills, close everything at 6 pm. The later changes (stop to -77 at +1 pip, shorter close times, take profit 280, stop 75) are the
//! author's experiments, listed in the same appendix and not part of 'That is Grail'; the card carries the base rule.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "hgrail";
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "The rule is a GBP/USD intraday bracket from the 8 am UK price. No forex or intraday series is held: it runs on daily bars of actual indices and ETFs (US and NSE) as a declared adaptation (R4 #340): the daily open stands for the 8 am price and one pip is a settable percentage of price (default the 1-pip-to-price ratio of GBP/USD in the book's 2005-06 test).",
    basis: "James Windsor, The Holy Grail Trading System, Appendix 1 (printed p.92-93); independent check authors/catalog-1214/k4/hgrail_ref.py.",
};

pub const NOTE: &str = "[3 card-specific unstated choices (R4 #339)] The book prints (Appendix 1): 'At exactly 8am UK Time take the price of GBP USD. Place a Buy stop at price +40 pips, stop loss 80 pips, take profit 240 pips, trailing stop 60 pips. Place a sell stop at price -40 pips ... If trade entry level is hit, delete second trade order. Close all trades at 6pm UK time.' (1) A daily bar has no 8 am price: the bar's open is the reference, and the day close is the 6 pm close (declared adaptation, R4 #340). (2) One pip is pip_pct of the reference price (default 0.0057%, GBP/USD: 0.0001 / 1.75, the rate in the book's 2005-06 test); a forex pip has no meaning on an index. (3) The order of the day's prices inside a daily bar is not known: the card follows the open-low-high-close path on an up bar and open-high-low-close on a down bar, fills the stop orders at their levels, tests the stop, the trailing stop (engaged once the profit exceeds 60 pips, MetaTrader style) and the take profit along that path, and closes at the day close. A day on which both entry levels are crossed is therefore a loss of the 80 pip stop (the opposite level), unless the take profit comes first on the path. The author's later changes are not applied.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "hgrail_bracket", name: "Grail: bracket stops 40 pips either side of the 8 am price, stop 80, target 240, trail 60, flat at 6 pm", group: "Appendix 1 · The Grail System",
        session: 0, dir: "Both", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"At exactly 8am UK Time take the price of GBP USD. Place a Buy stop at price +40 pips ... Place a sell stop at price -40 pips\" (p.92); the card takes the day's open as that price",
            "E|\"If trade entry level is hit, delete second trade order\" (p.92): one trade a day",
            "X|\"stop loss 80 pips, take profit 240 pips, trailing stop 60 pips\" (p.92): the three exits measured from the entry level",
            "X|\"Close all trades at 6pm UK time\" (p.92): the card closes at the day close"], notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    if id == "hgrail_bracket" { Some(("hgrail_bracket", "Grail", "The Holy Grail Trading System")) } else { None }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != "hgrail_bracket" { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("entry_pips", "Entry distance from the 8 am price, pips (printed 40)", 40., 5., 200., 1.), p("stop_pips", "Stop loss, pips (printed 80)", 80., 10., 300., 1.),
        p("tp_pips", "Take profit, pips (printed 240)", 240., 20., 800., 1.), p("trail_pips", "Trailing stop, pips (printed 60)", 60., 10., 300., 1.),
        p("pip_pct", "1 pip as % of price (declared adaptation; GBP/USD 0.0001/1.75)", 0.0057, 0.001, 0.2, 0.0001)])
}

/// One day: returns (dir, entry, exit, reason) following the open-low-high-close (up bar) / open-high-low-close (down bar) path.
fn day(o: f64, h: f64, l: f64, c: f64, e: f64, s: f64, t: f64, tr: f64) -> Option<(f64, f64, f64, &'static str)> {
    let path = if c >= o { [o, l, h, c] } else { [o, h, l, c] };
    let (up, dn) = (o + e, o - e);
    let mut pos: f64 = 0.;
    let (mut ent, mut best) = (0., 0.);
    for k in 0..3 {
        let (a, b) = (path[k], path[k + 1]);
        if b > a {
            // rising leg: a long may be entered, a long may reach its target, a short may be stopped or have its trailing stop hit
            if pos == 0. && a < up && b >= up { pos = 1.; ent = up; best = up; }
            if pos == 1. {
                let tp = ent + t;
                if b >= tp { return Some((1., ent, tp, "take profit")); }
                best = best.max(b);
            } else if pos == -1. {
                let stop = ent + s;
                let trail = if ent - best > tr { best + tr } else { f64::INFINITY };
                let lvl = stop.min(trail);
                if a < lvl && b >= lvl { return Some((-1., ent, lvl, if lvl < stop { "trailing stop" } else { "stop loss" })); }
            }
        } else if b < a {
            if pos == 0. && a > dn && b <= dn { pos = -1.; ent = dn; best = dn; }
            if pos == -1. {
                let tp = ent - t;
                if b <= tp { return Some((-1., ent, tp, "take profit")); }
                best = best.min(b);
            } else if pos == 1. {
                let stop = ent - s;
                let trail = if best - ent > tr { best - tr } else { f64::NEG_INFINITY };
                let lvl = stop.max(trail);
                if a > lvl && b <= lvl { return Some((1., ent, lvl, if lvl > stop { "trailing stop" } else { "stop loss" })); }
            }
        }
    }
    if pos == 0. { None } else { Some((pos, ent, c, "6 pm close")) }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != "hgrail_bracket" || from > to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let pip = g("pip_pct", 0.0057) / 100.;
    let mut out = Vec::new();
    for i in from..=to {
        let (e, s, t, tr) = (g("entry_pips", 40.) * pip * x.o[i], g("stop_pips", 80.) * pip * x.o[i], g("tp_pips", 240.) * pip * x.o[i], g("trail_pips", 60.) * pip * x.o[i]);
        if let Some((dir, ent, ex, why)) = day(x.o[i], x.h[i], x.l[i], x.c[i], e, s, t, tr) {
            out.push(Trade { dir, legs: vec![Leg { i, px: ent, w: 1. }], exit_i: i, exit_px: ex, reason: why.into(), entry_kind: "stop", signal_i: i, open: false, exits: vec![] });
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn up_bar_long_then_close() {
        // open 100, entry 40 pips = 1 point: up bar low 99.5 (no sell stop at 99), high 101.5, close 101.2 -> long at 101 closed at 101.2
        let r = day(100., 101.5, 99.5, 101.2, 1., 2., 6., 1.5).unwrap();
        assert_eq!((r.0, r.1, r.2, r.3), (1., 101., 101.2, "6 pm close"));
    }
    #[test]
    fn both_levels_up_bar_is_a_loss_of_the_stop() {
        // up bar path O-L-H-C: sell stop at 99 first, stop for the short is 101
        let r = day(100., 102., 98., 101.5, 1., 2., 6., 1.5).unwrap();
        assert_eq!((r.0, r.1, r.2, r.3), (-1., 99., 101., "stop loss"));
    }
    #[test]
    fn trailing_stop_after_run() {
        // up bar O-L-H-C: buy stop at 101 filled on the way to the high 104 (profit 3 > trail 1.5), then back to 102.2: trail at 104 - 1.5 = 102.5
        let r = day(100., 104., 99.5, 102.2, 1., 2., 6., 1.5).unwrap();
        assert_eq!((r.0, r.1, r.2, r.3), (1., 101., 102.5, "trailing stop"));
    }
}
