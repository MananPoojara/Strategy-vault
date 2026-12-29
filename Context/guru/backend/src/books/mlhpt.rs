//! Marcel Link, "High Probability Trading" (McGraw-Hill, 2003).
//! Source copy: Books/Marcel Link/★Marcel Link High Probability Trading[1] (2).pdf. Page refs = printed page (PDF page = printed + 20).
//! README and oracle: library/mlhpt/.
use crate::connors::{atr, dmi, rsi, sma, true_range, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday_ep6::{self as ep6, Ev, Seg};

pub const BOOK: &str = "mlhpt";
/// Admitted ids (authors/link/admission/SOURCE-CONTRACT.md).
pub const REVIEWED: &[&str] = &["mlhpt_bo10", "mlhpt_sample", "mlhpt_ma_scale", "mlhpt_retrace", "mlhpt_stoch_retest", "mlhpt_stoch_fail",
    "mlhpt_rsi50_hold", "mlhpt_flat_div", "mlhpt_double", "mlhpt_ma2", "mlhpt_adx_stoch"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const BO_NOTE: &str = "Run on the daily index (the book says \"periods\" and gives no time frame for this system). Long only: the book states the short side in prose (\"or to short the lowest low\") but gives no short exit. \"Last three bars\" = the three bars before the current one (the current bar cannot close below its own low). Entry at the next bar's open as stated; the exit is also taken at the next bar's open [Book silent on the exit's timing; p.exit_close = 1 exits on the signal bar's close]. One position at a time.";
const SAMPLE_NOTE: &str = "TradeStation code p.263-264, run on daily index bars. Entries \"On Close\" fill at the signal bar's close and reverse an opposite position (TradeStation Buy/Sell); a same-direction signal is ignored. StdDev = TradeStation population standard deviation; the entry buffer uses StdDev(Close,10)[1], the stop uses Close - 2*StdDev(Close,10) of the entry bar (at$ = the entry bar) and is active from the next bar (open through it = open fill). ADX(10) = Wilder ADX (engine dmi). SlowD(14) = legacy TradeStation SlowD (FastK 14, SlowK and SlowD smoothed (2*prev + new)/3). The printed exit block has no begin/end; it is coded as the prose says: ADX > 30 -> exit on the 10/35 SMA cross, ADX < 20 -> exit when BarsSinceEntry = 10, otherwise exit when SlowD > 85 (long) / < 15 (short). Exit orders are market orders for the next bar's open and, as in TradeStation, an exit condition true on the entry bar exits that new position at the next open. Exit at the open is processed before the stop and before that bar's close entry.";
const TL_GAP: &str = "Discretionary: needs a hand-drawn downward-sloping trendline (\"Buy if the current bar's close is higher than the trendline plus 10 ticks\", p.173).";
const FRAG_GAP: &str = "Entry fragments only (p.252-257: close above the 10-bar high +5 points or +StdDev; two closes above the 35-bar MA; 10/35 MA crossover; SlowK/SlowD and RSI(10) crossing 30; ADX(10) > 30 and SlowD(14) > 85). The book pairs no exit with them; the exits on p.259-260 are a menu (\"These are just a few examples. You have to test different ideas\"). Combining them would invent a system.";
const MTF_GAP: &str = "Multiple time-frame MA crossover (p.90): a 60-minute crossover allows longs only, taken and exited on 5-minute crossovers. The book gives no moving-average lengths (\"a simple moving average crossover system as in Charts 5-5 and 5-6\") and needs intraday bars.";

const SCALE_NOTE: &str = "p.108, on a daily chart (the averages are called 10-day, 35-day, 200-day). The book's example is the short side of a falling market; the long side is its mirror. Declared readings (not from the book): three equal units of one third; the two adds are fresh crossings after the first unit, each taken once; the book allows \"lighten up or get out of the whole position\" on a crossing the other way, and the card gets out of all of it on the opposite 10/35 crossing (option: on the 10-day crossing back over the 200-day). Orders fill at the next open. Choices left open by the book: unit sizes, which crossing lightens, sides.";
const RETRACE_NOTE: &str = "pp.115-117, on daily bars (the book's chart is 5-minute EBAY). Printed: retracement levels 38.2, 50 and 61.8 percent, out past 67 to about 70 percent, extension targets 1.382, 1.5 and 1.618 of the move. Declared readings (not from the book): a move runs between two swing points, each the extreme of 5 bars on both sides, known only 5 bars later; entry on a limit at the 61.8 level (the book's example), stop at 70 percent, target 1.382 of the move measured from its start. A level already passed before the swing is confirmed is not traded. A stop gapped through fills at the open; the target is not taken on the entry bar (order within the day unknown). Choices left open: swing size, ratio, target.";
const RETEST_NOTE: &str = "pp.130 (strategies 3 and 4), on daily bars (the book's chart is 5-minute S&P). Slow stochastic 14,3,3 with the 25 / 75 lines of Chart 7-3; smoothing as in the author's TradeStation code. The exit is printed: get out when both lines dip below the overbought area. Shorts are the mirror (\"assume the opposite for going short\", p.129). Declared readings (not from the book): a retest is a fall of more than 5 points from the %K peak and a return to within 5 points of it without leaving the overbought area. Orders at the next open. Choices left open: retest distance, level.";
const FAIL_NOTE: &str = "pp.130-131 (strategy 5), on daily bars. Printed: the failed move \"can happen any time both lines change direction\", with small risk to the recent high and an exit on a clear reversal in the stochastics. Declared readings (not from the book): %K crosses under %D, turns up without getting back above %D and turns down again within 5 bars; the recent high is the highest high since %K last moved above %D; the exit is %K crossing back above %D. Longs are the mirror. Entry and exit at the next open, the stop intraday. Choices left open: failure window, exit crossing.";
const RSI50_NOTE: &str = "p.133 (strategy 2), on daily bars (the book's chart is 5-minute S&P). RSI 14, levels 30 / 70. Declared readings (not from the book): a strong market is a close above the 50-bar average (the book's monitoring average); the stall is an RSI that has come down from above 50 into 45..50 and turns up; out when the RSI falls under 45 or comes back under 70 (the printed overbought sell). Weak markets mirrored for shorts. Orders at the next open. Choices left open: trend test, stall band, exit.";
const FLAT_NOTE: &str = "pp.141-142 (divergence 2). The author writes that \"Divergences are not easily programmed into computerized trading systems\"; this is one labelled reading, not his system. Declared (not from the book): downtrend = close under the 50-bar average; flat = close within one 14-bar ATR of the close 10 bars earlier; short when slow %K (14,3,3) rises from under 50 to 75 within those 10 bars; cover when %K reaches 25. Longs are the mirror. Orders at the next open, no stop is printed. Choices left open: flat test, trend test, exit.";
const DOUBLE_NOTE: &str = "pp.165-166, on daily bars (Chart 8-9 is 10-minute Intel). Printed: a small position as soon as the market fails to make a lower low at its previous low, stop at that low, add when the resistance line between the two lows is broken. Declared readings (not from the book): the previous low is a swing low (lowest of 5 bars on both sides); the test is a later low no more than half a 14-bar ATR above it; the failure is the next bar holding the low and closing higher; half position first and half on the add (a close above the highest high between the two lows); no profit exit is printed, so the card uses the book's own close under the 3-bar low. Tops mirrored. The book's Trendline A needs a hand-drawn line and is not used. Choices left open: distance, failure test, exit.";
const MA2_NOTE: &str = "p.255, TradeStation code on daily bars: 10 average crosses over the 35, buy. The text says one would place the order at the beginning of the next bar, so the card fills at the next open; the same page rewrites it as \"If Average(Close,Length1) [1] Crosses Over Average(Close,Length2) [1] Then Buy On Open\". Printed optional conditions, off by default: trade only with the 50- or 200-bar average rising (higher than 10 bars back), and pp.255-256 \"Input: Length2(35), ATRlen(10); Condition2 = (Close -(Average(Close,Length2)) < AvgTrueRange(ATRlen(10))\": the close less the 35 average is below one 10-bar ATR (a simple average of true range, as TradeStation defines AvgTrueRange), one-sided as printed; the short side, where switched on, is the mirror. No exit is printed: the card exits on the opposite crossing (declared). Choices left open: exit, sides, use of the conditions.";
const ADXS_NOTE: &str = "p.257, TradeStation code on daily bars: ADX(10) above 30 and SlowD(14) above 85, buy on the close; the text adds an exit when the stochastics drop below 70. SlowD smoothing as in the author's platform. The short mirror (SlowD under 15, out above 30) is an option, not printed. Choices left open: smoothing, mirror.";

const DAYREV_NOTE: &str = "Runs on 1-minute bars of SPY, SPX, NIFTY 50 and NIFTYBANK only (decision #240: on daily bars the order of the new low and the crossing is unknown on most signal days). Declared readings (not from the book): the filter is 0.1% of yesterday's close (\"a small filter that varies by market\"); \"moving strongly in my direction\" = the close in the top quarter of the day's range (bottom quarter for a short), else out at the close; the stop stays at the entry day's extreme while the trade is held; an opposite signal closes and reverses; each side enters at most once a day. Choices left open: filter size, strong-close test.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, group, dir, status, rules, notes| StrategyDef {
        id, name, group, session: 0, dir, status, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None,
    };
    use Status::*;
    vec![
        d("mlhpt_bo10", "10-bar close breakout, 3-bar-low exit", "Ch 9 · Breakouts and Reversals", "Long", Live, &[
            "E|\"Entry signal: Buy on the opening of the next bar if the current bar closes higher than the highest high of the previous 10 bars.\" p.173",
            "X|\"Exit signal: Exit if the current bar closes below the lowest low of the last three bars.\" p.173",
            "F|Option trend (off): the breakout \"in the direction of the major trend\", a new high in an uptrend, 10-day high in and 3-day low out (p.162-163); no trend test is printed, the average is our choice",
            "F|Option vol (off): the program of p.254 buys a 10-bar high only if \"Volume>(Average(Volume,LengthV)*1.25)\", LengthV 5",
        ], BO_NOTE),
        d("mlhpt_sample", "Sample system: 10-bar breakout + 0.5 SD, ADX-switched exits, 2 SD stop", "Ch 12 · System Trading", "Long/Short", Live, &[
            "E|\"If Close > Highest(High,Length)[1] + StdDev(Close,10)[1]* SD Then Buy(\"Buy1\") On Close;\" Length 10, SD .5 p.263",
            "E|\"If Close < Lowest(Low,Length)[1] - StdDev(Close,10)[1]* SD Then Sell(\"Sell1\") On Close;\" p.263",
            "X|\"ExitLong(\"Stop1\") From Entry(\"Buy1\") at$ Close - 2*StdDev(Close,10) Stop;\" (short: + 2*StdDev) p.263",
            "X|\"If ADX(LengthADX) > 30 Then If Average(Close,Length1) Crosses Below Average(Close,Length2) Then ExitLong\" (crosses above: ExitShort), LengthADX 10, Length1 10, Length2 35 p.263",
            "X|\"If ADX(LengthADX) < 20 Then If BarsSinceEntry=BSE Then ExitLong / ExitShort\" BSE 10 p.263",
            "X|\"Else If SlowD(14) > 85 Then ExitLong; If SlowD(14) < 15 Then ExitShort\" p.264",
        ], SAMPLE_NOTE),
        d("mlhpt_ma_scale", "10/35/200-day averages, built in three steps", "Ch 6 · Trading with the Trend", "Long/Short", Live, &[
            "E|\"you could take a small position at Point A, when the 10-day average crosses the 35-day average, and then add to it when the market and the 10-day average cross the 200-day (Point B) and add some more when the 35-day average crosses below the 200-day average (Point C).\" p.108",
            "X|\"you can either lighten up or get out of the whole position\" on a crossing the other way p.108",
        ], SCALE_NOTE),
        d("mlhpt_retrace", "Entry on a 61.8% retracement, stop 70%, 1.382 target", "Ch 6 · Trading with the Trend", "Long/Short", Live, &[
            "E|\"The better trade is to get in while the market is rallying and is near but hasn't hit the 61.8 percent retracement area yet.\" p.116",
            "X|\"If you go short and then it rallies past the 67 percent to about 70 percent level you may get out\" p.116; targets 1.382, 1.5 and 1.618 of the move pp.116-117",
        ], RETRACE_NOTE),
        d("mlhpt_stoch_retest", "Stochastic retests its extreme", "Ch 7 · Using Oscillators", "Long/Short", Live, &[
            "E|\"the indicator moves into overbought territory, prices pull back a bit, and then the indicator retests its extreme\" p.130",
            "X|\"one can get out when both lines dip below the overbought territory.\" p.130",
        ], RETEST_NOTE),
        d("mlhpt_stoch_fail", "Failed %K/%D crossover", "Ch 7 · Using Oscillators", "Long/Short", Live, &[
            "E|\"If on this upturn the lines can't completely cross over and start going back up, one could go short.\" p.130",
            "X|\"small risk to the highs\" p.130; \"For an exit one could use a clear reversal in the stochastics.\" p.131",
        ], FAIL_NOTE),
        d("mlhpt_rsi50_hold", "RSI stalls at the 50 line", "Ch 7 · Using Oscillators", "Long/Short", Live, &[
            "E|\"During strong markets the RSI may not dip down to the 30 line, and so a dip to or slightly below 50 may be considered a buying opportunity.\" p.133",
            "X|[our choice] out when the RSI falls under 45 or comes back under 70 (p.133 prints the 70 line as the sell)",
        ], RSI50_NOTE),
        d("mlhpt_flat_div", "Flat market while the stochastic rises", "Ch 7 · Using Oscillators", "Long/Short", Live, &[
            "E|\"when the market is trending down and then stays pretty flat for a while but the oscillator moves up toward the overbought level\" p.141",
            "X|[our choice] cover when slow %K reaches 25 (longs: sell at 75); no exit is printed",
        ], FLAT_NOTE),
        d("mlhpt_double", "Double bottom or top at the previous extreme", "Ch 8 · Breakouts and Reversals", "Long/Short", Live, &[
            "E|\"one can take a small long position as soon as the market fails to make a lower low\" p.166; \"add to the position after either Trendline A or Resistance Line B gets broken.\" p.166",
            "X|\"there is a clearly defined risk level (the previous low) where one can place a stop.\" p.166",
        ], DOUBLE_NOTE),
        d("mlhpt_ma2", "10/35 moving average crossover", "Ch 12 · System Trading", "Long", Live, &[
            "E|\"If Average(Close,Length1) Crosses Over Average(Close,Length2) Then Buy On Close;\" Length1 10, Length2 35 p.255",
            "X|[our choice] exit on the opposite 10/35 crossing; no exit is printed",
        ], MA2_NOTE),
        d("mlhpt_adx_stoch", "Strong trend: ADX over 30 and SlowD over 85", "Ch 12 · System Trading", "Long", Live, &[
            "E|\"If ADX(10) > 30 And SlowD(14) > 85 Then Buy On Close;\" p.257",
            "X|\"exits the trade if the stochastics drops below 70\" p.257",
        ], ADXS_NOTE),
        d("mlhpt_ma3", "Three moving averages 10/35/50 on 5-minute bars", "Ch 6 · Trading with the Trend", "Long/Short", Live, &[ // lane K53: run in books/k53intra.rs
            "F|\"A simple moving average crossover system a day trader can use involves looking at three moving averages on a 5-minute chart, say, 10, 35, and 50\" p.108",
            "E|\"Buy when the close is above the 50-period average and the 10-period average is above both the 35- and the 50-period averages.\" p.109",
            "X|\"If the close is above the 50-period average but the 10-period average is below the 35-period average exit longs but do not go short.\" p.109 (short mirrored: \"Sell when the close is below the 50-period average and the 10-period average is below both the 35- and the 50-period averages\")",
            "A|Read [lane K53, decision 229 (7)]: the book does not say which average or when the order fills: simple averages of the 5-minute closes and orders at the 5-minute bar's close [declared readings, where the source is silent]; session-aligned 5-minute bars from the 1-minute file, one series across days (the book gives no end-of-day exit, so none is added); an opposite entry reverses.",
        ], "The author: \"This is just an idea for a simple system and not one that I would recommend using on its own.\" (p.108). Chart 6-7 is 5-minute KLAC; no results. Runs on SPY and SPX minutes (declared application); the NIFTY 50 and NIFTYBANK minute results are withdrawn (decisions #231/#234: NSE cash-index minutes are dominated by stale component prices). No costs in the vault's run. Cash-index shorts are hypothetical."),
        d("mlhpt_day_reversal", "Reversal day: enter back through unchanged (1-minute)", "Ch 8 · Trendlines and Reversals", "Long/Short", Live, &[
            "F|\"I would keep track of every commodity that made a higher high or a lower low compared with the day before.\" p.164",
            "E|\"I would place a stop to get me in, just at the other side of unchanged\" p.164-165",
            "X|\"If the market finished the day moving strongly in my direction, I would hold on\" p.165",
            "X|\"For an exit I used the low of the day as a stop or a signal in the opposite direction.\" p.248",
        ], DAYREV_NOTE),
        d("mlhpt_trendline", "Trendline break + 10 ticks", "Ch 9 · Breakouts and Reversals", "Long", NotTestable(TL_GAP), &[
            "E|\"Buy if the current bar's close is higher than the trendline plus 10 ticks.\" p.173", "X|\"Exit if both the current bar and the previous bar close below the trendline.\" p.173",
        ], TL_GAP),
        d("mlhpt_fragments", "System-writing entry fragments (no exits)", "Ch 12 · System Trading", "Long", NotTestable(FRAG_GAP), &["E|\"If Close > Highest(High,10)[1] + 5 points Then Buy On Close;\" p.253 and similar"], FRAG_GAP),
        d("mlhpt_mtf", "Multiple time-frame MA crossover", "Ch 5 · Multiple Time Frames", "Long", NotTestable(MTF_GAP), &["E|\"get a buy signal on the 60-minute chart when the moving averages crossed to the upside\" p.90"], MTF_GAP),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "mlhpt_bo10" => ("mlhpt_bo", "Link breakout systems", "10-bar close breakout"),
        "mlhpt_sample" => ("mlhpt_bo", "Link breakout systems", "Sample system (ADX exits)"),
        "mlhpt_trendline" => ("mlhpt_bo", "Link breakout systems", "Trendline · not testable"),
        "mlhpt_fragments" => ("mlhpt_bo", "Link breakout systems", "Fragments · not testable"),
        "mlhpt_ma3" => ("mlhpt_ma", "Link moving-average systems", "10/35/50 on 5-minute bars"),
        "mlhpt_ma_scale" => ("mlhpt_ma", "Link moving-average systems", "10/35/200 in three steps"),
        "mlhpt_ma2" => ("mlhpt_ma", "Link moving-average systems", "10/35 crossover"),
        "mlhpt_retrace" => ("mlhpt_turn", "Link pullback and reversal trades", "Retracement entry"),
        "mlhpt_day_reversal" => ("mlhpt_turn", "Link pullback and reversal trades", "Reversal-day entry"),
        "mlhpt_double" => ("mlhpt_turn", "Link pullback and reversal trades", "Double bottom or top"),
        "mlhpt_stoch_retest" => ("mlhpt_osc", "Link oscillator trades", "Stochastic retest"),
        "mlhpt_stoch_fail" => ("mlhpt_osc", "Link oscillator trades", "Failed crossover"),
        "mlhpt_rsi50_hold" => ("mlhpt_osc", "Link oscillator trades", "RSI stall at 50"),
        "mlhpt_flat_div" => ("mlhpt_osc", "Link oscillator trades", "Flat-market divergence"),
        "mlhpt_adx_stoch" => ("mlhpt_osc", "Link oscillator trades", "ADX and SlowD"),
        "mlhpt_mtf" => ("mlhpt_ma", "Link moving-average systems", "Multi time frame · not testable"),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(match id {
        "mlhpt_bo10" => vec![p("entry", "Breakout: highest high of previous bars", 10.0, 3.0, 50.0, 1.0), p("exit", "Exit: lowest low of last bars", 3.0, 2.0, 20.0, 1.0),
            p("exit_close", "Exit at: 0 = next open, 1 = signal close [Not from the book]", 0.0, 0.0, 1.0, 1.0),
            p("trend", "Buy only when the signal close is above its average of this many days: 0 = off; 50 is our choice (p.162-163 names the trend, not a test)", 0.0, 0.0, 200.0, 10.0),
            p("vol", "Buy only when volume is above this multiple of its 5-day average: 0 = off; 1.25 printed p.254", 0.0, 0.0, 3.0, 0.25)],
        "mlhpt_sample" => vec![p("length", "Breakout bars (Length)", 10.0, 5.0, 40.0, 1.0), p("sd", "Entry buffer (SD)", 0.5, 0.0, 2.0, 0.25),
            p("stop_sd", "Stop distance (SD)", 2.0, 0.5, 4.0, 0.5), p("adx_n", "ADX length", 10.0, 5.0, 30.0, 1.0),
            p("adx_hi", "Trending ADX above", 30.0, 20.0, 50.0, 5.0), p("adx_lo", "Choppy ADX below", 20.0, 10.0, 30.0, 5.0),
            p("ma1", "Fast MA (Length1)", 10.0, 5.0, 30.0, 1.0), p("ma2", "Slow MA (Length2)", 35.0, 20.0, 100.0, 5.0),
            p("bse", "Bars since entry (BSE)", 10.0, 3.0, 30.0, 1.0), p("slowd_hi", "SlowD long exit above", 85.0, 60.0, 95.0, 5.0)],
        "mlhpt_ma_scale" => vec![p("exit", "Get out on: 0 = opposite 10/35 cross, 1 = 10-day back over the 200-day [Not from the book]", 0.0, 0.0, 1.0, 1.0), p("side", "Sides: 0 = both, 1 = long, -1 = short", 0.0, -1.0, 1.0, 1.0)],
        "mlhpt_retrace" => vec![p("swing", "Swing point: bars each side [Not from the book]", 5.0, 2.0, 20.0, 1.0), p("ratio", "Entry retracement %", 61.8, 30.0, 66.0, 0.1),
            p("stop", "Stop retracement %", 70.0, 67.0, 80.0, 1.0), p("target", "Target: multiple of the move", 1.382, 1.0, 2.0, 0.001)],
        "mlhpt_day_reversal" => vec![p("filter", "Stop beyond unchanged, % of yesterday's close [Not from the book]", 0.1, 0.0, 1.0, 0.05),
            p("strong", "Held overnight when the close is in this top share of the day's range, % (bottom for a short; 0 = never) [Not from the book]", 25.0, 0.0, 100.0, 5.0)],
        "mlhpt_stoch_retest" => vec![p("tol", "Retest distance in points [Not from the book]", 5.0, 1.0, 15.0, 1.0), p("level", "Overbought line (oversold = 100 minus it)", 75.0, 60.0, 90.0, 5.0)],
        "mlhpt_stoch_fail" => vec![p("window", "Bars from the cross to the failed turn [Not from the book]", 5.0, 2.0, 15.0, 1.0)],
        "mlhpt_rsi50_hold" => vec![p("trend", "Trend average [Not from the book]", 50.0, 20.0, 200.0, 10.0), p("band", "Stall band below 50, points", 5.0, 1.0, 15.0, 1.0)],
        "mlhpt_flat_div" => vec![p("trend", "Trend average [Not from the book]", 50.0, 20.0, 200.0, 10.0), p("flat_n", "Flat window, bars [Not from the book]", 10.0, 3.0, 40.0, 1.0),
            p("flat_atr", "Flat: close change at most ATR multiple [Not from the book]", 1.0, 0.25, 3.0, 0.25)],
        "mlhpt_double" => vec![p("tol", "Test: low within ATR multiple of the old low [Not from the book]", 0.5, 0.0, 2.0, 0.25), p("exit", "Exit: close under the low of last bars", 3.0, 2.0, 20.0, 1.0)],
        "mlhpt_ma2" => vec![p("fast", "Fast average (Length1)", 10.0, 2.0, 50.0, 1.0), p("slow", "Slow average (Length2)", 35.0, 10.0, 200.0, 1.0),
            p("dir", "Only with a rising average: 0 = off, 50 or 200", 0.0, 0.0, 200.0, 50.0), p("atr", "Close less than this many ATR(10) above the slow average: 0 = off", 0.0, 0.0, 3.0, 0.5),
            p("short", "Short side [Not from the book]: 0 = off, 1 = on", 0.0, 0.0, 1.0, 1.0)],
        "mlhpt_adx_stoch" => vec![p("adx", "ADX above", 30.0, 15.0, 50.0, 5.0), p("in", "SlowD above", 85.0, 70.0, 95.0, 5.0), p("out", "Exit: SlowD below", 70.0, 50.0, 85.0, 5.0),
            p("short", "Short mirror [Not from the book]: 0 = off, 1 = on", 0.0, 0.0, 1.0, 1.0)],
        _ => return None,
    })
}

pub fn validate(id: &str, p: &Params) -> Option<String> {
    let schema = params(id)?;
    for (k, &v) in p {
        let Some(d) = schema.iter().find(|d| d.key == k) else { return Some(format!("unknown parameter {k}")) };
        let int = d.def.fract() == 0.0 && d.step.fract() == 0.0;
        if !v.is_finite() || v < d.min || v > d.max || (int && v.fract() != 0.0) { return Some(format!("{k} must be in {}..{}", d.min, d.max)); }
    }
    None
}

fn trade(dir: f64, i: usize, px: f64, kind: &'static str, sig: usize) -> Trade {
    Trade { dir, legs: vec![Leg { i, px, w: 1.0 }], exit_i: i, exit_px: px, reason: String::new(), entry_kind: kind, signal_i: sig, open: false, exits: vec![] }
}
fn close_out(mut t: Trade, i: usize, px: f64, sig: usize, why: &str) -> Trade { t.exit_i = i; t.exit_px = px; t.signal_i = sig; t.reason = why.into(); t }
/// Population standard deviation of v[i+1-n..=i].
fn sd(v: &[f64], i: usize, n: usize) -> f64 {
    if i + 1 < n { return f64::NAN; }
    let w = &v[i + 1 - n..=i];
    let m = w.iter().sum::<f64>() / n as f64;
    (w.iter().map(|x| (x - m).powi(2)).sum::<f64>() / n as f64).sqrt()
}
/// Legacy TradeStation SlowD: FastK(n), SlowK = (2*SlowK[1] + FastK)/3, SlowD = (2*SlowD[1] + SlowK)/3 (as module stad2).
fn slowd(x: &Ctx, n: usize) -> Vec<f64> { slow_stoch(x, n).1 }
/// (SlowK, SlowD), same smoothing.
fn slow_stoch(x: &Ctx, n: usize) -> (Vec<f64>, Vec<f64>) {
    let len = x.c.len();
    let (mut k, mut d) = (vec![f64::NAN; len], vec![f64::NAN; len]);
    for i in n.saturating_sub(1)..len {
        let hh = x.h[i + 1 - n..=i].iter().copied().fold(f64::MIN, f64::max);
        let ll = x.l[i + 1 - n..=i].iter().copied().fold(f64::MAX, f64::min);
        let fk = if hh > ll { (x.c[i] - ll) / (hh - ll) * 100.0 } else { 0.0 };
        k[i] = if i == 0 || !k[i - 1].is_finite() { fk } else { (2.0 * k[i - 1] + fk) / 3.0 };
        d[i] = if i == 0 || !d[i - 1].is_finite() { k[i] } else { (2.0 * d[i - 1] + k[i]) / 3.0 };
    }
    (k, d)
}

fn bo10(x: &Ctx, from: usize, to: usize, n: usize, m: usize, on_close: bool, trend: usize, vol: f64) -> Vec<Trade> {
    // entry filters, off at 0: trend = close above its `trend`-day average; vol = volume above vol times its 5-day average (today included, TradeStation Average)
    let avg = (trend > 0).then(|| sma(&x.c, trend));
    let passes = |i: usize| {
        let v = |k: usize| x.r[k].volume.unwrap_or(f64::NAN);
        avg.as_ref().map_or(true, |a| x.c[i] > a[i]) && (vol == 0.0 || i >= 4 && v(i) > (i - 4..=i).map(v).sum::<f64>() / 5.0 * vol)
    };
    let mut out = vec![];
    let mut cur: Option<Trade> = None;
    for i in from.max(n.max(m))..=to {
        if let Some(t) = cur.take() {
            if x.c[i] < x.l[i - m..i].iter().copied().fold(f64::MAX, f64::min) {
                if on_close { out.push(close_out(t, i, x.c[i], i, "close below the 3-bar low · close")); }
                else if i < to { out.push(close_out(t, i + 1, x.o[i + 1], i, "close below the 3-bar low · next open")); }
                else { cur = Some(t); }
                continue;
            }
            cur = Some(t);
            continue;
        }
        if i < to && x.c[i] > x.h[i - n..i].iter().copied().fold(f64::MIN, f64::max) && passes(i) {
            cur = Some(trade(1.0, i + 1, x.o[i + 1], "open", i));
        }
    }
    // an exit at the next open can land on bar to+1 only when i == to, which is excluded above
    if let Some(t) = cur { let mut t = close_out(t, to, x.c[to], to, "open"); t.open = true; out.push(t); }
    out
}

/// Prices seen from side d: for d = -1 they are negated (high and low swap), so one long-side rule covers both.
fn side(x: &Ctx, d: f64, i: usize) -> (f64, f64, f64, f64) {
    if d > 0.0 { (x.o[i], x.h[i], x.l[i], x.c[i]) } else { (-x.o[i], -x.l[i], -x.h[i], -x.c[i]) }
}
fn finish(mut out: Vec<Trade>, cur: Option<Trade>, x: &Ctx, to: usize) -> Vec<Trade> {
    if let Some(t) = cur { let mut t = close_out(t, to, x.c[to], to, "open"); t.open = true; out.push(t); }
    out
}
/// One position at a time. `entry(i)` -> (side, stop price) on the close of bar i, `exit(i, side)` -> reason.
/// Orders fill at the next open (on_close: at that close); a stop works from the fill, gap = open.
fn swing(x: &Ctx, from: usize, to: usize, on_close: bool, sides: &[f64],
    mut entry: impl FnMut(usize, f64) -> Option<Option<f64>>, exit: impl Fn(usize, f64) -> Option<&'static str>) -> Vec<Trade> {
    let mut out = vec![];
    let mut cur: Option<(Trade, Option<f64>)> = None;
    let (mut want_in, mut want_out): (Option<(f64, Option<f64>, usize)>, Option<&'static str>) = (None, None);
    for i in from..=to {
        if let Some(why) = want_out.take() {
            if let Some((t, _)) = cur.take() { out.push(close_out(t, i, x.o[i], i - 1, why)); }
        }
        if let Some((d, st, s)) = want_in.take() {
            if cur.is_none() && st.map_or(true, |st| d * (x.o[i] - st) > 0.0) { cur = Some((trade(d, i, x.o[i], "open", s), st)); }
        }
        if let Some((t, Some(st))) = cur.as_ref() {
            let (d, st) = (t.dir, *st);
            let (o, _, l, _) = side(x, d, i);
            let px = if !on_close && o <= d * st { Some(x.o[i]) } else if l <= d * st { Some(st) } else { None };
            if let Some(px) = px { let (t, _) = cur.take().unwrap(); out.push(close_out(t, i, px, i, "stop")); }
        }
        // every bar feeds the entry state machines, in position or not
        let mut sig = None;
        for &d in sides { if let Some(st) = entry(i, d) { sig.get_or_insert((d, st)); } }
        if let Some((t, _)) = cur.as_ref() {
            if let Some(why) = exit(i, t.dir) {
                if on_close { let (t, _) = cur.take().unwrap(); out.push(close_out(t, i, x.c[i], i, why)); continue; }
                if i < to { want_out = Some(why); }
            }
        }
        if let Some((d, st)) = sig {
            if cur.is_none() || want_out.is_some() {
                if on_close { cur = Some((trade(d, i, x.c[i], "close", i), st)); } else if i < to { want_in = Some((d, st, i)); }
            }
        }
    }
    finish(out, cur.map(|c| c.0), x, to)
}

fn idx(d: f64) -> usize { if d > 0.0 { 0 } else { 1 } }
/// Oscillator seen from side d (short side = 100 - value).
fn flip(v: f64, d: f64) -> f64 { if d > 0.0 { v } else { 100.0 - v } }
fn crossed(a: &[f64], b: &[f64], i: usize, d: f64) -> bool { i > 0 && d * (a[i] - b[i]) > 0.0 && d * (a[i - 1] - b[i - 1]) <= 0.0 }

fn ma_scale(x: &Ctx, from: usize, to: usize, exit200: bool, sidep: f64) -> Vec<Trade> {
    let (a, b, c) = (sma(&x.c, 10), sma(&x.c, 35), sma(&x.c, 200));
    let mut out = vec![];
    let mut cur: Option<(Trade, bool, bool)> = None; // trade, second unit taken, third unit taken
    let mut start: Option<f64> = None;
    let (mut add, mut leave) = (0u8, false);
    for i in from.max(200)..=to {
        if leave { if let Some((t, _, _)) = cur.take() { out.push(close_out(t, i, x.o[i], i - 1, if exit200 { "10-day back over the 200-day · next open" } else { "10/35 crossed the other way · next open" })); } leave = false; }
        if let Some(d) = start.take() {
            if cur.is_none() { let mut t = trade(d, i, x.o[i], "open", i - 1); t.legs[0].w = 1.0 / 3.0; cur = Some((t, false, false)); }
        }
        if let Some((t, _, _)) = cur.as_mut() { for _ in 0..add { t.legs.push(Leg { i, px: x.o[i], w: 1.0 / 3.0 }); } }
        add = 0;
        if i == to { break; }
        let signal = [1.0, -1.0].into_iter().find(|&d| (sidep == 0.0 || sidep == d) && crossed(&a, &b, i, d));
        if let Some((t, second, third)) = cur.as_mut() {
            let d = t.dir;
            let both = |k: usize| d * (x.c[k] - c[k]) > 0.0 && d * (a[k] - c[k]) > 0.0;
            if if exit200 { crossed(&a, &c, i, -d) } else { crossed(&a, &b, i, -d) } { leave = true; }
            else {
                if !*second && both(i) && !both(i - 1) { *second = true; add += 1; }
                if !*third && crossed(&b, &c, i, d) { *third = true; add += 1; }
            }
        }
        if cur.is_none() || leave { start = signal; }
    }
    finish(out, cur.map(|c| c.0), x, to)
}
/// Swing pivot seen from side d: bar p is the lowest of k bars on each side.
fn is_low(x: &Ctx, d: f64, p: usize, k: usize, i: usize) -> bool {
    p >= k && p + k == i && (p - k..=i).all(|j| side(x, d, j).2 >= side(x, d, p).2)
}

fn retrace(x: &Ctx, from: usize, to: usize, k: usize, ratio: f64, stop: f64, target: f64) -> Vec<Trade> {
    let mut out = vec![];
    let mut cur: Option<(Trade, f64, f64)> = None; // trade, stop, target
    let mut begin: [Option<(usize, f64)>; 2] = [None; 2]; // per side: swing point where the move starts
    let mut setup: Option<(f64, f64, f64, f64, f64)> = None; // side, limit, stop, target, move end
    for i in from..=to {
        let mut filled = false;
        if cur.is_none() {
            if let Some((d, lim, st, tg, end)) = setup {
                let (o, h, l, _) = side(x, d, i);
                if l <= d * lim {
                    if o > d * st { let px = if o <= d * lim { x.o[i] } else { lim }; cur = Some((trade(d, i, px, "limit", i), st, tg)); filled = true; }
                    setup = None;
                } else if h > d * end { setup = None; } // the move goes on without a pullback
            }
        }
        if let Some((t, st, tg)) = cur.as_ref() {
            let (d, st, tg) = (t.dir, *st, *tg);
            let (o, h, l, _) = side(x, d, i);
            let px = if !filled && o <= d * st { Some((x.o[i], "stop · gap")) } else if l <= d * st { Some((st, "stop past the retracement")) }
                else if !filled && o >= d * tg { Some((x.o[i], "target · gap")) } else if !filled && h >= d * tg { Some((tg, "extension target")) } else { None };
            if let Some((px, why)) = px { let (t, _, _) = cur.take().unwrap(); out.push(close_out(t, i, px, i, why)); }
        }
        for d in [1.0, -1.0] {
            if i < k { continue; }
            let p = i - k;
            // for a long: the move runs up from a swing low (start) to a swing high (end)
            if is_low(x, d, p, k, i) { begin[idx(d)] = Some((p, side(x, d, p).2)); }
            if is_low(x, -d, p, k, i) {
                let end = -side(x, -d, p).2;
                if let Some((s, start)) = begin[idx(d)] {
                    let size = end - start;
                    let lim = end - ratio * size;
                    let seen = (p + 1..=i).any(|j| side(x, d, j).2 <= lim || side(x, d, j).1 > end);
                    if s < p && size > 0.0 && !seen && cur.is_none() {
                        setup = Some((d, d * lim, d * (end - stop * size), d * (start + target * size), d * end));
                    }
                }
            }
        }
    }
    finish(out, cur.map(|c| c.0), x, to)
}

fn double(x: &Ctx, from: usize, to: usize, tol: f64, m: usize) -> Vec<Trade> {
    let a = atr(x.r, 14);
    let k = 5;
    let mut out = vec![];
    let mut cur: Option<(Trade, f64, f64, bool)> = None; // trade, stop, resistance (side view), added
    let mut piv: [Option<usize>; 2] = [None; 2];
    let mut touch: [Option<usize>; 2] = [None; 2];
    let (mut start, mut add, mut leave): (Option<(f64, f64, f64)>, bool, bool) = (None, false, false);
    for i in from.max(14 + k)..=to {
        if leave { if let Some((t, _, _, _)) = cur.take() { out.push(close_out(t, i, x.o[i], i - 1, "close under the low of the last bars · next open")); } leave = false; }
        if let Some((d, st, res)) = start.take() {
            if cur.is_none() && d * (x.o[i] - st) > 0.0 { let mut t = trade(d, i, x.o[i], "open", i - 1); t.legs[0].w = 0.5; cur = Some((t, st, res, false)); }
        }
        if add { if let Some((t, _, _, _)) = cur.as_mut() { t.legs.push(Leg { i, px: x.o[i], w: 0.5 }); } add = false; }
        if let Some((t, st, _, _)) = cur.as_ref() {
            let (d, st) = (t.dir, *st);
            let (o, _, l, _) = side(x, d, i);
            let px = if o <= d * st { Some(x.o[i]) } else if l <= d * st { Some(st) } else { None };
            if let Some(px) = px { let (t, _, _, _) = cur.take().unwrap(); out.push(close_out(t, i, px, i, "stop at the previous extreme")); }
        }
        for d in [1.0, -1.0] {
            let n = idx(d);
            let (_, _, l, c) = side(x, d, i);
            if let Some(p) = piv[n] {
                let level = side(x, d, p).2;
                if l < level { piv[n] = None; touch[n] = None; }
                else if let Some(tb) = touch[n].take() {
                    if c > side(x, d, tb).3 && cur.is_none() && i < to {
                        let res = (p..=tb).map(|j| side(x, d, j).1).fold(f64::MIN, f64::max);
                        start.get_or_insert((d, d * level, res));
                        piv[n] = None;
                    }
                }
                if piv[n].is_some() && i > p + k && l <= level + tol * a[i] { touch[n] = Some(i); }
            }
            if is_low(x, d, i - k, k, i) { piv[n] = Some(i - k); touch[n] = None; }
        }
        if let Some((t, _, res, added)) = cur.as_mut() {
            let d = t.dir;
            let (_, _, _, c) = side(x, d, i);
            let low = (i.saturating_sub(m)..i).map(|j| side(x, d, j).2).fold(f64::MAX, f64::min);
            if c < low { if i < to { leave = true; } }
            else if !*added && c > *res && i < to { *added = true; add = true; }
        }
    }
    finish(out, cur.map(|c| c.0), x, to)
}

fn retest(x: &Ctx, from: usize, to: usize, tol: f64, level: f64) -> Vec<Trade> {
    let (k, d) = slow_stoch(x, 14);
    let mut state: [(f64, bool); 2] = [(f64::NAN, false); 2]; // peak, pulled back
    swing(x, from.max(14), to, false, &[1.0, -1.0], |i, s| {
        let v = flip(k[i], s);
        let (peak, pulled) = &mut state[idx(s)];
        if !(v > level) { *peak = f64::NAN; *pulled = false; return None; }
        if peak.is_nan() { *peak = v; return None; }
        if *pulled && v >= *peak - tol { *pulled = false; *peak = peak.max(v); return Some(None); }
        if v < *peak - tol { *pulled = true; } else if !*pulled { *peak = peak.max(v); }
        None
    }, |i, s| (flip(k[i], s) < level && flip(d[i], s) < level).then_some("both lines back out of the extreme area · next open"))
}

fn stoch_fail(x: &Ctx, from: usize, to: usize, window: usize) -> Vec<Trade> {
    let (k, d) = slow_stoch(x, 14);
    // long (s = +1): %K crosses over %D, dips without getting back under, turns up again
    let mut state: [Option<(usize, bool, f64)>; 2] = [None; 2]; // cross bar, turned back, extreme
    let mut ext: [f64; 2] = [f64::MAX; 2]; // lowest low (side view) since %K moved to the far side
    swing(x, from.max(15), to, false, &[1.0, -1.0], |i, s| {
        let n = idx(s);
        let low = side(x, s, i).2;
        if s * (k[i] - d[i]) > 0.0 {
            if crossed(&k, &d, i, s) { state[n] = Some((i, false, ext[n].min(low))); ext[n] = f64::MAX; }
        } else { state[n] = None; ext[n] = ext[n].min(low); return None; }
        let (at, turned, e) = state[n].as_mut()?;
        if i == *at { return None; }
        *e = e.min(low);
        if i - *at > window { state[n] = None; return None; }
        if s * (k[i] - k[i - 1]) < 0.0 { *turned = true; return None; }
        if *turned && s * (k[i] - k[i - 1]) > 0.0 { let st = s * *e; state[n] = None; return Some(Some(st)); }
        None
    }, |i, s| crossed(&k, &d, i, -s).then_some("%K crossed back over %D · next open"))
}

fn rsi50(x: &Ctx, from: usize, to: usize, n: usize, band: f64) -> Vec<Trade> {
    let (r, m) = (rsi(&x.c, 14), sma(&x.c, n));
    let mut from_far = [false; 2];
    swing(x, from.max(n.max(15)), to, false, &[1.0, -1.0], |i, s| {
        let (v, prev) = (flip(r[i], s), flip(r[i - 1], s));
        let f = &mut from_far[idx(s)];
        if v < 50.0 - band { *f = false; return None; }
        let hit = *f && prev <= 50.0 && prev >= 50.0 - band && crate::connors::dm_gt(v, prev, 100.0) && s * (x.c[i] - m[i]) > 0.0;
        if hit { *f = false; } else if v > 50.0 { *f = true; }
        hit.then_some(None)
    }, |i, s| {
        let (v, prev) = (flip(r[i], s), flip(r[i - 1], s));
        if v < 50.0 - band { Some("RSI through the stall band · next open") } else if prev > 70.0 && v <= 70.0 { Some("RSI back from the extreme · next open") } else { None }
    })
}

fn flat_div(x: &Ctx, from: usize, to: usize, n: usize, w: usize, mult: f64) -> Vec<Trade> {
    let (k, m, a) = (slow_stoch(x, 14).0, sma(&x.c, n), atr(x.r, 14));
    // s = +1: rising market flat while %K falls to oversold -> buy
    swing(x, from.max(n.max(w + 14)), to, false, &[1.0, -1.0], |i, s| {
        (s * (x.c[i] - m[i]) > 0.0 && flip(k[i], s) <= 25.0 && flip(k[i - 1], s) > 25.0
            && (i - w..i).any(|j| flip(k[j], s) > 50.0) && (x.c[i] - x.c[i - w]).abs() <= mult * a[i]).then_some(None)
    }, |i, s| (flip(k[i], s) >= 75.0).then_some("stochastic at the other extreme · next open"))
}

fn ma2(x: &Ctx, from: usize, to: usize, g: &dyn Fn(&str) -> f64) -> Vec<Trade> {
    let (f, s, dir, near) = (g("fast") as usize, g("slow") as usize, g("dir") as usize, g("atr"));
    let (a, b, t, at) = (sma(&x.c, f), sma(&x.c, s), sma(&x.c, dir.max(1)), sma(&true_range(x.r), 10));
    let sides: &[f64] = if g("short") == 1.0 { &[1.0, -1.0] } else { &[1.0] };
    swing(x, from.max(f.max(s).max(dir + 10).max(15)), to, false, sides, |i, d| {
        (crossed(&a, &b, i, d) && (dir == 0 || d * (t[i] - t[i - 10]) > 0.0) && (near == 0.0 || d * (x.c[i] - b[i]) < near * at[i])).then_some(None)
    }, |i, d| crossed(&a, &b, i, -d).then_some("averages crossed back · next open"))
}

fn adx_stoch(x: &Ctx, from: usize, to: usize, g: &dyn Fn(&str) -> f64) -> Vec<Trade> {
    let (adx, d) = (dmi(x.r, 10).1, slowd(x, 14));
    let (lvl, into, out) = (g("adx"), g("in"), g("out"));
    let sides: &[f64] = if g("short") == 1.0 { &[1.0, -1.0] } else { &[1.0] };
    swing(x, from.max(20), to, true, sides, |i, s| (adx[i] > lvl && flip(d[i], s) > into).then_some(None),
        |i, s| (flip(d[i], s) < out).then_some("SlowD out of the strong area · close"))
}

fn sample(x: &Ctx, from: usize, to: usize, g: &dyn Fn(&str) -> f64) -> Vec<Trade> {
    let u = |k: &str| g(k) as usize;
    let (len, adx_n, m1, m2, bse) = (u("length"), u("adx_n"), u("ma1"), u("ma2"), u("bse"));
    let adx = dmi(x.r, adx_n).1;
    let (f, s) = (sma(&x.c, m1), sma(&x.c, m2));
    let sd_ = slowd(x, 14);
    let mut out = vec![];
    let mut cur: Option<(Trade, f64)> = None; // trade, stop level
    let mut pending: Option<(f64, &'static str)> = None; // (direction, rule) of a market exit for the next open
    for i in from.max(len + 1)..=to {
        // 1. next-bar market exit generated at the previous close
        if let (Some((d, why)), Some((t, _))) = (pending.take(), cur.as_ref()) {
            if t.dir == d { let (t, _) = cur.take().unwrap(); out.push(close_out(t, i, x.o[i], i - 1, why)); }
        }
        // 2. protective stop (active from the bar after entry)
        if let Some((t, st)) = cur.as_ref() {
            let (d, st) = (t.dir, *st);
            if t.legs[0].i < i {
                let adverse = if d > 0.0 { x.l[i] } else { x.h[i] };
                let px = if d * (x.o[i] - st) <= 0.0 { Some(x.o[i]) } else if d * (adverse - st) <= 0.0 { Some(st) } else { None };
                if let Some(px) = px { let (t, _) = cur.take().unwrap(); out.push(close_out(t, i, px, i, "2 SD stop")); }
            }
        }
        // 3. entries on the close (reverse an opposite position)
        let b = g("sd") * sd(&x.c, i - 1, 10);
        let hh = x.h[i - len..i].iter().copied().fold(f64::MIN, f64::max);
        let lo = x.l[i - len..i].iter().copied().fold(f64::MAX, f64::min);
        let sig = if x.c[i] > hh + b { 1.0 } else if x.c[i] < lo - b { -1.0 } else { 0.0 };
        let held = cur.as_ref().map_or(0.0, |c| c.0.dir);
        if sig != 0.0 && sig != held {
            if let Some((t, _)) = cur.take() { out.push(close_out(t, i, x.c[i], i, "reverse on the opposite entry · close")); }
            cur = Some((trade(sig, i, x.c[i], "close", i), x.c[i] - sig * g("stop_sd") * sd(&x.c, i, 10)));
        }
        // 4. exit conditions at the close -> market order for the next bar (applies to whatever is held then)
        if let Some((t, _)) = cur.as_ref() {
            let d = t.dir;
            let (a, e) = (adx[i], t.legs[0].i);
            let fire = if a > g("adx_hi") {
                (if d > 0.0 { f[i] < s[i] && f[i - 1] >= s[i - 1] } else { f[i] > s[i] && f[i - 1] <= s[i - 1] }).then_some("ADX > 30: 10/35 MA cross · next open")
            } else if a < g("adx_lo") {
                (i - e == bse).then_some("ADX < 20: 10 bars since entry · next open")
            } else if a.is_finite() {
                (if d > 0.0 { sd_[i] > g("slowd_hi") } else { sd_[i] < 100.0 - g("slowd_hi") }).then_some("ADX 20-30: SlowD extreme · next open")
            } else { None };
            if let Some(why) = fire { if i < to { pending = Some((d, why)); } }
        }
    }
    if let Some((t, _)) = cur { let mut t = close_out(t, to, x.c[to], to, "open"); t.open = true; out.push(t); }
    out
}
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let mut out = run_trades(id, x, from, to, p)?;
    crate::books::relabel::apply(&mut out, p, params(id), &[("10-bar close breakout", "{length}-bar close breakout"), ("below the 3-bar low", "below the {exit}-bar low"), ("above the 3-bar high", "above the {exit}-bar high"), ("2 SD stop", "{stop_sd} SD stop"), ("ADX < 20: 10 bars since entry", "ADX < {adx_lo}: {bse} bars since entry")]);
    Some(out)
}

fn run_trades(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let schema = params(id)?;
    if validate(id, p).is_some() || from > to || to >= x.r.len() { return None; }
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    Some(match id {
        "mlhpt_bo10" => bo10(x, from, to, g("entry") as usize, g("exit") as usize, g("exit_close") == 1.0, g("trend") as usize, g("vol")),
        "mlhpt_sample" => sample(x, from, to, &g),
        "mlhpt_day_reversal" => day_reversal(x, from, to, g("filter") / 100.0, g("strong") / 100.0),
        "mlhpt_ma_scale" => ma_scale(x, from, to, g("exit") == 1.0, g("side")),
        "mlhpt_retrace" => retrace(x, from, to, g("swing") as usize, g("ratio") / 100.0, g("stop") / 100.0, g("target")),
        "mlhpt_stoch_retest" => retest(x, from, to, g("tol"), g("level")),
        "mlhpt_stoch_fail" => stoch_fail(x, from, to, g("window") as usize),
        "mlhpt_rsi50_hold" => rsi50(x, from, to, g("trend") as usize, g("band")),
        "mlhpt_flat_div" => flat_div(x, from, to, g("trend") as usize, g("flat_n") as usize, g("flat_atr")),
        "mlhpt_double" => double(x, from, to, g("tol"), g("exit") as usize),
        "mlhpt_ma2" => ma2(x, from, to, &g),
        "mlhpt_adx_stoch" => adx_stoch(x, from, to, &g),
        _ => return None,
    })
}

// ---- 5132 (R4 #1246): Link's reversal-day entry, walked on real 1-minute bars (#240)
#[derive(Clone, Copy)]
struct DrPos { d: f64, ei: usize, ep: f64, stop: f64, at: (u16, crate::intraday_ep::Fill), amb: bool }
#[derive(Clone)]
struct Dr { pos: Option<DrPos>, lo: f64, hi: f64, used: [bool; 2], done: Vec<(DrPos, f64, &'static str, (u16, crate::intraday_ep::Fill))> }
/// The day's fixed levels: yesterday's high, low, close.
#[derive(Clone, Copy)]
struct DrDay { i: usize, h1: f64, l1: f64, c1: f64, f: f64 }

fn dr_walk(s: &mut Dr, segs: &[Seg], day: DrDay) -> Vec<Ev> {
    let mut ev = vec![];
    for g in segs {
        if g.a == g.b { continue; }
        let up = g.up();
        let mut a = g.a;
        loop {
            // an order at lv is reached when the path, moving its way, crosses it (a gap fills at the new price)
            let hit = |lv: f64| if up { a < lv && g.b >= lv } else { a > lv && g.b <= lv };
            let d = if up { 1.0 } else { -1.0 };
            let side = if up { 0 } else { 1 };
            let armed = if up { s.lo < day.l1 } else { s.hi > day.h1 };
            let lv = day.c1 * (1.0 + d * day.f);
            let entry = (armed && !s.used[side] && s.pos.map_or(true, |q| q.d != d) && hit(lv)).then_some(lv);
            let stop = s.pos.filter(|q| q.d != d && hit(q.stop)).map(|q| q.stop);
            // the level met first along the segment; at the same level the reversal closes the position anyway
            let take_entry = match (entry, stop) { (Some(e), Some(t)) => if up { e <= t } else { e >= t }, (Some(_), None) => true, (None, Some(_)) => false, (None, None) => break };
            let lv = if take_entry { lv } else { stop.unwrap() };
            let px = g.fill(lv);
            let at = ep6::at(px);
            if let Some(q) = s.pos.take() {
                s.done.push((q, px, if take_entry { "opposite signal" } else { "stop at the entry day's extreme" }, at));
                ev.push(Ev { k: 2, px, up });
            }
            if take_entry {
                s.used[side] = true;
                s.pos = Some(DrPos { d, ei: day.i, ep: px, stop: if up { s.lo } else { s.hi }, at, amb: false });
                ev.push(Ev { k: 1, px, up });
            }
            a = lv;
        }
        s.lo = s.lo.min(g.b);
        s.hi = s.hi.max(g.b);
    }
    ev
}

/// Hold overnight when the close sits in the top `strong` share of the day's range (long; bottom share short).
fn dr_strong(d: f64, h: f64, l: f64, c: f64, strong: f64) -> bool { strong > 0.0 && (if d > 0.0 { h - c } else { c - l }) <= strong * (h - l) }

fn day_reversal(x: &Ctx, from: usize, to: usize, filter: f64, strong: f64) -> Vec<Trade> {
    use crate::intraday::{day_trade, filled};
    use crate::intraday_ep::Fill;
    let mut out = vec![];
    if x.minutes.is_none() { return out; }
    let trade = |q: DrPos, i: usize, px: f64, why: &str, at: Option<(u16, Fill)>, open: bool| {
        let t = day_trade(q.d, q.ei, q.ep, i, px, why, "stop", open);
        // fill minutes are registered only when the exit was walked on minutes
        let mut t = match at { Some(at) => filled(&x.r[0].ticker, t, q.at, at), None => t };
        if q.amb { t.reason.push_str(super::as51ts::AMB); }
        t
    };
    let mut pos: Option<DrPos> = None;
    for i in from.max(1)..=to {
        let Some(m) = crate::intraday_w2b::day(x, i).filter(|m| !m.is_empty()) else {
            // no minutes: no new entry; a held position keeps its stop (one level, so the daily bar is enough) and its close test
            if let Some(q) = pos {
                if (x.l[i] <= q.stop && q.d > 0.0) || (x.h[i] >= q.stop && q.d < 0.0) {
                    let px = if q.d > 0.0 { x.o[i].min(q.stop) } else { x.o[i].max(q.stop) };
                    out.push(trade(q, i, px, "stop at the entry day's extreme", None, false));
                    pos = None;
                } else if !dr_strong(q.d, x.h[i], x.l[i], x.c[i], strong) {
                    out.push(trade(q, i, x.c[i], "weak close · close", None, false));
                    pos = None;
                }
            }
            continue;
        };
        let open = m[0].o;
        // a held position whose stop the open has passed leaves at the open
        if let Some(q) = pos {
            if (open - q.stop) * q.d <= 0.0 {
                out.push(trade(q, i, open, "stop at the entry day's extreme", Some((m[0].m, Fill::Open)), false));
                pos = None;
            }
        }
        let day = DrDay { i, h1: x.h[i - 1], l1: x.l[i - 1], c1: x.c[i - 1], f: filter };
        let s = Dr { pos, lo: open, hi: open, used: [false; 2], done: vec![] };
        let (amb, mut s) = ep6::walk_minutes(&m, open, s, &|st: &mut Dr, sg: &[Seg]| dr_walk(st, sg, day));
        for (mut q, px, why, at) in std::mem::take(&mut s.done) { q.amb |= amb; out.push(trade(q, i, px, why, Some(at), false)); }
        pos = s.pos;
        if let Some(q) = pos.as_mut() { q.amb |= amb; }
        if let Some(q) = pos {
            let z = m[m.len() - 1];
            if !dr_strong(q.d, s.hi, s.lo, z.c, strong) {
                out.push(trade(q, i, z.c, "weak close · close", Some((z.m, Fill::Close)), false));
                pos = None;
            }
        }
    }
    if let Some(q) = pos { out.push(trade(q, to, x.c[to], "open", None, true)); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn bar(o: f64, h: f64, l: f64, c: f64) -> Row { Row { ticker: "T".into(), date: String::new(), open: o, high: h, low: l, close: c, volume: None } }
    #[test]
    fn bo10_buys_next_open_and_exits_next_open_after_close_below_3_bar_low() {
        let mut r: Vec<Row> = (0..12).map(|_| bar(100., 101., 99., 100.)).collect();
        r.push(bar(100., 103., 100., 102.)); // 12: close 102 > 101 -> buy open 13
        r.push(bar(102.5, 104., 102., 103.)); // 13: entry 102.5
        r.push(bar(103., 104., 102.5, 103.5));
        r.push(bar(103., 103., 99., 99.5)); // 15: close 99.5 < min low(12..14) = 100 -> exit open 16
        r.push(bar(99., 100., 98., 99.));
        let x = Ctx::new(&r, &r, &[]);
        let t = run("mlhpt_bo10", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (13, 102.5, 16, 99.0));
    }
    /// SPY days with one bar a minute; the daily rows are each day's (open, high, low, close).
    fn minute_ctx(days: &[&[(f64, f64, f64, f64)]]) -> Ctx<'static> {
        let date = |k: usize| format!("2020-01-{:02}", 6 + k);
        let rows: Vec<Row> = days.iter().enumerate().map(|(k, d)| Row { ticker: "SPY".into(), date: date(k), open: d[0].0,
            high: d.iter().map(|b| b.1).fold(f64::MIN, f64::max), low: d.iter().map(|b| b.2).fold(f64::MAX, f64::min), close: d[d.len() - 1].3, volume: None }).collect();
        let rows: &'static [Row] = Box::leak(rows.into_boxed_slice());
        let mut x = Ctx::new(rows, rows, &[]);
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("mlhptrev{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
        std::fs::create_dir_all(&dir).unwrap();
        let (mut body, mut idx) = (String::from("Date,Time,Open,High,Low,Close\n"), String::from("Date,offset,bytes\n"));
        for (k, bars) in days.iter().enumerate() {
            let a = body.len();
            for (j, b) in bars.iter().enumerate() { let m = 570 + j; body.push_str(&format!("{},{:02}:{:02},{},{},{},{}\n", date(k), m / 60, m % 60, b.0, b.1, b.2, b.3)); }
            idx.push_str(&format!("{},{a},{}\n", date(k), body.len() - a));
        }
        std::fs::write(dir.join("T.m1idx.csv"), idx).unwrap();
        std::fs::write(dir.join("T.m1.csv"), &body).unwrap();
        x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(dir.to_str().unwrap(), "T").unwrap())));
        x
    }
    #[test]
    fn day_reversal_needs_the_new_low_first_then_stops_or_reverses() {
        let d0: &[_] = &[(100., 101., 99., 100.)];
        // new low under 99, then up through 100.1: bought there, stop 98.5, strong close held
        let d1: &[_] = &[(100., 100.2, 99.9, 100.), (100., 100., 98.5, 98.6), (98.6, 100.5, 98.6, 100.4)];
        let stop: &[_] = &[(99., 99., 98., 98.2)];
        let turn: &[_] = &[(100.4, 100.8, 100.4, 100.6), (100.6, 100.6, 100.0, 100.1)];
        let got = |days: &[&[(f64, f64, f64, f64)]], kv: &[(&str, f64)]| -> Vec<(f64, f64, f64, bool)> {
            let p: Params = kv.iter().map(|&(k, v)| (k.to_string(), v)).collect();
            run("mlhpt_day_reversal", &minute_ctx(days), 1, days.len() - 1, &p).unwrap().iter().map(|t| (t.dir, (t.legs[0].px * 1e4).round() / 1e4, (t.exit_px * 1e4).round() / 1e4, t.open)).collect()
        };
        assert_eq!(got(&[d0, d1, stop], &[]), vec![(1.0, 100.1, 98.5, false)]);
        assert_eq!(got(&[d0, d1], &[("strong", 0.0)]), vec![(1.0, 100.1, 100.4, false)]);
        assert_eq!(got(&[d0, d1, turn], &[]), vec![(1.0, 100.1, 100.2996, false), (-1.0, 100.2996, 100.1, true)]);
        // the same prices without a new low first: nothing
        assert!(got(&[d0, &[(100., 100.5, 99.5, 100.4)]], &[]).is_empty());
    }
    #[test]
    fn bo10_trend_and_volume_filters_block_the_entry() {
        let mut r: Vec<Row> = (0..12).map(|_| bar(100., 101., 99., 100.)).collect();
        for b in &mut r { b.volume = Some(100.); }
        r.push(Row { volume: Some(130.), ..bar(100., 103., 100., 102.) }); // 130 > 1.25 * 106 = 132.5 is false
        r.push(bar(102.5, 104., 102., 103.));
        let x = Ctx::new(&r, &r, &[]);
        let n = |k: &str, v: f64| run("mlhpt_bo10", &x, 0, 13, &Params::from([(k.into(), v)])).unwrap().len();
        assert_eq!((n("vol", 0.0), n("vol", 1.0), n("vol", 1.25), n("trend", 10.0)), (1, 1, 0, 1));
    }
    #[test]
    fn daily_cards_of_1237_trade_one_position_at_a_time() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        for id in &REVIEWED[2..] {
            let t = run(id, &x, 0, r.len() - 1, &Params::new()).unwrap();
            assert!(t.windows(2).all(|w| w[1].legs[0].i >= w[0].exit_i), "{id}");
            assert!(t.iter().all(|t| t.legs[0].i <= t.exit_i), "{id}");
        }
    }
}

// Instrument admission: Link 2026-10-24 block, moved from instrument_policy.rs on 31 Oct 2026 (lane ST).
// Admission only for the module REVIEWED lists (authors/link/admission/SOURCE-CONTRACT.md); kept in one block to merge.
// Runs on actual indices, ETFs and stocks, US and India (index_etf_or_stock, nifty50 basket, declared application).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| matches!(def.book,"mlhpt") && (crate::books::mlhpt::reviewed(def.id)),
    label: "Marcel Link gives these systems for futures and stocks without a named market or test results; runs on indices, ETFs and stocks, US and India, are a declared application, not the author's test.",
    basis: "Marcel Link, High Probability Trading (2003): 10-bar close breakout with the 3-bar-low exit (p.173); the sample system's TradeStation code with ADX-switched exits and a 2 standard deviation stop (p.263-264). Reviewed in authors/link/admission/SOURCE-CONTRACT.md with independent chronological ledgers; no costs.",
};
