//! Gerald Appel & Martin E. Hitschler, Stock Market Trading Systems (Dow Jones-Irwin, 1980).
//! Moving-average, channel and breadth systems with complete buy/sell rules are Live; the
//! Time-Trend-Momentum system is Live but unverified; cycles are NotTestable. Printed page = PDF page - 13.
//! Sources, transcription and checks: library/apsmts/.
use super::apta::bars;
use super::apwms::{ema_a, moving_total, run_ls, sma, wma, NSE_AD, NYSE_AD};
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

/// Admitted 2026-10-24 (authors/appel/admission/SOURCE-CONTRACT.md): independent ledgers, US and India, 0 mismatches.
/// `apsmts_filter5` was added 2026-11-24 (lane K4): checked against a pandas re-implementation of the same declared readings, 0 mismatches (see its gate row), not a separate source ledger.
pub const REVIEWED: &[&str] = &["apsmts_pen", "apsmts_confirm", "apsmts_shift", "apsmts_mmacd", "apsmts_lead", "apsmts_chord", "apsmts_ad_obos", "apsmts_ad_obos_nse", "apsmts_channel", "apsmts_filter5",
    "apsmts_cats_dogs" /* lane F3 (13 Nov 2026, R4 #294 (2)): Norgate $COMP / $NYA, independent reference titles-1030/F3w */,
    "apsmts_excess", "apsmts_mmacd_dbl", "apsmts_swing10wk", "apsmts_ttm", "apsmts_zero_balance" /* lane K5 (28 Dec 2026): 0 differences, apsmts-1228/cmp-apsmts-2.out */];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

pub const BOOK: &str = "apsmts";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, group, dir, status, series: &'static [&'static str], rules, notes| StrategyDef {
        id, name, group, session: 0, dir, status, needs_volume: false, needs_vix: false, needs_series: series,
        book: BOOK, rules, notes, claim: None,
    };
    use Status::*;
    let nt = |id, name, group, why| d(id, name, group, "Long", NotTestable(why), &[], &[], "");
    vec![
        d("apsmts_pen", "Basic moving average penetration system (150-day exponential)", "Ch 2 · The basic moving average system", "Long/Short", Live, &[],
            &["E|\"A buy signal for the NYSE Index was presumed to have taken place whenever the level of the index rose on a daily closing basis from below to above the moving average employed.\" (p.15) Buy (and cover shorts) on the close.",
              "X|\"A sell signal was presumed to have taken place whenever the level of the index fell from above to below the moving average employed.\" (p.15) Sell and sell short on the close (\"Although 66 trades are shown for the 150-day exponential average, you would have made only 33 trades had you traded mutual funds, since mutual funds cannot be sold short\", p.20).",
              "F|Default = the 150-day exponential average the book recommends (\"the 150-day exponential average produced a gain of 556 points between 1970 and 1977\", p.19). p.kind: 0 straight (simple), 1 weighted (weights 1..N, p.6-7), 2 exponential (smoothing constant 2/(N+1), started from the first close and valid after N days, p.7-9).",
              "F|p.filt = penetration filter in % (Ch 3, p.22-27; book tests 1% on IBM), default 0 = no filter."],
            "Book: Dow Industrials 1970-77, Table 2-3 (p.20) for 10/50/150-day straight, weighted and exponential averages; Table 2-2 (p.18) 150-day straight 1970-78. Our DJI starts 1970-01-02, so averages are not yet formed in early 1970. p.kind=0 (straight) is the rule already in the vault as kftsm_hh_ma (that one also skips days with high = low). p.side=1 long only.",
        ),
        d("apsmts_confirm", "Confirming crossover system (0.15 and 0.04 exponential averages)", "Ch 4 · Confirming moving averages", "Long", Live, &[],
            &["E|\"1. Buy signals are rendered when the index or stock price employed crosses above both the shorter and longer term moving average\" (p.34)",
              "X|\"2. Sell signals are rendered when the index or stock price crosses below either the shorter term or the longer term moving average.\" (p.34)",
              "X|Short side (p.side=0 only): \"3. ... sell short and remain short only when the stock price ... crossed below both\" (p.34-35), cover when above either (Table 4-4).",
              "F|Exponential averages with smoothing constants 0.15 and 0.04 (Table 4-5: \"buy and sell signals only; (no sell short signals)\", p.36); started from the first close."],
            "Book: NYSE Index Feb 1970-Jan 1978 (Table 4-5, p.36): 0.15 alone 112 trades, 41% profitable, 45.67 points; 0.15 confirmed by 0.04: 57 trades, 24 profitable (42%), 31.04 points, 1.1%/trade. 0.08 & 0.04: 55 trades, 21 profitable, 38.83 units (p.36). NYSE Composite is not in the vault: run on SPX/DJI/NIFTY. Long only by default (as tested).",
        ),
        d("apsmts_shift", "Shifting moving average system (0.15 and 0.075 exponential averages)", "Ch 4 · Shifting moving average system", "Long", Live, &[],
            &["E|\"Buy when the NYSE Index crosses from below to above its 0.15 exponential average.\" (Table 4-6, p.39; rule 2, p.37)",
              "X|\"Sell when the NYSE Index crosses from above to below its 0.15 exponential average\" (Table 4-6) \"except when the sell signal occurs at a price level higher than the preceding sell signal\" (rule 3, p.37)",
              "X|\"4. If your sell signal occurs at a higher price than the preceding sell signal, then you disregard the sell signal unless and until the price ... crosses below both the shorter term and the longer term moving average.\" (p.37)",
              "F|\"Preceding sell signal\" = the previous downside crossing of the 0.15 average, acted on or disregarded (p.prev=1: the previous executed sale). The first sale has no preceding signal and is taken."],
            "Book: NYSE Index 1970-78 (Table 4-6, p.39): 105 trades, 40 profitable (38.1%), 54.08 points, 1.10% and .52 points per trade. Long only (\"Buy ... Sell\"). The caption says \"await a crossing from above to below the 0.075 exponential average\"; the text rule 4 (below both) is coded - they differ only when the close is already under the 0.075 average on the disregarded day.",
        ),
        d("apsmts_mmacd", "Multiple moving average convergence-divergence trading system (MMACDTS)", "Ch 5 · MMACDTS", "Long", Live, &[],
            &["F|\"You may simply plot the difference between the short term moving average and the longer term with the formula, Short Term M.A. - Long Term M.A.\" (p.42); 0.15 and 0.075 exponential averages (Table 5-1, Figure 5-2)",
              "E|\"As long as your plot is rising, you will be on a buy signal.\" (p.42) Buy on the close of a day the difference rises.",
              "X|\"When your plot falls, you will be on a sell signal.\" (p.42) Sell on the close of a day the difference falls."],
            "Book: NYSE Index 1970-78 (Table 5-1, p.43): 0.15-0.075: 152 trades, 72 profitable, 55.70 points, .37/trade, .61%; 0.08-0.04: 141 trades, 55 profitable, 55.49 points. The book does not say whether sells were shorted; long only by default, p.side=0 long and short.",
        ),
        d("apsmts_mmacd_dbl", "MMACD double bottom / double top (0.15 and 0.075 exponential averages)", "Ch 5 · MMACDTS", "Long", Live, &[],
            &["E|\"you might try this oscillator, buying on the first higher double bottom\" (p.57-58)",
              "X|\"and selling at the first turndown from a lower double top. Use as measurement points peaks and troughs spaced at least three weeks apart.\" (p.58)",
              "F|Declared readings, 3: (1) a trough / peak is one daily turn of the difference of the two averages; (2) it is compared with the latest earlier trough / peak at least 15 trading days (three weeks) older, with no longest spacing; (3) long only, p.side=0 also sells short. No stop is printed."],
            "Averages as in apsmts_mmacd (Table 5-1). No trade table for this rule.",
        ),
        d("apsmts_lead", "Moving average plotted with a lead time (8-day, 1-day lead)", "Ch 6 · Lead time", "Long/Short", Live, &[],
            &["E|\"Buy signals are generated when the market average or stock price crosses from below to above the moving average plot that appears on the same time line in the plot as the most recent data.\" (p.53)",
              "X|\"Sell signals are rendered via a downside penetration ... if we are employing an 8-day moving average with a 1-day lead time, the latest price entry ... will have to cross above or below that one day old moving average to render an action signal.\" (p.53)"],
            "Book: NYSE Index 1970-78, Table 6-2 (p.54): 8-day basic vs 8-day/1-day lead, 50-day basic vs 50-day/15-day lead, trades and points per year (NYSE Composite not in the vault). Straight averages. Long and short like the basic system it is compared with (Ch 2); p.side=1 long only.",
        ),
        d("apsmts_chord", "Moving average/chord trading system (15-week average, 3-week chord)", "Ch 6 · Moving average/chord (Dunn & Hargitt)", "Long", Live, &[],
            &["F|Weekly closes on Wednesday (\"Weekly stock prices ... using mid-week daily close on Wednesday\", Table 6-3 note, p.57); straight moving average (p.55)",
              "E|\"Buy signals are rendered whenever the slope of the chord you are employing in conjunction with your selected moving average turns positive. This means the latest posting of the moving average has turned higher than its reading a chord length previous.\" (p.56)",
              "X|\"Sell signals are rendered when the slope of the chord employed turns negative.\" (p.56)",
              "F|Default = Figure 6-3: \"a 15-week moving average, coupled with a 3-week chord\" (p.56)."],
            "Book: 219 optionable stocks 1967-78 (Table 6-3, p.57), long only and long & short, excess annual return vs buy and hold; cannot be compared on an index. Long only by default (first half of Table 6-3); p.side=0 long and short. p.wd=1 uses Friday closes.",
        ),
        d("apsmts_ad_obos", "A-D overbought-oversold oscillator (10-day total, +-2,000) · NYSE", "Ch 7 · Advance-decline overbought-oversold indicator", "Long", Live, NYSE_AD,
            &["F|\"Maintain a 10-day moving total of the daily differences between advancing issues and declining issues\" on the NYSE; overbought +2,000, oversold -2,000 (p.67-68; Trendline scale +-4.00 x 50 x 10)",
              "E|\"Buy signals are rendered when this indicator falls to below the oversold line then emerges to above the oversold line.\" (p.67)",
              "X|\"Sell signals are rendered when this indicator rises to above the overbought line then falls to below the overbought line.\" (p.67)"],
            "Book's signal list (p.68): buys early June 1977, November 1977, February 1978, December 1978, February 1979; sells November 1977, May 1978, August 1978, January 1979, March 1979. Long only (buy/sell).",
        ),
        d("apsmts_ad_obos_nse", "A-D overbought-oversold oscillator (10-day total, +-2,000) · NSE", "Ch 7 · Advance-decline overbought-oversold indicator", "Long", Live, NSE_AD,
            &["F|10-day moving total of NSE advances minus declines; +-2,000 lines (p.67-68)",
              "E|Buy when it falls below -2,000 then emerges above it (p.67)", "X|Sell when it rises above +2,000 then falls below it (p.67)"],
            "India mapping (R4 #347): real NSE breadth; the +-2,000 lines stay as printed (a count of issues; p.level varies it). Measured 1999-11-09..2020-02-10: above +2,000 on 6.0% of NSE days vs 42.2% NYSE; below -2,000 on 20.8% vs 19.6%; UNVERIFIED declared adaptation.",
        ),
        d("apsmts_channel", "Calendar channel reverse system on closing levels (25-day)", "Ch 9 · Channel reversal", "Long/Short", Live, &[],
            &["E|\"2. A buy signal is rendered whenever the stock (or stock market average) rises above the highest price level attained within the specified reversal period.\" (p.100)",
              "X|\"A sell signal is rendered whenever the stock ... falls below the lowest low point attained during the specified reversal period.\" (p.100)",
              "F|\"3. In the case of market averages ... closing penetrations of the highest and lowest closing averages for the periods employed\" (p.100); e.g. \"whenever the NYSE Index closes at a level which surpasses the highest closing level of the previous four trading days ... sell when the NYSE Index falls to a level below the lowest close of the previous four trading days\" (p.100)",
              "F|Default 25 days (\"the 25-day reversal system\", Table 9-1 and the 5-6 week rules p.135-136); p.n=4 = Table 9-1's short-term column."],
            "Book: NYSE Index 1970 - 11/17/1978 (Table 9-1, p.103): 4-day 290 trades (148 profitable), 136 points; 25-day 58 trades (25 profitable), 39 points. Honeywell 29-day and IBM 30-day long and short (Table 9-2). Long and short by default; p.side=1 long only.",
        ),
        d("apsmts_cats_dogs", "Cats and dogs relative strength major trend indicator", "Ch 14 · Major trend systems", "Long/Short", Live, &["NASDAQ_COMP", "NYSE_COMP"],
            &["F|\"A relative strength ratio was calculated at the end of each trading week by dividing the closing level of the Over-the-Counter (OTC) Composite Index by the closing level of the NYSE Index.\" .20 exponential average of the ratio, rounded to two decimals; ties keep the current signal (p.182)",
              "E|\"A buy signal is rendered when the relative strength ratio ... crosses from below to above its .20 exponential average.\" (p.182)",
              "X|\"A sell (and, if you choose, sell short) signal is rendered when the relative strength ratio ... crosses from above to below its .20 exponential average.\" (p.183)"],
            "Book: Table 14-1 (p.184), Value Line Composite traded 1972-79, buy signals only (cash after a sell): 17 trades, +76.11/-33.09 points, $10,000 -> $16,439.33. Lane F3 (R4 #294 (2)): OTC (Nasdaq) Composite and NYSE Index weekly closes from the Norgate US indices (snapshot 8 Sep 2020, to 2020-09-04); week = Monday-Friday, signal and fill at the traded instrument's last close of the week. Readings: the .20 exponential average starts at the first weekly ratio [book silent]. Not rounded by default: the book rounds ratio and average to two decimals (p.182) on its NYSE Index of about 50-60, while Norgate's NYSE Composite is the rebased series (about 10x: 594.56 on 1972-01-03), so two decimals would be a different, coarser rule; unrounded, the buy/sell weeks reproduce most of Table 14-1 (lane F3 check); p.round = 1 rounds on Norgate's scale (labelled option). Default long only (Table 14-1); p.side = 0 adds the short sales (p.183). The Value Line Composite is not held: runs on US indices, ETFs and stocks are a declared application.",
        ),
        d("apsmts_ttm", "Time-Trend-Momentum Trading System", "Ch 12-13 · Time-Trend-Momentum", "Long/Short", Live, &[],
            &["F|Daily NYSE Index: oscillator = 12-day change in points, its .20 exponential average, and the .15 and .04 exponential averages of the index. A turn of the oscillator is a turn of its .20 average.",
              "E|1A: a rising or flat double bottom between -2.00 and -3.00, or a low in that area and a rise of 1.00. 1B: rising bottoms 3-6 weeks apart. 2: a close above the highest close of 25 days. 3: after -3.00, wait 4 weeks from the lowest reading, then the .20 average turns up or a rise of 1.00 from a secondary bottom. 4: any buy signal after a .04 sell, without waiting.",
              "X|After +3.00 sell (not short) on a close below the falling .15 average; after +3.80, below the falling .04 average. Short on: a close below the lowest close of 25 days (5); descending peaks 3-6 weeks apart, the last below +2.00, or a second rise that fails below +2.00 and falls 1.00 (4); a rally with no new 25-day high that turns down (6).",
              "F|Declared choices, 4: (1) a turn of the oscillator = a turn of its .20 average; (2) two bottoms / tops make a pattern; (3) the +3.00 / +3.80 state ends with the sell it triggers; (4) a new rally starts at a turn-up of the .20 average, and rule 6 is not used while the +3.00 state lasts.",
              "F|p.rise = 1: the summary's buy, a rise of 1.00 from any low between -3.00 and +3.00, no -2.00 area needed (PDF p.163). p.sell3 = 1: the short-term traders' sell on a fall of 1.00, excluded from the book's results. p.unit = 0: 1.00 point is 10.5737 on the Norgate NYSE Composite, 2% of the .04 average elsewhere (declared application)."],
            "UNVERIFIED, does NOT reproduce the book's Tables 12-1 / 12-2: 19 of 40 buys and 24 of 40 shorts within 4 days (with p.rise = 1: 26 and 33 of 40, but 73 / 74 signals instead of 40 / 40); points far below the book's (longs +23.8 against about +63, shorts +17.1 against about +58). The book's own table breaks its waiting rule (buy of 5/2/73 two days after -3.24, PDF p.155) and the author calls the signals \"open to some subjectivity\" (PDF p.151).",
        ),
        d("apsmts_swing10wk", "10-week moving average swing system", "Ch 8 · 10-week swing", "Long/Short", Live, &[],
            &["F|Weekly: 10-week average of weekly closes; oscillator = close - the average of the last completed week (p.75-77). Levels are printed in points of the NYSE Index of the time.",
              "E|Code 1: the oscillator falls below 0, stays above -3.00 and makes a double bottom (second spike not more than 0.20 lower, at least 3 weeks apart). Code 2: after -3.00, wait 4 weeks from the lowest reading, then a rising double bottom. Code 3a: after a moving-average sell, the close crosses the average upward. Code 3b: after a sell, the index rises 1.00 above its preceding highs. Code 4: after -2.00 (not -3.00), the close crosses the average upward. (p.79-81, double bottom p.92)",
              "X|Stop 1.00 below the lows of the latest downswing. Sell on a break of the 10-week average after the oscillator reached +2.00 (4a also needs this); 4a: the .20 average of the oscillator falls below its previous low point; 4b: third downward penetration of +2.00. (p.80-83)",
              "X|After a +3.00 reading a moving-average sell is not sold short unless an earlier +3.00 with a sell in between lies within 6 months, or the oscillator fell below 0 without one weekly uptick. (p.81)",
              "F|Read from the printed trade tables, 2: a moving-average sell needs +2.00 before it; a previous low point of the .20 average is a weekly trough below zero.",
              "F|Declared choices, 4: (1) 4b counts weekly and restarts with each new long; (2) a spike / downswing is one weekly uptick or downtick; (3) a double bottom is the latest two spikes below zero at least 3 weeks apart, no longest spacing; (4) code 3b's preceding highs are the highest close since the latest weekly trough before the sell. Also read: the .20 average's low point is updated only while long (kept while short), and the code 2 wait is dropped once the oscillator is back above 0.",
              "F|1.00 point = p.unit price units; p.unit = 0 means 10.5737 on the Norgate NYSE Composite (rebased) and 2% of the 10-week average on any other instrument (declared application)."],
            "Own reading, NOT verified against the book: on the NYSE Composite 6/1966-2/1979 31 of the 52 printed entries match within a week and 22 of 52 full trades (Tables 8-1, 8-2). Long and short as printed; p.side=1 long only. Code 1 sells (short-term traders) are not used, as in the book's results.",
        ),
        nt("apsmts_ma_cross", "Basic multiple moving average crossing system (3/10, 3/30, 3/50, 10/30, 10/50)", "Ch 4 · Multiple moving averages", "duplicate of kftsm_hh_cross (shorter simple average crosses the longer, long and short, p.28-30); results only for NYSE, Honeywell and IBM (Tables 4-2, 4-3) - run kftsm_hh_cross with p.fast/p.slow"),
        nt("apsmts_direction", "Change of direction of a moving average (10- and 34-day)", "Ch 6 · Change of direction", "duplicate of kftsm_ma (buy when the simple average turns up, sell when it turns down, p.50-51; run kftsm_ma with p.period=10 or 34); Table 6-1 is NYSE only"),
        d("apsmts_filter5", "Five percent filter (Merrill, quoted)", "Ch 9 · Channel reversal", "Long/Short", Live, &[],
            &["E|\"(In the five percent filter system, you buy whenever the market has risen five percent from its most recent low point.\" (p.99)",
              "X|\"You sell whenever the market has declined by five percent from its most recent high point.)\" (p.99)",
              "F|Declared readings, 3: (1) the market average is read on closing levels; (2) the most recent low / high point is the lowest / highest close since the previous signal (or since the first bar); (3) the sell reverses to short (a reversal system, as in the channel system on p.100; R4 #723, the side choice); p.side=1 long only.",
              "A|[Second source, text only, lane K2 22 Dec 2026] The same 5% filter is printed in Reilly and Brown, Investment Analysis and Portfolio Management 7th ed. p.176: a positive breakout is a 5 percent rise from some base, a 5 percent decline from some peak is the breakout on the downside (sell, and possibly sell short); filters of 0.5 to 50 percent were simulated and small filters were quoted as yielding above-buy-and-hold results before costs (quoted from those studies, not book results). The textbook leaves the base and peak definition (here: lowest and highest close since the previous signal), fill bar, instrument and long-only vs reverse unstated. No reproduction claim."],
            "The authors quote Merrill's five percent filter and do not test it (p.99). Declared readings listed on the card. Not source-reproduced: no printed trade table.",
        ),
        d("apsmts_excess", "Excess bands around the 150-day average (stocks in a trading range)", "Ch 7 · Market excesses", "Long", Live, &[],
            &["E|\"International Paper has been a good buy when its price falls by six points below its 30-week moving average\" (Figure 7-5, p.77); ITT \"purchases and/or sales made at the appropriate ±4.00 point deviations from the 150-day moving average\" (p.79)",
              "X|\"and a good sale when its price rises by six points above its 30-week moving average\" (p.77)",
              "F|Simple 150-day average (p.77-79; a 50- or 10-day average may be used instead, p.79: p.n).",
              "F|Declared reading, 1: the band for other stocks is a percent of the average, default 13.5, taken from the two printed examples (6 points on a stock near 42, 4 points on one near 30); \"back-check the history of your portfolio candidates\" (p.79). p.points > 0 uses a fixed point band instead."],
            "The book names trading-range stocks only: \"Strongly trended stocks are ... poor candidates for oscillator traders\" (p.79). Long only by default (buy low, sale high); p.side=0 also sells short. No printed trade table. The other readings of Ch 7 are not rules here: percent of issues above the 30-week average (no simple signals found, p.69-71; data not held) and the specialist short sale ratio (data not held).",
        ),
        nt("apsmts_roc", "5-, 12- and 25-day rate-of-change oscillators", "Ch 10 · Market momentum", "\"too sensitive to generate valid buy and sell signals on its own\" (p.114); 12-day rules are expectations (\"expect only ...\", p.120)"),
        nt("apsmts_cycles", "Time cycles and phases", "Ch 11 · Time cycles", "cycle lows and phases are judged on charts (p.125-136)"),
        d("apsmts_zero_balance", "Zero balance major trend trading system", "Ch 14 · Zero balance", "Long/Short", Live, &[],
            &["F|Reversal points are the market's successive lows and highs on a 10-12 week cycle, 5-6 weeks apart (p.199). Each projected level = level of point N-2 + level of N-3 - level of N-5, placed ahead in time; the points joined by straight lines are the zero balance line (p.199-200).",
              "E|Bullish while the market is above the zero balance line (p.201): buy and cover when the weekly close is above it.",
              "X|Sell, and sell short, immediately when the line is violated downward (p.201-203): weekly close below it.",
              "F|p.sched = 1 (p.201, printed for buying stock): buy only in a week that is a projected 10-week low.",
              "F|Declared choices, 4: (1) a reversal point is the extreme weekly close 4-7 weeks after the previous point, used only after week 7 has closed; (2) spacing 5 weeks (book 5-6; p.spacing = 6), 5 being closer to the months printed in Table 14-2; (3) the first week of the data is the first bottom (on the S&P 500 1971-79 it gives the same months as starting at the May 1970 low); (4) the book's override for trends running parallel to the line (p.205) is left out: it gives no definition. The second sell on p.201 (a reversal-point level below its projected point: sell at the next projected top) is also left out; only the line violation sells."],
            "Own reading, NOT verified against the book's trades: on the S&P 500, 22 of the 25 months printed in Table 14-2 (1971-79) have a signal of ours within one month (months rebuilt from the text layer; no days or full trade list). Long and short as printed; p.side=1 long only.",
        ),
        nt("apsmts_market_logic", "Market Logic daily composite", "Ch 15 · One final trading system", "probabilities of a rise next day, no trade rule (\"will probably not suffice for in and out trading\", p.204)"),
        nt("apsmts_options_funds", "Option scale trading, discount brokers, switch funds", "Ch 15 · Portfolio management", "not market-timing rules (p.194-202)"),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "apsmts_pen" | "apsmts_lead" => ("apsmts_ma", "Moving average penetration systems", if id == "apsmts_pen" { "Basic" } else { "Lead time" }),
        "apsmts_mmacd_dbl" => ("apsmts_two_ma", "Two-average systems", "MMACDTS double bottom / top"),
        "apsmts_confirm" | "apsmts_shift" | "apsmts_mmacd" => ("apsmts_two_ma", "Two-average systems", match id { "apsmts_confirm" => "Confirming", "apsmts_shift" => "Shifting", _ => "MMACDTS" }),
        "apsmts_chord" => ("apsmts_ma", "Moving average penetration systems", "Chord"),
        "apsmts_ad_obos" => ("apsmts_ad", "A-D overbought-oversold", "NYSE"),
        "apsmts_ad_obos_nse" => ("apsmts_ad", "A-D overbought-oversold", "NSE"),
        "apsmts_channel" => ("apsmts_channel", "Channel reversal", "Closing levels"),
        "apsmts_filter5" => ("apsmts_channel", "Channel reversal", "Five percent filter"),
        "apsmts_swing10wk" => ("apsmts_swing", "10-week swing system", "NYSE Index"),
        "apsmts_ttm" => ("apsmts_ttm", "Time-Trend-Momentum", "NYSE Index"),
        "apsmts_zero_balance" => ("apsmts_zero", "Zero balance", "S&P 500"),
        "apsmts_excess" => ("apsmts_excess", "Excess bands around a moving average", "150-day"),
        s if s.starts_with("apsmts_") => ("apsmts_other", "Other Stock Market Trading Systems material", ""),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let side = |def| p("side", "1 = long only (sell = flat); 0 = long and short", def, 0., 1., 1.);
    Some(match id {
        "apsmts_pen" => vec![p("n", "Moving average days", 150., 2., 250., 1.), p("kind", "0 straight, 1 weighted, 2 exponential", 2., 0., 2., 1.),
            p("filt", "Penetration filter % (Ch 3)", 0., 0., 3., 0.25),
            p("pts", "Penetration filter in price points (Table 3-1: 0.15 book NYSE points = 1.59 on the Norgate NYSE Composite)", 0., 0., 10., 0.01), side(0.)],
        "apsmts_confirm" => vec![p("a1", "Shorter exponential constant", 0.15, 0.05, 0.3, 0.01), p("a2", "Longer exponential constant", 0.04, 0.01, 0.1, 0.01), side(1.)],
        "apsmts_shift" => vec![p("a1", "Shorter exponential constant", 0.15, 0.05, 0.3, 0.01), p("a2", "Longer exponential constant", 0.075, 0.02, 0.15, 0.005),
            p("prev", "Preceding sell = 0 any downside crossing, 1 last executed sale", 0., 0., 1., 1.)],
        "apsmts_mmacd" => vec![p("a1", "Shorter exponential constant", 0.15, 0.05, 0.3, 0.01), p("a2", "Longer exponential constant", 0.075, 0.02, 0.15, 0.005), side(1.)],
        "apsmts_mmacd_dbl" => vec![p("a1", "Shorter exponential constant", 0.15, 0.05, 0.3, 0.01), p("a2", "Longer exponential constant", 0.075, 0.02, 0.15, 0.005),
            p("gap", "Least spacing of the two troughs / peaks (trading days)", 15., 5., 60., 1.), side(1.)],
        "apsmts_lead" => vec![p("n", "Moving average days", 8., 2., 100., 1.), p("lead", "Lead days", 1., 1., 30., 1.), side(0.)],
        "apsmts_chord" => vec![p("n", "Moving average weeks", 15., 3., 30., 1.), p("chord", "Chord weeks", 3., 1., 20., 1.), p("wd", "Weekly close: 0 Wednesday (book), 1 Friday", 0., 0., 1., 1.), side(1.)],
        "apsmts_ad_obos" | "apsmts_ad_obos_nse" => vec![p("n", "Moving total days", 10., 5., 20., 1.), p("level", "Overbought/oversold line", 2000., 500., 5000., 100.)],
        "apsmts_channel" => vec![p("n", "Reversal period (trading days)", 25., 2., 60., 1.),
            p("hl", "Levels: 0 closing, 1 intraday high / low (p.100, stocks)", 0., 0., 1., 1.),
            p("target", "1 = take profit once beyond the channel by its depth (p.107-108)", 0., 0., 1., 1.), side(0.)],
        "apsmts_filter5" => vec![p("pct", "Filter (% from the most recent low / high)", 5., 1., 20., 0.5),
            p("pts", "Filter in price points instead of % (0 = use %; p.100: 0.35 book NYSE points = 3.70 on the Norgate NYSE Composite)", 0., 0., 20., 0.01), side(0.)],
        "apsmts_swing10wk" => vec![p("unit", "Price units per printed point (0 = 10.5737 on the NYSE Composite, else 2% of the average)", 0., 0., 100., 0.5), side(0.)],
        "apsmts_ttm" => vec![p("rise", "1.00 rise buy: 0 from the -2.00 to -3.00 area (rule 1A), 1 from any neutral low (summary)", 0., 0., 1., 1.),
            p("sell3", "1 = also sell (flat) on a fall of 1.00 in the oscillator", 0., 0., 1., 1.),
            p("unit", "Price units per printed point (0 = 10.5737 on the NYSE Composite, else 2% of the average)", 0., 0., 100., 0.5), side(0.)],
        "apsmts_zero_balance" => vec![p("spacing", "Weeks between projected points (book 5-6)", 5., 5., 6., 1.),
            p("sched", "1 = buy only in a projected low week", 0., 0., 1., 1.), side(0.)],
        "apsmts_excess" => vec![p("n", "Moving average days", 150., 10., 200., 10.), p("pct", "Band (% of the average)", 13.5, 1., 40., 0.5),
            p("points", "Band in price points (0 = use the percent band)", 0., 0., 50., 0.5), side(1.)],
        "apsmts_cats_dogs" => vec![p("a", "Exponential constant", 0.2, 0.05, 0.5, 0.01), p("round", "Round ratio and average to two decimals (p.182, on the book's NYSE Index scale): 1 yes, 0 no", 0., 0., 1., 1.), side(1.),
            p("slow", "Average of the ratio, weeks (0 = the constant above; Pring p.418: 65, or 40 with sma=1)", 0., 0., 80., 1.), p("sma", "1 = a simple average (Pring p.418)", 0., 0., 1., 1.),
            p("fast", "Cross this EMA of the ratio instead of the ratio, weeks (0 = off; Pring p.420: 10)", 0., 0., 40., 1.)],
        _ => return None,
    })
}

fn ymd(s: &str) -> (i64, i64, i64) {
    (s[0..4].parse().unwrap_or(0), s[5..7].parse().unwrap_or(0), s[8..10].parse().unwrap_or(0))
}

/// Days since 1970-01-01 (Hinnant days_from_civil).
pub fn days(s: &str) -> i64 {
    let (y, m, d) = ymd(s);
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
}

/// Mid-week bars: per Monday-Friday week, the last bar falling on Monday-Wednesday. A week whose
/// Wednesday may still be to come (data ends Monday/Tuesday) is left out.
fn wed_bars(x: &Ctx) -> Vec<usize> {
    let n = x.r.len();
    let wd = |i: usize| (days(&x.r[i].date) + 3).rem_euclid(7); // 0 = Monday
    let wk = |i: usize| (days(&x.r[i].date) + 3).div_euclid(7);
    (0..n)
        .filter(|&i| wd(i) <= 2 && (wd(i) == 2 || (i + 1 < n && (wk(i + 1) != wk(i) || wd(i + 1) > 2))))
        .collect()
}

/// EMA with smoothing constant a, started from the first close, NaN until it has run N = 2/a - 1 days (p.8-9).
fn ema_stab(v: &[f64], a: f64) -> Vec<f64> {
    let n = (2.0 / a - 1.0).round().max(1.0) as usize;
    let mut e = ema_a(v, a);
    let s = super::apwms::seen(v);
    for (i, x) in e.iter_mut().enumerate() {
        if s[i] < n {
            *x = f64::NAN;
        }
    }
    e
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, prm: &Params) -> Option<Vec<Trade>> {
    let mut out = run_trades(id, x, from, to, prm)?;
    crate::books::relabel::apply(&mut out, prm, params(id), &[("the 0.15 average", "the {a1} average"), ("close 5% above the lowest", "close {pct}% above the lowest"), ("close 5% below the highest", "close {pct}% below the highest")]);
    Some(out)
}

fn run_trades(id: &str, x: &Ctx, from: usize, to: usize, prm: &Params) -> Option<Vec<Trade>> {
    let schema = params(id)?;
    if from > to || to >= x.r.len() {
        return None;
    }
    let g = |k: &str| prm.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let u = |k: &str| g(k).round().max(1.0) as usize;
    let lo = schema.iter().any(|d| d.key == "side") && g("side") > 0.5;
    let c = &x.c;
    let daily: Vec<usize> = (0..x.r.len()).collect();
    let fin = |v: f64| v.is_finite();
    Some(match id {
        "apsmts_cats_dogs" => {
            // lane F3 (R4 #294 (2)), p.182-183: weekly OTC Composite / NYSE Index ratio vs its .20 exponential average
            let Some((past, y)) = super::history(x, &["NASDAQ_COMP", "NYSE_COMP"]) else { return Some(vec![]) }; // R4 #933
            let (nq, ny) = (&y[0], &y[1]);
            let wk = bars(x, 1);
            let old = super::history_weeks(&super::history_dates(x, "NASDAQ_COMP"), past, |j| nq[j].is_finite() && ny[j].is_finite());
            let rd = |v: f64| if g("round") > 0.5 { (v * 100.0).round() / 100.0 } else { v };
            let (slow, simple, fast) = (g("slow").round() as usize, g("sma") >= 0.5, g("fast").round());
            let (a, mut e) = (if slow > 0 { 2. / (slow as f64 + 1.) } else { g("a") }, f64::NAN);
            let (mut q, mut f) = (std::collections::VecDeque::new(), f64::NAN);
            let mut st: Vec<(f64, f64)> = Vec::with_capacity(wk.len()); // (ratio, average) per week
            let h = old.len();
            for k in 0..h + wk.len() {
                // the indices' weekly close: their last close inside the traded instrument's week
                let r = if k < h { rd(nq[old[k]] / ny[old[k]]) } else {
                    let start = if k == h { 0 } else { past + wk[k - h - 1] + 1 };
                    (start..=past + wk[k - h]).rev().find(|&j| nq[j].is_finite() && ny[j].is_finite()).map_or(f64::NAN, |j| rd(nq[j] / ny[j]))
                };
                if r.is_finite() {
                    if simple && slow > 0 {
                        q.push_back(r);
                        if q.len() > slow { q.pop_front(); }
                        e = if q.len() == slow { q.iter().sum::<f64>() / slow as f64 } else { f64::NAN };
                    } else { e = if e.is_finite() { rd(e + a * (r - e)) } else { r }; }
                    f = if fast >= 1. && f.is_finite() { f + 2. / (fast + 1.) * (r - f) } else { r };
                }
                st.push((if r.is_finite() { f } else { r }, e));
            }
            let side = |k: usize| { let (r, e) = st[k]; if !(r.is_finite() && e.is_finite()) || r == e { 0 } else if r > e { 1i8 } else { -1 } }; // a tie keeps the current signal (p.182)
            let mut standing = (0..h).rev().map(side).find(|s| *s != 0).unwrap_or(0); // R4 #926
            run_ls(x, &wk, from, to, lo, |k, _| {
                let s = side(h + k);
                if s == 0 || s == standing { return None; }
                standing = 0;
                Some((s, if s > 0 { "OTC/NYSE ratio above its .20 exponential average" } else { "OTC/NYSE ratio below its .20 exponential average" }.into()))
            })
        }
        "apsmts_pen" => {
            let n = u("n");
            let ma = match g("kind").round() as i64 {
                0 => sma(c, n),
                1 => wma(c, n),
                _ => ema_stab(c, 2.0 / (n as f64 + 1.0)),
            };
            let (f, pts) = (g("filt") / 100.0, g("pts"));
            run_ls(x, &daily, from, to, lo, |_, i| {
                if !fin(ma[i]) {
                    None
                } else if c[i] > ma[i] * (1.0 + f) + x.dollars(i, pts) {
                    Some((1, "close above the moving average".into()))
                } else if c[i] < ma[i] * (1.0 - f) - x.dollars(i, pts) {
                    Some((-1, "close below the moving average".into()))
                } else {
                    None
                }
            })
        }
        "apsmts_confirm" => {
            let (e1, e2) = (ema_stab(c, g("a1")), ema_stab(c, g("a2")));
            run_ls(x, &daily, from, to, lo, |_, i| {
                if !(fin(e1[i]) && fin(e2[i])) {
                    return None;
                }
                let (ab, bl) = (c[i] > e1[i] && c[i] > e2[i], c[i] < e1[i] && c[i] < e2[i]);
                Some(if ab { (1, "close above both averages".into()) } else if bl { (-1, "close below both averages".into()) } else { (0, "close between the averages".into()) })
            })
        }
        "apsmts_shift" => {
            let (e1, e2) = (ema_stab(c, g("a1")), ema_stab(c, g("a2")));
            let every = g("prev") < 0.5;
            let (mut hold, mut waiting, mut prev_sell) = (false, false, f64::NAN);
            run_ls(x, &daily, from, to, true, |_, i| {
                if i == 0 || !(fin(e1[i]) && fin(e2[i]) && fin(e1[i - 1])) {
                    return None;
                }
                let up = c[i - 1] <= e1[i - 1] && c[i] > e1[i];
                let dn = c[i - 1] >= e1[i - 1] && c[i] < e1[i];
                if !hold {
                    if up {
                        (hold, waiting) = (true, false);
                        return Some((1, "close crossed above the 0.15 average".into()));
                    }
                    return None;
                }
                if dn {
                    let higher = fin(prev_sell) && c[i] > prev_sell;
                    if every || !higher {
                        prev_sell = c[i];
                    }
                    if !higher {
                        hold = false;
                        prev_sell = c[i];
                        return Some((0, "close crossed below the 0.15 average".into()));
                    }
                    waiting = true;
                }
                if waiting && c[i] < e1[i] && c[i] < e2[i] {
                    (hold, waiting) = (false, false);
                    if !every {
                        prev_sell = c[i]; // R4 #961: at prev=0 the delayed exit is not a crossing, so it is not the "preceding sell signal"
                    }
                    return Some((0, "higher sell disregarded; close below both averages".into()));
                }
                None
            })
        }
        "apsmts_mmacd" => {
            let (e1, e2) = (ema_stab(c, g("a1")), ema_stab(c, g("a2")));
            let df: Vec<f64> = e1.iter().zip(&e2).map(|(a, b)| a - b).collect();
            run_ls(x, &daily, from, to, lo, |_, i| {
                if i == 0 || !(fin(df[i]) && fin(df[i - 1])) {
                    None
                } else if df[i] > df[i - 1] {
                    Some((1, "difference of the averages rising".into()))
                } else if df[i] < df[i - 1] {
                    Some((-1, "difference of the averages falling".into()))
                } else {
                    None
                }
            })
        }
        "apsmts_mmacd_dbl" => {
            let (e1, e2) = (ema_stab(c, g("a1")), ema_stab(c, g("a2")));
            let df: Vec<f64> = e1.iter().zip(&e2).map(|(a, b)| a - b).collect();
            let gap = u("gap");
            let (mut troughs, mut peaks) = (Vec::<usize>::new(), Vec::<usize>::new());
            run_ls(x, &daily, from, to, lo, |_, i| {
                if i < 2 || !(fin(df[i]) && fin(df[i - 1]) && fin(df[i - 2])) {
                    return None;
                }
                let t = i - 1;
                let earlier = |v: &[usize]| v.iter().rev().find(|&&p| t - p >= gap).copied();
                if df[t] <= df[t - 1] && df[i] > df[t] {
                    let prior = earlier(&troughs);
                    troughs.push(t);
                    prior.filter(|&p| df[t] > df[p]).map(|_| (1, "higher double bottom in the averages' difference".into()))
                } else if df[t] >= df[t - 1] && df[i] < df[t] {
                    let prior = earlier(&peaks);
                    peaks.push(t);
                    prior.filter(|&p| df[t] < df[p]).map(|_| (-1, "turndown from a lower double top".into()))
                } else {
                    None
                }
            })
        }
        "apsmts_lead" => {
            let (ma, lead) = (sma(c, u("n")), u("lead"));
            run_ls(x, &daily, from, to, lo, |_, i| {
                if i < lead || !fin(ma[i - lead]) {
                    None
                } else if c[i] > ma[i - lead] {
                    Some((1, "close above the lead-time average".into()))
                } else if c[i] < ma[i - lead] {
                    Some((-1, "close below the lead-time average".into()))
                } else {
                    None
                }
            })
        }
        "apsmts_chord" => {
            let idx = if g("wd") > 0.5 { bars(x, 1) } else { wed_bars(x) };
            let cl: Vec<f64> = idx.iter().map(|&i| c[i]).collect();
            let (ma, ch) = (sma(&cl, u("n")), u("chord"));
            run_ls(x, &idx, from, to, lo, |k, _| {
                if k < ch || !(fin(ma[k]) && fin(ma[k - ch])) {
                    None
                } else if ma[k] > ma[k - ch] {
                    Some((1, "chord slope turned positive".into()))
                } else if ma[k] < ma[k - ch] {
                    Some((-1, "chord slope turned negative".into()))
                } else {
                    None
                }
            })
        }
        "apsmts_ad_obos" | "apsmts_ad_obos_nse" => {
            let Some((past, ad)) = super::history(x, if id.ends_with("_nse") { NSE_AD } else { NYSE_AD }) else { return Some(vec![]) }; // R4 #933
            let p: Vec<f64> = ad[0].iter().zip(&ad[1]).map(|(a, d)| a - d).collect();
            let (t, lv) = (super::own_rows(&[&p], f64::NAN, |c| moving_total(&c[0], u("n"))), g("level"));
            let (mut below, mut above) = (false, false);
            let mut step = |i: usize| -> Option<(i8, String)> {
                if !fin(t[i]) {
                    return None;
                }
                let mut out = None;
                if t[i] < -lv {
                    below = true;
                } else if below && t[i] > -lv {
                    below = false;
                    out = Some((1, "A-D total emerged above the oversold line".into()));
                }
                if t[i] > lv {
                    above = true;
                } else if above && t[i] < lv {
                    above = false;
                    out = Some((0, "A-D total fell back below the overbought line".into()));
                }
                out
            };
            // R4 #926: a long already in force from the history is not entered
            let mut standing = (0..past).filter_map(&mut step).last().map_or(-2, |s| s.0);
            run_ls(x, &daily, from, to, true, |_, i| {
                let s = step(past + i).filter(|s| s.0 != standing)?;
                standing = -2;
                Some(s)
            })
        }
        "apsmts_filter5" => {
            let (up, dn) = (1.0 + g("pct") / 100.0, 1.0 - g("pct") / 100.0);
            let pts = g("pts");
            let (mut st, mut lo_c, mut hi_c) = (0i8, f64::NAN, f64::NAN);
            run_ls(x, &daily, from, to, lo, |_, i| {
                if !fin(c[i]) {
                    return None;
                }
                if lo_c.is_nan() {
                    (lo_c, hi_c) = (c[i], c[i]);
                    return None;
                }
                if st <= 0 && c[i] >= (if pts > 0.0 { lo_c + x.dollars(i, pts) } else { lo_c * up }) {
                    (st, hi_c) = (1, c[i]);
                    Some((1, "close above the lowest close since the last signal by the filter".into()))
                } else if st >= 0 && c[i] <= (if pts > 0.0 { hi_c - x.dollars(i, pts) } else { hi_c * dn }) {
                    (st, lo_c) = (-1, c[i]);
                    Some((-1, "close below the highest close since the last signal by the filter".into()))
                } else {
                    lo_c = lo_c.min(c[i]);
                    hi_c = hi_c.max(c[i]);
                    None
                }
            })
        }
        "apsmts_swing10wk" => {
            let unit = g("unit");
            let nya = x.r[to].ticker == crate::futures::NYA_TICKER;
            let wk = bars(x, 1);
            let (mut wc, mut w_osc, mut ema) = (Vec::<f64>::new(), Vec::<f64>::new(), Vec::<f64>::new());
            let mut troughs: Vec<(usize, f64)> = vec![]; // (week, value) of the oscillator's weekly spikes
            let mut ends: Vec<usize> = vec![];
            let (mut ma, mut prev_d) = (f64::NAN, f64::NAN);
            let (mut idx_hi, mut idx_lo) = (0usize, 0usize); // day of the latest weekly peak / trough of the index
            let (mut pos, mut stop, mut sold) = (0i8, f64::NAN, false);
            let (mut high, mut pen2, mut hit3, mut no_uptick) = (0.0f64, 0u32, false, true);
            let (mut ema_low, mut deep) = (None::<f64>, None::<(usize, f64)>);
            let (mut armed4, mut rebuy) = (false, false);
            let (mut sells, mut prev3) = (0usize, None::<(i64, usize)>);
            run_ls(x, &daily, from, to, lo, |_, i| {
                let week_end = wk.binary_search(&i).is_ok();
                if week_end {
                    wc.push(c[i]);
                    ends.push(i);
                    let n = wc.len();
                    if n >= 10 {
                        ma = wc[n - 10..].iter().sum::<f64>() / 10.0;
                        let o = c[i] - ma;
                        w_osc.push(o);
                        let e = ema.last().map_or(o, |&e: &f64| e + 0.2 * (o - e));
                        ema.push(e);
                    }
                    if n >= 3 {
                        if wc[n - 2] >= wc[n - 3] && wc[n - 1] < wc[n - 2] {
                            idx_hi = ends[n - 2];
                        }
                        if wc[n - 2] <= wc[n - 3] && wc[n - 1] > wc[n - 2] {
                            idx_lo = ends[n - 2];
                        }
                    }
                }
                if !(fin(ma) && fin(c[i])) {
                    return None;
                }
                let d = c[i] - ma;
                let u = if unit > 0.0 { unit } else if nya { 10.5737 } else { ma * 0.02 };
                let (up_cross, dn_cross) = (prev_d <= 0.0 && d > 0.0, prev_d >= 0.0 && d < 0.0);
                prev_d = d;
                let (mut buy, mut sell): (Option<&str>, Option<&str>) = (None, None);
                let mut short_ok = true;
                if week_end && w_osc.len() >= 3 {
                    let k = w_osc.len() - 1;
                    let (w, w1, w2) = (w_osc[k], w_osc[k - 1], w_osc[k - 2]);
                    if w <= -3.0 * u {
                        armed4 = false;
                    } else if w < -2.0 * u && w1 >= -2.0 * u {
                        armed4 = true;
                    }
                    if w <= -3.0 * u && deep.map_or(true, |d| w < d.1) {
                        deep = Some((k, w));
                    }
                    if w > 0.0 {
                        deep = None;
                    }
                    if w1 <= w2 && w > w1 {
                        let t = (k - 1, w1);
                        if deep.is_some_and(|d| w1 <= -3.0 * u && w1 <= d.1) {
                            deep = Some(t);
                        }
                        match deep {
                            Some(d) => {
                                if t.0 >= d.0 + 4 && w1 >= d.1 {
                                    buy = Some("2");
                                    deep = None;
                                }
                            }
                            None => {
                                if troughs.last().is_some_and(|&(pk, pv)| w1 < 0.0 && pv < 0.0 && t.0 >= pk + 3 && w1 >= pv - 0.20 * u
                                    && w_osc[pk..].iter().all(|&v| v > -3.0 * u))
                                {
                                    buy = Some("1");
                                }
                            }
                        }
                        troughs.push(t);
                    }
                    if pos == 1 {
                        if w >= 3.0 * u {
                            hit3 = true;
                        }
                        if w1 >= 2.0 * u && w < 2.0 * u {
                            pen2 += 1;
                        }
                        if w > w1 && high >= 3.0 * u {
                            no_uptick = false;
                        }
                        if w > high {
                            high = w;
                            no_uptick = true;
                        }
                        if pen2 >= 3 {
                            sell = Some("4b");
                        }
                        let m = ema.len() - 1;
                        if m >= 2 && ema[m - 1] <= ema[m - 2] && ema[m] > ema[m - 1] && ema[m - 1] < 0.0 {
                            ema_low = Some(ema[m - 1]);
                        }
                        if sell.is_none() && high >= 2.0 * u && ema_low.is_some_and(|l| ema[m] < l) {
                            sell = Some("4a");
                        }
                    }
                }
                let stopped = pos != 0 && (if pos == 1 { c[i] <= stop } else { c[i] >= stop });
                if pos == 1 {
                    if stopped {
                        sell = Some("stop");
                    } else if sell.is_none() && dn_cross && high >= 2.0 * u {
                        sell = Some("3");
                        if hit3 {
                            let again = prev3.is_some_and(|(day, n)| days(&x.r[i].date) - day <= 183 && n < sells);
                            short_ok = again || (high >= 3.0 * u && no_uptick && w_osc.last().is_some_and(|&v| v < 0.0));
                        }
                    }
                } else {
                    if armed4 && up_cross {
                        buy = buy.or(Some("4"));
                    }
                    if rebuy && up_cross {
                        buy = buy.or(Some("3a"));
                    }
                    if stopped || (pos == 0 && sold && c[i] >= stop) {
                        buy = Some("3b");
                    }
                }
                if pos == 1 {
                    let code = sell?;
                    sells += 1;
                    rebuy = code == "3";
                    if hit3 {
                        prev3 = Some((days(&x.r[i].date), sells));
                    }
                    stop = c[idx_lo..=i].iter().copied().fold(f64::MIN, f64::max) + u;
                    (pos, sold) = if short_ok { (-1, false) } else { (0, true) };
                    armed4 = false;
                    Some((if short_ok { -1 } else { 0 }, format!("sell code {code}")))
                } else {
                    let code = buy?;
                    (pos, sold) = (1, false);
                    stop = c[idx_hi..=i].iter().copied().fold(f64::MAX, f64::min) - u;
                    high = *w_osc.last()?;
                    (pen2, hit3, no_uptick) = (0, high >= 3.0 * u, true);
                    (armed4, rebuy) = (false, false);
                    Some((1, format!("buy code {code}")))
                }
            })
        }
        "apsmts_ttm" => {
            // reference: authors/apsmts-1228/ttm.py
            let (rise, sell3, unit) = (g("rise") > 0.5, g("sell3") > 0.5, g("unit"));
            let nya = x.r[to].ticker == crate::futures::NYA_TICKER;
            let (mut e15, mut e04, mut e, mut prev_r) = (f64::NAN, f64::NAN, f64::NAN, 0.0);
            let (mut up, mut seg_lo, mut seg_hi) = (false, (0usize, 0.0), (0usize, 0.0));
            let (mut troughs, mut peaks): (Vec<(usize, f64)>, Vec<(usize, f64)>) = (vec![], vec![]);
            let (mut area, mut block, mut sec): (Option<f64>, Option<(usize, f64)>, Option<f64>) = (None, None, None);
            let (mut pos, mut state, mut after04) = (0i8, 0u8, false);
            let (mut rally, mut rally_new_high) = (None::<f64>, false);
            run_ls(x, &daily, from, to, lo, |_, i| {
                let (p15, p04) = (e15, e04);
                e15 = if i == 0 { c[i] } else { e15 + 0.15 * (c[i] - e15) };
                e04 = if i == 0 { c[i] } else { e04 + 0.04 * (c[i] - e04) };
                if i < 12 {
                    return None;
                }
                let r = (c[i] - c[i - 12]) / if unit > 0.0 { unit } else if nya { 10.5737 } else { e04 * 0.02 };
                let pe = e;
                e = if pe.is_nan() { r } else { pe + 0.2 * (r - pe) };
                if pe.is_nan() {
                    (seg_lo, seg_hi) = ((i, r), (i, r));
                    return None;
                }
                let (turned_up, turned_dn) = (!up && e > pe, up && e < pe);
                if r < seg_lo.1 { seg_lo = (i, r); }
                if r > seg_hi.1 { seg_hi = (i, r); }
                if turned_up {
                    troughs.push(seg_lo);
                    (up, seg_hi, rally, rally_new_high) = (true, (i, r), Some(r), false);
                }
                if turned_dn {
                    peaks.push(seg_hi);
                    (up, seg_lo) = (false, (i, r));
                }
                let (hi25, lo25) = if i >= 37 {
                    let w = &c[i - 25..i];
                    (c[i] > w.iter().copied().fold(f64::NEG_INFINITY, f64::max), c[i] < w.iter().copied().fold(f64::INFINITY, f64::min))
                } else {
                    (false, false)
                };
                if let Some(h) = rally {
                    rally = Some(h.max(r));
                    rally_new_high |= hi25;
                }
                if r >= 3.8 { state = 2; } else if r >= 3.0 { state = state.max(1); }
                if r <= -3.0 && block.map_or(true, |b| prev_r > -3.0 || r < b.1) {
                    (block, sec) = (Some((i, r)), None);
                }
                prev_r = r;
                if r <= -2.0 && r > -3.0 { area = Some(area.map_or(r, |a: f64| a.min(r))); }
                if pos != 1 {
                    let mut buy: Option<&str> = None;
                    if block.is_none() || after04 {
                        if turned_up && troughs.len() >= 2 {
                            let ((d1, v1), (d2, v2)) = (troughs[troughs.len() - 2], troughs[troughs.len() - 1]);
                            let in_area = |v: f64| v > -3.0 && v <= -2.0;
                            if in_area(v1) && in_area(v2) && v2 >= v1 {
                                buy = Some("1A");
                            } else if v2 > v1 && v1 > -3.0 && (15..=30).contains(&(d2 - d1)) {
                                buy = Some("1B");
                            }
                        }
                        let one = if rise { up && seg_lo.1 > -3.0 && seg_lo.1 <= r - 1.0 } else { area.map_or(false, |a| r >= a + 1.0) };
                        if buy.is_none() && one { buy = Some("1A"); }
                    } else if block.map_or(false, |b| i - b.0 >= 20) {
                        let s = sec.map_or(r, |s: f64| s.min(r));
                        sec = Some(s);
                        if e > pe || r >= s + 1.0 { buy = Some("3"); }
                    }
                    if buy.is_none() && hi25 { buy = Some("2"); }
                    if let Some(code) = buy {
                        let fast = if after04 { "-4" } else { "" };
                        (pos, area, block, after04) = (1, None, None, false);
                        return Some((1, format!("buy rule {code}{fast}")));
                    }
                }
                if pos == -1 {
                    return None;
                }
                let breach: u8 = if state == 2 && c[i] < e04 && e04 < p04 { 2 } else if state == 1 && c[i] < e15 && e15 < p15 { 1 } else { 0 };
                let mut short: Option<&str> = None;
                if lo25 {
                    short = Some(if breach == 2 { "2-5" } else { "5" });
                } else if turned_dn && peaks.len() >= 2 && state < 2 {
                    let ((d1, p1), (d2, p2)) = (peaks[peaks.len() - 2], peaks[peaks.len() - 1]);
                    if p2 < 2.0 && 2.0 <= p1 && p1 < 3.8 && (15..=30).contains(&(d2 - d1)) { short = Some("4"); }
                }
                if short.is_none() && state == 0 && up && peaks.last().map_or(false, |p| p.1 >= 2.0 && p.1 < 3.0) && seg_hi.1 < 2.0 && r <= seg_hi.1 - 1.0 {
                    short = Some("4");
                }
                if short.is_none() && state == 0 && !rally_new_high && rally.map_or(false, |h| turned_dn || (up && r <= h - 1.0)) {
                    short = Some("6");
                }
                if turned_dn || short == Some("6") { rally = None; }
                if let Some(code) = short {
                    (pos, state, area, after04) = (-1, 0, None, code.starts_with('2'));
                    return Some((-1, format!("sell short rule {code}")));
                }
                let why = if breach > 0 {
                    format!("sell rule {breach}: close below the falling {} average", if breach == 2 { ".04" } else { ".15" })
                } else if sell3 && pos == 1 && up && r <= seg_hi.1 - 1.0 {
                    "sell rule 3: oscillator 1.00 below its high".into()
                } else {
                    return None;
                };
                (state, after04) = (0, breach == 2);
                if pos != 1 {
                    return None;
                }
                pos = 0;
                Some((0, why))
            })
        }
        "apsmts_zero_balance" => {
            let (step, sched) = (u("spacing"), g("sched") > 0.5);
            let wk = bars(x, 1);
            let wc: Vec<f64> = wk.iter().map(|&i| c[i]).collect();
            let mut pts: Vec<(usize, f64)> = vec![]; // (week, close) of the reversal points; even = lows
            let mut proj: std::collections::BTreeMap<usize, (usize, f64)> = Default::default(); // point number -> (week, level)
            let mut pos = 0i8;
            run_ls(x, &wk, from, to, lo, |w, _| {
                if w == 0 {
                    pts.push((0, wc[0]));
                    return None;
                }
                let t = pts.last()?.0;
                if w == t + 7 {
                    let top = pts.len() % 2 == 1;
                    let j = (t + 4..=w).fold(t + 4, |j, i| if (top && wc[i] > wc[j]) || (!top && wc[i] < wc[j]) { i } else { j });
                    pts.push((j, wc[j]));
                }
                let n = pts.len();
                for m in [n, n + 1] {
                    if m >= 5 && !proj.contains_key(&m) {
                        proj.insert(m, (pts[n - 1].0 + step * (m - n + 1), pts[m - 2].1 + pts[m - 3].1 - pts[m - 5].1));
                    }
                }
                let by = |a: &&(usize, f64), b: &&(usize, f64)| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1));
                let (wa, va) = *proj.values().filter(|p| p.0 <= w).max_by(by)?;
                let v = proj.values().filter(|p| p.0 > w).min_by(by).map_or(va, |&(wb, vb)| va + (vb - va) * (w - wa) as f64 / (wb - wa) as f64);
                let low_week = proj.iter().any(|(m, p)| m % 2 == 0 && p.0 == w);
                if pos != 1 && wc[w] > v && (!sched || low_week) {
                    pos = 1;
                    Some((1, "weekly close above the zero balance line".into()))
                } else if pos != -1 && wc[w] < v {
                    pos = -1;
                    Some((-1, "weekly close below the zero balance line".into()))
                } else {
                    None
                }
            })
        }
        "apsmts_excess" => {
            let ma = sma(c, u("n"));
            let (pts, pct) = (g("points"), g("pct") / 100.0);
            run_ls(x, &daily, from, to, lo, |_, i| {
                if !fin(ma[i]) {
                    return None;
                }
                let band = if pts > 0.0 { x.dollars(i, pts) } else { ma[i] * pct };
                if c[i] <= ma[i] - band {
                    Some((1, "close a full band below the moving average".into()))
                } else if c[i] >= ma[i] + band {
                    Some((-1, "close a full band above the moving average".into()))
                } else {
                    None
                }
            })
        }
        "apsmts_channel" => {
            let n = u("n");
            let (hl, take) = (g("hl") > 0.5, g("target") > 0.5);
            let (top, bot) = if hl { (&x.h, &x.l) } else { (c, c) };
            // shortcut: an intraday break fills at that day's close, not at the channel level; add stop-order fills if asked
            let (mut pos, mut goal) = (0i8, f64::NAN);
            run_ls(x, &daily, from, to, lo, |_, i| {
                if i < n {
                    return None;
                }
                let max = top[i - n..i].iter().copied().fold(f64::NEG_INFINITY, f64::max);
                let min = bot[i - n..i].iter().copied().fold(f64::INFINITY, f64::min);
                let (up, dn) = (top[i] > max, bot[i] < min);
                if up && (pos != 1 || !dn) {
                    if pos != 1 {
                        (pos, goal) = (1, max + (max - min));
                    }
                    if !take || top[i] < goal { // NaN goal = target already taken: stay flat
                        return Some((pos, "break above the highest level of the period".into()));
                    }
                } else if dn {
                    if pos != -1 {
                        (pos, goal) = (-1, min - (max - min));
                    }
                    if !take || bot[i] > goal {
                        return Some((pos, "break below the lowest level of the period".into()));
                    }
                }
                let hit = take && ((pos == 1 && top[i] >= goal) || (pos == -1 && bot[i] <= goal));
                if hit {
                    goal = f64::NAN; // flat until the opposite break
                    return Some((0, "channel depth target reached".into()));
                }
                None
            })
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ema_matches_the_books_worked_example() {
        // p.8: 53.00 then 53.50 with 0.18 -> 53.09; then 52.75 -> 53.025
        let e = ema_a(&[53.0, 53.5, 52.75], 0.18);
        assert!((e[1] - 53.09).abs() < 1e-9);
        assert!((e[2] - 53.0288).abs() < 1e-4);
    }
    #[test]
    fn days_and_weekdays() {
        assert_eq!(days("1970-01-01"), 0);
        assert_eq!((days("2024-01-10") + 3).rem_euclid(7), 2); // a Wednesday
    }
    #[test]
    fn shift_delayed_exit_is_not_the_preceding_sell_signal() {
        // sell at 125 is above the one at 90 (disregarded), delayed exit at 100; the next crossing at 122 is below 125, so it sells
        let c: Vec<f64> = [vec![100.; 30], vec![101., 90.], vec![130.; 18], vec![125., 100., 100., 135., 122.]].concat();
        let mut r = super::super::sctraub::tests::bars(c.len());
        for (b, v) in r.iter_mut().zip(&c) {
            (b.open, b.high, b.low, b.close) = (*v, *v, *v, *v);
        }
        let t = run("apsmts_shift", &Ctx::new(&r, &r, &[]), 26, r.len() - 1, &Params::new()).unwrap();
        let got: Vec<(usize, usize, bool)> = t.iter().map(|z| (z.legs[0].i, z.exit_i, z.open)).collect();
        assert_eq!(got, [(30, 31, false), (32, 51, false), (53, 54, false)]);
    }
}
