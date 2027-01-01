//! Charles D. Kirkpatrick II & Julie R. Dahlquist, *Technical Analysis: The Complete Resource for Financial Market
//! Technicians* (FT Press, 2006). Book id `kdta`. Source: research drive "USB HDD 2/NEW BOOKS/Charles D. Kirkpatrick II,
//! Julie R. Dahlquist - Technical analysis (2006, FT Press).pdf" (read in place; the copy into Books/ was refused, see
//! library/kdta/README.md "COPY PENDING"). Page refs are the book's printed pages.
//! A textbook: most rules are cited from Colby, Ned Davis Research, Active Trader Magazine, Carroll, Connors, Crabel,
//! Raschke, etc. Only systems the book states completely (entry AND exit, all numbers) are Live; the rest are listed
//! with the reason. Breadth systems read NYSE advances/declines/TRIN (extra_data/us, 1965-2020) and have `_nse` twins
//! that read NSE breadth (extra_data/india, 1999-) - India = instrument swap only, thresholds unchanged.
//! Every signal is evaluated on the close and filled at that close unless the rule names another order (the book
//! never states the fill for its close-based rules; close-of-signal is the neutral reading, documented per strategy).
use std::collections::BTreeMap;
use crate::connors::{dm_ge, dm_gt, rsi, sma, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "kdta";
#[path = "kdta/patterns.rs"]
mod patterns;
#[path = "kdta/charts.rs"]
mod charts;
#[path = "kdta/gap.rs"]
mod gap;
#[path = "kdta/reversals.rs"]
mod reversals;
/// Admitted ids (authors/kirkpatrick/admission/SOURCE-CONTRACT.md).
pub const REVIEWED: &[&str] = &["kdta_hughes", "kdta_haurlan_zero", "kdta_arms11", "kdta_absolute_breadth", "kdta_hughes_nse", "kdta_haurlan_zero_nse", "kdta_arms11_nse", "kdta_absolute_breadth_nse", "kdta_m2", "kdta_bank_loans", "kdta_misery", "kdta_zweig_fed", "kdta_dow_theory", "kdta_pcr_ratio", "kdta_kaeppel", "kdta_three_steps", "kdta_climax", "kdta_above30w", "kdta_bullish_pct", "kdta_90day", "kdta_yield_ratio", "kdta_ad_sma30", "kdta_mcclellan", "kdta_summation", "kdta_zweig_reversal", "kdta_ad21", "kdta_pullback200", "kdta_ndr_nhnl", "kdta_hl_logic", "kdta_decennial", "kdta_thanksgiving", "kdta_mon_fri", "kdta_macd_above0", "kdta_roc14", "kdta_rsi_drop10", "kdta_force7", "kdta_mfi7", "kdta_rsi_swing", "kdta_popsteckle2", "kdta_rs_alpha", "kdta_rs_slope", "kdta_gold_djia", "kdta_note_spx", "kdta_three_crows", "kdta_island", "kdta_dead_cat", "kdta_naked_bar", "kdta_hook", "kdta_double", "kdta_rectangle", "kdta_hns", "kdta_wedge", "kdta_vix_ema", "kdta_rsi_wrong_long", "kdta_rsi_wrong_short", "kdta_apple_sar", "kdta_apple_v2", "kdta_may_oct", "kdta_pullback6", "kdta_two_bar" /* lane D3 PASS 3, R4 #339 */, "kdta_crabel_inside" /* lane I2, Q386 re-open */, "kdta_adline", "kdta_adr191", "kdta_zweig_thrust", "kdta_haurlan200", "kdta_arms265", "kdta_arms_ext", "kdta_arms10ma", "kdta_adline_nse", "kdta_adr191_nse", "kdta_zweig_thrust_nse", "kdta_haurlan200_nse", "kdta_arms265_nse", "kdta_arms_ext_nse", "kdta_arms10ma_nse", "kdta_plurality" /* lane R2A, R4 #297 */, "kdta_plurality_nse" /* lane R2A, R4 #297 */, "kdta_nh_nl", "kdta_nh_nl_nse" /* lane CV6 Q9, R4 #340 / #343 / #347 */, "kdta_crabel_4day", "kdta_crabel_nr", "kdta_hikkake", "kdta_breakaway_gap", "kdta_three_inside", "kdta_three_outside", "kdta_starc" /* lane K6, R4 #1034 / #1035 */];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NYSE_AD: &[&str] = &["NYSE_ADV_DEC.Advances", "NYSE_ADV_DEC.Declines"];
const NYSE_NHNL: &[&str] = &["NYSE_NEW_HIGHS", "NYSE_NEW_LOWS"];
const NSE_AD: &[&str] = &["NSE_ADV_DEC.Advances", "NSE_ADV_DEC.Declines"];
const NYSE_ADU: &[&str] = &["NYSE_ADV_DEC.Advances", "NYSE_ADV_DEC.Declines", "NYSE_ADV_DEC.Unchanged"];
const NSE_ADU: &[&str] = &["NSE_ADV_DEC.Advances", "NSE_ADV_DEC.Declines", "NSE_ADV_DEC.Unchanged"];
const NYSE_TR: &[&str] = &["NYSE_TRIN"];
const NSE_TR: &[&str] = &["NSE_TRIN"];

macro_rules! close_note { () => { "Fill: the book gives no order type; the signal is computed on the close and traded at that close (neutral reading). " }; }
macro_rules! breadth_note { () => { "Book market: NYSE breadth with the DJIA / S&P 500. Here NYSE advances/declines (extra_data NYSE_ADV_DEC, 1965-03-01 .. 2020-02-10) on DJI/SPX; the _nse twin uses NSE advances/declines (1999-) on NIFTY 50 with the same thresholds (instrument swap only; NSE lists fewer issues than the NYSE, so count-based levels are not rescaled). " }; }
macro_rules! arms_note { () => { "Arms Index (TRIN) = (advances/declines)/(advancing volume/declining volume) (p.143). Book market: NYSE. Here NYSE_TRIN (extra_data, 1965-2020) on DJI/SPX; the _nse twin reads NSE_TRIN on NIFTY 50. 'A year' = 252 trading days, the book's own count for 'hold it for a year' (\"the original 252 days\", p.143). Buy at the close of the signal day. " }; }

pub fn catalogue() -> Vec<StrategyDef> {
    use Status::*;
    let d = |id, name, group, dir, status, vix, series: &'static [&'static str], rules, notes| StrategyDef {
        id, name, group, session: 0, dir, status, needs_volume: false, needs_vix: vix, needs_series: series, book: BOOK, rules, notes, claim: None,
    };
    let mut v = vec![
        d("kdta_vix_ema", "Colby VIX ten-day EMA direction", "Ch 7 · Sentiment, Box 7.3 (p.98)", "Long", Live, true, &[],
          &["F|\"Formula: X = Ten-day exponential moving average of VIX\" (Box 7.3, p.98)",
            "E|\"Buy: When X today is greater than X yesterday.\"",
            "X|\"Close Long: When X today is less than X yesterday.\" \"Sell Short: Never.\""],
          "EMA alpha = 2/(10+1), seeded with the first VIX close. Book test: January 1968-September 2000, 'returns 46.65% greater than a buy-and-hold strategy and a maximum trade drawdown of 46.69%' (Colby) - not reproducible: the CBOE VIX starts in 1990 (the vault's VIX file) and the market traded is not named (run on SPX/NDX/DJI; India VIX on NIFTY 50). Fill: close of the signal day (neutral reading; Colby's encyclopedia does not specify)."),
        d("kdta_rsi_wrong_long", "\"RSI is wrong\" breakout · Long", "Ch 18 · Confirmation, RSI (p.440)", "Long", Live, false, &[],
          &["E|\"Buy when 14-day RSI penetrates above 75\" (Active Trader Magazine test, p.440)",
            "X|\"sell when RSI penetrates 25 or after 20 days\""],
          "RSI = Wilder 14 (engine `rsi`). 'Penetrates above 75' = RSI crosses from <= 75 to > 75; exit when RSI crosses from >= 25 to < 25, or at the close 20 bars after entry. Book test: 19 futures 1994-2003, no numbers printed. Run on the indices (vault convention). Fill: close of the signal / exit day. [Unstated choices, honest count 3 (R4 #400/#408)] (1) penetrates means a cross from at or below the level to above it; (2) 20 bars are counted from the entry; (3) the fill is the close."),
        d("kdta_rsi_wrong_short", "\"RSI is wrong\" breakout · Short", "Ch 18 · Confirmation, RSI (p.440)", "Short", Live, false, &[],
          &["E|\"The opposite rules apply for sells using a break below the RSI 25 level as the initial short sale\" (p.440)",
            "X|Opposite of \"sell when RSI penetrates 25 or after 20 days\": cover when RSI penetrates above 75 or after 20 days"],
          "Mirror of the long side. Fill: close."),
        d("kdta_apple_sar", "Apple-a-Day weekly 20-week channel breakout (stop and reverse)", "Ch 22 · System design, Box 22.1 (p.551-552)", "Long/Short", Live, false, &[],
          &["F|Weekly bars (\"a simple Donchian channel breakout system on weekly highs and lows data\", p.551)",
            "E|\"The Donchian channel breakout system gives a buy signal when the closing price breaks above the highest price over the past x weeks. The sell signal occurs when the closing price breaks below the lowest price over the past x weeks. We will use 20 weeks as x\" (p.551)",
            "X|\"There will initially be no stops or any other exit criteria other than the opposite signal. This is called a 'Stop and Reverse' (SAR) system, and funds are invested at all times, either long or short.\" (p.552)"],
          "Weekly bar = the trading days of one Monday-Sunday calendar week; 'past x weeks' = the x completed weeks before the signal week. Fill: the weekly close (last trading day of the week). Book: AAPL weekly 12/11/1992-12/9/2005, 25 trades, 40% profitable, net +$6,195 (one share-equivalent dollar P&L, p.553-554) - AAPL is not in the vault, so it runs on the indices (instrument swap). [Unstated choices, honest count 3 (R4 #400/#408)] (1) a week is Monday to Sunday; (2) the x weeks are the completed weeks before the signal week; (3) the fill is the weekly close."),
        d("kdta_apple_v2", "Apple-a-Day upgrade: 22/20-week breakout, long only, 2% stop", "Ch 22 · System design, Box 22.2 (p.564)", "Long", Live, false, &[],
          &["E|\"changing the buy and sell parameters to 22 and 20, respectively\": buy when the weekly close breaks above the highest price of the past 22 weeks (p.564)",
            "F|\"we also eliminate the short sales, remaining either in a long position or cash\"",
            "X|\"we use a 2% protective stop in case the long position begins to get into trouble\": sell stop 2% below the entry price",
            "X|\"and a 20-week channel breakout downward as a trailing stop\": sell when the weekly close breaks below the lowest price of the past 20 weeks"],
          "Read: the 2% stop is a resting sell stop from the bar after entry (fills at the stop, or at the open when the day opens below it); the 20-week downward breakout uses the weekly close, as the system's breakouts are defined on the close (p.551). After a stop-out a new entry needs a new weekly-close breakout. Book (AAPL 1992-2005): 31 trades, 9.7% profitable, net +$7,291, profit factor 11.0 (p.564)."),
        d("kdta_may_oct", "May-October seasonal system (long Oct 1, short May 15)", "Ch 9 · Temporal patterns, seasonal (p.165)", "Long/Short", Live, false, &[],
          &["E|\"the results of buying on October 1 and selling short on May 15 for ten years, January 1993 through March 2003, showed excellent results\" (Active Trader Magazine, p.165)",
            "X|Stop and reverse on the two dates (\"The only problem was the occurrence of large drawdowns on the short side\")"],
          "Each date = the first trading day on/after October 1 (go long) and on/after May 15 (reverse to short); fill at that day's close (book silent). No numbers printed. Parameter shorts=0 holds cash from May 15 instead (non-default)."),
        d("kdta_pullback6", "6% pullback buy, exit next open", "Ch 17 · Short-term patterns, trend correction (p.387)", "Long", Live, false, &[],
          &["E|\"entering a buy at 6% below the previous bar close\" (Active Trader Magazine, long-only, p.387): buy limit at 0.94 x yesterday's close",
            "X|\"and exiting on the next open\""],
          "Limit fills when the day's low reaches it, at the limit or the open if the day opens below it. Book: 18 stocks 1992-2002, gain equal to buy-and-hold with 17% market exposure (no table). Run on the indices. [Unstated choices, honest count 2 (R4 #400/#408)] (1) a limit at 0.94 x yesterday's close fills at the open when the day gaps below it; (2) the exit is the next open."),
        d("kdta_two_bar", "Two-bar breakout (Active Trader)", "Ch 17 · Short-term patterns (p.382)", "Long/Short", Live, false, &[],
          &["E|\"the next day buy on a stop one tick above today's high if (1) today's low is less than yesterday's low; (2) today's high is less than yesterday's high; and (3) today's close is less than today's open\" (p.382); the sell side is just the opposite (sell stop one tick below today's low if the low and high are higher than yesterday's and the close is above the open)",
            "X|\"Exit on a stop at the then-current day's low\" (long; the high for shorts) (p.382)",
            "A|Four unstated details, each a labelled reading (R4 #339/#343): (1) 'one tick' = the instrument's tick (decision #57); (2) the exit stop is placed each day at that completed day's low (high), for the next day, so it can move down (up) as well as up; (3) no exit stop is active on the entry day itself, the first stop is placed at the entry day's low (high) at its close; (4) an opposite signal while a position is held fills at its stop and reverses the position, the exit stop and that stop being on the same side. Engine conventions (labelled, not counted): stops fill at their price or at the open when the bar opens through them; one position at a time."],
          "Active Trader Magazine pattern quoted in Kirkpatrick and Dahlquist ch.17 p.382; no table or trade count is printed, so there is no #168 comparison. Run on indices, ETFs and stocks as a declared application."),
    ];
    for nse in [false, true] {
        let ad = if nse { NSE_AD } else { NYSE_AD };
        let tr = if nse { NSE_TR } else { NYSE_TR };
        macro_rules! id { ($a:expr, $b:expr) => { if nse { $b } else { $a } } }
        v.push(d(id!("kdta_nh_nl", "kdta_nh_nl_nse"), if nse { "New highs versus new lows, daily · NSE" } else { "New highs versus new lows, daily · NYSE" },
            "Ch 8 · New highs and lows (p.147)", "Long/Short", Live, false, if nse { super::wmny::NHNL_NSE } else { NYSE_NHNL },
            &["E|\"buy when the number of new highs exceeds the number of new lows on a daily basis\" (p.147): long on the close of a day with new highs > new lows",
              "X|\"and to sell when the opposite occurs\" (p.147): on the close of a day with new highs < new lows the long is closed and, as the A/D-line rule on p.133, reversed to short; a day with equal counts changes nothing"],
            if nse { "[R4 #343 unstated details, 2] (1) 'sell' is read as close the long and go short (the p.133 portfolio is long or short one share); parameter shorts = 0 gives long / cash. (2) A day with new highs = new lows, or a missing count, gives no signal and the position stands. Book market: NYSE new 52-week highs / lows (Norgate #NYSEHI / #NYSELO, 1932-2020-09-04) on DJI / SPX; this _nse twin [R4 #340 / #347, UNVERIFIED] uses the NSE counts of stocks at a new adjusted 52-week high / low (extra_data/india NSE_NHNL, 2019-10-16 on, with gaps: a run uses the longest stretch with no missing day. NSE has no counts for 21 NIFTY sessions, which are never filled, so that stretch now starts on 21 Jul 2025) on Indian indices and stocks, the rule unchanged (it compares the two counts). Fill: close. Measured firing rate, NSE vs NYSE: over the overlap (NSE run 2019-10-27..2020-09-04; NYSE 2019-10-16..2020-09-04) the NSE twin (NIFTY 50) makes 22 trades = 25.7 a year, long 50.0% of days; the NYSE original (SPX) 17 trades = 19.0 a year, long 80.9%; over its whole 1999-2020 run the NYSE original makes 27.0 a year, long 71.2%; longest gap-free NSE stretch 2025-07-25..2026-11-17: 33.3 a year, long 58.5%." } else { "[R4 #343 unstated details, 2] (1) 'sell' is read as close the long and go short (the p.133 portfolio is long or short one share); parameter shorts = 0 gives long / cash. (2) A day with new highs = new lows, or a missing count, gives no signal and the position stands. Book market: NYSE new 52-week highs / lows on the DJIA / S&P 500; the vault reads Norgate #NYSEHI / #NYSELO (1932-2020-09-04) on US instruments. Fill: close. The book prints no result for this rule. UNVERIFIED." }));
        v.push(d(id!("kdta_adline", "kdta_adline_nse"), if nse { "One-day change in the advance-decline line · NSE" } else { "One-day change in the advance-decline line · NYSE" },
            "Ch 8 · Measuring market strength (p.133)", "Long/Short", Live, false, ad,
            &["E|\"using simply the one-day change in direction of the cumulative advance-decline line as a signal to buy or sell\" (p.133): long when the A/D line rises (advances > declines)",
              "X|\"a theoretical portfolio, either long or short one 'share' of the DJIA\": reverse to short when the A/D line falls (advances < declines); unchanged line = no change"],
            if nse { concat!(breadth_note!(), "NSE twin (see the NYSE note).") } else { concat!(breadth_note!(), close_note!(), "Book: Colby reports excellent results back to the 1930s; the authors' DJIA equity line fails from 1998-1999 and after April 2000 (Figure 8.3, test to February 2005). Fill: close. Parameter shorts=0 = long/cash (non-default).") }));
        v.push(d(id!("kdta_ad1018", "kdta_ad1018_nse"), if nse { "Colby one-day A/D ratio 1.018 · NSE" } else { "Colby one-day A/D ratio 1.018 · NYSE" },
            "Ch 8 · Advance-decline ratio (p.138)", "Long/Short", Live, false, ad,
            &["E|\"taking a one-day advance-decline ratio and buying the Dow Jones Industrial Average (DJIA) when the ratio crossed above 1.018\" (Colby, p.138)",
              "X|\"and selling it when the ratio declined below 1.018 ... the results were excellent for both longs and shorts\": reverse to short below 1.018"],
            if nse { concat!(breadth_note!(), "NSE twin.") } else { concat!(breadth_note!(), close_note!(), "Ratio = advances / declines of the day. Book: March 1932-August 2000 $100 -> $884,717,056 (no costs), one trade every 3.47 days; the authors' test April 2000-February 2005 with $1/share commission and $0.10 slippage: +56.1% vs buy-and-hold -18.4%, average hold 3.23 days (p.138). Fill: close. shorts=0 = long/cash (non-default).") }));
        v.push(d(id!("kdta_adr191", "kdta_adr191_nse"), if nse { "Ned Davis ten-day A/D ratio above 1.91, hold one year · NSE" } else { "Ned Davis ten-day A/D ratio above 1.91, hold one year · NYSE" },
            "Ch 8 · Advance-decline ratio (p.138)", "Long", Live, false, ad,
            &["E|\"26 buy signals were generated when the ratio of ten-day advances to ten-day declines exceeded 1.91\" (Ned Davis Research, 1947-2005, Figure 8.5, p.138): buy when the 10-day sum of advances / 10-day sum of declines crosses above 1.91",
              "X|\"These signals averaged a 17.6% return over the following year. In only one of the 26 instances did the signal fail, and the loss then was only 5.6%.\" -> sell 252 trading days later (a new crossing while held is ignored)"],
            if nse { concat!(breadth_note!(), "NSE twin. [Unstated choices, honest count 3 (R4 #400/#408)] (1) a crossing is the 10-day ratio above 1.91 after being at or below it; (2) the exit is 252 trading days after the buy; (3) the buy fills at the close of the signal day.") } else { concat!(breadth_note!(), close_note!(), "Book: 26 signals 1947-2005, +17.6% average over the following year, 1 loss (-5.6%). Our NYSE breadth starts 1965. Fill: close. 'Year' = 252 bars (the book's count, p.143).") }));
        v.push(d(id!("kdta_plurality", "kdta_plurality_nse"), if nse { "Colby plurality index: 324-day Bollinger breakout, 15-day time stop · NSE" } else { "Colby plurality index: 324-day Bollinger breakout, 15-day time stop · NYSE" },
            "Ch 8 · Plurality index (p.137-138)", "Long", Live, false, ad,
            &["F|\"This index is calculated by taking the 25-day sum of the absolute difference between advances and declines\" (p.137)",
              "E|\"Colby uses a long-term (324-day) Bollinger Band (see Chapter 14) breakout of the upper two standard deviations for buys\" (p.137): buy when the index closes above the upper band after closing at or below it",
              "X|\"... and below two standard deviations for a sell to close\" (p.137): sell when the index closes below the lower band",
              "X|\"There are very few signals, and a 15- or 30-day time stop should be used for longs only\" (p.137): also sell after the time stop, whichever comes first",
              "F|p.norm=1 (labelled option): the book's 'additional suggestion' (p.138), |A - D| / (A + D) summed over 25 days"],
            if nse { concat!(breadth_note!(), "NSE twin (the band is relative to the index's own history, so no level changes). [Unstated choices, honest count 4 (R4 #400/#408)] (1) the book gives a 15- or 30-day time stop and this card does not say which one is used; (2) the signal is traded at the close of the signal day, which the card does not state; (3) a buy is the index closing above the upper band after closing at or below it; (4) the Bollinger standard deviation is the population one, which the card does not state.") } else { concat!("Adapted: 2 unstated details (R4 #297). Unstated in the book: which time stop (\"a 15- or 30-day time stop\"); vault reading: 15 trading days, the first value printed (p.hold = 30 is the other). Unstated: the order type; vault reading: the module's close of the signal day (", close_note!(), "). ",
                breadth_note!(), "Bollinger band = 324-day simple average of the index +/- 2 population standard deviations (Bollinger's definition, ch.14). Book: 'admirable results' (Colby), no table.") }));
        v.push(d(id!("kdta_zweig_thrust", "kdta_zweig_thrust_nse"), if nse { "Zweig breadth thrust (0.659 / 0.366) · NSE" } else { "Zweig breadth thrust (0.659 / 0.366) · NYSE" },
            "Ch 8 · Breadth thrust (p.142)", "Long", Live, false, ad,
            &["F|\"calculating a ten-day simple moving average of advances divided by the sum of advances and declines\" (p.142)",
              "E|\"Traditionally, the long only signal levels in this oscillator were to buy when the index rose above 0.659\"",
              "X|\"and sell when it declined below 0.366\""],
            if nse { concat!(breadth_note!(), "NSE twin. [Unstated choices, honest count 2 (R4 #400/#408)] (1) the fill timing is not stated by the book (the close of the signal day is used); (2) the rule is long-flat only, with no short side.") } else { concat!(breadth_note!(), close_note!(), "Book: 'With these limits, however, this method has not had a signal since 1994' (p.142); the 4-6 day average the authors found profitable is a labelled option (param ma, default 10). Not the same rule as Zweig's own 10-day A/D >= 2 (mzwws). Fill: close.") }));
        for (id, name, src, dir, page, rules, note) in [
            (id!("kdta_hughes", "kdta_hughes_nse"), id!("Hughes breadth oscillator: 10-day average crosses zero · NYSE", "Hughes breadth oscillator: 10-day average crosses zero · NSE"), if nse { NSE_ADU } else { NYSE_ADU }, "Long/Short", "Ch 8 · Hughes breadth oscillator (p.140)",
                &["E|\"When the ratio rises above or declines below zero, a buy or sell signal is generated respectively\" (p.140): (advances - declines) / issues traded, 10-day simple average; buy when it crosses above zero",
                  "X|Sell and go short when it crosses below zero (shorts = 0: go to cash)"] as &[&str],
                concat!(breadth_note!(), close_note!(), "2 unstated choices (R4 #1036): the smoothing length (10-day simple average); the sell signal also opens a short. Issues traded = advances + declines + unchanged. The book says results turned negative after April 2002.")),
            (id!("kdta_haurlan_zero", "kdta_haurlan_zero_nse"), id!("Haurlan average of A-D crosses zero · NYSE", "Haurlan average of A-D crosses zero · NSE"), ad, "Long/Short", "Ch 8 · Haurlan index (p.136)",
                &["E|\"crossovers in each of the Haurlan averages through zero give reliable signals\" (p.136): buy when the 20-day exponential average of advances minus declines crosses above zero (ema = 3 or 200 for the other two)",
                  "X|Sell and go short when it crosses below zero (shorts = 0: go to cash)"] as &[&str],
                concat!(breadth_note!(), close_note!(), "2 unstated choices (R4 #1036): which of the 3 / 20 / 200-day averages (20); the sell signal also opens a short.")),
            (id!("kdta_arms11", "kdta_arms11_nse"), id!("11-day Arms Index average crosses 0.800 · NYSE", "11-day Arms Index average crosses 0.800 · NSE"), tr, "Long/Short", "Ch 8 · Arms Index (p.145)",
                &["E|\"buy and sell the market as the 11-day moving average of the Arms Index crosses 0.800\" (p.145): buy when the average falls below 0.800 (low readings are bullish)",
                  "X|Sell and go short when it rises above 0.800"] as &[&str],
                concat!(arms_note!(), "2 unstated choices (R4 #1036): which crossing buys (flip = 1 turns it round); simple average. The book: since 2000 this method has consistently lost money.")),
            (id!("kdta_absolute_breadth", "kdta_absolute_breadth_nse"), id!("Absolute breadth index above its 2-day EMA plus 81% · NYSE", "Absolute breadth index above its 2-day EMA plus 81% · NSE"), if nse { NSE_ADU } else { NYSE_ADU }, "Long", "Ch 8 · Absolute breadth index (p.141)",
                &["E|\"this index crossed the previous day's two-day exponential moving average plus 81%\" (p.141): |advances - declines| / issues traded rises above 1.81 x yesterday's 2-day EMA of itself; buy",
                  "X|Sell 13 sessions later (the book: longs were held an average of 13 days); a new signal while long is ignored"] as &[&str],
                concat!(breadth_note!(), close_note!(), "2 unstated choices (R4 #1036): the cross is a buy (side = -1 sells short instead); the exit after 13 sessions. The printed results are two different things (p.141): longs only, 1932-2000, beat buy-and-hold by 35.1%; the +153.4% against -18.9% of April 2000 - January 2005 was made on the SHORT side, held 2.6 days, which this default long card does not reproduce.")),
        ] {
            v.push(StrategyDef { id, name, group: page, session: 0, dir, status: Live, needs_volume: false, needs_vix: false, needs_series: src, book: BOOK, rules, notes: note, claim: None });
        }
        v.push(d(id!("kdta_haurlan20", "kdta_haurlan20_nse"), if nse { "Haurlan 20-day EMA of A-D, buy below -200 / sell above +200 · NSE" } else { "Haurlan 20-day EMA of A-D, buy below -200 / sell above +200 · NYSE" },
            "Ch 8 · Haurlan index, Carroll levels (p.136)", "Long", Live, false, ad,
            &["F|\"He calculated a 20-day exponential moving average of advances minus declines\" (Haurlan, p.135-136)",
              "E|\"reliable extreme signals occurred at specific levels in each average. These levels were +/- 200 for the 20-day\" (Carroll, p.136); \"Buying when the averages declined below -200\"",
              "X|\"and selling when they exceeded +200 brought 303.6% return versus a -17.3% return on the buy-and-hold\" (authors' test, April 2000-January 2005, p.136)"],
            if nse { concat!(breadth_note!(), "NSE twin (NSE has far fewer issues than the NYSE; the +/-200 count levels are kept, instrument swap only).") } else { concat!(breadth_note!(), close_note!(), "EMA alpha = 2/(20+1), seeded with the first A-D value. Book result (authors' test April 2000-January 2005): +303.6% vs buy-and-hold -17.3%, RINA 6.78. Fill: close.") }));
        v.push(d(id!("kdta_haurlan200", "kdta_haurlan200_nse"), if nse { "Haurlan 200-day EMA of A-D, levels -550 / +550 · NSE" } else { "Haurlan 200-day EMA of A-D, levels -550 / +550 · NYSE" },
            "Ch 8 · Haurlan index, Carroll levels (p.136)", "Long", Live, false, ad,
            &["E|\"These levels were +/- 200 for the 20-day and +/-550 for the 200-day\" (Carroll, p.136): buy when the 200-day EMA of A-D declines below -550",
              "X|Sell when it exceeds +550 (same rule as the 20-day test)",
              "X|Option (non-default, time_stop): \"The 200-day signals were not as successful until a 50-bar time stop was introduced. This kind of stop closes the position in 50 periods regardless of the gain or loss.\" (p.136)"],
            if nse { concat!(breadth_note!(), "NSE twin.") } else { concat!(breadth_note!(), close_note!(), "EMA alpha = 2/201, seeded with the first A-D value. Default = Carroll's levels; the authors' 50-bar time stop is param time_stop=50 (0 = off, default). Fill: close.") }));
        v.push(d(id!("kdta_arms265", "kdta_arms265_nse"), if nse { "Alphier-Kuhn panic: Arms Index above 2.65, hold a year · NSE" } else { "Alphier-Kuhn panic: Arms Index above 2.65, hold a year · NYSE" },
            "Ch 8 · Arms Index (p.143)", "Long", Live, false, tr,
            &["E|\"A long-standing panic signal, devised by Alphier and Kuhn (1987), is to buy the stock market when the Arms Index exceeds 2.65\" (p.143)",
              "X|\"and hold it for a year\" - \"the original 252 days\" (p.143); option hold=40 is the authors' shortened test (non-default)"],
            if nse { concat!(arms_note!(), "NSE twin.") } else { concat!(arms_note!(), close_note!(), "Signal = the day's TRIN > 2.65 while flat. Book: two signals since 2000 (one win, one loss); with a 40-day hold +223% vs +1.7% buy-and-hold (p.143).") }));
        v.push(d(id!("kdta_arms_ext", "kdta_arms_ext_nse"), if nse { "Arms Index below 0.523 or above 1.444, hold a year (extended) · NSE" } else { "Arms Index below 0.523 or above 1.444, hold a year (extended) · NYSE" },
            "Ch 8 · Arms Index (p.144)", "Long", Live, false, tr,
            &["E|\"buy when the Arms Index declines below 0.523 or rises above 1.444 and hold for a year\" (Colby, p.144)",
              "X|\"The rule also states that if the year runs out but a later signal is still active, the position should be held until a year after the final signal.\""],
            if nse { concat!(arms_note!(), "NSE twin.") } else { concat!(arms_note!(), close_note!(), "Signal = the day's TRIN < 0.523 or > 1.444; every signal while long pushes the exit to 252 bars after it. Book: outstanding for 35 years, fails after 2000 (held through 2000-2002, p.144).") }));
        v.push(d(id!("kdta_arms10ma", "kdta_arms10ma_nse"), if nse { "Ten-day Arms Index average above 1.266, hold a year · NSE" } else { "Ten-day Arms Index average above 1.266, hold a year · NYSE" },
            "Ch 8 · Arms Index (p.145)", "Long", Live, false, tr,
            &["E|\"Another popular method has been to buy the market and hold for a year when the ten-day simple moving average of the Arms Index breaks above 1.266\" (p.145)",
              "X|Hold for a year (252 bars); a new break while held is ignored"],
            if nse { concat!(arms_note!(), "NSE twin.") } else { concat!(arms_note!(), close_note!(), "'Breaks above' = 10-day SMA crosses from <= 1.266 to > 1.266. Book: 'This method no longer works ... disastrous during the 2000-2002 stock market decline' (p.145).") }));
    }
    let nt = |id, name, group, dir, why, rules| d(id, name, group, dir, NotTestable(why), false, &[], rules, "");
    let nd = |id, name, group, dir, why, rules| d(id, name, group, dir, NeedsData(why), false, &[], rules, "");
    v.extend([
        d("kdta_crabel_inside", "Crabel inside-bar open breakouts", "Ch 17 · Inside bar (p.383-385)", "Long/Short", Live, false, &[],
            &["E|\"Crabel tested buying at the next opening, if it occurred above the inside bar close and selling at the next opening, if it occurred below the inside bar close\" (p.384, Figure 17.10: 68% winners, S&P futures 1982-1986)",
              "X|\"His exit criterion was to close the position on the close of the day the trade was entered.\" (p.385)",
              "A|Declared readings (lane I2, Q386 re-open, R4 #339/#343/#348): the original hold said 'no exit is stated'; the exit is printed on p.385, after Figures 17.10-17.11. (1) an inside bar = a high below the previous bar's high and a low above the previous bar's low (strict); (2) an open equal to the inside bar's close takes no trade; (3) only the base test of Figure 17.10 is run: the 74% (higher inside close and higher open), 80% and 90% four-day variants add conditions the book describes only in prose and are not applied; (4) the book's market is S&P futures 1982-1986, run here on daily index bars as a declared adaptation (R4 #340). Entry at the open and exit at the close of the same day, no stop, so no same-bar order ambiguity (#240 n/a). UNVERIFIED."],
            "Crabel inside-bar open breakout, Kirkpatrick and Dahlquist ch.17 p.384-385; the book prints only the winning percentage (68%), no trade count."),
        d("kdta_crabel_4day", "Crabel four-day inside-bar open pattern", "Ch 17 · Inside bar (p.384)", "Long/Short", Live, false, &[],
            &["E|\"If Day 2 had a higher low than Day 1, Day 3 was an inside day, and if Day 4 opened lower than the mid-range and close of the inside day, a sell signal was generated\" (p.384)", "E|\"when Day 2 had a lower high than Day 1, Day 3 was an inside day, and Day 4 opened above the inside day close, triggering a buy signal\" (p.384)", "X|\"close the position on the close of the day the trade was entered\" (p.385)", "A|[Choice] 1: the exit printed for the inside-bar test (p.385) is used for the four-day test; an inside day is strictly inside; the entry is the Day 4 open. The book prints 80% (sell) and 90% (buy) winners on S&P futures 1982-1986, about twice a year."],
            "Book market not stated; daily bars of the chosen instrument. No costs. 80% / 90% winners printed; no trade count."),
        d("kdta_crabel_nr", "Crabel NR4 / NR7 breakout", "Ch 17 · Narrow-range bar (p.404)", "Long/Short", Live, false, &[],
            &["F|\"if the current day has a narrower range than the past three days, it is called an NR4 day\" (p.404); NR7 = the past six days (p.nr = 7)", "E|\"we place a buy and sell entry stop on either side to be acted upon tomorrow or the next day\" (p.404): buy stop at the narrow day's high, sell stop at its low", "X|\"an additional exit stop is placed where the opposite entry stop currently exists. Exit the position at the close of the day if not already stopped out.\" (p.404, Raschke's version of the method)", "A|[Choice] 2: (1) if one day reaches both levels and does not open beyond either, the level nearer the open is taken as filled first and the other stops it out; (2) a newer narrow day replaces the older orders. Raschke's volatility filter is not applied."],
            "Book market not stated; daily bars of the chosen instrument. No costs. No figures printed for this rule."),
        d("kdta_hikkake", "Hikkake: failed inside-bar breakout", "Ch 17 · Hikkake (p.385)", "Long/Short", Live, false, &[],
            &["E|\"The hikkake pattern occurs when the breakout fails to continue and prices in the following bars return to break in the opposite direction through the previous inside bar extreme. The reversal and opposite breakout must occur within three bars after the first breakout\" (p.385)", "X|[Choice] sell or cover at the close of the entry day", "A|[Choice] 4: (1) entry by stop order at the inside bar's other extreme; (2) no protective stop; (3) the exit (none is printed); (4) the first breakout is the bar right after the inside bar, on one side only. Corcoran's hikkake (corlsh_hikkake, held) needs a higher high and higher low and stops beyond that bar."],
            "Book market not stated; daily bars of the chosen instrument. No costs. No figures printed."),
        d("kdta_breakaway_gap", "Breakaway gap: wait a day, stop at the gap fill, reverse if filled at once", "Ch 17 · Gaps (p.382)", "Long/Short", Live, false, &[],
            &["E|\"wait a short while for the initial fading or profit-taking by the professionals to see if the gap is filled and if not, to enter in the direction of the gap with a stop at the point where the gap would be filled\" (p.382)", "E|\"If the gap is filled immediately, a stop and reverse may be appropriate\" (p.382)", "X|[Choice] the stop, or the close 20 bars after entry", "A|[Choice] 4 open: (1) \"a short while\" = one day, entry at its close; (2) \"filled immediately\" = on that day; (3) the reverse trade's stop is the other edge of the gap; (4) exit after 20 bars. From the book: the gap makes a 20-day high or low (p.382); stop at the point where the gap is filled, and stop and reverse there (p.382). Stops are tested from the next bar. One position at a time."],
            "Book market not stated; daily bars of the chosen instrument. No costs. No figures printed."),
        d("kdta_three_inside", "Three inside up / down", "Ch 17 · Candlestick patterns (p.405)", "Long/Short", Live, false, &[],
            &["F|\"The first bar of this pattern has a large black body, and the second bar is a white spinning top (or doji) that forms a harami pattern. Then, the third bar is a large, white candle that breaks and closes above the large black body of the first bar\" (p.405); mirror for three inside down", "E|[Choice] buy (sell) at the close of the third bar", "X|[Choice] close 5 bars later", "A|[Choice] 4 open: (1) large body = above the average body of the 10 bars before; (2) trend = first close below (above) the close 10 bars earlier; (3) entry at the third close; (4) exit after 5 bars. From the book: the second body lies within the first, no size limit of its own (harami, p.409-410); third bar closes beyond the first body (p.417). One position at a time."],
            "Book market not stated; daily bars of the chosen instrument. No costs. Ranked best of four candle patterns from Caginalp and Laurent; no trade figures printed."),
        d("kdta_three_outside", "Three outside up / down", "Ch 17 · Candlestick patterns (p.406)", "Long/Short", Live, false, &[],
            &["F|\"The first body is small, a spinning top, and the second body is large, engulfing the smaller previous body. The first is black and the second is white. A white body that closes above the second bar and reaches a new high above the previous two bars follows\" (p.406); mirror for three outside down", "E|[Choice] buy (sell) at the close of the third bar", "X|[Choice] close 5 bars later", "A|[Choice] 4 open: (1) small / large body = below / above the average body of the 10 bars before; (2) trend = first close below (above) the close 10 bars earlier; (3) entry at the third close; (4) exit after 5 bars. From the book: second body engulfs the first, third bar closes beyond the second and makes a new extreme over both (p.418). One position at a time."],
            "Book market not stated; daily bars of the chosen instrument. No costs. Ranked fourth of the candle patterns (p.407); no trade figures printed."),
        d("kdta_double", "Double bottom / double top breakout", "Ch 15 · Double top and bottom (p.323-325)", "Long/Short", Live, false, &[],
            &["F|\"A true formation is only valid when the two tops or bottoms are at the same price level and once the intervening reaction reversal point has been penetrated.\"", "E|[Choice] buy (sell short) at the first close beyond the middle swing point of two bottoms (tops)", "X|[Choice] target = the pattern height beyond the middle point; stop = the outer of the two bottoms (tops)", "A|[Choice] 3 open: (1) \"same price level\" = within 3% (option); (2) stop at the outer of the two bottoms (tops); (3) the setup ends when the next swing changes the pattern. From the book: Swing points: two bars with higher lows (lower highs) on each side (DeMark / Williams, p.239). Price enters from beyond the middle point (p.323). Entry on a close beyond it (close filter, p.263). Target = pattern height beyond the breakout level (p.323). The volume and shape hints of Box 15.3 are not applied. Stop counts first when one bar reaches both.", "A|[Choice] option stop = 1 (Chua, Day Trade Your Way to Financial Freedom p.97-98): stop at the second bottom (top), no target, the stop trailed under later swing lows (over highs) after each further break (p.83-88)"],
            "Book market not stated; daily bars of the chosen instrument. No costs. The book calls it one of the least reliable patterns."),
        d("kdta_rectangle", "Rectangle breakout", "Ch 15 · Rectangle (p.325-327)", "Long/Short", Live, false, &[],
            &["F|\"A target can be calculated by adding the height of the rectangle formation to the breakout price.\"", "E|[Choice] buy (sell short) at the first close above the highs (below the lows) of two touches each", "X|[Choice] target = the height beyond the broken line; stop = the other line", "A|[Choice] 3 open: (1) two highs and two lows each within 3% (option); (2) stop at the other line; (3) the setup ends when the next swing changes the pattern. From the book: Swing points: two bars with higher lows (lower highs) on each side (DeMark / Williams, p.239). Each line touched at least twice (p.325). Close breakout (p.263). Target = rectangle height added to the breakout (p.328). No volume or minimum-length filter is applied. Stop counts first when one bar reaches both.", "A|[Choice] option entry = 1 (Chua p.107): wait for the pullback to the broken line, limit until filled, target reached or a close beyond the stop; stop 1 % beyond the line. Option range = 1 (Chua p.106-107): inside the rectangle with the trend (close at the first point against 50 bars earlier), limit at the line, stop 1 % beyond, sold at the other line"],
            "Book market not stated; daily bars of the chosen instrument. No costs. Bulkowski figures quoted in the book are not reproduced by this card."),
        d("kdta_hns", "Head and shoulders, both stops", "Ch 15 · Head and shoulders (p.343-347)", "Long/Short", Live, false, &[],
            &["F|\"break-out stops should be placed both outside the neckline from the formation and outside the right shoulder reversal point\" (Box 15.9)", "E|[Choice] one stop order through the sloping neckline and one beyond the right shoulder; the first filled cancels the other", "X|[Choice] target = the head-to-neckline height from the fill; stop = the right shoulder (neckline trade) or the neckline at the entry bar (shoulder trade)", "A|[Choice] 3 open: (1) protective stops (right shoulder for the neckline trade, neckline for the shoulder trade); (2) the shoulder trade uses the head height as target (the book points to triangle figures and prints no target for it); (3) the setup ends when the next swing changes the pattern. From the book: Swing points: two bars with higher lows (lower highs) on each side (DeMark / Williams, p.239). Both entry stops (Box 15.9, p.347); target = head to neckline from the breakout (p.347); inverse mirrored (p.346). Shoulder symmetry and level, which p.346 says \"should\" hold, and volume are not tested. No trade when both entry stops fill in one bar. A target reached on the entry day is booked that day, unless the stop is also inside that bar (order unknown).", "A|[Choice] option stop = 1 (Chua p.101-102): the neckline order only, stop at the right shoulder. Option entry = 1: after the neckline break a limit at the neckline, until filled, target reached or a close beyond the right shoulder"],
            "Book market not stated; daily bars of the chosen instrument. No costs. The book prints tops and bottoms together."),
        d("kdta_wedge", "Wedge breakout against the wedge", "Ch 15 · Wedge and climax (p.339-342)", "Long/Short", Live, false, &[],
            &["F|\"Bulkowski requires that at least five reversal points be touched to qualify the pattern as a wedge.\"", "E|[Choice] sell short on the first close below the lower line of a rising wedge; buy on the first close above the upper line of a falling one", "X|[Choice] target = the first swing-to-swing height from the entry; stop = the last swing on the other side", "A|[Choice] 3 open: (1) lines through the first and last swing of each side; (2) stop at the last swing on the other side; (3) the setup ends when the next swing changes the pattern. From the book: Swing points: two bars with higher lows (lower highs) on each side (DeMark / Williams, p.239). Five reversal points, three on one line (p.341-342); lines in the same direction and converging (p.339); close breakout against the wedge (p.263, p.342); target = height from the breakout (p.323, p.339). The climax and volume remarks are not applied. Stop counts first when one bar reaches both.", "A|Chua p.104 states the same entry and stop (last support of a falling wedge, last resistance of a rising one) and prints no target"],
            "Book market not stated; daily bars of the chosen instrument. No costs. No formula is printed."),
        d("kdta_three_crows", "Three black crows / white soldiers, pullback entry", "Ch 17 · Candlestick patterns (p.416)", "Long/Short", Live, false, &[],
            &["F|\"Nison believes that the first or second bar in the pattern is the best location for entry on the retracement.\"", "E|A limit order at the open of the second pattern bar (option: the first), working until a newer pattern replaces it", "X|Close after 10 bars; no stop (none is named)", "A|Four choices: (1) near their lows (highs) = close within a quarter of the range; (2) meaningful trend = the close before the pattern against 10 bars earlier; (3) the price inside the bar = its open; (4) exit after 10 bars. 'Preferably long' is an option, off: each body above the average of the 10 before. One position at a time."],
            "Book market not stated; daily bars of the chosen instrument. No costs."),
        d("kdta_island", "Island reversal, pullback entry", "Ch 17 · Island reversal (p.391)", "Long/Short", Live, false, &[],
            &["F|\"Pullbacks and throwbacks are very common and should be used as the entry point.\"", "E|After the second gap, a limit order at the edge of that gap, working until a newer island replaces it", "X|Stop = the extreme of the island (p.391); close after 20 bars", "A|Four choices: (1) lengthy trend = the close before the island against 40 bars earlier, and an island beyond the extreme of those 40 bars; (2) the pullback level is the second gap edge; (3) roughly the same price = the two gaps overlap; (4) exit after 20 bars. No limit on the island's length. One position at a time."],
            "Book market not stated; daily bars of the chosen instrument. No costs."),
        d("kdta_dead_cat", "Dead cat bounce short", "Ch 17 · Dead cat bounce (p.389-390)", "Short", Live, true, &[],
            &["F|\"Ideally, the rally should follow an event decline of over 20%.\" The rally is \"on lesser volume\", \"up to two weeks\".", "E|Sell short at the first close below the previous low, 2 to 10 bars after the decline low, when the rally's volume was lower than the sell-off's", "X|Stop = the rally high; close after 20 bars", "A|Four choices: (1) event decline = a low 20% or more under a close of the last 3 bars (the same 3 bars give the sell-off volume); (2) end of the bounce = a close below the previous low; (3) the close protective stop is at the rally high; (4) longer time horizon = 20 bars. One position at a time."],
            "Book market not stated; daily bars of the chosen instrument. No costs."),
        d("kdta_naked_bar", "Naked bar with inside bar reversal", "Ch 17 · Naked bar (p.397)", "Long/Short", Live, false, &[],
            &["F|\"If an inside bar follows a naked bar with open greater than naked bar close, it is a sign that the downtrend is reversing.\"", "E|A stop order beyond the inside bar, working until a newer pattern replaces it (mirrored for a naked up bar)", "X|Close after 5 bars; no stop (none is named)", "A|Two choices: (1) downtrend = the close before the naked bar below the close 10 bars earlier (mirrored); (2) exit after 5 bars. One position at a time."],
            "Book market not stated; daily bars of the chosen instrument. No costs."),
        d("kdta_hook", "Hook reversal day, downward break", "Ch 17 · Hook reversal (p.397)", "Long/Short", Live, false, &[],
            &["F|\"The narrow-range bar must open at above the previous high and close below the previous close.\"", "E|After a run up, a sell stop at the hook bar's low (mirrored after a run down), working until a newer hook replaces it", "X|Close after 5 bars; no stop (none is named)", "A|Two choices: (1) the run = 3 bars with higher highs and lows; (2) exit after 5 bars. Narrow = narrower than the previous bar (printed). Option: the second hook on the same page, no run: open beyond the previous high, a bar closing down, bought on a break back above the previous bar's close (mirrored). One position at a time."],
            "Book market not stated; daily bars of the chosen instrument. No costs."),
        d("kdta_crabel_stretch", "Crabel stretch opening-range breakout", "Ch 17 · Opening range breakout (p.406)", "Long/Short", Live, false, &[],
            &["F|\"Crabel found that the use of ORBs worked well with NR4, NR7, inside days, and hook days.\"", "E|After such a day, stop orders one stretch above and below the open (stretch = 10-day average distance from the open to the nearer extreme); the level reached first counts", "X|Close of the entry day", "A|One choice: exit at the close. A hook day = open beyond the previous extreme, close back against it, narrower range; a day whose first touching minute reaches both levels is skipped."],
            "A day trade on 1-minute bars: SPY and the NIFTY futures. No costs."),
        d("kdta_gap_3bar", "Opening gap: break of the first three 5-minute bars", "Ch 17 · Opening gap (p.383-384)", "Long/Short", Live, false, &[],
            &["F|\"watch the first three five-minute bars (a three-bar range)\" after an open outside the previous day's range (p.383-384).",
              "E|Stop orders at the high and the low of the first 15 minutes; the first one reached decides the day, one trade. A break in the gap direction is held (\"the trend will continue\"); a break toward the gap fill targets the previous day's close (p.384). [Choice] no fill-side trade when the range already reached that close.",
              "X|[Choice] stop (the book says \"a tight stop\") at the other side of the range; [Choice] exit at the session close; [Choice] no minimum gap: any open outside the previous session's range.",
              "A|The book's remark that the range must be obvious and \"not a continued run in the gap direction\" is not mechanised. Previous day's high, low and close are taken from its session minutes."],
            "Day trade on real 1-minute bars of SPY and the NIFTY near-month futures (R4 #1047); a day without minutes, and a futures roll day, makes no trade. No costs."),
        d("kdta_starc", "STARC band breakout", "Ch 14 · Bands (p.305-306)", "Long/Short", Live, false, &[],
            &["F|\"This system uses the ATR over five periods added to and subtracted from a five-period SMA of prices.\" (p.305)",
              "E|[Choice] buy at the close when it is above the upper band; sell short at the close when it is below the lower band",
              "X|[Choice] the opposite signal reverses the position",
              "A|[Choice] 4: (1) band width = 1 ATR (p.305-306; the book prints no multiplier); (2) the average is of closes and the ATR a simple mean; (3) a close beyond the band, filled at that close; (4) exit on the opposite breakout. The book's breakout use is its general remark on bands."],
            "Book market not stated; daily bars of the chosen instrument. No costs. No figures printed."),
        d("kdta_rs_alpha", "Relative strength by alpha against the S&P 500", "Ch 21 · Selection of issues (pp.538-539)", "Long", Live, false, &[],
            &["E|Weekly percentage changes of the stock plotted against those of the S&P 500 over a year, regression line; the intercept (alpha) measures strength relative to the index (p.538)",
              "A|52 weeks. Kirkpatrick and Dahlquist name the method but print no basket size, rebalance or exit; ours: top 10, month-end, a name is sold when it leaves the top 10, equal money, fill at the formation close, no costs. Universe: every stock ever in the S&P 500 (the book names none). SPY stands for the S&P 500.",
              "X|A name is sold at a month-end close when it has left the top 10 (ours: the book names no exit)."], ""),
        d("kdta_rs_slope", "Relative strength by the slope of the price curve", "Ch 21 · Selection of issues (p.539)", "Long", Live, false, &[],
            &["E|\"calculate the slope of the price curve in percentage terms over a specified period through a linear regression formula for each stock. The stocks can then be ranked by the slopes\" (p.539)",
              "A|26 weekly closes (the six months p.539 gives for relative strength), in percent of the first close. Kirkpatrick and Dahlquist name the method but print no basket size, rebalance or exit; ours: top 10, month-end, a name is sold when it leaves the top 10, equal money, fill at the formation close, no costs. Universe: every stock ever in the S&P 500 (the book names none).",
              "X|A name is sold at a month-end close when it has left the top 10 (ours: the book names no exit)."], ""),
        d("kdta_gold_djia", "Gold / DJIA ratio against its 48-month EMA", "Ch 21 · Selection of markets (p.526)", "Long", Live, false, &[],
            &["E|\"The broad signal as to when to switch from one asset class to another is given when the ratio crosses its 48-month EMA\" (p.526): hold gold above, stocks below",
              "A|Ratio of the unadjusted gold future (&GC) to the DJIA close at each month's last common day. Run it on gold (GLD or &GC) for the hard-asset side, on SPX/SPY/DJI for the stock side; other instruments give no trades. Signals start after 48 months (1982). Printed switch June 2002 comes out May 2002 here.",
              "X|Switched back when the ratio crosses its 48-month EMA the other way: the gold side ends below it, the stock side ends above it (p.526)."], close_note!()),
        d("kdta_note_spx", "Ten-year note / S&P 500 ratio against its 52-week EMA", "Ch 21 · Selection of markets (pp.530-531)", "Long", Live, false, &[],
            &["E|\"a plot of the ratio of bonds to stocks, as shown in Figure 21.6, shows very definite times when one or the other has the advantage\" (p.530)",
              "A|hold bonds when the note/S&P ratio is above its weekly EMA, stocks when below (no rule is printed with Figure 21.6, pp.530-531)",
              "A|52 weeks (the business-cycle signal line of p.528); unadjusted &ZN close over S&P 500 close at each week's last common day. Run it on &ZN for the bond side, on SPX/SPY for the stock side.",
              "X|Switched back when the ratio crosses its weekly EMA the other way (ours: no rule is printed)."], close_note!()),
        d("kdta_macd_above0", "MACD signal-line buy while MACD is above zero", "Ch 18 · Confirmation, MACD (p.436)", "Long", Live, false, &[],
            &["E|\"when the MACD is above zero, suggesting an upward trend, buy signals occur when the MACD crosses from below to above the signal line\" (p.436)",
              "A|[2 choices] exit when the MACD falls below zero (downward signal-line crosses are not traded while the trend is up); no short side. MACD 12/26, signal 9.",
              "X|Sold when the MACD falls below zero (ours: no exit is printed)."], close_note!()),
        d("kdta_roc14", "14-day ROC zero cross in an upward trend", "Ch 18 · Confirmation, ROC (p.439)", "Long", Live, false, &[],
            &["E|\"With an upward trend, one way to use the ROC is for the crossover of the ROC upward through the zero line to trigger a buy signal\" (p.439)",
              "A|[2 choices] upward trend = close above its 200-day average; exit when the ROC crosses back below zero. The book says the signal is not reliable alone.",
              "X|Sold when the ROC crosses back below zero (ours: no exit is printed)."], close_note!()),
        d("kdta_rsi_drop10", "RSI falls 10 points from a peak above 70: buy stop above the day's high", "Ch 18 · Confirmation, RSI (p.440)", "Long", Live, false, &[],
            &["E|\"place a buy stop above the daily high when the RSI declines 10 points from a recent peak above 70. The buy stop can be adjusted each day until either it is triggered for a day or two trade or the RSI continues to decline\"",
              "A|[3 choices] uptrend = close above its 200-day average; out at the close one day after entry (hold); the order is cancelled when RSI drops below 50 (our reading of 'until ... the RSI continues to decline'). One tick above the high. RSI 14. The book's bar on buying when a downward failure swing develops is not applied.",
              "X|Out at the close one day after entry (\"for a day or two trade\", p.440)."], close_note!()),
        d("kdta_force7", "Elder Force Index (7) crosses zero after a divergence", "Ch 18 · Confirmation, Force Index (p.426-427)", "Long/Short", Live, false, &[],
            &["F|Force Index = (close - previous close) x volume, 7-day EMA (p.426)",
              "E|After a positive divergence the upward break of the index through zero is the buy signal",
              "X|\"placing a sell stop at the low of the signal point and moving it upward to the low of each successive day until finally triggered\" (p.427)",
              "A|[3 choices] divergence = over the last 20 days the later half has a lower price low and a higher index low; entry by buy stop at the signal day's high, next day only. Sales are the mirror (higher price high, lower index high, break down through zero)."], close_note!()),
        d("kdta_mfi7", "Money Flow Index (7) 80/20 in the trend direction", "Ch 18 · Confirmation, Money Flow Index (p.425)", "Long/Short", Live, false, &[],
            &["F|MFI = 100 - 100 / (1 + positive money flow / negative money flow), 7 days, 80 / 20 lines (p.425)",
              "E|Act only in the direction of the trend: buy when the MFI comes back up through 20 in an uptrend; short when it comes back down through 80 in a downtrend",
              "X|Long closed when the MFI crosses above 80, short when it crosses below 20",
              "A|[3 choices] trend = close against its 200-day average; the trigger and the exit as above. Needs volume."], close_note!()),
        d("kdta_rsi_swing", "RSI failure swing", "Ch 18 · Confirmation, RSI (p.440)", "Long/Short", Live, false, &[],
            &["E|\"A failure swing occurs when the oscillator exceeds a previous extreme, top or bottom, corrects, and then heads for the old top or bottom but fails to exceed it\" (p.440); enter on the break of the retracement point",
              "A|[3 choices] a swing turns after 5 RSI points; the first extreme must be below 30 (above 70 for sales) and the setup ends if RSI reaches the other zone before the breakout; stop and reverse on the opposite failure swing. RSI 14.",
              "X|Stop and reverse on the opposite failure swing (ours: no exit is printed)."], close_note!()),
        d("kdta_popsteckle2", "Popsteckle (Steckler): quiet ADX, strong stochastics, high-volume breakout", "Ch 18 · ADX (p.448-450)", "Long", Live, false, &[],
            &["F|14-day ADX below 20; 8-day %K rising above 70; 8-week %K rising above 50; bullish market",
              "E|\"Stock breaks upward out of congestion on volume 50% above its 50-day simple moving average\"",
              "A|[3 choices] breakout = close above the prior 20 days' high; bull market = close above its 200-day average; exit when the 8-day %K falls below 50 (no exit is printed). The 8-week %K uses completed weeks. Single stocks; needs volume.",
              "X|Sold when the 8-day %K falls below 50 (ours: no exit is printed)."], close_note!()),
        nt("kdta_connors_wr", "Connors wide-range bar reversal", "Ch 17 · Wide-range bar (p.391)", "Long/Short",
           "duplicate: Connors's Wide Range Exhaustion Gap Reversal is already in the vault (ats_wide_range_gap, also btp2_wide_range_exhaustion_gap_long and _short); K&D only cites it",
           &["E|\"place a buy entry stop at the first day's close with a protection stop at the first day's low\" (p.391)", "X|\"sell on the close, or if the close on the action day is within 10-15% of the high sell on the next day opening\""]),
        nt("kdta_raschke_nr4", "Raschke NR4 / inside day with 6/100-day volatility", "Ch 17 · Narrow-range bar (p.392)", "Long/Short",
           "duplicate: Raschke's ID/NR4 with the 6/100-day historical-volatility filter is already in the vault (Street Smarts, ss.rs); K&D only cites it",
           &["E|\"If the 6-day historic volatility is 50% less than the 100-day ... The buy and sell entry stops are placed at the high and low of the qualified NR4 or inside day\" (p.392)"]),
        nt("kdta_connors_vix_ma", "Connors VIX 5% / 10% stretch zones", "Ch 17 · VIX (p.392)", "Long",
           "zones for 'when action can be contemplated', not entry/exit rules (\"not necessarily a good time to buy except on throwbacks\"); Connors' own VIX rules are in the vault (ws5, vixr)",
           &["F|\"Connors uses a 5% deviation from a ten-day simple moving average ... When the ratio is above 5%, and even more so when it is above 10% of the SMA, the time is usually excellent to buy\" (p.392)"]),
        nt("kdta_donchian4", "Donchian four-week rule", "Ch 12 · Channels (p.230)", "Long/Short",
           "duplicate: the four-week (20-day) breakout stop-and-reverse is already in the vault (covel/turtle and other channel-breakout modules)",
           &["E|\"Buy when the highest high over the past four weeks is broken, and sell when the lowest low over the past four weeks is broken. A 'stop-and-reverse' strategy\" (p.230)"]),
        nt("kdta_holy_grail", "Raschke Holy Grail", "Ch 18 · ADX (p.448)", "Long/Short",
           "duplicate of Street Smarts' Holy Grail (ss.rs); K&D's version is incomplete (\"comes close to that EMA\", target then a judgement)",
           &["E|\"a 14-day ADX must be above 30 ... enter in the direction of the trend when the price touches or comes close to that EMA\" (p.448)"]),
        nt("kdta_popsteckle", "Popsteckle (Steckler / Bernstein)", "Ch 18 · ADX (p.448)", "Long",
           "setup needs judgement (\"Recent low volatility in price action (dull action)\", \"breaks upward out of congestion\") and states no exit",
           &["F|Setup rules 1-6 (p.448): 14-day ADX < 20, 8-day %K rising above 70, 8-week %K rising above 50, bullish market, breakout on volume 50% above its 50-day SMA"]),
        nt("kdta_mama_fama", "MAMA / FAMA crossover", "Ch 14 · Moving averages (p.283)", "Long/Short",
           "the MESA adaptive moving average formulas are not given in the book (\"the calculation of these moving averages is complicated\")",
           &["E|\"A buy or sell signal is generated when the MAMA crosses the FAMA\" (p.283)"]),
        nd("kdta_thrust_weekly", "Five-week breadth thrust above 1.65", "Ch 8 · Breadth thrust (p.141-142)", "Long",
           "weekly NYSE advances/declines/total-issues counts (the vault has daily counts only) and the exit is only an outcome window (\"rose an average of 17.6% over the next 52 weeks\")",
           &["E|\"when the breadth ratio thrust above 1.65 ... calculated as the five-week total of the weekly advances to total issues ratio less the weekly declines to total issues ratio\" (p.141-142)"]),
        nd("kdta_short_sales", "Public / specialist short-sale ratios (Colby)", "Ch 7 · Sentiment (p.116)", "Long/Short",
           "weekly NYSE public, member and specialist short-sale volumes 1946-2000",
           &["E|\"when the current ratio exceeded by 45.7% its 50-week exponential moving average, a buy signal was generated, and when the current ratio declined to 45.7% below its 50-week exponential moving average, a sell signal was generated\" (p.116)"]),
        nd("kdta_margin_debt", "Margin debt 15-month rate of change", "Ch 10 · Flow of funds (p.171)", "Long",
           "monthly NYSE margin debt",
           &["E|\"uses a 15-month rate of change ... When, over this period, the indicator crosses above -21%, a buy signal is generated, and when it crosses below 61%, a sell signal is generated\" (p.171)"]),
        nd("kdta_polls", "Sentiment polls (AAII, Consensus, Market Vane)", "Ch 7 · Polls (p.99-101)", "Long/Short",
           "weekly AAII / Consensus Inc. / Market Vane survey histories (and the Consensus / Market Vane band widths are not fully specified)",
           &["F|AAII: 2-week MA of bulls/(bulls+bears) above 67.5 -> market fell 2.8% p.a.; below 49.0 -> rose 20.6% p.a. (Ned Davis, July 1987-January 2005, p.99)", "F|Consensus Bullish Sentiment: buy above two standard deviations, 25.1% gain 1983-1998 (p.100)", "F|Market Vane: standard deviation band about a 15-day MA, buy when the MA rises above the lower band; 82% profitable 1988-1998 (p.101)"]),
        nd("kdta_williams_oi", "Larry Williams open-interest decline", "Ch 18 · Open interest (p.431)", "Long",
           "futures open interest; also needs a judged trading range",
           &["F|\"a 30% change in open interest is necessary before action is contemplated\" (p.431)"]),
    ]);
    v.extend(R1038.iter().map(|c| d(c.0, c.1, c.4, c.2, Live, false, c.3, c.6, c.5)));
    for d in v.iter_mut() { d.needs_volume |= matches!(d.id, "kdta_force7" | "kdta_mfi7" | "kdta_popsteckle2"); }
    v
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let base = id.trim_end_matches("_nse");
    let mkt = if id.ends_with("_nse") { "NSE" } else { "NYSE" };
    Some(match base {
        "kdta_vix_ema" => ("kdta_vix", "K&D VIX rules", "Colby 10-day EMA"),
        "kdta_rsi_wrong_long" => ("kdta_rsi_wrong", "K&D \"RSI is wrong\"", "Long"),
        "kdta_rsi_wrong_short" => ("kdta_rsi_wrong", "K&D \"RSI is wrong\"", "Short"),
        "kdta_apple_sar" => ("kdta_apple", "K&D Apple-a-Day system", "20/20 stop and reverse"),
        "kdta_apple_v2" => ("kdta_apple", "K&D Apple-a-Day system", "22/20 long only, 2% stop"),
        "kdta_may_oct" => ("kdta_calendar", "K&D seasonal", "May-October"),
        "kdta_pullback6" => ("kdta_short_term", "K&D short-term patterns", "6% pullback"),
        "kdta_two_bar" => ("kdta_short_term", "K&D short-term patterns", "Two-bar breakout"),
        "kdta_crabel_4day" => ("kdta_short_term", "K&D short-term patterns", "Crabel four-day"),
        "kdta_crabel_nr" => ("kdta_short_term", "K&D short-term patterns", "NR4 / NR7"),
        "kdta_hikkake" => ("kdta_short_term", "K&D short-term patterns", "Hikkake"),
        "kdta_breakaway_gap" => ("kdta_short_term", "K&D short-term patterns", "Breakaway gap"),
        "kdta_three_inside" => ("kdta_short_term", "K&D short-term patterns", "Three inside"),
        "kdta_three_outside" => ("kdta_short_term", "K&D short-term patterns", "Three outside"),
        "kdta_double" => ("kdta_chart", "K&D chart patterns", "Double top / bottom"),
        "kdta_rectangle" => ("kdta_chart", "K&D chart patterns", "Rectangle"),
        "kdta_hns" => ("kdta_chart", "K&D chart patterns", "Head and shoulders"),
        "kdta_wedge" => ("kdta_chart", "K&D chart patterns", "Wedge"),
        "kdta_three_crows" => ("kdta_short_term", "K&D short-term patterns", "Three crows"),
        "kdta_island" => ("kdta_short_term", "K&D short-term patterns", "Island reversal"),
        "kdta_dead_cat" => ("kdta_short_term", "K&D short-term patterns", "Dead cat bounce"),
        "kdta_naked_bar" => ("kdta_short_term", "K&D short-term patterns", "Naked bar"),
        "kdta_hook" => ("kdta_short_term", "K&D short-term patterns", "Hook reversal"),
        "kdta_crabel_stretch" => ("kdta_short_term", "K&D short-term patterns", "Crabel stretch"),
        "kdta_starc" => ("kdta_bands", "K&D bands", "STARC breakout"),
        "kdta_gap_3bar" => ("kdta_short_term", "K&D short-term patterns", "Opening gap"),
        "kdta_rs_alpha" => ("kdta_rs", "K&D relative strength", "Alpha rank"),
        "kdta_rs_slope" => ("kdta_rs", "K&D relative strength", "Trend-slope rank"),
        "kdta_gold_djia" => ("kdta_trend", "K&D trend rules", "Gold / DJIA switch"),
        "kdta_note_spx" => ("kdta_trend", "K&D trend rules", "Note / S&P switch"),
        "kdta_macd_above0" => ("kdta_osc", "K&D oscillator rules", "MACD above zero"),
        "kdta_roc14" => ("kdta_osc", "K&D oscillator rules", "14-day ROC"),
        "kdta_rsi_drop10" => ("kdta_osc", "K&D oscillator rules", "RSI 10-point dip"),
        "kdta_force7" => ("kdta_osc", "K&D oscillator rules", "Force Index"),
        "kdta_mfi7" => ("kdta_osc", "K&D oscillator rules", "Money Flow Index"),
        "kdta_rsi_swing" => ("kdta_osc", "K&D oscillator rules", "RSI failure swing"),
        "kdta_popsteckle2" => ("kdta_osc", "K&D oscillator rules", "Popsteckle"),
        "kdta_nh_nl" | "kdta_adline" | "kdta_ad1018" | "kdta_adr191" | "kdta_zweig_thrust" | "kdta_haurlan20" | "kdta_haurlan200" | "kdta_plurality" | "kdta_hughes" | "kdta_haurlan_zero" | "kdta_absolute_breadth" => ("kdta_breadth", "K&D breadth systems", mkt),
        "kdta_arms265" | "kdta_arms_ext" | "kdta_arms10ma" | "kdta_arms11" => ("kdta_arms", "K&D Arms Index systems", mkt),
        "kdta_decennial" | "kdta_thanksgiving" | "kdta_mon_fri" | "kdta_oj_june" => ("kdta_calendar", "K&D seasonal", R1038.iter().find(|c| c.0 == base).map_or("", |c| c.1)),
        "kdta_yield_ratio" => ("kdta_funds", "K&D flow of funds", R1038.iter().find(|c| c.0 == base).map_or("", |c| c.1)),
        "kdta_pcr_ratio" | "kdta_kaeppel" | "kdta_cot_bond" => ("kdta_sentiment2", "K&D sentiment", R1038.iter().find(|c| c.0 == base).map_or("", |c| c.1)),
        "kdta_three_steps" | "kdta_m2" | "kdta_bank_loans" | "kdta_misery" | "kdta_zweig_fed" => ("kdta_funds", "K&D flow of funds", R1038.iter().find(|c| c.0 == base).map_or("", |c| c.1)),
        "kdta_dow_theory" => ("kdta_dowtheory", "K&D Dow Theory", R1038.iter().find(|c| c.0 == base).map_or("", |c| c.1)),
        "kdta_climax" => ("kdta_climax", "K&D weekly climax", R1038.iter().find(|c| c.0 == base).map_or("", |c| c.1)),
        "kdta_above30w" | "kdta_bullish_pct" | "kdta_90day" => ("kdta_stockgroup", "K&D stock-group breadth", R1038.iter().find(|c| c.0 == base).map_or("", |c| c.1)),
        "kdta_ad_sma30" | "kdta_mcclellan" | "kdta_summation" | "kdta_zweig_reversal" | "kdta_ad21" | "kdta_pullback200" | "kdta_ndr_nhnl" | "kdta_hl_logic" =>
            ("kdta_breadth2", "K&D breadth signals", R1038.iter().find(|c| c.0 == base).map_or("", |c| c.1)),
        _ if id.starts_with("kdta_") => ("kdta_other", "K&D cited rules (not testable)", ""),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let base = id.trim_end_matches("_nse");
    Some(match base {
        "kdta_macd_above0" => vec![p("both", "1 = buy while both MACD lines are above zero, sell when both are below (Khoo p.161)", 0.0, 0.0, 1.0, 1.0)],
        "kdta_crabel_inside" => vec![p("confirm", "1 = the inside day must also close above (below) the prior close to buy (sell) (Kirkpatrick p.317)", 0.0, 0.0, 1.0, 1.0)],
        "kdta_crabel_4day" | "kdta_hikkake" | "kdta_breakaway_gap" | "kdta_three_inside" | "kdta_three_outside" => vec![],
        "kdta_double" => vec![p("tol", "Same price = within this fraction", 0.03, 0.005, 0.1, 0.005), p("stop", "1 = stop at the second bottom (top), no target, trailed under the swings (Chua)", 0.0, 0.0, 1.0, 1.0), p("target", "0 = no profit target, only the stop (Rotella pdf 203-211)", 1.0, 0.0, 1.0, 1.0), p("p123", "1 = 1-2-3 form: point 3 holds the 0.618 retracement of leg 1-2, entry on two closes beyond point 2 (Person, Forex Conquered p.140-141); 2 = Jobman M / W: second top lower (bottom higher), stop there, no target, trailed (Handbook of Technical Analysis pdf 58-59)", 0.0, 0.0, 2.0, 1.0)],
        "kdta_rectangle" => vec![p("tol", "Same price = within this fraction", 0.03, 0.005, 0.1, 0.005), p("entry", "1 = wait for the pullback to the broken line (Chua)", 0.0, 0.0, 1.0, 1.0), p("range", "1 = trade inside the rectangle with the earlier trend (Chua)", 0.0, 0.0, 1.0, 1.0), p("midstop", "1 = breakout stop at the middle of the range (Jobman, Handbook of Technical Analysis pdf 77); not used with entry or range", 0.0, 0.0, 1.0, 1.0), p("target", "0 = no profit target, only the stop (Rotella pdf 203-211)", 1.0, 0.0, 1.0, 1.0)],
        "kdta_hns" => vec![p("stop", "1 = neckline order only, stop at the right shoulder (Chua)", 0.0, 0.0, 1.0, 1.0), p("entry", "1 = wait for the pullback to the broken line (Chua)", 0.0, 0.0, 1.0, 1.0), p("target", "0 = no profit target, only the stop (Rotella pdf 203-211)", 1.0, 0.0, 1.0, 1.0)],
        "kdta_wedge" => vec![p("dir", "1 = trade whichever line is closed beyond (Person, Complete Guide p.104); the target is the opening of the wedge either way", 0.0, 0.0, 1.0, 1.0), p("direction", "1 = only the side of the trend before the pattern, as a continuation (Rotella pdf 215; trend = 50 bars, our reading)", 0.0, 0.0, 1.0, 1.0), p("closes", "Closes beyond the line needed (2 = Person, Forex Conquered p.142)", 1.0, 1.0, 2.0, 1.0)],
        "kdta_hook" => vec![p("second", "1 = the second hook on p.397 (break back above the previous close)", 0.0, 0.0, 1.0, 1.0)],
        "kdta_three_crows" => vec![p("bar", "Entry inside pattern bar 1 or 2", 2.0, 1.0, 2.0, 1.0), p("long", "1 = long bodies only ('preferably long')", 0.0, 0.0, 1.0, 1.0)],
        "kdta_island" | "kdta_dead_cat" | "kdta_naked_bar" | "kdta_crabel_stretch" | "kdta_gap_3bar" => vec![],
        "kdta_starc" => vec![p("k", "Band width in 5-day average true ranges", 1.0, 0.5, 3.0, 0.25)],
        "kdta_crabel_nr" => vec![p("nr", "Narrow range over N days (4 or 7)", 4.0, 4.0, 7.0, 3.0)],
        "kdta_pcr_ratio" => vec![p("hi", "Extreme ratio that buys", 1.1, 1.02, 1.5, 0.02)],
        "kdta_kaeppel" => vec![p("short", "1 = the sell signal also goes short", 0.0, 0.0, 1.0, 1.0)],
        "kdta_mcclellan" => vec![p("level", "Oscillator extreme (book 100 or 150)", 100.0, 50.0, 200.0, 10.0)],
        "kdta_ad21" => vec![p("ratio", "Advance / decline ratio (book 2 or 3)", 2.0, 1.5, 4.0, 0.5)],
        "kdta_hl_logic" => vec![p("smooth", "0 = raw index; 1 = 10-week average", 0.0, 0.0, 1.0, 1.0)],
        "kdta_vix_ema" => vec![p("ema", "VIX EMA length", 10.0, 3.0, 30.0, 1.0)],
        "kdta_rsi_wrong_long" | "kdta_rsi_wrong_short" => vec![
            p("rsi", "RSI length", 14.0, 5.0, 30.0, 1.0), p("hi", "Upper RSI level", 75.0, 55.0, 90.0, 1.0),
            p("lo", "Lower RSI level", 25.0, 10.0, 45.0, 1.0), p("days", "Time exit (bars)", 20.0, 5.0, 60.0, 1.0)],
        "kdta_apple_sar" => vec![p("buy_weeks", "Buy: close above the high of the past N weeks", 20.0, 4.0, 52.0, 1.0), p("sell_weeks", "Sell: close below the low of the past N weeks", 20.0, 4.0, 52.0, 1.0)],
        "kdta_apple_v2" => vec![p("buy_weeks", "Buy: close above the high of the past N weeks", 22.0, 4.0, 52.0, 1.0), p("sell_weeks", "Trailing exit: close below the low of the past N weeks", 20.0, 4.0, 52.0, 1.0), p("stop_pct", "Protective stop below entry (%)", 2.0, 0.5, 10.0, 0.5)],
        "kdta_may_oct" => vec![p("shorts", "Short from May 15 (1) or cash (0)", 1.0, 0.0, 1.0, 1.0)],
        "kdta_two_bar" => vec![p("tick", "Offset 'one tick' in ticks of the instrument", 1.0, 0.0, 10.0, 1.0)],
        "kdta_pullback6" => vec![p("pct", "Buy limit below yesterday's close (%)", 6.0, 1.0, 15.0, 0.5)],
        "kdta_nh_nl" => vec![p("shorts", "Reverse to short (1) or cash (0)", 1.0, 0.0, 1.0, 1.0)],
        "kdta_adline" => vec![p("shorts", "Reverse to short (1) or cash (0)", 1.0, 0.0, 1.0, 1.0)],
        "kdta_ad1018" => vec![p("level", "One-day advances/declines level", 1.018, 0.5, 2.0, 0.001), p("shorts", "Reverse to short (1) or cash (0)", 1.0, 0.0, 1.0, 1.0)],
        "kdta_adr191" => vec![p("days", "Sum length (days)", 10.0, 5.0, 20.0, 1.0), p("level", "10-day advances / 10-day declines level", 1.91, 1.2, 3.0, 0.01), p("hold", "Bars held (a year = 252)", 252.0, 20.0, 504.0, 1.0)],
        "kdta_plurality" => vec![p("sum", "Days summed (book 25)", 25.0, 5.0, 60.0, 1.0), p("bb", "Bollinger length (book 324)", 324.0, 50.0, 500.0, 1.0),
            p("sd", "Band width in standard deviations (book 2)", 2.0, 1.0, 3.0, 0.1), p("hold", "Time stop in bars (book: 15 or 30; 15 = vault reading)", 15.0, 1.0, 60.0, 1.0),
            p("norm", "0 = raw |A - D| (book rule); 1 = |A - D| / (A + D) (book's suggestion p.138)", 0.0, 0.0, 1.0, 1.0)],
        "kdta_zweig_thrust" => vec![p("ma", "SMA of A/(A+D) (book 10; authors' 4-6 option)", 10.0, 3.0, 20.0, 1.0), p("buy", "Buy above", 0.659, 0.5, 0.8, 0.001), p("sell", "Sell below", 0.366, 0.2, 0.5, 0.001)],
        "kdta_haurlan20" => vec![p("ema", "EMA length of A-D", 20.0, 5.0, 60.0, 1.0), p("buy", "Buy below", -200.0, -1000.0, 0.0, 10.0), p("sell", "Sell above", 200.0, 0.0, 1000.0, 10.0), p("time_stop", "Time stop in bars (0 = none)", 0.0, 0.0, 200.0, 1.0)],
        "kdta_hughes" => vec![p("ma", "SMA length of the ratio", 10.0, 1.0, 50.0, 1.0), p("shorts", "Reverse to short (1) or cash (0)", 1.0, 0.0, 1.0, 1.0)],
        "kdta_haurlan_zero" => vec![p("ema", "EMA length of A-D (book 3, 20, 200)", 20.0, 3.0, 200.0, 1.0), p("shorts", "Reverse to short (1) or cash (0)", 1.0, 0.0, 1.0, 1.0)],
        "kdta_arms11" => vec![p("ma", "SMA length of the Arms Index (book 11)", 11.0, 3.0, 30.0, 1.0), p("level", "Level crossed (book 0.800)", 0.8, 0.5, 1.5, 0.001), p("flip", "0 = buy below, sell above; 1 = the reverse", 0.0, 0.0, 1.0, 1.0)],
        "kdta_absolute_breadth" => vec![p("pct", "Above the previous EMA by (%)", 81.0, 10.0, 200.0, 1.0), p("ema", "EMA length (book 2)", 2.0, 2.0, 10.0, 1.0), p("hold", "Sessions held", 13.0, 1.0, 60.0, 1.0), p("side", "1 = buy the cross, -1 = sell short", 1.0, -1.0, 1.0, 2.0)],
        "kdta_haurlan200" => vec![p("ema", "EMA length of A-D", 200.0, 50.0, 400.0, 10.0), p("buy", "Buy below", -550.0, -2000.0, 0.0, 10.0), p("sell", "Sell above", 550.0, 0.0, 2000.0, 10.0), p("time_stop", "Time stop in bars (0 = none; authors' test 50)", 0.0, 0.0, 200.0, 1.0)],
        "kdta_arms265" => vec![p("level", "Arms Index above", 2.65, 1.5, 4.0, 0.05), p("hold", "Bars held (book 252; authors' 40)", 252.0, 10.0, 504.0, 1.0)],
        "kdta_arms_ext" => vec![p("low", "Arms Index below", 0.523, 0.3, 0.8, 0.001), p("high", "Arms Index above", 1.444, 1.1, 2.5, 0.001), p("hold", "Bars held after the last signal (a year = 252)", 252.0, 10.0, 504.0, 1.0)],
        "kdta_arms10ma" => vec![p("ma", "SMA length of the Arms Index", 10.0, 3.0, 30.0, 1.0), p("level", "SMA breaks above", 1.266, 1.0, 2.0, 0.001), p("hold", "Bars held (a year = 252)", 252.0, 10.0, 504.0, 1.0)],
        "kdta_bullish_pct" => vec![p("rev", "0 = buy below 30, sell above 70; 1 = 3-box column reversal from below 30 / above 70", 0.0, 0.0, 1.0, 1.0)],
        "kdta_rs_alpha" | "kdta_rs_slope" => vec![p("top", "Stocks held", 10.0, 1.0, 50.0, 1.0),
            if id == "kdta_rs_alpha" { p("weeks", "Weekly returns in the regression", 52.0, 26.0, 104.0, 13.0) } else { p("weeks", "Weekly closes in the regression", 26.0, 13.0, 104.0, 13.0) },
            p("members", "Universe: 0 = every stock ever in the S&P 500, 1 = today's members only (survivorship bias)", 0.0, 0.0, 1.0, 1.0)],
        "kdta_gold_djia" => vec![p("len", "EMA length in months", 48.0, 12.0, 96.0, 6.0)],
        "kdta_note_spx" => vec![p("len", "EMA length in weeks", 52.0, 13.0, 104.0, 13.0)],
        "kdta_roc14" => vec![p("roc", "ROC length", 14.0, 5.0, 50.0, 1.0), p("trend", "Trend average (days)", 200.0, 20.0, 300.0, 10.0)],
        "kdta_rsi_drop10" => vec![p("drop", "RSI points below the peak", 10.0, 3.0, 25.0, 1.0), p("hold", "Days held after entry", 1.0, 0.0, 5.0, 1.0)],
        "kdta_force7" => vec![p("look", "Divergence window (days)", 20.0, 8.0, 60.0, 2.0), p("shorts", "1 = both printed sides (p.427), 0 = long only", 1.0, 0.0, 1.0, 1.0)],
        "kdta_mfi7" => vec![p("days", "MFI length", 7.0, 3.0, 30.0, 1.0), p("trend", "Trend average (days)", 200.0, 20.0, 300.0, 10.0)],
        "kdta_rsi_swing" => vec![p("turn", "RSI points that turn a swing", 5.0, 2.0, 15.0, 1.0), p("level", "Oversold level (overbought = 100 minus it)", 30.0, 15.0, 45.0, 1.0)],
        "kdta_popsteckle2" => vec![p("out", "Breakout: days of prior highs", 20.0, 5.0, 60.0, 1.0), p("vol", "Volume times its 50-day average", 1.5, 1.0, 3.0, 0.1)],
        _ if id.starts_with("kdta_") => vec![],
        _ => return None,
    })
}

// ------------------------------------------------------------------ R4 #1038 cards (p.115-205)

/// (id, name, direction, series, chapter, notes, rules)
type Card = (&'static str, &'static str, &'static str, &'static [&'static str], &'static str, &'static str, &'static [&'static str]);
const CAL: &str = "Ch 9 · Temporal patterns";
const KDTA_YC: &[&str] = &["DGS10", "DTB3"];
pub const KDTA_ABOVE: &str = "SP500_PCT_ABOVE150";
pub const KDTA_PF: &str = "SP500_PF_BULLISH_PCT";
pub const KDTA_90: &str = "SP500_90PCT_DAY";
const STOCK_NOTE: &str = "Counted from the S&P 500 stocks held (some delisted members have no price file), days with 100 or more stocks; the book means the whole exchange. Membership is not point-in-time: a stock is counted before it joined the index.";

/// Per date: [stocks, above their 150-day average], [stocks with a P&F signal, bullish], [volume up, down, points up, down].
type Tally = BTreeMap<String, [f64; 8]>;

fn add_stock(t: &mut Tally, r: &[crate::Row]) {
    let c: Vec<f64> = r.iter().map(|r| r.close).collect();
    let sig = super::psntd::pf_dtb(&c, 1.0, 3).0;
    let (mut sum, mut pf) = (0.0, 0i8);
    for i in 0..r.len() {
        sum += c[i];
        if i >= 150 { sum -= c[i - 150]; }
        if sig[i] != 0 { pf = sig[i]; }
        let e = t.entry(r[i].date.clone()).or_default();
        if i >= 149 { e[0] += 1.0; e[1] += dm_gt(c[i], sum / 150.0, c[i]) as u8 as f64; }
        if pf != 0 { e[2] += 1.0; e[3] += (pf > 0) as u8 as f64; }
        if i > 0 {
            let d = c[i] - c[i - 1];
            if d > 0.0 { e[4] += r[i].volume.unwrap_or(0.0); e[6] += d; } else if d < 0.0 { e[5] += r[i].volume.unwrap_or(0.0); e[7] -= d; }
        }
    }
}

/// +-1 = a 90% day, +0.8 = an 80% upside day, 0 = neither.
fn day90(e: &[f64; 8]) -> f64 {
    let (vol, pts) = (e[4] + e[5], e[6] + e[7]);
    let (up, down) = ((e[4] / vol).min(e[6] / pts), (e[5] / vol).min(e[7] / pts));
    if up >= 0.9 { 1.0 } else if down >= 0.9 { -1.0 } else if up >= 0.8 { 0.8 } else { 0.0 }
}

/// The three S&P 500 stock-group series, counted once at start.
// shortcut: reads every member file at start-up; cache the result if start-up gets slow
pub fn stock_series(cat: &crate::baskets::Catalogue) -> Vec<(&'static str, BTreeMap<String, f64>)> {
    let mut t = Tally::new();
    for m in cat.members("us_sp500_past") {
        if let Ok(r) = cat.adjusted_rows(&m.key) { add_stock(&mut t, &r); }
    }
    let pick = |f: &dyn Fn(&[f64; 8]) -> Option<f64>| t.iter().filter_map(|(d, e)| f(e).map(|v| (d.clone(), v))).collect::<BTreeMap<_, _>>();
    let all = [
        (KDTA_ABOVE, pick(&|e| (e[0] >= 100.0).then(|| 100.0 * e[1] / e[0]))),
        (KDTA_PF, pick(&|e| (e[2] >= 100.0).then(|| 100.0 * e[3] / e[2]))),
        (KDTA_90, pick(&|e| (e[0] >= 100.0 && e[4] + e[5] > 0.0).then(|| day90(e)))),
    ];
    all.into_iter().filter(|(_, m)| !m.is_empty()).collect()
}

const KDTA_PCVXO: &[&str] = &["CBOE_EQ_PCR", "VXO_OHLC.Close"];
const KDTA_DOW: &[&str] = &["DJ_INDUSTRIAL", "DJ_TRANSPORT"];
const KDTA_M2: &[&str] = &["M2SL.Value", "M2SL.Mean12"];
const KDTA_LOANS: &[&str] = &["LOANS.Value", "LOANS.YearAgo"];
const KDTA_MISERY: &[&str] = &["CPIAUCNS_yoy_release", "UNRATE.Value", "BOU_TB3M"];
const KDTA_TARGET: &[&str] = &["FEDTARGET"];
const KDTA_COT: &[&str] = &["COT_020601.NonCommLong", "COT_020601.NonCommShort"];
const KDTA_DISC: &[&str] = &["BOU_DISCOUNT"];
const BR: &str = "Ch 8 · Measuring market strength";
const KDTA_HL: &[&str] = &["NYSE_NEW_HIGHS", "NYSE_NEW_LOWS", "NYSE_ADV_DEC.Advances", "NYSE_ADV_DEC.Declines", "NYSE_ADV_DEC.Unchanged"];
// Page numbers from here to the end of this table (marked PDF p.) are PDF pages; printed = about 17-19 lower.
const R1038: &[Card] = &[
    ("kdta_decennial", "Decennial pattern: long years ending 5, 8, 9; out years ending 3, 7, 0", "Long", &[], CAL,
        "[2 unstated] years not named (1, 2, 4, 6) keep the previous state; the 'year' starts 1 October of the calendar year before.",
        &["E|\"Years ending in 5, 8, and most of 9 are advancing years\" (PDF p.180)", "X|\"years ending in 3,7, and 10 (and sometimes 6) are often down years\"; the year starts in October (PDF p.180)"]),
    ("kdta_thanksgiving", "Pre-Thanksgiving: long the two weeks before the holiday", "Long", &[], CAL,
        "Two weeks = 14 calendar days: bought at the first close on or after that day, sold at the Wednesday close. US holiday calendar.",
        &["E|\"the two weeks before Thanksgiving seem always to be positive\" (PDF p.185)", "X|the close before the holiday"]),
    ("kdta_mon_fri", "Buy Monday, sell Friday", "Long", &[], CAL,
        "Fills at the closes of the first and last trading day of each week (the book names no price). The book calls such day effects inconsistent.",
        &["E|\"Buy stocks on Monday and sell stocks on Friday\" (PDF p.185)", "X|the last close of the week"]),
    ("kdta_oj_june", "Orange juice seasonal: short 4 June, cover 1 July", "Short", &[], CAL,
        "Momsen's entry and exit dates as quoted (74% profitable over 35 years); fills at the close of the first trading day on or after each date.",
        &["E|\"short trades initiated on June 4 and closed on July 1\" (PDF p.183)", "X|the close on 1 July"]),
    ("kdta_ad_sma30", "Index and A/D line both above / below their 30-day averages", "Long/Short", NYSE_AD, BR,
        "A/D line = running total of NYSE advances minus declines. Book test on the S&P 500, April 2000 - February 2005: -13.6% against -18.2% buy and hold.",
        &["E|buy when both the index and the breadth line are above their 30-day simple averages (PDF p.151)", "X|reverse when both are below (PDF p.151)"]),
    ("kdta_mcclellan", "McClellan oscillator leaving the -100 / +100 extremes", "Long/Short", NYSE_AD, BR,
        "[1 unstated] exit = the opposite signal. p.level = 150 is the book's other level. The authors found the +/-100 crossing unprofitable.",
        &["F|19-day and 39-day exponential averages of advances minus declines, subtracted (PDF p.155)", "E|buy on leaving the -100 extreme (PDF p.155)", "X|reverse on leaving the +100 extreme"]),
    ("kdta_summation", "McClellan summation index direction, long side", "Long", NYSE_AD, BR,
        "The summation index rises exactly when the oscillator is above zero. Colby's average holding of 172 days is not reproduced by the daily turn.",
        &["E|buy when the summation index turns up (PDF p.156)", "X|sell when it turns down (PDF p.156)"]),
    ("kdta_zweig_reversal", "Zweig 10-day breadth ratio direction reversal", "Long", NYSE_AD, BR,
        "Long side, as for Zweig's levels on the same page.",
        &["E|the 10-day average of advances / (advances + declines) turns up (PDF p.161)", "X|it turns down"]),
    ("kdta_ad21", "2:1 advance / decline day is contrary for a week", "Long/Short", NYSE_AD, BR,
        "A week = 5 trading days; a newer signal restarts the week. p.ratio = 3 is the book's other ratio.",
        &["E|sell short after a day with advances at least 2 x declines, buy after declines at least 2 x advances (PDF p.169)", "X|after the next week (PDF p.169)"]),
    ("kdta_pullback200", "New 10-day low above the 200-day average, new 10-day high below it", "Long/Short", &[], BR,
        "[1 unstated] exit = the opposite 10-day extreme on the close.",
        &["E|above the 200-day average buy a new 10-day low of closes; below it short a new 10-day high (PDF p.170)", "X|a long leaves on a new 10-day high, a short on a new 10-day low"]),
    ("kdta_ndr_nhnl", "New highs minus new lows / issues, 5-day average below -13.8%", "Long", KDTA_HL, BR,
        "[1 unstated] exit = the average back above zero. Issues = advances + declines + unchanged.",
        &["E|buy when the five-day smoothed (new highs - new lows) / issues falls below -13.8% (PDF p.166)", "X|the average rises above zero"]),
    ("kdta_hl_logic", "High low logic index (Fosback)", "Long", KDTA_HL, BR,
        "[Adaptation] computed from daily new highs and lows; 10 weeks = 50 days. Held from the low signal to the high signal (the book prints horizons of 1 to 12 months, not an exit).",
        &["F|the lesser of new highs and new lows divided by total issues (PDF p.167)", "E|buy below 0.002 raw, or below 0.005 on the 10-week average (p.smooth = 1)", "X|sell above 0.020 raw, 0.058 smoothed (PDF p.167)"]),
    ("kdta_yield_ratio", "Yield curve steepness: 10-year yield / 3-month bill", "Long", KDTA_YC, "Ch 10 · Flow of funds",
        "[2 unstated] between 102.3 and 149.7 the previous state is held; the long bond is the 10-year. Read once a month, from the last day of the month before. Printed: +12.7% a year above 149.7, -8.4% at 102.3 and below.",
        &["F|steepness = 100 x 10-year yield / 3-month yield, monthly (Figure 10.10, PDF p.205)", "E|long while the ratio is above 149.7", "X|out at 102.3 and below"]),
    ("kdta_climax", "Weekly buying / selling climax, held four months", "Long/Short", &[], "Ch 7 · Sentiment",
        "Four months = 84 trading days; a newer climax restarts them. 52 weeks = the 52 weeks before the signal week.",
        &["E|sell short when a new 52-week high closes below the previous week's close (PDF p.123)", "E|buy when a new 52-week low closes above the previous week's close", "X|after four months"]),
    ("kdta_above30w", "Percent of stocks above their 30-week average: below 30 buy, above 70 sell", "Long", &[KDTA_ABOVE], BR, STOCK_NOTE,
        &["F|share of S&P 500 stocks above their 150-day (30-week) average (PDF p.167-168)", "E|buy below 30%", "X|sell above 70%"]),
    ("kdta_bullish_pct", "Bullish percent index (point and figure): below 30 buy, above 70 sell", "Long", &[KDTA_PF], BR, STOCK_NOTE,
        &["F|share of S&P 500 stocks whose last point-and-figure double top / bottom signal is a buy; 1% box, 3-box reversal on closes (PDF p.168-169)", "E|buy below 30%", "X|sell above 70%",
          "F|p.rev = 1 (option, second book: Dorsey, Point and Figure Charting p.204-224): chart the percentage itself with 2-point boxes and 3-box reversal; buy when it reverses up from below 30, sell when it reverses down from above 70. Both books' member universe differs from ours (S&P 500 stocks held, not the NYSE)."]),
    ("kdta_90day", "90% downside day, then a 90% upside day or two 80% days", "Long", &[KDTA_90], BR,
        "[2 unstated] no time limit between the two days; held to the next 90% downside day. Volume and points are from the S&P 500 stocks held (delisted price files missing in part, split-adjusted points), not the whole NYSE.",
        &["F|a 90% day has both volume and points on one side at 90% or more of the total (PDF p.164)", "E|after a 90% downside day buy a 90% upside day, or two upside days of 80% back to back (PDF p.165)", "X|the next 90% downside day"]),
    ("kdta_pcr_ratio", "Equity put/call volume: 10-day average against 126-day (Tower)", "Long", &["CBOE_EQ_PCR"], "Ch 7 · Sentiment",
        "[3 unstated] extreme = ratio of 1.10 or more; out when it is back to 1.00 or less; long side only. CBOE equity ratio from October 2003.",
        &["F|10-day average of the put/call volume ratio / its 126-day average (PDF p.115)", "E|contrary: buy a high ratio (PDF p.115)", "X|the ratio back at its average"]),
    ("kdta_kaeppel", "Kaeppel option sentiment (PCVXO): put/call and VXO", "Long", KDTA_PCVXO, "Ch 7 · Sentiment",
        "[1 unstated] long only; p.short = 1 also sells short on the sell signal. Levels from Kaeppel, Active Trader, August 2004, the article the book cites. VXO held to 23 September 2021: flat after that.",
        &["F|PCVXO = 100 x the average of (10-day / 65-day average) of the equity put/call ratio and of the VXO (PDF p.118)", "E|buy when PCVXO falls below 110 after rising to 110 or above", "X|sell when it rises above 90 after falling to 90 or below"]),
    ("kdta_cot_bond", "Treasury bond: long while large speculators are net long", "Long", KDTA_COT, "Ch 7 · Sentiment",
        "COT report used from its release date. Printed: +13.8% a year while net long, -3.3% otherwise (August 1992 - December 2004).",
        &["E|long while large speculators are net long (PDF p.140)", "X|out when they are not"]),
    ("kdta_three_steps", "Three steps and a stumble / two tumbles and a jump (discount rate)", "Long", KDTA_DISC, "Ch 10 · Flow of funds",
        "The book names the fed funds target, margin and reserve requirements; using the discount rate instead (Gould's original rule) is our choice. Exit = the opposite signal.",
        &["E|buy after two falls of the rate in a row (PDF p.201, Fosback)", "X|out after three rises in a row (PDF p.201, Gould)"]),
    ("kdta_dow_theory", "Dow Theory: both averages close beyond their last secondary reaction", "Long", KDTA_DOW, "Ch 6 · Dow Theory",
        "[4 labelled choices] a secondary reaction retraces 33% or more of the move since the one before and lasts 15 trading days or more; its low (high) is fixed once a third of it is recovered; the 66% the book mentions is not a ceiling; long only. $DJI and $DJT to 4 September 2020: flat after that. Read this way the trend changes rarely (the Industrials stay bearish from 1930 to 1945). Unlike stdow_primary, which uses 3% swings.",
        &["F|\"usually lasting from three weeks to as many months\", retracing \"from 33 percent to 66 percent of the primary price change\" (Rhea, PDF p.98-99)", "E|long once both averages have closed above their last secondary rally high (PDF p.100-101)", "X|out once both have closed below their last secondary reaction low"]),
    ("kdta_m2", "M2 above its 12-month average", "Long", KDTA_M2, "Ch 10 · Flow of funds",
        "Each month's first published figure, from the session after its release date (the hour of publication is not held), against the 12-month average in the same release.",
        &["E|long while M2 is above its 12-month moving average (PDF p.194)", "X|out when it is below"]),
    ("kdta_bank_loans", "Bank loan growth: below 5.5% a year in, above 13% out", "Long", KDTA_LOANS, "Ch 10 · Flow of funds",
        "Loans and leases in bank credit, first published figure against the year-earlier figure of the same release, from the session after the release date (hour not held; releases before the first bar were all usable by then and only set the starting state). Between the two levels the state is held.",
        &["E|long when loans grow 5.5% a year or less (PDF p.195)", "X|out when they grow more than 13%"]),
    ("kdta_misery", "American Misery Index: buy a 0.3 point fall, sell a 3.2 point rise", "Long", KDTA_MISERY, "Ch 10 · Flow of funds",
        "[2 unstated] the fall is measured from the highest reading since the sale, the rise from the lowest since the purchase; the interest rate is the 3-month bill. Read once a month from released figures, each from the session after its release date (hour not held; releases before the first bar were all usable by then and only set the starting state).",
        &["F|index = inflation + unemployment + interest rate (PDF p.196)", "E|buy when the index falls 0.3 points", "X|sell when it rises 3.2 points"]),
    ("kdta_zweig_fed", "Zweig Fed indicator on the federal funds target: +2 buy, -3 sell", "Long", KDTA_TARGET, "Ch 10 · Flow of funds",
        "Federal funds target from September 1982 (not announced before 1994). Unlike mzwws_fed_indicator, which uses the discount rate and reserve requirements.",
        &["F|each hike: -1 for six months, plus points wiped. A first cut (after a hike, or after two years): +2, minus points wiped, one point gone after six months and one after a year; each further cut +1 for six months (PDF p.200)", "E|buy at +2 or more", "X|sell at -3 or less"]),
];

fn close_trade(x: &Ctx, dir: f64, e: usize, i: usize, open: bool, why: &str) -> Trade {
    let mut t = new_trade(dir, e, x.c[e], "close");
    t.exit_i = i; t.exit_px = x.c[i]; t.signal_i = i; t.reason = if open { "open" } else { why }.into(); t.open = open;
    t
}

/// Calendar windows: one position, entered when `enter(i)` and left when `leave(i)`, both at the close.
fn window_trades(x: &Ctx, from: usize, to: usize, dir: f64, why: &str, enter: impl Fn(usize) -> bool, leave: impl Fn(usize) -> bool) -> Vec<Trade> {
    let (mut out, mut cur) = (vec![], None);
    for i in from..=to {
        match cur {
            Some(e) if leave(i) => { out.push(close_trade(x, dir, e, i, false, why)); cur = None; }
            None if i < to && enter(i) => cur = Some(i),
            _ => {}
        }
    }
    if let Some(e) = cur { out.push(close_trade(x, dir, e, to, true, why)); }
    out
}

/// Day number of US Thanksgiving (fourth Thursday of November).
fn thanksgiving(year: &str) -> i64 {
    let first = dnum(&format!("{year}-11-01"));
    first + (3 - (first + 3).rem_euclid(7)).rem_euclid(7) + 21
}

/// Some(true) = long, Some(false) = out, None = the year is not named. Years start on 1 October.
fn decennial(date: &str) -> Option<bool> {
    let y: i32 = date[0..4].parse().ok()?;
    match (y + (date[5..7] >= *"10") as i32) % 10 { 5 | 8 | 9 => Some(true), 3 | 7 | 0 => Some(false), _ => None }
}

/// Simple average of the last n values (NaN until n finite values).
fn avg(v: &[f64], n: usize) -> Vec<f64> {
    (0..v.len()).map(|i| if i + 1 < n { f64::NAN } else { v[i + 1 - n..=i].iter().sum::<f64>() / n as f64 }).collect()
}

/// Walk a standing state: `f(k, state)` gives the state at the close of row k.
/// Dorsey p.204-224: the Bullish Percent's own P&F chart (2-point box, 3-box reversal); long after a turn up from below 30.
fn bp_column_states(v: &[f64]) -> Vec<i8> {
    let (mut s, mut up, mut ext) = (0i8, true, v.first().map_or(0.0, |a| (a / 2.0).floor()));
    v.iter().map(|a| {
        let (rise, fall) = ((a / 2.0).floor(), (a / 2.0).ceil());
        if up {
            ext = ext.max(rise);
            if fall <= ext - 3.0 {
                if ext * 2.0 > 70.0 { s = 0; }
                (up, ext) = (false, fall);
            }
        } else {
            ext = ext.min(fall);
            if rise >= ext + 3.0 {
                if ext * 2.0 < 30.0 { s = 1; }
                (up, ext) = (true, rise);
            }
        }
        s
    }).collect()
}

fn states(n: usize, mut f: impl FnMut(usize, i8) -> i8) -> Vec<i8> {
    let mut s = 0;
    (0..n).map(|k| { if k > 0 { s = f(k, s); } s }).collect()
}

/// Zweig's points at each row, from the changes of the target rate (`d` = the rows' ISO dates).
fn fed_points(d: &[&String], rate: &[f64]) -> Vec<i32> {
    // the same day of the month, `m` months later (string compare, so a day past the month's end still works)
    let later = |a: &str, m: i32| {
        let t = a[0..4].parse::<i32>().unwrap_or(0) * 12 + a[5..7].parse::<i32>().unwrap_or(1) - 1 + m;
        format!("{:04}-{:02}{}", t / 12, t % 12 + 1, &a[7..])
    };
    let (mut live, mut last) = (Vec::<(i32, String)>::new(), None::<(bool, String)>);
    (0..rate.len()).map(|k| {
        let now = d[k].as_str();
        live.retain(|p| now < p.1.as_str());
        if k > 0 && rate[k] != rate[k - 1] {
            let cut = rate[k] < rate[k - 1];
            live.retain(|p| (p.0 > 0) == cut);
            let initial = last.as_ref().is_none_or(|(was_cut, at)| !was_cut || now >= later(at, 24).as_str());
            live.push((if cut { 1 } else { -1 }, later(now, 6)));
            if cut && initial { live.push((1, later(now, 12))); }
            last = Some((cut, now.to_string()));
        }
        live.iter().map(|p| p.0).sum()
    }).collect()
}

/// Primary direction of one average per close: +1 / -1, 0 until the first secondary reaction has been answered.
fn dow_dirs(c: &[f64]) -> Vec<i8> {
    if c.is_empty() { return vec![]; }
    // `base`: where the current primary leg began; `ext`: its furthest close (at `ei`); `ct`: furthest close against it since (at `ci`)
    let (mut d, mut base, mut ext, mut ei, mut ct, mut ci) = (1.0f64, c[0], c[0], 0, c[0], 0);
    let (mut react, mut known) = (None::<f64>, false);
    let mut out = vec![0i8; c.len()];
    for i in 1..c.len() {
        let p = c[i];
        if react.is_some_and(|r| d * (p - r) < 0.0) {
            (d, base, ext, ei, ct, ci, react, known) = (-d, ext, p, i, p, i, None, true);
        } else if d * (p - ext) > 0.0 {
            if let Some(r) = react { base = r; known = true; }
            (ext, ei, ct, ci) = (p, i, p, i);
        } else {
            if d * (p - ct) < 0.0 { ct = p; ci = i; }
            let size = d * (ext - ct);
            if size > 0.0 && size >= d * (ext - base) / 3.0 && ci - ei >= 15 && d * (p - ct) >= size / 3.0 { react = Some(ct); }
        }
        if known { out[i] = d as i8; }
    }
    out
}

/// Standing target of the breadth cards over `past` history rows plus the bars (R4 #926 / #933).
fn r1038_target(id: &str, x: &Ctx, g: &dyn Fn(&str) -> f64) -> Option<(usize, Vec<i8>)> {
    if id == "kdta_climax" {
        let w = Weeks::new(x);
        let mut tgt = vec![0i8; x.c.len()];
        let (mut s, mut left) = (0i8, 0);
        for i in 0..x.c.len() {
            if left > 0 { left -= 1; if left == 0 { s = 0; } }
            let k = w.k[i];
            if w.end[i] && k >= 52 {
                let hi = w.wh[k] > w.wh[k - 52..k].iter().copied().fold(f64::MIN, f64::max);
                let lo = w.wl[k] < w.wl[k - 52..k].iter().copied().fold(f64::MAX, f64::min);
                if hi && w.wc[k] < w.wc[k - 1] { s = -1; left = 84; } else if lo && w.wc[k] > w.wc[k - 1] { s = 1; left = 84; }
            }
            tgt[i] = s;
        }
        return Some((0, tgt));
    }
    if id == "kdta_pullback200" {
        let c = &x.c;
        let m = avg(c, 200);
        let new = |i: usize, low: bool| i >= 10 && c[i - 10..i].iter().all(|&v| if low { c[i] < v } else { c[i] > v });
        return Some((0, states(c.len(), |i, s| match s {
            1 if new(i, false) => 0,
            -1 if new(i, true) => 0,
            0 if dm_gt(c[i], m[i], c[i]) && new(i, true) => 1,
            0 if dm_gt(m[i], c[i], c[i]) && new(i, false) => -1,
            s => s,
        })));
    }
    let series: &[&str] = match id { "kdta_ndr_nhnl" | "kdta_hl_logic" => KDTA_HL, "kdta_yield_ratio" => KDTA_YC, "kdta_above30w" => &[KDTA_ABOVE], "kdta_bullish_pct" => &[KDTA_PF], "kdta_90day" => &[KDTA_90], "kdta_pcr_ratio" => &["CBOE_EQ_PCR"], "kdta_cot_bond" => KDTA_COT, "kdta_m2" => KDTA_M2, "kdta_bank_loans" => KDTA_LOANS, "kdta_misery" => KDTA_MISERY, "kdta_zweig_fed" => KDTA_TARGET, "kdta_dow_theory" => KDTA_DOW, "kdta_kaeppel" => KDTA_PCVXO, "kdta_three_steps" => KDTA_DISC, _ => NYSE_AD };
    let (past, mut v) = super::history(x, series)?;
    // R4 #1155 (4): the hour of publication is not held, so these three read a release from the next session on
    // history rows need no shift: each is a release dated before the first bar, so it is usable by that bar, and history only sets the standing state (never enters)
    if matches!(id, "kdta_m2" | "kdta_bank_loans" | "kdta_misery") {
        for (c, name) in v.iter_mut().zip(series) {
            if let Some(m) = super::full_series(name) { c[past..].copy_from_slice(&crate::release::column_after(x.r.iter().map(|r| r.date.as_str()), m)); }
        }
    }
    let total = past + x.c.len();
    // R4 #933: the rule runs over the series' own rows; a blank day keeps the state. The A/D line card also needs the price rows.
    let at: Vec<usize> = (0..total).filter(|&k| id == "kdta_ad_sma30" || v.iter().all(|c| c[k].is_finite())).collect();
    for c in &mut v { *c = at.iter().map(|&k| c[k]).collect(); }
    let n = at.len();
    let own = match id {
        "kdta_ad_sma30" => {
            let mut sum = 0.;
            let line: Vec<f64> = (0..n).map(|k| { let d = v[0][k] - v[1][k]; if d.is_finite() { sum += d; } sum }).collect();
            // the index has no rows before the first bar
            let (lm, pm) = (avg(&line, 30), avg(&x.c, 30));
            states(n, |k, s| {
                if k < past { return 0; }
                let i = k - past;
                // R4 #928: sides within 1e-9 are equal
                if dm_gt(x.c[i], pm[i], x.c[i]) && dm_gt(line[k], lm[k], lm[k]) { 1 } else if dm_gt(pm[i], x.c[i], x.c[i]) && dm_gt(lm[k], line[k], lm[k]) { -1 } else { s }
            })
        }
        "kdta_mcclellan" | "kdta_summation" => {
            let net: Vec<f64> = (0..n).map(|k| v[0][k] - v[1][k]).collect();
            let (a, b) = (ema(&net, 19), ema(&net, 39));
            let o: Vec<f64> = (0..n).map(|k| a[k] - b[k]).collect();
            if id == "kdta_summation" { states(n, |k, s| if dm_gt(a[k], b[k], b[k]) { 1 } else if dm_gt(b[k], a[k], b[k]) { 0 } else { s }) } else {
                let l = g("level");
                states(n, |k, s| if o[k - 1] <= -l && o[k] > -l { 1 } else if o[k - 1] >= l && o[k] < l { -1 } else { s })
            }
        }
        "kdta_zweig_reversal" => {
            let r: Vec<f64> = (0..n).map(|k| v[0][k] / (v[0][k] + v[1][k])).collect();
            let m = avg(&r, 10);
            states(n, |k, s| if dm_gt(m[k], m[k - 1], m[k]) { 1 } else if dm_gt(m[k - 1], m[k], m[k]) { 0 } else { s })
        }
        "kdta_ad21" => {
            let (ratio, mut left) = (g("ratio"), 0);
            states(n, |k, s| {
                let (a, d) = (v[0][k], v[1][k]);
                if a >= ratio * d { left = 5; -1 } else if d >= ratio * a { left = 5; 1 }
                else if left > 1 { left -= 1; s } else { 0 }
            })
        }
        "kdta_ndr_nhnl" => {
            let r: Vec<f64> = (0..n).map(|k| (v[0][k] - v[1][k]) / (v[2][k] + v[3][k] + v[4][k])).collect();
            let m = avg(&r, 5);
            states(n, |k, s| if m[k] < -0.138 { 1 } else if m[k] > 0. { 0 } else { s })
        }
        "kdta_hl_logic" => {
            let r: Vec<f64> = (0..n).map(|k| v[0][k].min(v[1][k]) / (v[2][k] + v[3][k] + v[4][k])).collect();
            let smooth = g("smooth") >= 0.5;
            let m = if smooth { avg(&r, 50) } else { r };
            let (lo, hi) = if smooth { (0.005, 0.058) } else { (0.002, 0.020) };
            states(n, |k, s| if m[k] < lo { 1 } else if m[k] > hi { 0 } else { s })
        }
        "kdta_yield_ratio" => {
            let all = super::history_dates(x, series[0]);
            let d: Vec<&String> = at.iter().map(|&k| &all[k]).collect();
            states(n, |k, s| {
                if d[k][0..7] == d[k - 1][0..7] { return s; }
                let (long, short) = (v[0][k - 1], v[1][k - 1]);
                // a bill at or below zero is the steepest curve, not a negative ratio
                let r = if short <= 0.0 && long > 0.0 { f64::INFINITY } else { 100.0 * long / short };
                if r > 149.7 { 1 } else if r <= 102.3 { 0 } else { s }
            })
        }
        "kdta_bullish_pct" if g("rev") > 0.5 => bp_column_states(&v[0]),
        "kdta_above30w" | "kdta_bullish_pct" => states(n, |k, s| if v[0][k] < 30.0 { 1 } else if v[0][k] > 70.0 { 0 } else { s }),
        "kdta_90day" => {
            let mut armed = false;
            states(n, |k, s| {
                let d = v[0][k];
                if d == -1.0 { armed = true; 0 }
                else if armed && (d == 1.0 || (d >= 0.8 && v[0][k - 1] >= 0.8)) { armed = false; 1 }
                else { s }
            })
        }
        "kdta_pcr_ratio" => {
            let (short, long, hi) = (avg(&v[0], 10), avg(&v[0], 126), g("hi"));
            states(n, |k, s| { let r = short[k] / long[k]; if r >= hi { 1 } else if dm_ge(1.0, r, 1.0) { 0 } else { s } })
        }
        "kdta_kaeppel" => {
            let rel = |v: &[f64]| avg(v, 10).into_iter().zip(avg(v, 65)).map(|(a, b)| a / b).collect::<Vec<_>>();
            let p: Vec<f64> = rel(&v[0]).into_iter().zip(rel(&v[1])).map(|(a, b)| 50.0 * (a + b)).collect();
            let out = if g("short") >= 0.5 { -1 } else { 0 };
            states(n, |k, s| if p[k - 1] >= 110.0 && p[k] < 110.0 { 1 } else if p[k - 1] <= 90.0 && p[k] > 90.0 { out } else { s })
        }
        "kdta_dow_theory" => {
            let (a, b) = (dow_dirs(&v[0]), dow_dirs(&v[1]));
            states(n, |k, s| if a[k] == 1 && b[k] == 1 { 1 } else if a[k] == -1 && b[k] == -1 { 0 } else { s })
        }
        "kdta_m2" => (0..n).map(|k| dm_gt(v[0][k], v[1][k], v[1][k]) as i8).collect(),
        "kdta_bank_loans" => states(n, |k, s| { let g = v[0][k] / v[1][k] - 1.0; if g > 0.13 { 0 } else if g <= 0.055 { 1 } else { s } }),
        "kdta_misery" => {
            let all = super::history_dates(x, series[0]);
            let d: Vec<&String> = at.iter().map(|&k| &all[k]).collect();
            let index: Vec<f64> = (0..n).map(|k| v[0][k] + v[1][k] + v[2][k]).collect();
            // `turn`: highest reading since the sale while out, lowest since the purchase while long
            let mut turn = index.first().copied().unwrap_or(0.0);
            states(n, |k, s| {
                if d[k][0..7] == d[k - 1][0..7] { return s; }
                let m = index[k - 1];
                turn = if s == 1 { turn.min(m) } else { turn.max(m) };
                // a hair of slack: these are sums of one-decimal figures
                if s == 0 && m <= turn - 0.3 + 1e-9 { turn = m; 1 } else if s == 1 && m >= turn + 3.2 - 1e-9 { turn = m; 0 } else { s }
            })
        }
        "kdta_zweig_fed" => {
            let all = super::history_dates(x, series[0]);
            let p = fed_points(&at.iter().map(|&k| &all[k]).collect::<Vec<_>>(), &v[0]);
            states(n, |k, s| if p[k] >= 2 { 1 } else if p[k] <= -3 { 0 } else { s })
        }
        "kdta_cot_bond" => (0..n).map(|k| (v[0][k] > v[1][k]) as i8).collect(),
        "kdta_three_steps" => {
            let (mut up, mut down) = (0, 0);
            states(n, |k, s| {
                if v[0][k] > v[0][k - 1] { up += 1; down = 0; } else if v[0][k] < v[0][k - 1] { down += 1; up = 0; } else { return s; }
                if up >= 3 { 0 } else if down >= 2 { 1 } else { s }
            })
        }
        _ => return None,
    };
    let (mut tgt, mut j) = (vec![0; total], 0);
    for k in 0..total {
        if j < n && at[j] == k { j += 1; }
        if j > 0 { tgt[k] = own[j - 1]; }
    }
    // the VXO (September 2021) and the Dow averages (September 2020) stop: no position is carried on after them
    if id == "kdta_kaeppel" || id == "kdta_dow_theory" { if let Some(&last) = at.last() { tgt[last + 1..].fill(0); } }
    Some((past, tgt))
}

fn r1038_trades(id: &str, x: &Ctx, from: usize, to: usize, g: &dyn Fn(&str) -> f64) -> Vec<Trade> {
    let day = |i: usize| dnum(&x.r[i].date);
    let week = |i: usize| (day(i) + 3).div_euclid(7);
    match id {
        "kdta_decennial" => drive(x, from, to, |i, _, _| decennial(&x.r[i].date).map(|long| (long as i8, "decennial year".into()))),
        "kdta_thanksgiving" => {
            let days = |i: usize| thanksgiving(&x.r[i].date[0..4]) - day(i);
            window_trades(x, from, to, 1.0, "Thanksgiving", |i| (2..=14).contains(&days(i)), |i| days(i) <= 1)
        }
        "kdta_mon_fri" => {
            let last = |i: usize| i + 1 < x.r.len() && week(i + 1) != week(i);
            window_trades(x, from, to, 1.0, "end of week", |i| i > 0 && week(i - 1) != week(i) && !last(i), last)
        }
        "kdta_oj_june" => {
            let inside = |i: usize| (&x.r[i].date[5..] >= "06-04") && (&x.r[i].date[5..] < "07-01");
            window_trades(x, from, to, -1.0, "July 1", |i| first_on_after(x, i, 6, 4) && inside(i), |i| !inside(i))
        }
        _ => {
            let Some((past, tgt)) = r1038_target(id, x, g) else { return vec![] };
            let t = super::past_targets(tgt, past, from);
            drive(x, from, to, |i, _, _| Some((t[i], "rule state".into())))
        }
    }
}

// ------------------------------------------------------------------ helpers

/// EMA with alpha = 2/(n+1), seeded with the first finite value; NaN inputs keep the previous value (output NaN).
fn ema(v: &[f64], n: usize) -> Vec<f64> {
    let a = 2.0 / (n as f64 + 1.0);
    let mut prev = f64::NAN;
    v.iter().map(|&x| {
        if !x.is_finite() { return f64::NAN; }
        prev = if prev.is_nan() { x } else { prev + a * (x - prev) };
        prev
    }).collect()
}

/// Bottom failure swing on an oscillator: a low below `level`, a rebound, a higher low, then a cross above the rebound
/// peak (true on that bar). A swing turns after `turn` points.
fn failure_swings(r: &[f64], turn: f64, level: f64) -> Vec<bool> {
    let mut out = vec![false; r.len()];
    let (mut phase, mut low, mut peak) = (0u8, 0.0, 0.0);
    for (i, &v) in r.iter().enumerate() {
        if !v.is_finite() { continue; }
        if phase > 0 && v >= 100.0 - level && !(phase == 3 && v > peak) { phase = 0; } // R4 #1042: the other zone before the breakout ends the setup
        if phase > 0 && v < low { phase = 1; low = v; continue; }
        match phase {
            0 => if v < level { phase = 1; low = v; },
            1 => if v >= low + turn { phase = 2; peak = v; },
            2 => if v > peak { peak = v; } else if v <= peak - turn { phase = 3; },
            _ => if v > peak { out[i] = true; phase = 0; },
        }
    }
    out
}

fn new_trade(dir: f64, i: usize, px: f64, kind: &'static str) -> Trade {
    Trade { dir, legs: vec![Leg { i, px, w: 1.0 }], exit_i: i, exit_px: px, reason: String::new(), entry_kind: kind, signal_i: i, open: false, exits: vec![] }
}

fn finish(out: &mut Vec<Trade>, cur: Option<Trade>, x: &Ctx, to: usize) {
    if let Some(mut t) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
}

/// Close-to-close position driver: `f(i, dir, entry_i)` returns Some((new_dir, reason)) to change the position at
/// bar i's close (exit and, if new_dir != 0, enter the new direction at the same close).
/// Side of the a / b ratio against its n-period EMA at each period's last common date (month, or Monday week), from the
/// n-th period on; the unfinished last period is left out.
fn ratio_side(a: &std::collections::BTreeMap<String, f64>, b: &std::collections::BTreeMap<String, f64>, n: usize, weekly: bool) -> std::collections::BTreeMap<String, bool> {
    let key = |d: &str| if weekly { (crate::day_number(d) + 3).div_euclid(7).to_string() } else { d[..7].to_string() };
    let days: Vec<(&String, f64)> = a.iter().filter_map(|(d, v)| b.get(d).map(|w| (d, v / w))).collect();
    let (mut out, mut e, mut seen) = (std::collections::BTreeMap::new(), f64::NAN, 0);
    for w in days.windows(2) {
        let (d, v) = w[0];
        if key(d) == key(w[1].0) { continue; }
        e = if seen == 0 { v } else { e + 2. / (n + 1) as f64 * (v - e) };
        seen += 1;
        if seen >= n { out.insert(d.clone(), v > e); }
    }
    out
}

/// R4 #1036: +1 on the bar a breadth reading crosses to the buy side, -1 to the sell side, else 0.
/// `c` is advances, declines[, unchanged] or the Arms Index.
fn breadth_events(base: &str, c: &[Vec<f64>], g: &dyn Fn(&str) -> f64) -> Vec<i8> {
    let n = c[0].len();
    let per_issue = |i: usize, v: f64| { let t = c[0][i] + c[1][i] + c[2][i]; if t > 0.0 { v / t } else { f64::NAN } };
    let (v, level): (Vec<f64>, Vec<f64>) = match base {
        "kdta_hughes" => (sma(&(0..n).map(|i| per_issue(i, c[0][i] - c[1][i])).collect::<Vec<_>>(), g("ma") as usize), vec![0.0; n]),
        "kdta_haurlan_zero" => (ema(&(0..n).map(|i| c[0][i] - c[1][i]).collect::<Vec<_>>(), g("ema") as usize), vec![0.0; n]),
        "kdta_arms11" => (sma(&c[0], g("ma") as usize), vec![g("level"); n]),
        _ => {
            let abi: Vec<f64> = (0..n).map(|i| per_issue(i, (c[0][i] - c[1][i]).abs())).collect();
            let e = ema(&abi, g("ema") as usize);
            let k = 1.0 + g("pct") / 100.0;
            (abi, (0..n).map(|i| if i > 0 { e[i - 1] * k } else { f64::NAN }).collect())
        }
    };
    // low Arms readings are the bullish ones
    let flip = base == "kdta_arms11" && g("flip") < 0.5;
    (0..n).map(|i| {
        if i == 0 || !(v[i].is_finite() && v[i - 1].is_finite() && level[i].is_finite() && level[i - 1].is_finite()) { return 0; }
        let up = v[i] > level[i] && v[i - 1] <= level[i - 1];
        let down = v[i] < level[i] && v[i - 1] >= level[i - 1];
        let e = if up { 1 } else if down { -1 } else { 0 };
        if flip { -e } else { e }
    }).collect()
}

fn drive(x: &Ctx, from: usize, to: usize, mut f: impl FnMut(usize, i8, usize) -> Option<(i8, String)>) -> Vec<Trade> {
    let mut out = vec![];
    let mut cur: Option<Trade> = None;
    for i in from..=to {
        let (d, e) = cur.as_ref().map_or((0i8, 0usize), |t| (t.dir as i8, t.legs[0].i));
        let Some((nd, why)) = f(i, d, e) else { continue };
        if nd == d { continue; }
        if let Some(mut t) = cur.take() { t.exit_i = i; t.exit_px = x.c[i]; t.signal_i = i; t.reason = why.clone(); out.push(t); }
        if nd != 0 && i < to { let mut t = new_trade(nd as f64, i, x.c[i], "close"); t.reason = why; cur = Some(t); }
    }
    finish(&mut out, cur, x, to);
    out
}

/// Buy on the close of a signal day and hold `hold` bars; `extend` = every signal while long restarts the count.
fn hold_bars(x: &Ctx, from: usize, to: usize, sig: &[bool], hold: usize, extend: bool, why: &str) -> Vec<Trade> {
    let mut end = 0usize;
    drive(x, from, to, |i, d, _| {
        if d == 1 {
            if extend && sig[i] { end = i + hold; }
            if i >= end { return Some((0, format!("held {hold} bars"))); }
            None
        } else if sig[i] { end = i + hold; Some((1, why.to_string())) } else { None }
    })
}

fn dnum(d: &str) -> i64 {
    let (y, m, dd): (i64, i64, i64) = (d[0..4].parse().unwrap_or(0), d[5..7].parse().unwrap_or(0), d[8..10].parse().unwrap_or(0));
    let y2 = if m <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + dd - 1;
    era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
}

/// Weekly bars (Monday-Sunday calendar weeks): for each bar, its week number k and, at the last bar of a week, the
/// week's high/low/close. hh(k, n) / ll(k, n) = highest high / lowest low of the n weeks before week k.
struct Weeks { k: Vec<usize>, end: Vec<bool>, wh: Vec<f64>, wl: Vec<f64>, wc: Vec<f64> }
impl Weeks {
    fn new(x: &Ctx) -> Weeks {
        let n = x.c.len();
        let wid: Vec<i64> = x.r.iter().map(|r| (dnum(&r.date) + 3).div_euclid(7)).collect();
        let (mut k, mut end, mut wh, mut wl, mut wc) = (vec![0; n], vec![false; n], vec![], vec![], vec![]);
        let mut cur = 0usize;
        for i in 0..n {
            if i > 0 && wid[i] != wid[i - 1] { cur += 1; }
            k[i] = cur;
            if wh.len() <= cur { wh.push(x.h[i]); wl.push(x.l[i]); wc.push(x.c[i]); }
            else { wh[cur] = wh[cur].max(x.h[i]); wl[cur] = wl[cur].min(x.l[i]); wc[cur] = x.c[i]; }
            end[i] = i + 1 == n || wid[i + 1] != wid[i];
        }
        Weeks { k, end, wh, wl, wc }
    }
    fn hh(&self, k: usize, n: usize) -> Option<f64> { (k >= n && n > 0).then(|| self.wh[k - n..k].iter().cloned().fold(f64::MIN, f64::max)) }
    fn ll(&self, k: usize, n: usize) -> Option<f64> { (k >= n && n > 0).then(|| self.wl[k - n..k].iter().cloned().fold(f64::MAX, f64::min)) }
}

/// first bar on/after (month, day) in each year
fn first_on_after(x: &Ctx, i: usize, m: u32, d: u32) -> bool {
    fn md(s: &str) -> (u32, u32, &str) { (s[5..7].parse::<u32>().unwrap_or(0), s[8..10].parse::<u32>().unwrap_or(0), &s[0..4]) }
    let (mi, di, yi) = md(&x.r[i].date);
    if (mi, di) < (m, d) { return false; }
    if i == 0 { return true; }
    let (mp, dp, yp) = md(&x.r[i - 1].date);
    yp != yi || (mp, dp) < (m, d)
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let mut out = run_trades(id, x, from, to, p)?;
    crate::books::relabel::apply(&mut out, p, params(id), &[("VIX 10-day EMA", "VIX {ema}-day EMA"), ("2% protective stop", "{stop_pct}% protective stop")]);
    Some(out)
}

fn run_trades(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !id.starts_with("kdta_") { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(0.0, |d| d.def));
    let n = x.c.len();
    if n == 0 || to >= n || from > to { return Some(vec![]); }
    let nse = id.ends_with("_nse");
    let ad = || -> Option<(&[f64], &[f64])> { let s = if nse { NSE_AD } else { NYSE_AD }; Some((x.series(s[0])?, x.series(s[1])?)) };
    let trin = || x.series(if nse { NSE_TR[0] } else { NYSE_TR[0] });
    let base = id.trim_end_matches("_nse");
    let out = match base {
        "kdta_vix_ema" => {
            let Some((past, v)) = super::history(x, &["VIX.Close"]) else { return Some(vec![]) }; // R4 #933
            let e = ema(&v[0], g("ema") as usize);
            let seen: Vec<f64> = e[..past].iter().copied().filter(|a| a.is_finite()).collect();
            let mut standing = seen.len() > 1 && seen[seen.len() - 1] > seen[seen.len() - 2]; // R4 #926
            let mut last = seen.last().copied().unwrap_or(f64::NAN); // previous finite EMA value
            // walked from bar 0, so the state at `from` is the one of the bar before it (R4 #930)
            let mut out = drive(x, 0, to, |i, d, _| {
                let (prev, now) = (last, e[past + i]);
                if now.is_finite() { last = now; }
                if !(now.is_finite() && prev.is_finite()) { return None; }
                standing &= !(now < prev);
                if d == 0 && !standing && now > prev { Some((1, "VIX 10-day EMA up".into())) }
                else if d == 1 && now < prev { Some((0, "VIX 10-day EMA down".into())) } else { None }
            });
            out.retain(|t| t.legs[0].i >= from);
            out
        }
        "kdta_rsi_wrong_long" | "kdta_rsi_wrong_short" => {
            let r = rsi(&x.c, g("rsi") as usize);
            let (hi, lo, days) = (g("hi"), g("lo"), g("days") as usize);
            let long = base.ends_with("long");
            drive(x, from, to, |i, d, e| {
                if i == 0 || !(r[i].is_finite() && r[i - 1].is_finite()) { return None; }
                let up = r[i - 1] <= hi && r[i] > hi;
                let dn = r[i - 1] >= lo && r[i] < lo;
                if d == 0 {
                    if long && up { return Some((1, "RSI crosses above upper level".into())); }
                    if !long && dn { return Some((-1, "RSI crosses below lower level".into())); }
                    return None;
                }
                if (long && dn) || (!long && up) { return Some((0, "RSI crosses the opposite level".into())); }
                if i - e >= days { return Some((0, format!("{days} bars"))); }
                None
            })
        }
        "kdta_apple_sar" => {
            let w = Weeks::new(x);
            let (bn, sn) = (g("buy_weeks") as usize, g("sell_weeks") as usize);
            drive(x, from, to, |i, d, _| {
                if !w.end[i] { return None; }
                let k = w.k[i];
                let (Some(hh), Some(ll)) = (w.hh(k, bn), w.ll(k, sn)) else { return None };
                if d != 1 && w.wc[k] > hh { Some((1, "weekly close above the channel high".into())) }
                else if d != -1 && w.wc[k] < ll { Some((-1, "weekly close below the channel low".into())) } else { None }
            })
        }
        "kdta_apple_v2" => {
            let w = Weeks::new(x);
            let (bn, sn, sp) = (g("buy_weeks") as usize, g("sell_weeks") as usize, g("stop_pct") / 100.0);
            let mut out = vec![];
            let mut cur: Option<Trade> = None;
            for i in from..=to {
                if let Some(mut t) = cur.take() {
                    let stop = t.legs[0].px * (1.0 - sp);
                    if i > t.legs[0].i && x.l[i] <= stop {
                        t.exit_i = i; t.exit_px = x.o[i].min(stop); t.signal_i = i; t.reason = "2% protective stop".into(); out.push(t);
                    } else if w.end[i] && w.ll(w.k[i], sn).is_some_and(|ll| w.wc[w.k[i]] < ll) {
                        t.exit_i = i; t.exit_px = x.c[i]; t.signal_i = i; t.reason = "weekly close below the 20-week low".into(); out.push(t);
                    } else { cur = Some(t); }
                }
                if cur.is_none() && i < to && w.end[i] && w.hh(w.k[i], bn).is_some_and(|hh| w.wc[w.k[i]] > hh) {
                    let mut t = new_trade(1.0, i, x.c[i], "close"); t.reason = "weekly close above the 22-week high".into(); cur = Some(t);
                }
            }
            finish(&mut out, cur, x, to);
            out
        }
        "kdta_may_oct" => {
            let shorts = g("shorts") >= 0.5;
            drive(x, from, to, |i, d, _| {
                if first_on_after(x, i, 10, 1) && d != 1 { Some((1, "October 1".into())) }
                else if first_on_after(x, i, 5, 15) && d == 1 { Some((if shorts { -1 } else { 0 }, "May 15".into())) } else { None }
            })
        }
        "kdta_gold_djia" | "kdta_note_spx" => {
            let gold = id == "kdta_gold_djia";
            let t = x.r[0].ticker.as_str();
            let hard = if gold { t == "GLD" || t.ends_with("Norgate &GC)") } else { t.ends_with("Norgate &ZN)") };
            if !hard && !(t == "SPX" || t == "SPY" || (gold && t == "DJI")) { return Some(vec![]); }
            let raw = |m: &str| crate::books::rotation::RAW_CLOSE.get()?.get(m);
            let a = raw(if gold { "Gold (Norgate &GC)" } else { "10-Year T-Note (Norgate &ZN)" })?;
            let spx: std::collections::BTreeMap<String, f64>;
            let b = if gold { crate::books::full_series("DJ_INDUSTRIAL")? } else {
                spx = crate::books::rotation::PRELOADED.get()?.get("SPX")?.iter().map(|r| (r.date.clone(), r.close)).collect();
                &spx
            };
            let side = ratio_side(a, b, g("len") as usize, !gold);
            let above = if gold { "gold" } else { "the note" };
            drive(x, from, to, |i, _, _| {
                let (day, &up) = side.range(..=x.r[i].date.clone()).next_back()?;
                Some((i8::from(up == hard), format!("ratio of {above} to stocks {} its EMA at {day}", if up { "above" } else { "below" })))
            })
        }
        "kdta_macd_above0" => {
            let (a, b) = (ema(&x.c, 12), ema(&x.c, 26));
            let m: Vec<f64> = a.iter().zip(&b).map(|(a, b)| a - b).collect();
            let s = ema(&m, 9);
            let both = g("both") > 0.0;
            drive(x, from, to, |i, d, _| {
                if i < 35 { return None; }
                if both { return if d == 0 && m[i] > 0.0 && s[i] > 0.0 { Some((1, "both MACD lines above zero".into())) } else if d == 1 && m[i] < 0.0 && s[i] < 0.0 { Some((0, "both MACD lines below zero".into())) } else { None }; }
                if d == 0 && m[i] > 0.0 && m[i] > s[i] && m[i - 1] <= s[i - 1] { Some((1, "MACD crosses above its signal above zero".into())) }
                else if d == 1 && m[i] < 0.0 { Some((0, "MACD below zero".into())) } else { None }
            })
        }
        "kdta_roc14" => {
            let (len, t) = (g("roc") as usize, sma(&x.c, g("trend") as usize));
            drive(x, from, to, |i, d, _| {
                if i <= len { return None; }
                let (now, prev) = (x.c[i] - x.c[i - len], x.c[i - 1] - x.c[i - 1 - len]);
                if d == 0 && now > 0.0 && prev <= 0.0 && x.c[i] > t[i] { Some((1, "ROC crosses above zero".into())) }
                else if d == 1 && now < 0.0 { Some((0, "ROC below zero".into())) } else { None }
            })
        }
        "kdta_rsi_drop10" => {
            let (r, t) = (rsi(&x.c, 14), sma(&x.c, 200));
            let (drop, hold, tick) = (g("drop"), g("hold") as usize, x.market_tick());
            let mut out = vec![];
            let mut cur: Option<Trade> = None;
            let (mut peak, mut order): (f64, Option<f64>) = (0.0, None);
            for i in from..=to {
                if cur.is_none() {
                    if let Some(s) = order.filter(|&s| x.h[i] >= s) {
                        let mut t = new_trade(1.0, i, x.o[i].max(s), "stop"); t.signal_i = i - 1; cur = Some(t);
                        order = None; peak = 0.0;
                    }
                }
                if let Some(mut t) = cur.take() {
                    if i >= t.legs[0].i + hold { t.exit_i = i; t.exit_px = x.c[i]; t.signal_i = i; t.reason = "time exit".into(); out.push(t); }
                    else { cur = Some(t); }
                    continue;
                }
                if !r[i].is_finite() { continue; }
                if r[i] > 70.0 { peak = peak.max(r[i]); }
                if r[i] < 50.0 { peak = 0.0; }
                order = (peak > 0.0 && r[i] <= peak - drop && x.c[i] > t[i]).then(|| x.h[i] + x.dollars(i, tick));
            }
            finish(&mut out, cur, x, to);
            out
        }
        "kdta_force7" => {
            let v: Vec<f64> = x.r.iter().map(|r| r.volume.map_or(f64::NAN, |v| v as f64)).collect();
            let raw: Vec<f64> = (0..n).map(|i| if i == 0 { f64::NAN } else { (x.c[i] - x.c[i - 1]) * v[i] }).collect();
            let f = ema(&raw, 7);
            let look = g("look") as usize;
            let shorts = g("shorts") >= 0.5;
            let low = |a: &[f64]| a.iter().copied().fold(f64::MAX, f64::min);
            let high = |a: &[f64]| a.iter().copied().fold(f64::MIN, f64::max);
            let mut out = vec![];
            let mut cur: Option<Trade> = None;
            let mut stop = 0.0;
            let mut order: Option<(f64, f64, f64)> = None; // direction, entry stop, first protective stop
            for i in from..=to {
                if cur.is_none() {
                    if let Some((d, e, s)) = order.filter(|&(d, e, _)| if d > 0.0 { x.h[i] >= e } else { x.l[i] <= e }) {
                        let px = if d > 0.0 { x.o[i].max(e) } else { x.o[i].min(e) };
                        let mut t = new_trade(d, i, px, "stop"); t.signal_i = i - 1; cur = Some(t); stop = s;
                    }
                } else if let Some(mut t) = cur.take() {
                    let long = t.dir > 0.0;
                    stop = if long { f64::max(stop, x.l[i - 1]) } else { f64::min(stop, x.h[i - 1]) };
                    if if long { x.l[i] <= stop } else { x.h[i] >= stop } {
                        t.exit_i = i; t.exit_px = if long { x.o[i].min(stop) } else { x.o[i].max(stop) }; t.signal_i = i - 1;
                        t.reason = if long { "trailing day-low stop" } else { "trailing day-high stop" }.into(); out.push(t);
                    } else { cur = Some(t); }
                }
                order = None;
                if cur.is_some() || i < look { continue; }
                let (a, m) = (i + 1 - look, i + 1 - look / 2);
                if f[i] > 0.0 && f[i - 1] <= 0.0 && low(&x.l[m..=i]) < low(&x.l[a..m]) && low(&f[m..=i]) > low(&f[a..m]) { order = Some((1.0, x.h[i], x.l[i])); }
                if shorts && f[i] < 0.0 && f[i - 1] >= 0.0 && high(&x.h[m..=i]) > high(&x.h[a..m]) && high(&f[m..=i]) < high(&f[a..m]) { order = Some((-1.0, x.l[i], x.h[i])); }
            }
            finish(&mut out, cur, x, to);
            out
        }
        "kdta_mfi7" => {
            let len = g("days") as usize;
            let t = sma(&x.c, g("trend") as usize);
            let tp: Vec<f64> = (0..n).map(|i| (x.h[i] + x.l[i] + x.c[i]) / 3.0).collect();
            let mut m = vec![f64::NAN; n];
            for i in len..n {
                let (mut up, mut dn) = (0.0, 0.0);
                for k in i + 1 - len..=i {
                    let flow = tp[k] * x.r[k].volume.map_or(f64::NAN, |v| v as f64);
                    if tp[k] > tp[k - 1] { up += flow; } else if tp[k] < tp[k - 1] { dn += flow; }
                }
                if up + dn > 0.0 { m[i] = 100.0 * up / (up + dn); }
            }
            drive(x, from, to, |i, d, _| {
                if i == 0 || !(m[i].is_finite() && m[i - 1].is_finite()) { return None; }
                if d == 1 && m[i] > 80.0 && m[i - 1] <= 80.0 { return Some((0, "MFI above 80".into())); }
                if d == -1 && m[i] < 20.0 && m[i - 1] >= 20.0 { return Some((0, "MFI below 20".into())); }
                if d == 0 && m[i] > 20.0 && m[i - 1] <= 20.0 && x.c[i] > t[i] { return Some((1, "MFI back above 20".into())); }
                if d == 0 && m[i] < 80.0 && m[i - 1] >= 80.0 && x.c[i] < t[i] { return Some((-1, "MFI back below 80".into())); }
                None
            })
        }
        "kdta_rsi_swing" => {
            let r = rsi(&x.c, 14);
            let (turn, level) = (g("turn"), g("level"));
            let buy = failure_swings(&r, turn, level);
            let sell = failure_swings(&r.iter().map(|v| 100.0 - v).collect::<Vec<_>>(), turn, level);
            drive(x, from, to, |i, _, _| if buy[i] { Some((1, "RSI bottom failure swing".into())) } else if sell[i] { Some((-1, "RSI top failure swing".into())) } else { None })
        }
        "kdta_popsteckle2" => {
            let adx = crate::connors::dmi(x.r, 14).1;
            let t = sma(&x.c, 200);
            let v: Vec<f64> = x.r.iter().map(|r| r.volume.map_or(f64::NAN, |v| v as f64)).collect();
            let va = sma(&v, 50);
            let k: Vec<f64> = (0..n).map(|i| if i < 7 { f64::NAN } else {
                let h = x.h[i - 7..=i].iter().copied().fold(f64::MIN, f64::max);
                let l = x.l[i - 7..=i].iter().copied().fold(f64::MAX, f64::min);
                100.0 * (x.c[i] - l) / (h - l)
            }).collect();
            let w = Weeks::new(x);
            let wk = |j: usize| (j >= 7).then(|| {
                let h = w.wh[j - 7..=j].iter().copied().fold(f64::MIN, f64::max);
                let l = w.wl[j - 7..=j].iter().copied().fold(f64::MAX, f64::min);
                100.0 * (w.wc[j] - l) / (h - l)
            });
            let (out_n, mult) = (g("out") as usize, g("vol"));
            drive(x, from, to, |i, d, _| {
                if d == 1 { return (k[i] < 50.0).then(|| (0, "8-day %K below 50".into())); }
                if i < 200 || i < out_n || w.k[i] < 2 { return None; }
                let prior = x.h[i - out_n..i].iter().copied().fold(f64::MIN, f64::max);
                let (Some(a), Some(b)) = (wk(w.k[i] - 1), wk(w.k[i] - 2)) else { return None };
                let ok = adx[i] < 20.0 && k[i] > 70.0 && k[i] > k[i - 1] && a > 50.0 && a > b && x.c[i] > t[i] && x.c[i] > prior && v[i] > mult * va[i];
                ok.then(|| (1, "breakout on volume".into()))
            })
        }
        "kdta_crabel_inside" => {
            let confirm = p.get("confirm").copied().unwrap_or(0.0) >= 0.5;
            // lane I2 (Q386 re-open): inside bar yesterday, trade the open against its close, out at the close of the same day
            let mut out: Vec<Trade> = vec![];
            for i in from.max(2)..=to {
                let s = i - 1;
                if !(x.h[s] < x.h[s - 1] && x.l[s] > x.l[s - 1]) { continue; }
                let dir = if x.o[i] > x.c[s] { 1.0 } else if x.o[i] < x.c[s] { -1.0 } else { continue };
                if confirm && dir * (x.c[s] - x.c[s - 1]) <= 0.0 { continue; }
                out.push(Trade { dir, legs: vec![Leg { i, px: x.o[i], w: 1.0 }], exit_i: i, exit_px: x.c[i], reason: "close of the entry day".into(), entry_kind: "open", signal_i: s, open: false, exits: Vec::new() });
            }
            out
        }
        "kdta_crabel_4day" | "kdta_crabel_nr" | "kdta_hikkake" | "kdta_breakaway_gap" | "kdta_three_inside" | "kdta_three_outside" | "kdta_starc" => patterns::trades(base, x, from, to, g("nr") as usize, g("k")),
        "kdta_double" | "kdta_rectangle" => charts::trades(base, x, from, to, g("tol"), g("stop") >= 0.5, g("entry") >= 0.5, g("range") >= 0.5, g("target") < 0.5, g(if base == "kdta_double" { "p123" } else { "midstop" }) as u8),
        "kdta_hns" | "kdta_wedge" => charts::trades(base, x, from, to, 0.0, g("stop") >= 0.5, g(if base == "kdta_wedge" { "dir" } else { "entry" }) >= 0.5, base == "kdta_wedge" && g("direction") >= 0.5, base == "kdta_hns" && g("target") < 0.5, u8::from(base == "kdta_wedge" && g("closes") >= 1.5)),
        "kdta_three_crows" | "kdta_island" | "kdta_dead_cat" | "kdta_naked_bar" | "kdta_hook" | "kdta_crabel_stretch" => reversals::trades(base, x, from, to, match base { "kdta_hook" => g("second") == 1.0, "kdta_three_crows" => g("bar") == 1.0, _ => false }, base == "kdta_three_crows" && g("long") == 1.0),
        "kdta_gap_3bar" => gap::trades(x, from, to),
        "kdta_two_bar" => {
            // lane D3 (PASS 3): stop entries one tick beyond the signal bar, exit stop at the completed day's low (high), same-side stops only
            let off = g("tick").max(0.0) * x.market_tick();
            let mut out: Vec<Trade> = vec![];
            let mut cur: Option<Trade> = None;
            let (mut buy, mut sell, mut xs): (Option<f64>, Option<f64>, Option<f64>) = (None, None, None);
            for i in from..=to {
                if i > from {
                    let (o, h, l) = (x.o[i], x.h[i], x.l[i]);
                    // sells: exit stop of a long first (it is the higher), then a short entry; buys likewise for a short
                    let mut sells: Vec<(f64, bool)> = vec![];
                    let mut buys: Vec<(f64, bool)> = vec![];
                    if cur.as_ref().is_some_and(|t| t.dir > 0.0) { if let Some(s) = xs { sells.push((s, true)); } }
                    if cur.as_ref().is_some_and(|t| t.dir < 0.0) { if let Some(s) = xs { buys.push((s, true)); } }
                    if let Some(s) = sell { sells.push((s, false)); }
                    if let Some(s) = buy { buys.push((s, false)); }
                    sells.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
                    buys.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
                    for (s, is_exit) in sells {
                        let hit = o <= s || l <= s;
                        if !hit { continue; }
                        let px = if o <= s { o } else { s };
                        if is_exit { if let Some(mut t) = cur.take() { t.exit_i = i; t.exit_px = px; t.reason = "stop at the day's low".into(); t.signal_i = i - 1; out.push(t); } }
                        else if cur.as_ref().map_or(true, |t| t.dir > 0.0) {
                            if let Some(mut t) = cur.take() { t.exit_i = i; t.exit_px = px; t.reason = "reversed by the sell stop".into(); t.signal_i = i - 1; out.push(t); }
                            let mut t = new_trade(-1.0, i, px, "stop"); t.signal_i = i - 1; cur = Some(t);
                        }
                    }
                    for (s, is_exit) in buys {
                        let hit = o >= s || h >= s;
                        if !hit { continue; }
                        let px = if o >= s { o } else { s };
                        if is_exit { if let Some(mut t) = cur.take() { t.exit_i = i; t.exit_px = px; t.reason = "stop at the day's high".into(); t.signal_i = i - 1; out.push(t); } }
                        else if cur.as_ref().map_or(true, |t| t.dir < 0.0) {
                            if let Some(mut t) = cur.take() { t.exit_i = i; t.exit_px = px; t.reason = "reversed by the buy stop".into(); t.signal_i = i - 1; out.push(t); }
                            let mut t = new_trade(1.0, i, px, "stop"); t.signal_i = i - 1; cur = Some(t);
                        }
                    }
                }
                // orders for the next bar, from this bar's completed range
                if i == to { break; }
                buy = None; sell = None;
                if i >= 1 {
                    if x.l[i] < x.l[i - 1] && x.h[i] < x.h[i - 1] && x.c[i] < x.o[i] { buy = Some(x.h[i] + x.dollars(i, off)); }
                    if x.h[i] > x.h[i - 1] && x.l[i] > x.l[i - 1] && x.c[i] > x.o[i] { sell = Some(x.l[i] - x.dollars(i, off)); }
                }
                xs = cur.as_ref().map(|t| if t.dir > 0.0 { x.l[i] } else { x.h[i] });
            }
            finish(&mut out, cur, x, to);
            out
        }
        "kdta_pullback6" => {
            let k = 1.0 - g("pct") / 100.0;
            let mut out = vec![];
            for i in from.max(1)..=to {
                let px = x.c[i - 1] * k;
                if x.l[i] <= px {
                    let fill = x.o[i].min(px);
                    let mut t = new_trade(1.0, i, fill, "limit");
                    if i + 1 <= to { t.exit_i = i + 1; t.exit_px = x.o[i + 1]; t.signal_i = i; t.reason = "next open".into(); }
                    else { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; }
                    out.push(t);
                }
            }
            out
        }
        "kdta_nh_nl" => {
            let s = if nse { super::wmny::NHNL_NSE } else { NYSE_NHNL };
            let (Some(nh), Some(nl)) = (x.series(s[0]), x.series(s[1])) else { return Some(vec![]) };
            let shorts = g("shorts") >= 0.5;
            let off = if shorts { -1 } else { 0 };
            drive(x, from, to, |i, d, _| {
                if !(nh[i].is_finite() && nl[i].is_finite()) { return None; }
                if nh[i] > nl[i] && d != 1 { Some((1, "new highs exceed new lows".into())) }
                else if nh[i] < nl[i] && ((shorts && d != -1) || (!shorts && d == 1)) { Some((off, "new lows exceed new highs".into())) } else { None }
            })
        }
        "kdta_adline" | "kdta_ad1018" => {
            let Some((a, dcl)) = ad() else { return Some(vec![]) };
            let shorts = g("shorts") >= 0.5;
            let lvl = g("level");
            let off = if shorts { -1 } else { 0 };
            drive(x, from, to, |i, d, _| {
                if !(a[i].is_finite() && dcl[i].is_finite()) { return None; }
                let (up, dn) = if base == "kdta_adline" { (a[i] > dcl[i], a[i] < dcl[i]) } else {
                    if dcl[i] <= 0.0 { return None; }
                    let r = a[i] / dcl[i];
                    (r > lvl, r < lvl)
                };
                if up && d != 1 { Some((1, "breadth up".into())) }
                else if dn && ((shorts && d != -1) || (!shorts && d == 1)) { Some((off, "breadth down".into())) } else { None }
            })
        }
        "kdta_adr191" => {
            let Some((a, dcl)) = ad() else { return Some(vec![]) };
            let (days, lvl) = (g("days") as usize, g("level"));
            let r: Vec<f64> = (0..n).map(|i| {
                if i + 1 < days { return f64::NAN; }
                let (sa, sd) = (a[i + 1 - days..=i].iter().sum::<f64>(), dcl[i + 1 - days..=i].iter().sum::<f64>());
                if sd > 0.0 { sa / sd } else { f64::NAN }
            }).collect();
            let sig: Vec<bool> = (0..n).map(|i| i > 0 && r[i] > lvl && r[i - 1].is_finite() && r[i - 1] <= lvl).collect();
            hold_bars(x, from, to, &sig, g("hold") as usize, false, "10-day A/D ratio crosses above 1.91")
        }
        "kdta_plurality" => {
            let s = if nse { NSE_AD } else { NYSE_AD };
            let Some((past, cols)) = super::history(x, &[s[0], s[1]]) else { return Some(vec![]) }; // R4 #933
            let (a, dcl, n) = (&cols[0], &cols[1], past + n);
            let (sum, bb, k, hold, norm) = (g("sum") as usize, g("bb") as usize, g("sd"), g("hold") as usize, g("norm") >= 0.5);
            let one: Vec<f64> = (0..n).map(|i| { let v = (a[i] - dcl[i]).abs(); if norm { v / (a[i] + dcl[i]) } else { v } }).collect();
            // (index, lower band, upper-band cross) over the breadth's own rows
            let row: Vec<(f64, f64, bool)> = super::own_rows(&[&one], (f64::NAN, f64::NAN, false), |c| {
                let (one, n) = (&c[0], c[0].len());
                let pi: Vec<f64> = (0..n).map(|i| if i + 1 >= sum { one[i + 1 - sum..=i].iter().sum::<f64>() } else { f64::NAN }).collect();
                let (mut up, mut lo) = (vec![f64::NAN; n], vec![f64::NAN; n]);
                for i in 0..n {
                    if i + 1 < bb { continue; }
                    let w = &pi[i + 1 - bb..=i];
                    if !w.iter().all(|v| v.is_finite()) { continue; }
                    let m = w.iter().sum::<f64>() / bb as f64;
                    let sd = (w.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / bb as f64).sqrt();
                    up[i] = m + k * sd; lo[i] = m - k * sd;
                }
                (0..n).map(|i| (pi[i], lo[i], i > 0 && pi[i] > up[i] && up[i - 1].is_finite() && pi[i - 1] <= up[i - 1])).collect()
            });
            let cross = |k: usize| row[k].2;
            let below = |k: usize| row[k].0 < row[k].1;
            // R4 #926: a position already open before the first bar is followed to its exit, not entered
            let done = |k: usize, e: usize| below(k) || k >= e + hold;
            let mut standing: Option<usize> = None;
            for k in 0..past + from {
                standing = match standing { Some(e) if done(k, e) => None, None if cross(k) => Some(k), s => s };
            }
            drive(x, from, to, |i, d, e| {
                let k = past + i;
                if d == 1 {
                    if below(k) { return Some((0, "plurality index below the lower band".into())); }
                    if i >= e + hold { return Some((0, format!("time stop {hold} bars"))); }
                    None
                } else if let Some(e) = standing {
                    if done(k, e) { standing = None; }
                    None
                } else if cross(k) { Some((1, "plurality index above the upper band".into())) } else { None }
            })
        }
        "kdta_zweig_thrust" => {
            let Some((a, dcl)) = ad() else { return Some(vec![]) };
            let ratio: Vec<f64> = (0..n).map(|i| if a[i] + dcl[i] > 0.0 { a[i] / (a[i] + dcl[i]) } else { f64::NAN }).collect();
            let s = sma(&ratio, g("ma") as usize);
            let (b, sl) = (g("buy"), g("sell"));
            drive(x, from, to, |i, d, _| {
                if !s[i].is_finite() { return None; }
                if d == 0 && s[i] > b { Some((1, "thrust above buy level".into())) } else if d == 1 && s[i] < sl { Some((0, "thrust below sell level".into())) } else { None }
            })
        }
        "kdta_haurlan20" | "kdta_haurlan200" => {
            let Some((a, dcl)) = ad() else { return Some(vec![]) };
            let net: Vec<f64> = (0..n).map(|i| a[i] - dcl[i]).collect();
            let e = ema(&net, g("ema") as usize);
            let (b, sl, ts) = (g("buy"), g("sell"), g("time_stop") as usize);
            drive(x, from, to, |i, d, en| {
                if d == 1 && ts > 0 && i - en >= ts { return Some((0, format!("{ts}-bar time stop"))); }
                if !e[i].is_finite() { return None; }
                if d == 0 && e[i] < b { Some((1, "Haurlan EMA below buy level".into())) } else if d == 1 && e[i] > sl { Some((0, "Haurlan EMA above sell level".into())) } else { None }
            })
        }
        "kdta_arms265" => {
            let Some(t) = trin() else { return Some(vec![]) };
            let lvl = g("level");
            let sig: Vec<bool> = t.iter().map(|&v| v.is_finite() && v > lvl).collect();
            hold_bars(x, from, to, &sig, g("hold") as usize, false, "Arms Index above 2.65")
        }
        "kdta_arms_ext" => {
            let Some(t) = trin() else { return Some(vec![]) };
            let (lo, hi) = (g("low"), g("high"));
            let sig: Vec<bool> = t.iter().map(|&v| v.is_finite() && (v < lo || v > hi)).collect();
            hold_bars(x, from, to, &sig, g("hold") as usize, true, "Arms Index below 0.523 or above 1.444")
        }
        "kdta_arms10ma" => {
            let Some((past, t)) = super::history(x, &[if nse { NSE_TR[0] } else { NYSE_TR[0] }]) else { return Some(vec![]) }; // R4 #933
            let (lvl, hold) = (g("level"), g("hold") as usize);
            let up = super::own_rows(&[&t[0]], false, |c| {
                let s = sma(&c[0], g("ma") as usize);
                (0..s.len()).map(|k| k > 0 && s[k].is_finite() && s[k - 1].is_finite() && s[k - 1] <= lvl && s[k] > lvl).collect()
            });
            let cross = |k: usize| up[k];
            // R4 #926: the holding period of a signal before the first bar runs on; nothing is entered inside it
            let end = (0..past + from).fold(None, |end: Option<usize>, k| if cross(k) && end.map_or(true, |e| k > e) { Some(k + hold) } else { end });
            let sig: Vec<bool> = (0..n).map(|i| cross(past + i) && end.map_or(true, |e| past + i > e)).collect();
            hold_bars(x, from, to, &sig, hold, false, "10-day Arms average breaks above 1.266")
        }
        "kdta_hughes" | "kdta_haurlan_zero" | "kdta_arms11" | "kdta_absolute_breadth" => {
            let names = match base { "kdta_arms11" => if nse { NSE_TR } else { NYSE_TR }, "kdta_haurlan_zero" => if nse { NSE_AD } else { NYSE_AD }, _ => if nse { NSE_ADU } else { NYSE_ADU } };
            let Some((past, cols)) = super::history(x, names) else { return Some(vec![]) }; // R4 #933
            let refs: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
            let ev: Vec<i8> = super::own_rows(&refs, 0, |c| breadth_events(base, c, &g));
            if base == "kdta_absolute_breadth" {
                let (hold, side) = (g("hold") as usize, g("side") as i8);
                drive(x, from, to, |i, d, e| {
                    if d != 0 { return (i >= e + hold).then(|| (0, format!("{hold} sessions held"))); }
                    (ev[past + i] == 1).then(|| (side, "absolute breadth above its EMA plus the margin".into()))
                })
            } else {
                let off = if base == "kdta_arms11" || g("shorts") >= 0.5 { -1 } else { 0 };
                drive(x, from, to, |i, d, _| match ev[past + i] {
                    1 => (d != 1).then(|| (1, "cross to the buy side".into())),
                    -1 => (d == 1 || (off == -1 && d == 0)).then(|| (off, "cross to the sell side".into())),
                    _ => None,
                })
            }
        }
        _ => r1038_trades(id, x, from, to, &g),
    };
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn bullish_percent_column_reversal() {
        let v = [50., 40., 26., 30., 32., 40., 80., 74., 70.];
        assert_eq!(bp_column_states(&v), [0, 0, 0, 0, 1, 1, 1, 0, 0]);
    }
    fn ctx_rows(px: &[(f64, f64, f64, f64)], start: i64) -> Vec<Row> {
        px.iter().enumerate().map(|(k, &(o, h, l, c))| {
            let z = start + k as i64; // consecutive calendar days (weekends included: fine for the tests)
            let (y, m, d) = civil(z);
            Row { ticker: "T".into(), date: format!("{y:04}-{m:02}-{d:02}"), open: o, high: h, low: l, close: c, volume: None }
        }).collect()
    }
    fn civil(z: i64) -> (i64, u32, u32) {
        let z = z + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153; let d = (doy - (153 * mp + 2) / 5 + 1) as u32; let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        (yoe + era * 400 + if m <= 2 { 1 } else { 0 }, m, d)
    }
    #[test]
    fn person_123_wants_higher_low_within_618_and_two_closes() {
        // prior high 20, point 1 = 10, point 2 = 15, point 3 = 12 (retraces 0.6), then closes above 15 on the last two bars
        let px = [18., 19., 20., 19., 17., 14., 12., 10., 12., 13., 15., 14., 13., 12., 13., 14., 15.5, 16., 16.5];
        let rows: Vec<(f64, f64, f64, f64)> = px.iter().map(|&v| (v, v + 0.1, v - 0.1, v)).collect();
        let r = ctx_rows(&rows, dnum("2020-01-06"));
        let x = Ctx::new(&r, &[], &[]);
        let t = charts::trades("kdta_double", &x, 0, px.len() - 1, 0.03, false, false, false, false, 1);
        assert_eq!(t.iter().map(|t| (t.dir, t.legs[0].i)).collect::<Vec<_>>(), vec![(1.0, 17)]);
        assert!(charts::trades("kdta_double", &x, 0, px.len() - 1, 0.03, false, false, false, false, 0).is_empty());
    }

    #[test]
    fn two_to_one_day_is_faded_for_five_days() {
        let r = ctx_rows(&[(100.0, 101.0, 99.0, 100.0); 12], dnum("2020-01-06"));
        let mut x = Ctx::new(&r, &[], &[]);
        x.extra.insert("NYSE_ADV_DEC.Advances".into(), (0..12).map(|i| if i == 3 { 3.0 } else { 1.0 }).collect());
        x.extra.insert("NYSE_ADV_DEC.Declines".into(), vec![1.0; 12]);
        let t = run("kdta_ad21", &x, 0, 11, &Params::new()).unwrap();
        assert_eq!(t.iter().map(|t| (t.dir, t.legs[0].i, t.exit_i)).collect::<Vec<_>>(), vec![(-1.0, 3, 8)]);
    }
    #[test]
    fn ninety_percent_days_and_stock_tally() {
        assert_eq!(day90(&[0., 0., 0., 0., 95., 5., 9., 1.]), 1.0);
        assert_eq!(day90(&[0., 0., 0., 0., 5., 95., 1., 9.]), -1.0);
        assert_eq!(day90(&[0., 0., 0., 0., 85., 15., 9., 1.]), 0.8);
        let mut r = ctx_rows(&[(10.0, 11.0, 9.0, 10.0), (11.0, 12.0, 10.0, 11.0)], dnum("2020-01-06"));
        r[1].volume = Some(500.0);
        let mut t = Tally::new();
        add_stock(&mut t, &r);
        let last = t[&r[1].date];
        assert_eq!((last[4], last[6], last[0]), (500.0, 1.0, 0.0));
    }
    #[test]
    fn dow_reversal_needs_a_long_enough_reaction() {
        // up to 130, 20 days down to 115 (half the advance), recovery to 122, then below 115
        let mut c: Vec<f64> = (0..31).map(|i| 100.0 + i as f64).collect();
        c.extend((1..=20).map(|i| 130.0 - 0.75 * i as f64));
        c.extend([118.0, 122.0, 114.0]);
        assert_eq!(*dow_dirs(&c).last().unwrap(), -1);
        // the same fall in 3 days is no secondary reaction
        let mut q: Vec<f64> = (0..31).map(|i| 100.0 + i as f64).collect();
        q.extend([125.0, 120.0, 115.0, 118.0, 122.0, 114.0]);
        assert_eq!(*dow_dirs(&q).last().unwrap(), 0);
    }
    #[test]
    fn zweig_points_add_wipe_and_expire() {
        let d: Vec<String> = ["2000-01-03", "2000-02-01", "2000-03-01", "2000-08-02", "2000-09-02", "2001-03-01", "2001-04-02"].iter().map(|s| s.to_string()).collect();
        // hike, first cut (+2), further cut (+1), then expiries only
        let r = [5.0, 5.5, 5.25, 5.0, 5.0, 5.0, 5.0];
        assert_eq!(fed_points(&d.iter().collect::<Vec<_>>(), &r), vec![0, -1, 2, 3, 2, 0, 0]);
    }
    #[test]
    fn calendar_dates() {
        assert_eq!(thanksgiving("2019"), dnum("2019-11-28"));
        assert_eq!(thanksgiving("2018"), dnum("2018-11-22"));
        assert_eq!((decennial("1994-10-03"), decennial("1995-09-29"), decennial("1996-10-01"), decennial("1996-01-02")), (Some(true), Some(true), Some(false), None));
    }
    #[test]

    #[test]
    fn ratio_side_reads_period_ends_and_drops_the_open_one() {
        let m = |v: &[(&str, f64)]| v.iter().map(|(d, c)| (d.to_string(), *c)).collect::<std::collections::BTreeMap<_, _>>();
        let a = m(&[("2000-01-31", 1.), ("2000-02-28", 1.), ("2000-02-29", 2.), ("2000-03-31", 1.), ("2000-04-28", 9.)]);
        let b = m(&[("2000-01-31", 1.), ("2000-02-28", 1.), ("2000-02-29", 1.), ("2000-03-31", 1.), ("2000-04-28", 1.)]);
        let s = super::ratio_side(&a, &b, 2, false);
        assert_eq!(s.into_iter().collect::<Vec<_>>(), [("2000-02-29".to_string(), true), ("2000-03-31".to_string(), false)]);
    }

    #[test]
    fn macd_above0_stays_long_only() {
        let px: Vec<_> = (0..300).map(|i| { let c = 100.0 + 10.0 * (i as f64 / 15.0).sin(); (c, c + 1.0, c - 1.0, c) }).collect();
        let r = ctx_rows(&px, 19000);
        let x = Ctx::new(&r, &[], &[]);
        assert!(run("kdta_macd_above0", &x, 0, 299, &Params::new()).unwrap().iter().all(|t| t.dir == 1.0));
    }

    #[test]
    fn failure_swing_fires_on_the_break_of_the_rebound_peak() {
        let r = [50.0, 25.0, 40.0, 30.0, 35.0, 41.0, 45.0];
        assert_eq!(failure_swings(&r, 5.0, 30.0), [false, false, false, false, false, true, false]);
        assert!(!failure_swings(&[25.0, 30.0, 75.0, 70.0, 76.0], 5.0, 30.0).contains(&true));
    }

    #[test]
    fn pullback_limit_and_next_open() {
        let r = ctx_rows(&[(100.0, 101.0, 99.0, 100.0), (99.0, 99.5, 93.0, 95.0), (96.0, 97.0, 95.0, 96.0)], dnum("2020-01-06"));
        let x = Ctx::new(&r, &[], &[]);
        let t = run("kdta_pullback6", &x, 0, 2, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (1, 94.0, 2, 96.0));
        assert_eq!(dnum("1970-01-01"), 0);
        assert_eq!(civil(dnum("2001-12-31")), (2001, 12, 31));
    }
    #[test]
    fn nh_nl_longs_on_more_new_highs_reverses_on_more_new_lows_and_holds_on_ties() {
        // lane CV6 Q9: NH > NL buys at that close, NH < NL reverses to short, NH = NL or a missing count changes nothing
        let r = ctx_rows(&[(100.0, 101.0, 99.0, 100.0); 8], dnum("2020-01-06"));
        let nh = [5.0, 5.0, 3.0, 3.0, f64::NAN, 1.0, 9.0, 9.0];
        let nl = [1.0, 2.0, 3.0, 3.0, 4.0, 4.0, 4.0, 4.0];
        for (id, nm) in [("kdta_nh_nl", ["NYSE_NEW_HIGHS", "NYSE_NEW_LOWS"]), ("kdta_nh_nl_nse", ["NSE_NHNL.NH", "NSE_NHNL.NL"])] {
            let mut x = Ctx::new(&r, &[], &[]);
            x.extra.insert(nm[0].into(), nh.to_vec());
            x.extra.insert(nm[1].into(), nl.to_vec());
            let t = run(id, &x, 0, 7, &Params::new()).unwrap();
            // long at bar 0 (5 > 1) held through the tie (bars 2, 3) and the missing count (4); short at bar 5 (1 < 4); long again at bar 6 (9 > 4)
            assert_eq!(t.iter().map(|z| (z.dir, z.legs[0].i, z.exit_i)).collect::<Vec<_>>(), vec![(1.0, 0, 5), (-1.0, 5, 6), (1.0, 6, 7)], "{id}");
        }
    }
    #[test]
    fn adr191_ten_day_ratio_crossing_hand_checked() {
        // lane Q5a: advances 1 / declines 1 except bars 30.. where advances = 5: the 10-day ratio (sum A / sum D) is 1.4 at bar 30,
        // 1.8 at bar 31 and 2.2 at bar 32 -> first cross above 1.91 at bar 32; hold 20 bars -> exit at the close of bar 52.
        let r = ctx_rows(&[(100.0, 101.0, 99.0, 100.0); 80], dnum("2020-01-06"));
        let mut x = Ctx::new(&r, &[], &[]);
        x.extra.insert("NYSE_ADV_DEC.Advances".into(), (0..80).map(|i| if i >= 30 { 5.0 } else { 1.0 }).collect());
        x.extra.insert("NYSE_ADV_DEC.Declines".into(), vec![1.0; 80]);
        let p: Params = [("hold", 20.0)].into_iter().map(|(k, v)| (k.to_string(), v)).collect();
        let t = run("kdta_adr191", &x, 0, 79, &p).unwrap();
        assert_eq!(t.iter().map(|t| (t.legs[0].i, t.exit_i, t.open)).collect::<Vec<_>>(), vec![(32, 52, false)]);
    }
    #[test]
    fn plurality_band_breakout_and_time_stop_hand_checked() {
        // lane R2A (R4 #297): sum 1, band 3 bars x 1 SD, time stop 2. |A-D| = 1,1,1,1,10,1,1,...: bar 4 closes above the band
        // (mean 4, SD 4.24 -> upper 8.24) after bar 3 sat on it -> buy the close of 4; time stop -> sell the close of 6.
        let r = ctx_rows(&[(100.0, 101.0, 99.0, 100.0); 10], dnum("2020-01-06"));
        let mut x = Ctx::new(&r, &[], &[]);
        x.extra.insert("NYSE_ADV_DEC.Advances".into(), vec![2.0, 2.0, 2.0, 2.0, 11.0, 2.0, 2.0, 2.0, 2.0, 2.0]);
        x.extra.insert("NYSE_ADV_DEC.Declines".into(), vec![1.0; 10]);
        let p: Params = [("sum", 1.0), ("bb", 3.0), ("sd", 1.0), ("hold", 2.0)].into_iter().map(|(k, v)| (k.to_string(), v)).collect();
        let t = run("kdta_plurality", &x, 0, 9, &p).unwrap();
        assert_eq!(t.iter().map(|t| (t.legs[0].i, t.exit_i, t.open)).collect::<Vec<_>>(), vec![(4, 6, false)]);
    }
}

// Instrument admission: Kirkpatrick 2026-10-24 block, moved from instrument_policy.rs on 31 Oct 2026 (lane ST).
// Admission only for the module REVIEWED lists (authors/kirkpatrick/admission/SOURCE-CONTRACT.md); kept in one block to merge.
// Runs on actual indices, ETFs and stocks, US and India (index_etf_or_stock, nifty50 basket, declared application).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| matches!(def.book,"kdta") && (crate::books::kdta::reviewed(def.id)) && !crate::books::rotation::is_basket(def.id),
    label: "Kirkpatrick and Dahlquist cite or test these rules on the DJIA, S&P 500, NYSE breadth, 18 or 19 futures/stocks and AAPL; runs on indices, ETFs and stocks, US and India, are a declared application, not the authors' test. Breadth rules read NYSE breadth on US instruments and NSE breadth on Indian ones (thresholds unchanged).",
    basis: "Kirkpatrick and Dahlquist, Technical Analysis (FT Press 2006): VIX 10-day EMA (Box 7.3 p.98), RSI is wrong (p.440), Apple-a-Day systems (Box 22.1-22.2 p.551-564), May-October (p.165), 6% pullback (p.387), two-bar breakout (ch.17 p.382, lane D3 PASS 3), one-day A/D line (p.133), 10-day A/D ratio 1.91 (p.138), Zweig breadth thrust (p.142), Haurlan 200-day (p.136), Arms Index rules (p.143-145), plurality index Bollinger breakout (p.137, lane R2A R4 #297). Reviewed in authors/kirkpatrick/admission/SOURCE-CONTRACT.md with independent chronological ledgers; no costs.",
};

#[cfg(test)]
mod i2_dump {
    use super::*;
    /// Lane I2 hand-run dump for the pandas reference (Q385_CSV=<idx_data.csv> Q385_OUT7=<file> cargo test --release i2_crabel_dump -- --ignored)
    #[test]
    #[ignore]
    fn i2_crabel_dump() {
        use std::io::Write;
        let data = crate::load_csv(&std::env::var("Q385_CSV").unwrap()).unwrap();
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("Q385_OUT7").unwrap()).unwrap());
        writeln!(f, "id,ticker,dir,entry_date,entry_px,exit_date,exit_px,open").unwrap();
        for (t, rows) in data.iter() {
            let x = Ctx::new(rows, &[], &[]);
            for z in run("kdta_crabel_inside", &x, 0, rows.len() - 1, &Params::new()).unwrap() {
                writeln!(f, "kdta_crabel_inside,{t},{},{},{},{},{},{}", z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.open).unwrap();
            }
        }
    }
}

#[cfg(test)]
mod breadth_cross_test {
    use super::breadth_events;

    #[test]
    fn low_arms_readings_buy_and_the_absolute_index_needs_the_margin() {
        let g = |k: &str| match k { "ma" => 1.0, "level" => 0.8, "ema" => 2.0, "pct" => 81.0, _ => 0.0 };
        assert_eq!(breadth_events("kdta_arms11", &[vec![1.0, 0.7, 0.9]], &g), vec![0, 1, -1]);
        // |A - D| / issues = 0.1, 0.1, 0.5: only the last is above 1.81 x the previous EMA
        let c = [vec![55.0, 55.0, 75.0], vec![45.0, 45.0, 25.0], vec![0.0, 0.0, 0.0]];
        assert_eq!(breadth_events("kdta_absolute_breadth", &c, &g), vec![0, 0, 1]);
    }
}
