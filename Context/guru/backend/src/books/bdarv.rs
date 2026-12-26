//! Steve Burns, 'How I Made Money Using the Nicolas Darvas System, Which Made Him $2,000,000 in the Stock Market' (mobi, 2011; research share), Chapter 9 'Rules'
//! (page unit 15 of the 19 in the extracted text) with Chapter 3 and the risk chapter (p.12): the Darvas box breakout in a stock at its 52-week and all-time high, a buy
//! stop one cent over the box top, the stop one cent under the breakout point, trailed behind each new box, a 10 percent maximum stop and no more than 20 percent of the
//! profit given back. Book id `bdarv`. Lane K4 (catalogue 14 Dec 2026, D080666, reopened by LEAD AUDIT 3). Independent reference authors/catalog-1214/k4/bdarv_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "bdarv";
const ID: &str = "bdarv_box";

const NOTE: &str = "44 in 100 of this card's trades depend on the order of prices inside one day, which daily bars do not show (34 to 55 on AAPL, MSFT, IBM and RELIANCE, no trade on KO; measured 26 Dec 2026, R4 #967). [4 card-specific unstated choices (R4 #339)] The book prints (Chapter 9 Rules, p.15 of the text): (1) stocks 'trading very close to their 52-week highs'; (2) the 52-week high at least double the 52-week low; (3) the 52-week high is also the all-time high; (4) the price box (52-week high $95, two-week low $90: box $90/$95); (5) volume above the past (last month's) average at the breakout, 'if it breaks through that new high on lower than average volume this is a danger sign and not a Darvas stock'; (6) 'you would set a buy stop at $95.01' and, once filled, 'a stop loss at the point of the breakout ... $94.99'; a box is 'three days of resisting a new high or three days of finding support at a new low'; (7) 'reset and trail your loss behind it ... If a stock then enters a $104-$109 box your stop loss will be below the bottom of the last box at $102.99' (the previous box top less 0.01); (9) a maximum stop of 10 percent and 'not giving back more than 20% in profits'. The book's own choice of the first breakout (not the second-book three-day or third-book retracement variants) is used. Choices: (1) units: 52 weeks = 252 bars, last month = 21 bars, 'very close to the 52-week high' = the prior close within 5 percent of it (the book's box $90/$95 is 5.3 percent wide), all-time high = the whole series held; (2) order mechanics: after each close with no position and all four tests true, a day buy stop at the 52-week high (of the bars before today) plus 0.01, filled at the open if the open is above it and otherwise at the trigger; the volume test uses the breakout bar's full volume, known only at its close, so a breakout bar that closes with volume at or below the 21-bar average is closed at that close (reason 'volume danger sign'); the stop is first active on the bar after the entry bar; every stop update takes effect on the next bar; a bar opening at or under the stop exits at its open (the book's gap case); (3) box top = a high not exceeded by the next 3 bars' highs; when a later bar's high exceeds a confirmed box top the stop is raised to that top less 0.01 (never lowered); (4) the 20 percent give-back is of the open profit measured from the highest high since entry (stop = peak - 0.2 x (peak - entry)); the 10 percent maximum stop is 10 percent under the entry price; the stop in force is the highest of the three. The box bottom (two-week low) names the box but triggers nothing; the optional swing-trade buy near the bottom of the box is not coded; the book prints no trade list or performance figures, so there is nothing to compare against. A real stock is required (the volume test and the all-time-high test need the stock's own series).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Burns' Darvas rules: 52-week-high box breakout buy stop, breakout-point stop trailed by box, 10% maximum stop, 20% give-back limit", group: "Burns · How I Made Money Using the Nicolas Darvas System", session: 0,
        dir: "Long", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Identify stocks trading very close to their 52-week highs\"; the 52-week high at least double the 52-week low; the 52-week high is also the stock's all-time high (Chapter 9 Rules 1-3)",
            "E|\"you would set a buy stop at $95.01\" (one cent over the box top = the 52-week high); the breakout must come on above-average volume, \"on lower than average volume - this is a danger sign and not a Darvas stock\" (Rules 4-6)",
            "X|\"set a stop loss at the point of the breakout; your stop would be placed at $94.99\"; trailed \"below the bottom of the last box at $102.99\"; a maximum stop of 10% and \"not giving back more than 20% in profits\" (Rules 6, 7, 9). The stop works from the day after entry."],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("bdarv_box", "Darvas box breakout (Burns)", "52-week-high breakout")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![
        p("yr", "Bars in 52 weeks (printed 52 weeks)", 252., 20., 520., 1.),
        p("vol", "Bars in the volume average (printed last month)", 21., 5., 63., 1.),
        p("near", "Prior close within % of the 52-week high (unstated, box 90/95)", 5., 0.5, 25., 0.5),
        p("tick", "Buy stop over the box top / stop under it (printed 0.01)", 0.01, 0., 1., 0.01),
        p("maxstop", "Maximum stop % (printed 10)", 10., 1., 50., 1.),
        p("giveback", "Profit give-back limit % (printed 20)", 20., 1., 100., 1.),
        p("box", "Days a high must stand to be a box top (printed 3)", 3., 1., 10., 1.),
    ])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    if from >= to || to >= x.r.len() || !x.has_volume { return Some(Vec::new()); }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let yr = g("yr", 252.).round().max(5.) as usize;
    let vn = g("vol", 21.).round().max(2.) as usize;
    let (near, tick) = (g("near", 5.) / 100., g("tick", 0.01));
    let (maxstop, gb) = (g("maxstop", 10.) / 100., g("giveback", 20.) / 100.);
    let bx = g("box", 3.).round().max(1.) as usize;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let v: Vec<f64> = x.r.iter().map(|r| r.volume.filter(|q| *q > 0.).unwrap_or(f64::NAN)).collect();
    let mut out = Vec::new();
    let n = x.r.len();
    // running all-time high of the bars before t (inclusive of t-1)
    let mut ath = vec![f64::NEG_INFINITY; n + 1];
    for i in 0..n { ath[i + 1] = ath[i].max(h[i]); }
    let mut t = from.max(yr + 1);
    // position state
    while t <= to {
        // flat: place the day order from the close of t-1
        let (a, b) = (t - yr, t - 1);
        let hi = (a..=b).map(|i| h[i]).fold(f64::NEG_INFINITY, f64::max);
        let lo = (a..=b).map(|i| l[i]).fold(f64::INFINITY, f64::min);
        let setup = hi >= 2. * lo && ath[t] <= hi + 1e-12 && c[t - 1] >= hi * (1. - near);
        if !setup { t += 1; continue; }
        let trig = hi + tick;
        if h[t] < trig { t += 1; continue; }
        let ep = if o[t] > trig { o[t] } else { trig };
        let vavg = { let w = &v[t - vn..t]; if w.iter().any(|q| q.is_nan()) { f64::NAN } else { w.iter().sum::<f64>() / vn as f64 } };
        if !(vavg.is_finite() && v[t].is_finite()) { t += 1; continue; }
        let mut exit: Option<(usize, f64, &str)> = None;
        if v[t] <= vavg { exit = Some((t, c[t], "volume danger sign")); }
        // stop state
        let mut peak = h[t];
        let mut stop = (hi - tick).max(ep * (1. - maxstop));
        let mut tops: Vec<(usize, f64)> = Vec::new(); // confirmed box tops (confirm index, level)
        let mut j = t + 1;
        while exit.is_none() && j <= to {
            // stop test with the stop set from bar j-1
            let gstop = if peak > ep { peak - gb * (peak - ep) } else { f64::NEG_INFINITY };
            let s = stop.max(gstop);
            if o[j] <= s { exit = Some((j, o[j], "stop at open")); break; }
            if l[j] <= s { exit = Some((j, s, "stop")); break; }
            // end of bar j: update
            for &(_, tp) in &tops { if h[j] > tp { stop = stop.max(tp - tick); } }
            if h[j] > peak { peak = h[j]; }
            // a box top: the high of bar j-bx is a top if none of the next bx bars exceeded it
            if j >= t + bx {
                let k = j - bx;
                if k >= t && (k + 1..=j).all(|q| h[q] < h[k]) && !tops.iter().any(|&(_, tp)| tp == h[k]) { tops.push((j, h[k])); }
            }
            j += 1;
        }
        let (xi, xp, why) = match exit { Some(e) => e, None => (to, c[to], "open") };
        let open = why == "open";
        out.push(Trade { dir: 1., legs: vec![Leg { i: t, px: ep, w: 1. }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: "stop", signal_i: t - 1, open, exits: vec![] });
        if open { break; }
        t = xi + 1;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bdarv_runs_and_orders() {
        let r = super::super::sctraub::tests::bars(900);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        for w in t.windows(2) { assert!(w[1].legs[0].i > w[0].exit_i); }
        for q in &t { assert!(q.exit_i >= q.legs[0].i); }
    }
}
