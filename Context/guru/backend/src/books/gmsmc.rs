//! W. D. Gann, "The W.D. Gann Master Stock Market Course" (compiled 2004; book id `gmsmc`; catalogue row D033645; text layer read), Chapter 8 "Form reading and rules for
//! determining trend" (printed p.240-261; the Trend Line Indications on p.243, "same rules on a daily chart" p.255): the Green Trend Line is moved up to the top of
//! the first week that makes a higher bottom AND a higher top than the previous week and stays green while that continues; the first week with a lower bottom than the
//! previous week turns the line red; "BUY WHEN THE RED TREND LINE CHANGES TO GREEN, SELL WHEN THE GREEN TREND LINE CHANGES TO RED". Lane K6 (16 Dec 2026).
//! Reference authors/conv-1214/K6/gmsmc_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "gmsmc";
const ID: &str = "gmsmc_trendline";

const NOTE: &str = "[Declared adaptation (R4 #340/#364) + 3 counted unstated choices (#339/#400)] The book studies the Dow-Jones 20 Railroad averages 1896-1914 weekly; the rule is run on the index series we hold, one fixed unit, no costs. A week is Monday to Sunday, its bar is the high and low of its trading days. (1) The line changes at the week's last close and the order is filled at the next open (the causal default, R4 #373/#469; NIFTY 50 entries start at the real-open date 2011-01-01); (2) a week with a higher bottom but not a higher top, or a higher top but not a higher bottom, leaves the colour unchanged (the book names only the two changes), and a position needs a red line first (no trade before the first red week, so no guess at the starting colour); (3) the sell is an exit to flat (long only), the book says SELL and prints no short rule; the labelled option short = 1 reverses and sells short at the change to red. The 1 to 3 point stop of the book's buying-point rules (p.244) is not used: it belongs to the old-top/old-bottom rules, not to the trend line rule.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Gann: buy when the weekly trend line changes red to green, sell when green to red", group: "W.D. Gann Master Stock Market Course", dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
        "E|\"BUY WHEN THE RED TREND LINE CHANGES TO GREEN\" (p.243): the first week that makes a higher bottom and a higher top than the previous week turns the line green",
        "X|\"SELL WHEN THE GREEN TREND LINE CHANGES TO RED\" (p.243): the first week with a lower bottom than the previous week turns the line red",
    ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("gmsmc", "Weekly trend line", "Green/Red trend line on weekly highs and lows")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("short", "0 = long only (sell exits); 1 = sell short at the change to red", 0., 0., 1., 1.)])
}

fn real_open_from(ticker: &str) -> Option<&'static str> { match ticker { "NIFTY 50" => Some("2011-01-01"), "NIFTYMIDCAP100" => Some("2013-04-01"), _ => None } }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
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
    fn gmsmc_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty() && t.iter().all(|t| t.exit_i >= t.legs[0].i));
    }
}
