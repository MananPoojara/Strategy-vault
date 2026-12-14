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

/// Sums per period key (advances, declines, unchanged and their volumes) for the D, W, M, Q and Y frames.
pub type Counts = [HashMap<i64, [f64; 6]>; 5];

/// Where a frame's counts come from.
#[derive(Clone, Debug)]
pub enum Source { Counts(Arc<Counts>), Index(&'static str) }
/// A frame's breadth, counted when an indicator first reads it (a 500-stock portfolio holds one shared table, not 500 copies).
#[derive(Clone, Debug)]
pub struct Lazy { pub source: Source, pub frame: usize, pub tf: Tf }

fn add(c: &mut HashMap<i64, [f64; 6]>, b: &Bars, on_list: impl Fn(usize) -> bool, tf: Tf) {
    for k in 1..b.close.len() {
        let (now, before) = (b.close[k], b.close[k - 1]);
        if !on_list(k) || !now.is_finite() || !before.is_finite() { continue; }
        let s = if now > before { 0 } else if now < before { 1 } else { 2 };
        let e = c.entry(key(&b.date[k], tf)).or_insert([0.; 6]);
        e[s] += 1.;
        e[s + 3] += b.volume.as_ref().map_or(0., |v| if v[k].is_finite() { v[k] } else { 0. });
    }
}
fn parts(f: &Frames, base: Tf) -> [(&Bars, Tf); 5] { [(&f.d, base), (&f.w, Tf::W), (&f.m, Tf::M), (&f.q, Tf::Q), (&f.y, Tf::Y)] }
/// Adds one stock; `on_list(k)` is whether it counts on its daily (`base`) bar k; a period counts by its last bar.
fn add_frames(c: &mut Counts, f: &Frames, on_list: &dyn Fn(usize) -> bool, base: Tf) {
    for (i, (b, tf)) in parts(f, base).into_iter().enumerate() {
        add(&mut c[i], b, |k| on_list(if i == 0 { k } else { b.end[k] }), tf);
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

/// The C&P list one Indian instrument counts: its own index's members by date ("NIFTY 50 (members by date)"), NIFTY 50 for a stock.
pub fn list_for(ticker: &str) -> Option<&'static str> {
    let cat = super::cp::catalogue()?;
    cat.lists.iter().find(|(_, l)| l.label.split(" (").next().is_some_and(|n| n.eq_ignore_ascii_case(ticker)))
        .or_else(|| cat.lists.get_key_value("nifty50_cp")).map(|(k, _)| k.as_str())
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

/// The counts on `b`'s own bars (NaN where no member had a bar that period); the ratio is advances ÷ declines, 50 when none declined (desk AFL).
fn on(c: &Counts, frame: usize, b: &Bars, tf: Tf) -> Breadth {
    let rows: Vec<[f64; 6]> = b.date.iter().map(|d| c[frame].get(&key(d, tf)).copied().unwrap_or([f64::NAN; 6])).collect();
    let col = |j: usize| rows.iter().map(|r| r[j]).collect::<Vec<f64>>();
    let ratio = rows.iter().map(|r| if r[0].is_nan() { f64::NAN } else if r[1] == 0. { 50. } else { r[0] / r[1] }).collect();
    Breadth { adv: col(0), dec: col(1), unch: col(2), adv_vol: col(3), dec_vol: col(4), unch_vol: col(5), members_ratio: Some(ratio), members_required: false, counts: None }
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
    #[test]
    fn frames_pass_a_daily_source_on_to_their_periods_and_an_empty_source_reads_nan() {
        let c = Arc::new(Counts::default());
        let mut b = bars(&D, &[1., 2., 3., 4., 5., 6.], 1.);
        b.breadth = lazy(&Source::Counts(c), 0, Tf::D);
        let f = Frames::new(b);
        assert!(f.m.breadth.as_ref().is_some_and(|x| x.counts.as_ref().is_some_and(|l| l.frame == 2)));
        assert!(of(&f.w).adv.iter().all(|v| v.is_nan()));
    }
}
