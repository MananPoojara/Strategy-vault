//! George A. Fontanills (with Tom Gentile) - four works with complete daily rules. Book ids:
//!   `fgitc`  The Index Trading Course (Wiley 2006; printed page = pdf page - 21): Volex bands (stop and reverse), 20-day
//!            ROC / ROC-average with ADX filter, QQQQ rising-volume system, 10/20 EMA crossover with two-close exit.
//!   `fgitsm` Interactive Technical Trading Seminar manual (Optionetics; chapter-page cites): Reverse VolEx, volume spike.
//!   `fgsmc`  The Stock Market Course (Wiley 2001): 50/200-day moving-average crossover.
//!   `fgtofd` Trading Options For Dummies (Wiley 2008): 20/50-day EMA crossover (XLF example).
//! Reading: claude-continuation-20261020/authors/fontanills/agents/. Seasonal rules repeat kpss / hsta; rotation, VIX,
//! expiration and option rules need data we do not hold (authors/fontanills/fontanills-REPORT.md).
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use crate::books::mpts::sma;

pub const REVIEWED: &[&str] = &["fgitc_volex", "fgitc_rocadx", "fgitc_trin21", "fgitc_qqqvol", "fgitc_ema1020", "fgitsm_revvolex", "fgitsm_volspike", "fgsmc_ma50_200", "fgsmc_trin_extreme", "fgsmc_seven_down", "fgsmc_capitulation", "fgsmc_accumulation", "fgsmc_obv_range", "fgsmc_rsi_extreme", "fgsmc_dca", "fgsmc_util_yield", "fgsmc_mom60", "fgsmc_day30", "fgsmc_stoch_pullback", "fgsmc_nasdaq_share", "fgtofd_ema20_50", "fgsmc_vix" /* lane K75, R4 #279 (3) */, "fgtofd_roc34", "fgtofd_putvol", "fgtofd_butterfly" /* lane K4, R4 #1056 */, "fgsmc_max_pain" /* lane K4, R4 #1192, #1220 */, "fgsmc_short_option", "fgsmc_covered_put", "fgsmc_iv_hv", "fgsmc_premium_ratio" /* lane K4, R4 #1192 */];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

macro_rules! note { ($s:expr) => { concat!($s, " [Declared conventions, not from the book] A run starts flat; history before the window builds the indicators; an open trade is marked at the window's last close; one unit, no commissions. Index, ETF and stock runs (US and India) are a declared application where the book used another market; cash-index shorts are hypothetical.") }; }

pub fn catalogue() -> Vec<StrategyDef> {
    use Status::*;
    let live = |id, name, group, book, dir, vol, rules, notes| StrategyDef { id, name, group, session: 0, dir, status: Live, needs_volume: vol,
        needs_vix: false, needs_series: &[], book, rules, notes, claim: None };
    let held = |id, name, group, book, st, rules| StrategyDef { id, name, group, session: 0, dir: "Long", status: st, needs_volume: false,
        needs_vix: false, needs_series: &[], book, rules, notes: "Held after the 2026-10-24 reading (authors/fontanills/agents).", claim: None };
    vec![
        live("fgitc_volex", "Volex bands: buy a break above the upper band, sell short below the lower, stop and reverse", "Ch.9 · Volex (p.162-169)", "fgitc", "Long/Short", false,
            &["F|\"Upper band value = Current day high + (ATR x ATR multiple); Lower band value = Current day low - (ATR x ATR multiple)\" (p.165); \"Volex indicator settings of nine days with an ATR multiple of 1.3\" (p.166); ATR = \"the sum of 14 TR values divided by 14\" style simple average (p.164)",
              "E|\"A break to the upside initiates a long position ... A break of the lower band initiates a short sale\" (p.166)",
              "X|\"In the traditional Volex system, trades are exited either long or short when the Volex System triggers another signal in the opposite direction\" (p.167)"],
            note!("Today's bands are built from yesterday's high, low and 9-day average true range (a band from today's own high can never be broken today); a break fills at the band, or at the open if the day opens beyond it. A day that breaks both bands is skipped. The book takes signals from the S&P 500 index and trades SPY; here signal and trade are the same instrument. Gentile's point-and-figure exit (p.168) is not run: the page gives two different exit rules and no box size.")),
        live("fgitc_rocadx", "20-day ROC crossing its 5-day average with ADX above 18, long only", "Ch.9 · Momentum (p.171-176, Table 9.3)", "fgitc", "Long", false,
            &["F|\"The ROC is calculated by dividing the latest price by the price from n periods ago\" (p.385)",
              "E|\"Buy when 20-day ROC crosses up above the 5-day SMA on the ROC. ADX must be above 18\" (Table 9.3, p.172)",
              "X|\"Sell when 20-day ROC crosses down below the 5-day SMA on the ROC. No ADX requirement\" (Table 9.3, p.172)"],
            note!("The base rule of Table 9.3. ADX length is not given: Wilder's 14-day ADX [declared]. Signals and fills at the close [book silent]. Equal ROC and average is no cross. The book tested S&P 100 stocks 1980-1998 with $50,000 accounts; the Table 9.7 and SPY versions (13/20, rising ADX, 13-15% stops) are not run.")),
        StrategyDef { needs_series: &["TRIN"], ..live("fgitc_trin21", "21-day average of TRIN: buy above 1.25, sell below 1.00", "Ch.11 · Sector trading (pdf 213)", "fgitc", "Long/Short", false,
            &["E|21-day moving average of TRIN below 1.00 = overbought (sell), above 1.25 = oversold (buy) (pdf 213)",
              "X|No exit is stated: the position is held until the opposite signal"],
            note!("NYSE TRIN is held only from 1965-03-01 to 2020-02-10; no signal after that date or in a 21-day window with a missing day. Orders fill at the next open [book silent]. [Unstated choices, honest count 2] (1) exit; (2) fill.")) },
        live("fgitc_qqqvol", "QQQQ volume system: buy an up close on two days of rising volume, exit at +3.5% or a rise on falling volume", "Ch.10 · Volume (p.187-188)", "fgitc", "Long", true,
            &["E|\"enter the QQQQ when it has moved higher in price and volume has been rising for two consecutive days - in other words, the volume is greater than yesterday, and yesterday's volume is higher than the day before. In addition, the close of the current day is greater than the close of the day before\" (p.187)",
              "X|\"We exit the trade when either (1) the QQQQ has moved 3.5 percent higher or (2) the QQQQ rises on falling volume. If the QQQQ moves higher but volume has declined for two consecutive days, the position is closed\" (p.187)"],
            note!("Entry at the signal close. From the next day a sell limit 3.5% above the entry fills when the high reaches it (at the open if the day opens above it); otherwise the trade closes at the close of a day that rises on two days of falling volume. No stop ('losses are allowed to run', p.187). One trade at a time; no entry on an exit day. Needs actual volume. Book: QQQQ, 119 trades, 64.7% winners (not claimed here).")),
        live("fgitc_ema1020", "10/20-day EMA crossover: buy next open, exit next open after two closes below the 10-day or a cross down, 15% stop", "Ch.14 · ETF trading (p.321-323)", "fgitc", "Long", false,
            &["E|\"When the 10-day exponential moving average (EMA) crosses up above the 20-day EMA, the trader buys the underlying ETF at the open on the next trading day\" (p.321)",
              "X|\"When the ETF price closes below the 10-day EMA for two consecutive days or the 10-day EMA crosses down below the 20-day EMA, the trader exits the position at the open on the following day\" (p.321)",
              "X|GTC stop 15% below the entry price: \"$30.60 [$36 - ($36 x 0.15)]\" (p.322)"],
            note!("Standard exponential averages, 2/(n+1), started at the first close of the data file [declared: the book's own EMA description on p.44 is a weighted average]. The stop is live from the entry day after the open fill and fills at the stop or a gapping open. A signal on the window's last bar is not filled. Book example: QQQQ bought 13 May 2005 at $36, sold 9 Jun 2005 at $37.66.")),
        live("fgitsm_revvolex", "Reverse VolEx: buy a close after the low breaks the lower band, sell short after the high breaks the upper band, 10% stop", "Ch.12 · Reverse VolEx (p.12-1 to 12-18)", "fgitsm", "Long/Short", false,
            &["F|\"Top Line Value = current intervals High + (ATR x ATR Multiple); Bottom Line Value = current interval's Low - (ATR x ATR Multiple) ... we will be using a 1.3 multiple\"; Volex (9, 1.300) (p.12-2, 12-3)",
              "E|\"Bullish VolEx Entry: Daily Low < VolEx Low; Bearish VolEx Entry: Daily High > VolEx High\"; \"Enter at Close of the signal day\" (p.12-4, 12-9)",
              "X|\"The Reverse VolEx System will use these very entry signals as exit signals ... always have a trade in play\"; \"If the trade moves against us by more than 10%, we will exit the trade\": \"Current Price <= Entry Price - (Entry Price * 10%)\" (p.12-4, 12-5)"],
            note!("The band is yesterday's (today's low can never be below a band built from today's own low). The 10% stop is checked on the close and exits at that close; the book prints the long formula and applies the stop to shorts too (p.12-12). A day that breaks both bands is skipped; after a stop exit there is no new entry the same day. Repeat signals in the same direction add positions in the book (p.12-4); this one-unit ledger ignores them. Book: DIA 2003-2005, 16 trades, 56.25% winners (not claimed).")),
        live("fgitsm_volspike", "Volume spike: buy a close above the spike day's high, exit on a break of its low (mirror short)", "Ch.10 · Volume spikes (p.10-1 to 10-24)", "fgitsm", "Long/Short", true,
            &["F|\"300%+ volume spike\" (p.10-1); scan: \"Volume of the current day Is Greater Than Moving Average of the current day * 3\", \"MA Periods ... (30 days)\" (p.10-18 to 10-20)",
              "E|\"Bullish entry: Close above high of day\"; \"Bearish entry: Close below low of day\" (p.10-1)",
              "X|\"Exit at break below low of day\" (long); \"Exit at break above high of day\" (short) (p.10-1)"],
            note!("'Day' = the spike day. The spike is volume above 3 x the 30-day average volume including that day. Entry at the close of the first later day that closes beyond the spike day's range; the exit is a stop at the spike day's low (high), filled at the stop or a gapping open, from the day after entry. A later spike replaces the levels while flat; spikes during a trade are ignored; levels are used up by an entry. The $9 price and 300,000-share filters of the scan are not applied. No profit exit in the book ('volume spikes really don't provide clear-cut targets', p.10-9). Needs actual volume.")),
        live("fgsmc_ma50_200", "50-day / 200-day moving-average crossover, long or cash", "Technical analysis (p.94, 256-257)", "fgsmc", "Long", false,
            &["E|\"My favorites are the 50-day and 200-day moving averages ... if it moves above, it's a buy signal\" (p.257)",
              "X|\"If the 50-day drops below the 200-day, it's a sell signal\" (p.257)"],
            note!("Simple averages ('most technicians seem to favor the simple moving average', p.256); signal and fill at the close [book silent]; long or cash (a sell signal is not said to open a short). Equal averages keep the position.")),
        StrategyDef { needs_series: &["TRIN"], ..live("fgsmc_trin_extreme", "TRIN extremes: buy when the daily TRIN reaches 1.5, take profits when it falls to 0.35", "Market breadth, the Arms index (pdf p.222-223)", "fgsmc", "Long", false,
            &["E|\"A reading of 1.5 indicates an unsustainable level of selling. Contrarian move would be to buy\" (pdf p.223)",
              "X|\"A low reading of 0.35 would indicate 'irrational exuberance.' Perhaps it's time to take some profits?\" (pdf p.223)"],
            note!("[2 unstated choices] (1) the day's closing TRIN, not an intraday reading; (2) fill at the next open. A close of 0.35 is rare, so trades last long. TRIN is held 1965-03-01 to 2020-02-10.")) },
        live("fgsmc_seven_down", "Seven down closes in a row: buy, sell at the return to the 20-day average", "Pattern reversals (pdf p.361)", "fgsmc", "Long", false,
            &["E|\"If the market is down seven days in a row, it's probably oversold and you can start looking for a return to the median\" (pdf p.361)",
              "X|Sell at the next open after a close at or above the average (the book's 'median')"],
            note!("[2 unstated choices] (1) the median = the 20-day simple average of closes; (2) fills at the next open. A down day is a close below the prior close.")),
        live("fgsmc_capitulation", "Volume capitulation: volume three times the previous day after a decline", "Capitulation (pdf p.282)", "fgsmc", "Long", true,
            &["E|\"If the volume triples, that's a healthy sign that the market is about to turn around\" (pdf p.282)",
              "X|Sell after 20 trading days"],
            note!("[3 unstated choices] (1) a decline = the previous close is below the close 20 days before it, any size; (2) sell at the close 20 days after entry; (3) entry at the next open.")),
        live("fgsmc_accumulation", "Accumulation: double the average volume while the price barely moves", "Volume (pdf p.222; double on p.409)", "fgsmc", "Long", true,
            &["E|\"Large volume with no price movement indicates stock is being accumulated\" (pdf p.222); \"volume at least double\" the average (pdf p.409)",
              "X|Sell after 20 trading days"],
            note!("[4 unstated choices] (1) the average = the 50 days before the signal day; (2) no price movement = close within 0.5% of the prior close; (3) sell at the close 20 days after entry; (4) entry at the next open.")),
        live("fgsmc_obv_range", "On-balance volume in a flat range: buy under accumulation, sell under distribution", "Ch.9 · On-balance volume (pdf p.279-280)", "fgsmc", "Long", true,
            &["E|\"If a stock is channeling sideways on average volume, a trader would look at OBV to see if there's a net accumulation occurring\" (pdf p.279)",
              "X|\"Why would you want to buy if there's an overall trend of distribution underway?\" (pdf p.280): sell when the range is flat and OBV has fallen"],
            note!("[3 unstated choices] (1) flat = the highest and lowest close of the last 20 days are within 10%; (2) accumulation / distribution = OBV above / below its value 20 days before; (3) fills at the next open. The average-volume condition is not tested.")),
        live("fgsmc_rsi_extreme", "RSI new extreme: long when the RSI passes its previous high, short when it passes its previous low", "Oscillators, RSI (pdf p.307)", "fgsmc", "Long/Short", false,
            &["E|\"If RSI surpasses a previous high, it's a bullish sign; if it surpasses a previous low, it's a bearish sign\" (pdf p.307)",
              "X|The opposite signal (stop and reverse)"],
            note!("[3 unstated choices] (1) 14-day RSI (Wilder); (2) previous high / low = the last swing of the RSI with 5 lower / higher days on each side; (3) fills at the next open.")),
        live("fgsmc_dca", "Monthly dollar-cost averaging: buy the same amount each month, never sell", "The Stock Market Course · Fund investing (pdf p.111-113)", "fgsmc", "Long", false,
            &["E|\"Save on a monthly deposit plan with an aggressive growth fund. Since you're investing once a month, you'll automatically utilize dollar-cost averaging\" (pdf p.111)",
              "X|never sold"],
            note!("[3 unstated choices] The day (the first trading day of the month), no exit, and the fill at that close. The book's aggressive growth fund is not held: QQQ and SPY stand in. Shown as ONE open position of equal-money purchases valued at the last close: the return is value over money invested.")),
        StrategyDef { needs_series: &["DGS30"], ..live("fgsmc_util_yield", "Utilities against bond yields: hold XLU while the 30-year yield is falling", "The Stock Market Course · Sectors (pdf p.124)", "fgsmc", "Long", false,
            &["E|\"Utilities tend to appreciate in value as bond yields go down\" (pdf p.124): buy XLU the next open once the 30-year yield is lower than 20 days earlier",
              "X|\"the stocks go down when bond yields go up\": sell the next open once it is higher than 20 days earlier"],
            note!("[2 unstated choices] The 20-day span and the next-open fill. The yield is read as of the previous day. Where the 30-year series has no print (2002-2006) the card is flat.")) },
        live("fgsmc_mom60", "Momentum screen: a stock up 20% in 60 days is bought, down 20% is sold short", "The Stock Market Course · Momentum investing (pdf p.135)", "fgsmc", "Long/Short", false,
            &["E|\"Look for price increases or decreases of 20%+ in the past 60 days.\" (pdf p.135): trade with the move at the next open",
              "X|closed at the close after 60 trading days"],
            note!("[3 unstated choices] The 60-day holding period, 60 trading (not calendar) days, and the next-open fill. US stocks only; each stock is run on its own, so no ranking is needed.")),
        live("fgsmc_day30", "One-day momentum: a move of more than 30% on strong volume is followed for five days", "The Stock Market Course · Momentum investing (pdf p.135)", "fgsmc", "Long/Short", true,
            &["E|\"look for price increases or decreases of more than 30% since yesterday\" and \"Check for strong volume\" (pdf p.135): trade with the move at the next open",
              "X|closed at the close after 5 trading days"],
            note!("[3 unstated choices] Strong volume is twice the average of the 50 days before; 5 days held; next-open fill. US stocks only.")),
        live("fgsmc_stoch_pullback", "Stochastics pullback: a 52-week-high stock that dipped, above its 200-day average, turning up from oversold", "The Stock Market Course · Stock selection (pdf p.300, 374, 385-386)", "fgsmc", "Long", false,
            &["F|14-day stochastics, %K and its 3-day average %D, 20 and 80 levels (pdf p.300)",
              "E|\"stocks that have recently made 52-week highs and that then pull back to some area of support but do not break below their 200-day moving average. I use an oscillator called stochastics to help me enter the trade.\" (pdf p.374): %K crosses above %D from below 20, buy the next open",
              "X|\"if the stock breaks the support of where I originally entered\" (pdf p.385): a close below that low, sell the next open",
              "X|stochastics turning down takes a profit (pdf p.386): %K crosses below %D from above 80, sell the next open"],
            note!("[4 unstated choices] Recently = the 52-week high was set 1 to 63 days ago; support = the lowest low since that high; the turn = a %K/%D cross from below 20 (above 80 to leave); next-open fill. Fundamentals, the book's first sell signal, are not run. US stocks only.")),
        StrategyDef { needs_series: &["NASDAQ_VOL", "NYSE_VOL"], ..live("fgsmc_nasdaq_share", "Nasdaq volume share: leave the market while Nasdaq volume is rising against NYSE volume", "The Stock Market Course · Market indicators (pdf p.321)", "fgsmc", "Long", false,
            &["F|Nasdaq daily volume as a percent of NYSE daily volume, 50-day average",
              "X|\"an increase of Nasdaq volume (more activity in smaller issues), is a typical sign of a late-stage bull market\" (pdf p.321): sell the next open once the average is 20% above its level a year earlier",
              "E|buy back the next open once it no longer is"],
            note!("[4 unstated choices] The size of the rise (50-day average 20% above a year earlier), out of the market rather than short, back in when the rise ends, next-open fill. Volumes are the Nasdaq Composite and NYSE Composite (Norgate), to September 2020.")) },
        live("fgtofd_ema20_50", "20/50-day EMA crossover, entry and exit at the next open (XLF example)", "Ch.5 · Technical analysis (p.100-101)", "fgtofd", "Long", false,
            &["E|\"enter a long position in XLF (financials ETF) the day after the 20-day EMA crosses up over the 50-day EMA\" (p.100)",
              "X|\"One exit signal includes a cross of the 20-day EMA down below the 50-day EMA\" (p.100); example exit \"at the next open\" (p.101)"],
            note!("Exponential averages 2/(n+1) started at the first close of the file. The book's loss exit is a support line drawn by eye ($36.58) and is not run. A signal on the window's last bar is not filled. Three options, off by default, from Gujral and Khemariya, How to Make Money Trading with Charts (R4 #1263): short = 1 sells the cross down (p.218-219); envelope = 1 adds the 5% envelope round a 25-day simple average to longs (p.219-220); weekly = 1 reads the crossover on weekly bars with a 3% stop (the book prints 3 to 4%) from the crossover week's close (p.241-244).")),
        live("fgitc_rotation", "Pure Momentum country ETF rotation: each month hold the five Table 11.8 country ETFs with the largest 240-day gain", "Ch.11 · Sector trading, Go international (p.249-252)", "fgitc", "Long", false,
            &["F|Universe: the 20 iShares country ETFs of Table 11.8 (EWA EWC EWD EWG EWH EWI EWJ EWK EWL EWM EWN EWO EWP EWQ EWS EWT EWU EWW EWY EWZ) (p.251)",
              "E|\"After the last trading day of each month, take the five country ETFs that have advanced the most over the last 240 trading days. Buy and hold an equal dollar amount of shares of those five funds until the end of the next month. Then repeat this process.\" (p.251-252)",
              "F|\"If fewer than five funds posted an advance over the past 240 trading days, then hold that portion of the portfolio in cash.\" (p.252)",
              "X|\"... until the end of the next month. Then repeat this process.\" (p.252): at the next month end every position is closed and the new five are bought"],
            "Jay Kaeppel's Pure Momentum system (S&C, July 1999) applied to country ETFs, as presented in The Index Trading Course. Book: Table 11.9 'Top 5 Monthly' yearly returns 4/1/97-5/12/04. [Declared readings, book silent] 240-day gain = month-end close / close 240 trading days earlier - 1; the ranking and the equal-fifth rebalance both use the month's last close (p.fill=1: buy at the next session's open), each fifth reset to equal dollars every month; ties by ticker; price-only closes (no dividends). The rotation runs once all 20 ETFs have 240 trading days of history (EWZ from July 2000, so from mid-2001): Kaeppel's 1997-2000 test necessarily had fewer funds, and a rotation with members missing would be a different rule (decision #229 (10)). Runs on the SPY calendar (rotation account, books::rotation). Card-specific unstated choices (R4 #408): (1) 240-day gain = month-end close / close 240 trading days earlier - 1; (2) the ranking and the rebalance fill at the month last close; (3) each fifth is reset to equal dollars every month; (4) ties by ticker; (5) the rotation starts once all 20 ETFs have 240 trading days of history; (6) price-only closes (no dividends); Honest total: 6 card-specific choices (audit count 5; the audit item equal dollar reset monthly, ties by ticker is two choices here, items 3 and 4). Engine-wide defaults / declared adaptations (labelled, not counted, R4 #404): no costs, the data window. Lane K54."),
        held("fgitc_seasonal", "Presidential cycle, Kaeppel seasonal windows, Santa Claus rally", "Ch.10 (p.213-216)", "fgitc",
            NotTestable("Duplicate of kpss_monthly10 and the Stock Trader's Almanac (hsta) rules already on the site (Kaeppel's Seasonal Stock Market Trends); the book's turn-of-month window is the last 1 + first 4 days (kpss: last 2 + first 4)"), &["E|Buy the year before the election"]),
        held("fgitcwb_dia_expiry", "DIA option-expiration Friday short", "Workbook (p.118-119)", "fgitc",
            NotTestable("duplicate of itcwb_dia_expiry: the same workbook rule with the same printed exit (p.118-119)"), &["E|Short DIA at the close before expiration Friday after a down close"]),
        StrategyDef { needs_series: &["VXO_OHLC.Close"], // lane K75 (R4 #279 (3))
            ..live("fgsmc_vix", "VIX above 30 buy, below 20 out (the book's OEX VIX = VXO)", "Ch.10 · Sentiment analysis, CBOE Volatility Index (p.292-294)", "fgsmc", "Long", false,
            &["F|\"The CBOE Volatility Index (ticker = VIX) computes implied volatility of four S&P 100 (OEX) option contracts in the two front months\" (p.293): the index the CBOE renamed VXO in 2003 when the new S&P 500 VIX took the name; the vault holds VXO 1986-01-02..2021-09-23 (extra_data VXO_OHLC, CBOE), so p.src = 0 (default) reads the VXO close",
              "E|\"When the VIX is high (>30), it's time to buy.\" (p.293); \"Remember, 30+ is generally considered a good entry point!\" (p.294): flat and the VXO closes above 30 -> buy",
              "X|\"When the VIX is low (<20), it's time to go.\" (p.293): long and the VXO closes below 20 -> sell",
              "F|Further source (R4 #575 / #617): Niederhoffer and Kenner, Practical Speculation (2003) pp.107-109 (pdf 120-122), the same rule with a sell level of 25 (option p.sell = 25): \"buying S&P 500 futures the first time the VIX closed above 30 and selling them the first time the VIX closed below 25\". Printed: 12 trades since October 1997, 10 wins, 3.4 percent average. The book books the signal close; an independent rebuild at the signal close on the S&P 500 cash index, October 1997 to 2001, gives 12 trades, 10 wins, 3.56 percent average. This card fills at the next open, and SPX opens are real only from 2014, so the printed period can be run on SPY only from 2002.",
              "F|p.src = 1 (labelled option): the market's own volatility index instead of the book's VXO: today's CBOE VIX (S&P 500 options, 1990-) on US instruments, the India VIX on NSE instruments (declared application)"],
            note!("Long only (the book names no short). The VXO close (4:15 pm ET) comes after the stock market's 4:00 close, so a signal fills at the next session's open [declared]; while flat every close above 30 is a buy signal (a level, not a cross); 30 and 20 exactly give no signal. Runs where the VXO exists (to 2021-09-23, when the CBOE stopped it): US indices, ETFs and US stocks. [R4 #340 / #365 declared adaptation, UNVERIFIED] On Indian instruments the India VIX CLOSE stands in for the VXO close (the rule never reads the open; the India VIX is another index: NIFTY options, not S&P 100), with the book's 30 / 20 levels unchanged; measured firing rate over the overlap 2009-03-02..2021-09-23: India VIX closes above 30 on 8.4% of days against 7.8% for the VXO, and the buy-at-30 / out-at-20 cycle has 6 entries on the India VIX against 10 on the VXO. Data from 2009-03-02.")) },
        StrategyDef { claim: crate::connors::claim("20", "70%", "n/a", "weeks to months", "Select Sector SPDRs, 3 Jan 2000 - 21 Sep 2007, two bullish periods: 4 trades (3 gains) $5,000 -> $5,135, and 16 trades (11 gains) $5,000 -> $14,080 (Table 13-5, p.233-234)"),
            ..live("fgtofd_sector_tilt", "Select Sector SPDR tilt: hold the top 3-month ETF while SPY's 50-day SMA is above its 200-day", "Ch.13 · Tilting your portfolio with sector ETFs (p.230-234)", "fgtofd", "Long", false,
            &["F|\"Using SPY and the nine major Select Sector SPDR ETFs\" (Table 13-4: XLB XLE XLF XLI XLK XLP XLU XLV XLY) (p.231-232)",
              "E|\"1. On a weekly basis rank the ETFs using three-month returns. The top ranked ETF is the one with the best returns over a three-month period 2. Invest in the top ranked ETF.\" (p.232)",
              "X|\"3. Maintain investment in ETF until it drops below the third rank (ranks 4 - 9) for two consecutive weeks. 4. Identify new ETF for investment by repeating steps 1 through 3.\" (p.232)",
              "F|\"bullish periods are identified as those periods when the 50-day SMA is above the 200-day SMA ... as the 50-day SMA crosses below the 200-day SMA, a bearish period is identified ... the sector ETF position is exited\" (SPY daily chart, p.233); \"no sector investment is made during bearish periods\" (p.232)",
              "F|p.mode = 1 (labelled option, p.111-112): \"rank the sectors by strength using a 14-day ROC value\", \"bullish positions in relatively strong performers and bearish position in relatively weak performers\". No exit is printed: [choice] ranked at each week's last close, the top and bottom sector held until either changes, half the account each; no SPY filter."],
            "Readings [book silent]: three-month return = close / close 63 trading days earlier - 1; the weekly ranking is taken at each week's last close and a switch fills there; the two weeks are counted from the purchase (two weekly rankings in a row at rank 4-9 while held); SMAs are simple averages of SPY's daily closes, checked every day: a close with the 50-day below the 200-day sells at that close, and a close with the 50-day above the 200-day while flat buys the top-ranked ETF at that close (the book's tilt starts on its first data day, 3 Jan 2000, already bullish); ties by ticker. Price-only ETF closes; the book's $5,000 tilt sits next to a protected SPY core that is not part of this card. Runs on the SPY calendar (SPY is also the bullish/bearish filter); the holdings are the ETFs named in each trade. US only (no NIFTY sector index series, decision #11).") },
        held("fgitsm_elliott", "ProfitSource Elliott-wave trades", "Seminar manual", "fgitsm", NotTestable("depends on proprietary Elliott-wave counts"), &["E|Proprietary"]),
        held("fg_options", "Option strategies (straddles, spreads, covered calls ...)", "Options Course, Trading Options For Dummies, seminar manuals", "fgtofd",
            NotTestable("rules not fully defined: the positions (calls, puts, spreads, straddles, covered calls) are chosen to a market view; entry and exit rules are not specified (The Index Trading Course Ch.4-7 and 13, p.47-132 and 287-308; the For Dummies trading guide; The Stock Market Course Ch.5 p.117-157); real SPY/QQQ/IWM and NIFTY chains are now held, but there is no rule to run"), &["E|Option positions"]),
        // ---- R4 #1056 (lane K4). PDF pages.
        live("fgtofd_roc34", "ROC momentum: 34-day entry, 21-day exit, 15% stop", "Ch.7 · System testing", "fgtofd", "Long", false,
            &["E|\"ROC: 34, SMA: 13\" for entry, and \"the 21-day ROC to be higher than its 13-day SMA\" (p.138): the 34-day ROC crosses above its 13-day average while the 21-day ROC is above its own",
              "X|\"exit [ROC: 21, SMA: 8]\" (p.138): the 21-day ROC crosses below its 8-day average",
              "X|\"A 15% stop was included\" (p.139)"],
            note!("Tested on six semiconductor stocks including SMH, 1999-2005. Signals and fills at the close; the stop fills at its level, or at the open on a gap.")),
        live("fgtofd_putvol", "Put volume indicator: buy above 1.80, sell below 0.60", "Ch.5 · Tapping into the market's mood (p.95-97)", "fgtofd", "Long", false,
            &["F|\"dividing daily put volume by the 10-day simple moving average (SMA) of that volume\" (p.96), summed from the instrument's own option chain",
              "E|\"+2SD line above the mean at 1.80\" marks the bearish extremes before bottoms (p.96-97): buy at the close when the ratio is above 1.80",
              "X|\"-1SD line below it at 0.60\" (p.97), the opposite extreme: sell at the close when the ratio is below 0.60",
              "E|p.mode = 1 (labelled option): \"When the 5-day simple MA for the SPY put:call ratio reached more than +1SD, a near term bottom was signaled\" (p.96)"],
            note!("Choices: (1) every listed expiry counts; (2) long only, entry and exit at the close; mode 1: (3) the standard deviation is over 21 days, (4) sold 10 trading days later. Option volume from SPY, QQQ, IWM or NIFTY chains; no signal outside their dates.")),
        live("fgtofd_butterfly", "Call butterfly in a flat market: ADX below 20, held to the day before expiry", "Ch.16 · Sideways markets (p.311-319)", "fgtofd", "Long", false,
            &["E|\"the ADX is declining below 20 and the 20-day and 30-day simple moving averages (SMAs) are relatively flat\" (p.312)",
              "E|long 1 call wing, short 2 at-the-money calls, long 1 call wing, next month's expiry: \"Aug 103-106-109 call butterfly\" with DIA at 106.48 in late July (p.312)",
              "X|held to the last trading day before expiry (p.313-318), sold at that close"],
            note!("Choices: (1) flat = each average moved under 1% over 5 days; (2) ADX(14); (3) wings 3% from the body (3 points on the book's 106 DIA); (4) no early close. One position at a time, real option prices.")),
        live("fgsmc_max_pain", "Max pain: trade toward the max pain strike into option expiry", "Sentiment · max pain (p.178; The Index Trading Course p.237-239)", "fgsmc", "Long/Short", false,
            &["F|\"On the day an option's front month contracts expire, an optionable stock will close at a price that will lose the most people the most money\" (The Stock Market Course, pdf p.199)",
              "F|\"compute the dollar value of all open contracts\" at each strike; \"The maximum pain occurs where the total value is the lowest\" (The Index Trading Course, p.237-238)",
              "E|Four days before the monthly expiry (the book's example, p.238): at the close buy if the max pain strike is above the close, sell short if below",
              "X|at the close of the expiry day"],
            note!("The second book warns it is \"not reliable or consistent enough to use as a stand-alone tool\". Open interest is that of the day before the entry. Readings not printed: the trade on the underlying toward the strike, fill at the close, no smallest distance (option). SPY, QQQ and IWM monthly options only.")),
        live("fgsmc_short_option", "Short call or short put under 45 days to expiry, held to expiry", "Ch.5 · Short options (pdf p.155-167)", "fgsmc", "Long/Short", false,
            &["E|\"it is best to choose options with less than 45 days till expiration\" (pdf p.160); short calls \"in a stable or bear market\" (p.155), short puts in a rising or stable market (p.163-167)",
              "X|held to expiry: \"avoid assignment and expire worthless\" (p.160)"],
            note!("Choices (4): (4) the expiry is the nearest monthly one at least 7 days away. (1)-(3): strike = first listed at or beyond the close (param otm); call only while the close is at or below its 50-day average, put only at or above it (param ma, 0 = no filter); the fill is the traded close (16:00 mid). One position at a time, nearest monthly expiry, real option prices on SPY, QQQ and IWM. The author does not recommend naked options.")),
        live("fgsmc_covered_put", "Covered put: short the underlying, sell an out-of-the-money put of 45 days or less", "Ch.5 · Covered puts (pdf p.174-176, 178, 421)", "fgsmc", "Short", false,
            &["E|\"shorting the underlying stock and selling a put option against it\" in \"a bearish to neutral market\"; \"never sell puts in a covered put strategy with more than 45 days until expiration\" (pdf p.174)",
              "X|at the put's expiry: assigned or expired, the short stock is covered at that close (pdf p.175)"],
            note!("Choices (4): (4) the expiry is at least 7 days away. (1)-(3): strike = first listed below the close by param otm (default 0: at or below); bearish to neutral = close at or below its 50-day average (param ma, 0 = no filter); fill at the traded close. A new position each cycle. Real option prices on SPY, QQQ and IWM; no dividends or borrow cost.")),
        live("fgsmc_iv_hv", "Implied against historical volatility: sell the straddle when options are dear", "Ch.10 · Implied volatility (pdf p.160, 316-317, 388, 423)", "fgsmc", "Long/Short", false,
            &["F|\"if the implied volatility of an option is higher than the historical volatility, the option is most likely overvalued\" (pdf p.316); below it, \"a good time to buy options\" (p.317)",
              "E|sell an at-the-money call and put under 45 days while implied is above historical volatility (p.423)",
              "X|held to expiry"],
            note!("Choices (4): (4) the expiry is at least 7 days away. (1)-(3): historical volatility over 20 days (param hv); no exit before expiry; fill at the traded close. Implied volatility is worked out from the real at-the-money straddle price (price / (0.798 x close x root of years)), not from a model price feed. Options: side (sell, buy, both), measure = implied against the middle of its own one-year range (pdf p.317), expiry = longest listed with a trendless filter ADX(14) below 20 (pdf p.388).")),
        held("fgsmc_skew_calendar", "Calendar spread when near-month implied volatility is unusually high", "Ch.12 · Volatility skew (pdf p.378-379)", "fgsmc",
            NotTestable("six unstated choices, above the limit of four (R4 #1245): what counts as unusually high, the strike, the exit day, the fill, how many days make the month three later (80) and the smallest time to expiry (7 days)"), &["F|\"finding options with unusually high implied volatility in the front months and low to normal implied volatility in the back months\" (pdf p.379)",
              "E|sell the near month and buy the month three later at one strike, as in \"Buy 1 XYZ October 35 put ... and sell 1 XYZ July 35 put\" (p.379)",
              "X|both legs at the near month's last trading day"]),
        live("fgsmc_premium_ratio", "Puts dearer than calls: contrarian long", "Ch.10 · Psychological indicators (pdf p.319-320)", "fgsmc", "Long", false,
            &["F|\"If put premiums are more expensive than call premiums, puts are most likely experiencing a higher demand\" (pdf p.319); read contrary (p.319-320)",
              "E|buy the underlying at the close when the put costs more than the call",
              "X|sell at the close when it no longer does"],
            note!("Choices (4): (4) the expiry is at least 7 days away. (1)-(3): at-the-money strike of the nearest monthly expiry; exit on the opposite reading; fill at the close. No threshold is printed beyond puts being dearer (param level). Because of carry an at-the-money call usually costs a little more than the put.")),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "fgitc_volex" => ("fgitc_volex", "Fontanills Volex", "9, 1.3"),
        "fgitc_trin21" => ("fgitc_trin21", "Fontanills TRIN 21-day", "1.25 / 1.00"),
        "fgitc_rocadx" => ("fgitc_rocadx", "Fontanills ROC/ADX", "20/5, ADX 18"),
        "fgitc_qqqvol" => ("fgitc_qqqvol", "Fontanills volume system", "3.5%"),
        "fgitc_ema1020" => ("fgitc_ema1020", "Fontanills 10/20 EMA", "10/20, 15%"),
        "fgitsm_revvolex" => ("fgitsm_revvolex", "Reverse VolEx", "9, 1.3, 10%"),
        "fgitsm_volspike" => ("fgitsm_volspike", "Volume spike", "3x 30-day"),
        "fgsmc_ma50_200" => ("fgsmc_ma50_200", "Fontanills 50/200", "50/200"),
        "fgsmc_trin_extreme" => ("fgsmc_trin_extreme", "Fontanills TRIN extremes", "1.5 / 0.35"),
        "fgsmc_seven_down" => ("fgsmc_seven_down", "Fontanills seven down days", "20-day average"),
        "fgsmc_capitulation" => ("fgsmc_capitulation", "Fontanills capitulation", "3x volume"),
        "fgsmc_accumulation" => ("fgsmc_accumulation", "Fontanills accumulation", "2x volume, flat price"),
        "fgsmc_obv_range" => ("fgsmc_obv_range", "Fontanills OBV range", "20 days, 10%"),
        "fgsmc_rsi_extreme" => ("fgsmc_rsi_extreme", "Fontanills RSI extreme", "14, 5-bar swing"),
        "fgsmc_dca" => ("fgsmc_dca", "Fontanills monthly averaging", "Never sells"),
        "fgsmc_util_yield" => ("fgsmc_util_yield", "Fontanills utilities vs yields", "20 days"),
        "fgsmc_mom60" => ("fgsmc_mom60", "Fontanills 60-day momentum", "20%"),
        "fgsmc_day30" => ("fgsmc_day30", "Fontanills one-day momentum", "30%"),
        "fgsmc_stoch_pullback" => ("fgsmc_stoch_pullback", "Fontanills stochastics pullback", "14, 20/80"),
        "fgsmc_nasdaq_share" => ("fgsmc_nasdaq_share", "Fontanills Nasdaq volume share", "+20% in a year"),
        "fgtofd_ema20_50" => ("fgtofd_ema20_50", "Fontanills 20/50 EMA", "20/50"),
        "fgtofd_sector_tilt" => ("fgtofd_sector_tilt", "Fontanills sector SPDR tilt", "3-month rank, SPY 50/200"),
        "fgsmc_max_pain" => ("fgsmc_max_pain", "Fontanills max pain", "4 days before expiry"),
        "fgsmc_short_option" => ("fgsmc_short_option", "Fontanills short option", "under 45 days, 50-day filter"),
        "fgsmc_covered_put" => ("fgsmc_covered_put", "Fontanills covered put", "under 45 days, 50-day filter"),
        "fgsmc_iv_hv" => ("fgsmc_iv_hv", "Fontanills implied vs historical", "20-day historical"),
        "fgsmc_premium_ratio" => ("fgsmc_premium_ratio", "Fontanills premium ratio", "above 1.00"),
        "fgtofd_putvol" => ("fgtofd_putvol", "Fontanills put volume", "1.80 / 0.60"),
        "fgtofd_butterfly" => ("fgtofd_butterfly", "Fontanills call butterfly", "ADX below 20"),
        "fgtofd_roc34" => ("fgtofd_roc34", "Fontanills ROC 34/21", "34/13, 21/8, 15%"),
        "fgitc_rotation" => ("fgitc_rotation", "Fontanills Pure Momentum country rotation", "top 5 of 20, 240 days"),
        _ if id.starts_with("fgitc_") || id.starts_with("fgitcwb_") || id.starts_with("fgitsm_") || id.starts_with("fgsmc_") || id.starts_with("fgtofd_") || id.starts_with("fg_") => ("fg_nt", "Fontanills (held)", "-"),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(match id {
        "fgitsm_revvolex" => vec![p("n", "ATR days (book: 9)", 9., 2., 50., 1.), p("m", "ATR multiple (book: 1.3)", 1.3, 0.1, 5., 0.1)],
        "fgitc_volex" => vec![p("n", "ATR days (book: 9)", 9., 2., 50., 1.), p("m", "ATR multiple (book: 1.3)", 1.3, 0.1, 5., 0.1),
            p("exit", "Exit: 0 = opposite signal (the card); 1 = point-and-figure exit rules of pdf 189 (band break with the chart reversed); 2 = the chapter summary (chart reversal alone). 1-point boxes, 3-box reversal", 0., 0., 2., 1.)],
        "fgitc_rocadx" => vec![p("roc", "ROC days (book: 20)", 20., 2., 100., 1.), p("ma", "ROC average days (book: 5)", 5., 1., 50., 1.), p("adx", "ADX above (book: 18)", 18., 0., 60., 1.),
            p("setting", "0 = the card; 1 = Table 14.6 (13/20, ADX rising 3, falling 3, stop 13%); 2 = Table 9.7 system 1 (13/20, rising 3, falling 5, stop 15%); 3 = system 6 (8/20, falling 5, stop 15%)", 0., 0., 3., 1.)],
        "fgitc_qqqvol" => vec![p("target", "Profit target % (book: 3.5)", 3.5, 0.5, 20., 0.5)],
        "fgitc_ema1020" => vec![p("s", "Short EMA (book: 10)", 10., 2., 100., 1.), p("l", "Long EMA (book: 20)", 20., 3., 250., 1.), p("stop", "Stop % (book: 15)", 15., 1., 50., 1.)],
        "fgitsm_volspike" => vec![p("mult", "Spike = volume above x times average (book: 3)", 3., 1.5, 10., 0.5), p("n", "Average volume days (book: 30)", 30., 5., 200., 1.)],
        "fgsmc_vix" => vec![p("buy", "Buy above (book: 30; p.333: near 60 at a true bottom)", 30., 10., 80., 1.), p("sell", "Sell below (book: 20; Niederhoffer: 25)", 20., 5., 60., 1.), p("src", "0 = VXO, the book's OEX index (default); 1 = the market's volatility index (US VIX, India VIX)", 0., 0., 1., 1.)],
        "fgsmc_ma50_200" => vec![p("s", "Short average (book: 50)", 50., 2., 200., 1.), p("l", "Long average (book: 200)", 200., 3., 400., 1.),
            p("stop", "Loss cut % from the buy price, on the close (0 = none; book p.128-129: 7-8, never past 10; p.136: 5)", 0., 0., 10., 1.),
            p("lens", "Averages: 0 = short/long above; 1 = 5/10/200 (p.277); 2 = 10/50/200 (title of Figure 9.10, p.279)", 0., 0., 2., 1.)],
        "fgsmc_dca" => vec![],
        "fgsmc_util_yield" => vec![p("n", "Days over which the yield fell or rose", 20., 5., 120., 5.)],
        "fgsmc_mom60" => vec![p("move", "Move in 60 days, % (book: 20)", 20., 5., 100., 5.), p("hold", "Days held", 60., 1., 250., 1.)],
        "fgsmc_day30" => vec![p("move", "Move since yesterday, % (book: 30)", 30., 5., 100., 5.), p("mult", "Volume times the 50-day average", 2., 1., 10., 0.5), p("hold", "Days held", 5., 1., 60., 1.)],
        "fgsmc_stoch_pullback" => vec![p("n", "Stochastics days (book: often 14)", 14., 5., 30., 1.), p("recent", "52-week high at most this many days ago", 63., 5., 250., 1.)],
        "fgsmc_nasdaq_share" => vec![p("rise", "Share's 50-day average above a year earlier, %", 20., 5., 100., 5.)],
        "fgsmc_trin_extreme" => vec![p("buy", "Buy at or above (book: 1.5)", 1.5, 1.0, 4., 0.1), p("sell", "Sell at or below (book: 0.35)", 0.35, 0.1, 1., 0.05)],
        "fgsmc_seven_down" => vec![p("days", "Down closes in a row (book: 7)", 7., 3., 12., 1.), p("ma", "Sell at the average of this many days", 20., 5., 200., 5.)],
        "fgsmc_capitulation" => vec![p("mult", "Volume times the previous day (book: 3)", 3., 1.5, 10., 0.5), p("hold", "Days held", 20., 1., 120., 1.)],
        "fgsmc_accumulation" => vec![p("mult", "Volume times the 50-day average (book: 2)", 2., 1.5, 10., 0.5), p("move", "Price move at most %", 0.5, 0.1, 3., 0.1), p("hold", "Days held", 20., 1., 120., 1.)],
        "fgsmc_obv_range" => vec![p("range", "Flat range at most %", 10., 2., 30., 1.), p("n", "Days", 20., 5., 100., 5.)],
        "fgsmc_rsi_extreme" => vec![p("n", "RSI days", 14., 2., 50., 1.), p("s", "Swing: days on each side", 5., 2., 20., 1.)],
        "fgtofd_ema20_50" => vec![p("s", "Short EMA (book: 20)", 20., 2., 100., 1.), p("l", "Long EMA (book: 50)", 50., 3., 250., 1.),
            p("short", "1 = also sell short on the cross down (Gujral p.218-219; off by default)", 0., 0., 1., 1.),
            p("envelope", "1 = longs also exit when the close crosses the 5% envelope round the 25-day average, either band, next open (Gujral p.219-220; which card carries it and the close basis are our choices; off)", 0., 0., 1., 1.),
            p("weekly", "1 = weekly bars with a stop 3% from the crossover week's close (Gujral p.241-244 prints 3 to 4%; off)", 0., 0., 1., 1.)],
        "fgtofd_sector_tilt" => vec![p("mode", "0 = 3-month tilt (p.232), 1 = long the strongest / short the weakest by 14-day ROC (p.111-112)", 0., 0., 1., 1.)], // runs in books::rotation
        "fgtofd_putvol" => vec![p("mode", "0 = put volume indicator 1.80 / 0.60 (p.96-97), 1 = 5-day put:call above +1SD (p.96)", 0., 0., 1., 1.), p("hi", "Buy: put volume indicator above (1.80; The Index Trading Course p.226-227 gives 2.00 as an example, on total CBOE put volume, not held)", 1.8, 1.2, 3., 0.1), p("lo", "Sell: put volume indicator below", 0.6, 0.2, 1., 0.1)],
        "fgtofd_butterfly" => vec![], // option account
        "fgsmc_max_pain" => vec![p("days", "Enter at the close this many trading days before expiry (book example: 4)", 4., 1., 10., 1.), p("dist", "Trade only if the close is at least this % from the max pain strike", 0., 0., 5., 0.5)],
        "fgsmc_short_option" => vec![p("side", "0 = short call (pdf p.155-160), 1 = short put (p.163-167)", 0., 0., 1., 1.), p("otm", "Strike at least this % out of the money", 0., 0., 15., 0.5), p("ma", "Market filter average, days (0 = none)", 50., 0., 200., 1.)],
        "fgsmc_covered_put" => vec![p("otm", "Put strike at least this % below the close", 0., 0., 15., 0.5), p("ma", "Sell only while the close is at or below this average (0 = none)", 50., 0., 200., 1.)],
        "fgsmc_iv_hv" => vec![p("side", "0 = sell when implied is higher, 1 = buy when lower, 2 = both", 0., 0., 2., 1.), p("hv", "Historical volatility days", 20., 5., 252., 1.), p("measure", "0 = against historical volatility, 1 = against the middle of implied's own one-year range", 0., 0., 1., 1.), p("long", "1 = longest listed expiry instead of under 45 days, only when ADX(14) is below 20", 0., 0., 1., 1.)],
        "fgsmc_premium_ratio" => vec![p("level", "Put price / call price above", 1.0, 0.5, 2.0, 0.05)],
        "fgtofd_roc34" => vec![p("stop", "Stop % (book: 15)", 15., 1., 50., 1.)],
        "fgitc_rotation" => vec![p("fill", "Rebalance fill: 0 = the month's last close (default), 1 = the next session's open", 0., 0., 1., 1.),
            p("universe", "0 = the Table 11.8 country ETFs, 1 = US sector ETFs, for the Fidelity Select funds of pdf 270-271 (not held)", 0., 0., 1., 1.)], // lane K54: books::rotation
        _ => return None,
    })
}

pub fn ema(c: &[f64], n: usize) -> Vec<f64> {
    let k = 2. / (n as f64 + 1.);
    let mut out = vec![f64::NAN; c.len()];
    for i in 0..c.len() { out[i] = if i == 0 { c[0] } else { k * c[i] + (1. - k) * out[i - 1] }; }
    out
}

/// Simple n-day average of the daily true range (bar 0: high - low).
fn atr(x: &Ctx, n: usize) -> Vec<f64> {
    let tr: Vec<f64> = (0..x.c.len()).map(|i| if i == 0 { x.h[0] - x.l[0] } else {
        (x.h[i] - x.l[i]).max((x.h[i] - x.c[i - 1]).abs()).max((x.l[i] - x.c[i - 1]).abs()) }).collect();
    sma(&tr, n)
}

/// +1 / -1 by a > b / a < b, kept on ties; None until the first difference.
/// The strike at which the in-the-money value of all open contracts is smallest (lowest such strike on a tie);
/// rows are (put, strike, open interest). The Index Trading Course p.238.
fn max_pain(oi: &[(bool, f64, f64)]) -> Option<f64> {
    let total = |s: f64| oi.iter().map(|&(put, k, n)| n * if put { (k - s).max(0.) } else { (s - k).max(0.) }).sum::<f64>();
    oi.iter().map(|r| (total(r.1), r.1)).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1))).map(|r| r.1)
}

/// Point-and-figure column (+1 X, -1 O) after each close: 1-point boxes, three-box reversal.
fn pnf_column(c: &[f64]) -> Vec<i8> {
    let Some(&first) = c.first() else { return vec![] };
    let (mut col, mut ext) = (1i8, first.floor());
    c.iter().map(|&v| {
        if col > 0 {
            if v.floor() > ext { ext = v.floor(); } else if v.ceil() <= ext - 3. { col = -1; ext = v.ceil(); }
        } else if v.ceil() < ext { ext = v.ceil(); } else if v.floor() >= ext + 3. { col = 1; ext = v.floor(); }
        col
    }).collect()
}

fn state(a: &[f64], b: &[f64]) -> Vec<Option<i8>> {
    let mut cur = None;
    a.iter().zip(b).map(|(&u, &v)| { if u.is_finite() && v.is_finite() && u != v { cur = Some(if u > v { 1 } else { -1 }); } cur }).collect()
}

fn trade(d: f64, i: usize, px: f64, kind: &'static str, sig: usize) -> Trade {
    Trade { dir: d, legs: vec![Leg { i, px, w: 1. }], exit_i: i, exit_px: px, reason: String::new(), entry_kind: kind, signal_i: sig, open: false, exits: vec![] }
}
fn close(mut t: Trade, i: usize, px: f64, sig: usize, why: &str, out: &mut Vec<Trade>) { t.exit_i = i; t.exit_px = px; t.signal_i = sig; t.reason = why.into(); out.push(t); }

fn vol(x: &Ctx) -> Vec<f64> { x.r.iter().map(|r| r.volume.unwrap_or(f64::NAN)).collect() }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let mut out = run_trades(id, x, from, to, p)?;
    crate::books::relabel::apply(&mut out, p, params(id), &[("3.5% target", "{target}% target"), ("15% stop", "{stop}% stop"), ("VIX closed below 20", "VIX closed below {sell}"), ("VIX closed above 30", "VIX closed above {buy}")]);
    Some(out)
}

fn run_trades(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if let Some(r) = option_positions(id, x, from, to, p) { return Some(crate::options::account(r.unwrap_or_default(), from, to, 0.0).trades); }
    if !reviewed(id) || from > to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let ni = |k: &str, d: f64| g(k, d).round().max(1.) as usize;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out = vec![];
    let mut cur: Option<Trade> = None;
    let start = from.max(1);
    match id {
        "fgitc_volex" | "fgitsm_revvolex" => {
            let (a, m) = (atr(x, ni("n", 9.)), g("m", 1.3));
            let rev = id == "fgitsm_revvolex";
            // exit=1/2: the point-and-figure exit of pdf 188-189 (1-point boxes, three-box reversal, on closes)
            let exit = if rev { 0 } else { g("exit", 0.).round() as u8 };
            let col = if exit > 0 { pnf_column(c) } else { vec![] };
            for i in start..=to {
                if exit == 2 && cur.as_ref().is_some_and(|t| t.dir != col[i] as f64) {
                    if let Some(t) = cur.take() { close(t, i, c[i], i, "point-and-figure column reversed", &mut out); }
                }
                if !a[i - 1].is_finite() { continue; }
                let (ub, lb) = (h[i - 1] + m * a[i - 1], l[i - 1] - m * a[i - 1]);
                let (up, dn) = (h[i] > ub, l[i] < lb);
                if !rev {
                    if up == dn { continue; }
                    let (d, px) = if up { (1., o[i].max(ub)) } else { (-1., o[i].min(lb)) };
                    if cur.as_ref().is_some_and(|t| t.dir == d) { continue; }
                    // Exit Rules of pdf 189: the band break closes a position only with the chart in the other column
                    if exit == 1 && cur.is_some() && col[i] as f64 != d { continue; }
                    // a reversal is known only at the close, so what depends on it fills there
                    let at_close = (exit == 1 && cur.is_some()) || (exit == 2 && i > 0 && col[i] != col[i - 1]);
                    let (px, kind) = if at_close { (c[i], "close") } else { (px, "stop") };
                    if let Some(t) = cur.take() { close(t, i, px, i, "opposite band broken", &mut out); }
                    cur = Some(trade(d, i, px, kind, i));
                } else {
                    if let Some(t) = cur.take() {
                        let e = t.legs[0].px;
                        if (t.dir > 0. && c[i] <= e * 0.9) || (t.dir < 0. && c[i] >= e * 1.1) { close(t, i, c[i], i, "10% stop", &mut out); continue; }
                        cur = Some(t);
                    }
                    if up == dn { continue; }
                    let d = if dn { 1. } else { -1. };
                    if cur.as_ref().is_some_and(|t| t.dir == d) { continue; }
                    if let Some(t) = cur.take() { close(t, i, c[i], i, "opposite VolEx signal", &mut out); }
                    cur = Some(trade(d, i, c[i], "close", i));
                }
            }
        }
        "fgitc_rocadx" => {
            // setting 1..3 = the printed test settings (Table 14.6, Table 9.7 systems 1 and 6): they replace roc / ma
            let set = g("setting", 0.).round() as u8;
            let (roc_d, ma_d, up_k, down_k, stop) = match set { 1 => (13, 20, 3, 3, 0.13), 2 => (13, 20, 3, 5, 0.15), 3 => (8, 20, 0, 5, 0.15), _ => (ni("roc", 20.), ni("ma", 5.), 0, 0, 0.) };
            let n = roc_d;
            let roc: Vec<f64> = (0..c.len()).map(|i| if i >= n { c[i] / c[i - n] } else { f64::NAN }).collect();
            let st = state(&roc, &sma(&roc, ma_d));
            let (_, adx) = crate::connors::dmi(x.r, 14);
            let lvl = g("adx", 18.);
            let run_of = |i: usize, k: usize, d: f64| i >= k && (i - k + 1..=i).all(|j| d * (adx[j] - adx[j - 1]) > 0.);
            for i in start..=to {
                if stop > 0. { if let Some(t) = cur.as_ref() {
                    let level = t.legs[0].px * (1. - stop);
                    if x.l[i] <= level { let t = cur.take().unwrap(); close(t, i, x.o[i].min(level), i, "stop", &mut out); continue; }
                } }
                let cross = matches!((st[i], st[i - 1]), (Some(a), Some(b)) if a != b);
                if cross && st[i] == Some(1) { if cur.is_none() && adx[i] > lvl && run_of(i, up_k, 1.) { cur = Some(trade(1., i, c[i], "close", i)); } }
                // the printed settings also need ADX falling, on the cross or later while the ROC stays below
                else if st[i] == Some(-1) && (if down_k == 0 { cross } else { run_of(i, down_k, -1.) }) {
                    if let Some(t) = cur.take() { close(t, i, c[i], i, "ROC crossed below its average", &mut out); }
                }
            }
        }
        "fgitc_trin21" => {
            let Some(t) = x.series("TRIN") else { return Some(out) };
            for i in start.max(20)..to {
                let w = &t[i - 20..=i];
                if !w.iter().all(|v| v.is_finite()) { continue; }
                let avg = w.iter().sum::<f64>() / 21.;
                let d = if avg > 1.25 { 1. } else if avg < 1. { -1. } else { continue };
                if cur.as_ref().is_some_and(|p| p.dir == d) { continue; }
                if let Some(p) = cur.take() { close(p, i + 1, x.o[i + 1], i, "opposite TRIN signal", &mut out); }
                cur = Some(trade(d, i + 1, x.o[i + 1], "open", i));
            }
        }
        "fgsmc_max_pain" => {
            use crate::options as opt;
            let Some(chain) = x.options else { return Some(out) };
            let (days, dist) = (ni("days", 4.), g("dist", 0.) / 100.);
            let mut i = start;
            while i <= to {
                let today = opt::ymd(&x.r[i].date);
                let day = chain.day(&x.r[i - 1].date); // open interest of the day before
                let Some(e) = opt::expiries(&day).into_iter().find(|&e| opt::ltd(x, e) >= today) else { i += 1; continue };
                let Some(d) = opt::last_day(x, e).filter(|&d| d == i + days) else { i += 1; continue };
                let oi: Vec<(bool, f64, f64)> = day.iter().filter(|q| q.expiry == e && q.oi > 0.).map(|q| (q.put, q.strike, q.oi)).collect();
                let Some(pain) = max_pain(&oi) else { i += 1; continue };
                if (pain - c[i]).abs() <= dist * c[i] { i += 1; continue; }
                let mut t = trade(if pain > c[i] { 1. } else { -1. }, i, c[i], "close", i);
                if d <= to { close(t, d, c[d], d, &format!("expiry day close (max pain strike {pain})"), &mut out); }
                else { t.open = true; t.exit_i = to; t.exit_px = c[to]; out.push(t); }
                i = d + 1;
            }
        }
        "fgtofd_putvol" => {
            let Some(chain) = x.options else { return Some(out) };
            let mode1 = g("mode", 0.) >= 0.5;
            let lead = from.saturating_sub(40);
            let (mut pv, mut pc) = (vec![f64::NAN; c.len()], vec![f64::NAN; c.len()]);
            for i in lead..=to {
                let (mut put, mut call) = (0., 0.);
                for q in chain.day(&x.r[i].date) { if q.volume > 0. { if q.put { put += q.volume } else { call += q.volume } } }
                if put > 0. { pv[i] = put; if call > 0. { pc[i] = put / call; } }
            }
            let mean = |v: &[f64], i: usize, n: usize| if i + 1 >= n { v[i + 1 - n..=i].iter().sum::<f64>() / n as f64 } else { f64::NAN };
            let pc5: Vec<f64> = (0..=to).map(|i| mean(&pc, i, 5)).collect();
            for i in start..=to {
                if let Some(t) = cur.take() {
                    let done = if mode1 { i - t.signal_i >= 10 } else { pv[i] / mean(&pv, i, 10) < g("lo", 0.6) };
                    if done { close(t, i, c[i], i, if mode1 { "10 days held" } else { "put volume indicator below the low line" }, &mut out); }
                    else { cur = Some(t); }
                    continue;
                }
                let buy = if mode1 {
                    let m = mean(&pc5, i, 21);
                    let sd = if i >= 20 { (pc5[i - 20..=i].iter().map(|v| (v - m).powi(2)).sum::<f64>() / 21.).sqrt() } else { f64::NAN };
                    pc5[i] > m + sd
                } else { pv[i] / mean(&pv, i, 10) > g("hi", 1.8) };
                if buy { cur = Some(trade(1., i, c[i], "close", i)); }
            }
        }
        "fgtofd_roc34" => {
            let roc = |n: usize| -> Vec<f64> { (0..c.len()).map(|i| if i >= n { c[i] / c[i - n] } else { f64::NAN }).collect() };
            let (r34, r21) = (roc(34), roc(21));
            let slow = state(&r34, &sma(&r34, 13));
            let fast13 = state(&r21, &sma(&r21, 13));
            let fast8 = state(&r21, &sma(&r21, 8));
            let stop_f = 1. - g("stop", 15.) / 100.;
            for i in start..=to {
                if let Some(t) = cur.take() {
                    let sp = t.legs[0].px * stop_f;
                    if l[i] <= sp { close(t, i, o[i].min(sp), i, "15% stop", &mut out); }
                    else if fast8[i] == Some(-1) && fast8[i - 1] == Some(1) { close(t, i, c[i], i, "21-day ROC crossed below its 8-day average", &mut out); }
                    else { cur = Some(t); }
                    continue;
                }
                if slow[i] == Some(1) && slow[i - 1] == Some(-1) && fast13[i] == Some(1) { cur = Some(trade(1., i, c[i], "close", i)); }
            }
        }
        "fgitc_qqqvol" => {
            let v = vol(x);
            let tg = g("target", 3.5) / 100.;
            for i in start.max(2)..=to {
                if let Some(t) = cur.take() {
                    let tp = t.legs[0].px * (1. + tg);
                    if h[i] >= tp { close(t, i, o[i].max(tp), i, "3.5% target", &mut out); continue; }
                    if c[i] > c[i - 1] && v[i] < v[i - 1] && v[i - 1] < v[i - 2] { close(t, i, c[i], i, "rise on falling volume", &mut out); continue; }
                    cur = Some(t); continue;
                }
                if c[i] > c[i - 1] && v[i] > v[i - 1] && v[i - 1] > v[i - 2] { cur = Some(trade(1., i, c[i], "close", i)); }
            }
        }
        "fgitc_ema1020" => {
            let (es, el) = (ema(c, ni("s", 10.)), ema(c, ni("l", 20.)));
            let st = state(&es, &el);
            let stop_f = 1. - g("stop", 15.) / 100.;
            let mut pend_entry: Option<usize> = None; // signal bar
            let mut pend_exit: Option<usize> = None;
            for i in start..=to {
                if let (Some(s), true) = (pend_exit.take(), cur.is_some()) { close(cur.take().unwrap(), i, o[i], s, "next open after the exit signal", &mut out); }
                if let Some(s) = pend_entry.take() { cur = Some(trade(1., i, o[i], "open", s)); }
                if let Some(t) = cur.take() {
                    let sp = t.legs[0].px * stop_f;
                    if l[i] <= sp { close(t, i, o[i].min(sp), i, "15% stop", &mut out); }
                    else {
                        let down = matches!((st[i], st[i - 1]), (Some(-1), Some(1)));
                        if (c[i] < es[i] && c[i - 1] < es[i - 1]) || down { if i < to { pend_exit = Some(i); } }
                        cur = Some(t);
                    }
                    continue;
                }
                if matches!((st[i], st[i - 1]), (Some(1), Some(-1))) && i < to { pend_entry = Some(i); }
            }
        }
        "fgitsm_volspike" => {
            let v = vol(x);
            let (mult, av) = (g("mult", 3.), sma(&v, ni("n", 30.)));
            let mut lv: Option<(f64, f64)> = None;
            for i in start..=to {
                if let Some(t) = cur.take() {
                    let (sh, sl) = lv.unwrap();
                    if t.dir > 0. && l[i] < sl { close(t, i, o[i].min(sl), i, "spike-day low broken", &mut out); lv = None; }
                    else if t.dir < 0. && h[i] > sh { close(t, i, o[i].max(sh), i, "spike-day high broken", &mut out); lv = None; }
                    else { cur = Some(t); }
                    continue;
                }
                if let Some((sh, sl)) = lv {
                    if c[i] > sh { cur = Some(trade(1., i, c[i], "close", i)); continue; }
                    if c[i] < sl { cur = Some(trade(-1., i, c[i], "close", i)); continue; }
                }
                if av[i].is_finite() && v[i] > mult * av[i] { lv = Some((h[i], l[i])); }
            }
        }
        "fgsmc_ma50_200" | "fgtofd_ema20_50" => {
            let nx = id == "fgtofd_ema20_50";
            let (short, env, weekly) = (nx && g("short", 0.) >= 0.5, nx && g("envelope", 0.) >= 0.5, nx && g("weekly", 0.) >= 0.5);
            let lens = if nx { 0 } else { g("lens", 0.).round() as u8 };
            let maxloss = if nx { 0. } else { g("stop", 0.) / 100. };
            let st = if lens > 0 {
                // "the 5 passes above the 10, and then the 10 passes above the 200": the middle average's cross of the 200 signals
                let (a, b, l) = if lens == 1 { (sma(c, 5), sma(c, 10), sma(c, 200)) } else { (sma(c, 10), sma(c, 50), sma(c, 200)) };
                let mut s = None;
                (0..c.len()).map(|i| {
                    if i > 0 && l[i - 1].is_finite() {
                        s = s.or(Some(-1));
                        if b[i] > l[i] && b[i - 1] <= l[i - 1] && a[i] > b[i] { s = Some(1); }
                        if b[i] < l[i] && b[i - 1] >= l[i - 1] && a[i] < b[i] { s = Some(-1); }
                    }
                    s
                }).collect()
            } else if !nx { state(&sma(c, ni("s", 50.)), &sma(c, ni("l", 200.))) } else if !weekly { state(&ema(c, ni("s", 20.)), &ema(c, ni("l", 50.))) } else {
                // state of the last completed week, changing on that week's last session
                let (w, last) = super::btp::weekly(x.r);
                let wc: Vec<f64> = w.iter().map(|r| r.close).collect();
                let ws = state(&ema(&wc, ni("s", 20.)), &ema(&wc, ni("l", 50.)));
                let (mut k, mut s) = (0, None);
                (0..c.len()).map(|i| { if k < last.len() && last[k] == i { s = ws[k]; k += 1; } s }).collect()
            };
            let mid = sma(c, 25);
            let (mut stop, mut pending) = (f64::NAN, false);
            for i in start..=to {
                if let Some(t) = cur.take() {
                    let d = t.dir;
                    if pending { close(t, i, o[i], i - 1, "5% envelope band crossed · next open", &mut out); }
                    else if weekly && (if d > 0. { l[i] <= stop } else { h[i] >= stop }) { close(t, i, if d > 0. { o[i].min(stop) } else { o[i].max(stop) }, i, "3% stop from the crossover close", &mut out); }
                    else { cur = Some(t); }
                }
                pending = false;
                if maxloss > 0. && cur.as_ref().is_some_and(|t| c[i] <= t.legs[0].px * (1. - maxloss)) { close(cur.take().unwrap(), i, c[i], i, "loss cut from the buy price", &mut out); }
                if env && cur.as_ref().map_or(false, |t| t.dir > 0.) {
                    let (up, dn) = (|j: usize| c[j] > mid[j] * 1.05, |j: usize| c[j] < mid[j] * 0.95);
                    pending = (up(i) && !up(i - 1)) || (dn(i) && !dn(i - 1));
                }
                if !matches!((st[i], st[i - 1]), (Some(a), Some(b)) if a != b) { continue; }
                if nx && i == to { continue; }
                let (fi, px, kind) = if nx { (i + 1, o[i + 1], "open") } else { (i, c[i], "close") };
                let d = if st[i] == Some(1) { 1. } else { -1. };
                if let Some(t) = cur.take() {
                    close(t, fi, px, i, if d < 0. { "short average crossed below the long" } else { "short average crossed above the long" }, &mut out);
                }
                pending = false;
                if d > 0. || short { cur = Some(trade(d, fi, px, kind, i)); stop = c[i] * (1. - 0.03 * d); }
            }
        }
        "fgsmc_trin_extreme" | "fgsmc_seven_down" | "fgsmc_capitulation" | "fgsmc_accumulation" | "fgsmc_obv_range" | "fgsmc_rsi_extreme" => { // lane K1 (R4 #1192)
            let n = c.len();
            let trin = if id == "fgsmc_trin_extreme" { let Some(t) = x.series("TRIN") else { return Some(out) }; Some(t) } else { None };
            let v: Vec<f64> = x.r.iter().map(|r| r.volume.unwrap_or(f64::NAN)).collect();
            let mut obv = vec![0.; n];
            for i in 1..n { obv[i] = obv[i - 1] + if c[i] > c[i - 1] { v[i] } else if c[i] < c[i - 1] { -v[i] } else { 0. }; }
            let rs = crate::connors::rsi(c, ni("n", 14.));
            let (days, ma, hold, look, swing) = (ni("days", 7.), ni("ma", 20.), ni("hold", 20.), ni("n", 20.), ni("s", 5.));
            let avg = sma(c, ma);
            let (mut run, mut hi, mut lo) = (0usize, f64::NAN, f64::NAN);
            for i in 1..to {
                run = if c[i] < c[i - 1] { run + 1 } else { 0 };
                // +1 buy, -1 sell (close the long; the RSI card also sells short)
                let sig: i8 = match id {
                    "fgsmc_trin_extreme" => { let t = trin.as_ref().unwrap()[i]; if t >= g("buy", 1.5) { 1 } else if t <= g("sell", 0.35) { -1 } else { 0 } }
                    "fgsmc_seven_down" => if cur.is_some() { if c[i] >= avg[i] { -1 } else { 0 } } else if run >= days { 1 } else { 0 },
                    "fgsmc_capitulation" => if i > 20 && c[i - 1] < c[i - 21] && v[i] >= g("mult", 3.) * v[i - 1] && v[i - 1] > 0. { 1 } else { 0 },
                    "fgsmc_accumulation" => if i >= 50 && v[i] >= g("mult", 2.) * v[i - 50..i].iter().sum::<f64>() / 50. && (c[i] / c[i - 1] - 1.).abs() <= g("move", 0.5) / 100. { 1 } else { 0 },
                    "fgsmc_obv_range" => if i < look { 0 } else {
                        let w = &c[i + 1 - look..=i];
                        let (mn, mx) = w.iter().fold((f64::MAX, f64::MIN), |a, &z| (a.0.min(z), a.1.max(z)));
                        if mx / mn - 1. > g("range", 10.) / 100. { 0 } else if obv[i] > obv[i - look] { 1 } else if obv[i] < obv[i - look] { -1 } else { 0 }
                    },
                    _ => {
                        if i >= 2 * swing {
                            let (j, w) = (i - swing, &rs[i - 2 * swing..=i]);
                            if w.iter().all(|z| z.is_finite()) {
                                if w.iter().filter(|&&z| z >= rs[j]).count() == 1 { hi = rs[j]; }
                                if w.iter().filter(|&&z| z <= rs[j]).count() == 1 { lo = rs[j]; }
                            }
                        }
                        if rs[i] > hi && rs[i - 1] <= hi { 1 } else if rs[i] < lo && rs[i - 1] >= lo { -1 } else { 0 }
                    }
                };
                if i < from { continue; }
                let timed = matches!(id, "fgsmc_capitulation" | "fgsmc_accumulation");
                if timed && cur.as_ref().is_some_and(|t| i >= t.legs[0].i + hold) { close(cur.take().unwrap(), i, c[i], i, "held the set number of days", &mut out); continue; }
                let both = id == "fgsmc_rsi_extreme";
                if sig == -1 && cur.as_ref().is_some_and(|t| t.dir > 0.) { close(cur.take().unwrap(), i + 1, o[i + 1], i, "exit signal · next open", &mut out); }
                else if sig == 1 && cur.as_ref().is_some_and(|t| t.dir < 0.) { close(cur.take().unwrap(), i + 1, o[i + 1], i, "exit signal · next open", &mut out); }
                if cur.is_none() && (sig == 1 || (both && sig == -1)) { cur = Some(trade(sig as f64, i + 1, o[i + 1], "open", i)); }
            }
        }
        "fgsmc_dca" => {
            let buys: Vec<usize> = (from..=to).filter(|&i| i > 0 && x.r[i].date[..7] != x.r[i - 1].date[..7]).collect();
            cur = super::jbsmsw::accumulate(x, &buys);
        }
        "fgsmc_util_yield" => { // lane K1 (R4 #1192)
            let Some(y) = x.series("DGS30") else { return Some(out) };
            let n = ni("n", 20.);
            // a bond-market holiday keeps the last print (at most five bars old); a longer hole has no yield
            let at = |j: usize| (j.saturating_sub(5)..=j).rev().map(|k| y[k]).find(|v| v.is_finite()).unwrap_or(f64::NAN);
            for i in from.max(n + 1)..to {
                let d = at(i - 1) - at(i - 1 - n);
                if cur.is_none() && d < 0. { cur = Some(trade(1., i + 1, o[i + 1], "open", i)); }
                else if (d > 0. || d.is_nan()) && cur.is_some() { close(cur.take().unwrap(), i + 1, o[i + 1], i, "yield no longer falling · next open", &mut out); }
            }
        }
        "fgsmc_mom60" | "fgsmc_day30" => { // lane K1 (R4 #1192)
            let day = id == "fgsmc_day30";
            let (back, move_, hold) = if day { (1, g("move", 30.) / 100., ni("hold", 5.)) } else { (60, g("move", 20.) / 100., ni("hold", 60.)) };
            let v = vol(x);
            for i in from.max(if day { 50 } else { 60 })..=to {
                if cur.as_ref().is_some_and(|t| i >= t.legs[0].i + hold) { close(cur.take().unwrap(), i, c[i], i, "held the set number of days", &mut out); continue; }
                if cur.is_some() || i == to { continue; }
                let ch = c[i] / c[i - back] - 1.;
                if day && !(v[i] >= g("mult", 2.) * v[i - 50..i].iter().sum::<f64>() / 50.) { continue; }
                let d = if day { if ch > move_ { 1. } else if ch < -move_ { -1. } else { continue } } else if ch >= move_ { 1. } else if ch <= -move_ { -1. } else { continue };
                cur = Some(trade(d, i + 1, o[i + 1], "open", i));
            }
        }
        "fgsmc_stoch_pullback" => { // lane K1 (R4 #1192)
            let (n, recent) = (ni("n", 14.), ni("recent", 63.));
            let k: Vec<f64> = (0..c.len()).map(|i| {
                if i + 1 < n { return f64::NAN; }
                let (hh, ll) = (h[i + 1 - n..=i].iter().fold(f64::MIN, |a, &z| a.max(z)), l[i + 1 - n..=i].iter().fold(f64::MAX, |a, &z| a.min(z)));
                if hh > ll { 100. * (c[i] - ll) / (hh - ll) } else { f64::NAN }
            }).collect();
            let d: Vec<f64> = (0..c.len()).map(|i| if i >= 2 { (k[i] + k[i - 1] + k[i - 2]) / 3. } else { f64::NAN }).collect();
            let ma = sma(c, 200);
            // above by more than float noise, so that an exact tie (%K = %D, %K = 20) counts as a tie
            let gt = |a: f64, b: f64| a > b + 1e-9;
            let mut support = f64::NAN;
            for i in from.max(251)..to {
                if cur.is_some() {
                    let why = if c[i] < support { "closed below the entry support · next open" } else if gt(d[i], k[i]) && d[i - 1].is_finite() && !gt(d[i - 1], k[i - 1]) && gt(k[i - 1], 80.) { "stochastics turned down · next open" } else { continue };
                    close(cur.take().unwrap(), i + 1, o[i + 1], i, why, &mut out);
                    continue;
                }
                if !(gt(k[i], d[i]) && d[i - 1].is_finite() && !gt(k[i - 1], d[i - 1]) && gt(20., k[i - 1])) { continue; }
                // the latest bar holding the 52-week high
                let j = (i - 251..=i).fold(i - 251, |a, z| if h[z] >= h[a] { z } else { a });
                if j == i || i - j > recent || !(j..=i).all(|z| c[z] > ma[z]) { continue; }
                support = l[j + 1..=i].iter().fold(f64::MAX, |a, &z| a.min(z));
                cur = Some(trade(1., i + 1, o[i + 1], "open", i));
            }
        }
        "fgsmc_nasdaq_share" => { // lane K1 (R4 #1192)
            let (Some(nq), Some(ny)) = (x.series("NASDAQ_VOL"), x.series("NYSE_VOL")) else { return Some(out) };
            let r: Vec<f64> = (0..c.len()).map(|i| nq[i] / ny[i]).collect();
            // mean of the days that have both volumes, at least 40 of the last 50
            let avg = |i: usize| { let w: Vec<f64> = r[i + 1 - 50..=i].iter().copied().filter(|z| z.is_finite()).collect(); if w.len() >= 40 { w.iter().sum::<f64>() / w.len() as f64 } else { f64::NAN } };
            let rise = 1. + g("rise", 20.) / 100.;
            for i in from.max(49 + 252)..to {
                let (now, then) = (avg(i), avg(i - 252));
                let calm = now.is_finite() && then.is_finite() && now < then * rise;
                if cur.is_none() && calm { cur = Some(trade(1., i + 1, o[i + 1], "open", i)); }
                else if cur.is_some() && !calm { close(cur.take().unwrap(), i + 1, o[i + 1], i, "Nasdaq share rising · next open", &mut out); }
            }
        }
        "fgsmc_premium_ratio" => { // lane K4 (R4 #1192 row 2839)
            use crate::options::{self as opt, Contract};
            let Some(chain) = x.options else { return Some(out) };
            let level = g("level", 1.0);
            let mut w = opt::Window::new(chain, x, 1);
            for i in from..=to {
                let today = opt::ymd(&x.r[i].date);
                let day = w.at(i);
                let Some(e) = opt::expiries(day).into_iter().find(|&e| opt::day_no(e) - opt::day_no(today) >= 7) else { continue };
                let Some(k) = opt::nearest(&opt::strikes(day, e, false), c[i]) else { continue };
                let px = |put| opt::find(day, Contract { expiry: e, put, strike: k }).and_then(|q| q.fill_close());
                let (Some(call), Some(put)) = (px(false), px(true)) else { continue };
                let dear = put > call * level;
                if cur.is_none() && dear && i < to { cur = Some(trade(1., i, c[i], "close", i)); }
                else if !dear { if let Some(t) = cur.take() { close(t, i, c[i], i, "put no dearer than the call", &mut out); } }
            }
        }
        "fgsmc_vix" => { // lane K75 (R4 #279 (3))
            let Some(v) = x.series(if g("src", 0.) >= 0.5 || super::tselhs::india(x) { "VIX.Close" } else { "VXO_OHLC.Close" }) else { return Some(vec![]) };
            let (buy, sell) = (g("buy", 30.), g("sell", 20.));
            for i in from..to {
                if cur.is_none() && v[i] > buy { cur = Some(trade(1., i + 1, o[i + 1], "open", i)); }
                else if cur.is_some() && v[i] < sell { close(cur.take().unwrap(), i + 1, o[i + 1], i, "VIX closed below 20 · next open", &mut out); }
            }
        }
        _ => return None,
    }
    if let Some(mut t) = cur { t.exit_i = to; t.exit_px = c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
    Some(out)
}

/// Ch.16 call butterfly on the instrument's own chain (R4 #1056, lane K4).
pub fn option_positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> {
    use crate::options::{self as opt, Contract, Exit};
    if matches!(id, "fgsmc_short_option" | "fgsmc_covered_put" | "fgsmc_iv_hv") { return Some(held_to_expiry(id, x, from, to, p)); }
    if id != "fgtofd_butterfly" { return None; }
    let Some(chain) = x.options else { return Some(Err(crate::books::oiss::NO_CHAIN.into())) };
    let mut w = opt::Window::new(chain, x, 64);
    let adx = crate::connors::dmi(x.r, 14).1;
    let avg = |i: usize, n: usize| x.c[i + 1 - n..=i].iter().sum::<f64>() / n as f64;
    let flat = |i: usize, n: usize| (avg(i, n) / avg(i - 5, n) - 1.).abs() < 0.01;
    let mut out = Vec::new();
    let mut i = from.max(35);
    while i <= to {
        if !(adx[i] < 20. && adx[i] < adx[i - 1] && flat(i, 20) && flat(i, 30)) { i += 1; continue; }
        let today = opt::ymd(&x.r[i].date);
        let day = w.at(i).to_vec();
        let Some(e) = opt::expiries(&day).into_iter().find(|&e| e / 100 > today / 100) else { i += 1; continue };
        let ks = opt::strikes(&day, e, false);
        let Some(body) = opt::nearest(&ks, x.c[i]) else { i += 1; continue };
        let (Some(lo), Some(hi)) = (opt::nearest(&ks, body - 0.03 * x.c[i]), opt::nearest(&ks, body + 0.03 * x.c[i])) else { i += 1; continue };
        if !(lo < body && body < hi) { i += 1; continue; }
        let legs = [(lo, 1.0), (body, -1.0), (body, -1.0), (hi, 1.0)].map(|(strike, q)| (Contract { expiry: e, put: false, strike }, q));
        let px0: Vec<f64> = legs.iter().filter_map(|l| opt::find(&day, l.0).and_then(|q| q.fill_close())).collect();
        if px0.len() != 4 { i += 1; continue; }
        let end = opt::last_day(x, e);
        let res: Vec<_> = legs.iter().zip(&px0).map(|(&(c, q), &p0)| opt::follow(&mut w, x, c, q, i, p0, to,
            &mut |k| end.is_some_and(|d| k + 1 >= d).then(|| (Exit::Close, "day before expiry".to_string())))).collect();
        let j = res.iter().map(|r| r.0).max().unwrap_or(i);
        let pnl: Vec<f64> = (i..=j).map(|b| res.iter().map(|r| r.1[(b - i).min(r.1.len() - 1)]).sum()).collect();
        let traded = opt::traded(&px0.iter().zip(&res).zip(&legs).map(|((&p0, r), l)| (p0, l.1, &r.1[..])).collect::<Vec<_>>());
        let open = res.iter().any(|r| r.3);
        out.push(opt::Pos { dir: 1.0, s0: x.c[i], entry_i: i, exit_i: j, pnl, open, traded,
            reason: format!("{} · {lo}/{body}/{hi} call butterfly exp {e} bought {} for {:.2} · {}", res[1].2, x.r[i].date, px0[0] - px0[1] - px0[2] + px0[3], res[1].4.text()) });
        if open { break; }
        i = j.max(i + 1);
    }
    Some(Ok(out))
}

/// Implied volatility of the at-the-money straddle (Brenner-Subrahmanyam: exact enough at the money), None when it did not trade.
pub(crate) fn atm_iv(day: &[crate::options::Q], s: f64, e: u32, years: f64) -> Option<(f64, f64, f64, f64)> {
    use crate::options::{self as opt, Contract};
    let k = opt::nearest(&opt::strikes(day, e, false), s)?;
    let px = |put| opt::find(day, Contract { expiry: e, put, strike: k }).and_then(|q| q.fill_close());
    let (c, p) = (px(false)?, px(true)?);
    (years > 0.0).then(|| ((c + p) / (0.7979 * s * years.sqrt()), k, c, p))
}

/// Fontanills option cards (R4 #1192), one position at a time, each leg held to its expiry (real option prices).
fn held_to_expiry(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Result<Vec<crate::options::Pos>, String> {
    use crate::options::{self as opt, Contract};
    let Some(chain) = x.options else { return Err(crate::books::oiss::NO_CHAIN.into()) };
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (side, otm, ma, n) = (g("side", 0.), g("otm", 0.) / 100., g("ma", 50.) as usize, g("hv", 20.) as usize);
    let (long, by_range) = (g("long", 0.) >= 0.5, g("measure", 0.) >= 0.5);
    let days = |i: usize, e: u32| opt::day_no(opt::ltd(x, e)) - opt::day_no(opt::ymd(&x.r[i].date));
    let pick_expiry = |i: usize, day: &[crate::options::Q]| {
        let v = opt::expiries(day);
        if long { v.into_iter().rev().find(|&e| days(i, e) >= 7) } else { v.into_iter().find(|&e| (7..45).contains(&days(i, e))) }
    };
    let adx = if long { crate::connors::dmi(x.r, 14).1 } else { vec![] };
    let hv = |i: usize| {
        if i < n { return f64::NAN; }
        let r: Vec<f64> = (i + 1 - n..=i).map(|k| (x.c[k] / x.c[k - 1]).ln()).collect();
        let m = r.iter().sum::<f64>() / n as f64;
        (r.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / (n as f64 - 1.) * 252.).sqrt()
    };
    // implied volatility of every bar, only for the one-year-range measure
    let mut series = Vec::new();
    if by_range && id == "fgsmc_iv_hv" {
        let mut w = opt::Window::new(chain, x, 1);
        series = vec![f64::NAN; to + 1];
        for i in from.saturating_sub(252)..=to {
            let day = w.at(i);
            if let Some(e) = pick_expiry(i, day) { if let Some(v) = atm_iv(day, x.c[i], e, days(i, e) as f64 / 365.) { series[i] = v.0; } }
        }
    }
    let mut w = opt::Window::new(chain, x, 64);
    let mut out = Vec::new();
    let mut i = from.max(ma).max(n);
    while i <= to {
        let day = w.at(i).to_vec();
        let above = ma > 0 && x.c[i] > x.c[i + 1 - ma..=i].iter().sum::<f64>() / ma as f64;
        let below = ma > 0 && x.c[i] < x.c[i + 1 - ma..=i].iter().sum::<f64>() / ma as f64;
        let Some(e) = pick_expiry(i, &day) else { i += 1; continue };
        // (contract, quantity) of each option leg
        let strike = |put: bool| {
            let ks = opt::strikes(&day, e, put);
            if put { ks.into_iter().rev().find(|k| *k <= x.c[i] * (1. - otm)) } else { ks.into_iter().find(|k| *k >= x.c[i] * (1. + otm)) }
        };
        let (legs, label): (Vec<(Contract, f64)>, String) = match id {
            "fgsmc_short_option" => {
                let put = side >= 0.5;
                if (put && below) || (!put && above) { i += 1; continue; }
                let Some(k) = strike(put) else { i += 1; continue };
                (vec![(Contract { expiry: e, put, strike: k }, -1.0)], format!("sold {k} {} exp {e}", if put { "put" } else { "call" }))
            }
            "fgsmc_covered_put" => {
                if above { i += 1; continue; }
                let Some(k) = strike(true) else { i += 1; continue };
                (vec![(Contract { expiry: e, put: true, strike: k }, -1.0)], format!("short the underlying at {:.2}, sold {k} put exp {e}", x.c[i]))
            }
            _ => {
                if long && !(adx[i] < 20.) { i += 1; continue; }
                let Some((iv, k, ..)) = atm_iv(&day, x.c[i], e, days(i, e) as f64 / 365.) else { i += 1; continue };
                let base = if by_range {
                    let v: Vec<f64> = series[i.saturating_sub(251)..=i].iter().copied().filter(|v| v.is_finite()).collect();
                    if v.len() < 200 { f64::NAN } else { (v.iter().copied().fold(f64::MAX, f64::min) + v.iter().copied().fold(f64::MIN, f64::max)) / 2. }
                } else { hv(i) };
                let q = if iv > base && side != 1. { -1.0 } else if iv < base && side != 0. { 1.0 } else { i += 1; continue };
                ([false, true].map(|put| (Contract { expiry: e, put, strike: k }, q)).to_vec(),
                 format!("{} {k} straddle exp {e}, implied {:.1}% against {:.1}%", if q < 0. { "sold" } else { "bought" }, iv * 100., base * 100.))
            }
        };
        let px0: Vec<f64> = legs.iter().filter_map(|l| opt::find(&day, l.0).and_then(|q| q.fill_close())).collect();
        if px0.len() != legs.len() { i += 1; continue; }
        let res: Vec<_> = legs.iter().zip(&px0).map(|(&(c, q), &p0)| opt::follow(&mut w, x, c, q, i, p0, to,
            &mut |_| None)).collect();
        let j = res.iter().map(|r| r.0).max().unwrap_or(i);
        let mut pnl: Vec<f64> = (i..=j).map(|b| res.iter().map(|r| r.1[(b - i).min(r.1.len() - 1)]).sum()).collect();
        let mut traded = opt::traded(&px0.iter().zip(&res).zip(&legs).map(|((&p0, r), l)| (p0, l.1, &r.1[..])).collect::<Vec<_>>());
        let short_stock = id == "fgsmc_covered_put";
        if short_stock {
            for (k, v) in pnl.iter_mut().enumerate() { *v -= x.c[i + k] - x.c[i]; }
            traded = [traded[0] + x.c[i], traded[1] + x.c[j]];
        }
        let open = res.iter().any(|r| r.3);
        // +1 when the position gains as the underlying rises; a straddle counts as long
        let dir = match id { "fgsmc_covered_put" => -1.0, "fgsmc_short_option" => if side >= 0.5 { 1.0 } else { -1.0 }, _ => 1.0 };
        out.push(opt::Pos { dir, s0: x.c[i], entry_i: i, exit_i: j, pnl, open, traded,
            reason: format!("{} · {label} for {:.2} on {} · {}", res[0].2, px0.iter().sum::<f64>(), x.r[i].date, res[0].4.text()) });
        if open || j == i { break; }
        i = j;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn max_pain_is_the_cheapest_strike_for_the_writers() {
        assert_eq!(max_pain(&[(false, 90., 10.), (false, 100., 50.), (true, 100., 50.), (true, 110., 10.)]), Some(100.));
        assert_eq!(max_pain(&[(false, 90., 100.), (true, 110., 1.)]), Some(90.));
        assert_eq!(max_pain(&[]), None);
    }
    #[test]
    fn implied_volatility_comes_from_the_straddle_price() {
        let q = |put| crate::options::Q { expiry: 20200221, put, strike: 100., us: true, open: f64::NAN, high: f64::NAN, close: f64::NAN, settle: f64::NAN, bid: 1.9, ask: 2.1, volume: 5., oi: 0. };
        let (iv, k, c, p) = atm_iv(&[q(false), q(true)], 100., 20200221, 0.25).unwrap();
        assert_eq!((k, c, p), (100., 2., 2.));
        assert!((iv - 4. / (0.7979 * 100. * 0.5)).abs() < 1e-12);
        assert!(atm_iv(&[q(false)], 100., 20200221, 0.25).is_none());
    }
    #[test]
    fn catalogue_admits_exactly_the_reviewed_ids() {
        let live: Vec<_> = catalogue().into_iter().filter(|d| d.status == Status::Live && !crate::books::rotation::is_rotation(d.id)).map(|d| d.id).collect();
        assert_eq!(live, REVIEWED);
    }
    #[test]
    fn k1_fgsmc_seven_down_capitulation_and_rsi() {
        let mk = |cl: &[f64], vol: &[f64]| -> Vec<crate::Row> { cl.iter().enumerate().map(|(i, &c)| crate::Row { ticker: "SPY".into(), date: format!("2020-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: c, high: c + 1., low: c - 1., close: c, volume: Some(vol.get(i).copied().unwrap_or(100.)) }).collect() };
        let go = |id: &str, r: &[crate::Row], p: &[(&str, f64)]| run(id, &Ctx::new(r, r, &[]), 0, r.len() - 1, &p.iter().map(|&(k, v)| (k.to_string(), v)).collect()).unwrap();
        // seven down closes from day 1, buy day 8 open; day 9 closes above the 5-day average, sell day 10 open
        let r = mk(&[100., 99., 98., 97., 96., 95., 94., 93., 92., 99., 101., 101.], &[]);
        let t = go("fgsmc_seven_down", &r, &[("ma", 5.)]);
        assert_eq!(t.iter().map(|z| (z.legs[0].i, z.exit_i, z.open)).collect::<Vec<_>>(), vec![(8, 10, false)]);
        // falling 25 days, volume triples on day 22: buy day 23, out at the close 3 days later
        let cl: Vec<f64> = (0..30).map(|i| 200. - i as f64).collect();
        let mut vol = vec![100.; 30]; vol[22] = 300.;
        let t = go("fgsmc_capitulation", &mk(&cl, &vol), &[("hold", 3.)]);
        assert_eq!(t.iter().map(|z| (z.legs[0].i, z.exit_i)).collect::<Vec<_>>(), vec![(23, 26)]);
        // an RSI swing high and low, then each passed once: stop and reverse
        let t = go("fgsmc_rsi_extreme", &mk(&[10., 11., 10., 11., 14., 15., 13., 12., 13., 14., 18., 20., 14., 10., 8., 8.], &[]), &[("n", 2.), ("s", 2.)]);
        assert!(!t.is_empty() && t.windows(2).all(|w| w[0].dir != w[1].dir && w[0].exit_i == w[1].legs[0].i));
    }
    #[test]
    fn k1_fgsmc_batch2() {
        let mk = |cl: &[f64], vol: &[f64]| -> Vec<crate::Row> { cl.iter().enumerate().map(|(i, &c)| crate::Row { ticker: "SPY".into(), date: format!("{}-{:02}-{:02}", 2000 + i / 336, 1 + i / 28 % 12, 1 + i % 28), open: c, high: c + 1., low: c - 1., close: c, volume: Some(vol.get(i).copied().unwrap_or(100.)) }).collect() };
        let pm = |p: &[(&str, f64)]| -> Params { p.iter().map(|&(k, v)| (k.to_string(), v)).collect() };
        let ix = |t: &[Trade]| t.iter().map(|z| (z.legs[0].i, z.exit_i, z.dir)).collect::<Vec<_>>();
        // one purchase on the first bar of each month, never sold
        let r = mk(&[100.; 60], &[]);
        let t = run("fgsmc_dca", &Ctx::new(&r, &r, &[]), 0, 59, &Params::new()).unwrap();
        assert_eq!(t[0].legs.iter().map(|l| l.i).collect::<Vec<_>>(), vec![28, 56]);
        // yield falls into bar 3 and rises into bar 5: in at the bar-5 open (yield read one day late), out at the bar-7 open
        let r = mk(&[10.; 10], &[]);
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert("DGS30".into(), vec![5., 5., 5., 4., 4., 6., 6., 6., 6., 6.]);
        assert_eq!(ix(&run("fgsmc_util_yield", &x, 0, 9, &pm(&[("n", 2.)])).unwrap())[0], (5, 7, 1.));
        // one day up 40% on triple volume
        let mut cl = vec![10.; 60]; for i in 52..60 { cl[i] = 14.; }
        let mut vol = vec![100.; 60]; vol[52] = 300.;
        let r = mk(&cl, &vol);
        assert_eq!(ix(&run("fgsmc_day30", &Ctx::new(&r, &r, &[]), 0, 59, &pm(&[("hold", 3.)])).unwrap()), vec![(53, 56, 1.)]);
        // 20% in 60 days
        let mut cl = vec![10.; 70]; for i in 62..70 { cl[i] = 13.; }
        let r = mk(&cl, &[]);
        assert_eq!(ix(&run("fgsmc_mom60", &Ctx::new(&r, &r, &[]), 0, 69, &pm(&[("hold", 3.)])).unwrap())[0], (63, 66, 1.));
        // rising trend, new high, dip, turn up from oversold: buy; the later close below the dip's low sells
        let mut cl: Vec<f64> = (0..300).map(|i| 100. + i as f64).collect();
        cl.extend([390., 381., 372., 363., 366., 370., 350., 349.]);
        let r = mk(&cl, &[]);
        let t = run("fgsmc_stoch_pullback", &Ctx::new(&r, &r, &[]), 0, cl.len() - 1, &Params::new()).unwrap();
        assert_eq!(ix(&t), vec![(305, 307, 1.)]);
        // 5% loss cut on the 50/200 card
        let cl = [10., 10., 10., 10., 9., 12., 13., 12., 11., 11.];
        let r = mk(&cl, &[]);
        let t = run("fgsmc_ma50_200", &Ctx::new(&r, &r, &[]), 0, 9, &pm(&[("s", 2.), ("l", 4.), ("stop", 5.)])).unwrap();
        assert_eq!((t[0].exit_px, t[0].reason.as_str()), (11., "loss cut from the buy price"));
        // Nasdaq volume share jumps: out at the next open
        let r = mk(&[10.; 400], &[]);
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert("NYSE_VOL".into(), vec![100.; 400]);
        x.extra.insert("NASDAQ_VOL".into(), (0..400).map(|i| if i < 350 { 50. } else { 90. }).collect());
        let t = run("fgsmc_nasdaq_share", &x, 0, 399, &Params::new()).unwrap();
        assert!(t.len() == 1 && t[0].legs[0].i == 302 && !t[0].open, "{:?}", ix(&t));
    }
    #[test]
    fn vix_30_buy_20_out_next_open() {
        // lane K75: VXO closes 25, 31 (buy day 2 open), 35 (held), 19 (sell day 4 open), 32 on the window's last bar (no fill)
        let r: Vec<crate::Row> = (0..6).map(|i| crate::Row { ticker: "SPY".into(), date: format!("2020-01-{:02}", i + 1), open: 100. + i as f64, high: 110., low: 90., close: 101. + i as f64, volume: None }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert("VXO_OHLC.Close".into(), vec![25., 31., 35., 19., 22., 32.]);
        let t = run("fgsmc_vix", &x, 0, 5, &Params::new()).unwrap();
        assert_eq!(t.iter().map(|z| (z.legs[0].i, z.legs[0].px, z.exit_i, z.exit_px, z.open)).collect::<Vec<_>>(), vec![(2, 102., 4, 104., false)]);
        x.extra.insert("VIX.Close".into(), vec![31., 25., 25., 25., 25., 25.]);
        let v = run("fgsmc_vix", &x, 0, 5, &[("src".to_string(), 1.)].into_iter().collect()).unwrap();
        assert_eq!((v.len(), v[0].legs[0].i, v[0].open), (1, 1, true));
    }
}

// Instrument admission: Fontanills 2026-10-24 block, moved from instrument_policy.rs on 31 Oct 2026 (lane ST).
// Admission only for the module REVIEWED lists (authors/fontanills/admission/SOURCE-CONTRACT.md); kept in one block to merge.
// Runs on actual indices, ETFs and stocks, US and India (index_etf_or_stock, nifty50 basket, declared application).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| matches!(def.book,"fgitc"|"fgitsm"|"fgsmc"|"fgtofd") && (crate::books::fontanills::reviewed(def.id)) && !matches!(def.id,"fgsmc_dca"|"fgsmc_util_yield"|"fgsmc_mom60"|"fgsmc_day30"|"fgsmc_stoch_pullback"),
    label: "Fontanills and Gentile show these rules on SPY, the S&P 500, QQQQ, DIA, XLF and US stocks; other index, ETF and stock runs (US and India) are a declared application, not the authors' test.",
    basis: "George A. Fontanills and Tom Gentile: The Index Trading Course (2006) Volex bands, ROC/ADX momentum, QQQQ volume and 10/20 EMA systems (p.162-188, 321-323); Interactive Technical Trading Seminar manual Reverse VolEx and volume-spike systems (Ch.10, 12); The Stock Market Course 50/200 crossover (p.257); Trading Options For Dummies 20/50 EMA crossover (p.100-101); reviewed in authors/fontanills/admission/SOURCE-CONTRACT.md with independent chronological ledgers. Band-day, fill, ADX length and EMA start are declared readings; one unit, no pyramiding. Cash-index shorts are hypothetical exposure.",
};
