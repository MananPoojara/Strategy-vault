//! Anthony Trongone, "Trading In The Middle Zone" (Stocks & Commodities V24:12, Dec 2006, pp.32-36; research share Trading Knowledge I/Stocks & Commodities DVD
//! 11.26/VOLUMES/V24/C12/228TRON.pdf, text layer). Book id `trmz`. The Nasdaq-100 ETF (QQQQ) is read for 09:30-10:35 ET (the opening 65 minutes): its direction and its
//! high-low range decide whether a buy-stop 0.5% above and / or a sell-stop 0.5% below the 10:35 price is placed; every order and position ends at 14:55 ET.
//! Run on NSE index minutes (declared adaptation, lead decision Q550 / R4 #380: the cent thresholds scaled by the day's open / the book's 36.94 average QQQQ close; clock times
//! mapped by the same offset from the session open). Lane K1 (3 Dec 2026, Q550). Independent reference authors/conv-1123/K1/q550/trmz_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, first_touch, session_open, Level, Touch};

pub const BOOK: &str = "trmz";
const ID: &str = "trmz_middle_zone";

const NOTE: &str = "[Declared adaptation, lead decision Q550 (R4 #380 precedent, lebsp_piranha2); 4 card-specific unstated choices] The article's book instrument is the QQQQ (Nasdaq-100 ETF), 5-minute bars 12 Jan 2004 to 14 Oct 2005 (444 days; the book instrument's minutes are not held, so no book-instrument run). Printed rules (Figure 1 and 3, text of 'Tradable plays'): the opening zone is 09:30-10:35 ET (the first 65 minutes), the middle zone 10:35-14:55 ET; price direction = the 10:35 price against the 09:30 price; price range = highest - lowest price in 09:30-10:35. Rising opening: long if range > 22 cents, short if range > 22 cents. Falling opening: long if range < 20 cents or range > 24 cents, short if range > 22 cents. Orders: buy-stop 0.5% above the 10:35 price, sell-stop 0.5% below it, 'we terminate all orders at 14:55'; the article gives no stop and no profit target, the trades are the 'plays' between the stop fill and 14:55. Scaling to an NSE index: the cent thresholds (20 / 22 / 24) are scaled by the day's opening price over 36.94 (the book's average QQQQ close, p.ref), so 22 cents = 0.60% of the price; the 0.5% levels are percentages and need no scaling; clock times are mapped by the same offset from the session open (09:15 IST: opening zone 09:15-10:20, middle zone to 14:40). Choices: (1) the 10:35 price is the close of the last opening-zone minute; (2) when both orders are live the first touched fills and the other is cancelled (one position a day); a minute that reaches both levels fills the one nearer its open; (3) the position is closed at the close of the last minute before 14:55-equivalent; (4) an exactly flat opening (10:35 price = open) has no play. Index minutes only (NIFTY 50, NIFTYBANK).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Trongone Middle Zone: opening-65-minute direction and range pick a buy-stop / sell-stop 0.5% from the 10:35 price, out at the zone end", group: "Trongone · Middle Zone (Nasdaq-100 ETF, adapted)", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|Figure 1: prices rise + range > 22 cents = long; prices fall + range < 20 cents = long; prices fall + range > 24 cents = long; rise or fall + range > 22 cents = short (09:30-10:35 ET; Figure 1 prints '< 22' in the falling short row, a misprint: Figure 3 and the text say > 22)",
            "E|\"Place a buy-stop order to buy shares at 1/2% above the 10:35 price ... a sell-stop order to sell shares at 1/2% below the 10:35 price\"",
            "X|\"Whether or not we are in a position, we terminate all orders at 14:55\" (the middle zone ends at 14:55 ET)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("trmz_middle_zone", "Trongone middle zone", "opening range and direction, stop entry")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("pct", "Stop-order distance from the 10:35 price, % (printed 1/2%)", 0.5, 0.25, 1.0, 0.25), p("ref", "Book's average QQQQ close the cent thresholds are scaled against (printed 36.94)", 36.94, 20., 60., 1.), p("c1", "Range threshold, cents: fall + range below it = long (printed 20)", 20., 10., 30., 2.), p("c2", "Range threshold, cents (printed 22)", 22., 10., 30., 2.), p("c3", "Range threshold, cents: fall + range above it = long (printed 24)", 24., 10., 36., 2.)])
}

const OPENING: u16 = 65; // minutes of the opening zone (09:30-10:35)
const ZONE_END: u16 = 325; // minutes from the open to 14:55

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (pct, rf) = (g("pct", 0.5) / 100.0, g("ref", 36.94));
    let (c1, c2, c3) = (g("c1", 20.), g("c2", 22.), g("c3", 24.));
    let Some(mm) = x.minutes else { return Some(vec![]) };
    let mut out = Vec::new();
    for i in from..=to {
        let (date, ticker) = (&x.r[i].date, &x.r[i].ticker);
        let Some(bars) = mm.day(date) else { continue };
        let open = session_open(ticker, date);
        let opening: Vec<_> = bars.iter().filter(|b| b.m >= open && b.m < open + OPENING).collect();
        if opening.is_empty() { continue; }
        let (o0, p1) = (opening[0].o, opening[opening.len() - 1].c);
        let hi = opening.iter().map(|b| b.h).fold(f64::MIN, f64::max);
        let lo = opening.iter().map(|b| b.l).fold(f64::MAX, f64::min);
        let s = o0 / rf / 100.0; // one cent in index units
        let rng = hi - lo;
        let (rise, fall) = (p1 > o0, p1 < o0);
        let long_ok = (rise && rng > c2 * s) || (fall && (rng < c1 * s || rng > c3 * s));
        let short_ok = (rise || fall) && rng > c2 * s;
        if !(long_ok || short_ok) { continue; }
        let zone: Vec<_> = bars.iter().copied().filter(|b| b.m >= open + OPENING && b.m < open + ZONE_END).collect();
        if zone.is_empty() { continue; }
        let mut levels = Vec::new();
        let mut dirs = Vec::new();
        if long_ok { levels.push(Level { up: true, px: p1 * (1.0 + pct) }); dirs.push(1.0); }
        if short_ok { levels.push(Level { up: false, px: p1 * (1.0 - pct) }); dirs.push(-1.0); }
        let (k, px, bar) = match first_touch(&zone, 0, &levels) {
            Touch::Hit { k, px, bar } => (k, px, bar),
            Touch::Ambiguous { bar } => { // the level nearer the minute's open fills
                let b = &zone[bar];
                let k = if (b.o - levels[0].px).abs() <= (b.o - levels[1].px).abs() { 0 } else { 1 };
                (k, crate::intraday::fill_px(b, levels[k]), bar)
            }
            Touch::None => continue,
        };
        let (b, z) = (&zone[bar], &zone[zone.len() - 1]);
        out.push(crate::intraday::filled(ticker, day_trade(dirs[k], i, px, i, z.c, "closed at the end of the middle zone", "stop", false), (b.m, crate::intraday_ep::Fill::level(b, px)), (z.m, crate::intraday_ep::Fill::Close)));
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trmz_without_minutes_is_empty() {
        let r = super::super::sctraub::tests::bars(300);
        let x = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
    }
}
