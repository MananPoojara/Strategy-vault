//! Lane K4 (17 Dec 2026, D033599; lead order 05:56 after the latest audit): Al Brooks, Trading Price Action Trading Ranges (Wiley 2012), Ch.13-14 the Twenty Gap Bar / first moving-average gap bar setup, with the book's
//! stop (Ch.27, Ch.29) and target (Ch.13-14). Book id `brgap`. HELD: six counted labelled choices (R4 #339, #484, #491); the code and the independent reference (authors/catalog-1214/k4/brgap_ref.py) are kept, no result is
//! published and the card is not admitted to the minute routing. A different rule from K1's brooks_gap20 (Trends book: the pullback limit at the EMA).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, Bar1};
use crate::intraday_ep6::{walk_minutes, Ev, Seg};

pub const BOOK: &str = "brgap";
pub const ID: &str = "brgap_first_gap_bar";

const NOTE: &str = "[HELD: 6 counted labelled choices (R4 #339, #484, #491) + declared adaptation (R4 #340)] The book prints (pdf pp.264-265, 270, 522, 550): after 20 or more consecutive bars that do not touch the 20-bar exponential moving average (the 'twenty gap bar' trend) the first bar whose high is below the average is the signal bar: buy one tick above the high of that bar (the mirror for shorts); a second entry is allowed if the first fails, never a third; the protective stop one tick beyond the signal bar; the first touch is a scalp for a test of the trend's extreme. Counted choices: (1) the exclusion 'no clear trend reversal before the pullback / not after a climax' has no objective definition and is dropped; (2) the exit is the test of the trend's extreme (the highest high of the trend; the other printed exits, the two-point bracket and the eight-tick money stop, are not run); (3) the setup stays armed after bars that touch the average until the first gap bar or the end of the session, and a second entry is the next gap bar after a stopped-out first entry; (4) an unfilled order is cancelled after the bar it was placed for; (5) a position still open is closed at the session's last bar (R4 #486b); (6) 'strong body' (the stop tightening after a strong entry bar, p.522) is read as a body of at least two thirds of the bar's range, in the trade's direction. Not counted (R4 #404/#479): the 20-bar EMA of the 5-minute close seeded at the session's first close, the 5-minute bars built from the vault's minutes, a gap bar is a bar wholly on one side of the average (the first bar with a low above the average counts toward the twenty), fills inside a minute by the engine's minute walk. HELD: more than four counted, so no result is shown. SPY minutes (SPY-only per R4 #476, as a labelled adaptation of the Emini).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Brooks first moving-average gap bar after 20 gap bars: buy stop one tick over the signal bar, stop one tick under it, target the trend extreme", group: "Brooks · Trading Ranges · 20 gap bars",
        session: 0, dir: "Both", status: Status::NotTestable("Withheld (R4 #339 / #484 / #491): six counted labelled choices (the dropped climax exclusion, the exit chosen among the printed ones, the setup window and the second entry, the unfilled-order cancellation, the session-close exit, the reading of a strong body). The code and its independent reference are kept; no result is shown."),
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|20 or more consecutive 5-minute bars none of which touches the 20-bar EMA; the first bar wholly beyond the average is the signal bar (pdf pp.264-265, 270)",
            "E|buy one tick above the high of the signal bar (short: one tick below its low); a second entry if the first fails, never a third (pdf pp.264-265)",
            "X|stop one tick beyond the signal bar (tightened after a strong entry bar); target a test of the trend's extreme (pdf pp.264, 270, 522, 550)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((ID, "Brooks first gap bar", "Brooks")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == ID).then(|| vec![pd("gap_bars", "Consecutive bars off the EMA that arm the setup (printed 20)", 20., 5., 40., 1.), pd("bar_min", "Bar length, minutes (5)", 5., 1., 15., 1.)])
}

#[derive(Clone, Copy, Debug)]
struct Pos { d: f64, ei: usize, ep: f64, stop: f64, tgt: f64, amb: bool }
#[derive(Clone)]
struct W { lv: [f64; 2], sstop: [f64; 2], tg: [f64; 2], pos: Option<Pos>, done: Vec<(Pos, f64, &'static str)> }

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
                let st = reach(&g, q.stop, !up).map(|p| (p, "stop", false));
                let tg = reach(&g, q.tgt, up).map(|p| (p, "target", true));
                let pick = match (st, tg) { (Some(a), Some(b)) => Some(if (a.0 - g.a).abs() <= (b.0 - g.a).abs() { a } else { b }), (a, b) => a.or(b) };
                let Some((px, why, _)) = pick else { break };
                s.done.push((q, px, why));
                s.pos = None;
                ev.push(Ev { k: 1, px, up: !up == (why == "stop") });
                g = Seg { a: px, b: g.b, gap: false };
                continue;
            }
            let Some((k, px)) = (0..2).find_map(|k| reach(&g, s.lv[k], k == 0).map(|px| (k, px))) else { break };
            let d = if k == 0 { 1.0 } else { -1.0 };
            s.pos = Some(Pos { d, ei: i, ep: px, stop: s.sstop[k], tgt: s.tg[k], amb: false });
            s.lv = [f64::NAN; 2];
            ev.push(Ev { k: 0, px, up: d > 0.0 });
            g = Seg { a: px, b: g.b, gap: false };
        }
    }
    ev
}
fn blank() -> W { W { lv: [f64::NAN; 2], sstop: [f64::NAN; 2], tg: [f64::NAN; 2], pos: None, done: vec![] } }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || to >= x.c.len() || from > to { return None; }
    if x.minutes.is_none() { return Some(vec![]); }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (gap_bars, n) = (g("gap_bars").round() as u32, g("bar_min").round() as u16);
    let tick = x.market_tick();
    let mut out = vec![];
    for i in from..=to {
        let Some((_, _, m, v)) = crate::intraday_ep::day_bars(x, i, n) else { continue };
        let mut s = blank();
        let (mut prev, mut ema) = (m[0].o, f64::NAN);
        // per direction: run of gap bars, armed, trend extreme, entries taken
        let (mut run_, mut armed, mut ext, mut taken, mut rext) = ([0u32; 2], [false; 2], [f64::NAN; 2], [0u32; 2], [f64::NAN; 2]);
        for (k, b) in v.iter().enumerate() {
            let had_pos = s.pos.is_some();
            let (amb, w) = walk_minutes(&m[b.a..b.b], prev, std::mem::replace(&mut s, blank()), &|st: &mut W, sg: &[Seg]| walk(st, sg, i));
            s = w;
            let _: &Bar1 = &m[b.a];
            for (q, px, why) in std::mem::take(&mut s.done) {
                let mut z = day_trade(q.d, q.ei, q.ep, i, px, why, "stop", false);
                if amb || q.amb { z.reason.push_str(super::as51ts::AMB); }
                out.push(z);
                let dk = if q.d > 0.0 { 0 } else { 1 };
                if why == "target" { armed[dk] = false; }
            }
            if amb { if let Some(q) = s.pos.as_mut() { q.amb = true; } }
            // a position filled in this bar: count the entry, tighten after a strong entry bar
            if let Some(q) = s.pos.as_mut() {
                if !had_pos {
                    let dk = if q.d > 0.0 { 0 } else { 1 };
                    taken[dk] += 1;
                    let body = (b.c - b.o) * q.d;
                    if b.h > b.l && body >= (2.0 / 3.0) * (b.h - b.l) {
                        let ns = if q.d > 0.0 { b.l - tick } else { b.h + tick };
                        q.stop = if q.d > 0.0 { q.stop.max(ns) } else { q.stop.min(ns) };
                    }
                }
            }
            prev = b.c;
            ema = if ema.is_nan() { b.c } else { ema + 2.0 / 21.0 * (b.c - ema) };
            let (above, below) = (b.l > ema, b.h < ema);
            let (last_k, nxt) = (k + 1 == v.len(), k + 1 < v.len());
            // the first bar of a direction's run extends the trend extreme; a bar that breaks the run keeps the trend armed
            run_[0] = if above { run_[0] + 1 } else { 0 };
            run_[1] = if below { run_[1] + 1 } else { 0 };
            for dk in 0..2 {
                let hit = if dk == 0 { above } else { below };
                let hv = if dk == 0 { b.h } else { b.l };
                let better = |a: f64, c: f64| if dk == 0 { a.max(c) } else { a.min(c) };
                if hit { rext[dk] = if run_[dk] == 1 || rext[dk].is_nan() { hv } else { better(rext[dk], hv) }; }
                if armed[dk] { ext[dk] = better(ext[dk], hv); }
                if run_[dk] >= gap_bars && !armed[dk] { armed[dk] = true; taken[dk] = 0; ext[dk] = rext[dk]; armed[1 - dk] = false; run_[1 - dk] = 0; }
                if armed[dk] && taken[dk] >= 2 && s.pos.is_none() { armed[dk] = false; }
            }
            s.lv = [f64::NAN; 2];
            if s.pos.is_none() && nxt {
                // the signal bar is wholly on the other side of the average from the armed trend
                if armed[0] && below && taken[0] < 2 { s.lv[0] = b.h + tick; s.sstop[0] = b.l - tick; s.tg[0] = ext[0]; }
                if armed[1] && above && taken[1] < 2 { s.lv[1] = b.l - tick; s.sstop[1] = b.h + tick; s.tg[1] = ext[1]; }
            }
            if last_k { if let Some(q) = s.pos.take() { let mut z = day_trade(q.d, q.ei, q.ep, i, b.c, "square-off", "stop", false); if q.amb { z.reason.push_str(super::as51ts::AMB); } out.push(z); } }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// K4_BRGAP_OUT=<csv> VAULT_US=.. VAULT_IDX=.. VAULT_M1_DIR=.. cargo test --release k4_brgap_dump -- --ignored; then authors/catalog-1214/k4/cmp_brgap.py <csv>.
    #[test]
    #[ignore]
    fn k4_brgap_dump() {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K4_BRGAP_OUT").unwrap()).unwrap());
        for (file, t) in [("VAULT_US", "SPY")] {
            let rows = crate::load_csv(&std::env::var(file).unwrap()).unwrap().remove(t).unwrap();
            let mut x = Ctx::new(&rows, &rows, &[]);
            x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(&std::env::var("VAULT_M1_DIR").unwrap(), t).unwrap())));
            let from = rows.partition_point(|r| r.date.as_str() < x.minutes.unwrap().first());
            for (id, kv) in [(ID, ""), (ID, "gap_bars=12")] {
                let mut p = Params::new();
                if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
                for z in run(id, &x, from, rows.len() - 1, &p).unwrap() {
                    writeln!(f, "{id}{}{kv},{t},{},{},{},{},{},\"{}\",{}", if kv.is_empty() { "" } else { "|" }, z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap();
                }
            }
        }
    }
}
