//! Stavropoulou, "KISS Forex: How to Trade Ichimoku System's Profitable Signals", chapter 4 Entry/Exit Signals, the Kumo Breakout (printed pp.41-42, p.34 for the candle-close
//! entry): enter once a candle has closed beyond the cloud, exit when price breaks out of the cloud on the opposite side, stop 10 to 20 pips beyond the cloud border.
//! Book id `kissich`. Catalogue D013098, audit report authors/catalog-1214/audit-reads/reports/D013098.md. Lane K1 (19 Dec 2026).
//! Independent check authors/catalog-1214/K1w/kissich_ref.py. Daily bars: the Norgate currency futures only (pip = 0.0001 of the quote); not run on SPY or NIFTY (the futures rows restrict the card, R4 #381).
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "kissich";
const ID: &str = "kissich_kumo_breakout";
pub fn reviewed(id: &str) -> bool { id == ID }

const NOTE_CARD: &str = "[4 counted unstated readings, one per item] (1) a breakout is a close above the upper border of the cloud (the higher of Senkou A and B, plotted 26 bars ahead, so the cloud of today is the one computed 26 bars ago) or below its lower border, the first such close after the price was not beyond that border; (2) the signal is taken at the close and filled at the next open, the opposite breakout closing the position at that same open and reversing (the book enters 'once a candlestick has closed after it'); (3) the stop is 15 pips (the book says 10 to 20, a parameter) beyond the cloud border of the previous close and trails with the cloud, tested inside the bar (a gap fills at the open); after a stop the next entry needs a new breakout; (4) a pip is 0.0001 of the quote on the currency futures (a pip is not scaled to any index: the card is not run on SPY or NIFTY). Tenkan 9, Kijun 26, Senkou B 52 and the 26-bar shift are the printed Ichimoku defaults (p.8-15). The book prints chart examples only, no result table.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Ichimoku Kumo breakout: enter on a close beyond the cloud, exit on the opposite breakout, stop 10-20 pips beyond the cloud border", group: "KISS Forex · Ichimoku",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "E|\"We enter on a KUMO Breakout to one direction\" once \"a Candlestick has closed after it\" (pp.34, 41-42)",
            "X|\"exit when price crosses KUMO and breaks out to the opposite direction\" or when the trailing stop is hit (p.41-42)",
            "X|\"SL must be placed 10-20pips below KUMO's lower border on a Bullish Kumo Breakout, or 10-20pips above KUMO's upper border on a Bearish\" (p.42)"],
        notes: NOTE_CARD, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == ID).then_some((ID, "Ichimoku Kumo breakout", "close beyond the cloud, opposite breakout exit, pip stop beyond the cloud"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![ParamDef { key: "pips", label: "Stop beyond the cloud border in pips (printed 10 to 20)", def: 15., min: 10., max: 20., step: 5. }])
}

fn mid(h: &[f64], l: &[f64], i: usize, n: usize) -> f64 {
    h[i + 1 - n..=i].iter().cloned().fold(f64::MIN, f64::max) / 2. + l[i + 1 - n..=i].iter().cloned().fold(f64::MAX, f64::min) / 2.
}

/// (upper, lower) border of the cloud drawn at bar t: Senkou A and B computed at t - 26.
fn cloud(h: &[f64], l: &[f64], t: usize) -> Option<(f64, f64)> {
    let i = t.checked_sub(26)?;
    if i < 51 { return None; }
    let sa = (mid(h, l, i, 9) + mid(h, l, i, 26)) / 2.;
    let sb = mid(h, l, i, 52);
    Some((sa.max(sb), sa.min(sb)))
}

fn trade(d: f64, e: usize, px: f64, xi: usize, xp: f64, why: &str, open: bool) -> Trade {
    Trade { dir: d, legs: vec![Leg { i: e, px, w: 1. }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: "open", signal_i: e.saturating_sub(1), open, exits: vec![] }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let pips = p.get("pips").copied().unwrap_or(15.);
    // futures-only: a pip is 0.0001 of the quote; no price scaling exists for other contexts (they are not published)
    if crate::futures::ctx_market(x).is_none() { return Some(vec![]); }
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let dist = pips * 0.0001;
    let mut out = Vec::new();
    let mut pos: Option<(f64, usize, f64)> = None; // dir, entry bar, entry price
    for t in from.max(79)..=to {
        let (Some(cl_prev), Some(cl)) = (cloud(h, l, t - 1), cloud(h, l, t)) else { continue };
        if let Some((d, e, px)) = pos {
            // stop: the previous close's cloud border, pips beyond it
            let lvl = if d > 0. { cl_prev.1 - dist } else { cl_prev.0 + dist };
            let hit = if d > 0. { l[t] <= lvl } else { h[t] >= lvl };
            if hit { let xp = if d > 0. { o[t].min(lvl) } else { o[t].max(lvl) }; out.push(trade(d, e, px, t, xp, "stop beyond the cloud", false)); pos = None; }
        }
        // signal at the close of t, filled at the open of t + 1
        let (up, dn) = (c[t] > cl.0, c[t] < cl.1);
        let (pup, pdn) = (c[t - 1] > cl_prev.0, c[t - 1] < cl_prev.1);
        let sig = if up && !pup { 1. } else if dn && !pdn { -1. } else { 0. };
        if sig != 0. && t < to {
            if let Some((d, e, px)) = pos { if d != sig { out.push(trade(d, e, px, t + 1, o[t + 1], "opposite Kumo breakout", false)); pos = None; } }
            if pos.is_none() { pos = Some((sig, t + 1, o[t + 1])); }
        }
    }
    if let Some((d, e, px)) = pos { out.push(trade(d, e, px, to, c[to], "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kumo_breakout_pins_a_futures_trade_and_is_empty_elsewhere() {
        let mut r = super::super::sctraub::tests::bars(900);
        let plain = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &plain, 0, r.len() - 1, &Params::new()).unwrap().is_empty()); // not a futures context: nothing published
        for z in r.iter_mut() { z.ticker = "Euro FX (Norgate &6E)".into(); }
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty());
        for z in t.iter() { assert!(z.exit_i >= z.legs[0].i); }
        for w in t.windows(2) { assert!(w[1].legs[0].i >= w[0].exit_i); }
        let first = &t[0];
        assert_eq!(first.legs[0].px, x.o[first.legs[0].i]); // filled at the open after the breakout close
        assert!(run("kissich_x", &x, 0, 5, &Params::new()).is_none());
    }
}
