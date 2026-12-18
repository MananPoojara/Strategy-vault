//! Lane K1 (16 Dec 2026, D037780): Angell, "Sniper Trading" (Italian edition), the LSS breakout-pivot day-of-week system for the S&P 500, PDF pp.108-109, 113-114, 120, 122
//! (book pp.214-217, 224-227, 238-243). Book id `anglss`. A day trade on the vault's 1-minute files with daily filters: Monday and Friday buy at the LSS buy pivot
//! (2X - L), Wednesday sell at the sell pivot (2X - H), when the 5-day strength index, the 5-day oscillator and its 3-day change pass the book's rules;
//! initial stop 50% of the 5-day average range, trailing stop 65%, out at the close.
//! Independent reference: authors/titles-1030/K1w/k1_anglss_ref.py (written from the pages, not from this file).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;
use crate::intraday_ep6::{self as ep6, Ev, Seg};

pub const BOOK: &str = "anglss";
pub const INTRA: &[&str] = &["anglss_dow"];

const NOTE: &str = "[Declared readings] The book (Angell, Sniper Trading) tests the system on S&P 500 futures 1987-1998 (PDF pp.110-111); those figures are futures results and are not reproduced on SPY / NIFTY FUT1 minutes (labelled adaptation, R4 #476). Four counted choices: (1) \"some positive movement\" before the 65% trail: any trade beyond the entry arms it, the trail sits 65% of the 5-day average range behind the best price, and the stop never moves back below the 50% initial stop; (2) a gap through the pivot fills at the open; (3) the 5-day windows end at the prior completed day (all calculations are made \"after the close\"), the oscillator's 5-days-ago open is the open of the first day of that window, the optimised oscillator is the mean of the last three daily values, and the 3-day difference is today's optimised value less the one three days earlier; (4) the initial stop is measured from the entry price. Plus engine conventions (#404), not counted: one entry a day on Monday, Wednesday or Friday, none on Tuesday or Thursday, out at the session's last minute (the book's market-on-close). The book's optional filters (a big opening gap, under 45 minutes left, a range under 70% of the 5-day average) and the T-bond variant are not coded.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "anglss_dow", name: "Angell LSS breakout-pivot day-of-week system: Mon/Fri buy and Wed sell at the LSS pivot, 50% stop, 65% trail, out at the close", group: "Angell Sniper Trading · LSS day-of-week system",
        session: 0, dir: "Both", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"Di lunedi, comprare al pivot LSS breakout di acquisto soltanto al sussistere ...\": Monday buy needs the 5-day strength index between 65% and 94.5%, the 5-day oscillator above 50% and its 3-day difference above -10; Wednesday sell: strength above 53%, oscillator below 70%, difference above -10; Friday buy: strength below 83%, oscillator below 50%, difference above -40 (PDF p.122)",
            "E|buy stop at the LSS buy pivot (2 x (H + L + C)/3 - L of the prior day) on Monday and Friday, sell stop at the sell pivot (2 x (H + L + C)/3 - H) on Wednesday; no trading Tuesday and Thursday; one entry a day",
            "X|\"Lo stop iniziale che usiamo e il 50 per cento del range medio calcolato su cinque giorni\", then the stop trails at 65% of the 5-day average range; \"Le regole suggeriscono anche l'uscita alla chiusura\" (PDF p.109)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "anglss_dow").then_some(("anglss_dow", "Angell LSS day-of-week system", "Sniper Trading"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == "anglss_dow").then(|| vec![pd("stop_pct", "Initial stop, % of the 5-day average range (50, the book)", 50., 10., 150., 5.),
        pd("trail_pct", "Trailing stop distance behind the best price, % of the 5-day average range (65, the book)", 65., 10., 150., 5.)])
}

#[derive(Clone, Copy, Debug)]
struct Pos { d: f64, ei: usize, ep: f64, stop0: f64, trail: f64, hw: f64, amb: bool }
#[derive(Clone)]
struct W { lv: f64, d: f64, stop_d: f64, trail_d: f64, pos: Option<Pos>, done: Vec<(Pos, f64, &'static str)> }

fn reach(g: &Seg, lv: f64, up: bool) -> Option<f64> {
    if !lv.is_finite() { return None; }
    if if up { g.a >= lv } else { g.a <= lv } { return Some(if g.gap { g.b } else { g.a }); }
    (if up { g.b >= lv } else { g.b <= lv }).then(|| if g.gap { g.b } else { lv })
}

fn level(q: &Pos) -> (f64, &'static str) {
    let tl = q.hw - q.d * q.trail;
    if if q.d > 0.0 { tl > q.stop0 } else { tl < q.stop0 } { (tl, "trail") } else { (q.stop0, "stop") }
}

fn walk(s: &mut W, segs: &[Seg], i: usize) -> Vec<Ev> {
    let mut ev = vec![];
    for g in segs {
        let mut g = *g;
        loop {
            if let Some(mut q) = s.pos {
                let d = q.d;
                q.hw = if d > 0.0 { q.hw.max(g.a) } else { q.hw.min(g.a) };
                let (lv, why) = level(&q);
                if let Some(px) = reach(&g, lv, d < 0.0) {
                    s.done.push((q, px, why));
                    s.pos = None;
                    ev.push(Ev { k: 1, px, up: d < 0.0 });
                    break;
                }
                q.hw = if d > 0.0 { q.hw.max(g.b) } else { q.hw.min(g.b) };
                s.pos = Some(q);
                break;
            }
            if !s.lv.is_finite() { break; }
            let Some(px) = reach(&g, s.lv, s.d > 0.0) else { break };
            s.pos = Some(Pos { d: s.d, ei: i, ep: px, stop0: px - s.d * s.stop_d, trail: s.trail_d, hw: px, amb: false });
            s.lv = f64::NAN; // one entry a day
            ev.push(Ev { k: 0, px, up: s.d > 0.0 });
            g = Seg { a: px, b: g.b, gap: false };
        }
    }
    ev
}

/// (5-day strength %, optimised 5-day oscillator %, its 3-day change, 5-day average range) after the close of day j, and the day's pivot X.
fn lss(x: &Ctx, j: usize) -> Option<(f64, f64, f64, f64)> {
    if j < 9 { return None; }
    let raw = |k: usize| { let (hi, lo) = ((k - 4..=k).map(|z| x.h[z]).fold(f64::MIN, f64::max), (k - 4..=k).map(|z| x.l[z]).fold(f64::MAX, f64::min)); ((hi - x.o[k - 4]) + (x.c[k] - lo)) * 100.0 / ((hi - lo) * 2.0) };
    let opt = |k: usize| (raw(k) + raw(k - 1) + raw(k - 2)) / 3.0;
    let (hi, lo) = ((j - 4..=j).map(|z| x.h[z]).fold(f64::MIN, f64::max), (j - 4..=j).map(|z| x.l[z]).fold(f64::MAX, f64::min));
    if hi <= lo { return None; }
    let ar = (j - 4..=j).map(|z| x.h[z] - x.l[z]).sum::<f64>() / 5.0;
    Some(((x.c[j] - lo) * 100.0 / (hi - lo), opt(j), opt(j) - opt(j - 3), ar))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != "anglss_dow" || to >= x.c.len() || from > to { return None; }
    if x.minutes.is_none() { return Some(vec![]); }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (stop_pct, trail_pct) = (g("stop_pct") / 100.0, g("trail_pct") / 100.0);
    let mut out = vec![];
    for i in from.max(10)..=to {
        let d = match super::lwlts::dow(&x.r[i].date) { 1 | 5 => 1.0, 3 => -1.0, _ => continue };
        let j = i - 1;
        let Some((st, osc, diff, ar)) = lss(x, j) else { continue };
        let ok = match super::lwlts::dow(&x.r[i].date) {
            1 => (65.0..=94.5).contains(&st) && osc > 50.0 && diff > -10.0,
            3 => st > 53.0 && osc < 70.0 && diff > -10.0,
            _ => st < 83.0 && osc < 50.0 && diff > -40.0,
        };
        if !ok { continue; }
        let Some(m) = crate::intraday_w2b::day(x, i) else { continue };
        if m.is_empty() { continue; }
        let pv = (x.h[j] + x.l[j] + x.c[j]) / 3.0;
        let lv = if d > 0.0 { 2.0 * pv - x.l[j] } else { 2.0 * pv - x.h[j] };
        let s = W { lv, d, stop_d: stop_pct * ar, trail_d: trail_pct * ar, pos: None, done: vec![] };
        let (amb, mut s) = ep6::walk_minutes(&m, m[0].o, s, &|st: &mut W, sg: &[Seg]| walk(st, sg, i));
        let note = |z: &mut Trade, amb: bool| if amb { z.reason.push_str(super::as51ts::AMB); };
        for (q, px, why) in std::mem::take(&mut s.done) { let mut z = day_trade(q.d, q.ei, q.ep, i, px, why, "stop", false); note(&mut z, amb || q.amb); out.push(z); }
        if let Some(q) = s.pos { let mut z = day_trade(q.d, q.ei, q.ep, i, m[m.len() - 1].c, "square-off", "stop", false); note(&mut z, amb || q.amb); out.push(z); }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    type B = (f64, f64, f64, f64);

    /// Ten daily rows before the test day (open 100, high 102, low 98, close 99: 5-day strength 25%, oscillator 37.5, difference 0, average range 4),
    /// then the test day; only the test day has minutes.
    fn ctx(day_date: &str, day: &[B]) -> (Ctx<'static>, &'static [Row]) {
        let mk = |d: String, o: f64, h: f64, l: f64, c: f64| Row { ticker: "SPY".into(), date: d, open: o, high: h, low: l, close: c, volume: None };
        let mut v: Vec<Row> = (0..10).map(|k| mk(format!("2019-12-{:02}", 10 + k), 100.0, 102.0, 98.0, 99.0)).collect();
        v.push(mk(day_date.into(), 100.0, 103.0, 99.0, 100.5));
        let rows: &'static [Row] = Box::leak(v.into_boxed_slice());
        let mut x = Ctx::new(rows, rows, &[]);
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("anglss{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
        std::fs::create_dir_all(&dir).unwrap();
        let head = "Date,Time,Open,High,Low,Close\n";
        let mut body = String::from(head);
        for (k, b) in day.iter().enumerate() { let m = 570 + k; body.push_str(&format!("{day_date},{:02}:{:02},{},{},{},{}\n", m / 60, m % 60, b.0, b.1, b.2, b.3)); }
        std::fs::write(dir.join("T.m1idx.csv"), format!("Date,offset,bytes\n{day_date},{},{}\n", head.len(), body.len() - head.len())).unwrap();
        std::fs::write(dir.join("T.m1.csv"), &body).unwrap();
        x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(dir.to_str().unwrap(), "T").unwrap())));
        (x, rows)
    }
    fn is(z: &Trade, d: f64, ep: f64, xp: f64, why: &str) { assert!(z.dir == d && (z.legs[0].px - ep).abs() < 1e-9 && (z.exit_px - xp).abs() < 1e-9 && z.reason == why, "{z:?}"); }
    const BUY: f64 = 2.0 * (299.0 / 3.0) - 98.0; // the buy pivot 2X - L, X = (102 + 98 + 99) / 3
    fn one(date: &str, day: &[B]) -> Vec<Trade> { let (x, _r) = ctx(date, day); run("anglss_dow", &x, 10, 10, &Params::new()).unwrap() }

    /// A Friday: buy stop at the pivot 2X - L (101.333); the best price 103 puts the trailing stop at 103 - 0.65 x 4 = 100.4, which the fall to 100 takes out.
    #[test]
    fn friday_buy_then_trailing_stop() {
        let t = one("2020-01-10", &[(100.0, 100.5, 99.5, 100.0), (100.0, 101.5, 100.0, 101.4), (101.4, 103.0, 101.4, 102.9), (102.9, 102.9, 100.0, 100.5)]);
        assert_eq!(t.len(), 1, "{t:?}");
        is(&t[0], 1.0, BUY, 100.4, "trail");
    }
    /// The initial stop is 50% of the 5-day average range (2) below the entry; out at the close otherwise; no trade on Tuesday.
    #[test]
    fn initial_stop_square_off_and_tuesday() {
        is(&one("2020-01-10", &[(100.0, 100.5, 99.5, 100.0), (100.0, 101.5, 100.0, 101.4), (101.4, 101.4, 99.0, 99.2)])[0], 1.0, BUY, BUY - 2.0, "stop");
        is(&one("2020-01-10", &[(100.0, 100.5, 99.5, 100.0), (100.0, 101.5, 100.0, 101.4), (101.4, 101.6, 101.3, 101.5)])[0], 1.0, BUY, 101.5, "square-off");
        assert!(one("2020-01-07", &[(100.0, 100.5, 99.5, 100.0), (100.0, 101.5, 100.0, 101.4)]).is_empty());
    }
    /// A Friday gap through the pivot fills at the open; Wednesday's sell needs strength > 53%, which these rows (25%) do not have.
    #[test]
    fn gap_fills_at_the_open_and_wednesday_filter() {
        is(&one("2020-01-10", &[(101.6, 101.8, 101.5, 101.7), (101.7, 101.9, 101.6, 101.8)])[0], 1.0, 101.6, 101.8, "square-off");
        assert!(one("2020-01-08", &[(100.0, 100.5, 99.0, 99.2), (99.2, 99.3, 98.0, 98.1)]).is_empty());
    }

    /// K1_AN_OUT=<csv> VAULT_US=.. VAULT_IDX=.. VAULT_M1_DIR=.. cargo test --release k1_anglss_dump -- --ignored; then
    /// authors/titles-1030/K1w/cmp_ref.py k1_anglss_ref. Every trade of the rule (default and two labelled options) on the minute tickers.
    #[test]
    #[ignore]
    fn k1_anglss_dump() {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K1_AN_OUT").unwrap()).unwrap());
        for (file, t) in [("VAULT_US", "SPY"), ("VAULT_US", "SPX"), ("VAULT_IDX", "NIFTY 50"), ("VAULT_IDX", "NIFTYBANK")] {
            let rows = crate::load_csv(&std::env::var(file).unwrap()).unwrap().remove(t).unwrap();
            let mut x = Ctx::new(&rows, &rows, &[]);
            x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(&std::env::var("VAULT_M1_DIR").unwrap(), t).unwrap())));
            let from = rows.partition_point(|r| r.date.as_str() < x.minutes.unwrap().first());
            for (id, kv) in [("anglss_dow", ""), ("anglss_dow", "trail_pct=100"), ("anglss_dow", "stop_pct=75")] {
                let mut p = Params::new();
                if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
                for z in run(id, &x, from, rows.len() - 1, &p).unwrap() {
                    writeln!(f, "{id}{}{kv},{t},{},{},{},{},{},\"{}\",{}", if kv.is_empty() { "" } else { "|" }, z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap();
                }
            }
        }
    }
}
