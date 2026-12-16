//! Jan Arps, "Surfing the Market Waves with Jan Arps' Swing Trader's Toolkit: For SuperCharts / TradeStation" (Trader's Toolkit manual, D080805), pp.7-10 (pdf p.9-12): the TT Zig-Zag pivots and the Arps "Fox" Wave pattern.
//! Up-wave: P2 > P1, P4 > P3, P4 < P2, P3 < P1, P4 > P1 and the P1-P2 distance in bars exceeds the P3-P4 distance; the entry line runs through P1 and P3, the target line through P1 and P4;
//! "If the price pulls back from P4 through the extension of the P1-P3 entry line, a P5 entry point is created, with a target at the extension of the P1-P4 target line"; "The position is exited when the price reaches the 1-4 target line". The down-wave is the mirror image.
//! Book id `arfox`. Lane K5 (16 Dec 2026). One card, long and short, on the vault's daily US and India indices, ETFs and stocks (declared application: the book names no market).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const BOOK: &str = "arfox";
pub const ID: &str = "arfox_wave";
pub fn reviewed(id: &str) -> bool { id == ID }

const NOTE: &str = "[Printed pattern; unverified] TT Zig-Zag: \"a reversal in price of at least 2 percent from a potential pivot high or low is required to define it as a new swing high or low\" (p.7, daily S&P range 1% to 10%). Fox wave (pp.9-10): up-wave P2>P1, P4>P3, P4<P2, P3<P1, P4>P1 and bars(P1,P2) > bars(P3,P4); an entry line through P1 and P3 and a target line through P1 and P4; when the price pulls back through the entry line extension a P5 entry is generated and \"the position is exited when the price reaches the 1-4 target line\"; the down-wave is the mirror image (long on the up-wave, short on the down-wave). The book prints no stop and no results. 4 unstated choices (R4 #339), each a labelled reading: (1) the reversal threshold is 5% (the middle of the printed daily range 1% to 10%; param pct), pivots on the bar highs and lows; (2) the fill is at the line when the bar touches it, at the open when the bar gaps through it, from the bar after the pivot is confirmed (the confirmation bar itself is not used), the target exit likewise and from the bar after entry; (3) a setup lasts until the next pivot is confirmed (the book's default OCCUR=1, the most recent pattern), and one position at a time; (4) lines are straight in price against bar number, and with no stop a trade stays open until its target line is reached. Caution (review REV-1216g): the manual prints no stop, so a trade stays open until its target line is reached and a stock that keeps falling (long) or rising (short) can lose more than the account; some stock runs in the harness end in account wipe-out, which the independent reference confirms. The sample is thin: the checked runs hold only 43 trades over 36 windows, so the 0-mismatch result covers few trades.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Arps Fox wave: enter at the P1-P3 line after P4, exit at the P1-P4 line", group: "Arps Swing Trader's Toolkit · Fox wave", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|TT Zig-Zag pivots: a swing high or low needs a reversal of at least PCTCHG percent from the potential pivot (p.7); the Fox wave needs P2>P1, P4>P3, P4<P2, P3<P1, P4>P1 and bars(P1,P2) > bars(P3,P4) for an up-wave, the mirror for a down-wave (pp.9-10)",
            "E|\"If the price pulls back from P4 through the extension of the P1-P3 entry line, a P5 entry point is created\" (p.10): buy the up-wave, sell short the down-wave, at the extended P1-P3 line",
            "X|\"The position is exited when the price reaches the 1-4 target line\" (p.9); no stop is printed"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some((ID, "Arps Fox wave", "zig-zag pattern")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    reviewed(id).then(|| vec![ParamDef { key: "pct", label: "Zig-zag reversal, % (PCTCHG; printed daily range 1 to 10, default 5)", def: 5., min: 0.5, max: 20., step: 0.5 }])
}

#[derive(Clone, Copy)]
struct Setup { d: f64, born: usize, i1: usize, p1: f64, i3: usize, p3: f64, i4: usize, p4: f64 }
fn line(i1: usize, p1: f64, i2: usize, p2: f64, j: usize) -> f64 { p1 + (p2 - p1) * (j as f64 - i1 as f64) / (i2 as f64 - i1 as f64) }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let pc = p.get("pct").copied().filter(|v| v.is_finite() && *v > 0.).unwrap_or(5.) / 100.;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out = vec![];
    let mut piv: Vec<(usize, f64, bool)> = vec![]; // index, price, is_high
    let (mut dir, mut pot) = (0i8, (0usize, 0f64));
    let (mut mn, mut mx) = ((0usize, l[0]), (0usize, h[0]));
    let mut setup: Option<Setup> = None;
    let mut pos: Option<(Setup, usize, f64)> = None;
    for j in 0..=to {
        // trade logic first, with the setup known at the previous close
        if let Some((s, e, ep)) = pos {
            if j > e {
                let t = line(s.i1, s.p1, s.i4, s.p4, j);
                let hit = if s.d > 0. { (o[j] >= t, h[j] >= t) } else { (o[j] <= t, l[j] <= t) };
                if hit.0 || hit.1 {
                    let px = if hit.0 { o[j] } else { t };
                    if e >= from { out.push(mk(s.d, e, ep, "limit", j, px, "target line", false, e)); }
                    pos = None;
                }
            }
        } else if let Some(s) = setup {
            if j > s.born {
                let en = line(s.i1, s.p1, s.i3, s.p3, j);
                let hit = if s.d > 0. { (o[j] <= en, l[j] <= en) } else { (o[j] >= en, h[j] >= en) };
                if hit.0 || hit.1 { pos = Some((s, j, if hit.0 { o[j] } else { en })); setup = None; }
            }
        }
        // zig-zag pivots
        let mut new = false;
        match dir {
            0 => {
                if l[j] < mn.1 { mn = (j, l[j]); }
                if h[j] > mx.1 { mx = (j, h[j]); }
                let up = h[j] >= mn.1 * (1. + pc); let dn = l[j] <= mx.1 * (1. - pc);
                if up && (!dn || mn.0 < mx.0) { piv.push((mn.0, mn.1, false)); dir = 1; pot = (j, h[j]); new = true; }
                else if dn { piv.push((mx.0, mx.1, true)); dir = -1; pot = (j, l[j]); new = true; }
            }
            1 => {
                if h[j] > pot.1 { pot = (j, h[j]); }
                if l[j] <= pot.1 * (1. - pc) { piv.push((pot.0, pot.1, true)); dir = -1; pot = (j, l[j]); new = true; }
            }
            _ => {
                if l[j] < pot.1 { pot = (j, l[j]); }
                if h[j] >= pot.1 * (1. + pc) { piv.push((pot.0, pot.1, false)); dir = 1; pot = (j, h[j]); new = true; }
            }
        }
        if new {
            setup = None;
            let n = piv.len();
            if n >= 4 {
                let (a, b, cc, d4) = (piv[n - 4], piv[n - 3], piv[n - 2], piv[n - 1]);
                let (p1, p2, p3, p4) = (a.1, b.1, cc.1, d4.1);
                let dur = (b.0 - a.0) > (d4.0 - cc.0);
                let up = d4.2 && p2 > p1 && p4 > p3 && p4 < p2 && p3 < p1 && p4 > p1 && dur;
                let dn = !d4.2 && p2 < p1 && p4 < p3 && p4 > p2 && p3 > p1 && p4 < p1 && dur;
                if up || dn { setup = Some(Setup { d: if up { 1. } else { -1. }, born: j, i1: a.0, p1, i3: cc.0, p3, i4: d4.0, p4 }); }
            }
        }
    }
    if let Some((s, e, ep)) = pos { if e >= from { out.push(mk(s.d, e, ep, "limit", to, c[to], "open", true, e)); } }
    Some(out)
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "arfox" && crate::books::arfox::reviewed(def.id),
    label: "The Arps manual names no market (a tool for any chart; the S&P is used for the typical settings), so daily US and India indices, ETFs and stocks are a declared application.",
    basis: "Jan Arps, Swing Trader's Toolkit manual (Surfing the Market Waves), pp.7-10 (TT Zig-Zag and the Fox wave)",
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn fox_waves_enter_on_a_pullback_and_exit_on_the_target_line() {
        // P1 low 100 (bar 0), P2 high 130 (10), P3 low 95 (18), P4 high 115 (24); then a fall through the P1-P3 line and a rally through the P1-P4 line
        let knots = [(0usize, 100.), (10, 130.), (18, 95.), (24, 115.), (36, 88.), (80, 170.)];
        let mut c = vec![];
        for w in knots.windows(2) { for k in w[0].0..w[1].0 { c.push(w[0].1 + (w[1].1 - w[0].1) * (k - w[0].0) as f64 / (w[1].0 - w[0].0) as f64); } }
        c.push(170.);
        let rows: Vec<Row> = c.iter().enumerate().map(|(i, &q)| Row { ticker: "T".into(), date: format!("2020-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: q, high: q + 0.5, low: q - 0.5, close: q, volume: None }).collect();
        let x = Ctx::new(&rows, &rows, &[]);
        let mut pm = Params::new(); pm.insert("pct".into(), 10.);
        let t = run(ID, &x, 0, rows.len() - 1, &pm).unwrap();
        assert!(!t.is_empty());
        let z = &t[0];
        assert!(z.dir == 1. && z.reason == "target line" && z.legs[0].i > 24 && z.exit_i > z.legs[0].i);
        let tl = 100. + 15. * (z.exit_i as f64) / 24.;
        assert!((z.exit_px - tl).abs() < 1e-6 || z.exit_px >= tl);
        assert!(run("arfox_x", &x, 0, 5, &Params::new()).is_none());
    }
}
