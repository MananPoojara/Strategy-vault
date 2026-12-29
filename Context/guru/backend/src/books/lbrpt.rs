//! Lane K4 (16 Dec 2026, D042029; lead order R4 #483): Linda Bradford Raschke, "Professional Trading Techniques" (LBRGroup 2012), Appendix H 'Trend Days' p.129
//! (pdf; restated Appendix B p.102): breakout of the first hour's range with a stop-and-reverse at the opposite end, exit market-on-close. Book id `lbrpt`.
//! A day trade on the vault's 1-minute files (SPY / NIFTY FUT1, a labelled adaptation of the S&P futures). Independent reference authors/catalog-1214/k4/lbrpt_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, Bar1};
use crate::intraday_ep6::{self as ep6, Ev, Seg};

pub const BOOK: &str = "lbrpt";
/// Coded minute rules (admitted through intraday_ep::K1_RUD).
pub const INTRA: &[&str] = &["lbrpt_first_hour"];

const NOTE: &str = "[4 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The manual prints (p.129): 'Breakout of the Early-morning Trading Range. The morning range is defined by the high and low made in the first 45-120 minutes ... the most popular one is the first hour's range. Wait for this initial range to be established and then place a (1) buy stop above the morning's high and a (2) sell stop below the morning's low. A protective stop-and-reverse should always be left in place at the opposite end of the range once entry has been established.' Exit: 'simply to exit Market-On-Close' (p.129); Appendix B p.102 (S&P futures): buy if the market trades above the first hour's range, sell if it breaks below, 'use the previous hours opposite extreme price as a protective stop and plan to hold the trade until the end of the day'. No result table is printed. Unstated: (1) the market is S&P futures in the book; the card runs on SPY / NIFTY futures 1-minute bars as an adaptation; (2) one stop-and-reverse per day: the position that is stopped at the opposite end of the range is reversed there and the reversal is held to the close with no further stop; (3) the exit is market-on-close (the book's primary exit; the next-open variant is not coded); (4) every day is traded, the manual's trend-day alerts (NR7, small-range days, hook day, large gap, p.128) are alerts, not filters. Conventions: entry one tick beyond the range, the stop-and-reverse one tick beyond the opposite end, fills at the level or at the open of a gap, the first-hour range is the 60 minutes after the session open, a breakout minute that also breaks the other side is flagged ambiguous.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "lbrpt_first_hour", name: "Raschke first-hour range breakout: buy stop above / sell stop below the first hour's range, stop-and-reverse at the opposite end, out at the close", group: "Raschke Professional Trading Techniques · first-hour breakout",
        session: 0, dir: "Both", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"The morning range is defined by the high and low made in the first 45-120 minutes ... the most popular one is the first hour's range\" (p.129)",
            "E|\"place a (1) buy stop above the morning's high and a (2) sell stop below the morning's low\" (p.129)",
            "X|\"A protective stop-and-reverse should always be left in place at the opposite end of the range\"; \"exit 'Market-On-Close'\" (p.129)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "lbrpt_first_hour").then_some(("lbrpt_first_hour", "Raschke first-hour breakout", "Professional Trading Techniques"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == "lbrpt_first_hour").then(|| vec![pd("or_min", "Morning range, minutes from the session open (60; the book allows 45-120)", 60., 45., 120., 5.), pd("failed", "1 = a failed break is traded the other way: the stop-and-reverse sits one tick back inside the broken level, not at the far end of the range (Farley p.198)", 0., 0., 1., 1.)])
}

#[derive(Clone, Copy, Debug)]
struct Pos { d: f64, ei: usize, ep: f64, stop: f64, amb: bool }
#[derive(Clone, Default)]
struct W { lv: [f64; 2], stop: [f64; 2], pos: Option<Pos>, rev: bool, done: Vec<(Pos, f64)> }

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
                if !s.rev {
                    // the protective stop-and-reverse: the opposite position opens at the stop price and is held to the close
                    s.rev = true;
                    s.pos = Some(Pos { d: -q.d, ei: i, ep: px, stop: f64::NAN, amb: false });
                    ev.push(Ev { k: 0, px, up: q.d < 0.0 });
                }
                g = Seg { a: px, b: g.b, gap: false };
                continue;
            }
            let hit = (0..2).find_map(|k| reach(&g, s.lv[k], k == 0).map(|px| (k, px)));
            let Some((k, px)) = hit else { break };
            let d = if k == 0 { 1.0 } else { -1.0 };
            s.pos = Some(Pos { d, ei: i, ep: px, stop: s.stop[k], amb: false });
            s.lv = [f64::NAN; 2]; // one breakout a day
            ev.push(Ev { k: 0, px, up: d > 0.0 });
            g = Seg { a: px, b: g.b, gap: false };
        }
    }
    ev
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != "lbrpt_first_hour" || to >= x.c.len() || from > to { return None; }
    if x.minutes.is_none() { return Some(vec![]); }
    let or_min = super::jb624::getp(id, p, "or_min").round().clamp(45., 120.) as u16;
    let tick = x.market_tick();
    let failed = super::jb624::getp(id, p, "failed") >= 0.5;
    let mut out = vec![];
    for i in from..=to {
        let Some(m) = crate::intraday_w2b::day(x, i) else { continue };
        let open = crate::intraday::session_open(&x.r[i].ticker, &x.r[i].date);
        let (a, b): (Vec<&Bar1>, Vec<&Bar1>) = m.iter().filter(|z| z.m >= open).partition(|z| z.m < open + or_min);
        if a.is_empty() || b.is_empty() { continue; }
        let (hh, ll) = (a.iter().map(|z| z.h).fold(f64::MIN, f64::max), a.iter().map(|z| z.l).fold(f64::MAX, f64::min));
        let rest: Vec<Bar1> = b.iter().map(|z| **z).collect();
        let s = W { lv: [hh + tick, ll - tick], stop: if failed { [hh - tick, ll + tick] } else { [ll - tick, hh + tick] }, pos: None, rev: false, done: vec![] };
        let (amb, mut s) = ep6::walk_minutes(&rest, a[a.len() - 1].c, s, &|st: &mut W, sg: &[Seg]| walk(st, sg, i));
        let note = |z: &mut Trade, amb: bool| if amb { z.reason.push_str(super::as51ts::AMB); };
        for (q, px) in std::mem::take(&mut s.done) { let mut z = day_trade(q.d, q.ei, q.ep, i, px, "stop-and-reverse", "stop", false); note(&mut z, amb || q.amb); out.push(z); }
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
        let dir = std::env::temp_dir().join(format!("lbrpt{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
        std::fs::create_dir_all(&dir).unwrap();
        let mut body = String::from("Date,Time,Open,High,Low,Close\n");
        for (k, b) in bars.iter().enumerate() { let m = 570 + k; body.push_str(&format!("{day},{:02}:{:02},{},{},{},{}\n", m / 60, m % 60, b.0, b.1, b.2, b.3)); }
        let start = "Date,Time,Open,High,Low,Close\n".len();
        std::fs::write(dir.join("T.m1idx.csv"), format!("Date,offset,bytes\n{day},{start},{}\n", body.len() - start)).unwrap();
        std::fs::write(dir.join("T.m1.csv"), &body).unwrap();
        x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(dir.to_str().unwrap(), "T").unwrap())));
        (x, rows)
    }
    /// 60 range minutes between 99 and 101, then the given minutes.
    fn day(after: &[(f64, f64, f64, f64)]) -> Vec<(f64, f64, f64, f64)> {
        let mut v: Vec<(f64, f64, f64, f64)> = (0..60).map(|k| if k == 7 { (100.0, 101.0, 100.0, 100.5) } else if k == 20 { (100.0, 100.5, 99.0, 99.5) } else { (100.0, 100.5, 99.5, 100.0) }).collect();
        v.extend_from_slice(after); v
    }
    fn is(z: &Trade, d: f64, ep: f64, xp: f64, why: &str) { assert!(z.dir == d && (z.legs[0].px - ep).abs() < 1e-9 && (z.exit_px - xp).abs() < 1e-9 && z.reason == why, "{z:?}"); }

    /// Range 99-101 (first 60 minutes); the next minute trades to 101.2: long 101.01; at the end 101.4 square-off.
    #[test]
    fn breakout_then_square_off() {
        let (x, _r) = ctx(&day(&[(100.5, 101.2, 100.4, 101.1), (101.1, 101.5, 101.0, 101.4)]));
        let t = run("lbrpt_first_hour", &x, 0, 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1, "{t:?}");
        is(&t[0], 1.0, 101.01, 101.4, "square-off");
    }
    /// Long 101.01 stopped at 98.99, reversed there to short held to the close (101.9 - no second stop, no third trade).
    #[test]
    fn stop_and_reverse_once_then_held() {
        let (x, _r) = ctx(&day(&[(100.5, 101.2, 100.4, 101.1), (101.1, 101.1, 98.0, 98.5), (98.5, 102.0, 98.4, 101.9)]));
        let t = run("lbrpt_first_hour", &x, 0, 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 2, "{t:?}");
        is(&t[0], 1.0, 101.01, 98.99, "stop-and-reverse");
        is(&t[1], -1.0, 98.99, 101.9, "square-off");
    }
    /// A break down first sells 98.99 (a gap down fills at the open) and both sides are traded.
    #[test]
    fn short_side_and_gap() {
        let (x, _r) = ctx(&day(&[(98.8, 99.0, 98.5, 98.6)]));
        is(&run("lbrpt_first_hour", &x, 0, 1, &Params::new()).unwrap()[0], -1.0, 98.8, 98.6, "square-off");
    }

    /// K4_LBRPT_OUT=<csv> VAULT_US=.. VAULT_IDX=.. VAULT_M1_DIR=.. cargo test --release k4_lbrpt_dump -- --ignored; then authors/catalog-1214/k4/lbrpt_ref.py.
    #[test]
    #[ignore]
    fn k4_lbrpt_dump() {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K4_LBRPT_OUT").unwrap()).unwrap());
        for (file, t) in [("VAULT_US", "SPY"), ("VAULT_US", "SPX"), ("VAULT_IDX", "NIFTY 50"), ("VAULT_IDX", "NIFTYBANK")] {
            let rows = crate::load_csv(&std::env::var(file).unwrap()).unwrap().remove(t).unwrap();
            let mut x = Ctx::new(&rows, &rows, &[]);
            x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(&std::env::var("VAULT_M1_DIR").unwrap(), t).unwrap())));
            let from = rows.partition_point(|r| r.date.as_str() < x.minutes.unwrap().first());
            for (id, kv) in [("lbrpt_first_hour", ""), ("lbrpt_first_hour", "or_min=45"), ("lbrpt_first_hour", "or_min=120")] {
                let mut p = Params::new();
                if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
                for z in run(id, &x, from, rows.len() - 1, &p).unwrap() {
                    writeln!(f, "{id}{}{kv},{t},{},{},{},{},{},\"{}\",{}", if kv.is_empty() { "" } else { "|" }, z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap();
                }
            }
        }
    }
    #[test]
    fn failed_break_reverses_as_soon_as_price_is_back_inside_the_range() {
        let (x, _) = ctx(&day(&[(100.5, 101.5, 100.5, 101.4), (101.4, 101.4, 100.6, 100.7)]));
        let q = Params::from([("failed".to_string(), 1.)]);
        let t = run("lbrpt_first_hour", &x, 0, 1, &q).unwrap();
        let t: Vec<(f64, f64, f64)> = t.iter().map(|z| (z.dir, (z.legs[0].px * 100.).round(), (z.exit_px * 100.).round())).collect();
        assert_eq!(t, [(1., 10101., 10099.), (-1., 10099., 10070.)]);
    }
}
