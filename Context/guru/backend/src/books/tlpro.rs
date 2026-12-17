//! Noble DraKoln, "Trade Like a Pro: 15 High-Profit Trading Strategies" (Wiley 2009; D012629), the author trend method used under all fifteen option overlays: price crossing the 50-day moving average ("MovingAvg(C,50)" in the chart captions), pdf p.113-115, 153, 155, 182-183.
//! "To put it concisely, the 50-day moving average (MA) is a key way to be able to see whether the market is a bullish or bearish market" (pdf 113); "Swing or position traders would have most likely attempted to simply short the market once it crossed the 50-day MA" (pdf 114);
//! "In Figure 10.7 a trader has entered the S&P 500 on a 50-day MA crossover ... we see the S&P 500 drop in value and come back to the 50-day MA. At that time the long position ... should be exited" (pdf 182-183); "If the long futures contract is exited when the market crosses back below the 50-day MA ... a total of a $44 gain" (pdf 153).
//! Book id `tlpro`. Lane K5 (16 Dec 2026). One card on the Norgate continuous E-mini S&P 500, gold and euro FX (futures.rs CARDS_K5TL), three of the markets of the examples (crude oil is refused by the engine on invalid back-adjusted prices). The 15 option structures themselves are discretionary or need options on futures and are not run.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const BOOK: &str = "tlpro";
pub const ID: &str = "tlpro_ma50";
pub fn reviewed(id: &str) -> bool { id == ID }

const NOTE: &str = "[Printed trend method; unverified] Price crossing the 50-day moving average is the entry and its return to the average the exit of the underlying futures or spot leg (S&P 500 pdf 182-183, gold pdf 153, euro pdf 155): long above the average, short below it, the position reversing at each crossing (reversing, not flat: the book states both halves, a long entered on the cross up and exited on the return to the average (pdf 182-183) and a short entered on the cross down (pdf 114), so the exit and the opposite entry fall on the same crossing and no fifth choice is counted; the long-only same-family card is apitc_ma50, Patel, long above the 50-day average and out otherwise). Borderline by the audit: the book states the method and shows hindsight results on charts, and the 15 option structures built on it are discretionary (\"There are no hard-and-fast rules\") or need options on futures, which are not held, so they are not run. 4 unstated choices (R4 #339), each a labelled reading: (1) a cross is a close beyond the 50-day simple average of the close, not an intraday touch; (2) the position changes at the next day's open after the crossing close; (3) the Norgate continuous futures of the book's examples: E-mini S&P 500, gold and euro FX (crude oil, also an example market, is not run: on the Norgate back-adjusted crude series the engine refuses the trade list because one trade has invalid, non-positive back-adjusted prices, and publishes no performance); (4) the position is always long or short once the first crossing has happened (the reading that joins the book's two stated halves), no money stop (the book protects the trade with options; one example uses a $500 stop on pdf 260), the first position at the first crossing, no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Trend method: long above and short below the 50-day moving average, reversing at each crossing", group: "Trade Like a Pro · 50-day MA", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "E|\"the 50-day moving average (MA) is a key way to be able to see whether the market is a bullish or bearish market\" (pdf 113); \"a trader has entered the S&P 500 on a 50-day MA crossover\" (pdf 182); \"simply short the market once it crossed the 50-day MA\" (pdf 114)",
            "X|\"come back to the 50-day MA. At that time the long position ... should be exited\" (pdf 183); \"exited when the market crosses back below the 50-day MA\" (pdf 153); the short euro: \"the cue to exit the spot euro position\" when it hits the average on the way up (pdf 155)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some((ID, "Trade Like a Pro · 50-day MA", "moving average cross")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    reviewed(id).then(|| vec![ParamDef { key: "len", label: "Moving average length, days (printed 50)", def: 50., min: 5., max: 250., step: 1. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let n = p.get("len").copied().filter(|v| v.is_finite()).unwrap_or(50.).round().max(2.) as usize;
    let (o, c) = (&x.o, &x.c);
    let mut m = vec![f64::NAN; c.len()]; let mut s = 0.;
    for i in 0..c.len() { s += c[i]; if i >= n { s -= c[i - n]; } if i + 1 >= n { m[i] = s / n as f64; } }
    let (mut prev, mut pos) = (0i8, None::<(f64, usize, f64)>);
    let mut out = vec![];
    for i in 0..to {
        if !m[i].is_finite() { continue; }
        let st = if c[i] > m[i] { 1i8 } else if c[i] < m[i] { -1 } else { 0 };
        if st == 0 { continue; }
        if prev != 0 && st != prev {
            if let Some((d, e, ep)) = pos { if e >= from { out.push(mk(d, e, ep, "open", i + 1, o[i + 1], "recross", false, i)); } }
            pos = Some((st as f64, i + 1, o[i + 1]));
        }
        prev = st;
    }
    if let Some((d, e, ep)) = pos { if e >= from && e <= to { out.push(mk(d, e, ep, "open", to, c[to], "open", true, e)); } }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn reverses_at_each_crossing() {
        let c: Vec<f64> = (0..900).map(|i| 100. + 20. * (i as f64 / 45.).sin() + 3. * (i as f64 / 3.3).cos()).collect();
        let r: Vec<Row> = c.iter().enumerate().map(|(i, &v)| Row { ticker: "T".into(), date: format!("{}", i), open: v + 0.1, high: v + 1., low: v - 1., close: v, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5 && t.iter().any(|z| z.dir == 1.) && t.iter().any(|z| z.dir == -1.));
        assert!(run("tlpro_x", &x, 0, 5, &Params::new()).is_none());
    }
}
