//! Michael S. Jenkins, "Basic Day Trading Techniques" (StockCyclesForecast.com 2007; book id `jenkbr`, catalogue row D042496), printed p.10-12 and the worked trades p.58-59:
//! "the breaking of the low of the high bar is a sell, and the breaking above the high of the low bar is a buy signal"; "most trades ... should be held until some sign of a
//! reversal is given"; the stop "at a minimum, the second bar back" ("they can break one, but not two"). Lane K6 (16 Dec 2026). Reference authors/conv-1214/K6/jenkbr_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "jenkbr";
const ID: &str = "jenkbr_reversal_bars";

const NOTE: &str = "[Stated rule with worked trades + 4 counted unstated choices (#339/#400)] Jenkins prints the reversal rule and a two-bars-back stop as a rule of thumb that 'only works about 70% of the time at best' (that is the author's own estimate, not a tested result) and shows chart examples (S&P and stocks, p.10-12 and p.58-59, Figure labels 'Exceed high of lowest low = Buy', 'Exceed low of highest high = Sell', 'Cover, 2nd back'); no trade list or statistic is printed, so nothing is compared. The book says the method works on all time frames; daily bars are used here (declared). Counted choices: (1) which bar is the 'high bar' or 'low bar': the highest-high (lowest-low) bar since the last entry or exit, the signal fires on a later bar; (2) fills: the break is a stop order filled at the level, or at the open when the bar opens beyond it, and a sell signal while long exits and reverses at the same price; (3) the stop is the low (high for shorts) of the bar two back, trailed each bar, a stop-out leaves the position flat and a fresh reference window starts that bar, so 'Buy again, High exceeded Low's High' needs a new low bar first (option stop 0 = no stop, signals only); (4) intrabar order on a daily bar: the entry bar is not tested against the stop, and when a bar reaches both the sell level and the stop the higher level is hit first (a flat bar that reaches both the buy and the sell level takes the level nearer the open). Run on index price series at one fixed unit, no costs. The overlap fade (p.25-27), square-root levels, angles and moon cycles are not coded. The reference window restarts at every entry and exit, so the rule flips every few days (about one trade per 2.7 days on NIFTY 50: 2,887 trades in 30 years); that is the literal reading, not a tuned one. It also runs on the US indices and ETFs (admission index and ETF).";

pub fn catalogue() -> Vec<StrategyDef> {
    let mut v = vec![StrategyDef { id: ID, name: "Jenkins reversal bars: break the low of the highest-high bar to sell, break the high of the lowest-low bar to buy, stop two bars back", group: "Basic Day Trading Techniques · Reversals and stops", dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
            "E|\"Our reversals can now be summarized as 'the breaking of the low of the high bar' is a sell, and 'the breaking above the high of the low bar' is a buy signal.\" (p.10)",
            "X|\"most trades that last 4 hours to 4 days should be held until some sign of a reversal is given\" (p.10); the stop \"at a minimum, the second bar back\" - \"they can break one, but not two\" (p.11)",
        ] }];
    v.extend(more_catalogue());
    v
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    if let Some(c) = CARDS.iter().find(|c| c.id == id) { return Some((c.id, c.name, "Jenkins rule")); }
    (id == ID).then_some(("jenkbr", "Jenkins reversal bars", "Break the low of the high bar, stop two bars back"))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return more_params(id); }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("stop", "Stop at the extreme of the bar this many bars back (printed: the second bar back; 0 = no stop)", 2., 0., 5., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return more_run(id, x, from, to, p); }
    if from >= to || to >= x.r.len() { return None; }
    let back = p.get("stop").copied().unwrap_or(2.).round().max(0.) as usize;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out: Vec<Trade> = Vec::new();
    let mut pos: Option<(f64, usize, f64)> = None; // direction, entry bar, entry price
    let mut k = from; // last entry or exit bar: the reference windows start here
    let (mut hh, mut ll) = (from, from);
    let push = |out: &mut Vec<Trade>, d: f64, e: usize, ep: f64, i: usize, xp: f64, why: &str, open: bool| out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: i, exit_px: xp, reason: why.into(), entry_kind: "limit", signal_i: i, open, exits: vec![] });
    for i in from + 1..=to {
        let sell_lvl = if hh < i { Some(l[hh]) } else { None }; // break below the low of the highest-high bar
        let buy_lvl = if ll < i { Some(h[ll]) } else { None };   // break above the high of the lowest-low bar
        let stopl = |d: f64| -> Option<f64> { if back == 0 || i < back { None } else if d > 0. { Some(l[i - back]) } else { Some(h[i - back]) } };
        let mut event: Option<(f64, &str)> = None; // fill price for the first event of the bar, with its kind
        match pos {
            Some((d, _, _)) if d > 0. => {
                let sl = sell_lvl.filter(|v| l[i] <= *v); let st = stopl(d).filter(|v| l[i] <= *v);
                match (sl, st) { (Some(a), Some(b)) => event = Some((a.max(b).min(o[i]), if a >= b { "sell" } else { "stop" })), (Some(a), None) => event = Some((a.min(o[i]), "sell")), (None, Some(b)) => event = Some((b.min(o[i]), "stop")), _ => {} }
            }
            Some((_, _, _)) => {
                let bl = buy_lvl.filter(|v| h[i] >= *v); let st = stopl(-1.).filter(|v| h[i] >= *v);
                match (bl, st) { (Some(a), Some(b)) => event = Some((a.min(b).max(o[i]), if a <= b { "buy" } else { "stop" })), (Some(a), None) => event = Some((a.max(o[i]), "buy")), (None, Some(b)) => event = Some((b.max(o[i]), "stop")), _ => {} }
            }
            None => {
                let s = sell_lvl.filter(|v| l[i] <= *v); let b = buy_lvl.filter(|v| h[i] >= *v);
                match (s, b) {
                    (Some(a), Some(bb)) => event = if (o[i] - a).abs() <= (bb - o[i]).abs() { Some((a.min(o[i]), "sell")) } else { Some((bb.max(o[i]), "buy")) },
                    (Some(a), None) => event = Some((a.min(o[i]), "sell")),
                    (None, Some(bb)) => event = Some((bb.max(o[i]), "buy")),
                    _ => {}
                }
            }
        }
        if let Some((px, kind)) = event {
            if let Some((d, e, ep)) = pos.take() { push(&mut out, d, e, ep, i, px, if kind == "stop" { "stop two bars back" } else { "reversal signal" }, false); }
            if kind != "stop" { pos = Some((if kind == "buy" { 1. } else { -1. }, i, px)); }
            k = i; hh = i; ll = i; continue;
        }
        if h[i] > h[hh] { hh = i; }
        if l[i] < l[ll] { ll = i; }
        let _ = k;
    }
    if let Some((d, e, ep)) = pos { push(&mut out, d, e, ep, to, c[to], "open", true); }
    Some(out)
}

// The other rules of the book (R4 #1056, lane K1, catalogue rows 1076-1087 of D042496; the $100 cross, row 1080, is NOT RUN:
// no unadjusted US stock prices are held). NOT COMPILED when written.
use crate::intraday::{day_trade, filled, Bar1};
use crate::intraday_ep::Fill;

const FADE: &str = "jenkbr_overlap_fade";
const CLOSEHI: &str = "jenkbr_close_high";
const BASE: &str = "jenkbr_base_height";
const SLING: &str = "jenkbr_slingshot";
const EXPIRY: &str = "jenkbr_expiry_week";
const DIP: &str = "jenkbr_high_dip";
const LINE2: &str = "jenkbr_2pct_line";
const SQRT: &str = "jenkbr_sqrt_envelope";
const WEEK: &str = "jenkbr_thu_fri";
const RATIO: &str = "jenkbr_natural_ratios";
/// Rules stated in S&P points / US dollar steps or on the US quarterly expiry: not run on Indian symbols.
pub const US_ONLY: &[&str] = &[SLING, EXPIRY];
/// Cards that need stored 1-minute bars (SPY, NIFTY FUT1).
pub const MINUTE: &[&str] = &[FADE, SLING, RATIO];

macro_rules! pre { () => { "[Declared adaptation + counted unstated choices (R4 #1056); UNVERIFIED, no printed trade list or statistic] Jenkins, Basic Day Trading Techniques (catalogue row D042496). One unit, no costs. Choices: " } }
struct Card { id: &'static str, name: &'static str, dir: &'static str, rules: &'static [&'static str], notes: &'static str }
const CARDS: &[Card] = &[
    Card { id: FADE, name: "Jenkins overlap fade: fade the prior high or low plus a quarter of the prior range, back to the prior midpoint", dir: "Long/Short",
        rules: &["E|Short at the prior day's high plus a fraction of its range (buy at the prior low minus it); cover toward the prior bar's midpoint; stop about two times the overlap (pp.25-27). Line not hit: no trade.",
            "X|Cover toward the prior bar's midpoint (pp.25-27), else at the day's last minute; stop two overlaps beyond the prior high (low)."],
        notes: concat!(pre!(), "(1) the fraction is 1/4 (printed 1/4 or 1/3); (2) cover at the prior midpoint, else at the day's last minute; (3) the stop is two overlaps beyond the prior high (low); (4) no short after an open above the day-before high or a close above the high of the lowest bar of the 4 days before (mirror for buys).") },
    Card { id: CLOSEHI, name: "Jenkins close on the high: buy the close of a one-day breakout that ends on its high, sell the next open", dir: "Long",
        rules: &["E|Buy just before the close a stock closing on the day's extreme high after a dramatic one-day breakout, sell on the next open (p.38).",
            "X|Sell on the next open (p.38)."],
        notes: concat!(pre!(), "(1) on the high = the close is within 5% of the day's range from the high; (2) a dramatic breakout = a close above the 20-day high on a range of at least twice the 20-day average. The book's 'great news' cannot be tested.") },
    Card { id: BASE, name: "Jenkins five-year base: buy the break of a narrow five-year range, target a double", dir: "Long",
        rules: &["E|Pick a stock that held a narrow range in all five past years (like $22 to $26) and this year trades above it (p.38).",
            "X|\"Those types of patterns were an easy double\" (p.39; the author adds they often did more, and then used trend angles and stops, with no numbers)."],
        notes: concat!(pre!(), "(1) narrow = the five-year range is at most 18.2% of its low, read from the printed example 22 to 26; (2) stop, not printed: a close below the base low. Printed: five calendar years, the break in the current year, the double (entry x 2). 'The length of the base is equal to the height of the move' equates the base's duration with the move and is not used as a price target. Bought by stop order at the base high (or the open above it), first break of the year. Prices are back-adjusted; split adjustment keeps the ratio, dividend adjustment can widen it. Full count (27 Dec data): 42 of 11,298 US tickers ever have such a base, 31 trades; India 0.") },
    Card { id: SLING, name: "Jenkins slingshot scalp: buy stop above an obvious intraday base, sell a fixed small step higher", dir: "Long",
        rules: &["E|Buy stop just above the breakout of an obvious base; rest the sell 0.50-0.75 S&P points (15-20 cents on stocks) higher; out within one or two bars (pp.39-40).",
            "X|Sell a fixed small step higher (pp.39-40); stop at the base low, else out at the close of the second 15-minute bar."],
        notes: concat!(pre!(), "(1) base = four 15-minute bars no wider than twice the average 15-minute range of the 20 bars before; (2) stop at the base low; (3) out at the close of the second 15-minute bar. Step: 0.06 on SPY, 0.15 otherwise. US only.") },
    Card { id: EXPIRY, name: "Jenkins expiration week: follow a straight move that starts after the Thursday a week before quarterly expiry", dir: "Long/Short",
        rules: &["E|If a straight-line move starts the day after the Thursday the week before quarterly expiration, go with it into expiration and the next week (p.30).",
            "X|[Not from the book] out at the close of the Friday after expiration; stop at the Thursday close."],
        notes: concat!(pre!(), "(1) straight line = the next two sessions both close the same way; entry at the second close; (2) exit at the close of the Friday after expiration; (3) stop at the Thursday close. US only.") },
    Card { id: DIP, name: "Jenkins dip after a new high: buy a three-day dip, stop to entry at the test of the high, then trail", dir: "Long",
        rules: &["E|After a new high wait for a 3-day dip (institutions bid $3 under) and expect a test of the high (p.43).",
            "X|After the test the stop goes to the entry; exit 4% under the highest high (option 2%). Option: sell at the test."],
        notes: concat!(pre!(), "(1) dip = three lower closes in a row within 10 bars of the new high, bought at the third close; (2) stop before the test at that bar's low; (3) new high = above the previous 252 bars. The trailing exit after the test follows lead ruling R4 #1069; the raised stop works from the bar after the one that sets it.") },
    Card { id: LINE2, name: "Jenkins 2% line bounce: buy a bounce from 2% under a standing high, stop at the 4% line", dir: "Long",
        rules: &["E|Draw lines 2% and 4% under a high established for several days; buy when the market bounces up from the 2% line, with a stop (p.44).",
            "X|[Not from the book] exit at the old high; stop at the 4% line."],
        notes: concat!(pre!(), "(1) bounce = the low reaches the line and the close is back above it; (2) stop at the 4% line; (3) exit at the old high. The high is the highest of 20 bars, at least 3 bars old.") },
    Card { id: SQRT, name: "Jenkins square-root envelope: levels one fourth root beyond the last high and low", dir: "Long/Short",
        rules: &["E|The square root of the square root of a high, added to it, is the target once the high is exceeded; subtracted from a low it is a level to buy if it holds, or to stop and reverse short if exceeded (p.44).",
            "X|Long exits at the high-side target; a close below the low level stops and reverses short (p.44); a short exits one step lower or on a close back above the level."],
        notes: concat!(pre!(), "(1) anchors = the highest high and lowest low of the previous 20 bars; (2) holds = touched with the close back above, broken = close below; (3) long exits at the high side target; on a close below the level it is stopped and reversed short at that close (printed); short exits one step lower or on a close back above the level. The step depends on the price unit.") },
    Card { id: WEEK, name: "Jenkins weekly pattern: buy Thursday, sell Friday's close in an up week trend (mirror down)", dir: "Long/Short",
        rules: &["E|In an up market corrections run Wednesday into Thursday morning and Friday closes at the week's high; the bear pattern is the opposite (p.50-51).",
            "X|Out at Friday's close (pp.50-51); [not from the book] stop at Wednesday's low (high)."],
        notes: concat!(pre!(), "(1) weekly trend = the last full week closed above (below) the week before; (2) entry at Thursday's open; (3) stop at Wednesday's low (high); (4) in a week without a Friday session the trade leaves at Thursday's close (pp.50-51 print nothing for such a week).") },
    Card { id: RATIO, name: "Jenkins natural ratio lines: fade the levels built from the opening impulse", dir: "Long/Short",
        rules: &["E|Divide the first top by the base and multiply repeatedly; buy or sell against these lines with a stop, mostly intraday from the first impulse (pp.53-54, 65).",
            "X|[Not from the book] target the next line back, else the day's last minute; stop a quarter of the line spacing beyond."],
        notes: concat!(pre!(), "(1) impulse = the first 15 minutes (p.53 charts lines from the first 2 bars of a 5-minute chart and says to try several impulses), top = its high, base = its low; (2) no re-entry rule is printed: each line is traded once per side and day (option: every later touch again); (3) stop a quarter of the line spacing beyond; (4) target the next line back, else the day's last minute. As printed: buy or sell against the lines (sell one reached from below, buy one reached from above).") },
];

fn more_catalogue() -> Vec<StrategyDef> {
    CARDS.iter().map(|c| StrategyDef { id: c.id, name: c.name, group: "Basic Day Trading Techniques · Gimmicks and levels", dir: c.dir, status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, claim: None,
        notes: c.notes, rules: c.rules }).collect()
}

fn more_params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(match id {
        FADE => vec![p("frac", "Overlap as a fraction of the prior range (printed 1/4 or 1/3)", 0.25, 0.1, 0.5, 0.01)],
        CLOSEHI => vec![p("near", "Close within this share of the range from the high", 0.05, 0.0, 0.3, 0.01)],
        BASE => vec![p("years", "Calendar years in the base (printed: 5)", 5., 1., 10., 1.), p("width", "Widest base, share of its low (printed example 22-26 = 0.182)", 0.182, 0.05, 1.0, 0.001), p("target", "Target as a multiple of the entry (printed: an easy double; 0 = none)", 2., 0., 5., 0.5)],
        SLING => vec![p("step", "Profit step in price units (0 = 0.06 on SPY, else 0.15)", 0., 0., 2., 0.01)],
        EXPIRY => vec![],
        DIP => vec![p("bid", "Institutional version: bid this many dollars under the high, US stocks (0 = three-day dip)", 0., 0., 10., 0.5),
            p("target", "After the test: 0 = stop to entry and trail, 1 = sell at the test", 0., 0., 1., 1.), p("trail", "Exit this percent under the highest high", 4., 1., 10., 0.5)],
        LINE2 => vec![p("line", "Entry line, percent under the high", 2., 0.5, 10., 0.5), p("stop", "Stop line, percent under the high", 4., 1., 20., 0.5)],
        SQRT => vec![p("len", "Bars for the anchor high and low", 20., 5., 260., 1.)],
        WEEK => vec![],
        RATIO => vec![p("minutes", "Length of the opening impulse in minutes", 15., 5., 60., 5.), p("repeat", "Trade a line again (0 = once per side and day, 1 = every touch)", 0., 0., 1., 1.)],
        _ => return None,
    })
}

fn max_of(v: &[f64]) -> f64 { v.iter().copied().fold(f64::MIN, f64::max) }
fn min_of(v: &[f64]) -> f64 { v.iter().copied().fold(f64::MAX, f64::min) }
fn tr(d: f64, e: usize, px: f64, i: usize, xp: f64, why: &str, kind: &'static str, open: bool) -> Trade {
    Trade { dir: d, legs: vec![Leg { i: e, px, w: 1. }], exit_i: i, exit_px: xp, reason: why.into(), entry_kind: kind, signal_i: e, open, exits: vec![] }
}
/// A daily position from the bar after entry: stop first, then target; gaps fill at the open.
fn ride(x: &Ctx, to: usize, d: f64, e: usize, px: f64, kind: &'static str, stop: f64, tgt: f64) -> Trade {
    for i in e + 1..=to {
        if d * (x.o[i] - stop) <= 0. || d * (x.o[i] - tgt) >= 0. { return tr(d, e, px, i, x.o[i], if d * (x.o[i] - stop) <= 0. { "stop" } else { "target" }, kind, false); }
        if (d > 0. && x.l[i] <= stop) || (d < 0. && x.h[i] >= stop) { return tr(d, e, px, i, stop, "stop", kind, false); }
        if (d > 0. && x.h[i] >= tgt) || (d < 0. && x.l[i] <= tgt) { return tr(d, e, px, i, tgt, "target", kind, false); }
    }
    tr(d, e, px, to, x.c[to], "open", kind, true)
}

/// Long from the bar after entry: `stop` until the high `top` is tested, then the higher of the entry and `trail` under the highest high, from the next bar.
fn dip_ride(x: &Ctx, to: usize, e: usize, px: f64, stop: f64, top: f64, trail: f64) -> Trade {
    let (mut level, mut hh, mut tested) = (stop, top, false);
    for i in e + 1..=to {
        let why = if tested { "trailing stop" } else { "stop" };
        if x.o[i] <= level { return tr(1., e, px, i, x.o[i], why, "close", false); }
        if x.l[i] <= level { return tr(1., e, px, i, level, why, "close", false); }
        hh = hh.max(x.h[i]);
        tested |= x.h[i] >= top;
        if tested { level = px.max(hh * (1. - trail)); }
    }
    tr(1., e, px, to, x.c[to], "open", "close", true)
}

/// Long held until a close below `floor` (the entry bar included) or a limit at `mult` times the entry (0 = none).
fn base_ride(x: &Ctx, to: usize, e: usize, px: f64, floor: f64, mult: f64) -> Trade {
    let tgt = if mult > 0. { px * mult } else { f64::INFINITY };
    for i in e..=to {
        if i > e && x.h[i] >= tgt { return tr(1., e, px, i, x.o[i].max(tgt), "target", "stop", false); }
        if x.c[i] < floor { return tr(1., e, px, i, x.c[i], "close below the base", "stop", false); }
    }
    tr(1., e, px, to, x.c[to], "open", "stop", true)
}

/// Exit of a minute position entered in m[at]: stop before target in one minute, else the last minute's close.
fn leave(m: &[Bar1], at: usize, d: f64, stop: f64, tgt: f64, until: u16) -> (usize, f64, Fill, &'static str) {
    let mut last = at;
    for (j, b) in m.iter().enumerate().skip(at).take_while(|(_, b)| b.m < until) {
        last = j;
        if (d > 0. && b.l <= stop) || (d < 0. && b.h >= stop) {
            let px = if j > at && d * (b.o - stop) <= 0. { b.o } else { stop };
            return (j, px, Fill::level(b, px), "stop");
        }
        if j > at && ((d > 0. && b.h >= tgt) || (d < 0. && b.l <= tgt)) {
            let px = if d * (b.o - tgt) >= 0. { b.o } else { tgt };
            return (j, px, Fill::level(b, px), "target");
        }
    }
    (last, m[last].c, Fill::Close, "time")
}
fn put(out: &mut Vec<Trade>, x: &Ctx, i: usize, m: &[Bar1], (at, px): (usize, f64), (j, xp, how, why): (usize, f64, Fill, &'static str), d: f64, kind: &'static str) {
    out.push(filled(&x.r[i].ticker, day_trade(d, i, px, i, xp, why, kind, false), (m[at].m, Fill::level(&m[at], px)), (m[j].m, how)));
}

fn minute_run(id: &str, x: &Ctx, from: usize, to: usize, g: &dyn Fn(&str, f64) -> f64) -> Vec<Trade> {
    let Some(mm) = x.minutes else { return vec![] };
    let mut out = Vec::new();
    let mut fifteen: Vec<(f64, f64, u16)> = Vec::new(); // (high, low, first minute of the slot) of the 15-minute bars so far (slingshot)
    for i in from.max(6)..=to {
        let Some(day) = mm.day(&x.r[i].date) else { continue };
        let open = crate::intraday::session_open(&x.r[i].ticker, &x.r[i].date);
        let m: Vec<Bar1> = day.iter().filter(|b| b.m >= open).copied().collect();
        if m.is_empty() { continue; }
        match id {
            FADE => {
                let (ph, pl, pc) = (x.h[i - 1], x.l[i - 1], x.c[i - 1]);
                let over = g("frac", 0.25) * (ph - pl);
                let (up, dn) = (ph + over, pl - over);
                // the author's trend-change sign: yesterday closed beyond the far side of the extreme bar of the 4 days before
                let w = i - 5..i - 1;
                // equal extremes: the later bar on both sides (rev: min_by keeps the first it sees)
                let lo_bar = w.clone().rev().min_by(|a, b| x.l[*a].total_cmp(&x.l[*b])).unwrap();
                let hi_bar = w.clone().max_by(|a, b| x.h[*a].total_cmp(&x.h[*b])).unwrap();
                let no_short = x.o[i - 1] > x.h[i - 2] || pc > x.h[lo_bar];
                let no_long = x.o[i - 1] < x.l[i - 2] || pc < x.l[hi_bar];
                for (at, b) in m.iter().enumerate() {
                    let d = if !no_short && b.h >= up { -1. } else if !no_long && b.l <= dn { 1. } else { continue };
                    let line = if d < 0. { up } else { dn };
                    let px = if d < 0. { b.o.max(line) } else { b.o.min(line) };
                    let stop = if d < 0. { ph + 2. * over } else { pl - 2. * over };
                    if d * (px - stop) > 0. { put(&mut out, x, i, &m, (at, px), leave(&m, at, d, stop, (ph + pl) / 2., u16::MAX), d, "limit"); }
                    break;
                }
            }
            SLING => {
                let step = Some(g("step", 0.)).filter(|v| *v > 0.).unwrap_or(if x.r[i].ticker == "SPY" { 0.06 } else { 0.15 });
                let first = fifteen.len();
                let mut slot = u16::MAX;
                for b in &m {
                    let s = (b.m - open) / 15;
                    if s != slot { slot = s; fifteen.push((b.h, b.l, open + 15 * s)); } else { let f = fifteen.last_mut().unwrap(); f.0 = f.0.max(b.h); f.1 = f.1.min(b.l); }
                }
                let mut free = 0; // first minute index a new order may fill
                for k in first + 4..fifteen.len() {
                    if k < 24 { continue; }
                    let base = &fifteen[k - 4..k];
                    let (hi, lo) = (base.iter().map(|b| b.0).fold(f64::MIN, f64::max), base.iter().map(|b| b.1).fold(f64::MAX, f64::min));
                    let avg = fifteen[k - 24..k - 4].iter().map(|b| b.0 - b.1).sum::<f64>() / 20.;
                    if hi - lo > 2. * avg { continue; }
                    let start = fifteen[k].2;
                    let buy = hi + 0.01;
                    let Some((at, b)) = m.iter().enumerate().skip(free).find(|(_, b)| b.m >= start && b.m < start + 15 && b.h >= buy) else { continue };
                    let px = b.o.max(buy);
                    let exit = leave(&m, at, 1., lo, px + step, start + 30);
                    free = exit.0 + 1;
                    put(&mut out, x, i, &m, (at, px), exit, 1., "stop");
                }
            }
            _ => {
                let cut = open + g("minutes", 15.) as u16;
                let first: Vec<&Bar1> = m.iter().take_while(|b| b.m < cut).collect();
                let (top, base) = (first.iter().map(|b| b.h).fold(f64::MIN, f64::max), first.iter().map(|b| b.l).fold(f64::MAX, f64::min));
                if base <= 0. || top <= base { continue; }
                let q = (top / base).ln();
                let line = |n: f64| top * (n * q).exp();
                let mut at = first.len();
                let mut used: Vec<(i64, bool)> = Vec::new(); // (line number, short)
                let again = g("repeat", 0.) >= 0.5;
                while at > 0 && at < m.len() {
                    // the two lines around the last close
                    let n = ((m[at - 1].c / top).ln() / q).floor();
                    let (below, above) = (line(n), line(n + 1.));
                    let b = &m[at];
                    let free = |k: i64, short: bool| again || !used.contains(&(k, short));
                    let (up, dn) = (n as i64 + 1, n as i64);
                    let d = if b.h >= above && free(up, true) { -1. } else if b.l <= below && free(dn, false) { 1. } else { at += 1; continue };
                    let lv = if d < 0. { above } else { below };
                    let px = if d < 0. { b.o.max(lv) } else { b.o.min(lv) };
                    let gap = above - below;
                    let exit = leave(&m, at, d, lv - d * gap / 4., lv + d * gap, u16::MAX);
                    if d * (px - (lv - d * gap / 4.)) > 0. { used.push((if d < 0. { up } else { dn }, d < 0.)); put(&mut out, x, i, &m, (at, px), exit, d, "limit"); at = exit.0 + 1; } else { at += 1; }
                }
            }
        }
    }
    out
}

fn daily_run(id: &str, x: &Ctx, from: usize, to: usize, g: &dyn Fn(&str, f64) -> f64) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let wd = |i: usize| crate::books::cbpst::weekday(&x.r[i].date);
    let dom = |i: usize| x.r[i].date[8..10].parse::<u32>().unwrap_or(0);
    let us = !x.r.first().is_some_and(|r| r.ticker.starts_with("NIFTY"));
    let mut out: Vec<Trade> = Vec::new();
    let mut free = from; // one position at a time: no new entry before this bar
    let mut new_high: Option<(usize, f64)> = None;
    let (mut week_close, mut prev_week_close) = (f64::NAN, f64::NAN);
    for i in from.max(1)..=to {
        if wd(i) <= wd(i - 1) { prev_week_close = week_close; week_close = c[i - 1]; }
        // taken after this bar's order test: the order rests on the high known before the bar
        let fresh = (id == DIP && i >= 252 && h[i] > max_of(&h[i - 252..i])).then(|| (i, h[i]));
        let t = if i < free { None } else { match id {
            CLOSEHI if i >= 20 => {
                let avg = (i - 20..i).map(|k| h[k] - l[k]).sum::<f64>() / 20.;
                (h[i] - c[i] <= g("near", 0.05) * (h[i] - l[i]) && c[i] > max_of(&h[i - 20..i]) && h[i] - l[i] >= 2. * avg)
                    .then(|| if i < to { tr(1., i, c[i], i + 1, o[i + 1], "next open", "close", false) } else { tr(1., i, c[i], to, c[to], "open", "close", true) })
            }
            BASE => {
                let back = g("years", 5.).round().max(1.) as i32;
                let year = |k: usize| x.r[k].date[..4].parse::<i32>().unwrap_or(0);
                let y = year(i);
                let at = |yr: i32| x.r[..i].partition_point(|r| r.date[..4].parse::<i32>().unwrap_or(0) < yr);
                let (s, e) = (at(y - back), at(y));
                if year(0) >= y - back || s == e { None } else {
                    let (hi, lo) = (max_of(&h[s..e]), min_of(&l[s..e]));
                    (lo > 0. && (hi - lo) / lo <= g("width", 0.182) && h[i] > hi && (e == i || max_of(&h[e..i]) <= hi))
                        .then(|| base_ride(x, to, i, o[i].max(hi), lo, g("target", 2.)))
                }
            }
            // the third Friday of March, June, September or December lies 8 days after the Thursday that starts the watch
            EXPIRY if i >= 3 => {
                let t0 = i - 2;
                let third_friday_dom = dom(t0) + 8;
                let month = &x.r[t0].date[5..7];
                let watched = matches!(month, "03" | "06" | "09" | "12") && wd(t0) == 4 && (15..=21).contains(&third_friday_dom) && &x.r[i].date[5..7] == month;
                let d = if c[t0 + 1] > c[t0] && c[i] > c[t0 + 1] { 1. } else if c[t0 + 1] < c[t0] && c[i] < c[t0 + 1] { -1. } else { 0. };
                (watched && d != 0.).then(|| {
                    let (mut fridays, mut j, mut t) = (0, i, None);
                    while j < to && t.is_none() {
                        j += 1;
                        if d * (c[j] - c[t0]) < 0. { t = Some(tr(d, i, c[i], j, c[j], "stop at the Thursday close", "close", false)); }
                        if wd(j) == 5 { fridays += 1; if fridays == 2 && t.is_none() { t = Some(tr(d, i, c[i], j, c[j], "Friday after expiry", "close", false)); } }
                    }
                    t.unwrap_or_else(|| tr(d, i, c[i], to, c[to], "open", "close", true))
                })
            }
            DIP => new_high.and_then(|(k, top)| {
                let bid = if us { g("bid", 0.) } else { 0. };
                let (sell, trail) = (g("target", 0.) >= 0.5, g("trail", 4.) / 100.);
                let take = |e: usize, px: f64, stop: f64, kind: &'static str| {
                    if sell { ride(x, to, 1., e, px, kind, stop, top) } else { Trade { entry_kind: kind, ..dip_ride(x, to, e, px, stop, top, trail) } }
                };
                if bid > 0. {
                    (i > k && l[i] <= top - x.dollars(i, bid)).then(|| { let bid = x.dollars(i, bid); let px = o[i].min(top - bid); take(i, px, px - bid, "limit") })
                } else {
                    (i >= k + 3 && i <= k + 10 && c[i] < c[i - 1] && c[i - 1] < c[i - 2] && c[i - 2] < c[i - 3]).then(|| take(i, c[i], l[i], "close"))
                }
            }),
            LINE2 if i >= 23 => {
                let top = max_of(&h[i - 20..i]);
                let standing = max_of(&h[i - 3..i]) < top;
                let line = top * (1. - g("line", 2.) / 100.);
                (standing && c[i - 1] > line && l[i] <= line && c[i] > line).then(|| ride(x, to, 1., i, c[i], "close", top * (1. - g("stop", 4.) / 100.), top))
            }
            SQRT => {
                let n = g("len", 20.) as usize;
                if i < n { None } else {
                    let (hi, lo) = (max_of(&h[i - n..i]), min_of(&l[i - n..i]));
                    let level = lo - lo.sqrt().sqrt();
                    // short from the close of bar e: one step lower, or covered on a close back above the level
                    let short = |e: usize| {
                        let tgt = level - level.sqrt().sqrt();
                        match (e + 1..=to).find(|&j| l[j] <= tgt || c[j] > level) {
                            Some(j) if l[j] <= tgt => tr(-1., e, c[e], j, o[j].min(tgt), "target", "close", false),
                            Some(j) => tr(-1., e, c[e], j, c[j], "back above the level", "close", false),
                            None => tr(-1., e, c[e], to, c[to], "open", "close", true),
                        }
                    };
                    if l[i] <= level && c[i] > level {
                        let tgt = hi + hi.sqrt().sqrt();
                        Some(match (i + 1..=to).find(|&j| h[j] >= tgt || c[j] < level) {
                            Some(j) if h[j] >= tgt => tr(1., i, c[i], j, o[j].max(tgt), "target", "close", false),
                            // "stop out longs and go short": both on the same close
                            Some(j) => { out.push(tr(1., i, c[i], j, c[j], "level broken", "close", false)); short(j) }
                            None => tr(1., i, c[i], to, c[to], "open", "close", true),
                        })
                    } else {
                        (c[i] < level && c[i - 1] >= level).then(|| short(i))
                    }
                }
            }
            WEEK if wd(i) == 4 && wd(i - 1) == 3 && week_close.is_finite() && prev_week_close.is_finite() && week_close != prev_week_close => {
                let d = if week_close > prev_week_close { 1. } else { -1. };
                let stop = if d > 0. { l[i - 1] } else { h[i - 1] };
                let hit = |k: usize| if d > 0. { l[k] <= stop } else { h[k] >= stop };
                if d * (o[i] - stop) <= 0. { None }
                else if hit(i) { Some(tr(d, i, o[i], i, stop, "stop", "open", false)) }
                else if i == to { Some(tr(d, i, o[i], i, c[i], "open", "open", true)) }
                else if wd(i + 1) != 5 { Some(tr(d, i, o[i], i, c[i], "Thursday close (no Friday session)", "open", false)) }
                else if hit(i + 1) { Some(tr(d, i, o[i], i + 1, if d * (o[i + 1] - stop) <= 0. { o[i + 1] } else { stop }, "stop", "open", false)) }
                else { Some(tr(d, i, o[i], i + 1, c[i + 1], "Friday close", "open", false)) }
            }
            _ => None,
        } };
        if let Some(t) = t {
            // a next-open exit leaves that bar's close free for a new signal
            free = if id == CLOSEHI { t.exit_i } else { t.exit_i + 1 };
            if id == DIP { new_high = None; }
            out.push(t);
        }
        if fresh.is_some() { new_high = fresh; }
    }
    out
}

fn more_run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if more_params(id).is_none() || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    Some(if MINUTE.contains(&id) { minute_run(id, x, from, to, &g) } else { daily_run(id, x, from, to, &g) })
}

#[cfg(test)]
mod more_tests {
    use super::*;
    #[test]
    fn every_card_runs_and_daily_exits_stay_inside_their_bar() {
        let r = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&r, &r, &[]);
        for c in CARDS {
            assert!(family_of(c.id).is_some());
            let t = run(c.id, &x, 0, r.len() - 1, &Params::new()).unwrap();
            if MINUTE.contains(&c.id) { assert!(t.is_empty(), "{}", c.id); }
            for q in &t { assert!(q.open || (q.exit_px >= x.l[q.exit_i] - 1e-9 && q.exit_px <= x.h[q.exit_i] + 1e-9), "{}", c.id); }
        }
    }
    fn row(date: String, o: f64, h: f64, l: f64, c: f64) -> crate::Row { crate::Row { ticker: "T".into(), date, open: o, high: h, low: l, close: c, volume: Some(1.) } }
    fn day(i: usize) -> String { format!("{}-{:02}-{:02}", 2000 + i / 336, i / 28 % 12 + 1, i % 28 + 1) }
    fn trades(id: &str, r: &[crate::Row]) -> Vec<Trade> { run(id, &Ctx::new(r, r, &[]), 0, r.len() - 1, &Params::new()).unwrap() }
    #[test]
    fn close_on_the_high_on_the_last_bar_is_shown_open() {
        let mut r: Vec<_> = (0..20).map(|i| row(day(i), 100., 101., 99., 100.)).collect();
        r.push(row(day(20), 100., 110., 100., 110.));
        let t = trades(CLOSEHI, &r);
        assert_eq!((t.len(), t[0].open, t[0].legs[0].px), (1, true, 110.));
    }
    #[test]
    fn close_on_the_high_buys_again_at_the_close_of_the_exit_bar() {
        let mut r: Vec<_> = (0..20).map(|i| row(day(i), 100., 101., 99., 100.)).collect();
        r.push(row(day(20), 100., 110., 100., 110.));
        r.push(row(day(21), 111., 130., 111., 130.));
        let t = trades(CLOSEHI, &r);
        assert_eq!((t.len(), t[0].exit_px, t[1].legs[0].px), (2, 111., 130.));
    }
    #[test]
    fn dip_order_rests_on_the_high_known_before_the_bar() {
        let mut r: Vec<_> = (0..252).map(|i| row(day(i), 99., 100., 98., 99.)).collect();
        for (k, (h, c)) in [(110., 109.), (108., 106.), (107., 104.), (120., 103.)].into_iter().enumerate() { r.push(row(day(252 + k), c, h, c - 1., c)); }
        let t = trades(DIP, &r);
        assert_eq!((t.len(), t[0].legs[0].i, t[0].legs[0].px), (1, 255, 103.));
    }
    #[test]
    fn week_without_a_friday_leaves_at_thursdays_close() {
        let d = ["01", "02", "03", "04", "05", "08", "09", "10", "11", "12", "15", "16", "17", "18", "22"];
        let r: Vec<_> = d.iter().enumerate().map(|(i, d)| { let p = 100. + i as f64; row(format!("2024-01-{d}"), p, p + 1., p - 1., p + 0.5) }).collect();
        let t = trades(WEEK, &r);
        let q = t.iter().find(|q| r[q.legs[0].i].date == "2024-01-18").unwrap();
        assert_eq!((q.exit_i, q.exit_px), (13, 113.5));
    }
    #[test]
    fn minute_exit_takes_the_stop_before_the_target() {
        let b = |m, o, h, lo, c| Bar1 { m, o, h, l: lo, c };
        let m = [b(570, 100., 101., 99., 100.), b(571, 100., 106., 94., 100.), b(572, 100., 100., 100., 100.)];
        assert_eq!(leave(&m, 0, 1., 95., 105., u16::MAX).1, 95.);
        assert_eq!(leave(&m, 0, 1., 90., 105., u16::MAX).1, 105.);
        assert_eq!(leave(&m, 0, 1., 90., 200., u16::MAX).1, 100.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trades_chain_on_reversals_and_stops_stay_inside_the_bar() {
        let r = super::super::sctraub::tests::bars(600);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 10);
        for q in &t {
            let i = q.exit_i;
            if !q.open { assert!(q.exit_px >= x.l[i] - 1e-9 && q.exit_px <= x.h[i] + 1e-9); }
            assert!(q.legs[0].i < i || q.open);
        }
        // a reversal exit is the next trade's entry at the same price
        for w in t.windows(2) { if w[0].exit_i == w[1].legs[0].i { assert_eq!(w[0].exit_px, w[1].legs[0].px); assert_eq!(w[0].dir, -w[1].dir); } }
    }
    #[test]
    fn five_year_base_is_bought_once_and_sold_at_a_double() {
        let row = |d: String, h: f64, l: f64, c: f64| crate::Row { ticker: "T".into(), date: d, open: l, high: h, low: l, close: c, volume: Some(1.) };
        let mut r: Vec<crate::Row> = (2000..=2005).map(|y| row(format!("{y}-03-01"), 26., 22., 24.)).collect();
        r.push(row("2006-02-01".into(), 29., 25., 28.));
        r.push(row("2006-03-01".into(), 60., 28., 55.));
        r.push(row("2006-04-01".into(), 62., 55., 60.));
        let x = Ctx::new(&r, &r, &[]);
        let t = run(BASE, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!((t.len(), t[0].legs[0].px, t[0].exit_px), (1, 26., 52.));
    }
}
