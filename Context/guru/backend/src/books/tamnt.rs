//! Lane K4 (17 Dec 2026, D044900; lead order 01:13): Brian Shannon, "Technical Analysis Using Multiple Timeframes" (2008), the trend-alignment trade (ch.12 pp.118-125, ch.7 p.71, ch.16 pp.171-178,
//! checklist pp.193-194; moving-average table p.106): long when the daily 10/20/50 averages are stacked and rising, buy the first 10-minute higher high through short-term
//! resistance, stop under the latest 30-minute higher low, exit on a violation of the 10-minute higher low or on the 10-minute 20/50 average cross. Book id `tamnt`. HELD again after
//! REV-1217d (R4 #486b: the unstated session-close exit and one-entry-a-day limit are counted, six readings): the printed 30-minute stop and 20/50 exit are kept as coded, the card is not in the
//! minute routing. Independent reference authors/catalog-1214/k4/tamnt_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, Bar1};

pub const BOOK: &str = "tamnt";
const ID: &str = "tamnt_trend_alignment";

const NOTE: &str = "[HELD: 6 counted readings (R4 #339, #486b) + declared adaptation (R4 #340)] The book prints (ch.12 p.118, p.124, p.120, p.125, p.106, p.71, pp.193-194): trade 'above the rising 10-, 20- and 50-day moving averages, with the moving averages stacked above each other 10>20>50'; 'Once the stock has broken past the short-term level of resistance and has established a higher high, it is time to buy!'; 'Stops on long positions should be placed just under the most recent higher low' (the 30-minute chart, p.120); 'if the stock violates the previous higher low on the 10-minute timeframe ... my cue to exit any remaining long shares' and 'when the 10-minute timeframe shows the first signs of indecision (short-term moving average crossing below intermediate-term moving average), I exit any remaining shares' (p.125; the 20 and 50 periods of the average table, p.106); the stop is raised to each new higher low (Figure 16.4, p.174); the short side is the stated mirror image (pp.134-141) and is not coded. Entry: the first 10-minute bar whose high reaches the latest confirmed 10-minute swing high, after two confirmed ascending 10-minute swing lows (the higher-low structure) with the swing high before the latest low; a confirmed 30-minute swing low below the entry gives the protective stop, raised to each later 30-minute low; exits: the stop, a 10-minute low at or under the latest confirmed 10-minute higher low, or the 10-minute close at which the 20-bar average crosses under the 50-bar average (the averages run across days on the minute files). Counted readings: (1) a swing pivot is a bar whose high (low) is strictly beyond the two bars on each side, on 10 and on 30 minutes, confirmed after the second following bar (no look-ahead); (2) a rising average is above its value one day earlier, on the previous day's closes, and the averages are simple; (3) the whole position is closed at the first exit, no partial exits; (4) the 3x reward-to-risk filter, the time stop and the stalking (watch-list) layer are dropped; (5) every position is closed at the session's last minute close (the book prints no end-of-day exit; the trade is a multi-day trend position); (6) one entry a day. Also stated: an entry at the level or at the open of a gap, and the stop first checked from the bar after the entry bar (engine conventions, R4 #404). Adaptation (R4 #340): SPY minutes stand for the book's stocks (R4 #476), no result is published.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Trend alignment: daily 10>20>50 rising, buy the first 10-minute higher high through resistance, stop under the latest higher low, trail", group: "Shannon · Technical Analysis Using Multiple Timeframes",
        session: 0, dir: "Long", status: Status::NotTestable("Withheld (R4 #339 / #486b): six counted readings (pivot strength, rising-average test, one exit instead of partials, dropped reward filter / time stop / stalking layer, the session-close exit, one entry a day); the printed 30-minute stop and 20/50 average-cross exit are coded as printed; the code and the independent reference are kept, no result is published"),
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"trading above the rising 10-, 20- and 50-day moving averages, with the moving averages stacked above each other 10>20>50\" (p.118, p.193)",
            "E|\"Once the stock has broken past the short-term level of resistance and has established a higher high, it is time to buy!\" (p.124)",
            "X|\"Stops on long positions should be placed just under the most recent higher low\" (p.120, 30-minute); exit on a violation of the previous higher low on the 10-minute timeframe or the short-term average crossing below the intermediate one (p.125)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((ID, "Trend-alignment trade", "Technical Analysis Using Multiple Timeframes")) }
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }

fn sma(c: &[f64], end: usize, n: usize) -> Option<f64> { (end + 1 >= n).then(|| c[end + 1 - n..=end].iter().sum::<f64>() / n as f64) }

/// 10-minute bars (open, high, low, close) of one session's minutes, buckets from the session open.
fn bars10(day: &[Bar1], open: u16) -> Vec<(f64, f64, f64, f64)> {
    let mut bars: Vec<(f64, f64, f64, f64)> = vec![];
    let mut last_k = u16::MAX;
    for z in day {
        let k = (z.m - open) / 10;
        if k != last_k { bars.push((z.o, z.h, z.l, z.c)); last_k = k; } else { let b = bars.last_mut().unwrap(); b.1 = b.1.max(z.h); b.2 = b.2.min(z.l); b.3 = z.c; }
    }
    bars
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if id != ID || to >= x.c.len() || from > to { return None; }
    if x.minutes.is_none() { return Some(vec![]); }
    let mut out = vec![];
    for i in from.max(51)..=to {
        // daily filter on the previous day's closes
        let e = i - 1;
        let (Some(a10), Some(a20), Some(a50), Some(b10), Some(b20), Some(b50)) = (sma(&x.c, e, 10), sma(&x.c, e, 20), sma(&x.c, e, 50), sma(&x.c, e - 1, 10), sma(&x.c, e - 1, 20), sma(&x.c, e - 1, 50)) else { continue };
        if !(a10 > a20 && a20 > a50 && a10 > b10 && a20 > b20 && a50 > b50) { continue; }
        let Some(m) = crate::intraday_w2b::day(x, i) else { continue };
        let open = crate::intraday::session_open(&x.r[i].ticker, &x.r[i].date);
        let day: Vec<Bar1> = m.iter().filter(|z| z.m >= open).copied().collect();
        if day.is_empty() { continue; }
        let bars = bars10(&day, open);
        // 30-minute bars (high, low) from the same minutes
        let mut b30: Vec<(f64, f64)> = vec![];
        let mut last30 = u16::MAX;
        for z in &day { let k = (z.m - open) / 30; if k != last30 { b30.push((z.h, z.l)); last30 = k; } else { let b = b30.last_mut().unwrap(); b.0 = b.0.max(z.h); b.1 = b.1.min(z.l); } }
        // closes of the 10-minute bars of up to three earlier sessions (the 20 / 50 averages run across days), oldest first
        let mut hist: Vec<f64> = vec![];
        for back in (1..=3usize.min(i)).rev() {
            let j = i - back;
            if let Some(pm) = crate::intraday_w2b::day(x, j) {
                let po = crate::intraday::session_open(&x.r[j].ticker, &x.r[j].date);
                let pd: Vec<Bar1> = pm.iter().filter(|z| z.m >= po).copied().collect();
                if !pd.is_empty() { hist.extend(bars10(&pd, po).iter().map(|b| b.3)); }
            }
        }
        let off = hist.len();
        let mut full = hist;
        full.extend(bars.iter().map(|b| b.3));
        let nb = bars.len();
        let is_high = |j: usize| j >= 2 && j + 2 < nb && (1..=2).all(|d| bars[j].1 > bars[j - d].1 && bars[j].1 > bars[j + d].1);
        let is_low = |j: usize| j >= 2 && j + 2 < nb && (1..=2).all(|d| bars[j].2 < bars[j - d].2 && bars[j].2 < bars[j + d].2);
        let n30 = b30.len();
        let is_low30 = |j: usize| j >= 2 && j + 2 < n30 && (1..=2).all(|d| b30[j].1 < b30[j - d].1 && b30[j].1 < b30[j + d].1);
        let mut lows: Vec<(usize, f64)> = vec![]; // confirmed 10-minute swing lows
        let mut lows30: Vec<f64> = vec![]; // confirmed 30-minute swing lows
        let mut hi: Option<(usize, f64)> = None;
        let mut pos: Option<(f64, f64, f64)> = None; // entry price, 10-minute stop, 30-minute stop
        let mut entered = false;
        for t in 0..nb {
            // pivots confirmed at the start of bar t: j + 2 <= t - 1 on 10 minutes; a 30-minute pivot j once the 30-minute bar j + 2 is complete (t >= 3 j + 9)
            if t >= 3 { let j = t - 3; if is_high(j) { hi = Some((j, bars[j].1)); } if is_low(j) { lows.push((j, bars[j].2)); } }
            if t >= 9 && (t - 9) % 3 == 0 { let j = (t - 9) / 3; if is_low30(j) { lows30.push(b30[j].1); } }
            let (o, h, l, _c) = bars[t];
            if let Some((ep, s10, s30)) = pos {
                let (mut s10, mut s30) = (s10, s30);
                if let Some(&(_, lv)) = lows.last() { if lv > s10 { s10 = lv; } }
                if let Some(&lv) = lows30.last() { if lv > s30 { s30 = lv; } }
                pos = Some((ep, s10, s30));
                let stop = s10.max(s30);
                if l <= stop { let px = if o < stop { o } else { stop }; out.push(day_trade(1.0, i, ep, i, px, "stop", "stop", false)); pos = None; }
                else if off + t >= 50 {
                    let (k, kp) = (off + t, off + t - 1);
                    let (f1, s1, f0, s0) = (sma(&full, k, 20).unwrap(), sma(&full, k, 50).unwrap(), sma(&full, kp, 20).unwrap(), sma(&full, kp, 50).unwrap());
                    if f1 < s1 && f0 >= s0 { out.push(day_trade(1.0, i, ep, i, bars[t].3, "20/50 average cross", "stop", false)); pos = None; }
                }
            } else if !entered && lows.len() >= 2 && !lows30.is_empty() {
                let (l2, l1) = (lows[lows.len() - 1], lows[lows.len() - 2]);
                let s30 = lows30[lows30.len() - 1];
                if l2.1 > l1.1 { if let Some((hj, hv)) = hi { if hj < l2.0 && h >= hv {
                    let ep = if o > hv { o } else { hv };
                    if s30 < ep { pos = Some((ep, l2.1, s30)); entered = true; }
                } } }
            }
        }
        if let Some((ep, _, _)) = pos { out.push(day_trade(1.0, i, ep, i, day[day.len() - 1].c, "square-off", "stop", false)); }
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
    fn the_card_is_held_and_runs_only_by_its_own_id() {
        assert!(matches!(catalogue()[0].status, Status::NotTestable(_)));
        let (x, _r) = ctx(&[(100.0, 101.0, 99.0, 100.0); 20]);
        assert!(run("other", &x, 0, 1, &Params::new()).is_none());
        // the helper has only two daily rows: no 50-day history, no trade
        assert!(run(ID, &x, 0, 1, &Params::new()).unwrap().is_empty());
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
