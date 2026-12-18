//! Jamie Saettele, "Sentiment in the Forex Market" (Wiley 2008), Chapter 6 "The Power of Technical Indicators", pp.109-112 (pdf pp.124-126), Table 6.1 p.111; catalogue row D056174,
//! audit report authors/audit-reads/reports/D056174.md. Book id `sasma`. Single moving-average stop-and-reverse on EURUSD daily bars: "1. If the close is greater than the MA, then buy at 1 pip above
//! the high. 2. If the close is less than the MA, then sell at 1 pip below the low." The book tests periods 10 to 21 (SMA best at 13) on spot EURUSD Jan 1998 - Oct 2007; run here on the Norgate
//! currency futures (R4 #471). Lane K6 (19 Dec 2026). Independent check authors/conv-1214/K6/sasma_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "sasma";
const ID: &str = "sasma_sma_sar";
const PIP: f64 = 0.0001;

const NOTE: &str = "[Stated rule with a printed results table + 4 card-specific unstated choices (R4 #339); UNVERIFIED] Printed (p.110): on a daily chart, if the close is greater than the moving average buy at 1 pip above the high, if the close is less than the average sell at 1 pip below the low (a false-signal filter); periods 10 to 21 tested, SMA 13 the best by net profit (Table 6.1: 250 trades, 33.20 percent profitable, win/loss ratio 2.39, net $32,305.50, max intraday drawdown $(20,970.00)). Choices: (1) the order is a stop for the NEXT bar placed from the signal bar's own high or low (a new one each bar while the condition holds), filled at the stop, or at that bar's open when it opens beyond it; (2) the average includes the signal bar's close; (3) always in the market: the opposite filled order closes and reverses, a same-side order while in the trade does nothing, flat until the first fill; (4) a close exactly equal to the average places no order (the rule says only greater or less). Declared adaptation (R4 #340, #471): the book's spot EURUSD 1998-2007 (TradeStation) is not held, so the card runs on the Norgate daily currency futures (euro &6E from 1999; pound, Swiss franc and yen on the same quote) back-adjusted, one pip = 0.0001 of the future's quote; no costs, so the printed dollar results are not comparable.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Saettele single moving-average stop-and-reverse: buy 1 pip above the high when the close is above the SMA, sell 1 pip below the low when below", group: "Sentiment in the Forex Market \u{b7} Chapter 6", dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
            "E|\"If the close is greater than the MA, then buy at 1 pip above the high. If the close is less than the MA, then sell at 1 pip below the low.\" (p.110)",
            "X|the opposite order closes and reverses (a single moving-average crossover, always in); \"Buying 1 pip above the high and selling 1 pip below the low acts as a filter for false signals\"",
            "F|daily bars, SMA periods 10 to 21 tested, 13 the best (Table 6.1, p.111)",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((BOOK, "Saettele SMA stop-and-reverse", "SMA(13), 1 pip")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("n", "SMA period in days (printed 10 to 21, best 13)", 13., 2., 100., 1.), p("pips", "Pips beyond the high / low for the stop (printed 1; pip = 0.0001)", 1., 0., 20., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let n = p.get("n").copied().filter(|v| v.is_finite()).unwrap_or(13.).round().max(2.) as usize;
    let off = p.get("pips").copied().filter(|v| v.is_finite()).unwrap_or(1.).max(0.) * PIP;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out: Vec<Trade> = Vec::new();
    let mut cur: Option<(f64, usize, f64, usize)> = None; // direction, entry bar, entry price, signal bar
    let close = |out: &mut Vec<Trade>, (d, e, px, s): (f64, usize, f64, usize), i: usize, xp: f64, open: bool| out.push(Trade { dir: d, legs: vec![Leg { i: e, px, w: 1. }], exit_i: i, exit_px: xp, reason: if open { "open".into() } else { "reversed".into() }, entry_kind: "stop", signal_i: s, open, exits: vec![] });
    for i in from.max(n)..=to {
        let s = i - 1;
        let ma = c[s + 1 - n..=s].iter().sum::<f64>() / n as f64;
        let up = c[s] - ma; // a close equal to the average (to the last decimal) places no order
        let fill = if up > 1e-9 { let lv = h[s] + off; (cur.map_or(true, |t| t.0 < 0.)).then(|| (1., if o[i] >= lv { o[i] } else { lv })).filter(|&(_, px)| o[i] >= lv || h[i] >= px) }
            else if up < -1e-9 { let lv = l[s] - off; (cur.map_or(true, |t| t.0 > 0.)).then(|| (-1., if o[i] <= lv { o[i] } else { lv })).filter(|&(_, px)| o[i] <= lv || l[i] <= px) }
            else { None };
        if let Some((d, px)) = fill {
            if let Some(t) = cur { close(&mut out, t, i, px, false); }
            cur = Some((d, i, px, s));
        }
    }
    if let Some(t) = cur { if t.1 < to { close(&mut out, t, to, c[to], true); } }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stop_and_reverse_fills_beyond_the_signal_bar() {
        let r = super::super::sctraub::tests::bars(600);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5);
        for q in &t {
            let (e, s) = (q.legs[0].i, q.signal_i);
            assert_eq!(e, s + 1);
            if q.dir > 0. { assert!(q.legs[0].px >= x.h[s] + PIP - 1e-12); } else { assert!(q.legs[0].px <= x.l[s] - PIP + 1e-12); }
        }
        for w in t.windows(2) { assert_eq!(w[0].exit_i, w[1].legs[0].i); assert_eq!(w[0].dir, -w[1].dir); }
    }
}
