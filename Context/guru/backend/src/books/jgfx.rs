//! Lane K4 (19 Dec 2026, D055498; lead assignment): John Jagerson, "Profiting with Forex" (McGraw-Hill 2006), ch.15 Trading Technique 3 "Following Oil" (pp.224-229) and Trading Technique 4 "Following Gold" (pp.228-232).
//! Book id `jgfx`. Two HELD cards (more than four counted choices each, R4 #339/#484): no figures are published. Technique 3: sell the USD/CAD when the 14-period CCI crosses above 100 and back below it while oil rises and the USD/CAD falls,
//! limit 300 pips and stop 75 pips; Technique 4: buy the AUD/USD when the 7-period RSI crosses back above 30 while gold is in an uptrend, limit 200 pips, stop 50 pips (short mirror at 70). Run on the Norgate Canadian dollar (&6C, the inverse of the USD/CAD)
//! and Australian dollar (&6A) futures with the crude oil (&CL) and gold (&GC) contracts read as the second market (futures.rs LEG2). Independent reference authors/catalog-1214/k4/jgfx_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;

pub const BOOK: &str = "jgfx";
pub const OIL: &str = "jgfx_follow_oil";
pub const GOLD: &str = "jgfx_follow_gold";
pub const BASIS_OIL: &str = "John Jagerson, Profiting with Forex (2006) ch.15 Technique 3 pp.224-229 (the worked trades are USD/CAD of July and October 2005): run on the Norgate Canadian dollar future (the USD/CAD inverted) with the Norgate crude oil future in place of the CBOE oil index, daily bars, HELD";
pub const BASIS_GOLD: &str = "John Jagerson, Profiting with Forex (2006) ch.15 Technique 4 pp.228-232 (the worked trades are AUD/USD of July 2005): run on the Norgate Australian dollar future with the Norgate gold future, daily bars, HELD";

const READINGS_OIL: &str = "Counted unstated choices (at least 6, more than 4, so the card is held, R4 #339/#484): (1) the oil rising test and the USD/CAD falling test (step 1, p.224, no rule printed) are a close above its 50-day simple average for oil and a close below its 50-day simple average for the USD/CAD; (2) the CCI is the Lambert form (typical price less its 14-day simple average over 0.015 times the mean deviation); (3) the signal is a close at or below 100 right after a close above 100 (the book says 'cross above 100 and then cross back below 100'; any number of bars above is accepted only when it is the bar before); (4) the fill is the open after the signal bar (the book enters 'at the beginning of the trading day' after the signal candle, p.225, with a 5 p.m. Eastern daily bar); (5) the 300 pip limit and the 75 pip stop are tested on the bar high and low from the entry bar on, the stop first when one bar touches both, a gap through a level fills at the open; (6) the mirror side (buy the USD/CAD on a CCI cross back above -100 with oil falling, p.229 'look to trade the opposite direction') is coded as the exact mirror. Not counted: the USD/CAD is the inverse of the Canadian dollar future and pips are taken on that inverse (1/price of the future); the CBOE oil index is replaced by the crude oil future (declared, R4 #340); one position at a time; price only.";
const READINGS_GOLD: &str = "Counted unstated choices (at least 6, more than 4, so the card is held, R4 #339/#484): (1) the gold trend (step 1, p.229, 'a moving average', no length) is a close above (long) or below (short) its 50-day simple average; (2) the RSI is Wilder's, 7 periods, seeded with the simple average of the first 7 changes; (3) the signal is an RSI at or below 30 on the bar before and above 30 on the signal bar (short: at or above 70 before and below 70 on the signal bar); (4) the fill is the open after the signal bar; (5) the 200 pip limit and the 50 pip stop are tested on the bar high and low from the entry bar on, the stop first when one bar touches both, a gap through a level fills at the open; (6) the short side is the exact mirror at 70 with gold falling (stated, p.229, 'if gold prices are declining'). Not counted: one position at a time; price only; the AUD/USD is the Australian dollar future (US dollars per Australian dollar) with the Norgate gold future as the second market.";

pub fn catalogue() -> Vec<StrategyDef> {
    let held = |t: &'static str| Status::NotTestable(t);
    vec![
        StrategyDef { id: OIL, name: "Jagerson Following Oil: sell the USD/CAD when the CCI crosses back below 100 with oil rising", group: "Jagerson · Profiting with Forex",
            session: 0, dir: "Long/Short", status: held("Withheld (R4 #339 / #484): at least six counted unstated choices (the oil and USD/CAD trend tests, the CCI form, the signal bar, the fill, the limit and stop order inside a bar, the mirror side); the worked trades are spot USD/CAD of 2005 and are not reproduced, so no figures are published"), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
                "F|oil prices rising while the USD/CAD is falling (step 1, p.224)",
                "E|the 14-period CCI crosses above 100 and then back below 100: sell the USD/CAD (step 2, p.225)",
                "X|limit order 300 pips, stop-loss order 75 pips (step 3, p.225)"],
            notes: READINGS_OIL, claim: None },
        StrategyDef { id: GOLD, name: "Jagerson Following Gold: buy the AUD/USD when the 7-period RSI crosses back above 30 with gold rising", group: "Jagerson · Profiting with Forex",
            session: 0, dir: "Long/Short", status: held("Withheld (R4 #339 / #484): at least six counted unstated choices (the gold trend test, the RSI form, the signal bar, the fill, the limit and stop order inside a bar, the short mirror); the worked trades are spot AUD/USD of 2005 and are not reproduced, so no figures are published"), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
                "F|a moving average shows gold in an uptrend (long) or a downtrend (short) (step 1, p.229)",
                "E|the 7-period RSI of the AUD/USD moves back above 30 (long) or back below 70 (short) (step 2, p.229)",
                "X|limit order 200 pips, stop-loss order 50 pips (step 3, p.229)"],
            notes: READINGS_GOLD, claim: None },
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id { OIL => Some((OIL, "Jagerson following oil", "Jagerson")), GOLD => Some((GOLD, "Jagerson following gold", "Jagerson")), _ => None }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    match id {
        OIL | GOLD => Some(vec![ParamDef { key: "ma", label: "Trend average length in days (the book names none)", def: 50., min: 10., max: 200., step: 10. }]),
        _ => None,
    }
}

fn sma(v: &[f64], i: usize, n: usize) -> f64 { if i + 1 < n || v[i + 1 - n..=i].iter().any(|q| !q.is_finite()) { f64::NAN } else { v[i + 1 - n..=i].iter().sum::<f64>() / n as f64 } }
fn cci(h: &[f64], l: &[f64], c: &[f64], n: usize) -> Vec<f64> {
    let tp: Vec<f64> = (0..c.len()).map(|i| (h[i] + l[i] + c[i]) / 3.0).collect();
    (0..c.len()).map(|i| { let m = sma(&tp, i, n); if !m.is_finite() { return f64::NAN } let md = tp[i + 1 - n..=i].iter().map(|q| (q - m).abs()).sum::<f64>() / n as f64; if md > 0.0 { (tp[i] - m) / (0.015 * md) } else { 0.0 } }).collect()
}
fn rsi(c: &[f64], n: usize) -> Vec<f64> {
    let mut o = vec![f64::NAN; c.len()]; if c.len() <= n { return o }
    let (mut g, mut s) = (0.0, 0.0);
    for i in 1..=n { let d = c[i] - c[i - 1]; if d > 0.0 { g += d } else { s -= d } }
    let (mut ag, mut al) = (g / n as f64, s / n as f64);
    o[n] = if al == 0.0 { 100.0 } else { 100.0 - 100.0 / (1.0 + ag / al) };
    for i in n + 1..c.len() { let d = c[i] - c[i - 1]; ag = (ag * (n as f64 - 1.0) + d.max(0.0)) / n as f64; al = (al * (n as f64 - 1.0) + (-d).max(0.0)) / n as f64; o[i] = if al == 0.0 { 100.0 } else { 100.0 - 100.0 / (1.0 + ag / al) }; }
    o
}
/// Trade `dir` (+1 long) in pair space from the open of bar `e`: the first bar from `e` on whose high reaches the target or whose low reaches the stop; stop first; a gap through a level fills at the open.
fn sim(po: &[f64], ph: &[f64], pl: &[f64], e: usize, dir: f64, stop: f64, limit: f64, to: usize) -> (usize, f64, bool) {
    let entry = po[e]; let (s, t) = (entry - dir * stop, entry + dir * limit);
    for i in e..=to {
        let (lo, hi) = (pl[i], ph[i]);
        let (hit_s, hit_t) = if dir > 0.0 { (lo <= s, hi >= t) } else { (hi >= s, lo <= t) };
        if hit_s { let px = if i > e && ((dir > 0.0 && po[i] < s) || (dir < 0.0 && po[i] > s)) { po[i] } else { s }; return (i, px, false); }
        if hit_t { let px = if i > e && ((dir > 0.0 && po[i] > t) || (dir < 0.0 && po[i] < t)) { po[i] } else { t }; return (i, px, false); }
    }
    (to, f64::NAN, true)
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if (id != OIL && id != GOLD) || to >= x.c.len() || from > to { return None; }
    let ma = super::jb624::getp(id, p, "ma").round().max(2.) as usize;
    let Some(sec) = x.series(if id == OIL { "&CL.Close" } else { "&GC.Close" }) else { return Some(vec![]) };
    let n = x.c.len();
    // pair space: the USD/CAD is the inverse of the Canadian dollar future, the AUD/USD is the Australian dollar future itself
    let inv = id == OIL;
    let (po, ph, pl, pc): (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>) = if inv {
        (x.o.iter().map(|v| 1.0 / v).collect(), x.l.iter().map(|v| 1.0 / v).collect(), x.h.iter().map(|v| 1.0 / v).collect(), x.c.iter().map(|v| 1.0 / v).collect())
    } else { (x.o.to_vec(), x.h.to_vec(), x.l.to_vec(), x.c.to_vec()) };
    let ind = if inv { cci(&ph, &pl, &pc, 14) } else { rsi(&pc, 7) };
    let (stop, limit) = if inv { (0.0075, 0.0300) } else { (0.0050, 0.0200) };
    let mut out = vec![];
    let mut k = from.max(1);
    while k + 1 <= to {
        let (a, b) = (ind[k - 1], ind[k]);
        let (sm, gm) = (sma(sec, k, ma), sma(&pc, k, ma));
        let up = sec[k] > sm; let dn = sec[k] < sm;
        let dir_pair = if !(a.is_finite() && b.is_finite() && sm.is_finite() && gm.is_finite()) { 0.0 } else if inv {
            if up && pc[k] < gm && a > 100.0 && b <= 100.0 { -1.0 } else if dn && pc[k] > gm && a < -100.0 && b >= -100.0 { 1.0 } else { 0.0 }
        } else if up && a <= 30.0 && b > 30.0 { 1.0 } else if dn && a >= 70.0 && b < 70.0 { -1.0 } else { 0.0 };
        if dir_pair == 0.0 { k += 1; continue; }
        let e = k + 1;
        let (xi, level, open) = sim(&po, &ph, &pl, e, dir_pair, stop, limit, to);
        let (d, ex, xp) = if inv { (-dir_pair, 1.0 / po[e], if open { x.c[xi] } else { 1.0 / level }) } else { (dir_pair, po[e], if open { x.c[xi] } else { level }) };
        out.push(day_trade(d, e, if inv { x.o[e] } else { ex }, xi, xp, if open { "open at the end of the data" } else { "limit or stop order filled" }, "open", open));
        k = xi.max(k + 1);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn gold_rsi_cross_back_above_30_with_gold_up_buys_and_the_limit_closes() {
        // 60 bars: gold rises steadily; the AUD falls to an RSI under 30 then bounces and then climbs 200 pips
        let n = 80;
        let gold: Vec<f64> = (0..n).map(|i| 1000. + i as f64).collect();
        let mut px: Vec<f64> = (0..n).map(|i| if i < 30 { 0.80 - 0.002 * i as f64 } else { 0.74 + 0.003 * (i - 30) as f64 }).collect();
        px[30] = 0.738;
        let r: Vec<Row> = px.iter().enumerate().map(|(i, &p)| Row { ticker: "T".into(), date: format!("2020-{:02}-{:02}", i / 28 + 1, i % 28 + 1), open: p, high: p + 0.001, low: p - 0.001, close: p, volume: None }).collect();
        let mut x = Ctx::new(&r, &r, &[]); x.extra.insert("&GC.Close".into(), gold);
        let mut p = Params::new(); p.insert("ma".into(), 10.0);
        let t = run(GOLD, &x, 0, n - 1, &p).unwrap();
        assert!(!t.is_empty() && t[0].dir > 0.0, "{t:?}");
        assert!(!t[0].open && t[0].exit_px > t[0].legs[0].px, "{t:?}");
        let y = Ctx::new(&r, &r, &[]); assert!(run(GOLD, &y, 0, n - 1, &Params::new()).unwrap().is_empty());
    }
    /// K4_FUT=<traded _CCB csv> K4_SEC=<second market _CCB csv> K4_WHICH=oil|gold K4_DUMP=<out>: trades, for authors/catalog-1214/k4/jgfx_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(f), Ok(sc), Ok(w), Ok(out)) = (std::env::var("K4_FUT"), std::env::var("K4_SEC"), std::env::var("K4_WHICH"), std::env::var("K4_DUMP")) else { return };
        let rd = |p: &str| -> Vec<(String, f64, f64, f64, f64)> { let mut v: Vec<_> = std::fs::read_to_string(p).unwrap().lines().skip(1).map(|l| { let c: Vec<String> = l.split(',').map(|v| v.trim_matches('"').to_string()).collect(); (c[0].clone(), c[3].parse().unwrap(), c[4].parse().unwrap(), c[5].parse().unwrap(), c[6].parse().unwrap()) }).collect(); v.sort_by(|a, b| a.0.cmp(&b.0)); v };
        let (a, b) = (rd(&f), rd(&sc));
        let r: Vec<Row> = a.iter().map(|q| Row { ticker: "F".into(), date: q.0.clone(), open: q.1, high: q.2, low: q.3, close: q.4, volume: None }).collect();
        let m: std::collections::BTreeMap<&str, f64> = b.iter().map(|q| (q.0.as_str(), q.4)).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert(if w == "oil" { "&CL.Close" } else { "&GC.Close" }.into(), r.iter().map(|q| m.get(q.date.as_str()).copied().unwrap_or(f64::NAN)).collect());
        let id = if w == "oil" { OIL } else { GOLD };
        let s: String = run(id, &x, 0, r.len() - 1, &Params::new()).unwrap().iter().map(|t| format!("{id}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", t.dir, r[t.legs[0].i].date, r[t.exit_i].date, t.legs[0].px, t.exit_px, t.open)).collect();
        std::fs::write(out, s).unwrap();
    }
}
