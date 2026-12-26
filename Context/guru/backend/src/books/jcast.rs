//! John Crane, "Advanced Swing Trading: Strategies to Predict, Identify, and Trade Future Market Swings" (Marketplace Books), chapter 3 '"Swing Trading" the Reaction Swing' (printed pp.21-33; Live Cattle, T-Bond and S&P 500 worked trades) with
//! the Reaction swing definitions of chapter 2 (pp.11-15): trigger price = the 50 percent level of the Reaction swing, protective stop beyond its extreme, target = the swing C projected back by the prior leg A-B, time exit = the reverse count B to A counted
//! forward from C. Catalogue book D013505, audit report text D013505.txt. Book id `jcast`. Lane K2 (catalogue 1214, 17 Dec 2026). Independent check authors/catalog-1214/K2w/jcast_ref.py. Daily bars of the Norgate continuous contracts, futures.rs.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const BOOK: &str = "jcast";
pub const ID: &str = "jcast_swing";
pub fn reviewed(id: &str) -> bool { id == ID }

pub const NOTE: &str = "[4 card-specific unstated choices (R4 #339), numbered one per item; the book is traded on daily bars of the Norgate continuous contracts of its three examples, a declared adaptation (R4 #340, #471)] Book rules (ch.2 p.13-15, ch.3 pp.21-23): a Reaction swing is the counter-trend swing between the highest and lowest CLOSES (B to C), at least three days long, in a trend of lower highs and lower lows (bearish) or higher highs and higher lows (bullish); it is over when the closes of two consecutive days move away from the pivot C; trigger price = C - (C - B) / 2 (short), sell stop at the trigger; protective stop just above the high of C; target = C - (A - B) where A is the high close before B; time = the reverse count from B back to A, counted forward from C; exit at the target or on that day, whichever comes first; once price trades beyond B the stop is moved to the entry price (its later trailing is 'at the trader's discretion' and is not coded); buys mirror. (1) A pivot close is the extreme close since the previous opposite pivot, confirmed when the next TWO closes are both beyond it toward the main trend (the book's own two-day confirmation, p.13/15), and the bearish (bullish) trend test needs C below A and B below the pivot low before A (C above A and B above the pivot high before A); A and Z are pivot closes found the same way. (2) No look-ahead: the book enters on the first day after C, which is knowable only after the fact, so the stop order is placed after the confirming close (C+2) and is live from the next bar until the day before the time exit, filled at the trigger or at the open when the bar opens through it; it is cancelled when a bar that does not fill reaches the protective stop level or when a new pivot is confirmed. (3) Every swing level (A, B, C, trigger, target) is the pivot CLOSE, the target and trigger are not rounded to a tick (the book rounds to the contract tick), the protective stop is the high (low) of the bar of C, and the forward count is counted in bars of the series (no bar for a holiday), the exit on the time day is that day's close. (4) 'Traded below B' moves the stop to the entry price from the next bar when a bar's low (high) passes the close of B. Labelled engine conventions, not counted: no exit is tested on the entry bar, the stop is tested before the target, a gap fills at the open, one position at a time, a setup that confirms while in a trade is dropped, no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Crane Reaction swing trade: stop at the 50 percent trigger, target projected by the prior leg, time exit by the reverse count", group: "Crane · Advanced Swing Trading",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"A Reaction swing must contain three days\"; \"always use the closing prices\"; trend is bullish with higher highs and higher lows, bearish with lower lows and lower highs (pp.13, 21, 24)",
            "E|\"subtract the low price of the Reaction swing from the high price ... divide by 2 ... the trigger price\"; \"place a sell stop at the trigger price\" in a declining market, a buy stop in an advancing one (pp.21-22)",
            "X|\"place the protective stop just above the high of the Reaction swing (C)\"; target = C minus (A minus B); \"exit the position at the target price ... or on the 14th day (the reverse count B to A), whichever one comes first\"; stop to the entry price once price trades beyond B (pp.22-23)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some(("jcast", "Crane Reaction swing trade", "50 percent trigger, A-B target, reverse-count time exit")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    reviewed(id).then(|| vec![ParamDef { key: "minsw", label: "Smallest swing B to C, days (3)", def: 3., min: 2., max: 10., step: 1. }, ParamDef { key: "conf", label: "Closes that confirm a pivot (2)", def: 2., min: 1., max: 4., step: 1. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (minsw, conf) = (g("minsw").round() as usize, g("conf").round() as usize);
    let (h, l, c, o) = (&x.h, &x.l, &x.c, &x.o);
    struct Ord { d: f64, trig: f64, stop: f64, expiry: usize, sig: usize, tgt: f64, b: f64 }
    struct Pos { d: f64, e: usize, ep: f64, stop: f64, tgt: f64, expiry: usize, b: f64, sig: usize, moved: bool }
    let mut piv: Vec<(usize, bool)> = vec![]; // (bar, is_high)
    let (mut ord, mut pos): (Option<Ord>, Option<Pos>) = (None, None);
    let mut out = vec![];
    for j in from..=to {
        // 1. position
        if let Some(q) = pos.as_mut() {
            if j > q.e {
                let hit_stop = (q.d > 0. && l[j] <= q.stop) || (q.d < 0. && h[j] >= q.stop);
                    let hit_stop = hit_stop && !(q.d * (o[j] - q.tgt) >= 0.); // R4 #910
                let res = if hit_stop { let gap = (q.d > 0. && o[j] <= q.stop) || (q.d < 0. && o[j] >= q.stop); Some((if gap { o[j] } else { q.stop }, if q.moved { "stop at entry" } else { "stop" })) }
                    else if (q.d > 0. && h[j] >= q.tgt) || (q.d < 0. && l[j] <= q.tgt) { let gap = (q.d > 0. && o[j] >= q.tgt) || (q.d < 0. && o[j] <= q.tgt); Some((if gap { o[j] } else { q.tgt }, "target")) }
                    else if j >= q.expiry { Some((c[j], "time")) } else { None };
                if let Some((px, why)) = res { out.push(mk(q.d, q.e, q.ep, "open", j, px, why, false, q.sig)); pos = None; }
                else if !q.moved && ((q.d > 0. && h[j] > q.b) || (q.d < 0. && l[j] < q.b)) { q.moved = true; q.stop = q.ep; }
            }
        }
        // 2. pending order
        if pos.is_none() {
            if let Some(r) = ord.as_ref() {
                if j > r.sig + 0 && j >= r.sig + 1 {
                    if j >= r.expiry { ord = None; }
                    else {
                        let fill = (r.d < 0. && l[j] <= r.trig) || (r.d > 0. && h[j] >= r.trig);
                        if fill {
                            let ep = if r.d < 0. { o[j].min(r.trig) } else { o[j].max(r.trig) };
                            pos = Some(Pos { d: r.d, e: j, ep, stop: r.stop, tgt: r.tgt, expiry: r.expiry, b: r.b, sig: r.sig, moved: false });
                            ord = None;
                        } else if (r.d < 0. && h[j] >= r.stop) || (r.d > 0. && l[j] <= r.stop) { ord = None; }
                    }
                }
            }
        }
        // 3. pivot confirmed at this close (candidate bar j - conf)
        if j < from + conf + 1 { continue; }
        let pb = j - conf;
        let prev = piv.last().copied();
        let lo_bound = prev.map_or(from, |q| q.0 + 1);
        let after_ok_hi = (pb + 1..=j).all(|k| c[k] < c[pb]);
        let after_ok_lo = (pb + 1..=j).all(|k| c[k] > c[pb]);
        let is_hi = after_ok_hi && (lo_bound..pb).all(|k| c[k] <= c[pb]) && prev.map_or(true, |q| !q.1 || c[pb] > c[q.0]);
        let is_lo = !is_hi && after_ok_lo && (lo_bound..pb).all(|k| c[k] >= c[pb]) && prev.map_or(true, |q| q.1 || c[pb] < c[q.0]);
        if !(is_hi || is_lo) { continue; }
        if prev.map_or(false, |q| q.1 == is_hi) { piv.pop(); }
        piv.push((pb, is_hi));
        ord = None;
        let m = piv.len();
        if m < 4 || pos.is_some() { continue; }
        let (z, a, b, cc) = (piv[m - 4], piv[m - 3], piv[m - 2], piv[m - 1]);
        if cc.0 - b.0 + 1 < minsw { continue; }
        let (cz, ca, cb, ccl) = (c[z.0], c[a.0], c[b.0], c[cc.0]);
        let n = b.0 - a.0;
        let bearish = cc.1 && ccl < ca && cb < cz && ca > cb;
        let bullish = !cc.1 && ccl > ca && cb > cz && cb > ca;
        if !(bearish || bullish) { continue; }
        let d = if bearish { -1. } else { 1. };
        let expiry = cc.0 + n;
        if j + 1 >= expiry { continue; }
        let trig = ccl - (ccl - cb) / 2.;
        let tgt = if bearish { ccl - (ca - cb) } else { ccl + (cb - ca) };
        let stop = if bearish { h[cc.0] } else { l[cc.0] };
        ord = Some(Ord { d, trig, stop, expiry, sig: j, tgt, b: cb });
    }
    if let Some(q) = pos { out.push(mk(q.d, q.e, q.ep, "open", to, c[to], "open", true, q.sig)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unknown_id_is_refused() {
        let r: Vec<crate::Row> = (0..40).map(|i| crate::Row { ticker: "X".into(), date: format!("{:05}", i), open: 100., high: 101., low: 99., close: 100., volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        assert!(run("jcast_x", &x, 0, 30, &Params::new()).is_none());
    }
}
