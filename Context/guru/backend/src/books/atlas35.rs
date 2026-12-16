//! Atlas-35 Trading System (trading-systems.info; research share USB HDD 1/TradeStation Systems & Indicators/Atlas-35 Trading System/Code.txt, the open TradeStation
//! EasyLanguage code, 1,811 bytes). Book id `atlas35`. A stop-and-reverse daily system on the S&P 500 (Data1) driven by the Dow Jones Utility Average (Data2): a 3-bar
//! exponential average of the utilities close and of 100 x log(utilities / S&P 500), their changes over UpLag = 65 and DnLag = 100 bars, and run counts (44 and 52 bars) of
//! the sign of the utility-average change. Index-only (SPX with the Norgate $DJU series, DJ_UTILITY). Lane K1 (2 Dec 2026, Q548 rows J1:1899 / J1:2200 / J1:431 / J1:432,
//! four copies of the same code). Independent reference authors/conv-1123/K1/q548/atlas_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "atlas35";
const ID: &str = "atlas35_utility";
const UTIL: &str = "DJ_UTILITY";

const NOTE: &str = "[Declared readings; 3 card-specific unstated choices] The code is complete (stop and reverse, every order 'This Bar on close'): alf = 2 / (1 + ndys) with ndys = 3; UtSpR = 100 x log(util / sp); Utav and UtSpRav are exponential averages of the utilities close and of UtSpR (alf); UtDrB = Utav - Utav[UpLag], UtRsB = UtSpRav - UtSpRav[UpLag], UtDrS / UtRsS the same over DnLag; sumx / sumxs count +1 / -1 for each bar UtDrB / UtDrS is positive / negative; bconsec = sumx - sumx[Bcons], sconsec = sumxs - sumxs[Scons]. Bcond = 1 when UtRsB >= Brs and bconsec = Bcons (all the last Bcons changes positive), Bcond = 2 when UtRsB >= BrsOnly; Scond = 1 when UtRsS <= -Srs and sconsec = -Scons, 2 when UtRsS <= -SrsOnly. Buy on the close when not long and Scond = 0 and Bcond > 0; sell short on the close when not short and Bcond = 0 and Scond > 0 (no other exit; the Mark / last-calculated-date input of the code is not used). Defaults are the code's inputs: Brs 0, BrsOnly 3, Bcons 44, UpLag 65, Srs 6, SrsOnly 24, Scons 52, DnLag 100, ndys 3. Choices: (1) the averages start from the first bar's values and no signal is taken before bar 101 (the longest lag + 1; the code does not say what the first bars see); (2) Data2 is the Dow Jones Utility Average (Norgate $DJU, 1929 on), aligned to the S&P 500 dates, a missing utilities day carries the previous value forward; (3) the S&P 500 is the SPX cash index (the code's Data1 is an S&P 500 series; the futures are not used). The code prints no results and no instrument. Index-only; SPX only (the utilities series is a US one).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Atlas-35: utilities-versus-S&P relative strength (3-bar averages, 65 / 100-bar changes, 44 / 52-bar run counts), stop and reverse on the S&P 500", group: "Atlas-35 · Utilities vs S&P", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[UTIL], book: BOOK,
        rules: &[
            "F|UtSpR = 100 * log(util / sp); UtDrB = Utav - Utav[UpLag]; UtRsB = UtSpRav - UtSpRav[UpLag]; bconsec = sumx - sumx[Bcons] (sumx counts +1 / -1 for a positive / negative UtDrB)",
            "E|Bcond = 1 if UtRsB >= Brs and bconsec = Bcons; Bcond = 2 if UtRsB >= BrsOnly; If MarketPosition <= 0 and Scond = 0: Buy This Bar on close when Bcond > 0; the Scond mirror (UtRsS <= -Srs and sconsec = -Scons, or UtRsS <= -SrsOnly) Sell Short",
            "X|No exit other than the opposite signal (stop and reverse on the close)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("atlas35_utility", "Atlas-35 utilities vs S&P", "stop and reverse")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("brs", "Brs: UtRsB level for the Bcons-run buy (code input 0)", 0., 0., 10., 1.), p("brsonly", "BrsOnly: UtRsB level that buys on its own (3)", 3., 1., 10., 1.), p("bcons", "Bcons: bars of positive UtDrB required (44)", 44., 10., 100., 2.), p("uplag", "UpLag: bars for the buy-side changes (65)", 65., 20., 150., 5.), p("srs", "Srs: -UtRsS level for the Scons-run short (6)", 6., 0., 30., 1.), p("srsonly", "SrsOnly: -UtRsS level that shorts on its own (24)", 24., 5., 50., 1.), p("scons", "Scons: bars of negative UtDrS required (52)", 52., 10., 100., 2.), p("dnlag", "DnLag: bars for the short-side changes (100)", 100., 20., 200., 5.), p("ndys", "ndys: smoothing length, alf = 2 / (1 + ndys) (3)", 3., 1., 10., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (brs, brsonly, srs, srsonly) = (g("brs", 0.), g("brsonly", 3.), g("srs", 6.), g("srsonly", 24.));
    let (bcons, uplag, scons, dnlag) = (g("bcons", 44.).round() as usize, g("uplag", 65.).round() as usize, g("scons", 52.).round() as usize, g("dnlag", 100.).round() as usize);
    let alf = (2.0 / (1.0 + g("ndys", 3.))).min(1.0);
    let Some(u0) = x.series(UTIL) else { return Some(vec![]) };
    let c = &x.c;
    let n = c.len();
    // utilities close carried forward over missing days
    let mut u = vec![f64::NAN; n];
    let mut last = f64::NAN;
    for t in 0..n { if u0[t].is_finite() { last = u0[t]; } u[t] = last; }
    let first = u.iter().position(|v| v.is_finite())?;
    let mut utav = vec![f64::NAN; n];
    let mut sav = vec![f64::NAN; n];
    let (mut sumx, mut sumxs) = (vec![0.0; n], vec![0.0; n]);
    let warm = uplag.max(dnlag).max(bcons).max(scons) + 1 + first;
    let mut pos = 0.0f64; // +1 long, -1 short
    let mut cur: Option<(f64, usize)> = None; // direction, entry bar
    let mut out: Vec<Trade> = Vec::new();
    for t in first..n {
        let spr = 100.0 * (u[t] / c[t]).ln();
        if t == first { utav[t] = u[t]; sav[t] = spr; } else { utav[t] = utav[t - 1] + alf * (u[t] - utav[t - 1]); sav[t] = sav[t - 1] + alf * (spr - sav[t - 1]); }
        // sumx / sumxs accumulate the sign of UtDrB / UtDrS (0 until the lag exists)
        let drb = if t >= uplag + first { utav[t] - utav[t - uplag] } else { 0.0 };
        let drs = if t >= dnlag + first { utav[t] - utav[t - dnlag] } else { 0.0 };
        let prev = |v: &Vec<f64>| if t > first { v[t - 1] } else { 0.0 };
        sumx[t] = prev(&sumx) + if drb > 0.0 { 1.0 } else if drb < 0.0 { -1.0 } else { 0.0 };
        sumxs[t] = prev(&sumxs) + if drs > 0.0 { 1.0 } else if drs < 0.0 { -1.0 } else { 0.0 };
        if t < warm || t < from { continue; }
        let rsb = sav[t] - sav[t - uplag];
        let rss = sav[t] - sav[t - dnlag];
        let bconsec = sumx[t] - sumx[t - bcons];
        let sconsec = sumxs[t] - sumxs[t - scons];
        let mut bcond = 0;
        let mut scond = 0;
        if rsb >= brs && bconsec == bcons as f64 { bcond = 1; }
        if rsb >= brsonly { bcond = 2; }
        if rss <= -srs && sconsec == -(scons as f64) { scond = 1; }
        if rss <= -srsonly { scond = 2; }
        let mut new = 0.0;
        if pos <= 0.0 && scond == 0 && bcond > 0 { new = 1.0; }
        else if pos >= 0.0 && bcond == 0 && scond > 0 { new = -1.0; }
        if new != 0.0 && new != pos {
            if let Some((d, e)) = cur.take() { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: t, exit_px: c[t], reason: "Reversal".into(), entry_kind: "close", signal_i: t, open: false, exits: vec![] }); }
            pos = new; cur = Some((new, t));
        }
        if t >= to { break; }
    }
    if let Some((d, e)) = cur {
        let tt = to.min(n - 1);
        out.push(Trade { dir: d, legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: tt, exit_px: c[tt], reason: "open".into(), entry_kind: "close", signal_i: tt, open: true, exits: vec![] });
    }
    Some(out.into_iter().filter(|z| z.legs[0].i >= from && z.legs[0].i <= to).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn atlas35_reverses_and_orders() {
        let r = super::super::sctraub::tests::bars(3000);
        let mut x = Ctx::new(&r, &r, &[]);
        let u: Vec<f64> = (0..r.len()).map(|i| 100. + 20. * ((i as f64) / 150.).sin() + 0.01 * i as f64).collect();
        x.extra.insert(UTIL.to_string(), u);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty());
        for w in t.windows(2) { assert!(w[1].legs[0].i == w[0].exit_i && w[1].dir == -w[0].dir); }
    }
}
