//! "One Shot, One Kill Trading" (catalogue row D055448), Ch.12 "Combining the 15-Period MA and Fibonacci Expansions to Profit" (pdf pp.294-301; book pp.279-286; audit D055448.md). Book id `osok`.
//! Held card turned live (R4 #487b, K3 17 Dec 2026): short a failed rally to the declining 15-period moving average on the break of the previous day's low, stop above the rally high,
//! exit on a close above the previous high until a second pivot forms, then cover at the 1 x 1 Fibonacci expansion C - (A - B). Daily bars of an index or ETF (the book's example is the Nasdaq 100, Oct-Nov 2000).
use crate::connors::{claim, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "osok";
const ID: &str = "osok_ma15_fib_short";
const PB: &str = "osok_pullback3";
const BO: &str = "osok_blowoff_short";
const PB_NOTE: &str = "[Declared readings, R4 #1307] Printed: after three bars or more of pullback that hold above rising moving averages, buy when the previous bar's high is taken out (pdf 221), with a buy stop 20 cents above it (pdf 219). Readings: the averages are the 15 and 39 simple averages, each above its value of the day before (the book's 5 average is normally crossed by a three-bar pullback); pullback = three bars in a row each with a lower high than the bar before and lows above both averages; the order is good for one day and follows the newest bar. No exit is printed with this rule: the book's sign of a trend change, two closes in a row below the 39 average (pdf 241), is used, filled at the next open. NO STOP is printed with the rule and none is applied. The 20 cents is a dollar amount: applied to US symbols (also to US index points), one tick on Indian ones; on split-adjusted history it is not the same size as it was on the day. Daily bars, long only. No costs.";
const BO_NOTE: &str = "[Declared readings, R4 #1307] The author mostly uses this one on hourly or 13-minute charts and trades it smaller (pdf 144): these are DAILY bars at full size. Printed: after a run up of at least 7 to 10 periods, a blow-off bar closes in the lower 25 percent of its range (pdf 144); short when the previous day's low is taken out (pdf 146). Readings: run = the bar's high is the highest of the last 10 bars and at least 7 of the 10 bars before it closed up; the order is good for the next day only; stop above the blow-off bar's high, as in the book's worked short (pdf 300); cover when the trend changes to the upside, two closes in a row above the 39 average (pdf 241) after a close below it (after a parabolic run price starts far above the average), filled at the next open. Stop before entry is assumed possible: a bar reaching both is booked stopped out. Short only, daily bars. No costs.";
const NOTE: &str = "[Declared adaptation (R4 #340) + 4 counted unstated choices (#339/#468a), from the audit D055448.md] Printed (pdf 295, 300-301): in a declining market a rally reaches the declining 15-period moving average and fails (Nasdaq 100: high 3725, average 3676-3677); short when price takes out the previous day's low; the stop goes above the high (3725) or above the previous day's high (2913); until a second pivot forms exit on a close above the previous day's high; with the first run from the rally high A (3725) down to the low B (3291, 434 points) and a lower high C (3492) the 1 x 1 expansion target is C - (A - B) = 3058 and the short is covered there. Published: this one worked example, no trade list (K5 reproduced its numbers by hand on the vault Nasdaq 100 bars; our run does not claim to reproduce the example trade because the pivot rule below is a reading). Counted unstated choices: (1) the downtrend qualifier is the 15-day simple average of closes falling (below its previous value) with the day's close under it; (2) rallied to the average and failed = the day's high is at or above the average and its close is below it, and that day is the setup day (its high is A and is also the stop, which makes the two printed stops the same price); (3) pivot high C = a 3-day fractal (a high above the highs of the day before and the day after), confirmed at the close of the day after, taken after the lowest low B since entry; (4) the entry is a sell stop at the setup day's low placed for the next day only (filled at the open if it opens through it), the stop is hit first if both levels trade in one bar. Conventions: the book's 'put your sell stop 20 cents under the previous low' (pdf 219) is an optional unattended-order offset for a stock order, not part of the worked rule 'short when the price takes out the previous low', and it does not transfer to index points, so it is not applied (the order sits at the low itself); one position at a time, no adding, exits on a close above the previous high are filled at the next open, the stop and the target at their price (at the open if the bar gaps through), a position still open at the end is marked at the last close. Short only, as the book illustrates (the long side is said to mirror it and is not coded). Index and ETF daily bars only. No costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "15-period average failed rally short with a 1 x 1 Fibonacci expansion target (daily index)", group: "Index swing trading", session: 0,
        dir: "Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|Declining market: the 15-period simple average of closes is falling and a rally reaches it and fails (the day's high at or above the average, the close below it) (pdf 295)",
            "E|Short when price takes out the previous day's low; stop above the rally high, the previous day's high (pdf 300)",
            "X|Until a second pivot forms exit on a close above the previous day's high; then cover at C - (A - B), the 1 x 1 expansion of the first run (pdf 300-301)",
        ],
        notes: NOTE, claim: claim("one worked example, Nasdaq 100 Oct-Nov 2000", "n/a", "target 3058 from C 3492, A 3725, B 3291 (illustration)", "days to weeks", "NASDAQ 100, 2000") },
    StrategyDef { id: PB, name: "Buy the previous high after a three-bar pullback above rising averages (daily)", group: "Swing trading", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|The 15 and 39 simple averages are rising and three or more bars in a row have lower highs, all lows above both averages (pdf 221)",
            "E|Buy stop 20 cents above the previous bar's high (pdf 219, 221)",
            "X|Two closes in a row below the 39 average, out at the next open; no stop is printed (pdf 241)",
        ],
        notes: PB_NOTE, claim: claim("no figure printed for this rule", "n/a", "n/a", "days to weeks", "US stocks and indices") },
    StrategyDef { id: BO, name: "Short the day after a blow-off reversal bar (daily)", group: "Swing trading", session: 0,
        dir: "Short", status: Status::NotTestable("held by R4 #175/#240: on daily bars one day can take out both the previous low (entry) and the previous high (stop), in an unknown order, in 5.4% to 17.9% of trades (limit 5%; SPX, NDX, DJI, SPY, QQQ, AAPL, MSFT, IBM, KO)"), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|Highest high of 10 bars after at least 7 up closes in the 10 bars before, close in the lower 25 percent of the range (pdf 144)",
            "E|Short when price takes out that bar's low, next day only (pdf 146)",
            "X|Stop above that bar's high; cover on two closes above the 39 average after a close below it (pdf 241, 300)",
        ],
        notes: BO_NOTE, claim: claim("no figure printed for this rule", "n/a", "n/a", "days to weeks", "US stocks") }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { match id {
        ID => Some(("osok", "15 MA and Fibonacci expansion", "1 x 1 expansion target")),
        PB => Some(("osok", "Three-bar pullback", "buy the previous high above rising 15 and 39 averages")),
        BO => Some(("osok", "Blow-off reversal", "short the low of a bar closing in its lower quarter after a run")),
        _ => None,
    }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    match id {
        ID => Some(vec![ParamDef { key: "n", label: "Moving average length (15)", def: 15., min: 5., max: 60., step: 1. },
            ParamDef { key: "fall", label: "1 = only after a 5 to 8 day fall and a 2 to 4 day rally (pdf 143)", def: 0., min: 0., max: 1., step: 1. }]),
        PB | BO => Some(vec![]),
        _ => None,
    }
}
fn sma(c: &[f64], n: usize) -> Vec<f64> {
    let mut v = vec![f64::NAN; c.len()];
    let mut s = 0.;
    for i in 0..c.len() { s += c[i]; if i >= n { s -= c[i - n]; } if i + 1 >= n { v[i] = s / n as f64; } }
    v
}
/// pdf 143: the rally to the average lasts 2.5 to 3.5 days (read 2 to 4) after a fall of 5 to 8 days.
fn after_fall(h: &[f64], l: &[f64], i: usize) -> bool {
    if i < 16 { return false; }
    let low = (i - 4..=i).fold(i - 4, |m, k| if l[k] < l[m] { k } else { m });
    let top = (low - 12..=low).fold(low - 12, |m, k| if h[k] > h[m] { k } else { m });
    (2..=4).contains(&(i - low)) && (5..=8).contains(&(low - top)) && (top..low).all(|k| l[k] >= l[low])
}
/// The two cards of R4 #1307.
fn run_new(x: &Ctx, from: usize, to: usize, long: bool) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let (s15, s39) = (sma(c, 15), sma(c, 39));
    // 20 cents on US symbols, one tick on Indian ones
    let india = x.native_market == Some(crate::baskets::Market::India) || x.r.first().is_some_and(|r| r.ticker.starts_with("NIFTY"));
    let off = if india { x.market_tick() } else { 0.20 };
    let setup = |t: usize| if long {
        t >= 40 && s15[t - 1] > s15[t - 2] && s39[t - 1] > s39[t - 2] && (t - 3..t).all(|k| h[k] < h[k - 1] && l[k] > s15[k] && l[k] > s39[k])
    } else {
        let s = t - 1;
        t >= 12 && h[s] > l[s] && c[s] <= l[s] + 0.25 * (h[s] - l[s]) && (s - 9..s).all(|k| h[k] <= h[s]) && (s - 10..s).filter(|&k| c[k] > c[k - 1]).count() >= 7
    };
    let mut out = vec![];
    let mut t = from + 1;
    while t <= to {
        if !setup(t) { t += 1; continue; }
        let trig = if long { h[t - 1] + x.dollars(t, off) } else { l[t - 1] };
        let (gap, hit) = if long { (o[t] >= trig, h[t] >= trig) } else { (o[t] < trig, l[t] < trig) };
        if !hit { t += 1; continue; }
        let (ep, kind) = if gap { (o[t], "open") } else { (trig, "stop") };
        let stop = if long { f64::INFINITY } else { h[t - 1] };
        let mut below = false; // short only: a close under the 39 average, so that two closes above it are a change of trend
        let (mut j, mut exit) = (t, None);
        while j <= to {
            if !long && h[j] > stop { exit = Some((j, if j > t && o[j] > stop { o[j] } else { stop }, "stop above the blow-off bar's high", j)); break; }
            let turned = if long { c[j] < s39[j] && c[j - 1] < s39[j - 1] } else { below && c[j] > s39[j] && c[j - 1] > s39[j - 1] };
            if turned && j < to { exit = Some((j + 1, o[j + 1], "two closes beyond the 39 average", j)); break; }
            below |= c[j] < s39[j];
            j += 1;
        }
        let open = exit.is_none();
        let (xi, xp, why, sig) = exit.unwrap_or((to, c[to], "open", to));
        out.push(Trade { dir: if long { 1. } else { -1. }, legs: vec![Leg { i: t, px: ep, w: 1. }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: kind, signal_i: sig, open, exits: vec![] });
        t = xi + 1;
    }
    out
}
fn mk(ei: usize, ep: f64, xi: usize, xp: f64, why: &str, open: bool, sig: usize, kind: &'static str) -> Trade {
    Trade { dir: -1., legs: vec![Leg { i: ei, px: ep, w: 1. }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: kind, signal_i: sig, open, exits: vec![] }
}
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if ![ID, PB, BO].contains(&id) || from >= to || to >= x.r.len() { return None; }
    if id != ID { return Some(run_new(x, from, to, id == PB)); }
    let fall = p.get("fall").copied().unwrap_or(0.) >= 0.5;
    let n = p.get("n").copied().unwrap_or(15.).round().max(2.) as usize;
    let sma = sma(&x.c, n);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out = vec![];
    let mut i = from.max(n);
    while i < to {
        // setup day i: declining average, rallied to it and failed
        if !(sma[i].is_finite() && sma[i - 1].is_finite() && sma[i] < sma[i - 1] && c[i] < sma[i] && h[i] >= sma[i] && (!fall || after_fall(h, l, i))) { i += 1; continue; }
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
    fn new_cards_fill_and_signal_bar() {
        let mut r = super::super::sctraub::tests::bars(60);
        for (i, b) in r.iter_mut().enumerate() { let c = 100.0 + i as f64; (b.ticker, b.open, b.high, b.low, b.close) = ("X".into(), c, c + 0.5, c - 0.5, c); }
        for i in 45..48 { let c = 144.0 - (i - 45) as f64; (r[i].open, r[i].high, r[i].low, r[i].close) = (c, c + 0.4, c - 0.4, c); } // three lower highs
        (r[48].open, r[48].high, r[48].low, r[48].close) = (142.0, 143.0, 141.8, 142.5); // takes out 142.4 + 0.20
        for i in 49..60 { (r[i].open, r[i].high, r[i].low, r[i].close) = (90.0, 90.5, 89.5, 90.0); }
        let x = Ctx::new(&r, &r, &[]);
        let t = run(PB, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!((t[0].legs[0].px - 142.6).abs() < 1e-9 && t[0].signal_i == 50 && t[0].exit_i == 51, "{t:?}");
        let mut r = super::super::sctraub::tests::bars(30);
        for (i, b) in r.iter_mut().enumerate() { let c = 100.0 + i as f64; (b.open, b.high, b.low, b.close) = (c, c + 0.5, c - 0.5, c); }
        (r[20].high, r[20].low, r[20].close) = (125.0, 118.0, 118.5); // blow-off bar
        (r[21].open, r[21].high, r[21].low) = (119.0, 126.0, 117.0); // entry and stop on one day
        let x = Ctx::new(&r, &r, &[]);
        let t = run(BO, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!((t[0].legs[0].px, t[0].exit_px, t[0].exit_i, t[0].signal_i), (118.0, 125.0, 21, 21), "{t:?}");
    }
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
