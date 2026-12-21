//! Van K. Tharp, D. R. Barton Jr. and Steve Sjuggerud, "Safe Strategies for Financial Freedom" (McGraw-Hill, 2004). Book id `ssff`. Lane K1 (catalogue-1214, D012227).
//! Ch.8 Method 2 "Efficient Stocks" (p.130-135, note 4 p.144) with the 25 percent trailing stop of Ch.13 (p.233-234).
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "ssff";
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "The book screens all US stocks; the card runs on one stock or ETF at a time (the user picks the basket), so every instrument is a declared application of the same rule.",
    basis: "Tharp, Barton and Sjuggerud, Safe Strategies for Financial Freedom (2004), Ch.8 p.130-135, note 4 p.144, Ch.13 p.233-234; independent check authors/catalog-1214/k1/ssff_ref.py.",
};

pub const NOTE: &str = "[4 card-specific unstated choices (R4 #339/#400)] (1) Universe and sizing: the book screens every US stock and risks 1 percent per trade, the card tests one instrument at a time (a basket is the user's choice; US stocks, NSE stocks and ETFs are declared applications, R4 #340), takes every qualifying screen, no ranking and one unit per instrument. (2) Trail anchor: the initial stop is 25 percent under the entry open, then 25 percent under the highest close since entry, never lowered (the book only says 'use the closing price each day to adjust the stop', p.233-234). (3) Trigger: an intraday touch of the stop exits at the stop price, a bar that opens below it exits at the open (the book says only 'buy the stock with a 25% trailing stop', p.135). (4) Market filter dropped: the green / yellow light market filter (needs S&P P/E and Fed data, not held) is not applied. Stated by the book and coded: efficiency = (close - close 60 days ago) / ATR(60), ATR = simple mean of the last 60 true ranges (note 4, p.144); efficiency 15 or more and 60-day average volume above 200,000 shares (Figure 8.5, p.134); weekly screen with entry at Monday's open, i.e. the next open after the last trading day of the week (p.135 Key Ideas 'screen ... for efficiency on a weekly basis' and 'do your research over the weekend'); the monthly screen of p.134 ('personal screen at the beginning of every month') is the screen parameter, last trading day of the month, next open. Declared omission, not counted (R4 #340): the three visual filters of Figure 8.5 (smooth, not parabolic) are not applied, so the card is a subset of the book's method. Printed: only the AZO and DLX 2001 examples (Figures 8.1-8.4), 'great profits', no table.";

const IDS: [&str; 1] = ["ssff_efficient"];

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: IDS[0], name: "Efficient stocks: efficiency 15+ and 25 percent trailing stop", group: "Ch 8 · Method 2: Efficient Stocks", session: 0, dir: "Long", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
        "E|\"Stock must have an efficiency number of 15 or greater.\" Efficiency = (close - close 60 trading days ago) / ATR(60) (note 4, p.144); average volume of 60 days above 200,000 shares (Figure 8.5, p.134); entered at the open on Monday after the weekend screen (p.134)",
        "X|25 percent trailing stop, adjusted on each closing price and never lowered (\"use the closing price each day to adjust the stop\", p.233-234; \"buy the stock with a 25% trailing stop\", p.135)",
    ], notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { IDS.contains(&id).then_some(("ssff_efficient", "Tharp: efficient stocks with a trailing stop", "Safe Strategies for Financial Freedom")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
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
    if !IDS.contains(&id) || from >= to || to >= x.r.len() { return None; }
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn card_and_params() {
        assert_eq!(catalogue().len(), 1);
        assert!(params("ssff_efficient").is_some() && family_of("ssff_efficient").is_some());
        assert_eq!(days("1970-01-05") % 7, 4); // a Monday
        assert_eq!((days("2020-02-28") + 3).div_euclid(7) + 1, (days("2020-03-02") + 3).div_euclid(7)); // Friday and next Monday: consecutive weeks
        assert_eq!((days("1961-12-11") + 3).div_euclid(7), (days("1961-12-12") + 3).div_euclid(7)); // before 1970 days are negative: floor, not truncate
    }
}
