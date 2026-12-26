//! Ultimate Trading Zones (ultimatetradingzones.com course, 2007; research share Trading Knowledge I/Ultimate Trading Zones
//! Complete Course & Videos/UltimateTradingZones3344.pdf, manual pp.13-16 and the worked Example #1, pp.20-26). Book id `utz`.
//! Intraday S&P E-mini rule run on real 1-minute bars: the day is cut into 30-minute zones; after each zone the next zone's
//! short and long entry are the zone's close plus / minus one third of its range; one trade per zone, first level reached.
//! Lane K4 (24 Nov 2026, R4 #397). Independent pandas reference: authors/code-1123/ref/utz_ref.py.
use crate::intraday_ep::Fill;
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{first_touch, fill_px, Level, Touch};

pub const BOOK: &str = "utz";
/// The S&P level of the manual's Example #1 (zone close 1460.25 on 30 Aug 2007): one scaling rule, 1 S&P point = 1/1460 of the price.
const REF: f64 = 1460.0;
const ZONE: u16 = 30;

const NOTE: &str = "[Declared readings] Ultimate Trading Zones manual pp.13-16, Example #1 pp.20-26 (S&P E-mini, 30 Aug 2007). The trading day is cut into 30-minute zones from the session open; no trade in the first zone ('no previous price action'). After each zone: range = high - low of that zone; short entry = close + range/3, long entry = close - range/3 (the printed spreadsheet columns, checked on the manual's two worked rows: H 1463 L 1452.5 C 1460.25 -> 3.50, short 1463.75, long 1456.75; H 1464.5 L 1458.25 C 1463.25 -> 2.08, 1465.33 / 1461.17). The short entry is rounded up and the long entry down to the tick (p.25). In the next zone one trade only, whichever level is reached first (short on the way up, long on the way down), no trade held past the zone: out at the zone's last close. Target 1 point and stop 1 point (risk:reward 1:1, p.16; the manual allows 1-2 points). Four labelled readings: (1) one scaling rule, 1 S&P point = 1/1460 of the entry price, so the NSE runs trade the same percentage (for stocks the manual prints a target of 5-15 cents, p.16; SPY runs on these scaled points instead); (2) only complete 30-minute zones are traded (11 trade zones on a 9:15-15:30 NSE day, 12 on the US day); (3) the target and stop are tested from the minute after the entry minute (from the entry minute itself when the order filled at that minute's open), and a minute that touches both uses the level nearer its open (when both are equally near, within 1e-9 of the price: the stop before the target, and for the two entry levels the first listed one, the short entry); (4) no trade in a zone whose previous zone has range 0 (within 1e-9 of the price): short and long entry would be the same price and the manual says nothing about it, so this is our reading. Departure from the book: its printed rules to skip trading around a list of US economic releases, and to skip a stock with news that day, are not applied (we have no matching NSE release calendar).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "utz_zones", name: "Ultimate Trading Zones: 30-minute zone range trades, one trade per zone", group: "Ultimate Trading Zones (course, 2007)", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Our job ... is to collect the previous 30-minutes High Low and Close prices\"; the day is cut into 30-minute \"trade zones\" (p.14) and there is \"no trade taken during the first 30 minutes\" (p.13)",
            "F|Spreadsheet (worked rows, p.23-24): range = high - low of the finished zone; short entry = close + range/3, long entry = close - range/3, short rounded up and long down to the tick (p.25)",
            "E|\"we look to get short on the way up and long on the way down ... We only look to take one trade per trade zone, whichever trade is triggered first, Long or Short\" (p.14)",
            "X|\"Our risk reward ratio is 1:1. So for every one point we set as a target we are willing to risk the same amount\" (p.16): S&P E-mini target 1 point, stop 1 point",
            "X|\"No trade is held past the 30-minute period trade zone in which it was entered. Close the position before the next 30-minute trade zone begins\" (p.14)"],
        notes: NOTE, claim: None }]
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != "utz_zones" { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("target", "Target in S&P points at the 1460 reference level (printed: 1-2 points for the E-mini)", 1., 0.5, 3., 0.5),
              p("stop", "Stop in S&P points at the 1460 reference level (printed: the same as the target, 1:1)", 1., 0.5, 3., 0.5)])
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "utz_zones").then_some(("utz_zones", "Ultimate Trading Zones", "30-minute zones, close +/- range/3, 1:1 points"))
}

fn tick_up(v: f64, t: f64) -> f64 { (v / t - 1e-9).ceil() * t }
fn tick_dn(v: f64, t: f64) -> f64 { (v / t + 1e-9).floor() * t }

/// Exits start at the entry minute when the order filled at its open (#923: equal within same_px), else at the next one.
fn exit_from(bar: usize, px: f64, open: f64) -> usize { bar + usize::from(!crate::intraday::same_px(px, open)) }

/// Which of two levels a minute that touches both met first: the nearer to its open; equally far (within 1e-9 of the price) = `tie` (R4 #939).
fn pick(lv: &[Level; 2], open: f64, tie: usize) -> usize {
    let (a, b) = ((lv[0].px - open).abs(), (lv[1].px - open).abs());
    if (a - b).abs() <= 1e-9 * open.abs() { tie } else { usize::from(b < a) }
}

/// R4 #725: the fill registry keys on direction and prices, so twins of one day cannot each name their minutes; they stay unregistered.
fn register(ticker: &str, day: Vec<(Trade, (u16, Fill), (u16, Fill))>, out: &mut Vec<Trade>) {
    let key = |t: &Trade| (t.dir.to_bits(), t.legs[0].px.to_bits(), t.exit_px.to_bits());
    let keys: Vec<_> = day.iter().map(|d| key(&d.0)).collect();
    for (t, e, x) in day {
        let twin = keys.iter().filter(|&&k| k == key(&t)).count() > 1;
        out.push(if twin { t } else { crate::intraday::filled(ticker, t, e, x) });
    }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != "utz_zones" { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (tgt, stp) = (g("target", 1.), g("stop", 1.));
    let tick = x.market_tick();
    let mut out = Vec::new();
    for j in from..=to.min(x.r.len().saturating_sub(1)) {
        let Some(b) = crate::intraday_w2b::day(x, j) else { continue };
        if b.is_empty() { continue; }
        let m0 = crate::intraday::session_open(&x.r[j].ticker, &x.r[j].date); // grid from the session open (R4 #662)
        let zone = |k: u16| -> Vec<crate::intraday::Bar1> { b.iter().copied().filter(|z| z.m >= m0 + k * ZONE && z.m < m0 + (k + 1) * ZONE).collect() };
        let last = b.last().map_or(0, |z| z.m);
        let mut k = 0u16;
        let mut day = Vec::new(); // (trade, entry fill, exit fill)
        loop {
            let zk = zone(k);
            let nxt = zone(k + 1);
            // only complete 30-minute zones are traded
            if zk.is_empty() || nxt.is_empty() || last + 1 < m0 + (k + 2) * ZONE { break; }
            k += 1;
            let hi = zk.iter().map(|z| z.h).fold(f64::MIN, f64::max);
            let lo = zk.iter().map(|z| z.l).fold(f64::MAX, f64::min);
            let c = zk[zk.len() - 1].c;
            if hi - lo <= 1e-9 * c.abs() { continue; } // R4 #935 [our reading]: a zone with no range gives one price for both sides
            let r = (hi - lo) / 3.;
            let lv = [Level { up: true, px: tick_up(c + r, tick) }, Level { up: false, px: tick_dn(c - r, tick) }];
            let (which, bar, px) = match first_touch(&nxt, 0, &lv) {
                Touch::Hit { k, bar, px } => (k, bar, px),
                Touch::Ambiguous { bar } => {
                    let z = &nxt[bar];
                    let k = pick(&lv, z.o, 0); // tie: the short entry, listed first
                    (k, bar, fill_px(z, lv[k]))
                }
                Touch::None => continue,
            };
            let dir = if which == 0 { -1.0 } else { 1.0 }; // the upper level is the short entry
            let (t, s) = (px / REF * tgt, px / REF * stp);
            let ex = [Level { up: dir > 0., px: px + dir * t }, Level { up: dir < 0., px: px - dir * s }]; // target in the trade's direction, stop against it
            let hit = crate::intraday_w2b::first_exit(&nxt, exit_from(bar, px, nxt[bar].o), &ex).map(|(k, m, f, both)| {
                if !both { return (k, m, f, both); }
                let k = pick(&ex, nxt[m].o, 1); // tie: the stop before the target
                (k, m, fill_px(&nxt[m], ex[k]), both)
            });
            let (xp, why, xa) = match hit {
                Some((0, m, f, _)) => (f, "target", (nxt[m].m, Fill::level(&nxt[m], f))),
                Some((_, m, f, _)) => (f, "stop", (nxt[m].m, Fill::level(&nxt[m], f))),
                None => (nxt[nxt.len() - 1].c, "zone end close", (nxt[nxt.len() - 1].m, Fill::Close)),
            };
            day.push((Trade { dir, legs: vec![Leg { i: j, px, w: 1.0 }], exit_i: j, exit_px: xp, reason: format!("{why}"), entry_kind: "limit", signal_i: j, open: false, exits: vec![] }, (nxt[bar].m, Fill::level(&nxt[bar], px)), xa));
        }
        register(&x.r[j].ticker, day, &mut out);
    }
    Some(out)
}


#[cfg(test)]
mod fill_tests {
    use super::*;
    #[test]
    fn a_fill_a_float_hair_from_the_open_is_tested_in_its_minute() {
        assert_eq!(exit_from(3, 1463.75 + 2e-13, 1463.75), 3);
        assert_eq!(exit_from(3, 1463.75, 1463.74), 4);
    }
    #[test]
    fn levels_a_float_hair_apart_in_distance_are_a_tie() {
        let lv = |a: f64, b: f64| [Level { up: true, px: a }, Level { up: false, px: b }];
        assert_eq!(pick(&lv(101.0 + 1e-12, 99.0), 100.0, 1), 1);
        assert_eq!(pick(&lv(101.0, 99.0 - 1e-12), 100.0, 0), 0);
        assert_eq!(pick(&lv(100.5, 99.0), 100.0, 1), 0);
        assert_eq!(pick(&lv(101.0, 99.5), 100.0, 0), 1);
    }
    #[test]
    fn twins_of_one_day_register_no_fill_minutes() {
        let t = |px: f64| Trade { dir: 1.0, legs: vec![Leg { i: 0, px, w: 1.0 }], exit_i: 0, exit_px: px + 1.0, reason: String::new(), entry_kind: "limit", signal_i: 0, open: false, exits: vec![] };
        crate::intraday::clear_fills();
        let mut out = Vec::new();
        register("T", vec![(t(1.0), (600, Fill::Close), (601, Fill::Close)), (t(1.0), (700, Fill::Close), (701, Fill::Close)), (t(5.0), (800, Fill::Close), (801, Fill::Close))], &mut out);
        assert_eq!(crate::intraday::fill_minutes("T", &out[0]), None);
        assert_eq!(crate::intraday::fill_minutes("T", &out[2]), Some((800, 801, true)));
    }
}
