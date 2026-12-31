//! Howard B. Bandy, "Quantitative Technical Analysis: An Integrated Approach to Trading System Development and Trading Management" (Blue Owl Press 2014), Ch.7 "Model Development -
//! Indicator-Based", Figures 7.8-7.9 (printed p.218-219; research share copy, text layer, catalogue row D010832). Book id `bqta`. The z-score model: z = (close - mean) / standard deviation
//! over a 5-day sequence with a simple moving average; buy at the close when z crosses downward through -1.1; sell at the close when z crosses upward through 1.2; long only. The book's
//! RSI model (Figures 7.6-7.7, lambda 0.47, buy below 16, sell above 56; card bqta_rsi, 18 Dec 2026) is coded as a second card; the PIR and DIPR models are not coded here. Lane K3 (14 Dec 2026). Reference authors/conv-1123/K3/bqta_ref.py.
use crate::connors::{atr, rsi, sma, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "bqta";
const ID: &str = "bqta_zscore";
const RSI_ID: &str = "bqta_rsi";
const PIR_ID: &str = "bqta_pir";
const DPO_ID: &str = "bqta_dpo";

const NOTE: &str = "[3 counted unstated choices (R4 #339/#400)] The book shows the model on XLF (13 years: 241 trades, 69% winners, average gain 0.95%, 6.7 days held, total profit $22,823) and reports it profitable on 460 of the S&P 500 stocks; those figures cannot be reproduced here (XLF and the S&P 500 constituents are not in the vault), so the run is on the NSE Nifty 50 stocks. (1) The standard deviation of the 5 closes is the population form (divide by 5), as AmiBroker's StDev computes it; the sample form is not used. (2) 'Crosses' is the AmiBroker Cross(): buy on the bar where z is below -1.1 and the bar before it was at or above -1.1; sell where z is above 1.2 and the bar before it was at or below 1.2; a flat 5-day window (zero deviation) gives no signal. (3) Fills are at the close of the signal bar (BuyPrice = SellPrice = Close, no trade delay); a position held at the last bar is marked at that close. One position, long only, no costs here (the book charges $0.005 a share).";

const RSI_NOTE: &str = "[3 counted unstated choices (R4 #339/#400)] Printed (Ch.7, Figure 7.6 listing p.216, summary p.217): the custom exponential RSI with lambda 0.47, buy at the close when it crosses downward through 16, sell at the close when it crosses upward through 56 (RSISellLevel = RSIBuyLevel + 40), long only, BuyPrice = SellPrice = Close. The book shows the model on XLF (13 years: 223 trades, 72% winners, average gain 0.75%, 3.8 days held, profit $16,797) and profitable on 432 of the S&P 500 stocks; XLF and the constituents are not in the vault, so the run is on the NSE Nifty 50 stocks and no match is claimed. Unstated: (1) 'Cross' is the AmiBroker Cross(): buy on the bar where RSI is below 16 and the bar before was at or above 16, sell where RSI is above 56 and the bar before was at or below 56; (2) the smoothed moves start from the first price of the series as the listing initialises them (UpMoveSm = p), so the first bars of a run depend on the series start and the first bar has no RSI; (3) fills at the signal-bar close, a position held at the last bar is marked at that close, no costs (the book charges $0.005 a share). The z-score, PIR and DIPR models of the chapter are separate cards or not coded.";

const PIR_NOTE: &str = "[3 counted unstated choices (R4 #339/#400)] Printed (Ch.7, Figure 7.10 listing pp.220-221 and summary p.221): position-in-range of the close within the last 10 closes, buy at the close when it crosses downward through 10, sell at the close when it crosses upward through 46 (pirSellLevel = pirBuyLevel + 36), long only, BuyPrice = SellPrice = Close. The book shows XLF over 13 years (201 trades, 72% winners, average gain 0.85%, 5.6 days held) and profitable on 49 of the 50 list stocks; XLF and the constituents are not in the vault, so the run is on Nifty 50 stocks and no match is claimed. Unstated: (1) AmiBroker Cross() semantics (buy where PIR is below 10 and the bar before was at or above 10, sell where above 46 and the bar before at or below 46); (2) a flat 10-day range (high = low) gives no signal; (3) fills at the signal-bar close, a position held at the last bar is marked at that close, no costs (the book charges $0.005 a share).";
const DPO_NOTE: &str = "[3 counted unstated choices (R4 #339/#400)] Printed (Ch.7, Figure 7.12 listing pp.222-223 and summary p.223): DPO = the close above or below its 15-day simple average as a fraction of the average, PIRDPO its position within its own 29-day range, buy at the close when PIRDPO crosses downward through 15, sell at the close when it crosses upward through 28 or on the 9th day of the trade, long only. The book shows XLF over 13 years (173 trades, 77% winners, average gain 1.19%, 3.9 days held) and profitable on 50 of 50 list stocks; XLF and the constituents are not in the vault, so the run is on Nifty 50 stocks and no match is claimed. Unstated: (1) AmiBroker Cross() semantics; (2) the 9-day exit is the listing's BarsSince(Buy) >= 9 on the raw buy signal array, so a new buy signal while in the trade restarts the count (the listing, not the summary's 'ninth day of the trade', is followed; counted reading); (3) the PIR of DPO uses the 29 bars ending at the signal bar, a flat range gives no signal, and fills are at the signal-bar close with no costs.";

const CH_NOTE_RSI2: &str = "[0 counted unstated choices] Program 2.1 (p.75) is complete: levels 36/36, 9-bar limit counted from the last raw buy signal (BarsSince), fills at the close, one position, long only. The book (p.67-69) tests major equity index ETFs over 1999-2011 and prints one of them, not named: 517 trades, about 0.25% a trade, about 77% winners. Option maxhold=0: no 9-bar limit (p.164-169). Option filter=200 (p.170): buy RSI(2) under 35 with the close above the average, sell above 36 or when the filter fails, no 9-bar limit. No costs.";
const CH_NOTE_MA200_RSI4: &str = "[0 counted unstated choices] The program (p.171) is complete; fills at the close, long only, no costs. The book prints 366 trades, 71% winners, average 0.48% on its test series. Option filter=0: the second program (p.173), no average filter and sell level 24.";
const CH_NOTE_ONEPCT: &str = "[2 counted unstated choices (R4 #339/#400)] (1) The entry level 36 is taken from p.164. (2) The two-bar limit: the exit is at the close of the second day after the entry day (p.68 does not count the entry day of a close entry as a day held; p.236 says AmiBroker counts it, which would be the first day after). The target is a limit order: filled at the open when it opens at or above. No costs. The book prints no result.";
const CH_NOTE_LOGIC_EXIT: &str = "[0 counted unstated choices] Both conditions are printed (p.232); fills at the close, long only, no costs. The book prints no result for it and offers it as an illustration.";
const CH_NOTE_TARGET: &str = "[0 counted unstated choices] The looping code (p.233-234) is followed: open above the target fills at the open, a high above it at the target, else the average cross at the close. The book calls it \"Not a good system\". Option hold=5: no target, exit on the average cross or at the close of the 5th bar counting the entry bar (p.235-237).";
const CH_NOTE_MAXLOSS: &str = "[0 counted unstated choices] The looping code (p.244-245) is followed. Its 2 cents of slippage are a cost and are not applied. The book says a maximum loss exit seldom improves performance and prints no result.";
const CH_NOTE_CHANDELIER: &str = "[0 counted unstated choices] The looping code (p.238-239) is followed: the stop is set on the entry bar from its high, works from the next bar (at the open when it opens below), and is never lowered; 2 cents of slippage are a cost and are not applied. The book prints no result.";
const CH_NOTE_PARABOLIC: &str = "[0 counted unstated choices] The looping code (p.241-242) is followed as printed: Accel starts at 0 once and is never reset for a new position (AccelInit is declared and not used), so after the first ten new highs of a run it stays at 0.05 and results depend on the From date. Option reset=1 starts every position at 0. 2 cents of slippage are not applied. The book prints no result.";
const CH_NOTE_DIFFUSION: &str = "[2 counted unstated choices (R4 #339/#400)] (1) The fixed list of nine stocks is the book's (AIG left out on purpose, p.225); the author himself warns that a fixed list of today's members is biased. (2) PercentRank counts the values of the 126 bars before today that are strictly below today's. The index starts with MET (April 2000) and ends with the stock data (September 2020); a position open then is closed on that day. The book prints 329 trades in 13 years, 66% winners, average 0.37%. No costs.";
const DIFF_STOCKS: [&str; 9] = ["BRK.B", "WFC", "JPM", "BAC", "C", "AXP", "USB", "GS", "MET"];
const CH_IDS: [(&str, &str, &str); 9] = [
    ("bqta_rsi2", "Bandy RSI(2) pullback", "RSI(2) falls through 36, exit through 36 or 9 bars"),
    ("bqta_ma200_rsi4", "Bandy 200-day filter RSI(4)", "RSI(4) falls through 23 above the 200-day average, exit 30"),
    ("bqta_onepct", "Bandy one percent target", "RSI(2) under 36, 1% target or 2 days"),
    ("bqta_logic_exit", "Bandy logic exit", "RSI(2) crosses 20, exit cross above MA5"),
    ("bqta_target", "Bandy profit target exit", "RSI(4) crosses 40, 0.5% target or MA20 cross"),
    ("bqta_maxloss", "Bandy maximum loss exit", "20-day close breakout, 10-day exit, 5% stop"),
    ("bqta_chandelier", "Bandy chandelier exit", "50/200 cross, 5 x ATR(10) trailing stop"),
    ("bqta_parabolic", "Bandy parabolic exit", "20-day cross, parabolic stop"),
    ("bqta_diffusion", "Bandy XLF diffusion index", "nine-stock RSI index, percent rank 31 / 49"),
];

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Bandy z-score model: buy when the 5-day z-score crosses down through -1.1, sell when it crosses up through 1.2", group: "Bandy · Quantitative Technical Analysis",
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0,
        rules: &[
            "F|\"Compute the z statistic using daily closing bars. Use a 5 day sequence, and simple moving average.\" (Figure 7.9 summary, p.219)",
            "E|\"Buy at the close of the daily bar when z-score crosses downward through -1.1. That is, buy when the close is 1.1 standard deviations below the mean, both of which are based on 5 days.\" (p.219)",
            "X|\"Sell at the close of the daily bar when the 5-day z-score crosses upward through 1.2.\" (p.219; listing Figure 7.8: Buy = Cross(zBuyLevel, z); Sell = Cross(z, zSellLevel); BuyPrice = SellPrice = Close)",
        ],
        notes: NOTE, claim: None },
    StrategyDef { id: RSI_ID, name: "Bandy RSI model: buy when the exponential RSI (lambda 0.47) crosses down through 16, sell when it crosses up through 56", group: "Bandy · Quantitative Technical Analysis",
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0,
        rules: &[
            "F|RSI_Custom(p, lambda): UpMove = max(p - p[1], 0), DnMove = max(p[1] - p, 0), each smoothed as sm[i] = lambda x move[i] + (1 - lambda) x sm[i-1] starting from the price itself; RSI = 100 x UpSm / (UpSm + DnSm), 0.5 when the denominator is not positive (Figure 7.6 listing, p.216)",
            "F|\"The value of lambda is 0.47. This corresponds to a lookback length of about 3.125 days when using a standard (not Wilder's) exponential moving average.\" (p.217)",
            "E|\"Buy at the close of the daily bar when RSI crosses downward through 16.\" (p.217; listing: Buy = Cross(RSIBuyLevel, RSI_C), BuyPrice = SellPrice = Close)",
            "X|\"Sell at the close of the daily bar when the RSI crosses upward through 56.\" (p.217; listing: RSISellLevel = RSIBuyLevel + 40)"],
        notes: RSI_NOTE, claim: None },
    StrategyDef { id: PIR_ID, name: "Bandy PIR model: buy when the 10-day position-in-range crosses down through 10, sell when it crosses up through 46", group: "Bandy · Quantitative Technical Analysis",
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0,
        rules: &[
            "F|PIR(p, lookback) = 100 x (p - LLV(p, lookback)) / (HHV(p, lookback) - LLV(p, lookback)), the position of the close in the range of the last 10 closes (Figure 7.10 listing, p.220; \"The indicator computed by this code is unsmoothed\")",
            "E|\"Buy at the close of the daily bar when PIR crosses downward through 10.\" (p.221; listing: Buy = Cross(pirBuyLevel, pp))",
            "X|\"Sell at the close of the daily bar when the PIR crosses upward through 46.\" (p.221; pirSellLevel = pirBuyLevel + 36)"],
        notes: PIR_NOTE, claim: None },
    StrategyDef { id: DPO_ID, name: "Bandy DPO model: buy when the position-in-range of the 15-day detrended price crosses down through 15, sell above 28 or on the 9th day", group: "Bandy · Quantitative Technical Analysis",
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0,
        rules: &[
            "F|DPO = (C - MA(C, 15)) / MA(C, 15), the percentage the close is above or below its 15-day simple average; PIRDPO = PIR(DPO, 29), its position within its own 29-day range (Figure 7.12 listing, p.222-223)",
            "E|\"Buy at the close of the daily bar when PIR of DPO crosses downward through 15.\" (p.223; listing: Buy = Cross(pirBuyLevel, PIRDPO))",
            "X|\"Sell at the close of the daily bar when the PIR of DPO crosses upward through 28 or on the 9th day of the trade.\" (p.223; listing: Sell = BarsSince(Buy) >= HoldDays OR Cross(PIRDPO, pirSellLevel), HoldDays 9, pirSellLevel = pirBuyLevel + 13)"],
        notes: DPO_NOTE, claim: None },
    StrategyDef { id: "bqta_rsi2", name: "Bandy RSI(2) pullback: buy when RSI(2) falls through 36, sell when it rises through 36 or after 9 bars", group: "Bandy · Quantitative Technical Analysis", dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0,
        rules: &[
            "E|\"The system enters a long position when RSI2 falls through a level of 36\" (p.67; Program 2.1 p.75: Buy = Cross(BuyLevel, RSI2), at the close)",
            "X|\"and exits when RSI2 rises through a level of 36.\" (p.67; listing: Sell = Cross(RSI2, SellLevel) OR BarsSince(Buy) >= MaxHold, MaxHold = 9)"],
        notes: CH_NOTE_RSI2, claim: None },
    StrategyDef { id: "bqta_ma200_rsi4", name: "Bandy 200-day filter system: buy when RSI(4) falls through 23 above the 200-day average, sell above 30 or when the filter fails", group: "Bandy · Quantitative Technical Analysis", dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0,
        rules: &[
            "E|Buy = Cross(23, RSI(4)) AND C >= MA(C, 200), at the close (program 200Day_MA_Filter, p.171)",
            "X|Sell = Cross(RSI(4), 30) OR NOT (C >= MA(C, 200)), at the close (p.171; 30 = buy level 23 + increment 7)"],
        notes: CH_NOTE_MA200_RSI4, claim: None },
    StrategyDef { id: "bqta_onepct", name: "Bandy one percent target: buy RSI(2) under 36, take 1% profit, else exit at the close of the second day", group: "Bandy · Quantitative Technical Analysis", dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0,
        rules: &[
            "E|Buy when RSI(2) is under 36, at the close (p.161; level from p.164)",
            "X|\"We will take a 1% profit at our first opportunity, exiting market-on-close of the second day if the profit target has not been met.\" (p.161)"],
        notes: CH_NOTE_ONEPCT, claim: None },
    StrategyDef { id: "bqta_logic_exit", name: "Bandy logic exit: buy when RSI(2) crosses down through 20, sell when the close crosses above its 5-day average", group: "Bandy · Quantitative Technical Analysis", dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0,
        rules: &[
            "E|Buy = Cross(20, RSIa(C, 2)), at the close (p.232)",
            "X|Sell = Cross(C, MA(C, 5)), at the close (p.232)"],
        notes: CH_NOTE_LOGIC_EXIT, claim: None },
    StrategyDef { id: "bqta_target", name: "Bandy profit target exit: buy when RSI(4) crosses down through 40, sell at 0.5% profit or a cross above the 20-day average", group: "Bandy · Quantitative Technical Analysis", dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0,
        rules: &[
            "E|Buy = Cross(40, RSIa(C, 4)), at the close (program ProfitExit, p.233)",
            "X|Limit order 0.5% above the entry (at the open when it opens above), else Cross(C, MA(C, 20)) at the close (p.232-233)"],
        notes: CH_NOTE_TARGET, claim: None },
    StrategyDef { id: "bqta_maxloss", name: "Bandy maximum loss exit: buy a close above the prior 20-day high close, sell below the prior 10-day low close or 5% stop", group: "Bandy · Quantitative Technical Analysis", dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0,
        rules: &[
            "E|Buy = C > Ref(HHV(C, 20), -1), at the close (p.244)",
            "X|Sell = C < Ref(LLV(C, 10), -1) at the close; stop at (1 - 5%) x the entry close, at the open when it opens below (p.244-245)"],
        notes: CH_NOTE_MAXLOSS, claim: None },
    StrategyDef { id: "bqta_chandelier", name: "Bandy chandelier exit: buy the 50/200-day golden cross, exit on the death cross or 5 x ATR(10) below the highest high", group: "Bandy · Quantitative Technical Analysis", dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0,
        rules: &[
            "E|Buy = Cross(MA(C, 50), MA(C, 200)), at the close (p.238)",
            "X|Trailing stop = highest high since entry - 5 x ATR(10), never lowered, from the next bar; or Cross(MA(C, 200), MA(C, 50)) at the close (p.238-239)"],
        notes: CH_NOTE_CHANDELIER, claim: None },
    StrategyDef { id: "bqta_parabolic", name: "Bandy parabolic exit: buy a close crossing above the 20-day average, exit on a parabolic stop or the 50/200 death cross", group: "Bandy · Quantitative Technical Analysis", dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0,
        rules: &[
            "E|Buy = Cross(MA(C, 1), MA(C, 20)), at the close (p.241)",
            "X|Stop starts at LLV(L, 10) of the entry bar, moves by Accel x (high in trade - stop), Accel +0.005 on each new high, maximum 0.05; or Cross(MA(C, 200), MA(C, 50)) at the close (p.241-242)"],
        notes: CH_NOTE_PARABOLIC, claim: None },
    StrategyDef { id: "bqta_diffusion", name: "Bandy diffusion index of nine XLF stocks: buy XLF when its 126-day percent rank falls through 31, sell above 49", group: "Bandy · Quantitative Technical Analysis", dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["PAIR.BRK.B.Close", "PAIR.WFC.Close", "PAIR.JPM.Close", "PAIR.BAC.Close", "PAIR.C.Close", "PAIR.AXP.Close", "PAIR.USB.Close", "PAIR.GS.Close", "PAIR.MET.Close"], book: BOOK, session: 0,
        rules: &[
            "F|Index = sum of RSI(2) of BRK.B, WFC, JPM, BAC, C, AXP, USB, GS and MET; DIPR = PercentRank(index, 126) (program listings p.226-227)",
            "E|\"Buy at the close of the daily bar when DIPR crosses downward through 31.\" (p.228)",
            "X|\"Sell at the close of the daily bar when the DIPR crosses upward through 49.\" (p.228)"],
        notes: CH_NOTE_DIFFUSION, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id { ID => Some(("bqta", "Bandy z-score model", "5-day z-score, buy below -1.1, sell above 1.2")), RSI_ID => Some(("bqta_rsi", "Bandy RSI model", "RSI lambda 0.47, buy below 16, sell above 56")), PIR_ID => Some(("bqta_pir", "Bandy PIR model", "10-day position in range, buy below 10, sell above 46")), DPO_ID => Some(("bqta_dpo", "Bandy DPO model", "PIR of DPO(15) over 29 days, buy below 15, sell above 28 or 9 days")), _ => CH_IDS.iter().find(|t| t.0 == id).map(|&(i, n, d)| (i, n, d)) }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    if id == RSI_ID { return Some(vec![p("lambda", "Smoothing weight lambda (printed 0.47)", 0.47, 0.1, 0.9, 0.01), p("buy", "Buy level (printed 16)", 16., 1., 50., 1.), p("sell", "Sell level (printed 56 = buy + 40)", 56., 20., 99., 1.)]); }
    if id == PIR_ID { return Some(vec![p("lookback", "Lookback days (printed 10)", 10., 2., 50., 1.), p("buy", "Buy level (printed 10)", 10., 1., 50., 1.), p("sell", "Sell level (printed 46 = buy + 36)", 46., 20., 99., 1.)]); }
    if id == DPO_ID { return Some(vec![p("ma", "Average length (printed 15)", 15., 2., 50., 1.), p("lookback", "PIR lookback of the DPO (printed 29)", 29., 2., 50., 1.), p("buy", "Buy level (printed 15)", 15., 1., 50., 1.), p("sell", "Sell level (printed 28 = buy + 13)", 28., 5., 99., 1.), p("hold", "Hold days (printed 9)", 9., 1., 70., 1.)]); }
    match id {
        "bqta_rsi2" => return Some(vec![p("buy", "Buy level (printed 36)", 36., 1., 60., 1.), p("sell", "Sell level (printed 36)", 36., 5., 99., 1.), p("maxhold", "Sell after bars (printed 9; 0 = no limit, p.164)", 9., 0., 70., 1.), p("filter", "0 = off; 200 = p.170 filter form (buy under 35 above the average, sell over 36 or filter fails)", 0., 0., 400., 200.)]),
        "bqta_ma200_rsi4" => return Some(vec![p("buy", "Buy level (printed 23)", 23., 1., 60., 1.), p("sell", "Sell level (printed 30)", 30., 5., 99., 1.), p("filter", "Average length (printed 200; 0 = no filter, sell at 24, p.173)", 200., 0., 400., 200.)]),
        "bqta_onepct" => return Some(vec![p("buy", "RSI(2) under (printed 36)", 36., 1., 60., 1.), p("target", "Profit target % (printed 1)", 1., 0.1, 10., 0.1), p("hold", "Exit on the close of day (printed 2)", 2., 1., 20., 1.)]),
        "bqta_logic_exit" => return Some(vec![p("buy", "Buy level (printed 20)", 20., 1., 60., 1.), p("ma", "Exit average (printed 5)", 5., 2., 50., 1.)]),
        "bqta_target" => return Some(vec![p("buy", "Buy level (printed 40)", 40., 1., 60., 1.), p("target", "Profit target % (printed 0.5)", 0.5, 0.1, 10., 0.1), p("ma", "Exit average (printed 20)", 20., 2., 100., 1.), p("hold", "0 = profit target; 5 = no target, exit after 5 bars (p.236)", 0., 0., 20., 1.)]),
        "bqta_maxloss" => return Some(vec![p("hi", "Entry high closes (printed 20)", 20., 2., 100., 1.), p("lo", "Exit low closes (printed 10)", 10., 2., 100., 1.), p("loss", "Stop % under entry (printed 5)", 5., 1., 50., 1.)]),
        "bqta_chandelier" => return Some(vec![p("mult", "ATR multiple (printed 5)", 5., 1., 10., 0.5), p("atr", "ATR length (printed 10)", 10., 2., 50., 1.)]),
        "bqta_parabolic" => return Some(vec![p("reset", "0 = Accel never reset (as printed); 1 = reset each trade", 0., 0., 1., 1.)]),
        "bqta_diffusion" => return Some(vec![p("buy", "Buy level (printed 31)", 31., 1., 99., 1.), p("inc", "Sell level above buy (printed 18)", 18., 0., 50., 1.), p("rank", "PercentRank days (printed 126)", 126., 20., 260., 1.)]),
        _ => {}
    }
    if id != ID { return None; }
    Some(vec![p("n", "Lookback days (printed 5)", 5., 2., 20., 1.), p("buy", "Buy level (printed -1.1)", -1.1, -3., 0., 0.1), p("sell", "Sell level (printed 1.2 = buy + 2.3)", 1.2, 0., 3., 0.1)])
}

/// Bandy's RSI_Custom (Figure 7.6): smoothing of the up and down moves starts from the price itself (the AFL arrays are initialised to p)
fn rsi_custom(c: &[f64], lambda: f64) -> Vec<f64> {
    let (mut up, mut dn) = (c.to_vec(), c.to_vec());
    let mut out = vec![f64::NAN; c.len()];
    for i in 1..c.len() {
        up[i] = lambda * (c[i] - c[i - 1]).max(0.) + (1. - lambda) * up[i - 1];
        dn[i] = lambda * (c[i - 1] - c[i]).max(0.) + (1. - lambda) * dn[i - 1];
        let den = up[i] + dn[i];
        out[i] = 100. * if den <= 0. { 0.5 } else { up[i] / den };
    }
    out
}

/// Bandy's PIR (Figure 7.10): 100 x (p - LLV) / (HHV - LLV) over the last `look` values ending at the bar; NaN while the window is short, holds a NaN or is flat
fn pir_series(p: &[f64], look: usize) -> Vec<f64> {
    (0..p.len()).map(|t| {
        if t + 1 < look { return f64::NAN; }
        let w = &p[t + 1 - look..=t];
        if w.iter().any(|v| !v.is_finite()) { return f64::NAN; }
        let (hh, ll) = (w.iter().cloned().fold(f64::MIN, f64::max), w.iter().cloned().fold(f64::MAX, f64::min));
        if hh > ll { 100. * (p[t] - ll) / (hh - ll) } else { f64::NAN }
    }).collect()
}

/// PercentRank as AmiBroker's: the share of the `n` values before today that are strictly below today's
fn percent_rank(v: &[f64], n: usize) -> Vec<f64> {
    (0..v.len()).map(|t| {
        if t < n || v[t - n..=t].iter().any(|x| !x.is_finite()) { return f64::NAN; }
        100. * v[t - n..t].iter().filter(|x| **x < v[t]).count() as f64 / n as f64
    }).collect()
}

/// RSI(2) of a stock on its own bars (the series is NaN where the stock has no bar)
fn rsi_own(s: &[f64]) -> Vec<f64> {
    let at: Vec<usize> = (0..s.len()).filter(|&i| s[i].is_finite()).collect();
    let r = rsi(&at.iter().map(|&i| s[i]).collect::<Vec<_>>(), 2);
    let mut out = vec![f64::NAN; s.len()];
    for (k, &i) in at.iter().enumerate() { out[i] = r[k]; }
    out
}

/// The Ch.2, Ch.6 and diffusion programs: one long position, buy at the close; while long, first the open, then the range (stop, target), then the close condition
fn chapters(id: &str, x: &Ctx, from: usize, mut to: usize, p: &Params) -> Vec<Trade> {
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let n = c.len();
    let nan = || vec![f64::NAN; n];
    let down = |v: &[f64], t: usize, lv: f64| t > 0 && v[t] < lv && v[t - 1] >= lv;
    let up = |v: &[f64], t: usize, lv: f64| t > 0 && v[t] > lv && v[t - 1] <= lv;
    let over = |a: &[f64], b: &[f64], t: usize| t > 0 && a[t] > b[t] && a[t - 1] <= b[t - 1];
    let (mut fast, mut slow, mut r, mut ex) = (nan(), nan(), nan(), nan());
    let lv = g("buy", match id { "bqta_ma200_rsi4" => 23., "bqta_logic_exit" => 20., "bqta_target" => 40., "bqta_diffusion" => 31., _ => 36. });
    let filter = g("filter", if id == "bqta_ma200_rsi4" { 200. } else { 0. }).max(0.) as usize;
    match id {
        "bqta_rsi2" | "bqta_onepct" => { r = rsi(c, 2); if filter > 0 { slow = sma(c, filter); } }
        "bqta_logic_exit" => { r = rsi(c, 2); fast = sma(c, g("ma", 5.) as usize); }
        "bqta_ma200_rsi4" => { r = rsi(c, 4); if filter > 0 { slow = sma(c, filter); } }
        "bqta_target" => { r = rsi(c, 4); fast = sma(c, g("ma", 20.) as usize); }
        "bqta_chandelier" => { fast = sma(c, 50); slow = sma(c, 200); ex = atr(x.r, g("atr", 10.) as usize); }
        "bqta_parabolic" => { fast = sma(c, 50); slow = sma(c, 200); ex = sma(c, 20); }
        "bqta_diffusion" => {
            let parts: Vec<Vec<f64>> = DIFF_STOCKS.iter().map(|s| x.series(&crate::books::vanvliet::pair_key(s)).map_or_else(nan, |v| rsi_own(&v[..]))).collect();
            let index: Vec<f64> = (0..n).map(|t| parts.iter().map(|v| v[t]).sum()).collect();
            r = percent_rank(&index, g("rank", 126.).max(2.) as usize);
            // the stock data ends before the fund's: nothing is decided after the last day of the index
            if let Some(last) = r.iter().rposition(|v| v.is_finite()) { to = to.min(last); }
        }
        _ => {}
    }
    let (maxhold, hold) = (g("maxhold", 9.) as usize, g("hold", if id == "bqta_onepct" { 2. } else { 0. }) as usize);
    let ch = |t: usize, k: usize, high: bool| -> f64 { // extreme close of the k bars before t
        if t < k { return f64::NAN; }
        c[t - k..t].iter().cloned().fold(if high { f64::MIN } else { f64::MAX }, if high { f64::max } else { f64::min })
    };
    let buy = |t: usize| -> bool {
        match id {
            "bqta_rsi2" if filter > 0 => r[t] < 35. && c[t] > slow[t],
            "bqta_rsi2" | "bqta_logic_exit" | "bqta_target" | "bqta_diffusion" => down(&r, t, lv),
            "bqta_ma200_rsi4" => down(&r, t, lv) && (filter == 0 || c[t] >= slow[t]),
            "bqta_onepct" => r[t] < lv,
            "bqta_maxloss" => c[t] > ch(t, g("hi", 20.) as usize, true),
            "bqta_chandelier" => over(&fast, &slow, t) && ex[t].is_finite(),
            "bqta_parabolic" => over(c, &ex, t) && t >= 9,
            _ => false,
        }
    };
    let mut out: Vec<Trade> = Vec::new();
    let mut pos: Option<(usize, f64, f64)> = None; // entry bar, stop, highest high in the trade
    let (mut accel, mut last_buy) = (0f64, 0usize);
    for t in from..=to {
        let b = buy(t);
        if b { last_buy = t; }
        let Some((e, stop, hi)) = pos else {
            if b {
                let stop = match id {
                    "bqta_maxloss" => c[t] * (1. - g("loss", 5.) / 100.),
                    "bqta_chandelier" => h[t] - g("mult", 5.) * ex[t],
                    "bqta_parabolic" => l[t - 9..=t].iter().cloned().fold(f64::MAX, f64::min),
                    _ => f64::NAN,
                };
                if id == "bqta_parabolic" && g("reset", 0.) >= 1. { accel = 0.; }
                pos = Some((t, stop, h[t]));
            }
            continue;
        };
        let target = match id { "bqta_onepct" => c[e] * (1. + g("target", 1.) / 100.), "bqta_target" if hold == 0 => c[e] * (1. + g("target", 0.5) / 100.), _ => f64::NAN };
        let stop_name = match id { "bqta_maxloss" => "maximum loss stop", "bqta_chandelier" => "chandelier trailing stop", _ => "parabolic trailing stop" };
        // AmiBroker's profit stop (p.161) fills on touching; the printed loop of p.233 needs a price above the target
        let hit = |px: f64| if id == "bqta_onepct" { px >= target - 1e-9 } else { px > target };
        let by_close = || -> Option<&'static str> {
            match id {
                "bqta_rsi2" if filter > 0 => (r[t] > 36. || !(c[t] > slow[t])).then_some("RSI above 36 or filter fails"),
                "bqta_rsi2" => if up(&r, t, g("sell", 36.)) { Some("RSI crosses up through the sell level") } else { (maxhold > 0 && t - last_buy >= maxhold).then_some("bar limit reached") },
                "bqta_ma200_rsi4" => if up(&r, t, if filter == 0 { lv + 1. } else { g("sell", 30.) }) { Some("RSI crosses up through the sell level") } else { (filter > 0 && !(c[t] >= slow[t])).then_some("close below the average") },
                "bqta_onepct" => (t - e >= hold).then_some("close of the holding period"),
                "bqta_logic_exit" => over(c, &fast, t).then_some("close crosses above the average"),
                "bqta_target" => if over(c, &fast, t) { Some("close crosses above the average") } else { (hold > 0 && t - e + 1 >= hold).then_some("holding period ends") },
                "bqta_maxloss" => (c[t] < ch(t, g("lo", 10.) as usize, false)).then_some("close below the prior low closes"),
                "bqta_chandelier" | "bqta_parabolic" => over(&slow, &fast, t).then_some("50-day average crosses below the 200-day"),
                "bqta_diffusion" => up(&r, t, (lv + g("inc", 18.)).min(99.)).then_some("percent rank crosses up through the sell level"),
                _ => None,
            }
        };
        let done: Option<(f64, &str)> = if o[t] < stop { Some((o[t], stop_name)) }
            else if l[t] < stop { Some((stop, stop_name)) }
            else if hit(o[t]) { Some((o[t], "profit target")) }
            else if hit(h[t]) { Some((target, "profit target")) }
            else { by_close().map(|w| (c[t], w)).or_else(|| (id == "bqta_diffusion" && t == to && to + 1 < n && !r[to + 1].is_finite()).then_some((c[t], "the stock data ends"))) };
        if let Some((px, why)) = done {
            out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: t, exit_px: px, reason: why.into(), entry_kind: "close", signal_i: t, open: false, exits: vec![] });
            pos = None;
            continue;
        }
        let (mut stop, mut hi) = (stop, hi);
        if id == "bqta_chandelier" { hi = hi.max(h[t]); stop = stop.max(hi - g("mult", 5.) * ex[t]); }
        if id == "bqta_parabolic" {
            if h[t] > hi { hi = h[t]; accel = (accel + 0.005).min(0.05); }
            stop += accel * (hi - stop);
        }
        pos = Some((e, stop, hi));
    }
    if let Some((e, ..)) = pos { out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: to, open: true, exits: vec![] }); }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if CH_IDS.iter().any(|t| t.0 == id) && from < to && to < x.r.len() { return Some(chapters(id, x, from, to, p)); }
    if (id != ID && id != RSI_ID && id != PIR_ID && id != DPO_ID) || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    if id == PIR_ID || id == DPO_ID {
        let c = &x.c;
        let (lb, ls) = (g("buy", if id == PIR_ID { 10. } else { 15. }), g("sell", if id == PIR_ID { 46. } else { 28. }));
        let look = g("lookback", if id == PIR_ID { 10. } else { 29. }).max(2.) as usize;
        let hold = g("hold", 9.).max(1.) as usize;
        let src: Vec<f64> = if id == PIR_ID { c.clone() } else {
            let m = g("ma", 15.).max(2.) as usize;
            (0..c.len()).map(|t| if t + 1 >= m { let a = c[t + 1 - m..=t].iter().sum::<f64>() / m as f64; (c[t] - a) / a } else { f64::NAN }).collect() };
        let pir = pir_series(&src, look);
        let (mut out, mut pos): (Vec<Trade>, Option<usize>) = (Vec::new(), None);
        let mut last_buy: Option<usize> = None; // bar of the latest raw buy signal, as BarsSince(Buy) counts it
        for t in from.saturating_sub(1).max(1)..=to {
            let (v, vp) = (pir[t], pir[t - 1]);
            if !(v.is_finite() && vp.is_finite()) { continue; }
            let buy = v < lb && vp >= lb;
            if buy && t >= from { last_buy = Some(t); } // a signal before the window is not seen
            if t < from { continue; }
            match pos {
                None if buy => pos = Some(t),
                Some(e) if (id == DPO_ID && last_buy.is_some_and(|b| t - b >= hold)) || (v > ls && vp <= ls) => {
                    out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: t, exit_px: c[t], reason: if v > ls && vp <= ls { "position in range crosses up through the sell level".into() } else { "hold days reached".into() }, entry_kind: "close", signal_i: t, open: false, exits: vec![] });
                    pos = None;
                }
                _ => {}
            }
        }
        if let Some(e) = pos { out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: to, open: true, exits: vec![] }); }
        return Some(out);
    }
    if id == RSI_ID {
        let (lb, ls) = (g("buy", 16.), g("sell", 56.));
        // shortcut: the smoothing starts at the first bar of the loaded series, as the AFL does, so the first bars of a run depend on the history before `from`
        let r = rsi_custom(&x.c, g("lambda", 0.47));
        let (mut out, mut pos): (Vec<Trade>, Option<usize>) = (Vec::new(), None);
        for t in from.max(2)..=to {
            let (v, vp) = (r[t], r[t - 1]);
            match pos {
                None if v < lb && vp >= lb => pos = Some(t),
                Some(e) if v > ls && vp <= ls => {
                    out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: x.c[e], w: 1.0 }], exit_i: t, exit_px: x.c[t], reason: "RSI crosses up through the sell level".into(), entry_kind: "close", signal_i: t, open: false, exits: vec![] });
                    pos = None;
                }
                _ => {}
            }
        }
        if let Some(e) = pos { out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: x.c[e], w: 1.0 }], exit_i: to, exit_px: x.c[to], reason: "open".into(), entry_kind: "close", signal_i: to, open: true, exits: vec![] }); }
        return Some(out);
    }
    let (n, lb, ls) = (g("n", 5.).max(2.) as usize, g("buy", -1.1), g("sell", 1.2));
    let c = &x.c;
    let z = |t: usize| -> f64 {
        let w = &c[t + 1 - n..=t];
        let m = w.iter().sum::<f64>() / n as f64;
        let sd = (w.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / n as f64).sqrt();
        if sd > 0. { (c[t] - m) / sd } else { f64::NAN }
    };
    let mut out: Vec<Trade> = Vec::new();
    let mut pos: Option<usize> = None;
    let mut zp = f64::NAN;
    for t in from.saturating_sub(1).max(n - 1)..=to {
        let zt = z(t);
        if t >= from.max(n) && zt.is_finite() && zp.is_finite() {
            match pos {
                None if zt < lb && zp >= lb => pos = Some(t),
                Some(e) if zt > ls && zp <= ls => {
                    out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: t, exit_px: c[t], reason: "z crosses up through the sell level".into(), entry_kind: "close", signal_i: t, open: false, exits: vec![] });
                    pos = None;
                }
                _ => {}
            }
        }
        zp = zt;
    }
    if let Some(e) = pos { out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: to, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bqta_rsi_matches_a_hand_computation() {
        // closes 10, 11, 10: up = 10 -> 0.5*1 + 0.5*10 = 5.5, dn = 10 -> 5.0 -> RSI 100 x 5.5 / 10.5; then up 2.75, dn = 0.5*1 + 0.5*5 = 3.0
        let r = rsi_custom(&[10., 11., 10.], 0.5);
        assert!((r[1] - 100. * 5.5 / 10.5).abs() < 1e-9 && (r[2] - 100. * 2.75 / 5.75).abs() < 1e-9);
        let rr = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&rr, &rr, &[]);
        let t = run(RSI_ID, &x, 0, rr.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty() && t.iter().all(|t| t.exit_i >= t.legs[0].i));
    }
    #[test]
    fn bqta_pir_and_dpo_run() {
        let p = pir_series(&[1., 2., 3., 2., 2.], 3);
        assert!(p[0].is_nan() && p[1].is_nan() && (p[2] - 100.).abs() < 1e-9 && p[3].abs() < 1e-9 && p[4].abs() < 1e-9);
        assert!(pir_series(&[2., 2., 2.], 3)[2].is_nan(), "a flat range gives no signal");
        let rr = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&rr, &rr, &[]);
        for id in [PIR_ID, DPO_ID] { let t = run(id, &x, 0, rr.len() - 1, &Params::new()).unwrap(); assert!(!t.is_empty() && t.iter().all(|t| t.exit_i >= t.legs[0].i)); }
    }
    #[test]
    fn bqta_chapter_cards() {
        assert_eq!(percent_rank(&[1., 2., 3., 2.], 3)[3], 100. / 3.);
        let rr = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&rr, &rr, &[]);
        for (id, ..) in CH_IDS.iter().filter(|t| t.0 != "bqta_diffusion") {
            let t = run(id, &x, 0, rr.len() - 1, &Params::new()).unwrap();
            assert!(!t.is_empty() && t.iter().all(|t| t.exit_i >= t.legs[0].i && t.signal_i == t.exit_i), "{id}");
            if *id == "bqta_maxloss" { assert!(t.iter().filter(|t| t.reason == "maximum loss stop").all(|t| t.exit_px <= t.legs[0].px * 0.95 + 1e-9)); }
        }
    }
    #[test]
    fn bqta_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty() && t.iter().all(|t| t.exit_i >= t.legs[0].i));
    }
}
