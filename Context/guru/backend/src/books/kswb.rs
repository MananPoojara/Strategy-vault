//! Lane K4 (19 Dec 2026, D080864; lead assignment 00:44): Cynthia Kase, "Kase on Technical Analysis Workbook: Trading and Forecasting" (2015), exercises Q3.2 (three SMAs 10, 21, 50, pdf p.37, answer p.124)
//! and Q3.3 (SMA 10 against a 21-bar high/low channel, p.38, answer p.125). Book id `kswb`. Workbook exercise rules, NO book results (the answers are annotated charts); the book says it is "not a trading system".
//! Daily bars on indices, ETFs and stocks (declared application, R4 #340). Independent reference authors/catalog-1214/k4/kswb_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;

pub const BOOK: &str = "kswb";
pub const ID3: &str = "kswb_three_sma";
pub const ID_CH: &str = "kswb_sma_channel";
pub const POLICY_KIND: (&str, &[&str]) = ("index_etf_or_stock", &["index", "etf", "individual_stock"]);
pub const POLICY_BASIS: &str = "Kase on Technical Analysis Workbook, Q3.2 and Q3.3 (pp.37-38): workbook exercise rules on daily charts of any market; run on indices, index ETFs and stocks as a declared application (R4 #340), UNVERIFIED (no book results)";

const NOTE3: &str = "[Workbook exercise rule, no book results; 3 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] Q3.2 (p.37) prints: \"SMAs (10, 21, 50). Long Entry = FastMA > (MediumMA and SlowMA), Long Exit = FastMA < MediumMA; Short Entry = FastMA < (MediumMA and SlowMA), Short Exit = FastMA > MediumMA\" (the answer on p.124 is an annotated chart). Counted choices: (1) the averages are simple averages of the close, an exact tie of two averages (within 1e-9) is no signal; (2) a condition seen at the close of a bar is traded at the next bar's open (entries and exits alike); (3) a position stays open until its own exit condition: the exit only goes flat and a new entry needs the entry condition again, and a bar that shows both a long exit and a short entry (or the reverse) exits and enters at the same open. The book says the workbook is \"not presenting a narrow topic or a trading system\" and prints no result.";
const NOTE_CH: &str = "[Workbook exercise rule, no book results; 4 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] Q3.3 (p.38) prints: \"SMA (10), High Low Channel (21). Long Entry = FastMA > Upper Channel, Long Exit = FastMA < Upper Channel; Short Entry = FastMA < Lower Channel, Short Exit = FastMA > Lower Channel\" (the answer on p.125 is an annotated chart). Counted choices: (1) the average is a simple average of the close; (2) the book does not define 'High Low Channel (21)' (Appendix D lists only the public-domain indicators): it is read as the 21-bar simple average of the highs (upper) and of the lows (lower), because a Donchian channel (the highest high and lowest low of 21 bars) can never be crossed by an average of closes in an ordinary trend; (3) a condition seen at the close of a bar is traded at the next bar's open; (4) a position stays open until its own exit condition, the exit only goes flat. The book prints no result.";

fn def(id: &'static str, name: &'static str, note: &'static str, rules: &'static [&'static str]) -> StrategyDef {
    StrategyDef { id, name, group: "Kase · Technical Analysis Workbook", session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes: note, claim: None }
}
pub fn catalogue() -> Vec<StrategyDef> {
    vec![
        def(ID3, "Kase workbook Q3.2: three simple averages (10, 21, 50), long while the fast is over the medium and the slow, out when it falls under the medium", NOTE3, &[
            "F|fast SMA(10) over both the medium SMA(21) and the slow SMA(50) (short: under both) (Q3.2, p.37)",
            "E|long entry when FastMA > MediumMA and SlowMA, short entry when FastMA < MediumMA and SlowMA, at the next open",
            "X|long exit when FastMA < MediumMA, short exit when FastMA > MediumMA, at the next open"]),
        def(ID_CH, "Kase workbook Q3.3: SMA(10) against the 21-bar high/low channel (averages of the highs and lows): long over the upper channel, out when back under it", NOTE_CH, &[
            "F|fast SMA(10) against the 21-bar average of the highs and of the lows (Q3.3, p.38)",
            "E|long entry when FastMA > Upper Channel, short entry when FastMA < Lower Channel, at the next open",
            "X|long exit when FastMA < Upper Channel, short exit when FastMA > Lower Channel, at the next open"]),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id { ID3 => Some((ID3, "Kase three-average rule", "Kase")), ID_CH => Some((ID_CH, "Kase SMA and channel rule", "Kase")), _ => None }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        ID3 => Some(vec![pd("fast", "Fast SMA length (printed 10)", 10., 3., 30., 1.), pd("med", "Medium SMA length (printed 21)", 21., 10., 60., 1.), pd("slow", "Slow SMA length (printed 50)", 50., 30., 200., 5.)]),
        ID_CH => Some(vec![pd("fast", "Fast SMA length (printed 10)", 10., 3., 30., 1.), pd("chan", "High/low channel length (printed 21)", 21., 10., 60., 1.)]),
        _ => None,
    }
}

/// a > b only beyond rounding noise (an exact tie of two averages is no signal)
fn gt(a: f64, b: f64) -> bool { a - b > 1e-9 * b.abs().max(1.0) }
fn sma(c: &[f64], i: usize, n: usize) -> f64 { if i + 1 < n { f64::NAN } else { c[i + 1 - n..=i].iter().sum::<f64>() / n as f64 } }

/// Desired state at the close of bar i: Some(+1 long entry / -1 short entry), and whether each side's exit condition holds.
struct Sig { long_in: bool, short_in: bool, long_out: bool, short_out: bool }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if (id != ID3 && id != ID_CH) || to >= x.c.len() || from > to { return None; }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let fast = g("fast").round() as usize;
    let (med, slow, chan) = if id == ID3 { (g("med").round() as usize, g("slow").round() as usize, 0) } else { (0, 0, g("chan").round() as usize) };
    let warm = if id == ID3 { slow.max(med) } else { chan };
    let sig = |i: usize| -> Option<Sig> {
        if i < warm.max(fast) { return None; }
        let f = sma(&x.c, i, fast);
        if id == ID3 {
            let (m, s) = (sma(&x.c, i, med), sma(&x.c, i, slow));
            if !(f.is_finite() && m.is_finite() && s.is_finite()) { return None; }
            Some(Sig { long_in: gt(f, m) && gt(f, s), short_in: gt(m, f) && gt(s, f), long_out: gt(m, f), short_out: gt(f, m) })
        } else {
            let (up, lo) = (sma(&x.h, i, chan), sma(&x.l, i, chan));
            if !(f.is_finite() && up.is_finite() && lo.is_finite()) { return None; }
            Some(Sig { long_in: gt(f, up), short_in: gt(lo, f), long_out: gt(up, f), short_out: gt(f, lo) })
        }
    };
    let mut out = vec![];
    let mut pos: Option<(f64, usize, f64)> = None; // dir, entry bar, entry price
    for k in from..to {
        // the condition at the close of bar k is traded at the open of bar k + 1
        let Some(s) = sig(k) else { continue };
        let o = x.o[k + 1];
        if let Some((d, ei, ep)) = pos {
            if (d > 0.0 && s.long_out) || (d < 0.0 && s.short_out) {
                out.push(day_trade(d, ei, ep, k + 1, o, if d > 0.0 { "long exit" } else { "short exit" }, "open", false)); pos = None;
            }
        }
        if pos.is_none() {
            if s.long_in { pos = Some((1.0, k + 1, o)); } else if s.short_in { pos = Some((-1.0, k + 1, o)); }
        }
    }
    if let Some((d, ei, ep)) = pos { out.push(day_trade(d, ei, ep, to, x.c[to], "open at the end of the data", "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(c: &[f64]) -> Vec<Row> {
        c.iter().enumerate().map(|(i, &p)| Row { ticker: "T".into(), date: format!("20{:02}-{:02}-{:02}", 10 + i / 360, (i / 28) % 12 + 1, i % 28 + 1), open: p, high: p + 0.5, low: p - 0.5, close: p, volume: None }).collect()
    }
    #[test]
    fn a_rise_then_a_fall_gives_a_long_then_the_exit_at_the_next_open_for_both_rules() {
        let c: Vec<f64> = (0..120).map(|i| if i < 70 { 100.0 + i as f64 } else { 170.0 - 2.0 * (i - 70) as f64 }).collect();
        let r = rows(&c);
        let x = Ctx::new(&r, &r, &[]);
        for id in [ID3, ID_CH] {
            let t = run(id, &x, 0, 119, &Params::new()).unwrap();
            let first = &t[0];
            assert!(first.dir > 0.0, "{id}: {first:?}");
            assert!(first.legs[0].i > 20 && first.legs[0].px == r[first.legs[0].i].open, "{id}: entry not at an open: {first:?}");
            assert!(first.exit_i > 70 && (first.exit_px - r[first.exit_i].open).abs() < 1e-9, "{id}: exit not at an open: {first:?}");
        }
        let flat = rows(&vec![100.0; 150]);
        let xf = Ctx::new(&flat, &flat, &[]);
        for id in [ID3, ID_CH] { assert!(run(id, &xf, 0, 149, &Params::new()).unwrap().is_empty(), "{id}"); }
    }
    /// K4_CSV=<csv> K4_T=<ticker> K4_DUMP=<out>: trades on one ticker, for authors/catalog-1214/k4/kswb_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(csv), Ok(tk), Ok(out)) = (std::env::var("K4_CSV"), std::env::var("K4_T"), std::env::var("K4_DUMP")) else { return };
        let mut r: Vec<Row> = Vec::new();
        for l in std::fs::read_to_string(csv).unwrap().lines().skip(1) {
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != tk { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            r.push(Row { ticker: tk.clone(), date: format!("{}-{}-{}", d[2], d[1], d[0]), open: c[2].parse().unwrap(), high: c[3].parse().unwrap(), low: c[4].parse().unwrap(), close: c[5].parse().unwrap(), volume: None });
        }
        r.sort_by(|a, b| a.date.cmp(&b.date));
        let x = Ctx::new(&r, &r, &[]);
        let mut s = String::new();
        for (id, tag, kv) in [(ID3, "", ""), (ID3, "|fast=5", "fast=5"), (ID_CH, "", ""), (ID_CH, "|chan=30", "chan=30")] {
            let mut p = Params::new();
            if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
            for tr in run(id, &x, 0, r.len() - 1, &p).unwrap() { s += &format!("{id}{tag}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.legs[0].px, tr.exit_px, tr.open); }
        }
        std::fs::write(out, s).unwrap();
    }
}
