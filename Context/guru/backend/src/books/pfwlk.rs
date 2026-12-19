//! Myles Wilson Walker, "Profitable Forecasting" (2004), "Using moving averages as an entry method" (pdf pp.172-175, soybean charts): wait for a daily close above (below) the 50-day moving average,
//! enter on a break of the high (low) of that day, the stop below the range of the last 2 days, moved under the more recent two-day range as the market advances. Book id `pfwlk`.
//! Catalogue D042447, audit report authors/catalog-1214/audit-reads/reports/D042447.md. Lane K1 (19 Dec 2026). Independent check authors/catalog-1214/K1w/pfwlk_ref.py.
//! The astrology and cycle timing of the book is discretionary and not coded. Daily bars on the Norgate futures (the book market is soybeans, &ZS).
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "pfwlk";
const ID: &str = "pfwlk_ma50_break";
pub fn reviewed(id: &str) -> bool { id == ID }

const NOTE: &str = "[4 counted unstated readings, one per item] (1) the signal is the first daily close above (below) the 50-day simple average after a close that was not above (below) it; (2) the buy stop at the high of the signal day (sell stop at its low) stays in the market until an opposite signal replaces it (the soybean example waits three days and fills on the fourth, pdf p.173), and fills at the stop or at the open if it gaps beyond; (3) the initial stop is the low of the signal day and the day before (high for shorts); at the close of the entry day and every day after it is moved under the latest two-day range, entry day included (pdf p.174), and never loosened; the stop is tested from the bar after the entry bar (the order of events inside the entry bar being unknown, R4 #175); (4) a filled opposite order reverses the position (a short signal that fills while long closes the long at that price). The astrology and cycle windows that the book uses to pick the direction are not coded and both directions are run. The book shows soybean trades on charts and no result table.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "50-day average close-through, entry on a break of that day's high (low), stop under the last two-day range", group: "Profitable Forecasting · moving averages as an entry method",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "E|\"1 wait for a daily close above / below the 50 day MA  2 In the case of a buy the market must exceed the high of the day that closed above the MA. The buy order is in the market to enter on a break of new highs. Reverse this for a sell signal.\" (pdf p.172)",
            "X|\"To cut the risk down the stop is below the range of the last 2 days (including the close above the MA day)\" (pdf p.172); \"as the market closed higher on the entry day the stop was moved under that more recent two day range\" (pdf p.174)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == ID).then_some((ID, "50-day average entry with a two-day-range stop", "close through the average, break of that day high, trailing two-day stop"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![ParamDef { key: "ma", label: "Average days (printed 50)", def: 50., min: 20., max: 200., step: 10. }, ParamDef { key: "range", label: "Stop days (printed the last 2 days)", def: 2., min: 2., max: 5., step: 1. }])
}

fn trade(d: f64, e: usize, px: f64, xi: usize, xp: f64, why: &str, open: bool) -> Trade {
    Trade { dir: d, legs: vec![Leg { i: e, px, w: 1. }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: "stop", signal_i: e.saturating_sub(1), open, exits: vec![] }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    // futures-only (the futures.rs rows publish the card on the Norgate contracts)
    if crate::futures::ctx_market(x).is_none() { return Some(vec![]); }
    let (ma, rg) = (p.get("ma").copied().unwrap_or(50.).round().max(2.) as usize, p.get("range").copied().unwrap_or(2.).round().max(2.) as usize);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let sma = |t: usize| c[t + 1 - ma..=t].iter().sum::<f64>() / ma as f64;
    let ext = |t: usize, hi: bool| (t + 1 - rg..=t).map(|i| if hi { h[i] } else { l[i] }).fold(if hi { f64::MIN } else { f64::MAX }, if hi { f64::max } else { f64::min });
    let mut out = Vec::new();
    let mut pos: Option<(f64, usize, f64, f64)> = None; // dir, entry bar, entry price, stop
    let mut ord: Option<(f64, f64, f64)> = None; // dir, trigger level, initial stop
    for t in from.max(ma + 1)..=to {
        // 1. the stop of an open position (tested from the bar after the entry bar)
        if let Some((d, e, px, stop)) = pos {
            if t > e {
                let hit = if d > 0. { l[t] <= stop } else { h[t] >= stop };
                if hit { let xp = if d > 0. { o[t].min(stop) } else { o[t].max(stop) }; out.push(trade(d, e, px, t, xp, "two-day range stop", false)); pos = None; }
            }
        }
        // 2. a pending order fills on a break of the signal day's high (low)
        if let Some((d, lvl, st)) = ord {
            let hit = if d > 0. { h[t] > lvl } else { l[t] < lvl };
            if hit {
                let px = if d > 0. { o[t].max(lvl) } else { o[t].min(lvl) };
                if let Some((pd, e, ppx, _)) = pos { if pd != d { out.push(trade(pd, e, ppx, t, px, "opposite order", false)); pos = None; } }
                if pos.is_none() { pos = Some((d, t, px, st)); }
                ord = None;
            }
        }
        // 3. trail the stop under the latest two-day range, entry day included (pdf p.174), never loosening
        if let Some((d, e, px, stop)) = pos {
            if t >= e { let ns = if d > 0. { ext(t, false) } else { ext(t, true) }; pos = Some((d, e, px, if d > 0. { stop.max(ns) } else { stop.min(ns) })); }
        }
        // 4. a new signal at the close of t (first close beyond the average)
        let (m, mp) = (sma(t), sma(t - 1));
        let (up, dn) = (c[t] > m && c[t - 1] <= mp, c[t] < m && c[t - 1] >= mp);
        if up { ord = Some((1., h[t], ext(t, false))); } else if dn { ord = Some((-1., l[t], ext(t, true))); }
    }
    if let Some((d, e, px, _)) = pos { out.push(trade(d, e, px, to, c[to], "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_day_range_stop_orders_trades_and_futures_only() {
        let mut r = super::super::sctraub::tests::bars(1500);
        let plain = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &plain, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
        for z in r.iter_mut() { z.ticker = "Soybeans (Norgate &ZS)".into(); }
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 10);
        for w in t.windows(2) { assert!(w[1].legs[0].i >= w[0].exit_i); }
        for z in t.iter().filter(|z| !z.open && z.reason == "two-day range stop") {
            assert!(z.exit_i > z.legs[0].i);
            assert!(if z.dir > 0. { z.exit_px <= x.h[z.exit_i] } else { z.exit_px >= x.l[z.exit_i] });
        }
        assert!(run("pfwlk_x", &x, 0, 5, &Params::new()).is_none());
    }
}
