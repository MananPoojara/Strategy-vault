//! Alan Hull, "Active Investing: A Complete Answer" (Wrightbooks 2002; catalogue row D001542; book id `halai`), Chapter 9 "Buy, Hold or Sell..? That Is the Question" (printed pp.107-122, the Range Indicator
//! and its four zones, PDF pp.66-69): the central cord is the 13-week line of linear regression, the upper deviation lies 3 and the lower deviation 2.5 times the 13-week average true range away; "Sell Zone:
//! mandatory sell if the share price closes at the end of a week in this zone; Buy/Hold Zone: buy the share if it has closed at the end of the week in this zone and the closing price is higher than the previous
//! week's closing price. The share must be purchased during the following week at a price between the lower deviation and the central cord; Profit Take Zone: take profits if the share price closes at the end of the week
//! in this zone." Lane K3 (18 Dec 2026, TA category). Reference authors/conv-1123/K3/halai/halai_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "halai";
const ID: &str = "halai_range";
const ROR: &str = "halai_ror";
const ROR_NOTE: &str = "[UNVERIFIED; 4 counted unstated choices, R4 #770] Printed (Ch.7, printed pp.90-92; PDF pp.53-54, formula PDF p.104): rate of return = 200 x (52-week linear regression today - the same 26 weeks ago) / price; enter only at 40% or higher, sell below 25%. Choices: (1) Chapter 7's 40/25 levels, not the 20% filter of the later newsletter indicator or the 30/20 of Appendix C; (2) it buys whenever flat and the rate is 40 or more, also in the first week of a run and again after an exit: no fresh rise is required; (3) the book first picks fundamentally sound blue chips: that selection is not coded; (4) its liquidity filter ($1 million a week, PDF p.55) is not coded. Signal at the week's close, fill at the next week's first open. The book trades Australian shares and prints no results for this rule. Needs 78 weeks of history inside the run before the first signal.";

const NOTE: &str = "[Declared adaptation (R4 #340/#364) + 3 counted unstated readings (#339/#400)] Printed (Ch.9, PDF pp.66-69; the book draws it on weekly SuperCharts of Australian shares): central cord = the 13-week line of linear regression, upper deviation = cord + 3 x the 13-week average true range, lower deviation = cord - 2.5 x the 13-week average true range, which does not retreat (Figure 9.7, PDF p.65; Appendix B, PDF p.104: while the cord is above the previous value the line is the larger of that value and cord - 2.5 x the average true range, otherwise it restarts at the cord) (true range = the largest of high-low, high-previous close, previous close-low); four zones: Sell (below the lower deviation: mandatory sell on a weekly close there), Buy/Hold (between the lower deviation and the cord: buy if the week closed there and above the previous week's close, 'during the following week at a price between the lower deviation and the central cord'), Profit Take/Hold (between the cord and the upper deviation: hold) and Profit Take (above the upper deviation: take profits on a weekly close there). Unstated, three readings: (1) the average true range is the simple mean of the last 13 weekly true ranges (the book says to average the true range over the same 13 weeks as the regression and does not give a smoothing; the book's newsletter version of Appendix A, an adaptive 13-52 week fit with a 2.618 times ATR(52) band, is a different indicator and not coded; this is a counted choice against the printed MetaStock function ATR(13), whose own smoothing the book does not state: a Wilder-smoothed average instead gives AAPL 2010-2020 13 trades +699 %, AAPL full 44 +29,132 %, RELIANCE 2010-2020 16 +48 %, RELIANCE full 38 +456 %, reviewer's figures); (2) the buy is a limit order at the central cord for the following week and fills on a touch of the cord: on the first day whose low reaches the cord, at the open if the open is at or below the cord, otherwise at the cord, and it is not filled if that price is below the lower deviation (the book says only 'at a price between the lower deviation and the central cord'); (3) sells and profit-takes decided at a weekly close are filled at the next week's open (the optional intraweek sells and the 10 percent a month optional profit take are not coded). Not counted as readings (R4 #493, the engine conventions): the regression value is the end of the least-squares line through the 13 weekly closes (the book's 'line of linear regression'), a week is Monday to Sunday, long only, one unit, no costs, no 2 percent risk sizing (a sizing rule the unit method does not give). The lower deviation starts (previous value 0, as MetaStock) at the first week of the selected period, so results depend on the start date. The share selection by fundamentals (Chapters 7-8) is not coded: the card is run on the Nifty 50 stocks as a declared adaptation of the book's Australian shares. The book prints results of only a few chart examples (IDT, Woolworths) and no trade list; printed, not compared: IDT central cord $3.08, lower deviation $2.10, close $2.70 (PDF p.74), no IDT data held.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Hull Range Indicator: buy in the buy zone after an up week, sell below the lower deviation, take profit above the upper deviation", group: "Hull · Active Investing", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"central cord\" = the 13-week line of linear regression; upper deviation = 3 x, lower deviation = 2.5 x the 13-week average true range away from it (PDF pp.67-68; true range p.67)",
            "F|The lower deviation does not retreat: while the cord is above its previous value it is the larger of that value and cord - 2.5 ATR, otherwise it restarts at the cord (PDF pp.65, 104)",
            "E|\"Buy the share if it has closed at the end of the week in this zone [Buy/Hold] and the closing price is higher than the previous week's closing price. The share must be purchased during the following week at a price between the lower deviation and the central cord.\" (PDF p.69)",
            "X|\"Sell Zone (Stop Loss): Mandatory Sell if the share price closes at the end of a week in this zone.\"; \"Profit Take Zone: Take profits if the share price closes at the end of the week in this zone.\" (PDF p.69)"],
        notes: NOTE, claim: None },
    StrategyDef { id: ROR, name: "Hull Rate of Return: buy a share rising at 40% a year or more, sell below 25%", group: "Hull · Active Investing", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Annual rate of return = (11.67 - 9.06) / 12.37\": the 52-week linear regression today minus six months ago, over the current price, annualised (PDF p.53; 200*(LinearReg(C,52)-Ref(LinearReg(C,52),-26))/C, PDF p.104)",
            "E|\"We can only enter at a RoR of 40% or higher.\" (PDF p.54)",
            "X|\"If the rate of return fell below 25% then we would sell\" (PDF p.54)"],
        notes: ROR_NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { match id {
    ID => Some(("halai_range", "Hull Range Indicator", "13-week regression line, bands 3 and 2.5 average true ranges")),
    ROR => Some((ROR, "Hull Rate of Return", "52-week regression over 26 weeks, enter 40%, sell below 25%")),
    _ => None,
} }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    if id == ROR { return Some(vec![p("enter", "Enter at this rate of return, % a year (printed 40)", 40., 0., 200., 5.), p("hold", "Sell below this rate of return, % a year (printed 25)", 25., 0., 200., 5.)]); }
    if id != ID { return None; }
    Some(vec![p("n", "Weeks of the regression and of the average true range (printed 13)", 13., 5., 52., 1.), p("up", "Upper deviation, times the average true range (printed 3)", 3., 1., 6., 0.25), p("dn", "Lower deviation, times the average true range (printed 2.5)", 2.5, 1., 6., 0.25)])
}

struct Wk { first: usize, last: usize, h: f64, l: f64, c: f64 }

/// the end value of the least-squares line through the last n values
fn lr_end(v: &[f64]) -> f64 {
    let n = v.len() as f64;
    let (xm, ym) = ((n - 1.) / 2., v.iter().sum::<f64>() / n);
    let (mut sxy, mut sxx) = (0., 0.);
    for (i, y) in v.iter().enumerate() { let dx = i as f64 - xm; sxy += dx * (y - ym); sxx += dx * dx; }
    ym + sxy / sxx * (n - 1. - xm)
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if (id != ID && id != ROR) || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (n, up, dn) = (g("n", 13.).round().max(5.) as usize, g("up", 3.), g("dn", 2.5));
    let wk = |i: usize| (crate::books::sctraub::days(&x.r[i].date) + 3).div_euclid(7);
    let mut weeks: Vec<Wk> = Vec::new();
    for t in from..=to {
        if t == from || wk(t) != wk(t - 1) { weeks.push(Wk { first: t, last: t, h: x.h[t], l: x.l[t], c: x.c[t] }); }
        else { let w = weeks.last_mut().unwrap(); w.last = t; w.h = w.h.max(x.h[t]); w.l = w.l.min(x.l[t]); w.c = x.c[t]; }
    }
    let mk = |e: usize, epx: f64, kind: &'static str, t: usize, tpx: f64, why: &str, open: bool| Trade { dir: 1., legs: vec![Leg { i: e, px: epx, w: 1.0 }], exit_i: t, exit_px: tpx, reason: why.into(), entry_kind: kind, signal_i: if id == ID { e } else if open { t } else { t - 1 }, open, exits: vec![] };
    let mut out: Vec<Trade> = Vec::new();
    let mut pos: Option<(usize, f64, &'static str)> = None;
    if id == ROR {
        let (enter, hold) = (g("enter", 40.), g("hold", 25.));
        let c: Vec<f64> = weeks.iter().map(|k| k.c).collect();
        for w in 77..weeks.len() {
            if weeks[w].last >= to { break; }
            let ror = 200. * (lr_end(&c[w - 51..=w]) - lr_end(&c[w - 77..=w - 26])) / c[w];
            let nf = weeks[w].last + 1;
            if let Some((e, epx, k)) = pos {
                if ror < hold { out.push(mk(e, epx, k, nf, x.o[nf], "rate of return below the hold level", false)); pos = None; }
            } else if ror >= enter {
                pos = Some((nf, x.o[nf], "open"));
            }
        }
        if let Some((e, epx, k)) = pos { out.push(mk(e, epx, k, to, x.c[to], "open", true)); }
        return Some(out);
    }
    let mut line = 0.0f64; // the lower deviation of the week before (MetaStock PREV starts at 0)
    for w in n..weeks.len() {
        let cur = &weeks[w];
        if cur.last >= to { break; } // the data's last week is not complete: no fill week after it
        let cl: Vec<f64> = weeks[w + 1 - n..=w].iter().map(|k| k.c).collect();
        let atr = (w + 1 - n..=w).map(|i| { let (k, pc) = (&weeks[i], weeks[i - 1].c); (k.h - k.l).max((k.h - pc).abs()).max((pc - k.l).abs()) }).sum::<f64>() / n as f64;
        let cord = lr_end(&cl);
        // Appendix B (PDF p.104): If(cord > PREV, max(cord - 2.5 ATR, PREV), cord): the line does not retreat and restarts at the cord
        line = if cord > line { (cord - dn * atr).max(line) } else { cord };
        let (ud, ld) = (cord + up * atr, line);
        let nf = cur.last + 1; // first bar of the next week
        if let Some((e, epx, k)) = pos {
            if cur.c < ld || cur.c > ud {
                out.push(mk(e, epx, k, nf, x.o[nf], if cur.c < ld { "weekly close below the lower deviation" } else { "weekly close above the upper deviation" }, false));
                pos = None;
            }
        } else if cur.c >= ld && cur.c <= cord && cur.c > weeks[w - 1].c {
            let nw = &weeks[w + 1];
            for b in nw.first..=nw.last.min(to) {
                if x.l[b] <= cord {
                    let (px, k) = if x.o[b] <= cord { (x.o[b], "open") } else { (cord, "limit") };
                    if px >= ld { pos = Some((b, px, k)); }
                    break;
                }
            }
        }
    }
    if let Some((e, epx, k)) = pos { out.push(mk(e, epx, k, to, x.c[to], "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn regression_end_value_of_a_straight_line() {
        let v: Vec<f64> = (1..=13).map(|i| i as f64 * 2. + 5.).collect();
        assert!((lr_end(&v) - 31.).abs() < 1e-9); // 2 x 13 + 5
        assert!((lr_end(&[3., 3., 3., 3., 3.]) - 3.).abs() < 1e-9);
    }
    #[test]
    fn halai_enters_and_holds_a_known_series() {
        // 22 weeks of 5 daily bars (weekly closes below); expected trades from the independent python reference authors/conv-1123/K6/halai/ref.py on the same series
        // with n = 5, upper and lower deviation 1 ATR: the pullback closes below the line that did not retreat (with a retreating line the first share was never sold)
        let closes = [100., 101., 102., 103., 104., 105., 106., 107., 108., 109., 110., 111., 112., 108., 109., 110., 111., 109., 108., 112., 113., 114.];
        let mut rows: Vec<crate::Row> = Vec::new();
        let mut prev = 100.0f64;
        for (w, &c) in closes.iter().enumerate() {
            for k in 0..5usize {
                let d0 = crate::books::sctraub::days("2000-01-03") + (7 * w + k) as i64;
                let o = if k == 0 { prev } else { rows.last().unwrap().close };
                let cl = if k == 4 { c } else { o + (c - o) * (k as f64 + 1.) / 5. };
                let z = d0 + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
                let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153;
                let (dd, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 }); let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
                rows.push(crate::Row { ticker: "T".into(), date: format!("{:04}-{:02}-{:02}", y, m, dd), open: o, high: o.max(cl) + 0.5, low: o.min(cl) - 0.5, close: cl, volume: None });
            }
            prev = c;
        }
        let x = Ctx::new(&rows, &rows, &[]);
        let mut p = Params::new(); p.insert("n".into(), 5.); p.insert("up".into(), 1.); p.insert("dn".into(), 1.);
        let t = run(ID, &x, 0, rows.len() - 1, &p).unwrap();
        let got: Vec<(&str, f64, &str, bool)> = t.iter().map(|t| (rows[t.legs[0].i].date.as_str(), t.legs[0].px, rows[t.exit_i].date.as_str(), t.open)).collect();
        assert_eq!(got, [("2000-02-14", 105.0, "2000-04-10", false), ("2000-04-17", 109.0, "2000-05-15", false)]);
    }
    #[test]
    fn rate_of_return_buys_a_steady_rise_and_sells_when_it_stops() {
        // one bar a week: 100 weeks rising 1 a week (about 40%+ a year on a price near 100), then flat
        let r: Vec<crate::Row> = (0..160).map(|i| {
            let d = crate::books::sctraub::tests::bars(1200)[7 * i].clone();
            let c = 40. + (i as f64).min(100.);
            crate::Row { open: c, high: c, low: c, close: c, ..d }
        }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ROR, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty() && !t.last().unwrap().open, "bought while rising, sold after the flat stretch");
    }
    #[test]
    fn halai_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty() && t.iter().all(|t| t.exit_i >= t.legs[0].i));
        assert!(run("x", &x, 0, 5, &Params::new()).is_none());
    }
}
