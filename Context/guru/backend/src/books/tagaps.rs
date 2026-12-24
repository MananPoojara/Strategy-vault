//! Lane K4 (19 Dec 2026, D041701; lead audit 20:44): Julie Dahlquist and Richard Bauer, "Technical Analysis of Gaps" (FT Press 2012). Book id `tagaps`.
//! A gap up is "one day's low greater than the previous day's high", a gap down "one day's high lower than the previous day's low" (p.18). Day 0 is the gap day; a long
//! position is entered at the open of Day 1 and sold at the close of Day N, N = 1, 3, 5, 10 or 30 (Ch.4, pdf pp.87-91, printed pp.72-76), with the average returns of Table 4.1
//! (printed p.75, 1995-2011, all US stocks that met the liquidity floor). Liquidity floor (Ch.3, printed pp.45-46): dollar volume of at least $5,000,000 on Day 0 and the two days before, and 100,000 shares a day.
//! The book's own tests: long after the down gap and long after the up gap; the sub-rules by prior candle colour, volume and relative price (Ch.5-7) are not coded.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;

pub const BOOK: &str = "tagaps";
const UP: &str = "tagaps_up_long";
const DN: &str = "tagaps_down_long";

const NOTE: &str = "[2 counted unstated choices (#339/#400)] Printed: a gap up is one day's low above the previous day's high, a gap down one day's high below the previous day's low (p.18); long at the open of Day 1 after a gap on Day 0, sold at the close of Day N for N of 1, 3, 5, 10 and 30, all five given (printed pp.72-76); Table 4.1 (p.75, all US stocks that passed the liquidity floor, 1995-2011): down gaps 97,029 occurrences, average 1-day -0.0204%, 3-day 0.0198%, 5-day 0.3712%, 10-day 0.4793%, 30-day 1.3558%; up gaps 116,903 occurrences, -0.0903%, -0.1802%, -0.0229%, -0.0474%, 0.9449%. Liquidity floor: dollar volume of at least $5,000,000 on the gap day and the two days before and 100,000 shares a day, adjusted linearly for years before 2011 (pp.45-46, the adjustment is not printed). Ours: (1) the floors are held at the 2011 US-dollar level for every year, because the adjustment is not printed; (2) one position at a time, a gap that appears while the previous gap trade is open is skipped, the book averages every gap separately. The $ floors are literal US amounts, so the card runs on US instruments only; an Indian instrument is refused (needs_data) rather than run in rupees. Run so far: the 53 index and ETF series of us_data.csv (no individual stock, no stock basket run), so the book's all-stock Table 4.1 is compared, not reproduced. No costs, as in the book (p.74). The relative-price, volume and candle-colour sub-rules of Ch.5-8 need the 10, 30 and 90-day average ratios per gap and are not coded.";

const R2: &str = "X|\"a 3-day return is calculated assuming that KO is purchased at the open of Day 1 and sold at the close of Day 3\" (printed p.74); N-Day Return = (Close Day N - Open Day 1) / (Open Day 1), N = 1, 3, 5, 10, 30 (p.72)";
const R3: &str = "F|Liquidity: dollar volume (closing price times shares traded) of at least $5,000,000 on the day of the gap and the two preceding days, and 100,000 shares a day (printed pp.45-46)";
const RD: &str = "E|\"A gap down occurs when one day's high is lower than the previous day's low\" (p.18); \"if a stock gapped up or down on Day 0, a long position is entered at the open on Day 1\" (p.75)";
const RU: &str = "E|\"A gap up occurs when one day's low is greater than the previous day's high\" (p.18); \"if a stock gapped up or down on Day 0, a long position is entered at the open on Day 1\" (p.75)";

pub fn catalogue() -> Vec<StrategyDef> {
    let mk = |id: &'static str, name: &'static str, rules: &'static [&'static str]| StrategyDef { id, name, group: "Gaps · Table 4.1", session: 0, dir: "Long", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK, rules, notes: NOTE, claim: None };
    vec![
        mk(DN, "Gap down, long next open: buy the open of Day 1 after a day whose high is below the previous low, sell the close of Day N", &[RD, R2, R3]),
        mk(UP, "Gap up, long next open: buy the open of Day 1 after a day whose low is above the previous high, sell the close of Day N", &[RU, R2, R3]),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id { UP => Some(("tagaps", "Dahlquist and Bauer gaps", "after a gap up, long for N days")), DN => Some(("tagaps", "Dahlquist and Bauer gaps", "after a gap down, long for N days")), _ => None }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == UP || id == DN).then(|| vec![ParamDef { key: "n", label: "Holding days N, close of Day N (book 1, 3, 5, 10, 30)", def: 5., min: 1., max: 30., step: 1. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if (id != UP && id != DN) || from >= to || to >= x.c.len() { return None; }
    let n = super::jb624::getp(id, p, "n").round().max(1.) as usize;
    let vol = |i: usize| x.r[i].volume.unwrap_or(0.);
    let liquid = |i: usize| (i.saturating_sub(2)..=i).all(|k| crate::baskets::stored_price(&x.r[k], x.c[k] * vol(k)) >= 5_000_000. && vol(k) >= 100_000.);
    let mut out = Vec::new();
    let mut busy = 0usize; // first bar a new trade may enter on
    for t in from.max(2)..to {
        let gap = if id == UP { x.l[t] > x.h[t - 1] } else { x.h[t] < x.l[t - 1] };
        if !gap || t + 1 < busy || !liquid(t) { continue; }
        let (e, xi) = (t + 1, t + n);
        if xi > to { break; }
        out.push(day_trade(1., e, x.o[e], xi, x.c[xi], "close of Day N", "close", false));
        busy = xi + 1;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn a_gap_down_is_bought_at_the_next_open_and_sold_at_the_close_of_day_n() {
        let b = |i: usize, o: f64, h: f64, l: f64, c: f64| Row { ticker: "T".into(), date: format!("2020-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: Some(1e6) };
        let r = vec![b(0, 100., 101., 99., 100.), b(1, 100., 101., 99., 100.), b(2, 100., 101., 99., 100.), b(3, 97., 98., 96., 97.5), b(4, 96., 99., 95., 98.), b(5, 98., 99., 97., 98.5), b(6, 98., 99., 97., 99.)];
        let x = Ctx::new(&r, &r, &[]);
        let mut p = Params::new(); p.insert("n".into(), 2.);
        let t = run(DN, &x, 0, 6, &p).unwrap();
        assert_eq!(t.len(), 1, "{t:?}");
        assert_eq!((t[0].legs[0].i, t[0].exit_i), (4, 5), "{t:?}");
        assert!((t[0].legs[0].px - 96.).abs() < 1e-9 && (t[0].exit_px - 98.5).abs() < 1e-9, "{t:?}");
        assert!(run(UP, &x, 0, 6, &p).unwrap().is_empty());
    }
    /// K4_CSV=<us_data.csv> and K4_DUMP=<out>: trades for authors/catalog-1214/k4/tagaps_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(out), Ok(csv)) = (std::env::var("K4_DUMP"), std::env::var("K4_CSV")) else { return };
        let mut by: std::collections::BTreeMap<String, Vec<Row>> = Default::default();
        for l in std::fs::read_to_string(csv).unwrap().lines().skip(1) {
            let c: Vec<&str> = l.split(',').collect();
            let v = c[6].parse::<f64>().ok();
            by.entry(c[0].into()).or_default().push(Row { ticker: c[0].into(), date: c[1].into(), open: c[2].parse().unwrap(), high: c[3].parse().unwrap(), low: c[4].parse().unwrap(), close: c[5].parse().unwrap(), volume: v });
        }
        let mut s = String::new();
        for (tk, mut r) in by {
            r.sort_by(|a, b| a.date.cmp(&b.date));
            for (w, lo, hi) in [("all", "0000", "9999"), ("1995-2011", "1995-01-01", "2011-12-31")] {
                let rw: Vec<Row> = r.iter().filter(|b| b.date.as_str() >= lo && b.date.as_str() <= hi).cloned().collect();
                if rw.len() < 10 { continue; }
                let x = Ctx::new(&rw, &rw, &[]);
                for id in [DN, UP] { for n in [1., 3., 5., 10., 30.] {
                    let mut p = Params::new(); p.insert("n".into(), n);
                    for tr in run(id, &x, 0, rw.len() - 1, &p).unwrap() { s += &format!("{id}|n={n}|{w}\t{tk}\t{}\t{}\t{:.6}\t{:.6}\n", rw[tr.legs[0].i].date, rw[tr.exit_i].date, tr.legs[0].px, tr.exit_px); }
                } }
            }
        }
        std::fs::write(out, s).unwrap();
    }
}
