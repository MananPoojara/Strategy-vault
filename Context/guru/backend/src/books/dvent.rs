//! Kevin J. Davey, "Entry and Exit Confessions of a Champion Trader" (2015?), Entry #1, the printed TradeStation code. Book id `dvent`.
//! Source: research share "toaz.info-daveyentry-and-exit-confessions..." (text via booktext.py, D000891); Entry #1 is the always-in close-versus-close
//! reversal "I have used this entry in the metals sector": with openloss = 1000 per contract, if the close is below the previous close and the position is
//! flat or its open loss exceeds openloss, sell short next bar at market; if the close is above the previous close under the same condition, buy next bar.
//! Run on the Norgate gold and silver continuous contracts (futures::CARDS).
use crate::books::lg3k::tr;
use crate::connors::{claim as c, sma, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "dvent";
pub const ID: &str = "dvent_entry1";

const X: &str = "X|The position is closed only by the opposite entry (stop and reverse)";
struct Card { id: &'static str, n: u32, name: &'static str, rules: &'static [&'static str], note: &'static str }
#[rustfmt::skip]
const CARDS: &[Card] = &[
    Card { id: "dvent_entry2", n: 2, name: "Entry #2: Friday 25-bar highest or lowest close", rules: &["E|On Friday: close = highest close of 25 bars buys next bar at market; lowest close sells short (pdf 24)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.24; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: energy (named). No result is printed per entry, so nothing is compared. No costs, one contract." },
    Card { id: "dvent_entry3", n: 3, name: "Entry #3: Fade the 5/10 average cross", rules: &["E|The 5 average crossing below the 10 with the close under the 5 buys next bar at market; crossing above with the close over it sells short (pdf 27)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.27; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: stock-index futures (named). No result is printed per entry, so nothing is compared. No costs, one contract." },
    Card { id: "dvent_entry4", n: 4, name: "Entry #4: 10-bar breakout stops when ADX is under 20", rules: &["E|If ADX(15) < 20: buy next bar at highest(high,10) stop, sell short at lowest(low,10) stop (pdf 30)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.30; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: metals (named). No result is printed per entry, so nothing is compared. Two stop orders reached on one day (R4 #240): GC 1.3, SI 0.8, HG 0.3, PL 0.6 percent. No costs, one contract." },
    Card { id: "dvent_entry5", n: 5, name: "Entry #5: Close plus or minus one average true range stops", rules: &["E|Buy next bar at close + 1 x AvgTrueRange(15) stop; sell short at close - 1 x AvgTrueRange(15) stop (pdf 33)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.33; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: grain (named). No result is printed per entry, so nothing is compared. Two stop orders reached on one day (R4 #240): ZC 1.2, ZW 0.9, ZS 0.9 percent. No costs, one contract." },
    Card { id: "dvent_entry6", n: 6, name: "Entry #6: Close beyond the quartiles with ADX 20 to 30", rules: &["E|ADX(14) between 20 and 30: close above the 75th percentile of 25 closes buys next bar at market, below the 25th sells short (pdf 36)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.36; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: no market is named: S&P, T-bond, gold, crude, Euro FX and corn are a declared choice. Percentile is read as linear interpolation between ranked closes. No result is printed per entry, so nothing is compared. No costs, one contract." },
    Card { id: "dvent_entry9", n: 9, name: "Entry #9: Wednesday buy stop, Thursday sell stop", rules: &["E|On Wednesday buy next bar at the previous day high stop; on Thursday sell short at the previous day low stop (pdf 46)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.46; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: metals (named). Printed with a 9:35 time condition on minute bars; page 45 allows daily bars without it. Run on gold, the text example. No result is printed per entry, so nothing is compared. Two stop orders reached on one day (R4 #240): 0 percent. No costs, one contract." },
    Card { id: "dvent_entry10", n: 10, name: "Entry #10: Wednesday and Thursday stops with a 10-bar momentum filter", rules: &["E|On Wednesday with close > close 10 bars ago buy next bar at the previous day high stop; on Thursday with close < it sell short at the previous day low stop (pdf 49)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.49; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: no market is named: S&P, T-bond, gold, crude, Euro FX and corn are a declared choice. Daily bars without the printed 9:35 time condition (page 45). No result is printed per entry, so nothing is compared. Two stop orders reached on one day (R4 #240): 0 percent. No costs, one contract." },
    Card { id: "dvent_entry11", n: 11, name: "Entry #11: Buy and sell stops at the previous day, weekday filtered", rules: &["E|Every day but Wednesday buy next bar at the previous day high stop; every day but Thursday sell short at the previous day low stop (pdf 52)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.52; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: no market is named: S&P, T-bond, gold, crude, Euro FX and corn are a declared choice. No result is printed per entry, so nothing is compared. Two stop orders reached on one day (R4 #240): SP 8.4, ZB 7.6, GC 6.4, 6E 8.4, ZC 6.6 percent: over 5, held. No costs, one contract." },
    Card { id: "dvent_entry12", n: 12, name: "Entry #12: RSI and 5-bar average", rules: &["E|RSI(5) < 80 with close above its 5 average buys next bar at market; RSI(5) > 20 with close below it sells short (pdf 55)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.55; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: stocks (named), also run on ETFs and indices. No result is printed per entry, so nothing is compared. No costs, one contract." },
    Card { id: "dvent_entry13", n: 13, name: "Entry #13: 10/20 average cross with a close near the extreme", rules: &["E|The 10 average crossing above the 20 with close < low + 3 buys next bar at market; crossing below with close > high - 3 sells short (pdf 58)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.58; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: softs and grain (named). The 3 is in price units of each contract quote, so it means something different in every market. No result is printed per entry, so nothing is compared. No costs, one contract." },
    Card { id: "dvent_entry14", n: 14, name: "Entry #14: Tuesday to Thursday 15-bar extreme with low dollar range", rules: &["E|Tuesday to Thursday: 15-bar highest high and highest close with ATR(14) x point value < US$2,500 buys next bar at market, mirrored short (pdf 61)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.61; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: currencies and metals (named). Point value = the contract US$ per point on the signal date. No result is printed per entry, so nothing is compared. No costs, one contract." },
    Card { id: "dvent_entry15", n: 15, name: "Entry #15: Friday and Monday 15-bar extreme with low dollar range", rules: &["E|Friday or Monday: 15-bar highest high and highest close with ATR(14) x point value < US$2,500 buys next bar at market, mirrored short (pdf 65)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.65; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: currencies and metals (named). Point value = the contract US$ per point on the signal date. No result is printed per entry, so nothing is compared. No costs, one contract." },
    Card { id: "dvent_entry16", n: 16, name: "Entry #16: 15-bar extreme fade with a wait after each exit", rules: &["E|Allowed 5 bars after an exit if the last closed trade won, 20 if it lost, or before any closed trade: lowest close of 15 buys next bar at market, highest sells short (pdf 69)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.69; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: no market is named: S&P, T-bond, gold, crude, Euro FX and corn are a declared choice. No result is printed per entry, so nothing is compared. No costs, one contract." },
    Card { id: "dvent_entry17", n: 17, name: "Entry #17: Four-bar fade pattern", rules: &["E|low[3] > high > low[1], low > low[2], low[1] > low[2]: sell short next bar at open; high[3] < low < high[1], high < high[2], high[1] < high[2]: buy (pdf 72)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.72; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: stocks (named), also run on ETFs and indices. No result is printed per entry, so nothing is compared. No costs, one contract." },
    Card { id: "dvent_entry18", n: 18, name: "Entry #18: Fade the close within the two-bar range", rules: &["E|Close in the upper half of the two-bar range sells short next bar at market; lower half buys (pdf 75)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.75; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: stock-index futures (named). The printed time filter (not between 16:00 and 23:00) has no effect on daily bars. No result is printed per entry, so nothing is compared. No costs, one contract." },
    Card { id: "dvent_entry19", n: 19, name: "Entry #19: Stop beyond the bar of a 10/40 exponential cross", rules: &["E|When the 10 exponential average crosses above the 40 buy next bar at this high stop; below, sell short at this low stop (pdf 79)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.79; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: metals (named). Exponential averages are seeded with the first close. No result is printed per entry, so nothing is compared. Two stop orders reached on one day (R4 #240): 0 percent. No costs, one contract." },
    Card { id: "dvent_entry23", n: 23, name: "Entry #23: Slow stochastic cross (8, 23, 22)", rules: &["E|Slow %K crossing over slow %D buys next bar at market; crossing under sells short (pdf 93)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.93; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: no market is named: S&P, T-bond, gold, crude, Euro FX and corn are a declared choice. Smoothing type 1 is read as: %K = 23-bar sum of close minus low over the 23-bar sum of the range; %D = 22-bar average of %K. No result is printed per entry, so nothing is compared. No costs, one contract." },
    Card { id: "dvent_entry24", n: 24, name: "Entry #24: Money flow 14 crossing 20 and 80", rules: &["E|Money flow crossing above 20 buys next bar at market; crossing below 80 sells short (pdf 96)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.96; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: no market is named: S&P, T-bond, gold, crude, Euro FX and corn are a declared choice. Needs volume. No result is printed per entry, so nothing is compared. No costs, one contract." },
    Card { id: "dvent_entry25", n: 25, name: "Entry #25: Bollinger band re-entry with 10-bar momentum", rules: &["E|Close crossing over the lower band (20, 2) with close > close 10 bars ago buys next bar at market; crossing under the upper band with close < it sells short (pdf 99)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.99; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: no market is named: S&P, T-bond, gold, crude, Euro FX and corn are a declared choice. Population standard deviation. No result is printed per entry, so nothing is compared. No costs, one contract." },
    Card { id: "dvent_entry26", n: 26, name: "Entry #26: Keltner channel re-entry with 10-bar momentum", rules: &["E|Close crossing over the lower channel (average 20 minus 2 ATR 20) with close > close 10 bars ago buys next bar at market; mirrored short (pdf 102)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.102; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: no market is named: S&P, T-bond, gold, crude, Euro FX and corn are a declared choice. No result is printed per entry, so nothing is compared. No costs, one contract." },
    Card { id: "dvent_entry27", n: 27, name: "Entry #27: ADX, RSI and two momentum look-backs", rules: &["E|ADX(14) > 25: RSI(14) < 50, close < close[20] and > close[10] buys next bar at market; mirrored short (pdf 108)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.108; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: currencies and metals (named). The plain-English text says ADX below 25 takes no trade, as coded. No result is printed per entry, so nothing is compared. No costs, one contract." },
    Card { id: "dvent_entry28", n: 28, name: "Entry #28: 20-bar momentum when ADX is over 20", rules: &["E|ADX(14) > 20: close > close[20] buys next bar at market, close < close[20] sells short (pdf 111)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.111; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: no market is named: S&P, T-bond, gold, crude, Euro FX and corn are a declared choice. No result is printed per entry, so nothing is compared. No costs, one contract." },
    Card { id: "dvent_entry29", n: 29, name: "Entry #29: Open and close gap sequence", rules: &["E|open[1] > high, open > close[1] > low[1] > close: buy next bar at market; mirrored short (pdf 115)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.115; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: energy (named). No result is printed per entry, so nothing is compared. No costs, one contract." },
    Card { id: "dvent_entry30", n: 30, name: "Entry #30: Four-bar fade with a confirming close", rules: &["E|low[3] > high > low[1] > low[2] and close > close[1] buys next bar at market; mirrored short (pdf 119)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.119; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: no market is named: S&P, T-bond, gold, crude, Euro FX and corn are a declared choice. No result is printed per entry, so nothing is compared. No costs, one contract." },
    Card { id: "dvent_entry31", n: 31, name: "Entry #31: Three-close continuation", rules: &["E|close[1] > close[3], close > close[2] > close[1]: buy next bar at market; mirrored short (pdf 122)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.122; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: metals (named). The book says the opposite works in energy but prints no rule for it. No result is printed per entry, so nothing is compared. No costs, one contract." },
    Card { id: "dvent_entry32", n: 32, name: "Entry #32: Outside bar two back, close beyond it", rules: &["E|high[2] > high[1], low[2] < low[1] and close > high[2] buys next bar at market; close < low[2] sells short (pdf 125)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.125; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: energy (named). No result is printed per entry, so nothing is compared. No costs, one contract." },
    Card { id: "dvent_entry33", n: 33, name: "Entry #33: Five-close ordering pattern", rules: &["E|close[1] < close[2] < close[5] < close[3] < close[4]: buy next bar at market; the reverse order sells short (pdf 129)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.129; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: interest rates (named). The book runs it on non-daily bars: DAILY bars here are a declared adaptation. No result is printed per entry, so nothing is compared. No costs, one contract." },
    Card { id: "dvent_entry34", n: 34, name: "Entry #34: Counter-momentum stop at two average ranges", rules: &["E|Close > close[10]: sell short next bar at close - 2 x average true range(3) stop; close < close[10]: buy at close + 2 x it stop (pdf 132)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.132; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: softs and grain (named). No result is printed per entry, so nothing is compared. Two stop orders reached on one day (R4 #240): 0 percent. No costs, one contract." },
    Card { id: "dvent_entry35", n: 35, name: "Entry #35: Averaged CCI extreme", rules: &["E|9-bar average of CCI(14) at or above 100 sells short next bar at open; at or below -100 buys (pdf 135)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.135; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: currencies (named). No result is printed per entry, so nothing is compared. No costs, one contract." },
    Card { id: "dvent_entry36", n: 36, name: "Entry #36: Tail-bar count", rules: &["E|Over 10 bars count up bars with a long lower tail and a higher high against down bars with a long upper tail and a lower low: the larger count, if over 5, sets the side at the next open (pdf 139)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.139; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: no market is named: S&P, T-bond, gold, crude, Euro FX and corn are a declared choice. No result is printed per entry, so nothing is compared. No costs, one contract." },
    Card { id: "dvent_entry37", n: 37, name: "Entry #37: Breakout close with three rising closes", rules: &["E|Close above the previous 10-bar highest high, above close[1] and close[3], with close[1] > close[2]: buy next bar at market; mirrored short (pdf 142)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.142; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: currencies and metals (named). No result is printed per entry, so nothing is compared. No costs, one contract." },
    Card { id: "dvent_entry38", n: 38, name: "Entry #38: Awesome Oscillator divergence with a tail bar", rules: &["E|Oscillator falling with a higher high closing low in the bar sells short next bar at market; oscillator rising with a lower low closing high buys (pdf 146)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.146; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: no market is named: S&P, T-bond, gold, crude, Euro FX and corn are a declared choice. PRINTED aback(1), bback(1) compare a value with itself and never trade: bback is read as 0 (the current bar), which keeps aback and makes the signals the divergences the code comments name. No result is printed per entry, so nothing is compared. No costs, one contract." },
    Card { id: "dvent_entry39", n: 39, name: "Entry #39: Seasonal half-year extreme close", rules: &["E|January to June: 10-bar highest close in the lower half of the bar buys next bar at market; July to December: lowest close in the upper half sells short (pdf 150)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.150; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: grain (named). No result is printed per entry, so nothing is compared. No costs, one contract." },
    Card { id: "dvent_entry41", n: 41, name: "Entry #41: 25-bar extreme close after a narrowing range", rules: &["E|If the previous bar range is below the one before: highest close of 25 buys next bar at market, lowest sells short (pdf 157)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.157; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: no market is named: S&P, T-bond, gold, crude, Euro FX and corn are a declared choice. No result is printed per entry, so nothing is compared. No costs, one contract." },
    Card { id: "dvent_bonus1", n: 101, name: "Bonus entry #1: Ultimate Oscillator local extreme", rules: &["E|Ultimate Oscillator (7, 14, 28) at its 10-bar low buys next bar at market; at its 10-bar high sells short (pdf 196)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.196; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: no market is named: S&P, T-bond, gold, crude, Euro FX and corn are a declared choice. No result is printed per entry, so nothing is compared. No costs, one contract." },
    Card { id: "dvent_bonus2", n: 102, name: "Bonus entry #2: Friday long, Monday short with an equity brake", rules: &["E|Unless equity fell US$3,000 or more over 200 bars: buy at the Friday open, sell short at the Monday open (pdf 200)", X], note: "[Printed TradeStation code, Davey Entry and Exit Confessions, pdf p.200; R4 #1312] Daily bars. Exit = stop and reverse only: the opposite entry closes the trade (p.159); no stop or target is printed or added. Stop orders rest one bar. Market: no market is named: S&P, T-bond, gold, crude, Euro FX and corn are a declared choice. Equity = closed plus open profit of one contract in US$. No result is printed per entry, so nothing is compared. No costs, one contract." },
];
fn card(id: &str) -> Option<&'static Card> { CARDS.iter().find(|c| c.id == id) }

#[derive(Clone, Copy, PartialEq, Debug)]
enum Order { None, Market, Stop(f64) }
/// Closed-trade state entries #16 and bonus #2 read: (bars since the last exit, last closed profit) and the equity curve in US$.
struct Book<'a> { last: Option<(usize, f64)>, eq: &'a [f64] }

/// Indicator series a card needs, computed once.
struct Ind { a: Vec<f64>, b: Vec<f64> }
fn win(v: &[f64], i: usize, n: usize, high: bool) -> f64 {
    v[i + 1 - n..=i].iter().copied().fold(if high { f64::MIN } else { f64::MAX }, if high { f64::max } else { f64::min })
}
/// TradeStation XAverage: seeded with the first value.
fn xavg(v: &[f64], n: usize) -> Vec<f64> {
    let a = 2. / (n as f64 + 1.);
    let mut e = v.first().copied().unwrap_or(0.);
    v.iter().map(|x| { e += a * (x - e); e }).collect()
}
fn atr_s(x: &Ctx, n: usize) -> Vec<f64> { sma(&crate::connors::true_range(x.r), n) }

fn indicators(n: u32, x: &Ctx) -> Ind {
    let (h, l, c) = (&x.h, &x.l, &x.c);
    let len = c.len();
    let adx = |p| crate::connors::dmi(x.r, p).1;
    let (a, b) = match n {
        3 => (sma(c, 5), sma(c, 10)),
        4 => (adx(15), vec![]),
        5 => (atr_s(x, 15), vec![]),
        6 | 28 => (adx(14), vec![]),
        12 => (x.rsi_n(5).into_owned(), sma(c, 5)),
        13 => (sma(c, 10), sma(c, 20)),
        14 | 15 => (atr_s(x, 14), vec![]),
        19 => (xavg(c, 10), xavg(c, 40)),
        23 => {
            let num: Vec<f64> = (0..len).map(|i| if i < 7 { 0. } else { c[i] - win(l, i, 8, false) }).collect();
            let den: Vec<f64> = (0..len).map(|i| if i < 7 { 0. } else { win(h, i, 8, true) - win(l, i, 8, false) }).collect();
            let (sn, sd) = (sma(&num, 23), sma(&den, 23));
            let k: Vec<f64> = (0..len).map(|i| if i < 29 || !(sd[i] > 0.) { f64::NAN } else { 100. * sn[i] / sd[i] }).collect();
            let d = (0..len).map(|i| if i < 50 { f64::NAN } else { k[i - 21..=i].iter().sum::<f64>() / 22. }).collect();
            (k, d)
        }
        24 => (crate::books::atm03::mfi(x, 14), vec![]),
        25 => {
            let m = sma(c, 20);
            let sd: Vec<f64> = (0..len).map(|i| if i < 19 { f64::NAN } else { (c[i - 19..=i].iter().map(|v| (v - m[i]).powi(2)).sum::<f64>() / 20.).sqrt() }).collect();
            ((0..len).map(|i| m[i] - 2. * sd[i]).collect(), (0..len).map(|i| m[i] + 2. * sd[i]).collect())
        }
        26 => {
            let (m, r) = (sma(c, 20), atr_s(x, 20));
            ((0..len).map(|i| m[i] - 2. * r[i]).collect(), (0..len).map(|i| m[i] + 2. * r[i]).collect())
        }
        27 => (adx(14), x.rsi_n(14).into_owned()),
        34 => (atr_s(x, 3), vec![]),
        35 => {
            let cci = crate::books::atm03::cci_of(h, l, c, 14);
            ((0..len).map(|i| if i < 21 { f64::NAN } else { cci[i - 8..=i].iter().sum::<f64>() / 9. }).collect(), vec![])
        }
        38 => {
            let mid: Vec<f64> = (0..len).map(|i| (h[i] + l[i]) / 2.).collect();
            let (s, t) = (sma(&mid, 5), sma(&mid, 7));
            ((0..len).map(|i| s[i] - t[i]).collect(), vec![])
        }
        101 => {
            let tr = crate::connors::true_range(x.r);
            let bp: Vec<f64> = (0..len).map(|i| if i == 0 { 0. } else { c[i] - l[i].min(c[i - 1]) }).collect();
            let avg = |i: usize, p: usize| bp[i + 1 - p..=i].iter().sum::<f64>() / tr[i + 1 - p..=i].iter().sum::<f64>();
            ((0..len).map(|i| if i < 28 { f64::NAN } else { 100. * (4. * avg(i, 7) + 2. * avg(i, 14) + avg(i, 28)) / 7. }).collect(), vec![])
        }
        _ => (vec![], vec![]),
    };
    Ind { a, b }
}

/// The buy and sell-short orders the printed code sends at the close of bar i (i >= 60), for the next bar.
fn orders(n: u32, x: &Ctx, i: usize, k: &Ind, book: &Book) -> (Order, Order) {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let (a, b) = (&k.a, &k.b);
    let dow = || crate::books::cbpst::weekday(&x.r[i].date);
    let mkt = |buy: bool, sell: bool| (if buy { Order::Market } else { Order::None }, if sell { Order::Market } else { Order::None });
    let up = |f: &dyn Fn(usize) -> f64, g: &dyn Fn(usize) -> f64| f(i) > g(i) && f(i - 1) <= g(i - 1);
    let dn = |f: &dyn Fn(usize) -> f64, g: &dyn Fn(usize) -> f64| f(i) < g(i) && f(i - 1) >= g(i - 1);
    let fa = |j: usize| a[j];
    let fb = |j: usize| b[j];
    let fc = |j: usize| c[j];
    let hc = |p: usize| c[i] >= win(c, i, p, true);
    let lc = |p: usize| c[i] <= win(c, i, p, false);
    let stop = |buy: Option<f64>, sell: Option<f64>| (buy.map_or(Order::None, Order::Stop), sell.map_or(Order::None, Order::Stop));
    match n {
        2 => mkt(dow() == 5 && hc(25), dow() == 5 && lc(25)),
        3 => mkt(dn(&fa, &fb) && c[i] < a[i], up(&fa, &fb) && c[i] > a[i]),
        4 => if a[i] < 20. { stop(Some(win(h, i, 10, true)), Some(win(l, i, 10, false))) } else { mkt(false, false) },
        5 => if a[i].is_finite() { stop(Some(c[i] + a[i]), Some(c[i] - a[i])) } else { mkt(false, false) },
        6 => {
            let mut w = c[i - 24..=i].to_vec();
            w.sort_by(f64::total_cmp);
            let on = a[i] > 20. && a[i] < 30.;
            mkt(on && c[i] > w[18], on && c[i] < w[6])
        }
        9 => stop((dow() == 3).then(|| h[i - 1]), (dow() == 4).then(|| l[i - 1])),
        10 => stop((dow() == 3 && c[i] > c[i - 10]).then(|| h[i - 1]), (dow() == 4 && c[i] < c[i - 10]).then(|| l[i - 1])),
        11 => stop((dow() != 3).then(|| h[i - 1]), (dow() != 4).then(|| l[i - 1])),
        12 => mkt(a[i] < 80. && c[i] > b[i], a[i] > 20. && c[i] < b[i]),
        13 => mkt(up(&fa, &fb) && c[i] < l[i] + 3., dn(&fa, &fb) && c[i] > h[i] - 3.),
        14 | 15 => {
            let d = dow();
            let day = if n == 14 { (2..=4).contains(&d) } else { d == 5 || d == 1 };
            let cheap = crate::futures::usd_points(x, i, 2500.).is_some_and(|pts| a[i] < pts);
            mkt(day && cheap && h[i] >= win(h, i, 15, true) && hc(15), day && cheap && l[i] <= win(l, i, 15, false) && lc(15))
        }
        16 => {
            let on = book.last.is_none_or(|(ago, p)| if p > 0. { ago >= 5 } else { ago >= 20 });
            mkt(on && lc(15), on && hc(15))
        }
        17 => mkt(h[i - 3] < l[i] && l[i] < h[i - 1] && h[i] < h[i - 2] && h[i - 1] < h[i - 2], l[i - 3] > h[i] && h[i] > l[i - 1] && l[i] > l[i - 2] && l[i - 1] > l[i - 2]),
        18 => {
            let (lo, hi) = (l[i].min(l[i - 1]), h[i].max(h[i - 1]));
            let p = (c[i] - lo) / (hi - lo + 0.000001);
            mkt(p <= 0.5, p >= 0.5)
        }
        19 => stop((a[i] > b[i] && a[i - 1] < b[i - 1]).then(|| h[i]), (a[i] < b[i] && a[i - 1] > b[i - 1]).then(|| l[i])),
        23 => mkt(up(&fa, &fb), dn(&fa, &fb)),
        24 => mkt(up(&fa, &|_| 20.), dn(&fa, &|_| 80.)),
        25 | 26 => mkt(up(&fc, &fa) && c[i] > c[i - 10], dn(&fc, &fb) && c[i] < c[i - 10]),
        27 => mkt(a[i] > 25. && b[i] < 50. && c[i] < c[i - 20] && c[i] > c[i - 10], a[i] > 25. && b[i] > 50. && c[i] > c[i - 20] && c[i] < c[i - 10]),
        28 => mkt(a[i] > 20. && c[i] > c[i - 20], a[i] > 20. && c[i] < c[i - 20]),
        29 => mkt(o[i - 1] > h[i] && o[i] > c[i - 1] && c[i - 1] > l[i - 1] && l[i - 1] > c[i], o[i - 1] < l[i] && o[i] < c[i - 1] && c[i - 1] < h[i - 1] && h[i - 1] < c[i]),
        30 => mkt(l[i - 3] > h[i] && h[i] > l[i - 1] && l[i - 1] > l[i - 2] && c[i] > c[i - 1], h[i - 3] < l[i] && l[i] < h[i - 1] && h[i - 1] < h[i - 2] && c[i] < c[i - 1]),
        31 => mkt(c[i - 1] > c[i - 3] && c[i] > c[i - 2] && c[i - 2] > c[i - 1], c[i - 1] < c[i - 3] && c[i] < c[i - 2] && c[i - 2] < c[i - 1]),
        32 => {
            let outside = h[i - 2] > h[i - 1] && l[i - 2] < l[i - 1];
            mkt(outside && c[i] > h[i - 2], outside && c[i] < l[i - 2])
        }
        33 => mkt(c[i - 1] < c[i - 2] && c[i - 2] < c[i - 5] && c[i - 5] < c[i - 3] && c[i - 3] < c[i - 4], c[i - 1] > c[i - 2] && c[i - 2] > c[i - 5] && c[i - 5] > c[i - 3] && c[i - 3] > c[i - 4]),
        34 => stop((c[i] < c[i - 10]).then(|| c[i] + 2. * a[i]), (c[i] > c[i - 10]).then(|| c[i] - 2. * a[i])),
        35 => mkt(a[i] <= -100., a[i] >= 100.),
        36 => {
            let bull = (i - 9..=i).filter(|&j| c[j] > o[j] && o[j] - l[j] > c[j] - o[j] && h[j] > h[j - 1]).count();
            let bear = (i - 9..=i).filter(|&j| c[j] < o[j] && h[j] - o[j] > o[j] - c[j] && l[j] < l[j - 1]).count();
            mkt(bull > bear && bull > 5, bear > bull && bear > 5)
        }
        37 => mkt(c[i] > win(h, i - 1, 10, true) && c[i] > c[i - 1] && c[i] > c[i - 3] && c[i - 1] > c[i - 2], c[i] < win(l, i - 1, 10, false) && c[i] < c[i - 1] && c[i] < c[i - 3] && c[i - 1] < c[i - 2]),
        38 => {
            let pos = (c[i] - l[i]) / (h[i] - l[i] + 0.000001);
            mkt(a[i - 1] < a[i] && l[i] < l[i - 1] && pos > 0.5, a[i - 1] > a[i] && h[i] > h[i - 1] && pos < 0.5)
        }
        39 => {
            let first = x.r[i].date.get(5..7).is_some_and(|m| m <= "06");
            let pos = (c[i] - l[i]) / (h[i] - l[i]);
            mkt(first && hc(10) && pos < 0.5, !first && lc(10) && pos > 0.5)
        }
        41 => {
            let quiet = h[i - 1] - l[i - 1] < h[i - 2] - l[i - 2];
            mkt(quiet && hc(25), quiet && lc(25))
        }
        101 => mkt(a[i] <= win(a, i, 10, false), a[i] >= win(a, i, 10, true)),
        102 => {
            let was = i.checked_sub(200).map_or(0., |j| book.eq[j]);
            let on = book.eq[i] - was > -3000.;
            mkt(on && dow() == 4, on && dow() == 5)
        }
        _ => mkt(false, false),
    }
}

/// Stop-and-reverse runner. Orders live for one bar; two stops reached in one bar are taken in the engine's intrabar path order.
fn run_card(card: &Card, x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let ind = indicators(card.n, x);
    let mut out: Vec<Trade> = vec![];
    let mut pos: Option<(f64, usize, f64, &'static str)> = None;
    let mut eq = vec![0.; x.c.len()];
    let mut closed = 0.; // US$
    let mut last: Option<(usize, f64)> = None; // exit bar, profit of the last closed trade
    let usd = |i: usize| crate::futures::ctx_market(x).and_then(|m| crate::futures::usd_per_point(m, &x.r[i].date)).unwrap_or(0.);
    let trade = |d: f64, ei: usize, e: f64, kind: &'static str, xi: usize, xp: f64, sig: usize, open: bool| Trade { dir: d, legs: vec![Leg { i: ei, px: e, w: 1. }], exit_i: xi, exit_px: xp,
        reason: if open { "open" } else { "Reversed" }.into(), entry_kind: kind, signal_i: sig, open, exits: vec![] };
    for i in from.max(60)..to {
        if let Some((d, _, e, _)) = pos { eq[i] = closed + d * (x.c[i] - e) * usd(i); } else { eq[i] = closed; }
        let (buy, sell) = orders(card.n, x, i, &ind, &Book { last: last.map(|(xi, p)| (i - xi, p)), eq: &eq });
        let j = i + 1;
        // (side, price, kind, bar the order fired on)
        let fill = |side: f64, ord: Order| match ord {
            Order::Market => Some((side, x.o[j], "open", i)),
            Order::Stop(s) if side > 0. && x.h[j] >= s => Some((side, x.o[j].max(s), if x.o[j] >= s { "open" } else { "stop" }, j)),
            Order::Stop(s) if side < 0. && x.l[j] <= s => Some((side, x.o[j].min(s), if x.o[j] <= s { "open" } else { "stop" }, j)),
            _ => None,
        };
        let mut fills = [fill(1., buy), fill(-1., sell)];
        if buy == Order::Market && sell == Order::Market { continue; }
        // an order filled at the open comes first; between two intrabar stops, the path order
        if let [Some(a), Some(b)] = fills {
            let sell_first = if a.2 == "open" { false } else if b.2 == "open" { true } else { crate::books::lg3k::low_first(x.o[j], x.h[j], x.l[j]) };
            if sell_first { fills.swap(0, 1); }
        }
        for (side, px, kind, sig) in fills.into_iter().flatten() {
            if let Some((d, ei, e, k)) = pos {
                if d == side { continue; }
                out.push(trade(d, ei, e, k, j, px, sig, false));
                let profit = d * (px - e) * usd(j);
                closed += profit;
                last = Some((j, profit));
            }
            pos = Some((side, j, px, kind));
        }
    }
    if let Some((d, ei, e, k)) = pos { out.push(trade(d, ei, e, k, to, x.c[to], to, true)); }
    out
}

pub fn catalogue() -> Vec<StrategyDef> {
    let mut v = entry1();
    v.extend(CARDS.iter().map(|k| StrategyDef { id: k.id, name: k.name, group: "Entries", session: 0, dir: "Long/Short", status: if k.n == 11 { Status::NotTestable("Both-sides stop bars are over the 5 percent limit on every market that runs (S&P 8.4, T-bond 7.6, gold 6.4, Euro FX 8.4, corn 6.6 percent; crude refuses on negative adjusted prices) and daily bars cannot give their order (R4 #240, #1312).") } else { Status::Live },
        needs_volume: k.n == 24, needs_vix: false, needs_series: &[], book: BOOK, claim: c("", "", "", "", "futures"), rules: k.rules, notes: k.note }));
    v
}
fn entry1() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Entry #1: reverse on a close against the last close once the open loss passes the allowance", group: "Entries", session: 0, dir: "Long/Short",
        status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, claim: c("", "", "", "", "futures, metals"),
        rules: &[
            "E|\"Var: openloss(1000); if close<close[1] and (openpositionprofit<-openloss or marketposition=0) then sellshort next bar at market\" (Entry #1 code)",
            "E|\"if close>close[1] and (openpositionprofit<-openloss or marketposition=0) then buy next bar at market\" (Entry #1 code)",
            "X|The position is closed only by the opposite entry (stop and reverse); no other exit is printed for this entry"],
        notes: "Book: the printed TradeStation code (the concept text says to reverse as soon as a bar closes with a loss; the code, followed here, allows US$1,000 per contract) and the sentence \"I have used this entry in the metals sector\"; no results for this entry alone are printed, so nothing is compared. Declared choices (4): (1) openloss is US$1,000 per contract, taken at the contract's US$ per point on the signal date (futures::usd_points) and compared with the open profit at the signal close against the entry fill; (2) the metals sector is the Norgate gold (&GC) and silver (&SI) continuous contracts, back-adjusted daily bars; (3) next bar at market is the next open; (4) no costs and one contract. A same-direction signal while a loss exceeds the allowance changes nothing." }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { if id == ID { return Some(("dvent_entry1", "Entry #1 (Davey)", "Close-versus-close reversal with an open-loss gate")); }
    card(id).map(|k| (k.id, k.name, "stop and reverse"))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if card(id).is_some() { return Some(vec![]); }
    (id == ID).then(|| vec![ParamDef { key: "openloss", label: "Allowable open loss before reversing, US$ per contract", def: 1000., min: 500., max: 3000., step: 500. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if from > to || to >= x.c.len() { return None; }
    if let Some(k) = card(id) { return Some(run_card(k, x, from, to)); }
    if id != ID { return None; }
    let loss = p.get("openloss").copied().filter(|v| v.is_finite() && *v > 0.).unwrap_or(1000.);
    let mut out = vec![];
    let mut pos: Option<(f64, usize, f64)> = None; // dir, entry bar, entry px
    for i in from.max(1)..to {
        let want = if x.c[i] < x.c[i - 1] { -1. } else if x.c[i] > x.c[i - 1] { 1. } else { continue };
        let gate = match pos {
            None => true,
            Some((d, _, e)) => crate::futures::usd_points(x, i, loss).is_some_and(|pts| d * (x.c[i] - e) < -pts),
        };
        if !gate { continue; }
        if let Some((d, ei, e)) = pos {
            if d == want { continue; }
            out.push(tr(d, ei, e, i + 1, x.o[i + 1], "Reversed", "open", false));
        }
        pos = Some((want, i + 1, x.o[i + 1]));
    }
    if let Some((d, ei, e)) = pos { out.push(tr(d, ei, e, to, x.c[to], "open", "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn bar(d: &str, o: f64, c: f64) -> Row { Row { ticker: "Gold (Norgate &GC)".into(), date: d.into(), open: o, high: o.max(c), low: o.min(c), close: c, volume: None } }
    /// Flat: first down close sells short at the next open; a later up close does not reverse while the loss is below US$1,000 (10 points of gold at US$100);
    /// once the open loss passes it, the next up close reverses at the following open.
    /// Every card runs; stop-and-reverse trades never overlap, and an exit signal is never after the exit bar.
    #[test]
    fn every_card_reverses_without_overlap() {
        let mut r = super::super::sctraub::tests::bars(1500);
        for b in r.iter_mut() { b.ticker = "Gold (Norgate &GC)".into(); }
        let x = Ctx::new(&r, &r, &[]);
        assert_eq!(CARDS.len(), 36);
        for k in CARDS {
            let t = run(k.id, &x, 0, r.len() - 1, &Params::new()).unwrap();
            assert!(t.windows(2).all(|w| w[0].exit_i == w[1].legs[0].i && (w[0].dir != w[1].dir) && !w[0].open), "{}", k.id);
            assert!(t.iter().all(|t| t.signal_i <= t.exit_i && t.signal_i + 1 >= t.exit_i), "{}", k.id);
        }
    }
    #[test]
    fn reverses_only_when_flat_or_loss_exceeds_the_allowance() {
        let r = vec![bar("2000-01-03", 100., 100.), bar("2000-01-04", 100., 99.), bar("2000-01-05", 99., 100.), bar("2000-01-06", 100., 112.), bar("2000-01-07", 112., 113.), bar("2000-01-10", 113., 113.)];
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 2);
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (-1., 2, 99., 4, 112.));
        assert_eq!((t[1].dir, t[1].legs[0].i, t[1].legs[0].px, t[1].open), (1., 4, 112., true));
    }
}
