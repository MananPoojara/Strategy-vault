//! "Ranking" and "Drawings" entries that can be computed bar by bar without looking ahead (2026-12-23): ports of open TradingView
//! scripts (author named) and rolling, confirmed versions of tools the source platforms draw from a bar the user clicks.
use super::bars::Bars;
use super::catalogue::{int, n, p, real, IndicatorDef, Needs, Output, ParamSpec, Params, Placement};
use super::ta::{self, NA};

#[allow(clippy::too_many_arguments)]
const fn def(id: &'static str, name: &'static str, category: &'static str, params: &'static [ParamSpec], outputs: &'static [&'static str], placement: Placement,
             needs: Needs, definition: &'static str, first: &'static [usize], sparse: bool, f: fn(&Bars, &Params) -> Output) -> IndicatorDef {
    IndicatorDef { id, name, category, params, outputs, placement, needs, definition, first, sparse, compute: Some(f), note: "" }
}
const PR: Placement = Placement::Price;
const PN: Placement = Placement::Pane;
const NO: Needs = Needs::NONE;
const PAIR: Needs = Needs { second_symbol: true, ..Needs::NONE };

fn at(x: &[f64], i: usize, k: usize) -> f64 { if i >= k { x[i - k] } else { NA } }

// ---------------------------------------------------------------- SCTR score (GodziBear)
fn sctr(b: &Bars, _: &Params) -> Output {
    let c = &b.close;
    let (e200, e50) = (ta::ema(c, 200), ta::ema(c, 50));
    let r = super::x_tvc::rsi(c, 14);
    let roc = |i: usize, k: usize| 100. * (c[i] - at(c, i, k)) / at(c, i, k);
    Ok(vec![(0..b.len()).map(|i| {
        let s = 0.3 * ((c[i] / e200[i] - 1.) * 100. + 50.) + 0.3 * (roc(i, 125) + 50.) + 0.15 * ((c[i] / e50[i] - 1.) * 100. + 50.) + 0.15 * (roc(i, 20) + 50.) + 0.1 * r[i];
        if s.is_nan() { NA } else { s.clamp(0., 99.9) }
    }).collect()])
}

// ---------------------------------------------------------------- Kaufman Stress Indicator (LazyBear)
const LEN60: &[ParamSpec] = &[int("length", "Length", 60., 2., 1000.)];
fn stress_indicator(b: &Bars, prm: &Params) -> Output {
    let len = n(prm, "length");
    let need = || "needs a second instrument".to_string();
    let c2 = b.second.as_ref().ok_or_else(need)?;
    let [h2, l2] = b.second_hl.as_ref().ok_or_else(need)?;
    // TradingView's security() repeats the last value on a date the second symbol lacks
    let carry = |x: &[f64]| { let mut last = NA; x.iter().map(|v| { if !v.is_nan() { last = *v; } last }).collect::<Vec<f64>>() };
    let (c2, h2, l2) = (carry(c2), carry(h2), carry(l2));
    // ta's window extremes restart after a blank; keep only windows with `len` real values
    let full = |x: &[f64], w: Vec<f64>| { let mut k = 0; x.iter().zip(w).map(|(v, e)| { k = if v.is_nan() { 0 } else { k + 1 }; if k >= len { e } else { NA } }).collect::<Vec<f64>>() };
    let (hh, ll, hh2, ll2) = (ta::highest(&b.high, len), ta::lowest(&b.low, len), full(&h2, ta::highest(&h2, len)), full(&l2, ta::lowest(&l2, len)));
    let m = b.len();
    let (mut s1, mut s2) = (vec![NA; m], vec![NA; m]);
    for i in 0..m {
        let (r1, r2) = (hh[i] - ll[i], hh2[i] - ll2[i]);
        if r1.is_nan() || r2.is_nan() { continue; }
        let ok = r1 != 0. && r2 != 0.;
        s1[i] = if ok { 100. * (b.close[i] - ll[i]) / r1 } else { 50. };
        s2[i] = if ok { 100. * (c2[i] - ll2[i]) / r2 } else { 50. };
    }
    let d: Vec<f64> = s1.iter().zip(&s2).map(|(a, b)| a - b).collect();
    let (hd, ld) = (full(&d, ta::highest(&d, len)), full(&d, ta::lowest(&d, len)));
    let sv = (0..m).map(|i| { let r = hd[i] - ld[i]; if r.is_nan() { NA } else if r != 0. { 100. * (d[i] - ld[i]) / r } else { 50. } }).collect();
    Ok(vec![sv, s1, s2])
}

// ---------------------------------------------------------------- Guppy Count Back Line (cheatcountry)
const CBL: &[ParamSpec] = &[int("length", "Look-back length", 21., 1., 200.)];
/// Loop order kept from the script: the counters run on across equal extremes, and the older extreme writes last.
fn countback_line(b: &Bars, prm: &Params) -> Output {
    let len = n(prm, "length");
    let (h, l, c) = (&b.high, &b.low, &b.close);
    let (hh, ll) = (ta::highest(h, len), ta::lowest(l, len));
    let mut line = vec![NA; b.len()];
    for t in 0..b.len() {
        if hh[t].is_nan() { continue; }
        let (mut hc, mut lc, mut v) = (0, 0, c[t]);
        for i in 0..=len {
            if at(l, t, i) == ll[t] { for j in i + 1..=i + len { if at(h, t, j) > at(h, t, i) { lc += 1; } if lc == 2 { if t >= j { v = h[t - j]; } break; } } }
            if at(h, t, i) == hh[t] { for j in i + 1..=i + len { if at(l, t, j) < at(l, t, i) { hc += 1; } if hc == 2 { if t >= j { v = l[t - j]; } break; } } }
        }
        line[t] = v;
    }
    let sig = line.iter().zip(c).map(|(v, c)| if v.is_nan() { NA } else if c > v { 1. } else if c < v { -1. } else { 0. }).collect();
    Ok(vec![line, sig])
}

// ---------------------------------------------------------------- SwamiCharts Stochastic (Ehlers & Way; blackcat1402)
const SWAMI: &[ParamSpec] = &[int("fast", "Fast length", 8., 2., 48.), int("slow", "Slow length", 48., 2., 48.)];
fn swami_stochastics(b: &Bars, prm: &Params) -> Output {
    let (fast, slow) = (n(prm, "fast"), n(prm, "slow"));
    let c = &b.close;
    let m = b.len();
    let (mut num, mut den, mut st) = ([0f64; 49], [0f64; 49], [0f64; 49]);
    let mut out = vec![vec![NA; m]; 3];
    for i in 0..m {
        let (mut hi, mut lo) = (c[i], c[i]);
        let mut sum = 0.;
        for k in 2..=48usize {
            // the window of length k only adds the bar k − 1 back; before the first bar the script reads nz(close) = 0, here nothing
            if i + 1 >= k { hi = hi.max(c[i + 1 - k]); lo = lo.min(c[i + 1 - k]); }
            num[k] = 0.5 * (c[i] - lo) + 0.5 * num[k];
            den[k] = 0.5 * (hi - lo) + 0.5 * den[k];
            if den[k] != 0. { st[k] = 0.2 * num[k] / den[k] + 0.8 * st[k]; }
            sum += st[k];
        }
        if i >= 47 { out[0][i] = 100. * st[fast]; out[1][i] = 100. * st[slow]; out[2][i] = 100. * sum / 47.; }
    }
    Ok(out)
}

// ---------------------------------------------------------------- Fixed Days High/Low Stop (Optuma), rolling
const FD: &[ParamSpec] = &[int("period", "Days", 8., 1., 500.)];
fn fixed_days_hl_stop(b: &Bars, prm: &Params) -> Output {
    let k = n(prm, "period");
    let prev = |x: Vec<f64>| (0..x.len()).map(|i| at(&x, i, 1)).collect::<Vec<f64>>();
    Ok(vec![prev(ta::highest(&b.high, k)), prev(ta::lowest(&b.low, k))])
}

// ---------------------------------------------------------------- Linear regression channel (TradingView built-in), value on every bar
const LRC: &[ParamSpec] = &[int("length", "Length", 100., 3., 5000.), real("upper", "Upper deviation", 2., 0., 20., 0.1), real("lower", "Lower deviation", 2., 0., 20., 0.1)];
fn linreg_channel(b: &Bars, prm: &Params) -> Output {
    let (len, up, dn) = (n(prm, "length"), p(prm, "upper"), p(prm, "lower"));
    let c = &b.close;
    let nf = len as f64;
    let sx = nf * (nf + 1.) / 2.;
    let den = nf * (nf * (nf + 1.) * (2. * nf + 1.) / 6.) - sx * sx;
    let mut out = vec![vec![NA; b.len()]; 4];
    for t in len - 1..b.len() {
        let (mut sy, mut sxy) = (0., 0.);
        for j in 0..len { sy += c[t - j]; sxy += c[t - j] * (j as f64 + 1.); }
        let slope = (nf * sxy - sx * sy) / den; // per bar going back in time
        let end = sy / nf - slope * sx / nf + slope;
        let sse: f64 = (0..len).map(|j| { let e = c[t - j] - (end + slope * j as f64); e * e }).sum();
        let sd = (sse / (nf - 1.)).sqrt();
        out[0][t] = end; out[1][t] = end + up * sd; out[2][t] = end - dn * sd; out[3][t] = -slope;
    }
    Ok(out)
}

// ---------------------------------------------------------------- Peak / Trough / PeakBars / TroughBars (AmiBroker), confirmed pivots only
const PK: &[ParamSpec] = &[real("change", "Change (%)", 5., 0.1, 90., 0.1), int("top", "Which one (1 = latest)", 1., 1., 20.), int("source", "Price (0 close, 1 high/low)", 0., 0., 1.)];
/// (value, bars since) of the latest confirmed pivots. A pivot counts only from the bar where price has moved `change`% away from it.
fn pivots(b: &Bars, prm: &Params, want_peak: bool) -> [Vec<f64>; 2] {
    let (chg, top, hl) = (p(prm, "change") / 100., n(prm, "top"), p(prm, "source") == 1.);
    let (h, l) = if hl { (&b.high, &b.low) } else { (&b.close, &b.close) };
    let mut out = [vec![NA; b.len()], vec![NA; b.len()]];
    let mut found: Vec<usize> = Vec::new();
    let (mut hi, mut lo, mut dir) = (0usize, 0usize, 0i8); // dir: +1 the open leg is up, −1 down, 0 not known yet
    for i in 0..b.len() {
        if dir >= 0 && h[i] > h[hi] { hi = i; }
        if dir <= 0 && l[i] < l[lo] { lo = i; }
        if dir >= 0 && i > hi && l[i] <= h[hi] * (1. - chg) { if want_peak { found.push(hi); } dir = -1; lo = i; }
        else if dir <= 0 && i > lo && h[i] >= l[lo] * (1. + chg) { if !want_peak { found.push(lo); } dir = 1; hi = i; }
        if found.len() >= top { let k = found[found.len() - top]; out[0][i] = if want_peak { h[k] } else { l[k] }; out[1][i] = (i - k) as f64; }
    }
    out
}
fn peak(b: &Bars, prm: &Params) -> Output { let [v, _] = pivots(b, prm, true); Ok(vec![v]) }
fn peak_bars(b: &Bars, prm: &Params) -> Output { let [_, k] = pivots(b, prm, true); Ok(vec![k]) }
fn trough(b: &Bars, prm: &Params) -> Output { let [v, _] = pivots(b, prm, false); Ok(vec![v]) }
fn trough_bars(b: &Bars, prm: &Params) -> Output { let [_, k] = pivots(b, prm, false); Ok(vec![k]) }

pub const DEFS: &[IndicatorDef] = &[
    def("sctr", "SCTR Score (GodziBear)", "Momentum", &[], &["score"], PN, NO,
        "TradingView community script \"SCTR's\" by GodziBear (open source): 30% (distance from EMA 200 in % + 50) + 30% (125-bar change in % + 50) + 15% (distance from EMA 50 + 50) + 15% (20-bar change + 50) + 10% RSI(14), kept within 0..99.9. The script leaves out the ×100 on its EMA 50 part, so its values differ slightly; StockCharts uses the percentage, as here. StockCharts also splits the last 10% between RSI and the PPO slope. This is one stock's own score: StockCharts' published SCTR is the percentile rank of its score inside a peer group, which this does not do; sort a scan by the score to rank stocks",
        &[199], false, sctr),
    def("stress_indicator", "Stress Indicator (Kaufman, LazyBear)", "Momentum", LEN60, &["stress", "stock_stoch", "index_stoch"], PN, PAIR,
        "TradingView community script 'Kaufman Stress Indicator [LazyBear]' (open source; Kaufman, S&C March 2014): stochastic of the instrument and of the second instrument over length bars (each from its own highs and lows), then the stochastic of their difference over the same length; 0..100, guide lines 10 and 90. A date the second instrument lacks repeats its last bar, as TradingView does",
        &[118, 59, 59], false, stress_indicator),
    def("countback_line", "Countback Line (Guppy, cheatcountry)", "Trend", CBL, &["line", "side"], PR, NO,
        "TradingView community script 'Guppy Count Back Line [CC]' (open source): from the lowest low of the look-back, count back to the second bar whose high is above that bar's high: its high is the line; from the highest high, the second bar whose low is below that bar's low: its low is the line; the older of the two extremes decides, and the close is used when no count completes. side = 1 when the close is above the line, −1 below. Automatic version of a tool Guppy anchors by hand. TradingView's default setting ('Allow Repainting' off) shows these values one bar later",
        &[20, 20], false, countback_line),
    def("swami_stochastics", "Swami Stochastics (Ehlers & Way, blackcat1402)", "Momentum", SWAMI, &["fast", "slow", "average"], PN, NO,
        "TradingView community script '[blackcat] L2 Ehlers SwamiCharts Stochastic' (open source), closes only: for every length 2..48, num = 0.5·(C − lowest close) + 0.5·num[1], den = 0.5·(highest close − lowest close) + 0.5·den[1], stochastic = 0.2·num/den + 0.8·stochastic[1]. The chart paints all 47 as a heatmap; here fast and slow are two chosen lengths and average is the mean of all 47, times 100",
        &[47, 47, 47], false, swami_stochastics),
    def("fixed_days_hl_stop", "Fixed Days High/Low Stop", "Trend", FD, &["high_stop", "low_stop"], PR, NO,
        "Optuma Fixed Days High/Low Stop, on every bar instead of from a clicked bar: high_stop = highest high of the previous period bars, low_stop = lowest low of the previous period bars (8 by default), today not included. Source: https://www.optuma.com/kb/optuma/tools/stops/fixed-days-high-stop",
        &[8, 8], false, fixed_days_hl_stop),
    def("linreg_channel", "Linear Regression Channel", "Bands & channels", LRC, &["middle", "upper", "lower", "slope"], PR, NO,
        "TradingView built-in Linear regression channel (length 100, deviations 2): least-squares line through the last length closes, middle = its value on the current bar, upper/lower = middle ± deviation·√(Σ residual²/(length − 1)). TradingView draws it once, for the last bar; here every bar has the channel it would have drawn that day, so nothing looks ahead. slope = price change per bar",
        &[99, 99, 99, 99], false, linreg_channel),
    def("peak", "Peak (confirmed)", "Trend", PK, &["peak"], PR, NO, 
        "AmiBroker Peak/Trough/PeakBars/TroughBars rebuilt without look-ahead: AmiBroker marks a zig-zag turning point on its own bar, days before anyone could know it. Here a peak (trough) appears only on the bar where price has fallen (risen) change % from it, so rules and backtests never see the future; on closes the values equal AmiBroker's, only later; with source = 1 peaks are taken from highs and confirmed by lows (troughs the other way round), which AmiBroker does not do. Value: the price of the top-th latest confirmed peak", &[usize::MAX], true, peak),
    def("trough", "Trough (confirmed)", "Trend", PK, &["trough"], PR, NO, 
        "AmiBroker Peak/Trough/PeakBars/TroughBars rebuilt without look-ahead: AmiBroker marks a zig-zag turning point on its own bar, days before anyone could know it. Here a peak (trough) appears only on the bar where price has fallen (risen) change % from it, so rules and backtests never see the future; on closes the values equal AmiBroker's, only later; with source = 1 peaks are taken from highs and confirmed by lows (troughs the other way round), which AmiBroker does not do. Value: the price of the top-th latest confirmed trough", &[usize::MAX], true, trough),
    def("peak_bars", "PeakBars (confirmed)", "Trend", PK, &["bars"], PN, NO, 
        "AmiBroker Peak/Trough/PeakBars/TroughBars rebuilt without look-ahead: AmiBroker marks a zig-zag turning point on its own bar, days before anyone could know it. Here a peak (trough) appears only on the bar where price has fallen (risen) change % from it, so rules and backtests never see the future; on closes the values equal AmiBroker's, only later; with source = 1 peaks are taken from highs and confirmed by lows (troughs the other way round), which AmiBroker does not do. Value: bars since that peak's own bar", &[usize::MAX], true, peak_bars),
    def("trough_bars", "TroughBars (confirmed)", "Trend", PK, &["bars"], PN, NO, 
        "AmiBroker Peak/Trough/PeakBars/TroughBars rebuilt without look-ahead: AmiBroker marks a zig-zag turning point on its own bar, days before anyone could know it. Here a peak (trough) appears only on the bar where price has fallen (risen) change % from it, so rules and backtests never see the future; on closes the values equal AmiBroker's, only later; with source = 1 peaks are taken from highs and confirmed by lows (troughs the other way round), which AmiBroker does not do. Value: bars since that trough's own bar", &[usize::MAX], true, trough_bars),
];
/// peak, trough, peak_bars, trough_bars and linreg_channel keep their rows in sources.rs (base list).
pub const SOURCES: &[(&str, &str, &str)] = &[
    ("sctr", "StockCharts: SCTR", ""),
    ("stress_indicator", "thinkorswim: StressIndicator", ""),
    ("countback_line", "Optuma: Countback Line", ""),
    ("fixed_days_hl_stop", "Optuma: Fixed Days High Stop / Fixed Days Low Stop", ""),
    ("swami_stochastics", "MotiveWave: Swami Stochastics", ""),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab::catalogue::{get, run};
    use crate::lab::testdata::{assert_series, close_eq, closes, go};
    #[test] fn a_peak_shows_only_once_price_has_left_it() {
        // 100 → 110 → 104 (−5.45%) confirms the peak 110 one bar later; 104 → 100 → 106 (+6%) confirms the trough 100
        let b = closes(&[100., 110., 104., 100., 106., 107.]);
        assert_series(&go("peak", &b, &[])[0], &[NA, NA, 110., 110., 110., 110.]);
        assert_series(&go("peak_bars", &b, &[])[0], &[NA, NA, 1., 2., 3., 4.]);
        // the first leg's own start (100) is a trough once price is 5% above it
        assert_series(&go("trough", &b, &[])[0], &[NA, 100., 100., 100., 100., 100.]);
        assert_series(&go("trough_bars", &b, &[])[0], &[NA, 1., 2., 3., 1., 2.]);
    }
    #[test] fn fixed_days_stop_leaves_today_out() {
        let o = go("fixed_days_hl_stop", &closes(&[1., 5., 3., 9.]), &[("period", 2.)]);
        assert_series(&o[0], &[NA, NA, 5., 5.]); assert_series(&o[1], &[NA, NA, 1., 3.]);
    }
    #[test] fn channel_of_a_straight_line_has_no_width() {
        let o = go("linreg_channel", &closes(&[1., 2., 3., 4.]), &[("length", 3.)]);
        assert_series(&o[0], &[NA, NA, 3., 4.]); assert_series(&o[1], &[NA, NA, 3., 4.]); assert_series(&o[3], &[NA, NA, 1., 1.]);
        // 1, 2, 4: slope 1.5, end 23/6; residuals 1/6, −1/3, 1/6 → sse 1/6, sd = √(1/12)
        let o = go("linreg_channel", &closes(&[1., 2., 4.]), &[("length", 3.)]);
        close_eq(o[0][2], 23. / 6.); close_eq(o[1][2], 23. / 6. + 2. * (1f64 / 12.).sqrt());
    }
    #[test] fn countback_line_takes_the_second_higher_high() {
        // lowest low is today; going back the highs above it are 2 then 3 → the line is 3 (the highest high has too few bars behind it)
        assert_series(&go("countback_line", &closes(&[4., 3., 2., 1.]), &[("length", 4.)])[0][3..], &[3.]);
    }
    #[test] fn stress_reads_the_second_instruments_range() {
        let mut b = closes(&[1., 2., 3., 2.]);
        let id = get("stress_indicator").unwrap();
        assert!(run(&id, &b, &Params::new()).is_err());
        b.second = Some(vec![5., 5., 6., 8.]); b.second_hl = Some([vec![6., 6., 7., 8.], vec![4., 4., 5., 6.]]);
        let o = run(&id, &b, &[("length".to_string(), 2.)].into_iter().collect()).unwrap();
        // stock 100, 100, 0; index (5−4)/2, (6−4)/3, (8−5)/3 → 50, 66.67, 100; differences 50, 33.33, −100 → 0, 0
        assert_series(&o[1], &[NA, 100., 100., 0.]); assert_series(&o[2], &[NA, 50., 200. / 3., 100.]); assert_series(&o[0], &[NA, NA, 0., 0.]);
    }
}
