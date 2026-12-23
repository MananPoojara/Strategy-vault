//! Open-source TradingView community scripts (2026-12-23) for indicators whose owner never published the formula.
//! Each is a line-by-line port of the named public script (author in the name and definition), not the vendor's original:
//! a declared community version. Pine semantics kept where they matter: na compares false, nz() where the script uses it.
use super::bars::Bars;
use super::catalogue::{int, n, p, real, IndicatorDef, Needs, Output, ParamSpec, Params, Placement};
use super::resample::{key, Tf};
use super::ta::{self, nz, NA};

#[allow(clippy::too_many_arguments)]
const fn def(id: &'static str, name: &'static str, category: &'static str, params: &'static [ParamSpec], outputs: &'static [&'static str], placement: Placement,
             needs: Needs, definition: &'static str, first: &'static [usize], sparse: bool, f: fn(&Bars, &Params) -> Output) -> IndicatorDef {
    IndicatorDef { id, name, category, params, outputs, placement, needs, definition, first, sparse, compute: Some(f), note: "" }
}
const PR: Placement = Placement::Price;
const PN: Placement = Placement::Pane;
const NO: Needs = Needs::NONE;
const V: Needs = Needs { volume: true, ..Needs::NONE };

fn vol(b: &Bars) -> Result<&Vec<f64>, String> { b.volume.as_ref().ok_or_else(|| "needs volume".to_string()) }
/// Pine's ta.atr: RMA of the true range, the first bar's range being high − low.
fn atr(b: &Bars, len: usize) -> Vec<f64> { ta::rma(&ta::tr(b, true), len) }
/// Pine's ta.rsi (Wilder): RMA of gains over RMA of losses.
pub(super) fn rsi(x: &[f64], len: usize) -> Vec<f64> {
    let ch = ta::change(x, 1);
    let up = ta::rma(&ch.iter().map(|c| if c.is_nan() { NA } else { c.max(0.) }).collect::<Vec<_>>(), len);
    let dn = ta::rma(&ch.iter().map(|c| if c.is_nan() { NA } else { (-c).max(0.) }).collect::<Vec<_>>(), len);
    up.iter().zip(&dn).map(|(u, d)| if u.is_nan() || d.is_nan() { NA } else if *d == 0. { 100. } else if *u == 0. { 0. } else { 100. - 100. / (1. + u / d) }).collect()
}
fn at(x: &[f64], i: usize, k: usize) -> f64 { if i >= k { x[i - k] } else { NA } }
fn vwma(x: &[f64], v: &[f64], len: usize) -> Vec<f64> {
    let xv: Vec<f64> = x.iter().zip(v).map(|(a, b)| a * b).collect();
    ta::sma(&xv, len).iter().zip(ta::sma(v, len)).map(|(a, b)| a / b).collect()
}

// ---------------------------------------------------------------- Better Volume (LazyBear)
const BV: &[ParamSpec] = &[int("length", "Lookback", 8., 2., 200.), int("two_bars", "Use 2 bars (1 yes, 0 no)", 1., 0., 1.)];
/// kind: 0 normal, 1 low volume, 2 climax up, 3 climax down, 4 churn, 5 climax churn (LazyBear's yellow, red, white, green, purple).
fn better_volume(b: &Bars, prm: &Params) -> Output {
    let (len, two) = (n(prm, "length"), p(prm, "two_bars") == 1.);
    let v = vol(b)?;
    let r = ta::tr(b, false);
    let (o, c) = (&b.open, &b.close);
    let m = b.len();
    let mut v1 = vec![NA; m];
    for i in 0..m {
        let rg = r[i];
        v1[i] = if c[i] >= o[i] { v[i] * (rg / ((2. + rg * rg / 10.) * rg + (o[i] - c[i]))) }
                else { v[i] * ((rg + c[i] - o[i]) / (2. + rg * rg / 10.) * rg + (c[i] - o[i])) };
    }
    let v2: Vec<f64> = (0..m).map(|i| v[i] - v1[i]).collect();
    let v3: Vec<f64> = (0..m).map(|i| v1[i] + v2[i]).collect();
    let f = |g: &dyn Fn(usize) -> f64| (0..m).map(g).collect::<Vec<f64>>();
    let div = |a: f64, rg: f64| if rg != 0. { a / rg } else { 1. };
    let (hh, ll) = (ta::highest(&b.high, 2), ta::lowest(&b.low, 2));
    let r2 = |i: usize| hh[i] - ll[i];
    let one = |i: usize, x: f64| if two { x } else { let _ = i; 1. };
    let d2 = |i: usize, x: f64| if two && hh[i] != ll[i] { x / r2(i) } else { 1. };
    let p1 = |x: &[f64], i: usize| at(x, i, 1);
    let v4 = f(&|i| v1[i] * r[i]); let v5 = f(&|i| (v1[i] - v2[i]) * r[i]);
    let v6 = f(&|i| v2[i] * r[i]); let v7 = f(&|i| (v2[i] - v1[i]) * r[i]);
    let v8 = f(&|i| div(v1[i], r[i])); let v9 = f(&|i| div(v1[i] - v2[i], r[i]));
    let v10 = f(&|i| div(v2[i], r[i])); let v11 = f(&|i| div(v2[i] - v1[i], r[i])); let v12 = f(&|i| div(v3[i], r[i]));
    let v13 = f(&|i| one(i, v3[i] + p1(&v3, i)));
    let v14 = f(&|i| one(i, (v1[i] + p1(&v1, i)) * r2(i)));
    let v15 = f(&|i| one(i, (v1[i] + p1(&v1, i) - v2[i] - p1(&v2, i)) * r2(i)));
    let v16 = f(&|i| one(i, (v2[i] + p1(&v2, i)) * r2(i)));
    let v17 = f(&|i| one(i, (v2[i] + p1(&v2, i) - v1[i] - p1(&v1, i)) * r2(i)));
    let v18 = f(&|i| d2(i, v1[i] + p1(&v1, i)));
    let v19 = f(&|i| d2(i, v1[i] + p1(&v1, i) - v2[i] - p1(&v2, i)));
    let v20 = f(&|i| d2(i, v2[i] + p1(&v2, i)));
    let v21 = f(&|i| d2(i, v2[i] + p1(&v2, i) - v1[i] - p1(&v1, i)));
    let v22 = f(&|i| d2(i, v13[i]));
    let hi = |x: &[f64]| ta::highest(x, len); let lo = |x: &[f64]| ta::lowest(x, len);
    let eqs = |x: &[f64], e: Vec<f64>| -> Vec<bool> { x.iter().zip(e).map(|(a, b)| *a == b).collect() };
    let (l3, h4, h5, h6, h7) = (eqs(&v3, lo(&v3)), eqs(&v4, hi(&v4)), eqs(&v5, hi(&v5)), eqs(&v6, hi(&v6)), eqs(&v7, hi(&v7)));
    let (l8, l9, l10, l11, h12) = (eqs(&v8, lo(&v8)), eqs(&v9, lo(&v9)), eqs(&v10, lo(&v10)), eqs(&v11, lo(&v11)), eqs(&v12, hi(&v12)));
    let (l13, h14, h15, l16, l17) = (eqs(&v13, lo(&v13)), eqs(&v14, hi(&v14)), eqs(&v15, hi(&v15)), eqs(&v16, lo(&v16)), eqs(&v17, lo(&v17)));
    let (l18, l19, l20, l21, l22) = (eqs(&v18, lo(&v18)), eqs(&v19, lo(&v19)), eqs(&v20, lo(&v20)), eqs(&v21, lo(&v21)), eqs(&v22, lo(&v22)));
    let avg = ta::sma(v, len);
    let mut kind = vec![NA; m];
    for i in 1..m {
        if avg[i].is_nan() { continue; }
        let (up, dn, up1, dn1) = (c[i] > o[i], c[i] < o[i], c[i - 1] > o[i - 1], c[i - 1] < o[i - 1]);
        let c1 = l3[i];
        let (c2, c3, c4, c5) = (h4[i] && up, h5[i] && up, h6[i] && dn, h7[i] && dn);
        let (c6, c7, c8, c9, c10) = (l8[i] && dn, l9[i] && dn, l10[i] && up, l11[i] && up, h12[i]);
        let c11 = two && l13[i] && up && up1; let c12 = two && h14[i] && up && up1; let c13 = two && h15[i] && up && dn1;
        let c14 = two && l16[i] && dn && dn1; let c15 = two && l17[i] && dn && dn1; let c16 = two && l18[i] && dn && dn1;
        let c17 = two && l19[i] && up && dn1; let c18 = two && l20[i] && up && up1; let c19 = two && l21[i] && up && up1;
        let c20 = two && l22[i];
        let c0 = if c2 || c3 || c8 || c9 || c12 || c13 || c18 || c19 { 2. }
                 else if c4 || c5 || c6 || c7 || c14 || c15 || c16 || c17 { 3. }
                 else if c10 || c20 { 4. } else { 0. };
        kind[i] = if (c10 || c20) && (c2 || c3 || c4 || c5 || c6 || c7 || c8 || c9) { 5. } else if c1 || c11 { 1. } else { c0 };
    }
    Ok(vec![v.clone(), avg, kind])
}

// ---------------------------------------------------------------- Anti-Volume Stop Loss (Rafka)
const AVSL: &[ParamSpec] = &[int("fast", "Fast average", 12., 1., 500.), int("slow", "Slow average", 26., 2., 500.),
                             real("mult", "StdDev", 2., 0.001, 50., 0.1), int("offset", "Shift right (bars)", 2., 0., 50.)];
fn avsl(b: &Bars, prm: &Params) -> Output {
    let (lf, ls, mult, off) = (n(prm, "fast"), n(prm, "slow"), p(prm, "mult"), n(prm, "offset"));
    let v = vol(b)?;
    let (c, low) = (&b.close, &b.low);
    let (vs, vf, avs, avf) = (vwma(c, v, ls), vwma(c, v, lf), ta::sma(c, ls), ta::sma(c, lf));
    let vm: Vec<f64> = ta::sma(v, lf).iter().zip(ta::sma(v, ls)).map(|(a, b)| a / b).collect();
    let m = b.len();
    let vpc: Vec<f64> = (0..m).map(|i| vs[i] - avs[i]).collect();
    let vpr: Vec<f64> = (0..m).map(|i| vf[i] / avf[i]).collect();
    let vpci: Vec<f64> = (0..m).map(|i| vpc[i] * vpr[i] * vm[i]).collect();
    let vpcc: Vec<f64> = vpc.iter().map(|&x| if x > -1. && x < 0. { -1. } else if (0. ..1.).contains(&x) { 1. } else { x }).collect();
    let mut inner = vec![NA; m];
    for i in 0..m {
        let len_v = if vpc[i] < 0. { (vpci[i] - 3.).abs().round() } else if vpc[i] >= 0. { (vpci[i] + 3.).round() } else { 1. };
        if len_v.is_nan() { continue; }
        let lv = len_v as usize;
        let mut s = 0.;
        for k in 0..lv { s += at(low, i, k) * 1. / at(&vpcc, i, k) * 1. / at(&vpr, i, k); }
        let price_v = s / len_v / 100.;
        inner[i] = low[i] - price_v + mult * vpci[i] * vm[i];
    }
    let a = ta::sma(&inner, ls);
    Ok(vec![(0..m).map(|i| at(&a, i, off)).collect()])
}

// ---------------------------------------------------------------- Kase Peak Oscillator (LazyBear)
const KPO: &[ParamSpec] = &[int("length", "Length", 30., 2., 500.)];
fn kase_peak_oscillator(b: &Bars, prm: &Params) -> Output {
    let len = n(prm, "length");
    let a = atr(b, len);
    let m = b.len();
    let sq = (len as f64).sqrt();
    let diff: Vec<f64> = (0..m).map(|i| (b.high[i] - at(&b.low, i, len)) / (a[i] * sq) - (at(&b.high, i, len) - b.low[i]) / (a[i] * sq)).collect();
    let pk = ta::wma(&diff, 3);
    let (mn, sd) = (ta::sma(&pk, len), ta::stdev(&pk, len));
    let ln = (0..m).map(|i| {
        if mn[i].is_nan() || sd[i].is_nan() { return NA; }
        let v1 = if mn[i] + 1.33 * sd[i] > 2.08 { mn[i] + 1.33 * sd[i] } else { 2.08 };
        let v2 = if mn[i] - 1.33 * sd[i] < -1.92 { mn[i] - 1.33 * sd[i] } else { -1.92 };
        let p1 = at(&pk, i, 1);
        if p1 >= 0. && pk[i] > 0. { v1 } else if p1 <= 0. && pk[i] < 0. { v2 } else { 0. }
    }).collect();
    Ok(vec![pk, ln])
}

// ---------------------------------------------------------------- Ehlers Signal to Noise Ratio (DasanC)
fn ehlers_snr(b: &Bars, _: &Params) -> Output {
    let m = b.len();
    let price: Vec<f64> = (0..m).map(|i| (b.high[i] + b.low[i]) / 2.).collect();
    let (mut v1, mut inph, mut quad, mut rng, mut v2, mut amp) = (vec![NA; m], vec![0.; m], vec![0.; m], vec![0.; m], vec![0.; m], vec![NA; m]);
    // Pine: Value1 lives inside `if n > 8`, so its history starts at bar 9 (earlier references are na)
    let v1h = |v1: &[f64], i: usize, k: usize| if i >= 9 + k { v1[i - k] } else { NA };
    for i in 0..m {
        if i <= 8 { continue; }
        v1[i] = price[i] - price[i - 7];
        rng[i] = 0.2 * (b.high[i] - b.low[i]) + 0.8 * nz(rng[i - 1]);
        inph[i] = 1.25 * (v1h(&v1, i, 4) - 0.635 * v1h(&v1, i, 2)) + 0.635 * nz(at(&inph, i, 3));
        quad[i] = v1h(&v1, i, 2) - 0.338 * v1[i] + 0.338 * nz(at(&quad, i, 2));
        v2[i] = 0.2 * (inph[i] * inph[i] + quad[i] * quad[i]) + 0.8 * nz(v2[i - 1]);
        if v2[i] < 0.001 { v2[i] = 0.001; }
        amp[i] = 0.;
        if rng[i] > 0. { amp[i] = 0.25 * (10. * (v2[i] / (rng[i] * rng[i])).ln() / 10f64.ln() + 9.) + 0.75 * nz(amp[i - 1]); }
    }
    Ok(vec![amp])
}

// ---------------------------------------------------------------- Ehlers Median Average Adaptive Filter (cheatcountry)
const MAAF: &[ParamSpec] = &[int("length", "Length", 39., 3., 500.), real("threshold", "Threshold", 0.002, 0.0001, 1., 0.001)];
fn median(x: &[f64], i: usize, len: usize) -> f64 {
    if len == 0 || i + 1 < len { return NA; }
    let mut w: Vec<f64> = x[i + 1 - len..=i].to_vec();
    if w.iter().any(|v| v.is_nan()) { return NA; }
    let (lo, hi, _) = w.select_nth_unstable_by(len / 2, f64::total_cmp);
    if len % 2 == 1 { *hi } else { (lo.iter().copied().fold(f64::MIN, f64::max) + *hi) / 2. }
}
fn median_average_adaptive_filter(b: &Bars, prm: &Params) -> Output {
    let (length, thr) = (n(prm, "length") as i64, p(prm, "threshold"));
    let src = &b.close;
    let m = b.len();
    let smth: Vec<f64> = (0..m).map(|i| (src[i] + 2. * nz(at(src, i, 1)) + 2. * nz(at(src, i, 2)) + nz(at(src, i, 3))) / 6.).collect();
    let (mut v2, mut filt) = (vec![0.; m], vec![NA; m]);
    for i in 0..m {
        let (mut len, mut v3, mut cur) = (length, 0.2, 0.);
        let prev = if i > 0 { nz(v2[i - 1]) } else { 0. };
        while v3 > thr && len > 0 {
            let alpha = 2. / (len as f64 + 1.);
            let v1 = median(&smth, i, len as usize);
            cur = alpha * smth[i] + (1. - alpha) * prev;
            if !v1.is_nan() && v1 != 0. { v3 = (v1 - cur).abs() / v1; }
            len -= 2;
        }
        v2[i] = cur;
        let len = len.max(3);
        let alpha = 2. / (len as f64 + 1.);
        filt[i] = alpha * smth[i] + (1. - alpha) * nz(if i > 0 { filt[i - 1] } else { NA });
    }
    // the script starts from 0 and climbs to the price: leave that run-up blank
    for v in filt.iter_mut().take(length as usize - 1) { *v = NA; }
    Ok(vec![filt])
}

// ---------------------------------------------------------------- Mobility Oscillator (cheatcountry)
const MOB: &[ParamSpec] = &[int("lookback", "LbLength", 14., 2., 200.), int("length", "Length (bins)", 10., 1., 100.), int("signal", "Signal length", 7., 1., 100.)];
fn mobility_oscillator(b: &Bars, prm: &Params) -> Output {
    let (nn, mm, sl) = (n(prm, "lookback"), n(prm, "length"), n(prm, "signal"));
    let (h, l, c) = (&b.high, &b.low, &b.close);
    let (hmax, lmin) = (ta::highest(h, nn), ta::lowest(l, nn));
    let m = b.len();
    let ne0 = |x: f64| !x.is_nan() && x != 0.; // Pine: na != 0 is false
    let raw: Vec<f64> = (0..m).map(|t| {
        let rx = if mm != 0 { (hmax[t] - lmin[t]) / mm as f64 } else { 0. };
        let pdf = |ii: usize| -> f64 {
            let bl = lmin[t] + (ii as f64 - 1.) * rx;
            let bu = lmin[t] + ii as f64 * rx;
            let mut pdf = 0.;
            for j in 1..=nn {
                let (ch, cl) = if ii >= j { (nz(at(h, t, ii - j)), nz(at(l, t, ii - j))) } else { (0., 0.) };
                if ch <= bu { pdf += 1.; }
                if ch <= bu || cl >= bu {
                    if ch <= bl { pdf -= 1.; }
                    if ch <= bl || cl >= bl { continue; }
                    pdf -= if ne0(ch - cl) { (bl - cl) / (ch - cl) } else { 0. };
                }
                pdf += if ne0(ch - cl) { (bu - cl) / (ch - cl) } else { 0. };
            }
            if nn != 0 { pdf / nn as f64 } else { 0. }
        };
        let prev_c = nz(at(c, t, nn));
        let (mut imx, mut pdfmx, mut pdfc) = (1usize, 0f64, 0f64);
        for ii in 1..=mm {
            let bu = lmin[t] + ii as f64 * rx;
            let bl = bu - rx;
            let pi = pdf(ii);
            if ii == 1 { pdfmx = pi; }
            if pi > pdfmx { imx = ii; }
            pdfmx = if pi.is_nan() || pdfmx.is_nan() { NA } else { pi.max(pdfmx) };
            if ii == 1 { pdfc = pi; }
            if prev_c > bl && prev_c <= bu { pdfc = pi; }
        }
        let pmo = lmin[t] + (imx as f64 - 0.5) * rx;
        let mut mo = if ne0(pdfmx) { 100. * (1. - pdfc / pdfmx) } else { 0. };
        if prev_c < pmo { mo = -mo; }
        -mo
    }).collect();
    // warm-up: before the high/low window is full the script's value is meaningless; start at a full window
    let raw: Vec<f64> = raw.iter().enumerate().map(|(t, v)| if hmax[t].is_nan() || t < nn { NA } else { *v }).collect();
    let mo = ta::wma(&raw, sl);
    let sig = ta::wma(&mo, sl);
    Ok(vec![mo, sig])
}

// ---------------------------------------------------------------- Boring and Explosive Candles (yaheesweety)
const BEC: &[ParamSpec] = &[real("boring_body", "Boring candle body <= (%)", 50., 5., 95., 1.), real("mult", "Multiplier for explosive move", 2., 0.1, 20., 0.1),
                            real("ratio", "Range-body ratio for explosive move (%)", 50., 1., 100., 1.), int("length", "Average number of candles", 100., 2., 1000.)];
fn boring_explosive_candles(b: &Bars, prm: &Params) -> Output {
    let (bb, mp, ratio, len) = (p(prm, "boring_body"), p(prm, "mult"), p(prm, "ratio"), n(prm, "length"));
    let a = atr(b, len);
    let m = b.len();
    let boring = (0..m).map(|i| { let r = (b.open[i] - b.close[i]).abs() * 100. / (b.high[i] - b.low[i]).abs(); if r <= bb { 1. } else { 0. } }).collect();
    let expl = (0..m).map(|i| {
        if a[i].is_nan() { return NA; }
        let (cr, br) = ((b.high[i] - b.low[i]).abs(), (b.open[i] - b.close[i]).abs());
        if br / cr >= ratio / 100. && cr >= a[i] * mp { 1. } else { 0. }
    }).collect();
    Ok(vec![boring, expl])
}

// ---------------------------------------------------------------- Knoxville Divergence (Lij_MC)
const KNOX: &[ParamSpec] = &[int("rsi_length", "Knoxville RSI", 17., 2., 200.), int("mom_length", "Knoxville momentum", 20., 1., 200.)];
/// +1 bullish divergence, −1 bearish, 0 none, on the bar that confirms the momentum fractal (two bars after its peak; the script draws it 2 bars back).
fn rob_booker_knoxville(b: &Bars, prm: &Params) -> Output {
    let (rl, ml) = (n(prm, "rsi_length"), n(prm, "mom_length"));
    let (c, h, l) = (&b.close, &b.high, &b.low);
    let r = rsi(c, rl);
    let mom = ta::change(c, ml);
    let m = b.len();
    let g = |x: &[f64], i: usize, k: usize| at(x, i, k);
    let top: Vec<bool> = (0..m).map(|i| { let x = |k| g(&mom, i, k); x(4) < x(2) && x(3) < x(2) && x(2) > x(1) && x(2) > x(0) }).collect();
    let bot: Vec<bool> = (0..m).map(|i| { let x = |k| g(&mom, i, k); x(4) > x(2) && x(3) > x(2) && x(2) < x(1) && x(2) < x(0) }).collect();
    // Pine: a fractal value used as a condition is true when it is neither na nor 0
    let ftop: Vec<bool> = (0..m).map(|i| top[i] && g(&mom, i, 2) != 0.).collect();
    let fbot: Vec<bool> = (0..m).map(|i| bot[i] && g(&mom, i, 2) != 0.).collect();
    let (mut lt_m, mut lt_p, mut lb_m, mut lb_p) = (vec![NA; m], vec![NA; m], vec![NA; m], vec![NA; m]);
    let (mut a, mut bp, mut cm, mut dp) = (NA, NA, NA, NA);
    for i in 0..m {
        if ftop[i] { a = g(&mom, i, 2); bp = g(h, i, 2); }
        if fbot[i] { cm = g(&mom, i, 2); dp = g(l, i, 2); }
        lt_m[i] = a; lt_p[i] = bp; lb_m[i] = cm; lb_p[i] = dp;
    }
    let out = (0..m).map(|i| {
        if r[i].is_nan() || mom[i].is_nan() { return NA; }
        let bear = ftop[i] && r[i] > 70. && g(h, i, 2) > g(&lt_p, i, 2) && g(&mom, i, 2) < g(&lt_m, i, 2);
        let bull = fbot[i] && r[i] < 30. && g(l, i, 2) < g(&lb_p, i, 2) && g(&mom, i, 2) > g(&lb_m, i, 2);
        if bull { 1. } else if bear { -1. } else { 0. }
    }).collect();
    Ok(vec![out])
}

// ---------------------------------------------------------------- Volume Weighted Average Range Bands (DonovanWall)
const VWAR: &[ParamSpec] = &[real("mult", "VWAR multiplier", 1.618, 0.1, 10., 0.001), int("reset", "Reset (0 every bar, 1 week, 2 month, 3 quarter, 4 year)", 0., 0., 4.)];
fn vwar(b: &Bars, prm: &Params) -> Output {
    let (rm, reset) = (p(prm, "mult"), p(prm, "reset") as usize);
    let v = vol(b)?;
    let tf = [None, Some(Tf::W), Some(Tf::M), Some(Tf::Q), Some(Tf::Y)][reset];
    let m = b.len();
    let mut out = vec![vec![NA; m]; 11];
    let (mut vs, mut pvs, mut rvs) = (0., 0., 0.);
    for i in 0..m {
        let new = i == 0 || match tf { None => true, Some(t) => key(&b.date[i], t) != key(&b.date[i - 1], t) };
        let src = (b.high[i] + b.low[i] + b.close[i]) / 3.;
        if new { vs = 0.; pvs = 0.; rvs = 0.; }
        vs += v[i]; pvs += src * v[i]; rvs += (b.high[i] - b.low[i]) * v[i];
        let (vwap, war) = (pvs / vs, rvs / vs);
        out[0][i] = vwap;
        for k in 1..=5 { out[k][i] = vwap + k as f64 * war * rm; out[5 + k][i] = vwap - k as f64 * war * rm; }
    }
    Ok(out)
}

pub const DEFS: &[IndicatorDef] = &[
    def("better_volume", "Better Volume (LazyBear)", "Volume", BV, &["volume", "average", "kind"], PN, V,
        "TradingView community script 'Better Volume Indicator [LazyBear]' (open source; emini-watch's own Better Volume code is not public): splits each bar's volume into a buying part v1 from the true range and the body, compares 20 volume-times-range and volume-per-range measures (one and two bars) with their highest or lowest over the lookback, and classes the bar. kind: 0 normal, 1 low volume, 2 climax up, 3 climax down, 4 churn, 5 climax churn; average = SMA of volume over the lookback",
        &[0, 7, 7], false, better_volume),
    def("avsl", "Anti-Volume Stop Loss (Rafka)", "Trend", AVSL, &["avsl"], PR, V,
        "TradingView community script 'Anti-Volume Stop Loss' by Rafka (open source; Dormeier's book formula was not retrieved): VPC = VWMA(close, slow) − SMA(close, slow), VPR = VWMA(close, fast)/SMA(close, fast), VM = SMA(volume, fast)/SMA(volume, slow), VPCI = VPC·VPR·VM; a step price sums low/VPCc/VPR over round(|VPCI − 3|) or round(VPCI + 3) bars, ÷ that count ÷ 100; AVSL = SMA(low − step + mult·VPCI·VM, slow), shown shifted right by offset bars as the script plots it. The look-back grows with the price level, so the first value comes later on high-priced series",
        &[54], false, avsl),
    def("kase_peak_oscillator", "Kase Peak Oscillator (LazyBear)", "Momentum", KPO, &["kpo", "peak_line"], PN, NO,
        "TradingView community script 'Kase Peak Oscillator [LazyBear]' (open source; Kase & Company do not publish the statistics): rwh = (high − low[n])/(ATR(n)·√n), rwl = (high[n] − low)/(ATR(n)·√n), kpo = WMA(rwh − rwl, 3); peak_line = max(mean + 1.33·sd, 2.08) while kpo stays positive, min(mean − 1.33·sd, −1.92) while negative, else 0 (mean and population sd of kpo over n)",
        &[32, 61], false, kase_peak_oscillator),
    def("ehlers_snr", "Signal to Noise Ratio (Ehlers, DasanC)", "Cycles", &[], &["snr"], PN, NO,
        "TradingView community script 'Signal to Noise Ratio' by DasanC (open source), Ehlers' Hilbert-transform SNR: Value1 = hl2 − hl2[7]; range = 0.2·(high − low) + 0.8·range[1]; I = 1.25·(Value1[4] − 0.635·Value1[2]) + 0.635·I[3]; Q = Value1[2] − 0.338·Value1 + 0.338·Q[2]; power = 0.2·(I² + Q²) + 0.8·power[1] (at least 0.001); SNR = 0.25·(10·log10(power/range²) + 9) + 0.75·SNR[1], in dB",
        &[13], false, ehlers_snr),
    def("median_average_adaptive_filter", "Median-Average Adaptive Filter (Ehlers, cheatcountry)", "Moving averages", MAAF, &["maaf"], PR, NO,
        "TradingView community script 'Ehlers Median Average Adaptive Filter [CC]' (open source, MIT): smooth = (C + 2C[1] + 2C[2] + C[3])/6; starting at length, shorten the EMA by 2 bars while |median(smooth, len) − EMA|/median > threshold; then filter = EMA of smooth with α = 2/(len + 1), len at least 3; the first length − 1 bars are blank (the script climbs from 0 there). TradingView's default setting ('Allow Repainting' off) shows these same values one bar later",
        &[38], false, median_average_adaptive_filter),
    def("mobility_oscillator", "Mobility Oscillator (Widner, cheatcountry)", "Momentum", MOB, &["mo", "signal"], PN, NO,
        "TradingView community script 'Mobility Oscillator [CC]' (open source, MIT), Widner S&C Feb 1996: split the lookback's high-low range into m bins, build a price distribution from the bars' high-low ranges, compare the bin holding the close of lookback bars ago with the peak bin; mo = WMA(±100·(1 − pdf(close)/pdf(peak)), signal), negative below the peak price; signal = WMA(mo, signal). Ported as written (its bar indexing included). TradingView's default setting ('Allow Repainting' off) shows these same values one bar later",
        &[20, 26], false, mobility_oscillator),
    def("boring_explosive_candles", "Boring and Explosive Candles (yaheesweety)", "Candlestick patterns", BEC, &["boring", "explosive"], PN, NO,
        "TradingView community script 'Boring and Explosive Candles' by Mohamed Yaheeyas (open source): boring = 1 when |open − close|·100/|high − low| ≤ boring body %; explosive = 1 when body/range ≥ ratio % and range ≥ multiplier·ATR(length)",
        &[0, 99], false, boring_explosive_candles),
    def("rob_booker_knoxville", "Knoxville Divergence (Rob Booker, Lij_MC)", "Momentum", KNOX, &["signal"], PN, NO,
        "TradingView community script 'Knoxville Divergence' by Lij_MC (open source; TradingView's built-in is closed): momentum = close − close[mom]; a 5-bar fractal top (bottom) in momentum with RSI(rsi) above 70 (below 30) now, a higher high (lower low) in price than the previous fractal and a lower (higher) momentum peak gives −1 (+1) on the confirming bar; 0 otherwise. The script's MACD/stochastic 'reversal tabs' are not included",
        &[20], false, rob_booker_knoxville),
    def("vwar", "Volume Weighted Average Range Bands (DonovanWall)", "Bands & channels", VWAR, &["vwap", "upper1", "upper2", "upper3", "upper4", "upper5", "lower1", "lower2", "lower3", "lower4", "lower5"], PR, V,
        "TradingView community script 'Volume Weighted Average Range Bands [DW]' by Donovan Wall (open source): from each reset, VWAP = Σ(hlc3·volume)/Σvolume and VWAR = Σ((high − low)·volume)/Σvolume; bands = VWAP ± k·VWAR·multiplier for k = 1..5. The script resets when the chosen interval's open changes (its default is the chart's own day, every bar on daily charts); the default here is the same: every bar. Resets at the start of each week, month, quarter or year are offered as well",
        &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], false, vwar),
];
/// Knoxville Divergence keeps its row in sources.rs (base list).
pub const SOURCES: &[(&str, &str, &str)] = &[
    ("kase_peak_oscillator", "TradingView (LazyBear): Kase Peak Oscillator", ""),
    ("avsl", "TradingView (Rafka): Anti-Volume Stop Loss", ""),
    ("vwar", "TradingView (DonovanWall): Volume Weighted Average Range Bands [DW]", ""),
    ("better_volume", "TradingView (LazyBear): Better Volume Indicator", ""),
    ("ehlers_snr", "TradingView (DasanC): Signal to Noise Ratio", ""),
    ("median_average_adaptive_filter", "TradingView (cheatcountry): Ehlers Median Average Adaptive Filter [CC]", ""),
    ("mobility_oscillator", "TradingView (cheatcountry): Mobility Oscillator [CC]", ""),
    ("boring_explosive_candles", "TradingView (yaheesweety): Boring and Explosive Candles", ""),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab::testdata::{assert_series, closes, go};
    #[test] fn median_and_wilder_rsi() {
        assert_eq!(median(&[3., 1., 2.], 2, 3), 2.);
        assert!(median(&[1.], 0, 3).is_nan());
        // changes +1, +1, −1 over 2: seed up 1, dn 0 → 100; then up 0.5, dn 0.5 → 50
        assert_series(&rsi(&[1., 2., 3., 2.], 2), &[NA, NA, 100., 50.]);
    }
    #[test] fn boring_is_a_small_body() {
        let mut b = closes(&[10., 10., 10.]);
        b.open = vec![9., 9.9, 10.]; b.high = vec![11., 11., 11.]; b.low = vec![9., 9., 9.];
        // bodies 1, 0.1, 0 over a range of 2 → 50%, 5%, 0%
        assert_series(&go("boring_explosive_candles", &b, &[])[0], &[1., 1., 1.]);
        b.open[0] = 8.9; // body 1.1 / 2 = 55%
        assert_series(&go("boring_explosive_candles", &b, &[])[0], &[0., 1., 1.]);
    }
    #[test] fn vwar_resets_every_bar_is_hlc3() {
        let mut b = closes(&[10., 12.]); b.high = vec![11., 13.]; b.low = vec![9., 11.]; b.volume = Some(vec![5., 7.]);
        let o = go("vwar", &b, &[("reset", 0.), ("mult", 1.)]);
        assert_series(&o[0], &[10., 12.]); assert_series(&o[1], &[12., 14.]); assert_series(&o[6], &[8., 10.]);
    }
}
