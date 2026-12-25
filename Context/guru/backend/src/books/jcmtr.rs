//! Jens Clever, "MasterTrader" (2002; research share /mnt/research/USB HDD 2/tRADING KNO-2/Jens Clever - Master trader/MasterTrader by Jens Clever.pdf, 93 pages; catalogue rows D056107 and D001124 are the same
//! book). Book id `jcmtr`. Stochastic reversals on a 1-minute chart (printed p.34-35): standard settings 14,1,3; the stochastic stays below the 20 band for an extended period (a few minutes on a 1-minute
//! chart) and then crosses back over 20 = long entry (shorts: close to the 100 band for an extended period, a cross below 80 = sell); trade only in the direction of the stock's overall trend; take at least
//! partial profits near the prior highs; stop "15 cents below my entry". Lane K3 (16 Dec 2026). Independent reference authors/conv-1123/K3/jcmtr_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, session_open, Bar1};

pub const BOOK: &str = "jcmtr";
const ID: &str = "jcmtr_stoch_reversal";
const REF_PX: f64 = 15.;

const NOTE: &str = "[HELD: honest count 7, see the status text (#339/#400/#468 a). Original 4 + declared price scaling (R4 #340/#380)] The book prints the indicator (stochastic 14,1,3 on the 1-minute chart), the trigger (a cross back over 20 after an extended stay below it; mirrored at 80 for shorts), the stop (15 cents below the entry, for the stocks of about 13 to 18 dollars of its examples) and the target (near the prior highs); it prints no test results. (1) 'An extended period (a few minutes)' is the stochastic %K below 20 (above 80) on at least 3 consecutive minute closes before the cross (ext). (2) 'Overall trend of the stock' = the stock is up (long) or down (short) on the day, the last close above (below) the previous day's close at the signal (the sibling edition adds 'up for the day itself'). (3) 'The prior highs' = the highest high (lowest low) of the session before the stretch beyond the band began; a trade is taken only if that level lies beyond the entry (the book takes 'at least partial profits' there: the whole position exits at it). (4) The 15-cent stop is carried price-relative, stop = 0.15 x previous close / 15 (the examples are 13-18 dollar stocks), a declared adaptation to SPY. Conventions: %K = 100 x (close - lowest low of 14 minutes) / (highest high - lowest low), smoothing 1 (so the cross uses %K itself), computed within the session from the open (no signal before 14 minutes); the signal is the minute whose close crosses, the fill is the next minute's open (R4 #469), no entries from 15:30, one position at a time with re-entry on a later signal, stop and target are also tested inside the entry minute (fill at its open), a stop and a target in one minute = the stop, flat at the 15:59 close; SPY minute bars (declared ETF application of the book's liquid stocks, #340); no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "MasterTrader stochastic reversal: 1-minute stochastic (14,1,3) back over 20 / under 80, 15-cent stop, prior-high target", group: "MasterTrader · stochastic reversals", session: 0,
        dir: "Long/Short", status: Status::NotTestable("Held (REV-1216b, R4 #339/#468 a): the card is coded and checked, but the printed rule (p.34-35) leaves at least 7 details unstated and each needs an invented value: (1) 'extended time' = 3 one-minute closes beyond the band; (2) '14,1 and 3' read as %K with smoothing 1 and the cross taken on %K (the %D of 3 unused); (3) 'at or near the 100 band for an extended time' read as closes above 80 for the same minutes; (4) 'overall trend of the stock' = up (down) on the day versus the previous close, a narrow one-day reading of multi-day language; (5) 'near the prior highs' = the session high (low) before the stretch began; (6) 'at least partial profits' = the whole position out at that high; (7) the 15-cent stop scaled to price, the entry cutoff 15:30 and re-entry after an exit. Alternative stop 'below the low of the pullback' not used. Code kept in books/jcmtr.rs for release review."), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"I only trade reversals in the direction of the stocks overall trend, i.e. a stock that is trending up can only be played long after sudden pullbacks\" (p.34)",
            "E|\"For the stochastics, I use the standard settings 14,1 and 3 ... the stochastic indicator has been below the 20 band (trigger line) for an extended period of time (a few minutes on a 1 min chart would be extended) ... If the stochastics then reverse and cross over the 20 band ... For shorts, I look for situations where the stock has been close to or at the 100 band for an extended period of time. A cross below the 80 band will be my sell trigger\" (p.34-35)",
            "X|\"I would have taken at least partial profits near the prior highs ... I would use a stop just below the low of the pullback or a stop based on my entry price, i.e. 15 cents below my entry\" (p.35)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("jcmtr", "MasterTrader stochastic reversal", "1-minute stochastic 14,1,3 reversal")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("ext", "Minutes beyond the band before the cross ('a few minutes')", 3., 2., 10., 1.), p("stop", "Stop in dollars at a 15-dollar stock (printed 0.15)", 0.15, 0.10, 0.30, 0.05)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (ext, sp) = (g("ext", 3.).max(1.) as usize, g("stop", 0.15));
    let Some(mm) = x.minutes else { return Some(vec![]) };
    let mut out = Vec::new();
    for i in from.max(1)..=to {
        let (date, ticker) = (&x.r[i].date, &x.r[i].ticker);
        let Some(day) = mm.day(date) else { continue };
        let open = session_open(ticker, date);
        let m: Vec<Bar1> = day.into_iter().filter(|b| b.m >= open).collect();
        let n = m.len();
        if n < 20 { continue; }
        let pc = x.c[i - 1];
        let stop_d = sp * pc / REF_PX;
        // %K, smoothing 1
        let k: Vec<f64> = (0..n).map(|j| {
            if j < 13 { return f64::NAN; }
            let hh = m[j - 13..=j].iter().map(|b| b.h).fold(f64::MIN, f64::max);
            let ll = m[j - 13..=j].iter().map(|b| b.l).fold(f64::MAX, f64::min);
            if hh > ll { 100. * (m[j].c - ll) / (hh - ll) } else { 50. }
        }).collect();
        let mut j = 14usize;
        while j + 1 < n {
            if m[j].m >= 15 * 60 + 30 { break; }
            // long: %K crosses from <= 20 to > 20 after `ext` closes below 20; short mirrored at 80
            let mut dir = 0.;
            if k[j - 1] <= 20. && k[j] > 20. && j >= ext + 14 && (j - ext..j).all(|q| k[q] < 20.) && m[j].c > pc { dir = 1.; }
            if k[j - 1] >= 80. && k[j] < 80. && j >= ext + 14 && (j - ext..j).all(|q| k[q] > 80.) && m[j].c < pc { dir = -1.; }
            if dir == 0. { j += 1; continue; }
            // start of the stretch beyond the band: walk back while %K stays on that side
            let mut s = j - 1;
            while s > 14 && (if dir > 0. { k[s - 1] < 20. } else { k[s - 1] > 80. }) { s -= 1; }
            let tgt = if dir > 0. { m[..s].iter().map(|b| b.h).fold(f64::MIN, f64::max) } else { m[..s].iter().map(|b| b.l).fold(f64::MAX, f64::min) };
            let ep = m[j + 1].o;
            if (tgt - ep) * dir <= 0. { j += 1; continue; }
            let st = ep - dir * stop_d;
            let mut done: Option<(usize, f64, &str)> = None;
            for q in j + 1..n {
                let b = &m[q];
                let (hs, ht) = if dir > 0. { (b.l <= st, b.h >= tgt) } else { (b.h >= st, b.l <= tgt) };
                if hs && !(dir * (b.o - tgt) >= 0.) { done = Some((q, if dir > 0. { b.o.min(st) } else { b.o.max(st) }, "stop")); break; }
                if ht { done = Some((q, if dir > 0. { b.o.max(tgt) } else { b.o.min(tgt) }, "target")); break; }
            }
            let (xq, xp, why) = done.unwrap_or((n - 1, m[n - 1].c, "day end"));
            out.push(day_trade(dir, i, ep, i, xp, why, "open", false));
            j = xq + 1;
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn jcmtr_without_minutes_is_empty() {
        let r = super::super::sctraub::tests::bars(300);
        let x = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
    }
}
