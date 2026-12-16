//! Nicolas Darvas, "You Can Still Make It in the Market" (1977), "How I draw a DAR-CARD" / "How I use the DAR-CARD" (printed p.9-11), plus the buying and selling
//! passages (printed p.127-130). Book id `dvycs`. Source (research share, read in place, read-only): "USB HDD 2/tRADING KNO-2/Nicolas Darvas - You Can Still Make it in the
//! Market/Darvas, Nicolas - You Can Still Make It In The Market.pdf" (scan; text from the earlier OCR reading authors/darvas/text/ycsm.txt, catalogue row D054721).
//! DAR-CARD: box top = a high not surpassed for three or more consecutive days; box bottom = a low not penetrated for three or more consecutive days; danger zone = 5 % below the
//! bottom. Buy when the stock breaks above the top of its topmost box (10 % stop on the first breakout); sell when it falls below the bottom into the danger zone of a new higher box.
//! The held entry dvycs_darcard (darvas.rs) is catalogue-only; this card is the labelled reading of it. Lane K3 (14 Dec 2026). Independent reference authors/conv-1123/K3/dvycs_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "dvycs";
const ID: &str = "dvycc_darcard";

const NOTE: &str = "[Counted unstated choices, 4 (R4 #339/#340/#400)] Also the traditional Darvas box rule of Donnelly, Secrets of the Darvas Trading System (2010; catalogue row D041917), Ch4 pp.40-44: top = a high not penetrated for three consecutive days, bottom likewise, buy above the box top, the box bottom is the stop; that book is recorded against this card (its modernised D.A.R.V.A.S. system needs earnings, ROE and industry-group data and eyeball Stage 2 judgement, not coded). The held reading (darvas.rs) said 'topmost box' and the stock selection are undefined. (1) 'Topmost box' = the box's top is at or above the highest high of the previous 756 sessions (about three years, the span of the card the book draws) before the top day; the stock is not otherwise selected (Darvas picked rapidly rising stocks by volume and earnings, which the book does not quantify). \
(2) A top is confirmed at the close of the third session after a high that none of those three sessions' highs exceeds; a bottom is the low of a session after the top day that none of the next three sessions' lows penetrates (confirmed at the third close); a new confirmed top replaces the old box. \
(3) The buy is a stop order at the top of the topmost box (as the book places the order with the broker, p.128), filled at the level or at the open when gapped, working until the box is replaced; first-penetration buy as on the DAR-CARD (the 1977 text later says Darvas waits for a second penetration, p.128-129: not used). \
(4) The 10 % stop-loss works from the bar after entry; when a higher box (top above the entry price) is confirmed the stop moves up to that box's bottom less the 5 % danger zone and never down (the 'sell into the shaded area' rule). Long only, stocks only.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Darvas DAR-CARD: buy a break above the top of the topmost box, 10 % first stop, sell into the 5 % danger zone of a new higher box", group: "Darvas · You can still make it in the market", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"When the price of a rapidly rising stock reaches a resistance point which it does not surpass for three or more consecutive days, that point represents the top of the box\"; the bottom = \"a downward resistance point which it does not penetrate for three or more consecutive days\"; \"The shaded danger level is indicated when the price falls 5 percent below the bottom of the box\" (p.10)",
            "E|\"If the price of the stock moves above the top of this topmost box the stock becomes a BUY. A 10 percent stop-loss should be set on the first breakout\" (p.11)",
            "X|\"Having formed a new higher box, if the price falls below the bottom into the shaded area of this box the stock is a SELL\" (p.11)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("dvycs", "Darvas DAR-CARD", "three-day boxes, 10 % stop, 5 % danger zone")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![
        ParamDef { key: "stop", label: "First-breakout stop-loss in percent (printed 10)", def: 10., min: 3., max: 20., step: 1. },
        ParamDef { key: "zone", label: "Danger zone below the box bottom in percent (printed 5)", def: 5., min: 0., max: 10., step: 1. },
        ParamDef { key: "top_days", label: "Sessions of history the top must beat to be topmost (756 = about three years)", def: 756., min: 60., max: 1260., step: 63. },
    ])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (sp, zone, span) = (g("stop", 10.) / 100., g("zone", 5.) / 100., g("top_days", 756.).max(1.) as usize);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out: Vec<Trade> = Vec::new();
    // box state: top (NaN none), its day, whether topmost, bottom (NaN none)
    let (mut top, mut top_day, mut topmost, mut bot) = (f64::NAN, 0usize, false, f64::NAN);
    // position: entry bar, px, stop
    let mut pos: Option<(usize, f64, f64)> = None;
    for t in 1..=to {
        // 1. exits at the open/inside the bar from the bar after entry
        if let Some((e, px, stop)) = pos {
            if t > e && l[t] <= stop {
                let fill = if o[t] <= stop { o[t] } else { stop };
                out.push(Trade { dir: 1., legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: t, exit_px: fill, reason: "stop / danger zone".into(), entry_kind: "stop", signal_i: t, open: false, exits: vec![] });
                pos = None;
            }
        }
        // 2. entry: a buy stop at the top of the topmost box, working from the bar after the box was confirmed
        if pos.is_none() && t > from && top.is_finite() && topmost && h[t] >= top && t > top_day + 3 {
            let px = if o[t] >= top { o[t] } else { top };
            pos = Some((t, px, px * (1. - sp)));
            top = f64::NAN; bot = f64::NAN; topmost = false;
        }
        // 3. close of bar t: confirm a new top / bottom from the bars up to t
        if t >= 3 {
            let k = t - 3;
            if h[k + 1] <= h[k] && h[k + 2] <= h[k] && h[k + 3] <= h[k] && !(top.is_finite() && top == h[k] && top_day == k) {
                let prior_hi = if k >= 1 { h[k.saturating_sub(span)..k].iter().cloned().fold(f64::NEG_INFINITY, f64::max) } else { f64::NEG_INFINITY };
                top = h[k]; top_day = k; bot = f64::NAN; topmost = k >= 1 && h[k] >= prior_hi;
            }
            if top.is_finite() && k > top_day && l[k + 1] >= l[k] && l[k + 2] >= l[k] && l[k + 3] >= l[k] {
                bot = l[k];
                if let Some((e, px, stop)) = pos { if top > px && t >= from { let st = bot * (1. - zone); pos = Some((e, px, stop.max(st))); } }
            }
        }
    }
    if let Some((e, px, _)) = pos { out.push(Trade { dir: 1., legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "stop", signal_i: e, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dvycc_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        for w in t.windows(2) { assert!(w[1].legs[0].i >= w[0].exit_i); }
    }
}
