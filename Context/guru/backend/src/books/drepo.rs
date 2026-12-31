//! Joe DiNapoli, "Trading with DiNapoli Levels" (Coast Investment Software 1998; book ids `drepo`, catalogue rows D056008 and D001116, two copies of the same book),
//! Chapter 6 "The Double Repenetration Signal or Double RePo" (printed p.72-74, pdf p.90-92), Chapter 8 Objective Point equations (printed p.141, pdf p.159) and the worked
//! Chapter 12 example (printed p.206-207, pdf p.224-225). Short: after a thrust above the 3x3 displaced average, closes below, above and again below it; sell the close of the
//! second close below; protective buy stop on a close above the .618 Fibnode '*'; profit objective from the A-B-C expansion. Long is the mirror.
//! Lane K6 (16 Dec 2026). Reference authors/conv-1214/K6/drepo_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "drepo";
const ID: &str = "drepo_double_repo";
const FAIL: &str = "drepo_double_repo_failure";
const NOTE_FAIL: &str = "[4 counted unstated choices (#339/#400), the same four as the Double RePo card] The Double RePo Failure (pdf pp.104-105, R4 #1330): a confirmed Double RePo is negated when a close exceeds the .618 level '*'; that close is the signal bar, the trade is taken the other way at that close and left on a close back through the 3x3 average (the printed protective exit). The author's other exit, a COP or other Logical Profit Objective, needs A-B-C points picked by eye on the new move and is left out. The original signal counts only while its own profit objective has not been reached. Choices, as on drepo_double_repo: thrust 8 of 10 closes (thrust_n), width 8 bars (width), tops within a third of the depth (tol), objective OP that ends the signal (target). Entering after a small pullback and the stop methods of Chapters 8-11 are not coded. One position at a time, both directions, index price series, one fixed unit, no costs; no result is printed, so nothing is compared.";

const NOTE: &str = "[Directional signal as printed + 4 counted unstated choices (#339/#400)] The author calls the Double RePo a stand-alone Directional Indicator with five numeric-looking criteria (p.72-73) but leaves 'thrust' undefined and prints only hindsight charts (S&P 1986, corn, soybeans, bund, bonds), so no trade list or statistic is printed and nothing is compared. Printed as given: the 3x3 displaced moving average (3-bar average of the close displaced 3 bars forward); closes below, above, then below it, the second close below is the signal bar; the width from the first to the second close below at most 8-10 bars; entry at the market on the close of the signal day (p.206); protective stop = a CLOSE beyond the .618 Fibnode '*' with the Focus number on the low of the signal day and the reaction at the high of the consolidation (p.73, p.206); profit objective from the A-B-C expansion OP = B - A + C, COP = .618 (B - A) + C, XOP = 1.618 (B - A) + C (p.141). Counted choices: (1) thrust = at least 8 of the 10 closes before the first close below the average lie above it (the book: 8-10 periods 'primarily but not necessarily' above it, p.72-73; option thrust_n); (2) width limit 8 bars from the first to the second close below, the low end of the printed 8-10 (option width); (3) 'reasonably close' tops = the two tops (the highest high of the thrust window up to the first close below, and the highest high of the bounce above the average) differ by at most one third of the depth from the first top to the lowest low of the pattern (option tol); (4) A-B-C reading and which objective: A = the first top, B = the lowest low from the first close below to the signal bar, C = the second top, objective OP by default (option target 0 COP, 1 OP, 2 XOP; a signal whose close is already beyond the objective is skipped), the objective is a limit order filled at its price or at the open when the bar gaps through it, and the stop is tested at the close. No other signal of either direction is taken while a trade is open (the earliest signal after the last exit starts the next trade); the Double RePo Failure is a separate card, and the weekly, monthly and intraday periods are not coded. Long trades are the mirror. Uncounted engine conventions (R4 #404): the 3x3 is the simple 3-bar average of closes displaced 3 bars, the .618 and 1.0 and 1.618 ratios are the printed ones, comparisons are strict, and when one bar reaches both the profit objective and the stop level the objective is taken first (the stop is tested at the close, after the intraday objective). Run on index price series at one fixed unit, no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "DiNapoli Double RePo: closes below, above, below the 3x3, sell the close, .618 close stop, A-B-C objective (Chapter 6)", group: "Trading with DiNapoli Levels · Chapter 6", dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
            "F|\"The Double RePo signal bar must be preceded by a minimum of 8-10 periods of thrusting market action\" (p.72); \"closes below, above, and again below the 3X3, before the sell signal is given. The reverse is true for down thrust\" (p.73)",
            "E|\"Daily-based players could have sold at the market, on close, the day of the Double RePo\" (p.206); the width from the first to the second penetration \"should not exceed 8-10 bars\" (p.73)",
            "X|\"A daily-based protective buy stop should be above the '*' .618 Fibnode on close\" (p.206); the signal stays intact until the profit objective (OP = B - A + C, p.141) or a close beyond '*' (p.73)",
        ] },
    StrategyDef { id: FAIL, name: "DiNapoli Double RePo Failure: a close beyond the .618 level negates the signal, enter the other way, leave on a close back through the 3x3 (Chapter 6)", group: "Trading with DiNapoli Levels · Chapter 6", dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: NOTE_FAIL, claim: None, rules: &[
            "F|\"First, you must have a Confirmed Double RePo\" (pdf p.104)",
            "E|\"The Double RePo signal fails and is negated when the closing price exceeds the Fibonacci '*' level. This is your signal bar\" (pdf p.104); \"you would reverse your original position\" (p.105)",
            "X|\"Penetrating back below the 3X3 on close is your protective exit\" (pdf p.105; above it for a short)",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { match id { ID => Some(("drepo", "DiNapoli Double RePo", "3x3 close below, above, below")), FAIL => Some(("drepo_failure", "DiNapoli Double RePo Failure", "Close beyond the .618 level, traded the other way")), _ => None } }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID && id != FAIL { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![
        p("thrust_n", "Thrust: closes beyond the average among the 10 before the first penetration (printed 8-10)", 8., 5., 10., 1.),
        p("width", "Maximum bars from the first to the second close below (printed 8-10)", 8., 4., 10., 1.),
        p("tol", "Tops 'reasonably close': difference at most this fraction of the pattern depth", 0.33, 0.1, 1., 0.05),
        p("target", "Profit objective: 0 COP (.618), 1 OP (1.0), 2 XOP (1.618) of B - A from C", 1., 0., 2., 1.),
    ])
}

const STOPPED: &str = "close beyond the .618 level";

/// One direction, in the "short" orientation (up thrust, sell). `c,h,l,o` are the series (negated and swapped for the mirror).
fn scan(o: &[f64], h: &[f64], l: &[f64], c: &[f64], from: usize, to: usize, thrust_n: usize, width: usize, tol: f64, fr: f64) -> Vec<(usize, usize, f64, f64, &'static str, bool)> {
    let n = c.len();
    // 3x3 displaced: the 3-bar average of the closes ending 3 bars earlier
    let d3 = |i: usize| (c[i - 5] + c[i - 4] + c[i - 3]) / 3.;
    let mut out = Vec::new();
    let mut s = from.max(20);
    while s <= to.min(n - 1) {
        // signal bar: a close below the average right after a run of closes above it
        if !(c[s] < d3(s) && c[s - 1] > d3(s - 1)) { s += 1; continue; }
        let mut m0 = s - 1; while m0 > 5 && c[m0 - 1] > d3(m0 - 1) { m0 -= 1; }
        if m0 < 12 || !(c[m0 - 1] < d3(m0 - 1)) { s += 1; continue; }
        let a = m0 - 1;
        if s - a + 1 > width { s += 1; continue; }
        if (a - 10..a).filter(|&i| c[i] > d3(i)).count() < thrust_n { s += 1; continue; }
        let top1 = (a - 10..=a).map(|i| h[i]).fold(f64::MIN, f64::max);
        let top2 = (m0..=s).map(|i| h[i]).fold(f64::MIN, f64::max);
        let low = (a..=s).map(|i| l[i]).fold(f64::MAX, f64::min);
        if (top1 - top2).abs() > tol * (top1 - low) { s += 1; continue; }
        let cc = top1.max(top2);
        let star = l[s] + 0.618 * (cc - l[s]);
        let (aa, bb, c2) = (top1, low, top2);
        let obj = c2 + fr * (bb - aa);
        if c[s] <= obj { s += 1; continue; }
        // manage from the next bar
        let mut ex = None;
        for j in s + 1..n.min(to + 1) {
            if l[j] <= obj { ex = Some((j, obj.min(o[j]), "profit objective")); break; }
            if c[j] > star { ex = Some((j, c[j], STOPPED)); break; }
        }
        match ex {
            Some((j, px, why)) => { out.push((s, j, c[s], px, why, false)); return out; }
            None => { let j = to.min(n - 1); out.push((s, j, c[s], c[j], "open", true)); return out; }
        }
    }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if (id != ID && id != FAIL) || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (tn, w, tol) = (g("thrust_n", 8.).round() as usize, g("width", 8.).round() as usize, g("tol", 0.33));
    let fr = [0.618, 1.0, 1.618][g("target", 1.).round().clamp(0., 2.) as usize];
    let neg = |v: &[f64]| v.iter().map(|a| -a).collect::<Vec<_>>();
    let mut out: Vec<Trade> = Vec::new();
    let (nh, nl, nc, no) = (neg(&x.h), neg(&x.l), neg(&x.c), neg(&x.o));
    if id == FAIL {
        // every confirmed signal (not only those the first card could hold) whose stop level is closed beyond before the objective
        let mut fails: Vec<(usize, f64)> = Vec::new();
        for dir in [-1.0f64, 1.0] {
            let mut s = from;
            while let Some(t) = if dir < 0. { scan(&x.o, &x.h, &x.l, &x.c, s, to, tn, w, tol, fr) } else { scan(&no, &nl, &nh, &nc, s, to, tn, w, tol, fr) }.into_iter().next() {
                if t.4 == STOPPED { fails.push((t.1, -dir)); }
                s = t.0 + 1;
            }
        }
        fails.sort_by_key(|f| f.0);
        let mut free = from;
        for (f, dir) in fails {
            if f < free || f >= to { continue; }
            let back = |k: usize| dir * (x.c[k] - (x.c[k - 5] + x.c[k - 4] + x.c[k - 3]) / 3.) < 0.;
            let (j, open) = match (f + 1..=to).find(|&k| back(k)) { Some(k) => (k, false), None => (to, true) };
            out.push(Trade { dir, legs: vec![Leg { i: f, px: x.c[f], w: 1. }], exit_i: j, exit_px: x.c[j], reason: if open { "open" } else { "close back through the 3x3" }.into(), entry_kind: "close", signal_i: f, open, exits: vec![] });
            if open { break; }
            free = j + 1;
        }
        return Some(out);
    }
    let mut pos = from;
    // one position at a time: the earliest signal of either direction after the last exit
    while pos < to {
        let mut best: Option<(f64, (usize, usize, f64, f64, &'static str, bool))> = None;
        for dir in [-1.0f64, 1.0] {
            let r = if dir < 0. { scan(&x.o, &x.h, &x.l, &x.c, pos, to, tn, w, tol, fr) } else { scan(&no, &nl, &nh, &nc, pos, to, tn, w, tol, fr) };
            if let Some(t) = r.into_iter().next() { if best.as_ref().map_or(true, |b| t.0 < (b.1).0) { best = Some((dir, t)); } }
        }
        let Some((dir, (s, j, e, px, why, open))) = best else { break };
        let (e, px) = if dir < 0. { (e, px) } else { (-e, -px) };
        out.push(Trade { dir, legs: vec![Leg { i: s, px: e, w: 1. }], exit_i: j, exit_px: px, reason: why.into(), entry_kind: "close", signal_i: s, open, exits: vec![] });
        if open { break; }
        pos = j + 1;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signals_follow_the_close_below_above_below_pattern() {
        // a seeded random walk on the weekday dates of the shared test bars: wavy bars hold too few close below-above-below patterns
        let mut r = super::super::sctraub::tests::bars(3000);
        let (mut st, mut px) = (12345u64, 100.0f64);
        for b in r.iter_mut() {
            st = st.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let ch = ((st >> 33) as f64 / (1u64 << 31) as f64 - 0.5) * 3.;
            b.open = px; px += ch; b.close = px; b.high = b.open.max(b.close) + 0.4; b.low = b.open.min(b.close) - 0.4;
        }
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() >= 3 && t.iter().any(|q| q.dir > 0.) && t.iter().any(|q| q.dir < 0.), "{}", t.len());
        let d3 = |i: usize| (x.c[i - 5] + x.c[i - 4] + x.c[i - 3]) / 3.;
        for q in &t {
            let s = q.legs[0].i;
            assert_eq!(q.legs[0].px, x.c[s]);
            if q.dir < 0. { assert!(x.c[s] < d3(s) && x.c[s - 1] > d3(s - 1)); } else { assert!(x.c[s] > d3(s) && x.c[s - 1] < d3(s - 1)); }
            assert!(q.exit_i > s);
        }
        let f = run(FAIL, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!f.is_empty());
        for q in &f {
            let (s, j) = (q.legs[0].i, q.exit_i);
            assert_eq!(q.legs[0].px, x.c[s]);
            let side = |k: usize| q.dir * (x.c[k] - (x.c[k - 5] + x.c[k - 4] + x.c[k - 3]) / 3.);
            assert!(j > s && (s + 1..j).all(|k| side(k) >= 0.) && (q.open || side(j) < 0.));
        }
        assert!(f.windows(2).all(|w| w[1].legs[0].i > w[0].exit_i));
    }
}
