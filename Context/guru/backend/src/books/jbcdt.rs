//! Jake Bernstein, "The Compleat Day Trader: Trading Systems, Strategies, Timing Indicators, and Analytical Methods"
//! (McGraw-Hill, 1995). Book id `jbcdt`. Source: the author's chapter files (Chap01-24 .doc/.rtf; chapter 17 is missing
//! from the set), printed page numbers embedded in the text. Transcription and checks: library/jbcdt/.
//! Almost every method in this book runs on 5- to 30-minute bars; only the gap-open (GO) day trade is a daily-bar rule.
use super::jb624::{bar_path, finish, getp, mark_open, new_trade, stop_fill};
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "jbcdt";
const BERN_PATH: &str = "A|Minute path on the vault's 1-minute file, session-aligned bars; market orders fill at the next bar's open, stops and limits at their level or the minute's open when it opens through; resting orders and positions end with the day; a minute that fills an entry and reaches its stop counts as stopped. SPY only (NIFTY futures not offered until a reference run): the book traded S&P futures, so these runs are a declared application.";
/// R4 #1057 cards (lane K2): minute runs on SPY (NIFTY FUT1 only after the reference), never cash-index minutes.
pub const K2: &[&str] = &["jbcdt_gap_dgo", "jbcdt_rsi", "jbcdt_mom_roc", "jbcdt_cbo", "jbcdt_oc_osc", "jbcdt_cc", "jbcdt_ma_sr", "jbcdt_so_cross",
    "jbcdt_so_2575", "jbcdt_pop_trail", "jbcdt_rsi_ma", "jbcdt_keyrev", "jbcdt_mac_scalp"];

macro_rules! def {
    ($id:expr, $name:expr, $group:expr, $dir:expr, $status:expr, $rules:expr, $notes:expr) => {
        StrategyDef { id: $id, name: $name, group: $group, session: 0, dir: $dir, status: $status, needs_volume: false,
            needs_vix: false, needs_series: &[], book: BOOK, rules: $rules, notes: $notes, claim: None }
    };
}

pub fn catalogue() -> Vec<StrategyDef> {
    use Status::{Live, NeedsData, NotTestable};
    vec![
        def!("jbcdt_gap_go", "Gap open (GO) day trade · $2,500 S&P stop", "Ch.6 · Gaps, Gaps, Gaps", "Long/Short", Live,
            &["F|\"An opening gap occurs when today's opening price is either greater than yesterday's high price or less than yesterday's low price\" (p.56)",
              "E|\"If a lower opening price gap occurs, then you will place an order to buy once the market has come back up and penetrated the previous day's low by a given number of ticks ... a buy stop ... two ticks above the low of the previous day which would be 408.10 (408.00 + 0.10)\" (p.58-59); sell mirrored two ticks below yesterday's high (p.60-61)",
              "X|\"You will use a stop loss either at a predetermined dollar amount or several ticks below the day's low ... I prefer the money management dollar stop loss\"; \"a stop loss of as much as $2500 in S&P futures (500 points) is preferable\" (p.59-60): 5.00 S&P points from the entry",
              "X|\"both the gap lower buy trade and gap higher sell trade are closed out by the end of the trading session\" (p.62)",
              "X|[intraday wave 2b] Default p.path=1: real SPX 1-minute bars decide the entry fill (at the level, or the minute's open when it opened through it) and whether the 5.00-point stop from the fill was reached after it. Fill minute that also reaches the stop: filled then stopped, unless it opened beyond the stop, then stopped only if it closed beyond it [convention]. SPX only (the book's fixed S&P points and 2 ticks of 0.05; no conversion is invented); from 2014, where SPX daily opens are real. p.path=0 = the old daily bar path [Not from the book]."],
            "Two ticks = 0.10 S&P points as in the book's example. Points kept on every index (instrument swap only). Entry-day stop counted along the bar path (open, nearer extreme, other extreme, close). The alternative 'several ticks below the day's low at the time of the fill' needs intraday data. [Unstated choices, honest count 4 (R4 #400/#408)] (1) stop = 5.00 S&P points from entry (reading of the $2500/500-point text); (2) 1-minute path default instead of daily bar path; (3) fill minute reaching the stop counts as filled then stopped unless opened beyond; (4) 2 ticks = 0.10 points, SPX only from 2014."),
        def!("jbcdt_gap_dgo", "Delayed gap open (DGO)", "Ch.6 · Gaps, Gaps, Gaps", "Long/Short", Live,
            &["E|\"If at the end of the first hour of trading the buy stop has not been elected ... If the current price is higher than the opening price by two ticks after the end of the first hour of trading, you will enter the long position at market\"; else \"a buy stop two ticks above the current high of the day\" (p.64-65); sell mirrored (p.65-66)",
              "X|\"a stop loss several ticks below the low of the day at the time you are filled\" (p.65); gap trades are closed by the end of the session (p.62)",
              "A|Read: gap = open below yesterday's low (short: above the high); GO stop two ticks beyond that level works in the first hour; unfilled: at the hour's last minute close at least two ticks past the open = market at the next minute's open, else a stop two ticks beyond the day's extreme so far. One unit a day; out at the close.", BERN_PATH],
            "Lane K2 (R4 #1057, D001159). [Choices] (1) protective stop 2 ticks beyond the day's extreme at the fill (the book's dollar stop has no value here); (2) \"several ticks\" = 2; (3) a first-hour close less than two ticks past the open takes the stop branch (p.64-65). No costs in the vault's run."),
        def!("jbcdt_pop", "Intraday stochastic POP (14-bar slow stochastic, 75/25, 5-minute bars)", "Ch.5 · Intraday Stochastics", "Long/Short", Live,
            &["F|\"Using a 14-period slow stochastic indicator, a buy signal will be triggered when percent K is at 75 percent or higher at the end of the period you are using\" (p.48); \"I prefer either 5- or 10-minute data\" (p.49). Slow %K = fast %D, slow %D = a moving average of slow %K, \"usually 3-period smoothed\" with the smoothed moving average SM = (previous sum - previous average + price) / period, first value a plain average (Appendix p.220-222)",
              "E|\"you will be buying immediately upon that 5- or 10-minute posting. Your buy will always be at the market\" (p.49); the sell \"once percent K falls below 25 percent after first having been above it\" (p.51); after an exit, %K under 75 and back to 75 or higher at a later bar's end: \"Simply enter a long position again\" (p.51)",
              "X|\"exit your position at the market as soon as percent K and percent D have crossed one another at the end of your 5- or 10-minute segment\" (p.49); \"Exit of the SP sell will be at the market once percent K and percent D have crossed\"; \"You must be out of your SP trade by the end of the day\" (p.51)",
              "A|Read: 5-minute bars (p.bar = 10 is the author's other choice); fast %K(14) on the bar's close, high and low (50 when the 14-bar range is 0), slow %K and %D = 3-bar smoothed averages (Appendix p.221); one continuous bar series across days. A buy = slow %K at or above 75 at a bar's close after a close below it; a sell = %K below 25 after a close at or above it; both fill at the next bar's open; the exit = the first bar close after the fill at which %K and %D have changed sides, filled at the next bar's open; out at the day's last 5-minute close; a signal on the day's last bar is dropped [Declared reading]. The optional 'risk management stop loss' has no value and is not modelled; the hit-and-run units (100 S&P points) and the aggressive SP (an unspecified close trailing stop, p.53-54) are variations, not this card.", "A|Minute path: market orders fill at the next bar's open (its first minute's open); a limit fills at its level, or at the minute's open when the minute opens through it; the bars are built from the vault's 1-minute file (intraday_ep::day_bars, session-aligned) [convention]. SPY, SPX, NIFTY 50 and NIFTYBANK: the book traded S&P and other futures, so these runs are a declared application; cash-index shorts are hypothetical."],
            "Lane K55 (decision #230). The author: 'more of a method than a solid mechanical system' (p.55); the stated rules are complete, so it is coded with the readings labelled. The daily-bar POP of the 6-2-4 report is jb624_pop. No costs in the vault's run. [Unstated choices, honest count 6 (R4 #400/#408)] (1) 5-minute bars default (p.bar=10 other); (2) fast %K 50 when 14-bar range is 0; (3) buy = slow %K at/above 75 at a close after a close below it; sell mirror; (4) both fill at next bar's open; (5) exit = first bar close where %K and %D changed sides, filled next open; (6) out at day's last bar close; last-bar signal dropped; continuous series."),
        def!("jbcdt_mac", "Intraday MAC (two 5-minute bars outside the channel, buy the channel midpoint)", "Ch.7 · Support and Resistance: the MAC", "Long/Short", Live,
            &["F|The channel = a moving average of highs (MAH) and of lows (MAL) (p.74-75); the lengths are printed only on Figures 7-1/7-5: a 10-period average of highs and an 8-period average of lows (the same 10/8 simple averages as the 6-2-4 report p.32, 'daily or weekly or intraday')",
              "F|\"If, at any time after market opening or on market opening, the market develops two successive 5-minute price bars completely above the top of the channel (i.e., above the moving average of the high), then the trend is presumed to be up\" (p.78); two bars completely below the MAL = down; \"take your direction from the very last signal. This signal may have occurred the day before\" (p.80)",
              "E|With the bullish bias: buy at the MAL (LBP, conservative), the midpoint (MBP) or the MAH (HBP, aggressive): \"Most traders are better off calculating the midpoint of the MAC by adding the MAL and the MAH and dividing by 2 ... you will want to maintain resting orders at the MBP\" (p.78); short mirror at the MSP (p.78-80)",
              "X|\"If you enter a long position on a decline to the LBP, then you can exit if there are two consecutive bars outside the MAL, which would, of course, constitute a sell signal ... A happy medium is buying at the MBP ... I prefer to use technical action in the form of a reversing signal to exit my trades as opposed to the use of a dollar risk stop loss\" (p.81); \"you will be out of your trades by the end of the day ... get out either MOC\" (p.82)",
              "A|Read: 5-minute bars, MAH = simple 10-bar average of highs, MAL = simple 8-bar average of lows, 'completely above' = the bar's low above the MAH (below: the high under the MAL), one continuous bar series, the bias carried across days. While the bias holds and no position is open, a buy limit at the bar's MBP works through the next bar (short: a sell limit at the MSP); the opposite two-bar signal exits at the next bar's open, and the new bias's limit works in that bar; out at the day's last 5-minute close; trades per day unlimited (p.80) [Declared reading]. p.level 0 = LBP/USP, 1 = HBP/LSP (the author's other two entry levels). The dollar stop ('varies from market to market') and the trailing stop ('Do not use a trailing stop loss until you show a reasonable profit', no amount) are not modelled.", "A|Minute path: market orders fill at the next bar's open (its first minute's open); a limit fills at its level, or at the minute's open when the minute opens through it; the bars are built from the vault's 1-minute file (intraday_ep::day_bars, session-aligned) [convention]. SPY, SPX, NIFTY 50 and NIFTYBANK: the book traded S&P and other futures, so these runs are a declared application; cash-index shorts are hypothetical."],
            "Lane K55 (decision #230). The author: 'a trading method and not a system' (p.83); the stated rules are complete with the readings labelled. Daily MAC versions: jb624_mac*. No costs in the vault's run. [Unstated choices, honest count 8 (R4 #400/#408)] (1) 'completely above' = bar's low above MAH (below: high under MAL); (2) one continuous bar series, bias carried across days; (3) buy limit at MBP works through the next bar only; (4) opposite two-bar signal exits at next bar's open and new bias limit works that bar; (5) out at the day's last 5-minute close; (6) trades per day unlimited; (7) default entry level (MBP; p.level for LBP/HBP); (8) dollar and trailing stop not modelled."),
        def!("jbcdt_rsi", "RSI 25/75 cross-back (9-period, 30-minute)", "Ch.8 · Wilder's RSI", "Long/Short", Live,
            &["E|\"When RSI drops to 25 or lower and then turns back above 25 you buy and use a stop loss either under the lowest most recent low or a risk management stop loss\"; sell mirrored; \"you can vary the values\" (p.92); Fig. 8-7: 9-period RSI on 30-minute S&P, 15 and 85",
              "X|A stop under the latest low (above the latest high for a sale) or a money stop (p.92, 1a/1b).",
              "A|Read: the stated 25/75 levels on the figure's RSI(9), 30-minute bars (p.lower/upper for the figure's 15/85); buy at the next open after RSI closes back above the lower level; stop under the lowest low since RSI reached it; the opposite signal reverses; out at the day's last close.", BERN_PATH],
            "Lane K2 (R4 #1057, D001159). [Choices] (1) length 9 and 30-minute bars of Fig. 8-7 with the text's 25/75 (the figure draws 15/85); (2) price stop, not the money stop; (3) stop exactly at the excursion's extreme; (4) the opposite signal reverses. Out at the day's last close. No costs in the vault's run."),
        def!("jbcdt_mom_roc", "Momentum / ROC (21) crossing its 18-bar average", "Ch.9-10 · Momentum, Rate of Change", "Long/Short", Live,
            &["E|\"by buying and selling when MOM crosses above and below its MA line\" (p.95: 18-period MA of the 21-period MOM; p.101 the same for ROC)",
              "X|The opposite signal reverses the position; out at the day's last close.",
              "A|Read: 10-minute bars (the figures); 21-bar momentum (p.roc = 1: rate of change) and its simple 18-bar average; a cross at a close reverses at the next open (the opposite cross is the exit); out at the day's last close.", BERN_PATH],
            "Lane K2 (R4 #1057, D001159). [Choices] (1) 10-minute bars; (2) flat at the close. No costs in the vault's run."),
        def!("jbcdt_cbo", "14-bar channel breakout, stop and reverse (10-minute)", "Ch.11 · Intraday Channel Breakout", "Long/Short", Live,
            &["E|\"a buy signal will occur when the high of the current bar exceeds the highest high of the previous 14 price bars by x number of ticks. In most cases the x is defined as one or two ticks\" (p.107-108); sell mirrored",
              "X|\"Risk or stop loss can be defined in many ways, or the system can be used as a reversing system\" (p.108)",
              "A|Read: 10-minute bars (Fig. 11-3's S&P test); buy stop one tick above the highest high and sell stop one tick below the lowest low of the last 14 completed bars, working through the next bar; stop and reverse; out at the day's last close. A minute that reaches both while flat trades neither.", BERN_PATH],
            "Lane K2 (R4 #1057, D001159). [Choices] (1) one tick; (2) 10-minute bars; (3) reversing system, no money stop; (4) flat at the close. No costs in the vault's run."),
        def!("jbcdt_oc_osc", "Open/close oscillator (8 opens, 18 closes, 10-minute)", "Ch.13 · A Unique Oscillator", "Long/Short", Live,
            &["E|\"a smoothed moving average of the opening prices consisting of 6 to 10 periods on 5-, 10-, 15-, or 20-minute data\", closes \"12 to 24 periods\"; \"When the MA of the close crosses over the MA of the open, a buy is signaled\", and below, a sell (p.125)",
              "X|\"You may use O/C signals in the opposite direction to reverse positions\"; \"you will want to be out of all trades by the end of the day\" (p.126)",
              "A|Read: 10-minute bars; smoothed averages (appendix) of 8 opens and 18 closes; a cross at a close reverses at the next open; out at the day's last close.", BERN_PATH],
            "Lane K2 (R4 #1057, D001159). [Choices] (1) lengths 8 and 18 (middle of the printed ranges); (2) 10-minute bars; (3) no crossover threshold. No costs in the vault's run."),
        def!("jbcdt_ctod", "Critical time of day (CTOD): 5-minute close beyond the first two hours' closes", "Ch.20 · CTOD", "Long/Short", Live,
            &["F|\"Plot the 5-minute closing prices for the first 2 hours of trading regardless of market ... The price used is the last price, not the intraday high or low price\" (p.186); \"the highest price will be used as a buying breakout point, whereas the lowest price will be used as a selling breakout point\" (p.188)",
              "E|\"An upper breakout and buy signal will occur when prices have had a 5-minute 'close' (i.e., plot) above the highest 5-minute closing plot established during the first 2 hours. You will then buy at the market using a 5-minute closing stop loss below the lowest closing 5-minute plot of the first 2 hours\"; sell mirrored (p.188)",
              "X|\"You will use a trailing stop loss which consists of a 5-minute close below the lowest 5-minute close of each previous hour for longs and above the highest 5-minute close of the previous hour for short positions\"; \"You will exit positions either by the end of the day or by being stopped out\" (p.188); \"CTOD can give two signals each day, a buy and a sell, or it may ... give no signals whatsoever\" (p.190)",
              "A|Read: session-aligned 5-minute bars; the window = the bars ending within the first 120 minutes of the session (p.window 60/90 = the author's 'Experiment with different time frames such as 1 hour, or 1½ hours', p.188). 'Buy at the market' = the next bar's open after the signal close; a closing stop acts on a 5-minute close and fills at the next bar's open; 'previous hour' = the last completed hour counted from the session open (bars ending at open+60, +120, ...); the stop = the window's lowest close (short: highest), raised to each completed hour's lowest close and never lowered (trailing); at most one buy and one sell a day; a stop-out that is also the opposite breakout reverses at that open; out at the day's last 5-minute close; a signal on the day's last bar is dropped [Declared reading]. The 'exceptions later on' promised on p.186 never appear; the money-management stop and the two-unit scaling are alternatives, not this card.", "A|Minute path: market orders fill at the next bar's open (its first minute's open); a limit fills at its level, or at the minute's open when the minute opens through it; the bars are built from the vault's 1-minute file (intraday_ep::day_bars, session-aligned) [convention]. SPY, SPX, NIFTY 50 and NIFTYBANK: the book traded S&P and other futures, so these runs are a declared application; cash-index shorts are hypothetical."],
            "Lane K55 (decision #230). The author: 'a method, it is not a system, although it is systematic and has the potential to be used as a system' (p.186). No costs in the vault's run. [Unstated choices, honest count 8 (R4 #400/#408)] (1) session-aligned 5-minute bars; window = bars ending within first 120 minutes; (2) buy at market = next bar's open; (3) closing stop acts on a 5-minute close, fills at next bar's open; (4) 'previous hour' = last completed hour counted from session open; (5) stop raised to each hour's lowest close and never lowered; (6) at most one buy and one sell a day; (7) stop-out that is also opposite breakout reverses at that open; (8) signal on the day's last bar dropped; out at last 5-minute close."),
        def!("jbcdt_cc", "Five consecutive closes, reverse (5-minute)", "Ch.18 · Consecutive Closes", "Long/Short", Live,
            &["E|\"If a 5 CCU buy signal is being used, then you buy the fifth higher consecutive close. You hold the position with a predetermined stop loss or you exit the long and reverse to short when you get a CCD sell signal\" (p.171)",
              "X|\"Close out and reverse positions when a reversing signal has occurred or at the end of the day\" (p.174)",
              "A|Read: 5-minute closes, one continuous series; the fifth higher close in a row buys at the next open, the fifth lower sells; out at the day's last close.", BERN_PATH],
            "Lane K2 (R4 #1057, D001159). [Choices] (1) count 5 both sides (the text's example); (2) 5-minute bars (the figures); (3) reverse, not the trailing stop the summary prefers (p.173-174); (4) no protective stop (no value given). No costs in the vault's run."),
        def!("jbcdt_ma_sr", "Dual moving average 3/24 as support / resistance", "Ch.4 · Moving Averages", "Long/Short", Live,
            &["E|Trend = the last crossover of a dual moving average (e.g. 3/24, an 8:1 ratio); buy on a decline to the longer average, sell short on a rally to it (p.40-42)",
              "X|\"close out positions by the end of the day\"; protect with a stop loss, money or technical (p.42)",
              "A|Read: 5-minute bars, simple 3 and 24 bar averages of closes; while the short one is above and the close above the long one, a buy limit at the long average works through the next bar (short mirrored); stop fixed at the fill; out at the day's last close.", BERN_PATH],
            "Lane K2 (R4 #1057, D001159). [Choices] (1) 5-minute bars; (2) simple averages; (3) limit at the last completed bar's average; (4) stop 2 ticks under the lower of the day's low and the limit, so just 2 ticks under the limit whenever the day has stayed above it (mirrored for a sale). No costs in the vault's run."),
        def!("jbcdt_so_cross", "Slow stochastic %K / %D crossover (14, 5-minute)", "Ch.5 · Intraday Stochastics", "Long/Short", Live,
            &["E|Buy when slow %K crosses above %D, sell when it crosses below, on 5- to 30-minute bars (p.37, p.45-47)",
              "X|The opposite signal reverses the position; out at the day's last close.",
              "A|Read: slow stochastic as in jbcdt_pop (14, 3-bar smoothed averages), 5-minute bars (p.bar = 10); a cross at a close reverses at the next open; out at the day's last close.", BERN_PATH],
            "Lane K2 (R4 #1057, D001159). [Choices] (1) 5-minute bars; (2) stop and reverse, no money stop. No costs in the vault's run."),
        def!("jbcdt_so_2575", "Slow stochastic 75 / 25 cross-back (14, 5-minute)", "Ch.5 · Intraday Stochastics", "Long/Short", Live,
            &["E|Wait for the indicator to reach 75 and close back below it to sell (and reverse); at 25 or lower and back above to buy (p.46-47)",
              "X|The opposite signal reverses the position; out at the day's last close.",
              "A|Read: slow %K (14, 3-bar smoothed), 5-minute bars (p.bar = 10): at or above 75 then a close below sells; at or below 25 then above buys; next open; stop and reverse; out at the day's last close.", BERN_PATH],
            "Lane K2 (R4 #1057, D001159). [Choices] (1) 5-minute bars; (2) stop and reverse, no money stop. No costs in the vault's run."),
        def!("jbcdt_pop_trail", "Stochastic POP with half-hour trailing close stop", "Ch.5 · Intraday Stochastics", "Long/Short", Live,
            &["E|The POP entries (p.48-51)",
              "X|\"use a close trailing stop which will follow up your position preferably every half hour or more frequently\" (p.53-54)",
              "A|Read: POP entries (jbcdt_pop); no %K/%D exit: a close below the lowest close of the last completed half hour (raised, never lowered) exits at the next open; short mirrored; out at the day's last close.", BERN_PATH],
            "Lane K2 (R4 #1057, D001159). [Choices] (1) 5-minute bars; (2) half hours counted from the session open; (3) stop = that half hour's extreme close. No costs in the vault's run."),
        def!("jbcdt_rsi_ma", "RSI(14) against its own 9-bar average (10-minute)", "Ch.8 · Wilder's RSI", "Long/Short", Live,
            &["E|\"When RSI falls below its first derivative, sell short\"; \"When RSI goes above its first derivative, then buy\", at the end of the bar; the reversal signal may be the stop (p.92-93)",
              "X|The opposite signal reverses the position; out at the day's last close.",
              "A|Read: RSI(14) (the length of Figs 8-3 to 8-5, p.89-91) and its simple 9-bar average on 10-minute bars; a cross at a close reverses at the next open; out at the day's last close.", BERN_PATH],
            "Lane K2 (R4 #1057, D001159). [Choices] (1) average length 9 (Fig. 8-5); (2) 10-minute bars; (3) reversing signal as the stop, not the dollar stop. No costs in the vault's run."),
        def!("jbcdt_keyrev", "Intraday key reversal bar (5-minute)", "Ch.12 · Traditional Methods", "Long/Short", Live,
            &["E|\"A key reversal up occurs when a market trades below the low of its last price bar, above the high of its last price bar, and closes above the close of its last price bar\"; down mirrored (p.117)",
              "X|Not printed: the book gives no exit (read below as the opposite reversal).",
              "A|The book prints the pattern only, no stop and no exit. Read: 5-minute bars; enter at the next open; the opposite reversal reverses; stop at the reversal bar's far end; out at the day's last close.", BERN_PATH],
            "Lane K2 (R4 #1057, D001159). [Choices] (1) 5-minute bars; (2) a stop at the reversal bar's extreme; (3) exit on the opposite reversal; (4) stop exactly at the extreme. No costs in the vault's run."),
        def!("jbcdt_mac_scalp", "5/4 MAC scalp: buy the channel low, sell the channel high", "Ch.14 · Scalping the Markets", "Long/Short", Live,
            &["E|\"I recommend instead using 5 units of the high and 4 units of the low\"; buy the low of the channel and exit at the high in an up trend, mirrored in a down trend (p.134)",
              "X|\"a stop loss under the MAL by several ticks may be used\" (p.82); trend = two bars wholly outside the channel (p.78)",
              "A|Read: 5-minute bars; bias as jbcdt_mac; a buy limit at the last bar's 4-average of lows works through the next bar, target the 5-average of highs; short mirrored; the opposite bias exits at the next open; out at the day's last close. The sideways two-way variant has no definition of sideways and is not coded.", BERN_PATH],
            "Lane K2 (R4 #1057, D001159). [Choices] (1) stop 2 ticks beyond the entry limit; (2) target = the other side as of the last bar; (3) a limit works one bar. No costs in the vault's run."),
        def!("jbcdt_keydates", "Key seasonal dates and daily seasonals", "Ch.16 · Seasonality", "Long/Short", NotTestable("entries need a timing confirmation the book never defines (\"do not buy unless timing confirms the direction of the move\", p.150); the S&P daily seasonal listings (Fig. 16-8, pp.154-156) cover only Aug 9 to Nov 30 from 6-8 years of data"),
            &["F|\"Percentage of time up close 75 percent of the time or more\" (p.150)", "E|\"do not buy unless timing confirms the direction of the move\" (p.150)"], ""),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "jbcdt_gap_go" => ("jbcdt_gap", "Gap trades (Compleat Day Trader)", "GO · $2,500 stop, exit on the close"),
        "jbcdt_gap_dgo" => ("jbcdt_gap", "Gap trades (Compleat Day Trader)", "Delayed GO"),
        "jbcdt_pop" => ("jbcdt_intraday", "Compleat Day Trader intraday methods", "Stochastic POP 5-minute"),
        "jbcdt_mac" => ("jbcdt_intraday", "Compleat Day Trader intraday methods", "MAC 5-minute midpoint"),
        "jbcdt_rsi" => ("jbcdt_intraday", "Compleat Day Trader intraday methods", "RSI cross-back 30-minute"),
        "jbcdt_mom_roc" => ("jbcdt_intraday", "Compleat Day Trader intraday methods", "MOM/ROC with MA"),
        "jbcdt_cbo" => ("jbcdt_intraday", "Compleat Day Trader intraday methods", "14-bar channel breakout"),
        "jbcdt_oc_osc" => ("jbcdt_intraday", "Compleat Day Trader intraday methods", "Open/close oscillator"),
        "jbcdt_ctod" => ("jbcdt_intraday", "Compleat Day Trader intraday methods", "CTOD 5-minute"),
        "jbcdt_cc" => ("jbcdt_intraday", "Compleat Day Trader intraday methods", "Consecutive closes"),
        "jbcdt_ma_sr" => ("jbcdt_intraday", "Compleat Day Trader intraday methods", "MA 3/24 support"),
        "jbcdt_so_cross" => ("jbcdt_intraday", "Compleat Day Trader intraday methods", "Stochastic cross"),
        "jbcdt_so_2575" => ("jbcdt_intraday", "Compleat Day Trader intraday methods", "Stochastic 75/25"),
        "jbcdt_pop_trail" => ("jbcdt_intraday", "Compleat Day Trader intraday methods", "POP, trailing stop"),
        "jbcdt_rsi_ma" => ("jbcdt_intraday", "Compleat Day Trader intraday methods", "RSI vs its average"),
        "jbcdt_keyrev" => ("jbcdt_intraday", "Compleat Day Trader intraday methods", "Key reversal"),
        "jbcdt_mac_scalp" => ("jbcdt_intraday", "Compleat Day Trader intraday methods", "MAC 5/4 scalp"),
        "jbcdt_keydates" => ("jbcdt_seasonal", "Key seasonal dates", "Not testable"),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(match id {
        "jbcdt_gap_go" => vec![p("pa", "Penetration beyond yesterday's low/high (points; 2 ticks)", 0.1, 0., 2., 0.05), p("stop", "Stop loss (points; $2,500 at $500 per point)", 5., 1., 20., 0.5),
            p("pen1012", "1 = the book's optimum penetration (p.145): 10 ticks for longs, 12 for shorts (0.50 / 0.60 points) instead of p.pa", 0., 0., 1., 1.),
            p("path", "1 = real 1-minute bars (default; SPX only; days without minute data make no trade), 0 = [Not from the book] daily bar path", 1., 0., 1., 1.)], // intraday wave 2b
        // intraday EP block (K55)
        "jbcdt_ctod" => vec![p("window", "Opening window (minutes; the book's 2 hours, 60/90 the author's alternatives)", 120., 60., 120., 30.)],
        "jbcdt_pop" => vec![p("bar", "Bar size (minutes; 5 default, 10 the author's other choice)", 5., 5., 10., 5.), p("len", "Stochastic length (bars)", 14., 2., 50., 1.),
            p("upper", "Buy at or above (%K)", 75., 50., 95., 5.), p("lower", "Sell below (%K)", 25., 5., 50., 5.),
            p("trail", "Exit: 0 = %K/%D cross, 1 = half-hour trailing close stop (p.53-54; compared on SPY only)", 0., 0., 1., 1.)],
        "jbcdt_gap_dgo" => vec![p("ticks", "Ticks beyond the level", 2., 1., 5., 1.)],
        "jbcdt_rsi" => vec![p("bar", "Bar size (minutes)", 30., 5., 30., 5.), p("len", "RSI length", 9., 2., 30., 1.), p("lower", "Lower level", 25., 5., 40., 5.), p("upper", "Upper level", 75., 60., 95., 5.)],
        "jbcdt_mom_roc" => vec![p("bar", "Bar size (minutes)", 10., 5., 30., 5.), p("roc", "0 = momentum, 1 = rate of change", 0., 0., 1., 1.)],
        "jbcdt_cbo" | "jbcdt_oc_osc" | "jbcdt_rsi_ma" => vec![p("bar", "Bar size (minutes)", 10., 5., 30., 5.)],
        "jbcdt_cc" | "jbcdt_ma_sr" | "jbcdt_so_cross" | "jbcdt_so_2575" | "jbcdt_pop_trail" | "jbcdt_keyrev" | "jbcdt_mac_scalp" =>
            vec![p("bar", "Bar size (minutes)", 5., 5., 30., 5.)],
        "jbcdt_mac" => vec![p("mah", "Average of highs (bars)", 10., 2., 50., 1.), p("mal", "Average of lows (bars)", 8., 2., 50., 1.),
            p("level", "Entry level inside the channel: 0 = LBP/USP, 0.5 = MBP/MSP (default), 1 = HBP/LSP", 0.5, 0., 1., 0.5),
            p("bar", "Bar length, minutes (10 = Bernstein 2002 p.164-165)", 5., 5., 30., 5.), p("signal", "In at the two-bar signal instead of the channel limit (0/1, same source)", 0., 0., 1., 1.)],
        _ => return None,
    })
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if crate::intraday_ep::id(id) && id.starts_with("jbcdt_") { // intraday EP block (K55)
        if to >= x.c.len() || from > to { return Some(vec![]); }
        let g = |k: &str| getp(id, p, k);
        let u = |k: &str| g(k).round().max(1.0) as usize;
        return Some(match id {
            "jbcdt_ctod" => ctod(x, from, to, g("window").round() as u16),
            "jbcdt_pop" if g("trail") >= 0.5 => bars("jbcdt_pop_trail", x, from, to, u("bar") as u16, [u("len") as f64, g("upper"), g("lower")]),
            "jbcdt_pop" => pop(x, from, to, u("bar") as u16, u("len"), g("upper"), g("lower")),
            "jbcdt_gap_dgo" => dgo(x, from, to, g("ticks")),
            "jbcdt_rsi" => bars(id, x, from, to, u("bar") as u16, [u("len") as f64, g("lower"), g("upper")]),
            "jbcdt_mom_roc" => bars(id, x, from, to, u("bar") as u16, [g("roc"), 0.0, 0.0]),
            "jbcdt_pop_trail" => bars(id, x, from, to, u("bar") as u16, [14.0, 75.0, 25.0]),
            i if K2.contains(&i) => bars(id, x, from, to, u("bar") as u16, [0.0; 3]),
            _ => mac(x, from, to, u("mah"), u("mal"), g("level"), u("bar") as u16, g("signal") >= 0.5),
        });
    }
    if id != "jbcdt_gap_go" || to >= x.c.len() || from > to {
        return if id.starts_with("jbcdt_") && params(id).is_some() { Some(vec![]) } else { None };
    }
    let (pa, sl) = (getp(id, p, "pa"), getp(id, p, "stop"));
    let (pl, ps) = if getp(id, p, "pen1012") >= 0.5 { (0.5, 0.6) } else { (pa, pa) };
    let mut out = Vec::new();
    for i in from.max(1)..=to {
        let (d, lvl) = if x.o[i] < x.l[i - 1] { (1.0, x.l[i - 1] + pl) } else if x.o[i] > x.h[i - 1] { (-1.0, x.h[i - 1] - ps) } else { continue };
        // ---- intraday wave 2b block: real SPX 1-minute bars (path = 1, default)
        if getp(id, p, "path") >= 0.5 {
            use crate::intraday::{stop_entry_day_at, Level};
            let Some(mut b) = crate::intraday_w2b::day(x, i) else { continue };
            // R4 #897: a level equal to the minute's high or low is touched (float levels): relative tolerance 1e-9
            for z in &mut b { z.h += z.h * 1e-9; z.l -= z.l * 1e-9; }
            let (b, lvl) = crate::intraday::gapped_entry(x, i, &b, d, lvl);
            let b = crate::intraday::from_entry(b, crate::intraday::late_bar(i)); // R4 #1077 (2)
            let Some((_, px, st, at, xat)) = stop_entry_day_at(b, 0, &[Level { up: d > 0.0, px: lvl }], &|_, f| Some(Level { up: d < 0.0, px: f - d * sl })) else { continue };
            let t = new_trade(d, i, px, "stop", i - 1);
            let t = match st { Some(xp) => finish(t, i, xp, i, "Stop loss ($2,500)"), None => finish(t, i, x.c[i], i, "End of day") };
            out.push(crate::intraday::filled(&x.r[i].ticker, t, at, xat)); // R4 #725
            continue;
        }
        // ---- end intraday wave 2b block ----
        let Some(px) = stop_fill(x, i, d, lvl) else { continue };
        let stop = px - d * sl;
        let path = bar_path(x, i);
        let k = (0..4).find(|&k| (path[k] - lvl) * d >= 0.0).unwrap_or(0);
        let t = new_trade(d, i, px, "stop", i - 1);
        out.push(if (k..4).any(|m| (path[m] - stop) * d <= 0.0) { finish(t, i, stop, i, "Stop loss ($2,500)") } else { finish(t, i, x.c[i], i, "End of day") });
    }
    mark_open(&mut out, None, x, to);
    Some(out)
}

// ---- intraday EP block (lane K55, 5 Nov 2026, decision #230; authors/titles-1030/K55.tsv)
// Compleat Day Trader I methods on N-minute bars built from the vault's 1-minute file (n1intra::series over
// intraday_ep::day_bars, session-aligned), one continuous series across days (EP2). Independent check: K55w/k55_ref.py.
use crate::intraday_ep::Book;

/// CTOD (ch.20, p.186-190): the first `win` minutes' highest / lowest 5-minute close; a later close beyond it buys / sells at
/// the next open, once per side a day; closing stops (window extreme, trailed to each completed hour's extreme close) fill
/// at the next open; out at the day's last close.
fn ctod(x: &Ctx, from: usize, to: usize, win: u16) -> Vec<Trade> {
    let b = super::n1intra::series(x, from, to, 5);
    let mut bk = Book::default();
    let mut k0 = 0;
    while k0 < b.len() {
        let k1 = (k0..b.len()).find(|&k| b[k].last).unwrap_or(b.len() - 1);
        let (day, open) = (&b[k0..=k1], b[k0].open);
        k0 = k1 + 1;
        let w: Vec<f64> = day.iter().filter(|z| z.s <= open + win).map(|z| z.c).collect();
        if w.is_empty() { continue; }
        let h2 = w.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let l2 = w.iter().copied().fold(f64::INFINITY, f64::min);
        let (mut lo, mut hi) = (vec![f64::INFINITY; 8], vec![f64::NEG_INFINITY; 8]); // each hour's lowest / highest close
        let (mut used_l, mut used_s, mut stop, mut pend_exit, mut pend) = (false, false, f64::NAN, false, 0.0);
        for z in day {
            bk.at(&x.r[z.i].ticker, z.m[0].m, crate::intraday_ep::Fill::Open);
            if pend_exit { bk.exit(z.i, z.o, "closing stop"); pend_exit = false; }
            if pend != 0.0 { bk.enter(pend, z.i, z.o, "open", "breakout"); stop = if pend > 0.0 { l2 } else { h2 }; pend = 0.0; }
            let hr = ((z.s - 1 - open) / 60) as usize;
            let d = bk.dir();
            if d != 0.0 && hr >= 1 && hr - 1 < 8 {
                let prev = if d > 0.0 { lo[hr - 1] } else { hi[hr - 1] };
                if prev.is_finite() { stop = if d > 0.0 { stop.max(prev) } else { stop.min(prev) }; }
            }
            if hr < 8 { lo[hr] = lo[hr].min(z.c); hi[hr] = hi[hr].max(z.c); }
            if z.last { bk.at(&x.r[z.i].ticker, z.m[z.m.len() - 1].m, crate::intraday_ep::Fill::Close); bk.exit(z.i, z.c, "end of day"); break; }
            if z.s <= open + win { continue; }
            if (d > 0.0 && z.c < stop) || (d < 0.0 && z.c > stop) { pend_exit = true; }
            if z.c > h2 && !used_l && d <= 0.0 { pend = 1.0; used_l = true; } else if z.c < l2 && !used_s && d >= 0.0 { pend = -1.0; used_s = true; }
        }
    }
    bk.out
}

/// Stochastic POP (ch.5, p.47-55; Appendix p.220-222): slow %K / %D (3-bar smoothed averages of the fast %K) on n-minute
/// bars; %K reaching `up` buys, falling under `lo` sells, at the next open; a %K/%D cross at a close exits at the next open;
/// out at the day's last close.
fn pop(x: &Ctx, from: usize, to: usize, n: u16, len: usize, up: f64, lo: f64) -> Vec<Trade> {
    let b = super::n1intra::series(x, from, to, n);
    let fast: Vec<f64> = (0..b.len()).map(|k| if k + 1 < len { f64::NAN } else {
        let w = &b[k + 1 - len..=k];
        let hh = w.iter().map(|z| z.h).fold(f64::NEG_INFINITY, f64::max);
        let ll = w.iter().map(|z| z.l).fold(f64::INFINITY, f64::min);
        if hh > ll { 100.0 * (b[k].c - ll) / (hh - ll) } else { 50.0 } }).collect();
    let sk = crate::connors::wilder(&fast, 3); // CQG smoothed average (Appendix p.221) = Wilder's, seeded with a plain mean
    let sd = crate::connors::wilder(&sk, 3);
    let mut bk = Book::default();
    let (mut pend_exit, mut pend) = (false, 0.0);
    for k in 0..b.len() {
        let z = &b[k];
        bk.at(&x.r[z.i].ticker, z.m[0].m, crate::intraday_ep::Fill::Open);
        if pend_exit { bk.exit(z.i, z.o, "%K/%D cross"); pend_exit = false; }
        if pend != 0.0 { bk.enter(pend, z.i, z.o, "open", "reverse"); pend = 0.0; }
        if z.last { bk.at(&x.r[z.i].ticker, z.m[z.m.len() - 1].m, crate::intraday_ep::Fill::Close); bk.exit(z.i, z.c, "end of day"); continue; }
        if k == 0 || !sd[k - 1].is_finite() { continue; }
        let mut d = bk.dir();
        if d != 0.0 && (sk[k] > sd[k]) != (sk[k - 1] > sd[k - 1]) { pend_exit = true; d = 0.0; }
        if sk[k] >= up && sk[k - 1] < up && d != 1.0 { pend = 1.0; } else if sk[k] < lo && sk[k - 1] >= lo && d != -1.0 { pend = -1.0; }
    }
    bk.out
}

/// MAC (ch.7, p.74-86): 10-bar average of highs / 8-bar average of lows on 5-minute bars; two successive bars wholly
/// outside the channel set the bias; with no position a limit at `lvl` of the channel (0.5 = midpoint) works through the next
/// bar; the opposite signal exits at the next open; out at the day's last close.
fn mac(x: &Ctx, from: usize, to: usize, nh: usize, nl: usize, lvl: f64, tf: u16, at_signal: bool) -> Vec<Trade> {
    use crate::intraday::{first_touch, Level, Touch};
    let b = super::n1intra::series(x, from, to, tf);
    // plain window sums (no running sum: over ~500k 5-minute bars its rounding drift moves the limit level by ~1e-7 and can flip
    // an exact touch of a minute's low, K55w/cmp_dump.txt)
    let avg = |v: Vec<f64>, n: usize| -> Vec<f64> { (0..v.len()).map(|k| if k + 1 < n { f64::NAN } else { v[k + 1 - n..=k].iter().sum::<f64>() / n as f64 }).collect() };
    let mah = avg(b.iter().map(|z| z.h).collect(), nh);
    let mal = avg(b.iter().map(|z| z.l).collect(), nl);
    let mut bk = Book::default();
    let (mut bias, mut up_run, mut dn_run, mut pend_exit, mut lim) = (0.0, 0usize, 0usize, false, None::<(f64, f64)>);
    let mut pend_entry = 0.0; // at_signal (R4 #1266 row 5583): in at the open after the bar that completes the signal
    for k in 0..b.len() {
        let z = &b[k];
        bk.at(&x.r[z.i].ticker, z.m[0].m, crate::intraday_ep::Fill::Open);
        if pend_exit { bk.exit(z.i, z.o, "MAC reversing signal"); pend_exit = false; }
        if pend_entry != 0.0 { bk.enter(pend_entry, z.i, z.o, "open", "reverse"); pend_entry = 0.0; }
        if let Some((d, lv)) = lim.take() {
            // a buy limit is reached from above (touched when the low reaches it), a sell limit from below
            if let Touch::Hit { px, bar, .. } = first_touch(&z.m, 0, &[Level { up: d < 0.0, px: lv }]) { bk.at_touch(&x.r[z.i].ticker, &z.m[bar], px); bk.enter(d, z.i, px, "limit", "reverse"); }
        }
        // strictly outside the channel (jb624::mac's definition; a tie within float noise touches the line)
        let above = z.l - mah[k] > 1e-9 * mah[k].abs();
        let below = mal[k] - z.h > 1e-9 * mal[k].abs();
        up_run = if above { up_run + 1 } else { 0 };
        dn_run = if below { dn_run + 1 } else { 0 };
        let was = bias;
        if up_run >= 2 && bias != 1.0 { bias = 1.0; } else if dn_run >= 2 && bias != -1.0 { bias = -1.0; }
        if at_signal && bias != was && !z.last { pend_entry = bias; }
        if z.last { bk.at(&x.r[z.i].ticker, z.m[z.m.len() - 1].m, crate::intraday_ep::Fill::Close); bk.exit(z.i, z.c, "end of day"); } else if bk.dir() != 0.0 && bk.dir() != bias { pend_exit = true; }
        if !at_signal && bias != 0.0 && mah[k].is_finite() && mal[k].is_finite() && (bk.dir() == 0.0 || pend_exit) {
            lim = Some((bias, if bias > 0.0 { mal[k] + lvl * (mah[k] - mal[k]) } else { mah[k] - lvl * (mah[k] - mal[k]) }));
        }
    }
    bk.out
}
// ---- end intraday EP block

#[cfg(test)]
pub(crate) mod k55_tests {
    use crate::connors::{Ctx, Params};
    pub(crate) fn minutes(name: &str, days: &[(&str, Vec<String>)]) -> &'static crate::intraday::Minutes {
        let dir = std::env::temp_dir().join(format!("k55{name}{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (mut body, mut idx) = (String::from("Date,Time,Open,High,Low,Close\n"), String::from("Date,offset,bytes\n"));
        for (d, lines) in days {
            let start = body.len();
            for l in lines { body.push_str(&format!("{d},{l}\n")); }
            idx.push_str(&format!("{d},{start},{}\n", body.len() - start));
        }
        std::fs::write(dir.join("T.m1.csv"), &body).unwrap();
        std::fs::write(dir.join("T.m1idx.csv"), &idx).unwrap();
        Box::leak(Box::new(crate::intraday::Minutes::load(dir.to_str().unwrap(), "T").unwrap()))
    }
    pub(crate) fn line(m: u16, o: f64, h: f64, l: f64, c: f64) -> String { format!("{:02}:{:02},{o},{h},{l},{c}", m / 60, m % 60) }
    pub(crate) fn row(d: &str, o: f64, h: f64, l: f64, c: f64) -> crate::Row { crate::Row { ticker: "T".into(), date: d.into(), open: o, high: h, low: l, close: c, volume: None } }

    /// R4 #897: the short level 7557.11 - 0.1 is 7557.009999999999 in floats; the 09:30 low of 7557.01 touches it.
    #[test]
    fn gap_go_exact_touch() {
        let r = vec![row("2020-01-02", 7550., 7557.11, 7540., 7550.), row("2020-01-03", 7558., 7559., 7557., 7558.)];
        let mut x = Ctx::new(&r, &r, &[]);
        let d2 = vec![line(570, 7558., 7558.5, 7557.01, 7558.), line(571, 7558., 7559., 7557.5, 7558.)];
        x.minutes = Some(minutes("gapgo", &[("2020-01-03", d2)]));
        let t = super::run("jbcdt_gap_go", &x, 0, 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert!((t[0].legs[0].px - 7557.01).abs() < 1e-6 && t[0].reason == "End of day", "{:?}", t[0]);
    }

    /// CTOD by hand: the first two hours close between 99 and 101 (H2 101, L2 99); the 12:00-12:05 bar closes at 102 -> buy at
    /// the next bar's open (102). The stop starts at 99 and trails to each completed hour's lowest close: 100.4 (10:30-11:30),
    /// 100.5 (11:30-12:30), 101.4 (12:30-13:30). The 13:50-13:55 bar closes 101.3 < 101.4 -> out at the next open, 101.2.
    #[test]
    fn ctod_breakout_and_hourly_trailing_closing_stop() {
        let px = |m: u16| -> f64 { let t = m - 570;
            if t < 60 { if t % 10 < 5 { 99.0 } else { 101.0 } } else if t < 120 { 100.0 + (t % 5) as f64 * 0.1 } else if t < 150 { 100.5 }
            else if t < 175 { 102.0 } else if t < 180 { 101.6 } else if t < 195 { 101.5 + (t % 5) as f64 * 0.01 } else if t < 200 { 101.4 }
            else if t < 260 { 101.45 } else if t < 265 { 101.3 } else { 101.2 } };
        let d1: Vec<String> = (570..960u16).map(|m| { let p = px(m); line(m, p, p + 0.01, p - 0.01, p) }).collect();
        let r = vec![row("2020-01-02", 1., 1., 1., 1.)];
        let mut x = Ctx::new(&r, &r, &[]);
        x.minutes = Some(minutes("ctod", &[("2020-01-02", d1)]));
        let t = super::run("jbcdt_ctod", &x, 0, 0, &Params::new()).unwrap();
        let v: Vec<(f64, f64, f64, String)> = t.iter().map(|z| (z.dir, z.legs[0].px, z.exit_px, z.reason.clone())).collect();
        assert_eq!(v, vec![(1.0, 102.0, 101.2, "closing stop".to_string())]);
    }

    /// Opening Gap by hand (10-minute bars, multi-unit): day 2 is in a daily bull trend and its first bar closes under day 1's
    /// low -> one unit at that close; the second bar places the swing buy at the first bar's high, which the third bar reaches
    /// -> a second unit; the StopPrice trail then exits both together.
    #[test]
    fn opengap_close_entry_then_second_unit_then_trail() {
        let r = vec![row("2020-01-02", 100., 101., 99., 100.5), row("2020-01-03", 98., 99., 96., 97.)];
        let mut x = Ctx::new(&r, &r, &[]);
        let flat = |a: u16, b: u16, p: f64| -> Vec<String> { (a..b).map(|m| line(m, p, p + 0.05, p - 0.05, p)).collect() };
        let mut d2 = flat(570, 580, 98.0); // bar 1 (9:30-9:40): high 98.05, close 98 < 99
        d2.extend(flat(580, 590, 97.5)); // bar 2: places buy stop at bar 1's high 98.05 for bar 3
        d2.extend(flat(590, 595, 97.6)); d2.extend(flat(595, 600, 98.3)); // bar 3 reaches 98.05: second unit at the minute's open 98.3
        d2.extend(flat(600, 610, 98.4)); d2.extend(flat(610, 960, 90.0)); // later bars fall through the trail
        x.minutes = Some(minutes("og", &[("2020-01-02", flat(570, 960, 100.5)), ("2020-01-03", d2)]));
        let t = crate::books::stad::run("stad2_opengap", &x, 0, 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!(t[0].legs.iter().map(|l| (l.i, l.px)).collect::<Vec<_>>(), vec![(1, 98.0), (1, 98.3)]);
        assert!(t[0].dir == 1.0 && t[0].exit_px == 90.0 && t[0].reason == "StopPrice trail" && t[0].entry_kind == "close", "{:?}", t[0]);
    }

    /// The reference comparison (run by hand): VAULT_US=<us_data.csv> VAULT_IDX=<idx_data.csv> VAULT_M1_DIR=<data/intraday>
    /// K55_OUT=<csv> cargo test --release k55_dump -- --ignored; then authors/titles-1030/K55w/cmp_dump.py. One line per unit.
    #[test]
    #[ignore]
    fn k55_dump() {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K55_OUT").unwrap()).unwrap());
        for (file, t) in [("VAULT_US", "SPY"), ("VAULT_US", "SPX"), ("VAULT_IDX", "NIFTY 50"), ("VAULT_IDX", "NIFTYBANK")] {
            let rows = crate::load_csv(&std::env::var(file).unwrap()).unwrap().remove(t).unwrap();
            let mut x = Ctx::new(&rows, &rows, &[]);
            x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(&std::env::var("VAULT_M1_DIR").unwrap(), t).unwrap())));
            let from = rows.partition_point(|r| r.date.as_str() < x.minutes.unwrap().first());
            for id in crate::intraday_ep::K55 {
                for z in crate::connors::run(id, &x, from, rows.len() - 1, &Params::new()).unwrap() {
                    for l in &z.legs {
                        writeln!(f, "{id},{t},{},{},{},{},{},{},{}", z.dir, rows[l.i].date, l.px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap();
                    }
                }
            }
            if t == "SPX" { // the prose's 2-point entry-bar stop option (S&P points: SPX only)
                let p = Params::from([("ebstop".to_string(), 2.0)]);
                for z in crate::connors::run("stad2_opengap", &x, from, rows.len() - 1, &p).unwrap() {
                    for l in &z.legs { writeln!(f, "stad2_opengap@eb2,{t},{},{},{},{},{},{},{}", z.dir, rows[l.i].date, l.px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap(); }
                }
            }
        }
    }
}

// ---- R4 #1057 (lane K2, 28 Dec 2026), D001159. Independent check: authors/k2-1057/ref.py.
/// What a bar's close orders for the next bar: a market order (+1 / -1, 0 = exit) with its protective stop, resting entry
/// orders (direction, level, reached from below, protective stop) and a limit target for the open position.
#[derive(Clone, Copy)]
/// `trail` moves the open position's stop (never loosens it); `tgt_off` = target this far beyond the fill price.
pub(crate) struct Plan { pub(crate) mkt: Option<f64>, pub(crate) ent: [Option<(f64, f64, bool, f64)>; 2], pub(crate) stop: f64, pub(crate) tgt: f64, pub(crate) trail: f64, pub(crate) tgt_off: f64 }
pub(crate) const NONE: Plan = Plan { mkt: None, ent: [None; 2], stop: f64::NAN, tgt: f64::NAN, trail: f64::NAN, tgt_off: f64::NAN };

pub(crate) fn run_plans(x: &Ctx, b: &[super::n1intra::Bn], mut close: impl FnMut(usize, f64) -> Plan) -> Vec<Trade> {
    use crate::intraday::{first_touch, Level, Touch};
    let mut bk = Book::default();
    let (mut plan, mut stop) = (NONE, f64::NAN);
    for (k, z) in b.iter().enumerate() {
        let t = x.r[z.i].ticker.as_str();
        bk.at(t, z.m[0].m, crate::intraday_ep::Fill::Open);
        if let Some(d) = plan.mkt {
            if d == 0.0 { bk.exit(z.i, z.o, "signal"); } else if bk.dir() != d { bk.enter(d, z.i, z.o, "open", "reverse"); stop = plan.stop; }
        }
        if bk.dir() != 0.0 && plan.trail.is_finite() {
            stop = if !stop.is_finite() { plan.trail } else if bk.dir() > 0.0 { stop.max(plan.trail) } else { stop.min(plan.trail) };
        }
        let (mut from, mut ent) = (0, plan.ent);
        while from < z.m.len() {
            let d = bk.dir();
            // (level, what): what = 0 stop, 1 target, 2 / 3 entry order
            let mut lv: Vec<(Level, usize)> = vec![];
            if d != 0.0 && stop.is_finite() { lv.push((Level { up: d < 0.0, px: stop }, 0)); }
            let tgt = match bk.pos { Some(p) if plan.tgt_off.is_finite() => p.2 + d * plan.tgt_off, _ => plan.tgt };
            if d != 0.0 && tgt.is_finite() { lv.push((Level { up: d > 0.0, px: tgt }, 1)); }
            for (j, e) in ent.iter().enumerate() { if let Some((ed, px, up, _)) = *e { if ed != d { lv.push((Level { up, px }, 2 + j)); } } }
            if lv.is_empty() { break; }
            let levels: Vec<Level> = lv.iter().map(|l| l.0).collect();
            let (what, bar, px) = match first_touch(&z.m, from, &levels) {
                Touch::Hit { k, bar, px } => (lv[k].1, bar, px),
                // order unknown inside one minute: the protective stop wins, two entry orders trade neither
                // an entry resting at the stop's own price is no unknown order: it reverses. A minute that opened past fills at its open
                Touch::Ambiguous { bar } if lv[0].1 == 0 && crate::intraday::touched(&z.m[bar], lv[0].0) => {
                    let s0 = lv[0].0;
                    let what = lv.iter().find(|l| l.1 >= 2 && l.0.up == s0.up && crate::intraday::same_px(l.0.px, s0.px)).map_or(0, |l| l.1);
                    (what, bar, crate::intraday::fill_px(&z.m[bar], s0))
                }
                Touch::Ambiguous { bar } => { from = bar + 1; continue; }
                Touch::None => break,
            };
            let m = &z.m[bar];
            bk.at_touch(t, m, px);
            from = bar + 1;
            if what < 2 {
                bk.exit(z.i, px, if what == 0 { "stop" } else { "target" });
                ent = [None; 2];
            } else {
                let (ed, _, _, s) = ent[what - 2].unwrap();
                bk.enter(ed, z.i, px, "order", "reverse");
                stop = s;
                let hit = |v: f64| if ed > 0.0 { crate::intraday::px_le(v, s) } else { crate::intraday::px_ge(v, s) };
                // filled already past the stop (opened through both): the stop is a market order at the fill, never a better price
                if s.is_finite() && hit(px) { bk.at_touch(t, m, px); bk.exit(z.i, px, "stop"); ent = [None; 2]; }
                else if s.is_finite() && hit(if ed > 0.0 { m.l } else { m.h }) { bk.at(t, m.m, crate::intraday_ep::Fill::Touch); bk.exit(z.i, s, "stop"); ent = [None; 2]; }
            }
        }
        if z.last {
            bk.at(t, z.m[z.m.len() - 1].m, crate::intraday_ep::Fill::Close);
            bk.exit(z.i, z.c, "end of day");
        }
        plan = close(k, bk.dir());
        if z.last { plan = NONE; }
    }
    bk.out
}

/// Every card of the block except DGO; `a` = the card's own numbers (RSI: length, lower, upper; MOM/ROC: kind; POP
/// trail: %K length, upper, lower).
fn bars(id: &str, x: &Ctx, from: usize, to: usize, n: u16, a: [f64; 3]) -> Vec<Trade> {
    let b = super::n1intra::series(x, from, to, n);
    let tick = x.market_tick();
    let c: Vec<f64> = b.iter().map(|z| z.c).collect();
    let o: Vec<f64> = b.iter().map(|z| z.o).collect();
    // simple average of the window; NaN until it is full (plain sums, as in mac)
    let avg = |v: &[f64], n: usize| -> Vec<f64> { (0..v.len()).map(|k| if k + 1 < n { f64::NAN } else { v[k + 1 - n..=k].iter().sum::<f64>() / n as f64 }).collect() };
    let len = if id == "jbcdt_pop_trail" { a[0] as usize } else { 14 };
    let fast: Vec<f64> = (0..b.len()).map(|k| if k + 1 < len { f64::NAN } else {
        let w = &b[k + 1 - len..=k];
        let hh = w.iter().map(|z| z.h).fold(f64::NEG_INFINITY, f64::max);
        let ll = w.iter().map(|z| z.l).fold(f64::INFINITY, f64::min);
        if hh > ll { 100.0 * (c[k] - ll) / (hh - ll) } else { 50.0 } }).collect();
    let sk = crate::connors::wilder(&fast, 3);
    // the two lines whose cross at a close is the signal
    let (u, v): (Vec<f64>, Vec<f64>) = match id {
        "jbcdt_so_cross" => (sk.clone(), crate::connors::wilder(&sk, 3)),
        "jbcdt_mom_roc" => {
            let m: Vec<f64> = (0..c.len()).map(|k| if k < 21 { f64::NAN } else if a[0] >= 0.5 { 100.0 * c[k] / c[k - 21] - 100.0 } else { c[k] - c[k - 21] }).collect();
            let s = avg(&m, 18);
            (m, s)
        }
        "jbcdt_oc_osc" => (crate::connors::wilder(&c, 18), crate::connors::wilder(&o, 8)),
        "jbcdt_rsi_ma" => { let r = crate::connors::rsi(&c, 14); let s = avg(&r, 9); (r, s) }
        "jbcdt_rsi" => { let r = crate::connors::rsi(&c, a[0] as usize); (r.clone(), r) }
        "jbcdt_ma_sr" => (avg(&c, 3), avg(&c, 24)),
        "jbcdt_mac_scalp" => (avg(&b.iter().map(|z| z.h).collect::<Vec<_>>(), 5), avg(&b.iter().map(|z| z.l).collect::<Vec<_>>(), 4)),
        _ => (sk.clone(), sk.clone()), // so_2575, pop_trail use %K alone; cbo, cc, keyrev use prices
    };
    let (mut ex_lo, mut ex_hi) = (f64::NAN, f64::NAN); // RSI excursion beyond a level
    let (mut up_run, mut dn_run, mut bias) = (0usize, 0usize, 0.0);
    let (mut day_lo, mut day_hi) = (f64::INFINITY, f64::NEG_INFINITY);
    let (mut blocks, mut trail): (Vec<(i64, f64, f64)>, f64) = (vec![], f64::NAN); // half hours: (number, lowest, highest close)
    run_plans(x, &b, |k, d| {
        let z = &b[k];
        if z.first { day_lo = f64::INFINITY; day_hi = f64::NEG_INFINITY; blocks.clear(); }
        day_lo = day_lo.min(z.l);
        day_hi = day_hi.max(z.h);
        let mut p = NONE;
        let go = |d: f64, stop: f64| Plan { mkt: Some(d), stop, ..NONE };
        match id {
            "jbcdt_cbo" => {
                if k >= 13 {
                    let w = &b[k - 13..=k];
                    let hh = w.iter().map(|z| z.h).fold(f64::NEG_INFINITY, f64::max);
                    let ll = w.iter().map(|z| z.l).fold(f64::INFINITY, f64::min);
                    p.ent = [Some((1.0, hh + tick, true, f64::NAN)), Some((-1.0, ll - tick, false, f64::NAN))];
                }
            }
            "jbcdt_cc" => {
                if k >= 1 {
                    up_run = if c[k] > c[k - 1] { up_run + 1 } else { 0 };
                    dn_run = if c[k] < c[k - 1] { dn_run + 1 } else { 0 };
                    if up_run == 5 { p = go(1.0, f64::NAN); } else if dn_run == 5 { p = go(-1.0, f64::NAN); }
                }
            }
            "jbcdt_keyrev" => {
                if k >= 1 {
                    let y = &b[k - 1];
                    if z.l < y.l && z.h > y.h {
                        if z.c > y.c { p = go(1.0, z.l); } else if z.c < y.c { p = go(-1.0, z.h); }
                    }
                }
            }
            "jbcdt_rsi" => {
                if k >= 1 && u[k - 1].is_finite() {
                    let (r, q, lo, hi) = (u[k], u[k - 1], a[1], a[2]);
                    if q <= lo && r > lo { p = go(1.0, ex_lo.min(z.l)); } else if q >= hi && r < hi { p = go(-1.0, ex_hi.max(z.h)); }
                    ex_lo = if r <= lo { if q <= lo { ex_lo.min(z.l) } else { z.l } } else { f64::NAN };
                    ex_hi = if r >= hi { if q >= hi { ex_hi.max(z.h) } else { z.h } } else { f64::NAN };
                }
            }
            "jbcdt_so_2575" => {
                if k >= 1 && sk[k - 1].is_finite() {
                    if sk[k - 1] <= 25.0 && sk[k] > 25.0 { p = go(1.0, f64::NAN); } else if sk[k - 1] >= 75.0 && sk[k] < 75.0 { p = go(-1.0, f64::NAN); }
                }
            }
            "jbcdt_pop_trail" => {
                let hr = ((z.s - 1 - z.open) / 30) as i64;
                if d == 0.0 { trail = f64::NAN; }
                if d != 0.0 {
                    if let Some(q) = blocks.iter().rev().find(|q| q.0 < hr) {
                        trail = if d > 0.0 { trail.max(q.1) } else { trail.min(q.2) }; // max / min of NaN and a number is the number
                    }
                }
                match blocks.last_mut() {
                    Some(q) if q.0 == hr => { q.1 = q.1.min(c[k]); q.2 = q.2.max(c[k]); }
                    _ => blocks.push((hr, c[k], c[k])),
                }
                let out = (d > 0.0 && c[k] < trail) || (d < 0.0 && c[k] > trail);
                if out { p.mkt = Some(0.0); trail = f64::NAN; }
                if k >= 1 && sk[k - 1].is_finite() {
                    // a fresh cross on the stop-out bar in the same direction does not cancel the exit (re-entry needs a later bar)
                    if sk[k] >= a[1] && sk[k - 1] < a[1] && d != 1.0 { p.mkt = Some(1.0); trail = f64::NAN; } else if sk[k] < a[2] && sk[k - 1] >= a[2] && d != -1.0 { p.mkt = Some(-1.0); trail = f64::NAN; }
                }
            }
            "jbcdt_ma_sr" => {
                if v[k].is_finite() {
                    use crate::intraday::{px_gt, px_lt}; // equal averages / close on the average are not above or below it (R4 #923)
                    if px_gt(u[k], v[k]) {
                        if d >= 0.0 && px_gt(c[k], v[k]) { p.ent[0] = Some((1.0, v[k], false, day_lo.min(v[k]) - 2.0 * tick)); }
                    } else if px_lt(u[k], v[k]) && px_lt(c[k], v[k]) && d <= 0.0 {
                        p.ent[0] = Some((-1.0, v[k], true, day_hi.max(v[k]) + 2.0 * tick));
                    }
                }
            }
            "jbcdt_mac_scalp" => {
                let (mah, mal) = (u[k], v[k]);
                up_run = if z.l - mah > 1e-9 * mah.abs() { up_run + 1 } else { 0 };
                dn_run = if mal - z.h > 1e-9 * mal.abs() { dn_run + 1 } else { 0 };
                if up_run >= 2 { bias = 1.0; } else if dn_run >= 2 { bias = -1.0; }
                if d != 0.0 && d != bias { p.mkt = Some(0.0); }
                if mah.is_finite() && mal.is_finite() && bias != 0.0 {
                    let (lim, up, stop) = if bias > 0.0 { (mal, false, mal - 2.0 * tick) } else { (mah, true, mah + 2.0 * tick) };
                    if d != bias { p.ent[0] = Some((bias, lim, up, stop)); }
                    p.tgt = if bias > 0.0 { mah } else { mal };
                }
            }
            _ => {
                // so_cross, mom_roc, oc_osc, rsi_ma: u crossing v
                if k >= 1 && v[k - 1].is_finite() && u[k - 1].is_finite() {
                    if u[k] > v[k] && u[k - 1] <= v[k - 1] { p = go(1.0, f64::NAN); } else if u[k] < v[k] && u[k - 1] >= v[k - 1] { p = go(-1.0, f64::NAN); }
                }
            }
        }
        p
    })
}

/// DGO (p.64-66): the gap stop works in the first hour; unfilled, market if the price is already `n` ticks past the open,
/// else a stop `n` ticks beyond the day's extreme; protective stop `n` ticks beyond the other extreme; out at the close.
fn dgo(x: &Ctx, from: usize, to: usize, n: f64) -> Vec<Trade> {
    use crate::intraday::{first_touch, Level, Touch};
    let off = n * x.market_tick();
    let mut bk = Book::default();
    for i in from.max(1)..=to {
        let d = if x.o[i] < x.l[i - 1] { 1.0 } else if x.o[i] > x.h[i - 1] { -1.0 } else { continue };
        let Some(m) = crate::intraday_w2b::day(x, i) else { continue };
        let t = x.r[i].ticker.as_str();
        let hour = crate::intraday::session_open(t, &x.r[i].date) + 60;
        let h1 = m.iter().take_while(|q| q.m < hour).count();
        if h1 == 0 { continue; }
        let far = |w: &[Bar1], side: f64| w.iter().map(|q| if side > 0.0 { q.h } else { -q.l }).fold(f64::NEG_INFINITY, f64::max) * side;
        let gap = Level { up: d > 0.0, px: if d > 0.0 { x.l[i - 1] } else { x.h[i - 1] } + d * off };
        let fill = match first_touch(&m[..h1], 0, &[gap]) {
            Touch::Hit { bar, px, .. } => Some((bar, px, false)),
            _ if h1 == m.len() => None,
            _ if (m[h1 - 1].c - x.o[i]) * d >= off - 1e-9 * x.o[i].abs() => Some((h1, m[h1].o, true)),
            _ => match first_touch(&m, h1, &[Level { up: d > 0.0, px: far(&m[..h1], d) + d * off }]) { Touch::Hit { bar, px, .. } => Some((bar, px, false)), _ => None },
        };
        let Some((j, px, market)) = fill else { continue };
        // the day's other extreme up to the fill (the fill minute counts only through its fill price)
        let ext = if j == 0 { px } else { far(&m[..j], -d) };
        let stop = if (px - ext) * d > 0.0 { ext } else { px } - d * off;
        if market { bk.at(t, m[j].m, crate::intraday_ep::Fill::Open); } else { bk.at_touch(t, &m[j], px); }
        bk.enter(d, i, px, if market { "open" } else { "stop" }, "gap");
        let hit = |v: f64| (v - stop) * d <= 0.0;
        if hit(if d > 0.0 { m[j].l } else { m[j].h }) && (!hit(m[j].o) || hit(m[j].c)) {
            bk.at(t, m[j].m, crate::intraday_ep::Fill::Touch);
            bk.exit(i, stop, "stop");
        } else if let Touch::Hit { bar, px, .. } = first_touch(&m, j + 1, &[Level { up: d < 0.0, px: stop }]) {
            bk.at_touch(t, &m[bar], px);
            bk.exit(i, px, "stop");
        } else {
            let last = &m[m.len() - 1];
            bk.at(t, last.m, crate::intraday_ep::Fill::Close);
            bk.exit(i, last.c, "end of day");
        }
    }
    bk.out
}
use crate::intraday::Bar1;
