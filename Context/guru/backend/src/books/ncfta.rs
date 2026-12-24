//! Cesar Ciana (ed.), "New Frontiers in Technical Analysis" (Bloomberg Press 2011; research share copy D080845), Ch.4 by Cynthia Kase (the rule and example are hers), pdf p.223: "a 14-period RSI ... with its 9-period moving average. In this simple example, when the RSI line crossed below its average a short trade would be taken, and when the RSI line crossed above its average the position would be reversed to long." (30-minute GOOG chart; short 1 Mar 8:30 at $608.0, reversed long 2 Mar 0800 at $601.5, theoretical gain $6.50.)
//! Book id `ncfta`. Lane K5 (19 Dec 2026), lead assignment D080845 (R4 #476, #381). NIFTY 50 / NIFTYBANK futures minutes (unadjusted FUT1 across rolls) and SPY minutes as 30-minute bars, a labelled adaptation of a single-stock illustration. Independent reference authors/conv-1214/k5/ncfta/ncfta_ref.py.
use super::k4x::fut_bars;
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "ncfta";
pub const ID: &str = "ncfta_rsi_cross";
pub fn reviewed(id: &str) -> bool { id == ID }

const NOTE: &str = "[Declared adaptation, R4 #340 / #381 / #476 (a Google 30-minute chart illustration run on the NIFTY 50 and NIFTYBANK futures 1-minute series, unadjusted FUT1 across contract rolls, and on SPY 1-minute bars, as 30-minute bars); unverified] RSI of the close with period param n (14, Wilder smoothing: the first average is the mean of the first 14 changes) and its param m (9) bar simple moving average, one continuous series across sessions. When the RSI crosses below its average (the bar before it was at or above, this bar below) the position becomes short, when it crosses above (the bar before at or below, this bar above) it becomes long: stop and reverse, always in the market after the first cross, no other stop. 4 unstated choices (R4 #339): (1) the 14-period RSI is Wilder's (the book names no smoothing), (2) the 9-period average is simple, (3) the signal is read at the close of the cross bar and filled at the next bar's open (R4 #373), (4) the position starts at the first cross after a 40-bar warm-up and is held across sessions, gaps filling at the open. Contract rolls: the NIFTY futures series is the unadjusted FUT1, so a position carried across a monthly roll books the roll gap as profit or loss (2.1 to 2.4 percent of the trades cross a roll; the gate row measures the effect). The book shows one worked reversal (short at 608.0, long at 601.5, a theoretical gain of 6.50) on a stock the card does not run; no result is compared.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Kase RSI(14) against its 9-bar average: short when it crosses below, reverse long when it crosses above (30-minute bars, NIFTY futures and SPY)", group: "New Frontiers in Technical Analysis · Kase", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"a 14-period RSI ... with its 9-period moving average\" on a 30-minute chart (p.223)",
            "E|\"when the RSI line crossed below its average a short trade would be taken\" (p.223)",
            "X|\"when the RSI line crossed above its average the position would be reversed to long\" (p.223): stop and reverse"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some((ID, "Kase RSI cross", "RSI 14 / average 9")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("n", "RSI period (printed 14)", 14., 2., 50., 1.), p("m", "Average period (printed 9)", 9., 2., 50., 1.)])
}
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || to >= x.c.len() || from > to { return None; }
    let g = |k: &str| p.get(k).copied().filter(|v| v.is_finite() && *v >= 2.).unwrap_or_else(|| params(id).unwrap().iter().find(|d| d.key == k).unwrap().def) as usize;
    let (n, m) = (g("n"), g("m"));
    let Some(fb) = fut_bars(x, from, to, 30) else { return Some(vec![]) };
    let nb = fb.c.len();
    if nb < 40 + n + m { return Some(vec![]); }
    let c = &fb.c;
    // Wilder RSI, first value at bar n
    let mut rsi = vec![f64::NAN; nb];
    let (mut ag, mut al) = (0., 0.);
    for i in 1..nb {
        let ch = c[i] - c[i - 1];
        let (u, d) = (ch.max(0.), (-ch).max(0.));
        if i <= n { ag += u / n as f64; al += d / n as f64; if i < n { continue; } } else { ag = (ag * (n as f64 - 1.) + u) / n as f64; al = (al * (n as f64 - 1.) + d) / n as f64; }
        rsi[i] = if al == 0. { 100. } else { 100. - 100. / (1. + ag / al) };
    }
    let mut avg = vec![f64::NAN; nb];
    for i in (n + m - 1)..nb { avg[i] = rsi[i + 1 - m..=i].iter().sum::<f64>() / m as f64; }
    let mut out: Vec<Trade> = vec![];
    let mut cur: Option<(f64, usize, f64)> = None;
    for i in 40.max(n + m)..nb - 1 {
        let (a0, a1, r0, r1) = (avg[i - 1], avg[i], rsi[i - 1], rsi[i]);
        let d = if r0 >= a0 && r1 < a1 { -1.0 } else if r0 <= a0 && r1 > a1 { 1.0 } else { continue };
        if cur.is_some_and(|(cd, ..)| cd == d) { continue; }
        let j = i + 1;
        let fill = fb.o[j];
        if let Some((cd, ei, ef)) = cur.take() { out.push(fb.emit(crate::intraday::day_trade(cd, fb.day[ei], ef, fb.day[j], fill, "reverse", "open", false), ei, false, j, false)); }
        cur = Some((d, j, fill));
    }
    if let Some((cd, ei, ef)) = cur { out.push(fb.emit(crate::intraday::day_trade(cd, fb.day[ei], ef, fb.day[nb - 1], c[nb - 1], "open", "open", true), ei, false, nb - 1, true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn params_defaults() {
        assert_eq!(params(ID).unwrap().iter().map(|p| p.def).collect::<Vec<_>>(), vec![14., 9.]);
        assert!(params("x").is_none());
    }
}
