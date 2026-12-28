//! Van K. Tharp, D. R. Barton Jr. and Steve Sjuggerud, "Safe Strategies for Financial Freedom" (McGraw-Hill, 2004). Book id `ssff`. Lane K1 (catalogue-1214, D012227).
//! Ch.8 Method 2 "Efficient Stocks" (p.130-135, note 4 p.144) with the 25 percent trailing stop of Ch.13 (p.233-234).
//! Ch.7 bear market mutual fund strategy (PDF p.89-93, p.113-116; R4 #1056, lane K2).
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "ssff";
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.id == IDS[0], // ssff_bear_fund joins after its reference run
    label: "The book screens all US stocks; the card runs on one stock or ETF at a time (the user picks the basket), so every instrument is a declared application of the same rule.",
    basis: "Tharp, Barton and Sjuggerud, Safe Strategies for Financial Freedom (2004), Ch.8 p.130-135, note 4 p.144, Ch.13 p.233-234; independent check authors/catalog-1214/k1/ssff_ref.py.",
};

pub const NOTE: &str = "[4 card-specific unstated choices (R4 #339/#400)] (1) Universe and sizing: the book screens every US stock and risks 1 percent per trade, the card tests one instrument at a time (a basket is the user's choice; US stocks, NSE stocks and ETFs are declared applications, R4 #340), takes every qualifying screen, no ranking and one unit per instrument. (2) Trail anchor: the initial stop is 25 percent under the entry open, then 25 percent under the highest close since entry, never lowered (the book only says 'use the closing price each day to adjust the stop', p.233-234). (3) Trigger: an intraday touch of the stop exits at the stop price, a bar that opens below it exits at the open (the book says only 'buy the stock with a 25% trailing stop', p.135). (4) Market filter dropped: the green / yellow light market filter (needs S&P P/E and Fed data, not held) is not applied. Stated by the book and coded: efficiency = (close - close 60 days ago) / ATR(60), ATR = simple mean of the last 60 true ranges (note 4, p.144); efficiency 15 or more and 60-day average volume above 200,000 shares (Figure 8.5, p.134); weekly screen with entry at Monday's open, i.e. the next open after the last trading day of the week (p.135 Key Ideas 'screen ... for efficiency on a weekly basis' and 'do your research over the weekend'); the monthly screen of p.134 ('personal screen at the beginning of every month') is the screen parameter, last trading day of the month, next open. Declared omission, not counted (R4 #340): the three visual filters of Figure 8.5 (smooth, not parabolic) are not applied, so the card is a subset of the book's method. Printed: only the AZO and DLX 2001 examples (Figures 8.1-8.4), 'great profits', no table.";

const IDS: [&str; 1] = ["ssff_efficient"];
pub const BEAR: &str = "ssff_bear_fund";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: IDS[0], name: "Efficient stocks: efficiency 15+ and 25 percent trailing stop", group: "Ch 8 · Method 2: Efficient Stocks", session: 0, dir: "Long", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
        "E|\"Stock must have an efficiency number of 15 or greater.\" Efficiency = (close - close 60 trading days ago) / ATR(60) (note 4, p.144); average volume of 60 days above 200,000 shares (Figure 8.5, p.134); entered at the open on Monday after the weekend screen (p.134)",
        "X|25 percent trailing stop, adjusted on each closing price and never lowered (\"use the closing price each day to adjust the stop\", p.233-234; \"buy the stock with a 25% trailing stop\", p.135)",
    ], notes: NOTE, claim: None },
    StrategyDef { id: BEAR, name: "Bear market strategy: short the S&P 500 under a red light", group: "Ch 7 · Bear Market Mutual Fund Strategy", session: 0, dir: "Short", status: Status::Live, needs_volume: false, needs_vix: true, needs_series: &["SHIL_EPS4Q", "FEDTARGET"], book: BOOK, rules: &[
        "F|Red light = two of three against: S&P 500 P/E above 17; within six months of a Fed funds hike with no cut since; S&P 500 below its 45-week average (PDF p.89-93).",
        "E|Weekly: red light, S&P below its close of five weeks ago and down on the week. Down 5% or more: 50% of equity; 2.5% to 5%: 25%; under 2.5%: 25% if the week-to-date fall reaches 2.5% on Monday to Wednesday. At most 50% (p.113-114).",
        "X|For every 3% weekly rise sell 10% of equity; sell all on a Friday close above that of five weeks ago, or when the volatility index is above 50 (p.114-115).",
    ], notes: BEAR_NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { if id == BEAR { return Some(("ssff_bear", "Tharp: bear market strategy", "Safe Strategies for Financial Freedom")); } IDS.contains(&id).then_some(("ssff_efficient", "Tharp: efficient stocks with a trailing stop", "Safe Strategies for Financial Freedom")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id == BEAR { return Some(vec![]); }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    IDS.contains(&id).then(|| vec![p("eff", "Efficiency at least", 15., 5., 30., 1.), p("n", "Efficiency / ATR / volume window (days)", 60., 20., 120., 5.), p("vol", "Average volume above (shares)", 200000., 0., 1e6, 50000.), p("stop", "Trailing stop (%)", 25., 5., 40., 1.), p("screen", "Screen: 1 weekly, 2 monthly", 1., 1., 2., 1.)])
}

fn days(d: &str) -> i64 { // days since 1970-01-01 from YYYY-MM-DD
    let (y, m, dd): (i64, i64, i64) = (d[0..4].parse().unwrap_or(1970), d[5..7].parse().unwrap_or(1), d[8..10].parse().unwrap_or(1));
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + dd - 1;
    era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if from >= to || to >= x.r.len() { return None; }
    if id == BEAR { return Some(bear_run(x, from, to)); }
    if !IDS.contains(&id) { return None; }
    let s = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| s.iter().find(|d| d.key == k).unwrap().def);
    let (eff, n, vmin, st, monthly) = (g("eff"), g("n").round().max(2.) as usize, g("vol"), g("stop") / 100., g("screen") >= 1.5);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let day: Vec<i64> = x.r.iter().map(|r| days(&r.date)).collect();
    let mut out = Vec::new();
    let mut free = 0usize; // first screen bar a new entry may follow
    let mut t = from.max(n);
    while t < to {
        let screen_day = if monthly { x.r[t].date[0..7] != x.r[t + 1].date[0..7] } else { (day[t] + 3).div_euclid(7) != (day[t + 1] + 3).div_euclid(7) };
        if !screen_day || t < free { t += 1; continue; }
        let w = t + 1 - n..=t;
        let atr = w.clone().map(|k| (h[k] - l[k]).max((h[k] - c[k - 1]).abs()).max((l[k] - c[k - 1]).abs())).sum::<f64>() / n as f64;
        let avgv = w.map(|k| x.r[k].volume.unwrap_or(0.)).sum::<f64>() / n as f64;
        if !(atr > 0.) || (c[t] - c[t - n]) / atr < eff || avgv <= vmin { t += 1; continue; }
        let e = t + 1;
        let (px, mut hc) = (o[e], o[e]);
        let mut done = None;
        for k in e..=to {
            let stop = hc * (1. - st);
            if o[k] <= stop { done = Some((k, o[k], "stop (gap through)")); break; }
            if l[k] <= stop { done = Some((k, stop, "25 percent trailing stop")); break; }
            hc = hc.max(c[k]);
        }
        let (xi, xp, why, open) = match done { Some((k, q, r)) => (k, q, r, false), None => (to, c[to], "open", true) };
        out.push(Trade { dir: 1., legs: vec![Leg { i: e, px, w: 1. }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: "open", signal_i: t, open, exits: vec![] });
        if open { break; }
        free = xi;
        t = xi.max(t + 1);
    }
    Some(out)
}

pub const BEAR_NOTE: &str = "S&P 500 only. UNVERIFIED: not yet compared with the engine; the book prints no table for the rule. [4 unstated or replaced] (1) P/E = S&P 500 close over the last four reported quarters' earnings (Shiller series, by release date); (2) the Fed funds rate is read as the Fed funds target (from September 1982); (3) the VIX stands for the VXO; (4) a short S&P 500 position stands for the bear mutual fund. Orders fill at the close of the next trading day, as a fund order would. Returns are on the 50% allocation. A buy after a part sale is booked as closing and reopening the position.";

/// Per bar: week-to-date change, the weekly figures on a week's last bar, the red light and the volatility close.
struct Bar { px: f64, wtd: f64, week: Option<(f64, f64)>, red: bool, vix: f64, mon_wed: bool } // week = (close 5 weeks ago, weekly change)

fn bear_bars(x: &Ctx) -> Option<Vec<Bar>> {
    let eps = x.series("SHIL_EPS4Q")?;
    // the day the target last moved, and whether it rose; read over its own history so a hike before bar 0 counts
    let (past, v) = crate::books::history(x, &["FEDTARGET"])?;
    let dates = crate::books::history_dates(x, "FEDTARGET");
    let (mut prev, mut last) = (f64::NAN, None::<(i64, bool)>);
    let hike: Vec<bool> = v[0].iter().zip(&dates).map(|(&t, d)| {
        if t.is_finite() {
            if prev.is_finite() && t != prev { last = Some((days(d), t > prev)); }
            prev = t;
        }
        last.is_some_and(|(at, up)| up && days(d) - at <= 182)
    }).collect();
    let day: Vec<i64> = x.r.iter().map(|r| days(&r.date)).collect();
    let week = |i: usize| (day[i] + 3).div_euclid(7);
    let mut weeks: Vec<f64> = vec![];
    let mut red = false;
    Some((0..x.r.len()).map(|i| {
        let px = x.c[i];
        let wtd = weeks.last().map_or(f64::NAN, |p| px / p - 1.0);
        let mut row = None;
        if x.r.get(i + 1).is_some() && week(i + 1) != week(i) {
            weeks.push(px);
            let n = weeks.len();
            if n >= 45 {
                let avg = weeks[n - 45..].iter().sum::<f64>() / 45.0;
                red = v[0][past + i].is_finite() && u8::from(px / eps[i] > 17.0) + u8::from(hike[past + i]) + u8::from(px < avg) >= 2;
                row = Some((weeks[n - 6], wtd));
            }
        }
        Bar { px, wtd, week: row, red, vix: x.vix.close[i], mon_wed: (day[i] + 3).rem_euclid(7) <= 2 }
    }).collect())
}

/// Exposure is counted in percent of equity, 0..50; the full allocation (w = 1) is 50.
fn bear_trades(b: &[Bar], from: usize, to: usize) -> Vec<Trade> {
    let new = |i: usize, w: f64| Trade { dir: -1.0, legs: vec![Leg { i, px: b[i].px, w }], exit_i: i, exit_px: b[i].px, reason: String::new(), entry_kind: "close", signal_i: i, open: false, exits: vec![] };
    fn close(mut t: Trade, i: usize, px: f64, held: f64, signal: usize, why: &str) -> Trade {
        let deployed = 50.0 * t.deployed();
        t.exit_i = i;
        t.exit_px = px;
        if !t.exits.is_empty() {
            t.exits.push((i, px, held / deployed));
            t.exit_px = t.exits.iter().map(|e| e.1 * e.2).sum();
        }
        t.signal_i = signal;
        t.reason = why.into();
        t
    }
    let (mut out, mut cur, mut held, mut armed) = (vec![], None::<Trade>, 0.0_f64, false);
    let mut order: Option<(f64, usize, &str)> = None; // (percent to add, negative = sell; signal bar; reason)
    for i in from..=to {
        let bar = &b[i];
        if let Some((amount, signal, why)) = order.take() {
            if amount > 0.0 {
                let add = amount.min(50.0 - held);
                if add > 0.0 {
                    match cur.as_mut() {
                        Some(t) if t.exits.is_empty() => t.legs.push(Leg { i, px: bar.px, w: add / 50.0 }),
                        _ => {
                            if let Some(t) = cur.take() { out.push(close(t, i, bar.px, held, signal, "rebooked to add")); }
                            cur = Some(new(i, (held + add) / 50.0));
                        }
                    }
                    held += add;
                }
            } else if let Some(mut t) = cur.take() {
                let sell = (-amount).min(held);
                if sell >= held {
                    out.push(close(t, i, bar.px, held, signal, why));
                } else {
                    let f = sell / (50.0 * t.deployed());
                    t.exits.push((i, bar.px, f));
                    cur = Some(t);
                }
                held -= sell;
            }
        }
        if i == to { break; }
        let calm = !(bar.vix > 50.0);
        if !calm && held > 0.0 { order = Some((-50.0, i, "volatility index above 50")); }
        if let Some((five, chg)) = bar.week {
            armed = false;
            if held > 0.0 && order.is_none() {
                if bar.px > five { order = Some((-50.0, i, "close above that of five weeks ago")); }
                else if chg >= 0.03 { order = Some((-10.0 * (chg / 0.03).floor(), i, "3% weekly rise")); }
            }
            if order.is_none() && calm && bar.red && bar.px < five && chg < 0.0 {
                if chg <= -0.05 { order = Some((50.0, i, "")); }
                else if chg <= -0.025 { order = Some((25.0, i, "")); }
                else { armed = true; }
            }
        } else if armed && order.is_none() && calm && bar.mon_wed && bar.wtd <= -0.025 {
            order = Some((25.0, i, ""));
            armed = false;
        }
    }
    if let Some(t) = cur {
        let mut t = close(t, to, b[to].px, held, to, "open");
        t.open = true;
        out.push(t);
    }
    out
}

fn bear_run(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    bear_bars(x).map_or(vec![], |b| bear_trades(&b, from, to))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bear_scales_in_out_and_rebooks_a_buy_after_a_part_sale() {
        let b = |px, week| Bar { px, wtd: 0.0, week, red: true, vix: 20.0, mon_wed: false };
        // -3% week: 25%; -6% week: up to 50%; +3.3% week: sell 10%; -5% week: back to 50%; close above 5 weeks ago: out
        let bars = [b(100.0, Some((110.0, -0.03))), b(97.0, None), b(91.0, Some((110.0, -0.06))), b(90.0, None), b(93.0, Some((110.0, 0.033))),
            b(92.0, None), b(87.0, Some((110.0, -0.05))), b(86.0, None), b(120.0, Some((110.0, 0.2))), b(121.0, None)];
        let t = bear_trades(&bars, 0, 9);
        assert_eq!(t.len(), 2);
        assert_eq!((t[0].legs.len(), t[0].exits.len(), t[0].exit_i), (2, 2, 7));
        assert!((t[0].exits[0].2 - 0.2).abs() < 1e-12 && (t[0].exits[1].2 - 0.8).abs() < 1e-12);
        assert!((t[1].legs[0].w - 1.0).abs() < 1e-12 && t[1].exit_i == 9 && !t[1].open);
    }
    #[test]
    fn card_and_params() {
        assert_eq!(catalogue().len(), 2);
        assert!(params("ssff_efficient").is_some() && family_of("ssff_efficient").is_some());
        assert_eq!(days("1970-01-05") % 7, 4); // a Monday
        assert_eq!((days("2020-02-28") + 3).div_euclid(7) + 1, (days("2020-03-02") + 3).div_euclid(7)); // Friday and next Monday: consecutive weeks
        assert_eq!((days("1961-12-11") + 3).div_euclid(7), (days("1961-12-12") + 3).div_euclid(7)); // before 1970 days are negative: floor, not truncate
    }
}
