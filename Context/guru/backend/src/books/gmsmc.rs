//! W. D. Gann, "The W.D. Gann Master Stock Market Course" (compiled 2004; book id `gmsmc`; catalogue row D033645; text layer read), Chapter 8 "Form reading and rules for
//! determining trend" (printed p.240-261; the Trend Line Indications on p.243, "same rules on a daily chart" p.255): the Green Trend Line is moved up to the top of
//! the first week that makes a higher bottom AND a higher top than the previous week and stays green while that continues; the first week with a lower bottom than the
//! previous week turns the line red; "BUY WHEN THE RED TREND LINE CHANGES TO GREEN, SELL WHEN THE GREEN TREND LINE CHANGES TO RED". Lane K6 (16 Dec 2026).
//! Reference authors/conv-1214/K6/gmsmc_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "gmsmc";
const ID: &str = "gmsmc_trendline";
const ON_ID: &str = "gmsmc_overnight";

const ON_NOTE: &str = "[Declared adaptation (R4 #340/#364, #380) + 4 counted unstated readings (#339/#400)] Printed (Chapter 3, pp.72-75 = printed pp.69-72, 'purely mechanical ... you use no judgement but simply follow rules and reverse your position when the Overnight Chart indicates it'): the Overnight Chart is taken from the daily high and low chart; 'as long as a stock makes higher bottoms each day, you move the Overnight Chart up, but the first day it makes 1/4 point or more under a previous day's bottom you move the Overnight Chart down to this level, but always recording the highest top reached before the Overnight Chart turns. Then as long as the Overnight Chart makes lower bottoms, you continue to move it down. Should it make a higher bottom and a lower top the same day, you would move it up to the top of that day because the Overnight Chart is based on bottoms'; a wide day is taken high first, then low. Rule 4/7: when the chart reverses, reverse the position and go with the trend. Coded: always in the market, short when the chart turns down, long when it turns up. The printed record of the highest top reached before the chart turns, and the 'higher bottom and lower top the same day: move it up to the top of that day' step, only fix the chart\'s drawn level and are NOT coded: the position follows the turn of direction alone, so no trade depends on them. Unstated: (1) the 1/4 point of a 1915 stock around $50 is a fixed price amount, scaled to a percentage of the chart bottom (0.5 percent, 0.25 / 50), option p.pct; (2) fills: the short at the break level (1/4 point under the previous bottom, the day's open if it gaps below), the long at the next open because a higher bottom is only known when the day is complete; (3) in a down chart the first day with a higher bottom than the previous chart bottom turns it up, whatever its top; a day inside the 1/4 point band changes nothing; (4) no position until the first turn of the chart, which starts up on the first bar of the run. Not coded: the stop orders of 1 or 3 points, buying or selling on double and triple tops or bottoms, the Resistance Levels (half-way points), doubling up and pyramiding (Rules 1-9) and the capital rule: they need discretion about which bottoms count or sizing the unit method does not give. The printed U.S. Steel record 1915-1930 (pp.76-115) is a discretionary use of those rules and is not reproduced; no printed figure is compared. One unit, no costs.";

const NOTE: &str = "[Declared adaptation (R4 #340/#364) + 3 counted unstated choices (#339/#400)] The book studies the Dow-Jones 20 Railroad averages 1896-1914 weekly; the rule is run on the index series we hold, one fixed unit, no costs. A week is Monday to Sunday, its bar is the high and low of its trading days. (1) The line changes at the week's last close and the order is filled at the next open (the causal default, R4 #373/#469; NIFTY 50 entries start at the real-open date 2011-01-01); (2) a week with a higher bottom but not a higher top, or a higher top but not a higher bottom, leaves the colour unchanged (the book names only the two changes), and a position needs a red line first (no trade before the first red week, so no guess at the starting colour); (3) the sell is an exit to flat (long only), the book says SELL and prints no short rule; the labelled option short = 1 reverses and sells short at the change to red. The 1 to 3 point stop of the book's buying-point rules (p.244) is not used: it belongs to the old-top/old-bottom rules, not to the trend line rule.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Gann: buy when the weekly trend line changes red to green, sell when green to red", group: "W.D. Gann Master Stock Market Course", dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
        "E|\"BUY WHEN THE RED TREND LINE CHANGES TO GREEN\" (p.243): the first week that makes a higher bottom and a higher top than the previous week turns the line green",
        "X|\"SELL WHEN THE GREEN TREND LINE CHANGES TO RED\" (p.243): the first week with a lower bottom than the previous week turns the line red",
    ] },
    StrategyDef { id: ON_ID, name: "Gann Overnight Chart: reverse long and short when the bottoms-based chart turns (1/4 point break)", group: "W.D. Gann Master Stock Market Course", dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: ON_NOTE, claim: None, rules: &[
        "F|\"As long as a stock makes higher bottoms each day, you move the Overnight Chart up, but the first day it makes 1/4 point or more under a previous day's bottom you move the Overnight Chart down to this level\" (p.72)",
        "F|\"Then as long as the Overnight Chart makes lower bottoms, you continue to move it down. Should it make a higher bottom and a lower top the same day, you would move it up to the top of that day because the Overnight Chart is based on bottoms.\" (p.72)",
        "E|\"You use no judgement but simply follow rules and reverse your position when the Overnight Chart indicates it.\" (p.72; Rule 4 p.73: when the chart has reversed, reverse position)",
        "X|\"every time the trend changes or a stop loss order is caught, we reverse position. If the trend has changed and it is time to sell out longs, it is also time to go short, and vice versa.\" (Rule 7, p.74)",
    ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { match id { ID => Some(("gmsmc", "Weekly trend line", "Green/Red trend line on weekly highs and lows")), ON_ID => Some(("gmsmc_overnight", "Overnight Chart", "daily bottoms chart, 1/4 point break reverses")), _ => None } }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    if id == ON_ID { return Some(vec![p("pct", "Break distance, percent of the chart bottom (printed 1/4 point on a stock near $50 = 0.5)", 0.5, 0.05, 5., 0.05)]); }
    if id != ID { return None; }
    Some(vec![p("short", "0 = long only (sell exits); 1 = sell short at the change to red", 0., 0., 1., 1.)])
}

fn real_open_from(ticker: &str) -> Option<&'static str> { match ticker { "NIFTY 50" => Some("2011-01-01"), "NIFTYMIDCAP100" => Some("2013-04-01"), _ => None } }

/// Gann's Overnight Chart (Ch.3 p.72): up while bottoms rise, down on a 1/4-point break of the previous bottom, up again on the first higher bottom; the position follows the chart
fn overnight(x: &Ctx, from: usize, to: usize, pct: f64) -> Vec<Trade> {
    let mk = |d: f64, e: usize, epx: f64, t: usize, tpx: f64, why: &str, kind: &'static str, open: bool| Trade { dir: d, legs: vec![Leg { i: e, px: epx, w: 1.0 }], exit_i: t, exit_px: tpx, reason: why.into(), entry_kind: kind, signal_i: t, open, exits: vec![] };
    let (mut up, mut bot) = (true, x.l[from]);
    let mut pos: Option<(f64, usize, f64, &'static str)> = None; // dir, entry bar, entry price, entry kind
    let mut out: Vec<Trade> = Vec::new();
    for t in from + 1..=to {
        if up {
            let trig = bot * (1.0 - pct / 100.0);
            if x.l[t] <= trig { // the chart turns down: reverse at the break level, or the open if it gaps below
                let px = x.o[t].min(trig);
                if let Some((d, e, epx, k)) = pos.take() { out.push(mk(d, e, epx, t, px, "Overnight Chart turned down", k, false)); }
                pos = Some((-1., t, px, "stop")); up = false; bot = x.l[t];
            } else if x.l[t] > bot { bot = x.l[t]; }
        } else if x.l[t] < bot { bot = x.l[t]; }
        else if x.l[t] > bot { // a higher bottom: the chart turns up; the long is taken at the next open
            if t + 1 > to { break; }
            let px = x.o[t + 1];
            if let Some((d, e, epx, k)) = pos.take() { out.push(mk(d, e, epx, t + 1, px, "Overnight Chart turned up", k, false)); }
            pos = Some((1., t + 1, px, "open")); up = true; bot = x.l[t];
        }
    }
    if let Some((d, e, epx, k)) = pos { out.push(mk(d, e, epx, to, x.c[to], "open", k, true)); }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if (id != ID && id != ON_ID) || from >= to || to >= x.r.len() { return None; }
    if id == ON_ID { return Some(overnight(x, from, to, p.get("pct").copied().unwrap_or(0.5).max(0.01))); }
    let rev = p.get("short").copied().unwrap_or(0.) >= 0.5;
    let wk = |i: usize| (crate::books::sctraub::days(&x.r[i].date) + 3).div_euclid(7);
    let cut = x.r.first().and_then(|r| real_open_from(&r.ticker));
    let mut out: Vec<Trade> = Vec::new();
    let mut pos: Option<(f64, usize, f64)> = None; // (dir, entry bar, entry px)
    let mk = |d: f64, e: usize, epx: f64, t: usize, tpx: f64, sig: usize, why: &str, open: bool| { let mut tr = crate::books::lg3k::tr(d, e, epx, t, tpx, why, "open", open); tr.signal_i = sig; tr };
    let mut red: Option<bool> = None; // None until the first red week
    let mut prev: Option<(f64, f64)> = None; // (high, low) of the previous complete week
    let (mut wh, mut wl) = (f64::MIN, f64::MAX);
    for t in from..=to {
        if t == from || wk(t) != wk(t - 1) { wh = f64::MIN; wl = f64::MAX; } // a new week starts
        wh = wh.max(x.h[t]); wl = wl.min(x.l[t]);
        if t == to || wk(t + 1) == wk(t) { continue; } // not the last bar of a complete week (the data's last week has no fill bar)
        // t is the last bar of a complete week; the order is filled at the next bar's open
        if let Some((ph, pl)) = prev {
            let new = if wl < pl { Some(true) } else if wl > pl && wh > ph { Some(false) } else { red };
            let (sig, fill) = (t, t + 1);
            let ok_fill = !cut.is_some_and(|d| x.r[fill].date.as_str() < d);
            if red == Some(true) && new == Some(false) && ok_fill { // red -> green: buy
                if let Some((d, e, epx)) = pos.take() { out.push(mk(d, e, epx, fill, x.o[fill], sig, "change to green", false)); }
                pos = Some((1., fill, x.o[fill]));
            } else if red == Some(false) && new == Some(true) { // green -> red: sell
                if let Some((d, e, epx)) = pos.take() { out.push(mk(d, e, epx, fill, x.o[fill], sig, "change to red, sold at the next open", false)); }
                if rev && ok_fill { pos = Some((-1., fill, x.o[fill])); }
            }
            red = new;
        }
        prev = Some((wh, wl));
    }
    if let Some((d, e, epx)) = pos { out.push(mk(d, e, epx, to, x.c[to], to, "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overnight_chart_reverses_on_the_quarter_point_break() {
        use crate::Row;
        let b = |d: u32, o: f64, h: f64, l: f64, c: f64| Row { ticker: "T".into(), date: format!("2000-01-{:02}", d), open: o, high: h, low: l, close: c, volume: None };
        // bottoms rise 100, 101, 102; day 4 breaks 102 by more than 0.5 percent -> short at the break 101.49; day 5 low 103 is a higher bottom -> long at day 6 open
        let r = vec![b(3, 101., 103., 100., 102.), b(4, 102., 104., 101., 103.), b(5, 103., 105., 102., 104.), b(6, 103., 103.5, 100., 101.), b(7, 101., 106., 103., 105.), b(10, 105.5, 107., 104., 106.)];
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ON_ID, &x, 0, 5, &Params::new()).unwrap();
        assert_eq!(t.len(), 2);
        assert!(t[0].dir < 0. && (t[0].legs[0].px - 101.49).abs() < 1e-9 && t[0].legs[0].i == 3 && t[0].exit_i == 5 && (t[0].exit_px - 105.5).abs() < 1e-9);
        assert!(t[1].dir > 0. && t[1].open);
    }
    #[test]
    fn gmsmc_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty() && t.iter().all(|t| t.exit_i >= t.legs[0].i));
    }
}
