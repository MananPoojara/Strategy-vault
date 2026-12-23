//! Community versions of indicators whose owners publish no formula (2026-12-23); each definition names its author and says so.
//! Twiggs Trend Index is not here: the only open code with that name (close against its 21-day average) contradicts the owner's description.
use super::bars::Bars;
use super::catalogue::{int, len, n, p, real, IndicatorDef, Needs, Output, ParamSpec, Params, Placement};
use super::ta::{self, NA};

#[allow(clippy::too_many_arguments)]
const fn def(id: &'static str, name: &'static str, category: &'static str, params: &'static [ParamSpec], outputs: &'static [&'static str],
             definition: &'static str, first: &'static [usize], f: fn(&Bars, &Params) -> Output) -> IndicatorDef {
    IndicatorDef { id, name, category, params, outputs, placement: Placement::Pane, needs: Needs::NONE, definition, first, sparse: false, compute: Some(f), note: "" }
}

/// Exponential average started at the first value, blank until n values (pandas ewm, adjust=False, min_periods=n).
fn ew(x: &[f64], n: usize, a: f64) -> Vec<f64> {
    let (mut e, mut k) = (NA, 0);
    x.iter().map(|&v| {
        if v.is_nan() { return NA; }
        e = if e.is_nan() { v } else { e + a * (v - e) };
        k += 1;
        if k >= n { e } else { NA }
    }).collect()
}
fn ema(x: &[f64], n: usize) -> Vec<f64> { ew(x, n, 2. / (n as f64 + 1.)) }
fn wilder(x: &[f64], n: usize) -> Vec<f64> { ew(x, n, 1. / n as f64) }
/// RSI over the given average; 50 when price has not moved at all.
fn rsi(c: &[f64], avg: impl Fn(&[f64]) -> Vec<f64>) -> Vec<f64> {
    let d = ta::change(c, 1);
    let side = |s: f64| avg(&d.iter().map(|&v| if v.is_nan() { NA } else { (s * v).max(0.) }).collect::<Vec<f64>>());
    side(1.).iter().zip(&side(-1.)).map(|(u, l)| if u + l == 0. { 50. } else { 100. * u / (u + l) }).collect()
}
fn macd_hist(c: &[f64], fast: usize, slow: usize, signal: usize) -> Vec<f64> {
    let line: Vec<f64> = ema(c, fast).iter().zip(&ema(c, slow)).map(|(a, b)| a - b).collect();
    line.iter().zip(&ema(&line, signal)).map(|(a, b)| a - b).collect()
}
/// +1 / −1 / 0 vote.
fn vote(up: bool, down: bool) -> f64 { if up { 1. } else if down { -1. } else { 0. } }

fn gonogo_oscillator(b: &Bars, prm: &Params) -> Output {
    let (z, k) = (n(prm, "z_length"), n(prm, "rsi_length"));
    let hist = macd_hist(&b.close, n(prm, "fast"), n(prm, "slow"), n(prm, "signal"));
    let (sd, r) = (ta::stdev(&hist, z), rsi(&b.close, |x| wilder(x, k)));
    let sample = (z as f64 / (z as f64 - 1.)).sqrt();
    Ok(vec![(0..b.len()).map(|i| ((if sd[i] == 0. { 0. } else { hist[i] / (sd[i] * sample) }) + (r[i] - 50.) / 25.).clamp(-6., 6.)).collect()])
}

fn gonogo_trend(b: &Bars, prm: &Params) -> Output {
    let (c, h, l, m) = (&b.close, &b.high, &b.low, b.len());
    let (k, range, floor) = (n(prm, "length"), n(prm, "range_length"), p(prm, "adx_min"));
    let (e1, e2, e3) = (ema(c, n(prm, "fast")), ema(c, n(prm, "mid")), ema(c, n(prm, "slow")));
    let (hist, r) = (macd_hist(c, 12, 26, 9), rsi(c, |x| wilder(x, k)));
    let (mut up, mut dn) = (vec![0.; m], vec![0.; m]);
    for i in 1..m {
        let (u, d) = (h[i] - h[i - 1], l[i - 1] - l[i]);
        if u > d && u > 0. { up[i] = u; }
        if d > u && d > 0. { dn[i] = d; }
    }
    // both DIs share the same ATR, so DX and their order need only the smoothed moves
    let (pd, md) = (wilder(&up, k), wilder(&dn, k));
    let dx: Vec<f64> = pd.iter().zip(&md).map(|(a, b)| if a + b == 0. { 0. } else { 100. * ((a - b).abs() / (a + b)) }).collect();
    let (adx, hi, lo) = (wilder(&dx, k), ta::highest(h, range), ta::lowest(l, range));
    let mut out = vec![vec![NA; m]; 2];
    for i in 0..m {
        if [e1[i], e2[i], e3[i], hist[i], r[i], adx[i], hi[i]].iter().any(|v| v.is_nan()) { continue; }
        let pos = if hi[i] > lo[i] { (c[i] - lo[i]) / (hi[i] - lo[i]) } else { 0.5 };
        let s = vote(e1[i] > e2[i] && e2[i] > e3[i], e1[i] < e2[i] && e2[i] < e3[i])
            + vote(hist[i] > 0., hist[i] < 0.)
            + if adx[i] > floor { vote(pd[i] > md[i], md[i] > pd[i]) } else { 0. }
            + vote(pos >= 2. / 3., pos <= 1. / 3.)
            + vote(r[i] > 50., r[i] < 50.);
        out[0][i] = s;
        out[1][i] = vote(s >= 2., s <= -2.) + vote(s >= 4., s <= -4.);
    }
    Ok(out)
}

fn twiggs_momentum(b: &Bars, prm: &Params) -> Output {
    let k = n(prm, "length");
    let e = ta::ema(&b.close, 2 * k);
    Ok(vec![(0..b.len()).map(|i| if i < k || e[i - k] == 0. { NA } else { 100. * b.close[i] / e[i - k] - 100. }).collect()])
}

fn twiggs_volatility(b: &Bars, prm: &Params) -> Output {
    let atr = ta::rma(&ta::tr(b, true), n(prm, "length"));
    Ok(vec![atr.iter().zip(&b.close).map(|(a, &c)| if c == 0. { NA } else { 100. * a / c }).collect()])
}

fn chande_trend_meter(b: &Bars, prm: &Params) -> Output {
    let (c, h, l, m) = (&b.close, &b.high, &b.low, b.len());
    let (mult, k, ch, sl) = (p(prm, "mult"), n(prm, "rsi_length"), n(prm, "channel_length"), n(prm, "sd_length"));
    let mut s = vec![0f64; m];
    for w in [20, 50, 75, 100] {
        let (ma, sd) = (ta::sma(c, w), ta::stdev(c, w));
        for i in 0..m {
            let pos = |x: f64| ((x - ma[i]) / (2. * mult * sd[i]) + 0.5).clamp(0., 1.);
            s[i] += if sd[i] == 0. { 0. } else { 5. * pos(c[i]) + 2.5 * pos(h[i]) + 2.5 * pos(l[i]) };
        }
    }
    let (sd, r, hi, lo) = (ta::stdev(c, sl), rsi(c, |x| ta::rma(x, k)), ta::highest(h, ch), ta::lowest(l, ch));
    for i in 0..m {
        if i < sl || i < ch { s[i] = NA; continue; }
        let chg = if sd[i] == 0. { 0. } else { (c[i] - c[i - sl]) / (sd[i] * (sl as f64).sqrt()) };
        let (hi, lo) = (hi[i - 1], lo[i - 1]);
        let channel = if c[i] > hi { 20. } else if c[i] < lo { 0. } else if hi > lo { 20. * (c[i] - lo) / (hi - lo) } else { 10. };
        s[i] = (s[i] + ((chg + 1.) * 10.).clamp(0., 20.) + r[i] / 5. + channel).clamp(0., 100.);
    }
    Ok(vec![s])
}


fn atr_extension(b: &Bars, prm: &Params) -> Output {
    let (k, mult) = (n(prm, "ma_length"), p(prm, "mult"));
    let ma = if n(prm, "ma_type") == 1 { ta::ema(&b.close, k) } else { ta::sma(&b.close, k) };
    let atr = ta::rma(&ta::tr(b, true), n(prm, "atr_length"));
    let ratio = |d: f64, a: f64| if a == 0. && !d.is_nan() { 0. } else { d / a };
    let up: Vec<f64> = (0..b.len()).map(|i| ratio(b.low[i] - ma[i], atr[i])).collect();
    let down: Vec<f64> = (0..b.len()).map(|i| ratio(ma[i] - b.high[i], atr[i])).collect();
    let state = up.iter().zip(&down).map(|(u, d)| if u.is_nan() || d.is_nan() { NA } else { vote(*u >= mult, *d >= mult) }).collect();
    Ok(vec![up, down, state])
}

pub const DEFS: &[IndicatorDef] = &[
    def("gonogo_oscillator", "GoNoGo-style oscillator (raghav-rathi, approximation)", "Momentum",
        &[len("fast", "MACD fast length", 12.), len("slow", "MACD slow length", 26.), len("signal", "MACD signal length", 9.), int("z_length", "Standard deviation length", 50., 2., 2000.), len("rsi_length", "RSI length", 14.)], &["osc"],
        "Community version by raghav-rathi (GitHub), not the official GoNoGo Charts formula, which is not published. MACD histogram (12, 26, 9) of the close ÷ its sample standard deviation over 50 bars, plus (RSI 14 − 50) ÷ 25, cut to −6..+6. Above 0 = upward momentum, below 0 = downward. Only the −6..+6 range comes from the owner; the owner also marks heavy volume, this version does not. Averages start at the first value. Our choices: RSI is 50 when price has not moved; the MACD part is 0 when its deviation is 0",
        &[82], gonogo_oscillator),
    def("gonogo_trend", "GoNoGo-style trend score (raghav-rathi, approximation)", "Trend",
        &[len("fast", "Fast EMA length", 9.), len("mid", "Middle EMA length", 21.), len("slow", "Slow EMA length", 50.), len("length", "RSI and ADX length", 14.), real("adx_min", "Lowest ADX that counts", 20., 0., 100., 1.), len("range_length", "High-low range length", 50.)], &["score", "state"],
        "Community version by raghav-rathi (GitHub), not the official GoNoGo Charts formula, which is not published; other community copies use other parts. Score = five votes of +1, 0 or −1: EMA 9 > 21 > 50 (or all reversed); MACD (12, 26, 9) histogram above or below 0; +DI against −DI, only when ADX 14 > 20; close in the top or bottom third of the 50-bar range; RSI 14 above or below 50. State: 2 = strong go (score 4 or 5), 1 = weak go (2 or 3), 0 = neutral, −1 = weak no-go, −2 = strong no-go. Averages start at the first value. Our choices: blank until all five parts have a value; RSI is 50 when price has not moved; DX is 0 when there is no directional move",
        &[49, 49], gonogo_trend),
    def("twiggs_momentum", "Twiggs Momentum (blindfreddy, approximation)", "Momentum", &[int("length", "Length", 50., 2., 1000.)], &["momentum"],
        "Community version by blindfreddy (TradingView, since removed), not the official Colin Twiggs (Incredible Charts) formula, which is not published. 100 × close ÷ (EMA of close over 2 × length, as it was length bars ago) − 100. The script uses length 50 with levels +50 and −50. The owner's default is 21 days with levels near +20 and −20, so set 21 to compare. Our choice: the EMA starts with a simple average, as on TradingView",
        &[149], twiggs_momentum),
    def("twiggs_volatility", "Twiggs Volatility (qingdaofuRyo, approximation)", "Volatility", &[len("length", "Length", 21.)], &["volatility"],
        "Community version by qingdaofuRyo (GitHub, MarketListener), not the official Colin Twiggs (Incredible Charts) formula, which is not published. This is plain ATR percent: 100 × Wilder ATR 21 ÷ close. The ATR starts with the simple average of the first 21 true ranges; the first bar's true range is high − low. The code's author also says it is not the Twiggs formula",
        &[20], twiggs_volatility),
    def("chande_trend_meter", "Chande Trend Meter style (cando13579, community weights)", "Trend",
        &[real("mult", "Bollinger deviations", 2., 0.1, 10., 0.1), len("rsi_length", "RSI length", 14.), len("channel_length", "Channel length", 2.), len("sd_length", "Price change length", 100.)], &["ctm"],
        "Community version by cando13579 (useThinkScript, thinkorswim), not the official StockCharts formula. StockCharts names the parts but not their weights; these weights are the poster's own and will not match StockCharts. Score 0 to 100 = up to 40 points for close (half), high and low (a quarter each) inside the Bollinger Bands of 20, 50, 75 and 100 bars; up to 20 for (1 + 100-bar price change ÷ (standard deviation × √100)) × 10, so no change gives 10; RSI 14 ÷ 5; and up to 20 for the close inside the high-low channel of the previous 2 bars (20 above it, 0 below it). Our choices: population standard deviation; Wilder RSI that starts with a simple average and is 50 when price has not moved",
        &[100], chande_trend_meter),
    def("atr_extension", "ATR Extension (QuantVue, community version)", "Volatility",
        &[len("ma_length", "Average length", 21.), int("ma_type", "Average (1 = EMA, 2 = SMA)", 1., 1., 2.), len("atr_length", "ATR length", 14.), real("mult", "Extended from (ATRs)", 3., 0.1, 50., 0.1)], &["up", "down", "state"],
        "Community version by QuantVue (TradingView). No owner or official formula was found, and other public scripts measure it in other ways. up = (low − EMA 21) ÷ Wilder ATR 14; down = (EMA 21 − high) ÷ ATR. state: 1 = extended up (up is 3 or more), −1 = extended down (down is 3 or more), 0 = neither. Our choices: the script only colours the average, we give the numbers; up and down are 0 when the ATR is 0",
        &[20, 20, 20], atr_extension),
];

pub const SOURCES: &[(&str, &str, &str)] = &[
    ("gonogo_oscillator", "GitHub (community): GoNoGo Oscillator analogue by raghav-rathi", ""),
    ("gonogo_trend", "GitHub (community): GoNoGo Trend reconstruction by raghav-rathi", ""),
    ("twiggs_momentum", "TradingView (community): Twiggs Momentum by blindfreddy", ""),
    ("twiggs_volatility", "GitHub (community): Twiggs Volatility by qingdaofuRyo", ""),
    ("chande_trend_meter", "useThinkScript (community): Chande Trend Meter by cando13579", ""),
    ("atr_extension", "TradingView (community): ATR Extension by QuantVue", ""),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab::catalogue::run;
    use crate::lab::testdata::{assert_series, close_eq, closes, from_ohlc, walk};
    const N: f64 = NA;
    fn go(id: &str, b: &Bars, kv: &[(&str, f64)]) -> Vec<Vec<f64>> {
        run(DEFS.iter().find(|d| d.id == id).unwrap(), b, &kv.iter().map(|(k, v)| (k.to_string(), *v)).collect()).unwrap()
    }

    #[test] fn first_bars_and_short_history() {
        let b = walk(400, 3, false);
        for d in DEFS {
            for (s, f) in go(d.id, &b, &[]).iter().zip(d.first) { assert_eq!(s.iter().position(|v| !v.is_nan()), Some(*f), "{}", d.id); }
            for m in [0, 1, 2, 5] { assert!(go(d.id, &walk(m, 3, false), &[]).iter().all(|s| s.len() == m), "{}", d.id); }
        }
    }
    #[test] fn gonogo_oscillator_adds_the_scaled_histogram_and_rsi() {
        // MACD line 1, 1/3, 1/9 and signal –, 5/9, 7/27: histogram −6/27, −4/27, sample deviation (2/27)/√2; no change on the last bar: RSI 50
        let o = go("gonogo_oscillator", &closes(&[10., 13., 13., 13.]), &[("fast", 1.), ("slow", 2.), ("signal", 2.), ("z_length", 2.), ("rsi_length", 1.)]);
        assert_series(&o[0], &[N, N, N, -2. * 2f64.sqrt()]);
        assert!(close_eq(go("gonogo_oscillator", &closes(&[50.; 90]), &[])[0][89], 0.));
    }
    #[test] fn gonogo_trend_counts_five_votes() {
        let ramp = |s: f64| closes(&(0..60).map(|i| 200. + s * i as f64).collect::<Vec<_>>());
        for s in [1., -1.] {
            let o = go("gonogo_trend", &ramp(s), &[]);
            assert!(o[0][48].is_nan());
            assert_eq!((o[0][49], o[1][49]), (5. * s, 2. * s));
            // without the ADX vote the score is 4, still strong
            assert_eq!(go("gonogo_trend", &ramp(s), &[("adx_min", 100.)])[0][49], 4. * s);
        }
        let flat = go("gonogo_trend", &closes(&[200.; 60]), &[]);
        assert_eq!((flat[0][59], flat[1][59]), (0., 0.));
    }
    #[test] fn twiggs_momentum_uses_the_older_average() {
        // EMA 4 starts at (1+2+3+4)/4 = 2.5 on bar 3; bar 5: 100·6/2.5 − 100
        assert_series(&go("twiggs_momentum", &closes(&[1., 2., 3., 4., 5., 6.]), &[("length", 2.)])[0], &[N, N, N, N, N, 140.]);
    }
    #[test] fn twiggs_volatility_is_atr_percent() {
        // true ranges 2, 3, 1: ATR 2.5, then (2.5 + 1)/2
        let b = from_ohlc(&[(10., 11., 9., 10.), (10., 13., 10., 12.), (12., 12., 11., 11.)]);
        assert_series(&go("twiggs_volatility", &b, &[("length", 2.)])[0], &[N, 250. / 12., 175. / 11.]);
    }
    #[test] fn chande_trend_meter_adds_its_four_parts() {
        // flat: bands 0, change 10, RSI 10, channel 10
        assert!(close_eq(go("chande_trend_meter", &closes(&[7.; 101]), &[])[0][100], 30.));
        // straight rise: band position ½ + (√12/8)·√((n−1)/(n+1)), deviation of 100 closes √(9999/12), RSI 20, channel 20
        let bands: f64 = [20f64, 50., 75., 100.].iter().map(|w| 10. * (0.5 + 12f64.sqrt() / 8. * ((w - 1.) / (w + 1.)).sqrt())).sum();
        let want = bands + 10. * (1. + 10. / (9999f64 / 12.).sqrt()) + 40.;
        let o = go("chande_trend_meter", &closes(&(1..=101).map(f64::from).collect::<Vec<_>>()), &[]);
        assert!(o[0][99].is_nan() && (o[0][100] - want).abs() < 1e-9, "{} {want}", o[0][100]);
    }
    #[test] fn atr_extension_measures_from_low_and_high() {
        // averages 15 and 14.5; true ranges 10 and 12
        let b = from_ohlc(&[(10., 10., 10., 10.), (19., 20., 18., 20.), (9., 10., 8., 9.)]);
        let o = go("atr_extension", &b, &[("ma_length", 2.), ("ma_type", 2.), ("atr_length", 1.), ("mult", 0.25)]);
        assert_series(&o[0], &[N, 0.3, -6.5 / 12.]);
        assert_series(&o[1], &[N, -0.5, 0.375]);
        assert_series(&o[2], &[N, 1., -1.]);
    }
}
