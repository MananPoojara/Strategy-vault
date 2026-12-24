//! Lane K1 (17 Dec 2026, D042193): Mike Bellafiore, "The PlayBook" (2013), ch.10 GMan's Pullback Trade, pdf pp.400-406, 409.
//! Book id `bellpb`. NIFTY futures minutes (they carry volume; SPY minutes do not) built into 15-minute bars. A drive on above-average volume in the direction of the higher-timeframe trend, then a
//! lower-volume pullback of at least four bars; buy the first bar that closes above the pullback trend line, stop under the pullback low, half off at the drive high, the rest at breakeven or the close.
//! Shorts are the mirror. Live on NIFTY 50 / NIFTYBANK futures (four counted readings). Independent reference: authors/titles-1030/K1w/k1_pb_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::Bar1;

pub const BOOK: &str = "bellpb";

const NOTE: &str = "[Declared readings] The book gives GMan's rule as practised, with four worked trades and the author's remark that about one trade in five wins; none of it is shown as a result of this card. Four counted unstated readings (R4 #404, REV-1217f): (1) the opening drive is the first four 15-minute bars of the session, an up drive when the fourth close is above the session open, on a volume per bar above the mean of the same bars over the previous ten sessions (at least five); (2) the higher-timeframe trend is the daily close of the previous session against the close ten sessions earlier; (3) the pullback trend line runs from the drive high through the highest high of the pullback bars so far; (4) the second target (the break of the bigger trend line) is replaced by a breakeven stop on the second half and a close at the end of the session. The printed second try after a full stop-out (never a third) is coded: it re-runs the same rule from the bar after the stop with the line redrawn through the pullback highs and the stop under the new pullback low. NIFTY futures replace the single stocks (labelled adaptation, R4 #476, not counted). Conventions (#404), not counted: the pullback is at least four bars after the drive high and its mean volume per bar is below the drive's; a bar that trades above the drive high ends the day; the entry is the close of the first bar that closes above the line while below the drive high; the stop is a tick under the lowest low of the pullback; half exits at the drive high (a minute that opens through it fills at its open), then the stop of the rest moves to the entry; on a minute the stop is taken before the target; the rest is closed at the session's last close; the raw futures minutes are used (no roll inside a day).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "bellafiore_gman_pullback", name: "Bellafiore GMan pullback: buy the close above the pullback trend line after a high-volume drive, stop under the pullback, half off at the drive high", group: "Bellafiore PlayBook · GMan pullback",
        session: 0, dir: "Both", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\\\"a powerful opening drive with above-average volume ... in direction of the trend of, say, your hourly chart ... a lower-volume pullback with at least four candlestick bars\\\" (p.400)",
            "E|\\\"the bar has to close outside of the trend line to enter the trade\\\" (p.400)",
            "X|\\\"the stop loss just below the swing low. The first target is near the previous swing high. The second target is the break of the trend line\\\" (p.400)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "bellafiore_gman_pullback").then_some(("bellafiore_gman_pullback", "Bellafiore GMan pullback", "The PlayBook"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == "bellafiore_gman_pullback").then(|| vec![pd("drive", "Drive length, 15-minute bars (4) [labelled]", 4., 2., 8., 1.),
        pd("pb", "Pullback bars at least (4)", 4., 4., 8., 1.)])
}

/// One session of a long setup on negated-for-short minute bars: up to two tries (the book's second try after a stop, never a third);
/// returns the trades (entry minute index, entry px, exits (minute index, px, weight)).
fn day_long(m: &[Bar1], vol: &[f64], bars: &[crate::intraday_ep::BarN], drive: usize, pb: usize, tick: f64, dvol: f64) -> Vec<(usize, f64, Vec<(usize, f64, f64)>)> {
    let n = bars.len();
    let mut res = vec![];
    if n < drive + pb + 2 || !(bars[drive - 1].c > bars[0].o) { return res; }
    let bv = |k: usize| -> f64 { vol[bars[k].a..bars[k].b].iter().sum() };
    let dmean: f64 = (0..drive).map(bv).sum::<f64>() / drive as f64;
    if !(dmean > dvol) { return res; }
    let mut dk = 0; let mut dh = bars[0].h;
    for k in 1..drive { if bars[k].h > dh { dh = bars[k].h; dk = k; } }
    let mut j = drive;
    while j < n {
        if bars[j].h > dh { return res; }
        let nb = j - dk - 1;
        if nb >= pb {
            let (mut pk, mut ph) = (dk + 1, bars[dk + 1].h);
            let mut sl = bars[dk + 1].l;
            for k in dk + 1..j { if bars[k].h > ph { ph = bars[k].h; pk = k; } if bars[k].l < sl { sl = bars[k].l; } }
            let pmean: f64 = (dk + 1..j).map(bv).sum::<f64>() / nb as f64;
            let line = dh + (ph - dh) / (pk - dk) as f64 * (j - dk) as f64;
            if pmean < dmean && bars[j].c > line {
                let (ep, stop) = (bars[j].c, sl - tick);
                if !(ep < dh) || !(ep > stop) { return res; }
                // manage from the minute after the bar's close
                let mut ex: Vec<(usize, f64, f64)> = vec![];
                let (mut a_open, mut b_open, mut st) = (true, true, stop);
                let last = m.len() - 1;
                let mut target = false;
                let mut xk = last;
                for k in bars[j].b..m.len() {
                    let z = &m[k];
                    if z.o <= st { if a_open { ex.push((k, z.o, 0.5)); } if b_open { ex.push((k, z.o, 0.5)); } a_open = false; b_open = false; xk = k; break; }
                    if z.l <= st { if a_open { ex.push((k, st, 0.5)); } if b_open { ex.push((k, st, 0.5)); } a_open = false; b_open = false; xk = k; break; }
                    if a_open && z.h >= dh { ex.push((k, z.o.max(dh), 0.5)); a_open = false; st = ep.max(st); target = true; }
                }
                if a_open || b_open { let rest = 0.5 * (a_open as u8 as f64 + b_open as u8 as f64); ex.push((last, m[last].c, rest)); }
                res.push((bars[j].b - 1, ep, ex));
                // a second try only after a full stop-out (no target taken), from the bar after the stop
                if res.len() == 2 || target || xk == last { return res; }
                let kx = (0..n).find(|&q| bars[q].a <= xk && xk < bars[q].b).unwrap_or(n - 1);
                j = kx + 1;
                continue;
            }
        }
        j += 1;
    }
    res
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != "bellafiore_gman_pullback" || to >= x.c.len() || from > to { return None; }
    let Some(f) = x.fut else { return Some(vec![]) };
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (drive, pb) = (g("drive").round() as usize, g("pb").round() as usize);
    let tick = x.market_tick();
    let mut out = vec![];
    let mut hist: Vec<f64> = vec![]; // the drive's volume per bar of each earlier session
    for i in 0..=to {
        let r = &x.r[i];
        let Some((m, mv)) = f.fut_day(&r.date) else { continue };
        let (open, close) = (crate::intraday::session_open(&r.ticker, &r.date), crate::intraday_ep::session_close(&r.ticker));
        let bars = crate::intraday_ep::nbars(&m, open, 15, close);
        if bars.len() < drive { continue; }
        let dv = (0..drive).map(|k| mv[bars[k].a..bars[k].b].iter().sum::<f64>()).sum::<f64>() / drive as f64;
        let base = if hist.len() >= 5 { Some(hist[hist.len().saturating_sub(10)..].iter().sum::<f64>() / hist[hist.len().saturating_sub(10)..].len() as f64) } else { None };
        hist.push(dv);
        let (Some(base), true, true) = (base, i >= from, i >= 11) else { continue };
        for dir in [1.0, -1.0] {
            if dir > 0.0 && !(x.c[i - 1] > x.c[i - 11]) { continue; }
            if dir < 0.0 && !(x.c[i - 1] < x.c[i - 11]) { continue; }
            let (mm, bb): (Vec<Bar1>, Vec<crate::intraday_ep::BarN>) = if dir > 0.0 { (m.clone(), bars.clone()) } else {
                (m.iter().map(|z| Bar1 { m: z.m, o: -z.o, h: -z.l, l: -z.h, c: -z.c }).collect(),
                 bars.iter().map(|z| crate::intraday_ep::BarN { s: z.s, e: z.e, o: -z.o, h: -z.l, l: -z.h, c: -z.c, a: z.a, b: z.b }).collect()) };
            for (ei, ep, ex) in day_long(&mm, &mv, &bb, drive, pb, tick, base) {
                let last = ex.last().map(|e| (e.0, e.1));
                let ex: Vec<(f64, f64)> = ex.iter().map(|e| (dir * e.1, e.2)).collect();
                let w: f64 = ex.iter().map(|e| e.1).sum();
                let px = ex.iter().map(|e| e.0 * e.1).sum::<f64>() / w;
                let t = Trade { dir, legs: vec![Leg { i, px: dir * ep, w: 1.0 }], exit_i: i, exit_px: px, reason: "pullback".into(), entry_kind: "close", signal_i: i, open: false, exits: vec![] };
                let t = match last {
                    Some((k, p)) => {
                        let xat = crate::intraday::bar_at(&mm[k..=k], p, k + 1 == mm.len() && p == mm[k].c);
                        crate::intraday::filled_on(true, &r.ticker, t, (mm[ei].m, crate::intraday_ep::Fill::Close), xat)
                    }
                    None => t,
                };
                out.push((dir, t));
            }
        }
    }
    out.sort_by_key(|(d, t)| (t.legs[0].i, *d as i64)); // stable: the first try before the second
    Some(out.into_iter().map(|z| z.1).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intraday_ep::BarN;
    fn bar(k: usize, o: f64, h: f64, l: f64, c: f64) -> BarN { BarN { s: 0, e: 0, o, h, l, c, a: k, b: k + 1 } }
    #[test]
    fn pullback_breakout_buys_the_close_and_half_exits_at_the_drive_high() {
        // one minute per bar; drive of 2 bars up to 110, pullback of 4 bars, then a close above the line
        let rows = [(100.0, 105.0, 99.0, 104.0), (104.0, 110.0, 103.0, 109.0), (108.0, 109.0, 106.0, 107.0), (107.0, 108.5, 105.0, 106.0), (106.0, 108.0, 104.5, 105.0), (105.0, 107.5, 104.0, 106.0), (106.0, 108.0, 105.5, 107.9), (108.0, 111.0, 107.5, 110.5)];
        let m: Vec<Bar1> = rows.iter().enumerate().map(|(k, r)| Bar1 { m: k as u16, o: r.0, h: r.1, l: r.2, c: r.3 }).collect();
        let bars: Vec<BarN> = rows.iter().enumerate().map(|(k, r)| bar(k, r.0, r.1, r.2, r.3)).collect();
        let vol = vec![100.0, 100.0, 40.0, 40.0, 40.0, 40.0, 50.0, 50.0];
        let r = day_long(&m, &vol, &bars, 2, 4, 0.05, 50.0);
        let (ei, ep, ex) = r[0].clone();
        assert!(ei == 6 && (ep - 107.9).abs() < 1e-9, "{ei} {ep}");
        assert!((ex[0].1 - 110.0).abs() < 1e-9 && (ex[0].2 - 0.5).abs() < 1e-9, "{ex:?}");
    }
    #[test]
    fn no_trade_without_the_drive_volume() {
        let rows = [(100.0, 105.0, 99.0, 104.0), (104.0, 110.0, 103.0, 109.0), (108.0, 109.0, 106.0, 107.0)];
        let m: Vec<Bar1> = rows.iter().enumerate().map(|(k, r)| Bar1 { m: k as u16, o: r.0, h: r.1, l: r.2, c: r.3 }).collect();
        let bars: Vec<BarN> = rows.iter().enumerate().map(|(k, r)| bar(k, r.0, r.1, r.2, r.3)).collect();
        assert!(day_long(&m, &[100.0, 100.0, 40.0], &bars, 2, 4, 0.05, 50.0).is_empty());
    }
    /// K1_PB_OUT=<csv> VAULT_US=.. VAULT_IDX=.. VAULT_M1_DIR=.. cargo test --release k1_pb_dump -- --ignored; then
    /// authors/titles-1030/K1w/cmp_ref.py k1_pb_ref. Every trade of the rule (default and two labelled options) on NIFTY 50 futures minutes.
    #[test]
    #[ignore]
    fn k1_pb_dump() {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K1_PB_OUT").unwrap()).unwrap());
        let dir = std::env::var("VAULT_M1_DIR").unwrap();
        for (file, t) in [("VAULT_IDX", "NIFTY 50"), ("VAULT_IDX", "NIFTYBANK")] {
            let rows = crate::load_csv(&std::env::var(file).unwrap()).unwrap().remove(t).unwrap();
            let mut x = Ctx::new(&rows, &rows, &[]);
            x.fut = crate::intraday::Minutes::scan_fut(&format!("{dir}/{}.FUT1.m1.csv", t.replace(' ', "_"))).map(|m| &*Box::leak(Box::new(m)));
            let from = 0;
            for (id, kv) in [("bellafiore_gman_pullback", ""), ("bellafiore_gman_pullback", "drive=3"), ("bellafiore_gman_pullback", "pb=5")] {
                let mut p = Params::new();
                if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
                for z in run(id, &x, from, rows.len() - 1, &p).unwrap() {
                    writeln!(f, "{id}{}{kv},{t},{},{},{},{},{},\"{}\",{}", if kv.is_empty() { "" } else { "|" }, z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap();
                }
            }
        }
    }
}
