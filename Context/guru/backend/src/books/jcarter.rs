//! John F. Carter: "Mastering the Trade" (3rd ed., McGraw-Hill 2018; book id `jcmtt`), with held cards for "Trading the Euro: Box It,
//! Squeeze It, Love It, Leave It" (article, `jcteu`), "My 5-Minute Method for Trading the Mini-Dow for a Living" (`jcym5`), "Online Day
//! Trading Seminar on Grains" (with Hubert Senters, `jcags`) and the "CBOT Trading Lessons WorkBook" (`jccbot`).
//! Reading: claude-continuation-20261020/authors/jcarter/agents/. Live (daily bars): the Squeeze (Ch.11, p.248-254), HOLP/LOHP
//! (Ch.17, p.349-358) and the Propulsion pull-back to the 8-period EMA (Ch.18, p.373-378). The book trades futures, forex and US
//! stocks; indices, ETFs and stocks, US and India, are a declared application.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "jcmtt";
pub const REVIEWED: &[&str] = &["jcmtt_squeeze", "jcmtt_holp", "jcmtt_propulsion", "jcmtt_rtm", "jcmtt_pivots", "jcmtt_gaps", "jcmtt_trin", "jcmtt_vix", "jcmtt_squeeze5", "jcmtt_scalper", "jcmtt_bricks", "jcmtt_weekly", "jcmtt_sixpoint", "jcmtt_high_fade"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const SQUEEZE_NOTE: &str = "[Declared readings, not from the book] TradeStation defaults as the book says (p.248): Bollinger Bands = 20-bar simple average +/- 2 population standard deviations of the close; Keltner Channels = 20-bar simple average of the close +/- 1.5 x the 20-bar simple average of the true range (first bar: high - low); 'Bollinger Bands inside the Keltner Channels' = upper band below the upper channel and lower band above the lower channel (a black dot); the signal = the first bar that is not inside after at least one inside bar (the first gray dot; one black dot is enough, p.253). Momentum index = close - close 12 bars ago (TradeStation Momentum, 12 periods, p.251). Daily bars: the signal is known at the close, the market order fills at the next open; long if momentum > 0, short if < 0, none at exactly 0 (the 'below zero yet ascending' exception, p.250, contradicts the zero-line rule of p.248/252 and is the option asc = 1). Exit at the next open after the first lower momentum high (long: momentum below the previous bar's; short: above, p.253-254). Protective stop: the book's per-market points/dollars (p.250) do not carry across instruments; its own fallback 'place the 14-period average true range (ATR) on your chart, double the current value, and use that as your stop' (p.249) is the default: entry -/+ 2 x ATR(14, simple) at the signal bar, resting from the bar after entry, filled at the level or at a gapped open; stop_atr = 0 = no stop. Stops are not trailed (p.251). One position at a time; flat at the window start. [Unstated choices, honest count 9 (R4 #400/#408)] (1) Bollinger Bands use the population standard deviation; (2) Keltner Channels use the simple average of the true range; (3) 'inside' = upper band below the upper channel and lower band above the lower channel; (4) the signal bar is the first bar not inside after at least one inside bar (one black dot is enough); (5) momentum = close minus the close 12 bars ago; (6) fill at the next open, no trade at zero momentum; (7) exit at the open after the first lower momentum high; (8) the stop = 2 x simple ATR(14) at the signal bar; (9) one position at a time, flat at the window start. Options, off by default: (p.297) half off at the loss of momentum, stop to the entry, the rest after two TTM trend bars of the other colour in a row, a bar being blue when the average of the six closes before it is in the upper half of those six bars' range (declared); (p.283) only signals in the direction of the last squeeze fired on completed weekly bars. TTM Wave C (p.285) is not defined by the book and is not coded.";
const HOLP_NOTE: &str = "[Declared readings, not from the book] 'Making new 20-day highs' = the bar's high is the highest high of the last 20 bars including it (lows mirrored); that bar is the high bar, and a later higher high replaces it ('the next bar goes even higher, then this new, higher bar becomes the high bar', p.352). Short at the close of the first bar that closes below the high bar's low; long at the close of the first close above the low bar's high (examples p.352-358 enter at the close). Initial stop = the high (low) of the high (low) bar; from the third bar of the trade (the entry bar is the first) the two-bar trailing stop = the highest high (lowest low) of the two previous bars. Exits are on the close: a close beyond the stop level ('I'm looking for a close above these levels as a signal to exit', p.355), filled at that close. The 'held on the stop bar' remark of p.350 rule 5 refers to a chart and is not used. After an exit a signal on the same close can open the opposite side (p.353). A used high/low bar is cleared; one position at a time; flat at the window start. [Unstated choices, honest count 8 (R4 #400/#408)] (1) 'making new 20-day highs' = the bar's high is the highest of the last 20 bars including it (lows mirrored); (2) a later higher high replaces the high bar; (3) entry at the close of the first bar that closes beyond the high bar's low (the low bar's high); (4) the two-bar trailing stop starts from the third bar of the trade, the entry bar being the first; (5) an exit is a close beyond the stop level, filled at that close; (6) an exit close can open the opposite side on the same close; (7) a used high/low bar is cleared; (8) one position at a time, flat at the window start.";
const PROP_NOTE: &str = "[Declared readings, not from the book] EMA = TradeStation XAverage (factor 2/(n+1), seeded with the first close). Long set-up on the close: 8-EMA above the 21-EMA and the close above the 8-EMA; the next day a buy limit at that 8-EMA ('pull-back to the 8-period EMA', p.373; 'trailing bid', p.377) fills when the low reaches it, at the level or at a lower open. Initial stop = the lower of the 21-EMA (set-up close) and entry x (1 - 4%) ('the 21-period EMA or 4 percent of the stock price, whichever is greater', p.373); target = entry x (1 + 8%) on stocks; on indices and ETFs the book's stock-index values are the default (lead decision 194: 'instead of an 8 percent target, I just use a 1 percent target and a 0.5 percent stop to start', p.374), i.e. stop = the lower of the 21-EMA and entry x (1 - 0.5%), target entry x (1 + 1%); once a close is 4% above the entry (the watermark, p.373/377) the stop becomes the 21-EMA of each close, never lowered. Stop and target rest from the bar after entry, the stop fills at the level or a gapped open, the target at the level or a gapped open; if both are reachable in one bar the stop is taken. Shorts mirror. The book gives no index watermark: the 4% watermark is kept on every instrument, so with the 1% index target the 21-EMA trail never starts before the target on indices and ETFs. p.stop_pct / p.target_pct set other values (0 = the book's value for the instrument). One position at a time; flat at the window start. [Unstated choices, honest count 8 (R4 #400/#408)] (1) the EMA is TradeStation XAverage, seeded with the first close; (2) set-up on the close: 8-EMA above the 21-EMA and the close above the 8-EMA; (3) the entry is a buy limit at the 8-EMA the next day; (4) the initial stop is the lower of the 21-EMA and 4% although the book says whichever is greater; (5) the index/ETF 1% target and 0.5% stop are taken as the default values; (6) the 4% watermark is kept on every instrument; (7) stop and target rest from the bar after entry; (8) the stop is taken if both are reachable in one bar.";

const RTM_NOTE: &str = "[Declared readings, not from the book] The book prints (p.236-240): a mean set to 13 (an EMA, p.235) with bands 1.5 x ATR(14) around it; only trade in the direction the bands slope; buy the pull-back to the mean and take 1 ATR (\"or even slightly less\"); the trade is off once a squeeze has fired, until its histogram loses momentum. Squeeze as on the Squeeze card (20/2/1.5, momentum 12). The order is a resting limit at the previous day's 13-EMA after a close beyond it; a position already open keeps its target and stop when a squeeze fires. Choices (3): (1) the slope is the 13-EMA against its value 5 bars earlier; (2) the stop is at the outer band (p.237), 2 x ATR from entry (p.238) is the option; (3) ATR, stop and target are fixed at entry. The stop can fill on the entry bar, the target from the next bar. Not applied: the scratch exit and the half-size doubling at the lower band (p.237-238). One position at a time; flat at the window start. No printed result.";

const GAP_NOTE: &str = "[Declared readings, not from the book] Book (p.169-183) on SPY 1-minute bars: the gap is the 9:30 open less the last one-minute close of the day before; 1 ES point = 10 SPY cents, so the minimum is 10 cents and the stop changes at 40 cents (a change of unit). Choices (2): (1) the book grades gaps by premarket volume of single stocks and stands aside when it is high; that volume is not held, so every gap is traded as a low-volume gap; (2) a gap of exactly 40 cents takes the 1:1 stop. Inside one minute the stop is taken before the target. Options, off by default: half off at 50% of the gap fill (p.171-172, 183); no trade on Mondays, third Fridays and the first trading day of a month (p.172; the Friday is taken by date, a holiday expiry is not moved). Unverified, no printed result.";

const VIX_NOTE: &str = "[Declared readings, not from the book] CBOE VIX daily close against its own 20-day Bollinger Band (2 population standard deviations); a day without a VIX value gives no band for 20 days. On Indian instruments India VIX is used instead (declared application). The book calls such a day a market bottom in the making (p.143) and shows it on SPY; it states no order and no exit. Choices (3): (1) the VIX must close at or above the band, a touch during the day does not count; (2) bought at that close, one position at a time; (3) sold at the first close with the VIX at or below its 20-day average. The book gives no result figure. Unverified.";
const SQUEEZE5_NOTE: &str = "[Declared readings, not from the book] SPY 1-minute bars made into 5-minute bars, the chart running on from one day to the next. Signal at the close of the first bar with the Bollinger Bands (20, 2) back outside the Keltner Channels (20, 1.5: simple average of the close and of the true range); side from the sign of the 12-bar momentum (close less the close 12 bars before). Market order at the next bar's open. Out at the next bar's open after the first weaker momentum bar (p.251 item 7) or after the bands go back inside (p.255: \"I just get out\"). Stop 20 SPY cents: the book's 2 ES points with 1 ES point = 10 SPY cents (change of unit). Choices (3): (1) regular session only, where the book uses a 24-hour chart; (2) flat at the close; (3) p.250 adds that momentum below zero but rising is also a long: not coded, the book gives no way to rank it against the sign rule. The book shows single examples and no result figure. Unverified.";
const SCALPER_NOTE: &str = "[Declared readings, not from the book] SPY 1-minute bars made into 15-minute bars (option: 60), the chart running on from one day to the next. Signal at the close of the third higher (lower) close in a row; only a reversal of the last signal counts (p.303). p.301 also says his indicator ignores three lower closes that stay above the signal bar's low; the trading rules on p.302 do not repeat it, and held to the first bar of the last signal it leaves 27 trades in 25 years of 15-minute bars (the level goes stale), so it is not coded. No stop on intraday bars (p.302). 15-minute trades are closed at the day's last price; 60-minute trades are held until the reverse signal. Choices (2): (1) regular session only, where the book uses a 24-hour chart; (2) out at 16:00 instead of 16:10. The daily-chart version is the Carter workbook card cbotsc_price_scalper. Unverified.";
const BRICKS_NOTE: &str = "[Declared readings, not from the book] SPY 1-minute bars. Bricks are a three-line break of 5-minute closes: a new brick in the same direction for a close past the last brick, the other colour for a close past all of the last three. While the bricks are down a buy stop rests at the top of the third brick back and is moved with each new brick (p.322); sales reversed. Stop 20 SPY cents, half off at +15 cents, the rest out when price breaks the third brick back the other way or at that stop; no trailing (p.322 item 6; 10 YM points = 10 SPY cents, a change of unit). In a minute that reaches both stop and target the stop is taken. Choices (4): (1) the three-line-break drawing; (2) regular session only, where the book uses a 24-hour chart; (3) flat at the close; (4) one entry for each run of one colour. p.321 step 5 prints a second exit (10-point stop, half at +10, a quarter at +20, stop moved), not coded. No result figure in the book. Unverified.";
const WEEKLY_NOTE: &str = "[Declared readings, not from the book] Weekly bars from the daily closes. Long at a weekly close above the 10-week simple average while that average is above the 34-week exponential average (p.402); short sales reversed. Entry at that week's last close. Choice (1): out at a weekly close beyond the 34-week average; the book prints no exit, only that leaving at the first close through one average was too tight and that the pair is the more lenient way (p.401). The monthly squeeze that picks the market (p.400) is not applied. Unverified.";
const SIX_NOTE: &str = "[Declared readings, not from the book] SPY 1-minute bars; 6 ES points = 60 SPY cents (a change of unit). When price has run 60 cents from a turning point with no retracement, a limit order takes the other side there. Choices (4): (1) a meaningful retracement is 20 cents (2 points) back from the run's extreme; (2) stop and exit are one trailing stop 20 cents from the best price since entry, the 2-point trail p.452 prints for another trade; no target is printed; (3) regular session only; (4) flat at the close. One trade for each run. Worst case inside a minute (the stop can follow the fill). No result figure. Unverified.";
const TRIN_NOTE: &str = "[Declared readings, not from the book] NYSE TRIN daily close (extra_data/us, 1965-03-01 to 2020-02-10; a day without a value gives no signal). The book gives the two levels and a next-day expectation, which it uses to choose the side of the next day's set-ups (p.129). Choices (2): (1) it is traded by itself, in at the signal close; (2) out at the next close. The book's 80% is not reproduced: on the S&P 500 (Norgate $SPX, 1965-2020) the next close moved the expected way after 50.2% of 470 readings above 2.0 and 44.1% of 1,373 below 0.60 (up to 2005: 46.5% and 43.5%). Unverified.";

const PIVOT_NOTE: &str = "[Declared readings, not from the book] Book (p.184-195), SPY 1-minute bars with the printed stock settings: limit orders 5 cents in front of a level; the levels are the daily, weekly and monthly floor pivots and the daily midpoints; after price goes through a level and a quarter of the way to the next, bid (or offer) the first retracement to it; always fade the first move to the central daily pivot (p.188); half off in front of the next level, stop then just beyond the entry level, the rest in front of the level after; levels at most 10 cents apart count as one; stop 20 cents under $10 plus 10 cents per further $10 (the book's $75 example says 80 cents, its own steps give 90); gap play first, else from 9:45; fade the daily R3 and S3; no new trade from 15:30; out 15:58; done after two losers in a row. Choices (4): (1) the ES 5-minute volume condition (25,000 contracts) is not applied: every day is handled as a trending day; (2) points are turned into SPY cents (1 ES point = 10 cents: the playable gap; 40 YM points = 40 cents); (3) the first move to the pivot is counted from 9:30, so one that happens before 9:45 is over; (4) the 40-point midpoint test is made for each pair of daily levels. Levels come from the regular session's high, low and close. Worst case inside a minute (stop before target, no target on the entry minute). The choppy-day version needs YM/ES minutes. No printed result. Option, off by default (p.258, 'never fight the five-minute squeeze'): no fill against a squeeze fired on the 5-minute chart, from the next bar until its momentum weakens or the bands are back inside (the jcmtt_squeeze5 card's chart).";
const HIGH_FADE_NOTE: &str = "[Declared adaptation] The book's second exit, after key support breaks (a close above the high of the lowest 60-minute bar), is dropped: key support is drawn by eye and 60-minute stock history is not held. [Declared readings, not from the book] (1) 'Significant decrease' in volume = the new-high day trades at most half the volume of the earlier high day (the book's example shows one quarter). (2) The earlier high = the highest day of the last earlier run of 52-week highs, runs being separated by 5 or more sessions without one; price, 7-period RSI and volume are compared with that day. (3) The close back below it must come within 5 sessions of the diverging high. Shorts only; US stocks only (the 25-cent stop is a US dollar amount). The 25 cents is added to split-adjusted prices, so on a stock that has since split it is more than 25 cents as traded.";

pub fn catalogue() -> Vec<StrategyDef> {
    use Status::*;
    let nt = |id, name, group, book, why, rules| StrategyDef { id, name, group, session: 0, dir: "Long/Short", status: NotTestable(why), needs_volume: false,
        needs_vix: false, needs_series: &[], book, rules, notes: "Held after the 2026-10-25 reading (authors/jcarter/agents).", claim: None };
    let live = |id, name, group, rules, notes| StrategyDef { id, name, group, session: 0, dir: "Long/Short", status: Live, needs_volume: false,
        needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None };
    vec![
        live("jcmtt_squeeze", "The Squeeze: Bollinger Bands back outside the Keltner Channels", "Mastering the Trade · Ch.11 The Squeeze (p.248-254)",
            &["F|\"The quiet periods I'm looking for are identified when the Bollinger Bands narrow in width to the point where they are actually inside of the Keltner Channels ... The trade signal occurs when the Bollinger Bands then move back outside the Keltner Channels. I use a 12-period momentum index oscillator to determine whether to go long or short\" (p.248); \"20 and 1.5 for the Keltner Channels and 20 and 2 for the Bollinger Bands\" (p.248)",
              "E|\"Once the first gray dot appears after a series of black dots, I go long if the histogram is above zero. Once the signal fires, I just place a market order\" (p.249-250)",
              "X|\"My target is based purely on the momentum of the trade. Once the momentum index signal starts to weaken, I get out of the trade at the market\" (p.251); \"As long as it makes higher highs, I stay in the trade. When it makes its first lower high, I will get out\" (p.253)",
              "X|\"if you are unsure of what stop to use, then you can place the 14-period average true range (ATR) on your chart, double the current value, and use that as your stop\" (p.249); \"I don't trail stops\" (p.251)"],
            SQUEEZE_NOTE),
        live("jcmtt_holp", "HOLP and LOHP: close beyond the high bar's low / the low bar's high", "Mastering the Trade · Ch.17 HOLP and LOHP (p.349-358)",
            &["F|\"Identify a trending market, or an individual stock, that is ideally making new 20-day (or period) highs\" (p.349)",
              "E|\"Identify the high bar in the uptrend ... Once I identify the high bar, I will then go short once price action closes below the low of this high bar\" (p.350)",
              "X|\"The initial stop is the high of the high bar. If I am still in the trade on the third day, or period, I will start to use a two-bar trailing stop. I will exit this trade when the current bar closes above the price level represented by the two-bar trailing stop\" (p.350)",
              "E|Buys reversed: \"I want to buy a close above the high of the low day\" (p.352); exit \"the S&Ps close below the low of the previous two bars\" (p.353)"],
            HOLP_NOTE),
        live("jcmtt_propulsion", "Propulsion play: pull-back to the 8-EMA above the 21-EMA, 4% stop / 8% target (indices and ETFs 0.5% / 1%)", "Mastering the Trade · Ch.18 Propulsion Plays (p.373-378)",
            &["F|\"The only indicators I place on the daily chart are an 8- and a 21-period exponential moving average (EMA). For longs, I want to see the 8-period EMA trading above the 21-period EMA\" (p.373)",
              "E|\"The specific setup I'm looking for, once the 8-period EMA has crossed above the 21-period EMA, is a pullback to the 8-period EMA\" (p.373); \"my entry point will be a pullback to the 8-period EMA. The next day I am filled at 79.28 when the market pulls back to the 8-period EMA\" (p.376)",
              "X|\"The initial stop is the 21-period EMA or 4 percent of the stock price, whichever is greater\" (p.373); \"Once I'm up 4 percent on the position (I call this my watermark level), I will move up my stop to the 21-period EMA. I will then use this 21-period EMA as a trailing stop until my target or trailing stop is hit\" (p.373)",
              "X|\"My target is an 8 percent move in the price of the stock from my entry price ... On a daily chart [stock index futures], instead of an 8 percent target, I just use a 1 percent target and a 0.5 percent stop to start\" (p.373-374)"],
            PROP_NOTE),
        StrategyDef { dir: "Short", needs_volume: true, ..live("jcmtt_high_fade", "52-week-high fade: new high on weaker RSI and volume, short the close back below the earlier high", "Mastering the Trade · Ch.1 (p.40-42)",
            &["F|\"For stocks that are making new highs, look for a significant decrease in volume\" and \"a bearish divergence using a seven-period RSI\" (p.41)",
              "E|\"Short the stock the day after it closes below the previous 52-week high\" (p.41)",
              "X|\"She places a stop at 25 cents above the all-time highs\"; \"This is a stop-market order\" (p.41)",
              "X|\"To exit, use a close above the high of the low day while above key support\"; \"Don't trail stops\" (p.41)"],
            HIGH_FADE_NOTE) },
        live("jcmtt_rtm", "Reversion to the mean: pull-back to the 13-EMA in the slope's direction, target 1 ATR", "Mastering the Trade · Ch.10 (p.236-240)",
            &["F|\"I have the 'mean' price (the middle dotted band) set to 13, and I set the bands to be 1.5 times that average true range\" (p.236); \"The bands are sloping upward, indicating, surprise, an uptrend. Because of this, I'm interested in initiating only long trades\" (p.237); \"this trade becomes irrelevant once a squeeze fires off\" (p.238)",
              "E|\"At point 4, we get a pullback to the mean. I initiate a long\" (p.237)",
              "X|\"I'm really interested in capturing only 1 ATR worth of movement, or even slightly less than that\" (p.237)",
              "X|\"For best results, have stop losses, in this case, just outside the lower bands\" (p.237)"],
            RTM_NOTE),
        live("jcmtt_pivots", "Floor pivots on a trending day: buy the first retracement to a broken level, half at the next, half at the one after", "Mastering the Trade · Ch.8 (p.184-195)",
            &["F|Floor pivot, R1-R3 and S1-S3 of the previous day, week and month, and the daily midpoints (p.184-188)",
              "E|\"I will always fade the first move to the daily pivot.\" (p.188)",
              "E|\"If there is a gap down, then I buy a decline into the closest pivot level. If there isn't a playable gap ... then I will wait until 9:45\" (p.193)",
              "E|\"wait for the markets to penetrate a pivot level and move up at least a quarter of the way to the next pivot level ... set up a bid to buy the first retracement\" (p.193); \"For ... individual stocks, 5 cents\" (p.193)",
              "X|\"close the first half at the next pivot level and the second half at the pivot level after that\"; \"a stop of 20 cents\" under $10, 10 cents more per $10; after the first target the stop moves to the entry pivot (p.193)",
              "F|\"I don't initiate any new positions after 3:30 p.m.\"; out at 3:58; \"After two losers in a row, I'm done\"; above R3 or below S3 \"I will always fade the move\" (p.193)"],
            PIVOT_NOTE),
        StrategyDef { status: NeedsData("the rule is complete (at 15:52 fade the move since 15:30 if at least 1 ES or 10 YM points, stop 2 or 20 points, out at 16:13), but it needs ES or YM one-minute bars to 16:13, which are not held; SPY and the cash index end at 16:00"),
            ..nt("jcmtt_352", "The 3:52 play: fade the move since 15:30", "Mastering the Trade · p.332-347", BOOK, "", &[]) },
        live("jcmtt_gaps", "Opening gap fade: against a gap of 10 SPY cents or more at the open, out at the prior close", "Mastering the Trade · Ch.7 (p.169-183)",
            &["E|\"A gap must be at least 10 YM points or 1 ES point\"; \"when the regular cash market opens at 9:30 a.m. eastern, I buy the YM or ES at the market. The DIA and SPY can also be used\" (p.173); gap up sells are reversed",
              "X|\"My target is the gap fill itself\"; \"under 40 YM or 4 ES points, I use a 1½:1 risk/reward ratio\" (stop = 1.5 x gap), over it 1:1; \"I don't trail stops\"; out at the close; one trade a day (p.173)",
              "F|A trade needs the 9:30 minute; the file starts at 9:31 or 9:32 on 234 days of 2000 and 74 of 2001, so 2000 has almost no gap trades"],
            GAP_NOTE),
        StrategyDef { needs_series: &["TRIN"], ..live("jcmtt_trin", "TRIN close: long for one day above 2.0, short for one day below 0.60", "Mastering the Trade · Ch.5 (p.129-130)",
            &["E|\"If the trin closes above 2.0, the market has an 80 percent chance of rallying the next day. If the trin closes below 0.60, the market has an 80 percent chance of selling off the next day.\" (p.129)",
              "X|The claim is about the next day only: out at the next day's close"],
            TRIN_NOTE) },
        live("jcmtt_sixpoint", "Six points with no retracement: take the other side (the pain of the late traders)", "Mastering the Trade · Ch.23 (p.452-453)",
            &["E|\"When I see a 6-point move without a retracement\" ... \"I step in and take the opposite side of this move\" (p.452-453)",
              "X|no exit is printed; here a 2-point trailing stop and the close (declared)",
              "F|The 6 points are read as a fixed 60 SPY cents while SPY went from about 100 to 600, so the recent years' trades are noise-sized moves. Of 77,219 trades: 2000-02 5,355; 2003-06 1,605; 2007-11 8,495; 2012-17 5,600; 2018-19 6,365; 2020-25 49,799. If a 10-cent retracement already ends the run: 53,251"],
            SIX_NOTE),
        live("jcmtt_weekly", "Weekly trend entry: 10-week average above the 34-week, weekly close above the 10: buy; out below the 34", "Mastering the Trade · Ch.19 (p.401-402)",
            &["E|\"I want to enter my long trades when the 10 is above the 34, and the price closes above the 10 on a weekly basis.\" (p.402; sales reversed)",
              "X|no exit is printed; here a weekly close beyond the 34-week exponential average (declared)"],
            WEEKLY_NOTE),
        live("jcmtt_bricks", "Bricks: buy stop at the top of the third down brick back, half off at +15 cents, rest on the opposite signal", "Mastering the Trade · Ch.15 (p.321-325)",
            &["E|\"count backward to the third brick in the formation. Then draw a horizontal line across the top of this third brick back. Once the price action breaks above this horizontal line, go long.\" (p.321; sales reversed)",
              "F|\"A series of three consecutive higher closes will form an 'up' brick\" (p.321; lower closes: 'down'). Read as a three-line break, which fits rules 2-4 and the trailing line of the p.322 example; one brick per three closes is another reading",
              "X|\"use a 20-point stop. I will exit half my position at +15 points and then stay in the trade until there is a brick that has formed in the opposite direction\" (p.322)"],
            BRICKS_NOTE),
        live("jcmtt_scalper", "Scalper alert intraday: with three higher closes long, with three lower closes reverse; flat at the close", "Mastering the Trade · Ch.14 (p.301-305)",
            &["E|\"After three consecutive higher closes, I go long at the market at the close of the third bar in the sequence.\" (p.302; sales reversed)",
              "X|\"The trade is valid until three consecutive lower closes occur\"; no stop on intraday charts; an intraday trade is closed at the end of the day (p.302-303)"],
            SCALPER_NOTE),
        live("jcmtt_squeeze5", "Five-minute squeeze: market order when the bands come back out, side by momentum, out when momentum weakens", "Mastering the Trade · Ch.11 (p.249-260)",
            &["E|\"Once the first gray dot appears after a series of black dots, I go long if the histogram is above zero. Once the signal fires, I just place a market order.\" (p.250; sales reversed)",
              "X|\"Once the momentum index signal starts to weaken, I get out of the trade at the market.\" (p.251); \"ES: 2 points\" stop (p.250); no trailing stop"],
            SQUEEZE5_NOTE),
        StrategyDef { needs_series: &["VIX.Close"], ..live("jcmtt_vix", "VIX at its upper Bollinger Band: buy, sell when the VIX is back at its average", "Mastering the Trade · Ch.5 (p.143-144)",
            &["E|\"anytime the $VIX rallies up to the top of the Bollinger Bands, and especially when it closes above the Bollinger Bands, not only is a market bottom in the making, but a potentially violent rally is as well.\" (p.143)",
              "X|No exit stated: see the declared choice"],
            VIX_NOTE) },
        nt("jcmtt_intraday", "Tick fades and tick-chart plays", "Mastering the Trade · Ch.8, 9, 16", BOOK,
           "what is left of the intraday chapters needs intraday NYSE TICK readings or tick charts, which the vault does not hold; the pivot, five-minute squeeze, scalper alert and brick plays are cards of their own on SPY minutes",
           &["E|TICK +1000/-1000 fades (Ch.8)"]),
        nt("jcmtt_waves", "Waves, anchor charts and trader essays", "Mastering the Trade · Ch.10, 12, 13, 19-24", BOOK,
           "chart reading and trader essays: the wave indicator settings are not given as complete rules; the reversion to the mean, weekly trend entry and 6-point run of these chapters are cards of their own",
           &[]),
        nt("jcteu_box", "Euro box play and squeeze", "Trading the Euro: Box It, Squeeze It, Love It, Leave It", "jcteu",
           "the box is drawn by hand ('take a horizontal line and start marking highs and lows', two tests of each side) on EUR/USD (no forex data in the vault); the squeeze is the Mastering the Trade rule",
           &["E|\"Place a buy stop order one tick above the high end of the box. Place a sell stop order one tick below the low of the box\"", "X|target = the width of the box"]),
        nt("jcym5_pivots", "5-minute pivot entry strategy on the mini-sized Dow", "My 5-Minute Method for Trading the Mini-Dow", "jcym5",
           "intraday YM futures with fixed 20-point stops and pivot +/- 3 point orders; YM intraday data are not in the vault and level choice ('multi-pivot', midpoints when levels are 40+ points apart) is judged",
           &["E|limit orders at daily/weekly pivots and midpoints +/- 3 points; \"My initial stop is almost always 20 points\""]),
        nt("jcags_grains", "Grain futures day and swing setups (with Hubert Senters)", "Online Day Trading Seminar on Grains", "jcags",
           "Lane PH (14 Nov 2026, D1 RULE UNCHECKED row, R4 #293 (4)): daily corn, wheat and soybean futures are now held (Norgate &ZC/&ZW/&ZS, cents), and the cent stops would run literally, but the seminar (AGSSeminar.pdf, re-read in full) has no daily rule: the day-trading setups are on 3- or 5-minute pit-session charts ('let the markets trade for 30 minutes, then start taking the breaks of the highs and lows'), 144-tick charts and 15-minute 21-EMA closes (no grain minute bars exist), the 'Manage the Trade' third target is 'discretionary', and the swing setups place stops at hand-drawn RSI and price trendlines (slides 48-52) with a 'discretionary' second target. Held", &[]),
        nt("jccbot_lessons", "CBOT trading lessons (mini-sized Dow)", "CBOT Trading Lessons WorkBook", "jccbot",
           "introductory futures lessons and the YM pivot method (intraday, fixed points)", &[]),
    ]
}

fn mine(id: &str) -> bool { ["jcmtt_", "jcteu_", "jcym5_", "jcags_", "jccbot_"].iter().any(|p| id.starts_with(p)) }

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "jcmtt_squeeze" => ("jcmtt_squeeze", "Carter, the Squeeze", "BB 20/2 inside KC 20/1.5, momentum 12"),
        "jcmtt_holp" => ("jcmtt_holp", "Carter, HOLP / LOHP", "20-day high/low bar, two-bar trail"),
        "jcmtt_high_fade" => ("jcmtt_high_fade", "Carter, 52-week-high fade", "new high on weaker RSI(7) and volume, stop ATH + 0.25"),
        "jcmtt_propulsion" => ("jcmtt_propulsion", "Carter, Propulsion play", "8/21 EMA, stop 4% (index 0.5%), target 8% (index 1%)"),
        "jcmtt_gaps" => ("jcmtt_gaps", "Carter, opening gap fade", "SPY 1-minute, gap of 10 cents or more, target the prior close"),
        "jcmtt_trin" => ("jcmtt_trin", "Carter, TRIN close", "above 2.0 long, below 0.60 short, one day"),
        "jcmtt_pivots" => ("jcmtt_pivots", "Carter, floor pivots (trending day)", "SPY 1-minute, stock stop and offset, two targets"),
        "jcmtt_vix" => ("jcmtt_vix", "Carter, VIX at the upper band", "VIX 20/2, out at the VIX average"),
        "jcmtt_squeeze5" => ("jcmtt_squeeze5", "Carter, five-minute squeeze", "SPY 1-minute, 20-cent stop, out on weaker momentum"),
        "jcmtt_scalper" => ("jcmtt_scalper", "Carter, scalper alert intraday", "SPY 15- or 60-minute, three closes, stop and reverse"),
        "jcmtt_bricks" => ("jcmtt_bricks", "Carter, bricks", "SPY 5-minute three-line break, 20-cent stop, half off at +15 cents"),
        "jcmtt_weekly" => ("jcmtt_weekly", "Carter, weekly trend entry", "10-week SMA and 34-week EMA, weekly closes"),
        "jcmtt_sixpoint" => ("jcmtt_sixpoint", "Carter, fade a 6-point run", "SPY 60-cent run, 20-cent trailing stop"),
        "jcmtt_rtm" => ("jcmtt_rtm", "Carter, reversion to the mean", "13-EMA, bands 1.5 x ATR(14), target 1 ATR"),
        _ if mine(id) => ("jcarter_nt", "Carter (held)", "-"),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let mut v = params_base(id)?;
    crate::intraday_ep6::add_param(id, &mut v); // EP6 (#243)
    Some(v)
}

fn params_base(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(match id {
        "jcmtt_squeeze" => vec![p("bb", "Bollinger / Keltner length", 20., 10., 40., 1.), p("bb_k", "Bollinger standard deviations", 2., 1., 3., 0.25),
            p("kc_k", "Keltner ATR multiple", 1.5, 1., 3., 0.25), p("mom", "Momentum length", 12., 5., 30., 1.),
            p("stop_atr", "Stop: x ATR(14) (book fallback 2; 0 none)", 2., 0., 5., 0.5),
            p("asc", "1 = momentum direction decides when it contradicts the zero line (p.250 exception)", 0., 0., 1., 1.),
            p("ttm", "Exit: 0 at loss of momentum; 1 half there, stop to entry, rest after two opposite TTM trend bars (p.297)", 0., 0., 1., 1.),
            p("higher", "1 = take only signals in the direction of the last weekly squeeze (p.283)", 0., 0., 1., 1.),
            p("side", "Sides (0 both, 1 long only, -1 short only)", 0., -1., 1., 1.)],
        "jcmtt_holp" => vec![p("n", "New high/low period (bars; book 20, 17-18 'fine')", 20., 5., 60., 1.),
            p("trail", "Trailing stop bars", 2., 1., 5., 1.), p("side", "Sides (0 both, 1 long only, -1 short only)", 0., -1., 1., 1.)],
        "jcmtt_rtm" => vec![p("slope", "Bars over which the 13-EMA must rise or fall", 5., 1., 20., 1.),
            p("stop2", "1 = stop 2 x ATR(14) from entry (p.238); 0 = at the outer band", 0., 0., 1., 1.),
            p("side", "Sides (0 both, 1 long only, -1 short only)", 0., -1., 1., 1.)],
        "jcmtt_gaps" => vec![p("half", "1 = half off at 50% of the gap fill (p.171-172)", 0., 0., 1., 1.),
            p("skip", "1 = no trade on Mondays, third Fridays, first day of the month (p.172)", 0., 0., 1., 1.),
            p("side", "Sides (0 both, 1 long only, -1 short only)", 0., -1., 1., 1.)],
        "jcmtt_vix" => vec![p("n", "VIX Bollinger length", 20., 10., 40., 1.), p("k", "VIX Bollinger standard deviations", 2., 1., 3., 0.25)],
        "jcmtt_squeeze5" => vec![p("stop", "Stop from the fill, in SPY dollars", 0.20, 0.05, 2., 0.05), p("side", "Sides (0 both, 1 long only, -1 short only)", 0., -1., 1., 1.)],
        "jcmtt_scalper" => vec![p("tf", "Bar in minutes: 15 (flat at the close) or 60 (held overnight)", 15., 15., 60., 45.),
            p("side", "Sides (0 both, 1 long only, -1 short only)", 0., -1., 1., 1.)],
        "jcmtt_bricks" => vec![p("stop", "Stop from the fill, in SPY dollars", 0.20, 0.05, 2., 0.05), p("target", "Half off at this gain, in SPY dollars", 0.15, 0.05, 2., 0.05),
            p("side", "Sides (0 both, 1 long only, -1 short only)", 0., -1., 1., 1.)],
        "jcmtt_weekly" => vec![p("fast", "Weeks in the simple average", 10., 5., 30., 1.), p("slow", "Weeks in the exponential average", 34., 20., 60., 1.),
            p("side", "Sides (0 both, 1 long only, -1 short only)", 0., -1., 1., 1.)],
        "jcmtt_sixpoint" => vec![p("run", "Run without retracement, in SPY dollars", 0.60, 0.20, 3., 0.10), p("retrace", "Retracement that ends a run, in SPY dollars", 0.20, 0.05, 1., 0.05),
            p("trail", "Trailing stop, in SPY dollars", 0.20, 0.05, 2., 0.05), p("side", "Sides (0 both, 1 long only, -1 short only)", 0., -1., 1., 1.)],
        "jcmtt_trin" => vec![p("hi", "Long when TRIN closes above", 2., 1., 4., 0.1), p("lo", "Short when TRIN closes below", 0.6, 0.3, 1., 0.05),
            p("side", "Sides (0 both, 1 long only, -1 short only)", 0., -1., 1., 1.),
            p("out_open", "1 = out at the next open (Fontanills pdf 213 claims a higher or lower open; its levels are 2.25 and 0.60)", 0., 0., 1., 1.)],
        "jcmtt_pivots" => vec![p("sq5", "1 = never against a five-minute squeeze in force (p.258)", 0., 0., 1., 1.), p("side", "Sides (0 both, 1 long only, -1 short only)", 0., -1., 1., 1.)],
        "jcmtt_propulsion" => vec![p("fast", "Fast EMA", 8., 3., 20., 1.), p("slow", "Slow EMA", 21., 10., 50., 1.),
            p("stop_pct", "Initial stop % (0 = the book's: stocks 4, indices/ETFs 0.5)", 0., 0., 10., 0.25), p("target_pct", "Target % (0 = the book's: stocks 8, indices/ETFs 1)", 0., 0., 20., 0.5),
            p("wm_pct", "Watermark % for the 21-EMA trail (book: stocks 4)", 4., 0.25, 10., 0.25), p("side", "Sides (0 both, 1 long only, -1 short only)", 0., -1., 1., 1.)],
        "jcmtt_high_fade" => vec![p("year", "New-high look-back (bars; 52 weeks)", 252., 60., 504., 1.), p("vol", "Volume at most this share of the earlier high day", 0.5, 0.1, 1., 0.05),
            p("quiet", "Sessions without a new high that separate two runs", 5., 1., 40., 1.), p("days", "Sessions for the close back below", 5., 1., 20., 1.)],
        _ if mine(id) => vec![],
        _ => return None,
    })
}

fn sma(v: &[f64], n: usize) -> Vec<f64> { crate::connors::sma(v, n) }
fn ema(v: &[f64], n: usize) -> Vec<f64> {
    let a = 2. / (n as f64 + 1.);
    let mut out = vec![f64::NAN; v.len()];
    for i in 0..v.len() { out[i] = if i == 0 { v[0] } else { out[i - 1] + a * (v[i] - out[i - 1]) }; }
    out
}
fn true_range(x: &Ctx) -> Vec<f64> { ranges(&x.h, &x.l, &x.c) }
fn ranges(h: &[f64], l: &[f64], c: &[f64]) -> Vec<f64> {
    (0..c.len()).map(|i| if i == 0 { h[0] - l[0] } else { h[i].max(c[i - 1]) - l[i].min(c[i - 1]) }).collect()
}
fn new_trade(dir: f64, i: usize, px: f64, kind: &'static str) -> Trade {
    Trade { dir, legs: vec![Leg { i, px, w: 1. }], exit_i: i, exit_px: px, reason: String::new(), entry_kind: kind, signal_i: i, open: false, exits: vec![] }
}
fn close_out(mut t: Trade, i: usize, px: f64, sig: usize, why: &str) -> Trade { t.exit_i = i; t.exit_px = px; t.signal_i = sig; t.reason = why.into(); t }
/// Resting stop for a position of direction d: the level, or the open if the bar opens beyond it.
fn stop_fill(x: &Ctx, i: usize, d: f64, s: f64) -> Option<f64> {
    if d > 0. { if x.o[i] <= s { Some(x.o[i]) } else if x.l[i] <= s { Some(s) } else { None } }
    else if x.o[i] >= s { Some(x.o[i]) } else if x.h[i] >= s { Some(s) } else { None }
}

/// Per bar: Bollinger Bands inside the Keltner Channels (a black dot), and the momentum index.
fn squeeze_state(x: &Ctx, n: usize, mn: usize, bk: f64, kk: f64) -> (Vec<bool>, Vec<f64>) { squeeze_bars(&x.h, &x.l, &x.c, n, mn, bk, kk) }
pub(crate) fn squeeze_bars(h: &[f64], l: &[f64], c: &[f64], n: usize, mn: usize, bk: f64, kk: f64) -> (Vec<bool>, Vec<f64>) {
    let m = sma(c, n);
    let atr_n = sma(&ranges(h, l, c), n);
    let inside = (0..c.len()).map(|i| {
        if !m[i].is_finite() || !atr_n[i].is_finite() { return false; }
        let sd = (c[i + 1 - n..=i].iter().map(|v| (v - m[i]).powi(2)).sum::<f64>() / n as f64).sqrt();
        m[i] + bk * sd < m[i] + kk * atr_n[i] && m[i] - bk * sd > m[i] - kk * atr_n[i]
    }).collect();
    let mom = (0..c.len()).map(|i| if i >= mn { c[i] - c[i - mn] } else { f64::NAN }).collect();
    (inside, mom)
}

/// Reversion to the mean (p.236-240): limit at yesterday's 13-EMA in the direction of its slope, target 1 ATR, stop at the
/// outer band (or 2 ATR), no new order while a fired squeeze (20/2/1.5/12) has not lost momentum.
fn rtm(x: &Ctx, from: usize, to: usize, g: &dyn Fn(&str) -> f64) -> Vec<Trade> {
    let (look, two, side) = (g("slope") as usize, g("stop2") == 1., g("side"));
    let e = ema(&x.c, 13);
    let atr = sma(&true_range(x), 14);
    let (inside, mom) = squeeze_state(x, 20, 12, 2., 1.5);
    // fired[i]: at the close of i a squeeze has fired and its momentum has not weakened yet
    let mut fired = vec![false; x.c.len()];
    let mut dir = 0.0;
    for i in 1..x.c.len() {
        if inside[i - 1] && !inside[i] { dir = if mom[i] > 0. { 1. } else if mom[i] < 0. { -1. } else { 0. }; }
        else if inside[i] || dir * (mom[i] - mom[i - 1]) < 0. { dir = 0.; }
        fired[i] = dir != 0.;
    }
    let mut out = vec![];
    let mut cur: Option<(Trade, f64, f64)> = None; // trade, stop, target
    for i in from..=to {
        if cur.is_none() {
            if i == from || i < look + 1 { continue; }
            let k = i - 1;
            if !atr[k].is_finite() || fired[k] { continue; }
            let d = if e[k] > e[k - look] && x.c[k] > e[k] { 1. } else if e[k] < e[k - look] && x.c[k] < e[k] { -1. } else { continue };
            if !(side == 0. || side == d) { continue; }
            let bid = e[k];
            let px = if d * (x.o[i] - bid) <= 0. { x.o[i] } else if (d > 0. && x.l[i] <= bid) || (d < 0. && x.h[i] >= bid) { bid } else { continue };
            let st = if two { px - d * 2. * atr[k] } else { bid - d * 1.5 * atr[k] };
            let mut t = new_trade(d, i, px, "limit"); t.signal_i = k;
            // the stop lies beyond the entry price, so a bar that reaches it did so after the fill
            if d * (px - st) <= 0. { out.push(close_out(t, i, px, i, "stop")); continue; }
            if (d > 0. && x.l[i] <= st) || (d < 0. && x.h[i] >= st) { out.push(close_out(t, i, st, i, "stop")); continue; }
            cur = Some((t, st, px + d * atr[k]));
            continue;
        }
        let Some((t, st, tg)) = cur.as_ref() else { continue };
        let (d, st, tg) = (t.dir, *st, *tg);
        let hit = if d * (x.o[i] - tg) >= 0. { Some((x.o[i], "target")) }
            else if let Some(q) = stop_fill(x, i, d, st) { Some((q, "stop")) }
            else if (d > 0. && x.h[i] >= tg) || (d < 0. && x.l[i] <= tg) { Some((tg, "target")) } else { None };
        if let Some((q, why)) = hit { let (t, ..) = cur.take().unwrap(); out.push(close_out(t, i, q, i, why)); }
    }
    if let Some((mut t, ..)) = cur { t = close_out(t, to, x.c[to], to, "open"); t.open = true; out.push(t); }
    out
}

/// Floor pivots of one bar, low to high: S3, S2, S1, P, R1, R2, R3 (p.186).
fn floor(h: f64, l: f64, c: f64) -> [f64; 7] {
    let p = (h + l + c) / 3.;
    [l - 2. * (h - p), p - (h - l), 2. * p - h, p, 2. * p - l, p + (h - l), h + 2. * (p - l)]
}

/// The multipivot list (p.184-188): daily, weekly and monthly levels, plus daily midpoints where the two levels are more than 40 cents apart.
fn levels(daily: &[f64; 7], higher: &[f64]) -> Vec<f64> {
    let mids = daily.windows(2).filter(|w| w[1] - w[0] > 0.40).map(|w| (w[0] + w[1]) / 2.);
    let mut lv: Vec<f64> = daily.iter().copied().chain(mids).chain(higher.iter().copied()).collect();
    lv.sort_by(f64::total_cmp);
    lv
}

/// The next level beyond `k` in direction `d`; levels at most 10 cents apart count as one (p.207).
fn next_level(lv: &[f64], k: usize, d: f64) -> Option<usize> {
    let far = |j: &usize| d * (lv[*j] - lv[k]) > 0.10 + 1e-9;
    if d > 0. { (k + 1..lv.len()).find(far) } else { (0..k).rev().find(far) }
}

/// One day of the trending-day pivot play on 1-minute bars (p.188-195). `pc` = the previous session close.
/// Returns (dir, entry, parts (price, fraction), reason).
fn pivot_day(m: &[crate::intraday::Bar1], daily: &[f64; 7], higher: &[f64], pc: f64, side: f64, sq5: &[f64]) -> Vec<(f64, f64, Vec<(f64, f64)>, &'static str)> {
    const OFF: f64 = 0.05;
    let mut out = vec![];
    let Some(first) = m.first() else { return out };
    let o = first.o;
    let lv = levels(daily, higher);
    let n = lv.len();
    let at_level = |v: f64| lv.iter().position(|&x| x == v).unwrap_or(0);
    let (s3, p, r3) = (at_level(daily[0]), at_level(daily[3]), at_level(daily[6]));
    // a level can be penetrated upwards once price has been under it, and downwards once price has been over it
    let mut under: Vec<bool> = lv.iter().map(|&v| o < v).collect();
    let mut over: Vec<bool> = lv.iter().map(|&v| o > v).collect();
    // the one resting order from rules 2 and 3: (dir, price, level index)
    let gap = o - pc;
    let mut ord: Option<(f64, f64, usize)> = None;
    if gap < -0.10 - 1e-9 { ord = (0..n).rev().find(|&k| lv[k] + OFF < o).map(|k| (1., lv[k] + OFF, k)); }
    if gap > 0.10 + 1e-9 { ord = (0..n).find(|&k| lv[k] - OFF > o).map(|k| (-1., lv[k] - OFF, k)); }
    let start = if gap.abs() > 0.10 + 1e-9 { 0 } else { 585 }; // no gap: from 9:45
    // p.188: always fade the first move to the daily pivot (dir, price, level index), until price has come there once
    let mut fade = (o != lv[p]).then(|| { let d = (o - lv[p]).signum(); (d, lv[p] + d * OFF, p) });
    // open position: dir, entry, stop, level index, price of the half taken at target 1
    let mut pos: Option<(f64, f64, f64, usize, Option<f64>)> = None;
    let (mut losers, mut prev) = (0, o);
    let done = |d: f64, e: f64, parts: Vec<(f64, f64)>, why: &'static str, losers: &mut i32| {
        let pnl: f64 = parts.iter().map(|&(q, w)| w * d * (q - e)).sum();
        *losers = if pnl < 0. { *losers + 1 } else { 0 };
        (d, e, parts, why)
    };
    // a bar that reaches the level exactly counts (float tolerance), for stops and resting orders
    let touches = |z: &crate::intraday::Bar1, d: f64, b: f64| d * (if d > 0. { z.l - b } else { z.h - b }) <= 1e-9;
    for z in m {
        if let Some((d, e, st, k, first_half)) = pos {
            let left = if first_half.is_some() { 0.5 } else { 1. };
            let close = |q: f64| first_half.map(|t| (t, 0.5)).into_iter().chain([(q, left)]).collect::<Vec<_>>();
            if z.m >= 958 { out.push(done(d, e, close(z.o), "time", &mut losers)); pos = None; }
            else if touches(z, d, st) { // worst case: the stop before a target
                let q = if d * (z.o - st) <= 0. { z.o } else { st };
                out.push(done(d, e, close(q), "stop", &mut losers)); pos = None;
            } else {
                let t1 = next_level(&lv, k, d);
                let price = |j: Option<usize>| j.map(|j| lv[j] - d * OFF);
                let reach = |t: f64| if d * (z.o - t) >= 0. { Some(z.o) } else if d * (if d > 0. { z.h } else { z.l }) >= d * t { Some(t) } else { None };
                let mut half = first_half;
                if half.is_none() { if let Some(q) = price(t1).and_then(reach) { half = Some(q); pos = Some((d, e, lv[k] - d * OFF, k, half)); } }
                let t2 = t1.and_then(|j| next_level(&lv, j, d));
                if let (Some(a), Some(q)) = (half, price(t2).and_then(reach)) { out.push(done(d, e, vec![(a, 0.5), (q, 0.5)], "target", &mut losers)); pos = None; }
            }
        } else if losers < 2 && z.m >= start && z.m < 930 {
            let mut orders: Vec<(f64, f64, usize)> = ord.into_iter().chain(fade).collect();
            // rule 10: fade the daily R3 and S3 whenever price comes to them from inside
            if prev < lv[r3] - OFF || z.m == first.m { orders.push((-1., lv[r3] - OFF, r3)); }
            if prev > lv[s3] + OFF || z.m == first.m { orders.push((1., lv[s3] + OFF, s3)); }
            // p.258: never against a five-minute squeeze in force
            let held = sq5.get((z.m.saturating_sub(570) / 5) as usize).copied().unwrap_or(0.);
            let fill = orders.into_iter().filter(|&(d, _, _)| (side == 0. || side == d) && held != -d)
                .filter_map(|(d, b, k)| if d * (z.o - b) <= 0. { Some((d, z.o, k)) } else if touches(z, d, b) { Some((d, b, k)) } else { None })
                .min_by(|a, b| (a.1 - z.o).abs().total_cmp(&(b.1 - z.o).abs()));
            if let Some((d, e, k)) = fill {
                let st = e - d * (0.20 + 0.10 * (e / 10.).floor()); // rule 6, stocks
                ord = None;
                if touches(z, d, st) { out.push(done(d, e, vec![(st, 1.)], "stop", &mut losers)); }
                else { pos = Some((d, e, st, k, None)); }
            }
        }
        // the first move to the pivot is over once price has come there, traded or not
        if fade.map_or(false, |(d, b, _)| touches(z, d, b)) { fade = None; }
        // the first retracement is gone once price has come back to the order unfilled (position open, or out of hours)
        if ord.map_or(false, |(d, b, _)| touches(z, d, b)) { ord = None; }
        // rule 3: through a level and a quarter of the way to the next one
        let mut new: Vec<(f64, f64, usize)> = vec![];
        for k in 0..n {
            if let Some(j) = next_level(&lv, k, 1.) { if under[k] && z.h >= lv[k] + (lv[j] - lv[k]) / 4. { under[k] = false; new.push((1., lv[k] + OFF, k)); } }
            if let Some(j) = next_level(&lv, k, -1.) { if over[k] && z.l <= lv[k] - (lv[k] - lv[j]) / 4. { over[k] = false; new.push((-1., lv[k] - OFF, k)); } }
        }
        // a level used by this bar re-arms from its close only: the same bar's other extreme is not a new penetration
        for k in 0..n {
            let used = |d: f64| new.iter().any(|q| q.0 == d && q.2 == k);
            if (if used(1.) { z.c } else { z.l }) < lv[k] { under[k] = true; }
            if (if used(-1.) { z.c } else { z.h }) > lv[k] { over[k] = true; }
        }
        // close levels: the one nearest to price
        if let Some(q) = new.into_iter().min_by(|a, b| (a.1 - z.c).abs().total_cmp(&(b.1 - z.c).abs())) { ord = Some(q); }
        prev = z.c;
    }
    if let (Some((d, e, _, _, half)), Some(z)) = (pos, m.last()) {
        let parts = half.map(|t| (t, 0.5)).into_iter().chain([(z.c, if half.is_some() { 0.5 } else { 1. })]).collect();
        out.push((d, e, parts, "square-off"));
    }
    out
}

/// p.143: VIX close at or above its upper band -> long at that close, out at the first close with the VIX at or below its average.
fn vix_band(x: &Ctx, from: usize, to: usize, g: &dyn Fn(&str) -> f64) -> Vec<Trade> {
    let (n, k) = (g("n") as usize, g("k"));
    let Some(v) = x.series("VIX.Close") else { return vec![] };
    let mut out = vec![];
    let mut cur: Option<Trade> = None;
    for i in from.max(n - 1)..=to {
        let w = &v[i + 1 - n..=i];
        let m = w.iter().sum::<f64>() / n as f64;
        let sd = (w.iter().map(|q| (q - m).powi(2)).sum::<f64>() / n as f64).sqrt(); // NaN in the window = no signal
        match cur.take() {
            None if sd > 0. && v[i] >= m + k * sd && i < to => cur = Some(new_trade(1., i, x.c[i], "close")),
            Some(t) if v[i] <= m => out.push(close_out(t, i, x.c[i], i, "VIX at average")),
            other => cur = other,
        }
    }
    if let Some(mut t) = cur { t = close_out(t, to, x.c[to], to, "open"); t.open = true; out.push(t); }
    out
}

/// p.129: TRIN close beyond a level -> one day in the opposite direction of the day's extreme, close to close.
fn trin(x: &Ctx, from: usize, to: usize, g: &dyn Fn(&str) -> f64) -> Vec<Trade> {
    let (hi, lo, side, open) = (g("hi"), g("lo"), g("side"), g("out_open") >= 0.5);
    let Some(t) = x.series("TRIN") else { return vec![] };
    (from..to).filter_map(|i| {
        let d = if t[i] > hi { 1. } else if t[i] < lo { -1. } else { return None }; // NaN = no signal
        (side == 0. || side == d).then(|| close_out(new_trade(d, i, x.c[i], "close"), i + 1, if open { x.o[i + 1] } else { x.c[i + 1] }, i, if open { "next open" } else { "next close" }))
    }).collect()
}

/// One day of the gap fade (p.172-173): direction, entry and exit parts, from the minute bars and the prior close.
fn gap_day(m: &[crate::intraday::Bar1], pc: f64, half: bool, side: f64) -> Option<(f64, f64, Vec<(f64, f64)>, &'static str)> {
    let first = m.first().filter(|z| z.m == 570)?;
    let (e, gap) = (first.o, (first.o - pc).abs());
    let d = if e < pc { 1. } else { -1. };
    if gap < 0.10 - 1e-9 || !(side == 0. || side == d) { return None; }
    let st = e - d * gap * if gap < 0.40 - 1e-9 { 1.5 } else { 1. };
    let mid = (e + pc) / 2.;
    let mut parts = vec![];
    for z in m {
        let (bad, good) = if d > 0. { (z.l, z.h) } else { (z.h, z.l) };
        let left = if parts.is_empty() { 1. } else { 0.5 };
        if d * (bad - st) <= 1e-9 { // worst case: the stop before a target; a bar that touches it exactly counts
            parts.push((if d * (z.o - st) <= 0. { z.o } else { st }, left));
            return Some((d, e, parts, "stop"));
        }
        let fill = |t: f64| if d * (z.o - t) >= 0. { Some(z.o) } else if d * (good - t) >= -1e-9 { Some(t) } else { None };
        if half && parts.is_empty() { if let Some(q) = fill(mid) { parts.push((q, 0.5)); } }
        if let Some(q) = fill(pc) { parts.push((q, if parts.is_empty() { 1. } else { 0.5 })); return Some((d, e, parts, "target")); }
    }
    parts.push((m.last()?.c, if parts.is_empty() { 1. } else { 0.5 }));
    Some((d, e, parts, "square-off"))
}

fn gaps(x: &Ctx, from: usize, to: usize, g: &dyn Fn(&str) -> f64) -> Vec<Trade> {
    let mut out = vec![];
    if x.minutes.is_none() { return out; }
    let (half, skip, side) = (g("half") == 1., g("skip") == 1., g("side"));
    for i in from.max(1)..=to {
        if skip {
            let (d, prev) = (&x.r[i].date, &x.r[i - 1].date);
            let weekday = (crate::books::kftsm::days(d) + 3).rem_euclid(7); // 0 = Monday
            let day_of_month: u32 = d[8..10].parse().unwrap_or(0);
            if weekday == 0 || (weekday == 4 && (15..=21).contains(&day_of_month)) || d[..7] != prev[..7] { continue; }
        }
        let (Some(m), Some(pm)) = (crate::intraday_w2b::day(x, i), crate::intraday_w2b::full_day(x, i - 1)) else { continue };
        let Some(c) = pm.last().map(|z| z.c) else { continue };
        let ms: Vec<crate::intraday::Bar1> = m.iter().copied().collect();
        let Some((d, e, parts, why)) = gap_day(&ms, c, half, side) else { continue };
        let px = parts.iter().map(|&(q, w)| q * w).sum();
        let mut t = crate::intraday::day_trade(d, i, e, i, px, why, "open", false);
        if parts.len() > 1 { t.exits = parts.iter().map(|&(q, w)| (i, q, w)).collect(); }
        out.push(t);
    }
    out
}

/// Minute slices of one regular session, one per bar of `n` minutes counted from 9:30.
pub(crate) fn chunk(m: &[crate::intraday::Bar1], n: u16) -> Vec<&[crate::intraday::Bar1]> {
    m.chunk_by(|a, b| (a.m - 570) / n == (b.m - 570) / n).collect()
}

/// p.249-251: one day of the five-minute squeeze. `inside`/`mom` cover all bars so far; `base` is the day's first bar in them.
fn squeeze5_day(bars: &[&[crate::intraday::Bar1]], inside: &[bool], mom: &[f64], base: usize, stop: f64, side: f64) -> Vec<(f64, f64, f64, &'static str)> {
    let mut out = vec![];
    let mut pos: Option<(f64, f64)> = None; // direction, entry
    let (mut enter, mut leave): (f64, Option<&'static str>) = (0., None);
    for (j, bar) in bars.iter().enumerate() {
        let open = bar[0].o;
        if let (Some((d, e)), Some(why)) = (pos, leave) { out.push((d, e, open, why)); pos = None; }
        if enter != 0. { pos = Some((enter, open)); }
        (enter, leave) = (0., None);
        for z in bar.iter() {
            let Some((d, e)) = pos else { break };
            let st = e - d * stop;
            if d * ((if d > 0. { z.l } else { z.h }) - st) <= 1e-9 {
                out.push((d, e, if d * (z.o - st) <= 0. { z.o } else { st }, "stop"));
                pos = None;
            }
        }
        let k = base + j;
        if j + 1 == bars.len() || k == 0 { continue; }
        if let Some((d, _)) = pos {
            leave = if inside[k] { Some("bands back inside") } else if d * (mom[k] - mom[k - 1]) < 0. { Some("momentum weaker") } else { None };
        } else if inside[k - 1] && !inside[k] {
            let d = if mom[k] > 0. { 1. } else if mom[k] < 0. { -1. } else { 0. };
            if side == 0. || side == d { enter = d; }
        }
    }
    if let (Some((d, e)), Some(z)) = (pos, bars.last().and_then(|b| b.last())) { out.push((d, e, z.c, "close")); }
    out
}

/// Adds one regular session to the continuous 5-minute chart and returns its minutes.
fn five_push(x: &Ctx, i: usize, h: &mut Vec<f64>, l: &mut Vec<f64>, c: &mut Vec<f64>) -> Option<Vec<crate::intraday::Bar1>> {
    let ms: Vec<crate::intraday::Bar1> = crate::intraday_w2b::full_day(x, i)?.iter().copied().filter(|z| (570..960).contains(&z.m)).collect();
    for b in chunk(&ms, 5) {
        h.push(b.iter().fold(f64::MIN, |a, z| a.max(z.h)));
        l.push(b.iter().fold(f64::MAX, |a, z| a.min(z.l)));
        c.push(b[b.len() - 1].c);
    }
    Some(ms)
}

/// p.258: per 5-minute slot of the session, the side of the fired squeeze in force when the slot starts (0 = none).
fn five_force(bars: &[&[crate::intraday::Bar1]], inside: &[bool], mom: &[f64], base: usize) -> Vec<f64> {
    let mut out = vec![0.; 78];
    let mut dir = 0.;
    for (j, bar) in bars.iter().enumerate() {
        if let Some(v) = out.get_mut(((bar[0].m - 570) / 5) as usize) { *v = dir; }
        let k = base + j;
        if k == 0 { continue; }
        if dir != 0. { if inside[k] || dir * (mom[k] - mom[k - 1]) < 0. { dir = 0.; } }
        else if inside[k - 1] && !inside[k] { dir = if mom[k] > 0. { 1. } else if mom[k] < 0. { -1. } else { 0. }; }
    }
    out
}

fn squeeze5(x: &Ctx, from: usize, to: usize, g: &dyn Fn(&str) -> f64) -> Vec<Trade> {
    let mut out = vec![];
    if x.minutes.is_none() { return out; }
    let (stop, side) = (g("stop"), g("side"));
    let (mut h, mut l, mut c) = (vec![], vec![], vec![]);
    // two earlier sessions give the 20 bars of the bands and the 12 of the momentum
    for i in from.saturating_sub(2)..=to {
        let base = c.len();
        let Some(ms) = five_push(x, i, &mut h, &mut l, &mut c) else { continue };
        if i < from || c.len() < 21 { continue; }
        // shortcut: 20-bar windows are recomputed on the last 40 bars plus the day, enough for every value the day reads
        let s = base.saturating_sub(40);
        let (inside, mom) = squeeze_bars(&h[s..], &l[s..], &c[s..], 20, 12, 2., 1.5);
        for (d, e, q, why) in squeeze5_day(&chunk(&ms, 5), &inside, &mom, base - s, stop, side) {
            out.push(crate::intraday::day_trade(d, i, e, i, q, why, "open", false));
        }
    }
    out
}

/// p.302: +1 / -1 when the third higher / lower close in a row turns the last signal at bar k, else 0.
fn alert(c: &[f64], k: usize, last: &mut f64) -> f64 {
    if k < 3 { return 0.; }
    for d in [1., -1.] {
        if *last != d && (k - 2..=k).all(|j| d * (c[j] - c[j - 1]) > 0.) { *last = d; return d; }
    }
    0.
}

fn scalper(x: &Ctx, from: usize, to: usize, g: &dyn Fn(&str) -> f64) -> Vec<Trade> {
    let mut out = vec![];
    if x.minutes.is_none() { return out; }
    let (tf, side) = (if g("tf") >= 60. { 60 } else { 15 }, g("side"));
    let mut c = vec![];
    let mut last = 0.;
    let mut cur: Option<(f64, usize, f64)> = None; // side, entry day, entry
    // twenty earlier sessions settle which side the last signal was
    for i in from.saturating_sub(20)..=to {
        let Some(m) = crate::intraday_w2b::day(x, i) else { continue };
        let ms: Vec<crate::intraday::Bar1> = m.iter().copied().filter(|z| (570..960).contains(&z.m)).collect();
        let bars = chunk(&ms, tf);
        for (j, b) in bars.iter().enumerate() {
            c.push(b[b.len() - 1].c);
            let d = alert(&c, c.len() - 1, &mut last);
            if i < from { continue; }
            let day_end = tf == 15 && j + 1 == bars.len();
            if let Some((s, ei, e)) = cur {
                if d == -s || day_end {
                    out.push(crate::intraday::day_trade(s, ei, e, i, c[c.len() - 1], if d == -s { "reverse signal" } else { "close" }, "close", false));
                    cur = None;
                }
            }
            if d != 0. && !day_end && (side == 0. || side == d) { cur = Some((d, i, c[c.len() - 1])); }
        }
    }
    if let Some((s, ei, e)) = cur { out.push(crate::intraday::day_trade(s, ei, e, to, x.c[to], "open", "close", true)); }
    out
}

/// Three-line break: the last three bricks as (top, bottom), their colour and the number of colour changes.
#[derive(Default)]
struct Bricks { lines: Vec<(f64, f64)>, dir: f64, run: u32 }

impl Bricks {
    fn close(&mut self, c: f64) {
        let Some(&(top, bottom)) = self.lines.last() else { self.lines.push((c, c)); return };
        if self.dir == 0. {
            if c != top { self.dir = if c > top { 1. } else { -1. }; self.lines = vec![(c.max(top), c.min(bottom))]; }
            return;
        }
        let up = self.dir > 0.;
        if (up && c > top) || (!up && c < bottom) {
            self.lines.push(if up { (c, top) } else { (bottom, c) });
        } else if (up && c < self.level(-1.)) || (!up && c > self.level(1.)) {
            self.lines.push(if up { (bottom, c) } else { (c, top) });
            self.dir = -self.dir;
            self.run += 1;
        }
        if self.lines.len() > 3 { self.lines.remove(0); }
    }
    /// The top (d = 1) or bottom (d = -1) of the third brick back.
    fn level(&self, d: f64) -> f64 {
        self.lines.iter().map(|b| if d > 0. { b.0 } else { b.1 }).fold(if d > 0. { f64::MIN } else { f64::MAX }, |a, v| if d > 0. { a.max(v) } else { a.min(v) })
    }
}

/// p.321-322: one session of the brick play: (side, entry, exit parts, reason).
fn bricks_day(bars: &[&[crate::intraday::Bar1]], br: &mut Bricks, used: &mut Option<u32>, stop: f64, target: f64, side: f64) -> Vec<(f64, f64, Vec<(f64, f64)>, &'static str)> {
    let mut out = vec![];
    let mut pos: Option<(f64, f64, Vec<(f64, f64)>)> = None; // side, entry, parts taken
    for bar in bars {
        for z in bar.iter() {
            let worst = |d: f64| if d > 0. { z.l } else { z.h };
            let best = |d: f64| if d > 0. { z.h } else { z.l };
            if let Some((d, e, mut parts)) = pos.take() {
                let left = if parts.is_empty() { 1. } else { 0.5 };
                let (st, opp) = (e - d * stop, br.level(-d));
                let out_at = if d * (opp - st) > 0. { opp } else { st };
                if d * (worst(d) - out_at) <= 1e-9 {
                    parts.push((if d * (z.o - out_at) <= 0. { z.o } else { out_at }, left));
                    out.push((d, e, parts, if out_at == st { "stop" } else { "opposite signal" }));
                } else {
                    let tg = e + d * target;
                    if parts.is_empty() && d * (best(d) - tg) >= -1e-9 { parts.push((if d * (z.o - tg) >= 0. { z.o } else { tg }, 0.5)); }
                    pos = Some((d, e, parts));
                }
            }
            if pos.is_none() && br.dir != 0. && *used != Some(br.run) {
                let d = -br.dir;
                let lv = br.level(d);
                if d * (best(d) - lv) > 1e-9 && (side == 0. || side == d) {
                    let e = if d * (z.o - lv) > 0. { z.o } else { lv };
                    *used = Some(br.run);
                    // worst case: the stop can follow the fill inside the same minute
                    if d * (worst(d) - (e - d * stop)) <= 1e-9 { out.push((d, e, vec![(e - d * stop, 1.)], "stop")); }
                    else { pos = Some((d, e, vec![])); }
                }
            }
        }
        br.close(bar[bar.len() - 1].c);
    }
    if let (Some((d, e, mut parts)), Some(z)) = (pos, bars.last().and_then(|b| b.last())) {
        let left = if parts.is_empty() { 1. } else { 0.5 };
        parts.push((z.c, left));
        out.push((d, e, parts, "close"));
    }
    out
}

fn bricks(x: &Ctx, from: usize, to: usize, g: &dyn Fn(&str) -> f64) -> Vec<Trade> {
    let mut out = vec![];
    if x.minutes.is_none() { return out; }
    let (stop, target, side) = (g("stop"), g("target"), g("side"));
    let (mut br, mut used) = (Bricks::default(), None);
    // twenty earlier sessions draw the bricks the first day starts from
    for i in from.saturating_sub(20)..=to {
        let Some(m) = crate::intraday_w2b::day(x, i) else { continue };
        let ms: Vec<crate::intraday::Bar1> = m.iter().copied().filter(|z| (570..960).contains(&z.m)).collect();
        let day = bricks_day(&chunk(&ms, 5), &mut br, &mut used, stop, target, side);
        if i < from { continue; }
        for (d, e, parts, why) in day {
            let px = parts.iter().map(|&(q, w)| q * w).sum();
            let mut t = crate::intraday::day_trade(d, i, e, i, px, why, "stop", false);
            if parts.len() > 1 { t.exits = parts.iter().map(|&(q, w)| (i, q, w)).collect(); }
            out.push(t);
        }
    }
    out
}

/// The last bar of each completed Monday-to-Friday week up to `to`.
fn week_ends(x: &Ctx, to: usize) -> Vec<usize> {
    let day = |i: usize| crate::books::kftsm::days(&x.r[i].date) + 3; // 1970-01-01 was a Thursday
    // shortcut: a Friday holiday on the newest bar is seen as a week end only once the next week's bar is there
    (0..=to).filter(|&i| if i + 1 < x.c.len() { day(i).div_euclid(7) != day(i + 1).div_euclid(7) } else { day(i).rem_euclid(7) == 4 }).collect()
}

/// p.283: per daily bar, the side of the squeeze still running on completed weekly bars (0 = none). It ends like the p.258 one:
/// weaker momentum or bands back inside.
fn weekly_squeeze(x: &Ctx, to: usize, n: usize, mn: usize, bk: f64, kk: f64) -> Vec<f64> {
    let ends = week_ends(x, to);
    let (mut h, mut l, mut c, mut start) = (vec![], vec![], vec![], 0);
    for &e in &ends {
        h.push(x.h[start..=e].iter().copied().fold(f64::MIN, f64::max));
        l.push(x.l[start..=e].iter().copied().fold(f64::MAX, f64::min));
        c.push(x.c[e]);
        start = e + 1;
    }
    let (inside, mom) = squeeze_bars(&h, &l, &c, n, mn, bk, kk);
    let mut out = vec![0.; to + 1];
    let (mut dir, mut k) = (0., 0);
    for (i, v) in out.iter_mut().enumerate() {
        if k < ends.len() && ends[k] == i {
            if k > 0 {
                if dir != 0. { if inside[k] || dir * (mom[k] - mom[k - 1]) < 0. { dir = 0.; } }
                else if inside[k - 1] && !inside[k] && mom[k].is_finite() && mom[k] != 0. { dir = mom[k].signum(); }
            }
            k += 1;
        }
        *v = dir;
    }
    out
}

/// p.297 TTM trend bar: +1 when the average of the six closes before bar `i` is in the upper half of their range, else -1.
fn ttm(x: &Ctx, i: usize) -> f64 { ttm_of(&x.h, &x.l, &x.c, i) }

pub(crate) fn ttm_of(h: &[f64], l: &[f64], c: &[f64], i: usize) -> f64 {
    if i < 6 { return 0.; }
    let avg = c[i - 6..i].iter().sum::<f64>() / 6.;
    let h = h[i - 6..i].iter().copied().fold(f64::MIN, f64::max);
    let l = l[i - 6..i].iter().copied().fold(f64::MAX, f64::min);
    if crate::connors::dm_gt(avg, (h + l) / 2., c[i - 1]) { 1. } else { -1. } // R4 #924: on the midpoint is not above it
}

/// p.401-402: weekly closes, 10-week SMA over 34-week EMA.
fn weekly_trend(x: &Ctx, from: usize, to: usize, g: &dyn Fn(&str) -> f64) -> Vec<Trade> {
    let (fast, slow, side) = (g("fast") as usize, g("slow") as usize, g("side"));
    let ends = week_ends(x, to);
    let c: Vec<f64> = ends.iter().map(|&i| x.c[i]).collect();
    if c.is_empty() { return vec![]; }
    let (s, e) = (sma(&c, fast), ema(&c, slow));
    let mut out = vec![];
    let mut cur: Option<Trade> = None;
    for k in slow - 1..c.len() {
        let i = ends[k];
        if i < from { continue; }
        if let Some(t) = cur.take() {
            if t.dir * (c[k] - e[k]) < 0. { out.push(close_out(t, i, c[k], i, "weekly close beyond the 34 average")); } else { cur = Some(t); }
        }
        if cur.is_none() && i < to {
            let d = if s[k] > e[k] && c[k] > s[k] { 1. } else if s[k] < e[k] && c[k] < s[k] { -1. } else { 0. };
            if d != 0. && (side == 0. || side == d) { cur = Some(new_trade(d, i, c[k], "close")); }
        }
    }
    super::mkits::finish(cur, x, to, &mut out);
    out
}

/// p.452-453: one session of fades: (side, entry, exit, reason).
fn six_day(m: &[crate::intraday::Bar1], run: f64, retrace: f64, trail: f64, side: f64) -> Vec<(f64, f64, f64, &'static str)> {
    let mut out = vec![];
    let Some(first) = m.first() else { return out };
    // the current run: direction, where it started, its extreme, whether it has been faded
    let (mut dir, mut start, mut ext, mut done) = (1., first.o, first.o, false);
    let mut pos: Option<(f64, f64, f64)> = None; // side, entry, best price
    for z in m {
        let worst = |d: f64| if d > 0. { z.l } else { z.h };
        let best = |d: f64| if d > 0. { z.h } else { z.l };
        if let Some((d, e, b)) = pos.take() {
            let st = b - d * trail;
            if d * (worst(d) - st) <= 1e-9 { out.push((d, e, if d * (z.o - st) <= 0. { z.o } else { st }, "trailing stop")); }
            else { pos = Some((d, e, if d * (best(d) - b) > 0. { best(d) } else { b })); }
        }
        let lv = start + dir * run;
        let retraced_at_open = dir * (ext - z.o) >= retrace - 1e-9;
        if pos.is_none() && !done && !retraced_at_open && dir * (best(dir) - lv) >= -1e-9 && (side == 0. || side == -dir) {
            let (d, e) = (-dir, if dir * (z.o - lv) > 0. { z.o } else { lv });
            done = true;
            if d * (worst(d) - (e - d * trail)) <= 1e-9 { out.push((d, e, e - d * trail, "trailing stop")); }
            else { pos = Some((d, e, e)); }
        }
        if dir * (best(dir) - ext) > 0. { ext = best(dir); }
        else if dir * (ext - worst(dir)) >= retrace - 1e-9 { (start, ext, dir, done) = (ext, worst(dir), -dir, false); }
    }
    if let (Some((d, e, _)), Some(z)) = (pos, m.last()) { out.push((d, e, z.c, "close")); }
    out
}

fn six(x: &Ctx, from: usize, to: usize, g: &dyn Fn(&str) -> f64) -> Vec<Trade> {
    let mut out = vec![];
    if x.minutes.is_none() { return out; }
    for i in from..=to {
        let Some(m) = crate::intraday_w2b::day(x, i) else { continue };
        let ms: Vec<crate::intraday::Bar1> = m.iter().copied().filter(|z| (570..960).contains(&z.m)).collect();
        for (d, e, px, why) in six_day(&ms, g("run"), g("retrace"), g("trail"), g("side")) {
            out.push(crate::intraday::day_trade(d, i, e, i, px, why, "limit", false));
        }
    }
    out
}

/// Floor pivots of the last completed week or month before bar `i`, from the daily bars (p.186-187).
fn higher_pivots(x: &Ctx, i: usize, key: &dyn Fn(&str) -> i64) -> Option<[f64; 7]> {
    let now = key(&x.r[i].date);
    let end = (0..i).rev().find(|&j| key(&x.r[j].date) != now)?;
    let last = key(&x.r[end].date);
    let start = (0..=end).rev().take_while(|&j| key(&x.r[j].date) == last).last()?;
    let h = x.h[start..=end].iter().copied().fold(f64::MIN, f64::max);
    let l = x.l[start..=end].iter().copied().fold(f64::MAX, f64::min);
    Some(floor(h, l, x.c[end]))
}

fn pivots(x: &Ctx, from: usize, to: usize, g: &dyn Fn(&str) -> f64) -> Vec<Trade> {
    let mut out = vec![];
    if x.minutes.is_none() { return out; }
    // any number that is constant inside a Monday-to-Friday week
    let week = |d: &str| (crate::books::kftsm::days(d) + 3).div_euclid(7);
    let month = |d: &str| d[..4].parse::<i64>().unwrap_or(0) * 12 + d[5..7].parse::<i64>().unwrap_or(0);
    let (veto, first) = (g("sq5") == 1., from.max(1));
    let (mut h, mut l, mut cl) = (vec![], vec![], vec![]);
    for i in first.saturating_sub(if veto { 2 } else { 0 })..=to {
        let base = cl.len();
        let today = if veto { five_push(x, i, &mut h, &mut l, &mut cl) } else { None };
        if i < first { continue; }
        let force = match &today {
            Some(t) if cl.len() >= 21 => {
                let s = base.saturating_sub(40);
                let (inside, mom) = squeeze_bars(&h[s..], &l[s..], &cl[s..], 20, 12, 2., 1.5);
                five_force(&chunk(t, 5), &inside, &mom, base - s)
            }
            _ => vec![],
        };
        let (Some(m), Some(pm)) = (crate::intraday_w2b::day(x, i), crate::intraday_w2b::full_day(x, i - 1)) else { continue };
        let Some(c) = pm.last().map(|z| z.c) else { continue };
        let daily = floor(pm.iter().map(|z| z.h).fold(f64::MIN, f64::max), pm.iter().map(|z| z.l).fold(f64::MAX, f64::min), c);
        let higher: Vec<f64> = [higher_pivots(x, i, &week), higher_pivots(x, i, &month)].into_iter().flatten().flatten().collect();
        let ms: Vec<crate::intraday::Bar1> = m.iter().copied().collect();
        for (d, e, parts, why) in pivot_day(&ms, &daily, &higher, c, g("side"), &force) {
            let px = parts.iter().map(|&(q, w)| q * w).sum();
            let mut t = crate::intraday::day_trade(d, i, e, i, px, why, "limit", false);
            if parts.len() > 1 { t.exits = parts.iter().map(|&(q, w)| (i, q, w)).collect(); }
            out.push(t);
        }
    }
    out
}

fn squeeze(x: &Ctx, from: usize, to: usize, g: &dyn Fn(&str) -> f64) -> Vec<Trade> {
    let (n, mn) = (g("bb") as usize, g("mom") as usize);
    let (bk, kk, sa, asc, side) = (g("bb_k"), g("kc_k"), g("stop_atr"), g("asc") == 1., g("side"));
    let (half, higher) = (g("ttm") == 1., g("higher") == 1.);
    let atr14 = sma(&true_range(x), 14);
    let (inside, mom) = squeeze_state(x, n, mn, bk, kk);
    let week = if higher { weekly_squeeze(x, to, n, mn, bk, kk) } else { vec![] };
    let mut out = vec![];
    let mut cur: Option<(Trade, f64)> = None;
    let mut part: Option<(usize, f64)> = None; // the half sold at loss of momentum
    let done = |mut t: Trade, part: &mut Option<(usize, f64)>, i: usize, px: f64, sig: usize, why: &str| {
        let px = match part.take() {
            Some((j, q)) => { t.exits = vec![(j, q, 0.5), (i, px, 0.5)]; (q + px) / 2. }
            None => px,
        };
        close_out(t, i, px, sig, why)
    };
    let mut pend_exit: Option<usize> = None;
    let mut pend_entry: Option<(f64, usize)> = None;
    for i in from..=to {
        if let Some(sig) = pend_exit.take() {
            if half && part.is_none() {
                part = Some((i, x.o[i]));
                if let Some((t, st)) = cur.as_mut() { *st = t.legs[0].px; }
            } else {
                let (t, _) = cur.take().unwrap();
                let why = if half { "two opposite TTM bars · next open" } else { "first lower momentum high · next open" };
                out.push(done(t, &mut part, i, x.o[i], sig, why));
            }
        }
        if let Some((d, sig)) = pend_entry.take() {
            let e = crate::intraday::open_entry(x, i, x.o[i]).0; // R4 #988 (a)
            let mut t = new_trade(d, i, e, "open"); t.signal_i = sig;
            let st = if sa > 0. && atr14[sig].is_finite() { e - d * sa * atr14[sig] } else { f64::NAN };
            cur = Some((t, st)); // the stop rests from the bar after entry
        }
        if let Some((t, st)) = cur.as_ref() {
            if i > t.legs[0].i && st.is_finite() { if let Some(px) = stop_fill(x, i, t.dir, *st) {
                let why = if part.is_some() { "stop at entry" } else { "ATR stop" };
                let (t, _) = cur.take().unwrap(); out.push(done(t, &mut part, i, px, i, why)); continue;
            } }
            let d = t.dir;
            let exit = if part.is_some() { ttm(x, i) == -d && ttm(x, i - 1) == -d }
                else { mom[i].is_finite() && mom[i - 1].is_finite() && d * (mom[i] - mom[i - 1]) < 0. };
            if i < to && exit { pend_exit = Some(i); }
            continue;
        }
        if i == 0 || i >= to || !(inside[i - 1] && !inside[i]) || !mom[i].is_finite() { continue; }
        let mut d = if mom[i] > 0. { 1. } else if mom[i] < 0. { -1. } else { 0. };
        if asc && i > 0 && mom[i - 1].is_finite() {
            if d < 0. && mom[i] > mom[i - 1] { d = 1.; } else if d > 0. && mom[i] < mom[i - 1] { d = -1.; }
        }
        if d != 0. && (side == 0. || side == d) && (!higher || week[i] == d) { pend_entry = Some((d, i)); }
    }
    if let Some((t, _)) = cur { let mut t = done(t, &mut part, to, x.c[to], to, "open"); t.open = true; out.push(t); }
    out
}

fn holp(x: &Ctx, from: usize, to: usize, g: &dyn Fn(&str) -> f64) -> Vec<Trade> {
    let (n, k, side) = (g("n") as usize, g("trail") as usize, g("side"));
    let (h, l, c) = (&x.h, &x.l, &x.c);
    let mut hi_bar: Option<usize> = None; // high bar for shorts
    let mut lo_bar: Option<usize> = None; // low bar for longs
    let mut out = vec![];
    let mut cur: Option<(Trade, f64)> = None; // trade, initial stop
    for i in 0..=to {
        if i + 1 >= n {
            let w = i + 1 - n;
            if h[w..=i].iter().all(|&v| h[i] >= v) || hi_bar.is_some_and(|b| h[i] > h[b]) { hi_bar = Some(i); }
            if l[w..=i].iter().all(|&v| l[i] <= v) || lo_bar.is_some_and(|b| l[i] < l[b]) { lo_bar = Some(i); }
        }
        if i < from { continue; }
        if let Some((t, st)) = cur.as_ref() {
            let (d, e) = (t.dir, t.legs[0].i);
            let lvl = if i >= e + 2 {
                let w = i.saturating_sub(k)..i;
                if d > 0. { l[w].iter().cloned().fold(f64::INFINITY, f64::min) } else { h[w].iter().cloned().fold(f64::NEG_INFINITY, f64::max) }
            } else { *st };
            if i > e && d * (c[i] - lvl) < 0. {
                let (t, _) = cur.take().unwrap();
                out.push(close_out(t, i, c[i], i, if i >= e + 2 { "close beyond the two-bar trailing stop" } else { "close beyond the high/low bar" }));
            }
        }
        if cur.is_none() && i < to {
            let short = hi_bar.is_some_and(|b| b < i && c[i] < l[b]);
            let long = lo_bar.is_some_and(|b| b < i && c[i] > h[b]);
            if short && (side == 0. || side == -1.) && !long { let b = hi_bar.take().unwrap(); cur = Some((new_trade(-1., i, c[i], "close"), h[b])); }
            else if long && (side == 0. || side == 1.) && !short { let b = lo_bar.take().unwrap(); cur = Some((new_trade(1., i, c[i], "close"), l[b])); }
        }
        if hi_bar.is_some_and(|b| b < i && c[i] < l[b]) { hi_bar = None; }
        if lo_bar.is_some_and(|b| b < i && c[i] > h[b]) { lo_bar = None; }
    }
    if let Some((mut t, _)) = cur { t = close_out(t, to, c[to], to, "open"); t.open = true; out.push(t); }
    out
}

fn propulsion(x: &Ctx, from: usize, to: usize, g: &dyn Fn(&str) -> f64) -> Vec<Trade> {
    let (f, s) = (ema(&x.c, g("fast") as usize), ema(&x.c, g("slow") as usize));
    // Ch.18 rule 7 (p.373-374): stock values 4% stop / 8% target; stock index 0.5% / 1% (decision 194). 0 = the book's value.
    let stock = x.native_market.is_some();
    let pick = |v: f64, s: f64, i: f64| if v > 0. { v } else if stock { s } else { i };
    let (sp, tp, wp, side) = (pick(g("stop_pct"), 4., 0.5) / 100., pick(g("target_pct"), 8., 1.) / 100., g("wm_pct") / 100., g("side"));
    let mut out = vec![];
    // trade, stop, target, watermark reached
    let mut cur: Option<(Trade, f64, f64, bool)> = None;
    // EP6 (#243, lane K62): a bar with the stop and the target both inside its range on the real 1-minute path; `od` = the
    // position's same-day-order mark
    let on = schema_has_order(g);
    let mut od = crate::intraday_ep6::Day::Plain;
    let fin = |t: Trade, od| { let mut t = t; crate::intraday_ep6::mark(&mut t, od); t };
    for i in from..=to {
        if let Some((t, st, tg, wm)) = cur.as_mut() {
            let (d, e) = (t.dir, t.legs[0].i);
            let px = t.legs[0].px;
            if i > e {
                let (s0, t0) = (*st, *tg);
                // the daily rule (unchanged): the stop first (at its level or a gapped open), then the target
                let conv = || {
                    if d * (x.o[i] - t0) >= 0. { return Some((x.o[i], "target")); } // R4 #910
                    if let Some(q) = stop_fill(x, i, d, s0) { return Some((q, "stop")); }
                    let hit = if d > 0. { if x.o[i] >= t0 { Some(x.o[i]) } else if x.h[i] >= t0 { Some(t0) } else { None } }
                              else if x.o[i] <= t0 { Some(x.o[i]) } else if x.l[i] <= t0 { Some(t0) } else { None };
                    hit.map(|q| (q, "target"))
                };
                let (r, day) = crate::intraday_ep6::stop_target(x, i, d, s0, t0, on, ("stop", "target"), conv);
                od = od.worst(day);
                if let Some((q, why)) = r { let (t, ..) = cur.take().unwrap(); out.push(fin(close_out(t, i, q, i, why), od)); continue; }
            }
            if !*wm && d * (x.c[i] - px * (1. + d * wp)) >= 0. { *wm = true; }
            if *wm { *st = if d > 0. { st.max(s[i]) } else { st.min(s[i]) }; }
            continue;
        }
        if i == 0 || i == from { continue; }
        let k = i - 1; // set-up on the previous close, limit order today
        let d = if f[k] > s[k] && x.c[k] > f[k] { 1. } else if f[k] < s[k] && x.c[k] < f[k] { -1. } else { 0. };
        if d == 0. || !(side == 0. || side == d) { continue; }
        let bid = f[k];
        let (eo, eh, el) = crate::intraday::entry_bar(x, i); // R4 #1096
        let fill = if d > 0. { if eo <= bid { Some(eo) } else if el <= bid { Some(bid) } else { None } }
                   else if eo >= bid { Some(eo) } else if eh >= bid { Some(bid) } else { None };
        let Some(px) = fill else { continue };
        let px = crate::intraday::open_entry(x, i, px).0; // R4 #988 (a)
        let Some(px) = crate::intraday::limit_fill(x, i, d, bid, px) else { continue };
        let pct = px * (1. - d * sp);
        let st = if d > 0. { s[k].min(pct) } else { s[k].max(pct) };
        let mut t = new_trade(d, i, px, "limit"); t.signal_i = k;
        let mut wm = false;
        if d * (x.c[i] - px * (1. + d * wp)) >= 0. { wm = true; }
        let st = if wm { if d > 0. { st.max(s[i]) } else { st.min(s[i]) } } else { st };
        cur = Some((t, st, px * (1. + d * tp), wm));
        od = crate::intraday_ep6::Day::Plain;
    }
    if let Some((mut t, ..)) = cur { t = close_out(t, to, x.c[to], to, "open"); t.open = true; out.push(fin(t, od)); }
    out
}
/// EP6 (lane K62): the resolver's switch, present (and 1 by default) only for EP6 ids (intraday_ep6::add_param).
fn schema_has_order(g: &dyn Fn(&str) -> f64) -> bool { g("order") >= 0.5 }

/// p.40-42, shorts only. New-high day with lower RSI(7) and much lower volume than the earlier high day; short the open after
/// a close back below that earlier high; stop-market 0.25 above the all-time high; out the open after a close above the low day's high.
fn high_fade(x: &Ctx, from: usize, to: usize, g: &dyn Fn(&str) -> f64) -> Vec<Trade> {
    let (year, share, quiet, days) = (g("year") as usize, g("vol"), g("quiet") as usize, g("days") as usize);
    let rsi = crate::connors::rsi(&x.c, 7);
    let vol = |i: usize| x.r[i].volume.unwrap_or(f64::NAN);
    let (mut run_peak, mut prev_peak, mut last_high): (Option<usize>, Option<usize>, usize) = (None, None, 0);
    let mut armed: Option<(usize, f64)> = None; // diverging bar, earlier high
    let (mut ath, mut pend_entry, mut pend_exit) = (f64::NEG_INFINITY, None::<(usize, f64)>, false);
    let mut cur: Option<(Trade, f64, usize)> = None; // trade, stop, low day
    let mut out = vec![];
    for i in 0..=to {
        ath = ath.max(x.h[i]);
        if pend_exit { if let Some((t, ..)) = cur.take() { out.push(close_out(t, i, x.o[i], i - 1, "close above the low day's high · next open")); } pend_exit = false; }
        if let Some((sig, stop)) = pend_entry.take() {
            if x.o[i] < stop { let mut t = new_trade(-1., i, x.o[i], "open"); t.signal_i = sig; cur = Some((t, stop, i)); }
        }
        if let Some((_, stop, low)) = cur.as_mut() {
            if x.h[i] >= *stop { let px = x.o[i].max(*stop); let (t, ..) = cur.take().unwrap(); out.push(close_out(t, i, px, i, "stop above the all-time high")); }
            else if i < to && *low < i && x.c[i] > x.h[*low] { pend_exit = true; }
            else if x.l[i] < x.l[*low] { *low = i; }
        }
        if i >= year && x.h[i] > x.h[i - year..i].iter().cloned().fold(f64::NEG_INFINITY, f64::max) {
            if run_peak.is_some() && i - last_high > quiet { prev_peak = run_peak; run_peak = None; armed = None; }
            last_high = i;
            if run_peak.is_none_or(|p| x.h[i] > x.h[p]) { run_peak = Some(i); }
            if let Some(p) = prev_peak {
                if x.h[i] > x.h[p] && rsi[i] < rsi[p] && vol(i) <= share * vol(p) { armed = Some((i, x.h[p])); }
            }
        }
        if let Some((a, level)) = armed {
            if i - a > days { armed = None; }
            else if x.c[i] < level {
                armed = None;
                if cur.is_none() && i >= from && i < to { pend_entry = Some((i, ath + 0.25)); }
            }
        }
    }
    if let Some((mut t, ..)) = cur { t = close_out(t, to, x.c[to], to, "open"); t.open = true; out.push(t); }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !REVIEWED.contains(&id) { return if mine(id) { Some(vec![]) } else { None }; }
    let schema = params(id)?;
    if from > to || to >= x.c.len() { return None; }
    for k in p.keys() { if !schema.iter().any(|d| d.key == k) { return None; } }
    let Some((from, to)) = crate::intraday_ep6::window(id, x, from, to, p) else { return Some(vec![]) }; // EP6 #243 (c)
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(0., |d| d.def));
    Some(match id {
        "jcmtt_high_fade" => high_fade(x, from, to, &g),
        "jcmtt_squeeze" => squeeze(x, from, to, &g),
        "jcmtt_holp" => holp(x, from, to, &g),
        "jcmtt_rtm" => rtm(x, from, to, &g),
        "jcmtt_pivots" => pivots(x, from, to, &g),
        "jcmtt_gaps" => gaps(x, from, to, &g),
        "jcmtt_squeeze5" => squeeze5(x, from, to, &g),
        "jcmtt_scalper" => scalper(x, from, to, &g),
        "jcmtt_bricks" => bricks(x, from, to, &g),
        "jcmtt_weekly" => weekly_trend(x, from, to, &g),
        "jcmtt_sixpoint" => six(x, from, to, &g),
        "jcmtt_trin" => trin(x, from, to, &g),
        "jcmtt_vix" => vix_band(x, from, to, &g),
        _ => propulsion(x, from, to, &g),
    })
}

// Instrument admission: Carter 2026-10-25 block, moved from instrument_policy.rs on 31 Oct 2026 (lane ST).
// Admission only for the module REVIEWED lists (authors/jcarter/admission/SOURCE-CONTRACT.md); kept in one block to merge.
// Runs on actual indices, ETFs and stocks, US and India (index_etf_or_stock, nifty50 basket, declared application).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book==crate::books::jcarter::BOOK && crate::books::jcarter::reviewed(def.id) && !crate::intraday_ep::K6_SPY.contains(&def.id) && def.id!="jcmtt_trin", // SPY minute cards: intraday route; TRIN: NYSE breadth route
    label: "John Carter traded the Squeeze, HOLP/LOHP and Propulsion plays on stock-index futures, forex and US stocks; runs on indices, ETFs and single stocks (US and India) are a declared application.",
    basis: "Mastering the Trade, 3rd ed. (McGraw-Hill 2018): The Squeeze Ch.11 p.248-254, HOLP and LOHP Ch.17 p.349-358, Propulsion Plays Ch.18 p.373-378. Index/ETF/stock runs are a declared application.",
};

#[cfg(test)]
mod pivot_tests {
    use super::*;
    use crate::intraday::Bar1;

    /// Previous day 102/98/101: P = 100.333, mid P-R1 = 101.5, R1 = 102.667. A gap down to 100.5 bids P + 5 cents.
    /// Bands leave the channels on bar 0 with momentum up: long at bar 1's open, out at bar 3's open after momentum falls on bar 2.
    #[test]
    fn five_minute_squeeze_enters_and_leaves_at_the_next_open() {
        let m: Vec<Bar1> = (0..20).map(|k| { let o = 100. + (k / 5) as f64; Bar1 { m: 570 + k as u16, o, h: o + 0.05, l: o - 0.05, c: o } }).collect();
        let inside = [true, false, false, false, false];
        let mom = [0.0, 1.0, 2.0, 1.5, 1.0];
        assert_eq!(squeeze5_day(&chunk(&m, 5), &inside, &mom, 1, 0.20, 0.), vec![(1., 101., 103., "momentum weaker")]);
    }

    #[test]
    fn scalper_alert_only_turns() {
        let c = [10., 11., 12., 13., 14., 13., 12., 11.];
        let mut last = 0.;
        let got: Vec<f64> = (0..c.len()).map(|k| alert(&c, k, &mut last)).collect();
        assert_eq!(got, vec![0., 0., 0., 1., 0., 0., 0., -1.]);
    }

    #[test]
    fn bricks_turn_on_the_third_brick_back() {
        let mut b = Bricks::default();
        for c in [10., 9., 8., 7., 6.] { b.close(c); }
        assert_eq!((b.dir, b.level(1.)), (-1., 9.));
        b.close(9.);
        assert_eq!(b.dir, -1.);
        b.close(9.5);
        assert_eq!((b.dir, b.run), (1., 1));
    }

    #[test]
    fn weekly_trend_buys_the_rise_and_leaves_below_the_34_average() {
        // Fridays only, so every bar is a week end: forty rising weeks, then a fall
        let r: Vec<crate::Row> = (0..50).map(|i| {
            let c = if i < 40 { 100. + i as f64 } else { 139. - 10. * (i - 39) as f64 };
            let date = format!("{}-{:02}-{:02}", 2000 + i / 48, i / 4 % 12 + 1, i % 4 * 7 + 1);
            crate::Row { ticker: "SPY".into(), date, open: c, high: c, low: c, close: c, volume: None }
        }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = weekly_trend(&x, 0, 49, &|k| match k { "fast" => 10., "slow" => 34., _ => 1. });
        assert_eq!((t.len(), t[0].legs[0].i), (1, 33));
        assert!(t[0].exit_i > 39 && !t[0].open);
    }

    #[test]
    fn six_point_run_is_faded_and_trailed() {
        let b = |m, o, h, l, c| crate::intraday::Bar1 { m, o, h, l, c };
        let day = [b(570, 100., 100.3, 100., 100.3), b(571, 100.3, 100.7, 100.3, 100.65), b(572, 100.6, 100.6, 100.3, 100.35), b(573, 100.35, 100.55, 100.3, 100.5)];
        let t = six_day(&day, 0.6, 0.2, 0.2, 0.);
        // short at 100.60; the next minute's low 100.30 moves the stop to 100.50, hit in the minute after
        assert_eq!(t.len(), 1);
        assert!((t[0].1 - 100.6).abs() < 1e-9 && (t[0].2 - 100.5).abs() < 1e-9 && t[0].0 == -1.);
    }

    #[test]
    fn ttm_bar_follows_the_six_bars_before_it() {
        let colour = |c: [f64; 7]| {
            let r: Vec<crate::Row> = c.iter().enumerate().map(|(i, &c)| crate::Row { ticker: "SPY".into(), date: format!("2000-01-0{}", i + 1), open: c, high: c + 0.1, low: c - 0.1, close: c, volume: None }).collect();
            ttm(&Ctx::new(&r, &r, &[]), 6)
        };
        assert_eq!((colour([10., 10., 10., 10., 10., 12., 9.]), colour([10., 12., 12., 12., 12., 12., 9.])), (-1., 1.));
        // an exact tie that float addition puts a hair above the midpoint
        assert_eq!(colour([100., 100., 100., 100.07, 100.07, 100.07, 100.]), -1.);
    }

    #[test]
    fn gap_play_takes_two_targets_or_the_stop() {
        let lv = floor(102., 98., 101.);
        let bar = |m, o, h, l, c| Bar1 { m, o, h, l, c };
        let first = bar(570, 100.5, 100.5, 100.3, 100.4);
        let day = [first, bar(571, 100.5, 101.5, 100.5, 101.4), bar(572, 101.4, 102.7, 101.4, 102.6)];
        let t = pivot_day(&day, &lv, &[], 101., 0., &[]);
        assert_eq!((t.len(), t[0].0, t[0].3), (1, 1., "target"));
        assert!((t[0].1 - (lv[3] + 0.05)).abs() < 1e-9 && (t[0].2[0].0 - 101.45).abs() < 1e-9 && (t[0].2[1].0 - (lv[4] - 0.05)).abs() < 1e-9, "{t:?}");
        // a weekly level between them becomes the first target
        assert!((pivot_day(&day, &lv, &[101.], 101., 0., &[])[0].2[0].0 - 100.95).abs() < 1e-9);
        let t = pivot_day(&[first, bar(571, 100.4, 100.4, 99.0, 99.1)], &lv, &[], 101., 1., &[]);
        assert_eq!((t[0].3, t[0].2.len()), ("stop", 1));
        assert!((t[0].2[0].0 - (t[0].1 - 1.2)).abs() < 1e-9, "stop 20 + 10 x 10 cents: {t:?}");
    }

    #[test]
    fn vix_band_buys_the_spike_and_sells_at_the_average() {
        let r: Vec<crate::Row> = (0..25).map(|i| crate::Row { ticker: "SPY".into(), date: format!("2000-01-{:02}", i + 1), open: 100., high: 110., low: 90., close: 100. + i as f64, volume: None }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        let mut v = vec![20.; 25];
        (v[21], v[22], v[23]) = (40., 30., 19.);
        x.extra.insert("VIX.Close".into(), v);
        let t = vix_band(&x, 0, 24, &|k| if k == "n" { 20. } else { 2. });
        assert_eq!(t.iter().map(|t| (t.legs[0].i, t.exit_i)).collect::<Vec<_>>(), vec![(21, 23)]);
    }

    #[test]
    fn trin_close_trades_one_day() {
        let r: Vec<crate::Row> = (0..5).map(|i| crate::Row { ticker: "SPX".into(), date: format!("2000-01-0{}", i + 3), open: 100., high: 110., low: 90., close: 100. + i as f64, volume: None }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert("TRIN".into(), vec![2.5, 1.0, 0.5, f64::NAN, 3.0]);
        let t = trin(&x, 0, 4, &|k| match k { "hi" => 2., "lo" => 0.6, _ => 0. });
        assert_eq!(t.iter().map(|t| (t.dir, t.legs[0].i, t.exit_i)).collect::<Vec<_>>(), vec![(1., 0, 1), (-1., 2, 3)]);
    }

    /// Gap down 30 cents: stop 45 cents under the open, target the prior close; half off at the middle as an option.
    #[test]
    fn gap_fade_targets_and_stop() {
        let bar = |m, o, h, l, c| Bar1 { m, o, h, l, c };
        let day = [bar(570, 100.0, 100.1, 99.9, 100.0), bar(571, 100.0, 100.35, 100.0, 100.3)];
        let t = gap_day(&day, 100.3, false, 0.).unwrap();
        assert_eq!((t.0, t.1, t.3), (1., 100.0, "target"));
        assert_eq!(t.2, vec![(100.3, 1.)]);
        assert_eq!(gap_day(&day, 100.3, true, 0.).unwrap().2.len(), 2);
        let s = gap_day(&[bar(570, 100.0, 100.0, 99.5, 99.6)], 100.3, false, 0.).unwrap();
        assert!(s.3 == "stop" && (s.2[0].0 - 99.55).abs() < 1e-9, "{s:?}");
        assert!(gap_day(&day, 100.05, false, 0.).is_none() && gap_day(&day[1..], 100.3, false, 0.).is_none());
    }

    /// No gap: the first move down to the pivot is bought from 9:45; one that came earlier is over.
    #[test]
    fn first_move_to_the_pivot_is_faded_once() {
        let lv = floor(102., 98., 101.);
        let bar = |m, o, h, l, c| Bar1 { m, o, h, l, c };
        let t = pivot_day(&[bar(585, 101., 101., 100.3, 100.4)], &lv, &[], 101., 0., &[]);
        assert!(t.len() == 1 && (t[0].1 - (lv[3] + 0.05)).abs() < 1e-9, "{t:?}");
        assert!(pivot_day(&[bar(570, 101., 101., 100.3, 101.), bar(585, 101., 101., 100.3, 100.4)], &lv, &[], 101., 0., &[]).is_empty());
        assert_eq!(levels(&[1.0, 1.3, 2.0, 2.1, 2.2, 2.3, 2.4], &[]).len(), 8, "one pair more than 40 cents apart");
    }
}
