//! Community versions of indicators whose owners publish no formula (2026-12-23); each definition names its author and says so.
use super::bars::Bars;
use super::catalogue::{int, len, n, p, real, IndicatorDef, Needs, Output, ParamSpec, Params, Placement};
use super::ta::{self, NA};

#[allow(clippy::too_many_arguments)]
const fn def(id: &'static str, name: &'static str, category: &'static str, params: &'static [ParamSpec], outputs: &'static [&'static str], placement: Placement,
             needs: Needs, definition: &'static str, first: &'static [usize], f: fn(&Bars, &Params) -> Output) -> IndicatorDef {
    IndicatorDef { id, name, category, params, outputs, placement, needs, definition, first, sparse: true, compute: Some(f), note: "" }
}
const PR: Placement = Placement::Price;
const PN: Placement = Placement::Pane;
const NO: Needs = Needs::NONE;
const VOL: Needs = Needs { volume: true, ..Needs::NONE };
const LATE: usize = usize::MAX;

fn map(b: &Bars, f: impl FnMut(usize) -> f64) -> Vec<f64> { (0..b.len()).map(f).collect() }
fn flag(x: bool) -> f64 { if x { 1. } else { 0. } }

const RB: &[ParamSpec] = &[int("length", "Pattern bars", 30., 20., 200.), real("edge", "Largest difference of the two rims (%)", 2., 0.1, 50., 0.1), real("breakout", "Close above the rim by (%)", 0.05, 0., 10., 0.05)];
fn chart_rounding_bottom(b: &Bars, prm: &Params) -> Output {
    let (len, edge, brk) = (n(prm, "length"), p(prm, "edge"), p(prm, "breakout"));
    let half = len / 2;
    let (h, l) = (ta::highest(&b.high, half), ta::lowest(&b.low, len));
    let mut out = vec![vec![NA; b.len()]; 3];
    for i in len..b.len() {
        let (left, right, low) = (h[i - half], h[i - 1], l[i - 1]);
        let rim = left.max(right);
        let central = (0..len).find(|k| b.low[i - 1 - k] == low).is_some_and(|k| k >= len / 4 && k <= len * 3 / 4);
        let shape = central && left > 0. && (left - right).abs() / left * 100. <= edge && rim > low;
        out[0][i] = flag(shape && b.close[i] > rim * (1. + brk / 100.));
        if shape { out[1][i] = rim; out[2][i] = low; }
    }
    Ok(out)
}

const TL: &[ParamSpec] = &[int("left", "Pivot: bars before", 100., 1., 500.), int("right", "Pivot: bars after", 15., 1., 500.)];
fn auto_trendlines(b: &Bars, prm: &Params) -> Output {
    let (l, r, c) = (n(prm, "left"), n(prm, "right"), &b.close);
    let line = |x: &[f64], high: bool| -> Vec<f64> {
        let pv = super::price::pivots(x, l, r, high);
        let (mut old, mut new) = ((0., NA), (0., NA)); // the last two confirmed pivots: (bar, price)
        (0..x.len()).map(|i| {
            if !pv[i].is_nan() { old = new; new = ((i - r) as f64, pv[i]); }
            new.1 + (new.1 - old.1) / (new.0 - old.0) * (i as f64 - new.0)
        }).collect()
    };
    let (res, sup) = (line(&b.high, true), line(&b.low, false));
    let up = map(b, |i| flag(i > 0 && c[i] > res[i] && c[i - 1] <= res[i - 1]));
    let dn = map(b, |i| flag(i > 0 && c[i] < sup[i] && c[i - 1] >= sup[i - 1]));
    Ok(vec![res, sup, up, dn])
}

struct Zone { top: f64, bottom: f64, delta: f64 }
const SD: &[ParamSpec] = &[len("atr", "ATR length", 200.), real("mult", "Zone height (× ATR)", 2., 0.1, 20., 0.1), len("average", "Volume average (bars)", 1000.),
    int("wait", "Bars before the next zone of the same side", 14., 1., 500.), int("keep", "Zones kept per side", 5., 1., 50.)];
fn supply_demand_zones(b: &Bars, prm: &Params) -> Output {
    let v = b.volume.as_ref().ok_or_else(|| "needs volume".to_string())?;
    let (mult, win, wait, keep) = (p(prm, "mult"), n(prm, "average"), n(prm, "wait"), n(prm, "keep"));
    let atr = ta::rma(&ta::tr(b, true), n(prm, "atr"));
    // running (sum, count) of the volume; a bar without volume adds nothing
    let mut run = vec![(0f64, 0f64)];
    for x in v { let (s, k) = run[run.len() - 1]; run.push(if x.is_nan() { (s, k) } else { (s + x, k + 1.) }); }
    let busy = |i: usize| { let (a, z) = (run[i + 1], run[(i + 1).saturating_sub(win)]); v[i] * (a.1 - z.1) > a.0 - z.0 };
    let candle = |i: usize| if b.close[i] > b.open[i] { 1. } else if b.close[i] < b.open[i] { -1. } else { 0. };
    let mut zones: [Vec<Zone>; 2] = [Vec::new(), Vec::new()]; // supply, demand
    let mut next = [0usize; 2]; // first bar on which the side may form a zone again
    let mut out = vec![vec![NA; b.len()]; 7];
    for i in 0..b.len() {
        let c = b.close[i];
        out[6][i] = 0.;
        for (k, s) in [(0usize, -1f64), (1, 1.)] {
            if i >= next[k] && i >= 3 && !atr[i].is_nan() && (0..3).all(|j| candle(i - j) == s) && busy(i - 1) {
                if let Some(j) = (3..=i.min(5)).find(|&j| candle(i - j) == -s) {
                    let delta: f64 = (0..j).map(|q| v[i - q] * if candle(i - q) == s { s } else { -s }).sum();
                    let a = mult * atr[i];
                    let (top, bottom) = if k == 0 { (b.low[i - j] + a, b.low[i - j]) } else { (b.high[i - j], b.high[i - j] - a) };
                    zones[k].push(Zone { top, bottom, delta });
                    next[k] = i + wait;
                    out[6][i] = s;
                }
            }
            zones[k].retain(|z| if k == 0 { !(c > z.top) } else { !(c < z.bottom) });
            let edges: Vec<f64> = zones[k].iter().map(|z| if k == 0 { z.top } else { z.bottom }).collect();
            zones[k].retain(|z| !edges.iter().any(|&e| e > z.bottom && e < z.top));
            if zones[k].len() > keep { zones[k].remove(0); }
            let near = zones[k].iter().min_by(|x, y| if k == 0 { x.bottom.total_cmp(&y.bottom) } else { y.top.total_cmp(&x.top) });
            if let Some(z) = near { out[3 * k][i] = z.top; out[3 * k + 1][i] = z.bottom; out[3 * k + 2][i] = z.delta; }
        }
    }
    Ok(out)
}

const OB: &[ParamSpec] = &[int("bars", "Candles in a row after the block", 5., 1., 50.), real("move", "Smallest move (%)", 0., 0., 100., 0.1), int("wicks", "Block edge (0 open, 1 high/low)", 0., 0., 1.)];
fn order_blocks(b: &Bars, prm: &Params) -> Output {
    let (k, least, wicks) = (n(prm, "bars"), p(prm, "move"), p(prm, "wicks") == 1.);
    let (o, h, l, c) = (&b.open, &b.high, &b.low, &b.close);
    let (mut bull, mut bear) = ((NA, NA), (NA, NA)); // (top, bottom)
    let mut out = vec![vec![NA; b.len()]; 7];
    for i in 0..b.len() {
        out[6][i] = 0.;
        if i > k {
            let j = i - k - 1; // the block; the candles after it are j + 1 ..= i - 1
            let far = (c[j] - c[i - 1]).abs() / c[j] * 100. >= least;
            let all = |s: f64| (j + 1..i).all(|q| (c[q] - o[q]) * s > 0.);
            if far && c[j] < o[j] && all(1.) { bull = (if wicks { h[j] } else { o[j] }, l[j]); out[6][i] = 1.; }
            if far && c[j] > o[j] && all(-1.) { bear = (h[j], if wicks { l[j] } else { o[j] }); out[6][i] = -1.; }
        }
        for (at, z) in [(0, bull), (3, bear)] { out[at][i] = z.0; out[at + 1][i] = z.1; out[at + 2][i] = (z.0 + z.1) / 2.; }
    }
    Ok(out)
}

/// Adds the bar's signal to the swing points (side, price, bar). On the same side only a further price counts, and it replaces the old point.
fn swing(pts: &mut Vec<(f64, f64, usize)>, up: f64, dn: f64, b: &Bars, i: usize) {
    let (s, x) = if up > dn && up > 0. { (1., b.high[i]) } else if dn > up && dn > 0. { (-1., b.low[i]) } else { return };
    if let Some(&(side, price, _)) = pts.last() {
        if side == s { if (x - price) * s <= 0. { return; } pts.pop(); }
    }
    pts.push((s, x, i));
}
fn barros_swings(b: &Bars, prm: &Params) -> Output {
    let len = n(prm, "length");
    let (hh, ll) = (ta::highest(&b.high, len), ta::lowest(&b.low, len));
    let (mut one, mut big): (Vec<(f64, f64, usize)>, Vec<(f64, f64, usize)>) = (Vec::new(), Vec::new());
    let mut out = vec![vec![NA; b.len()]; 4];
    for i in 1..b.len() {
        swing(&mut one, b.high[i] - b.high[i - 1], b.low[i - 1] - b.low[i], b, i);
        if i < len { continue; }
        let mut v = one.iter().rev().filter(|q| q.2 < i).map(|q| q.1);
        let ten = if let (Some(x), Some(y)) = (v.next(), v.next()) { (x - y).abs() * 10. / 100. } else { 0. };
        swing(&mut big, b.high[i] - (hh[i - 1] + ten), (ll[i - 1] - ten) - b.low[i], b, i); // the script's order, so exact ties round the same
        let Some((&(side, price, _), done)) = big.split_last() else { continue };
        let last = |s: f64| done.iter().rev().find(|q| q.0 == s).map_or(NA, |q| q.1);
        out[0][i] = side;
        out[1][i] = price;
        out[2][i] = last(1.);
        out[3][i] = last(-1.);
    }
    Ok(out)
}

const XOV: &[ParamSpec] = &[int("columns", "Columns averaged", 20., 1., 200.), int("mode", "Box size (0 ATR, 1 fixed points, 2 % of close)", 2., 0., 2.), len("length", "ATR length (mode 0)", 14.),
    real("box", "Box size (points, mode 1)", 1., 0.0001, 1e9, 0.0001), real("percent", "Box size (%, mode 2)", 1., 0.001, 100., 0.001),
    int("reversal", "Reversal (boxes)", 3., 1., 5.), int("source", "Price (0 close, 1 high/low)", 0., 0., 1.)];
fn xo_volatility(b: &Bars, prm: &Params) -> Output {
    let mut q = prm.clone();
    q.insert("step_back".into(), 0.);
    let (o, cols) = (super::x_timeless::pnf(b, &q)?, n(prm, "columns"));
    let (mut done, mut avg): (Vec<f64>, f64) = (Vec::new(), NA); // boxes of every finished column
    let mut out = vec![vec![NA; b.len()]; 2];
    for i in 1..b.len() {
        if o[4][i] == 1. {
            done.push(o[3][i - 1]);
            if done.len() >= cols { avg = done[done.len() - cols..].iter().sum::<f64>() / cols as f64; }
        }
        out[0][i] = avg;
        out[1][i] = done.last().copied().unwrap_or(NA);
    }
    Ok(out)
}

fn harmonic_oscillator(b: &Bars, prm: &Params) -> Output {
    let (len, c) = (n(prm, "length"), &b.close);
    let a = ta::ema(&map(b, |i| if i < 2 { NA } else { (c[i] - c[i - 1]) - (c[i - 1] - c[i - 2]) }), len);
    let (mut t, mut s) = (NA, NA); // both keep their last value when the divisor is 0
    let per = map(b, |i| {
        if a[i].is_nan() { return NA; }
        if a[i] != 0. { t = 2. * std::f64::consts::PI * ((c[i] - c[i - 1]) / a[i]).abs().sqrt(); }
        t
    });
    let (vp, tp) = (ta::ema(&map(b, |i| if i > 0 && c[i] > c[i - 1] { per[i] } else { -per[i] }), len), ta::ema(&per, len));
    let sho = map(b, |i| {
        if tp[i].is_nan() { return NA; }
        if tp[i] != 0. { s = 100. * vp[i] / tp[i]; }
        s
    });
    let sig = ta::sma(&sho, n(prm, "signal"));
    Ok(vec![sho, sig])
}

const PF: &str = "Price functions";
pub const DEFS: &[IndicatorDef] = &[
    def("chart_rounding_bottom", "Rounding Bottom (Jos-ProTrader, community detector)", "Chart patterns", RB, &["signal", "rim", "low"], PR, NO,
        "Community version by Jos-ProTrader (TradingView), not the StockCharts or Bulkowski definition; neither gives a numeric rule. In the 30 bars before today, the highest high of the older half and of the newer half differ by 2% or less, and the lowest low lies in the middle (7 to 22 bars before yesterday). signal 1 = today's close is more than 0.05% above the higher of the two highs. It does not test for a round shape, so a V also passes. rim and low = the breakout level and the pattern low on every bar where the shape is valid. Our choices: the 2% is entered directly (the script writes it as 0.20 × 10), of equal lows the latest counts, any depth above zero is enough (the script asks for one price step), and the rounding top is left out",
        &[30, LATE, LATE], chart_rounding_bottom),
    def("auto_trendlines", "Auto trendlines (BacktestRookies, community version)", "Drawings & display", TL, &["resistance", "support", "long_break", "short_break"], PR, NO,
        "Community version by BacktestRookies (TradingView, Automatic Trendlines), not TradingView's own Auto trendlines tool, which picks its lines by other rules. resistance = the straight line through the last two pivot highs, support = the same through the last two pivot lows, both extended to today. A pivot is the highest high (lowest low) of the 100 bars before it and the 15 bars after it, so it is used only 15 bars later. long_break 1 = the close crosses above resistance, short_break 1 = the close crosses below support. There is no test of slope or of the number of touches. A new pivot moves the line, which can also cause a break on that bar",
        &[LATE, LATE, 0, 0], auto_trendlines),
    def("supply_demand_zones", "Supply and Demand Zones (BigBeluga, community version)", PF, SD, &["supply_top", "supply_bottom", "supply_delta", "demand_top", "demand_bottom", "demand_delta", "new_zone"], PR, VOL,
        "Community version after BigBeluga (TradingView); no official definition exists and other scripts differ. Supply: three falling candles in a row, the middle one with more volume than its 1,000-bar average; the zone starts at the low of the last rising candle before them (at most 5 bars back) and is 2 × ATR(200) high. Demand is the mirror image, down from the high of the last falling candle. A side waits 14 bars before its next zone. A supply zone ends when a close is above its top, a demand zone when a close is below its bottom. A zone is dropped when the outer edge of another zone of its side lies inside it, and the newest 5 per side are kept. delta = volume of rising minus falling candles since the starting candle; a candle that closes at its open counts as plus for supply and minus for demand, as in the script. new_zone 1 = new demand, −1 = new supply. A zone counts from the bar that completes it, while the script draws it 3 to 5 bars further back. Our choices: the output shows the zone nearest to the price (lowest supply, highest demand), and the list mistakes of the script are not copied, so rare cases differ",
        &[LATE, LATE, LATE, LATE, LATE, LATE, 0], supply_demand_zones),
    def("order_blocks", "Order Block Finder (wugamlo, community version)", PF, OB, &["bull_top", "bull_bottom", "bull_middle", "bear_top", "bear_bottom", "bear_middle", "signal"], PR, NO,
        "Community version: Order Block Finder by wugamlo (TradingView). Order blocks have no owner and no single definition; other scripts also ask for a break of a swing high or low. Bullish block = a falling candle followed by 5 rising candles in a row, from its open down to its low. Bearish block = a rising candle followed by 5 falling ones, from its high down to its open. signal 1 = new bullish block, −1 = new bearish block, given on the bar after the fifth candle, as in the script, which draws it back on the block itself. The latest block of each side stays until a newer one replaces it; there is no rule for a used block",
        &[LATE, LATE, LATE, LATE, LATE, LATE, 0], order_blocks),
    def("barros_swings", "Barros Swings (Walter Choy, community version)", PF, &[len("length", "Swing length", 18.)], &["direction", "point", "swing_high", "swing_low"], PR, NO,
        "Community version by Walter Choy (MetaTrader 4, 2009), not Ray Barros's own rule or Optuma's tool, which nests swings of 3, 5 and 18 bars. An up swing starts when the high passes the highest high of the previous 18 bars by more than 10% of the last one-bar swing, a down swing when the low passes the lowest low in the same way; if both happen, the larger excess decides. direction 1 = up, −1 = down. point = the furthest price of the running swing, which still moves. swing_high and swing_low = the last finished ones, known only when the opposite swing starts. Our choices: the script filters old bars with one-bar swings that later bars have changed, ours uses only what was known on the day; and there is no direction before the first real signal",
        &[LATE, LATE, LATE, LATE], barros_swings),
    def("xo_volatility", "XO Volatility as Column XO (OrcChieftain, community version)", PF, XOV, &["value", "last_column"], PN, NO,
        "Community version: Column XO by OrcChieftain (TradingView), after an idea of Prashant Shah. It is not proven to be Definedge's XO Volatility, whose formula is not published. value = the average number of boxes in the last 20 point and figure columns, last_column = the boxes of the latest one; tall columns = high volatility. Our choices: only finished columns count, so a value never changes later, and the columns come from daily prices with a box of 1% of the close and a 3-box reversal",
        &[LATE, LATE], xo_volatility),
    def("harmonic_oscillator", "Simple Harmonic Oscillator (community version)", "Momentum", &[len("length", "Length", 14.), len("signal", "Signal length", 3.)], &["sho", "signal"], PN, NO,
        "Community version: Simple Harmonic Oscillator by UnknownUnicorn170838 (TradingView), an idea credited to Akram El Sherbini. It is not proven to be the study listed elsewhere as Harmonic Oscillator. Speed = today's change of the close, acceleration = the 14-bar exponential average of the change of that change, period = 2π × √|speed ÷ acceleration|. sho = 100 × the 14-bar exponential average of the period, counted negative on days that do not close higher, ÷ the same average without signs: −100 to 100, guides 40 and −40. signal = its 3-bar simple average. The value jumps when the acceleration is close to zero. Our choice: when a divisor is exactly zero, the last value stays",
        &[28, 30], harmonic_oscillator),
];
/// (id, platform names, AmiBroker names): the rows of the placeholders these entries replace.
pub const SOURCES: &[(&str, &str, &str)] = &[
    ("chart_rounding_bottom", "TradingView (community): rounding bottom by Jos-ProTrader", ""),
    ("auto_trendlines", "TradingView (community): auto trendlines by BacktestRookies", ""),
    ("supply_demand_zones", "TradingView (community): Supply and Demand by BigBeluga", ""),
    ("order_blocks", "TradingView (community): Order Block Finder by wugamlo", ""),
    ("barros_swings", "MetaTrader 4 (community): Barros Swing by Walter Choy", ""),
    ("xo_volatility", "TradingView (community): XO column count by OrcChieftain, after Prashant Shah", ""),
    ("harmonic_oscillator", "TradingView (community): Simple Harmonic Oscillator by UnknownUnicorn170838", ""),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab::testdata::{assert_series, closes, from_ohlc, go, walk};
    const N: f64 = NA;

    #[test] fn rounding_bottom_needs_even_rims_a_central_low_and_a_breakout() {
        // a bowl from 109.5 to 100.5 and back over 20 bars: older rim 108.5, newer 109.5 (0.92% apart), low 9 bars before yesterday
        let bowl = |last: f64| { let mut c: Vec<f64> = (0..20).map(|k| 100. + (k as f64 - 9.5).abs()).collect(); c.push(last); closes(&c) };
        let set = [("length", 20.)];
        let o = go("chart_rounding_bottom", &bowl(110.), &set);
        assert!(o[0][19].is_nan());
        assert_eq!((o[0][20], o[1][20], o[2][20]), (1., 109.5, 100.5));
        let o = go("chart_rounding_bottom", &bowl(109.55), &set); // above the rim, but by less than 0.05%
        assert_eq!((o[0][20], o[1][20]), (0., 109.5));
        let o = go("chart_rounding_bottom", &bowl(110.), &[("length", 20.), ("edge", 0.5)]);
        assert!(o[0][20] == 0. && o[1][20].is_nan());
        let rise: Vec<f64> = (0..21).map(|k| 100. + 0.1 * k as f64).collect(); // the low is the oldest bar
        assert_eq!(go("chart_rounding_bottom", &closes(&rise), &set)[0][20], 0.);
    }
    #[test] fn trendlines_wait_for_the_second_confirmed_pivot() {
        // highs 5 (bar 1) and 4 (bar 3, known on bar 4): −0.5 a bar; lows 2 (bar 2) and 1 (bar 4, known on bar 5)
        let o = go("auto_trendlines", &closes(&[1., 5., 2., 4., 1., 3.5]), &[("left", 1.), ("right", 1.)]);
        assert_series(&o[0], &[N, N, N, N, 3.5, 3.]); assert_series(&o[1], &[N, N, N, N, N, 0.5]);
        assert_series(&o[2], &[0., 0., 0., 0., 0., 1.]); assert_series(&o[3], &[0.; 6]);
    }
    #[test] fn zones_form_on_the_third_candle_and_end_on_a_close_beyond() {
        let rows = [(10., 10., 9., 9.), (9., 10., 9., 10.), (10., 11., 10., 11.), (11., 12., 11., 12.), (12., 13., 12., 13.), (13., 13., 7., 7.5)];
        let set = [("atr", 1.)];
        let vols = Some(vec![1., 1., 5., 1., 1., 1.]);
        let mut b = from_ohlc(&rows);
        b.volume = vols.clone();
        let o = go("supply_demand_zones", &b, &set); // from the high 10 of bar 0, 2 × true range 1 down
        assert_series(&o[3], &[N, N, N, 10., 10., N]); assert_series(&o[4], &[N, N, N, 8., 8., N]); assert_series(&o[5], &[N, N, N, 7., 7., N]);
        assert_series(&o[6], &[0., 0., 0., 1., 0., 0.]); assert_series(&o[0], &[N; 6]);
        let mut b = from_ohlc(&rows.map(|(o, h, l, c)| (20. - o, 20. - l, 20. - h, 20. - c)));
        b.volume = vols;
        let o = go("supply_demand_zones", &b, &set);
        assert_series(&o[0], &[N, N, N, 12., 12., N]); assert_series(&o[1], &[N, N, N, 10., 10., N]); assert_series(&o[2], &[N, N, N, -7., -7., N]);
        assert_series(&o[6], &[0., 0., 0., -1., 0., 0.]);
    }
    #[test] fn live_zones_hold_the_close_and_each_side_waits() {
        let b = walk(1500, 3, true);
        let o = go("supply_demand_zones", &b, &[("atr", 14.)]);
        for i in 0..b.len() { assert!(!(b.close[i] > o[0][i]) && !(b.close[i] < o[4][i]), "bar {i}"); }
        for s in [1., -1.] {
            let at: Vec<usize> = (0..b.len()).filter(|&i| o[6][i] == s).collect();
            assert!(at.len() > 5 && at.windows(2).all(|w| w[1] - w[0] >= 14));
        }
    }
    #[test] fn order_blocks_start_on_the_bar_after_the_run() {
        let b = from_ohlc(&[(10., 11., 8., 9.), (9., 10.5, 9., 10.), (10., 12., 10., 11.), (11., 13., 11., 12.), (12., 12., 10., 11.), (11., 11., 9., 10.), (10., 10., 10., 10.)]);
        let o = go("order_blocks", &b, &[("bars", 2.)]);
        assert_series(&o[0], &[N, N, N, 10., 10., 10., 10.]); assert_series(&o[1], &[N, N, N, 8., 8., 8., 8.]); assert_series(&o[2], &[N, N, N, 9., 9., 9., 9.]);
        assert_series(&o[3], &[N, N, N, N, N, N, 13.]); assert_series(&o[4], &[N, N, N, N, N, N, 11.]); assert_series(&o[6], &[0., 0., 0., 1., 0., 0., -1.]);
        let o = go("order_blocks", &b, &[("bars", 2.), ("wicks", 1.)]);
        assert_eq!((o[0][3], o[4][6]), (11., 11.));
        assert!(go("order_blocks", &b, &[("bars", 2.), ("move", 25.)])[6].iter().all(|x| *x == 0.)); // 9 → 11 is 22.2%, 12 → 10 is 16.7%
    }
    #[test] fn barros_swings_turn_past_the_range_plus_a_tenth() {
        let b = from_ohlc(&[(10., 8.), (12., 9.), (11., 6.), (13., 7.), (14., 8.), (13.5, 5.5), (14.5, 6.)].map(|(h, l)| (h, h, l, l)));
        let o = go("barros_swings", &b, &[("length", 2.)]);
        // bar 3: 13 > 12 + 0.1·(12 − 6); bar 6: 14.5 < 14 + 0.1·(14 − 5.5), no turn
        assert_series(&o[0], &[N, N, -1., 1., 1., -1., -1.]); assert_series(&o[1], &[N, N, 6., 13., 14., 5.5, 5.5]);
        assert_series(&o[2], &[N, N, N, N, N, 14., 14.]); assert_series(&o[3], &[N, N, N, 6., 6., 6., 6.]);
    }
    #[test] fn xo_volatility_averages_finished_columns() {
        // boxes per column: 1 (the first), 5 (11 to 15), 5 (14 to 10), then a new X column
        let o = go("xo_volatility", &closes(&[10., 13., 15., 12., 10., 13.]), &[("mode", 1.), ("columns", 2.)]);
        assert_series(&o[0], &[N, N, N, 3., 3., 5.]); assert_series(&o[1], &[N, 1., 1., 5., 5., 5.]);
    }
    #[test] fn harmonic_oscillator_by_hand() {
        // acceleration −1, 5/3, −1/9 on bars 3 to 5; periods 1, √1.2, 3 (× 2π, which cancels), the first one negative
        let o = go("harmonic_oscillator", &closes(&[10., 11., 13., 12., 14., 15.]), &[("length", 2.), ("signal", 2.)]);
        let r = 1.2f64.sqrt();
        let (x, y) = (100. * (r - 1.) / (r + 1.), 100. * ((r - 1.) / 6. + 2.) / ((r + 1.) / 6. + 2.));
        assert_series(&o[0], &[N, N, N, N, x, y]); assert_series(&o[1], &[N, N, N, N, N, (x + y) / 2.]);
        let o = go("harmonic_oscillator", &walk(200, 5, false), &[]);
        assert_eq!([0, 1].map(|k| o[k].iter().position(|v| !v.is_nan())), [Some(28), Some(30)]);
        assert!(o[0][28..].iter().all(|v| v.abs() <= 100. + 1e-9));
        assert!(go("harmonic_oscillator", &closes(&[7.; 20]), &[("length", 2.)])[0].iter().all(|v| v.is_nan())); // never a first period
    }
}
