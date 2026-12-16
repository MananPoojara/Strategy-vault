//! Gil Morales and Chris Kacher, "Trade Like an O'Neil Disciple" (Wiley, 2010). Book id `kmtld`. Source (research share, read in place, read-only):
//! "Harshit sir/HARSHIT SIR_old share/study/Trade Like an O'Neil Disciple_ How We Made 18,000% in the Stock Market (Wiley Trading) ( PDFDrive ).pdf" (text layer, catalogue row D013513).
//! Pocket pivot (ch.5, printed p.131-133): "On the pocket pivot you want to see up-volume equal to or greater than the largest down-volume day over the prior 10 days",
//! bought only above the 50-day average. Exit by the Seven-Week Rule (printed p.173-174): a stock that holds its 10-day average for at least seven weeks is sold when it
//! "violates" the 10-day line, otherwise the 50-day line; violation = the first close below the average, then a trade below that day's intraday low.
//! The held catalogue entries kmtld_pocket_pivot / kmitc_seven_week (kmoneil.rs) stay: they describe the judgement-based full method; this card codes the printed volume signature and the printed Seven-Week Rule exit. Lane K3 (14 Dec 2026). Independent reference authors/conv-1123/K3/kmtld_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "kmtld";
const ID: &str = "kmtldpp_sevenweek";

const NOTE: &str = "[Counted unstated choices, 4 (R4 #339/#373/#400)] (1) The pocket pivot is judged at the close (the intraday volume is not known when it happens) and bought at the next open; an up day = close above the previous close, a down-volume day = close below the previous close, 'prior 10 days' = the 10 sessions before the signal day (the choppy-volume 11-15 day variant is not used). \
(2) The Seven-Week Rule is read as: the guide is the 50-day average until the close has stayed above the 10-day average for 35 sessions in a row since the entry, from then on the 10-day average (the book says 'tendency' without a count; 35 = seven weeks; the 10-week average the text names is not the one its own examples test). \
(3) Violation, as printed: the first close below the guide average sets the trigger at that day's intraday low; a later trade through that low sells at the low (at the open when gapped below); a close back above the guide average cancels the trigger. \
(4) The base-quality conditions (tight weekly closes, quiet volume before the pivot, constructive base, market direction, p.131-132) are chart judgements and are not applied; only the volume signature and the 50-day filter are coded. Long only, one position per stock, stocks only (needs volume).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Pocket pivot buy above the 50-day average, Seven-Week Rule sell guide (10-day or 50-day violation)", group: "Morales & Kacher · Trade like an O'Neil disciple", session: 0,
        dir: "Long", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"On the pocket pivot you want to see up-volume equal to or greater than the largest down-volume day over the prior 10 days. We call this the proper 'volume signature.'\" and \"pocket pivots should only be bought when they occur above the 50-day moving average\" (printed p.131-132)",
            "X|\"any stock that shows a tendency to hold above its [10-day] moving average for intervals of at least seven weeks should always be sold when it violates the 10-day moving average. Conversely, stocks that do not show this tendency should be sold when they violate their 50-day moving average\" (Seven-Week Rule, printed p.173)",
            "X|\"after the first day the price closed below the 10-day moving average, the stock must move below the intraday low of that first day to meet the definition of a moving average 'violation'\" (printed p.174)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("kmtld", "Trade Like an O'Neil Disciple", "pocket pivot, Seven-Week Rule")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![
        ParamDef { key: "vol_days", label: "Prior days for the largest down-volume day (printed 10)", def: 10., min: 5., max: 15., step: 1. },
        ParamDef { key: "weeks", label: "Sessions the 10-day line must hold to be the guide (printed seven weeks = 35)", def: 35., min: 10., max: 60., step: 5. },
    ])
}

fn sma(v: &[f64], n: usize) -> Vec<f64> {
    let mut out = vec![f64::NAN; v.len()];
    for i in n.saturating_sub(1)..v.len() { out[i] = v[i + 1 - n..=i].iter().sum::<f64>() / n as f64; }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (nv, hold) = (g("vol_days", 10.).max(1.) as usize, g("weeks", 35.).max(1.) as usize);
    let (o, l, c) = (&x.o, &x.l, &x.c);
    let (a10, a50) = (sma(c, 10), sma(c, 50));
    let vol: Vec<f64> = x.r.iter().map(|r| r.volume.unwrap_or(f64::NAN)).collect();
    let mut out: Vec<Trade> = Vec::new();
    // open position: entry bar, entry px, trigger (violation low, NaN = none), closes in a row above the 10-day line
    let mut pos: Option<(usize, f64, f64, usize)> = None;
    let mut pend = false;
    for t in 1..=to {
        if let Some((e, px, trig, run)) = pos {
            if t > e && trig.is_finite() && l[t] <= trig {
                let fill = if o[t] <= trig { o[t] } else { trig };
                out.push(Trade { dir: 1., legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: t, exit_px: fill, reason: "violation of the guide average".into(), entry_kind: "open", signal_i: t, open: false, exits: vec![] });
                pos = None;
            }
            let _ = run;
        }
        if pos.is_none() && pend && t > from { pos = Some((t, o[t], f64::NAN, 0)); }
        pend = false;
        if let Some((e, px, trig, run)) = pos {
            let guide = if run >= hold { a10[t] } else { a50[t] };
            let run2 = if a10[t].is_finite() && c[t] > a10[t] { run + 1 } else { 0 };
            let mut trig2 = trig;
            if guide.is_finite() {
                if c[t] < guide { if trig.is_nan() { trig2 = l[t]; } } else { trig2 = f64::NAN; }
            }
            pos = Some((e, px, trig2, run2));
        } else if t >= from && t >= 50 && c[t] > c[t - 1] && c[t] > a50[t] && vol[t].is_finite() {
            let mut mx = f64::NEG_INFINITY;
            let mut ok = true;
            for k in t - nv..t { if !vol[k].is_finite() { ok = false; break; } if c[k] < c[k - 1] { mx = mx.max(vol[k]); } }
            if ok && vol[t] >= mx { pend = true; }
        }
    }
    if let Some((e, px, _, _)) = pos { out.push(Trade { dir: 1., legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "open", signal_i: e, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kmtld_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        for w in t.windows(2) { assert!(w[1].legs[0].i >= w[0].exit_i); }
    }
}
