//! Lane K4 (17 Dec 2026, D054845; lead audit result 04:26): Ralph J. Fessenden with John D. McDivitt, The Intelligent Speculator (Irwin 1996), Interval Trading with the sell-buy
//! (ch.5 pp.69-80, 93; ch.7 pp.97-112 and the summary of rules pp.112-117 / pdf 123-133). Book id `fessi`. Long-only grid on the Norgate continuous commodity contracts of the book's own examples
//! (Wheat, Crude Oil, Gold, Orange Juice, Lean Hogs), daily bars, back-adjusted (R4 #293). Independent reference authors/catalog-1214/k4/fessi_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;
use crate::intraday_ep6::{bar_segs, ts_high_first, Seg};

pub const BOOK: &str = "fessi";
const ID: &str = "fessi_interval_trading";
pub const MARKETS: [&str; 5] = ["&ZW", "&CL", "&GC", "&OJ", "&HE"];
pub const BASIS: &str = "Fessenden & McDivitt, The Intelligent Speculator (1996), Interval Trading with the sell-buy (ch.5 p.80/93, ch.7 pp.97-117): the grid is run on the Norgate continuous contract of each market of the book's own examples (Wheat, Crude Oil, Gold, Orange Juice, Lean Hogs; back-adjusted daily bars, a labelled adaptation of the single contract months the book trades; lane K4, 17 Dec 2026)";

const NOTE: &str = "[5 numbered choices below, of which the printed ten-year windows are not readings: 4 counted (R4 #339) + declared adaptation (R4 #340)] The book prints (ch.5, ch.7): 'we want to make our first Interval-Trade purchase at approximately the start of the lower one-third of the 10-year range ... take a third of the difference between the 10-year high and low and add it to the 10-year low value' (p.80); the interval is twice the average weekly high-low range (p.93); upper trading level = first purchase + interval; main-buy levels every interval below it and intermediate levels half-way between (Fig. 7-4, Table 7-1). Rules of the summary (pdf pp.123-133): falling market: 1 always buy at the main levels; 2 buy at an intermediate level if, and only if, a contract at the main level just below it has been owned and sold; rising market: 1 sell-buy at an intermediate level if a contract is owned at the main level just below; 2 sell only at a main level if a contract is owned there; 3 sell only at an intermediate level if a contract is owned there; 4 sell-buy at a main level if none is owned there; 5 sell only at the upper trading level. Every contract is therefore sold at the next level above its purchase (half an interval) and the sold level is bought again unless owned. Printed order detail: the sell order is placed one tick below the buy (the buy a stop order one tick above): sell at level less one tick, buy at level plus one tick; orders rest on the grid (touch fills, a gap through fills at the open). Choices: (1) the 10-year range (printed) is the high and low of the ten calendar years before each cycle (the book uses the single contract's 10-year chart, with common-sense picks in its examples); the interval is twice the mean weekly range as printed: the high less low of blocks of five daily bars over the last 10 years (Table 5-4 also gives 5 years, option iy), taken before the cycle (printed window, not counted); (2) a cycle is one calendar year, levels set on its first bar; (3) every contract still held is sold at the cycle's last close, the loss written off, no recovery rollover (the book closes before First Notice Day and discusses rollovers by judgement, pp.96-105); (4) the 'final adjustment' of the upper level by fundamentals is omitted (judgemental, p.85), levels stay at the benchmark; (5) the chart suitability screen (pp.82-85) is omitted. The printed 10-year range and 10-year interval window are not readings; the ten previous calendar years follow from the calendar-year cycle of (2), not a separate reading. Count: four, items (2)-(5). Fills inside a daily bar follow the open-high-low-close path of the extreme nearer the open first (ties the high). Levels are on the back-adjusted series; the first purchase is rounded down to the tick. No costs, one contract per level, no sizing; the book's printed results are for single contract months and are not compared.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Interval Trading with the sell-buy: long grid below the upper level (1/3 of the 10-year range + interval), main and intermediate levels", group: "Fessenden · Interval Trading",
        session: 0, dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|first purchase = 10-year low + one third of the 10-year range; interval = twice the average weekly range; upper level = first purchase + interval (pp.80, 93)",
            "E|falling market: buy at every main level; buy an intermediate level only if a contract at the main level just below it was owned and sold (pdf pp.123-129)",
            "X|every contract is sold at the next level above (half an interval): sell-buy at main and intermediate levels unless one is owned there, sell only at the upper level (pdf pp.130-133)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((ID, "Interval Trading", "Fessenden")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == ID).then(|| vec![pd("years", "Calendar years of the high-low range (printed 10)", 10., 3., 20., 1.), pd("iy", "Years of weekly ranges in the interval (printed 10 and 5)", 10., 5., 10., 5.),
        pd("mult", "Interval as a multiple of the mean weekly range (printed 2)", 2., 1., 4., 0.5)])
}

fn year(d: &str) -> i32 { d[..4].parse().unwrap_or(0) }

/// Run on the continuous contract; `from..=to` are the bars traded.
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || to >= x.c.len() || from > to { return None; }
    let Some(mk) = crate::futures::ctx_market(x) else { return Some(vec![]) };
    let tick = mk.tick;
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (years, blocks, mult) = (g("years").round() as i32, g("iy").round() as usize * 52, g("mult"));
    let mut out = vec![];
    let n = x.r.len();
    let mut i = from;
    while i <= to {
        let y = year(&x.r[i].date);
        let mut e = i;
        while e < to && year(&x.r[e + 1].date) == y { e += 1; }
        // the cycle's levels, from the bars before its first bar
        let hist: Vec<usize> = (0..i).filter(|&k| { let yk = year(&x.r[k].date); yk >= y - years && yk < y }).collect();
        if hist.len() >= 200 && i >= blocks * 5 {
            let hi = hist.iter().map(|&k| x.h[k]).fold(f64::MIN, f64::max);
            let lo = hist.iter().map(|&k| x.l[k]).fold(f64::MAX, f64::min);
            let mut tot = 0.0;
            for b in 0..blocks {
                let s = i - (b + 1) * 5;
                let bh = (s..s + 5).map(|k| x.h[k]).fold(f64::MIN, f64::max);
                let bl = (s..s + 5).map(|k| x.l[k]).fold(f64::MAX, f64::min);
                tot += bh - bl;
            }
            let ival = mult * tot / blocks as f64;
            let first = (((lo + (hi - lo) / 3.0) / tick) + 1e-9).floor() * tick;
            let u = first + ival;
            let h = ival / 2.0;
            let lvl = |j: usize| u - j as f64 * h;
            if ival > 0.0 && n > 0 {
                let jmax = (u / h).floor() as usize; // levels above zero
                let mut own: Vec<Option<(usize, f64)>> = vec![None; jmax + 3];
                let mut sold = vec![false; jmax + 3];
                let mut pending = vec![false; jmax + 3];
                let mut prev = x.o[i];
                for k in i..=e {
                    let hf = ts_high_first(x.o[k], x.h[k], x.l[k]);
                    let mut segs = vec![];
                    if x.o[k] != prev { segs.push(Seg { a: prev, b: x.o[k], gap: true }); }
                    segs.extend(bar_segs(x.o[k], x.h[k], x.l[k], x.c[k], hf));
                    for sg in segs {
                        let (a, b) = (sg.a, sg.b);
                        if a == b { continue; }
                        let up = b > a;
                        // events: (price, kind, j): kind 0 sell (rising, own[j+1]), 1 buy stop (rising, pending[j]), 2 falling touch
                        let mut ev: Vec<(f64, u8, usize)> = vec![];
                        for j in 0..=jmax {
                            let l = lvl(j);
                            if l <= 0.0 { continue; }
                            if up {
                                if own[j + 1].is_some() && sg.inside(l - tick) { ev.push((l - tick, 0, j)); }
                                if pending[j] && sg.inside(l + tick) { ev.push((l + tick, 1, j)); }
                            } else if j >= 1 && sg.inside(l) { ev.push((l, 2, j)); }
                        }
                        ev.sort_by(|p, q| if up { p.0.partial_cmp(&q.0).unwrap().then(p.1.cmp(&q.1)) } else { q.0.partial_cmp(&p.0).unwrap() });
                        // a sell and its buy are processed in price order; the buy of a level exists only after its sell
                        let mut idx = 0;
                        while idx < ev.len() {
                            let (px, kd, j) = ev[idx]; idx += 1;
                            let fill = if sg.gap { b } else { px };
                            match kd {
                                0 => {
                                    if let Some((ei, ep)) = own[j + 1].take() {
                                        out.push(day_trade(1.0, ei, ep, k, fill, if j == 0 { "sell at the upper level" } else { "sell-buy" }, "limit", false));
                                        if (j + 1) % 2 == 0 { sold[j + 1] = true; }
                                        if j >= 1 && own[j].is_none() {
                                            pending[j] = true;
                                            // the buy stop one tick above the level, still ahead on this segment
                                            let bl = lvl(j) + tick;
                                            if sg.inside(bl) && !ev.iter().any(|z| z.1 == 1 && z.2 == j) { ev.push((bl, 1, j)); ev[idx..].sort_by(|p, q| p.0.partial_cmp(&q.0).unwrap().then(p.1.cmp(&q.1))); }
                                        }
                                    }
                                }
                                1 => {
                                    if pending[j] && own[j].is_none() { pending[j] = false; own[j] = Some((k, fill)); if j % 2 == 0 { sold[j] = false; } }
                                }
                                _ => {
                                    pending[j] = false;
                                    if own[j].is_none() && (j % 2 == 0 || sold.get(j + 1).copied().unwrap_or(false)) {
                                        own[j] = Some((k, fill));
                                        if j % 2 == 0 { sold[j] = false; }
                                    }
                                }
                            }
                        }
                    }
                    prev = x.c[k];
                }
                let open_end = e == n - 1;
                for j in 0..own.len() {
                    if let Some((ei, ep)) = own[j].take() { out.push(day_trade(1.0, ei, ep, e, x.c[e], if open_end { "open at the end of the data" } else { "roll-out" }, "limit", open_end)); }
                }
            }
        }
        i = e + 1;
    }
    out.sort_by_key(|t| (t.exit_i, t.legs[0].i));
    Some(out)
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;

    fn rows(days: &[(f64, f64, f64, f64)]) -> Vec<Row> {
        let m = crate::futures::MARKETS.iter().find(|m| m.sym == "&ZW").unwrap();
        // 2000 days from 2008-01-01 stepping through the calendar, then one extra year of the given path
        let mut v = vec![];
        let mut d = 0;
        let mut y = 2008;
        while y < 2020 {
            for k in 0..260 { v.push(Row { ticker: crate::futures::ticker(m), date: format!("{y}-{:02}-{:02}", 1 + k / 22 % 12, 1 + k % 22), open: 0.0, high: 0.0, low: 0.0, close: 0.0, volume: None }); }
            y += 1;
        }
        for r in v.iter_mut() {
            let yr: i32 = r.date[..4].parse().unwrap();
            if yr < 2018 { let w = 100.0 + 20.0 * (((d / 5) % 20) as f64 / 20.0); r.open = w; r.high = w + 1.0; r.low = w - 1.0; r.close = w; d += 1; }
        }
        let mut k = 0;
        for r in v.iter_mut() { let yr: i32 = r.date[..4].parse().unwrap(); if yr == 2018 { let b = days[k.min(days.len() - 1)]; r.open = b.0; r.high = b.1; r.low = b.2; r.close = b.3; k += 1; } else if yr > 2018 { r.open = 100.0; r.high = 100.0; r.low = 100.0; r.close = 100.0; } }
        v
    }
    #[test]
    fn the_card_is_live_and_runs_only_by_its_own_id() {
        assert!(matches!(catalogue()[0].status, Status::Live));
        let r = rows(&[(100.0, 100.0, 100.0, 100.0)]);
        let x = Ctx::new(&r, &r, &[]);
        assert!(run("other", &x, 0, r.len() - 1, &Params::new()).is_none());
    }
    #[test]
    fn every_contract_is_sold_half_an_interval_above_its_purchase() {
        let r = rows(&[(100.0, 100.0, 100.0, 100.0)]);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        for z in &t { assert!(z.reason != "sell-buy" || z.exit_px > z.legs[0].px, "{z:?}"); }
    }
    /// K4_FESSI_OUT=<csv> VAULT_FUT=<dir with &ZW.csv, &ZW_CCB.csv> cargo test --release k4_fessi_dump -- --ignored; then authors/catalog-1214/k4/cmp_fessi.py.
    #[test]
    #[ignore]
    fn k4_fessi_dump() {
        use std::io::Write;
        let mut data = std::collections::BTreeMap::new();
        crate::futures::load(std::path::Path::new(&std::env::var("VAULT_FUT").unwrap()), &mut data);
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K4_FESSI_OUT").unwrap()).unwrap());
        for m in MARKETS {
            let mk = crate::futures::MARKETS.iter().find(|x| x.sym == m).unwrap();
            let rows = &data[&crate::futures::ticker(mk)];
            let x = Ctx::new(rows, rows, &[]);
            for (kv, k2) in [("", ""), ("years=5", ""), ("iy=5", ""), ("mult=3", "")] {
                let mut p = Params::new();
                for kv in [kv, k2] { if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); } }
                for z in run(ID, &x, 0, rows.len() - 1, &p).unwrap() {
                    writeln!(f, "{ID}{}{kv},{m},{},{},{},{},{},\"{}\",{}", if kv.is_empty() { "" } else { "|" }, z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap();
                }
            }
        }
    }
}
