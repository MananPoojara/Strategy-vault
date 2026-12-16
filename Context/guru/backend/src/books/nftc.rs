//! Robert Fischer and Jens Fischer, "The New Fibonacci Trader" (Wiley 2001), chapter 3 'Applying the ratio to corrections and extensions', B 'Corrections on a daily basis' (printed pp.56-75): after an impulse swing of at least the
//! minimum swing size and a 61.8 percent correction, enter long at a break of the previous day's high (short: the previous day's low), stop at the low (high) of the starting day of the impulse, profit target 0.618 times the impulse, trailing
//! stop at the four-day low (high), no re-entry after a stop, an opposite signal reverses (Tables 3.2 and 3.3 'Reverse buy'). Catalogue book D054053, audit text D054053.txt. Book id `rfnft`. Lane K2 (catalogue 1214, 17 Dec 2026).
//! Independent check authors/catalog-1214/K2w/nftc_ref.py. The corrections are the same rule as the held `rfcfcp_fib618`; this card runs the NFT chapter-3 sample parameters on SPX / E-mini S&P / yen futures.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const BOOK: &str = "rfnft";
pub const ID: &str = "rfnft_corr618";
pub fn reviewed(id: &str) -> bool { id == ID }

pub const NOTE: &str = "[4 card-specific unstated choices (R4 #339), numbered one per item; the book's swing minima are index points and yen (80 points on the S&P 500 at about 1,450, 1.80 JPY at about 106): book-literal defaults as the percent of price those points were at the book's own test (R4 #277 (1), #340 adaptation): 5.5 percent for the index, 1.7 percent for the yen future (default chosen by the series' name)] Book rules (pp.56-75): moves smaller than the minimum swing are ignored; after an impulse swing of at least the minimum and a correction of 61.8 percent of it, buy at the previous day's high (sell at the previous day's low); stop at the low (high) of the starting day of the impulse; profit target 0.618 times the impulse swing; trailing stop at the lowest low (highest high) of the past four days; no re-entry after a stop-out (a full new swing is needed); the printed trade tables also show opposite signals reversing the position ('Reverse buy' / 'Reverse sell'). (1) The swing filter is a zigzag on daily highs and lows: an up-swing is confirmed once the high is the minimum percent above the lowest low, a down-swing once the low is that percent below the highest high; the impulse runs from the confirmed swing point to the running extreme and the 61.8 percent level moves with it. (2) A setup lives until the low (high) of the impulse's starting day breaks or it enters; a trade is entered on the first later bar whose high (low) exceeds the previous bar's, filled at the higher of the open and the previous high (lower of the open and the previous low). (3) The profit target is the entry plus (minus) 0.618 times the impulse; the effective stop is the tighter of the starting-day stop and the four-day extreme of the bars before the current one, from the bar after the entry. (4) An opposite setup that triggers in a trade reverses at its own entry price; a stop-out or target exit consumes the setup (no re-entry). Labelled engine conventions, not counted: no exit on the entry bar, stop then target then reversal on a bar, gaps fill at the open, one position at a time, no costs. The extension strategies (pp.79-91) and the weekly corrections (pp.75-79) are not coded.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Fischer corrections: 61.8 percent retracement of a minimum-size swing, previous-day high / low entry, 0.618 target, four-day trailing stop", group: "Fischer · The New Fibonacci Trader",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"minimum initial swing size in the S&P500 Index is set to 80 basis points (a sample move from 1,400.00 to 1,480.00)\"; \"If there is no correction as big as 61.8%, we do not get a signal\" (p.72)",
            "E|\"When a correction reaches the level of 61.8%, we have to enter long on the buy side at the previous day's high, or short on the sell side at the low of the previous day\" (p.71)",
            "X|\"profit target of 0.618 times the total swing size of the first impulse wave ... a trailing stop that is set at the lowest low of the past four days ... stop-loss level is defined at the low of the starting day of the initiating impulse wave\"; no re-entry after a stop (p.71-72)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some(("rf_nt", "Fischer Fibonacci systems", "corrections 61.8%")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("swing", "Minimum swing, percent of price (0 = the book's: 5.5 index, 1.7 yen)", 0., 0., 20., 0.1), p("ret", "Correction level (0.618)", 0.618, 0.2, 1., 0.01), p("tgt", "Profit target, times the impulse (0.618)", 0.618, 0.2, 3., 0.01), p("trail", "Trailing stop, days (4)", 4., 2., 20., 1.)])
}

#[derive(Clone, Copy)]
struct Setup { low_leg_start: f64, ext: f64, stop: f64, armed: bool, ext_bar: usize }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let yen = x.r[0].ticker.contains("&6J") || x.r[0].ticker.to_lowercase().contains("yen");
    let s = { let v = g("swing"); (if v > 0. { v } else if yen { 1.7 } else { 5.5 }) / 100. };
    let (ret, tgtk, tr) = (g("ret"), g("tgt"), g("trail").round() as usize);
    let (h, l, o) = (&x.h, &x.l, &x.o);
    // zigzag state: 0 unknown, 1 up leg (start = swing low), -1 down leg (start = swing high)
    let (mut st, mut lo, mut hi, mut lo_i, mut hi_i) = (0i8, l[from], h[from], from, from);
    let (mut start, mut start_i, mut ext, mut ext_i) = (0f64, 0usize, 0f64, 0usize);
    let (mut longs, mut shorts): (Option<Setup>, Option<Setup>) = (None, None);
    struct Pos { d: f64, e: usize, ep: f64, stop: f64, tgt: f64, sig: usize }
    let mut pos: Option<Pos> = None;
    let mut out = vec![];
    for j in from..=to {
        // exits
        if let Some(q) = pos.as_ref() {
            if j > q.e {
                let tr_stop = if j >= tr { if q.d > 0. { l[j - tr..j].iter().cloned().fold(f64::MAX, f64::min) } else { h[j - tr..j].iter().cloned().fold(f64::MIN, f64::max) } } else { f64::NAN };
                let stop = if tr_stop.is_nan() { q.stop } else if q.d > 0. { q.stop.max(tr_stop) } else { q.stop.min(tr_stop) };
                let res = if (q.d > 0. && l[j] <= stop) || (q.d < 0. && h[j] >= stop) { let gap = (q.d > 0. && o[j] <= stop) || (q.d < 0. && o[j] >= stop); Some((if gap { o[j] } else { stop }, if stop == q.stop { "stop" } else { "trailing stop" })) }
                    else if (q.d > 0. && h[j] >= q.tgt) || (q.d < 0. && l[j] <= q.tgt) { let gap = (q.d > 0. && o[j] >= q.tgt) || (q.d < 0. && o[j] <= q.tgt); Some((if gap { o[j] } else { q.tgt }, "target")) } else { None };
                if let Some((px, why)) = res { out.push(mk(q.d, q.e, q.ep, "open", j, px, why, false, q.sig)); pos = None; }
            }
        }
        // zigzag + setups
        match st {
            0 => {
                if l[j] < lo { lo = l[j]; lo_i = j; }
                if h[j] > hi { hi = h[j]; hi_i = j; }
                let up = h[j] >= lo * (1. + s);
                let dn = l[j] <= hi * (1. - s);
                if up && !dn { st = 1; start = lo; start_i = lo_i; ext = h[j]; ext_i = j; }
                else if dn && !up { st = -1; start = hi; start_i = hi_i; ext = l[j]; ext_i = j; }
            }
            1 => {
                if h[j] > ext { ext = h[j]; ext_i = j; }
                if l[j] <= ext * (1. - s) {
                    // up leg finished: keep its long setup, begin a down leg from this high
                    longs = Some(Setup { low_leg_start: start, ext, stop: l[start_i], armed: longs.map_or(false, |q| q.armed && (q.ext - ext).abs() < 1e-12), ext_bar: ext_i });
                    st = -1; start = ext; start_i = ext_i; ext = l[j]; ext_i = j;
                    shorts = None;
                } else { longs = Some(Setup { low_leg_start: start, ext, stop: l[start_i], armed: longs.map_or(false, |q| q.armed && (q.ext - ext).abs() < 1e-12), ext_bar: ext_i }); }
            }
            _ => {
                if l[j] < ext { ext = l[j]; ext_i = j; }
                if h[j] >= ext * (1. + s) {
                    shorts = Some(Setup { low_leg_start: start, ext, stop: h[start_i], armed: shorts.map_or(false, |q| q.armed && (q.ext - ext).abs() < 1e-12), ext_bar: ext_i });
                    st = 1; start = ext; start_i = ext_i; ext = h[j]; ext_i = j;
                    longs = None;
                } else { shorts = Some(Setup { low_leg_start: start, ext, stop: h[start_i], armed: shorts.map_or(false, |q| q.armed && (q.ext - ext).abs() < 1e-12), ext_bar: ext_i }); }
            }
        }
        if j == from { continue; }
        // long setup: arm on a 61.8 percent correction, enter on a break of the previous high
        if let Some(q) = longs.as_mut() {
            let imp = q.ext - q.low_leg_start;
            if l[j] <= q.stop { longs = None; }
            else {
                if !q.armed && j > q.ext_bar && l[j] <= q.ext - ret * imp { q.armed = true; }
                else if q.armed && h[j] > h[j - 1] && j > q.ext_bar {
                    let ep = o[j].max(h[j - 1]);
                    let (stop, tgt) = (q.stop, ep + tgtk * imp);
                    if let Some(c) = pos.take() { out.push(mk(c.d, c.e, c.ep, "open", j, ep, "reverse", false, c.sig)); }
                    pos = Some(Pos { d: 1., e: j, ep, stop, tgt, sig: j - 1 }); longs = None;
                }
            }
        }
        {
            if let Some(q) = shorts.as_mut() {
                let imp = q.low_leg_start - q.ext;
                if h[j] >= q.stop { shorts = None; }
                else {
                    if !q.armed && j > q.ext_bar && h[j] >= q.ext + ret * imp { q.armed = true; }
                    else if q.armed && l[j] < l[j - 1] && j > q.ext_bar {
                        let ep = o[j].min(l[j - 1]);
                        let (stop, tgt) = (q.stop, ep - tgtk * imp);
                        if let Some(c) = pos.take() { out.push(mk(c.d, c.e, c.ep, "open", j, ep, "reverse", false, c.sig)); }
                        pos = Some(Pos { d: -1., e: j, ep, stop, tgt, sig: j - 1 }); shorts = None;
                    }
                }
            }
        }
    }
    if let Some(q) = pos { out.push(mk(q.d, q.e, q.ep, "open", to, x.c[to], "open", true, q.sig)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unknown_id_is_refused() {
        let r: Vec<crate::Row> = (0..40).map(|i| crate::Row { ticker: "X".into(), date: format!("{:05}", i), open: 100., high: 101., low: 99., close: 100., volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        assert!(run("rfnft_x", &x, 0, 30, &Params::new()).is_none());
    }
}
