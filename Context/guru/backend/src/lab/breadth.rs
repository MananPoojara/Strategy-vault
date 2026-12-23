//! Market breadth family (TradingView Advance/Decline Line, A/D Ratio, CVI; AmiBroker ADLine, Trin, AdvIssues…):
//! counted over member stocks on any timeframe (dyn_breadth: a portfolio's universe, an Indian instrument's index members), or the NYSE file daily for the US.
use super::bars::{Bars, Breadth, Members};
use super::catalogue::{len, real, IndicatorDef, Needs, Output, ParamSpec, Params, Placement};
use super::dyn_breadth::{MA_LENGTHS, SPANS};
use super::ta::{ema, sma, NA};

const CAT: &str = "Breadth";
const B: Needs = Needs { breadth: true, ..Needs::NONE };
fn br(b: &Bars) -> std::borrow::Cow<'_, Breadth> { super::dyn_breadth::of(b) }
fn div(a: f64, b: f64) -> f64 { if b == 0. || a.is_nan() || b.is_nan() { NA } else { a / b } }
/// Running total; a NaN term outputs NaN and the total continues from the last value.
fn cum(x: impl Iterator<Item = f64>) -> Vec<f64> { let mut s = 0.; x.map(|v| if v.is_nan() { NA } else { s += v; s }).collect() }

fn breadth(b: &Bars, _: &Params) -> Output { let r = br(b); Ok(vec![r.adv.clone(), r.dec.clone(), r.unch.clone(), r.adv_vol.clone(), r.dec_vol.clone(), r.unch_vol.clone()]) }
fn adl(b: &Bars, _: &Params) -> Output { let r = br(b); Ok(vec![cum(r.adv.iter().zip(&r.dec).map(|(a, d)| a - d))]) }
fn ad_ratio(b: &Bars, _: &Params) -> Output {
    let r = br(b);
    match (&r.members_ratio, r.members_required) {
        (Some(m), _) => Ok(vec![m.clone()]),
        (None, true) => Err("needs index member breadth".into()),
        (None, false) => Ok(vec![r.adv.iter().zip(&r.dec).map(|(a, d)| div(*a, *d)).collect()]),
    }
}
fn cvi(b: &Bars, _: &Params) -> Output { let r = br(b); Ok(vec![cum(r.adv_vol.iter().zip(&r.dec_vol).map(|(a, d)| a - d))]) }
fn trin(b: &Bars, _: &Params) -> Output {
    let r = br(b);
    Ok(vec![(0..b.len()).map(|i| div(div(r.adv[i], r.dec[i]), div(r.adv_vol[i], r.dec_vol[i]))).collect()])
}
/// Member-stock counts (new 52-week highs/lows, moving averages): an Indian instrument's index members or a portfolio's universe;
/// the NYSE breadth file has none.
fn mem<T>(b: &Bars, f: impl FnOnce(&Members) -> T) -> Result<T, String> { br(b).members.as_deref().map(f).ok_or_else(|| "needs member breadth".into()) }
fn net_new_highs(b: &Bars, _: &Params) -> Output { mem(b, |m| vec![m.new_high.iter().zip(&m.new_low).map(|(h, l)| h - l).collect()]) }
/// 100·highs/(highs + lows); a day with no new high and no new low keeps the previous value (declared: StockCharts gives no rule).
fn rhp(m: &Members) -> Vec<f64> {
    let mut last = NA;
    m.new_high.iter().zip(&m.new_low).map(|(h, l)| if h.is_nan() || l.is_nan() { NA } else { if h + l > 0. { last = 100. * h / (h + l); } last }).collect()
}
fn record_high_percent(b: &Bars, _: &Params) -> Output { mem(b, |m| vec![rhp(m)]) }
fn high_low_index(b: &Bars, _: &Params) -> Output { mem(b, |m| vec![super::ta::sma(&rhp(m), 10)]) }
fn high_low_percent(b: &Bars, _: &Params) -> Output { mem(b, |m| vec![(0..m.issues.len()).map(|i| 100. * div(m.new_high[i] - m.new_low[i], m.issues[i])).collect()]) }
fn new_highs_lows_volume(b: &Bars, _: &Params) -> Output {
    mem(b, |m| vec![m.new_high_vol.clone(), m.new_low_vol.clone(), m.new_high_vol.iter().zip(&m.new_low_vol).map(|(h, l)| h - l).collect()])
}
fn pct(a: &[f64], t: &[f64]) -> Vec<f64> { a.iter().zip(t).map(|(a, t)| 100. * div(*a, *t)).collect() }
fn ma_index(p: &Params, default: f64) -> Result<usize, String> {
    let n = p.get("length").copied().unwrap_or(default);
    MA_LENGTHS.iter().position(|&m| m as f64 == n).ok_or_else(|| "length must be 20, 40, 50, 100, 150 or 200".into())
}
fn smoothing(p: &Params) -> usize { p.get("smoothing").copied().unwrap_or(10.).max(1.) as usize }
fn percent_above_ma(b: &Bars, p: &Params) -> Output { let j = ma_index(p, 50.)?; mem(b, |m| vec![pct(&m.above[j], &m.with_ma[j])]) }
/// Pring's Diffusion Indicator (ChartSchool): members above their 40-bar SMA, smoothed by a 10-bar SMA; declared: as a percentage
/// of the members that have the average, so a changing member list does not move it.
fn pring_diffusion(b: &Bars, p: &Params) -> Output { let (j, n) = (ma_index(p, 40.)?, smoothing(p)); mem(b, |m| vec![sma(&pct(&m.above[j], &m.with_ma[j]), n)]) }
/// Pring's Net New High indicators (ChartSchool): members making a new n-bar high less those making a new n-bar low, with its SMA.
fn pring_net_new_highs(b: &Bars, p: &Params) -> Output {
    let span = p.get("span").copied().unwrap_or(10.);
    let j = SPANS.iter().position(|&s| s as f64 == span).ok_or("span must be 10, 40 or 50")?;
    let n = smoothing(p);
    mem(b, |m| { let net: Vec<f64> = m.span_high[j].iter().zip(&m.span_low[j]).map(|(h, l)| h - l).collect(); let ma = sma(&net, n); vec![net, ma] })
}
/// Hindenburg Omen, Tom McClellan's version: new 52-week highs and new 52-week lows each above `threshold`% of advances + declines,
/// highs no more than twice the lows, the McClellan Oscillator (19/39-bar EMAs of advances − declines) below zero, and the index above
/// its close 50 bars earlier; 1 on a bar that meets all of them, else 0.
fn hindenburg_omen(b: &Bars, p: &Params) -> Output {
    let t = p.get("threshold").copied().unwrap_or(2.8) / 100.;
    let r = br(b);
    let net: Vec<f64> = r.adv.iter().zip(&r.dec).map(|(a, d)| a - d).collect();
    let (fast, slow) = (ema(&net, 19), ema(&net, 39));
    mem(b, |m| vec![(0..b.len()).map(|i| {
        let (h, l, total, osc) = (m.new_high[i], m.new_low[i], r.adv[i] + r.dec[i], fast[i] - slow[i]);
        if i < 50 || [h, l, total, osc, b.close[i], b.close[i - 50]].iter().any(|v| v.is_nan()) { return NA; }
        f64::from(u8::from(h > t * total && l > t * total && h <= 2. * l && osc < 0. && b.close[i] > b.close[i - 50]))
    }).collect()])
}
/// StockCharts Bullish Percent Index: 100·members on a point & figure buy signal ÷ members with a signal (dyn_breadth::pnf_signal).
fn bullish_percent_index(b: &Bars, _: &Params) -> Output { mem(b, |m| vec![pct(&m.pnf_buy, &m.pnf_with)]) }
/// Pring's Bottom Fisher (ChartSchool): members whose daily KST is in spring less those in winter, plotted so it rises with the market
/// (the inverse of winter − spring), with a 10-bar SMA; declared: as a percentage of the members with a KST.
fn pring_bottom_fisher(b: &Bars, p: &Params) -> Output {
    let n = smoothing(p);
    mem(b, |m| { let v: Vec<f64> = (0..m.kst_with.len()).map(|i| 100. * div(m.kst_spring[i] - m.kst_winter[i], m.kst_with[i])).collect(); let s = sma(&v, n); vec![v, s] })
}
const MA_LENGTH: &[ParamSpec] = &[ParamSpec { key: "length", label: "Moving average length (20, 40, 50, 100, 150 or 200)", default: 50., min: 20., max: 200., step: 10., integer: true }];
const DIFFUSION: &[ParamSpec] = &[ParamSpec { key: "length", label: "Moving average length (20, 40, 50, 100, 150 or 200)", default: 40., min: 20., max: 200., step: 10., integer: true },
    len("smoothing", "Smoothing (SMA length)", 10.)];
const NNH: &[ParamSpec] = &[ParamSpec { key: "span", label: "New high/low span (10, 40 or 50 bars)", default: 10., min: 10., max: 50., step: 10., integer: true },
    len("smoothing", "Moving average length", 10.)];
const OMEN: &[ParamSpec] = &[real("threshold", "Highs and lows each above this % of advances + declines", 2.8, 0.1, 20., 0.1)];
const SMOOTH: &[ParamSpec] = &[len("smoothing", "Signal (SMA length)", 10.)];

#[allow(clippy::too_many_arguments)]
const fn defp(id: &'static str, name: &'static str, params: &'static [ParamSpec], outputs: &'static [&'static str], definition: &'static str, first: &'static [usize], f: fn(&Bars, &Params) -> Output) -> IndicatorDef {
    IndicatorDef { id, name, category: CAT, params, outputs, placement: Placement::Pane, needs: B, definition, first, sparse: false, compute: Some(f), note: "" }
}
const fn def(id: &'static str, name: &'static str, outputs: &'static [&'static str], definition: &'static str, first: &'static [usize], f: fn(&Bars, &Params) -> Output) -> IndicatorDef {
    IndicatorDef { id, name, category: CAT, params: &[], outputs, placement: Placement::Pane, needs: B, definition, first, sparse: false, compute: Some(f), note: "" }
}
pub const DEFS: &[IndicatorDef] = &[
    def("breadth", "Market Breadth (raw)", &["advances", "declines", "unchanged", "adv_volume", "dec_volume", "unch_volume"],
        "advancing/declining/unchanged stocks and their volumes: in a portfolio, counted over the universe's members on each date; on one Indian instrument, over its index's members by date (NIFTY 50 for a stock); in the US, NYSE issues (daily only); NaN where nothing was counted", &[0, 0, 0, 0, 0, 0], breadth),
    def("adl", "Advance/Decline Line", &["adl"], "cumulative (advances − declines); a day without breadth is NaN and the total continues", &[0], adl),
    def("ad_ratio", "Advance/Decline Ratio", &["ratio"], "advances ÷ declines: in a portfolio, counted over the universe's members on each date; on one Indian instrument, over its index's members by date (NIFTY 50 for a stock); 50 when nothing declined, as the desk Advance Decline AFL; in the US, NYSE issues (zero declines → NaN)", &[0], ad_ratio),
    def("cvi", "Cumulative Volume Index", &["cvi"], "cumulative (advancing volume − declining volume); missing days NaN, total continues", &[0], cvi),
    def("trin", "TRIN (Arms Index)", &["trin"], "(advances/declines) / (advancing volume/declining volume); any zero → NaN", &[0], trin),
    // New 52-week highs and lows, counted over member stocks (StockCharts ChartSchool definitions): a member makes a new 52-week
    // high when its bar's high is above every high of the year of bars before it (252 daily, 52 weekly, 12 monthly, 4 quarterly,
    // 1 yearly bars; a member with less history does not count), a new low likewise with lows; issues = members with a bar.
    def("net_new_highs", "Net New 52-Week Highs", &["value"], "new 52-week highs − new 52-week lows, counted over member stocks (Indian index members by date, or a portfolio's universe)", &[0], net_new_highs),
    def("record_high_percent", "Record High Percent", &["value"], "StockCharts Record High Percent: 100·new 52-week highs ÷ (new highs + new lows), over member stocks; a bar with neither keeps the previous value (declared adaptation)", &[0], record_high_percent),
    def("high_low_index", "High-Low Index", &["value"], "StockCharts High-Low Index: 10-bar simple moving average of Record High Percent", &[9], high_low_index),
    def("high_low_percent", "High-Low Percent", &["value"], "StockCharts High-Low Percent: 100·(new 52-week highs − new 52-week lows) ÷ issues (member stocks with a bar), over member stocks", &[0], high_low_percent),
    def("new_highs_lows_volume", "New Highs-New Lows Volume", &["new_high_volume", "new_low_volume", "net"], "volume of the member stocks making new 52-week highs, of those making new 52-week lows, and their difference", &[0, 0, 0], new_highs_lows_volume),
    IndicatorDef { id: "percent_above_ma", name: "Percent Above Moving Average", category: CAT, params: MA_LENGTH, outputs: &["value"], placement: Placement::Pane, needs: B,
        definition: "StockCharts Percent Above Moving Average ($SPXA50R): 100·member stocks closing above their own n-bar simple moving average ÷ members that have that average; n = 20, 40, 50, 100, 150 or 200 bars of the chart's timeframe",
        first: &[0], sparse: false, compute: Some(percent_above_ma), note: "" },
    defp("pring_diffusion", "Pring's Diffusion Indicators", DIFFUSION, &["value"], "Martin Pring's diffusion indicator (StockCharts ChartSchool): member stocks closing above their 40-bar simple moving average, smoothed by a 10-bar simple moving average; as a percentage of the members that have the average (declared adaptation: ChartSchool counts a fixed basket)", &[9], pring_diffusion),
    defp("pring_net_new_highs", "Pring's Net New High Indicators", NNH, &["net", "ma"], "Martin Pring's net new highs (StockCharts ChartSchool): member stocks making a new 10-bar high less those making a new 10-bar low (spans 10, 40 or 50 bars, as ChartSchool's versions), with its 10-bar simple moving average", &[0, 9], pring_net_new_highs),
    defp("hindenburg_omen", "Hindenburg Omen", OMEN, &["signal"], "Hindenburg Omen, Tom McClellan's version: 1 on a bar where new 52-week highs and new 52-week lows each exceed 2.8% of advances + declines, highs are no more than twice the lows, the McClellan Oscillator (19/39-bar EMAs of advances − declines) is below zero and the index is above its close 50 bars earlier; else 0. Other published versions use 2.2% of issues: set the threshold", &[50], hindenburg_omen),
    defp("bullish_percent_index", "Bullish Percent Index", &[], &["value"], "StockCharts Bullish Percent Index: 100·member stocks on a point & figure buy signal ÷ members with a signal; 2% boxes, 3-box reversal, buy when an X column rises above the previous X column, sell when an O column falls below the previous O column; read on daily bars (declared adaptation: closes only, log-scale boxes)", &[0], bullish_percent_index),
    defp("pring_bottom_fisher", "Pring's Bottom Fisher", SMOOTH, &["fisher", "signal"], "Martin Pring's Bottom Fisher (StockCharts ChartSchool): member stocks whose daily KST(10,15,20,30; 10,10,10,15) is in spring (below zero and rising) less those in winter (below zero and falling), plotted so it rises with the market, with a 10-bar simple moving average signal; as a percentage of the members with a KST, rising/falling against the previous bar (declared adaptations)", &[0, 9], pring_bottom_fisher),
];

#[cfg(test)]
mod tests {
    use crate::lab::bars::{Bars, Breadth};
    use crate::lab::catalogue::{get, run, Params};
    use crate::lab::resample::Tf;
    use crate::lab::rules::SeriesRef;
    use crate::lab::series::{series, Cache, Frames};
    use crate::lab::testdata::{assert_series, close_eq, closes, compiles, cut, go, walk, with_breadth};
    const N: f64 = f64::NAN;
    fn bars4() -> Bars {
        let mut b = closes(&[1.; 4]);
        b.breadth = Some(Breadth { adv: vec![100., N, 200., 150.], dec: vec![50., 60., 100., 150.], unch: vec![5.; 4],
            adv_vol: vec![1000., N, 3000., 2000.], dec_vol: vec![500., 600., 1000., 4000.], unch_vol: vec![N; 4], ..Default::default() });
        b
    }
    #[test] fn breadth_gaps_stay_nan_and_cumulative_lines_continue() {
        let b = bars4();
        assert_series(&go("adl", &b, &[])[0], &[50., N, 150., 150.]);
        assert_series(&go("ad_ratio", &b, &[])[0], &[2., N, 2., 1.]);
        assert_series(&go("cvi", &b, &[])[0], &[500., N, 2500., 500.]);
        assert_series(&go("trin", &b, &[])[0], &[1., N, 2. / 3., 2.]);
        let raw = go("breadth", &b, &[]);
        assert_eq!(raw.len(), 6);
        assert_series(&raw[0], &[100., N, 200., 150.]);
        assert_series(&raw[5], &[N; 4]);
    }
    #[test] fn new_high_low_and_moving_average_breadth_follow_stockcharts() {
        let mut b = closes(&[1.; 4]);
        let m = crate::lab::bars::Members { new_high: vec![4., 0., 0., 2.], new_low: vec![1., 0., 3., 2.], new_high_vol: vec![40., 0., 0., 20.], new_low_vol: vec![10., 0., 30., 20.],
            issues: vec![50., 50., 0., 40.], above: vec![vec![10., 0., N, 20.]; 6], with_ma: vec![vec![40., 0., N, 40.]; 6], ..Default::default() };
        b.breadth = Some(Breadth { members: Some(Box::new(m)), ..Default::default() });
        assert_series(&go("net_new_highs", &b, &[])[0], &[3., 0., -3., 0.]);
        assert_series(&go("record_high_percent", &b, &[])[0], &[80., 80., 0., 50.]); // StockCharts' example: 4 highs, 1 low → 80; none → kept
        assert_series(&go("high_low_percent", &b, &[])[0], &[6., 0., N, 0.]);
        let v = go("new_highs_lows_volume", &b, &[]);
        assert_series(&v[2], &[30., 0., -30., 0.]);
        assert_series(&go("percent_above_ma", &b, &[("length", 200.)])[0], &[25., N, N, 50.]);
        assert_eq!(run(&get("percent_above_ma").unwrap(), &b, &[("length".to_string(), 30.)].into_iter().collect()).unwrap_err(), "length must be 20, 40, 50, 100, 150 or 200");
        let hli = go("high_low_index", &with_breadth(walk(40, 3, true)), &[]);
        assert!(hli[0][..9].iter().all(|v| v.is_nan()) && hli[0][9].is_finite());
        // the NYSE file has no member counts
        let mut us = closes(&[1.; 4]);
        us.breadth = Some(Breadth { adv: vec![1.; 4], ..Default::default() });
        assert_eq!(run(&get("net_new_highs").unwrap(), &us, &Params::new()).unwrap_err(), "needs member breadth");
    }
    #[test] fn pring_hindenburg_and_bullish_percent_follow_their_definitions() {
        let n = 60;
        let mut b = closes(&(0..n).map(|i| 100. + i as f64).collect::<Vec<f64>>()); // index rising: above its close 50 bars earlier
        let v = |x: f64| vec![x; n];
        let mut m = crate::lab::bars::Members { new_high: v(3.), new_low: v(2.), issues: v(50.), above: vec![v(30.); 6], with_ma: vec![v(40.); 6],
            span_high: vec![v(7.); 3], span_low: vec![v(2.); 3], pnf_buy: v(15.), pnf_with: v(50.), kst_winter: v(10.), kst_spring: v(4.), kst_with: v(40.), ..Default::default() };
        m.above[1][59] = 20.; // 40-bar SMA (index 1): 50% on the last bar
        let mut dec: Vec<f64> = (0..n).map(|i| 30. + 0.2 * i as f64).collect(); dec[0] = N; // declines growing: McClellan Oscillator below zero
        b.breadth = Some(Breadth { adv: v(20.), dec, members: Some(Box::new(m)), ..Default::default() });
        let d = go("pring_diffusion", &b, &[]);
        assert!(d[0][8].is_nan() && close_eq(d[0][58], 75.) && close_eq(d[0][59], 72.5), "10-bar SMA of 75 … 50: {:?}", &d[0][57..]);
        let h = go("pring_net_new_highs", &b, &[("span", 40.)]);
        assert_series(&h[0][..3], &[5., 5., 5.]);
        assert!(h[1][8].is_nan() && h[1][9] == 5.);
        assert_eq!(run(&get("pring_net_new_highs").unwrap(), &b, &[("span".to_string(), 20.)].into_iter().collect()).unwrap_err(), "span must be 10, 40 or 50");
        // 3 highs and 2 lows of at most 61.8 advances + declines: both above 2.8% (1.73), highs ≤ 2× lows, oscillator < 0, index up → 1 from bar 50
        let o = &go("hindenburg_omen", &b, &[])[0];
        assert!(o[49].is_nan() && o[50] == 1. && o[59] == 1.);
        assert_eq!(go("hindenburg_omen", &b, &[("threshold", 5.)])[0][50], 0., "2 lows are not above 5% of 60");
        assert_series(&go("bullish_percent_index", &b, &[])[0][..2], &[30., 30.]);
        let f = go("pring_bottom_fisher", &b, &[]);
        assert_series(&f[0][..2], &[-15., -15.]); // 100·(4 spring − 10 winter)/40
        assert!(f[1][8].is_nan() && f[1][9] == -15.);
    }
    #[test] fn india_ad_ratio_counts_only_the_index_members() {
        let mut b = bars4();
        b.breadth.as_mut().unwrap().members_required = true;
        assert_eq!(run(&get("ad_ratio").unwrap(), &b, &Params::new()).unwrap_err(), "needs index member breadth");
        assert_series(&go("adl", &b, &[])[0], &[50., N, 150., 150.]); // the other breadth lines stay exchange-wide
        b.breadth.as_mut().unwrap().members_ratio = Some(vec![1.27, N, 0.5, 50.]);
        assert_series(&go("ad_ratio", &b, &[])[0], &[1.27, N, 0.5, 50.]);
    }
    #[test] fn breadth_needs_daily_market_data() {
        assert_eq!(run(&get("adl").unwrap(), &closes(&[1., 2.]), &Params::new()).unwrap_err(), "needs breadth");
        let fr = Frames::new(with_breadth(walk(60, 3, true)));
        let r = |tf| SeriesRef { id: "adl".into(), params: Params::new(), tf, out: 0, offset: 0, foreign: Default::default(), formula: None };
        assert!(series(&fr, &mut Cache::new(), &r(Tf::D)).is_ok());
        for tf in [Tf::W, Tf::M] {
            let e = series(&fr, &mut Cache::new(), &r(tf)).unwrap_err();
            assert_eq!(e.status(), "needs_data");
            assert!(e.message().contains("breadth"), "{}", e.message());
        }
    }
    #[test] fn breadth_family_is_causal_finite_and_reachable() {
        let full = with_breadth(walk(400, 11, true));
        for id in ["breadth", "adl", "ad_ratio", "cvi", "trin", "net_new_highs", "record_high_percent", "high_low_index", "high_low_percent", "new_highs_lows_volume", "percent_above_ma",
                   "pring_diffusion", "pring_net_new_highs", "hindenburg_omen", "bullish_percent_index", "pring_bottom_fisher"] {
            let d = get(id).unwrap();
            let want = run(&d, &full, &Params::new()).unwrap();
            for c in [150usize, 271, 399] {
                let got = run(&d, &cut(&full, c), &Params::new()).unwrap();
                for (k, s) in got.iter().enumerate() { for i in 0..c { assert!(close_eq(s[i], want[k][i]), "{id}.{k} bar {i}"); } }
            }
            for (k, s) in want.iter().enumerate() { assert!(s[d.first[k]..].iter().all(|v| v.is_finite()), "{id}: synthetic breadth has no gaps"); }
            compiles(id, d.outputs[d.outputs.len() - 1]).unwrap();
        }
    }
}
