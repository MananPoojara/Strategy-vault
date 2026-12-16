//! Lane K1 (16 Dec 2026, D012456): Graifer & Schumacher, "Techniques of Tape Reading" (McGraw-Hill 2004), open-high / open-low break setups,
//! ch.12 pp.131-132 (PDF 150) and Example 9 (PDF 202). Book id `gsorb`. One rule, a day trade on the vault's 1-minute files: the break of the opening
//! range, stop at the opposite edge of the range, 1:1 target (scalper version), out at the session's last minute close.
//! Independent reference: authors/titles-1030/K1w/k1_gsorb_ref.py (written from the pages, not from this file).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, Bar1};
use crate::intraday_ep6::{self as ep6, Ev, Seg};

pub const BOOK: &str = "gsorb";
pub const INTRA: &[&str] = &["gsorb_open_break"];

const NOTE: &str = "[Declared readings] The book prints worked examples (Examples 9-11, 20, 26, 29, 30 on single Nasdaq stocks) and no performance table; nothing is shown as reported performance. Four counted choices: (1) the opening range is the first 5 minutes of the session (the book gives no minutes; a break counts until minute 20, from \"setups for the first 15-20 minutes\"); (2) the \"25 cents or less\" width cap, a stock amount, is scaled to 0.8% of the session's first open (about 25 cents on a $30 stock) and SPY / NIFTY FUT1 minutes replace the Nasdaq stocks, a labelled adaptation (R4 #476); (3) target: the scalper's 1:1 reward/risk on the whole position (target_r=2 gives the 2:1 alternative; the holders' partial scale-out is not coded); (4) a position that reaches neither stop nor target is closed at the session's last minute. Plus engine conventions (#404), not counted: a break is a trade one tick beyond the range edge, the first side broken is taken, one trade a day. The Level-2 / NDX filters of the 10-step algorithm are discretionary and omitted.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "gsorb_open_break", name: "Graifer-Schumacher open-high / open-low break: trade the break of the opening range, stop at its far edge, 1:1 target", group: "Graifer & Schumacher Techniques of Tape Reading · open-break setup",
        session: 0, dir: "Both", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"we want the stock to move within the range, not more than 25 cents. These are setups for the first 15-20 minutes of the trading day\" (PDF 150; Example 9, PDF 202)",
            "E|\"If the stock breaks the high of the range, we go long ... If the stock breaks the low of the range, we go short\": buy one tick over the opening-range high, sell one tick under its low (the first break wins)",
            "X|\"with the stop at the low of the range\" (short: the high); \"Scalpers look for a 1:1 ... ratio of reward to risk\" (2:1 option); closed at the session's last minute if neither is reached"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "gsorb_open_break").then_some(("gsorb_open_break", "Graifer-Schumacher open-break setup", "Techniques of Tape Reading"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == "gsorb_open_break").then(|| vec![pd("or_min", "Opening range, minutes from the open (5) [labelled]", 5., 1., 15., 1.),
        pd("valid_min", "A break counts until this minute of the session (20)", 20., 6., 60., 1.),
        pd("cap_pct", "Widest range traded, % of the first open (0.8: the book's 25 cents on a $30 stock) [labelled]", 0.8, 0.1, 3., 0.1),
        pd("target_r", "Target as a multiple of the risk (1 = scalper; 2 = the 2:1 alternative)", 1., 0.5, 4., 0.5)])
}

#[derive(Clone, Copy, Debug)]
struct Pos { d: f64, ei: usize, ep: f64, stop: f64, tgt: f64, amb: bool }
#[derive(Clone)]
struct W { lv: [f64; 2], stop: [f64; 2], r: f64, pos: Option<Pos>, done: Vec<(Pos, f64, &'static str)> }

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
                let d = q.d;
                let hit = reach(&g, q.stop, d < 0.0).map(|px| ("stop", px, d < 0.0)).or_else(|| reach(&g, q.tgt, d > 0.0).map(|px| ("target", px, d > 0.0)));
                let Some((why, px, up)) = hit else { break };
                s.done.push((q, px, why));
                s.pos = None;
                ev.push(Ev { k: 1, px, up });
                g = Seg { a: px, b: g.b, gap: false };
                continue;
            }
            let Some((k, px)) = (0..2).find_map(|k| reach(&g, s.lv[k], k == 0).map(|px| (k, px))) else { break };
            let d = if k == 0 { 1.0 } else { -1.0 };
            let stop = s.stop[k];
            s.pos = Some(Pos { d, ei: i, ep: px, stop, tgt: px + d * s.r * (px - stop).abs(), amb: false });
            s.lv = [f64::NAN; 2];
            ev.push(Ev { k: 0, px, up: d > 0.0 });
            g = Seg { a: px, b: g.b, gap: false };
        }
    }
    ev
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != "gsorb_open_break" || to >= x.c.len() || from > to { return None; }
    if x.minutes.is_none() { return Some(vec![]); }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (or_min, valid, cap, r) = (g("or_min").round() as u16, g("valid_min").round() as u16, g("cap_pct"), g("target_r"));
    let tick = x.market_tick();
    let mut out = vec![];
    for i in from..=to {
        let Some(m) = crate::intraday_w2b::day(x, i) else { continue };
        let open = crate::intraday::session_open(&x.r[i].ticker, &x.r[i].date);
        let (orm, after): (Vec<&Bar1>, Vec<&Bar1>) = m.iter().filter(|z| z.m >= open).partition(|z| z.m < open + or_min);
        let (win, rest): (Vec<Bar1>, Vec<Bar1>) = { let (a, b): (Vec<&Bar1>, Vec<&Bar1>) = after.iter().partition(|z| z.m < open + valid); (a.into_iter().copied().collect(), b.into_iter().copied().collect()) };
        if orm.is_empty() || win.is_empty() { continue; }
        let (hh, ll) = (orm.iter().map(|z| z.h).fold(f64::MIN, f64::max), orm.iter().map(|z| z.l).fold(f64::MAX, f64::min));
        if hh - ll > cap / 100.0 * orm[0].o { continue; }
        let s = W { lv: [hh + tick, ll - tick], stop: [ll, hh], r, pos: None, done: vec![] };
        let (a1, s) = ep6::walk_minutes(&win, orm[orm.len() - 1].c, s, &|st: &mut W, sg: &[Seg]| walk(st, sg, i));
        let (a2, mut s) = if rest.is_empty() { (false, s) } else { let mut s = s; s.lv = [f64::NAN; 2]; ep6::walk_minutes(&rest, win[win.len() - 1].c, s, &|st: &mut W, sg: &[Seg]| walk(st, sg, i)) };
        let amb = a1 || a2;
        let note = |z: &mut Trade, amb: bool| if amb { z.reason.push_str(super::as51ts::AMB); };
        for (q, px, why) in std::mem::take(&mut s.done) { let mut z = day_trade(q.d, q.ei, q.ep, i, px, why, "stop", false); note(&mut z, amb || q.amb); out.push(z); }
        let last = m.iter().filter(|z| z.m >= open).last().map(|z| z.c).unwrap_or(f64::NAN);
        if let Some(q) = s.pos { let mut z = day_trade(q.d, q.ei, q.ep, i, last, "square-off", "stop", false); note(&mut z, amb || q.amb); out.push(z); }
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
    /// Five range minutes 99.9-100.2 (open 100.0), then the given minutes (minute 5 on); the pivot-day rows only give the second daily row.
    fn one(after: &[B], kv: &[(&str, f64)]) -> Vec<Trade> {
        let mut day: Vec<B> = vec![(100.0, 100.1, 99.9, 100.0), (100.0, 100.2, 100.0, 100.1), (100.1, 100.1, 99.95, 100.0), (100.0, 100.1, 100.0, 100.05), (100.05, 100.1, 100.0, 100.0)];
        day.extend_from_slice(after);
        let (x, _r) = ctx(&[(100.0, 100.0, 100.0, 100.0)], &day);
        let p: Params = kv.iter().map(|&(k, v)| (k.to_string(), v)).collect();
        run("gsorb_open_break", &x, 1, 1, &p).unwrap()
    }

    /// Range 99.9-100.2: the break up buys 100.21 with the stop at 99.9 (risk 0.31): the 1:1 target is 100.52, hit in the next minute.
    #[test]
    fn long_break_one_to_one_target() {
        let t = one(&[(100.1, 100.3, 100.1, 100.25), (100.25, 100.6, 100.2, 100.55), (100.5, 100.5, 100.4, 100.45)], &[]);
        assert_eq!(t.len(), 1, "{t:?}");
        is(&t[0], 1.0, 100.21, 100.52, "target");
        is(&one(&[(100.1, 100.3, 100.1, 100.25), (100.25, 100.6, 100.2, 100.55), (100.5, 100.5, 100.4, 100.45)], &[("target_r", 2.0)])[0], 1.0, 100.21, 100.45, "square-off");
    }
    /// A break up and a fall back to the range low: stopped at 99.9 exactly, no second trade.
    #[test]
    fn stopped_at_the_far_edge_once() {
        let t = one(&[(100.1, 100.3, 100.1, 100.25), (100.25, 100.25, 99.5, 99.6), (99.6, 100.5, 99.4, 100.4)], &[]);
        assert_eq!(t.len(), 1, "{t:?}");
        is(&t[0], 1.0, 100.21, 99.9, "stop");
    }
    /// Break down: sell one tick under the low (99.89), stop 100.2 (risk 0.31), target 99.58; a gap down through it fills at the open.
    #[test]
    fn short_break_and_gap_fill() {
        let t = one(&[(100.0, 100.0, 99.8, 99.85), (99.85, 99.9, 99.5, 99.6)], &[]);
        is(&t[0], -1.0, 99.89, 99.58, "target");
        let g = one(&[(99.8, 99.8, 99.7, 99.75), (99.75, 99.8, 99.2, 99.4)], &[]);
        is(&g[0], -1.0, 99.8, 99.4, "target");
    }
    /// A break after minute 20 does not count, and a range wider than 0.8% is not traded.
    #[test]
    fn late_break_and_wide_range_are_skipped() {
        let mut after: Vec<B> = (0..15).map(|_| (100.0, 100.1, 100.0, 100.05)).collect();
        after.push((100.1, 100.6, 100.1, 100.5));
        assert!(one(&after, &[]).is_empty());
        assert!(one(&[(100.1, 100.3, 100.1, 100.25)], &[("cap_pct", 0.1)]).is_empty());
    }

    /// K1_GS_OUT=<csv> VAULT_US=.. VAULT_IDX=.. VAULT_M1_DIR=.. cargo test --release k1_gsorb_dump -- --ignored; then
    /// authors/titles-1030/K1w/cmp_ref.py k1_gsorb_ref. Every trade of the rule (default and two labelled options) on the minute tickers.
    #[test]
    #[ignore]
    fn k1_gsorb_dump() {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K1_GS_OUT").unwrap()).unwrap());
        for (file, t) in [("VAULT_US", "SPY"), ("VAULT_US", "SPX"), ("VAULT_IDX", "NIFTY 50"), ("VAULT_IDX", "NIFTYBANK")] {
            let rows = crate::load_csv(&std::env::var(file).unwrap()).unwrap().remove(t).unwrap();
            let mut x = Ctx::new(&rows, &rows, &[]);
            x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(&std::env::var("VAULT_M1_DIR").unwrap(), t).unwrap())));
            let from = rows.partition_point(|r| r.date.as_str() < x.minutes.unwrap().first());
            for (id, kv) in [("gsorb_open_break", ""), ("gsorb_open_break", "target_r=2"), ("gsorb_open_break", "or_min=15")] {
                let mut p = Params::new();
                if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
                for z in run(id, &x, from, rows.len() - 1, &p).unwrap() {
                    writeln!(f, "{id}{}{kv},{t},{},{},{},{},{},\"{}\",{}", if kv.is_empty() { "" } else { "|" }, z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap();
                }
            }
        }
    }
}
