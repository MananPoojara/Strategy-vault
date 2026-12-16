//! Larry Levin (with Dan O'Brien), "Secrets of an Electronic Futures Trader" and "Advanced Techniques" (Secrets of Traders 2006), Advanced Techniques (ll2.pdf)
//! "The Smallest Day in 8 Days" (pdf pp.37-39, S&P 500 futures daily charts); research share Larry Levin - Secrets of An Electronic Futures Trader & Advanced Techniques;
//! catalogue book D055214, audit report authors/catalog-1214/audit-reads/reports/D055214.md. Book id `lonr8`. Lane K2 (catalogue 1214, 16 Dec 2026).
//! Independent check authors/catalog-1214/K2w/lonr8_ref.py. Daily rule run on the Norgate E-mini S&P 500 continuous contract (&ES, back-adjusted; ranges are unchanged
//! by the additive adjustment), registered in futures.rs.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const REVIEWED: &[&str] = &["lonr8_nr8"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings; 4 card-specific unstated choices, numbered one per item] (1) The book gives no profit or time exit: the trade is held to the close of the day after the setup (the authors are day traders, 'be prepared for a big day'), unless the opposite order, which is the protective stop, is filled first. (2) 'If the overnight market tells me the market will gap open, I wait': a day that opens outside the setup day's range is skipped. (3) The orders sit one tick (0.25) beyond the setup day's high and low (the book says 'the breakout of the last days' range'); a buy fills at high + 1 tick, a sell at low - 1 tick; the protective stop is the other order. (4) When both orders are reached on the day the one nearer the open fills first and the other stops it out the same day. The book's rule 'never count a holiday shortened trading day' needs an exchange half-day calendar and is not applied. The smallest day = the range (high minus low) of the setup day is the smallest of the last 8 days including itself (ties count). One contract, no costs, the personal risk cap ('as long as you can handle the risk') is not applied.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "lonr8_nr8", name: "Levin / O'Brien Smallest Day in 8 Days: buy and sell stops at the narrow day's breakout, the unfilled order the stop, held to the next close (S&P 500 futures)", group: "Secrets of Traders · Advanced Techniques (Smallest Day in 8 Days)",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "lonr8", rules: &[
            "F|\"if today's range is the smallest day in the last 8 days, tomorrow's day may be explosive\" (ll2 p.37); \"never count a holiday shortened trading day\"",
            "E|\"One way to trade this is to place orders to buy and sell the breakout of the last days' range before the open.\" (p.37)",
            "X|\"Whichever order is not filled will act as your protective stop, as long as you can handle the risk.\" (p.37); \"if the overnight market tells me the market will gap open, I wait a while\""],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "lonr8_nr8").then_some(("lonr8_nr8", "Levin Smallest Day in 8 Days", "NR8 breakout straddle"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("days", "The narrowest range of the last N days (8)", 8., 3., 20., 1.), p("tick", "Order offset beyond the high and low, price units (0.25 on the E-mini)", 0.25, 0., 5., 0.05)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (n, tick) = (g("days").round().max(2.) as usize, g("tick"));
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out = vec![];
    for t in from.max(n - 1)..to {
        let rg = h[t] - l[t];
        if (t + 1 - n..t).any(|j| h[j] - l[j] < rg) { continue; }
        let d = t + 1;
        if o[d] > h[t] || o[d] < l[t] { continue; }
        let (bl, sl) = (h[t] + tick, l[t] - tick);
        let (bt, st) = (h[d] >= bl, l[d] <= sl);
        let long = if bt && st { bl - o[d] <= o[d] - sl } else if bt { true } else if st { false } else { continue };
        let (ep, stop) = if long { (bl, sl) } else { (sl, bl) };
        let stopped = if long { l[d] <= stop } else { h[d] >= stop };
        if stopped { out.push(mk(if long { 1. } else { -1. }, d, ep, "stop", d, stop, "opposite order", false, t)); }
        else { out.push(mk(if long { 1. } else { -1. }, d, ep, "stop", d, c[d], "next close", false, t)); }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn straddles_the_smallest_day_and_exits_at_the_close_or_the_opposite_order() {
        let mut st = 777u64; let mut c = 1000.;
        let r: Vec<Row> = (0..2000).map(|i| { st = st.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); let u = ((st >> 33) as f64) / (1u64 << 31) as f64; let w = 0.5 + 6. * u * u; c += (u - 0.5) * 6.;
            Row { ticker: "T".into(), date: format!("{:05}", i), open: c - 0.1, high: c + w, low: c - w, close: c, volume: None } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("lonr8_nr8", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty() && t.iter().any(|z| z.dir > 0.) && t.iter().any(|z| z.dir < 0.));
        for z in &t { assert_eq!(z.exit_i, z.legs[0].i); assert_eq!(z.legs[0].i, z.signal_i + 1); }
        assert!(run("lonr8_x", &x, 0, 5, &Params::new()).is_none());
    }

    #[test]
    fn a_day_that_reaches_both_orders_fills_the_nearer_and_stops_out_the_same_day() {
        let bar = |i: usize, o: f64, h: f64, l: f64, c: f64| Row { ticker: "T".into(), date: format!("{:05}", i), open: o, high: h, low: l, close: c, volume: None };
        let mut r: Vec<Row> = (0..7).map(|i| bar(i, 100., 102.5, 97.5, 100.)).collect(); // range 5
        r.push(bar(7, 100., 103., 97., 100.)); // range 6
        r.push(bar(8, 100.5, 101., 100., 100.5)); // the smallest of the last 8 (range 1): orders at 101.25 and 99.75
        r.push(bar(9, 100.6, 102., 99., 101.)); // opens inside the range and reaches both: the buy (0.65 away) fills first, the sell stops it out at 99.75
        r.push(bar(10, 100., 104., 96., 100.));
        let x = Ctx::new(&r, &r, &[]);
        let t = run("lonr8_nr8", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert!(t[0].dir > 0. && (t[0].legs[0].px - 101.25).abs() < 1e-9 && t[0].legs[0].i == 9 && t[0].exit_i == 9 && (t[0].exit_px - 99.75).abs() < 1e-9, "{:?}", (t[0].dir, t[0].legs[0].px, t[0].exit_px));
        // the mirror: open nearer the sell order sells first and the buy order stops it out
        let mut r2 = r.clone(); r2[9] = bar(9, 100.1, 102., 99., 101.);
        let x2 = Ctx::new(&r2, &r2, &[]);
        let t2 = run("lonr8_nr8", &x2, 0, r2.len() - 1, &Params::new()).unwrap();
        assert!(t2.len() == 1 && t2[0].dir < 0. && (t2[0].legs[0].px - 99.75).abs() < 1e-9 && (t2[0].exit_px - 101.25).abs() < 1e-9);
    }
}
