//! Perry J. Kaufman, Trading Systems and Methods, 5th ed. (2013), D016390 = D010791. Book id `kftsm`, rules the 4th-edition
//! module (kftsm.rs) does not hold. Lane K1, R4 #1008 (28 Dec 2026). Page numbers are PDF pages (printed + 20).
use crate::connors::{rsi, Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::tselhs::Book;
use crate::intraday::Bar1;
use crate::intraday_ep::{nbars, BarN, session_close, Book as Minute, Fill};

pub const REVIEWED: &[&str] = &["kftsm5_force13", "kftsm5_vwmacd", "kftsm5_stokes_rsi2d", "kftsm5_fade_fast",
    "kftsm5_ma40_stoch5", "kftsm5_midday_sr", "kftsm5_gap_hl", "kftsm5_first_bar", "kftsm5_corn_seasonal", "kftsm5_corn_bear", "kftsm5_kurt_fade", "kftsm5_shock_fade",
    "kftsm5_key_reversal", "kftsm5_inside3", "kftsm5_star",
    "kftsm5_jackson", "kftsm5_lorca", "kftsm5_kst", "kftsm5_williams_r", "kftsm5_putcall",
    "kftsm5_divindex", "kftsm5_dmi2", "kftsm5_donchian520", "kftsm5_ewo", "kftsm5_rattlesnake", "kftsm5_vix_ema", "kftsm5_maxwell3", "kftsm5_timegoal", "kftsm5_wheat_weekday", "kftsm5_bond_weekday", "kftsm5_rates_inflation", "kftsm5_rates_sentiment", "kftsm5_mcginley5", "kftsm5_meyers", "kftsm5_williams_mon", "kftsm5_rudd_dip", "kftsm5_rudd_consol", "kftsm5_rudd_delayed", "kftsm5_rudd_early", "kftsm5_rudd_wide", "kftsm5_rudd_gap"];
/// Corn future only (registered in futures.rs, not by ADMISSION below).
pub const FUT: &[&str] = &["kftsm5_corn_seasonal", "kftsm5_corn_bear", "kftsm5_wheat_weekday", "kftsm5_bond_weekday", "kftsm5_rates_inflation", "kftsm5_rates_sentiment", "kftsm5_vix_ema"];
/// Rules on 1-minute bars (admitted through intraday_ep, not by ADMISSION below).
pub const INTRA: &[&str] = &["kftsm5_midday_sr", "kftsm5_gap_hl", "kftsm5_first_bar", "kftsm5_shock_fade", "kftsm5_jackson", "kftsm5_lorca", "kftsm5_meyers", "kftsm5_rudd_dip", "kftsm5_rudd_consol", "kftsm5_rudd_delayed", "kftsm5_rudd_early", "kftsm5_rudd_wide", "kftsm5_rudd_gap"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const GROUP: &str = "Kaufman, Trading Systems and Methods 5th ed.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, dir, needs_volume, rules, notes| StrategyDef { id, name, group: GROUP, session: 0, dir, status: Status::Live, needs_volume, needs_vix: false, needs_series: &[], book: "kftsm", rules, notes, claim: None };
    vec![
        d("kftsm5_force13", "Kaufman / Elder Force Index, 13-day average: long above zero, short below", "Both", true, &[
            "F|\"Force Index = (Close_t - Close_t-1) x Volume_t\"; \"for longer-term analysis, a 13-day EMA (smoothing constant 0.1428) should be used\" (5th ed., PDF p.556)",
            "E|\"the 13-day value is treated as a trend, giving a buy signal when it crosses above zero and a sell when it crosses below zero\" (5th ed., PDF p.556)",
            "X|\"Signals remain in effect until the smoothed Force Index crosses the zero line in the other direction\" (5th ed., PDF p.556)"],
          "[Declared readings] The order is filled at the close of the crossing day. The average starts at the first day's value with the printed constant 0.1428. No position before the first crossing inside the window. NDX has no volume before 1998-10-07 and from 2026-09-25 (data of 28 Dec 2026): on those days the card gives no new signal and keeps the side it holds."),
        d("kftsm5_vwmacd", "Kaufman volume-weighted MACD (12, 26) crossing its signal line", "Both", true, &[
            "F|\"the closing prices for each day are multiplied by the corresponding volume, and each moving average is normalized by the average volume over the same period. The recommended calculation periods are 12 and 26 days\" (5th ed., PDF p.563)",
            "F|The signal line is \"the exponentially smoothed VWMACD line using a 0.20 smoothing constant\" (5th ed., PDF p.563-564)",
            "E|\"enter a new long position when the VWMACD crosses above the signal line, and the opposite for shorts\" (5th ed., PDF p.564)",
            "X|\"and the opposite for shorts\" (5th ed., PDF p.564): the opposite crossing closes the trade and reverses it"],
          "[Declared readings] Each average is sum(close x volume) / sum(volume), as in the printed formula. The order is filled at the close of the crossing day. The signal line starts at the first VWMACD value. No position before the first crossing inside the window. NDX has no volume before 1998-10-07 and from 2026-09-25 (data of 28 Dec 2026): on those days the card gives no new signal and keeps the side it holds."),
        d("kftsm5_stokes_rsi2d", "Kaufman / Stokes RSI of 2-day changes: fade 10 and 90, one day", "Both", false, &[
            "F|The 2-day RSI \"replaces each 1-day closing price change with a 2-day change; otherwise, the calculations and the number of data points are the same\" (5th ed., PDF p.409)",
            "E|\"Buy on the next close when the 2-day RSI penetrates the threshold of 10 moving lower. Sell short on the next close when the 2-day RSI penetrates the threshold of 90 moving higher\" (5th ed., PDF p.409)",
            "X|\"Exit one day later on the close\" (5th ed., PDF p.409)"],
          "[Declared readings] One unstated choice: the RSI length, 14 (Wilder), read from \"otherwise the same\"; \"2-day\" is the span of each price change, not the RSI length. A signal while a trade is open or waiting is ignored. The page's scaling-in table is not coded. Very few trades at 14: 5 on SPY, 3 on QQQ, 7 on NDX over the full daily history (data of 28 Dec 2026); no conclusion follows from so few. Text and figure differ: Figure 9.12a (5th ed., PDF p.410) is labelled RSI(2)<10 / RSI(2)>90 for this rule; set the RSI length to 2 to run it as labelled (2-day changes kept; the figure does not say)."),
        d("kftsm5_fade_fast", "Kaufman: fade the fast average inside the slow average's trend", "Both", false, &[
            "E|\"Buy when the slow average is up and the fast average turns down. Sell short when the slow average is down and the fast average turns up\" (5th ed., PDF p.970)",
            "X|\"Exit the long position when the slow average turns down. Cover the short position when the slow average turns up\" (5th ed., PDF p.970)",
            "A|PDF p.971 prints for NASDAQ futures: 72 trades, 47% profitable, profit factor 2.26 (moving average alone: 212 trades, 35%, 1.51), with no lengths stated."],
          "[Declared readings] Two unstated choices: fast length 5 and slow length 40 (the pairing the book uses on PDF p.438); they were not fitted to the printed table. Simple averages; an average is up or down by its last one-day change (no change keeps the direction). Orders at the close."),
        d("kftsm5_ma40_stoch5", "Kaufman: 40-day average trend, entry timed by the 5-day stochastic (20 / 80)", "Both", false, &[
            "E|\"Buy when the 40-day trend is up and the 5-day stochastic < 20. Sell when the 40-day trend is down and the 5-day stochastic > 80\" (5th ed., PDF p.438)",
            "X|\"It may also be better to enter trades using this timing method but exit immediately when the trend changes\" (5th ed., PDF p.438)"],
          "[Declared readings] Three choices: the stochastic is the raw 5-day %K; the trend is up or down by the last one-day change of the 40-day average; the exit is the trend turn the page suggests. Orders at the close. The page's forced entry after n days is not coded."),
        d("kftsm5_midday_sr", "Kaufman TSM Midday Support/Resistance: afternoon reversal at, or breakout of, the morning range (30-minute bars)", "Both", false, &[
            "F|\"Define 'afternoon' beginning at 12:00 P.M. local time. Record the high and low from the open until 12:00 P.M.\" (5th ed., PDF p.774)",
            "E|\"If there is no position or we are short, and the closing price of the bar is in the lower 25% of the morning high-low range, then cover shorts and go long\"; mirrored for shorts in the highest 25% (5th ed., PDF p.774)",
            "X|\"If we are long and prices break below the low of the morning range, then exit longs and go short\"; mirrored above the morning high (5th ed., PDF p.774). Trades can be held into the next day",
            "A|PDF p.774 prints for S&P futures, January 2000 to mid-May 2011: $268 a trade on 8,404 trades, one contract, no costs."],
          "[Declared adaptation] Minute bars of SPY, the SPX cash index and the NIFTY indices, not S&P futures; 12:00 is the exchange's own clock. [Declared readings] A break is a resting stop at the morning high or low (filled there, or at the open beyond it); the 25% zones are tested at each 30-minute close and a close outside the morning range is not in a zone. 15-minute bars are the page's other choice (option)."),
        d("kftsm5_gap_hl", "Kaufman TSM Intraday High-Low: fade a 0.50% opening gap, stop and reverse at the day's low or high", "Both", false, &[
            "F|\"Define a minimum gap ... For the S&P, a gap of 0.50% is used. Define the bar on which a signal will be taken\" (5th ed., PDF p.792)",
            "E|\"Buy on the designated bar if the gap is satisfied and the gap direction is down. Set a stop and reverse as the low of the day at the time of entry\"; sell short on a gap up, stop and reverse at the high (5th ed., PDF p.792-793)",
            "X|\"Exit on the close of the day\" (5th ed., PDF p.793)",
            "A|PDF p.793 prints for the S&P, 30-minute bars, January 2000 to May 2011: more than 1,600 trades, $32 average profit per contract, no costs."],
          "[Declared adaptation] SPY and NIFTY minute bars, not the large S&P contract; the SPX cash index is not run because its first print is not a real open. [Declared readings] The designated bar is the first 30-minute bar (entry at its close); the gap is today's first price against the previous day's last minute; the trade reverses once only."),
        d("kftsm5_first_bar", "Kaufman: at the end of the first 30 minutes, trade in the direction from the previous close; out at the close", "Both", false, &[
            "F|\"there was a modest continuation of the prior close to end of first bar direction throughout the day\" (5th ed., PDF p.712)",
            "E|\"a small profit ... can be extracted by taking a position at the end of the first bar in the direction of the previous close\" (5th ed., PDF p.714)",
            "X|The position is held for the rest of the day (5th ed., PDF p.714 prints \"end of first bar\", where the figures of p.712 show the move to the day's close)"],
          "[Declared readings] The direction is the first 30-minute close against the previous day's last minute (p.712). Page 714 misprints the exit as the end of the first bar; the exit used is the day's close. No trade when the two prices are equal. Options (off; R4 #1218): entry = 1 in at mid-session, out 15 minutes before the close; entry = 2 first break of the first-bar range, stop at the other end, out at the close; minpoints = smallest first-bar move taken."),
        d("kftsm5_corn_seasonal", "Kaufman corn seasonal: buy April-end when low in its 5-year range, sell July-end when high", "Both", false, &[
            "E|\"If this year's price at the end of April is in the lower 50% of the high-low price range of the previous 5 years ... Buy on the last day of April, then exit on the last day of July\"; \"If ... at the end of July is in the upper 35% ... Sell on the last day of July and exit on the last day of October\" (5th ed., PDF p.481)",
            "X|\"exit on the last day of July\"; \"exit on the last day of October\" (5th ed., PDF p.481)",
            "A|PDF p.482 Table 10.9 (cash corn) shows 2005-2010 positions; its 2005 long is priced out in October, not in July as the rule and the text say."],
          "[Declared adaptation] The book uses cash corn; here the unadjusted close of the continuous corn future gives the 5-year position, so years differ from the table (July 2005: 74% on the future, 44.7% in the book). [Declared readings] The 5-year range is this year and the four before for the same month (Table 10.8). Month-end means the last trading day; orders at that close."),
        d("kftsm5_corn_bear", "Kaufman corn non-seasonal year: sell January-end when high in its 5-year range, cover October-end", "Short", false, &[
            "E|\"If this year's price at the end of January is in the upper 35% of the high-low range for the past 5 years, then Sell on the last day of January\" (5th ed., PDF p.481)",
            "X|\"and exit on the last day of October\" (5th ed., PDF p.481)"],
          "[Declared adaptation] Unadjusted close of the continuous corn future in place of cash corn. [Declared readings] The 5-year range is this year and the four before for January (Table 10.8). Orders at the month's last close."),
        d("kftsm5_kurt_fade", "Kaufman: fade the kurtosis / skew extreme (40-day kurtosis, 15-day skew, 10-day stops)", "Both", false, &[
            "E|\"Buy when the excess kurtosis crosses above 0, skew < 0, and volatility > minimum level. Sell when excess kurtosis crosses below 0, skew > 0, and volatility > minimum level\" (5th ed., PDF p.841)",
            "X|\"(For longs) 5 points below the lowest low of the past 10 bars (For shorts) 5 points above the highest high of the past 10 bars\" (5th ed., PDF p.841)"],
          "[Declared readings] Kurtosis of closes by the formula of PDF p.62, less 3. Four unstated choices: daily bars (the page shows 30-minute S&P futures and suggests daily data may help); no minimum volatility (10-day average true range, default 0%); one tick beyond the 10-day low or high in place of the 5 futures points; the opposite signal reverses. The stop level is the past 10 days as of each day. Entry at the close."),
        d("kftsm5_key_reversal", "Kaufman key reversal day with a wide range", "Both", false, &[
            "E|\"close[1] > average(close[1],n) and high >= highest(high[1],n) and low < low[1] and close < close[1]\": key reversal down, sold short; up mirrored (5th ed., PDF p.131)",
            "E|\"a filter that took only trades where today's true range was greater than 1.5 x average prior 20-day true range was much better\" (5th ed., PDF p.131)",
            "X|Close on the third day after entry (our choice; the book gives no exit)."],
          "[Declared readings] Three unstated choices: n = 20 days; entry at the close of the reversal day; exit on the close N days after entry (3, as the same author's outside day). The book's words on results (marginal gains, much better with the filter, heating oil 2005-2011) are its claim, not ours."),
        d("kftsm5_inside3", "Kaufman / Prathap three-bar inside day", "Both", false, &[
            "E|\"An upwards day, C t-2 > C t-3. Followed by an inside day, H t-1 < H t-2 and L t-1 > L t-2. Followed by another upwards day, C t > C t-1\"; the reverse for downward moves (5th ed., PDF p.178)",
            "X|Close on the third day after entry (our choice; the book gives no exit)."],
          "[Declared readings] Two unstated choices: entry at the close of the third bar; exit on the close N days after entry (3, as the same author's outside day). The book names gold, silver and crude oil."),
        d("kftsm5_star", "Kaufman morning star / evening star as programmed by the author", "Both", false, &[
            "E|\"we only required that the body of the first day be greater than the 20-day average, the second day less, and the third day greater\"; morning star: black, then a lower-opening white candle, then a gap-up white candle; evening star the reverse (5th ed., PDF pp.162-163)",
            "X|Close of the next day (the book measures \"the day following\")."],
          "[Declared readings] Two unstated choices: each body against the 20-day average body ending on its own day; entry at the close of the third day. The book prints (p.163): \"the S&P performs well on the day following both patterns\", although the evening star is called a bearish signal (p.162) and is sold short here."),
        // R4 #1025 (K1's recounts). D038148 = 4th ed., D016390 = 5th ed.
        d("kftsm5_jackson", "Kaufman / J. T. Jackson zones: fade the top of zone 4 and the bottom of zone 3 to the average", "Both", false, &[
            "F|\"Average = (High + Low + Close) / 3\", \"Low1 = 2*Average - High\", \"High2 = Average + High1 - Low1\", \"Low2 = Average + Low1 - High1\", all on yesterday's prices; High1 is printed \"2*Average +Low\", a misprint for 2*Average - Low (4th ed., PDF p.620, page image)",
            "E|\"selling at the top of Zone 4 and closing out that trade at about the average, or buying near the bottom of Zone 3 and closing out at about the average\" (PDF p.620-621)",
            "X|Stop at the top of zone 5 (High2) for the sale, at Low2 for the purchase (\"with a stop in Zone 5\", PDF p.620-621); target the average; flat at the day's close (our choice)."],
          "UNVERIFIED. SPY and index 1-minute bars; yesterday's high, low and close are taken from those bars. One unstated choice: flat at the close. Readings: resting orders, one sale and one purchase at most per day; no entry when the open is already beyond the stop; in the entry minute only the stop is tested. The vault's kftsm_zones is the CD's code of the same zones, with different levels of entry day and target."),
        d("kftsm5_lorca", "Kaufman / Lorca short cycle indicator: sell signal on 30-minute bars", "Short", false, &[
            "F|Lorca1 = ((XS - LH)^2 + (XS - HL)^2) / XS x (XF - XS) / XF x 1,000,000; XF, XS = 8 and 20 exponential smoothing; LH = Lowest(High, 20); HL = Highest(Low, 20) (5th ed., PDF p.542, page image)",
            "E|1: Lorca1 > 0 and below its values 12, 14 and 16 bars ago, range above the previous bar's, and a 12-bar high (PDF p.543)",
            "E|2 and 3: Lorca1 > 0, a 16-bar high, and Lorca1 now (2) or 2 bars ago (3) the lowest of the past 32 bars (PDF p.543)",
            "X|Cover at the close of the first bar where Lorca1 is below zero (our choice; only sales are printed)."],
          "UNVERIFIED. Choices: (1) the exit; (2) 30-minute bars (the figure also shows 60). Readings: one continuous series of session bars; \"Lowest(Lorca1,32)t-1\" is the lowest of the 32 bars before the current one, and \"the lowest\" means at or below it."),
        d("kftsm5_kst", "Kaufman / Pring KST against a rate-of-change line, in the direction of the 12-week trend", "Both", false, &[
            "F|\"KST = (4 x Average(ROC(price,24),9) + (3 x Average(ROC(price,18),9) + (2 x Average(ROC(price,12),6) + (1 x Average(ROC(price,6),6)\" (4th ed., PDF p.646)",
            "E|\"Trading signals are taken in the direction of the moving average trendline in the upper panel, but timed when the KST indicator crosses the ROC line after the first turn in the trendline\"; 12-period average, weekly data (PDF p.646)",
            "X|\"the trade could be exited when the KST crosses the ROC in the other direction\" (PDF p.646)."],
          "UNVERIFIED. Weekly closes. Choices: (1) the ROC line is the 18-week change smoothed over 9 (Figure 19.4; option: the 9-period change); (2) fourth term 6 as in the formula (the list says 9); (3) KST is divided by its weight sum 10 so that both lines have the same units (option: as printed); (4) the first crossing with the slope after each turn of the trendline is taken."),
        d("kftsm5_williams_r", "Kaufman / Larry Williams %R set-up with a 20% opening-range purchase", "Long", false, &[
            "F|%R Index = (Close - Low10) / (High10 - Low10) (4th ed., PDF p.601, page image)",
            "E|\"%R Index must be below 20% and today's close must be lower than the close 7 days ago\"; \"Today's close must be higher than the previous close or the previous two closes\"; \"Today must not be an inside day\" (PDF p.601)",
            "E|Next day buy when price rises to \"today's opening price\" plus 20% of the previous day's range (PDF p.601)",
            "X|Sell at that day's close (our choice; the passage is about day trading)."],
          "UNVERIFIED. Choices: (1) exit at the close of the entry day; (2) one previous close (option: both of the previous two). The 10-day window includes today. The book shows the S&P."),
        d("kftsm5_rudd_dip", "Kaufman / Rudd dip and rally: buy the breakout of the high held after an early dip", "Long", false, &[
            "E|\"Prices dip shortly after opening, lasting less than 1 hour, then rally back to reach the highs of the first few bars. They move sideways for some time, testing the highs without making new highs. Place an order to buy the breakout\" (4th ed., PDF p.602)",
            "X|Sell at the day's close, no stop (the book states no exit and no stop for the pattern)."],
          "UNVERIFIED. [Declared adaptation] Rudd writes for stocks on 5-minute bars; stock minutes are not used, so SPY and index minutes stand in. Choices: (1) the first bars are the first 15 minutes; (2) the high must hold 30 minutes; (3) the exit; (4) no stop. Readings: the dip is a low under the opening low starting in the next hour, and the rally back to the opening high comes within an hour of it; a new high before the 30 minutes are up moves the level."),
        d("kftsm5_rudd_consol", "Kaufman / Rudd consolidation: buy the breakout after an hour sideways near the day high", "Long", false, &[
            "E|\"Prices move sideways for about 1 hour after establishing an opening range during the first few bars. Highs during the consolidation period tend to hug the highs of the day. Buy a breakout of the range\" (PDF p.602)",
            "F|\"If, after buying a breakout of a narrow consolidation pattern (2), prices fall back into the original trading range, close out the long and sell a breakdown of support\" (PDF p.602): option, off by default",
            "X|Sell at the day's close, no stop (the book states no exit and no stop for the pattern)."],
          "UNVERIFIED. [Declared adaptation] Rudd writes for stocks on 5-minute bars; stock minutes are not used, so SPY and index minutes stand in. Choices: (1) the opening range is 15 minutes; (2) hugging: the hour's high within a quarter of the opening range of its high, and no low under the opening low; (3) the exit; (4) no stop. With the option on, a 5-minute close back under the old high closes the trade and a stop sells the low of the range."),
        d("kftsm5_rudd_delayed", "Kaufman / Rudd delayed consolidation: lower open, first-hour rise, buy the break of held resistance", "Long", false, &[
            "E|\"Prices open lower, then move higher during the first hour, settling at a resistance level. Prices test the highs but do not penetrate. Place an order to buy a breakout after resistance has held for at least 1/2 hour\" (PDF p.602)",
            "X|Sell at the day's close, no stop (the book states no exit and no stop for the pattern)."],
          "UNVERIFIED. [Declared adaptation] Rudd writes for stocks on 5-minute bars; stock minutes are not used, so SPY and index minutes stand in. Not run on the SPX cash index, whose first print is not a real open. Choices: (1) lower means under the previous day's last price; (2) no touch tolerance: the resistance is the high itself; (3) the exit; (4) no stop. A higher high before the level has held 30 minutes moves it; after the first hour the same rule goes on."),
        d("kftsm5_rudd_early", "Kaufman / Rudd early breakout: narrow 15-minute opening range, buy its break on the next bar", "Long", false, &[
            "E|\"After a 15-minute narrow opening trading range, buy a breakout on the next bar\" (PDF p.602)",
            "X|Sell at the day's close, no stop (the book states no exit and no stop for the pattern)."],
          "UNVERIFIED. [Declared adaptation] Rudd writes for stocks on 5-minute bars; stock minutes are not used, so SPY and index minutes stand in. Choices: (1) narrow: under the average 15-minute opening range of the previous 10 days; (2) the exit; (3) no stop. Reading: the order stands for the next 5-minute bar only."),
        d("kftsm5_rudd_wide", "Kaufman / Rudd after a wide-ranging bar: higher open, test of the old high, buy the new day high", "Both", false, &[
            "F|\"Days in which the ending pattern is a wide-ranging bar (a high-volatility outside bar) that closes near the high of the day offer two special buying opportunities ... (selling is simply the reverse pattern)\" (PDF p.602)",
            "E|\"If, during the first 15 minutes of the day, prices open above the high of the previous wide-ranging bar, trade lower to test the high of the wide-ranging bar, then begin to rally, buy the break-out of the current day high\" (PDF p.602)",
            "X|Out at the day's close, no stop (the book states no exit and no stop)."],
          "UNVERIFIED. [Declared adaptation] Rudd writes for stocks on 5-minute bars; stock minutes are not used, so SPY and index minutes stand in. Not run on the SPX cash index. Choices: (1) wide: an outside day with a range above the average of the 10 days before; (2) near the high: the close in the top quarter; (3) the exit; (4) no stop. Readings: the test is a touch of the old high at any later time; the order is a tick beyond the day high as it stood at the end of the test bar. The book's \"well-defined upwards trend\" is a remark, not coded."),
        d("kftsm5_rudd_gap", "Kaufman / Rudd selling a gap open that fades in the first 5 minutes", "Short", false, &[
            "E|\"A substantial gap open should be sold if price begin to fade during the first 5 minutes of trading\" (PDF p.602)",
            "X|Cover at the day's close, no stop (the book states no exit and no stop)."],
          "UNVERIFIED. [Declared adaptation] Rudd writes for stocks on 5-minute bars; stock minutes are not used, so SPY and index minutes stand in. Not run on the SPX cash index. Choices: (1) substantial: 0.50% above the previous day's last price; (2) fade: the first 5-minute bar closes under the open; (3) the exit; (4) no stop. Printed under the wide-ranging-bar heading; coded without that condition (R4 #1027)."),
        d("kftsm5_williams_mon", "Kaufman / Larry Williams Monday-Tuesday set-up with a 20% opening-range purchase", "Long", false, &[
            "E|\"A second S&P method ... capitalizing on the tendency to rally on Mondays and Tuesdays\": \"The previous day must not be an inside day with a close greater than the low of the day before (2 days ago) or the day before that (3 days ago)\"; \"Today's close must be less than the close 6 days ago\" (4th ed., PDF p.601)",
            "E|\"The actual buy signal comes when prices penetrate a band formed by adding 20% of the previous day's trading range to today's opening price\" (PDF p.601)",
            "X|Sell at that day's close (our choice; the passage is about day trading)."],
          "UNVERIFIED. Choices: (1) only Monday and Tuesday entries; (2) exit at that day's close; (3) \"previous day\" and \"today\" of the set-up are the day before the entry. The book's bond variant (close above 15 days ago) is not coded."),
        StrategyDef { needs_series: &[super::phbt::CBOE_PCR], ..d("kftsm5_putcall", "Kaufman put/call ratio above 65% and turning down: sell", "Both", false, &[
            "E|\"When the ratio moves over 65% and turns down it is time to sell\" (4th ed., PDF p.496)",
            "E|The sentence before it says that before 1986 \"the market was considered ready for an upturn when the total put volume exceeded 65% of the total call volume\" (PDF p.496): the two point opposite ways. Default = sell as printed; p.buy = 1 buys instead.",
            "X|Cover when the smoothed ratio is back at or below 65% (our choice)."],
          "UNVERIFIED. US only: the CBOE equity put/call ratio (2003-2019) stands for the total ratio. Choices: (1) 10-day simple average; (2) the exit; (3) the equity ratio. Signals act at the next open. A missing day is skipped in the average; after five days without a value the trade is closed.") },
        d("kftsm5_shock_fade", "Kaufman: fade an intraday price shock (20-minute bars, 3x the opening bar, 2x later)", "Both", false, &[
            "E|\"If the bar is the open of the day, and today's true range is greater than the average of the previous bar (the last bar of previous day) by a factor of 3\": sell short on the next open if the close is in the upper 20% of the range, buy if in the lower 20% (5th ed., PDF p.796)",
            "E|\"If the bar is not the open of the day\": the same if the bar's volatility \"is 2 times the size of the average volatility of that bar and the close is in the top or bottom 20% of the bar range\" (5th ed., PDF p.796)",
            "X|\"Do not place a stop for the next 2 bars\", then \"a sell stop below the low of the entry bar or following two bars, whichever is lower\" (mirrored); \"Exit on the close if not stopped out\" (5th ed., PDF p.796)",
            "A|PDF p.796: \"does show profits for gold from 2000 using 20-minute bars, and for U.S. 30-year bonds using a volatility factor of 2.5\"; no figures."],
          "[Declared adaptation] SPY and NIFTY minute bars; the book shows gold and bond futures, whose minute bars this page does not serve. [Declared readings] The average is the same time-of-day bar over the previous 100 days. The stop is one tick beyond. A signal while a trade is open, or on the day's last bar, is ignored."),
        d("kftsm5_divindex", "Kaufman divergence index: buy under the lower band in an uptrend, out at zero", "Both", false, &[
            "F|DI is the 10-day average minus the 40-day average, divided by the squared standard deviation of 1-day price changes over 40 days; \"Bandt = stdev(DIt, slow period) Upper bandt = factor x Bandt\", factor 1.0 (5th ed., PDF p.404)",
            "E|\"Buy when the DI moves below the lower band while in an uptrend Sell when the DI moves above the upper band while in a downtrend\" (5th ed., PDF p.405)",
            "X|\"Exit longs and shorts when the DI crosses zero\" (5th ed., PDF p.405)"],
          "[Declared readings] The trend is up or down by the last one-day change of the 40-day average. A move below or above a band is a close beyond it. Orders at the close."),
        d("kftsm5_dmi2", "Kaufman / Colby 2-day directional movement", "Both", false, &[
            "E|\"Enter a new long position when the 2-day PDI > the 2-day MDI or the 2-day ADX > the 2-day smoothing of the ADX\"; shorts are the opposite rules (5th ed., PDF p.1088)",
            "X|\"Close out a long position when the 2-day PDI < the 2-day MDI or the 2-day ADX < the 2-day smoothing of the ADX\"; all orders on the close (5th ed., PDF p.1088)"],
          "[Declared readings] The printed entry and exit can both be true on one day; the exit wins, so a long is held only while both conditions hold, a short only while both are reversed. The smoothing of the ADX is its 2-day simple average. Wilder smoothing for the 2-day DI and ADX. The page tests the Dow industrials."),
        d("kftsm5_donchian520", "Kaufman / Donchian 5- and 20-day averages with an ATR penetration", "Both", false, &[
            "E|\"If position is not long and Close > MA5 (t-1) + 1 ATR (t-1) and close > MA20 (t-1) + 1 ATR (t-1) then buy\"; mirrored for short sales (5th ed., PDF p.372)",
            "X|\"If position is long and (Close < MA5 - 1 ATR or close < MA20 - 1 ATR) then exit long position\", on the previous day's values; mirrored for shorts (5th ed., PDF p.372)"],
          "[Declared reading] The average true range is 20 days (\"based on the longer moving average\"), smoothed by Wilder. Orders at the close of the signal day."),
        d("kftsm5_ewo", "Kaufman / Ruggiero Elliott wave oscillator trend (5- and 35-day averages)", "Both", false, &[
            "F|\"EWO = average(mean,5) - average(mean,35)\", mean = (high + low) / 2 (5th ed., PDF p.678)",
            "E|A new up trend begins at a new n-period EWO high, or with EWO < 0 and the trend down when \"EWO > trigger*lowest(EWO,n)\"; down trends mirrored (5th ed., PDF p.678)",
            "X|The opposite trend closes the trade and reverses it"],
          "[Declared readings] Two unstated choices: n = 35 days; trigger = 0.7. The position follows the trend state."),
        d("kftsm5_rattlesnake", "Kaufman / Williams rattlesnake: band squeeze, then the Chaikin money flow crosses zero", "Both", true, &[
            "F|A 20-day, 2 standard deviation Bollinger band, a 20-day Keltner channel and a 21-day Chaikin oscillator (5th ed., PDF p.350)",
            "F|The Keltner band is 1 x the average high-low range around the average of (H+L+C)/3: \"with a band on each side formed from the 10-day moving average of the high-low range\" (5th ed., PDF p.353; also p.341)",
            "E|\"The Bollinger bands constrict to inside the Keltner Channel while the Chaikin Oscillator is below zero. The Chaikin Oscillator crosses above the zero line\"; shorts mirrored (5th ed., PDF p.350)",
            "X|The opposite signal (our choice; the page gives no exit)."],
          "[Declared readings] The 20-day length is p.350, the width the book's own (p.353, p.341). The 21-day oscillator is read as Chaikin money flow (sum of close-location x volume over sum of volume). The squeeze may fall on any day of the oscillator's stretch below zero (short: above) that the cross ends (R4 #1041); option day_before = 1: only on the day before the cross."),
        d("kftsm5_maxwell3", "Kaufman / Maxwell 5-day average-off and 10-day weighted average", "Both", false, &[
            "E|\"Enter a new position when both the 5-day average-modified and a 10-day weighted average move above the average price, provided the 5-day average lagged behind the 10-day (that is, the longer-term trend turned up first in order to get a buy signal)\" (5th ed., PDF p.976)",
            "X|\"Liquidate the position when the shorter-term average crossed the longer-term average in the direction opposite to the current position. No fixed stops were used.\" (5th ed., PDF p.976)"],
          "[Declared readings] Each average turns up when the close crosses to its upper side and down when it crosses to its lower side; \"average price\" is read as the close. Buy when both are up and the 10-day turned up before the 5-day; short mirrored. The exit is the 5-day average crossing the 10-day against the position. Average-off = ((n-1) x previous + close) / n (p.307). Orders at the close. The page tests May 1972 pork bellies."),
        d("kftsm5_timegoal", "Kaufman / Fischer time-goal day, 5-day price reversal", "Both", false, &[
            "F|Time-goal day: T = 1.618 x (L(i) - L(i-1)) + L(i), and the same with two highs, on the days where lows and highs occurred (5th ed., PDF p.683)",
            "E|\"A long signal is given following a time-goal day when the closing price is higher than the high of the past 5 days\" (5th ed., PDF p.684); shorts mirrored (our choice)",
            "X|\"the stop-loss to be the recent low\" (5th ed., PDF p.684); the opposite signal also closes."],
          "[Declared readings] Three unstated choices: a low or high is a day that is the extreme of 5 days each side, used only once known; the signal is valid on the time-goal day and the 5 days after it; the recent low is the lowest low of the 5 days before entry. Stop orders fill at the open when it gaps beyond."),
        d("kftsm5_wheat_weekday", "Kaufman wheat weekday rule: Thursday and Friday against Monday", "Both", false, &[
            "E|Wheat on Thursday \"favors a reversal from the Monday direction\"; Friday \"favors a reversal only when Tuesday shows a reversal\"; \"When Tuesday does not show a reversal, then Friday favors the same direction as Monday\" (5th ed., PDF p.737)",
            "X|One day: the next close (the page tables one day patterns)."],
          "[Declared readings] A day is up or down by its close against the previous close; a Tuesday reversal is a Tuesday direction opposite to Monday. Thursday trades enter at the Wednesday close, Friday trades at the Thursday close. Weeks with a missing day or an unchanged Monday or Tuesday are skipped."),
        d("kftsm5_bond_weekday", "Kaufman bond weekday rule: short Tuesday close after Monday up, Tuesday down", "Short", false, &[
            "E|\"If Monday is up and Tuesday is down, we sell on Tuesday's close, expecting another down day\" (5th ed., PDF p.738)",
            "X|\"But Wednesday is up ... Thursday has a 57% chance of XOXO, then we can stay short and try again\" (5th ed., PDF p.738)"],
          "[Declared reading] The exit is stated loosely: cover at the Wednesday close, but after an up Wednesday at the Thursday close. No long side is printed. Weeks with a missing day are skipped."),
        StrategyDef { needs_series: &["DTB3", "CPIAUCNS_yoy_release"], ..d("kftsm5_rates_inflation", "Kaufman / Ruggiero T-bond from the inflation-yield ratio", "Both", false, &[
            "F|\"Ratio = 1 - Rate of Inflation / Yield\", \"IYO = R - R-bar\", Yield = 3-month Treasury bill, R-bar = 20-day average of the ratio (5th ed., PDF p.97)",
            "E|\"If (R < 0.2 or IYO < 0) and Yield(t) > Yield(t-3mo) then rates will rise\"; \"If (R > 0.3 or IYO > 0.5) and Yield(t) < Yield(t-3mo) then rates will fall\" (5th ed., PDF p.97)",
            "X|Out when neither rule holds, or reverse on the opposite one (R4 #1034): short the bond future when rates will rise, long when they will fall."],
          "[Declared readings] The page forecasts the direction of yields and prints no trade: we trade the T-bond future against it. Inflation is the 12-month change of CPI-U from its release date; the bill yield is the print of the bar before; 3 months = 63 bars. Orders at the close.") },
        StrategyDef { needs_series: &["DTB3", "BOU_UMCSENT"], ..d("kftsm5_rates_sentiment", "Kaufman / Ruggiero T-bond from Michigan consumer sentiment", "Both", false, &[
            "E|\"If CS(m) > CS(m-12) and CS(m) > CS(m-11) and Yield(t) > Yield(t-4mo) then rates will rise\" (5th ed., PDF p.97)",
            "E|\"If CS(m) < CS(m-12) and CS(m) < CS(m-11) and Yield(t) < Yield(t-4mo) then rates will fall\" (5th ed., PDF p.97)",
            "X|Out when neither rule holds, or reverse on the opposite one (R4 #1034): short the bond future when rates will rise, long when they will fall."],
          "[Declared readings] The page forecasts the direction of yields and prints no trade: we trade the T-bond future against it. Read at each month end from the sentiment value then published; 4 months = the month end 4 months before. Yield = 3-month Treasury bill, the print of the bar before. The sentiment file dates each release the 1st of the following month, so a month end reads the month before.") },
        d("kftsm5_meyers", "Kaufman / Meyers adaptive intraday breakout", "Both", false, &[
            "F|\"HR = H(t) - L(t-n)\", \"LR = L(t) - H(t-n)\", each divided by n^a and by ATR(n); HRmax = highest(NHR, n), LRmax = highest(NLR, n) (5th ed., PDF p.816)",
            "E|\"Buy when HRmax > threshold high and LRmax < threshold low\"; \"Sell when LRmax > threshold low and HRmax < threshold high\" (5th ed., PDF p.817)",
            "X|\"Close out all trades 5 minutes before the close of trading\" (5th ed., PDF p.817); the opposite signal reverses.",
            "A|QQQ values printed: n = 6, a = 0.75, threshold high 0.50, threshold low 1.05 (PDF p.817)."],
          "[Declared adaptation] Minute bars of SPY, and NIFTY / BANKNIFTY futures, not QQQ. [Default as printed, R4 #1038] With LR = L(t) - H(t-n), LR never exceeds HR, so the printed sell cannot fire at the printed thresholds: the card only buys. [Labelled option] fall = 1 takes the low range as H(t-n) - L(t), the fall, and sells too. [Declared readings] One-minute bars; ATR = simple average true range of n bars; each day starts afresh."),
        StrategyDef { needs_vix: true, ..d("kftsm5_vix_ema", "Kaufman / MarketSci: VIX 10-day EMA against its 10-day average, traded in VIX futures", "Both", false, &[
            "E|\"takes a 10-day exponential smoothing (EMA) and a 10-day simple moving average (SMA), both applied to the VIX index, and buys the VIX when the EMA falls below the SMA, then sells short when the EMA moves above the SMA\" (5th ed., PDF p.879)",
            "X|\"It does this based on the concurrent closing prices.\" The opposite signal closes the trade and reverses it (PDF p.879)",
            "A|\"It is important to note that this study was done using the VIX cash index, which is not tradable. There is a futures contract for VIX, but not enough data for a valid study.\" (PDF p.879)"],
          "[Declared adaptation, R4 #1049] The signal is the cash VIX close; the order is filled in the &VX future (back-adjusted, held 2004-03 to 2020-09) at the same close. The book warns the study used cash VIX and saw too little futures data, so nothing here reproduces it. EMA constant 2/11, started at the first value. No position before the first change of side inside the window.") },
        d("kftsm5_mcginley5", "Kaufman / McGinley January indicator: first five days up, hold the year", "Long", false, &[
            "E|\"if each of the first five trading days of January are up, buy the S&P and hold for the entire year\" (5th ed., PDF p.502)",
            "X|The last close of the year."],
          "[Declared readings] A day is up when its close is above the previous close; buy at the close of the fifth day. The January-up variant the page also mentions is not in this card."),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "kftsm5_rudd_dip" => ("kftsm5_rudd_dip", "Kaufman / Rudd dip and rally", "5-minute"),
        "kftsm5_rudd_consol" => ("kftsm5_rudd_consol", "Kaufman / Rudd consolidation", "5-minute"),
        "kftsm5_rudd_delayed" => ("kftsm5_rudd_delayed", "Kaufman / Rudd delayed consolidation", "5-minute"),
        "kftsm5_rudd_early" => ("kftsm5_rudd_early", "Kaufman / Rudd early breakout", "5-minute"),
        "kftsm5_rudd_wide" => ("kftsm5_rudd_wide", "Kaufman / Rudd wide-bar breakout", "5-minute"),
        "kftsm5_rudd_gap" => ("kftsm5_rudd_gap", "Kaufman / Rudd faded gap", "5-minute"),
        "kftsm5_williams_mon" => ("kftsm5_williams_mon", "Kaufman / Williams Monday-Tuesday", "20%"),
        "kftsm5_jackson" => ("kftsm5_jackson", "Kaufman / Jackson zones", "1-minute"),
        "kftsm5_lorca" => ("kftsm5_lorca", "Kaufman / Lorca short cycle", "30-minute"),
        "kftsm5_kst" => ("kftsm5_kst", "Kaufman / Pring KST with ROC line", "weekly"),
        "kftsm5_williams_r" => ("kftsm5_williams_r", "Kaufman / Williams %R set-up", "20%"),
        "kftsm5_maxwell3" => ("kftsm5_maxwell3", "Kaufman / Maxwell 5-day average-off and 10-day weighted average", "5 / 10"),
        "kftsm5_timegoal" => ("kftsm5_timegoal", "Kaufman / Fischer time-goal day, 5-day price reversal", "1.618"),
        "kftsm5_wheat_weekday" => ("kftsm5_wheat_weekday", "Kaufman wheat weekday rule: Thursday and Friday against Monday", "Thu / Fri"),
        "kftsm5_bond_weekday" => ("kftsm5_bond_weekday", "Kaufman bond weekday rule: short Tuesday close after Monday up, Tuesday down", "Tuesday"),
        "kftsm5_rates_inflation" => ("kftsm5_rates_inflation", "Kaufman / Ruggiero T-bond from the inflation-yield ratio", "inflation"),
        "kftsm5_rates_sentiment" => ("kftsm5_rates_sentiment", "Kaufman / Ruggiero T-bond from Michigan consumer sentiment", "sentiment"),
        "kftsm5_meyers" => ("kftsm5_meyers", "Kaufman / Meyers adaptive intraday breakout", "n 6"),
        "kftsm5_mcginley5" => ("kftsm5_mcginley5", "Kaufman / McGinley January indicator: first five days up, hold the year", "5 days"),
        "kftsm5_putcall" => ("kftsm5_putcall", "Kaufman put/call 65%", "10-day"),
        "kftsm5_divindex" => ("kftsm5_divindex", "Kaufman divergence index", "10 / 40"),
        "kftsm5_dmi2" => ("kftsm5_dmi2", "Kaufman / Colby 2-day DMI", "2-day"),
        "kftsm5_donchian520" => ("kftsm5_donchian520", "Kaufman / Donchian 5 and 20 with ATR", "5 / 20"),
        "kftsm5_ewo" => ("kftsm5_ewo", "Kaufman / Elliott wave oscillator trend", "5 / 35"),
        "kftsm5_rattlesnake" => ("kftsm5_rattlesnake", "Kaufman / Williams rattlesnake", "20 / 21"),
        "kftsm5_vix_ema" => ("kftsm5_vix_ema", "Kaufman / MarketSci VIX averages", "10-day"),
        "kftsm5_force13" => ("kftsm5_force13", "Kaufman / Elder Force Index trend", "13-day"),
        "kftsm5_key_reversal" => ("kftsm5_key_reversal", "Kaufman key reversal day", "1.5x true range"),
        "kftsm5_inside3" => ("kftsm5_inside3", "Kaufman three-bar inside day", ""),
        "kftsm5_star" => ("kftsm5_star", "Kaufman morning / evening star", "next day"),
        "kftsm5_vwmacd" => ("kftsm5_vwmacd", "Kaufman volume-weighted MACD", "12 / 26"),
        "kftsm5_stokes_rsi2d" => ("kftsm5_stokes_rsi2d", "Kaufman / Stokes 2-day-change RSI", "10 / 90"),
        "kftsm5_fade_fast" => ("kftsm5_fade_fast", "Kaufman fade-the-fast-trend", "5 / 40"),
        "kftsm5_ma40_stoch5" => ("kftsm5_ma40_stoch5", "Kaufman 40-day trend with 5-day stochastic timing", "40 / 5"),
        "kftsm5_midday_sr" => ("kftsm5_midday_sr", "Kaufman TSM Midday Support/Resistance", "30-minute"),
        "kftsm5_gap_hl" => ("kftsm5_gap_hl", "Kaufman TSM Intraday High-Low gap fade", "0.50% gap"),
        "kftsm5_first_bar" => ("kftsm5_first_bar", "Kaufman first-30-minutes direction", "30-minute"),
        "kftsm5_shock_fade" => ("kftsm5_shock_fade", "Kaufman intraday price shock fade", "20-minute"),
        "kftsm5_corn_seasonal" => ("kftsm5_corn_seasonal", "Kaufman corn seasonal", "April / July"),
        "kftsm5_corn_bear" => ("kftsm5_corn_bear", "Kaufman corn non-seasonal short", "January"),
        "kftsm5_kurt_fade" => ("kftsm5_kurt_fade", "Kaufman kurtosis / skew fade", "40 / 15"),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(match id {
        "kftsm5_force13" => vec![p("n", "Average days", 13., 2., 100., 1.)],
        "kftsm5_vwmacd" => vec![p("fast", "Fast days", 12., 2., 100., 1.), p("slow", "Slow days", 26., 3., 300., 1.), p("k", "Signal smoothing constant", 0.20, 0.01, 1., 0.01)],
        "kftsm5_stokes_rsi2d" => vec![p("n", "RSI length (14; 2 = RSI(2) as labelled in Figure 9.12a, 5th ed. PDF p.410)", 14., 2., 100., 1.), p("low", "Buy below", 10., 1., 49., 1.), p("high", "Sell above", 90., 51., 99., 1.)],
        "kftsm5_fade_fast" => vec![p("fast", "Fast average days", 5., 2., 100., 1.), p("slow", "Slow average days", 40., 3., 300., 1.)],
        "kftsm5_ma40_stoch5" => vec![p("ma", "Trend average days", 40., 3., 300., 1.), p("k", "Stochastic days", 5., 2., 100., 1.), p("low", "Buy below", 20., 1., 49., 1.), p("high", "Sell above", 80., 51., 99., 1.)],
        "kftsm5_midday_sr" => vec![p("bar", "Bar minutes (30; 15 = the page's other choice)", 30., 15., 30., 15.), p("zone", "Zone, % of the morning range", 25., 1., 49., 1.)],
        "kftsm5_gap_hl" => vec![p("gap", "Minimum opening gap, %", 0.50, 0.05, 5., 0.05), p("bar", "Designated first bar, minutes", 30., 5., 120., 5.)],
        "kftsm5_first_bar" => vec![p("bar", "First bar, minutes", 30., 5., 120., 5.), p("entry", "0 = first bar close (card); 1 = same direction entered mid-session, out 15 minutes before the close (4th ed. p.539); 2 = first break of the first bar, stop at its other end, out at the close (p.546)", 0., 0., 2., 1.), p("minpoints", "Skip the day when the first bar closes less than this many points from the previous close (p.539: 0, 3 or 5)", 0., 0., 20., 1.)],
        "kftsm5_shock_fade" => vec![p("bar", "Bar minutes", 20., 5., 60., 5.), p("open", "Factor, opening bar", 3., 1., 10., 0.5), p("later", "Factor, later bars (2.5 for bonds in the book)", 2., 1., 10., 0.5), p("days", "Days in the average", 100., 10., 250., 10.)],
        "kftsm5_corn_seasonal" | "kftsm5_corn_bear" => vec![],
        "kftsm5_key_reversal" => vec![p("n", "Trend and extreme days (not printed)", 20., 3., 200., 1.), p("mult", "True range above N x the prior 20-day average (0 = off; printed 1.5)", 1.5, 0., 5., 0.1), p("hold", "Exit on the close N days after entry", 3., 1., 10., 1.)],
        "kftsm5_inside3" => vec![p("hold", "Exit on the close N days after entry", 3., 1., 10., 1.)],
        "kftsm5_star" => vec![p("avg", "Average body days (printed 20)", 20., 5., 100., 1.)],
        "kftsm5_rudd_dip" | "kftsm5_rudd_delayed" => vec![p("hold", "Minutes the high must hold", 30., 5., 120., 5.)],
        "kftsm5_rudd_consol" => vec![p("hug", "Hour's high within this share of the opening range", 0.25, 0., 1., 0.05), p("reverse", "1 = close and sell the range low after a false breakout", 0., 0., 1., 1.)],
        "kftsm5_rudd_early" => vec![p("days", "Days in the average opening range", 10., 2., 100., 1.)],
        "kftsm5_rudd_wide" => vec![p("near", "Close within this share of the range from the extreme", 0.25, 0.05, 0.5, 0.05), p("days", "Days in the average range", 10., 2., 100., 1.)],
        "kftsm5_rudd_gap" => vec![p("gap", "Minimum opening gap, %", 0.50, 0.05, 5., 0.05)],
        "kftsm5_williams_mon" => vec![],
        "kftsm5_jackson" => vec![],
        "kftsm5_mcginley5" | "kftsm5_vix_ema" => vec![],
        "kftsm5_meyers" => vec![p("n", "Look-back bars", 6., 2., 25., 1.), p("a", "Power of n", 0.75, 0., 1.5, 0.05), p("hi", "High threshold", 0.50, 0., 5., 0.05), p("lo", "Low threshold", 1.05, 0., 5., 0.05), p("fall", "Low range: 0 = as printed L(t) - H(t-n) (buys only), 1 = our reading H(t-n) - L(t)", 0., 0., 1., 1.)],
        "kftsm5_rates_inflation" => vec![],
        "kftsm5_rates_sentiment" => vec![],
        "kftsm5_wheat_weekday" => vec![],
        "kftsm5_bond_weekday" => vec![],
        "kftsm5_maxwell3" => vec![p("fast", "Average-off days", 5., 2., 100., 1.), p("slow", "Weighted average days", 10., 3., 200., 1.)],
        "kftsm5_timegoal" => vec![p("swing", "Swing days each side (not printed)", 5., 2., 30., 1.), p("window", "Days the time-goal stays valid (not printed)", 5., 0., 30., 1.)],
        "kftsm5_divindex" => vec![p("fast", "Fast average days", 10., 2., 100., 1.), p("slow", "Slow average and deviation days", 40., 3., 300., 1.), p("f", "Band factor", 1.0, 0.1, 4., 0.1)],
        "kftsm5_dmi2" => vec![p("n", "DMI days", 2., 2., 30., 1.)],
        "kftsm5_donchian520" => vec![p("fast", "Fast average days", 5., 2., 100., 1.), p("slow", "Slow average and ATR days", 20., 3., 300., 1.), p("k", "ATR multiple", 1.0, 0., 4., 0.25)],
        "kftsm5_ewo" => vec![p("n", "Extreme days (not printed)", 35., 5., 200., 1.), p("trigger", "Trigger fraction of the extreme (not printed)", 0.7, 0., 1., 0.05)],
        "kftsm5_rattlesnake" => vec![p("day_before", "1 = squeeze only on the day before the cross; 0 = any day of the stretch", 0., 0., 1., 1.)],
        "kftsm5_lorca" => vec![p("bar", "Bar minutes (30; the figure also shows 60)", 30., 30., 60., 30.)],
        "kftsm5_kst" => vec![p("line", "ROC line: 0 = 18 weeks smoothed 9, 1 = 9-period ROC", 0., 0., 1., 1.), p("fourth", "Fourth term ROC length (formula 6, list 9)", 6., 6., 9., 3.), p("scale", "KST divided by (10; 1 = as printed)", 10., 1., 10., 9.)],
        "kftsm5_williams_r" => vec![p("two", "Close above: 0 = the previous close, 1 = both previous closes", 0., 0., 1., 1.)],
        "kftsm5_putcall" => vec![p("n", "Smoothing days (not printed)", 10., 1., 50., 1.), p("level", "Ratio level (printed 0.65)", 0.65, 0.4, 1.2, 0.01), p("buy", "1 = buy instead of sell", 0., 0., 1., 1.)],
        "kftsm5_kurt_fade" => vec![p("k", "Kurtosis days", 40., 10., 100., 1.), p("s", "Skew days", 15., 5., 100., 1.), p("stop", "Stop: low / high of the past days", 10., 2., 100., 1.), p("vol", "Minimum 10-day average true range, % of close", 0., 0., 10., 0.1)],
        _ => return None,
    })
}

/// Exponential average that starts at the first finite value.
fn smooth(v: &[f64], a: f64) -> Vec<f64> {
    let mut last = f64::NAN;
    v.iter().map(|&x| { if x.is_finite() { last = if last.is_nan() { x } else { last + a * (x - last) }; } last }).collect()
}

/// Always-in: at the close where `v` changes sign, take that side. Zero keeps the previous side.
fn sign_cross(x: &Ctx, v: &[f64], from: usize, to: usize) -> Vec<Trade> {
    let mut pos = Book::new();
    let mut side = 0.0;
    for t in 0..=to {
        let s = if v[t] > 0.0 { 1.0 } else if v[t] < 0.0 { -1.0 } else { side };
        if s != side && side != 0.0 && t >= from { pos.enter(s, t, x.c[t], "close"); }
        side = s;
    }
    pos.done(to, x.c[to])
}

/// Flat only: enter at the close of a signal day, leave on the close `days` bars later.
fn hold(x: &Ctx, from: usize, to: usize, days: usize, signal: impl Fn(usize) -> f64) -> Vec<Trade> {
    let mut pos = Book::new();
    for t in from..=to {
        if pos.entry_bar().is_some_and(|e| t >= e + days) { pos.exit(t, x.c[t], "days held"); }
        if pos.side() == 0.0 && t < to {
            let s = signal(t);
            if s != 0.0 { pos.enter(s, t, x.c[t], "close"); }
        }
    }
    pos.done(to, x.c[to])
}

/// +1 morning star, -1 evening star ending on bar `t`; `body` = close - open.
fn star(o: &[f64], c: &[f64], body: &[f64], t: usize, k: usize) -> f64 {
    let avg = |i: usize| body[i + 1 - k..=i].iter().map(|b| b.abs()).sum::<f64>() / k as f64;
    if !(body[t - 2].abs() > avg(t - 2) && body[t - 1].abs() < avg(t - 1) && body[t].abs() > avg(t)) { return 0.0; }
    for d in [1.0, -1.0] {
        if d * body[t - 2] < 0.0 && d * body[t - 1] > 0.0 && d * body[t] > 0.0 && d * (c[t - 2] - o[t - 1]) > 0.0 && d * (o[t] - c[t - 1]) > 0.0 { return d; }
    }
    0.0
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(0., |d| d.def));
    let len = |k: &str| g(k).round().max(1.) as usize;
    if INTRA.contains(&id) { return Some(intraday(id, x, from, to, &g)); }
    if id.starts_with("kftsm5_corn_") { return Some(corn(id == "kftsm5_corn_bear", x, from, to)); }
    let n = x.r.len();
    let vol = |t: usize| x.r[t].volume.unwrap_or(f64::NAN);
    Some(match id {
        "kftsm5_force13" => {
            let raw: Vec<f64> = (0..n).map(|t| if t == 0 { f64::NAN } else { (x.c[t] - x.c[t - 1]) * vol(t) }).collect();
            // The printed constant for 13 days is 0.1428, a truncation of 2/(13+1).
            let a = if len("n") == 13 { 0.1428 } else { 2.0 / (len("n") as f64 + 1.0) };
            sign_cross(x, &smooth(&raw, a), from, to)
        }
        "kftsm5_vwmacd" => {
            let vw = |t: usize, m: usize| {
                if t + 1 < m { return f64::NAN; }
                let (pv, v) = (t + 1 - m..=t).fold((0.0, 0.0), |(pv, v), i| (pv + x.c[i] * vol(i), v + vol(i)));
                if v > 0.0 { pv / v } else { f64::NAN }
            };
            let line: Vec<f64> = (0..n).map(|t| vw(t, len("fast")) - vw(t, len("slow"))).collect();
            let signal = smooth(&line, g("k"));
            let diff: Vec<f64> = line.iter().zip(&signal).map(|(a, b)| a - b).collect();
            sign_cross(x, &diff, from, to)
        }
        "kftsm5_stokes_rsi2d" => {
            // Differences of this series are the 2-day changes c[t] - c[t-2].
            let pair: Vec<f64> = (0..n).map(|t| x.c[t] + x.c[t.saturating_sub(1)]).collect();
            let r = rsi(&pair, len("n"));
            let (low, high) = (g("low"), g("high"));
            let mut pos = Book::new();
            let mut pend = 0.0;
            for t in from.max(1)..=to {
                if pos.entry_bar().is_some_and(|e| t > e) { pos.exit(t, x.c[t], "one day later"); }
                if pend != 0.0 { pos.enter(pend, t, x.c[t], "close"); pend = 0.0; continue; }
                if t == to { break; }
                if pos.side() == 0.0 {
                    if r[t - 1] >= low && r[t] < low { pend = 1.0; } else if r[t - 1] <= high && r[t] > high { pend = -1.0; }
                }
            }
            pos.done(to, x.c[to])
        }
        "kftsm5_key_reversal" => {
            let (nn, mult) = (len("n"), g("mult"));
            let tr: Vec<f64> = (0..n).map(|i| if i == 0 { x.h[0] - x.l[0] } else { x.h[i].max(x.c[i - 1]) - x.l[i].min(x.c[i - 1]) }).collect();
            hold(x, from, to, len("hold"), |t| {
                if t < nn.max(21) || (mult > 0.0 && tr[t] <= mult * tr[t - 20..t].iter().sum::<f64>() / 20.0) { return 0.0; }
                let avg = x.c[t - nn..t].iter().sum::<f64>() / nn as f64;
                let (hh, ll) = x.h[t - nn..t].iter().zip(&x.l[t - nn..t]).fold((f64::MIN, f64::MAX), |a, (h, l)| (a.0.max(*h), a.1.min(*l)));
                if x.c[t - 1] > avg && x.h[t] >= hh && x.l[t] < x.l[t - 1] && x.c[t] < x.c[t - 1] { -1.0 }
                else if x.c[t - 1] < avg && x.l[t] <= ll && x.h[t] > x.h[t - 1] && x.c[t] > x.c[t - 1] { 1.0 }
                else { 0.0 }
            })
        }
        "kftsm5_inside3" => hold(x, from, to, len("hold"), |t| {
            if t < 3 || !(x.h[t - 1] < x.h[t - 2] && x.l[t - 1] > x.l[t - 2]) { return 0.0; }
            if x.c[t - 2] > x.c[t - 3] && x.c[t] > x.c[t - 1] { 1.0 } else if x.c[t - 2] < x.c[t - 3] && x.c[t] < x.c[t - 1] { -1.0 } else { 0.0 }
        }),
        "kftsm5_kst" => kst(x, from, to, g("line") >= 0.5, len("fourth"), g("scale")),
        "kftsm5_williams_r" => williams_r(x, from, to, g("two") >= 0.5),
        "kftsm5_williams_mon" => williams_mon(x, from, to),
        "kftsm5_putcall" => {
            let Some(v) = x.series(super::phbt::CBOE_PCR) else { return Some(vec![]) };
            putcall(x, v, from, to, len("n"), g("level"), g("buy") >= 0.5)
        }
        "kftsm5_divindex" => divindex(x, from, to, len("fast"), len("slow"), g("f")),
        "kftsm5_dmi2" => dmi2(x, from, to, len("n")),
        "kftsm5_donchian520" => donchian520(x, from, to, len("fast"), len("slow"), g("k")),
        "kftsm5_ewo" => ewo(x, from, to, len("n"), g("trigger")),
        "kftsm5_rattlesnake" => rattlesnake(x, from, to, g("day_before") >= 0.5),
        "kftsm5_maxwell3" => maxwell3(x, from, to, len("fast"), len("slow")),
        "kftsm5_timegoal" => timegoal(x, from, to, len("swing"), len("window")),
        "kftsm5_wheat_weekday" => wheat_weekday(x, from, to),
        "kftsm5_bond_weekday" => bond_weekday(x, from, to),
        "kftsm5_rates_inflation" => rates_inflation(x, from, to),
        "kftsm5_rates_sentiment" => rates_sentiment(x, from, to),
        "kftsm5_mcginley5" => mcginley5(x, from, to),
        "kftsm5_vix_ema" => sign_cross(x, &marketsci(&x.vix.close), from, to),
        "kftsm5_star" => {
            let k = len("avg");
            let body: Vec<f64> = (0..n).map(|i| x.c[i] - x.o[i]).collect();
            hold(x, from, to, 1, |t| if t < k + 1 { 0.0 } else { star(&x.o, &x.c, &body, t, k) })
        }
        "kftsm5_kurt_fade" => {
            let (nk, ns, look) = (len("k"), len("s"), len("stop"));
            // PDF p.62: sum of fourth powers / ((n - 1) x sample sigma^4), less 3.
            let kurt: Vec<f64> = (0..n).map(|i| {
                if i + 1 < nk { return f64::NAN; }
                let w = &x.c[i + 1 - nk..=i];
                let m = w.iter().sum::<f64>() / nk as f64;
                let var = w.iter().map(|c| (c - m).powi(2)).sum::<f64>() / (nk as f64 - 1.0);
                w.iter().map(|c| (c - m).powi(4)).sum::<f64>() / ((nk as f64 - 1.0) * var * var) - 3.0
            }).collect();
            let skew = super::moont::skew(&x.c, ns, false);
            let tr: Vec<f64> = (0..n).map(|i| if i == 0 { x.h[0] - x.l[0] } else { x.h[i].max(x.c[i - 1]) - x.l[i].min(x.c[i - 1]) }).collect();
            let atr = crate::connors::sma(&tr, 10);
            let tick = super::elcim::tick(x);
            let mut pos = Book::new();
            for t in 1.max(look)..=to {
                let d = pos.side();
                if d != 0.0 {
                    let past = t - look..t;
                    let stop = if d > 0.0 { past.map(|i| x.l[i]).fold(f64::MAX, f64::min) - tick } else { past.map(|i| x.h[i]).fold(f64::MIN, f64::max) + tick };
                    if (d > 0.0 && x.l[t] <= stop) || (d < 0.0 && x.h[t] >= stop) { pos.exit(t, if d > 0.0 { x.o[t].min(stop) } else { x.o[t].max(stop) }, "10-day stop"); }
                }
                if t < from || !(atr[t] / x.c[t] * 100.0 > g("vol")) { continue; }
                let side = if kurt[t - 1] <= 0.0 && kurt[t] > 0.0 && skew[t] < 0.0 { 1.0 } else if kurt[t - 1] >= 0.0 && kurt[t] < 0.0 && skew[t] > 0.0 { -1.0 } else { 0.0 };
                if side != 0.0 { pos.enter(side, t, x.c[t], "close"); }
            }
            pos.done(to, x.c[to])
        }
        "kftsm5_ma40_stoch5" => {
            let ma = crate::connors::sma(&x.c, len("ma"));
            let k = len("k");
            let (mut trend, mut pos) = (0.0, Book::new());
            for t in 1..=to {
                if ma[t] > ma[t - 1] { trend = 1.0 } else if ma[t] < ma[t - 1] { trend = -1.0 }
                if t < from || t + 1 < k { continue; }
                if pos.side() != 0.0 && trend == -pos.side() { pos.exit(t, x.c[t], "trend turned"); }
                let hh = x.h[t + 1 - k..=t].iter().fold(f64::MIN, |a, &b| a.max(b));
                let ll = x.l[t + 1 - k..=t].iter().fold(f64::MAX, |a, &b| a.min(b));
                let st = 100.0 * (x.c[t] - ll) / (hh - ll);
                if pos.side() == 0.0 && ((trend > 0.0 && st < g("low")) || (trend < 0.0 && st > g("high"))) { pos.enter(trend, t, x.c[t], "close"); }
            }
            pos.done(to, x.c[to])
        }
        _ => {
            let (fast, slow) = (crate::connors::sma(&x.c, len("fast")), crate::connors::sma(&x.c, len("slow")));
            let dir = |m: &[f64], t: usize, was: f64| if m[t] > m[t - 1] { 1.0 } else if m[t] < m[t - 1] { -1.0 } else { was };
            let (mut df, mut ds) = (0.0, 0.0);
            let mut pos = Book::new();
            for t in 1..=to {
                let was = df;
                df = dir(&fast, t, df);
                ds = dir(&slow, t, ds);
                if t < from { continue; }
                if pos.side() != 0.0 && ds == -pos.side() { pos.exit(t, x.c[t], "slow average turned"); }
                if ds != 0.0 && was == ds && df == -ds { pos.enter(ds, t, x.c[t], "close"); }
            }
            pos.done(to, x.c[to])
        }
    })
}

/// Simple average and population deviation of v[t+1-n..=t]; NaN before n values.
fn mean_sd(v: &[f64], t: usize, n: usize) -> (f64, f64) {
    if t + 1 < n { return (f64::NAN, f64::NAN); }
    let w = &v[t + 1 - n..=t];
    let m = w.iter().sum::<f64>() / n as f64;
    (m, (w.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / n as f64).sqrt())
}

fn divindex(x: &Ctx, from: usize, to: usize, fast: usize, slow: usize, f: f64) -> Vec<Trade> {
    let c = &x.c;
    let diff: Vec<f64> = (0..c.len()).map(|t| if t == 0 { f64::NAN } else { c[t] - c[t - 1] }).collect();
    let ma = |t: usize, n: usize| mean_sd(c, t, n).0;
    let di: Vec<f64> = (0..c.len()).map(|t| { let s = mean_sd(&diff, t, slow).1; (ma(t, fast) - ma(t, slow)) / (s * s) }).collect();
    let mut pos = Book::new();
    for t in from.max(1)..=to {
        let (side, v) = (pos.side(), di[t]);
        if side * v > 0.0 || (side != 0.0 && v == 0.0) { pos.exit(t, c[t], "index crossed zero"); }
        let band = f * mean_sd(&di, t, slow).1;
        // SMA_t - SMA_t-1 has the sign of C[t] - C[t-n]; subtracting the two means turns a flat average into float noise
        let trend = if t >= slow { c[t] - c[t - slow] } else { f64::NAN };
        if t < to && v < -band && trend > 0.0 { pos.enter(1.0, t, c[t], "close"); }
        if t < to && v > band && trend < 0.0 { pos.enter(-1.0, t, c[t], "close"); }
    }
    pos.done(to, c[to])
}

fn dmi2(x: &Ctx, from: usize, to: usize, n: usize) -> Vec<Trade> {
    let mirror: Vec<_> = x.r.iter().map(|r| { let mut m = r.clone(); (m.high, m.low, m.close) = (-r.low, -r.high, -r.close); m }).collect();
    let (pdi, adx) = crate::connors::dmi(&x.r, n);
    let mdi = crate::connors::dmi(&mirror, n).0;
    let mut pos = Book::new();
    for t in from.max(1)..=to {
        let sm = (adx[t] + adx[t - 1]) / 2.0;
        let up = crate::connors::di_gt(pdi[t], mdi[t]);
        let down = crate::connors::di_gt(mdi[t], pdi[t]);
        let (rise, fall) = (adx[t] > sm + 1e-9, adx[t] < sm - 1e-9);
        let want = if up && rise { 1.0 } else if down && fall { -1.0 } else { 0.0 };
        if pos.side() != 0.0 && pos.side() != want { pos.exit(t, x.c[t], "a condition turned"); }
        if want != 0.0 && t < to { pos.enter(want, t, x.c[t], "close"); }
    }
    pos.done(to, x.c[to])
}

fn donchian520(x: &Ctx, from: usize, to: usize, fast: usize, slow: usize, k: f64) -> Vec<Trade> {
    let atr = crate::connors::atr(&x.r, slow);
    let mut pos = Book::new();
    for t in from.max(1)..=to {
        let (a, b) = (mean_sd(&x.c, t - 1, fast).0, mean_sd(&x.c, t - 1, slow).0);
        let band = k * atr[t - 1];
        if !(a.is_finite() && b.is_finite() && band.is_finite()) { continue; }
        let c = x.c[t];
        let (above, below) = (c > a.max(b) + band, c < a.min(b) - band);
        let out_long = c < a.max(b) - band;
        let out_short = c > a.min(b) + band;
        if (pos.side() > 0.0 && out_long) || (pos.side() < 0.0 && out_short) { pos.exit(t, c, "back through an average"); }
        if t < to && above { pos.enter(1.0, t, c, "close"); }
        if t < to && below { pos.enter(-1.0, t, c, "close"); }
    }
    pos.done(to, x.c[to])
}

fn ewo(x: &Ctx, from: usize, to: usize, n: usize, trigger: f64) -> Vec<Trade> {
    let mean: Vec<f64> = x.r.iter().map(|r| (r.high + r.low) / 2.0).collect();
    let e: Vec<f64> = (0..mean.len()).map(|t| mean_sd(&mean, t, 5).0 - mean_sd(&mean, t, 35).0).collect();
    let mut pos = Book::new();
    let mut trend = 0.0;
    for t in (34 + n)..=to {
        let w = &e[t + 1 - n..=t];
        let (hi, lo) = (w.iter().copied().fold(f64::MIN, f64::max), w.iter().copied().fold(f64::MAX, f64::min));
        if e[t] >= hi || (trend < 0.0 && e[t] < 0.0 && e[t] > trigger * lo) { trend = 1.0; }
        else if e[t] <= lo || (trend > 0.0 && e[t] > 0.0 && e[t] < trigger * hi) { trend = -1.0; }
        if t >= from && t < to && trend != 0.0 { pos.enter(trend, t, x.c[t], "close"); }
    }
    pos.done(to, x.c[to])
}

fn rattlesnake(x: &Ctx, from: usize, to: usize, day_before: bool) -> Vec<Trade> {
    let typ: Vec<f64> = x.r.iter().map(|r| (r.high + r.low + r.close) / 3.0).collect();
    let range: Vec<f64> = x.r.iter().map(|r| r.high - r.low).collect();
    let vol: Vec<f64> = x.r.iter().map(|r| r.volume.unwrap_or(f64::NAN)).collect();
    let flow: Vec<f64> = x.r.iter().zip(&vol).map(|(r, v)| if r.high > r.low { (2.0 * r.close - r.high - r.low) / (r.high - r.low) * v } else { 0.0 * v }).collect();
    let cmf = |t: usize| mean_sd(&flow, t, 21).0 / mean_sd(&vol, t, 21).0;
    let squeeze = |t: usize| {
        let ((m, sd), k, w) = (mean_sd(&x.c, t, 20), mean_sd(&typ, t, 20).0, mean_sd(&range, t, 20).0);
        m + 2.0 * sd < k + w && m - 2.0 * sd > k - w
    };
    let mut pos = Book::new();
    let mut seen = false; // a squeeze since the oscillator took its present side
    for t in 1..to {
        let (was, now) = (cmf(t - 1), cmf(t));
        let sq = if day_before { squeeze(t - 1) } else { seen };
        if t >= from && sq && was < 0.0 && now > 0.0 { pos.enter(1.0, t, x.c[t], "close"); }
        if t >= from && sq && was > 0.0 && now < 0.0 { pos.enter(-1.0, t, x.c[t], "close"); }
        seen = squeeze(t) || (seen && was * now > 0.0);
    }
    pos.done(to, x.c[to])
}

fn maxwell3(x: &Ctx, from: usize, to: usize, fast: usize, slow: usize) -> Vec<Trade> {
    let c = &x.c;
    let mut off = vec![f64::NAN; c.len()];
    for t in 0..c.len() {
        off[t] = if t + 1 < fast { f64::NAN } else if t + 1 == fast { mean_sd(c, t, fast).0 } else { ((fast - 1) as f64 * off[t - 1] + c[t]) / fast as f64 };
    }
    let wma = |t: usize| if t + 1 < slow { f64::NAN } else { (0..slow).map(|k| (slow - k) as f64 * c[t - k]).sum::<f64>() / (slow * (slow + 1) / 2) as f64 };
    // the bar each average last changed side
    let (mut a, mut b) = ((0.0, 0), (0.0, 0));
    let mut pos = Book::new();
    for t in 0..=to {
        for (state, v) in [(&mut a, off[t]), (&mut b, wma(t))] {
            let s = if c[t] > v + 1e-9 * c[t].abs() { 1.0 } else if c[t] < v - 1e-9 * c[t].abs() { -1.0 } else { continue };
            if s != state.0 { *state = (s, t); }
        }
        if t < from { continue; }
        let tol = 1e-9 * c[t].abs();
        // a cross against the position, not merely the wrong side (the entry requires the 5-day to lag)
        if t > 0 && pos.side() * (off[t - 1] - wma(t - 1)) >= -tol && pos.side() * (off[t] - wma(t)) < -tol { pos.exit(t, c[t], "averages crossed back"); }
        if t < to && a.0 != 0.0 && a.0 == b.0 && b.1 < a.1 && a.1 == t { pos.enter(a.0, t, c[t], "close"); }
    }
    pos.done(to, c[to])
}

fn timegoal(x: &Ctx, from: usize, to: usize, swing: usize, window: usize) -> Vec<Trade> {
    let r = &x.r;
    let mut goals: Vec<usize> = vec![];
    let mut last: [Option<usize>; 2] = [None, None];
    let mut stop = f64::NAN;
    let mut pos = Book::new();
    for t in 0..=to {
        if t >= 2 * swing {
            let i = t - swing;
            let w = &r[t - 2 * swing..=t];
            let found = [w.iter().all(|b| r[i].low <= b.low), w.iter().all(|b| r[i].high >= b.high)];
            for k in 0..2 {
                if !found[k] { continue; }
                if let Some(prev) = last[k] {
                    let goal = i + (1.618 * (i - prev) as f64).round() as usize;
                    if goal >= t { goals.push(goal); }
                }
                last[k] = Some(i);
            }
        }
        if t < from || t < 5 { continue; }
        let side = pos.side();
        if side > 0.0 && r[t].low <= stop { pos.exit(t, stop.min(r[t].open), "stop"); }
        if side < 0.0 && r[t].high >= stop { pos.exit(t, stop.max(r[t].open), "stop"); }
        if t == to || !goals.iter().any(|&g| g <= t && t <= g + window) { continue; }
        let w = &r[t - 5..t];
        let (hi, lo) = (w.iter().map(|b| b.high).fold(f64::MIN, f64::max), w.iter().map(|b| b.low).fold(f64::MAX, f64::min));
        for (d, hit, level) in [(1.0, r[t].close > hi, lo), (-1.0, r[t].close < lo, hi)] {
            if hit && pos.side() != d { pos.enter(d, t, r[t].close, "close"); stop = level; }
        }
    }
    pos.done(to, x.c[to])
}

/// ISO weekday, 1 = Monday.
fn weekday(date: &str) -> i64 {
    let n = |a: usize, b: usize| date[a..b].parse::<i64>().unwrap_or(1);
    (crate::books::atm03::weekday(crate::books::mzwws::dnum(n(0, 4), n(5, 7), n(8, 10))) + 6) % 7 + 1
}

/// True when the bars ending at t are Monday .. `day` of one week with no day missing.
fn week_to(x: &Ctx, t: usize, day: i64) -> bool {
    let k = day as usize;
    t >= k && (0..k).all(|i| weekday(&x.r[t - i].date) == day - i as i64)
}

fn move_of(x: &Ctx, t: usize) -> f64 {
    let d = x.c[t] - x.c[t - 1];
    if d.abs() <= 1e-9 * x.c[t].abs() { 0.0 } else { d.signum() }
}

fn wheat_weekday(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let mut pos = Book::new();
    for t in from..=to {
        pos.exit(t, x.c[t], "next close");
        if t == to { break; }
        let d = if week_to(x, t, 3) {
            -move_of(x, t - 2)
        } else if week_to(x, t, 4) {
            let (mon, tue) = (move_of(x, t - 3), move_of(x, t - 2));
            if tue == 0.0 { 0.0 } else if tue == -mon { -mon } else { mon }
        } else {
            0.0
        };
        if d != 0.0 { pos.enter(d, t, x.c[t], "close"); }
    }
    pos.done(to, x.c[to])
}

fn bond_weekday(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let mut pos = Book::new();
    for t in from..=to {
        if let Some(e) = pos.entry_bar() {
            if t > e + 1 || move_of(x, t) <= 0.0 { pos.exit(t, x.c[t], "cover"); }
        }
        if t < to && week_to(x, t, 2) && move_of(x, t - 1) > 0.0 && move_of(x, t) < 0.0 { pos.enter(-1.0, t, x.c[t], "close"); }
    }
    pos.done(to, x.c[to])
}

/// `decide`: None = no decision on this bar; Some(None) = neither forecast holds, so out (R4 #1034).
fn rates_trade(x: &Ctx, from: usize, to: usize, decide: impl Fn(usize) -> Option<Option<bool>>) -> Vec<Trade> {
    let mut pos = Book::new();
    for t in from..to {
        match decide(t) {
            Some(Some(up)) => pos.enter(if up { -1.0 } else { 1.0 }, t, x.c[t], "close"),
            Some(None) => pos.exit(t, x.c[t], "neither forecast holds"),
            None => {}
        }
    }
    pos.done(to, x.c[to])
}

/// The bill print of the bar before (a print is published the next day, R4 #372); a missing day keeps the last print.
fn lagged(v: &[f64]) -> Vec<f64> {
    let mut last = f64::NAN;
    let mut out = vec![];
    for &a in v {
        out.push(last);
        if a.is_finite() { last = a; }
    }
    out
}

fn rates_inflation(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let (Some(bill), Some(cpi)) = (x.series("DTB3"), x.series("CPIAUCNS_yoy_release")) else { return vec![] };
    let bill = lagged(bill);
    let r: Vec<f64> = (0..x.c.len()).map(|t| if bill[t] > 0.0 { 1.0 - cpi[t] / bill[t] } else { f64::NAN }).collect();
    rates_trade(x, from, to, |t| {
        if t < 63 { return None; }
        let iyo = r[t] - mean_sd(&r, t, 20).0;
        if !r[t].is_finite() { None }
        else if (r[t] < 0.2 || iyo < 0.0) && bill[t] > bill[t - 63] { Some(Some(true)) }
        else if (r[t] > 0.3 || iyo > 0.5) && bill[t] < bill[t - 63] { Some(Some(false)) }
        else { Some(None) }
    })
}

fn rates_sentiment(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let (Some(bill), Some(cs)) = (x.series("DTB3"), x.series("BOU_UMCSENT")) else { return vec![] };
    let bill = lagged(bill);
    // last bar of every month, known from the next bar's date
    let ends: Vec<usize> = (0..x.r.len() - 1).filter(|&t| x.r[t].date[..7] != x.r[t + 1].date[..7]).collect();
    rates_trade(x, from, to, |t| {
        let m = ends.binary_search(&t).ok()?;
        if m < 12 { return None; }
        let (now, a, b, y) = (cs[t], cs[ends[m - 12]], cs[ends[m - 11]], bill[ends[m - 4]]);
        if now > a && now > b && bill[t] > y { Some(Some(true)) }
        else if now < a && now < b && bill[t] < y { Some(Some(false)) }
        else { Some(None) }
    })
}

fn meyers(x: &Ctx, from: usize, to: usize, g: &dyn Fn(&str) -> f64) -> Vec<Trade> {
    let (n, a, hi, lo) = (g("n").round().max(2.) as usize, g("a"), g("hi"), g("lo"));
    let sign = if g("fall") >= 0.5 { -1.0 } else { 1.0 };
    let mut pos = Minute::default();
    for i in from..=to {
        let Some(day) = session(x, i) else { continue };
        let t = x.r[i].ticker.as_str();
        let out = session_close(t) - 5;
        let tr: Vec<f64> = (0..day.len()).map(|k| {
            let prev = day[k.saturating_sub(1)].c;
            day[k].h.max(prev) - day[k].l.min(prev)
        }).collect();
        // (NHR, NLR) of bar k >= n
        let range = |k: usize| {
            let scale = (n as f64).powf(a) * tr[k + 1 - n..=k].iter().sum::<f64>() / n as f64;
            ((day[k].h - day[k - n].l) / scale, sign * (day[k].l - day[k - n].h) / scale)
        };
        for k in 2 * n - 1..day.len() {
            let z = day[k];
            if z.m >= out { break; }
            let (up, down) = (k + 1 - n..=k).map(range).fold((f64::MIN, f64::MIN), |m, v| (m.0.max(v.0), m.1.max(v.1)));
            let d = if up > hi && down < lo { 1.0 } else if down > lo && up < hi { -1.0 } else { 0.0 };
            if d != 0.0 && pos.dir() != d {
                pos.at(t, z.m, Fill::Close);
                pos.enter(d, i, z.c, "close", "range breakout");
            }
        }
        if pos.dir() != 0.0 {
            if let Some(z) = day.iter().find(|z| z.m >= out).or(day.last()) {
                pos.at(t, z.m, Fill::Close);
                pos.exit(i, z.c, "5 minutes before the close");
            }
        }
    }
    pos.finish(to, x.c[to])
}

/// VIX 10-day SMA minus 10-day EMA: positive (EMA below) is long.
fn marketsci(vix: &[f64]) -> Vec<f64> {
    let ema = smooth(vix, 2.0 / 11.0);
    let mut last: Vec<f64> = Vec::new(); // the average runs over the days that have a VIX close
    (0..vix.len()).map(|t| {
        if !vix[t].is_finite() { return f64::NAN; }
        last.push(vix[t]);
        if last.len() < 10 { f64::NAN } else { last[last.len() - 10..].iter().sum::<f64>() / 10.0 - ema[t] }
    }).collect()
}

fn mcginley5(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let year = |t: usize| &x.r[t].date[..4];
    let mut pos = Book::new();
    for t in from.max(5)..=to {
        // last bar of its year, known from the next bar
        if x.r.get(t + 1).is_some_and(|n| n.date[..4] != x.r[t].date[..4]) { pos.exit(t, x.c[t], "year end"); }
        let fifth = x.r[t].date[5..7] == *"01" && year(t - 4) == year(t) && year(t - 5) != year(t);
        if fifth && t < to && (t - 4..=t).all(|k| x.c[k] > x.c[k - 1]) { pos.enter(1.0, t, x.c[t], "close"); }
    }
    pos.done(to, x.c[to])
}

/// Month-end rules on the position of the unadjusted close in the same month's 5-year range. No trades without RAW.Close.
fn corn(bear: bool, x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let Some(raw) = crate::futures::raw_close(x) else { return Vec::new() };
    let n = x.r.len();
    let ym = |i: usize| (x.r[i].date[..4].parse::<i32>().unwrap_or(0), x.r[i].date[5..7].parse::<u8>().unwrap_or(0));
    // A month's last bar is known only once a bar of the next month exists.
    let ends: std::collections::BTreeMap<(i32, u8), usize> = (0..n.saturating_sub(1)).filter(|&i| ym(i) != ym(i + 1)).map(|i| (ym(i), i)).collect();
    let level = |y: i32, m: u8| -> Option<f64> {
        let v: Vec<f64> = (y - 4..=y).map(|k| ends.get(&(k, m)).map(|&i| raw[i])).collect::<Option<_>>()?;
        let (lo, hi) = v.iter().fold((f64::MAX, f64::MIN), |(a, b), &c| (a.min(c), b.max(c)));
        (hi > lo).then(|| 100.0 * (v[4] - lo) / (hi - lo))
    };
    let mut pos = Book::new();
    let mut until = None; // (year, month) whose last close ends the trade
    for t in 0..=to {
        let (y, m) = ym(t);
        if ends.get(&(y, m)) != Some(&t) { continue; }
        if until == Some((y, m)) { pos.exit(t, x.c[t], "month-end exit"); until = None; }
        if t < from || pos.side() != 0.0 { continue; }
        let Some(l) = level(y, m) else { continue };
        let go = match (bear, m) {
            (false, 4) if l < 50.0 => Some((1.0, 7)),
            (false, 7) if l > 65.0 => Some((-1.0, 10)),
            (true, 1) if l > 65.0 => Some((-1.0, 10)),
            _ => None,
        };
        if let Some((side, out)) = go { pos.enter(side, t, x.c[t], "close"); until = Some((y, out)); }
    }
    pos.done(to, x.c[to])
}

/// The three day rules, walked on the day's 1-minute bars.
fn intraday(id: &str, x: &Ctx, from: usize, to: usize, g: &dyn Fn(&str) -> f64) -> Vec<Trade> {
    if id.starts_with("kftsm5_rudd_") { return rudd(id, x, from, to, g); }
    if id == "kftsm5_shock_fade" { return shock(x, from, to, g); }
    if id == "kftsm5_jackson" { return jackson(x, from, to); }
    if id == "kftsm5_meyers" { return meyers(x, from, to, g); }
    if id == "kftsm5_lorca" { return lorca(x, from, to, g("bar").round() as u16); }
    let mut pos = Minute::default();
    let bar = g("bar").round().clamp(5., 120.) as u16;
    for i in from..=to {
        let Some(m) = crate::intraday_w2b::day(x, i) else { continue };
        let t = x.r[i].ticker.as_str();
        let (open, close) = (crate::intraday::session_open(t, &x.r[i].date), session_close(t));
        let Some(last) = m.last().copied() else { continue };
        if id == "kftsm5_midday_sr" {
            const NOON: u16 = 12 * 60;
            let (pm, am): (Vec<Bar1>, Vec<Bar1>) = m.iter().filter(|z| z.m >= open).partition(|z| z.m >= NOON);
            if am.is_empty() { continue; }
            let (hi, lo) = (am.iter().fold(f64::MIN, |a, z| a.max(z.h)), am.iter().fold(f64::MAX, |a, z| a.min(z.l)));
            let zone = g("zone") / 100.0 * (hi - lo);
            for b in nbars(&pm, NOON, bar, close) {
                for z in &pm[b.a..b.b] {
                    if pos.dir() > 0.0 && z.l < lo { let px = z.o.min(lo); pos.at_touch(t, z, px); pos.enter(-1.0, i, px, "stop", "morning low broken"); }
                    else if pos.dir() < 0.0 && z.h > hi { let px = z.o.max(hi); pos.at_touch(t, z, px); pos.enter(1.0, i, px, "stop", "morning high broken"); }
                }
                let d = if b.c >= lo && b.c <= lo + zone { 1.0 } else if b.c <= hi && b.c >= hi - zone { -1.0 } else { 0.0 };
                if d != 0.0 && zone > 0.0 { pos.at(t, pm[b.b - 1].m, Fill::Close); pos.enter(d, i, b.c, "close", "reversal at the morning range"); }
            }
            continue;
        }
        // Both other rules need the previous day's last price and act at the first bar's close.
        let Some(prev) = i.checked_sub(1).and_then(|k| crate::intraday_w2b::day(x, k)).and_then(|p| p.last().map(|z| z.c)) else { continue };
        let split = m.partition_point(|z| z.m < open + bar);
        if split == 0 || split == m.len() { continue; }
        let (first, rest) = m.split_at(split);
        let (entry, em) = (first[split - 1].c, first[split - 1].m);
        if id == "kftsm5_first_bar" && g("entry") >= 1.5 { unseen(&mut pos, t, i, first, rest, close); continue; }
        if id == "kftsm5_first_bar" && (entry - prev).abs() < g("minpoints") { continue; }
        let d = if id == "kftsm5_first_bar" {
            if entry > prev { 1.0 } else if entry < prev { -1.0 } else { 0.0 }
        } else {
            let gap = 100.0 * (first[0].o / prev - 1.0);
            if gap <= -g("gap") { 1.0 } else if gap >= g("gap") { -1.0 } else { 0.0 }
        };
        if d == 0.0 { continue; }
        if id == "kftsm5_first_bar" && g("entry") >= 0.5 {
            // p.539: in at the middle of the session, out before its last 15 minutes
            let mid = (open + close) / 2;
            let Some(a) = rest.iter().position(|z| z.m >= mid && z.m < close - 15) else { continue };
            let z = rest[a];
            let out = rest.iter().rev().find(|z| z.m < close - 15).copied().unwrap_or(z);
            if out.m <= z.m { continue; }
            pos.at(t, z.m, Fill::Close);
            pos.enter(d, i, z.c, "close", "midday");
            pos.at(t, out.m, Fill::Close);
            pos.exit(i, out.c, "before the last 15 minutes");
            continue;
        }
        pos.at(t, em, Fill::Close);
        pos.enter(d, i, entry, "close", "entry");
        if id == "kftsm5_gap_hl" {
            let stop = if d > 0.0 { first.iter().fold(f64::MAX, |a, z| a.min(z.l)) } else { first.iter().fold(f64::MIN, |a, z| a.max(z.h)) };
            if let Some(z) = rest.iter().find(|z| if d > 0.0 { z.l <= stop } else { z.h >= stop }) {
                let px = if d > 0.0 { z.o.min(stop) } else { z.o.max(stop) };
                pos.at_touch(t, z, px);
                pos.enter(-d, i, px, "stop", "stop and reverse");
            }
        }
        pos.at(t, last.m, Fill::Close);
        pos.exit(i, last.c, "day's close");
    }
    pos.finish(to, x.c[to])
}

/// p.546: the side whose extreme is not yet seen; a minute touching both ends goes to the one nearer its open.
fn unseen(pos: &mut Minute, t: &str, i: usize, first: &[Bar1], rest: &[Bar1], close: u16) {
    let hi = first.iter().fold(f64::MIN, |a, z| a.max(z.h));
    let lo = first.iter().fold(f64::MAX, |a, z| a.min(z.l));
    for z in rest.iter().filter(|z| z.m < close) {
        if pos.dir() == 0.0 {
            let (up, dn) = (z.h > hi, z.l < lo);
            if !up && !dn { continue; }
            let d = if up && (!dn || (z.o - hi).abs() <= (z.o - lo).abs()) { 1.0 } else { -1.0 };
            let px = if d > 0.0 { z.o.max(hi) } else { z.o.min(lo) };
            pos.at_touch(t, z, px);
            pos.enter(d, i, px, "stop", "first bar range broken");
        } else {
            let d = pos.dir();
            let stop = if d > 0.0 { lo } else { hi };
            if (d > 0.0 && z.l <= stop) || (d < 0.0 && z.h >= stop) {
                let px = if d > 0.0 { z.o.min(stop) } else { z.o.max(stop) };
                pos.at_touch(t, z, px);
                pos.exit(i, px, "stop");
                return;
            }
        }
    }
    if pos.dir() != 0.0 {
        if let Some(last) = rest.iter().rev().find(|z| z.m < close) { pos.at(t, last.m, Fill::Close); pos.exit(i, last.c, "day's close"); }
    }
}

/// Regular-session minute bars of day `i`.
fn session(x: &Ctx, i: usize) -> Option<Vec<Bar1>> {
    let t = x.r[i].ticker.as_str();
    let (open, close) = (crate::intraday::session_open(t, &x.r[i].date), session_close(t));
    let day: Vec<Bar1> = crate::intraday_w2b::day(x, i)?.into_iter().filter(|z| z.m >= open && z.m < close).collect();
    (!day.is_empty()).then_some(day)
}

/// (average, high1, low1, high2, low2) from yesterday's high, low, close (4th ed., PDF p.620).
fn zones(h: f64, l: f64, c: f64) -> (f64, f64, f64, f64, f64) {
    let avg = (h + l + c) / 3.0;
    let (h1, l1) = (2.0 * avg - l, 2.0 * avg - h);
    (avg, h1, l1, avg + h1 - l1, avg + l1 - h1)
}

fn jackson(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let mut pos = Minute::default();
    for i in from..=to {
        let (Some(day), Some(prev)) = (session(x, i), i.checked_sub(1).and_then(|k| session(x, k))) else { continue };
        let t = x.r[i].ticker.as_str();
        let (h, l) = prev.iter().fold((f64::MIN, f64::MAX), |(h, l), z| (h.max(z.h), l.min(z.l)));
        let (avg, h1, l1, h2, l2) = zones(h, l, prev[prev.len() - 1].c);
        let (mut sold, mut bought, mut em) = (false, false, 0u16);
        for z in &day {
            if pos.dir() == 0.0 {
                if !sold && z.h >= h1 {
                    sold = true;
                    let px = z.o.max(h1);
                    if px < h2 { em = z.m; pos.at_touch(t, z, px); pos.enter(-1.0, i, px, "limit", "top of zone 4"); }
                } else if !bought && z.l <= l1 {
                    bought = true;
                    let px = z.o.min(l1);
                    if px > l2 { em = z.m; pos.at_touch(t, z, px); pos.enter(1.0, i, px, "limit", "bottom of zone 3"); }
                }
            }
            let d = pos.dir();
            if d == 0.0 { continue; }
            let stop = if d > 0.0 { l2 } else { h2 };
            if (d > 0.0 && z.l <= stop) || (d < 0.0 && z.h >= stop) {
                let px = if d > 0.0 { z.o.min(stop) } else { z.o.max(stop) };
                pos.at_touch(t, z, px);
                pos.exit(i, px, "stop");
            } else if z.m > em && ((d > 0.0 && z.h >= avg) || (d < 0.0 && z.l <= avg)) {
                let px = if d > 0.0 { z.o.max(avg) } else { z.o.min(avg) };
                pos.at_touch(t, z, px);
                pos.exit(i, px, "average");
            }
        }
        let last = day[day.len() - 1];
        pos.at(t, last.m, Fill::Close);
        pos.exit(i, last.c, "day's close");
    }
    pos.finish(to, x.c[to])
}

fn lorca(x: &Ctx, from: usize, to: usize, n: u16) -> Vec<Trade> {
    // (day row, last minute, high, low, close) of each session bar, with 20 days of warm-up.
    let mut bars: Vec<(usize, u16, f64, f64, f64)> = vec![];
    for i in from.saturating_sub(20)..=to {
        let Some(day) = session(x, i) else { continue };
        let t = x.r[i].ticker.as_str();
        let open = crate::intraday::session_open(t, &x.r[i].date);
        bars.extend(nbars(&day, open, n.max(5), session_close(t)).iter().map(|b| (i, day[b.b - 1].m, b.h, b.l, b.c)));
    }
    let c: Vec<f64> = bars.iter().map(|b| b.4).collect();
    let (xf, xs) = (super::sctraub::ema0(&c, 8), super::sctraub::ema0(&c, 20));
    let v: Vec<f64> = (0..bars.len()).map(|k| {
        if k < 19 { return f64::NAN; }
        let w = &bars[k - 19..=k];
        let lh = w.iter().fold(f64::MAX, |a, b| a.min(b.2));
        let hl = w.iter().fold(f64::MIN, |a, b| a.max(b.3));
        ((xs[k] - lh).powi(2) + (xs[k] - hl).powi(2)) / xs[k] * (xf[k] - xs[k]) / xf[k] * 1e6
    }).collect();
    let top = |k: usize, m: usize| bars[k + 1 - m..=k].iter().all(|b| b.2 <= bars[k].2);
    let mut pos = Minute::default();
    for k in 51..bars.len() {
        let (i, m, h, l, px) = bars[k];
        if i < from { continue; }
        let t = x.r[i].ticker.as_str();
        if pos.dir() < 0.0 {
            if v[k] < 0.0 { pos.at(t, m, Fill::Close); pos.exit(i, px, "indicator below zero"); }
            continue;
        }
        if v[k] <= 0.0 || v[k].is_nan() { continue; }
        let low = v[k - 32..k].iter().copied().fold(f64::MAX, f64::min);
        let one = v[k] < v[k - 12] && v[k] < v[k - 14] && v[k] < v[k - 16] && h - l > bars[k - 1].2 - bars[k - 1].3 && top(k, 12);
        let two = top(k, 16) && (v[k] <= low || v[k - 2] <= low);
        if one || two { pos.at(t, m, Fill::Close); pos.enter(-1.0, i, px, "close", "sell signal"); }
    }
    pos.finish(to, x.c[to])
}

/// Weekly KST (4th ed., PDF p.646). The last week of the data counts only when it reaches Friday.
fn kst(x: &Ctx, from: usize, to: usize, short_line: bool, fourth: usize, scale: f64) -> Vec<Trade> {
    let weeks = super::sctraub::week_groups(x);
    let c: Vec<f64> = weeks.iter().map(|w| x.c[w.1]).collect();
    let roc = |n: usize| -> Vec<f64> { (0..c.len()).map(|k| if k < n { f64::NAN } else { 100.0 * (c[k] / c[k - n] - 1.0) }).collect() };
    let avg = |v: &[f64], n: usize| -> Vec<f64> { (0..v.len()).map(|k| if k + 1 < n { f64::NAN } else { v[k + 1 - n..=k].iter().sum::<f64>() / n as f64 }).collect() };
    let parts = [(4.0, avg(&roc(24), 9)), (3.0, avg(&roc(18), 9)), (2.0, avg(&roc(12), 6)), (1.0, avg(&roc(fourth), 6))];
    let line = if short_line { roc(9) } else { avg(&roc(18), 9) };
    let diff: Vec<f64> = (0..c.len()).map(|k| parts.iter().map(|(w, v)| w * v[k]).sum::<f64>() / scale - line[k]).collect();
    let ma = avg(&c, 12);
    let mut pos = Book::new();
    let (mut dir, mut turned) = (0.0, false);
    for (k, &(_, t)) in weeks.iter().enumerate() {
        if t > to || (k + 1 == weeks.len() && super::sctraub::weekday(&x.r[t].date) < 4) { break; }
        if k == 0 { continue; }
        let now = if ma[k] > ma[k - 1] { 1.0 } else if ma[k] < ma[k - 1] { -1.0 } else { dir };
        if dir != 0.0 && now != dir { turned = true; }
        dir = now;
        if t < from { continue; }
        if pos.side() * diff[k] < 0.0 { pos.exit(t, x.c[t], "crossed back"); }
        if pos.side() == 0.0 && turned && t < to && dir * diff[k] > 0.0 && dir * diff[k - 1] <= 0.0 { pos.enter(dir, t, x.c[t], "close"); turned = false; }
    }
    pos.done(to, x.c[to])
}

fn williams_r(x: &Ctx, from: usize, to: usize, two: bool) -> Vec<Trade> {
    let h: Vec<f64> = x.r.iter().map(|r| r.high).collect();
    let l: Vec<f64> = x.r.iter().map(|r| r.low).collect();
    let mut pos = Book::new();
    for t in from.max(10)..=to {
        let s = t - 1; // set-up day
        let hi = h[s - 9.min(s)..=s].iter().copied().fold(f64::MIN, f64::max);
        let lo = l[s - 9.min(s)..=s].iter().copied().fold(f64::MAX, f64::min);
        let c = &x.c;
        let set = c[s] - lo < 0.2 * (hi - lo) && c[s] < c[s - 7] && c[s] > c[s - 1] && (!two || c[s] > c[s - 2]) && !(h[s] <= h[s - 1] && l[s] >= l[s - 1]);
        let level = x.o[t] + 0.2 * (h[s] - l[s]);
        if set && h[t] >= level {
            pos.enter(1.0, t, level, "stop");
            pos.exit(t, c[t], "day's close");
        }
    }
    pos.done(to, x.c[to])
}

fn williams_mon(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let mut pos = Book::new();
    for t in from.max(7)..=to {
        let s = t - 1; // set-up day
        let inside = x.h[s] <= x.h[s - 1] && x.l[s] >= x.l[s - 1];
        let set = super::sctraub::weekday(&x.r[t].date) <= 1 && !(inside && (x.c[s] > x.l[s - 1] || x.c[s] > x.l[s - 2])) && x.c[s] < x.c[s - 6];
        let level = x.o[t] + 0.2 * (x.h[s] - x.l[s]);
        if set && x.h[t] >= level {
            pos.enter(1.0, t, level, "stop");
            pos.exit(t, x.c[t], "day's close");
        }
    }
    pos.done(to, x.c[to])
}

/// The first bar passing the high of bar `at` once it has held `wait` bars after both `at` and `since`; a sooner higher high moves the level.
fn held_break(bars: &[BarN], mut at: usize, since: usize, wait: usize, tick: f64) -> Option<(usize, f64)> {
    for k in at + 1..bars.len() {
        let level = bars[at].h + tick;
        if bars[k].h >= level && k > at.max(since) + wait { return Some((k, level)); }
        if bars[k].h > bars[at].h { at = k; }
    }
    None
}

/// Rudd's day trades (4th ed., PDF p.602) on 5-minute bars; resting stops fill on the minute bars; out at the day's close.
fn rudd(id: &str, x: &Ctx, from: usize, to: usize, g: &dyn Fn(&str) -> f64) -> Vec<Trade> {
    let mut pos = Minute::default();
    let tick = super::elcim::tick(x);
    for i in from..=to {
        let Some(day) = session(x, i) else { continue };
        let t = x.r[i].ticker.as_str();
        let open = crate::intraday::session_open(t, &x.r[i].date);
        let bars = nbars(&day, open, 5, session_close(t));
        if bars.len() < 4 { continue; }
        let oh = bars[..3].iter().fold(f64::MIN, |a, b| a.max(b.h));
        let ol = bars[..3].iter().fold(f64::MAX, |a, b| a.min(b.l));
        let prev = || i.checked_sub(1).and_then(|k| session(x, k));
        // (side, stop level, first and one-past-last minute on which the order stands)
        let order: Option<(f64, f64, usize, usize)> = match id {
            "kftsm5_rudd_dip" => (3..bars.len().min(15)).find(|&k| bars[k].l < ol).and_then(|dip| {
                let back = (dip + 1..bars.len().min(dip + 13)).find(|&k| bars[k].h >= oh)?;
                let at = (0..=back).fold(0, |a, k| if bars[k].h >= bars[a].h { k } else { a });
                // The order is placed once the level has held; bars up to the rally cannot fill it.
                let (k, level) = held_break(&bars, at, back, (g("hold") / 5.).round() as usize, tick)?;
                Some((1.0, level, bars[k].a, day.len()))
            }),
            "kftsm5_rudd_consol" => (bars.len() > 15).then(|| {
                let hi = bars[3..15].iter().fold(f64::MIN, |a, b| a.max(b.h));
                let lo = bars[3..15].iter().fold(f64::MAX, |a, b| a.min(b.l));
                ((hi - oh).abs() <= g("hug") * (oh - ol) && lo >= ol).then(|| (1.0, hi.max(oh) + tick, bars[15].a, day.len()))
            }).flatten(),
            "kftsm5_rudd_delayed" => prev().and_then(|p| {
                if day[0].o >= p[p.len() - 1].c || bars.len() <= 12 { return None; }
                let at = (0..12).fold(0, |a, k| if bars[k].h >= bars[a].h { k } else { a });
                if bars[at].h <= day[0].o { return None; }
                let (k, level) = held_break(&bars, at, 0, (g("hold") / 5.).round() as usize, tick)?;
                Some((1.0, level, bars[k].a, day.len()))
            }),
            "kftsm5_rudd_early" => {
                let n = g("days").round().max(1.) as usize;
                let widths: Vec<f64> = (i.saturating_sub(n)..i).filter_map(|k| {
                    let d = session(x, k)?;
                    let start = crate::intraday::session_open(t, &x.r[k].date);
                    let (h, l) = d.iter().filter(|z| z.m < start + 15).fold((f64::MIN, f64::MAX), |(h, l), z| (h.max(z.h), l.min(z.l)));
                    (h >= l).then(|| h - l)
                }).collect();
                (widths.len() == n && oh - ol < widths.iter().sum::<f64>() / n as f64).then(|| (1.0, oh + tick, bars[3].a, bars[3].b))
            }
            "kftsm5_rudd_wide" => {
                let n = g("days").round().max(1.) as usize;
                // (high, low, last price) of the previous n + 1 sessions, oldest first.
                let past: Vec<(f64, f64, f64)> = (i.saturating_sub(n + 1)..i).filter_map(|k| session(x, k)).map(|d| {
                    let (h, l) = d.iter().fold((f64::MIN, f64::MAX), |(h, l), z| (h.max(z.h), l.min(z.l)));
                    (h, l, d[d.len() - 1].c)
                }).collect();
                (past.len() == n + 1).then(|| {
                    let ((h, l, c), (h1, l1, _)) = (past[n], past[n - 1]);
                    let avg = past[..n].iter().map(|p| p.0 - p.1).sum::<f64>() / n as f64;
                    if !(h > h1 && l < l1 && h - l > avg) { return None; }
                    let near = g("near") * (h - l);
                    let d = if h - c <= near { 1.0 } else if c - l <= near { -1.0 } else { return None };
                    let old = if d > 0.0 { h } else { l };
                    if d * (day[0].o - old) <= 0.0 { return None; }
                    let k = (0..bars.len()).find(|&k| if d > 0.0 { bars[k].l <= old } else { bars[k].h >= old })?;
                    let far = bars[..=k].iter().fold(if d > 0.0 { f64::MIN } else { f64::MAX }, |a, b| if d > 0.0 { a.max(b.h) } else { a.min(b.l) });
                    bars.get(k + 1).map(|b| (d, far + d * tick, b.a, day.len()))
                }).flatten()
            }
            _ => {
                // The faded gap is a market order at the first bar's close.
                if let Some(p) = prev() {
                    let gap = 100.0 * (day[0].o / p[p.len() - 1].c - 1.0);
                    if gap >= g("gap") && bars[0].c < day[0].o {
                        pos.at(t, day[bars[0].b - 1].m, Fill::Close);
                        pos.enter(-1.0, i, bars[0].c, "close", "gap fades");
                    }
                }
                None
            }
        };
        if let Some((d, level, a, b)) = order {
            if let Some(k) = (a..b).find(|&k| if d > 0.0 { day[k].h >= level } else { day[k].l <= level }) {
                let z = &day[k];
                let px = if d > 0.0 { z.o.max(level) } else { z.o.min(level) };
                pos.at_touch(t, z, px);
                pos.enter(d, i, px, "stop", "breakout");
                if id == "kftsm5_rudd_consol" && g("reverse") >= 0.5 {
                    let back = level - tick;
                    let support = bars[..15].iter().fold(f64::MAX, |a, b| a.min(b.l)) - tick;
                    if let Some(f) = bars.iter().find(|f| f.a > k && f.c < back) {
                        pos.at(t, day[f.b - 1].m, Fill::Close);
                        pos.exit(i, f.c, "back in the range");
                        if let Some(z) = day[f.b..].iter().find(|z| z.l <= support) {
                            let px = z.o.min(support);
                            pos.at_touch(t, z, px);
                            pos.enter(-1.0, i, px, "stop", "support broken");
                        }
                    }
                }
            }
        }
        if pos.dir() != 0.0 {
            let last = day[day.len() - 1];
            pos.at(t, last.m, Fill::Close);
            pos.exit(i, last.c, "day's close");
        }
    }
    pos.finish(to, x.c[to])
}

fn putcall(x: &Ctx, v: &[f64], from: usize, to: usize, n: usize, level: f64, buy: bool) -> Vec<Trade> {
    // Mean of the values present: one missing day must not blank the window.
    // The first average needs n days of the series behind it, not one value.
    let first = v.iter().position(|z| z.is_finite()).unwrap_or(v.len());
    let s: Vec<f64> = (0..v.len()).map(|t| {
        if t + 1 < first + n { return f64::NAN; }
        let w: Vec<f64> = v[t + 1 - n..=t].iter().copied().filter(|z| z.is_finite()).collect();
        w.iter().sum::<f64>() / w.len() as f64
    }).collect();
    let mut pos = Book::new();
    for t in from.max(3)..=to {
        let k = t - 1; // the ratio of day k is published after its close
        // Five days without a value: the series has stopped.
        let stale = v[k.saturating_sub(4)..=k].iter().all(|z| !z.is_finite());
        if stale { if pos.side() != 0.0 { pos.exit_next(t, x.o[t], "series stopped"); } }
        else if pos.side() != 0.0 && s[k] <= level { pos.exit_next(t, x.o[t], "ratio back at the level"); }
        else if pos.side() == 0.0 && s[k] > level && s[k] < s[k - 1] && s[k - 1] >= s[k - 2] { pos.enter(if buy { 1.0 } else { -1.0 }, t, x.o[t], "open"); }
    }
    pos.done(to, x.c[to])
}

/// PDF p.796: fade a bar whose true range is a multiple of the average for that time of day.
fn shock(x: &Ctx, from: usize, to: usize, g: &dyn Fn(&str) -> f64) -> Vec<Trade> {
    let mut pos = Minute::default();
    let bar = g("bar").round().clamp(5., 120.) as u16;
    let days = g("days").round().max(1.) as usize;
    let tick = super::elcim::tick(x);
    // True ranges of the previous `days` days, by bar start minute.
    let mut hist: std::collections::HashMap<u16, std::collections::VecDeque<f64>> = Default::default();
    let (mut prev_close, mut prev_slot) = (f64::NAN, 0u16);
    for i in from.saturating_sub(days + days / 2)..=to {
        let Some(m) = crate::intraday_w2b::day(x, i) else { continue };
        let t = x.r[i].ticker.as_str();
        let (open, close) = (crate::intraday::session_open(t, &x.r[i].date), session_close(t));
        let day: Vec<Bar1> = m.iter().filter(|z| z.m >= open && z.m < close).copied().collect();
        let bars = nbars(&day, open, bar, close);
        if bars.is_empty() { continue; }
        let mean = |s: u16| hist.get(&s).filter(|q| q.len() >= days).map(|q| q.iter().sum::<f64>() / q.len() as f64);
        let mut today: Vec<(u16, f64)> = vec![];
        // (side, stop level) of the day's trade; `held` counts its bars from the entry bar.
        let (mut pending, mut held, mut extreme) = (0.0, 0usize, 0.0f64);
        let mut last_c = prev_close;
        for (k, b) in bars.iter().enumerate() {
            let tr = if last_c.is_nan() { b.h - b.l } else { b.h.max(last_c) - b.l.min(last_c) };
            last_c = b.c;
            today.push((b.s, tr));
            if i < from { continue; }
            if pending != 0.0 {
                let z = &day[b.a];
                pos.at(t, z.m, Fill::Open);
                pos.enter(pending, i, b.o, "open", "price shock");
                (held, extreme) = (0, if pending > 0.0 { f64::MAX } else { f64::MIN });
                pending = 0.0;
            }
            let d = pos.dir();
            if d != 0.0 {
                if held < 3 {
                    extreme = if d > 0.0 { extreme.min(b.l) } else { extreme.max(b.h) };
                } else {
                    let stop = extreme - d * tick;
                    if let Some(z) = day[b.a..b.b].iter().find(|z| if d > 0.0 { z.l <= stop } else { z.h >= stop }) {
                        let px = if d > 0.0 { z.o.min(stop) } else { z.o.max(stop) };
                        pos.at_touch(t, z, px);
                        pos.exit(i, px, "stop");
                    }
                }
                held += 1;
            }
            let (avg, factor) = if k == 0 { (mean(prev_slot), g("open")) } else { (mean(b.s), g("later")) };
            let Some(avg) = avg else { continue };
            let big = if k == 0 { tr > factor * avg } else { tr >= factor * avg };
            if pos.dir() == 0.0 && big && b.h > b.l && k + 1 < bars.len() {
                let at = (b.c - b.l) / (b.h - b.l);
                pending = if at >= 0.8 { -1.0 } else if at <= 0.2 { 1.0 } else { 0.0 };
            }
        }
        if pos.dir() != 0.0 {
            let last = day[day.len() - 1];
            pos.at(t, last.m, Fill::Close);
            pos.exit(i, last.c, "day's close");
        }
        for (s, tr) in today {
            let q = hist.entry(s).or_default();
            q.push_back(tr);
            if q.len() > days { q.pop_front(); }
        }
        (prev_close, prev_slot) = (bars[bars.len() - 1].c, bars[bars.len() - 1].s);
    }
    pos.finish(to, x.c[to])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn morning_star_by_bodies() {
        let mut o = vec![10.0; 8]; let mut c = vec![11.0; 8];
        (o[5], c[5], o[6], c[6], o[7], c[7]) = (15.0, 10.0, 9.0, 9.2, 9.5, 14.0);
        let body: Vec<f64> = c.iter().zip(&o).map(|(c, o)| c - o).collect();
        assert_eq!(star(&o, &c, &body, 7, 5), 1.0);
        o[7] = 9.1;
        let body: Vec<f64> = c.iter().zip(&o).map(|(c, o)| c - o).collect();
        assert_eq!(star(&o, &c, &body, 7, 5), 0.0);
    }
    #[test]
    fn rudd_level_must_hold_before_the_break() {
        let b = |h: f64| BarN { s: 0, e: 5, o: h, h, l: h, c: h, a: 0, b: 1 };
        // 10 is passed at once (level moves to 11), 11 holds two bars, then breaks
        let v = [b(10.), b(11.), b(10.), b(11.), b(12.)];
        assert_eq!(held_break(&v, 0, 0, 2, 0.5), Some((4, 11.5)));
        assert_eq!(held_break(&v, 0, 0, 3, 0.5), None);
        assert_eq!(held_break(&v, 0, 3, 0, 0.5), Some((4, 11.5)));
    }
    #[test]
    fn kaufman_1025_zones_and_putcall() {
        // yesterday 12 / 9 / 12: average 11, high1 13, low1 10, high2 14, low2 8
        assert_eq!(zones(12., 9., 12.), (11., 13., 10., 14., 8.));
        let r = super::super::sctraub::tests::bars(8);
        let x = Ctx::new(&r, &r, &[]);
        // smoothed with n = 1: over 0.65, turns down on day 3 (sell at day 4's open), back under on day 5 (cover at day 6's open)
        let t = putcall(&x, &[0.5, 0.6, 0.8, 0.7, 0.66, 0.6, 0.5, 0.5], 0, 7, 1, 0.65, false);
        assert_eq!((t.len(), t[0].dir, t[0].legs[0].i, t[0].exit_i), (1, -1.0, 4, 6));
    }
    #[test]
    fn bond_weekday_is_not_the_corn_rule() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run("kftsm5_bond_weekday", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().all(|z| z.dir == -1.0));
    }
    #[test]
    fn kaufman5_first_four() {
        let mut r = super::super::sctraub::tests::bars(3000);
        for (i, b) in r.iter_mut().enumerate() { b.volume = Some(1000. + (i % 7) as f64 * 100.); }
        let x = Ctx::new(&r, &r, &[]);
        for id in REVIEWED.iter().filter(|id| !INTRA.contains(id) && !FUT.contains(id)) {
            let t = run(id, &x, 100, r.len() - 1, &Params::new()).unwrap();
            // The smooth test bars give some cards no signal (squeeze, wide range, inside days, gaps).
            let quiet = ["kftsm5_rattlesnake", "kftsm5_stokes_rsi2d", "kftsm5_key_reversal", "kftsm5_inside3", "kftsm5_star", "kftsm5_kst", "kftsm5_williams_r", "kftsm5_putcall", "kftsm5_williams_mon"];
            assert!(!t.is_empty() || quiet.contains(id), "{id}");
            assert!(t.iter().all(|z| z.legs[0].i >= 100 && z.exit_i >= z.legs[0].i), "{id}");
            if *id == "kftsm5_stokes_rsi2d" { assert!(t.iter().all(|z| z.open || z.exit_i == z.legs[0].i + 1)); }
        }
    }
    #[test]
    fn marketsci_side() {
        // falling VIX: the fast EMA sits below the average (long); rising: above (short)
        let fall: Vec<f64> = (0..30).map(|t| 40.0 - t as f64).collect();
        let rise: Vec<f64> = (0..30).map(|t| 10.0 + t as f64).collect();
        assert!(marketsci(&fall)[29] > 0.0 && marketsci(&rise)[29] < 0.0 && marketsci(&fall)[8].is_nan());
    }
    /// KF5_T=<ticker> KF5_OUT=<dir> with VAULT_US (or VAULT_IDX for NIFTY) and VAULT_M1_DIR.
    #[test]
    #[ignore]
    fn dump_m1() {
        let t = std::env::var("KF5_T").unwrap();
        let rows = crate::load_csv(&std::env::var(if t.starts_with("NIFTY") { "VAULT_IDX" } else { "VAULT_US" }).unwrap()).unwrap().remove(&t).unwrap();
        let mut x = Ctx::new(&rows, &rows, &[]);
        x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(&std::env::var("VAULT_M1_DIR").unwrap(), &t).unwrap())));
        let from = rows.partition_point(|r| r.date.as_str() < x.minutes.unwrap().first());
        for id in INTRA.iter().chain(&["kftsm5_ma40_stoch5"]) {
            let s: String = run(id, &x, if INTRA.contains(id) { from } else { 0 }, rows.len() - 1, &Params::new()).unwrap().iter().map(|z| format!("{},{},{:.4},{},{:.4},{}\n", z.dir as i8, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.open as u8)).collect();
            std::fs::write(format!("{}/{id}.csv", std::env::var("KF5_OUT").unwrap()), s).unwrap();
        }
    }
    /// Reference dump for the lane's Python check: KF5_CSV=<file of one ticker: date,close,volume> KF5_OUT=<dir>.
    #[test]
    #[ignore]
    fn dump() {
        let csv = std::fs::read_to_string(std::env::var("KF5_CSV").unwrap()).unwrap();
        let r: Vec<crate::Row> = csv.lines().map(|l| { let f: Vec<&str> = l.split(',').collect(); let c = f[1].parse().unwrap(); crate::Row { ticker: "T".into(), date: f[0].into(), open: c, high: c, low: c, close: c, volume: f[2].parse().ok() } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        for id in REVIEWED.iter().filter(|id| !INTRA.contains(id) && !FUT.contains(id)) {
            let t = run(id, &x, 0, r.len() - 1, &Params::new()).unwrap();
            let s: String = t.iter().map(|z| format!("{},{},{},{}\n", z.dir as i8, r[z.legs[0].i].date, r[z.exit_i].date, z.open as u8)).collect();
            std::fs::write(format!("{}/{id}.csv", std::env::var("KF5_OUT").unwrap()), s).unwrap();
        }
    }
}

// Instrument admission: Kaufman 5th ed. (R4 #1008, lane K1).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "kftsm" && reviewed(def.id) && !INTRA.contains(&def.id) && !FUT.contains(&def.id),
    label: "Kaufman states these rules for price series in general. Runs on indices, ETFs and stocks, US and India, are a declared application.",
    basis: "Perry J. Kaufman, Trading Systems and Methods, 5th ed., PDF pp.62, 131, 162-163, 178, 409, 438, 556, 563-564, 970-971 (R4 #1008 and #1010, lane K1); 4th ed. PDF pp.496, 601, 646, 5th ed. PDF pp.542-543 (R4 #1025); 4th ed. PDF pp.601-602 (R4 #1027)",
};
