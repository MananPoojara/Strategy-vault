//! Lane K1 (17 Dec 2026, D033596): Al Brooks, "Trading Price Action Reversals" (Wiley 2012), ch.24 the high 2 pullback to the moving average in a bull trend, PDF pp.13-15, 61, 446, 455-457, 517.
//! Book id `brooksh2`. 5-minute bars from the vault's minute files: in a bull trend buy a high 2 whose setup bar touches or penetrates the 20-bar EMA, on a buy stop one tick above the signal bar,
//! stop one tick below it; half off at a reward equal to the risk, the stop to breakeven, the rest trailed beyond swing lows; the low 2 in a bear trend is the mirror.
//! Live on the four minute tickers (four counted readings). Independent reference: authors/titles-1030/K1w/k1_h2_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;
use crate::intraday_ep6::{self as ep6, Ev, Seg};

pub const BOOK: &str = "brooksh2";
pub const INTRA: &[&str] = &["brooks_high2"];
// R4 #1002: two daily-bar rules of the same book
const GAP: &str = "brooks_gapbar_fade";
const VOL: &str = "brooks_volume_reversal";

const NOTE: &str = "[Declared readings] Brooks gives the high 2 as the most reliable beginner day trade; his \"60-70%\" figures are the author's own estimates, not backtest results, and nothing here is shown as reported performance. Four counted unstated readings (R4 #404, #493, REV-1217j): (1) the trend filter is the book's p.517 test, seven of the past ten closes beyond the 20-bar EMA (the p.457 chart-corner test has no stated tolerance); (2) a high 2 is counted from the latest bar that made a new high of the pullback's leg: after it, each bar with a high above the previous bar's high is one more high, the second being the signal bar (the count restarts after a signal and at every new leg high); (3) the optional tightening of the stop after a strong entry bar is omitted (the book does not define a strong bar); (4) a trade still open at the last bar of the session is closed there (the book only defines a day trade as one whose intent is to exit on the day of entry, List of Terms p.12; it prints no exit time, so the session close is a counted reading). The swing low of the trail is the printed definition (at or below the bar before and the bar after), confirmed one bar later by the engine; the E-mini is replaced by SPY minutes (labelled adaptation, R4 #476). Conventions (#404), not counted: the EMA(20) of the 5-minute close is seeded on each session's first close; the tick is the market tick (0.01 on SPY); the signal bar must be a bull bar (bear for the short) whose low (high) reaches the EMA; the buy stop works through the next bar only; a minute that opens through it fills at its open; the half is a limit at one risk unit, the stop then moves to the entry price.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "brooks_high2", name: "Brooks high 2 pullback to the moving average: buy stop over the signal bar, stop under it, half off at 1R, trail beyond swing lows", group: "Brooks Trading Price Action Reversals · high 2",
        session: 0, dir: "Both", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"traders should buy every high 2 where the setup bar touches or penetrates the moving average\" in a bull trend (p.457); \"if seven of the past 10 bars are mostly above the moving average ... only look to buy\" (p.517)",
            "E|a buy stop one tick above the signal bar's high; the stop one tick below the signal bar (pp.13, 457)",
            "X|\"scalping out of half at a reward that is equal to the risk ... and then move the stop to breakeven\"; trail the rest beyond swing lows on the 5 minute chart (pp.455-457)"],
        notes: NOTE, claim: None },
    daily(GAP, "Brooks gap-bar fade: after 30 daily bars off the 20 EMA, sell short above the prior bar's high and cover at the EMA", "Short", false, &[
        "F|\"30 or more consecutive gap bars\": daily bars that do not touch the 20-bar EMA (p.432)",
        "E|\"buying puts above the high of the prior bar for a bet on a test of the moving average\" (p.432): here a short sale at the prior bar's high",
        "X|a touch of the moving average; the book: it \"came back and touched the moving average within 10 bars\" (p.432)"],
        "[Declared adaptation (R4 #340) + 3 counted unstated choices (R4 #339)] (1) the index or stock is sold short in place of the puts; (2) a position still open at the close of the 10th bar is covered there; (3) no stop. Only the side the page prints (bars above the average). Exits are read from the day after entry; the average is the one known at the prior close. Book-reported, not ours: \"more than 95 percent\" of the time over 10 or 20 years the market touched the average within 10 bars. No costs. UNVERIFIED."),
    daily(VOL, "Brooks huge-volume reversal: volume 5 times the month's average in a steep bear trend with a strong bull close; buy, exit at the 20 EMA", "Long", true, &[
        "F|\"a stock is in a steep bear trend on the daily chart and then has a day with volume that is five to 10 times its recent average\" (p.265), \"a strong bull close\"",
        "E|\"it was safe to buy at the close\" (p.266)",
        "X|\"at least a two-legged move to at least the moving average\" (p.265): the first touch of the 20 EMA"],
        "[4 counted unstated choices (R4 #339)] (1) steep bear trend = each of the 20 bars before closed below a falling 20 EMA; (2) strong bull close = close above the open and in the top third of the bar; (3) recent average = the 20 bars before (the book speaks of the past month); (4) no stop. A gap down is common but not required. The book shows single stocks (LEH); needs volume, so not the cash indices. No costs. No printed result. UNVERIFIED.")]
}

fn daily(id: &'static str, name: &'static str, dir: &'static str, needs_volume: bool, rules: &'static [&'static str], notes: &'static str) -> StrategyDef {
    StrategyDef { id, name, group: "Brooks Trading Price Action Reversals · daily charts", session: 0, dir, status: Status::Live,
        needs_volume, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None }
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        "brooks_high2" => Some(("brooks_high2", "Brooks high 2 pullback", "Trading Price Action Reversals")),
        GAP => Some((GAP, "Brooks gap-bar fade", "Trading Price Action Reversals")),
        VOL => Some((VOL, "Brooks huge-volume reversal", "Trading Price Action Reversals")),
        _ => None,
    }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    if id == GAP { return Some(vec![pd("gap", "Consecutive daily bars off the 20 EMA (30)", 30., 10., 60., 1.), pd("hold", "Cover at the close of this bar after entry (10)", 10., 3., 40., 1.)]); }
    if id == VOL { return Some(vec![pd("mult", "Volume as a multiple of the prior 20 bars' average (5)", 5., 2., 15., 0.5)]); }
    (id == "brooks_high2").then(|| vec![pd("trend_n", "Closes beyond the EMA out of the last 10 (7)", 7., 5., 10., 1.),
        pd("bar_min", "Bar length, minutes (5)", 5., 2., 15., 1.)])
}

#[derive(Clone, Debug)]
struct Pos { d: f64, ep: f64, stop: f64, tgt: f64, half: bool, eb: usize, ex: Vec<(f64, f64)>, amb: bool }
#[derive(Clone)]
struct W { lv: [f64; 2], st0: [f64; 2], k: usize, pos: Option<Pos>, out: Vec<(Pos, f64, &'static str, bool)> }

fn reach(g: &Seg, lv: f64, up: bool) -> Option<f64> {
    if !lv.is_finite() { return None; }
    if if up { g.a >= lv } else { g.a <= lv } { return Some(if g.gap { g.b } else { g.a }); }
    (if up { g.b >= lv } else { g.b <= lv }).then(|| if g.gap { g.b } else { lv })
}

fn walk(s: &mut W, segs: &[Seg]) -> Vec<Ev> {
    let mut ev = vec![];
    for g in segs {
        let mut g = *g;
        loop {
            if let Some(mut q) = s.pos.clone() {
                if let Some(px) = reach(&g, q.stop, q.d < 0.0) {
                    let rest = 1.0 - q.ex.iter().map(|e| e.1).sum::<f64>();
                    q.ex.push((px, rest));
                    s.out.push((q.clone(), 0.0, if q.half { "1R+stop" } else { "stop" }, false));
                    s.pos = None;
                    ev.push(Ev { k: 1, px, up: q.d < 0.0 });
                    break;
                }
                if !q.half {
                    if let Some(px) = reach(&g, q.tgt, q.d > 0.0) {
                        q.ex.push((px, 0.5)); q.half = true; q.stop = q.ep;
                        s.pos = Some(q.clone());
                        ev.push(Ev { k: 2, px, up: q.d > 0.0 });
                        g = Seg { a: px, b: g.b, gap: false };
                        continue;
                    }
                }
                break;
            }
            let mut hit: Option<(usize, f64)> = None;
            for sd in 0..2 { if hit.is_none() { if let Some(px) = reach(&g, s.lv[sd], sd == 0) { hit = Some((sd, px)); } } }
            let Some((sd, px)) = hit else { break };
            let d = if sd == 0 { 1.0 } else { -1.0 };
            let stop = s.st0[sd];
            s.lv = [f64::NAN; 2];
            let risk = (px - stop) * d;
            if risk <= 0.0 { break; }
            s.pos = Some(Pos { d, ep: px, stop, tgt: px + d * risk, half: false, eb: s.k, ex: vec![], amb: false });
            ev.push(Ev { k: 0, px, up: d > 0.0 });
            g = Seg { a: px, b: g.b, gap: false };
        }
    }
    ev
}

fn trade(q: &Pos, i: usize, why: &str, amb: bool) -> Trade {
    let w: f64 = q.ex.iter().map(|e| e.1).sum();
    let px = q.ex.iter().map(|e| e.0 * e.1).sum::<f64>() / w;
    let mut z = day_trade(q.d, i, q.ep, i, px, why, "stop", false);
    if q.ex.len() > 1 { z.exits = q.ex.iter().map(|e| (i, e.0, e.1)).collect(); }
    if amb { z.reason.push_str(super::as51ts::AMB); }
    z
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if to >= x.c.len() || from > to { return None; }
    if id == GAP || id == VOL { return Some(daily_run(id, x, from, to, p)); }
    if id != "brooks_high2" { return None; }
    if x.minutes.is_none() { return Some(vec![]); }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (tn, n) = (g("trend_n").round() as usize, g("bar_min").round() as u16);
    let tick = x.market_tick();
    let mut out = vec![];
    for i in from..=to {
        let Some((_, _, m, v)) = crate::intraday_ep::day_bars(x, i, n) else { continue };
        let mut s = W { lv: [f64::NAN; 2], st0: [f64::NAN; 2], k: 0, pos: None, out: vec![] };
        let (mut prev, mut ema) = (m[0].o, f64::NAN);
        let (mut above, mut below) = (Vec::<bool>::new(), Vec::<bool>::new());
        let (mut leg_hi, mut leg_lo, mut ch, mut cl) = (v[0].h, v[0].l, 0u32, 0u32);
        for (k, b) in v.iter().enumerate() {
            s.k = k;
            let n0 = s.out.len();
            let (amb, w) = ep6::walk_minutes(&m[b.a..b.b], prev, s.clone(), &|st: &mut W, sg: &[Seg]| walk(st, sg));
            s = w;
            if amb { if let Some(q) = s.pos.as_mut() { q.amb = true; } for o in s.out[n0..].iter_mut() { o.3 = true; } }
            prev = b.c;
            s.lv = [f64::NAN; 2];
            ema = if ema.is_nan() { b.c } else { ema + 2.0 / 21.0 * (b.c - ema) };
            above.push(b.c > ema); below.push(b.c < ema);
            // the half-out position trails beyond a confirmed three-bar swing low (high)
            if k >= 2 { if let Some(q) = s.pos.as_mut() { if q.half && k - 1 > q.eb {
                let (a, bb, c) = (&v[k - 2], &v[k - 1], b);
                if q.d > 0.0 && bb.l <= a.l && bb.l <= c.l { let ns = bb.l - tick; if ns > q.stop && ns < b.c { q.stop = ns; } }
                if q.d < 0.0 && bb.h >= a.h && bb.h >= c.h { let ns = bb.h + tick; if ns < q.stop && ns > b.c { q.stop = ns; } }
            } } }
            // pullback counts
            if k >= 1 {
                if b.h > leg_hi { leg_hi = b.h; ch = 0; } else if b.h > v[k - 1].h { ch += 1; }
                if b.l < leg_lo { leg_lo = b.l; cl = 0; } else if b.l < v[k - 1].l { cl += 1; }
            }
            let last10 = |f: &Vec<bool>| f.len() >= 10 && f[f.len() - 10..].iter().filter(|&&z| z).count() >= tn;
            if ch == 2 { ch = 0;
                if s.pos.is_none() && k + 1 < v.len() && b.c > b.o && b.l <= ema && last10(&above) { s.lv[0] = b.h + tick; s.st0[0] = b.l - tick; } }
            if cl == 2 { cl = 0;
                if s.pos.is_none() && k + 1 < v.len() && b.c < b.o && b.h >= ema && last10(&below) { s.lv[1] = b.l - tick; s.st0[1] = b.h + tick; } }
            if k + 1 == v.len() { if let Some(mut q) = s.pos.take() { let rest = 1.0 - q.ex.iter().map(|e| e.1).sum::<f64>(); q.ex.push((b.c, rest)); s.out.push((q, 0.0, if s.out.is_empty() { "square-off" } else { "square-off" }, amb)); } }
        }
        for (q, _, why, a) in &s.out { let why = if *why == "square-off" && q.half { "1R+close" } else { *why }; out.push(trade(q, i, why, *a || q.amb)); }
    }
    Some(out)
}

/// Signals on bar i-1 (GAP: the prior bar is at least the 30th off the average; VOL: bar i itself at its close). One position at a time.
fn daily_run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let g = |k: &str, d: f64| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d);
    let (gap, hold, mult) = (g("gap", 30.) as usize, g("hold", 10.) as usize, g("mult", 5.));
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut e = c.to_vec(); // 20-bar EMA seeded with the first close
    for i in 1..e.len() { e[i] = e[i - 1] + 2. / 21. * (c[i] - e[i - 1]); }
    let (mut out, mut pos, mut run): (Vec<Trade>, Option<(usize, f64)>, usize) = (vec![], None, 0);
    for i in 0..=to {
        if let Some((ei, ep)) = pos {
            let lv = e[i - 1];
            let done = if id == GAP && l[i] <= lv { Some((o[i].min(lv), "ema")) }
                else if id == GAP && i - ei >= hold { Some((c[i], "time")) }
                else if id == VOL && h[i] >= lv { Some((o[i].max(lv), "ema")) }
                else { None };
            if done.is_some() || i == to {
                let (px, why) = done.unwrap_or((c[i], "open"));
                let mut t = day_trade(if id == GAP { -1. } else { 1. }, ei, ep, i, px, why, if id == GAP { "limit" } else { "close" }, done.is_none());
                t.signal_i = if id == GAP { ei - 1 } else { ei };
                out.push(t);
                pos = None;
            }
        } else if i >= from.max(1) {
            if id == GAP && run >= gap && h[i] > h[i - 1] { pos = Some((i, o[i].max(h[i - 1]))); }
            if id == VOL && i >= 40 {
                let vol = |j: usize| x.r[j].volume.unwrap_or(f64::NAN);
                let avg = (i - 20..i).map(vol).sum::<f64>() / 20.;
                if avg > 0. && vol(i) >= mult * avg && (i - 20..i).all(|j| c[j] < e[j] && e[j] < e[j - 1]) && c[i] > o[i] && 3. * (c[i] - l[i]) >= 2. * (h[i] - l[i]) { pos = Some((i, c[i])); }
            }
        }
        run = if i >= 20 && l[i] > e[i] { run + 1 } else { 0 };
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn daily_ctx(bars: &[(f64, f64, f64, f64, f64)]) -> Vec<(f64, usize, f64, usize, String)> {
        // unit fixtures, no market data
        let r: Vec<crate::Row> = bars.iter().enumerate().map(|(i, b)| crate::Row { ticker: "T".into(), date: format!("2020-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: b.0, high: b.1, low: b.2, close: b.3, volume: Some(b.4) }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let id = if bars[0].3 > bars[0].0 { GAP } else { VOL };
        run(id, &x, 0, r.len() - 1, &Params::new()).unwrap().iter().map(|t| (t.dir, t.legs[0].i, t.legs[0].px, t.exit_i, t.reason.clone())).collect()
    }
    #[test]
    fn gap_bar_fade_waits_for_thirty_bars_and_covers_on_the_tenth() {
        let bars: Vec<_> = (0..61).map(|i| { let o = 100. + 2. * i as f64; (o, o + 1., o - 0.5, o + 1., 1.) }).collect();
        assert_eq!(daily_ctx(&bars), vec![(-1., 50, 200., 60, "time".to_string())]);
    }
    #[test]
    fn volume_reversal_buys_the_close_and_leaves_at_the_average() {
        let mut bars: Vec<_> = (0..45).map(|i| { let o = 300. - 2. * i as f64; (o, o + 0.5, o - 1.5, o - 1., 100.) }).collect();
        bars.push((206., 214., 205., 214., 1000.));
        bars.push((215., 1000., 214., 216., 100.));
        assert_eq!(daily_ctx(&bars), vec![(1., 45, 214., 46, "ema".to_string())]);
    }
    fn w() -> W { W { lv: [100.01, f64::NAN], st0: [99.0, f64::NAN], k: 0, pos: None, out: vec![] } }
    #[test]
    fn buy_stop_fills_and_half_comes_off_at_one_risk_unit() {
        let mut s = w();
        walk(&mut s, &[Seg { a: 99.9, b: 100.2, gap: false }]);
        let q = s.pos.clone().unwrap();
        assert!(q.d > 0.0 && (q.ep - 100.01).abs() < 1e-9 && (q.tgt - 101.02).abs() < 1e-9, "{q:?}");
        walk(&mut s, &[Seg { a: 100.2, b: 101.5, gap: false }]);
        let q = s.pos.clone().unwrap();
        assert!(q.half && (q.stop - 100.01).abs() < 1e-9 && q.ex.len() == 1 && (q.ex[0].0 - 101.02).abs() < 1e-9, "{q:?}");
        walk(&mut s, &[Seg { a: 101.5, b: 99.0, gap: false }]);
        assert!(s.pos.is_none() && s.out[0].2 == "1R+stop");
        let q = &s.out[0].0;
        assert!((q.ex[1].0 - 100.01).abs() < 1e-9 && (q.ex[1].1 - 0.5).abs() < 1e-9);
    }
    #[test]
    fn initial_stop_takes_the_whole_position() {
        let mut s = w();
        walk(&mut s, &[Seg { a: 99.9, b: 100.2, gap: false }, Seg { a: 100.2, b: 98.0, gap: false }]);
        assert!(s.pos.is_none() && s.out[0].2 == "stop" && (s.out[0].0.ex[0].0 - 99.0).abs() < 1e-9 && (s.out[0].0.ex[0].1 - 1.0).abs() < 1e-9);
    }
    /// K1_H2_OUT=<csv> VAULT_US=.. VAULT_IDX=.. VAULT_M1_DIR=.. cargo test --release k1_h2_dump -- --ignored; then
    /// authors/titles-1030/K1w/cmp_ref.py k1_h2_ref. Every trade of the rule (default and two labelled options) on the minute tickers.
    #[test]
    #[ignore]
    fn k1_h2_dump() {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K1_H2_OUT").unwrap()).unwrap());
        for (file, t) in [("VAULT_US", "SPY"), ("VAULT_US", "SPX"), ("VAULT_IDX", "NIFTY 50"), ("VAULT_IDX", "NIFTYBANK")] {
            let rows = crate::load_csv(&std::env::var(file).unwrap()).unwrap().remove(t).unwrap();
            let mut x = Ctx::new(&rows, &rows, &[]);
            x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(&std::env::var("VAULT_M1_DIR").unwrap(), t).unwrap())));
            let from = rows.partition_point(|r| r.date.as_str() < x.minutes.unwrap().first());
            for (id, kv) in [("brooks_high2", ""), ("brooks_high2", "trend_n=6"), ("brooks_high2", "bar_min=3")] {
                let mut p = Params::new();
                if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
                for z in run(id, &x, from, rows.len() - 1, &p).unwrap() {
                    writeln!(f, "{id}{}{kv},{t},{},{},{},{},{},\"{}\",{}", if kv.is_empty() { "" } else { "|" }, z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap();
                }
            }
        }
    }
}
