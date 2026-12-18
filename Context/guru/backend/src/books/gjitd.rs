//! Lane K4 (17 Dec 2026, D017481; lead order 05:56 after the latest audit): Ashwani Gujral and Rachana Vaidya, How to Make Money in Intraday Trading (Vision Books 2018), entry tactic 2 'minor pullback
//! midway in a strong trend' with the 8-period moving average exit (pdf pp.149-150, 154-155, 163, 165). Book id `gjitd`. HELD: six counted labelled choices (R4 #339, #484); the code and the independent reference
//! (authors/catalog-1214/k4/gjitd_ref.py) are kept, no result is published and the card is not admitted to the minute routing.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;
use crate::intraday_ep6::{walk_minutes, Ev, Seg};

pub const BOOK: &str = "gjitd";
pub const ID: &str = "gjitd_pullback_8ma";

const NOTE: &str = "[HELD: 6 counted labelled choices (R4 #339, #484) + declared adaptation (R4 #340)] The book prints (pdf pp.149-150, 154-155, 163, 165): in an uptrend (the price above the 20-period average, the best uptrends with the 200-period average below the 20) enter long above the high of the bearish candle (the minor pullback), the initial stop below the low of the entry bar (a downtrend mirrors: short below the low of the bullish candle, stop above the entry bar's high); keep the position while the candles keep closing above the 8-period average (below it in a downtrend). Counted choices: (1) the trend test is close above the 20-period average and the 20 above the 200 (short: the mirror), the book's 'best uptrends'; (2) the averages are simple, of the 5-minute close, and run on continuous 5-minute bars across sessions (the 200-period average needs three sessions); (3) the bar interval is five minutes (the book's examples, 3 to 15 allowed); (4) the stop is one tick beyond the entry bar's extreme (the book's 'buffer' is not sized) and is set when the entry bar closes; (5) the order for the candle's high works for the next bar only and the exit on the close beyond the 8-period average starts at the entry bar's close; (6) a position still open at the session's last bar is closed there (R4 #486b). Not counted (R4 #404/#479): fills inside a minute by the engine's minute walk; session-aligned 5-minute bars of the vault's minutes. HELD: more than four counted, so no result is shown. NIFTY 50 / NIFTY BANK front-month futures minutes (labelled adaptation of the NSE stocks and index futures the book trades, R4 #476).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Gujral minor pullback in a 20/200-average trend: buy above the high of the bearish candle, stop under the entry bar, exit on a close under the 8-period average", group: "Gujral & Vaidya · intraday tactic 2",
        session: 0, dir: "Both", status: Status::NotTestable("Withheld (R4 #339 / #484): six counted labelled choices (the trend test, the averages' type and continuity, the bar interval, the stop's buffer and timing, the order's life and the exit start, the session-close exit). The code and its independent reference are kept; no result is shown."),
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|uptrend: the price above the 20-period average, the 20 above the 200 (downtrend mirrors) (pdf pp.149-150)",
            "E|buy above the high of the bearish candle (short: below the low of the bullish candle) (pdf pp.154-155)",
            "X|initial stop below the low of the entry bar; hold while the candles close above the 8-period average (pdf pp.155, 163, 165)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((ID, "Gujral minor pullback", "Gujral")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == ID).then(|| vec![pd("bar_min", "Bar length, minutes (5)", 5., 3., 15., 1.), pd("exit_ma", "Exit average length (printed 8)", 8., 3., 20., 1.)])
}

#[derive(Clone, Copy, Debug)]
struct Pos { d: f64, ei: usize, ep: f64, stop: f64, amb: bool }
#[derive(Clone)]
struct W { lv: [f64; 2], pos: Option<Pos>, done: Vec<(Pos, f64)> }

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
                let up = q.d > 0.0;
                let Some(px) = reach(&g, q.stop, !up) else { break };
                s.done.push((q, px));
                s.pos = None;
                ev.push(Ev { k: 1, px, up: !up });
                g = Seg { a: px, b: g.b, gap: false };
                continue;
            }
            let Some((k, px)) = (0..2).find_map(|k| reach(&g, s.lv[k], k == 0).map(|px| (k, px))) else { break };
            let d = if k == 0 { 1.0 } else { -1.0 };
            s.pos = Some(Pos { d, ei: i, ep: px, stop: f64::NAN, amb: false });
            s.lv = [f64::NAN; 2];
            ev.push(Ev { k: 0, px, up: d > 0.0 });
            g = Seg { a: px, b: g.b, gap: false };
        }
    }
    ev
}
fn blank() -> W { W { lv: [f64::NAN; 2], pos: None, done: vec![] } }
fn sma(c: &[f64], n: usize) -> f64 { if c.len() < n { f64::NAN } else { let mut s = 0.0; for v in &c[c.len() - n..] { s += v; } s / n as f64 } }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || to >= x.c.len() || from > to { return None; }
    if x.minutes.is_none() { return Some(vec![]); }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (n, em) = (g("bar_min").round() as u16, g("exit_ma").round() as usize);
    let tick = x.market_tick();
    let mut out = vec![];
    for i in from..=to {
        let Some((_, _, m, v)) = crate::intraday_ep::day_bars(x, i, n) else { continue };
        // closes of the sessions before, continuous, as many as the 200-period average needs
        let mut hist: Vec<f64> = vec![];
        let mut back = vec![];
        let mut j = i;
        while j > 0 && back.iter().map(|b: &Vec<f64>| b.len()).sum::<usize>() < 200 && i - j < 8 { j -= 1; if let Some((_, _, _, vb)) = crate::intraday_ep::day_bars(x, j, n) { back.push(vb.iter().map(|b| b.c).collect()); } }
        for b in back.iter().rev() { hist.extend_from_slice(b); }
        let mut s = blank();
        let mut prev = m[0].o;
        for (k, b) in v.iter().enumerate() {
            let (amb, w) = walk_minutes(&m[b.a..b.b], prev, std::mem::replace(&mut s, blank()), &|st: &mut W, sg: &[Seg]| walk(st, sg, i));
            s = w;
            for (q, px) in std::mem::take(&mut s.done) { let mut z = day_trade(q.d, q.ei, q.ep, i, px, "stop", "stop", false); if amb || q.amb { z.reason.push_str(super::as51ts::AMB); } out.push(z); }
            if amb { if let Some(q) = s.pos.as_mut() { q.amb = true; } }
            prev = b.c;
            hist.push(b.c);
            if let Some(q) = s.pos.as_mut() {
                if q.stop.is_nan() { q.stop = if q.d > 0.0 { b.l - tick } else { b.h + tick }; }
            }
            let (m8, m20, m200) = (sma(&hist, em), sma(&hist, 20), sma(&hist, 200));
            if let Some(q) = s.pos {
                if (q.d > 0.0 && b.c < m8) || (q.d < 0.0 && b.c > m8) {
                    let mut z = day_trade(q.d, q.ei, q.ep, i, b.c, "close beyond the 8-period average", "stop", false); if q.amb { z.reason.push_str(super::as51ts::AMB); } out.push(z); s.pos = None;
                }
            }
            s.lv = [f64::NAN; 2];
            if s.pos.is_none() && k + 1 < v.len() {
                if b.c > m20 && m20 > m200 && b.c < b.o { s.lv[0] = b.h; }
                if b.c < m20 && m20 < m200 && b.c > b.o { s.lv[1] = b.l; }
            }
            if k + 1 == v.len() { if let Some(q) = s.pos.take() { let mut z = day_trade(q.d, q.ei, q.ep, i, b.c, "square-off", "stop", false); if q.amb { z.reason.push_str(super::as51ts::AMB); } out.push(z); } }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// K4_GJ_OUT=<csv> VAULT_US=.. VAULT_IDX=.. VAULT_M1_DIR=.. cargo test --release k4_gj_dump -- --ignored; then authors/catalog-1214/k4/cmp_gjitd.py <csv> "NIFTY 50,NIFTYBANK".
    #[test]
    #[ignore]
    fn k4_gj_dump() {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K4_GJ_OUT").unwrap()).unwrap());
        for (file, t) in [("VAULT_IDX", "NIFTY 50"), ("VAULT_IDX", "NIFTYBANK")] {
            let rows = crate::load_csv(&std::env::var(file).unwrap()).unwrap().remove(t).unwrap();
            let mut x = Ctx::new(&rows, &rows, &[]);
            x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(&std::env::var("VAULT_M1_DIR").unwrap(), t).unwrap())));
            let from = rows.partition_point(|r| r.date.as_str() < x.minutes.unwrap().first());
            for (id, kv) in [(ID, ""), (ID, "exit_ma=5")] {
                let mut p = Params::new();
                if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
                for z in run(id, &x, from, rows.len() - 1, &p).unwrap() {
                    writeln!(f, "{id}{}{kv},{t},{},{},{},{},{},\"{}\",{}", if kv.is_empty() { "" } else { "|" }, z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap();
                }
            }
        }
    }
}
