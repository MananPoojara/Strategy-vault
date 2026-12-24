//! Tortoise Capital Management, "ETF Seminar" (tortoisecapital.com, 2004; research share USB HDD 2/tRADING KNO-2/Tortoise Capital EFT Seminar/CaseStudies/
//! CaseStudies(many)/ETFseminar1.pdf, slides 153-168 of 255, text layer). Book id `tcetfv`. The "ETF Volatility Swing System" (ETFV): six printed rules per side,
//! main indexes only (DIA, SPY, QQQQ, MDY, IWM, SMH): trade with the 200-day trend, buy a close at least 1% (more when volatile: 1% per 15% of 40-day historical
//! volatility) under the 10-day average with the high under it, add a unit while the set-up repeats, leave at the close after a close back over the 10-day average.
//! Index-only (run on the NSE and US index series, a declared adaptation of the ETF proxies). Lane K1 (2 Dec 2026, Q544 unresolved T825).
//! Independent reference authors/conv-1123/K1/q544/etfv_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "tcetfv";
const ID: &str = "tcetfv_volswing";

const NOTE: &str = "[Declared readings; 4 card-specific unstated choices] The slides (ETFV System Rules: Buys / Sells, slides 158-165) print six rules for each side. Buys: (1) today's close above the 200-day SMA, (2) today's high below the 10-day SMA, (3) today's close at least 1% below the 10-day SMA for each 15% of the 40-day historical volatility (table: 5-15% -> 1%, 20% -> 1.33%, 25% -> 1.67% ... 45% -> 3%, i.e. 'HV / 15 %' with a 1% floor), (4) buy at the close (or tomorrow's open; the close is preferred), (5) buy another unit if the set-up conditions repeat while in the trade, (6) exit at today's close when yesterday's close is above the 10-day SMA. Sells: the mirror image (close under the 200-day SMA, low over the 10-day SMA, close at least the same stretch ABOVE the 10-day SMA, exit when yesterday's close is under the 10-day SMA). The Sells slide (printed 160) repeats the Buys slide (it prints '<>' for the signs and 'Buy'); it is read as the mirror. Historical volatility = standard deviation of ln(close / yesterday's close) over 40 bars x 100 x sqrt(256). Choices: (1) the standard deviation is the sample one (n-1; p.hvsamp = 0 gives the population one) and the 10-day SMA in rule 6 is the average as of yesterday's close; (2) the exit test starts on the bar after the first entry and is made before any add-on, a bar that exits is not re-entered the same day; (3) units are equal and the number of units is not capped; the trade's entry price is their average and the return is that of the unit-average position; (4) one direction at a time. Entries are at the close (no look-ahead: the set-up uses the same bar's close). The slides are for ETFs on the US indexes; run here on index series only (NSE indexes, SPX / NDX / DJI), a declared adaptation.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Tortoise ETF Volatility Swing System (ETFV): buy a close stretched under the 10-day average in a 200-day uptrend (volatility-scaled), add while it repeats, leave after a close back over the average", group: "Tortoise Capital · ETF Volatility Swing", session: 0,
        dir: "Both", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Today's close >200d SMA\"; \"Today's High < 10d SMA\"; \"Today's Close is at least 1% < 10d SMA for each 15% of 40 day Historical Volatility\" (slide 158; sells are the mirror, slide 160)",
            "E|\"Buy at the close (or tomorrow's opening)\" (the close is preferred); \"Buy another unit if setup conditions repeat while you are in the trade\" (slide 158)",
            "X|\"Exit at today's close when yesterday's close is > 10d SMA\" (long) / \"< 10d SMA\" (short) (slide 158 / 160); HV(40) = STD(ln(close / yesterday's close), 40) x 100 x sqrt(256) (slide 165)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("tcetfv_volswing", "Tortoise ETF volatility swing", "stretch under the 10-day average")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("hvstep", "Historical volatility step, % (printed: 1% stretch for each 15% of volatility)", 15., 5., 30., 5.), p("minstretch", "Minimum stretch under / over the 10-day SMA, % (printed 1)", 1., 0.5, 3., 0.5), p("side", "Side: 0 both (printed), 1 long only, 2 short only", 0., 0., 2., 1.), p("hvsamp", "Volatility standard deviation: 1 sample (n-1), 0 population", 1., 0., 1., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (hvstep, minst) = (g("hvstep", 15.), g("minstretch", 1.));
    let side = g("side", 0.).round() as i32;
    let samp = g("hvsamp", 1.) >= 0.5;
    let (h, l, c) = (&x.h, &x.l, &x.c);
    let n = c.len();
    let sma = |len: usize, i: usize| -> f64 { c[i + 1 - len..=i].iter().sum::<f64>() / len as f64 };
    let hv = |i: usize| -> f64 {
        let r: Vec<f64> = (i - 39..=i).map(|k| (c[k] / c[k - 1]).ln()).collect();
        let m = r.iter().sum::<f64>() / 40.0;
        let ss: f64 = r.iter().map(|v| (v - m) * (v - m)).sum();
        (ss / if samp { 39.0 } else { 40.0 }).sqrt() * 100.0 * 256f64.sqrt()
    };
    let setup = |i: usize| -> f64 {
        // +1 long set-up, -1 short set-up, 0 none (uses the bar i's own close)
        let (s10, s200) = (sma(10, i), sma(200, i));
        let st = minst.max(hv(i) / hvstep) / 100.0;
        if side != 2 && c[i] > s200 && h[i] < s10 && c[i] <= s10 * (1.0 - st) { return 1.0; }
        if side != 1 && c[i] < s200 && l[i] > s10 && c[i] >= s10 * (1.0 + st) { return -1.0; }
        0.0
    };
    let mut out: Vec<Trade> = Vec::new();
    let mut t = from.max(200);
    let mut pos: Option<(f64, Vec<usize>)> = None; // direction, unit bars
    while t <= to {
        if let Some((d, units)) = pos.take() {
            // exit test: yesterday's close beyond yesterday's 10-day SMA
            let s10y = sma(10, t - 1);
            let back = if d > 0.0 { c[t - 1] > s10y } else { c[t - 1] < s10y };
            if back && t > units[0] {
                let w = 1.0 / units.len() as f64;
                let legs: Vec<Leg> = units.iter().map(|&u| Leg { i: u, px: c[u], w }).collect();
                out.push(Trade { dir: d, legs, exit_i: t, exit_px: c[t], reason: "Back over the 10-day SMA".into(), entry_kind: "close", signal_i: t, open: false, exits: vec![] });
                t += 1; continue;
            }
            let mut units = units;
            if setup(t) == d { units.push(t); }
            pos = Some((d, units));
            t += 1; continue;
        }
        let s = setup(t);
        if s != 0.0 { pos = Some((s, vec![t])); }
        t += 1;
    }
    if let Some((d, units)) = pos {
        let w = 1.0 / units.len() as f64;
        let legs: Vec<Leg> = units.iter().map(|&u| Leg { i: u, px: c[u], w }).collect();
        out.push(Trade { dir: d, legs, exit_i: to.min(n - 1), exit_px: c[to.min(n - 1)], reason: "open".into(), entry_kind: "close", signal_i: to, open: true, exits: vec![] });
    }
    Some(out.into_iter().filter(|z| z.legs[0].i >= from).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tcetfv_orders_are_sane() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        for z in &t { assert!(z.exit_i >= z.legs[0].i); assert!(z.legs.iter().all(|l| l.i <= z.exit_i)); }
        for w in t.windows(2) { assert!(w[1].legs[0].i >= w[0].exit_i); }
    }
}
