//! Suri Duddella, "Trade Chart Patterns Like The Pros" (surinotes.com, 2007; research share Trading Knowledge I/Suri Duddella -
//! Trade Chart Patterns Like The Pros (Included TS Code) (surinotes.com)/). Book id `sdtcp`. Three rules with their own entry,
//! stop and target or time exit: n-Bar Rallies/Declines (p.28-31), NR7ID with previous-bar breakout (p.32-35) and the Donchian
//! 4-week channel with an ATR target (p.124-127). Lane K8 (titles loop, 1 Nov 2026); independent check
//! authors/titles-1030/K8w/k8_ref.py (header). The book's other patterns are held (see the notes).
use crate::connors::{atr, Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

/// The three minute cards (R4 #1195), admitted through intraday_ep::M1 and K5_US_NOCMP (SPY and the NIFTY futures).
#[path = "sdtcp_min.rs"]
pub mod min;

/// Admitted ids (authors/titles-1030/K8w/k8_ref.py (header)).
pub const REVIEWED: &[&str] = &["sdtcp_nbar", "sdtcp_nr7id", "sdtcp_donchian",
    "sdtcp_3lpb", "sdtcp_market_structure", "sdtcp_bar_groups", "sdtcp_matching", "sdtcp_wr7od",
    "sdtcp_abc", "sdtcp_fractal", "sdtcp_gartley", "sdtcp_bat", "sdtcp_butterfly", "sdtcp_crab",
    "sdtcp_lrc", "sdtcp_pitchfork", "sdtcp_fib_bands", "sdtcp_arc",
    "sdtcp_three_hills", "sdtcp_spike_ledge", "sdtcp_v_top", "sdtcp_dragon", "sdtcp_sea_horse"];
const PATTERNS: [&str; 20] = ["sdtcp_3lpb", "sdtcp_market_structure", "sdtcp_bar_groups", "sdtcp_matching", "sdtcp_wr7od",
    "sdtcp_abc", "sdtcp_fractal", "sdtcp_gartley", "sdtcp_bat", "sdtcp_butterfly", "sdtcp_crab",
    "sdtcp_lrc", "sdtcp_pitchfork", "sdtcp_fib_bands", "sdtcp_arc",
    "sdtcp_three_hills", "sdtcp_spike_ledge", "sdtcp_v_top", "sdtcp_dragon", "sdtcp_sea_horse"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

macro_rules! common { () => { " One position at a time; exits are tested from the bar after the entry bar (daily bars cannot show the order of moves inside the entry bar); when a stop and a target are both inside one bar, the stop is taken. Stop entries fill at the level or at the open when the bar gaps through it; the same for stop exits and targets. One tick = 0.01 on US prices, 0.05 on NSE. The book's examples are Russell 2000 e-mini tick charts and daily/weekly US stocks ('any time-frame'): daily ETFs, US/India indices and stocks are a declared application. No printed results. The book's other patterns have their own cards or are not yet coded." } }
const NBAR: &str = concat!("[Declared readings] A new-low bar = a low below the lowest low of the 21 bars before it ('at least a 21-bar new high and new-low'); the setup = a streak of at least 3 such bars in a row ('at least 3 new highs or 3 new lows successively'), the whole streak counted. Buy stop one tick above the high of the last new-low bar, live for the next 3 bars (p.xix: 'valid for the next 3 to 5 bars'; setting 1 to 5) and replaced by a newer setup; it is not cancelled by price moving past the stop level before the fill ('After an exhaustion move, enter a long one tick ... above the last falling bar's high'). Stop one tick below the lowest low of the streak; target = entry + 62% of the streak's range (highest high to lowest low of its bars; 'a target 62% to 100%'; 100% is an option). Short mirror on new-high streaks; long only is an option; when a bar ends both streaks the long setup is used.", common!());
const NR7: &str = concat!("[Declared readings] NR7 = a daily range narrower than each of the 6 days before; inside day = high below the previous high and low above the previous low (p.32). 'enter a long trade on the next day if the price trades 10 cents above the previous days high or enter a short if the price trades 10 cents below the previous days' low' (the GOOG daily version, p.34): 0.10 above or below, the next day only; a day that trades both levels is skipped (the order is unknown on daily bars). 'Trade stops are placed on the other end of NR7ID against the trade'; 'should be closed within 1-3 bars (days)': out at the close of the 3rd day counting the entry day (1 and 2 are options). The ORB version (10-bar open-to-high/low distances) is not coded.", common!());
const LPB: &str = "[Declared readings] Three line break drawn on daily closes (a new box on a close beyond the last box; a reversal only on a close beyond the last three boxes). A trade is taken on the close that draws a reversal box, at that close (the box edge); a stop order beyond the box is not used because 5 to 10% of its trades also reached the stop on the entry day, an order daily bars cannot show. Stop one tick beyond the other end of that box; target twice the box length from the entry. Both sides. One position at a time; when a stop and a target are both inside one bar, the stop is taken. One tick = 0.01 on US prices, 0.05 on NSE.";
const MS: &str = "[Declared readings] Market Structure Low: a close below the 20 closes before it (the downtrend test, not printed), then a lower close, then a higher close. Long on the first close within the next 3 bars above the highest close of the three candles (p.14; the p.17 trigger, the third candle's high, is a setting), at that close. The structure is dropped if price trades below its low first. Stop one tick below the structure's low; out on the close that triggers the opposite (High) structure, which also reverses the trade. No 'key level' filter. When a bar opens beyond the stop the exit is at the open. One tick = 0.01 on US prices, 0.05 on NSE.";
const BG: &str = "[Declared readings] The printed three- and four-bar groups (p.21-22, pictures; group 1 by default, 2, 3, 4, 7 and 8 as settings; groups 5 and 6 are not coded). Stop order one tick beyond the printed bar, live for 3 bars (p.xix), filled at the open when the bar gaps through it. Stop one tick beyond the group. Target = the last major swing beyond the entry level, a swing being a high (low) with 5 bars each side that are not beyond it (not printed); no trade without one. Exits are tested from the bar after entry; when a stop and a target are both inside one bar, the stop is taken. Groups 2 and 4 put more of their trades' stops inside the entry bar than group 1 on some markets.";
const MT: &str = "[Declared readings] Three or more bars in a row with lows (highs) within 0.1% of each other (not printed). The breakout bar is the first close above the highest high (below the lowest low) of those bars within 3 bars. Stop order one tick beyond that bar, live 3 bars; stop one tick beyond the pattern; half out at one breakout-bar length, half at two (the split is not printed). Both sides. When a stop and a target are both inside one bar, the stop is taken.";
const WR: &str = "[Declared readings] A daily range wider than each of the 6 before that is also an outside bar. Trend = the close against its 50-day average (not printed; 0 takes either side). Stop order one tick beyond the bar in the trend's direction, live 3 bars (p.xix); stop one tick beyond the other end; target 50% of the bar's range from the entry level (50 to 100% printed). When a stop and a target are both inside one bar, the stop is taken. On QQQ, NDX, NIFTY 50 and Indian stocks 5.1 to 5.9% of trades had both on one day, so no results are published there.";
const ABC: &str = "[Declared readings] Swing = a high (low) with 5 bars each side that are not beyond it, known 5 bars later (not printed). Bullish: swing low A, swing high B, swing low C above A, C retracing at least 38.2% of AB (the least retracement is a setting), price neither above B nor below C since. Buy stop one tick above B, live 3 bars (p.xix); stop one tick below C; target 100% of AB from C. Short mirror. When a stop and a target are both inside one bar, the stop is taken.";
const FR: &str = "[Declared readings] Five bars: three with higher highs, then two with lower lows (p.66), their low below the 20 lows before them ('after a prolonged downtrend'; 20 is not printed). Within 3 bars a close above the previous bar's high; buy stop one tick above that bar, live 3 bars; stop one tick below the pattern's low; target the last swing high (5 bars each side) above the entry. The book's short side (p.68, stop one tick above the narrow trigger bar) is a setting that is off: 13 to 27% of its trades reached the stop on the entry day, an order daily bars cannot show.";
macro_rules! xabc { ($own:literal) => { concat!("[Declared readings] Swing = a high (low) with 5 bars each side that are not beyond it, known 5 bars later (not printed). Bullish: swing low X, high A, low B, high C below A. D = the low after C inside the printed range, without price passing C first. A later bar with a higher high confirms ('wide range or higher high'; only the higher high is used); buy stop one tick above it, live 3 bars (p.xix). Targets above the entry level only. Short mirror. When a stop and a target are both inside one bar, the stop is taken. ", $own) } }
const GARTLEY: &str = xabc!("B 38.2-61.8% of XA, C 61.8% of AB plus or minus 0.05 (the band is not printed; the p.74 drawing shows 38.2-88.6% under a wrong label), D 61.8-78.6% of XA. Targets C then A, half each (the split is not printed). Printed and not tested: D at 127-162% of BC, AB=CD, the wide-range confirmation.");
const BAT: &str = xabc!("B below 61.8% of XA, D 88.6% of XA plus or minus 0.05 (not printed). No C ratio is printed: C only has to lie between B and A. Stop under X, target A. Printed and not tested: 1.27 AB=CD and 1.62 of BC in the reversal zone, the wide-range confirmation.");
const BUTTERFLY: &str = xabc!("B 78.6-88.6% of XA, C 38.2-88.6% of AB (p.84 drawing), D 127% of XA plus or minus 0.05 (not printed). Target A. Printed and not tested: AB=CD, C outside the XA range (p.84 allows it; here C stays below A), the wide-range confirmation.");
const CRAB: &str = xabc!("B 61.8% and D 162% of XA, each plus or minus 0.05 (not printed). No C ratio is printed: C only has to lie between B and A. Targets B, C, A, equal parts (the split is not printed). Printed and not tested: 127% of AB and 262-362% of BC in the reversal zone, the wide-range confirmation.");
const LRC: &str = "[Declared readings] Least-squares line over the closes of the 12 bars before (12 to 15 printed); the channel is 2 standard deviations of the residuals each side (not printed). A close above the upper line: buy stop one tick above that bar, live 3 bars (p.xix); stop one tick below the lowest low of the channel bars; target = that low plus the high-to-low range of the 12 bars before the channel (how the prior range is measured is not printed). Short mirror. When a stop and a target are both inside one bar, the stop is taken.";
const PF: &str = "[Declared readings] Standard fork through the last three swings A, B, C (a swing has 5 bars each side; not printed). A bar that trades at or below the lower line and closes above it is bought at that close (the fill at the touch is not printed); stop one tick below that bar (the distance is not printed); target the median line's value on the signal bar. Short mirror on the upper line. Schiff forks are not coded. When a stop and a target are both inside one bar, the stop is taken.";
const FIB: &str = "[Declared readings] EMA 34 of closes (21 and 89 also printed) and an 8-bar exponential average of the true range; outer band 4.23. After at least 1 close below the lower outer band (the number of bars is not printed), the first close back inside: buy stop one tick above that bar, live 3 bars (p.xix); stop one tick below the lowest low since price closed outside; target the average on the signal bar. Short mirror. When a stop and a target are both inside one bar, the stop is taken.";
const ARC: &str = "[Declared readings] A vertical rise = a swing high 30% or more above the lowest low of the 60 bars before it (not printed). A failed test = a later, lower swing high (5 bars each side); short at the close that confirms the second one; stop 2 ticks above the peak; target 62% of the rise down from the peak. The trend-line entry is not coded. Short side only. When a stop and a target are both inside one bar, the stop is taken.";
const HILLS: &str = "[Declared readings] Swing = 5 bars each side. Three hills = the last two completed swings plus the current one: each gives back 50-61.8% of its rise, with rising lows and a rising top. The line runs from the start of the first hill to the low of the third; short at the first close below it, while that close is above the target. Stop one tick above the top; target = top less 62% of the whole rise. The second (long) trade after the fall is not coded.";
const LEDGE: &str = "[Declared readings] Spike = a new 20-bar low (short side: high). Ledge = the 4 to 20 bars after it that hold that low, with at least two highs within 0.1% of the ledge high and two lows within 0.1% of its low. After a close above the ledge, buy one tick above that bar, live 3 bars (p.xix); stop one tick below the ledge. Target = the gap level when the spike bar gapped, else the last swing high (5 bars each side) before the spike.";
const VTOP: &str = "[Declared readings] A sharp rally = a high 20% or more above the lowest low of the 60 bars before it. The line joins that low to the latest swing low (2 bars each side) before the high. After a close below the line, sell one tick under that bar's low, live 3 bars (p.xix). Stop one tick above the high of the V (the printed longer-term stop: the stop above the trend line is often hit on the entry day, and daily prices cannot order the two). Target = the low where the rally began. Short side only.";
const DRAGON: &str = "[Declared readings] Swing = 5 bars each side. Head and hump are swing highs, the first leg low between them; the hump gives back 38-50% of the first leg. Second leg 0.618 to 1.27 of the first, its low within 5% of the first low. Buy at the first close above the line from head to hump (the book's aggressive entry). Stop one tick below the lower leg; targets 127% of the second leg and the head, half each. Oscillator divergence, key reversal bar and volume are not tested. Mirror short.";
const SEA: &str = "[Declared readings] Swing = 5 bars each side. A fall from A to B and a return to C of 38-50%, then a close above C after a low D under B. Buy one tick above that bar, live 3 bars (p.xix); stop one tick below B (the low in the book's examples); target C plus the C-to-D range. The steepness of the fall is not tested. Mirror short.";
const DON: &str = concat!("[Declared readings] 4 weeks = 20 trading days. Long on a stop at the highest high of the 20 bars before today ('Enter long ... when price exceeds the highest high of a 4-week range'), short at the 20-bar lowest low; a day that crosses both is skipped. Target = 2 x Wilder ATR(14) from the entry price (the book: '1.5 to 2 Average True Ranges'; the ATR period is not printed; 1.5 is an option), using the ATR known at the previous close. Stop = the channel's mid-point when the trade is entered ('Protect trades at mid-channel level'; the 10-day low/high alternative is not used). The mid-channel is fixed when the order is placed, as in the worked example (\"Place a 'stop' order at mid channel above the trade entry bar\"); the general text names the channel line, so this is one more unstated choice. After an exit the next breakout re-enters.", common!());

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, rules, notes| StrategyDef { id, name, group: "Duddella Trade Chart Patterns", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: "sdtcp", rules, notes, claim: None };
    let mut v = vec![
        d("sdtcp_nbar", "n-Bar Decline / Rally: after 3+ successive 21-bar new lows, buy a tick above the last bar's high; 62% target, stop under the run", &[
            "F|\"Prices must make at least a 21-bar new high and new-low, and at least 3 new highs or 3 new lows successively\" (p.28)",
            "E|\"After an exhaustion move, enter a long one tick or 5 cents above the last falling bar's high, or enter a short one tick below the last rising bar's low\" (p.28)",
            "X|\"Place a stop order one tick below the low of the falling bar in a long setup\"; \"Place a target 62% to 100% of the entire range of n-bar Rally/Declines\" (p.28)"], NBAR),
        d("sdtcp_nr7id", "NR7 inside day: next day 10 cents beyond its high or low, stop at the other end, out within 3 days", &[
            "F|\"NR7 is defined as the daily range which is narrower than the prior 6-Day range\"; inside day \"completely encompassed by the previous days' range\" (p.32)",
            "E|\"enter a long trade on the next day if the price trades 10 cents above the previous days high or enter a short if the price trades 10 cents below the previous days' low\" (p.34)",
            "X|\"Trade stops are placed on the other end of NR7ID against the trade ... should be closed within 1-3 bars (days)\" (p.34)"], NR7),
        d("sdtcp_donchian", "Donchian 4-week breakout with a 2-ATR target and a mid-channel stop", &[
            "E|\"Enter long or cover short when price exceeds the highest high of a 4-week range. Enter a short when price falls below the lowest-low of a 4-week range\" (p.124)",
            "X|\"Exit trades when prices reach 1.5 to 2 Average True Ranges from the entry\"; \"Protect trades at mid-channel level\" (p.124)"], DON),
        d("sdtcp_3lpb", "Three line price break reversal: enter on the reversal box, stop at its other end, target twice its length", &[
            "E|\"A 'long' entry is placed at 831 level\", on the candle that \"closed above the high of the three candles\" (p.10)",
            "X|\"A stop order is placed at the low of this breakout candle\"; \"use 2 times the length of the bar as the target\" (p.10)"], LPB),
        d("sdtcp_market_structure", "Market Structure Low / High: buy the close above the three-candle structure, stop under it", &[
            "F|\"A new low, lower low, higher low of CLOSE\" (p.14)",
            "E|\"A MSL based long is triggered when prices close above the highest close value\" (p.14)",
            "X|\"Place a 'stop' order one-tick below the low of the MSL\"; \"Target a reversal MSH formation\" (p.17)"], MS),
        d("sdtcp_bar_groups", "Three-bar groups: trade beyond the printed bar, stop beyond the group, target the last major swing", &[
            "E|\"Trade above H[3]\" after H[3]>H[2], C[2]<C[1], L[1]>L[2], H[1]>H[2] (group 1, p.21)",
            "X|\"targets are usually at a major swing high or major swing low\"; \"place a stop order below the lowest low of the three bars\" (p.20)"], BG),
        d("sdtcp_matching", "Matching highs / lows: enter beyond the breakout bar, targets one and two bar lengths", &[
            "E|\"a 'long' trade may be entered above the high of the breakout bar\" (p.24)",
            "X|\"Place a 'stop' order below the low of the pattern\"; targets at one and two times the length of the breakout bar (p.24)"], MT),
        d("sdtcp_wr7od", "Widest-range-of-7 outside day, traded with the trend", &[
            "F|\"the widest range in the last 7 bars\" and an outside bar; \"Trades are only entered in the direction of the current trend\" (p.36)",
            "E|\"trade only 'long' one tick above the high of the WR7OD bar\" (p.36)",
            "X|\"'stop' order one-tick below the low\"; \"targets of 50% to 100% of the WR7OD range\" (p.36)"], WR),
        d("sdtcp_abc", "AB=CD: after a retracement, buy above B, stop under C, target one AB from C", &[
            "E|\"After 'BC' retracement, enter a 'long' trade one-tick above the B\" (p.63)",
            "X|\"Place a 'stop' order one-tick below the low of 'C'\"; \"Target 100% of the AB range from level C to D\" (p.63)"], ABC),
        d("sdtcp_fractal", "Five-bar fractal: buy above the bar that closes over the one before", &[
            "F|\"This 'Fractal' has three bars with higher highs and two bars with lower lows\" (p.66)",
            "E|\"wait for a bar to close above the previous bar's high and enter a 'long' trade above the previous bar's high\" (p.67)",
            "X|\"Enter a 'stop' loss order below the 'Fractal' patterns low\"; \"Place a 'target' at previous 'swing high'\" (p.67)"], FR),
        d("sdtcp_gartley", "Gartley XABCD: buy the reversal from D, stop under D, targets C and A", &[
            "F|B \"within 0.382 to 0.618 of XA range\", D \"within 0.618 to 0.786 of XA swing\" (p.74)",
            "E|\"Trades are only placed after 'D' formation and if the market makes a reversal bar (wide-range or higher-high) from the PRZ\" (p.74)",
            "X|\"a 'stop' is placed below D\"; \"The first set of targets are the price levels of C and A\" (p.74)"], GARTLEY),
        d("sdtcp_bat", "Bat XABCD: D at 88.6% of XA, stop under X, target A", &[
            "F|\"the B (center) retracement should be less than 0.618 of XA swing\"; \"0.886 XA retracement\" (p.80)",
            "E|\"Enter a 'long' trade one tick above the high of the confirmation (higher-high or wide range) bar\" (p.80)",
            "X|\"Place a stop order one tick below X level\"; \"First targets may be set at A level\" (p.80)"], BAT),
        d("sdtcp_butterfly", "Butterfly XABCD: D beyond X near 127% of XA, target A", &[
            "F|\"the pattern must have 0.786 to 0.886 of XA swing\"; D near 1.27 of XA (p.84)",
            "E|\"wait for a confirmation bar ... Enter one tick above the high of the confirmation bar\" (p.84)",
            "X|\"Place a 'stop' order below (bullish) the low of the 'Butterfly' pattern\"; targets at 100% of AD (p.84)"], BUTTERFLY),
        d("sdtcp_crab", "Crab XABCD: D at 162% of XA, targets B, C and A", &[
            "F|\"0.618 XA retracement to form the center retracement 'B' level\"; D at 1.62 of XA (p.88)",
            "E|\"Enter a 'long' trade above the confirmation bar\" (p.88)",
            "X|\"Place a 'stop' order below the low of the PRZ level\"; \"Set targets at 'B', 'C' and 'A' levels\" (p.88)"], CRAB),
        d("sdtcp_lrc", "Regression channel breakout: enter beyond the bar that closes outside, target the prior range", &[
            "E|\"Traders enter above the high of the breakout bar for a 'long' trade\" (p.134)",
            "X|\"The range prior to the LRC formation would be the target\"; \"1 tick below the low of LRC for 'long' trades\" (p.134)"], LRC),
        d("sdtcp_pitchfork", "Andrews pitchfork: buy the lower line, sell the upper, target the median", &[
            "E|\"when prices reach the bottom trend line, enter a long position\" (p.138)",
            "X|\"The targets for 'Pitchfork' are usually at the median line\"; \"place a 'stop' order below the lower pitchfork line\" (p.138)"], PF),
        d("sdtcp_fib_bands", "Fibonacci bands: buy the return inside the outer band, target the average", &[
            "E|\"When prices are traded inside the band, enter a 'long' trade 1 tick above the high of the previous bar\" (p.151)",
            "X|\"Place a 'stop' order below the low of the recent 'swing low' outside the Fibonacci Band\"; \"Targets can be set using the moving average\" (p.151)"], FIB),
        d("sdtcp_arc", "Parabolic arc: short the second failed test of the peak, target 62% of the rise", &[
            "E|\"Enter a 'short' trade at the second failed attempt to test the peak\" (p.176)",
            "X|\"Protect the trade by placing few ticks above the high point\"; \"Most 'Parabolic arc' patterns have a significant correction of 62% from the top\" (p.176)"], ARC),
        d("sdtcp_three_hills", "Three hills: short the close below the line under three rising hills, target 62% of the rise", &[
            "F|\"Each hill retraces to a minimum of 0.5 to 0.618\" (p.180)",
            "E|\"The first trade occurs on the close below the trend line\" (p.180)",
            "X|\"The first trade target (Short) is 62% of prior swing length\"; stop above the B level (p.180)"], HILLS),
        d("sdtcp_spike_ledge", "Spike and ledge: trade the break of the flat ledge after a climax bar", &[
            "F|\"a series of bars with matching lows and highs within a certain number of bars, namely 20\" (p.188)",
            "E|\"Wait for a clear breakdown or breakout and enter at the low (or high) of this bar\" (p.188)",
            "X|\"Place a 'stop' order on the opposite side of the 'Ledge' pattern\"; target the gap level or the prior major swing (p.188)"], LEDGE),
        d("sdtcp_v_top", "V top: short after a sharp rally breaks its line, target where it began", &[
            "E|\"A close below the trend line signals a breakdown\" (p.222)",
            "X|\"A target is set at the 'swing low' of the pattern before the rally\"; \"A longer-term stop would be above the high\" (p.222)"], VTOP),
        d("sdtcp_dragon", "Dragon: two legs under a hump, buy the close above the head-to-hump line", &[
            "F|The hump is \"38% to 50% of the range from head to the low of the first leg\" (p.246)",
            "E|\"Aggressive traders enter a 'long' trade when the price closes above the trend line\" (p.246)",
            "X|\"Targets are usually at 127% of the second leg range and another target is set at near the 'head level\" (p.246)"], DRAGON),
        d("sdtcp_sea_horse", "Sea Horse: after a lower low, buy the close back above the retracement high", &[
            "F|\"the retracement occurs from 38% to 50% of the prior swing\" (p.252)",
            "E|\"Wait for the prices to close above the retracement level at C\" (p.252)",
            "X|\"Place a 'stop' order below the 'swing low' prior to the retracement level\" (p.252)"], SEA),
    ];
    v.extend(min::cards());
    v
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        "sdtcp_nbar" => Some(("sdtcp_nbar", "Duddella n-Bar Rally/Decline", "21-bar, 3 bars, 62%")),
        "sdtcp_nr7id" => Some(("sdtcp_nr7id", "Duddella NR7ID breakout", "10 cents, 3 days")),
        "sdtcp_donchian" => Some(("sdtcp_donchian", "Duddella Donchian 4-week", "20 days, 2 ATR")),
        "sdtcp_3lpb" => Some(("sdtcp_3lpb", "Duddella three line break", "3 lines, 2x box")),
        "sdtcp_market_structure" => Some(("sdtcp_market_structure", "Duddella Market Structure", "20-close low")),
        "sdtcp_bar_groups" => Some(("sdtcp_bar_groups", "Duddella three-bar groups", "group 1")),
        "sdtcp_matching" => Some(("sdtcp_matching", "Duddella matching highs/lows", "3 bars, 0.1%")),
        "sdtcp_wr7od" => Some(("sdtcp_wr7od", "Duddella WR7 outside day", "50-day trend, 50%")),
        "sdtcp_abc" => Some(("sdtcp_abc", "Duddella AB=CD", "38.2% retracement")),
        "sdtcp_fractal" => Some(("sdtcp_fractal", "Duddella five-bar fractal", "20-bar low")),
        "sdtcp_gartley" => Some(("sdtcp_gartley", "Duddella Gartley", "targets C, A")),
        "sdtcp_bat" => Some(("sdtcp_bat", "Duddella Bat", "target A")),
        "sdtcp_butterfly" => Some(("sdtcp_butterfly", "Duddella Butterfly", "target A")),
        "sdtcp_crab" => Some(("sdtcp_crab", "Duddella Crab", "targets B, C, A")),
        "sdtcp_lrc" => Some(("sdtcp_lrc", "Duddella regression channel", "12 bars, 2 SD")),
        "sdtcp_pitchfork" => Some(("sdtcp_pitchfork", "Duddella pitchfork", "median line")),
        "sdtcp_fib_bands" => Some(("sdtcp_fib_bands", "Duddella Fibonacci bands", "EMA 34, 4.23")),
        "sdtcp_arc" => Some(("sdtcp_arc", "Duddella parabolic arc", "30% rise, 62%")),
        "sdtcp_three_hills" => Some(("sdtcp_three_hills", "Duddella three hills", "62% target")),
        "sdtcp_spike_ledge" => Some(("sdtcp_spike_ledge", "Duddella spike and ledge", "20-bar spike")),
        "sdtcp_v_top" => Some(("sdtcp_v_top", "Duddella V top", "20% in 60 bars")),
        "sdtcp_dragon" => Some(("sdtcp_dragon", "Duddella Dragon", "127% and head")),
        "sdtcp_sea_horse" => Some(("sdtcp_sea_horse", "Duddella Sea Horse", "38-50% return")),
        _ => min::family_of(id),
    }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let swing = || p("swing", "Swing: bars each side (5)", 5., 2., 20., 1.);
    match id {
        "sdtcp_lrc" => Some(vec![p("n", "Channel length, bars (12; to 15)", 12., 12., 15., 1.), p("width", "Channel width, standard deviations (2)", 2., 1., 3., 0.5)]),
        "sdtcp_pitchfork" | "sdtcp_three_hills" | "sdtcp_dragon" | "sdtcp_sea_horse" => Some(vec![swing()]),
        "sdtcp_spike_ledge" => Some(vec![swing(), p("spike", "Spike: new low (high) of this many bars (20)", 20., 5., 100., 5.), p("tol", "Ledge highs and lows match within, % (0.1)", 0.1, 0., 1., 0.05)]),
        "sdtcp_v_top" => Some(vec![p("swing", "Swing: bars each side (2)", 2., 1., 10., 1.), p("rise", "Sharp rally, % (20)", 20., 10., 100., 5.), p("within", "Rally measured over this many bars (60)", 60., 20., 250., 10.)]),
        "sdtcp_fib_bands" => Some(vec![p("avg", "EMA length (34; 21, 89 printed)", 34., 21., 89., 1.), p("outer", "Outer band, x average true range (4.23)", 4.23, 1.62, 4.23, 0.01),
            p("outside", "Closes outside the band before the return, at least (1)", 1., 1., 5., 1.)]),
        "sdtcp_arc" => Some(vec![swing(), p("rise", "Vertical rise, % (30)", 30., 10., 100., 5.), p("within", "Rise measured over this many bars (60)", 60., 20., 250., 10.)]),
        "sdtcp_abc" => Some(vec![swing(), p("minret", "Least retracement of AB by C (0.382)", 0.382, 0.2, 0.9, 0.001)]),
        "sdtcp_fractal" => Some(vec![swing(), p("down", "Downtrend: pattern low under this many lows (20; 0 = none)", 20., 0., 100., 5.),
            p("short", "1 = also the short side (default 0)", 0., 0., 1., 1.)]),
        "sdtcp_gartley" | "sdtcp_bat" | "sdtcp_butterfly" | "sdtcp_crab" =>
            Some(vec![swing(), p("rtol", "Band around a single printed ratio (0.05)", 0.05, 0., 0.2, 0.01)]),
        "sdtcp_nbar" => Some(vec![p("min", "New-low (new-high) bars in a row, at least (3)", 3., 2., 10., 1.),
            p("pct", "Target, % of the run's range (62; up to 100)", 62., 20., 100., 1.), p("side", "1 = long only (default 0: long and short)", 0., 0., 1., 1.),
            p("life", "Bars the entry order stays live (3; 3-5 printed, 1 = next bar only)", 3., 1., 5., 1.)]),
        "sdtcp_nr7id" => Some(vec![p("off", "Entry offset beyond the NR7ID bar (0.10 = '10 cents')", 0.10, 0., 5., 0.05),
            p("days", "Close the trade at the close of this day, entry day = 1 (3; 1-3)", 3., 1., 3., 1.)]),
        "sdtcp_donchian" => Some(vec![p("mult", "Target in ATR(14) from the entry (2; 1.5 option)", 2., 1., 4., 0.5)]),
        "sdtcp_3lpb" => Some(vec![p("lines", "Lines that a reversal must break (3)", 3., 2., 4., 1.), p("mult", "Target, box lengths (2)", 2., 1., 4., 0.5)]),
        "sdtcp_market_structure" => Some(vec![p("lb", "New low (high) close = beyond this many closes (20)", 20., 5., 60., 5.),
            p("trigger", "0 = close beyond the highest close (p.14), 1 = beyond the third candle's high (p.17)", 0., 0., 1., 1.)]),
        "sdtcp_bar_groups" => Some(vec![p("group", "Bar group (1; also 2, 3, 4, 7, 8)", 1., 1., 8., 1.), p("swing", "Major swing: bars each side (5)", 5., 2., 20., 1.)]),
        "sdtcp_matching" => Some(vec![p("tol", "Lows (highs) match within, % (0.1)", 0.1, 0., 1., 0.05)]),
        "sdtcp_wr7od" => Some(vec![p("pct", "Target, % of the bar's range (50; up to 100)", 50., 50., 100., 10.),
            p("trend", "Trend average, days (50; 0 = either side)", 50., 0., 200., 10.)]),
        _ => min::params(id),
    }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if min::IDS.contains(&id) { return min::run(id, x, from, to, p); }
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(f64::NAN, |d| d.def));
    if PATTERNS.contains(&id) { return Some(run_orders(x, from, to, signals(id, x, &g))); }
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let tick = x.market_tick();
    let a = atr(x.r, 14);
    let strict = id == "sdtcp_donchian";
    // pending entry: (side 1/-1/0 = both, (long level, short level), (long stop, short stop), target distance)
    let mut pend: Option<(i8, (f64, f64), (f64, f64), Option<f64>)> = None;
    // position: (dir, entry bar, entry price, stop, target, last bar)
    let mut pos: Option<(f64, usize, f64, f64, Option<f64>, Option<usize>)> = None;
    let mut out = vec![];
    // sdtcp_nbar: the last bar the pending order is live on (p.xix "valid for the next 3 to 5 bars"); the other two cards: the next bar
    let mut until = 0;
    let new_low = |k: usize| k >= 21 && l[k] < l[k - 21..k].iter().copied().fold(f64::INFINITY, f64::min);
    let new_high = |k: usize| k >= 21 && h[k] > h[k - 21..k].iter().copied().fold(f64::NEG_INFINITY, f64::max);
    for i in from..=to {
        if let (None, Some((d, lvl, stp, rng))) = (pos, pend) {
            let (mut hl, mut hs) = if strict { (h[i] > lvl.0, l[i] < lvl.1) } else { (h[i] >= lvl.0, l[i] <= lvl.1) };
            if d == 0 && hl && hs { hl = false; hs = false; }
            if d >= 0 && hl { let ep = o[i].max(lvl.0); pos = Some((1., i, ep, stp.0, rng.map(|r| ep + r), None)); }
            else if d <= 0 && hs { let ep = o[i].min(lvl.1); pos = Some((-1., i, ep, stp.1, rng.map(|r| ep - r), None)); }
            if let Some(q) = pos.as_mut() {
                if id == "sdtcp_nr7id" { q.5 = Some(i + g("days").round().max(1.) as usize - 1); }
                if id == "sdtcp_donchian" { let m = g("mult") * a[i - 1]; q.4 = Some(if q.0 > 0. { q.2 + m } else { q.2 - m }); }
            }
        }
        if id != "sdtcp_nbar" || pos.is_some() || i >= until { pend = None; }
        if let Some((d, e, ep, stp, tg, _)) = pos {
            if i > e {
                // R4 #934: a target the open has passed fills at the open, before the stop
                let px = if tg.is_some_and(|t| d * (o[i] - t) >= 0.) { Some(o[i]) }
                    else if d > 0. && l[i] <= stp { Some(o[i].min(stp)) } else if d < 0. && h[i] >= stp { Some(o[i].max(stp)) }
                    else if let Some(t) = tg.filter(|&t| (d > 0. && h[i] >= t) || (d < 0. && l[i] <= t)) { Some(if d > 0. { o[i].max(t) } else { o[i].min(t) }) }
                    else { None };
                if let Some(px) = px { out.push(mk(d, e, ep, "stop", i, px, "stop or target", false, i)); pos = None; }
            }
        }
        if let Some((d, e, ep, _, _, Some(last))) = pos {
            if i >= last { out.push(mk(d, e, ep, "stop", i, c[i], "time exit", false, i)); pos = None; }
        }
        if pos.is_none() && i < to {
            match id {
                "sdtcp_nbar" => {
                    let (mn, pct) = (g("min").round().max(1.) as usize, g("pct") / 100.);
                    let sides: &[i8] = if g("side") >= 1. { &[1] } else { &[1, -1] };
                    for &d in sides {
                        let f = |k: usize| if d > 0 { new_low(k) } else { new_high(k) };
                        let mut k = i as i64;
                        while k >= 0 && f(k as usize) { k -= 1; }
                        let run = (k + 1) as usize..=i;
                        if i as i64 - k >= mn as i64 {
                            let hi = h[run.clone()].iter().copied().fold(f64::NEG_INFINITY, f64::max);
                            let lo = l[run].iter().copied().fold(f64::INFINITY, f64::min);
                            pend = Some((d, (h[i] + x.dollars(i, tick), l[i] - x.dollars(i, tick)), (lo - x.dollars(i, tick), hi + x.dollars(i, tick)), Some(pct * (hi - lo))));
                            until = i + g("life").round().max(1.) as usize;
                            break;
                        }
                    }
                }
                "sdtcp_nr7id" => {
                    if i >= 7 && (i - 6..i).all(|j| h[i] - l[i] < h[j] - l[j]) && h[i - 1] > h[i] && l[i - 1] < l[i] {
                        let off = x.dollars(i, g("off"));
                        pend = Some((0, (h[i] + off, l[i] - off), (l[i], h[i]), None));
                    }
                }
                _ => {
                    if i >= 19 {
                        let hh = h[i - 19..=i].iter().copied().fold(f64::NEG_INFINITY, f64::max);
                        let ll = l[i - 19..=i].iter().copied().fold(f64::INFINITY, f64::min);
                        pend = Some((0, (hh, ll), ((hh + ll) / 2., (hh + ll) / 2.), None));
                    }
                }
            }
        }
    }
    if let Some((d, e, ep, ..)) = pos { out.push(mk(d, e, ep, "stop", to, c[to], "open", true, to)); }
    Some(out)
}

/// An order placed at the close of its signal bar. `lvl` None = filled at that close, else a stop entry live for 3 bars.
/// `more` = further target prices after `tg`, each taking an equal part.
#[derive(Clone, Copy, Default)]
struct Ord3 { d: f64, lvl: Option<f64>, stp: f64, tg: Option<f64>, rng: Option<f64>, two: bool, more: [Option<f64>; 2] }

/// Per bar: the orders placed at its close, and the directions whose open positions close at it (opposite structure).
type Signals = (Vec<Vec<Ord3>>, Vec<Vec<f64>>);

fn signals(id: &str, x: &Ctx, g: &dyn Fn(&str) -> f64) -> Signals {
    let (o, h, l, c, n, t) = (&x.o, &x.h, &x.l, &x.c, x.r.len(), x.market_tick());
    // R4 #1342: a tick is a fixed dollar amount of the signal bar's printed price
    let tk: Vec<f64> = (0..n).map(|i| x.dollars(i, t)).collect();
    let (mut out, mut ex): Signals = (vec![vec![]; n], vec![vec![]; n]);
    let max = |v: &[f64]| v.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let min = |v: &[f64]| v.iter().copied().fold(f64::INFINITY, f64::min);
    let q = |d: f64, lvl: Option<f64>, stp: f64| Ord3 { d, lvl, stp, ..Default::default() };
    match id {
        "sdtcp_3lpb" => {
            let (k, mult) = (g("lines").round().max(1.) as usize, g("mult"));
            let (mut boxes, mut up): (Vec<(f64, f64)>, bool) = (vec![], false);
            for i in 1..n {
                let Some(&(a, z)) = boxes.last() else {
                    if c[i] != c[0] { boxes.push((c[0].min(c[i]), c[0].max(c[i]))); up = c[i] > c[0]; }
                    continue;
                };
                let last = &boxes[boxes.len().saturating_sub(k)..];
                let lo = last.iter().fold(f64::INFINITY, |m, b| m.min(b.0));
                let hi = last.iter().fold(f64::NEG_INFINITY, |m, b| m.max(b.1));
                let new = if up && c[i] > z { Some((z, c[i], true)) } else if up && c[i] < lo { Some((c[i], a, false)) }
                    else if !up && c[i] < a { Some((c[i], a, false)) } else if !up && c[i] > hi { Some((z, c[i], true)) } else { None };
                if let Some((bl, bh, nu)) = new {
                    boxes.push((bl, bh));
                    if nu != up {
                        let (d, stp) = if nu { (1., bl - tk[i]) } else { (-1., bh + tk[i]) };
                        out[i].push(Ord3 { rng: Some(mult * (bh - bl)), ..q(d, None, stp) });
                    }
                    up = nu;
                }
            }
        }
        "sdtcp_market_structure" => {
            let (lb, third) = (g("lb").round().max(1.) as usize, g("trigger") >= 1.);
            // per side: (bar formed, trigger price, structure extreme)
            let mut wait: [Option<(usize, f64, f64)>; 2] = [None, None];
            for i in lb + 2..n {
                for (s, d) in [(0, 1.), (1, -1.)] {
                    let Some((j, trg, ext)) = wait[s] else { continue };
                    let broke = if d > 0. { l[i] < ext } else { h[i] > ext };
                    if broke || i - j > 3 { wait[s] = None; continue; }
                    if (c[i] - trg) * d > 0. {
                        wait[s] = None;
                        ex[i].push(d);
                        out[i] = vec![q(d, None, ext - d * tk[i])];
                    }
                }
                let a = i - 2;
                let prev = &c[a - lb..a];
                for (s, d) in [(0, 1.), (1, -1.)] {
                    let new = if d > 0. { c[a] < min(prev) } else { c[a] > max(prev) };
                    if new && (c[i - 1] - c[a]) * d < 0. && (c[i] - c[i - 1]) * d > 0. {
                        let trg = if third { if d > 0. { h[i] } else { l[i] } } else if d > 0. { max(&c[a..=i]) } else { min(&c[a..=i]) };
                        wait[s] = Some((i, trg, if d > 0. { min(&l[a..=i]) } else { max(&h[a..=i]) }));
                    }
                }
            }
        }
        "sdtcp_bar_groups" => {
            let (grp, s) = (g("group").round() as i32, g("swing").round().max(1.) as usize);
            let (mut sh, mut sl): (Vec<f64>, Vec<f64>) = (vec![], vec![]);
            for i in 0..n {
                if i >= 2 * s {
                    let k = i - s;
                    if h[k] > max(&h[k - s..k]) && h[k] >= max(&h[k + 1..=i]) { sh.push(h[k]); }
                    if l[k] < min(&l[k - s..k]) && l[k] <= min(&l[k + 1..=i]) { sl.push(l[k]); }
                }
                if i < 3 { continue; }
                // bar 1 is the newest (the book's O[1])
                let (op, hi, lo, cl) = (|j: usize| o[i + 1 - j], |j: usize| h[i + 1 - j], |j: usize| l[i + 1 - j], |j: usize| c[i + 1 - j]);
                let (sides, size): (Vec<(f64, f64)>, usize) = match grp {
                    1 if hi(3) > hi(2) && cl(2) < cl(1) && lo(1) > lo(2) && hi(1) > hi(2) => (vec![(1., hi(3))], 3),
                    2 if hi(3) > hi(2) && cl(2) < cl(1) && lo(2) < lo(3) && op(1) < cl(2) && cl(1) > cl(2) && lo(1) < lo(2) => (vec![(1., hi(2))], 3),
                    3 if hi(3) > hi(2) && cl(2) < cl(3) && op(1) > cl(2) && hi(1) > hi(3) => (vec![(1., hi(1))], 3),
                    4 if hi(3) > hi(2) && hi(2) > hi(1) && lo(3) < lo(2) && lo(2) < lo(1) => (vec![(1., hi(3)), (-1., lo(3))], 3),
                    7 if hi(4) < hi(3) && cl(3) > cl(2) && op(1) < cl(2) && cl(1) > cl(2) => (vec![(1., hi(3))], 4),
                    8 if hi(3) < hi(4) && cl(3) > cl(4) && hi(2) > hi(3) && cl(2) < cl(3) && lo(1) < lo(3) && cl(1) > cl(3) => (vec![(1., hi(2))], 4),
                    _ => continue,
                };
                for (d, at) in sides {
                    let lvl = at + d * tk[i];
                    let pool = if d > 0. { &sh } else { &sl };
                    let Some(&tg) = pool.iter().rev().find(|&&v| (v - lvl) * d > 0.) else { continue };
                    let stp = if d > 0. { min(&l[i + 1 - size..=i]) - tk[i] } else { max(&h[i + 1 - size..=i]) + tk[i] };
                    out[i].push(Ord3 { tg: Some(tg), ..q(d, Some(lvl), stp) });
                }
            }
        }
        "sdtcp_matching" => {
            let tol = g("tol") / 100.;
            // per side: (last matching bar, pattern high, pattern low)
            let mut wait: [Option<(usize, f64, f64)>; 2] = [None, None];
            for i in 2..n {
                for (s, d) in [(0, 1.), (1, -1.)] {
                    let Some((j, ph, pl)) = wait[s] else { continue };
                    if (if d > 0. { l[i] < pl } else { h[i] > ph }) || i - j > 3 { wait[s] = None; continue; }
                    if if d > 0. { c[i] > ph } else { c[i] < pl } {
                        wait[s] = None;
                        let (lvl, stp) = if d > 0. { (h[i] + tk[i], pl - tk[i]) } else { (l[i] - tk[i], ph + tk[i]) };
                        out[i].push(Ord3 { rng: Some(h[i] - l[i]), two: true, ..q(d, Some(lvl), stp) });
                    }
                }
                for (s, v) in [(0, l), (1, h)] {
                    let mut k = i;
                    while k > 0 && max(&v[k - 1..=i]) - min(&v[k - 1..=i]) <= tol * min(&v[k - 1..=i]) { k -= 1; }
                    if i - k + 1 >= 3 { wait[s] = Some((i, max(&h[k..=i]), min(&l[k..=i]))); }
                }
            }
        }
        "sdtcp_abc" | "sdtcp_fractal" | "sdtcp_gartley" | "sdtcp_bat" | "sdtcp_butterfly" | "sdtcp_crab" | "sdtcp_lrc" | "sdtcp_pitchfork" | "sdtcp_fib_bands" | "sdtcp_spike_ledge" | "sdtcp_dragon" | "sdtcp_sea_horse" => {
            // the short side is the long side on negated prices
            let sides: &[f64] = if id == "sdtcp_fractal" && g("short") < 1. { &[1.] } else { &[1., -1.] };
            for &d in sides {
                let neg = |v: &[f64]| v.iter().map(|a| -a).collect::<Vec<_>>();
                let (hi, lo, cl) = if d > 0. { (h.clone(), l.clone(), c.clone()) } else { (neg(l), neg(h), neg(c)) };
                let found = match id {
                    "sdtcp_fractal" => fractal(&hi, &lo, &cl, &tk, d, g),
                    "sdtcp_lrc" => lrc(&hi, &lo, &cl, &tk, g),
                    "sdtcp_pitchfork" => fork(&hi, &lo, &cl, &tk, g),
                    "sdtcp_fib_bands" => fib(&hi, &lo, &cl, &tk, g),
                    "sdtcp_spike_ledge" => ledge(&hi, &lo, &cl, &tk, g),
                    "sdtcp_dragon" => dragon(&hi, &lo, &cl, &tk, g),
                    "sdtcp_sea_horse" => sea_horse(&hi, &lo, &cl, &tk, g),
                    _ => swung(id, &hi, &lo, &tk, g),
                };
                for (i, mut o) in found {
                    o.d = d;
                    (o.lvl, o.stp, o.tg) = (o.lvl.map(|v| v * d), o.stp * d, o.tg.map(|v| v * d));
                    o.more = o.more.map(|m| m.map(|v| v * d));
                    out[i].push(o);
                }
            }
        }
        "sdtcp_arc" => for (i, o) in arc(h, l, c, &tk, g) { out[i].push(o); },
        "sdtcp_three_hills" => for (i, o) in three_hills(h, l, c, &tk, g) { out[i].push(o); },
        "sdtcp_v_top" => for (i, o) in v_top(h, l, c, &tk, g) { out[i].push(o); },
        _ => {
            let (tn, pct) = (g("trend").round().max(0.) as usize, g("pct") / 100.);
            for i in 6.max(tn.saturating_sub(1))..n {
                let r = h[i] - l[i];
                if !((i - 6..i).all(|j| r > h[j] - l[j]) && h[i] > h[i - 1] && l[i] < l[i - 1]) { continue; }
                let m = if tn > 0 { c[i + 1 - tn..=i].iter().sum::<f64>() / tn as f64 } else { 0. };
                for d in [1., -1.] {
                    if tn > 0 && (c[i] - m) * d <= 0. { continue; }
                    let (lvl, stp) = if d > 0. { (h[i] + tk[i], l[i] - tk[i]) } else { (l[i] - tk[i], h[i] + tk[i]) };
                    out[i].push(Ord3 { tg: Some(lvl + d * pct * r), ..q(d, Some(lvl), stp) });
                }
            }
        }
    }
    (out, ex)
}

/// Adds the pivot confirmed at bar `i` (`s` bars each side) to the alternating list of (bar, price, +1 high / -1 low).
fn pivot(h: &[f64], l: &[f64], i: usize, s: usize, z: &mut Vec<(usize, f64, f64)>) -> bool {
    if i < 2 * s { return false; }
    let (k, mut new) = (i - s, false);
    for (kind, v) in [(1., h), (-1., l)] {
        let x = v[k] * kind;
        if !(v[k - s..k].iter().all(|&a| x > a * kind) && v[k + 1..=i].iter().all(|&a| x >= a * kind)) { continue; }
        match z.last_mut() {
            Some(last) if last.2 == kind => if (v[k] - last.1) * kind > 0. { *last = (k, v[k], kind); new = true },
            _ => { z.push((k, v[k], kind)); new = true }
        }
    }
    new
}

/// Long-side AB=CD and XABCD patterns (p.63, p.74-88): (signal bar, order).
fn swung(id: &str, h: &[f64], l: &[f64], tick: &[f64], g: &dyn Fn(&str) -> f64) -> Vec<(usize, Ord3)> {
    let s = g("swing").round().max(1.) as usize;
    let (mut out, mut z, mut wait) = (vec![], vec![], None);
    // B of XA, C of AB, D = (A - D) / XA
    let (rb, rc, rd): ((f64, f64), (f64, f64), (f64, f64)) = match id {
        "sdtcp_gartley" => ((0.382, 0.618), (0.618, 0.618), (0.618, 0.786)),
        "sdtcp_bat" => ((0., 0.618), (0., 1.), (0.886, 0.886)),
        "sdtcp_butterfly" => ((0.786, 0.886), (0.382, 0.886), (1.27, 1.27)),
        _ => ((0.618, 0.618), (0., 1.), (1.618, 1.618)),
    };
    let tol = if id == "sdtcp_abc" { 0. } else { g("rtol") };
    let wide = |r: (f64, f64)| if r.0 == r.1 { (r.0 - tol, r.1 + tol) } else { r };
    let (rb, rc, rd) = (wide(rb), wide(rc), wide(rd));
    let inside = |v: f64, r: (f64, f64)| r.0 <= v && v <= r.1;
    for i in 0..h.len() {
        let new = pivot(h, l, i, s, &mut z);
        if new {
            let n = z.len();
            if id == "sdtcp_abc" {
                if n >= 3 && z[n - 1].2 < 0. {
                    let (a, b, c) = (z[n - 3].1, z[n - 2].1, z[n - 1].1);
                    let ci = i - s;
                    if c > a && b > c && (b - c) / (b - a) >= g("minret") && h[ci + 1..=i].iter().all(|&v| v <= b) && l[ci + 1..=i].iter().all(|&v| v >= c) {
                        out.push((i, Ord3 { d: 1., lvl: Some(b + tick[i]), stp: c - tick[i], tg: Some(c + (b - a)), ..Default::default() }));
                    }
                }
            } else if n >= 4 && z[n - 1].2 > 0. {
                let (x, a, b, c) = (z[n - 4].1, z[n - 3].1, z[n - 2].1, z[n - 1].1);
                wait = (x < b && b < a && b < c && c < a && inside((a - b) / (a - x), rb) && inside((c - b) / (a - b), rc))
                    .then_some((i - s, x, a, b, c));
            }
        }
        let Some((ci, x, a, b, c)) = wait else { continue };
        if i <= ci { continue; }
        let (mut at, mut low) = (ci + 1, l[ci + 1]);
        for k in ci + 2..=i { if l[k] < low { (at, low) = (k, l[k]); } }
        if low < a - rd.1 * (a - x) || h[ci + 1..=i].iter().any(|&v| v > c) { wait = None; continue; }
        if low <= a - rd.0 * (a - x) && i > at && h[i] > h[i - 1] {
            wait = None;
            let lvl = h[i] + tick[i];
            let tgs: Vec<f64> = match id { "sdtcp_gartley" => vec![c, a], "sdtcp_crab" => vec![b, c, a], _ => vec![a] }
                .into_iter().filter(|&v| v > lvl).collect();
            if tgs.is_empty() { continue; }
            let stp = if id == "sdtcp_bat" { x } else { low } - tick[i];
            out.push((i, Ord3 { d: 1., lvl: Some(lvl), stp, tg: Some(tgs[0]), more: [tgs.get(1).copied(), tgs.get(2).copied()], ..Default::default() }));
        }
    }
    out
}

/// Long-side five-bar fractal (p.66-67); `d` < 0 = run on negated prices for the short side, whose stop is the trigger bar's (p.68).
fn fractal(h: &[f64], l: &[f64], c: &[f64], tick: &[f64], d: f64, g: &dyn Fn(&str) -> f64) -> Vec<(usize, Ord3)> {
    let (s, n) = (g("swing").round().max(1.) as usize, g("down").round().max(0.) as usize);
    let (mut out, mut z, mut wait): (Vec<(usize, Ord3)>, Vec<(usize, f64, f64)>, Option<(usize, f64)>) = (vec![], vec![], None);
    let min = |v: &[f64]| v.iter().copied().fold(f64::INFINITY, f64::min);
    for i in 0..h.len() {
        pivot(h, l, i, s, &mut z);
        if let Some((j, floor)) = wait {
            if l[i] < floor || i - j > 3 { wait = None; }
            else if c[i] > h[i - 1] {
                wait = None;
                let lvl = h[i] + tick[i];
                if let Some(&(_, tg, _)) = z.iter().rev().find(|p| p.2 > 0. && p.1 > lvl) {
                    let stp = if d > 0. { floor } else { l[i] } - tick[i];
                    out.push((i, Ord3 { d: 1., lvl: Some(lvl), stp, tg: Some(tg), ..Default::default() }));
                }
            }
        }
        if i < 4 + n || i < 5 { continue; }
        let k = i - 4;
        if (k..k + 3).all(|j| h[j] > h[j - 1]) && (k + 3..k + 5).all(|j| l[j] < l[j - 1]) {
            let floor = min(&l[k..=i]);
            if n == 0 || floor < min(&l[k - n..k]) { wait = Some((i, floor)); }
        }
    }
    out
}

/// Long-side regression channel breakout (p.134): (signal bar, order). Short side = negated prices.
fn lrc(h: &[f64], l: &[f64], c: &[f64], tick: &[f64], g: &dyn Fn(&str) -> f64) -> Vec<(usize, Ord3)> {
    let (n, width) = (g("n").round().max(2.) as usize, g("width"));
    let max = |v: &[f64]| v.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let min = |v: &[f64]| v.iter().copied().fold(f64::INFINITY, f64::min);
    let mx = (n - 1) as f64 / 2.;
    let sxx: f64 = (0..n).map(|x| (x as f64 - mx).powi(2)).sum();
    let mut out = vec![];
    for i in 2 * n..h.len() {
        let y = &c[i - n..i];
        let my = y.iter().sum::<f64>() / n as f64;
        let b = y.iter().enumerate().map(|(x, v)| (x as f64 - mx) * (v - my)).sum::<f64>() / sxx;
        let sd = (y.iter().enumerate().map(|(x, v)| (v - my - b * (x as f64 - mx)).powi(2)).sum::<f64>() / n as f64).sqrt();
        if c[i] <= my + b * (n as f64 - mx) + width * sd { continue; }
        let low = min(&l[i - n..i]);
        let (tg, lvl) = (low + max(&h[i - 2 * n..i - n]) - min(&l[i - 2 * n..i - n]), h[i] + tick[i]);
        if tg > lvl { out.push((i, Ord3 { d: 1., lvl: Some(lvl), stp: low - tick[i], tg: Some(tg), ..Default::default() })); }
    }
    out
}

/// Long-side pitchfork (p.138): a bar that touches the lower line and closes above it, target the median line.
fn fork(h: &[f64], l: &[f64], c: &[f64], tick: &[f64], g: &dyn Fn(&str) -> f64) -> Vec<(usize, Ord3)> {
    let s = g("swing").round().max(1.) as usize;
    let (mut out, mut z) = (vec![], vec![]);
    for i in 0..h.len() {
        pivot(h, l, i, s, &mut z);
        let [.., a, b, e] = z[..] else { continue };
        let slope = ((b.1 + e.1) / 2. - a.1) / ((b.0 + e.0) as f64 / 2. - a.0 as f64);
        let at = |p: (usize, f64, f64)| p.1 + slope * (i as f64 - p.0 as f64);
        let (low, tg) = (at(b).min(at(e)), at(a));
        if i > e.0 && l[i] <= low && low < c[i] && tg > c[i] { out.push((i, Ord3 { d: 1., stp: l[i] - tick[i], tg: Some(tg), ..Default::default() })); }
    }
    out
}

/// Long-side Fibonacci bands (p.150-151): first close back inside the lower outer band.
fn fib(h: &[f64], l: &[f64], c: &[f64], tick: &[f64], g: &dyn Fn(&str) -> f64) -> Vec<(usize, Ord3)> {
    let (len, outer, need) = (g("avg").round().max(1.) as usize, g("outer"), g("outside").round().max(1.) as usize);
    let ema = |v: &[f64], n: usize| {
        let mut e = v.first().copied().unwrap_or(0.);
        v.iter().map(|x| { e += 2. / (n + 1) as f64 * (x - e); e }).collect::<Vec<_>>()
    };
    let tr: Vec<f64> = (0..h.len()).map(|i| if i == 0 { h[0] - l[0] } else { (h[i] - l[i]).max((h[i] - c[i - 1]).abs()).max((l[i] - c[i - 1]).abs()) }).collect();
    let (ma, tr) = (ema(c, len), ema(&tr, 8));
    let (mut out, mut start) = (vec![], None);
    for i in 0..c.len() {
        if c[i] < ma[i] - outer * tr[i] { start = start.or(Some(i)); continue; }
        if let Some(j) = start.take() {
            let lvl = h[i] + tick[i];
            if i - j >= need && i >= len && ma[i] > lvl {
                let low = l[j..=i].iter().copied().fold(f64::INFINITY, f64::min);
                out.push((i, Ord3 { d: 1., lvl: Some(lvl), stp: low - tick[i], tg: Some(ma[i]), ..Default::default() }));
            }
        }
    }
    out
}

/// Short at the second lower swing high after a vertical rise (p.176).
fn arc(h: &[f64], l: &[f64], c: &[f64], tick: &[f64], g: &dyn Fn(&str) -> f64) -> Vec<(usize, Ord3)> {
    let (s, n, rise) = (g("swing").round().max(1.) as usize, g("within").round().max(1.) as usize, g("rise"));
    let (mut out, mut z) = (vec![], vec![]);
    // (peak, base of the rise, peak's bar, failed tests)
    let mut peak: Option<(f64, f64, usize, u8)> = None;
    for i in 0..h.len() {
        let size = z.len();
        if peak.is_some_and(|p| h[i] > p.0) { peak = None; }
        if !pivot(h, l, i, s, &mut z) { continue; }
        let Some(&(k, v, kind)) = z.last() else { continue };
        if kind < 0. { continue; }
        let base = if k >= n { l[k - n..=k].iter().copied().fold(f64::INFINITY, f64::min) } else { f64::NAN };
        if (v / base - 1.) * 100. >= rise && peak.map_or(true, |p| v > p.0) && h[k..=i].iter().all(|&a| a <= v) {
            peak = Some((v, base, k, 0));
        } else if let Some(p) = peak.as_mut() {
            if k > p.2 && v < p.0 && z.len() > size {
                p.3 += 1;
                if p.3 == 2 {
                    let tg = p.0 - 0.62 * (p.0 - p.1);
                    if c[i] > tg { out.push((i, Ord3 { d: -1., stp: p.0 + 2. * tick[i], tg: Some(tg), ..Default::default() })); }
                    peak = None;
                }
            }
        }
    }
    out
}

/// Short at the close below the line under three rising hills (p.180).
fn three_hills(h: &[f64], l: &[f64], c: &[f64], tick: &[f64], g: &dyn Fn(&str) -> f64) -> Vec<(usize, Ord3)> {
    let s = g("swing").round().max(1.) as usize;
    let (mut out, mut z, mut used) = (vec![], vec![], None);
    for i in 0..h.len() {
        pivot(h, l, i, s, &mut z);
        let w = if z.last().is_some_and(|p: &(usize, f64, f64)| p.2 > 0.) { &z[..z.len() - 1] } else { &z[..] };
        let [.., a, h1, l1, h2, l2] = w else { continue };
        let back = |top: f64, low: f64, from: f64| (0.5..=0.618).contains(&((top - low) / (top - from)));
        if !(h2.1 > h1.1 && a.1 < l1.1 && l1.1 < l2.1 && back(h1.1, l1.1, a.1) && back(h2.1, l2.1, l1.1)) { continue; }
        if used == Some(l2.0) || i <= l2.0 || c[i] >= a.1 + (l2.1 - a.1) / (l2.0 - a.0) as f64 * (i - a.0) as f64 { continue; }
        used = Some(l2.0);
        let top = h[l2.0 + 1..=i].iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let tg = top - 0.62 * (top - a.1);
        if top > h2.1 && c[i] > tg { out.push((i, Ord3 { d: -1., stp: top + tick[i], tg: Some(tg), ..Default::default() })); }
    }
    out
}

/// Short below the bar that breaks the line under a sharp rally (p.222).
fn v_top(h: &[f64], l: &[f64], c: &[f64], tick: &[f64], g: &dyn Fn(&str) -> f64) -> Vec<(usize, Ord3)> {
    let (s, n, rise) = (g("swing").round().max(1.) as usize, g("within").round().max(1.) as usize, g("rise"));
    let (mut out, mut z, mut used) = (vec![], vec![], None);
    for i in 0..h.len() {
        pivot(h, l, i, s, &mut z);
        let mut k = (i + 1).saturating_sub(n);
        for j in k + 1..=i { if h[j] > h[k] { k = j; } }
        if k == i || used == Some(k) { continue; }
        let mut b = k.saturating_sub(n);
        for j in b + 1..=k { if l[j] < l[b] { b = j; } }
        if (h[k] / l[b] - 1.) * 100. < rise { continue; }
        let Some(&(j, v, _)) = z.iter().rev().find(|p: &&(usize, f64, f64)| p.2 < 0. && b < p.0 && p.0 < k) else { continue };
        if c[i] >= l[b] + (v - l[b]) / (j - b) as f64 * (i - b) as f64 { continue; }
        used = Some(k);
        let (lvl, stp) = (l[i] - tick[i], h[k] + tick[i]);
        if l[b] < lvl && lvl < stp { out.push((i, Ord3 { d: -1., lvl: Some(lvl), stp, tg: Some(l[b]), ..Default::default() })); }
    }
    out
}

/// Long side of spike and ledge (p.188): climax low, a flat ledge, then a close above it.
fn ledge(h: &[f64], l: &[f64], c: &[f64], tick: &[f64], g: &dyn Fn(&str) -> f64) -> Vec<(usize, Ord3)> {
    let (s, n, tol) = (g("swing").round().max(1.) as usize, g("spike").round().max(1.) as usize, g("tol") / 100.);
    let (mut out, mut z, mut spike) = (vec![], vec![], None);
    let min = |v: &[f64]| v.iter().copied().fold(f64::INFINITY, f64::min);
    for i in 0..h.len() {
        pivot(h, l, i, s, &mut z);
        if let Some(j) = spike.filter(|&j| (5..=21).contains(&(i - j))) {
            let (hs, ls) = (&h[j + 1..i], &l[j + 1..i]);
            let (top, bot) = (hs.iter().copied().fold(f64::NEG_INFINITY, f64::max), min(ls));
            if c[i] > top && bot >= l[j] && hs.iter().filter(|&&v| v >= top - tol * top.abs()).count() >= 2
                && ls.iter().filter(|&&v| v <= bot + tol * bot.abs()).count() >= 2 {
                spike = None;
                let lvl = h[i] + tick[i];
                let tg = if j > 0 && h[j] < l[j - 1] { Some(l[j - 1]) } else { z.iter().rev().find(|p: &&(usize, f64, f64)| p.2 > 0. && p.0 < j).map(|p| p.1) };
                if let Some(tg) = tg.filter(|&v| v > lvl) { out.push((i, Ord3 { d: 1., lvl: Some(lvl), stp: bot - tick[i], tg: Some(tg), ..Default::default() })); }
            }
        }
        if i >= n && l[i] < min(&l[i - n..i]) { spike = Some(i); }
    }
    out
}

/// (bar of A, A, B, bar of C, C): high, low, high with C giving back 38-50% of A-B; refreshed at each new swing high.
type Hump = Option<(usize, f64, f64, usize, f64)>;

fn hump(h: &[f64], l: &[f64], i: usize, s: usize, z: &mut Vec<(usize, f64, f64)>, wait: Hump) -> Hump {
    if !pivot(h, l, i, s, z) { return wait; }
    match z[..] {
        [.., a, b, c] if c.2 > 0. => (a.1 > c.1 && c.1 > b.1 && (0.38..=0.50).contains(&((c.1 - b.1) / (a.1 - b.1)))).then_some((a.0, a.1, b.1, c.0, c.1)),
        _ => wait,
    }
}

/// Long side of the Dragon (p.246): a close above the head-to-hump line after the second leg.
fn dragon(h: &[f64], l: &[f64], c: &[f64], tick: &[f64], g: &dyn Fn(&str) -> f64) -> Vec<(usize, Ord3)> {
    let s = g("swing").round().max(1.) as usize;
    let (mut out, mut z, mut wait): (Vec<(usize, Ord3)>, Vec<(usize, f64, f64)>, Hump) = (vec![], vec![], None);
    for i in 0..h.len() {
        wait = hump(h, l, i, s, &mut z, wait);
        let Some((ai, a, b, ci, top)) = wait else { continue };
        if i <= ci { continue; }
        let (mut at, mut low) = (ci + 1, l[ci + 1]);
        for k in ci + 2..=i { if l[k] < low { (at, low) = (k, l[k]); } }
        if low < top - 1.27 * (a - b) || h[ci + 1..=i].iter().any(|&v| v > a) { wait = None; continue; }
        if top - low >= 0.618 * (a - b) && (low - b).abs() <= 0.05 * b.abs() && i > at && c[i] > a + (top - a) / (ci - ai) as f64 * (i - ai) as f64 {
            wait = None;
            let mut tgs = [low + 1.27 * (top - low), a];
            tgs.sort_by(f64::total_cmp);
            let mut tgs = tgs.into_iter().filter(|&v| v > c[i]);
            if let Some(tg) = tgs.next() { out.push((i, Ord3 { d: 1., stp: b.min(low) - tick[i], tg: Some(tg), more: [tgs.next(), None], ..Default::default() })); }
        }
    }
    out
}

/// Long side of the Sea Horse (p.252): a lower low under B, then a close back above C.
fn sea_horse(h: &[f64], l: &[f64], c: &[f64], tick: &[f64], g: &dyn Fn(&str) -> f64) -> Vec<(usize, Ord3)> {
    let s = g("swing").round().max(1.) as usize;
    let (mut out, mut z, mut wait): (Vec<(usize, Ord3)>, Vec<(usize, f64, f64)>, Hump) = (vec![], vec![], None);
    for i in 0..h.len() {
        wait = hump(h, l, i, s, &mut z, wait);
        let Some((_, _, b, ci, top)) = wait else { continue };
        if i <= ci || c[i] <= top { continue; }
        wait = None;
        let low = l[ci + 1..=i].iter().copied().fold(f64::INFINITY, f64::min);
        let (lvl, tg) = (h[i] + tick[i], top + (top - low));
        if low < b && tg > lvl { out.push((i, Ord3 { d: 1., lvl: Some(lvl), stp: b - tick[i], tg: Some(tg), ..Default::default() })); }
    }
    out
}

/// One position at a time; stop entries live 3 bars (p.xix) and an order pair hit on both sides in one bar is dropped;
/// exits from the bar after entry, stop before target unless the open has passed the target (R4 #934).
fn run_orders(x: &Ctx, from: usize, to: usize, (sig, ex): Signals) -> Vec<Trade> {
    struct Pos { d: f64, e: usize, ep: f64, stp: f64, tg: Option<f64>, rest: [Option<f64>; 2], w: f64, done: Vec<(usize, f64, f64)>, kind: &'static str }
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let done = |p: &Pos, i: usize, px: f64, why: &str, open: bool| {
        let left = 1. - p.done.iter().map(|x| x.2).sum::<f64>();
        let avg = if p.done.is_empty() { px } else { p.done.iter().map(|x| x.1 * x.2).sum::<f64>() + left * px };
        let mut t = mk(p.d, p.e, p.ep, p.kind, i, avg, why, open, i);
        if !p.done.is_empty() { t.exits = p.done.iter().copied().chain([(i, px, left)]).collect(); }
        t
    };
    let enter = |q: Ord3, i: usize, ep: f64| {
        let tg = q.rng.map(|r| ep + q.d * r).or(q.tg);
        let rest = q.rng.filter(|_| q.two).map_or(q.more, |r| [Some(ep + q.d * 2. * r), None]);
        let w = 1. / (1 + rest.iter().flatten().count()) as f64;
        Pos { d: q.d, e: i, ep, stp: q.stp, tg, rest, w, done: vec![], kind: if q.lvl.is_some() { "stop" } else { "close" } }
    };
    let (mut pos, mut pend, mut out): (Option<Pos>, Option<(usize, &[Ord3])>, Vec<Trade>) = (None, None, vec![]);
    for i in from..=to {
        if let (None, Some((last, orders))) = (&pos, pend) {
            if i <= last {
                let mut hit = orders.iter().filter(|q| q.lvl.is_some_and(|v| if q.d > 0. { h[i] >= v } else { l[i] <= v }));
                if let Some(&q) = hit.next() {
                    pend = None;
                    let lvl = q.lvl.unwrap_or(c[i]);
                    if hit.next().is_none() { pos = Some(enter(q, i, if q.d > 0. { o[i].max(lvl) } else { o[i].min(lvl) })); }
                }
            }
        }
        if let Some(mut p) = pos.take() {
            let mut gone = false;
            if i > p.e {
                let d = p.d;
                let stopped = if d > 0. { l[i] <= p.stp } else { h[i] >= p.stp };
                while let Some(tg) = p.tg {
                    let passed = d * (o[i] - tg) >= 0.;
                    if !(passed || (!stopped && if d > 0. { h[i] >= tg } else { l[i] <= tg })) { break; }
                    let px = if passed { o[i] } else { tg };
                    match p.rest[0] {
                        Some(next) => { p.done.push((i, px, p.w)); p.tg = Some(next); p.rest = [p.rest[1], None]; }
                        None => { out.push(done(&p, i, px, "target", false)); gone = true; break; }
                    }
                }
                if !gone && stopped {
                    // the open may have filled a first target above; the rest then leaves at the stop level
                    let px = if p.done.last().is_some_and(|x| x.0 == i) { p.stp } else if d > 0. { o[i].min(p.stp) } else { o[i].max(p.stp) };
                    out.push(done(&p, i, px, "stop", false));
                    gone = true;
                }
                if !gone && ex[i].contains(&-d) { out.push(done(&p, i, c[i], "opposite structure", false)); gone = true; }
            }
            if !gone { pos = Some(p); }
        }
        if pos.is_none() && i < to {
            if let Some(&q) = sig[i].last() {
                if q.lvl.is_none() { pos = Some(enter(q, i, c[i])); pend = None; } else { pend = Some((i + 3, &sig[i][..])); }
            }
        }
    }
    if let Some(p) = pos { out.push(done(&p, to, c[to], "open", true)); }
    out
}

/// Test helper (R4 #934): random bars with large gaps, and the check that a trade whose target the open has passed leaves
/// there, including on days that also trade the stop (at least one such day must occur).
#[cfg(test)]
pub(crate) mod passed {
    use crate::{connors::Trade, Row};
    pub fn rows(n: usize) -> Vec<Row> {
        let (mut s, mut c) = (7u64, 100.0f64);
        let mut rnd = move || { s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (s >> 33) as f64 / (1u64 << 31) as f64 - 0.5 };
        (0..n).map(|i| {
            let o = c * (1. + 0.14 * rnd());
            // mostly quiet bars (a trade lives past its entry day) with some large moves against the gap
            let big = rnd() > 0.2;
            c = o * (1. + if big { 0.24 } else { 0.004 } * rnd() + 0.006 * (i as f64 / 90.).sin());
            let (h, l) = (o.max(c) * (1.002 + 0.002 * rnd()), o.min(c) * (0.998 + 0.002 * rnd()));
            Row { ticker: "T".into(), date: format!("{:05}", i), open: o, high: h, low: l, close: c, volume: None }
        }).collect()
    }
    /// `levels(trade)` = (target, stop)
    pub fn check(r: &[Row], t: &[Trade], levels: impl Fn(&Trade) -> (f64, f64)) {
        let mut both = 0;
        for z in t.iter().filter(|z| !z.open) {
            let (tg, st) = levels(z);
            let Some(k) = (z.legs[0].i + 1..=z.exit_i).find(|&k| z.dir * (r[k].open - tg) >= 0.) else { continue };
            assert_eq!((z.exit_i, z.exit_px), (k, r[k].open), "entry bar {}", z.legs[0].i);
            let adverse = if z.dir > 0. { r[k].low } else { r[k].high };
            if (adverse - st) * z.dir <= 0. { both += 1; }
        }
        assert!(both > 0, "no day with the open beyond the target and the stop traded ({} trades)", t.len());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(b: &[(f64, f64, f64, f64)]) -> Vec<Row> {
        b.iter().enumerate().map(|(i, &(o, h, l, c))| Row { ticker: "T".into(), date: format!("2001-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: o, high: h, low: l, close: c, volume: None }).collect()
    }
    #[test]
    fn patterns_signal_on_their_own_bar_and_targets_scale_out() {
        let r = passed::rows(1500);
        let x = Ctx::new(&r, &r, &[]);
        for id in PATTERNS {
            let t = run(id, &x, 0, r.len() - 1, &Params::new()).unwrap();
            for z in &t { assert_eq!(z.signal_i, z.exit_i, "{id}"); }
        }
        // matching lows: three bars at 99, a close above them (bar 3), long at its high + tick, half at each target
        let mut b = vec![(100., 101., 99., 100.); 3];
        b.extend([(100., 102., 100., 101.5), (101.5, 104.2, 101., 104.), (104., 106.5, 103., 106.)]);
        let r = rows(&b);
        let x = Ctx::new(&r, &r, &[]);
        let t = run("sdtcp_matching", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!((t[0].legs[0].i, t[0].exit_i, t[0].exits.len()), (4, 5, 2));
    }
    #[test]
    fn wr7od_is_refused_where_the_day_order_decides() {
        let d = catalogue().into_iter().find(|d| d.id == "sdtcp_wr7od").unwrap();
        for t in ["QQQ", "NDX", "NIFTY 50"] { assert_eq!(crate::instrument_policy::check(&d, t, false).unwrap().status, "not_testable", "{t}"); }
        assert!(crate::instrument_policy::check(&d, "SPY", false).is_none());
    }
    #[test]
    fn a_target_passed_at_the_open_fills_before_the_stop() {
        // 25 quiet bars, a break of the 4-week high (long at 101), then a day that opens at 110 and falls to 90
        let mut b = vec![(100., 101., 99., 100.); 25];
        b.extend([(100., 102., 99.5, 101.5), (110., 111., 90., 91.)]);
        let r = rows(&b);
        let x = Ctx::new(&r, &r, &[]);
        let t = run("sdtcp_donchian", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (25, 101., 26, 110.));
    }
    #[test]
    fn nbar_order_lives_three_bars() {
        // 25 quiet bars, three new lows, a quiet bar, then the bar that trades above the last falling bar's high
        let mut b = vec![(100., 101., 99., 100.); 25];
        b.extend([(100., 100., 98., 98.5), (98.5, 98.8, 97., 97.5), (97.5, 97.8, 96., 96.5), (96.5, 97.5, 96.2, 97.), (97., 98.5, 96.8, 98.), (98., 98.2, 97.5, 98.)]);
        let r = rows(&b);
        let x = Ctx::new(&r, &r, &[]);
        let at = |life: f64| run("sdtcp_nbar", &x, 0, r.len() - 1, &Params::from([("life".to_string(), life)])).unwrap().first().map(|z| z.legs[0].i);
        assert_eq!((at(1.), at(3.)), (None, Some(29)));
    }
    #[test]
    fn nr7id_breakout_stop_and_time_exit() {
        let mut b = vec![(100., 101., 99., 100.); 6];
        b.extend([(100., 101.5, 98.5, 100.), (100., 100.6, 99.6, 100.2), (100.3, 101., 100., 100.8), (100.8, 101.2, 100.4, 101.), (101., 101.5, 100.8, 101.3)]);
        let r = rows(&b);
        let x = Ctx::new(&r, &r, &[]);
        let t = run("sdtcp_nr7id", &x, 0, r.len() - 1, &Params::new()).unwrap();
        // bar 7 is NR7 and inside bar 6; bar 8 trades 100.7 = 100.6 + 0.10: long at 100.7, out at bar 10's close (3rd day)
        assert_eq!(t.iter().map(|z| (z.dir, z.legs[0].i, z.legs[0].px, z.exit_i, z.exit_px)).collect::<Vec<_>>(), vec![(1., 8, 100.69999999999999, 10, 101.3)]);
    }
}

// Instrument admission: Suri Duddella (Trade Chart Patterns Like The Pros) 2026-11-01 (titles lane K8).
// Admission only for the module REVIEWED lists (authors/titles-1030/K8w/k8_ref.py (header)).
// Runs on actual indices, ETFs and stocks, US and India (index_etf_or_stock, nifty50 basket, declared application).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "sdtcp" && crate::books::sdtcp::reviewed(def.id),
    label: "Pattern setups shown on e-mini tick charts and US stock charts with no results; daily ETFs, US/India indices and stocks are a declared application.",
    basis: "Suri Duddella, Trade Chart Patterns Like The Pros (2007) p.28-35, 124-127 (independent check authors/titles-1030/K8w/k8_ref.py); p.9-10, 14-18, 20-26, 36-38, 63, 66-90, 134-138, 150-151, 176, 180, 188, 222, 246, 252 (authors/conv-1123/codes-sdtcp/ref1.py)",
};
