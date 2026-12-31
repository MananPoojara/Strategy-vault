//! Duddella's three printed day-trade pivot levels on the 1-minute files (R4 #1195): floor pivot (p.40), first-hour pivot (p.48-49),
//! Fibonacci zone (p.52-53). One trade a day: a resting limit at the level, out at the target or at the last minute's close; the pages
//! print no stop for these forms. Independent reference: authors/conv-1123/codes-sdtcp/ref_min.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, filled, Bar1};
use crate::intraday_ep::Fill;

pub const IDS: &[&str] = &["sdtcp_floor_pivot", "sdtcp_first_hour_pivot", "sdtcp_fibzone"];

const FLOOR: &str = "[Declared readings] Pivot PP = (H+L+C)/3 of the prior session; R1 = 2PP-L, S1 = 2PP-H, R2/S2 = PP plus or minus (R1-S1). Three counted choices: (1) with the trend = the prior close above (below) the mean of the last 20 daily closes (trend=0 takes either side); (2) the trade is a resting limit at PP after price has been on the trend side of it that day; (3) no stop is printed, so a trade that misses the target ends at the last minute's close. Levels rounded to the market tick. One trade a day. Weekly and monthly pivots, mid-points and confluence are not coded.";
const HOUR: &str = "[Declared readings] First-hour range = the first 60 minutes (15 and 30 also named on p.48, setting range); PP, R1, S1 from its high, low and close. Three counted choices: (1) a strong (weak) market = a one-minute close above the first-hour high (below its low), first of the two; (2) the pullback is bought (sold) by a limit at PP from the next minute; (3) no stop is printed for this form, so it ends at the last minute's close if R1 (S1) is not reached. The breakout form of the p.49 example (targets R2, R3, stop a few ticks under PP) is not coded.";
const ZONE: &str = "[Declared readings] PP = (H+L+C)/3 and DR = H-L of the prior session; support S1 = PP-0.5DR to 0.618DR, resistance the mirror. Four counted choices: (1) the order sits at the near edge of the band (0.5; setting entry 0.618 = far edge); (2) the exit is the near edge of the opposite band (setting target); (3) both sides, whichever level trades first after price was inside them, one trade a day; (4) no stop is printed, so it ends at the last minute's close. The page's zone-probability study of open and close is not coded.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, rules, notes| StrategyDef { id, name, group: "Duddella Trade Chart Patterns", session: 0, dir: "Both", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: "sdtcp", rules, notes, claim: None };
    vec![
        d("sdtcp_floor_pivot", "Floor pivot day trade: with the trend, enter at the pivot, exit at R1 / S1", &[
            "F|\"Pivot Point (PP) = (H+L+C)/3\" (p.40)",
            "E|\"They buy or sell these pivot levels and exit at either the first or second resistance levels\" (p.40), \"in the direction of the trend\" (p.40)",
            "X|The first resistance (support) level, else the session's close"], FLOOR),
        d("sdtcp_first_hour_pivot", "First-hour pivot: after a break of the first-hour range, enter on the pullback to its pivot", &[
            "F|\"trading above the first hour high and above the first hour pivot sets the market in a bullish mode\" (p.48)",
            "E|\"a long trade is initiated when prices pullback to the Opening Range pivot\" (p.48)",
            "X|\"A target for this trade is set at the first resistance\" (p.48), else the session's close"], HOUR),
        d("sdtcp_fibzone", "Fibonacci zone pivots: buy the support band, sell the resistance band", &[
            "F|\"First Support (S1) = PP - 0.5*DR\"; \"Support Band (SB1) = PP - 0.618*DR\" (p.52)",
            "E|The example \"found support near the 'support' band\" (p.53): a limit at the band",
            "X|The example \"closed in the 'resistance band'\" (p.53): the opposite band, else the session's close"], ZONE),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        "sdtcp_floor_pivot" => Some(("sdtcp_floor_pivot", "Duddella floor pivot", "pivot to R1")),
        "sdtcp_first_hour_pivot" => Some(("sdtcp_first_hour_pivot", "Duddella first-hour pivot", "pullback to R1")),
        "sdtcp_fibzone" => Some(("sdtcp_fibzone", "Duddella FibZone", "0.5 band to band")),
        _ => None,
    }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        "sdtcp_floor_pivot" => Some(vec![p("target", "1 = exit at R1 / S1, 2 = at R2 / S2 (1)", 1., 1., 2., 1.), p("trend", "Trend average, daily closes (20; 0 = either side)", 20., 0., 200., 5.)]),
        "sdtcp_first_hour_pivot" => Some(vec![p("range", "Opening range, minutes (60; 15 and 30 printed)", 60., 15., 120., 15.)]),
        "sdtcp_fibzone" => Some(vec![p("entry", "Entry level, x prior range from PP (0.5; 0.618)", 0.5, 0.382, 1.382, 0.001),
            p("target", "Target level, x prior range the other side of PP (0.5)", 0.5, 0.382, 1.382, 0.001)]),
        _ => None,
    }
}

/// A limit entry: side, level, target, first minute index it is live, whether price has already been beyond the level.
#[derive(Clone, Copy)]
struct Order { d: f64, e: f64, t: f64, s: usize, armed: bool }

/// The first order to fill, then its target or the last close: (side, entry minute, price, exit minute, price, why).
fn trade(m: &[Bar1], mut orders: Vec<Order>) -> Option<(f64, usize, f64, usize, f64, &'static str)> {
    orders.retain(|o| o.d * (o.t - o.e) > 0.0);
    let (k, o, px) = m.iter().enumerate().find_map(|(k, b)| {
        let mut hit: Vec<(Order, f64)> = vec![];
        for o in orders.iter_mut().filter(|o| k >= o.s) {
            o.armed |= o.d * (b.o - o.e) > 0.0;
            let far = if o.d > 0.0 { b.l } else { b.h };
            if o.armed && o.d * (o.e - far) >= 0.0 { hit.push((*o, if o.d * (b.o - o.e) <= 0.0 { b.o } else { o.e })); }
            o.armed |= o.d * (b.c - o.e) > 0.0;
        }
        hit.into_iter().min_by(|a, c| (a.1 - b.o).abs().total_cmp(&(c.1 - b.o).abs())).map(|(o, px)| (k, o, px))
    })?;
    let (d, t) = (o.d, o.t);
    // in the entry minute the target counts only when that minute also closes beyond it (the order inside a bar is unknown)
    if d * (m[k].c - t) >= 0.0 { return Some((d, k, px, k, t, "target")); }
    for (j, b) in m.iter().enumerate().skip(k + 1) {
        if d * ((if d > 0.0 { b.h } else { b.l }) - t) >= 0.0 { return Some((d, k, px, j, if d * (b.o - t) > 0.0 { b.o } else { t }, "target")); }
    }
    Some((d, k, px, m.len() - 1, m[m.len() - 1].c, "square-off"))
}

fn hlc(m: &[Bar1]) -> Option<(f64, f64, f64)> {
    let c = m.last()?.c;
    Some((m.iter().fold(f64::MIN, |a, z| a.max(z.h)), m.iter().fold(f64::MAX, |a, z| a.min(z.l)), c))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !IDS.contains(&id) || to >= x.c.len() || from > to { return None; }
    if x.minutes.is_none() { return Some(vec![]); }
    let g = |k: &str| crate::books::jb624::getp(id, p, k);
    let tick = x.market_tick();
    let r = |v: f64| (v / tick + 0.5).floor() * tick;
    let mut out = vec![];
    for i in from.max(1)..=to {
        let Some(m) = crate::intraday_w2b::day(x, i).filter(|m| !m.is_empty()) else { continue };
        let prior = || crate::intraday_w2b::full_day(x, i - 1).and_then(|z| hlc(&z));
        let order = |d: f64, e: f64, t: f64| Order { d, e: r(e), t: r(t), s: 0, armed: false };
        let orders = match id {
            "sdtcp_floor_pivot" => {
                let Some((h, l, c)) = prior() else { continue };
                let pp = (h + l + c) / 3.0;
                let (r1, s1) = (2.0 * pp - l, 2.0 * pp - h);
                let far = g("target") >= 2.0;
                let n = g("trend").round() as usize;
                let side = if n == 0 { 0.0 } else if i >= n { let avg = x.c[i - n..i].iter().sum::<f64>() / n as f64; if x.c[i - 1] > avg { 1.0 } else if x.c[i - 1] < avg { -1.0 } else { continue } } else { continue };
                [order(1.0, pp, if far { pp + r1 - s1 } else { r1 }), order(-1.0, pp, if far { pp - (r1 - s1) } else { s1 })].into_iter().filter(|o| side == 0.0 || o.d == side).collect()
            }
            "sdtcp_first_hour_pivot" => {
                let end = crate::intraday::session_open(&x.r[i].ticker, &x.r[i].date) + g("range").round() as u16;
                // levels from every minute of the range, the walk from the day's live minutes
                let Some((h, l, c)) = crate::intraday_w2b::full_day(x, i).and_then(|z| hlc(&z[..z.partition_point(|b| b.m < end)])) else { continue };
                let pp = (h + l + c) / 3.0;
                let Some((k, d)) = m.iter().enumerate().filter(|(_, b)| b.m >= end).find_map(|(k, b)| if b.c > h { Some((k, 1.0)) } else if b.c < l { Some((k, -1.0)) } else { None }) else { continue };
                vec![Order { d, e: r(pp), t: r(2.0 * pp - if d > 0.0 { l } else { h }), s: k + 1, armed: true }]
            }
            _ => {
                let Some((h, l, c)) = prior() else { continue };
                let (pp, dr, a, b) = ((h + l + c) / 3.0, h - l, g("entry"), g("target"));
                vec![order(1.0, pp - a * dr, pp + b * dr), order(-1.0, pp + a * dr, pp - b * dr)]
            }
        };
        let Some((d, k, px, j, xp, why)) = trade(&m, orders) else { continue };
        let ef = if px == m[k].o { Fill::Open } else { Fill::Touch };
        let xf = if why == "square-off" { Fill::Close } else if xp == m[j].o { Fill::Open } else { Fill::Touch };
        out.push(filled(&x.r[i].ticker, day_trade(d, i, px, i, xp, why, "limit", false), (m[k].m, ef), (m[j].m, xf)));
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn b(m: u16, o: f64, h: f64, l: f64, c: f64) -> Bar1 { Bar1 { m, o, h, l, c } }
    #[test]
    fn limit_arms_from_the_right_side_and_target_waits_for_the_next_minute() {
        let long = Order { d: 1.0, e: 100.0, t: 102.0, s: 0, armed: false };
        // opens below the level (no fill), closes above it, then pulls back: filled at 100; the entry minute's high does not count
        let m = [b(570, 99.0, 99.5, 98.0, 99.0), b(571, 99.0, 101.0, 99.0, 101.0), b(572, 101.0, 103.0, 99.9, 101.0), b(573, 101.0, 102.5, 100.5, 101.0)];
        assert_eq!(trade(&m, vec![long]), Some((1.0, 2, 100.0, 3, 102.0, "target")));
        // gap through the level after being armed: fill at the open, out at the last close
        let m = [b(570, 101.0, 101.0, 100.5, 100.8), b(571, 99.0, 99.5, 98.5, 99.0)];
        assert_eq!(trade(&m, vec![long]), Some((1.0, 1, 99.0, 1, 99.0, "square-off")));
        assert_eq!(trade(&[b(570, 99.0, 99.5, 98.0, 99.0)], vec![long]), None);
    }
    /// K1_SD_OUT=<csv> VAULT_US=.. VAULT_IDX=.. VAULT_M1_DIR=.. cargo test --release k1_sdtcp_min_dump -- --ignored; then
    /// authors/titles-1030/K1w/cmp_ref.py ref_min <csv> SPY,"NIFTY 50" with codes-sdtcp on PYTHONPATH.
    #[test]
    #[ignore]
    fn k1_sdtcp_min_dump() {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K1_SD_OUT").unwrap()).unwrap());
        for (file, t) in [("VAULT_US", "SPY"), ("VAULT_IDX", "NIFTY 50")] {
            let rows = crate::load_csv(&std::env::var(file).unwrap()).unwrap().remove(t).unwrap();
            let mut x = Ctx::new(&rows, &rows, &[]);
            x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(&std::env::var("VAULT_M1_DIR").unwrap(), t).unwrap())));
            let from = rows.partition_point(|r| r.date.as_str() < x.minutes.unwrap().first());
            for key in ["sdtcp_floor_pivot", "sdtcp_floor_pivot|target=2", "sdtcp_floor_pivot|trend=0", "sdtcp_first_hour_pivot", "sdtcp_first_hour_pivot|range=30", "sdtcp_fibzone", "sdtcp_fibzone|entry=0.618"] {
                let (id, kv) = key.split_once('|').unwrap_or((key, ""));
                let mut p = Params::new();
                if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
                for z in run(id, &x, from, rows.len() - 1, &p).unwrap() {
                    writeln!(f, "{key},{t},{},{},{},{},{},\"{}\",{}", z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap();
                }
            }
        }
    }
}
