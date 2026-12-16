//! Lane K1 (16 Dec 2026, D044342): Gutmann, "The Very Latest E-Mini Trading" (2009), the simple opening gap strategy, PDF pp.109-114 (the author's
//! back-tested rule; his own setups are discretionary). Book id `gutgap`. A day trade on the vault's 1-minute files: a position after the first minute
//! opposite to the opening gap, a percentage stop, a trailing stop that gives back half of the profit once 0.75% is reached, out at the close.
//! Independent reference: authors/titles-1030/K1w/k1_gutgap_ref.py (written from the pages, not from this file).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;
use crate::intraday_ep6::{self as ep6, Ev, Seg};

pub const BOOK: &str = "gutgap";
pub const INTRA: &[&str] = &["gutgap_open_gap"];

const NOTE: &str = "[Declared readings] The book back-tests the rule on E-mini S&P 1-minute bars, 23 Feb 2004 - 20 Feb 2009: 1,234 trades, net $27,755, profit factor 1.19, 40.68% winners (PDF p.114). Those figures are for ES and are not reproduced on SPY / NIFTY FUT1 minutes (labelled adaptation, R4 #476; the author does not adopt the rule himself, R4 #477 illustration). Five choices, one per item. (1) Direction: the parameter list does not say; read as a fade of the gap from the book's value-area discussion (PDF p.111): long after a gap down, short after a gap up (follow=1 takes the gap direction). (2) The gap is the first minute's open less the prior session's last close; a zero gap trades nothing, and the threshold N is 0 (the book's best, N=1 point also tested; gap_pct sets a percentage). (3) \"After the first minute\": entry at the close of the first minute. (4) The 4 ES point stop becomes 0.35% of the entry (4 points on an index near 1,150, the test period), and \"0.75% of contract net value\" is read as 0.75% of the entry price. (5) The trail gives back 50% of the best open profit once triggered, and is never looser than the initial stop; no costs are stated or applied.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "gutgap_open_gap", name: "Gutmann simple opening gap strategy: fade the gap after the first minute, 0.35% stop, 0.75% / 50% trailing stop, out at the close", group: "Gutmann The Very Latest E-Mini Trading · opening gap",
        session: 0, dir: "Both", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"An opening gap trade is made if the day's open is N number of points above or below the previous day's close\" (PDF p.109)",
            "E|\"A position is taken after the first minute of the session\" (read as a fade of the gap: long after a gap down, short after a gap up)",
            "X|\"Stop loss is 4 ES points\"; trailing stop \"initiated when the trade is profitable by ... 0.75% ... and closes when 50% of total profits are retraced\"; \"Any open positions are closed at the end of the day's stock market session (4:00pm Eastern)\""],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "gutgap_open_gap").then_some(("gutgap_open_gap", "Gutmann opening gap strategy", "The Very Latest E-Mini Trading"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == "gutgap_open_gap").then(|| vec![pd("gap_pct", "Smallest gap traded, % of the prior close (0: any non-zero gap; the book's N = 0) [labelled]", 0., 0., 2., 0.05),
        pd("stop_pct", "Initial stop, % of the entry (0.35: the book's 4 ES points near 1,150) [labelled]", 0.35, 0.05, 3., 0.05),
        pd("trail_pct", "Profit that arms the trailing stop, % of the entry (0.75, the book)", 0.75, 0.1, 3., 0.05),
        pd("retrace_pct", "Share of the best open profit given back that exits (50, the book)", 50., 10., 90., 5.),
        pd("follow", "0 = fade the gap (read from the book); 1 = take the gap direction [labelled option]", 0., 0., 1., 1.)])
}

#[derive(Clone, Copy, Debug)]
struct Pos { d: f64, ei: usize, ep: f64, stop: f64, hw: f64, amb: bool }
#[derive(Clone)]
struct W { trail: f64, retr: f64, pos: Option<Pos>, done: Vec<(Pos, f64, &'static str)> }

fn reach(g: &Seg, lv: f64, up: bool) -> Option<f64> {
    if !lv.is_finite() { return None; }
    if if up { g.a >= lv } else { g.a <= lv } { return Some(if g.gap { g.b } else { g.a }); }
    (if up { g.b >= lv } else { g.b <= lv }).then(|| if g.gap { g.b } else { lv })
}

/// The effective stop: the initial stop, or the trailing level once the profit trigger was reached (never looser than the initial stop).
fn level(q: &Pos, s: &W) -> (f64, &'static str) {
    let fav = (q.hw - q.ep) * q.d;
    if fav / q.ep * 100.0 >= s.trail {
        let tl = q.ep + q.d * fav * s.retr / 100.0;
        if if q.d > 0.0 { tl > q.stop } else { tl < q.stop } { return (tl, "trail"); }
    }
    (q.stop, "stop")
}

fn walk(s: &mut W, segs: &[Seg], i: usize) -> Vec<Ev> {
    let _ = i;
    let mut ev = vec![];
    for g in segs {
        let Some(mut q) = s.pos else { break };
        let d = q.d;
        q.hw = if d > 0.0 { q.hw.max(g.a) } else { q.hw.min(g.a) };
        let (lv, why) = level(&q, s);
        if let Some(px) = reach(g, lv, d < 0.0) {
            s.done.push((q, px, why));
            s.pos = None;
            ev.push(Ev { k: 1, px, up: d < 0.0 });
            break;
        }
        q.hw = if d > 0.0 { q.hw.max(g.b) } else { q.hw.min(g.b) };
        s.pos = Some(q);
    }
    ev
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != "gutgap_open_gap" || to >= x.c.len() || from > to { return None; }
    if x.minutes.is_none() { return Some(vec![]); }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (gap_pct, stop_pct, trail, retr, follow) = (g("gap_pct"), g("stop_pct"), g("trail_pct"), g("retrace_pct"), g("follow") >= 0.5);
    let mut out = vec![];
    for i in from.max(1)..=to {
        let (Some(m), Some(pm)) = (crate::intraday_w2b::day(x, i), crate::intraday_w2b::day(x, i - 1)) else { continue };
        if m.len() < 2 || pm.is_empty() { continue; }
        let pc = pm[pm.len() - 1].c;
        let gap = m[0].o - pc;
        if gap == 0.0 || gap.abs() < gap_pct / 100.0 * pc { continue; }
        let d = (if gap > 0.0 { 1.0 } else { -1.0 }) * (if follow { 1.0 } else { -1.0 });
        let ep = m[0].c;
        let s = W { trail, retr, pos: Some(Pos { d, ei: i, ep, stop: ep * (1.0 - d * stop_pct / 100.0), hw: ep, amb: false }), done: vec![] };
        let (amb, mut s) = ep6::walk_minutes(&m[1..], ep, s, &|st: &mut W, sg: &[Seg]| walk(st, sg, i));
        let note = |z: &mut Trade, amb: bool| if amb { z.reason.push_str(super::as51ts::AMB); };
        for (q, px, why) in std::mem::take(&mut s.done) { let mut z = day_trade(q.d, q.ei, q.ep, i, px, why, "close", false); note(&mut z, amb || q.amb); out.push(z); }
        if let Some(q) = s.pos { let mut z = day_trade(q.d, q.ei, q.ep, i, m[m.len() - 1].c, "square-off", "close", false); note(&mut z, amb || q.amb); out.push(z); }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    type B = (f64, f64, f64, f64);

    /// Two SPY days: 2020-01-07 (the pivot day) and 2020-01-08, minutes one per minute from 09:30.
    fn ctx(prev: &[B], day: &[B]) -> (Ctx<'static>, &'static [Row]) {
        let mk = |d: &str| Row { ticker: "SPY".into(), date: d.into(), open: 100.0, high: 101.0, low: 99.0, close: 100.0, volume: None };
        let rows: &'static [Row] = Box::leak(vec![mk("2020-01-07"), mk("2020-01-08")].into_boxed_slice());
        let mut x = Ctx::new(rows, rows, &[]);
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("gsorb{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
        std::fs::create_dir_all(&dir).unwrap();
        let head = "Date,Time,Open,High,Low,Close\n";
        let (mut body, mut idx) = (String::from(head), String::from("Date,offset,bytes\n"));
        for (d, bars) in [("2020-01-07", prev), ("2020-01-08", day)] {
            let a = body.len();
            for (k, b) in bars.iter().enumerate() { let m = 570 + k; body.push_str(&format!("{d},{:02}:{:02},{},{},{},{}\n", m / 60, m % 60, b.0, b.1, b.2, b.3)); }
            idx.push_str(&format!("{d},{a},{}\n", body.len() - a));
        }
        std::fs::write(dir.join("T.m1idx.csv"), idx).unwrap();
        std::fs::write(dir.join("T.m1.csv"), &body).unwrap();
        x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(dir.to_str().unwrap(), "T").unwrap())));
        (x, rows)
    }
    fn is(z: &Trade, d: f64, ep: f64, xp: f64, why: &str) { assert!(z.dir == d && (z.legs[0].px - ep).abs() < 1e-9 && (z.exit_px - xp).abs() < 1e-9 && z.reason == why, "{z:?}"); }
    /// Prior session closes 100; the test day's first minute opens 101 (a 1% gap up) and closes 101.0, then the given minutes.
    fn one(after: &[B], kv: &[(&str, f64)]) -> Vec<Trade> {
        let mut day: Vec<B> = vec![(101.0, 101.2, 100.8, 101.0)];
        day.extend_from_slice(after);
        let (x, _r) = ctx(&[(100.0, 100.0, 100.0, 100.0)], &day);
        let p: Params = kv.iter().map(|&(k, v)| (k.to_string(), v)).collect();
        run("gutgap_open_gap", &x, 1, 1, &p).unwrap()
    }

    /// The gap up is faded: short at the first minute's close; a fall to 100.0 (about 1% in profit) arms the trail, 50% of the profit is given back at 100.5.
    #[test]
    fn fade_then_trailing_exit() {
        let t = one(&[(101.0, 101.0, 100.0, 100.1), (100.1, 100.7, 100.1, 100.6)], &[]);
        assert_eq!(t.len(), 1, "{t:?}");
        is(&t[0], -1.0, 101.0, 100.5, "trail");
    }
    /// The initial stop is 0.35% of the entry (101.3535).
    #[test]
    fn initial_stop_and_square_off() {
        is(&one(&[(101.0, 101.5, 101.0, 101.4)], &[])[0], -1.0, 101.0, 101.3535, "stop");
        is(&one(&[(101.0, 101.1, 100.9, 100.95)], &[])[0], -1.0, 101.0, 100.95, "square-off");
    }
    /// follow=1 takes the gap direction; a zero gap, or a gap under gap_pct, trades nothing.
    #[test]
    fn follow_option_and_gap_threshold() {
        is(&one(&[(101.0, 101.1, 100.9, 101.05)], &[("follow", 1.0)])[0], 1.0, 101.0, 101.05, "square-off");
        assert!(one(&[(101.0, 101.1, 100.9, 101.05)], &[("gap_pct", 2.0)]).is_empty());
        let (x, _r) = ctx(&[(100.0, 100.0, 100.0, 100.0)], &[(100.0, 100.2, 99.9, 100.1), (100.1, 100.2, 100.0, 100.1)]);
        assert!(run("gutgap_open_gap", &x, 1, 1, &Params::new()).unwrap().is_empty());
    }

    /// K1_GG_OUT=<csv> VAULT_US=.. VAULT_IDX=.. VAULT_M1_DIR=.. cargo test --release k1_gutgap_dump -- --ignored; then
    /// authors/titles-1030/K1w/cmp_ref.py k1_gutgap_ref. Every trade of the rule (default and two labelled options) on the minute tickers.
    #[test]
    #[ignore]
    fn k1_gutgap_dump() {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K1_GG_OUT").unwrap()).unwrap());
        for (file, t) in [("VAULT_US", "SPY"), ("VAULT_US", "SPX"), ("VAULT_IDX", "NIFTY 50"), ("VAULT_IDX", "NIFTYBANK")] {
            let rows = crate::load_csv(&std::env::var(file).unwrap()).unwrap().remove(t).unwrap();
            let mut x = Ctx::new(&rows, &rows, &[]);
            x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(&std::env::var("VAULT_M1_DIR").unwrap(), t).unwrap())));
            let from = rows.partition_point(|r| r.date.as_str() < x.minutes.unwrap().first());
            for (id, kv) in [("gutgap_open_gap", ""), ("gutgap_open_gap", "follow=1"), ("gutgap_open_gap", "gap_pct=0.2")] {
                let mut p = Params::new();
                if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
                for z in run(id, &x, from, rows.len() - 1, &p).unwrap() {
                    writeln!(f, "{id}{}{kv},{t},{},{},{},{},{},\"{}\",{}", if kv.is_empty() { "" } else { "|" }, z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap();
                }
            }
        }
    }
}
