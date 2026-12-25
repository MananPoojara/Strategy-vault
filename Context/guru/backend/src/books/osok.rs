//! "One Shot, One Kill Trading" (catalogue row D055448), Ch.12 "Combining the 15-Period MA and Fibonacci Expansions to Profit" (pdf pp.294-301; book pp.279-286; audit D055448.md). Book id `osok`.
//! Held card turned live (R4 #487b, K3 17 Dec 2026): short a failed rally to the declining 15-period moving average on the break of the previous day's low, stop above the rally high,
//! exit on a close above the previous high until a second pivot forms, then cover at the 1 x 1 Fibonacci expansion C - (A - B). Daily bars of an index or ETF (the book's example is the Nasdaq 100, Oct-Nov 2000).
use crate::connors::{claim, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "osok";
const ID: &str = "osok_ma15_fib_short";
const NOTE: &str = "[Declared adaptation (R4 #340) + 4 counted unstated choices (#339/#468a), from the audit D055448.md] Printed (pdf 295, 300-301): in a declining market a rally reaches the declining 15-period moving average and fails (Nasdaq 100: high 3725, average 3676-3677); short when price takes out the previous day's low; the stop goes above the high (3725) or above the previous day's high (2913); until a second pivot forms exit on a close above the previous day's high; with the first run from the rally high A (3725) down to the low B (3291, 434 points) and a lower high C (3492) the 1 x 1 expansion target is C - (A - B) = 3058 and the short is covered there. Published: this one worked example, no trade list (K5 reproduced its numbers by hand on the vault Nasdaq 100 bars; our run does not claim to reproduce the example trade because the pivot rule below is a reading). Counted unstated choices: (1) the downtrend qualifier is the 15-day simple average of closes falling (below its previous value) with the day's close under it; (2) rallied to the average and failed = the day's high is at or above the average and its close is below it, and that day is the setup day (its high is A and is also the stop, which makes the two printed stops the same price); (3) pivot high C = a 3-day fractal (a high above the highs of the day before and the day after), confirmed at the close of the day after, taken after the lowest low B since entry; (4) the entry is a sell stop at the setup day's low placed for the next day only (filled at the open if it opens through it), the stop is hit first if both levels trade in one bar. Conventions: the book's 'put your sell stop 20 cents under the previous low' (pdf 219) is an optional unattended-order offset for a stock order, not part of the worked rule 'short when the price takes out the previous low', and it does not transfer to index points, so it is not applied (the order sits at the low itself); one position at a time, no adding, exits on a close above the previous high are filled at the next open, the stop and the target at their price (at the open if the bar gaps through), a position still open at the end is marked at the last close. Short only, as the book illustrates (the long side is said to mirror it and is not coded). Index and ETF daily bars only. No costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "15-period average failed rally short with a 1 x 1 Fibonacci expansion target (daily index)", group: "Index swing trading", session: 0,
        dir: "Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|Declining market: the 15-period simple average of closes is falling and a rally reaches it and fails (the day's high at or above the average, the close below it) (pdf 295)",
            "E|Short when price takes out the previous day's low; stop above the rally high, the previous day's high (pdf 300)",
            "X|Until a second pivot forms exit on a close above the previous day's high; then cover at C - (A - B), the 1 x 1 expansion of the first run (pdf 300-301)",
        ],
        notes: NOTE, claim: claim("one worked example, Nasdaq 100 Oct-Nov 2000", "n/a", "target 3058 from C 3492, A 3725, B 3291 (illustration)", "days to weeks", "NASDAQ 100, 2000") }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("osok", "15 MA and Fibonacci expansion", "1 x 1 expansion target")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![ParamDef { key: "n", label: "Moving average length (15)", def: 15., min: 5., max: 60., step: 1. }])
}
fn mk(ei: usize, ep: f64, xi: usize, xp: f64, why: &str, open: bool, sig: usize, kind: &'static str) -> Trade {
    Trade { dir: -1., legs: vec![Leg { i: ei, px: ep, w: 1. }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: kind, signal_i: sig, open, exits: vec![] }
}
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let n = p.get("n").copied().unwrap_or(15.).round().max(2.) as usize;
    let len = x.c.len();
    let mut sma = vec![f64::NAN; len];
    let mut s = 0.;
    for i in 0..len { s += x.c[i]; if i >= n { s -= x.c[i - n]; } if i + 1 >= n { sma[i] = s / n as f64; } }
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out = vec![];
    let mut i = from.max(n);
    while i < to {
        // setup day i: declining average, rallied to it and failed
        if !(sma[i].is_finite() && sma[i - 1].is_finite() && sma[i] < sma[i - 1] && c[i] < sma[i] && h[i] >= sma[i]) { i += 1; continue; }
        let (a, trig, e) = (h[i], l[i], i + 1);
        // entry on the next day only
        let ep = if o[e] <= trig { o[e] } else if l[e] < trig { trig } else { i += 1; continue };
        let kind = if o[e] <= trig { "open" } else { "stop" };
        let mut j = e;
        let mut low_b = l[e];
        let mut b_idx = e;
        let mut tgt = f64::NAN;
        let mut pending_exit: Option<usize> = None; // close above the previous high at bar j: exit at open of j + 1
        let mut done = false;
        // the stop is hit first if both levels trade on the entry bar; booked at the stop, never at an open that came before the entry (#563)
        if h[e] >= a { out.push(mk(e, ep, e, a, "stop above the rally high", false, e, kind)); i = e + 1; continue; }
        while j <= to && !done {
            if j > e {
                // stop and target during bar j (stop first)
                if o[j] >= a { out.push(mk(e, ep, j, o[j], "stop above the rally high", false, j, kind)); done = true; break; }
                if tgt.is_finite() && o[j] <= tgt { out.push(mk(e, ep, j, o[j], "1 x 1 Fibonacci expansion target", false, j, kind)); done = true; break; }
                if h[j] >= a { out.push(mk(e, ep, j, a, "stop above the rally high", false, j, kind)); done = true; break; }
                if tgt.is_finite() {
                    if o[j] <= tgt { out.push(mk(e, ep, j, o[j], "1 x 1 Fibonacci expansion target", false, j, kind)); done = true; break; }
                    if l[j] <= tgt { out.push(mk(e, ep, j, tgt, "1 x 1 Fibonacci expansion target", false, j, kind)); done = true; break; }
                }
                if l[j] < low_b { low_b = l[j]; b_idx = j; }
            }
            // pivot high C: a 3-day fractal high at bar k = j - 1 (confirmed at the close of j), after the lowest low so far
            if !tgt.is_finite() && j >= e + 2 {
                let k = j - 1;
                if k > b_idx && h[k] > h[k - 1] && h[k] > h[j] { tgt = h[k] - (a - low_b); }
            }
            if !tgt.is_finite() && j > e && c[j] > h[j - 1] {
                if j + 1 <= to { out.push(mk(e, ep, j + 1, o[j + 1], "close above the previous high", false, j, kind)); } else { out.push(mk(e, ep, to, c[to], "open", true, to, kind)); }
                done = true; pending_exit = Some(j); break;
            }
            j += 1;
        }
        if !done { out.push(mk(e, ep, to, c[to], "open", true, to, kind)); i = to; continue; }
        let last = out.last().unwrap();
        i = (last.exit_i.max(pending_exit.unwrap_or(0))) + 1;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn osok_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().all(|t| t.exit_i >= t.legs[0].i && t.dir < 0.));
    }
    #[test]
    fn an_entry_bar_stop_is_booked_at_the_stop_not_at_an_earlier_open() {
        let mut r = super::super::sctraub::tests::bars(30);
        for (i, b) in r.iter_mut().enumerate() { let c = 100.0 - i as f64; (b.open, b.high, b.low, b.close) = (c, c + 0.5, c - 0.5, c); }
        (r[28].high, r[28].low) = (90.0, 71.5); // setup: falling average, close under it, high at or above it
        (r[29].open, r[29].high, r[29].low) = (92.0, 93.0, 70.0); // opens above the stop, then trades down to the sell stop
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!((t.len(), t[0].legs[0].px, t[0].exit_px), (1, 71.5, 90.0), "{t:?}");
    }
}
