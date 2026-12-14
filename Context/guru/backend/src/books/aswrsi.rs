//! Alton Swanson, "Relative Strength Index: Your Step-by-Step Guide to Profitable Trading with the RSI Indicator" (Zantrio, 2014). Book id `aswrsi`.
//! Source (read-only copy): Book Record Share / Technical Analysis Collection / Relative Strength Index (2014) / Relative Strength Index_ Your S - Alton Swanson.epub (catalogue row D080849).
//! Chapter 4 "How to Use RSI for Trend Trading Step-by-Step" (K3, 14 Dec 2026): wait until a day closes with RSI above 60, long at the start of the next day, stop at the 10-day low trailed every day, exit when stopped out or when RSI falls below 40; the short is "exactly the reverse".
//! The mean-reversion form (Chapter 3) has no printed stop or exit and is not coded. Reference authors/conv-1123/K3/aswrsi_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "aswrsi";
const ID: &str = "aswrsi_trend";

const NOTE: &str = "[Counted unstated choices, 4 (R4 #339/#373/#400)] (1) RSI uses the book's basic form (Chapter 2: simple average of the up closes over the simple average of the down closes, RSI = 100 - 100/(1+RS); 100 when no down close) over 14 days ('RSI 14 is the most common'); the book names no length for the trend rule. \
(2) The stop is the lowest low (longs) or highest high (shorts) of the last 10 days including the signal day, recomputed at every close and only ever moved in the trade's favour ('continue to trail the stop loss at the 10 day low'); it is live from the entry day, filled at the stop or at the open when the day gaps through it. \
(3) The 'start of the next day' entry and the RSI 40 / 60 exit signal are filled at the next open (signals are judged at the close); an exit signal on the opposite threshold also opens the opposite trade at the same open ('you may want to take a short position'), and after a stop-out a new signal needs a fresh close beyond the threshold while flat. \
(4) The short side is the mirror image (RSI below 40 in, above 60 out, 10-day high trailing). The mean-reversion signals of Chapter 3 (RSI back through 30 / 70) print no stop or exit and are not run.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "RSI trend trading: long above RSI 60 (short below 40), 10-day low/high trailing stop, exit on RSI 40/60", group: "Swanson · Relative Strength Index (2014)", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"1. Wait until a day closes and the RSI is above 60. 2. Take a long position at the start of the next day.\" (Chapter 4); the short is \"exactly the reverse of the steps given above\" (RSI below 40)",
            "X|\"3. Put a stop loss in place. A good place to do this is at the low price for the last 10 days. 4. Continue to trail the stop loss at the 10 day low, adjusting it each day. 5. If you are stopped out subsequently, take your profits or losses at this point.\"",
            "X|\"6. If the RSI falls below 40, then use this as a signal to exit your position.\" (Chapter 4); RSI = 100 - 100/(1 + RS), RS = average up move / average down move over N periods, simple averages (Chapter 2)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == ID).then_some(("aswrsi", "Swanson RSI trend trading", "RSI 60/40 trend, 10-day trailing stop"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![
        ParamDef { key: "n", label: "RSI length (days; book: 14 most common)", def: 14., min: 2., max: 50., step: 1. },
        ParamDef { key: "hi", label: "Long entry / short exit RSI (printed 60)", def: 60., min: 50., max: 80., step: 1. },
        ParamDef { key: "lo", label: "Short entry / long exit RSI (printed 40)", def: 40., min: 20., max: 50., step: 1. },
        ParamDef { key: "stop", label: "Trailing stop lookback (days, printed 10)", def: 10., min: 2., max: 60., step: 1. },
    ])
}

/// Basic RSI (Chapter 2): simple averages of up and down closes over n days.
fn rsi_sma(c: &[f64], n: usize) -> Vec<f64> {
    let mut out = vec![f64::NAN; c.len()];
    for i in n..c.len() {
        let (mut u, mut d) = (0., 0.);
        for k in i + 1 - n..=i { let x = c[k] - c[k - 1]; if x > 0. { u += x } else { d -= x } }
        out[i] = if d == 0. { 100. } else { 100. - 100. / (1. + u / d) };
    }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (n, hi, lo, sl) = (g("n", 14.).max(2.) as usize, g("hi", 60.), g("lo", 40.), g("stop", 10.).max(2.) as usize);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let r = rsi_sma(c, n);
    let mut out: Vec<Trade> = Vec::new();
    // open position: dir, entry bar, entry price, stop
    let mut pos: Option<(f64, usize, f64, f64)> = None;
    let mut pend_entry: Option<(f64, f64)> = None; // dir, initial stop
    let mut pend_exit = false;
    let band = |t: usize, d: f64| -> f64 {
        let (mut v, a) = (if d > 0. { f64::MAX } else { f64::MIN }, t + 1 - sl);
        for k in a..=t { v = if d > 0. { v.min(l[k]) } else { v.max(h[k]) }; }
        v
    };
    for t in 1..=to {
        // the open: exit signal of the last close, then the entry
        if let (true, Some((d, e, px, _))) = (pend_exit, pos) {
            out.push(Trade { dir: d, legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: t, exit_px: o[t], reason: if d > 0. { "RSI below 40".into() } else { "RSI above 60".into() }, entry_kind: "open", signal_i: t, open: false, exits: vec![] });
            pos = None;
        }
        if pos.is_none() { if let Some((d, s)) = pend_entry { if t > from { pos = Some((d, t, o[t], s)); } } }
        pend_entry = None; pend_exit = false;
        // the day: trailing stop
        if let Some((d, e, px, s)) = pos {
            let fill = if d > 0. { if o[t] <= s { Some(o[t]) } else if l[t] <= s { Some(s) } else { None } }
                       else if o[t] >= s { Some(o[t]) } else if h[t] >= s { Some(s) } else { None };
            if let Some(f) = fill {
                out.push(Trade { dir: d, legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: t, exit_px: f, reason: "10-day trailing stop".into(), entry_kind: "open", signal_i: t, open: false, exits: vec![] });
                pos = None;
            }
        }
        // the close: trail the stop, read RSI
        if t + 1 < sl || !r[t].is_finite() { continue; }
        if let Some((d, e, px, s)) = pos {
            let b = band(t, d);
            let s2 = if d > 0. { s.max(b) } else { s.min(b) };
            pos = Some((d, e, px, s2));
            if d > 0. && r[t] < lo { pend_exit = true; pend_entry = Some((-1., band(t, -1.))); }
            else if d < 0. && r[t] > hi { pend_exit = true; pend_entry = Some((1., band(t, 1.))); }
        } else if t >= from {
            if r[t] > hi { pend_entry = Some((1., band(t, 1.))); }
            else if r[t] < lo { pend_entry = Some((-1., band(t, -1.))); }
        }
    }
    if let Some((d, e, px, _)) = pos { out.push(Trade { dir: d, legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "open", signal_i: e, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn aswrsi_trend_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty());
        for w in t.windows(2) { assert!(w[1].legs[0].i >= w[0].exit_i); }
    }
    #[test]
    fn rsi_book_formula() {
        // Chapter 2: RSI = 100 - 100/(1+RS), RS = average up / average down; 100 when no down close
        let up = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        assert_eq!(rsi_sma(&up, 5)[5], 100.);
        let sw = [1.0, 2.0, 1.0, 2.0, 1.0, 2.0];
        assert!((rsi_sma(&sw, 4)[5] - 50.).abs() < 1e-9);
        // 3 up moves of 1 and 1 down move of 1 -> RS 3 -> RSI 75
        let m = [1.0, 2.0, 3.0, 2.0, 3.0];
        assert!((rsi_sma(&m, 4)[4] - 75.).abs() < 1e-9);
    }
}
