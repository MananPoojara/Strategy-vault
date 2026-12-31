//! Matthew McCall and Mark Whistler, 'The Swing Trader's Bible' (Wiley 2008): ch.6 'Strategy 2: The RSI Indicator' (printed pp.55-58, RSI crossover RSIX) and
//! ch.5 'Strategy 1: Take the Trends to Pieces' (printed pp.49-51, short-term 21-EMA envelope reversals).
//! Book id `mcsb`. Lane K1 (catalogue-1214, D000708). Independent reference authors/needs-data-1224/k1-978-mcsb_ref.py (env).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::apta::ema;
use super::rbtie::{mk, target_trades};

pub const BOOK: &str = "mcsb";
const RSIX: &str = "mcsb_rsix";
const ENV: &str = "mcsb_env21";
const BRK: &str = "mcsb_breakout20";

const NOTE_BRK: &str = "[NOT APPLIED: the book's 'money stream (three-month range) in the top 50 percent' filter is proprietary (Worden) and is left out, so this is wider than the printed scan] The book prints (pp.144-147): 'Average volume of at least 100,000 shares traded daily'; a breakout formula over the past 20 sessions below .15 and a close above the 20-session high; 'If the stock gaps open higher by more than 3 percent, it should not be bought', and a lower gap back below the breakout point 'will also nullify the trade idea'; a stop loss 'approximately 1 to 2 percent below the breakout level'; 'A 2 percent trailing stop loss is a good gauge to use after the stock begins to move higher'. Readings: (1) the formula is printed without brackets around High + Low and is read as range / midpoint; (2) the 20 sessions are the ones before the signal day; (3) average volume is taken over those same 20 sessions (no window printed); (4) entry at the next open; the 3 percent gap is measured from the signal close; (5) the stop is 1 percent below the breakout level (2 as option); (6) the 2 percent trail runs from the highest high of finished days since entry, the entry day included, and the higher of the two stops is used; a gap through it fills at the open. The book adds a look at futures before buying, a judgement that is not applied.";

const NOTE_RSIX: &str = "[Declared adaptation (R4 #340) + 2 card-specific unstated choices] The book prints (p.56) 'We use the nine-day RSI', the RSI crossover buy signal (RSIX) 'occurs when the RSI moves out of oversold territory (0 to 30) and back into the neutral zone (31 to 69)' and (p.58) the RSIX sell signal 'occurs when the RSI line moves from overbought territory (70 to 100) back into the neutral zone (31 to 69)', which 'can indicate when it is time to take the profit and sell'. Long only: the sell signal as a short is the counter-trend alternative the book names and is not coded. The book says a signal alone is not sufficient and wants a second indicator (moving average or trend line); that confirmation is a judgement and is not applied. Unstated: (1) RSI uses Wilder smoothing (the book prints the formula with 'average of x periods up closes'); (2) fill at the close of the signal day and no protective stop (the book gives none for this signal). The book's examples are single stocks and the NASDAQ Composite; run on actual indices (NSE indices, SPX / NDX / DJI) as a declared adaptation.";
const NOTE_ENV: &str = "[Declared adaptation (R4 #340) + 6 card-specific unstated choices] The book prints (pp.49-51): short-term envelopes use a 21-EMA with envelopes 'around 5 to 15 percent' ('5 percent is the general protocol'); the stock must 'actually touch, or pierce, the upper or lower envelope and then confirm a reversal with an open and close (following the last day that pierced the envelope) off the envelope', 'using the final band-piercing high or low as the stop' and 'always taking profits when the stock hits the opposite envelope'. Short at the upper band, long at the lower. The confirming day is a later day that opens and closes inside the envelopes and does not itself touch that envelope; a day that touches is the new last piercing day. The book says each stock has its own 'magical envelope percentage'; 5 is the default and is a parameter. Unstated or conflicting: (1) p.51 also words the confirmation as above or below 'the final envelope piercing candle'; p.50 and p.51 (third trade) say off the envelope, which is used; (2) p.50 says '21-SMA', p.49 and the figure a 21-EMA, which is used; (3) entry at the close of the confirming day; (4) the stop is not ratcheted: pp.50-51 refer to Chapter 2, whose ratchet (the previous day's low less 'a few cents') is to be used only when breakout momentum is significant, a judgement with no rule; it fills at the stop or at the open beyond it; (5) the target is the opposite envelope as of the previous close, filled there or at the open beyond it; (6) a later touch of the other envelope replaces the waiting setup, and a day touching both leaves none. The book's examples are single stocks; run on actual indices (NSE indices, SPX / NDX / DJI) as a declared adaptation.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, dir, rules, notes| StrategyDef { id, name, group: "McCall & Whistler · The Swing Trader's Bible", session: 0, dir, status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None };
    vec![
        d(RSIX, "McCall & Whistler RSI crossover (RSIX): buy when the 9-day RSI crosses back above 30, sell when it falls back below 70", "Long",
          &["E|\"the RSI crossover buy signal (RSIX), which occurs when the RSI moves out of oversold territory (0 to 30) and back into the neutral zone (31 to 69)\" (p.56)", "X|\"The RSIX sell signal occurs when the RSI line moves from overbought territory (70 to 100) back into the neutral zone\" (p.58)"], NOTE_RSIX),
        d(ENV, "McCall & Whistler 21-EMA envelope reversal: fade a confirmed pierce of the 5% envelope, stop at the piercing extreme, target the opposite envelope", "Long/Short",
          &["E|Pierce the upper (short) or lower (long) envelope, then 'confirm a reversal with an open and close (following the last day that pierced the envelope) off the envelope' (p.50)", "X|\"using the final band-piercing high or low as the stop\"; \"always taking profits when the stock hits the opposite envelope\" (pp.51)"], NOTE_ENV),
        StrategyDef { needs_volume: true, ..d(BRK, "McCall & Whistler breakout scan: buy the open after a close above a tight 20-session range, 1% stop under the level, 2% trailing stop", "Long",
          &["E|Average volume at least 100,000, 20-session range under 15% of its midpoint, close above the prior 20-session high; buy the next open unless it gaps up over 3% or back below the level (pp.145-146)", "X|Stop \"approximately 1 to 2 percent below the breakout level\", then \"A 2 percent trailing stop loss\" (pp.146-147)"], NOTE_BRK) },
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id { RSIX => Some((RSIX, "McCall RSIX", "RSI cross out of the extremes")), ENV => Some((ENV, "McCall 21-EMA envelope", "envelope reversal")), BRK => Some((BRK, "McCall breakout scan", "20-session breakout")), _ => None }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        RSIX => Some(vec![p("n", "RSI period (printed 9)", 9., 2., 30., 1.), p("lo", "Oversold level (printed 30)", 30., 5., 45., 1.), p("hi", "Overbought level (printed 70)", 70., 55., 95., 1.)]),
        ENV => Some(vec![p("pct", "Envelope, % of the 21-EMA (printed 5, range 5-15)", 5., 1., 15., 0.5), p("n", "EMA period (printed 21)", 21., 5., 60., 1.)]),
        BRK => Some(vec![p("stop", "Initial stop, % below the breakout level (printed 1 to 2)", 1., 0.5, 3., 0.5), p("trail", "Trailing stop, % below the highest high (printed 2)", 2., 0.5, 10., 0.5)]),
        _ => None,
    }
}

fn breakout(x: &Ctx, from: usize, to: usize, stop: f64, trail: f64) -> Vec<Trade> {
    let (mut out, mut s) = (Vec::new(), from.max(20));
    while s < to {
        let w = s - 20..s;
        let hi = x.h[w.clone()].iter().fold(f64::MIN, |a, &b| a.max(b));
        let lo = x.l[w.clone()].iter().fold(f64::MAX, |a, &b| a.min(b));
        let vol: Option<f64> = x.r[w].iter().map(|r| r.volume).sum();
        let (i, c) = (s + 1, x.c[s]);
        let o = x.o[i];
        if !(vol.is_some_and(|v| v / 20. >= 100_000.) && (hi - lo) / ((hi + lo) / 2.) < 0.15 && c > hi && o <= c * 1.03 && o >= hi) { s += 1; continue; }
        let (mut level, mut peak, mut exit) = (hi * (1. - stop), f64::MIN, (to, x.c[to], "open", true));
        for k in i..=to {
            level = level.max(peak * (1. - trail));
            if x.l[k] <= level { exit = (k, x.o[k].min(level), "stop", false); break; }
            peak = peak.max(x.h[k]);
        }
        out.push(mk(1.0, i, o, "open", exit.0, exit.1, exit.2, exit.3, exit.0));
        if exit.3 { break; }
        s = exit.0; // the exit day's close may signal again
    }
    out
}

pub fn rsix_targets(rsi: &[f64], lo: f64, hi: f64) -> Vec<i8> {
    let mut t = vec![0i8; rsi.len()];
    for i in 1..rsi.len() {
        t[i] = t[i - 1];
        if rsi[i].is_nan() || rsi[i - 1].is_nan() { continue; }
        if t[i] == 0 && rsi[i - 1] <= lo && rsi[i] > lo { t[i] = 1; }
        else if t[i] == 1 && rsi[i - 1] >= hi && rsi[i] < hi { t[i] = 0; }
    }
    t
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !matches!(id, RSIX | ENV | BRK) || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    if id == RSIX {
        let rsi = x.rsi_n(g("n", 9.) as usize);
        let t = rsix_targets(&rsi, g("lo", 30.), g("hi", 70.));
        return Some(target_trades(x, &t, from, to, false, "RSI back below 70"));
    }
    if id == BRK { return Some(breakout(x, from, to, g("stop", 1.) / 100., g("trail", 2.) / 100.)); }
    let (pct, n) = (g("pct", 5.) / 100., g("n", 21.) as usize);
    let e = ema(&x.c, n);
    let gt = |a: f64, b: f64| crate::connors::dm_gt(a, b, b);
    let touch = |k: usize| (!gt(x.l[k], e[k] * (1. - pct)), !gt(e[k] * (1. + pct), x.h[k])); // (lower, upper), R4 #924
    // the waiting setup is the last day that touched one envelope; a day touching both leaves none
    let after = |pend: Option<(f64, usize)>, k: usize| match touch(k) {
        (true, false) => Some((1.0, k)),
        (false, true) => Some((-1.0, k)),
        (true, true) => None,
        _ => pend,
    };
    let (mut out, mut i) = (Vec::new(), from.max(n));
    if i > to { return Some(out); }
    let mut pend = after(None, i);
    i += 1;
    while i <= to {
        let (up, dn) = (e[i] * (1. + pct), e[i] * (1. - pct));
        let inside = |v: f64| gt(v, dn) && gt(up, v);
        // R4 #980: the confirming day is off the envelope altogether; a day that touches is the new last piercing day
        let confirmed = pend.filter(|&(d, _)| inside(x.o[i]) && inside(x.c[i]) && !(if d > 0. { touch(i).0 } else { touch(i).1 }));
        let Some((dir, p)) = confirmed else { pend = after(pend, i); i += 1; continue };
        let (entry, stop) = (x.c[i], if dir > 0. { x.l[p] } else { x.h[p] });
        let mut exit = (to, x.c[to], "open", true);
        for k in i + 1..=to {
            let (u, d) = (e[k - 1] * (1. + pct), e[k - 1] * (1. - pct)); // R4 #978: the line known before the open, not one holding today's close
            if dir > 0. {
                if x.l[k] <= stop { exit = (k, x.o[k].min(stop), "stop at the piercing low", false); break; }
                if x.h[k] >= u { exit = (k, x.o[k].max(u), "opposite (upper) envelope", false); break; }
            } else {
                if x.h[k] >= stop { exit = (k, x.o[k].max(stop), "stop at the piercing high", false); break; }
                if x.l[k] <= d { exit = (k, x.o[k].min(d), "opposite (lower) envelope", false); break; }
            }
        }
        out.push(mk(dir, i, entry, "close", exit.0, exit.1, exit.2, exit.3, i));
        if exit.3 { break; }
        pend = after(None, exit.0); // no entry on the exit day; its touch starts the next setup
        i = exit.0 + 1;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rsix_buys_the_cross_above_30_and_sells_the_cross_below_70() {
        let rsi = [50., 25., 35., 60., 72., 68., 40.];
        assert_eq!(rsix_targets(&rsi, 30., 70.), vec![0, 0, 1, 1, 1, 0, 0]);
    }
    #[test]
    fn the_target_is_the_envelope_of_the_previous_close() {
        let mut r = super::super::sctraub::tests::bars(33);
        let mut set = |i: usize, o: f64, h: f64, l: f64, c: f64| { r[i].open = o; r[i].high = h; r[i].low = l; r[i].close = c; };
        for i in 0..30 { set(i, 100., 100., 100., 100.); }
        set(30, 100., 100., 94., 100.); // pierces the lower envelope
        set(31, 99., 100., 99., 99.); // confirms: long at 99
        set(32, 100., 105.1, 99., 105.1); // above yesterday's upper envelope, below the one holding today's close
        let t = run(ENV, &Ctx::new(&r, &r, &[]), 0, 32, &Params::new()).unwrap();
        assert!(!t[0].open && t[0].exit_px < 105., "{} {}", t[0].open, t[0].exit_px);
    }

    #[test]
    fn a_day_that_touches_cannot_confirm() {
        let row = |i: usize, o: f64, h: f64, l: f64, c: f64| crate::Row { ticker: "T".into(), date: format!("2020-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: o, high: h, low: l, close: c, volume: None };
        let mut r: Vec<_> = (0..30).map(|i| row(i, 100., 101., 99., 100.)).collect();
        r.push(row(30, 96., 96.5, 93., 94.)); // pierces the lower envelope (~94.5)
        r.push(row(31, 96., 97., 94., 96.)); // opens and closes inside, but the low touches again
        r.push(row(32, 96.5, 98., 96., 97.)); // clear of the envelope: confirms
        r.push(row(33, 97., 98., 96., 97.));
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ENV, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!((t.len(), t[0].legs[0].i), (1, 32));
        r.push(row(34, 95., 95.5, 93.5, 94.)); // stop = the low of the last piercing day (94), not of the first (93)
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ENV, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!((t[0].exit_i, t[0].reason.as_str()), (34, "stop at the piercing low"));
    }
    #[test]
    fn breakout_buys_the_open_and_trails_finished_highs_only() {
        let row = |i: usize, o: f64, h: f64, l: f64, c: f64| crate::Row { ticker: "T".into(), date: format!("2020-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: o, high: h, low: l, close: c, volume: Some(200_000.) };
        let mut r: Vec<_> = (0..20).map(|i| row(i, 100., 101., 99., 100.)).collect();
        r.push(row(20, 100., 102.5, 100., 102.)); // closes above the 20-session high 101
        r.push(row(21, 102., 110., 101., 109.)); // entry at the open; its high does not trail on the same day
        r.push(row(22, 109., 109., 107., 108.)); // trail 107.8 from the 110 high
        let x = Ctx::new(&r, &r, &[]);
        let t = run(BRK, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!((t.len(), t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].signal_i), (1, 21, 102., 22, 22));
        assert!((t[0].exit_px - 107.8).abs() < 1e-9);
    }
    #[test]
    fn envelope_runs() {
        let r = super::super::sctraub::tests::bars(600);
        let x = Ctx::new(&r, &r, &[]);
        for id in [RSIX, ENV] { let t = run(id, &x, 0, r.len() - 1, &Params::new()).unwrap(); assert!(t.iter().all(|q| q.legs[0].i <= q.exit_i)); }
    }
}
