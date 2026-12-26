//! Matthew McCall and Mark Whistler, 'The Swing Trader's Bible' (Wiley 2008): ch.6 'Strategy 2: The RSI Indicator' (printed pp.55-58, RSI crossover RSIX) and
//! ch.5 'Strategy 1: Take the Trends to Pieces' (printed pp.49-51, short-term 21-EMA envelope reversals).
//! Book id `mcsb`. Lane K1 (catalogue-1214, D000708). Independent reference authors/needs-data-1224/k1-978-mcsb_ref.py (env).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::apta::ema;
use super::rbtie::{mk, target_trades};

pub const BOOK: &str = "mcsb";
const RSIX: &str = "mcsb_rsix";
const ENV: &str = "mcsb_env21";

const NOTE_RSIX: &str = "[Declared adaptation (R4 #340) + 2 card-specific unstated choices] The book prints (p.56) 'We use the nine-day RSI', the RSI crossover buy signal (RSIX) 'occurs when the RSI moves out of oversold territory (0 to 30) and back into the neutral zone (31 to 69)' and (p.58) the RSIX sell signal 'occurs when the RSI line moves from overbought territory (70 to 100) back into the neutral zone (31 to 69)', which 'can indicate when it is time to take the profit and sell'. Long only: the sell signal as a short is the counter-trend alternative the book names and is not coded. The book says a signal alone is not sufficient and wants a second indicator (moving average or trend line); that confirmation is a judgement and is not applied. Unstated: (1) RSI uses Wilder smoothing (the book prints the formula with 'average of x periods up closes'); (2) fill at the close of the signal day and no protective stop (the book gives none for this signal). The book's examples are single stocks and the NASDAQ Composite; run on actual indices (NSE indices, SPX / NDX / DJI) as a declared adaptation.";
const NOTE_ENV: &str = "[Declared adaptation (R4 #340) + 6 card-specific unstated choices] The book prints (pp.49-51): short-term envelopes use a 21-EMA with envelopes 'around 5 to 15 percent' ('5 percent is the general protocol'); the stock must 'actually touch, or pierce, the upper or lower envelope and then confirm a reversal with an open and close (following the last day that pierced the envelope) off the envelope', 'using the final band-piercing high or low as the stop' and 'always taking profits when the stock hits the opposite envelope'. Short at the upper band, long at the lower. The confirming day is a later day that opens and closes inside the envelopes and does not itself touch that envelope; a day that touches is the new last piercing day. The book says each stock has its own 'magical envelope percentage'; 5 is the default and is a parameter. Unstated or conflicting: (1) p.51 also words the confirmation as above or below 'the final envelope piercing candle'; p.50 and p.51 (third trade) say off the envelope, which is used; (2) p.50 says '21-SMA', p.49 and the figure a 21-EMA, which is used; (3) entry at the close of the confirming day; (4) the stop is not ratcheted: pp.50-51 refer to Chapter 2, whose ratchet (the previous day's low less 'a few cents') is to be used only when breakout momentum is significant, a judgement with no rule; it fills at the stop or at the open beyond it; (5) the target is the opposite envelope as of the previous close, filled there or at the open beyond it; (6) a later touch of the other envelope replaces the waiting setup, and a day touching both leaves none. The book's examples are single stocks; run on actual indices (NSE indices, SPX / NDX / DJI) as a declared adaptation.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, dir, rules, notes| StrategyDef { id, name, group: "McCall & Whistler · The Swing Trader's Bible", session: 0, dir, status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None };
    vec![
        d(RSIX, "McCall & Whistler RSI crossover (RSIX): buy when the 9-day RSI crosses back above 30, sell when it falls back below 70", "Long",
          &["E|\"the RSI crossover buy signal (RSIX), which occurs when the RSI moves out of oversold territory (0 to 30) and back into the neutral zone (31 to 69)\" (p.56)", "X|\"The RSIX sell signal occurs when the RSI line moves from overbought territory (70 to 100) back into the neutral zone\" (p.58)"], NOTE_RSIX),
        d(ENV, "McCall & Whistler 21-EMA envelope reversal: fade a confirmed pierce of the 5% envelope, stop at the piercing extreme, target the opposite envelope", "Long/Short",
          &["E|Pierce the upper (short) or lower (long) envelope, then 'confirm a reversal with an open and close (following the last day that pierced the envelope) off the envelope' (p.50)", "X|\"using the final band-piercing high or low as the stop\"; \"always taking profits when the stock hits the opposite envelope\" (pp.51)"], NOTE_ENV),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id { RSIX => Some((RSIX, "McCall RSIX", "RSI cross out of the extremes")), ENV => Some((ENV, "McCall 21-EMA envelope", "envelope reversal")), _ => None }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        RSIX => Some(vec![p("n", "RSI period (printed 9)", 9., 2., 30., 1.), p("lo", "Oversold level (printed 30)", 30., 5., 45., 1.), p("hi", "Overbought level (printed 70)", 70., 55., 95., 1.)]),
        ENV => Some(vec![p("pct", "Envelope, % of the 21-EMA (printed 5, range 5-15)", 5., 1., 15., 0.5), p("n", "EMA period (printed 21)", 21., 5., 60., 1.)]),
        _ => None,
    }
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
    if !matches!(id, RSIX | ENV) || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    if id == RSIX {
        let rsi = x.rsi_n(g("n", 9.) as usize);
        let t = rsix_targets(&rsi, g("lo", 30.), g("hi", 70.));
        return Some(target_trades(x, &t, from, to, false, "RSI back below 70"));
    }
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
    fn envelope_runs() {
        let r = super::super::sctraub::tests::bars(600);
        let x = Ctx::new(&r, &r, &[]);
        for id in [RSIX, ENV] { let t = run(id, &x, 0, r.len() - 1, &Params::new()).unwrap(); assert!(t.iter().all(|q| q.legs[0].i <= q.exit_i)); }
    }
}
