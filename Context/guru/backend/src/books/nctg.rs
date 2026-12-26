//! George Kleinman, "The New Commodity Trading Guide" (2009), Chapter 4 "The Voice from the Tomb (Super Seasonal #1)", pdf p.55-58 (D044736). Book id `nctg`.
//! Printed rule on wheat: Sell March wheat on January 10; Buy May wheat on February 22; Sell July wheat on May 10; Buy December wheat on July 1; Sell December wheat on
//! September 10; Buy March wheat on November 28. "I would buy or sell at the close of each date and risk 15 cents per bushel, or $750 per contract, to make 15 cents";
//! a Saturday date uses the Friday close, a Sunday date the Monday close. Run on the Norgate continuous wheat (futures::CARDS).
use crate::books::lg3k::tr;
use crate::connors::{claim as c, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "nctg";
pub const ID: &str = "nctg_vftt_wheat";
const DATES: [(u32, u32, f64); 6] = [(1, 10, -1.), (2, 22, 1.), (5, 10, -1.), (7, 1, 1.), (9, 10, -1.), (11, 28, 1.)];

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Voice from the Tomb: wheat bought or sold at the close of six fixed dates, 15 cent stop and 15 cent target", group: "Chapter 4 · Super Seasonal #1", session: 0, dir: "Long/Short",
        status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, claim: c("", "", "", "", "futures, wheat"),
        rules: &[
            "E|\"Sell March wheat on January 10; Buy May wheat on February 22; Sell July wheat on May 10; Buy December wheat on July 1; Sell December wheat on September 10; Buy March wheat on November 28\" (pdf p.56)",
            "E|\"I would buy or sell at the close of each date\"; \"If a date fell on a Saturday, I would take the trade on the Friday close; if the date fell on a Sunday, I would use the Monday close\" (pdf p.56)",
            "X|\"risk 15 cents per bushel, or $750 per contract, to make 15 cents, or $750 per contract\" (pdf p.56)"],
        notes: "This is the original version of the rule. The book's later \"one major modification\" (a signal due the day before the monthly crop report waits a day) is printed (pdf pp.50-51) but is not run, because the report dates are not held. Book: Kleinman's Voice from the Tomb wheat dates, traded with a 15 cent stop and 15 cent target; he reports 35 winners and 13 losers in 1999-2006 (eight years of real trading) and a bad 2007, from his own contracts and fills, so nothing is compared. Defaults are the printed dates and 15 cents (US$50 a point of wheat: 15 points = US$750). Declared choices (4): (1) the card runs on the continuous wheat contract instead of the named delivery months; (2) the stop and the target are checked from the bar after the entry, filled at their price or at the open when the bar gaps through them, the stop first when one bar reaches both; (3) a trade that reaches neither is closed at the close of the next date's bar, where the opposite trade opens (the book says nothing on how long to stay); (4) a date that is a holiday weekday uses the next trading day's close like the Sunday rule." }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("nctg_vftt_wheat", "Voice from the Tomb (Kleinman)", "Six fixed wheat dates with a 15 cent stop and target")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![ParamDef { key: "cents", label: "Stop and target, cents per bushel (points)", def: 15., min: 5., max: 40., step: 5. }])
}

/// Signal bars: (bar index, direction), in date order.
fn signals(x: &Ctx) -> Vec<(usize, f64)> {
    let n = x.r.len();
    let (y0, y1): (i32, i32) = (x.r[0].date[..4].parse().unwrap_or(0), x.r[n - 1].date[..4].parse().unwrap_or(0));
    let mut out = vec![];
    for y in y0..=y1 {
        for &(m, d, dir) in &DATES {
            let t = format!("{y:04}-{m:02}-{d:02}");
            let wd = (crate::day_number(&t) + 3).rem_euclid(7); // Monday = 0
            let i = if wd == 5 { x.r.iter().rposition(|r| r.date.as_str() < t.as_str()) } else if wd == 6 { x.r.iter().position(|r| r.date.as_str() > t.as_str()) } else { x.r.iter().position(|r| r.date.as_str() >= t.as_str()) };
            if let Some(i) = i { if out.last().map_or(true, |&(j, _)| i > j) { out.push((i, dir)); } }
        }
    }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from > to || to >= x.c.len() || x.c.is_empty() { return None; }
    let w = p.get("cents").copied().filter(|v| v.is_finite() && *v > 0.).unwrap_or(15.);
    let sg = signals(x);
    let mut out = vec![];
    for (n, &(i, d)) in sg.iter().enumerate() {
        if i < from || i >= to { continue; }
        let e = x.c[i];
        let (stop, tgt) = (e - d * w, e + d * w);
        let last = sg.get(n + 1).map_or(to, |s| s.0.min(to));
        let mut done = false;
        for j in i + 1..=last {
            let (hit_s, hit_t) = if d > 0. { (x.l[j] <= stop, x.h[j] >= tgt) } else { (x.h[j] >= stop, x.l[j] <= tgt) };
            let hit_s = hit_s && !(d * (x.o[j] - tgt) >= 0.); // R4 #910
                if hit_s || hit_t {
                let (lvl, why) = if hit_s { (stop, "Stop") } else { (tgt, "Target") };
                let px = if hit_s { if d > 0. { x.o[j].min(lvl) } else { x.o[j].max(lvl) } } else if d > 0. { x.o[j].max(lvl) } else { x.o[j].min(lvl) };
                out.push(tr(d, i, e, j, px, why, "close", false));
                done = true;
                break;
            }
        }
        if !done {
            if last == to && sg.get(n + 1).map_or(true, |s| s.0 > to) { out.push(tr(d, i, e, to, x.c[to], "open", "close", true)); }
            else { out.push(tr(d, i, e, last, x.c[last], "Next date", "close", false)); }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn bar(d: &str, o: f64, h: f64, l: f64, c: f64) -> Row { Row { ticker: "Wheat (Norgate &ZW)".into(), date: d.into(), open: o, high: h, low: l, close: c, volume: None } }
    /// 2022-01-10 is a Monday: sell at that close (500); 15 points up is the 515 stop, hit on 2022-01-12; the next signal (2022-02-22) is far off.
    #[test]
    fn sells_at_the_date_close_and_stops_at_fifteen_points() {
        let r = vec![bar("2022-01-07", 500., 505., 495., 500.), bar("2022-01-10", 500., 505., 495., 500.), bar("2022-01-11", 500., 510., 495., 505.), bar("2022-01-12", 505., 520., 500., 518.), bar("2022-01-13", 518., 520., 510., 515.)];
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (-1., 1, 500., 3, 515.));
    }
}
