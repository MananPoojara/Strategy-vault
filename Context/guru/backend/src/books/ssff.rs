//! Van K. Tharp, D. R. Barton Jr. and Steve Sjuggerud, "Safe Strategies for Financial Freedom" (McGraw-Hill, 2004). Book id `ssff`. Lane K1 (catalogue-1214, D012227).
//! Ch.8 Method 2 "Efficient Stocks" (p.130-135, note 4 p.144) with the 25 percent trailing stop of Ch.13 (p.233-234).
//! Ch.7 bear market mutual fund strategy (PDF p.89-93, p.113-116; R4 #1056, lane K2).
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "ssff";
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.id == IDS[0] || def.id == ALLOC, // the others have no clean reference comparison yet (gate rows)
    label: "The book screens all US stocks; the card runs on one stock or ETF at a time (the user picks the basket), so every instrument is a declared application of the same rule.",
    basis: "Tharp, Barton and Sjuggerud, Safe Strategies for Financial Freedom (2004), Ch.8 p.130-135, note 4 p.144, Ch.13 p.233-234; independent check authors/catalog-1214/k1/ssff_ref.py.",
};

pub const NOTE: &str = "[4 card-specific unstated choices (R4 #339/#400)] (1) Universe and sizing: the book screens every US stock and risks 1 percent per trade, the card tests one instrument at a time (a basket is the user's choice; US stocks, NSE stocks and ETFs are declared applications, R4 #340), takes every qualifying screen, no ranking and one unit per instrument. (2) Trail anchor: the initial stop is 25 percent under the entry open, then 25 percent under the highest close since entry, never lowered (the book only says 'use the closing price each day to adjust the stop', p.233-234). (3) Trigger: an intraday touch of the stop exits at the stop price, a bar that opens below it exits at the open (the book says only 'buy the stock with a 25% trailing stop', p.135). (4) Market filter dropped: the green / yellow light market filter (needs S&P P/E and Fed data, not held) is not applied. Stated by the book and coded: efficiency = (close - close 60 days ago) / ATR(60), ATR = simple mean of the last 60 true ranges (note 4, p.144); efficiency 15 or more and 60-day average volume above 200,000 shares (Figure 8.5, p.134); weekly screen with entry at Monday's open, i.e. the next open after the last trading day of the week (p.135 Key Ideas 'screen ... for efficiency on a weekly basis' and 'do your research over the weekend'); the monthly screen of p.134 ('personal screen at the beginning of every month') is the screen parameter, last trading day of the month, next open. Declared omission, not counted (R4 #340): the three visual filters of Figure 8.5 (smooth, not parabolic) are not applied, so the card is a subset of the book's method. Printed: only the AZO and DLX 2001 examples (Figures 8.1-8.4), 'great profits', no table.";

const IDS: [&str; 1] = ["ssff_efficient"];
pub const BEAR: &str = "ssff_bear_fund";
const STARS: &str = "ssff_inflation_stars";
const MAXY: &str = "ssff_max_yield";
const FED: &str = "ssff_fed_direction";
const ALLOC: &str = "ssff_sp_alloc";
const MODEL123: &str = "ssff_123_model";
const CURRENCIES: [(&str, &str); 5] = [("&6C", "FX3M_CAD_release"), ("&6S", "FX3M_CHF_release"), ("&6E", "FX3M_EUR_release"), ("&6B", "FX3M_GBP_release"), ("&6J", "FX3M_JPY_release")];

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: IDS[0], name: "Efficient stocks: efficiency 15+ and 25 percent trailing stop", group: "Ch 8 · Method 2: Efficient Stocks", session: 0, dir: "Long", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
        "E|\"Stock must have an efficiency number of 15 or greater.\" Efficiency = (close - close 60 trading days ago) / ATR(60) (note 4, p.144); average volume of 60 days above 200,000 shares (Figure 8.5, p.134); entered at the open on Monday after the weekend screen (p.134)",
        "X|25 percent trailing stop, adjusted on each closing price and never lowered (\"use the closing price each day to adjust the stop\", p.233-234; \"buy the stock with a 25% trailing stop\", p.135)",
    ], notes: NOTE, claim: None },
    StrategyDef { id: BEAR, name: "Bear market strategy: short the S&P 500 under a red light", group: "Ch 7 · Bear Market Mutual Fund Strategy", session: 0, dir: "Short", status: Status::Live, needs_volume: false, needs_vix: true, needs_series: &["SHIL_EPS4Q", "FEDTARGET"], book: BOOK, rules: &[
        "F|Red light = two of three against: S&P 500 P/E above 17; within six months of a Fed funds hike with no cut since; S&P 500 below its 45-week average (PDF p.89-93).",
        "E|Weekly: red light, S&P below its close of five weeks ago and down on the week. Down 5% or more: 50% of equity; 2.5% to 5%: 25%; under 2.5%: 25% if the week-to-date fall reaches 2.5% on Monday to Wednesday. At most 50% (p.113-114).",
        "X|For every 3% weekly rise sell 10% of equity; sell all on a Friday close above that of five weeks ago, or when the volatility index is above 50 (p.114-115).",
    ], notes: BEAR_NOTE, claim: None },
    StrategyDef { id: STARS, name: "Four-star inflation model: gold while the score is 2 or more", group: "Ch 9 · Inflation", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["CRB", "CPIAUCNS_yoy_release", "DTB3"], book: BOOK, rules: &[
        "F|One point each for the CRB index, the CPI inflation rate and gold above their 9-month averages, and one for a real short rate (3-month bill less inflation) below zero; checked at month end (p.158-165)", "E|[our choice] hold gold when the score is 2 or more", "X|sell when the score is 1 or less",
    ], notes: "UNVERIFIED: not yet compared with the engine; the book prints no trade table. [3 choices] rising = above its own 9-month average; CPI is the released year-on-year rate; gold entry level 2 (p.158-165 gives share ranges). The CRB data ends in September 2020: no signal after it.", claim: None },
    StrategyDef { id: MAXY, name: "Max yield: hold the highest-rate currency each year, 25% trailing stop", group: "Ch 10 · Currencies", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["FX3M_USD_release", "FX3M_CAD_release", "FX3M_CHF_release", "FX3M_EUR_release", "FX3M_GBP_release", "FX3M_JPY_release"], book: BOOK, rules: &[
        "E|At the first close of each year buy this currency if its 3-month rate is the highest of USD, CAD, CHF, EUR, GBP and JPY (p.175-178)", "X|at the next year's first close if it is no longer highest; 25% trailing stop on closes (ch.13)",
    ], notes: "UNVERIFIED: not yet compared with the engine; the book prints no trade table. Currency futures &6C, &6S, &6E, &6B, &6J only. [2 choices] the six currencies held in the data; the book's falling-dollar condition is not applied.", claim: None },
    StrategyDef { id: FED, name: "Fed direction: in stocks except while the Fed is raising", group: "Ch 10 · The Fed", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["FEDTARGET"], book: BOOK, rules: &[
        "E|Long while the last move of the Fed funds target was down (the coast is clear while the Fed lowers or does nothing)", "X|out from the first rise until the next cut (p.180-183)", "F|option mode 1: short while raising, 20% stop on closes (inverse bond fund, p.202; for bond futures)",
    ], notes: "UNVERIFIED: not yet compared with the engine; the book prints no trade table. [2 choices] the Fed funds target (from September 1982) stands for the Fed's rate; a raise lasts until the next cut.", claim: None },
    StrategyDef { id: ALLOC, name: "S&P 500 fund allocation: add 20% on each 2.5% rise", group: "Ch 12 · Index fund allocation", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
        "E|Weekly: buy 20% when the S&P is up over the last five weeks and up 2.5% or more on the week; add 20% on each further 2.5% rise from the last purchase (p.270-272)", "X|sell all when a week closes below the close of five weeks ago",
    ], notes: "UNVERIFIED: not yet compared with the engine; the book prints no trade table. [2 choices] further rise measured from the last purchase price; capped at 100%. Orders fill at the next day's close.", claim: None },
    StrategyDef { id: MODEL123, name: "1-2-3 model: stock share by the number of red lights", group: "Ch 6 · The 1-2-3 model", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["SHIL_EPS4Q", "FEDTARGET"], book: BOOK, rules: &[
        "F|Lights against: S&P P/E above 17; a Fed funds hike within six months with no cut since; S&P below its 45-week average (p.95-98)", "E|no light: 100% in stocks; one light: (100 minus age)%; two or three: none", "X|The holding is changed to the new share when the light count changes (two or three lights: out)",
    ], notes: "UNVERIFIED: not yet compared with the engine; the book prints no trade table. [3 choices] age 40; green read as 100%; the S&P 500 close over Shiller's last four reported quarters is the P/E.", claim: None },
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { for (c, name) in [(STARS, "Tharp: four-star inflation model"), (MAXY, "Tharp: max yield currency"), (FED, "Tharp: Fed direction"), (ALLOC, "Tharp: S&P fund allocation"), (MODEL123, "Tharp: 1-2-3 model")] { if id == c { return Some((c, name, "Safe Strategies for Financial Freedom")); } } if id == BEAR { return Some(("ssff_bear", "Tharp: bear market strategy", "Safe Strategies for Financial Freedom")); } IDS.contains(&id).then_some(("ssff_efficient", "Tharp: efficient stocks with a trailing stop", "Safe Strategies for Financial Freedom")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        BEAR | STARS | MAXY | ALLOC => return Some(vec![]),
        FED => return Some(vec![p("mode", "0 = long unless raising; 1 = short while raising, 20% stop", 0., 0., 1., 1.)]),
        MODEL123 => return Some(vec![p("age", "Age (yellow share = 100 - age %)", 40., 20., 80., 5.)]),
        _ => {}
    }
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
    let arg = |k: &str| p.get(k).copied().or_else(|| params(id)?.iter().find(|d| d.key == k).map(|d| d.def)).unwrap_or(0.);
    // the gold and S&P 500 cards refuse other instruments
    let ticker = x.r.first().map_or("", |r| r.ticker.as_str());
    let sym = crate::futures::ctx_market(x).map_or("", |m| m.sym);
    if (id == STARS && sym != "&GC" && ticker != "GLD") || (id == ALLOC && sym != "&ES" && ticker != "SPY" && ticker != "SPX") { return Some(vec![]); }
    match id {
        STARS => return Some(stars(x, from, to)),
        MAXY => return Some(max_yield(x, from, to)),
        FED => return Some(fed_direction(x, from, to, arg("mode") == 1.)),
        ALLOC => return Some(alloc(x, from, to)),
        MODEL123 => return Some(model123(x, from, to, (100. - arg("age")) / 100.)),
        _ => {}
    }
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
struct Bar { px: f64, wtd: f64, week: Option<(f64, f64)>, red: bool, lights: u8, vix: f64, mon_wed: bool } // week = (close 5 weeks ago, weekly change)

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
    let mut lights = 0;
    Some((0..x.r.len()).map(|i| {
        let px = x.c[i];
        let wtd = weeks.last().map_or(f64::NAN, |p| px / p - 1.0);
        let mut row = None;
        if x.r.get(i + 1).is_some() && week(i + 1) != week(i) {
            weeks.push(px);
            let n = weeks.len();
            if n >= 45 {
                let avg = weeks[n - 45..].iter().sum::<f64>() / 45.0;
                lights = u8::from(px / eps[i] > 17.0) + u8::from(hike[past + i]) + u8::from(px < avg);
                red = v[0][past + i].is_finite() && lights >= 2;
                row = Some((weeks[n - 6], wtd));
            }
        }
        Bar { px, wtd, week: row, red, lights, vix: x.vix.close[i], mon_wed: (day[i] + 3).rem_euclid(7) <= 2 }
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

/// One position at a time: `want(i)` is the share of equity (0 = none, negative = short) decided on close i, filled on close i.
fn targets(x: &Ctx, from: usize, to: usize, mut want: impl FnMut(usize, Option<&Trade>) -> Option<f64>) -> Vec<Trade> {
    let (mut out, mut cur, mut share) = (vec![], None::<Trade>, 0.0_f64);
    for i in from..=to {
        let Some(w) = want(i, cur.as_ref()) else { continue };
        if w == share { continue; }
        if let Some(mut t) = cur.take() { t.exit_i = i; t.exit_px = x.c[i]; t.signal_i = i; t.reason = "rule".into(); out.push(t); }
        if w != 0. && i < to { cur = Some(Trade { dir: w.signum(), legs: vec![Leg { i, px: x.c[i], w: w.abs() }], exit_i: i, exit_px: x.c[i], reason: String::new(), entry_kind: "close", signal_i: i, open: false, exits: vec![] }); }
        share = w;
    }
    if let Some(mut t) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
    out
}

fn stars(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let (Some(crb), Some(cpi), Some(bill)) = (x.series("CRB"), x.series("CPIAUCNS_yoy_release"), x.series("DTB3")) else { return vec![] };
    let Some(rows) = crate::futures::rows("&GC") else { return vec![] };
    let gold = crate::second::align("&GC", x.r, rows).own(|r| r.iter().map(|b| b.close).collect());
    let mut months: Vec<[f64; 3]> = vec![]; // month-end CRB, CPI rate, gold
    let mut hold = false;
    let score: Vec<Option<f64>> = (0..=to).map(|i| {
        if x.r.get(i + 1).is_none_or(|n| n.date[0..7] == x.r[i].date[0..7]) { return None; }
        let now = [crb[i], cpi[i], gold[i]];
        if !now.iter().all(|v| v.is_finite()) || !bill[i].is_finite() { return None; }
        months.push(now);
        if months.len() < 9 { return None; }
        let last = &months[months.len() - 9..];
        let up = (0..3).filter(|&k| now[k] > last.iter().map(|m| m[k]).sum::<f64>() / 9.).count();
        Some(up as f64 + f64::from(u8::from(bill[i] < cpi[i])))
    }).collect();
    targets(x, from, to, |i, _| score[i].map(|s| { hold = if s >= 2. { true } else if s <= 1. { false } else { hold }; f64::from(u8::from(hold)) }))
}

fn max_yield(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let sym = crate::futures::ctx_market(x).map(|m| m.sym);
    let Some(&(_, own)) = CURRENCIES.iter().find(|c| Some(c.0) == sym) else { return vec![] };
    let (Some(mine), Some(usd)) = (x.series(own), x.series("FX3M_USD_release")) else { return vec![] };
    let others: Vec<&[f64]> = CURRENCIES.iter().filter(|c| c.1 != own).filter_map(|c| x.series(c.1)).collect();
    if others.len() != 4 { return vec![]; }
    // the 25% is of the quoted price; the fall itself is measured on the back-adjusted closes
    let raw = sym.and_then(crate::futures::quoted_close);
    let quoted = |i: usize| raw.and_then(|m| m.get(&x.r[i].date)).copied().unwrap_or(x.c[i]);
    let (mut hc, mut room) = (0.0_f64, 0.0_f64);
    let mut stopped = false;
    targets(x, from, to, |i, t| {
        if i > 0 && x.r[i].date[0..4] != x.r[i - 1].date[0..4] {
            let top = mine[i] > usd[i] && others.iter().all(|o| mine[i] > o[i]); // a missing rate blocks the buy
            if t.is_none() || stopped { hc = x.c[i]; room = 0.25 * quoted(i); }
            stopped = false;
            return Some(f64::from(u8::from(top)));
        }
        if t.is_some() {
            if x.c[i] > hc { hc = x.c[i]; room = 0.25 * quoted(i); }
            if hc - x.c[i] >= room { stopped = true; return Some(0.); }
        }
        None
    })
}

fn fed_direction(x: &Ctx, from: usize, to: usize, short: bool) -> Vec<Trade> {
    let Some((past, v)) = crate::books::history(x, &["FEDTARGET"]) else { return vec![] };
    let (mut prev, mut up) = (f64::NAN, None::<bool>);
    let raising: Vec<Option<bool>> = v[0].iter().map(|&t| {
        if t.is_finite() { if prev.is_finite() && t != prev { up = Some(t > prev); } prev = t; }
        up
    }).collect();
    let raw = crate::futures::ctx_market(x).and_then(|m| crate::futures::quoted_close(m.sym));
    let quoted = |i: usize| raw.and_then(|m| m.get(&x.r[i].date)).copied().unwrap_or(x.c[i]);
    let (mut room, mut stopped) = (0.0_f64, false);
    targets(x, from, to, |i, t| {
        let r = raising[past + i]?;
        if !short { return Some(f64::from(u8::from(!r))); }
        if !r { stopped = false; return Some(0.); }
        // maximum loss from the entry (p.202), judged at the close
        match t { None => room = 0.2 * quoted(i), Some(t) => stopped |= x.c[i] - t.legs[0].px >= room }
        Some(if stopped { 0. } else { -1. })
    })
}

fn alloc(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let day: Vec<i64> = x.r.iter().map(|r| days(&r.date)).collect();
    let week = |i: usize| (day[i] + 3).div_euclid(7);
    let (mut weeks, mut share, mut bought) = (vec![], 0.0_f64, 0.0_f64);
    let mut want: Vec<Option<f64>> = vec![None; x.r.len()];
    for i in 0..=to {
        if x.r.get(i + 1).is_none_or(|_| week(i + 1) == week(i)) { continue; }
        let c = x.c[i];
        weeks.push(c);
        let n = weeks.len();
        if n < 6 || i < from { continue; }
        let (five, chg) = (weeks[n - 6], c / weeks[n - 2] - 1.);
        let new = if share > 0. && c < five { 0. }
            else if share == 0. && c > five && chg >= 0.025 { 0.2 }
            else if share > 0. && c >= bought * 1.025 { (share + 0.2 * ((c / bought - 1.) / 0.025).floor()).min(1.) }
            else { share };
        if new != share { if new > share { bought = c; } share = new; want[i + 1] = Some(new); }
    }
    targets(x, from, to, |i, _| want[i])
}

fn model123(x: &Ctx, from: usize, to: usize, yellow: f64) -> Vec<Trade> {
    let Some(b) = bear_bars(x) else { return vec![] };
    let mut seen = false; // bear_bars gives no light count before 45 weeks
    let (Some(eps), Some((past, v))) = (x.series("SHIL_EPS4Q"), crate::books::history(x, &["FEDTARGET"])) else { return vec![] };
    // no signal while the P/E or the Fed target is missing: a missing light is not a green one
    let want: Vec<Option<f64>> = b.iter().enumerate().map(|(i, bar)| { seen = bar.week.is_some() && eps[i].is_finite() && v[0][past + i].is_finite(); seen.then(|| match bar.lights { 0 => 1., 1 => yellow, _ => 0. }) }).collect();
    targets(x, from, to, |i, _| want[i])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bear_scales_in_out_and_rebooks_a_buy_after_a_part_sale() {
        let b = |px, week| Bar { px, wtd: 0.0, week, red: true, lights: 2, vix: 20.0, mon_wed: false };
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
        assert_eq!(catalogue().len(), 7);
        assert!(params("ssff_efficient").is_some() && family_of("ssff_efficient").is_some());
        assert_eq!(days("1970-01-05") % 7, 4); // a Monday
        assert_eq!((days("2020-02-28") + 3).div_euclid(7) + 1, (days("2020-03-02") + 3).div_euclid(7)); // Friday and next Monday: consecutive weeks
        assert_eq!((days("1961-12-11") + 3).div_euclid(7), (days("1961-12-12") + 3).div_euclid(7)); // before 1970 days are negative: floor, not truncate
    }
}
