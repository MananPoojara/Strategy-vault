//! Larry B. Jacobs, "Gann Trade Real Time" (book id `gannrt`; catalogue row D055226; OCR text read), "Swing Charts" (printed p.187-188, PDF p.193-194) and "Stops" (printed p.197):
//! "Keep moving the trend line up on a rising market until the low of the last 3 days is broken. When that low is broken move the trend line down until the high of the last three days is
//! broken" (3-day swing chart; the 1-day chart uses the prior day's low and high); "when the 3-day swing chart goes long use the 1-day swing chart to enter the market"; "Stops can be placed
//! below the last swing bottom". The author adds that swing charts "often give bad signals". Lane K6 (15 Dec 2026). Reference authors/conv-1214/K6/gannrt_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "gannrt";
const ID: &str = "gannrt_swing13";

const NOTE: &str = "[Declared adaptation (R4 #340/#364) + 4 counted unstated choices (#339/#400)] The book describes the 1-day and 3-day swing charts and their combination in words and prints no result, so nothing is compared (R4 #368); it is run on index series at one fixed unit, long side only (the book's combined rule is stated for the 3-day chart going long). (1) The 3-day trend line turns down when the day's low is below the lowest low of the previous 3 days and up when the day's high is above the highest high of the previous 3 days (a bar that does both leaves it unchanged); the 1-day line is the same with the previous day. (2) Entry: while the 3-day line is up at the prior close and the 1-day line is down, buy when the 1-day line turns up, i.e. at the prior day's high (the open if it opens above). (3) Stop: below the last 1-day swing bottom, read as the lowest low since the 1-day line turned down, exit at that price (the open on a gap); the position is also closed when the 3-day line turns down (at the broken 3-day low); whichever level is higher is hit first, and on the entry bar the exit wins over the entry. (4) One position at a time, no new entry on an exit bar, a position at the last bar is marked at that close; no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Gann swing charts: buy the 1-day swing turn up while the 3-day swing is up, stop under the swing bottom", group: "Gann Trade Real Time · Swing charts", dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
        "F|3-day swing chart: trend line up until \"the low of the last 3 days is broken\", then down until \"the high of the last three days is broken\" (p.187)",
        "E|\"when the 3-day swing chart goes long use the 1-day swing chart to enter the market\" (p.187)",
        "X|\"Stops can be placed below the last swing bottom\" (p.197); the position ends when the 3-day trend line turns down",
    ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("gannrt", "Swing charts", "1-day entry inside the 3-day trend")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("days", "Main swing chart days (3)", 3., 2., 10., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let n = p.get("days").copied().unwrap_or(3.).max(2.) as usize;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let len = c.len();
    let (mut s3, mut s1, mut sl) = (vec![0i8; len], vec![0i8; len], vec![f64::NAN; len]);
    for t in n.max(1)..len {
        let (hh, ll) = (h[t - n..t].iter().cloned().fold(f64::MIN, f64::max), l[t - n..t].iter().cloned().fold(f64::MAX, f64::min));
        s3[t] = if l[t] < ll && h[t] <= hh { -1 } else if h[t] > hh && l[t] >= ll { 1 } else { s3[t - 1] };
        s1[t] = if l[t] < l[t - 1] && h[t] <= h[t - 1] { -1 } else if h[t] > h[t - 1] && l[t] >= l[t - 1] { 1 } else { s1[t - 1] };
        if s1[t] == -1 { sl[t] = if s1[t - 1] == -1 && sl[t - 1].is_finite() { sl[t - 1].min(l[t]) } else { l[t] }; }
    }
    let mut out: Vec<Trade> = Vec::new();
    let mut pos: Option<(usize, f64, f64)> = None; // entry bar, entry price, swing-bottom stop
    let push = |out: &mut Vec<Trade>, q: (usize, f64, f64), t: usize, px: f64, why: &str, open: bool| out.push(Trade { dir: 1., legs: vec![Leg { i: q.0, px: q.1, w: 1.0 }], exit_i: t, exit_px: px, reason: why.into(), entry_kind: "stop", signal_i: q.0.saturating_sub(1), open, exits: vec![] });
    for t in from.max(n + 2)..=to {
        let lvl3 = l[t - n..t].iter().cloned().fold(f64::MAX, f64::min);
        if let Some(q) = pos {
            let lvl = q.2.max(lvl3);
            if l[t] <= lvl { push(&mut out, q, t, o[t].min(lvl), if q.2 >= lvl3 { "stop below the swing bottom" } else { "3-day line turned down" }, false); pos = None; }
            continue;
        }
        if s3[t - 1] == 1 && s1[t - 1] == -1 && h[t] > h[t - 1] && sl[t - 1].is_finite() {
            let e = o[t].max(h[t - 1]);
            let q = (t, e, sl[t - 1]);
            let lvl = q.2.max(lvl3);
            if l[t] <= lvl { push(&mut out, q, t, o[t].min(lvl).min(e), if q.2 >= lvl3 { "stop below the swing bottom" } else { "3-day line turned down" }, false); } else { pos = Some(q); }
        }
    }
    if let Some(q) = pos { push(&mut out, q, to, c[to], "open", true); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gannrt_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().all(|t| t.exit_i >= t.legs[0].i)); // the synthetic series has no 1-day turn inside a 3-day uptrend; trades are checked against the reference on real data
    }
}
