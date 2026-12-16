//! Alan S. Farley, "The Master Swing Trader Toolkit: The Market Survival Guide" (McGraw-Hill, 2010; research share Jitin/#Manan/Book Record/unzipped/Share/Swing Trading Collection ... /The Master
//! Swing Trader Toolkit (2010).pdf, catalogue row D080804). Book id `fmstk`. Strategy "First Hour Range Breaks", Ch.6 Survivalist Trading Strategies (printed p.147-148, pdf p.168-169): the range is the high and
//! low of the first hour; buy a few cents above the range high (sell short a few cents under the low) at any time later in the session; stop 15% to 20% of the range height under the high (above the low);
//! target = the last major swing of the last two days of 15-minute bars in that direction, else a tight trailing stop and out at the close; skip the trade unless the profit is at least three times the risk;
//! skip stocks that are already trending (no swings in both directions in the first hour). Lane K3 (16 Dec 2026). Independent reference authors/conv-1123/K3/fmstk_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, session_open, Bar1};

pub const BOOK: &str = "fmstk";
const ID: &str = "fmstk_fhrb";

const NOTE: &str = "[HELD: honest count 6, see the status text (#339/#400/#468 a). Original 4:] The book prints the range (first hour), the entry (a few cents beyond it, any time later), the stop (15% to 20% of the range height behind the range edge: 20% is run, the printed 15% is reachable with sf), the target (the last major swing of the last two days of 15-minute bars in the trade direction), the 3:1 reward/risk test and the 'already trending' exclusion; it prints no test results. (1) 'A few cents' is 3 cents beyond the range edge (buf). (2) 'Last major swing' = the most recent 15-minute bar of the two previous sessions whose high (low) is above (below) the highs (lows) of the two bars on each side; it is the target only if it lies beyond the entry, and the 3:1 test then applies; with no such swing the trade is taken with the tight trailing stop. (3) 'Tight trailing stop' = half the initial risk (entry minus stop) behind the best price since entry (tr), checked from the minute after entry, otherwise out at the last minute's close. (4) 'Already trending' = the first hour (09:30-10:30, twelve 5-minute bars) has no 5-minute swing high or no 5-minute swing low (a bar whose high/low is beyond both neighbours); such days are skipped. One trade a day, a buy-stop or sell-stop at range edge + 3 cents filled at the level or the minute's open when it opened through; the first side touched is taken, both in one minute = no trade; a stop and a target in one minute = the stop. US ETF minute bars (SPY) only, a declared ETF application of the book's liquid stocks and ETFs (R4 #340); no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "First Hour Range Breaks: stop-entry beyond the first-hour range, stop 20% of range height, swing target (3:1 test)", group: "Survivalist Trading Strategies", session: 0,
        dir: "Long/Short", status: Status::NotTestable("Held (REV-1216b, R4 #339/#468 a): the card is coded and checked, but the printed rule leaves at least 6 details unstated and each needs an invented value: (1) 'a few cents' = 3 cents; (2) 'the last major swing' = a 2-bar fractal on 15-minute bars; (3) 'a tight trailing stop' = 0.5 x the initial risk; (4) 'already trending / not swinging back and forth' = no 5-minute swing high or no 5-minute swing low in the first hour; (5) 'the last two days' = the two previous sessions (a same-day swing would be a different rule); (6) the swing-target trades are also flat at the close, which the book states only for the trailing case. Also chosen: 20% inside the printed 15-20%, one trade a day, first side touched. Code kept in books/fmstk.rs for release review; page 147-148."), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Calculate the height of the first hour range\"; the range is the high and low of the first hour (09:30-10:30); stocks already trending at the end of the first hour and not swinging back and forth should not be traded (p.147-148)",
            "E|\"Buy when price rallies above the high of the first hour range, or sell short when it falls under the range low. Add a few cents to the upper and lower end of the range\" (p.147)",
            "X|Stop \"15% to 20% under the high for a breakout, or above the low for a breakdown\" of the range height; target = \"the last major swing in that direction\" of the last two days of 15-minute bars, else \"a tight trailing stop and get out at the close\"; take the trade only if the profit is at least three times the risk (p.147-148)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("fmstk", "Farley First Hour Range Breaks", "first-hour range break, swing target")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("buf", "Entry buffer beyond the range, dollars (a few cents: 0.03)", 0.03, 0.01, 0.10, 0.01), p("sf", "Stop as a fraction of the range height (printed 0.15 to 0.20)", 0.20, 0.15, 0.20, 0.025),
              p("rr", "Minimum reward/risk (printed 3)", 3., 1., 5., 0.5), p("tr", "Tight trailing stop as a fraction of the initial risk", 0.5, 0.25, 1., 0.25)])
}

/// (first minute index, last minute index) of the n-minute bars of the session, counted from the open
fn slots(mins: &[Bar1], open: u16, n: u16) -> Vec<(usize, usize)> {
    let mut bars: Vec<(usize, usize)> = Vec::new();
    let mut slot = u16::MAX;
    for (j, b) in mins.iter().enumerate() {
        let s = (b.m - open) / n;
        if s != slot { slot = s; bars.push((j, j)); } else { bars.last_mut().unwrap().1 = j; }
    }
    bars
}
fn hl(mins: &[Bar1], (a, z): (usize, usize)) -> (f64, f64) {
    (mins[a..=z].iter().map(|b| b.h).fold(f64::MIN, f64::max), mins[a..=z].iter().map(|b| b.l).fold(f64::MAX, f64::min))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (buf, sf, rr, tr) = (g("buf", 0.03), g("sf", 0.20), g("rr", 3.), g("tr", 0.5));
    let Some(mm) = x.minutes else { return Some(vec![]) };
    let mut out = Vec::new();
    for i in from.max(2)..=to {
        let (date, ticker) = (&x.r[i].date, &x.r[i].ticker);
        let open = session_open(ticker, date);
        let day = |d: &str| -> Option<Vec<Bar1>> { let v: Vec<Bar1> = mm.day(d)?.into_iter().filter(|b| b.m >= open).collect(); if v.is_empty() { None } else { Some(v) } };
        let Some(mins) = day(date) else { continue };
        let first: Vec<usize> = (0..mins.len()).filter(|&j| mins[j].m < open + 60).collect();
        let Some(&fe) = first.last() else { continue };
        if mins[fe].m < open + 55 { continue; } // the first hour must be complete
        let (hi, lo) = hl(&mins, (0, fe));
        let h = hi - lo;
        if h <= 0. { continue; }
        // trending filter: 5-minute swing high and swing low inside the first hour
        let b5 = slots(&mins[..=fe], open, 5);
        let (mut sh, mut sl) = (false, false);
        for k in 1..b5.len().saturating_sub(1) {
            let (hk, lk) = hl(&mins, b5[k]); let (hp, lp) = hl(&mins, b5[k - 1]); let (hn, ln) = hl(&mins, b5[k + 1]);
            if hk > hp && hk > hn { sh = true; }
            if lk < lp && lk < ln { sl = true; }
        }
        if !(sh && sl) { continue; }
        // 15-minute swing highs/lows of the two previous sessions, oldest first (2-bar fractal inside each session)
        let mut swh: Vec<f64> = Vec::new(); let mut swl: Vec<f64> = Vec::new();
        let mut ok = true;
        for back in [2usize, 1] {
            let Some(pm) = day(&x.r[i - back].date) else { ok = false; break };
            let b15 = slots(&pm, open, 15);
            for k in 2..b15.len().saturating_sub(2) {
                let (hk, lk) = hl(&pm, b15[k]);
                let nb: Vec<(f64, f64)> = [k - 2, k - 1, k + 1, k + 2].iter().map(|&q| hl(&pm, b15[q])).collect();
                if nb.iter().all(|&(a, _)| hk > a) { swh.push(hk); }
                if nb.iter().all(|&(_, b)| lk < b) { swl.push(lk); }
            }
        }
        if !ok { continue; }
        let (up, dn) = (hi + buf, lo - buf);
        // first touch after the first hour
        let mut entry: Option<(usize, f64, f64)> = None; // (minute, dir, fill)
        for j in fe + 1..mins.len() {
            let (bu, bd) = (mins[j].h >= up, mins[j].l <= dn);
            if bu && bd { break; }
            if bu { entry = Some((j, 1., mins[j].o.max(up))); break; }
            if bd { entry = Some((j, -1., mins[j].o.min(dn))); break; }
        }
        let Some((f, dir, ep)) = entry else { continue };
        let stop = if dir > 0. { hi - sf * h } else { lo + sf * h };
        let risk = (ep - stop) * dir;
        if risk <= 0. { continue; }
        let swing = if dir > 0. { swh.last().copied().filter(|&s| s > ep) } else { swl.last().copied().filter(|&s| s < ep) };
        if let Some(t) = swing { if (t - ep) * dir < rr * risk { continue; } }
        let mut best = ep;
        let mut st = stop;
        let mut done: Option<(f64, &str)> = None;
        // the entry minute is tested too (REV-1216b): adverse level first, then the target; inside the entry minute the stop fills at its level
        for (q, b) in mins[f..].iter().enumerate() {
            let em = q == 0;
            let (hs, ht) = if dir > 0. { (b.l <= st, swing.map_or(false, |t| b.h >= t)) } else { (b.h >= st, swing.map_or(false, |t| b.l <= t)) };
            if hs { done = Some((if em { st } else if dir > 0. { b.o.min(st) } else { b.o.max(st) }, "stop")); break; }
            if ht { let t = swing.unwrap(); done = Some((if em { t } else if dir > 0. { b.o.max(t) } else { b.o.min(t) }, "target")); break; }
            if swing.is_none() {
                best = if dir > 0. { best.max(b.h) } else { best.min(b.l) };
                let trail = best - dir * tr * risk;
                if (trail - st) * dir > 0. { st = trail; }
            }
        }
        let (xp, why) = match done { Some((px, w)) => (px, w), None => (mins[mins.len() - 1].c, "day end") };
        out.push(day_trade(dir, i, ep, i, xp, why, "stop", false));
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fmstk_without_minutes_is_empty() {
        let r = super::super::sctraub::tests::bars(300);
        let x = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
    }
}
