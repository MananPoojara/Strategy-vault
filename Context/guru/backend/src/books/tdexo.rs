//! Thomas R. DeMark and Jason Perl, "DeMark on Day Trading Options" (McGraw-Hill; D012482), Chapter 9 "TD Exit One", pp.291-294 (pdf 302-305, 345): the three-requirement low-risk buy and sell, entered at the TD Differential level and closed the same day.
//! "there are three requirements for a TD Exit One low-risk buy: 1. three consecutive down close price bars (close[1] < close[2] < close[3] < close[4]); 2. the current open greater than the close one bar ago and the current low below the close one bar ago; 3. the price range one bar ago (chart high to low) greater than the true price range two bars ago" (p.292); the entry is "one tick less than the close one price bar ago" or, by TD Differential, "one tick below the previous price bar's low" (p.293); "we typically exit our day trades prior to 15 to 30 minutes before the close" (p.345).
//! Book id `tdexo`. Lane K5 (16 Dec 2026). One card on the Norgate continuous E-mini S&P 500 (futures.rs CARDS_K5TD), the held series standing in for the full-size S&P 500 future of Figure 9.3 (December 1998).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;

pub const BOOK: &str = "tdexo";
pub const ID: &str = "tdexo_exit_one";
// R4 #1003: rows 14, 16, 17 of catalog-1214/missed-rules/DECIDE-1228.tsv
const CAMO: &str = "tdexo_camouflage";
const PROJ: &str = "tdexo_range_projection_fade";
const FIB: &str = "tdexo_fib_range";
pub fn reviewed(id: &str) -> bool { id == ID }
fn mine(id: &str) -> bool { [ID, CAMO, PROJ, FIB].contains(&id) }

fn card(id: &'static str, name: &'static str, rules: &'static [&'static str], notes: &'static str) -> StrategyDef {
    StrategyDef { id, name, group: "DeMark on Day Trading Options · day trades", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None }
}

const NOTE: &str = "[Printed indicator with chart examples; unverified] TD Exit One as a one-day trade on daily bars, long and short (the sell is the mirror, p.293-294). Setup (p.292): three down closes in a row (close one bar ago below the close two, three and four bars ago in turn), the open above the close one bar ago, the low at or below it, and the range one bar ago (high minus low) above the true range two bars ago (true high minus true low, the high or low extended to the close before). Entry level (p.293): one tick below the close one bar ago when the close-to-low gap one bar ago is larger than the gap two bars ago (TD Differential), otherwise one tick below the low one bar ago; filled only when the day trades down to that level. 4 unstated choices (R4 #339), each a labelled reading: (1) the exit is the close of the entry day (the book says 15 to 30 minutes before the close, p.345, which daily bars cannot show); (2) no stop and no target (the book gives none, p.344); (3) the Norgate continuous E-mini S&P 500 with a 0.25 tick (param tick), the series we hold (Figure 9.3 charts the full-size S&P 500 future, December 1998, which we do not hold, so the E-mini is a labelled stand-in); (4) the one-third position at the open on a day that never reaches the level (p.293) is not coded, those days are no trade, and the option purchase is replaced by the underlying future. When the two close-to-low gaps are equal (the differential is neither greater nor less) the book is silent: the low-based level is used, a declared reading that only picks between the book's two printed levels and is not counted among the four choices. A comparison of equal values is not a setup (the book's wording is strictly less or greater). Costs 0.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "TD Exit One: three same-direction closes, a gap against the move and a wider last bar, entered at the TD Differential level and closed the same day", group: "DeMark on Day Trading Options · TD Exit One", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"three requirements for a TD Exit One low-risk buy\": three consecutive down closes; the open above the close one bar ago and the low below it; the range one bar ago above the true range two bars ago (p.292); the sell mirrors it with up closes and the open below the close (p.293)",
            "E|\"A low-risk buy entry occurs one tick less than the close one price bar ago\", or one tick below the low one bar ago when the close-to-low difference one bar ago is less than the one two bars ago (TD Differential, p.293)",
            "X|\"we typically exit our day trades prior to 15 to 30 minutes before the close of that trading day\" (p.345), read as the close of the entry day"],
        notes: NOTE, claim: None },
    card(CAMO, "TD Camouflage: a lower low and lower close but a close above the open; buy the next open for the day", &[
        "F|\"the current price bar's low must be less than the previous price bar's low and the current price bar's close must be less than the previous price bar's close, but at the same time the current price bar's close must be greater than the current price bar's open\" (p.305-306; the sell mirrors it)",
        "E|\"traders could execute their positions at the opening of the succeeding price bar\"; no trade if that open is below the pattern's low (above its high for a sell) (p.306)",
        "X|\"day trade\": the close of the entry day"],
        "[Unstated, R4 #339: (1) the book says \"at a suspected market low\" (high) without defining it: no context filter; (2) entry at the next open, the first way the book names (the other is the pattern day's close, held overnight); (3) the exit is not printed for this pattern: the close of the entry day; (4) the book says it has \"a couple of qualifiers\" it does not identify: only the printed cancel is used.] No printed result. No stop is given. No costs. UNVERIFIED."),
    card(PROJ, "TD Range Projection fade: open inside the projected range, sell the projected high, buy the projected low", &[
        "F|X = high + low + close plus the high again if the close is above the open, the low if below, the close if equal; projected high = X/2 - low, projected low = X/2 - high (p.309)",
        "E|\"buy puts when the underlying security opens within its projected range and then exceeds upside the projected high or to buy calls when ... exceeds downside the projected low\" (p.311)",
        "X|the close of that day (\"should have been corrected by the close\", p.311)"],
        "[Unstated, R4 #339: (1) filled at the projected level once the day trades beyond it; (2) the exit is the close, which the text implies and does not print as an order; (3) a day that goes beyond both levels takes both trades; (4) an open exactly on a level counts as inside.] No stop is printed. No printed result. The underlying is sold or bought in place of the options. No costs. UNVERIFIED."),
    card(FIB, "TD Fib Range fade: a move of 1.618 true ranges to a five-day closing extreme, taken the other way at the next open", &[
        "F|\"If the market exceeds upside 1.618 times the previous trading day's true price range ... added to the prior trading day's close\", \"the close of the current day must be greater than all prior four closes\" (sell); the buy mirrors it (p.289)",
        "E|\"enter at the close of trading or at the succeeding trading day's opening provided that the open is in the direction of the anticipated trade\": for a sell, an open below the signal day's close (p.289)",
        "X|\"day trade\": the close of the entry day"],
        "[Unstated, R4 #339: (1) the previous day's true range, as in Figure 9.1 (option: the three-day average the text also names); (2) the day's high or low must exceed the level (p.289; option: the close must be outside it, the basic form of p.332); (3) entry at the next open, not at the signal close; (4) the exit is not printed for this indicator: the close of the entry day.] No stop is given. No printed result. No costs. UNVERIFIED.")]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { match id {
    ID => Some((ID, "DeMark on Day Trading Options · TD Exit One", "TD Exit One")),
    CAMO => Some((CAMO, "TD Camouflage", "TD Camouflage")),
    PROJ => Some((PROJ, "TD Range Projection fade", "TD Range Projection fade")),
    FIB => Some((FIB, "TD Fib Range", "TD Fib Range")),
    _ => None,
} }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    if id == CAMO || id == PROJ { return Some(vec![]); }
    if id == FIB { return Some(vec![p("factor", "Multiple of the true range (1.618; the book also names 2.00)", 1.618, 0.5, 4., 0.001),
        p("average", "Range: 0 = previous day, 1 = average of the previous three days", 0., 0., 1., 1.), p("close", "Trigger: 0 = high / low beyond the level, 1 = close beyond it", 0., 0., 1., 1.)]); }
    reviewed(id).then(|| vec![ParamDef { key: "tick", label: "Tick size of the market (E-mini S&P 500 0.25)", def: 0.25, min: 0.0001, max: 5., step: 0.0001 },
        p("range", "1 = last bar wider than the one before (p.292, default), 0 = no range test (DeMark, New Market Timing Techniques, pdf 169)", 1., 0., 1., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !mine(id) || from >= to || to >= x.r.len() { return None; }
    if id != ID { return Some(day_patterns(id, x, from, to, p)); }
    let tick = p.get("tick").copied().filter(|v| v.is_finite() && *v > 0.).unwrap_or(0.25);
    let need_wide = p.get("range").copied().unwrap_or(1.) >= 0.5;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out = vec![];
    for i in 4.max(from)..=to {
        let tr2 = h[i - 2].max(c[i - 3]) - l[i - 2].min(c[i - 3]);
        let wide = h[i - 1] - l[i - 1] > tr2;
        if need_wide && !wide { continue; }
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

fn day_patterns(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let g = |k: &str, d: f64| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d);
    let (factor, avg, on_close) = (g("factor", 1.618), g("average", 0.) >= 0.5, g("close", 0.) >= 0.5);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out = vec![];
    for i in from..=to {
        let mut take = |d: f64, px: f64, kind: &'static str| out.push(day_trade(d, i, px, i, c[i], "close", kind, i == to));
        if id == CAMO && i >= 2 {
            let (a, b) = (i - 2, i - 1);
            if l[b] < l[a] && c[b] < c[a] && c[b] > o[b] && o[i] >= l[b] { take(1., o[i], "open"); }
            else if h[b] > h[a] && c[b] > c[a] && c[b] < o[b] && o[i] <= h[b] { take(-1., o[i], "open"); }
        } else if id == PROJ && i >= 1 {
            let b = i - 1;
            let again = if c[b] > o[b] { h[b] } else if c[b] < o[b] { l[b] } else { c[b] };
            let x2 = (h[b] + l[b] + c[b] + again) / 2.;
            let (ph, pl) = (x2 - l[b], x2 - h[b]);
            if o[i] > ph || o[i] < pl { continue; }
            if h[i] > ph { take(-1., ph, "limit"); }
            if l[i] < pl { take(1., pl, "limit"); }
        } else if id == FIB && i >= 5 {
            let s = i - 1; // signal day
            let tr = |j: usize| h[j].max(c[j - 1]) - l[j].min(c[j - 1]);
            let range = factor * if avg { (tr(s - 1) + tr(s - 2) + tr(s - 3)) / 3. } else { tr(s - 1) };
            let (up, dn) = (if on_close { c[s] } else { h[s] }, if on_close { c[s] } else { l[s] });
            if up > c[s - 1] + range && c[s - 4..s].iter().all(|v| c[s] > *v) && o[i] < c[s] { take(-1., o[i], "open"); }
            else if dn < c[s - 1] - range && c[s - 4..s].iter().all(|v| c[s] < *v) && o[i] > c[s] { take(1., o[i], "open"); }
        }
    }
    out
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
    #[test]
    fn day_patterns_fill_where_printed() {
        // unit fixtures, no market data
        let go = |id: &str, bars: &[(f64, f64, f64, f64)]| {
            let r: Vec<Row> = bars.iter().enumerate().map(|(i, b)| Row { ticker: "T".into(), date: format!("2020-01-{:02}", i + 1), open: b.0, high: b.1, low: b.2, close: b.3, volume: None }).collect();
            let x = Ctx::new(&r, &r, &[]);
            run(id, &x, 0, r.len() - 1, &Params::new()).unwrap().iter().map(|t| (t.dir, t.legs[0].i, t.legs[0].px, t.exit_px)).collect::<Vec<_>>()
        };
        // lower low and close, close above open: buy the next open
        assert_eq!(go(CAMO, &[(10., 11., 9., 10.), (8.5, 10., 8., 9.5), (9., 11., 8.5, 10.)]), vec![(1., 2, 9., 10.)]);
        // prior bar 10/12/8/11 (up close): X/2 = 21.5, high 13.5, low 9.5 -> both sides traded
        assert_eq!(go(PROJ, &[(10., 12., 8., 11.), (11., 14., 9., 12.)]), vec![(-1., 1, 13.5, 12.), (1., 1, 9.5, 12.)]);
        // four flat closes of 10, a day to 15 closing 14, next open lower: sell it
        assert_eq!(go(FIB, &[(10., 11., 9., 10.), (10., 11., 9., 10.), (10., 11., 9., 10.), (10., 11., 9., 10.), (10., 15., 10., 14.), (13., 13.5, 11., 12.)]), vec![(-1., 5, 13., 12.)]);
    }
}
