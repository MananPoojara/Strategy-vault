//! Lane K1 (16 Dec 2026, D016319): Brooks, "Trading Price Action Trends" (Wiley 2012), the 20-gap-bar pullback to the 20-bar EMA, PDF pp.21, 28, 59, 323, 333, 344.
//! Book id `brooks`. A day trade on 5-minute bars built from the vault's 1-minute files: after 20 or more consecutive bars that do not touch the EMA, a limit
//! at the EMA plus one tick for the pullback, target a test of the trend high; mirror for shorts.
//! Independent reference: authors/titles-1030/K1w/k1_brooks_ref.py (written from the pages, not from this file).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;
use crate::intraday_ep6::{self as ep6, Ev, Seg};

pub const BOOK: &str = "brooks";
pub const INTRA: &[&str] = &["brooks_gap20", "brooks_narrow_or", "brooks_gap_first_bar"];

const NOTE: &str = "[Declared readings] Brooks gives this as probabilistic price-action guidance, not a back-tested system; the book prints no results for it and nothing here is shown as reported performance. Four counted choices: (1) no protective stop (the book gives none for the limit entry): the position is closed at the session's last bar if the target is not reached; (2) a \"test\" of the trend high is a touch of it, the trend high being the highest high of the consecutive gap bars; (3) the 20-bar count and the EMA run within one session (the EMA seeds on the session's first 5-minute close) because the book's charts are day-session charts; (4) the E-mini is replaced by SPY / NIFTY FUT1 minutes built into 5-minute bars (labelled adaptation, R4 #476). Plus engine conventions (#404), not counted: EMA(20) of the 5-minute close, a gap bar is a bar whose low (high for shorts) does not touch the EMA, the limit works through the next bar only and is re-placed at each bar close, the add-on-lower variant is not coded.";

const NOR_NOTE: &str = "[Declared readings] Brooks gives no results. Choices counted: (1) the opening range is the first 10 five-minute bars (the book: \"the first five to 10 bars or so\"; option); (2) the average daily range is the mean high minus low of the last 20 days (option); (3) after the one reversal at the other side of the range the stop of the new position is the first side again, with no further entry; (4) the position is closed at the session's last bar (the book prints no exit). A large opening gap raises the odds in the book but is not a condition. SPY minutes built into 5-minute bars in place of the E-mini (R4 #476).";
const FIRST_NOTE: &str = "[Declared readings] Brooks gives no results. Choices counted: (1) a gap \"more than just a few ticks\" = the open at least 0.1% from the prior close (option); (2) \"small tail, good-sized bar\" = each tail at most 25% of the first bar's range (option) and the range at least the average 5-minute range of the prior session; (3) a stop hit on the entry bar or the next one reverses once, the reversed position keeping the other side of the first bar as its stop; (4) the position is closed at the session's last bar (the book says only \"swing\"). SPY minutes built into 5-minute bars in place of the E-mini (R4 #476).";

pub fn catalogue() -> Vec<StrategyDef> {
    let day = |id, name, group, rules, notes| StrategyDef { id, name, group, session: 0, dir: "Both", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None };
    vec![day("brooks_narrow_or", "Brooks narrow opening range breakout: first bars span under 30% of an average daily range, trade the breakout, reverse on the other side", "Brooks Trading Price Action Trends · Narrow opening range", &[
            "F|\"Whenever the opening range (the first five to 10 bars or so) is under 30 percent of an average daily range, the day is in breakout mode\" (PDF p.387)",
            "E|\"traders will buy a breakout above and short a breakout below\": stops 1 tick beyond the range (PDF p.387)",
            "X|reverse once at the other side of the range; closed at the session's last bar"], NOR_NOTE),
        day("brooks_gap_first_bar", "Brooks first bar on a gap open: trade the breakout of a strong first 5-minute bar in either direction", "Brooks Trading Price Action Trends · First bar on a gap open", &[
            "F|\"If there is a gap open that is more than just a few ticks and the first bar is a strong trend bar (small tail, good-sized bar)\" (PDF p.421)",
            "E|\"trading its breakout in either direction is usually a good trade\": stops 1 tick beyond the bar (PDF p.421)",
            "X|\"If you enter and your protective stop is hit on the next bar, consider reversing\" (PDF p.421); closed at the session's last bar"], FIRST_NOTE),
        StrategyDef { id: "brooks_gap20", name: "Brooks 20-gap-bar pullback: after 20 bars off the 20 EMA buy the pullback limit at EMA + 1 tick, target a test of the trend high", group: "Brooks Trading Price Action Trends · 20 gap bars",
        session: 0, dir: "Both", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|20 or more consecutive 5-minute bars none of which touches the 20-bar EMA: a strong trend (PDF pp.21, 59, 323)",
            "E|\"buy limit order at one tick above the moving average\" for the pullback (short: one tick below) (PDF p.323)",
            "X|exit on a test of the trend high (short: the trend low) (PDF pp.28, 323, 333, 344); closed at the session's last bar otherwise"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let (i, name) = match id { "brooks_gap20" => ("brooks_gap20", "Brooks 20-gap-bar pullback"), "brooks_narrow_or" => ("brooks_narrow_or", "Brooks narrow opening range"),
        "brooks_gap_first_bar" => ("brooks_gap_first_bar", "Brooks first bar on a gap open"), _ => return None };
    Some((i, name, "Trading Price Action Trends"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let bar = pd("bar_min", "Bar length, minutes (5, the book's base chart)", 5., 1., 15., 1.);
    match id {
        "brooks_gap20" => Some(vec![pd("gap_bars", "Consecutive bars off the EMA that arm the setup (20, the book)", 20., 5., 40., 1.), bar]),
        "brooks_narrow_or" => Some(vec![pd("or_bars", "Bars in the opening range (the book: 5 to 10)", 10., 3., 20., 1.), pd("adr_pct", "Range below this % of the average daily range", 30., 5., 100., 5.),
            pd("adr_days", "Days in the average daily range", 20., 5., 100., 5.), bar]),
        "brooks_gap_first_bar" => Some(vec![pd("gap_pct", "Smallest gap from the prior close, %", 0.1, 0.0, 3.0, 0.05), pd("tail_pct", "Largest tail, % of the first bar's range", 25., 0., 50., 5.), bar]),
        _ => None,
    }
}

/// Stop entry at either side; the other side is the stop, and may reverse once.
#[derive(Clone)]
struct B { buy: f64, sell: f64, k: usize, pos: Option<(f64, usize, f64, bool)>, entered: bool, rev_by: usize, done: Vec<(f64, f64, f64, &'static str, bool)> }

impl B { fn new() -> B { B { buy: f64::NAN, sell: f64::NAN, k: 0, pos: None, entered: false, rev_by: 0, done: vec![] } } }

fn walk_b(s: &mut B, segs: &[Seg]) -> Vec<Ev> {
    let mut ev = vec![];
    for g in segs {
        let mut g = *g;
        loop {
            if let Some((d, _, ep, amb)) = s.pos {
                let Some(px) = reach(&g, if d > 0.0 { s.sell } else { s.buy }, d < 0.0) else { break };
                let rev = s.k <= s.rev_by;
                s.done.push((d, ep, px, if rev { "reversal" } else { "stop" }, amb));
                s.rev_by = 0;
                s.pos = rev.then_some((-d, s.k, px, false));
                ev.push(Ev { k: 1, px, up: d < 0.0 });
                g = Seg { a: px, b: g.b, gap: false };
                continue;
            }
            if s.entered { break; }
            let Some((d, px)) = reach(&g, s.buy, true).map(|px| (1.0, px)).or_else(|| reach(&g, s.sell, false).map(|px| (-1.0, px))) else { break };
            s.pos = Some((d, s.k, px, false));
            s.entered = true;
            ev.push(Ev { k: 0, px, up: d > 0.0 });
            g = Seg { a: px, b: g.b, gap: false };
        }
    }
    ev
}

fn breakout(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let g = |k: &str| super::jb624::getp(id, p, k);
    let n = g("bar_min").round() as u16;
    let tick = x.market_tick();
    let range = |v: &[crate::intraday_ep::BarN]| v.iter().fold((f64::NAN, f64::NAN), |(h, l): (f64, f64), b| (h.max(b.h), l.min(b.l)));
    let mut out = vec![];
    for i in from.max(1)..=to {
        let Some((open, _, m, v)) = crate::intraday_ep::day_bars(x, i, n) else { continue };
        // levels, set when bar `arm` closes
        let (arm, buy, sell) = if id == "brooks_narrow_or" {
            let (or, days) = (g("or_bars").round() as usize, g("adr_days").round() as usize);
            if i < days || v.len() <= or { continue; }
            let adr = x.r[i - days..i].iter().map(|r| r.high - r.low).sum::<f64>() / days as f64;
            let (h, l) = range(&v[..or]);
            if h - l >= g("adr_pct") / 100.0 * adr { continue; }
            (or - 1, h + tick, l - tick)
        } else {
            let (b, pc) = (v[0], x.r[i - 1].close);
            if b.s != open || (b.o - pc).abs() < g("gap_pct") / 100.0 * pc { continue; }
            let Some((_, _, _, y)) = crate::intraday_ep::day_bars(x, i - 1, n) else { continue };
            let size = y.iter().map(|b| b.h - b.l).sum::<f64>() / y.len() as f64;
            let (r, tail) = (b.h - b.l, g("tail_pct") / 100.0);
            if r <= 0.0 || r < size || (b.h - b.o.max(b.c)) > tail * r || (b.o.min(b.c) - b.l) > tail * r { continue; }
            (0, b.h + tick, b.l - tick)
        };
        let mut s = B::new();
        let mut prev = m[0].o;
        let mut ei = None;
        for (k, b) in v.iter().enumerate() {
            s.k = k;
            let (amb, w) = ep6::walk_minutes(&m[b.a..b.b], prev, std::mem::replace(&mut s, B::new()), &|st: &mut B, sg: &[Seg]| walk_b(st, sg));
            s = w;
            prev = b.c;
            if amb { if let Some(q) = s.pos.as_mut() { q.3 = true; } for q in s.done.iter_mut() { q.4 = true; } }
            // the reversal window opens with the entry bar
            if ei.is_none() && s.entered { ei = Some(k); }
            if k == arm { s.buy = buy; s.sell = sell; s.rev_by = if id == "brooks_narrow_or" { usize::MAX } else { 0 }; }
            if id != "brooks_narrow_or" && ei.is_none() { s.rev_by = k + 2; }
            for (d, ep, px, why, amb) in std::mem::take(&mut s.done) { let mut z = day_trade(d, i, ep, i, px, why, "stop", false); if amb { z.reason.push_str(super::as51ts::AMB); } out.push(z); }
        }
        if let Some((d, _, ep, amb)) = s.pos { let mut z = day_trade(d, i, ep, i, prev, "square-off", "stop", false); if amb { z.reason.push_str(super::as51ts::AMB); } out.push(z); }
    }
    out
}

#[derive(Clone, Copy, Debug)]
struct Pos { d: f64, ei: usize, ep: f64, tgt: f64, amb: bool }
#[derive(Clone)]
struct W { lv: [f64; 2], tg: [f64; 2], pos: Option<Pos>, done: Vec<(Pos, f64)> }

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
                let Some(px) = reach(&g, q.tgt, q.d > 0.0) else { break };
                s.done.push((q, px));
                s.pos = None;
                ev.push(Ev { k: 1, px, up: q.d > 0.0 });
                g = Seg { a: px, b: g.b, gap: false };
                continue;
            }
            let Some((k, px)) = (0..2).find_map(|k| reach(&g, s.lv[k], k == 1).map(|px| (k, px))) else { break };
            let d = if k == 0 { 1.0 } else { -1.0 };
            s.pos = Some(Pos { d, ei: i, ep: px, tgt: s.tg[k], amb: false });
            s.lv = [f64::NAN; 2];
            ev.push(Ev { k: 0, px, up: d > 0.0 });
            g = Seg { a: px, b: g.b, gap: false };
        }
    }
    ev
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !INTRA.contains(&id) || to >= x.c.len() || from > to { return None; }
    if x.minutes.is_none() { return Some(vec![]); }
    if id != "brooks_gap20" { return Some(breakout(id, x, from, to, p)); }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (gap_bars, n) = (g("gap_bars").round() as u32, g("bar_min").round() as u16);
    let tick = x.market_tick();
    let mut out = vec![];
    for i in from..=to {
        let Some((_, _, m, v)) = crate::intraday_ep::day_bars(x, i, n) else { continue };
        let mut s = W { lv: [f64::NAN; 2], tg: [f64::NAN; 2], pos: None, done: vec![] };
        let (mut prev, mut ema, mut lrun, mut srun, mut thi, mut tlo) = (m[0].o, f64::NAN, 0u32, 0u32, f64::NAN, f64::NAN);
        for (k, b) in v.iter().enumerate() {
            let (amb, w) = ep6::walk_minutes(&m[b.a..b.b], prev, std::mem::replace(&mut s, W { lv: [f64::NAN; 2], tg: [f64::NAN; 2], pos: None, done: vec![] }), &|st: &mut W, sg: &[Seg]| walk(st, sg, i));
            s = w;
            for (q, px) in std::mem::take(&mut s.done) { let mut z = day_trade(q.d, q.ei, q.ep, i, px, "target", "limit", false); if amb || q.amb { z.reason.push_str(super::as51ts::AMB); } out.push(z); }
            if amb { if let Some(q) = s.pos.as_mut() { q.amb = true; } }
            prev = b.c;
            ema = if ema.is_nan() { b.c } else { ema + 2.0 / 21.0 * (b.c - ema) };
            lrun = if b.l > ema { lrun + 1 } else { 0 };
            srun = if b.h < ema { srun + 1 } else { 0 };
            thi = if lrun == 0 { f64::NAN } else if lrun == 1 { b.h } else { thi.max(b.h) };
            tlo = if srun == 0 { f64::NAN } else if srun == 1 { b.l } else { tlo.min(b.l) };
            s.lv = [f64::NAN; 2];
            if s.pos.is_none() && k + 1 < v.len() {
                if lrun >= gap_bars { s.lv[0] = ema + tick; s.tg[0] = thi; }
                if srun >= gap_bars { s.lv[1] = ema - tick; s.tg[1] = tlo; }
            }
            if k + 1 == v.len() { if let Some(q) = s.pos.take() { let mut z = day_trade(q.d, q.ei, q.ep, i, b.c, "square-off", "limit", false); if q.amb { z.reason.push_str(super::as51ts::AMB); } out.push(z); } }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    type B = (f64, f64, f64, f64);

    /// One SPY day (2020-01-08) plus a prior row, whose minutes are the given bars, one per minute from 09:30.
    fn ctx(bars: &[B]) -> (Ctx<'static>, &'static [Row]) {
        let mk = |d: &str| Row { ticker: "SPY".into(), date: d.into(), open: 100.0, high: 101.0, low: 99.0, close: 100.0, volume: None };
        let day = "2020-01-08";
        let rows: &'static [Row] = Box::leak(vec![mk("2020-01-07"), mk(day)].into_boxed_slice());
        let mut x = Ctx::new(rows, rows, &[]);
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("brooks{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
        std::fs::create_dir_all(&dir).unwrap();
        let head = "Date,Time,Open,High,Low,Close\n";
        let mut body = String::from(head);
        for (k, b) in bars.iter().enumerate() { let m = 570 + k; body.push_str(&format!("{day},{:02}:{:02},{},{},{},{}\n", m / 60, m % 60, b.0, b.1, b.2, b.3)); }
        std::fs::write(dir.join("T.m1idx.csv"), format!("Date,offset,bytes\n{day},{},{}\n", head.len(), body.len() - head.len())).unwrap();
        std::fs::write(dir.join("T.m1.csv"), &body).unwrap();
        x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(dir.to_str().unwrap(), "T").unwrap())));
        (x, rows)
    }
    fn is(z: &Trade, d: f64, ep: f64, xp: f64, why: &str) { assert!(z.dir == d && (z.legs[0].px - ep).abs() < 1e-9 && (z.exit_px - xp).abs() < 1e-9 && z.reason == why, "{z:?}"); }
    /// 21 five-minute bars of a steady climb (every minute flat at 100 + 0.1 k for bar k): bars 1-20 never touch the EMA (bar 0 equals it), so the run is 20 after bar 20.
    fn climb() -> (Vec<B>, f64) {
        let mut v = vec![];
        let (mut ema, mut last) = (0.0, 0.0);
        for k in 0..21 { let p = 100.0 + 0.1 * k as f64; ema = if k == 0 { p } else { ema + 2.0 / 21.0 * (p - ema) }; last = p; for _ in 0..5 { v.push((p, p, p, p)); } }
        let _ = last;
        (v, ema)
    }

    /// After 20 gap bars the buy limit sits at EMA + 1 tick for the next bar; a dip through it fills there, and a later gap above the trend high (102.0) takes the target at the open.
    #[test]
    fn pullback_entry_and_trend_high_target() {
        let (mut v, ema) = climb();
        v.extend([(101.9, 101.9, 100.0, 100.5), (100.5, 100.5, 100.5, 100.5), (100.5, 100.5, 100.5, 100.5), (100.5, 100.5, 100.5, 100.5), (100.5, 100.5, 100.5, 100.5)]);
        v.extend((0..5).map(|_| (102.2, 102.2, 102.2, 102.2)));
        let (x, _r) = ctx(&v);
        let t = run("brooks_gap20", &x, 1, 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1, "{t:?}");
        is(&t[0], 1.0, ema + 0.01, 102.2, "target");
    }
    /// With no pullback the order never fills: no trade. A fill with no target is closed at the last bar's close.
    #[test]
    fn no_pullback_no_trade_and_square_off() {
        let (mut v, ema) = climb();
        v.extend((0..5).map(|_| (102.1, 102.1, 102.1, 102.1)));
        let (x, _r) = ctx(&v);
        assert!(run("brooks_gap20", &x, 1, 1, &Params::new()).unwrap().is_empty());
        let (mut v, _) = climb();
        v.extend([(101.9, 101.9, 100.0, 100.5), (100.5, 100.5, 100.5, 100.5), (100.5, 100.5, 100.5, 100.5), (100.5, 100.5, 100.5, 100.5), (100.5, 100.5, 100.5, 100.5)]);
        let (x, _r) = ctx(&v);
        let t = run("brooks_gap20", &x, 1, 1, &Params::new()).unwrap();
        is(&t[0], 1.0, ema + 0.01, 100.5, "square-off");
    }

    /// K1_BR_OUT=<csv> VAULT_US=.. VAULT_IDX=.. VAULT_M1_DIR=.. cargo test --release k1_brooks_dump -- --ignored; then
    /// authors/titles-1030/K1w/cmp_ref.py k1_brooks_ref. Every trade of the rule (default and two labelled options) on the minute tickers.
    #[test]
    #[ignore]
    fn k1_brooks_dump() {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K1_BR_OUT").unwrap()).unwrap());
        for (file, t) in [("VAULT_US", "SPY"), ("VAULT_US", "SPX"), ("VAULT_IDX", "NIFTY 50"), ("VAULT_IDX", "NIFTYBANK")] {
            let rows = crate::load_csv(&std::env::var(file).unwrap()).unwrap().remove(t).unwrap();
            let mut x = Ctx::new(&rows, &rows, &[]);
            x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(&std::env::var("VAULT_M1_DIR").unwrap(), t).unwrap())));
            let from = rows.partition_point(|r| r.date.as_str() < x.minutes.unwrap().first());
            for (id, kv) in [("brooks_gap20", ""), ("brooks_gap20", "gap_bars=12"), ("brooks_gap20", "bar_min=3")] {
                let mut p = Params::new();
                if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
                for z in run(id, &x, from, rows.len() - 1, &p).unwrap() {
                    writeln!(f, "{id}{}{kv},{t},{},{},{},{},{},\"{}\",{}", if kv.is_empty() { "" } else { "|" }, z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap();
                }
            }
        }
    }

    /// Five prior rows (range 2) and two minute days: 7 Jan is flat 99.9-100.1, 8 Jan is `bars`.
    fn two(bars: &[B]) -> Ctx<'static> {
        let rows: &'static [Row] = Box::leak((2..9).map(|d| Row { ticker: "SPY".into(), date: format!("2020-01-0{d}"), open: 100.0, high: 101.0, low: 99.0, close: 100.0, volume: None }).collect::<Vec<_>>().into_boxed_slice());
        let mut x = Ctx::new(rows, rows, &[]);
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("brooks-b{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
        std::fs::create_dir_all(&dir).unwrap();
        let head = "Date,Time,Open,High,Low,Close\n";
        let mut body = String::from(head);
        let mut index = String::from("Date,offset,bytes\n");
        let flat = [(100.0, 100.1, 99.9, 100.0); 5];
        for (day, v) in [("2020-01-07", &flat[..]), ("2020-01-08", bars)] {
            let at = body.len();
            for (k, b) in v.iter().enumerate() { let m = 570 + k; body.push_str(&format!("{day},{:02}:{:02},{},{},{},{}\n", m / 60, m % 60, b.0, b.1, b.2, b.3)); }
            index.push_str(&format!("{day},{at},{}\n", body.len() - at));
        }
        std::fs::write(dir.join("T.m1idx.csv"), index).unwrap();
        std::fs::write(dir.join("T.m1.csv"), &body).unwrap();
        x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(dir.to_str().unwrap(), "T").unwrap())));
        x
    }
    fn five(b: B) -> Vec<B> { vec![b; 5] }

    #[test]
    fn narrow_range_breakout_reverses_once() {
        // range 99.8-100.2 (0.4 < 30% of 2.0): long at 100.21, reversed at 99.79, stopped at 100.21 with no third entry
        let mut v = five((100.0, 100.2, 99.8, 100.0));
        for p in [100.0, 100.3, 99.7, 100.3, 99.7] { v.extend(five((p, p, p, p))); }
        let t = run("brooks_narrow_or", &two(&v), 6, 6, &Params::from([("or_bars".into(), 1.0), ("adr_days".into(), 5.0)])).unwrap();
        assert_eq!(t.len(), 2, "{t:?}");
        is(&t[0], 1.0, 100.3, 99.7, "reversal");
        is(&t[1], -1.0, 99.7, 100.3, "stop");
    }

    #[test]
    fn gap_first_bar_breaks_out_and_reverses_on_the_next_bar() {
        let mut v = vec![(101.0, 101.0, 101.0, 101.0), (101.0, 101.5, 101.0, 101.5), (101.5, 101.5, 101.5, 101.5), (101.5, 101.5, 101.5, 101.5), (101.5, 101.5, 101.5, 101.5)];
        v.extend(five((101.5, 101.6, 101.5, 101.6))); // entry 101.51
        v.extend(five((100.9, 100.9, 100.9, 100.9))); // next bar gaps through the stop 100.99
        let t = run("brooks_gap_first_bar", &two(&v), 6, 6, &Params::new()).unwrap();
        assert_eq!(t.len(), 2, "{t:?}");
        is(&t[0], 1.0, 101.51, 100.9, "reversal");
        is(&t[1], -1.0, 100.9, 100.9, "square-off");
    }

    /// Five prior rows (range 2) and two minute days: 7 Jan is flat 99.9-100.1, 8 Jan is `bars`.
    fn two(bars: &[B]) -> Ctx<'static> {
        let rows: &'static [Row] = Box::leak((2..9).map(|d| Row { ticker: "SPY".into(), date: format!("2020-01-0{d}"), open: 100.0, high: 101.0, low: 99.0, close: 100.0, volume: None }).collect::<Vec<_>>().into_boxed_slice());
        let mut x = Ctx::new(rows, rows, &[]);
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("brooks-b{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
        std::fs::create_dir_all(&dir).unwrap();
        let head = "Date,Time,Open,High,Low,Close\n";
        let mut body = String::from(head);
        let mut index = String::from("Date,offset,bytes\n");
        let flat = [(100.0, 100.1, 99.9, 100.0); 5];
        for (day, v) in [("2020-01-07", &flat[..]), ("2020-01-08", bars)] {
            let at = body.len();
            for (k, b) in v.iter().enumerate() { let m = 570 + k; body.push_str(&format!("{day},{:02}:{:02},{},{},{},{}\n", m / 60, m % 60, b.0, b.1, b.2, b.3)); }
            index.push_str(&format!("{day},{at},{}\n", body.len() - at));
        }
        std::fs::write(dir.join("T.m1idx.csv"), index).unwrap();
        std::fs::write(dir.join("T.m1.csv"), &body).unwrap();
        x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(dir.to_str().unwrap(), "T").unwrap())));
        x
    }
    fn five(b: B) -> Vec<B> { vec![b; 5] }

    #[test]
    fn narrow_range_breakout_reverses_once() {
        // range 99.8-100.2 (0.4 < 30% of 2.0): long at 100.21, reversed at 99.79, stopped at 100.21 with no third entry
        let mut v = five((100.0, 100.2, 99.8, 100.0));
        for p in [100.0, 100.3, 99.7, 100.3, 99.7] { v.extend(five((p, p, p, p))); }
        let t = run("brooks_narrow_or", &two(&v), 6, 6, &Params::from([("or_bars".into(), 1.0), ("adr_days".into(), 5.0)])).unwrap();
        assert_eq!(t.len(), 2, "{t:?}");
        is(&t[0], 1.0, 100.3, 99.7, "reversal");
        is(&t[1], -1.0, 99.7, 100.3, "stop");
    }

    #[test]
    fn gap_first_bar_breaks_out_and_reverses_on_the_next_bar() {
        let mut v = vec![(101.0, 101.0, 101.0, 101.0), (101.0, 101.5, 101.0, 101.5), (101.5, 101.5, 101.5, 101.5), (101.5, 101.5, 101.5, 101.5), (101.5, 101.5, 101.5, 101.5)];
        v.extend(five((101.5, 101.6, 101.5, 101.6))); // entry 101.51
        v.extend(five((100.9, 100.9, 100.9, 100.9))); // next bar gaps through the stop 100.99
        let t = run("brooks_gap_first_bar", &two(&v), 6, 6, &Params::new()).unwrap();
        assert_eq!(t.len(), 2, "{t:?}");
        is(&t[0], 1.0, 101.51, 100.9, "reversal");
        is(&t[1], -1.0, 100.9, 100.9, "square-off");
    }
}
