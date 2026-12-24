//! Lane K4 (17 Dec 2026, D050959; lead orders R4 #483 / 01:13): Jesse Thompson (ed.), "Trading in the Zone 405" (Trend Dynamics 2002, LABs newsletters 1999-2002),
//! the two-close reversal ORB, book pp.158-160 (pdf pp.17-19, 21, 39, 77). Book id `tdzit`. A day trade on the vault's 1-minute files, 10%-of-session bars
//! (SPY 39 minutes, NIFTY 37), a labelled adaptation of the S&P futures. Independent reference authors/catalog-1214/k4/tdzit_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, Bar1};
use crate::intraday_ep6::{self as ep6, Ev, Seg};

pub const BOOK: &str = "tdzit";
/// Coded minute rules (admitted through intraday_ep::K1_RUD).
pub const INTRA: &[&str] = &["tdzit_two_close_orb"];

const NOTE: &str = "[4 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The book prints (pdf pp.17-18) the rules for shorts on 10% bars: 'Absolute Rule 1. I want to see an initial 10% opening bar where the gain from the previous daily close to the close of that 1st 10% bar exceeds the actual range of the first 10% bar. Absolute Rule 2. Enter after the first close on any 10% bar that closes below the previous two 10% closes. Conditional Rule 3. The highest-quality entries are those governed by two conditions' (two higher closes before the opening bar; the first bar closing in the upper quadrant of its range). Stop: 'above the high of the day' (p.18); profit: 'a quick profit equal to or greater than my original risk' (p.39, 1x non-trend liquidation, p.77); 'If the intraday entries do not work to offset the risk, scratch them in a day or two' (p.21). The book reports live trades (21 Apr and 19 Jul 1999), no statistics. Unstated: (1) the whole position is closed at 1x the initial risk (entry to the stop), the remainder management being discretionary in the book; (2) a trade that reaches neither the stop nor the target is closed at the session's last minute close (the book's one to two days is cut to the same session); (3) the daily-context filter and Conditional Rule 3 are omitted; [R4 #723] the book prints the rules for shorts only, so the card is short only, and side = 0 adds the long mirror image (a fall from the previous close beyond the first bar's range, then the first 10% bar closing above the previous two 10% closes, stop at the low of the day); (4) the entry fills at the close of the signal bar and the stop is the extreme of the day's minutes up to that close; stop before target when one minute touches both (the vault's walk order). A 10% bar is a tenth of the session (SPY 9:30-16:00 = 39 minutes, NIFTY 37). 10% bar length (REV-1217b): the book prints the bar as a tenth of the session ('initial 10% opening bar', pdf p.17), so the percentage is printed; only its conversion to whole minutes (a tenth of the regular session, 39 minutes on SPY, 37 on NIFTY, rounded) is ours, declared as part of the #340 adaptation. Adaptation: SPY / NIFTY minute bars stand for the S&P futures of the book (R4 #340, #476).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "tdzit_two_close_orb", name: "Two-close reversal ORB on 10% bars: fade a gap-driven opening bar, enter after the first bar closing beyond the previous two closes, stop at the day's extreme, 1x risk target", group: "Trading in the Zone 405 · two-close reversal ORB",
        session: 0, dir: "Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"an initial 10% opening bar where the gain from the previous daily close to the close of that 1st 10% bar exceeds the actual range of the first 10% bar\" (Absolute Rule 1, pdf p.17)",
            "E|\"Enter after the first close on any 10% bar that closes below the previous two 10% closes\" (Absolute Rule 2, p.17); short only (the long mirror is the option side = 0)",
            "X|stop \"above the high of the day\" (p.18); profit \"equal to or greater than my original risk\" (p.39); scratch if it does not work (p.21)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "tdzit_two_close_orb").then_some(("tdzit_two_close_orb", "Two-close reversal ORB", "Trading in the Zone 405"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == "tdzit_two_close_orb").then(|| vec![pd("target_r", "Target as a multiple of the initial risk (1 = the book's 1x non-trend liquidation)", 1., 0.5, 4., 0.5),
        pd("side", "1 = short only (the printed rules); 0 = also the long mirror image", 1., 0., 1., 1.)])
}

#[derive(Clone, Copy, Debug)]
struct Pos { d: f64, ei: usize, ep: f64, stop: f64, tgt: f64, amb: bool }
#[derive(Clone, Default)]
struct W { pos: Option<Pos>, done: Vec<(Pos, f64, &'static str, (u16, crate::intraday_ep::Fill))> }

fn reach(g: &Seg, lv: f64, up: bool) -> Option<f64> {
    if !lv.is_finite() { return None; }
    if if up { g.a >= lv } else { g.a <= lv } { return Some(if g.gap { g.b } else { g.a }); }
    (if up { g.b >= lv } else { g.b <= lv }).then(|| if g.gap { g.b } else { lv })
}

fn walk(s: &mut W, segs: &[Seg], _i: usize) -> Vec<Ev> {
    let mut ev = vec![];
    for g in segs {
        let mut g = *g;
        loop {
            let Some(q) = s.pos else { break };
            let d = q.d;
            let hit = reach(&g, q.stop, d < 0.0).map(|px| ("stop", px, d < 0.0)).or_else(|| reach(&g, q.tgt, d > 0.0).map(|px| ("target", px, d > 0.0)));
            let Some((why, px, up)) = hit else { break };
            s.done.push((q, px, why, ep6::at(px)));
            s.pos = None;
            ev.push(Ev { k: 1, px, up });
            g = Seg { a: px, b: g.b, gap: false };
        }
    }
    ev
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != "tdzit_two_close_orb" || to >= x.c.len() || from > to { return None; }
    if x.minutes.is_none() { return Some(vec![]); }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (r, short_only) = (g("target_r"), g("side") >= 0.5);
    let mut out = vec![];
    for i in from.max(1)..=to {
        let Some(m) = crate::intraday_w2b::day(x, i) else { continue };
        let open = crate::intraday::session_open(&x.r[i].ticker, &x.r[i].date);
        let n = (crate::intraday_ep::session_close(&x.r[i].ticker) - open) / 10;
        let day: Vec<Bar1> = m.iter().filter(|z| z.m >= open).copied().collect();
        if day.is_empty() || n == 0 { continue; }
        // 10% bars: bucket k = minutes [open + k n, open + (k + 1) n)
        let bucket = |z: &Bar1| ((z.m - open) / n) as usize;
        let nb = bucket(&day[day.len() - 1]) + 1;
        let last_of = |k: usize| day.iter().rposition(|z| bucket(z) == k);
        let Some(l0) = last_of(0) else { continue };
        let (h0, lo0) = (day[..=l0].iter().map(|z| z.h).fold(f64::MIN, f64::max), day[..=l0].iter().map(|z| z.l).fold(f64::MAX, f64::min));
        let c0 = day[l0].c;
        let pc = x.c[i - 1];
        let up_gap = c0 - pc > h0 - lo0;
        let dn_gap = pc - c0 > h0 - lo0;
        if !up_gap && !(dn_gap && !short_only) { continue; }
        let mut closes = vec![c0];
        let mut entry: Option<(usize, f64, f64)> = None;
        for k in 1..nb {
            let Some(last) = last_of(k) else { continue };
            let ck = day[last].c;
            if closes.len() >= 2 {
                let (p1, p2) = (closes[closes.len() - 1], closes[closes.len() - 2]);
                if up_gap && ck < p1 && ck < p2 { entry = Some((last, ck, day[..=last].iter().map(|z| z.h).fold(f64::MIN, f64::max))); }
                if dn_gap && ck > p1 && ck > p2 { entry = Some((last, ck, day[..=last].iter().map(|z| z.l).fold(f64::MAX, f64::min))); }
            }
            closes.push(ck);
            if entry.is_some() { break; }
        }
        let Some((last, ep, ext)) = entry else { continue };
        let rest: Vec<Bar1> = day[last + 1..].to_vec();
        if rest.is_empty() || (ext - ep).abs() <= 0.0 { continue; }
        let d = if up_gap { -1.0 } else { 1.0 };
        let q = Pos { d, ei: i, ep, stop: ext, tgt: ep + d * r * (ext - ep).abs(), amb: false };
        let e_at = (day[last].m, crate::intraday_ep::Fill::Close);
        let (amb, mut s) = ep6::walk_minutes(&rest, ep, W { pos: Some(q), done: vec![] }, &|st: &mut W, sg: &[Seg]| walk(st, sg, i));
        let note = |z: &mut Trade, amb: bool| if amb { z.reason.push_str(super::as51ts::AMB); };
        for (q, px, why, x_at) in std::mem::take(&mut s.done) { let mut z = day_trade(q.d, q.ei, q.ep, i, px, why, "close", false); note(&mut z, amb || q.amb); out.push(crate::intraday::filled(&x.r[i].ticker, z, e_at, x_at)); }
        if let Some(q) = s.pos { let mut z = day_trade(q.d, q.ei, q.ep, i, rest[rest.len() - 1].c, "square-off", "close", false); note(&mut z, amb || q.amb); out.push(crate::intraday::filled(&x.r[i].ticker, z, e_at, (rest[rest.len() - 1].m, crate::intraday_ep::Fill::Close))); }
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
        let dir = std::env::temp_dir().join(format!("tdzit{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
        std::fs::create_dir_all(&dir).unwrap();
        let mut body = String::from("Date,Time,Open,High,Low,Close\n");
        for (k, b) in bars.iter().enumerate() { let m = 570 + k; body.push_str(&format!("{day},{:02}:{:02},{},{},{},{}\n", m / 60, m % 60, b.0, b.1, b.2, b.3)); }
        let start = "Date,Time,Open,High,Low,Close\n".len();
        std::fs::write(dir.join("T.m1idx.csv"), format!("Date,offset,bytes\n{day},{start},{}\n", body.len() - start)).unwrap();
        std::fs::write(dir.join("T.m1.csv"), &body).unwrap();
        x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(dir.to_str().unwrap(), "T").unwrap())));
        (x, rows)
    }
    fn is(z: &Trade, d: f64, ep: f64, xp: f64, why: &str) { assert!(z.dir == d && (z.legs[0].px - ep).abs() < 1e-9 && (z.exit_px - xp).abs() < 1e-9 && z.reason == why, "{z:?}"); }
    type B = (f64, f64, f64, f64);
    /// Previous close 102. Bar 0 (39 minutes, 09:30-10:08) trades 104-105 and closes 105 (gain 3 > range 1); bar 1 closes 106 (high 106.5); bar 2 closes 104.5, below both
    /// previous closes: short at 104.5, stop at the day's high 106.5 (risk 2), target 102.5.
    fn day(after: &[B]) -> Vec<B> {
        let mut v: Vec<B> = vec![(104.5, 105.0, 104.0, 105.0); 39];
        v.extend(vec![(105.5, 106.5, 105.5, 106.0); 39]);
        v.extend(vec![(105.0, 105.2, 104.4, 104.5); 39]);
        v.extend_from_slice(after); v
    }
    #[test]
    fn short_after_the_second_close_reaches_the_one_r_target() {
        let (x, _r) = ctx(&day(&[(104.5, 104.6, 102.0, 102.2), (102.2, 102.3, 102.0, 102.1)]));
        let t = run("tdzit_two_close_orb", &x, 0, 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1, "{t:?}");
        is(&t[0], -1.0, 104.5, 102.5, "target");
    }
    #[test]
    fn stopped_at_the_day_high_and_squared_off_otherwise() {
        let (x, _r) = ctx(&day(&[(104.5, 107.0, 104.4, 106.8)]));
        is(&run("tdzit_two_close_orb", &x, 0, 1, &Params::new()).unwrap()[0], -1.0, 104.5, 106.5, "stop");
        let (x, _r) = ctx(&day(&[(104.5, 104.8, 104.0, 104.2)]));
        is(&run("tdzit_two_close_orb", &x, 0, 1, &Params::new()).unwrap()[0], -1.0, 104.5, 104.2, "square-off");
    }
    #[test]
    fn no_trade_when_the_opening_gain_does_not_exceed_its_range() {
        let mut v = day(&[(104.5, 104.6, 102.0, 102.2)]);
        for b in v.iter_mut().take(39) { *b = (101.0, 103.5, 101.0, 103.0); } // gain 1 < range 2.5
        let (x, _r) = ctx(&v);
        assert!(run("tdzit_two_close_orb", &x, 0, 1, &Params::new()).unwrap().is_empty());
    }

    /// K4_TDZ_OUT=<csv> VAULT_US=.. VAULT_IDX=.. VAULT_M1_DIR=.. cargo test --release k4_tdzit_dump -- --ignored; then authors/catalog-1214/k4/cmp_tdzit.py.
    #[test]
    #[ignore]
    fn k4_tdzit_dump() {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K4_TDZ_OUT").unwrap()).unwrap());
        for (file, t) in [("VAULT_US", "SPY"), ("VAULT_US", "SPX"), ("VAULT_IDX", "NIFTY 50"), ("VAULT_IDX", "NIFTYBANK")] {
            let rows = crate::load_csv(&std::env::var(file).unwrap()).unwrap().remove(t).unwrap();
            let mut x = Ctx::new(&rows, &rows, &[]);
            x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(&std::env::var("VAULT_M1_DIR").unwrap(), t).unwrap())));
            let from = rows.partition_point(|r| r.date.as_str() < x.minutes.unwrap().first());
            for (id, kv) in [("tdzit_two_close_orb", ""), ("tdzit_two_close_orb", "side=0"), ("tdzit_two_close_orb", "target_r=2")] {
                let mut p = Params::new();
                if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
                for z in run(id, &x, from, rows.len() - 1, &p).unwrap() {
                    writeln!(f, "{id}{}{kv},{t},{},{},{},{},{},\"{}\",{}", if kv.is_empty() { "" } else { "|" }, z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap();
                }
            }
        }
    }
}
