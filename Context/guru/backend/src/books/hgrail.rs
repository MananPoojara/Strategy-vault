//! James Windsor ('Soultrader'), 'The Holy Grail Trading System' (2013; research share copy 'The Holy Grail Trading System.pdf', 113 pages;
//! the epub 'The Holy Grail Forex Trading System' is the same text). Book id `hgrail`. Appendix 1 'The Grail System' (printed p.92-93). Lane K4 (catalogue-1214, D080580, D080578).
//! The book's rule is a GBP/USD day trade: at 8 am UK time place a buy stop 40 pips above and a sell stop 40 pips below the price, stop loss 80, take profit 240,
//! trailing stop 60, delete the other order when one fills, close everything at 6 pm. The later changes (stop to -77 at +1 pip, shorter close times, take profit 280, stop 75) are the
//! author's experiments, listed in the same appendix and not part of 'That is Grail'; the card carries the base rule.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{filled, px_ge, px_le, At, Bar1};
use crate::intraday_ep::Fill;

pub const BOOK: &str = "hgrail";
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "The rule is a GBP/USD intraday bracket from the 8 am UK price. The GBP/USD series is not used here: the card runs on the held 1-minute bars of SPY only (R4 #982, #986) as a declared adaptation (R4 #340): the day's first minute open stands for the 8 am price and one pip is a settable percentage of price (default the 1-pip-to-price ratio of GBP/USD in the book's 2005-06 test).",
    basis: "James Windsor, The Holy Grail Trading System, Appendix 1 (printed p.92-93); independent check authors/conv-1123/k6-982/ref982.py (own walk of the 1-minute bars).",
};

pub const NOTE: &str = "[3 card-specific unstated choices (R4 #339)] The book prints (Appendix 1): 'At exactly 8am UK Time take the price of GBP USD. Place a Buy stop at price +40 pips, stop loss 80 pips, take profit 240 pips, trailing stop 60 pips. Place a sell stop at price -40 pips ... If trade entry level is hit, delete second trade order. Close all trades at 6pm UK time.' (1) There is no 8 am UK price on SPY: the open of the day's first minute is the reference and the last minute's close is the 6 pm close (declared adaptation, R4 #340). (2) One pip is pip_pct of the reference price (default 0.0057%, GBP/USD: 0.0001 / 1.75, the rate in the book's 2005-06 test); a forex pip has no meaning on an index. (3) The order of prices inside one minute is not known: the extreme nearer the minute's open comes first (a tie: the high). A stop or target fills at its level, or at the minute's open when the minute opens through it; the trailing stop (engaged once the profit exceeds 60 pips, MetaTrader style) uses no price from before the fill. A day is run only when its minute file is complete. Trades whose result changes when the two extremes are taken in the other order: SPY 2.7 percent (SPX 6.1, NIFTY 50 5.6, NIFTYBANK 8.1: over the 5 percent limit, not published there); both entry levels inside one minute: SPY 0.08 percent. The author's later changes are not applied.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "hgrail_bracket", name: "Grail: bracket stops 40 pips either side of the 8 am price, stop 80, target 240, trail 60, flat at 6 pm", group: "Appendix 1 · The Grail System",
        session: 0, dir: "Both", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"At exactly 8am UK Time take the price of GBP USD. Place a Buy stop at price +40 pips ... Place a sell stop at price -40 pips\" (p.92); the card takes the open of the day's first minute as that price",
            "E|\"If trade entry level is hit, delete second trade order\" (p.92): one trade a day",
            "X|\"stop loss 80 pips, take profit 240 pips, trailing stop 60 pips\" (p.92): the three exits measured from the entry price (the open when it gaps through)",
            "X|\"Close all trades at 6pm UK time\" (p.92): the card closes at the last minute's close"], notes: NOTE, claim: None }]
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

/// One day on its 1-minute bars (R4 #982). Levels are measured from the first minute's open (the 8 am price); inside a minute the
/// extreme nearer its open comes first (tie: high), a jump between minutes fills at the minute's open, the last close is 6 pm.
/// Returns (dir, entry, exit, reason, entry at, exit at).
fn day(b: &[Bar1], pip: f64, g: &dyn Fn(&str, f64) -> f64) -> Option<(f64, f64, f64, &'static str, At, At)> {
    let o = b.first()?.o;
    let (e, s, t, tr) = (g("entry_pips", 40.) * pip * o, g("stop_pips", 80.) * pip * o, g("tp_pips", 240.) * pip * o, g("trail_pips", 60.) * pip * o);
    let (up, dn) = (o + e, o - e);
    let (mut pos, mut ent, mut best, mut at) = (0f64, 0., 0., (0u16, Fill::Open));
    for z in b {
        let path = if crate::intraday_ep6::ts_high_first(z.o, z.h, z.l) { [z.o, z.h, z.l, z.c] } else { [z.o, z.l, z.h, z.c] };
        for (k, &q) in path.iter().enumerate() {
            let jump = k == 0;
            if pos == 0. {
                let d = if px_ge(q, up) { 1. } else if px_le(q, dn) { -1. } else { continue };
                ent = if jump { q } else if d > 0. { up } else { dn };
                (pos, best, at) = (d, ent, (z.m, Fill::level(z, ent)));
            }
            let tp = ent + pos * t;
            if px_ge(pos * q, pos * tp) {
                let x = if jump { q } else { tp };
                return Some((pos, ent, x, "take profit", at, (z.m, Fill::level(z, x))));
            }
            let (mut lvl, mut why) = (ent - pos * s, "stop loss");
            if pos * (best - ent) > tr && pos * (best - pos * tr - lvl) > 0. { (lvl, why) = (best - pos * tr, "trailing stop"); }
            if px_le(pos * q, pos * lvl) {
                let x = if jump { q } else { lvl };
                return Some((pos, ent, x, why, at, (z.m, Fill::level(z, x))));
            }
            if pos * (q - best) > 0. { best = q; }
        }
    }
    let last = b.last()?;
    (pos != 0.).then(|| (pos, ent, last.c, "6 pm close", at, (last.m, Fill::Close)))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != "hgrail_bracket" || from > to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let pip = g("pip_pct", 0.0057) / 100.;
    let mut out = Vec::new();
    let Some(m) = x.minutes else { return Some(out) }; // no daily-bar result (R4 #982 (3))
    for i in from..=to {
        let ticker = &x.r[i].ticker;
        let Some(b) = crate::intraday_w2b::day(x, i).filter(|_| m.complete_day(ticker, &x.r[i].date)) else { continue };
        if let Some((dir, ent, ex, why, a, xa)) = day(&b, pip, &g) {
            out.push(filled(ticker, crate::intraday::day_trade(dir, i, ent, i, ex, why, "stop", false), a, xa));
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    // pip = 1% of 100 = 1 point: entry +/-1, stop 2, target 6, trail 1.5
    fn run_day(v: &[[f64; 4]]) -> (f64, f64, f64, &'static str) {
        let b: Vec<Bar1> = v.iter().enumerate().map(|(k, z)| Bar1 { m: 570 + k as u16, o: z[0], h: z[1], l: z[2], c: z[3] }).collect();
        let r = day(&b, 0.01, &|k, _| match k { "entry_pips" => 1., "stop_pips" => 2., "tp_pips" => 6., _ => 1.5 }).unwrap();
        (r.0, r.1, r.2, r.3)
    }
    #[test]
    fn the_minutes_give_the_order_not_the_daily_bar() {
        // an up day whose minutes reach the buy stop first: the daily-bar path (O-L-H-C) sold at 99 first
        assert_eq!(run_day(&[[100., 101.2, 100., 101.], [101., 101.1, 98.5, 98.6], [98.6, 102., 98.6, 101.5]]), (1., 101., 99., "stop loss"));
    }
    #[test]
    fn a_high_before_the_fill_does_not_trail() {
        // low nearer the open: O-L-H-C. The short fills at 99 on the way down; the 101.0 high after it stops at 101, no trail from before the fill
        assert_eq!(run_day(&[[100., 100.2, 98.9, 99.], [99., 99.2, 98.8, 98.9]]), (-1., 99., 98.9, "6 pm close"));
    }
    #[test]
    fn trailing_stop_and_gap_fill_at_the_open() {
        assert_eq!(run_day(&[[100., 101.5, 99.9, 101.4], [101.4, 104., 101.4, 103.9], [103.9, 103.9, 102., 102.2]]), (1., 101., 102.5, "trailing stop"));
        assert_eq!(run_day(&[[100., 101.5, 99.9, 101.4], [98., 98.2, 97.5, 98.]]), (1., 101., 98., "stop loss"));
    }
}
