//! Gregory L. Morris, "The Complete Guide to Market Breadth Indicators" (McGraw-Hill 2006; catalogue row D001194), Ch.10 "McClellan Summation Index Buy Signal" by James R. Miekka (pdf p.267, printed p.254):
//! "The McClellan Summation Index Buy Signal occurs when the normalized NYSE McClellan Summation Index (MCOSI) rises above +1500. The signal remains in effect until the normalized Summation Index drops below +1500.
//! ... (A - D)norm = (A - D) * (2000 / current total issues traded)"; MCO = 10 percent trend minus 5 percent trend (19- and 39-day EMAs) of that, MCOSI = 1000 + MCO + S/Q - F/P (Miekka method, pdf pp.262-266).
//! Book id `mrgbi`. Lane K2, 19 Dec 2026 (audit-found rule D001194.md). Independent reference authors/conv-1123/K2/mrgbi/mrgbi_cmp.py. The p.281 Nasdaq zero rule is already the K1 card gmsi_us.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "mrgbi";
const ID: &str = "mrgbi_miekka1500";
const SERIES: &[&str] = &["NYSE_ADV_DEC.Advances", "NYSE_ADV_DEC.Declines", "NYSE_ADV_DEC.Unchanged"];

const NOTE: &str = "[Declared adaptation (R4 #340) + 2 counted unstated choices (R4 #339/#400)] Printed: the normalized NYSE McClellan Summation Index above +1500 is the buy and stays in effect until it drops below +1500; (A-D) is multiplied by 2000 over the day's total issues traded (advances, declines and unchanged); MCO = 10 percent trend (19-day EMA) minus 5 percent trend (39-day EMA) of that, MCOSI by the Miekka formula 1000 + MCO + S/Q - F/P with Q = 0.05 and P = 0.1, starting at 1000 with both trends at zero. The book gives no trade, only the signal. Counted: (1) the signal is traded in the index the rule is run on (SPX, DJI), long / flat; (2) the breadth is published after the close, so a signal read at a close is filled at the next close (as K1's gmsi, R4 #374). Engine conventions, not counted (R4 #493): the trends start at zero on the first bar of the index series (not in 1965), a buy is a rise through +1500 from at or below it (a run that starts above waits for the next rise), a bar without breadth changes nothing, equal to +1500 is not below. The seed starts at bar 0 of the series the card runs on (SPX 1983, DJI 1970; NYSE breadth exists from 1965), not in 1965, so the absolute level depends on it (shown in the gate row). Same-family cards, not repeated here: gmsi_us (K1, Morris Nasdaq-style zero-cross rule on the summation index) and mpmm_summation35 (the 35 summation rule). At level 1200 on SPX the engine enters one bar later than the independent reference (25 Nov 2002 against 22 Nov 2002, index 1201.57 on 21 Nov); float drift is about 1e-12 and the cause was not found, so only the book's +1500 and the levels in mrgbi_diff.txt are checked.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Miekka McClellan Summation Index Buy Signal: normalized NYSE MCOSI above +1500, out below", group: "Morris · Market Breadth Indicators (Ch.10)", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: SERIES, book: BOOK,
        rules: &[
            "F|\"(A - D) norm = (A - D) * (2000 / current total issues traded)\"; the 5 percent and 10 percent components of the McClellan Oscillator are calculated from the normalized values; MCOSI = C + Osc + S/Q - F/P, starting at +1000 when both trends are zero (Ch.10, pdf pp.262-267)",
            "E|\"The McClellan Summation Index Buy Signal occurs when the normalized NYSE McClellan Summation Index (MCOSI) rises above +1500\" (p.254)",
            "X|\"The signal remains in effect until the normalized Summation Index drops below +1500\" (p.254)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("mrgbi", "Miekka summation index buy signal", "normalized NYSE MCOSI above +1500")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![ParamDef { key: "level", label: "Normalized summation index level (+1500)", def: 1500., min: 0., max: 3000., step: 100. }])
}
pub fn index_only() -> &'static str { "Miekka summation index buy signal on the normalized NYSE breadth: run on the actual US indices (SPX, DJI) as a declared adaptation (R4 #340); UNVERIFIED" }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let lvl = p.get("level").copied().unwrap_or(1500.);
    let (Some(a), Some(d), Some(u)) = (x.series(SERIES[0]), x.series(SERIES[1]), x.series(SERIES[2])) else { return Some(vec![]) };
    let (pf, qs) = (0.1, 0.05);
    let (mut f, mut s) = (0.0, 0.0);
    let mut prev = f64::NAN;
    let mut cur: Option<(usize, f64)> = None;
    let mut pend: Option<bool> = None;
    let c = &x.c;
    let mut out = vec![];
    for i in 0..=to {
        if i >= from {
            match (pend.take(), cur) {
                (Some(true), None) => cur = Some((i, c[i])),
                (Some(false), Some((e, ep))) => {
                    out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: i, exit_px: c[i], reason: "summation index dropped below the level".into(), entry_kind: "close", signal_i: i, open: false, exits: vec![] });
                    cur = None;
                }
                _ => {}
            }
        }
        let tot = a[i] + d[i] + u[i];
        if !(tot.is_finite() && tot > 0.0) { continue; }
        let delta = (a[i] - d[i]) * 2000.0 / tot;
        f += pf * (delta - f); s += qs * (delta - s);
        let si = 1000.0 + (f - s) + s / qs - f / pf;
        let was = prev; prev = si;
        if i < from { continue; }
        if cur.is_none() && was.is_finite() && was <= lvl && si > lvl { pend = Some(true); }
        else if cur.is_some() && si < lvl { pend = Some(false); }
    }
    if let Some((e, ep)) = cur {
        out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: to, open: true, exits: vec![] });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_other_ids() { assert!(catalogue()[0].id == ID); assert!(params("x").is_none()); }
}
