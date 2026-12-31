//! Gerald Appel, Winning Market Systems: 83 Ways to Beat the Market (Signalert / Windsor Books scan).
//! Only systems whose buy AND sell rules are stated mechanically are Live. Trendlines, chart
//! formations, cycles, "judgment" calls and indicators without an exit are NotTestable; systems
//! needing data the vault lacks are NeedsData. Page refs are printed pages (PDF page = printed + 6).
//! Sources, transcription and checks: library/apwms/. Shared helpers here are reused by apsmts/apoi.
use super::apta::bars;
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

/// Admitted 2026-10-24 (authors/appel/admission/SOURCE-CONTRACT.md): independent ledgers, US and India, 0 mismatches.
/// apwms_ma10_nyse (K8, 25 Dec 2026, R4 #810/#814) is not part of that admission: US markets only; reference authors/conv-1123/K8/appel/card_ref.py.
pub const REVIEWED: &[&str] = &["apwms_trin5", "apwms_trin5_nse", "apwms_updown_vol", "apwms_updown_vol_nse", "apwms_shadow", "apwms_ad10", "apwms_ad10_nse", "apwms_haurlan_long", "apwms_haurlan_int", "apwms_haurlan_short", "apwms_haurlan_long_nse", "apwms_haurlan_int_nse", "apwms_haurlan_short_nse", "apwms_ma10_nyse", "apwms_nvi1200", "apwms_stock_osc", "apwms_osc10_28", "apwms_last_half_hour", "apwms_first_last_half", "apwms_runaway_follow", "apwms_runaway_fade"];
/// Ported to NIFTY 50 minutes (US minutes of the book are not held): the only ticker these run on.
pub const HALF_HOUR: &[&str] = &["apwms_last_half_hour", "apwms_first_last_half"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

pub const BOOK: &str = "apwms";

// ------------------------------------------------------------------ shared helpers (also used by apsmts, apoi)

/// Exponential average with a given smoothing constant, started from the first finite value
/// ("Take your first data entry as the most recent exponential average", SMTS p.8; Haurlan, WMS p.144).
/// NaN inputs leave the average unchanged and give NaN on that bar.
pub fn ema_a(v: &[f64], a: f64) -> Vec<f64> {
    let mut e = f64::NAN;
    v.iter()
        .map(|&x| {
            if !x.is_finite() {
                return f64::NAN;
            }
            e = if e.is_finite() { e + a * (x - e) } else { x };
            e
        })
        .collect()
}

/// Simple moving average summed afresh over each window (left to right), NaN if any day in the window
/// is missing. Unlike a running sum it gives exact ties (close == average) when the arithmetic is exact,
/// so "crosses above/below" is not triggered by rounding drift.
pub fn sma(v: &[f64], n: usize) -> Vec<f64> {
    (0..v.len())
        .map(|i| if i + 1 >= n && v[i + 1 - n..=i].iter().all(|x| x.is_finite()) { v[i + 1 - n..=i].iter().sum::<f64>() / n as f64 } else { f64::NAN })
        .collect()
}

/// Linearly weighted moving average, weights 1..n (SMTS p.6-7 worksheet).
pub fn wma(v: &[f64], n: usize) -> Vec<f64> {
    let den = (n * (n + 1) / 2) as f64;
    (0..v.len())
        .map(|i| if i + 1 >= n { (0..n).map(|k| v[i + 1 - n + k] * (k + 1) as f64).sum::<f64>() / den } else { f64::NAN })
        .collect()
}

/// Number of finite values seen up to and including each bar (for stabilization periods).
pub fn seen(v: &[f64]) -> Vec<usize> {
    let mut n = 0;
    v.iter().map(|x| { n += x.is_finite() as usize; n }).collect()
}

fn trade(dir: f64, i: usize, px: f64) -> Trade {
    Trade { dir, legs: vec![Leg { i, px, w: 1.0 }], exit_i: i, exit_px: px, reason: String::new(), entry_kind: "close", signal_i: i, open: false, exits: vec![] }
}

/// Long/short (or long-only) runner on bars `idx`, every fill at the close of the signal bar.
/// `step(k, i)` returns the position the rules want (+1 long, -1 short, 0 flat) or None (no change).
/// With `long_only`, -1 means flat. Rule state runs from the first bar; a position the rules already
/// hold at `from` is not reported (it starts virtual), and no entry is taken on the last bar `to`.
pub fn run_ls(x: &Ctx, idx: &[usize], from: usize, to: usize, long_only: bool, mut step: impl FnMut(usize, usize) -> Option<(i8, String)>) -> Vec<Trade> {
    let (mut out, mut cur, mut pos) = (vec![], None::<Trade>, 0i8);
    for (k, &i) in idx.iter().enumerate() {
        if i > to {
            break;
        }
        let Some((want, why)) = step(k, i) else { continue };
        let want = if long_only { want.max(0) } else { want };
        if want == pos {
            continue;
        }
        if let Some(mut t) = cur.take() {
            t.exit_i = i;
            t.exit_px = x.c[i];
            t.signal_i = i;
            t.reason = why;
            out.push(t);
        }
        pos = want;
        if want != 0 && i >= from && i < to {
            cur = Some(trade(want as f64, i, x.c[i]));
        }
    }
    if let Some(mut t) = cur {
        t.exit_i = to;
        t.exit_px = x.c[to];
        t.signal_i = to;
        t.reason = "open".into();
        t.open = true;
        out.push(t);
    }
    out
}

/// The fill of an order for day i's open: that day's close while the open is stale (R4 #814 (3)).
fn next_fill(x: &Ctx, i: usize) -> (f64, &'static str) {
    let r = &x.r[i];
    let stale = crate::gate::real_open_from(&r.ticker).is_some_and(|c| r.date.as_str() < c) || x.o[i] == x.c[i - 1];
    if stale { (x.c[i], "close") } else { (x.o[i], "open") }
}

/// Move close fills to the next bar's open. On a stale day (before the index has real opens, R4 #283, or
/// an open repeating the previous close) the fill is that next day's close (R4 #814 (3)). A signal on the
/// last bar has no next bar: that trade stays open.
fn at_next_open(x: &Ctx, to: usize, t: &mut [Trade]) {
    let fill = |i: usize| next_fill(x, i);
    for t in t {
        let i = t.legs[0].i + 1;
        let (px, kind) = fill(i);
        t.legs[0].i = i;
        t.legs[0].px = px;
        t.entry_kind = kind;
        if !t.open && t.exit_i < to {
            t.exit_i += 1;
            t.exit_px = fill(t.exit_i).0;
        } else if !t.open {
            t.open = true;
            t.reason = "open".into();
        }
    }
}

pub const NYSE_AD: &[&str] = &["NYSE_ADV_DEC.Advances", "NYSE_ADV_DEC.Declines"];
pub const NSE_AD: &[&str] = &["NSE_ADV_DEC.Advances", "NSE_ADV_DEC.Declines"];
const NYSE_TRIN: &[&str] = &["NYSE_ADV_DEC.Advances", "NYSE_ADV_DEC.Declines", "NYSE_ADV_DEC.AdvVolume", "NYSE_ADV_DEC.DecVolume"];
const NSE_TRIN: &[&str] = &["NSE_ADV_DEC.Advances", "NSE_ADV_DEC.Declines", "NSE_ADV_DEC.AdvVolume", "NSE_ADV_DEC.DecVolume"];
const NYSE_BREADTH: &[&str] = &["NYSE_ADV_DEC.Advances", "NYSE_ADV_DEC.Declines", "NYSE_ADV_DEC.AdvVolume", "NYSE_ADV_DEC.DecVolume"];
const NYSE_VOL: &[&str] = &["NYSE_ADV_DEC.AdvVolume", "NYSE_ADV_DEC.DecVolume"];
const NSE_VOL: &[&str] = &["NSE_ADV_DEC.AdvVolume", "NSE_ADV_DEC.DecVolume"];

/// Moving total of the last n finite-or-not values (NaN if any day in the window lacks data).
pub fn moving_total(v: &[f64], n: usize) -> Vec<f64> {
    sma(v, n).iter().map(|m| m * n as f64).collect()
}

/// Days 1..=n of `v` are all finite and `pred` holds for each.
fn all_last(v: &[f64], i: usize, n: usize, pred: impl Fn(f64) -> bool) -> bool {
    i + 1 >= n && (0..n).all(|k| v[i - k].is_finite() && pred(v[i - k]))
}

// ------------------------------------------------------------------ catalogue

const fn side_note() -> &'static str {
    "Long and short (stop-and-reverse) by default: the book scores its own buy/sell systems as long AND short trades (Table I p.106-107: \"Profitable Signals: 13 long, 9 short\"; A-D System #2 p.138: \"Six of sixteen sell signals were profitable\"). p.side=1 = long only (sell = go flat). Fills at the close of the signal day."
}

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, group, dir, status, series: &'static [&'static str], rules, notes| StrategyDef {
        id, name, group, session: 0, dir, status, needs_volume: false, needs_vix: false, needs_series: series,
        book: BOOK, rules, notes, claim: None,
    };
    use Status::*;
    let mut v = vec![
        // ---- Ch 2 Volume
        d("apwms_trin5", "Short Term Trading Index (TRIN), 5-day average · NYSE", "Ch 2 · Volume System #10", "Long/Short", Live, NYSE_TRIN,
            &["F|\"Number of Stocks Advancing / Number of Stocks Declining ÷ Advancing Volume / Declining Volume = Short Term Trading Index\" (p.36); 800/400 ÷ 5,000,000/2,000,000 = .80 (p.37)",
              "F|\"plotting a five-day moving average of the Short Term Trading Index, based on total daily activity\" (p.37)",
              "E|\"a buy when it falls below 1.00\" (p.37). Buy (cover short) on the close.",
              "X|\"A sell signal is generated when the five day moving average of the Short Term Trading Index rises above 1.00\" (p.37). Sell (and sell short) on the close."],
            side_note()),
        d("apwms_trin5_nse", "Short Term Trading Index (TRIN), 5-day average · NSE", "Ch 2 · Volume System #10", "Long/Short", Live, NSE_TRIN,
            &["F|TRIN = (advances / declines) ÷ (advancing volume / declining volume) (p.36-37), from NSE breadth",
              "E|Buy when the 5-day average falls below 1.00 (p.37)",
              "X|Sell when the 5-day average rises above 1.00 (p.37)"],
            "India mapping: NSE advances, declines and advancing/declining volume instead of NYSE. Long and short by default (see the NYSE version); p.side=1 long only."),
        d("apwms_updown_vol", "Up volume vs down volume, 10-day averages · NYSE", "Ch 2 · Volume System #16", "Long/Short", Live, NYSE_VOL,
            &["F|\"Plots of ten-day moving averages of up volume and down volume\" (p.42). Up volume = volume of advancing issues, down volume = volume of declining issues.",
              "E|\"Market buy and sell signals are often generated by a crossing of the up and down volume lines ... So long as the up volume line remains above the down volume line a bullish condition continues to exist.\" (p.42) Buy when the 10-day up-volume average crosses above the down-volume average.",
              "X|\"when the ten-day moving average of down volume exceeds the ten-day moving average of up volume, a sell signal is generated\" (p.42)"],
            side_note()),
        d("apwms_updown_vol_nse", "Up volume vs down volume, 10-day averages · NSE", "Ch 2 · Volume System #16", "Long/Short", Live, NSE_VOL,
            &["E|Buy when the 10-day average of advancing-issue volume crosses above that of declining-issue volume (p.42)",
              "X|Sell when the 10-day average of down volume exceeds that of up volume (p.42)"],
            "India mapping: NSE advancing/declining volume. Long and short by default; p.side=1 long only."),
        // ---- Ch 5 moving averages
        d("apwms_shadow", "Larry Williams' Shadow Line (10-week MA vs its one-week-ahead shadow)", "Ch 5 · Moving Average System #5", "Long/Short", Live, &[],
            &["F|\"Employ a standard ten-week moving average line, plotted at the last price of the series. Draw a second line, parallel to the first but projected one week ahead (the shadow line).\" (p.114) Weekly closes (last trading day of each week); shadow this week = last week's average.",
              "E|\"A buy signal is generated when the moving average crosses from below to above its 'shadow line'.\" (p.114) i.e. this week's 10-week average rises above last week's. Buy on the weekly close.",
              "X|\"A sell signal is generated when it crosses from above to below its 'shadow line'.\" (p.114)"],
            "Book example: Natomas 1970-72 (Figure 11); results are only described (\"a clear majority\" of good signals). Run on the indices (instrument swap). Long and short by default (book's convention, see Table I p.106); p.side=1 long only."),
        d("apwms_ma10_nyse", "NYSE Composite vs its 10-day average (Moving Average System #1)", "Ch 5 · Moving Average System #1", "Long/Short", Live, &["NYSE_COMP"],
            &["F|\"Compute and maintain a 10-day moving average of the closing levels of the New York Stock Exchange Composite Index.\" (p.101) The signal is read from the NYSE Composite; the chosen market is traded (the book also trades the Dow, p.107).",
              "E|\"Signals are generated on the days that the last NYSE Index daily closing rises above (buy) and falls below (sell) its 10-day moving average.\" (p.101) Buy (cover short) on that close.",
              "X|The reverse signal: sell (and sell short) on the close the NYSE Composite falls below its 10-day average (Table I, p.106: each trade runs \"to Reverse signal\")."],
            "Book, Table I p.106-107, 15 September 1970 to 7 April 1972: 34 signals; net 32.36 NYSE points and 483.89 Dow points; \"the market advanced\" 190 Dow points. Compared with the Norgate NYSE Composite (today's rebased index, about 10.57 times the level then printed): all 34 signals are found, 30 on the printed day and 4 one day apart. 2 Nov 1970 and 13 Sep 1971: the close was within 0.01 point of its average. 17 Feb 1971: the printed NYSE figure 53.68 is the close of 18 Feb, the day of our signal. 30 Jun 1971: ours is 29 Jun, cause unknown. Trading the Dow on our own signal closes gives 444.07 points over the 33 closed trades against 462.21 from the printed prices. Costs are not included; the book warns that trading every signal pays only if a round trip costs 1.5% or less (p.107). Long and short by default; p.side=1 long only. The default fills at the signal close - not tradable; Table I prints these prices. p.next_open=1 fills at the next open; on a stale day (before the index has real opens: DJI 2016, SPX 2014, NDX 2001; or an open equal to the previous close) it fills at that next day's close instead. A close equal to its average leaves the position as it is. The 10-day average runs over the days that have a NYSE Composite value; a day without one gives no signal. US markets only: the signal is known at the New York close, after Indian markets have closed. Related card: capttm_price_ma (a price against its own average; the Dow's own 10-day average matches only 14 of the 34 printed signals). The printed NYSE parts 24.50 and 7.82 add to 32.32, not the printed 32.36. Norgate's NYSE Composite has no value on 21 trading days of 1982-1989; such a day gives no signal, the position is kept and the average skips it."),
        // ---- Ch 7 A-D line
        d("apwms_ad10", "A-D overbought-oversold indicator: 10-day total of advances minus declines, zero crossings · NYSE", "Ch 7 · Advance-Decline System #2", "Long/Short", Live, NYSE_AD,
            &["F|\"Plot a 10-day moving total of the advances minus declines ... On the eleventh day, add the figures for that day; subtract the first day's figures.\" (p.138)",
              "E|\"Use of a crossing of the zero line to generate buy and sell signals\" (p.138): buy when the 10-day total crosses above 0.",
              "X|Sell (and sell short) when it crosses below 0 (p.138)."],
            "Book test: Sept 1970-March 1972, 32 signals; 10 of 16 long signals profitable (+197.58 Dow points), 6 of 16 sell signals profitable (+20.48); total +218.06 vs market +189.24 (p.138). Run on DJI to compare. Long and short (as tested); p.side=1 long only."),
        d("apwms_ad10_nse", "A-D 10-day total zero crossings · NSE", "Ch 7 · Advance-Decline System #2", "Long/Short", Live, NSE_AD,
            &["F|10-day moving total of NSE advances minus declines (p.138)",
              "E|Buy when it crosses above 0 (p.138)", "X|Sell (and sell short) when it crosses below 0 (p.138)"],
            "India mapping: NSE breadth. Long and short by default; p.side=1 long only."),
        // ---- R4 #1304 (K2, 31 Dec 2026)
        d("apwms_nvi1200", "Negative Volume Index, 1200-unit swings", "Ch 2 · Volume (Negative Volume Index)", "Long", Live, NYSE_BREADTH,
            &["F|\"The NVI itself is a cumulative plot of advances minus declines on the New York Stock Exchange, charted only on days in which that day's volume is lower than the volume of the day previous.\" (PDF p.51)",
              "E|\"the NVI should drop steadily, rally at least 1200 units, drop again at least 1200 units, and then rally through the old highs\" (PDF p.51). Buy on the close the line passes above the rally's high.",
              "X|\"Bear markets are signalled when previous low points are violated.\" (PDF p.51) Sell on the close the line falls below the last swing low.",
              "F|Unstated, chosen here (R4 #1304): the old high is the top of the last completed 1200-unit rally; swings are measured on daily closing values of the line with a 1200-unit reversal; a day's volume is advancing plus declining volume."],
            "No results are printed to compare with. 1200 units is the printed 1972 figure; far fewer issues traded then, so today the same 1200 is a much smaller swing. The book adds that \"some discretion may be useful\"; none is applied. The signal is read from NYSE breadth and the chosen market is traded at that close. Long or flat. US markets only."),
        d("apwms_stock_osc", "Stock oscillator: 3-day against 10-day average with a turn stop (Moving Average System #2)", "Ch 5 · Moving Average System #2", "Long/Short", Live, &[],
            &["F|\"you compute the last 3-day moving average and the 10-day moving average. The differential between the two is plotted and becomes the oscillator.\" (PDF p.116)",
              "E|\"Buy when the 3-day moving average crosses above the 10-day.\" (PDF p.116) Mirror: sell short when it crosses below.",
              "X|\"place stop orders just below the price level at which the oscillator last started to turn up. Keep raising your stops as the stock rises until stopped out\" (PDF p.117). Reverse for shorts.",
              "F|Unstated, chosen here (R4 #1304): the stop is the low (short: the high) of the day the oscillator last turned up (down), the first day it rose after not rising; the stop only tightens; while a position is open an opposite crossing does nothing."],
            "Not coded: \"until ... a significant channel extremity is reached\" and the overbought / oversold levels (p.117), both judged by eye; the book also advises using it with the market oscillator. The book writes this for stocks. No results are printed (charts only). The stop rests from the day after entry; a close already past it is stopped at the next open. p.side=1 long only."),
        d("apwms_osc10_28", "Market oscillators, 10-day and 28-day together", "Ch 5 · Moving Average System #1 (trading tactics)", "Long/Short", Live, &["NYSE_COMP"],
            &["F|NYSE Composite close minus its 10-day average, and minus its 28-day average (PDF p.107, p.113-114).",
              "E|\"Buy only if both oscillators are uptrended, preferably as they cross zero simultaneously\" (PDF p.114): buy when both are above zero. Sell short only when both are below zero.",
              "X|\"You may sell on the 10-day signal but do not short unless the 28-day oscillator has also rendered a sell signal. You may cover shorts based upon the 10-day signal\" (PDF p.114).",
              "F|Unstated, chosen here (R4 #1304): \"uptrended\" and \"simultaneously\" are read as both oscillators above zero on the same close."],
            "Same data and construction as apwms_ma10_nyse; no results are printed for the pair. p.next_open=1 fills at the next open (next close on a stale day). p.side=1 long only. US markets only."),
        d("apwms_last_half_hour", "Last half hour down (up) four days running · NIFTY port", "Ch 6 · Time Cycle System #8", "Long/Short", Live, &[],
            &["F|The last half hour of the session: the book's 3:00-3:30 (PDF p.139); here 15:00-15:30 on NIFTY 50.",
              "E|\"when the market declines during the final half hour 4 or 5 days in a row, a rally can be expected to begin within 5 trading days. Conversely, should the 3-3:30 period show a rise 4-5 days running, a decline may be anticipated\" (PDF p.139). Buy (short) at the next open after the fourth day.",
              "X|Close after 10 trading days.",
              "F|Unstated, chosen here (R4 #1304): signal on the fourth day of the run; entry at the next open; held 10 trading days, the author's limit for the companion rule; one position at a time."],
            "A PORT: the book means the US market, whose minute data is not held, so the rule runs on NIFTY 50 one-minute data from its first day. A day without usable minutes ends the run. No results are printed. p.side=1 long only."),
        d("apwms_first_last_half", "First and last half hour against the day · NIFTY port", "Ch 6 · Time Cycle System #8", "Long/Short", Live, &[],
            &["F|The first and last half hour of the session, counted from the opening time of that day (9:55 until 2009, 9:15 now) and to 15:30 on NIFTY 50 (PDF p.139).",
              "E|\"If the market rises during the day, but falls during the first and last half hour periods, expect a 30-40 point decline to begin within 1-4 trading days.\" (PDF p.139) Sell short at the next open. Mirror: a falling day with both half hours rising: buy.",
              "X|\"generally complete within 10 trading days from the 'contrary signal'\" (PDF p.139): close on the tenth trading day after the signal.",
              "F|Unstated, chosen here (R4 #1304): the day rises when it closes above the previous close; a half hour falls when it ends below where it began; entry at the next open; one position at a time."],
            "A PORT: the book means the US market, whose minute data is not held, so the rule runs on NIFTY 50 one-minute data from its first day. The book's 30-40 point objective (Dow points of 1972) is not used. No results are printed. p.side=1 long only."),
        d("apwms_runaway_follow", "Two-day runaway: follow it (Misc System #10)", "Ch 9 · Misc System #10", "Long/Short", Live, &[],
            &["F|\"A 'Two-Day Runaway' is a period of two trading days in a row in which the Dow covers a span of 22 or more points, between intraday high and intraday low.\" (PDF p.201) 22 points on a Dow of about 900 (Figure 16) is taken as 2.4% of the first day's open.",
              "E|\"The direction of a two-day runaway usually determines the short term direction of the market.\" (Rule #1) Enter that way at the next open.",
              "X|\"cancelled if within three trading days following the second day of the runaway, the Dow Jones Industrial Average touches or breaks the starting level of the runaway\" (Rule #2); otherwise out at the next open after an opposite runaway.",
              "F|Unstated, chosen here (R4 #1304): direction is the second close against the first open; the start level is the two days' low (up) or high (down); two runaways do not share a day; the cancel exit is a resting stop."],
            "No results are printed for following a runaway. Before real opens exist on an index the fill is the next day's close. p.side=1 long only."),
        d("apwms_runaway_fade", "Series of four two-day runaways: take the other side (Rule #7)", "Ch 9 · Misc System #10", "Long/Short", Live, &[],
            &["F|Two-day runaway: two days whose high-to-low span is 2.4% or more of the first day's open (the book's 22 Dow points, PDF p.201).",
              "E|\"Following the completion of a series of four or five two-day runaways in the same direction, take positions within two trading days, in the opposite direction\" (PDF p.202). One runaway the other way is offset by one extra; \"two break the series.\" Enter at the next open.",
              "X|\"Hold the new position until the next short term reversal.\" (PDF p.202) Out at the next open after a runaway against the position.",
              "F|Unstated, chosen here (R4 #1304): a series of 4; entry on the first of the two days; the short term reversal is the next runaway against the position; direction and non-overlap as in apwms_runaway_follow."],
            "Book: January 1971 to March 1972, over 380 Dow points for the 4 series and over 310 for the 5 series with \"no losses\", but \"these results presume action taken at the best available level on the first or second trading day after the signal\" (PDF p.202); they are quoted, not compared. p.n=5 is the five series. p.side=1 long only."),
    ];
    for (nse, term) in [(false, "long"), (false, "int"), (false, "short"), (true, "long"), (true, "int"), (true, "short")] {
        let id: &'static str = match (nse, term) {
            (false, "long") => "apwms_haurlan_long",
            (false, "int") => "apwms_haurlan_int",
            (false, "short") => "apwms_haurlan_short",
            (true, "long") => "apwms_haurlan_long_nse",
            (true, "int") => "apwms_haurlan_int_nse",
            _ => "apwms_haurlan_short_nse",
        };
        let name: &'static str = match id {
            "apwms_haurlan_long" => "Haurlan Index, long term (1%) zero crossings · NYSE",
            "apwms_haurlan_int" => "Haurlan Index, intermediate term (10%) zero crossings · NYSE",
            "apwms_haurlan_short" => "Haurlan Index, short term (50%) zero crossings, 2-day confirmation · NYSE",
            "apwms_haurlan_long_nse" => "Haurlan Index, long term (1%) · NSE",
            "apwms_haurlan_int_nse" => "Haurlan Index, intermediate term (10%) · NSE",
            _ => "Haurlan Index, short term (50%), 2-day confirmation · NSE",
        };
        let rules: &'static [&'static str] = match term {
            "long" => &["F|\"Long Term: Today's index = C + .01 (P - C) where C = yesterday's Long Term Haurlan Index, P = today's N.Y.S.E. advances minus declines\" (p.142); \"200 days to stabilize the data\" (p.144). Started from the first day's A-D; no signals during the first 200 breadth days.",
                "E|\"For each of these, the basic buy and sell indicator is a cross over and below the zero line\" (p.144): buy when the index crosses above 0.",
                "X|Sell (and sell short) when it crosses below 0 (p.144)."],
            "int" => &["F|\"Intermediate Term: Today's index = B + .1 (P - B)\" (p.144); \"the stabilization period required is 20 days\" (p.144)",
                "E|Buy when the index crosses above the zero line (p.144)", "X|Sell (and sell short) when it crosses below the zero line (p.144)"],
            _ => &["F|\"Short Term: Today's index = A + .5 (P - A) or (A+P)/2\" (p.144); \"The stabilization period is 3 days\" (p.144)",
                "E|\"in the case of the short term index, the reading must remain above or below zero for two days to confirm the signal\" (p.144): buy on the second consecutive day above 0.",
                "X|Sell (and sell short) on the second consecutive day below 0 (p.144)."],
        };
        v.push(d(id, name, "Ch 7 · Advance-Decline System #4 (Haurlan Index)", "Long/Short", Live, if nse { NSE_AD } else { NYSE_AD }, rules,
            if nse { "India mapping: NSE advances minus declines. Long and short by default; p.side=1 long only." } else { "Book shows the three indices for 1970-72 (Figure 4, p.143), e.g. week of June 19-23 1972: short -150 -54 -59 -195 -216, intermediate -125 -108 -104 -127 -142, long -32 -31 -31 -34 -36. No trade results are printed. Card-specific unstated choice (R4 #400/#404/#408; the same for the long, intermediate and short indices): (1) a reading exactly at zero is neither above nor below zero, so it gives no signal and the position is kept (for the short index it also breaks the run of two consecutive days). Honest total: 1 card-specific choices. Engine-wide defaults / declared adaptations (labelled, not counted, R4 #404): the index starts from the first day's advances minus declines (printed, p.144), the default fill, one position at a time, no costs, the data window, daily bars. Long and short by default (book's convention, Table I p.106, A-D #2 p.138); p.side=1 long only." }));
    }
    let nt = |id, name, group, why| d(id, name, group, "Long", NotTestable(why), &[], &[], "");
    let nd = |id, name, group, why, rules| d(id, name, group, "Long/Short", NeedsData(why), &[], rules, "");
    v.extend([
        nt("apwms_trendlines", "Trendline systems #1-#8 (incl. Key-Volume chart segments)", "Ch 1 · Trendlines", "discretionary: every signal needs a hand-drawn trendline (p.1-20)"),
        nt("apwms_volume_judgement", "Volume systems #1-#9, #15, #17 (climaxes, OBV and A/D divergences, Martel, Worden, VPT, Equivolume)", "Ch 2 · Volume", "discretionary: divergences, trendlines and \"previous high/low\" are not defined (p.21-44). The Negative Volume Index is coded (apwms_nvi1200)"),
        nt("apwms_trin10_obos", "10-day TRIN overbought/oversold (.70-.80 / 1.15-1.30) and 10/25-day TRIN crossings", "Ch 2 · Volume System #11", "no trade rule: levels are areas that shift between bull and bear markets; the 10/25-day crossing gives no direction (p.37)"),
        nt("apwms_trin_intraday", "Intraday TRIN readings (175-200, 1.20, below 1.00)", "Ch 2 · Volume System #10", "intraday and judgemental (\"down five to six points\"), no exit (p.37, p.132)"),
        nd("apwms_oar", "Odd-lot / option activity ratio (OAR) top and bottom signals", "Ch 2 · Volume System #13", "needs weekly NYSE volume and listed option volume (not in the vault); put/call 4-week change rule also needs put/call history (p.38)",
            &["F|Weekly NYSE volume ÷ option volume, 10-week average (p.38)", "E|Bottom signal: both readings below 0.75 (p.38)", "X|Top signal: both readings above 1.25 (p.38)"]),
        nd("apwms_blocks_ase", "Big block activity; AMEX/NYSE volume ratio", "Ch 2 · Volume Systems #12, #14", "needs block-trade counts and AMEX volume history (p.38-39)", &[]),
        nt("apwms_chart_patterns", "Chart formations (flags, triangles, head and shoulders, gaps ...)", "Ch 3 · Chart formations", "discretionary chart reading (p.45-66)"),
        nt("apwms_point_figure", "Point and figure systems #1-#8 (Chartcraft 3-point reversal)", "Ch 4 · Point and figure", "#1-#7 are counts and judgement; #8 (\"ascending column exceeds the previous ascending column by at least one square\", p.89) duplicates kftsm_pf (box p.box; WMS scale: 2 points above 100) - not re-coded"),
        nt("apwms_ma_tactics", "Moving average tactics: oscillator levels, channel extremities", "Ch 5 · Moving averages", "still open: the +-2.00 overbought / oversold levels and the stock oscillator's channel extremity are judged by eye (PDF p.114-117). Coded elsewhere: System #2 (apwms_stock_osc), the 10 and 28-day pair (apwms_osc10_28), Gordon's 40-week rule (svmws_200d_gordon)"),
        nt("apwms_ma_projection", "Centered moving average channels and price objectives (Systems #3, #4)", "Ch 5 · Moving averages", "price projections, not trades (p.111-113)"),
        nt("apwms_cycles", "Time cycles, Hurst, Elliott, price/time objectives, best months", "Ch 6 · Time cycles", "cycle lows and projections are judgement; the Hirsch month table is a statistic without a trade rule (p.115-133). The half-hour rules are coded as NIFTY ports (apwms_last_half_hour, apwms_first_last_half)"),
        nt("apwms_breadth_climax", "Breadth climaxes, unchanged issues, McClellan oscillator, plurality, industry groups", "Ch 7 · Advance-Decline Systems #1, #5, #6", "no trade rule: \"a retracement ... may be expected\" (p.138); McClellan: \"buy as soon as it turns up from a multiple bottom formation\" (judgement, p.145-146)"),
        nt("apwms_haller", "Haller theory: weekly A-D legs, net new highs, Dow yield", "Ch 7 · Advance-Decline System #3", "not coded (R4 #1304): the Trend Buy / Trend Sell and Bottom Buy read weekly counts of new highs and lows, which are not held (only daily counts, and a weekly count is not their sum); the Dow yield condition is not held either; the Top Sell uses hand-picked legs (PDF p.147-148)"),
        nt("apwms_fundamental", "Fundamental systems #1-#10 (growth, P/E, payout time, money and credit, muni yields, fund cash, Dow yield, utilities, balance sheets, Value Line)", "Ch 8 · Fundamental", "fundamental data and judgement; no complete buy/sell rule except the Confidence Index (p.147-170)"),
        nd("apwms_confidence", "Barron's Confidence Index vs its 10-month average", "Ch 8 · Fundamental (Gordon)", "needs Barron's Confidence Index monthly history (not in the vault)",
            &["E|\"Buy signals are generated by a 1 1/2 point penetration up through the moving average\" (10-month, p.164)", "X|\"sell signals by the same penetration down\" (p.164)"]),
        nt("apwms_sentiment", "Short interest, specialist and odd-lot short ratios, Zweig sell signal, Investors Intelligence", "Ch 9 · Potpourri", "levels without exits (\"There is no automatic signal level\", p.183) and data not in the vault"),
        nd("apwms_glamex", "Glamour index (Glamex) vs its 10-day average", "Ch 9 · Misc System #4", "needs daily closes of the nine 1972 glamour stocks (Burroughs, DEC, Disney, IBM, Memorex, Polaroid, Telex, Teleprompter, Xerox)",
            &["F|Sum of the nine prices with multipliers (Disney x2, Telex x5, Teleprompter x4), divided by 9 (p.182)", "E|\"A buy signal is generated when the glamour index rises above its ten day moving average\" (p.183)", "X|\"a sell when it closes below its ten day moving average\" (p.183)"]),
        nd("apwms_mas", "Most Active Stocks (MAS) indicator, +-3 crossings", "Ch 9 · Misc System #7", "needs the daily list of the fifteen most active NYSE stocks and their direction",
            &["F|Daily net of the fifteen most active stocks up minus down; MAS = 30-day moving total / 3 (p.188)", "E|\"Intermediate buy signals are generated when the 30-day moving average crosses above plus three.\" (p.188)", "X|\"Sell signals are generated when it crosses below minus three.\" (p.188)"]),
        nt("apwms_nhnl_actives", "New highs/new lows levels; most actives interpretation; composites", "Ch 9 · Misc Systems #6-#8", "levels without exits and composites without weights (p.186-189)"),
        nt("apwms_momentum_5ddo", "Maxwell 5-day oscillator (5DDO)", "Ch 9 · Misc System #9", "\"does not render automatic signals ... require judgment\" (p.190-195)"),
        nt("apwms_runaways", "Two-day runaways: what is not coded", "Ch 9 · Misc System #10", "coded as apwms_runaway_follow and apwms_runaway_fade (PDF p.201-202). Still open: the book's claim of no losses assumes the best price of the two days, so it is quoted and not compared"),
        nd("apwms_trading_range", "Long-term trading range stocks (Villella/Robertson)", "Ch 9 · Misc System #11", "needs a stock universe with five-year highs and lows; selling is in increments by judgement (p.197-198)", &[]),
        nt("apwms_money_savers", "Convertibles, warrants, hedging, options, no-load funds; the Master System checklist", "Ch 10-11", "not market-timing rules (p.199-223)"),
        nt("apwms_dow_200_deviation", "Dow deviation from its 200-day average (+-130 points)", "Preface to the second edition", "no exit: \"Simply watch for the extremes and take action\" (Preface)"),
    ]);
    v
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "apwms_trin5" => ("apwms_trin", "Short Term Trading Index (TRIN)", "5-day · NYSE"),
        "apwms_trin5_nse" => ("apwms_trin", "Short Term Trading Index (TRIN)", "5-day · NSE"),
        "apwms_updown_vol" => ("apwms_vol", "Up/down volume averages", "NYSE"),
        "apwms_updown_vol_nse" => ("apwms_vol", "Up/down volume averages", "NSE"),
        "apwms_shadow" => ("apwms_ma", "Moving average systems", "Shadow line"),
        "apwms_ma10_nyse" => ("apwms_ma", "Moving average systems", "NYSE Composite, 10-day"),
        "apwms_last_half_hour" => ("apwms_half", "Half-hour signals", "Last half hour, 4 days"),
        "apwms_first_last_half" => ("apwms_half", "Half-hour signals", "First and last against the day"),
        "apwms_runaway_follow" => ("apwms_runaway", "Two-day runaways", "Follow"),
        "apwms_runaway_fade" => ("apwms_runaway", "Two-day runaways", "Fade a series"),
        "apwms_osc10_28" => ("apwms_ma", "Moving average systems", "NYSE Composite, 10 and 28-day"),
        "apwms_stock_osc" => ("apwms_ma", "Moving average systems", "3/10 stock oscillator"),
        "apwms_ad10" => ("apwms_ad", "A-D oscillators", "10-day total · NYSE"),
        "apwms_ad10_nse" => ("apwms_ad", "A-D oscillators", "10-day total · NSE"),
        "apwms_haurlan_long" => ("apwms_haurlan", "Haurlan Index", "Long term · NYSE"),
        "apwms_haurlan_int" => ("apwms_haurlan", "Haurlan Index", "Intermediate · NYSE"),
        "apwms_haurlan_short" => ("apwms_haurlan", "Haurlan Index", "Short term · NYSE"),
        "apwms_haurlan_long_nse" => ("apwms_haurlan", "Haurlan Index", "Long term · NSE"),
        "apwms_haurlan_int_nse" => ("apwms_haurlan", "Haurlan Index", "Intermediate · NSE"),
        "apwms_haurlan_short_nse" => ("apwms_haurlan", "Haurlan Index", "Short term · NSE"),
        s if s.starts_with("apwms_") => ("apwms_other", "Other Winning Market Systems material", ""),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let side = || p("side", "1 = long only (sell = flat); 0 = long and short (book)", 0., 0., 1., 1.);
    Some(match id {
        "apwms_trin5" | "apwms_trin5_nse" => vec![p("n", "TRIN average days", 5., 2., 20., 1.), p("level", "Signal level", 1., 0.7, 1.3, 0.05), side(),
            p("tyw", "Rule: 0 = the book's crossing of the level; 1 = Tharp TYW p.222: buy above 1.2, sell short below 0.8, once the close has moved that way", 0., 0., 1., 1.),
            p("hold", "Days held under rule 1 (TYW: one to three)", 3., 1., 3., 1.),
             p("overnight", "1 = one day's TRIN above 1.30 buy / below 0.70 short, close to next open (Fontanills p.90-91)", 0., 0., 1., 1.)],
        "apwms_updown_vol" | "apwms_updown_vol_nse" => vec![p("n", "Volume average days", 10., 3., 30., 1.), side()],
        "apwms_shadow" => vec![p("n", "Moving average weeks", 10., 3., 40., 1.), p("lead", "Shadow lead weeks", 1., 1., 8., 1.), side()],
        "apwms_ad10" | "apwms_ad10_nse" => vec![p("n", "Moving total days", 10., 3., 30., 1.), side()],
        "apwms_ma10_nyse" => vec![p("n", "NYSE Composite average days", 10., 3., 50., 1.), p("next_open", "Fill: 0 = signal close (Table I; not tradable), 1 = next open (next close on a stale day)", 0., 0., 1., 1.), side()],
        "apwms_haurlan_long" | "apwms_haurlan_long_nse" => vec![p("k", "Smoothing constant", 0.01, 0.005, 0.05, 0.005), p("stab", "Stabilization days", 200., 0., 400., 10.), side()],
        "apwms_haurlan_int" | "apwms_haurlan_int_nse" => vec![p("k", "Smoothing constant", 0.1, 0.05, 0.3, 0.01), p("stab", "Stabilization days", 20., 0., 100., 5.), side()],
        "apwms_haurlan_short" | "apwms_haurlan_short_nse" => vec![p("k", "Smoothing constant", 0.5, 0.2, 0.8, 0.05), p("stab", "Stabilization days", 3., 0., 20., 1.),
            p("confirm", "Days above/below zero to confirm", 2., 1., 5., 1.), side(),
            p("long", "Buy above this level (with short: 100 and -150, one day, D050224 PDF p.489); 0 = the zero rule", 0., 0., 500., 10.), p("short", "Sell below this level; 0 = the zero rule", 0., -500., 0., 10.)],
        "apwms_nvi1200" => vec![p("swing", "Swing size, A-D units", 1200., 400., 5000., 100.)],
        "apwms_stock_osc" => vec![p("fast", "Short average days", 3., 2., 10., 1.), p("slow", "Long average days", 10., 5., 40., 1.), side()],
        "apwms_osc10_28" => vec![p("fast", "Short oscillator days", 10., 3., 20., 1.), p("slow", "Long oscillator days", 28., 15., 60., 1.), p("next_open", "Fill: 0 = signal close, 1 = next open (next close on a stale day)", 0., 0., 1., 1.), side()],
        "apwms_last_half_hour" => vec![p("days", "Half hours in a row", 4., 2., 6., 1.), p("hold", "Trading days held", 10., 1., 20., 1.), side()],
        "apwms_first_last_half" => vec![p("hold", "Trading days from the signal to the exit", 10., 2., 20., 1.), side()],
        "apwms_runaway_follow" => vec![p("span", "Two-day span, % of the first open", 2.4, 1., 6., 0.1), p("cancel", "Days the start level cancels", 3., 0., 10., 1.), side()],
        "apwms_runaway_fade" => vec![p("span", "Two-day span, % of the first open", 2.4, 1., 6., 0.1), p("n", "Runaways in a series", 4., 2., 6., 1.), side()],
        _ => return None,
    })
}

/// Two-day runaway completed on day i: (direction, start level). Runaways do not share a day.
fn runaways(x: &Ctx, to: usize, span: f64) -> Vec<Option<(i8, f64)>> {
    let mut out = vec![None; to + 1];
    let mut free = 0;
    for i in 1..=to {
        let (hi, lo, first) = (x.h[i].max(x.h[i - 1]), x.l[i].min(x.l[i - 1]), x.o[i - 1]);
        if i - 1 < free || !(hi - lo >= span / 100. * first) || x.c[i] == first { continue; }
        out[i] = Some(if x.c[i] > first { (1, lo) } else { (-1, hi) });
        free = i + 1;
    }
    out
}

/// Does the series ending at the last of `dirs` reach `n` (one runaway the other way costs an extra one; two break it)?
fn series_full(dirs: &[i8], n: usize) -> bool {
    let Some(&d) = dirs.last() else { return false };
    let (mut same, mut other, mut inside) = (0, 0, 0);
    for &e in dirs.iter().rev() {
        if e == d { same += 1; inside = other; } else { other += 1; if other > 1 { break; } }
    }
    same >= n + inside
}

/// Entries and runaway exits at the next open (R4 #1304). `cancel` > 0: a stop at the start level for that many days after day 2.
fn runaway_trades(x: &Ctx, from: usize, to: usize, fade: bool, span: f64, n: usize, cancel: usize, long_only: bool) -> Vec<Trade> {
    let run = runaways(x, to, span);
    let (mut out, mut cur): (Vec<Trade>, Option<(Trade, f64, usize)>) = (vec![], None); // trade, stop level, last stop day
    let (mut dirs, mut full) = (Vec::<i8>::new(), [false; 2]);
    for i in 1..=to {
        if let Some((mut t, level, until)) = cur.take() {
            let after_fill = t.legs[0].i < i || t.entry_kind == "open";
            if after_fill && i <= until && (if t.dir > 0. { x.l[i] <= level } else { x.h[i] >= level }) {
                t.exit_i = i;
                t.exit_px = if t.dir > 0. { x.o[i].min(level) } else { x.o[i].max(level) };
                t.signal_i = i;
                t.reason = "start level touched: cancelled".into();
                out.push(t);
            } else {
                cur = Some((t, level, until));
            }
        }
        let Some((d, level)) = run[i] else { continue };
        dirs.push(d);
        let want = if fade {
            let now = series_full(&dirs, n);
            let k = (d > 0) as usize;
            let new = now && !full[k];
            full[k] = now;
            if new { -d } else { 0 }
        } else { d };
        if i == to { continue; }
        let (px, kind) = next_fill(x, i + 1);
        if cur.as_ref().is_some_and(|c| c.0.dir * (d as f64) < 0.) {
            let mut t = cur.take().unwrap().0;
            t.exit_i = i + 1;
            t.exit_px = px;
            t.signal_i = i;
            t.reason = "runaway against the position".into();
            out.push(t);
        }
        if cur.is_none() && want != 0 && i >= from && !(long_only && want < 0) {
            let mut t = trade(want as f64, i + 1, px);
            t.entry_kind = kind;
            cur = Some((t, level, if fade { 0 } else { i + cancel }));
        }
    }
    if let Some((mut t, _, _)) = cur {
        t.exit_i = to;
        t.exit_px = x.c[to];
        t.signal_i = to;
        t.reason = "open".into();
        t.open = true;
        out.push(t);
    }
    out
}

/// Signal on day i (+1 buy, -1 short), entry at the next open, exit at the close of day i + hold; one position at a time.
fn hold_after(x: &Ctx, from: usize, to: usize, hold: usize, long_only: bool, sig: &[i8]) -> Vec<Trade> {
    let (mut out, mut free) = (vec![], from);
    for i in from..to {
        let d = sig[i];
        if d == 0 || i < free || (long_only && d < 0) { continue; }
        let open = i + hold > to;
        let e = if open { to } else { i + hold };
        let mut t = trade(d as f64, i + 1, x.o[i + 1]);
        t.entry_kind = "open";
        t.exit_i = e;
        t.exit_px = x.c[e];
        t.signal_i = i;
        t.open = open;
        t.reason = if open { "open" } else { "time exit" }.into();
        out.push(t);
        free = e;
    }
    out
}

/// Direction of the first and of the last half hour of day i (+1 rose, -1 fell, 0 flat); None without minutes.
fn half_hours(x: &Ctx, i: usize) -> Option<(i8, i8)> {
    let (open, close, m, _) = crate::intraday_ep::day_bars(x, i, 30)?;
    let dir = |from: u16, to: u16| -> Option<i8> {
        let mut w = m.iter().filter(|z| z.m >= from && z.m < to);
        let first = w.next()?;
        let c = w.last().map_or(first.c, |z| z.c);
        Some(if c > first.o { 1 } else if c < first.o { -1 } else { 0 })
    };
    Some((dir(open, open + 30)?, dir(close - 30, close)?))
}

/// Position after each value of an indexed line: +1 once it passes the last completed swing high (which
/// followed a completed swing low and high), 0 once it breaks the last completed swing low.
fn swing_breaks(v: &[f64], size: f64) -> Vec<i8> {
    let (mut hi, mut lo, mut dir, mut pos) = (f64::NAN, f64::NAN, 0i8, 0i8);
    let (mut pivots, mut last_high, mut last_low) = (0usize, f64::NAN, f64::NAN);
    v.iter().map(|&x| {
        if !x.is_finite() { return pos; }
        hi = hi.max(x);
        lo = lo.min(x);
        if dir >= 0 && hi - x >= size { last_high = hi; pivots += 1; dir = -1; lo = x; }
        else if dir <= 0 && x - lo >= size { last_low = lo; pivots += 1; dir = 1; hi = x; }
        // the last pivot high has a low and a high before it
        if pivots >= 3 && x > last_high { pos = 1; }
        if x < last_low { pos = 0; }
        pos
    }).collect()
}

/// Moving Average System #2 (PDF p.116-117): enter on the crossing close, leave only on the resting stop.
fn stock_osc(x: &Ctx, from: usize, to: usize, fast: usize, slow: usize, long_only: bool) -> Vec<Trade> {
    let (f, s) = (sma(&x.c, fast), sma(&x.c, slow));
    // rounded: a flat oscillator must tie exactly, not turn on the last bit of the two sums
    let o: Vec<f64> = f.iter().zip(&s).map(|(a, b)| ((a - b) * 1e8).round() / 1e8).collect();
    let (mut out, mut cur): (Vec<Trade>, Option<(Trade, f64)>) = (vec![], None);
    let (mut up, mut dn) = (f64::NAN, f64::NAN); // low of the last turn-up day, high of the last turn-down day
    for i in 2..=to {
        if let Some((mut t, stop)) = cur.take() {
            let hit = if t.dir > 0. { x.l[i] < stop } else { x.h[i] > stop };
            if hit {
                t.exit_i = i;
                t.exit_px = if t.dir > 0. { x.o[i].min(stop) } else { x.o[i].max(stop) };
                t.signal_i = i;
                t.reason = "stop at the oscillator's last turn".into();
                if t.legs[0].i >= from { out.push(t); }
            } else {
                cur = Some((t, stop));
            }
        }
        if o[i] > o[i - 1] && o[i - 1] <= o[i - 2] { up = x.l[i]; if let Some((t, stop)) = &mut cur { if t.dir > 0. { *stop = stop.max(up); } } }
        if o[i] < o[i - 1] && o[i - 1] >= o[i - 2] { dn = x.h[i]; if let Some((t, stop)) = &mut cur { if t.dir < 0. { *stop = stop.min(dn); } } }
        if cur.is_none() && i < to {
            let d = if o[i] > 0. && o[i - 1] <= 0. { 1. } else if o[i] < 0. && o[i - 1] >= 0. && !long_only { -1. } else { 0. };
            let stop = if d > 0. { up } else { dn };
            if d != 0. && stop.is_finite() { cur = Some((trade(d, i, x.c[i]), stop)); }
        }
    }
    if let Some((mut t, _)) = cur {
        if t.legs[0].i >= from {
            t.exit_i = to;
            t.exit_px = x.c[to];
            t.signal_i = to;
            t.reason = "open".into();
            t.open = true;
            out.push(t);
        }
    }
    out
}

/// Haurlan index: X = X + k (P - X), started at the first finite P. NaN on days without breadth.
pub fn haurlan(p: &[f64], k: f64) -> Vec<f64> {
    ema_a(p, k)
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, prm: &Params) -> Option<Vec<Trade>> {
    let mut out = run_trades(id, x, from, to, prm)?;
    crate::books::relabel::apply(&mut out, prm, params(id), &[("10-week average crossed", "{n}-week average crossed"), ("10-day A-D total", "{n}-day A-D total"), ("its 10-day average", "its {n}-day average")]);
    Some(out)
}

fn run_trades(id: &str, x: &Ctx, from: usize, to: usize, prm: &Params) -> Option<Vec<Trade>> {
    let schema = params(id)?;
    if from > to || to >= x.r.len() {
        return None;
    }
    let g = |k: &str| prm.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let u = |k: &str| g(k).round().max(1.0) as usize;
    let lo = schema.iter().any(|d| d.key == "side") && g("side") > 0.5;
    let nse = id.ends_with("_nse");
    let daily: Vec<usize> = (0..x.r.len()).collect();
    let sgn = |v: f64, lv: f64| if v > lv { Some(1i8) } else if v < lv { Some(-1) } else { None };
    // R4 #933 / #926: `side` is read on the series' own history (`past` rows before bar 0); the state standing there is not entered
    let standing_run = |past: usize, side: &dyn Fn(usize) -> i8, up: &str, dn: &str| {
        let mut standing = (0..past).rev().map(side).find(|s| *s != 0).unwrap_or(0);
        run_ls(x, &daily, from, to, lo, |_, i| {
            let s = side(past + i);
            if s == 0 || s == standing { return None; }
            standing = 0;
            Some((s, if s > 0 { up } else { dn }.into()))
        })
    };
    Some(match id {
        "apwms_trin5" | "apwms_trin5_nse" => {
            let s = if nse { NSE_TRIN } else { NYSE_TRIN };
            let Some((past, y)) = super::history(x, s) else { return Some(vec![]) };
            let t: Vec<f64> = (0..y[0].len()).map(|i| {
                let v = (y[0][i] / y[1][i]) / (y[2][i] / y[3][i]);
                if v.is_finite() { v } else { f64::NAN }
            }).collect();
            // Fontanills, Trading Options For Dummies p.90-91 (option, R4 #1056): one day's TRIN, held from the close to the next open
            if g("overnight") >= 0.5 {
                let mut out = vec![];
                for i in from..to {
                    let v = t[past + i];
                    let d = if v > 1.3 { 1. } else if v < 0.7 { -1. } else { continue };
                    let mut tr = trade(d, i, x.c[i]);
                    tr.exit_i = i + 1; tr.exit_px = x.o[i + 1]; tr.signal_i = i;
                    tr.reason = if d > 0. { "TRIN above 1.30: sold at the next open" } else { "TRIN below 0.70: covered at the next open" }.into();
                    out.push(tr);
                }
                return Some(out);
            }
            let m = super::own_rows(&[&t], f64::NAN, |c| sma(&c[0], u("n")));
            let lv = g("level");
            if g("tyw") > 0.5 {
                // TYW p.222: a high TRIN average marks a possible bottom, a low one a top; price has to confirm
                let mut t = vec![];
                let mut cur: Option<(usize, f64)> = None;
                let trade = |e: usize, d: f64, i: usize, open: bool| Trade { dir: d, legs: vec![Leg { i: e, px: x.c[e], w: 1.0 }], exit_i: i, exit_px: x.c[i],
                    reason: if open { "open".into() } else { "time exit (Tharp p.222)".into() }, entry_kind: "close", signal_i: i, open, exits: vec![] };
                for i in from.max(1)..=to {
                    if let Some((e, d)) = cur {
                        if i - e < u("hold") { continue; }
                        t.push(trade(e, d, i, false));
                        cur = None;
                    }
                    let v = m[past + i];
                    let d = if v > 1.2 { 1.0 } else if v < 0.8 { -1.0 } else { 0.0 };
                    if i < to && d * (x.c[i] - x.c[i - 1]) > 0.0 && (d > 0.0 || !lo) { cur = Some((i, d)); }
                }
                if let Some((e, d)) = cur { t.push(trade(e, d, to, true)); }
                return Some(t);
            }
            // below the level = buy, above = sell
            standing_run(past, &|j| sgn(lv, m[j]).filter(|_| m[j].is_finite()).unwrap_or(0), "TRIN average below 1.00", "TRIN average above 1.00")
        }
        "apwms_updown_vol" | "apwms_updown_vol_nse" => {
            let s = if nse { NSE_VOL } else { NYSE_VOL };
            let Some((past, y)) = super::history(x, s) else { return Some(vec![]) };
            let (mu, md) = (super::own_rows(&[&y[0]], f64::NAN, |c| sma(&c[0], u("n"))), super::own_rows(&[&y[1]], f64::NAN, |c| sma(&c[0], u("n"))));
            standing_run(past, &|j| sgn(mu[j], md[j]).filter(|_| mu[j].is_finite() && md[j].is_finite()).unwrap_or(0), "up-volume average above down-volume average", "down-volume average exceeds up-volume average")
        }
        "apwms_shadow" => {
            let idx = bars(x, 1);
            let cl: Vec<f64> = idx.iter().map(|&i| x.c[i]).collect();
            let ma = sma(&cl, u("n"));
            let lead = u("lead");
            run_ls(x, &idx, from, to, lo, |k, _| {
                if k < lead || !(ma[k].is_finite() && ma[k - lead].is_finite()) { return None; }
                sgn(ma[k], ma[k - lead]).map(|s| (s, if s > 0 { "10-week average crossed above its shadow" } else { "10-week average crossed below its shadow" }.into()))
            })
        }
        "apwms_ma10_nyse" => {
            let Some((past, y)) = super::history(x, &["NYSE_COMP"]) else { return Some(vec![]) }; // R4 #933
            let m = super::own_rows(&[&y[0]], f64::NAN, |c| sma(&c[0], u("n")));
            let mut t = standing_run(past, &|j| sgn(y[0][j], m[j]).filter(|_| m[j].is_finite()).unwrap_or(0), "NYSE Composite closed above its 10-day average", "NYSE Composite closed below its 10-day average");
            if g("next_open") > 0.5 { at_next_open(x, to, &mut t) }
            t
        }
        "apwms_nvi1200" => {
            let Some((past, y)) = super::history(x, NYSE_BREADTH) else { return Some(vec![]) };
            let (mut sum, mut prev) = (0.0, f64::NAN);
            let line: Vec<f64> = (0..y[0].len()).map(|j| {
                let (ad, vol) = (y[0][j] - y[1][j], y[2][j] + y[3][j]);
                if !(ad.is_finite() && vol.is_finite()) { return f64::NAN; }
                if vol < prev { sum += ad; }
                prev = vol;
                sum
            }).collect();
            let pos = swing_breaks(&line, g("swing"));
            let mut held = past > 0 && pos[past - 1] > 0; // standing at `from`: not entered (R4 #933)
            run_ls(x, &daily, from, to, true, |_, i| {
                let s = pos[past + i];
                if held { if s > 0 { return None; } held = false; }
                Some((s, if s > 0 { "NVI passed its old high" } else { "NVI broke its previous low" }.into()))
            })
        }
        "apwms_last_half_hour" => {
            let n = u("days");
            let (mut run, mut sig) = (0i32, vec![0i8; to + 1]);
            for i in 0..=to {
                let d = half_hours(x, i).map_or(0, |h| h.1) as i32;
                run = if d == 0 { 0 } else if run.signum() == d { run + d } else { d };
                // a falling run buys, a rising run sells
                if run.unsigned_abs() as usize == n { sig[i] = -run.signum() as i8; }
            }
            hold_after(x, from, to, u("hold"), lo, &sig)
        }
        "apwms_first_last_half" => {
            let mut sig = vec![0i8; to + 1];
            for i in from.max(1)..=to {
                let Some((a, b)) = half_hours(x, i) else { continue };
                let day = if x.c[i] > x.c[i - 1] { 1 } else if x.c[i] < x.c[i - 1] { -1 } else { 0 };
                if day != 0 && a == -day && b == -day { sig[i] = -day; }
            }
            hold_after(x, from, to, u("hold"), lo, &sig)
        }
        "apwms_runaway_follow" => runaway_trades(x, from, to, false, g("span"), 1, g("cancel").round().max(0.0) as usize, lo),
        "apwms_runaway_fade" => runaway_trades(x, from, to, true, g("span"), u("n"), 0, lo),
        "apwms_stock_osc" => stock_osc(x, from, to, u("fast"), u("slow"), lo),
        "apwms_osc10_28" => {
            let Some((past, y)) = super::history(x, &["NYSE_COMP"]) else { return Some(vec![]) };
            let avg = |n: usize| super::own_rows(&[&y[0]], f64::NAN, |c| sma(&c[0], n));
            let (a, b) = (avg(u("fast")), avg(u("slow")));
            let mut state = 0i8;
            let pos: Vec<i8> = (0..y[0].len()).map(|j| {
                let (f, s) = (y[0][j] - a[j], y[0][j] - b[j]);
                if f.is_finite() && s.is_finite() {
                    if (state > 0 && f < 0.) || (state < 0 && f > 0.) { state = 0; }
                    if state == 0 { state = if f > 0. && s > 0. { 1 } else if f < 0. && s < 0. { -1 } else { 0 }; }
                }
                state
            }).collect();
            let mut standing = if past > 0 { pos[past - 1] } else { 0 };
            let mut t = run_ls(x, &daily, from, to, lo, |_, i| {
                let s = pos[past + i];
                if standing != 0 { if s == standing { return None; } standing = 0; }
                Some((s, if s > 0 { "both oscillators above zero" } else if s < 0 { "both oscillators below zero" } else { "10-day oscillator crossed zero" }.into()))
            });
            if g("next_open") > 0.5 { at_next_open(x, to, &mut t) }
            t
        }
        "apwms_ad10" | "apwms_ad10_nse" => {
            let Some((past, ad)) = super::history(x, if nse { NSE_AD } else { NYSE_AD }) else { return Some(vec![]) };
            let p: Vec<f64> = ad[0].iter().zip(&ad[1]).map(|(a, d)| a - d).collect();
            let t = super::own_rows(&[&p], f64::NAN, |c| moving_total(&c[0], u("n")));
            standing_run(past, &|j| sgn(t[j], 0.0).filter(|_| t[j].is_finite()).unwrap_or(0), "10-day A-D total crossed above 0", "10-day A-D total crossed below 0")
        }
        _ if id.starts_with("apwms_haurlan_") => {
            let Some((past, ad)) = super::history(x, if nse { NSE_AD } else { NYSE_AD }) else { return Some(vec![]) }; // R4 #933
            let p: Vec<f64> = ad[0].iter().zip(&ad[1]).map(|(a, d)| a - d).collect();
            let h = haurlan(&p, g("k"));
            let n_seen = seen(&p);
            let stab = g("stab").round().max(0.0) as usize;
            let conf = if id.contains("_short") { u("confirm") } else { 1 };
            // R4 #1236 row 5074, default off: the short term's printed levels, no confirmation days
            let (long, short) = if id.contains("_short") { (g("long"), g("short")) } else { (0., 0.) };
            let side = |j: usize| -> i8 {
                if !h[j].is_finite() || n_seen[j] <= stab { return 0; }
                if long != 0. || short != 0. { return if h[j] > long { 1 } else if h[j] < short { -1 } else { 0 }; }
                if all_last(&h, j, conf, |v| v > 0.0) { 1 } else if all_last(&h, j, conf, |v| v < 0.0) { -1 } else { 0 }
            };
            standing_run(past, &side, "Haurlan index above zero", "Haurlan index below zero")
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn haurlan_matches_the_books_worked_examples() {
        // long term (p.144): 50, then 800-400 = +400 -> 50 + .01*350 = 53.5 ("54" rounded)
        assert!((haurlan(&[50., 400.], 0.01)[1] - 53.5).abs() < 1e-9);
        // intermediate: 250, then 400-800 = -400 -> 250 + .1*(-650) = 185
        assert!((haurlan(&[250., -400.], 0.1)[1] - 185.).abs() < 1e-9);
        // short: (260 + 140)/2 = 200
        assert!((haurlan(&[260., 140.], 0.5)[1] - 200.).abs() < 1e-9);
    }
    #[test]
    fn wma_matches_the_smts_worksheet() {
        // SMTS p.7: ten NYSE closes, weights 1..10, 2949.90 / 55 = 53.63
        let v = [53.00, 52.50, 52.00, 52.35, 52.75, 53.00, 54.00, 54.25, 54.25, 54.45];
        assert!((wma(&v, 10)[9] - 2949.90 / 55.0).abs() < 1e-9);
    }
    #[test]
    fn next_open_shifts_fills_and_leaves_a_last_bar_signal_open() {
        let rows: Vec<crate::Row> = (0..5).map(|i| crate::Row { ticker: "T".into(), date: format!("2000-01-0{}", i + 3), open: 10. + i as f64, high: 20., low: 1., close: 15., volume: Some(1.) }).collect();
        let x = Ctx::new(&rows, &rows, &[]);
        let mut a = trade(1.0, 1, 15.);
        a.exit_i = 3;
        let mut b = trade(-1.0, 2, 15.);
        b.exit_i = 4;
        let mut t = vec![a, b];
        at_next_open(&x, 4, &mut t);
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px, t[0].open), (2, 12., 4, 14., false));
        assert_eq!((t[1].legs[0].i, t[1].exit_i, t[1].open), (3, 4, true));
        // stale days fill at that day's close: an open repeating the previous close, and any DJI day before 2016
        for (ticker, open2) in [("T", 15.), ("DJI", 12.)] {
            let mut rows = rows.clone();
            rows.iter_mut().for_each(|r| r.ticker = ticker.into());
            rows[2].open = open2;
            let mut t = vec![trade(1.0, 1, 15.)];
            t[0].exit_i = 3;
            at_next_open(&Ctx::new(&rows, &rows, &[]), 4, &mut t);
            assert_eq!((t[0].legs[0].px, t[0].entry_kind), (15., "close"));
        }
    }
    #[test]
    fn ma10_nyse_is_refused_outside_the_us() {
        let d = catalogue().into_iter().find(|d| d.id == "apwms_ma10_nyse").unwrap();
        for (ticker, stock) in [("NIFTY 50", false), ("RELIANCE", true)] {
            assert!(crate::instrument_policy::check(&d, ticker, stock).unwrap().note.contains("US markets only"), "{ticker}");
        }
        assert!(crate::instrument_policy::check(&d, "DJI", false).is_none());
        let rows = [crate::Row { ticker: "NIFTY 50".into(), date: "2000-01-03".into(), open: 1., high: 1., low: 1., close: 1., volume: None }];
        let issue = crate::readiness::check(&Ctx::new(&rows, &rows, &rows), &d, 0, 0, &Default::default()).unwrap();
        assert!(issue.note.contains("US markets only"), "{}", issue.note);
    }
    #[test]
    fn nvi_needs_down_up_down_then_a_new_high() {
        // fall 12, rise 13, fall 12, pass the old high, then break the last low
        let v = [20., 8., 21., 9., 20., 22., 30., 8.];
        assert_eq!(swing_breaks(&v, 12.), [0, 0, 0, 0, 0, 1, 1, 0]);
    }
    #[test]
    fn a_series_offsets_one_reverse_runaway_and_breaks_on_two() {
        assert!(series_full(&[1, 1, 1, 1], 4));
        assert!(!series_full(&[1, 1, -1, 1, 1], 4));
        assert!(series_full(&[1, 1, -1, 1, 1, 1], 4));
        assert!(!series_full(&[1, 1, -1, 1, -1, 1, 1], 4));
        assert!(series_full(&[-1, 1, 1, 1, 1], 4));
    }
    #[test]
    fn trin_worked_example() {
        // p.37: 800/400 ÷ 5,000,000/2,000,000 = .80
        assert!(((800.0f64 / 400.0) / (5e6 / 2e6) - 0.8).abs() < 1e-12);
    }
}
