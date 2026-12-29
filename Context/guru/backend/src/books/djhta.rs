//! Darrell R. Jobman (ed.), "The Handbook of Technical Analysis" (Probus, 1995; book id `djhta`; scan, PDF page = printed + 19 in
//! Section II). Reading: claude-continuation-20261020/authors/jobman/agents/. An anthology of Futures-magazine articles: the
//! only complete rule is Dennis Dunn's seven-week moving average technique (ch.8 p.125-126): buy on a Thursday close over the
//! moving average, sell on a Thursday close below it, the average plotted two weeks ahead, always in the market. Everything else
//! is indicator description, chart reading, futures-unit rules (Donchian's 5- and 20-day method), sentiment/COT data or chapters by
//! authors carded elsewhere (Wilder DMI, Elder Triple Screen, DeMark Sequential, Bill Williams MFI).
use super::rbtie::target_trades;
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "djhta";
/// Admitted ids (authors/jobman/admission/SOURCE-CONTRACT.md).
pub const REVIEWED: &[&str] = &["djhta_dunn7w", "djhta_3day_high", "djhta_3close", "djhta_4close", "djhta_narrow_rev", "djhta_5highs", "djhta_stoch_test", "djhta_knee", "djhta_mfi"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const DUNN_NOTE: &str = "[Declared readings, not from the book] Weekly bar = the last trading day from Monday to Thursday of each Friday-to-Thursday week (Thursday, or Wednesday when Thursday is a holiday, as the book says; a week with only a Friday is skipped). Seven-week average = simple average of the last seven such weekly closes; 'plotted two weeks in advance' = each Thursday close is compared with the average computed two weeks earlier. Close above = long, close below = short (always in the market, stop and reverse), filled at that Thursday close (the order for the coming Thursday is known a week ahead; the Friday-morning alternative is not modelled); an equal close keeps the position. Flat at the window start; no new position on the last bar; no costs. Option side=1: long or cash. Book: futures (no market named, no results printed); indices, ETFs and stocks, US and India, are a declared application.";

const X_REV: &str = "X|[Choice] no exit is printed: the position is held until the opposite signal (stop and reverse); no stop is added";
const REV_NOTE: &str = "[Declared readings, not from the book] Daily bars; signal on the close, filled at the next open. Average range = mean of high less low.";

fn card(id: &'static str, name: &'static str, group: &'static str, needs_volume: bool, rules: &'static [&'static str]) -> StrategyDef {
    StrategyDef { id, name, group, session: 0, dir: "Long/Short", status: Status::Live, needs_volume, needs_vix: false, needs_series: &[], book: BOOK, rules, notes: REV_NOTE, claim: None }
}

pub fn catalogue() -> Vec<StrategyDef> {
    use Status::*;
    let nt = |id, name, group, why, rules| StrategyDef { id, name, group, session: 0, dir: "Long/Short", status: NotTestable(why), needs_volume: false,
        needs_vix: false, needs_series: &[], book: BOOK, rules, notes: "Held after the 2026-10-25 reading (authors/jobman/agents).", claim: None };
    vec![
        StrategyDef { id: "djhta_dunn7w", name: "Seven-week moving average, Thursday closes, plotted two weeks ahead (Dunn)", group: "Ch.8 Following the trend · Moving average applications (p.125-126)",
            session: 0, dir: "Long/Short", status: Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
            rules: &["F|\"a seven-week moving average technique\" (Dennis Dunn, Dunn & Hargitt, p.125-126)",
                     "E|\"Buy on a Thursday close over the moving average line and sell on a Thursday close below the moving average. If the market is closed on Thursday, use Wednesday's close.\" (p.126)",
                     "F|\"The seven-week moving average line was NOT plotted in coincidence with the close but was plotted two weeks in advance to make a market decision earlier.\" (p.126)",
                     "X|\"After a Thursday close, all you had to do was enter your order for the coming Thursday (or Friday morning). You were always in the market.\" (p.126): stop and reverse"],
            notes: DUNN_NOTE, claim: None },
        card("djhta_3day_high", "Three-day high reversal", "Ch.3 Bar chart applications · short-term reversals (pdf 80-81)", false,
            &["E|\"Three days of relatively narrow price ranges are followed by a day with a wide range and a close that is above the high of the previous three days (in a bottom formation). The close should be above the opening and mid-range.\" (p.60); mirrored at a top",
              "F|[Choice] narrow = each of the three ranges below the average range of the 10 days before them; wide = the range above that average",
              X_REV]),
        card("djhta_3close", "Three-day close reversal", "Ch.3 Bar chart applications · short-term reversals (pdf 82)", false,
            &["E|\"The close is above the previous three closes (in a bottom formation). The high is above the high of the previous three days, and the low is above the low of the last three days. The close should be above the opening and the mid-range, and the range should be larger than the average range of the previous three days.\" (p.61); mirrored",
              "F|Read: 'the low of the last three days' = the lowest of the three lows before the signal day (highest high for a top)",
              X_REV]),
        card("djhta_4close", "Four-day close reversal", "Ch.3 Bar chart applications · short-term reversals (pdf 83)", false,
            &["E|\"A close on the fifth day is above the four previous closes (in a bottom formation). The close should also be above the opening and mid-range for the day. The four closes should be in close proximity to each other.\" (p.62); mirrored",
              "F|[Choice] close proximity = highest less lowest of the four closes is no more than the average range of those four days",
              X_REV]),
        card("djhta_narrow_rev", "Narrow range after a sharp advance or decline", "Ch.3 Bar chart applications · short-term reversals (pdf 84)", false,
            &["E|\"In a topping formation, the close on the last day should be below mid-range, below the opening and below the low of the top narrow range day. At least two closes should be reversed.\" (p.63); mirrored at a bottom",
              "F|[Choice] sharply accelerated = the narrow day's close is more than 3 average ranges (prior 10 days) from the close 5 days earlier; narrow = range under half that average; the last day is the next day and its range is wider",
              X_REV]),
        card("djhta_5highs", "New five-day highs and closes, first reaction", "Ch.3 Bar chart applications · short-term reversals (pdf 84-85)", false,
            &["E|\"The market makes new highs for five successive days (in this case, ignore inside days). Closes should accompany the new highs upward.\" ... \"The market is generally a purchase on the first reaction.\" (p.63-64); mirrored for new lows",
              "F|[Choice] first reaction = the first close below the prior close (above it, for the sale) after the fifth day",
              X_REV]),
        card("djhta_stoch_test", "Stochastic %K second test of 0 / 100", "Ch.11 Signaling the turns · Stochastics (pdf 217-218)", false,
            &["E|After %K reaches 0 the second run against it should at least come close, normally 2 to 5 periods later, and at least a minor rally is expected; 100 mirrored (p.170-171)",
              "F|[Choice] %K = 11-day raw stochastic (the book's fast example, p.155); rebound between the runs at least to 20 (80); 'close' = %K at or under 5 (95 or over)",
              X_REV]),
        card("djhta_knee", "Stochastic knees and shoulders", "Ch.11 Signaling the turns · Stochastics (pdf 220)", false,
            &["E|\"When %K has crossed up through %D and then pulls back a few percentage points the next period but fails to repenetrate %D on the downside before turning up again\" is a knee (buy); the shoulder is the mirror (sell) (p.173)",
              "F|%K = 11-day raw stochastic (the book's fast example), %D = sum of the last three %K / 3 (p.154); [Choice] signal on the day %K turns back",
              X_REV]),
        card("djhta_mfi", "Bill Williams market facilitation index", "Ch.11 Signaling the turns · Market facilitation index (pdf 248-254)", true,
            &["E|MFI = (high - low) / volume. Green bar (volume up, MFI up): go with the bar. Squat bar (volume up, MFI down): trade the breakout of the squat bar (option)",
              "F|[Choice] up / down against the previous bar; bar direction = close against the previous close; squat breakout = the next close beyond the squat bar. The book applies it with 20 or more ticks a bar; daily volume is used here",
              X_REV]),
        nt("djhta_donchian", "Donchian 5- and 20-day moving average method", "Ch.8 Following the trend (p.126-128)",
           "Same rule as card donch_5_20 (R4 #1207): see that card.",
           &["E|Rule A: act on closes that cross the 20-day average by one full unit more than the previous penetration; Rules B-D, supplemental timing rules (p.126-128)"]),
        nt("djhta_indicators", "Moving-average crossovers, MACD, DMI, RSI, stochastics, %R, momentum, CCI", "Ch.8-9 Indicators (p.131-183)",
           "indicator descriptions with typical readings, no settings plus exits; the DMI crossover with the extreme-point rule is Wilder's own system (wwnc_dmi), the stochastics chapter is Lane's description",
           &["E|\"When +DI crosses above -DI, you buy; when -DI crosses over +DI, you sell ... On the day of the crossover, the extreme price that day is a reverse point for a stop\" (p.136)"]),
        nt("djhta_turns", "Sequential, accumulation-distribution, market facilitation index, Triple Screen, combining indicators", "Ch.10-11 Signaling the turns / Indicator applications (p.183-224)",
           "Sequential 'produces only entry signals' (p.187); A/D is an indicator reading; the market facilitation index is card djhta_mfi; Elder's Triple Screen is carded with Elder; Seehusen combines indicators by judgement",
           &[]),
        nt("djhta_charts", "Bar-chart, congestion, short-term reversal, point-and-figure, candlestick and Market Profile patterns", "Section I Charts (p.1-118)",
           "patterns without entry orders or exits (John Hill: 'should not use them alone'); chart reading. The short-term reversals with a countable rule have their own cards (djhta_3day_high, djhta_3close, djhta_4close, djhta_narrow_rev, djhta_5highs)",
           &["F|Nine short-term reversal patterns: island, reversal gap, pattern gap, three-day high, three- and four-day close reversals, tails, narrow range, five-day highs (p.58-63)"]),
        nt("djhta_sentiment_cycles", "Volume/open interest, COT, bullish consensus, seasonals, spreads, cycles, Elliott and Gann", "Sections III-V (p.225-383)",
           "needs futures open interest, COT positions, sentiment surveys or contract-month data, or reads cycles and waves by eye",
           &[]),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "djhta_dunn7w" => ("djhta_dunn7w", "Dunn seven-week moving average", "7 weeks, 2 weeks ahead"),
        "djhta_3day_high" => ("djhta_3day_high", "Three-day high reversal", "daily"),
        "djhta_3close" => ("djhta_3close", "Three-day close reversal", "daily"),
        "djhta_4close" => ("djhta_4close", "Four-day close reversal", "daily"),
        "djhta_narrow_rev" => ("djhta_narrow_rev", "Narrow range after a sharp advance or decline", "daily"),
        "djhta_5highs" => ("djhta_5highs", "New five-day highs and closes, first reaction", "daily"),
        "djhta_stoch_test" => ("djhta_stoch_test", "Stochastic %K second test of 0 / 100", "daily"),
        "djhta_knee" => ("djhta_knee", "Stochastic knees and shoulders", "daily"),
        "djhta_mfi" => ("djhta_mfi", "Bill Williams market facilitation index", "daily"),
        _ if id.starts_with("djhta_") => ("djhta_nt", "Handbook of Technical Analysis (held)", "-"),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(match id {
        "djhta_dunn7w" => vec![p("weeks", "Moving average length (weeks; book 7)", 7., 2., 52., 1.),
            p("ahead", "Plotted ahead (weeks; book 2)", 2., 0., 10., 1.),
            p("side", "Sides (0 long and short, 1 long or cash)", 0., 0., 1., 1.)],
        "djhta_mfi" => vec![p("squat", "1 = trade the breakout of a squat bar instead of going with green bars", 0., 0., 1., 1.)],
        _ if id.starts_with("djhta_") => vec![],
        _ => return None,
    })
}

fn days(d: &str) -> i64 {
    let (y, m, dd): (i64, i64, i64) = (d[0..4].parse().unwrap_or(1970), d[5..7].parse().unwrap_or(1), d[8..10].parse().unwrap_or(1));
    let y2 = if m <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + dd - 1;
    era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
}

/// Bars that close a Friday-to-Thursday week: the last Monday-Thursday bar of each such week.
fn thursday_bars(x: &Ctx) -> Vec<usize> {
    let n = x.r.len();
    let wd: Vec<i64> = x.r.iter().map(|r| (days(&r.date) + 3).rem_euclid(7)).collect(); // 0 = Monday
    let key: Vec<i64> = x.r.iter().zip(&wd).map(|(r, &w)| days(&r.date) + (3 - w).rem_euclid(7)).collect(); // the Thursday on/after
    let mut out = vec![];
    for i in 0..n {
        let last_of_week = i + 1 == n || key[i + 1] != key[i] || wd[i + 1] > 3;
        if wd[i] <= 3 && last_of_week { out.push(i); }
    }
    out
}

/// The bar's own signal (+1 buy, -1 sell, 0 none) for the short-term cards; every rule is mirrored.
fn signals(id: &str, x: &Ctx, squat: bool) -> Vec<i8> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let n = c.len();
    let mut s = vec![0i8; n];
    let r = |i: usize| h[i] - l[i];
    let avg = |i: usize, k: usize| (i - k..i).map(r).sum::<f64>() / k as f64; // mean range of the k bars before i
    let top = |v: &[f64], i: usize, k: usize| v[i - k..i].iter().copied().fold(f64::MIN, f64::max);
    let bot = |v: &[f64], i: usize, k: usize| v[i - k..i].iter().copied().fold(f64::MAX, f64::min);
    // close beyond the open and the mid-range, on the side d
    let strong = |i: usize, d: f64| d * (c[i] - o[i]) > 0. && d * (c[i] - (h[i] + l[i]) / 2.) > 0.;
    // 11-day raw %K and its 3-day average
    let k: Vec<f64> = (0..n).map(|i| if i < 10 { f64::NAN } else {
        let (lo, hi) = (bot(l, i + 1, 11), top(h, i + 1, 11));
        if hi > lo { 100. * (c[i] - lo) / (hi - lo) } else { f64::NAN }
    }).collect();
    let dl: Vec<f64> = (0..n).map(|i| if i < 2 { f64::NAN } else { (k[i] + k[i - 1] + k[i - 2]) / 3. }).collect();
    // five highs: previous non-inside bar, run of new highs / lows, reaction awaited
    let (mut prev, mut up, mut dn, mut buy, mut sell) = (0usize, 0u32, 0u32, false, false);
    let vol = |i: usize| x.r[i].volume.filter(|v| *v > 0.).unwrap_or(f64::NAN);
    let mfi = |i: usize| r(i) / vol(i);
    for i in 1..n {
        if id == "djhta_5highs" {
            if buy && c[i] < c[i - 1] { s[i] = 1; buy = false; }
            if sell && c[i] > c[i - 1] { s[i] = -1; sell = false; }
            if h[i] <= h[i - 1] && l[i] >= l[i - 1] { continue; }
            up = if h[i] > h[prev] && c[i] > c[prev] { up + 1 } else { 0 };
            dn = if l[i] < l[prev] && c[i] < c[prev] { dn + 1 } else { 0 };
            if up >= 5 { buy = true; sell = false; }
            if dn >= 5 { sell = true; buy = false; }
            prev = i;
            continue;
        }
        if i < 16 { continue; }
        for d in [1.0f64, -1.0] {
            let hit = match id {
                "djhta_3day_high" => {
                    let a = avg(i - 3, 10);
                    (i - 3..i).all(|j| r(j) < a) && r(i) > a && d * (c[i] - if d > 0. { top(h, i, 3) } else { bot(l, i, 3) }) > 0. && strong(i, d)
                }
                "djhta_3close" => d * (c[i] - if d > 0. { top(c, i, 3) } else { bot(c, i, 3) }) > 0.
                    && if d > 0. { h[i] > top(h, i, 3) && l[i] > bot(l, i, 3) } else { l[i] < bot(l, i, 3) && h[i] < top(h, i, 3) }
                    && strong(i, d) && r(i) > avg(i, 3),
                "djhta_4close" => d * (c[i] - if d > 0. { top(c, i, 4) } else { bot(c, i, 4) }) > 0. && strong(i, d) && top(c, i, 4) - bot(c, i, 4) <= avg(i, 4),
                // d = +1 buys a bottom: the sharp move into the narrow day m was down
                "djhta_narrow_rev" => {
                    let (m, a) = (i - 1, avg(i - 1, 10));
                    d * (c[m - 5] - c[m]) > 3. * a && r(m) < 0.5 * a && r(i) > r(m) && strong(i, d)
                        && d * (c[i] - if d > 0. { h[m] } else { l[m] }) > 0. && d * (c[i] - c[m]) > 0. && d * (c[i] - c[m - 1]) > 0.
                }
                "djhta_stoch_test" => {
                    // %K seen from the side traded: 0 is the extreme for a buy, 100 for a sale
                    let q = |j: usize| if d > 0. { k[j] } else { 100. - k[j] };
                    q(i) <= 5. && (i - 5..=i - 2).any(|a| q(a) <= 1e-9 && (a + 1..i).any(|j| q(j) >= 20.))
                }
                // %K often equals %D exactly (both at 100 or 0): differences within 0.001 %K points are a tie, not rounding noise
                "djhta_knee" => { let e = 1e-3; d * (k[i - 2] - dl[i - 2]) > e && d * (k[i - 3] - dl[i - 3]) <= e
                    && d * (k[i - 1] - k[i - 2]) < -e && d * (k[i - 1] - dl[i - 1]) >= -e && d * (k[i] - k[i - 1]) > e }
                "djhta_mfi" if squat => vol(i - 1) > vol(i - 2) && mfi(i - 1) < mfi(i - 2) && d * (c[i] - if d > 0. { h[i - 1] } else { l[i - 1] }) > 0.,
                "djhta_mfi" => vol(i) > vol(i - 1) && mfi(i) > mfi(i - 1) && d * (c[i] - c[i - 1]) > 0.,
                _ => false,
            };
            if hit { s[i] = d as i8; }
        }
    }
    s
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) { return None; }
    let schema = params(id)?;
    if from > to || to >= x.r.len() { return Some(vec![]); }
    if id != "djhta_dunn7w" {
        let squat = p.get("squat").is_some_and(|v| *v >= 0.5);
        let mut tgt = signals(id, x, squat);
        for i in 1..tgt.len() { if tgt[i] == 0 { tgt[i] = tgt[i - 1]; } }
        return Some(target_trades(x, &tgt, from, to, true, "reverse"));
    }
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (nw, ahead, long_only) = (g("weeks").round().max(1.) as usize, g("ahead").round().max(0.) as usize, g("side") >= 0.5);
    let wk = thursday_bars(x);
    let wc: Vec<f64> = wk.iter().map(|&i| x.c[i]).collect();
    let ma: Vec<f64> = (0..wc.len()).map(|k| if k + 1 >= nw { wc[k + 1 - nw..=k].iter().sum::<f64>() / nw as f64 } else { f64::NAN }).collect();
    let mut out = vec![];
    let mut cur: Option<Trade> = None;
    for (k, &i) in wk.iter().enumerate() {
        if i < from || i > to || k < ahead { continue; }
        let m = ma[k - ahead];
        if !m.is_finite() { continue; }
        let want = if wc[k] > m { 1. } else if wc[k] < m { if long_only { 0. } else { -1. } } else { continue };
        let have = cur.as_ref().map_or(0., |t| t.dir);
        if want == have { continue; }
        if let Some(mut t) = cur.take() {
            t.exit_i = i; t.exit_px = x.c[i]; t.signal_i = i;
            t.reason = if want == 0. { "Thursday close below the average".into() } else { "Thursday close through the average · reverse".into() };
            out.push(t);
        }
        if want != 0. && i < to {
            cur = Some(Trade { dir: want, legs: vec![Leg { i, px: x.c[i], w: 1. }], exit_i: i, exit_px: x.c[i], reason: String::new(),
                entry_kind: "close", signal_i: i, open: false, exits: vec![] });
        }
    }
    if let Some(mut t) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(px: &[(f64, f64, f64, f64)]) -> Vec<Row> {
        px.iter().enumerate().map(|(i, &(open, high, low, close))| Row { ticker: "T".into(), date: format!("2024-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open, high, low, close, volume: Some(100.) }).collect()
    }

    #[test]
    fn reversal_signals_fire_on_the_page_shape() {
        // 16 quiet bars of range 2, three narrow ones, then a wide day closing above their highs
        let mut px = vec![(100., 101., 99., 100.); 16];
        px.extend([(100., 100.5, 99.5, 100.); 3]);
        px.push((100., 104., 99.8, 103.5));
        let r = rows(&px);
        let x = Ctx::new(&r, &r, &[]);
        assert_eq!(signals("djhta_3day_high", &x, false)[19], 1);
        // five new highs and closes, then the first lower close buys
        let mut px: Vec<_> = (0..7).map(|i| { let v = 100. + i as f64; (v, v + 1., v - 1., v) }).collect();
        px.push((105., 106., 104., 105.));
        let r = rows(&px);
        let x = Ctx::new(&r, &r, &[]);
        assert_eq!(signals("djhta_5highs", &x, false), vec![0, 0, 0, 0, 0, 0, 0, 1]);
    }

    #[test]
    fn thursday_or_wednesday_closes_and_two_week_shift() {
        // 2024-01-01 is a Monday; trading days Mon-Fri, Thursday 2024-01-25 closed
        let mut r = vec![];
        let mut d = days("2024-01-01");
        let civil = |z: i64| { let z = z + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153; let dd = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
            format!("{:04}-{:02}-{:02}", yoe + era * 400 + if m <= 2 { 1 } else { 0 }, m, dd) };
        let mut k = 0.;
        while r.len() < 120 {
            let w = (d + 3).rem_euclid(7);
            let s = civil(d);
            if w < 5 && s != "2024-01-25" { k += 1.; r.push(Row { ticker: "T".into(), date: s, open: 100. + k, high: 101. + k, low: 99. + k, close: 100. + k, volume: None }); }
            d += 1;
        }
        let x = Ctx::new(&r, &r, &[]);
        let wk = thursday_bars(&x);
        assert_eq!(x.r[wk[0]].date, "2024-01-04");
        assert!(wk.iter().any(|&i| x.r[i].date == "2024-01-24")); // Wednesday used when Thursday is closed
        let t = run("djhta_dunn7w", &x, 0, 119, &Params::new()).unwrap();
        // rising prices: long from the first week with an average two weeks back (week index 8), never reversed
        assert_eq!(t.len(), 1);
        assert_eq!(t[0].dir, 1.); assert_eq!(t[0].legs[0].i, wk[8]); assert!(t[0].open);
    }
}

// Instrument admission: Jobman 2026-10-24 block, moved from instrument_policy.rs on 31 Oct 2026 (lane ST).
// Admission only for the module REVIEWED lists (authors/jobman/admission/SOURCE-CONTRACT.md); kept in one block to merge.
// Runs on actual indices, ETFs and stocks, US and India (index_etf_or_stock, nifty50 basket, declared application).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.id == "djhta_dunn7w",
    label: "Dennis Dunn's technique is quoted for futures (no market named, no results); runs on indices, ETFs and stocks, US and India, are a declared application, not the author's test.",
    basis: "Darrell R. Jobman (ed.), The Handbook of Technical Analysis (1995), ch.8 p.125-126: Dunn's seven-week moving average, Thursday closes over/under the average plotted two weeks ahead, always in the market. Signals and fills on the Thursday close. Reviewed in authors/jobman/admission/SOURCE-CONTRACT.md with independent chronological ledgers; no costs.",
};
pub const ADMISSION_SHORT: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "djhta" && def.id != "djhta_dunn7w" && crate::books::djhta::reviewed(def.id),
    label: "The book shows these patterns and indicators on futures charts and prints no results; runs on futures, indices, ETFs and stocks, US and India, are a declared application.",
    basis: "Darrell R. Jobman (ed.), The Handbook of Technical Analysis (1995): short-term reversal patterns (pdf 80-85), stochastics (pdf 217-220), market facilitation index (pdf 248-254)",
};
