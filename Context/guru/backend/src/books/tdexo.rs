//! Thomas R. DeMark and Jason Perl, "DeMark on Day Trading Options" (McGraw-Hill; D012482), Chapter 9 "TD Exit One", pp.291-294 (pdf 302-305, 345): the three-requirement low-risk buy and sell, entered at the TD Differential level and closed the same day.
//! "there are three requirements for a TD Exit One low-risk buy: 1. three consecutive down close price bars (close[1] < close[2] < close[3] < close[4]); 2. the current open greater than the close one bar ago and the current low below the close one bar ago; 3. the price range one bar ago (chart high to low) greater than the true price range two bars ago" (p.292); the entry is "one tick less than the close one price bar ago" or, by TD Differential, "one tick below the previous price bar's low" (p.293); "we typically exit our day trades prior to 15 to 30 minutes before the close" (p.345).
//! Book id `tdexo`. Lane K5 (16 Dec 2026). One card on the Norgate continuous E-mini S&P 500 (futures.rs CARDS_K5TD), the held series standing in for the full-size S&P 500 future of Figure 9.3 (December 1998).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;

pub const BOOK: &str = "tdexo";
pub const ID: &str = "tdexo_exit_one";
pub fn reviewed(id: &str) -> bool { id == ID }

const NOTE: &str = "[Printed indicator with chart examples; unverified] TD Exit One as a one-day trade on daily bars, long and short (the sell is the mirror, p.293-294). Setup (p.292): three down closes in a row (close one bar ago below the close two, three and four bars ago in turn), the open above the close one bar ago, the low at or below it, and the range one bar ago (high minus low) above the true range two bars ago (true high minus true low, the high or low extended to the close before). Entry level (p.293): one tick below the close one bar ago when the close-to-low gap one bar ago is larger than the gap two bars ago (TD Differential), otherwise one tick below the low one bar ago; filled only when the day trades down to that level. 4 unstated choices (R4 #339), each a labelled reading: (1) the exit is the close of the entry day (the book says 15 to 30 minutes before the close, p.345, which daily bars cannot show); (2) no stop and no target (the book gives none, p.344); (3) the Norgate continuous E-mini S&P 500 with a 0.25 tick (param tick), the series we hold (Figure 9.3 charts the full-size S&P 500 future, December 1998, which we do not hold, so the E-mini is a labelled stand-in); (4) the one-third position at the open on a day that never reaches the level (p.293) is not coded, those days are no trade, and the option purchase is replaced by the underlying future. When the two close-to-low gaps are equal (the differential is neither greater nor less) the book is silent: the low-based level is used, a declared reading that only picks between the book's two printed levels and is not counted among the four choices. A comparison of equal values is not a setup (the book's wording is strictly less or greater). Costs 0.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "TD Exit One: three same-direction closes, a gap against the move and a wider last bar, entered at the TD Differential level and closed the same day", group: "DeMark on Day Trading Options · TD Exit One", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"three requirements for a TD Exit One low-risk buy\": three consecutive down closes; the open above the close one bar ago and the low below it; the range one bar ago above the true range two bars ago (p.292); the sell mirrors it with up closes and the open below the close (p.293)",
            "E|\"A low-risk buy entry occurs one tick less than the close one price bar ago\", or one tick below the low one bar ago when the close-to-low difference one bar ago is less than the one two bars ago (TD Differential, p.293)",
            "X|\"we typically exit our day trades prior to 15 to 30 minutes before the close of that trading day\" (p.345), read as the close of the entry day"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some((ID, "DeMark on Day Trading Options · TD Exit One", "TD Exit One")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    reviewed(id).then(|| vec![ParamDef { key: "tick", label: "Tick size of the market (E-mini S&P 500 0.25)", def: 0.25, min: 0.0001, max: 5., step: 0.0001 }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let tick = p.get("tick").copied().filter(|v| v.is_finite() && *v > 0.).unwrap_or(0.25);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out = vec![];
    for i in 4.max(from)..=to {
        let tr2 = h[i - 2].max(c[i - 3]) - l[i - 2].min(c[i - 3]);
        let wide = h[i - 1] - l[i - 1] > tr2;
        if !wide { continue; }
        if c[i - 1] < c[i - 2] && c[i - 2] < c[i - 3] && c[i - 3] < c[i - 4] && o[i] > c[i - 1] && l[i] < c[i - 1] {
            let lvl = if c[i - 1] - l[i - 1] > c[i - 2] - l[i - 2] { c[i - 1] - tick } else { l[i - 1] - tick };
            if l[i] <= lvl { out.push(day_trade(1., i, lvl, i, c[i], "close", "limit", i == to)); }
        } else if c[i - 1] > c[i - 2] && c[i - 2] > c[i - 3] && c[i - 3] > c[i - 4] && o[i] < c[i - 1] && h[i] > c[i - 1] {
            let lvl = if h[i - 1] - c[i - 1] > h[i - 2] - c[i - 2] { c[i - 1] + tick } else { h[i - 1] + tick };
            if h[i] >= lvl { out.push(day_trade(-1., i, lvl, i, c[i], "close", "limit", i == to)); }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn buys_the_level_and_exits_at_the_close() {
        // bars: four falling closes with a wide last bar, then a gap-up open that trades down through the level
        let bars = [(100., 101., 99., 100.), (100., 100., 97., 98.), (98., 98., 95.5, 96.), (96., 96., 93., 94.), (94.5, 94.5, 89., 90.), (91., 92., 88., 91.5)];
        let r: Vec<Row> = bars.iter().enumerate().map(|(i, b)| Row { ticker: "T".into(), date: format!("2020-01-{:02}", i + 1), open: b.0, high: b.1, low: b.2, close: b.3, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 2);
        assert_eq!(t[0].dir, 1.);
        assert_eq!(t[0].exit_px, 90.);
        assert!((t[0].legs[0].px - 93.75).abs() < 1e-9);
        assert!((t[1].legs[0].px - 88.75).abs() < 1e-9 && t[1].exit_px == 91.5 && t[1].open);
        assert!(run("tdexo_x", &x, 0, 5, &Params::new()).is_none());
    }
}
