//! Lane K4 (17 Dec 2026, D057643; lead order 05:56): Daniel J. O'Brien, The Secrets of Floor Traders Part 2 (How to Make More Money Trading the S&P's in a Week Than Most Make in a Month), p.33
//! 'The Smallest Day in 8 Days'. Book id `dobf2`. Daily index / ETF bars. Independent reference authors/catalog-1214/k4/dobf2_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;
use crate::intraday_ep6::{bar_segs, remark, resolve, ts_high_first, Ev, Seg};

pub const BOOK: &str = "dobf2";
pub const ID: &str = "dobf2_nr8_stops";

const NOTE: &str = "Runs on SPY only, from 3 January 2000, the first day of the 1-minute data: where the order of high and low matters, the minutes decide it. Four trades of 2026, after the minute data ends, stay unknown (11 Feb, 13 Mar, 23 Apr, 22 Jun; R4 #967). [3 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The book prints (p.33): the day's range (high less low) is the smallest of the last 8 full trading days; the next day a buy stop at that day's high and a sell stop at its low are placed before the open; the unfilled opposite order is the protective stop (a long's stop is the setup day's low, a short's its high); if the market gaps open the author does not take the entry; 'tomorrow's day may be explosive'. Counted choices: (1) there is no profit or time exit in the book, so a position that is not stopped is closed at the close of the entry day; (2) the gap-open filter is mechanical: no trade when the day opens above the setup day's high or below its low (an open inside the range is taken); (3) full trading days: the data carries no holiday-shortened days flag, so every bar counts as a full day (the book's exclusion is not coded). Not counted: 'smallest' is read strictly (the setup day's range is below each of the 7 days before it); both stop orders rest on the day, the first touched on the 1-minute path is filled at its level (without minutes: the open-high-low-close path, the extreme nearer the open first, ties the high; an open exactly on a level fills there) and the other then acts as the stop and is not reversed (R4 #404 convention); the book's 'concentrate on highs and lows of recent moves' is an emphasis and is ignored. The book shows only a chart with two such days (p.34), no statistics. The S&P 500 futures of the book are not used: the SPY ETF (real daily opens, which the gap filter and the path need) runs as a declared adaptation (R4 #340). Price only, no costs.";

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
pub const POLICY_BASIS: &str = "O'Brien, Secrets of Floor Traders Part 2 p.33: the Smallest Day in 8 Days on the S&P 500 futures; runs on SPY from 2000 with its 1-minute bars (the gap filter uses the real daily open) as a declared adaptation (R4 #340), UNVERIFIED";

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
        let (ko, kc) = (x.o[k], x.c[k]);
        let hf = ts_high_first(ko, x.h[k], x.l[k]);
        // state: (direction, entry) and whether the other order has stopped it
        let walk = |st: &mut (Option<(f64, f64)>, bool), segs: &[Seg]| -> Vec<Ev> {
            let mut ev = vec![];
            for g in segs {
                if g.a == g.b || st.1 { continue; }
                let mut a = g.a;
                if st.0.is_none() {
                    // only the day's open can start a segment on a level: the order there fills at the open
                    let open_on = if g.starts_at(hi) { Some((1.0, hi)) } else if g.starts_at(lo) { Some((-1.0, lo)) } else { None };
                    let (d, lv) = open_on.unwrap_or(if g.up() { (1.0, hi) } else { (-1.0, lo) });
                    if open_on.is_none() && !g.inside(lv) { continue; }
                    let px = if open_on.is_some() { g.a } else { g.fill(lv) };
                    st.0 = Some((d, px));
                    ev.push(Ev { k: 0, px, up: d > 0.0 });
                    a = px; // the rest of this segment can already reach the other order (the stop)
                }
                let d = st.0.unwrap().0;
                let stop = if d > 0.0 { lo } else { hi };
                let rest = Seg { a, b: g.b, gap: g.gap };
                if a != g.b && rest.inside(stop) { st.1 = true; ev.push(Ev { k: 1, px: rest.fill(stop), up: d < 0.0 }); }
            }
            ev
        };
        let mut st = (None, false);
        let day = resolve(x, k, true, hf, &mut st, |s, hf| walk(s, &bar_segs(ko, x.h[k], x.l[k], kc, hf)), &walk);
        if let Some((d, ep)) = st.0 {
            let mut t = if st.1 { day_trade(d, k, ep, k, if d > 0.0 { lo } else { hi }, "stop", "stop", false) } else { day_trade(d, k, ep, k, kc, "close of the entry day", "stop", false) };
            remark(&mut t, day);
            out.push(t);
        }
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
        assert!(t[0].dir == 1.0 && (t[0].exit_px - 99.5).abs() < 1e-9 && t[0].reason.starts_with("stop"), "{t:?}");
        let mut g = setup(); g.push((101.0, 102.0, 100.8, 101.5));
        let r = rows(&g);
        let c = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &c, 0, 8, &Params::new()).unwrap().is_empty());
    }
    /// An open exactly on a level is no gap: the order there fills at the open.
    #[test]
    fn an_open_on_the_high_buys_at_the_open() {
        let mut b = setup(); b.push((100.5, 101.0, 99.0, 100.0));
        let r = rows(&b);
        let t = run(ID, &Ctx::new(&r, &r, &[]), 0, 8, &Params::new()).unwrap();
        assert!(t.len() == 1 && t[0].dir == 1.0 && (t[0].exit_px - 99.5).abs() < 1e-9, "{t:?}");
    }
    /// R4 #967 (2): where the two bar orders disagree the real minutes decide; the card is published on SPY only.
    #[test]
    fn minutes_decide_the_order_and_only_spy_is_published() {
        let mut b = setup(); b.push((100.0, 101.5, 99.0, 101.0)); // the low is nearer the open: the daily path sells first
        let r = rows(&b);
        let mut x = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &x, 0, 8, &Params::new()).unwrap()[0].dir == -1.0);
        let dir = std::env::temp_dir().join(format!("dobf2{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (d, head) = (r[8].date.clone(), "Date,Time,Open,High,Low,Close\n".to_string());
        let lines = format!("{d},09:30,100,101.5,100,101.5\n{d},09:31,101.5,101.5,99,101\n");
        std::fs::write(dir.join("T.m1.csv"), format!("{head}{lines}")).unwrap();
        std::fs::write(dir.join("T.m1idx.csv"), format!("Date,offset,bytes\n{d},{},{}\n", head.len(), lines.len())).unwrap();
        x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(dir.to_str().unwrap(), "T").unwrap())));
        let t = run(ID, &x, 0, 8, &Params::new()).unwrap();
        assert!(t.len() == 1 && t[0].dir == 1.0 && (t[0].exit_px - 99.5).abs() < 1e-9 && t[0].reason.ends_with(crate::intraday_ep6::Day::Minutes.note()), "{t:?}");
        assert!(crate::gate::get(ID).is_some_and(|g| g.allowed == Some(&["SPY"][..])));
        // the published window starts on the first day that has minutes
        assert!(crate::window_start(&x, &catalogue()[0], 0, &Params::new()) == Some(8));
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
