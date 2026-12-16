//! Robert T.H. Lee and Peter A. Tryde, 'Timing Solutions for Swing Traders' (Wiley 2012), ch.9 'Financial Astrology', pp.137-139: the lunar buy-sell strategy.
//! 'The lunar buy-sell strategy is based on buying on the new moon and selling on the next full moon (usually in 14 to 16 days).' Long only, flat from the full moon to the next new moon.
//! Book id `ltsws`. Lane K1 (catalogue-1214, D013512). Moon dates: Katz's LunarEventDates routine already in books/kets.rs (US Eastern civil date).
//! Independent reference authors/conv-1123/K1/cat1214/ltsws_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::kets::{jdn, lunar_event, ymd};
use super::rbtie::target_trades;

pub const BOOK: &str = "ltsws";
const ID: &str = "ltsws_lunar";

const NOTE: &str = "[3 card-specific unstated choices] The book prints (p.137): 'The lunar buy-sell strategy is based on buying on the new moon and selling on the next full moon (usually in 14 to 16 days)'; p.138 adds that a buy in the new-moon phase should 'ideally' coincide with stochastics below 20 and a sell above 80, and that 'one should not rely only on a lunar-phased buy-sell program'. (1) The fill bar: the close of the first trading day on or after the moon's civil date (US Eastern, the Katz LunarEventDates routine reused from books/kets.rs); option open=1 fills at the next open instead. (2) Long only: the book sells at the full moon and does not short ('buying on the full moon and selling on the new moon' is quoted only as the losing reverse). (3) The stochastic filter is left out: the book gives no period and calls it ideal, not a rule. Printed result p.137 (Bank of Scotland report, FTSE 100 from 1984: 1,000 pounds to 12,116 against 5,130 buy-and-hold) is on an index and a window we do not hold; compared on the NSE indices by direction only.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Lee & Tryde lunar buy-sell: buy at the new moon, sell at the next full moon", group: "Lee & Tryde · Timing Solutions for Swing Traders", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"The lunar buy-sell strategy is based on buying on the new moon and selling on the next full moon (usually in 14 to 16 days).\" (p.137)",
            "X|Sell on the next full moon (p.137); flat until the following new moon."],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("ltsws_lunar", "Lee & Tryde lunar buy-sell", "new moon to full moon")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("open", "1 = fill at the next open (default 0: at the close of the moon day)", 0., 0., 1., 1.)])
}

/// Long from the close of the first bar on or after a new-moon date to the close of the first bar on or after the next full-moon date.
pub fn targets(days: &[i64]) -> Vec<i8> {
    let k = |d: i64| ((d as f64 - 2415020.76) / 7.38265).floor() as i64;
    let (a, b) = (k(days[0]) - 12, k(days[days.len() - 1]) + 12);
    let mut tgt = vec![0i8; days.len()];
    let mut q = a;
    while q <= b {
        if q.rem_euclid(4) == 0 {
            let (nm, fm) = (lunar_event(q), lunar_event(q + 2));
            let e = if nm < days[0] { None } else { days.iter().position(|&d| d >= nm) }; // a series that starts inside a lunation has no new-moon entry for it (K6 review 14 Dec)
            let x = days.iter().position(|&d| d >= fm).unwrap_or(days.len());
            if let Some(e) = e { for t in e..x.max(e) { tgt[t] = 1; } }
        }
        q += 1;
    }
    tgt
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let open = p.get("open").copied().unwrap_or(0.) >= 1.;
    let days: Vec<i64> = x.r.iter().map(|r| { let (y, m, d) = ymd(&r.date); jdn(y, m, d) }).collect();
    let tgt = targets(&days);
    Some(target_trades(x, &tgt, from, to, open, "next full moon"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn buys_the_new_moon_and_sells_the_next_full_moon() {
        // new moon 2000-01-06, full moon 2000-01-20 (US Eastern), next new moon 2000-02-04
        let r: Vec<Row> = (1..=31).map(|d| Row { ticker: "T".into(), date: format!("2000-01-{d:02}"), open: 100., high: 101., low: 99., close: 100. + d as f64, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!((r[t[0].legs[0].i].date.as_str(), r[t[0].exit_i].date.as_str()), ("2000-01-06", "2000-01-20"));
    }
    #[test]
    fn a_series_starting_inside_a_lunation_does_not_enter_mid_lunation() {
        // 2000-01-10 is between the 2000-01-06 new moon and the 2000-01-20 full moon: the first trade is the next new moon, 2000-02-04
        let r: Vec<Row> = (10..=31).map(|d| Row { ticker: "T".into(), date: format!("2000-01-{d:02}"), open: 100., high: 101., low: 99., close: 100. + d as f64, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
    }
}
