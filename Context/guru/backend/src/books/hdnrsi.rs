//! John Hayden, "RSI: The Complete Guide" (Traders Press 2004; catalogue row D055965). Book id `hdnrsi`. Momentum Discrepancy Reversal Points, Andrew Cardwell's pattern (printed pp.73-81, pdf 85-93, stops p.85/97):
//! an MDRP UP is an RSI trough lower than a prior RSI trough while the price (close) is higher; "locked in" once the RSI hooks up; target = (close at the later trough - close at the earlier trough) added to the
//! highest close between the two troughs; stop 2 or 3 ticks below the close of the MDRP bar; MDRP DOWN is the exact inverse. RSI is Wilder's 14-period RSI of closes (p.118). Lane K3 (16 Dec 2026).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;

pub const BOOK: &str = "hdnrsi";
const ID: &str = "hdnrsi_mdrp";

const NOTE: &str = "[5 counted unstated choices (#339/#400)] Printed: RSI(14) Wilder on closes; MDRP UP = a locked-in RSI trough (the RSI has hooked up) lower than a prior RSI trough while the close at the trough is higher; the entry is the market order once the formation is locked in; target = the close difference of the two troughs added to the highest close between them; stop 2 or 3 ticks away from the MDRP close; MDRP DOWN is the exact inverse (peaks, lowest close, subtracting); no time exit is printed, so a trade stays open until the stop or the target. Chosen: (1) an RSI trough (peak) is a bar whose RSI is below (above) both neighbours (a one-bar pivot, the 'hook'), confirmed on the next bar's close; (2) the prior trough is the most recent earlier trough within `lb` bars (default 15, the book's 'medium strength' limit; the book ranks 2-4 strong, 5-15 medium, over 16 weak and sets no maximum) that has the higher RSI and the lower close; (3) the fill is the next bar's open after the locking-in close (daily bars: the book names limit orders with no price); (4) the stop is `off` = 2 ticks of 0.01 below (above) the MDRP close (the book says 2 or 3 ticks). The Wilder RSI is seeded with the simple mean of the first 14 changes. The preferred 1:3 risk/reward and the 38.2% retracement filter are 'ideally'/'optional' in the book and are not applied; the exits are tested from the entry bar; a day that opens at or beyond the target exits at that open, otherwise the stop is tested first; the stop is taken at its level or the open when the bar opened through it; a signal is skipped when the next open is already beyond the target or the stop; the stop offset is an absolute 0.02 price units (2 cents), a negligible cushion on index-level prices (declared; the option `off` changes it); (5) one position at a time: a formation locking in at the close of the bar on which the previous trade ends is passed over. Daily bars of an index, ETF or stock are a declared application of a rule the book shows on futures at any timeframe (R4 #340); no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Momentum Discrepancy Reversal Points (MDRP) with RSI(14): enter when locked in, target from the close difference, stop 2 ticks from the MDRP close", group: "RSI reversal points", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"A Momentum Discrepancy Reversal Up (MDRP UP) occurs when the RSI value is lower than a prior RSI trough, and the price is higher. Until the RSI hooks up, the formation is a tentative MDRP UP. Once the RSI has hooked to the upside, the formation is a locked in MDRP UP\" (p.73); the MDRP DOWN is \"the exact inverse\"; RSI = Wilder's 14-period RSI of closes (p.118)",
            "E|\"The reversal signals tell us the direction of the trend, NOW is the time to enter the trade\": a market order once the formation is locked in (p.79, p.81)",
            "X|Target: the difference of the closes at the two RSI troughs added to the highest close between them (peaks: subtracted from the lowest close between them) (p.81); stop \"2 or 3 ticks away from these key prices\", the MDRP close (p.85)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("hdnrsi", "Hayden RSI MDRP", "Momentum Discrepancy Reversal Points")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("lb", "Longest distance to the prior RSI trough/peak, bars (book: 5-15 medium; no maximum printed)", 15., 4., 60., 1.), p("off", "Stop distance from the MDRP close, price units (2 ticks of 0.01; book 2 or 3 ticks)", 0.02, 0.01, 0.05, 0.01)])
}

fn wilder_rsi(c: &[f64], n: usize) -> Vec<f64> {
    let mut out = vec![f64::NAN; c.len()];
    if c.len() <= n { return out; }
    let (mut ag, mut al) = (0., 0.);
    for i in 1..=n { let d = c[i] - c[i - 1]; if d > 0. { ag += d } else { al -= d } }
    ag /= n as f64; al /= n as f64;
    out[n] = if al == 0. { 100. } else { 100. - 100. / (1. + ag / al) };
    for i in n + 1..c.len() {
        let d = c[i] - c[i - 1];
        ag = (ag * (n as f64 - 1.) + d.max(0.)) / n as f64; al = (al * (n as f64 - 1.) + (-d).max(0.)) / n as f64;
        out[i] = if al == 0. { 100. } else { 100. - 100. / (1. + ag / al) };
    }
    out
}

/// One held day (dir 1 long, -1 short). An open at or beyond the target fills the resting target order there;
/// after that the stop is tested before the target.
fn exit_fill(dir: f64, (o, h, l): (f64, f64, f64), stop: f64, target: f64) -> Option<(f64, &'static str)> {
    let (worst, best) = if dir > 0. { (l, h) } else { (h, l) };
    if (o - target) * dir >= 0. { Some((o, "target")) }
    else if (worst - stop) * dir <= 0. { Some((if (o - stop) * dir < 0. { o } else { stop }, "stop")) }
    else if (best - target) * dir >= 0. { Some((target, "target")) }
    else { None }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (lb, off) = (g("lb", 15.) as usize, g("off", 0.02));
    let rsi = wilder_rsi(&x.c, 14);
    let mut out = Vec::new();
    let mut free_from = from; // no new entry before the previous trade has ended
    for s in from.max(18)..to {
        if s < free_from { continue; }
        let b = s - 1; // the trough bar, locked in by the hook on bar s
        if rsi[b].is_nan() || rsi[b - 1].is_nan() { continue; }
        for dir in [1.0f64, -1.0] {
            // trough (dir>0) / peak (dir<0): RSI beyond both neighbours, hook confirmed on bar s
            let pivot = if dir > 0. { rsi[b] < rsi[b - 1] && rsi[s] > rsi[b] } else { rsi[b] > rsi[b - 1] && rsi[s] < rsi[b] };
            if !pivot { continue; }
            // most recent earlier pivot within lb bars with the better RSI and the worse close
            let mut rf: Option<usize> = None;
            let lo = b.saturating_sub(lb).max(15);
            for q in (lo..b.saturating_sub(1)).rev() {
                if rsi[q - 1].is_nan() || rsi[q + 1].is_nan() { continue; }
                let pv = if dir > 0. { rsi[q] < rsi[q - 1] && rsi[q] < rsi[q + 1] } else { rsi[q] > rsi[q - 1] && rsi[q] > rsi[q + 1] };
                if !pv { continue; }
                let ok = if dir > 0. { rsi[q] > rsi[b] && x.c[q] < x.c[b] } else { rsi[q] < rsi[b] && x.c[q] > x.c[b] };
                if ok { rf = Some(q); break; }
            }
            let Some(q) = rf else { continue };
            let ext = if dir > 0. { x.c[q..=b].iter().cloned().fold(f64::MIN, f64::max) } else { x.c[q..=b].iter().cloned().fold(f64::MAX, f64::min) };
            let target = ext + dir * (x.c[b] - x.c[q]).abs();
            let stop = x.c[b] - dir * off;
            let ei = s + 1;
            if ei > to { continue; }
            let ep = x.o[ei];
            if (target - ep) * dir <= 0. || (ep - stop) * dir <= 0. { continue; }
            let mut done: Option<(usize, f64, &str)> = None;
            for j in ei..=to {
                if let Some((xp, w)) = exit_fill(dir, (x.o[j], x.h[j], x.l[j]), stop, target) { done = Some((j, xp, w)); break; }
            }
            match done {
                Some((j, xp, w)) => { out.push(day_trade(dir, ei, ep, j, xp, w, "open", false)); free_from = j + 1; }
                None => { out.push(day_trade(dir, ei, ep, to, x.c[to], "open", "open", true)); free_from = to + 1; }
            }
            break;
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hdnrsi_open_beyond_target_before_stop() {
        assert_eq!(exit_fill(1., (111., 112., 90.), 95., 110.), Some((111., "target")));
        assert_eq!(exit_fill(-1., (89., 106., 88.), 105., 90.), Some((89., "target")));
        assert_eq!(exit_fill(1., (100., 111., 94.), 95., 110.), Some((95., "stop")));
        assert_eq!(exit_fill(1., (93., 111., 92.), 95., 110.), Some((93., "stop")));
        assert_eq!(exit_fill(-1., (100., 101., 89.), 105., 90.), Some((90., "target")));
        assert_eq!(exit_fill(1., (100., 101., 99.), 95., 110.), None);
    }
    #[test]
    fn hdnrsi_rsi_and_runs() {
        let c: Vec<f64> = (0..40).map(|i| 100. + (i as f64 * 0.7).sin() * 5.).collect();
        let r = wilder_rsi(&c, 14);
        assert!(r[14].is_finite() && r[13].is_nan() && r.iter().filter(|v| v.is_finite()).all(|v| (0. ..=100.).contains(v)));
        let rows = super::super::sctraub::tests::bars(300);
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(ID, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().all(|t| t.dir == 1. || t.dir == -1.));
    }
}
