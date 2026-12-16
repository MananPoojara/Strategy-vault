//! Lane K1 (16 Dec 2026, D050967): Rudman, "Tactical Entries 301" (Trend Dynamics), 45-minute opening-range breakout, PDF pp.42-45.
//! Book id `rudorb`. One rule, a day trade on the vault's 1-minute files: buy one tick above the high of the first 45 minutes,
//! stop one tick below the 45-minute range's low, out at the session's last minute close (market-on-close).
//! Independent reference: authors/titles-1030/K1w/k1_rudorb_ref.py (written from the pages, not from this file).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, Bar1};
use crate::intraday_ep6::{self as ep6, Ev, Seg};

pub const BOOK: &str = "rudorb";
/// Coded minute rules (admitted through intraday_ep::K1_RUD).
pub const INTRA: &[&str] = &["rudorb_45"];

const NOTE: &str = "[Declared readings] The book (Rudman, Tactical Entries 301, PDF pp.42-45) prints hand-tallied subscriber results on 12 NASDAQ stocks, Apr-May 2000 (about 250 trades, 67% winners, +0.79 point average); they are not reproduced. (1) Long only by default (\"I took only long trades\", p.43); side=1 adds the mirror short (sell one tick below the range low, stop one tick above its high), a labelled option. (2) One tick = the instrument's market tick (the book's 1/8 in 2000); the book's stock universe is replaced by SPY / NIFTY FUT1 minutes, a labelled adaptation (R4 #476) although the author prefers stocks to the index (p.41). (3) One trade a day: no re-entry after the stop. (4) The 18D / 5D / 10-day EMA trend classifications are not coded (Condition 1 trades were taken against them).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "rudorb_45", name: "Rudman 45-minute opening-range breakout: buy one tick above the first 45-minute high, stop one tick below its low, out at the close", group: "Rudman Tactical Entries 301 · 45-minute ORB",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"the 45\" OR\": the high and low of the first 45 minutes of the session (PDF pp.42-43)",
            "E|\"I took only long trades where the 45\" OR was exceeded by one tic\" (p.43): buy stop one tick above the 45-minute high, working after the range is complete; a range that was first extended down and then reversed still triggers the long (p.43)",
            "X|\"Trades were exited at the earlier of (1.) the bottom of the OR being taken out by one tic, or (2.) MOC (market-on-close)\" (p.43; p.45)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "rudorb_45").then_some(("rudorb_45", "Rudman 45-minute opening-range breakout", "Tactical Entries 301"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == "rudorb_45").then(|| vec![pd("or_min", "Opening range, minutes from the session open (45)", 45., 5., 120., 5.),
        pd("side", "0 = long only (book); 1 = long and mirror short [labelled option]", 0., 0., 1., 1.)])
}

#[derive(Clone, Copy, Debug)]
struct Pos { d: f64, ei: usize, ep: f64, stop: f64, amb: bool }
#[derive(Clone, Default)]
struct W { lv: [f64; 2], stop: [f64; 2], pos: Option<Pos>, done: Vec<(Pos, f64)> }

/// A level reached on segment g moving `up` (already beyond at the start counts): fill at the level, or at the end of a gap.
fn reach(g: &Seg, lv: f64, up: bool) -> Option<f64> {
    if !lv.is_finite() { return None; }
    if if up { g.a >= lv } else { g.a <= lv } { return Some(if g.gap { g.b } else { g.a }); }
    (if up { g.b >= lv } else { g.b <= lv }).then(|| if g.gap { g.b } else { lv })
}

fn walk(s: &mut W, segs: &[Seg], i: usize) -> Vec<Ev> {
    let mut ev = vec![];
    for g in segs {
        let mut g = *g;
        loop {
            if let Some(q) = s.pos {
                let Some(px) = reach(&g, q.stop, q.d < 0.0) else { break };
                s.done.push((q, px));
                s.pos = None;
                ev.push(Ev { k: 1, px, up: q.d < 0.0 });
                g = Seg { a: px, b: g.b, gap: false };
                continue;
            }
            let hit = (0..2).find_map(|k| reach(&g, s.lv[k], k == 0).map(|px| (k, px)));
            let Some((k, px)) = hit else { break };
            let d = if k == 0 { 1.0 } else { -1.0 };
            s.pos = Some(Pos { d, ei: i, ep: px, stop: s.stop[k], amb: false });
            s.lv = [f64::NAN; 2]; // one trade a day
            ev.push(Ev { k: 0, px, up: d > 0.0 });
            g = Seg { a: px, b: g.b, gap: false };
        }
    }
    ev
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != "rudorb_45" || to >= x.c.len() || from > to { return None; }
    if x.minutes.is_none() { return Some(vec![]); } // no minute bars: no trades (as every other minute module)
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (or_min, both) = (g("or_min").round().clamp(5., 120.) as u16, g("side") >= 0.5);
    let tick = x.market_tick();
    let mut out = vec![];
    for i in from..=to {
        let Some(m) = crate::intraday_w2b::day(x, i) else { continue };
        let open = crate::intraday::session_open(&x.r[i].ticker, &x.r[i].date);
        let (a, b): (Vec<&Bar1>, Vec<&Bar1>) = m.iter().filter(|z| z.m >= open).partition(|z| z.m < open + or_min);
        if a.is_empty() || b.is_empty() { continue; }
        let (hh, ll) = (a.iter().map(|z| z.h).fold(f64::MIN, f64::max), a.iter().map(|z| z.l).fold(f64::MAX, f64::min));
        let rest: Vec<Bar1> = b.iter().map(|z| **z).collect();
        let s = W { lv: [hh + tick, if both { ll - tick } else { f64::NAN }], stop: [ll - tick, hh + tick], pos: None, done: vec![] };
        let (amb, mut s) = ep6::walk_minutes(&rest, a[a.len() - 1].c, s, &|st: &mut W, sg: &[Seg]| walk(st, sg, i));
        let note = |z: &mut Trade, amb: bool| if amb { z.reason.push_str(super::as51ts::AMB); };
        for (q, px) in std::mem::take(&mut s.done) { let mut z = day_trade(q.d, q.ei, q.ep, i, px, "stop", "stop", false); note(&mut z, amb || q.amb); out.push(z); }
        if let Some(q) = s.pos { let mut z = day_trade(q.d, q.ei, q.ep, i, rest[rest.len() - 1].c, "square-off", "stop", false); note(&mut z, amb || q.amb); out.push(z); }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;

    /// One SPY day (2020-01-08) whose minutes are given (open, high, low, close), one per minute from 09:30, plus one earlier row.
    fn ctx(bars: &[(f64, f64, f64, f64)]) -> (Ctx<'static>, &'static [Row]) {
        let mk = |d: &str, h: f64, l: f64| Row { ticker: "SPY".into(), date: d.into(), open: l, high: h, low: l, close: l, volume: None };
        let day = "2020-01-08";
        let rows: &'static [Row] = Box::leak(vec![mk("2020-01-07", 104.0, 102.0),
            mk(day, bars.iter().map(|b| b.1).fold(f64::MIN, f64::max), bars.iter().map(|b| b.2).fold(f64::MAX, f64::min))].into_boxed_slice());
        let mut x = Ctx::new(rows, rows, &[]);
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("rudorb{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
        std::fs::create_dir_all(&dir).unwrap();
        let mut body = String::from("Date,Time,Open,High,Low,Close\n");
        for (k, b) in bars.iter().enumerate() { let m = 570 + k; body.push_str(&format!("{day},{:02}:{:02},{},{},{},{}\n", m / 60, m % 60, b.0, b.1, b.2, b.3)); }
        let start = "Date,Time,Open,High,Low,Close\n".len();
        std::fs::write(dir.join("T.m1idx.csv"), format!("Date,offset,bytes\n{day},{start},{}\n", body.len() - start)).unwrap();
        std::fs::write(dir.join("T.m1.csv"), &body).unwrap();
        x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(dir.to_str().unwrap(), "T").unwrap())));
        (x, rows)
    }
    /// 45 range minutes between 99 and 101, then the given minutes.
    fn day(after: &[(f64, f64, f64, f64)]) -> Vec<(f64, f64, f64, f64)> {
        let mut v: Vec<(f64, f64, f64, f64)> = (0..45).map(|k| if k == 7 { (100.0, 101.0, 100.0, 100.5) } else if k == 20 { (100.0, 100.5, 99.0, 99.5) } else { (100.0, 100.5, 99.5, 100.0) }).collect();
        v.extend_from_slice(after); v
    }
    fn is(z: &Trade, d: f64, ep: f64, xp: f64, why: &str) { assert!(z.dir == d && (z.legs[0].px - ep).abs() < 1e-9 && (z.exit_px - xp).abs() < 1e-9 && z.reason == why, "{z:?}"); }

    /// Range 99-101; the first minute after it trades to 101.2: long at 101.01 (one tick over the high); square-off at the last close.
    #[test]
    fn breakout_then_square_off() {
        let (x, _r) = ctx(&day(&[(100.5, 101.2, 100.4, 101.1), (101.1, 101.5, 101.0, 101.4)]));
        let t = run("rudorb_45", &x, 0, 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1, "{t:?}");
        is(&t[0], 1.0, 101.01, 101.4, "square-off");
    }
    /// After the entry the next minute trades under the range low minus a tick: stopped at 98.99, one trade only.
    #[test]
    fn stopped_at_the_range_low_and_no_reentry() {
        let (x, _r) = ctx(&day(&[(100.5, 101.2, 100.4, 101.1), (101.1, 101.1, 98.0, 98.5), (98.5, 102.0, 98.4, 101.9)]));
        let t = run("rudorb_45", &x, 0, 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1, "{t:?}");
        is(&t[0], 1.0, 101.01, 98.99, "stop");
    }
    /// A gap through the level fills at the minute's open; the default is long only (a break down trades nothing).
    #[test]
    fn gap_fills_at_the_open_and_long_only() {
        let (x, _r) = ctx(&day(&[(101.5, 101.8, 101.4, 101.6)]));
        is(&run("rudorb_45", &x, 0, 1, &Params::new()).unwrap()[0], 1.0, 101.5, 101.6, "square-off");
        let (x, _r) = ctx(&day(&[(98.8, 99.0, 98.5, 98.6)]));
        assert!(run("rudorb_45", &x, 0, 1, &Params::new()).unwrap().is_empty());
        let both = Params::from([("side".to_string(), 1.0)]);
        is(&run("rudorb_45", &x, 0, 1, &both).unwrap()[0], -1.0, 98.8, 98.6, "square-off");
    }

    /// K1_RUD_OUT=<csv> VAULT_US=.. VAULT_IDX=.. VAULT_M1_DIR=.. cargo test --release k1_rudorb_dump -- --ignored; then
    /// authors/titles-1030/K1w/cmp_rudorb.py. Every trade of the rule (default and side=1) on the minute tickers.
    #[test]
    #[ignore]
    fn k1_rudorb_dump() {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K1_RUD_OUT").unwrap()).unwrap());
        for (file, t) in [("VAULT_US", "SPY"), ("VAULT_US", "SPX"), ("VAULT_IDX", "NIFTY 50"), ("VAULT_IDX", "NIFTYBANK")] {
            let rows = crate::load_csv(&std::env::var(file).unwrap()).unwrap().remove(t).unwrap();
            let mut x = Ctx::new(&rows, &rows, &[]);
            x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(&std::env::var("VAULT_M1_DIR").unwrap(), t).unwrap())));
            let from = rows.partition_point(|r| r.date.as_str() < x.minutes.unwrap().first());
            for (id, kv) in [("rudorb_45", ""), ("rudorb_45", "side=1")] {
                let mut p = Params::new();
                if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
                for z in run(id, &x, from, rows.len() - 1, &p).unwrap() {
                    writeln!(f, "{id}{}{kv},{t},{},{},{},{},{},\"{}\",{}", if kv.is_empty() { "" } else { "|" }, z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap();
                }
            }
        }
    }
}
