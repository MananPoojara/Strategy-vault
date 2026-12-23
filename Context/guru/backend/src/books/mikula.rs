//! Patrick Mikula, 'Encyclopedia of Planetary Aspects for Short Term Trading' (1999), listings pp.311-321 (pdf pp.165-170): for each futures market the book lists the planetary aspects
//! after which price rose (RISE) or fell (FALL) 1, 3 or 10 bars later, with the share, the average move and the number of cases. Book id `pmepa`, catalogue D042295, lane K1.
//! The table (mikula_lines.txt) was read from the page images. Ephemeris: dwfa.rs (Standish elements, Meeus Moon; R4 #502).
//! Independent reference: authors/conv-1123/mikula/{ref.py,all.py}.
use crate::connors::{claim, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use crate::books::sctraub::days;

pub const BOOK: &str = "pmepa";
const ID: &str = "pmepa_after_aspect";
const TABLE: &str = include_str!("mikula_lines.txt");
const BODIES: [&str; 10] = ["Su", "Mo", "Me", "Ve", "Ma", "Ju", "Sa", "Ur", "Ne", "Pl"];

const NOTE: &str = "[3 counted unstated readings, R4 #339] Printed (pp.8-13 and the listings): aspects 0, 30, 60, 90, 120, 150, 180 degrees, geocentric or heliocentric; an AFTER line compares the close of the bar on which the aspect happens with the close 1, 3 or 10 bars later. Traded here: for every AFTER line of the market, one unit entered at that close (long for RISE, short for FALL) and closed that many bars later. Unstated readings: (1) which bar is the aspect day: the UT calendar date of the exact aspect, the next session when that date has none; (2) exact aspect only (no orb), each retrograde hit counted; (3) lines of one market that fall together or disagree: each is its own unit. IN SAMPLE: the author picked these aspects by a search over the same price data, so agreement with his figures over those years is no evidence that they work. Trades from 1999 on fall after the book and outside the author's search. Declared adaptations: planet positions computed (not from the author's software), Norgate back-adjusted continuous contracts, and the data start later than the book's on most markets (heating oil is the one covered from the book's start; there all 8 line counts match within 2). Left out: the BEFORE lines (they would need the aspect in advance and are not coded); cocoa (its section repeats coffee's percentages and averages line for line); the palladium / platinum section (printed \"(PL) Pladium\", market unclear); pork bellies (not held).";

struct Line { pct: f64, avg: f64, bars: usize, helio: bool, a: usize, ang: f64, b: usize, count: usize, code: &'static str }

fn body(s: &str, helio: bool) -> usize { if helio && s == "Ea" { 0 } else { BODIES.iter().position(|x| *x == s).expect("body code") } }
fn lines(sym: &str) -> Vec<Line> {
    let mut on = false;
    let mut v = Vec::new();
    for l in TABLE.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
        if let Some(m) = l.strip_prefix('@') { on = m.split(' ').next() == Some(sym); continue; }
        if !on { continue; }
        let f: Vec<&'static str> = l.split(' ').collect();
        let (sys, rest) = f[3].split_at(2);
        let helio = sys == "H-";
        v.push(Line { pct: f[0].parse().expect("pct"), avg: f[1].parse().expect("avg"), bars: f[2].parse().expect("bars"), helio,
            a: body(&rest[..2], helio), ang: rest[2..rest.len() - 2].parse().expect("angle"), b: body(&rest[rest.len() - 2..], helio), count: f[4].parse().expect("count"), code: f[3] });
    }
    v
}

/// UT dates (days since 1970) in d0..=d1 that hold an exact crossing of the separation `ang` (either side)
fn aspect_days(helio: bool, a: usize, ang: f64, b: usize, d0: i64, d1: i64) -> Vec<i64> {
    let lon = |k: usize, jd: f64| if helio { super::dwfa::helio_lon(k, jd) } else { super::dwfa::longitudes(jd)[k] };
    let step = if !helio && (a == 1 || b == 1) { 0.25 } else { 1.0 };
    let sep = |jd: f64| lon(a, jd) - lon(b, jd);
    let targets: Vec<f64> = if ang == 0.0 || ang == 180.0 { vec![ang] } else { vec![ang, -ang] };
    let off = |s: f64, g: f64| (s - g + 180.0).rem_euclid(360.0) - 180.0;
    let (mut jd, end) = (d0 as f64 + 2440587.5, d1 as f64 + 2440588.5);
    let mut out = Vec::new();
    let mut prev = sep(jd);
    while jd < end {
        let cur = sep(jd + step);
        for &g in &targets {
            let (p, c) = (off(prev, g), off(cur, g));
            if (p < 0.0) != (c < 0.0) && (p - c).abs() < 90.0 {
                let d = (jd + step * p / (p - c) - 2440587.5).floor() as i64;
                if d >= d0 && d <= d1 { out.push(d); }
            }
        }
        prev = cur;
        jd += step;
    }
    out.sort();
    out.dedup();
    out
}

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Planetary aspect days: the author's listed lines for this futures market, held 1, 3 or 10 bars (Mikula)", group: "Mikula · planetary aspect listings", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|The lines of the market's table in the book (pp.311-321): aspect, geocentric (G) or heliocentric (H), RISE or FALL, 1, 3 or 10 days, AFTER. Example: gold \"67.24% 3.49 RISE 1 days AFTER G-Ve30Su 58\"",
            "E|At the close of the bar on which a listed aspect is exact: long one unit for a RISE line, short one unit for a FALL line",
            "X|Close the unit at the close 1, 3 or 10 bars later, as the line prints"],
        notes: NOTE, claim: claim("per line: 67-88% of cases in the printed direction", "n/a", "per line, average point move and case count (pp.311-321)", "1, 3 or 10 bars", "the listed futures, from the start date printed per market to about 1998 (the author's search sample)") }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((ID, "Mikula planetary aspect days", "computed positions, listed lines per market")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> { (id == ID).then(Vec::new) }

/// The continuous contracts the table has lines for (futures::cards)
pub fn markets() -> impl Iterator<Item = &'static str> { TABLE.lines().filter_map(|l| l.strip_prefix('@')?.split(' ').next()) }
pub fn futures_cards() -> impl Iterator<Item = (&'static str, &'static str)> { markets().map(|m| (ID, m)) }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let Some(m) = crate::futures::ctx_market(x) else { return Some(vec![]) };
    Some(trades(m.sym, x, from, to))
}

fn trades(sym: &str, x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let dates: Vec<i64> = x.r[..=to].iter().map(|r| days(&r.date)).collect();
    // an aspect on a day without a session trades on the next bar, also the first bar of the run
    let d0 = if from > 0 { dates[from - 1] + 1 } else { dates[0] };
    let mut out = Vec::new();
    for l in lines(sym) {
        for d in aspect_days(l.helio, l.a, l.ang, l.b, d0, dates[to]) {
            let i = dates.partition_point(|&v| v < d);
            let (j, open) = (i + l.bars, i + l.bars > to);
            let j = j.min(to);
            out.push(Trade { dir: l.avg.signum(), legs: vec![Leg { i, px: x.c[i], w: 1.0 }], exit_i: j, exit_px: x.c[j], reason: format!("{} · {} {} bars", l.code, if l.avg > 0.0 { "rise" } else { "fall" }, l.bars), entry_kind: "close", signal_i: i, open, exits: vec![] });
        }
    }
    out.sort_by_key(|t| (t.legs[0].i, t.exit_i));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn table_is_read_and_gold_aspects_match_the_reference() {
        let all: usize = markets().map(|m| lines(m).len()).sum();
        assert_eq!((markets().count(), all), (15, 155));
        for m in markets() { for l in lines(m) { assert!([1, 3, 10].contains(&l.bars) && l.avg != 0.0 && l.pct > 66.0 && l.count >= 20, "{m} {}", l.code); } }
        // authors/conv-1123/mikula/all.out: gold G-Ve30Su, H-Ea120Pl and G-Mo30Sa from 1978-03-30 (first Norgate bar), Moon from 1996, to 1998-12-31
        let n = |k: usize, d0: &str| { let l = &lines("&GC")[k]; aspect_days(l.helio, l.a, l.ang, l.b, days(d0), days("1998-12-31")).len() as i64 };
        assert!((n(0, "1978-03-30") - 52).abs() <= 1 && (n(1, "1978-03-30") - 41).abs() <= 1 && (n(4, "1996-01-01") - 80).abs() <= 1);
    }
}
