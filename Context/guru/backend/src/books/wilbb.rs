//! Glenn Wilson, "Bollinger Band Trading: How to Build a Profitable Trading System Using Bollinger Bands" (Zantrio 2014),
//! chapter 9 "Bollinger Bands and RSI" (printed pp.16-17 of the epub text, signal table image 00006; research share Technical
//! Analysis Collection/Bollinger Band Trading (2014)); catalogue book D080829, audit report authors/catalog-1214/audit-reads/reports/D080829.md.
//! Book id `wilbb`. Lane K2 (catalogue 1214, 16 Dec 2026). Independent check authors/catalog-1214/K2w/wilbb_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;
use super::msws::rsi;

pub const REVIEWED: &[&str] = &["wilbb_bb_rsi"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings; 4 card-specific unstated choices, numbered one per item] (1) A band touch = the bar's low at or below the lower band (high at or above the upper band), not a close beyond it; the band's standard deviation is the population one (divide by 20), as most charting packages draw it. (2) The text says prices hit the upper end of the band with the RSI above 70, the table says the upper half: the text reading (upper-band touch) is used. (3) 'Nearing 30' is read as under 30. 'Showing signs of a weakness' / RSI coming down from the overbought zone is a soft qualifier and is not applied; the table rows that touch a band with the RSI on the wrong side are no trade, which the two-part condition already gives. (4) Signal on the bar, fill at the next bar's open. Bollinger Bands = 20-bar simple average of the close +/- 2 population standard deviations (chart labels 'Bollinger Bands 20 2'), RSI = 14-bar Wilder RSI (chart label 'RSI 14'). The book's long signal (band touch with RSI under 30) buys; the opposite signal (upper band with RSI over 70) books profits: the default (short = 0) is long only, flat after that signal; short = 1 is the labelled stop-and-reverse option for the text's 'or go short'. No price stop is printed. Candlestick confirmation is optional in the book and not applied.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "wilbb_bb_rsi", name: "Wilson Bollinger Bands (20, 2) with RSI(14): lower band and RSI under 30 = buy, upper band and RSI over 70 = sell or go short, next open", group: "Bollinger Band Trading (ch.9 BB with RSI)",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "wilbb", rules: &[
            "F|\"Bollinger Bands 20 2\" and \"RSI 14\" (chart labels, p.17)",
            "E|\"If the stock prices touch the lower band of the Bollinger Bands and the RSI is below 30 ... Consider buying the stock.\" (table, p.17); \"when the prices are near the lower end of the Bollinger band and the RSI is nearing 30 ... go long in the stock and book out profits from a short position\" (p.16)",
            "X|\"when the prices hit the upper end of the Bollinger band and the RSI is above 70 ... book profits or go short in the security\" (p.16); \"touches the upper Bollinger Band and the RSI is less than 70 - No trade\" (table)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "wilbb_bb_rsi").then_some(("wilbb_bb_rsi", "Wilson Bollinger Bands with RSI", "BB 20/2, RSI 14, 30/70"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("len", "Bollinger length (20)", 20., 5., 60., 1.), p("k", "Band width in standard deviations (2)", 2., 1., 4., 0.1),
        p("rlen", "RSI length (14)", 14., 2., 50., 1.), p("lo", "Buy when RSI is under (30)", 30., 10., 50., 1.), p("hi", "Sell when RSI is over (70)", 70., 50., 90., 1.),
        p("short", "0 = book profits and stay flat on the upper-band signal (book), 1 = go short as well (text option)", 0., 0., 1., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (n, k, rl, lo, hi, short) = (g("len").round().max(2.) as usize, g("k"), g("rlen").round().max(2.) as usize, g("lo"), g("hi"), g("short") >= 0.5);
    let r = rsi(&x.c, rl);
    let mut tgt = vec![0i8; x.c.len()];
    for t in 1..x.c.len() {
        tgt[t] = tgt[t - 1];
        if t + 1 < n || r[t].is_nan() { continue; }
        let w = &x.c[t + 1 - n..=t];
        let mean = w.iter().sum::<f64>() / n as f64;
        let sd = (w.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / n as f64).sqrt();
        if x.l[t] <= mean - k * sd && r[t] < lo { tgt[t] = 1; }
        else if x.h[t] >= mean + k * sd && r[t] > hi { tgt[t] = if short { -1 } else { 0 }; }
    }
    Some(target_trades(x, &tgt, from, to, true, "opposite signal"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn buys_at_the_lower_band_with_low_rsi_and_sells_at_the_upper() {
        let r: Vec<Row> = (0..800).map(|i| { let f = i as f64; let c = 100. + 9. * (f / 7.).sin() + 4. * (f / 2.1).cos() + 0.02 * f;
            Row { ticker: "T".into(), date: format!("{:05}", i), open: c + 0.3, high: c + 1.5, low: c - 1.5, close: c, volume: None } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("wilbb_bb_rsi", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 3 && t.iter().all(|z| z.dir > 0.));
        let mut lp = Params::new(); lp.insert("short".into(), 1.);
        let l = run("wilbb_bb_rsi", &x, 0, r.len() - 1, &lp).unwrap();
        assert!(l.iter().any(|z| z.dir < 0.));
        assert!(run("wilbb_x", &x, 0, 5, &Params::new()).is_none());
    }
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "wilbb" && reviewed(def.id),
    label: "Wilson's Bollinger Band and RSI system is taught on stocks and an index (examples GS, AMZN, BBRY, NIFTY, TWTR); it runs on stocks, indices and ETFs, US and India.",
    basis: "Glenn Wilson, Bollinger Band Trading (Zantrio 2014), ch.9 pp.16-17 and signal table; independent check authors/catalog-1214/K2w/wilbb_ref.py",
};
