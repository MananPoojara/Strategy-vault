//! Nauzer J. Balsara, "Money Management Strategies for Futures Traders" (Wiley 1992; research share D012668 and D056509, two copies),
//! Chapter 9 "The Role of Mechanical Trading Systems" (printed pp.151-169): the dual moving-average crossover system (p.152) and the
//! 31-rule study of it on gold, T-bonds, yen and soybeans, 1979-87 (pp.157-163, Tables 9.2-9.4).
//! Book id `balmm`. Lane K6 (20 Dec 2026, lead order 10:36, audit-found rule). Runs on the four Norgate continuous contracts
//! of the study (futures.rs CARDS_K6BM). Independent check authors/conv-1214/k6/balsmm/balmm_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::msws::sma;
use super::tselhs::Book;

pub const BOOK: &str = "balmm";
pub const ID: &str = "balmm_dual_ma";
pub fn reviewed(id: &str) -> bool { id == ID }

const NOTE: &str = "[Adapted: 4 unstated details, R4 #339, plus 1 engine convention; unverified] \"consider a dual moving-average crossover system, where moving averages are calculated over the immediately preceding four days and nine days ... As soon as the four-day moving average exceeds or crosses above the nine-day moving average, the system generates a buy signal. Conversely, should the four-day moving average fall below the nine-day moving average ... the system generates a sell signal. Therefore, the system always recommends a position, alternating between a buy and a sell.\" (p.152). The card is that system: always in the market, long while the short average is above the long one, short while it is below, reversing on the day of the cross. Defaults 4 and 9 days are the book's illustration; the study (p.157) tries \"31 combinations\": the shorter average over 3 to 15 days in steps of 3, the longer over 9 to 45 days in steps of 6, and deducts $50 from each trade \"to allow for brokerage fees and unfavorable order executions\" (the card charges the $50 on every completed trade, a US$ amount converted at the contract's dollar value per point; parameter cost, 0 = none). Unstated: (1) simple averages of the daily closes; (2) the trade is filled at the close of the day the averages cross (the book gives no fill price); (3) the first position is taken on the first day both averages exist, on whichever side the averages stand; (4) the study's contracts are replaced by the Norgate continuous contracts of gold, T-bonds, yen and soybeans (back-adjusted, signals and the trade priced in the contract held at entry, R4 #301); the book names no roll. Engine convention (not a reading): when the two averages are exactly equal the position is kept. There is no intraday level or stop, one decision per daily close, so no both-levels-in-one-bar case. The study's four two-year periods 1979-81, 1981-83, 1983-85 and 1985-87 and the optimal rule of each period (Table 9.4) are shown in the gate row beside ours: the optimum is picked in hindsight inside each period, so the card does not trade the table's optimum.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Balsara dual moving-average crossover: always in the market, long when the 4-day average is above the 9-day, short when below ($50 a trade)", group: "Balsara · Money management strategies for futures traders", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "E|\"As soon as the four-day moving average exceeds or crosses above the nine-day moving average, the system generates a buy signal. Conversely, should the four-day moving average fall below the nine-day moving average ... the system generates a sell signal.\" (p.152)",
            "X|\"the system always recommends a position, alternating between a buy and a sell\" (p.152): a signal in the other direction closes the position and opens the opposite one",
            "F|\"A total of 31 dual moving-average crossover rules are analyzed over four equal two-year periods from 1979 to 1987, across four commodities: gold, Japanese yen, Treasury bonds, and soybeans. The shorter moving average is based on historical data for the past 3 to 15 days in increments of 3 days. The longer moving average ... 9 to 45 days in increments of 6 days ... An amount of $50 has been deducted from the profits of each trade\" (p.157)",
            "F|Table 9.4 (p.162), optimal profit and rule per period 1979-81, 1981-83, 1983-85, 1985-87: gold $93,150 (12&27), $28,070 (9&15), $7,150 (9&15), $7,550 (12&27); T-bonds $30,087 (3&9), $11,581 (12&15), $15,875 (6&33), $37,025 (3&15); yen $22,425 (9&27), $16,400 (6&9), $12,950 (9&27), $28,787 (3&27); soybeans $28,512 (3&45), $25,275 (15&21), $14,250 (6&15), $862 (12&15)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some((ID, "Balsara dual moving-average crossover", "4/9")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    reviewed(id).then(|| vec![
        ParamDef { key: "fast", label: "Shorter average, days (the study: 3 to 15 step 3; the illustration: 4)", def: 4., min: 2., max: 60., step: 1. },
        ParamDef { key: "slow", label: "Longer average, days (the study: 9 to 45 step 6; the illustration: 9)", def: 9., min: 3., max: 250., step: 1. },
        ParamDef { key: "cost", label: "Cost per completed trade in US$ (the book deducts 50; 0 = none)", def: 50., min: 0., max: 500., step: 10. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from > to || to >= x.c.len() { return None; }
    let fast = p.get("fast").copied().unwrap_or(4.).round().max(1.) as usize;
    let slow = p.get("slow").copied().unwrap_or(9.).round().max(2.) as usize;
    let cost = p.get("cost").copied().unwrap_or(50.).max(0.);
    if fast >= slow { return None; }
    let (f, s) = (sma(&x.c, fast), sma(&x.c, slow));
    let mut pos = Book::new();
    for t in from..=to {
        // equal averages are a tie (rounding noise of a mean of tick prices is not a cross); NaN compares false: no side before both averages exist
        let (d, e) = (f[t] - s[t], 1e-9 * s[t].abs());
        let sd = if d > e { 1. } else if d < -e { -1. } else { 0. };
        if sd == 0. || sd == pos.side() { continue; }
        let had = pos.out.len();
        if t < to { pos.enter(sd, t, x.c[t], "close"); } else { pos.exit(t, x.c[t], "reversed"); }
        if pos.out.len() > had && cost > 0. {
            if let Some(pts) = crate::futures::usd_points(x, t, cost) { let z = pos.out.last_mut().unwrap(); z.exit_px -= z.dir * pts; }
        }
    }
    Some(pos.done(to, x.c[to]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn gold(cl: &[f64]) -> Vec<Row> { cl.iter().enumerate().map(|(i, &c)| Row { ticker: "Gold (Norgate &GC)".into(), date: format!("2000-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: c, high: c, low: c, close: c, volume: None }).collect() }
    #[test]
    fn always_in_reverses_at_the_cross_close_and_charges_the_dollars_once_per_trade() {
        // 2/3-day averages: short from index 2, long from 5, short from 8 (the last one stays open)
        let cl = [10., 9., 8., 7., 8., 9., 10., 9., 8., 7.];
        let r = gold(&cl);
        let x = Ctx::new(&r, &r, &[]);
        let mut p = Params::new();
        p.insert("fast".into(), 2.); p.insert("slow".into(), 3.); p.insert("cost".into(), 0.);
        let t = run(ID, &x, 0, cl.len() - 1, &p).unwrap();
        assert_eq!(t.iter().map(|z| (z.dir, z.legs[0].i, z.exit_i)).collect::<Vec<_>>(), vec![(-1., 2, 5), (1., 5, 8), (-1., 8, 9)]);
        assert!(t[2].open && !t[0].open);
        p.insert("cost".into(), 50.);
        let c = run(ID, &x, 0, cl.len() - 1, &p).unwrap();
        assert!((c[0].exit_px - t[0].exit_px - 0.5).abs() < 1e-9, "$50 / $100 per point = 0.5 point against the short: {} {}", t[0].exit_px, c[0].exit_px);
        assert_eq!(t[2].exit_px, c[2].exit_px, "the open trade is not charged");
        assert!(run("balmm_x", &x, 0, 5, &p).is_none());
    }
}
