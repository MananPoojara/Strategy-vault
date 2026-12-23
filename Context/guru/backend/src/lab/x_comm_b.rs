//! Community versions of indicators whose owners publish no formula (2026-12-23); each definition names its author and says so.
use super::bars::Bars;
use super::catalogue::{int, len, n, p, real, IndicatorDef, Needs, Output, ParamSpec, Params, Placement};
use super::resample::{key, Tf};
use super::ta::{self, NA};

#[allow(clippy::too_many_arguments)]
const fn def(id: &'static str, name: &'static str, category: &'static str, params: &'static [ParamSpec], outputs: &'static [&'static str], placement: Placement,
             needs: Needs, definition: &'static str, first: &'static [usize], sparse: bool, f: fn(&Bars, &Params) -> Output) -> IndicatorDef {
    IndicatorDef { id, name, category, params, outputs, placement, needs, definition, first, sparse, compute: Some(f), note: "" }
}
const PR: Placement = Placement::Price;
const PN: Placement = Placement::Pane;
const NO: Needs = Needs::NONE;
const VOL: Needs = Needs { volume: true, ..Needs::NONE };
const PAIR: Needs = Needs { second_symbol: true, ..Needs::NONE };
const LATE: usize = usize::MAX;

fn map(b: &Bars, f: impl FnMut(usize) -> f64) -> Vec<f64> { (0..b.len()).map(f).collect() }
fn flag(on: bool) -> f64 { if on { 1. } else { 0. } }

// ---------------------------------------------------------------- TTM Wave A/B/C (UCSGEARS)
const TW: &[ParamSpec] = &[len("fast", "Fast EMA", 8.), len("a_fast", "Wave A, shorter length", 34.), len("a_slow", "Wave A, longer length", 55.),
    len("b_fast", "Wave B, shorter length", 89.), len("b_slow", "Wave B, longer length", 144.), len("c_fast", "Wave C, shorter length", 233.), len("c_slow", "Wave C, longer length (plain line)", 377.)];
fn ttm_wave(b: &Bars, prm: &Params) -> Output {
    let fast = ta::ema(&b.close, n(prm, "fast"));
    let minus = |x: &[f64], y: &[f64]| x.iter().zip(y).map(|(x, y)| x - y).collect::<Vec<f64>>();
    Ok(["a_fast", "a_slow", "b_fast", "b_slow", "c_fast", "c_slow"].iter().map(|k| {
        let size = n(prm, k);
        let line = minus(&fast, &ta::ema(&b.close, size));
        if *k == "c_slow" { line } else { minus(&line, &ta::ema(&line, size)) }
    }).collect())
}

// ---------------------------------------------------------------- relative rotation (fzn0x)
const RG: &[ParamSpec] = &[int("length", "Length", 14., 2., 500.), int("weekly", "Weekly values (1 yes, 0 no)", 0., 0., 1.)];
/// quadrant: 1 leading, 2 weakening, 3 lagging, 4 improving.
fn rrg(b: &Bars, prm: &Params) -> Output {
    let (size, weekly) = (n(prm, "length"), p(prm, "weekly") == 1.);
    let bench = b.second.as_ref().ok_or_else(|| "needs a second instrument".to_string())?;
    let score = |x: &[f64]| -> f64 {
        if x.len() < size { return NA; }
        let w = &x[x.len() - size..];
        let mean = w.iter().sum::<f64>() / size as f64;
        let sd = (w.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (size as f64 - 1.)).sqrt();
        if sd > 1e-9 * mean.abs().max(1.) { 100. + (w[size - 1] - mean) / sd } else { NA } // also blank when the window holds a blank
    };
    let two = |x: f64| (x * 100.).round() / 100.;
    let (mut rs, mut ratio, mut roc) = (Vec::<f64>::new(), Vec::<f64>::new(), Vec::<f64>::new());
    let mut week = None;
    let mut out = vec![vec![NA; b.len()]; 3];
    for i in 0..b.len() {
        if !(b.close[i] > 0. && bench[i] > 0.) { continue; }
        let k = key(&b.date[i], Tf::W);
        if weekly && week == Some(k) { rs.pop(); ratio.pop(); roc.pop(); } // the same week: its last close so far takes over
        week = Some(k);
        rs.push(100. * b.close[i] / bench[i]);
        let (r, prev) = (score(&rs), ratio.last().copied().unwrap_or(NA));
        ratio.push(r);
        roc.push(if prev != 0. { 100. * (r / prev - 1.) } else { NA });
        let (r, m) = (two(r), two(score(&roc)));
        out[0][i] = r;
        out[1][i] = m;
        if !r.is_nan() && !m.is_nan() { out[2][i] = match (r >= 100., m >= 100.) { (true, true) => 1., (true, false) => 2., (false, false) => 3., _ => 4. }; }
    }
    Ok(out)
}

// ---------------------------------------------------------------- FG Hurst Cycles (Francesco_Guidotti)
const HC: &[ParamSpec] = &[int("cycle", "Cycle (0 = 10 day, 1 = 20 day, 2 = 40 day, 3 = 80 day, 4 = 20 week, 5 = 40 week, 6 = 18 month)", 3., 0., 6.),
    real("days_per_bar", "Calendar days per bar (1.4494 stocks daily, 1 if traded every day, 7 weekly)", 1.4494, 1., 7., 0.0001), real("tolerance", "Timing tolerance %", 25., 5., 40., 1.)];
const CYCLE_DAYS: [f64; 7] = [8.525, 17.05, 34.1, 68.2, 136.4, 272.8, 545.6];
/// One cycle: half length w, allowed gap a..=b, reach s to a trough of the shorter cycle; d[i] = detrended low of bar i − w; accepted
/// troughs x, the shorter cycle's trough each is tied to, and the gaps inside the window.
struct Cycle { w: usize, a: usize, b: usize, s: usize, d: Vec<f64>, dmin: Vec<f64>, x: Vec<usize>, tied: Vec<usize>, gaps: Vec<f64> }
fn hurst_cycles(b: &Bars, prm: &Params) -> Output {
    let (mut pick, mut days, tol, m) = (n(prm, "cycle"), p(prm, "days_per_bar"), p(prm, "tolerance") / 100., b.len());
    // the script reads the days per bar from the chart (7 on weekly) and refuses longer bars; the first six dates tell which it is
    if m > 5 && days < 5. && (1..=5).all(|i| key(&b.date[i], Tf::W) != key(&b.date[i - 1], Tf::W)) {
        if super::resample::day_number(&b.date[5]) - super::resample::day_number(&b.date[0]) > 60 { return Ok(vec![vec![NA; m]; 8]); }
        (pick, days) = (pick.max(3), 7.);
    }
    let base = if days >= 5. { 3 } else { 0 };
    if pick < base { return Err("on weekly bars the shortest cycle is the 80 day one (cycle 3)".into()); }
    let mid = map(b, |i| (b.high[i] + b.low[i]) / 2.);
    let log_mid: Vec<f64> = mid.iter().map(|x| x.ln()).collect();
    let mut cy: Vec<Cycle> = (base..=pick).map(|k| {
        let per = CYCLE_DAYS[k] / days;
        let w = ((per / 2.).round() as usize).max(2);
        let a = ((per * (1. - tol)).ceil() as usize).max(w + 1);
        let up_to = ((per * (1. + tol)).floor() as usize).max(a);
        let s = if k == base { 0 } else { ((tol * CYCLE_DAYS[k - 1] / days).round() as usize).max(1) };
        let avg = ta::sma(&log_mid, 2 * w + 1);
        let d = map(b, |i| if i >= 2 * w { b.low[i - w].ln() - avg[i] } else { NA });
        Cycle { w, a, b: up_to, s, dmin: ta::lowest(&d, 2 * w + 1), d, x: vec![], tied: vec![], gaps: vec![] }
    }).collect();
    let per = CYCLE_DAYS[pick] / days;
    let back = ta::lowest(&b.low, cy[pick - base].w + 1);
    let (shift, life) = ((per / 2.).round() as usize + 1, per.round() as usize);
    let mut out = vec![vec![NA; m]; 8];
    let mut newer: Option<(usize, f64)> = None; // low since the last trough, not confirmed
    let (mut below, mut above) = (NA, NA); // extreme of the time spent on one side of the FLD
    let mut open: Option<(bool, f64, f64, usize)> = None; // (up, target, extreme that must hold, start)
    for t in 0..m {
        for j in 0..cy.len() {
            let (shorter, rest) = cy.split_at_mut(j);
            let (sub, q) = (shorter.last(), &mut rest[0]);
            if t < 4 * q.w || q.d[t - q.w] != q.dmin[t] { continue; }
            let x = t - 2 * q.w;
            let near = match sub {
                None => Some(x),
                Some(c) => c.x.iter().rev().take_while(|v| **v + q.s >= x).filter(|v| **v <= x + q.s).min_by_key(|v| v.abs_diff(x)).copied(), // a tie: the later one
            };
            let Some(y) = near else { continue };
            if let (Some(last), Some(tied)) = (q.x.last().copied(), q.tied.last().copied()) {
                let gap = x - last;
                if gap < q.a { continue; }
                if gap <= q.b {
                    if sub.map_or(false, |c| c.x.iter().rev().take_while(|v| **v > tied).filter(|v| **v <= y).count() != 2) { continue; }
                    q.gaps.push(gap as f64);
                }
            }
            q.x.push(x);
            q.tied.push(y);
            if j == pick - base { newer = None; }
        }
        let q = &cy[pick - base];
        if let Some(last) = q.x.last().copied() {
            if t - last >= q.a && b.low[t] <= back[t] && newer.map_or(true, |(_, v)| b.low[t] < v) { newer = Some((t, b.low[t])); }
            let recent = &q.gaps[q.gaps.len().saturating_sub(6)..];
            let step = if recent.len() >= 2 { (recent.iter().sum::<f64>() / recent.len() as f64).clamp(per * (1. - tol), per * (1. + tol)) } else { per };
            let from = newer.map_or(last, |v| v.0) as f64 - t as f64;
            out[2][t] = b.low[last];
            out[3][t] = newer.map_or(NA, |v| v.1);
            out[4][t] = (t - last) as f64;
            out[5][t] = from + per * (1. - tol);
            out[6][t] = from + step;
            out[7][t] = from + per * (1. + tol);
        }
        if t < shift { continue; }
        let (f, c) = (mid[t - shift], b.close[t]);
        out[0][t] = f;
        let (lo, hi) = (b.low[t].min(below), b.high[t].max(above)); // min and max pass over a blank
        let before = if t > shift { b.close[t - 1] - mid[t - 1 - shift] } else { NA };
        if c > f && before <= 0. && lo < f { open = Some((true, 2. * f - lo, lo, t)); }
        else if c < f && before >= 0. && hi > f { open = Some((false, 2. * f - hi, hi, t)); }
        else if let Some((up, target, hold, since)) = open {
            let over = if up { b.high[t] >= target || b.low[t] < hold } else { b.low[t] <= target || b.high[t] > hold };
            if over || t - since > life { open = None; }
        }
        if c < f { below = lo; above = NA; } else if c > f { above = hi; below = NA; }
        out[1][t] = open.map_or(NA, |o| o.1);
    }
    Ok(out)
}

// ---------------------------------------------------------------- M0PB momentum pullback (Marcns_)
const MP: &[ParamSpec] = &[len("length", "RSI length", 6.), real("high_level", "RSI high level", 90., 50., 100., 1.), real("low_level", "RSI low level", 10., 0., 50., 1.),
    int("bars", "RSI extreme within bars", 6., 1., 100.), len("ema", "EMA length", 5.), len("exit_bars", "Exit high / low bars", 12.)];
fn momentum_pullback(b: &Bars, prm: &Params) -> Output {
    let (bars, up, down) = (n(prm, "bars"), p(prm, "high_level"), p(prm, "low_level"));
    let r = super::x_tvc::rsi(&b.close, n(prm, "length"));
    let (el, eh) = (ta::ema(&b.low, n(prm, "ema")), ta::ema(&b.high, n(prm, "ema")));
    let ready = |i: usize| i > 0 && !r[i].is_nan() && !el[i - 1].is_nan();
    let recent = |i: usize| &r[(i + 1).saturating_sub(bars)..=i];
    let long = map(b, |i| if !ready(i) { NA } else { flag(recent(i).iter().any(|x| *x >= up) && b.low[i - 1] > el[i - 1] && b.low[i] <= el[i]) });
    let short = map(b, |i| if !ready(i) { NA } else { flag(recent(i).iter().any(|x| *x <= down) && b.high[i - 1] < eh[i - 1] && b.high[i] >= eh[i]) });
    let k = n(prm, "exit_bars");
    Ok(vec![long, short, el, eh, ta::highest(&b.high, k), ta::lowest(&b.low, k)])
}

// ---------------------------------------------------------------- Close Counter Histogram (dman103)
const GL: &[ParamSpec] = &[int("length", "Look back (one more bar is counted)", 21., 1., 1000.), len("smooth", "EMA length (1 = no smoothing)", 7.)];
fn gain_loss_count(b: &Bars, prm: &Params) -> Output {
    let (back, c) = (n(prm, "length"), &b.close);
    let step = map(b, |i| if i > 0 && c[i] > c[i - 1] { 1. } else { -1. });
    let total = map(b, |i| step[i.saturating_sub(back)..=i].iter().sum());
    Ok(vec![ta::ema(&total, n(prm, "smooth")), total])
}

// ---------------------------------------------------------------- High Low Momentum Histogram (ChaosTrader63)
const HL: &[ParamSpec] = &[len("length", "Length", 20.)];
fn high_low_momentum(b: &Bars, prm: &Params) -> Output {
    let k = n(prm, "length");
    let (hh, ll) = (ta::highest(&b.high, k), ta::lowest(&b.low, k));
    let (mut up, mut down) = (0f64, 0f64);
    Ok(vec![map(b, |i| {
        if hh[i].is_nan() || ll[i].is_nan() { return NA; }
        let (hi, lo) = (b.high[i] >= hh[i], b.low[i] <= ll[i]);
        up = if lo { 0. } else if hi { up + 1. } else { up };
        down = if hi { 0. } else if lo { down - 1. } else { down };
        if up > 0. { up } else { down }
    })])
}

// ---------------------------------------------------------------- MA Trend Score (meterdown)
const MS: &[ParamSpec] = &[len("ma1", "EMA 1 length", 20.), len("ma2", "EMA 2 length", 50.), len("ma3", "EMA 3 length", 100.), len("ma4", "EMA 4 length", 200.)];
fn ma_score(b: &Bars, prm: &Params) -> Output {
    let ma: Vec<Vec<f64>> = ["ma1", "ma2", "ma3", "ma4"].iter().map(|k| ta::ema(&b.close, n(prm, k))).collect();
    Ok(vec![map(b, |i| {
        let v = [b.close[i], ma[0][i], ma[1][i], ma[2][i], ma[3][i]];
        if v.iter().any(|x| x.is_nan()) { return NA; }
        let mut s = 0.;
        for j in 0..5 { for k in j + 1..5 { s += flag(v[j] > v[k]) - flag(v[j] < v[k]); } }
        s
    })])
}

// ---------------------------------------------------------------- Price Strength Index (tkarolak)
const PS: &[ParamSpec] = &[len("quantity", "Number of averages", 400.), len("smooth", "SMA length", 14.)];
fn price_strength(b: &Bars, prm: &Params) -> Output {
    let (q, c) = (n(prm, "quantity"), &b.close);
    let v = b.volume.as_ref().ok_or_else(|| "needs volume".to_string())?;
    let raw = map(b, |i| {
        if i < q { return NA; }
        let (mut value, mut weight, mut above) = (c[i] * v[i], v[i], 0.);
        for k in 1..=q {
            value += c[i - k] * v[i - k];
            weight += v[i - k];
            if weight > 0. && c[i] > value / weight { above += 1.; }
        }
        100. * above / (q as f64 + 1.)
    });
    Ok(vec![ta::sma(&raw, n(prm, "smooth")), raw])
}

pub const DEFS: &[IndicatorDef] = &[
    def("ttm_wave", "TTM Wave (UCSGEARS, community version)", "Momentum", TW, &["a_fast", "a_slow", "b_fast", "b_slow", "c_fast", "c_slow"], PN, NO,
        "Community version, not the official one: TradingView script 'UCS_TTM_Wave A & B & C' by UCSGEARS (a second script by GanymedeNil has the same lengths). John Carter's lengths are not published, so it is not proven that the numbers are the same. line(N) = EMA(close, 8) − EMA(close, N); wave(N) = line(N) − EMA(line(N), N). Wave A: N = 34 and 55. Wave B: 89 and 144. Wave C: wave(233), and line(377) with nothing subtracted. Our choice: every EMA starts from a simple average, so wave C needs about 465 bars. thinkorswim's own TTM_Wave shows other plots (Wave1 and the high and low of the long waves)",
        &[66, 108, 176, 286, 464, 376], false, ttm_wave),
    def("rrg_relative_strength", "RRG-style relative strength (fzn0x, approximation)", "Second instrument", RG, &["ratio", "momentum", "quadrant"], PN, PAIR,
        "Community version, not the official one: open code by fzn0x (GitHub, idx). The JdK formula is not published; the author calls his an open approximation of it, so the numbers will not match StockCharts or Optuma. RS = 100·close/close of the second instrument. ratio = 100 + (RS − its mean)/its standard deviation over length values; momentum = the same for the % change of ratio from one value to the next. Sample deviation, rounded to 2 decimals. quadrant: 1 leading (both ≥ 100), 2 weakening (only ratio ≥ 100), 3 lagging (both < 100), 4 improving (only momentum ≥ 100). Our choices: days one of the two lacks are skipped; ratio is shown before momentum is ready; with weekly = 1 each day uses the past weeks' last closes and today's close for this week, so values move during the week. Blank when nothing changes in the window",
        &[13, 27, 27], true, rrg),
    def("hurst_cycles", "Hurst Cycles (Francesco Guidotti, community version)", "Cycles", HC, &["fld", "target", "trough", "recent_low", "trough_bars", "next_from", "next", "next_to"], PR, NO,
        "Community version, not J. M. Hurst's own rule: TradingView script 'FG Hurst Cycles' by Francesco_Guidotti, who says it is not validated. Daily or weekly bars only, as in the script: weekly bars always use 7 days per bar and start at the 80 day cycle; monthly or longer bars stay blank. P = cycle length in days / days per bar, w = half of P. A low is a cycle low when low minus the average of w bars on each side (in logs) is the lowest of w bars on each side. It is accepted when a low of the next shorter cycle is close, the gap to the last one is P ± tolerance and it falls on the second shorter low since the last one (one shorter low in between); the shortest cycle (10 day, or 80 day on weekly bars) needs only the gap; after a longer gap the count starts again. The script draws the low on its own bar; here it appears only 2w bars later, when it is known. trough = its price, trough_bars = bars since it. recent_low = a newer low that is not confirmed and can still change. next = bars until the expected next low (average of the last 6 gaps), next_from and next_to = its window; below 0 means the time has passed. fld = middle price of P/2 + 1 bars ago; when the close crosses it, target = as far beyond the FLD as price was on the other side, until it is reached, fails or P bars pass. Our choices: gaps are counted in bars, not dates; you set days per bar; one cycle at a time. No trend lines or envelopes",
        &[25, LATE, LATE, LATE, LATE, LATE, LATE, LATE], true, hurst_cycles),
    def("d_momentum_pullback", "D Momentum Pullback (Marcn5_, community version)", "Momentum", MP, &["long", "short", "ema_low", "ema_high", "exit_high", "exit_low"], PR, NO,
        "Community version of a similar name, not the official one: TradingView script 'M0PB (Momentum Pullback)' by Marcns_, made for 1 and 5 minute charts. The real D Momentum Pullback is not published and nothing links the two. long = 1 when RSI(close, 6) was 90 or more on this bar or the 5 before it, the last low was above EMA(low, 5) and this low is on or below it. short = 1 when RSI was 10 or less in the same bars, the last high was below EMA(high, 5) and this high is on or above it. exit_high and exit_low = highest high and lowest low of 12 bars, this one included: the script's targets. Its stop, 2.75·ATR(10) from the entry price, is not here because it needs your entry price",
        &[6, 6, 4, 4, 11, 11], false, momentum_pullback),
    def("gain_loss_count", "Gain Loss Count (dman103, community version)", "Momentum", GL, &["count", "total"], PN, NO,
        "Community version of a similar idea, not the official one: TradingView script 'Close Counter Histogram' by dman103. No platform explains a Gain Loss Count, so nothing proves it is the same. Each bar is +1 when the close is above the last close, else −1 (an equal close and the first bar are −1). total = sum over the look back plus one bar (22 by default, as the script really counts), or over all bars while there are fewer. count = EMA(total, 7), started from a simple average",
        &[6, 0], false, gain_loss_count),
    def("high_low_momentum_index", "High Low Momentum Index (ChaosTrader63, community version)", "Momentum", HL, &["count"], PN, NO,
        "Community version of a similar name, not the official one: TradingView script '[CT] High Low Momentum Histogram' by ChaosTrader63. No source explains a High Low Momentum Index, so nothing proves it is the same. A bar at the highest high of 20 bars (itself included) adds 1 to the up count and clears the down count; a bar at the lowest low takes 1 from the down count and clears the up count; a bar that does both sets 0. Other bars keep the count. Above 0 = new highs since the last new low, below 0 = new lows since the last new high",
        &[19], false, high_low_momentum),
    def("ma_score", "Moving Average Score (meterdown, 4 EMA community version)", "Trend", MS, &["score"], PN, NO,
        "Community version, not an official one: TradingView script 'MA Trend Score' by meterdown. The platform behind 'Moving Average Score' is not known, and other scripts score averages in other ways. The close and its EMAs of 20, 50, 100 and 200 bars are compared in ten pairs: +1 when the first (the close or the shorter EMA) is higher, −1 when lower, 0 when equal. Range −10 to +10. The script's colours: 10 green, 4 to 9 yellow, 0 to 3 orange, below 0 red. Our choices: EMAs only, and blank until all four exist",
        &[199], false, ma_score),
    def("price_strength_index", "Price Strength Index (tkarolak, community version)", "Volume", PS, &["psi", "raw"], PN, VOL,
        "Community version, not an official one: TradingView script 'Price Strength Index + RSI Buy/Sell Zones' by tkarolak, his own idea. No platform explains the name, and another script with it is closed. raw = share (%) of 400 volume weighted averages, over 2 to 401 bars, that the close is above; as in the script the sum is divided by 401, so the highest value is 99.75. psi = simple average of raw over 14 bars. The script's zones: above 90 sell, below 10 buy. Our choices: blank until 401 bars exist (the script shows too low values there), and the script's RSI filter, off by default, is left out",
        &[413, 400], false, price_strength),
];
/// (id, platform names, AmiBroker names): one row per id in DEFS.
pub const SOURCES: &[(&str, &str, &str)] = &[
    ("ttm_wave", "TradingView (community): TTM Wave by UCSGEARS", ""),
    ("rrg_relative_strength", "GitHub (community): RS-Ratio and RS-Momentum by fzn0x", ""),
    ("hurst_cycles", "TradingView (community): FG Hurst Cycles by Francesco_Guidotti", ""),
    ("d_momentum_pullback", "TradingView (community): momentum pullback by Marcn5_", ""),
    ("gain_loss_count", "TradingView (community): Gain Loss Count by dman103", ""),
    ("high_low_momentum_index", "TradingView (community): High Low Momentum Index by ChaosTrader63", ""),
    ("ma_score", "TradingView (community): MA Trend Score by meterdown", ""),
    ("price_strength_index", "TradingView (community): Price Strength Index by tkarolak", ""),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab::testdata::{assert_series, close_eq, closes, cut, from_ohlc, go, walk};
    const N: f64 = NA;

    #[test] fn ttm_wave_subtracts_its_own_average_but_not_on_the_last_line() {
        // EMA(2) of 1, 2, 4 = -, 1.5, 19/6: line = -, 0.5, 5/6; its EMA(2) starts at 2/3
        let o = go("ttm_wave", &closes(&[1., 2., 4.]), &[("fast", 1.), ("a_fast", 2.), ("c_slow", 2.)]);
        assert_series(&o[0], &[N, N, 1. / 6.]);
        assert_series(&o[5], &[N, 0.5, 5. / 6.]);
    }
    #[test] fn rrg_by_hand_skips_missing_days() {
        // two values are always ±1/√2 deviations from their mean
        let mut b = closes(&[1., 2., 9., 1., 2.]);
        b.second = Some(vec![1., 1., N, 1., 1.]);
        let o = go("rrg_relative_strength", &b, &[("length", 2.)]);
        assert_series(&o[0], &[N, 100.71, N, 99.29, 100.71]);
        assert_series(&o[1], &[N, N, N, N, 100.71]);
        assert_series(&o[2], &[N, N, N, N, 1.]);
    }
    #[test] fn rrg_weekly_uses_one_value_per_week() {
        // 2024-01-01 is a Monday: bar 7 is the first of week 2
        let mut b = closes(&[1., 2., 3., 4., 5., 6., 7., 8., 6.]);
        b.second = Some(vec![1.; 9]);
        let o = go("rrg_relative_strength", &b, &[("length", 2.), ("weekly", 1.)]);
        assert_series(&o[0], &[N, N, N, N, N, N, N, 100.71, 99.29]);
    }
    #[test] fn rrg_never_uses_later_bars() {
        let mut b = walk(300, 2, false);
        b.second = Some(walk(300, 3, false).close);
        for weekly in [0., 1.] {
            let full = go("rrg_relative_strength", &b, &[("weekly", weekly)]);
            assert!(!full[2][299].is_nan());
            for k in [1usize, 2, 5, 100, 233] {
                let mut pre = cut(&b, k);
                pre.second = b.second.as_ref().map(|s| s[..k].to_vec());
                let part = go("rrg_relative_strength", &pre, &[("weekly", weekly)]);
                for (x, y) in part.iter().zip(&full) { assert!((0..k).all(|i| close_eq(x[i], y[i]))); }
            }
        }
    }
    #[test] fn hurst_low_shows_only_when_confirmed() {
        // lows of 100 at bars 4, 12, 20 …: w = 4, so the low of bar 12 is known on bar 20 (bar 4 lacks history)
        let c: Vec<f64> = (0..40i32).map(|i| 100. + (i % 8 - 4).abs() as f64).collect();
        let o = go("hurst_cycles", &closes(&c), &[("cycle", 0.), ("days_per_bar", 1.)]);
        assert!(o[2][19].is_nan());
        assert_eq!((o[2][20], o[4][20], o[4][27], o[4][28]), (100., 8., 15., 8.));
        assert_eq!(o[3][20], 100.); // bar 20 itself is the newer, unconfirmed low
        assert!(close_eq(o[6][20], 8.525) && close_eq(o[6][36], 8.)); // from two gaps on, their average
        assert!(close_eq(o[5][20], 8.525 * 0.75) && close_eq(o[7][20], 8.525 * 1.25));
    }
    #[test] fn hurst_reads_the_bar_length_from_the_dates() {
        let days: Vec<String> = (0..28 * 12 * 14).map(|k| format!("{}-{:02}-{:02}", 2010 + k / 336, k / 28 % 12 + 1, k % 28 + 1)).collect();
        let spaced = |step: usize| { let mut b = closes(&(0..150i32).map(|i| 100. + (i % 10 - 5).abs() as f64).collect::<Vec<_>>());
            b.date = days.iter().step_by(step).take(150).cloned().collect(); b };
        let (w, m) = (spaced(7), spaced(28));
        let (auto, set) = (go("hurst_cycles", &w, &[]), go("hurst_cycles", &w, &[("days_per_bar", 7.)]));
        assert!(auto[2].iter().any(|x| !x.is_nan()));
        for k in 0..8 { assert_series(&auto[k], &set[k]); }
        assert!(go("hurst_cycles", &m, &[]).iter().flatten().all(|x| x.is_nan()));
    }
    #[test] fn hurst_longer_cycle_takes_every_second_low() {
        let ring = |i: i32, at: i32, size: i32| { let r = (i - at).rem_euclid(size); r.min(size - r) as f64 };
        let c: Vec<f64> = (0..120i32).map(|i| 100. + ring(i, 4, 8) + 0.5 * ring(i, 12, 16)).collect();
        let o = go("hurst_cycles", &closes(&c), &[("cycle", 1.), ("days_per_bar", 1.)]);
        assert!(o[2][45].is_nan());
        assert_eq!((o[2][46], o[4][46], o[4][61], o[4][62]), (100., 18., 33., 18.)); // lows of bars 28 and 44, 18 bars late
    }
    #[test] fn hurst_fld_target_opens_on_the_cross_and_closes_when_reached() {
        let o = go("hurst_cycles", &closes(&[10., 10., 10., 10., 10., 8., 7., 11., 12., 13.]), &[("cycle", 0.), ("days_per_bar", 1.)]);
        assert_series(&o[0], &[N, N, N, N, N, 10., 10., 10., 10., 10.]);
        assert_series(&o[1], &[N, N, N, N, N, N, N, 13., 13., N]);
    }
    #[test] fn pullback_needs_the_extreme_and_the_touch() {
        // RSI(1): -, 100, 100, 0; EMA(2): -, 10.5, 11.5, 67/6
        let b = closes(&[10., 11., 12., 11.]);
        let run = |bars: f64| go("d_momentum_pullback", &b, &[("length", 1.), ("ema", 2.), ("exit_bars", 2.), ("bars", bars)]);
        let o = run(3.);
        assert_series(&o[0], &[N, N, 0., 1.]);
        assert_series(&o[1], &[N, N, 0., 0.]);
        assert_series(&o[4], &[N, 11., 12., 12.]);
        assert_series(&o[5], &[N, 10., 11., 11.]);
        assert_series(&run(1.)[0], &[N, N, 0., 0.]);
    }
    #[test] fn counts_by_hand() {
        let o = go("gain_loss_count", &closes(&[1., 2., 2., 3., 4.]), &[("length", 1.), ("smooth", 2.)]);
        assert_series(&o[1], &[-1., 0., 0., 0., 2.]);
        assert_series(&o[0], &[N, -0.5, -1. / 6., -1. / 18., 2. - (2. + 1. / 18.) / 3.]);
        let b = from_ohlc(&[(9., 10., 9., 9.), (10., 11., 10., 10.), (11., 12., 11., 11.), (11., 11.5, 10., 11.), (10., 11.6, 9., 10.)]);
        assert_series(&go("high_low_momentum_index", &b, &[("length", 2.)])[0], &[N, 1., 2., -1., 0.]);
    }
    #[test] fn ma_score_counts_ten_pairs() {
        let k = [("ma1", 2.), ("ma2", 3.), ("ma3", 4.), ("ma4", 5.)];
        assert_series(&go("ma_score", &closes(&[1., 2., 3., 4., 5.]), &k)[0], &[N, N, N, N, 10.]);
        assert_series(&go("ma_score", &closes(&[5., 4., 3., 2., 1.]), &k)[0], &[N, N, N, N, -10.]);
        assert_series(&go("ma_score", &closes(&[2.; 5]), &k)[0], &[N, N, N, N, 0.]);
    }
    #[test] fn price_strength_by_hand() {
        // bar 2: 3 is above 8/3 and 9/4; bar 3: 2 is above neither 10/4 nor 12/5; slot 0 never counts
        let mut b = closes(&[1., 2., 3., 2.]);
        b.volume = Some(vec![1., 1., 2., 2.]);
        let o = go("price_strength_index", &b, &[("quantity", 2.), ("smooth", 2.)]);
        assert_series(&o[1], &[N, N, 200. / 3., 0.]);
        assert_series(&o[0], &[N, N, N, 100. / 3.]);
        b.volume = Some(vec![0.; 4]);
        assert_series(&go("price_strength_index", &b, &[("quantity", 2.), ("smooth", 1.)])[1], &[N, N, 0., 0.]);
    }
}
