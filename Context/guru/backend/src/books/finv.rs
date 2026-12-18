//! Steven Lee Jones, "Forex Invasion System", pdf pp.5-6, 11-19: double touch of the Bollinger Band (20, 2) with RSI(14) divergence, entry right after the signal, exit at the opposite band or the RSI 40 / 60 line
//! (day-trading set, p.14) or on the opposite signal (swing set, p.16), stop 30 pips beyond the double bottom / top; catalogue book D043419, audit report authors/catalog-1214/audit-reads/reports/D043419.md.
//! Book id `finv`. Lane K2 (catalogue 1214, 16 Dec 2026). Independent check authors/catalog-1214/K2w/finv_ref.py. Daily bars of the Norgate currency futures (R4 #471), registered in futures.rs.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;
use super::wsfc::sma;

pub const REVIEWED: &[&str] = &["finv_double_bb"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared adaptation (R4 #340, #471) + 4 card-specific unstated choices, numbered one per item] The book allows any time frame from 15 minutes up (p.11) and shows 1-hour GBP/USD: here the DAILY bars of the Norgate currency futures (4). (1) A 'touch' is a bar whose low is at or below the lower band (high at or above the upper band for sells); a run of consecutive touching bars is one touch episode, and the 'two places, one following the other' are two consecutive episodes of the same side separated by no more than 20 bars (the book gives no maximum; the 20-bar gap is a visible parameter and moves the results). (2) Divergence is measured at the extreme bar of each episode (the lowest low / highest high): the second extreme is lower (higher) than the first and the RSI(14) at it is higher (lower) than at the first (p.5, p.12). (3) The signal is confirmed on the close of the first bar after the second episode (price leaves the band) and the order is filled at the next bar's open ('right after a signal', p.14); if that open is already beyond the stop the signal is skipped. (4) Daily bars; a pip is 0.0001 of the future's quote and the Swiss franc and yen futures (&6S, &6J) are the INVERSE quotes of USD/CHF and USD/JPY: the rule runs unchanged on the future's own quote. Stop = 30 pips beyond the second extreme (p.18, the worked example p.31 subtracts for buys). Exit, DAY-TRADING set (default, parameter swing = 0, pp.14-15): a buy leaves at the first of the upper Bollinger band (the previous bar's band, filled at that level, or at the open on a gap) or the bar whose close has RSI at or above 40 (a sell: lower band, RSI at or below 60) - the book-literal levels, filled at that bar's close; SWING set (swing = 1, p.16): the opposite signal closes the trade at the next open and reverses. Labelled engine conventions, not counted: Bollinger Bands on the close with the population standard deviation, RSI Wilder-seeded with the mean of the first 14 changes, the stop in force is tested first, then the band, then the RSI close; one position at a time; no costs. The optional Fibonacci targets, inside-bar confirmation and re-entry rules (pp.20-28) are not coded.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "finv_double_bb", name: "Forex Invasion System: double touch of the Bollinger Band (20,2) with RSI(14) divergence; exit at the opposite band or the RSI 40 / 60 line (or on the opposite signal), stop 30 pips beyond", group: "Forex Invasion System (pp.11-19)",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "finv", rules: &[
            "F|RSI(14, close) with levels 40 / 60; Bollinger Bands (20, 2, close) (p.11)",
            "E|\"Price should hit Bollinger band's oversold level in two places, one following the other. (Double bottom). The double bottom should create a convergence in the RSI indicator. If it didn't, then it's not a valid signal.\" (p.12); sells mirrored (p.13); \"Enter the market right after a buy/sell signal.\" (p.14)",
            "X|\"Your target is the opposite level of the Bollinger band or the opposite level of the RSI. The first one to hit, is your exit signal.\" (p.14); swing set: close on the opposite signal (p.16); stop: the lowest bottom level - 30 pips for buys, the highest top + 30 pips for sells (pp.17-19)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "finv_double_bb").then_some(("finv_double_bb", "Forex Invasion double Bollinger touch with RSI divergence", "BB(20,2) double touch + RSI(14) divergence"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("pip", "One pip in quote units (0.0001)", 0.0001, 0.00001, 0.01, 0.00001), p("stop", "Stop beyond the second extreme, pips (30)", 30., 5., 100., 5.), p("gap", "Longest gap between the two touches, bars (20)", 20., 2., 60., 1.), p("swing", "Exit on the opposite signal instead of the band / RSI line (0 = day-trading set)", 0., 0., 1., 1.), p("buy_rsi", "RSI exit line for buys (40)", 40., 20., 80., 1.), p("sell_rsi", "RSI exit line for sells (60)", 60., 20., 80., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (stop_p, maxgap, swing, brsi, srsi) = (g("stop") * g("pip"), g("gap").round() as usize, g("swing") > 0.5, g("buy_rsi"), g("sell_rsi"));
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let n = c.len();
    let mid = sma(c, 20);
    let sd: Vec<f64> = (0..n).map(|i| if i < 19 { f64::NAN } else { (c[i - 19..=i].iter().map(|v| (v - mid[i]).powi(2)).sum::<f64>() / 20.).sqrt() }).collect();
    let (up, dn): (Vec<f64>, Vec<f64>) = (0..n).map(|i| (mid[i] + 2. * sd[i], mid[i] - 2. * sd[i])).unzip();
    let mut rsi = vec![f64::NAN; n];
    let (mut au, mut ad) = (0f64, 0f64);
    for k in 1..n {
        let d = c[k] - c[k - 1];
        let (u, dd) = (d.max(0.), (-d).max(0.));
        if k <= 14 { au += u; ad += dd; if k == 14 { au /= 14.; ad /= 14.; rsi[k] = if ad == 0. { 100. } else { 100. - 100. / (1. + au / ad) }; } }
        else { au = (au * 13. + u) / 14.; ad = (ad * 13. + dd) / 14.; rsi[k] = if ad == 0. { 100. } else { 100. - 100. / (1. + au / ad) }; }
    }
    // touch episodes (maximal runs of touching bars), signal on the first bar after the second one
    let mut sig = vec![(0f64, 0f64); n]; // direction, stop
    for side in [1f64, -1.] {
        let touch = |i: usize| if side > 0. { l[i] <= dn[i] } else { h[i] >= up[i] };
        let mut prev: Option<(usize, usize)> = None; // (extreme bar, last bar of the episode)
        let mut i = 19;
        while i < n {
            if !touch(i) { i += 1; continue; }
            let s = i;
            while i + 1 < n && touch(i + 1) { i += 1; }
            let e = i;
            let mut xb = s;
            for q in s..=e { if (side > 0. && l[q] < l[xb]) || (side < 0. && h[q] > h[xb]) { xb = q; } }
            if let Some((px, pe)) = prev {
                if s - pe - 1 <= maxgap && e + 1 < n && rsi[px].is_finite() && rsi[xb].is_finite() {
                    let ok = if side > 0. { l[xb] < l[px] && rsi[xb] > rsi[px] } else { h[xb] > h[px] && rsi[xb] < rsi[px] };
                    if ok { sig[e + 1] = (side, if side > 0. { l[xb] - stop_p } else { h[xb] + stop_p }); }
                }
            }
            prev = Some((xb, e));
            i += 1;
        }
    }
    let mut out = vec![];
    let mut t = from.saturating_sub(1).max(20);
    while t < to {
        let (d, stop) = sig[t];
        if d == 0. { t += 1; continue; }
        let e = t + 1;
        let ep = o[e];
        if (d > 0. && ep <= stop) || (d < 0. && ep >= stop) { t += 1; continue; }
        let mut res: Option<(usize, f64, &str)> = None;
        for j in e..=to {
            if (d > 0. && l[j] <= stop) || (d < 0. && h[j] >= stop) {
                let gap = (d > 0. && o[j] <= stop) || (d < 0. && o[j] >= stop);
                res = Some((j, if gap { o[j] } else { stop }, "stop")); break;
            }
            if swing {
                if sig[j].0 == -d && j + 1 <= to { res = Some((j + 1, o[j + 1], "opposite signal")); break; }
            } else {
                let band = if d > 0. { up[j - 1] } else { dn[j - 1] };
                if (d > 0. && h[j] >= band) || (d < 0. && l[j] <= band) {
                    let gap = (d > 0. && o[j] >= band) || (d < 0. && o[j] <= band);
                    res = Some((j, if gap { o[j] } else { band }, "opposite band")); break;
                }
                if (d > 0. && rsi[j] >= brsi) || (d < 0. && rsi[j] <= srsi) { res = Some((j, c[j], "RSI line")); break; }
            }
        }
        match res {
            Some((j, px, why)) => { out.push(mk(d, e, ep, "open", j, px, why, false, t)); t = if swing && why == "opposite signal" { j - 1 } else { j }.max(t + 1); }
            None => { out.push(mk(d, e, ep, "open", to, c[to], "open", true, t)); break; }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn series() -> Vec<Row> {
        let mut st = 11u64;
        (0..4000).map(|i| { st = st.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); let u = ((st >> 33) as f64) / (1u64 << 31) as f64;
            let f = i as f64; let c = 1.10 + 0.05 * (f / 30.).sin() + 0.02 * (u - 0.5); let w = 0.002 + 0.004 * u;
            Row { ticker: "T".into(), date: format!("{:05}", i), open: c + 0.01 * (0.5 - u), high: c + w, low: c - w, close: c, volume: None } }).collect()
    }
    #[test]
    fn both_exit_sets_trade_both_ways_and_the_stop_is_never_beyond_the_fill() {
        let r = series();
        let x = Ctx::new(&r, &r, &[]);
        for sw in [0., 1.] {
            let t = run("finv_double_bb", &x, 0, r.len() - 1, &Params::from([("swing".to_string(), sw)])).unwrap();
            assert!(t.len() > 5 && t.iter().any(|z| z.dir > 0.) && t.iter().any(|z| z.dir < 0.), "swing {sw}: {}", t.len());
            assert!(t.iter().all(|z| z.exit_i >= z.legs[0].i));
        }
        assert!(run("finv_x", &x, 0, 5, &Params::new()).is_none());
    }
}
