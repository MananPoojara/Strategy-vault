//! Arthur Christian & John Prow, "The Power Trade System" (powertradesystem.com, March 2005), Manual pdf pp.6-18 + PTS FAQ.txt
//! (research share USB HDD 2/tRADING KNO-2/Arthur Christian & John Prow - The Power Trade System). Book id `ptsys`.
//! Counter-trend day-trading rule on 5-15 minute candles: MACD(2,10,5) crosses its average with the Slow Stochastic (5,2,2) having
//! crossed in the oversold (overbought) zone no more than two bars earlier; a trailing stop 2-3 ticks beyond the previous bar.
//! Run on real 1-minute bars aggregated to candles. Lane K1 (2 Dec 2026, queue row 9001). Independent reference
//! authors/conv-1123/K1/q9001/ptsys_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "ptsys";
const ID: &str = "ptsys_macd_stoch";

const NOTE: &str = "[Declared readings; 4 unstated choices + 1 adaptation] The manual (read in full) is partly discretionary ('near the 30% line', 'turbulent market', news); the mechanical core is coded. Printed: MACD(2,10,5) green line crossing above its red average, with the Slow Stochastic (5,2,2) green SlowK below the 30 (above the 70) line and SlowK crossing SlowD; the MACD must not cross more than two bars after the stochastic (rule 5); market order on entry; trailing stop 2 to 3 ticks beyond the previous candle's low (high), moved with each candle; stay in until the stop takes you out (rule 6); 5 to 15 minute charts; no entry in the lunch hours. (1) Candle = 5 minutes and stop = 2 ticks (the first printed values of 5-15 minutes and 2-3 ticks; tick 0.05 on NSE indices); (2) 'near' the line = strictly beyond it: SlowK <= 30 (>= 70 for shorts) on the candle where SlowK crosses SlowD, and the MACD cross 0, 1 or 2 candles later (or on the same candle); (3) the order is a market order at the next candle's open (no look-ahead); the stop only ever moves in the trade's favour, starts at the signal candle's extreme, and fills at its level or at the open when the open is already through it; (4) day trading: flat at the close of the session's last candle (the manual says you 'will be day trading' but prints no end-of-day rule). Adaptation (R4 #340): the printed no-entry window 11:30-13:30 US Eastern (2 to 4 hours after the open; 10:30-12:30 Central) = 11:15-13:15 on the NSE clock (2 to 4 hours after 09:15). The stochastic-cross memory of rule 5 starts afresh each session. Not applied: the round-number extra tick (no round level stated for index points). MACD = EMA(2) - EMA(10), signal EMA(5); EMAs seeded with the first candle close and continuous across days; SlowK = 2-candle average of FastK(5), SlowD = 2-candle average of SlowK (zero range: FastK 50).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Power Trade System: MACD(2,10,5) cross confirmed by Slow Stochastic (5,2,2) in the 30/70 zones, trailing stop", group: "Christian & Prow · Power Trade System", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Set the parameters to 2 (Fast Length), 10 (Slow Length) and 5 (MACD Length)\"; Slow Stochastic \"5 (Len), 2 (KAv), 2 (DAv), 30 (OS), 70 (OB)\" (pp.6-7)",
            "E|\"When the GREEN line of the MACD crosses above the RED line, and the GREEN line of the Slow Stochastic is either below or near the 30% line and has either crossed or is crossing the RED line, place a market order to enter the market\"; shorts mirrored with the 70% line (p.12)",
            "F|\"If the MACD crosses more than two bars later than the Slow Stochastic, do not take the trade.\" (rule 5, p.17); \"Under no circumstance do you ever want to go long when the SlowK is above the 70% line or go short when the SlowK is below the 30% line.\" (p.11)",
            "X|\"place a trailing stop two (2) to three (3) ticks below the tail of the previous candlestick\"; \"Once in a trade, stay in until taken out by your trailing stop\" (pp.11-12, rule 6)",
            "F|\"We will not initiate a trade between 11:30 am and 1:30 pm eastern time\" (FAQ); \"best used on 5 to 15 minute charts\" (rule 8)"],
        notes: NOTE, claim: None }]
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("bar", "Candle minutes (printed 5 to 15)", 5., 5., 15., 5.), p("ticks", "Stop distance in ticks (printed 2 to 3)", 2., 2., 3., 1.),
              p("tick", "Tick size in index points (NSE 0.05)", 0.05, 0.01, 0.25, 0.01)])
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == ID).then_some(("ptsys_macd_stoch", "Power Trade System", "MACD / Slow Stochastic counter-trend with trailing stop"))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (bar, ticks, tick) = (g("bar", 5.).max(1.) as u16, g("ticks", 2.), g("tick", 0.05));
    let dist = ticks * tick;
    let (a2, a10, a5) = (2. / 3., 2. / 11., 2. / 6.);
    let mut out = Vec::new();
    // continuous indicator state
    let (mut e2, mut e10, mut sg, mut pm, mut ps) = (f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN); // previous macd / signal
    let mut hist: Vec<(f64, f64, f64)> = vec![]; // (h, l, c) for FastK
    let mut fk: Vec<f64> = vec![]; let mut sk: Vec<f64> = vec![]; let mut sd: Vec<f64> = vec![];
    for j in from..=to.min(x.r.len().saturating_sub(1)) {
        let Some(b) = crate::intraday_w2b::day(x, j) else { continue };
        let Some(first) = b.first() else { continue };
        let m0 = crate::intraday::session_open(&x.r[j].ticker, &x.r[j].date); // grid from the session open (R4 #662)
        let mut cs: Vec<(u16, f64, f64, f64, f64)> = vec![]; // (start minute, o, h, l, c)
        for z in b.iter() {
            let q = z.m.saturating_sub(m0) / bar;
            if cs.last().map(|c| c.0.saturating_sub(m0) / bar) == Some(q) { let c = cs.last_mut().unwrap(); c.2 = c.2.max(z.h); c.3 = c.3.min(z.l); c.4 = z.c; } else { cs.push((z.m, z.o, z.h, z.l, z.c)); }
        }
        let n = cs.len();
        let (mut stoch_up, mut stoch_dn): (Option<usize>, Option<usize>) = (None, None); // candle of the latest qualifying SlowK cross
        let mut pos: Option<(f64, f64, f64)> = None; // (dir, entry, stop)
        let mut em = 0; // entry minute (R4 #725)
        let mut pend: Option<(f64, f64)> = None;      // entry next candle: (dir, initial stop)
        use crate::intraday_ep::Fill; // entries fill at a candle open
        let push = |out: &mut Vec<Trade>, d: f64, em: u16, en: f64, xp: f64, why: &str, xm: (u16, Fill)| out.push(crate::intraday::filled(&x.r[j].ticker, Trade { dir: d, legs: vec![Leg { i: j, px: en, w: 1.0 }], exit_i: j, exit_px: xp, reason: why.into(), entry_kind: "open", signal_i: j, open: false, exits: vec![] }, (em, Fill::Open), xm));
        for (k, &(m, o, h, l, c)) in cs.iter().enumerate() {
            // fills on this candle
            if let Some((d, stop0)) = pend.take() { pos = Some((d, o, stop0)); em = m; }
            if let Some((d, en, stop)) = pos {
                let hit = if d > 0. { l <= stop } else { h >= stop };
                if hit {
                    let xp = if d > 0. { stop.min(o) } else { stop.max(o) };
                    let z = b.iter().find(|z| z.m >= m && if d > 0. { z.l <= stop } else { z.h >= stop }).expect("the candle reached the stop");
                    push(&mut out, d, em, en, xp, "trailing stop", (z.m, Fill::level(z, xp))); pos = None;
                }
            }
            // indicators on this candle's close (the series continues across days)
            e2 = if e2.is_nan() { c } else { e2 + a2 * (c - e2) };
            e10 = if e10.is_nan() { c } else { e10 + a10 * (c - e10) };
            let macd = e2 - e10;
            sg = if sg.is_nan() { macd } else { sg + a5 * (macd - sg) };
            hist.push((h, l, c));
            let nh = hist.len();
            let f = if nh >= 5 { let hh = hist[nh - 5..].iter().map(|v| v.0).fold(f64::NEG_INFINITY, f64::max); let ll = hist[nh - 5..].iter().map(|v| v.1).fold(f64::INFINITY, f64::min); if hh > ll { 100. * (c - ll) / (hh - ll) } else { 50. } } else { f64::NAN };
            fk.push(f);
            let s = if nh >= 6 { (fk[nh - 1] + fk[nh - 2]) / 2. } else { f64::NAN };
            sk.push(s);
            let d = if nh >= 7 { (sk[nh - 1] + sk[nh - 2]) / 2. } else { f64::NAN };
            sd.push(d);
            let crossed_up = nh >= 8 && sk[nh - 1] > sd[nh - 1] && sk[nh - 2] <= sd[nh - 2];
            let crossed_dn = nh >= 8 && sk[nh - 1] < sd[nh - 1] && sk[nh - 2] >= sd[nh - 2];
            if crossed_up && s <= 30. { stoch_up = Some(k); }
            if crossed_dn && s >= 70. { stoch_dn = Some(k); }
            let (mc_up, mc_dn) = (!pm.is_nan() && macd > sg && pm <= ps, !pm.is_nan() && macd < sg && pm >= ps);
            pm = macd; ps = sg;
            if k + 1 == n { // last candle of the day: flat at its close
                if let Some((d, en, _)) = pos.take() { push(&mut out, d, em, en, c, "day end", (b[b.len() - 1].m, Fill::Close)); }
                break;
            }
            // trailing stop for the next candle: previous (this) candle's extreme, only in the trade's favour
            if let Some((d, en, stop)) = pos {
                let ns = if d > 0. { (l - dist).max(stop) } else { (h + dist).min(stop) };
                pos = Some((d, en, ns));
            }
            // entry setup (flat, outside the no-entry window 11:15-13:15 measured on the signal candle's start + length)
            let t_end = m + bar; // candle end minute of the day
            let lunch = t_end > 11 * 60 + 15 && t_end <= 13 * 60 + 15;
            if pos.is_none() && !lunch {
                if mc_up && s <= 70. && stoch_up.map_or(false, |q| k - q <= 2) { pend = Some((1., l - dist)); }
                else if mc_dn && s >= 30. && stoch_dn.map_or(false, |q| k - q <= 2) { pend = Some((-1., h + dist)); }
            }
        }
    }
    Some(out)
}
