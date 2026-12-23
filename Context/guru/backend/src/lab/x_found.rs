//! Indicators listed as "formula not published" until a rule was found on 2026-12-23: the owner's own page or code, or an open
//! copy checked against the owner's published numbers. The source and every choice of ours are in each definition.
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

fn vol(b: &Bars) -> Result<&Vec<f64>, String> { b.volume.as_ref().ok_or_else(|| "needs volume".to_string()) }
/// EMA started at the first value (TradeStation, thinkorswim).
fn ema1(x: &[f64], n: usize) -> Vec<f64> {
    let (a, mut e) = (2. / (n as f64 + 1.), NA);
    x.iter().map(|&v| if v.is_nan() { NA } else { e = if e.is_nan() { v } else { e + a * (v - e) }; e }).collect()
}
fn blank_before(mut x: Vec<f64>, first: usize) -> Vec<f64> { for v in x.iter_mut().take(first) { *v = NA; } x }
fn map(b: &Bars, f: impl FnMut(usize) -> f64) -> Vec<f64> { (0..b.len()).map(f).collect() }
/// First bar on or after a YYYYMMDD date.
fn start(b: &Bars, prm: &Params) -> usize {
    let d = n(prm, "start_date");
    b.date.iter().position(|x| x.get(..10).and_then(|x| x.replace('-', "").parse::<usize>().ok()).is_some_and(|x| x >= d)).unwrap_or(b.len())
}
const START: ParamSpec = int("start_date", "Start date (YYYYMMDD)", 20000101., 19000101., 21001231.);

// ---------------------------------------------------------------- SwamiCharts rows (Ehlers & Way)
fn swami_convolution(b: &Bars, prm: &Params) -> Output {
    let (row, c, m) = (n(prm, "length"), &b.close, b.len());
    let w = (1.414f64 * 360. / 80.).to_radians();
    let a = (w.cos() + w.sin() - 1.) / w.cos();
    let a1 = (-1.414 * 3.14159 / 40f64).exp();
    let (c2, c3) = (2. * a1 * (1.414f64 * 180. / 40.).to_radians().cos(), -a1 * a1);
    let (mut hp, mut f) = (vec![0.; m], vec![0.; m]);
    let mut out = vec![vec![NA; m]; 3];
    let mut corr = [0f64; 49];
    for i in 0..m {
        if i >= 2 { hp[i] = (1. - a / 2.).powi(2) * (c[i] - 2. * c[i - 1] + c[i - 2]) + 2. * (1. - a) * hp[i - 1] - (1. - a).powi(2) * hp[i - 2]; }
        let at = |x: &[f64], k: usize| if i >= k { x[i - k] } else { 0. };
        f[i] = (1. - c2 - c3) * (hp[i] + at(&hp, 1)) / 2. + c2 * at(&f, 1) + c3 * at(&f, 2);
        let x: Vec<f64> = (0..48).map(|k| at(&f, k)).collect();
        let (mut s, mut ss, mut total) = (0., 0., 0.);
        for k in 1..=48 {
            s += x[k - 1];
            ss += x[k - 1] * x[k - 1];
            let nk = k as f64;
            let d = nk * ss - s * s; // the window against its own reverse: both sums are the same
            if d > 0. { corr[k] = (nk * (0..k).map(|j| x[j] * x[k - 1 - j]).sum::<f64>() - s * s) / d; }
            let e = (3. * corr[k]).exp();
            let conv = (1. + (e - 1.) / (e + 1.)) / 2.;
            if k >= 3 { total += conv; }
            if k == row && i >= 127 { out[0][i] = conv; out[1][i] = if at(&f, k / 2) < f[i] { 1. } else { -1. }; }
        }
        if i >= 127 { out[2][i] = total / 46.; }
    }
    Ok(out)
}
/// Ehlers' bandpass at period `per` (degrees), 0 on the first two bars.
fn bandpass(x: &[f64], per: usize, delta: f64) -> Vec<f64> {
    let q = per as f64;
    let (beta, gamma) = ((360. / q).to_radians().cos(), 1. / (720. * delta / q).to_radians().cos());
    let alpha = gamma - (gamma * gamma - 1.).sqrt();
    let mut bp = vec![0.; x.len()];
    for i in 2..x.len() { bp[i] = 0.5 * (1. - alpha) * (x[i] - x[i - 2]) + beta * (1. + alpha) * bp[i - 1] - alpha * bp[i - 2]; }
    bp
}
/// The chosen row and the mean of every row that has a value, from bar `first` on.
fn rows(m: usize, all: std::ops::RangeInclusive<usize>, pick: usize, first: usize, f: impl Fn(usize) -> Vec<f64>) -> Output {
    let (mut sum, mut cnt, mut one) = (vec![0.; m], vec![0.; m], Vec::new());
    for q in all {
        let v = f(q);
        for i in 0..m { if !v[i].is_nan() { sum[i] += v[i]; cnt[i] += 1.; } }
        if q == pick { one = v; }
    }
    let avg = sum.iter().zip(&cnt).map(|(s, c)| if *c > 0. { s / c } else { NA }).collect();
    Ok(vec![blank_before(one, first), blank_before(avg, first)])
}
fn swami_market_mode(b: &Bars, prm: &Params) -> Output {
    let x = map(b, |i| (b.high[i] + b.low[i]) / 2.);
    rows(b.len(), 12..=48, n(prm, "period"), 119, |q| {
        let bp = bandpass(&x, q, 0.5);
        let (mut pk, mut vl) = (0., 0.);
        let (mut peak, mut valley) = (vec![0.; bp.len()], vec![0.; bp.len()]);
        for i in 0..bp.len() {
            if i >= 2 {
                if bp[i - 1] > bp[i] && bp[i - 1] > bp[i - 2] { pk = bp[i - 1]; }
                if bp[i - 1] < bp[i] && bp[i - 1] < bp[i - 2] { vl = bp[i - 1]; }
            }
            peak[i] = pk;
            valley[i] = vl;
        }
        let l = q * 5 / 2;
        let (mean, pa, va) = (ta::sma(&bp, 2 * q), ta::sma(&peak, l), ta::sma(&valley, l));
        (0..bp.len()).map(|i| { let amp = pa[i] - va[i]; if amp == 0. { 0. } else { let r = mean[i] / (0.1 * amp); if r.is_nan() { NA } else { r.clamp(-1., 1.) } } }).collect()
    })
}
fn swami_swing_wave(b: &Bars, prm: &Params) -> Output {
    rows(b.len(), 8..=40, n(prm, "period"), 40, |q| {
        let bp = bandpass(&b.close, q, 0.1);
        let (h, l) = (ta::highest(&bp, q), ta::lowest(&bp, q));
        (0..bp.len()).map(|i| if h[i] - l[i] > 1e-12 { 100. * (bp[i] - l[i]) / (h[i] - l[i]) } else { NA }).collect()
    })
}

// ---------------------------------------------------------------- momentum
fn regression_divergence(b: &Bars, prm: &Params) -> Output {
    let c2 = b.second.as_ref().ok_or_else(|| "needs a second instrument".to_string())?;
    let (roc, reg, mom) = (n(prm, "roc"), n(prm, "regression"), n(prm, "momentum"));
    let on: Vec<usize> = (0..b.len()).filter(|&i| !c2[i].is_nan()).collect(); // only dates both instruments share
    let rate = |x: &[f64]| -> Vec<f64> { (roc..on.len()).map(|j| (x[on[j]] / x[on[j - roc]] - 1.) * 100.).collect() };
    let (y, x) = (rate(&b.close), rate(c2));
    let (sx, sy, mx, my) = (ta::stdev(&x, reg), ta::stdev(&y, reg), ta::sma(&x, reg), ta::sma(&y, reg));
    let (mut r, mut div) = (0., Vec::new());
    for i in (reg - 1)..x.len() {
        if sx[i] > 0. && sy[i] > 0. { r = (i + 1 - reg..=i).map(|k| (x[k] - mx[i]) * (y[k] - my[i])).sum::<f64>() / reg as f64 / (sx[i] * sy[i]); }
        let slope = r * sy[i] / (sx[i] + 0.001);
        div.push(slope * x[i] + my[i] - slope * mx[i] - y[i]);
    }
    let (h, l) = (ta::highest(&div, mom), ta::lowest(&div, mom));
    let up = ta::sma(&div.iter().zip(&l).map(|(d, l)| d - l).collect::<Vec<_>>(), 2);
    let width = ta::sma(&h.iter().zip(&l).map(|(h, l)| h - l).collect::<Vec<_>>(), 2);
    let mut out = vec![NA; b.len()];
    for j in 0..div.len() { out[on[roc + reg - 1 + j]] = 100. * up[j] / (width[j] + 0.01); }
    Ok(vec![out])
}
/// 100 × (close − lowest low) ÷ (highest high − lowest low).
fn raw_k(b: &Bars, len: usize) -> Vec<f64> {
    let (h, l) = (ta::highest(&b.high, len), ta::lowest(&b.low, len));
    map(b, |i| if h[i] > l[i] { 100. * (b.close[i] - l[i]) / (h[i] - l[i]) } else { NA })
}
fn market_forecast(b: &Bars, _: &Params) -> Output {
    let (h4, l4) = (ta::highest(&b.high, 4), ta::lowest(&b.low, 4));
    let mom = map(b, |i| if h4[i] > l4[i] { 100. * (b.close[i] - b.low[i].min(b.low[i - 1])) / (h4[i] - l4[i]) } else { NA });
    Ok(vec![mom, ta::sma(&raw_k(b, 3), 2), ta::sma(&raw_k(b, 31), 5)])
}
const TURBO: &[ParamSpec] = &[len("k", "%K length", 20.), len("d", "%D length", 20.), int("regress", "Regression length", 10., 2., 200.), int("turbo", "Turbo (bars ahead)", 2., -200., 200.)];
fn turbo_stochastic(b: &Bars, prm: &Params) -> Output {
    let (k, d, nr) = (n(prm, "k"), n(prm, "d"), n(prm, "regress"));
    let turbo = p(prm, "turbo").clamp(-(nr as f64), nr as f64);
    let line = |s: &[f64]| -> Vec<f64> {
        let mut out = vec![NA; s.len()];
        for i in nr - 1..s.len() {
            let w = &s[i + 1 - nr..=i];
            if w.iter().any(|v| v.is_nan()) { continue; }
            // as in the source: a value of 0 is skipped and x does not advance, n stays the full length
            let (mut x, mut sx, mut sy, mut sxy, mut sxx) = (0., 0., 0., 0., 0.);
            for v in w.iter().filter(|v| **v != 0.) { sx += x; sy += v; sxy += x * v; sxx += x * x; x += 1.; }
            let nf = nr as f64;
            let q = nf * sxx - sx * sx;
            let slope = if q != 0. { (nf * sxy - sx * sy) / q } else { 0. };
            out[i] = (sy - slope * sx) / nf + slope * (nf + turbo);
        }
        out
    };
    let raw = raw_k(b, k);
    let avg = ta::sma(&raw, k);
    let slow = ta::sma(&avg, d);
    Ok(vec![line(&raw), line(&avg), line(&avg), line(&slow)])
}
const FSR: &[ParamSpec] = &[len("momentum", "Momentum", 3.), len("average", "FSK average (weighted)", 6.), len("rsi", "RSI length", 9.), len("signal", "Signal (weighted)", 6.)];
fn fast_slow_rsi(b: &Bars, prm: &Params) -> Output {
    let (m, avg, r) = (n(prm, "momentum"), n(prm, "average"), n(prm, "rsi"));
    let mom = ta::change(&b.close, m);
    let mut f = 0.;
    let fsk = map(b, |i| if i <= m { NA } else { f = 0.03 * (mom[i] - mom[i - 1]) + 0.97 * f; f });
    let v4 = ta::wma(&fsk, avg);
    let from = m + avg + 1;
    let side = |s: f64| ta::ema(&map(b, |i| if i < from { NA } else { (s * (b.close[i] - b.close[i - 1])).max(0.) }), r);
    let (up, dn) = (side(1.), side(-1.));
    let x = map(b, |i| if up[i].is_nan() { NA } else { 10000. * v4[i] + if dn[i] == 0. { 100. } else { 100. - 100. / (1. + up[i] / dn[i]) } });
    let sig = ta::wma(&x, n(prm, "signal"));
    Ok(vec![x, sig])
}
fn move_tracker(b: &Bars, _: &Params) -> Output { let m = ta::change(&b.close, 1); let s = ta::change(&m, 1); Ok(vec![m, s]) }
const PCO: &[ParamSpec] = &[len("length", "Average length", 22.), len("atr", "ATR length", 22.)];
fn price_cycle_oscillator(b: &Bars, prm: &Params) -> Output {
    let (a, t) = (ta::sma(&map(b, |i| b.close[i] - b.low[i]), n(prm, "length")), ta::sma(&ta::tr(b, false), n(prm, "atr")));
    Ok(vec![map(b, |i| if t[i] > 0. { 100. * a[i] / t[i] } else { NA })])
}
fn support_resistance_oscillator(b: &Bars, _: &Params) -> Output {
    Ok(vec![map(b, |i| {
        if i == 0 { return NA; }
        let t = b.high[i].max(b.close[i - 1]) - b.low[i].min(b.close[i - 1]);
        if t == 0. { 0. } else { (b.high[i] - b.open[i] + b.close[i] - b.low[i]) / (2. * t) }
    })])
}

// ---------------------------------------------------------------- volume
fn spectrum_bars(b: &Bars, prm: &Params) -> Output {
    let k = n(prm, "length");
    let v = vol(b)?;
    Ok(vec![map(b, |i| if i < k || v[i].is_nan() || v[i - k].is_nan() { NA } else {
        match (b.close[i] > b.close[i - k], v[i] > v[i - k]) { (true, true) => 1., (true, false) => 2., (false, true) => 3., _ => 4. }
    })])
}
const AFI: &[ParamSpec] = &[len("length", "Length", 14.), int("rule", "Rule (0 as StockSharp's code runs, 1 previous close on every bar)", 0., 0., 1.)];
fn approval_flow_index(b: &Bars, prm: &Params) -> Output {
    let (len, frozen) = (n(prm, "length"), p(prm, "rule") == 0.);
    let vols = vol(b)?;
    let (mut up, mut dn, mut prev, mut seen) = (0., 0., NA, 0); // seen = bars with volume so far
    Ok(vec![map(b, |i| {
        let (c, v) = (b.close[i], vols[i]);
        if v.is_nan() { return NA; }
        if c > prev { up += v } else if c < prev { dn += v }
        if seen < len || !frozen { prev = c; }
        seen += 1;
        if seen > len && up + dn > 0. { 100. * (up - dn) / (up + dn) } else { NA }
    })])
}
const RCM: &[ParamSpec] = &[int("mode", "Bars (1 dollar volume, 2 volume)", 1., 1., 2.), len("length", "Average length", 14.)];
fn relative_conviction_momentum(b: &Bars, prm: &Params) -> Output {
    let v = vol(b)?;
    let x = map(b, |i| v[i] * if p(prm, "mode") == 1. { (b.high[i] + b.low[i] + b.open[i] + b.close[i]) / 4. } else { 1. });
    let avg = ema1(&x, n(prm, "length"));
    Ok(vec![x, avg, map(b, |i| if i == 0 { NA } else { 100. * (b.close[i] / b.close[i - 1] - 1.) })])
}

// ---------------------------------------------------------------- trend and price levels
fn weakness_in_strong_trend(b: &Bars, prm: &Params) -> Output {
    let (c, avg) = (&b.close, ema1(&b.close, n(prm, "length")));
    let (mut dn, mut up) = (0, 0);
    let sig = map(b, |i| {
        if i == 0 { return 0.; }
        dn = if c[i] <= c[i - 1] { dn + 1 } else { 0 };
        up = if c[i] >= c[i - 1] { up + 1 } else { 0 };
        let grade = |k: i32| if k >= 4 { 2. } else if k == 3 { 1. } else { 0. };
        if avg[i] > avg[i - 1] { grade(dn) } else if avg[i] < avg[i - 1] { -grade(up) } else { 0. }
    });
    Ok(vec![blank_before(sig, 60), blank_before(avg, 60)])
}
fn hurst_inverse_ma(b: &Bars, prm: &Params) -> Output {
    let h = n(prm, "bars") / 2;
    let s = ta::sma(&b.close, 2 * h + 1);
    Ok(vec![map(b, |i| if i < h { NA } else { (b.high[i - h] + b.low[i - h]) / 2. - s[i] })])
}
fn rob_booker_missed_pivots(b: &Bars, prm: &Params) -> Output {
    let tf = [Tf::D, Tf::W, Tf::M][n(prm, "period")];
    let (mut open, mut pending, mut touched): (Vec<f64>, f64, bool) = (Vec::new(), NA, false);
    let (mut at, mut hi, mut lo) = (None, NA, NA);
    let mut out = vec![vec![NA; b.len()]; 3];
    for i in 0..b.len() {
        let (h, l, c, k) = (b.high[i], b.low[i], b.close[i], Some(key(&b.date[i], tf)));
        if k != at {
            if at.is_some() {
                if !touched && !pending.is_nan() { open.push(pending); }
                pending = (hi + lo + b.close[i - 1]) / 3.;
                touched = false;
            }
            (at, hi, lo) = (k, h, l);
        } else { hi = hi.max(h); lo = lo.min(l); }
        touched |= l <= pending && pending <= h;
        open.retain(|x| !(l <= *x && *x <= h));
        if pending.is_nan() { continue; }
        out[0][i] = open.iter().copied().filter(|x| *x > c).reduce(f64::min).unwrap_or(NA);
        out[1][i] = open.iter().copied().filter(|x| *x < c).reduce(f64::max).unwrap_or(NA);
        out[2][i] = open.len() as f64;
    }
    Ok(out)
}
const XOZ: &[ParamSpec] = &[int("columns", "Columns", 20., 1., 200.), int("mode", "Box size (0 ATR, 1 fixed points, 2 % of close)", 2., 0., 2.), len("length", "ATR length (mode 0)", 14.),
    real("box", "Box size (points, mode 1)", 1., 0.0001, 1e9, 0.0001), real("percent", "Box size (%, mode 2)", 1., 0.001, 100., 0.001),
    int("reversal", "Reversal (boxes)", 3., 1., 5.), int("source", "Price (0 close, 1 high/low)", 0., 0., 1.)];
fn xo_zone(b: &Bars, prm: &Params) -> Output {
    let mut q = prm.clone();
    q.insert("step_back".into(), 0.);
    let (o, cols) = (super::x_timeless::pnf(b, &q)?, n(prm, "columns"));
    let mut col: Vec<(f64, f64)> = Vec::new(); // (direction, boxes) of every column, the unfinished one last
    let mut out = vec![vec![NA; b.len()]; 3];
    for i in 0..b.len() {
        if o[0][i].is_nan() { continue; }
        if o[4][i] == 1. || col.is_empty() { col.push((0., 0.)); }
        *col.last_mut().unwrap() = (o[0][i], o[3][i]);
        if col.len() < cols { continue; }
        let t = |s: f64| col[col.len() - cols..].iter().filter(|c| c.0 == s).map(|c| c.1).sum::<f64>();
        let (x, y) = (t(1.), t(-1.));
        out[0][i] = x - y;
        out[1][i] = x;
        out[2][i] = y;
    }
    Ok(out)
}
const VPT: &[ParamSpec] = &[len("length", "Average of the high", 13.), len("atr", "ATR length", 10.), real("mult", "ATR multiplier", 2., 0., 20., 0.1)];
fn volatility_profit_taker(b: &Bars, prm: &Params) -> Output {
    let (e, a, m) = (ta::ema(&b.high, n(prm, "length")), ta::rma(&ta::tr(b, true), n(prm, "atr")), p(prm, "mult"));
    Ok(vec![map(b, |i| e[i] + m * a[i])])
}
const PTR: &[ParamSpec] = &[len("length", "Maximum period", 20.), real("percent", "Percent", 15., 0.1, 90., 0.1)];
fn percentage_trend(b: &Bars, prm: &Params) -> Output {
    let (c, max, k) = (&b.close, n(prm, "length"), p(prm, "percent") / 100.);
    let (mut t, mut q) = (NA, 0);
    Ok(vec![map(b, |i| {
        if i == 0 { t = c[0]; return t; }
        let w = |q: usize| &c[i.saturating_sub(q)..=i];
        let (hi, lo) = (|q: usize| w(q).iter().copied().fold(f64::MIN, f64::max) * (1. - k), |q: usize| w(q).iter().copied().fold(f64::MAX, f64::min) * (1. + k));
        if (c[i - 1] <= t && c[i] > t) || (c[i - 1] >= t && c[i] < t) { q = 0; }
        let grow = q < max;
        if c[i] > t { if grow { q += 1; } t = hi(if grow { q } else { max }); }
        if c[i] <= t { if grow { q += 1; } t = lo(if grow { q } else { max }); }
        t
    })])
}
const CUP: &[ParamSpec] = &[int("min", "Shortest pattern (bars)", 20., 5., 500.), int("max", "Longest pattern (bars)", 252., 20., 1000.), real("factor", "Fall factor (start price ÷ today's)", 2., 1.05, 10., 0.05)];
fn chart_semi_cup(b: &Bars, prm: &Params) -> Output {
    let (c, factor) = (&b.close, p(prm, "factor"));
    let lp: Vec<f64> = c.iter().map(|x| x.ln()).collect();
    let mut out = vec![vec![0.; b.len()]; 2];
    for i in 0..b.len() {
        let Some(off) = (n(prm, "min")..=n(prm, "max").min(i)).find(|k| c[i - k] > c[i] * factor) else { continue };
        if i < off + 1 { continue; }
        let x = |k: usize| lp[i - k];
        let (hi, lo) = (x(off), (0..=off).map(x).fold(f64::MAX, f64::min));
        let (b2, b3) = ((0.6 * off as f64).round() as usize, (0.4 * off as f64).round() as usize);
        let dx = |r: std::ops::RangeInclusive<usize>| {
            let (u, d) = r.fold((0., 0.), |(u, d), k| { let m = x(k) - x(k + 1); (u + m.max(0.), d + (-m).max(0.)) });
            f64::abs(u - d) / (u + d + 1e-9) * 100.
        };
        let top = |r: std::ops::RangeInclusive<usize>| r.map(x).fold(f64::MIN, f64::max);
        if dx(b2 + 1..=off) > 25. && dx(0..=b2) < 25. && top(b3 + 1..=b2) < 0.4 * lo + 0.6 * hi && top(0..=b3) < 0.6 * lo + 0.4 * hi {
            out[0][i] = 1.;
            out[1][i] = off as f64 + 1.;
        }
    }
    Ok(out)
}
const ERM: &[ParamSpec] = &[START, int("first_wave", "First wave (bars)", 10., 1., 1000.), int("second_wave", "Second wave (bars)", 10., 1., 1000.)];
fn ermanometry(b: &Bars, prm: &Params) -> Output {
    let (s, de, ef) = (start(b, prm), p(prm, "first_wave"), p(prm, "second_wave"));
    let r = ef / de;
    let w = |k: i32| (de * r.powi(k) + 0.5).floor();
    let (ab, bc, cd, fg, gh, hi, ij) = (w(-3), w(-2), w(-1), w(2), w(3), w(4), w(5));
    let dia = |x: f64, y: f64| ((x * x + y * y).sqrt() + 0.5).floor();
    let (ce, eg, fh) = (dia(cd, de), dia(ef, fg), dia(fg, gh));
    let erman = [fh, gh, hi, ij, cd + de + ef, gh + hi + ij, cd + de + ef + fg + gh + hi, ef + fg + gh, cd + de + ef + fg + gh, ab + cd + ef + gh + ij];
    let coles = [fh + fg + gh, ab + bc + cd + de, ab + bc + cd + de + gh, fg + gh, gh + hi, fg + bc + cd, fg + bc + cd + de, bc + cd, bc + de, ce + cd + de, eg + ef + fg];
    Ok(vec![map(b, |i| if i < s { NA } else { let t = (i - s) as f64; if erman.contains(&t) { 2. } else if coles.contains(&t) { 1. } else { 0. } })])
}
fn hathaway_average_price(b: &Bars, prm: &Params) -> Output {
    let (s, mut sum) = (start(b, prm), 0.);
    Ok(vec![map(b, |i| if i <= s { NA } else { sum += b.close[i - 1]; sum / (i - s) as f64 })])
}
const HVB: &[ParamSpec] = &[len("length", "Length", 20.), real("mult", "Deviations", 2., 0., 20., 0.1), int("scale", "Width (0 as published, 1 times the close)", 1., 0., 1.)];
fn hv_bands(b: &Bars, prm: &Params) -> Output {
    let (len, m, by) = (n(prm, "length"), p(prm, "mult"), p(prm, "scale") == 1.);
    let c = &b.close;
    let sd = ta::stdev(&map(b, |i| if i == 0 { NA } else { (c[i] / c[i - 1]).ln() }), len);
    let mid = blank_before(ema1(c, len), len);
    let w = map(b, |i| m * sd[i] * if by { c[i] } else { 1. });
    let (up, lo) = (map(b, |i| mid[i] + w[i]), map(b, |i| mid[i] - w[i]));
    Ok(vec![mid, up, lo])
}
fn ma_support_resistance(b: &Bars, prm: &Params) -> Output {
    let (m, k) = (ta::sma(&b.close, n(prm, "length")), 1. + p(prm, "factor") / 100.);
    Ok(vec![m.iter().map(|x| x * k).collect(), m.iter().map(|x| x / k).collect()])
}
fn relative_ma(b: &Bars, prm: &Params) -> Output {
    let k = n(prm, "length");
    let (a, d, e) = (ta::sma(&b.close, 3 * k), ta::sma(&b.close, 2 * k), ta::sma(&b.close, k));
    Ok(vec![map(b, |i| a[i] - d[i] + e[i])])
}
const VAL: &[ParamSpec] = &[START, int("average", "Average (0 mean, 1 harmonic, 2 median)", 0., 0., 2.), real("mult", "Deviations", 1., 0., 10., 0.5)];
fn valuation_lines(b: &Bars, prm: &Params) -> Output {
    let (s, kind, mult) = (start(b, prm), n(prm, "average"), p(prm, "mult"));
    let (mut seen, mut sum, mut sq, mut inv): (Vec<f64>, f64, f64, f64) = (Vec::new(), 0., 0., 0.);
    let mut out = vec![vec![NA; b.len()]; 3];
    for i in s..b.len() {
        let c = b.close[i];
        if kind == 2 { let at = seen.partition_point(|x| *x < c); seen.insert(at, c); }
        let k = (i - s + 1) as f64;
        // squares around the first close, so large prices lose no digits
        let d = c - b.close[s];
        sum += d;
        sq += d * d;
        inv += 1. / c;
        let a = match kind { 1 => k / inv, 2 => (seen[(seen.len() - 1) / 2] + seen[seen.len() / 2]) / 2., _ => b.close[s] + sum / k };
        let e = a - b.close[s];
        let sd = (sq / k - 2. * e * sum / k + e * e).max(0.).sqrt();
        out[0][i] = a;
        out[1][i] = a + mult * sd;
        out[2][i] = a - mult * sd;
    }
    Ok(out)
}

// ---------------------------------------------------------------- primes
fn prime(x: i64) -> bool { x > 1 && (2..).take_while(|d| d * d <= x).all(|d| x % d != 0) }
/// The whole-number part, times 10 below 10 (Modulus).
fn whole(x: f64) -> i64 { let v = x as i64; if v < 10 { v * 10 } else { v } }
fn below(v: i64) -> Option<i64> { (2..=v).rev().find(|x| prime(*x)) }
fn above(v: i64) -> i64 { (v.max(2)..).find(|x| prime(*x)).unwrap_or(v) }
fn prime_number_bands(b: &Bars, _: &Params) -> Output {
    let mut last = NA;
    let lo = map(b, |i| { if let Some(x) = below(whole(b.low[i])) { last = x as f64; } if i == 0 { NA } else { last } });
    Ok(vec![map(b, |i| if i == 0 { NA } else { above(whole(b.high[i])) as f64 }), lo])
}
fn prime_number_oscillator(b: &Bars, _: &Params) -> Output {
    Ok(vec![map(b, |i| {
        let v = whole(b.close[i]);
        let Some(lo) = below(v) else { return 0. };
        let up = above(v) - v;
        if up < v - lo { -(up as f64) } else { (v - lo) as f64 }
    })])
}

const CY: &str = "Cycles";
pub const DEFS: &[IndicatorDef] = &[
    def("swami_convolution", "Swami Convolution (Ehlers)", CY, &[int("length", "Length (the heatmap row)", 20., 3., 48.)], &["convolution", "direction", "average"], PN, NO,
        "Ehlers' convolution listing (Cycle Analytics for Traders, 13-1, read in a third-party transcription): the close through a 40 to 80 bar roofing filter, then the correlation of the last N values with their own reverse, stretched to 0..1; near 1 = a turning point. direction +1 = the filter is above its value N÷2 bars ago. The chart draws rows 3 to 48 as a heatmap, here one row is chosen and average is the mean of all rows. The book draws it 4 bars to the left; ours stays on the bar where it is known. Not proven identical to thinkorswim's SwamiConvolution",
        &[127, 127, 127], false, swami_convolution),
    def("swami_market_mode", "Swami Market Mode", CY, &[int("period", "Period (the heatmap row)", 20., 12., 48.)], &["mode", "average"], PN, NO,
        "Ehlers and Way (Stocks & Commodities, April 2012): the mean of a bandpass of (high + low) ÷ 2 over 2 periods, divided by 10% of its average peak-to-valley size over 2.5 periods, cut to −1..+1: +1 = uptrend, −1 = downtrend, between = swing mode. The scaling was checked against thinkorswim's example picture (close, not exact). average = the mean of all rows 12 to 48",
        &[119, 119], false, swami_market_mode),
    def("swami_swing_wave", "Swami Swing Wave", CY, &[int("period", "Period (the heatmap row)", 20., 8., 40.)], &["wave", "average"], PN, NO,
        "Ehlers and Way (Stocks & Commodities, April 2012), scaling from NinjaTrader's version beside the article: the place of a bandpass (delta 0.1) of the close between its lowest and highest value of the period, 0 = trough, 100 = peak. average = the mean of all rows 8 to 40",
        &[40, 40], true, swami_swing_wave),
    def("regression_divergence", "Regression Divergence", "Second instrument", &[len("roc", "Rate of change", 3.), ParamSpec { min: 2., ..len("regression", "Regression length", 50.) }, ParamSpec { min: 2., ..len("momentum", "Momentum length", 50.) }], &["regdiv"], PN, PAIR,
        "Markos Katsanos (Stocks & Commodities, July 2017): the 3-bar change that a 50-bar regression on the second instrument predicts, minus the actual change, placed 0 to 100 within its 50-bar range. High = the price lags behind what the second instrument suggests; guides 75 and 25",
        &[102], true, regression_divergence),
    def("spectrum_bars", "Spectrum Bars", "Volume", &[len("length", "Length", 10.)], &["color"], PN, VOL,
        "thinkorswim SpectrumBars (help page): the close and the volume against their values 10 bars ago. color 1 green = both higher, 2 blue = close higher on lower volume, 3 red = close lower on higher volume, 4 orange = both lower; equal counts as not higher",
        &[10], true, spectrum_bars),
    def("weakness_in_strong_trend", "Weakness In A Strong Trend", "Trend", &[len("length", "Average length", 21.)], &["signal", "average"], PN, NO,
        "thinkorswim: three bars in a row that do not close higher while the 21-bar exponential average rises = 1 (a pullback to buy), four or more = 2; the mirror image in a falling average = −1 and −2. Blank for the first 60 bars while the average settles",
        &[60, 60], false, weakness_in_strong_trend),
    def("market_forecast", "Market Forecast (Investools)", "Momentum", &[], &["momentum", "near_term", "intermediate"], PN, NO,
        "The open thinkorswim copy (useThinkScript), confirmed against the numbers printed on thinkorswim's own help chart: intermediate = 31-bar stochastic averaged over 5, near_term = 3-bar stochastic averaged over 2, momentum = 100·(close − lowest low of 2 bars) ÷ (highest high − lowest low of 4 bars). All three at or below 20 = bullish cluster, at or above 80 = bearish cluster",
        &[3, 3, 34], true, market_forecast),
    def("hurst_inverse_ma", "Hurst Inverse Moving Average", CY, &[int("bars", "Bars (odd)", 5., 3., 499.)], &["value"], PN, NO,
        "Optuma: the middle of the bar minus a centred simple average of the close, which leaves only the short cycles. A centred average needs later bars, so each value is shown (bars − 1) ÷ 2 bars late, when it is known. Optuma does not name the average type; simple, on closes, fits its own example best",
        &[4], false, hurst_inverse_ma),
    def("rob_booker_missed_pivots", "Rob Booker Missed Pivot Points", "Bands & channels", &[int("period", "Pivots of (0 day, 1 week, 2 month)", 1., 0., 2.)], &["above", "below", "count"], PR, NO,
        "Rule described by LuxAlgo and coded by Spotware (cTrader); TradingView's own script is closed. Pivot = (high + low + close) ÷ 3 of the last finished period. A pivot that no bar touches during the next period is a missed pivot and stays until a bar trades through it. above and below = the nearest open missed pivots around the close, count = how many are open. A gap that jumps over a level leaves it open",
        &[LATE, LATE, LATE], true, rob_booker_missed_pivots),
    def("xo_zone", "XO Zone (Prashant Shah)", "Trend", XOZ, &["zone", "x_total", "o_total"], PN, NO,
        "Definedge: on a point and figure chart, the number of X boxes minus the number of O boxes over the last 20 columns, without averaging; above 0 = bulls dominate. The column being built is counted, so today's value can still change with later bars of that column, as on the chart. x_total and o_total are the two counts. Box 1% of the close, 3-box reversal and 20 columns are our defaults, Definedge lets you choose",
        &[LATE, LATE, LATE], true, xo_zone),
    def("volatility_profit_taker", "Volatility Profit Taker (Jim Berg)", "Volatility", VPT, &["line"], PR, NO,
        "Jim Berg (Stocks & Commodities, February 2005; Optuma): 13-bar exponential average of the high + 2 × ATR(10); a price above it = take profit. ATR with Wilder's smoothing (the sources do not agree on it)",
        &[12], false, volatility_profit_taker),
    def("percentage_trend", "Percentage Trend", "Trend", PTR, &["trend"], PR, NO,
        "MotiveWave (its own study source): a line 15% below the highest close while the price is above it, or 15% above the lowest close while below; the window grows from the last crossing up to 20 bars",
        &[0], false, percentage_trend),
    def("turbo_stochastic", "Turbo Stochastic", "Momentum", TURBO, &["fast_k", "fast_d", "slow_k", "slow_d"], PN, NO,
        "MotiveWave (its own study source, after Omega Research 1996): a 10-bar regression line through %K and %D, read 2 + 1 bars ahead of today to turn sooner. fast = the raw 20-bar %K and its average, slow = that average and its own average. Values can pass 0 and 100; guides 70 and 30",
        &[28, 47, 47, 66], true, turbo_stochastic),
    def("approval_flow_index", "Approval Flow Index (StockSharp)", "Volume", AFI, &["afi"], PN, VOL,
        "StockSharp (its own source): 100 × (volume of up days − volume of down days) ÷ their sum, added up since the first bar. As its code runs, after 14 bars every day is compared with the close of the 14th bar, which looks like a mistake; rule 1 compares with the previous close. The value depends on where the data starts",
        &[14], true, approval_flow_index),
    def("chart_semi_cup", "Semi-Cup Formation", "Chart patterns", CUP, &["signal", "size"], PN, NO,
        "thinkorswim SemiCupFormation (its own code, Stocks & Commodities, April 2011, after Siligardos): the price fell to half or less within 20 to 252 bars, first in a clear trend and then sideways, staying low: the left half of a cup. signal 1 on the bar where all rules hold, size = the pattern's bars",
        &[0, 0], false, chart_semi_cup),
    def("ermanometry", "Ermanometry", CY, ERM, &["mark"], PN, NO,
        "Robert Erman's time ratios (eSignal and Chartsy code, Stocks & Commodities, September 2011): from a start date and the lengths of two waves, future turning dates are the sums of the wave family they imply. mark 2 = an Erman date, 1 = a Coles date, 0 = none. Time only, no direction. The diagonal FH is taken from FG and GH; the eSignal code uses HI and IJ there, against its own label",
        &[LATE], true, ermanometry),
    def("fast_slow_rsi", "Fast and Slow RSI (FSRS)", "Momentum", FSR, &["fsrsi", "signal"], PN, NO,
        "MotiveWave (its own study source, after Jenson 1997): a slowly smoothed change of the 3-bar momentum (weighted average of 6) × 10,000, plus a 9-bar RSI with exponential averages; signal = weighted average of 6. Not a pair of a fast and a slow RSI. On an instrument with a high price the RSI part hardly matters, as in the original",
        &[18, 23], false, fast_slow_rsi),
    def("hathaway_average_price", "Hathaway Average Price", "Moving averages", &[START], &["average"], PR, NO,
        "Hathaway Tools (Optuma): the average of all closes since a start date, drawn one bar later. Choose the start date before testing; picking an important low afterwards is hindsight",
        &[LATE], true, hathaway_average_price),
    def("hv_bands", "Historical Volatility Bands", "Bands & channels", HVB, &["middle", "upper", "lower"], PR, NO,
        "Mladen Rakic (MetaTrader 5): 20-bar exponential average ± 2 × the standard deviation of the last 20 log returns. The published code adds that small number (about 0.01) straight to the price, which gives no visible band; by default ours multiplies it by the close (scale 0 = as published)",
        &[20, 20, 20], false, hv_bands),
    def("ma_support_resistance", "Moving Average Support/Resistance (MotiveWave)", "Bands & channels", &[len("length", "Length", 10.), real("factor", "Factor (%)", 2., 0., 50., 0.1)], &["top", "bottom"], PR, NO,
        "MotiveWave help page: a 10-bar simple average × 1.02 (top) and ÷ 1.02 (bottom); MotiveWave sells above the top and buys below the bottom. It credits Tilley (Stocks & Commodities, September 1998), whose own method has more rules",
        &[9, 9], false, ma_support_resistance),
    def("move_tracker", "Move Tracker", "Momentum", &[], &["move", "signal"], PN, NO,
        "MotiveWave help page (after Omega Research 1996): the close minus the previous close, and the change of that change",
        &[1, 2], false, move_tracker),
    def("price_cycle_oscillator", "Price Cycle Oscillator (PCO)", "Momentum", PCO, &["pco"], PN, NO,
        "MotiveWave help page (after Larry Williams): 100 × the 22-bar average of (close − low) ÷ the 22-bar simple average of the true range",
        &[22], true, price_cycle_oscillator),
    def("prime_number_bands", "Prime Number Bands", "Bands & channels", &[], &["top", "bottom"], PR, NO,
        "Modulus (its own source): the nearest prime number at or above the high and at or below the low, decimals cut off first (× 10 below 10). The bands sit very close to the price",
        &[1, 1], false, prime_number_bands),
    def("prime_number_oscillator", "Prime Number Oscillator", "Momentum", &[], &["oscillator"], PN, NO,
        "Modulus (its own source): the distance from the close, decimals cut off, to the nearest prime number; above 0 = the prime is below the price, below 0 = above it",
        &[0], false, prime_number_oscillator),
    def("relative_conviction_momentum", "Relative Conviction Momentum", "Volume", RCM, &["conviction", "average", "change"], PN, VOL,
        "TradeStation help page: volume × (open + high + low + close) ÷ 4 and its 14-bar exponential average; change = the day's % change, which colours the bars green or red. The brightness scale and the Differential % are not described there and are left out",
        &[LATE, LATE, 1], true, relative_conviction_momentum),
    def("relative_ma", "Relative Moving Average (QuantConnect)", "Moving averages", &[len("length", "Length", 14.)], &["average"], PR, NO,
        "QuantConnect LEAN: SMA(3 × length) − SMA(2 × length) + SMA(length). 14 is our default, the source sets none. TradingView's ta.rma is a different thing: Wilder's average (rma here)",
        &[41], false, relative_ma),
    def("support_resistance_oscillator", "Support and Resistance Oscillator", "Momentum", &[], &["sro"], PN, NO,
        "Art Putt (MotiveWave): ((high − open) + (close − low)) ÷ (2 × true range), 0 to 1; guides 0.70 and 0.30",
        &[1], false, support_resistance_oscillator),
    def("valuation_lines", "Valuation Lines (running)", "Bands & channels", VAL, &["average", "upper", "lower"], PR, NO,
        "ChartIQ (its own source) draws one flat average, and lines 1 to 3 standard deviations around it, over all bars on the screen, later ones included. Ours is an adaptation without look-ahead: at every bar the average and the deviations of all closes since the start date",
        &[LATE, LATE, LATE], true, valuation_lines),
];
/// (id, platform names, AmiBroker names): one row per id in DEFS whose row is not in sources.rs.
pub const SOURCES: &[(&str, &str, &str)] = &[
    ("swami_convolution", "thinkorswim: Swami Convolution", ""),
    ("swami_market_mode", "thinkorswim: Swami Market Mode", ""),
    ("swami_swing_wave", "thinkorswim: SwamiSwingWave", ""),
    ("regression_divergence", "thinkorswim: RegressionDivergence", ""),
    ("spectrum_bars", "thinkorswim: SpectrumBars", ""),
    ("weakness_in_strong_trend", "thinkorswim: WeaknessInAStrongTrend", ""),
    ("market_forecast", "Investools: Market Forecast", ""),
    ("hurst_inverse_ma", "Hurst Inverse Moving Average", ""),
    ("xo_zone", "Prashant Shah: Column XO Zone", ""),
    ("volatility_profit_taker", "Optuma: Volatility Profit Taker", ""),
    ("percentage_trend", "MotiveWave: Percentage Trend", ""),
    ("turbo_stochastic", "MotiveWave: Turbo Stochastic Fast / Slow", ""),
    ("approval_flow_index", "StockSharp: Approval Flow Index (AFI)", ""),
    ("chart_semi_cup", "Giorgos Siligardos: Identifying Cup Formations Early (TASC 29:4, April 2011); thinkorswim: SemiCupFormation", ""),
    ("ermanometry", "Ermanometry (drawing; no primary source found)", ""),
    ("fast_slow_rsi", "census: Fast and Slow RSI", ""),
    ("hathaway_average_price", "Optuma (Hathaway Tools): Hathaway Average Price", ""),
    ("hv_bands", "Historical Volatility Bands", ""),
    ("ma_support_resistance", "Moving Average Support/Resistance", ""),
    ("move_tracker", "census: Move Tracker", ""),
    ("price_cycle_oscillator", "census: Price Cycle Oscillator", ""),
    ("prime_number_bands", "Prime Number Bands (Modulus Financial Engineering)", ""),
    ("prime_number_oscillator", "TradingView / FXCodeBase (community ports): Prime Number Oscillator", ""),
    ("relative_conviction_momentum", "census: Relative Conviction Momentum", ""),
    ("relative_ma", "Relative Moving Average", ""),
    ("support_resistance_oscillator", "census: Support and Resistance Oscillator", ""),
    ("valuation_lines", "Valuation Lines", ""),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab::catalogue::{get, run};
    use crate::lab::testdata::{assert_series, from_ohlc, walk};
    const N: f64 = NA;
    fn go(id: &str, b: &Bars, kv: &[(&str, f64)]) -> Vec<Vec<f64>> { run(&get(id).unwrap(), b, &kv.iter().map(|(k, v)| (k.to_string(), *v)).collect()).unwrap() }
    fn flat(c: &[f64]) -> Bars { from_ohlc(&c.iter().map(|&x| (x, x, x, x)).collect::<Vec<_>>()) }

    #[test] fn one_line_rules_by_hand() {
        let b = from_ohlc(&[(10., 12., 9., 11.), (11., 13., 10., 12.), (12., 13., 8., 9.)]);
        let o = go("move_tracker", &b, &[]);
        assert_series(&o[0], &[N, 1., -3.]); assert_series(&o[1], &[N, N, -4.]);
        assert_series(&go("support_resistance_oscillator", &b, &[])[0], &[N, 4. / 6., 2. / 10.]);
        assert_series(&go("price_cycle_oscillator", &b, &[("length", 1.), ("atr", 1.)])[0], &[N, 200. / 3., 20.]);
        let o = go("ma_support_resistance", &b, &[("length", 2.), ("factor", 25.)]);
        assert_series(&o[0], &[N, 14.375, 13.125]); assert_series(&o[1], &[N, 9.2, 8.4]);
        assert_series(&go("relative_ma", &b, &[("length", 1.)])[0], &[N, N, 32. / 3. - 10.5 + 9.]);
        assert_series(&go("hurst_inverse_ma", &b, &[("bars", 3.)])[0], &[N, N, 11.5 - 32. / 3.]); // the middle bar, one bar late
        assert_series(&go("volatility_profit_taker", &b, &[("length", 1.), ("atr", 1.)])[0], &[18., 19., 23.]);
    }
    #[test] fn primes_cut_the_decimals_and_scale_small_prices() {
        let b = flat(&[25.9, 25.9, 27.4, 29.9, 2.6]);
        let o = go("prime_number_bands", &b, &[]);
        assert_series(&o[0], &[N, 29., 29., 29., 23.]); assert_series(&o[1], &[N, 23., 23., 29., 19.]);
        assert_series(&go("prime_number_oscillator", &b, &[])[0], &[2., 2., -2., 0., 1.]);
    }
    #[test] fn start_date_lines_by_hand() {
        let b = flat(&[5., 1., 2., 6.]);
        let d: f64 = b.date[1].replace('-', "").parse().unwrap();
        assert_series(&go("hathaway_average_price", &b, &[("start_date", d)])[0], &[N, N, 1., 1.5]);
        let o = go("valuation_lines", &b, &[("start_date", d)]);
        assert_series(&o[0], &[N, 1., 1.5, 3.]); assert_series(&o[1], &[N, 1., 2., 3. + (14f64 / 3.).sqrt()]);
        assert_series(&go("valuation_lines", &b, &[("start_date", d), ("average", 1.)])[0], &[N, 1., 4. / 3., 1.8]);
        assert_series(&go("valuation_lines", &b, &[("start_date", d), ("average", 2.)])[0], &[N, 1., 1.5, 2.]);
        // waves of 1 bar: every segment is 1; the diagonals round to 1; Erman 1, 3, 5, 6; Coles 2, 3, 4, 5
        let o = go("ermanometry", &flat(&[1.; 9]), &[("start_date", d), ("first_wave", 1.), ("second_wave", 1.)]);
        assert_series(&o[0], &[N, 0., 2., 1., 2., 1., 2., 2., 0.]);
    }
    #[test] fn missed_pivots_open_and_close() {
        // day pivots: 10 (d0), 20 (d1), 21 (d2); d1 never touches 10 → missed; d3 trades down through everything
        let b = from_ohlc(&[(10., 11., 9., 10.), (20., 21., 19., 20.), (21., 22., 20., 21.), (20., 21., 9., 12.)]);
        let o = go("rob_booker_missed_pivots", &b, &[("period", 0.)]);
        assert_series(&o[0], &[N, N, N, N]); assert_series(&o[1], &[N, N, 10., N]); assert_series(&o[2], &[N, 0., 1., 0.]);
    }
    #[test] fn percentage_trend_turns_with_the_close() {
        // 110 > 100: 110·0.85; 80 falls through: 80·1.15 over the two closes since; 85 stays below: lowest 80 again
        assert_series(&go("percentage_trend", &flat(&[100., 110., 80., 85.]), &[])[0], &[100., 93.5, 92., 92.]);
    }
    #[test] fn weakness_counts_and_the_average_decides() {
        let c: Vec<f64> = (0..70).map(|i| if i < 65 { 100. + i as f64 } else { 164. - 0.1 * (i - 64) as f64 }).collect();
        let o = go("weakness_in_strong_trend", &flat(&c), &[]);
        assert!(o[0][59].is_nan());
        assert_eq!(o[0][62..70], [0., 0., 0., 0., 0., 1., 2., 2.]);
    }
    #[test] fn semi_cup_needs_a_fall_and_a_base() {
        // 40 falling bars from 200, then 50 sideways near 80
        let c: Vec<f64> = (0..90).map(|i| if i < 40 { 200. - 3. * i as f64 } else { 80. + (i % 2) as f64 }).collect();
        let o = go("chart_semi_cup", &flat(&c), &[]);
        assert!(o[0].contains(&1.) && o[0][..41].iter().all(|x| *x == 0.));
        assert!(o[0].iter().zip(&o[1]).all(|(s, z)| (*s == 1.) == (*z >= 21.)));
    }
    #[test] fn xo_zone_is_the_difference_of_its_counts() {
        let b = walk(600, 3, true);
        let o = go("xo_zone", &b, &[("columns", 4.)]);
        assert!(o[0].iter().filter(|x| !x.is_nan()).count() > 100);
        for i in 0..b.len() { if !o[0][i].is_nan() { assert_eq!(o[0][i], o[1][i] - o[2][i]); assert!(o[1][i] > 0. && o[2][i] > 0.); } }
    }
    #[test] fn swami_rows_stay_in_range() {
        let b = walk(400, 5, true);
        let (c, m, w) = (go("swami_convolution", &b, &[]), go("swami_market_mode", &b, &[]), go("swami_swing_wave", &b, &[]));
        for i in 127..400 { assert!((0. ..=1.).contains(&c[0][i]) && c[1][i].abs() == 1. && m[0][i].abs() <= 1. && (0. ..=100.).contains(&w[1][i])); }
    }
}
