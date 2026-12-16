//! 'Black Dog Trading System: A Simple Introduction' (Dave Atkinson, Black Dog Team, 2008-09; research share copy; the catalogue lists John F Williams), the Standard Entry Signal (SES) trade,
//! pp.19-31 (rules and entry), pp.43-45 (exits). Book id `bdses`. Lane K4 (catalogue-1214, D050438; lead audit 16 Dec 2026 found the rule). Independent reference authors/catalog-1214/k4/bdses_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "bdses";
const ID: &str = "bdses_ses";

const NOTE: &str = "[4 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340/#471)] The book prints (p.30-31, 45): trade in the direction of the last Black Dog (EMA20 / EMA100 of closes crossover); the MACD (EMA10 - EMA20 of closes) above its zero line; price above the 50 EMA of the highs; the latest SES (EMA3 / EMA50 of closes crossover) pointing the same way; then 'enter 2 or 3 pips above the HIGH of the bar that closes above the 50 emaH' (short: below the LOW of the bar that closes below the 50 emaL) with a buy stop; 'On your entry into the trade, the MACD will be above its ma. If not, then you should wait'; exit 'when the MACD crosses back over its ma' (EMA7 of the MACD), the close of that bar; the Disaster Stop is usually 50 pips. The book trades 15-minute spot forex and says the method works on all timeframes, daily charts best for people who work (p.7). Unstated: (1) the buy stop (sell stop) is live on the bar after the signal bar only, a gap beyond it fills at the open; (2) the signal bar is the first close beyond the 50-EMA channel (after a close inside it) on which the Black Dog direction, the MACD zero side, the MACD against its EMA7 and the SES direction all agree, entry 2 pips beyond the signal bar's extreme; (3) one pip is 0.0001 of the future's quote, so the 2-pip entry cushion and the 50-pip Disaster Stop (a stop order from the entry fill, a same-bar hit counts as stopped) are 0.0002 and 0.0050; (4) the exit is the close of the bar where the MACD crosses its EMA7 against the trade, with no profit target and one trade at a time. Adaptation: no spot forex is held and the author's 15-minute version needs intraday spot data, so the daily rule runs on the Norgate Euro, British pound, Australian dollar, Canadian dollar and Swiss franc futures (US$ quotes; the franc future is the inverse of USD/CHF); the yen future is left out because its quote is not in pips of 0.0001. Norgate continuous futures, ends 2020-09-11; roll method not stated by the vendor.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Black Dog SES: close beyond the 50-EMA high/low channel with Black Dog, SES and MACD agreeing; MACD / EMA7 cross exit, 50-pip disaster stop", group: "Black Dog · Standard Entry Signal", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"Am I trading in the direction of the last Black Dog? ... Is the MACD above/below its' zero line? Is price above/below the 50 emas? Is the latest SES pointing the same as the last Black Dog?\" (p.30)",
            "E|\"entering 2 or 3 pips above the HIGH of the bar that closes above the 50 emaH for a long entry\"; \"set a pending order with a buy stop\" (p.30-31); short: below the LOW of the bar that closes below the 50 emaL",
            "X|\"Exit the trade when the MACD crosses back over its ma\" (the 7 EMA), the close of that bar; \"Disaster Stop (DS) ... usually 50 pips\" (p.43-45)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("bdses_ses", "Black Dog SES", "EMA channel breakout")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("pip", "One pip in price units (printed forex pip 0.0001)", 0.0001, 0.00001, 0.01, 0.00001), p("cushion", "Entry cushion in pips (printed 2 or 3)", 2., 0., 10., 1.), p("ds", "Disaster stop in pips (printed 50)", 50., 5., 500., 1.)])
}

fn ema(v: &[f64], n: usize) -> Vec<f64> {
    let k = 2. / (n as f64 + 1.);
    let mut out = vec![f64::NAN; v.len()];
    let mut prev = f64::NAN;
    for (i, &x) in v.iter().enumerate() { prev = if prev.is_nan() { x } else { prev + k * (x - prev) }; out[i] = prev; }
    out
}

struct Pos { dir: f64, e: usize, px: f64, stop: f64, sig: usize }
fn finish(p: &Pos, k: usize, px: f64, why: &str, open: bool) -> Trade {
    Trade { dir: p.dir, legs: vec![Leg { i: p.e, px: p.px, w: 1. }], exit_i: k, exit_px: px, reason: why.into(), entry_kind: "stop", signal_i: p.sig, open, exits: vec![] }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    if from >= to || to >= x.r.len() || x.series("RAW.Close").is_none() { return Some(Vec::new()); }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (pip, cushion, ds) = (g("pip", 0.0001), g("cushion", 2.) * g("pip", 0.0001), g("ds", 50.) * g("pip", 0.0001));
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let (e3, e50, e20, e100) = (ema(c, 3), ema(c, 50), ema(c, 20), ema(c, 100));
    let (eh, el) = (ema(h, 50), ema(l, 50));
    let macd: Vec<f64> = ema(c, 10).iter().zip(ema(c, 20)).map(|(a, b)| a - b).collect();
    let sig = ema(&macd, 7);
    let mut out = Vec::new();
    let mut pend: Option<(f64, f64, usize)> = None; // (dir, entry level, signal bar), live for the next bar only
    let mut pos: Option<Pos> = None;
    for t in from.max(120)..=to {
        if ![o[t], h[t], l[t], c[t]].iter().all(|v| v.is_finite()) { pend = None; continue; }
        // working entry order from the previous bar's signal
        if let Some((dir, lvl, s)) = pend.take() {
            if pos.is_none() && s + 1 == t && ((dir > 0. && h[t] >= lvl) || (dir < 0. && l[t] <= lvl)) {
                let fill = if dir > 0. { o[t].max(lvl) } else { o[t].min(lvl) };
                let stop = fill - dir * ds;
                let q = Pos { dir, e: t, px: fill, stop, sig: s };
                if (dir > 0. && l[t] <= stop) || (dir < 0. && h[t] >= stop) { out.push(finish(&q, t, stop, "disaster stop", false)); } else { pos = Some(q); }
            }
        }
        if let Some(q) = pos.as_ref() {
            if t > q.e {
                let hit = if q.dir > 0. { l[t] <= q.stop } else { h[t] >= q.stop };
                if hit { let gap = if q.dir > 0. { o[t] <= q.stop } else { o[t] >= q.stop }; out.push(finish(q, t, if gap { o[t] } else { q.stop }, "disaster stop", false)); pos = None; }
            }
        }
        if let Some(q) = pos.as_ref() {
            let cross = if q.dir > 0. { macd[t] < sig[t] && macd[t - 1] >= sig[t - 1] } else { macd[t] > sig[t] && macd[t - 1] <= sig[t - 1] };
            if cross { out.push(finish(q, t, c[t], "MACD crossed its EMA7", false)); pos = None; }
        }
        if pos.is_none() {
            if e20[t] > e100[t] && macd[t] > 0. && macd[t] > sig[t] && e3[t] > e50[t] && c[t] > eh[t] && c[t - 1] <= eh[t - 1] { pend = Some((1., h[t] + cushion, t)); }
            else if e20[t] < e100[t] && macd[t] < 0. && macd[t] < sig[t] && e3[t] < e50[t] && c[t] < el[t] && c[t - 1] >= el[t - 1] { pend = Some((-1., l[t] - cushion, t)); }
        }
    }
    let _ = pip;
    if let Some(q) = pos { out.push(finish(&q, to, c[to], "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    #[test]
    fn ema_is_seeded_with_the_first_value_and_follows_the_recursion() {
        let e = ema(&[10., 12., 14.], 3);
        assert_eq!(e[0], 10.);
        assert!((e[1] - 11.).abs() < 1e-12 && (e[2] - 12.5).abs() < 1e-12);
    }
    #[test]
    fn empty_without_the_unadjusted_futures_series() {
        let r: Vec<crate::Row> = (0..200).map(|i| crate::Row { ticker: "T".into(), date: format!("2020-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: 1., high: 1., low: 1., close: 1., volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap().is_empty());
    }
    /// Dumps the card's trades on a real Norgate file (BDSES_DUMP=<out.tsv>, BDSES_DIR=<norgate dir>, BDSES_SYM=&ZB) for authors/catalog-1214/k4/bdses_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(out), Ok(dir), Ok(sym)) = (std::env::var("BDSES_DUMP"), std::env::var("BDSES_DIR"), std::env::var("BDSES_SYM")) else { return };
        let rd = |f: String| -> std::collections::BTreeMap<String, [f64; 4]> {
            std::fs::read_to_string(format!("{dir}/{f}")).unwrap().lines().skip(1).filter_map(|l| {
                let c: Vec<&str> = l.split(',').map(|s| s.trim_matches('"')).collect();
                Some((c[0].to_string(), [c[3].parse().ok()?, c[4].parse().ok()?, c[5].parse().ok()?, c[6].parse().ok()?]))
            }).collect()
        };
        let (raw, adj) = (rd(format!("{sym}.csv")), rd(format!("{sym}_CCB.csv")));
        let dates: Vec<String> = adj.keys().filter(|d| raw.contains_key(*d)).cloned().collect();
        let r: Vec<crate::Row> = dates.iter().map(|d| { let a = adj[d]; crate::Row { ticker: "x".into(), date: d.clone(), open: a[0], high: a[1], low: a[2], close: a[3], volume: Some(0.) } }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert("RAW.Close".into(), dates.iter().map(|d| raw[d][3]).collect());
        let t = run(ID, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap();
        let mut s = String::new();
        for tr in &t { s += &format!("{}\t{}\t{}\t{}\t{:.6}\t{:.6}\n", tr.dir, dates[tr.legs[0].i], dates[tr.exit_i], tr.reason, tr.legs[0].px, tr.exit_px); }
        std::fs::write(out, s).unwrap();
    }
}
