//! Stephane Reverre, "The Complete Arbitrage Deskbook" (2001; book id `revdk`; catalogue row D012512; scanned, read as page images), Chapter 10 opening and closing gaps
//! (printed p.486-490, Tables 10-7 and 10-8): before each open place a buy limit order 2.5 percent below and a sell limit order 2.5 percent above the previous close,
//! at most one executes, close the position the same day at the close. Lane K6 (16 Dec 2026). Reference authors/conv-1214/K6/revdk_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "revdk";
const ID: &str = "revdk_gap_fade";

const NOTE: &str = "[Declared adaptation (R4 #340/#364) + 2 counted unstated choices (#339/#400)] The book runs the rule on the 30 Dow Jones stocks (Dec 1997 to Dec 1999, one share each); here the US Dow 30 basket is the stock route (the dated 1997-99 membership is not held, today's constituents are used) and the NSE index series are a declared adaptation (one fixed unit, no costs, NIFTY 50 from the real-open date 2011-01-01, before it the daily open is the previous close), so the printed counts are not comparable. The limits are orders placed before the open and fill at the open (the book: 74.94 against a 74.80 limit): an open at or below the buy limit buys at the open, an open at or above the sell limit sells at the open, otherwise no trade. Counted choices: (1) the position is closed at the same day close (the book: no overnight risk); (2) the 2.5 percent distance is the printed middle value (1 and 2 percent are shown too), parameter pct. Labelled option intraday = 1: a limit touched later in the day also fills at its level (the nearer limit when both are touched); this is not the book rule."; // see gate row

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Reverre: fade a 2.5% gap from the previous close, close the same day", group: "The Complete Arbitrage Deskbook", dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
        "E|\"place a buy limit order 2.5 percent below and a sell limit order 2.5 percent above the previous close\" (p.486-490, Tables 10-7 and 10-8): filled at the open when the open is beyond the limit; at most one executes",
        "X|the position is closed the same day at the close (no overnight risk)",
    ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("revdk", "Gap fade", "Limit orders 2.5% from the previous close, out at the close")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("pct", "Distance of the limits from the previous close, % (printed 2.5; also 1 and 2)", 2.5, 0.5, 10., 0.1), p("intraday", "0 = the limits fill at the open only (the book); 1 = a limit touched later in the day also fills at its level (labelled option)", 0., 0., 1., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let k = p.get("pct").copied().unwrap_or(2.5) / 100.;
    let intraday = p.get("intraday").copied().unwrap_or(0.) >= 0.5; // labelled option: a limit touched later in the day also fills, at its level
    let cut = x.r.first().and_then(|r| match r.ticker.as_str() { "NIFTY 50" => Some("2011-01-01"), "NIFTYMIDCAP100" => Some("2013-04-01"), _ => None });
    let mut out = Vec::new();
    for t in from.max(1)..=to {
        if cut.is_some_and(|d| x.r[t].date.as_str() < d) { continue; } // before the real-open date the daily open is the previous close (R4 #373)
        let pc = x.c[t - 1];
        let (buy, sell) = (pc * (1. - k), pc * (1. + k));
        let (lo_hit, hi_hit) = if intraday { (x.l[t] <= buy, x.h[t] >= sell) } else { (x.o[t] <= buy, x.o[t] >= sell) }; // default: the book's limits fill at the open only
        let dir = match (lo_hit, hi_hit) {
            (false, false) => continue,
            (true, false) => 1.,
            (false, true) => -1.,
            (true, true) => if x.o[t] <= buy { 1. } else if x.o[t] >= sell { -1. } else if (x.o[t] - buy).abs() <= (sell - x.o[t]).abs() { 1. } else { -1. },
        };
        let fill = if dir > 0. { x.o[t].min(buy) } else { x.o[t].max(sell) };
        let mut tr = crate::books::lg3k::tr(dir, t, fill, t, x.c[t], "closed at the same day's close", "limit", false);
        tr.signal_i = t;
        out.push(tr);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_fills_at_the_open_and_intraday_touch_at_the_level() {
        let mut r = super::super::sctraub::tests::bars(5);
        for b in r.iter_mut() { b.open = 100.; b.high = 100.; b.low = 100.; b.close = 100.; }
        r[1].open = 96.0; r[1].low = 95.0; r[1].high = 97.0; r[1].close = 96.5; // opens 4% below: buys at the open
        r[2].open = 96.5; r[2].low = 93.0; r[2].high = 97.0; r[2].close = 96.5; for b in r.iter_mut().skip(3) { b.open = 96.5; b.high = 96.5; b.low = 96.5; b.close = 96.5; } // opens flat on the previous close 96.5, touches the buy limit 96.5 * 0.975 later
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, 4, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].px, t[0].exit_px, t[0].dir), (96.0, 96.5, 1.));
        let mut p = Params::new(); p.insert("intraday".into(), 1.);
        let t = run(ID, &x, 0, 4, &p).unwrap();
        assert_eq!(t.len(), 2);
        assert!((t[1].legs[0].px - 96.5 * 0.975).abs() < 1e-9 && t[1].exit_px == 96.5);
    }
    #[test]
    fn revdk_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().all(|t| t.exit_i == t.legs[0].i));
        let t = run(ID, &x, 0, r.len() - 1, &{ let mut p = Params::new(); p.insert("pct".into(), 0.5); p }).unwrap();
        assert!(!t.is_empty());
    }
}
