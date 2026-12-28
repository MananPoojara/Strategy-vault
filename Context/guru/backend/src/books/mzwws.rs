//! Martin Zweig, *Martin Zweig's Winning on Wall Street* (updated & revised ed., 1994). Source + audit: library/mzwws/.
//! Live: the two breadth "thrust" momentum indicators (ten-day A/D ratio >= 2, double 9-to-1 up-volume days) held for
//! the book's own three-month test span, and the calendar strategies of Ch 9 (pre-holiday, optimal holiday, summer).
//! Monetary/sentiment models need data the vault does not have; the Four Percent Model and the month-end window
//! are already in the vault (mbsot_zweig4, kftsm_month_end with p.day=1).
use crate::connors::{claim, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "mzwws";
/// Admitted ids (authors/zweig/laneb/SOURCE-CONTRACT.md).
pub const REVIEWED: &[&str] = &["mzwws_preholiday", "mzwws_holiday_optimal", "mzwws_summer", "mzwws_ad_2to1", "mzwws_ad_2to1_nse", "mzwws_double_91", "mzwws_double_91_nse"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NYSE_AD: &[&str] = &["NYSE_ADV_DEC.Advances", "NYSE_ADV_DEC.Declines"];
const NSE_AD: &[&str] = &["NSE_ADV_DEC.Advances", "NSE_ADV_DEC.Declines"];
const NYSE_UV: &[&str] = &["NYSE_ADV_DEC.AdvVolume", "NYSE_ADV_DEC.DecVolume"];
const NSE_UV: &[&str] = &["NSE_ADV_DEC.AdvVolume", "NSE_ADV_DEC.DecVolume"];

const HOLD_NOTE: &str = "Exit: the book says these two indicators 'as designed ... do not give sell signals' (p.93); its own test is 'invested $10,000 in the market averages only at such signals, held for three months, and then sold' (p.85, tables 14-16). \
That printed three-month hold is the default exit (param hold_months; the tables also print 6 and 12 months). Three months = the first bar dated on/after the same calendar day three months later (month-end clamped). \
Buy on the close of the signal day; a new signal needs the indicator to arrive again while flat (signals during a hold are ignored, as the book ignores 'repeats').";

const HOL_NOTE: &str = "Holiday dates are computed from the US rules (Good Friday = Easter-2; Memorial Day = last Monday of May from 1971, May 30 before; July 4 / Christmas observed on Friday when on Saturday and Monday when on Sunday; Labor Day = first Monday of September; Thanksgiving = fourth Thursday of November; New Year = Jan 1). \
Pre-holiday day = last bar dated before the observed holiday, post-holiday day = first bar after it, so the same dates are used on the Indian index (instrument swap; NSE is open on most US holidays). \
Book index: Zweig Unweighted Price Index, Jan 1952 - Jun 1985 (not available): run on DJI/SPX/NIFTY. All trades close-to-close.";

pub fn catalogue() -> Vec<StrategyDef> {
    use Status::*;
    let d = |id, name, group, dir, status, series: &'static [&'static str], rules, notes, claim| StrategyDef {
        id, name, group, session: 0, dir, status, needs_volume: false, needs_vix: false, needs_series: series, book: BOOK, rules, notes, claim,
    };
    const AD_RULES: &[&str] = &[
        "F|\"I like to track the Advance/Decline Ratio (A/D ratio) over a ten-day period. It's very rare for advances to lead declines by a ratio of 2-to-1 over such a span.\" Ratio = advances / declines (NYSE, unchanged ignored), ten-day totals (p.85).",
        "E|Signal when \"the ten-day A/D ratio reached 2-to-1 or more\" (p.85); buy at the close.",
        "X|\"Had you invested $10,000 in the market averages only at such signals, held for three months, and then sold\" (p.85) - exit three calendar months later at the close.",
    ];
    const UV_RULES: &[&str] = &[
        "F|9-to-1 up day: \"daily up volume leads down volume by a ratio of 9-to-1 or more\" (unchanged volume ignored; p.87).",
        "E|\"having two of them within a reasonably short span is very bullish. I call it a 'double 9-to-1' when two such days occur within three months of one another\" (p.88): buy at the close of the second 9-to-1 up day (table 15 dates). Both types (with or without intervening 9-to-1 down days) count (p.88).",
        "X|Table 15/16: % change 3, 6, 12 months later; \"the investor who bought the ZUPI and held for a year after double 9-to-1 signals\" (p.92-93). Default: sell three months later at the close.",
    ];
    vec![
        d("mzwws_ad_2to1", "Ten-day Advance/Decline ratio >= 2-to-1 · NYSE breadth", "Ch 5 · Momentum indicators", "Long", Live, NYSE_AD, AD_RULES,
          HOLD_NOTE, claim("11 signals 1953-1991", "", "+7.5%/qtr S&P (3 mo.)", "3 months", "Table 14: 1/26/54 ... 2/5/91, S&P 500")),
        d("mzwws_ad_2to1_nse", "Ten-day Advance/Decline ratio >= 2-to-1 · NSE breadth (India)", "Ch 5 · Momentum indicators", "Long", Live, NSE_AD, AD_RULES,
          "India mapping: NSE advances/declines (extra_data NSE_ADV_DEC, 1999-) on NIFTY 50. Same exit as the NYSE version.", None),
        d("mzwws_double_91", "Double 9-to-1 up-volume days · NYSE breadth", "Ch 5 · Momentum indicators", "Long", Live, NYSE_UV, UV_RULES,
          HOLD_NOTE, claim("16 signals 1960-1993", "", "+7.0%/qtr Dow (3 mo.)", "3 months", "Table 15: 11/12/62 ... 6/8/88, Dow")),
        d("mzwws_double_91_nse", "Double 9-to-1 up-volume days · NSE breadth (India)", "Ch 5 · Momentum indicators", "Long", Live, NSE_UV, UV_RULES,
          "India mapping: NSE up/down volume (extra_data NSE_ADV_DEC AdvVolume/DecVolume, 1999-) on NIFTY 50.", None),
        d("mzwws_preholiday", "Pre-holiday day (seven holidays)", "Ch 9 · Seasonal indicators", "Long", Live, &[], &[
            "E|\"on the last trading day prior to the holiday, the market had an exceptional tendency to rise\"; holidays: \"Easter, Memorial Day, July 4th, Labor Day, Thanksgiving, Christmas, and New Year's\" (Presidents' Day and Election Day excluded; p.156).",
            "E|\"had you invested $10,000 on only the one day preceding the Easter holiday\" (p.157): buy at the close of the day before the pre-holiday day.",
            "X|Sell at the close of the pre-holiday day (table 27 measures the market's direction on that one day).",
            "A|Option include_post=1: also the day after Thanksgiving and the day after Christmas (table 27 'Total of all 9 days').",
        ], HOL_NOTE, claim("233 (7 holidays) / 299 (9 days)", "86% (193 up/28 down/12 unch.)", "+0.43%/day", "1 day", "Table 27: ZUPI 1/1952-6/1985")),
        d("mzwws_holiday_optimal", "Optimal holiday strategy (long the holiday, short after a subpar holiday)", "Ch 9 · Seasonal indicators", "Long/Short", Live, &[], &[
            "E|Easter, Memorial Day, July 4th, Labor Day, New Year's: long the pre-holiday day; \"if, at the close of the day, the market is unchanged or down ... then one should sell short the market for the day after the holiday\" (p.161).",
            "E|Christmas: long the pre-holiday day and the day after Christmas; \"if the market is flat or down on the day following Christmas, then at the close of that day we would short the market for one day following\" (p.162).",
            "E|Thanksgiving: long Wednesday and Friday; \"If the Zweig Unweighted Price Index rises by less than .50% during the Wednesday and Friday combined, then we'll short the market at the Friday close and hold that short position for one more day\" (p.162).",
            "X|Each position is closed at the close of its last day (table 28 counts days invested).",
        ], HOL_NOTE, claim("347 days / 233 holiday periods", "96% of days (223 up/8 down/2 unch.)", "+0.45%/day, +0.67%/period", "1-3 days", "Table 28: ZUPI 1/1952-6/1985")),
        d("mzwws_summer", "Summer: buy end of May, sell right after Labor Day", "Ch 9 · Seasonal indicators", "Long", Live, &[], &[
            "E|\"For trading strategies involving months of the year, the best would be to buy stocks at the end of May\" (p.168): buy at the close of the last trading day of May.",
            "X|\"hold them throughout June, July, and August, and sell right after the Labor Day holiday\" (p.168): sell at the open of the first trading day after Labor Day.",
        ], "Labor Day = first Monday of September (on NIFTY: first bar dated after that Monday). 'Right after' read as the first opportunity, the next session's open.",
          claim("", "", "+3.5% S&P through August", "~3 months", "p.168-169, S&P 500 1928-2/1993")),
        // ---- already in the vault
        d("mzwws_four_percent", "Four Percent Model (weekly Value Line)", "Ch 5 · Momentum indicators", "Long/Short", NotTestable(
            "duplicate: same rule already live as mbsot_zweig4 (long side; Zweig's table 18 also shorts the sell signals). Book index Value Line Composite is not in the vault."), &[], &[
            "E|\"gives a buy signal when the weekly Value Line Index rallies 4% or more from any weekly close. It then gives a sell signal when the weekly close of the Value Line Composite drops by 4% or more from any weekly peak\" (p.94)"],
            "Table 18/19 (5/6/66-2/22/93, Value Line): 116 trades, buys 58 (48% profitable, +4.7%/trade), sells 58 (45%, +2.4%), $10,000 -> $241,538. Not re-implemented (duplicate).", None),
        d("mzwws_month_end", "Month-end five-day window (Fosback)", "Ch 9 · Seasonal indicators", "Long", NotTestable(
            "duplicate: identical to kftsm_month_end with p.day=1 (buy at the close before the last trading day, sell at the close of trading day 4 of the next month)"), &[], &[
            "E|\"buying no-load funds just prior to the last trading day of the month, and selling them after the fourth trading day of the next month\" (p.170)"],
            "Fosback 1928-4/1975 S&P: $10,000 -> $569,135, .71%/period; Zweig 4/1975-6/1985 S&P: $13,322, .24%/period (p.169-170).", None),
        // ---- data the vault does not have
        d("mzwws_prime_rate", "Prime Rate Indicator", "Ch 4 · Monetary indicators", "Long", Live, &["DPRIME"], &[
            "E|\"Any initial cut in the prime rate if the prime's peak was less than 8%\"; \"If the prime's peak is 8% or higher, a buy signal comes on either the second of two cuts or on a full 1% cut in the rate\" (p.46 of the scan; printed in the 1994 edition as p.45)",
            "X|\"Any initial hike in the prime rate if the prime's low is 8% or greater\"; \"If the prime's low is less than 8%, a sell signal comes on the second of two hikes or on a full 1% jump\" (p.47). Zweig's own long/cash test (p.48): buy-and-hold on the buy signals, money market (7%) on the sell signals; here long on a buy signal and flat from a sell signal (one position; hold-until-the-opposite-signal is the printed reverse rule, R4 #344).",
            "A|[Declared reading 1, lane Z1 20 Nov 2026, R4 #339/#343] the prime's 'peak' (for a cut) / 'low' (for a hike) = the rate just before the current run of same-direction changes began; a change in the opposite direction ends the run, so 'the second of two cuts' (hikes) = the second consecutive cut (hike) of one run (the book's examples: 'has risen several times ... finally cut', 'later cut again')",
            "A|[Declared reading 2] 'a full 1% cut / jump' = one change of 1.0 point or more at a time (p.46: 'A full-point change at one time is much rarer'); a signal in the same direction as the current mode changes nothing; no mode before the first signal (flat), and the run state starts at the first held print (FRED DPRIME from 1955-08-04: Zweig's first buy 3/17/54 and the 10/14/55 sell are not reproducible, the pre-1955 prime and the hike before 10/14/55 are not held)",
            "A|[Declared reading 3, R4 #372/#374 lag; engine-wide, not counted] the held prime series is the FRED daily series (effective dates); a change dated t is acted on only from the close of t+1 and fills at the open of t+2 (default); option fill = 1 fills at the open of t+1, fill = 2 at the close of the change date as the printed tables do (both look ahead)"],
            "Tables 1-2 (pp.49 and 51 of the scan, 1954-1996; the 1994 edition prints 1954-1993: 21 buys, 19 sells) list every signal: 22 buys and 21 sells to 3/20/96, S&P 500 buys +15.5%/yr vs buy-and-hold 7.9%. Lane Z1 compared the signal dates with the held FRED DPRIME (authors/held-1119/Z1/): 26 of 43 printed dates reproduce exactly and 7 more within 6 days; 10 do not (2 predate the series; 8 are differences between FRED's prime and the series Zweig used, e.g. 6/16/81, 3/8/82 and 7/14/89). The default is not changed to fit the table (R4 #348). Runs on SPX (from 1983) only.", 
            claim("", "", "S&P buys +15.5%/yr (to 1996)", "", "Tables 1-2, 1954-1996 (pp.49, 51 of the scan)")),
        d("mzwws_fed_indicator", "Fed Indicator (discount rate + reserve requirements)", "Ch 4 · Monetary indicators", "Long", Live, &[], &[
            "F|A hike in the discount rate or in reserve requirements = -1 for six months and wipes that tool's positive points; an initial cut (first after a rise, or first change of that tool in two years) wipes its negatives and adds +2, one point lost after six months and the other after a year; each further cut +1 for six months. The two tools are added (pp.52-54). Federal funds rate changes count like discount rate changes from the cut of 6 July 1995 (table 5, p.60). The announced funds moves of February to April 1994 are not counted: table 20 (p.107) still scores the Fed neutral on 1 and 19 April 1994.",
            "E|\"Extremely Bullish = +2 or more points\" (p.55): buy when the indicator reaches +2.",
            "X|\"it would pay for a patient and risk-averse investor to stay completely out of the stock market at any time the Fed Indicator rated anything less\" (p.59): sell when it falls to +1 or lower.",
            "A|Counted 1 (unstated): each Board action on reserves is one change (phased dates once, marginal and supplementary requirements included); direction = net effect on required reserves",
            "A|Counted 2 (unstated): a discount-rate and a federal-funds move in the same direction within seven days count once",
            "A|Counted 3 (unstated): a change's points expire on the same day of the month, six or twelve months later (the 29th to 31st read as the 28th)",
            "A|Counted 4 (unstated): the first change of a tool in the list, if a cut, counts as an initial cut",
            "A|Staggered rounds (not counted as unstated, R4 #842): a discount-rate move the Reserve Banks made on different days is dated by the New York Bank's day; this is inferred from the dates printed in Table 5 (p.60: 6/10/60, 8/30/68, 11/19/71), the text itself does not state it. It is New York's EFFECTIVE day, which can be a few days after the announcement. Two printed dates do not follow it: 5/6/80 (p.70, Table 9; listed 9 May 1980) and 11/3/70 (Table 5; listed 13 November 1970)",
            "A|Data substitution (R4 #340): every discount-rate move is dated by the day the Board approved or announced it (Annual Reports, Federal Reserve Bulletin, Board releases; 9 September 1955 is New York's effective day, no approval date was found) and a reserve change by its announcement where the Federal Reserve or the book (p.70, table 9) gives that date, else by effective date; the 1980-81 discount-rate surcharge moves count as discount-rate moves, all of them, up and down (p.70 calls the 6 May 1980 removal a cut; a basic-rate and surcharge change announced together are one move)",
            "A|Lag (engine-wide, R4 #372): a change dated t counts from the next bar and fills at the open of the bar after it",
            "A|Cash earns nothing here; the book's $887,824 adds 6% on cash while out (p.60). Fills at the next open."],
            "Rate and reserve changes: sourced list to December 2026. No signal before 1954. Table 5 (p.60) is compared in the card's status text. On the Norgate $SPX file the open equals the close before 1962, and mostly the previous close from 1962 to about 2005, so many next-open fills are a day's close.",
            claim("", "", "+22.0% a year on the S&P 500 while in (11.9 of 38.2 years)", "", "Tables 4-5, pp.58-60, 24 January 1958 to 20 March 1996")),
        d("mzwws_installment_debt", "Installment Debt Indicator", "Ch 4 · Monetary indicators", "Long", Live, &["BOU_INSTDEBT"], &[
            "F|\"Take that total for the month and divide by the total for the same month a year ago. Then subtract 1.000.\" Non-seasonally adjusted figure (p.64), one decimal of a percent.",
            "E|\"A buy signal is given when the year-to-year change in installment debt has been falling and drops to under 9%.\" (p.64)",
            "X|\"A sell signal comes when the year-to-year change has been rising and hits 9% or more.\" (p.65)",
        ], "Unstated choices: (1) each figure is used from a nominal release date, the 18th of the second month after the data month (receipt days in table 6, pp.66-67, run from the 13th to the 19th); (2) \"has been falling\" and \"has been rising\" are read as one crossing of 9% at a release, not a trend over several months; (3) flat until the first buy; (4) the figure is rounded to one decimal of a percent, as Zweig's three-decimal ratio. Fills at the next open; before 1962 the S&P 500 file's open equals the close, so 7 of the 25 fills are closes; from 1962 to about 2005 the open mostly equals the previous close. Printed dates read as misprints: table 8's twelfth buy \"11/18/90\" as 18 January 1990 (table 7 has 1/18/90, and S&P 338.19 is that day's close); table 7's sell \"8/13/75\" as 8/13/76 (table 8). Today's revised figures (hindsight), Federal Reserve G.19 total consumer credit (FRED TOTALNS), not the figures Zweig had: against the 36 months of table 6 (1974-76) they differ by 1.4 points on average and are on the other side of 9% in 4. The book's index is the Zweig Unweighted Price Index (table 7) and the S&P 500 (table 8); this card uses the S&P 500. The printed signal dates are not reproduced (14 of 24 within two months). No dividends, no interest while out, no costs.",
          claim("", "", "S&P buy periods +10.6% a year vs +7.8% buy-and-hold", "", "Table 8, p.69, S&P 500 1951-1996")),
        d("mzwws_monetary_model", "Monetary Model (prime + Fed + installment debt)", "Ch 4 · Monetary indicators", "Long", Live, &["BOU_PRIME", "BOU_INSTDEBT"], &[
            "F|Model points: Fed Indicator +2 or more = 4, 0 or +1 = 2, -1 or -2 = 1, -3 or less = 0 (p.70); Prime Rate and Installment Debt Indicators = 2 on a buy signal, 0 on a sell signal (p.70-71). Fed Indicator: a hike in the discount rate or in reserve requirements = -1 for six months and wipes that tool's positive points; an initial cut (first after a rise, or first change of that tool in two years) wipes its negatives and adds +2, one point lost after six months and the other after a year; each further cut +1 for six months (p.52-54). Federal funds rate changes count like discount rate changes from the cut of 6 July 1995 (table 5, p.60). The announced funds moves of February to April 1994 are not counted: table 20 (p.107) still scores the Fed neutral on 1 and 19 April 1994.",
            "E|\"When the Monetary Model rises to 6 points, it trips a buy signal.\" (p.73)",
            "X|\"That buy remains in effect until the model falls to 2 points, which then flashes a sell signal.\" (p.73)",
            "A|Counted 1 (unstated; prime part): the prime's 'peak' or 'low' is the rate just before the current run of same-direction changes; 'second of two' cuts or hikes means two consecutive ones of one run",
            "A|Counted 2 (unstated; installment part): 'has been falling' and 'has been rising' (pp.64-65) are read as one crossing of 9% at a release",
            "A|Counted 3 (unstated): each Board action on reserves is one change (phased dates once, marginal and supplementary requirements included); direction = net effect on required reserves",
            "A|Counted 4 (unstated): a discount-rate and a federal-funds move in the same direction within seven days count once",
            "A|Counted 5 and 6 (unstated; shared with the Fed Indicator, which reads the same Fed list, R4 #821): a change's points expire on the same day of the month, six or twelve months later (the 29th to 31st read as the 28th), and the first change of a tool in the list, if a cut, counts as an initial cut",
            "A|Settled by the book: a full 1% prime move is one change of a point or more (p.45, 'A full-point change at one time is much rarer'); installment figure to one decimal of a percent (p.64, Zweig's three-decimal ratio)",
            "A|Engine-wide lag (R4 #372): a prime change is used from the day after it; installment figures from the 18th of the second month after the data month; fills at the next open",
            "A|Staggered rounds (not counted as unstated, R4 #842): a discount-rate move the Reserve Banks made on different days is dated by the New York Bank's day; this is inferred from the dates printed in Table 5 (p.60: 6/10/60, 8/30/68, 11/19/71), the text itself does not state it. It is New York's EFFECTIVE day, which can be a few days after the announcement. Two printed dates do not follow it: 5/6/80 (p.70, Table 9; listed 9 May 1980) and 11/3/70 (Table 5; listed 13 November 1970)",
            "A|Data substitution (R4 #340): every discount-rate move is dated by the day the Board approved or announced it (Annual Reports, Federal Reserve Bulletin, Board releases; 9 September 1955 is New York's effective day, no approval date was found) and a reserve change by its announcement where the Federal Reserve or the book (p.70, table 9) gives that date, else by effective date; the 1980-81 discount-rate surcharge moves count as discount-rate moves, all of them, up and down (p.70 calls the 6 May 1980 removal a cut; a basic-rate and surcharge change announced together are one move); FRED prime and today's revised installment figures instead of Zweig's series; a part with no signal yet in the held data scores 0",
            "A|From 16 April 1956, the first date on which every part has had a signal, to 4 September 2020 on the S&P 500: +6,659% against +7,045% for holding, largest fall 61.6% against 56.8%. The earlier years run on fewer parts (R4 #781)"],
            MONETARY_NOTE, claim("", "", "10 buys, 9 sells to 1996; +15% a year on buys, unweighted price index", "", "Table 10, p.74, 1954-1996")),
        d("mzwws_super_model", "Super Model (Monetary Model + Four Percent Model)", "Ch 6 · Combining monetary and momentum", "Long", Live, &["BOU_PRIME", "BOU_INSTDEBT"], &[
            "F|The Monetary Model's points (0-8) plus 2 when the Four Percent Model is on a buy signal, 0 on a sell signal (p.103-105)",
            "E|Buy when the Super Model reaches 6 or more (p.106)",
            "X|\"The buy signal remains in effect until the Super Model drops to 3 points or less, at which time it gives a sell signal.\" (p.107)",
            "A|Counted 1 (unstated; prime part): the prime's 'peak' or 'low' is the rate just before the current run of same-direction changes; 'second of two' cuts or hikes means two consecutive ones of one run",
            "A|Counted 2 (unstated; installment part): 'has been falling' and 'has been rising' (pp.64-65) are read as one crossing of 9% at a release",
            "A|Counted 3 (unstated): each Board action on reserves is one change (phased dates once, marginal and supplementary requirements included); direction = net effect on required reserves",
            "A|Counted 4 (unstated): a discount-rate and a federal-funds move in the same direction within seven days count once",
            "A|Counted 5 and 6 (unstated; shared with the Fed Indicator, which reads the same Fed list, R4 #821): a change's points expire on the same day of the month, six or twelve months later (the 29th to 31st read as the 28th), and the first change of a tool in the list, if a cut, counts as an initial cut",
            "A|Settled by the book: a full 1% prime move is one change of a point or more (p.45, 'A full-point change at one time is much rarer'); installment figure to one decimal of a percent (p.64, Zweig's three-decimal ratio)",
            "A|Engine-wide lag (R4 #372): a prime change is used from the day after it; installment figures from the 18th of the second month after the data month; fills at the next open",
            "A|Staggered rounds (not counted as unstated, R4 #842): a discount-rate move the Reserve Banks made on different days is dated by the New York Bank's day; this is inferred from the dates printed in Table 5 (p.60: 6/10/60, 8/30/68, 11/19/71), the text itself does not state it. It is New York's EFFECTIVE day, which can be a few days after the announcement. Two printed dates do not follow it: 5/6/80 (p.70, Table 9; listed 9 May 1980) and 11/3/70 (Table 5; listed 13 November 1970)",
            "A|Data substitution (R4 #340): every discount-rate move is dated by the day the Board approved or announced it (Annual Reports, Federal Reserve Bulletin, Board releases; 9 September 1955 is New York's effective day, no approval date was found) and a reserve change by its announcement where the Federal Reserve or the book (p.70, table 9) gives that date, else by effective date; the 1980-81 discount-rate surcharge moves count as discount-rate moves, all of them, up and down (p.70 calls the 6 May 1980 removal a cut; a basic-rate and surcharge change announced together are one move); FRED prime and today's revised installment figures instead of Zweig's series; a part with no signal yet in the held data scores 0",
            "A|Four Percent part on the Value Line Geometric weekly close (p.93), Norgate $VLIC from 30 June 1961; the card gives no signal before the first 4% move in that series",
            "A|The run ends at the last Value Line date held (11 September 2020): the Four Percent part has no input after it",
            "A|From 11 August 1961, the first date on which every part has had a signal (the Four Percent part is last), to 4 September 2020 on the S&P 500: +4,856% against +4,935% for holding, largest fall 62.8% against 56.8%. The earlier years run on fewer parts (R4 #781)"],
            MONETARY_NOTE, claim("", "", "buy periods against the unweighted price index, 1966-1996", "", "Table 21, p.109")),
        d("mzwws_double_barreled", "Double-barreled buy (2-to-1 A/D + super-bullish Fed)", "Ch 10 · Major bull markets", "Long", Live, NYSE_AD, &[
            "E|\"a Super-Advance/Decline Ratio and a Super-Bullish Fed Indicator reading simultaneously. It is sufficient if the two occur within a relatively brief span of one another ... a three-month time frame\" (p.178). Super A/D: advances to declines 2-to-1 over ten days; super-bullish Fed: \"must rise from a rating of zero points or less to a score of +3 points or more\" (p.178)",
            "X|\"held for eighteen months after these potent signals\" (p.181); a newer signal restarts the 18 months (p.180: the 1932 returns are cut off at the 1933 signal)",
            "F|Result (Table 33, p.180): 12 signals 1932-1991, $10,000 to $405,004 in the S&P 500 over 17.2 years. Funds-rate changes count like discount-rate changes (p.50)",
            "A|Counted 1 (unstated): the super-bullish reading is read as the day the Fed Indicator reaches +3 from zero or less, not every later day it stays there",
            "A|Counted 2 (unstated; Fed Indicator): each Board action on reserve requirements is one change, direction = net effect",
            "A|Counted 3 (unstated; Fed Indicator): discount and funds moves in the same direction within 7 days are one change",
            "A|Counted 4 and 5 (unstated; shared with the Fed Indicator, which reads the same Fed list, R4 #821): a change's points expire on the same day of the month, six or twelve months later (the 29th to 31st read as the 28th), and the first change of a tool in the list, if a cut, counts as an initial cut",
            "A|Staggered rounds (not counted as unstated, R4 #842): a discount-rate move the Reserve Banks made on different days is dated by the New York Bank's day; this is inferred from the dates printed in Table 5 (p.60: 6/10/60, 8/30/68, 11/19/71), the text itself does not state it. It is New York's EFFECTIVE day, which can be a few days after the announcement. Two printed dates do not follow it: 5/6/80 (p.70, Table 9; listed 9 May 1980) and 11/3/70 (Table 5; listed 13 November 1970)",
            "A|Data substitution (R4 #340): every discount-rate move is dated by the day the Board approved or announced it (Annual Reports, Federal Reserve Bulletin, Board releases; 9 September 1955 is New York's effective day, no approval date was found) and a reserve change by its announcement where the Federal Reserve or the book (p.70, table 9) gives that date, else by effective date; the 1980-81 discount-rate surcharge moves count as discount-rate moves, all of them, up and down (p.70 calls the 6 May 1980 removal a cut; a basic-rate and surcharge change announced together are one move); a tool with no change yet scores 0. Engine lag (R4 #372): signal at the close, filled at the next open"], "Twelve signals 1932-1991 (Table 33).", None),
        // ---- not testable
        d("mzwws_sentiment", "Sentiment indicators (fund cash, advisors, odd lots, short interest, put/call ...)", "Ch 8 · Sentiment indicators", "Long", NotTestable(
            "no fixed levels: 'There is no magic level of optimism or pessimism that gives precise signals' (p.128); data also not in the vault"), &[], &[
            "F|Mutual fund cash/assets peaks and troughs, advisory sentiment, etc. (p.125-154)"], "", None),
        d("mzwws_calendar_stats", "Days of the week, months, presidential cycle", "Ch 9 · Seasonal indicators", "Long", NotTestable(
            "statistics without a trading rule (e.g. 'these tendencies might be overwhelmed by more important indicators', p.165; the election cycle 'clearly not enough to dominate strategy', p.173)"), &[], &[
            "F|Friday/Monday effects (p.164-165), monthly tendencies tables 29-30 (p.166-168), election cycle table 31 (p.171-173)"], "", None),
        d("mzwws_tax_selling", "Year-end tax-selling stocks", "Ch 9 · Seasonal indicators", "Long", NotTestable(
            "stock selection with a discretionary sell ('The sell date is quite arbitrary, but if the market acts well in January...', p.174)"), &[], &[
            "E|\"search for stocks that have made new lows sometime around late December ... Buy them and hold them for a few weeks\" (p.174)"], "", None),
        d("mzwws_bear_conditions", "Three crucial conditions for bear markets", "Ch 10 · Major bear markets", "Long", NeedsData("PPI, S&P/Dow P/E ratios and yield-curve history; warnings, no exit rules"), &[], &[
            "F|Extreme deflation (six-month average annualised PPI change <= -10%), P/E >= 18 (S&P) or 20 (Dow), inverted yield curve (p.182-189)"], "Warning conditions, not a trading system.", None),
        d("mzwws_stock_rules", "Stock selection and stop rules", "Ch 11-14 · Stocks, stops, short selling", "Long/Short", NotTestable(
            "individual-stock fundamentals and judgement; not an index rule"), &[], &[
            "F|Earnings, P/E, insider and relative-strength screens; stop-loss guidance for individual stocks (p.195-256)"], "", None),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "mzwws_ad_2to1" => ("mzwws_thrust", "Zweig breadth thrusts", "10-day A/D >= 2 · NYSE"),
        "mzwws_ad_2to1_nse" => ("mzwws_thrust", "Zweig breadth thrusts", "10-day A/D >= 2 · NSE"),
        "mzwws_double_91" => ("mzwws_thrust", "Zweig breadth thrusts", "Double 9-to-1 · NYSE"),
        "mzwws_double_91_nse" => ("mzwws_thrust", "Zweig breadth thrusts", "Double 9-to-1 · NSE"),
        "mzwws_preholiday" => ("mzwws_seasonal", "Zweig seasonal strategies", "Pre-holiday"),
        "mzwws_holiday_optimal" => ("mzwws_seasonal", "Zweig seasonal strategies", "Optimal holiday"),
        "mzwws_summer" => ("mzwws_seasonal", "Zweig seasonal strategies", "Summer"),
        "mzwws_month_end" => ("mzwws_seasonal", "Zweig seasonal strategies", "Month-end (duplicate)"),
        "mzwws_calendar_stats" | "mzwws_tax_selling" => ("mzwws_seasonal", "Zweig seasonal strategies", "Statistics"),
        "mzwws_four_percent" | "mzwws_super_model" | "mzwws_double_barreled" => ("mzwws_models", "Zweig models", "Momentum/monetary"),
        "mzwws_prime_rate" | "mzwws_fed_indicator" | "mzwws_installment_debt" | "mzwws_monetary_model" => ("mzwws_models", "Zweig models", "Monetary"),
        "mzwws_sentiment" | "mzwws_bear_conditions" | "mzwws_stock_rules" => ("mzwws_other", "Zweig other", ""),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        "mzwws_prime_rate" => Some(vec![
            p("level", "High/low prime-rate dividing line % (book: 8)", 8.0, 4.0, 12.0, 0.5),
            p("full", "A full-point change at one time, in points (book: 1)", 1.0, 0.5, 2.0, 0.25),
            p("fill", "[Options, not the default] 1 = fill at the open after the change date (looks one day ahead, R4 #372); 2 = fill at the change date's close as the printed tables do (looks ahead)", 0.0, 0.0, 2.0, 1.0),
        ]),
        "mzwws_double_barreled" => Some(vec![]),
        "mzwws_ad_2to1" | "mzwws_ad_2to1_nse" => Some(vec![
            p("days", "A/D ratio span (days)", 10.0, 5.0, 20.0, 1.0),
            p("ratio", "Advances/declines ratio threshold", 2.0, 1.5, 3.0, 0.1),
            p("hold_months", "Months held (book tables: 3 or 6)", 3.0, 1.0, 12.0, 1.0),
        ]),
        "mzwws_double_91" | "mzwws_double_91_nse" => Some(vec![
            p("ratio", "Up/down volume ratio for a 9-to-1 day", 9.0, 5.0, 12.0, 0.5),
            p("window_months", "Second 9-to-1 day within (months)", 3.0, 1.0, 6.0, 1.0),
            p("hold_months", "Months held (book tables: 3, 6 or 12)", 3.0, 1.0, 12.0, 1.0),
        ]),
        "mzwws_preholiday" => Some(vec![p("include_post", "Also the days after Thanksgiving and Christmas (table 27 '9 days')", 0.0, 0.0, 1.0, 1.0),
            p("entry_back", "Entry: close N trading days before the pre-holiday close (1; Kaeppel 2, Kaufman p.500)", 1.0, 1.0, 5.0, 1.0)]),
        "mzwws_holiday_optimal" => Some(vec![p("thanks_min", "Thanksgiving Wed+Fri gain below which to short (%)", 0.5, 0.0, 2.0, 0.1)]),
        "mzwws_summer" | "mzwws_fed_indicator" | "mzwws_installment_debt" | "mzwws_monetary_model" | "mzwws_super_model" => Some(vec![]),
        _ => None,
    }
}

// ---------------------------------------------------------------- dates
pub fn ymd(d: &str) -> (i64, i64, i64) { (d[0..4].parse().unwrap_or(0), d[5..7].parse().unwrap_or(0), d[8..10].parse().unwrap_or(0)) }
/// days since 1970-01-01 (proleptic Gregorian)
pub fn dnum(y: i64, m: i64, d: i64) -> i64 {
    let y2 = if m <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}
/// 0 = Monday .. 6 = Sunday
pub fn wday(n: i64) -> i64 { (n + 3).rem_euclid(7) }
fn mdays(y: i64, m: i64) -> i64 { dnum(if m == 12 { y + 1 } else { y }, if m == 12 { 1 } else { m + 1 }, 1) - dnum(y, m, 1) }
pub fn add_months(n: i64, k: i64, (y, m, d): (i64, i64, i64)) -> i64 {
    let _ = n;
    let t = y * 12 + (m - 1) + k;
    let (y2, m2) = (t.div_euclid(12), t.rem_euclid(12) + 1);
    dnum(y2, m2, d.min(mdays(y2, m2)))
}
fn easter(y: i64) -> i64 {
    let a = y % 19; let b = y / 100; let c = y % 100; let d = b / 4; let e = b % 4;
    let f = (b + 8) / 25; let g = (b - f + 1) / 3; let h = (19 * a + b - d - g + 15) % 30;
    let i = c / 4; let k = c % 4; let l = (32 + 2 * e + 2 * i - h - k) % 7; let m = (a + 11 * h + 22 * l) / 451;
    let month = (h + l - 7 * m + 114) / 31; let day = (h + l - 7 * m + 114) % 31 + 1;
    dnum(y, month, day)
}
fn observed(n: i64) -> i64 { match wday(n) { 5 => n - 1, 6 => n + 1, _ => n } }
fn nth_wd(y: i64, m: i64, wd: i64, k: i64) -> i64 { let f = dnum(y, m, 1); f + (wd - wday(f)).rem_euclid(7) + 7 * (k - 1) }
fn last_wd(y: i64, m: i64, wd: i64) -> i64 { let l = dnum(y, m, mdays(y, m)); l - (wday(l) - wd).rem_euclid(7) }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hol { Easter, Memorial, July4, Labor, Thanksgiving, Christmas, NewYear }
/// Observed US holiday dates (day numbers) of year y. New Year = Jan 1 of y+1 (the holiday that ends year y).
pub fn holidays(y: i64) -> Vec<(Hol, i64)> {
    vec![
        (Hol::Easter, easter(y) - 2),
        (Hol::Memorial, if y >= 1971 { last_wd(y, 5, 0) } else { observed(dnum(y, 5, 30)) }),
        (Hol::July4, observed(dnum(y, 7, 4))),
        (Hol::Labor, nth_wd(y, 9, 0, 1)),
        (Hol::Thanksgiving, nth_wd(y, 11, 3, 4)),
        (Hol::Christmas, observed(dnum(y, 12, 25))),
        (Hol::NewYear, dnum(y + 1, 1, 1)),
    ]
}

fn tr(dir: f64, i: usize, px: f64, kind: &'static str, sig: usize) -> Trade {
    Trade { dir, legs: vec![Leg { i, px, w: 1.0 }], exit_i: i, exit_px: px, reason: String::new(), entry_kind: kind, signal_i: sig, open: false, exits: vec![] }
}
fn close_at(mut t: Trade, i: usize, px: f64, why: String) -> Trade { t.exit_i = i; t.exit_px = px; t.signal_i = i; t.reason = why; t }

/// Hold-N-months simulator over a boolean signal series (signal evaluated on the close).
fn hold_months(x: &Ctx, from: usize, to: usize, sig: &[bool], months: i64, why: &str) -> Vec<Trade> {
    let dn: Vec<i64> = x.r.iter().map(|r| { let (y, m, d) = ymd(&r.date); dnum(y, m, d) }).collect();
    let mut out = vec![];
    let mut cur: Option<(Trade, i64)> = None;
    for i in from..=to {
        if let Some((t, end)) = cur.take() {
            if dn[i] >= end { out.push(close_at(t, i, x.c[i], format!("held {months} months"))); }
            else { cur = Some((t, end)); continue; }
        }
        if sig[i] && cur.is_none() {
            let end = add_months(dn[i], months, ymd(&x.r[i].date));
            let mut t = tr(1.0, i, x.c[i], "close", i); t.reason = why.into();
            cur = Some((t, end));
        }
    }
    if let Some((mut t, _)) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
    out
}

/// Zweig's Prime Rate Indicator: 1 = long (after a buy signal), 0 = flat (before the first signal / after a sell signal).
/// Runs of same-direction changes; `peak` = the rate before the run began. State starts at the first held print.
pub fn prime_mode(px: &[f64], level: f64, full: f64) -> Vec<i8> {
    let (mut out, mut mode, mut last) = (vec![0i8; px.len()], 0i8, f64::NAN);
    let (mut dir, mut n_run, mut base) = (0i8, 0u32, f64::NAN);
    for (i, &v) in px.iter().enumerate() {
        if v.is_finite() {
            if last.is_finite() && v != last {
                let d = if v < last { -1i8 } else { 1 };
                if d != dir { dir = d; n_run = 0; base = last; }
                n_run += 1;
                let big = (v - last).abs() >= full - 1e-9;
                if d < 0 { if (base < level && n_run == 1) || (base >= level && (n_run == 2 || big)) { mode = 1; } }
                else if (base >= level && n_run == 1) || (base < level && (n_run == 2 || big)) { mode = 0; }
            }
            last = v;
        }
        out[i] = mode;
    }
    out
}

/// Installment Debt Indicator (pp.64-65): long from a fall below 9% until a rise to 9% or more; flat before the first crossing.
fn debt_mode(v: &[f64]) -> Vec<i8> {
    let (mut mode, mut last) = (0i8, f64::NAN);
    v.iter().map(|&y| {
        if y.is_finite() {
            if last >= 9. && y < 9. { mode = 1 } else if last < 9. && y >= 9. { mode = 0 }
            last = y;
        }
        mode
    }).collect()
}

/// R4 #930: the prime and debt states of the two monetary cards are built from the whole held files, so a price history that starts
/// inside a buy state already knows it (a standing position, not a new signal). Keyed by release date, like the files.
pub fn bou_states(out: &mut std::collections::BTreeMap<(String, String), std::collections::BTreeMap<String, f64>>) {
    let states: [(&str, &str, fn(&[f64]) -> Vec<i8>); 2] = [("BOU_PRIME", "BOU_PRIME_MODE", |v| prime_mode(v, 8.0, 1.0)), ("BOU_INSTDEBT", "BOU_INSTDEBT_MODE", debt_mode)];
    for (src, name, f) in states {
        let Some(raw) = out.get(&("*".to_string(), src.to_string())) else { continue };
        let m = raw.keys().cloned().zip(f(&raw.values().copied().collect::<Vec<_>>()).into_iter().map(f64::from)).collect();
        crate::release::mark(name);
        out.insert(("*".to_string(), name.to_string()), m);
    }
}

/// R4 #933: the Super Model's Value Line 4% state runs on the weeks of the whole $VLIC file from its own start; a bar sees a
/// week's state from that week's last file date (-1 before the first 4% move).
fn value_line_4pct(file: &std::collections::BTreeMap<String, f64>, dates: &[&str]) -> Vec<i8> {
    let (days, v): (Vec<&str>, Vec<f64>) = file.iter().map(|(d, v)| (d.as_str(), *v)).unzip();
    let week = |i: usize| (civil(days[i]) + 3).div_euclid(7);
    let ends: Vec<usize> = (0..v.len()).filter(|&i| i + 1 == v.len() || week(i + 1) != week(i)).collect();
    let states = four_percent_state(&v, &ends);
    dates.iter().map(|d| { let k = ends.partition_point(|&i| days[i] <= *d); if k == 0 { -1 } else { states[ends[k - 1]] } }).collect()
}

/// R4 #930: the whole held DPRIME file (set by the server), because mzwws_prime_rate has user settings and so cannot use a ready state column.
pub static DPRIME_FULL: std::sync::OnceLock<std::collections::BTreeMap<String, f64>> = std::sync::OnceLock::new();
/// A state outlives the last release of its file.
fn hold(v: &[f64]) -> Vec<i8> { let mut m = 0i8; v.iter().map(|&y| { if y.is_finite() { m = y as i8 } m }).collect() }
/// Prime states from the whole file, put on the bar dates the way the DPRIME column itself is.
fn prime_from_history(history: &std::collections::BTreeMap<String, f64>, dates: &[&str], level: f64, full: f64) -> Vec<i8> {
    let states = prime_mode(&history.values().copied().collect::<Vec<_>>(), level, full);
    let m = history.keys().cloned().zip(states.into_iter().map(f64::from)).collect();
    hold(&crate::release::column("DPRIME", dates.iter().copied(), &m))
}

const MONETARY_NOTE: &str = "The prime and installment parts follow their own live cards and their choices. Rate and reserve changes: sourced list to December 2026. No signal before 1954 (reserve list starts there; the prime series starts August 1955). Installment debt is today's revised figure (hindsight). Fills at the next open.";

/// Fed changes as `date,tool,direction` (R = discount rate, S = reserve requirements; 1 = up, -1 = down). Date = announcement: for R the day the
/// Board approved or announced the move (Annual Reports, Bulletin, releases; 1955-09-09 is New York's effective day, no approval date found; a round the Banks made on different days takes New York's effective day; 1977-08-31, 1980-05-30 and 1982-12-15 are one day after FRED's New York series, but the Annual Report prints New York effective on those days), for S the Bulletin or book
/// date where one was found, else effective date. Source per R row: lane K6 file K6-815-dates.tsv (R4 #827); two moves it found missing are
/// added (1948-01-09, 1973-05-10).
/// Sources. Discount rate: FRED DISCOUNT (to 2002) and DPCREDIT (from 2003), from BOU_DISCOUNT.csv (data-1224/SOURCES.tsv, lane K7).
/// Federal funds target from 6 July 1995 (table 5; table 20 rules out the 1994 moves, R4 #811): federalreserve.gov open-market pages, NY Fed target fields as second source from July 2000.
/// A discount and a funds move in the same direction within seven days are one R entry.
/// Reserve requirements: Federal Reserve Bulletin June 1993 Table A.1; Banking and Monetary Statistics section 10; H.3 footnotes; 2020-03-15 press release.
/// Reserve announcement dates and source (FRB = Federal Reserve Bulletin issue on FRASER, month/year):
/// 1958-02-19 S FRB 02/1958; 1958-03-18 S FRB 03/1958; 1960-08-08 S FRB 08/1960; 1960-10-26 S FRB 11/1960
/// 1962-10-18 S FRB 11/1962; 1966-06-27 S FRB 07/1966; 1966-08-17 S FRB 08/1966; 1967-02-28 S FRB 03/1967
/// 1967-12-27 S FRB 01/1968; 1969-04-03 S FRB 08/1969; 1970-08-17 S FRB 08/1970; 1970-11-30 S FRB 02/1971
/// 1972-06-21 S FRB 07/1972; 1973-05-16 S FRB 06/1973; 1973-06-29 S FRB 07/1973; 1973-09-07 S FRB 09/1973
/// 1973-12-07 S FRB 12/1973; 1974-09-04 S FRB 09/1974; 1974-11-13 S FRB 02/1975; 1975-01-20 S FRB 01/1975
/// 1975-04-09 S FRB 06/1975; 1975-10-15 S FRB 12/1975; 1975-12-24 S FRB 01/1976; 1976-12-17 S FRB 01/1977
/// 1978-11-01 S FRB 12/1978; 1979-10-06 S FRB 04/1980; 1980-03-14 S FRB 04/1980; 1980-05-22 S book p70
/// 1980-07-03 S FRB 07/1980; 1990-12-04 S FRB 02/1991; 1992-02-18 S FRB 04/1992; 2020-03-15 S Board press release 2020-03-15
/// Discount-rate surcharge 1980-81 (R4 #822), all eight moves; R = surcharge alone or with the basic rate: 1980-03-14 up, 05-06 down, 11-14 up,
/// 12-04 up, 1981-05-04 up, 09-21 down, 10-09 down, 11-16 down (effective dates here; the rows carry the announcement).
const FED_EVENTS: &str = "
1948-01-09,R,1 1948-08-12,R,1 1950-08-18,R,1 1953-01-15,R,1 1954-02-04,R,-1 1954-04-16,R,-1 1954-06-16,S,-1 1955-04-15,R,1
1955-08-05,R,1 1955-09-09,R,1 1955-11-17,R,1 1956-04-12,R,1 1956-08-23,R,1 1957-08-23,R,1 1957-11-14,R,-1 1958-01-24,R,-1
1958-02-19,S,-1 1958-03-06,R,-1 1958-03-18,S,-1 1958-04-17,S,-1 1958-04-17,R,-1 1958-09-12,R,1 1958-11-07,R,1 1959-03-05,R,1
1959-05-28,R,1 1959-09-10,R,1 1960-06-10,R,-1 1960-08-08,S,-1 1960-08-11,R,-1 1960-10-26,S,-1 1962-10-18,S,-1 1963-07-16,R,1
1964-11-23,R,1 1965-12-05,R,1 1966-06-27,S,1 1966-08-17,S,1 1967-02-28,S,-1 1967-04-06,R,-1 1967-11-19,R,1 1967-12-27,S,1
1968-03-22,R,1 1968-04-18,R,1 1968-08-30,R,-1 1968-12-17,R,1 1969-04-03,S,1 1969-04-03,R,1 1969-10-16,S,1 1970-08-17,S,-1
1970-11-13,R,-1 1970-11-30,S,1 1970-12-04,R,-1 1971-01-07,R,-1 1971-01-22,R,-1 1971-02-19,R,-1 1971-07-15,R,1 1971-11-19,R,-1
1971-12-17,R,-1 1972-06-21,S,-1 1973-01-12,R,1 1973-02-23,R,1 1973-05-04,R,1 1973-05-10,R,1 1973-05-16,S,1 1973-06-08,R,1
1973-06-29,S,1 1973-06-29,R,1 1973-08-13,R,1 1973-09-07,S,1 1973-12-07,S,-1 1974-04-24,R,1 1974-09-04,S,-1 1974-11-13,S,-1
1974-12-06,R,-1 1975-01-10,R,-1 1975-01-20,S,-1 1975-02-04,R,-1 1975-03-07,R,-1 1975-04-09,S,-1 1975-05-15,R,-1 1975-10-15,S,-1
1975-12-24,S,-1 1976-01-16,R,-1 1976-11-19,R,-1 1976-12-17,S,-1 1977-08-31,R,1 1977-10-25,R,1 1978-01-06,R,1 1978-05-10,R,1
1978-06-30,R,1 1978-08-18,R,1 1978-09-22,R,1 1978-10-13,R,1 1978-11-01,S,1 1978-11-01,R,1 1979-07-19,R,1 1979-08-16,R,1
1979-09-18,R,1 1979-10-06,S,1 1979-10-06,R,1 1980-02-15,R,1 1980-03-14,S,1 1980-03-14,R,1 1980-05-09,R,-1 1980-05-22,S,-1
1980-05-30,R,-1 1980-06-12,R,-1 1980-07-03,S,-1 1980-07-25,R,-1 1980-09-25,R,1 1980-11-14,R,1 1980-12-04,R,1 1981-05-04,R,1
1981-09-21,R,-1 1981-10-09,R,-1 1981-10-30,R,-1 1981-11-18,R,-1 1981-12-03,R,-1 1982-07-19,R,-1 1982-07-30,R,-1 1982-08-13,R,-1
1982-08-26,R,-1 1982-10-08,R,-1 1982-11-19,R,-1 1982-12-15,R,-1 1984-04-06,R,1 1984-11-21,R,-1 1984-12-21,R,-1 1985-05-17,R,-1
1986-03-07,R,-1 1986-04-18,R,-1 1986-07-10,R,-1 1986-08-20,R,-1 1987-09-04,R,1 1988-08-09,R,1 1989-02-24,R,1 1990-12-04,S,-1
1990-12-18,R,-1 1991-02-01,R,-1 1991-04-30,R,-1 1991-09-13,R,-1 1991-11-06,R,-1 1991-12-20,R,-1 1992-02-18,S,-1 1992-07-02,R,-1
1994-05-17,R,1 1994-08-16,R,1 1994-11-15,R,1 1995-02-01,R,1 1995-07-06,R,-1 1995-12-19,R,-1 1996-01-31,R,-1 1997-03-25,R,1
1998-09-29,R,-1 1998-10-15,R,-1 1998-11-17,R,-1 1999-06-30,R,1 1999-08-24,R,1 1999-11-16,R,1 2000-02-02,R,1 2000-03-21,R,1
2000-05-16,R,1 2001-01-03,R,-1 2001-01-31,R,-1 2001-03-20,R,-1 2001-04-18,R,-1 2001-05-15,R,-1 2001-06-27,R,-1 2001-08-21,R,-1
2001-09-17,R,-1 2001-10-02,R,-1 2001-11-06,R,-1 2001-12-11,R,-1 2002-11-06,R,-1 2003-06-25,R,-1 2004-06-30,R,1 2004-08-10,R,1
2004-09-21,R,1 2004-11-10,R,1 2004-12-14,R,1 2005-02-02,R,1 2005-03-22,R,1 2005-05-03,R,1 2005-06-30,R,1 2005-08-09,R,1
2005-09-20,R,1 2005-11-01,R,1 2005-12-13,R,1 2006-01-31,R,1 2006-03-28,R,1 2006-05-10,R,1 2006-06-29,R,1 2007-08-17,R,-1
2007-09-18,R,-1 2007-10-31,R,-1 2007-12-11,R,-1 2008-01-22,R,-1 2008-01-30,R,-1 2008-03-16,R,-1 2008-04-30,R,-1 2008-10-08,R,-1
2008-10-29,R,-1 2008-12-16,R,-1 2010-02-18,R,1 2015-12-16,R,1 2016-12-14,R,1 2017-03-15,R,1 2017-06-14,R,1 2017-12-13,R,1
2018-03-21,R,1 2018-06-13,R,1 2018-09-26,R,1 2018-12-19,R,1 2019-07-31,R,-1 2019-09-18,R,-1 2019-10-30,R,-1 2020-03-03,R,-1
2020-03-15,S,-1 2020-03-15,R,-1 2022-03-16,R,1 2022-05-04,R,1 2022-06-15,R,1 2022-07-27,R,1 2022-09-21,R,1 2022-11-02,R,1
2022-12-14,R,1 2023-02-01,R,1 2023-03-22,R,1 2023-05-03,R,1 2023-07-26,R,1 2024-09-18,R,-1 2024-11-07,R,-1 2024-12-18,R,-1
2025-09-17,R,-1 2025-10-29,R,-1 2025-12-10,R,-1 2026-09-16,R,1 2026-12-09,R,1
";
fn civil(d: &str) -> i64 { let (y, m, dd) = ymd(d); dnum(y, m, dd) }
/// the same day-of-month `n` months later (29-31 read as the 28th), as a day number
fn months_later(d: &str, n: i64) -> i64 {
    let (y, m, dd) = ymd(d);
    let t = y * 12 + m - 1 + n;
    dnum(t.div_euclid(12), t.rem_euclid(12) + 1, dd.min(28))
}

/// pp.176-179: a 2-to-1 ten-day A/D day and a Fed Indicator rise from <= 0 to >= +3, within three months of each other; long for 18 months from the latest signal.
fn double_barrel(ad: &[bool], fed: &[i32], dates: &[&str]) -> Vec<i8> {
    let (mut armed, mut last_ad, mut last_cross, mut end) = (false, None, None, i64::MIN);
    dates.iter().enumerate().map(|(i, &day)| {
        let mut cross = false;
        if fed[i] <= 0 { armed = true; } else if fed[i] >= 3 && armed { cross = true; armed = false; }
        if ad[i] { last_ad = Some(day); }
        if cross { last_cross = Some(day); }
        let now = civil(day);
        let near = |t: Option<&str>| t.is_some_and(|t| now <= months_later(t, 3));
        if (ad[i] && near(last_cross)) || (cross && near(last_ad)) { end = months_later(day, 18); }
        (now < end) as i8
    }).collect()
}

/// Fed Indicator points (pp.52-54) on each bar date. A change counts from the first bar after its date.
pub fn fed_points(events: &str, dates: &[&str]) -> Vec<i32> {
    let ev: Vec<(&str, usize, i32)> = events.split_whitespace().filter_map(|l| {
        let mut f = l.split(',');
        Some((f.next()?, (f.next()? == "S") as usize, f.next()?.parse().ok()?))
    }).collect();
    // per tool: live points (expiry day, +1/-1), and the last change (date, direction)
    let mut live: [Vec<(i64, i32)>; 2] = [vec![], vec![]];
    let mut last: [Option<(&str, i32)>; 2] = [None, None];
    let mut k = 0;
    dates.iter().map(|&day| {
        while k < ev.len() && ev[k].0 < day {
            let (t, tool, s) = ev[k];
            let at = civil(t);
            let initial = s < 0 && last[tool].map_or(true, |(d, ds)| ds > 0 || at >= months_later(d, 24));
            live[tool].retain(|&(end, p)| end > at && (p < 0) == (s > 0));
            if s > 0 { live[tool].push((months_later(t, 6), -1)); }
            else {
                live[tool].push((months_later(t, 6), 1));
                if initial { live[tool].push((months_later(t, 12), 1)); }
            }
            last[tool] = Some((t, s));
            k += 1;
        }
        let now = civil(day);
        live.iter().flatten().filter(|&&(end, _)| end > now).map(|&(_, p)| p).sum()
    }).collect()
}

/// Four Percent Model (p.93) on weekly closes: 1 = buy, 0 = sell, -1 = no 4% move yet. A week's close is its last
/// finite value, known at the week's last bar; unchanged between week ends.
fn four_percent_state(v: &[f64], week_ends: &[usize]) -> Vec<i8> {
    let mut out = vec![-1i8; v.len()];
    let (mut state, mut lo, mut hi) = (-1i8, f64::INFINITY, f64::NEG_INFINITY);
    let mut start = 0;
    for &i in week_ends {
        out[start..i].fill(state);
        if let Some(&c) = v[start..=i].iter().rev().find(|c| c.is_finite()) {
            if state != 1 && c >= lo * 1.04 { state = 1; hi = c; }
            else if state != 0 && c <= hi * 0.96 { state = 0; lo = c; }
            else { lo = lo.min(c); hi = hi.max(c); }
        }
        out[i] = state;
        start = i + 1;
    }
    out[start..].fill(state);
    out
}

/// Long from `buy` points until `sell` points or less.
fn point_mode(points: &[i32], dates: &[&str], buy: i32, sell: i32) -> Vec<i8> {
    let mut mode = 0i8;
    points.iter().zip(dates).map(|(&m, &d)| {
        if d >= "1954-01-01" { if m >= buy { mode = 1 } else if m <= sell { mode = 0 } }
        mode
    }).collect()
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(0.0, |d| d.def));
    let n = x.c.len();
    if n == 0 || to >= n || from > to { return Some(vec![]); }
    if id == "mzwws_prime_rate" {
        let Some(px) = x.extra.get("DPRIME") else { return Some(vec![]) };
        let dates: Vec<&str> = x.r.iter().map(|r| r.date.as_str()).collect();
        let mut tgt = match DPRIME_FULL.get() {
            Some(h) => prime_from_history(h, &dates, g("level"), g("full")),
            None => prime_mode(px, g("level"), g("full")), // tests without the server
        };
        let f = g("fill").round() as i32;
        if f == 0 { tgt = std::iter::once(tgt[0]).chain(tgt.iter().cloned()).take(n).collect(); } // R4 #372: usable from the close of t+1
        return Some(crate::books::rbtie::target_trades(x, &tgt, from.max(1), to, f < 2, "prime-rate sell signal")); // R4 #930: long on bar 1 = standing
    }
    if id == "mzwws_monetary_model" || id == "mzwws_super_model" {
        let (Some(px), Some(debt)) = (x.series("BOU_PRIME_MODE"), x.series("BOU_INSTDEBT_MODE")) else { return Some(vec![]) };
        let dates: Vec<&str> = x.r.iter().map(|r| r.date.as_str()).collect();
        let (prime, debt) = (hold(px), hold(debt));
        let sup = id == "mzwws_super_model";
        let four = if sup {
            let Some(vl) = x.series("VALUE_LINE_GEOM") else { return Some(vec![]) };
            match crate::books::full_series("VALUE_LINE_GEOM") {
                Some(file) => value_line_4pct(file, &dates),
                None => four_percent_state(vl, &crate::books::mbsot::week_ends(x)), // tests without the server
            }
        } else { vec![0; n] };
        let points: Vec<i32> = fed_points(FED_EVENTS, &dates).iter().enumerate().map(|(i, &f)| {
            let fed = if f >= 2 { 4 } else if f >= 0 { 2 } else if f >= -2 { 1 } else { 0 };
            // BOU_PRIME is keyed by ReleaseDate, the day after the change (R4 #372)
            if four[i] < 0 { return 4; } // no 4% state yet: neither buy nor sell
            fed + 2 * prime[i] as i32 + 2 * debt[i] as i32 + 2 * four[i] as i32
        }).collect();
        let tgt = point_mode(&points, &dates, 6, if sup { 3 } else { 2 });
        // R4 #930: a model already long on the first bar held is a standing position, not a new signal
        return Some(crate::books::rbtie::target_trades(x, &tgt, from.max(1), to, true, "model sell signal"));
    }
    if id == "mzwws_fed_indicator" {
        let dates: Vec<&str> = x.r.iter().map(|r| r.date.as_str()).collect();
        let tgt = point_mode(&fed_points(FED_EVENTS, &dates), &dates, 2, 1);
        return Some(crate::books::rbtie::target_trades(x, &tgt, from, to, true, "Fed Indicator below +2"));
    }
    if id == "mzwws_double_barreled" {
        let (Some(a), Some(d)) = (x.series(NYSE_AD[0]), x.series(NYSE_AD[1])) else { return Some(vec![]) };
        let dates: Vec<&str> = x.r.iter().map(|r| r.date.as_str()).collect();
        let ad: Vec<bool> = (0..n).map(|i| i >= 9 && a[i - 9..=i].iter().sum::<f64>() >= 2.0 * d[i - 9..=i].iter().sum::<f64>()).collect(); // NaN = no signal
        let tgt = double_barrel(&ad, &fed_points(FED_EVENTS, &dates), &dates);
        return Some(crate::books::rbtie::target_trades(x, &tgt, from, to, true, "18 months since the last double-barreled signal"));
    }
    if id == "mzwws_installment_debt" {
        let Some(v) = x.series("BOU_INSTDEBT_MODE") else { return Some(vec![]) };
        return Some(crate::books::rbtie::target_trades(x, &hold(v), from.max(1), to, true, "installment debt growth back to 9%"));
    }
    let out = match id {
        "mzwws_ad_2to1" | "mzwws_ad_2to1_nse" => {
            let s = if id.ends_with("_nse") { NSE_AD } else { NYSE_AD };
            let (Some(a), Some(d)) = (x.series(s[0]), x.series(s[1])) else { return Some(vec![]) };
            let days = (g("days") as usize).max(1);
            let thr = g("ratio");
            let ratio: Vec<f64> = (0..n).map(|i| {
                if i + 1 < days { return f64::NAN; }
                let (sa, sd) = (a[i + 1 - days..=i].iter().sum::<f64>(), d[i + 1 - days..=i].iter().sum::<f64>());
                if sd > 0.0 { sa / sd } else { f64::NAN } // NaN when any day is missing
            }).collect();
            // signal = the ratio arrives at >= threshold (was below, or unknown, the day before)
            let sig: Vec<bool> = (0..n).map(|i| ratio[i] >= thr && !(i > 0 && ratio[i - 1] >= thr)).collect();
            hold_months(x, from, to, &sig, g("hold_months") as i64, &format!("{days}-day A/D ratio >= {thr}"))
        }
        "mzwws_double_91" | "mzwws_double_91_nse" => {
            let s = if id.ends_with("_nse") { NSE_UV } else { NYSE_UV };
            let Some((past, uv)) = super::history(x, &[s[0], s[1]]) else { return Some(vec![]) }; // R4 #933: a first 9-to-1 day before bar 0 counts
            let (u, dv) = (&uv[0], &uv[1]);
            let thr = g("ratio");
            let w = g("window_months") as i64;
            let dates: Vec<&str> = super::full_series(s[0]).map_or(vec![], |m| m.keys().take(past).map(String::as_str).collect());
            let dates: Vec<&str> = dates.into_iter().chain(x.r.iter().map(|r| r.date.as_str())).collect();
            let dn: Vec<i64> = dates.iter().map(|d| { let (y, m, d) = ymd(d); dnum(y, m, d) }).collect();
            let nine: Vec<bool> = (0..past + n).map(|i| u[i].is_finite() && dv[i].is_finite() && dv[i] > 0.0 && u[i] / dv[i] >= thr).collect();
            let mut last: Option<usize> = None;
            let mut sig = vec![false; past + n];
            for i in 0..past + n {
                if nine[i] {
                    if let Some(j) = last { if add_months(dn[j], w, ymd(dates[j])) >= dn[i] { sig[i] = true; } }
                    last = Some(i);
                }
            }
            hold_months(x, from, to, &sig[past..], g("hold_months") as i64, "double 9-to-1 up-volume days")
        }
        "mzwws_preholiday" | "mzwws_holiday_optimal" => holiday(id, x, from, to, g("include_post") >= 0.5, g("thanks_min") / 100.0, if id == "mzwws_preholiday" { g("entry_back") as usize } else { 1 }),
        "mzwws_summer" => {
            let mut out = vec![];
            let mut cur: Option<(Trade, i64)> = None;
            for i in from..=to {
                let (y, m, _) = ymd(&x.r[i].date);
                let dni = { let (y, m, d) = ymd(&x.r[i].date); dnum(y, m, d) };
                if let Some((t, lab)) = cur.take() {
                    if dni > lab { out.push(close_at(t, i, x.o[i], "open of the first session after Labor Day".into())); }
                    else { cur = Some((t, lab)); continue; }
                }
                let last_may = m == 5 && (i + 1 >= n || ymd(&x.r[i + 1].date).1 != 5);
                if last_may && i < n - 1 { let mut t = tr(1.0, i, x.c[i], "close", i); t.reason = "last trading day of May".into(); cur = Some((t, nth_wd(y, 9, 0, 1))); }
            }
            if let Some((mut t, _)) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
            out
        }
        _ => return None,
    };
    Some(out.into_iter().filter(|t| t.legs[0].i >= from).collect())
}

/// Index of the last bar dated before day number `h` and the first bar dated after it.
fn around(dn: &[i64], h: i64) -> (Option<usize>, Option<usize>) {
    let k = dn.partition_point(|&d| d < h);
    let pre = if k > 0 { Some(k - 1) } else { None };
    let post_k = dn.partition_point(|&d| d <= h);
    (pre, if post_k < dn.len() { Some(post_k) } else { None })
}

fn holiday(id: &str, x: &Ctx, from: usize, to: usize, include_post: bool, thanks_min: f64, back: usize) -> Vec<Trade> {
    // the exchange calendar is known in advance: holiday neighbours come from the full bar list, trades are cut at `to`
    let n = x.r.len();
    let dn: Vec<i64> = x.r.iter().map(|r| { let (y, m, d) = ymd(&r.date); dnum(y, m, d) }).collect();
    let c = &x.c;
    let (y0, y1) = (ymd(&x.r[0].date).0 - 1, ymd(&x.r[n - 1].date).0);
    let mut out = vec![];
    let lg = |a: usize, b: usize, why: String| close_at(tr(1.0, a, c[a], "close", a), b, c[b], why);
    let sh = |a: usize, b: usize, why: String| close_at(tr(-1.0, a, c[a], "close", a), b, c[b], why);
    for y in y0..=y1 {
        for (hol, hd) in holidays(y) {
            let (Some(pre), Some(q)) = around(&dn, hd) else { continue };
            let back = if id == "mzwws_preholiday" { back } else { 1 };
            if pre < back || pre - back < from || pre - back > to { continue; }
            let name = format!("{hol:?}");
            if id == "mzwws_preholiday" {
                out.push(lg(pre - back, pre, format!("{name}: pre-holiday day")));
                if include_post && matches!(hol, Hol::Thanksgiving | Hol::Christmas) { out.push(lg(q - 1, q, format!("{name}: day after"))); }
                continue;
            }
            match hol {
                Hol::Christmas => {
                    out.push(lg(pre - 1, q, format!("{name}: pre-holiday day and the day after")));
                    if c[q] <= c[pre] && q + 1 < n { out.push(sh(q, q + 1, format!("{name}: day after flat/down -> short one day"))); }
                }
                Hol::Thanksgiving => {
                    out.push(lg(pre - 1, q, format!("{name}: Wednesday and Friday")));
                    if c[q] / c[pre - 1] - 1.0 < thanks_min && q + 1 < n { out.push(sh(q, q + 1, format!("{name}: Wed+Fri gain < {:.2}% -> short one day", thanks_min * 100.0))); }
                }
                _ => {
                    out.push(lg(pre - 1, pre, format!("{name}: pre-holiday day")));
                    if c[pre] <= c[pre - 1] { out.push(sh(pre, q, format!("{name}: pre-holiday flat/down -> short the day after"))); }
                }
            }
        }
    }
    // entries after `to` are dropped; a position still held at `to` is marked open there
    out.retain(|t| t.legs[0].i <= to && !(t.legs[0].i == to && t.exit_i > to));
    for t in out.iter_mut() { if t.exit_i > to { t.exit_i = to; t.exit_px = c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; } }
    out.sort_by_key(|t| (t.legs[0].i, t.exit_i));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn calendar_rules() {
        assert_eq!(wday(dnum(2024, 11, 28)), 3); // Thanksgiving 2024 is a Thursday
        assert_eq!(nth_wd(2024, 11, 3, 4), dnum(2024, 11, 28));
        assert_eq!(easter(2024), dnum(2024, 3, 31));
        assert_eq!(easter(1985), dnum(1985, 4, 7));
        assert_eq!(last_wd(2024, 5, 0), dnum(2024, 5, 27));
        assert_eq!(observed(dnum(2020, 7, 4)), dnum(2020, 7, 3)); // Saturday -> Friday
        assert_eq!(add_months(0, 3, (2001, 11, 30)), dnum(2002, 2, 28));
    }
}

// Instrument admission: Martin Zweig 2026-10-26 (lane B) block, moved from instrument_policy.rs on 31 Oct 2026 (lane ST).
// Admission only for the module REVIEWED lists (authors/zweig/laneb/SOURCE-CONTRACT.md); kept in one block to merge.
// Runs on actual indices, ETFs and stocks, US and India (index_etf_or_stock, nifty50 basket, declared application).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book=="mzwws" && crate::books::mzwws::reviewed(def.id),
    label: "Zweig measured these rules on his Zweig Unweighted Price Index (1952-1985 calendar, breadth signals since the 1960s), which the vault does not have; runs on indices, ETFs and stocks (US with NYSE breadth, India with NSE breadth and US holiday dates) are a declared application, one unit per trade.",
    basis: "Martin Zweig, Winning on Wall Street (updated ed. 1994), Ch 6 and 9",
};

#[cfg(test)]
mod z1_tests {
    use super::*;
    #[test]
    fn debt_mode_crossings() { // below 9 at the start is no signal; 9.0 sells; a gap keeps the state
        assert_eq!(debt_mode(&[5., 10., f64::NAN, 8.9, f64::NAN, 9.0, 9.1, 8.0]), vec![0, 0, 0, 1, 1, 0, 0, 1]);
    }
    #[test]
    fn bou_states_keep_what_happened_before_the_price_history() { // R4 #930
        let k = |n: &str| ("*".to_string(), n.to_string());
        let mut m = std::collections::BTreeMap::new();
        m.insert(k("BOU_INSTDEBT"), [("1970-01-01", 10.0), ("1971-01-01", 8.0), ("1980-01-01", 8.5)].iter().map(|(d, v)| (d.to_string(), *v)).collect());
        bou_states(&mut m);
        assert_eq!(crate::release::column("BOU_INSTDEBT_MODE", ["1980-01-02"].into_iter(), &m[&k("BOU_INSTDEBT_MODE")]), vec![1.0]);
    }
    #[test]
    fn monetary_model_already_long_on_the_first_bar_does_not_buy() { // R4 #930
        let r = super::super::sctraub::tests::bars(100);
        let mut x = Ctx::new(&r, &r, &[]);
        for k in ["BOU_PRIME_MODE", "BOU_INSTDEBT_MODE"] { x.extra.insert(k.into(), vec![1.; r.len()]); }
        assert!(run("mzwws_monetary_model", &x, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
    }
    #[test]
    fn value_line_state_is_known_before_the_price_history() { // R4 #933: $VLIC turned long before the bars begin
        let m = [("1982-08-06", 100.0), ("1982-08-12", 110.0), ("1982-08-13", 105.0), ("1982-12-31", 106.0)].iter().map(|(d, v)| (d.to_string(), *v)).collect();
        // a week counts from its last day (13 Aug), not from a day inside it
        assert_eq!(value_line_4pct(&m, &["1982-08-12", "1982-08-13", "1983-01-03"]), vec![-1, 1, 1]);
    }
    #[test]
    fn prime_states_count_the_cuts_before_the_price_history() { // R4 #930: the second cut of a run started earlier buys
        let h: std::collections::BTreeMap<String, f64> = [("1980-01-01", 10.0), ("1980-02-01", 12.0), ("1980-03-03", 11.5), ("1980-04-01", 11.0)].iter().map(|(d, v)| (d.to_string(), *v)).collect();
        assert_eq!(prime_from_history(&h, &["1980-04-01"], 8.0, 1.0), vec![1]);
    }
    #[test]
    fn double_barrel_needs_both_within_three_months() {
        let dates = ["1990-01-02", "1990-02-01", "1990-05-03", "1991-11-02"];
        assert_eq!(double_barrel(&[false, true, false, false], &[0, 3, 3, 3], &dates), vec![0, 1, 1, 0]); // 18 months from 1990-02-01
        assert_eq!(double_barrel(&[false, false, true, false], &[0, 3, 3, 3], &dates), vec![0, 0, 0, 0]); // A/D more than 3 months after the rise
        assert_eq!(double_barrel(&[false, true, false, false], &[2, 3, 3, 3], &dates), vec![0, 0, 0, 0]); // never at zero or less
    }

    #[test]
    fn fed_indicator_printed_examples() { // p.53-54: two hikes, then an initial cut followed by a second cut
        let hikes = "1990-01-01,R,1 1990-03-01,R,1";
        assert_eq!(fed_points(hikes, &["1990-01-02", "1990-03-02", "1990-07-02", "1990-09-02"]), [-1, -2, -1, 0]);
        let cuts = "1990-01-01,R,-1 1990-04-01,R,-1";
        assert_eq!(fed_points(cuts, &["1990-01-02", "1990-04-02", "1990-07-02", "1990-10-02", "1991-01-02"]), [2, 3, 2, 1, 0]);
    }
    #[test]
    fn prime_mode_runs() { // peak < 8: the first cut buys; peak >= 8: the second consecutive cut or a 1-point cut; hikes mirror
        let m = prime_mode(&[5., 6., 7., 6.5, 6.5, 7., 7.5, 9.0, 9.0, 8.5, 8.0, 7.0, 7.5, 8.0], 8.0, 1.0);
        assert_eq!(m, vec![0, 0, 0, 1, 1, 1, 0, 0, 0, 0, 1, 1, 1, 0]); // hike 7->7.5 (low 7.0, run of 1) keeps the buy; 8.0 is the second hike: sell
    }
    /// Lane Z1 reference feed: `Z1_DUMP=out Z1_TICKER=SPX Z1_CSV=us_data.csv Z1_DIR=extra_data/us [Z1_FILL=2] cargo test --release z1_dump -- --ignored`
    #[test]
    #[ignore]
    fn z1_dump() {
        let (Ok(out), Ok(tk), Ok(csv), Ok(dir)) = (std::env::var("Z1_DUMP"), std::env::var("Z1_TICKER"), std::env::var("Z1_CSV"), std::env::var("Z1_DIR")) else { return };
        let iso = |d: &str| format!("{}-{}-{}", &d[6..10], &d[3..5], &d[0..2]);
        let rows: Vec<crate::Row> = std::fs::read_to_string(csv).unwrap().lines().skip(1).filter_map(|l| { let f: Vec<&str> = l.split(',').collect();
            if f[0] != tk { return None; }
            Some(crate::Row { ticker: tk.clone(), date: iso(f[1]), open: f[2].parse().ok()?, high: f[3].parse().ok()?, low: f[4].parse().ok()?, close: f[5].parse().ok()?, volume: None }) }).collect();
        let m: std::collections::BTreeMap<String, f64> = std::fs::read_to_string(format!("{dir}/DPRIME.csv")).unwrap().lines().skip(1).filter_map(|l| { let f: Vec<&str> = l.split(',').collect(); Some((f[0].to_string(), f[1].parse().ok()?)) }).collect();
        let mut x = Ctx::new(&rows, &rows, &[]);
        x.extra.insert("DPRIME".into(), rows.iter().map(|r| m.get(&r.date).copied().unwrap_or(f64::NAN)).collect());
        let mut p = Params::new();
        if let Ok(v) = std::env::var("Z1_FILL") { p.insert("fill".into(), v.parse().unwrap()); }
        let t = run("mzwws_prime_rate", &x, 0, rows.len() - 1, &p).unwrap();
        let mut o = String::new();
        for z in &t { o += &format!("{}\t{}\t{}\t{}\t{}\n", rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.open); }
        std::fs::write(out, o).unwrap();
    }
}
