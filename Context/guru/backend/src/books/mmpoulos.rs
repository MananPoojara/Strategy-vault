//! Bill Poulos, Market Mastery Protege Program (Profits Run, Inc.), Method 4 "bearish / bullish divergence" (module 5 transcript,
//! research share Trading Courses,Seminars,Videos/Bill Poulos - Market Mastery Course (marketmastery.com)/Module 5/Method 4.pdf,
//! text layer; slide numbers cited). Book id `mmpoulos`. Stock method: runs only on actual stocks (US S&P 500 and NSE Nifty 50
//! baskets); an index or ETF cannot stand in. Lane CV5 (19 Nov 2026); independent check authors/convert-1118/I-scan/poulos/ref/mmp_ref.py.
use crate::connors::{dmi, sma, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "mmpoulos";
pub const REVIEWED: &[&str] = &["mmp4_div", "mmp3_flag", "mmp1_pullback", "mmp2_bounce"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE12: &str = "[Declared readings; 11 card-specific unstated choices, above the 4-choice cap of R4 #400 and listed one per item; the card is kept live pending the lead's decision] Methods 1 and 2 (module 2 and 3 transcripts, read in full; slide numbers cited); the module-1 price / volume / wide-range screens as in mmp4_div (p.screen). Source-spoken, not choices: the limit levels (Method 1 SMA20 -/+ (SMA20 - SMA50) / 3, Method 2 the setup close), the closing-day / fourth-day initial stop of Method 1 (the entry day itself can be the closing day), Method 2's LL4 stop at entry, the +10% half exit and the LL4 / LL2 trail. Choices: (1) 'going up' = today's average above yesterday's; (2) slow %K(8,3) (fast %K over 8 bars, 3-bar average) and the engine's 14-day ADX (no ADX period printed); (3) Method 2's 'day before an inside run' = the first earlier bar that is not an inside bar; (4) Method 1's 8% gap = a gap of more than 8% of the setup-day close in the 11 days up to the bar of the 11-day high; (5) the divergence stand-aside = the Method 4 setup of mmp4_div: Method 2 from its setup day to the end of that stand-aside ('until its target is hit or stopped out ten days after entry'); Method 1's text gives no end and the printed IBM example is taken with a divergence setup 8 days earlier, so Method 1 stands aside only when the divergence setup falls on the setup day itself; (6) Method 1 has no stop and no trailing stop until its initial stop exists, then the stop only tightens; (7) the fourth day after the entry day is the fourth bar after the entry bar; (8) a gap (low above the previous high by more than the buffer, with a new 20-day high) switches the trail to the LL2 / HH2 for the rest of the trade; (9) limit orders fill at the open when it is through the limit, else at the limit, and the stop is tested before the +10% target inside a bar; (10) a fill at or beyond the Method 2 stop is no trade; (11) the 0.5% (from 50) / 25-cent buffer is applied to local prices unchanged; slide 13 of Method 1 says 'a half percent or 25 cents, whichever is lower' while slides 11-12 and 16 give the 50 / 25 split, which is used; short entries are plain limit orders (the course's stop-limit with its uptick rule is not modelled). Stocks only (US S&P 500 and NSE Nifty 50 baskets); index shorts hypothetical. A half that leaves at its target at the open is followed by the stop in force then, so a remainder stopped that day or before the trail has moved is labelled a trailing stop although the price is the initial stop.";
const NOTE3: &str = "[Declared readings; 10 card-specific unstated choices, above the 4-choice cap of R4 #400 and listed one per item; the card is kept live pending the lead's decision] Method 3 (module 4 transcript, Part 1 slides 6-25 and Part 2, read in full; slide numbers cited); the module-1 price / volume / wide-range screens are those of Method 4 (p.screen). Source-spoken, not choices: condition E uses six days (the slide text and Part 2 say six, the narrator once says four); the buy-stop level, initial stop, +10% half exit, LL4 trail and LL2 after a gap are printed. Choices: (1) 'going up' = today's average above yesterday's; (2) 'the lowest low of the last five days above the 20-day average as of that lowest-low day' is read literally; condition D ('all highs of the past four days below the highest high of the four days before each') covers the four days BEFORE the setup day (t-4 to t-1), the reading under which the printed WYNN setup days of 13, 14 and 15 March 2006 (buy levels 72.36, 71.85, 72.11) all qualify; (3) ADX = the engine's 14-day ADX (no period printed); (4) the divergence stand-aside (named, not defined, in this module) = the Method 4 setup of card mmp4_div, a setup day is skipped from the divergence setup day to the last day of that Method 4 stand-aside, which the text does not bound; (5) a gap = a low above the previous high by more than the buffer, with a new 20-day high on that bar; (6) once a gap occurs the LL2 / HH2 trail applies for the rest of the trade (slide 18 does not say it persists); (7) a stop only ever moves in the trade's favour and is tested before the +10% target inside a bar; (8) the initial stop uses the LL4 of the four days ending on the setup day (the slides count back four days from the entry day) and a fill at or beyond it is no trade; (9) for shorts the 'most favourable' level in a chain of unfilled setup days is the highest sell stop (the transcript prints the chain rule for buy stops only), and the short entry is the course's stop limit on US stocks (limit 5 cents below the stop, the widest the slides allow; option 2 cents; an open below the limit does not fill at the open, the order rests at the limit) and a plain sell stop on Indian stocks, because cents are US money and no percentage is printed (no limit is used there; 8 of the 166 Indian shorts of the default screens opened below where it would have been, 5 cents read as 5 paise, measured 26 Dec 2026); the uptick rule is not modelled; (10) the buffer rule (0.5% from 50, else 25 cents) is applied to local prices unchanged, as in mmp4_div (the held US prices are split-adjusted, so the 25-cent buffer and the 5-cent limit are not the same share of the price the trader saw; no conversion); Method 1's slide 13 says 'a half percent or 25 cents, whichever is lower' but slides 11-12 and 16 and Methods 2-3 give the 50 / 25 split, which is used. Index shorts are hypothetical; stocks only (US S&P 500 and NSE Nifty 50 baskets). A half that leaves at its target at the open is followed by the stop in force then, so a remainder stopped that day or before the trail has moved is labelled a trailing stop although the price is the initial stop.";
const NOTE: &str = "[Unstated details, 4 (R4 #343)] (1) The 8% gap stand-aside (slide 9: a gap that leaves a gap above 8% of the setup-day close; the downtrend mirror, slide 6) prints no window; read as any gap in the 40 bars that make the 40-day extreme. (2) Day-10 step (slide 19, 'not hit within ten days after entry'): applied at the close of the 10th day after the entry day, effective the next bar. (3) That step is a single change of the stop to the HH4 (LL4) plus (minus) the buffer; the slide does not say whether it is re-trailed daily afterwards, so it is not (a later half-target trail HH2 / LL2 still applies and only tightens: M1 slide 19, M2 slide 18, 'we never lower stops'). (4) Inside one daily bar the stop is tested before the profit target (stop first; a fill at or beyond the stop on the entry bar is no trade). Labelled, not counted: a gap is a low above the previous high (a high below the previous low); the search criteria of slides 31-36, which spell the Point 1/2/3 picture as N-days-ago tests and include the 50-day average above its value 5 days ago, are the rule. Book-literal: limit entry at the setup-day 20-day SMA for one day only; initial stop at the HH4 (LL4) of the setup day (Point 3) plus (minus) 0.5% of that level (price >= 50) or 25 cents; half covered at the 50-day SMA of the prior close (moves daily); the rest trails the HH2 / LL2 plus / minus the buffer. ADX(14,14) is Wilder's; slow stochastic 8-3-3 is the usual built-in (fast %K over 8 bars, slow %K = 3-bar SMA) (R4 #339). US stocks use the printed price 10-200 and 50-day volume >= 500,000 screens and the wide-range screen max high(65) - min low(65) > 10 dollars or that / close > .30 (M1 line 1570, M2 slides 26 and 34, M3 slide 29: printed .30). India (Nifty 50) is a declared adaptation (R4 #340): the course says to change the price range and the volume level for local markets and gives no values, so the dollar price band and the absolute 10 are dropped, the 500,000-share volume and the .30 ratio are kept as printed, and the 50-dollar buffer switch, the 25-cent buffer and the 10 / 200 band act on the basket's rupee prices; read India results as indicative only. UNVERIFIED: the course prints chart examples, not results. A half that leaves at its target at the open is followed by the stop in force then, so a remainder stopped that day or before the trail has moved is labelled a trailing stop although the price is the initial stop.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "mmp4_div", name: "Poulos Method 4: sell short a bearish divergence (buy a bullish one) at the 20-day SMA limit, stop beyond Point 3, half at the 50-day SMA, rest on a 2-bar trail", group: "Market Mastery Protege Program (Poulos)", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|Bearish setup day: SMA50 today > SMA50 yesterday and 5 days ago; no gap up above 8% of the close in the last 40 days (slide 9); max high(4) = max high(40); high < max of the 3 prior highs, or (high > prior high and low < prior low and close below the middle of the range); slow %K(8,3) (fast %K over 8 bars, 3-bar average) between 65 and 92; %K yesterday minus %K today >= 3; %K yesterday < %K N days ago - 4 for some N in 8..26; close > SMA20; %K < 65 N days ago for some N in 3..13; ADX(14,14) > 20 (slides 31-33). Bullish: the mirror (SMA50 falling, no gap down above 8%) with %K between 8 and 35, hooking up >= 3, %K yesterday > %K N days ago + 4, %K > 35 N days ago (slides 34-36).",
            "E|Next day only: sell short (buy) at the setup-day 20-day SMA on a limit; if not filled that day, stand aside (slide 11, slide 10 of the bullish part).",
            "X|Stop at the setup-day HH4 (LL4) = Point 3 plus (minus) 0.5% of it (price >= 50) or 25 cents; half covered at the 50-day SMA on a limit; the rest at HH2 (LL2) plus (minus) the buffer on a stop; if the target is not hit within 10 days the stop is changed (once) to the HH4 (LL4) plus (minus) the buffer (slides 13, 17-19, 12)."],
        notes: NOTE, claim: None },
    StrategyDef { id: "mmp3_flag", name: "Poulos Method 3: buy strength above the 4-day high after a flag in a strong uptrend (short the mirror), half at +10%, LL4 trail", group: "Market Mastery Protege Program (Poulos)", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|Uptrend setup day (Method 3 Part 1, slides 6-7): SMA50 and SMA20 rising; the lowest low of the last 5 days above the SMA20 of that day; every high of the last 4 days below the highest high of the 4 days before it; some low of the last 6 days below the lowest low of the 4 days before it; ADX > 20; highest high of 11 days = highest high of 30 days; stand aside while a bearish divergence (Method 4) is open",
            "F|Downtrend setup day (Part 2, slides 3-4): the mirror: SMA50 and SMA20 falling; HH5 below the SMA20 of that day; all lows of the last 4 days above the LL4 before them; some high of the last 6 days above the HH4 before it; ADX > 20; lowest low of 22 days = lowest low of 30 days; stand aside while a bullish divergence is open",
            "E|Next day, buy on a stop at the HH4 of the setup day plus 0.5% (price >= 50) or 25 cents (under 50); on consecutive setup days with no fill the most favourable level is kept (slides 9-11); shorts sell on a stop limit: stop at the LL4 minus the buffer, limit 5 cents below it (the slides: a couple of cents, up to five; option 2); an open below the limit is filled only if the day trades back up to it, and no target is counted on that bar (US stocks; India uses a plain sell stop)",
            "X|Initial stop at the LL4 minus 0.5% / 25 cents (slides 12-15); sell half on a limit at the entry price x 1.10 (slide 16); the stop trails daily at the LL4 minus the buffer and is never lowered; after a gap up to a new 20-day high larger than the buffer it trails at the LL2 minus the buffer (slides 17-18); shorts mirrored (HH4 / HH2 plus the buffer, target x 0.90)"],
        notes: NOTE3, claim: None },
    StrategyDef { id: "mmp1_pullback", name: "Poulos Method 1: buy a pullback between the 20- and 50-day averages in an uptrend on a limit (short the mirror), stop after a closing day or four days, half at +10%, LL4 trail", group: "Market Mastery Protege Program (Poulos)", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|Uptrend setup day (Method 1 Part 1, slides 6-7): SMA50 rising and SMA20 above SMA50; close above the SMA50 and below the SMA20; highest high of 11 days = highest high of 30 days; slow %K(8,3) (fast %K over 8 bars, 3-bar average) <= 40; ADX > 20; stand aside on a bearish divergence or on a gap up of more than 8% of the close on the way to the 11-day high",
            "F|Downtrend (Part 2 slides 3-4): SMA50 falling, SMA20 below SMA50, close below SMA50 and above SMA20, lowest low of 11 days = of 30 days, %K >= 60, ADX > 20; stand aside on a bullish divergence or an 8% gap down",
            "E|Next day only: buy on a limit at the SMA20 minus (SMA20 minus SMA50) / 3 (short: SMA20 plus (SMA50 minus SMA20) / 3) (slide 9)",
            "X|No stop until the first close beyond the 50-day average (a closing day): then sell on a stop at that day's low minus 0.5% (25 cents under $50); if none, after the fourth day after the entry day at the LL4 minus the buffer (slides 11-16); sell half on a limit at the entry price x 1.10; trail the LL4 minus the buffer, the LL2 after a gap up to a new 20-day high larger than the buffer (slides 20-22); shorts mirrored"],
        notes: NOTE12, claim: None },
    StrategyDef { id: "mmp2_bounce", name: "Poulos Method 2: buy the close-above-7-day-average bounce off support on a limit at the setup close (short the mirror), LL4 stop at once, half at +10%, LL4 trail", group: "Market Mastery Protege Program (Poulos)", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|Uptrend setup day (Method 2 Part 1, slides 6-7): SMA50 rising; the lowest low of 5 days below the SMA20 of that day; yesterday's close below and today's close above the 7-day average; today's close above yesterday's high (above the high of the day before an inside run if yesterday was an inside day); slow %K(8,3) (fast %K over 8 bars, 3-bar average) <= 40 or close < HH20 - 0.6 x (HH20 - LL10); ADX > 20; stand aside on a bearish divergence until its target is hit or the stop 10 days after entry",
            "F|Downtrend (Part 2 slides 3-4): the mirror: SMA50 falling, the highest high of 5 days above the SMA20, close from above to below the 7-day average and below yesterday's low, %K >= 60 or close > LL20 + 0.6 x (HH10 - LL20)",
            "E|Next day only: buy on a limit at the setup-day close (short: sell short on a limit at the setup-day close) (slide 9)",
            "X|Initial stop at the LL4 minus 0.5% (25 cents under $50) from entry (slide 11); sell half on a limit at the entry price x 1.10; trail the LL4 minus the buffer, the LL2 after a gap up to a new 20-day high larger than the buffer (slides 15-17); shorts mirrored"],
        notes: NOTE12, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    reviewed(id).then(|| if id == "mmp3_flag" { ("mmp3_flag", "Poulos Method 3 flag breakout", "HH4 stop entry, LL4 trail") } else if id == "mmp1_pullback" { ("mmp1_pullback", "Poulos Method 1 pullback", "limit between the 20- and 50-day averages") } else if id == "mmp2_bounce" { ("mmp2_bounce", "Poulos Method 2 bounce", "limit at the setup close, LL4 stop") } else { ("mmp4_div", "Poulos Method 4 divergence", "20-day limit, 50-day target") })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| if id == "mmp3_flag" || id == "mmp1_pullback" || id == "mmp2_bounce" {
        let mut v = vec![p("screen", "1 = price / volume / wide-range screens of the course (0 = off)", 1., 0., 1., 1.)];
        if id == "mmp3_flag" { v.push(p("limit", "Short stop limit, cents below the stop (US stocks; 5 or 2)", 5., 2., 5., 3.)); v.push(p("dincl", "Condition D (four lower highs / higher lows) counted over the four days before the setup day (0, default: reproduces the printed WYNN March 2006 setups) or the four days ending on it (1, the earlier reading)", 0., 0., 1., 1.)); }
        if id == "mmp1_pullback" { v.push(p("m1win", "Method 1 stand-aside after a divergence setup: only on the setup day (0, default: reproduces the printed IBM 28 Nov 2006 limit) or through the Method 4 window (1, the earlier reading)", 0., 0., 1., 1.)); }
        v } else { vec![p("screen", "1 = price / volume / wide-range screens of the course (0 = off)", 1., 0., 1., 1.), p("days", "Days to the stop tightening (10)", 10., 2., 30., 1.)] })
}

fn hi(v: &[f64], i: usize, n: usize) -> f64 { v[i + 1 - n..=i].iter().cloned().fold(f64::NEG_INFINITY, f64::max) }
fn lo(v: &[f64], i: usize, n: usize) -> f64 { v[i + 1 - n..=i].iter().cloned().fold(f64::INFINITY, f64::min) }
fn buf(level: f64) -> f64 { if level >= 50.0 { level * 0.005 } else { 0.25 } }

/// Slow stochastic %K (n, 3): fast %K over n bars of high / low, then its 3-bar simple average.
pub fn slow_k(x: &Ctx, n: usize) -> Vec<f64> {
    let len = x.c.len();
    let mut f = vec![f64::NAN; len];
    for i in n - 1..len {
        let (h, l) = (hi(&x.h, i, n), lo(&x.l, i, n));
        f[i] = if h > l { (x.c[i] - l) / (h - l) * 100.0 } else { 50.0 };
    }
    sma(&f, 3)
}

/// Indicators and filters shared by the methods.
struct Ind { s7: Vec<f64>, k: Vec<f64>, s20: Vec<f64>, s50: Vec<f64>, v50: Vec<f64>, adx: Vec<f64>, us: bool, screen: bool }
fn ind(x: &Ctx, screen: bool) -> Ind {
    let vol: Vec<f64> = x.r.iter().map(|r| r.volume.filter(|v| v.is_finite() && *v > 0.0).unwrap_or(f64::NAN)).collect();
    let (_, adx) = dmi(x.r, 14);
    Ind { s7: sma(&x.c, 7), k: slow_k(x, 8), s20: sma(&x.c, 20), s50: sma(&x.c, 50), v50: sma(&vol, 50), adx, us: !super::tselhs::india(x), screen }
}
/// The course's price / volume / wide-range screens (M1 slide 27, common to the four methods), on setup day t.
fn screens(x: &Ctx, n: &Ind, t: usize) -> bool {
    if !n.screen { return true; }
    let c = x.c[t];
    let rng = hi(&x.h, t, 65) - lo(&x.l, t, 65);
    n.v50[t] >= 500000.0 && (!n.us || (x.printed(t, c) >= 10.0 && x.printed(t, c) <= 200.0)) && ((n.us && x.printed(t, rng) > 10.0) || rng / c > 0.30)
}
/// Method 4 setup on day t: (direction, Point 3 level).
fn m4_setup(x: &Ctx, n: &Ind, t: usize) -> Option<(f64, f64)> {
    let (h, l, c, k) = (&x.h, &x.l, &x.c, &n.k);
    if t < 66 || !k[t].is_finite() || !k[t - 1].is_finite() || !n.adx[t].is_finite() || !n.s50[t].is_finite() || !n.s50[t - 1].is_finite() || !n.s20[t].is_finite() { return None; }
    if !screens(x, n, t) || n.adx[t] <= 20.0 { return None; }
    let outside = h[t] > h[t - 1] && l[t] < l[t - 1];
    let mid = (h[t] - l[t]) / 2.0 + l[t];
    let any = |a: usize, b: usize, f: &dyn Fn(f64) -> bool| (a..=b).any(|m| k[t - m].is_finite() && f(k[t - m]));
    let gap_up = (t - 39..=t).any(|i| l[i] > h[i - 1] && l[i] - h[i - 1] > 0.08 * c[t]);
    let gap_dn = (t - 39..=t).any(|i| h[i] < l[i - 1] && l[i - 1] - h[i] > 0.08 * c[t]);
    if n.s50[t] > n.s50[t - 1] && n.s50[t] > n.s50[t - 5] && !gap_up && hi(h, t, 4) == hi(h, t, 40)
        && (h[t] < hi(h, t - 1, 3) || (outside && c[t] < mid))
        && k[t] < 92.0 && k[t] > 65.0 && k[t - 1] - k[t] >= 3.0
        && any(8, 26, &|v| k[t - 1] < v - 4.0) && c[t] > n.s20[t] && any(3, 13, &|v| v < 65.0) { return Some((-1.0, hi(h, t, 4))); }
    if n.s50[t] < n.s50[t - 1] && n.s50[t] < n.s50[t - 5] && !gap_dn && lo(l, t, 4) == lo(l, t, 40)
        && (l[t] > lo(l, t - 1, 3) || (outside && c[t] > mid))
        && k[t] > 8.0 && k[t] < 35.0 && k[t] - k[t - 1] >= 3.0
        && any(8, 26, &|v| k[t - 1] > v + 4.0) && c[t] < n.s20[t] && any(3, 13, &|v| v > 35.0) { return Some((1.0, lo(l, t, 4))); }
    None
}

/// Method 4 walk: its trades, plus a block for every divergence setup (direction, setup day, last bar of the stand-aside: the
/// first half-position target or the exit, the next day if the order was not filled).
fn m4_walk(x: &Ctx, n: &Ind, from: usize, to: usize, days: usize) -> (Vec<Trade>, Vec<(f64, usize, usize)>) {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let (s20, s50) = (&n.s20, &n.s50);
    let mut out: Vec<Trade> = Vec::new();
    let mut blocks = Vec::new();
    let mut t = from.max(66);
    while t < to {
        let Some((d, p3)) = m4_setup(x, n, t) else { t += 1; continue };
        let j = t + 1;
        let lim = s20[t];
        let fill = if d > 0.0 { (l[j] <= lim).then(|| o[j].min(lim)) } else { (h[j] >= lim).then(|| o[j].max(lim)) };
        let Some(e) = fill else { blocks.push((d, t, j)); t += 1; continue };
        let mut stop = if d > 0.0 { p3 - buf(p3) } else { p3 + buf(p3) };
        if d * (e - stop) <= 0.0 { blocks.push((d, t, j)); t += 1; continue; } // filled at or beyond the stop: no trade
        let mut exits: Vec<(usize, f64, f64)> = Vec::new();
        let (mut half, mut last, mut closed, mut why) = (false, j, false, "open");
        let mut end = to;
        for b in j..=to {
            last = b;
            let tgt = s50[b - 1];
            if !half && b > j && d * (o[b] - tgt) >= 0.0 { exits.push((b, o[b], 0.5)); half = true; end = b; } // R4 #910
            let hit = if d > 0.0 { l[b] <= stop } else { h[b] >= stop };
            if hit {
                let px = if d > 0.0 { o[b].min(stop) } else { o[b].max(stop) };
                exits.push((b, px, if half { 0.5 } else { 1.0 }));
                why = if half { "HH2/LL2 trailing stop" } else { "Stop" };
                closed = true;
                if !half { end = b; }
                break;
            }
            if !half && tgt.is_finite() {
                let reach = if d > 0.0 { h[b] >= tgt } else { l[b] <= tgt };
                if reach {
                    let px = if d > 0.0 { o[b].max(tgt) } else { o[b].min(tgt) };
                    exits.push((b, px, 0.5));
                    half = true;
                    end = b;
                }
            }
            if half {
                let tr = if d > 0.0 { lo(l, b, 2) - buf(lo(l, b, 2)) } else { hi(h, b, 2) + buf(hi(h, b, 2)) };
                stop = if d > 0.0 { stop.max(tr) } else { stop.min(tr) };
            } else if b == j + days {
                stop = if d > 0.0 { lo(l, b, 4) - buf(lo(l, b, 4)) } else { hi(h, b, 4) + buf(hi(h, b, 4)) }; // slide 19: the stop is changed to the HH4 / LL4 level
            }
        }
        blocks.push((d, t, end));
        out.push(scale_trade(d, j, e, t, last, closed, why, exits, c[last], to, c[to], "limit"));
        if !closed { break; }
        t = last;
    }
    (out, blocks)
}


/// Method 3 setup on day t (direction): Part 1 slides 6-7 (long) and Part 2 slides 3-4 (short).
fn m3_setup(x: &Ctx, n: &Ind, t: usize, dincl: bool) -> Option<f64> {
    let (h, l) = (&x.h, &x.l);
    if t < 66 || !n.adx[t].is_finite() || !n.s50[t].is_finite() || !n.s50[t - 1].is_finite() || !n.s20[t].is_finite() || !n.s20[t - 1].is_finite() { return None; }
    if !screens(x, n, t) || n.adx[t] <= 20.0 { return None; }
    let up = n.s50[t] > n.s50[t - 1] && n.s20[t] > n.s20[t - 1] && {
        let (mut ll, mut at) = (f64::INFINITY, t);
        for d in t - 4..=t { if l[d] < ll { ll = l[d]; at = d; } }
        ll > n.s20[at]
    } && (if dincl { t - 3 } else { t - 4 }..if dincl { t + 1 } else { t }).all(|d| h[d] < hi(h, d - 1, 4)) && (t - 5..=t).any(|d| l[d] < lo(l, d - 1, 4)) && hi(h, t, 11) == hi(h, t, 30);
    if up { return Some(1.0); }
    let dn = n.s50[t] < n.s50[t - 1] && n.s20[t] < n.s20[t - 1] && {
        let (mut hh, mut at) = (f64::NEG_INFINITY, t);
        for d in t - 4..=t { if h[d] > hh { hh = h[d]; at = d; } }
        hh < n.s20[at]
    } && (if dincl { t - 3 } else { t - 4 }..if dincl { t + 1 } else { t }).all(|d| l[d] > lo(l, d - 1, 4)) && (t - 5..=t).any(|d| h[d] > hi(h, d - 1, 4)) && lo(l, t, 22) == lo(l, t, 30);
    if dn { Some(-1.0) } else { None }
}

/// Method 3 walk. `blocks` = the Method 4 stand-asides (direction of the divergence, setup day, last day).
/// Short entry of Method 3 on the day after the setup day: sell stop at `best`, limit `lim` below it (US; None = plain stop).
fn short_fill(o: f64, h: f64, best: f64, lim: Option<f64>) -> Option<f64> {
    match lim.map(|l| best - l) {
        Some(px) if o < px - 1e-9 => (h >= px - 1e-9).then_some(px),
        _ => Some(o.min(best)),
    }
}

/// The +10% half on bar `b`; `late` = a short's entry bar filled at the limit after an open below it.
fn target_fill(d: f64, o: f64, h: f64, l: f64, target: f64, late: bool) -> Option<f64> {
    if late { return None; } // the bar's low and open may have come before the fill
    let reach = if d > 0.0 { h >= target } else { l <= target };
    reach.then(|| if d > 0.0 { o.max(target) } else { o.min(target) })
}

fn m3_walk(x: &Ctx, n: &Ind, from: usize, to: usize, blocks: &[(f64, usize, usize)], dincl: bool, lim: Option<f64>) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out: Vec<Trade> = Vec::new();
    let mut chain: Option<(f64, f64)> = None; // (direction, most favourable stop level)
    let mut t = from.max(66);
    while t < to {
        let Some(d) = m3_setup(x, n, t, dincl) else { chain = None; t += 1; continue };
        // a bearish divergence (d = -1 block) stands a long aside, a bullish one a short
        if blocks.iter().any(|&(bd, s, e)| bd == -d && s <= t && t <= e) { chain = None; t += 1; continue; }
        let lvl = if d > 0.0 { hi(h, t, 4) + buf(hi(h, t, 4)) } else { lo(l, t, 4) - buf(lo(l, t, 4)) };
        let best = match chain { Some((cd, cl)) if cd == d => if d > 0.0 { cl.min(lvl) } else { cl.max(lvl) }, _ => lvl };
        chain = Some((d, best));
        let j = t + 1;
        let filled = if d > 0.0 { h[j] >= best } else { l[j] <= best };
        if !filled { t += 1; continue; }
        // short: an open below the stop limit with no way back to it is no trade, and the chain goes on
        let Some(e) = (if d > 0.0 { Some(o[j].max(best)) } else { short_fill(o[j], h[j], best, lim) }) else { t += 1; continue };
        chain = None;
        let mut stop = if d > 0.0 { lo(l, t, 4) - buf(lo(l, t, 4)) } else { hi(h, t, 4) + buf(hi(h, t, 4)) };
        if d * (e - stop) <= 0.0 { t = j; continue; }
        let target = e * (1.0 + 0.10 * d);
        let mut exits: Vec<(usize, f64, f64)> = Vec::new();
        let (mut half, mut tight, mut last, mut closed, mut why) = (false, false, j, false, "open");
        for b in j..=to {
            last = b;
            if !half && b > j && d * (o[b] - target) >= 0.0 { exits.push((b, o[b], 0.5)); half = true; } // R4 #910
            let hit = if d > 0.0 { l[b] <= stop } else { h[b] >= stop };
            if hit {
                let px = if d > 0.0 { o[b].min(stop) } else { o[b].max(stop) };
                exits.push((b, px, if half { 0.5 } else { 1.0 }));
                why = if half { "Trailing stop (half left)" } else if tight { "LL2/HH2 trailing stop" } else { "Stop" };
                closed = true;
                break;
            }
            if !half {
                if let Some(px) = target_fill(d, o[b], h[b], l[b], target, b == j && d < 0.0 && e > o[j]) { exits.push((b, px, 0.5)); half = true; }
            }
            {
                if !tight && b > 20 {
                    let gap_thr = |lv: f64| if lv >= 50.0 { lv * 0.005 } else { 0.25 };
                    tight = if d > 0.0 { l[b] - h[b - 1] > gap_thr(h[b]) && h[b] > hi(h, b - 1, 20) } else { h[b] - l[b - 1] < -gap_thr(l[b]) && l[b] < lo(l, b - 1, 20) };
                }
                let k = if tight { 2 } else { 4 };
                let tr = if d > 0.0 { lo(l, b, k) - buf(lo(l, b, k)) } else { hi(h, b, k) + buf(hi(h, b, k)) };
                stop = if d > 0.0 { stop.max(tr) } else { stop.min(tr) };
            }
        }
        out.push(scale_trade(d, j, e, t, last, closed, why, exits, c[last], to, c[to], "stop"));
        if !closed { break; }
        t = last;
    }
    out
}


/// Method 1 (module 2) and Method 2 (module 3) setup on day t: direction (1 / -1) or 0.
fn m12_setup(x: &Ctx, n: &Ind, t: usize, method: u8) -> f64 {
    let (h, l, c, k) = (&x.h, &x.l, &x.c, &n.k);
    if t < 66 || !k[t].is_finite() || !n.adx[t].is_finite() || !n.s50[t].is_finite() || !n.s50[t - 1].is_finite() || !n.s20[t].is_finite() || !n.s7[t].is_finite() || !n.s7[t - 1].is_finite() { return 0.0; }
    if !screens(x, n, t) || n.adx[t] <= 20.0 { return 0.0; }
    let (s20, s50) = (&n.s20, &n.s50);
    if method == 1 {
        // gap beyond 8% of the close in the run to the 11-day extreme (before or on the bar of that extreme)
        let (mut ah, mut ai) = (f64::NEG_INFINITY, t);
        let (mut bl, mut bi) = (f64::INFINITY, t);
        for i in t - 10..=t { if h[i] > ah { ah = h[i]; ai = i; } if l[i] < bl { bl = l[i]; bi = i; } }
        let gap_up = (t - 10..=ai).any(|i| l[i] > h[i - 1] && l[i] - h[i - 1] > 0.08 * c[t]);
        let gap_dn = (t - 10..=bi).any(|i| h[i] < l[i - 1] && l[i - 1] - h[i] > 0.08 * c[t]);
        if s50[t] > s50[t - 1] && s20[t] > s50[t] && c[t] > s50[t] && c[t] < s20[t] && hi(h, t, 11) == hi(h, t, 30) && k[t] <= 40.0 && !gap_up { return 1.0; }
        if s50[t] < s50[t - 1] && s20[t] < s50[t] && c[t] < s50[t] && c[t] > s20[t] && lo(l, t, 11) == lo(l, t, 30) && k[t] >= 60.0 && !gap_dn { return -1.0; }
        return 0.0;
    }
    // Method 2: the day before an inside run
    let mut b = t - 1;
    while b > 1 && h[b] < h[b - 1] && l[b] > l[b - 1] { b -= 1; }
    let up_alt = c[t] < hi(h, t, 20) - 0.6 * (hi(h, t, 20) - lo(l, t, 10));
    let dn_alt = c[t] > lo(l, t, 20) + 0.6 * (hi(h, t, 10) - lo(l, t, 20));
    let (mut ll, mut la) = (f64::INFINITY, t);
    let (mut hh, mut ha) = (f64::NEG_INFINITY, t);
    for d in t - 4..=t { if l[d] < ll { ll = l[d]; la = d; } if h[d] > hh { hh = h[d]; ha = d; } }
    if s50[t] > s50[t - 1] && ll < s20[la] && c[t - 1] < n.s7[t - 1] && c[t] > n.s7[t] && c[t] > h[b] && (k[t] <= 40.0 || up_alt) { return 1.0; }
    if s50[t] < s50[t - 1] && hh > s20[ha] && c[t - 1] > n.s7[t - 1] && c[t] < n.s7[t] && c[t] < l[b] && (k[t] >= 60.0 || dn_alt) { return -1.0; }
    0.0
}

/// Methods 1 and 2 walk: limit entry on the day after the setup day, the course's stops and the two-step exit.
fn m12_walk(x: &Ctx, n: &Ind, from: usize, to: usize, blocks: &[(f64, usize, usize)], method: u8, m1win: bool) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let (s20, s50) = (&n.s20, &n.s50);
    let mut out: Vec<Trade> = Vec::new();
    let mut t = from.max(66);
    while t < to {
        let d = m12_setup(x, n, t, method);
        // Method 2 stands aside 'until the divergence target is hit or stopped out ten days after entry' (the Method 4 window); Method 1's text names no end and the printed IBM example (setup 28 Nov 2006, limit 91.15) is taken although a divergence setup stood on 20 Nov, so Method 1 stands aside only on the divergence setup day itself
        if d == 0.0 || blocks.iter().any(|&(bd, s, e)| bd == -d && s <= t && (if method == 1 && !m1win { t == s } else { t <= e })) { t += 1; continue; }
        let j = t + 1;
        let lim = if method == 2 { c[t] } else if d > 0.0 { s20[t] - (s20[t] - s50[t]) / 3.0 } else { s20[t] + (s50[t] - s20[t]) / 3.0 };
        let fill = if d > 0.0 { (l[j] <= lim).then(|| o[j].min(lim)) } else { (h[j] >= lim).then(|| o[j].max(lim)) };
        let Some(e) = fill else { t += 1; continue };
        // Method 2: the stop is known at entry (LL4 of the days ending on the setup day); Method 1: placed after a closing day / four days
        let mut stop: Option<f64> = if method == 2 { Some(if d > 0.0 { lo(l, t, 4) - buf(lo(l, t, 4)) } else { hi(h, t, 4) + buf(hi(h, t, 4)) }) } else { None };
        if let Some(sv) = stop { if d * (e - sv) <= 0.0 { t = j; continue; } }
        let target = e * (1.0 + 0.10 * d);
        let mut exits: Vec<(usize, f64, f64)> = Vec::new();
        let (mut half, mut tight, mut last, mut closed, mut why) = (false, false, j, false, "open");
        for b in j..=to {
            last = b;
            if !half && b > j && d * (o[b] - target) >= 0.0 { exits.push((b, o[b], 0.5)); half = true; } // R4 #910
            if let Some(sv) = stop {
                if if d > 0.0 { l[b] <= sv } else { h[b] >= sv } {
                    let px = if d > 0.0 { o[b].min(sv) } else { o[b].max(sv) };
                    exits.push((b, px, if half { 0.5 } else { 1.0 }));
                    why = if half { "Trailing stop (half left)" } else if tight { "LL2/HH2 trailing stop" } else { "Stop" };
                    closed = true;
                    break;
                }
            }
            if !half {
                let reach = if d > 0.0 { h[b] >= target } else { l[b] <= target };
                if reach { let px = if d > 0.0 { o[b].max(target) } else { o[b].min(target) }; exits.push((b, px, 0.5)); half = true; }
            }
            if !tight && b > 20 {
                let thr = |lv: f64| if lv >= 50.0 { lv * 0.005 } else { 0.25 };
                tight = if d > 0.0 { l[b] - h[b - 1] > thr(h[b]) && h[b] > hi(h, b - 1, 20) } else { h[b] - l[b - 1] < -thr(l[b]) && l[b] < lo(l, b - 1, 20) };
            }
            let k4 = if tight { 2 } else { 4 };
            let trail = if d > 0.0 { lo(l, b, k4) - buf(lo(l, b, k4)) } else { hi(h, b, k4) + buf(hi(h, b, k4)) };
            if method == 2 {
                stop = stop.map(|sv| if d > 0.0 { sv.max(trail) } else { sv.min(trail) });
            } else {
                // Method 1: no stop until a close beyond the 50-day average (the closing day's extreme) or the fourth day after the entry day (the LL4 / HH4)
                let closing = if d > 0.0 { c[b] < s50[b] } else { c[b] > s50[b] };
                let init = if closing { Some(if d > 0.0 { l[b] - buf(l[b]) } else { h[b] + buf(h[b]) }) } else if b == j + 4 { Some(trail) } else { None };
                stop = match (stop, init) {
                    (None, Some(i0)) => Some(i0),
                    (Some(sv), _) => Some(if d > 0.0 { sv.max(trail) } else { sv.min(trail) }),
                    (None, None) => None,
                };
            }
        }
        out.push(scale_trade(d, j, e, t, last, closed, why, exits, c[last], to, c[to], "limit"));
        if !closed { break; }
        t = last;
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn scale_trade(d: f64, j: usize, e: f64, sig: usize, last: usize, closed: bool, why: &str, exits: Vec<(usize, f64, f64)>, cl: f64, to: usize, cto: f64, kind: &'static str) -> Trade {
    let mut tr = Trade { dir: d, legs: vec![Leg { i: j, px: e, w: 1.0 }], exit_i: last, exit_px: cl, reason: why.into(), entry_kind: kind, signal_i: sig, open: !closed, exits: vec![] };
    if closed {
        let (sw, sp): (f64, f64) = exits.iter().fold((0.0, 0.0), |a, z| (a.0 + z.2, a.1 + z.1 * z.2));
        tr.exit_px = sp / sw;
        tr.signal_i = last;
        tr.exits = if exits.len() > 1 { exits } else { vec![] };
    } else {
        let done: f64 = exits.iter().map(|z| z.2).sum();
        if done > 0.0 {
            let mut ex = exits.clone();
            ex.push((to, cto, 1.0 - done));
            tr.exit_px = ex.iter().map(|z| z.1 * z.2).sum();
            tr.exits = ex;
        }
    }
    tr
}

/// Methods 1-3 position management after the fill on bar j: initial stop, half at 10%, LL4 / HH4 trail (2-bar after a gap
/// to a new 20-day extreme), stop first inside a bar, stops only tightened. Returns (exits, last bar, closed, reason).
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (screen, days) = (g("screen", 1.) > 0.5, g("days", 10.).round() as usize);
    let n = ind(x, screen);
    if id == "mmp1_pullback" || id == "mmp2_bounce" { let blocks = m4_walk(x, &n, 0, to, days).1; return Some(m12_walk(x, &n, from, to, &blocks, if id == "mmp1_pullback" { 1 } else { 2 }, g("m1win", 0.) > 0.5).into_iter().filter(|t| t.legs[0].i >= from).collect()); }
    if id == "mmp3_flag" { let blocks = m4_walk(x, &n, 0, to, days).1; return Some(m3_walk(x, &n, from, to, &blocks, g("dincl", 0.) > 0.5, n.us.then(|| g("limit", 5.) / 100.0)).into_iter().filter(|t| t.legs[0].i >= from).collect()); }
    Some(m4_walk(x, &n, from, to, days).0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_short_filled_at_the_limit_after_a_gap_takes_no_target_that_bar() {
        assert_eq!(target_fill(-1.0, 17.0, 20.0, 17.0, 17.955, false), Some(17.0));
        assert_eq!(target_fill(-1.0, 17.0, 20.0, 17.0, 17.955, true), None); // that open and low came before the fill
    }
    #[test]
    fn short_stop_limit_does_not_fill_an_open_below_the_limit() {
        let l = Some(0.05);
        assert_eq!(short_fill(21.0, 22.0, 20.0, l), Some(20.0)); // triggered in the day: at the stop
        assert_eq!(short_fill(19.95, 19.99, 20.0, l), Some(19.95)); // open at the limit: at the open
        assert_eq!(short_fill(19.0, 19.95, 20.0, l), Some(19.95)); // gap below, back up to the limit
        assert_eq!(short_fill(19.0, 19.9, 20.0, l), None); // gap below, limit not reached
        assert_eq!(short_fill(19.0, 19.9, 20.0, None), Some(19.0)); // India: plain stop
    }
    #[test]
    fn runs_and_orders_are_sane() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let k = slow_k(&x, 8);
        assert!(k[20..].iter().all(|v| (0.0..=100.0).contains(v)));
        for id in ["mmp4_div", "mmp3_flag", "mmp1_pullback", "mmp2_bounce"] {
            let t = run(id, &x, 0, r.len() - 1, &[("screen".to_string(), 0.)].into_iter().collect()).unwrap();
            for z in &t { assert!(z.exit_i >= z.legs[0].i); }
            for w in t.windows(2) { assert!(w[1].legs[0].i > w[0].exit_i); }
        }
    }
}
