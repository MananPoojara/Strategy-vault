//! Darrin J. Donnelly, "Secrets of the Darvas Trading System: Expanded Edition" (Shamrock New Media 2010; catalogue row D041917). Book id `dnsds`. Ch4 "The Traditional Darvas Box" (pdf pp.40-44, quoting Darvas 1971):
//! "The top of the box is established when the stock does not touch or penetrate a previously set new high for three consecutive days. This is true - in reverse - for the bottom of the box" (p.41); buy when the stock moves above the box top (p.40);
//! "the bottom of each box served as the stop-loss" (p.43). Lane K3 (16 Dec 2026). Reference authors/conv-1123/K3/dnsds_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "dnsds";
const ID: &str = "dnsds_darvas_box";

const NOTE: &str = "[4 counted unstated choices (#339/#400)] Printed (pdf pp.40-44): the box top is a high that three consecutive later days do not touch or penetrate (the p.42 example: day 1 high 61, then three days with highs below 61, so the top is 61, at least four days); the bottom is the same in reverse; buy when the stock moves above the box top; the bottom of the box is the stop-loss and a new, higher box raises it (p.43); adding on a break above a new higher box is optional (p.40, not done). The book's ISRG 2005-06 chart (seven boxes, 'a substantial profit in roughly three months') carries no trade list, so nothing is compared. Choices: (1) the bottom is searched from the day after the top day: the lowest low so far whose next three lows are all strictly higher (a later low at or below it replaces it); the top likewise, a later high at or above the candidate replaces it; (2) fills: a buy stop at the top, at the open when it gaps above; the stop is a sell stop at the bottom, at the open when it gaps below; if one bar both breaks the top and the bottom the entry is taken and the stop hit; (3) a box whose bottom is broken before the buy is dropped and a new top search starts on that bar, and after an exit the search starts on the exit bar; (4) while long, the stop rises to the bottom of each later completed box that is higher than the stop (no add-on purchases). The modern D.A.R.V.A.S. system of chapters 3 and 5 to 11 (earnings, relative strength, Stage 2 judged by eye) is not coded. The sibling Darvas box cards are dvycc_darcard (DAR-CARD) and jcdbox_classic. Run on index, ETF and stock daily bars (declared application, R4 #340). No costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Traditional Darvas box: buy above the box top, stop at the box bottom (three-day boxes)", group: "Darvas box", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"The top of the box is established when the stock does not touch or penetrate a previously set new high for three consecutive days. This is true - in reverse - for the bottom of the box.\" (p.41)",
            "E|\"If the stock moved above [the box top], it was time to purchase.\" (p.40)",
            "X|\"The bottom of each box served as the stop-loss\"; a stock that falls below the bottom of the box is sold (pp.40, 43)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("dnsds", "Donnelly traditional Darvas box", "three-day box, bottom as stop")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![ParamDef { key: "days", label: "Consecutive days that must not touch the top or bottom (3)", def: 3., min: 1., max: 10., step: 1. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let nd = p.get("days").copied().unwrap_or(3.).round().max(1.) as usize;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out = Vec::new();
    // box search state
    let mut ch = h[from]; let mut chn = 0usize; let mut chd = from; let mut top: Option<f64> = None;
    let (mut cl, mut cln) = (f64::INFINITY, 0usize); let mut bot: Option<f64> = None;
    let mut box_done = false;
    // position: (entry bar, entry px, stop)
    let mut pos: Option<(usize, f64, f64)> = None;
    let mut i = from + 1;
    let reset = |at: usize, ch: &mut f64, chn: &mut usize, chd: &mut usize, top: &mut Option<f64>, cl: &mut f64, cln: &mut usize, bot: &mut Option<f64>, box_done: &mut bool| {
        *ch = h[at]; *chn = 0; *chd = at; *top = None; *cl = f64::INFINITY; *cln = 0; *bot = None; *box_done = false;
    };
    while i <= to {
        // the order or stop of the box completed on an earlier bar meets bar i
        let mut closed_now = false;
        if let Some((e, ep, stp)) = pos {
            if l[i] <= stp {
                let px = if o[i] <= stp { o[i] } else { stp };
                out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: ep, w: 1.0 }], exit_i: i, exit_px: px, reason: "stop at the box bottom".into(), entry_kind: "stop", signal_i: i, open: false, exits: vec![] });
                pos = None; closed_now = true;
                reset(i, &mut ch, &mut chn, &mut chd, &mut top, &mut cl, &mut cln, &mut bot, &mut box_done);
            }
        } else if box_done {
            let (tp, bt) = (top.unwrap(), bot.unwrap());
            if h[i] > tp {
                let ep = if o[i] > tp { o[i] } else { tp };
                if l[i] <= bt {
                    let px = if o[i] <= bt { o[i] } else { bt };
                    out.push(Trade { dir: 1., legs: vec![Leg { i, px: ep, w: 1.0 }], exit_i: i, exit_px: px, reason: "stop at the box bottom".into(), entry_kind: "stop", signal_i: i, open: false, exits: vec![] });
                    reset(i, &mut ch, &mut chn, &mut chd, &mut top, &mut cl, &mut cln, &mut bot, &mut box_done);
                    closed_now = true;
                } else {
                    pos = Some((i, ep, bt));
                    reset(i, &mut ch, &mut chn, &mut chd, &mut top, &mut cl, &mut cln, &mut bot, &mut box_done);
                    closed_now = true; // state already restarted on this bar
                }
            } else if l[i] <= bt {
                reset(i, &mut ch, &mut chn, &mut chd, &mut top, &mut cl, &mut cln, &mut bot, &mut box_done);
                closed_now = true;
            }
        }
        if closed_now { i += 1; continue; }
        // advance the box search with bar i
        if top.is_none() {
            if h[i] >= ch { ch = h[i]; chn = 0; chd = i; } else {
                chn += 1;
                if chn == nd {
                    top = Some(ch);
                    // the bottom search starts the day after the top day: replay those bars
                    for j in chd + 1..=i { if l[j] <= cl { cl = l[j]; cln = 0; } else { cln += 1; if cln == nd && bot.is_none() { bot = Some(cl); } } }
                }
            }
        } else if bot.is_none() {
            if l[i] <= cl { cl = l[i]; cln = 0; } else { cln += 1; if cln == nd { bot = Some(cl); } }
        }
        if top.is_some() && bot.is_some() {
            if let Some((e, ep, stp)) = pos {
                let b = bot.unwrap();
                if b > stp { pos = Some((e, ep, b)); }
                reset(i, &mut ch, &mut chn, &mut chd, &mut top, &mut cl, &mut cln, &mut bot, &mut box_done);
            } else { box_done = true; }
        }
        i += 1;
    }
    if let Some((e, ep, _)) = pos { out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: ep, w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "stop", signal_i: to, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dnsds_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty() && t.iter().all(|t| t.exit_i >= t.legs[0].i));
    }
}
