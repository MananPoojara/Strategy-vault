//! F. H. "Chick" Goslin, Trading Day by Day: Winning the Zero-Sum Game of Futures (2002) + the
//! code files shipped with it (chickgoslin.com: "Code for TS", "Code for Amibroker").
//! Only the three-point "Status" is mechanical; the author says it is "not a straight mechanical
//! system" (p.62) because he anticipates the lines. This module tests the Status exactly as defined,
//! without the anticipation / margin-of-error / "solid trend" overrides (judgement).
//! Sources and verification: library/cgtdd/.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

const BOOK: &str = "cgtdd";
/// Admitted ids (authors/goslin/admission/SOURCE-CONTRACT.md).
pub const REVIEWED: &[&str] = &["cgtdd_status", "cgtdd_dips", "cgtdd_put_call", "cgtdd_rel_strength"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

pub fn catalogue() -> Vec<StrategyDef> {
    let make = |id, name, group, dir, status, rules, notes| StrategyDef {
        id, name, group, session: 0, dir, status, needs_volume: false, needs_vix: false,
        needs_series: &[], book: BOOK, rules, notes, claim: None,
    };
    vec![
        make("cgtdd_status", "Three-point Status (Bullish long / Neutral flat / Bearish short)", "The Three-Point System (p.60-62)", "Long/Short", Status::Live,
            &["F|Trend line: \"a ten-week ; or 50-day, moving average of the price\" (p.61; \"SMR uses a 49-day moving average\" p.25 = p.trend_n 49). \"+1 point if the line is currently pointing up, zero (0) points if sideways, and minus one (-1) point if down\" (p.61). Pointing up = today's value > yesterday's, down = <, equal = sideways (Amibroker code shipped with the book: long_rising = Long_term > Ref(Long_term,-1)).",
              "F|Short line SL: \"a two-, three-, or four-day moving average of the closing price ... subtracting around a nine-, ten-, or eleven-day moving average\" (p.26); exact form from the TradeStation code shipped with the book: Plot1 = AVERAGE(C,3) - AVERAGE(C,10). Points on direction only: +1 up, 0 sideways, -1 down (p.60-61).",
              "F|Middle line ML: \"a smoothed out (around three weeks, i.e., 15-, 16- or 17-day) moving average of their short-term oscillator\" (p.27); TS code: Plot2 = AVERAGE(AVERAGE(C,3)-AVERAGE(C,10),16). \"+1/2 if up, -1/2 if down ... +1/2 if above zero, -1/2 if below\" (p.61); at exactly zero: \"you can either assign zero points\" (p.61, first option taken).",
              "F|\"when the trend is up, only count the pluses, and when the trend is down, only count the minuses. (In other words, do NOT 'net out' the total points\" (p.60).",
              "E|\"If the trend is up and the point total is plus two (+2) or more, then the trend/momentum 'Status' is 'Bullish' ... long positions are justified.\" (p.61) \"If the trend is down and the point total is minus two (-2) points or more ... 'Bearish' and short positions are justified.\" (p.62)",
              "F|Confirming rule: \"at least one half (1/2) point from the intermediate-term momentum line (ML) in the direction you wish to trade\" (p.62). Default on; p.confirm=0 drops it [labelled option: the book allows an override only when the trend is 'particularly solid', which is judgement].",
              "X|\"anytime the points total is between plus one and a half and minus one and a half points ... Status is Neutral ... 'sidelines' is the indicated position.\" (p.62) Loss exit: \"if you are long or short with the Status and it changes ... from Bullish or Bearish back to Neutral ... simply get out of the trade at the market.\" (p.114)",
              "E|Order: Status is read after the close (p.63, p.109 \"If after the market has closed you decide that a position is fully justified\"); act at the next open (\"Pick up the phone and place the order, at the market\" p.109). Bullish->Bearish reverses at that open. [Book's first try at a limit 'at unchanged' for 15-30 minutes is intraday, not modelled]"],
            "Book trades futures (stock index, currency, metals, grains). Run on the index instead (instrument swap only). No published statistics in the book (chart commentaries only). Not modelled (judgement, p.33, 43, 52, 62): margin-of-error (10/5/2 days), anticipating the lines, the 'solid trend' confirming-rule override, percent-of-margin profit taking. Position: one unit, always the Status position; flat at window start until the first Status change after it."),
        make("cgtdd_margin_profit", "Percent-of-margin profit taking (50/100/150% of margin)", "Third Law: Taking profits (p.111-112)", "Long/Short",
            Status::NotTestable("needs historical exchange initial-margin per contract, and the rule is 'begin to look for a good reason' / 'need a legitimate reason NOT to' (judgement)"),
            &["X|\"When the profit on a trade reaches 50 percent of margin, begin to look for a good reason to take profits\" (p.111)", "X|\"When the profit on a trade reaches 100 percent of margin (or more), you need a legitimate reason NOT to take profits.\" (p.111)", "X|Pyramid out: partial profits around 50%, 100%, 150% of margin, rest until Status is on verge of Neutral (p.111-112)"],
            "Not coded: margin history is missing and the exits are discretionary."),
        make("cgtdd_line_profit", "SL-extreme profit taking", "Third Law: Taking profits (p.112)", "Long/Short",
            Status::NotTestable("'nears or reaches a recent extreme' / 'past few months' highs' is unquantified and 'you can make a case' is judgement"),
            &["X|\"Anytime the SL ... nears or reaches a recent 'extreme' ... then you can make a case to take some profits\" (p.112)", "X|Exception: solid concurrent mode (p.112)"], ""),
        make("cgtdd_stops", "Line-pattern / price-chart / size-of-loss stops", "Third Law: Taking losses (p.114-115)", "Long/Short",
            Status::NotTestable("stop placement is 'somewhat of an art'; size-of-loss stops need margin history and are 'look at the line pattern' judgement"),
            &["X|Price-chart stop at \"the point where the price 'should' not go\" (p.114)", "X|Close-only / late-in-the-day stops (p.114)", "X|50% / 100% of margin loss review (p.115)"], "The objective part (exit on Status back to Neutral) is inside cgtdd_status."),
        make("cgtdd_dips", "Buy dips / sell rallies in a clear trend", "The Price (p.59, p.146 of the pdf)", "Long/Short", Status::Live,
            &["E|\"signal me any time a market in an uptrend was on the low price of the past three days and/or the high price of the past six days, and vice versa for downtrending markets\" (pdf 146). Buy on a 3-day low in an uptrend, take the profit on a 6-day high; mirror in a downtrend. Also \"a 'dip' is defined as two days down or the low of the past three days\" (p.59)",
              "F|Uptrend = the 50-day line points up (today's close above the close 50 days earlier), downtrend = down (p.61)",
              "X|Out on the 6-day high (long) or 6-day low (short). No stop is printed.",
              "F|3-day low / 6-day high on closing prices; order at the next open (p.109)."],
            "[3 unstated choices] (1) 'clear' trend read as the direction of the 50-day line; (2) 3-day low and 6-day high on closes, today included; (3) fill at the next open. No stop is printed, so a position is held until the 6-day extreme."),
        make("cgtdd_put_call", "CBOE put/call ratio extremes", "Put/Call Ratios on Stock Market (pdf 253-254)", "Long/Short", Status::Live,
            &["E|\".90 or higher is a bullish number\" (pdf 254): buy. \".50 or lower is a bearish number\": \"take profits and go to the sidelines temporarily (or, if very aggressive, go the other way)\"",
              "X|The extreme points to a turn \"for the next few weeks or month\" (pdf 254): out after 21 trading days, or at a .50 reading. p.short = 1 sells short at .50 (the printed aggressive use).",
              "F|CBOE equity-only put/call ratio, daily (the book's ratio on individual stocks); order at the next open."],
            "[3 unstated choices] (1) hold 21 trading days ('next few weeks or month'); (2) fill at the next open; (3) the S&P 500 index (or SPY) as the traded stock market. Ratio data is held 2003-10 to 2019-10. The book's index-option counts (pdf 254) are not used."),
        make("cgtdd_rel_strength", "Relative-strength ranking of futures (3-day average against 46-50 days back)", "Paper charts vs. computers (pdf 146)", "Long/Short", Status::Live,
            &["F|\"basis the average closing price of the past three days versus average closing price of the five days from forty-six to fifty days earlier\" (pdf 146)",
              "E|\"look to the strongest markets for potential buying situations and to the weakest for potential shorting situations\" (pdf 146): long the strongest uptrends (ratio above 1), short the weakest downtrends (below 1)",
              "X|Out at the next weekly ranking that no longer selects the market (\"on a frequent (at least weekly) basis\", pdf 117)."],
            "[4 unstated choices] (1) universe: the 30 Norgate futures of the vault's two futures ranking cards; (2) 4 markets each side (p.count); (3) ratio of the two averages on a compounded price index (point change / previous unadjusted close); (4) ranked on the last close of each week, traded at the next day's close (the index has closes only). Norgate data ends 2020-09-11."),
        make("cgtdd_chart_patterns", "Flags, breakouts, false breakouts, island reversals, divergences", "The Price / Divergences (p.56-59)", "Long/Short",
            Status::NotTestable("discretionary chart reading: no numbers for flags, support/resistance, islands or divergence highs"),
            &["E|Bull/bear flags, breakouts, false breakouts, island reversals (p.58-59)", "E|Price/SL divergences (p.56)"], ""),
        make("cgtdd_spike", "The Spike rule", "The Spike Rule (p.122-131)", "Long/Short",
            Status::NotTestable("needs a judgement of 'extraordinary' and whether the spike has a news cause"),
            &["F|Trend = standard 50-day moving average using the intraday spike price (p.122)", "E|With-trend, unexplained spikes = continuation; against-trend, news spikes = aberration (p.123)"], "No entry/exit numbers."),
        make("cgtdd_long_term", "Long-term relative-strength method", "Long-Term Trading Method (p.120-121)", "Long/Short",
            Status::NotTestable("needs a futures universe ranked by eye ('eyeballing'), adds 'whenever the SL moves back close to the zero line', and 'all of this requires judgment' (p.121)"),
            &["E|Long the strongest (uptrending) markets, short the weakest, compared at least weekly on their ten-week moving averages (p.120)", "A|Add when the SL moves back close to zero (p.121)"], ""),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "cgtdd_status" => ("cgtdd_status", "Goslin three-point Status", "Status position (SMA 50, 3-10, 16)"),
        "cgtdd_dips" => ("cgtdd_dips", "Goslin dips and rallies", "3-day low / 6-day high with the 50-day trend"),
        "cgtdd_put_call" => ("cgtdd_put_call", "Goslin put/call extremes", "CBOE ratio 0.90 / 0.50"),
        "cgtdd_rel_strength" => ("cgtdd_rel_strength", "Goslin relative strength", "weekly ranking of futures"),
        "cgtdd_margin_profit" | "cgtdd_line_profit" | "cgtdd_stops" => ("cgtdd_money", "Goslin profit taking and stops", ""),
        "cgtdd_chart_patterns" | "cgtdd_spike" | "cgtdd_long_term" => ("cgtdd_judgement", "Goslin chart reading", ""),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        "cgtdd_status" => Some(vec![
            p("trend_n", "Trend line SMA days (book 50; SMR 49)", 50., 40., 60., 1.),
            p("sl_fast", "SL fast SMA (TS code 3; book 2-4)", 3., 2., 4., 1.),
            p("sl_slow", "SL slow SMA (TS code 10; book 9-11)", 10., 9., 11., 1.),
            p("ml_n", "ML SMA of SL (TS code 16; book 15-17)", 16., 15., 17., 1.),
            p("confirm", "ML confirming half point required (1 book, 0 off)", 1., 0., 1., 1.),
            p("mode", "0 = Status, 1 = concurrent mode: trend and ML direction only (p.251)", 0., 0., 1., 1.),
        ]),
        "cgtdd_dips" => Some(vec![
            p("trend_n", "Trend line SMA days (book 50; SMR 49)", 50., 40., 60., 1.),
            p("low_n", "Entry: close at its extreme of N days (printed 3)", 3., 2., 5., 1.),
            p("high_n", "Exit: close at the other extreme of N days (printed 6)", 6., 4., 10., 1.),
        ]),
        "cgtdd_put_call" => Some(vec![
            p("buy", "Buy at this put/call ratio or higher (printed .90)", 0.9, 0.8, 1.2, 0.05),
            p("sell", "Sell at this ratio or lower (printed .50)", 0.5, 0.3, 0.6, 0.05),
            p("hold", "Trading days held (next few weeks or month)", 21., 5., 63., 1.),
            p("short", "1 = sell short at the low ratio", 0., 0., 1., 1.),
        ]),
        "cgtdd_rel_strength" => Some(vec![p("count", "Markets on each side", 4., 1., 8., 1.)]),
        _ => None,
    }
}

fn sign(d: f64) -> f64 { if d > 0. { 1. } else if d < 0. { -1. } else { 0. } }

/// Plain window mean, summed oldest-to-newest (no running sum, so equal add/drop prices give exactly equal values).
fn wsma(v: &[f64], n: usize) -> Vec<f64> {
    (0..v.len()).map(|i| if i + 1 < n { f64::NAN } else { v[i + 1 - n..=i].iter().fold(0., |a, b| a + b) / n as f64 }).collect()
}

/// Status per bar: +1 Bullish, -1 Bearish, 0 Neutral (missing lines = Neutral).
/// A moving average points up when the value added is above the value dropped (book p.33: "compare the price
/// you are adding to the moving average ... to the price you are taking off"), which equals MA[i] > MA[i-1].
pub fn status(c: &[f64], trend_n: usize, f: usize, s: usize, m: usize, confirm: bool, concurrent: bool) -> Vec<i8> {
    let (a, b) = (wsma(c, f), wsma(c, s));
    let sl: Vec<f64> = a.iter().zip(&b).map(|(x, y)| x - y).collect();
    let ml = wsma(&sl, m);
    (0..c.len()).map(|i| {
        if i < trend_n || i + 1 < s + m || !ml[i].is_finite() { return 0; }
        let (t, md, sd) = (sign(c[i] - c[i - trend_n]), sign(sl[i] - sl[i - m]), sign(sl[i] - sl[i - 1]));
        if t == 0. { return 0; }
        if concurrent { return if md == t { t as i8 } else { 0 }; }
        let ml_pts = if md == t { 0.5 } else { 0. } + if ml[i] * t > 0. { 0.5 } else { 0. };
        let pts = 1. + ml_pts + if sd == t { 1. } else { 0. };
        if pts >= 2. && (!confirm || ml_pts >= 0.5) { t as i8 } else { 0 }
    }).collect()
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !matches!(id, "cgtdd_status" | "cgtdd_dips" | "cgtdd_put_call") { return None; }
    let schema = params(id)?;
    if from > to || to >= x.r.len() { return None; }
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def).round().max(1.) as usize;
    let f = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    if id == "cgtdd_dips" { return Some(dips(x, from, to, g("trend_n"), g("low_n"), g("high_n"))); }
    if id == "cgtdd_put_call" {
        let Some(r) = x.series("CBOE_EQ_PCR") else { return Some(vec![]) };
        return Some(put_call(x, r, from, to, f("buy"), f("sell"), g("hold"), f("short") >= 0.5));
    }
    let conf = p.get("confirm").copied().unwrap_or(1.) >= 0.5;
    let st = status(&x.c, g("trend_n"), g("sl_fast"), g("sl_slow"), g("ml_n"), conf, f("mode") >= 0.5);
    let mut out = vec![];
    let mut cur: Option<Trade> = None;
    for i in from..to {
        let want = st[i] as f64;
        let have = cur.as_ref().map_or(0., |t| t.dir);
        if want == have { continue; }
        if let Some(mut t) = cur.take() {
            t.exit_i = i + 1; t.exit_px = x.o[i + 1]; t.signal_i = i;
            t.reason = if want == 0. { "Status back to Neutral · next open".into() } else { "Status reversed · next open".into() };
            out.push(t);
        }
        if want != 0. {
            cur = Some(Trade { dir: want, legs: vec![Leg { i: i + 1, px: x.o[i + 1], w: 1. }], exit_i: i + 1, exit_px: x.o[i + 1],
                reason: String::new(), entry_kind: "open", signal_i: i, open: false, exits: vec![] });
        }
    }
    if let Some(mut t) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
    Some(out)
}

/// An order decided on the close of bar i, filled at the next open.
fn open_at(x: &Ctx, i: usize, dir: f64) -> Trade {
    Trade { dir, legs: vec![Leg { i: i + 1, px: x.o[i + 1], w: 1. }], exit_i: i + 1, exit_px: x.o[i + 1], reason: String::new(), entry_kind: "open", signal_i: i, open: false, exits: vec![] }
}
fn close_at(x: &Ctx, i: usize, mut t: Trade, why: &str) -> Trade { t.exit_i = i + 1; t.exit_px = x.o[i + 1]; t.signal_i = i; t.reason = why.into(); t }
fn still_open(x: &Ctx, to: usize, mut t: Trade) -> Trade { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; t }

fn dips(x: &Ctx, from: usize, to: usize, trend_n: usize, low_n: usize, high_n: usize) -> Vec<Trade> {
    let c = &x.c;
    // close of bar i is the extreme of the last n closes, on the side `d` (+1 = highest)
    let extreme = |i: usize, n: usize, d: f64| c[i + 1 - n..=i].iter().all(|&v| (c[i] - v) * d >= 0.);
    let (mut out, mut cur) = (vec![], None::<Trade>);
    for i in from.max(trend_n).max(high_n)..to {
        if let Some(t) = cur.take() {
            if extreme(i, high_n, t.dir) { out.push(close_at(x, i, t, "6-day extreme · next open")); } else { cur = Some(t); }
            continue;
        }
        let d = sign(c[i] - c[i - trend_n]);
        if d != 0. && extreme(i, low_n, -d) { cur = Some(open_at(x, i, d)); }
    }
    if let Some(t) = cur { out.push(still_open(x, to, t)); }
    out
}

fn put_call(x: &Ctx, r: &[f64], from: usize, to: usize, buy: f64, sell: f64, hold: usize, short: bool) -> Vec<Trade> {
    let (mut out, mut cur) = (vec![], None::<Trade>);
    for i in from..to {
        let v = r[i];
        let sig = if v >= buy - 1e-9 { 1. } else if v > 0. && v <= sell + 1e-9 { -1. } else { 0. };
        if let Some(t) = cur.take() {
            let against = sig == -t.dir;
            if against || i + 1 - t.legs[0].i >= hold { out.push(close_at(x, i, t, if against { "opposite ratio extreme · next open" } else { "holding time · next open" })); }
            else { cur = Some(t); continue; }
            if !against { continue; }
        }
        if sig > 0. || (sig < 0. && short) { cur = Some(open_at(x, i, sig)); }
    }
    if let Some(t) = cur { out.push(still_open(x, to, t)); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn points_follow_the_book() {
        // steady rise: trend up, SL flat (0) -> pts = 1 + ML(0 dir, 0 loc)... use an accelerating rise instead
        let c: Vec<f64> = (0..120).map(|i| 100. + (i as f64).powi(2) * 0.01).collect();
        let s = status(&c, 50, 3, 10, 16, true, false);
        assert_eq!(s[119], 1); // trend up, SL up, ML up and above zero = +3
        let d: Vec<f64> = c.iter().map(|v| 300. - v).collect();
        assert_eq!(status(&d, 50, 3, 10, 16, true, false)[119], -1);
        let flat = vec![100.; 120];
        assert_eq!(status(&flat, 50, 3, 10, 16, true, false)[119], 0); // trend sideways = Neutral
    }
    #[test]
    fn put_call_holds_then_leaves() {
        let rows: Vec<crate::Row> = (0..8).map(|i| crate::Row { ticker: "SPY".into(), date: format!("2010-01-{:02}", i + 4), open: 10. + i as f64, high: 20., low: 1., close: 10., volume: None }).collect();
        let x = crate::connors::Ctx::new(&rows, &[], &[]);
        let t = put_call(&x, &[0.95, 0.7, 0.7, 0.7, 0.4, 0.95, 0.7, 0.7], 0, 7, 0.9, 0.5, 3, false);
        assert_eq!(t.iter().map(|t| (t.legs[0].i, t.exit_i, t.open)).collect::<Vec<_>>(), [(1, 4, false), (6, 7, true)]);
    }
    #[test]
    fn confirming_rule_needs_half_point_from_ml() {
        // trend up + SL up but ML down and below zero: 2 points, none from ML -> Neutral; without the rule -> Bullish
        let mut c: Vec<f64> = (0..100).map(|i| 100. + i as f64 * 0.5).collect();
        for k in 0..12 { c.push(149. - k as f64 * 1.5); }
        c.push(c[c.len() - 1] + 0.3);
        let n = c.len() - 1;
        assert!(c[n] > c[n - 50]);
        let a = status(&c, 50, 3, 10, 16, true, false);
        let b = status(&c, 50, 3, 10, 16, false, false);
        assert_eq!(a[n], 0);
        assert_eq!(b[n], 1);
    }
}

// Instrument admission: Goslin 2026-10-24 block, moved from instrument_policy.rs on 31 Oct 2026 (lane ST).
// Admission only for the module REVIEWED lists (authors/goslin/admission/SOURCE-CONTRACT.md); kept in one block to merge.
// Runs on actual indices, ETFs and stocks, US and India (index_etf_or_stock, nifty50 basket, declared application).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| matches!(def.book,"cgtdd") && def.id != "cgtdd_rel_strength" && (crate::books::cgtdd::reviewed(def.id)),
    label: "Chick Goslin traded the Status on futures (stock index, currency, metals, grains); runs on indices, ETFs and stocks, US and India, are a declared application, not the author's test. The author warns the Status alone is not a straight mechanical system; this tests it exactly as defined, without his judgement overrides.",
    basis: "F. H. Chick Goslin, Trading Day by Day (2002): three-point Status p.60-62 (50-day trend, 3-10 short line, 16-day middle line, confirming half point), get out when the Status returns to Neutral (p.114), orders at the next open (p.109). Reviewed in authors/goslin/admission/SOURCE-CONTRACT.md with independent chronological ledgers; no costs.",
};
