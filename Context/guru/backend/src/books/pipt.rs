//! Lane K1 (17 Dec 2026, D044880 and D044879, one rule): Damon Elliott (Piptastic), "FTSE Evening Trader" pp.15-22 and "Your Friendly Guide to What Works & What Doesn't": a 5-minute
//! candle that breaks a daily pivot line, confirmed by a change of colour of the MACD(12,26,7) histogram, entered on the next candle, 10 points target, stop 15 points beyond the line (at most 25).
//! Book id `pipt`. The two books state the same rule; D044879 adds a previous-day high/low breakout (not coded here). The book's FTSE points are scaled to SPY by price
//! (points x open / 3800, the FTSE level of its March 2009 worked trades). Independent reference: authors/titles-1030/K1w/k1_pipt_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;
use crate::intraday_ep6::{self as ep6, Ev, Seg};

pub const BOOK: &str = "pipt";
pub const INTRA: &[&str] = &["pipt_pivot_macd"];

const NOTE: &str = "[Declared readings] The books print worked trades (16 and 17 March 2009) and the claim of 10 pips a night, no systematic test; nothing is shown as reported performance. Four counted choices: (1) the book's FTSE points (target 10, stop 15 beyond the line, at most 25) are scaled to SPY by price, points x (the day's open / 3800), 3800 being the FTSE level of the March 2009 trades (R4 #380 / #457); (2) the histogram colour change is the sign of MACD minus its 7-bar signal turning over on the break candle itself (the books do not say how close in time); (3) only the main lines PP, R1, R2, S1, S2 generate signals (the books reject counter-trend midpoint breaks, p.21), which also satisfies the direction rule of p.20; (4) a trade still open at the session's last bar is closed there (no end-of-session rule is given), and over a 25-point stop the 15-point money stop from entry is used (p.20). Plus engine conventions (#404), not counted: classic floor pivots from the previous session's high, low, close (P = (H+L+C)/3, R1 = 2P-L, S1 = 2P-H, R2 = P+(H-L), S2 = P-(H-L)); a break is a candle whose close is beyond the line with the previous close on the other side and more than half of its body beyond the line (the opened-and-closed-beyond case is included); MACD EMAs run over the previous session's 5-minute closes and today's, seeded with the first close; entry at the next candle's open, one position at a time, re-entry after an exit allowed; the whole regular session replaces the 17:00-21:00 UK evening session (labelled adaptation, R4 #472/#476).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "pipt_pivot_macd", name: "Piptastic pivot-line break with MACD(12,26,7) histogram colour change: 10-point target, 15-point stop behind the line", group: "Piptastic FTSE Evening Trader · pivot break",
        session: 0, dir: "Both", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|5-minute candles, MACD histogram 12 26 7, daily pivot lines plotted (p.15)",
            "E|\"If the histogram has changed from red to green or vice versa & you have a candle that has crossed & closed by more than 50% of its body, or, has opened & closed above/ behind the line then you can enter on the next candle\" (p.17); no trade against the direction of the market (p.20)",
            "X|\"aiming for 10pips a night\"; a technical stop of 15 pips behind the previous support / resistance line to a maximum of 25 pips (pp.20-22)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "pipt_pivot_macd").then_some(("pipt_pivot_macd", "Piptastic pivot break and MACD histogram", "FTSE Evening Trader"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == "pipt_pivot_macd").then(|| vec![pd("tgt", "Target, FTSE points (10)", 10., 5., 30., 1.),
        pd("stop", "Stop behind the line, FTSE points (15)", 15., 5., 30., 1.),
        pd("max_stop", "Largest stop from entry, FTSE points (25)", 25., 10., 50., 1.),
        pd("ref", "FTSE level the points refer to (3800) [labelled]", 3800., 1000., 8000., 100.)])
}

#[derive(Clone, Copy, Debug)]
struct Pos { d: f64, ep: f64, stop: f64, tgt: f64, amb: bool }
#[derive(Clone)]
struct W { pos: Option<Pos>, out: Vec<(Pos, f64, &'static str, bool)> }

fn reach(g: &Seg, lv: f64, up: bool) -> Option<f64> {
    if !lv.is_finite() { return None; }
    if if up { g.a >= lv } else { g.a <= lv } { return Some(if g.gap { g.b } else { g.a }); }
    (if up { g.b >= lv } else { g.b <= lv }).then(|| if g.gap { g.b } else { lv })
}

fn walk(s: &mut W, segs: &[Seg]) -> Vec<Ev> {
    let mut ev = vec![];
    for g in segs {
        if let Some(q) = s.pos {
            if let Some(px) = reach(g, q.stop, q.d < 0.0) { s.out.push((q, px, "stop", false)); s.pos = None; ev.push(Ev { k: 1, px, up: q.d < 0.0 }); continue; }
            if let Some(px) = reach(g, q.tgt, q.d > 0.0) { s.out.push((q, px, "target", false)); s.pos = None; ev.push(Ev { k: 2, px, up: q.d > 0.0 }); }
        }
    }
    ev
}

fn ema(v: &[f64], n: f64) -> Vec<f64> {
    let a = 2.0 / (n + 1.0);
    let mut o = Vec::with_capacity(v.len());
    for (k, &z) in v.iter().enumerate() { o.push(if k == 0 { z } else { o[k - 1] + a * (z - o[k - 1]) }); }
    o
}

fn trade(q: Pos, i: usize, px: f64, why: &str, amb: bool) -> Trade {
    let mut z = day_trade(q.d, i, q.ep, i, px, why, "open", false);
    if amb { z.reason.push_str(super::as51ts::AMB); }
    z
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != "pipt_pivot_macd" || to >= x.c.len() || from > to { return None; }
    if x.minutes.is_none() { return Some(vec![]); }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (tg, st, mx, rf) = (g("tgt"), g("stop"), g("max_stop"), g("ref"));
    let mut out = vec![];
    for i in from.max(1)..=to {
        let Some((_, _, m, v)) = crate::intraday_ep::day_bars(x, i, 5) else { continue };
        let Some(pm) = crate::intraday_w2b::day(x, i - 1).filter(|m| !m.is_empty()) else { continue };
        let Some((_, _, _, pv)) = crate::intraday_ep::day_bars(x, i - 1, 5) else { continue };
        let (ph, pl, pc) = (pm.iter().map(|b| b.h).fold(f64::MIN, f64::max), pm.iter().map(|b| b.l).fold(f64::MAX, f64::min), pm.last().unwrap().c);
        let pp = (ph + pl + pc) / 3.0;
        let lines = [pp - (ph - pl), 2.0 * pp - ph, pp, 2.0 * pp - pl, pp + (ph - pl)];
        let k = m[0].o / rf;
        let closes: Vec<f64> = pv.iter().chain(v.iter()).map(|b| b.c).collect();
        let (e12, e26) = (ema(&closes, 12.0), ema(&closes, 26.0));
        let macd: Vec<f64> = e12.iter().zip(&e26).map(|(a, b)| a - b).collect();
        let sig = ema(&macd, 7.0);
        let hist: Vec<f64> = macd.iter().zip(&sig).map(|(a, b)| a - b).collect();
        let off = pv.len();
        let mut s = W { pos: None, out: vec![] };
        let mut pend: Option<(f64, f64)> = None; // (direction, the broken line)
        let mut prev = v[0].o;
        for (j, b) in v.iter().enumerate() {
            let n0 = s.out.len();
            let start = if let Some((d, ln)) = pend.take() {
                let ep = m[b.a].o;
                let mut stop = ln - d * st * k;
                if (ep - stop) * d > mx * k { stop = ep - d * st * k; }
                s.pos = Some(Pos { d, ep, stop, tgt: ep + d * tg * k, amb: false });
                ep
            } else { prev };
            let (amb, w) = ep6::walk_minutes(&m[b.a..b.b], start, s.clone(), &|stt: &mut W, sg: &[Seg]| walk(stt, sg));
            s = w;
            if amb { if let Some(q) = s.pos.as_mut() { q.amb = true; } for o in s.out[n0..].iter_mut() { o.3 = true; } }
            prev = b.c;
            if j + 1 == v.len() { if let Some(q) = s.pos.take() { s.out.push((q, b.c, "close", amb)); } break; }
            if s.pos.is_none() && j >= 1 {
                let (h1, h0) = (hist[off + j - 1], hist[off + j]);
                let (pc_, c, o) = (v[j - 1].c, b.c, b.o);
                let up: Vec<f64> = lines.iter().copied().filter(|&l| pc_ <= l && c > l && (c - l) > 0.5 * (c - o) && h1 <= 0.0 && h0 > 0.0).collect();
                let dn: Vec<f64> = lines.iter().copied().filter(|&l| pc_ >= l && c < l && (l - c) > 0.5 * (o - c) && h1 >= 0.0 && h0 < 0.0).collect();
                if let Some(&l) = up.iter().max_by(|a, b| a.total_cmp(b)) { pend = Some((1.0, l)); }
                else if let Some(&l) = dn.iter().min_by(|a, b| a.total_cmp(b)) { pend = Some((-1.0, l)); }
            }
        }
        for (q, px, why, a) in s.out { out.push(trade(q, i, px, why, a || q.amb)); }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn target_and_stop() {
        let mut s = W { pos: Some(Pos { d: 1.0, ep: 100.0, stop: 98.5, tgt: 101.0, amb: false }), out: vec![] };
        walk(&mut s, &[Seg { a: 100.0, b: 101.5, gap: false }]);
        assert!(s.pos.is_none() && s.out.len() == 1 && s.out[0].2 == "target" && (s.out[0].1 - 101.0).abs() < 1e-9);
        let mut s = W { pos: Some(Pos { d: -1.0, ep: 100.0, stop: 101.5, tgt: 99.0, amb: false }), out: vec![] };
        walk(&mut s, &[Seg { a: 100.0, b: 102.0, gap: false }]);
        assert!(s.out[0].2 == "stop" && (s.out[0].1 - 101.5).abs() < 1e-9);
    }
    #[test]
    fn ema_seeds_with_the_first_value() {
        let e = ema(&[10.0, 12.0], 3.0);
        assert!((e[0] - 10.0).abs() < 1e-12 && (e[1] - 11.0).abs() < 1e-12);
    }
    /// K1_PF_OUT=<csv> VAULT_US=.. VAULT_IDX=.. VAULT_M1_DIR=.. cargo test --release k1_pipt_dump -- --ignored; then
    /// authors/titles-1030/K1w/cmp_ref.py k1_pipt_ref. Every trade of the rule (default and two labelled options) on the minute tickers.
    #[test]
    #[ignore]
    fn k1_pipt_dump() {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K1_PF_OUT").unwrap()).unwrap());
        for (file, t) in [("VAULT_US", "SPY")] {
            let rows = crate::load_csv(&std::env::var(file).unwrap()).unwrap().remove(t).unwrap();
            let mut x = Ctx::new(&rows, &rows, &[]);
            x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(&std::env::var("VAULT_M1_DIR").unwrap(), t).unwrap())));
            let from = rows.partition_point(|r| r.date.as_str() < x.minutes.unwrap().first());
            for (id, kv) in [("pipt_pivot_macd", ""), ("pipt_pivot_macd", "tgt=15"), ("pipt_pivot_macd", "stop=10")] {
                let mut p = Params::new();
                if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
                for z in run(id, &x, from, rows.len() - 1, &p).unwrap() {
                    writeln!(f, "{id}{}{kv},{t},{},{},{},{},{},\"{}\",{}", if kv.is_empty() { "" } else { "|" }, z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap();
                }
            }
        }
    }
}
