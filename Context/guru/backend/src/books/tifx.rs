//! Trading International LLC, "Trading for a Living in The Forex Market" (tradingintl.com, 2004 training manual), section 'Moving Averages', pp.54-56 of the manual (pdf pp.56-58),
//! catalogue row D049117 (lead-checked, R4 #502). Book id `tifx`. The two-moving-average signal: "to use two charts, a combination of moving averages for 4 and 9 days may be used ... A buying
//! signal ... occurs when the shorter term of two consecutive averages (4 days) intersects the longer (9 days) upward. A selling signal occurs when the reverse happens." Daily bars; run here on
//! the Norgate currency futures (declared adaptation, R4 #340/#471; spot FX is not held). Lane K2 (20 Dec 2026). Independent check authors/conv-1123/K2/tifx_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "tifx";
const ID: &str = "tifx_ma49";

const NOTE: &str = "[Stated rule, no printed results + 4 card-specific unstated choices (R4 #339); UNVERIFIED] Printed (pp.55-56 of the manual): with two moving averages, for example 4 and 9 days, a buying signal occurs when the 4-day average intersects the 9-day upward, a selling signal when the reverse happens; the manual names simple, linearly weighted and exponential averages and no results are printed. Declared adaptation (R4 #340, #471): the manual is about spot currencies, which are not held; the card runs on the Norgate daily currency futures. Four counted choices: (1) the simple average of the closes; (2) a cross is read on the close, the order fills at the next bar's open; (3) always in the market, a sell signal closes the long and reverses; (4) a cross is the 4-day average moving from at or below to above the 9-day (or the reverse), so a touch counts only when the next close separates them. Not coded: the three-average 4/9/18 version (a buying 'warning' when the 4-day crosses both, 'confirmed' when the 9-day crosses the 18-day; the manual prints no exit and no size for the warning), the other pairs named (5/20/60, 7/21/90) and the LMA / EMA types.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Trading Intl two-average cross: long when the 4-day average crosses above the 9-day, short on the reverse", group: "Trading for a Living in The Forex Market \u{b7} Moving averages", dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
            "E|\"A buying signal on a two-moving average combination, for example, for 4 and 9 days, occurs when the shorter term of two consecutive averages (4 days) intersects the longer (9 days) upward.\" (p.55)",
            "X|\"A selling signal occurs when the reverse happens\": the opposite cross closes the trade and reverses it (always in)",
            "F|daily bars, simple averages of 4 and 9 closes",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((BOOK, "Trading Intl 4/9 average cross", "SMA 4 / 9")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("fast", "Short average, days (printed 4)", 4., 2., 50., 1.), p("slow", "Long average, days (printed 9)", 9., 3., 100., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d).round().max(2.) as usize;
    let (f, s) = (g("fast", 4.), g("slow", 9.));
    if f >= s { return None; }
    let c = &x.c;
    let diff = |i: usize| c[i + 1 - f..=i].iter().sum::<f64>() / f as f64 - c[i + 1 - s..=i].iter().sum::<f64>() / s as f64;
    let mut out: Vec<Trade> = Vec::new();
    let mut cur: Option<(f64, usize, f64, usize)> = None; // direction, entry bar, entry price, signal bar
    let close = |out: &mut Vec<Trade>, (d, e, px, sg): (f64, usize, f64, usize), i: usize, xp: f64, open: bool| out.push(Trade { dir: d, legs: vec![Leg { i: e, px, w: 1. }], exit_i: i, exit_px: xp, reason: if open { "open".into() } else { "reversed".into() }, entry_kind: "open", signal_i: sg, open, exits: vec![] });
    for i in from.max(s)..=to {
        let sg = i - 1; // signal bar: needs the average difference on sg and sg-1
        if sg < s { continue; }
        let (a, b) = (diff(sg - 1), diff(sg));
        let d = if a <= 1e-9 && b > 1e-9 { 1. } else if a >= -1e-9 && b < -1e-9 { -1. } else { continue };
        if let Some(t) = cur { close(&mut out, t, i, x.o[i], false); }
        cur = Some((d, i, x.o[i], sg));
    }
    if let Some(t) = cur { if t.1 < to { close(&mut out, t, to, c[to], true); } }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cross_fills_at_the_next_open_and_reverses() {
        let r = super::super::sctraub::tests::bars(600);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5);
        for q in &t { assert_eq!(q.legs[0].i, q.signal_i + 1); assert_eq!(q.legs[0].px, x.o[q.legs[0].i]); }
        for w in t.windows(2) { assert_eq!(w[0].exit_i, w[1].legs[0].i); assert_eq!(w[0].dir, -w[1].dir); }
    }
}
