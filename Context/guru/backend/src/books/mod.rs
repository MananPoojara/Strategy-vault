//! One module per book. Each exposes catalogue / params / run / family_of; this file just chains them.
use crate::connors::{ParamDef, Params, StrategyDef, Ctx, Trade};
pub mod joe_ross_math;
pub mod elcim_account;
pub mod hbiab_reviewed;
pub mod lw_admit; // Larry Williams block
pub mod b1ind; // lane B1 16 Nov: DMI/IMI/PFE/ProjOsc/RVI/VHF built-ins
pub mod lc3; // lane C 29 Oct helpers
pub mod rotation; // lane K28: multi-ETF rotation account
pub mod units; // lane K43: multi-unit position account (EP3)
/// R4 #933: every market-wide ("*") series whole, on its own dates (set once by the server); None in tests without it.
pub static FULL: std::sync::OnceLock<std::collections::BTreeMap<String, std::collections::BTreeMap<String, f64>>> = std::sync::OnceLock::new();
pub fn full_series(name: &str) -> Option<&'static std::collections::BTreeMap<String, f64>> { FULL.get()?.get(name) }
/// R4 #933: the named series with their own history before the first traded bar put in front (dates of `names[0]`), then the bar
/// columns unchanged; also the number of history rows, to cut off the result. None when a series is missing on the bars.
pub fn history(x: &crate::connors::Ctx, names: &[&str]) -> Option<(usize, Vec<Vec<f64>>)> {
    let full: Vec<_> = names.iter().map(|n| full_series(n)).collect();
    with_history(x.r.first().map_or("", |r| r.date.as_str()), names, &names.iter().map(|n| x.series(n)).collect::<Option<Vec<_>>>()?, &full)
}
fn with_history(first: &str, names: &[&str], bars: &[&[f64]], full: &[Option<&std::collections::BTreeMap<String, f64>>]) -> Option<(usize, Vec<Vec<f64>>)> {
    let dates: Vec<&String> = full[0].map_or(vec![], |m| m.range(..first.to_string()).map(|d| d.0).collect());
    // R4 #1155 / #933 add. 3 (c): a series held per release or per change is carried forward here as on the bars; a daily one keeps its blank days
    let cols = names.iter().zip(bars).zip(full).map(|((n, b), f)| match f {
        Some(m) if crate::release::carried(n) => crate::release::column(n, dates.iter().map(|d| d.as_str()), m),
        _ => dates.iter().map(|d| f.and_then(|m| m.get(*d)).copied().unwrap_or(f64::NAN)).collect(),
    }.into_iter().chain(b.iter().copied()).collect()).collect();
    Some((dates.len(), cols))
}
/// R4 #933: an average over a series runs over the series' own rows, so a blank day does not empty its window. `f` gets the
/// rows where every column is finite, in order; its results go back to those rows, `blank` elsewhere.
pub fn own_rows<T: Clone>(cols: &[&[f64]], blank: T, f: impl FnOnce(&[Vec<f64>]) -> Vec<T>) -> Vec<T> {
    let n = cols.first().map_or(0, |c| c.len());
    let at: Vec<usize> = (0..n).filter(|&i| cols.iter().all(|c| c[i].is_finite())).collect();
    let own: Vec<Vec<f64>> = cols.iter().map(|c| at.iter().map(|&i| c[i]).collect()).collect();
    let mut out = vec![blank; n];
    for (i, v) in at.into_iter().zip(f(&own)) { out[i] = v; }
    out
}
/// (previous own row, this one) for each value, to go with `own_rows` where a rule compares two days.
pub fn pairs(v: &[f64]) -> Vec<(f64, f64)> { (0..v.len()).map(|k| (if k > 0 { v[k - 1] } else { f64::NAN }, v[k])).collect() }
#[cfg(test)]
#[test]
fn a_blank_day_does_not_empty_an_average() {
    let v = [1., 3., f64::NAN, 5.];
    let m = own_rows(&[&v], (f64::NAN, f64::NAN), |c| pairs(&c[0].windows(2).map(|w| (w[0] + w[1]) / 2.).collect::<Vec<_>>()));
    assert!(m[2].0.is_nan() && m[2].1.is_nan()); // the blank day itself has no value
    let s = own_rows(&[&v], 0., |c| c[0].iter().scan(0., |a, x| { *a += x; Some(*a) }).collect());
    assert_eq!(s, vec![1., 4., 0., 9.]);
}
/// R4 #933: the dates of `history(x, [name, ..])`'s columns.
pub fn history_dates(x: &crate::connors::Ctx, name: &str) -> Vec<String> {
    let first = x.r.first().map_or("", |r| r.date.as_str());
    full_series(name).map_or(vec![], |m| m.range(..first.to_string()).map(|d| d.0.clone()).collect::<Vec<_>>()).into_iter().chain(x.r.iter().map(|r| r.date.clone())).collect()
}
/// R4 #933: of each week before the week of bar 0, the last history row with `ok` (`dates` = `history_dates`).
pub fn history_weeks(dates: &[String], past: usize, ok: impl Fn(usize) -> bool) -> Vec<usize> {
    let week = |j: usize| (crate::day_number(&dates[j]) + 3).div_euclid(7);
    let mut out: Vec<usize> = vec![];
    for j in (0..past).filter(|&j| ok(j) && week(j) < week(past)) { if out.last().is_some_and(|&p| week(p) == week(j)) { out.pop(); } out.push(j); }
    out
}
/// R4 #926 / #933: `tgt` starts with `past` history rows; a state already standing before the first bar is not entered.
pub fn past_targets(mut tgt: Vec<i8>, past: usize, from: usize) -> Vec<i8> {
    let mut t = tgt.split_off(past);
    if let Some(&s) = tgt.last() { if from == 0 && s != 0 { for v in t.iter_mut().take_while(|v| **v == s) { *v = 0; } } }
    t
}
#[cfg(test)]
#[test]
fn a_state_standing_before_the_first_bar_is_not_entered() {
    assert_eq!(past_targets(vec![0, 1, 1, 1, -1, 1], 2, 0), vec![0, 0, -1, 1]);
    assert_eq!(past_targets(vec![0, 1, 1, 1], 2, 1), vec![1, 1]);
    assert_eq!(past_targets(vec![1, 1], 0, 0), vec![1, 1]);
}
#[cfg(test)]
#[test]
fn history_goes_before_the_first_bar_and_never_after_it() {
    let m: std::collections::BTreeMap<String, f64> = [("2020-01-01", 1.), ("2020-01-02", 2.), ("2020-01-03", 9.)].iter().map(|(d, v)| (d.to_string(), *v)).collect();
    assert_eq!(with_history("2020-01-03", &["T"], &[&[3.]], &[Some(&m)]), Some((2, vec![vec![1., 2., 3.]])));
    assert_eq!(with_history("2020-01-03", &["T"], &[&[3.]], &[None]), Some((0, vec![vec![3.]])));
    // a release series in a later column is not blank on the first column's dates
    crate::release::mark("T_HIST.B");
    let b: std::collections::BTreeMap<String, f64> = [("2019-12-31", 7.), ("2020-01-02", 8.)].iter().map(|(d, v)| (d.to_string(), *v)).collect();
    assert_eq!(with_history("2020-01-03", &["T", "T_HIST.B"], &[&[3.], &[8.]], &[Some(&m), Some(&b)]), Some((2, vec![vec![1., 2., 3.], vec![7., 8., 8.]])));
}
pub mod relabel; // exit texts name the parameter in use

macro_rules! books {
    ($($m:ident),*) => {
        $(pub mod $m;)*
        pub fn catalogue() -> Vec<StrategyDef> {
            let mut v = Vec::new();
            $(v.extend($m::catalogue());)*
            v
        }
        pub fn params(id: &str) -> Option<Vec<ParamDef>> {
            None$(.or_else(|| $m::params(id)))*
        }
        pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
            None$(.or_else(|| $m::run(id, x, from, to, p)))*
        }
        /// Q39 (W2): each book's family_of rebuilds that book's catalogue() (many Box::leak their notes), and the strategies endpoint asks
        /// every id of every earlier book in the chain: one /connors/strategies call retained ~190 MB that was never freed. The answer
        /// for an id never changes, so a found family is remembered (bounded by the catalogue size; unknown ids are not stored).
        pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
            static MEMO: std::sync::Mutex<Option<std::collections::HashMap<String, (&'static str, &'static str, &'static str)>>> = std::sync::Mutex::new(None);
            if let Some(hit) = MEMO.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|m| m.get(id)) { return Some(*hit); }
            let found = None$(.or_else(|| $m::family_of(id)))*;
            if let Some(f) = found { MEMO.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Default::default).insert(id.to_string(), f); }
            found
        }
    };
}

// The book list is generated by build.rs from src/books (ORDER.txt, then new modules alphabetically).
// A new book needs only its own file here with `pub fn catalogue`; do not add it to this file.
include!(concat!(env!("OUT_DIR"), "/books_list.rs"));
with_book_list!(books);
#[cfg(test)]
mod window_end_tests;

#[cfg(test)]
mod open_beyond_target_tests;
#[cfg(test)]
mod ties937_tests;

/// Cards that only exist as a ranked stock basket, with the reason shown for a single instrument.
pub fn basket_only(id: &str) -> Option<&'static str> {
    if schmacd::basket_only(id) { Some(schmacd::BASKET_ONLY) } else if id == fmstk::RS { Some(fmstk::RS_ONLY) } else { None }
}
