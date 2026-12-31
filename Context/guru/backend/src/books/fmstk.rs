//! Alan S. Farley, "The Master Swing Trader Toolkit: The Market Survival Guide" (McGraw-Hill, 2010; research share Jitin/#Manan/Book Record/unzipped/Share/Swing Trading Collection ... /The Master
//! Swing Trader Toolkit (2010).pdf, catalogue row D080804). Book id `fmstk`. Strategy "First Hour Range Breaks", Ch.6 Survivalist Trading Strategies (printed p.147-148, pdf p.168-169): the range is the high and
//! low of the first hour; buy a few cents above the range high (sell short a few cents under the low) at any time later in the session; stop 15% to 20% of the range height under the high (above the low);
//! target = the last major swing of the last two days of 15-minute bars in that direction, else a tight trailing stop and out at the close; skip the trade unless the profit is at least three times the risk;
//! skip stocks that are already trending (no swings in both directions in the first hour). Lane K3 (16 Dec 2026). Independent reference authors/conv-1123/K3/fmstk_ref.py.
use super::jb624::{finish, mark_open, new_trade};
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, session_open, Bar1};

pub const BOOK: &str = "fmstk";
const ID: &str = "fmstk_fhrb";
// R4 #1194 batch 1 (lane K2, 1 Jan 2027): daily cards, fills at the close unless the rule says otherwise. Reference authors/conv-1123/k2fm/ref.py.
const YEAR_END: &str = "fmstk_year_end";
const QUARTER: &str = "fmstk_quarter_markup";
const ROLL: &str = "fmstk_rollover";
const BOX: &str = "fmstk_ema_box";
const VIXB: &str = "fmstk_vix_break";
/// The batch 1 to 3 cards (instrument admission; fmstk_fhrb keeps its own ETF-only line).
const VOLB: &str = "fmstk_volume_break";
const SQZ: &str = "fmstk_squeeze";
const OBV: &str = "fmstk_obv_level";
const FIB: &str = "fmstk_fib_recross";
const TIERS: &str = "fmstk_three_tiers";
const FAILSQ: &str = "fmstk_failed_squeeze";
const HOLE: &str = "fmstk_hole_gap";
const RINSE: &str = "fmstk_range_rinse";
const SMA8: &str = "fmstk_sma8_short";
const PULL: &str = "fmstk_ema50_pullback";
const SECTOR: &str = "fmstk_sector_two_days";
const SETUPS: [&str; 6] = [FAILSQ, HOLE, RINSE, SMA8, PULL, SECTOR];
pub const DAILY: [&str; 16] = [YEAR_END, QUARTER, ROLL, BOX, VIXB, VOLB, SQZ, OBV, FIB, TIERS, FAILSQ, HOLE, RINSE, SMA8, PULL, SECTOR];
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| DAILY.contains(&def.id),
    label: "Farley writes about the US indices, their ETFs and futures and liquid US stocks; runs on other series, India included, are a declared application, not the author's test.",
    basis: "Farley, The Master Swing Trader Toolkit (2010), R4 #1194: the pages of each card read by the coding lane, own reference authors/conv-1123/k2fm/ref.py.",
};

const NOTE: &str = "[HELD: honest count 6, see the status text (#339/#400/#468 a). Original 4:] The book prints the range (first hour), the entry (a few cents beyond it, any time later), the stop (15% to 20% of the range height behind the range edge: 20% is run, the printed 15% is reachable with sf), the target (the last major swing of the last two days of 15-minute bars in the trade direction), the 3:1 reward/risk test and the 'already trending' exclusion; it prints no test results. (1) 'A few cents' is 3 cents beyond the range edge (buf). (2) 'Last major swing' = the most recent 15-minute bar of the two previous sessions whose high (low) is above (below) the highs (lows) of the two bars on each side; it is the target only if it lies beyond the entry, and the 3:1 test then applies; with no such swing the trade is taken with the tight trailing stop. (3) 'Tight trailing stop' = half the initial risk (entry minus stop) behind the best price since entry (tr), checked from the minute after entry, otherwise out at the last minute's close. (4) 'Already trending' = the first hour (09:30-10:30, twelve 5-minute bars) has no 5-minute swing high or no 5-minute swing low (a bar whose high/low is beyond both neighbours); such days are skipped. One trade a day, a buy-stop or sell-stop at range edge + 3 cents filled at the level or the minute's open when it opened through; the first side touched is taken, both in one minute = no trade; a stop and a target in one minute = the stop. US ETF minute bars (SPY) only, a declared ETF application of the book's liquid stocks and ETFs (R4 #340); no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, group, dir, needs_vix, notes, rules| StrategyDef { id, name, group, session: 0, dir, status: Status::Live, needs_volume: false, needs_vix, needs_series: &[], book: BOOK, notes, claim: None, rules };
    let mut v = vec![
        d(YEAR_END, "Year-end rally: November option expiration to December triple witching", "Cycles, Shocks, and Seasonality", "Long", false,
          "[2 counted unstated choices (#339/#400)] Entry at the close of the November expiration day; exit at the close of the December expiration day. No stop is printed and none is added. When the third Friday is a holiday, the session before it is used.",
          &["F|The year-end rally runs from coming out of November option expiration into December triple witching; funds then take profits (p.59)", "E|Buy at the close of the November option expiration day (p.59; fill: our choice)", "X|Sell at the close of the December triple witching day (p.59; fill: our choice)"]),
        d(QUARTER, "Quarter-end window dressing: the last four sessions plus the first of the new quarter", "Cycles, Shocks, and Seasonality", "Long", false,
          "[2 counted unstated choices (#339/#400)] The buy is at the close before the fourth-last session, so that session is held (Figure 4.6: the rally starts on the fourth trading day before quarter end); the sale is at the close of the first session of the new quarter. The book says averages and trendlines do not stop the markup, so there is no filter or stop. The session count uses the exchange calendar, known in advance.",
          &["F|Markup runs from the fourth trading day before quarter end through the first session of the new quarter; momentum, averages and trendlines are ignored (p.91-92)", "E|Buy at the close before the fourth-last session of March, June, September and December (p.91-92; fill: our choice)", "X|Sell at the close of the first session of the new quarter, before sentiment turns on the second (p.92; fill: our choice)"]),
        d(ROLL, "Triple-witching rollover: trade with the trend the day before the futures roll", "Cycles, Shocks, and Seasonality", "Long/Short", false,
          "[3 counted unstated choices (#339/#400)] The trend test (close against the 50-day EMA), the fill at the close (the book says the contract pulls into a low that day, which cannot be bought in advance) and the exit on expiration Friday are ours. Single contract months are not held; runs use the index, ETF or the continuous contract.",
          &["F|The index futures roll to the new month on the Thursday before expiration week; in an uptrend they often pull into a low the day before (p.65)", "E|On the Wednesday before that Thursday buy if the close is above the 50-day EMA, sell short if below; fill at the close (p.65; trend test and fill: our choices)", "X|Out at the close of the triple witching Friday (our choice: no exit is printed)"]),
        d(BOX, "Rock and a hard place: three sessions between the 50-day and 200-day EMA", "Market Entry", "Long", false,
          "[3 counted unstated choices (#339/#400)] 'Sideways' is three closes between the 200-day EMA below and the 50-day EMA above; the exit (first close under the 200-day EMA, else after 10 sessions) is ours. The buy stop is over the higher high of the two sessions before the order day and lives one session. Only the long side is printed.",
          &["F|Price sells off through the 50-day EMA, comes to rest at the 200-day EMA and grinds sideways for three sessions (p.167, Figure 7.1; PDF p.188)", "E|Buy stop above the two-day high; a gap above it fills at the open (p.167, Figure 7.1)", "X|Out at the first close below the 200-day EMA or at the close 10 sessions after entry (our choice: no exit is printed)"]),
        d(VIXB, "VIX breakdown from its 200-day EMA: buy the index", "Cycles, Shocks, and Seasonality", "Long", true,
          "[4 counted unstated choices (#339/#400)] 'Holds' is two sessions with the VIX low within 2% of its 200-day EMA and the close not below it; the breakdown must follow within 5 sessions; the fill is at the close; the sale is 5 sessions later. The average is computed on the VIX closes of the instrument's sessions (India VIX for Indian series).",
          &["F|VIX holds 200-day EMA support for two sessions (p.73-74, Figure 3.5 on bars; PDF p.94-95)", "E|Buy stocks at the close of the VIX breakdown below that average (p.73-74; fill: our choice)", "X|Out at the close 5 sessions later (our choice: no exit is printed)"]),
        StrategyDef { needs_volume: true, ..d(VOLB, "Volume breakout: wide-range bar through support or resistance on three times the volume", "Survivalist Trading Strategies", "Long/Short", false,
          "[4 counted unstated choices (#339/#400)] 'Wide range' is a range above each of the 10 sessions before; support and resistance are the 60-session low and high; the fill is at that close; the trade ends at the first close back through the level (no exit is printed). The book prefers speculative stocks outside the index funds; that selection is not coded.",
          &["F|At least three times the 60-day average volume and a wide range bar thrusting away from support or resistance (p.137; PDF p.158)", "E|Go with the break at its close: long above the 60-session high, short below the 60-session low (level and fill: our choices)", "X|Out at the first close back through the broken level (our choice)"]) },
        StrategyDef { needs_volume: true, ..d(SQZ, "Squeeze breakout: contracted Bollinger bands, then a high-volume break", "The Nature of Winning", "Long", false,
          "[4 counted unstated choices (#339/#400)] Bands of 20 days and 2 deviations are on Figure 5.1. 'Contracted' is a band width at its 120-session low within the 5 sessions before; 'heavy volume' is twice the 60-day average; the fill is at the breakout close; the exit is the first close under the 20-day average.",
          &["F|Bollinger Bands (20, 2) and price bars contract (p.104, Figure 5.1; PDF p.125)", "E|Buy the high-volume break that expands them: close above the upper band on heavy volume (p.104-105; thresholds and fill: our choices)", "X|Out at the first close below the 20-day average (our choice: no exit is printed)"]) },
        StrategyDef { needs_volume: true, ..d(OBV, "On balance volume breaks out while price is still at its swing high or low", "Survivalist Trading Strategies", "Long/Short", false,
          "[4 counted unstated choices (#339/#400)] The key level is the 60-session high (low), used for price and OBV alike; 'still at the level' is a close within 3% under the high (over the low); the fill is at that close; the sale is 10 sessions later. The major-average form of the key level is not coded.",
          &["F|Use OBV only when price tests a swing high or low; a strong OBV breakout while price is stuck at resistance (p.138-139; PDF p.159-160)", "E|Buy at the close when OBV makes a new 60-session high and price has not yet cleared its own; sell short mirrored (level and nearness: our choices)", "X|Out at the close 10 sessions later (our choice: no exit is printed)"]) },
        d(FIB, "Fibonacci whipsaw: enter when price jumps back across the 62% retracement", "Survivalist Trading Strategies", "Long/Short", false,
          "[4 counted unstated choices (#339/#400)] A swing runs between pivots with 5 bars on each side; the re-cross must come within 20 sessions of the break; the fill is at the re-cross close; 'just beyond' is 0.5% past the 62% level. The book adds on later pullbacks; adding is not coded. A stop reached is filled at the level or the worse open; with both reached in one session the stop counts.",
          &["F|A prior swing; price retraces 62% of it and breaks through that level (p.141-142; PDF p.162-163)", "E|Enter when price drops (jumps) back across the 62% level, at the close (p.142; fill: our choice)", "X|Stop just beyond the 62% level; profit at the inception point of the prior swing (p.142)"]),
        d(TIERS, "Pullback in three tiers: 38%, 50% and 62% retracement buys", "Positions, Markets, and Trading Styles", "Long", false,
          "[2 counted unstated choices (#339/#400)] A swing runs from a pivot low to a pivot high with 5 bars on each side; a position or unfilled order ends after 40 sessions. Partial fills are kept, as printed; before the third fill there is no stop, as printed. The target is not taken on a fill day unless the session opens below the entry.",
          &["F|An upswing that is pulling back (p.185-186; PDF p.206-207)", "E|Limit buys: a quarter at 38%, a quarter at 50%, half at 62% retracement; partial fills are kept (p.185-187)", "X|Stop near 70% once the third tier fills; take profit at the swing inception point, the start of the pullback (p.186-187)"]),
        d(FAILSQ, "Failure of a failure: second close below a broken support after a squeeze", "Survivalist Trading Strategies", "Short", false,
          "[4 counted unstated choices (#339/#400)] Support is the last swing low with 5 bars on each side; the second break must come within 20 sessions of the first; the fill is at that close; the short is covered at the first close back above the level (no exit is printed). The 62% bounce on Figure 6.4 is a description of where the squeeze ended and is not required.",
          &["F|Support breaks, then a squeeze lifts price back above the breakdown level (p.129-130, Figure 6.4; PDF p.150-151)", "E|Sell short at the close when price crosses the same level a second time (p.130; fill: our choice)", "X|Cover at the first close back above the level (our choice: no exit is printed)"]),
        d(HOLE, "Hole in the wall: a big unfilled gap against the trend", "Market Entry", "Long/Short", false,
          "[3 counted unstated choices (#339/#400)] The trend is the prior close against its 50-day EMA; 'big' is an unfilled distance of at least half the 14-day average range; entry is at the close of the gap day (the book says not to wait once the gap is still open at the bell); the exit is the first close that fills the gap, else after 10 sessions (our choice).",
          &["F|A big gap against an active trend signals that direction has changed in a single bar (p.86; PDF p.107)", "E|The gap is not filled before the closing bell: go with the gap at that close, without waiting for confirmation (p.86)", "X|Out at the first close that fills the gap or 10 sessions later (our choice: no exit is printed)"]),
        d(RINSE, "Rinse job: a range breaks and closes back inside, trade to the other side", "Mastering the Intraday Market", "Long/Short", false,
          "[3 counted unstated choices (#339/#400)] The range is the 20-session high and low, neither set in the last 5 sessions; the fill is at the close. Hammer or doji candles are 'often' printed and are not required. The holding time is the printed three to five sessions, run as 5.",
          &["F|In a sideways pattern price thrusts beyond support or resistance and closes back inside (p.249, 252, Figure 10.10; PDF p.270, 273)", "E|Trade toward the other side of the range, at that close (p.252; fill: our choice)", "X|Out after five sessions: the imbalance lasts three to five sessions (p.253)"]),
        d(SMA8, "Downtrend short: rallies capped by the 8-day average, out on a close above it", "Capital Preservation", "Short", false,
          "[3 counted unstated choices (#339/#400)] A downtrend is a close below the 50-day EMA; the trigger is a session that reaches the 8-day SMA and closes back under it; the fill is at that close.",
          &["F|A downtrend in which the eight-day SMA acts as stubborn resistance (p.289, Figure 12.3; PDF p.310)", "E|Sell short at the close of a session that tests the average and fails under it (trend test, trigger and fill: our choices)", "X|Cover at the first close above the 8-day SMA (p.289)"]),
        d(PULL, "First pullback to the 50-day EMA after a new breakout", "Survivalist Trading Strategies", "Long", false,
          "[3 counted unstated choices (#339/#400)] A new breakout is a close above the high of the 60 sessions before and above the 50-day EMA; the order waits up to 60 sessions; the exit (first close under the average, or the high made after the breakout) is ours. The limit is the prior session's average. The target is not taken on the fill day. The 60-minute reversal form of entry is not coded.",
          &["F|A new breakout, later thrown back to the 50-day EMA; this can take days or weeks (p.133; PDF p.154)", "E|Buy as the selloff hits the average: limit at the 50-day EMA, a gap below fills at the open (p.133)", "X|Out at the first close below the average, or at the post-breakout high (our choice: no exit is printed)"]),
        d(SECTOR, "Sector rotation: buy after two down days, sell short after two up days", "Capital Preservation", "Long/Short", false,
          "[2 counted unstated choices (#339/#400)] A down (up) day is a lower (higher) close; the fill is at the second day's close and the trade ends at the next close. The book writes about sectors; sector ETFs (XLB, XLE, XLF, XLI, XLK, XLP, XLU, XLV, XLY) are the author's use.",
          &["F|Sectors rotate: look for them to recover after two down days or to sell off after two up days (p.219; PDF p.240)", "E|Buy at the close of the second down day, sell short at the close of the second up day (fill: our choice)", "X|Out at the next close (our choice: no exit is printed)"]),
    ];
    v.push(StrategyDef { id: ID, name: "First Hour Range Breaks: stop-entry beyond the first-hour range, stop 20% of range height, swing target (3:1 test)", group: "Survivalist Trading Strategies", session: 0,
        dir: "Long/Short", status: Status::NotTestable("Held (REV-1216b, R4 #339/#468 a): the card is coded and checked, but the printed rule leaves at least 6 details unstated and each needs an invented value: (1) 'a few cents' = 3 cents; (2) 'the last major swing' = a 2-bar fractal on 15-minute bars; (3) 'a tight trailing stop' = 0.5 x the initial risk; (4) 'already trending / not swinging back and forth' = no 5-minute swing high or no 5-minute swing low in the first hour; (5) 'the last two days' = the two previous sessions (a same-day swing would be a different rule); (6) the swing-target trades are also flat at the close, which the book states only for the trailing case. Also chosen: 20% inside the printed 15-20%, one trade a day, first side touched. Code kept in books/fmstk.rs for release review; page 147-148."), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Calculate the height of the first hour range\"; the range is the high and low of the first hour (09:30-10:30); stocks already trending at the end of the first hour and not swinging back and forth should not be traded (p.147-148)",
            "E|\"Buy when price rallies above the high of the first hour range, or sell short when it falls under the range low. Add a few cents to the upper and lower end of the range\" (p.147)",
            "X|Stop \"15% to 20% under the high for a breakout, or above the low for a breakdown\" of the range height; target = \"the last major swing in that direction\" of the last two days of 15-minute bars, else \"a tight trailing stop and get out at the close\"; take the trade only if the profit is at least three times the risk (p.147-148)",
        ],
        notes: NOTE, claim: None });
    v
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        ID => ("fmstk", "Farley First Hour Range Breaks", "first-hour range break, swing target"),
        YEAR_END => ("fmstk_season", "Farley calendar cycles", "year-end rally"),
        QUARTER => ("fmstk_season", "Farley calendar cycles", "quarter-end markup"),
        ROLL => ("fmstk_season", "Farley calendar cycles", "triple-witching rollover"),
        BOX => (BOX, "Rock and a hard place (Farley)", "between the 50 and 200 EMA"),
        VOLB => (VOLB, "Volume breakout (Farley)", "three times the volume through a level"),
        SQZ => (SQZ, "Squeeze breakout (Farley)", "contracted bands, heavy-volume break"),
        OBV => (OBV, "OBV at a key level (Farley)", "OBV breaks out first"),
        FIB => (FIB, "Fibonacci whipsaw (Farley)", "re-cross of the 62% retracement"),
        TIERS => (TIERS, "Pullback in three tiers (Farley)", "38, 50 and 62% buys"),
        VIXB => (VIXB, "VIX breakdown (Farley)", "VIX loses its 200 EMA"),
        FAILSQ => (FAILSQ, "Failure of a failure (Farley)", "second break of support"),
        HOLE => (HOLE, "Hole in the wall (Farley)", "unfilled gap against the trend"),
        RINSE => (RINSE, "Rinse job (Farley)", "false break of a range"),
        SMA8 => (SMA8, "Eight-day average short (Farley)", "rally capped by the 8 SMA"),
        PULL => (PULL, "First 50 EMA pullback (Farley)", "limit at the 50 EMA"),
        SECTOR => (SECTOR, "Two-day sector rotation (Farley)", "two days one way"),
        _ => return None,
    })
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        YEAR_END => return Some(vec![]),
        QUARTER => return Some(vec![p("before", "Sessions of the old quarter held (printed 4)", 4., 1., 8., 1.)]),
        ROLL => return Some(vec![p("trend", "Trend EMA, days (our choice)", 50., 10., 200., 10.)]),
        BOX => return Some(vec![p("box", "Sessions between the averages (printed 3)", 3., 2., 6., 1.), p("hold", "Sessions held after entry (our choice)", 10., 1., 40., 1.)]),
        VIXB => return Some(vec![p("near", "VIX low within this % of its 200 EMA counts as support (our choice)", 2., 0., 5., 0.5), p("within", "Sessions from support to breakdown (our choice)", 5., 1., 20., 1.), p("hold", "Sessions held (our choice)", 5., 1., 40., 1.)]),
        VOLB => return Some(vec![p("mult", "Volume times its 60-day average (printed 3)", 3., 1., 6., 0.5), p("wide", "Range above each of this many sessions (our choice)", 10., 3., 30., 1.), p("level", "Sessions of support and resistance (our choice)", 60., 10., 250., 5.)]),
        SQZ => return Some(vec![p("low", "Band width lowest of this many sessions (our choice)", 120., 20., 250., 10.), p("mult", "Volume times its 60-day average (our choice)", 2., 1., 5., 0.5)]),
        OBV => return Some(vec![p("level", "Sessions of the swing high or low (our choice)", 60., 10., 250., 5.), p("near", "Close within this % of the level (our choice)", 3., 0.5, 10., 0.5), p("hold", "Sessions held (our choice)", 10., 1., 40., 1.)]),
        FIB => return Some(vec![p("k", "Bars on each side of a swing pivot (our choice)", 5., 2., 20., 1.), p("life", "Sessions for the re-cross (our choice)", 20., 1., 60., 1.), p("buf", "Stop this % beyond the level (our choice)", 0.5, 0., 3., 0.25)]),
        TIERS => return Some(vec![p("k", "Bars on each side of a swing pivot (our choice)", 5., 2., 20., 1.), p("life", "Sessions before the order or position ends (our choice)", 40., 5., 120., 5.), p("stop", "Stop as a retracement fraction (printed near 0.70)", 0.70, 0.65, 0.80, 0.01)]),
        FAILSQ => return Some(vec![p("k", "Bars on each side of the support low (our choice)", 5., 2., 20., 1.), p("life", "Sessions for the second break (our choice)", 20., 2., 60., 1.)]),
        HOLE => return Some(vec![p("big", "Unfilled gap in 14-day average ranges (our choice)", 0.5, 0.1, 2., 0.1), p("trend", "Trend EMA, days (our choice)", 50., 10., 200., 10.), p("hold", "Sessions held at most (our choice)", 10., 1., 40., 1.)]),
        RINSE => return Some(vec![p("range", "Sessions of the range (our choice)", 20., 10., 60., 5.), p("quiet", "Sessions without a new range extreme (our choice)", 5., 1., 9., 1.), p("hold", "Sessions held (printed 3 to 5)", 5., 1., 10., 1.)]),
        SMA8 => return Some(vec![p("len", "Short average, days (printed 8)", 8., 3., 20., 1.), p("trend", "Trend EMA, days (our choice)", 50., 10., 200., 10.)]),
        PULL => return Some(vec![p("level", "Sessions of the breakout high (our choice)", 60., 10., 250., 5.), p("wait", "Sessions the order waits (our choice)", 60., 5., 250., 5.)]),
        SECTOR => return Some(vec![p("hold", "Sessions held (our choice)", 1., 1., 10., 1.)]),
        ID => {}
        _ => return None,
    }
    Some(vec![p("buf", "Entry buffer beyond the range, dollars (a few cents: 0.03)", 0.03, 0.01, 0.10, 0.01), p("sf", "Stop as a fraction of the range height (printed 0.15 to 0.20)", 0.20, 0.15, 0.20, 0.025),
              p("rr", "Minimum reward/risk (printed 3)", 3., 1., 5., 0.5), p("tr", "Tight trailing stop as a fraction of the initial risk", 0.5, 0.25, 1., 0.25)])
}

/// (first minute index, last minute index) of the n-minute bars of the session, counted from the open
fn slots(mins: &[Bar1], open: u16, n: u16) -> Vec<(usize, usize)> {
    let mut bars: Vec<(usize, usize)> = Vec::new();
    let mut slot = u16::MAX;
    for (j, b) in mins.iter().enumerate() {
        let s = (b.m - open) / n;
        if s != slot { slot = s; bars.push((j, j)); } else { bars.last_mut().unwrap().1 = j; }
    }
    bars
}
fn hl(mins: &[Bar1], (a, z): (usize, usize)) -> (f64, f64) {
    (mins[a..=z].iter().map(|b| b.h).fold(f64::MIN, f64::max), mins[a..=z].iter().map(|b| b.l).fold(f64::MAX, f64::min))
}

/// EMA seeded with the simple mean of the first n values; NaN inputs are skipped (the average carries over).
fn ema(v: &[f64], n: usize) -> Vec<f64> {
    let (mut sum, mut k, mut e) = (0., 0usize, f64::NAN);
    v.iter().map(|&q| {
        if q.is_finite() {
            if k < n { sum += q; k += 1; if k == n { e = sum / n as f64; } } else { e += (q - e) * 2. / (n as f64 + 1.); }
        }
        e
    }).collect()
}
fn ymd(d: &str) -> (u32, u32) { (d[5..7].parse().unwrap_or(0), d[8..10].parse().unwrap_or(0)) }
fn third_friday(d: &str) -> u32 { 1 + (4 - super::sctraub::weekday(&format!("{}-01", &d[..7]))).rem_euclid(7) as u32 + 14 }
/// Bar i is the session of calendar day `day` of its month, or the last one before it (holiday).
fn is_day(x: &Ctx, i: usize, day: u32) -> bool {
    let d = ymd(&x.r[i].date).1;
    d == day || (d < day && d + 4 > day && x.r.get(i + 1).is_some_and(|n| n.date[..7] != x.r[i].date[..7] || ymd(&n.date).1 > day))
}
fn last_of_quarter(x: &Ctx, i: usize) -> bool {
    ymd(&x.r[i].date).0 % 3 == 0 && x.r.get(i + 1).is_some_and(|n| n.date[..7] != x.r[i].date[..7])
}

fn daily(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (o, h, c) = (&x.o, &x.h, &x.c);
    let ma = match id { ROLL => ema(c, g("trend", 50.).round().max(2.) as usize), BOX => ema(c, 200), VIXB => ema(&x.vix.close, 200), _ => vec![] };
    let e50 = if id == BOX { ema(c, 50) } else { vec![] };
    let n = |k: &str, d: f64| g(k, d).round().max(1.) as usize;
    let (mut out, mut cur): (Vec<Trade>, Option<Trade>) = (vec![], None);
    for i in from.max(8)..=to {
        let (m, _) = ymd(&x.r[i].date);
        if let Some(t) = cur.take() {
            let e = t.legs[0].i;
            let why = match id {
                YEAR_END => (m == 12 && is_day(x, i, third_friday(&x.r[i].date))).then_some("December triple witching (close)"),
                QUARTER => last_of_quarter(x, i - 1).then_some("first session of the new quarter (close)"),
                ROLL => is_day(x, i, third_friday(&x.r[i].date)).then_some("triple witching Friday (close)"),
                BOX if c[i] < ma[i] => Some("close below the 200 EMA"),
                _ => (i >= e + n("hold", if id == BOX { 10. } else { 5. })).then_some("holding period (close)"),
            };
            match why { Some(w) => out.push(finish(t, i, c[i], i, w)), None => cur = Some(t) }
            continue;
        }
        let at_close = |dir: f64| Some(new_trade(dir, i, c[i], "close", i));
        cur = match id {
            YEAR_END if i < to && m == 11 && is_day(x, i, third_friday(&x.r[i].date)) => at_close(1.),
            QUARTER => {
                // the calendar (where the quarter ends) is known in advance; no price after bar i is read
                let k = n("before", 4.);
                if i < to && i + k < x.r.len() && last_of_quarter(x, i + k) { at_close(1.) } else { None }
            }
            ROLL if i < to && m % 3 == 0 && is_day(x, i, third_friday(&x.r[i].date) - 9) => {
                if c[i] > ma[i] { at_close(1.) } else if c[i] < ma[i] { at_close(-1.) } else { None }
            }
            BOX => {
                let k = n("box", 3.);
                let buy = h[i - 1].max(h[i - 2]);
                if i > k && (i - k..i).all(|j| c[j] > ma[j] && c[j] < e50[j]) && h[i] >= buy {
                    let (px, kind) = if o[i] > buy { (o[i], "open") } else { (buy, "stop") };
                    let t = new_trade(1., i, px, kind, i - 1);
                    if c[i] < ma[i] { out.push(finish(t, i, c[i], i, "close below the 200 EMA")); None } else { Some(t) }
                } else { None }
            }
            VIXB if i < to => {
                let (v, low, near) = (&x.vix.close, &x.vix.low, 1. + g("near", 2.) / 100.);
                let holds = |j: usize| low[j] <= ma[j] * near && v[j] >= ma[j];
                let mut found = false;
                if v[i] < ma[i] {
                    for j in (i.saturating_sub(n("within", 5.)).max(1)..i).rev() {
                        if holds(j) && holds(j - 1) { found = true; break; }
                        if v[j] < ma[j] { break; }
                    }
                }
                if found { at_close(1.) } else { None }
            }
            _ => None,
        };
    }
    mark_open(&mut out, cur, x, to);
    out
}

/// Volume, squeeze and OBV cards: a signal at the close of bar i, filled there.
fn flow(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    if !x.has_volume { return vec![]; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let n = |k: &str, d: f64| g(k, d).round().max(2.) as usize;
    let (h, l, c) = (&x.h, &x.l, &x.c);
    let vol: Vec<f64> = x.r.iter().map(|r| r.volume.filter(|q| q.is_finite() && *q >= 0.).unwrap_or(0.)).collect();
    let max = |v: &[f64]| v.iter().copied().fold(f64::MIN, f64::max);
    let min = |v: &[f64]| v.iter().copied().fold(f64::MAX, f64::min);
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    let mut obv = vec![0.; c.len()];
    for i in 1..c.len() { obv[i] = obv[i - 1] + if c[i] > c[i - 1] { vol[i] } else if c[i] < c[i - 1] { -vol[i] } else { 0. }; }
    // Bollinger (20, 2), population deviation: (middle, upper, width)
    let bb: Vec<(f64, f64, f64)> = (0..c.len()).map(|i| {
        if i < 19 { return (f64::NAN, f64::NAN, f64::NAN); }
        let w = &c[i - 19..=i];
        let m = mean(w);
        let sd = (w.iter().map(|q| (q - m) * (q - m)).sum::<f64>() / 20.).sqrt();
        (m, m + 2. * sd, 4. * sd / m)
    }).collect();
    let start = match id { VOLB => n("level", 60.).max(60).max(n("wide", 10.)), OBV => n("level", 60.) + 1, _ => n("low", 120.) + 25 };
    let (mut out, mut cur): (Vec<Trade>, Option<(Trade, f64)>) = (vec![], None);
    for i in from.max(start)..=to {
        if let Some((t, level)) = cur.take() {
            let why = match id {
                VOLB => (t.dir * (c[i] - level) < 0.).then_some("close back through the level"),
                SQZ => (c[i] < bb[i].0).then_some("close below the 20-day average"),
                _ => (i >= t.legs[0].i + n("hold", 10.)).then_some("holding period (close)"),
            };
            match why { Some(w) => out.push(finish(t, i, c[i], i, w)), None => cur = Some((t, level)) }
            continue;
        }
        if i >= to { continue; }
        let sig: Option<(f64, f64)> = match id {
            VOLB => {
                let (k, w) = (n("level", 60.), n("wide", 10.));
                let wide = (i - w..i).all(|j| h[i] - l[i] > h[j] - l[j]);
                let avg = mean(&vol[i - 60..i]);
                if !(wide && avg > 0. && vol[i] >= g("mult", 3.) * avg) { None }
                else if c[i] > max(&h[i - k..i]) { Some((1., max(&h[i - k..i]))) }
                else if c[i] < min(&l[i - k..i]) { Some((-1., min(&l[i - k..i]))) } else { None }
            }
            SQZ => {
                let k = n("low", 120.);
                let tight = (i - 5..i).any(|j| bb[j].2 <= min(&bb.iter().take(j + 1).skip(j + 1 - k).map(|b| b.2).collect::<Vec<_>>()));
                let avg = mean(&vol[i - 60..i]);
                (tight && avg > 0. && vol[i] >= g("mult", 2.) * avg && c[i] > bb[i].1).then_some((1., 0.))
            }
            _ => {
                let (k, near) = (n("level", 60.), g("near", 3.) / 100.);
                let (hi, lo) = (max(&h[i - k..i]), min(&l[i - k..i]));
                if obv[i] > max(&obv[i - k..i]) && c[i] <= hi && c[i] >= hi * (1. - near) { Some((1., 0.)) }
                else if obv[i] < min(&obv[i - k..i]) && c[i] >= lo && c[i] <= lo * (1. + near) { Some((-1., 0.)) } else { None }
            }
        };
        cur = sig.map(|(d, level)| (new_trade(d, i, c[i], "close", i), level));
    }
    mark_open(&mut out, cur.map(|c| c.0), x, to);
    out
}

/// Bar j is the high (up) or low of the k bars on each side of it.
fn pivot(v: &[f64], j: usize, k: usize, up: bool) -> bool {
    j >= k && j + k < v.len() && (j - k..=j + k).all(|q| q == j || if up { v[j] > v[q] } else { v[j] < v[q] })
}

fn fib(x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (k, life, buf) = (g("k", 5.).round().max(1.) as usize, g("life", 20.).round() as usize, g("buf", 0.5) / 100.);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    // last confirmed pivot high and low (price, bar); one armed setup per swing
    let (mut ph, mut pl): (Option<(f64, usize)>, Option<(f64, usize)>) = (None, None);
    // (direction of the trade, 62% level, target, bar of the break)
    let mut arm: Option<(f64, f64, f64, Option<usize>)> = None;
    let (mut out, mut cur): (Vec<Trade>, Option<(Trade, f64, f64)>) = (vec![], None);
    for i in from..=to {
        if i >= k {
            let j = i - k; // confirmed at the close of bar i
            if pivot(h, j, k, true) { ph = Some((h[j], j)); if let Some((low, lj)) = pl { if lj < j && h[j] > low { arm = Some((1., h[j] - 0.618 * (h[j] - low), h[j], None)); } } }
            if pivot(l, j, k, false) { pl = Some((l[j], j)); if let Some((high, hj)) = ph { if hj < j && high > l[j] { arm = Some((-1., l[j] + 0.618 * (high - l[j]), l[j], None)); } } }
        }
        if let Some((t, stop, target)) = cur.take() {
            let d = t.dir;
            let (adverse, best) = if d > 0. { (l[i], h[i]) } else { (h[i], l[i]) };
            if d * (o[i] - stop) <= 0. { out.push(finish(t, i, o[i], i, "stop at open")); }
            else if d * (o[i] - target) >= 0. { out.push(finish(t, i, o[i], i, "target at open")); }
            else if d * (adverse - stop) <= 0. { out.push(finish(t, i, stop, i, "stop")); }
            else if d * (best - target) >= 0. { out.push(finish(t, i, target, i, "target")); }
            else { cur = Some((t, stop, target)); }
            continue;
        }
        let Some((d, level, target, broke)) = arm else { continue };
        // long: an upswing pulled back under its 62% level and jumps back above it; short mirrored
        let through = d * (c[i] - level) < 0.;
        match broke {
            None if through => arm = Some((d, level, target, Some(i))),
            Some(b) if i - b > life => arm = None,
            Some(_) if !through && i < to => {
                arm = None;
                if d * (target - c[i]) > 0. { cur = Some((new_trade(d, i, c[i], "close", i), level * (1. - d * buf), target)); }
            }
            _ => {}
        }
    }
    mark_open(&mut out, cur.map(|c| c.0), x, to);
    out
}

fn tiers(x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (k, life, sf) = (g("k", 5.).round().max(1.) as usize, g("life", 40.).round() as usize, g("stop", 0.70));
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut low: Option<(f64, usize)> = None;
    // armed swing: (top, height, bar armed)
    let mut arm: Option<(f64, f64, usize)> = None;
    let mut cur: Option<(Trade, f64, f64)> = None; // (trade, top, height)
    let mut out = Vec::new();
    for i in from..=to {
        if cur.is_none() {
            if let Some((top, size, a)) = arm {
                if h[i] >= top && !(o[i] <= top - 0.382 * size) || i - a > life { arm = None; }
            }
        }
        let had = cur.as_ref().map_or(0, |t| t.0.legs.len());
        if let Some((top, size)) = cur.as_ref().map(|t| (t.1, t.2)).or(arm.map(|a| (a.0, a.1))) {
            for (n, (f, w)) in [(0.382, 0.25), (0.5, 0.25), (0.618, 0.5)].into_iter().enumerate() {
                let px = top - f * size;
                if n < cur.as_ref().map_or(0, |t| t.0.legs.len()) || l[i] > px { continue; }
                let fill = o[i].min(px);
                let leg = Leg { i, px: fill, w };
                match cur.as_mut() {
                    Some(t) => t.0.legs.push(leg),
                    None => { let mut t = new_trade(1., i, fill, "limit", i.saturating_sub(1)); t.legs = vec![leg]; cur = Some((t, top, size)); }
                }
            }
        }
        if let Some((t, top, size)) = cur.take() {
            arm = None;
            let first = t.legs[0].i;
            let stop = top - sf * size;
            let filled = t.legs.len() == 3;
            let fresh = t.legs.len() > had; // filled something today
            let exit = if filled && !fresh && o[i] <= stop { Some((o[i], "stop at open")) }
                else if filled && l[i] <= stop { Some((if fresh { o[i].min(stop) } else { stop }, "stop")) }
                else if h[i] >= top && (i > first && !fresh || o[i] <= t.legs.last().unwrap().px) { Some((o[i].max(top), "target")) }
                else if i >= first + life { Some((c[i], "time limit (close)")) }
                else { None };
            match exit { Some((px, why)) => out.push(finish(t, i, px, i, why)), None => cur = Some((t, top, size)) }
        }
        if i >= k {
            let j = i - k;
            if pivot(l, j, k, false) { low = Some((l[j], j)); }
            if cur.is_none() && pivot(h, j, k, true) {
                if let Some((lo, lj)) = low {
                    // the pullback must not already be past the first tier at the confirmation close
                    if lj < j && h[j] > lo && c[i] > h[j] - 0.382 * (h[j] - lo) { arm = Some((h[j], h[j] - lo, i)); }
                }
            }
        }
    }
    mark_open(&mut out, cur.map(|c| c.0), x, to);
    out
}

/// A close on the average is neither above nor below it, whatever the float sum rounds to.
const TIE: f64 = 1e-9;

/// Batch 3 cards: close signals, except the pullback card's resting limit.
fn setups(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let n = |k: &str, d: f64| g(k, d).round().max(1.) as usize;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let max = |v: &[f64]| v.iter().copied().fold(f64::MIN, f64::max);
    let min = |v: &[f64]| v.iter().copied().fold(f64::MAX, f64::min);
    let ma = match id { HOLE => ema(c, n("trend", 50.)), SMA8 => ema(c, n("trend", 50.)), PULL => ema(c, 50), _ => vec![] };
    let len = n("len", 8.);
    let sma = |i: usize| c[i + 1 - len..=i].iter().sum::<f64>() / len as f64;
    let start = match id { FAILSQ => 1, HOLE => n("trend", 50.).max(15), RINSE => n("range", 20.), SMA8 => n("trend", 50.).max(len), PULL => n("level", 60.).max(50), _ => 2 };
    // support (FAILSQ): level, phase 0 waiting, 1 broken, 2 squeezed back; bar of the first break
    let (mut sup, mut phase, mut broke) = (f64::NAN, 0u8, 0usize);
    // PULL: (bar of the last breakout, high since it)
    let mut arm: Option<(usize, f64)> = None;
    let (mut out, mut cur): (Vec<Trade>, Option<(Trade, f64)>) = (vec![], None);
    let first = if id == FAILSQ || id == PULL { start } else { from.max(start) };
    for i in first..=to {
        if let Some((t, level)) = cur.take() {
            let (e, d) = (t.legs[0].i, t.dir);
            let exit = match id {
                FAILSQ => (c[i] > level).then_some((c[i], "close back above support")),
                HOLE => if d * (c[i] - level) < 0. { Some((c[i], "gap filled (close)")) } else { (i >= e + n("hold", 10.)).then_some((c[i], "holding period (close)")) },
                SMA8 => (c[i] > sma(i) + TIE).then_some((c[i], "close above the short average")),
                PULL => if o[i] >= level { Some((o[i], "target at open")) } else if h[i] >= level { Some((level, "target")) } else { (c[i] < ma[i]).then_some((c[i], "close below the 50 EMA")) },
                _ => (i >= e + n("hold", if id == RINSE { 5. } else { 1. })).then_some((c[i], "holding period (close)")),
            };
            match exit { Some((px, why)) => out.push(finish(t, i, px, i, why)), None => cur = Some((t, level)) }
            if id == FAILSQ { phase = 0; sup = f64::NAN; }
            continue;
        }
        let at_close = |dir: f64, level: f64| (i >= from && i < to).then(|| (new_trade(dir, i, c[i], "close", i), level));
        match id {
            FAILSQ => {
                let k = n("k", 5.);
                if phase > 0 && i - broke > n("life", 20.) { phase = 0; sup = f64::NAN; }
                if phase == 0 && c[i] < sup { phase = 1; broke = i; }
                else if phase == 1 && c[i] > sup { phase = 2; }
                else if phase == 2 && c[i] < sup { cur = at_close(-1., sup); phase = 0; sup = f64::NAN; }
                if phase == 0 && i >= k && pivot(l, i - k, k, false) && c[i] >= l[i - k] { sup = l[i - k]; }
            }
            HOLE => {
                let range = (i - 14..i).map(|j| h[j] - l[j]).sum::<f64>() / 14.;
                let big = g("big", 0.5) * range;
                if c[i - 1] > ma[i - 1] && h[i] < l[i - 1] && l[i - 1] - h[i] >= big && big > 0. { cur = at_close(-1., l[i - 1]); }
                else if c[i - 1] < ma[i - 1] && l[i] > h[i - 1] && l[i] - h[i - 1] >= big && big > 0. { cur = at_close(1., h[i - 1]); }
            }
            RINSE => {
                let (k, q) = (n("range", 20.), n("quiet", 5.));
                let q = q.min(k - 1);
                let (hi, lo) = (max(&h[i - k..i]), min(&l[i - k..i]));
                if max(&h[i - q..i]) < hi && min(&l[i - q..i]) > lo {
                    let (under, over) = (l[i] < lo && c[i] > lo, h[i] > hi && c[i] < hi);
                    if under && h[i] <= hi { cur = at_close(1., 0.); } else if over && l[i] >= lo { cur = at_close(-1., 0.); }
                }
            }
            SMA8 => { if c[i] < ma[i] && h[i] >= sma(i) - TIE && c[i] < sma(i) - TIE { cur = at_close(-1., 0.); } }
            PULL => {
                if let Some((b, peak)) = arm {
                    let px = ma[i - 1];
                    if i - b > n("wait", 60.) { arm = None; }
                    else if l[i] <= px {
                        arm = None; // only the first return counts
                        if i >= from {
                            let (fill, kind) = if o[i] < px { (o[i], "open") } else { (px, "limit") };
                            let t = new_trade(1., i, fill, kind, i - 1);
                            if c[i] < ma[i] { out.push(finish(t, i, c[i], i, "close below the 50 EMA")); } else { cur = Some((t, peak)); }
                            continue;
                        }
                    } else { arm = Some((b, peak.max(h[i]))); }
                }
                if c[i] > max(&h[i - n("level", 60.)..i]) && c[i] > ma[i] { arm = Some((i, h[i])); }
            }
            _ => {
                if c[i] < c[i - 1] && c[i - 1] < c[i - 2] { cur = at_close(1., 0.); }
                else if c[i] > c[i - 1] && c[i - 1] > c[i - 2] { cur = at_close(-1., 0.); }
            }
        }
    }
    mark_open(&mut out, cur.map(|c| c.0), x, to);
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if from >= to || to >= x.r.len() { return None; }
    match id { VOLB | SQZ | OBV => return Some(flow(id, x, from, to, p)), FIB => return Some(fib(x, from, to, p)), TIERS => return Some(tiers(x, from, to, p)), _ => {} }
    if SETUPS.contains(&id) { return Some(setups(id, x, from, to, p)); }
    if DAILY.contains(&id) { return Some(daily(id, x, from, to, p)); }
    if id != ID { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (buf, sf, rr, tr) = (g("buf", 0.03), g("sf", 0.20), g("rr", 3.), g("tr", 0.5));
    let Some(mm) = x.minutes else { return Some(vec![]) };
    let mut out = Vec::new();
    for i in from.max(2)..=to {
        let (date, ticker) = (&x.r[i].date, &x.r[i].ticker);
        let open = session_open(ticker, date);
        let day = |d: &str| -> Option<Vec<Bar1>> { let v: Vec<Bar1> = mm.day(d)?.into_iter().filter(|b| b.m >= open).collect(); if v.is_empty() { None } else { Some(v) } };
        let Some(mins) = day(date) else { continue };
        let first: Vec<usize> = (0..mins.len()).filter(|&j| mins[j].m < open + 60).collect();
        let Some(&fe) = first.last() else { continue };
        if mins[fe].m < open + 55 { continue; } // the first hour must be complete
        let (hi, lo) = hl(&mins, (0, fe));
        let h = hi - lo;
        if h <= 0. { continue; }
        // trending filter: 5-minute swing high and swing low inside the first hour
        let b5 = slots(&mins[..=fe], open, 5);
        let (mut sh, mut sl) = (false, false);
        for k in 1..b5.len().saturating_sub(1) {
            let (hk, lk) = hl(&mins, b5[k]); let (hp, lp) = hl(&mins, b5[k - 1]); let (hn, ln) = hl(&mins, b5[k + 1]);
            if hk > hp && hk > hn { sh = true; }
            if lk < lp && lk < ln { sl = true; }
        }
        if !(sh && sl) { continue; }
        // 15-minute swing highs/lows of the two previous sessions, oldest first (2-bar fractal inside each session)
        let mut swh: Vec<f64> = Vec::new(); let mut swl: Vec<f64> = Vec::new();
        let mut ok = true;
        for back in [2usize, 1] {
            let Some(pm) = day(&x.r[i - back].date) else { ok = false; break };
            let b15 = slots(&pm, open, 15);
            for k in 2..b15.len().saturating_sub(2) {
                let (hk, lk) = hl(&pm, b15[k]);
                let nb: Vec<(f64, f64)> = [k - 2, k - 1, k + 1, k + 2].iter().map(|&q| hl(&pm, b15[q])).collect();
                if nb.iter().all(|&(a, _)| hk > a) { swh.push(hk); }
                if nb.iter().all(|&(_, b)| lk < b) { swl.push(lk); }
            }
        }
        if !ok { continue; }
        let (up, dn) = (hi + buf, lo - buf);
        // first touch after the first hour
        let mut entry: Option<(usize, f64, f64)> = None; // (minute, dir, fill)
        for j in fe + 1..mins.len() {
            let (bu, bd) = (mins[j].h >= up, mins[j].l <= dn);
            if bu && bd { break; }
            if bu { entry = Some((j, 1., mins[j].o.max(up))); break; }
            if bd { entry = Some((j, -1., mins[j].o.min(dn))); break; }
        }
        let Some((f, dir, ep)) = entry else { continue };
        let stop = if dir > 0. { hi - sf * h } else { lo + sf * h };
        let risk = (ep - stop) * dir;
        if risk <= 0. { continue; }
        let swing = if dir > 0. { swh.last().copied().filter(|&s| s > ep) } else { swl.last().copied().filter(|&s| s < ep) };
        if let Some(t) = swing { if (t - ep) * dir < rr * risk { continue; } }
        let mut best = ep;
        let mut st = stop;
        let mut done: Option<(f64, &str)> = None;
        // the entry minute is tested too (REV-1216b): adverse level first, then the target; inside the entry minute the stop fills at its level
        for (q, b) in mins[f..].iter().enumerate() {
            let em = q == 0;
            let (hs, ht) = if dir > 0. { (b.l <= st, swing.map_or(false, |t| b.h >= t)) } else { (b.h >= st, swing.map_or(false, |t| b.l <= t)) };
            if hs { done = Some((if em { st } else if dir > 0. { b.o.min(st) } else { b.o.max(st) }, "stop")); break; }
            if ht { let t = swing.unwrap(); done = Some((if em { t } else if dir > 0. { b.o.max(t) } else { b.o.min(t) }, "target")); break; }
            if swing.is_none() {
                best = if dir > 0. { best.max(b.h) } else { best.min(b.l) };
                let trail = best - dir * tr * risk;
                if (trail - st) * dir > 0. { st = trail; }
            }
        }
        let (xp, why) = match done { Some((px, w)) => (px, w), None => (mins[mins.len() - 1].c, "day end") };
        out.push(day_trade(dir, i, ep, i, xp, why, "stop", false));
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn fmstk_batch2_trades_are_ordered() {
        let r = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&r, &r, &[]);
        for id in [VOLB, SQZ, OBV, FIB, TIERS] {
            let t = run(id, &x, 0, r.len() - 1, &Params::new()).unwrap();
            for w in t.windows(2) { assert!(w[1].legs[0].i >= w[0].exit_i, "{id} {w:?}"); }
            for q in &t { assert!(q.exit_i >= q.legs[0].i && q.legs.iter().map(|l| l.w).sum::<f64>() <= 1.0 + 1e-9, "{id} {q:?}"); }
        }
    }
    #[test]
    fn fmstk_daily_calendar_cards() {
        let r = super::super::sctraub::tests::bars(800);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(YEAR_END, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() >= 2 && &t[0].legs[0].px == &x.c[t[0].legs[0].i] && r[t[0].legs[0].i].date == "2001-11-16" && r[t[0].exit_i].date == "2001-12-21", "{t:?}");
        let q = run(QUARTER, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(r[q[0].legs[0].i].date == "2001-03-26" && r[q[0].exit_i].date == "2001-04-02", "{q:?}");
        let w = run(ROLL, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(w.iter().all(|t| r[t.legs[0].i].date[8..] < *"14" && t.exit_i > t.legs[0].i), "{w:?}");
    }
    use super::*;
    #[test]
    fn fmstk_without_minutes_is_empty() {
        let r = super::super::sctraub::tests::bars(300);
        let x = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
    }
}
