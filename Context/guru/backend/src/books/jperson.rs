//! John L. Person - pivot-point books. Book ids:
//!   `jpcppt` Candlestick and Pivot Point Trading Triggers (Wiley 2007; printed page = pdf page - 16): the three-period
//!            pivot-point moving average close rule (p.167-168) and the pivot / pivot-average crossover, COMAS (p.168-174).
//!   `jpfxc`  Forex Conquered (Wiley 2007): the same two rules (p.94-95); 15-minute forex pivot systems (Ch.8, held).
//!   `jpcgt`  A Complete Guide to Technical Trading Tactics (Wiley 2004): P3T, Friday 10:30, MA-cross test, two candle plans (R4 #1232).
//! Reading: claude-continuation-20261020/authors/person/agents/. The Commodity Trader's Almanac (with Hirsch) is `hcta`.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const REVIEWED: &[&str] = &["jpcppt_ppma_close", "jpcppt_comas", "jpcppt_condition_change", "jpcppt_stoch_hook", "jpcppt_stoch_div", "jpcppt_three_up", "jpcppt_ppma_3_5", "jpcppt_pivot_fade", "jpcppt_pivot_break", "jpcppt_pivot_retest", "jpcppt_day_pivot", "jpcppt_jackhammer", "jpcppt_hcd", "jpcppt_cot", "jpcppt_line_hold", "jpcppt_channel_fail", "jpcppt_gap_band", "jpfxc_equal_opposite", "jpfxc_line_div", "jpfxc_fib_reject", "jpcgt_p3t", "jpcgt_fri1030", "jpcgt_ma_test", "jpcgt_star_engulf", "jpcgt_pillar"];
/// R4 #1232: the three daily rules of the Complete Guide (the two minute rules are admitted by the intraday block).
pub const ADMISSION_CGT: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |d| d.book == "jpcgt" && reviewed(d.id) && !crate::intraday_ep::K6_SPY.contains(&d.id),
    label: "John L. Person shows these set-ups on futures charts; a run on any other instrument is a declared application",
    basis: "John L. Person, A Complete Guide to Technical Trading Tactics (2004) p.74-78 and p.159-164 (PDF pages), page text read; lane K6, R4 #1232",
};
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

macro_rules! note { ($s:expr) => { concat!($s, " [Declared conventions, not from the book; each card also lists its own honest count of unstated choices above] A run starts flat and the first cross opens the first trade; history before the window builds the averages; an open trade is marked at the window's last close; one unit, no commissions. Index, ETF and stock runs (US and India) on daily bars are a declared application: the book shows forex, futures and stocks on 5-minute to daily charts. Cash-index shorts are hypothetical.") }; }

pub fn catalogue() -> Vec<StrategyDef> {
    use Status::*;
    let live = |id, name, group, book, rules, notes| StrategyDef { id, name, group, session: 0, dir: "Long/Short", status: Live, needs_volume: false,
        needs_vix: false, needs_series: &[], book, rules, notes, claim: None };
    let held = |id, name, group, book, st, rules| StrategyDef { id, name, group, session: 0, dir: "Long/Short", status: st, needs_volume: false,
        needs_vix: false, needs_series: &[], book, rules, notes: "Held after the 2026-10-24 reading (authors/person/agents).", claim: None };
    vec![
        live("jpcppt_ppma_close", "Close above / below the three-period pivot-point average: long or short, stop and reverse", "Ch.6 · Pivot point moving average (p.161-168)", "jpcppt",
            &["F|\"the pivot point calculation provides the mean (average) for the session's trading range, or high, low, and close: (H + L + C)/3\"; \"Market Direction = (Pivot + Pivot + Pivot)/3 ... a three-period pivot point moving average\" (p.161-162)",
              "E|\"Closing Price > M/A = Go long or exit shorts\"; \"Closing Price < M/A = Go short or exit longs\" (p.167)",
              "X|\"there is no need to wait for the value of the moving average to start rising or falling ... A close above the moving average will trigger a long position, and a close below the moving average will trigger a short position\" (p.167-168; same text in Forex Conquered p.94-95)"],
            note!("The average is the simple 3-day mean of the daily pivot (H+L+C)/3 including today's bar, as plotted on the book's charts; p.prior = 1 uses the three previous days instead. Signals and fills at the close. A close equal to the average keeps the position. The p.167 bullets also ask for a close above the prior bar's high, a 'flat or higher-sloping' average and a stop 'below the lowest low point'; those soft conditions are not applied (the book's own summary and p.168 say a close beyond the average triggers). [Unstated choices, honest count 5 (R4 #400/#408)] (1) the average includes today's bar (p.prior = 1 excludes it); (2) fills at the close; (3) a close equal to the average keeps the position; (4) the soft p.167 conditions are not applied; (5) the first cross opens the first trade. Options, all off by default: p.confirm = a close counts only when it is also over the prior high (under the prior low) (PDF p.183).")),
        live("jpcppt_comas", "COMAS: the daily pivot point crossing its three-period average, stop and reverse", "Ch.6 · Conditional Optimized Moving Average System (p.168-174)", "jpcppt",
            &["F|\"the one-period pivot point with the three-period moving average of the pivot point\" (p.169)",
              "E|\"as the pivot point crosses above the three-period moving averages, it alerts us that the internal market condition is changing to bullish\" (p.169); \"triggered a sell signal when the pivot point crossed beneath the three-period moving average\" (p.173)",
              "X|\"A crossover provides both the entry and the exit signals\" (p.168); \"When a crossover occurs, traders should liquidate the entire position\" (p.171)"],
            note!("Pivot = (H+L+C)/3 of each day; the average is the simple 3-day mean of the pivot including today. Signals and fills at the close; equal values are no cross. The book's further 'set of rules or conditions' (closes above both averages, higher highs, candle patterns, pivot support targets) is not stated as a rule and is not applied; the half-position exit when the averages separate 'too far' is not run. [Unstated choices, honest count 6 (R4 #400/#408)] (1) the pivot average is the simple 3-day mean including today; (2) signals and fills at the close; (3) equal values are no cross; (4) the first cross opens the first trade; (5) an open trade is marked at the window's last close; (6) the soft rules of the book are not applied. Options, all off by default: p.closes = the 2-day average of closes against the 5-day average of the pivot (PDF p.185); p.april = no position in April (PDF p.311, 317).")),
        live("jpcppt_condition_change", "Change of conditions: higher high and low, close above the open and above the prior high turns long; mirrored", "Ch.2 · Trend conditions (p.83-84)", "jpcppt",
            &["E|\"higher highs, higher lows, higher closes than opens, and, once again, the most important feature of all, higher closes than a prior period's high\" (p.84)",
              "X|No exit is printed: the position is held until the mirrored change (stop and reverse)"],
            "[Unstated choices, 2] (1) One bar with all four features is enough (option n). (2) Signals and fills at the close. Daily bars are a declared application. Options, all off by default: p.exit = 1 out at the first lower closing low (higher closing high), 2 when that bar and the one before both close under (over) their opens (PDF p.97-99)."),
        live("jpcppt_stoch_hook", "Stochastic hook: %K crosses %D beyond 20 / 80 and both lines close back inside", "Ch.3 · Stochastics (p.95-96)", "jpcppt",
            &["F|%K over 14 periods, %D its 3-period average (p.95)",
              "E|\"When the readings are below 20, percent, once %K crosses above %D, and once both lines close back up above the 20 percent level, then a 'hook' buy signal is generated\"; the sell mirrors at 80 (p.96)",
              "X|No exit is printed: the position is held until the opposite hook"],
            "[Unstated choices, 3] (1) Both lines are beyond the level before the cross; the signal lapses if %K falls back across %D first. (2) Exit at the opposite hook. (3) Fill at the close. Daily bars are a declared application. Options, all off by default: p.hold = also out after N bars (4 or 8, PDF p.297); p.confirm = a hook counts only with a close over the prior high (under the prior low) on the same bar (PDF p.325-326)."),
        live("jpcppt_stoch_div", "Stochastic divergence: higher price peak with a lower %D, sell the first lower closing low; buy mirrored", "Ch.3 · Stochastics patterns (p.100-102)", "jpcppt",
            &["E|\"The first peak in prices should correspond with a peak in the %K and %D reading above the 80 percent level\"; a significantly higher second price peak with a lower stochastic peak (p.101-102)",
              "E|\"Enter on the close of the first lower closing low or the next open.\" (p.102)",
              "X|\"The protective stop should initially be placed above the high of the secondary high.\" (p.102)"],
            "A lower closing low is a close below the prior bar's low (the p.102 example). [Unstated choices, 4] (1) The first peak is a swing with 3 bars on each side; the second is the highest high since. (2) 'Significantly higher' = any higher (option sig, % higher). (3) The stochastic peaks are compared on %D. (4) Exit at the stop or the opposite signal. Daily bars are a declared application."),
        live("jpcppt_three_up", "Three up candles after five down ones, the low at the pivot support", "Ch.11 · Back-testing ideas (p.280)", "jpcppt",
            &["E|\"a sequence of three positive values after a succession of, say, five negative (-) values, and if the low of a given candle is within two ticks, or 5 percent of, the average daily range on a 10-day average, then a buy signal is triggered\" (p.280)",
              "X|\"an average holding period of, say, seven or eight periods or until the market forms a lower close than open ... and if that time period closes below the prior time period's low\" (p.280)"],
            "[Unstated choices, 3] (1) The level is the daily pivot first support S-1 (from the prior bar). (2) The 'given candle' is the third up candle. (3) Buy at its close. Long only, as printed. Daily bars are a declared application."),
        live("jpcppt_ppma_3_5", "Three-period pivot average crossing the five-period one at the first pivot support / resistance", "Ch.11 · Back-testing ideas (p.280)", "jpcppt",
            &["E|\"After a series of lower closing lows, once the three-period moving average crosses above the five-period moving average and if the market was within five points above or below a pivot point first support level (S-1) target number, then a buy signal would be generated.\" (p.280)",
              "E|The sell mirrors at R-1 (p.280)",
              "X|No exit is printed: our reading is the opposite cross of the two averages"],
            "[Unstated choices, 4] (1) A series = 3 lower closes in a row since the last cross (higher for the sale). (2) Five points scaled by price = 0.4% (about five S&P points at the book's time). (3) 'The market' = the close of the cross bar. (4) Exit at the opposite cross. p.stoch = 1 adds the printed filter: the latest stochastic hook (14, 3; 20 / 80) points the same way. Daily bars are a declared application."),
        live("jpcppt_pivot_fade", "Buy the daily pivot support, sell and go short at the resistance, day trade", "Ch.5-6 · Pivot points (p.182)", "jpcppt",
            &["E|\"One popular application of the pivot point concept is to go long or cover any short positions at either of the two support levels or to go short or sell at the projected resistance levels.\" (PDF p.198)",
              "F|\"PP = (H + L + C) divided by 3 ... R-1 = (PP × 2) – L ... R-2 = PP + H – L ... S-1 = (PP × 2) – H ... S-2 = PP – H + L\" (PDF p.198)",
              "X|\"go long or cover\" at the support, \"go short or sell\" at the resistance (PDF p.198): the position reverses at the other level; what is open ends with the session. No stop is printed."],
            "[Readings, not from the book; 3 choices] (1) Level: S-1 and R-1 (p.level = 2: S-2 and R-2). (2) Resting orders from the open; a session that opens beyond a level fills at the open. (3) The position reverses at the other level and what is open ends with the session (a day trade). No stop is printed. Options, all off by default: p.level = 3 uses R-3 = H + 2(P - L) and S-3 = L - 2(H - P) (PDF p.141; the author says they do not use them)."),
        live("jpcppt_pivot_break", "Break of the first pivot support or resistance, profit at the second, day trade", "Ch.6 · Pivot points (p.182-183)", "jpcppt",
            &["E|\"Another technique is to trade the breakout of the first support or resistance levels.\" (PDF p.198)",
              "X|\"If prices do break through the S-1 or R-1 level, traders have a new target at the R-2 or S-2 level to take profits.\" (PDF p.198-199)"],
            "[Readings, not from the book; 3 choices] (1) A break is a touch: a stop order at S-1 / R-1, filled at the open when the session opens beyond it; none when the open is already past S-2 / R-2. (2) One trade per side per day, one position at a time. (3) A target not reached ends with the session (a day trade). No stop is printed."),
        live("jpcppt_pivot_retest", "Gap above the pivot in an up-trend: buy the pullback to the pivot (short mirrored), day trade", "Ch.5 · Predicting highs and lows (p.132)", "jpcppt",
            &["E|\"In an up-trending market, if the market gaps higher above the pivot point, then a retracement back to the pivot will attract buyers.\" (PDF p.148)",
              "F|\"in a bearish market, the highs should be lower and the lows should be lower than those of the preceding time frame\" (PDF p.148)",
              "X|No exit and no stop are printed: our reading is the close of the session"],
            "[Readings, not from the book; 4 choices] (1) Up-trend: yesterday's high and low both above the day before's (bearish mirrored). (2) Gap: the session opens above yesterday's close and above the pivot. (3) A resting limit at the pivot, first touch. (4) Held to the close. No stop is printed."),
        live("jpcppt_day_pivot", "Bullish pivot day: buy near S-1 after the averages cross and a higher closing high, exit at R-2", "Ch.5 · Pivot points (p.137-139)", "jpcppt",
            &["E|\"The trigger to go long was after the crossover of the moving average one candle after 11:30, as prices established a higher closing high.\" (PDF p.154)",
              "F|\"If there is a bullish bias, then S-1 up to R-2 will be the potential range. Therefore, we are looking to take buy signals at support\" (PDF p.155)",
              "X|\"The exit was triggered on the first lower closing low and was confirmed by a close back under the moving averages.\"; \"as a day trader, your time is your exit point\" (PDF p.155)"],
            "[Readings, not from the book; 4 choices] (1) Bias: yesterday's pivot above the 3-day average of the pivot (below = bearish: sell near R-1, target S-2). (2) Near: within 0.1% of S-1, reached earlier in the session (p.near). (3) 15-minute bars. (4) Averages: the bar's pivot crossing its 3-bar average (Ch.6); the signal is the first such bar that also closes above the prior bar's high. Options, all off by default: p.open = buy only when the session opens above the pivot, sell only when below (PDF p.142)."),
        live("jpcppt_jackhammer", "Jackhammer: an afternoon hammer under the morning low that closes back at it, day trade", "Ch.8 · Setups and triggers (p.246-250)", "jpcppt",
            &["E|\"The hammer formed is a secondary low with the close at or near the primary low's low.\" ... \"Buy on the close of the hammer or the next time periods' open; initial risk is a regular stop below the hammer's low.\" (PDF p.263)",
              "F|\"The lower part, or the shadow, should be at least twice the length of the real body.\" \"It should have little or no upper shadow\" (PDF p.210)",
              "X|\"Place hard stop below the low of the hammer candle.\" (PDF p.266); the exit on the first lower closing low (PDF p.264)"],
            "[Readings, not from the book; 4 choices] (1) Primary low: the lowest low before midday (12:00 New York, 12:15 India). (2) At or near: the close within 0.1% of it or above it inside the morning range (p.near). (3) Little upper shadow: at most a tenth of the bar's range. (4) 5-minute bars, as the figures; one trade a day, at the hammer's close. Left out: the page also says the market \"consolidates or trades sideways for a bit\" between the primary low and the sell-off; it gives no measure, so that condition is not tested."),
        live("jpcppt_hcd", "High close doji / low close doji at the daily pivot support or resistance", "Ch.8 · High close doji, low close doji (p.216, 230)", "jpcppt",
            &["E|\"Buy on the close or on the next open after a new closing high is made from the previous doji candle high, especially when the market is against a key pivot point support target number.\" (PDF p.232)",
              "E|\"Sell on the close or the next time period's open once a new closing low is made from the previous time period's doji's low\" (PDF p.246)",
              "X|\"Place stops below the lowest low point of the doji. Stops should be initially placed as a stop-close-only\"; \"Sell or exit ... a candle that makes a lower closing low near a key pivot point resistance number.\" (PDF p.232)",
              "X|Short side: stop-close-only above the doji's high; \"Buy or exit on the open of the first candle after the previous candle makes a higher closing high\" (PDF p.246)"],
            "[Readings, not from the book; 4 choices] (1) Doji: body at most 10% of the bar's range (p.body). (2) Near: the doji's low (high) within 5% of the 10-day average range of S-1 (R-1) of that bar, the measure printed for another set-up (p.280; p.near). (3) Extended trend: the doji's close under (over) the close 10 days earlier. (4) The doji stays valid 5 bars (p.valid). A lower closing low is a close under the prior bar's low, a higher closing high a close over the prior bar's high. One position at a time. Not tested: the page also asks that 'the market condition is oversold' (PDF p.232; 'overbought' for the short, p.246) and gives no measure. Its stochastic or MACD convergence filter is optional and not used. Daily bars are a declared application. Options, all off by default: p.trail = a regular stop one tick beyond the low of the last higher-closing-high bar (1) or the lowest low of the last N bars (2, 10), mirrored (p.279-280); p.buffer = the stop-close-only level moved this % of the 10-day average range beyond the doji (p.277-278, PDF 250-254); p.take = target this % of that range from the entry (60, 100), p.take_half = only half is closed there (p.281); p.reverse = the opposite signal closes and reverses (p.255-256). Regular stops and targets start the bar after the entry; the stop is taken first when a bar reaches both."),
        StrategyDef { needs_series: COT_SERIES, dir: "Long", ..live("jpcppt_cot", "COT: large speculators and commercials on one side, small traders two to one on the other", "Ch.2 · Commitments of Traders (p.72)", "jpcppt",
            &["E|\"If non-commercials are net long, commercials are net long, and the nonreportable positions category is net short by at least a two-to-one margin, look at buying opportunities.\" (PDF p.88)",
              "E|\"If non-commercials are net short, commercials are net short, and the nonreportable positions category is net long by at least a two-to-one margin, look at buying opportunities.\" (PDF p.88, as printed: also a buy)",
              "X|No exit is printed: our reading is the first close at which neither condition holds"],
            "[Readings, not from the book; 3 choices] (1) No trend or timing filter is added (the page leaves both to the trader). (2) Bought at the close of the first day the released report qualifies. (3) Sold when neither condition holds. p.mirror = 1 sells short on the second condition, which the page prints as a buy. The third guideline (small traders 'neutral') gives no measure and is left out. S&P 500 futures positions, run on SPY.") },
        live("jpcppt_line_hold", "Buy the held trend line from the lowest low, sell the line from the highest high", "Ch.2 · Trend lines (p.82-84)", "jpcppt",
            &["E|\"you start with the lowest low point and then draw the line up until the next corrective low point\" (PDF p.98)",
              "E|\"As the market kept bouncing near that support line ... it advanced higher\"; a line from the peak to the next lower high means \"you want to focus on selling opportunities\" (PDF p.98)",
              "X|No exit is printed: our reading is a close through the line, or the opposite signal"],
            "[Readings, not from the book; 4 choices] (1) Corrective low (high): 3 bars on each side (p.k). (2) The lowest low (highest high) of the last 120 bars (p.window). (3) Bounce: the low comes down to within 0.5% of the line (or through it) and the close is above it, no close through it since the corrective point (p.near). (4) Exit: a close through the line of the entry, or the opposite signal."),
        StrategyDef { dir: "Short", ..live("jpcppt_channel_fail", "Failed consolidation: after a rise, closes that stay below a sideways channel turn short", "Ch.2 · Conditional change (p.86)", "jpcppt",
            &["E|\"once the market traded below the consolidation sideways channel support—more specifically, closed below that level and remained below the channel support level—you had sufficient evidence to identify that the market's bullish condition had changed.\" (PDF p.102)",
              "X|No exit is printed: our reading is a close back above the channel support"],
            "[Readings, not from the book; 4 choices] (1) Channel: 10 bars whose whole range is at most 4 average daily ranges of the 10 bars before (p.len, p.width). (2) A rise: the close before the channel above the close 20 bars earlier. (3) 'Remained below': 2 closes in a row (p.stay). (4) Exit: a close back above the support. The figure is a 5-minute chart; daily bars are a declared application.") },
        live("jpcppt_gap_band", "Gap band: price too far from its moving average, trade back to it", "Ch.2 · Moving averages (p.88-90)", "jpcppt",
            &["E|\"when the prices gap too far away from the moving averages or bands and give a trader an opportunity\" to trade the return (PDF p.105)",
              "X|the price returns \"back toward the moving averages for a short-term price swing\" (PDF p.105); no stop is printed"],
            "[Readings, not from the book; 3 choices] (1) Average: 20-bar simple (10 and 20 are named; p.n). (2) Too far: the close 2 average daily ranges (10 days) from it; the author asks 'at what distance' and gives none (p.dist). (3) Bought or sold at that close, closed at the first close back at the average."),
        held("jpcppt_ideas", "Back-testing ideas: three up candles after five down, 3/5-period pivot-average cross near S-1/R-1", "Ch.11 (p.279-290)", "jpcppt",
            NotTestable("offered as ideas to program ('you can program your own system'), with 'say' parameters and no fixed exit"), &["E|Ideas only"]),
        live("jpfxc_equal_opposite", "Equal-and-opposite candles at a weekly pivot level", "Ch.3 · Equal-and-opposite (printed p.119-121)", "jpfxc",
            &["E|\"We would buy on the close of the second candle's time period or the immediate opening of the next time frame\", when the pair forms \"near an important pivot point support level\" (p.119)",
              "X|\"Place a stop at least 10 PIPs ... beneath the lowest low point\" (p.119); \"look to exit if the market gives you a windfall profit that is equal to or exceeds the normal daily range\" (p.120)"],
            "Buy: a down candle, then an up candle of equal body, the pair's low near weekly S1, S2 or S3; sell mirrored at R1-R3. Target = entry plus the average daily range. The book shows 60-minute currency charts; daily bars are a declared adaptation (R4 #1233). Unstated choices, 4: (1) equal = the smaller body is at least 90% of the larger; (2) near = within 0.25 average ranges of the level; (3) average daily range = the 10 days before the pair's second bar; (4) pivots from the prior calendar week. Stop and target on one bar: the stop counts. A pip is 0.0001 on currency futures (0.000001 on the yen), one tick on other futures, 0.01 on stocks."),
        live("jpfxc_line_div", "Trend-line break after a stochastic divergence", "Ch.5 · Trend lines with stochastics (printed p.163-166)", "jpfxc",
            &["E|\"I want to see confirmation of a price change with two consecutive closes below a support line\" after a bearish stochastic divergence (p.164-165); \"you would sell at the market\" (p.166)",
              "E|\"the %K and the %D components of the stochastics have met our criteria, as they have now crossed and closed back below the 80 percent level\" (p.166)",
              "X|\"Place a hard stop above the high formed by the shooting star candle\"; or a time exit \"within two to three time periods\" (p.166)"],
            "Sell: a higher swing high with a lower fast stochastic (14; divergence read on its 3-day %D), %K and %D both above 80 at some bar since the first peak and both closed back below 80, then two closes below the line through the last two rising swing lows, the second lower than the first; buy mirrored. Daily bars are a declared adaptation (R4 #1233). Unstated choices, 4: (1) a swing needs 3 bars on each side; (2) the line runs through the last two confirmed swing lows; (3) of the printed stops the hard stop (1 tick beyond the divergence peak) is the default (option: exit after N bars); (4) otherwise the trade is held until the opposite signal."),
        live("jpfxc_fib_reject", "Rejection at the 38% retracement", "Ch.6 · Fibonacci (printed p.174-175)", "jpfxc",
            &["E|\"a sell signal as the market closes below a prior low and below the moving averages. It was the rejection of the Fibonacci 38 percent resistance\" (p.174)",
              "X|\"you should use an initial stop-close-only above the high at point C\" (p.174); Fibonacci projections as targets (p.172)"],
            "Sell: swing high A, swing low B, a rally whose high C retraces about 38.2% of A-B, then a close below the prior bar's low and below the pivot average, with the close still on C's side of B; buy mirrored. Daily bars are a declared adaptation (R4 #1233). Unstated choices, 4: (1) a swing (A, B) needs 3 bars on each side; (2) about 38.2% = within 5 points of it; (3) the average is the book's 3-day pivot-point average; (4) target = the 100% projection of A-B from C."),
        held("jpfxc_pivot_stoch", "15-minute forex pivot systems: stochastics or MACD signal within 10 pips of R1-R3 / S1-S3, 100-pip stop, 40-pip target", "Forex Conquered Ch.8 (p.199-216)", "jpfxc",
            NeedsData("re-checked under R4 #471, #486-#495 (K1, 17 Dec 2026): the system runs on 15-minute euro FX bars over a 24-hour day from the 5:05 P.M. (EST) open, with pivots calculated at the 5 P.M. (EST) Bank of New York settlement, pip stops and targets (100-pip stop, 40-pip target, signals within 10 pips of R1-R3 / S1-S3); spot EURUSD 1-minute bars are held but no FX run has been started, and the only euro futures bars held (&6E, &6E_CCB) are daily, so the printed timeframe and pivot time cannot be run, and a daily or index-minute substitute would change the rule itself"), &["E|Sell when %K/%D cross back below 72 within 10 pips of R1-R3 (code p.206-208)"]),
        held("jpfxc_defcon3", "Defcon III multidimensional system", "Forex Conquered Ch.8 (p.216-220)", "jpfxc",
            NotTestable("proprietary Genesis library; rules not disclosed"), &["E|Proprietary"]),
        held("jpcgt_tactics", "Scale trading and pyramiding", "Complete Guide Ch.12", "jpcgt",
            NotTestable("what is left of the tactics chapters: scale trading and pyramiding, position management with no printed entry; P3T, the Friday 10:30 rule, the moving-average cross test and the candle plans have their own cards"), &["E|Judgement"]),
        live("jpcgt_p3t", "P3T: candle reversal at the first test of the daily pivot support or resistance, day trade", "Ch.6-7 · Pivot point analysis (p.103-112, 144-149)", "jpcgt",
            &["E|\"by watching the hourly closing time period to see if a bullish candle pattern appears at an important level of support or a bearish candle pattern at an area of resistance\" (PDF p.147); \"Enter an order to buy at the next time frame's open with a stop below the established low\" (p.144)",
              "F|\"I usually will only take a trade based off the first test of the S1 or R1 pivot number\" (p.125)",
              "X|\"with a stop below the established low\" (p.144); the target at R1 (S1) and the exit at the close are our readings"],
            "[Readings, not from the book; 4 choices] (1) Patterns: bullish engulfing, harami (black candle, smaller body inside), tweezers (two lows within 0.02%, black then white), morning star; mirrors at R1. (2) The test: a 60-minute bar reaching S1 within 0.1%; the pattern completes on that bar or the next. (3) Exit at R1 (S1 for shorts), else at the close. (4) Stop 1 cent beyond the low of the pattern. Levels from yesterday's daily high, low, close. One position at a time. Options: 15-minute bars, weekly levels, a stochastic confirmation (all printed). SPY 1-minute bars; the stop is taken first when one minute reaches stop and target. The book shows S&P, Dow and bond futures."),
        live("jpcgt_fri1030", "Friday 10:30 rule: trade the 10:30-to-noon direction from noon into the close", "Ch.12 · Other tactics (p.234-235)", "jpcgt",
            &["E|\"The trend from 10:30 a.m. until 12 noon will be the trend going into the close of business on Fridays.\" (PDF p.234)",
              "X|the position is held \"into the close of business on Fridays\" (PDF p.234)"],
            "[Readings, not from the book; 3 choices] (1) Trend = the sign of the price change over the window. (2) Times are Central, as the book states its times (p.110): 11:30 to 13:00 New York, entry at 13:00, exit at the close. (3) No stop (none printed). SPY 1-minute bars; the book shows S&P 500 futures."),
        live("jpcgt_ma_test", "Test of the moving-average cross: sell (buy) the first return to the price of a dead (golden) cross", "Ch.8 · Moving averages (p.159-164)", "jpcgt",
            &["E|\"a market does not rally to test the old highs but, instead, goes up to test the point of the moving average crossover\" (PDF p.159); \"sell near $31, using $31.49 as a stop\" (p.161)",
              "X|\"move stops down to the level above the 3-day moving average ... get out of half of your positions as the market touched the 18-day moving average\" (p.161)"],
            "[Readings, not from the book; 4 choices] (1) The 9-day average crossing the 18-day (options: 3/9, 3/18). The cross price is where the two plotted lines meet. (2) It stays good for 60 trading days or until the next cross. (3) First stop 1 cent beyond the highest high (lowest low) of the 9 days ending on the cross day, or beyond the cross price if that is further. (4) Order at the cross price once the market has closed away from it (option: enter at that day's close). The stop follows the 3-day average; half comes off at the 18-day average when that is beyond the entry. Option: only where the cross price is within 0.5% of the weekly pivot R1 (S1)."),
        live("jpcgt_star_engulf", "Candle top: shooting star, bearish engulfing retest, sell below the engulfing candle", "Ch.4 · Candle charts (p.74-75)", "jpcgt",
            &["E|\"the retest of the high that forms a secondary bearish pattern, a bearish engulfing candle\" (PDF p.74); \"sell below the low of the bearish engulfing candle\" (p.75)",
              "X|\"place a stop above the high of the shooting star candle and then trail the stop lower according to your comfort level\" (p.75)"],
            "[Readings, not from the book; 3 choices] (1) Candles: star body above the prior white body, upper shadow at least twice the body, lower shadow no longer than the body, prior close above the close 10 days earlier; engulfing candle black over white (p.70), its high inside the star's upper shadow. (2) The stop trails the highest high of the last 3 days. (3) At most 10 days from star to engulfing candle and from there to the fill. The mirror (hammer, bullish engulfing) is not printed: option, off."),
        live("jpcgt_pillar", "Pillar of strength: buy the pull-back to the middle of a candle that engulfs earlier ones", "Ch.4 · Candle charts (p.76-78)", "jpcgt",
            &["F|\"it takes only one candle to reverse the price action from the three previous periods\" (PDF p.76)",
              "E|\"the midpoint of the candle is a target for the first support level. The opening should always be considered the second level of support\" (p.77)",
              "X|No exit is printed; our reading: stop beyond the open of the pillar candle, target its high (low)"],
            "[Readings, not from the book; 4 choices] (1) A white candle whose body covers the bodies of the 3 candles before it (black candle for the mirror, the 'pillar of weakness'). (2) The limit order at the middle of its body stands 10 days. (3) Stop 1 cent beyond its open. (4) Target its high (low); no exit is printed. The stop is taken first when one day reaches both; no target on the entry day."),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "jpcppt_ppma_close" => ("jpcppt_ppma_close", "Person pivot-average close", "3-day pivot average"),
        "jpcppt_comas" => ("jpcppt_comas", "Person COMAS crossover", "pivot / 3-day pivot average"),
        "jpcppt_condition_change" => ("jpcppt_condition_change", "Person change of conditions", "higher high and low, close above prior high"),
        "jpcppt_stoch_hook" => ("jpcppt_stoch_hook", "Person stochastic hook", "%K/%D cross and close back inside 20/80"),
        "jpcppt_stoch_div" => ("jpcppt_stoch_div", "Person stochastic divergence", "higher peak, lower %D"),
        "jpcppt_three_up" => ("jpcppt_three_up", "Person three up after five down", "low at daily S1"),
        "jpcppt_ppma_3_5" => ("jpcppt_ppma_3_5", "Person 3/5 pivot-average cross", "cross near S1 / R1"),
        "jpcppt_pivot_fade" => ("jpcppt_pivot_fade", "Person pivot fade", "buy S1, sell R1, SPY / NIFTY minutes"),
        "jpcppt_pivot_break" => ("jpcppt_pivot_break", "Person pivot breakout", "S1/R1 break to S2/R2"),
        "jpcppt_pivot_retest" => ("jpcppt_pivot_retest", "Person pivot retest", "gap then pullback to the pivot"),
        "jpcppt_day_pivot" => ("jpcppt_day_pivot", "Person pivot day", "buy near S1 on a bullish day"),
        "jpcppt_jackhammer" => ("jpcppt_jackhammer", "Person jackhammer", "afternoon hammer under the morning low"),
        "jpcppt_hcd" => ("jpcppt_hcd", "Person high / low close doji", "doji at daily S1 / R1"),
        "jpcppt_cot" => ("jpcppt_cot", "Person COT alignment", "specs and commercials one side, small traders 2:1"),
        "jpcppt_line_hold" => ("jpcppt_line_hold", "Person trend-line bounce", "line from the lowest low"),
        "jpcppt_channel_fail" => ("jpcppt_channel_fail", "Person failed consolidation", "closes stay below the channel"),
        "jpcppt_gap_band" => ("jpcppt_gap_band", "Person gap band", "far from the 20-bar average"),
        "jpfxc_equal_opposite" => ("jpfxc_equal_opposite", "Person equal-and-opposite candles", "weekly pivot levels"),
        "jpfxc_line_div" => ("jpfxc_line_div", "Person trend-line break after divergence", "stochastic divergence"),
        "jpfxc_fib_reject" => ("jpfxc_fib_reject", "Person 38% rejection", "Fibonacci retracement"),
        "jpcgt_p3t" => ("jpcgt_p3t", "Person P3T", "candle reversal at daily S1 / R1, SPY minutes"),
        "jpcgt_fri1030" => ("jpcgt_fri1030", "Person Friday 10:30 rule", "noon to close, SPY minutes"),
        "jpcgt_ma_test" => ("jpcgt_ma_test", "Person MA-cross test", "9/18 cross price, 3-day trail"),
        "jpcgt_star_engulf" => ("jpcgt_star_engulf", "Person star and engulfing top", "sell below the engulfing low"),
        "jpcgt_pillar" => ("jpcgt_pillar", "Person pillar of strength", "body engulfs 3, buy the middle"),
        _ if id.starts_with("jpcppt_") || id.starts_with("jpfxc_") || id.starts_with("jpcgt_") => ("jp_nt", "Person (held)", "-"),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(match id {
        "jpcppt_ppma_close" => vec![p("n", "Pivot average days (book: 3)", 3., 2., 50., 1.), p("prior", "Average of the previous days only (0 = includes today, book chart)", 0., 0., 1., 1.), p("confirm", "1 = the close must also pass the prior high / low", 0., 0., 1., 1.)],
        "jpcppt_comas" => vec![p("n", "Pivot average days (book: 3)", 3., 2., 50., 1.), p("prior", "Average of the previous days only (0 = includes today, book chart)", 0., 0., 1., 1.), p("closes", "1 = 2-day close average against 5-day pivot average", 0., 0., 1., 1.), p("april", "1 = no position in April", 0., 0., 1., 1.)],
        "jpcppt_condition_change" => vec![p("n", "Bars in a row that must show the change", 1., 1., 5., 1.), p("exit", "Extra exit: 1 = lower closing low, 2 = also two closes under the open", 0., 0., 2., 1.)],
        "jpcppt_stoch_hook" => vec![p("hold", "Also out after N bars (0 = off)", 0., 0., 20., 1.), p("confirm", "1 = close past the prior high / low too", 0., 0., 1., 1.)],
        "jpcppt_stoch_div" => vec![p("k", "First peak: bars on each side", 3., 1., 10., 1.), p("sig", "Second peak at least this % higher", 0., 0., 5., 0.25), p("next_open", "1 = enter at the next open (also printed)", 0., 0., 1., 1.)],
        "jpcppt_three_up" => vec![p("hold", "Bars held (printed 7 or 8)", 7., 7., 8., 1.)],
        "jpcppt_ppma_3_5" => vec![p("near", "Distance to S1 / R1, % of price", 0.4, 0.05, 2., 0.05), p("series", "Lower (higher) closes in a row", 3., 1., 6., 1.), p("stoch", "1 = also need the stochastic hook", 0., 0., 1., 1.)],
        "jpcppt_pivot_fade" => vec![p("level", "1 = S1 / R1, 2 = S2 / R2, 3 = S3 / R3", 1., 1., 3., 1.)],
        "jpcppt_pivot_break" | "jpcppt_pivot_retest" => vec![],
        "jpcppt_day_pivot" => vec![p("near", "Distance to S1 / R1, % of price", 0.1, 0., 1., 0.05), p("open", "1 = the session must open on the bias side of the pivot", 0., 0., 1., 1.)],
        "jpcppt_jackhammer" => vec![p("near", "Close to the morning low, % of price", 0.1, 0., 1., 0.05)],
        "jpcppt_hcd" => vec![p("near", "Distance to S1 / R1, % of the 10-day average range", 5., 0., 100., 5.), p("body", "Doji: body at most this % of the range", 10., 0., 30., 1.), p("valid", "Bars the doji stays valid", 5., 1., 20., 1.), p("next_open", "1 = enter at the next open (also printed)", 0., 0., 1., 1.), p("any_exit", "1 = exit a long on any lower closing low (p.201)", 0., 0., 1., 1.), p("trail", "Trail stop: 0 off, 1 last higher closing high, 2+ bars low", 0., 0., 10., 1.), p("buffer", "Stop beyond the doji: % of 10-day range", 0., 0., 150., 10.), p("take", "Target: % of 10-day range (0 = off)", 0., 0., 200., 10.), p("take_half", "1 = close only half at the target", 0., 0., 1., 1.), p("reverse", "1 = the opposite signal reverses", 0., 0., 1., 1.)],
        "jpcppt_cot" => vec![p("mirror", "1 = sell short on the second condition", 0., 0., 1., 1.)],
        "jpcppt_line_hold" => vec![p("k", "Corrective low: bars on each side", 3., 1., 10., 1.), p("window", "Bars searched for the lowest low", 120., 20., 500., 10.), p("near", "Touch: distance to the line, % of price", 0.5, 0., 3., 0.1)],
        "jpcppt_channel_fail" => vec![p("len", "Channel bars", 10., 5., 40., 1.), p("width", "Channel range: average daily ranges", 4., 1., 10., 0.5), p("stay", "Closes that stay below", 2., 1., 5., 1.)],
        "jpcppt_gap_band" => vec![p("n", "Moving average bars (10 or 20 named)", 20., 5., 200., 1.), p("dist", "Distance: average daily ranges", 2., 0.5, 10., 0.25)],
        "jpfxc_equal_opposite" => vec![p("equal", "Smaller body at least this share of the larger", 0.9, 0.5, 1., 0.05), p("near", "Near a pivot level: average ranges", 0.25, 0.05, 1., 0.05), p("adr", "Average daily range, days", 10., 5., 50., 1.), p("pips", "Stop beyond the pair, pips", 10., 1., 100., 1.), p("next_open", "1 = enter at the next open", 0., 0., 1., 1.)],
        "jpfxc_line_div" => vec![p("k", "Swing: bars on each side", 3., 1., 10., 1.), p("stoch", "Stochastic length (book: 14)", 14., 5., 30., 1.), p("bars", "Time exit after N bars (0 = hard stop beyond the peak)", 0., 0., 10., 1.), p("ticks", "Ticks beyond the level", 1., 1., 10., 1.)],
        "jpfxc_fib_reject" => vec![p("k", "Swing: bars on each side", 3., 1., 10., 1.), p("tol", "Retracement within this of the ratio", 0.05, 0.01, 0.1, 0.01), p("ratio", "Retracement ratio (book: 0.382)", 0.382, 0.3, 0.7, 0.001), p("ext", "Target: projection of A-B from C", 1., 0.618, 2.618, 0.001)],
        "jpcgt_p3t" => vec![p("tf", "Bar in minutes: 60 or 15 (both printed)", 60., 15., 60., 45.), p("weekly", "1 = weekly pivot levels instead of daily", 0., 0., 1., 1.), p("stoch", "1 = also need stochastics (14, 3) under 20 (over 80 for a short)", 0., 0., 1., 1.)],
        "jpcgt_fri1030" => vec![],
        "jpcgt_ma_test" => vec![p("cross", "Which cross: 0 = 9/18, 1 = 3/9, 2 = 3/18", 0., 0., 2., 1.), p("valid", "Days the cross price stays good", 60., 5., 250., 5.), p("close", "1 = enter at the close of the day that reaches the price", 0., 0., 1., 1.), p("pivot", "1 = only near the weekly pivot R1 / S1", 0., 0., 1., 1.)],
        "jpcgt_star_engulf" => vec![p("bars", "Most days from star to engulfing candle, and from there to the fill", 10., 2., 40., 1.), p("trail", "Trail: highest high of this many days", 3., 1., 20., 1.), p("mirror", "1 = also hammer and bullish engulfing bottoms (not printed)", 0., 0., 1., 1.)],
        "jpcgt_pillar" => vec![p("n", "Candles whose bodies the pillar covers", 3., 1., 6., 1.), p("window", "Days the order stands", 10., 1., 40., 1.), p("side", "Sides (0 both, 1 long only, -1 short only)", 0., -1., 1., 1.)],
        _ => return None,
    })
}

const COT_SERIES: &[&str] = &["COT_138741.CommLong", "COT_138741.CommShort", "COT_138741.NonCommLong", "COT_138741.NonCommShort", "COT_138741.NonReptLong", "COT_138741.NonReptShort"];
const TICK: f64 = 0.01;
/// A price as quoted (4 decimals) and a computed level (millionths): a low equal to a stop must compare equal.
fn r4(v: f64) -> f64 { (v * 1e4).round() / 1e4 }
fn snap(v: f64) -> f64 { (v * 1e6).round() / 1e6 }

#[cfg(test)]
#[test]
fn level_equal_to_price_compares_equal() {
    // 3-day average 22.545 less one cent against a stored low of 22.53499984741211
    assert_eq!(snap((22.489999771118164 + 22.520000457763672 + 22.625) / 3. - TICK), r4(22.53499984741211));
    assert_eq!(snap((22.55 + 22.49 + 22.52) / 3.), r4(22.520000457763672));
    // XLV 10-05-2024: a lower shadow of 0.10 against a body of 0.10
    assert_eq!(snap(143.49 - 143.39), snap(143.59 - 143.49));
}
/// (open, high, low, close)
type Ohlc = [f64; 4];
fn flip(b: Ohlc) -> Ohlc { [-b[0], -b[2], -b[1], -b[3]] }
/// Previous calendar week's (high, low, close) for bar i.
fn last_week(x: &Ctx, i: usize) -> Option<(f64, f64, f64)> {
    let wk = |j: usize| (crate::books::kftsm::days(&x.r[j].date) + 3).div_euclid(7);
    let end = (0..i).rev().find(|&j| wk(j) < wk(i))?;
    let start = (0..=end).rev().take_while(|&j| wk(j) == wk(end)).last()?;
    Some((x.h[start..=end].iter().copied().fold(f64::MIN, f64::max), x.l[start..=end].iter().copied().fold(f64::MAX, f64::min), x.c[end]))
}
/// Bullish reversal pattern completing on bar j (PDF p.70-73); returns the pattern's low.
fn bull(b: &[Ohlc], j: usize) -> Option<f64> {
    if j < 1 { return None; }
    let (a, c) = (b[j - 1], b[j]);
    let black = |k: Ohlc| k[3] < k[0];
    let white = |k: Ohlc| k[3] > k[0];
    let body = |k: Ohlc| (k[3] - k[0]).abs();
    let low2 = a[2].min(c[2]);
    let engulf = black(a) && white(c) && c[0] <= a[3] && c[3] >= a[0] && body(c) > body(a);
    let harami = black(a) && c[0].max(c[3]) <= a[0] && c[0].min(c[3]) >= a[3] && body(c) < body(a);
    let tweezers = black(a) && white(c) && (a[2] - c[2]).abs() <= 0.0002 * c[2].abs();
    if engulf || harami || tweezers { return Some(low2); }
    if j < 2 { return None; }
    let z = b[j - 2];
    let star = black(z) && body(a) <= 0.5 * body(z) && a[0].max(a[3]) <= z[3] && white(c) && c[3] > (z[0] + z[3]) / 2.;
    star.then(|| z[2].min(low2))
}
/// One day of P3T on minute bars: `hist` = earlier bars of the chart, `lv` = (S1, R1). Returns (dir, entry, exit, reason).
fn p3t_day(m: &[crate::intraday::Bar1], tf: u16, hist: Vec<Ohlc>, lv: (f64, f64), stoch: bool) -> Vec<(f64, f64, f64, &'static str)> {
    const NEAR: f64 = 0.001;
    let ohlc = |s: &[crate::intraday::Bar1]| [s[0].o, s.iter().fold(f64::MIN, |a, z| a.max(z.h)), s.iter().fold(f64::MAX, |a, z| a.min(z.l)), s[s.len() - 1].c];
    let mut b = hist;
    let mut out = vec![];
    let mut tested: [Option<usize>; 2] = [None, None];
    let mut pending: Option<(f64, f64)> = None; // dir, stop
    let mut pos: Option<(f64, f64, f64, f64)> = None; // dir, entry, stop, target
    for s in crate::books::jcarter::chunk(m, tf) {
        if let Some((d, st)) = pending.take() {
            let (e, t) = (s[0].o, if d > 0. { lv.1 } else { lv.0 });
            if d * (e - st) > 0. && d * (t - e) > 0. { pos = Some((d, e, st, t)); }
        }
        for z in s {
            let Some((d, e, st, t)) = pos else { break };
            let (worst, best) = if d > 0. { (z.l, z.h) } else { (z.h, z.l) };
            if d * (worst - st) <= 0. { out.push((d, e, if d * (z.o - st) <= 0. { z.o } else { st }, "stop")); pos = None; }
            else if d * (best - t) >= 0. { out.push((d, e, if d * (z.o - t) >= 0. { z.o } else { t }, "target")); pos = None; }
        }
        b.push(ohlc(s));
        let j = b.len() - 1;
        for (k, d, level) in [(0, 1., lv.0), (1, -1., lv.1)] {
            let cur = b[j];
            let reach = if d > 0. { cur[2] <= level * (1. + NEAR) } else { cur[1] >= level * (1. - NEAR) };
            if tested[k].is_none() && reach { tested[k] = Some(j); }
            let Some(t) = tested[k] else { continue };
            if j > t + 1 || pos.is_some() || pending.is_some() { continue; }
            let seen: Vec<Ohlc> = b.iter().map(|&q| if d > 0. { q } else { flip(q) }).collect();
            let Some(low) = bull(&seen, j) else { continue };
            if stoch && !slow_k(&seen, j).is_some_and(|v| v < 20.) && !slow_k(&seen, j - 1).is_some_and(|v| v < 20.) { continue; }
            pending = Some((d, d * low - d * TICK));
        }
    }
    if let (Some((d, e, _, _)), Some(z)) = (pos, m.last()) { out.push((d, e, z.c, "close")); }
    out
}
fn slow_k(b: &[Ohlc], j: usize) -> Option<f64> {
    if j < 15 { return None; }
    let k = |t: usize| { let w = &b[t - 13..=t]; let (h, l) = (w.iter().fold(f64::MIN, |a, q| a.max(q[1])), w.iter().fold(f64::MAX, |a, q| a.min(q[2]))); 100. * (b[t][3] - l) / (h - l) };
    Some((k(j - 2) + k(j - 1) + k(j)) / 3.)
}
fn p3t(x: &Ctx, from: usize, to: usize, tf: u16, weekly: bool, stoch: bool) -> Vec<Trade> {
    let mut out = vec![];
    for i in from.max(3)..=to {
        let Some(m) = crate::intraday_w2b::day(x, i) else { continue };
        let Some((h, l, c)) = (if weekly { last_week(x, i) } else { Some((x.h[i - 1], x.l[i - 1], x.c[i - 1])) }) else { continue };
        let p = (h + l + c) / 3.;
        let mut hist = vec![];
        for j in i - 3..i {
            let Some(d) = crate::intraday_w2b::full_day(x, j) else { continue };
            hist.extend(crate::books::jcarter::chunk(&d, tf).iter().map(|s| [s[0].o, s.iter().fold(f64::MIN, |a, z| a.max(z.h)), s.iter().fold(f64::MAX, |a, z| a.min(z.l)), s[s.len() - 1].c]));
        }
        for (d, e, px, why) in p3t_day(&m, tf, hist, (2. * p - h, 2. * p - l), stoch) {
            out.push(crate::intraday::day_trade(d, i, e, i, px, why, "open", false));
        }
    }
    out
}
fn fri1030(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let mut out = vec![];
    for i in from..=to {
        if (crate::books::kftsm::days(&x.r[i].date) + 3).rem_euclid(7) != 4 { continue; }
        let Some(m) = crate::intraday_w2b::day(x, i) else { continue };
        // 10:30 and noon Central = 11:30 and 13:00 New York
        let at = |t: u16| m.iter().find(|z| z.m >= t && z.m < t + 5).map(|z| z.o);
        let (Some(a), Some(b), Some(z)) = (at(690), at(780), m.last()) else { continue };
        if a == b { continue; }
        out.push(crate::intraday::day_trade((b - a).signum(), i, b, i, z.c, "close", "open", false));
    }
    out
}

/// R4 #1197: the five minute day trades of Candlestick and Pivot Point Trading Triggers. Levels come from the daily bars before the session.
fn person_day(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    use crate::intraday::Bar1;
    let schema = params(id).unwrap_or_default();
    let g = |k: &str| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or_else(|| schema.iter().find(|q| q.key == k).map_or(0., |q| q.def));
    let bar = |s: &[Bar1]| [s[0].o, s.iter().fold(f64::MIN, |a, z| a.max(z.h)), s.iter().fold(f64::MAX, |a, z| a.min(z.l)), s[s.len() - 1].c];
    let pivot = |j: usize| (x.h[j] + x.l[j] + x.c[j]) / 3.;
    // the fill of a resting order: the level, or the open when the minute opened through it (`d` = the side on which the level is crossed)
    let through = |d: f64, o: f64, level: f64| if d * (o - level) >= 0. { o } else { level };
    let mut out = vec![];
    for i in from.max(3)..=to {
        let open = crate::intraday::session_open(&x.r[i].ticker, &x.r[i].date);
        let Some(mut m) = crate::intraday_w2b::day(x, i) else { continue };
        m.retain(|z| z.m >= open);
        // bars counted from the market's own open
        let chunk = |n: u16| m.chunk_by(move |a, b| (a.m - open) / n == (b.m - open) / n);
        let Some(last) = m.last() else { continue };
        let (h, l) = (x.h[i - 1], x.l[i - 1]);
        let pp = pivot(i - 1);
        let (r1, s1, r2, s2) = (snap(2. * pp - l), snap(2. * pp - h), snap(pp + h - l), snap(pp - h + l));
        let mut put = |d: f64, e: f64, q: f64, why: &str, kind: &'static str| out.push(crate::intraday::day_trade(d, i, e, i, q, why, kind, false));
        match id {
            "jpcppt_pivot_fade" => {
                let (lo, hi) = if g("level") >= 2.5 { (snap(l - 2. * (h - pp)), snap(h + 2. * (pp - l))) } else if g("level") >= 1.5 { (s2, r2) } else { (s1, r1) };
                let mut pos: Option<(f64, f64)> = None;
                for z in &m {
                    let (buy, sell) = (z.l <= lo, z.h >= hi);
                    match pos {
                        None if buy => pos = Some((1., through(-1., z.o, lo))),
                        None if sell => pos = Some((-1., through(1., z.o, hi))),
                        Some((d, e)) if (d > 0. && sell) || (d < 0. && buy) => {
                            let q = through(d, z.o, if d > 0. { hi } else { lo });
                            put(d, e, q, "other level", "limit");
                            pos = Some((-d, q));
                        }
                        _ => {}
                    }
                }
                if let Some((d, e)) = pos { put(d, e, last.c, "close", "limit"); }
            }
            "jpcppt_pivot_break" => {
                let sides = [(1.0f64, r1, r2), (-1.0, s1, s2)];
                let mut done = [false; 2];
                let mut pos: Option<(f64, f64, f64)> = None; // dir, entry, target
                for z in &m {
                    if let Some((d, e, t)) = pos {
                        if d * (if d > 0. { z.h } else { z.l } - t) >= 0. { put(d, e, through(d, z.o, t), "target", "stop"); pos = None; }
                        continue; // the entry minute's own range is not read for the target
                    }
                    for (k, (d, level, target)) in sides.into_iter().enumerate() {
                        if done[k] || pos.is_some() || d * (if d > 0. { z.h } else { z.l } - level) < 0. { continue; }
                        done[k] = true;
                        let e = through(d, z.o, level);
                        if d * (target - e) > 0. { pos = Some((d, e, target)); }
                    }
                }
                if let Some((d, e, _)) = pos { put(d, e, last.c, "close", "stop"); }
            }
            "jpcppt_pivot_retest" => {
                let d = if h > x.h[i - 2] && l > x.l[i - 2] { 1. } else if h < x.h[i - 2] && l < x.l[i - 2] { -1. } else { continue };
                let (o, level) = (m[0].o, snap(pp));
                if !(d * (o - x.c[i - 1]) > 0. && d * (o - level) > 0.) { continue; }
                if m.iter().any(|z| d * (if d > 0. { z.l } else { z.h } - level) <= 0.) { put(d, level, last.c, "close", "limit"); }
            }
            "jpcppt_day_pivot" => {
                let mean = (pivot(i - 1) + pivot(i - 2) + pivot(i - 3)) / 3.;
                let d = if snap(pp) > snap(mean) { 1.0f64 } else if snap(pp) < snap(mean) { -1. } else { continue };
                if g("open") >= 0.5 && d * (m[0].o - snap(pp)) <= 0. { continue; }
                let (near, target, at) = (g("near") / 100., if d > 0. { r2 } else { s2 }, if d > 0. { s1 } else { r1 });
                let mut b: Vec<[f64; 4]> = vec![];
                let (mut reached, mut pos) = (false, None::<f64>);
                let mut side: Option<f64> = None; // last bar's pivot above (+1) or below its average
                let mut crossed = false;
                'day: for s in chunk(15) {
                    if let Some(e) = pos {
                        for z in s {
                            if d * (if d > 0. { z.h } else { z.l } - target) >= 0. { put(d, e, through(d, z.o, target), "target", "close"); pos = None; break 'day; }
                        }
                    }
                    let cur = bar(s);
                    b.push(cur);
                    let j = b.len() - 1;
                    let reach = if d > 0. { cur[2] <= at * (1. + near) } else { cur[1] >= at * (1. - near) };
                    reached |= reach;
                    if j < 2 { continue; }
                    let tp = |q: [f64; 4]| (q[1] + q[2] + q[3]) / 3.;
                    let avg = (tp(b[j]) + tp(b[j - 1]) + tp(b[j - 2])) / 3.;
                    let now = if tp(cur) > avg { Some(1.) } else if tp(cur) < avg { Some(-1.) } else { side };
                    // the crossover is an event: it stays good while the pivot stays on that side
                    crossed = now == Some(d) && (crossed || side == Some(-d));
                    side = now;
                    match pos {
                        Some(e) => {
                            let lcl = d * (cur[3] - if d > 0. { b[j - 1][2] } else { b[j - 1][1] }) < 0.;
                            if lcl && d * (cur[3] - avg) < 0. { put(d, e, cur[3], "lower closing low", "close"); pos = None; break; }
                        }
                        None => if reached && crossed && d * (cur[3] - if d > 0. { b[j - 1][1] } else { b[j - 1][2] }) > 0. && d * (target - cur[3]) > 0. { pos = Some(cur[3]); }
                    }
                }
                if let Some(e) = pos { put(d, e, last.c, "close", "close"); }
            }
            _ => {
                let midday = if x.r[i].ticker.starts_with("NIFTY") { 735 } else { 720 };
                let (near, bars) = (g("near") / 100., chunk(5).collect::<Vec<_>>());
                let morning: Vec<[f64; 4]> = bars.iter().filter(|s| s[0].m < midday).map(|s| bar(s)).collect();
                if morning.is_empty() { continue; }
                let low = morning.iter().fold(f64::MAX, |a, q| a.min(q[2]));
                let high = morning.iter().fold(f64::MIN, |a, q| a.max(q[1]));
                let mut pos: Option<(f64, f64)> = None; // entry, stop
                let mut prev: Option<[f64; 4]> = None;
                for s in bars {
                    let cur = bar(s);
                    if let Some((e, stop)) = pos {
                        if let Some(z) = s.iter().find(|z| z.l <= stop) { put(1., e, through(-1., z.o, stop), "stop", "close"); pos = None; break; }
                        if prev.is_some_and(|q| cur[3] < q[2]) { put(1., e, cur[3], "lower closing low", "close"); pos = None; break; }
                    } else if s[0].m >= midday {
                        let (body, lower, upper) = ((cur[3] - cur[0]).abs(), cur[0].min(cur[3]) - cur[2], cur[1] - cur[0].max(cur[3]));
                        let hammer = lower > 0. && lower >= 2. * body && upper <= 0.1 * (cur[1] - cur[2]);
                        if hammer && cur[2] < low && cur[3] >= low * (1. - near) && cur[3] <= high {
                            let stop = snap(cur[2] - x.market_tick());
                            pos = Some((cur[3], stop));
                        }
                    }
                    prev = Some(cur);
                }
                if let Some((e, _)) = pos { put(1., e, last.c, "close", "close"); }
            }
        }
    }
    out
}
struct Open { d: f64, i: usize, e: f64, stop: f64, half: Option<(usize, f64)> }
fn close_out(p: Open, i: usize, q: f64, why: &str, kind: &'static str, open: bool) -> Trade {
    let px = p.half.map_or(q, |(_, h)| (h + q) / 2.);
    let exits = p.half.map_or(vec![], |(j, h)| vec![(j, h, 0.5), (i, q, 0.5)]);
    Trade { dir: p.d, legs: vec![Leg { i: p.i, px: p.e, w: 1. }], exit_i: i, exit_px: px, reason: why.into(), entry_kind: kind, signal_i: i, open, exits }
}
/// Stop hit on bar t: the stop, or the open when the market gapped past it.
fn stopped(x: &Ctx, t: usize, d: f64, stop: f64) -> Option<f64> {
    let worst = r4(if d > 0. { x.l[t] } else { x.h[t] });
    (d * (worst - stop) <= 0.).then(|| if d * (x.o[t] - stop) <= 0. { x.o[t] } else { stop })
}
fn ma_test(x: &Ctx, from: usize, to: usize, cross: usize, valid: usize, at_close: bool, pivot: bool) -> Vec<Trade> {
    let sma = |n: usize| -> Vec<f64> { (0..x.c.len()).map(|i| if i + 1 < n { f64::NAN } else { snap(x.c[i + 1 - n..=i].iter().map(|&v| r4(v)).sum::<f64>() / n as f64) }).collect() };
    let (a3, a18) = (sma(3), sma(18));
    let (fast, slow) = match cross { 1 => (sma(3), sma(9)), 2 => (sma(3), sma(18)), _ => (sma(9), sma(18)) };
    let mut out = vec![];
    let mut setup: Option<(f64, f64, usize, f64)> = None; // dir, cross price, cross bar, first stop
    let mut pos: Option<Open> = None;
    let mut side = 0.0; // last sign of fast - slow
    let kind = if at_close { "close" } else { "limit" };
    for t in 1..=to {
        if let Some(mut p) = pos.take() {
            // trail behind the 3-day average once it locks in a profit
            let s = a3[t - 1];
            if p.d * (s - p.e) > 0. && p.d * (s - p.stop) > 0. && p.d * (r4(x.c[t - 1]) - s) > 0. { p.stop = snap(s - p.d * TICK); }
            if let Some(q) = stopped(x, t, p.d, p.stop) { out.push(close_out(p, t, q, "stop", kind, false)); }
            else {
                let m = a18[t - 1];
                let best = r4(if p.d > 0. { x.h[t] } else { x.l[t] });
                if p.half.is_none() && p.d * (m - p.e) > 0. && p.d * (best - m) >= 0. { p.half = Some((t, if p.d * (x.o[t] - m) >= 0. { x.o[t] } else { m })); }
                pos = Some(p);
            }
        } else if let Some((d, lv, born, st)) = setup {
            let reach = if d < 0. { r4(x.h[t]) >= lv } else { r4(x.l[t]) <= lv };
            // the market must have closed away from the cross price (in the direction of the cross) before it comes back
            if t >= from && t <= born + valid && d * (r4(x.c[t - 1]) - lv) > 0. && reach {
                let e = if at_close { x.c[t] } else if d * (x.o[t] - lv) <= 0. { x.o[t] } else { lv };
                let near = !pivot || last_week(x, t).is_some_and(|(h, l, c)| { let p = (h + l + c) / 3.; let r = if d < 0. { 2. * p - l } else { 2. * p - h }; (lv - r).abs() <= 0.005 * lv });
                if near && d * (e - st) > 0. {
                    let p = Open { d, i: t, e, stop: st, half: None };
                    match if at_close { None } else { stopped(x, t, d, st) } {
                        Some(_) => out.push(close_out(p, t, st, "stop", kind, false)),
                        None => pos = Some(p),
                    }
                }
                setup = None;
            }
        }
        let g = fast[t] - slow[t];
        if g.is_finite() && g != 0. {
            if side != 0. && g.signum() != side {
                let g0 = fast[t - 1] - slow[t - 1];
                let lv = snap(slow[t - 1] + g0 / (g0 - g) * (slow[t] - slow[t - 1]));
                let d = g.signum();
                let w = t.saturating_sub(8)..=t; // the area of the cross: the last 9 days (p.161, p.164)
                let st = snap(if d < 0. { x.h[w].iter().map(|&v| r4(v)).fold(lv, f64::max) + TICK } else { x.l[w].iter().map(|&v| r4(v)).fold(lv, f64::min) - TICK });
                setup = Some((d, lv, t, st));
            }
            side = g.signum();
        }
    }
    if let Some(p) = pos { out.push(close_out(p, to, x.c[to], "open", kind, true)); }
    out
}
/// Bars as seen by a long (d = 1) or mirrored (d = -1) rule.
fn view(x: &Ctx, i: usize, d: f64) -> Ohlc { let b = [x.o[i], x.h[i], x.l[i], x.c[i]].map(r4); if d > 0. { b } else { flip(b) } }
fn star_engulf(x: &Ctx, from: usize, to: usize, bars: usize, trail: usize, mirror: bool) -> Vec<Trade> {
    let mut out = vec![];
    let mut pos: Option<Open> = None;
    // per side: (star bar) and (engulfing bar, sell level, first stop) on that side's view of the chart
    let mut star: [Option<usize>; 2] = [None, None];
    let mut order: [Option<(usize, f64, f64)>; 2] = [None, None];
    let sides: &[(usize, f64)] = if mirror { &[(0, -1.), (1, 1.)] } else { &[(0, -1.)] };
    for t in 11..=to {
        if let Some(mut p) = pos.take() {
            let far = (t.saturating_sub(trail)..t).map(|j| if p.d > 0. { r4(x.l[j]) } else { -r4(x.h[j]) }).fold(f64::MAX, f64::min);
            let s = snap(if p.d > 0. { far - TICK } else { -far + TICK });
            if p.d * (s - p.stop) > 0. && t > p.i { p.stop = s; }
            match stopped(x, t, p.d, p.stop) {
                Some(q) => out.push(close_out(p, t, q, "stop", "stop", false)),
                None => pos = Some(p),
            }
        }
        // `trade` is the trade's direction; the pattern is read on the chart turned so that it is always a top
        for &(k, trade) in sides {
            let b = |i: usize| view(x, i, -trade);
            if let Some((e, level, st)) = order[k] {
                if t > e + bars { order[k] = None; }
                else {
                    let q = b(t);
                    if q[2] <= level {
                        order[k] = None;
                        if pos.is_none() && t >= from {
                            let fill = q[0].min(level);
                            let p = Open { d: trade, i: t, e: -trade * fill, stop: -trade * st, half: None };
                            // the protective stop on the entry day: taken when the day also reached it
                            if q[1] >= st { out.push(close_out(p, t, -trade * st, "stop", "stop", false)); } else { pos = Some(p); }
                        }
                    } else if q[1] >= st { order[k] = None; }
                }
            }
            let q = b(t);
            let body = |v: Ohlc| (v[3] - v[0]).abs();
            if let Some(s) = star[k] {
                let (top, a) = (b(s), b(t - 1));
                if t > s + bars || q[1] > top[1] { star[k] = None; }
                else if t > s && a[3] > a[0] && q[0] > q[3] && q[0] > a[3] && q[3] < a[0] && q[1] >= top[0].max(top[3]) {
                    order[k] = Some((t, snap(q[2] - TICK), snap(top[1] + TICK)));
                    star[k] = None;
                }
            }
            let a = b(t - 1);
            let upper = q[1] - q[0].max(q[3]);
            if q[0].min(q[3]) > a[0].max(a[3]) && upper > 0. && snap(upper) >= snap(2. * body(q)) && snap(q[0].min(q[3]) - q[2]) <= snap(body(q)) && a[3] > a[0] && a[3] > b(t - 11)[3] { star[k] = Some(t); }
        }
    }
    if let Some(p) = pos { out.push(close_out(p, to, x.c[to], "open", "stop", true)); }
    out
}
fn pillar(x: &Ctx, from: usize, to: usize, n: usize, window: usize, side: f64) -> Vec<Trade> {
    let mut out = vec![];
    let mut pos: Option<(Open, f64)> = None; // position, target
    let mut order: Option<(f64, usize, f64, f64, f64)> = None; // dir, pillar bar, limit, stop, target
    for t in n..=to {
        if let Some((p, target)) = pos.take() {
            let best = r4(if p.d > 0. { x.h[t] } else { x.l[t] });
            if let Some(q) = stopped(x, t, p.d, p.stop) { out.push(close_out(p, t, q, "stop", "limit", false)); }
            else if p.d * (best - target) >= 0. {
                let q = if p.d * (r4(x.o[t]) - target) >= 0. { x.o[t] } else { target };
                out.push(close_out(p, t, q, "target", "limit", false));
            } else { pos = Some((p, target)); }
        }
        if let Some((d, born, level, stop, target)) = order {
            let q = view(x, t, d);
            if t > born + window { order = None; }
            else if q[2] <= d * level {
                order = None;
                let fill = q[0].min(d * level) * d;
                if pos.is_none() && t >= from && d * (fill - stop) > 0. {
                    let p = Open { d, i: t, e: fill, stop, half: None };
                    match stopped(x, t, d, stop) {
                        Some(_) => out.push(close_out(p, t, stop, "stop", "limit", false)),
                        None => pos = Some((p, target)),
                    }
                }
            }
        }
        for d in [1.0, -1.0] {
            if side != 0. && side != d { continue; }
            let q = view(x, t, d);
            let covers = q[3] > q[0] && (t - n..t).all(|j| { let a = view(x, j, d); a[0].max(a[3]) <= q[3] && a[0].min(a[3]) >= q[0] });
            if covers { order = Some((d, t, snap(d * (q[0] + q[3]) / 2.), snap(d * q[0] - d * TICK), d * q[1])); }
        }
    }
    if let Some((p, _)) = pos { out.push(close_out(p, to, x.c[to], "open", "limit", true)); }
    out
}

fn trade(d: f64, i: usize, px: f64) -> Trade {
    Trade { dir: d, legs: vec![Leg { i, px, w: 1. }], exit_i: i, exit_px: px, reason: String::new(), entry_kind: "close", signal_i: i, open: false, exits: vec![] }
}

/// Fast stochastics of p.95: %K over 14 bars and its 3-bar average.
fn stoch_kd(x: &Ctx) -> (Vec<f64>, Vec<f64>) {
    let k: Vec<f64> = (0..x.c.len()).map(|i| {
        if i < 13 { return f64::NAN; }
        let (hi, lo) = (x.h[i - 13..=i].iter().fold(f64::MIN, |a, &v| a.max(r4(v))), x.l[i - 13..=i].iter().fold(f64::MAX, |a, &v| a.min(r4(v))));
        if hi > lo { snap(100. * (r4(x.c[i]) - lo) / (hi - lo)) } else { 50. }
    }).collect();
    let d = (0..k.len()).map(|i| if i < 15 { f64::NAN } else { snap((k[i] + k[i - 1] + k[i - 2]) / 3.) }).collect();
    (k, d)
}
/// +1 / -1 on the bar a stochastic hook completes (p.96).
fn hooks(k: &[f64], d: &[f64]) -> Vec<i8> {
    let mut out = vec![0i8; k.len()];
    for (dir, level) in [(1.0f64, 20.), (-1.0, 80.)] {
        let mut armed = false;
        for i in 16..k.len() {
            let over = |j: usize| dir * (k[j] - d[j]) > 0.;
            let inside = |v: f64| dir * (v - level) > 0.;
            if over(i) && !over(i - 1) && dir * (k[i - 1] - level) < 0. && dir * (d[i - 1] - level) < 0. { armed = true; }
            if !over(i) { armed = false; }
            if armed && inside(k[i]) && inside(d[i]) { out[i] = dir as i8; armed = false; }
        }
    }
    out
}
/// Stop-and-reverse at the close on each signal against the position.
fn reverse_on(x: &Ctx, from: usize, to: usize, sig: &[i8], why: &str) -> Vec<Trade> {
    let mut out = vec![];
    let mut cur: Option<Trade> = None;
    for i in from..=to {
        if sig[i] == 0 || cur.as_ref().is_some_and(|t| t.dir == sig[i] as f64) { continue; }
        if let Some(mut t) = cur.take() { t.exit_i = i; t.exit_px = x.c[i]; t.signal_i = i; t.reason = why.into(); out.push(t); }
        cur = Some(trade(sig[i] as f64, i, x.c[i]));
    }
    if let Some(mut t) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
    out
}
/// In at the close when `want` takes a side, out at the close when it changes (0 = flat).
fn hold_while(x: &Ctx, from: usize, to: usize, want: impl Fn(usize) -> f64, why: &str) -> Vec<Trade> {
    let mut out = vec![];
    let mut cur: Option<Trade> = None;
    for i in from..=to {
        let w = want(i);
        if let Some(mut t) = cur.take_if(|t| t.dir != w) { t.exit_i = i; t.exit_px = x.c[i]; t.signal_i = i; t.reason = why.into(); out.push(t); }
        if cur.is_none() && w != 0. { cur = Some(trade(w, i, x.c[i])); }
    }
    if let Some(mut t) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
    out
}
/// `reverse_on` with one more way out at the close: `out_now(bar, position)`.
fn exit_or_reverse(x: &Ctx, from: usize, to: usize, sig: &[i8], out_now: impl Fn(usize, &Trade) -> bool, why: &str) -> Vec<Trade> {
    let mut out = vec![];
    let mut cur: Option<Trade> = None;
    for i in from..=to {
        let opposite = cur.as_ref().is_some_and(|t| sig[i] != 0 && t.dir != sig[i] as f64);
        if let Some(mut t) = cur.take_if(|t| opposite || out_now(i, t)) { t.exit_i = i; t.exit_px = x.c[i]; t.signal_i = i; t.reason = if opposite { "opposite signal" } else { why }.into(); out.push(t); }
        if cur.is_none() && sig[i] != 0 { cur = Some(trade(sig[i] as f64, i, x.c[i])); }
    }
    if let Some(mut t) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
    out
}
/// The daily cards of chapters 2, 3, 8 and 11 (R4 #1197).
fn cct(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let schema = params(id).unwrap_or_default();
    let g = |k: &str| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or_else(|| schema.iter().find(|q| q.key == k).map_or(0., |q| q.def));
    let n = x.c.len();
    let col = |v: &[f64]| -> Vec<f64> { v.iter().map(|&v| r4(v)).collect() };
    let (o, h, l, c) = (col(&x.o), col(&x.h), col(&x.l), col(&x.c));
    // daily pivot support 1 (d = 1) or resistance 1 (d = -1) of bar i
    let level = |i: usize, d: f64| { let pp = (h[i - 1] + l[i - 1] + c[i - 1]) / 3.; snap(2. * pp - if d > 0. { h[i - 1] } else { l[i - 1] }) };
    match id {
        "jpcppt_condition_change" => {
            let bars = g("n").round().max(1.) as usize;
            let is = |i: usize, d: f64| { let (a, b) = if d > 0. { (&h, &l) } else { (&l, &h) }; d * (a[i] - a[i - 1]) > 0. && d * (b[i] - b[i - 1]) > 0. && d * (c[i] - o[i]) > 0. && d * (c[i] - a[i - 1]) > 0. };
            let sig: Vec<i8> = (0..n).map(|i| if i < bars { 0 } else if (i + 1 - bars..=i).all(|j| is(j, 1.)) { 1 } else if (i + 1 - bars..=i).all(|j| is(j, -1.)) { -1 } else { 0 }).collect();
            let exit = g("exit").round() as usize;
            if exit == 0 { return reverse_on(x, from, to, &sig, "conditions changed"); }
            let weak = |i: usize, d: f64| d * (c[i] - if d > 0. { l[i - 1] } else { h[i - 1] }) < 0. && (exit < 2 || (d * (c[i] - o[i]) < 0. && d * (c[i - 1] - o[i - 1]) < 0.));
            exit_or_reverse(x, from, to, &sig, |i, t| weak(i, t.dir), "first weakness")
        }
        "jpcppt_stoch_hook" => {
            let (k, d) = stoch_kd(x);
            let mut sig = hooks(&k, &d);
            if g("confirm") >= 0.5 { for i in 1..n { if (sig[i] > 0 && c[i] <= h[i - 1]) || (sig[i] < 0 && c[i] >= l[i - 1]) { sig[i] = 0; } } }
            let hold = g("hold").round() as usize;
            if hold == 0 { return reverse_on(x, from, to, &sig, "opposite hook"); }
            exit_or_reverse(x, from, to, &sig, |i, t| i >= t.legs[0].i + hold, "time")
        }
        "jpcppt_stoch_div" => {
            let (k, d) = stoch_kd(x);
            let (w, sig_pct, next_open) = (g("k").round().max(1.) as usize, g("sig") / 100., g("next_open") >= 0.5);
            // signal[i] = (dir, stop) decided at the close of bar i
            let mut sig: Vec<Option<(f64, f64)>> = vec![None; n];
            for dir in [-1.0f64, 1.0] {
                let (peak, level80) = if dir < 0. { (&h, 80.) } else { (&l, 20.) };
                // v further out than q: higher for a top, lower for a bottom
                let past = |v: f64, q: f64| dir * (q - v) > 0.;
                let back = |i: usize| dir * (c[i] - if dir < 0. { l[i - 1] } else { h[i - 1] }) > 0.;
                let ext = |v: &[f64], a: usize, b: usize| v[a..=b].iter().fold(v[a], |m, &y| if past(y, m) { y } else { m });
                let mut p1 = None;
                for i in 16..n {
                    let j = i - w;
                    if j >= w && swing(peak, j, w, dir < 0.) { p1 = Some(j); }
                    let Some(a) = p1 else { continue };
                    if a < 15 || i <= a + w || !back(i) { continue; }
                    let b = (a + 1..i).fold(a + 1, |m, y| if past(peak[y], peak[m]) { y } else { m });
                    // the first lower closing low (higher closing high) after the second peak
                    if (b + 1..i).any(back) || !past(peak[b], peak[a] * (1. - dir * sig_pct)) { continue; }
                    let around = (a - w, a + w);
                    let first = past(ext(&k, around.0, around.1), level80) && past(ext(&d, around.0, around.1), level80);
                    if first && past(ext(&d, around.0, around.1), ext(&d, b.saturating_sub(w).max(a + 1), i)) {
                        sig[i] = Some((dir, snap(peak[b] - dir * x.dollars(b, x.market_tick()))));
                    }
                }
            }
            let mut out = vec![];
            let mut pos: Option<Open> = None;
            let kind = if next_open { "open" } else { "close" };
            for t in from..=to {
                if let Some(p) = pos.take() {
                    match stopped(x, t, p.d, p.stop) { Some(q) => out.push(close_out(p, t, q, "stop", kind, false)), None => pos = Some(p) }
                }
                let s = if next_open { if t > from { sig[t - 1] } else { None } } else { sig[t] };
                let Some((dir, stop)) = s else { continue };
                if pos.as_ref().is_some_and(|p| p.d == dir) { continue; }
                let e = if next_open { x.o[t] } else { x.c[t] };
                if let Some(p) = pos.take() { out.push(close_out(p, t, e, "opposite signal", kind, false)); }
                if dir * (e - stop) <= 0. { continue; }
                let p = Open { d: dir, i: t, e, stop, half: None };
                match next_open.then(|| stopped(x, t, dir, stop)).flatten() { Some(q) => out.push(close_out(p, t, q, "stop", kind, false)), None => pos = Some(p) }
            }
            if let Some(p) = pos { out.push(close_out(p, to, x.c[to], "open", kind, true)); }
            out
        }
        "jpcppt_hcd" => {
            let (near, body, valid, next_open, any_exit) = (g("near") / 100., g("body") / 100., g("valid").round().max(1.) as usize, g("next_open") >= 0.5, g("any_exit") >= 0.5);
            let (trail, buffer, take, take_half, reverse) = (g("trail").round() as usize, g("buffer") / 100., g("take") / 100., g("take_half") >= 0.5, g("reverse") >= 0.5);
            let adr = |i: usize| (i - 10..i).map(|j| h[j] - l[j]).sum::<f64>() / 10.;
            // S1 / R1 of bar i reached closely enough by the bar's low / high
            let at = |i: usize, d: f64| ((if d > 0. { l[i] } else { h[i] }) - level(i, d)).abs() <= near * adr(i) + 1e-9;
            let doji = |i: usize, d: f64| h[i] > l[i] && (c[i] - o[i]).abs() <= body * (h[i] - l[i]) + 1e-9 && d * (c[i - 10] - c[i]) > 0. && at(i, d);
            let mut sig: Vec<Option<(f64, f64)>> = vec![None; n];
            for d in [1.0f64, -1.0] {
                let mut armed: Option<usize> = None;
                for i in 10..n {
                    if let Some(j) = armed {
                        let (top, stop) = if d > 0. { (h[j], l[j]) } else { (l[j], h[j]) };
                        if i - j > valid { armed = None; }
                        else if d * (c[i] - top) > 0. { sig[i] = Some((d, snap(stop - d * buffer * adr(j)))); armed = None; }
                    }
                    if doji(i, d) { armed = Some(i); }
                }
            }
            let mut out = vec![];
            let mut pos: Option<Open> = None;
            let mut cover = false;
            let mut level_now: Option<f64> = None; // the regular trailing stop
            for t in from.max(11)..=to {
                let at_bar = if next_open { if t > from.max(11) { sig[t - 1] } else { None } } else { sig[t] };
                let enter = |px: f64| at_bar.filter(|&(d, stop)| d * (px - stop) > 0.).map(|(d, stop)| Open { d, i: t, e: px, stop, half: None });
                if next_open && reverse && pos.as_ref().is_some_and(|p| at_bar.is_some_and(|s| s.0 != p.d)) {
                    if let Some(p) = pos.take() { out.push(close_out(p, t, x.o[t], "opposite signal", "open", false)); cover = false; }
                }
                if next_open && pos.is_none() { pos = enter(x.o[t]); level_now = None; }
                // a regular stop and a target work inside the bars after the entry bar
                if let Some(mut p) = pos.take_if(|p| p.i < t && !cover) {
                    if trail > 0 {
                        let d = p.d;
                        let far = if d > 0. { &l } else { &h };
                        let v = if trail == 1 {
                            (p.i..t).rev().find(|&j| d * (c[j] - if d > 0. { h[j - 1] } else { l[j - 1] }) > 0.).map(|j| far[j])
                        } else {
                            Some(far[t.saturating_sub(trail)..t].iter().fold(far[t - 1], |m, &v| if d * (v - m) < 0. { v } else { m }))
                        };
                        if let Some(v) = v.map(|v| snap(v - d * x.dollars(t, x.market_tick()))) { if level_now.is_none_or(|w| d * (v - w) > 0.) { level_now = Some(v); } }
                    }
                    if let Some(q) = level_now.and_then(|w| stopped(x, t, p.d, w)) { out.push(close_out(p, t, q, "trail stop", "close", false)); }
                    else {
                        let target = snap(p.e + p.d * take * adr(p.i));
                        if take > 0. && p.half.is_none() && p.d * ((if p.d > 0. { h[t] } else { l[t] }) - target) >= 0. {
                            let q = if p.d * (x.o[t] - target) >= 0. { x.o[t] } else { target };
                            if take_half { p.half = Some((t, q)); pos = Some(p); } else { out.push(close_out(p, t, q, "target", "close", false)); }
                        } else { pos = Some(p); }
                    }
                }
                if let Some(p) = pos.take() {
                    let why = if cover { Some(("higher closing high", x.o[t])) }
                        else if p.d * (c[t] - p.stop) < 0. { Some(("close beyond the doji", x.c[t])) }
                        else if p.d > 0. && c[t] < l[t - 1] && (any_exit || at(t, -1.)) { Some(("lower closing low", x.c[t])) }
                        else { None };
                    match why { Some((w, px)) => out.push(close_out(p, t, px, w, if cover { "open" } else { "close" }, false)), None => pos = Some(p) }
                }
                cover = pos.as_ref().is_some_and(|p| p.d < 0. && c[t] > h[t - 1]);
                if !next_open && reverse && pos.as_ref().is_some_and(|p| at_bar.is_some_and(|s| s.0 != p.d)) {
                    if let Some(p) = pos.take() { out.push(close_out(p, t, x.c[t], "opposite signal", "close", false)); cover = false; }
                }
                if !next_open && pos.is_none() { pos = enter(x.c[t]); level_now = None; }
            }
            if let Some(p) = pos { out.push(close_out(p, to, x.c[to], "open", "close", true)); }
            out
        }
        "jpcppt_cot" => {
            let (Some(cl), Some(cs), Some(sl), Some(ss), Some(nl), Some(ns)) = (x.series(COT_SERIES[0]), x.series(COT_SERIES[1]), x.series(COT_SERIES[2]), x.series(COT_SERIES[3]), x.series(COT_SERIES[4]), x.series(COT_SERIES[5])) else { return vec![] };
            let mirror = g("mirror") >= 0.5;
            hold_while(x, from, to, |i| {
                if ![cl[i], cs[i], sl[i], ss[i], nl[i], ns[i]].iter().all(|v| v.is_finite()) { return 0.; }
                if sl[i] > ss[i] && cl[i] > cs[i] && ns[i] >= 2. * nl[i] { 1. }
                else if sl[i] < ss[i] && cl[i] < cs[i] && nl[i] >= 2. * ns[i] { if mirror { -1. } else { 1. } }
                else { 0. }
            }, "condition ended")
        }
        "jpcppt_line_hold" => {
            let (k, window, near) = (g("k").round().max(1.) as usize, g("window").round().max(2.) as usize, g("near") / 100.);
            // the line of side d on bar i as (anchor, corrective point), once the corrective point is known
            let line = |i: usize, d: f64| -> Option<(usize, usize)> {
                let v = if d > 0. { &l } else { &h };
                let a = (i + 1 - window..=i).fold(i + 1 - window, |m, j| if d * (v[m] - v[j]) > 0. { j } else { m });
                let b = (a + 1..i.saturating_sub(k)).find(|&j| d * (v[j] - v[a]) > 0. && swing(v, j, k, d < 0.))?;
                Some((a, b))
            };
            let value = |(a, b): (usize, usize), i: usize, d: f64| { let v = if d > 0. { &l } else { &h }; snap(v[a] + (v[b] - v[a]) * (i - a) as f64 / (b - a) as f64) };
            let mut out = vec![];
            let mut cur: Option<(Trade, (usize, usize))> = None;
            for i in from.max(window)..=to {
                let sig = [1.0f64, -1.0].into_iter().find_map(|d| {
                    let ln = line(i, d)?;
                    let v = value(ln, i, d);
                    let touch = d * ((if d > 0. { l[i] } else { h[i] }) - v) <= near * v.abs() && d * (c[i] - v) > 0.;
                    (touch && (ln.1..i).all(|j| d * (c[j] - value(ln, j, d)) >= 0.)).then_some((d, ln))
                });
                if let Some((mut t, ln)) = cur.take() {
                    let why = if t.dir * (c[i] - value(ln, i, t.dir)) < 0. { Some("line broken") } else if sig.is_some_and(|s| s.0 != t.dir) { Some("opposite line") } else { None };
                    match why { Some(w) => { t.exit_i = i; t.exit_px = x.c[i]; t.signal_i = i; t.reason = w.into(); out.push(t); } None => cur = Some((t, ln)) }
                }
                if let (None, Some((d, ln))) = (&cur, sig) { cur = Some((trade(d, i, x.c[i]), ln)); }
            }
            if let Some((mut t, _)) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
            out
        }
        "jpcppt_channel_fail" => {
            let (len, width, stay) = (g("len").round().max(2.) as usize, g("width"), g("stay").round().max(1.) as usize);
            let mut out = vec![];
            let mut cur: Option<(Trade, f64)> = None;
            for i in from.max(len + stay + 21)..=to {
                if let Some((mut t, support)) = cur.take() {
                    if c[i] > support { t.exit_i = i; t.exit_px = x.c[i]; t.signal_i = i; t.reason = "back above the channel".into(); out.push(t); continue; }
                    cur = Some((t, support));
                    continue;
                }
                let first = i + 1 - stay - len;
                let top = h[first..first + len].iter().fold(f64::MIN, |a, &v| a.max(v));
                let support = l[first..first + len].iter().fold(f64::MAX, |a, &v| a.min(v));
                let adr = (first - 10..first).map(|j| h[j] - l[j]).sum::<f64>() / 10.;
                if top - support <= width * adr + 1e-9 && c[first - 1] > c[first - 21] && c[first + len..=i].iter().all(|&v| v < support) {
                    cur = Some((trade(-1., i, x.c[i]), support));
                }
            }
            if let Some((mut t, _)) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
            out
        }
        "jpcppt_gap_band" => {
            let (m, dist) = (g("n").round().max(2.) as usize, g("dist"));
            let mut out = vec![];
            let mut cur: Option<Trade> = None;
            for i in from.max(m).max(10)..=to {
                let avg = snap(c[i + 1 - m..=i].iter().sum::<f64>() / m as f64);
                if let Some(mut t) = cur.take() {
                    if t.dir * (c[i] - avg) >= 0. { t.exit_i = i; t.exit_px = x.c[i]; t.signal_i = i; t.reason = "back at the average".into(); out.push(t); } else { cur = Some(t); continue; }
                }
                let adr = (i - 10..i).map(|j| h[j] - l[j]).sum::<f64>() / 10.;
                if (c[i] - avg).abs() >= dist * adr - 1e-9 && c[i] != avg { cur = Some(trade((avg - c[i]).signum(), i, x.c[i])); }
            }
            if let Some(mut t) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
            out
        }
        "jpcppt_three_up" => {
            let hold = g("hold").round().max(1.) as usize;
            let mut out = vec![];
            let mut cur: Option<Trade> = None;
            for i in from.max(10)..=to {
                if let Some(mut t) = cur.take() {
                    let why = if c[i] < o[i] && c[i] < l[i - 1] { Some("down bar under the prior low") } else if i >= t.legs[0].i + hold { Some("time") } else { None };
                    match why { Some(w) => { t.exit_i = i; t.exit_px = x.c[i]; t.signal_i = i; t.reason = w.into(); out.push(t); continue; } None => cur = Some(t) }
                }
                if cur.is_some() || !(i - 2..=i).all(|j| c[j] > o[j]) || !(i - 7..=i - 3).all(|j| c[j] < o[j]) { continue; }
                let range = (i - 10..i).map(|j| h[j] - l[j]).sum::<f64>() / 10.;
                if (l[i] - level(i, 1.)).abs() <= 0.05 * range + 1e-9 { cur = Some(trade(1., i, x.c[i])); }
            }
            if let Some(mut t) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
            out
        }
        _ => {
            let (near, series, need_stoch) = (g("near") / 100., g("series").round().max(1.) as usize, g("stoch") >= 0.5);
            let pp: Vec<f64> = (0..n).map(|i| (h[i] + l[i] + c[i]) / 3.).collect();
            let avg = |i: usize, m: usize| snap(pp[i + 1 - m..=i].iter().sum::<f64>() / m as f64);
            let (k, d) = stoch_kd(x);
            let hook = hooks(&k, &d);
            let mut out = vec![];
            let mut cur: Option<Trade> = None;
            // side of the 3-day against the 5-day average, the longest run of falls / rises since the last cross, the last hook
            let (mut side, mut fall, mut rise, mut down, mut up, mut last_hook) = (0.0f64, 0usize, 0usize, 0usize, 0usize, 0i8);
            for i in 1..=to {
                fall = if c[i] < c[i - 1] { fall + 1 } else { 0 };
                rise = if c[i] > c[i - 1] { rise + 1 } else { 0 };
                down = down.max(fall);
                up = up.max(rise);
                if hook[i] != 0 { last_hook = hook[i]; }
                if i < 4 { continue; }
                let gap = avg(i, 3) - avg(i, 5);
                if gap == 0. { continue; }
                let now = gap.signum();
                if side != 0. && now != side {
                    if i >= from {
                        if let Some(mut t) = cur.take_if(|t| t.dir != now) { t.exit_i = i; t.exit_px = x.c[i]; t.signal_i = i; t.reason = "averages crossed back".into(); out.push(t); }
                        let had = if now > 0. { down } else { up };
                        let lv = level(i, now);
                        if cur.is_none() && had >= series && (c[i] - lv).abs() <= near * lv.abs() && (!need_stoch || last_hook as f64 == now) { cur = Some(trade(now, i, x.c[i])); }
                    }
                    down = fall;
                    up = rise;
                }
                side = now;
            }
            if let Some(mut t) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
            out
        }
    }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from > to || to >= x.r.len() { return None; }
    if id.starts_with("jpfxc_") { return Some(forex(id, x, from, to, p)); }
    if id.starts_with("jpcgt_") {
        let d = params(id)?;
        let g = |k: &str| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or_else(|| d.iter().find(|q| q.key == k).map_or(0., |q| q.def));
        let u = |k: &str| g(k).round().max(1.) as usize;
        return Some(match id {
            "jpcgt_p3t" => p3t(x, from, to, if g("tf") < 30. { 15 } else { 60 }, g("weekly") >= 0.5, g("stoch") >= 0.5),
            "jpcgt_fri1030" => fri1030(x, from, to),
            "jpcgt_ma_test" => ma_test(x, from, to, g("cross").round() as usize, u("valid"), g("close") >= 0.5, g("pivot") >= 0.5),
            "jpcgt_star_engulf" => star_engulf(x, from, to, u("bars"), u("trail"), g("mirror") >= 0.5),
            "jpcgt_pillar" => pillar(x, from, to, u("n"), u("window"), g("side")),
            _ => return None,
        });
    }
    if crate::intraday_ep::K6_SPY.contains(&id) { return Some(person_day(id, x, from, to, p)); }
    if !matches!(id, "jpcppt_ppma_close" | "jpcppt_comas") { return Some(cct(id, x, from, to, p)); }
    let n = p.get("n").copied().unwrap_or(3.).round().max(1.) as usize;
    let prior = p.get("prior").copied().unwrap_or(0.) >= 0.5;
    let on = |k: &str| p.get(k).copied().unwrap_or(0.) >= 0.5;
    let (confirm, closes, april) = (id == "jpcppt_ppma_close" && on("confirm"), id == "jpcppt_comas" && on("closes"), id == "jpcppt_comas" && on("april"));
    let n = if closes { 5 } else { n };
    let c = &x.c;
    let pp: Vec<f64> = (0..c.len()).map(|i| (r4(x.h[i]) + r4(x.l[i]) + r4(c[i])) / 3.).collect();
    // average of n pivots ending today (or ending yesterday with prior)
    let ma: Vec<f64> = (0..c.len()).map(|i| { let e = if prior { i } else { i + 1 }; if e < n { f64::NAN } else { snap(pp[e - n..e].iter().sum::<f64>() / n as f64) } }).collect();
    let two: Vec<f64> = (0..c.len()).map(|i| if i == 0 { f64::NAN } else { snap((r4(c[i]) + r4(c[i - 1])) / 2.) }).collect();
    let one: Vec<f64> = pp.iter().map(|&v| snap(v)).collect();
    let close: Vec<f64> = c.iter().map(|&v| r4(v)).collect();
    let line: &[f64] = if closes { &two } else if id == "jpcppt_comas" { &one } else { &close };
    // +1 / -1 by line above / below the average, kept on ties; None until the first difference
    let mut st: Vec<Option<i8>> = vec![None; c.len()];
    let mut s = None;
    for i in 0..c.len() {
        if ma[i].is_finite() && line[i].is_finite() && line[i] != ma[i] {
            let now = if line[i] > ma[i] { 1 } else { -1 };
            if !confirm || (i > 0 && if now > 0 { r4(c[i]) > r4(x.h[i - 1]) } else { r4(c[i]) < r4(x.l[i - 1]) }) { s = Some(now); }
        }
        st[i] = s;
    }
    let why = if id == "jpcppt_comas" { "pivot crossed its average" } else { "close crossed the pivot average" };
    let mut out = vec![];
    let mut cur: Option<Trade> = None;
    for i in from.max(1)..=to {
        if april && x.r[i].date.get(5..7) == Some("04") {
            if let Some(mut t) = cur.take() { t.exit_i = i; t.exit_px = c[i]; t.signal_i = i; t.reason = "April".into(); out.push(t); }
            continue;
        }
        let (Some(a), Some(b)) = (st[i], st[i - 1]) else { continue };
        if a == b { continue; }
        if let Some(mut t) = cur.take() { t.exit_i = i; t.exit_px = c[i]; t.signal_i = i; t.reason = why.into(); out.push(t); }
        cur = Some(trade(a as f64, i, c[i]));
    }
    if let Some(mut t) = cur { t.exit_i = to; t.exit_px = c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
    Some(out)
}

/// +1 where bar j is a swing low (lowest of j-k..=j+k, ties lose), -1 for a swing high; known from bar j+k on.
fn swing(v: &[f64], j: usize, k: usize, high: bool) -> bool {
    j >= k && j + k < v.len() && (j - k..=j + k).all(|m| m == j || if high { v[j] > v[m] } else { v[j] < v[m] })
}

fn forex(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let schema = params(id).unwrap();
    let g = |key: &str| p.get(key).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == key).unwrap().def);
    let (o, h, l, c, n) = (&x.o, &x.h, &x.l, &x.c, x.r.len());
    // signal[i] = (dir, stop, target) for an entry decided at the close of bar i
    let mut sig: Vec<Option<(f64, f64, f64)>> = vec![None; n];
    let k = if id == "jpfxc_equal_opposite" { 0 } else { g("k").round().max(1.) as usize };
    match id {
        "jpfxc_equal_opposite" => {
            let adr_n = g("adr").round().max(1.) as usize;
            let pip = match crate::futures::ctx_market(x) {
                Some(m) if m.sym == "&6J" => 0.000001,
                Some(m) if m.sym.starts_with("&6") => 0.0001,
                Some(m) => m.tick,
                None => 0.01,
            };
            let piv = crate::books::bdfx::weekly_pivots(x);
            for i in adr_n.max(1)..n {
                let Some(lv) = piv[i] else { continue };
                let (a, b) = (c[i - 1] - o[i - 1], c[i] - o[i]);
                if a * b >= 0. || a.abs().min(b.abs()) < g("equal") * a.abs().max(b.abs()) - 1e-9 * c[i].abs() { continue; }
                let adr = (i - adr_n..i).map(|j| h[j] - l[j]).sum::<f64>() / adr_n as f64;
                let (dir, ext, levels) = if b > 0. { (1., l[i].min(l[i - 1]), &lv[0..3]) } else { (-1., h[i].max(h[i - 1]), &lv[4..7]) };
                if levels.iter().any(|v| (ext - v).abs() <= g("near") * adr) { sig[i] = Some((dir, ext - dir * g("pips") * pip, c[i] + dir * adr)); }
            }
        }
        "jpfxc_line_div" => {
            let len = g("stoch").round().max(1.) as usize;
            let raw: Vec<f64> = (0..n).map(|i| {
                if i + 1 < len { return f64::NAN; }
                let hi = h[i + 1 - len..=i].iter().cloned().fold(f64::MIN, f64::max);
                let lo = l[i + 1 - len..=i].iter().cloned().fold(f64::MAX, f64::min);
                if hi > lo { 100. * (c[i] - lo) / (hi - lo) } else { 50. }
            }).collect();
            let st: Vec<f64> = (0..n).map(|i| if i < 2 { f64::NAN } else { (raw[i] + raw[i - 1] + raw[i - 2]) / 3. }).collect();
            for (dir, peak, trough) in [(-1., h, l), (1., l, h)] {
                let (mut peaks, mut troughs, mut used): (Vec<usize>, Vec<usize>, usize) = (vec![], vec![], usize::MAX);
                for i in k..n {
                    let j = i - k;
                    if swing(peak, j, k, dir < 0.) { peaks.push(j); }
                    if swing(trough, j, k, dir > 0.) { troughs.push(j); }
                    if i < 2 || peaks.len() < 2 || troughs.len() < 2 { continue; }
                    let (p1, p2) = (peaks[peaks.len() - 2], peaks[peaks.len() - 1]);
                    let (t1, t2) = (troughs[troughs.len() - 2], troughs[troughs.len() - 1]);
                    // higher high with a lower stochastic (sell); lower low with a higher stochastic (buy)
                    let diverge = (peak[p1] - peak[p2]) * dir > 0. && (st[p2] - st[p1]) * dir > 0.;
                    // the line must slope with the old trend
                    if !diverge || used == p2 || (trough[t1] - trough[t2]) * dir <= 0. { continue; }
                    if (p2 + 1..=i).any(|m| (peak[p2] - c[m]) * dir > 0.) { continue; }
                    let line = |m: usize| trough[t2] + (trough[t2] - trough[t1]) / (t2 - t1) as f64 * (m as f64 - t2 as f64);
                    let beyond = |m: usize| (c[m] - line(m)) * dir > 0.;
                    // p.166: %K (raw) and %D both beyond 80 (20) since the first peak, then both closed back inside
                    let level = if dir < 0. { 80. } else { 20. };
                    let out80 = |v: f64| (level - v) * dir > 0.;
                    let back = |v: f64| (v - level) * dir > 0.;
                    let turned = (p1..=i).find(|&m| out80(raw[m]) && out80(st[m])).is_some_and(|m| (m + 1..=i).any(|m2| back(raw[m2]) && back(st[m2])));
                    if turned && i > t2 + 1 && beyond(i) && beyond(i - 1) && !beyond(i - 2) && (c[i] - c[i - 1]) * dir > 0. {
                        sig[i] = Some((dir, peak[p2] - dir * g("ticks").max(1.) * x.market_tick(), f64::NAN));
                        used = p2;
                    }
                }
            }
        }
        _ => {
            let pp: Vec<f64> = (0..n).map(|i| (h[i] + l[i] + c[i]) / 3.).collect();
            for (dir, a_v, b_v) in [(-1., h, l), (1., l, h)] {
                let (mut a, mut ab, mut used): (Option<usize>, Option<(usize, usize)>, usize) = (None, None, usize::MAX);
                for i in k.max(2)..n {
                    let j = i - k;
                    if swing(a_v, j, k, dir < 0.) { a = Some(j); }
                    if swing(b_v, j, k, dir > 0.) { if let Some(a) = a { if a < j { ab = Some((a, j)); } } }
                    let Some((ia, ib)) = ab else { continue };
                    if used == ib { continue; }
                    // C = the far point of the rally since B
                    let cx = (ib + 1..=i).map(|m| a_v[m]).fold(f64::NAN, |v: f64, y| if v.is_nan() || (v - y) * dir > 0. { y } else { v });
                    let (av, bv) = (a_v[ia], b_v[ib]);
                    let ratio = (cx - bv) / (av - bv);
                    let avg = (pp[i] + pp[i - 1] + pp[i - 2]) / 3.;
                    if (ratio - g("ratio")).abs() <= g("tol") && (c[i] - b_v[i - 1]) * dir > 0. && (c[i] - avg) * dir > 0. && (bv - c[i]) * dir > 0. {
                        sig[i] = Some((dir, cx, cx + dir * g("ext") * (av - bv).abs()));
                        used = ib;
                    }
                }
            }
        }
    }
    let next_open = id == "jpfxc_equal_opposite" && g("next_open") >= 0.5;
    let bars = if id == "jpfxc_line_div" { g("bars").round().max(0.) as usize } else { 0 };
    let (mut out, mut cur): (Vec<Trade>, Option<(Trade, f64, f64)>) = (vec![], None);
    for i in from..=to {
        if let Some((mut t, stop, target)) = cur.take() {
            let d = t.dir;
            let entry = t.legs[0].i;
            let mut exit = None;
            if i > entry || t.entry_kind == "open" {
                if id == "jpfxc_fib_reject" {
                    // close-only stop, resting target
                    if (o[i] - target) * d >= 0. { exit = Some((o[i], "target (open)")); }
                    else if ((if d > 0. { h[i] } else { l[i] }) - target) * d >= 0. { exit = Some((target, "target")); }
                    else if (stop - c[i]) * d > 0. { exit = Some((c[i], "close beyond C")); }
                } else if bars == 0 {
                    let adverse = if d > 0. { l[i] } else { h[i] };
                    let far = if d > 0. { h[i] } else { l[i] };
                    if (stop - o[i]) * d >= 0. { exit = Some((o[i], "stop (open)")); }
                    else if (stop - adverse) * d >= 0. { exit = Some((stop, "stop")); }
                    else if target.is_finite() && (o[i] - target) * d >= 0. { exit = Some((o[i], "target (open)")); }
                    else if target.is_finite() && (far - target) * d >= 0. { exit = Some((target, "target")); }
                } else if i >= entry + bars { exit = Some((c[i], "time exit")); }
                if exit.is_none() && id == "jpfxc_line_div" && sig[i].is_some_and(|s| s.0 != d) { exit = Some((c[i], "opposite signal")); }
            }
            match exit {
                Some((px, why)) => { t.exit_i = i; t.exit_px = px; t.signal_i = i; t.reason = why.into(); out.push(t); }
                None => cur = Some((t, stop, target)),
            }
        }
        if cur.is_none() {
            // an entry at the next open uses yesterday's signal
            let s = if next_open { if i > from { sig[i - 1] } else { None } } else { sig[i] };
            let Some((dir, stop, target)) = s else { continue };
            if next_open {
                let mut t = trade(dir, i, o[i]);
                t.entry_kind = "open";
                // the entry day can already stop out or reach the target
                let (adverse, far) = if dir > 0. { (l[i], h[i]) } else { (h[i], l[i]) };
                let hit = if (stop - adverse) * dir >= 0. { Some((if (stop - o[i]) * dir >= 0. { o[i] } else { stop }, "stop")) }
                    else if (far - target) * dir >= 0. { Some((if (o[i] - target) * dir >= 0. { o[i] } else { target }, "target")) } else { None };
                match hit { Some((px, why)) => { t.exit_px = px; t.signal_i = i; t.reason = why.into(); out.push(t); } None => cur = Some((t, stop, target)) }
            } else {
                cur = Some((trade(dir, i, c[i]), stop, target));
            }
        }
    }
    if let Some((mut t, ..)) = cur { t.exit_i = to; t.exit_px = c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalogue_admits_exactly_the_reviewed_ids() {
        let live: Vec<_> = catalogue().into_iter().filter(|d| d.status == Status::Live).map(|d| d.id).collect();
        assert_eq!(live, REVIEWED);
    }

    // Expected trades of the two swing cards come from the independent reference authors/conv-1123/K1/jpfxc_ref.py.
    fn rows(b: &[(f64, f64, f64, f64)]) -> Vec<crate::Row> {
        // weekdays from Monday 1990-01-01, so every five rows are one week
        b.iter().enumerate().map(|(i, &(o, h, l, c))| { let d = i / 5 * 7 + i % 5; crate::Row { ticker: "X".into(), date: format!("1990-{:02}-{:02}", d / 28 + 1, d % 28 + 1), open: o, high: h, low: l, close: c, volume: None } }).collect()
    }
    fn closes(c: &[f64]) -> Vec<crate::Row> { rows(&c.iter().map(|&c| (c, c + 1., c - 1., c)).collect::<Vec<_>>()) }
    fn trades(id: &str, r: &[crate::Row], p: &Params) -> Vec<(f64, usize, f64, usize, f64)> {
        let x = Ctx::new(r, r, &[]);
        run(id, &x, 0, r.len() - 1, p).unwrap().iter().map(|t| (t.dir, t.legs[0].i, t.legs[0].px, t.exit_i, t.exit_px)).collect()
    }
    #[test]
    fn equal_and_opposite_pair_at_weekly_s1_buys_the_close() {
        // week 1 gives P 105, S1 100; bars 6 and 7 are equal bodies with the low 100.1; the target is one average range
        let mut b = vec![(105., 110., 100., 105.); 5];
        b.extend([(105., 106., 104., 105.), (103., 103.2, 100.1, 101.), (101., 103.2, 100.2, 103.), (104., 111., 103., 108.)]);
        let t = trades("jpfxc_equal_opposite", &rows(&b), &[("adr".to_string(), 5.)].into_iter().collect());
        assert_eq!(t.len(), 1, "{t:?}");
        assert!(t[0].0 == 1. && t[0].1 == 7 && t[0].2 == 103. && t[0].3 == 8 && (t[0].4 - 110.02).abs() < 1e-9, "{t:?}");
    }
    #[test]
    fn line_break_after_divergence_sells_and_stops_at_the_peak() {
        let c = [100., 102., 104., 105., 106., 107., 108., 105., 102., 98., 94., 91., 88., 85., 88., 91., 94., 97., 95., 93., 91., 89., 86., 89., 93., 97., 101., 106., 110., 107., 104., 100., 97., 100., 103., 104., 106., 109., 112., 114., 116., 113., 110., 107., 105., 102., 98., 102., 106., 110., 114., 119., 123., 128., 132., 130., 126., 123., 119., 116.];
        assert_eq!(trades("jpfxc_line_div", &closes(&c), &Params::new()), vec![(-1., 44, 105., 51, 119.)]);
    }
    #[test]
    fn line_break_needs_stochastics_back_from_80() {
        // same swings, every high raised: %K cannot reach 80, so no sale
        let c = [100., 102., 104., 105., 106., 107., 108., 105., 102., 98., 94., 91., 88., 85., 88., 91., 94., 97., 95., 93., 91., 89., 86., 89., 93., 97., 101., 106., 110., 107., 104., 100., 97., 100., 103., 104., 106., 109., 112., 114., 116., 113., 110., 107., 105., 102., 98., 102., 106., 110., 114., 119., 123., 128., 132., 130., 126., 123., 119., 116.];
        let b: Vec<_> = c.iter().map(|&c| (c, c + 30., c - 1., c)).collect();
        assert!(trades("jpfxc_line_div", &rows(&b), &Params::new()).is_empty());
    }
    #[test]
    fn rejection_sells_only_with_the_close_still_above_b() {
        let c = [100., 97., 94., 91., 88., 85., 81., 79., 75., 77., 79., 82., 86., 83., 79., 75., 71., 67., 68., 69., 71., 74., 71., 68., 66., 63., 66., 68., 70., 72., 74., 76., 76., 76., 75., 74.];
        assert_eq!(trades("jpfxc_fib_reject", &closes(&c), &Params::new()), vec![(-1., 22, 71., 31, 76.)]);
    }
}

// Instrument admission: Person 2026-10-24 block, moved from instrument_policy.rs on 31 Oct 2026 (lane ST).
// Admission only for the module REVIEWED lists (authors/person/admission/SOURCE-CONTRACT.md); kept in one block to merge.
// Runs on actual indices, ETFs and stocks, US and India (index_etf_or_stock, nifty50 basket, declared application).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| matches!(def.book,"jpcppt"|"jpfxc"|"hcta") && !crate::intraday_ep::K6_SPY.contains(&def.id) /* the jpcppt day trades come in by the intraday block */ && (crate::books::jperson::reviewed(def.id) || crate::books::hcta::reviewed(def.id)),
    label: "John L. Person shows the pivot rules on forex, futures and stock charts, and the Commodity Trader's Almanac trades S&P 500 futures; index, ETF and stock runs (US and India) on daily bars are a declared application, not the author's test. Cash-index shorts are hypothetical exposure.",
    basis: "John L. Person, Candlestick and Pivot Point Trading Triggers (2007) p.161-174: close or pivot crossing the three-day pivot average, stop and reverse; Hirsch & Person, Commodity Trader's Almanac 2010 p.126-127: the four S&P 500 calendar trades (Nth trading day, fixed hold). Reviewed in authors/person/admission/SOURCE-CONTRACT.md with independent chronological ledgers. Close fills; no costs; the book's futures results are not reproduced.",
};

#[cfg(test)]
mod jpcgt_tests {
    use super::*;
    #[test]
    fn p3t_buys_after_harami_at_s1_and_sells_at_r1() {
        let bar = |m: u16, o: f64, h: f64, l: f64, c: f64| crate::intraday::Bar1 { m, o, h, l, c };
        // hour 1 black down to S1 = 99, hour 2 harami, entry at hour 3 open, target R1 = 103
        let day = [bar(570, 101., 101., 99., 99.2), bar(630, 99.5, 100., 99.4, 99.8), bar(690, 100., 103.5, 99.9, 103.)];
        assert_eq!(p3t_day(&day, 60, vec![], (99., 103.), false), vec![(1., 100., 103., "target")]);
    }
}
