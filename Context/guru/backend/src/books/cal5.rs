//! Lane K1 (17 Dec 2026, D049264): Ken Calhoun, "5 Winning Chart Patterns Every Daytrader Needs to Know" (Daytrading University), Pattern 1, the two-day-high breakout long, pp.4, 8, 10, 14.
//! Book id `cal5`. SPY minutes stand for the Nasdaq stock (labelled adaptation, R4 #476; dollar amounts are the book's, US only): long at the next whole dollar above the previous
//! day's high plus 0.30 between 9:40 and 11:00, a small stop, a time stop of 15 minutes. Independent reference: authors/titles-1030/K1w/k1_cal5_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;
use crate::intraday_ep6::{self as ep6, Ev, Seg};

pub const BOOK: &str = "cal5";
pub const INTRA: &[&str] = &["cal5_hh_breakout"];

const NOTE: &str = "[Declared readings] The ebook prints no results table; nothing is shown as reported performance. Four counted choices: (1) stop 0.25 (the book: \"I like to use .2 to .3 type stops\", p.4) and the profit objective 0.85 (the book: wins of 1/2 to 1.2, p.4); (2) average daily range = the mean high-low of the previous 10 sessions, for the book's \"avoid buying 3/4 of the way into its range\" (p.10), measured from the day's open to the entry level; (3) the time-and-sales, TRINQ and \"late in a run\" overlays are dropped (no stated criterion; the entry level does not depend on them); (4) the 15-minute time stop is the 15th one-minute bar after the entry minute (p.8: \"2 to 15 minutes max\"). Plus engine conventions (#404), not counted: long only (the short, Pattern 2, depends on TRINQ); the level is the next whole dollar above the previous session's high, plus 0.30; a minute that opens through it fills at its open; SPY minutes replace the $20-$60 Nasdaq stocks, so the book's dollar amounts are applied unscaled (labelled).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "cal5_hh_breakout", name: "Calhoun two-day high breakout: buy 0.30 over the whole number above yesterday's high, 9:40-11:00, small stop, 15-minute time stop", group: "Calhoun 5 Winning Chart Patterns · pattern 1",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|a stock about to move above its previous day's high for a long entry; trades are executed between 9:40 and 11:00 (p.8)",
            "E|wait until the stock has cleared at least .3 above the whole number over the previous day's high (EBAY high 55.8: buy at 56.3), not 3/4 of the way into its average range (p.10)",
            "X|the tiniest stop possible, .2 to .3; wins of 1/2 to 1.2; the trade lasts 2 to 15 minutes at most (pp.4, 8)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "cal5_hh_breakout").then_some(("cal5_hh_breakout", "Calhoun two-day high breakout", "5 Winning Chart Patterns"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == "cal5_hh_breakout").then(|| vec![pd("over", "Dollars over the whole number (0.30)", 0.30, 0.1, 1., 0.05),
        pd("stop", "Stop, dollars (0.25) [labelled]", 0.25, 0.1, 1., 0.05),
        pd("target", "Profit objective, dollars (0.85) [labelled]", 0.85, 0.3, 2., 0.05),
        pd("range_n", "Average-range lookback, sessions (10) [labelled]", 10., 3., 30., 1.)])
}

#[derive(Clone, Copy, Debug)]
struct Pos { ep: f64, stop: f64, tgt: f64, eb: usize, amb: bool, why: &'static str }
#[derive(Clone)]
struct W { lv: f64, pos: Option<Pos>, res: Option<(Pos, f64)>, stop_d: f64, tgt_d: f64 }

fn reach(g: &Seg, lv: f64, up: bool) -> Option<f64> {
    if !lv.is_finite() { return None; }
    if if up { g.a >= lv } else { g.a <= lv } { return Some(if g.gap { g.b } else { g.a }); }
    (if up { g.b >= lv } else { g.b <= lv }).then(|| if g.gap { g.b } else { lv })
}

fn walk(s: &mut W, segs: &[Seg], k: usize) -> Vec<Ev> {
    let mut ev = vec![];
    for g in segs {
        let mut g = *g;
        loop {
            if let Some(mut q) = s.pos {
                if let Some(px) = reach(&g, q.stop, false) { q.why = "stop"; s.res = Some((q, px)); s.pos = None; ev.push(Ev { k: 1, px, up: false }); break; }
                if let Some(px) = reach(&g, q.tgt, true) { q.why = "target"; s.res = Some((q, px)); s.pos = None; ev.push(Ev { k: 2, px, up: true }); break; }
                break;
            }
            let Some(px) = reach(&g, s.lv, true) else { break };
            s.pos = Some(Pos { ep: px, stop: px - s.stop_d, tgt: px + s.tgt_d, eb: k, amb: false, why: "" });
            s.lv = f64::NAN;
            ev.push(Ev { k: 0, px, up: true });
            g = Seg { a: px, b: g.b, gap: false };
        }
    }
    ev
}

fn trade(q: Pos, i: usize, px: f64, why: &str, amb: bool) -> Trade {
    let mut z = day_trade(1.0, i, q.ep, i, px, why, "stop", false);
    if amb { z.reason.push_str(super::as51ts::AMB); }
    z
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != "cal5_hh_breakout" || to >= x.c.len() || from > to { return None; }
    if x.minutes.is_none() { return Some(vec![]); }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (over, stop, target, rn) = (g("over"), g("stop"), g("target"), g("range_n").round() as usize);
    let rng = |j: usize| crate::intraday_w2b::day(x, j).filter(|m| !m.is_empty()).map(|m| (m.iter().map(|b| b.h).fold(f64::MIN, f64::max), m.iter().map(|b| b.l).fold(f64::MAX, f64::min)));
    let mut out = vec![];
    for i in from.max(rn + 1)..=to {
        let Some((open, _close, m, v)) = crate::intraday_ep::day_bars(x, i, 1) else { continue };
        let Some((ph, _)) = rng(i - 1) else { continue };
        let rs: Vec<(f64, f64)> = (i - rn..i).filter_map(rng).collect();
        if rs.len() < rn { continue; }
        let adr = rs.iter().map(|r| r.0 - r.1).sum::<f64>() / rs.len() as f64;
        let lv = ph.floor() + 1.0 + over;
        if lv - m[0].o > 0.75 * adr { continue; }
        let (t0, t1) = (open + 10, open + 90);
        let mut s = W { lv: f64::NAN, pos: None, res: None, stop_d: stop, tgt_d: target };
        let mut prev = m[0].o;
        for (k, b) in v.iter().enumerate() {
            let armed = b.s >= t0 && b.s < t1;
            s.lv = if armed && s.pos.is_none() { lv } else { f64::NAN };
            let (amb, w) = ep6::walk_minutes(&m[b.a..b.b], prev, s.clone(), &|st: &mut W, sg: &[Seg]| walk(st, sg, k));
            s = w;
            if amb { if let Some(q) = s.pos.as_mut() { q.amb = true; } }
            prev = b.c;
            if let Some((q, px)) = s.res.take() { out.push(trade(q, i, px, q.why, amb || q.amb)); break; }
            if let Some(q) = s.pos { if k >= q.eb + 15 { out.push(trade(q, i, b.c, "time", q.amb)); break; } }
            if k + 1 == v.len() { if let Some(q) = s.pos.take() { out.push(trade(q, i, b.c, "close", q.amb)); } }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intraday::Bar1;
    use crate::connors::Ctx;
    #[test]
    fn level_is_the_next_whole_number_plus_over() {
        // previous high 55.8 -> 56.0 + 0.30 = 56.30 (the book's EBAY example, p.10)
        assert!((55.8f64.floor() + 1.0 + 0.30 - 56.30).abs() < 1e-9);
        assert!((56.0f64.floor() + 1.0 + 0.30 - 57.30).abs() < 1e-9);
    }
    #[test]
    fn reach_fills_gap_at_the_open() {
        let g = Seg { a: 56.0, b: 56.5, gap: true };
        assert_eq!(reach(&g, 56.3, true), Some(56.5));
        let g = Seg { a: 56.0, b: 56.5, gap: false };
        assert_eq!(reach(&g, 56.3, true), Some(56.3));
        assert!(reach(&g, 57.0, true).is_none());
    }
    #[test]
    fn walk_enters_then_stops() {
        let mut s = W { lv: 56.3, pos: None, res: None, stop_d: 0.25, tgt_d: 0.85 };
        let m = [Bar1 { m: 0, o: 56.0, h: 56.4, l: 56.0, c: 56.35 }, Bar1 { m: 1, o: 56.35, h: 56.35, l: 56.0, c: 56.05 }];
        let (_a, s1) = ep6::walk_minutes(&m, 56.0, s.clone(), &|st: &mut W, sg: &[Seg]| walk(st, sg, 0));
        assert!(s1.res.is_some() && (s1.res.unwrap().0.ep - 56.3).abs() < 1e-9 && (s1.res.unwrap().1 - 56.05).abs() < 1e-9, "{:?}", s1.res);
        s.lv = f64::NAN;
    }
    /// K1_CAL_OUT=<csv> VAULT_US=.. VAULT_IDX=.. VAULT_M1_DIR=.. cargo test --release k1_cal5_dump -- --ignored; then
    /// authors/titles-1030/K1w/cmp_ref.py k1_cal5_ref. Every trade of the rule (default and two labelled options) on the minute tickers.
    #[test]
    #[ignore]
    fn k1_cal5_dump() {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K1_CAL_OUT").unwrap()).unwrap());
        for (file, t) in [("VAULT_US", "SPY")] {
            let rows = crate::load_csv(&std::env::var(file).unwrap()).unwrap().remove(t).unwrap();
            let mut x = Ctx::new(&rows, &rows, &[]);
            x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(&std::env::var("VAULT_M1_DIR").unwrap(), t).unwrap())));
            let from = rows.partition_point(|r| r.date.as_str() < x.minutes.unwrap().first());
            for (id, kv) in [("cal5_hh_breakout", ""), ("cal5_hh_breakout", "over=0.5"), ("cal5_hh_breakout", "stop=0.2")] {
                let mut p = Params::new();
                if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
                for z in run(id, &x, from, rows.len() - 1, &p).unwrap() {
                    writeln!(f, "{id}{}{kv},{t},{},{},{},{},{},\"{}\",{}", if kv.is_empty() { "" } else { "|" }, z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap();
                }
            }
        }
    }
}
