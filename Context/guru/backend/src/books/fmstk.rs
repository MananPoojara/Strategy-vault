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
const CGAP: &str = "fmstk_cont_gap";
const WRANGE: &str = "fmstk_weekly_range";
const STEALTH: &str = "fmstk_stealth_break";
pub const RS: &str = "fmstk_rs_list";
pub const RS_ONLY: &str = "Runs on a stock basket only: the scan keeps the stocks near their 52-week high or low and ranks them against each other by distance from the 200-day average (p.79-80).";
const PULL: &str = "fmstk_ema50_pullback";
const SECTOR: &str = "fmstk_sector_two_days";
const SETUPS: [&str; 6] = [FAILSQ, HOLE, RINSE, SMA8, PULL, SECTOR];
pub const DAILY: [&str; 18] = [WRANGE, CGAP, YEAR_END, QUARTER, ROLL, BOX, VIXB, VOLB, SQZ, OBV, FIB, TIERS, FAILSQ, HOLE, RINSE, SMA8, PULL, SECTOR];
// R4 #1194 batch 4 (lane K2, 1 Jan 2027): day cards on 1-minute bars, SPY and NIFTY FUT1. Reference authors/conv-1123/k2fm/ref4.py.
const FIRST: &str = "fmstk_first_session";
const FHFAIL: &str = "fmstk_fh_failure";
const RBREAK: &str = "fmstk_reverse_break";
const FOF: &str = "fmstk_failure_of_failure";
const ELEVEN: &str = "fmstk_eleven_am";
pub const DAY: [&str; 6] = [STEALTH, FIRST, FHFAIL, RBREAK, FOF, ELEVEN];
/// SPY minutes and NIFTY FUT1 only (intraday_ep::K6_SPY and fut1 lists name the same ids).
pub const MINUTE: [&str; 7] = [STEALTH, ID, FIRST, FHFAIL, RBREAK, FOF, ELEVEN];
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| DAILY.contains(&def.id) || def.id == RS,
    label: "Farley writes about the US indices, their ETFs and futures and liquid US stocks; runs on other series, India included, are a declared application, not the author's test.",
    basis: "Farley, The Master Swing Trader Toolkit (2010), R4 #1194: the pages of each card read by the coding lane, own reference authors/conv-1123/k2fm/ref.py.",
};

const NOTE: &str = "[4 counted unstated choices (#339/#400), reopened by R4 #1194] Printed: the range is the first hour, the entry a few cents beyond it at any later time, the stop 15% to 20% of the range height inside the range edge (the printed 15% is the default), the target the last major swing of the last two days of 15-minute bars or else a tight trailing stop, out at the close, a profit of at least three times the risk, no already-trending stocks. Ours: (1) a few cents is 3 cents; (2) a major swing is a 15-minute bar beyond the two bars on each side, used only when beyond the entry; (3) the tight trail is half the initial risk behind the best price; (4) already trending means no 5-minute swing high or low in the first hour. One trade a day, first side touched, both sides in one minute = no trade, stop before target in one minute. SPY minutes and NIFTY 50 futures minutes only; no costs.";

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
          "[4 counted unstated choices (#339/#400)] A downtrend is a close below the 50-day EMA; the trigger is a session that reaches the 8-day SMA and closes back under it; the fill is at that close; the cover at the first close above the 8-day SMA is our reading of the eBay example, which covers for the calendar and the index low and only describes the later close above the average.",
          &["F|A downtrend in which the eight-day SMA acts as stubborn resistance (p.289, Figure 12.3; PDF p.310)", "E|Sell short at the close of a session that tests the average and fails under it (trend test, trigger and fill: our choices)", "X|Cover at the first close above the 8-day SMA (our reading of the eBay example)"]),
        d(PULL, "First pullback to the 50-day EMA after a new breakout", "Survivalist Trading Strategies", "Long", false,
          "[3 counted unstated choices (#339/#400)] A new breakout is a close above the high of the 60 sessions before and above the 50-day EMA; the order waits up to 60 sessions; the exit (first close under the average, or the high made after the breakout) is ours. The limit is the prior session's average. The target is not taken on the fill day. The 60-minute reversal form of entry is not coded. Options, all off by default, add the book's general advice on filters, stops and exits.",
          &["F|A new breakout, later thrown back to the 50-day EMA; this can take days or weeks (p.133; PDF p.154)", "E|Buy as the selloff hits the average: limit at the 50-day EMA, a gap below fills at the open (p.133)", "X|Out at the first close below the average, or at the post-breakout high (our choice: no exit is printed)"]),
        d(CGAP, "Continuation gap limit: buy the first return into a gap at the middle of a three-wave move", "Mastering the Intraday Market", "Long/Short", false,
          "[4 counted unstated choices (#339/#400)] Printed: three distinct trend waves, a gap around the 50% level of the whole move, a limit order inside the gap, a bounce of at least 38% of the countertrend wave. Ours: (1) a wave is a new 5-bar swing high inside the 120 sessions after the lowest low; (2) around means within 10% of the move from its middle; (3) the limit is in the middle of the gap; (4) the stop is a close through the far side of the gap. Shorts mirrored. The defensive entry (wait for a strong turn) is not coded.",
          &["F|Three distinct trend waves and an unfilled gap around the 50% level of the move: the continuation gap (p.247; PDF p.268)", "E|Limit order inside the gap, filled on the first return; a gap through fills at the open (p.248)", "X|Out at a 38% retracement of the countertrend wave (p.19-20), or on a close through the gap (our choice)"]),
        d(RS, "Relative strength list: stocks near 52-week highs or lows ranked against the 200-day average", "Cycles, Shocks, and Seasonality", "Long/Short", false,
          "[4 counted unstated choices (#339/#400)] Basket only. Printed: keep the top 25% by percent of the 52-week high (strength) or the bottom 25% by percent of the 52-week low (weakness), then sort by percent above or below the 200-day average, EMA preferred; the lists can be rebuilt every day. The author calls the scan a starting point and prints no order, so the trade is our reading. Our choices: 20 stocks per side; rebuilt at the last close of the month; a stock is sold or covered when it is no longer on its list; orders fill at the next open.",
          &["F|Strength list: the stocks in the top 25% by (1+(close-52-week high)/52-week high)x100 (p.80)", "F|Weakness list: the bottom 25% by (1+(close-52-week low)/52-week low)x100 (p.80)", "F|Sort by (close-200-day EMA)/200-day EMA x100 (p.79)", "E|At the month-end close buy the 20 strongest above the average and short the 20 weakest below it, at the next open (our reading)", "X|Leave at the next open after a month end at which the stock is not on its list (our reading)"]),
        d(WRANGE, "Weekly range after a breakout: three reduced buys in the lower half", "Positions, Markets, and Trading Styles", "Long", false,
          "[4 counted unstated choices (#339/#400)] Printed: a weekly breakout, then a sideways range, three reduced-size buys over weeks in its lower half (75, 74, 73 against support 73), a stop just under the range (near 72). The spacing (support, a quarter and a half of the range above it) and the stop a quarter of the range under support follow that example. Ours: (1) a breakout is a weekly close above the high of the 52 weeks before; (2) the range is set when 3 full weeks pass without a lower low; (3) the orders wait 12 weeks; (4) the exit is the top of the range.",
          &["F|A weekly breakout that rallies and drops into a trading range (p.194; PDF p.215)", "E|Three equal limit buys in the lower half of the range, down to support (p.194)", "X|Stop just under the range (p.194); out at the range top (our choice)"]),
        d(STEALTH, "Stealth breakout: a slow creep of small 15-minute bars into a level, entered as it breaks", "Mastering the Intraday Market", "Long/Short", false,
          "[4 counted unstated choices (#339/#400)] Printed: a level price failed to pass several times in the last three to five sessions, a slow crawl of small 15-minute bars with no pullback, entry as it expands through. Five sessions; twice is several. Ours: (1) a session tests the level when its extreme is within 0.25% of it; (2) the crawl is 3 bars, each no wider than the average 15-minute bar of those sessions, with no lower low; (3) the stop is the start of the crawl; (4) out at the close. Shorts mirrored. SPY and NIFTY 50 futures minutes only; no costs.",
          &["F|Price creeps toward a level it failed to exceed several times in the last three to five sessions, in small bars with no pullback (p.230; PDF p.251)", "E|Stop order at the level as price expands through it (p.230)", "X|Stop at the start of the crawl, out at the close (our choices)"]),
        d(SECTOR, "Sector rotation: buy after two down days, sell short after two up days", "Capital Preservation", "Long/Short", false,
          "[2 counted unstated choices (#339/#400)] A down (up) day is a lower (higher) close; the fill is at the second day's close and the trade ends at the next close. The book writes about sectors; sector ETFs (XLB, XLE, XLF, XLI, XLK, XLP, XLU, XLV, XLY) are the author's use.",
          &["F|Sectors rotate: look for them to recover after two down days or to sell off after two up days (p.219; PDF p.240)", "E|Buy at the close of the second down day, sell short at the close of the second up day (fill: our choice)", "X|Out at the next close (our choice: no exit is printed)"]),
        d(FIRST, "First session of the month: join a steady early rise and hold to the close", "Mastering the Intraday Market", "Long", false,
          "[4 counted unstated choices (#339/#400)] The rise is judged at 10:30; steady means the first hour closes above the open with at most one 5-minute close under the prior bar's low; the buy is at that minute's close. No stop is printed and none is added; out at the close. SPY minutes and NIFTY 50 futures minutes only; no costs.",
          &["F|The first session of a new month or quarter keeps a positive bias; steady rallies with few or no pullbacks can be ridden to the closing bell (p.59; PDF p.80)", "E|Buy at the 10:30 close when the first hour rose with at most one pullback (time, pullback test and fill: our choices)", "X|Out at the closing bell (p.59)"]),
        d(FHFAIL, "Failed first-hour breakout: the index leaves the range and falls back inside", "Mastering the Intraday Market", "Long/Short", false,
          "[4 counted unstated choices (#339/#400)] The first break of the first-hour range must fail within 30 minutes: a minute close back inside; the fill is at that close, the stop at the extreme of the excursion, the exit at the close. SPY minutes and NIFTY 50 futures minutes only; no costs.",
          &["F|A downside swing often follows when index futures break above the first-hour range, chop for a few minutes and fall back; real rallies often start after a breakdown (p.244-245; PDF p.265-266)", "E|Trade back inside at the first minute close within the range (time limit and fill: our choices)", "X|Stop at the excursion extreme, else out at the close (our choices)"]),
        d(RBREAK, "Reverse break line: after a gap, a break toward the prior close runs to the gap fill line", "Mastering the Intraday Market", "Long/Short", false,
          "[3 counted unstated choices (#339/#400)] A gap is an open more than 0.25% from the prior close and still open after the first hour; a resting order at the range side nearest the prior close trades toward it (skipped when the price is already past it); no stop is printed, out at the close if the prior close is not reached. SPY minutes and NIFTY 50 futures minutes only; no costs.",
          &["F|After a gap the first-hour range side nearest the gap fill line is the reverse break line; breaking it is likely to accelerate price to the prior close (p.259-260; PDF p.280-281)", "E|Stop order at the reverse break line, against the gap (smallest gap and fill: our choices)", "X|Target the prior close, else out at the close"]),
        d(FOF, "Failure of a failure: back across the reverse break line, with the gap", "Mastering the Intraday Market", "Long/Short", false,
          "[3 counted unstated choices (#339/#400)] Same gap test; a minute must close beyond the reverse break line, a later one must close back across it (the fill); the stop is 0.1% beyond the line, the target the gap day's high (low) so far, else out at the close. SPY minutes and NIFTY 50 futures minutes only; no costs.",
          &["F|When price pushes back across the reverse break line it sets up a retest of the high after an up gap or the low after a down gap (p.260; PDF p.281)", "E|Buy (sell short) at the first minute close back across the line, with the gap (fill: our choice)", "X|Stop just beyond the line, target the day's high or low (stop distance: our choice)"]),
        d(ELEVEN, "11 a.m. countertrend: trade against the morning direction 90 minutes after the open", "Mastering the Intraday Market", "Long/Short", false,
          "[3 counted unstated choices (#339/#400)] Any move from the open counts as a direction; the fill is at the 11:00 (NIFTY 10:45) minute close; no stop is printed, out at the close. SPY minutes and NIFTY 50 futures minutes only; no costs.",
          &["F|Intraday price tends to reverse direction about 90 minutes after the open (p.313, glossary; PDF p.334)", "E|At 11:00 (NIFTY 10:45) trade against the direction from the open (size of the move and fill: our choices)", "X|Out at the close (our choice)"]),
    ];
    v.push(StrategyDef { id: ID, name: "First Hour Range Breaks: stop-entry beyond the first-hour range, stop 15% of range height, swing target (3:1 test)", group: "Survivalist Trading Strategies", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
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
        CGAP => (CGAP, "Continuation gap (Farley)", "limit inside a mid-move gap"),
        RS => (RS, "Relative strength list (Farley)", "ranked against the 200-day average"),
        WRANGE => (WRANGE, "Weekly range (Farley)", "three buys in the lower half"),
        STEALTH => (STEALTH, "Stealth breakout (Farley)", "crawl into a tested level"),
        SECTOR => (SECTOR, "Two-day sector rotation (Farley)", "two days one way"),
        FIRST => (FIRST, "First session of the month (Farley)", "steady early rise, held to the close"),
        FHFAIL => (FHFAIL, "Failed first-hour breakout (Farley)", "back inside the first-hour range"),
        RBREAK => (RBREAK, "Reverse break line (Farley)", "gap, then a break toward the prior close"),
        FOF => (FOF, "Failed reverse break (Farley)", "back across the line, with the gap"),
        ELEVEN => (ELEVEN, "11 a.m. countertrend (Farley)", "against the morning direction"),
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
        PULL => return Some(vec![p("level", "Sessions of the breakout high (our choice)", 60., 10., 250., 5.), p("wait", "Sessions the order waits (our choice)", 60., 5., 250., 5.),
            p("avg", "Average length, days (printed 50; 200 for the sector-fund version)", 50., 20., 200., 10.), p("above200", "1 = only above the 200-day average (option)", 0., 0., 1., 1.), p("trend_up", "1 = only when the average is higher than 20 sessions earlier (option)", 0., 0., 1., 1.),
            p("calm", "Skip after a bar wider than this many 14-day average ranges; 0 = off", 0., 0., 4., 0.5), p("expweek", "1 = no entry in options expiry week (option)", 0., 0., 1., 1.), p("osc", "1 = only with the 14-day stochastic turning up from under 20 (option)", 0., 0., 1., 1.),
            p("hold", "Time stop, sessions; 0 = off", 0., 0., 100., 1.), p("stop", "Stop, % below the fill (book: 2, 5 or 10); 0 = off", 0., 0., 10., 1.), p("rr", "Smallest reward/risk, needs a stop (book p.208: 3); 0 = off", 0., 0., 5., 0.5),
            p("spike", "Take profit on an up bar this many average ranges wide; 0 = off", 0., 0., 4., 0.5), p("high3", "1 = out at the close of a three-day high (option)", 0., 0., 1., 1.), p("at200", "1 = out at the 200-day average overhead (option)", 0., 0., 1., 1.),
            p("reentry", "After a stop, buy back once on a close above the average within this many sessions; 0 = off", 0., 0., 20., 1.)]),
        CGAP => return Some(vec![p("k", "Bars on each side of a wave high (our choice)", 5., 2., 20., 1.), p("band", "Gap within this % of the move from its middle (our choice)", 10., 2., 30., 2.), p("depth", "Limit this far up the gap, 0 = far side (our choice)", 0.5, 0., 1., 0.25)]),
        RS => return Some(vec![p("n", "Stocks held per side (our choice)", 20., 1., 50., 1.)]),
        WRANGE => return Some(vec![p("level", "Weeks of the breakout high (our choice)", 52., 10., 104., 1.), p("hold", "Weeks without a lower low that set the range (our choice)", 3., 1., 10., 1.), p("life", "Weeks the orders wait (our choice)", 12., 1., 52., 1.)]),
        STEALTH => return Some(vec![p("near", "A session tests the level within this % (our choice)", 0.25, 0.05, 1., 0.05), p("bars", "15-minute bars of the crawl (our choice)", 3., 2., 8., 1.)]),
        SECTOR => return Some(vec![p("hold", "Sessions held (our choice)", 1., 1., 10., 1.)]),
        FIRST => return Some(vec![p("pull", "5-minute closes under the prior bar's low allowed in the first hour (our choice)", 1., 0., 5., 1.)]),
        FHFAIL => return Some(vec![p("wait", "Minutes outside the range before the failure no longer counts (our choice)", 30., 5., 120., 5.)]),
        RBREAK => return Some(vec![p("gap", "Smallest opening gap, % of the prior close (our choice)", 0.25, 0., 2., 0.05)]),
        FOF => return Some(vec![p("gap", "Smallest opening gap, % of the prior close (our choice)", 0.25, 0., 2., 0.05), p("sd", "Stop beyond the line, % of price (our choice)", 0.1, 0.02, 1., 0.02)]),
        ELEVEN => return Some(vec![p("move", "Smallest move from the open at 11:00 (NIFTY 10:45), % (our choice: any)", 0., 0., 2., 0.1)]),
        ID => {}
        _ => return None,
    }
    Some(vec![p("buf", "Entry buffer beyond the range, dollars (a few cents: 0.03)", 0.03, 0.01, 0.10, 0.01), p("sf", "Stop as a fraction of the range height (printed 0.15 to 0.20)", 0.15, 0.15, 0.20, 0.025),
              p("rr", "Minimum reward/risk (printed 3)", 3., 1., 5., 0.5), p("tr", "Tight trailing stop as a fraction of the initial risk", 0.5, 0.25, 1., 0.25),
              p("cents", "Flat stop this many cents behind the entry, US only (book p.214: 20, 50, 100); 0 = off", 0., 0., 100., 10.)])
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
    let ma = match id { HOLE => ema(c, n("trend", 50.)), SMA8 => ema(c, n("trend", 50.)), _ => vec![] };
    let len = n("len", 8.);
    let sma = |i: usize| c[i + 1 - len..=i].iter().sum::<f64>() / len as f64;
    let start = match id { FAILSQ => 1, HOLE => n("trend", 50.).max(15), RINSE => n("range", 20.), SMA8 => n("trend", 50.).max(len), _ => 2 };
    // support (FAILSQ): level, phase 0 waiting, 1 broken, 2 squeezed back; bar of the first break
    let (mut sup, mut phase, mut broke) = (f64::NAN, 0u8, 0usize);
    let (mut out, mut cur): (Vec<Trade>, Option<(Trade, f64)>) = (vec![], None);
    let first = if id == FAILSQ { start } else { from.max(start) };
    for i in first..=to {
        if let Some((t, level)) = cur.take() {
            let (e, d) = (t.legs[0].i, t.dir);
            let exit = match id {
                FAILSQ => (c[i] > level).then_some((c[i], "close back above support")),
                HOLE => if d * (c[i] - level) < 0. { Some((c[i], "gap filled (close)")) } else { (i >= e + n("hold", 10.)).then_some((c[i], "holding period (close)")) },
                SMA8 => (c[i] > sma(i) + TIE).then_some((c[i], "close above the short average")),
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
            _ => {
                if c[i] < c[i - 1] && c[i - 1] < c[i - 2] { cur = at_close(1., 0.); }
                else if c[i] > c[i - 1] && c[i - 1] > c[i - 2] { cur = at_close(-1., 0.); }
            }
        }
    }
    mark_open(&mut out, cur.map(|c| c.0), x, to);
    out
}

/// First pullback to the average after a new breakout. Options (R4 #1194(4), general advice of the book): 0 = off.
fn pull(x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let (level, wait, avg) = (g("level", 60.).round().max(1.) as usize, g("wait", 60.), g("avg", 50.).round().max(2.) as usize);
    let (above200, trend, calm, expweek, osc) = (g("above200", 0.) > 0., g("trend_up", 0.) > 0., g("calm", 0.), g("expweek", 0.) > 0., g("osc", 0.) > 0.);
    let (hold, stop_pc, rr, spike) = (g("hold", 0.).round() as usize, g("stop", 0.) / 100., g("rr", 0.), g("spike", 0.));
    let (high3, at200, again_for) = (g("high3", 0.) > 0., g("at200", 0.) > 0., g("reentry", 0.).round() as usize);
    let ma = ema(c, avg);
    let sma200 = |i: usize| c[i + 1 - 200..=i].iter().sum::<f64>() / 200.;
    let max = |v: &[f64]| v.iter().copied().fold(f64::MIN, f64::max);
    let range = |i: usize| (i - 14..i).map(|j| h[j] - l[j]).sum::<f64>() / 14.; // 14 sessions before i
    let k14 = |i: usize| { let lo = l[i - 13..=i].iter().copied().fold(f64::MAX, f64::min); let w = max(&h[i - 13..=i]) - lo; if w > 0. { 100. * (c[i] - lo) / w } else { 50. } };
    let start = level.max(avg).max(if above200 || at200 { 200 } else { 0 }).max(if trend || calm > 0. || spike > 0. || osc { 21 } else { 0 });
    let mut arm: Option<(usize, f64)> = None; // (bar of the last breakout, high since it)
    let mut again: Option<(usize, f64)> = None; // (last bar of a re-entry, target)
    let (mut out, mut cur): (Vec<Trade>, Option<(Trade, f64)>) = (vec![], None);
    // exits of one bar; the fill bar passes `later` = false (no target there)
    let exit = |t: &Trade, target: f64, i: usize, later: bool| -> Option<(f64, &'static str)> {
        let e = t.legs[0].i;
        let stop = if stop_pc > 0. { t.legs[0].px * (1. - stop_pc) } else { f64::MIN };
        if later && o[i] <= stop { return Some((o[i], "stop at open")); }
        if l[i] <= stop { return Some((stop, "stop")); } // a buy limit fills on the way down, so a lower low comes after it
        if later {
            if o[i] >= target { return Some((o[i], "target at open")); }
            if at200 && sma200(i - 1) > t.legs[0].px && h[i] >= sma200(i - 1) && sma200(i - 1) < target { return Some((o[i].max(sma200(i - 1)), "200-day average")); }
            if h[i] >= target { return Some((target, "target")); }
        }
        if c[i] < ma[i] { return Some((c[i], "close below the average")); }
        if later && spike > 0. && c[i] > o[i] && h[i] - l[i] >= spike * range(i) { return Some((c[i], "wide up bar (close)")); }
        if later && high3 && h[i] > max(&h[i - 3..i]) { return Some((c[i], "three-day high (close)")); }
        (hold > 0 && i >= e + hold).then_some((c[i], "holding period (close)"))
    };
    for i in start..=to {
        if let Some((t, target)) = cur.take() {
            match exit(&t, target, i, true) {
                Some((px, why)) => { if why.starts_with("stop") && again_for > 0 && t.reason.is_empty() { again = Some((i + again_for, target)); } out.push(finish(t, i, px, i, why)) }
                None => cur = Some((t, target)),
            }
            continue;
        }
        if let Some((until, target)) = again {
            if i > until { again = None; }
            else if c[i] > ma[i] && c[i] < target && i >= from && i < to {
                again = None;
                let mut t = new_trade(1., i, c[i], "close", i);
                t.reason = "reentry".into(); // one re-entry only
                cur = Some((t, target));
                continue;
            }
        }
        if let Some((b, peak)) = arm {
            let px = ma[i - 1];
            if (i - b) as f64 > wait { arm = None; }
            else if l[i] <= px {
                arm = None; // only the first return counts
                let j = i - 1;
                let ok = (!above200 || c[j] > sma200(j)) && (!trend || ma[j] > ma[j - 20])
                    && (calm <= 0. || h[j] - l[j] <= calm * range(j))
                    && (!expweek || { let (d, f) = (ymd(&x.r[i].date).1, third_friday(&x.r[i].date)); d + 4 < f || d > f })
                    && (!osc || ((j - 2..=j).any(|m| k14(m) < 20.) && k14(j) > k14(j - 1)));
                if i >= from && ok {
                    let (fill, kind) = if o[i] < px { (o[i], "open") } else { (px, "limit") };
                    if rr <= 0. || stop_pc <= 0. || peak - fill >= rr * fill * stop_pc {
                        again = None;
                        let t = new_trade(1., i, fill, kind, j);
                        match exit(&t, peak, i, false) {
                            Some((px, why)) => { if why == "stop" && again_for > 0 { again = Some((i + again_for, peak)); } out.push(finish(t, i, px, i, why)) }
                            None => cur = Some((t, peak)),
                        }
                        continue;
                    }
                }
            } else { arm = Some((b, peak.max(h[i]))); }
        }
        if c[i] > max(&h[i - level..i]) && c[i] > ma[i] { arm = Some((i, h[i])); }
    }
    mark_open(&mut out, cur.map(|c| c.0), x, to);
    out
}

/// Limit order in the continuation gap of a three-wave move; the short side is the same rule on negated prices.
fn cont_gap(x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (k, band, depth) = (g("k", 5.).round().max(1.) as usize, g("band", 10.) / 100., g("depth", 0.5));
    let neg = |v: &[f64]| v.iter().map(|q| -q).collect::<Vec<_>>();
    // (open, high, low, close) as the long side sees them
    let side = [(x.o.clone(), x.h.clone(), x.l.clone(), x.c.clone()), (neg(&x.o), neg(&x.l), neg(&x.h), neg(&x.c))];
    let min = |v: &[f64]| v.iter().copied().fold(f64::MAX, f64::min);
    let mut arm: [Option<(f64, f64, usize)>; 2] = [None, None]; // (gap bottom, gap top, bar of the wave high)
    let (mut out, mut cur): (Vec<Trade>, Option<(Trade, usize, f64, usize)>) = (vec![], None); // trade, side, gap bottom, wave high bar
    for i in 1..=to {
        let mut busy = false;
        if let Some((t, s, bot, top)) = cur.take() {
            let (o, h, l, c) = &side[s];
            let low = min(&l[top..i]);
            let target = low + 0.38 * (h[top] - low);
            let d = t.dir;
            let exit = if o[i] >= target { Some((o[i], "38% bounce at open")) } else if h[i] >= target { Some((target, "38% bounce")) } else { (c[i] < bot).then_some((c[i], "close through the gap")) };
            match exit { Some((px, why)) => out.push(finish(t, i, d * px, i, why)), None => cur = Some((t, s, bot, top)) }
            busy = true;
        }
        for s in 0..2 {
            let (o, h, l, c) = &side[s];
            if let Some((bot, hi, top)) = arm[s] {
                let px = bot + depth * (hi - bot);
                if l[i] <= px {
                    arm[s] = None; // only the first return counts
                    if !busy && cur.is_none() && i >= from && i < to {
                        let d = if s == 0 { 1. } else { -1. };
                        let (fill, kind) = if o[i] < px { (o[i], "open") } else { (px, "limit") };
                        let t = new_trade(d, i, d * fill, kind, i - 1);
                        if c[i] < bot { out.push(finish(t, i, d * c[i], i, "close through the gap")); } else { cur = Some((t, s, bot, top)); }
                    }
                }
            }
            // at this close: a wave high k bars back is confirmed
            if i < 2 * k + 1 || !pivot(h, i - k, k, true) { continue; }
            let j = i - k;
            let a = j.saturating_sub(120);
            let start = (a..=j).min_by(|&u, &v| l[u].total_cmp(&l[v])).unwrap_or(a);
            let (mut waves, mut best) = (0, f64::MIN);
            for w in start + 1..=j { if pivot(h, w, k, true) && h[w] > best && w + k <= i { waves += 1; best = h[w]; } }
            if waves < 3 || best > h[j] { continue; }
            let (mid, size) = ((l[start] + h[j]) / 2., h[j] - l[start]);
            let off = |q: usize| (mid - l[q]).max(h[q - 1] - mid).max(0.);
            let gap = (start + 1..=j).filter(|&q| l[q] > h[q - 1] && min(&l[q..=i]) > h[q - 1] && off(q) <= band * size).min_by(|&u, &v| off(u).total_cmp(&off(v)));
            // the fill belongs to the first return: none if the limit was already reached before this close
            if let Some(q) = gap { if min(&l[q + 1..=i]) > h[q - 1] + depth * (l[q] - h[q - 1]) { arm[s] = Some((h[q - 1], l[q], j)); } }
        }
    }
    mark_open(&mut out, cur.map(|c| c.0), x, to);
    out
}

/// Three limit buys in the lower half of the range that follows a weekly breakout. Levels come from completed weeks only.
/// p.79-80: per scan day each member's (% of 52-week high, % of 52-week low, % from the 200-day EMA), at month ends only.
pub fn rs_scores(x: &Ctx) -> Vec<(usize, [f64; 3])> {
    let e = ema(&x.c, 200);
    (251..x.r.len()).filter(|&t| month_end(x, t)).map(|t| {
        let hi = x.h[t - 251..=t].iter().cloned().fold(f64::MIN, f64::max);
        let lo = x.l[t - 251..=t].iter().cloned().fold(f64::MAX, f64::min);
        (t, [x.c[t] / hi * 100., x.c[t] / lo * 100., (x.c[t] - e[t]) / e[t] * 100.])
    }).collect()
}
fn month_end(x: &Ctx, t: usize) -> bool { x.r.get(t + 1).is_some_and(|n| n.date[..7] != x.r[t].date[..7]) }
/// One list per member for the ranked choice: the EMA distance of the stocks that pass the 52-week filter that day
/// (top quarter by % of high and above the average, or bottom quarter by % of low and below it).
pub fn rs_filter(members: &[Vec<(String, [f64; 3])>]) -> Vec<Vec<(String, f64)>> {
    let mut by_day: std::collections::BTreeMap<&str, Vec<(usize, [f64; 3])>> = Default::default();
    for (m, s) in members.iter().enumerate() { for (d, v) in s { by_day.entry(d).or_default().push((m, *v)); } }
    let mut out = vec![vec![]; members.len()];
    for (date, mut list) in by_day {
        let quarter = list.len().div_ceil(4);
        list.sort_by(|a, b| b.1[0].total_cmp(&a.1[0]).then(a.0.cmp(&b.0)));
        let mut keep: Vec<(usize, f64)> = list.iter().take(quarter).filter(|a| a.1[2] > 0.).map(|a| (a.0, a.1[2])).collect();
        list.sort_by(|a, b| a.1[1].total_cmp(&b.1[1]).then(a.0.cmp(&b.0)));
        keep.extend(list.iter().take(quarter).filter(|a| a.1[2] < 0.).map(|a| (a.0, a.1[2])));
        for (m, score) in keep { out[m].push((date.to_string(), score)); }
    }
    out
}
/// One basket member: at each month end hold it (long above the average, short below) while it makes the list.
pub fn run_rs(x: &Ctx, from: usize, to: usize, on: &dyn Fn(usize) -> bool) -> Vec<Trade> {
    let e = ema(&x.c, 200);
    let (mut out, mut cur): (Vec<Trade>, Option<Trade>) = (vec![], None);
    for t in from..to {
        if !month_end(x, t) { continue; }
        let want = if on(t) { (x.c[t] - e[t]).signum() } else { 0. };
        if cur.as_ref().is_some_and(|c| c.dir == want) { continue; }
        if let Some(c) = cur.take() { out.push(finish(c, t + 1, x.o[t + 1], t, "off the list")); }
        if want != 0. { cur = Some(new_trade(want, t + 1, x.o[t + 1], "open", t)); }
    }
    mark_open(&mut out, cur, x, to);
    out
}

fn weekly_range(x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (level, hold, life) = (g("level", 52.).round().max(1.) as usize, g("hold", 3.).round().max(1.) as usize, g("life", 12.).round() as usize);
    let (w, last) = super::btp::weekly(x.r);
    let (o, h, l) = (&x.o, &x.h, &x.l);
    let mut arm: Option<(f64, f64, usize)> = None; // (top since the breakout, support, week of the support low)
    let mut order: Option<(f64, f64, usize)> = None; // (support, top, last week the orders live)
    let mut cur: Option<(Trade, f64, f64)> = None; // (trade, support, top)
    let (mut out, mut k) = (vec![], 0usize);
    for i in 0..=to {
        if i >= from {
            let had = cur.as_ref().map_or(0, |t| t.0.legs.len());
            if let Some((sup, top)) = cur.as_ref().map(|t| (t.1, t.2)).or(order.map(|a| (a.0, a.1))) {
                for n in had..3 {
                    let px = sup + (top - sup) * (2 - n) as f64 / 4.;
                    if l[i] > px { break; }
                    let fill = o[i].min(px);
                    let leg = Leg { i, px: fill, w: 1. / 3. };
                    match cur.as_mut() {
                        Some(t) => t.0.legs.push(leg),
                        None => { let mut t = new_trade(1., i, fill, "limit", i.saturating_sub(1)); t.legs = vec![leg]; cur = Some((t, sup, top)); order = None; }
                    }
                }
            }
            if let Some((t, sup, top)) = cur.take() {
                let stop = sup - (top - sup) / 4.;
                let fresh = t.legs.len() > had;
                let exit = if l[i] <= stop { Some((o[i].min(stop), "stop")) }
                    else if !fresh && h[i] >= top { Some((o[i].max(top), "range top")) } else { None };
                match exit { Some((px, why)) => out.push(finish(t, i, px, i, why)), None => cur = Some((t, sup, top)) }
            }
        }
        if k < last.len() && last[k] == i && x.r.get(i + 1).is_some() {
            if let Some((_, _, end)) = order { if k >= end { order = None; } }
            if cur.is_none() && k >= level && w[k].close > w[k - level..k].iter().map(|b| b.high).fold(f64::MIN, f64::max) {
                (arm, order) = (Some((w[k].high, f64::MAX, k)), None);
            } else if let Some((top, sup, at)) = arm {
                if w[k].high > top { arm = Some((w[k].high, f64::MAX, k)); }
                else if w[k].low < sup { arm = Some((top, w[k].low, k)); }
                else if k - at >= hold {
                    if cur.is_none() && sup < top { order = Some((sup, top, k + life)); }
                    arm = None;
                }
            }
            k += 1;
        }
    }
    mark_open(&mut out, cur.map(|c| c.0), x, to);
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if from >= to || to >= x.r.len() { return None; }
    match id { VOLB | SQZ | OBV => return Some(flow(id, x, from, to, p)), FIB => return Some(fib(x, from, to, p)), TIERS => return Some(tiers(x, from, to, p)), _ => {} }
    if id == RS { return Some(vec![]); } // basket only: run_rs
    if id == WRANGE { return Some(weekly_range(x, from, to, p)); }
    if id == CGAP { return Some(cont_gap(x, from, to, p)); }
    if id == PULL { return Some(pull(x, from, to, p)); }
    if SETUPS.contains(&id) { return Some(setups(id, x, from, to, p)); }
    if DAILY.contains(&id) { return Some(daily(id, x, from, to, p)); }
    if DAY.contains(&id) { return Some(day_cards(id, x, from, to, p)); }
    if id != ID { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (buf, sf, rr, tr) = (g("buf", 0.03), g("sf", 0.15), g("rr", 3.), g("tr", 0.5));
    let cents = g("cents", 0.) / 100.;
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
        // p.214: flat cents stop behind the entry; a cents amount means nothing on a rupee series
        if cents > 0. && ticker.starts_with("NIFTY") { continue; }
        let stop = if cents > 0. { ep - dir * cents } else if dir > 0. { hi - sf * h } else { lo + sf * h };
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

fn day_cards(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let Some(mm) = x.minutes else { return vec![] };
    let mut out = Vec::new();
    for i in from.max(1)..=to {
        let (date, ticker) = (&x.r[i].date, &x.r[i].ticker);
        if id == FIRST && date[..7] == x.r[i - 1].date[..7] { continue; }
        let open = session_open(ticker, date);
        let day = |d: &str| -> Option<Vec<Bar1>> { let v: Vec<Bar1> = mm.day(d)?.into_iter().filter(|b| b.m >= open).collect(); if v.is_empty() { None } else { Some(v) } };
        let Some(mins) = day(date) else { continue };
        let n = mins.len();
        let span = if id == ELEVEN { 90 } else { 60 };
        let Some(fe) = mins.iter().rposition(|b| b.m < open + span) else { continue };
        if mins[fe].m < open + span - 5 || fe + 1 >= n { continue; }
        let (hi, lo) = hl(&mins, (0, fe));
        // (entry minute, direction, price, stop, target, order kind)
        let entry: Option<(usize, f64, f64, Option<f64>, Option<f64>, &str)> = match id {
            FIRST => {
                let b5 = slots(&mins[..=fe], open, 5);
                let pulls = b5.windows(2).filter(|w| mins[w[1].1].c < hl(&mins, w[0]).1).count();
                (mins[fe].c > mins[0].o && pulls as f64 <= g("pull", 1.)).then(|| (fe, 1., mins[fe].c, None, None, "close"))
            }
            ELEVEN => {
                let mv = (mins[fe].c / mins[0].o - 1.) * 100.;
                (mv.abs() > g("move", 0.)).then(|| (fe, -mv.signum(), mins[fe].c, None, None, "close"))
            }
            STEALTH => (|| {
                if i < 5 { return None; }
                let past: Vec<Vec<Bar1>> = (i - 5..i).map(|j| day(&x.r[j].date)).collect::<Option<_>>()?;
                let widths: Vec<f64> = past.iter().flat_map(|m| slots(m, open, 15).into_iter().map(|s| { let (h, l) = hl(m, s); h - l })).collect();
                let avg = widths.iter().sum::<f64>() / widths.len() as f64;
                let (near, k) = (g("near", 0.25) / 100., g("bars", 3.).round().max(2.) as usize);
                let sides: Vec<(f64, f64)> = [1f64, -1.].into_iter().filter_map(|d| {
                    let ext: Vec<f64> = past.iter().map(|m| { let (h, l) = hl(m, (0, m.len() - 1)); if d > 0. { h } else { l } }).collect();
                    let level = ext.iter().fold(ext[0], |a, &b| if (b - a) * d > 0. { b } else { a });
                    (ext.iter().filter(|&&e| (level - e) * d <= level * near).count() >= 2).then_some((d, level))
                }).collect();
                let b15 = slots(&mins, open, 15);
                for q in k..b15.len() {
                    let crawl = &b15[q - k..q];
                    for &(d, level) in &sides {
                        let bars: Vec<(f64, f64)> = crawl.iter().map(|&s| hl(&mins, s)).collect();
                        let small = bars.iter().all(|&(h, l)| h - l <= avg);
                        let steady = bars.windows(2).all(|w| if d > 0. { w[1].1 >= w[0].1 } else { w[1].0 <= w[0].0 });
                        let (h, l) = bars[k - 1];
                        let edge = if d > 0. { h } else { l };
                        // still short of the level, and close to it; not broken earlier in the day
                        let (dh, dl) = hl(&mins, (0, crawl[k - 1].1));
                        if !(small && steady && (level - edge) * d <= level * near && (level - if d > 0. { dh } else { dl }) * d >= 0.) { continue; }
                        let (z0, z1) = b15[q];
                        if let Some(j) = (z0..=z1).find(|&j| if d > 0. { mins[j].h > level } else { mins[j].l < level }) {
                            let ep = if d > 0. { mins[j].o.max(level) } else { mins[j].o.min(level) };
                            let stop = if d > 0. { bars[0].1 } else { bars[0].0 };
                            return Some((j, d, ep, Some(stop), None, "stop"));
                        }
                    }
                }
                None
            })(),
            // the break is a minute close outside the range, the failure a later close back inside
            FHFAIL => (fe + 1..n).find(|&j| mins[j].c > hi || mins[j].c < lo).and_then(|j| {
                let up = mins[j].c > hi;
                let k = (j + 1..n).take_while(|&k| mins[k].m as f64 <= mins[j].m as f64 + g("wait", 30.)).find(|&k| if up { mins[k].c < hi } else { mins[k].c > lo })?;
                let (h, l) = hl(&mins, (j, k));
                Some((k, if up { -1. } else { 1. }, mins[k].c, Some(if up { h } else { l }), None, "close"))
            }),
            _ => {
                // gap days: the range side nearest the prior close is the reverse break line
                let pc = x.c[i - 1];
                let gap = (mins[0].o / pc - 1.) * 100.;
                if gap.abs() <= g("gap", 0.25) { continue; }
                let d = gap.signum(); // +1 gap up
                let line = if d > 0. { lo } else { hi };
                if (line - pc) * d <= 0. { continue; } // the gap was filled inside the first hour
                if id == RBREAK {
                    (fe + 1..n).find(|&j| if d > 0. { mins[j].l < line } else { mins[j].h > line }).and_then(|j| {
                        let ep = if d > 0. { mins[j].o.min(line) } else { mins[j].o.max(line) };
                        ((ep - pc) * d > 0.).then_some((j, -d, ep, None, Some(pc), "stop"))
                    })
                } else {
                    (fe + 1..n).find(|&j| (mins[j].c - line) * d < 0.).and_then(|j| {
                        let k = (j + 1..n).find(|&k| (mins[k].c - line) * d > 0.)?;
                        let ep = mins[k].c;
                        let (h, l) = hl(&mins, (0, k));
                        let t = if d > 0. { h } else { l };
                        ((t - ep) * d > 0.).then_some((k, d, ep, Some(line * (1. - d * g("sd", 0.1) / 100.)), Some(t), "close"))
                    })
                }
            }
        };
        let Some((f, dir, ep, stop, target, kind)) = entry else { continue };
        let close_fill = kind == "close";
        // the entry minute is walked for a resting order; stop before target inside one minute
        let mut done: Option<(f64, &str)> = None;
        for (q, b) in mins.iter().enumerate().skip(if close_fill { f + 1 } else { f }) {
            let em = q == f;
            let (adverse, fav) = if dir > 0. { (b.l, b.h) } else { (b.h, b.l) };
            if let Some(s) = stop { if (adverse - s) * dir <= 0. { done = Some((if em || (b.o - s) * dir > 0. { s } else { b.o }, "stop")); break; } }
            if let Some(t) = target { if (fav - t) * dir >= 0. { done = Some((if em || (b.o - t) * dir < 0. { t } else { b.o }, "target")); break; } }
        }
        let (xp, why) = done.unwrap_or((mins[n - 1].c, "day end"));
        out.push(day_trade(dir, i, ep, i, xp, why, kind, false));
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn rs_filter_keeps_the_strong_top_quarter_and_the_weak_bottom_quarter() {
        let m = |high: f64, low: f64, ema: f64| vec![("d".to_string(), [high, low, ema])];
        let got = super::rs_filter(&[m(99., 180., 12.), m(98., 170., 30.), m(60., 101., -20.), m(70., 150., -5.), m(80., 160., 3.)]);
        let kept: Vec<Option<f64>> = got.iter().map(|g| g.first().map(|x| x.1)).collect();
        // quarter of 5 = 2: by % of high members 0 and 1, by % of low members 2 and 3
        assert_eq!(kept, [Some(12.), Some(30.), Some(-20.), Some(-5.), None]);
    }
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
