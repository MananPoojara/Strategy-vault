//! W. D. Gann, "The W.D. Gann Master Commodities Course" (compiled 2009; book id `gnmcc`; catalogue row D033606), Chapter 2 "Rules for trading in commodities", Rule 1 "Trading on trend line indications only" (printed pp.40-43):
//! the daily Trend Line (swing chart of the daily highs and lows) with a stop 1 cent under the last Trend Line bottom (above the last top for a short), reverse when the stop is caught.
//! Lane K3, 19 Dec 2026. Reference authors/conv-1123/K3/gnmcc/gnmcc_ref.py (written from the printed text).
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "gnmcc";
const ID: &str = "gnmcc_trendline_stop";
const WHY: &str = "Held (R4 #175): after a stop reversal the new stop, 1 cent beyond the last Trend Line top (bottom), is touched on the very same bar on 6.5 percent of the reversals on soybeans (4.4 percent corn, 5.1 percent wheat), and the order of the high and the low inside the bar is unknown, so those trades are ambiguous (above the 5 percent limit); resolving it needs further readings beyond the about 7 counted. No results are published.";
const NOTE: &str = "[HELD, NotTestable; about 7 unstated choices in 4 numbered readings (reading 1 holds three (the turn day as the entry day, the previous day's high or low as the fill, the previous day's high and low as the first top and bottom; the open on a gap is an engine convention, not counted), reading 4 two), over the R4 #339/#400 limit of 4; engine conventions not counted (#493)] Printed (Rule 1, pp.40-43, and 'Chart for the Trend Line Indicator', p.41): the Trend Line moves up each day to the highest price while the market makes higher bottoms and higher tops; 'the first day that the option reverses and makes a lower bottom by 1/4 cent or more, you move the Trend Line down to that bottom' and keeps moving down on lower bottoms; 'the first day that the option records a higher bottom and a higher top, you move the Trend Line up again to the top of that day'; a 'within day' (inside the previous day's range) is not recorded; 'buy ... and place a stop loss order 1 cent under the last Trend Line bottom; then follow up with a stop loss order 1 cent under the last Trend Line bottom and never use any other indication to sell out until the Trend Line breaks 1 cent under the previous Trend Line bottom, where your stop is caught. Then reverse, selling ... and following that down with a stop loss order 1 cent above each Trend Line top until your stop loss order is caught. Then reverse and go long again.' The 1 cent and the 1/4 cent are cents per bushel: the Norgate back-adjusted series is adjusted by additive offsets (checked against the unadjusted series), so the cent amounts are unchanged. Readings: (1) the first entry is on the day the Trend Line turns (higher bottom and higher top), filled at the previous day's high (low for a short), at the open on a gap, the chart starting from the previous day's high and low as the first top and bottom; (2) a day inside the previous day's range is not recorded, even after a prolonged move ('unless after a prolonged decline in a fast-moving market' is discretionary and not used); (3) a day that makes a higher top and a lower bottom moves the line to the high and then to the low, the stop being tested on the levels known before the bar; (4) after a stop reversal the new stop sits 1 cent beyond the last Trend Line top (bottom) and is tested from the next bar, the fill of the stop is at the stop price or the open on a gap. Book comparison: the printed dated examples (Rules for Trading in Soy Beans, Corn, Wheat, Oats and Rye, Sept and Oct 1950) are single contract months of 1950 and the Norgate series start in 1977-78, so none is reproduced; the book's profit claims are book-reported and kept apart from ours. Lane K3.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Gann Master Commodities Course Rule 1: reverse on a stop 1 cent beyond the last Trend Line bottom or top", group: "W.D. Gann Master Commodities Course", session: 0,
        dir: "Long/Short", status: Status::NotTestable(WHY), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"As long as the option is advancing and making higher bottoms and higher tops, the Indicator or Trend Line moves up each day to the highest price ... The first day that the option reverses and makes a lower bottom by 1/4 cent or more, you move the Trend Line down to that bottom ... the first day that the option records a higher bottom and a higher top, you move the Trend Line up again to the top of that day.\" (p.41)",
            "E|\"buy ... and place a stop loss order 1 cent under the last Trend Line bottom\" (Rule 1, p.43)",
            "X|\"until the Trend Line breaks 1 cent under the previous Trend Line bottom, where your stop is caught. Then reverse, selling ... and following that down with a stop loss order 1 cent above each Trend Line top until your stop loss order is caught. Then reverse and go long again.\" (Rule 1, p.43)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("gnmcc_trendline_stop", "Gann commodities Trend Line stop and reverse", "daily Trend Line, 1 cent stop")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("stop", "Stop distance beyond the last Trend Line bottom or top (cents per bushel)", 1., 0.25, 5., 0.25), p("move", "Lower bottom needed to move the Trend Line down (cents)", 0.25, 0., 2., 0.25)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let stop_d = p.get("stop").copied().unwrap_or(1.);
    let mv = p.get("move").copied().unwrap_or(0.25);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mk = |dir: f64, e: usize, px: f64, xi: usize, xp: f64, why: &str, open: bool| Trade { dir, legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: "stop", signal_i: e, open, exits: vec![] };
    let mut out = Vec::new();
    // Trend Line state: 0 undecided, 1 up, -1 down; the running extreme of the current leg and the last recorded bottom and top
    let (mut t, mut leg_hi, mut leg_lo) = (0i8, f64::NAN, f64::NAN);
    let (mut bottom, mut top) = (f64::NAN, f64::NAN);
    let mut pos: Option<(f64, usize, f64)> = None;
    let mut armed_from = from + 1; // a stop set on bar i is tested from bar i + 1
    for i in from + 1..=to {
        if ![o[i], h[i], l[i], c[i], h[i - 1], l[i - 1]].iter().all(|v| v.is_finite()) { continue; }
        // the stop, on levels known before this bar
        if let Some((d, e, ep)) = pos {
            if i >= armed_from {
                let lvl = if d > 0. { bottom - stop_d } else { top + stop_d };
                let hit = bottom.is_finite() && top.is_finite() && if d > 0. { l[i] <= lvl } else { h[i] >= lvl };
                if hit {
                    let px = if d > 0. { if o[i] < lvl { o[i] } else { lvl } } else if o[i] > lvl { o[i] } else { lvl };
                    out.push(mk(d, e, ep, i, px, "stop", false));
                    pos = Some((-d, i, px)); armed_from = i + 1;
                }
            }
        }
        // the Trend Line
        let (hh, ll) = (h[i] > h[i - 1], l[i] < l[i - 1]);
        let mut flip = 0i8;
        match t {
            0 => { if hh && !ll { t = 1; flip = 1; leg_hi = h[i]; leg_lo = l[i - 1]; bottom = l[i - 1]; top = h[i - 1]; } else if ll && !hh { t = -1; flip = -1; leg_lo = l[i]; leg_hi = h[i - 1]; top = h[i - 1]; bottom = l[i - 1]; } }
            1 => {
                if hh { leg_hi = leg_hi.max(h[i]); }
                if l[i] <= l[i - 1] - mv && ll { t = -1; flip = -1; top = leg_hi; leg_lo = l[i]; }
            }
            _ => {
                if ll { leg_lo = leg_lo.min(l[i]); }
                if hh && l[i] > l[i - 1] { t = 1; flip = 1; bottom = leg_lo; leg_hi = h[i]; }
            }
        }
        // the first entry: the day the Trend Line turns, once a bottom and a top are known
        if pos.is_none() && bottom.is_finite() && top.is_finite() {
            if flip == 1 { let px = if o[i] > h[i - 1] { o[i] } else { h[i - 1] }; pos = Some((1., i, px)); armed_from = i + 1; }
            else if flip == -1 { let px = if o[i] < l[i - 1] { o[i] } else { l[i - 1] }; pos = Some((-1., i, px)); armed_from = i + 1; }
        }
    }
    if let Some((d, e, ep)) = pos { if e <= to && !(out.last().map(|q| q.legs[0].i == e).unwrap_or(false)) { out.push(mk(d, e, ep, to, c[to], "open", true)); } }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    fn rows(v: &[(f64, f64)]) -> Vec<crate::Row> { v.iter().enumerate().map(|(i, b)| crate::Row { ticker: "T".into(), date: format!("2020-01-{:02}", i + 1), open: (b.0 + b.1) / 2., high: b.0, low: b.1, close: (b.0 + b.1) / 2., volume: None }).collect() }
    #[test]
    fn a_long_is_stopped_one_cent_under_the_last_trend_line_bottom_and_reverses() {
        // down to 96, up (higher bottom and top: Trend Line up, bottom 96 recorded), then down through 94.5 (95.5 - 1): long stopped at 94.5
        let r = rows(&[(100., 98.), (99., 96.), (98., 95.5), (101., 97.), (103., 99.), (102., 98.), (100., 94.)]);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap();
        assert!(t.iter().any(|q| q.dir > 0. && q.reason == "stop" && (q.exit_px - 94.5).abs() < 1e-9), "{:?}", t.iter().map(|q| (q.dir, q.legs[0].i, q.exit_i, q.exit_px)).collect::<Vec<_>>());
        assert!(run("x", &x, 0, 3, &BTreeMap::new()).is_none());
    }
}
