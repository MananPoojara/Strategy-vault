//! Kobewka, "60 Minute Trader" (68-71 pp.; "The Open Trade", pdf pp.46-55, 57, 70) (catalogue row D057782). Book id `kbwmt`.
//! CODED AND WITHHELD (R4 #487b, #175, K3 17 Dec 2026): the Open Trade on the 1-minute bars of SPY, with the book's own equivalence S&P 1 point = Dow 10 points (p.42) and the Dow points scaled by price. Was held for lack of INDU and YM minutes.
use crate::connors::{claim, Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, Bar1};

pub const BOOK: &str = "kbwmt";
const ID: &str = "kbwmt_open_trade";
const WHY: &str = "withheld (R4 #175, #487b): the rule is coded on SPY 1-minute bars (6 and 17 Dow points = 0.06 and 0.17 percent of the price, the book's S&P 1 = Dow 10 equivalence) and checked against an independent reference, but 1944 of 5130 SPY trades (37.9 percent) turn on a minute that reaches both the 6-point target and the stop without opening through one, which is above the 5 percent limit, so which came first would be a convention, not the data, and no result is published";
const NOTE: &str = "[Declared adaptation (R4 #340/#380), 4 counted readings (#339)] Printed (pp.52-55, 57, 70): from 9:30 EST watch the first leg of the open and trade the other way (first move down = buy, up = sell); the ADX (10,4 on the INDU cash chart, 10,8 on the YM chart) must have risen above 20 and the trade is entered as soon as it turns down, with the Williams %R (period 10) in the buying range -80 to -100 (selling range 0 to -20) within the last two minutes; exit at a fixed six-point profit target on a limit order or when the Williams %R reaches the opposite end of the range, with an absolute maximum stop of 17 points; at most about an hour in the market (p.52); an optional rule closes a trade that is not in profit after 6 minutes on the first candle against it (not coded, it is optional); cautions about weekends, holidays and news are discretionary (not coded). The book gives the equivalence S&P 1 point = Dow 10 points (p.42), so the 6 and 17 Dow points are 0.6 and 1.7 S&P points; they are then scaled by price (#380): a Dow point is 1 / 10000 of the price (the Dow near 10000 in the book's 2004 charts, parameter dow_level), so the target is 0.06 percent and the stop 0.17 percent of the entry. Counted readings (recounted after REV-1217e: honestly 5 to 6, which is another reason the card is not live; the list below is the four first coded and the two the reviewer adds are (5) which printed exit applies, coded as both and the first reached, and (6) the 6-minute optional rule left out): (1) the first leg = the direction of the first 1-minute bar of the session (close against open; no trade when it is flat); (2) the ADX 10,8 and its turn: Wilder smoothing, DI period 10 and an 8-bar smoothing of DX (the 4 and 8 are the book's settings for two charts, 8 is used, the single-input ADX of p.25), counted from the session open, turns down = the ADX below its previous value that was above 20; (3) the Dow points scaled by price at 10000; (4) the session: one trade a day, entries up to the 60th minute and a trade still open at the close of the 60th minute is closed there (the book says a maximum of one hour). Both printed exits are coded and the first one that is reached ends the trade (the book offers them as alternatives). Conventions: entry at the close of the minute that gives the signal (fill on touch, #404), target and stop fill at their level or at the minute's open when it opens through them, a minute that reaches both is a stop (flagged as an ambiguous minute), the Williams exit is at the close of the minute that reaches the opposite zone, the Williams %R of period 10 is (highest high of 10 minutes - close) / (highest high - lowest low) x -100 over the session's minutes. The book prints chart examples and no trade list; nothing is compared. No costs. WITHHELD: the card was run and checked against an independent Python reference (kbwmt_ref.py, 0 mismatches over every trade, SPY 5130 trades and SPX 4030) and then withheld because 37.9 percent of the SPY trades (14.0 percent of SPX) turn on a minute that reaches both the target and the stop, over the 5 percent limit (R4 #175); `run` returns None and nothing of its result is published.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Kobewka Open Trade: fade the first leg of the open on the ADX turn with Williams %R at an end of its range, 6 point target, 17 point stop", group: "Day trading systems", session: 0,
        dir: "Long/Short", status: Status::NotTestable(WHY), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|The first leg of the open is the opposite of the trade: down first = buy, up first = sell (p.52)",
            "E|Enter as soon as the ADX (above 20) turns down with the Williams %R (10) at -80 to -100 (buy) or 0 to -20 (sell) in the last two minutes (pp.53-54)",
            "X|6 point target or the Williams %R at the opposite end of the range; 17 point maximum stop; out after about an hour (pp.52-55, 57)",
        ],
        notes: NOTE, claim: claim("chart examples only", "n/a", "no trade list", "intraday", "INDU and YM, 2004") }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("kbwmt", "Kobewka Open Trade", "ADX turn and Williams %R")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![
        ParamDef { key: "dow_level", label: "Dow level the points are quoted at (10000) [labelled]", def: 10000., min: 1000., max: 50000., step: 500. },
        ParamDef { key: "target_pts", label: "Target, Dow points (6)", def: 6., min: 1., max: 30., step: 1. },
        ParamDef { key: "stop_pts", label: "Stop, Dow points (17)", def: 17., min: 3., max: 60., step: 1. },
    ])
}

/// ADX (di_n, adx_n) per bar with Wilder smoothing from the first bar of the session; NaN until defined.
#[allow(dead_code)]
pub fn adx(b: &[&Bar1], di_n: usize, adx_n: usize) -> Vec<f64> {
    let len = b.len();
    let mut out = vec![f64::NAN; len];
    if len <= di_n + adx_n { return out; }
    let (mut tr_s, mut p_s, mut m_s) = (0.0, 0.0, 0.0);
    let mut dx: Vec<f64> = vec![f64::NAN; len];
    for k in 1..len {
        let (up, dn) = (b[k].h - b[k - 1].h, b[k - 1].l - b[k].l);
        let tr = (b[k].h - b[k].l).max((b[k].h - b[k - 1].c).abs()).max((b[k].l - b[k - 1].c).abs());
        let (p, m) = (if crate::connors::dm_gt(up, dn, b[k].h) && up > 0. { up } else { 0. }, if crate::connors::dm_gt(dn, up, b[k].h) && dn > 0. { dn } else { 0. });
        if k <= di_n { tr_s += tr; p_s += p; m_s += m; } else { tr_s += tr - tr_s / di_n as f64; p_s += p - p_s / di_n as f64; m_s += m - m_s / di_n as f64; }
        if k >= di_n && tr_s > 0. {
            let (pi, mi) = (100. * p_s / tr_s, 100. * m_s / tr_s);
            dx[k] = if pi + mi > 0. { 100. * (pi - mi).abs() / (pi + mi) } else { 0. };
        }
    }
    let first = di_n + adx_n - 1;
    if first >= len || dx[di_n..=first].iter().any(|v| !v.is_finite()) { return out; }
    out[first] = dx[di_n..=first].iter().sum::<f64>() / adx_n as f64;
    for k in first + 1..len { out[k] = if dx[k].is_finite() { (out[k - 1] * (adx_n as f64 - 1.) + dx[k]) / adx_n as f64 } else { f64::NAN }; }
    out
}
/// Williams %R (n) per bar over the session's minutes: -100 x (highest high - close) / (highest high - lowest low); NaN before n bars or on a flat window.
#[allow(dead_code)]
pub fn willr(b: &[&Bar1], n: usize) -> Vec<f64> {
    (0..b.len()).map(|k| {
        if k + 1 < n { return f64::NAN; }
        let w = &b[k + 1 - n..=k];
        let (hh, ll) = (w.iter().map(|z| z.h).fold(f64::MIN, f64::max), w.iter().map(|z| z.l).fold(f64::MAX, f64::min));
        if hh > ll { -100. * (hh - b[k].c) / (hh - ll) } else { f64::NAN }
    }).collect()
}

/// One session: at most one trade. (dir, entry index, entry px, exit index, exit px, why, ambiguous).
#[allow(dead_code)]
pub fn session(b: &[&Bar1], dow: f64, tgt_pts: f64, stop_pts: f64) -> Option<(f64, usize, f64, usize, f64, &'static str, bool)> {
    let len = b.len();
    if len < 60 { return None; }
    let lead = b[0].c - b[0].o;
    if lead == 0. { return None; }
    let d = if lead < 0. { 1.0 } else { -1.0 }; // first leg down = buy
    let (a, w) = (adx(b, 10, 8), willr(b, 10));
    let zone = |k: usize| if d > 0. { w[k] <= -80. } else { w[k] >= -20. };
    for k in 1..60 {
        if !(a[k].is_finite() && a[k - 1].is_finite() && a[k] < a[k - 1] && a[k - 1] > 20.) { continue; }
        if !(zone(k) || (w[k - 1].is_finite() && zone(k - 1))) || !w[k].is_finite() && !w[k - 1].is_finite() { continue; }
        let ep = b[k].c;
        let (tgt, stop) = (ep + d * ep * tgt_pts / 10. / dow, ep - d * ep * stop_pts / 10. / dow);
        for j in k + 1..len {
            let y = b[j];
            let (os, ot) = if d > 0. { (y.o <= stop, y.o >= tgt) } else { (y.o >= stop, y.o <= tgt) };
            let (hs, ht) = if d > 0. { (y.l <= stop, y.h >= tgt) } else { (y.h >= stop, y.l <= tgt) };
            if os { return Some((d, k, ep, j, y.o, "stop", false)); }
            if ot { return Some((d, k, ep, j, y.o, "target", false)); }
            if hs { return Some((d, k, ep, j, stop, "stop", ht)); }
            if ht { return Some((d, k, ep, j, tgt, "target", false)); }
            let opp = if d > 0. { w[j].is_finite() && w[j] >= -20. } else { w[j].is_finite() && w[j] <= -80. };
            if opp { return Some((d, k, ep, j, y.c, "Williams %R at the opposite end", false)); }
            if j >= 59 { return Some((d, k, ep, j, y.c, "one hour", false)); }
        }
        return Some((d, k, ep, len - 1, b[len - 1].c, "square-off", false));
    }
    None
}

pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None } // withheld, see WHY
#[allow(dead_code)]
fn run_coded(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || to >= x.c.len() || from > to { return None; }
    if x.minutes.is_none() { return Some(vec![]); }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (dow, tp, sp) = (g("dow_level"), g("target_pts"), g("stop_pts"));
    let mut out = vec![];
    for i in from..=to {
        let Some(m) = crate::intraday_w2b::day(x, i) else { continue };
        let open = crate::intraday::session_open(&x.r[i].ticker, &x.r[i].date);
        let bars: Vec<&Bar1> = m.iter().filter(|z| z.m >= open).collect();
        if let Some((d, _, ep, _, xp, why, amb)) = session(&bars, dow, tp, sp) {
            let mut z = day_trade(d, i, ep, i, xp, why, "close", false);
            if amb { z.reason.push_str(super::as51ts::AMB); }
            out.push(z);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn b(m: u16, o: f64, h: f64, l: f64, c: f64) -> Bar1 { Bar1 { m, o, h, l, c } }
    #[test]
    fn williams_and_adx_basics() {
        let v: Vec<Bar1> = (0..40).map(|i| b(570 + i, 100.0 + i as f64, 101.0 + i as f64, 99.5 + i as f64, 100.5 + i as f64)).collect();
        let r: Vec<&Bar1> = v.iter().collect();
        let w = willr(&r, 10);
        assert!(w[8].is_nan() && w[9].is_finite() && w[9] <= 0. && w[9] >= -100.);
        let a = adx(&r, 10, 8);
        assert!(a[16].is_nan() && a[17].is_finite() && a[39] > 90., "{:?}", &a[15..20]); // a steady trend gives a high ADX
    }
    #[test]
    fn catalogue_is_withheld_and_owned() {
        for s in &super::catalogue() {
            assert!(s.id.starts_with("kbwmt_") && s.book == super::BOOK && matches!(s.status, crate::connors::Status::NotTestable(_)));
            assert!(super::family_of(s.id).is_some() && super::params(s.id).is_some());
        }
    }
}
