//! Alex Saitta, "A price- and volume-based system" (Stocks & Commodities V14:3, March 1996; research share Trading Knowledge I/Stocks & Commodities DVD 11.26/
//! VOLUMES/V14/C03/TRADERS.pdf = the Traders' Tips page 138-140 that prints the TradeStation code, defaults Length = 20 and Length2 = 10). Book id `saitpv`.
//! Stop and reverse on the 20-day average of the close, the volume-confirmed version: a close crossing over the average on above-average volume buys, a close
//! crossing under it on above-average volume sells short, each position is closed by the opposite cross. Entries and exits at the close.
//! Lane K1 (3 Dec 2026, Q554 tier A, row A2060). Independent reference authors/conv-1123/K1/q554/saitpv_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "saitpv";
const ID: &str = "saitpv_cross";

const NOTE: &str = "[Declared readings; 3 card-specific unstated choices] Source: the Traders' Tips page (V14:3 pp.138-140) gives Alex Saitta's system as TradeStation code, 'enter or exit on close': Long Entry = Close crosses over Average(Close, Length) and Volume > Average(Volume, Length2); Long Exit = Close crosses below Average(Close, Length); Short Entry = Close crosses below Average(Close, Length) and Volume > Average(Volume, Length2); Short Exit = Close crosses over Average(Close, Length); defaults Length 20 and Length2 10. (The TechniFilter version without the volume test always reverses on the cross; p.volume = 0 gives it.) Saitta's own article is APRICEA.pdf (V14:3 pp.103-105): a continuous T-bond contract 1988-1995, total profit $12,504 without the volume test and $35,472 with it. Choices: (1) 'crosses over' = the close is above the average today and was at or below it yesterday (and the mirror); (2) the volume average includes the day's own volume (TradeStation Average(Volume, Length2) at the current bar); (3) a position is closed by the opposite cross whether or not the volume test passes, and the opposite entry on the same close needs the volume test (otherwise the system is flat until the next volume-confirmed cross). Needs volume, Run on actual stocks (US S&P 500 and NSE Nifty 50 baskets).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Saitta price-and-volume system: stop and reverse on the 20-day average cross, entries confirmed by above-average volume", group: "Saitta · Price- and volume-based system", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Close crosses over Average(Close,Length) and Volume > Average(Volume,Length2)\" (Length 20, Length2 10)",
            "E|Long Entry: Close crosses over Average(Close,Length) and Volume > Average(Volume,Length2); Short Entry: Close crosses below Average(Close,Length) and Volume > Average(Volume,Length2); enter on the close",
            "X|Long Exit: Close crosses below Average(Close,Length); Short Exit: Close crosses over Average(Close,Length); exit on the close"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("saitpv_cross", "Saitta price and volume", "average cross with volume")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("len", "Length: moving average of the close (printed default 20)", 20., 5., 100., 5.), p("len2", "Length2: moving average of the volume (printed default 10)", 10., 3., 50., 1.), p("volume", "Volume test on entries: 1 (printed, the improved version) or 0 (the plain cross, always in the market)", 1., 0., 1., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (len, len2, vt) = (g("len", 20.).round() as usize, g("len2", 10.).round() as usize, g("volume", 1.) >= 0.5);
    let c = &x.c;
    let n = c.len();
    let vol: Vec<f64> = x.r.iter().map(|r| r.volume.filter(|v| v.is_finite() && *v > 0.0).unwrap_or(f64::NAN)).collect();
    let sma = |v: &[f64], i: usize, k: usize| -> f64 { if i + 1 < k { return f64::NAN; } let w = &v[i + 1 - k..=i]; if w.iter().any(|a| !a.is_finite()) { f64::NAN } else { w.iter().sum::<f64>() / k as f64 } };
    let mut out: Vec<Trade> = Vec::new();
    let mut cur: Option<(f64, usize)> = None;
    let mut push = |out: &mut Vec<Trade>, d: f64, e: usize, xi: usize, why: &str, open: bool| out.push(Trade { dir: d, legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: xi, exit_px: c[xi], reason: why.into(), entry_kind: "close", signal_i: xi, open, exits: vec![] });
    for t in from.max(len.max(len2) + 1)..=to {
        let (a0, a1) = (sma(c, t, len), sma(c, t - 1, len));
        if !a0.is_finite() || !a1.is_finite() { continue; }
        let up = c[t] > a0 && c[t - 1] <= a1;
        let dn = c[t] < a0 && c[t - 1] >= a1;
        let vok = !vt || { let av = sma(&vol, t, len2); vol[t].is_finite() && av.is_finite() && vol[t] > av };
        if let Some((d, e)) = cur {
            if (d > 0.0 && dn) || (d < 0.0 && up) { push(&mut out, d, e, t, "Opposite cross", false); cur = None; }
        }
        if cur.is_none() {
            if up && vok { cur = Some((1.0, t)); } else if dn && vok { cur = Some((-1.0, t)); }
        }
    }
    if let Some((d, e)) = cur { push(&mut out, d, e, to, "open", true); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn saitpv_reverses_on_the_cross() {
        let r = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5);
        for z in &t { assert!(z.exit_i >= z.legs[0].i); }
        for w in t.windows(2) { assert!(w[1].legs[0].i >= w[0].exit_i); }
    }
}
