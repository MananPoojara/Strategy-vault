//! Thomas K. Carr, "Trend Trading for a Living" (McGraw-Hill 2008; book id `carrbs`, catalogue row D013527), Chapter 9 "The Blue Sky Breakout" (printed p.176-180) with
//! Chapter 11 "Entries and Exits" (p.227-237): the closing price makes a new high after a pivot high set within the past 20 trading days (a high followed by 5 to 20 bars of sell-off or
//! sideways), no higher close in the past three months, the close at most 3.0 times the 52-week low, the highest on-balance volume in three months, a white candle; entry on a stop
//! order above the previous day's high (a gap above it: a limit order at that price, a scratch if never filled, p.228); stop 2 x ATR(14) and target 3 x ATR (p.233, p.236), or the
//! trailing close stop (p.237). Lane K6 (16 Dec 2026). Reference authors/conv-1214/K6/carrbs_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "carrbs";
const ID: &str = "carrbs_bluesky";

const NOTE: &str = "[Declared adaptation (R4 #340) + 4 counted unstated choices (#339/#400)] The book prints the five parameters (p.176-178), the entry order (p.228), the 2 x ATR stop and the 3 x ATR target with a worked example (RIMM entry 96.00, ATR 3.25: stop 89.50, target 105.75, p.233 and p.236) and the trailing close stop (p.237, 'the way I normally use'), but no trade list or result for the setup (only chart examples AAPL and CREE, Figures 9.8-9.9), so nothing is compared (R4 #368). Run on US stocks (S&P 500 basket). The 52-week low is the lowest low of 260 sessions, as in the book's own scan (p.178). Printed periods, not choices (R4 #479): the book prints \"three months\", read as 63 sessions (a labelled unit reading at the standard rate; the book's own OBV scan uses 60 days), and the 260-session 52-week low is printed (p.178); 'no higher closing price high' and 'the highest OBV reading' are read as written, a tie with the prior high is allowed (>=); OBV = running sum of volume signed by the close change (the standard built-in, labelled, not counted). (1) The pivot high (the first parameter, which the book says 'cannot be screened for') is read as a session j 6 to 20 bars before the signal bar whose close is a new high over the prior three months and is not exceeded by any close between j and the signal bar, so there are 5 to 19 consolidation bars. (2) The printed stop-order offset of $0.02 or $0.05 above the previous high is read as 0.1% of that high (a scaled adaptation, a fixed amount per share is not the book's for split-adjusted prices); the order is for the day after the signal: a stop order if the open is at or below that price, a limit order at that price if the open is above it (filled only if the day trades down to it); an unfilled order is a scratch. (3) ATR = the simple average of the true range of the 14 sessions ending on the signal bar (the book: 'default periodicity 14'), fixed at entry; the stop and target are measured from the entry price, and a setup whose 2 x ATR is more than 8% of the entry price is skipped (p.233: 'too volatile for a swing trade ... not entered at all'). (4) Within the entry bar the stop is assumed hit first if the bar's low is at or below it (worst case, the order of high and low is unknown), and in later bars the stop is tested before the target; a gap beyond the stop or target fills at the open. The default exit is the printed ATR pair; trail = 1 is the labelled option: no target, the stop follows each new close at 2 x ATR below it (never lowered). One position per stock at a time; a position still open at the end is marked at the last close.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Carr Blue Sky Breakout: new closing high after a pivot, OBV high, within 3x the 52-week low, white candle; buy stop above the previous high, 2 ATR stop, 3 ATR target", group: "Trend Trading for a Living · Chapter 9", dir: "Long", status: Status::Live,
        needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
            "F|\"the closing price of the stock must register a new high following a previous new pivot high set within the past 20 trading days\" (a pivot high is a high followed by a sell-off or sideways consolidation of at least five bars, not more than 20); \"no higher closing price high should be recorded in at least the past three months\" (p.176-177)",
            "F|\"the new closing high cannot have run too far above the 52-week low\": close divided by the 52-week low not more than 3.0; \"the highest OBV reading seen in at least the past three months\"; \"the candle on the day of the breakout must be a green or white candle (close higher than the open)\" (p.177-178)",
            "E|\"enter the trade on a stop order set at either $0.02 ... or $0.05 above the intraday high of the previous trading day\"; \"if the stock gaps up above this buy point, then set a limit order for that price ... if it never hits this buy price, then consider the trade a scratch\" (p.228)",
            "X|stop \"double the ATR value\" (14 periods, p.233), profit target ATR x 3 \"assuming you set your stop at 2*ATR\" (p.236); or the trailing stop moved \"on a closing basis\" (p.237)",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("carrbs_bluesky", "Blue sky breakout (Carr)", "New closing high, OBV high, ATR stop and target")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![
        p("months", "Sessions in three months (printed 'at least the past three months')", 63., 20., 130., 1.),
        p("offset", "Buy-stop offset above the previous high, % (the book's $0.02/$0.05 scaled)", 0.1, 0., 2., 0.05),
        p("atrn", "ATR sessions (printed default 14)", 14., 5., 40., 1.),
        p("stopx", "Stop distance in ATR (printed 2)", 2., 0.5, 6., 0.5),
        p("tgtx", "Target distance in ATR (printed 3)", 3., 0.5, 10., 0.5),
        p("trail", "0 = ATR stop and target; 1 = no target, stop trailed on closes (printed alternative)", 0., 0., 1., 1.),
    ])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    if from >= to || to >= x.r.len() || !x.has_volume { return Some(Vec::new()); }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let m = g("months", 63.).round().max(10.) as usize;
    let off = g("offset", 0.1) / 100.;
    let an = g("atrn", 14.).round().max(2.) as usize;
    let (sx, tx) = (g("stopx", 2.), g("tgtx", 3.));
    let trail = g("trail", 0.) >= 0.5;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let n = c.len();
    let vol: Vec<f64> = x.r.iter().map(|r| r.volume.filter(|q| q.is_finite() && *q >= 0.).unwrap_or(0.)).collect();
    let mut obv = vec![0.0f64; n];
    for i in 1..n { obv[i] = obv[i - 1] + if c[i] > c[i - 1] { vol[i] } else if c[i] < c[i - 1] { -vol[i] } else { 0. }; }
    let tr = |i: usize| (h[i] - l[i]).max((h[i] - c[i - 1]).abs()).max((l[i] - c[i - 1]).abs());
    let mut out = Vec::new();
    let mut t = from.max(260).max(m + 21);
    while t < to {
        let hi_prior = c[t - m..t].iter().cloned().fold(f64::MIN, f64::max);
        let ok = c[t] >= hi_prior && c[t] > o[t]
            && obv[t] >= obv[t - m..t].iter().cloned().fold(f64::MIN, f64::max)
            && c[t] <= 3. * l[t - 259..=t].iter().cloned().fold(f64::MAX, f64::min)
            && (t - 20..=t - 6).any(|j| c[j] >= c[j - m..j].iter().cloned().fold(f64::MIN, f64::max) && c[j + 1..t].iter().all(|&q| q <= c[j]));
        if !ok { t += 1; continue; }
        let e = t + 1;
        let buy = h[t] * (1. + off);
        let atr = (t + 1 - an..=t).map(tr).sum::<f64>() / an as f64;
        let (kind, fill) = if o[e] > buy { if l[e] <= buy { ("limit", buy) } else { t += 1; continue; } } else if h[e] >= buy { ("stop", buy) } else { t += 1; continue; };
        if sx * atr > 0.08 * fill { t += 1; continue; }
        let (mut stop, target) = (fill - sx * atr, fill + tx * atr);
        let mut exit: Option<(usize, f64, &str)> = None;
        let mut k = e;
        while exit.is_none() && k <= to {
            if k == e {
                if l[k] <= stop { exit = Some((k, stop, "stop")); }
                else if !trail && h[k] >= target { exit = Some((k, target, "target")); }
            } else if o[k] <= stop { exit = Some((k, o[k], "stop at open")); }
            else if l[k] <= stop { exit = Some((k, stop, "stop")); }
            else if !trail && o[k] >= target { exit = Some((k, o[k], "target at open")); }
            else if !trail && h[k] >= target { exit = Some((k, target, "target")); }
            if exit.is_none() { if trail { stop = stop.max(c[k] - sx * atr); } k += 1; }
        }
        let (xi, xp, why) = match exit { Some(v) => v, None => (to, c[to], "open") };
        let open = why == "open";
        out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: fill, w: 1. }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: kind, signal_i: t, open, exits: vec![] });
        if open { break; }
        t = xi + 1;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn setup() -> Vec<crate::Row> {
        let mut r = super::super::sctraub::tests::bars(320);
        for (i, b) in r.iter_mut().enumerate() { let c = 100. - 0.001 * i as f64; b.open = c - 0.1; b.high = c + 1.; b.low = c - 1.; b.close = c; b.volume = Some(1.); } // a slow decline: no ties with an old high
        let set = |b: &mut crate::Row, o: f64, h: f64, l: f64, c: f64, v: f64| { b.open = o; b.high = h; b.low = l; b.close = c; b.volume = Some(v); };
        set(&mut r[300], 100., 104., 100., 103., 5000.); // pivot high
        for k in 301..310 { set(&mut r[k], 101., 102., 100.5, 101., 1.); } // nine bars of consolidation
        set(&mut r[310], 101., 106., 101., 105., 9000.); // new closing high, highest OBV, white candle
        set(&mut r[311], 106.2, 107., 105., 106.5, 1000.); // gaps above the buy point 106.106, trades down to it
        set(&mut r[312], 106.5, 114., 106., 113., 1000.); // reaches the 3 x ATR target
        r
    }
    #[test]
    fn carrbs_blue_sky_gap_limit_entry_and_atr_target() {
        let r = setup();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1, "{t:?}");
        assert_eq!((t[0].legs[0].i, t[0].signal_i, t[0].entry_kind), (311, 310, "limit"));
        assert!((t[0].legs[0].px - 106. * 1.001).abs() < 1e-9);
        let atr = (297..=310).map(|i| (x.h[i] - x.l[i]).max((x.h[i] - x.c[i - 1]).abs()).max((x.l[i] - x.c[i - 1]).abs())).sum::<f64>() / 14.;
        assert_eq!(t[0].reason, "target");
        assert!((t[0].exit_px - (106. * 1.001 + 3. * atr)).abs() < 1e-9);
        // a black candle on the breakout day gives no setup
        let mut r2 = setup(); r2[310].open = 106.; r2[310].close = 105.5; r2[310].high = 107.;
        let x2 = Ctx::new(&r2, &r2, &[]);
        assert!(run(ID, &x2, 0, r2.len() - 1, &Params::new()).unwrap().is_empty());
    }
    #[test]
    fn carrbs_runs_and_orders() {
        let r = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        for w in t.windows(2) { assert!(w[1].legs[0].i > w[0].exit_i); }
        for q in &t { assert!(q.exit_i >= q.legs[0].i && q.dir == 1.); }
    }
}
