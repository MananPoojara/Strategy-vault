//! The Market Technicians Association, 'CMT Level II: Theory and Analysis' (2016), Ch.10 'Trading Systems', p.333 (PDF p.333): Woodshedder's long-term indicator, the 'ROC method'.
//! Buy when the 5-day ROC is below the 252-day ROC for two consecutive days; exit the long when the 5-day ROC is above the 252-day ROC for two consecutive days.
//! Book id `cmtl2`. Lane K1 (catalogue-1214, D041908). Independent reference authors/conv-1123/K1/cat1214/cmtl2_ref.py.
use super::apwms::NYSE_AD;
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "cmtl2";
const ID: &str = "cmtl2_roc_woodshedder";

const NOTE: &str = "[3 card-specific unstated choices] The text prints (p.333): 'Another classic method for trading the major index is Woodshedder's long-term indicator. The rules are: Buy when the 5-day ROC (rate-of-change) is below the 252-day ROC for two consecutive days. Exit the long when the 5-day ROC is above the 252-day ROC for two consecutive days. When there is no position, the system earns one-half of the cash 3-month T-bill rate.' Figure 10.4 compares it with the Golden Cross on SPY from 15 April 1994 to September 2011 (no costs) and the text prints an annualized volatility of 14.1% (Golden Cross 10.5%); no trade list or return figure is printed in the text. Unstated: (1) ROC is the ratio close / close n days ago - 1 (the ordering of the two ROCs is the same for the percent form); (2) the second consecutive day is read on its close and the trade fills at that close; (3) the interest on the cash while out (one-half of the T-bill rate) is not applied, trade returns are price returns. Long only, as printed. Run on US index / ETF closes as printed (SPY, SPX); NSE indices are a declared adaptation (R4 #340).";

/// R4 #1005: id, name, needs_volume, series, note, rules.
const MORE: &[(&str, &str, bool, &[&str], &str, &[&str])] = &[
    ("cmtl2_stoch85", "85-day stochastic with 11 / 65 reverse brackets (Ned Davis, CMT Level II)", false, &[],
        "[Adaptation] The book runs it on Ned Davis's equal-weighted index, which is not held: it runs on the chart symbol. Stochastic of closes; negative and neutral ('oops') readings are both flat. The book reports the indicator positive 56% of the time, neutral 25%, negative 19%. Printed for the book's index, 30 Sep 1980 to 1 Jul 2014 (Figure 14.3, pdf p.547): 85% of long trades profitable, 11.9% a year against 8.5% buy and hold.",
        &["E|buy when the 5-day average of the 85-day stochastic dips below 11 and rises above it (pdf p.546)",
          "X|out when it crosses above and then below 65; neutral when it falls back below 11 first (pdf p.546)"]),
    ("cmtl2_breadth_thrust", "Breadth thrust: 10-day advances / declines above 1.9, hold 80 days (CMT Level II)", false, NYSE_AD,
        "[Adaptation] The book uses the NDR Multi-Cap advance/decline data (NYSE data for the early years); NYSE advances and declines are used here. A new signal inside the 80 days is ignored, as printed. The book prints a table of signal dates and S&P 500 gains (Figure 14.5, pdf p.550): its 7 signals of 1967-1976, when it also uses NYSE data, have the same dates and ratios here; after 1980 it uses another universe and no match is claimed. US markets only.",
        &["E|\"When the advance/decline ratio exceeds 1.9, we call that a breadth thrust\" (10-day sums, pdf p.549)",
          "X|80 market days (pdf p.550)"]),
    ("cmtl2_force_spike", "Force Index spike: buy the recoil from a down spike (CMT Level II)", true, &[],
        "[3 unstated] usual depth = average of the negative readings of the last 100 days; recoil = the first day the 2-day EMA rises; only the long side is printed. If the 2-day EMA is already positive on the recoil day, the exit is the next close where it is positive. Force Index = (close - previous close) x volume.",
        &["E|\"Whenever the 2-day EMA of Force Index spikes down to five times or more its usual depth and then recoils from that low, expect prices to rally\" (pdf p.937)",
          "X|a short-term trader sells when the 2-day EMA turns positive (pdf p.937)"]),
    ("cmtl2_above50", "Stocks above their 50-day average, 25% / 75% turns (Elder, CMT Level II)", false, &[ABOVE50],
        "[Adaptation, 3 unstated] The share is counted from the vault's S&P 500 stocks (every ever-member with a price file, to 11 Sep 2020), not the whole US market. Every ever-member is counted on every date it has prices, also before it joined the index (selection bias). Unstated: the exit (the opposite signal), acting short on the upper turn, and requiring a cross below 25% or above 75% where the book says the share falls below or even near 25% (pdf p.980). The book views this line weekly; this card is daily. US markets only.",
        &["E|buy when the share of stocks above their 50-day average falls below 25% and rises back above it (pdf p.979-980)",
          "X|reverse to short when it rises above 75% and falls back below it (pdf p.979-980)"]),
];

/// R4 #1005: rules whose printed breadth universe is not held (NYSE and NASDAQ highs/lows only, no AMEX).
const NO_DATA: &[(&str, &str, &str, &[&str])] = &[
    ("cmtl2_nhnl_week", "Weekly New High - New Low spike below -4,000 (Elder, CMT Level II)",
        "weekly new highs and new lows for NYSE, AMEX and NASDAQ together: AMEX is not held, and -4,000 cannot be run on a smaller universe",
        &["E|\"When it drops below minus 4,000 and then rallies above that level, it delivers major buy signals\" (pdf p.975-976); no exit is printed"]),
];

pub const ABOVE50: &str = "SP500_PCT_ABOVE50";

/// Percent of the basket's stocks closing above their own n-day average, on days with at least `min` stocks counted.
fn share_above(stocks: impl Iterator<Item = Vec<(String, f64)>>, n: usize, min: u32) -> std::collections::BTreeMap<String, f64> {
    let mut count = std::collections::BTreeMap::<String, (u32, u32)>::new();
    for rows in stocks {
        let mut sum = 0.;
        for (i, (date, c)) in rows.iter().enumerate() {
            sum += c;
            if i >= n { sum -= rows[i - n].1; }
            if i + 1 < n { continue; }
            let e = count.entry(date.clone()).or_insert((0, 0));
            e.0 += (*c > sum / n as f64) as u32;
            e.1 += 1;
        }
    }
    count.into_iter().filter(|(_, v)| v.1 >= min).map(|(d, v)| (d, 100. * v.0 as f64 / v.1 as f64)).collect()
}

pub fn above50_series(cat: &crate::baskets::Catalogue) -> Option<std::collections::BTreeMap<String, f64>> {
    let members = cat.members("us_sp500_past");
    let stocks = members.iter().filter_map(|m| match cat.ranking_rows(&m.key) {
        Ok(r) => Some(r.iter().map(|r| (r.date.clone(), r.close)).collect()),
        Err(e) => { eprintln!("warning: {ABOVE50}: {} left out: {e}", m.key); None }
    });
    Some(share_above(stocks, 50, 100)).filter(|s| !s.is_empty())
}

fn above50(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let Some((past, v)) = super::history(x, &[ABOVE50]) else { return vec![] };
    let v = &v[0];
    let mut out: Vec<Trade> = vec![];
    let mut cur: Option<(f64, usize)> = None;
    let close = |d: f64, e: usize, i: usize, open: bool| Trade { dir: d, legs: vec![Leg { i: e, px: x.c[e], w: 1.0 }], exit_i: i, exit_px: x.c[i], reason: if open { "open" } else { "opposite turn" }.into(), entry_kind: "close", signal_i: e, open, exits: vec![] };
    for i in from..=to {
        let k = past + i;
        if k == 0 { continue; }
        let side = if v[k - 1] < 25. && v[k] >= 25. { 1. } else if v[k - 1] > 75. && v[k] <= 75. { -1. } else { continue };
        if cur.is_some_and(|(d, _)| d == side) { continue; }
        if let Some((d, e)) = cur.take() { out.push(close(d, e, i, false)); }
        if i < to { cur = Some((side, i)); }
    }
    if let Some((d, e)) = cur { out.push(close(d, e, to, true)); }
    out
}

fn long_trades(c: &[f64], from: usize, to: usize, why: &str, enter: impl Fn(usize) -> bool, leave: impl Fn(usize, usize) -> bool) -> Vec<Trade> {
    let t = |e: usize, x: usize, reason: &str, open: bool| Trade { dir: 1.0, legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: x, exit_px: c[x], reason: reason.into(), entry_kind: "close", signal_i: e, open, exits: vec![] };
    let (mut out, mut cur) = (Vec::new(), None);
    for i in from..=to {
        match cur {
            None if i < to && enter(i) => cur = Some(i),
            Some(e) if leave(e, i) => { out.push(t(e, i, why, false)); cur = None; }
            _ => {}
        }
    }
    if let Some(e) = cur { out.push(t(e, to, "open", true)); }
    out
}

fn stoch85(c: &[f64], from: usize, to: usize) -> Vec<Trade> {
    let mut k = vec![f64::NAN; to + 1];
    for i in 84..=to {
        let w = &c[i - 84..=i];
        let (lo, hi) = w.iter().fold((f64::MAX, f64::MIN), |(a, b), &v| (a.min(v), b.max(v)));
        if hi > lo { k[i] = 100. * (c[i] - lo) / (hi - lo); }
    }
    let mut v = vec![f64::NAN; to + 1];
    for i in 4..=to { v[i] = k[i - 4..=i].iter().sum::<f64>() / 5.; }
    // long after a cross up through 11; ended by a cross down through 65, or back below 11 before 65 is reached
    let up = |i: usize, level: f64| i > 0 && v[i - 1] < level && v[i] >= level;
    let down = |i: usize, level: f64| i > 0 && v[i - 1] > level && v[i] <= level;
    long_trades(c, from.max(1), to, "stochastic signal off", |i| up(i, 11.), |e, i| down(i, 65.) || (down(i, 11.) && !(e..i).any(|j| v[j] > 65.)))
}

fn breadth_thrust(x: &Ctx, from: usize, to: usize) -> Option<Vec<Trade>> {
    let (a, d) = (x.series(NYSE_AD[0])?, x.series(NYSE_AD[1])?);
    let thrust = |i: usize| i >= 9 && i < x.c.len() && { let s = |v: &[f64]| v[i - 9..=i].iter().sum::<f64>(); s(a) / s(d) > 1.9 };
    Some(long_trades(&x.c, from.max(10), to, "80 market days", |i| thrust(i) && !thrust(i - 1), |e, i| i - e >= 80))
}

fn force_spike(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let mut f = vec![f64::NAN; to + 1];
    let mut ema = f64::NAN;
    for i in 1..=to {
        let raw = (x.c[i] - x.c[i - 1]) * x.r[i].volume.unwrap_or(f64::NAN);
        if raw.is_finite() { ema = if ema.is_finite() { ema + (raw - ema) * 2. / 3. } else { raw }; f[i] = ema; }
    }
    let spike = |i: usize| i > 100 && {
        let neg: Vec<f64> = f[i - 100..i].iter().copied().filter(|v| *v < 0.).collect();
        !neg.is_empty() && f[i] <= 5. * neg.iter().sum::<f64>() / neg.len() as f64
    };
    long_trades(&x.c, from.max(2), to, "Force Index positive", |i| f[i] > f[i - 1] && spike(i - 1), |_, i| f[i] > 0.)
}

pub fn catalogue() -> Vec<StrategyDef> {
    let mut all = vec![StrategyDef { id: ID, name: "Woodshedder long-term indicator (CMT Level II): long while the 5-day ROC sits below the 252-day ROC", group: "CMT · Level II Trading Systems", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"Buy when the 5-day ROC (rate-of-change) is below the 252-day ROC for two consecutive days.\" (p.333)",
            "X|\"Exit the long when the 5-day ROC is above the 252-day ROC for two consecutive days.\""],
        notes: NOTE, claim: None }];
    all.extend(MORE.iter().map(|m| StrategyDef { id: m.0, name: m.1, group: "CMT · Level II", session: 0, dir: if m.0 == "cmtl2_above50" { "Long/Short" } else { "Long" }, status: Status::Live, needs_volume: m.2, needs_vix: false, needs_series: m.3, book: BOOK, rules: m.5, notes: m.4, claim: None }));
    all.extend(NO_DATA.iter().map(|m| StrategyDef { id: m.0, name: m.1, group: "CMT · Level II", session: 0, dir: "Long/Short", status: Status::NeedsData(m.2), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: m.3, notes: "", claim: None }));
    all
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("cmtl2_roc_woodshedder", "Woodshedder ROC method", "short ROC against long ROC")).or_else(|| MORE.iter().find(|m| m.0 == id).map(|m| (m.0, m.1, "")))
    .or_else(|| NO_DATA.iter().find(|m| m.0 == id).map(|m| (m.0, m.1, ""))) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if MORE.iter().any(|m| m.0 == id) { return Some(vec![]); }
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("fast", "Short ROC days (printed 5)", 5., 2., 30., 1.), p("slow", "Long ROC days (printed 252)", 252., 60., 400., 1.), p("days", "Consecutive days (printed 2)", 2., 1., 5., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if from >= to || to >= x.r.len() { return None; }
    match id {
        "cmtl2_stoch85" => return Some(stoch85(&x.c, from, to)),
        "cmtl2_breadth_thrust" => return breadth_thrust(x, from, to),
        "cmtl2_force_spike" => return Some(force_spike(x, from, to)),
        "cmtl2_above50" => return Some(above50(x, from, to)),
        ID => {}
        _ => return None,
    }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d).round().max(1.0) as usize;
    let (nf, ns, k) = (g("fast", 5.), g("slow", 252.), g("days", 2.));
    let c = &x.c;
    let roc = |t: usize, n: usize| c[t] / c[t - n] - 1.0;
    let (mut below, mut above) = (0usize, 0usize);
    let mut out = Vec::new();
    let mut cur: Option<usize> = None;
    for t in ns.max(nf)..=to {
        let (a, b) = (roc(t, nf), roc(t, ns));
        below = if a < b { below + 1 } else { 0 };
        above = if a > b { above + 1 } else { 0 };
        if t < from { continue; }
        match cur {
            None if below >= k => cur = Some(t),
            Some(e) if above >= k => {
                out.push(Trade { dir: 1.0, legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: t, exit_px: c[t], reason: format!("{nf}-day ROC above the {ns}-day ROC for {k} days"), entry_kind: "close", signal_i: e, open: false, exits: vec![] });
                cur = None;
            }
            _ => {}
        }
    }
    if let Some(e) = cur { out.push(Trade { dir: 1.0, legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: e, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cmtl2_is_long_only_and_alternates() {
        let r = super::super::sctraub::tests::bars(700);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().all(|q| q.dir > 0.0));
        for w in t.windows(2) { assert!(w[1].legs[0].i > w[0].exit_i); }
    }
    #[test]
    fn share_above_counts_stocks_over_their_average() {
        let stock = |c: [f64; 3]| (0..3).map(|i| (format!("2000-01-0{}", i + 1), c[i])).collect::<Vec<_>>();
        let s = share_above([stock([1., 2., 3.]), stock([3., 2., 1.])].into_iter(), 2, 2);
        assert_eq!(s.values().copied().collect::<Vec<_>>(), vec![50., 50.]);
    }
    #[test]
    fn us_breadth_cards_are_refused_on_indian_indices() {
        for id in ["cmtl2_breadth_thrust", "cmtl2_above50"] {
            let d = catalogue().into_iter().find(|d| d.id == id).unwrap();
            for t in ["NIFTY 50", "NIFTYBANK"] { assert!(crate::instrument_policy::check(&d, t, false).unwrap().note.contains("US markets only"), "{id} {t}"); }
            assert!(crate::instrument_policy::check(&d, "SPY", false).is_none(), "{id}");
        }
    }
    fn closes(c: &[f64]) -> Vec<crate::Row> {
        c.iter().enumerate().map(|(i, &c)| crate::Row { ticker: "SPY".into(), date: format!("2000-{:02}-{:02}", i / 28 + 1, i % 28 + 1), open: c, high: c, low: c, close: c, volume: Some(1.) }).collect()
    }
    fn entries(id: &str, c: &[f64]) -> Vec<(usize, usize)> {
        let r = closes(c);
        run(id, &Ctx::new(&r, &r, &[]), 0, r.len() - 1, &Params::new()).unwrap().iter().map(|t| (t.legs[0].i, t.exit_i)).collect()
    }
    #[test]
    fn stoch85_enters_above_11_and_leaves_below_65_or_back_below_11() {
        let falling: Vec<f64> = (0..90).map(|i| 200. - i as f64).collect();
        // 5-day average 20 on bar 90; 80 then 60 on bars 96-97: out below 65
        let c: Vec<f64> = falling.iter().copied().chain([300.; 6]).chain([0.; 6]).collect();
        assert_eq!(entries("cmtl2_stoch85", &c), vec![(90, 97)]);
        // never above 65: out when it falls back below 11
        let c: Vec<f64> = falling.iter().copied().chain([300.]).chain([0.; 8]).collect();
        assert_eq!(entries("cmtl2_stoch85", &c), vec![(90, 95)]);
    }
    #[test]
    fn force_spike_buys_the_recoil_and_sells_when_positive() {
        let mut c: Vec<f64> = (0..120).map(|i| if i % 2 == 1 { 99. } else { 100. }).collect();
        c.extend([89., 90., 91., 91., 91.]);
        assert_eq!(entries("cmtl2_force_spike", &c), vec![(121, 122)]);
    }
    #[test]
    fn a_thrust_is_held_eighty_days() {
        let r = super::super::sctraub::tests::bars(120);
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert(NYSE_AD[0].into(), (0..120).map(|i| if i >= 5 { 2000. } else { 500. }).collect());
        x.extra.insert(NYSE_AD[1].into(), vec![1000.; 120]);
        let t = run("cmtl2_breadth_thrust", &x, 0, 119, &Params::new()).unwrap();
        assert_eq!((t[0].legs[0].i, t[0].exit_i, t[0].open), (14, 94, false));
    }
}
