//! Lane K4 (17 Dec 2026, D044900), rebuilt by lane K6 (R4 #1093): Brian Shannon, "Technical Analysis Using Multiple Timeframes" (2008), the trend-alignment trade (ch.12 pp.118-125, ch.7 pdf p.72 = printed p.58,
//! ch.16 pp.171-178, checklist pp.193-194; moving-average table p.106). Long when the daily 10/20/50 averages are stacked and rising; buy the first 10-minute higher high through short-term
//! resistance when the supply above is at least three times the risk; stop under the latest 30-minute higher low; exit on a violation of the 10-minute higher low or on the 10-minute 20/50
//! average cross. Held over nights. Book id `tamnt`. Independent reference authors/catalog-1214/k4/tamnt_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, Bar1};

pub const BOOK: &str = "tamnt";
const ID: &str = "tamnt_trend_alignment";

const NOTE: &str = "[4 counted unstated readings (R4 #1093) + declared adaptation (R4 #340)] The book prints (ch.12 p.118, p.124, p.120, p.125, p.106, pdf p.72 = printed p.58, pp.193-194; pdf page numbers): trade 'above the rising 10-, 20- and 50-day moving averages, with the moving averages stacked above each other 10>20>50'; 'Once the stock has broken past the short-term level of resistance and has established a higher high, it is time to buy!'; 'If the amount of potential profit is at least three times greater than the level of perceived risk, then the trade setup is worth considering'; 'Stops on long positions should be placed just under the most recent higher low' (the 30-minute chart, p.120); 'if the stock violates the previous higher low on the 10-minute timeframe ... my cue to exit any remaining long shares' and 'when the 10-minute timeframe shows the first signs of indecision (short-term moving average crossing below intermediate-term moving average), I exit any remaining shares' (p.125; the 20 and 50 periods, p.106); the stop is raised to each new higher low (Figure 16.4, p.174). Rules as run: two ascending 10-minute swing lows, then the first 10-minute bar to reach the swing high made before the latest low; risk = entry minus the latest 30-minute swing low; exits at the higher of the latest 10-minute and 30-minute swing lows, or at the 10-minute close where the 20 average crosses under the 50 (both charts run on across days); a position is held over nights until one of these. Counted readings: (1) a swing high (low) is a bar strictly beyond the two bars on each side, on 10 and on 30 minutes (param pivot); (2) a rising average is above its value one day earlier, on the previous day's closes, simple averages; (3) the resistance for the three-to-one test is the highest high of the previous 20 days (param res; the 30-minute chart shows 15 to 20 days, pp.119-120), and an entry at or above it has no supply overhead and passes; (4) the fill is at the level, or at the open of a gap (param fill=1: the next 10-minute open). Not coded: partial sales, the time stop, the watch-list layer, the short mirror image (pp.134-141). The stop is checked from the bar after the entry bar (R4 #404). Adaptation: the book trades stocks; no stock minutes are held, so SPY minutes (R4 #476) and NIFTY 50 near-month futures minutes are used. A 10-minute entry bar closing at or below the stop leaves on that bar; a low that reaches the stop with a close back above it is not counted as a stop (SPY 10 of 395 trades, 2.5%; NIFTY futures 5 of 110, 4.5%).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Trend alignment: daily 10>20>50 rising, buy the first 10-minute higher high through resistance, stop under the latest higher low, trail", group: "Shannon · Technical Analysis Using Multiple Timeframes",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"trading above the rising 10-, 20- and 50-day moving averages, with the moving averages stacked above each other 10>20>50\" (p.118, p.193)",
            "F|\"If the amount of potential profit is at least three times greater than the level of perceived risk\" (pdf p.72, printed p.58)",
            "E|\"Once the stock has broken past the short-term level of resistance and has established a higher high, it is time to buy!\" (p.124)",
            "X|\"Stops on long positions should be placed just under the most recent higher low\" (p.120, 30-minute); exit on a violation of the previous higher low on the 10-minute timeframe or the short-term average crossing below the intermediate one (p.125)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((ID, "Trend-alignment trade", "Technical Analysis Using Multiple Timeframes")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == ID).then(|| vec![p("pivot", "Bars on each side of a swing high or low", 2., 1., 4., 1.), p("res", "Days whose highest high is the resistance for the 3-to-1 test", 20., 15., 60., 5.), p("fill", "0 = at the broken level; 1 = the next 10-minute open", 0., 0., 1., 1.)])
}

fn sma(c: &[f64], end: usize, n: usize) -> Option<f64> { (end + 1 >= n).then(|| c[end + 1 - n..=end].iter().sum::<f64>() / n as f64) }

/// 10-minute bars (bucket from the session open, open, high, low, close) of one session's minutes.
fn bars10(day: &[Bar1], open: u16) -> Vec<(u16, f64, f64, f64, f64)> {
    let mut bars: Vec<(u16, f64, f64, f64, f64)> = vec![];
    let mut last_k = u16::MAX;
    for z in day {
        let k = (z.m - open) / 10;
        if k != last_k { bars.push((k, z.o, z.h, z.l, z.c)); last_k = k; } else { let b = bars.last_mut().unwrap(); b.2 = b.2.max(z.h); b.3 = b.3.min(z.l); b.4 = z.c; }
    }
    bars
}

/// Is bar `j` of `v` a swing high (`up`) or low: strictly beyond the `n` bars on each side.
fn swing(v: &[f64], j: usize, n: usize, up: bool) -> bool {
    j >= n && j + n < v.len() && (1..=n).all(|d| if up { v[j] > v[j - d] && v[j] > v[j + d] } else { v[j] < v[j - d] && v[j] < v[j + d] })
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || to >= x.c.len() || from > to { return None; }
    if x.minutes.is_none() { return Some(vec![]); }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (n, res, next) = (g("pivot", 2.).round().max(1.) as usize, g("res", 20.).round().max(1.) as usize, g("fill", 0.) >= 0.5);
    let first = from.max(51);
    let mut out = vec![];
    // continuous 10-minute and completed 30-minute series across days
    let (mut h, mut l, mut c, mut h30, mut l30) = (vec![], vec![], vec![], vec![], Vec::<f64>::new());
    let (mut lows, mut low30): (Vec<(usize, f64)>, Option<f64>) = (vec![], None);
    let mut hi: Option<(usize, f64, bool)> = None; // swing high: bar, level, already reached since
    let mut pos: Option<(usize, f64, f64, f64)> = None; // entry day, entry price, 10-minute stop, 30-minute stop
    let mut pending: Option<(f64, f64)> = None; // next-open fill: 10-minute and 30-minute stops
    let trade = |e: usize, ep: f64, i: usize, xp: f64, why: &str, open: bool| { let mut t = day_trade(1.0, e, ep, i, xp, why, "stop", open); t.signal_i = e; t };
    for i in first.saturating_sub(10)..=to {
        let Some(m) = crate::intraday_w2b::day(x, i) else { continue };
        let open = crate::intraday::session_open(&x.r[i].ticker, &x.r[i].date);
        let day: Vec<Bar1> = m.iter().filter(|z| z.m >= open).copied().collect();
        if day.is_empty() { continue; }
        // daily filter and resistance from the previous days only
        let aligned = i >= first && {
            let e = i - 1;
            match (sma(&x.c, e, 10), sma(&x.c, e, 20), sma(&x.c, e, 50), sma(&x.c, e - 1, 10), sma(&x.c, e - 1, 20), sma(&x.c, e - 1, 50)) {
                (Some(a), Some(b), Some(d), Some(a0), Some(b0), Some(d0)) => a > b && b > d && a > a0 && b > b0 && d > d0,
                _ => false,
            }
        };
        let supply = x.h[i.saturating_sub(res)..i].iter().copied().fold(f64::MIN, f64::max);
        let mut part: Option<(u16, f64, f64)> = None; // the running 30-minute bar: bucket, high, low
        for &(bucket, o, bh, bl, bc) in &bars10(&day, open) {
            let b = bucket / 3;
            if part.is_some_and(|q| q.0 != b) {
                let q = part.take().unwrap();
                h30.push(q.1); l30.push(q.2);
                if l30.len() > n && swing(&l30, l30.len() - 1 - n, n, false) { low30 = Some(l30[l30.len() - 1 - n]); }
            }
            // pivots known at the start of this bar
            let t = c.len();
            if t > n {
                let j = t - 1 - n;
                if swing(&h, j, n, true) { hi = Some((j, h[j], h[j + 1..].iter().any(|&v| v >= h[j]))); }
                if swing(&l, j, n, false) { lows.push((j, l[j])); }
            }
            h.push(bh); l.push(bl); c.push(bc);
            let q = part.get_or_insert((b, bh, bl)); q.1 = q.1.max(bh); q.2 = q.2.min(bl);
            let mut fresh = false; // a next-open fill: its own bar is not tested against the exits
            let flat = pos.is_none();
            if let Some((s10, s30)) = pending.take() { if s30 < o && (o >= supply || supply - o >= 3. * (o - s30)) { pos = Some((i, o, s10, s30)); fresh = true; } }
            if let Some((e, ep, mut s10, mut s30)) = pos {
                if let Some(&(_, lv)) = lows.last() { s10 = s10.max(lv); }
                if let Some(lv) = low30 { s30 = s30.max(lv); }
                pos = Some((e, ep, s10, s30));
                let stop = s10.max(s30);
                if fresh {} else if bl <= stop { out.push(trade(e, ep, i, o.min(stop), "stop", false)); pos = None; }
                else if t >= 50 && sma(&c, t, 20) < sma(&c, t, 50) && sma(&c, t - 1, 20) >= sma(&c, t - 1, 50) { out.push(trade(e, ep, i, bc, "20/50 average cross", false)); pos = None; }
            } else if aligned && lows.len() >= 2 {
                if let (Some((hj, hv, false)), Some(s30)) = (hi, low30) {
                    let (l2, l1) = (lows[lows.len() - 1], lows[lows.len() - 2]);
                    if l2.1 > l1.1 && hj < l2.0 && bh >= hv {
                        let ep = o.max(hv);
                        if next { pending = Some((l2.1, s30)); }
                        else if s30 < ep && (ep >= supply || supply - ep >= 3. * (ep - s30)) { pos = Some((i, ep, l2.1, s30)); }
                    }
                }
            }
            // the entry bar: a close at or below the stop leaves on this bar
            if let Some((e, ep, s10, s30)) = pos {
                let stop = s10.max(s30);
                if flat && bc <= stop { out.push(trade(e, ep, i, if stop < ep { stop } else { bc }, "stop on the entry bar", false)); pos = None; }
            }
            if let Some(v) = hi.as_mut() { if bh >= v.1 { v.2 = true; } }
        }
        if let Some(q) = part { h30.push(q.1); l30.push(q.2); if l30.len() > n && swing(&l30, l30.len() - 1 - n, n, false) { low30 = Some(l30[l30.len() - 1 - n]); } }
    }
    if let Some((e, ep, ..)) = pos { out.push(trade(e, ep, to, x.c[to], "open", true)); }
    Some(out)
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && def.id == ID,
    label: "The book trades stocks on daily, 30-minute and 10-minute charts; no stock minutes are held, so the card runs on the 1-minute bars of SPY and on the NIFTY 50 near-month futures minutes (FUT1), as a declared adaptation (R4 #340, #476); every other instrument is refused.",
    basis: "Shannon, Technical Analysis Using Multiple Timeframes, pdf pp.72, 118-125, 193-194; independent check authors/catalog-1214/k4/tamnt_ref.py",
};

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
        let dir = std::env::temp_dir().join(format!("tamnt{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
        std::fs::create_dir_all(&dir).unwrap();
        let mut body = String::from("Date,Time,Open,High,Low,Close\n");
        for (k, b) in bars.iter().enumerate() { let m = 570 + k; body.push_str(&format!("{day},{:02}:{:02},{},{},{},{}\n", m / 60, m % 60, b.0, b.1, b.2, b.3)); }
        let start = "Date,Time,Open,High,Low,Close\n".len();
        std::fs::write(dir.join("T.m1idx.csv"), format!("Date,offset,bytes\n{day},{start},{}\n", body.len() - start)).unwrap();
        std::fs::write(dir.join("T.m1.csv"), &body).unwrap();
        x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(dir.to_str().unwrap(), "T").unwrap())));
        (x, rows)
    }
    #[test]
    fn the_card_runs_only_by_its_own_id() {
        assert!(matches!(catalogue()[0].status, Status::Live));
        let (x, _r) = ctx(&[(100.0, 101.0, 99.0, 100.0); 20]);
        assert!(run("other", &x, 0, 1, &Params::new()).is_none());
        // the helper has only two daily rows: no 50-day history, no trade
        assert!(run(ID, &x, 0, 1, &Params::new()).unwrap().is_empty());
    }
    #[test]
    fn swing_is_strict_on_both_sides() {
        assert!(swing(&[1., 2., 3., 2., 1.], 2, 2, true) && !swing(&[1., 3., 3., 2., 1.], 2, 2, true));
        assert!(!swing(&[1., 2., 3., 2., 1.], 2, 2, false) && !swing(&[1., 2., 3., 2.], 2, 2, true));
    }
    #[test]
    fn sma_needs_enough_history() { let c = [1.0, 2.0, 3.0, 4.0]; assert_eq!(sma(&c, 3, 4), Some(2.5)); assert_eq!(sma(&c, 2, 4), None); }

    /// K4_TAM_OUT=<csv> VAULT_US=.. VAULT_IDX=.. VAULT_M1_DIR=.. cargo test --release k4_tamnt_dump -- --ignored; then authors/catalog-1214/k4/cmp_tamnt.py.
    #[test]
    #[ignore]
    fn k4_tamnt_dump() {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K4_TAM_OUT").unwrap()).unwrap());
        for (file, t) in [("VAULT_US", "SPY"), ("VAULT_US", "SPX"), ("VAULT_IDX", "NIFTY 50")] {
            let rows = crate::load_csv(&std::env::var(file).unwrap()).unwrap().remove(t).unwrap();
            let mut x = Ctx::new(&rows, &rows, &[]);
            x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(&std::env::var("VAULT_M1_DIR").unwrap(), t).unwrap())));
            let from = rows.partition_point(|r| r.date.as_str() < x.minutes.unwrap().first());
            for z in run(ID, &x, from, rows.len() - 1, &Params::new()).unwrap() {
                writeln!(f, "{ID},{t},{},{},{},{},{},\"{}\",{}", z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap();
            }
        }
    }
}
