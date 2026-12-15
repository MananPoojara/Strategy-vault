//! Trend family (TradingView built-ins).
use super::bars::Bars;
use super::catalogue::{int, len, n, p, real, IndicatorDef, Needs, Output, ParamSpec, Params, Placement};
use super::ta::{self, NA};

const CAT: &str = "Trend";
const NO: Needs = Needs::NONE;

fn div(a: f64, b: f64) -> f64 { if b == 0. { NA } else { a / b } }

fn dmi(b: &Bars, prm: &Params) -> Output {
    let (dl, al) = (n(prm, "di_length"), n(prm, "adx_smoothing"));
    if p(prm, "variant") == 1. { return Ok(dmi_mt(b, dl, al)); }
    let m = b.len();
    let dm = |plus: bool| -> Vec<f64> { (0..m).map(|i| if i == 0 { NA } else {
        let (up, dn) = (b.high[i] - b.high[i - 1], b.low[i - 1] - b.low[i]);
        let (a, o) = if plus { (up, dn) } else { (dn, up) };
        if a > o && a > 0. { a } else { 0. }
    }).collect() };
    let trs = ta::rma(&ta::tr(b, false), dl);
    // zero rma(tr) holds the previous DI (fixnan)
    let di = |dm: Vec<f64>| -> Vec<f64> {
        let r = ta::rma(&dm, dl);
        let mut prev = NA;
        (0..m).map(|i| { if !r[i].is_nan() && !trs[i].is_nan() && trs[i] != 0. { prev = 100. * r[i] / trs[i]; } prev }).collect()
    };
    let (pl, mi) = (di(dm(true)), di(dm(false)));
    let x: Vec<f64> = (0..m).map(|i| { let s = pl[i] + mi[i]; (pl[i] - mi[i]).abs() / if s == 0. { 1. } else { s } }).collect();
    let adx: Vec<f64> = ta::rma(&x, al).iter().map(|v| 100. * v).collect();
    Ok(vec![pl, mi, adx])
}

/// MetaTrader 5 ADX.mq5: per-bar DM (smaller side and ties zeroed) as 100·DM/TR, EMA-smoothed (alpha 2/(n+1)) from 0 at bar 0.
fn dmi_mt(b: &Bars, dl: usize, al: usize) -> Vec<Vec<f64>> {
    let (m, a, aa) = (b.len(), 2. / (dl as f64 + 1.), 2. / (al as f64 + 1.));
    let mut out = vec![vec![NA; m]; 3];
    let (mut pdi, mut ndi, mut adx) = (0., 0., 0.);
    for i in 1..m {
        let (mut up, mut dn) = ((b.high[i] - b.high[i - 1]).max(0.), (b.low[i - 1] - b.low[i]).max(0.));
        if up > dn { dn = 0. } else if up < dn { up = 0. } else { up = 0.; dn = 0. }
        let pc = b.close[i - 1];
        let tr = (b.high[i] - b.low[i]).abs().max((b.high[i] - pc).abs()).max((b.low[i] - pc).abs());
        let (pd, nd) = if tr != 0. { (100. * up / tr, 100. * dn / tr) } else { (0., 0.) };
        pdi = pd * a + pdi * (1. - a); ndi = nd * a + ndi * (1. - a);
        let s = pdi + ndi;
        let x = if s != 0. { 100. * ((pdi - ndi) / s).abs() } else { 0. };
        adx = x * aa + adx * (1. - aa);
        out[0][i] = pdi; out[1][i] = ndi; out[2][i] = adx;
    }
    out
}

/// The user's AmiBroker Supertrend AFL (RSI_Setup_Entry "DAILY STR EXIT"): SMA of TR, (H+L)/2 ± factor·ATR, isUp starts true,
/// flip when the close crosses the previous bar's opposite band, only the active band ratchets, no band reset.
/// Supertrend band centre (`price`): 0 (H+L)/2 (TradingView and the default), then the AmiBroker AFL "ST Average Value" list.
fn st_price(b: &Bars, code: f64) -> Vec<f64> {
    match code as u8 {
        1 => b.close.clone(), 2 => b.open.clone(), 3 => b.high.clone(), 4 => b.low.clone(), 5 => b.oc2(), 6 => b.hlc3(), 7 => b.ohlc4(),
        _ => b.hl2(),
    }
}
/// The AFL's band centre in AmiBroker's single precision ("ST Avg Val": (H+L)/2 … (O+H+L+C)/4, summed left to right).
fn st_price_f32(b: &Bars, code: f64) -> Vec<f32> {
    let g = |v: &[f64], i: usize| v[i] as f32;
    (0..b.len()).map(|i| match code as u8 {
        1 => g(&b.close, i), 2 => g(&b.open, i), 3 => g(&b.high, i), 4 => g(&b.low, i),
        5 => (g(&b.open, i) + g(&b.close, i)) / 2., 6 => (g(&b.high, i) + g(&b.low, i) + g(&b.close, i)) / 3.,
        7 => (g(&b.open, i) + g(&b.high, i) + g(&b.low, i) + g(&b.close, i)) / 4.,
        _ => (g(&b.high, i) + g(&b.low, i)) / 2.,
    }).collect()
}
/// AmiBroker's arithmetic for the AFL bands (user, 14-12-2026, Chetan MTF FilterToggle Base2): every array is float32, so a close
/// that equals the band there (GLAXO 14-03-2002 176.00 = 176.00) is no cross; ATR(1) is Null on the first bar (no previous close),
/// so satr = ATR(1) + Ref(ATR(1),-1) + … (newest first, float32 sums) / period starts one bar later than an H−L first bar would.
fn st_bands_f32(b: &Bars, f: f64, len: usize, price: f64) -> (Vec<f64>, Vec<f64>) {
    let m = b.len();
    let (h, l, c): (Vec<f32>, Vec<f32>, Vec<f32>) = (b.high.iter().map(|&x| x as f32).collect(), b.low.iter().map(|&x| x as f32).collect(), b.close.iter().map(|&x| x as f32).collect());
    let tr: Vec<Option<f32>> = (0..m).map(|i| (i > 0).then(|| h[i].max(c[i - 1]) - l[i].min(c[i - 1]))).collect();
    let centre = st_price_f32(b, price);
    let (f32f, n) = (f as f32, len.max(1));
    let (mut up, mut dn) = (vec![NA; m], vec![NA; m]);
    for i in n - 1..m {
        let w: Option<Vec<f32>> = (0..n).map(|k| tr[i - k]).collect();
        let Some(w) = w else { continue };
        let atr = w[1..].iter().fold(w[0], |s, &x| s + x) / n as f32;
        up[i] = (centre[i] + atr * f32f) as f64;
        dn[i] = (centre[i] - atr * f32f) as f64;
    }
    (up, dn)
}
/// `crossed`: mode 2, the AFLs that test `Close > LineUp[i-1] && Close < LineDn[i-1] && LineDn[i-1] == LineDn[i-2]` first (→ down),
/// e.g. Chetan's MultiTimeFrame_FilterToggle_RemoveTrades_Final_Base FirstTrade Running_Base2.afl line 250; mode 1 AFLs lack it.
fn supertrend_afl(b: &Bars, f: f64, len: usize, price: f64, crossed: bool) -> Output {
    let m = b.len();
    let (mut up, mut dn) = st_bands_f32(b, f, len, price);
    let mut is_up = vec![true; m];
    for i in len.max(1)..m {
        let (u1, d1, c) = (up[i - 1], dn[i - 1], b.close[i] as f32 as f64);
        // mode 1 AFL order: Close > lineUp[i-1] is tested first, so a close above the up band is up even when the bands have crossed
        // (a freak bar pulls up below dn: NIFTY 50 08-10-2012 stays up in AmiBroker); a comparison with Null counts as Close > band.
        // mode 2 first sends a close between the crossed bands down while dn has not moved (INFY 07-10-2003 in Chetan's MTF AFL)
        is_up[i] = if crossed && i >= 2 && c > u1 && c < d1 && d1 == dn[i - 2] { false } else if u1.is_nan() || c > u1 { true } else if !d1.is_nan() && c < d1 { false } else { is_up[i - 1] };
        // AFL: the active band tightens only while the trend holds (IsUp[i] && IsUp[i-1]); a flip bar keeps its raw band
        if is_up[i] && is_up[i - 1] { if !d1.is_nan() { dn[i] = if dn[i].is_nan() { d1 } else { dn[i].max(d1) }; } }
        else if !is_up[i] && !is_up[i - 1] && !u1.is_nan() { up[i] = if up[i].is_nan() { u1 } else { up[i].min(u1) }; }
    }
    let st: Vec<f64> = (0..m).map(|i| if is_up[i] { dn[i] } else { up[i] }).collect();
    let dir = (0..m).map(|i| if st[i].is_nan() { NA } else if is_up[i] { -1. } else { 1. }).collect();
    Ok(vec![st, dir])
}
fn supertrend(b: &Bars, prm: &Params) -> Output {
    let (f, m) = (p(prm, "factor"), b.len());
    let hl2 = st_price(b, p(prm, "price"));
    let mode = p(prm, "mode");
    if mode >= 1. { return supertrend_afl(b, f, n(prm, "atr_length"), p(prm, "price"), mode == 2.); }
    let atr = ta::rma(&ta::tr(b, true), n(prm, "atr_length"));
    let (mut st, mut dir) = (vec![NA; m], vec![NA; m]);
    let (mut u1, mut l1, mut st1) = (NA, NA, NA);
    for i in 0..m {
        if atr[i].is_nan() { continue; }
        let (mut u, mut l) = (hl2[i] + f * atr[i], hl2[i] - f * atr[i]);
        let first = u1.is_nan();
        if !first {
            let pc = b.close[i - 1];
            if !(l > l1 || pc < l1) { l = l1; }
            if !(u < u1 || pc > u1) { u = u1; }
        }
        let d = if first { 1. } else if st1 == u1 { if b.close[i] > u { -1. } else { 1. } } else if b.close[i] < l { 1. } else { -1. };
        let s = if d == -1. { l } else { u };
        st[i] = s; dir[i] = d; u1 = u; l1 = l; st1 = s;
    }
    Ok(vec![st, dir])
}

fn sar(b: &Bars, prm: &Params) -> Output {
    let (start, inc, max) = (p(prm, "start"), p(prm, "increment"), p(prm, "max"));
    let (h, l) = (&b.high, &b.low);
    let mut out = vec![NA; b.len()];
    if b.len() < 2 { return Ok(vec![out]); }
    let mut long = h[1] > h[0];
    let (mut s, mut ep, mut af) = if long { (l[0], h[1], start) } else { (h[0], l[1], start) };
    out[1] = s;
    for i in 2..b.len() {
        s += af * (ep - s);
        let mut rev = false;
        if long && l[i] < s { rev = true; s = h[i].max(ep); ep = l[i]; af = start; long = false; }
        else if !long && h[i] > s { rev = true; s = l[i].min(ep); ep = h[i]; af = start; long = true; }
        if !rev {
            if long && h[i] > ep { ep = h[i]; af = (af + inc).min(max); }
            if !long && l[i] < ep { ep = l[i]; af = (af + inc).min(max); }
        }
        s = if long { s.min(l[i - 1]).min(l[i - 2]) } else { s.max(h[i - 1]).max(h[i - 2]) };
        out[i] = s;
    }
    Ok(vec![out])
}

/// 100*(len - bars since the oldest extreme in len+1 bars)/len, for highs (up) or lows (down).
fn aroon_s(x: &[f64], k: usize, high: bool) -> Vec<f64> {
    (0..x.len()).map(|i| {
        if i < k { return NA; }
        let mut best = i - k;
        for j in i - k..=i { if (high && x[j] > x[best]) || (!high && x[j] < x[best]) { best = j; } }
        100. * (k - (i - best)) as f64 / k as f64
    }).collect()
}
fn aroon(b: &Bars, prm: &Params) -> Output { let k = n(prm, "length"); Ok(vec![aroon_s(&b.high, k, true), aroon_s(&b.low, k, false)]) }
fn aroon_osc(b: &Bars, prm: &Params) -> Output {
    let k = n(prm, "length");
    Ok(vec![aroon_s(&b.high, k, true).iter().zip(aroon_s(&b.low, k, false)).map(|(u, d)| u - d).collect()])
}

fn mid(b: &Bars, k: usize) -> Vec<f64> {
    ta::highest(&b.high, k).iter().zip(ta::lowest(&b.low, k)).map(|(h, l)| (h + l) / 2.).collect()
}
fn ichimoku(b: &Bars, prm: &Params) -> Output {
    let (t, k) = (mid(b, n(prm, "conversion")), mid(b, n(prm, "base")));
    let a = t.iter().zip(&k).map(|(x, y)| (x + y) / 2.).collect();
    let sb = mid(b, n(prm, "span_b"));
    let sh = n(prm, "displacement"); // spans as plotted, AmiBroker's count: calculated `displacement` bars earlier (causal); 0 = unshifted
    let shift = |v: Vec<f64>| -> Vec<f64> { (0..v.len()).map(|i| if i < sh { NA } else { v[i - sh] }).collect() };
    Ok(vec![t, k, shift(a), shift(sb)])
}

fn vortex(b: &Bars, prm: &Params) -> Output {
    let k = n(prm, "length");
    let vm = |plus: bool| -> Vec<f64> { (0..b.len()).map(|i| if i == 0 { NA } else if plus { (b.high[i] - b.low[i - 1]).abs() } else { (b.low[i] - b.high[i - 1]).abs() }).collect() };
    let den = ta::sum(&ta::tr(b, true), k);
    let vi = |v: Vec<f64>| -> Vec<f64> { ta::sum(&v, k).iter().zip(&den).map(|(a, d)| div(*a, *d)).collect() };
    Ok(vec![vi(vm(true)), vi(vm(false))])
}

fn chop(b: &Bars, prm: &Params) -> Output {
    let k = n(prm, "length");
    let (s, hh, ll) = (ta::sum(&ta::tr(b, true), k), ta::highest(&b.high, k), ta::lowest(&b.low, k));
    Ok(vec![(0..b.len()).map(|i| {
        let r = div(s[i], hh[i] - ll[i]);
        if r.is_nan() || r <= 0. { NA } else { div(100. * r.log10(), (k as f64).log10()) }
    }).collect()])
}

const fn def(id: &'static str, name: &'static str, params: &'static [ParamSpec], outputs: &'static [&'static str], placement: Placement, definition: &'static str, first: &'static [usize], f: fn(&Bars, &Params) -> Output) -> IndicatorDef {
    IndicatorDef { id, name, category: CAT, params, outputs, placement, needs: NO, definition, first, sparse: false, compute: Some(f), note: "" }
}
const LEN14: &[ParamSpec] = &[len("length", "Length", 14.)];

pub const DEFS: &[IndicatorDef] = &[
    def("dmi", "Directional Movement Index", &[len("di_length", "DI length", 14.), len("adx_smoothing", "ADX smoothing", 14.),
        int("variant", "Variant (0 Wilder/TradingView/AmiBroker/MetaTrader iADXWilder, 1 MetaTrader iADX)", 0., 0., 1.)], &["plus_di", "minus_di", "adx"], Placement::Pane,
        "up=change(high), dn=-change(low); +DM=(up>dn&&up>0)?up:0; tr=tr(false); +DI=100*rma(+DM)/rma(tr) held when rma(tr)=0; ADX=100*rma(|+DI--DI|/(sum==0?1:sum)); variant 1 (MetaTrader 4/5 iADX, ADX.mq5): +DM = max(up, 0), −DM = max(dn, 0), the smaller zeroed and both zeroed on a tie; +DI = ema(100·+DM/TR, di_length) (TR 0 → 0), −DI likewise; ADX = ema(100·|+DI − −DI|/(+DI + −DI), adx_smoothing) (sum 0 → 0); every EMA alpha 2/(n+1) starts from 0 at bar 0 (MetaTrader's seed), so values exist from bar 1 and the first ~n bars are seed-biased (MetaTrader starts drawing at bar n)", &[14, 14, 27], dmi),
    def("supertrend", "Supertrend", &[len("atr_length", "ATR length", 10.), real("factor", "Factor", 3., 0.5, 20., 0.5),
        int("mode", "Mode (0 TradingView, 1 AmiBroker, 2 AmiBroker + crossed-band rule)", 0., 0., 2.),
        int("price", "Price (0 (H+L)/2, 1 Close, 2 Open, 3 High, 4 Low, 5 (O+C)/2, 6 (H+L+C)/3, 7 (O+H+L+C)/4)", 0., 0., 7.)], &["supertrend", "direction"], Placement::Price,
        "atr=rma(tr(true)); bands hl2+-factor*atr with carry rules; direction -1 uptrend / +1 downtrend; NaN where atr is NaN; mode 1 (the user's AmiBroker Supertrend AFL): AmiBroker float32 arithmetic throughout, atr = (TR + TR[1] + … + TR[atr_length−1]) / atr_length with TR Null on the first bar (ATR(1) has no previous close, so the bands start at bar atr_length), up = hl2 + factor·atr, dn = hl2 − factor·atr, isUp true on every bar before atr_length; from bar atr_length: close > up[1] (or up[1] NaN) → up (tested first, so also when the bands have crossed), close < dn[1] → down, else unchanged; mode 2 (the AFLs with the crossed-band line) first: close > up[1] and close < dn[1] and dn[1] = dn[2] → down; while the trend holds (this bar and the last both up) dn = max(dn, dn[1]), both down up = min(up, up[1]); a flip bar keeps its raw band (the inactive band is not carried, no reset); supertrend = isUp ? dn : up; price (both modes) sets the band centre instead of hl2: 1 close, 2 open, 3 high, 4 low, 5 (O+C)/2, 6 (H+L+C)/3, 7 (O+H+L+C)/4", &[9, 9], supertrend),
    def("sar", "Parabolic SAR", &[real("start", "Start", 0.02, 0.001, 1., 0.001), real("increment", "Increment", 0.02, 0.001, 1., 0.001), real("max", "Maximum", 0.2, 0.01, 1., 0.01)], &["sar"], Placement::Price,
        "TradingView ta.sar: initial direction long if high[1]>high[0]; sar+=af*(ep-sar); reverse on strict penetration; clipped to the last two lows (long) / highs (short)", &[1], sar),
    def("aroon", "Aroon", LEN14, &["up", "down"], Placement::Pane,
        "100*(length - bars since highest high in length+1 bars)/length (ties -> oldest); down uses lows", &[14, 14], aroon),
    def("aroon_osc", "Aroon Oscillator", LEN14, &["osc"], Placement::Pane, "aroon up - aroon down", &[14], aroon_osc),
    def("ichimoku", "Ichimoku Cloud", &[len("conversion", "Conversion line", 3.), len("base", "Base line", 13.), len("span_b", "Leading span B", 16.), int("displacement", "Displacement (bars ahead)", 12., 0., 500.)],
        &["tenkan", "kijun", "span_a", "span_b"], Placement::Price,
        "mid(n)=(highest(high,n)+lowest(low,n))/2; span_a=(tenkan+kijun)/2; spans shown as plotted, counted as AmiBroker's Delayed Line Periods: calculated displacement bars earlier (TradingView's displacement 26 = 25 here; 0 = the unshifted spans an AFL rule reads, Sp1 and Sp2). Defaults as the team's AmiBroker Ichimoku AFL (Turning 3, Standard 13, Spans 16, Delayed 12); AmiBroker's built-in is 9/26/52/26", &[2, 12, 24, 27], ichimoku),
    def("vortex", "Vortex Indicator", LEN14, &["vi_plus", "vi_minus"], Placement::Pane,
        "sum|high-low[1]|/sum(tr(true)); sum|low-high[1]|/sum(tr(true)) over n; zero denominator -> NaN", &[14, 14], vortex),
    def("chop", "Choppiness Index", LEN14, &["chop"], Placement::Pane,
        "100*log10(sum(tr(true),n)/(highest(high,n)-lowest(low,n)))/log10(n); zero range or non-positive ratio -> NaN", &[13], chop),
];

#[cfg(test)]
mod tests {
    use crate::lab::{catalogue::{get, run, Params}, testdata::{assert_series, from_ohlc}};
    const N: f64 = f64::NAN;
    fn many(kv: &[(&str, f64)]) -> Params { kv.iter().map(|(k, v)| (k.to_string(), *v)).collect() }
    fn go(id: &str, b: &crate::lab::bars::Bars, p: &Params) -> Vec<Vec<f64>> { run(&get(id).unwrap(), b, p).unwrap() }

    #[test] fn sar_matches_tradingview_swiggy_first_bars() {
        // NSE:SWIGGY first four daily bars, ta.sar(0.02,0.02,0.2) read on TradingView 2026-10-14
        let b = from_ohlc(&[(420., 465.8, 391., 456.), (473.15, 489.4, 418.6, 430.7), (416.1, 438.7, 410.4, 420.1), (424., 430.9, 408.85, 412.45)]);
        assert_series(&run(&get("sar").unwrap(), &b, &Params::new()).unwrap()[0], &[f64::NAN, 391., 391., 392.968]);
    }
    #[test] fn ichimoku_spans_shifted_by_displacement_as_amibroker() {
        let b = from_ohlc(&[(1., 1., 1., 1.), (2., 2., 2., 2.), (4., 4., 4., 4.), (8., 8., 8., 8.)]);
        // AmiBroker's Delayed Line Periods: displacement 1 = one bar
        let o = go("ichimoku", &b, &many(&[("conversion", 2.), ("base", 2.), ("span_b", 2.), ("displacement", 1.)]));
        assert_series(&o[0], &[N, 1.5, 3., 6.]);
        assert_series(&o[1], &[N, 1.5, 3., 6.]);
        assert_series(&o[2], &[N, N, 1.5, 3.]);
        assert_series(&o[3], &[N, N, 1.5, 3.]);
        // 0: the unshifted spans an AFL rule reads (Sp1, Sp2)
        let z = go("ichimoku", &b, &many(&[("conversion", 2.), ("base", 2.), ("span_b", 2.), ("displacement", 0.)]));
        assert_series(&z[2], &[N, 1.5, 3., 6.]);
    }
    #[test] fn aroon_with_tie() {
        // highs tie at bars 1,2 (oldest wins); window is length+1 bars
        let b = from_ohlc(&[(1., 1., 5., 1.), (1., 3., 4., 1.), (1., 3., 4., 1.), (1., 2., 6., 1.), (1., 5., 7., 1.)]);
        let o = go("aroon", &b, &many(&[("length", 2.)]));
        assert_series(&o[0], &[N, N, 50., 0., 100.]);
        assert_series(&o[1], &[N, N, 50., 0., 0.]);
        assert_series(&go("aroon_osc", &b, &many(&[("length", 2.)]))[0], &[N, N, 0., 0., 100.]);
    }
    #[test] fn chop_constant_range_is_100() {
        let b = from_ohlc(&[(11., 12., 10., 11.); 3]);
        assert_series(&go("chop", &b, &many(&[("length", 2.)]))[0], &[N, 100., 100.]);
    }
    #[test] fn vortex_short_length() {
        let b = from_ohlc(&[(9., 10., 8., 9.), (9., 12., 9., 11.), (11., 11., 10., 10.5)]);
        let o = go("vortex", &b, &many(&[("length", 2.)]));
        assert_series(&o[0], &[N, N, 1.5]);
        assert_series(&o[1], &[N, N, 0.75]);
    }
    #[test] fn dmi_metatrader_iadx_ema_from_zero() {
        // n = 3 → alpha 0.5; bar 1: +DM 1, TR 2.5 → 40; bar 2: −DM 1.5, TR 3.5; bar 3: up 0 = dn 0 (tie) → both 0
        let b = from_ohlc(&[(10., 11., 9., 10.), (10., 12., 9.5, 11.), (11., 11.5, 8., 9.), (9., 10., 8., 9.5)]);
        let o = go("dmi", &b, &many(&[("di_length", 3.), ("adx_smoothing", 3.), ("variant", 1.)]));
        assert_series(&o[0], &[N, 20., 10., 5.]);
        assert_series(&o[1], &[N, 0., 150. / 7., 75. / 7.]);
        assert_series(&o[2], &[N, 50., 50. / 2. + 400. / 22., 43.181818181818 / 2. + 400. / 22.]);
    }
    #[test] fn supertrend_flips_up() {
        let b = from_ohlc(&[(10., 11., 9., 10.), (11., 12., 10., 11.5), (13., 15., 12., 14.), (14., 16., 13., 15.)]);
        let o = go("supertrend", &b, &many(&[("atr_length", 1.), ("factor", 1.)]));
        assert_series(&o[0], &[12., 12., 10., 11.5]);
        assert_series(&o[1], &[1., 1., -1., -1.]);
    }
    #[test] fn supertrend_price_sets_the_band_centre_in_both_modes() {
        // open = low and close = high, so (O+C)/2 equals (H+L)/2 and price 5 reproduces the default exactly
        let b = from_ohlc(&[(10., 11., 10., 11.), (11., 12.5, 11., 12.5), (12., 13., 12., 13.), (12., 12.5, 12., 12.5), (11., 11.5, 11., 11.5), (12., 14., 12., 14.)]);
        for mode in [0., 1.] {
            let at = |price: f64| go("supertrend", &b, &many(&[("atr_length", 2.), ("factor", 1.), ("mode", mode), ("price", price)]));
            let (oc, hl, close) = (at(5.), at(0.), at(1.));
            for k in 0..2 { assert_series(&oc[k], &hl[k]); }
            assert!(close[0].iter().zip(&hl[0]).any(|(a, b)| a.is_finite() && b.is_finite() && a != b), "mode {mode}: the close is not the band centre");
        }
    }
    #[test] fn supertrend_amibroker_afl_starts_up_and_ratchets_only_the_active_band() {
        // TR Null (bar 0: AmiBroker's ATR(1) has no previous close), 2, 3.5, 3, 6.5 (n 1: atr = TR); dn = hl2 − atr = 9, 10, 11.5
        // ratcheted up; bar 4 closes below dn[3] = 11.5 → down, and on that flip bar the up band stays raw (AFL tightens only while
        // the trend holds): up = hl2 + atr = 12.25 + 6.5 = 18.75
        let b = from_ohlc(&[(10., 11., 9., 10.), (11., 12., 10., 11.5), (13., 15., 12., 14.), (14., 16., 13., 15.), (15., 15.5, 9., 9.5)]);
        let o = go("supertrend", &b, &many(&[("atr_length", 1.), ("factor", 1.), ("mode", 1.)]));
        assert_series(&o[0], &[N, 9., 10., 11.5, 18.75]);
        assert_series(&o[1], &[N, -1., -1., -1., 1.]);
    }
    #[test] fn supertrend_amibroker_afl_keeps_the_trend_up_when_a_freak_bar_crosses_the_bands() {
        // NIFTY 50 17-09-2012 … 10-10-2012 (05-10-2012 flash crash, low 4888.2). That bar pulls the up band to 5580.815, below dn
        // 5724.89; 08-10 closes 5676 between them. The AFL tests Close > lineUp[i-1] first → still up, ST 5724.89, as AmiBroker's
        // explore shows (Ritik Jain, "ST DATE VALE ISSUE.xlsx", row 3191); down from 09-10 at 5937.055.
        let b = from_ohlc(&[(5631.75, 5652.2, 5585.15, 5610.0), (5602.4, 5620.55, 5586.45, 5600.05), (5536.95, 5581.35, 5534.9, 5554.25),
            (5577.0, 5720.0, 5575.45, 5691.15), (5691.95, 5709.85, 5662.75, 5669.6), (5674.9, 5702.7, 5652.45, 5673.9), (5653.4, 5672.8, 5638.65, 5663.45),
            (5673.75, 5693.7, 5639.7, 5649.5), (5684.8, 5735.15, 5683.45, 5703.3), (5704.75, 5722.95, 5694.0, 5718.8), (5727.7, 5743.25, 5715.8, 5731.25),
            (5751.55, 5807.25, 5751.35, 5787.6), (5815.0, 5815.35, 4888.2, 5746.95), (5751.85, 5751.85, 5666.2, 5676.0), (5708.15, 5728.65, 5677.9, 5704.6),
            (5671.15, 5686.5, 5647.05, 5652.15)]);
        let o = go("supertrend", &b, &many(&[("atr_length", 5.), ("factor", 1.), ("mode", 1.)]));
        // float32 like AmiBroker: 5724.89 is 5724.8896484375 there (one float32 step under the literal); every value is a float32 number
        assert_series(&o[0][11..], &[5724.8896484375, 5724.8896484375, 5724.8896484375, 5937.0546875, 5906.57470703125]);
        assert!(o[0].iter().all(|v| v.is_nan() || *v == *v as f32 as f64));
        assert_series(&o[1][11..], &[-1., -1., -1., 1., 1.]);
    }
    #[test] fn supertrend_amibroker_crossed_band_rule_turns_down_between_crossed_bands() {
        // Same NIFTY 50 bars: mode 2 (AFLs with `Close > LineUp[i-1] && Close < LineDn[i-1] && LineDn[i-1]==LineDn[i-2]` first) turns
        // down on 08-10-2012 (bar 13: 5676 between up 5580.8 and dn 5724.89, dn unchanged since 04-10); bars before agree with mode 1.
        let b = from_ohlc(&[(5631.75, 5652.2, 5585.15, 5610.0), (5602.4, 5620.55, 5586.45, 5600.05), (5536.95, 5581.35, 5534.9, 5554.25),
            (5577.0, 5720.0, 5575.45, 5691.15), (5691.95, 5709.85, 5662.75, 5669.6), (5674.9, 5702.7, 5652.45, 5673.9), (5653.4, 5672.8, 5638.65, 5663.45),
            (5673.75, 5693.7, 5639.7, 5649.5), (5684.8, 5735.15, 5683.45, 5703.3), (5704.75, 5722.95, 5694.0, 5718.8), (5727.7, 5743.25, 5715.8, 5731.25),
            (5751.55, 5807.25, 5751.35, 5787.6), (5815.0, 5815.35, 4888.2, 5746.95), (5751.85, 5751.85, 5666.2, 5676.0), (5708.15, 5728.65, 5677.9, 5704.6),
            (5671.15, 5686.5, 5647.05, 5652.15)]);
        let at = |mode: f64| go("supertrend", &b, &many(&[("atr_length", 5.), ("factor", 1.), ("mode", mode)]));
        let (one, two) = (at(1.), at(2.));
        for k in 0..2 { assert_series(&two[k][..13], &one[k][..13]); }
        assert_eq!(two[1][13], 1., "mode 2 turns down on 08-10-2012");
        assert_eq!(one[1][13], -1., "mode 1 stays up on 08-10-2012");
        eprintln!("mode 2 st {:?} dir {:?}", &two[0][11..], &two[1][11..]);
    }
}
