//! Jea Yu, "Trading Full Circle" (book id `tfcyu`, catalogue row D000732), Appendix A "Harmonic Patterns" by Suri Duddella (pdf pp.239, 245-247): the daily Bullish / Bearish Gartley.
//! Swing points are 1-bar pivots (p.239); X-A-B-C-D with B at 0.382-0.618 of XA, C at 0.618 of AB, D at 0.618-0.786 of XA or 1.27-1.62 of BC (p.245-246); entry one tick beyond the confirmation
//! bar; stop a few ticks beyond X; first target the level A (p.247). R4 #1260 (29 Dec 2026): SPY and indexes with the market tick; AB=CD, ABC and Butterfly added. Lane K6 (17 Dec 2026), reference authors/conv-1214/K6/gartley_ref.py. Replaces no existing card (smcv1_patterns is catalogue-only).
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "tfcyu";
const ID: &str = "tfcyu_gartley";
const GAP: &str = "tfcyu_gap_overnight";
const HAMMER: &str = "tfcyu_hammer";
const PUP: &str = "tfcyu_pup";
const MINIPUP: &str = "tfcyu_minipup";
const DAILY: [(&str, &str); 3] = [
    (HAMMER, "[3 counted unstated choices (R4 #1260, #1270); UNVERIFIED, no printed trade list or statistic] Printed (Yu, D000732 pdf p.99-101 and 224-225): a hammer (tail at least twice the body) after three or more red candles; the next candle must close at or above the high of the hammer candle: buy at that close. Target the 5-day average, or the lower Bollinger band (20, 2) when the hammer closed below it; stop the low of the hammer body. Short = the shooting star mirror (close at or below the low of the star). This is the close-confirmed form of pdf 101: the form of pdf 224-225 (an intraday trigger above the hammer body) is not run, because on daily bars the order of entry and stop inside the bar is unknown for more than a third of its fills (R4 #240, #1270). A day that touches both the stop and the target counts as the stop. Choices: (1) the tail is also longer than the other wick; (2) 'way below' the band = a hammer close below it; (3) of the two printed stops (hammer body low, or the lower band) the body low is used."),
    (PUP, "[4 counted unstated choices (R4 #1260); UNVERIFIED, no printed trade list or statistic] Printed (Yu, D000732 pdf p.104, 114-121): with the 5- and 15-day averages in a trend, the 5-average goes flat, the stochastics (15, 3, 5) cross back up and a candle closes through the 5-average: buy that close; trail by a close under the 5-average; inverse pup = the mirror. Run on daily bars ('any time frame'). Choices: (1) flat = the 5-average moved less than the 15-average over the 3 bars before; (2) the 15-average still trends = it moved in the trend's direction over those 3 bars; (3) the stochastic cross is on this bar or one of the 2 before; (4) volume = above the average of the 20 bars before."),
    (MINIPUP, "[4 counted unstated choices (R4 #1260); UNVERIFIED, no printed trade list or statistic] Printed (Yu, D000732 pdf p.104, 116-118, 121-123): with the averages rising, %D (15, 3) stalls while the slow line (5) rises, the pullback holds the 5-average and %D turns up again instead of crossing down: buy; the break of the 5-average is the stop (read as a close), the upper Bollinger band (20, 2) the target; mirror for the short. Run on daily bars. Choices: (1) stall = %D did not rise on the bar before while the slow line did; (2) holds = that bar reached the 5-average and both closes stayed on the trend side; (3) volume = above the average of the 20 bars before; (4) rising = both the 5- and 15-day average rose on the entry bar."),
];
const FILL: &str = "tfcyu_gapfill";
const FILL_NOTE: &str = "[2 counted unstated choices (R4 #1258); UNVERIFIED, no printed trade list or statistic] Printed (Yu, D001140 pdf p.37-38, 93): a stock gaps above the previous close, hits the day's high on the open and sells off; buy when it breaks the opening high again (the gap is filled: cup and handle). A day trade, out at the close. No stop is printed, so none is added. Choices: (1) the open = the first 5 minutes; (2) sells off = trades below the low of those minutes. A day that passes the opening high before it sells off gives no trade. The page trades stocks: run here on SPY 1-minute bars and the NIFTY 50 / NIFTYBANK futures 1-minute bars as a declared application (a complete futures session with no volume column counts, the card reads no volume). On a futures roll day the previous close is moved to the new contract by the exchange roll difference; no costs.";

/// Gap and trap: gap up, sell-off below the opening range, buy stop at the opening high, out at the close.
fn gap_fill(x: &Ctx, from: usize, to: usize, open_min: u16) -> Vec<Trade> {
    let Some(fb) = crate::books::k4x::fut_bars_prices(x, from.saturating_sub(1), to, 1) else { return vec![] };
    let mut out = vec![];
    let (mut s, mut prev): (usize, Option<(usize, f64)>) = (0, None);
    while s < fb.c.len() {
        let mut z = s; while z + 1 < fb.c.len() && fb.day[z + 1] == fb.day[s] { z += 1; }
        let (a, i) = (s, fb.day[s]);
        s = z + 1;
        // the previous close: the future's own last minute, the official daily close otherwise
        let before = prev.filter(|p| p.0 + 1 == i).and_then(|p| match x.fut {
            // on a roll day the old contract's close is moved to the new contract; no exchange pair = no trade
            Some(f) => crate::fut1::roll_between(f, &x.r[i - 1].date, &x.r[i].date).map(|g| p.1 + g),
            None => Some(x.c[i - 1]),
        });
        prev = Some((i, fb.c[z]));
        let Some(pc) = before else { continue };
        if i < from || fb.o[a] <= pc { continue; }
        let end = crate::intraday::session_open(&x.r[i].ticker, &x.r[i].date) + open_min;
        let n = (a..=z).take_while(|&k| fb.stamp[k] <= end).count();
        if n == 0 { continue; }
        let hi = fb.h[a..a + n].iter().copied().fold(f64::MIN, f64::max);
        let lo = fb.l[a..a + n].iter().copied().fold(f64::MAX, f64::min);
        let mut sold = false;
        for k in a + n..=z {
            if fb.h[k] > hi {
                if sold {
                    out.push(fb.emit(crate::intraday::day_trade(1., i, fb.o[k].max(hi), i, fb.c[z], "close", "stop", false), k, false, z, true));
                }
                break;
            }
            sold |= fb.l[k] < lo;
        }
    }
    out
}

const GAP_NOTE: &str = "[3 counted unstated choices (R4 #1260); UNVERIFIED, no printed trade list or statistic] Printed (Yu, D001140 pdf p.61-62, 96-97): when a stock closes at or just short of its intraday high on volume, hold it overnight for the gap and sell the next morning. The day is a gain day (the page sizes the risk as a 50 percent retracement of the day's gain; that is a loss to bear, not a stop, so no stop is added). Choices: (1) just short = the close within 10 percent of the day's range from the high; (2) on volume = above the average of the 20 days before; (3) next morning = the next open. jenkbr_close_high is another rule (it needs a 20-day breakout on a double range, no volume). One stock at a time, daily bars, no costs. Run on a single stock, not as a scan.";

const COMMON: &str = "Appendix A (Duddella, pdf p.239-252). Printed: swing points are 1-bar pivots (a swing high has a lower high before and after, a swing low a higher low; the printed words 'lower-low' for the low swing are read as a misprint). Consecutive pivots of one side keep the more extreme. Bearish = the mirror image. Run on SPY and indexes with the tick of the market (0.01, NSE 0.05); US stocks are refused because the tick offsets are fixed amounts and our stock closes are split-adjusted (R4 #166, #488a, #1260). A stop or target fills at the open when the market opens beyond it; the stop is taken first when one bar reaches both. No performance table is printed. UNVERIFIED.";

const NOTES: [(&str, &str); 4] = [
    (ID, "Gartley: B 0.382-0.618 of XA, C at 0.618 of AB, D 0.618-0.786 of XA or 1.27-1.62 of BC (p.245-246); entry one tick beyond the confirmation bar, stop a few ticks beyond X, first target A (p.247). Counted choices: (1) C accepted at 0.568-0.668 of AB; (2) the confirmation bar is the first bar within three bars of D making a higher high without breaking D, its order works three bars; (3) 'a few ticks' = three; (4) one exit, at A (the second target is not modelled). Option d=1: D at the 0.786-0.886 of XA that p.246 calls usual."),
    ("tfcyu_butterfly", "Butterfly (p.249-252, Figure A.10): B 0.786-0.886 of XA, BC 0.382-0.886 of AB, D beyond X at 1.27 of XA, CD at least AB and at least 1.618 of BC; entry one tick beyond the confirmation bar, stop below the lowest point of the pattern, target 100 percent of AD (the level A). Counted choices: (1) D accepted from 1.27 to 1.618 of XA from A (the page's second reversal zone); (2) confirmation bar as on the Gartley card; (3) stop three ticks beyond D; (4) one target, A."),
    ("tfcyu_abc", "ABC (p.244-245): after point C (BC 0.382-0.886 of AB, Figure A.4) price above the two-bar high = long, stop below C, targets 0.62 and 1.0 of AB from C. Counted choices: (1) the retracement range is the one of Figure A.4; (2) the order works for three bars or until a newer ABC forms, one tick above the highest high of the two bars before; (3) stop three ticks beyond C; (4) one target, 0.62 of AB; option tgt=1: the 1.0 AB target."),
    ("tfcyu_abcd", "AB=CD (p.242-243, Figure A.4): BC 0.382-0.886 of AB, BD 1.232-2.618 of BC, CD equal to AB, trade entered at D against the last leg. Entry rule printed, exit not printed for this pattern. Counted choices: (1) CD equal to AB within 0.95-1.05; (2) entry at the close of the bar that confirms the D pivot; (3) stop three ticks beyond D (the chapter puts every stop beyond the pattern); (4) target the level C (the chapter's first target for its patterns)."),
];

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, rules| {
        let notes: &'static str = Box::leak(format!("{} {COMMON}", NOTES.iter().find(|n| n.0 == id).unwrap().1).into_boxed_str());
        StrategyDef { id, name, group: "Yu · Trading Full Circle (App. A)", session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, notes, claim: None, rules }
    };
    vec![
        d(ID, "Gartley pattern (daily): enter beyond the confirmation bar after the D point, stop beyond X, exit at A", &[
            "F|1-bar swing pivots; bullish X-A-B-C-D: B 0.382-0.618 of XA, C 0.618 of AB, D 0.618-0.786 of XA or 1.27-1.62 of BC (App. A p.245-246); the bearish pattern is the mirror image.",
            "E|\"Enter a long trade one tick above the high of the confirmation bar (higher-high bar or wide range bar)\"; short one tick below the low of the confirmation bar (p.247).",
            "X|\"Place your trade a few ticks below the low of the X\"; the first target is the level A (p.247).",
        ]),
        d("tfcyu_butterfly", "Butterfly pattern (daily): D beyond X, enter beyond the confirmation bar, exit at A", &[
            "F|B 0.786-0.886 of XA, BC 0.382-0.886 of AB, XD 1.27 XA, CD at least AB and at least 1.618 of BC (p.249-250).",
            "E|\"Enter a long trade one tick above the high of the confirmation bar (higher-high bar or wide range bar)\" (p.250).",
            "X|\"place a stop a few ticks below the lowest of the pattern\"; \"Targets are set at 100% of AD and 162% of XA from D levels\" (p.250).",
        ]),
        d("tfcyu_abc", "ABC pattern (daily): after C, enter beyond the two-bar high, stop below C, target 0.62 of AB", &[
            "F|A, B, C pivots; BC 0.382 to 0.886 of AB (Figure A.4, p.243).",
            "E|\"After the completion of the C pivot ... price traded above a two-bar high to signal a reversal\" (p.245).",
            "X|\"A stop was placed at $46.5. The first target is placed at 0.62 AB level ($53), and second target was placed at $58\" (p.245).",
        ]),
        d("tfcyu_abcd", "AB=CD pattern (daily): enter at D against the last leg", &[
            "F|AC 0.382 to 0.886 AB, BD 1.232 to 2.618 BC, CD = AB (Figure A.4, p.243).",
            "E|\"The trades are entered after the completion of the D level in the countertrend direction of the last leg of the pattern\" (p.243).",
            "X|No exit is printed for this pattern: stop beyond D and target C are labelled readings.",
        ]),
        StrategyDef { id: FILL, name: "Gap and trap: gap up, sell-off, buy the break of the opening high (day trade)", group: "Yu · Underground Level 2 (day trades)", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "E|A stock gaps above the previous close, hits the day's high on the open and sells off; buy when the opening high is broken again (D001140 pdf p.37-38, 93).",
            "X|Out by the close; the page prints no stop.",
        ], notes: FILL_NOTE, claim: None },
        StrategyDef { id: GAP, name: "Gap play: buy a close at the day's high on volume, sell the next open", group: "Yu · Trading Full Circle (gap plays)", session: 0, dir: "Long", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK, notes: GAP_NOTE, claim: None, rules: &[
            "E|\"When a stock closes at or just short of its intraday high on volume, then we consider it a potential gap play\" (D001140 pdf p.61): buy at that close.",
            "X|Sell the next morning, at the next open (p.61-62).",
        ] },
        daily(HAMMER, "Daily hammer / shooting star, confirmed by the next close", &[
            "E|\"The next candle needs to close at or above the high of the hammer candle to trigger\" (p.101); after at least three red candles. Short: a close below the low of the shooting star (p.100).",
            "X|Target the 5-period daily average, or the lower band when the hammer formed way below it; stop the daily hammer body low (p.225).",
        ]),
        daily(PUP, "PUP breakout (daily): flat 5-average, stochastic cross, close through the 5-average", &[
            "E|\"When the stochastics cross back up, this triggers the buyers, who push the stock back up through the 5-period moving average with a candle close\" (p.120).",
            "X|\"Trail the 5-period moving average candle close\" (p.120).",
        ]),
        daily(MINIPUP, "Mini pup (daily): %D stalls and turns up, the 5-average holds", &[
            "E|\"When the 5-period moving average holds firmly, this causes the %d to slope up instead of crossing down\" (p.123).",
            "X|\"The 5-period moving average is the line in the sand and trail stop on breaks. The Bollinger bands are the nominal targets\" (p.123).",
        ]),
    ]
}
fn daily(id: &'static str, name: &'static str, rules: &'static [&'static str]) -> StrategyDef {
    StrategyDef { id, name, group: "Yu · Trading Full Circle (daily setups)", session: 0, dir: "Long/Short", status: Status::Live, needs_volume: id != HAMMER, needs_vix: false, needs_series: &[], book: BOOK, notes: DAILY.iter().find(|n| n.0 == id).unwrap().1, claim: None, rules }
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { if id == FILL { return Some((FILL, "Gap and trap", "day trade")); } if id == GAP { return Some((GAP, "Gap play", "daily overnight")); } if id == HAMMER { return Some((HAMMER, "Hammer / shooting star", "daily")); } if id == PUP { return Some((PUP, "PUP breakout", "daily")); } if id == MINIPUP { return Some((MINIPUP, "Mini pup", "daily")); } NOTES.iter().find(|n| n.0 == id).map(|n| match n.0 { "tfcyu_butterfly" => (n.0, "Butterfly pattern", "daily"), "tfcyu_abc" => (n.0, "ABC pattern", "daily"), "tfcyu_abcd" => (n.0, "AB=CD pattern", "daily"), _ => ("tfcyu", "Harmonic patterns", "daily Gartley") }) }

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    match id {
        GAP => Some(vec![ParamDef { key: "near", label: "Close within this share of the day's range from the high", def: 0.1, min: 0., max: 0.3, step: 0.01 }, ParamDef { key: "vol", label: "Volume above this multiple of the 20-day average", def: 1., min: 0., max: 5., step: 0.25 }]),
        ID => Some(vec![ParamDef { key: "d", label: "1 = D at 0.786-0.886 of XA (p.246 'usually')", def: 0., min: 0., max: 1., step: 1. }]),
        "tfcyu_abc" => Some(vec![ParamDef { key: "tgt", label: "1 = target 1.0 of AB instead of 0.62 (p.245)", def: 0., min: 0., max: 1., step: 1. }]),
        _ => None,
    }
}

fn gap_overnight(x: &Ctx, from: usize, to: usize, near: f64, vol: f64) -> Vec<Trade> {
    let mut out = Vec::new();
    for i in from.max(20)..=to {
        let (h, l, c) = (x.h[i], x.l[i], x.c[i]);
        if !(h > l && h - c <= near * (h - l) + 1e-9 && c > x.c[i - 1]) { continue; }
        let Some(v) = x.r[i].volume else { continue };
        let Some(sum) = (i - 20..i).map(|k| x.r[k].volume).sum::<Option<f64>>() else { continue };
        if !(v > vol * sum / 20.) { continue; }
        let open = i == to;
        let (exit_i, exit_px) = if open { (to, x.c[to]) } else { (i + 1, x.o[i + 1]) };
        out.push(Trade { dir: 1., legs: vec![Leg { i, px: c, w: 1. }], exit_i, exit_px, reason: if open { "open" } else { "next open" }.into(), entry_kind: "close", signal_i: i, open, exits: vec![] });
    }
    out
}

/// Hammer (confirmed by the next close), pup and mini pup; one position at a time, entries and trail exits at the close.
fn daily_setups(id: &str, x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let n = to + 1; let (o, h, l, c) = (&x.o[..n], &x.h[..n], &x.l[..n], &x.c[..n]);
    let (ma5, ma15) = (crate::connors::sma(c, 5), crate::connors::sma(c, 15));
    let raw: Vec<f64> = (0..n).map(|i| {
        if i < 14 { return f64::NAN; }
        let hi = h[i - 14..=i].iter().copied().fold(f64::MIN, f64::max);
        let lo = l[i - 14..=i].iter().copied().fold(f64::MAX, f64::min);
        if hi == lo { 50. } else { 100. * (c[i] - lo) / (hi - lo) }
    }).collect();
    let k = crate::connors::sma(&raw, 3); let slow = crate::connors::sma(&k, 5);
    let band = |i: usize, side: f64| -> f64 {
        let w = &c[i - 19..=i];
        let m = w.iter().sum::<f64>() / 20.;
        m + side * 2. * (w.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / 20.).sqrt()
    };
    let loud = |i: usize| -> bool {
        let Some(v) = x.r[i].volume else { return false };
        (i - 20..i).map(|q| x.r[q].volume).sum::<Option<f64>>().is_some_and(|sum| v > sum / 20.)
    };
    let mut out = Vec::new();
    let mut held: Option<(f64, usize, f64)> = None; // side, entry bar, stop (hammer)
    let mk = |s: f64, e: usize, i: usize, px: f64, why: &str, open: bool| Trade { dir: s, legs: vec![Leg { i: e, px: c[e], w: 1. }], exit_i: i, exit_px: px, reason: why.into(), entry_kind: "close", signal_i: i, open, exits: vec![] };
    for i in 30..n {
        if let Some((s, e, stop)) = held {
            let mut ex: Option<(f64, &str)> = None;
            if id == HAMMER {
                let far = s * (c[e - 1] - band(e - 1, -s)) < 0.;
                let tgt = if far { band(i - 1, -s) } else { ma5[i - 1] };
                let why = if far { "target (band)" } else { "target (5-day average)" };
                if s * (o[i] - stop) <= 0. { ex = Some((o[i], "stop (hammer body)")); }
                else if if s > 0. { l[i] <= stop } else { h[i] >= stop } { ex = Some((stop, "stop (hammer body)")); }
                else if s * (o[i] - tgt) >= 0. { ex = Some((o[i], why)); }
                else if if s > 0. { h[i] >= tgt } else { l[i] <= tgt } { ex = Some((tgt, why)); }
            } else {
                if id == MINIPUP {
                    let tgt = band(i - 1, s);
                    if s * (o[i] - tgt) >= 0. { ex = Some((o[i], "target (band)")); }
                    else if if s > 0. { h[i] >= tgt } else { l[i] <= tgt } { ex = Some((tgt, "target (band)")); }
                }
                if ex.is_none() && s * (c[i] - ma5[i]) < 0. { ex = Some((c[i], "close through the 5-day average")); }
            }
            if let Some((px, why)) = ex { out.push(mk(s, e, i, px, why, false)); held = None; }
        }
        if held.is_some() || i < from { continue; }
        for s in [1.0f64, -1.0] {
            let up = s > 0.;
            if id == HAMMER {
                let j = i - 1;
                let body = (c[j] - o[j]).abs();
                let tail = if up { o[j].min(c[j]) - l[j] } else { h[j] - o[j].max(c[j]) };
                let other = if up { h[j] - o[j].max(c[j]) } else { o[j].min(c[j]) - l[j] };
                if !(tail > 0. && tail >= 2. * body - 1e-9 && tail > other) { continue; }
                if !(j - 3..j).all(|q| s * (c[q] - o[q]) < 0.) { continue; }
                if s * (c[i] - if up { h[j] } else { l[j] }) < 0. { continue; }
                let stop = if up { o[j].min(c[j]) } else { o[j].max(c[j]) };
                let tgt = if s * (c[j] - band(j, -s)) < 0. { band(i, -s) } else { ma5[i] };
                if s * (tgt - c[i]) <= 0. || s * (c[i] - stop) <= 0. { continue; }
                held = Some((s, i, stop));
                break;
            }
            if !loud(i) || s * (ma5[i] - ma15[i]) <= 0. { continue; }
            let ok = if id == PUP {
                let (d5, d15) = (ma5[i - 1] - ma5[i - 4], ma15[i - 1] - ma15[i - 4]);
                s * d15 > 0. && d5.abs() < d15.abs()
                    && s * (c[i] - ma5[i]) > 0. && s * (c[i - 1] - ma5[i - 1]) <= 0.
                    && s * (k[i] - slow[i]) > 0. && (i - 3..i).any(|q| s * (k[q] - slow[q]) <= 0.)
            } else {
                s * (ma5[i] - ma5[i - 1]) > 0. && s * (ma15[i] - ma15[i - 1]) > 0.
                    && s * (k[i - 1] - k[i - 2]) <= 0. && s * (slow[i - 1] - slow[i - 2]) > 0.
                    && s * (k[i - 1] - slow[i - 1]) >= 0. && s * (k[i] - slow[i]) >= 0.
                    && if up { l[i - 1] <= ma5[i - 1] } else { h[i - 1] >= ma5[i - 1] }
                    && s * (c[i - 1] - ma5[i - 1]) >= 0. && s * (c[i] - ma5[i]) >= 0.
                    && s * (k[i] - k[i - 1]) > 0.
                    && s * (band(i, s) - c[i]) > 0.
            };
            if ok { held = Some((s, i, 0.)); break; }
        }
    }
    if let Some((s, e, _)) = held { out.push(mk(s, e, to, c[to], "open", true)); }
    out
}

struct Setup { side: i8, x: f64, d: usize, dp: f64, a: f64 }
// x = level beyond which the waiting order is void
struct Pend { side: i8, lvl: f64, k: usize, stop: f64, tgt: f64, x: f64 }

fn bands(side: i8, p: &[(bool, usize, f64)], usual_d: bool) -> bool {
    let (xx, a, b, c, d) = (p[0].2, p[1].2, p[2].2, p[3].2, p[4].2);
    let s = side as f64;
    let (xa, ab, bc) = (s * (a - xx), s * (a - b), s * (c - b));
    if xa <= 0. || ab <= 0. || bc <= 0. { return false; }
    let (br, cr) = (ab / xa, bc / ab);
    if !(0.382..=0.618).contains(&br) || !(0.568..=0.668).contains(&cr) { return false; }
    if !(s * (c - a) < 0. && s * (d - xx) > 0. && s * (b - xx) > 0.) { return false; }
    let dret = s * (a - d) / xa; let ext = s * (c - d) / bc;
    if usual_d { return (0.786..=0.886).contains(&dret); }
    (0.618..=0.786).contains(&dret) || (1.27..=1.62).contains(&ext)
}

fn butterfly(side: i8, p: &[(bool, usize, f64)]) -> bool {
    let (xx, a, b, c, d) = (p[0].2, p[1].2, p[2].2, p[3].2, p[4].2);
    let s = side as f64;
    let (xa, ab, bc, cd) = (s * (a - xx), s * (a - b), s * (c - b), s * (c - d));
    if xa <= 0. || ab <= 0. || bc <= 0. || cd <= 0. { return false; }
    (0.786..=0.886).contains(&(ab / xa)) && (0.382..=0.886).contains(&(bc / ab)) && (1.27..=1.618).contains(&(s * (a - d) / xa)) && cd >= ab && cd / bc >= 1.618
}

/// A, B, C for the long side: A low, B high, C a higher low (mirror for short).
fn abc(side: i8, p: &[(bool, usize, f64)]) -> bool {
    let s = side as f64;
    let (ab, bc) = (s * (p[1].2 - p[0].2), s * (p[1].2 - p[2].2));
    ab > 0. && (0.382..=0.886).contains(&(bc / ab))
}

/// A, B, C, D for the long side: A high, B low, C a lower high, D below B.
fn abcd(side: i8, p: &[(bool, usize, f64)]) -> bool {
    let s = side as f64;
    let (ab, bc, cd) = (s * (p[0].2 - p[1].2), s * (p[2].2 - p[1].2), s * (p[2].2 - p[3].2));
    ab > 0. && bc > 0. && cd > 0. && (0.382..=0.886).contains(&(bc / ab)) && (1.232..=2.618).contains(&(cd / bc)) && (0.95..=1.05).contains(&(cd / ab))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if from >= to || to >= x.r.len() { return None; }
    if id == FILL { return Some(gap_fill(x, from, to, 5)); }
    if id == GAP { return Some(gap_overnight(x, from, to, p.get("near").copied().unwrap_or(0.1), p.get("vol").copied().unwrap_or(1.))); }
    if DAILY.iter().any(|n| n.0 == id) { return Some(daily_setups(id, x, from, to)); }
    if !NOTES.iter().any(|n| n.0 == id) { return None; }
    let tick: f64 = if x.r[0].ticker.starts_with("NIFTY") { 0.05 } else { 0.01 };
    let flag = |k: &str| p.get(k).copied().unwrap_or(0.) >= 0.5;
    let (usual_d, far) = (flag("d"), flag("tgt"));
    let (bfly, is_abc, is_abcd) = (id == "tfcyu_butterfly", id == "tfcyu_abc", id == "tfcyu_abcd");
    let points = if is_abc { 3 } else if is_abcd { 4 } else { 5 };
    let mut arm: Option<(i8, f64, f64, usize)> = None; // ABC: side, C, target, C's confirming bar
    let why_stop = if is_abc { "stop beyond C" } else if is_abcd || bfly { "stop beyond D" } else { "stop beyond X" };
    let why_tgt = if is_abc { "target (AB projection)" } else if is_abcd { "target C" } else { "target A" };
    let n = to + 1; let (o, h, l) = (&x.o[..n], &x.h[..n], &x.l[..n]);
    let mut piv: Vec<(bool, usize, f64)> = Vec::new(); // (is_high, bar, price), alternating
    let (mut setup, mut pend): (Option<Setup>, Option<Pend>) = (None, None);
    let mut pos = 0i8; let mut ent = (0usize, 0.0f64); let (mut stop, mut tgt) = (0.0f64, 0.0f64);
    let mut out: Vec<Trade> = Vec::new();
    let kind: &str = if is_abcd { "close" } else { "stop" };
    let mk = |d: i8, e: (usize, f64), i: usize, px: f64, why: &str, open: bool| Trade { dir: d as f64, legs: vec![Leg { i: e.0, px: e.1, w: 1. }], exit_i: i, exit_px: px, reason: why.into(), entry_kind: kind, signal_i: i, open, exits: vec![] };
    for i in 1..n {
        if pos != 0 && i > ent.0 {
            if pos > 0 {
                if l[i] <= stop && !(o[i] >= tgt) { out.push(mk(1, ent, i, o[i].min(stop), why_stop, false)); pos = 0; }
                else if h[i] >= tgt { out.push(mk(1, ent, i, o[i].max(tgt), why_tgt, false)); pos = 0; }
            } else if h[i] >= stop && !(o[i] <= tgt) { out.push(mk(-1, ent, i, o[i].max(stop), why_stop, false)); pos = 0; }
            else if l[i] <= tgt { out.push(mk(-1, ent, i, o[i].min(tgt), why_tgt, false)); pos = 0; }
        }
        if let Some((side, c, tgt_lvl, k)) = arm {
            // ABC: the level is the two-bar high (low) before this bar
            let dead = i > k + 3 || (side > 0 && l[i - 1] < c) || (side < 0 && h[i - 1] > c);
            if dead { arm = None; pend = None; }
            else if i > k {
                let lvl = if side > 0 { h[i - 1].max(h[i - 2]) + tick } else { l[i - 1].min(l[i - 2]) - tick };
                pend = ((side as f64) * (tgt_lvl - lvl) > 0.).then(|| Pend { side, lvl, k, stop: c - side as f64 * 3. * tick, tgt: tgt_lvl, x: c });
                // the same bar breaking C voids an unfilled order only after the fill test below
            }
        }
        if let Some(q) = &pend {
            let fill = if q.side > 0 { h[i] >= q.lvl } else { l[i] <= q.lvl };
            // a bar that reaches the entry and also breaks the level fills (stop checked below); only an open beyond it cancels first
            let dead = if q.side > 0 { l[i] <= q.x && (!fill || o[i] <= q.x) } else { h[i] >= q.x && (!fill || o[i] >= q.x) };
            if dead || i > q.k + 3 { pend = None; }
            else {
                if fill && pos == 0 && i > from {
                    arm = None;
                    let px = if q.side > 0 { o[i].max(q.lvl) } else { o[i].min(q.lvl) };
                    pos = q.side; ent = (i, px); stop = q.stop; tgt = q.tgt; pend = None;
                    if (pos > 0 && l[i] <= stop) || (pos < 0 && h[i] >= stop) { out.push(mk(pos, ent, i, stop, why_stop, false)); pos = 0; }
                } else if fill { pend = None; }
            }
        }
        // pivot at bar i-1, confirmed by bar i
        let j = i - 1; let mut newpiv = false;
        if j >= 1 {
            let sh = h[j] > h[j - 1] && h[j] > h[i]; let sl = l[j] < l[j - 1] && l[j] < l[i];
            if sh != sl {
                let (is_h, price) = if sh { (true, h[j]) } else { (false, l[j]) };
                match piv.last_mut() {
                    Some(last) if last.0 == is_h => { if (is_h && price > last.2) || (!is_h && price < last.2) { *last = (is_h, j, price); newpiv = true; } }
                    _ => { piv.push((is_h, j, price)); newpiv = true; }
                }
            }
        }
        if newpiv && piv.len() >= points {
            // pivots alternate, so the last one gives the side: a low (D, or C of ABC) is the long side
            let w = &piv[piv.len() - points..];
            let side: i8 = if !w[points - 1].0 { 1 } else { -1 };
            if is_abc {
                if abc(side, w) { let tgt_lvl = w[2].2 + side as f64 * if far { 1.0 } else { 0.618 } * (w[1].2 - w[0].2).abs(); arm = Some((side, w[2].2, tgt_lvl, i)); pend = None; }
            } else if is_abcd {
                if abcd(side, w) && pos == 0 && i > from && (side as f64) * (w[2].2 - x.c[i]) > 0. && (side as f64) * (x.c[i] - w[3].2) > 0. {
                    pos = side; ent = (i, x.c[i]); stop = w[3].2 - side as f64 * 3. * tick; tgt = w[2].2;
                }
            } else if if bfly { butterfly(side, w) } else { bands(side, w, usual_d) } {
                setup = Some(Setup { side, x: if bfly { w[4].2 } else { w[0].2 }, d: w[4].1, dp: w[4].2, a: w[1].2 });
            }
        }
        if let Some(s) = &setup {
            if i > s.d + 3 || (s.side > 0 && l[i] < s.x) || (s.side < 0 && h[i] > s.x) { setup = None; }
            else {
                let ok = if s.side > 0 { h[i] > h[i - 1] && l[i] >= s.dp } else { l[i] < l[i - 1] && h[i] <= s.dp };
                if ok && i > s.d {
                    let lvl = if s.side > 0 { h[i] + tick } else { l[i] - tick };
                    if (s.side > 0 && lvl < s.a) || (s.side < 0 && lvl > s.a) {
                        pend = Some(Pend { side: s.side, lvl, k: i, stop: if s.side > 0 { s.x - 3. * tick } else { s.x + 3. * tick }, tgt: s.a, x: s.x });
                    }
                    setup = None;
                }
            }
        }
    }
    if pos != 0 { out.push(mk(pos, ent, to, x.c[to], "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gap_overnight_buys_a_high_close_on_volume_and_sells_the_next_open() {
        let bar = |k: usize, o: f64, h: f64, l: f64, c: f64, v: f64| crate::Row { ticker: "AAA".into(), date: format!("2020-01-{:02}", k + 1), open: o, high: h, low: l, close: c, volume: Some(v) };
        let mut r: Vec<crate::Row> = (0..20).map(|k| bar(k, 10., 10.5, 9.5, 10., 100.)).collect();
        r.push(bar(20, 10., 11., 10., 10.9, 101.)); // 10 percent short of the high, volume above 100
        r.push(bar(21, 11.2, 12., 11., 11.99, 100.)); // volume not above the average: no entry
        r.push(bar(22, 12., 13., 12., 12.8, 500.)); // 20 percent short: no entry
        let t = gap_overnight(&Ctx::new(&r, &r, &[]), 0, 22, 0.1, 1.);
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px, t[0].open), (20, 10.9, 21, 11.2, false));
    }
    #[test]
    fn gap_fill_needs_the_sell_off_before_the_break() {
        let days: [(&str, &[&str]); 3] = [
            ("2020-01-02", &["09:30,10,10,10,10"]),
            ("2020-01-03", &["09:30,11,11.5,10.9,11", "09:40,11,11,10.5,10.6", "09:50,11,11.6,11,11.6", "15:59,11.6,11.8,11.6,11.7"]),
            ("2020-01-06", &["09:30,12,12.5,11.9,12", "09:40,12,12.6,12,12.6", "09:50,12,12,11,11.5"]), // high passed before any sell-off
        ];
        let dir = std::env::temp_dir().join(format!("tfcyu_gapfill{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (mut body, mut idx) = (String::from("Date,Time,Open,High,Low,Close\n"), String::from("Date,offset,bytes\n"));
        for (d, lines) in days {
            let start = body.len();
            for l in lines { body.push_str(&format!("{d},{l}\n")); }
            idx.push_str(&format!("{d},{start},{}\n", body.len() - start));
        }
        std::fs::write(dir.join("T.m1.csv"), &body).unwrap();
        std::fs::write(dir.join("T.m1idx.csv"), &idx).unwrap();
        let bar = |d: &str, o: f64, h: f64, l: f64, c: f64| crate::Row { ticker: "SPY".into(), date: d.into(), open: o, high: h, low: l, close: c, volume: None };
        let r = vec![bar("2020-01-02", 10., 10., 10., 10.), bar("2020-01-03", 11., 11.8, 10.5, 11.7), bar("2020-01-06", 12., 12.6, 11., 11.5)];
        let mut x = Ctx::new(&r, &r, &[]);
        x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(dir.to_str().unwrap(), "T").unwrap())));
        let t = gap_fill(&x, 0, 2, 5);
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (1, 11.5, 1, 11.7));
    }
    #[test]
    fn gap_fill_trades_a_blank_volume_futures_session() {
        let dir = std::env::temp_dir().join(format!("tfcyu_blank{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut body = String::from("Date,Time,Open,High,Low,Close,Volume,OI\n2022-01-31,09:15,100,100,100,100,5,0\n"); // the file needs one day with volume
        for (d, open) in [("2022-02-01", 100.), ("2022-02-02", 110.)] {
            for m in 555..930 {
                // second day: first 5 minutes 109..111, a sell-off at 09:25, the break at 09:35
                let (h, l) = match (open > 100., m) { (true, 565) => (open, 108.), (true, 575) => (112., open), (true, _) if m < 560 => (111., 109.), _ => (open, open) };
                body.push_str(&format!("{d},{:02}:{:02},{open},{h},{l},{open},,0\n", m / 60, m % 60));
            }
        }
        let path = dir.join("T.FUT1.m1.csv");
        std::fs::write(&path, body).unwrap();
        std::fs::write(dir.join("T.FUT1.days.csv"), "Date,Expiry\n2022-02-01,2022-02-24\n2022-02-02,2022-02-24\n").unwrap();
        let bar = |d: &str| crate::Row { ticker: "NIFTY 50".into(), date: d.into(), open: 100., high: 112., low: 99., close: 100., volume: None };
        let r = vec![bar("2022-02-01"), bar("2022-02-02")];
        let mut x = Ctx::new(&r, &r, &[]);
        x.fut = Some(Box::leak(Box::new(crate::intraday::Minutes::scan_fut(path.to_str().unwrap()).unwrap())));
        let t = gap_fill(&x, 0, 1, 5);
        assert_eq!(t.iter().map(|t| (t.legs[0].i, t.legs[0].px, t.exit_px)).collect::<Vec<_>>(), vec![(1, 111., 110.)]);
    }
    #[test]
    fn hammer_enters_at_the_confirming_close_and_stops_at_the_body_low() {
        let bar = |k: usize, o: f64, h: f64, l: f64, c: f64| crate::Row { ticker: "AAA".into(), date: format!("2020-{:02}-{:02}", k / 28 + 1, k % 28 + 1), open: o, high: h, low: l, close: c, volume: Some(100.) };
        let mut r: Vec<crate::Row> = (0..30).map(|k| bar(k, 20., 20.5, 19.5, 20.)).collect();
        for (k, o) in [(30, 20.), (31, 19.), (32, 18.)] { r.push(bar(k, o, o, o - 1., o - 1.)); } // three red candles
        r.push(bar(33, 16., 16.3, 15., 16.2)); // hammer: tail 1.0, body 0.2
        r.push(bar(34, 16.2, 16.5, 16.1, 16.3)); // closes at the hammer high 16.3
        r.push(bar(35, 16.3, 16.35, 15.5, 15.6)); // trades through the body low 16.0
        let t = daily_setups(HAMMER, &Ctx::new(&r, &r, &[]), 0, 35);
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (34, 16.3, 35, 16.));
        assert_eq!(t[0].signal_i, 35); // the exit bar
    }
}
