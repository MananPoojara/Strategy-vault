//! Alan S. Farley, "The Master Swing Trader" (McGraw-Hill 2001; catalogue row D001545). Book id `fmnr7`. The Coiled Spring tactic as the bilateral NR7 breakout (pdf pp.238, 240, 241): "trades NR7s off the 60-minute chart or longer" (p.240), a buy stop above the NR7 high and a sell-short stop below its low, the stop at the opposite extreme,
//! "a trailing stop to lock in profit" (p.241) or a quick exit on the first expansion bar (p.240); the book calls the bilateral version "the most effective strategy" (p.238). Lane K3 (16 Dec 2026).
use crate::connors::{at_close, next_open, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;

pub const BOOK: &str = "fmnr7";
const ID: &str = "fmnr7_coil";
pub const TWO_B: &str = "fmnr7_2b";
pub const NR72: &str = "fmnr7_nr72";
pub const FOLLOW: &str = "fmnr7_followthrough";
pub const MACD_PB: &str = "fmnr7_macd_pullback";
pub const FADE: &str = "fmnr7_band_fade";

pub const SECOND: &str = "fmnr7_second_rise";
pub const ALARM: &str = "fmnr7_silent_alarm";
pub const BEAR: &str = "fmnr7_bear_rally";
pub const ROLL: &str = "fmnr7_rsi_rollover";
pub const WATCH: &str = "fmnr7_third_watch";
const NOTE_WATCH: &str = "[4 counted unstated choices (#339/#400, #1120); UNVERIFIED] Printed (pdf pp.306-308): the 3rd watch scan takes a breakout to a 6-month high, with no new high within 4 weeks before it and volume at least 150 % of average, on the daily close; place a trailing stop once the position is in profit, or sell into the first sharp expansion. Read as: the close passes the highest high of the 126 bars before, that high is more than 20 bars old. Choices: (1) the volume average is 50 bars; (2) the page prints no fill (#1064): the entry is at the next open; (3) the first stop is under the breakout bar's low; (4) once a bar has closed above the entry, the stop trails the previous bar's low (option exit = 1: same first stop; sell at the next open after the first up bar whose range is 1.5 times the 20-bar average, R4 #1135). Not coded: the cup and handle shape, horizontal resistance rather than a series of ascending highs (p.307), the third high itself (p.306), entry before the breakout on a narrow bar and the first-pullback entry (p.308). No result is compared.";
const NOTE_BEAR: &str = "[4 counted unstated choices (#339/#400); UNVERIFIED] Printed (pdf p.120): in a sustained downtrend let the price reach overbought on a 14-day RSI, and as it tops out sell the reversal. Choices: (1) downtrend is a close below the 200-day average (parameter; the page also names the 50-day); (2) overbought is 80, from the 20-80 setting of p.174; (3) the reversal is the first close under the previous bar's low within 5 bars of the reading, filled at the next open (the page wants a double top on a lower time frame, which daily bars cannot show); (4) exit: cover at the lowest low of the last 20 bars, or above the highest high since the reading; both inside one bar count as the stop, and a signal with the next open already past either level is skipped. Left out: the 62 % limit of a squeeze and the major support and resistance test (p.120), so the card trades more often than the book. No result is compared.";
const NOTE_ROLL: &str = "[3 counted unstated choices (#339/#400, #1120); UNVERIFIED] A short held this way lost more than the account in all 12 checked runs (SPY, QQQ, IWM, AAPL, MSFT, XOM; levels 80/20 and 70/30): SPY on 10 Jul 2024 and QQQ on 8 Jul 2020 at the default. Printed (pdf p.174): a 14-day RSI with a 7-day average; follow the signal when it reaches extreme territory and rolls over; 20-80 works for RSI. The extremes are the printed 20 and 80. Choices: (1) rolling over is the first downturn (upturn) of the average while it was at the extreme, one signal per visit; (2) the page prints no fill (#1064): it is the next open; (3) the trade is held until the opposite signal, with no stop (option exit = 1, off by default: close at the next open once the averaged RSI is back at 50). Left out: the printed precondition \"after rapid price change\", which has no amounts. At 80/20 the signal came 1 time on SPY, 2 on QQQ and 2 on IWM in their whole history (70/30: 77, 66 and 42; AAPL, MSFT and XOM at 80/20: 11, 6 and 12); one or two trades prove nothing. No result is compared.";

const NOTE_SECOND: &str = "[3 counted unstated choices (#339/#400); UNVERIFIED] Printed (pdf p.82): swing traders can sell short into the second rise of a double top if they exit immediately when price violates the old high; the execution target stands at or just below the old high. Read as a resting sell limit just below a swing high, covered just above it. Choices: (1) the old high is a bar with a higher high than the N bars on each side (N = 5, parameter `n`); (2) 'just below' and 'violates' are one tick of 0.01 (option `tk`); (3) the page names no profit exit: the lowest low between the two tops. Only the second rise counts (p.83: the third should rarely be sold); an open above the old high gives no trade. A fill and a touch of the stop inside one bar count as stopped; the low of the entry bar may precede the fill, so the profit exit starts on the next bar; stop and profit exit inside one bar count as the stop. Left out: p.82 sells only \"When both conditions support a double top failure\" (a violent first reversal and a long time before the retest); the condition is printed without amounts, so the card trades more often than the book. Daily bars of an index, ETF or stock; no costs. No result is compared.";

const NOTE_ALARM: &str = "[4 counted unstated choices (#339/#400); UNVERIFIED] Printed (pdf p.103): the silent alarm is a bar with volume more than 3 to 5 times the 50-60 bar average, a range below the average of the last 7 bars, inside congestion that the bar does not break; take a position in whatever direction price leaves that bar's range. Choices: (1) 3 times the average of the 50 bars before (options `mult`, `vn`); (2) congestion = the bar's high and low stay within those of the 20 bars before (option `m`); (3) the stop is one tick past the other side of the alarm bar; (4) no exit is printed: the stop then trails the previous bar's low (high), as on the Coiled Spring card (p.241). The orders sit one tick beyond the bar and wait until one is hit or a new alarm replaces them; both on one bar: a gap takes that side, otherwise the level nearer the open, and the other then stops the trade. Not coded: the check of earlier trading at that price and of a scheduled block sale. Daily bars with volume of a stock or ETF; no costs. No result is compared.";

const NOTE_FADE: &str = "[4 counted unstated choices (#339/#400, #1064); UNVERIFIED] Printed (pdf pp.111-112): fade price when a long bar thrusts out of a Bollinger band extreme by more than 50% of its entire length (above the top band: short; below the bottom band: long), with a tight stop; bands of 20 bars and 2 standard deviations (p.51; 13 bars intraday, p.170, option `n`). Read as: over half of the bar's high-to-low range lies beyond the band of that bar (no trade if its close is already at or past the middle average). Choices: (1) a long bar is one whose range is above the average range of the 20 bars before it; (2) the stop is just past the bar's far extreme; (3) the exit is the middle average, the central axis of p.169, as it stood on the bar before; (4) the page prints no fill (R4 #838): the entry is at the next open; option fill = 1: at the signal close, not tradable. A stop and the average inside one bar count as the stop. Not coded: the flat band and other support or resistance that improve the odds, the lower time frame entry and candle patterns (p.170). The book calls it dangerous and says some blowoffs print a series of such bars. No result is compared.";

const NOTE_FOLLOW: &str = "[4 counted unstated choices (#339/#400); UNVERIFIED] Printed (pdf pp.64, 195-196): a trending stock that prints a wide range bar, moves to a new high or low and ends the day near it is bought (sold short) at the close and closed quickly the next morning. Choices: (1) near the high or low = the close within the outer quarter of the bar's range (option `near`); (2) wide range = at least 1.5 times the average range of the 20 bars before (option `wide`); (3) trending at a new extreme = the bar's high (low) passes that of the 20 bars before (option `n`); (4) on daily bars the quick exit is the next open. The book warns (p.196) that this carries greater risk than intraday or longer position trades: use it in runaway markets and avoid it the rest of the time; that judgement is not coded. Printed only as an estimate (p.195): 80-90% continuation bias. Daily bars of an index, ETF or stock; no costs.";

const NOTE_MACD_PB: &str = "[2 counted unstated choices (#339/#400, #1064); UNVERIFIED] Printed (pdf p.77): on stocks at new highs, enter long when price pulls back but the MACD histogram slope begins to rise; conservative traders wait for the histogram to cross zero from below (option `zero`, which needs the recent high but not a close still below it); use the descending histogram slope to exit. The slope begins to rise when the histogram is higher than on the bar before, after a bar on which it was not, and descends when it is lower. MACD 12/26/9, exponential. Long only, as printed. Choices: (1) a pullback from new highs = a highest close of 20 bars stands within the last 20 bars (option `n`) and the close is below it; (2) the page prints no fill (R4 #838): entry and exit are at the next open; option fill = 1: at the signal close, not tradable. The page names no stop, so there is none by default; option stop = 1 puts one under the lowest low since that high, filled when touched. Not coded: trendline entries and the book's judgement of the chart. No result is compared.";

const NOTE_NR72: &str = "[3 counted unstated choices (#339/#400); UNVERIFIED] Printed (pdf p.242): after a second NR7 in a row, buy as price rises above the 5-day congestion range, with the stop below the first NR7 bar. Choices: (1) the short side mirrors the long one; (2) the orders are live on the next bar only; (3) the exit is the trailing stop of the Coiled Spring card (the previous bar's low or high once held a bar). 'Just beyond' is one tick of 0.01 (option `tk`). The triangle around the printed example and its profit targets are not coded. Daily bars of an index, ETF or stock; one position at a time; no costs. No result is compared.";

const NOTE_2B: &str = "[4 counted unstated choices (#339/#400); UNVERIFIED] Printed (pdf pp.111, 212): price breaks a prior high or low and comes back; enter against the break and ride the pullback to the first natural swing level; fade the first test only; the second test should take more bars than the decline before it. Mirror for bottoms. Choices: (1) a prior high is a bar with a higher high than the N bars on each side (N = 5, parameter), and \"reverses immediately\" means within N bars of the break; (2) the signal is the first bar that closes back inside, filled at the next open (printed p.212: \"as early as the first bar after price falls below a prior high\"; option fill = 1: at the signal close, not tradable); (3) stop just past the extreme of the break; (4) the first natural swing level is the lowest low (highest high) between the prior extreme and the break. Both a stop and a target inside one bar count as the stop. Printed p.111 and used by default: \"The subsequent test should then print more price bars than the decline that precedes it.\" Options from the book: timing = 1 uses the p.212 version instead, \"The rally into the second high should take more bars than the rally into the first high\" (the page does not say where the first rally starts: taken as the lowest low since the swing high before it); the oscillator filter (p.212-213: RSI 14 reached 70, or 30 for a bottom, within the last N bars and has turned back) and the 2B finger (pp.257-261: the break bar itself reaches through the 20-bar, 2 standard deviation Bollinger band and its open and close stay inside the old level). Not coded: the trend of the larger frame, volume, candle names, and the first-leg bar count of p.212, which has no stated start. No result is compared.";

const NOTE: &str = "[4 counted unstated choices (#339/#400)] Printed (pdf pp.238-241): an NR7 bar (the narrowest range of the last 7 bars); the next bar a buy stop just above its high and a sell-short stop just below its low, the first one filled sets the direction and the other is cancelled; the stop is just beyond the opposite extreme; the exit is a trailing stop that locks in profit or a quick exit on the first expansion bar; the book reports 6 profitable signals out of 7 on AMCC. Chosen: (1) the trailing stop follows the previous bar's low (long) or high (short) once the trade has been held a bar, and it only moves toward the price; the other printed exit, the first expansion bar, is not used; (2) the bracket is live on the next bar only (the book mentions up to 3 bars); (3) when both orders can trade on the entry bar, a gap through a level takes that side, otherwise the level nearer the open is taken first, and the opposite extreme then stops the trade the same bar; (4) 'just beyond' is one tick of 0.01 (option `tk`), with the stop at the cancelled order's price. Declared application to daily bars of an index, ETF or stock (the book trades 60-minute and longer charts of liquid US stocks, R4 #340); one position at a time; no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Coiled Spring (bilateral NR7): stop orders beyond the NR7 high and low, stop at the opposite extreme, trailing stop", group: "NR7 breakouts", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|NR7: the bar's range is the smallest of the last 7 bars; \"trades NR7s off the 60-minute chart or longer\" (pdf p.240)",
            "E|A buy stop just above the NR7 high and a sell-short stop just below its low; the first one filled sets the direction and the other is cancelled (pdf pp.238, 240)",
            "X|The stop is just beyond the opposite extreme; a trailing stop to lock in profit (pdf p.241)",
        ],
        notes: NOTE, claim: None },
    StrategyDef { id: TWO_B, name: "2B reversal: fade a broken swing high or low once price closes back inside, out at the first swing level", group: "2B reversals", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"Let the price action break through key levels but don't execute in the opposite direction until it pops back across support or resistance\" (pdf p.111)",
            "F|\"The subsequent test should then print more price bars than the decline that precedes it\" (p.111)",
            "F|\"fade the first test after a significant pullback but trade in the direction of the extreme on subsequent tests\" (p.111): only the first break of a level counts",
            "X|\"Ride the subsequent pullback to the first natural swing level and then exit\" (p.111)",
        ],
        notes: NOTE_2B, claim: None },
    StrategyDef { id: NR72, name: "NR7-2: two NR7 bars in a row, stop orders beyond the 5-bar range, stop beyond the first NR7", group: "NR7 breakouts", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|NR7-2, \"the second NR7 in a row\" (pdf pp.238, 362)",
            "E|\"Buy immediately or as soon as price rises above the 5-day congestion range\" (p.242)",
            "X|\"Place a stop loss below the first NR7 range\" (p.242); then a trailing stop (p.241)",
        ],
        notes: NOTE_NR72, claim: None },
    StrategyDef { id: FOLLOW, name: "Follow-through overnight: wide-range bar closing at a new extreme, held to the next open", group: "Overnight follow-through", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"One popular strategy takes a closing position in a trending stock that prints a wide range bar and ends the day near its high or low\" (pdf p.64)",
            "X|\"a quick exit in the pre-morning action or early in the first hour\" (p.64)",
            "F|\"Use it in runaway markets, but avoid it the rest of the time\" (p.196): a warning, not coded",
        ],
        notes: NOTE_FOLLOW, claim: None },
    StrategyDef { id: MACD_PB, name: "MACD histogram pullback: buy a pullback from new highs as the histogram turns up, out when it turns down", group: "MACD histogram", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"Aggressive participants can enter long positions when price pulls back but the MACD slope begins to rise\" (pdf p.77)",
            "E|\"Conservative traders can wait until the indicator crosses the zero signal line from below to above\" (p.77, option)",
            "X|\"Use the descending histogram slope to exit positions\" (p.77)",
        ],
        notes: NOTE_MACD_PB, claim: None },
    StrategyDef { id: FADE, name: "Bollinger extreme fade: a bar more than half outside the band is faded back to the 20-bar average", group: "Bollinger band fades", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"The strategy fades price when a long bar thrusts out of a Bollinger Band extreme more than 50% of its entire length\" (pdf p.111)",
            "X|\"Use cross-verification and tight stop loss to manage risk\" (p.112)",
            "F|20-bar, 2 standard deviation bands (p.51)",
        ],
        notes: NOTE_FADE, claim: None },
    StrategyDef { id: SECOND, name: "Second rise into a double top: sell just below the old high, cover just above it", group: "Double tops", session: 0,
        dir: "Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"swing traders can sell short into the second rise\" (pdf p.82)",
            "X|\"willing to exit immediately if price violates the old high\" (p.82)",
            "E|\"The execution target stands at or just below the old high\" (p.82)",
        ],
        notes: NOTE_SECOND, claim: None },
    StrategyDef { id: ALARM, name: "Silent alarm: a narrow bar on 3 times volume inside congestion, traded the way price leaves it", group: "Silent alarm", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Volume exceeds 3 times to 5 times the average 50\u{2013}60 bar VMA\" (pdf p.103)",
            "F|\"Price bar range measures below the average of the last 7 bars\" and \"sits within congestion not broken by the volume event\" (p.103)",
            "E|\"take positions in whatever direction that price finally ejects out of that bar\u{2019}s range\" (p.103)",
            "X|No exit is printed: a stop past the other side of the alarm bar, then trailing the previous bar, as on the Coiled Spring card (p.241)",
        ],
        notes: NOTE_ALARM, claim: None },
    StrategyDef { id: BEAR, name: "Bear rally short: overbought 14-day RSI under the 200-day average, sold on the first reversal", group: "Short sales", session: 0,
        dir: "Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Allow the stock to reach overbought levels on a 14-day RSI\" in a sustained downtrend (pdf p.120)",
            "E|\"As it tops out, watch for a reversal pattern\" and use it as \"the trigger for execution\" (p.120)",
            "X|\"immediate profit taking\" from one support or resistance level to the next (p.120): the low before the rally; stop above its high",
        ],
        notes: NOTE_BEAR, claim: None },
    StrategyDef { id: ROLL, name: "Long-term RSI rollover: RSI 14 averaged over 7 turns back from 80 or 20", group: "Oscillators", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"a 14-day period with a 7-day smoothing average\" (pdf p.174)",
            "E|\"Follow the signals when RSI penetrates extreme territory after rapid price change and then rolls over\" (p.174)",
            "X|No exit is printed: held until the opposite signal",
        ],
        notes: NOTE_ROLL, claim: None },
    StrategyDef { id: WATCH, name: "3rd watch: breakout to a 6-month high after 4 weeks without one, on 150 % volume", group: "Breakouts", session: 0,
        dir: "Long", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"breakouts that occur within 6-month highs\" with \"no new high within 4 weeks of the signal\" (pdf p.306)",
            "F|\"volume to spike at least 150% of average on the breakout bar\" (p.306)",
            "X|\"Place a trailing stop below price as soon as the position moves into a profit\" (p.308)",
        ],
        notes: NOTE_WATCH, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    if id == SECOND { return Some((SECOND, "Farley second rise", "short the second rise into a double top")); }
    if id == WATCH { return Some((WATCH, "Farley 3rd watch", "6-month high breakout on volume")); }
    if id == BEAR { return Some((BEAR, "Farley bear rally short", "overbought rally in a downtrend, sold on reversal")); }
    if id == ROLL { return Some((ROLL, "Farley RSI rollover", "smoothed RSI turns back from an extreme")); }
    if id == ALARM { return Some((ALARM, "Farley silent alarm", "quiet high-volume bar, trade the way out")); }
    if id == NR72 { return Some((NR72, "Farley NR7-2", "second NR7 in a row, range breakout")); }
    if id == FADE { return Some((FADE, "Farley Bollinger extreme fade", "bar more than half outside the band")); }
    if id == FOLLOW { return Some((FOLLOW, "Farley overnight follow-through", "wide-range close at a new extreme, out next open")); }
    if id == MACD_PB { return Some((MACD_PB, "Farley MACD histogram pullback", "histogram turns up in a pullback from new highs")); }
    if id == TWO_B { return Some((TWO_B, "Farley 2B reversal", "failed break of a swing level")); }
    (id == ID).then_some(("fmnr7", "Farley Coiled Spring", "bilateral NR7 breakout with trailing stop"))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id == TWO_B { return Some(vec![
        ParamDef { key: "n", label: "Bars on each side of a prior high or low, and the bars allowed for the close back inside", def: 5., min: 2., max: 20., step: 1. },
        ParamDef { key: "filter", label: "0 = none; 1 = RSI 14 rolled over from 70/30; 2 = 2B finger (shadow through the Bollinger band, body inside)", def: 0., min: 0., max: 2., step: 1. },
        ParamDef { key: "timing", label: "0 = the second test takes more bars than the decline before it (p.111); 1 = more than the rally into the first high (p.212; first rally taken from the lowest low since the swing before)", def: 0., min: 0., max: 1., step: 1. },
        crate::connors::fill_param()]); }
    if id == FADE { return Some(vec![ParamDef { key: "n", label: "Bars of the Bollinger bands and their middle average (13 = the book's intraday setting)", def: 20., min: 10., max: 50., step: 1. }, crate::connors::fill_param()]); }
    if id == FOLLOW { return Some(vec![
        ParamDef { key: "near", label: "Close within this share of the bar's range from its high (low)", def: 0.25, min: 0.05, max: 0.5, step: 0.05 },
        ParamDef { key: "wide", label: "Range at least this many times the average of the 20 bars before", def: 1.5, min: 1., max: 3., step: 0.1 },
        ParamDef { key: "n", label: "Bars whose high (low) the bar must pass", def: 20., min: 5., max: 250., step: 1. }]); }
    if id == MACD_PB { return Some(vec![
        ParamDef { key: "n", label: "Bars of the highest close, and the bars it stays recent", def: 20., min: 5., max: 100., step: 1. },
        ParamDef { key: "zero", label: "1 = wait for the histogram to cross zero from below (conservative)", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "stop", label: "1 = stop under the lowest low since the high (not on the page)", def: 0., min: 0., max: 1., step: 1. }, crate::connors::fill_param()]); }
    if id == SECOND { return Some(vec![
        ParamDef { key: "n", label: "Bars on each side of the old high", def: 5., min: 2., max: 20., step: 1. },
        ParamDef { key: "tk", label: "Offset below the old high (entry) and above it (stop), price units", def: 0.01, min: 0., max: 0.1, step: 0.01 }]); }
    if id == ALARM { return Some(vec![
        ParamDef { key: "mult", label: "Volume at least this many times its average", def: 3., min: 3., max: 5., step: 0.5 },
        ParamDef { key: "vn", label: "Bars of the volume average", def: 50., min: 50., max: 60., step: 10. },
        ParamDef { key: "m", label: "Bars of the congestion the alarm bar stays inside", def: 20., min: 5., max: 60., step: 5. },
        ParamDef { key: "tk", label: "Entry and stop offset beyond the alarm bar, price units", def: 0.01, min: 0., max: 0.1, step: 0.01 }]); }
    if id == WATCH { return Some(vec![
        ParamDef { key: "vn", label: "Bars of the volume average", def: 50., min: 20., max: 60., step: 10. },
        ParamDef { key: "exit", label: "0 = trailing stop once in profit; 1 = sell at the next open after the first sharp expansion bar", def: 0., min: 0., max: 1., step: 1. }]); }
    if id == BEAR { return Some(vec![
        ParamDef { key: "level", label: "RSI 14 reading that counts as overbought", def: 80., min: 60., max: 90., step: 5. },
        ParamDef { key: "ma", label: "Downtrend: close below this simple average", def: 200., min: 50., max: 200., step: 50. },
        ParamDef { key: "w", label: "Bars after the reading in which the reversal may print", def: 5., min: 1., max: 20., step: 1. },
        ParamDef { key: "m", label: "Bars of the low before the rally (profit target)", def: 20., min: 5., max: 60., step: 5. }]); }
    if id == ROLL { return Some(vec![ParamDef { key: "level", label: "Upper extreme of the averaged RSI (the lower one is 100 minus it)", def: 80., min: 60., max: 90., step: 5. },
        ParamDef { key: "exit", label: "0 = held to the opposite signal (no stop); 1 = close when the averaged RSI is back at 50", def: 0., min: 0., max: 1., step: 1. }]); }
    if id != ID && id != NR72 { return None; }
    Some(vec![ParamDef { key: "tk", label: "Entry and stop offset beyond the NR7 extremes, price units (one tick, 0.01)", def: 0.01, min: 0., max: 0.1, step: 0.01 },
        ParamDef { key: "expand", label: "1 = also out at the close of the first expansion bar, the widest of 7 (Farley p.241, exit as price expands)", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "bear", label: "1 = short side only, after a 20-bar fall in a stock that did worse than the market over those bars (Farley p.292-293)", def: 0., min: 0., max: 1., step: 1. }])
}

/// (middle average, 2 standard deviations) of the n closes ending at bar i.
fn bands(c: &[f64], i: usize, n: usize) -> (f64, f64) {
    let w = &c[i + 1 - n..=i];
    let m = w.iter().sum::<f64>() / n as f64;
    (m, 2. * (w.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / n as f64).sqrt())
}

/// 2B tops on one price series: (stop, target) on each bar that closes back under a just-broken swing high. Bottoms are the tops of the mirrored series.
fn tops(o: &[f64], h: &[f64], l: &[f64], c: &[f64], n: usize, filter: i64, first_rally: bool) -> Vec<Option<(f64, f64)>> {
    let rsi = crate::connors::rsi(c, 14);
    let upper = |i: usize| if i < 19 { f64::INFINITY } else { let (m, w) = bands(c, i, 20); m + w };
    let mut out = vec![None; c.len()];
    let mut level: Option<(usize, f64, usize)> = None; // the latest confirmed swing high not yet broken, and where the rally into it started
    let mut last = 0; // the swing high before
    let mut broke: Option<(f64, usize, f64, f64)> = None; // level, break bar, extreme since, target
    for i in 0..c.len() {
        if let Some((p, lv, q0)) = level.filter(|&(_, lv, _)| h[i] > lv) {
            let q = (p + 1..i).min_by(|&a, &b| l[a].total_cmp(&l[b]));
            // p.111: the test takes more bars than the decline before it; p.212 (option): than the rally into the first high
            if let Some(q) = q.filter(|&q| i - q > if first_rally { p - q0 } else { q - p }) { broke = Some((lv, i, h[i], l[q])); }
            level = None;
        }
        if let Some((lv, v, ext, target)) = broke {
            let ext = ext.max(h[i]);
            if c[i] < lv {
                let ok = match filter {
                    1 => { let top = rsi[i.saturating_sub(n)..=i].iter().copied().fold(f64::NAN, f64::max); top >= 70. && rsi[i] < top }
                    2 => i == v && h[i] > upper(i) && o[i] < lv,
                    _ => true,
                };
                if ok && c[i] > target { out[i] = Some((ext, target)); }
                broke = None;
            } else {
                broke = (i - v < n).then_some((lv, v, ext, target));
            }
        }
        if i >= 2 * n {
            let p = i - n;
            if (p - n..=i).all(|k| k == p || h[k] < h[p]) {
                let q0 = (last..p).min_by(|&a, &b| l[a].total_cmp(&l[b])).unwrap_or(p);
                (level, last) = (Some((p, h[p], q0)), p);
            }
        }
    }
    out
}

fn two_b(x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let n = p.get("n").copied().unwrap_or(5.).clamp(2., 20.) as usize;
    let filter = p.get("filter").copied().unwrap_or(0.) as i64;
    let first = p.get("timing").copied().unwrap_or(0.) == 1.;
    let neg = |v: &[f64]| v.iter().map(|a| -a).collect::<Vec<_>>();
    let short = tops(&x.o, &x.h, &x.l, &x.c, n, filter, first);
    let long = tops(&neg(&x.o), &neg(&x.l), &neg(&x.h), &neg(&x.c), n, filter, first);
    let mut out = Vec::new();
    let mut pos: Option<(f64, usize, f64, f64)> = None; // direction, entry bar, stop, target
    let trade = |dir: f64, e: usize, i: usize, px: f64, why: &str, open: bool| Trade { dir, legs: vec![Leg { i: e, px: x.c[e], w: 1. }], exit_i: i, exit_px: px, reason: why.into(), entry_kind: "close", signal_i: i, open, exits: vec![] };
    for i in from..=to {
        if let Some((d, e, stop, target)) = pos {
            // d = -1 short: the stop is above, the target below; d = 1 the reverse
            let (worst, best) = if d < 0. { (x.h[i], x.l[i]) } else { (x.l[i], x.h[i]) };
            if d * (worst - stop) < 0. { out.push(trade(d, e, i, if d * (x.o[i] - stop) < 0. { x.o[i] } else { stop }, "stop past the extreme of the break", false)); pos = None; }
            else if d * (best - target) >= 0. { out.push(trade(d, e, i, if d * (x.o[i] - target) > 0. { x.o[i] } else { target }, "first swing level", false)); pos = None; }
        }
        if pos.is_none() && i < to {
            match (short[i], long[i]) {
                (Some((stop, target)), None) => pos = Some((-1., i, stop, target)),
                (None, Some((stop, target))) => pos = Some((1., i, -stop, -target)),
                _ => {}
            }
        }
    }
    if let Some((d, e, ..)) = pos { out.push(trade(d, e, to, x.c[to], "open", true)); }
    // the module's exits run from the bar after the signal, which is the entry bar at the next open
    if !at_close(p) { next_open(x, &mut out, to, true, false); }
    out
}

fn follow(x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let near = p.get("near").copied().unwrap_or(0.25).clamp(0.05, 0.5);
    let wide = p.get("wide").copied().unwrap_or(1.5);
    let n = p.get("n").copied().unwrap_or(20.).clamp(5., 250.) as usize;
    let mut out = Vec::new();
    for i in from.max(n.max(20))..=to {
        let rg = x.h[i] - x.l[i];
        let avg = (i - 20..i).map(|k| x.h[k] - x.l[k]).sum::<f64>() / 20.;
        if !(rg > 0. && rg >= wide * avg) { continue; }
        let up = x.h[i] > x.h[i - n..i].iter().fold(f64::MIN, |a, &b| a.max(b)) && x.h[i] - x.c[i] <= near * rg;
        let dn = x.l[i] < x.l[i - n..i].iter().fold(f64::MAX, |a, &b| a.min(b)) && x.c[i] - x.l[i] <= near * rg;
        if up == dn { continue; }
        let dir = if up { 1. } else { -1. };
        out.push(if i < to { day_trade(dir, i, x.c[i], i + 1, x.o[i + 1], "next open", "close", false) } else { day_trade(dir, i, x.c[i], i, x.c[i], "open", "close", true) });
    }
    out
}

fn macd_pullback(x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let n = p.get("n").copied().unwrap_or(20.).clamp(5., 100.) as usize;
    let zero = p.get("zero").copied().unwrap_or(0.) == 1.;
    let stopped = p.get("stop").copied().unwrap_or(0.) == 1.;
    let hist = super::elcim::macd_hist(&x.c, 12, 26, 9);
    let mut out = Vec::new();
    let mut high: Option<usize> = None; // the latest bar that closed at an n-bar high
    let mut pos: Option<(usize, f64)> = None; // entry bar, stop
    for i in 0..=to {
        if i + 1 >= n && x.c[i - (n - 1)..i].iter().all(|&v| x.c[i] > v) { high = Some(i); }
        if let Some((e, stop)) = pos {
            if stopped && x.l[i] < stop { out.push(day_trade(1., e, x.c[e], i, x.o[i].min(stop), "stop under the pullback low", "close", false)); pos = None; continue; }
            if hist[i] < hist[i - 1] { out.push(day_trade(1., e, x.c[e], i, x.c[i], "histogram turns down", "close", false)); pos = None; continue; }
        }
        // 35 bars: the slow average and the signal line have settled
        if pos.is_some() || i < from.max(35) || i >= to { continue; }
        let Some(k) = high.filter(|&k| i > k && i - k <= n) else { continue };
        let turn = if zero { hist[i - 1] <= 0. && hist[i] > 0. } else { x.c[i] < x.c[k] && hist[i] > hist[i - 1] && hist[i - 1] <= hist[i - 2] };
        if turn { pos = Some((i, x.l[k + 1..=i].iter().fold(f64::MAX, |a, &b| a.min(b)))); }
    }
    if let Some((e, _)) = pos { out.push(day_trade(1., e, x.c[e], to, x.c[to], "open", "close", true)); }
    if at_close(p) { return out; }
    // the histogram exit moves to the next open with the entry; the stop stays where it was touched
    let (mut slope, mut rest): (Vec<_>, Vec<_>) = out.into_iter().partition(|t| t.reason == "histogram turns down");
    next_open(x, &mut slope, to, true, true);
    next_open(x, &mut rest, to, true, false);
    slope.append(&mut rest);
    slope.sort_by_key(|t| t.legs[0].i);
    out = slope;
    out
}

fn fade(x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let n = p.get("n").copied().unwrap_or(20.).clamp(10., 50.) as usize;
    let mut out = Vec::new();
    let mut pos: Option<(f64, usize, f64)> = None; // direction, entry bar, stop
    for i in from.max(n.max(20))..=to {
        if let Some((d, e, stop)) = pos {
            let mid = bands(&x.c, i - 1, n).0;
            // d = -1 short: the stop is above, the average below; d = 1 the reverse
            let (worst, best) = if d < 0. { (x.h[i], x.l[i]) } else { (x.l[i], x.h[i]) };
            if d * (worst - stop) < 0. { out.push(day_trade(d, e, x.c[e], i, if d * (x.o[i] - stop) < 0. { x.o[i] } else { stop }, "stop past the thrust bar", "close", false)); pos = None; }
            else if d * (best - mid) >= 0. { out.push(day_trade(d, e, x.c[e], i, if d * (x.o[i] - mid) > 0. { x.o[i] } else { mid }, "middle average", "close", false)); pos = None; }
        }
        if pos.is_none() && i < to {
            let ((m, w), h, l) = (bands(&x.c, i, n), x.h[i], x.l[i]);
            if (i - 20..i).map(|k| x.h[k] - x.l[k]).sum::<f64>() / 20. >= h - l { continue; }
            if h - l.max(m + w) > 0.5 * (h - l) && x.c[i] > m { pos = Some((-1., i, h)); }
            else if h.min(m - w) - l > 0.5 * (h - l) && x.c[i] < m { pos = Some((1., i, l)); }
        }
    }
    if let Some((d, e, _)) = pos { out.push(day_trade(d, e, x.c[e], to, x.c[to], "open", "close", true)); }
    if !at_close(p) { next_open(x, &mut out, to, true, false); }
    out
}

/// a >= b, values within 1e-9 of the price counting as equal (R4 #928).
fn reaches(a: f64, b: f64) -> bool { !crate::connors::dm_gt(b, a, a.abs().max(b.abs())) }

fn second_rise(x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let n = p.get("n").copied().unwrap_or(5.).clamp(2., 20.) as usize;
    let tk = p.get("tk").copied().unwrap_or(0.01);
    let mut out = Vec::new();
    let mut level: Option<(usize, f64)> = None; // the latest confirmed swing high price has not come back to
    let mut pos: Option<(usize, f64, f64, f64)> = None; // entry bar, entry price, stop, target
    for i in 0..=to {
        if let Some((e, ep, stop, target)) = pos {
            if reaches(x.h[i], stop) { out.push(day_trade(-1., e, ep, i, x.o[i].max(stop), "old high violated", "limit", false)); pos = None; }
            else if reaches(target, x.l[i]) { out.push(day_trade(-1., e, ep, i, x.o[i].min(target), "low between the tops", "limit", false)); pos = None; }
        }
        if let Some((q, high)) = level.filter(|&(_, high)| reaches(x.h[i], high - tk)) {
            level = None;
            if pos.is_none() && i >= from && reaches(high, x.o[i]) {
                let (ep, stop) = (x.o[i].max(high - tk), high + tk);
                let target = x.l[q + 1..i].iter().fold(f64::MAX, |a, &b| a.min(b));
                // the rest of the entry bar comes after the fill only on the way up
                if reaches(x.h[i], stop) { out.push(day_trade(-1., i, ep, i, stop, "old high violated", "limit", false)); } else { pos = Some((i, ep, stop, target)); }
            }
        }
        if i >= 2 * n {
            let q = i - n;
            if (q - n..=i).all(|k| k == q || x.h[k] < x.h[q]) { level = Some((q, x.h[q])); }
        }
    }
    if let Some((e, ep, ..)) = pos { out.push(day_trade(-1., e, ep, to, x.c[to], "open", "limit", true)); }
    out
}

fn silent_alarm(x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let mult = p.get("mult").copied().unwrap_or(3.);
    let vn = p.get("vn").copied().unwrap_or(50.).clamp(50., 60.) as usize;
    let m = p.get("m").copied().unwrap_or(20.).clamp(5., 60.) as usize;
    let tk = p.get("tk").copied().unwrap_or(0.01);
    let v = |k: usize| x.r[k].volume.unwrap_or(0.);
    let alarm = |t: usize| {
        let avg = (t - vn..t).map(v).sum::<f64>() / vn as f64;
        let rg = (t - 7..t).map(|k| x.h[k] - x.l[k]).sum::<f64>() / 7.;
        avg > 0. && v(t) > mult * avg && !reaches(x.h[t] - x.l[t], rg)
            && x.h[t] <= x.h[t - m..t].iter().fold(f64::MIN, |a, &b| a.max(b)) && x.l[t] >= x.l[t - m..t].iter().fold(f64::MAX, |a, &b| a.min(b))
    };
    let mut out = Vec::new();
    let mut wait: Option<(f64, f64)> = None; // buy stop, sell stop
    let mut pos: Option<(f64, usize, f64, f64)> = None; // direction, entry bar, entry price, stop
    for i in from.max(vn.max(m))..=to {
        if let Some((d, e, ep, stop)) = pos {
            let stop = if d > 0. { stop.max(x.l[i - 1]) } else { stop.min(x.h[i - 1]) };
            if (d > 0. && reaches(stop, x.l[i])) || (d < 0. && reaches(x.h[i], stop)) {
                out.push(day_trade(d, e, ep, i, if d > 0. { x.o[i].min(stop) } else { x.o[i].max(stop) }, "stop", "stop", false));
                pos = None;
            } else { pos = Some((d, e, ep, stop)); }
        } else if let Some((hi, lo)) = wait {
            let (lg, sh) = (reaches(x.h[i], hi), reaches(lo, x.l[i]));
            let side = match (lg, sh) {
                (false, false) => 0.,
                (true, false) => 1.,
                (false, true) => -1.,
                _ => if x.o[i] >= hi { 1. } else if x.o[i] <= lo { -1. } else if crate::intraday_ep6::ts_high_first(x.o[i], hi, lo) { 1. } else { -1. },
            };
            if side != 0. {
                let (ep, stop) = if side > 0. { (x.o[i].max(hi), lo) } else { (x.o[i].min(lo), hi) };
                wait = None;
                if lg && sh { out.push(day_trade(side, i, ep, i, stop, "stop", "stop", false)); } else { pos = Some((side, i, ep, stop)); }
            }
        }
        if pos.is_none() && i < to && alarm(i) { wait = Some((x.h[i] + tk, x.l[i] - tk)); }
    }
    if let Some((d, e, ep, _)) = pos { out.push(day_trade(d, e, ep, to, x.c[to], "open", "stop", true)); }
    out
}

fn bear_rally(x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let level = p.get("level").copied().unwrap_or(80.).clamp(60., 90.);
    let ma = p.get("ma").copied().unwrap_or(200.).clamp(50., 200.) as usize;
    let w = p.get("w").copied().unwrap_or(5.).clamp(1., 20.) as usize;
    let m = p.get("m").copied().unwrap_or(20.).clamp(5., 60.) as usize;
    let rsi = crate::connors::rsi(&x.c, 14);
    let avg = crate::connors::sma(&x.c, ma);
    let mut out = Vec::new();
    let mut pos: Option<(usize, f64, f64, f64)> = None; // entry bar, entry price, stop, target
    let mut used = 0; // the RSI reading already traded or skipped
    for i in 0..=to {
        if let Some((e, ep, stop, target)) = pos {
            if reaches(x.h[i], stop) { out.push(day_trade(-1., e, ep, i, x.o[i].max(stop), "rally high violated", "limit", false)); pos = None; }
            else if reaches(target, x.l[i]) { out.push(day_trade(-1., e, ep, i, x.o[i].min(target), "low before the rally", "limit", false)); pos = None; }
        }
        if pos.is_some() || i < from.max(ma.max(m).max(w).max(15)) || i >= to { continue; }
        // the latest overbought bar before this one, inside the window
        let Some(k) = (i - w..i).rev().find(|&k| rsi[k] >= level) else { continue };
        if k < used || !crate::connors::dm_gt(avg[i], x.c[i], x.c[i]) || !crate::connors::dm_gt(x.l[i - 1], x.c[i], x.c[i]) { continue; }
        used = i;
        let stop = x.h[k..=i].iter().fold(f64::MIN, |a, &b| a.max(b));
        let target = x.l[i + 1 - m..=i].iter().fold(f64::MAX, |a, &b| a.min(b));
        let ep = x.o[i + 1];
        if reaches(ep, stop) || reaches(target, ep) { continue; }
        pos = Some((i + 1, ep, stop, target));
    }
    if let Some((e, ep, ..)) = pos { out.push(day_trade(-1., e, ep, to, x.c[to], "open", "limit", true)); }
    out
}

fn rsi_rollover(x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let level = p.get("level").copied().unwrap_or(80.).clamp(60., 90.);
    let back = p.get("exit").copied().unwrap_or(0.) == 1.;
    let rsi = crate::connors::rsi(&x.c, 14);
    let s: Vec<f64> = (0..x.c.len()).map(|i| if i < 6 { f64::NAN } else { rsi[i - 6..=i].iter().sum::<f64>() / 7. }).collect();
    let mut out = Vec::new();
    let mut pos: Option<(f64, usize, f64)> = None; // direction, entry bar, entry price
    let (mut sold, mut bought) = (false, false); // this visit to the extreme has given its signal
    for i in 21..to {
        let (a, b) = (s[i - 1], s[i]);
        let mut side = 0.;
        if a >= level && b < a - 1e-9 && !sold { sold = true; side = -1.; }
        if a <= 100. - level && b > a + 1e-9 && !bought { bought = true; side = 1.; }
        if b < level { sold = false; }
        if b > 100. - level { bought = false; }
        if i < from || side == 0. || pos.is_some_and(|(d, ..)| d == side) {
            if let Some((d, e, was)) = pos.filter(|&(d, ..)| back && d * (b - 50.) >= -1e-9) { out.push(day_trade(d, e, was, i + 1, x.o[i + 1], "average back at 50", "limit", false)); pos = None; }
            continue;
        }
        let ep = x.o[i + 1];
        if let Some((d, e, was)) = pos { out.push(day_trade(d, e, was, i + 1, ep, "opposite signal", "limit", false)); }
        pos = Some((side, i + 1, ep));
    }
    if let Some((d, e, ep)) = pos { out.push(day_trade(d, e, ep, to, x.c[to], "open", "limit", true)); }
    out
}

fn third_watch(x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let vn = p.get("vn").copied().unwrap_or(50.).clamp(20., 60.) as usize;
    let expansion = p.get("exit").copied().unwrap_or(0.) == 1.;
    let v = |k: usize| x.r[k].volume.unwrap_or(0.);
    let mut out = Vec::new();
    let mut pos: Option<(usize, f64, f64, bool)> = None; // entry bar, entry price, stop, has closed in profit
    let mut leave = false; // exit = 1: an expansion bar has closed, sell at this open
    for i in 0..=to {
        if let Some((e, ep, mut stop, mut won)) = pos {
            if won { stop = stop.max(x.l[i - 1]); }
            let wide = x.h[i] - x.l[i];
            let sharp = expansion && i > e && x.c[i] > x.o[i] && reaches(wide, 1.5 * (i - 20..i).map(|k| x.h[k] - x.l[k]).sum::<f64>() / 20.);
            if leave { out.push(day_trade(1., e, ep, i, x.o[i], "first expansion bar", "limit", false)); pos = None; leave = false; }
            else if reaches(stop, x.l[i]) { out.push(day_trade(1., e, ep, i, x.o[i].min(stop), "stop", "limit", false)); pos = None; }
            else { leave = sharp; won = won || (!expansion && crate::connors::dm_gt(x.c[i], ep, ep)); pos = Some((e, ep, stop, won)); }
        }
        if pos.is_some() || i < from.max(126).max(vn) || i >= to { continue; }
        let top = x.h[i - 126..i].iter().fold(f64::MIN, |a, &b| a.max(b));
        let avg = (i - vn..i).map(v).sum::<f64>() / vn as f64;
        if !crate::connors::dm_gt(x.c[i], top, x.c[i]) || x.h[i - 20..i].iter().any(|&h| reaches(h, top)) || avg <= 0. || v(i) < 1.5 * avg { continue; }
        let ep = x.o[i + 1];
        if reaches(x.l[i], ep) { continue; } // the next open is already under the stop
        pos = Some((i + 1, ep, x.l[i], false));
    }
    if let Some((e, ep, ..)) = pos { out.push(day_trade(1., e, ep, to, x.c[to], "open", "limit", true)); }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id == SECOND { return (from < to && to < x.r.len()).then(|| second_rise(x, from, to, p)); }
    if id == WATCH { return (from < to && to < x.r.len()).then(|| third_watch(x, from, to, p)); }
    if id == BEAR { return (from < to && to < x.r.len()).then(|| bear_rally(x, from, to, p)); }
    if id == ROLL { return (from < to && to < x.r.len()).then(|| rsi_rollover(x, from, to, p)); }
    if id == ALARM { return (from < to && to < x.r.len()).then(|| silent_alarm(x, from, to, p)); }
    if id == FADE { return (from < to && to < x.r.len()).then(|| fade(x, from, to, p)); }
    if id == FOLLOW { return (from < to && to < x.r.len()).then(|| follow(x, from, to, p)); }
    if id == MACD_PB { return (from < to && to < x.r.len()).then(|| macd_pullback(x, from, to, p)); }
    if id == TWO_B { return (from < to && to < x.r.len()).then(|| two_b(x, from, to, p)); }
    if (id != ID && id != NR72) || from >= to || to >= x.r.len() { return None; }
    let tk = p.get("tk").copied().unwrap_or(0.01);
    let rg = |i: usize| x.h[i] - x.l[i];
    let mut out = Vec::new();
    let nr7 = |i: usize| (1..7).all(|k| rg(i) < rg(i - k));
    let two = id == NR72;
    let (expand, bear) = (p.get("expand").copied().unwrap_or(0.) >= 1., p.get("bear").copied().unwrap_or(0.) >= 1.);
    // Farley's bear hug: a selloff and low relative strength, both over 20 bars (length ours)
    let weak = |t: usize| t >= 20 && x.c[t] < x.c[t - 20] && x.c[t] / x.c[t - 20] < x.bench_c[t] / x.bench_c[t - 20];
    let mut t = from.max(7); // bar 7 is the first with two NR7 bars behind it
    while t < to {
        // NR7 bar t: strictly the narrowest of the last 7 bars
        if !nr7(t) || (two && !nr7(t - 1)) || (bear && !weak(t)) { t += 1; continue; }
        // order levels, then the protective stops (the coil's are the other order's level; NR7-2's sit beyond the first NR7 bar)
        let (hi, lo) = if two { (x.h[t - 4..=t].iter().fold(f64::MIN, |a, &b| a.max(b)) + tk, x.l[t - 4..=t].iter().fold(f64::MAX, |a, &b| a.min(b)) - tk) } else { (x.h[t] + tk, x.l[t] - tk) };
        let (long_stop, short_stop) = if two { (x.l[t - 1] - tk, x.h[t - 1] + tk) } else { (lo, hi) };
        let e = t + 1;
        let (lg, sh) = (!bear && x.h[e] >= hi, x.l[e] <= lo);
        let side = if lg && sh { if x.o[e] >= hi { 1. } else if x.o[e] <= lo { -1. } else if crate::intraday_ep6::ts_high_first(x.o[e], hi, lo) { 1. } else { -1. } } else if lg { 1. } else if sh { -1. } else { t += 1; continue };
        let ep = if side > 0. { x.o[e].max(hi) } else { x.o[e].min(lo) };
        let mut stop = if side > 0. { long_stop } else { short_stop };
        let mut done: Option<(usize, f64)> = None;
        let mut j = e;
        let mut expanded = false;
        while j <= to {
            if j > e { if side > 0. { stop = stop.max(x.l[j - 1]); } else { stop = stop.min(x.h[j - 1]); } }
            let hit = if side > 0. { x.l[j] <= stop } else { x.h[j] >= stop };
            if hit { let px = if j == e { stop } else if side > 0. { x.o[j].min(stop) } else { x.o[j].max(stop) }; done = Some((j, px)); break; }
            if expand && (1..7).all(|k| rg(j) > rg(j - k)) { done = Some((j, x.c[j])); expanded = true; break; }
            j += 1;
        }
        match done {
            Some((jj, px)) => { out.push(day_trade(side, e, ep, jj, px, if expanded { "expansion bar" } else { "stop" }, "stop", false)); t = jj + 1; }
            None => { out.push(day_trade(side, e, ep, to, x.c[to], "open", "stop", true)); break; }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// R4 #974 (invented prices): 32.65 is midway between the two orders 32.82 and 32.48, but float says nearer the lower.
    #[test]
    fn coil_expansion_exit_and_bear_side_only() {
        let mk = |v: Vec<(f64, f64, f64, f64)>| -> Vec<crate::Row> { v.into_iter().enumerate().map(|(i, (o, h, l, c))| crate::Row { ticker: "T".into(), date: format!("2001-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: None }).collect() };
        // 7 wide bars, an NR7, then a wide bar up through the sell-side's other order
        let rows = mk([vec![(10., 11., 9., 10.); 7], vec![(10., 10.2, 9.8, 10.), (10., 13., 9.9, 12.5), (12.5, 12.6, 12.4, 12.5)]].concat());
        let t = run("fmnr7_coil", &Ctx::new(&rows, &rows, &[]), 0, 9, &Params::from([("expand".to_string(), 1.)])).unwrap();
        assert_eq!((t[0].dir, t[0].exit_i, t[0].exit_px), (1., 8, 12.5));
        assert!(run("fmnr7_coil", &Ctx::new(&rows, &rows, &[]), 0, 9, &Params::from([("bear".to_string(), 1.)])).unwrap().is_empty());
    }
    #[test]
    fn an_open_midway_takes_the_long_side_despite_rounding() {
        let mut b = [vec![(32.6, 33.2, 32.2, 32.6); 7], vec![(32.73, 32.81, 32.49, 32.63), (32.65, 32.84, 32.41, 32.82)]].concat();
        let rows: Vec<crate::Row> = b.drain(..).enumerate().map(|(i, (o, h, l, c))| crate::Row { ticker: "T".into(), date: format!("2001-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: None }).collect();
        let x = Ctx::new(&rows, &rows, &[]);
        assert_eq!(run("fmnr7_coil", &x, 0, 8, &Params::new()).unwrap()[0].dir, 1.);
    }
    /// Invented prices: swing high 110 at bar 2, low 100 at bar 4, broken at bar 9, closed back at bar 10, first swing level 100 reached at bar 12.
    #[test]
    fn a_broken_high_that_fails_is_sold_and_covered_at_the_swing_low() {
        let hl = [(105., 103.), (106., 104.), (110., 107.), (107., 104.), (104., 100.), (105., 102.), (106., 103.), (107., 104.), (108., 105.), (111., 108.), (111., 107.), (108., 103.), (104., 99.)];
        let close = [104., 105., 108., 105., 101., 104., 105., 106., 107., 110.5, 108., 104., 100.];
        let rows: Vec<crate::Row> = hl.iter().zip(close).enumerate().map(|(i, (&(h, l), c))| crate::Row { ticker: "T".into(), date: format!("2001-01-{:02}", i + 1), open: c, high: h, low: l, close: c, volume: None }).collect();
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(TWO_B, &x, 0, rows.len() - 1, &Params::from([("n".to_string(), 2.)])).unwrap();
        assert_eq!((t.len(), t[0].dir, t[0].legs[0].i, t[0].exit_i, t[0].exit_px), (1, -1., 11, 12, 100.));
        let t = run(TWO_B, &x, 0, rows.len() - 1, &Params::from([("n".to_string(), 2.), ("fill".to_string(), 1.)])).unwrap();
        assert_eq!(t[0].legs[0].i, 10);
    }
    /// Invented bars: ranges shrink so bars 6 and 7 are both NR7; bar 8 breaks the 5-bar high 108 and holds above the first NR7 low.
    #[test]
    fn a_second_nr7_in_a_row_buys_the_five_bar_breakout() {
        let hl = [(112., 100.), (111., 101.), (110., 102.), (108., 102.), (108., 103.), (107., 103.), (106., 103.5), (105.5, 103.5), (110., 105.)];
        let rows: Vec<crate::Row> = hl.iter().enumerate().map(|(i, &(h, l))| crate::Row { ticker: "T".into(), date: format!("2001-01-{:02}", i + 1), open: (h + l) / 2., high: h, low: l, close: (h + l) / 2., volume: None }).collect();
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(NR72, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert_eq!((t.len(), t[0].dir, t[0].legs[0].i, t[0].legs[0].px), (1, 1., 8, 108.01));
    }
    fn invented(b: &[(f64, f64, f64, f64, f64)]) -> Vec<crate::Row> {
        b.iter().enumerate().map(|(i, &(o, h, l, c, v))| crate::Row { ticker: "T".into(), date: format!("2001-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: o, high: h, low: l, close: c, volume: Some(v) }).collect()
    }
    /// Invented prices: swing high 110 at bar 2, low 100 at bar 4; bar 6 rises into 109.99 and is covered at the low on bar 8.
    #[test]
    fn the_second_rise_is_sold_below_the_old_high() {
        let rows = invented(&[(104., 105., 103., 104., 1.), (105., 106., 104., 105., 1.), (108., 110., 107., 108., 1.), (105., 107., 104., 105., 1.), (101., 104., 100., 101., 1.), (102., 105., 101., 104., 1.), (108., 110., 107., 109., 1.), (108., 109., 104., 105., 1.), (103., 104., 99., 100., 1.)]);
        let t = run(SECOND, &Ctx::new(&rows, &rows, &[]), 0, 8, &Params::from([("n".to_string(), 2.)])).unwrap();
        assert_eq!((t.len(), t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (1, 6, 109.99, 8, 100.));
    }
    /// Invented bars: 50 bars of range 4 and volume 100, then a range-2 bar on volume 400; the next bar rises through it.
    #[test]
    fn a_silent_alarm_is_traded_the_way_price_leaves_the_bar() {
        let mut b = vec![(100., 102., 98., 100., 100.); 50];
        b.extend([(100., 101., 99., 100., 400.), (100.5, 103., 100., 102., 100.), (102., 103., 99.5, 100., 100.)]);
        let rows = invented(&b);
        let t = run(ALARM, &Ctx::new(&rows, &rows, &[]), 0, 52, &Params::new()).unwrap();
        assert_eq!((t.len(), t[0].dir, t[0].legs[0].i, t[0].legs[0].px, t[0].exit_px), (1, 1., 51, 101.01, 100.));
    }
    /// Invented bars: 20 quiet bars of range 2, then a range-6 bar to a new high closing near it; the next open is 108.
    #[test]
    fn a_wide_close_at_a_new_high_is_held_to_the_next_open() {
        let mut b = vec![(100., 101., 99., 100.); 20];
        b.extend([(100., 106., 100., 105.5), (108., 109., 107., 107.)]);
        let rows: Vec<crate::Row> = b.iter().enumerate().map(|(i, &(o, h, l, c))| crate::Row { ticker: "T".into(), date: format!("2001-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: None }).collect();
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(FOLLOW, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert_eq!((t.len(), t[0].dir, t[0].legs[0].px, t[0].exit_px, t[0].open), (1, 1., 105.5, 108., false));
    }
    #[test]
    fn macd_pullback_trades_are_long_and_exit_after_entry() {
        let rows = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(MACD_PB, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().all(|t| t.dir == 1. && t.exit_i >= t.legs[0].i));
    }
    /// Invented bars: 20 closes near 100, then a bar 104-112 that lies wholly above the top band; the average is reached next bar but one.
    #[test]
    fn a_bar_thrust_over_the_top_band_is_sold_back_to_the_average() {
        let mut b: Vec<(f64, f64, f64, f64)> = (0..20).map(|i| { let c = 100. + (i % 2) as f64; (c, c + 1., c - 1., c) }).collect();
        b.extend([(105., 112., 104., 110.), (108., 109., 106., 107.), (105., 106., 100., 101.)]);
        let rows: Vec<crate::Row> = b.iter().enumerate().map(|(i, &(o, h, l, c))| crate::Row { ticker: "T".into(), date: format!("2001-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: None }).collect();
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(FADE, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert_eq!((t.len(), t[0].dir, t[0].legs[0].px, t[0].exit_i, t[0].reason.as_str()), (1, -1., 108., 22, "middle average"));
    }
    #[test]
    fn bear_rally_and_rollover_keep_their_sides() {
        let rows = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&rows, &rows, &[]);
        let p: Params = [("level".to_string(), 60.), ("ma".to_string(), 50.)].into_iter().collect();
        assert!(run(BEAR, &x, 0, rows.len() - 1, &p).unwrap().iter().all(|t| t.dir == -1. && t.exit_i >= t.legs[0].i));
        let t = run(ROLL, &x, 0, rows.len() - 1, &p).unwrap();
        assert!(t.windows(2).all(|w| w[0].dir != w[1].dir && w[0].exit_i == w[1].legs[0].i));
    }
    /// Invented bars: 126 quiet bars with the top early, then a close above it on double volume; the next bar falls through its low.
    #[test]
    fn a_third_watch_breakout_is_bought_next_open_and_stopped_under_its_low() {
        let mut b: Vec<(f64, f64, f64, f64, f64)> = vec![(100., 101., 99., 100., 10.); 130];
        b[5].1 = 105.;
        b.extend([(100., 108., 100., 107., 30.), (107., 108., 106., 107., 10.), (107., 107., 99., 99., 10.)]);
        let rows: Vec<crate::Row> = b.iter().enumerate().map(|(i, &(o, h, l, c, v))| crate::Row { ticker: "T".into(), date: format!("2001-{:02}-{:02}", i / 28 + 1, i % 28 + 1), open: o, high: h, low: l, close: c, volume: Some(v) }).collect();
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(WATCH, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert_eq!((t.len(), t[0].legs[0].i, t[0].exit_i, t[0].exit_px), (1, 131, 132, 100.));
    }
    #[test]
    fn fmnr7_runs() {
        let rows = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(ID, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().all(|t| t.dir == 1. || t.dir == -1.));
    }
}
