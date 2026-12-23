//! Advances/declines counted over member stocks, the way AmiBroker's ~Advances/~Declines composites are built by
//! scanning a watchlist (the desk "Advance Decline" AFL): a stock advances when its bar closes above its own previous
//! bar and declines when below; volumes add up the same way, on daily, weekly, monthly, quarterly and yearly bars.
//! A portfolio counts the members of the universe it tests, each on the dates it is in the list; one Indian
//! instrument counts its own index's members by date (C&P lists; NIFTY 50 for a stock).
use super::bars::{Bars, Breadth};
use super::resample::{key, Tf};
use super::series::Frames;
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

/// Columns per period: 0-5 advances, declines, unchanged and their volumes (A/D, counted from a member's second bar);
/// 6-9 new 52-week highs, new 52-week lows and their volumes; 10 issues (members with a bar); then, from ABOVE, members closing
/// above their n-bar simple moving average and members that have it (n in MA_LENGTHS); new n-bar highs and lows (n in SPANS);
/// members on a point & figure buy signal and members with a signal; members in KST winter, in spring, and with a KST.
pub const COLS: usize = KST + 3;
/// The moving-average lengths offered (StockCharts publishes 20, 50, 150 and 200; Pring's diffusion indicators use 40 and 50).
pub const MA_LENGTHS: [usize; 6] = [20, 40, 50, 100, 150, 200];
/// Pring's net new high spans (ChartSchool: 10 and 50 bars for commodities, 40 for bonds and global markets).
pub const SPANS: [usize; 3] = [10, 40, 50];
const ABOVE: usize = 11;
const WITH: usize = ABOVE + MA_LENGTHS.len();
const SPAN_HI: usize = WITH + MA_LENGTHS.len();
const SPAN_LO: usize = SPAN_HI + SPANS.len();
const PNF: usize = SPAN_LO + SPANS.len();
const KST: usize = PNF + 2;
/// One year of each frame's bars (D, W, M, Q, Y): a new 52-week high is a high above every high of the year of bars before it.
const YEAR: [usize; 5] = [252, 52, 12, 4, 1];
/// Sums per period key for the D, W, M, Q and Y frames (columns: COLS).
pub type Counts = [HashMap<i64, [f64; COLS]>; 5];

/// Where a frame's counts come from.
#[derive(Clone, Debug)]
pub enum Source { Counts(Arc<Counts>), Index(&'static str) }
/// A frame's breadth, counted when an indicator first reads it (a 500-stock portfolio holds one shared table, not 500 copies).
#[derive(Clone, Debug)]
pub struct Lazy { pub source: Source, pub frame: usize, pub tf: Tf }

/// Highest (or lowest) of the `n` values before each bar, NaN until `n` bars precede it (NaN values are skipped).
fn prior_extreme(x: &[f64], n: usize, high: bool) -> Vec<f64> {
    let better = |a: f64, b: f64| if high { a >= b } else { a <= b };
    let mut q: std::collections::VecDeque<usize> = Default::default();
    let mut out = vec![f64::NAN; x.len()];
    for k in 0..x.len() {
        while q.front().is_some_and(|&j| j + n < k) { q.pop_front(); }
        if k >= n { if let Some(&j) = q.front() { out[k] = x[j]; } }
        if x[k].is_finite() {
            while q.back().is_some_and(|&j| better(x[k], x[j])) { q.pop_back(); }
            q.push_back(k);
        }
    }
    out
}
/// Simple moving average of the last `n` values, NaN unless all `n` are finite.
fn sma(x: &[f64], n: usize) -> Vec<f64> {
    let (mut sum, mut ok) = (0., 0usize);
    (0..x.len()).map(|k| {
        if x[k].is_finite() { sum += x[k]; ok += 1; }
        if k >= n { if x[k - n].is_finite() { sum -= x[k - n]; ok -= 1; } }
        if k + 1 >= n && ok == n { sum / n as f64 } else { f64::NAN }
    }).collect()
}
/// A stock's point & figure signal on each close (StockCharts Bullish Percent: 2% boxes, 3-box reversal): 1 after a buy signal (an X
/// column above the previous X column's top), 0 after a sell signal (an O column below the previous O column's bottom), NaN before
/// the first signal. Declared: closes only, boxes at powers of 1.02 (ChartSchool states neither high/low nor scale).
fn pnf_signal(c: &[f64]) -> Vec<f64> {
    let step = 1.02f64.ln();
    let (mut col, mut prev_x, mut prev_o, mut signal) = (None::<(bool, i64)>, None::<i64>, None::<i64>, f64::NAN);
    let mut start = None::<f64>;
    c.iter().map(|&p| {
        if !(p.is_finite() && p > 0.) { return signal; }
        let (up, down) = ((p.ln() / step).floor() as i64, (p.ln() / step).ceil() as i64); // box filled rising, falling
        match col {
            None => {
                let s = *start.get_or_insert(p);
                let base = s.ln() / step;
                if up as f64 > base.floor() { col = Some((true, up)); } else if (down as f64) < base.ceil() { col = Some((false, down)); }
            }
            Some((true, top)) => {
                if up > top { col = Some((true, up)); if prev_x.is_some_and(|x| up > x) { signal = 1.; } }
                else if down <= top - 3 { prev_x = Some(top); col = Some((false, down)); if prev_o.is_some_and(|o| down < o) { signal = 0.; } }
            }
            Some((false, bottom)) => {
                if down < bottom { col = Some((false, down)); if prev_o.is_some_and(|o| down < o) { signal = 0.; } }
                else if up >= bottom + 3 { prev_o = Some(bottom); col = Some((true, up)); if prev_x.is_some_and(|x| up > x) { signal = 1.; } }
            }
        }
        signal
    }).collect()
}
/// A stock's KST season on each close (Pring's daily KST(10,15,20,30; 10,10,10,15)): −1 winter (below zero and falling), 1 spring
/// (below zero and rising), 0 above zero or unchanged, NaN without a KST. Declared: rising/falling = against the previous bar's KST.
fn kst_season(c: &[f64]) -> Vec<f64> {
    let roc = |n: usize| (0..c.len()).map(|k| if k >= n { 100. * (c[k] / c[k - n] - 1.) } else { f64::NAN }).collect::<Vec<f64>>();
    let parts = [(10, 10, 1.), (15, 10, 2.), (20, 10, 3.), (30, 15, 4.)];
    let rcma: Vec<Vec<f64>> = parts.iter().map(|&(n, m, _)| sma(&roc(n), m)).collect();
    let kst: Vec<f64> = (0..c.len()).map(|k| parts.iter().zip(&rcma).map(|(p, r)| p.2 * r[k]).sum()).collect();
    (0..c.len()).map(|k| {
        if k == 0 || !kst[k].is_finite() || !kst[k - 1].is_finite() { f64::NAN }
        else if kst[k] >= 0. || kst[k] == kst[k - 1] { 0. } else if kst[k] > kst[k - 1] { 1. } else { -1. }
    }).collect()
}
/// `daily(k)`: the stock's point & figure signal and KST season on the daily bar that ends this frame's bar k.
fn add(c: &mut HashMap<i64, [f64; COLS]>, b: &Bars, on_list: impl Fn(usize) -> bool, tf: Tf, year: usize, daily: impl Fn(usize) -> [f64; 2]) {
    let vol = |k: usize| b.volume.as_ref().map_or(0., |v| if v[k].is_finite() { v[k] } else { 0. });
    let (hi, lo) = (prior_extreme(&b.high, year, true), prior_extreme(&b.low, year, false));
    let avg: Vec<Vec<f64>> = MA_LENGTHS.iter().map(|&n| sma(&b.close, n)).collect();
    let span: Vec<[Vec<f64>; 2]> = SPANS.iter().map(|&n| [prior_extreme(&b.high, n, true), prior_extreme(&b.low, n, false)]).collect();
    for k in 0..b.close.len() {
        let now = b.close[k];
        if !on_list(k) || !now.is_finite() { continue; }
        let e = c.entry(key(&b.date[k], tf)).or_insert([0.; COLS]);
        e[10] += 1.;
        if k >= 1 && b.close[k - 1].is_finite() {
            let before = b.close[k - 1];
            let s = if now > before { 0 } else if now < before { 1 } else { 2 };
            e[s] += 1.;
            e[s + 3] += vol(k);
        }
        if b.high[k] > hi[k] { e[6] += 1.; e[8] += vol(k); } // NaN (less than a year of bars) never counts
        if b.low[k] < lo[k] { e[7] += 1.; e[9] += vol(k); }
        for (j, a) in avg.iter().enumerate() {
            if a[k].is_finite() { e[WITH + j] += 1.; if now > a[k] { e[ABOVE + j] += 1.; } }
        }
        for (j, [h, l]) in span.iter().enumerate() {
            if b.high[k] > h[k] { e[SPAN_HI + j] += 1.; }
            if b.low[k] < l[k] { e[SPAN_LO + j] += 1.; }
        }
        let [pnf, season] = daily(k);
        if pnf.is_finite() { e[PNF] += pnf; e[PNF + 1] += 1.; }
        if season.is_finite() { e[KST + 2] += 1.; if season < 0. { e[KST] += 1.; } else if season > 0. { e[KST + 1] += 1.; } }
    }
}
fn parts(f: &Frames, base: Tf) -> [(&Bars, Tf); 5] { [(&f.d, base), (&f.w, Tf::W), (&f.m, Tf::M), (&f.q, Tf::Q), (&f.y, Tf::Y)] }
/// Adds one stock; `on_list(k)` is whether it counts on its daily (`base`) bar k; a period counts by its last bar.
/// The point & figure signal and KST season are the daily ones, read on each period's last day (StockCharts' weekly BPI is its daily BPI).
fn add_frames(c: &mut Counts, f: &Frames, on_list: &dyn Fn(usize) -> bool, base: Tf) {
    let (pnf, season) = (pnf_signal(&f.d.close), kst_season(&f.d.close));
    for (i, (b, tf)) in parts(f, base).into_iter().enumerate() {
        let day = |k: usize| if i == 0 { k } else { b.end[k] };
        add(&mut c[i], b, |k| on_list(day(k)), tf, YEAR[i], |k| [pnf[day(k)], season[day(k)]]);
    }
}
fn lazy(source: &Source, frame: usize, tf: Tf) -> Option<Breadth> { Some(Breadth { counts: Some(Lazy { source: source.clone(), frame, tf }), ..Breadth::default() }) }
/// Gives the W, M, Q and Y frames the same source as the daily one (Frames::new).
pub fn set_periods(f: &mut Frames, source: &Source) {
    (f.w.breadth, f.m.breadth, f.q.breadth, f.y.breadth) = (lazy(source, 1, Tf::W), lazy(source, 2, Tf::M), lazy(source, 3, Tf::Q), lazy(source, 4, Tf::Y));
}

/// A portfolio's breadth rules count its own universe: every member, on the dates it is a member (AmiBroker scans the watchlist
/// being tested); with "Buy only when Aux1/Aux2" on (`aux`), only on bars whose Aux column is 1, as the AmiBroker databases
/// carry index membership in Aux1.
pub fn attach(members: &mut [super::universe::Member], base: Tf, aux: [bool; 2]) {
    let mut c = Counts::default();
    for m in members.iter() {
        let d = &m.frames.d;
        let on_list = |k: usize| m.eligible.as_ref().is_none_or(|e| e[k]) && (0..2).all(|j| !aux[j] || d.aux[j].as_ref().is_some_and(|a| a[k] == 1.));
        add_frames(&mut c, &m.frames, &on_list, base);
    }
    let source = Source::Counts(Arc::new(c));
    for m in members.iter_mut() { m.frames.d.breadth = lazy(&source, 0, base); set_periods(&mut m.frames, &source); }
}

/// The breadth basket a test or chart picked (execution.breadth, ?breadth=): that C&P list's members by date instead of the
/// instrument's own index. None or "" keeps the default, so a spec without it runs exactly as before.
pub fn pick(f: &mut Frames, list: Option<&str>) -> Result<(), super::rules::LabError> {
    let Some(id) = list.filter(|s| !s.is_empty()) else { return Ok(()) };
    let cat = super::cp::catalogue().ok_or_else(|| super::rules::LabError::NeedsData("the C&P member lists are not loaded; no breadth basket can be counted".into()))?;
    let (key, _) = cat.lists.get_key_value(id).ok_or_else(|| super::rules::LabError::Invalid(format!("breadth basket {id} is not a C&P member list")))?;
    let b = f.d.breadth.as_mut().filter(|b| b.members_required).ok_or_else(|| super::rules::LabError::Invalid("a breadth basket applies to Indian instruments only".into()))?;
    let source = Source::Index(key.as_str());
    b.counts = Some(Lazy { source: source.clone(), frame: 0, tf: Tf::D });
    set_periods(f, &source);
    Ok(())
}
/// The C&P list one Indian instrument counts: its own index's members by date ("NIFTY 50 (members by date)"), NIFTY 50 for a stock.
pub fn list_for(ticker: &str) -> Option<&'static str> {
    let cat = super::cp::catalogue()?;
    cat.lists.iter().find(|(_, l)| names(&l.label, ticker)).or_else(|| cat.lists.get_key_value("nifty50_cp")).map(|(k, _)| k.as_str())
}
/// Whether a list's label names this index; the engine writes NIFTYMIDCAPSELECT where the list says NIFTY MIDCAP SELECT.
fn names(label: &str, ticker: &str) -> bool {
    let plain = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_ascii_uppercase();
    label.split(" (").next().is_some_and(|n| plain(n) == plain(ticker))
}
// shortcut: counted once per engine process; a new C&P drop is picked up when the engine restarts (as the portfolio lists are).
static INDEX: OnceLock<Mutex<HashMap<&'static str, Option<Arc<Counts>>>>> = OnceLock::new();
fn index(list: &'static str) -> Option<Arc<Counts>> {
    let mut cache = INDEX.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
    cache.entry(list).or_insert_with(|| {
        let stocks = &super::cp::catalogue()?.lists.get(list)?.stocks;
        let mut c = Counts::default();
        for s in stocks {
            let Ok((bars, _)) = s.read() else { eprintln!("breadth: {} prices unreadable, not counted", s.ticker); continue };
            let member = s.eligible(&bars.date, None);
            add_frames(&mut c, &Frames::new(bars), &|k| member[k], Tf::D);
        }
        Some(Arc::new(c))
    }).clone()
}

/// The counts on `b`'s own bars (NaN where no member had a bar that period; the A/D columns NaN too where no member had a
/// previous bar to compare); the ratio is advances ÷ declines, 50 when none declined (desk AFL).
fn on(c: &Counts, frame: usize, b: &Bars, tf: Tf) -> Breadth {
    let rows: Vec<[f64; COLS]> = b.date.iter().map(|d| {
        let mut r = c[frame].get(&key(d, tf)).copied().unwrap_or([f64::NAN; COLS]);
        if r[0] + r[1] + r[2] == 0. { r[..6].fill(f64::NAN); }
        r
    }).collect();
    let col = |j: usize| rows.iter().map(|r| r[j]).collect::<Vec<f64>>();
    let ratio = rows.iter().map(|r| if r[0].is_nan() { f64::NAN } else if r[1] == 0. { 50. } else { r[0] / r[1] }).collect();
    Breadth { adv: col(0), dec: col(1), unch: col(2), adv_vol: col(3), dec_vol: col(4), unch_vol: col(5), members_ratio: Some(ratio), members_required: false, counts: None,
        members: Some(Box::new(super::bars::Members { new_high: col(6), new_low: col(7), new_high_vol: col(8), new_low_vol: col(9), issues: col(10),
            above: (0..MA_LENGTHS.len()).map(|j| col(ABOVE + j)).collect(), with_ma: (0..MA_LENGTHS.len()).map(|j| col(WITH + j)).collect(),
            span_high: (0..SPANS.len()).map(|j| col(SPAN_HI + j)).collect(), span_low: (0..SPANS.len()).map(|j| col(SPAN_LO + j)).collect(),
            pnf_buy: col(PNF), pnf_with: col(PNF + 1), kst_winter: col(KST), kst_spring: col(KST + 1), kst_with: col(KST + 2) })) }
}
/// The breadth an indicator reads: counted members when the frame has them, else the market file (NSE/NYSE).
pub fn of(b: &Bars) -> Cow<'_, Breadth> {
    let x = b.breadth.as_ref().expect("catalogue::run checks needs.breadth");
    let Some(l) = &x.counts else { return Cow::Borrowed(x) };
    let counted = match &l.source { Source::Counts(c) => Some(c.clone()), Source::Index(list) => index(list) };
    match counted {
        Some(c) => Cow::Owned(on(&c, l.frame, b, l.tf)),
        None if x.adv.len() == b.len() => Cow::Borrowed(x), // the members can't be read: the market file
        None => Cow::Owned(on(&Counts::default(), 0, b, Tf::D)), // nothing to count: every value NaN
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab::universe::Member;
    fn bars(dates: &[&str], close: &[f64], vol: f64) -> Bars {
        Bars { date: dates.iter().map(|d| d.to_string()).collect(), open: close.to_vec(), high: close.to_vec(), low: close.to_vec(), close: close.to_vec(),
            volume: Some(vec![vol; close.len()]), end: (0..close.len()).collect(), ..Default::default() }
    }
    const D: [&str; 6] = ["2026-01-05", "2026-01-06", "2026-01-07", "2026-01-12", "2026-01-13", "2026-01-14"]; // Mon–Wed of two weeks
    fn member(t: &str, close: &[f64], vol: f64, eligible: Option<Vec<bool>>) -> Member {
        Member { ticker: t.into(), kind: "individual_stock", frames: Frames::new(bars(&D, close, vol)), at: vec![], eligible }
    }
    #[test]
    fn a_portfolio_counts_its_members_on_the_dates_they_are_in_the_list_like_amibroker_advances() {
        let mut m = vec![
            member("A", &[10., 11., 11., 12., 11., 13.], 100., None),
            member("B", &[20., 19., 21., 21., 22., 23.], 10., None),
            member("C", &[5., 6., 7., 8., 9., 4.], 1., Some(vec![true, true, true, true, false, false])), // leaves the list on day 5
        ];
        attach(&mut m, Tf::D, [false; 2]);
        let r = of(&m[0].frames.d);
        assert!(r.adv[0].is_nan(), "no previous bar: nothing counted");
        assert_eq!(r.adv[1..], [2., 2., 2., 1., 2.]); // day 5: C not a member, its rise not counted; day 6: its fall not counted either
        assert_eq!(r.dec[1..], [1., 0., 0., 1., 0.]);
        assert_eq!(r.unch[1..], [0., 1., 1., 0., 0.]);
        assert_eq!(r.adv_vol[1..], [101., 11., 101., 10., 110.]);
        assert_eq!(r.members_ratio.as_ref().unwrap()[1..], [2., 50., 50., 1., 50.], "declines 0 → 50, as the desk AFL");
        assert_eq!(of(&m[2].frames.d).adv[1..], r.adv[1..], "every member reads the same universe counts");
        // weekly bars: week 2 closes A 13 > 11, B 23 > 21, C (week-end bar out of the list) not counted
        let w = of(&m[1].frames.w);
        assert_eq!((w.adv.len(), w.adv[1], w.dec[1]), (2, 2., 0.));
        assert!(w.adv[0].is_nan(), "first week has no previous week");
    }
    #[test]
    fn with_aux1_on_a_member_counts_only_on_bars_whose_aux1_is_1() {
        let mut a = member("A", &[10., 11., 12., 13., 14., 15.], 1., None);
        a.frames.d.aux[0] = Some(vec![1., 1., 0., 0., 1., f64::NAN]); // in the index (Aux1 = 1) on days 1, 2 and 5
        let mut m = vec![a, member("B", &[10., 9., 8., 7., 6., 5.], 1., None)];
        m[1].frames.d.aux[0] = Some(vec![1.; 6]);
        attach(&mut m, Tf::D, [true, false]);
        let r = of(&m[0].frames.d);
        assert_eq!(r.adv[1..], [1., 0., 0., 1., 0.], "A rises every day but counts only where its Aux1 is 1");
        assert_eq!(r.dec[1..], [1., 1., 1., 1., 1.]);
        attach(&mut m, Tf::D, [false, true]); // Aux2 on, and neither carries Aux2: nobody counts
        assert!(of(&m[0].frames.d).adv.iter().all(|v| v.is_nan()));
    }
    /// `n` daily bars from crate::lab::testdata::walk's dates with open = high = low = close = `c(i)`.
    fn line(n: usize, c: impl Fn(usize) -> f64) -> Member {
        let mut b = crate::lab::testdata::walk(n, 1, true);
        for i in 0..n { let x = c(i); (b.open[i], b.high[i], b.low[i], b.close[i]) = (x, x, x, x); }
        b.volume = Some(vec![10.; n]);
        Member { ticker: "X".into(), kind: "individual_stock", frames: Frames::new(b), at: vec![], eligible: None }
    }
    #[test]
    fn members_count_new_52_week_highs_lows_and_closes_above_their_moving_averages() {
        let n = 420; // 60 weeks: the weekly check needs 52 weeks before a new high
        let mut m = vec![line(n, |i| 100. + i as f64), line(n, |i| 900. - i as f64), line(n, |_| 50.)]; // rising, falling, flat
        m[2].eligible = Some((0..n).map(|i| i != 280).collect()); // the flat one is off the list on bar 280
        attach(&mut m, Tf::D, [false; 2]);
        let r = of(&m[0].frames.d);
        let x = r.members.as_deref().unwrap();
        assert_eq!((x.new_high[251], x.new_low[251]), (0., 0.), "251 bars before: less than a year of history");
        assert_eq!((x.new_high[252], x.new_low[252], x.new_high_vol[252], x.new_low_vol[252]), (1., 1., 10., 10.), "a year of bars before: the rising one makes a high, the falling one a low");
        assert_eq!((x.issues[0], x.issues[280], x.issues[299]), (3., 2., 3.));
        assert_eq!((r.adv[0].is_nan(), r.adv[1], r.dec[1], r.unch[1]), (true, 1., 1., 1.), "A/D still counts from the second bar");
        let j20 = MA_LENGTHS.iter().position(|&l| l == 20).unwrap();
        assert_eq!((x.with_ma[j20][18], x.with_ma[j20][19], x.above[j20][19]), (0., 3., 1.), "the 20-bar average exists from bar 19; only the rising close is above it");
        let j200 = MA_LENGTHS.iter().position(|&l| l == 200).unwrap();
        assert_eq!((x.with_ma[j200][198], x.with_ma[j200][199]), (0., 3.));
        // weekly bars: a new high needs 52 weeks before it
        let w = of(&m[0].frames.w);
        let xw = w.members.as_deref().unwrap();
        assert!(xw.new_high[..52].iter().all(|v| *v == 0.) && xw.new_high[52] == 1., "{:?}", &xw.new_high[50..54]);
    }
    #[test]
    fn prior_extreme_skips_nan_and_needs_the_full_window() {
        let x = [1., 5., f64::NAN, 2., 4.];
        let h = prior_extreme(&x, 2, true);
        assert!(h[0].is_nan() && h[1].is_nan());
        assert_eq!(h[2..], [5., 5., 2.]);
        assert_eq!(prior_extreme(&x, 2, false)[2..], [1., 5., 2.]);
        let a = sma(&[1., 2., 3., f64::NAN, 5., 6.], 2);
        assert!(a[0].is_nan() && a[3].is_nan() && a[4].is_nan());
        assert_eq!((a[1], a[2], a[5]), (1.5, 2.5, 5.5));
    }
    #[test]
    fn point_and_figure_signals_use_2_percent_boxes_and_a_3_box_reversal() {
        let b = |x: f64| 1.02f64.powf(x); // box line i is 1.02^i
        // up past line 5 (X column), down past line 2 (3-box reversal: O column), up past 6 (above the last X top 5: buy), down past
        // line 1 (below the last O bottom 2: sell)
        let c = [b(0.5), b(5.5), b(3.5), b(1.5), b(4.5), b(6.5), b(3.5), b(0.5)];
        let s = pnf_signal(&c);
        assert!(s[..5].iter().all(|v| v.is_nan()), "no signal before an X column beats an earlier X column: {s:?}");
        assert_eq!(s[5..], [1., 1., 0.]);
        assert!(pnf_signal(&[b(0.5), b(5.5), b(3.5)]).iter().all(|v| v.is_nan()), "a 2-box pullback is no reversal");
    }
    #[test]
    fn kst_seasons_are_winter_below_zero_falling_and_spring_below_zero_rising() {
        let n = 120;
        let fall: Vec<f64> = (0..n).map(|i| 1000. * 0.99f64.powi(i as i32)).collect(); // steady fall: KST below zero
        let s = kst_season(&fall);
        assert!(s[..45].iter().all(|v| v.is_nan()), "KST needs 30 + 15 bars");
        let mut turn = fall.clone();
        for i in 80..n { turn[i] = turn[79] * 1.002f64.powi((i - 79) as i32); } // turns up: KST still below zero, now rising
        let t = kst_season(&turn);
        assert_eq!((t[70], t[85]), (0., 1.), "flat falling rate → unchanged KST (0); after the turn: spring");
        let mut accel = fall.clone();
        for i in 60..n { accel[i] = accel[59] * 0.97f64.powi((i - 59) as i32); } // falls faster: KST below zero and falling
        assert_eq!(kst_season(&accel)[75], -1.);
        assert_eq!(kst_season(&(0..n).map(|i| 100. + i as f64).collect::<Vec<f64>>())[100], 0., "above zero: neither season");
    }
    #[test]
    fn frames_pass_a_daily_source_on_to_their_periods_and_an_empty_source_reads_nan() {
        let c = Arc::new(Counts::default());
        let mut b = bars(&D, &[1., 2., 3., 4., 5., 6.], 1.);
        b.breadth = lazy(&Source::Counts(c), 0, Tf::D);
        let f = Frames::new(b);
        assert!(f.m.breadth.as_ref().is_some_and(|x| x.counts.as_ref().is_some_and(|l| l.frame == 2)));
        assert!(of(&f.w).adv.iter().all(|v| v.is_nan()));
    }
    #[test]
    fn an_index_finds_its_own_list_whatever_the_spacing() {
        assert!(names("NIFTY MIDCAP SELECT (members by date)", "NIFTYMIDCAPSELECT") && names("NIFTY MIDCAP 100 (members by date)", "NIFTYMIDCAP100"));
        assert!(names("NIFTY 50 (members by date)", "NIFTY 50"));
        assert!(!names("NIFTY 50 (members by date)", "NIFTYBANK") && !names("NIFTY MIDCAP 100 (members by date)", "NIFTYMIDCAPSELECT"));
    }
    #[test]
    fn a_breadth_basket_is_opt_in_and_a_wrong_one_is_refused_not_ignored() {
        let mut f = Frames::new(bars(&D, &[1., 2., 3., 4., 5., 6.], 10.));
        assert!(pick(&mut f, None).is_ok() && pick(&mut f, Some("")).is_ok() && f.d.breadth.is_none(), "no basket: the frames are untouched");
        assert!(pick(&mut f, Some("nifty50_cp")).is_err(), "no Indian market breadth on these bars: refused");
        let s = crate::lab::rules::parse_spec(r#"{"v":1,"entry":{"all":[{"lhs":{"s":"close"},"op":">","rhs":{"value":1}}]},"exit":{"any":[{"lhs":{"s":"bars_held"},"op":">=","rhs":{"value":5}}]},"execution":{"breadth":"midcap100_cp"}}"#).unwrap();
        assert_eq!(s.exec.breadth.as_deref(), Some("midcap100_cp"));
        assert!(crate::lab::rules::parse_spec(r#"{"v":1,"entry":{"all":[{"lhs":{"s":"close"},"op":">","rhs":{"value":1}}]},"exit":{"any":[{"lhs":{"s":"bars_held"},"op":">=","rhs":{"value":5}}]},"execution":{"breadth":7}}"#).is_err());
    }
}
