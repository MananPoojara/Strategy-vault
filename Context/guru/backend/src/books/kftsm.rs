//! Perry J. Kaufman, New Trading Systems and Methods, 4th ed. (Wiley 2005, Books24x7 print, 942 PDF pages)
//! and its companion CD of TradeStation code (TSM4 CD/ChapterNN/TSM(S|F) *.txt). Page refs are PDF pages.
//! Catalogue Live denotes an implemented runner; live API admission requires a separate source review.
//! Seventeen methods reviewed 2026-10-13 have independent actual-data ledger checks. Defaults omitted
//! by the source, fill assumptions and instrument adaptations remain explicit, never source-study claims.
//! Review and independent oracles: library/kaufman/REVIEW-2026-10-13.md,
//! library/kaufman/REVIEW-2026-10-13-ADAPTIVE.md and their scripts/ directory.
use crate::connors::{rsi, sma, true_range, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

/// Admitted 2026-10-24 (authors/kaufman/admission/SOURCE-CONTRACT.md): independent ledgers, US and India, 0 mismatches.
pub const REVIEWED: &[&str] = &["kftsm_parabolic", "kftsm_donchian_4wk", "kftsm_moon", "kftsm_multi_tf", "kftsm_weekly_channel"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

pub const BOOK: &str = "kftsm";


/// Weekday trees of Kaufman 1987 (chance in % that the next day repeats Monday's direction), heap order: node k, same direction 2k, else 2k+1.
const WEEKDAY_TREES: [[u8; 15]; 17] = [
    [42, 42, 47, 53, 54, 50, 50, 49, 47, 54, 60, 57, 50, 64, 50], // 1 23 commodities 1976 (Fig 13-5)
    [50, 52, 46, 53, 48, 64, 49, 68, 47, 68, 58, 67, 33, 62, 61], // 2 cattle 1970-75 (Fig 13-6a)
    [45, 43, 50, 63, 62, 57, 55, 55, 39, 51, 52, 41, 57, 68, 39], // 3 cattle 1977-84 (Fig 13-6b)
    [43, 43, 47, 44, 62, 52, 45, 57, 67, 50, 56, 42, 23, 52, 46], // 4 metals 1976 (Fig A6-1)
    [40, 34, 44, 46, 54, 45, 48, 39, 29, 56, 60, 56, 67, 69, 54], // 5 grains and soybean complex 1976 (Fig A6-2)
    [51, 49, 46, 64, 45, 68, 47, 46, 48, 70, 31, 44, 50, 61, 46], // 6 cotton 1970-75 (Fig A6-3)
    [50, 38, 40, 42, 51, 54, 52, 55, 63, 52, 64, 53, 31, 43, 44], // 7 copper 1970-75 (Fig A6-4)
    [40, 46, 51, 42, 65, 52, 49, 42, 50, 59, 55, 58, 57, 56, 61], // 8 cocoa 1970-75 (Fig A6-5)
    [44, 40, 60, 58, 51, 49, 42, 62, 42, 69, 42, 49, 44, 54, 48], // 9 soybeans 1977-84 (Fig A6-6)
    [48, 56, 57, 55, 59, 51, 45, 75, 50, 50, 38, 59, 36, 60, 45], // 10 sugar 1977-84 (Fig A6-7)
    [49, 51, 52, 61, 46, 60, 38, 54, 54, 48, 41, 54, 38, 39, 34], // 11 coffee 1977-84 (Fig A6-8)
    [51, 44, 52, 63, 57, 52, 53, 50, 48, 66, 58, 56, 55, 59, 46], // 12 pork bellies 1977-84 (Fig A6-9)
    [48, 48, 75, 50, 52, 44, 58, 52, 55, 55, 57, 44, 60, 42, 57], // 13 gold 1977-84 (Fig A6-10)
    [49, 54, 53, 61, 61, 59, 39, 61, 42, 53, 55, 53, 57, 50, 41], // 14 silver 1977-84 (Fig A6-11)
    [46, 49, 59, 70, 53, 63, 39, 65, 65, 53, 50, 55, 53, 64, 35], // 15 Swiss franc 1977-84 (Fig A6-12)
    [56, 52, 54, 69, 43, 52, 45, 63, 57, 41, 59, 53, 62, 48, 43], // 16 Treasury bills 1977-84 (Fig A6-13)
    [41, 43, 56, 50, 63, 30, 28, 50, 67, 40, 33, 43, 50, 20, 62], // 17 S&P 500 1982-84 (Fig A6-14)
];

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, group, dir, status, rules, notes| StrategyDef {
        id, name, group, session: 0, dir, status, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None,
    };
    use Status::*;
    vec![
        // ------------------------------------------------ Ch 8: six major trend systems (Table 8.2, p.278-293)
        d("kftsm_ma", "Moving average trendline direction", "Ch 8 · Comparison of major trend systems", "Long/Short", Live, &[
            "E|\"BUY if MAchange > 0 / SELL if MAchange < 0 (the moving average turns up or down)\" MA = Average(close,n) (Table 8.2, p.278)",
            "E|TSMMAsignal (CD Ch08): change = (ma - ma[1])*100/close[1]; signal = 1 if change[lag] > filter, -1 if change[lag] < -filter, else unchanged; \"if signal = 1 then buy at close; if signal = -1 then sell at close\" (TSM Moving average, inputs period(20), filter(0), lag(0))",
            "X|\"All six systems are always in the market ... they always reverse on a new signal ... no stop-losses\" (p.278)",
        ], "Defaults = CD system inputs period 20, filter 0, lag 0. The book's profile example uses a 63-day period on the Nasdaq 100 (p.263-264, Fig 8.5): run p.period=63 to compare. Orders on the close (TradeStation 'buy at close'). Instrument swap only. Option, off by default (p.volume, pdf p.431, Waxenberg): a change of side counts only on a day with volume 20% above its 10-day average, or above the average plus 2 deviations; a turn without it is ignored until the next turn. A market without volume then has no trades."),
        d("kftsm_exp", "Exponential smoothing trendline direction", "Ch 8 · Comparison of major trend systems", "Long/Short", Live, &[
            "E|\"EXP=EXP[1]+s*(close-EXP[1]) ... BUY if EXPchange > 0, SELL if EXPchange < 0\" (Table 8.2, p.278)",
            "E|KEXP (printed p.287) / TSMExpSignal (CD): Exp = SmoothedAverage(close,period); change = (Exp - Exp[1])*100/close[1]; buy/sell at close when change[lag] > filter / < -filter",
            "X|Always in the market, reverse on the opposite signal, no stops (p.278)",
        ], "The CD calls TradeStation SmoothedAverage; this research convention seeds its first full value with the n-bar mean, then uses (prev*(n-1)+close)/n. The supplied call does not specify platform MaxBarsBack or initialization history, so this convention is declared rather than certified platform parity. p.kind=1 uses s = 2/(n+1) (the Ch 7 conversion, p.278 'when 2/(n + 1) is used'), p.kind=2 uses s = 1/(n+1) (the CD spreadsheet code, TSM(E) Trend systems.txt). Period: the CD system input is 0 (must be set) and the book gives no single value; 20 is used, the companion MA/LRS/NDB CD default [book silent]. [Unstated choices, honest count 3 (R4 #400/#408)] (1) the SmoothedAverage is seeded with the n-bar mean; (2) period 20 is used, the book being silent; (3) the kind default alpha is taken when no kind is given. Option, off by default (p.stop_pct, pdf p.832): closed at the close when the loss passes the percentage, back in on the next turn. The page finds no consistent pattern and calls small stops erratic."),
        d("kftsm_lrs", "Linear regression slope", "Ch 8 · Comparison of major trend systems", "Long/Short", Live, &[
            "E|\"LRS = (n*Sum(x*c) - Sum(x)*Sum(c)) / (n*Sum(x*x) - Sum(x)*Sum(x)) ... BUY if LRS > 0, SELL if LRS < 0\" (Table 8.2, p.278)",
            "E|TSMLRslope + TSMLRSsignal (CD Ch08; printed KLRS/KLRSignal p.287-288): buy/sell at close when slope[lag] > filter / < -filter. TSM LinReg slope inputs period(20), filter(0), lag(0)",
            "X|Always in the market, no stops (p.278)",
        ], "Defaults = CD inputs. x = 1..n, newest bar = n. Option, off by default (p.reverse with 3 days, pdf p.740): buy and sell exchanged. The page picks this because it was the worst result of the same test."),
        d("kftsm_lr_forecast", "Regression forecast breakout", "Ch 6 · Linear regression model", "Long/Short", Live, &[
            "E|\"Buy when tomorrow's closing price (Ct+1) moves above the forecasted value of tomorrow's close (Ft+1) + (2.0 x Rt).\" (pdf p.217)",
            "E|\"Sell when tomorrow's closing price (Ct+1) moves below the forecasted value of tomorrow's close (Ft+1) - (2.0 x Rt).\" (pdf p.217)",
            "F|Ft+1 = a + b(n+1), the least-squares line of the last n closes carried one day on; Rt = standard deviation of the residuals, square root of (sum of e squared / N) (formula, pdf p.194)",
            "X|Long until the sell level is closed below, short until the buy level is closed above: each signal reverses the other; no stop or target is given",
        ], "Option error (off; R4 #1218, p.228): trade when the forecast error turns beyond that many deviations [choices: deviation of the last n one-day errors; first side = first forecast direction]. Rules A and B of pdf p.217 as one method: band = the multiple of Rt, 2.0 = rule B (default; \"most people use 2.0\"), 0 = rule A (no band, Hochheimer and Vaughn), 1.65 = the 90% band. The page prints \".196\" for the 95% multiplier, a slip for 1.96. Labelled choices (the book leaves them open): (1) n = 60: the only figure given is Hochheimer's best 60 to 70 days, from a study without bands (pdf p.218); (2) the signal is taken and filled on the close of day t+1; (3) between the two levels the position is kept; (4) a close equal to a level is not a signal. Instrument swap only."),
        d("kftsm_weekday", "Weekday pattern (sugar)", "1987 Ch 13 · Weekday patterns", "Long/Short", Live, &[
            "E|\"to take advantage of the sugar trends (R T CT C*), an order should be placed on Tuesday's close to buy if Monday was up or sell if Monday was down\" (1987 ed. p.292, scan p.327)",
            "X|\"A continuation of the trend is expected through Friday, when the position is liquidated on-the-close\"; \"If prices move opposite to the trend on Thursday (O), the trade is reversed and carried into Friday\" (same page)",
            "A|Sequence 1-17 = the figures of the book (13-5, 13-6a/b, A6-1 to A6-14): at each close Monday to Thursday, hold in Monday's direction if the next box repeating it is above 50%, against it if below, flat at 50%; out at Friday's close",
        ], "The sequences are the book's own fit (1970-84 samples; its p.323 shows patterns differ between 1970-75 and 1977-84). [Choice] A trade from a figure follows the whole tree, not only the printed high-probability list under some figures. [Choice] An unchanged Monday gives no trade; a later unchanged day counts as not repeating Monday and does not reverse the sugar rule. [Choice] A missing weekday (holiday) ends the week at the next close. The optional favourable-move exit on Friday is not used."),
        d("kftsm_lr_r2", "Regression slope with R2 filter", "Ch 6 · Linear regression model", "Long/Short", Live, &[
            "E|\"Buy when the slope is rising and R2 is above .13. Close out the trade when either the slope declines below zero or R2 falls below .13.\" (pdf p.219)",
            "E|\"Sell short when the slope is falling and R2 is above .13. Close out the trade when either the slope rises above zero or R2 falls below .13.\" (pdf p.219)",
            "F|Slope and R2 (squared correlation of close with time) of the last n closes; the book: rising = positive slope, falling = negative (pdf p.218)",
            "X|Flat while R2 is below the threshold",
        ], "Defaults n = 30 and R2 = 0.13, the pair of Figure 6.14 and of Table 6.9 (95% confidence). For another n set the threshold by Table 6.9: 5: 0.77, 10: 0.40, 14: 0.27, 20: 0.20, 25: 0.16, 30: 0.13, 50: 0.08, 60: 0.06, 120: 0.03; it does not follow n by itself. Labelled choices: (1) orders on the close of the signal day; (2) a slope of exactly zero or an R2 exactly on the threshold changes nothing. Instrument swap only."),
        d("kftsm_gustafson", "Four lower closes, price persistency", "Ch 22 · Runs (Gustafson)", "Long", Live, &[
            "E|\"If closedown = 4 then buy next bar at open\" (closedown counts successive lower closes) (code, pdf p.791)",
            "X|\"If closeup = 5 then exitlong next bar at market\" (five higher closes in a row) (code, pdf p.791)",
            "X|\"If barssinceentry = 8 then exitlong next bar at market\" (code, pdf p.791)",
        ], "Gordon Gustafson, Price Persistency (S&P futures). Printed: 1988-1995 78% winners, $35,030; 1982 to mid 2001 76% winners, $348,460, drawdown $56,370; contract size and costs are not printed. Not reproduced. Ours on &SP (back-adjusted, no costs, $250 a point; double at $500): 1988-95 44 trades, 70.5% winners, $39,710; 1982 to mid 2001 105 trades by entry date, 68.6% winners, $205,180 (by exit date 104, 69.2%, $213,255). The text says 'always exited after 8 days'; the code is followed: the order is placed on the close of the eighth bar after the entry bar and filled at the next open. No pyramiding. The same entry with another exit is a card of another book (tlhf_four_down)."),
        d("kftsm_dmi2_colby", "Colby 2-day directional movement", "Ch 23 · Directional movement (Colby)", "Long/Short", Live, &[
            "E|\"Enter a new long position when the 2-day PDI > the 2-day MDI or the 2-day ADX > the 2-day smoothing of the ADX.\" (pdf p.840)",
            "X|\"Close out a long position when the 2-day PDI < the 2-day MDI or the 2-day ADX < the 2-day smoothing of the ADX.\" (pdf p.840)",
            "E|\"Entering a new short sale and exiting a short sale are the opposite rules. All orders are executed on the close.\" (pdf p.840)",
        ], "Colby, DJIA 1928-2000, printed $100 to $9,988 with profits reinvested. Not reproduced: the held DJIA starts 1970. 1970-2000, $100 becomes $287 (mixed = 0) or $50 (mixed = 1) against $1,333 for buy and hold; the book has the system beating buy and hold. The two 'or' rules can ask for long and short on the same day. Labelled choices: (1) mixed = 0 (default): a close-out rule wins, so the card is flat when PDI/MDI and ADX disagree; mixed = 1 keeps the position then; (2) PDI, MDI and ADX are Wilder's, period 2; (3) the '2-day smoothing' of the ADX is its 2-day simple average. Instrument swap only."),
        d("kftsm_pivot_reverse", "Pivot point reversal (Colby)", "Ch 3 · Pivot points", "Long/Short", Live, &[
            "E|\"Buy (and close out short positions) when a pivot point bottom occurs and the close is higher than the previous close.\" (pdf p.84)",
            "E|\"Sell (and close out long positions) when a pivot point top occurs and the close is lower than the previous close.\" (pdf p.84)",
            "F|Pivot point = a bar higher or lower than the bars before and after it (pdf p.84)",
            "X|A long is closed out and reversed at a pivot point top with a lower close; a short at a pivot point bottom with a higher close (pdf p.84)",
        ], "Option channel (off; R4 #1218, p.84): stop order through the last pivot high or low, reversing [choice: a bar through both takes the one nearer its open first]. Printed: DJIA, 101 years to December 2000, nearly 7,000 trades (70 a year), 'significant profits'. Ours, DJIA 1970-2000 (the book's 101 years are not held): 1,948 trades, about 63 a year (book 70), 43% winners, +11,581 index points before costs. Labelled choices: (1) one bar on each side; a top is the higher high, a bottom the lower low; (2) 'the close' is that of the bar after the pivot, which confirms it; the order is at that close. Instrument swap only."),
        StrategyDef { needs_series: &["COT_020601.CommLong", "COT_020601.CommShort", "COT_020601.NonReptLong", "COT_020601.NonReptShort"],
            ..d("kftsm_cot_timing", "Ruggiero COT timing (T-bond report)", "Ch 14 · Commitments of Traders", "Long/Short", Live, &[
            "E|\"If COT Index Commercials[lagged 1] > Ctrigger and COT Index Small < Strigger then buy\" (pdf p.492)",
            "E|\"If COT Index Commercials [lagged 1] < Ctrigger and COT Index Small > Strigger then sells\" (pdf p.492)",
            "F|COT Index = 100 x (net long - lowest) / (highest - lowest) over n weekly reports (pdf p.491); Ctrigger 30, Strigger 50, lag 1 week, Treasury bonds (pdf p.492)",
            "X|The position is reversed by the opposite signal; no other exit is printed (pdf p.492)",
        ], "Footnote 17 (pdf p.492) says Ruggiero's own book shows the second rule as a buy and that it seems it should have been a sell; Kaufman's print is followed (second = 0); second = 1 gives the buy. Labelled choices: (1) n = 52 weekly reports (Ruggiero's stochastic uses 1 year, p.491; Briese 1.5 to 4 years, p.491); (2) small traders = the non-reportable positions of the CFTC futures-only report for the 30-year bond; (3) a report is used from its release date; a week ends on its last trading day and the order is filled at the next open. Reverses on the opposite signal; no other exit is printed. No figures printed. Signal from the bond report: meant for Treasury bond futures.") },
        d("kftsm_reversal_day_buy", "Buy the bearish reversal day", "Ch 15 · Reversal patterns", "Long", Live, &[
            "E|\"whenever today's high is above the prior high and today's close is less than yesterday's close, a buy should prove consistently profitable\" (pdf p.576)",
            "X|The study measures the next day: the trade is closed at the next close (pdf p.576)",
        ], "No profit figure is printed; the book itself asks readers to verify the unusual 83.6% turn-back frequency and the program behind it (pdf p.576). Labelled choice: (1) bought at the close of the reversal day, where the printed study starts measuring."),
        d("kftsm_monday_fade", "Monday against the previous week", "Ch 15 · Weekend patterns", "Long/Short", Live, &[
            "E|\"If the USD/euro Friday-to-Friday trend is up, and the euro opens on Monday morning higher, or trades higher during the morning, then selling the euro has a good chance of being a successful trade by Monday's close.\" (pdf p.571)",
            "F|Table 15.20: the previous week's Friday-to-Friday direction (pdf p.570-571)",
            "X|\"has a good chance of being a successful trade by Monday's close\": closed at Monday's close (pdf p.571)",
        ], "No trade results are printed, only how often Monday traded and closed in the week's direction (June 1998 - May 2003, pdf p.571). Labelled choices: (1) the trade is taken at Monday's open when it is already beyond Friday's close (the 'during the morning' entry is not tried); (2) the down week is the mirror, bought; a week's last session stands for Friday, and a Monday holiday means no trade."),
        d("kftsm_runs_trend", "Buy a down day in an uptrend", "Ch 22 · Runs (daily sequences)", "Long", Live, &[
            "E|\"Assuming that the trend is up, as determined from a chart or moving average, enter a long position on the close of a day in which the price moves lower.\" (pdf p.789)",
            "X|\"A single day in which prices move up should recoup all losses and net a reasonable profit\": closed on the first higher close (pdf p.789)",
        ], "No results are printed. Options (D038147, 1987 ed., pdf p.406): Martingale doubling, anti-Martingale doubling with profit after a run of 3, and holding for 2 up days (run = 2); the delayed entry is not coded. Labelled choices: (1) trend up = close above its 200-day simple average (no length is printed); (2) at most 3 doublings, the first position 1/8 of the allocation; (3) anti-Martingale: a down day after a doubling closes the position and does not buy again on that close, although it is itself a down day. Only the printed long side. Option, off by default (p.down, pdf p.791): wait for 2 or 3 lower closes in a row before buying."),
        d("kftsm_drf_ad", "Waters-Williams A/D oscillator", "Ch 9 · Momentum (Williams)", "Long/Short", Live, &[
            "F|BP = high - open, SP = close - low, DRF = (BP + SP) / (2 (high - low)), smoothed exponentially with constant .30 (pdf p.326-327)",
            "E|\"Sell when the DRF (or smoothed DRF) penetrates into the overbought zone. Close out all accumulated long positions (if any) and go short on the open of the next trading day.\" (pdf p.328)",
            "E|\"Buy and exit the long position when the opposite conditions occurs.\" (pdf p.328)",
            "X|\"Exit the short sale if the raw or smoothed DRF makes a new high for this move.\" (pdf p.328)",
        ], "The book says these rules were not defined by the authors ('some simple rules could be') and that the zones were drawn after the fact (pdf p.327-328). No trade results. Labelled choices: (1) the smoothed series is used (alpha = 1 gives the raw DRF); (2) zones 0.65 and 0.40, read off the broken lines of Figure 9.13; (3) 'new high for this move' = beyond the value on the signal day, filled at the next open; (4) one position: the added units on a re-entry are not taken. A day with high = low has no DRF and keeps the last value."),
        d("kftsm_hurst_phase", "Hurst phased moving averages with price objective", "Ch 11 · Phasing", "Long/Short", Live, &[
            "E|\"Enter a new long position when the half-span moving average turns up; cover any existing short positions regardless of the price objective.\" (pdf p.411); short on the turn down",
            "F|Full-span average F plotted F/2 days back, half-span F/2 plotted F/4 back; trend line through where they cross; objective = the distance from the price extreme to the projected crossing, repeated beyond it (pdf p.410-411)",
            "X|\"Close out both long and short positions if the price objective is reached.\" It \"should be reduced by 10%\" of the height of the full cycle (pdf p.411)",
        ], "The book calls this a simplified approximation of Hurst and prints no result. 4 unstated details, labelled: (1) full span 40 days, the value drawn in Figure 11.22 (the printed method, average distance between chart tops, has no number); (2) the trend line goes through the last 2 crossings; (3) the full cycle height is measured between those two crossings; (4) entries at the close of the turn day, the objective fills at its price on a touch (at the open after a gap). No crossing ahead, or an objective not beyond the entry, means no objective that day. Lane K5, R4 #1027."),
        d("kftsm_counter_2ma", "Fade the fast average inside the slow trend", "Ch 21 · Dual use of the test map", "Long/Short", Live, &[
            "E|\"When prices cross the long-term moving average moving higher, a long position becomes eligible. A long position is entered when the short-term moving average turns down, normally signaling a short signal.\" (pdf p.741)",
            "X|\"Long positions may be closed out when prices cross below the long-term trendline\" (pdf p.742)",
            "E|\"Entering and exiting short positions are the opposite\" (pdf p.742)",
            "A|lag = 1 enters one day after the signal; exit = 1 closes only when the opposite position is entered (the same rule printed again on p.367: \"Positions may be entered on a 1-day delay\")",
        ], "No lengths and no results for the rule are printed: the two averages are to be the best and the worst of the reader's own test. Labelled choices: (1) long average 40 days; (2) short average 5 days; (3) the position is closed when the close crosses the long average (the book says 'may'; p.367 says positions must be closed when the opposite position is entered, option exit = 1), orders on the close, no 1-day delay (option lag = 1: entered at the next close if it is still on the eligible side). Simple averages."),
        d("kftsm_rvi", "Ehlers Relative Vigor Index signal cross", "Ch 9 · Momentum (Ehlers)", "Long/Short", Live, &[
            "E|\"The RVI signal line is used in the same manner as the MACD signal line.\" (pdf p.330)",
            "E|\"After a peak in the RVI value, showing an overbought situation, the sell signal occurs the first time that the RVI crosses the RVI signal line moving lower.\" (pdf p.330)",
            "F|RVI = sum of 10 symmetric-weighted (close - open) / sum of 10 symmetric-weighted (high - low); signal line = (RVI + 2 RVI[1] + 2 RVI[2] + RVI[3])/6 (pdf p.330)",
            "X|The position is reversed at the next cross the other way (pdf p.330)",
        ], "Labelled choice: the text gives no overbought level, so every cross counts: long when the RVI crosses above its signal line, short when it crosses below, at that close. n = 10 is Ehlers' nominal value."),
        StrategyDef { needs_volume: true, needs_series: &["FUT_OI"],
            ..d("kftsm_cambridge_hook", "Cambridge Hook", "Ch 17 · Cambridge Hook", "Long/Short", Live, &[
            "E|\"An outside reversal day (a higher high followed by a lower close).\" \"Wilder's RSI must exceed 60%\" \"Volume and open interest must be increasing.\" (sell; \"the opposite applies to upward trend reversals\") (pdf p.341)",
            "X|\"Protective stops are placed above the high of the hook on the day that signaled a downward reversal.\" (pdf p.341)",
        ], "Labelled choices: (1) RSI period 14 (Wilder's); the buy mirror is a lower low with a higher close, RSI below 40; (2) 'increasing' = above the day before; the 'existing trend' is left to the RSI level; (3) no profit target is printed: the position is held until the stop or an opposite hook; (4) open interest is that of the index's NSE futures (all expiries), volume is the index's own. NIFTY 50 and NIFTYBANK only.") },
        d("kftsm_two_ma_price", "Price above both moving averages (two trendlines, rule 2)", "Ch 8 · Two trendlines", "Long/Short", Live, &[
            "E|\"Buy when the current price crosses above both moving averages and close out long positions when prices cross below either moving average.\" (pdf p.294)",
            "E|\"Sell when the current price crosses below both moving averages and close out short positions when prices cross above either moving average.\" (pdf p.294)",
            "X|Close out long positions when prices cross below either moving average, short positions when they cross above either (pdf p.294)",
        ], "Labelled choice: the rule names no lengths; 3 and 10 days are the example on the same page ('a 3-day moving average could act as a timing technique for a 10-day average'). Simple averages, orders at the close."),
        d("kftsm_two_trend", "Faster trendline turns with the slower (two trendlines, rule 3)", "Ch 8 · Two trendlines", "Long/Short", Live, &[
            "E|\"Buy when the faster trendline turns up and the slower trendline is up. Sell when the faster trendline turns down and the slower trendline is down.\" (pdf p.294)",
            "X|\"Exit the trade when the two trendlines are moving in opposite directions.\" (pdf p.294)",
        ], "Labelled choices: (1) the trendlines are simple moving averages of 3 and 10 days, the example on the same page; (2) up or down = the last change of the average (an unchanged value keeps the direction). Orders at the close."),
        d("kftsm_yield_curve", "30-year minus 10-year T-bond spread, moving average turn", "Ch 13 · Intermarket trend spreads", "Long/Short", Live, &[
            "E|\"A 10-day moving average of the spread difference ... shows that the trend of the yield curve is relatively smooth. Buying when the trend turns up and selling when it turns down would have captured the most important moves.\" (pdf p.470)",
            "F|Spread = 30-year Treasury bond futures minus 10-year Treasury note futures (pdf p.470, Figure 13.18)",
            "X|The position is reversed when the average turns the other way (pdf p.470)",
            "F|option, off by default (Alpha Trading pdf pp.195-198): buy the spread when its close is above its 3-day average, sell when below; 'A trade is only entered if the current day volatility > average volatility x factor' (1.5, same 3 days); volatility of a close-only spread = its absolute daily change (our reading). Also 30y-5y and 10y-5y",
        ], "Read from a chart; no trade results are printed. Runs on the T-bond (&ZB) with the 10-year note (&ZN) as second leg, both filled at the close. Labelled choice: one contract in each leg (the book takes the plain difference of the two prices)."),
        StrategyDef { needs_series: &[crate::books::hljei::IWM],
            ..d("kftsm_cap_fisher", "Large caps against small caps: Fisher Transform of the weekly ratio", "Ch 13 · Relative levels using an oscillator", "Long/Short", Live, &[
            "E|\"When the ratio peaks above 80 the S&P would be sold and the Russell bought. The trade would be closed out when the ratio is near zero\" (pdf p.470; the Fisher Transform of the S&P / Russell weekly ratio, Figure 13.16, pdf p.469, 'Fisher spread ratio(4)')",
            "F|x = (ratio - lowest)/(highest - lowest) - 0.5 + 0.5 x[1], held within +-0.999; Fisher = 0.5 ln((1+x)/(1-x)) + 0.5 Fisher[1] (program of Ehlers, pdf p.406-407)",
            "X|Closed when the indicator comes back to zero (pdf p.470)",
        ], "Period 4 weeks, read from the figure legend (the number is missing in the text). Labelled choices: (1) '80' = 0.8 on the indicator's own scale; (2) near zero = the first weekly value across zero; (3) the mirror trade below -0.8 (buy the S&P, sell small caps). Adaptation: no Russell futures are held, so SPY and IWM stand for the two indices, equal money in each, at the week's last close. No results are printed.") },
        d("kftsm_range_fade", "Prior-day range fade, stop and reverse", "Ch 16 · Support and resistance", "Long/Short", NeedsData("intraday bars for the 1975 silver contract or another market chosen for it: daily bars do not show whether the high or the low came first"), &[
            "E|\"buy just above 493 and sell just below 505\" (the prior day's low and high), stop and reverse on a breakout (pdf p.594)",
        ], ""),
        d("kftsm_ndb", "N-day breakout (high/low with close confirmation)", "Ch 5/8 · N-day breakout", "Long/Short", Live, &[
            "E|\"BUY when high is above N-day high and close > prior close; SELL when low is below N-day low and close < prior close\" (TSMNDBsignal, CD Ch05/Ch08; Table 8.2 p.278)",
            "E|CD code: nhigh = highest(high,period)[1], nlow = lowest(low,period)[1]; \"if signal = 1 then buy at close\" (TSM N-Day Breakout / TSM N-Day Breakout 2, period(20))",
            "X|Always in the market, reverses on the opposite signal (p.278)",
        ], "Default window = the CD code (previous N bars), N = 20 (TSM N-Day Breakout 2 input). The printed Table 8.2 and KNDB listing (p.278, p.288) use highest(high[1], n-1), i.e. the previous N-1 bars: p.printed=1. Table 5.11 (p.178-179) tested this system on stocks and indices for the 5 years ending 30 May 2003: SPX best N=88 (4 trades, 2 profitable), Nasdaq 100 best N=40 (10 trades, 5 profitable), DJIA N=1 (331 trades, 129 profitable)."),
        d("kftsm_swg", "Swing breakout (KSWG)", "Ch 8 · Comparison of major trend systems", "Long/Short", Live, &[
            "E|\"swhigh is the highest price that occurs before a price decline of p * swhigh ... BUY if high > swhigh, SELL if low < swlow\" (Table 8.2, p.278)",
            "E|KSWG (printed p.288-289) = TSMSWGsignal (CD Ch05): minswing = swing*close/100; swing points fixed after a reversal of minswing; signal = -1 while in a down leg if curlow < swlow, +1 while in an up leg if curhigh > swhigh; buy/sell at close",
            "X|Always in the market (p.278)",
        ], "Swing % default 2.5: the TSM Swing System input is 0 (must be set) and the book prints no single value; 2.5 is the book's Ch 5 TSM Swing default [book silent]. No signal until the first swing high/low has been fixed (the code's zero initial swing values would otherwise fire on bar 1)."),
        d("kftsm_swing", "Percent swing method (TSM Swing)", "Ch 5 · Swing trading", "Long/Short", Live, &[
            "E|\"if marketposition <= 0 and xhigh > swhigh then buy on close else if marketposition >= 0 and xlow < swlow then sell on close\" evaluated before today's swing update (TSM Swing, CD Ch05, swing(2.5))",
            "F|A swing high is fixed when the low falls below curhigh - curhigh*swing%; a swing low when the high rises above curlow + curlow*swing% (favour reversals) (CD Ch05; p.147-150)",
            "F|p.149 gives two rules on these swings. Conservative: \"Buy when the high of the current bar exceeds the high of the previous bar\" (break of the previous swing high / low) = the default, as the CD program does. Active: \"Buy as soon as a new upswing is recognized. Sell when a new downswing is recognized\" (also the p.151 percentage-swing sentence) = option active 1: the new swing is recognised on the bar's close with the same CD swing filter, filled at the next open (R4 #948)",
            "X|Reverse on the opposite breakout (active 1: on the opposite new swing)",
        ], "Default swing 2.5% = CD input. Orders are skipped until the first swing high/low exists (code initial value 0 would buy on bar 1)."),
        d("kftsm_pf", "Point-and-figure breakout", "Ch 5 · Point-and-figure", "Long/Short", Live, &[
            "E|\"a buy occurs when new prices rise above the high of the previous high column, and a sell signal occurs when the new prices fall below the low of the previous low column\" (TSM Point & Figure, CD Ch05)",
            "F|Boxes = intportion(price/box); reversal = revboxes (3) boxes (CD code; p.155-175)",
            "F|Box size: Table 5.2 (p.160) 'Point-and-Figure Box Sizes—Futures 2003': e-mini SP 5, e-mini NQ 5, 3-box reversal",
            "X|Always in the market: a position is closed only by the opposite signal, which reverses it (the code's only exit; no stop or target is given)",
        ], "Lane K75 (R4 #277 (1)): the box defines the signal, so the default is its percent equivalent at the book's own period, on a log scale (box k = prices from (1+p)^k up to (1+p)^(k+1)): Table 5.2's 5 points were 0.518% of the 2003 S&P average (965.23, vault SPX closes) and 0.410% of the 2003 Nasdaq-100 average (1,220.37; used on NDX and QQQ); every other index, ETF and stock (US and India) uses the S&P figure (declared application). p.mode = 1 (labelled option): the literal 5 points, meaningful on SPX and NDX only. The CD code's quirks are kept literally (initial column from close >= (high-low)/2; 'if mod(xlow,box)=0 then boxlow = boxlow - 1'). Labelled options, all off by default: entry on a pullback or a second reversal (p.entry, p.risk), profit exit on a long column (p.trail), reversal plotted first (p.revfirst), triple top / bottom only (p.triple)."),
        // ------------------------------------------------ Ch 8: bands and other single-trend systems (CD Ch08)
        d("kftsm_bb_ma", "Moving average with Bollinger bands", "Ch 8 · Bands and channels", "Long/Short", Live, &[
            "E|\"if close crosses above bandup then buy next bar market; if close crosses below banddn then sell next bar market\" bandup = BollingerBand(close,20,2) (TSM MA BBands, CD Ch08; rules p.269)",
            "X|\"if marketposition > 0 and close crosses below ma then exitlong next bar market\" (short mirror) (CD; p.269 'Close out longs when prices reverse and go below the moving average')",
        ], "Defaults period 20, nsd 2 (CD inputs; p.268 'two standard deviations ... over the past 20 periods'). TradeStation StdDev is the population standard deviation. Fills at the next open."),
        d("kftsm_fc_bb_abx", "FC Bollinger ABX (two bands, profit-taking)", "Ch 8 · Bands and channels", "Long/Short", Live, &[
            "E|\"IF CLOSE CROSSES ABOVE outupper THEN BUY 2 CONTRACTS NEXT BAR AT MARKET\" outupper = BollingerBand(close,21,2); short mirror (TSM FC Bollinger ABX, F. Cavasino, CD Ch08)",
            "X|\"IF CLOSE CROSSES BELOW inupper THEN EXITLONG 1 CONTRACT NEXT BAR AT MARKET\" inupper = BollingerBand(close,21,1)",
            "X|\"IF CLOSE CROSSES BELOW mavg THEN EXITLONG 1 CONTRACT NEXT BAR AT MARKET\" mavg = Average(close,21)",
        ], "CD length21, outer2 SD, inner1 SD. Two contracts are represented by equal halves of a single research allocation; this is not contract-dollar accounting. No pyramiding. Inner and midpoint crossings each close one remaining half at the next open; simultaneous crossings close both. An opposite entry closes any remainder and starts two new halves at that open. A terminal remainder is marked, not liquidated; its final exit piece is a mark identified by open=true. A final-close signal has no next-open fill. Independent selected-baseline ledger scope: library/kaufman/REVIEW-2026-10-13-ADAPTIVE.md. [Unstated choices, honest count 5 (R4 #400/#408)] (1) two contracts are represented by equal halves; (2) the inner and midpoint crossings each close one half; (3) an opposite entry closes the remainder; (4) a terminal remainder is marked; (5) no pyramiding."),
        d("kftsm_ma_pct_band", "Moving average with percent bands", "Ch 8 · Bands and channels", "Long/Short", Live, &[
            "E|\"if close > ma + band then buy on close; if close < ma - band then sell on close\" band = ma*pcband/100 (TSM MA percent bands, CD Ch08, period(20), pcband(2.0)); p.267-268",
            "X|Reversal: always in once started",
            "F|The book prints the lower band differently: \"BL = MAt/p where p = a percentage, expressed as 1.05 for 5%\" (p.267). The disc program's ma - ma*pcband/100 runs by default (R4 #937); option lower = 1 runs the printed band MA / (1 + pcband/100).",
            "F|Options, off by default (1987 edition): leave at the average instead of reversing (p.77); use the day's high and low, with yesterday's band and average as resting orders (p.78); enter only on volume 20% above its 10-day average (Waxenberg, p.179)",
        ], "Defaults = CD inputs."),
        d("kftsm_ma_tr_band", "Moving average with true-range bands", "Ch 8 · Bands and channels", "Long/Short", Live, &[
            "E|\"ma = average(close[1],period); avgtr = average(trange[1],period); if close > ma + avgtr*band then buy on close; if close < ma - avgtr*band then sell on close\" (TSM MA TR bands, CD Ch08, period(20), band(5))",
            "X|Always in the market: a position is closed only by the opposite signal, which reverses it (the code's only exit; no stop or target is given)",
        ], "Defaults = CD inputs (the description says band < 1.0 for a fast system; the coded default 5 is kept)."),
        d("kftsm_triple_smooth", "Triple exponential smoothing", "Ch 8 · Triple smoothing", "Long/Short", Live, &[
            "E|\"savg1 = savg1[1] + (2/(length1+1))*(close - savg1[1]); savg2 ... of savg1; savg3 ... of savg2; if savg3 > savg3[1] then buy on close else if savg3 < savg3[1] then sell on close\" (TSM Triple Smoothing, CD Ch08, lengths 20, 10, 5)",
            "X|Always in the market: a position is closed only by the opposite signal, which reverses it (the code's only exit; no stop or target is given)",
        ], "Seeds: all three = first close (code). Hutson's TRIX variant on p.273 (log prices, same constant, two-day rule) is the separate card kftsm_trix (unverified, vault n = 10)."),
        d("kftsm_vol_breakout", "Volatility system (Bookstaber)", "Ch 8/20 · Volatility system", "Long/Short", Live, &[
            "E|\"Buy if the close rises by more than k × V(n)t-1 from the previous close. Sell if the close drops by more than k × V(n)t-1\" V = average true range (p.273-274; p.656-657)",
            "E|\"The value of k is generally about 3.0.\" \"the current price change is compared to the previous volatility calculation\" (p.273-274)",
            "X|Reverse on the opposite signal (TSM Volatility Bkout, CD Ch08/Ch20)",
        ], "Defaults length 20, factor 3.0 (CD Ch08 inputs; text k about 3.0), volatility of the previous bar (text and CD Ch20). p.vlag=0 = the CD Ch08 code, which includes today's true range; the Ch20 CD copy uses factor 1.4 (p.factor=1.4)."),
        d("kftsm_raschke_first_cross", "Raschke First Cross", "Ch 8 · Raschke's First Cross", "Long/Short", Live, &[
            "F|osc = MA(3) - MA(10), trend = MA(osc,16); after trend crosses above 0 (below 0) wait for the first pullback (TSM Raschke 1st Cross, CD Ch08; p.276)",
            "E|\"if owait = 0 and fastosc[1] > trend and fastosc <= trend then owait = -1; if owait = -1 and low > low[1] then buy on close\" (short mirror with high < high[1])",
            "X|\"X1. close t-1 > close t-2 close of bar turns up (confirms trend) X2. close t < close t-1 X3. exit long\" (p.276) = CD stage logic",
        ], "CD defaults3/10/16, vfilter0; unused nvlty is omitted because its volatility test is commented out. The printed S1 typo is resolved by the CD >= comparison. Exit is Kaufman's suggested completion, not an exit supplied by Raschke. State comparisons use the position before today's close orders; a simultaneous opposite entry and old-position exit resolve as one reversal at that same close. Flat at the selected start; prior bars warm setup state. Only selected-baseline source-rule/ledger verification is claimed. [Unstated choices, honest count 5 (R4 #400/#408)] (1) the exit is Kaufman's completion, not Raschke's; (2) the S1 typo is resolved as >=; (3) a simultaneous opposite entry and exit make one reversal; (4) the system is flat at the selected start with warm-up state; (5) nvlty is omitted."),
        d("kftsm_keltner", "Keltner 10-day moving average rule", "Ch 8 · Applications of single trends", "Long/Short", Live, &[
            "E|\"a 10-day moving average based on the average of the daily high, low, and closing prices, with a band on each side formed from the 10-day moving average of the high-low range. A buy signal occurs on penetration of the upper band and a sell signal when the lower band is broken; positions are always reversed.\" (p.273)",
            "F|Penetration = close: \"Buy (close out shorts and go long) when the price penetrates (closes above) the upper band\" (Rules for using bands, p.269)",
            "X|Always in the market: a position is closed only by the opposite signal, which reverses it (the code's only exit; no stop or target is given)",
        ], "Bands from today's 10-day values, signal on the close, order at the close (book's convention for close-based rules, p.263). [Unstated choices, honest count 3 (R4 #400/#408)] (1) the band width is the 10-day MA of the range with multiplier 1; (2) the bands use today's 10-day values, today included; (3) the order is placed at the close."),
        d("kftsm_parabolic", "Parabolic Time/Price System (Wilder)", "Ch 8/17 · Parabolic", "Long/Short", Live, &[
            "E|\"always in the market; whenever a position is closed out, it is also reversed ... A reversal will occur on a new intraday low that penetrates the SAR\" (p.274-275)",
            "F|SAR = SAR[1] + AF*(extreme - SAR[1]); AF starts .02, +.02 on each new extreme, max .20; SAR never inside the last two bars' range (p.274-275; TSMParabolic, CD Ch17)",
            "X|Always in the market: a position is closed only by the opposite signal, which reverses it (the code's only exit; no stop or target is given)",
        ], "Coded from TSMParabolic (CD). Stop fills at yesterday's SAR, or at the open if the bar gaps through it [book silent on fill]. Flat until the first reversal inside the window."),
        // ------------------------------------------------ Ch 4/5
        d("kftsm_outside_day", "Outside day with an outside close", "Ch 4 · Outside days", "Long/Short", Live, &[
            "E|\"1. Buy on the close of an outside day if the close is above the prior high; sell if the close is below the prior low.\" (Arnold, p.125)",
            "X|\"2. If buying, place a stop-loss just below the low of the outside day; if selling, place the stop just above the high.\" (p.125)",
            "X|\"3. Close out the position on the close three days after entry.\" (p.125)",
        ], "Reviewed baseline follows PDF125: length1, hold3, outside-day extreme stop. Entry is at the completed outside day's close; its stop first becomes active next day, so the entry day's earlier low/high cannot stop it. The omitted tick offset is explicitly adapted to strict penetration with boundary fill, or observed open if gapped. Stop precedes the later close/time orders. Same-direction signals do not pyramid or reset the holding clock/stop; opposite close signals reverse. length/hold/stop_ref variations are research variants: stop_ref1 changes the boundary to the prior range, but does not claim literal CD parity (CD2/2 also resets entrybar on repeated signals). [Unstated choices, honest count 5 (R4 #400/#408)] (1) the omitted tick offset becomes strict penetration with a boundary fill; (2) the stop is active from the next day; (3) the stop precedes the later close/time orders; (4) same-direction signals do not pyramid or reset; (5) an opposite close signal reverses."),
        // R4 #1003: the one-day trade of the 1987 edition (D038147), printed p.295-297; row 40 of catalog-1214/missed-rules/DECIDE-1228.tsv
        d("kftsm_keyrev_day", "Key reversal, one-day trade", "Ch 13 · Reversal patterns (1987 edition)", "Short", Live, &[
            "F|\"Key Reversal. The current high (low) was above (below) the prior high (low), and the current close was below (above) the prior close\" (Kaufman, The New Commodity Trading Systems and Methods, 1987, p.295)",
            "E|\"a short position can be entered on the close of a downward key reversal day\" (p.297)",
            "X|\"then closed out on the open or sometime during the following day\" (p.297)",
            "F|Option stop (off): \"A typical stop when using reversal day bars is to use the low of the day (in an upward reversal) for an exit.\" (Link, High Probability Trading, p.164); mirrored at the high for the short",
        ], "[Unstated, R4 #339: (1) the 1-day filter of p.295 is applied (yesterday's close moved against the reversal), the filter Table 13-15 summarises; (2) the exit is the next open, the first of the two p.297 names (option: next close); (3) only the short trade is printed; the mirrored long on an upward key reversal is an option, off by default.] The book says the reversal \"does not stand alone as a trading method\" (p.297). Its figures (p.296) are day counts, not money results, so nothing is compared as a result. Do not read the high percentages as success rates: in Table 13-14 (T-bonds) the 77% and 81% are 98 of 126 and 75 of 92, the share of the continuing days that the 1-day filter keeps; 63% of all 199 reversals down continued at the next open and 46% at the next close. Table 13-15 repeats the 77% and 81% for T-bonds and prints 88% and 83% for 79 S&P reversals. Independent recomputation of the default on Norgate &SP (1982-05-05 to 2020-09-10): 1,203 shorts, 640 lower at the next open (53%), sum +298.2 points before costs; covering at the next close instead: 513 winners, -939.35 points."),
        d("kftsm_donchian_4wk", "Donchian Four-Week Rule", "Ch 5 · N-day breakout", "Long/Short", Live, &[
            "E|\"1. Go long (and cover shorts) when the current price exceeds the highs of the previous four full calendar weeks.\" (p.177)",
            "E|\"2. Sell short (and liquidate longs) when the current price falls below the lows of the previous four full calendar weeks.\" (p.177)",
            "X|Always in the market: a position is closed only by the opposite signal, which reverses it (the code's only exit; no stop or target is given)",
        ], "Calendar weeks Monday-Sunday; the four weeks before the current week. Stop entry at the level, or the open if gapped. Rule 3 (futures roll) does not apply to an index. If a flat bar breaks both levels the bar is skipped [order unknown]. Differs from cov_tc_4week_reversal (20 trading days, Covel) by using calendar weeks."),
        // ------------------------------------------------ Ch 17 adaptive (TSM Adaptive systems driver)
        d("kftsm_kama", "KAMA adaptive moving average system", "Ch 17 · Adaptive techniques", "Long/Short", Live, &[
            "F|KAMA = KAMA[1] + sc*(close - KAMA[1]); sc = [ER*(fastest - slowest) + slowest]^2, fastest = 2/(2+1), slowest = 2/(30+1), ER over 10 periods (p.603-605; TSMKAMA CD Ch17: fastend .666, slowend .0645)",
            "E|\"if currentbar > period+5 and absvalue(change) > sdfilter*SD and absvalue(trend - trend[1]) > mfilter then: if trend > trend[1] and signal <> 1 then buy on close; if trend < trend[1] and signal <> -1 then sell on close\" change = trend - trend[1], SD = stddev(change[1],20) (TSM Adaptive systems, CD Ch17, system(1), period(10), mfilter(0), sdfilter(.1))",
            "X|Always in the market: a position is closed only by the opposite signal, which reverses it (the code's only exit; no stop or target is given)",
        ], "CD driver defaults period10, sdfilter.1, mfilter0; CD function constants.666/.0645, not rounded prose replacements. First observed close seed; unavailable initial ER history uses ER1. The CD assumes platform prehistory/MaxBarsBack that is not supplied: this initial-history convention is declared. Zero noise retains the CD ER1. Filter SD is population SD of the previous20 trend changes, excluding today's change. Nonzero mfilter is an instrument-local point research threshold, not a converted USD amount. Selected baselines only, no original-study reproduction. [Unstated choices, honest count 4 (R4 #400/#408)] (1) the seed is the first observed close; (2) unavailable initial ER history uses ER1; (3) zero noise retains ER1; (4) the filter SD is the population SD of the previous 20 trend changes, excluding today. Option, off by default (p.er_exit, pdf p.605; 0.40, also 0.25 to 0.30): out at the close on the first fall of the efficiency ratio after it was above the level; the next entry is the next signal to the other side."),
        d("kftsm_adapt_exp", "Adaptive driver: exponential benchmark", "Ch 17 · Adaptive techniques", "Long/Short", Live, &[
            "F|\"system = 0, exponential smoothing benchmark\": trend = SmoothedAverage(close,period) (TSM Adaptive systems, CD Ch17)",
            "E|Same standard-deviation-filtered direction rules as kftsm_kama",
            "X|Always in the market: a position is closed only by the opposite signal, which reverses it (the code's only exit; no stop or target is given)",
        ], "CD driver period10, sdfilter.1, mfilter0. SmoothedAverage has no supplied platform initialization: first full-period mean and alpha1/period are the declared engine convention. Previous20 trend changes supply the population SD filter. This filtered driver is distinct from the unfiltered Chapter8 benchmark. Selected-baseline verification only. [Unstated choices, honest count 2 (R4 #400/#408)] (1) the SmoothedAverage seed is the first full-period mean with alpha 1/period; (2) the filter SD is the population SD of the previous 20 trend changes."),
        d("kftsm_vidya", "Adaptive driver: Chande VIDYA", "Ch 17 · Adaptive techniques", "Long/Short", Live, &[
            "F|VIDYA = k*sc*close + (1 - k*sc)*VIDYA[1], k = stddev(close,period)/stddev(close,histper), sc = 2/(period+1) (TSMVIDYA, CD Ch17; p.606)",
            "E|system = 3, TSMVIDYA(period, per2) with the kftsm_kama direction rules (TSM Adaptive systems, period(10), per2(50), sdfilter(.1))",
            "X|Always in the market: a position is closed only by the opposite signal, which reverses it (the code's only exit; no stop or target is given)",
        ], "CD driver period10, per2=50, sdfilter.1, mfilter0. Full historical volatility window is required; first complete window seeds with its observed close and earlier values stay unavailable. Later zero historical variance carries the prior trend without a signal (declared 0/0 convention). No volatility-ratio clipping. histper must exceed period. The CD has no MaxBarsBack settings, so initial-history parity with TradeStation is not certified. Selected-baseline verification only. [Unstated choices, honest count 3 (R4 #400/#408)] (1) the first complete histper window seeds with the observed close; (2) zero historical variance carries the prior trend (0/0 convention); (3) no volatility-ratio clipping is applied."),
        d("kftsm_adapt_r2", "Adaptive driver: correlation R2 trend", "Ch 17 · Adaptive techniques", "Long/Short", Live, &[
            "F|AR2 = AR2[1] + R2*(close - AR2[1]), R2 = power(correlation(currentbar, close, period), 2) (TSMAdaptiveR2, CD Ch17)",
            "E|system = 2 with the kftsm_kama direction rules (TSM Adaptive systems, period(10), sdfilter(.1))",
            "X|Always in the market: a position is closed only by the opposite signal, which reverses it (the code's only exit; no stop or target is given)",
        ], "CD function uses squared Pearson price/time correlation, not the printed (r+1)/2 or residual-series variant on PDF608, which are options (not the default, R4 #1207): method = 1, (r+1)/2 of price against time, closes seed the first 9 bars; method = 2, (r+1)/2 of the correlation of close minus its linear-regression value against time, closes seed the first 16 bars (the page leaves the start to the platform); both use the printed period 9, the period setting is not used, and zero variance carries the prior trend. Until a full correlation window exists, observed closes seed the trend; zero price variance uses R2=0 and carries the prior trend. These unavailable-history/degeneracy conventions are explicit; original MaxBarsBack parity is not certified. Driver defaults10/.1/0 and previous20-change population SD filter. Selected-baseline verification only. [Unstated choices, honest count 5 (R4 #400/#408)] (1) the squared Pearson correlation is used instead of the printed variant; (2) observed closes seed the trend until a full window exists; (3) zero price variance gives R2 = 0 and carries the prior trend; (4) the driver defaults are 10 and .1; (5) the SD filter is the population SD of the previous 20 changes."),
        d("kftsm_adapt_rsi", "Adaptive driver extension: Wilder RSI trend", "Ch 17 · Adaptive techniques", "Long/Short", Live, &[
            "F|TSMAdaptiveRSI, the function on the book's disc (Chapter17, TSM(F) Adaptive RSI, file opened): sc = absvalue(RSI(close,period)/100 - .5)*2; ARSI = ARSI[1] + sc*(close - ARSI[1]); first bar ARSI = close",
            "F|The printed page differs (pdf pp.608-609): sc = RSI(close,period)/100 with no rescaling, period 20, ARSI = close while currentbar <= period. Option printed = 1 runs that version; the default is the disc version with the driver's period 10",
            "E|The CD Adaptive systems introduction explicitly describes adding Adaptive RSI by inserting its function call into the driver. Apply the same prior20-change SD filter and close direction orders as the supplied four systems.",
            "X|Close reversal on the next opposite eligible trend change; no added stop, target, sizing or portfolio rule.",
        ], "Author-described driver extension, not a fifth selector supplied in the CD system. Configurable period10/sdfilter.1/mfilter0 inherit the driver defaults; the printed page and the disc's indicator use 20. The disc function stays the default because the traded driver exists only as the disc program (R4 #937). Option printed = 1 (not the default): the printed page's sc = RSI/100 and period 20, through the same driver; the period setting is not used then. Reuse engine Wilder RSI: first n actual changes seed gain/loss means; flat gain/loss gives RSI50. ARSI starts at the first close and carries until RSI exists. These absent-platform-history/zero-loss conventions are explicit, not TradeStation initialization parity. Selected-baseline verification only. [Unstated choices, honest count 5 (R4 #400/#408)] (1) the driver extension is not in the CD selector; (2) the SD filter uses the prior 20 changes; (3) period 10 is used against the printed 20; (4) Wilder RSI seeding; (5) a flat RSI = 50 and ARSI starts at the first close."),
        // ------------------------------------------------ Ch 21 Hochheimer studies and CD crossovers
        d("kftsm_hh_ma", "Hochheimer single moving average (close penetration)", "Ch 21 · Comprehensive studies", "Long/Short", Live, &[
            "E|\"2. A buy signal occurred on an upwards penetration of the moving average by the closing price; a sell signal occurred on a downward penetration\" \"1. The trend calculation used the closing price only.\" (p.747)",
            "X|\"3. The model is always in the market.\" (p.747)",
            "F|\"4. A trade cannot be executed when the day's high and low price are the same.\" (p.747)",
        ], "No single period is given: Table 21.5 (p.748) lists the best period per market; default 35 = the S&P 500 row (1986-1996: 200 trades, 68 profitable, 34%) [fitted to the book's own table]. Orders at the close on a crossing event; a cross on a high=low day is ignored, without a delayed fill. This research window starts flat and waits for its first eligible crossing, rather than inventing a pre-window position."),
        d("kftsm_hh_cross", "Hochheimer two moving average crossover", "Ch 21 · Comprehensive studies", "Long/Short", Live, &[
            "E|\"2. A buy signal occurred when the short-term average moved above the long-term average; a sell signal occurred when the short-term average moved below the long term.\" (p.749)",
            "X|\"3. The model was always in the market.\" \"4. If the high and low prices of the day were equal ... no trading signals were generated.\" (p.749)",
        ], "Default 17/25 = Table 21.9 S&P 500 row (1996-2003: 154 trades, 42 profitable); Nasdaq 100 row 13/60 (59 trades, 22 profitable) (p.752). Orders at the close on a crossing event; a cross on a high=low day is ignored, without a delayed fill. The selected research window starts flat until its first eligible crossing."),
        d("kftsm_hh_channel", "Hochheimer closing-price channel (N-day breakout)", "Ch 21 · Comprehensive studies", "Long/Short", Live, &[
            "E|\"The penetration, which causes a buy or sell signal, occurs if the daily price closes above or below the high or low, respectively, of the previous N days.\" (p.752)",
            "X|Always in (reversal), as the other Hochheimer models",
        ], "Default N = 100: Table 21.11 (1997-2003) best period for both the Nasdaq 100 (8 trades, 4 profitable) and the S&P 500 (10 trades, 4 profitable); Dow best 35 (20 trades, 7 profitable) (p.753)."),
        d("kftsm_mod_3ma", "Modified 3 moving average crossover", "Ch 21 · Modified 3-crossover", "Long/Short", Live, &[
            "E|\"if ma2 > ma1 and ma3 > ma3[1] then buy at close; if ma2 < ma1 and ma3 < ma3[1] then sell at close\" (TSM Mod 3MA cross, CD Ch21 and p.754, length1(20), length2(5), length3(2))",
            "F|\"Do not enter a new long (or short) position unless the slope of the confirming moving average ... was up (or down).\" (p.754)",
            "X|Always in the market: a position is closed only by the opposite signal, which reverses it (the code's only exit; no stop or target is given)",
        ], "Defaults = code inputs."),
        d("kftsm_4_9_18", "4-9-18 crossover", "Ch 21 · 4-9-18 crossover", "Long/Short", Live, &[
            "E|\"This model, using the same rules as the Modified 3-Crossover System\" with 4, 9 and 18 days (p.754-756): ma1 = 18-day, ma2 = 9-day crossover, ma3 = 4-day confirming slope",
            "X|Always in the market: a position is closed only by the opposite signal, which reverses it (the code's only exit; no stop or target is given)",
        ], "Mapping: the confirming average must be 'equal to or faster than the fastest' (p.754), so 4 confirms the 9/18 crossover. Table 21.13 (1996-2003): Nasdaq 100 79 trades/28 profitable, S&P 500 84/36, Dow 58/23 (p.756)."),
        // ------------------------------------------------ Ch 14, 19, 10
        d("kftsm_moon", "Moon trading (countertrend at new/full moon)", "Ch 14 · Behavioral · The Moon", "Long/Short", Live, &[
            "E|\"A countertrend position is set if the fast stochastic is overbought or oversold and there is a new or full moon\": sell on close if fastk(14) >= 80, buy if <= 20, on a moon day (TSM Moon Trading, CD Ch14)",
            "X|\"if stoch >= 100 - exit then exitlong\" (exit 50); \"if holddays > 0 and ndays >= holddays then exitlong\" (holddays 5); \"if moon = 1 then exitlong\" / \"if moon = -1 then exitshort\" (CD)",
            "F|New/full moon: JDE = 2451550.09765 + 29.530588853k + 0.0001337T^2 - 0.000000150T^3 + 0.00000000073T^4 (k+.5 for full), converted to a calendar date; the moon bar is the first bar dated after the moon's date (CD; p.526)",
        ], "Defaults = CD inputs (fstoch 14, overbot 80, oversold 20, exit 50, holddays 5). The code's start-up indexing can skip all new moons depending on the chart's first date; every new and full moon is used here (the program's stated intent). The chapter prose states a different rule, 'Buy Full, Sell New' (p.525), and prints no program for it; the CD program used here is countertrend at both phases and stays the default (the disc program). Option rule = 1 (not the default, R4 #1207): the printed rule, buy at the close of the first bar after a full moon, sell short at the close of the first bar after a new moon, held until the opposite moon; no stochastic, exit level or holding days."),
        d("kftsm_multi_tf", "Weekly regression slope + daily stochastic", "Ch 19 · Multiple time frames", "Long/Short", Live, &[
            "E|\"long signal: slope must be up and stochastic below low threshold\": slope = LinearRegSlope(weekly close, 50) > 0 and slowk(5) daily < 20 -> buy on close; short mirror with > 80 (TSM Multiple Periods, CD Ch19)",
            "X|\"if slope > 0 then exitshort on close; if slope < 0 then exitlong on close\" (CD)",
        ], "Defaults fast 5, slow 50, 20/80 (CD). Weekly bars are built from the daily data; a week counts once its last bar (Friday or later) has closed, otherwise from the next week's first bar. SlowK = 3-bar average of FastK (TradeStation 'original'; the 2000i legacy smoothing may differ slightly)."),
        d("kftsm_month_end", "Month-end effect", "Ch 10 · Seasonality and the stock market", "Long", Live, &[
            "E|\"buys on the last day of the month, or the second to the last day\" (Merrill, Fosback, Freeburg; p.374)",
            "X|\"then exits the trade on the fourth trading day of the new month\" (p.374)",
        ], "Fills on the close [time of day not given]. p.day=1 buys on the second-to-last day. Last trading day of a month = the next bar falls in a new month (the exchange calendar is known in advance)."),
        d("kftsm_hirsch", "Hirsch November-April", "Ch 10 · Seasonality and the stock market", "Long", Live, &[
            "E|\"He simply bought on the first day of November\" (p.375)",
            "X|\"and sold on the last day of April, holding the position for six months.\" (p.375)",
        ], "Fills on the close of the first/last trading day [time of day not given]."),
        d("kftsm_seasonal_calendar", "Weekly seasonal calendar", "Ch 7 · Seasonality", "Long/Short", Live, &[
            "F|Table 7-8: for each futures delivery month and week of the year, the % of years that week closed up (J. Bernstein); only the printed weeks are listed",
            "E|Buy at the last close before a week printed 64% or higher, sell short before a week of 36% or lower, if the last listed week moved as the calendar said",
            "X|Close at the last close of that week; hold into the next week only if it has the same signal and this week moved as the calendar said",
        ], "Kaufman p.163: \"Weeks of 64% and higher represent upwards moves; weeks of 36% and lower display downward trends\", combined with logic which asks \"Is the market acting in a seasonal manner?\" [Choices, none printed: (1) that test = the last listed week moved in its calendar direction; (2) the continuous contract takes the column of the nearest delivery month after the week; (3) week number = Thursday's day of year / 7, capped at 52.] Printed cells of 37 to 63% are kept in the table and not traded. Silver, currencies and financial markets are left out (advised against on p.163); pork bellies are not held. The signal at a week's last close is known only once the calendar week is over; live, one trades on the last session by the exchange calendar. The table was compiled from history up to Bernstein's book (Seasonal Concepts in Futures Trading, 1986), so results before 1987 are not a test of it, only later years are."),
        // ------------------------------------------------ Needs data
        StrategyDef { needs_series: JILER_SERIES, ..d("kftsm_cot_jiler", "COT positions against their seasonal normal", "Ch 16 · Commitment of Traders", "Long/Short", Live, &[
            "F|Each report: net position of large hedgers, large speculators and small traders as % of open interest, against the average of the same calendar month over the previous six years",
            "E|Buy when hedgers are more net long than normal by the level, large speculators are net long and small traders more net short than normal by the level; sell the mirror",
            "X|Reverse on the opposite reading; a reading with either deviation above 40 points is distrusted",
        ], "Kaufman pp.351-353 (W. L. Jiler): \"large hedgers heavily net long more than normal, large speculators clearly net long, small traders heavily net short more than seasonal\"; \"disregard deviations of less than 5%\", be wary of more than 40%; six-year average as in Figure 16-5. [Four open choices: (1) \"heavily\" = the level, default the printed floor of 5; (2) exit, not printed: reverse on the opposite reading; (3) delay: the report is used from its release date and filled at that close; (4) deviation measured in points of % of open interest, the month taken from the release date.] CFTC legacy futures-only data with small-trader positions is held for S&P 500 (138741), T-bonds (020601) and coffee (083731) only; this card is offered on SPY.") },
        d("kftsm_early_patterns", "Fade the open, then join it", "Ch 13 · Time of day", "Long/Short", Live, &[
            "F|The opening direction is the move of the first 5 minutes (p.317, opening momentum)",
            "E|5 minutes after the open trade against that direction; after 20 minutes (or 30) reverse and trade with it",
            "X|Close at the end of the session",
            "A|A day with no print in the first 5 minutes is not traded; after a trading halt an entry waits for the first bar from its time on",
        ], "Kaufman p.282: \"The best opportunity for trading against the trend would be 5 minutes after the open ... After 20 or 30 minutes, the opening reversal should have occurred and a trade may be entered in the same direction as the opening\". [Two open choices: (1) the second entry at 20 or at 30 minutes, both printed; (2) exit, not printed: the fade is reversed by the second entry and that position closes with the session. ] The book measured 76 days of cattle and judged the move too small there; here it runs on SPY and the NIFTY futures minutes."),
        d("kftsm_orb_day", "Opening-range breakout with the 11:00 look", "Ch 13 · Time of day", "Long/Short", Live, &[
            "F|Opening range = the first 15 minutes; support and resistance for the day",
            "E|Buy the upside breakout with the stop below the range (mirror for a downside breakout). If the day's high is tested at 11:00, liquidate; on another upside breakout buy again for the close",
            "X|No test at 11:00: hold to the close. Support broken: close out (option: reverse) and expect the low at the close",
        ], "Kaufman 1987 pp.283-284, after the opening-range breakout. [Four open choices: (1) range length, 15 minutes as the chapter's opening interval; (2) '11:00' = 120 minutes after the open, on every market; (3) test = the bar of one range length from 11:00 reaches the earlier session high, sold at its close; (4) buy again by stop above the high reached by then.] Close out or reverse are both printed (option, default close out). A break is one beyond the level; both sides in one minute: the side nearer the minute's open first; the stop works from the minute after the entry."),
        d("kftsm_first_hour", "First-hour breakout", "Ch 16/19 · Day trading", "Long/Short", Live, &[
            "F|First hour = the first 60-minute bar (DATA2) of the session; avedayrange = average(high - low of DATA3 daily, 10) (TSM 1stHour Breakout, CD Ch16/19)",
            "E|After the first hour, while time of data2 < Sess1EndTime: \"if close[1] < Sess1FirstBarHigh then buy at Sess1FirstBarHigh + 20 point stop; if close[1] > Sess1FirstBarLow then sell at Sess1FirstBarLow - 20 point stop\" on 10-minute bars (CD); do not allow multiple entries in the same direction (stop and reverse)",
            "X|\"if low <= Sess1FirstBarHigh - avedayrange then exitshort at market; if high >= Sess1FirstBarLow[1] + avedayrange then exitlong at market\" (CD); positions are held from day to day (McNutt, S&C V.12:7 p.282)",
        ], concat!("[Declared reading] '20 point' = 0.20 S&P index points: McNutt's source article (Technical Analysis of Stocks & Commodities V.12:7, July 1994, p.282, the code's cited origin) prints \"20 points ($100 for the Standard & Poor's index)\" on the $500-a-point contract; run on SPX only (decision 196(2)), NOT the futures contract. ",
            "[intraday EP, K42] Session-aligned 10-minute bars and the first 60-minute bar built from real 1-minute bars (09:30-16:00 ET), one continuous series across days (positions and the first-hour levels carry overnight); DATA3 = the vault's daily bars (the last completed day). Orders placed at a 10-minute close work in the next bar: market exits at its open, then the stops walked minute by minute (fill at the stop, or the minute's open when it opened through it), one entry per bar; a minute reaching both stops while flat: the one nearer its open first [convention, counted in the last sentence of this note]. ",
            "Kaufman's CD code is a simplified version of McNutt's rules (his anticipated-range reversals, 300/140-point stops and profit trail are not in the code); the code is run as printed. The book traded S&P futures; cash-index shorts are hypothetical. No costs. [Unstated choices, honest count 6 (R4 #400/#408)] (1) '20 point' is read as 0.20 S&P points on SPX; (2) session-aligned 10-minute bars and the first 60-minute bar are built from 1-minute bars as one continuous series; (3) DATA3 is the last completed daily bar; (4) orders at a 10-minute close work in the next bar, market exits at the open then stops minute by minute, one entry per bar; (5) a minute reaching both stops while flat takes the one nearer its open first; (6) the code is run as printed, the McNutt extras being omitted.")),
        d("kftsm_zones", "Jackson trading zones", "Ch 18 · Zones", "Long/Short", Live, &[ // intraday EP block (K48): run in books/n1intra2.rs
            "F|\"if date <> date[1] then begin avghlc = (high of data2 + low of data2 + close of data2) / 3.; avg = average(avghlc,length); top = highest(high of data2,length); bot = lowest(low of data2,length); high2 = avg[1] + top[1] - bot[1]; high1 = 2*avg[1] - bot[1]; low1 = 2*avg[1] - top[1]; low2 = avg[1] + bot[1] - top[1]; midpt = (high1 + low1) / 2.\" length 1, DATA1 10-minute, DATA2 daily (TSM(S) Zones.txt, CD Ch18, after J. T. Jackson 1994); \"six trading zones based entirely on yesterday's prices\" (the CD's text)",
            "E|\"if low <= low1 and low[1] > low1 then begin buy at close; exitlong at low2 stop; exitlong at midpt limit; end else if high >= high1 and high[1] < high1 then begin sell at close; exitshort at high2 stop; exitshort at midpt limit\"",
            "X|\"if marketposition = 1 then begin exitlong at low2 stop; exitlong at midpt limit\"; short mirror at high2 / midpt; no time exit in the code: a position stays open across days until a stop, the midpoint or an opposite entry (TradeStation 'buy'/'sell' reverse)",
            "A|Read: session-aligned 10-minute bars from the 1-minute file, one continuous series across days; DATA2 = the vault's daily bar of the previous trading day. The printed code builds the zones from avg[1]/top[1]/bot[1], variables held on the 10-minute DATA1 series, so at the day's first 10-minute bar TradeStation uses the values set at the previous session's first bar, i.e. the daily bar two sessions back (option lag=1, as the disc program). The default (lag=0, R4 #1212) builds them from yesterday's daily bar, as the page's formula and sentence say ('based entirely on yesterday's prices'). Orders placed at a 10-minute close work in the next bar (the first bar of a day still uses the previous day's zones, as placed). No fixed amounts: SPY, SPX, NIFTY 50, NIFTYBANK as a declared application (Kaufman: futures). Decision #177a re-run on the lag=1 default (lane K50, 2014-01-02..2025-10-21): not flagged (average trade SPY -0.0257% vs SPX -0.0275%, compounded -42.5% vs -42.8%), so the minute result is published on all four tickers; NIFTY cash-index minutes; the same rule passed the tradable-vs-cash check on SPY/SPX.",
            crate::books::n1intra2::MIN,
        ], "Option ma21 (off; R4 #1218, p.621): levels from 21-day averages of high, low and close through yesterday; buy at the close in zone 5, out at a close above it. No published results for the code (Kaufman: 'Readers are encouraged to study this technique'). No costs in the vault's run. Cash-index shorts are hypothetical. [Unstated choices, honest count 5 (R4 #400/#408)] (1) lag = 0 is the default (the printed formula and sentence; the program is on the disc only); (2) session-aligned 10-minute bars form one continuous series; (3) DATA2 is the previous trading day's daily bar; (4) orders at a 10-minute close work in the next bar; (5) the minute path ordering and its ambiguity convention."),
        d("kftsm_nbar_breakout", "Intraday 10-bar breakout", "Ch 16 · Intraday breakout systems", "Long/Short", Live, &[ // run in books/n1intra2.rs
            "E|\"Entry and exit signals could occur during the trading session based on the highs and lows of the previous 10 bars, rather than a new daily high or low.\" (p.598)",
            "X|\"Trades were held overnight and the N-bar calculations continued across days.\" (p.598) The opposite break closes and reverses.",
            crate::books::n1intra2::MIN,
        ], "[2 unstated choices, R4 #1218] 30-minute bars as elsewhere in the chapter; a stop order at the 10-bar high or low, stop and reverse. The page warns that wide swings give several signals a day; all are taken. No printed result."),
        d("kftsm_event_trading", "Economic event trading (Warwick)", "Ch 14 · Event trading", "Long/Short", NeedsData("dated economic releases with expectations: CPI release dates are held, but durable goods, PPI, NAPM, GDP and employment dates and the consensus expectations are not; the holding period and stop are also left to the trader (p.483)"), &[
            "E|\"Buy on the close if the market closes in the upper 20% of the trading range on an event day, and if prices have shown an historic continuation pattern\" (p.483)",
            "X|\"Hold for a predetermined number of days\" \"Use a stop-loss\" (p.483)",
        ], "Holding period and stop are left to the trader as well: also not fully specified."),
        // ------------------------------------------------ Not testable
        d("kftsm_mptdi", "MPTDI step-weighted average", "Ch 8 · Applications of single trends", "Long/Short", NotTestable("Held (R4 #790). The printed gold table is complete (Table 8.1 and text, pdf pp.272-273), but in 40.9% of 2,366 trades on gold futures the entry and the stop lie inside the same day's range and daily bars do not give their order (limit 5%); more than 4 details are also unstated. Reopen only with gold minute data."), &["F|Table 8.1 MPTDI variables for gold (p.272)"], "Futures-specific table."),
        d("kftsm_mart", "Mart's Master Trading Formula", "Ch 8 · Applications of single trends", "Long/Short", NotTestable("the smoothing-constant lookup table and band formula are not printed"), &["E|\"look up a smoothing constant in a modified log-scale table\" (p.276)"], ""),
d("kftsm_trix", "Hutson triple smoothing (TRIX)", "Ch 8/9 · Triple smoothing", "Long/Short", Live, &[
            "F|\"Substituting the log of the price to account for growth, he applied an exponential smoothing three times using the same smoothing constant.\" (p.273)",
            "E|\"A buy signal was generated when the triple-smoothed trendline rose for two consecutive days\" (p.273)",
            "X|\"a sell signal followed a two-day decline in the trendline\" (p.273)",
        ], "[R1-1116, R4 #297/#339: adapted, 5 unstated details (honest count, R4 #400/#408), UNVERIFIED] Unstated in the book: (1) the smoothing period and the seed, 'less than a 20-day equivalent when 2/(n + 1) is used': default n = 9, the first of the two values the book's TRIX section prints ('Typically, 9 and 12 days are used', pdf 332; R4 #1207); 12 is the other (p.period=12; alpha = 2/(n+1)) and all three averages start at the first log close (a warm-up convention, the book gives none); (2) the order and fill: vault reading = at the close of the second consecutive rise (fall); (3) whether the sell signal exits or reverses: vault reading = stop-and-reverse (always in the market after the first signal, as the chapter's other trend systems); (4) a day that is neither a second rise nor a second fall (one up one down, or an exact tie): vault reading = hold the position. Declared application on index, ETF and stock daily closes. The book prints no result for it. [Unstated choices, honest count 5 (R4 #400/#408)] (1) the period n = 10 and alpha = 2/(n+1); (2) all three averages are seeded with the first log close; (3) the fill is at the close of the second consecutive rise or fall; (4) a sell reverses the position (stop-and-reverse); (5) a day that is neither (a tie) holds the position."),
        d("kftsm_weekly_channel", "Weekly price channel (Hochheimer)", "Ch 5 · N-day breakout", "Long/Short", Live, &[
            "E|\"Buy (and close out shorts) if the closing price on Friday exceeds the highest closing price of the past N weeks.\" (p.178)",
            "E|\"Sell short (and close out longs) if the close on Friday is below the lowest closing price of the past N weeks.\" (p.178)",
            "X|\"Because this model is always in the market\" (p.178): a position is closed only by the opposite signal, which reverses it; \"even if penetrated, the position is not liquidated until the close of Friday\"",
        ], "Q391 re-open (lane K3, 24 Nov 2026): the book leaves N open (Hochheimer tested several); labelled readings (3): (1) N = 4 weeks by default (the book's four-week rule of the same section; p.weeks changes it); (2) 'Friday' = the last session of each calendar week in the data (the book: 'a number of weeks end on Thursday due to holidays'), the 'closing price of the past N weeks' = the closes of the last sessions of the N weeks before the current one; (3) the signal is taken at that close, a fill at the close of the week-ending session. Book-printed results are for Hochheimer's 1982 futures study (no figure given)."),
        d("kftsm_4wk_final3m", "Four-Week Rule, final three months", "Ch 5 · N-day breakout", "Long/Short", NeedsData("individual futures contracts with delivery months"), &["E|Plot the four-week high/low from 3 months before delivery, 2.5% stop, exit the last day of the month before delivery (p.177)"], ""),
        d("kftsm_dunnigan", "Dunnigan thrust / one-way formula", "Ch 4 · Dunnigan", "Long/Short", NotTestable("'predetermined percentage' and thrust size per market not given"), &["E|Two of four patterns followed by a thrust (p.121-122)"], ""),
        d("kftsm_nofri", "Nofri congestion-phase system", "Ch 4 · Nofri", "Long/Short", Live, &[
            "F|\"The top of the congestion area is defined as a high, which is immediately followed by two consecutive days of lower closing prices; the bottom of the congestion area is a low price followed by two higher days.\" (5th ed. p.156)",
            "E|\"If prices are within a congestion range and have closed in the same direction for two consecutive days, take the opposite position on the close of day two\" (p.155)",
            "X|Profit on the close of the first day that shows one; while the two-day rule still applies a losing trade is closed and entered again; out when the close leaves the range (p.156). No stop",
            "F|No new signal for 10 days after a 10-day net change at least twice its average over all past data, or for 7 days after a break that returns within two days (p.156, as the author programmed it)",
        ], "[4 unstated choices, R4 #1207] (1) 'almost unchanged' = p.ticks ticks (2 printed 'for example') of the instrument's tick, also on an index or ETF; (2) a broken top or bottom is dropped and the other side stays (the page also says a new high or low cancels the area: p.cancel=1); (3) a break, and leaving the range, are judged on closes, not on the day's high or low; (4) the top is the day's High and the bottom the day's Low, not the close. Options, off by default: p.nowait=1 removes both waits (the 4th ed. only suggests them), p.stop=1 adds a stop at the range edge. The book prints a wheat chart and no figures."),
        d("kftsm_season_windows", "Seasonal windows (heating oil, soybeans, UAL)", "Ch 10 · Seasonal filters", "Long/Short", Live, &[
            "E|Heating oil: best selection long Aug 1 to Nov 1, short Nov 1 to Mar 1; full year long Apr 1 to Oct 1, short Nov 1 to Mar 1. Soybeans: best long Mar 1 to Jul 1, short Jul 1 to Nov 1; full year short Jul 1 to Mar 1. UAL: best long Apr 1 to Jun 1, short Sep 1 to Nov 1 and in January; full year long Apr 1 to Oct 1, short Oct 1 to Apr 1 (p.370)",
            "A|The page says such patterns may be used alone or as a filter (p.371); here they are traded alone, in and out at the close.", "X|Each window ends at the close of the first session of the next stated month",
        ], "[1 unstated choice, R4 #1218] entry and exit at the close of the first session of the stated month. The windows were picked from the same years they describe (1969 to 1993), so results on those years are not a test; none of the book's UAL years are held (the ticker starts 2006). Heating oil, soybeans and United Airlines only."),
        d("kftsm_regression_channel", "Regression channel breakout", "Ch 4 · Channel breakout", "Long/Short", Live, &[
            "F|Least-squares line of the closes since the last swing high or low, bands at the farthest high and low, projected one day ahead (p.132-133; 5th ed. p.168-169)",
            "E|\"if the trend is down and prices come within 15% of the upper band (based on the channel width), we would enter a new short position\" (5th ed. p.169); long the same way at the lower band in an uptrend",
            "X|\"The trade is closed out if the price breaks above the upper channel line in a downtrend or the lower channel line in an uptrend.\" (p.169), judged on the close, which the book calls more conservative",
        ], "[3 unstated choices, R4 #1207] (1) the minimum swing value is not given: 2.5 %; (2) 'come within 15%' is judged on the close, entered on that close; (3) a break only closes the trade and opens no opposite one (p.reverse=1: it does)."),
d("kftsm_moving_channel", "Moving channel (midpoint + range)", "Ch 4 · Moving channels", "Long/Short", Live, &[
            "F|\"the average of the high, low, and close to designate the center of the channel ... the upper and lower bands are constructed using the average daily range. The midpoint of the price move M and range R can be calculated over the past n days\" (p.135); the bands forecast for the next day: U(t+1) = M(t) + (M(t) - M(t-1)) + w R(t), L(t+1) = M(t) + (M(t) - M(t-1)) - w R(t)",
            "E|\"A long position is taken when the new price P(t+1) > U(t+1); a short is taken when P(t+1) < L(t+1).\" (p.135)",
            "X|The profit objective is optional (\"If a channel profit objective is needed\", 2wR beyond the band): not coded; the position is held until the opposite band is broken",
        ], "[R1-1116, R4 #297/#339: adapted, 5 unstated details (honest count, R4 #400/#408), UNVERIFIED] Unstated in the book: (1) n, the number of days: vault reading n = 20 (p.n); (2) the scaling factor w: vault reading w = 1.0 (p.w); (3) how a band break is traded: vault reading = a stop order at the band computed on the prior day's data, filled at the band, or at the open when the open is already beyond it, and when one bar breaks both bands the band nearer the open is taken (upper on a tie; the order within the bar is unknown, counted for #240 in the gate text); (4) the exit: vault reading = stop-and-reverse at the opposite band (always in the market after the first break; the optional profit objective is not coded). Stated and read literally: M = n-day average of (high + low + close)/3, R = n-day average of (high - low). Declared application on index, ETF and stock daily bars. [Unstated choices, honest count 5 (R4 #400/#408)] (1) n = 20; (2) w = 1.0; (3) a band-break stop fills at the band or at the open; (4) when both bands break in one bar the nearer to the open is taken; (5) the exit is stop-and-reverse, the profit objective not being coded."),
        d("kftsm_momentum_fade", "Momentum extremes fade (bounds at two standard deviations)", "Ch 9 · Momentum", "Long/Short", Live, &[
            "F|\"the band is formed by the zero line, plus or minus two standard deviations\" (p.120)",
            "E|\"Enter a new long position when the momentum value penetrates the lower bound and a new short position when the value penetrates the upper bound\"; also on the first turn after it, on the recross, or after t days outside (pp.120-121)",
            "X|\"Close-out long positions or cover shorts when the momentum value satisfies the entry condition for a reverse position\"; also at the zero line, at one standard deviation beyond it, or on a recross of zero (p.121)"],
            "[Unstated: (1) momentum = close minus the close span days ago, span 10; (2) the standard deviation is measured on the last window (100) momentum values; (3) t = 3 days for entry form 4.] The book gives the two-standard-deviation band as one of three ways to set the bounds; the other two (by eye, share of the maximum) are not coded. Entry form and exit are printed alternatives. The protective stops on p.121 are optional and not coded."),
        d("kftsm_macd_threshold", "MACD crossover with thresholds", "Ch 9 · MACD", "Long/Short", NotTestable("thresholds 'based on observing the MACD movement for less than one year' on one chart"), &["E|Sell only after MACD above +2.00, buy only below -2.00 (p.318-319)"], ""),
        d("kftsm_holiday", "Pre-holiday strategy (Fosback)", "Ch 10 · Seasonality", "Long", NotTestable("same trade as the card mzwws_preholiday when 'major holiday' is read as Merrill's seven (R4 #797): run that card"), &["E|\"bought two days prior to a major holiday and exited on the day prior to the holiday\" (p.374)"], ""),
        d("kftsm_january_barometer", "January barometer", "Ch 10 · Seasonality", "Long/Short", NotTestable("Table 10.15 gives an expectation (bullish/bearish), not entry and exit orders"), &["F|First 5 days and January direction -> expectation for Feb-Dec (p.375-376)"], ""),
        d("kftsm_directional_parabolic", "Directional Parabolic System", "Ch 9 · Directional parabolic", "Long/Short", Live, &[
            "E|\"If the ADX is up, take only long Parabolic System trades; if the ADX is down, take only short trades.\" \"A trade may be entered at the time they agree.\" (p.341). 'Up' = the 14-day +DM sum above the -DM sum",
            "E|\"If no position is held, the Directional Movement equilibrium point is used (the high or low of the day on which the +DM14 crosses the -DM14).\" (p.341)",
            "X|\"If a position is held, the Parabolic stop is used\" (p.341); it closes, and a new position is opened only if Directional Movement agrees with the new direction",
        ], "[2 unstated choices, R4 #1207] (1) when the Parabolic turns in the direction of Directional Movement the fill is the turning price; (2) the equilibrium point is a stop order: the crossing day's high or low, when the Parabolic already points that way (p.level=1: only a level, entered on the close beyond it). Parabolic settings 0.02 / 0.02 / 0.2 (Wilder, ch.17). Option p.revision=1 (1980 revision): also close on the close when the ADX stood above both DM lines and turns down; its unclear re-entry is not coded."),
        // ------------------------------------------------ R4 #1040 (lane K4): D016759 (the 593-page edition)
        d("kftsm_weekday_reversal", "Weekday reversal: two days one way, trade the other", "Weekday patterns (D016759)", "Long/Short", Live, &[
            "E|\"if soybeans move higher on Monday and Tuesday, we set a short on Tuesday's close with a 58% chance of a profit on Wednesday\" (D016759 pdf p.324); mirrored long after two down days (p.325)",
            "X|\"If that does not occur, we can hold that short with a 59% chance of recovering at least some of that loss on Thursday. If Wednesday proved profitable ... we would close out the trade.\" (p.324)",
        ], "The book prints odds only, no profit or loss. Choices of this card: a day is up when its close is above the close before it; a week without both a Monday and a Tuesday session gives no trade, and the exit days are the next one or two sessions whatever their weekday. The open-of-Wednesday entry the page suggests for longs is not coded."),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    // Reviewed source-distinct systems each count once. Chapter headings remain
    // presentation groups; a threshold, parameter set or extra market run does
    // not create another method. Pending systems keep their historical groups.
    let reviewed = match id {
        "kftsm_ma" => Some(("kftsm_ma", "Moving average trendline direction", "")),
        "kftsm_exp" => Some(("kftsm_exp", "Exponential smoothing trendline direction", "")),
        "kftsm_lrs" => Some(("kftsm_lrs", "Linear regression slope", "")),
        "kftsm_lr_forecast" => Some(("kftsm_lr_forecast", "Regression forecast breakout", "")),
        "kftsm_weekday" => Some(("kftsm_weekday", "Weekday pattern (sugar)", "")),
        "kftsm_lr_r2" => Some(("kftsm_lr_r2", "Regression slope with R2 filter", "")),
        "kftsm_gustafson" => Some(("kftsm_gustafson", "Four lower closes, price persistency", "")),
        "kftsm_dmi2_colby" => Some(("kftsm_dmi2_colby", "Colby 2-day directional movement", "")),
        "kftsm_pivot_reverse" => Some(("kftsm_pivot_reverse", "Pivot point reversal (Colby)", "")),
        "kftsm_cot_timing" => Some(("kftsm_cot_timing", "Ruggiero COT timing (T-bond report)", "")),
        "kftsm_reversal_day_buy" => Some(("kftsm_reversal_day_buy", "Buy the bearish reversal day", "")),
        "kftsm_monday_fade" => Some(("kftsm_monday_fade", "Monday against the previous week", "")),
        "kftsm_runs_trend" => Some(("kftsm_runs_trend", "Buy a down day in an uptrend", "")),
        "kftsm_drf_ad" => Some(("kftsm_drf_ad", "Waters-Williams A/D oscillator", "")),
        "kftsm_hurst_phase" => Some(("kftsm_hurst_phase", "Hurst phased averages", "")),
        "kftsm_counter_2ma" => Some(("kftsm_counter_2ma", "Fade the fast average inside the slow trend", "")),
        "kftsm_rvi" => Some(("kftsm_rvi", "Ehlers Relative Vigor Index", "")),
        "kftsm_cambridge_hook" => Some(("kftsm_cambridge_hook", "Cambridge Hook", "")),
        "kftsm_two_ma_price" => Some(("kftsm_two_ma_price", "Price above both averages", "")),
        "kftsm_two_trend" => Some(("kftsm_two_trend", "Two trendlines turning", "")),
        "kftsm_yield_curve" => Some(("kftsm_yield_curve", "30y - 10y T-bond spread trend", "")),
        "kftsm_cap_fisher" => Some(("kftsm_cap_fisher", "Fisher of the S&P / small-cap ratio", "")),
        "kftsm_ndb" => Some(("kftsm_ndb", "N-day breakout with close confirmation", "")),
        "kftsm_momentum_fade" => Some(("kftsm_momentum_fade", "Momentum extremes fade", "")),
        "kftsm_keyrev_day" => Some(("kftsm_keyrev_day", "Key reversal one-day trade", "")),
        "kftsm_bb_ma" => Some(("kftsm_bb_ma", "Moving average with Bollinger bands", "")),
        "kftsm_ma_pct_band" => Some(("kftsm_ma_pct_band", "Moving average with percent bands", "")),
        "kftsm_ma_tr_band" => Some(("kftsm_ma_tr_band", "Moving average with true-range bands", "")),
        "kftsm_triple_smooth" => Some(("kftsm_triple_smooth", "Triple exponential smoothing", "")),
        "kftsm_vol_breakout" => Some(("kftsm_vol_breakout", "Volatility breakout", "")),
        "kftsm_keltner" => Some(("kftsm_keltner", "Keltner ten-day moving average rule", "")),
        "kftsm_hh_ma" => Some(("kftsm_hh_ma", "Hochheimer single moving average", "")),
        "kftsm_hh_cross" => Some(("kftsm_hh_cross", "Hochheimer two-average crossover", "")),
        "kftsm_hh_channel" => Some(("kftsm_hh_channel", "Hochheimer closing-price breakout", "")),
        "kftsm_mod_3ma" => Some(("kftsm_mod_3ma", "Modified three-average confirmation", "")),
        "kftsm_4_9_18" => Some(("kftsm_4_9_18", "Four-nine-eighteen confirmation", "")),
        "kftsm_month_end" => Some(("kftsm_month_end", "Month-end effect", "")),
        "kftsm_hirsch" => Some(("kftsm_hirsch", "Hirsch November–April", "")),
        "kftsm_kama" => Some(("kftsm_kama", "KAMA with CD change filter", "")),
        "kftsm_adapt_exp" => Some(("kftsm_adapt_exp", "Exponential benchmark with CD change filter", "")),
        "kftsm_vidya" => Some(("kftsm_vidya", "VIDYA with CD change filter", "")),
        "kftsm_adapt_r2" => Some(("kftsm_adapt_r2", "Squared-correlation adaptive driver", "")),
        "kftsm_adapt_rsi" => Some(("kftsm_adapt_rsi", "Wilder-RSI adaptive driver extension", "")),
        "kftsm_swg" => Some(("kftsm_swg", "Close-scaled swing breakout", "")),
        "kftsm_swing" => Some(("kftsm_swing", "Extremum-scaled percent swing", "")),
        "kftsm_raschke_first_cross" => Some(("kftsm_raschke_first_cross", "First Cross with Kaufman exit", "")),
        "kftsm_outside_day" => Some(("kftsm_outside_day", "Outside day with outside close", "")),
        "kftsm_directional_parabolic" => Some(("kftsm_directional_parabolic", "Directional Parabolic", "")),
        "kftsm_regression_channel" => Some(("kftsm_regression_channel", "Regression channel", "")),
        "kftsm_nbar_breakout" => Some(("kftsm_nbar_breakout", "Intraday 10-bar breakout", "30-minute")),
        "kftsm_nofri" => Some(("kftsm_nofri", "Nofri congestion phase", "")),
        "kftsm_season_windows" => Some(("kftsm_season_windows", "Seasonal windows", "")),
        "kftsm_fc_bb_abx" => Some(("kftsm_fc_bb_abx", "Two-band half-position profit taking", "")),
        "kftsm_trix" => Some(("kftsm_trix", "Hutson log triple smoothing (two-day rule)", "")),
        "kftsm_moving_channel" => Some(("kftsm_moving_channel", "Moving channel breakout", "")),
        _ => None,
    };
    if reviewed.is_some() { return reviewed; }
    Some(match id {
        "kftsm_ma" => ("kftsm_trend6", "Six major trend systems", "Moving average"),
        "kftsm_exp" => ("kftsm_trend6", "Six major trend systems", "Exponential smoothing"),
        "kftsm_lrs" => ("kftsm_trend6", "Six major trend systems", "Linear regression slope"),
        "kftsm_ndb" => ("kftsm_trend6", "Six major trend systems", "N-day breakout"),
        "kftsm_swg" => ("kftsm_trend6", "Six major trend systems", "Swing breakout"),
        "kftsm_pf" => ("kftsm_trend6", "Six major trend systems", "Point-and-figure"),
        "kftsm_swing" => ("kftsm_trend6", "Six major trend systems", "Percent swing (Ch 5)"),
        "kftsm_bb_ma" | "kftsm_fc_bb_abx" | "kftsm_ma_pct_band" | "kftsm_ma_tr_band" | "kftsm_keltner" => ("kftsm_bands", "Trend bands", ""),
        "kftsm_triple_smooth" | "kftsm_trix" => ("kftsm_smooth", "Multiple smoothing", ""),
        "kftsm_kama" | "kftsm_adapt_exp" | "kftsm_vidya" | "kftsm_adapt_r2" => ("kftsm_adaptive", "Adaptive trend driver", ""),
        "kftsm_hh_ma" | "kftsm_hh_cross" | "kftsm_hh_channel" | "kftsm_mod_3ma" | "kftsm_4_9_18" => ("kftsm_hochheimer", "Hochheimer / crossover studies", ""),
        "kftsm_month_end" | "kftsm_hirsch" | "kftsm_holiday" | "kftsm_january_barometer" => ("kftsm_seasonal", "Stock-market seasonality", ""),
        "kftsm_donchian_4wk" | "kftsm_weekly_channel" | "kftsm_4wk_final3m" => ("kftsm_breakout", "Calendar breakouts", ""),
        s if s.starts_with("kftsm_") => (s_static(s), "Kaufman TSM", ""),
        _ => return None,
    })
}
/// R1-1116: Kaufman p.135 moving channel. M = n-day mean of (H+L+C)/3, R = n-day mean of (H-L); bands for the next day
/// M(t) + (M(t)-M(t-1)) +/- w R(t); a stop at the band, filled at the band or at the open when the open is beyond it; always reversed.
fn moving_channel(x: &Ctx, from: usize, to: usize, n: usize, w: f64) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let tp: Vec<f64> = (0..c.len()).map(|i| (h[i] + l[i] + c[i]) / 3.).collect();
    let rg: Vec<f64> = (0..c.len()).map(|i| h[i] - l[i]).collect();
    let (m, r) = (sma(&tp, n), sma(&rg, n));
    let mut b = Bk::new(x, from, to);
    for i in from.max(n + 1)..=to {
        let (ub, lb) = (m[i - 1] + (m[i - 1] - m[i - 2]) + w * r[i - 1], m[i - 1] + (m[i - 1] - m[i - 2]) - w * r[i - 1]);
        let eps = 1e-9 * ub.abs().max(1.); // a band equal to the high or low to rounding is a touch, not a break (prices have 2-4 decimals)
        let (up, dn) = (h[i] > ub + eps, l[i] < lb - eps);
        let go_long = match (up, dn) { (true, false) => true, (false, true) => false, (true, true) => (o[i] - ub).abs() <= (o[i] - lb).abs(), _ => continue };
        if go_long { b.go(i, 1, o[i].max(ub), "stop", "upper channel band broken"); } else { b.go(i, -1, o[i].min(lb), "stop", "lower channel band broken"); }
    }
    b.done()
}
/// Nofri congestion phase (Kaufman 5th ed. pp.155-156). All fills on the close; `tol` merges "almost unchanged" days.
fn nofri(x: &Ctx, from: usize, to: usize, ticks: f64, cancel: bool, waits: bool, stop: bool) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let tol = ticks * x.market_tick();
    let mut b = Bk::new(x, from, to);
    let mut days: Vec<(usize, i8)> = vec![]; // counted bar, direction from the counted bar before it
    let (mut top, mut bot) = (None::<f64>, None::<f64>);
    let (mut up_out, mut dn_out) = (None::<usize>, None::<usize>);
    let (mut sum, mut wait) = (0f64, 0usize);
    for i in 0..=to {
        if stop {
            match (b.pos(), top, bot) {
                (1, _, Some(v)) if l[i] <= v => b.go(i, 0, o[i].min(v), "stop", "stop at the range bottom"),
                (-1, Some(v), _) if h[i] >= v => b.go(i, 0, o[i].max(v), "stop", "stop at the range top"),
                _ => {}
            }
        }
        if i >= 10 {
            let m = (c[i] - c[i - 10]).abs();
            sum += m;
            if waits && m > 0. && m >= 2. * sum / (i - 9) as f64 { wait = wait.max(i + 10); }
        }
        let outside = top.map_or(false, |v| c[i] > v) || bot.map_or(false, |v| c[i] < v);
        // a break back inside within two days was false (wait 7 days); still outside on the second day after = the level is gone
        let mut broke = false;
        for (level, out, sign) in [(&mut top, &mut up_out, 1.), (&mut bot, &mut dn_out, -1.)] {
            let Some(v) = *level else { *out = None; continue };
            if sign * (c[i] - v) > 0. {
                if i - *out.get_or_insert(i) >= 2 { *level = None; *out = None; broke = true; }
            } else if out.take().is_some() && waits { wait = wait.max(i + 7); }
        }
        if broke && cancel { (top, bot) = (None, None); }
        let dir = match days.last() {
            None => 0,
            Some(&(k, _)) if (c[i] - c[k]).abs() <= x.dollars(i, tol) + 1e-9 => 2,
            Some(&(k, _)) => if c[i] > c[k] { 1 } else { -1 },
        };
        let counted = dir != 2;
        if counted {
            days.push((i, dir));
            let n = days.len();
            if n >= 3 {
                let ((p, _), (a, d1), (_, d2)) = (days[n - 3], days[n - 2], days[n - 1]);
                let before = if n >= 4 { days[n - 4].0 } else { p };
                if top.is_none() && d1 < 0 && d2 < 0 && h[p] >= h[before].max(h[a]).max(h[i]) { top = Some(h[p]); }
                if bot.is_none() && d1 > 0 && d2 > 0 && l[p] <= l[before].min(l[a]).min(l[i]) { bot = Some(l[p]); }
            }
        }
        let held = b.cur.as_ref().map(|t| (t.dir, t.legs[0].px));
        if let Some((d, px)) = held {
            if d * (c[i] - px) > 0. { b.at_close(i, 0, "profit on the close"); }
            else if outside { b.at_close(i, 0, "close outside the range"); }
        }
        let inside = matches!((top, bot), (Some(t), Some(v)) if v < t && c[i] <= t && c[i] >= v);
        let n = days.len();
        if counted && inside && i >= wait && n >= 2 && days[n - 1].1 != 0 && days[n - 1].1 == days[n - 2].1 {
            if b.pos() == -days[n - 1].1 && i >= from { b.exit(i, c[i], "closed and entered again"); }
            b.at_close(i, -days[n - 1].1, "two closes in one direction inside the range");
        }
    }
    b.done()
}
/// Wilder's Directional Parabolic (Kaufman p.341): Parabolic turns filtered by the 14-day Directional Movement.
fn directional_parabolic(x: &Ctx, from: usize, to: usize, level_only: bool, revision: bool) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let flips: std::collections::HashMap<usize, (i8, f64)> = parabolic(x, 0, to, 0.02, 0.02, 0.2).iter().map(|t| (t.legs[0].i, (t.dir as i8, t.legs[0].px))).collect();
    let (pdi, ndi) = crate::books::lbi12::dm_local(x, 0, to, 14);
    let adx = crate::connors::dmi(x.r, 14).1;
    let mut b = Bk::new(x, from, to);
    let (mut par, mut up, mut cross) = (1i8, None::<bool>, None::<(i8, f64)>);
    for i in 1..=to {
        // Directional Movement as known at the previous close
        let flip = flips.get(&i).copied();
        let was = par;
        if let Some((d, _)) = flip { par = d; }
        if let Some(u) = up {
            let dm: i8 = if u { 1 } else { -1 };
            if let Some((d, px)) = flip {
                if d == dm { b.go(i, d, px, "stop", "Parabolic turns with Directional Movement"); }
                else if b.pos() == -d { b.go(i, 0, px, "stop", "Parabolic stop"); }
            } else if let Some((d, lvl)) = cross {
                if b.pos() == 0 && d == dm && was == d && !level_only && (if d > 0 { h[i] >= lvl } else { l[i] <= lvl }) {
                    b.go(i, d, if d > 0 { o[i].max(lvl) } else { o[i].min(lvl) }, "stop", "equilibrium point of the DM cross");
                } else if b.pos() == 0 && d == dm && par == d && level_only && d as f64 * (c[i] - lvl) > 0. {
                    b.at_close(i, d, "close beyond the DM cross day");
                }
            }
        }
        if revision && b.pos() != 0 && i >= 2 {
            let both = 100. * pdi[i - 1].max(ndi[i - 1]);
            if adx[i - 1] > both && adx[i] < adx[i - 1] { b.at_close(i, 0, "ADX turns down above both DM lines"); }
        }
        if pdi[i].is_finite() && (pdi[i] - ndi[i]).abs() > 1e-12 { // equal sums differ by float noise
            let now = pdi[i] > ndi[i];
            if up.map_or(false, |u| u != now) { cross = Some(if now { (1, h[i]) } else { (-1, l[i]) }); }
            up = Some(now);
        }
    }
    b.done()
}
/// Kaufman pp.132-133: channel around the regression line of the closes since the last swing point, projected one bar.
fn regression_channel(x: &Ctx, from: usize, to: usize, pc: f64, reverse: bool) -> Vec<Trade> {
    let (h, l, c) = (&x.h, &x.l, &x.c);
    let mut b = Bk::new(x, from, to);
    let (mut last, mut ih, mut il, mut anchor) = (0i8, 0usize, 0usize, None::<usize>);
    for i in 1..=to {
        if let Some(a0) = anchor.filter(|&a0| i - a0 >= 3) {
            let m = (i - a0) as f64;
            let (mx, my) = ((m + 1.) / 2., c[a0..i].iter().sum::<f64>() / m);
            let (mut sxy, mut sxx) = (0., 0.);
            for k in a0..i { let dx = (k - a0 + 1) as f64 - mx; sxy += dx * (c[k] - my); sxx += dx * dx; }
            let slope = sxy / sxx;
            let line = |k: usize| my + slope * ((k - a0 + 1) as f64 - mx);
            let above = (a0..i).map(|k| h[k] - line(k)).fold(f64::MIN, f64::max);
            let below = (a0..i).map(|k| line(k) - l[k]).fold(f64::MIN, f64::max);
            let (up, dn) = (line(i) + above, line(i) - below);
            let zone = 0.15 * (up - dn);
            if b.pos() > 0 && c[i] < dn { b.at_close(i, if reverse { -1 } else { 0 }, "close below the lower channel line"); }
            else if b.pos() < 0 && c[i] > up { b.at_close(i, if reverse { 1 } else { 0 }, "close above the upper channel line"); }
            else if b.pos() == 0 && slope < 0. && c[i] >= up - zone && c[i] <= up { b.at_close(i, -1, "within 15% of the upper band, downtrend"); }
            else if b.pos() == 0 && slope > 0. && c[i] <= dn + zone && c[i] >= dn { b.at_close(i, 1, "within 15% of the lower band, uptrend"); }
        }
        // swing points by the minimum swing value: found only after the fact
        if h[i] > h[ih] { ih = i; }
        if l[i] < l[il] { il = i; }
        if last != 1 && l[i] < h[ih] * (1. - pc) { (last, anchor, il) = (1, Some(ih), i); }
        else if last != -1 && h[i] > l[il] * (1. + pc) { (last, anchor, ih) = (-1, Some(il), i); }
    }
    b.done()
}
/// Dunnigan's Percentage Wheat (New Blueprints pp.112-119): 2.5 %/3-day swings; reverse on a 2.5 % turn from a double bottom or top.
pub(crate) fn percentage_wheat(x: &Ctx, from: usize, to: usize, pc: f64, near: f64, days: usize) -> Vec<Trade> {
    let mut b = Bk::new(x, from, to);
    // d: +1 in a downswing (waiting for the rise), -1 in an upswing; `past` = confirmed extremes of each side
    let (mut d, mut ext, mut past) = (1.0f64, 0usize, [Vec::<f64>::new(), Vec::new()]);
    let mut pend: Option<(f64, usize, f64)> = None; // signal owed by the last swing: (direction, bar of its extreme, level)
    for i in 1..=to {
        let px = |k: usize, lo: bool| if lo { x.l[k] } else { x.h[k] };
        let base = px(ext, d > 0.);
        let lvl = base * (1. + d * if i - ext >= days { pc } else { 0.06 });
        if (px(i, d < 0.) - lvl) * d >= 0. {
            let side = &mut past[(d < 0.) as usize];
            pend = side.iter().rev().take(2).any(|&v| (base / v - 1.).abs() <= near).then(|| (d, ext, base * (1. + d * pc)));
            side.push(base);
            (d, ext) = (-d, i);
        } else if (px(i, d > 0.) - base) * d < 0. {
            ext = i;
        }
        // 6 % in fewer than `days` days makes the swing but no signal: it waits for day `days` (p.118)
        if let Some((s, _, at)) = pend.filter(|&(s, e, at)| i - e >= days && (px(i, s < 0.) - at) * s >= 0.) {
            let fill = if (x.o[i] - at) * s > 0. { x.o[i] } else { at };
            b.go(i, s as i8, fill, "stop", if s > 0. { "2.5 % rise from a double bottom" } else { "2.5 % fall from a double top" });
            pend = None;
        }
    }
    b.done()
}
fn s_static(s: &str) -> &'static str {
    catalogue().into_iter().find(|d| d.id == s).map_or("kftsm_other", |d| d.id)
}

/// D016759 p.324: after Monday and Tuesday close the same way, take the other side at Tuesday's close; out at the next
/// close if it shows a profit, else at the one after.
fn weekday_reversal(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let (c, day) = (&x.c, |i: usize| crate::day_number(&x.r[i].date));
    let mut out = Vec::new();
    for i in from.max(2)..=to {
        if (day(i) + 3).rem_euclid(7) != 1 || day(i) - day(i - 1) != 1 { continue; }
        let (a, b) = (c[i - 1] - c[i - 2], c[i] - c[i - 1]);
        let dir = if a > 0. && b > 0. { -1.0 } else if a < 0. && b < 0. { 1.0 } else { continue };
        let exit = if i < to && dir * (c[i + 1] - c[i]) > 0. { Some(i + 1) } else if i + 2 <= to { Some(i + 2) } else { None };
        let e = exit.unwrap_or(to);
        out.push(Trade { dir, legs: vec![Leg { i, px: c[i], w: 1. }], exit_i: e, exit_px: c[e], entry_kind: "close", signal_i: i, open: exit.is_none(), exits: vec![],
            reason: match exit { None => "still open".into(), Some(e) if e == i + 1 => "first day in profit".into(), _ => "second day's close".into() } });
    }
    out
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let fl = |n: f64| vec![p("period", "Calculation period (days)", n, 2., 250., 1.), p("filter", "Trend change filter (whole %, 0 = none)", 0., 0., 2., 0.05), p("lag", "Entry lag (bars)", 0., 0., 5., 1.)];
    let adapt = |extra: Vec<ParamDef>| { let mut v = vec![p("period", "Calculation period", 10., 2., 50., 1.), p("sdfilter", "Std-dev filter on trend change", 0.1, 0., 2., 0.05), p("mfilter", "Minimum trend change (points)", 0., 0., 50., 0.5)]; v.extend(extra); v };
    Some(match id {
        "kftsm_weekday_reversal" => vec![],
        "kftsm_ma" => { let mut v = fl(20.); v.extend([p("vol_high", "No entry, and exit, above mean + k sd of 20-day volatility (0 = off; Kaufman p.882)", 0., 0., 6., 0.5), p("vol_low", "No entry below mean - k sd of 20-day volatility (0 = off)", 0., 0., 3., 0.5), p("volume", "A turn counts only with volume: 0 = off, 1 = 20% above its 10-day average, 2 = above the average + 2 deviations (p.431)", 0., 0., 2., 1.)]); v }
        "kftsm_exp" => { let mut v = fl(20.); v.push(p("kind", "Smoothing: 0 SmoothedAverage (book code), 1 = 2/(n+1), 2 = 1/(n+1) spreadsheet", 0., 0., 2., 1.)); v.push(p("stop_pct", "Fixed stop at the close, % loss (0 = none; p.832)", 0., 0., 10., 0.02)); v }
        "kftsm_lrs" => vec![p("period", "Regression period", 20., 2., 250., 1.), p("filter", "Slope filter", 0., 0., 10., 0.1), p("lag", "Entry lag (bars)", 0., 0., 5., 1.), p("reverse", "1 = buy and sell signals exchanged (p.740, with 3 days)", 0., 0., 1., 1.)],
        "kftsm_weekday" => vec![p("sequence", "0 = sugar rule p.327; 1 = 23 commodities 1976, 2/3 = cattle 70-75/77-84, 4 = metals, 5 = grains, 6 = cotton, 7 = copper, 8 = cocoa, 9 = soybeans, 10 = sugar, 11 = coffee, 12 = pork bellies, 13 = gold, 14 = silver, 15 = Swiss franc, 16 = T-bills, 17 = S&P", 0., 0., 17., 1.)],
        "kftsm_lr_forecast" => vec![p("period", "Regression days n", 60., 3., 250., 1.), p("band", "Band (x Rt): 2 = rule B, 0 = rule A, 1.65 = 90%", 2., 0., 4., 0.05), p("error", "0 = off; else turn only when today's 1-day forecast error passes this many deviations against the position (p.228: 3, with n = 5)", 0., 0., 4., 0.5)],
        "kftsm_lr_r2" => vec![p("period", "Regression days n", 30., 3., 250., 1.), p("r2", "R2 threshold (Table 6.9 value for n)", 0.13, 0., 1., 0.01)],
        "kftsm_gustafson" => vec![p("down", "Lower closes to buy", 4., 1., 10., 1.), p("up", "Higher closes to exit", 5., 1., 10., 1.), p("hold", "Exit after bars", 8., 1., 30., 1.)],
        "kftsm_dmi2_colby" => vec![p("period", "DMI and ADX period", 2., 2., 30., 1.), p("mixed", "Both rules true: 0 = flat, 1 = keep", 0., 0., 1., 1.)],
        "kftsm_pivot_reverse" => vec![p("channel", "0 = close rule (card); 1 = stop order through the last pivot high or low, reversing (pivot channel, p.84)", 0., 0., 1., 1.)],
        "kftsm_cot_timing" => vec![p("lb", "COT Index weeks n", 52., 2., 208., 1.), p("ctrig", "Ctrigger", 30., 0., 100., 5.), p("strig", "Strigger", 50., 0., 100., 5.), p("lag", "Commercials lag, weeks", 1., 0., 8., 1.), p("second", "Second rule: 0 = sell (Kaufman), 1 = buy (Ruggiero)", 0., 0., 1., 1.)],
        "kftsm_reversal_day_buy" | "kftsm_monday_fade" => vec![],
        "kftsm_cap_fisher" => vec![p("n", "Fisher period (weeks)", 4., 2., 52., 1.), p("level", "Overbought / oversold level", 0.8, 0.1, 3., 0.1)],
        "kftsm_yield_curve" => vec![p("n", "Moving average of the spread (days)", 10., 2., 100., 1.),
            p("cross", "Close-crosses-average rule: days of the average (0 = off, the turning average; Alpha Trading p.195: 3)", 0., 0., 20., 1.),
            p("vol", "Close-cross rule: enter only if today's spread move exceeds this times its average over the same days (0 = off)", 1.5, 0., 3., 0.25),
            p("legs", "Spread: 0 = 30y-10y, 1 = 30y-5y, 2 = 10y-5y", 0., 0., 2., 1.)],
        "kftsm_runs_trend" => vec![p("trend", "Trend average (days)", 200., 2., 250., 1.),
                                   p("add", "Sizing: 0 = one position, 1 = Martingale (double after each further down day), 2 = anti-Martingale (double after each up day)", 0., 0., 2., 1.),
                                   p("run", "Take profit after this many up days in a row (0 = printed: 1, or 3 with anti-Martingale)", 0., 0., 4., 1.),
                                   p("cap", "Most doublings; the first position is 1/2^cap of the allocation", 3., 1., 7., 1.),
                                   p("down", "Lower closes in a row before the buy (printed: 1; p.791: 2 or 3)", 1., 1., 3., 1.)],
        "kftsm_drf_ad" => vec![p("alpha", "Smoothing constant (1 = raw DRF)", 0.3, 0.05, 1., 0.05), p("ob", "Overbought zone", 0.65, 0.5, 0.95, 0.05), p("os", "Oversold zone", 0.4, 0.05, 0.5, 0.05)],
        "kftsm_hurst_phase" => vec![p("full", "Full-span average (days); half-span is half of it", 40., 8., 250., 2.)],
        "kftsm_counter_2ma" => vec![p("slow", "Long-term average", 40., 3., 250., 1.), p("fast", "Short-term average", 5., 2., 100., 1.), p("lag", "Entry delay (days)", 0., 0., 1., 1.), p("exit", "Exit: 0 = long-average cross, 1 = only on the opposite entry", 0., 0., 1., 1.)],
        "kftsm_rvi" => vec![p("n", "Calculation period", 10., 2., 60., 1.)],
        "kftsm_cambridge_hook" => vec![p("rsi", "RSI period", 14., 2., 30., 1.), p("level", "Overbought level (buy side: 100 - level)", 60., 50., 90., 5.)],
        "kftsm_two_ma_price" => vec![p("fast", "Faster average", 3., 2., 100., 1.), p("slow", "Slower average", 10., 3., 250., 1.)],
        "kftsm_two_trend" => vec![p("fast", "Faster average", 3., 2., 100., 1.), p("slow", "Slower average", 10., 3., 250., 1.),
            p("exit", "1 = hold until both trendlines point the other way (Rotella pdf 244)", 0., 0., 1., 1.)],
        "kftsm_keyrev_day" => vec![p("filter", "1-day filter: yesterday moved against the reversal (0 = none)", 1., 0., 1., 1.),
            p("exit", "Exit: 0 next open, 1 next close, 2 opposite signal (Rotella pdf 314)", 0., 0., 2., 1.), p("long", "Also buy upward key reversals (mirror, not printed)", 0., 0., 1., 1.), p("beyond", "0 = as printed by Kaufman; Rotella pdf 314: 1 = open also beyond the prior extreme, 2 = close beyond the prior opposite extreme (also the strong form of Drummond p.549)", 0., 0., 2., 1.),
            p("stop", "Stop at the reversal day's high (buys: low): 0 off, 1 on (Link p.164). Acts only with exit = 1; the next-open exit comes first", 0., 0., 1., 1.),
            p("heavy", "Heavy volume only: 1 = above the 20-day average (Drummond), 2 = above the 50-day average (Leizman p.157: use with beyond 1 and long 1); our readings, no volume = no trade", 0., 0., 2., 1.)],
        "kftsm_ndb" => vec![p("period", "Breakout period N", 20., 1., 250., 1.), p("printed", "Window: 0 CD code (N bars), 1 printed Table 8.2 (N-1 bars)", 0., 0., 1., 1.), p("minor", "1 = Keltner minor-trend rule: break of the previous bar's high or low, no close test, always reverse (pp.246-247); N is not used", 0., 0., 1., 1.)],
        "kftsm_swg" => vec![p("swing", "Minimum swing (%)", 2.5, 0.25, 10., 0.25)],
        "kftsm_swing" => vec![p("swing", "Minimum swing (%)", 2.5, 0.25, 10., 0.25), p("active", "Rule (p.149): 0 = conservative, break of the previous swing high / low; 1 = active, on the new swing, next open (SPX, NDX and DJI then start where opens are real: 2014, 2001, 2016)", 0., 0., 1., 1.)],
        "kftsm_pf" => vec![p("mode", "Box: 0 = percent of price (default, R4 #277 (1)); 1 = the book's literal index points (literal 5 points: meaningful on SPX/NDX only)", 0., 0., 1., 1.),
            p("pct", "Percent box (0 = auto: 0.518% = 5 S&P points at the 2003 average 965; 0.410% on NDX/QQQ = 5 NQ points at 1,220)", 0., 0., 5., 0.01),
            p("box", "Literal box size (points, mode 1; Table 5.2: 5)", 5., 0.05, 500., 0.05), p("rev", "Reversal boxes", 3., 1., 5., 1.),
            p("entry", "Entry: 0 = on the signal; 1 = pullback to a set risk (p.224); 2 = second reversal after the signal (p.225). 1 and 2 close on the opposite signal", 0., 0., 2., 1.),
            p("risk", "Pullback entry: boxes of risk from the entry to the stop box", 5., 1., 20., 1.),
            p("trail", "Profit exit: after a column of this many boxes, leave on its reversal and re-enter on the reversal back (p.226: 10; 0 = off)", 0., 0., 50., 1.),
            p("revfirst", "A day with continuation and reversal: plot the reversal (pp.226-227; 0/1)", 0., 0., 1., 1.),
            p("triple", "Davis: buy only an ascending triple top, sell only a triple bottom breakout; a simple opposite signal closes (p.218; 0/1)", 0., 0., 1., 1.)],
        "kftsm_momentum_fade" => vec![p("period", "Momentum span (days)", 10., 1., 100., 1.), p("length", "Days in the standard deviation", 100., 20., 250., 1.),
            p("kind", "Entry: 1 penetration, 2 first turn after it, 3 recross, 4 after hold days outside", 1., 1., 4., 1.), p("hold", "Days outside (entry 4)", 3., 1., 20., 1.),
            p("exit", "Exit: 0 reverse signal, 1 zero line, 2 one std dev beyond zero, 3 recross of zero", 0., 0., 3., 1.)],
        "kftsm_bb_ma" => vec![p("period", "MA / std-dev period", 20., 5., 100., 1.), p("nsd", "Band std devs", 2., 0.5, 4., 0.1)],
        "kftsm_fc_bb_abx" => vec![p("period", "MA / std-dev period", 21., 5., 100., 1.), p("nsd", "Outer band std devs (inner = half)", 2., 0.5, 4., 0.1)],
        "kftsm_ma_pct_band" => vec![p("period", "MA period", 20., 2., 250., 1.), p("pcband", "Band (% of MA)", 2., 0.1, 10., 0.1), p("lower", "Lower band: 0 = disc program MA - MA x %, 1 = printed MA / (1 + %) (p.267)", 0., 0., 1., 1.), p("neutral", "Exit at the average, stay out until the next band (p.77; 1) or at once inside the band (Gunn, PDF p.241; 2)", 0., 0., 2., 1.), p("intraday", "Day high/low through the band enters, through the average exits (p.78; 0/1)", 0., 0., 1., 1.), p("volf", "Enter only on volume 20% above its 10-day average (p.179; 0/1)", 0., 0., 1., 1.)],
        "kftsm_ma_tr_band" => vec![p("period", "MA / ATR period", 20., 2., 250., 1.), p("band", "Band (x average true range)", 5., 0.1, 10., 0.1)],
        "kftsm_triple_smooth" => vec![p("len1", "First smoothing period", 20., 2., 100., 1.), p("len2", "Second smoothing period", 10., 2., 100., 1.), p("len3", "Third smoothing period", 5., 2., 100., 1.)],
        "kftsm_vol_breakout" => vec![p("length", "ATR period", 20., 2., 100., 1.), p("factor", "Volatility factor k", 3., 0.5, 5., 0.1), p("vlag", "1 = previous bar's ATR (text), 0 = include today (CD Ch08)", 1., 0., 1., 1.)],
        "kftsm_raschke_first_cross" => vec![p("osc1", "Fast MA", 3., 2., 10., 1.), p("osc2", "Slow MA", 10., 5., 30., 1.), p("ntrend", "Oscillator smoothing", 16., 5., 40., 1.), p("vfilter", "Trend reach filter", 0., 0., 100., 1.)],
        "kftsm_keltner" => vec![p("period", "Average period", 10., 2., 50., 1.)],
        "kftsm_trix" => vec![p("period", "Smoothing period n (alpha = 2/(n+1); book: typically 9 or 12, under 20)", 9., 2., 19., 1.), p("signal", "Pring p.245: trade TRIX against its EMA of this many days (0 = off, the two-day rule; Pring: period 12, signal 9)", 0., 0., 19., 1.)],
        "kftsm_moving_channel" => vec![p("n", "Midpoint / range days n", 20., 10., 250., 1.), p("w", "Range scaling factor w", 1., 1., 5., 0.1)],
        "kftsm_parabolic" => vec![p("afmin", "Starting AF", 0.02, 0.01, 0.1, 0.01), p("afinc", "AF increment", 0.02, 0.01, 0.1, 0.01), p("afmax", "Maximum AF", 0.2, 0.05, 0.5, 0.01)],
        "kftsm_directional_parabolic" => vec![p("level", "1 = equilibrium point is only a level (enter on the close)", 0., 0., 1., 1.), p("revision", "1 = 1980 ADX exit", 0., 0., 1., 1.)],
        "kftsm_regression_channel" => vec![p("swing", "Minimum swing (%)", 2.5, 0.25, 10., 0.25), p("reverse", "1 = a break also opens the opposite position", 0., 0., 1., 1.)],
        "kftsm_season_windows" => vec![p("year", "0 = best selection, 1 = full year (p.370)", 0., 0., 1., 1.)],
        "kftsm_nofri" => vec![p("ticks", "Almost unchanged close (ticks)", 2., 0., 20., 1.), p("cancel", "A break drops: 0 that side, 1 the whole area", 0., 0., 1., 1.), p("nowait", "1 = no waiting periods", 0., 0., 1., 1.), p("stop", "1 = stop at the range edge", 0., 0., 1., 1.)],
        "kftsm_outside_day" => vec![p("length", "Prior range (days)", 1., 1., 5., 1.), p("hold", "Exit on the close N days after entry", 3., 1., 10., 1.), p("stop_ref", "Stop: 0 outside day's extreme (text), 1 prior range (CD code)", 0., 0., 1., 1.)],
        "kftsm_donchian_4wk" => vec![p("weeks", "Calendar weeks", 4., 1., 12., 1.)],
        "kftsm_weekly_channel" => vec![p("weeks", "Weeks in the channel (book: N, not given; labelled 4)", 4., 1., 26., 1.)],
        "kftsm_kama" => adapt(vec![p("er_exit", "Take profit when the efficiency ratio falls from above this level (0 = off; p.605: 0.40, or 0.25 to 0.30)", 0., 0., 0.9, 0.05)]),
        "kftsm_adapt_exp" => adapt(vec![]),
        "kftsm_adapt_r2" => adapt(vec![p("method", "Smoothing constant: 0 = disc function r squared; printed p.608, period 9: 1 = (r + 1)/2 of price against time, 2 = (r + 1)/2 of the regression residual", 0., 0., 2., 1.)]),
        "kftsm_adapt_rsi" => adapt(vec![p("printed", "1 = printed p.608 formula sc = RSI/100 with period 20 (period box not used)", 0., 0., 1., 1.)]),
        "kftsm_vidya" => adapt(vec![p("per2", "VIDYA history period", 50., 10., 200., 1.)]),
        "kftsm_hh_ma" => vec![p("period", "MA period", 35., 2., 200., 1.)],
        "kftsm_hh_cross" => vec![p("fast", "Fast MA", 17., 2., 100., 1.), p("slow", "Slow MA", 25., 3., 250., 1.)],
        "kftsm_hh_channel" => vec![p("period", "Channel period N", 100., 2., 250., 1.)],
        "kftsm_mod_3ma" => vec![p("length1", "Slow MA", 20., 3., 250., 1.), p("length2", "Fast MA", 5., 2., 100., 1.), p("length3", "Confirming MA", 2., 1., 50., 1.)],
        "kftsm_4_9_18" => vec![p("length1", "Slow MA", 18., 3., 250., 1.), p("length2", "Fast MA", 9., 2., 100., 1.), p("length3", "Confirming MA", 4., 1., 50., 1.)],
        "kftsm_moon" => vec![p("rule", "Rule: 0 = disc program (countertrend with the stochastic), 1 = printed p.525: buy after a full moon, sell after a new moon (the other settings are not used)", 0., 0., 1., 1.), p("fstoch", "Fast stochastic period", 14., 3., 30., 1.), p("overbot", "Overbought", 80., 50., 95., 1.), p("oversold", "Oversold", 20., 5., 50., 1.), p("exit", "Exit level (long exits at 100-exit)", 50., 0., 80., 1.), p("holddays", "Exit after N days (0 = off)", 5., 0., 20., 1.)],
        "kftsm_multi_tf" => vec![p("fast", "Daily slow-K period", 5., 3., 30., 1.), p("slow", "Weekly regression period", 50., 5., 100., 1.), p("overbot", "Overbought", 80., 50., 95., 1.), p("oversold", "Oversold", 20., 5., 50., 1.)],
        "kftsm_month_end" => vec![p("day", "Entry: 0 last trading day, 1 second-to-last", 0., 0., 1., 1.), p("exit_day", "Exit on trading day N of the new month", 4., 1., 10., 1.)],
        "kftsm_hirsch" => vec![p("in_month", "Entry month", 11., 1., 12., 1.), p("out_month", "Exit month", 4., 1., 12., 1.)],
        "kftsm_early_patterns" => vec![p("wait", "Minutes after the open for the second entry (printed: 20 or 30)", 20., 10., 60., 5.),
            p("dir", "Opening direction: 0 = move of the first 5 minutes (p.317), 1 = the gap from the previous close", 0., 0., 1., 1.)],
        "kftsm_orb_day" => vec![p("range", "Opening range in minutes", 15., 5., 60., 5.), p("look", "Minutes after the open for the look at the high / low (11:00 = 120)", 120., 60., 240., 15.),
            p("reverse", "Support broken: 0 = close out, 1 = reverse to the close (both printed)", 0., 0., 1., 1.)],
        "kftsm_seasonal_calendar" => vec![p("month", "Table column: 0 = nearest delivery month after the week, 1-12 = that delivery month", 0., 0., 12., 1.),
                                          p("filter", "Enter only if the last listed week moved as the calendar said (0 = off)", 1., 0., 1., 1.)],
        "kftsm_cot_jiler" => vec![p("level", "Smallest deviation from normal (points of open interest; printed floor 5)", 5., 1., 40., 1.)],
        "kftsm_first_hour" => vec![p("length", "Days in the average daily range (code input 10)", 10., 2., 50., 1.), p("off", "Stop offset beyond the first-hour high/low (S&P points; '20 point' = 0.20)", 0.2, 0., 5., 0.05)], // intraday EP block (K42)
        _ => return None,
    })
}

const JILER_SERIES: &[&str] = &["COT_138741.CommLong", "COT_138741.CommShort", "COT_138741.NonCommLong", "COT_138741.NonCommShort", "COT_138741.NonReptLong", "COT_138741.NonReptShort", "COT_138741.OpenInterest"];

/// pp.351-353: +1 / -1 state from the last report's deviation from the six-year same-month normal.
fn jiler(x: &Ctx, to: usize, level: f64) -> Vec<i8> {
    let code = match crate::futures::ctx_market(x).map(|m| m.sym) {
        Some("&ZB") => "020601",
        Some("&KC") => "083731",
        _ => "138741",
    };
    let mut out = vec![0i8; x.r.len()];
    let col = |f: &str| x.series(&format!("COT_{code}.{f}"));
    let (Some(cl), Some(cs), Some(sl), Some(ss), Some(nl), Some(ns), Some(oi)) = (col("CommLong"), col("CommShort"), col("NonCommLong"), col("NonCommShort"), col("NonReptLong"), col("NonReptShort"), col("OpenInterest")) else { return out };
    let mut hist: Vec<(i32, u32, [f64; 3])> = Vec::new(); // (year, month, net % of hedgers, large specs, small)
    let (mut last, mut state) = (None, 0i8);
    for i in 0..=to {
        let row = [cl[i], cs[i], sl[i], ss[i], nl[i], ns[i], oi[i]];
        if row.iter().all(|v| v.is_finite()) && oi[i] > 0. && last != Some(row) {
            last = Some(row);
            let date = &x.r[i].date;
            let (y, m): (i32, u32) = (date[0..4].parse().unwrap_or(0), date[5..7].parse().unwrap_or(0));
            let net = [0, 2, 4].map(|k| 100. * (row[k] - row[k + 1]) / oi[i]);
            let past: Vec<&[f64; 3]> = hist.iter().filter(|h| h.1 == m && h.0 < y && h.0 >= y - 6).map(|h| &h.2).collect();
            let full = hist.first().is_some_and(|h| h.0 <= y - 6);
            if full && !past.is_empty() {
                let dev = |k: usize| net[k] - past.iter().map(|v| v[k]).sum::<f64>() / past.len() as f64;
                let (h, small) = (dev(0), dev(2));
                if h.abs() <= 40. && small.abs() <= 40. {
                    if h >= level && net[1] > 0. && small <= -level { state = 1; }
                    else if h <= -level && net[1] < 0. && small >= level { state = -1; }
                }
            }
            hist.push((y, m, net));
        }
        out[i] = state;
    }
    out
}

// ---------------------------------------------------------------- order book (one position, full equity)

struct Bk<'a> {
    x: &'a Ctx<'a>,
    from: usize,
    to: usize,
    out: Vec<Trade>,
    cur: Option<Trade>,
}

impl<'a> Bk<'a> {
    fn new(x: &'a Ctx<'a>, from: usize, to: usize) -> Self { Bk { x, from, to, out: vec![], cur: None } }
    fn pos(&self) -> i8 { self.cur.as_ref().map_or(0, |t| t.dir as i8) }
    fn exit(&mut self, i: usize, px: f64, why: &str) {
        if let Some(mut t) = self.cur.take() {
            t.exit_i = i; t.exit_px = px; t.signal_i = i; t.reason = why.into();
            self.out.push(t);
        }
    }
    /// Target position `dir` at price px on bar i (close-out then entry). Entries only inside [from, to]; none on `to`'s close.
    fn go(&mut self, i: usize, dir: i8, px: f64, kind: &'static str, why: &str) {
        if i < self.from || dir == self.pos() { return; }
        if self.cur.is_some() { self.exit(i, px, why); }
        if dir != 0 && (i < self.to || kind != "close") {
            self.cur = Some(Trade { dir: dir as f64, legs: vec![Leg { i, px, w: 1. }], exit_i: i, exit_px: px, reason: String::new(), entry_kind: kind, signal_i: i, open: false, exits: vec![] });
        }
    }
    fn at_close(&mut self, i: usize, dir: i8, why: &str) { let c = self.x.c[i]; self.go(i, dir, c, "close", why); }
    fn done(mut self) -> Vec<Trade> {
        if let Some(mut t) = self.cur.take() {
            t.exit_i = self.to; t.exit_px = self.x.c[self.to]; t.signal_i = self.to; t.reason = "open".into(); t.open = true;
            self.out.push(t);
        }
        self.out
    }
}

/// Hurst phasing (p.409-411). The full-span value of bar t sits at t - F/2, the half-span value at t - H/2.
fn hurst(x: &Ctx, from: usize, to: usize, f: usize) -> Vec<Trade> {
    let hn = f / 2;
    let (lf, lh) = (f / 2, hn / 2);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let (full, half) = (sma(c, f), sma(c, hn));
    let mut cross: Vec<(f64, f64, usize)> = vec![]; // crossing x, y, first bar after it
    let (mut dir, mut target) = (0i8, None::<f64>);
    let mut b = Bk::new(x, from, to);
    for t in 1..=to {
        if let (Some(g), Some((d, px))) = (target, b.cur.as_ref().map(|t| (t.dir, t.legs[0].px))) {
            if d * (g - px) > 0. && (if d > 0. { h[t] >= g } else { l[t] <= g }) {
                b.go(t, 0, if d > 0. { o[t].max(g) } else { o[t].min(g) }, "close", "price objective");
            }
        }
        if t > lf {
            let s = t - lf;
            let (d0, d1) = (half[s - 1 + lh] - full[t - 1], half[s + lh] - full[t]);
            if d0.is_finite() && d1.is_finite() && (d0 < 0.) != (d1 < 0.) {
                let w = d0 / (d0 - d1);
                cross.push(((s - 1) as f64 + w, full[t - 1] + w * (full[t] - full[t - 1]), s));
            }
        }
        if !half[t - 1].is_finite() { continue; }
        let new = if half[t] > half[t - 1] { 1 } else if half[t] < half[t - 1] { -1 } else { dir };
        if new != dir {
            if dir != 0 { b.at_close(t, new, "half-span turned"); }
            (dir, target) = (new, None);
        }
        if cross.len() < 2 || dir == 0 { continue; }
        let ((x1, y1, k1), (x2, y2, k2)) = (cross[cross.len() - 2], cross[cross.len() - 1]);
        let m = (y2 - y1) / (x2 - x1);
        let trend = |v: f64| y2 + m * (v - x2);
        let d = dir as f64;
        let (xe, ye) = (t - lh, half[t]);
        // already across the trend line: the distance is fixed, keep the objective
        if d * (ye - trend(xe as f64)) >= 0. { continue; }
        target = None;
        // lowest (highest) half-span value since the last crossing; the first of equal values
        let mut a: Option<(usize, f64)> = None;
        for s in k2..=xe {
            let v = half[s + lh];
            if a.map_or(true, |(_, best)| d * (v - best) < 0.) { a = Some((s, v)); }
        }
        let Some((xa, ya)) = a else { continue };
        if xa >= xe { continue; }
        let slope = (ye - ya) / (xe - xa) as f64;
        if slope == m { continue; }
        let at = xe as f64 + (trend(xe as f64) - ye) / (slope - m);
        if at <= xe as f64 { continue; }
        let extreme = if d > 0. { lo(l, k2, t + 1) } else { hi(h, k2, t + 1) };
        let height = hi(h, k1, k2 + 1) - lo(l, k1, k2 + 1);
        target = Some(2. * trend(at) - extreme - d * 0.1 * height);
    }
    b.done()
}

// ---------------------------------------------------------------- helpers (TradeStation conventions)

fn hi(v: &[f64], a: usize, b: usize) -> f64 { v[a..b].iter().copied().fold(f64::NEG_INFINITY, f64::max) }
fn lo(v: &[f64], a: usize, b: usize) -> f64 { v[a..b].iter().copied().fold(f64::INFINITY, f64::min) }
/// Population standard deviation (TradeStation StdDev) of v[i+1-n..=i].
fn sd_at(v: &[f64], n: usize, i: usize) -> f64 {
    if i + 1 < n { return f64::NAN; }
    let w = &v[i + 1 - n..=i];
    let m = w.iter().sum::<f64>() / n as f64;
    (w.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / n as f64).sqrt()
}
/// TradeStation SmoothedAverage: n-bar average on the first full bar, then (prev*(n-1)+price)/n.
fn smoothed(v: &[f64], n: usize) -> Vec<f64> {
    let mut out = vec![f64::NAN; v.len()];
    if v.len() < n || n == 0 { return out; }
    let mut prev = v[..n].iter().sum::<f64>() / n as f64;
    out[n - 1] = prev;
    for i in n..v.len() { prev = (prev * (n as f64 - 1.) + v[i]) / n as f64; out[i] = prev; }
    out
}
fn expo(v: &[f64], a: f64) -> Vec<f64> {
    let mut out = vec![f64::NAN; v.len()];
    if v.is_empty() { return out; }
    out[0] = v[0];
    for i in 1..v.len() { out[i] = out[i - 1] + a * (v[i] - out[i - 1]); }
    out
}
/// TSMLRslope: least-squares slope of the last n values, x = 1..n with the newest = n.
fn lr_slope(v: &[f64], n: usize, i: usize) -> f64 {
    if i + 1 < n || n < 2 { return f64::NAN; }
    let nf = n as f64;
    let sumx = nf * (nf + 1.) / 2.;
    let sumx2 = nf * (nf + 1.) * (2. * nf + 1.) / 6.;
    let (mut sumy, mut sumxy) = (0., 0.);
    for k in 0..n { let y = v[i - k]; sumy += y; sumxy += (nf - k as f64) * y; }
    let bot = nf * sumx2 - sumx * sumx;
    if bot != 0. { (nf * sumxy - sumx * sumy) / bot } else { 0. }
}
/// Least squares through the n closes ending at i (x = 1..n): the line carried to x = n+1, and the book's
/// Rt = sqrt(sum e^2 / N) of the residuals (pdf p.194).
fn error_turns(c: &[f64], n: usize, k: f64) -> Vec<i8> {
    // [choice] deviation = of the last n 1-day errors before today; the first side is the first forecast's direction
    let mut s = vec![0i8; c.len()];
    let e: Vec<f64> = (0..c.len()).map(|i| if i >= n { c[i] - lr_forecast(c, n, i - 1).0 } else { f64::NAN }).collect();
    let mut cur = 0i8;
    for i in 2 * n..c.len() {
        let w = &e[i - n..i];
        let m = w.iter().sum::<f64>() / n as f64;
        let sd = (w.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / n as f64).sqrt();
        let limit = k * sd + 1e-9 * c[i].abs().max(1.);
        if cur == 0 { cur = if lr_forecast(c, n, i).0 > c[i] { 1 } else { -1 }; }
        else if cur == 1 && e[i] < -limit && c[i] < c[i - 1] { cur = -1; }
        else if cur == -1 && e[i] > limit && c[i] > c[i - 1] { cur = 1; }
        s[i] = cur;
    }
    s
}
/// p.370: the side held in each calendar month (January first); None for an instrument the table does not list.
fn season_sides(ticker: &str, full: bool) -> Option<[i8; 12]> {
    let t = ticker.rsplit(':').next().unwrap_or(ticker);
    Some(if ticker.contains("&HO") {
        if full { [-1, -1, 0, 1, 1, 1, 1, 1, 1, 0, -1, -1] } else { [-1, -1, 0, 0, 0, 0, 0, 1, 1, 1, -1, -1] }
    } else if ticker.contains("&ZS") {
        if full { [-1, -1, 1, 1, 1, 1, -1, -1, -1, -1, -1, -1] } else { [0, 0, 1, 1, 1, 1, -1, -1, -1, -1, 0, 0] }
    } else if t.starts_with("UAL") {
        if full { [-1, -1, -1, 1, 1, 1, 1, 1, 1, -1, -1, -1] } else { [-1, 0, 0, 1, 1, 0, 0, 0, -1, -1, 0, 0] }
    } else { return None })
}
fn season_windows(x: &Ctx, from: usize, to: usize, full: bool) -> Vec<Trade> {
    let Some(sides) = x.r.first().and_then(|r| season_sides(&r.ticker, full)) else { return vec![] };
    let mut b = Bk::new(x, from, to);
    for i in from..=to {
        let m: usize = x.r[i].date.get(5..7).and_then(|m| m.parse().ok()).unwrap_or(1);
        b.at_close(i, sides[m - 1], "seasonal window");
    }
    b.done()
}
/// p.84: buy stop at the last pivot high, sell stop at the last pivot low (one bar each side, as the card).
/// A bar through both takes the one nearer its open first [choice].
fn pivot_channel(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let (o, h, l) = (&x.o, &x.h, &x.l);
    let mut b = Bk::new(x, from, to);
    let (mut ph, mut pl) = (f64::NAN, f64::NAN); // a NaN level is never crossed
    for i in 2..=to {
        let (up, dn) = (h[i] > ph, l[i] < pl);
        let first = if up && (!dn || (o[i] - ph).abs() <= (o[i] - pl).abs()) { 1i8 } else { -1 };
        for d in [first, -first] {
            if (d > 0 && up) || (d < 0 && dn) { b.go(i, d, if d > 0 { o[i].max(ph) } else { o[i].min(pl) }, "stop", "pivot channel broken"); }
        }
        if h[i - 1] > h[i - 2] && h[i - 1] > h[i] { ph = h[i - 1]; }
        if l[i - 1] < l[i - 2] && l[i - 1] < l[i] { pl = l[i - 1]; }
    }
    b.done()
}
fn lr_forecast(v: &[f64], n: usize, i: usize) -> (f64, f64) {
    let b = lr_slope(v, n, i);
    let nf = n as f64;
    let w = &v[i + 1 - n..=i];
    let a = w.iter().sum::<f64>() / nf - b * (nf + 1.) / 2.;
    let sse: f64 = w.iter().enumerate().map(|(k, y)| (y - a - b * (k + 1) as f64).powi(2)).sum();
    (a + b * (nf + 1.), (sse / nf).sqrt())
}
fn crosses_above(a: &[f64], b: &[f64], i: usize) -> bool { i > 0 && a[i] > b[i] && a[i - 1] <= b[i - 1] }
fn crosses_below(a: &[f64], b: &[f64], i: usize) -> bool { i > 0 && a[i] < b[i] && a[i - 1] >= b[i - 1] }
/// Days since 1970-01-01 of "YYYY-MM-DD".
pub fn days(d: &str) -> i64 {
    let y: i64 = d[0..4].parse().unwrap_or(1970);
    let m: i64 = d[5..7].parse().unwrap_or(1);
    let dd: i64 = d[8..10].parse().unwrap_or(1);
    let y2 = if m <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + dd - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}
fn ymd(d: &str) -> (i64, i64, i64) { (d[0..4].parse().unwrap_or(0), d[5..7].parse().unwrap_or(0), d[8..10].parse().unwrap_or(0)) }
fn week(d: &str) -> i64 { (days(d) + 3).div_euclid(7) } // Monday-start weeks
fn weekday(d: &str) -> i64 { (days(d) + 3).rem_euclid(7) } // 0 = Monday

/// Table 7-8 (pp.134-137, J. Bernstein's weekly seasonal calendar), read from the page images: (symbol, delivery month, [(week, % of years up)]).
#[rustfmt::skip]
const T78: &[(&str, u32, &[(u32, u8)])] = &[
    ("&ZC", 3, &[(3,66),(7,35),(8,35),(9,66),(19,35),(20,70),(23,33),(24,76),(25,33),(26,66),(29,22),(38,29),(49,18)]),
    ("&ZC", 5, &[(6,27),(8,29),(14,77),(28,35),(29,22),(30,27)]),
    ("&ZC", 7, &[(13,66),(17,27),(23,33),(26,70),(27,66),(37,31),(44,27),(47,64),(49,35)]),
    ("&ZC", 9, &[(1,76),(11,72),(13,66),(22,37),(23,35),(24,76),(25,27),(26,66),(30,23),(35,35)]),
    ("&ZC", 12, &[(20,66),(25,36),(26,63),(29,21),(30,36),(31,35),(38,31),(42,63),(44,66)]),
    ("&ZW", 3, &[(5,31),(6,64),(8,22),(11,35),(21,37),(23,76),(24,33),(31,33),(41,66),(44,37)]),
    ("&ZW", 5, &[(1,29),(4,27),(8,27),(9,35),(13,72),(15,37),(16,33),(18,37),(30,27),(34,83),(35,72),(43,27),(44,33),(48,29),(52,66)]),
    ("&ZW", 7, &[(3,22),(5,35),(10,27),(11,35),(17,22),(20,33),(21,33),(28,64),(41,72),(43,33)]),
    ("&ZW", 9, &[(3,23),(5,37),(9,31),(10,37),(11,23),(13,79),(15,33),(18,29),(22,31),(23,35),(24,64),(25,37),(27,64),(34,64),(35,70),(36,64),(44,26),(47,64),(48,35)]),
    ("&ZW", 12, &[(3,37),(4,33),(5,31),(6,75),(9,25),(10,31),(11,29),(18,18),(22,29),(23,28),(24,82),(25,29),(35,64),(41,64),(45,35)]),
    ("&ZO", 3, &[(1,66),(2,66),(4,37),(6,66),(8,27),(32,70),(33,66),(37,70),(40,64),(43,70),(49,33)]),
    ("&ZO", 5, &[(1,66),(7,31),(9,23),(13,76),(14,66),(17,22),(18,83),(19,82),(34,64),(35,66),(42,66),(44,72),(50,35),(51,64)]),
    ("&ZO", 7, &[(7,37),(9,37),(13,64),(14,64),(16,25),(19,76),(23,37),(26,64),(27,29)]),
    ("&ZO", 9, &[(2,66),(7,33),(9,37),(13,81),(16,37),(22,37),(23,37),(27,26),(28,35),(29,31),(32,66),(33,66),(34,66),(35,37)]),
    ("&ZO", 12, &[(34,66),(38,35),(40,64),(45,79),(48,66),(51,35)]),
    ("&ZS", 1, &[(22,64),(25,76),(28,13),(29,25),(34,37),(37,29),(40,76),(41,25),(44,31),(45,64),(46,29),(48,64),(49,66),(50,29),(51,35)]),
    ("&ZS", 3, &[(1,29),(3,66),(4,37),(8,70),(9,35),(21,66),(22,35),(24,70),(29,17),(38,33),(44,33),(46,33),(50,66),(51,27)]),
    ("&ZS", 5, &[(5,66),(12,37),(13,78),(14,70),(15,35),(16,26),(18,76),(25,64),(28,23),(29,29),(36,66),(37,29),(40,64),(41,35),(46,35),(50,25),(51,37)]),
    ("&ZS", 7, &[(1,37),(2,64),(7,64),(12,37),(14,64),(16,23),(19,75),(20,70),(22,23),(23,64),(24,37),(26,75),(36,64),(37,29),(40,64),(41,35),(44,64),(50,33),(51,37)]),
    ("&ZS", 8, &[(2,64),(4,37),(5,64),(7,64),(13,64),(20,64),(22,33),(25,70),(27,64),(29,33),(50,29),(51,35)]),
    ("&ZS", 9, &[(5,70),(9,35),(15,25),(20,66),(22,37),(29,25),(35,37),(36,35),(45,76),(47,37),(51,31)]),
    ("&ZS", 11, &[(14,63),(18,36),(26,66),(28,63),(29,15),(31,28),(37,66),(40,36),(41,73),(42,35),(44,77)]),
    ("&ZM", 1, &[(22,66),(24,64),(25,72),(27,66),(29,33),(40,72),(44,66),(45,75),(48,66),(50,35)]),
    ("&ZM", 3, &[(5,28),(6,37),(10,66),(24,81),(28,66),(29,20),(33,37),(35,37),(41,66),(46,66),(50,31)]),
    ("&ZM", 5, &[(4,33),(9,66),(10,64),(11,37),(13,70),(16,29),(20,64),(22,66),(24,66),(27,76),(28,29),(29,35),(36,64),(37,29),(44,70),(45,64),(47,35),(48,66)]),
    ("&ZM", 7, &[(1,33),(8,35),(9,35),(11,35),(13,70),(16,17),(22,31),(26,64),(41,36),(48,72)]),
    ("&ZM", 9, &[(3,29),(5,37),(9,23),(10,70),(14,70),(18,29),(21,64),(24,66),(29,29),(31,35),(32,35),(34,70),(35,29),(37,76)]),
    ("&ZM", 12, &[(4,66),(5,37),(9,23),(14,66),(15,37),(18,29),(20,70),(21,75),(22,31),(23,76),(24,66),(26,66),(27,64),(28,64),(29,25),(31,35),(32,35),(33,37),(34,75),(35,35),(37,66),(38,37),(41,76),(43,64),(47,37),(49,70)]),
    ("&ZL", 3, &[(1,35),(2,66),(4,66),(5,70),(9,35),(10,70),(21,27),(24,70),(26,70),(35,27),(41,64),(42,23),(47,29),(48,66),(50,66),(51,11)]),
    ("&ZL", 5, &[(3,77),(5,64),(8,33),(10,66),(12,33),(13,72),(16,33),(18,70),(19,27),(24,33),(25,72),(29,29),(34,33),(35,64),(36,64),(37,27),(46,16),(47,66),(48,33),(50,29),(51,27)]),
    ("&ZL", 7, &[(3,66),(5,62),(21,33),(22,27),(26,72),(51,22)]),
    ("&ZL", 9, &[(7,66),(16,66),(22,33),(23,33),(24,66),(31,64),(35,29)]),
    ("&ZL", 12, &[(22,22),(23,66),(24,66),(26,72),(35,10),(36,64),(40,35),(41,72),(47,27),(49,33)]),
    ("&LE", 2, &[(4,66),(5,64),(6,66),(7,76),(14,64),(18,64),(20,70),(23,66),(26,66),(28,33),(36,66),(37,37),(38,66),(40,33),(43,33),(44,70),(46,66),(50,66),(51,64)]),
    ("&LE", 4, &[(2,64),(9,77),(11,66),(13,72),(14,66),(22,64),(26,77),(27,37),(36,35),(39,37),(42,27),(44,72),(45,64),(46,70),(50,66)]),
    ("&LE", 6, &[(3,64),(5,76),(7,64),(9,76),(11,70),(12,37),(13,76),(14,76),(15,64),(19,64),(21,70),(43,35),(44,13),(45,70),(46,76),(47,66)]),
    ("&LE", 8, &[(4,66),(6,75),(8,37),(9,66),(10,66),(13,71),(15,75),(18,66),(21,75),(22,64),(25,66),(26,73),(32,66),(42,31),(44,64),(45,75),(51,66)]),
    ("&LE", 10, &[(10,66),(15,66),(19,33),(20,66),(21,66),(24,33),(27,77),(35,37),(36,70)]),
    ("&LE", 12, &[(6,66),(9,80),(12,37),(14,72),(23,33),(24,70),(26,66),(35,70),(39,27),(40,33),(42,35),(43,22),(45,70),(49,33)]),
    ("&GF", 3, &[(5,70),(8,20),(9,80),(46,70)]),
    ("&GF", 4, &[(3,66),(9,70),(14,90),(15,80),(49,66)]),
    ("&GF", 9, &[(11,35),(14,80),(15,81),(18,30),(20,70),(21,63),(23,36),(25,72),(27,36),(28,36),(30,27),(32,72),(34,63),(35,63),(36,63)]),
    ("&GF", 10, &[(8,36),(9,63),(10,63),(12,63),(14,63),(15,72),(16,81),(18,33),(19,27),(21,81),(24,36),(25,63),(26,72),(27,80),(28,27),(31,36),(32,63),(33,36),(36,72),(40,70),(42,36)]),
    ("&GF", 11, &[(10,70),(14,90),(15,66),(18,30),(21,80),(22,77),(23,30),(26,66),(34,30),(35,80),(36,70),(37,70),(38,30)]),
    ("&HE", 2, &[(2,70),(6,64),(44,82),(46,84),(48,64)]),
    ("&HE", 4, &[(2,77),(8,35),(9,66),(14,77),(44,83)]),
    ("&HE", 6, &[(1,66),(3,66),(4,73),(8,66),(11,33),(13,66),(14,78),(18,66),(19,80),(44,71),(51,64)]),
    ("&HE", 7, &[(3,80),(4,64),(5,64),(14,87),(17,64),(18,73),(20,29),(23,31),(24,70)]),
    ("&HE", 8, &[(2,76),(3,76),(5,66),(13,70),(17,64),(20,31),(22,35),(25,64),(26,35),(29,35),(32,76),(33,70)]),
    ("&HE", 10, &[(12,73),(13,64),(14,71),(15,33),(22,26),(31,66),(32,66),(34,37),(35,73),(40,31)]),
    ("&HE", 12, &[(22,27),(25,66),(32,72),(34,38),(35,66),(36,66),(41,27),(44,72),(45,77),(46,77),(49,66),(50,76)]),
    ("&CC", 3, &[(3,35),(6,64),(7,35),(9,75),(11,35),(19,37),(20,64),(23,37),(25,76),(27,64),(31,64),(32,64),(34,64),(35,70),(41,29),(42,70),(44,70),(45,25),(48,64)]),
    ("&CC", 5, &[(7,33),(8,66),(11,27),(15,66),(16,22),(19,29),(25,77),(27,77),(31,66),(33,33),(34,83),(36,33),(39,33),(41,33),(43,72),(44,29),(45,33),(48,66)]),
    ("&CC", 7, &[(2,33),(9,66),(11,27),(12,68),(14,38),(16,38),(19,27),(20,66),(24,66),(27,66),(28,77),(32,36),(43,64),(45,33)]),
    ("&CC", 12, &[(21,33),(23,33),(26,72),(27,72),(28,64),(35,77),(36,66),(46,27),(48,72)]),
    ("&OJ", 1, &[(1,31),(3,37),(10,25),(11,26),(13,31),(14,31),(15,75),(16,75),(20,68),(21,68),(22,33),(23,35),(25,66),(27,73),(33,37),(34,73),(35,73),(38,75),(40,81),(43,75),(44,80),(51,26)]),
    ("&OJ", 5, &[(1,35),(4,35),(8,35),(11,29),(13,64),(16,64),(40,82),(42,76),(43,64),(51,18)]),
    ("&OJ", 9, &[(1,29),(2,35),(7,35),(8,29),(10,31),(11,12),(14,37),(16,76),(20,35),(25,35),(28,64),(32,70),(35,82),(36,70)]),
    ("&OJ", 11, &[(8,33),(11,16),(13,70),(14,37),(16,76),(18,77),(22,64),(23,33),(24,35),(25,27),(27,66),(29,64),(35,66),(36,66),(40,64),(41,64),(43,66),(44,72),(46,70)]),
    ("&SB", 3, &[(8,62),(10,64),(12,22),(23,33),(34,66),(40,11),(42,72),(43,72),(47,66),(48,64),(50,66),(51,33)]),
    ("&SB", 5, &[(2,77),(4,35),(8,72),(10,29),(11,27),(15,33),(18,33),(35,76),(38,27),(42,66),(43,64),(46,72),(49,64),(50,33)]),
    ("&SB", 7, &[(2,70),(5,35),(6,70),(8,35),(10,37),(11,37),(15,37),(19,35),(25,29),(26,35),(28,29),(38,37),(40,35),(42,70),(43,75),(46,70),(47,64),(49,70),(51,35)]),
    ("&SB", 10, &[(10,36),(11,36),(14,36),(18,36),(22,64),(23,36),(24,33),(29,36),(31,36),(34,66),(37,36),(38,36),(42,68)]),
    ("&KC", 3, &[(2,63),(3,27),(5,63),(7,72),(8,36),(9,70),(10,36),(11,80),(16,63),(18,72),(19,72),(20,36),(23,36),(24,36),(25,36),(29,63),(32,63),(33,72),(34,27),(35,36),(36,72),(38,63),(42,36),(43,66),(44,90),(46,63),(48,72),(50,72)]),
    ("&KC", 5, &[(3,18),(4,66),(6,66),(8,25),(9,66),(10,33),(11,75),(12,66),(14,66),(16,66),(35,75),(38,66),(40,36),(43,75),(44,66),(45,63),(48,75),(49,72),(50,83)]),
    ("&KC", 7, &[(1,63),(2,66),(3,27),(4,75),(5,63),(6,91),(7,33),(12,33),(13,75),(14,66),(16,75),(20,75),(21,66),(23,33),(37,63),(40,33),(43,83),(44,75),(45,63),(46,63),(48,75),(49,66),(50,83)]),
    ("&KC", 9, &[(5,72),(6,75),(8,66),(10,33),(11,83),(13,36),(14,66),(15,63),(18,72),(19,66),(20,72),(25,33),(29,66),(32,66),(33,66),(36,66),(37,33),(42,63),(44,83),(46,66),(48,66),(50,75),(51,63)]),
    ("&KC", 12, &[(5,81),(6,63),(7,70),(9,72),(11,72),(13,36),(14,72),(15,63),(16,27),(18,80),(19,63),(20,72),(21,36),(24,27),(26,36),(27,36),(32,80),(33,63),(34,36),(35,36),(36,36),(37,63),(38,63),(39,63),(40,81),(42,27),(44,63),(47,63),(49,63),(50,63)]),
    ("&CT", 3, &[(7,35),(8,64),(21,35),(22,29),(24,70),(26,64),(28,70),(31,64),(33,37),(34,64),(37,35),(38,23),(42,70),(44,64),(46,35),(50,64)]),
    ("&CT", 5, &[(1,75),(7,37),(8,64),(10,37),(12,70),(14,66),(16,29),(18,75),(19,76),(23,70),(27,68),(29,76),(34,64),(36,35),(37,35),(38,37),(42,68),(44,64),(46,35),(47,64),(48,35)]),
    ("&CT", 7, &[(1,87),(3,64),(4,35),(7,18),(8,70),(10,35),(11,35),(16,26),(20,70),(21,37),(28,35),(36,35),(38,29),(42,68),(43,37),(46,35),(47,66),(50,35)]),
    ("&CT", 10, &[(1,86),(2,75),(4,33),(7,37),(8,68),(10,31),(12,75),(18,68),(21,31),(23,37),(33,37),(34,37),(35,66),(37,37),(38,12),(41,81),(46,37),(48,37)]),
    ("&CT", 12, &[(19,70),(20,66),(21,35),(22,29),(24,75),(27,37),(28,72),(39,23),(41,66),(42,76),(44,66),(46,35)]),
    ("&LBS", 1, &[(2,66),(3,30),(17,30),(18,27),(20,23),(21,69),(23,66),(24,69),(27,30),(36,30),(37,25),(40,33),(41,75),(44,66),(46,84),(49,33)]),
    ("&LBS", 3, &[(1,66),(5,71),(6,15),(8,21),(9,30),(11,35),(28,15),(37,7),(38,35),(44,71),(46,69),(47,64),(50,69)]),
    ("&LBS", 5, &[(3,69),(4,69),(5,69),(8,7),(11,69),(12,15),(15,70),(18,30),(38,23),(43,69),(44,76),(46,69),(50,76),(51,76)]),
    ("&LBS", 7, &[(2,28),(4,64),(5,69),(6,64),(8,28),(9,35),(18,7),(19,35),(21,28),(22,78),(28,35),(44,71),(49,30),(50,85)]),
    ("&LBS", 9, &[(5,66),(6,63),(8,72),(9,16),(10,33),(12,25),(13,36),(14,33),(18,25),(19,33),(20,25),(21,83),(22,33),(24,75),(29,66),(34,66),(37,25),(50,83),(51,66)]),
    ("&LBS", 11, &[(7,76),(8,28),(11,30),(12,35),(13,7),(18,23),(19,35),(21,14),(22,83),(23,35),(24,64),(27,35),(28,28),(29,71),(32,28),(33,71),(36,69),(37,28),(38,28),(40,28),(43,28),(45,71),(46,64)]),
];

/// +1 / -1 / 0 for one week of one market. month 0 = the nearest listed delivery month after `m`, else that month's column.
fn t78_side(sym: &str, m: u32, week: u32, month: u32) -> i8 {
    let cols = || T78.iter().filter(|c| c.0 == sym);
    let col = if month == 0 { cols().min_by_key(|c| (c.1 + 11 - m) % 12) } else { cols().find(|c| c.1 == month) };
    match col.and_then(|c| c.2.iter().find(|x| x.0 == week)) {
        Some(&(_, p)) if p >= 64 => 1,
        Some(&(_, p)) if p <= 36 => -1,
        _ => 0,
    }
}

/// p.163: hold the calendar side for one week, from the previous week's last close to this week's last close.
fn t78(x: &Ctx, from: usize, to: usize, month: u32, filter: bool) -> Vec<Trade> {
    let mut b = Bk::new(x, from, to);
    let Some(sym) = crate::futures::ctx_market(x).map(|m| m.sym) else { return b.done() };
    // Some(true/false): did the last listed week move as the calendar said
    let (mut acting, mut side, mut start) = (None, 0i8, f64::NAN);
    for i in 0..=to {
        if i + 1 >= x.r.len() || week(&x.r[i + 1].date) == week(&x.r[i].date) { continue; }
        if side != 0 && start.is_finite() { acting = Some((x.c[i] - start) * side as f64 > 0.); }
        // the Thursday of the coming week gives its number (1..52) and month
        let d = &x.r[i + 1].date;
        let thu = days(d) - weekday(d) + 3;
        let jan1 = |y: i64| days(&format!("{y}-01-01"));
        let mut y: i64 = d[0..4].parse().unwrap_or(1970);
        if thu >= jan1(y + 1) { y += 1 } else if thu < jan1(y) { y -= 1 }
        let doy = thu - jan1(y);
        let wk = ((doy / 7) + 1).clamp(1, 52) as u32;
        let m = (1..=12).rev().find(|m| days(&format!("{y}-{m:02}-01")) <= thu).unwrap_or(1);
        side = t78_side(sym, m, wk, month);
        start = x.c[i];
        b.at_close(i, if filter && acting != Some(true) { 0 } else { side }, "calendar week");
    }
    b.done()
}

/// pp.369 (pdf p.406): buy a down day in an uptrend. add 1 = double after each further down day, 2 = after each up day;
/// cap = most doublings, the first position is 1/2^cap of the allocation. run = up closes in a row that take profit.
fn runs_trend(x: &Ctx, from: usize, to: usize, ma: &[f64], add: usize, run: usize, cap: usize, wait: usize) -> Vec<Trade> {
    let run = if run > 0 { run } else if add == 2 { 3 } else { 1 };
    let c = &x.c;
    let mut b = Bk::new(x, from, to);
    let mut ups = 0;
    for i in from.max(1)..=to {
        let (up, down) = (c[i] > c[i - 1], c[i] < c[i - 1]);
        if b.pos() != 0 {
            ups = if up { ups + 1 } else { 0 };
            if ups >= run { b.at_close(i, 0, if run == 1 { "up day" } else { "up run" }); continue; }
            let Some(t) = b.cur.as_mut() else { continue };
            if add == 2 && down && t.legs.len() > 1 { b.at_close(i, 0, "run broken"); continue; }
            let size = t.deployed();
            if i < to && ((add == 1 && down) || (add == 2 && up)) && size * 2. <= 1. + 1e-9 { t.legs.push(Leg { i, px: c[i], w: size }); }
        } else if ma[i].is_finite() && c[i] > ma[i] && i >= wait && (i + 1 - wait..=i).all(|k| c[k] < c[k - 1]) {
            b.at_close(i, 1, "");
            ups = 0;
            if let Some(t) = b.cur.as_mut() { if add > 0 { t.legs[0].w = 0.5f64.powi(cap as i32); } }
        }
    }
    b.done()
}

/// Signal-state systems (TSMxxsignal): sig[i] = 1/-1 latched, 0 before the first signal. Orders at the close.
/// R4 #1034 (p.882-884): enter only inside the volatility thresholds, leave above the high one; a blocked entry waits.
/// Volatility = deviation of the 20 returns before today; thresholds from all earlier values (the page does not say over what history).
fn vol_filtered(x: &Ctx, from: usize, to: usize, sig: &[i8], high: f64, low: f64) -> Vec<Trade> {
    let mut b = Bk::new(x, from, to);
    let (mut n, mut sum, mut sq) = (0.0, 0.0, 0.0);
    for i in 21..=to {
        let r: Vec<f64> = (i - 20..i).map(|k| x.c[k] / x.c[k - 1] - 1.0).collect();
        let m = r.iter().sum::<f64>() / 20.0;
        let v = (r.iter().map(|a| (a - m) * (a - m)).sum::<f64>() / 20.0).sqrt();
        n += 1.0;
        sum += v;
        sq += v * v;
        let mean = sum / n;
        let sd = (sq / n - mean * mean).max(0.0).sqrt();
        if i < from || n < 20.0 { continue; }
        let too_high = high > 0.0 && v > mean + high * sd;
        if too_high { let px = x.c[i]; b.exit(i, px, "volatility above the high threshold"); continue; }
        if sig[i] == 0 { continue; }
        // the filter withholds the entry only; the trend's exit still happens (p.883)
        if low > 0.0 && v < mean - low * sd {
            if b.pos() != sig[i] { let px = x.c[i]; b.exit(i, px, "trendline turned"); }
            continue;
        }
        b.at_close(i, sig[i], "trendline turned");
    }
    b.done()
}
/// Kaufman p.431 (Waxenberg): a change of side counts only on a day with the volume; no volume, no turn.
fn confirmed(x: &Ctx, sig: &[i8], two_sd: bool) -> Vec<i8> {
    let ok = |i: usize| {
        if i < 9 { return false; }
        let v: Vec<f64> = (i - 9..=i).map(|k| x.r[k].volume.unwrap_or(f64::NAN)).collect();
        let m = v.iter().sum::<f64>() / 10.;
        let level = if two_sd { m + 2. * (v.iter().map(|a| (a - m) * (a - m)).sum::<f64>() / 10.).sqrt() } else { 1.2 * m };
        v[9] >= level
    };
    let mut cur = 0;
    (0..sig.len()).map(|i| { if i > 0 && sig[i] != sig[i - 1] && ok(i) { cur = sig[i]; } cur }).collect()
}
/// Kaufman p.832: the trendline system with a fixed percentage stop judged at the close; back in on the next turn.
fn close_stopped(x: &Ctx, from: usize, to: usize, sig: &[i8], stop: f64) -> Vec<Trade> {
    let mut b = Bk::new(x, from, to);
    for i in from..=to {
        if let Some((d, px)) = b.cur.as_ref().map(|t| (t.dir, t.legs[0].px)) {
            if d * (px - x.c[i]) > stop * px { b.at_close(i, 0, "fixed stop"); }
        }
        // the first bar takes the side already in force, as the unstopped card does
        if sig[i] != 0 && (i == from || sig[i] != sig[i - 1]) { b.at_close(i, sig[i], "trendline turned"); }
    }
    b.done()
}
fn run_signal(x: &Ctx, from: usize, to: usize, sig: &[i8], why: &str) -> Vec<Trade> {
    let mut b = Bk::new(x, from, to);
    for i in from..=to { if sig[i] != 0 { b.at_close(i, sig[i], why); } }
    b.done()
}
/// kftsm p.120-121: fade momentum at +/- ub. Fills at the close.
fn momentum_fade(x: &Ctx, from: usize, to: usize, m: &[f64], ub: &[f64], kind: usize, hold: usize, exit: usize) -> Vec<Trade> {
    let mut b = Bk::new(x, from, to);
    // [short side, long side]: days outside, turn still awaited
    let (mut days, mut armed) = ([0usize; 2], [false; 2]);
    let mut crossed_zero = false;
    for i in from.max(1)..=to {
        if !(ub[i].is_finite() && ub[i - 1].is_finite() && ub[i] > 0.) { continue; }
        let mut sig = 0i8;
        for (k, side) in [(0usize, -1i8), (1, 1)] {
            // mirrored so that "outside" is always above +ub
            let f = -(side as f64);
            let (v, prev) = (m[i] * f, m[i - 1] * f);
            let out = v > ub[i];
            let pen = out && prev <= ub[i - 1];
            days[k] = if out { days[k] + 1 } else { 0 };
            if pen { armed[k] = true; }
            let fire = match kind {
                2 => { let t = armed[k] && v < prev; if t { armed[k] = false; } t }
                3 => !out && prev > ub[i - 1],
                4 => days[k] == hold,
                _ => pen,
            };
            if fire { sig = side; }
        }
        let pos = b.pos();
        if sig != 0 && sig != pos { b.at_close(i, sig, "momentum at the bound"); crossed_zero = false; continue; }
        if pos == 0 || exit == 0 { continue; }
        // for the open trade, v < 0 means momentum has come through zero in its favour
        let v = m[i] * -(pos as f64);
        let done = match exit {
            1 => v <= 0.,
            2 => v <= -ub[i] / 2.,
            _ => { if v < 0. { crossed_zero = true; } crossed_zero && v > 0. }
        };
        if done { b.at_close(i, 0, "momentum exit"); crossed_zero = false; }
    }
    b.done()
}
/// change = (trend - trend[1])*100/close[1], latched by filter and lag (TSMMAsignal / TSMExpSignal).
/// SMA_a vs SMA_b of one series (a length of 1 = the price itself), exact on printed prices (R4 #253); floats as the fallback.
struct AvgCmp { a: Vec<f64>, b: Vec<f64>, sa: Vec<Option<i128>>, sb: Vec<Option<i128>>, na: usize, nb: usize, exact: bool }
impl AvgCmp {
    fn new(c: &[f64], na: usize, nb: usize) -> AvgCmp {
        let e = crate::connors::ExactSeries::new(&[c]);
        let (sa, sb) = e.as_ref().map_or((vec![], vec![]), |e| (e.sums(0, na), e.sums(0, nb)));
        AvgCmp { a: sma(c, na), b: sma(c, nb), sa, sb, na, nb, exact: e.is_some() }
    }
    fn at(&self, i: usize) -> Option<std::cmp::Ordering> {
        if !(self.a[i].is_finite() && self.b[i].is_finite()) { return None; }
        if self.exact { crate::connors::exact_avg_vs_avg(&self.sa, self.na, &self.sb, self.nb, i) } else { self.a[i].partial_cmp(&self.b[i]) }
    }
}
fn latch(ch: &[f64], filter: f64, lag: usize) -> Vec<i8> {
    let mut s = vec![0i8; ch.len()];
    let mut cur = 0;
    for i in 0..ch.len() {
        if i >= lag { let v = ch[i - lag]; if v > filter { cur = 1 } else if v < -filter { cur = -1 } }
        s[i] = cur;
    }
    s
}
fn latch_change(c: &[f64], tr: &[f64], filter: f64, lag: usize, pct: bool) -> Vec<i8> {
    let n = c.len();
    let mut ch = vec![f64::NAN; n];
    for i in 1..n { ch[i] = if pct { (tr[i] - tr[i - 1]) * 100. / c[i - 1] } else { tr[i] }; }
    let mut s = vec![0i8; n];
    let mut cur = 0;
    for i in 0..n {
        if i >= lag { let v = ch[i - lag]; if v > filter { cur = 1 } else if v < -filter { cur = -1 } }
        s[i] = cur;
    }
    s
}

// ---------------------------------------------------------------- moon phases (TSM Moon Trading, CD Ch14)

/// Julian Ephemeris Date -> (year, month, day with fraction): the CD's TSMJulianEDtoDate.
fn jde_to_date(j: f64) -> (i64, i64, f64) {
    let zz = (j + 0.5).trunc();
    let fract = j + 0.5 - zz;
    let aa = if zz < 2299161. { zz } else { let alpha = ((zz - 1867216.25) / 36524.25).trunc(); zz + 1. + alpha - (alpha / 4.).trunc() };
    let bb = aa + 1524.;
    let cc = ((bb - 122.1) / 365.25).trunc();
    let dd = (365.25 * cc).trunc();
    let ee = ((bb - dd) / 30.6001).trunc();
    let day = bb - dd - (30.6001 * ee).trunc() + fract;
    let mo = if ee < 13.5 { ee - 1. } else { ee - 13. };
    let yr = if mo > 2.5 { cc - 4716. } else { cc - 4715. };
    (yr as i64, mo as i64, day)
}
fn moon_jde(k: f64) -> f64 {
    let t = k / 1236.85;
    2451550.09765 + 29.530588853 * k + 0.0001337 * t * t - 0.000000150 * t.powi(3) + 0.00000000073 * t.powi(4)
}
/// +1 on the first bar dated after a full moon, -1 after a new moon, else 0.
pub fn moon_days(x: &Ctx) -> Vec<i8> {
    let n = x.r.len();
    let mut out = vec![0i8; n];
    if n == 0 { return out; }
    let (y0, _, _) = ymd(&x.r[0].date);
    let (y1, _, _) = ymd(&x.r[n - 1].date);
    let k0 = ((y0 - 2001) as f64 * 12.3685).floor() as i64;
    let k1 = ((y1 - 1999) as f64 * 12.3685).ceil() as i64;
    let dates: Vec<(i64, i64, i64)> = x.r.iter().map(|r| ymd(&r.date)).collect();
    for k in k0..=k1 {
        for (off, tag) in [(0.0, -1i8), (0.5, 1i8)] {
            let (my, mm, md) = jde_to_date(moon_jde(k as f64 + off));
            // TSMcomparedate(moon, today) < 0: (my,mm,md) < (y,m,d)
            let after = |&(y, m, d): &(i64, i64, i64)| (my, mm) < (y, m) || ((my, mm) == (y, m) && md < d as f64);
            if let Some(i) = dates.iter().position(after) {
                if i > 0 && !after(&dates[i - 1]) { out[i] = tag; }
            }
        }
    }
    out
}

// ---------------------------------------------------------------- run

/// Validate before allocating indicator windows or converting floating parameters to usize.
/// Integer bar counts must remain integers; fractional filters remain continuous.
pub fn validate(id: &str, p: &Params) -> Option<String> {
    let schema = params(id)?;
    for (key, &value) in p {
        let Some(def) = schema.iter().find(|d| d.key == key) else {
            return Some(format!("Unknown Kaufman TSM parameter: {key}"));
        };
        let integer = matches!(key.as_str(), "period" | "lag" | "kind" | "printed" | "rev" | "minor" |
            "len1" | "len2" | "len3" | "length" | "n" | "vlag" | "osc1" | "osc2" | "ntrend" |
            "length1" | "length2" | "length3" | "hold" | "stop_ref" | "weeks" | "per2" |
            "fast" | "slow" | "fstoch" | "holddays" | "day" | "exit_day" | "in_month" | "out_month" | "sequence" | "long" | "exit");
        if !value.is_finite() || value < def.min || value > def.max || (integer && value.fract() != 0.) {
            return Some(format!("Kaufman TSM parameter {key} must be {}from {} to {}",
                if integer { "an integer " } else { "finite " }, def.min, def.max));
        }
    }
    if matches!(id, "kftsm_hh_cross") {
        let value = |key: &str| p.get(key).copied().unwrap_or_else(|| schema.iter().find(|d|d.key==key).unwrap().def);
        if value("fast") >= value("slow") { return Some("Fast MA must be shorter than slow MA".into()); }
    }
    if matches!(id, "kftsm_vidya" | "kftsm_raschke_first_cross") {
        let value = |key: &str| p.get(key).copied().unwrap_or_else(|| schema.iter().find(|d|d.key==key).unwrap().def);
        if id == "kftsm_vidya" && value("per2") <= value("period") {
            return Some("VIDYA historical period must exceed the recent period".into());
        }
        if id == "kftsm_raschke_first_cross" && value("osc1") >= value("osc2") {
            return Some("First Cross fast MA must be shorter than slow MA".into());
        }
    }
    None
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id == "kftsm_early_patterns" {
        let wait = p.get("wait").copied().unwrap_or(20.).round().clamp(10., 60.) as usize;
        return (from <= to && to < x.r.len()).then(|| early_patterns(x, from, to, wait / 5, p.get("dir").copied().unwrap_or(0.) >= 0.5));
    }
    if id == "kftsm_orb_day" {
        let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
        return (from <= to && to < x.r.len()).then(|| orb_day(x, from, to, g("range", 15.).clamp(5., 60.) as u16, g("look", 120.).clamp(60., 240.) as u16, g("reverse", 0.) >= 0.5));
    }
    if id == "kftsm_first_hour" { // intraday EP block (K42)
        let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
        return (from <= to && to < x.r.len()).then(|| first_hour(x, from, to, g("length", 10.).max(1.).round() as usize, g("off", 0.2)));
    }
    let schema = params(id)?;
    if from > to || to >= x.r.len() || validate(id, p).is_some() { return None; }
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(0., |d| d.def));
    let u = |k: &str| g(k).round().max(0.) as usize;
    let n = x.r.len();
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    Some(match id {
        "kftsm_seasonal_calendar" => t78(x, from, to, u("month").min(12) as u32, g("filter") >= 0.5),
        "kftsm_cot_jiler" => run_signal(x, from, to, &jiler(x, to, g("level")), "opposite COT reading"),
        "kftsm_weekday_reversal" => weekday_reversal(x, from, to),
        "kftsm_ma" => {
            let pn = u("period").max(1);
            let ma = sma(c, pn);
            // R4 #253: SMA_t - SMA_t-1 = (C[t] - C[t-n]) / n, exact in sign (the filter compares the same value in %)
            let ch: Vec<f64> = (0..n).map(|i| if i >= pn && ma[i].is_finite() && ma[i - 1].is_finite() { (c[i] - c[i - pn]) / pn as f64 * 100. / c[i - 1] } else { f64::NAN }).collect();
            let mut sig = latch(&ch, g("filter"), u("lag"));
            if u("volume") > 0 { sig = confirmed(x, &sig, u("volume") == 2); }
            if g("vol_high") > 0.0 || g("vol_low") > 0.0 { vol_filtered(x, from, to, &sig, g("vol_high"), g("vol_low")) } else { run_signal(x, from, to, &sig, "trendline turned") }
        }
        "kftsm_exp" => {
            let pn = u("period").max(1);
            let e = match u("kind") { 1 => expo(c, 2. / (pn as f64 + 1.)), 2 => expo(c, 1. / (pn as f64 + 1.)), _ => smoothed(c, pn) };
            let sig = latch_change(c, &e, g("filter"), u("lag"), true);
            if g("stop_pct") > 0. { close_stopped(x, from, to, &sig, g("stop_pct") / 100.) } else { run_signal(x, from, to, &sig, "trendline turned") }
        }
        "kftsm_lrs" => {
            let pn = u("period").max(2);
            let s: Vec<f64> = (0..n).map(|i| lr_slope(c, pn, i)).collect();
            let mut sig = latch_change(c, &s, g("filter"), u("lag"), false);
            if u("reverse") == 1 { sig.iter_mut().for_each(|v| *v = -*v); }
            run_signal(x, from, to, &sig, "slope turned")
        }
        "kftsm_weekday" => {
            let seq = u("sequence").min(WEEKDAY_TREES.len());
            let mut b = Bk::new(x, from, to);
            let mut wk: Option<(i8, usize)> = None; // (Monday's direction, tree node)
            for i in 1..=to {
                let (date, wd) = (&x.r[i].date, weekday(&x.r[i].date));
                let mv: i8 = if c[i] > c[i - 1] { 1 } else if c[i] < c[i - 1] { -1 } else { 0 };
                if wd == 0 {
                    wk = (mv != 0).then_some((mv, 1));
                } else {
                    wk = wk.filter(|_| days(date) - days(&x.r[i - 1].date) == 1);
                    if let Some((md, k)) = wk.as_mut() { *k = 2 * *k + (mv != *md) as usize; }
                }
                if i < from { continue; }
                let dir = match wk {
                    None => 0,
                    Some(_) if wd >= 4 => 0,
                    Some((md, k)) if seq > 0 => md * (WEEKDAY_TREES[seq - 1][k - 1] as i8 - 50).signum(),
                    Some((md, _)) => match wd { 0 => 0, 1 => md, 3 if mv == -md => -md, _ => b.pos() },
                };
                b.at_close(i, dir, if dir == 0 { "Friday close or week broken" } else { "weekday pattern" });
            }
            b.done()
        }
        "kftsm_lr_forecast" => {
            let (pn, k) = (u("period").max(3), g("band"));
            let mut s = vec![0i8; n];
            let mut cur = 0;
            if g("error") > 0. { return Some(run_signal(x, from, to, &error_turns(c, pn, g("error")), "forecast error beyond the limit")); }
            for i in pn..n {
                let (f, rt) = lr_forecast(c, pn, i - 1);
                let eps = 1e-9 * f.abs().max(1.); // a close on the level to rounding is not a break
                if c[i] > f + k * rt + eps { cur = 1 } else if c[i] < f - k * rt - eps { cur = -1 }
                s[i] = cur;
            }
            run_signal(x, from, to, &s, "close beyond the opposite forecast level")
        }
        "kftsm_lr_r2" => {
            let (pn, th) = (u("period").max(3), g("r2"));
            let r2 = crate::books::scbat3::rsquared(c, pn);
            let mut b = Bk::new(x, from, to);
            let mut s = 0i8;
            for i in pn - 1..=to {
                // a flat window has no correlation: counted as R2 = 0
                let (sl, q) = (lr_slope(c, pn, i), if r2[i].is_finite() { r2[i] } else { 0. });
                if (s == 1 && sl < 0.) || (s == -1 && sl > 0.) || q < th { s = 0; }
                if q > th && sl > 0. { s = 1 } else if q > th && sl < 0. { s = -1 }
                if i >= from { b.at_close(i, s, if q < th { "R2 fell below the threshold" } else { "slope changed sign" }); }
            }
            b.done()
        }
        "kftsm_gustafson" => {
            let (need_down, need_up, hold) = (u("down"), u("up"), u("hold"));
            let mut b = Bk::new(x, from, to);
            let (mut down, mut up, mut entry) = (0, 0, 0);
            for i in 1..to {
                down = if c[i] < c[i - 1] { down + 1 } else { 0 };
                up = if c[i] > c[i - 1] { up + 1 } else { 0 };
                let j = i + 1; // orders go to the next open
                if b.pos() != 0 {
                    if up == need_up { b.go(j, 0, o[j], "open", "five higher closes"); } else if i - entry >= hold { b.go(j, 0, o[j], "open", "time exit"); }
                } else if down == need_down && j >= from {
                    b.go(j, 1, o[j], "open", "");
                    entry = j;
                }
            }
            b.done()
        }
        "kftsm_dmi2_colby" => {
            let (pdi, mdi, adx) = crate::books::sctraub::dmi(x, u("period").max(2));
            let keep = g("mixed") >= 0.5;
            let mut s = vec![0i8; n];
            let mut cur = 0;
            for i in 1..n {
                if !(adx[i].is_finite() && adx[i - 1].is_finite()) { continue; }
                let sm = (adx[i] + adx[i - 1]) / 2.;
                let long = pdi[i] > mdi[i] || adx[i] > sm;
                let short = pdi[i] < mdi[i] || adx[i] < sm;
                cur = match (long, short) { (true, false) => 1, (false, true) => -1, _ if keep => cur, _ => 0 };
                s[i] = cur;
            }
            let mut b = Bk::new(x, from, to);
            for i in from..=to { b.at_close(i, s[i], "directional movement changed side"); }
            b.done()
        }
        "kftsm_pivot_reverse" if g("channel") > 0.5 => pivot_channel(x, from, to),
        "kftsm_pivot_reverse" => {
            let mut s = vec![0i8; n];
            let mut cur = 0;
            for i in 2..n {
                if l[i - 1] < l[i - 2] && l[i - 1] < l[i] && c[i] > c[i - 1] { cur = 1 } else if h[i - 1] > h[i - 2] && h[i - 1] > h[i] && c[i] < c[i - 1] { cur = -1 }
                s[i] = cur;
            }
            run_signal(x, from, to, &s, "opposite pivot")
        }
        "kftsm_cot_timing" => {
            let col = |k: &str| x.extra.get(&format!("COT_020601.{k}"));
            let (Some(cl), Some(cs), Some(sl), Some(ss)) = (col("CommLong"), col("CommShort"), col("NonReptLong"), col("NonReptShort")) else { return Some(vec![]) };
            // last bar of each Monday-based week that has a bar after it
            let ends: Vec<usize> = (1..=to).filter(|&i| (days(&x.r[i].date) + 3).div_euclid(7) != (days(&x.r[i - 1].date) + 3).div_euclid(7)).map(|i| i - 1).collect();
            let com: Vec<f64> = ends.iter().map(|&i| cl[i] - cs[i]).collect(); // NaN until a row is released
            let small: Vec<f64> = ends.iter().map(|&i| sl[i] - ss[i]).collect();
            let (lb, lag) = (u("lb").max(2), u("lag"));
            let index = |v: &[f64], w: usize| -> f64 {
                if w + 1 < lb { return f64::NAN; }
                let win = &v[w + 1 - lb..=w];
                if win.iter().any(|z| !z.is_finite()) { return f64::NAN; }
                let (hi, lo) = (win.iter().cloned().fold(f64::MIN, f64::max), win.iter().cloned().fold(f64::MAX, f64::min));
                if hi > lo { 100. * (v[w] - lo) / (hi - lo) } else { f64::NAN }
            };
            let mut b = Bk::new(x, from, to);
            for w in lag..ends.len() {
                let (cm, sm) = (index(&com, w - lag), index(&small, w));
                if !(cm.is_finite() && sm.is_finite()) { continue; }
                let dir = if cm > g("ctrig") && sm < g("strig") { 1 } else if cm < g("ctrig") && sm > g("strig") { if g("second") >= 0.5 { 1 } else { -1 } } else { continue };
                let j = ends[w] + 1;
                b.go(j, dir, o[j], "open", "opposite COT signal");
            }
            b.done()
        }
        "kftsm_reversal_day_buy" => {
            let mut b = Bk::new(x, from, to);
            for i in from.max(1)..=to {
                if b.pos() != 0 { b.at_close(i, 0, "next close"); }
                if h[i] > h[i - 1] && c[i] < c[i - 1] { b.at_close(i, 1, ""); }
            }
            b.done()
        }
        "kftsm_monday_fade" => {
            let week = |i: usize| (days(&x.r[i].date) + 3).div_euclid(7);
            let mut b = Bk::new(x, from, to);
            let mut prev_end = None; // last close of the week before the previous one
            for i in 1..=to {
                if week(i) == week(i - 1) { continue; }
                if let (Some(e), true) = (prev_end, (days(&x.r[i].date) + 3).rem_euclid(7) == 0 && week(i) == week(i - 1) + 1) {
                    let dir = if c[i - 1] > c[e] && o[i] > c[i - 1] { -1 } else if c[i - 1] < c[e] && o[i] < c[i - 1] { 1 } else { 0 };
                    b.go(i, dir, o[i], "open", "");
                    if b.pos() != 0 { b.exit(i, c[i], "Monday close"); }
                }
                prev_end = Some(i - 1);
            }
            b.done()
        }
        "kftsm_runs_trend" => {
            let m = u("trend").max(2);
            runs_trend(x, from, to, &sma(c, m), u("add"), u("run"), u("cap"), u("down").max(1))
        }
        "kftsm_drf_ad" => {
            let (alpha, ob, os) = (g("alpha"), g("ob"), g("os"));
            let mut s = vec![f64::NAN; n];
            let mut last = f64::NAN;
            for i in 0..n {
                if h[i] > l[i] {
                    let raw = (h[i] - o[i] + c[i] - l[i]) / (2. * (h[i] - l[i]));
                    last = if last.is_finite() { last + alpha * (raw - last) } else { raw };
                }
                s[i] = last;
            }
            let mut b = Bk::new(x, from, to);
            let mut mark = 0.; // value on the signal day
            for i in 1..to {
                let j = i + 1; // orders go to the next open
                let dir = if s[i] > ob && s[i - 1] <= ob { -1 } else if s[i] < os && s[i - 1] >= os { 1 } else { 0 };
                if dir != 0 && dir != b.pos() { b.go(j, dir, o[j], "open", "opposite zone"); mark = s[i]; }
                else if (b.pos() < 0 && s[i] > mark) || (b.pos() > 0 && s[i] < mark) { b.go(j, 0, o[j], "open", "new extreme"); }
            }
            b.done()
        }
        "kftsm_hurst_phase" => hurst(x, from, to, u("full").max(4)),
        "kftsm_counter_2ma" => {
            let (slow, fast) = (sma(c, u("slow").max(2)), sma(c, u("fast").max(2)));
            let (lag, hold) = (u("lag") == 1, u("exit") == 1);
            let mut b = Bk::new(x, from, to);
            let mut pend = 0i8;
            for i in 2..=to {
                if !(slow[i].is_finite() && fast[i - 2].is_finite()) { continue; }
                if !hold && ((b.pos() > 0 && c[i] < slow[i]) || (b.pos() < 0 && c[i] > slow[i])) { b.at_close(i, 0, "crossed the long average"); }
                let (now, was) = (fast[i] - fast[i - 1], fast[i - 1] - fast[i - 2]);
                let sig = if c[i] > slow[i] && now < 0. && was >= 0. { 1 } else if c[i] < slow[i] && now > 0. && was <= 0. { -1 } else { 0 };
                let mut go = sig;
                if lag { go = if f64::from(pend) * (c[i] - slow[i]) > 0. { pend } else { 0 }; pend = sig; }
                if go != 0 { b.at_close(i, go, ""); }
            }
            b.done()
        }
        "kftsm_rvi" => {
            let w4 = |v: &[f64], i: usize| (v[i] + 2. * v[i - 1] + 2. * v[i - 2] + v[i - 3]) / 6.;
            let co: Vec<f64> = (0..n).map(|i| c[i] - o[i]).collect();
            let hl: Vec<f64> = (0..n).map(|i| h[i] - l[i]).collect();
            let len = u("n").max(1);
            let mut rvi = vec![f64::NAN; n];
            for i in len + 2..n {
                let (num, den): (f64, f64) = (i + 1 - len..=i).fold((0., 0.), |a, k| (a.0 + w4(&co, k), a.1 + w4(&hl, k)));
                if den != 0. { rvi[i] = num / den; }
            }
            let mut s = vec![0i8; n];
            let mut side = 0i8; // last side of RVI against its signal line
            for i in len + 5..n {
                let diff = rvi[i] - w4(&rvi, i);
                let now = if diff > 1e-12 { 1 } else if diff < -1e-12 { -1 } else { 0 };
                if now != 0 { if side != 0 && now != side { s[i] = now; } side = now; }
            }
            run_signal(x, from, to, &s, "opposite RVI cross")
        }
        "kftsm_cambridge_hook" => {
            let Some(oi) = x.series("FUT_OI") else { return Some(vec![]) };
            let rs = rsi(c, u("rsi").max(2));
            let level = g("level");
            let mut b = Bk::new(x, from, to);
            let mut stop = 0.;
            for i in 1..=to {
                // the protective stop rests from the bar after the hook
                if b.pos() == 1 && l[i] < stop { b.go(i, 0, o[i].min(stop), "stop", "stop below the hook"); }
                if b.pos() == -1 && h[i] > stop { b.go(i, 0, o[i].max(stop), "stop", "stop above the hook"); }
                let rising = matches!((x.r[i].volume, x.r[i - 1].volume), (Some(a), Some(z)) if a > z) && oi[i] > oi[i - 1];
                if !(rising && rs[i].is_finite()) { continue; }
                let dir = if h[i] > h[i - 1] && c[i] < c[i - 1] && rs[i] > level { -1 }
                    else if l[i] < l[i - 1] && c[i] > c[i - 1] && rs[i] < 100. - level { 1 } else { continue };
                if i >= from {
                    b.at_close(i, dir, "opposite hook");
                    stop = if dir == 1 { l[i] } else { h[i] };
                }
            }
            b.done()
        }
        "kftsm_two_ma_price" => {
            let (f, sl) = (sma(c, u("fast").max(1)), sma(c, u("slow").max(1)));
            let above = |i: usize, m: &[f64]| c[i] - m[i] > 1e-9 * c[i].abs();
            let below = |i: usize, m: &[f64]| m[i] - c[i] > 1e-9 * c[i].abs();
            let mut b = Bk::new(x, from, to);
            let start = u("fast").max(u("slow"));
            for i in start..=to {
                let up = above(i, &f) && above(i, &sl) && !(above(i - 1, &f) && above(i - 1, &sl));
                let dn = below(i, &f) && below(i, &sl) && !(below(i - 1, &f) && below(i - 1, &sl));
                if up { b.at_close(i, 1, "crossed above both averages"); }
                else if dn { b.at_close(i, -1, "crossed below both averages"); }
                else if (b.pos() == 1 && (below(i, &f) || below(i, &sl))) || (b.pos() == -1 && (above(i, &f) || above(i, &sl))) { b.at_close(i, 0, "crossed one average"); }
            }
            b.done()
        }
        "kftsm_two_trend" => {
            // direction of an m-day average = sign of c[i] - c[i-m]; unchanged keeps the last direction
            let trend = |m: usize| { let mut d = vec![0i8; n]; for i in m..n { d[i] = if c[i] > c[i - m] { 1 } else if c[i] < c[i - m] { -1 } else { d[i - 1] }; } d };
            let (f, sl) = (trend(u("fast").max(1)), trend(u("slow").max(1)));
            let mut b = Bk::new(x, from, to);
            for i in 1..=to {
                if f[i] == sl[i] && f[i] != 0 && f[i - 1] == -f[i] { b.at_close(i, f[i], "faster trendline turned"); }
                else if u("exit") == 0 && b.pos() != 0 && f[i] == -sl[i] { b.at_close(i, 0, "trendlines in opposite directions"); }
            }
            b.done()
        }
        "kftsm_ndb" => {
            let pn = u("period").max(1);
            let minor = u("minor") == 1;
            let w = if minor { 1 } else if u("printed") == 1 { pn.saturating_sub(1).max(1) } else { pn };
            let mut s = vec![0i8; n];
            let mut cur = 0;
            for i in 0..n {
                if i >= w && i >= 1 {
                    let (up, down) = (h[i] > hi(h, i - w, i), l[i] < lo(l, i - w, i));
                    if minor {
                        // an outside bar breaks both: daily bars do not say which came first, so the position is kept
                        if up != down { cur = if up { 1 } else { -1 }; }
                    } else {
                        if up && c[i] > c[i - 1] { cur = 1; }
                        if down && c[i] < c[i - 1] { cur = -1; }
                    }
                }
                s[i] = cur;
            }
            run_signal(x, from, to, &s, "opposite N-day breakout")
        }
        "kftsm_swg" => {
            let sw = g("swing");
            let mut s = vec![0i8; n];
            let (mut last, mut curh, mut curl, mut swh, mut swl, mut sig) = (0i8, c[0], c[0], f64::NAN, f64::NAN, 0i8);
            for i in 0..n {
                let ms = sw * c[i] / 100.;
                if last != 1 {
                    if h[i] > curh { curh = h[i]; }
                    if l[i] < curh - ms { last = 1; swh = curh; curl = l[i]; }
                } else {
                    if l[i] < curl { curl = l[i]; }
                    if h[i] > curl + ms { last = -1; swl = curl; curh = h[i]; }
                }
                if last == 1 && curl < swl { sig = -1; }
                if last == -1 && curh > swh { sig = 1; }
                s[i] = sig;
            }
            run_signal(x, from, to, &s, "opposite swing breakout")
        }
        "kftsm_swing" => {
            let pc = g("swing") / 100.;
            let active = g("active") >= 0.5;
            let mut b = Bk::new(x, from, to);
            let (mut last, mut curh, mut curl, mut swh, mut swl) = (0i8, c[0], c[0], f64::NAN, f64::NAN);
            let mut pend: Option<(i8, &str)> = None;
            for i in 0..=to {
                if let Some((d, why)) = pend.take() { b.go(i, d, o[i], "open", why); }
                let mp = b.pos();
                if active {} else if mp <= 0 && h[i] > swh { b.at_close(i, 1, "swing high broken"); } else if mp >= 0 && l[i] < swl { b.at_close(i, -1, "swing low broken"); }
                let was = last;
                if last != 1 {
                    if l[i] < curh - curh * pc { last = 1; swh = curh; curl = l[i]; } else if h[i] > curh { curh = h[i]; }
                }
                if last != -1 {
                    if h[i] > curl + curl * pc { last = -1; swl = curl; curh = h[i]; } else if l[i] < curl { curl = l[i]; }
                }
                // p.149 active rule: act on the recognition itself (last -1 = up swing); two flips in one bar cancel
                if active && i >= from && last != was { pend = Some(if last == -1 { (1, "new upswing") } else { (-1, "new downswing") }); }
            }
            b.done()
        }
        "kftsm_pf" => {
            let (bx, rev) = (g("box").max(1e-9), g("rev"));
            // lane K75 (R4 #277 (1)): default = a percent box on a log scale (box k spans [(1+p)^k, (1+p)^(k+1))), p = the
            // 5 points' share of the 2003 price (Table 5.2 'Futures 2003'): S&P average 965.23 -> 0.518%; NDX/QQQ 1,220.37 -> 0.410%
            let pct = match g("pct") { v if v > 0. => v, _ if matches!(x.r[0].ticker.as_str(), "NDX" | "QQQ") => 500. / 1220.37, _ => 500. / 965.23 };
            let (lit, k) = (g("mode") >= 0.5, (1. + pct / 100.).ln());
            let ip = |v: f64| if lit { (v / bx).trunc() } else { (v.ln() / k).trunc() };
            let md0 = |v: f64| if lit { (v % bx).abs() < 1e-9 } else { let q = v.ln() / k; (q - q.round()).abs() < 1e-9 };
            let mut b = Bk::new(x, from, to);
            let mut bh = ip(c[0]);
            let mut bl = ip(c[0]) + 1.;
            if md0(c[0]) { bl -= 1.; }
            let mut last: i8 = if c[0] >= (h[0] - l[0]) / 2. { 1 } else { -1 };
            let (mut trend, mut lasth, mut lastl) = (0i8, 0f64, 0f64);
            let (entry, risk, trail) = (g("entry") as u8, g("risk").max(1.), g("trail"));
            let (rf, triple) = (g("revfirst") >= 0.5, g("triple") >= 0.5);
            let price = |box_: f64| if lit { box_ * bx } else { (box_ * k).exp() };
            let (mut lasth2, mut lastl2) = (0f64, 0f64); // the column tops / bottoms before lasth / lastl
            let (mut pend, mut armed) = (0i8, false); // direction waiting for its entry; the trailing stop is on
            for i in 0..=to {
                // pullback entry: a limit at the box that leaves `risk` boxes to the stop box, at least a reversal back
                if entry == 1 && pend != 0 {
                    let (d, target) = (f64::from(pend), if pend > 0 { lastl - 1. + risk } else { lasth + 1. - risk });
                    let level = price(target);
                    let back = if pend > 0 { l[i] <= level && target <= bh - rev } else { h[i] >= level && target >= bl + rev };
                    if back && i >= from { b.go(i, pend, if (o[i] - level) * d < 0. { o[i] } else { level }, "limit", "P&F pullback"); pend = 0; }
                }
                let (was_trend, was_last, was_bh, was_bl) = (trend, last, bh, bl);
                let nh = ip(h[i]);
                let nl = ip(l[i]) + 1.;
                if md0(l[i]) { bl -= 1.; }
                if last == 1 {
                    if nh > bh && !(rf && bh - nl >= rev) {
                        bh = nh; bl = bh + 1.;
                        if trend < 1 && nh > lasth { trend = 1; }
                    } else if nl < bl {
                        bl = nl;
                        if bh - bl >= rev {
                            last = -1; lasth2 = lasth; lasth = bh; bh = bl - 1.;
                            if trend > -1 && bl < lastl { trend = -1; }
                        }
                    }
                } else if last == -1 {
                    if nl < bl && !(rf && nh - bl >= rev) {
                        bl = nl; bh = bl - 1.;
                        if trend > -1 && nl < lastl { trend = -1; }
                    } else if nh > bh {
                        bh = nh;
                        if bh - bl >= rev {
                            last = 1; lastl2 = lastl; lastl = bl; bl = bh + 1.;
                            if trend < 1 && bh > lasth { trend = 1; }
                        }
                    }
                }
                let sig = if trend != was_trend { trend } else { 0 }; // the simple buy / sell signal
                let turn = if last != was_last { last } else { 0 }; // a new column
                // the first day this column passes the previous one of its kind
                let brk: i8 = if last == 1 && bh > lasth && (turn != 0 || was_bh <= lasth) { 1 }
                    else if last == -1 && bl < lastl && (turn != 0 || was_bl >= lastl) { -1 }
                    else { 0 };
                let (s, out) = if !triple { (sig, 0) }
                    else if brk == 1 && lasth2 > 0. && lasth > lasth2 { (1, 0) }
                    else if brk == -1 && lastl2 > 0. && lastl == lastl2 { (-1, 0) }
                    else { (0, brk) };
                if out != 0 && b.pos() == -out { b.at_close(i, 0, "P&F opposite signal"); }
                if out != 0 && pend == -out { pend = 0; }
                if s != 0 {
                    let why = if s > 0 { "P&F buy" } else { "P&F sell" };
                    if b.pos() != s { armed = false; } // a reversed or closed position arms its own trail
                    if entry == 0 { b.at_close(i, s, why); pend = 0; }
                    else if b.pos() != s { if b.pos() != 0 { b.at_close(i, 0, why); } pend = s; }
                } else if pend != 0 && turn == pend && (entry != 1 || trail > 0. && armed) {
                    b.at_close(i, pend, "P&F reversal back"); pend = 0; armed = false;
                } else if trail > 0. {
                    let p = b.pos();
                    if p == 0 { if pend == 0 { armed = false; } }
                    else if armed && turn == -p { b.at_close(i, 0, "P&F trailing reversal"); pend = p; }
                    else if (p > 0 && last == 1 && bh - lastl >= trail) || (p < 0 && last == -1 && lasth - bl >= trail) { armed = true; }
                }
            }
            b.done()
        }
        "kftsm_momentum_fade" => {
            let (span, w) = (u("period").max(1), u("length").max(2));
            let m: Vec<f64> = (0..n).map(|i| if i >= span { c[i] - c[i - span] } else { 0. }).collect();
            let ub: Vec<f64> = (0..n).map(|i| if i + 1 >= w + span { 2. * sd_at(&m, w, i) } else { f64::NAN }).collect();
            momentum_fade(x, from, to, &m, &ub, u("kind"), u("hold"), u("exit"))
        }
        "kftsm_bb_ma" => {
            let (pn, k) = (u("period").max(2), g("nsd"));
            let ma = sma(c, pn);
            let up: Vec<f64> = (0..n).map(|i| ma[i] + k * sd_at(c, pn, i)).collect();
            let dn: Vec<f64> = (0..n).map(|i| ma[i] - k * sd_at(c, pn, i)).collect();
            let mut b = Bk::new(x, from, to);
            let mut pend: Option<(i8, &str)> = None;
            for i in from..=to {
                if let Some((d, why)) = pend.take() { b.go(i, d, o[i], "open", why); }
                let mp = b.pos();
                pend = if crosses_above(c, &up, i) && mp != 1 { Some((1, "close crossed above upper band")) }
                    else if crosses_below(c, &dn, i) && mp != -1 { Some((-1, "close crossed below lower band")) }
                    else if (mp > 0 && crosses_below(c, &ma, i)) || (mp < 0 && crosses_above(c, &ma, i)) { Some((0, "close crossed the average")) }
                    else { None };
            }
            b.done()
        }
        "kftsm_fc_bb_abx" => fc_abx(x, from, to, u("period").max(2), g("nsd")),
        "kftsm_ma_pct_band" => {
            let ma = sma(c, u("period").max(1));
            let k = g("pcband") / 100.;
            let printed = g("lower") >= 0.5;
            let (hl, volf) = (g("intraday") >= 0.5, g("volf") >= 0.5);
            let inside = !hl && g("neutral") >= 1.5; // Gunn, Trading Regime Analysis, PDF p.241: flat inside the band
            let neutral = !inside && (hl || g("neutral") >= 0.5); // p.78: the high/low rules exit at the average
            let up: Vec<f64> = ma.iter().map(|m| m + m * k).collect();
            let dn: Vec<f64> = ma.iter().map(|m| if printed { m / (1. + k) } else { m - m * k }).collect();
            // p.179: volume 20% above its 10-day average confirms
            let ok = |i: usize| !volf || (i >= 9 && x.r[i].volume.is_some_and(|v| v >= 1.2 * (i - 9..=i).map(|j| x.r[j].volume.unwrap_or(f64::NAN)).sum::<f64>() / 10.));
            let mut b = Bk::new(x, from, to);
            for i in from..=to {
                if hl {
                    // yesterday's levels are the resting orders; today's volume is not known at an intraday fill
                    if i == 0 { continue; }
                    let j = i - 1;
                    if b.pos() > 0 && l[i] <= ma[j] { b.exit(i, o[i].min(ma[j]), "low through the average"); }
                    if b.pos() < 0 && h[i] >= ma[j] { b.exit(i, o[i].max(ma[j]), "high through the average"); }
                    if ok(j) && h[i] >= up[j] { b.go(i, 1, o[i].max(up[j]), "stop", "high through upper band"); }
                    else if ok(j) && l[i] <= dn[j] { b.go(i, -1, o[i].min(dn[j]), "stop", "low through lower band"); }
                } else {
                    if neutral && ((b.pos() > 0 && c[i] < ma[i]) || (b.pos() < 0 && c[i] > ma[i])) { b.exit(i, c[i], "back through the average"); }
                    if inside && ((b.pos() > 0 && c[i] <= up[i]) || (b.pos() < 0 && c[i] >= dn[i])) { b.exit(i, c[i], "close back inside the band"); }
                    if ok(i) && c[i] > up[i] { b.at_close(i, 1, "close above upper band"); }
                    if ok(i) && c[i] < dn[i] { b.at_close(i, -1, "close below lower band"); }
                }
            }
            b.done()
        }
        "kftsm_ma_tr_band" => {
            let pn = u("period").max(1);
            let (ma, at) = (sma(c, pn), sma(&true_range(x.r), pn));
            let k = g("band");
            let mut b = Bk::new(x, from, to);
            for i in from.max(1)..=to {
                if c[i] > ma[i - 1] + at[i - 1] * k { b.at_close(i, 1, "close above upper band"); }
                if c[i] < ma[i - 1] - at[i - 1] * k { b.at_close(i, -1, "close below lower band"); }
            }
            b.done()
        }
        "kftsm_triple_smooth" => {
            let a = |k: &str| 2. / (g(k).max(1.) + 1.);
            let s1 = expo(c, a("len1"));
            let s2 = expo(&s1, a("len2"));
            let s3 = expo(&s2, a("len3"));
            let mut b = Bk::new(x, from, to);
            for i in from.max(1)..=to {
                if s3[i] > s3[i - 1] { b.at_close(i, 1, "triple smoothing turned up"); } else if s3[i] < s3[i - 1] { b.at_close(i, -1, "triple smoothing turned down"); }
            }
            b.done()
        }
        "kftsm_vol_breakout" => {
            let v = sma(&true_range(x.r), u("length").max(1));
            let (k, lag) = (g("factor"), u("vlag").min(1));
            let mut b = Bk::new(x, from, to);
            for i in from.max(1)..=to {
                let vv = v[i - lag];
                if c[i] - c[i - 1] > k * vv { b.at_close(i, 1, "up close beyond k x ATR"); } else if c[i - 1] - c[i] > k * vv { b.at_close(i, -1, "down close beyond k x ATR"); }
            }
            b.done()
        }
        "kftsm_raschke_first_cross" => raschke(x, from, to, u("osc1").max(1), u("osc2").max(1), u("ntrend").max(1), g("vfilter")),
        "kftsm_keltner" => {
            let pn = u("period").max(1);
            let typ: Vec<f64> = (0..n).map(|i| (h[i] + l[i] + c[i]) / 3.).collect();
            let rng: Vec<f64> = (0..n).map(|i| h[i] - l[i]).collect();
            let (m, r) = (sma(&typ, pn), sma(&rng, pn));
            let mut b = Bk::new(x, from, to);
            for i in from..=to {
                if c[i] > m[i] + r[i] { b.at_close(i, 1, "close above upper band"); } else if c[i] < m[i] - r[i] { b.at_close(i, -1, "close below lower band"); }
            }
            b.done()
        }
        "kftsm_parabolic" => parabolic(x, from, to, g("afmin"), g("afinc"), g("afmax")),
        "kftsm_keyrev_day" => key_reversal_day(x, from, to, g("filter") >= 0.5, g("exit").round() as u8, g("long") >= 0.5, g("beyond").round() as u8, g("stop") >= 0.5, g("heavy").round() as u8),
        "kftsm_directional_parabolic" => directional_parabolic(x, from, to, u("level") == 1, u("revision") == 1),
        "kftsm_regression_channel" => regression_channel(x, from, to, g("swing") / 100., u("reverse") == 1),
        "kftsm_season_windows" => season_windows(x, from, to, u("year") == 1),
        "kftsm_nofri" => nofri(x, from, to, g("ticks"), u("cancel") == 1, u("nowait") == 0, u("stop") == 1),
        "kftsm_outside_day" => outside_day(x, from, to, u("length").max(1), u("hold").max(1), u("stop_ref") == 1),
        "kftsm_donchian_4wk" => donchian_weeks(x, from, to, u("weeks").max(1) as i64),
        "kftsm_weekly_channel" => weekly_channel(x, from, to, u("weeks").max(1)),
        "kftsm_kama" | "kftsm_adapt_exp" | "kftsm_vidya" | "kftsm_adapt_r2" | "kftsm_adapt_rsi" => {
            let printed = id == "kftsm_adapt_rsi" && u("printed") == 1;
            let method = if id == "kftsm_adapt_r2" { u("method") } else { 0 };
            let pn = if printed { 20 } else if method > 0 { 9 } else { u("period").max(1) };
            let tr = match id {
                "kftsm_kama" => kama(c, pn),
                "kftsm_adapt_exp" => smoothed(c, pn),
                "kftsm_vidya" => vidya(c, pn, u("per2").max(2)),
                "kftsm_adapt_rsi" => adapt_rsi(c, pn, printed),
                _ if method > 0 => adapt_r_half(c, pn, method == 2),
                _ => adapt_r2(c, pn),
            };
            let er_exit = if id == "kftsm_kama" { g("er_exit") } else { 0. };
            adaptive_driver(x, from, to, &tr, pn, g("sdfilter"), g("mfilter"), er_exit)
        }
        "kftsm_hh_ma" | "kftsm_hh_cross" => {
            // R4 #253: the close (an average of length 1) or the fast average against the slow one, in exact arithmetic
            let (na, nb) = if id == "kftsm_hh_ma" { (1, u("period").max(1)) } else { (u("fast").max(1), u("slow").max(1)) };
            let ac = AvgCmp::new(c, na, nb);
            let mut b = Bk::new(x, from, to);
            for i in from..=to {
                if h[i] == l[i] { continue; }
                let (now, prev) = (ac.at(i), if i > 0 { ac.at(i - 1) } else { None });
                use std::cmp::Ordering::{Greater, Less};
                let up = now == Some(Greater) && matches!(prev, Some(o) if o != Greater);
                let dn = now == Some(Less) && matches!(prev, Some(o) if o != Less);
                let what = if id == "kftsm_hh_ma" { ("close crossed above MA", "close crossed below MA") } else { ("fast MA crossed above slow MA", "fast MA crossed below slow MA") };
                if up { b.at_close(i, 1, what.0); } else if dn { b.at_close(i, -1, what.1); }
            }
            b.done()
        }
        "kftsm_hh_channel" => {
            let pn = u("period").max(1);
            let mut b = Bk::new(x, from, to);
            for i in from.max(pn)..=to {
                if c[i] > hi(h, i - pn, i) { b.at_close(i, 1, "close above N-day high"); } else if c[i] < lo(l, i - pn, i) { b.at_close(i, -1, "close below N-day low"); }
            }
            b.done()
        }
        "kftsm_mod_3ma" | "kftsm_4_9_18" => {
            let (n1, n2, n3) = (u("length1").max(1), u("length2").max(1), u("length3").max(1));
            let m3 = sma(c, n3);
            let ac = AvgCmp::new(c, n2, n1); // fast vs slow, exact (R4 #253)
            let mut b = Bk::new(x, from, to);
            for i in from.max(1)..=to {
                // confirming average rising/falling: sign of C[i] - C[i-n3] (R4 #253), both averages defined
                let rise = if m3[i].is_finite() && m3[i - 1].is_finite() { c[i] - c[i - n3] } else { f64::NAN };
                let fs = ac.at(i);
                if fs == Some(std::cmp::Ordering::Greater) && rise > 0. { b.at_close(i, 1, "crossover up, confirming MA rising"); }
                if fs == Some(std::cmp::Ordering::Less) && rise < 0. { b.at_close(i, -1, "crossover down, confirming MA falling"); }
            }
            b.done()
        }
        "kftsm_moon" => if u("rule") == 1 { moon_printed(x, from, to) } else { moon_trading(x, from, to, u("fstoch").max(1), g("overbot"), g("oversold"), g("exit"), u("holddays")) },
        "kftsm_multi_tf" => multi_tf(x, from, to, u("fast").max(1), u("slow").max(2), g("overbot"), g("oversold")),
        "kftsm_month_end" => month_end(x, from, to, u("day").min(1), u("exit_day").max(1)),
        "kftsm_hirsch" => hirsch(x, from, to, g("in_month").round() as i64, g("out_month").round() as i64),
        "kftsm_trix" => {
            // R1-1116: Hutson (p.273): log price, one smoothing constant, three times; two-day rise = buy, two-day fall = sell (reverse).
            let a = 2. / (u("period").max(1) as f64 + 1.);
            let lc: Vec<f64> = c.iter().map(|v| v.ln()).collect();
            let s3 = expo(&expo(&expo(&lc, a), a), a);
            let mut b = Bk::new(x, from, to);
            let m = u("signal");
            if m >= 1 {
                // R4 #1337 (mpmm p.245, Chart 10.11): the 1-day change of the triple smoothing against its own EMA.
                let t: Vec<f64> = (0..s3.len()).map(|i| if i > 0 { s3[i] - s3[i - 1] } else { 0. }).collect();
                let e = expo(&t, 2. / (m as f64 + 1.));
                for i in from.max(1)..=to {
                    if t[i] > e[i] && t[i - 1] <= e[i - 1] { b.at_close(i, 1, "TRIX crossed above its signal line"); }
                    else if t[i] < e[i] && t[i - 1] >= e[i - 1] { b.at_close(i, -1, "TRIX crossed below its signal line"); }
                }
                return Some(b.done());
            }
            for i in from.max(2)..=to {
                if s3[i] > s3[i - 1] && s3[i - 1] > s3[i - 2] { b.at_close(i, 1, "two-day rise of the triple smoothing"); }
                else if s3[i] < s3[i - 1] && s3[i - 1] < s3[i - 2] { b.at_close(i, -1, "two-day decline of the triple smoothing"); }
            }
            b.done()
        }
        "kftsm_moving_channel" => moving_channel(x, from, to, u("n").max(2), g("w")),
        _ => return None,
    })
}

fn fc_abx(x: &Ctx, from: usize, to: usize, pn: usize, k: f64) -> Vec<Trade> {
    let (o, c, n) = (&x.o, &x.c, x.r.len());
    let ma = sma(c, pn);
    let sd: Vec<f64> = (0..n).map(|i| sd_at(c, pn, i)).collect();
    let band = |m: f64| -> Vec<f64> { (0..n).map(|i| ma[i] + m * sd[i]).collect() };
    let (ou, ol, iu, il) = (band(k), band(-k), band(k / 2.), band(-k / 2.));
    let mut out = vec![];
    let mut cur: Option<(Trade, u8)> = None; // trade, contracts left (of 2)
    let mut pend: (i8, u8) = (0, 0); // entry dir, exits count
    let close_part = |t: &mut Trade, i: usize, px: f64, f: f64| t.exits.push((i, px, f));
    let finish = |mut t: Trade, why: &str| -> Trade {
        let tot: f64 = t.exits.iter().map(|e| e.2).sum();
        t.exit_px = t.exits.iter().map(|e| e.1 * e.2).sum::<f64>() / tot;
        t.exit_i = t.exits.last().unwrap().0; t.signal_i = t.exit_i.saturating_sub(1); t.reason = why.into();
        if t.exits.len() == 1 { t.exits.clear(); }
        t
    };
    for i in from..=to {
        let (ed, ex) = std::mem::take(&mut pend);
        if ed != 0 {
            if let Some((mut t, left)) = cur.take() { close_part(&mut t, i, o[i], left as f64 / 2.); out.push(finish(t, "reversed by opposite band entry")); }
            if i <= to { cur = Some((Trade { dir: ed as f64, legs: vec![Leg { i, px: o[i], w: 1. }], exit_i: i, exit_px: o[i], reason: String::new(), entry_kind: "open", signal_i: i, open: false, exits: vec![] }, 2)); }
        } else if ex > 0 {
            if let Some((mut t, left)) = cur.take() {
                let k = ex.min(left);
                close_part(&mut t, i, o[i], k as f64 / 2.);
                if left - k == 0 { out.push(finish(t, "band exits")); } else { cur = Some((t, left - k)); }
            }
        }
        if i == to { break; }
        let mp = cur.as_ref().map_or(0, |t| t.0.dir as i8);
        if crosses_above(c, &ou, i) && mp != 1 { pend = (1, 0); continue; }
        if crosses_below(c, &ol, i) && mp != -1 { pend = (-1, 0); continue; }
        let mut e = 0u8;
        if mp > 0 { e += crosses_below(c, &iu, i) as u8 + crosses_below(c, &ma, i) as u8; }
        if mp < 0 { e += crosses_above(c, &il, i) as u8 + crosses_above(c, &ma, i) as u8; }
        pend = (0, e);
    }
    if let Some((mut t, left)) = cur {
        close_part(&mut t, to, c[to], left as f64 / 2.);
        let mut t = finish(t, "open");
        t.open = true;
        t.signal_i = to; // terminal mark, not a next-open liquidation signal
        out.push(t);
    }
    out
}

fn raschke(x: &Ctx, from: usize, to: usize, o1: usize, o2: usize, nt: usize, vf: f64) -> Vec<Trade> {
    let (c, n) = (&x.c, x.r.len());
    // R4 #256 (K64): the oscillator SMA3 - SMA10 and its 16-day average are computed values, which connors::sma cannot read
    // as printed decimals; on printed prices they are compared in exact integers (as #253): fast = (o2*S1 - o1*S2) /
    // (o1*o2*10^k), trend = sum of nt fasts / nt, so fast vs trend = nt*num(fast) vs num(trend) (IWM 2003-03-27: fast of
    // the 26th = trend of the 27th exactly). Floats only when a close cannot be read exactly.
    if let Some((fk, tr, den)) = raschke_exact(c, o1, o2, nt) {
        return raschke_core(x, from, to, &fk, &tr, 0, |m: i128| m as f64 / den > vf);
    }
    let (m1, m2) = (sma(c, o1), sma(c, o2));
    let fast: Vec<f64> = (0..n).map(|i| m1[i] - m2[i]).collect();
    let tr: Vec<Option<f64>> = sma(&fast, nt).into_iter().map(|v| v.is_finite().then_some(v)).collect();
    let fast: Vec<Option<f64>> = fast.into_iter().map(Some).collect();
    raschke_core(x, from, to, &fast, &tr, 0., |m: f64| m > vf)
}

/// Exact Raschke oscillator on printed closes: (nt * num(fast), num(trend), the common denominator), or None.
fn raschke_exact(c: &[f64], o1: usize, o2: usize, nt: usize) -> Option<(Vec<Option<i128>>, Vec<Option<i128>>, f64)> {
    let e = crate::connors::ExactSeries::new(&[c])?;
    let (s1, s2) = (e.sums(0, o1), e.sums(0, o2));
    let f: Vec<Option<i128>> = (0..c.len()).map(|i| Some(o2 as i128 * s1[i]? - o1 as i128 * s2[i]?)).collect();
    let tr = (0..c.len()).map(|i| if i + 1 < nt { None } else { f[i + 1 - nt..=i].iter().try_fold(0i128, |a, v| v.map(|v| a + v)) }).collect();
    Some((f.iter().map(|v| v.map(|v| v * nt as i128)).collect(), tr, (nt * o1 * o2) as f64 * 10f64.powi(e.scale as i32)))
}

/// Raschke's first cross on an oscillator `fast` and its average `tr` (same units; None = not yet defined).
fn raschke_core<T: Copy + PartialOrd + std::ops::Neg<Output = T>>(x: &Ctx, from: usize, to: usize, fast: &[Option<T>], tr: &[Option<T>], zero: T, above_vf: impl Fn(T) -> bool) -> Vec<Trade> {
    let (h, l, c) = (&x.h, &x.l, &x.c);
    let mut b = Bk::new(x, from, to);
    let (mut twait, mut owait, mut trmax, mut stage) = (0i8, 0i8, zero, 0i8);
    for i in 1..=to {
        let (Some(t0), Some(t1)) = (tr[i - 1], tr[i]) else { continue };
        // fast exists wherever its average does
        let (f0, f1) = (fast[i - 1].unwrap(), fast[i].unwrap());
        let mp = b.pos();
        if t0 <= zero && t1 > zero { twait = -1; owait = 0; trmax = t1; }
        if t0 >= zero && t1 < zero { twait = 1; owait = 0; trmax = -t1; }
        if t1 > zero && t0 > zero && t1 > trmax { trmax = t1; }
        if t1 < zero && t0 < zero && -t1 > trmax { trmax = -t1; }
        let mut order: Option<i8> = None;
        if above_vf(trmax) {
            if mp != 1 && twait < 0 {
                if owait == 0 && f0 > t1 && f1 <= t1 { owait = -1; }
                if owait == -1 && l[i] > l[i - 1] { order = Some(1); stage = 0; }
            }
            if mp != -1 && twait > 0 {
                if owait == 0 && f0 < t1 && f1 >= t1 { owait = 1; }
                if owait == 1 && h[i] < h[i - 1] { order = Some(-1); stage = 0; }
            }
        }
        let mut exit = false;
        if mp == 1 {
            if stage == 0 && c[i] > c[i - 1] { stage = 1; }
            if stage == 1 && c[i] < c[i - 1] { exit = true; twait = 0; }
        }
        if mp == -1 {
            if stage == 0 && c[i] < c[i - 1] { stage = 1; }
            if stage == 1 && c[i] > c[i - 1] { exit = true; twait = 0; }
        }
        if i < from { continue; }
        match order {
            Some(d) => b.at_close(i, d, "first cross"),
            None if exit => b.at_close(i, 0, "close turned against the trade"),
            None => {}
        }
    }
    b.done()
}

fn parabolic(x: &Ctx, from: usize, to: usize, afmin: f64, afinc: f64, afmax: f64) -> Vec<Trade> {
    let (o, h, l) = (&x.o, &x.h, &x.l);
    let mut b = Bk::new(x, from, to);
    let (mut pos, mut af, mut sar, mut hh, mut ll) = (1i8, afmin, l[0], h[0], l[0]);
    for i in 1..=to {
        let (prev_pos, prev_sar, prev_hh, prev_ll) = (pos, sar, hh, ll);
        if h[i] > hh { hh = h[i]; }
        if l[i] < ll { ll = l[i]; }
        if pos == 1 {
            if l[i] <= prev_sar { pos = -1; sar = hh; af = afmin; ll = l[i]; hh = h[i]; b.go(i, -1, o[i].min(prev_sar), "stop", "SAR penetrated"); }
        } else if h[i] >= prev_sar { pos = 1; sar = ll; af = afmin; ll = l[i]; hh = h[i]; b.go(i, 1, o[i].max(prev_sar), "stop", "SAR penetrated"); }
        if pos == 1 {
            if prev_pos == 1 { sar = prev_sar + af * (h[i - 1] - prev_sar); if hh > prev_hh { af = (af + afinc).min(afmax); } }
            if sar > l[i] { sar = l[i]; }
            if sar > l[i - 1] { sar = l[i - 1]; }
        } else {
            if prev_pos == -1 { sar = prev_sar + af * (l[i - 1] - prev_sar); if ll < prev_ll { af = (af + afinc).min(afmax); } }
            if sar < h[i] { sar = h[i]; }
            if sar < h[i - 1] { sar = h[i - 1]; }
        }
    }
    b.done()
}

fn outside_day(x: &Ctx, from: usize, to: usize, len: usize, hold: usize, code_stop: bool) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut b = Bk::new(x, from, to);
    let (mut stop, mut entry) = (0f64, 0usize);
    for i in from.max(len)..=to {
        if b.pos() != 0 && i > entry {
            let d = b.pos();
            if (d > 0 && l[i] < stop) || (d < 0 && h[i] > stop) {
                let px = if d > 0 { o[i].min(stop) } else { o[i].max(stop) };
                b.exit(i, px, "outside-day stop");
            } else if i - entry >= hold { b.at_close(i, 0, "time exit (close N days after entry)"); }
        }
        let (rh, rl) = (hi(h, i - len, i), lo(l, i - len, i));
        if h[i] > rh && l[i] < rl {
            let d = if c[i] > rh { 1 } else if c[i] < rl { -1 } else { 0 };
            if d != 0 && d != b.pos() {
                // A final-close reversal still liquidates the held position.
                // Bk suppresses only the new entry outside [from, to).
                b.at_close(i, d, "opposite outside day");
                entry = i;
                stop = match (d, code_stop) { (1, false) => l[i], (1, true) => rl, (_, false) => h[i], _ => rh };
            }
        }
    }
    b.done()
}

/// exit: 0 next open, 1 next close, 2 opposite signal. beyond (Rotella pdf 314): 1 = open also beyond the prior extreme, 2 = close beyond the prior opposite extreme.
#[allow(clippy::too_many_arguments)]
fn key_reversal_day(x: &Ctx, from: usize, to: usize, filter: bool, exit: u8, long: bool, beyond: u8, stop: bool, heavy: u8) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut b = Bk::new(x, from, to);
    for i in from.max(2)..=to {
        // exit < 2: the trade is one day old, so bar i - 1 is the reversal day; a stop fills at its level, or the open if gapped
        let d = b.pos();
        if exit < 2 && d != 0 {
            let hit = stop && exit == 1 && if d < 0 { h[i] > h[i - 1] } else { l[i] < l[i - 1] };
            if hit { b.exit(i, if d < 0 { o[i].max(h[i - 1]) } else { o[i].min(l[i - 1]) }, "stop at the reversal day's extreme"); }
            else { b.exit(i, if exit == 1 { c[i] } else { o[i] }, "next day"); }
        }
        let vol = |k: usize| x.r[k].volume.unwrap_or(f64::NAN);
        let n = if heavy == 2 { 50 } else { 20 };
        if heavy > 0 && !(i >= n && vol(i) * n as f64 > (i - n..i).map(vol).sum::<f64>()) { continue; }
        let sell = match beyond { 1 => o[i] > h[i - 1], 2 => c[i] < l[i - 1], _ => true };
        let buy = match beyond { 1 => o[i] < l[i - 1], 2 => c[i] > h[i - 1], _ => true };
        if sell && h[i] > h[i - 1] && c[i] < c[i - 1] && (!filter || c[i - 1] > c[i - 2]) { b.at_close(i, -1, "downward key reversal"); }
        else if long && buy && l[i] < l[i - 1] && c[i] > c[i - 1] && (!filter || c[i - 1] < c[i - 2]) { b.at_close(i, 1, "upward key reversal"); }
    }
    b.done()
}

fn donchian_weeks(x: &Ctx, from: usize, to: usize, nw: i64) -> Vec<Trade> {
    let (o, h, l) = (&x.o, &x.h, &x.l);
    let wk: Vec<i64> = x.r.iter().map(|r| week(&r.date)).collect();
    let mut b = Bk::new(x, from, to);
    let (mut start, mut cur) = (0usize, 0usize); // first bar of the window / of the current week
    for i in 0..=to {
        if wk[i] != wk[cur] { cur = i; }
        while wk[start] < wk[i] - nw { start += 1; }
        // the window must hold nw full calendar weeks: data must begin before its first week
        if i < from || wk[0] >= wk[i] - nw || start >= cur { continue; }
        let (hh, ll) = (hi(h, start, cur), lo(l, start, cur));
        let (up, dn) = (h[i] > hh, l[i] < ll);
        match b.pos() {
            1 => if dn { b.go(i, -1, o[i].min(ll), "stop", "four-week low broken"); },
            -1 => if up { b.go(i, 1, o[i].max(hh), "stop", "four-week high broken"); },
            _ => if up && !dn { b.go(i, 1, o[i].max(hh), "stop", "four-week high broken"); } else if dn && !up { b.go(i, -1, o[i].min(ll), "stop", "four-week low broken"); },
        }
    }
    b.done()
}

/// Hochheimer's weekly price channel (Kaufman p.178): on the last session of each calendar week, a close above the highest (below the lowest)
/// of the last sessions' closes of the previous nw weeks goes long (short) at that close; always in the market.
fn weekly_channel(x: &Ctx, from: usize, to: usize, nw: usize) -> Vec<Trade> {
    let (c, n) = (&x.c, x.c.len());
    let wk: Vec<i64> = x.r.iter().map(|r| week(&r.date)).collect();
    let mut b = Bk::new(x, from, to);
    let mut ends: Vec<usize> = vec![]; // last session index of each finished week before the current one
    for i in 0..=to {
        let last = i + 1 >= n || wk[i + 1] != wk[i];
        if !last { continue; }
        if i >= from && ends.len() >= nw {
            let w = &ends[ends.len() - nw..];
            let (hh, ll) = (w.iter().map(|&k| c[k]).fold(f64::NEG_INFINITY, f64::max), w.iter().map(|&k| c[k]).fold(f64::INFINITY, f64::min));
            if c[i] > hh { b.at_close(i, 1, "Friday close above the highest weekly close"); } else if c[i] < ll { b.at_close(i, -1, "Friday close below the lowest weekly close"); }
        }
        ends.push(i);
    }
    b.done()
}

fn kama(c: &[f64], pn: usize) -> Vec<f64> {
    let n = c.len();
    let mut a = vec![f64::NAN; n];
    if n == 0 { return a; }
    a[0] = c[0];
    for i in 1..n {
        let mut er = 1.;
        if i >= pn {
            let sig = (c[i] - c[i - pn]).abs();
            let noise: f64 = (i + 1 - pn..=i).map(|k| (c[k] - c[k - 1]).abs()).sum();
            if noise != 0. { er = sig / noise; }
        }
        let sc = (er * (0.666 - 0.0645) + 0.0645f64).powi(2);
        a[i] = a[i - 1] + sc * (c[i] - a[i - 1]);
    }
    a
}
fn vidya(c: &[f64], pn: usize, hp: usize) -> Vec<f64> {
    let n = c.len();
    let mut v = vec![f64::NAN; n];
    let sc = 2. / (pn as f64 + 1.);
    for i in 0..n {
        let (s1, s2) = (sd_at(c, pn, i), sd_at(c, hp, i));
        // The unavailable historical volatility window cannot become a close-based
        // trading signal. Seed once, then explicitly carry through the 0/0 case.
        if !s1.is_finite() || !s2.is_finite() { continue; }
        v[i] = if i == 0 || !v[i - 1].is_finite() { c[i] }
            else if s2 == 0. { v[i - 1] }
            else { let k = s1 / s2; k * sc * c[i] + (1. - k * sc) * v[i - 1] };
    }
    v
}
fn adapt_r2(c: &[f64], pn: usize) -> Vec<f64> {
    let n = c.len();
    let mut a = vec![f64::NAN; n];
    for i in 0..n {
        if i == 0 || i + 1 < pn { a[i] = c[i]; continue; }
        let (xs, ys): (Vec<f64>, Vec<f64>) = (i + 1 - pn..=i).map(|k| ((k + 1) as f64, c[k])).unzip();
        let (mx, my) = (xs.iter().sum::<f64>() / pn as f64, ys.iter().sum::<f64>() / pn as f64);
        let (mut sxy, mut sxx, mut syy) = (0., 0., 0.);
        for k in 0..pn { sxy += (xs[k] - mx) * (ys[k] - my); sxx += (xs[k] - mx).powi(2); syy += (ys[k] - my).powi(2); }
        let r = if sxx > 0. && syy > 0. { sxy / (sxx * syy).sqrt() } else { 0. };
        a[i] = a[i - 1] + r * r * (c[i] - a[i - 1]);
    }
    a
}
/// p.608 "Adaptive R2": sc = (correlation + 1) / 2, of the closes (Method 1) or of close - linear regression value (Method 2).
fn adapt_r_half(c: &[f64], pn: usize, residual: bool) -> Vec<f64> {
    let n = c.len();
    // least-squares slope parts of a window against 0..pn
    let parts = |w: &[f64]| {
        let (mx, my) = ((pn - 1) as f64 / 2., w.iter().sum::<f64>() / pn as f64);
        let (mut sxy, mut sxx, mut syy) = (0., 0., 0.);
        for (k, y) in w.iter().enumerate() { let dx = k as f64 - mx; sxy += dx * (y - my); sxx += dx * dx; syy += (y - my).powi(2); }
        (sxy, sxx, syy, mx, my)
    };
    let series: Vec<f64> = if residual {
        (0..n).map(|i| {
            if i + 1 < pn { return f64::NAN; }
            let (sxy, sxx, _, mx, my) = parts(&c[i + 1 - pn..=i]);
            c[i] - (my + sxy / sxx * ((pn - 1) as f64 - mx))
        }).collect()
    } else { c.to_vec() };
    let first = if residual { 2 * pn - 2 } else { pn }; // closes seed the trend before this bar
    let mut a = c.to_vec();
    for i in first.max(1)..n {
        let (sxy, sxx, syy, _, _) = parts(&series[i + 1 - pn..=i]);
        let sc = if sxx > 0. && syy > 0. { (sxy / (sxx * syy).sqrt() + 1.) / 2. } else { 0. };
        a[i] = a[i - 1] + sc * (c[i] - a[i - 1]);
    }
    a
}
fn adapt_rsi(c: &[f64], pn: usize, printed: bool) -> Vec<f64> {
    let strength = rsi(c, pn);
    let mut trend = vec![f64::NAN; c.len()];
    if c.is_empty() { return trend; }
    trend[0] = c[0];
    for i in 1..c.len() {
        trend[i] = trend[i - 1]; // missing RSI prehistory is not a fabricated RSI
        if printed && i < pn { trend[i] = c[i]; continue; } // p.608: currentbar <= period then ARSI = close
        if strength[i].is_finite() {
            let sc = if printed { strength[i] / 100. } else { (strength[i] / 100. - 0.5).abs() * 2. };
            trend[i] += sc * (c[i] - trend[i - 1]);
        }
    }
    trend
}
fn adaptive_driver(x: &Ctx, from: usize, to: usize, tr: &[f64], pn: usize, sdf: f64, mf: f64, er_exit: f64) -> Vec<Trade> {
    let n = tr.len();
    let mut ch = vec![f64::NAN; n];
    for i in 1..n { ch[i] = tr[i] - tr[i - 1]; }
    let mut b = Bk::new(x, from, to);
    // efficiency ratio over pn bars, as in KAMA
    let c = &x.c;
    let er = |i: usize| { let path: f64 = (i + 1 - pn..=i).map(|k| (c[k] - c[k - 1]).abs()).sum(); if path > 0. { (c[i] - c[i - pn]).abs() / path } else { 0. } };
    let mut last = 0i8; // the code's `signal`: after a profit exit the same side is not re-entered
    for i in from.max(pn + 5).max(21)..=to {
        if er_exit > 0. && b.pos() != 0 && er(i - 1) > er_exit && er(i) < er(i - 1) { b.at_close(i, 0, "efficiency ratio falls from its peak"); }
        let sd = sd_at(&ch, 20, i - 1);
        if !(ch[i].abs() > sdf * sd && ch[i].abs() > mf) { continue; }
        let (d, why) = if tr[i] > tr[i - 1] { (1, "trend turned up beyond filter") } else if tr[i] < tr[i - 1] { (-1, "trend turned down beyond filter") } else { continue };
        if er_exit > 0. && d == last { continue; }
        last = d;
        b.at_close(i, d, why);
    }
    b.done()
}

fn fastk(x: &Ctx, len: usize, i: usize) -> f64 {
    if i + 1 < len { return f64::NAN; }
    let (hh, ll) = (hi(&x.h, i + 1 - len, i + 1), lo(&x.l, i + 1 - len, i + 1));
    if hh > ll { (x.c[i] - ll) / (hh - ll) * 100. } else { 0. }
}

/// p.525 "Buy Full, Sell New": moon_days tags a full moon +1 and a new moon -1, which is the side.
fn moon_printed(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let moon = moon_days(x);
    let mut b = Bk::new(x, from, to);
    for i in from..=to {
        if moon[i] != 0 && moon[i] != b.pos() { b.at_close(i, moon[i], if moon[i] == 1 { "full moon" } else { "new moon" }); }
    }
    b.done()
}

fn moon_trading(x: &Ctx, from: usize, to: usize, len: usize, ob: f64, os: f64, ex: f64, hold: usize) -> Vec<Trade> {
    let moon = moon_days(x);
    let mut b = Bk::new(x, from, to);
    let mut nd = 0usize;
    for i in from..=to {
        let st = fastk(x, len, i);
        if !st.is_finite() { continue; }
        let mp = b.pos();
        nd += 1;
        let m = moon[i];
        let sell = mp > -1 && st >= ob && m != 0;
        let buy = mp < 1 && st <= os && m != 0;
        if sell || buy { nd = 0; }
        let mut exit = None;
        if mp == 1 {
            if st >= 100. - ex { exit = Some("stochastic reached exit level"); }
            if exit.is_none() && hold > 0 && nd >= hold { exit = Some("holding days"); }
            if exit.is_none() && m == 1 { exit = Some("full moon"); }
        }
        if mp == -1 {
            if st <= ex { exit = Some("stochastic reached exit level"); }
            if exit.is_none() && hold > 0 && nd >= hold { exit = Some("holding days"); }
            if exit.is_none() && m == -1 { exit = Some("new moon"); }
        }
        if sell { b.at_close(i, -1, "moon + overbought"); } else if buy { b.at_close(i, 1, "moon + oversold"); } else if let Some(w) = exit { b.at_close(i, 0, w); }
    }
    b.done()
}

fn multi_tf(x: &Ctx, from: usize, to: usize, fast: usize, slow: usize, ob: f64, os: f64) -> Vec<Trade> {
    let n = x.r.len();
    let wk: Vec<i64> = x.r.iter().map(|r| week(&r.date)).collect();
    // weekly closes in order, with the bar index from which each one is known
    let mut weekly: Vec<(usize, f64)> = vec![];
    for j in 0..n {
        let last = j + 1 == n || wk[j + 1] != wk[j];
        if !last { continue; }
        let known = if weekday(&x.r[j].date) >= 4 { j } else { j + 1 };
        weekly.push((known, x.c[j]));
    }
    let fk: Vec<f64> = (0..n).map(|i| fastk(x, fast, i)).collect();
    let sk = sma(&fk, 3);
    let mut b = Bk::new(x, from, to);
    let mut w = 0usize; // number of weekly bars known
    for i in 0..=to {
        while w < weekly.len() && weekly[w].0 <= i { w += 1; }
        if i < from || w < slow || !sk[i].is_finite() { continue; }
        let cl: Vec<f64> = weekly[w - slow..w].iter().map(|v| v.1).collect();
        let s = lr_slope(&cl, slow, slow - 1);
        let mp = b.pos();
        if s > 0. && sk[i] < os { b.at_close(i, 1, "weekly slope up, daily stochastic oversold"); }
        else if s < 0. && sk[i] > ob { b.at_close(i, -1, "weekly slope down, daily stochastic overbought"); }
        else if (s > 0. && mp < 0) || (s < 0. && mp > 0) { b.at_close(i, 0, "weekly slope turned"); }
    }
    b.done()
}

fn month_end(x: &Ctx, from: usize, to: usize, day: usize, exit_day: usize) -> Vec<Trade> {
    let n = x.r.len();
    let mo: Vec<i64> = x.r.iter().map(|r| { let (y, m, _) = ymd(&r.date); y * 12 + m }).collect();
    let mut b = Bk::new(x, from, to);
    let mut count = 0usize; // trading day number within the month
    let mut target = 0i64; // month in which to exit
    for i in 0..=to {
        count = if i > 0 && mo[i] == mo[i - 1] { count + 1 } else { 1 };
        if b.pos() == 1 && mo[i] == target && count == exit_day { b.at_close(i, 0, "trading day N of the new month"); }
        // entry bar = last (day 0) or second-to-last (day 1) trading day of its month
        let entry = i + day + 1 < n && mo[i + day] == mo[i] && mo[i + day + 1] != mo[i];
        if entry && b.pos() == 0 && i >= from && i < to { b.at_close(i, 1, ""); target = mo[i] + 1; }
    }
    b.done()
}

fn hirsch(x: &Ctx, from: usize, to: usize, inm: i64, outm: i64) -> Vec<Trade> {
    let n = x.r.len();
    let mo: Vec<i64> = x.r.iter().map(|r| ymd(&r.date).1).collect();
    let mut b = Bk::new(x, from, to);
    for i in from..=to {
        let first = i > 0 && mo[i] == inm && mo[i - 1] != inm;
        let last = mo[i] == outm && i + 1 < n && mo[i + 1] != outm;
        if b.pos() == 1 && last { b.at_close(i, 0, "last trading day of April"); }
        else if b.pos() == 0 && first { b.at_close(i, 1, "first trading day of November"); }
    }
    b.done()
}

// ---- intraday EP block (lane K42, 4 Nov 2026, decision #211): TSM 1stHour Breakout (CD Ch16/19) on session-aligned 10-minute
// bars (DATA1) with the first 60-minute bar (DATA2) and daily bars (DATA3), one continuous series across days (EP2).
fn first_hour(x: &Ctx, from: usize, to: usize, len: usize, off: f64) -> Vec<Trade> {
    use crate::intraday::Level;
    let mut bk = crate::intraday_ep::Book::default();
    let (mut fbh, mut fbl, mut fbl1, mut fbd) = (f64::NAN, f64::NAN, f64::NAN, usize::MAX);
    let (mut c1, mut last) = (f64::NAN, None);
    let mut pend: ([bool; 2], Vec<Level>) = ([false; 2], vec![]); // (market exit of a [long, short] at the next open, entry stops)
    for i in from.max(len)..=to {
        let Some((open, close, m, b)) = crate::intraday_ep::day_bars(x, i, 10) else { continue };
        let fb = crate::intraday_ep::nbars(&m, open, 60, close)[0];
        let adr = (1..=len).map(|k| x.r[i - k].high - x.r[i - k].low).sum::<f64>() / len as f64; // DATA3: the last completed days
        for z in &b {
            let (ex, lv) = std::mem::take(&mut pend);
            if (ex[0] && bk.dir() > 0.0) || (ex[1] && bk.dir() < 0.0) { bk.exit(i, z.o, "market exit"); }
            let lv: Vec<Level> = lv.into_iter().filter(|l| bk.dir() != if l.up { 1.0 } else { -1.0 }).collect();
            if let Some((k, _, px, _)) = crate::intraday_w2b::first_exit(&m[z.a..z.b], 0, &lv) {
                bk.enter(if lv[k].up { 1.0 } else { -1.0 }, i, px, "stop", "reverse");
            }
            fbl1 = fbl;
            if z.e >= fb.e && fbd != i { fbd = i; fbh = fb.h; fbl = fb.l; } // DATA2's first bar of the day has completed
            if fbd == i && z.e < close {
                if c1 < fbh { pend.1.push(Level { up: true, px: fbh + off }); }
                if c1 > fbl { pend.1.push(Level { up: false, px: fbl - off }); }
            }
            pend.0 = [z.h >= fbl1 + adr, z.l <= fbh - adr];
            c1 = z.c;
        }
        if let Some(z) = b.last() { last = Some((i, z.c)); }
    }
    match last { Some((i, c)) => bk.finish(i, c), None => vec![] }
}
// ---- end intraday EP block

/// Entry prices by clock time, not bar position: minute 5 and minute 5k of a session that printed at its open.
fn early_entries(b: &[crate::intraday_ep::BarN], open: u16, k: usize) -> Option<(f64, f64)> {
    b.first().filter(|q| q.s == open)?;
    let at = |min: u16| b.iter().find(|q| q.s >= open + min).map(|q| q.o);
    Some((at(5)?, at(5 * k as u16)?))
}
/// The day's minutes and n-minute bars: SPY its own series; NIFTY 50 / NIFTYBANK the FUT1 futures minutes before 15:30, never the cash index (#177a, #476).
fn session(x: &Ctx, i: usize, n: u16) -> Option<(u16, Vec<crate::intraday::Bar1>, Vec<crate::intraday_ep::BarN>)> {
    let r = &x.r[i];
    if !r.ticker.starts_with("NIFTY") { return crate::intraday_ep::day_bars(x, i, n).map(|(open, _, m, b)| (open, m, b)); }
    let m = x.fut?.cut_at(15 * 60 + 30).day(&r.date)?;
    let open = crate::intraday::session_open(&r.ticker, &r.date);
    let b = crate::intraday_ep::nbars(&m, open, n, crate::intraday_ep::session_close(&r.ticker));
    (!b.is_empty()).then_some((open, m, b))
}
/// R4 #605: the excursions of a NIFTY trade are read from the futures minutes it was filled on.
fn on_futures(out: Vec<Trade>, x: &Ctx) -> Vec<Trade> {
    if let Some(r) = x.r.first().filter(|r| r.ticker.starts_with("NIFTY")) { out.iter().for_each(|t| crate::intraday::mark_fut(&r.ticker, t)); }
    out
}
/// p.282: fade the first 5 minutes' move at the 6th minute, reverse into it at 5 x `k` minutes, flat at the close.
fn early_patterns(x: &Ctx, from: usize, to: usize, k: usize, gap: bool) -> Vec<Trade> {
    let mut bk = crate::intraday_ep::Book::default();
    for i in from.max(1)..=to {
        let Some((open, _, b)) = session(x, i, 5) else { continue };
        let Some((fade, with)) = early_entries(&b, open, k) else { continue };
        let first = if gap { x.r[i].open - x.r[i - 1].close } else { b[0].c - b[0].o };
        if first == 0. || !first.is_finite() { continue; }
        let d = first.signum();
        bk.enter(-d, i, fade, "open", "fade");
        bk.enter(d, i, with, "open", "with the opening");
        bk.exit(i, b[b.len() - 1].c, "session close");
    }
    on_futures(bk.out, x)
}

/// 1987 pp.283-284: opening-range breakout, taken off on a test of the day's high / low at 11:00 and re-entered on a new break.
fn orb_day(x: &Ctx, from: usize, to: usize, len: u16, look: u16, reverse: bool) -> Vec<Trade> {
    let mut bk = crate::intraday_ep::Book::default();
    for i in from..=to {
        let Some((open, m, _)) = session(x, i, 1) else { continue };
        orb_session(&mut bk, &x.r[i].ticker, i, open, &m, len, look, reverse);
    }
    on_futures(bk.out, x)
}

#[allow(clippy::too_many_arguments)]
fn orb_session(bk: &mut crate::intraday_ep::Book, ticker: &str, i: usize, open: u16, m: &[crate::intraday::Bar1], len: u16, look: u16, reverse: bool) {
    use crate::intraday_ep::Fill;
    let Some(first) = m.iter().position(|b| b.m >= open + len).filter(|&k| k > 0) else { return };
    let hi = m[..first].iter().fold(f64::MIN, |a, b| a.max(b.h));
    let lo = m[..first].iter().fold(f64::MAX, |a, b| a.min(b.l));
    let (mut day_hi, mut day_lo) = (hi, lo);
    // side of the day; level to buy (sell) again after the test; is the range stop still working
    let (mut d, mut again, mut stopped_by_range) = (0f64, None::<f64>, true);
    let (mut tested, mut looked, mut done) = (false, false, false);
    let (from11, till) = (open + look, open + look + len);
    let mut before = (hi, lo); // session high / low before the 11:00 bar
    for (k, b) in m.iter().enumerate().skip(first) {
        if b.m < from11 { before = (before.0.max(b.h), before.1.min(b.l)); }
        let held = bk.dir() != 0.;
        if done {
        } else if d == 0. {
            let (up, dn) = (b.h > hi, b.l < lo);
            if up || dn {
                d = if up && (!dn || (b.o - hi).abs() <= (b.o - lo).abs()) { 1. } else { -1. };
                let px = if d > 0. { b.o.max(hi) } else { b.o.min(lo) };
                bk.at_touch(ticker, b, px);
                bk.enter(d, i, px, "stop", "range breakout");
            }
        } else if stopped_by_range && (if d > 0. { b.l < lo } else { b.h > hi }) {
            let px = if d > 0. { b.o.min(lo) } else { b.o.max(hi) };
            bk.at_touch(ticker, b, px);
            if reverse { bk.enter(-d, i, px, "stop", "support / resistance broken"); stopped_by_range = false; again = None; tested = false; looked = true; }
            else { bk.exit(i, px, "support / resistance broken"); done = true; }
        } else if let Some(level) = again {
            if d * ((if d > 0. { b.h } else { b.l }) - level) > 0. {
                let px = if d > 0. { b.o.max(level) } else { b.o.min(level) };
                bk.at_touch(ticker, b, px);
                bk.enter(d, i, px, "stop", "new breakout");
                again = None;
            }
        }
        // the 11:00 bar: a test counts only for a position held before this minute
        if !looked && held && b.m >= from11 && b.m < till && (if d > 0. { b.h >= before.0 } else { b.l <= before.1 }) { tested = true; }
        day_hi = day_hi.max(b.h);
        day_lo = day_lo.min(b.l);
        if !looked && b.m >= from11 && (b.m + 1 >= till || k + 1 == m.len() || m[k + 1].m >= till) {
            looked = true;
            if tested && bk.dir() != 0. {
                bk.at(ticker, b.m, Fill::Close);
                bk.exit(i, b.c, "test at 11:00");
                again = Some(if d > 0. { day_hi } else { day_lo });
            }
        }
    }
    if let Some(b) = m.last() { bk.at(ticker, b.m, Fill::Close); bk.exit(i, b.c, "session close"); }
}

/// Two-leg rules (crate::spread); they return no single-instrument trades.
pub fn is_spread(id: &str) -> bool { id == "kftsm_yield_curve" || id == "kftsm_cap_fisher" }
pub fn positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> {
    if id == "kftsm_cap_fisher" {
        let get = |k: &str, d: f64| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d);
        return Some(cap_fisher(x, from, to, get("n", 4.).round().max(2.) as usize, get("level", 0.8).abs()));
    }
    let get = |k: &str, d: f64| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d);
    is_spread(id).then(|| yield_curve(x, from, to, get("n", 10.).round().max(2.) as usize, get("cross", 0.).round().max(0.) as usize, get("vol", 1.5), get("legs", 0.).round().clamp(0., 2.) as usize))
}
/// p.470: long 1 T-bond / short 1 10-year note while the n-day average of the difference rises, the reverse while it falls.
fn yield_curve(x: &Ctx, from: usize, to: usize, n: usize, cross: usize, vol: f64, legs: usize) -> Result<Vec<crate::options::Pos>, String> {
    use crate::spread::{self, Leg};
    let m = crate::futures::ctx_market(x).filter(|m| m.sym == "&ZB").ok_or("not_testable: this spread runs only in the T-bond (Norgate &ZB) context, with the 10-year note (&ZN) as the second leg")?;
    let miss = || "needs_data: a note leg (&ZN or &ZF) or an unadjusted series is not loaded".to_string();
    let market = |s: &str| crate::futures::MARKETS.iter().find(|m| m.sym == s).ok_or_else(|| format!("needs_data: the {s} contract is not defined"));
    let leg = |s: &str| if s == "&ZB" { Ok((&x.c[..], x.series("RAW.Close").ok_or_else(miss)?)) }
        else { Ok::<_, String>((x.series(&format!("{s}.Close")).ok_or_else(miss)?, x.series(&format!("{s}.RAW.Close")).ok_or_else(miss)?)) };
    let (long, short, long_name, short_name) = [("&ZB", "&ZN", "T-bond", "10-year note"), ("&ZB", "&ZF", "T-bond", "5-year note"), ("&ZN", "&ZF", "10-year note", "5-year note")][legs];
    let (m, zn) = if legs == 0 { (m, market("&ZN")?) } else { (market(long)?, market(short)?) };
    let ((a, a_raw), (b, b_raw)) = (leg(long)?, leg(short)?);
    let j = spread::joint(&[a, a_raw, b, b_raw]);
    let mk = |e: usize, xi: usize, dir: f64, open: bool| {
        let date = &x.r[e].date;
        let (Some(ua), Some(ub)) = (crate::futures::usd_per_point(m, date), crate::futures::usd_per_point(zn, date)) else { return Err(format!("needs_data: no contract multiplier on {date}")) };
        let legs = [Leg { qty: 1., px: a, base: a_raw, mult: ua }, Leg { qty: -1., px: b, base: b_raw, mult: ub }];
        let side = if dir > 0. { format!("turned up: long 1 {long_name}, short 1 {short_name}") } else { format!("turned down: short 1 {long_name}, long 1 {short_name}") };
        let end = if open { "still open at the last bar (marked at its close)".to_string() } else { format!("reversed at the {} close", x.r[xi].date) };
        let what = if cross == 0 { format!("{n}-day average of the spread") } else { format!("spread against its {cross}-day average") };
        let reason = format!("{what} {side} at the {date} close ({long} {:.2}, {short} {:.2} unadjusted); {end}", a_raw[e], b_raw[e]);
        spread::position(&legs, dir, e, xi, reason, open).ok_or_else(|| format!("calculation_unavailable: no positive gross exposure on {date}"))
    };
    let (mut out, mut pos, mut last) = (Vec::new(), None::<(usize, f64)>, None);
    let s = |k: usize| a[j[k]] - b[j[k]];
    for k in (if cross == 0 { n } else { cross })..j.len() {
        let i = j[k];
        if i > to { break; }
        last = Some(i);
        if cross > 0 {
            let avg = (k + 1 - cross..=k).map(s).sum::<f64>() / cross as f64;
            let d = s(k) - avg;
            if i < from || d.abs() < 1e-9 { continue; }
            let dir = d.signum();
            if pos.is_some_and(|p| p.1 == dir) { continue; }
            if let Some((e, old)) = pos.take() { out.push(mk(e, i, old, false)?); }
            // close-only spread: the day's true range is its absolute change
            let tr = |t: usize| (s(t) - s(t - 1)).abs();
            if vol <= 0. || tr(k) > vol * (k + 1 - cross..=k).map(tr).sum::<f64>() / cross as f64 { pos = Some((i, dir)); }
            continue;
        }
        // change of the n-day average = (s[k] - s[k-n]) / n; an unchanged average keeps the position
        let d = (a[i] - b[i]) - (a[j[k - n]] - b[j[k - n]]);
        if i < from || d.abs() < 1e-9 { continue; }
        let dir = d.signum();
        if pos.is_some_and(|p| p.1 == dir) { continue; }
        if let Some((e, old)) = pos { out.push(mk(e, i, old, false)?); }
        pos = Some((i, dir));
    }
    if let (Some((e, dir)), Some(xi)) = (pos, last) { out.push(mk(e, xi, dir, true)?); }
    Ok(out)
}

/// p.470: short SPY / long IWM while the Fisher Transform of the weekly ratio has been above `level`, until it is back at zero; mirrored below.
fn cap_fisher(x: &Ctx, from: usize, to: usize, n: usize, level: f64) -> Result<Vec<crate::options::Pos>, String> {
    use crate::spread::{self, Leg};
    if x.r.first().map_or(true, |r| r.ticker != "SPY") { return Err("not_testable: this spread runs only in the SPY context, with IWM as the small-cap leg".into()); }
    let iwm = x.series(crate::books::hljei::IWM).ok_or("needs_data: the IWM prices are not loaded")?;
    let spy = &x.c[..];
    let j: Vec<usize> = spread::joint(&[spy, iwm]).into_iter().filter(|&i| i <= to).collect();
    let week = |i: usize| (crate::books::cbpst::day_number(&x.r[i].date) + 3).div_euclid(7);
    let weeks: Vec<usize> = (0..j.len()).filter(|&k| match j.get(k + 1) {
        Some(&next) => week(next) != week(j[k]),
        None => crate::books::cbpst::weekday(&x.r[j[k]].date) == 5,
    }).map(|k| j[k]).collect();
    let ratio: Vec<f64> = weeks.iter().map(|&i| spy[i] / iwm[i]).collect();
    let mk = |e: usize, xi: usize, dir: f64, open: bool| {
        let legs = [Leg { qty: -1. / spy[e], px: spy, base: spy, mult: 1. }, Leg { qty: 1. / iwm[e], px: iwm, base: iwm, mult: 1. }];
        let side = if dir > 0. { "high: short SPY, long IWM" } else { "low: long SPY, short IWM" };
        let end = if open { "still open at the last bar".to_string() } else { format!("closed at zero at the {} close", x.r[xi].date) };
        spread::position(&legs, dir, e, xi, format!("Fisher of the weekly ratio {side} at the {} close; {end}", x.r[e].date), open)
    };
    let (mut out, mut pos, mut v, mut fish) = (Vec::new(), None::<(usize, f64)>, 0.0f64, 0.0f64);
    for k in n - 1..weeks.len() {
        let w = &ratio[k + 1 - n..=k];
        let (lo, hi) = w.iter().fold((f64::MAX, f64::MIN), |(a, b), &r| (a.min(r), b.max(r)));
        if hi > lo { v = ((ratio[k] - lo) / (hi - lo) - 0.5 + 0.5 * v).clamp(-0.999, 0.999); }
        fish = 0.5 * ((1. + v) / (1. - v)).ln() + 0.5 * fish;
        let i = weeks[k];
        if i < from { continue; }
        if let Some((e, d)) = pos {
            if d * fish <= 0. { out.extend(mk(e, i, d, false)); pos = None; }
        }
        // a few weeks of warm-up before the recursion is trusted
        if pos.is_none() && k >= n + 8 && fish.abs() > level && i < to { pos = Some((i, fish.signum())); }
    }
    if let (Some((e, d)), Some(&last)) = (pos, j.last()) { out.extend(mk(e, last, d, true)); }
    Ok(out)
}

#[cfg(test)]
mod tests {
    #[test] fn orb_day_sells_the_test_and_buys_the_new_break() {
        let bar = |m: u16, o: f64, h: f64, l: f64, c: f64| crate::intraday::Bar1 { m, o, h, l, c };
        let day = [bar(0, 10., 11., 9., 10.), bar(20, 10., 12., 10., 12.), bar(120, 12., 12.5, 11., 11.5), bar(200, 11.5, 13., 11.5, 13.), bar(300, 13., 14., 13., 14.)];
        let mut bk = crate::intraday_ep::Book::default();
        super::orb_session(&mut bk, "SPY", 0, 0, &day, 15, 120, false);
        let t: Vec<(f64, f64, f64)> = bk.out.iter().map(|t| (t.dir, t.legs[0].px, t.exit_px)).collect();
        assert_eq!(t, vec![(1., 11., 11.5), (1., 12.5, 14.)]);
    }
    #[test] fn nifty_day_cards_read_the_futures_never_the_cash_index() {
        let dir = std::env::temp_dir().join(format!("kftsmfut{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("T.FUT1.m1.csv");
        std::fs::write(&p, "Date,Time,Open,High,Low,Close,Volume,OI\n2020-01-02,09:15,200,201,199,201,5,1\n2020-01-02,09:20,201,202,200,202,5,1\n2020-01-02,09:35,202,203,201,203,5,1\n").unwrap();
        let r: Vec<crate::Row> = ["2020-01-01", "2020-01-02"].iter().map(|d| crate::Row { ticker: "NIFTY 50".into(), date: d.to_string(), open: 100., high: 101., low: 99., close: 100., volume: None }).collect();
        let mut x = crate::connors::Ctx::new(&r, &r, &[]);
        assert!(super::early_patterns(&x, 0, 1, 4, false).is_empty()); // no futures file: no trades
        x.fut = crate::intraday::Minutes::scan_fut(p.to_str().unwrap()).map(|m| &*Box::leak(Box::new(m)));
        let t = super::early_patterns(&x, 0, 1, 4, false);
        assert_eq!(t.iter().map(|t| (t.dir, t.legs[0].px)).collect::<Vec<_>>(), vec![(-1., 201.), (1., 202.)]);
    }
    #[test] fn seasonal_calendar_lookup() {
        assert!(super::T78.iter().all(|c| c.2.windows(2).all(|w| w[0].0 < w[1].0) && c.2.iter().all(|x| (1..=52).contains(&x.0) && x.1 <= 100)));
        assert_eq!(super::t78_side("&ZC", 1, 6, 0), super::t78_side("&ZC", 1, 6, 3)); // nearest after January = March
        assert_eq!(super::t78_side("&ZC", 12, 6, 0), super::t78_side("&ZC", 12, 6, 3)); // wraps the year
    }
    use super::*;
    #[test]
    fn early_entries_go_by_the_clock() {
        let bar = |s: u16| crate::intraday_ep::BarN { s, e: s + 5, o: s as f64, h: 0., l: 0., c: 0., a: 0, b: 1 };
        // 09:35-09:45 missing (halt): the minute-5 and minute-20 entries take the first bar from their time on
        let b = [bar(570), bar(585), bar(590), bar(595)];
        assert_eq!(super::early_entries(&b, 570, 4), Some((585., 590.)));
        assert_eq!(super::early_entries(&b[1..], 570, 4), None); // no print at the open
    }
    fn closes(c: &[f64]) -> Vec<crate::Row> {
        c.iter().enumerate().map(|(i, &p)| crate::Row { ticker: "T".into(), date: format!("d{i:03}"), open: p, high: p, low: p, close: p, volume: Some(1.) }).collect()
    }
    const WMT: [f64; 10] = [44.66, 47.28, 48.40, 49.48, 49.39, 49.50, 49.76, 51.60, 52.73, 51.50];
    #[test]
    fn pf_second_reversal_enters_after_the_pullback() {
        // literal 1-point boxes: buy signal on bar 1, column of Os on bar 2, back to Xs on bar 3
        let r = closes(&[100.5, 104.5, 100.5, 104.5, 104.5]); // 104 -> 101: a full 3-box column
        let x = Ctx::new(&r, &r, &[]);
        let first = |e: f64| run("kftsm_pf", &x, 0, 4, &Params::from([("mode".to_string(), 1.), ("box".to_string(), 1.), ("entry".to_string(), e)])).unwrap()[0].legs[0].i;
        assert_eq!((first(0.), first(2.)), (1, 3));
    }
    #[test]
    fn momentum_fade_shorts_the_upper_bound_and_covers_at_zero() {
        let mut c = vec![10.0; 30];
        for i in 0..30 { c[i] += (i % 2) as f64 * 0.1; }
        c.extend([14., 14., 14.]);
        let r = closes(&c);
        let x = Ctx::new(&r, &r, &[]);
        let p: Params = [("period", 1.), ("length", 20.), ("exit", 1.)].iter().map(|(k, v)| (k.to_string(), *v)).collect();
        let t = run("kftsm_momentum_fade", &x, 0, r.len() - 1, &p).unwrap();
        assert!(t.len() == 1 && t[0].dir == -1. && t[0].exit_i == 31);
    }
    /// Table 6.1 (pdf p.186): b = .70703, a = 45.5413, n = 10.
    #[test]
    fn read2_batch3() {
        let row = |date: &str, o: f64, h: f64, l: f64, c: f64| Row { ticker: "T".into(), date: date.into(), open: o, high: h, low: l, close: c, volume: None };
        // Fri 1, Fri 8 (up week), Mon 11 gaps up -> short, covered at the close; Tue 12 is a bearish reversal day.
        let r = vec![row("2024-03-01", 10., 11., 9., 10.), row("2024-03-08", 11., 13., 10., 12.), row("2024-03-11", 13., 14., 11., 13.), row("2024-03-12", 13., 15., 11., 12.), row("2024-03-13", 12., 13., 11., 12.5)];
        let x = Ctx::new(&r, &r, &[]);
        let t = |id: &str| run(id, &x, 0, 4, &Params::new()).unwrap().iter().map(|z| (z.dir as i8, z.legs[0].i, z.legs[0].px, z.exit_i, z.exit_px)).collect::<Vec<_>>();
        assert_eq!(t("kftsm_monday_fade"), vec![(-1, 2, 13., 2, 13.)]);
        assert_eq!(t("kftsm_reversal_day_buy"), vec![(1, 3, 12., 4, 12.5)]);
        // 3-day slow, 2-day fast: the fast average turns down on bar 4 while the close stays above the slow one
        let r: Vec<Row> = [10., 11., 12., 15., 14., 14.6, 9.].iter().enumerate().map(|(j, &c)| row(&format!("2024-04-0{}", j + 1), c, c, c, c)).collect();
        let y = Ctx::new(&r, &r, &[]);
        let t = run("kftsm_counter_2ma", &y, 0, 6, &Params::from([("slow".to_string(), 3.), ("fast".to_string(), 2.)])).unwrap();
        assert_eq!(t.first().map(|z| (z.dir as i8, z.legs[0].i, z.exit_i)), Some((1, 5, 6)));
        // p.367 options on the same bars: entry a day later (close 9 is below the slow average: dropped); no long-average exit
        let opt = |k: &str| run("kftsm_counter_2ma", &y, 0, 6, &Params::from([("slow".to_string(), 3.), ("fast".to_string(), 2.), (k.to_string(), 1.)])).unwrap().iter().map(|z| (z.legs[0].i, z.exit_i, z.open)).collect::<Vec<_>>();
        assert_eq!(opt("lag"), vec![]);
        assert_eq!(opt("exit"), vec![(5, 6, true)]);
        // raw DRF: .5, then 1 (open on the low, close on the high): short at the next open
        let r = vec![row("2024-03-01", 10., 11., 9., 10.), row("2024-03-04", 10., 12., 10., 12.), row("2024-03-05", 12., 13., 11., 12.), row("2024-03-06", 12., 13., 11., 12.)];
        let x = Ctx::new(&r, &r, &[]);
        let t = run("kftsm_drf_ad", &x, 0, 3, &Params::from([("alpha".to_string(), 1.)])).unwrap();
        assert_eq!(t.iter().map(|z| (z.dir as i8, z.legs[0].i)).collect::<Vec<_>>(), vec![(-1, 2)]);
    }
    #[test]
    fn regression_forecast_table_6_1() {
        assert!((lr_slope(&WMT, 10, 9) - 0.70703).abs() < 5e-6);
        let (f, rt) = lr_forecast(&WMT, 10, 9);
        assert!((f - (45.5413 + 0.70703 * 11.)).abs() < 1e-4);
        assert!((rt - 0.848).abs() < 5e-4);
    }
    /// Bar 10 closes above forecast + 2 Rt (long), bar 11 sits under the forecast but inside the band (B holds, A turns),
    /// bar 12 closes under the lower level (B reverses).
    #[test]
    fn regression_forecast_band_hold_and_reversal() {
        let mut c = WMT.to_vec();
        c.extend([56., 54., 40., 40.]);
        let r = closes(&c);
        let x = crate::connors::Ctx::new(&r, &r, &[]);
        let t = |band: f64| run("kftsm_lr_forecast", &x, 0, 13, &Params::from([("period".to_string(), 10.), ("band".to_string(), band)])).unwrap();
        let b = t(2.);
        assert_eq!(b.iter().map(|z| (z.dir as i8, z.legs[0].i, z.open)).collect::<Vec<_>>(), vec![(1, 10, false), (-1, 12, true)]);
        assert_eq!(t(0.)[0].exit_i, 11);
    }
    /// A ramp, then a flat line: the slope stays positive but R2 drops under 0.13 and the card goes flat.
    #[test]
    fn regression_r2_goes_flat() {
        let c: Vec<f64> = (0..80).map(|i| 100. + i.min(29) as f64).collect();
        let r = closes(&c);
        let x = crate::connors::Ctx::new(&r, &r, &[]);
        let t = run("kftsm_lr_r2", &x, 0, 79, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert!(t[0].dir > 0. && t[0].legs[0].i == 29 && !t[0].open && t[0].reason.starts_with("R2"));
    }
    /// R4 #1004: four lower closes buy the next open; five higher closes or the eighth bar close out at the next open.
    #[test]
    fn gustafson_entry_and_both_exits() {
        let r = closes(&[10., 9., 8., 7., 6., 7., 8., 9., 10., 11., 12., 11., 10., 9., 8., 8., 8., 8., 8., 8., 8., 8., 8., 8., 8., 8.]);
        let x = crate::connors::Ctx::new(&r, &r, &[]);
        let t = run("kftsm_gustafson", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.iter().map(|z| (z.legs[0].i, z.exit_i)).collect::<Vec<_>>(), vec![(5, 10), (15, 24)]);
    }
    /// A pivot bottom at bar 2 confirmed by a higher close buys on bar 3; the pivot top at bar 5 reverses on bar 6.
    #[test]
    fn pivot_reversal_both_sides() {
        let r = closes(&[10., 9., 8., 9., 10., 11., 10., 10.]);
        let x = crate::connors::Ctx::new(&r, &r, &[]);
        let t = run("kftsm_pivot_reverse", &x, 0, 7, &Params::new()).unwrap();
        assert_eq!(t.iter().map(|z| (z.dir as i8, z.legs[0].i)).collect::<Vec<_>>(), vec![(1, 3), (-1, 6)]);
    }
    /// Weekly reports: commercials at their high one week ago and small traders at their low buy; the mirror sells.
    #[test]
    fn cot_timing_lags_the_commercials() {
        let r = closes(&[10.; 60]);
        let mut r = r;
        for (i, z) in r.iter_mut().enumerate() { z.date = format!("2001-{:02}-{:02}", 1 + i / 20, [1, 2, 3, 4, 5, 8, 9, 10, 11, 12, 15, 16, 17, 18, 19, 22, 23, 24, 25, 26][i % 20]); }
        let mut x = crate::connors::Ctx::new(&r, &r, &[]);
        let weeks = |v: &[f64]| -> Vec<f64> { (0..60).map(|i| v[(i / 5).min(v.len() - 1)]).collect() };
        for (k, v) in [("CommLong", weeks(&[0., 0., 10., 0., 0., 0.])), ("CommShort", vec![0.; 60]),
                       ("NonReptLong", weeks(&[10., 10., 10., 0., 10., 10.])), ("NonReptShort", vec![0.; 60])] {
            x.extra.insert(format!("COT_020601.{k}"), v);
        }
        let t = run("kftsm_cot_timing", &x, 0, 59, &Params::from([("lb".to_string(), 3.)])).unwrap();
        assert!(t.first().is_some_and(|z| z.dir > 0. && z.legs[0].i == 20));
    }
    /// Rule 2 enters on a close above both averages and leaves below either; rule 3 enters when the faster average turns with the slower.
    #[test]
    fn two_trendline_rules() {
        let r = closes(&[10., 11., 12., 13., 14., 12., 13., 15., 16.]);
        let x = crate::connors::Ctx::new(&r, &r, &[]);
        let p = Params::from([("fast".to_string(), 2.), ("slow".to_string(), 3.)]);
        let t = run("kftsm_two_trend", &x, 0, 8, &p).unwrap();
        assert!(t.first().is_some_and(|z| z.dir > 0. && z.legs[0].i == 7));
        let t = run("kftsm_two_ma_price", &x, 0, 8, &p).unwrap();
        assert_eq!(t.iter().map(|z| (z.dir as i8, z.legs[0].i, z.exit_i)).collect::<Vec<_>>(), vec![(-1, 5, 6), (1, 7, 8)]);
    }

    #[test]
    fn weekday_reversal_exits_on_the_first_profitable_close_else_the_next() {
        // Fri 100, Mon 101, Tue 102 (short), Wed 103 (loss), Thu 101
        let days = ["2023-12-29", "2024-01-01", "2024-01-02", "2024-01-03", "2024-01-04"];
        let r: Vec<crate::Row> = days.iter().zip([100., 101., 102., 103., 101.]).map(|(d, p)| crate::Row { ticker: "T".into(), date: (*d).into(), open: p, high: p, low: p, close: p, volume: None }).collect();
        let x = crate::connors::Ctx::new(&r, &r, &[]);
        let t = run("kftsm_weekday_reversal", &x, 0, 4, &Params::new()).unwrap();
        assert!(t.len() == 1 && t[0].dir < 0. && t[0].exit_i == 4 && !t[0].open);
        assert!(run("kftsm_weekday_reversal", &x, 0, 3, &Params::new()).unwrap()[0].open);
    }
    #[test]
    fn pct_band_printed_lower_band_is_an_option() {
        // close 97.92 after nineteen 100s: under MA / 1.02 = 97.937, above MA - 2% = 97.898 (p.267)
        let r: Vec<crate::Row> = (0..21).map(|i| { let p = if i < 19 { 100. } else { 97.92 }; crate::Row { ticker: "T".into(), date: format!("d{i:02}"), open: p, high: p, low: p, close: p, volume: Some(1.) } }).collect();
        let x = crate::connors::Ctx::new(&r, &r, &[]);
        let t = |lower: f64| run("kftsm_ma_pct_band", &x, 19, 19 + 1, &Params::from([("lower".to_string(), lower)])).unwrap();
        assert!(t(1.).first().is_some_and(|z| z.dir < 0.));
        assert!(t(0.).iter().all(|z| z.legs[0].i != 19));
    }
    /// Lane I2 (R4 #376): hand-run dump of kftsm_4_9_18 on the Indian index files for the pandas reference
    /// (I2_CSV=<idx_data.csv> I2_OUT=<file.csv> cargo test --release i2_kftsm_dump -- --ignored).
    #[test]
    #[ignore]
    fn i2_kftsm_dump() {
        use std::io::Write;
        let (csv, out) = (std::env::var("I2_CSV").unwrap(), std::env::var("I2_OUT").unwrap());
        let data = crate::load_csv(&csv).unwrap();
        let mut f = std::io::BufWriter::new(std::fs::File::create(out).unwrap());
        writeln!(f, "id,ticker,dir,entry_date,entry_px,exit_date,exit_px").unwrap();
        for t in ["NIFTY 50", "NIFTYBANK", "NIFTYMIDCAP100"] {
            let Some(rows) = data.get(t) else { continue };
            let x = Ctx::new(rows, &[], &[]);
            for id in ["kftsm_4_9_18", "kftsm_hh_cross"] {
                for z in run(id, &x, 0, rows.len() - 1, &Params::new()).unwrap() {
                    writeln!(f, "{id},{t},{},{},{},{},{}", z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px).unwrap();
                }
            }
        }
    }
    /// R4 #256 (K64): IWM closes 2003-02-19..03-27. The oscillator of the 26th equals the trend (16-day average of
    /// SMA3 - SMA10) of the 27th exactly (0.2198333...), so "fast[t-1] > trend[t]" is false and no pullback is armed.
    #[test]
    fn raschke_iwm_2003_03_27_exact_tie() {
        let c = [35.925, 35.85, 36.16, 35.605, 35.93, 35.75, 35.945, 36.005, 35.895, 35.43, 35.5, 35.21, 35.225, 34.62, 34.375, 34.45, 35.38,
                 35.425, 36.245, 36.72, 36.63, 36.87, 37.385, 36.585, 36.975, 36.52, 36.765];
        let (fk, tr, _) = super::raschke_exact(&c, 3, 10, 16).unwrap();
        assert!(tr[23].is_none() && tr[24].is_some());
        assert_eq!(fk[25], tr[26]);
        assert!(!(fk[25] > tr[26]));
    }
    use crate::Row;
    fn rows(n: usize) -> Vec<Row> {
        (0..n).map(|i| Row { ticker: "T".into(), date: format!("{}", days_to(i as i64 + 10957)), open: 100., high: 101., low: 99., close: 100., volume: None }).collect()
    }
    fn days_to(z: i64) -> String {
        let z = z + 719468;
        let era = z.div_euclid(146097);
        let doe = z - era * 146097;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        format!("{:04}-{:02}-{:02}", yoe + era * 400 + if m <= 2 { 1 } else { 0 }, m, d)
    }
    #[test]
    fn dates_and_moon_reference() {
        assert_eq!(days("2000-01-01"), 10957);
        assert_eq!(days_to(10957), "2000-01-01");
        assert_eq!(weekday("2024-01-05"), 4); // Friday
        // k = 0: new moon of 6 January 2000 (book p.526)
        let (y, m, d) = jde_to_date(moon_jde(0.));
        assert_eq!((y, m, d.floor() as i64), (2000, 1, 6));
    }
    #[test]
    fn nofri_fades_two_closes_inside_the_range() {
        let mut r = rows(30);
        // top 110 (bar 1) then two lower closes, bottom 90 (bar 3) then two higher closes, then two lower closes
        for (i, hi, lo, cl) in [(1, 110., 99., 108.), (2, 106., 99., 104.), (3, 105., 90., 95.), (4, 101., 94., 99.), (5, 104., 98., 102.), (6, 103., 99., 101.), (7, 102., 98., 99.), (8, 104., 99., 103.)] {
            (r[i].open, r[i].high, r[i].low, r[i].close) = (cl, hi, lo, cl);
        }
        let x = Ctx::new(&r, &r, &[]);
        let t = run("kftsm_nofri", &x, 0, 9, &Params::new()).unwrap();
        let got: Vec<_> = t.iter().map(|t| (t.dir, t.legs[0].i, t.legs[0].px, t.exit_i, t.exit_px)).collect();
        assert_eq!(got[..2], [(-1., 5, 102., 6, 101.), (1., 7, 99., 8, 103.)]);
    }
    #[test]
    fn directional_parabolic_never_trades_against_dm() {
        let mut r = rows(200);
        for (i, b) in r.iter_mut().enumerate() {
            let v = 100. + 10. * ((i as f64) / 9.).sin();
            (b.open, b.high, b.low, b.close) = (v, v + 1., v - 1., v);
        }
        let x = Ctx::new(&r, &r, &[]);
        let (pdi, ndi) = crate::books::lbi12::dm_local(&x, 0, 199, 14);
        let t = run("kftsm_directional_parabolic", &x, 0, 199, &Params::new()).unwrap();
        assert!(!t.is_empty());
        assert!(t.iter().all(|t| { let i = t.legs[0].i - 1; (pdi[i] > ndi[i]) == (t.dir > 0.) }));
    }
    #[test]
    fn regression_channel_shorts_the_top_of_a_falling_channel() {
        let mut r = rows(40);
        for (i, b) in r.iter_mut().enumerate() {
            let v = if i < 5 { 100. + i as f64 } else { 104. - (i - 4) as f64 + if i % 4 == 0 { 1.5 } else { 0. } };
            (b.open, b.high, b.low, b.close) = (v, v + 0.1, v - 1.2, v);
        }
        let x = Ctx::new(&r, &r, &[]);
        let t = run("kftsm_regression_channel", &x, 0, 39, &Params::new()).unwrap();
        assert!(t.iter().any(|t| t.dir < 0.), "no short in a falling channel");
        assert!(t.iter().all(|t| t.dir < 0. || t.legs[0].i < 8));
    }
    #[test]
    fn percentage_wheat_buys_the_rise_from_a_double_bottom() {
        let mut r = rows(16);
        for (b, v) in r.iter_mut().zip([103., 102., 101., 100., 101., 102., 104., 105., 104., 103., 101., 100.5, 101., 102., 103.5, 104.]) {
            (b.open, b.high, b.low, b.close) = (v, v, v, v);
        }
        let x = Ctx::new(&r, &r, &[]);
        let t = crate::books::wdgig::run("wdgig_db_rise", &x, 0, 15, &Params::new()).unwrap();
        assert_eq!((t.len(), t[0].dir, t[0].legs[0].i), (1, 1., 14));
        // 6.5 % on the first day after the low: a swing, bought only on day 3 at that open
        for b in r[12..].iter_mut() { (b.open, b.high, b.low, b.close) = (107., 107., 107., 107.); }
        let x = Ctx::new(&r, &r, &[]);
        let t = crate::books::wdgig::run("wdgig_db_rise", &x, 0, 15, &Params::new()).unwrap();
        assert_eq!((t.len(), t[0].legs[0].i, t[0].legs[0].px), (1, 14, 107.));
    }
    #[test]
    fn outside_day_follows_arnold_rules() {
        let mut r = rows(30);
        r[10].high = 103.; r[10].low = 97.; r[10].close = 102.; // outside day, close above prior high 101
        r[13].close = 104.;
        let x = Ctx::new(&r, &r, &[]);
        let ts = run("kftsm_outside_day", &x, 2, 29, &Params::new()).unwrap();
        assert_eq!(ts[0].legs[0].i, 10); assert_eq!(ts[0].legs[0].px, 102.);
        assert_eq!(ts[0].exit_i, 13); assert_eq!(ts[0].exit_px, 104.); // close 3 days after entry
        let mut r2 = r.clone(); r2[12].low = 96.; r2[12].open = 98.;
        let x2 = Ctx::new(&r2, &r2, &[]);
        let ts = run("kftsm_outside_day", &x2, 2, 29, &Params::new()).unwrap();
        assert_eq!((ts[0].exit_i, ts[0].exit_px), (12, 97.)); // stop at the outside day's low
    }
    #[test]
    fn key_reversal_day_shorts_the_close_and_covers_next_day() {
        let mut r = rows(4); // unit fixture, no market data
        for (i, (oo, hh, ll, cc)) in [(100., 101., 99., 100.), (100., 103., 99., 102.), (102., 104., 100., 101.), (99., 100., 97., 98.)].into_iter().enumerate() {
            r[i].open = oo; r[i].high = hh; r[i].low = ll; r[i].close = cc;
        }
        let x = Ctx::new(&r, &r, &[]);
        let t = |p: Params| run("kftsm_keyrev_day", &x, 0, 3, &p).unwrap().iter().map(|t| (t.dir, t.legs[0].i, t.legs[0].px, t.exit_i, t.exit_px)).collect::<Vec<_>>();
        assert_eq!(t(Params::new()), vec![(-1., 2, 101., 3, 99.)]);
        assert_eq!(t(Params::from([("exit".to_string(), 1.)])), vec![(-1., 2, 101., 3, 98.)]);
        r[3].high = 105.; // above the reversal day's high (104): covered there
        let x = Ctx::new(&r, &r, &[]);
        let t = run("kftsm_keyrev_day", &x, 0, 3, &Params::from([("exit".to_string(), 1.), ("stop".to_string(), 1.)])).unwrap();
        assert_eq!((t[0].exit_i, t[0].exit_px), (3, 104.));
    }
    #[test]
    fn ma_direction_and_ndb_windows() {
        let mut r = rows(60);
        for (i, row) in r.iter_mut().enumerate() { let v = 100. + if i < 30 { i as f64 } else { 60. - i as f64 }; row.close = v; row.open = v; row.high = v + 1.; row.low = v - 1.; }
        let x = Ctx::new(&r, &r, &[]);
        let ts = run("kftsm_ma", &x, 5, 59, &Params::from([("period".into(), 5.)])).unwrap();
        assert_eq!(ts[0].dir, 1.); assert_eq!(ts[0].legs[0].i, 5);
        assert!(ts.iter().all(|t| t.exit_px >= x.l[t.exit_i] && t.exit_px <= x.h[t.exit_i]));
        assert_eq!(ts[1].dir, -1.);
    }
    #[test]
    fn hochheimer_locked_bar_cross_is_not_filled_later_as_an_above_average_state() {
        let mut r = rows(9);
        let closes = [100., 100., 90., 80., 100., 100., 50., 50., 50.];
        for (row, &close) in r.iter_mut().zip(&closes) {
            row.open=close; row.close=close; row.high=close+1.; row.low=close-1.;
        }
        r[4].high=100.; r[4].low=100.; // upward cross is not executable
        let x = Ctx::new(&r, &r, &[]);
        let ts=run("kftsm_hh_ma", &x, 3, 8, &Params::from([("period".into(), 2.)])).unwrap();
        assert_eq!(ts.len(), 1);
        assert_eq!(ts[0].legs[0].i, 6); assert_eq!(ts[0].dir, -1.);
        assert!(ts[0].open);
    }
    #[test]
    fn hochheimer_two_average_cross_waits_after_a_locked_signal() {
        let mut r=rows(10);
        let closes=[100.,100.,90.,80.,100.,100.,100.,50.,50.,50.];
        for (row,&close) in r.iter_mut().zip(&closes) {
            row.open=close; row.close=close; row.high=close+1.; row.low=close-1.;
        }
        r[5].high=100.; r[5].low=100.;
        let x=Ctx::new(&r,&r,&[]);
        let p=Params::from([("fast".into(),2.),("slow".into(),3.)]);
        let ts=run("kftsm_hh_cross",&x,4,9,&p).unwrap();
        assert_eq!(ts.len(),1);
        assert_eq!(ts[0].legs[0].i,7); assert_eq!(ts[0].dir,-1.);
    }
    #[test]
    fn invalid_parameters_are_rejected_before_window_allocation() {
        let r=rows(60); let x=Ctx::new(&r,&r,&[]);
        for value in [f64::NAN, f64::INFINITY, -1., 0., 2.5, 1_000_000.] {
            let p=Params::from([("period".into(),value)]);
            assert!(validate("kftsm_ma",&p).is_some());
            assert!(run("kftsm_ma",&x,0,59,&p).is_none());
        }
        assert!(validate("kftsm_ma",&Params::from([("unknown".into(),1.)])).is_some());
        assert!(validate("kftsm_hh_cross",&Params::from([("fast".into(),25.),("slow".into(),17.)])).is_some());
        assert!(validate("kftsm_ma",&Params::from([("filter".into(),0.15)])).is_none());
    }
    #[test]
    fn vidya_requires_history_and_does_not_substitute_price_for_zero_variance() {
        let mut r=rows(85);
        for (i,row) in r.iter_mut().enumerate() {
            let v=if i<25 {100.+i as f64} else {125.};
            row.open=v;row.close=v;row.high=v+1.;row.low=v-1.;
        }
        let x=Ctx::new(&r,&r,&[]);
        let v=vidya(&x.c,10,50);
        assert!(v[..49].iter().all(|n|n.is_nan()));
        assert_eq!(v[49],x.c[49]);
        assert_eq!(v[84],v[83]);
        assert!(run("kftsm_vidya",&x,0,48,&Params::new()).unwrap().is_empty());
        assert!(run("kftsm_vidya",&x,49,84,&Params::new()).unwrap().is_empty());
        assert!(validate("kftsm_vidya",&Params::from([("period".into(),20.),("per2".into(),20.)])).is_some());
    }
    #[test]
    fn adaptive_filter_is_strict_and_uses_only_prior_changes() {
        let r=rows(33);let x=Ctx::new(&r,&r,&[]);
        let mut trend=vec![100.;33];
        for i in 1..30 {trend[i]=trend[i-1]+if i%2==0 {1.} else {-1.};}
        trend[30]=trend[29]+1.;trend[31]=trend[30];trend[32]=trend[31];
        // Previous twenty changes are exactly ten +1 and ten -1, population SD1.
        assert!(adaptive_driver(&x,30,32,&trend,10,1.,0.,0.).is_empty());
        assert!(adaptive_driver(&x,30,32,&trend,10,0.,1.,0.).is_empty());
        trend[30]=trend[29]+1.000001;trend[31]=trend[30];trend[32]=trend[31];
        let ts=adaptive_driver(&x,30,32,&trend,10,1.,0.,0.);
        assert_eq!(ts.len(),1);assert_eq!(ts[0].legs[0].i,30);assert!(ts[0].open);
    }
    #[test]
    fn outside_day_close_entry_precedes_next_day_stop_and_gaps_use_observed_open() {
        let mut r=rows(8);
        r[2].open=100.;r[2].high=110.;r[2].low=90.;r[2].close=109.;
        // The entry day's low90 is earlier than its close order; no same-bar stop.
        r[3].open=110.;r[3].high=112.;r[3].low=90.;r[3].close=111.; // equality is not penetration
        r[4].open=85.;r[4].high=89.;r[4].low=84.;r[4].close=86.;
        let x=Ctx::new(&r,&r,&[]);let ts=run("kftsm_outside_day",&x,1,7,&Params::new()).unwrap();
        assert_eq!(ts.len(),1);assert_eq!(ts[0].legs[0].i,2);assert_eq!(ts[0].exit_i,4);
        assert_eq!(ts[0].exit_px,85.);assert_eq!(ts[0].entry_kind,"close");
        // A fresh qualifying close on the final bar has no invented post-window trade.
        r[7].high=120.;r[7].low=80.;r[7].close=119.;
        let x=Ctx::new(&r,&r,&[]);let ts=run("kftsm_outside_day",&x,7,7,&Params::new()).unwrap();
        assert!(ts.is_empty());
    }
    #[test]
    fn percent_swing_both_extremes_uses_source_close_order_priority() {
        let mut r=rows(6);
        for (i,(hh,ll,cc)) in [(101.,99.,100.),(110.,100.,105.),(109.,95.,100.),(120.,90.,110.),(111.,100.,105.),(111.,100.,105.)].into_iter().enumerate() {
            r[i].open=cc;r[i].high=hh;r[i].low=ll;r[i].close=cc;
        }
        let x=Ctx::new(&r,&r,&[]);let ts=run("kftsm_swing",&x,3,5,&Params::new()).unwrap();
        // Both established levels are crossed on bar3. The source long IF comes
        // before the short ELSE, and both are close orders, not ordered stop fills.
        assert_eq!(ts[0].dir,1.);assert_eq!(ts[0].legs[0].i,3);assert_eq!(ts[0].legs[0].px,110.);
    }
    #[test]
    fn percent_swing_active_rule_enters_next_open_on_the_new_swing() {
        let mut r=rows(6);
        for (i,(oo,hh,ll,cc)) in [(100.,100.,100.,100.),(101.,103.,100.5,102.),(102.5,104.,102.,103.),(103.,102.,100.,100.5),(100.5,101.,99.,99.),(99.,99.,98.,98.)].into_iter().enumerate() {
            r[i].open=oo;r[i].high=hh;r[i].low=ll;r[i].close=cc;
        }
        let x=Ctx::new(&r,&r,&[]);let ts=run("kftsm_swing",&x,0,5,&Params::from([("active".to_string(),1.)])).unwrap();
        assert_eq!((ts[0].dir,ts[0].legs[0].i,ts[0].legs[0].px,ts[0].exit_i,ts[0].exit_px),(1.,2,102.5,4,100.5));
        assert_eq!((ts[1].dir,ts[1].legs[0].px,ts[1].open),(-1.,100.5,true));
    }
    #[test]
    fn outside_day_final_opposite_close_liquidates_without_new_entry() {
        let mut r=rows(4);
        for (i,(oo,hh,ll,cc)) in [(100.,101.,99.,100.),(101.,105.,98.,104.),(104.,106.,100.,105.),(104.,107.,99.,99.5)].into_iter().enumerate() {
            r[i].open=oo;r[i].high=hh;r[i].low=ll;r[i].close=cc;
        }
        let x=Ctx::new(&r,&r,&[]);
        let ts=run("kftsm_outside_day",&x,0,3,&Params::new()).unwrap();
        assert_eq!(ts.len(),1);assert_eq!(ts[0].dir,1.);
        assert_eq!(ts[0].legs[0].i,1);assert_eq!(ts[0].exit_i,3);
        assert_eq!(ts[0].exit_px,99.5);assert!(!ts[0].open);
        assert_eq!(ts[0].reason,"opposite outside day");
    }
    #[test]
    fn abx_final_close_signal_is_unfilled_but_prior_signal_fills_final_open() {
        let mut r=rows(24);
        r[23].open=120.;r[23].high=121.;r[23].low=119.;r[23].close=120.;
        let x=Ctx::new(&r,&r,&[]);let p=Params::from([("period".into(),5.)]);
        assert!(run("kftsm_fc_bb_abx",&x,0,23,&p).unwrap().is_empty());
        // At nsd1 the outlier crosses; default nsd2 on five bars can equal the
        // band's upper edge, so use a valid explicitly requested parameter.
        let p=Params::from([("period".into(),5.),("nsd".into(),1.)]);
        assert!(run("kftsm_fc_bb_abx",&x,0,23,&p).unwrap().is_empty());
        r.push(Row{ticker:"T".into(),date:days_to(10981),open:123.,high:125.,low:122.,close:124.,volume:None});
        let x=Ctx::new(&r,&r,&[]);let ts=run("kftsm_fc_bb_abx",&x,0,24,&p).unwrap();
        assert_eq!(ts.len(),1);assert_eq!(ts[0].legs[0].i,24);assert_eq!(ts[0].legs[0].px,123.);
        assert!(ts[0].open);assert_eq!(ts[0].exit_px,124.);assert_eq!(ts[0].entry_kind,"open");
    }
    #[test]
    fn r1_trix_and_moving_channel() {
        let r = super::super::sctraub::tests::bars(900);
        let x = Ctx::new(&r, &r, &[]);
        let tx = run("kftsm_trix", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(tx.len() > 5 && tx.windows(2).all(|w| w[1].legs[0].i == w[0].exit_i && w[1].dir == -w[0].dir) && tx.last().unwrap().open);
        assert!(validate("kftsm_trix", &Params::from([("period".into(), 20.)])).is_some()); // the book says under 20
        let mc = run("kftsm_moving_channel", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(mc.len() > 5 && mc.iter().all(|t| t.entry_kind == "stop" || t.entry_kind == "close"));
        assert!(mc.windows(2).all(|w| w[1].dir == -w[0].dir && w[1].legs[0].i == w[0].exit_i));
        assert!(crate::books::ADMISSIONS.iter().all(|a| !a.label.contains('"')));
        for id in ["kftsm_trix", "kftsm_moving_channel"] { assert!((ADMISSION_R1.reviewed)(&catalogue().into_iter().find(|d| d.id == id).unwrap()), "{id}"); }
    }
    #[test]
    fn moving_channel_fills_at_the_band_or_the_open() {
        let mut r = rows(40);
        for i in 0..40 { r[i].open = 100.; r[i].high = 101.; r[i].low = 99.; r[i].close = 100.; }
        // flat bars: M constant, M(t)-M(t-1) = 0, R = 2: U = 102, L = 98 (w = 1); bar 30 gaps up through U, bar 35 trades through L
        r[30].open = 104.; r[30].high = 105.; r[30].low = 103.; r[30].close = 104.;
        let x = Ctx::new(&r, &r, &[]);
        let t = run("kftsm_moving_channel", &x, 0, 39, &Params::from([("n".into(), 10.)])).unwrap();
        assert_eq!(t[0].dir, 1.); assert_eq!(t[0].legs[0].i, 30); assert_eq!(t[0].legs[0].px, 104.); // the open is beyond the band
    }
    #[test]
    fn first_cross_rejects_inverted_oscillator_lengths() {
        assert!(validate("kftsm_raschke_first_cross",&Params::from([("osc1".into(),10.),("osc2".into(),5.)])).is_some());
    }
    #[test]
    fn adaptive_rsi_waits_for_actual_wilder_history_and_handles_flat_prices() {
        let prices:Vec<f64>=(0..32).map(|i|100.+i as f64).collect();
        let trend=adapt_rsi(&prices,10,false);
        assert!(trend[..10].iter().all(|v|*v==100.));
        assert_eq!(trend[10],110.); // ten actual rising changes => RSI100, sc1
        assert_eq!(trend[31],131.);
        let r=rows(50);let x=Ctx::new(&r,&r,&[]);
        assert!(run("kftsm_adapt_rsi",&x,0,49,&Params::new()).unwrap().is_empty());
    }
    /// R4 #937: disc formula |RSI/100 - .5|*2 by default, printed p.608 sc = RSI/100 (close while currentbar <= period) as option.
    #[test]
    fn adapt_rsi_printed_option() {
        let c = [10., 11., 12., 11.];
        // period 2: RSI is 100 at index 2 and 50 at index 3 (Wilder: gain .5, loss .5)
        assert_eq!(adapt_rsi(&c, 2, false), vec![10., 10., 12., 12.]);
        assert_eq!(adapt_rsi(&c, 2, true), vec![10., 11., 12., 11.5]);
    }
    /// hand-run dump for the pandas reference: KW_IDX=<idx_data.csv> KW_OUT=<file> cargo test --release kftsm_weekly_dump -- --ignored
    #[test]
    #[ignore]
    fn kftsm_weekly_dump() {
        use std::io::Write;
        let data = crate::load_csv(&std::env::var("KW_IDX").unwrap()).unwrap();
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("KW_OUT").unwrap()).unwrap());
        writeln!(f, "ticker,weeks,dir,entry_date,entry_px,exit_date,exit_px,open").unwrap();
        for (tk, rows) in data.iter() {
            let x = Ctx::new(rows, &[], &[]);
            for w in [4., 2., 13.] {
                let mut pr = Params::new(); pr.insert("weeks".into(), w);
                for z in run("kftsm_weekly_channel", &x, 0, rows.len() - 1, &pr).unwrap() {
                    writeln!(f, "{tk},{w},{},{},{},{},{},{}", z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.open).unwrap();
                }
            }
        }
    }
    #[test]
    fn cap_fisher_sells_the_large_caps_when_the_ratio_peaks() {
        // one row a week (Fridays from 5 Jan 2001); ratio flat, then a run up, then down
        let c: Vec<f64> = (0..30).map(|i| if i < 14 { 100. + (i % 2) as f64 } else if i < 19 { 101. + 3. * (i - 13) as f64 } else { 116. - 3. * (i - 18) as f64 }).collect();
        let r: Vec<crate::Row> = c.iter().enumerate().map(|(i, &v)| {
            let (m, d) = [(1, 5), (1, 12), (1, 19), (1, 26), (2, 2), (2, 9), (2, 16), (2, 23), (3, 2), (3, 9), (3, 16), (3, 23), (3, 30), (4, 6), (4, 13), (4, 20), (4, 27), (5, 4), (5, 11), (5, 18), (5, 25), (6, 1), (6, 8), (6, 15), (6, 22), (6, 29), (7, 6), (7, 13), (7, 20), (7, 27)][i];
            crate::Row { ticker: "SPY".into(), date: format!("2001-{m:02}-{d:02}"), open: v, high: v, low: v, close: v, volume: None }
        }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert(crate::books::hljei::IWM.into(), vec![50.; 30]);
        let pos = positions("kftsm_cap_fisher", &x, 0, 29, &Params::new()).unwrap().unwrap();
        assert!(pos.iter().any(|p| p.dir > 0. && p.entry_i >= 14 && p.entry_i < 19 && !p.open));
    }
    #[test]
    fn yield_curve_reverses_when_the_spread_average_turns() {
        let zb = [100., 101., 102., 103., 102., 101., 100., 99.];
        let r: Vec<crate::Row> = zb.iter().enumerate().map(|(i, &v)| crate::Row { ticker: "US T-Bond (Norgate &ZB)".into(), date: format!("2001-01-{:02}", i + 2), open: v, high: v, low: v, close: v, volume: None }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert("RAW.Close".into(), zb.to_vec());
        x.extra.insert("&ZN.Close".into(), vec![90.; 8]);
        x.extra.insert("&ZN.RAW.Close".into(), vec![90.; 8]);
        let pos = positions("kftsm_yield_curve", &x, 0, 7, &Params::from([("n".to_string(), 2.)])).unwrap().unwrap();
        // 2-day average: up from bar 2, unchanged on bar 4 (keeps), down from bar 5
        assert_eq!(pos.iter().map(|p| (p.entry_i, p.exit_i, p.dir, p.open)).collect::<Vec<_>>(), vec![(2, 5, 1., false), (5, 7, -1., true)]);
        assert!((pos[0].pnl.last().unwrap() - (101. - 102.) * 1000.).abs() < 1e-9);
    }
    #[test]
    fn yield_curve_close_cross_needs_volatility_to_enter_but_not_to_exit() {
        let zb = [100., 100.1, 100.2, 101.5, 101.6, 101.5];
        let r: Vec<crate::Row> = zb.iter().enumerate().map(|(i, &v)| crate::Row { ticker: "US T-Bond (Norgate &ZB)".into(), date: format!("2001-01-{:02}", i + 2), open: v, high: v, low: v, close: v, volume: None }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert("RAW.Close".into(), zb.to_vec());
        x.extra.insert("&ZN.Close".into(), vec![90.; 6]);
        x.extra.insert("&ZN.RAW.Close".into(), vec![90.; 6]);
        let pos = positions("kftsm_yield_curve", &x, 0, 5, &Params::from([("cross".to_string(), 3.)])).unwrap().unwrap();
        // bar 3 jumps (1.3 > 1.5 x 0.5): long; bar 5 closes below its average: out, but the move is too small to reverse
        assert_eq!(pos.iter().map(|p| (p.entry_i, p.exit_i, p.dir, p.open)).collect::<Vec<_>>(), vec![(3, 5, 1., false)]);
    }
    #[test]
    fn hurst_phase_matches_the_reference_on_a_sine() {
        // expected values: authors/hurst-1228/ref.py
        let rows: Vec<crate::Row> = (0..600).map(|i| {
            let v = 100. + 10. * (2. * std::f64::consts::PI * i as f64 / 80.).sin() + 0.02 * i as f64;
            crate::Row { ticker: "X".into(), date: format!("{}-{:02}-{:02}", 2000 + i / 336, 1 + i % 336 / 28, 1 + i % 28), open: v, high: v + 0.5, low: v - 0.5, close: v, volume: None }
        }).collect();
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run("kftsm_hurst_phase", &x, 0, 599, &Params::new()).unwrap();
        assert_eq!((t.len(), t.iter().filter(|t| t.reason == "price objective").count()), (15, 12));
        assert_eq!((t[2].legs[0].i, t[2].exit_i), (111, 134));
        assert!((t[2].exit_px - 93.45108168401693).abs() < 1e-9);
    }
    #[test]
    fn r4_1218_options_change_only_what_they_say() {
        let mut r = rows(120);
        for (i, b) in r.iter_mut().enumerate() {
            let v = 100. + 8. * ((i as f64) / 7.).sin();
            (b.open, b.high, b.low, b.close, b.volume) = (v, v + 1., v - 1., v, Some(1.));
        }
        let x = Ctx::new(&r, &r, &[]);
        let go = |id: &str, kv: &[(&str, f64)]| run(id, &x, 0, 119, &kv.iter().map(|(k, v)| (k.to_string(), *v)).collect()).unwrap();
        let plain = go("kftsm_lrs", &[("period", 3.)]);
        let rev = go("kftsm_lrs", &[("period", 3.), ("reverse", 1.)]);
        assert!(!plain.is_empty() && plain.iter().zip(&rev).all(|(a, b)| a.dir == -b.dir));
        assert!(go("kftsm_ma", &[("volume", 1.)]).is_empty(), "flat volume confirms no turn");
        // the smooth swings never run 1 % against a fresh turn; a one-day drop does
        let mut s = rows(120);
        for (i, b) in s.iter_mut().enumerate() {
            let v = 100. + 8. * ((i as f64) / 7.).sin() - if i % 9 == 0 { 4. } else { 0. };
            (b.open, b.high, b.low, b.close) = (v, v + 1., v - 1., v);
        }
        let stopped = run("kftsm_exp", &Ctx::new(&s, &s, &[]), 0, 119, &Params::from([("stop_pct".to_string(), 1.)])).unwrap();
        assert!(stopped.iter().any(|t| t.reason == "fixed stop"));
    }
    #[test]
    fn pivot_channel_enters_on_the_stop() {
        let r = closes(&[10., 12., 11., 11.5, 13.]);
        let x = crate::connors::Ctx::new(&r, &r, &[]);
        let t = run("kftsm_pivot_reverse", &x, 0, 4, &Params::from([("channel".to_string(), 1.)])).unwrap();
        assert!(t.len() == 1 && t[0].dir > 0. && t[0].entry_kind == "stop", "{t:?}");
    }
}

// Instrument admission: lane R1-1116 (R4 #297/#339): Hutson triple smoothing and the Kaufman moving channel, each with 4 labelled unstated details.
pub const ADMISSION_R1: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && matches!(def.id, "kftsm_trix" | "kftsm_moving_channel"),
    label: "Kaufman describes both rules on futures and stocks without naming a market; daily bars of indices, ETFs and stocks, US and India, are a declared application. Adapted: 5 unstated details each (honest count, R4 #400/#408), labelled on the card.",
    basis: "New Trading Systems and Methods 4th ed. p.273 (triple smoothing), p.135 (moving channel); R4 #297/#339; independent check authors/relax-339/R1/w/r1_ref.py",

};
