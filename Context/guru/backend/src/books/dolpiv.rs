//! Lane K1 (17 Dec 2026, D042759): Mircea Dologa, "Short-Term Trading: Integrated Pitchfork Analysis, Advanced Level, Volume 3" (2009), ch.2 section 3.2, the pre-arranged floor-pivot R2/S2
//! breakout trade, pdf pp.55-56, 454, 457. Book id `dolpiv`. Buy stop a few ticks above R2 with the stop a few ticks below R2; a third out 2-4 ticks before each of R3, R4, R5;
//! stop to break-even after 1.5 x ATR(14); trailing stops 3 ticks below the mid levels and levels already passed; the sell side mirrors at S2.
//! Independent reference: authors/titles-1030/K1w/k1_dol_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;
use crate::intraday_ep6::{self as ep6, Ev, Seg};

pub const BOOK: &str = "dolpiv";
pub const INTRA: &[&str] = &["dolpiv_r2_break"];

const NOTE: &str = "[Declared readings] The book prints the rule and chart examples, no results table; nothing is shown as reported performance. Six counted choices (R4 #404, #486b; over four, so the minute result is withheld anyway for R4 #175): (1) the 2-4 tick offsets are 3 ticks of 0.01 (SPY); (2) the operational time frame is 15 minutes (p.108) and ATR(14) is the mean true range of the last 14 fifteen-minute bars of the previous session, one value a day; (3) each side trades at most once a day (one trade a day counts, #486b); (4) the remainder of a position is closed at the last bar of the session (the book states neither (3) nor (4)); (5) the trailing-stop mapping: on touching the next of M23, R3, M34, R4, M45, R5 the stop moves to 3 ticks beyond the one before it (the book names the levels, not the trigger); (6) SPY minutes replace the DAX / EuroStoxx / Euro FX futures (labelled adaptation, R4 #472/#476). Plus engine conventions (#404), not counted: pivots from the previous session's minute high, low, close (P = (H+L+C)/3, R1 = 2P-L, S1 = 2P-H, R2 = P+(H-L), S2 = P-(H-L), R3 = R1+(H-L), S3 = S1-(H-L), R4 = P+2(H-L), S4 = P-2(H-L), R5 = 2P+2H-3L, S5 = 2P-3H+2L); the zone filter: a side is skipped when its R2-R3 (S2-S3) height is under 2 x ATR(14); the trailing stop never moves backwards; the break-even stop is the entry price; a minute that opens through a level fills at its open; the advisory \"end run phenomenon\" caution is omitted.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "dolpiv_r2_break", name: "Dologa floor-pivot R2/S2 breakout: stop entry beyond R2, thirds out at R3, R4, R5, break-even after 1.5 ATR, trailing stops on the levels", group: "Dologa Short-Term Trading Vol 3 · pivot R2 breakout",
        session: 0, dir: "Both", status: Status::NotTestable("withheld (R4 #175): more than 5% of the trades turn on a minute that reaches two levels without opening through one (13.6% of the SPY trades), so no result is published; the card keeps the rule and the reference check"), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|daily floor pivots from the previous day's high, low and close (Appendix 1, p.454); skip when the R2-R3 zone is under 2 x ATR(14)",
            "E|buy stop 2-4 ticks above R2 (the sell side at S2), stop 2-4 ticks below R2 (pp.55-56)",
            "X|one third at each of R3, R4, R5, 2-4 ticks before the level; break-even after 1.5 x ATR(14) from entry; trailing stops 3 ticks below the mid levels and levels reached (pp.55-56)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "dolpiv_r2_break").then_some(("dolpiv_r2_break", "Dologa pivot R2/S2 breakout", "Short-Term Trading Vol 3"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == "dolpiv_r2_break").then(|| vec![pd("ticks", "Ticks beyond R2 / before the targets (3) [labelled]", 3., 2., 4., 1.),
        pd("tick", "Tick size, dollars (0.01)", 0.01, 0.01, 1., 0.01),
        pd("be_atr", "Break-even after this many ATR (1.5)", 1.5, 0.5, 4., 0.5),
        pd("zone_atr", "Smallest R2-R3 zone, ATR (2)", 2., 0., 5., 0.5)])
}

#[derive(Clone, Debug)]
struct Pos { d: f64, ep: f64, stop: f64, nt: usize, seq: usize, be: bool, ex: Vec<(f64, f64)>, amb: bool }
#[derive(Clone)]
struct W { lv: [[f64; 4]; 2], tt: f64, be_d: f64, allow: [bool; 2], used: [bool; 2], pos: Option<Pos>, out: Vec<(Pos, f64, &'static str, bool)> }
// lv[side] = [R2, R3, R4, R5] (short: S2..S5)
fn seqs(r: &[f64; 4]) -> [f64; 6] { [(r[0] + r[1]) / 2.0, r[1], (r[1] + r[2]) / 2.0, r[2], (r[2] + r[3]) / 2.0, r[3]] }

fn fin(q: &mut Pos, px: f64) -> f64 { let rest = 1.0 - q.ex.iter().map(|e| e.1).sum::<f64>(); q.ex.push((px, rest)); q.ex.iter().map(|e| e.0 * e.1).sum::<f64>() }

fn walk(s: &mut W, segs: &[Seg]) -> Vec<Ev> {
    let mut ev = vec![];
    for g in segs {
        if g.b == g.a { continue; }
        let up = g.b > g.a;
        let mut cur = g.a;
        for _ in 0..40 {
            let mut best: Option<(f64, u8, usize)> = None;
            let mut cand = |p: f64, kd: u8, ix: usize| { if (if up { p >= cur && p <= g.b } else { p <= cur && p >= g.b }) && best.map_or(true, |b| if up { p < b.0 } else { p > b.0 }) { best = Some((p, kd, ix)); } };
            if let Some(q) = &s.pos {
                let r = &s.lv[if q.d > 0.0 { 0 } else { 1 }];
                let sq = seqs(r);
                if up != (q.d > 0.0) { cand(q.stop, 0, 0); }
                else {
                    if q.nt < 3 { cand(r[1 + q.nt] - q.d * s.tt, 1, q.nt); }
                    if !q.be { cand(q.ep + q.d * s.be_d, 2, 0); }
                    if q.seq < 6 { cand(sq[q.seq], 3, q.seq); }
                }
            } else {
                if up && s.allow[0] && !s.used[0] { cand(s.lv[0][0] + s.tt, 4, 0); }
                if !up && s.allow[1] && !s.used[1] { cand(s.lv[1][0] - s.tt, 4, 1); }
            }
            let Some((lp, kd, ix)) = best else { break };
            let px = if g.gap { g.b } else { lp };
            if !g.gap { cur = px; }
            match kd {
                4 => {
                    let d = if ix == 0 { 1.0 } else { -1.0 };
                    s.used[ix] = true;
                    s.pos = Some(Pos { d, ep: px, stop: s.lv[ix][0] - d * s.tt, nt: 0, seq: 0, be: false, ex: vec![], amb: false });
                    ev.push(Ev { k: 0, px: lp, up });
                }
                0 => { let mut q = s.pos.take().unwrap(); let w = fin(&mut q, px); s.out.push((q, w, "stop", false)); ev.push(Ev { k: 1, px: lp, up }); }
                1 => {
                    let q = s.pos.as_mut().unwrap();
                    q.ex.push((px, 1.0 / 3.0)); q.nt += 1;
                    ev.push(Ev { k: 2, px: lp, up });
                    if q.nt == 3 { let mut q = s.pos.take().unwrap(); let w = q.ex.iter().map(|e| e.0 * e.1).sum::<f64>() / q.ex.iter().map(|e| e.1).sum::<f64>(); s.out.push((q, w, "R5", false)); }
                }
                2 => { let q = s.pos.as_mut().unwrap(); q.be = true; if (q.ep - q.stop) * q.d > 0.0 { q.stop = q.ep; } ev.push(Ev { k: 3, px: lp, up }); }
                _ => {
                    let q = s.pos.as_mut().unwrap();
                    let r = &s.lv[if q.d > 0.0 { 0 } else { 1 }];
                    let prev = if ix == 0 { r[0] } else { seqs(r)[ix - 1] };
                    let ns = prev - q.d * s.tt;
                    if (ns - q.stop) * q.d > 0.0 { q.stop = ns; }
                    q.seq += 1;
                    ev.push(Ev { k: 4, px: lp, up });
                }
            }
        }
    }
    ev
}

fn trade(q: Pos, i: usize, px: f64, why: &str, amb: bool) -> Trade {
    let mut z = day_trade(q.d, i, q.ep, i, px, why, "stop", false);
    if q.ex.len() > 1 { z.exits = q.ex.iter().map(|e| (i, e.0, e.1)).collect(); }
    if amb { z.reason.push_str(super::as51ts::AMB); }
    z
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != "dolpiv_r2_break" || to >= x.c.len() || from > to { return None; }
    if x.minutes.is_none() { return Some(vec![]); }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (tk, tick, be_atr, zone) = (g("ticks"), g("tick"), g("be_atr"), g("zone_atr"));
    let mut out = vec![];
    for i in from.max(1)..=to {
        let Some((_, _, m, v)) = crate::intraday_ep::day_bars(x, i, 1) else { continue };
        let Some(pm) = crate::intraday_w2b::day(x, i - 1).filter(|m| !m.is_empty()) else { continue };
        let Some((_, _, _, pv)) = crate::intraday_ep::day_bars(x, i - 1, 15) else { continue };
        if pv.len() < 15 { continue; }
        let (h, l, c) = (pm.iter().map(|b| b.h).fold(f64::MIN, f64::max), pm.iter().map(|b| b.l).fold(f64::MAX, f64::min), pm.last().unwrap().c);
        let (pp, rg) = ((h + l + c) / 3.0, h - l);
        let r1 = 2.0 * pp - l; let s1 = 2.0 * pp - h;
        let lv = [[pp + rg, r1 + rg, pp + 2.0 * rg, 2.0 * pp + 2.0 * h - 3.0 * l], [pp - rg, s1 - rg, pp - 2.0 * rg, 2.0 * pp - 3.0 * h + 2.0 * l]];
        let trs: Vec<f64> = (1..pv.len()).map(|k| (pv[k].h - pv[k].l).max((pv[k].h - pv[k - 1].c).abs()).max((pv[k].l - pv[k - 1].c).abs())).collect();
        let atr = trs[trs.len() - 14..].iter().sum::<f64>() / 14.0;
        let allow = [lv[0][1] - lv[0][0] >= zone * atr, lv[1][0] - lv[1][1] >= zone * atr];
        let mut s = W { lv, tt: tk * tick, be_d: be_atr * atr, allow, used: [false; 2], pos: None, out: vec![] };
        let mut prev = m[0].o;
        for (j, b) in v.iter().enumerate() {
            let n0 = s.out.len();
            let (amb, w) = ep6::walk_minutes(&m[b.a..b.b], prev, s.clone(), &|st: &mut W, sg: &[Seg]| walk(st, sg));
            s = w;
            if amb { if let Some(q) = s.pos.as_mut() { q.amb = true; } for o in s.out[n0..].iter_mut() { o.3 = true; } }
            prev = b.c;
            if j + 1 == v.len() { if let Some(mut q) = s.pos.take() { let w = fin(&mut q, b.c); s.out.push((q, w, "close", amb)); } }
        }
        for (q, px, why, a) in s.out { let am = a || q.amb; out.push(trade(q, i, px, why, am)); }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn w() -> W { W { lv: [[110.0, 120.0, 130.0, 140.0], [90.0, 80.0, 70.0, 60.0]], tt: 0.03, be_d: 6.0, allow: [true, true], used: [false; 2], pos: None, out: vec![] } }
    #[test]
    fn buy_above_r2_stop_below_and_thirds_out() {
        let mut s = w();
        walk(&mut s, &[Seg { a: 105.0, b: 111.0, gap: false }]);
        let q = s.pos.clone().unwrap();
        assert!(q.d > 0.0 && (q.ep - 110.03).abs() < 1e-9 && (q.stop - 109.97).abs() < 1e-9, "{q:?}");
        walk(&mut s, &[Seg { a: 111.0, b: 141.0, gap: false }]);
        assert!(s.pos.is_none() && s.out.len() == 1 && s.out[0].2 == "R5");
        let o = &s.out[0];
        assert!((o.1 - (119.97 + 129.97 + 139.97) / 3.0).abs() < 1e-9, "{:?}", o);
    }
    #[test]
    fn break_even_then_the_trailing_stop() {
        let mut s = w();
        walk(&mut s, &[Seg { a: 105.0, b: 117.0, gap: false }]); // entry 110.03, BE at 116.03, M23 = 115 reached: stop 110 - .03 is not an improvement; BE -> 110.03
        let q = s.pos.clone().unwrap();
        assert!(q.be && (q.stop - 110.03).abs() < 1e-9, "{q:?}");
        walk(&mut s, &[Seg { a: 117.0, b: 110.0, gap: false }]);
        assert!(s.pos.is_none() && s.out[0].2 == "stop" && (s.out[0].1 - 110.03).abs() < 1e-9);
    }
    /// K1_DP_OUT=<csv> VAULT_US=.. VAULT_IDX=.. VAULT_M1_DIR=.. cargo test --release k1_dol_dump -- --ignored; then
    /// authors/titles-1030/K1w/cmp_ref.py k1_dol_ref. Every trade of the rule (default and two labelled options) on the minute tickers.
    #[test]
    #[ignore]
    fn k1_dol_dump() {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K1_DP_OUT").unwrap()).unwrap());
        for (file, t) in [("VAULT_US", "SPY")] {
            let rows = crate::load_csv(&std::env::var(file).unwrap()).unwrap().remove(t).unwrap();
            let mut x = Ctx::new(&rows, &rows, &[]);
            x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(&std::env::var("VAULT_M1_DIR").unwrap(), t).unwrap())));
            let from = rows.partition_point(|r| r.date.as_str() < x.minutes.unwrap().first());
            for (id, kv) in [("dolpiv_r2_break", ""), ("dolpiv_r2_break", "ticks=2"), ("dolpiv_r2_break", "be_atr=1")] {
                let mut p = Params::new();
                if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
                for z in run(id, &x, from, rows.len() - 1, &p).unwrap() {
                    writeln!(f, "{id}{}{kv},{t},{},{},{},{},{},\"{}\",{}", if kv.is_empty() { "" } else { "|" }, z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap();
                }
            }
        }
    }
}
