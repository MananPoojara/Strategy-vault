//! MetaTrader 4 expert advisors from the research share (Q553, code files with complete entry AND exit logic; code counts even without a book). Book id `mqea`.
//! Source read in full from the .mq4 text: "2008.mq4" (Sergejs Bogdanovs, 33 Experts from 2008 MQL Championship; USB HDD 1/META TRADER/MetaTrader/33 Experts from 2008 MQL Championship/2008.mq4).
//! EA8-IMA-Expert.mq4 was dropped (K4 REV-1203-K2-q553-b1): decompiled code (R4 #53/#458) and a twin of the live mqma_moving_average.
//! The rule is on closed bars of the chart timeframe; run on daily bars of the held India / US index series (declared adaptation: the EAs are forex scripts on any chart).
//! Lane K2 (3 Dec 2026, Q553 batch 1). Independent reference authors/conv-1123/K2q553/ref_mqea.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "mqea";
const RSI_ID: &str = "mqea_rsi_levels";

const NOTE_RSI: &str = "[Declared adaptation; 3 card-specific unstated choices] Source 2008.mq4 (Bogdanovs, MQL Championship 2008): Signal() = +1 when RSI(14) of bar 2 is below 40 and RSI of bar 1 is above 40, -1 when bar 2 is above 60 and bar 1 below 60; OpenPosition() sends a market order at the first tick of the next bar, ClosePosition() closes a long on -1 and a short on +1, and the next tick opens the opposite order (the signal still stands), so the system is always in the market after the first signal. Lot size is margin-based in the code (MR = 0.6) and is not part of the signal: one unit here. (1) iRSI is read as the standard Wilder-smoothed RSI (the engine's rsi); (2) the chart timeframe is not fixed in the code: daily bars; (3) fills are the next bar's open (the EA trades at the first tick of the new bar). No slippage or spread beyond the engine's cost inputs. Forex EA on any chart; run on actual index series only.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![
        StrategyDef { id: RSI_ID, name: "MQL Championship 2008 RSI-levels EA: RSI(14) crossing back over 40 buys, crossing under 60 sells, always reversing", group: "MetaTrader expert advisors (research share)", session: 0,
            dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
            rules: &[
                "F|Signal() = +1 when iRSI(14, bar 2) < 40 and iRSI(14, bar 1) > 40; -1 when iRSI(bar 2) > 60 and iRSI(bar 1) < 60 (2008.mq4)",
                "E|OpenPosition(): OrderSend OP_BUY / OP_SELL at market when no order is open",
                "X|ClosePosition(): a long is closed when Signal() < 0, a short when Signal() > 0 (the opposite order follows)"],
            notes: NOTE_RSI, claim: None },
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id { RSI_ID => Some(("mqea_rsi_levels", "MetaTrader RSI levels EA", "RSI crossing back over 40 / under 60")), _ => None }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        RSI_ID => Some(vec![p("period", "RSI period (printed 14)", 14., 5., 30., 1.), p("levup", "Upward cross level (printed 40)", 40., 20., 50., 5.), p("levdn", "Downward cross level (printed 60)", 60., 50., 80., 5.)]),
        _ => None,
    }
}

fn trade(d: f64, e: usize, x: &Ctx, exit_i: usize, exit_px: f64, reason: &str, open: bool) -> Trade {
    Trade { dir: d, legs: vec![Leg { i: e, px: x.o[e], w: 1.0 }], exit_i, exit_px, reason: reason.into(), entry_kind: "open", signal_i: e - 1, open, exits: vec![] }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != RSI_ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let n = x.c.len();
    let mut out: Vec<Trade> = Vec::new();
    let mut pos: Option<(f64, usize)> = None; // direction, entry bar
    let push_close = |out: &mut Vec<Trade>, pos: &mut Option<(f64, usize)>, t: usize| { if let Some((d, e)) = pos.take() { out.push(trade(d, e, x, t, x.o[t], "opposite signal", false)); } };
    {
        let per = g("period", 14.) as usize;
        let (up, dn) = (g("levup", 40.), g("levdn", 60.));
        let r = crate::connors::rsi(&x.c, per);
        for t in from.max(per + 3)..=to {
            let (r1, r2) = (r[t - 1], r[t - 2]);
            if r1.is_nan() || r2.is_nan() { continue; }
            let sig = if r2 < up && r1 > up { 1.0 } else if r2 > dn && r1 < dn { -1.0 } else { 0.0 };
            if sig == 0.0 { continue; }
            if let Some((d, _)) = pos { if d == sig { continue; } push_close(&mut out, &mut pos, t); }
            pos = Some((sig, t));
        }
    }
    if let Some((d, e)) = pos { let l = to.min(n - 1); out.push(trade(d, e, x, l, x.c[l], "open", true)); }
    Some(out.into_iter().filter(|z| z.legs[0].i >= from).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mqea_orders_are_sane() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        for id in [RSI_ID] {
            let t = run(id, &x, 0, r.len() - 1, &Params::new()).unwrap();
            assert!(!t.is_empty());
            for z in &t { assert!(z.exit_i >= z.legs[0].i); }
            for w in t.windows(2) { assert!(w[1].legs[0].i >= w[0].exit_i); }
        }
    }
}
