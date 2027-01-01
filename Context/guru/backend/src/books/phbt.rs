//! Price Headley, "Big Trends in Trading" (Wiley 2002). Only the rules the book prints with an exit are Live:
//! the VIX Bollinger system (p.39-40, TradeStation code), the weekly VIX > 45 buy (p.44-46), Acceleration Bands
//! (p.91-95, TradeStation formula) and the QQQ/SPY volume Bollinger system (p.50-55). Sentiment systems that need
//! put/call, Rydex or survey data are NeedsData; judgement material is NotTestable. Sources: library/phbt/.
use crate::connors::{sma, claim, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
/// Admitted ids (authors/headley/admission/SOURCE-CONTRACT.md).
pub const REVIEWED: &[&str] = &["phbt_volume_bb" /* R4 #265 (1), lane K68 */, "phbt_vix_bb", "phbt_vix_bb_weekly" /* K2, R4 #619 (b) */, "phbt_vix45_weekly", "phbt_accel_daily", "phbt_accel_weekly", "phbt_accel_monthly", "phbt_rs_lines", "phbt_pc_weekly80" /* K1, held-sentiment triage 25 Dec */, "phbt_vix_bb_macd", "phbt_pc_8040", "phbt_pc_bb", "phbt_pc_up1", "phbt_pc_ma10_60" /* K1, R4 #1222 */];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const BOOK: &str = "phbt";
/// Lane I1: NSE stock-option put/call volume ratio (NSE F&O bhavcopy), India engine only.
pub const PCR: &str = "NSE_EQ_PCR";
/// US: Cboe equity put/call volume ratio, daily (extra_data/us).
pub const CBOE_PCR: &str = "CBOE_EQ_PCR";
/// Lane I1: admitted as an Indian application (own admission block below; gate `allowed` = the NSE indices).
pub const REVIEWED_I1: &[&str] = &["phbt_pc_bb_long"];

pub fn catalogue() -> Vec<StrategyDef> {
    let mk = |id, name, group, dir, status, rules, notes, claim| StrategyDef {
        id, name, group, session: 0, dir, status, needs_volume: false, needs_vix: false,
        needs_series: &[], book: BOOK, rules, notes, claim,
    };
    let accel_rules: &'static [&'static str] = &[
        "F|UpperBand = Average(high x (1 + 2 x ((((high - low)/((high + low)/2)) x 1000) x .001)), 20) (book p.92, TradeStation EasyLanguage)",
        "E|\"Once I see two consecutive closes above the upper Acceleration Band, I get a buy signal.\" (p.92-94). Two consecutive bar closes above that bar's upper band; buy at the next bar's open (\"with the entry coming at the next morning's open\", p.94; weekly: \"The entry the following Monday morning\", p.94).",
        "X|\"One close back into the Acceleration Band signals a traditional exit of the trade\" (p.94): first close below the upper band; exit at the next bar's open (\"the system's exit signal came on the next morning's opening\", p.94).",
        "F|Long only: the book gives no exit for its remark that breaks back under the band \"can often prove to be great shorting points\" (p.95), so no short side is coded.",
    ];
    let accel_note = "Book: stocks (CMGI daily 11/18/1999 entry 63.25 -> exit 12/31/1999 open 135.25; SONE weekly 1999) and indexes (Russell 2000, QQQ, Nasdaq, S&P 500 charts p.97-101, no trade lists). Run on the vault's indexes/ETFs and NSE basket stocks. Bars: weekly = Monday-Friday calendar weeks, monthly = calendar months, built from the daily rows; signals on the period's last daily close, fills at the next trading day's open. Band factor 2 and length 20 are the book's (p.92); [Book silent] equality (close = band) is neither above nor back in.";
    let vix_rules: &'static [&'static str] = &[
        "E|LONG ENTRY: If Close > Average(Close,10) and Price1[5] < BollingerBand(Close of Data2,21,2)[5] and Price[6] > BollingerBand(Close of Data2,21,2)[6] Then Buy on Close (p.39). Data2 = the VIX: \"the VIX closes above the upper Bollinger Band, followed the next day by a close below the upper band ... confirmed five days later by a close in the OEX above the 10-day simple moving average\" (p.39).",
        "X|LONG EXIT: If BarsSinceEntry=5 and c < c[5] Then ExitLong on Close (p.39-40) - \"if it is unprofitable exactly five days after entry\"; or \"if it is reversed by a sell signal\" (p.39).",
        "E|SHORT ENTRY: If c < Average(c,10) and Price1[10] > BollingerBand(Close of Data2,21,-2)[10] and Price1[11] < BollingerBand(Close of Data2,21,-2)[11] Then Sell on Close (p.39-40) - VIX close below the lower band, next close back above it, sell signal 10 trading days later with a close below the 10-day SMA (p.39).",
        "X|SHORT EXIT: If BarsSinceEntry=5 and c > c[5] Then ExitShort on Close (p.40), or reversed by a buy signal (p.39).",
        "F|BollingerBand = 21-bar simple average of the VIX close +/- 2 x population standard deviation (TradeStation StdDev). A signal in the direction already held is ignored; an opposite signal closes and reverses at the same close. side = 1 long only / -1 short only: an opposite signal still exits (\"reversed by a sell signal\").",
    ];
    vec![
        mk("phbt_vix_bb", "VIX Bollinger Band system (OEX vs VIX)", "Ch. 3 · The CBOE Volatility Index", "Long/Short", Status::Live, vix_rules,
            "Book: S&P 100 (OEX) daily 01/02/1990-09/24/2001 with the CBOE VIX of the time (OEX-based, today's VXO: src = 1 reads VXO_OHLC; default src = 0 = the server's VIX: CBOE VIX in the US, India VIX in India). $OEX (1982-08 to 2020-09) is held in the Norgate index folder but not yet on the page (P39): verified on SPX (the S&P 500 has the same constituents' top end; point P&L differs, counts and win% comparable). India: NIFTY 50 + India VIX (from 2008/2009 in the vault). Figure 3.5's MACD trend-filter variant is not coded (filter not specified).",
            claim("50", "32%", "9.99 OEX points (net 499.56; avg win 50.03 / avg loss -8.85)", "132 bars winners / 8 bars losers", "OEX daily 01/02/1990-09/24/2001, Fig 3.4 p.43")),
        mk("phbt_vix_bb_macd", "VIX Bollinger system with long-term (MACD) trend filter", "Ch. 3 · The CBOE Volatility Index", "Long/Short", Status::Live,
            &["E|\"only follow buy parameters on higher VIX readings if the S&P 100 Index (OEX) has a Moving Average Convergence Divergence (MACD - see Chapter 4) signal that momentum is favorable\" (p.42-43); entries otherwise as phbt_vix_bb (p.39-40), filled at the signal close",
              "X|As phbt_vix_bb: out if unprofitable exactly five bars after entry, or reversed by an opposite signal that passes the filter (p.39-40)",
              "F|MACD = 12-bar minus 26-bar exponential average of the charted index close, signal line = 9-bar exponential average of it; the settings are printed on p.109.",
              "F|Unstated choices (3): (1) favorable = MACD above its signal line at the signal close (p.110 calls that crossing the buy); (2) the sell side is mirrored (MACD below its signal line); (3) a signal that fails the filter is ignored: it neither opens nor closes a trade."],
            "Book Fig 3.5 p.43 (OEX 01/02/1990-09/24/2001): 55 trades, 49% profitable, net 285.95 OEX points, winners held 19 bars on average against 132 without the filter. That points to an exit the book does not print (perhaps the filter also closes trades); it is not coded, so the list here is not the book's. OEX is not on the page: run on SPX.",
            claim("55", "49%", "285.95 OEX points net", "19 bars winners", "OEX daily 01/02/1990-09/24/2001, Fig 3.5 p.43")),
        StrategyDef { needs_series: &["VXO_OHLC.Close"], ..mk("phbt_vix_bb_weekly", "Weekly VIX Bollinger reversal with price confirmation", "Ch. 11 · OEX options strategy", "Long/Short", Status::Live,
            &["E|\"when the VIX sees a close outside these Bollinger Bands followed by the next week's close back into the band, then you have a contrarian buy signal (if coming from above the upper band ...) or a sell signal (if coming from below the bottom band ...)\"; bands: 20 weeks, plus and minus one standard deviation (p.165).",
              "E|\"only take such signals when accompanied by technical price confirmation ... buy if the close this week is above the high of the prior week, or sell if the close this week is below the low of last week\" (p.166). The signal is complete at this week's close; the default fills it at the next day's open.",
              "X|LONG: \"buy signals ... are held until a sell signal reversal occurs\" (p.166; filled like an entry). SHORT: \"maximum profitability over all sell signals is achieved by closing the short at the end of the third week\" (p.166; one week is the option hold = 1).",
              "F|Unstated choices (5): (1) a buy signal while long is ignored; (2) each sell signal is its own short and may overlap a long; (3) weekly VIX = the last VXO close of the Monday-Friday week; (4) \"end of the third week\" = three weeks after the signal close; (5) the fill: next day's open (the page prints no order, and the signal uses the week's close)."],
            "Printed (p.166), OEX points from 18 January 1991 to June 2001: buys 10 winners in 13 trades, 510.80; sells 11 of 16 profitable one week later, 7 of 16 after three weeks, 82.89. $OEX (1982-08 to 2020-09) is held in the Norgate index folder but not yet on the page (P39): the card runs on the S&P 500 (declared adaptation), with the weekly close of VXO (the VIX of the book's time). Our own rebuild of that window on the S&P 500 (flat before 18 January 1991, signals before 15 June 2001): next open (default) buys 10 winners in 11 trades, 840.4 points; sells 11 of 16 profitable one week later, 8 of 16 after three weeks, 122.4. At the signal close: 10 of 11, 841.5; 11 of 16, 8 of 16, 124.3. Unverified, not reproduced. next_open = 0 fills at the signal close - not tradable; the three-week exit is on the close either way. On the SPX cash index the run starts in 2014, where its opens are real.", None) },
        mk("phbt_vix45_weekly", "Buy on weekly VIX spikes over 45, hold 35 weeks", "Ch. 3 · The CBOE Volatility Index", "Long", Status::Live,
            &["E|\"CBOE Volatility Index - Buy on weekly spikes over 45 percent\" (p.44). The week the VIX \"shot up above the 45 percent mark\" gives \"a buy signal on the end of the week's close\" (p.44); system label \"vix > 45\" (Fig 3.8 p.46).",
              "F|Spike = the week's highest VIX reading > 45 (basis = 0, default). Read from the book's own signals: Oct 1997 \"spike in the VIX ... to the 55 level that week\", Sep 1998 \"spiked over the 50 mark that week\", Sep 2001 \"reaching as high as 57.31\" (p.44-45) - intraday highs; the old VIX's weekly closes stayed under 45 in Oct 1997. basis = 1 = weekly close > 45 [non-default reading].",
              "X|\"The optimal hold time on this signal historically has been around 35 weeks\"; exit at the week's close 35 weeks after the buy (\"The exit signal came in May of 1999, 35 weeks after the buy signal\", p.44-45).",
              "F|Weeks = Monday-Friday calendar weeks built from the daily rows; entry and exit at the last daily close of the week. No new signal while a position is held."],
            "Book: OEX weekly 01/05/1990-09/28/2001 with the old VIX (= VXO; src = 1 reads VXO_OHLC, which reproduces the book's weekly highs: 55.48 on 10/28/1997, 53.43 on 9/1/1998). Printed trades: buy week of 10/31/1997 at OEX 436.71 -> exit early July 1998 at 559.37 (+28.1%); buy week of 9/4/1998 at 477.43 -> exit May 1999 at 681.74 (+42.8%); open signal 9/21/2001 at 491.70 (p.44-45). India: India VIX (rarely above 45 except 2008/2020).",
            claim("2", "100%", "163.49 OEX points (+28.1% / +42.8%)", "35 weeks", "OEX weekly 01/05/1990-09/28/2001, Fig 3.8 p.46")),
        mk("phbt_accel_daily", "Acceleration Bands breakout (daily)", "Ch. 7 · Acceleration Bands", "Long", Status::Live, accel_rules, accel_note, None),
        mk("phbt_accel_weekly", "Acceleration Bands breakout (weekly)", "Ch. 7 · Acceleration Bands", "Long", Status::Live, accel_rules, accel_note, None),
        mk("phbt_accel_monthly", "Acceleration Bands breakout (monthly)", "Ch. 7 · Acceleration Bands", "Long", Status::Live, accel_rules, accel_note, None),
        StrategyDef { needs_volume: true, ..mk("phbt_volume_bb", "QQQ / SPY volume Bollinger Band system", "Ch. 4 · Volume indicators", "Long/Short", Status::Live,
            &["E|Long Entry: Volume of Data2 > BollingerBand(Volume of Data2,21,2) and Volume of Data2[1] < BollingerBand(Volume of Data,21,2)[1] or Volume of Data2[2] [?] Bollingerband(Volume of Data2,21,2)[2] or Volume of Data2[3] < BollingerBand(Volume of Data2,21,2)[3] (p.55, printed with a missing operator).",
              "F|Read as: today's volume above its upper 21-day 2-sd band AND at least one of the previous 3 days below its own upper band (missing operator = '<' as in the two printed terms; grouping A and (B or C or D)). Basis: \"The surges to the upper bands indicate volume was unduly high, usually right near important market bottoms\"; \"low volume ... under the lower 21-day Bollinger Band ... often occurs right near short-term peaks\" (p.50-51).",
              "X|Long Exit: BarsSinceEntry = 10 (p.55).",
              "E|Short Entry: Volume of Data2[2] > BollingerBand(Volume of Data2,21,-2)[2] and Volume of Data2[3] [?] BollingerBand(Volume of Data2,21,-2)[3] or Volume of Data2[4] < BollingerBand(Volume of Data2,21,-2)[4] (p.55). Read as: volume 2 days ago above its lower band AND (3 or 4 days ago below its lower band).",
              "X|Short Exit: BarsSinceEntry = 2 (p.55).",
              "F|Orders (R4 #264 (2), lane K67): the p.55 code states no fill. Default: entries, reversals and the 10-bar / 2-bar time exits fill at the close of the signal bar, the reading that reproduces both printed summaries (Figs 4.5 and 4.6b). Option p.fill = 1: the next morning's open (the earlier reading, taken from the put/call system of p.10). Opposite signal reverses; same-direction signal while in position ignored. Data2 = the traded ETF's own volume."],
            "Book: Fig 4.5 QQQ 03/10/1999-09/24/2001 24 trades 67% net 32.38 points; Fig 4.6b SPY 02/03/1993-09/24/2001 84 trades 71% net 67.95 points (p.52-53). Fig 4.8 (QQQ traded on combined QQQ+SPY volume) is not coded. India: NIFTY 50 index volume (where the vault has volume).",
            claim("84", "71%", "0.81 SPY points (net 67.95)", "9 bars winners / 9 bars losers", "SPY daily 02/03/1993-09/24/2001, Fig 4.6b p.53")) },
        StrategyDef { needs_series: &[PCR], ..mk("phbt_pc_bb_long", "CBOE equity put/call Bollinger buy (15-day hold)", "Ch. 1 · The CBOE Equity Put/Call Ratio", "Long",
            Status::Live,
            &["E|Long Entry: Close < BollingerBand(Close,21,2) and Close[1] > BollingerBand(Close,21,2)[1] or Close[2] > BollingerBand(Close,21,2)[2] or Close[3] > BollingerBand(Close,21,2)[3] (p.14; Close = the put/call ratio)", "E|\"The buy signal occurs at the closing price on January 10th. Therefore, you implement your buy order on the following morning's opening price.\" (p.9)", "X|Long Exit: BarsSinceEntry=15 (p.14); \"hold the Nasdaq Composite for 15 days\" (p.8)",
              "F|[reading] The put/call close is below its upper band today AND it closed above the band on at least one of the 3 prior days (the case study p.9-10: 'crossed back below the upper band ... after a 55 percent number occurred the prior day'); a strict AND-before-OR parse of the printed line would fire on any day 2-3 days after a close above the band.",
              "F|[reading] The 15 days count from the signal day: out at the close of the 15th trading day after it (Feb 16 2000 signal -> exit March 9 at the close, 'held for the 15 trading days', p.10). A buy signal while long is ignored ('stay with the signal', p.10). Bollinger = 21-day simple average +/- 2 population standard deviations of the ratio.",
              "F|[Indian application, lane I1] Put/call = NSE stock options (OPTSTK) put contracts traded / call contracts traded that day, all stocks summed, from the NSE F&O bhavcopy (NSE stock options from July 2001); traded on the NSE index at the next open."],
            "Indian application of a US-market rule (lane I1, 13 Nov 2026): the book read the CBOE equity put/call ratio (CBOE equity options, volume puts / calls) and traded the Nasdaq Composite; India uses the NSE stock-option put/call volume ratio from the NSE F&O bhavcopy and trades NSE indices. The Bollinger test is scale-free, so 21 / 2 stay. Book Fig 1.7 p.13 (with a 50-day MA filter whose exact rule is not printed): Nasdaq Composite 01/02/1990-09/21/2001, 114 trades, 70%, net 3532.37 points; p.8: 89 buy signals since 1990, 73% profitable (no filter stated). The printed short side (p.14) contradicts the text (exit after 2 bars vs 'eight trading days' on p.8, +2 band instead of -2) and is not coded, so a sell signal does not end a long here. The p.13-14 advice to exit a trade not profitable after five days is prose, not in the printed code, and is not applied.", None) },
        StrategyDef { needs_series: &[CBOE_PCR], ..mk("phbt_pc_weekly80", "Weekly equity put/call > 80% buy, 10-week minimum, 10-week MA exit", "Ch. 1 · The CBOE Equity Put/Call Ratio", "Long", Status::Live,
            &["E|\"when the weekly equity put/call ratio finished over 80 percent on a given week\" (p.15)", "E|\"Once the market confirms this with a technical breakout as defined by a weekly close above the high of five weeks ago, you should buy\" (p.15)", "X|\"You hold this trade for 10 weeks at a minimum ... then trail with a 10-week moving average so that any weekly close in the Nasdaq Composite under the 10-week average after the first 10 weeks have passed will take you out\" (p.15)",
              "F|Unstated choices (4): (1) weekly ratio = the last daily ratio of the Monday-Friday week, as on a weekly chart; (2) the confirmation window is not stated: after a week above the level the buy stays pending until the first weekly close above the high of the week five weeks earlier (the same week counts); (3) fills at the next session's open, because the day's ratio is published after the close (next_open = 0 fills at that week's close, as the book's list does); (4) readings while long are ignored.",
              "F|Data: Cboe equity put/call volumes (put / call), 17 October 2003 to 4 October 2019, from Cboe's two published files; where they overlap the current file is used (they differ by up to 0.15 on a day). No new signal can arise outside those dates. The book's 1990-2001 trades cannot be compared."],
            "Book trade list Fig 1.8/1.10 p.15-17 (Nasdaq weekly 1990-2001): 8 trades, 7 winners; e.g. buy 11/16/90 350.85 -> 5/17/91 481.37. The data here starts after that window. The book traded the Nasdaq Composite.", claim("8", "88% (7/8)", "", "", "Nasdaq Composite weekly 07/30/1982-09/21/2001, Fig 1.10 p.17")) },
        StrategyDef { needs_series: &[CBOE_PCR], ..mk("phbt_pc_8040", "Equity put/call 80% buy / 40% sell with 5-day price confirmation", "Ch. 1 · The CBOE Equity Put/Call Ratio", "Long/Short", Status::Live,
            &["E|\"if we buy when the CBOE equity put/call ratio reaches 80 percent, followed within the next 10 days or less by a close above the highs of five trading days earlier\" (p.5); \"Similarly, we will look for sell signals at the 40 percent mark, confirmed by a close less than the lower of five days previously\" (p.5)", "X|Exit not stated: a trade is closed by the opposite signal (and at the first open after the put/call data end).", "F|Unstated choices (4): (1) exit by the opposite signal; (2) the 10-day window is printed for the buy only and is mirrored for the sell; (3) the reading day itself may confirm; (4) fills at the next open. A signal in the direction already held is ignored.", "F|Data: Cboe equity put/call volume ratio (put / call), 17 October 2003 to 4 October 2019; no new signal outside those dates. The book tests end in 2001, so no trade can be compared. US markets; the book trades the Nasdaq Composite, other charted markets are a declared application."],
            "Book Fig 1.2 p.6 (Nasdaq Composite 1990-2001): 334 trades, 54% profitable, net 1555.96 points, average 3 bars in winners and in losers. Three-bar trades point to another exit the book does not print, so this list is not the book's.", None) },
        StrategyDef { needs_series: &[CBOE_PCR], ..mk("phbt_pc_bb", "Equity put/call Bollinger system, long and short", "Ch. 1 · The CBOE Equity Put/Call Ratio", "Long/Short", Status::Live,
            &["E|Long Entry: Close < BollingerBand(Close,21,2) and Close[1] > BollingerBand(Close,21,2)[1] or Close[2] > ... [2] or Close[3] > ... [3] (p.14; Close = the put/call ratio)", "E|\"A close below the lower Bollinger Band and a return back above it suggests a sell signal\" (p.7). \"You implement your buy order on the following morning's opening price\" (p.9).", "X|Long: BarsSinceEntry=15; short: BarsSinceEntry=2 (program p.14; the text on p.8 says 8 days for sells, option hold_short); or reversed by an opposite signal (p.8).", "F|[reading] Long = the ratio is below its upper band today and closed above it on at least one of the 3 days before. The printed short line uses the same \"2\" band, mixes AND and OR without brackets and has no condition for today, so it cannot be run as written: the short is coded as the mirror of the long on the lower band.", "F|[reading] Holding days count from the signal day and the exit is at that day's close. Entries fill at the next open. A signal in the direction already held is ignored. Band = 21-day average plus and minus 2 population standard deviations.", "F|Options, off: ma_filter = long only above and short only below the 50-day average of the market (p.11-13; the book does not print the exact filter rule); stop5 = out at the close once unprofitable 5 or more days after the signal, then no new signal until 15 days after it (p.14).", "F|Data: Cboe equity put/call volume ratio (put / call), 17 October 2003 to 4 October 2019; no new signal outside those dates. The book tests end in 2001, so no trade can be compared. US markets; the book trades the Nasdaq Composite, other charted markets are a declared application."],
            "Book: p.8 says 89 buy signals since 1990, 73% profitable; Fig 1.7 p.13 (with the 50-day filter) 114 trades, 70%, net 3532.37 Nasdaq points. Neither can be compared: the data here start in 2003.", None) },
        StrategyDef { needs_series: &[CBOE_PCR], ..mk("phbt_pc_up1", "Market up over 1% with equity put/call 0.67 or higher", "Ch. 1 · The CBOE Equity Put/Call Ratio", "Long", Status::Live,
            &["E|\"if the market rallies by more than 1 percent on a given day, yet the CBOE equity put/call ratio is 67 percent or greater\" (p.21): buy", "X|Exit not stated: out at the close of the 15th trading day after the signal, the holding time the chapter prints for put/call buys (p.8).", "F|Unstated choices (2): (1) the 15-day exit; (2) fills at the next open. Signals while long are ignored.", "F|Data: Cboe equity put/call volume ratio (put / call), 17 October 2003 to 4 October 2019; no new signal outside those dates. The book tests end in 2001, so no trade can be compared. US markets; the book trades the Nasdaq Composite, other charted markets are a declared application."],
            "Book Fig 1.15 p.21: 14 trades, 57% profitable, net 908.73 Nasdaq points, average 16 bars in winners and 7 in losers, so the exit used here is not the book's.", None) },
        StrategyDef { needs_series: &[CBOE_PCR], ..mk("phbt_pc_ma10_60", "10-day average equity put/call rising above 60%", "Ch. 1 · The CBOE Equity Put/Call Ratio", "Long", Status::Live,
            &["E|\"the 10-day moving average of the CBOE equity put/call ratio rising above 60 percent ... you should buy at the next morning's open\" (p.24)", "X|Exit not stated: out at the close of the 15th trading day after the signal, the holding time the chapter prints for put/call buys (p.8).", "F|Unstated choice (1): the 15-day exit. Signals while long are ignored.", "F|Data: Cboe equity put/call volume ratio (put / call), 17 October 2003 to 4 October 2019; no new signal outside those dates. The book tests end in 2001, so no trade can be compared. US markets; the book trades the Nasdaq Composite, other charted markets are a declared application."],
            "Book Table 1.2 p.26 gives the Dow's gain 1 to 12 months after four signals of the 1990s; it is a statistic, not a trade list.", None) },
        mk("phbt_rydex_bb", "Rydex (Nova+OTC)/Ursa ratio Bollinger system", "Ch. 2 · Rydex mutual fund flows", "Long/Short",
            Status::NeedsData("Rydex Nova, OTC and Ursa fund asset totals, daily (not in the vault; no Indian equivalent)"),
            &["E|Buy if the RYDEX (Nova+OTC)/Ursa ratio has a close below the lower 21-day Bollinger Band (-2 sd) followed by a close back above it (p.29)", "X|Hold 30 days, or close if unprofitable after five trading days, or on a sell signal (p.29)", "E|Sell on a close above the upper band (+2 sd) followed by a close back below (p.29)", "X|Hold the short 15 days, or close if unprofitable after five days, or on a new buy signal (p.29)"],
            "Book Fig 2.2 p.29: Nasdaq Composite 03/18/1994-09/24/2001, 73 trades, 51%, net 1474.89.", claim("73", "51%", "20.20 Nasdaq points", "9 / 7 bars", "Nasdaq daily 03/18/1994-09/24/2001, Fig 2.2 p.29")),
        mk("phbt_ii_bb", "Investors Intelligence bulls, 21-week Bollinger", "Ch. 5 · Surveys", "Long/Short",
            Status::NeedsData("Investors Intelligence weekly % bulls (subscription data, not in the vault)"),
            &["E|Buy on a close under the lower 21-period (weekly) Bollinger Band; exit after 50 weeks (p.61)", "E|Sell after a cross over the upper 21-week band followed by a cross back below; hold bearish trades seven weeks (p.61)"],
            "Book Fig 5.3 p.63: DJIA weekly 01/09/1970-09/21/2001, 59 trades, 58%, net 5806 points. The cross-back condition for buys is not restated; read as for Rydex.", None),
        mk("phbt_ii_cross", "Investors Intelligence bulls cross under bears", "Ch. 5 · Surveys", "Long",
            Status::NeedsData("Investors Intelligence weekly % bulls and % bears (not in the vault)"),
            &["E|\"Buy when the Percentage of Bulls crosses under the percentage of bears\" (p.63)", "X|\"exit the bullish position when the percentage of bulls becomes greater than 2.5 times the size of the percentage of bears\" (p.63)"],
            "Book Fig 5.4 p.63: DJIA weekly 01/09/1970-09/21/2001, 25 trades, 72%, net 5026 points.", None),
        mk("phbt_consensus_bb", "Consensus Inc. bulls, 21-week Bollinger (1.5 / -2 sd)", "Ch. 5 · Surveys", "Long/Short",
            Status::NeedsData("Consensus Inc. weekly % bullish (not in the vault)"),
            &["E|Long Entry: Close > Average(close,20) and close of Data2[1] < BollingerBand(close,21,-2)[1] and close of Data2 > BollingerBand(close,21,-2) (p.65)", "X|Long Exit: BarsSinceEntry=39 (p.65)", "E|Short Entry: Close < Average(close,20) and close of Data2[1] > BollingerBand(close,21,1.5)[1] and close of Data2 < BollingerBand(close,21,1.5) (p.65)", "X|Short Exit: BarsSinceEntry=2 (p.65)"],
            "Book Fig 5.6 p.66: DJIA weekly 07/22/1983-09/07/2001, 30 trades, 57%, net 4843.70.", None),
        mk("phbt_surveys_other", "AAII, Market Vane and composite survey Bollinger systems", "Ch. 5 · Surveys", "Long/Short",
            Status::NotTestable("results only (Figs 5.8, 5.10, 5.12); band widths and holding periods are given only as \"26 to 52 weeks\" / \"two weeks\" / \"seven weeks\" ranges (p.70)"),
            &["E|Bollinger band signals on AAII / Market Vane / averaged % bulls (p.67-70)", "X|\"Bullish trades produce better trades with longer holding periods of 26 to 52 weeks, while bearish trades generally have a short rope of two weeks except for the AAII survey, where they were allowed to be held just seven weeks\" (p.69-70)"],
            "Seen; not a complete rule.", None),
        StrategyDef { needs_series: &["BENCH.C"], ..mk("phbt_rs_lines", "Relative strength 5/10/20/50-week line alignment", "Ch. 9 · Relative strength", "Long",
            Status::Live,
            &["F|RS = stock close / Nasdaq Composite (or S&P 500) close: \"I track the Relative Strength of a stock versus a broad market index (usually the Nasdaq Composite or the S&P 500 Index)\" (p.129); smoothed with 5, 10, 20 and 50-week simple averages (p.129-130)",
              "E|\"we want to see the 5-week RS line above the 10-week RS line, which is above the 20-week RS line, and the 20-week RS line should also be above the 50-week RS line. In this example the 20-week RS line is last to move in line, and when it does by crossing above the 50-week RS line, QCOM receives a new RS buy signal ... on the week ending April 2, 1999, when the stock closed at 17.125\" (p.130-131)",
              "X|\"The breakdown point in this case is signaled by the first cross of a fast RS line under a slower RS line ... on the week ending February 11, 2000, at a price of 132.000\" (p.132)"],
            RS_NOTE, None) },
        mk("phbt_judgement", "Other indicators in the book (seen, not testable)", "Ch. 1-12", "Long/Short",
            Status::NotTestable("no complete exit or the rule is judgement: put/call 80/40 levels (no exit, p.5), total put/call > 1.00 held 'X days' (p.19), rally-day put/call (no exit, p.21), 10/21-day put/call MA cross 'after reaching a past historical extreme' (p.24), 10-day put/call > 60% (forward returns only, p.25-26), Nasdaq/NYSE and Nasdaq/Dow volume ratios (no exit, p.55-57), historical-volatility V-reversals at chart-chosen levels (p.46-48), ADX exits 'if it goes flat' (p.80-82), Elephant Trunk 'extension in price' (p.85), Moving Average Envelopes (no exit, p.102-108), Momentum Divergence indicator (indicator code only, strategy rules not printed, p.109-127), options and money management chapters 10-12"),
            &["F|See the README for page references."], "Seen and classified; see library/phbt/README.md.", None),
    ]
}

const RS_NOTE: &str = "[Declared readings] Weekly bars (Monday-Friday weeks built from the daily rows; the week's last close). RS = the week's close / the S&P 500's close that week, the book's own alternative to the Nasdaq Composite (p.129; the vault has no Nasdaq Composite); Indian instruments use NIFTY 50, a labelled benchmark swap. RS lines = 5, 10, 20 and 50-week simple averages of RS: the worked example and Figures 9.1-9.3 are weekly ('5-week RS line', 'week ending'), while the p.129 overview says '5, 10, 20, and 50-day'; the example is followed. Buy at the week's close when the four lines first stand in order (5 > 10 > 20 > 50) after a week in which they did not; sell at the week's close on the first week a faster line is below a slower one. Long only, one position, no stop (the book gives none). The S&P 500 is the second series on the traded symbol's dates (decision #223); runs with more than 5% carried bars are withheld. The book applies it to stocks (QCOM 1996-2000) and says any two investment vehicles can be compared (p.129), so US/India indices, ETFs and stocks run as a declared application; the S&P 500 and SPY (NIFTY 50) are not run against themselves (decision #225). A week ends when the next daily bar starts a new week (as in this book's other weekly cards), so on the last bar of the data the week still counts as open. No performance table is printed.";

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "phbt_vix_bb" => ("phbt_vix", "Headley VIX timing", "21-day Bollinger, 5/10-day lag"),
        "phbt_vix_bb_macd" => ("phbt_vix", "Headley VIX timing", "with MACD trend filter"),
        "phbt_vix_bb_weekly" => ("phbt_vix", "Headley VIX timing", "weekly 20/1 Bollinger, price confirmation"),
        "phbt_vix45_weekly" => ("phbt_vix", "Headley VIX timing", "weekly VIX > 45, 35-week hold"),
        "phbt_accel_daily" => ("phbt_accel", "Acceleration Bands", "daily"),
        "phbt_accel_weekly" => ("phbt_accel", "Acceleration Bands", "weekly"),
        "phbt_accel_monthly" => ("phbt_accel", "Acceleration Bands", "monthly"),
        "phbt_volume_bb" => ("phbt_volume", "Volume Bollinger", "QQQ / SPY own volume"),
        "phbt_pc_bb_long" | "phbt_pc_weekly80" | "phbt_pc_8040" | "phbt_pc_bb" | "phbt_pc_up1" | "phbt_pc_ma10_60" => ("phbt_pc", "Put/call ratio", match id {
            "phbt_pc_bb_long" => "daily Bollinger buy", "phbt_pc_weekly80" => "weekly > 80%", "phbt_pc_8040" => "daily 80% / 40%",
            "phbt_pc_bb" => "daily Bollinger long and short", "phbt_pc_up1" => "up day with high ratio", _ => "10-day average above 60%" }),
        "phbt_rydex_bb" => ("phbt_flows", "Rydex flows", "Bollinger"),
        "phbt_ii_bb" | "phbt_ii_cross" | "phbt_consensus_bb" | "phbt_surveys_other" => ("phbt_surveys", "Sentiment surveys", match id {
            "phbt_ii_bb" => "Investors Intelligence Bollinger", "phbt_ii_cross" => "II bulls/bears cross", "phbt_consensus_bb" => "Consensus Bollinger", _ => "AAII / Market Vane / composite" }),
        "phbt_rs_lines" => ("phbt_rs", "Relative strength", "5/10/20/50-week lines"),
        "phbt_judgement" => ("phbt_other", "Other indicators", "not testable"),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        "phbt_rs_lines" => Some(vec![]),
        "phbt_vix_bb" | "phbt_vix_bb_macd" => Some(vec![
            p("bb_n", "VIX Bollinger length", 21., 10., 40., 1.), p("bb_k", "VIX Bollinger standard deviations", 2., 1., 3., 0.25),
            p("ma_n", "Index confirmation SMA", 10., 5., 30., 1.), p("lag_long", "Buy lag after the VIX close back inside (bars)", 5., 0., 15., 1.),
            p("lag_short", "Sell lag after the VIX close back inside (bars)", 10., 0., 20., 1.), p("hold", "Exit if unprofitable exactly N bars after entry", 5., 2., 15., 1.),
            p("src", "Volatility index: 0 = server VIX, 1 = VXO_OHLC (book's OEX VIX)", 0., 0., 1., 1.), p("side", "0 long and short (book), 1 long only, -1 short only", 0., -1., 1., 1.),
        ]),
        "phbt_vix_bb_weekly" => Some(vec![
            p("hold", "Short exit at the close N weeks after the sell signal", 3., 1., 8., 1.),
            p("next_open", "Signal fills: 1 = next day's open (default), 0 = fills at the signal close - not tradable", 1., 0., 1., 1.),
        ]),
        "phbt_vix45_weekly" => Some(vec![
            p("level", "VIX level", 45., 30., 60., 1.), p("hold", "Holding period (weeks)", 35., 5., 52., 1.),
            p("basis", "0 = weekly high above level (book's examples), 1 = weekly close", 0., 0., 1., 1.),
            p("src", "Volatility index: 0 = server VIX, 1 = VXO_OHLC (book's OEX VIX)", 0., 0., 1., 1.),
            p("daily_days", "0 = weekly signal (this book); above 0 = daily spike, held this many trading days (Benning p.451 says 30)", 0., 0., 60., 1.),
        ]),
        "phbt_accel_daily" | "phbt_accel_weekly" | "phbt_accel_monthly" => Some(vec![
            p("len", "Band average length (bars)", 20., 10., 40., 1.), p("factor", "Band width factor", 2., 1., 4., 0.5),
            p("confirm", "Consecutive closes above the upper band", 2., 1., 4., 1.),
        ]),
        "phbt_pc_8040" => Some(vec![
            p("buy_level", "Buy setup: put/call at or above", 0.8, 0.6, 1.2, 0.01), p("sell_level", "Sell setup: put/call at or below", 0.4, 0.2, 0.6, 0.01),
            p("window", "Days allowed for the price confirmation", 10., 1., 20., 1.), p("look", "Close beyond the high/low N days ago", 5., 1., 10., 1.),
        ]),
        "phbt_pc_bb" => Some(vec![
            p("bb_n", "Put/call Bollinger length", 21., 10., 40., 1.), p("bb_k", "Put/call Bollinger standard deviations", 2., 1., 3., 0.25),
            p("hold", "Long exit: trading days after the signal", 15., 2., 30., 1.), p("hold_short", "Short exit: trading days after the signal (text: 8)", 2., 1., 15., 1.),
            p("ma_filter", "1 = 50-day average trend filter", 0., 0., 1., 1.), p("stop5", "1 = out when unprofitable after 5 days, pause to day 15", 0., 0., 1., 1.),
        ]),
        "phbt_pc_up1" => Some(vec![
            p("up_pct", "Market up more than (%)", 1., 0.5, 3., 0.25), p("level", "Put/call at or above", 0.67, 0.5, 1., 0.01),
            p("hold", "Exit at the close N trading days after the signal day", 15., 2., 30., 1.),
        ]),
        "phbt_pc_ma10_60" => Some(vec![
            p("avg_n", "Put/call average length", 10., 5., 21., 1.), p("level", "Average rises above", 0.6, 0.45, 0.9, 0.01),
            p("hold", "Exit at the close N trading days after the signal day", 15., 2., 30., 1.),
        ]),
        "phbt_pc_weekly80" => Some(vec![
            p("level", "Weekly equity put/call ratio above", 0.8, 0.6, 1.2, 0.01), p("look", "Close above the high N weeks ago", 5., 1., 10., 1.),
            p("hold", "Minimum holding period (weeks)", 10., 1., 26., 1.), p("ma_n", "Exit moving average (weeks)", 10., 5., 30., 1.),
            p("next_open", "Fills: 1 = next open, 0 = the week's close (book's list)", 1., 0., 1., 1.),
        ]),
        "phbt_pc_bb_long" => Some(vec![
            p("bb_n", "Put/call Bollinger length", 21., 10., 40., 1.), p("bb_k", "Put/call Bollinger standard deviations", 2., 1., 3., 0.25),
            p("hold", "Exit at the close N trading days after the signal day", 15., 2., 30., 1.),
        ]),
        "phbt_volume_bb" => Some(vec![
            p("bb_n", "Volume Bollinger length", 21., 10., 40., 1.), p("bb_k", "Volume Bollinger standard deviations", 2., 1., 3., 0.25),
            p("hold_long", "Long exit: BarsSinceEntry", 10., 2., 20., 1.), p("hold_short", "Short exit: BarsSinceEntry", 2., 1., 10., 1.),
            p("side", "0 long and short (book), 1 long only, -1 short only", 0., -1., 1., 1.),
            p("fill", "Fills: 0 = at the signal bar's close (fits Figs 4.5/4.6b; default), 1 = at the next open (option)", 0., 0., 1., 1.),
        ]),
        _ => None,
    }
}

/// Bollinger band (mean +/- k x population sd) over n bars; NaN if any value in the window is NaN.
pub(crate) fn bands(v: &[f64], n: usize, k: f64) -> (Vec<f64>, Vec<f64>) {
    let m = sma(v, n);
    let mut up = vec![f64::NAN; v.len()];
    let mut lo = vec![f64::NAN; v.len()];
    for i in 0..v.len() {
        if !m[i].is_finite() { continue; }
        let w = &v[i + 1 - n..=i];
        let sd = (w.iter().map(|x| (x - m[i]).powi(2)).sum::<f64>() / n as f64).sqrt();
        up[i] = m[i] + k * sd;
        lo[i] = m[i] - k * sd;
    }
    (up, lo)
}

/// MACD(12,26) minus its 9-bar signal line (p.109); both averages start at the first bar.
fn macd_hist(c: &[f64]) -> Vec<f64> {
    let ema = |v: &[f64], n: f64| { let mut e = v.first().copied().unwrap_or(0.); v.iter().map(|z| { e += 2. / (n + 1.) * (z - e); e }).collect::<Vec<_>>() };
    let line: Vec<f64> = ema(c, 12.).iter().zip(ema(c, 26.)).map(|(a, b)| a - b).collect();
    line.iter().zip(ema(&line, 9.)).map(|(a, s)| a - s).collect()
}

/// Last day of the Cboe equity put/call series.
const PCR_END: &str = "2019-10-04";

/// Daily put/call cards (Ch. 1): signal on the close of bar i, fill at the open of i + 1. `v[past + i]` = ratio of bar i.
fn pc_daily(id: &str, x: &Ctx, v: &[f64], past: usize, from: usize, to: usize, g: &dyn Fn(&str) -> f64, out: &mut Vec<Trade>) {
    let u = |k: &str| g(k).round().max(0.) as usize;
    let (up, lo, avg) = match id {
        "phbt_pc_bb" => { let (a, b) = bands(v, u("bb_n").max(2), g("bb_k")); (a, b, vec![]) }
        "phbt_pc_ma10_60" => (vec![], vec![], sma(v, u("avg_n").max(1))),
        _ => (vec![], vec![], vec![]),
    };
    let ma50 = if id == "phbt_pc_bb" && g("ma_filter") >= 0.5 { sma(&x.c, 50) } else { vec![] };
    let stop5 = id == "phbt_pc_bb" && g("stop5") >= 0.5;
    let mut cur: Option<Trade> = None;
    // phbt_pc_8040: last bar with a buy / sell reading that has not yet been confirmed; stop5: no signal before `resume`
    let (mut buy_at, mut sell_at, mut resume): (Option<usize>, Option<usize>, usize) = (None, None, 0);
    for i in from..=to {
        let r = v[past + i];
        if let Some(t) = cur.as_ref() {
            let held = i - t.signal_i;
            let hold = match id { "phbt_pc_8040" => usize::MAX, "phbt_pc_bb" if t.dir < 0. => u("hold_short").max(1), _ => u("hold").max(1) };
            if held == hold {
                out.push(close_t(cur.take().unwrap(), i, x.c[i], i, "time exit, days after the signal"));
            } else if stop5 && held >= 5 && t.dir * (x.c[i] - t.legs[0].px) < 0. {
                resume = t.signal_i + 15;
                out.push(close_t(cur.take().unwrap(), i, x.c[i], i, "unprofitable 5 or more days after the signal"));
            }
        }
        if i == to { break; }
        if id == "phbt_pc_8040" && x.r[i].date.as_str() > PCR_END {
            if let Some(t) = cur.take() { out.push(close_t(t, i + 1, x.o[i + 1], i, "put/call data ended")); }
            continue;
        }
        let dir = match id {
            "phbt_pc_8040" => {
                if r >= g("buy_level") { buy_at = Some(i); }
                if r <= g("sell_level") { sell_at = Some(i); }
                let (w, n) = (u("window"), u("look").max(1));
                if i < n { continue; }
                let long = buy_at.is_some_and(|a| i - a <= w) && x.c[i] > x.h[i - n];
                let short = sell_at.is_some_and(|a| i - a <= w) && x.c[i] < x.l[i - n];
                if long { buy_at = None; 1. } else if short { sell_at = None; -1. } else { continue }
            }
            "phbt_pc_bb" => {
                if past + i < 3 { continue; }
                let k = past + i;
                if r < up[k] && (1..=3).any(|d| v[k - d] > up[k - d]) { 1. }
                else if r > lo[k] && (1..=3).any(|d| v[k - d] < lo[k - d]) { -1. }
                else { continue }
            }
            "phbt_pc_up1" => {
                if i == 0 || !(x.c[i] > x.c[i - 1] * (1. + g("up_pct") / 100.) && r >= g("level")) { continue; }
                1.
            }
            _ => {
                let k = past + i;
                if k == 0 || !(avg[k] > g("level") && avg[k - 1] <= g("level")) { continue; }
                1.
            }
        };
        if i < resume || (!ma50.is_empty() && !(dir * (x.c[i] - ma50[i]) > 0.)) { continue; }
        if cur.as_ref().is_some_and(|t| t.dir == dir) { continue; }
        if let Some(t) = cur.take() { out.push(close_t(t, i + 1, x.o[i + 1], i, "reversed by an opposite put/call signal")); }
        let mut t = open_t(dir, i + 1, x.o[i + 1], "open");
        t.signal_i = i;
        cur = Some(t);
    }
    finish(out, cur, x, to);
}

/// Days since 1970-01-01 for "YYYY-MM-DD" (proleptic Gregorian).
fn days(d: &str) -> i64 {
    let (y, m, dd): (i64, i64, i64) = (d[0..4].parse().unwrap_or(0), d[5..7].parse().unwrap_or(1), d[8..10].parse().unwrap_or(1));
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + dd - 1;
    era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
}

/// Period key per bar: 0 daily (bar index), 1 Monday-Friday week, 2 calendar month.
fn key(x: &Ctx, i: usize, tf: u8) -> i64 {
    let d = &x.r[i].date;
    match tf { 0 => i as i64, 1 => (days(d) + 3).div_euclid(7), _ => d[0..4].parse::<i64>().unwrap_or(0) * 12 + d[5..7].parse::<i64>().unwrap_or(0) }
}

/// Last daily bar of each completed period (the final bar of the data is never a period end: its period may continue).
fn period_ends(x: &Ctx, tf: u8) -> Vec<usize> {
    (0..x.r.len().saturating_sub(1)).filter(|&i| key(x, i, tf) != key(x, i + 1, tf)).collect()
}

fn open_t(dir: f64, i: usize, px: f64, kind: &'static str) -> Trade {
    Trade { dir, legs: vec![Leg { i, px, w: 1. }], exit_i: i, exit_px: px, reason: String::new(), entry_kind: kind, signal_i: i, open: false, exits: vec![] }
}
fn close_t(mut t: Trade, i: usize, px: f64, sig: usize, reason: &str) -> Trade {
    t.exit_i = i; t.exit_px = px; t.signal_i = sig; t.reason = reason.into(); t
}
fn finish(out: &mut Vec<Trade>, cur: Option<Trade>, x: &Ctx, to: usize) {
    if let Some(t) = cur {
        let mut t = close_t(t, to, x.c[to], to, "open");
        t.open = true;
        out.push(t);
    }
}

/// Headley RS lines (p.129-132) on weekly closes against `m` (the market close on the traded dates).
pub fn rs_lines(x: &Ctx, m: &[f64], from: usize, to: usize) -> Vec<Trade> {
    let s0 = crate::second::run_start(&[m], from);
    let ends: Vec<usize> = period_ends(x, 1).into_iter().filter(|&e| e >= s0 && e <= to).collect();
    let rs: Vec<f64> = ends.iter().map(|&e| x.c[e] / m[e]).collect();
    let l: Vec<Vec<f64>> = [5, 10, 20, 50].iter().map(|&n| sma(&rs, n)).collect();
    let fin = |k: usize| l.iter().all(|v| v[k].is_finite());
    let aligned = |k: usize| fin(k) && l[0][k] > l[1][k] && l[1][k] > l[2][k] && l[2][k] > l[3][k];
    let broken = |k: usize| fin(k) && (0..4).any(|a| (a + 1..4).any(|b| l[a][k] < l[b][k]));
    let (mut out, mut cur) = (vec![], None::<Trade>);
    for (k, &e) in ends.iter().enumerate().filter(|(_, &e)| e >= from) {
        match cur.take() {
            Some(t) if broken(k) => out.push(close_t(t, e, x.c[e], e, "a faster RS line crossed under a slower one")),
            Some(t) => cur = Some(t),
            None if k >= 1 && aligned(k) && fin(k - 1) && !aligned(k - 1) => cur = Some(open_t(1., e, x.c[e], "close")),
            None => {}
        }
    }
    finish(&mut out, cur, x, to);
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let mut out = run_trades(id, x, from, to, p)?;
    crate::books::relabel::apply(&mut out, p, params(id), &[("exactly 5 bars after entry", "exactly {hold} bars after entry"), ("35 weeks after the buy", "{hold} weeks after the buy"), ("3 weeks after the sell signal", "{hold} weeks after the sell signal"), ("(15 days after the signal)", "({hold} days after the signal)")]);
    for t in &mut out { t.reason = t.reason.replace(" 1 weeks ", " 1 week "); }
    Some(out)
}

fn run_trades(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let schema = params(id)?;
    if from > to || to >= x.r.len() { return None; }
    if id == "phbt_rs_lines" { return Some(x.series("BENCH.C").map_or(vec![], |m| rs_lines(x, m, from, to))); }
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let u = |k: &str| g(k).round().max(0.) as usize;
    let vol_name = |field: &str| if g("src") >= 0.5 { format!("VXO_OHLC.{field}") } else { format!("VIX.{field}") };
    let mut out = vec![];
    match id {
        "phbt_vix_bb" | "phbt_vix_bb_macd" => {
            let Some((past, v)) = super::history(x, &[&vol_name("Close")]) else { return Some(out) }; // R4 #933
            let v = &v[0];
            let (bn, ma_n, ll, ls, hold) = (u("bb_n").max(2), u("ma_n").max(1), u("lag_long"), u("lag_short"), u("hold").max(1));
            let side = g("side").round();
            let (up, lo) = bands(v, bn, g("bb_k"));
            let ma = sma(&x.c, ma_n);
            let hist = if id == "phbt_vix_bb_macd" { macd_hist(&x.c) } else { vec![] };
            let mut cur: Option<Trade> = None;
            for i in from.max(ll.max(ls) + 1)..=to {
                if let Some(t) = cur.as_ref() {
                    let e = t.legs[0].i;
                    if i - e == hold && t.dir * (x.c[i] - x.c[e]) < 0. {
                        out.push(close_t(cur.take().unwrap(), i, x.c[i], i, "unprofitable exactly 5 bars after entry"));
                    }
                }
                let (a, b) = (past + i - ll, past + i - ls);
                let long = x.c[i] > ma[i] && v[a] < up[a] && v[a - 1] > up[a - 1];
                let short = x.c[i] < ma[i] && v[b] > lo[b] && v[b - 1] < lo[b - 1];
                let dir = if long { 1. } else if short { -1. } else { continue };
                if !hist.is_empty() && !(dir * hist[i] > 0.) { continue; } // MACD filter card
                if cur.as_ref().is_some_and(|t| t.dir == dir) { continue; }
                if let Some(t) = cur.take() {
                    out.push(close_t(t, i, x.c[i], i, if dir > 0. { "reversed by a VIX buy signal" } else { "reversed by a VIX sell signal" }));
                }
                if i < to && (side == 0. || side == dir) { cur = Some(open_t(dir, i, x.c[i], "close")); }
            }
            finish(&mut out, cur, x, to);
        }
        "phbt_pc_weekly80" => {
            let Some(v) = x.series(CBOE_PCR) else { return Some(out) };
            let ends = period_ends(x, 1);
            let (mut wc, mut wh, mut wv) = (vec![], vec![], vec![]);
            let mut s = 0;
            for &e in &ends {
                wc.push(x.c[e]);
                wh.push(x.h[s..=e].iter().copied().fold(f64::NEG_INFINITY, f64::max));
                wv.push(v[s..=e].iter().rev().copied().find(|z| z.is_finite()).unwrap_or(f64::NAN));
                s = e + 1;
            }
            let (look, hold, ma, next) = (u("look").max(1), u("hold"), sma(&wc, u("ma_n").max(1)), g("next_open") >= 0.5);
            let fill = |e: usize| if next { (e + 1, x.o[e + 1], "open") } else { (e, x.c[e], "close") };
            let (mut cur, mut armed): (Option<(Trade, usize)>, bool) = (None, false); // trade, signal week
            for (k, &e) in ends.iter().enumerate() {
                if e < from || e + next as usize > to { continue; } // R4 #929: a close fill on `to` is inside the window
                if let Some((_, k0)) = cur {
                    if k - k0 > hold && wc[k] < ma[k] {
                        let (i, px, _) = fill(e);
                        out.push(close_t(cur.take().unwrap().0, i, px, e, "weekly close under the 10-week average"));
                    }
                    continue;
                }
                armed |= wv[k] > g("level");
                if armed && k >= look && wc[k] > wh[k - look] && (next || e < to) {
                    let (i, px, kind) = fill(e);
                    let mut t = open_t(1., i, px, kind);
                    t.signal_i = e;
                    cur = Some((t, k));
                    armed = false;
                }
            }
            finish(&mut out, cur.map(|c| c.0), x, to);
        }
        "phbt_vix_bb_weekly" => {
            let Some(v) = x.series("VXO_OHLC.Close") else { return Some(out) };
            let ends = period_ends(x, 1);
            let (mut wv, mut wh, mut wl) = (vec![], vec![], vec![]);
            let mut s = 0;
            for &e in &ends {
                wv.push(v[s..=e].iter().rev().copied().find(|z| z.is_finite()).unwrap_or(f64::NAN));
                wh.push(x.h[s..=e].iter().copied().fold(f64::NEG_INFINITY, f64::max));
                wl.push(x.l[s..=e].iter().copied().fold(f64::INFINITY, f64::min));
                s = e + 1;
            }
            let (hold, next) = (u("hold").max(1), g("next_open") >= 0.5);
            // R4 #933: the bands also see the index's own weeks before the first traded bar (the first bar's week stays the bars')
            let mut before: Vec<(i64, f64)> = vec![];
            if let (Some((past, h)), Some(m), Some(r)) = (super::history(x, &["VXO_OHLC.Close"]), super::full_series("VXO_OHLC.Close"), x.r.first()) {
                let week = |d: &str| (days(d) + 3).div_euclid(7);
                for (d, &z) in m.keys().take(past).zip(&h[0]).filter(|(d, z)| z.is_finite() && week(d) != week(&r.date)) {
                    match before.last_mut() { Some(b) if b.0 == week(d) => b.1 = z, _ => before.push((week(d), z)) }
                }
            }
            let long_wv: Vec<f64> = before.iter().map(|b| b.1).chain(wv.iter().copied()).collect();
            let (mut up, mut lo) = bands(&long_wv, 20, 1.);
            let (up, lo) = (up.split_off(before.len()), lo.split_off(before.len()));
            let fill = |e: usize| if next { (e + 1, x.o[e + 1], "open") } else { (e, x.c[e], "close") };
            let mut long: Option<Trade> = None;
            let mut shorts: Vec<(Trade, usize)> = vec![]; // trade, signal week
            for (w, &e) in ends.iter().enumerate() {
                if e < from || e > to { continue; }
                while shorts.first().is_some_and(|p| w - p.1 >= hold) {
                    out.push(close_t(shorts.remove(0).0, e, x.c[e], e, "3 weeks after the sell signal"));
                }
                if w == 0 || e >= to { continue; }
                let (buy, sell) = (wv[w - 1] > up[w - 1] && wv[w] <= up[w] && x.c[e] > wh[w - 1],
                                   wv[w - 1] < lo[w - 1] && wv[w] >= lo[w] && x.c[e] < wl[w - 1]);
                if !(buy || sell) { continue; }
                let (i, px, kind) = fill(e);
                let open = |dir| { let mut t = open_t(dir, i, px, kind); t.signal_i = e; t };
                if buy && long.is_none() { long = Some(open(1.)); }
                if sell {
                    if let Some(t) = long.take() { out.push(close_t(t, i, px, e, "sell signal reversal")); }
                    shorts.push((open(-1.), w));
                }
            }
            for t in long.into_iter().chain(shorts.into_iter().map(|p| p.0)) { finish(&mut out, Some(t), x, to); }
        }
        "phbt_vix45_weekly" => {
            let field = if g("basis") >= 0.5 { "Close" } else { "High" };
            let Some(v) = x.series(&vol_name(field)) else { return Some(out) };
            let (level, days) = (g("level"), g("daily_days") as usize);
            let hold = if days > 0 { days } else { u("hold").max(1) };
            let ends = if days > 0 { (0..x.r.len()).collect() } else { period_ends(x, 1) };
            let mut cur: Option<(Trade, usize)> = None; // trade, entry week number in `ends`
            let mut start = 0; // first daily bar of the current week
            for (w, &e) in ends.iter().enumerate() {
                let s = start;
                start = e + 1;
                if e < from || e > to { continue; }
                if let Some((_, k)) = cur.as_ref() {
                    if w - k == hold {
                        let (t, _) = cur.take().unwrap();
                        out.push(close_t(t, e, x.c[e], e, if days > 0 { "holding period over" } else { "35 weeks after the buy" }));
                    }
                }
                let wk = if field == "High" { v[s..=e].iter().copied().filter(|z| z.is_finite()).fold(f64::NAN, f64::max) } else { v[e] };
                if cur.is_none() && e < to && wk > level {
                    cur = Some((open_t(1., e, x.c[e], "close"), w));
                }
            }
            finish(&mut out, cur.map(|c| c.0), x, to);
        }
        "phbt_accel_daily" | "phbt_accel_weekly" | "phbt_accel_monthly" => {
            let tf = match id { "phbt_accel_daily" => 0, "phbt_accel_weekly" => 1, _ => 2 };
            let (len, fac, conf) = (u("len").max(1), g("factor"), u("confirm").max(1));
            let ends = period_ends(x, tf);
            let (mut hs, mut ls, mut cs) = (vec![], vec![], vec![]);
            let mut s = 0;
            for &e in &ends {
                hs.push(x.h[s..=e].iter().copied().fold(f64::NEG_INFINITY, f64::max));
                ls.push(x.l[s..=e].iter().copied().fold(f64::INFINITY, f64::min));
                cs.push(x.c[e]);
                s = e + 1;
            }
            let raw: Vec<f64> = hs.iter().zip(&ls).map(|(&h, &l)| h * (1. + fac * ((((h - l) / ((h + l) / 2.)) * 1000.) * 0.001))).collect();
            let upper = sma(&raw, len);
            let mut cur: Option<Trade> = None;
            for (j, &e) in ends.iter().enumerate() {
                if e < from || e >= to { continue; }
                if cur.is_some() {
                    if cs[j] < upper[j] {
                        out.push(close_t(cur.take().unwrap(), e + 1, x.o[e + 1], e, "close back below the upper Acceleration Band"));
                    }
                } else if j + 1 >= conf && (j + 1 - conf..=j).all(|k| cs[k] > upper[k]) {
                    let mut t = open_t(1., e + 1, x.o[e + 1], "open");
                    t.signal_i = e;
                    cur = Some(t);
                }
            }
            finish(&mut out, cur, x, to);
        }
        "phbt_pc_8040" | "phbt_pc_bb" | "phbt_pc_up1" | "phbt_pc_ma10_60" => {
            let Some((past, y)) = super::history(x, &[CBOE_PCR]) else { return Some(out) };
            pc_daily(id, x, &y[0], past, from, to, &g, &mut out);
        }
        "phbt_pc_bb_long" => {
            let Some((past, y)) = super::history(x, &[PCR]) else { return Some(out) }; // R4 #933
            let v = &y[0];
            let (up, _) = bands(v, u("bb_n").max(2), g("bb_k"));
            let hold = u("hold").max(1);
            let mut cur: Option<Trade> = None;
            for i in from.max(3usize.saturating_sub(past))..=to {
                if let Some(t) = cur.as_ref() {
                    if i - t.signal_i == hold { out.push(close_t(cur.take().unwrap(), i, x.c[i], i, "BarsSinceEntry exit (15 days after the signal)")); }
                }
                if cur.is_some() || i == to { continue; }
                if v[past + i] < up[past + i] && (1..=3).any(|k| v[past + i - k] > up[past + i - k]) {
                    let mut t = open_t(1., i + 1, x.o[i + 1], "open");
                    t.signal_i = i;
                    cur = Some(t);
                }
            }
            finish(&mut out, cur, x, to);
        }
        "phbt_volume_bb" => {
            let v: Vec<f64> = x.r.iter().map(|r| r.volume.filter(|z| *z > 0.).unwrap_or(f64::NAN)).collect();
            let (bn, hl, hsh) = (u("bb_n").max(2), u("hold_long").max(1), u("hold_short").max(1));
            let side = g("side").round();
            let (up, lo) = bands(&v, bn, g("bb_k"));
            let mut cur: Option<Trade> = None;
            // decisions on the close of i; R4 #264 (2), lane K67: filled at that close (default) or at the open of i + 1 (option)
            let nxt = g("fill").round() >= 1.;
            let at = |i: usize| if nxt { (i + 1, x.o[i + 1]) } else { (i, x.c[i]) };
            for i in from.max(4)..if nxt { to } else { to + 1 } {
                if let Some(t) = cur.as_ref() {
                    let hold = if t.dir > 0. { hl } else { hsh };
                    if i - t.legs[0].i == hold {
                        let (j, px) = at(i);
                        out.push(close_t(cur.take().unwrap(), j, px, i, "BarsSinceEntry exit"));
                    }
                }
                let long = v[i] > up[i] && (v[i - 1] < up[i - 1] || v[i - 2] < up[i - 2] || v[i - 3] < up[i - 3]);
                let short = v[i - 2] > lo[i - 2] && (v[i - 3] < lo[i - 3] || v[i - 4] < lo[i - 4]);
                let dir = match (long, short) { (true, false) => 1., (false, true) => -1., _ => continue };
                if cur.as_ref().is_some_and(|t| t.dir == dir) { continue; }
                let (j, px) = at(i);
                if let Some(t) = cur.take() {
                    out.push(close_t(t, j, px, i, "reversed by an opposite volume signal"));
                }
                if side == 0. || side == dir {
                    let mut t = open_t(dir, j, px, if nxt { "open" } else { "close" });
                    t.signal_i = i;
                    cur = Some(t);
                }
            }
            finish(&mut out, cur, x, to);
        }
        _ => return None,
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(n: usize) -> Vec<Row> {
        (0..n).map(|i| {
            let d = days("2020-01-01") + i as i64;
            let (y, m, dd) = civil(d);
            Row { ticker: "T".into(), date: format!("{y:04}-{m:02}-{dd:02}"), open: 100., high: 101., low: 99., close: 100., volume: Some(1000.) }
        }).collect()
    }
    fn civil(z: i64) -> (i64, i64, i64) {
        let z = z + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
        (yoe + era * 400 + if m <= 2 { 1 } else { 0 }, m, d)
    }
    #[test]
    fn pc_up1_needs_the_up_day_and_the_ratio_and_pc_ma10_needs_the_cross() {
        let mut r = rows(40);
        r[20].close = 102.; // +2% with a high ratio on bar 20
        let mut x = Ctx::new(&r, &r, &[]);
        let mut v = vec![0.5; 40];
        v[20] = 1.7; // the 10-day average goes from 0.5 to 0.62 on this bar
        x.extra.insert(CBOE_PCR.into(), v);
        for id in ["phbt_pc_up1", "phbt_pc_ma10_60"] {
            let t = run(id, &x, 0, 39, &Params::new()).unwrap();
            assert_eq!(t.len(), 1, "{id} {t:?}");
            assert_eq!((t[0].legs[0].i, t[0].exit_i), (21, 35), "{id}");
        }
    }
    #[test]
    fn pc_bb_long_buys_next_open_after_a_close_back_under_the_band_and_exits_15_days_after_the_signal() {
        let r = rows(80);
        let mut x = Ctx::new(&r, &r, &[]);
        let mut v: Vec<f64> = (0..80).map(|i| 0.5 + 0.01 * ((i % 3) as f64)).collect();
        v[40] = 1.5; v[41] = 0.5; // above the upper band on bar 40, back under it on bar 41
        x.extra.insert(PCR.into(), v);
        let t = run("phbt_pc_bb_long", &x, 0, 79, &Params::new()).unwrap();
        assert_eq!(t.len(), 1, "{t:?}");
        assert_eq!((t[0].legs[0].i, t[0].signal_i, t[0].exit_i, t[0].open), (42, 56, 56, false)); // signal 41 -> open 42; close of 41 + 15
        assert!(run("phbt_pc_bb_long", &Ctx::new(&r, &r, &[]), 0, 79, &Params::new()).unwrap().is_empty()); // no series, no trades
    }
    #[test]
    fn days_and_weeks() {
        assert_eq!(days("1970-01-01"), 0);
        assert_eq!(days("2000-03-01"), 11017);
        assert_eq!(civil(11017), (2000, 3, 1));
        // Friday 2024-01-05 and Monday 2024-01-08 fall in different Monday-Friday weeks
        assert_ne!((days("2024-01-05") + 3).div_euclid(7), (days("2024-01-08") + 3).div_euclid(7));
        assert_eq!((days("2024-01-08") + 3).div_euclid(7), (days("2024-01-12") + 3).div_euclid(7));
    }
    #[test]
    fn accel_daily_two_closes_above_then_exit_on_close_back() {
        let mut r = rows(60);
        for k in 40..43 { r[k].close = 120.; r[k].high = 121.; } // flat band ~ 101 x 1.04 = 105
        r[43].close = 100.;
        let x = Ctx::new(&r, &r, &[]);
        let ts = run("phbt_accel_daily", &x, 0, 59, &Params::new()).unwrap();
        assert_eq!(ts.len(), 1);
        assert_eq!(ts[0].legs[0].i, 42); // 2nd close above on bar 41 -> next open
        assert_eq!(ts[0].exit_i, 44); // close back below on bar 43 -> next open
    }
    #[test]
    fn rs_lines_buy_when_aligned_sell_on_the_first_cross_under() {
        // weekly closes: 60 flat weeks, 15 rising weeks, then falling; market flat
        let mut r = rows(7 * 92);
        let k0 = (days(&r[0].date) + 3).div_euclid(7);
        for b in r.iter_mut() { let k = ((days(&b.date) + 3).div_euclid(7) - k0 - 1) as f64; b.close = if k < 60. { 100. } else if k < 75. { 100. + 3. * (k - 59.) } else { 145. - 4. * (k - 74.) }; }
        let x = Ctx::new(&r, &r, &[]);
        let ends = period_ends(&x, 1);
        let t = rs_lines(&x, &vec![50.; r.len()], 0, r.len() - 1);
        assert_eq!(t.len(), 1);
        assert_eq!(t[0].legs[0].i, ends[61]); // ends[0] is the partial first week (k = -1); week 60 is the first rising one: 5 > 10 > 20 > 50 after equal lines
        assert!(t[0].exit_i > ends[75] && !t[0].open && t[0].exit_px == x.c[t[0].exit_i]);
    }
    #[test]
    fn weekly_vix_back_inside_band_with_price_confirmation_buys() {
        let mut r = rows(210);
        let week = |i: usize| (days(&r[i].date) + 3).div_euclid(7) - (days("2020-01-01") + 3).div_euclid(7);
        let v: Vec<f64> = (0..r.len()).map(|i| match week(i) { 23 => 40., w if w == 24 => 20., w => 19. + 2. * (w % 2) as f64 }).collect();
        let up: Vec<usize> = (0..r.len()).filter(|&i| week(i) == 24).collect();
        let sig = *up.last().unwrap();
        for i in up { r[i].close = 103.; r[i].high = 104.; }
        let mut x = Ctx::new(&r, &[], &[]);
        x.extra.insert("VXO_OHLC.Close".into(), v);
        let t = run("phbt_vix_bb_weekly", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() == 1 && t[0].dir > 0. && t[0].open && t[0].legs[0].i == sig + 1 && t[0].legs[0].px == x.o[sig + 1], "{}", t.len());
        let t = run("phbt_vix_bb_weekly", &x, 0, r.len() - 1, &Params::from([("next_open".to_string(), 0.)])).unwrap();
        assert!(t.len() == 1 && t[0].legs[0].i == sig && t[0].legs[0].px == 103.);
    }
    #[test]
    fn pc_weekly80_buys_on_the_first_breakout_after_a_high_reading_and_leaves_under_the_average_after_the_minimum() {
        let mut r = rows(210);
        let week = |i: usize| (days(&r[i].date) + 3).div_euclid(7) - (days("2020-01-01") + 3).div_euclid(7);
        let w: Vec<i64> = (0..r.len()).map(week).collect();
        for i in 0..r.len() {
            let c = if w[i] == 8 { 110. } else if w[i] >= 25 { 90. } else { 100. };
            (r[i].open, r[i].high, r[i].low, r[i].close) = (c, c + 1., c - 1., c);
        }
        let v: Vec<f64> = w.iter().map(|&w| if w == 6 { 0.9 } else { 0.5 }).collect();
        let mut x = Ctx::new(&r, &[], &[]);
        x.extra.insert(CBOE_PCR.into(), v);
        let t = run("phbt_pc_weekly80", &x, 0, r.len() - 1, &Params::new()).unwrap();
        let first = |k: i64| w.iter().position(|&z| z == k).unwrap();
        // high reading in week 6, breakout in week 8 (fill at week 9's first open), first close under the average after ten full weeks: week 25
        assert_eq!(t.len(), 1);
        assert!(t[0].legs[0].i == first(9) && !t[0].open && t[0].exit_i == first(26), "{} {}", w[t[0].legs[0].i], w[t[0].exit_i]);
    }
    #[test]
    fn bands_population_sd() {
        let (u, l) = bands(&[1., 2., 3., 4.], 4, 2.);
        let sd = (1.25f64).sqrt();
        assert!((u[3] - (2.5 + 2. * sd)).abs() < 1e-12 && (l[3] - (2.5 - 2. * sd)).abs() < 1e-12);
        assert!(u[2].is_nan());
    }
}

// Instrument admission: Headley 2026-10-25 block, moved from instrument_policy.rs on 31 Oct 2026 (lane ST).
// Admission only for the module REVIEWED lists (authors/headley/admission/SOURCE-CONTRACT.md); kept in one block to merge.
// Runs on actual indices, ETFs and stocks, US and India (index_etf_or_stock, nifty50 basket, declared application).
// Lane I1 (13 Nov 2026): the put/call Bollinger buy as an Indian application (NSE stock-option put/call, NSE indices only).
pub const ADMISSION_I1: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "phbt" && REVIEWED_I1.contains(&def.id),
    label: "Indian application of a US-market rule: the book read the CBOE equity put/call ratio and traded the Nasdaq Composite; here the ratio is the NSE stock-option put/call volume ratio (NSE F&O bhavcopy) and the trades are on NSE indices. Not the author's test.",
    basis: "Big Trends in Trading (Wiley 2002) ch.1 p.8-14 (page images read again by OCR, lane I1): TradeStation Long Entry/Long Exit code p.14, next-morning-open entry p.9, 15-day hold p.8 and the Feb-Mar 2000 example p.10. Independent Python reference authors/i1/w/i1_ref.py.",
};
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| (def.book=="phbt" && crate::books::phbt::reviewed(def.id)) || (def.book=="phbttk" && crate::books::phbttk::reviewed(def.id)),
    label: "Price Headley tested the VIX systems on the S&P 100 (OEX) with the CBOE VIX and applied Acceleration Bands and Percent R to US stocks; runs on other indices, ETFs and single stocks (US and India, India VIX in India) are a declared application.",
    basis: "Big Trends in Trading (Wiley 2002): VIX Bollinger system p.38-40 (TradeStation code), weekly VIX > 45 buy p.44-46, Acceleration Bands p.91-95 (TradeStation formula); Big Trends Toolkit 2.0 for MetaStock manual p.36-38 (Percent R confirmation). Index/ETF/stock runs are a declared application.",
};
