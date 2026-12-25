//! John Crane, 'Unlocking Wealth: Secret to Market Timing' (research share USB HDD 2/tRADING KNO-2/John Crane - Unlocking Weatlh. Secret to Market Timing/),
//! Chapter 2 'Time' (printed pp.26-44): the Trend Reversal TR-1 pattern on closing-price pivots, the 60 percent buy/sell window, the Signal bar and the stop ladder.
//! Book id `jcrtr`. Lane K1 (catalogue-1214, D056023). Independent reference authors/conv-1123/K1/cat1214/jcrtr_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const BOOK: &str = "jcrtr";
const ID: &str = "jcrtr_tr1";
const ID2: &str = "jcrtr_tr2";

const NOTE: &str = "[4 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The last exit step the book prints (p.43: tighten the stop at the Reversal date, then move it daily until hit) is missing, so no closed trade can show a profit and these figures are not a test of Crane's method. The book prints (Ch.2): a pivot high (low) is the highest (lowest) CLOSE flanked by two lower (higher) closes on each side; for a sell the market makes a high pivot B, then a low pivot C; when it retraces 60 percent of the B-to-C move (window level = C low + 0.6 x (B high - C low), prices of the bars) the market is inside the sell window and the bar that enters it is the Signal bar (the example uses the closing price); 'enter an order to sell below the low of the Signal bar' (the example puts the sell stop 5 cents below 67.25); the protective stop goes above the (B) high; after two consecutive closes below the trigger price the stop moves to just above the Breakout bar; after three consecutive closes below the pivot point (C) it moves to the entry price (pp.38-44); the buy side is the mirror. TR-2 (jcrtr_tr2, p.57): when the correction from C stays under 60 percent there is no Signal bar and 'as soon as the low pivot has been confirmed at (C) I enter a sell stop underneath the lowest low of the pivot', protective stop above the (D) high, buy side the mirror; its exits use the same stop ladder (labelled). Not applied: the Trend Continuation pattern (printed pp.87-94, examples only; what counts as a strong trend, which trigger wins, the tick offset, the exit and the 78 percent limit would each be our choice), the reverse/forward count that projects Reversal dates, the 20-day average confirmation and the Fibonacci 78 percent upper limit (the pattern simply dies if a close exceeds the B high). Choices: (1) the book's tighten-under-the-Reversal-date step is omitted: the trade ends only through the stop ladder (the text there is 'I can either choose to exit or continue to move the stop'); (2) the order offset ('5 cents' on 67.25 against a 3.70-point B-to-C range) is 1 percent of the B-to-C range (a price-level percentage cannot be used on back-adjusted contracts, which can be negative); (3) the five-pivot prerequisite is reduced to the last two pivots B and C (pivot A, the major top or bottom, is not tested); (4) the initial stop is above the B high (p.38) rather than 'above the beginning of the Reaction swing' (p.43). Gaps fill at the open (engine-wide default). Adaptation: Norgate continuous futures (declared #340) since Crane's examples are crude oil and T-bonds. UNVERIFIED: the book prints trade examples only.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, rules: &'static [&'static str]| StrategyDef { id, name, group: "Crane · Unlocking Wealth", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes: NOTE, claim: None };
    vec![
        d(ID, "Crane TR-1 trend reversal: 60 percent retracement window, Signal bar break, stop ladder", &[
            "F|Pivot = closing high (low) flanked by two lower (higher) closes each side; B high pivot then C low pivot; window = C low + 60% of (B high - C low) (pp.28-38)",
            "E|The bar whose close enters the window is the Signal bar; sell when price trades below its low (buy above its high for the mirror) (p.38)",
            "X|Stop above the B high; after 2 closes beyond the trigger move it to the Breakout bar, after 3 closes beyond pivot C to the entry price (pp.38, 43)"]),
        d(ID2, "Crane TR-2 trend reversal: shallow correction (under 60 percent) fails, break of the pivot extreme, stop ladder", &[
            "F|B high pivot, C low pivot, then a high pivot D whose rally from C retraces less than 60% of the B-to-C move (p.57)",
            "E|Sell stop under the lowest low of pivot C once D is confirmed (buy above the high of C for the mirror) (p.57)",
            "X|Protective stop above the D high; after 2 closes beyond the trigger move it to the Breakout bar, after 3 closes beyond pivot C to the entry price (pp.43, 57)"]),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID || id == ID2).then_some(("jcrtr", "Crane trend reversal", if id == ID { "TR-1 retracement window" } else { "TR-2 shallow correction" })) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID && id != ID2 { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("window", "Retracement that opens the window (printed 60 percent)", 60., 40., 80., 5.), p("offset", "Order offset, percent of the B-C range (labelled 1)", 1., 0., 5., 0.5)])
}

#[derive(Clone, Copy)]
struct Setup { ext: f64, piv: f64, win: f64, sig: Option<usize>, trig: f64, rng: f64 }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if (id != ID && id != ID2) || from >= to || to >= x.r.len() { return None; }
    let tr2 = id == ID2;
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (wf, off) = (g("window", 60.) / 100., g("offset", 1.) / 100.);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out = Vec::new();
    let mut last: Option<(bool, usize)> = None; // last confirmed pivot (is_high, bar)
    let mut prev: Option<(bool, usize)> = None; // the pivot before it
    let (mut ss, mut ls): (Option<Setup>, Option<Setup>) = (None, None); // short and long setups
    // position: dir, entry bar, entry px, stop, trigger, pivot price, breakout extreme, closes beyond trigger, closes beyond pivot
    let mut pos: Option<(f64, usize, f64, f64, f64, f64, f64, u32, u32, f64)> = None;
    for i in 0..=to {
        // 1. manage the position on bar i
        if let Some((d, e, ep, mut stop, trig, piv, bk, mut nt, mut np, rg)) = pos {
            if i > e {
                let hit = if d < 0. { h[i] >= stop } else { l[i] <= stop };
                if hit {
                    let px = if d < 0. { o[i].max(stop) } else { o[i].min(stop) };
                    out.push(mk(d, e, ep, "stop", i, px, "protective stop", false, i)); pos = None;
                } else {
                    let beyond = |v: f64, lvl: f64| if d < 0. { v < lvl } else { v > lvl };
                    nt = if beyond(c[i], trig) { nt + 1 } else { 0 };
                    np = if beyond(c[i], piv) { np + 1 } else { 0 };
                    if nt >= 2 { let s = if d < 0. { bk + off * rg } else { bk - off * rg }; stop = if d < 0. { stop.min(s) } else { stop.max(s) }; }
                    if np >= 3 { stop = if d < 0. { stop.min(ep) } else { stop.max(ep) }; }
                    pos = Some((d, e, ep, stop, trig, piv, bk, nt, np, rg));
                }
            }
        }
        // 2. triggers of pending setups on bar i (signal bar known before i)
        for dir in [-1.0f64, 1.0] {
            let slot = if dir < 0. { &mut ss } else { &mut ls };
            if let Some(mut s) = *slot {
                if dir < 0. && c[i] > s.ext || dir > 0. && c[i] < s.ext { *slot = None; continue; }
                match s.sig {
                    None => {
                        let inside = if dir < 0. { c[i] >= s.win } else { c[i] <= s.win };
                        if inside { s.sig = Some(i); s.trig = if dir < 0. { l[i] - off * s.rng } else { h[i] + off * s.rng }; }
                        *slot = Some(s);
                    }
                    Some(sb) if sb < i => {
                        let hit = if dir < 0. { l[i] <= s.trig } else { h[i] >= s.trig };
                        if hit {
                            *slot = None;
                            if pos.is_none() && i >= from {
                                let ep = if dir < 0. { o[i].min(s.trig) } else { o[i].max(s.trig) };
                                let stop = if dir < 0. { s.ext + off * s.rng } else { s.ext - off * s.rng };
                                let bk = if dir < 0. { h[i] } else { l[i] };
                                pos = Some((dir, i, ep, stop, s.trig, s.piv, bk, 0, 0, s.rng));
                            }
                        } else { *slot = Some(s); }
                    }
                    Some(_) => {}
                }
            }
        }
        // 3. pivots confirmed at the close of i (pivot bar i-2)
        if i >= 4 {
            let q = i - 2;
            let is_hi = c[q] > c[q - 1] && c[q] > c[q - 2] && c[q] > c[q + 1] && c[q] > c[q + 2];
            let is_lo = c[q] < c[q - 1] && c[q] < c[q - 2] && c[q] < c[q + 1] && c[q] < c[q + 2];
            if is_lo {
                if tr2 {
                    // long TR-2: B low pivot, C high pivot, D low pivot with a shallow correction
                    if let (Some((false, b)), Some((true, cc))) = (prev, last) {
                        let (bl, ch, dl) = (l[b], h[cc], l[q]);
                        if ch > bl && ch - dl < wf * (ch - bl) {
                            ls = new_tr2(x, q, i, 1., ch, dl, ch - bl, off);
                        }
                    }
                } else if let Some((true, b)) = last {
                    let (ext, cl) = (h[b], l[q]);
                    if ext > cl { ss = new_setup(x, q, i, -1., ext, cl, cl + wf * (ext - cl), off); }
                }
                prev = last; last = Some((false, q));
            } else if is_hi {
                if tr2 {
                    // short TR-2: B high pivot, C low pivot, D high pivot with a shallow correction
                    if let (Some((true, b)), Some((false, cc))) = (prev, last) {
                        let (bh, cl, dh) = (h[b], l[cc], h[q]);
                        if bh > cl && dh - cl < wf * (bh - cl) {
                            ss = new_tr2(x, q, i, -1., cl, dh, bh - cl, off);
                        }
                    }
                } else if let Some((false, b)) = last {
                    let (ext, ch) = (l[b], h[q]);
                    if ch > ext { ls = new_setup(x, q, i, 1., ext, ch, ch - wf * (ch - ext), off); }
                }
                prev = last; last = Some((true, q));
            }
        }
    }
    if let Some((d, e, ep, ..)) = pos { out.push(mk(d, e, ep, "stop", to, c[to], "open", true, to)); }
    Some(out)
}

/// A setup created when pivot C is confirmed at bar i: bars q+1..=i are scanned for the Signal bar; a setup already beaten (a close beyond the
/// extreme or a trade through the trigger inside q+1..=i) is dropped because those bars precede the confirmation.
fn new_setup(x: &Ctx, q: usize, i: usize, dir: f64, ext: f64, piv: f64, win: f64, off: f64) -> Option<Setup> {
    let (h, l, c) = (&x.h, &x.l, &x.c);
    let mut s = Setup { ext, piv, win, sig: None, trig: 0., rng: (ext - piv).abs() };
    for k in q + 1..=i {
        if dir < 0. && c[k] > ext || dir > 0. && c[k] < ext { return None; }
        match s.sig {
            None => {
                let inside = if dir < 0. { c[k] >= win } else { c[k] <= win };
                if inside { s.sig = Some(k); s.trig = if dir < 0. { l[k] - off * s.rng } else { h[k] + off * s.rng }; }
            }
            Some(_) => { let hit = if dir < 0. { l[k] <= s.trig } else { h[k] >= s.trig }; if hit { return None; } }
        }
    }
    Some(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn row(i: usize, o: f64, h: f64, l: f64, c: f64) -> Row { Row { ticker: "T".into(), date: format!("2000-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: o, high: h, low: l, close: c, volume: None } }
    #[test]
    fn short_setup_triggers_below_the_signal_bar_and_stops_out() {
        // B high pivot at index 4 (close 100), C low pivot at index 8 (close 90, low 89), rally to the 60% window (89+0.6*(101-89)=96.2), signal bar closes 97, break below its low
        let cl = [95., 97., 98., 99., 100., 98., 95., 92., 90., 92., 94., 97., 96., 93., 99., 101.];
        let mut r: Vec<Row> = cl.iter().enumerate().map(|(i, &c)| row(i, c, c + 1., c - 1., c)).collect();
        r[13] = row(13, 95., 96., 88.5, 93.);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty() && t[0].dir < 0.);
    }
}

/// TR-2 setup at the close of bar i (pivot D at bar q just confirmed): the trigger is the pivot-C extreme (sell below C's low / buy above C's high, one
/// offset beyond), the protective stop sits beyond D (`d_ext`); `piv` is the pivot-C extreme used by the three-close rule. Bars q+1..=i precede the
/// confirmation: a close beyond D or a trade through the trigger inside them drops the setup.
fn new_tr2(x: &Ctx, q: usize, i: usize, dir: f64, cext: f64, d_ext: f64, rng: f64, off: f64) -> Option<Setup> {
    let trig = if dir < 0. { cext - off * rng } else { cext + off * rng };
    for k in q + 1..=i {
        if dir < 0. && x.c[k] > d_ext || dir > 0. && x.c[k] < d_ext { return None; }
        if dir < 0. && x.l[k] <= trig || dir > 0. && x.h[k] >= trig { return None; }
    }
    Some(Setup { ext: d_ext, piv: cext, win: cext, sig: Some(0), trig, rng })
}
