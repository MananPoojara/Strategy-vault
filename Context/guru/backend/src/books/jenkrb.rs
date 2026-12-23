//! Michael S. Jenkins, "The Geometry of Stock Market Profits" (Traders Press), Chapter 14 "Trading Tip No. 2 - Buy and Sell Reversal Bar Signals", printed pp.123-124 (catalogue row D042491;
//! audit read report D042491.md). Book id `jenkrb`. Lane K2 (22 Dec 2026). Independent reference authors/conv-1123/K2/jenkrb_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "jenkrb";
const ID: &str = "jenkrb_reversal_bar";

const NOTE: &str = "[Declared adaptation (R4 #340/#364) + 4 counted unstated choices (R4 #339)] Printed (pp.123-124): in an up-trend (each bar's high above the day before's high and its low above the day before's low) note the low of the highest bar; the next day shows a bar without a higher high; \"the sell signal occurs when that bar or the subsequent bar goes lower than the low of the highest bar recorded in the move so far\": sell out the longs, go short, stop at the highest reading of the high bar (or, usually safe enough, 50 percent of the range of the highest bar, or the low of the high bar); buy signals are the opposite: after a down-trend, \"when you go higher than the high on the lowest bar day the buy signal is generated\", go long with the extreme low as the stop. The book prints no results and no trade list (UNVERIFIED). Stop and reverse, as the book says to sell the longs and go short. (1) Run length: the trend must be at least 3 bars of higher highs and higher lows (the book says \"a series\"; its example has 6 days; parameter run). (2) Fill: the signal is a price through the low of the highest bar (the high of the lowest bar for buys); filled at that price, or at the open when the bar opens beyond it. (3) Stop: the high of the highest bar (the low of the lowest bar), the first of the three the book names (the 50-percent-of-range reading is not offered: the entry bar reaches that stop in 49 to 54 percent of the trades on SPX, NIFTY 50 and NIFTYBANK, so the order inside the bar decides the trade); tested from the bar after the entry bar, filled at the stop or at the open when the bar gaps through it (R4 #350), then flat until the next signal (a signal on the bar that stops the position out is used up without a trade). (4) A bar that makes a higher high than the highest bar (lower low than the lowest bar) cancels the setup (a bar that does both counts as cancelling, high first). Window: the break must come on the first or the second bar after the highest bar (text line 6048: \"The sell signal occurs when that bar or the subsequent bar goes lower than the low or the highest bar recorded in the move so far\", with the example breaking on day 8 after the day-6 high bar); a later break gives no signal. The OCR line \"It must also have a lower low\" is not applied: the book's own example (day 7 does not break the low of day 6) contradicts it. Highest bar = the last bar of a qualifying run. The highest-bar anchor and its low are known only after its close; no look-ahead. Entry bars that already reach their stop are counted in the gate row. Daily bars on index series only. No costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Jenkins reversal bar signal: break of the low of the highest bar of an up-run (high of the lowest bar of a down-run), stop and reverse", group: "Jenkins · Geometry of Stock Market Profits, Trading Tip 2",
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0,
        rules: &[
            "F|trend = each bar's high above the preceding day's high and its low above the preceding day's low; the highest bar of the move is the anchor (p.123)",
            "E|sell short when price goes lower than the low of the highest bar recorded in the move so far, the next bar having no higher high (p.124)",
            "E|buy when price goes higher than the high of the lowest bar of a down-trend, the next bar having no lower low (p.124)",
            "X|stop at the highest reading of the high bar (the extreme low for buys), or the opposite signal (stop and reverse) (p.124)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("jenkrb", "Jenkins reversal bar", "break of the extreme bar of a trend run, stop and reverse")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![
        ParamDef { key: "run", label: "Bars of higher highs and higher lows (lower for down-trends) before the extreme bar (book: 'a series'; example 6)", def: 3., min: 2., max: 10., step: 1. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let n = p.get("run").copied().unwrap_or(3.).round().max(2.) as usize;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out: Vec<Trade> = Vec::new();
    // open position: dir, entry bar, entry price, stop
    let mut pos: Option<(f64, usize, f64, f64)> = None;
    let (mut up, mut dn) = (0usize, 0usize); // run lengths ending at the previous bar
    let (mut sell_a, mut buy_a): (Option<usize>, Option<usize>) = (None, None); // armed anchors
    let close = |out: &mut Vec<Trade>, (d, e, px, _): (f64, usize, f64, f64), t: usize, fill: f64, why: &str| {
        out.push(Trade { dir: d, legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: t, exit_px: fill, reason: why.into(), entry_kind: "stop", signal_i: t, open: false, exits: vec![] });
    };
    for t in 1..=to {
        let mut stopped = false;
        if let Some((d, e, _, s)) = pos { if e < t {
            let hit = if d > 0. { l[t] <= s } else { h[t] >= s };
            if hit { let fill = if d > 0. { o[t].min(s) } else { o[t].max(s) }; close(&mut out, pos.take().unwrap(), t, fill, "stop"); stopped = true; }
        } }
        // p.124: the signal comes on the bar after the highest bar or the one after that, no later
        if sell_a.map_or(false, |a| t > a + 2) { sell_a = None; }
        if buy_a.map_or(false, |a| t > a + 2) { buy_a = None; }
        {
            if let Some(a) = sell_a {
                if h[t] > h[a] { sell_a = None; }
                else if l[t] < l[a] {
                    let fill = o[t].min(l[a]);
                    let s = h[a];
                    if !stopped && pos.map_or(true, |q| q.0 > 0.) {
                        if let Some(q) = pos.take() { close(&mut out, q, t, fill, "reverse: sell signal"); }
                        if t >= from && fill.is_finite() { pos = Some((-1., t, fill, s)); }
                    }
                    sell_a = None;
                }
            }
            if let Some(a) = buy_a {
                if l[t] < l[a] { buy_a = None; }
                else if h[t] > h[a] {
                    let fill = o[t].max(h[a]);
                    let s = l[a];
                    if !stopped && pos.map_or(true, |q| q.0 < 0.) {
                        if let Some(q) = pos.take() { close(&mut out, q, t, fill, "reverse: buy signal"); }
                        if t >= from && fill.is_finite() { pos = Some((1., t, fill, s)); }
                    }
                    buy_a = None;
                }
            }
        }
        up = if h[t] > h[t - 1] && l[t] > l[t - 1] { up + 1 } else { 0 };
        dn = if h[t] < h[t - 1] && l[t] < l[t - 1] { dn + 1 } else { 0 };
        if up >= n { sell_a = Some(t); }
        if dn >= n { buy_a = Some(t); }
    }
    if let Some((d, e, px, _)) = pos { out.push(Trade { dir: d, legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "stop", signal_i: e, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rows(b: &[(f64, f64, f64, f64)]) -> Vec<crate::Row> { b.iter().enumerate().map(|(i, &(o, h, l, c))| crate::Row { ticker: "T".into(), date: format!("2020-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: Some(1e6) }).collect() }
    #[test]
    fn sells_below_the_low_of_the_highest_bar_and_stops_at_its_high() {
        // up-run bars 1-3 (highs 11,12,13, lows 9,10,11); bar 4 no new high, low 11.5; bar 5 breaks the low 11 of the highest bar: short at 11, stop 13
        let r = rows(&[(9., 10., 8., 9.), (10., 11., 9., 10.5), (11., 12., 10., 11.5), (12., 13., 11., 12.5), (12.5, 12.8, 11.5, 12.), (12., 12.2, 10.5, 10.8), (10.8, 11., 10., 10.5), (10.5, 13.2, 10.4, 13.)]);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px), (-1., 5, 11.));
        assert_eq!((t[0].exit_i, t[0].exit_px, t[0].reason.as_str()), (7, 13., "stop"));
    }
    #[test]
    fn a_break_on_the_third_bar_after_the_highest_bar_gives_no_trade() {
        // same up-run, but bars 4 and 5 stay above the low 11 of the highest bar (3); the break on bar 6 is the third bar after it: no trade
        let r = rows(&[(9., 10., 8., 9.), (10., 11., 9., 10.5), (11., 12., 10., 11.5), (12., 13., 11., 12.5), (12.5, 12.8, 11.5, 12.), (12., 12.5, 11.2, 12.), (12., 12.2, 10.5, 10.8), (10.8, 11., 10., 10.5)]);
        let x = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap().iter().all(|t| t.dir > 0. || t.legs[0].i != 6));
        // the break on the second bar after it (bar 5) does trade
        let r2 = rows(&[(9., 10., 8., 9.), (10., 11., 9., 10.5), (11., 12., 10., 11.5), (12., 13., 11., 12.5), (12.5, 12.8, 11.5, 12.), (12., 12.2, 10.5, 10.8), (10.8, 11., 10., 10.5)]);
        let x2 = Ctx::new(&r2, &r2, &[]);
        assert!(run(ID, &x2, 0, r2.len() - 1, &Params::new()).unwrap().iter().any(|t| t.dir < 0. && t.legs[0].i == 5));
    }
    /// `JENKRB_DUMP=out.tsv JENKRB_TICKER=SPX cargo test --release jenkrb_dump -- --ignored`: daily bars from the vault data dir (us_data.csv, then idx_data.csv); param JENKRB_RUN.
    #[test]
    #[ignore]
    fn jenkrb_dump() {
        let (Ok(out), Ok(tk)) = (std::env::var("JENKRB_DUMP"), std::env::var("JENKRB_TICKER")) else { return };
        let dir = "/home/server/.cache/strategy-vault-webapp/data";
        let num = |s: &str| s.replace(',', "").parse::<f64>().unwrap_or(f64::NAN);
        let mut rows: Vec<crate::Row> = Vec::new();
        for f in ["us_data.csv", "idx_data.csv"] { for l in std::fs::read_to_string(format!("{dir}/{f}")).unwrap().lines().skip(1) {
            let l: String = { let mut q = false; l.chars().filter_map(|ch| match ch { '"' => { q = !q; None } ',' if q => None, _ => Some(ch) }).collect() };
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != tk { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            rows.push(crate::Row { ticker: tk.clone(), date: format!("{}-{}-{}", d[2], d[1], d[0]), open: num(c[2]), high: num(c[3]), low: num(c[4]), close: num(c[5]), volume: None });
        } }
        rows.sort_by(|a, b| a.date.cmp(&b.date));
        let x = Ctx::new(&rows, &rows, &[]);
        let mut p = Params::new();
        for (k, e) in [("run", "JENKRB_RUN")] { if let Ok(v) = std::env::var(e) { p.insert(k.into(), v.parse().unwrap()); } }
        let t = run(ID, &x, 0, rows.len() - 1, &p).unwrap();
        let mut o = String::new();
        for z in &t { o += &format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\n", rows[z.legs[0].i].date, z.dir as i32, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason, z.open); }
        std::fs::write(out, o).unwrap();
    }
}
