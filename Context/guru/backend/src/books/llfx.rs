//! "Lazy Larry Forex" (LLarryFX.pdf, 2011 eBook), pp.10-14 (pdf): Awesome Oscillator direction filter + MACD(4,6,4) dip below / back above zero, entry on a break of the signal candle,
//! stop beyond the entry candle, 1.5:1 target. Book id `llfx`. Catalogue D042543, audit report authors/catalog-1214/audit-reads/reports/D042543.md. Lane K6, 20 Dec 2026 (lead 02:26).
//! The book works "on any timeframe... intraday, 4-hour or daily" (p.14); run here on the Norgate daily currency futures (R4 #381/#476).
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "llfx";
const ID: &str = "llfx_ao_macd";
const PIP: f64 = 0.0001;

const NOTE: &str = "[HELD, NotTestable (lead REV-1220a): (a) the honest count of unstated readings is 6 to 7, more than 4 (the pips figure is used twice, the buy candle and 'all this time' are two readings, stop timing and target base are two); (b) the stop and target touch in one bar too often on the Euro future (same-bar share above 5 percent, #175/#494); (c) the card re-entered on the exit bar of the previous trade from a signal raised while the position was open (fixed in code; the hold stands)] Printed (pp.10-14): the Awesome Oscillator above zero allows buys only, below zero sells only; for a buy the MACD(4,6,4) is above zero, crosses below and back above zero (the signal), 'but only if the Awesome Oscillator has been ABOVE the 0.0 line all this time'; 'I enter only when the high of a buy candle is broken by a few pips' (sell: the low); stop 'below the low (or high) of the entry candle'; profit taken at 1.5 times the risk. Indicators are the published ones (not counted): AO = 5-bar minus 34-bar simple average of the bar midpoint; MACD line = EMA(4) minus EMA(6) of the close (the signal-line length 4 is not used by the rule). Readings: (1) 'a few pips' = 3 pips (parameter pips, 0 to 20; pip = 0.0001), used for the entry beyond the signal candle and for the stop beyond the entry candle; (2) the 'buy candle' is the bar on which the MACD closes back above zero, and 'all this time' = the AO above zero on every bar from the first MACD bar below zero to that bar (sell mirrored); (3) the entry order is a stop for the next bar only, filled at the level or at the open when the bar opens beyond it; (4) stop and 1.5R target are set from the entry candle's completed range, so they act from the bar AFTER the entry bar (the stop is at that bar's low less the same pips, so it cannot be hit in the entry bar; the target needs the bar's low, which is not known until its close); when one bar touches both stop and target the stop is taken. One position at a time (an engine convention): a signal raised while a trade is open is dropped, and no entry is placed on the exit bar of the previous trade (a signal bar is on or after the exit bar). NOT coded: the daily-range filter (p.13, 'almost certainly not take a trade' = discretionary) and the candle-shadow tip (p.15); the London-session filter is for intraday bars only (p.11). Runs on Norgate Euro FX, British pound, Swiss franc, Australian dollar and Canadian dollar futures (back-adjusted daily bars); the yen future is left out because its quote is not in the 0.0001 pip. The book prints no results table, only EURUSD 30-minute chart examples (pp.17-20), so there is no figure to compare with.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Lazy Larry: Awesome Oscillator direction, MACD(4,6,4) dip and return through zero, stop-entry beyond the signal candle, 1.5R target", group: "The Strategy \u{b7} Rules, Tips & Tricks", dir: "Long/Short", status: Status::NotTestable("held: more than 4 readings (6 to 7), same-bar share of stop and target above 5 percent on the Euro future, re-entry on the exit bar (fixed)"),
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
            "F|Awesome Oscillator above 0.0 = buys only, below 0.0 = sells only (p.10); a buy signal: the MACD(4,6,4) above zero crosses below and back above zero while the AO stayed above zero (p.10; sell mirrored, p.12)",
            "E|\"I enter only when the high of a buy candle is broken by a few pips. Similarly I enter only when the low of a sell candle is broken by a few pips.\" (p.13)",
            "X|\"The stoploss is easy ... below the low (or high) of the entry candle\" (p.14); \"taking profit at a R:R of 1.5:1. For example, if I'm risking 20 pips, I'll take profit at 30 pips\" (p.14)",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((BOOK, "Lazy Larry AO + MACD", "AO filter, MACD(4,6,4), 1.5R")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![ParamDef { key: "pips", label: "'A few pips' beyond the signal high/low and the entry low/high (3; pip = 0.0001)", def: 3., min: 0., max: 20., step: 1. }])
}

fn ema(v: &[f64], n: usize) -> Vec<f64> {
    let a = 2.0 / (n as f64 + 1.0);
    let mut o = Vec::with_capacity(v.len());
    for (i, &x) in v.iter().enumerate() { o.push(if i == 0 { x } else { o[i - 1] + a * (x - o[i - 1]) }); }
    o
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let off = p.get("pips").copied().filter(|v| v.is_finite()).unwrap_or(3.).max(0.) * PIP;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let n = c.len();
    let (e4, e6) = (ema(c, 4), ema(c, 6));
    let macd: Vec<f64> = (0..n).map(|i| e4[i] - e6[i]).collect();
    let mid: Vec<f64> = (0..n).map(|i| (h[i] + l[i]) / 2.).collect();
    let sm = |i: usize, k: usize| mid[i + 1 - k..=i].iter().sum::<f64>() / k as f64;
    let ao = |i: usize| sm(i, 5) - sm(i, 34);
    // signal at bar s: +1 / -1 or 0
    let signal = |s: usize| -> f64 {
        if s < 40 { return 0.; }
        let d = if macd[s] > 0. && macd[s - 1] < 0. { 1. } else if macd[s] < 0. && macd[s - 1] > 0. { -1. } else { return 0. };
        let mut k = s - 1; // walk back over the opposite-side run
        while k > 0 && macd[k] * d < 0. { k -= 1; }
        if k < 32 || macd[k] * d <= 0. { return 0.; } // no bar on the signal side before the run (or an exact zero)
        if (k + 1..=s).all(|j| ao(j) * d > 0.) { d } else { 0. }
    };
    let mut out: Vec<Trade> = Vec::new();
    // open trade: (dir, entry bar, entry px, signal bar, stop, target)
    let mut cur: Option<(f64, usize, f64, usize, f64, f64)> = None;
    for i in from.max(41)..=to {
        if let Some((d, e, px, s, stop, tgt)) = cur {
            if i > e {
                let (hit_stop, hit_tgt) = if d > 0. { (l[i] <= stop, h[i] >= tgt) } else { (h[i] >= stop, l[i] <= tgt) };
                let gap_stop = if d > 0. { o[i] <= stop } else { o[i] >= stop };
                let gap_tgt = if d > 0. { o[i] >= tgt } else { o[i] <= tgt };
                let ex = if gap_stop { Some((o[i], "stop")) } else if gap_tgt { Some((o[i], "target")) } else if hit_stop { Some((stop, "stop")) } else if hit_tgt { Some((tgt, "target")) } else { None };
                if let Some((xp, why)) = ex {
                    out.push(Trade { dir: d, legs: vec![Leg { i: e, px, w: 1. }], exit_i: i, exit_px: xp, reason: why.into(), entry_kind: "stop", signal_i: s, open: false, exits: vec![] });
                    cur = None;
                }
            }
            continue; // in a trade, or just exited: no order is placed on the exit bar (the signal bar must be on or after it)
        }
        let s = i - 1;
        let d = signal(s);
        if d == 0. { continue; }
        let lv = if d > 0. { h[s] + off } else { l[s] - off };
        let fill = if d > 0. { if o[i] >= lv { Some(o[i]) } else if h[i] >= lv { Some(lv) } else { None } } else if o[i] <= lv { Some(o[i]) } else if l[i] <= lv { Some(lv) } else { None };
        if let Some(px) = fill {
            let stop = if d > 0. { l[i] - off } else { h[i] + off };
            let risk = (px - stop).abs();
            cur = Some((d, i, px, s, stop, px + d * 1.5 * risk));
        }
    }
    if let Some((d, e, px, s, _, _)) = cur { if e < to { out.push(Trade { dir: d, legs: vec![Leg { i: e, px, w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "stop", signal_i: s, open: true, exits: vec![] }); } }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn entries_sit_beyond_the_signal_bar_and_exits_hit_stop_or_target() {
        let r = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 3, "{}", t.len());
        for q in &t {
            let (e, s) = (q.legs[0].i, q.signal_i);
            assert_eq!(e, s + 1);
            if q.dir > 0. { assert!(q.legs[0].px >= x.h[s] + 3. * PIP - 1e-12); } else { assert!(q.legs[0].px <= x.l[s] - 3. * PIP + 1e-12); }
            assert!(q.open || q.exit_i > e);
        }
        for w in t.windows(2) { assert!(w[1].signal_i >= w[0].exit_i && w[1].legs[0].i > w[0].exit_i, "entry on or before the previous exit bar"); }
        assert!(run("llfx_x", &x, 0, 5, &Params::new()).is_none());
    }
}
