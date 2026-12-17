//! M. Jerry Weiss, "Intuitive Stock Trading: Beyond Technical Analysis, Volume I" (Lynix 2002), Intermediate Entry/Exit Signals,
//! "Signal 2" three-bar group breakout (PDF pp.141-142), with the 2N protective stop of the position-sizing chapter (PDF pp.75-76);
//! research share USB HDD 2/tRADING KNO-2/Jerry Weiss - Intuitive Stock Trading; catalogue book D056099, audit report
//! authors/catalog-1214/audit-reads/reports/D056099.md. Book id `jwist`. Lane K2 (catalogue 1214, 16 Dec 2026).
//! Independent check authors/catalog-1214/K2w/jwist_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const REVIEWED: &[&str] = &["jwist_3bar"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings; 4 card-specific unstated choices, numbered one per item] (1) The opposite three-bar breakout is both the exit and the reversal (the book's worked example alternates long and short); a bar that opens through the level only exits, at the open, and gives no new entry (the book: a gap open past the entry price nullifies the trade). (2) The daily-plus-weekly established-trend filter is not applied (the book allows unfiltered signals when the trend is indecisive). (3) Same-bar order: when the 2N stop and the opposite breakout level are both reached on one bar, the level nearer the open is taken first (a stop price at or beyond the open fills at the open); the stop is not active on the entry bar (slightly favourable: a same-bar stop-out on the entry bar is not taken), and a new entry needs a flat position at the start of the bar. (4) N is the 15-day simple average of the true range at the bar before the entry, frozen for the trade; one unit, no position sizing (the 1 percent risk sizing is not applied). Breakout = the highest high / lowest low of the last three completed bars taken as a group; a buy needs the bar to trade through it and open at or below it, filled at that level (sell mirrored). Position-trade exits (second reversal bar, three bars without a new key level) are a separate set and are not coded.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "jwist_3bar", name: "Weiss three-bar group breakout with a 2N stop (N = 15-day average true range), exit and reverse on the opposite breakout", group: "Intuitive Stock Trading (Signal 2, three-bar breakout)",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "jwist", rules: &[
            "E|\"Trade the breakout of the high or the low of previous three bars taken as a group. Take the highest high and the lowest low of the combined last three bars and trade the breakout of either ... CAUTION: Price must move through the breakout point. A gap open bar past our entry price nullifies the trade.\" (p.141)",
            "X|\"N ... is a moving average of the daily true range for the last 15 days ... We subtract (add) 2N from the point of entry on any and every long (short) trade, and this is our protective worst case stop loss.\" (pp.75-76); the opposite breakout exits and reverses (the p.142 example alternates long and short)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "jwist_3bar").then_some(("jwist_3bar", "Weiss three-bar breakout", "3 bars, 2N stop"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("bars", "Bars in the breakout group (3)", 3., 2., 20., 1.), p("natr", "Days in the average true range N (15)", 15., 5., 60., 1.), p("mult", "Stop distance in N (2)", 2., 0.5, 6., 0.5)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (nb, na, mult) = (g("bars").round().max(2.) as usize, g("natr").round().max(2.) as usize, g("mult"));
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let tr: Vec<f64> = (0..c.len()).map(|i| if i == 0 { h[0] - l[0] } else { h[i].max(c[i - 1]) - l[i].min(c[i - 1]) }).collect();
    let first = nb.max(na + 1);
    let (mut out, mut cur) = (vec![], None::<(f64, usize, f64, f64)>); // dir, entry bar, entry px, stop distance 2N
    for t in from.max(first)..=to {
        let hh = h[t - nb..t].iter().cloned().fold(f64::MIN, f64::max);
        let ll = l[t - nb..t].iter().cloned().fold(f64::MAX, f64::min);
        if let Some((d, e, ep, sd)) = cur {
            if t > e {
                let stop = ep - d * sd;
                let brk = if d > 0. { ll } else { hh };
                let hit_s = if d > 0. { o[t] <= stop || l[t] <= stop } else { o[t] >= stop || h[t] >= stop };
                let hit_b = if d > 0. { o[t] < brk || l[t] < brk } else { o[t] > brk || h[t] > brk };
                if hit_s || hit_b {
                    let lvl = match (hit_s, hit_b) { (true, false) => (stop, false), (false, true) => (brk, true),
                        _ => if d > 0. { if stop >= brk { (stop, false) } else { (brk, true) } } else if stop <= brk { (stop, false) } else { (brk, true) } };
                    let gap = if d > 0. { o[t] <= lvl.0 } else { o[t] >= lvl.0 };
                    let px = if gap { o[t] } else { lvl.0 };
                    out.push(mk(d, e, ep, "limit", t, px, if lvl.1 { "opposite breakout" } else { "2N stop" }, false, t));
                    cur = None;
                    if lvl.1 && !gap { // reverse at the breakout level
                        let atr = tr[t - na..t].iter().sum::<f64>() / na as f64;
                        cur = Some((-d, t, lvl.0, mult * atr));
                    }
                    continue;
                }
            }
            continue;
        }
        // flat at the start of the bar
        let up = h[t] > hh && o[t] <= hh;
        let dn = l[t] < ll && o[t] >= ll;
        let d = if up && dn { if hh - o[t] <= o[t] - ll { 1. } else { -1. } } else if up { 1. } else if dn { -1. } else { continue };
        let ep = if d > 0. { hh } else { ll };
        let atr = tr[t - na..t].iter().sum::<f64>() / na as f64;
        cur = Some((d, t, ep, mult * atr));
    }
    if let Some((d, e, ep, _)) = cur { out.push(mk(d, e, ep, "limit", to, c[to], "open", true, to)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn trades_the_three_bar_breakout_and_reverses() {
        let r: Vec<Row> = (0..800).map(|i| { let f = i as f64; let c = 100. + 9. * (f / 7.).sin() + 4. * (f / 2.1).cos() + 0.02 * f;
            Row { ticker: "T".into(), date: format!("{:05}", i), open: c + 0.3, high: c + 1.5, low: c - 1.5, close: c, volume: None } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("jwist_3bar", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 10 && t.iter().any(|z| z.dir > 0.) && t.iter().any(|z| z.dir < 0.));
        for z in &t { assert!(z.exit_i >= z.legs[0].i); }
        assert!(run("jwist_x", &x, 0, 5, &Params::new()).is_none());
    }
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "jwist" && reviewed(def.id),
    label: "Weiss trades stocks and QQQ on 1-hour and daily bars; the daily rule runs on stocks, indices and ETFs, US and India.",
    basis: "M. Jerry Weiss, Intuitive Stock Trading Vol. I, PDF pp.75-76 and 141-142; independent check authors/catalog-1214/K2w/jwist_ref.py",
};
