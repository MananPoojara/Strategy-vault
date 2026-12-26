//! Lane K4 (17 Dec 2026, D057643; lead order 05:56): Daniel J. O'Brien, The Secrets of Floor Traders Part 2 (How to Make More Money Trading the S&P's in a Week Than Most Make in a Month), p.33
//! 'The Smallest Day in 8 Days'. Book id `dobf2`. Daily index / ETF bars. Independent reference authors/catalog-1214/k4/dobf2_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;
use crate::intraday_ep6::{ts_high_first, Seg};

pub const BOOK: &str = "dobf2";
pub const ID: &str = "dobf2_nr8_stops";

const NOTE: &str = "[3 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The book prints (p.33): the day's range (high less low) is the smallest of the last 8 full trading days; the next day a buy stop at that day's high and a sell stop at its low are placed before the open; the unfilled opposite order is the protective stop (a long's stop is the setup day's low, a short's its high); if the market gaps open the author does not take the entry; 'tomorrow's day may be explosive'. Counted choices: (1) there is no profit or time exit in the book, so a position that is not stopped is closed at the close of the entry day; (2) the gap-open filter is mechanical: no trade when the day opens above the setup day's high or below its low (an open inside the range is taken); (3) full trading days: the data carries no holiday-shortened days flag, so every bar counts as a full day (the book's exclusion is not coded). Not counted: 'smallest' is read strictly (the setup day's range is below each of the 7 days before it); both stop orders rest on the day, the first touched in the open-high-low-close path (the extreme nearer the open first, ties the high) is filled at its level and the other then acts as the stop and is not reversed (R4 #404 convention); the book's 'concentrate on highs and lows of recent moves' is an emphasis and is ignored. The book shows only a chart with two such days (p.34), no statistics. The S&P 500 futures of the book are not used: index ETFs (SPY, QQQ, DIA, IWM; real daily opens, which the gap filter and the path need) run as a declared adaptation (R4 #340). Price only, no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Smallest Day in 8 Days: next-day buy stop above / sell stop below the narrow day, the other order as the stop", group: "O'Brien · Secrets of Floor Traders II", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|the day's range is the smallest of the last 8 full trading days (p.33)",
            "E|the next day a buy stop at the day's high and a sell stop at its low, placed before the open; no trade if the market gaps open (p.33)",
            "X|the unfilled opposite order is the protective stop (a long's stop is the setup day's low, a short's its high) (p.33); no profit exit is printed"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((ID, "Smallest Day in 8 Days", "O'Brien")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![ParamDef { key: "n", label: "Days compared, the setup day included (printed 8)", def: 8., min: 3., max: 20., step: 1. }])
}
pub const POLICY_KIND: (&str, &[&str]) = ("etf", &["etf"]);
pub const POLICY_BASIS: &str = "O'Brien, Secrets of Floor Traders Part 2 p.33: the Smallest Day in 8 Days on the S&P 500 futures; runs on index ETFs (real daily opens; the gap filter and the path use the open) as a declared adaptation (R4 #340), UNVERIFIED";

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || to >= x.c.len() || from > to { return None; }
    let n = super::jb624::getp(id, p, "n").round() as usize;
    let rg: Vec<f64> = (0..x.c.len()).map(|i| x.h[i] - x.l[i]).collect();
    let mut out = vec![];
    for k in from.max(n)..=to {
        let t = k - 1;
        if !(t + 1 >= n && (t + 1 - n..t).all(|j| crate::connors::dm_gt(rg[j], rg[t], x.c[t]))) { continue; }
        let (hi, lo) = (x.h[t], x.l[t]);
        if x.o[k] > hi || x.o[k] < lo { continue; }
        let pts = if ts_high_first(x.o[k], x.h[k], x.l[k]) { [x.o[k], x.h[k], x.l[k], x.c[k]] } else { [x.o[k], x.l[k], x.h[k], x.c[k]] };
        let mut pos: Option<(f64, f64)> = None; // direction, entry
        let mut done = false;
        for w in 0..3 {
            let seg = Seg { a: pts[w], b: pts[w + 1], gap: false };
            if seg.a == seg.b { continue; }
            match pos {
                None => {
                    if seg.up() && seg.inside(hi) { pos = Some((1.0, hi)); if seg.inside(lo) { } }
                    else if !seg.up() && seg.inside(lo) { pos = Some((-1.0, lo)); }
                    // after a fill the rest of this segment can already reach the other order (the stop)
                    if let Some((d, ep)) = pos {
                        let stop = if d > 0.0 { lo } else { hi };
                        let rest = Seg { a: ep, b: seg.b, gap: false };
                        if rest.a != rest.b && rest.inside(stop) { out.push(day_trade(d, k, ep, k, stop, "stop", "stop", false)); done = true; break; }
                    }
                }
                Some((d, ep)) => {
                    let stop = if d > 0.0 { lo } else { hi };
                    if seg.inside(stop) { out.push(day_trade(d, k, ep, k, stop, "stop", "stop", false)); done = true; break; }
                }
            }
        }
        if !done { if let Some((d, ep)) = pos { out.push(day_trade(d, k, ep, k, x.c[k], "close of the entry day", "stop", false)); } }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(b: &[(f64, f64, f64, f64)]) -> Vec<Row> {
        b.iter().enumerate().map(|(i, &(o, h, l, c))| Row { ticker: "T".into(), date: format!("2020-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: None }).collect()
    }
    fn setup() -> Vec<(f64, f64, f64, f64)> {
        // 8 days: seven wide ones (range 4) then a narrow one (range 1) around 100
        let mut v: Vec<(f64, f64, f64, f64)> = (0..7).map(|_| (100.0, 102.0, 98.0, 100.0)).collect();
        v.push((100.0, 100.5, 99.5, 100.0));
        v
    }
    #[test]
    fn the_narrowest_day_in_eight_buys_the_break_of_its_high_and_holds_to_the_close() {
        let mut b = setup(); b.push((100.0, 101.5, 99.8, 101.0));
        let r = rows(&b);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, 8, &Params::new()).unwrap();
        assert_eq!(t.len(), 1, "{t:?}");
        assert!(t[0].dir == 1.0 && (t[0].legs[0].px - 100.5).abs() < 1e-9 && (t[0].exit_px - 101.0).abs() < 1e-9 && t[0].reason == "close of the entry day", "{t:?}");
    }
    #[test]
    fn the_opposite_order_is_the_stop_and_a_gap_open_is_skipped() {
        let mut b = setup(); b.push((100.0, 100.6, 99.4, 100.0));
        let x = { let r = rows(&b); (r, ) };
        let c = Ctx::new(&x.0, &x.0, &[]);
        let t = run(ID, &c, 0, 8, &Params::new()).unwrap();
        // open 100 -> nearer extreme the high (0.6 vs 0.6 ties the high): long at 100.5, then the low 99.5 stops it
        assert_eq!(t.len(), 1, "{t:?}");
        assert!(t[0].dir == 1.0 && (t[0].exit_px - 99.5).abs() < 1e-9 && t[0].reason == "stop", "{t:?}");
        let mut g = setup(); g.push((101.0, 102.0, 100.8, 101.5));
        let r = rows(&g);
        let c = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &c, 0, 8, &Params::new()).unwrap().is_empty());
    }
    /// K4_CSV=<us_data.csv style file> K4_T=<ticker> K4_DUMP=<out>: trades on one ticker, for authors/catalog-1214/k4/dobf2_ref.py.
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
        for (tag, kv) in [("", ""), ("|n=5", "n=5")] {
            let mut p = Params::new();
            if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
            for tr in run(ID, &x, 0, r.len() - 1, &p).unwrap() { s += &format!("{ID}{tag}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.legs[0].px, tr.exit_px, tr.open); }
        }
        std::fs::write(out, s).unwrap();
    }
}
