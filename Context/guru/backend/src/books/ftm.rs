//! Futures Magazine (futuresmag.com), issues Jan 2001 - Jul 2005. Book id `ftm`.
//! Source: research drive "Trading Knowledge II/@NewsLetters-Mags/Futures Magazine (2001-2005) (futuresmag.com)
//! (449 MB)_ON DVD37_/<yyyymm>.pdf"; copies in Book-to-rust/Books/Futures Magazine/. Only articles that state a
//! complete mechanical system (entry AND exit) are Live; everything else is NeedsData / NotTestable with the reason.
//! Page refs are "issue, PDF page (printed page)". Transcription, oracle and verification: library/ftm/.
//! Systems were tested in the magazine on futures or US stocks; here they run on the selected index (instrument swap
//! only). Dollar figures in claims are as printed (per futures contract). No costs are deducted in the engine.
use crate::connors::{rsi, sma, true_range, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use crate::plots;
use std::collections::BTreeMap;

pub const BOOK: &str = "ftm";
/// Admitted ids (authors/futuresmag/admission/SOURCE-CONTRACT.md).
pub const REVIEWED: &[&str] = &["ftm_km_co_open", "ftm_km_co_limit", "ftm_km_hh_open", "ftm_km_hh_limit", "ftm_rg_dip", "ftm_cvr9", "ftm_zg_weak2r", "ftm_kf_sd", "ftm_kf_sd_full", "ftm_mt_macd", "ftm_mt_macd_rsi", "ftm_mt_macd_stoch", "ftm_rg_feedback", "ftm_carr_macd", "ftm_carr_mom", "ftm_carr_rsi", "ftm_carr_roc", "ftm_carr_stoch" /* lanes K47/K49, decisions 217/219 */, "ftm_rg_oops" /* lane K54, decision #233 */];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

// ------------------------------------------------------------------ helpers

fn mk(dir: f64, i: usize, px: f64, sig: usize, kind: &'static str) -> Trade {
    Trade { dir, legs: vec![Leg { i, px, w: 1. }], exit_i: i, exit_px: px, reason: String::new(), entry_kind: kind, signal_i: sig, open: false, exits: vec![] }
}
fn fin(mut t: Trade, i: usize, px: f64, sig: usize, why: &str) -> Trade {
    t.exit_i = i; t.exit_px = px; t.signal_i = sig; t.reason = why.into(); t
}
fn mark_open(out: &mut Vec<Trade>, cur: Option<Trade>, x: &Ctx, to: usize) {
    if let Some(mut t) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
}
fn mean(v: &[f64]) -> f64 { v.iter().sum::<f64>() / v.len() as f64 }
fn hi(v: &[f64]) -> f64 { v.iter().copied().fold(f64::NEG_INFINITY, f64::max) }
fn lo(v: &[f64]) -> f64 { v.iter().copied().fold(f64::INFINITY, f64::min) }
/// Simple mean of the last n true ranges, including bar i (Katz & McCormick's ATR; TradeStation Average(TrueRange,n)).
fn atr_mean(x: &Ctx, n: usize) -> Vec<f64> {
    let tr = true_range(x.r);
    sma(&tr, n)
}
/// Population standard deviation of the last n closes including bar i (TradeStation StdDev).
fn stdev_pop(c: &[f64], n: usize) -> Vec<f64> {
    (0..c.len()).map(|i| if i + 1 < n { f64::NAN } else {
        let w = &c[i + 1 - n..=i]; let m = mean(w); (w.iter().map(|v| (v - m).powi(2)).sum::<f64>() / n as f64).sqrt()
    }).collect()
}
/// Days since 1970-01-01 for "YYYY-MM-DD".
pub(crate) fn days(d: &str) -> i64 {
    let (y, m, dd): (i64, i64, i64) = (d[0..4].parse().unwrap_or(1970), d[5..7].parse().unwrap_or(1), d[8..10].parse().unwrap_or(1));
    let y2 = if m <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400); let yoe = y2 - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + dd - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}
/// 0 = Monday .. 6 = Sunday
fn weekday(d: &str) -> i64 { (days(d) + 3).rem_euclid(7) }

// ------------------------------------------------------------------ catalogue

struct S { id: &'static str, name: &'static str, group: &'static str, dir: &'static str, status: Status, vix: bool,
           rules: &'static [&'static str], notes: &'static str, claim: Option<crate::connors::Claim> }

const G_KM: &str = "Feb 2001 · Katz & McCormick · Do breakout systems work on stocks?";
const G_RG02: &str = "May 2002 · Ruggiero · What makes a system a winner";
const G_RGR: &str = "Feb 2001 · Ruggiero · Exploiting report day tendencies in Treasuries";
const G_RG03: &str = "Aug 2003 · Ruggiero · Learning from your system's mistakes";
const G_CV: &str = "Jun 2002 · Connors · Timing your S&P trades with the Vix";
const G_ZG: &str = "Feb 2002 · Zamansky & Goldcamp · Success is relative";
const G_KF: &str = "Jan 2002 · Fitschen sidebar 'Logical exclusions' (in Ruggiero, Debunking the drawdown myth)";
const G_MT: &str = "Jan 2001 · Matoba · A MACD combo to counter risk";
const G_ND: &str = "Other articles (data or rules missing)";
const G_CR: &str = "Jun 2005 · Carr · Getting mechanical with oscillators";
const CARR_F: &str = "F|\"Initial testing parameters were obtained by applying the default parameters of each indicator, as defined in 'Oscillators explained'\" (FM June 2005 p.44; the indicator article is FM Jan 2005 pp.56-59). One of the five oscillator systems tested in the article; each is its own card";
const CARR_X: &str = "X|\"These simple systems are always in the markets\" (June p.45): each signal reverses the position; same-side signals while in that position are ignored";
const CARR_HELD: &str = "X|HELD (not this card): the 2.5%-of-capital stop with the first-profitable-open exit ('Keep the money', p.45) and the RSI 80/10 and per-market levels ('Leveling the field', p.46)";

const SES: &str = "X|SES: \"The profit target was set to the entry price plus some multiple of the 50-day ATR\" - \"profit target at 10 ATR units above the entry price\" (limit order); \"stop loss at four ATR units below the entry price\"; \"If neither the profit target nor stop loss closes out the trade prior to the 20th bar, the trade is closed out by a market order at the open of the 21st bar\" (200102 PDF 16-17, pp.39-40)";
const KMNOTE: &str = "Long only, as in the article. Book: all optionable Nasdaq stocks, $5,000 per trade, $10-$100 price filter, $15 commission; here one index (instrument swap; price filter and sizing not applicable). Readings (book silent): ATR = simple mean of 50 true ranges at the signal bar; stop and target orders are first active on the bar after entry; stop gaps fill at the open; if stop and target both touch on one bar the stop is taken first; 'at least two days have passed' = entry bar >= exit bar + 2. Prices not rounded to ticks.";

fn defs() -> Vec<S> {
    use Status::*;
    vec![
        S { id: "ftm_km_co_open", name: "Close-only breakout (M=20) · next open · SES", group: G_KM, dir: "Long", status: Live, vix: false,
            rules: &["E|\"Buy tomorrow at the open ... if today's close is greater than any close of the preceding M days, and if yesterday's close was not higher than the highest close of the preceding M-1 days\" (200102 PDF 17, p.40); best M = 20", SES,
                     "F|\"no new trade can be entered until at least two days have passed since any previous trade on the same stock has been closed out\"; no pyramiding (p.40)"],
            notes: KMNOTE, claim: crate::connors::claim("IS 6,350 / OOS 3,830", "IS 53% / OOS 53%", "IS $82 / OOS $225 (per $5,000)", "~20 days", "Nasdaq optionable stocks IS 11/4/1996-6/10/1999, OOS -9/28/2000 (table p.39)") },
        S { id: "ftm_km_co_limit", name: "Close-only breakout (M=20) · limit at breakout-bar midpoint · SES", group: G_KM, dir: "Long", status: Live, vix: false,
            rules: &["E|Same breakout as the open entry; \"The price for limit entries was set as the average of the breakout bar's high and low\"; entry the day after the breakout (p.40)", SES,
                     "F|Two-day wait after an exit; no pyramiding (p.40)"],
            notes: KMNOTE, claim: crate::connors::claim("IS 4,705 / OOS 2,902", "IS 52% / OOS 54%", "IS $77 / OOS $224 (per $5,000)", "", "Nasdaq optionable stocks (table p.39)") },
        S { id: "ftm_km_hh_open", name: "Highest-high breakout (M=20) · next open · SES", group: G_KM, dir: "Long", status: Live, vix: false,
            rules: &["E|\"The highest-high breakout is identical to the close-only, except that the high of the current bar must break above the highest high of the last M days. Again, entry is on the next bar's open or at a limit\" (p.40)", SES,
                     "F|Two-day wait after an exit; no pyramiding (p.40)"],
            notes: KMNOTE, claim: crate::connors::claim("IS 6,177 / OOS 3,755", "IS 52% / OOS 53%", "IS $62 / OOS $202 (per $5,000)", "", "Nasdaq optionable stocks (table p.39)") },
        S { id: "ftm_km_hh_limit", name: "Highest-high breakout (M=20) · limit at breakout-bar midpoint · SES", group: G_KM, dir: "Long", status: Live, vix: false,
            rules: &["E|Highest-high breakout; limit at the average of the breakout bar's high and low, next bar only (p.40)", SES, "F|Two-day wait after an exit (p.40)"],
            notes: KMNOTE, claim: crate::connors::claim("IS 4,785 / OOS 2,963", "IS 51% / OOS 54%", "IS $50 / OOS $229 (per $5,000)", "", "Nasdaq optionable stocks (table p.39)") },
        S { id: "ftm_km_vol", name: "Volatility breakout (close + B x ATR) · Katz & McCormick", group: G_KM, dir: "Long",
            status: NotTestable("ambiguous entry: the article says the threshold is 'the current bar's closing price plus some multiple B of the M-day average true range' but not which later price (high or close, next bar or same bar) must cross it; the text says M=10, B=2.5 while the table says M=20, B=2.5"), vix: false,
            rules: &["E|\"the volatility breakout employs a threshold determined as the current bar's closing price plus some multiple B of the M-day average true range\" (p.40)", SES], notes: "", claim: None },
        S { id: "ftm_rg_oops", name: "Ruggiero OOPS (coded version) · S&P", group: G_RG02, dir: "Long/Short", status: Live, vix: false,
            rules: &["F|\"If nextopen20 > High + 0.02 * Average(TrueRange,3) then UpGap=TRUE; If nextopen20 < Low - 0.02 * Average(TrueRange,3) then DnGap=TRUE\" (200205 PDF 60, p.58)",
                     "E|\"If UpGap=TRUE and Close > Average(Close,10) then sell at Close - 2 points stop; If DnGap=TRUE and Close < Average(Close,10) then buy at Close + 2 points stop\" (2 points = 2 ticks, decisions #57/#233)",
                     "X|\"If BarsSinceEntry > 2 then exitlong at open; If BarsSinceEntry > 2 then exitshort at open\""],
            notes: "TradeStation code wins over the prose ('sell on a stop at yesterday's high minus one tick'). nextopen20 = the next day's open (Ruggiero's look-ahead function for backtesting = the gap known at the open). Reading: the exit fires at the close of the bar where BarsSinceEntry (0 on the entry bar) exceeds 'hold' and executes at the next open; an opposite entry reverses (TradeStation). '2 points' = 2 ticks of the instrument (US 0.01, NSE 0.05): in EasyLanguage 'points' is the reserved word for minimum price units (decisions #57, #233); [labelled option] p.mode=1 = 2.00 S&P 500 index points (p.pts), SPX only. The gap test reads the next open, so the cash indices start where their opens are real (SPX 2014, NDX 2001, DJI 2016). Decision #179: the NDX result is withdrawn (index better than QQQ in both windows), QQQ stays. Book: S&P futures 1/1/1987-3/21/2002, $250/point, no costs.",
            claim: crate::connors::claim("279", "57.35%", "$619.18 (= 2.48 pts at $250)", "2 bars", "S&P 500 futures 1/1/1987-3/21/2002; net $172,752, DD -$46,262") },
        S { id: "ftm_rg_dip", name: "Ruggiero buy-the-dip (two down closes) · S&P", group: G_RG02, dir: "Long", status: Live, vix: false,
            rules: &["E|\"If Highest(Close-Close[1],Lookback)<0 then buy at nextopen20 + 0.4*Average(Range,3) stop\"; prose: \"buy the market if we have had two days that closed lower than the day before at the next open plus 0.40 times the average range over the past three days\" (200205 PDF 60, p.58)",
                     "X|\"If Highest(Close-Close[1],Lookback)>0 then exitlong at nextopen20 - 0.6 * average(range,3) stop\"; \"If the market has closed higher on at least one of the past two days, we will exit the long trade on the next day's open minus 0.60 times the average range of the past three days\""],
            notes: "Lookback = 2 (prose). Range = high - low (TradeStation), averaged over the last 3 bars including the signal bar. Long only, no other stop. Book: S&P futures since January 1986 at $250/point.",
            claim: crate::connors::claim("", "", "", "", "S&P futures 1/1986-~4/2002: +1,042 points ($260,000), max DD 216 points, equity peak 1,204 points on 11/7/2000, ~-$30,000 since Jan 2000") },
        S { id: "ftm_rg_feedback", name: "20-bar breakout with virtual-equity feedback filter", group: G_RG03, dir: "Long/Short", status: Live, vix: false,
            rules: &["F|Virtual system: \"VirtualBuy BuyBrk at HighPrice + MinMove STOP; VirtualSell SellBrk at LowPrice - MinMove STOP\", HighPrice = Highest(HIGH,20,0), LowPrice = Lowest(LOW,20,0); PLVir = VirGetPerformance(\"NetProfit\") (200308 PDF 52, p.56)",
                     "E|\"If PLVir<PLVir[LB] then Buy BuyBrk at HighPrice + MinMove STOP\"; \"If PLVir<PLVir[LB] then Sell SellBrk at LowPrice - MinMove STOP\"",
                     "X|\"ExitLong XBuyBrk at LowPrice - MinMove STOP; ExitShort XSellBrk at HighPrice + MinMove STOP\" - \"We always exit on a 20-day breakout regardless of whether there are profits\""],
            notes: "LB default 20 (the value used in the article's money-management study; the optimisation table covers 10-60). NetProfit = closed-trade net profit of the always-in virtual 20-bar stop-and-reverse system, in index points, minus 'vcost' points per trade (book $75 per trade on futures; default 0 because a dollar cost cannot be mapped to an index). MinMove = 'tick' (NSE 0.05 default). Highest/Lowest include the signal bar. If both stops are touched on a bar with no position, the one nearer the open fills (book silent). The unfiltered base 20-bar breakout is the vault's rgc_cbo20 (duplicate, not repeated). Book: basket of gold, yen, 10-yr T-note, coffee futures 1/1/1980-5/8/2003.",
            claim: crate::connors::claim("329 (LB=20, 4 markets)", "46.81%", "$1,241.63", "", "Gold/yen/T-note/coffee basket 1980-2003 net $408,496 DD -$19,071 (table p.56)") },
        S { id: "ftm_cvr9", name: "Connors VIX Reversal 9 (CVR 9)", group: G_CV, dir: "Long/Short", status: Live, vix: true,
            rules: &["E|Buy: \"1. Today the Vix must make a 10-period high and close below its open. 2. Yesterday the Vix must have closed greater than its open. 3. Today's Vix range must be the largest of the last three days. 4. ... buy S&P futures on the close and exit in three days\" (200206 PDF 46, p.46)",
                     "E|Sell: \"1. Today the Vix must make a 10-period low and close above its open. 2. Yesterday the Vix must have closed below its open. 3. Today's Vix range must be the largest of the last three days. 4. ... sell S&P futures on the close and exit in three days\"",
                     "X|Exit on the close three trading days after entry"],
            notes: "10-period high = today's VIX high is the highest of the last 10 VIX highs (ties count); range largest = strictly greater than each of the two previous ranges. One position at a time (signals while in a trade are ignored; book silent). 2002 'Vix' = the OEX-based index (now VXO); the vault uses CBOE VIX (US) / India VIX (India).",
            claim: crate::connors::claim("~1 every 3 weeks since 1993", "64.8%", "just over $1,400 per S&P contract", "3 days", "S&P 500 futures 1993-2002") },
        S { id: "ftm_zg_weak2r", name: "Buy intraday weakness: open - 2 x five-day range, exit fifth open", group: G_ZG, dir: "Long", status: Live, vix: false,
            rules: &["E|\"If price is less than the open minus twice the five-day range, then buy\" (table 'Expanding our range', row 4, 200202 PDF 38, p.38); definition: \"A move above or below the open that is X% of the last five day's average range. This move can occur anytime in the day\" (p.37)",
                     "X|\"Fifth open following entry\"; \"fixed-interval exit on the open Y periods from entry date, which typically is five opening periods later\""],
            notes: "Average five-day range = mean of (high - low) of the 5 completed days before the entry day. Filled at the level (a buy limit below the open). Trades non-overlapping. The ranked variants (top/bottom 8 or 15 of the Nasdaq 100 by 20/60-day momentum) need a stock universe: see ftm_zg_ranked. Book: Nasdaq 100 stocks 1/1/1999-10/15/2001.",
            claim: crate::connors::claim("419", "", "1.92%", "5 opens", "84 Nasdaq-100 stocks 1/1/1999-10/15/2001") },
        S { id: "ftm_kf_sd", name: "Fitschen SD-expansion breakout (base)", group: G_KF, dir: "Long/Short", status: Live, vix: false,
            rules: &["F|\"We'll use the standard deviation of the last 50 closes to measure volatility. When today's standard deviation figure is greater than it was some time ago, volatility is increasing and we should look to enter a position\" (200201 PDF 52, p.52)",
                     "E|\"If today's close is higher [than the close some period ago], we'll enter long. If today's close is lower, we'll go short.\" Look-back 22 bars",
                     "X|\"exit the position when today's standard deviation is less than it was some period ago\""],
            notes: "Readings (book silent): orders at the next open (the article's own pullback rule enters 'at the next open'); population standard deviation (TradeStation StdDev); an opposite entry signal reverses. Book: 46-commodity basket 1980-1990, $75 per trade.",
            claim: crate::connors::claim("2,434", "45.6% (1,111 W / 1,323 L)", "$152", "", "46 commodities 1980-1990, $371,025") },
        S { id: "ftm_kf_sd_full", name: "Fitschen SD-expansion with 1.5 SD stop, pullback entry and volatility filter", group: G_KF, dir: "Long/Short", status: Live, vix: false,
            rules: &["E|Base entry plus \"A pullback pattern ... When all conditions are met for a long trade, and price closes below yesterday's close, enter at the next open\" (short: closes above) (p.52)",
                     "F|\"A volatility filter. When today's standard deviation is greater than the average of the most recent three standard deviation numbers, a trade can be entered\"",
                     "X|\"A stop of 1.5 standard deviations of price from the entry. This is not an intraday stop. The exit in the event of an adverse close will be made on the next open.\" Plus the base SD exit",
                     "F|Non-default option skipwed=1: \"When trades originating on Wednesday were skipped\""],
            notes: "SD for the stop = the SD on the entry signal bar. Wednesday = the signal bar's weekday (option only).",
            claim: crate::connors::claim("1,463", "46% (673 W / 790 L)", "$277", "", "46 commodities 1980-1990, $405,737, max DD $58,652") },
        S { id: "ftm_mt_macd", name: "Matoba MACD (smoothing factors) always in · close", group: G_MT, dir: "Long/Short", status: Live, vix: false,
            rules: &["F|\"EMA = s x Price + (1 - s) x EMA[-1]\"; \"the average of the high, the low and the closing price ... is used as the asset price\" (200101 PDF 16, p.40)",
                     "E|\"the position is long one unit if MACD is positive and short one unit if MACD is negative\"; MACD = EMA(higher s) - EMA(lower s)",
                     "X|\"daily trading is conducted at the closing price of the day when a new signal is given\" (p.41)"],
            notes: "Defaults = the article's S&P 500 daily factors (0.95, 0.90); Nikkei 0.85/0.15 and Hang Seng 0.95/0.70 as parameter values. EMA seeded with the first price.",
            claim: crate::connors::claim("", "", "annual return 12.33%, risk 14.67%, Sharpe 0.84", "", "S&P 500 cash index daily 4/3/1989-7/31/2000; max DD 30.90% (8/23/1990-7/9/1992)") },
        S { id: "ftm_mt_macd_rsi", name: "Matoba MACD with RSI(10) position size", group: G_MT, dir: "Long/Short", status: Live, vix: false,
            rules: &["E|Direction exactly as MACD alone; \"the long or short position is determined according to ... (100 - |RSI x 2 - 100|)/100\"; \"RSI (10-day RSI ...)\" (p.41)", "X|Position re-sized at each close"],
            notes: "Implemented as one-day slices (close to next close) weighted by the size, so equity is exact; trade counts are per day. RSI = Wilder RSI(10) of closes (book silent on the price).",
            claim: crate::connors::claim("", "", "annual return 11.19%, risk 10.56%, Sharpe 1.06", "", "S&P 500 daily 4/3/1989-7/31/2000; max DD 21.84%") },
        S { id: "ftm_mt_macd_stoch", name: "Matoba MACD with %D(10) position size", group: G_MT, dir: "Long/Short", status: Live, vix: false,
            rules: &["E|Direction as MACD alone; size \"(100 - |%D x 2 - 100|)/100\"; \"stochastics (10-day %D ...)\" (p.41)", "X|Position re-sized at each close"],
            notes: "%D = 3-day simple average of 10-day %K (standard definition; the article does not print it). One-day slices as for the RSI version.",
            claim: crate::connors::claim("", "", "annual return 8.40%, risk 8.23%, Sharpe 1.02", "", "S&P 500 daily 4/3/1989-7/31/2000; max DD 15.75%") },
        S { id: "ftm_rg_rstoch", name: "Ruggiero report-day one-day stochastic (10-year T-note)", group: G_RGR, dir: "Long/Short", status: Live, vix: false,
            rules: &["E|\"A one-day stochastic system — stochastic = (close - low) / (high - low) — that bought below 0.50 and sold above 0.50 produced good results when entering the next open after the report was released.\" (p.56)",
                     "X|\"These positions are held for three days.\" (p.56)"],
            notes: "The author's own words: \"None of these patterns is tradable as a standalone system\" (p.57). Unemployment report only: the article also tests the producer price index and retail sales report days, and we do not hold their release dates. Norgate continuous 10-year T-note (&ZN, default, the market of the article) and 30-year T-bond (&ZB), back-adjusted daily bars, ends 2020-09-11. Card-specific unstated choices (2): (1) three days = three sessions counting the entry day; (2) the exit is the open of the next session. A close exactly in the middle of the range gives no trade (\"below\" buys, \"above\" sells). Release dates: BLS Employment Situation 1990 onward; a release on a day without trading counts on the next session. So there are no trades before 1990, and the printed test (1/1/1986-12/8/2000) cannot be run in full.",
            claim: crate::connors::claim("173", "56.47% long, 47.73% short", "$60.28 long, $83.95 short", "", "10-year T-note, unemployment report days, 1/1/1986-12/8/2000") },
        S { id: "ftm_rg_monster", name: "Ruggiero monster-turn report day (T-bond, long only)", group: G_RGR, dir: "Long", status: Live, vix: false,
            rules: &["E|\"If Open of Data(DataSeries)=0 and close<close[2] then buy open\" (p.57): on the report day, a close below the close two days ago buys the next open",
                     "X|\"exitlong at low-AveVol stop\" (p.57): each day, a stop for the next day at the day's low minus the average range of that day of the report cycle"],
            notes: "Unemployment report; long only. The printed program governs: Element = High of Data2 and DayTo = Open of Data2, so the average is kept by the column that is not DayTo. The average uses past days only (the article's volatility chart uses the whole period; this card never does). Norgate continuous 30-year T-bond (&ZB, default) and 10-year T-note (&ZN), back-adjusted daily bars, ends 2020-09-11. Card-specific unstated choices (4): (1) the market: the result sentence says T-bond, the section before it speaks of the T-note; (2) the program does not name its data columns: the average is read by days since the previous report; (3) the stop already works on the entry day; (4) days are counted in trading days, the report day being day 0. Option: no entries in February and March (\"we filter out February and March\", p.58; printed 58 trades, 60.34% winners, $104,151). Release dates: BLS Employment Situation 1990 onward, so there are no trades before 1990. The article prints 164% of buy and hold and 43% of the time in the market (p.58). Buy-and-hold dollars point to T-bonds, while the trade rate and win rate are nearer T-notes.",
            claim: crate::connors::claim("69", "53.62%", "$1,358.12", "", "T-bond, unemployment report days (period of the article's earlier tests, 1/1/1986-12/8/2000); net $93,710") },
        // ---------------------------------------------------------- not runnable
        S { id: "ftm_hd_consensus", name: "Headley sentiment extremes (Consensus % bulls, 21-week BB)", group: G_ND, dir: "Long/Short",
            status: NeedsData("weekly Consensus Inc. % bullish readings per market (CONSENSUS_BULLS); not available for India"), vix: false,
            rules: &["E|\"Long Entry: c > Average(c,20) and close of Data2[1] < BollingerBand(c,21,-1.5)[1] and close of Data2 > BollingerBand(c,21,-1.5)\" (200102 PDF 20, p.45)",
                     "X|\"Long Exit: BarsSinceEntry=12 or (BarsSinceEntry = 5 and PositionProfit < 0) or close of Data2 > BollingerBand(c,21,1.5)\"; shorts mirror"],
            notes: "Weekly bars; Data2 = Consensus % bulls.", claim: crate::connors::claim("", "60%", "$-912", "", "S&P 500 weekly 4/23/1982-12/1/2000, net $-4,560") },
        S { id: "ftm_rg_reportday", name: "Ruggiero jobs-report volume system (bond futures)", group: G_ND, dir: "Long/Short", status: Live, vix: false,
            rules: &["E|\"If Volume>Average(Volume,20) and Close<Close[5] then buy at the next open\"; \"If Volume>Average(Volume,20) and Close>Close[5] then sell at then next open\", on the day before the US unemployment report (200206 PDF 52-53, p.52-53)",
                     "X|\"If DaysSinceEntry>3 then Exitlong at yesterdays low - 0.03125 stop\"; \"If DaysSinceEntry>3 then Exitshort at yesterdays high + 0.03125 stop\" (p.53)"],
            notes: "Norgate continuous 30-year T-bond (&ZB, default) and 10-year T-note (&ZN), back-adjusted daily bars, ends 2020-09-11. The article says bond futures and does not name the contract. Card-specific unstated choices (3): (1) the market: &ZB is the default because its win rate and average trade are nearer the print (&ZN is nearer on the trade count); (2) DaysSinceEntry = trading days after the entry day, so the first stop works on the fifth day after entry; (3) \"yesterday\" in the stop level is the bar before the one the stop works on (one bar earlier gives 48.33% instead of 53.33% winners on &ZB in the 1990-2002 reference). TradeStation conventions: an opposite signal reverses at the open, a same-side signal is ignored, a gap through the stop fills at the open. Release dates: BLS Employment Situation 1990-2020 (ALFRED, spot-checked against FRASER). For June 1997 ALFRED says 3 July and FRASER 9 July; 3 July is used (bond volume and range agree). The signal is taken on the last trading day before a release date; the calendar is published in advance. NOT REPRODUCED: the article prints 124 trades, 57.26% winners, $286.65 average for 1/1990-3/8/2002; over that period this card's own run gives 59 trades, 54.24%, $346.94 on &ZB and 81 trades, 51.85%, $183.46 on &ZN with the default. With the default the article's other statements also fail (longs better than shorts, 2000 profitable). Option \"release day, entry the next morning\" is our reading of the printed result, not the page's rule: 128 trades, 60.16%, $330.12 on &ZB and 127, 59.84%, $241.63 on &ZN. It fits longs over shorts and the long win rate, but on &ZB the year 2000 loses $1,188 (printed: profitable); on &ZN it gains $500 with 8 winning years (printed 9). No reading fits everything. Not coded: the two-year-note auction rule on p.53 (printed 83 trades, 69.88% winners); auction dates are not held.",
            claim: crate::connors::claim("124", "57.26%", "$286.65", "", "bond futures 1/1990-3/8/2002") },
        S { id: "ftm_rg_cot", name: "Ruggiero COT commercials model (S&P)", group: G_ND, dir: "Long", status: Live, vix: false,
            rules: &["F|\"Inputs: LookBack(50),Lev(0.80); NetCom = Open of Data2 - High of Data2; COTVal = (NetCom - Lowest(NetCom,LookBack)) / (Highest(NetCom,LookBack) - Lowest(NetCom,LookBack))\" (200204 PDF 59, p.59); the open of Data2 is the commercial long, the high the commercial short",
                     "E|\"If COTVal > Lev and close < close[3] then buy at open\" (weekly bars, p.59)",
                     "X|\"If COTVal < 0.40 then exitlong at open\" (p.59)",
                     "A|[Declared reading 1, lane M3 17 Nov 2026, R4 #346] NetCom = CFTC legacy futures-only commercial long minus short for the full-size S&P 500 (CFTC contract 138741, verified by lane DA against the CFTC API); a COT row is used only on bars on or after its ReleaseDate (the Friday release, the next business day after a federal holiday; for reports of October 1992 to December 2000, one week later; rule-derived before 2026), and the 162 semi-monthly rows before 1992-10-06 have no release date and are not used, so the first COTVal needs 50 released weeks",
                     "A|[Declared reading 2] a weekly bar ends on the last trading day of its Monday-based week and uses the latest COT row released by then; the order is filled at the next weekly bar's open (the next trading day's open)",
                     "A|[Declared reading 3] the code's close < close[3] is read literally (the close three weekly bars back), not the prose's 'four weeks ago'; the code tests the level, so a flat system buys again on any week with COTVal > 0.80 (the prose says 'crosses above')",
                     "A|[Declared reading 4] the run is capped at the &SP open window 1992-10-06..1995-07-31 (R4 #330: Norgate's &SP open is not the pit open from August 1995), and the long side only is run (the article's short side uses 0.20 and 0.60 and is not coded)"],
            notes: "Weekly bars; Data2 = CFTC commercial positions (COT_138741). Card-specific unstated choices (7), each independent: (1) a COT row is used only on bars on or after its ReleaseDate (the Friday release, the next business day after a federal holiday; for reports of October 1992 to December 2000, one week later; rule-derived before 2026); (2) the 162 semi-monthly rows before 1992-10-06 have no release date and are not used, so the first COTVal needs 50 released weeks; (3) a weekly bar ends on the last trading day of its Monday-based week and uses the latest COT row released by then; (4) the code's close < close[3] is read literally (the close three weekly bars back), not the prose's 'four weeks ago'; (5) the code's level test is kept, so a flat system buys again on any week with COTVal > 0.80 (the prose says 'crosses above'); (6) only the long side is coded (the article's short side uses 0.20 and 0.60); (7) NetCom is the commercial long minus the commercial short of the CFTC legacy futures-only report for the full-size S&P 500 contract (138741). Honest total: 7 card-specific choices (audit count 5; its item 1 is split into (1), (2) and (7), its item 2 keeps only the weekly bar construction (3) because the next-open fill is an engine default per #404, and its item 5 keeps only the long-only choice (6) because the capped window is the data window, an engine default per #404). Engine-wide defaults / declared adaptations (labelled, not counted, R4 #404): the order is filled at the next weekly bar's open (the next trading day's open); no costs; the run is capped at the &SP open window 1992-10-06..1995-07-31 (R4 #330, the data window). Book: 14.82 years of S&P futures, long side 18 trades 88.89% winners, $201,037.50 at $250 per point (no costs).", claim: crate::connors::claim("18", "88.89%", "$11,168.75", "", "S&P 500 futures weekly, 14.82 years to 2002") },
        S { id: "ftm_rg_intermarket", name: "Ruggiero silver / 10-year T-note intermarket model (stop and reverse at the open)", group: G_RG02, dir: "Long/Short", status: Live, vix: false,
            rules: &["E|\"If Ten Year>Average(Ten Year, 4) and Silver >Average(Silver, 28) then sell at open; If Ten Year<Average(Ten Year, 4) and Silver <Average(Silver, 28) then buy at open\" (200205 PDF 61, p.59)",
                     "X|Stop and reverse: each order at the next open reverses the position (the article's long and short results, $66,370 / $19,964)"],
            notes: "[Lane PF, R4 #293, #297: adapted; card-specific unstated choices numbered below] Runs only on the Norgate continuous 10-year T-note contract (&ZN, back-adjusted daily bars; signals and points on them, % on the unadjusted entry price, #293 (2)), with Norgate continuous silver (&SI, back-adjusted) as the second market: silver's close joined by exact date (no silver close = no signal that day), its 28-day average on silver's own bars (as rgc_im_sp_tbond). Norgate continuous futures, ends 2020-09-11; roll method not stated by the vendor. Card-specific unstated choices (4), each independent: (1) silver's close is joined by exact date (no silver close = no signal that day); (2) silver's 28-day average is taken on silver's own bars; (3) both averages (the 10-year note's 4-day and silver's 28-day) include the signal bar's close; (4) the position is kept when neither condition holds (stop and reverse only on the opposite signal). Honest total: 4 card-specific choices (audit count 4; its item 1, the end of the test window, is the data window, an engine default per #404 and already stated on the card, and (2) is added from the card text). Engine-wide defaults / declared adaptations (labelled, not counted, R4 #404): orders at the next open; no costs; the data window (the end of the article's test is unstated: 1988-01-01..2002-03-28 vault reading); Norgate continuous &ZN / &SI series (R4 #293). Unstated in the article: the end of its test (from 1/1/1988 to the May 2002 issue); the book check uses 1988-01-01..2002-03-28 (vault reading). No costs (the article states none). The Jan 2001 RBPI and Feb 2002 seasonal T-bond models of the same family are not run.", claim: crate::connors::claim("256", "62.11%", "$337.24", "", "10-yr T-note since 1/1/1988") },
        S { id: "ftm_zg_ranked", name: "Zamansky & Goldcamp relative-strength + intraday range variants", group: G_ZG, dir: "Long", status: NeedsData("a stock universe ranked by 20- and 60-day returns (book: Nasdaq 100 members on 1/1/1999)"), vix: false,
            rules: &["E|\"Buy if the stock trades during the day from the open minus X% of Y times the stock's average five-day range for the Z highest ranked securities\" (X=150%, Z=15) (p.38)", "X|Exit at the fifth opening following entry"],
            notes: "", claim: crate::connors::claim("225", "", "4.13%", "5 opens", "Nasdaq 100 top-15 1999-2001") },
        S { id: "ftm_an_system_e", name: "Anthonisz System E (range expansion) / System I (hot level)", group: G_ND, dir: "Long/Short",
            status: NotTestable("the equity-index percentage Rp is not given (only the eurobund R = 22 ticks; no intraday eurobund data is held), and System I needs tick data (most-traded price)"), vix: false,
            rules: &["E|\"IF (Yesterday was an Up-Day and Percentage Range > Rp and current price = the low) Then Sell; Stop loss: Buy on stop at today's High + 1 tick; Close: Buy Market on Close\" (200405 PDF 37, p.37)"], notes: "", claim: None },
        S { id: "ftm_carr_macd", name: "Carr MACD(12,26,9) histogram zero cross, always in", group: G_CR, dir: "Long/Short", status: Live, vix: false,
            rules: &[CARR_F, "E|MACD = EMA(12) - EMA(26) of closes, signal = \"the MACD line smoothed by a nine-day EMA\" (FM Jan 2005 p.56); \"Buy signals are generated when the MACD histogram crosses above the zero line from below. Sell signals occur when the histogram crosses below the zero-line from above\" (June p.44)", CARR_X, CARR_HELD],
            notes: "[Readings, the articles do not say] signal on the close, trade at the next open; EMA alpha 2/(n+1) seeded with the first close; signals from the bar where the 26-bar EMA and the 9-bar signal EMA are both complete; 'crosses' = today beyond zero and yesterday at or on the other side. Book (Snapshot performance p.45, 5-futures basket 1968-2004, $45 per round turn): $216,883, 37.8% wins, 2,426 trades, avg $89, PF 1.14, max DD -$44,824. Runs on indices, ETFs and stocks are a declared application. Same code as the other four Carr cards (one shared function); independent check authors/titles-1030/K47w/k47_ref.py.",
            claim: crate::connors::claim("2426", "37.8%", "$89", "", "5-futures basket 1968-2004, $45/rt (Snapshot performance, FM June 2005 p.45)") },
        S { id: "ftm_carr_mom", name: "Carr Momentum(10) zero cross, always in", group: G_CR, dir: "Long/Short", status: Live, vix: false,
            rules: &[CARR_F, "E|Momentum: \"M = Pc - Pn\", \"The most common value is 10 periods\" (Jan p.57); \"Buy signals occur when the momentum oscillator rises above zero, sells are taken on crosses below zero\" (June p.44)", CARR_X, CARR_HELD],
            notes: "[Readings, the articles do not say] signal on the close, trade at the next open; M = C - C[10]; 'crosses' = today beyond zero and yesterday at or on the other side. Book (Snapshot performance p.45, 5-futures basket 1968-2004, $45 per round turn): $20,996, 34.4% wins, 4,315 trades, avg $5, PF 1.01, max DD -$103,185. Runs on indices, ETFs and stocks are a declared application. Same code as the other four Carr cards (one shared function); independent check authors/titles-1030/K47w/k47_ref.py.",
            claim: crate::connors::claim("4315", "34.4%", "$5", "", "5-futures basket 1968-2004, $45/rt (Snapshot performance, FM June 2005 p.45)") },
        S { id: "ftm_carr_rsi", name: "Carr RSI(14) 30/70 crosses, always in", group: G_CR, dir: "Long/Short", status: Live, vix: false,
            rules: &[CARR_F, "E|RSI: \"A 14-day interval is typically used\" (Jan p.57); \"When the reading of the indicator rises above 30 from below, a buy signal is taken. Sells are signaled when the indicator crosses below 70 from above that level\" (June p.44)", CARR_X, CARR_HELD],
            notes: "[Readings, the articles do not say] signal on the close, trade at the next open; RSI = Wilder's RSI (p.rsi_simple=1: plain 14-day averages of up and down closes, the printed wording); 'crosses' = today beyond the level and yesterday at or on the other side. Book (Snapshot performance p.45, 5-futures basket 1968-2004, $45 per round turn): $309,873, 42.2% wins, 393 trades, avg $788, PF 1.53, max DD -$60,076. Runs on indices, ETFs and stocks are a declared application. Same code as the other four Carr cards (one shared function); independent check authors/titles-1030/K47w/k47_ref.py.",
            claim: crate::connors::claim("393", "42.2%", "$788", "", "5-futures basket 1968-2004, $45/rt (Snapshot performance, FM June 2005 p.45)") },
        S { id: "ftm_carr_roc", name: "Carr ROC(10) zero cross, always in", group: G_CR, dir: "Long/Short", status: Live, vix: false,
            rules: &[CARR_F, "E|ROC: \"The normal time frame for ROC measurement is 10 days\" (Jan p.58); \"signals are generated when the indicator crosses the zero line\" (June p.45)", CARR_X, CARR_HELD],
            notes: "[Readings, the articles do not say] signal on the close, trade at the next open; ROC = 100 x (C / C[10] - 1) crossing 0, the same crossing as the printed ratio 100 x (Y/Yn) crossing 100. On positive prices it therefore trades exactly like Momentum (card ftm_carr_mom) with the same length: at the default 10 on both cards, the same trades on every instrument here. The book's figures differ slightly (4,336 vs 4,315 trades), and the article says the two show \"strikingly similar results, as should be expected because both are derived from a simple 10-day difference in price\" (June p.45). Book (Snapshot performance p.45, 5-futures basket 1968-2004, $45 per round turn): $8,563, 35.2% wins, 4,336 trades, avg $2, PF 1, max DD -$103,185. Runs on indices, ETFs and stocks are a declared application. Same code as the other four Carr cards (one shared function); independent check authors/titles-1030/K47w/k47_ref.py.",
            claim: crate::connors::claim("4336", "35.2%", "$2", "", "5-futures basket 1968-2004, $45/rt (Snapshot performance, FM June 2005 p.45)") },
        S { id: "ftm_carr_stoch", name: "Carr Stochastics(14,3) 30/70 crossovers, always in", group: G_CR, dir: "Long/Short", status: Live, vix: false,
            rules: &[CARR_F, "E|Stochastics: \"buy signals occur when the fast stochastic crosses above the slow stochastic and both lines are rising while still below 30%. Sell signals are generated when the fast stochastics falls below the slow stochastic, both lines are declining and both lines are above 70%\" (June p.45); %K = (C - Ln) / (Hn - Ln) x 100 and %D = 100 x the n-period sum of (C - Ln) / the sum of (Hn - Ln) (Jan p.58), chart label 'Stochastic(14[1],3)' (Jan p.59)", CARR_X, CARR_HELD],
            notes: "[Readings, the articles do not say] signal on the close, trade at the next open; %K 14 with %D the 3-bar ratio of sums as printed (p.dsma=1: the 3-bar average of %K); 'crosses' = today beyond and yesterday at or on the other side; 'rising' = above yesterday's value. The article notes \"the low number of trades for the stochastics strategy is due to the restrictiveness of the rules\" (June p.45): few or no trades on some instruments. Book (Snapshot performance p.45, 5-futures basket 1968-2004, $45 per round turn): -$3,475, 62.5% wins, 16 trades, avg -$217, PF 0.97, max DD -$109,665. Runs on indices, ETFs and stocks are a declared application. Same code as the other four Carr cards (one shared function); independent check authors/titles-1030/K47w/k47_ref.py.",
            claim: crate::connors::claim("16", "62.5%", "-$217", "", "5-futures basket 1968-2004, $45/rt (Snapshot performance, FM June 2005 p.45)") },
    ]
}

pub fn catalogue() -> Vec<StrategyDef> {
    defs().into_iter().map(|s| StrategyDef { id: s.id, name: s.name, group: s.group, session: 0, dir: s.dir, status: s.status,
        needs_volume: s.id == "ftm_rg_reportday", needs_vix: s.vix, needs_series: match s.id { "ftm_rg_cot" => &["COT_138741.CommLong", "COT_138741.CommShort"], "ftm_rg_reportday" | "ftm_rg_rstoch" | "ftm_rg_monster" => &["EMPSIT"], _ => &[] }, book: BOOK, rules: s.rules, notes: s.notes, claim: s.claim }).collect()
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "ftm_km_co_open" => ("ftm_km", "Katz & McCormick stock breakouts", "Close-only · open"),
        "ftm_km_co_limit" => ("ftm_km", "Katz & McCormick stock breakouts", "Close-only · limit"),
        "ftm_km_hh_open" => ("ftm_km", "Katz & McCormick stock breakouts", "Highest high · open"),
        "ftm_km_hh_limit" => ("ftm_km", "Katz & McCormick stock breakouts", "Highest high · limit"),
        "ftm_km_vol" => ("ftm_km", "Katz & McCormick stock breakouts", "Volatility · not testable"),
        "ftm_rg_oops" => ("ftm_rg_oops", "Ruggiero OOPS", ""),
        "ftm_rg_dip" => ("ftm_rg_dip", "Ruggiero buy the dip", ""),
        "ftm_rg_feedback" => ("ftm_rg_feedback", "Feedback breakout", ""),
        "ftm_cvr9" => ("ftm_cvr9", "Connors VIX Reversal 9", ""),
        "ftm_zg_weak2r" => ("ftm_zg", "Zamansky range expansion", "No ranking"),
        "ftm_zg_ranked" => ("ftm_zg", "Zamansky range expansion", "Ranked · data missing"),
        "ftm_kf_sd" => ("ftm_kf", "Fitschen SD expansion", "Base"),
        "ftm_kf_sd_full" => ("ftm_kf", "Fitschen SD expansion", "Stop + pullback + filter"),
        "ftm_mt_macd" => ("ftm_mt", "Matoba MACD", "MACD alone"),
        "ftm_mt_macd_rsi" => ("ftm_mt", "Matoba MACD", "RSI sizing"),
        "ftm_mt_macd_stoch" => ("ftm_mt", "Matoba MACD", "%D sizing"),
        "ftm_hd_consensus" => ("ftm_hd", "Headley sentiment", ""),
        "ftm_rg_reportday" => ("ftm_rg_report", "Report-day systems", "Volume"),
        "ftm_rg_rstoch" => ("ftm_rg_report", "Report-day systems", "One-day stochastic"),
        "ftm_rg_monster" => ("ftm_rg_report", "Report-day systems", "Monster turn"),
        "ftm_rg_cot" => ("ftm_rg_cot", "COT model", ""),
        "ftm_rg_intermarket" => ("ftm_rg_im", "Intermarket models", ""),
        "ftm_an_system_e" => ("ftm_an", "Anthonisz Systems E/I", ""),
        "ftm_carr_macd" => ("ftm_carr_macd", "Carr MACD system", "always in"),
        "ftm_carr_mom" => ("ftm_carr_mom", "Carr Momentum system", "always in"),
        "ftm_carr_rsi" => ("ftm_carr_rsi", "Carr RSI system", "always in"),
        "ftm_carr_roc" => ("ftm_carr_roc", "Carr ROC system", "always in"),
        "ftm_carr_stoch" => ("ftm_carr_stoch", "Carr Stochastics system", "always in"),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let ses = || vec![p("m", "Breakout look-back M (days)", 20., 5., 60., 5.), p("stop", "Stop, ATR(50) units below entry", 4., 1., 8., 0.5),
                      p("target", "Profit target, ATR(50) units above entry", 10., 2., 20., 1.), p("hold", "Exit at the open of bar entry+N", 20., 5., 40., 1.),
                      p("cool", "Bars after an exit before the next entry", 2., 0., 5., 1.)];
    Some(match id {
        "ftm_km_co_open" | "ftm_km_co_limit" | "ftm_km_hh_open" | "ftm_km_hh_limit" => ses(),
        "ftm_rg_oops" => vec![p("gap", "Gap beyond high/low, x Average(TrueRange,3)", 0.02, 0., 0.5, 0.01), p("ma", "Trend filter MA (closes)", 10., 3., 50., 1.),
                              p("mode", "Stop offset: 0 = 2 ticks of the instrument (the printed '2 points', decisions #57/#233), 1 = S&P 500 index points (SPX only)", 0., 0., 1., 1.),
                              p("ticks", "Entry stop distance from the close in ticks (mode 0)", 2., 0., 50., 1.),
                              p("pts", "Entry stop distance from the close in S&P points (mode 1, SPX only)", 2., 0., 20., 0.5), p("hold", "Exit at next open once BarsSinceEntry > N", 2., 0., 10., 1.)],
        "ftm_rg_dip" => vec![p("lb", "Look-back (consecutive down closes)", 2., 1., 5., 1.), p("ent", "Entry stop: open + k x Average(Range,3)", 0.4, 0., 1.5, 0.1),
                             p("ext", "Exit stop: open - k x Average(Range,3)", 0.6, 0., 1.5, 0.1), p("rng", "Range average length", 3., 1., 10., 1.)],
        "ftm_rg_cot" => vec![p("lb", "LookBack: weekly COT values", 50., 10., 104., 1.), p("lev", "Lev: buy when COTVal is above", 0.80, 0.5, 0.95, 0.05), p("xit", "Exit when COTVal is below", 0.40, 0.1, 0.7, 0.05), p("back", "Close compared with N weekly bars back", 3., 1., 8., 1.)],
        "ftm_rg_reportday" => vec![p("after", "0 = signal the day before the release, entry the release morning (the page's text, default); 1 = [our reading of the printed result, not the page's rule] signal on the release day, entry the next morning", 0., 0., 1., 1.)],
        "ftm_rg_rstoch" => vec![p("hold", "Exit at the open of the Nth session after the entry session", 3., 1., 10., 1.)],
        "ftm_rg_monster" => vec![p("febmar", "1 = no entries in February and March (p.58)", 0., 0., 1., 1.)],
        "ftm_rg_intermarket" => vec![p("a", "10-year note average (days)", 4., 2., 20., 1.), p("b", "Silver average (days)", 28., 5., 60., 1.)],
        "ftm_rg_feedback" => vec![p("n", "Channel length (bars)", 20., 5., 60., 1.), p("lb", "Feedback look-back LB (bars)", 20., 10., 100., 5.),
                                  p("tick", "MinMove added beyond the channel (on a futures contract: the contract tick unless changed from 0.05)", 0.05, 0., 1., 0.01), p("vcost", "Virtual cost per trade (points)", 0., 0., 10., 0.5),
                                  p("eqma", "Instead of the look-back test: hold the virtual position while its equity is above its N-bar average, cash otherwise (Kaufman 1987 p.411; 0 = off)", 0., 0., 250., 1.),
                                  p("eqgate", "With eqma: 0 = hold all positions above the average, cash below; 1 = the average only gates new entries", 0., 0., 1., 1.)],
        "ftm_cvr9" => vec![p("n", "VIX high/low look-back", 10., 5., 20., 1.), p("rng", "Range largest of last N days", 3., 2., 5., 1.), p("hold", "Exit on the close after N days", 3., 1., 10., 1.)],
        "ftm_zg_weak2r" => vec![p("k", "Multiple of the 5-day average range below the open (1.5 = main study)", 2., 0.5, 3., 0.25), p("n", "Range average days", 5., 2., 20., 1.),
                                p("hold", "Exit at the Nth open after entry", 5., 1., 20., 1.)],
        "ftm_kf_sd" => vec![p("sdlen", "Standard deviation length (closes)", 50., 10., 100., 5.), p("n", "Comparison look-back (bars)", 22., 5., 60., 1.)],
        "ftm_kf_sd_full" => vec![p("sdlen", "Standard deviation length (closes)", 50., 10., 100., 5.), p("n", "Comparison look-back (bars)", 22., 5., 60., 1.),
                                 p("stop", "Close-only stop, SD units", 1.5, 0.5, 4., 0.25), p("skipwed", "Skip Wednesday signals (1 = book's tweak)", 0., 0., 1., 1.)],
        "ftm_mt_macd" | "ftm_mt_macd_rsi" | "ftm_mt_macd_stoch" => vec![p("s1", "Higher smoothing factor", 0.95, 0.05, 1., 0.05), p("s2", "Lower smoothing factor", 0.90, 0.05, 1., 0.05),
                                 p("osc", "Oscillator length (sized variants)", 10., 2., 30., 1.)],
        "ftm_carr_macd" => vec![p("fast", "MACD fast EMA", 12., 2., 50., 1.), p("slow", "MACD slow EMA", 26., 5., 100., 1.), p("signal", "MACD signal EMA", 9., 2., 30., 1.), p("long", "1 = long only (Kelly, Trade Your Way to Wealth, Fig 3.3)", 0., 0., 1., 1.)],
        "ftm_carr_mom" | "ftm_carr_roc" => vec![p("n", if id == "ftm_carr_mom" { "Momentum length" } else { "ROC length" }, 10., 1., 50., 1.)],
        "ftm_carr_rsi" => vec![p("rsi", "RSI length", 14., 2., 50., 1.), p("lo", "RSI buy level (cross above)", 30., 5., 50., 1.), p("hi", "RSI sell level (cross below)", 70., 50., 95., 1.),
                               p("rsi_simple", "RSI: 0 = Wilder, 1 = plain averages", 0., 0., 1., 1.)],
        "ftm_carr_stoch" => vec![p("k", "Stochastic %K length", 14., 3., 50., 1.), p("d", "Stochastic %D length", 3., 1., 10., 1.), p("lo", "Oversold level (buys below)", 30., 5., 50., 1.),
                                 p("hi", "Overbought level (sells above)", 70., 50., 95., 1.), p("dsma", "%D: 0 = printed ratio of sums, 1 = average of %K", 0., 0., 1., 1.)],
        _ => return None,
    })
}

/// Decision #233: the S&P-points option (mode 1) means what the code meant only on SPX; the tick default runs everywhere.
pub fn home(id: &str, ticker: &str, p: &Params) -> Option<String> {
    (id == "ftm_rg_oops" && p.get("mode").copied().unwrap_or(0.).round() == 1. && ticker != "SPX").then(|| format!("Not published on {ticker}: option mode 1 uses 2.00 S&P 500 index points, which mean what the reading means only on SPX. The default (2 ticks of the instrument, decision #233) runs here."))
}

// ------------------------------------------------------------------ run

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let mut out = run_trades(id, x, from, to, p)?;
    crate::books::relabel::apply(&mut out, p, params(id), &[("open - 0.6 x range stop", "open - {ext} x range stop"), ("open + 0.6 x range stop", "open + {ext} x range stop"), ("20-bar low stop", "{n}-bar low stop"), ("20-bar high stop", "{n}-bar high stop"), ("close 3 days after entry", "close {hold} days after entry"), ("beyond 1.5 SD stop", "beyond {stop} SD stop")]);
    Some(out)
}

fn run_trades(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let schema = params(id)?;
    if from > to || to >= x.r.len() { return None; }
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(0., |d| d.def));
    let u = |k: &str| g(k).max(0.).round() as usize;
    Some(match id {
        "ftm_km_co_open" => katz(x, from, to, false, false, u("m").max(2), g("stop"), g("target"), u("hold").max(1), u("cool")),
        "ftm_km_co_limit" => katz(x, from, to, false, true, u("m").max(2), g("stop"), g("target"), u("hold").max(1), u("cool")),
        "ftm_km_hh_open" => katz(x, from, to, true, false, u("m").max(2), g("stop"), g("target"), u("hold").max(1), u("cool")),
        "ftm_km_hh_limit" => katz(x, from, to, true, true, u("m").max(2), g("stop"), g("target"), u("hold").max(1), u("cool")),
        "ftm_rg_oops" => oops(x, from, to, g("gap"), u("ma").max(1), if g("mode") >= 0.5 { g("pts") } else { g("ticks") * x.market_tick() }, u("hold")),
        "ftm_rg_dip" => dip(x, from, to, u("lb").max(1), g("ent"), g("ext"), u("rng").max(1)),
        "ftm_rg_cot" => rg_cot(x, from, to, u("lb").max(2), g("lev"), g("xit"), u("back").max(1)),
        "ftm_rg_intermarket" => rg_silver_note(x, from, to, u("a").max(1), u("b").max(1)),
        "ftm_rg_reportday" => rg_reportday(x, from, to, g("after") >= 0.5),
        "ftm_rg_rstoch" => rg_rstoch(x, from, to, u("hold").max(1)),
        "ftm_rg_monster" => rg_monster(x, from, to, g("febmar") >= 0.5),
        "ftm_rg_feedback" => {
            // R4 #428: MinMove = the instrument's own tick (the card text); on a Norgate futures context the market's tick replaces the NSE default 0.05 unless the user changed it
            let tick = match crate::futures::ctx_market(x) { Some(m) if (g("tick") - 0.05).abs() < 1e-12 => m.tick, _ => g("tick") };
            feedback(x, from, to, u("n").max(2), u("lb").max(1), tick, g("vcost"), u("eqma"), g("eqgate") >= 0.5)
        }
        "ftm_cvr9" => cvr9(x, from, to, u("n").max(2), u("rng").max(2), u("hold").max(1))?,
        "ftm_zg_weak2r" => zg(x, from, to, g("k"), u("n").max(1), u("hold").max(1)),
        "ftm_kf_sd" => fitschen(x, from, to, u("sdlen").max(2), u("n").max(1), false, 0., false),
        "ftm_kf_sd_full" => fitschen(x, from, to, u("sdlen").max(2), u("n").max(1), true, g("stop"), g("skipwed") >= 0.5),
        "ftm_mt_macd" => matoba(x, from, to, g("s1"), g("s2"), 0, u("osc").max(2)),
        "ftm_mt_macd_rsi" => matoba(x, from, to, g("s1"), g("s2"), 1, u("osc").max(2)),
        "ftm_mt_macd_stoch" => matoba(x, from, to, g("s1"), g("s2"), 2, u("osc").max(2)),
        "ftm_carr_macd" => { let mut v = carr(x, from, to, 1, &|k| g(k), &|k| u(k).max(1)); if g("long") >= 0.5 { v.retain(|t| t.dir > 0.); } v }
        "ftm_carr_mom" => carr(x, from, to, 2, &|k| g(k), &|k| u(k).max(1)),
        "ftm_carr_rsi" => carr(x, from, to, 3, &|k| g(k), &|k| u(k).max(1)),
        "ftm_carr_roc" => carr(x, from, to, 4, &|k| g(k), &|k| u(k).max(1)),
        "ftm_carr_stoch" => carr(x, from, to, 5, &|k| g(k), &|k| u(k).max(1)),
        _ => return None,
    })
}

/// Carr (FM June 2005) always-in oscillator systems with the Jan 2005 defaults: a signal at bar i reverses at the open of i+1.
/// sys: 1 MACD, 2 Momentum, 3 RSI, 4 ROC, 5 Stochastics (one card each, decision 219).
fn carr(x: &Ctx, from: usize, to: usize, sys: i64, g: &dyn Fn(&str) -> f64, u: &dyn Fn(&str) -> usize) -> Vec<Trade> {
    let (c, n, nan) = (&x.c, x.c.len(), f64::NAN);
    let ema = |v: &[f64], k: usize| { let a = 2.0 / (k as f64 + 1.0); let mut o = v.to_vec(); for i in 1..v.len() { o[i] = o[i - 1] + a * (v[i] - o[i - 1]); } o };
    let up = |v: &[f64], i: usize, lv: f64| i > 0 && v[i] > lv && v[i - 1] <= lv;
    let dn = |v: &[f64], i: usize, lv: f64| i > 0 && v[i] < lv && v[i - 1] >= lv;
    let (os, ob) = (g("lo"), g("hi"));
    let sig: Vec<i8> = match sys {
        1 => {
            let (sl, sg) = (u("slow"), u("signal"));
            let (f, s) = (ema(c, u("fast")), ema(c, sl));
            let m: Vec<f64> = (0..n).map(|i| f[i] - s[i]).collect();
            let sm = ema(&m, sg);
            let h: Vec<f64> = (0..n).map(|i| if i + 2 < sl + sg { nan } else { m[i] - sm[i] }).collect();
            (0..n).map(|i| if up(&h, i, 0.) { 1 } else if dn(&h, i, 0.) { -1 } else { 0 }).collect()
        }
        3 => {
            let r = if g("rsi_simple") >= 0.5 {
                let k = u("rsi");
                (0..n).map(|i| if i < k { nan } else {
                    let (mut a, mut b) = (0., 0.);
                    for j in i + 1 - k..=i { let d = c[j] - c[j - 1]; if d > 0. { a += d } else { b -= d } }
                    if a + b == 0. { 50. } else { 100. * a / (a + b) }
                }).collect()
            } else { rsi(c, u("rsi")) };
            (0..n).map(|i| if up(&r, i, os) { 1 } else if dn(&r, i, ob) { -1 } else { 0 }).collect()
        }
        5 => {
            let (k, d) = (u("k"), u("d"));
            let ll: Vec<f64> = (0..n).map(|i| if i + 1 < k { nan } else { lo(&x.l[i + 1 - k..=i]) }).collect();
            let hh: Vec<f64> = (0..n).map(|i| if i + 1 < k { nan } else { hi(&x.h[i + 1 - k..=i]) }).collect();
            let rk = |i: usize| if hh[i] > ll[i] { 100. * (c[i] - ll[i]) / (hh[i] - ll[i]) } else { nan };
            let fk: Vec<f64> = (0..n).map(rk).collect();
            let sd: Vec<f64> = (0..n).map(|i| if i + 2 < k + d { nan } else if g("dsma") >= 0.5 { mean(&fk[i + 1 - d..=i]) } else {
                let (a, b): (f64, f64) = (i + 1 - d..=i).fold((0., 0.), |(a, b), j| (a + (c[j] - ll[j]), b + (hh[j] - ll[j])));
                if b > 0. { 100. * a / b } else { nan }
            }).collect();
            (0..n).map(|i| {
                if i == 0 { return 0; }
                let (k0, k1, d0, d1) = (fk[i], fk[i - 1], sd[i], sd[i - 1]);
                if k0 > d0 && k1 <= d1 && k0 > k1 && d0 > d1 && k0 < os && d0 < os { 1 }
                else if k0 < d0 && k1 >= d1 && k0 < k1 && d0 < d1 && k0 > ob && d0 > ob { -1 } else { 0 }
            }).collect()
        }
        sys => {
            let k = u("n");
            let v: Vec<f64> = (0..n).map(|i| if i < k { nan } else if sys == 4 { 100. * (c[i] / c[i - k] - 1.) } else { c[i] - c[i - k] }).collect();
            let name = if sys == 4 { "ROC" } else { "Momentum" };
            plots::line(name, || format!("{name}({k})"), &v);
            plots::level(name, "Buy above, sell short below", 0., 0);
            plots::lag(1);
            (0..n).map(|i| if up(&v, i, 0.) { 1 } else if dn(&v, i, 0.) { -1 } else { 0 }).collect()
        }
    };
    let (mut out, mut cur): (Vec<Trade>, Option<Trade>) = (vec![], None);
    for i in from..to {
        let d = sig[i] as f64;
        if d == 0. || cur.as_ref().is_some_and(|t| t.dir == d) { continue; }
        if let Some(t) = cur.take() { out.push(fin(t, i + 1, x.o[i + 1], i, "Reversed by the opposite signal")); }
        cur = Some(mk(d, i + 1, x.o[i + 1], i, "open"));
    }
    mark_open(&mut out, cur, x, to);
    out
}

/// Katz & McCormick breakout + standard exit strategy (long only).
#[allow(clippy::too_many_arguments)]
fn katz(x: &Ctx, from: usize, to: usize, hl: bool, limit: bool, m: usize, sk: f64, tk: f64, hold: usize, cool: usize) -> Vec<Trade> {
    let atr = atr_mean(x, 50);
    let src: &[f64] = if hl { &x.h } else { &x.c };
    let mut out = vec![];
    let mut cur: Option<(Trade, f64, f64)> = None;
    let mut last_exit: Option<usize> = None;
    for t in m + 1..=to {
        if let Some((tr, st, tg)) = cur.take() {
            let e = tr.legs[0].i;
            let done = if t <= e { None } else if t >= e + hold { Some((x.o[t], "time exit · open of bar 21")) }
                else if x.o[t] <= st { Some((x.o[t], "stop (gap)")) } else if x.o[t] >= tg { Some((x.o[t], "target (gap)")) }
                else if x.l[t] <= st { Some((st, "stop")) } else if x.h[t] >= tg { Some((tg, "target")) } else { None };
            match done {
                Some((px, why)) => { out.push(fin(tr, t, px, t - 1, why)); last_exit = Some(t); }
                None => cur = Some((tr, st, tg)),
            }
        }
        if cur.is_some() || t < from || t >= to || !atr[t].is_finite() { continue; }
        let sig = src[t] > hi(&src[t - m..t]) && !(src[t - 1] > hi(&src[t - m..t - 1]));
        if !sig { continue; }
        let e = t + 1;
        if last_exit.is_some_and(|le| e < le + cool) { continue; }
        let px = if limit {
            let lim = (x.h[t] + x.l[t]) / 2.;
            if x.l[e] > lim { continue; }
            x.o[e].min(lim)
        } else { x.o[e] };
        cur = Some((mk(1., e, px, t, if limit { "limit" } else { "open" }), px - sk * atr[t], px + tk * atr[t]));
    }
    mark_open(&mut out, cur.map(|c| c.0), x, to);
    out
}

/// Ruggiero's coded OOPS (May 2002).
fn oops(x: &Ctx, from: usize, to: usize, gap: f64, ma: usize, pts: f64, hold: usize) -> Vec<Trade> {
    let atr3 = atr_mean(x, 3);
    let sm = sma(&x.c, ma);
    let mut out = vec![];
    let mut cur: Option<Trade> = None;
    for t in 1..to {
        let n = t + 1;
        // exit at the next open once BarsSinceEntry > hold (decided on this bar's close)
        if let Some(tr) = cur.take() {
            if t - tr.legs[0].i > hold { out.push(fin(tr, n, x.o[n], t, "BarsSinceEntry > hold · next open")); } else { cur = Some(tr); }
        }
        if t < from || !atr3[t].is_finite() || !sm[t].is_finite() { continue; }
        let up = x.o[n] > x.h[t] + gap * atr3[t] && x.c[t] > sm[t];
        let dn = x.o[n] < x.l[t] - gap * atr3[t] && x.c[t] < sm[t];
        let fill = if up { let sp = x.c[t] - pts; (x.l[n] <= sp).then(|| (-1., x.o[n].min(sp))) }
                   else if dn { let bp = x.c[t] + pts; (x.h[n] >= bp).then(|| (1., x.o[n].max(bp))) } else { None };
        if let Some((d, px)) = fill {
            match cur.take() {
                Some(tr) if tr.dir == d => { cur = Some(tr); }
                Some(tr) => { out.push(fin(tr, n, px, t, "reversed by opposite entry")); cur = Some(mk(d, n, px, t, "stop")); }
                None => cur = Some(mk(d, n, px, t, "stop")),
            }
        }
    }
    mark_open(&mut out, cur, x, to);
    out
}

/// Ruggiero buy-the-dip (May 2002).
fn dip(x: &Ctx, from: usize, to: usize, lb: usize, ent: f64, ext: f64, rl: usize) -> Vec<Trade> {
    let rng: Vec<f64> = (0..x.r.len()).map(|i| x.h[i] - x.l[i]).collect();
    let ar = sma(&rng, rl);
    let mut out = vec![];
    let mut cur: Option<Trade> = None;
    for t in lb..to {
        let n = t + 1;
        if !ar[t].is_finite() { continue; }
        let mx = (0..lb).map(|k| x.c[t - k] - x.c[t - k - 1]).fold(f64::NEG_INFINITY, f64::max);
        if let Some(tr) = cur.take() {
            let sp = x.o[n] - ext * ar[t];
            if mx > 0. && x.l[n] <= sp { out.push(fin(tr, n, sp.min(x.o[n]), t, "up close in look-back · open - 0.6 x range stop")); } else { cur = Some(tr); }
        } else if t >= from && mx < 0. {
            let bp = x.o[n] + ent * ar[t];
            if x.h[n] >= bp { cur = Some(mk(1., n, bp.max(x.o[n]), t, "stop")); }
        }
    }
    mark_open(&mut out, cur, x, to);
    out
}

/// 20-bar stop breakout filtered by the virtual system's net-profit change (Aug 2003).
fn feedback(x: &Ctx, from: usize, to: usize, n: usize, lb: usize, tick: f64, vcost: f64, eqma: usize, gate: bool) -> Vec<Trade> {
    let len = x.r.len();
    let hh: Vec<f64> = (0..len).map(|i| if i + 1 < n { f64::NAN } else { hi(&x.h[i + 1 - n..=i]) }).collect();
    let ll: Vec<f64> = (0..len).map(|i| if i + 1 < n { f64::NAN } else { lo(&x.l[i + 1 - n..=i]) }).collect();
    let (mut vdir, mut vpx, mut vnp) = (0i8, 0., 0.);
    let mut np = vec![0.; len];
    let mut out = vec![];
    let mut cur: Option<Trade> = None;
    // which stop fills first when both are touched on a bar: the one nearer the open
    let both = |t: usize, bs: f64, ss: f64| if (bs - x.o[t]).abs() <= (x.o[t] - ss).abs() { 1i8 } else { -1 };
    for t in n..=to {
        let (bs, ss) = (hh[t - 1] + x.dollars(t, tick), ll[t - 1] - x.dollars(t, tick));
        let (hb, hs) = (x.h[t] >= bs, x.l[t] <= ss);
        let held = vdir; // the virtual position at the open
        // virtual always-in system
        let vfill = match vdir {
            1 if hs => Some(-1i8), -1 if hb => Some(1), 0 if hb && hs => Some(both(t, bs, ss)), 0 if hb => Some(1), 0 if hs => Some(-1), _ => None };
        if let Some(d) = vfill {
            let px = if d == 1 { x.o[t].max(bs) } else { x.o[t].min(ss) };
            if vdir != 0 { vnp += vdir as f64 * (px - vpx) - vcost; }
            vdir = d; vpx = px;
        }
        np[t] = vnp;
        // real system: filter from the previous bar's close
        let f = t >= from && if eqma > 0 {
            t - 1 >= n + eqma && np[t - 1] > np[t - eqma..t].iter().sum::<f64>() / eqma as f64
        } else { t - 1 >= lb + n && np[t - 1] < np[t - 1 - lb] };
        // p.448: equity above its average = hold what the system holds, else hold cash
        if eqma > 0 && !gate {
            if !f { if let Some(tr) = cur.take() { out.push(fin(tr, t, x.o[t], t - 1, "equity below its average")); } }
            else if cur.is_none() && ((held == 1 && x.o[t] > ss) || (held == -1 && x.o[t] < bs)) { cur = Some(mk(f64::from(held), t, x.o[t], t - 1, "open")); }
        }
        match cur.take() {
            Some(tr) if tr.dir > 0. && hs => {
                let px = x.o[t].min(ss);
                out.push(fin(tr, t, px, t - 1, "20-bar low stop"));
                if f { cur = Some(mk(-1., t, px, t - 1, "stop")); }
            }
            Some(tr) if tr.dir < 0. && hb => {
                let px = x.o[t].max(bs);
                out.push(fin(tr, t, px, t - 1, "20-bar high stop"));
                if f { cur = Some(mk(1., t, px, t - 1, "stop")); }
            }
            Some(tr) => cur = Some(tr),
            None if f => {
                let d = if hb && hs { both(t, bs, ss) } else if hb { 1 } else if hs { -1 } else { 0 };
                if d == 1 { cur = Some(mk(1., t, x.o[t].max(bs), t - 1, "stop")); }
                if d == -1 { cur = Some(mk(-1., t, x.o[t].min(ss), t - 1, "stop")); }
            }
            None => {}
        }
    }
    mark_open(&mut out, cur, x, to);
    out
}

/// Connors VIX Reversal 9 (Futures, June 2002).
fn cvr9(x: &Ctx, from: usize, to: usize, n: usize, rn: usize, hold: usize) -> Option<Vec<Trade>> {
    let (past, v) = super::history(x, &["VIX.Close", "VIX.Open", "VIX.High", "VIX.Low"])?; // R4 #933
    let (vc, vo, vh, vl) = (&v[0], &v[1], &v[2], &v[3]);
    let mut out = vec![];
    let mut busy_until = 0usize;
    for t in n.max(rn)..past + to {
        if t < busy_until { continue; }
        let w = t + 1 - n;
        if !(vo[t].is_finite() && vo[t - 1].is_finite() && vh[w..=t].iter().all(|v| v.is_finite()) && vl[w..=t].iter().all(|v| v.is_finite())) { continue; }
        let r = |k: usize| vh[k] - vl[k];
        if !(1..rn).all(|k| vh[t - k].is_finite() && r(t) > r(t - k)) { continue; }
        let buy = vh[t] >= hi(&vh[w..=t]) && vc[t] < vo[t] && vc[t - 1] > vo[t - 1];
        let sell = vl[t] <= lo(&vl[w..=t]) && vc[t] > vo[t] && vc[t - 1] < vo[t - 1];
        let d = if buy { 1. } else if sell { -1. } else { continue };
        if t < past + from { busy_until = t + hold; continue; } // R4 #926 / #930: held from before the window, not entered
        let i = t - past;
        let tr = mk(d, i, x.c[i], i, "close");
        let e = i + hold;
        if e > to { mark_open(&mut out, Some(tr), x, to); break; }
        out.push(fin(tr, e, x.c[e], e, "close 3 days after entry"));
        busy_until = past + e;
    }
    Some(out)
}

/// Buy intraday weakness below the open (Feb 2002, row 4).
fn zg(x: &Ctx, from: usize, to: usize, k: f64, n: usize, hold: usize) -> Vec<Trade> {
    let mut out = vec![];
    let mut t = from.max(n);
    while t <= to {
        let ar = (t - n..t).map(|i| x.h[i] - x.l[i]).sum::<f64>() / n as f64;
        let lvl = x.o[t] - k * ar;
        if x.l[t] <= lvl {
            let tr = mk(1., t, x.o[t].min(lvl), t, "limit");
            let e = t + hold;
            if e > to { mark_open(&mut out, Some(tr), x, to); break; }
            out.push(fin(tr, e, x.o[e], e - 1, "fifth open after entry"));
            t = e; // the exit bar may start the next trade
            continue;
        }
        t += 1;
    }
    out
}

/// Fitschen's standard-deviation expansion system (Jan 2002 sidebar).
#[allow(clippy::too_many_arguments)]
fn fitschen(x: &Ctx, from: usize, to: usize, sdlen: usize, n: usize, full: bool, sk: f64, skipwed: bool) -> Vec<Trade> {
    let sd = stdev_pop(&x.c, sdlen);
    let mut out = vec![];
    let mut cur: Option<(Trade, f64)> = None; // trade, SD at signal
    for t in (sdlen + n).max(2)..to {
        let nx = t + 1;
        if !sd[t - n].is_finite() { continue; }
        let rising = sd[t] > sd[t - n];
        if let Some((tr, s0)) = cur.take() {
            let e = tr.avg_px();
            let stop = full && (if tr.dir > 0. { x.c[t] < e - sk * s0 } else { x.c[t] > e + sk * s0 });
            if sd[t] < sd[t - n] { out.push(fin(tr, nx, x.o[nx], t, "SD below its value N bars ago · next open")); }
            else if stop { out.push(fin(tr, nx, x.o[nx], t, "close beyond 1.5 SD stop · next open")); }
            else { cur = Some((tr, s0)); }
        }
        if t < from || !rising { continue; }
        let mut d = if x.c[t] > x.c[t - n] { 1. } else if x.c[t] < x.c[t - n] { -1. } else { 0. };
        if full {
            let pull = if d > 0. { x.c[t] < x.c[t - 1] } else { x.c[t] > x.c[t - 1] };
            let volf = sd[t] > (sd[t] + sd[t - 1] + sd[t - 2]) / 3.;
            if !pull || !volf || (skipwed && weekday(&x.r[t].date) == 2) { d = 0.; }
        }
        if d == 0. { continue; }
        match cur.take() {
            Some((tr, s0)) if tr.dir == d => cur = Some((tr, s0)),
            Some((tr, _)) => { out.push(fin(tr, nx, x.o[nx], t, "reversed by opposite entry")); cur = Some((mk(d, nx, x.o[nx], t, "open"), sd[t])); }
            None => cur = Some((mk(d, nx, x.o[nx], t, "open"), sd[t])),
        }
    }
    mark_open(&mut out, cur.map(|c| c.0), x, to);
    out
}

/// Matoba's MACD with smoothing factors; mode 0 = always one unit, 1 = RSI size, 2 = %D size.
fn matoba(x: &Ctx, from: usize, to: usize, s1: f64, s2: f64, mode: u8, ol: usize) -> Vec<Trade> {
    let len = x.r.len();
    let pr: Vec<f64> = (0..len).map(|i| (x.h[i] + x.l[i] + x.c[i]) / 3.).collect();
    let ema = |s: f64| { let mut v = vec![0.; len]; for i in 0..len { v[i] = if i == 0 { pr[0] } else { s * pr[i] + (1. - s) * v[i - 1] }; } v };
    let (e1, e2) = (ema(s1), ema(s2));
    let macd: Vec<f64> = (0..len).map(|i| e1[i] - e2[i]).collect();
    let mut out = vec![];
    if mode == 0 {
        let mut cur: Option<Trade> = None;
        for t in from.max(1)..=to {
            let d = if macd[t] > 0. { 1. } else if macd[t] < 0. { -1. } else { 0. };
            if d == 0. || cur.as_ref().is_some_and(|c| c.dir == d) { continue; }
            if let Some(tr) = cur.take() { out.push(fin(tr, t, x.c[t], t, "MACD sign change · close")); }
            if t < to { cur = Some(mk(d, t, x.c[t], t, "close")); }
        }
        mark_open(&mut out, cur, x, to);
        return out;
    }
    let osc: Vec<f64> = if mode == 1 { rsi(&x.c, ol) } else {
        let k: Vec<f64> = (0..len).map(|i| if i + 1 < ol { f64::NAN } else {
            let (h, l) = (hi(&x.h[i + 1 - ol..=i]), lo(&x.l[i + 1 - ol..=i])); if h > l { 100. * (x.c[i] - l) / (h - l) } else { 50. } }).collect();
        sma(&k, 3)
    };
    for t in from.max(1)..to {
        let d = if macd[t] > 0. { 1. } else if macd[t] < 0. { -1. } else { 0. };
        if d == 0. || !osc[t].is_finite() { continue; }
        let w = (100. - (osc[t] * 2. - 100.).abs()) / 100.;
        if w <= 0. { continue; }
        let mut tr = mk(d, t, x.c[t], t, "close");
        tr.legs[0].w = w;
        out.push(fin(tr, t + 1, x.c[t + 1], t + 1, "re-sized at the close"));
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn katz_exit_order() {
        let mut r = rows(58);
        (r[55].high, r[55].close) = (105., 105.);
        (r[56].open, r[56].high, r[56].low, r[56].close) = (105., 106., 104., 105.);
        let exit = |o: f64, h: f64, l: f64| {
            let mut r = r.clone();
            (r[57].open, r[57].high, r[57].low, r[57].close) = (o, h, l, o);
            let t = katz(&crate::connors::Ctx::new(&r, &r, &[]), 0, 57, false, false, 5, 1.0, 1.0, 20, 0);
            (t[0].reason.clone(), t[0].exit_px)
        };
        let (why, px) = exit(105., 120., 90.); // open between, both inside the range: the stop
        assert!(why == "stop" && px < 105.);
        let (why, px) = exit(112., 120., 90.); // open past the target: there, before the stop
        assert!(why == "target (gap)" && px == 112.);
        assert_eq!(exit(92., 120., 90.), ("stop (gap)".to_string(), 92.));
    }
    use super::*;
    use crate::Row;
    fn rows(n: usize) -> Vec<Row> {
        (0..n).map(|i| Row { ticker: "T".into(), date: format!("{:04}-{:02}-{:02}", 2000 + i / 300, 1 + (i / 25) % 12, 1 + i % 25), open: 100., high: 101., low: 99., close: 100., volume: None }).collect()
    }
    /// Lane K1 (#629): a buy the day before a report on rising volume and a lower close, stopped out from the fifth day after entry.
    #[test]
    fn rg_reportday_enters_on_the_report_morning_and_stops_from_the_fifth_day() {
        let mut r = rows(40);
        r.iter_mut().for_each(|q| q.volume = Some(10.));
        r[25].volume = Some(20.); r[25].close = 99.;
        r[31].low = 97.;
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert("EMPSIT".into(), (0..40).map(|i| if i < 26 { 1. } else { 2. }).collect()); // report on bar 26
        let t = rg_reportday(&x, 0, 39, false);
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].i, t[0].exit_i, t[0].exit_px), (26, 31, 99. - 0.03125));
        assert_eq!(rg_reportday(&x, 0, 39, true).len(), 0); // bar 26 has no high volume
    }
    /// Lane K1: both Feb 2001 report-day rules. Reports on bars 5 (range 8) and 10 (range 4, close low in its range and below the
    /// close two bars before), so the day-0 average is 6 and the stop for bar 11 is 97 - 6; day 1 averages bars 6 and 11 (3, 6).
    #[test]
    fn rg_report_day_stochastic_and_monster_turn() {
        fn ctx(n: usize, reports: &[usize], edit: &dyn Fn(&mut Vec<Row>), run: &dyn Fn(&Ctx) -> Vec<Trade>) -> Vec<(f64, usize, usize, f64)> {
            let mut r = rows(n);
            edit(&mut r);
            let mut x = Ctx::new(&r, &r, &[]);
            x.extra.insert("EMPSIT".into(), (0..n).map(|i| match reports.iter().filter(|&&d| d <= i).count() { 0 => f64::NAN, k => k as f64 }).collect());
            run(&x).iter().map(|t| (t.dir, t.legs[0].i, t.exit_i, t.exit_px)).collect()
        }
        let base = |r: &mut Vec<Row>| {
            (r[5].low, r[6].low) = (93., 98.);
            (r[10].low, r[10].close, r[11].low) = (97., 98., 95.);
        };
        let stoch = |hold| move |x: &Ctx| rg_rstoch(x, 0, 19, hold);
        let turn = |x: &Ctx| rg_monster(x, 0, 19, false);
        // one-day stochastic: long below 0.50, short above, nothing at exactly 0.50; exit at the open after `hold` sessions
        assert_eq!(ctx(20, &[10], &base, &stoch(3)), [(1.0, 11, 14, 100.)]);
        assert_eq!(ctx(20, &[10], &base, &stoch(5)), [(1.0, 11, 16, 100.)]);
        assert_eq!(ctx(20, &[10], &|r| r[10].close = 100.5, &stoch(3)), [(-1.0, 11, 14, 100.)]);
        assert!(ctx(20, &[10], &|_| {}, &stoch(3)).is_empty());
        // monster turn: filled at the stop level, not at the low
        assert_eq!(ctx(20, &[5, 10], &|r| { base(r); r[12].low = 90.; }, &turn), [(1.0, 11, 12, 90.5)]);
        // gap through the stop: filled at the open
        assert_eq!(ctx(20, &[5, 10], &|r| { base(r); (r[12].open, r[12].low) = (89., 88.); }, &turn), [(1.0, 11, 12, 89.)]);
        // the stop already works on the entry day
        assert_eq!(ctx(20, &[5, 10], &|r| { base(r); r[11].low = 90.; }, &turn), [(1.0, 11, 11, 91.)]);
        // a close not below the close two bars before: no trade
        assert!(ctx(20, &[10], &|_| {}, &turn).is_empty());
        // February (bars 25-49) and March (bars 50-74) entries are dropped only with the filter on
        for d in [30, 55] {
            let low = |r: &mut Vec<Row>| r[d].close = 99.5;
            assert_eq!(ctx(80, &[d], &low, &|x| rg_monster(x, 0, 79, false)).len(), 1);
            assert!(ctx(80, &[d], &low, &|x| rg_monster(x, 0, 79, true)).is_empty());
        }
    }
    #[test]
    fn rg_reportday_short_reversal_gap_stop_and_series_end() {
        let feed = |edit: &dyn Fn(&mut Vec<Row>), reports: &[usize], end: usize| {
            let mut r = rows(50);
            r.iter_mut().for_each(|q| q.volume = Some(10.));
            edit(&mut r);
            let mut x = Ctx::new(&r, &r, &[]);
            x.extra.insert("EMPSIT".into(), (0..50).map(|i| if i >= end { f64::NAN } else { reports.iter().filter(|&&d| d <= i).count() as f64 }).collect());
            rg_reportday(&x, 0, 49, false).iter().map(|t| (t.dir, t.legs[0].i, t.exit_i, t.exit_px)).collect::<Vec<_>>()
        };
        let up = |r: &mut Vec<Row>| { r[25].volume = Some(20.); r[25].close = 101.; };
        // short on the report morning, then a gap above the stop: filled at the open
        let t = feed(&|r| { up(r); r[31].open = 105.; r[31].high = 106.; }, &[26], 50);
        assert_eq!(t, vec![(-1.0, 26, 31, 105.)]);
        // an opposite signal reverses at the open
        let t = feed(&|r| { up(r); r[28].volume = Some(30.); r[28].close = 98.; }, &[26, 29], 50);
        assert_eq!((t[0].0, t[0].1, t[0].2), (-1.0, 26, 29));
        assert_eq!((t[1].0, t[1].1), (1.0, 29));
        // no release after the series ends
        assert!(feed(&up, &[26], 20).is_empty());
    }
    /// Lane M3: Ruggiero's COT rule on 14 hand-made weeks of 5 bars (2001-01-01 is a Monday).
    #[test]
    fn rg_cot_buys_at_the_next_weekly_open_when_cotval_is_high_and_exits_when_low() {
        let n = 5 * 14;
        let r: Vec<Row> = (0..n).map(|i| { let d = 7 * (i / 5) + i % 5; // days after 2001-01-01
            let (m, dd) = match d { 0..=30 => (1, d + 1), 31..=58 => (2, d - 30), 59..=89 => (3, d - 58), _ => (4, d - 89) };
            let c = if i / 5 == 5 { 90. } else { 100. + (i / 5) as f64 };
            Row { ticker: "T".into(), date: format!("2001-{m:02}-{dd:02}"), open: c, high: c + 1., low: c - 1., close: c, volume: None } }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        // commercial net: 0,10,20,30 then 100 (a new high, COTVal 1.0) in weeks 4..8, then 0 (COTVal 0) from week 9
        let net: Vec<f64> = (0..14).map(|w| match w { 0..=3 => 10. * w as f64, 4..=8 => 100., _ => 0. }).collect();
        x.extra.insert("COT_138741.CommLong".into(), (0..n).map(|i| net[i / 5]).collect());
        x.extra.insert("COT_138741.CommShort".into(), vec![0.; n]);
        let t = rg_cot(&x, 0, n - 1, 4, 0.8, 0.4, 3);
        // week 5 closes at 90 < the close three weeks back (week 2: 102): signal on its last bar, buy at the open of week 6
        assert_eq!(t.len(), 1);
        assert_eq!(t[0].legs[0].i, 30);
        assert_eq!(t[0].exit_i, 50); // COTVal 0 at the end of week 9 (net 100,100,100,0): exit at the open of week 10
        assert!(rg_cot(&Ctx::new(&r, &r, &[]), 0, n - 1, 4, 0.8, 0.4, 3).is_empty());
    }
    /// Lane M3 reference feed: `COT_DUMP=out COT_SP=&SP.csv COT_FILE=COT_138741.csv cargo test --release cot_dump -- --ignored`
    #[test]
    #[ignore]
    fn cot_dump() {
        let (Ok(out), Ok(sp), Ok(cf)) = (std::env::var("COT_DUMP"), std::env::var("COT_SP"), std::env::var("COT_FILE")) else { return };
        let q = |s: &str| s.trim_matches('"').to_string();
        let rows: Vec<Row> = std::fs::read_to_string(sp).unwrap().lines().skip(1).filter_map(|l| { let f: Vec<&str> = l.split(',').collect();
            Some(Row { ticker: "&SP".into(), date: q(f[0]), open: q(f[3]).parse().ok()?, high: q(f[4]).parse().ok()?, low: q(f[5]).parse().ok()?, close: q(f[6]).parse().ok()?, volume: None }) }).collect();
        let (mut l, mut s): (BTreeMap<String, f64>, BTreeMap<String, f64>) = Default::default();
        for line in std::fs::read_to_string(cf).unwrap().lines().skip(1) { let f: Vec<&str> = line.split(',').collect();
            if f[1].is_empty() { continue; } l.insert(f[1].into(), f[4].parse().unwrap()); s.insert(f[1].into(), f[5].parse().unwrap()); }
        for k in ["COT_138741.CommLong", "COT_138741.CommShort"] { crate::release::mark(k); }
        let mut x = Ctx::new(&rows, &rows, &[]);
        x.extra.insert("COT_138741.CommLong".into(), crate::release::column("COT_138741.CommLong", rows.iter().map(|r| r.date.as_str()), &l));
        x.extra.insert("COT_138741.CommShort".into(), crate::release::column("COT_138741.CommShort", rows.iter().map(|r| r.date.as_str()), &s));
        let (a, b) = (rows.partition_point(|r| r.date.as_str() < "1992-10-06"), rows.partition_point(|r| r.date.as_str() <= std::env::var("COT_END").unwrap_or("1995-07-31".into()).as_str()) - 1);
        let t = rg_cot(&x, a, b, 50, 0.8, 0.4, 3);
        let mut o = String::new();
        for z in &t { o += &format!("{}\t{}\t{}\t{}\t{}\n", rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.open); }
        std::fs::write(out, o).unwrap();
    }
    #[test]
    fn dip_buys_after_two_down_closes_on_open_plus_point4_range() {
        let mut r = rows(20);
        r[9].close = 99.5; r[10].close = 99.;            // two down closes ending bar 10
        r[11].open = 99.; r[11].high = 101.;             // stop = 99 + 0.4*2 = 99.8
        r[11].close = 100.5;                              // up close -> exit order for bar 12
        r[12].open = 100.; r[12].low = 98.;               // exit stop = 100 - 1.2 = 98.8
        let x = Ctx::new(&r, &r, &[]);
        let ts = dip(&x, 0, 19, 2, 0.4, 0.6, 3);
        assert_eq!(ts.len(), 1);
        assert_eq!(ts[0].legs[0].i, 11); assert!((ts[0].legs[0].px - 99.8).abs() < 1e-9);
        assert_eq!(ts[0].exit_i, 12); assert!((ts[0].exit_px - 98.8).abs() < 1e-9);
    }
    #[test]
    fn oops_sells_close_minus_two_after_gap_up_and_exits_after_hold() {
        let mut r = rows(40);
        for (i, row) in r.iter_mut().enumerate() { row.close = 100. + i as f64 * 0.1; row.open = row.close; row.high = row.close + 1.; row.low = row.close - 1.; }
        // bar 20 signal: next open gaps above high, close above its 10-day MA (rising series)
        r[21].open = r[20].high + 1.; r[21].low = r[20].close - 3.;
        let x = Ctx::new(&r, &r, &[]);
        let ts = oops(&x, 0, 39, 0.02, 10, 2., 2);
        let t = &ts[0];
        assert_eq!(t.dir, -1.); assert_eq!(t.legs[0].i, 21); assert!((t.legs[0].px - (r[20].close - 2.)).abs() < 1e-9);
        assert_eq!(t.exit_i, 25); assert_eq!(t.exit_px, r[25].open);
    }
    #[test]
    fn oops_default_offset_is_two_ticks_and_points_are_an_spx_only_option() {
        // decision #233: 'Close - 2 points stop' = 2 ticks of the instrument (0.01 here)
        let mut r = rows(40);
        for (i, row) in r.iter_mut().enumerate() { row.close = 100. + i as f64 * 0.1; row.open = row.close; row.high = row.close + 1.; row.low = row.close - 1.; }
        r[21].open = r[20].high + 1.; r[21].low = r[20].close - 3.;
        let x = Ctx::new(&r, &r, &[]);
        let t = &run("ftm_rg_oops", &x, 0, 39, &Params::new()).unwrap()[0];
        assert_eq!((t.dir, t.legs[0].i), (-1., 21)); assert!((t.legs[0].px - (r[20].close - 0.02)).abs() < 1e-9);
        let pts = Params::from([("mode".to_string(), 1.)]);
        assert!((run("ftm_rg_oops", &x, 0, 39, &pts).unwrap()[0].legs[0].px - (r[20].close - 2.)).abs() < 1e-9);
        assert!(home("ftm_rg_oops", "SPY", &pts).is_some() && home("ftm_rg_oops", "SPX", &pts).is_none() && home("ftm_rg_oops", "SPY", &Params::new()).is_none());
    }
    #[test]
    fn carr_systems_are_always_in_and_reverse_at_the_next_open() {
        let mut r = rows(400);
        for (i, row) in r.iter_mut().enumerate() { let v = 100. + (i as f64 / 9.).sin() * 8.; row.close = v; row.open = v - 0.3; row.high = v + 1.; row.low = v - 1.; }
        let x = Ctx::new(&r, &r, &[]);
        for (sys, id) in ["ftm_carr_macd", "ftm_carr_mom", "ftm_carr_rsi", "ftm_carr_roc", "ftm_carr_stoch"].iter().enumerate() {
            let t = run(id, &x, 0, 399, &Params::new()).unwrap();
            assert!(!t.is_empty() || sys == 4, "{id}");
            for w in t.windows(2) { assert_eq!((w[0].exit_i, w[0].exit_px, -w[0].dir), (w[1].legs[0].i, w[1].legs[0].px, w[1].dir)); }
            for z in &t { assert_eq!(z.legs[0].px, r[z.legs[0].i].open); if !z.open { assert_eq!(z.signal_i + 1, z.exit_i); } }
        }
    }
    #[test]
    fn catalogue_ids_unique_and_live_have_params() {
        let c = catalogue();
        let mut ids: Vec<_> = c.iter().map(|d| d.id).collect(); ids.sort(); ids.dedup();
        assert_eq!(ids.len(), c.len());
        for d in c.iter().filter(|d| d.status == Status::Live) { assert!(params(d.id).is_some(), "{}", d.id); assert!(family_of(d.id).is_some()); }
    }
}

// Instrument admission: Futures Magazine 2026-10-25 block, moved from instrument_policy.rs on 31 Oct 2026 (lane ST).
// Admission only for the module REVIEWED lists (authors/futuresmag/admission/SOURCE-CONTRACT.md); kept in one block to merge.
// Runs on actual indices, ETFs and stocks, US and India (index_etf_or_stock, nifty50 basket, declared application).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| (def.book=="ftm" && crate::books::ftm::reviewed(def.id)) || (def.book=="ftm2" && crate::books::ftm2::reviewed(def.id)),
    label: "Futures Magazine authors tested these systems on futures portfolios or US stocks; runs on indices, ETFs and single stocks (US and India; US calendar and VIX rules use the market's own index and volatility index) are a declared application, one unit per trade.",
    basis: "Futures Magazine 2001-2005 articles (PDF copies in Books/Futures Magazine)",
};

/// Lane PF (F1C list item 4): Ruggiero's silver / 10-year T-note model (200205 p.59) on &ZN with &SI as the second market.
/// Signal on the close of bar i, fill at the open of i+1 (TradeStation "at open" = next bar); stop and reverse.
/// Ruggiero's COT commercials model (FM April 2002 p.59, lane M3): weekly bars of the daily context, NetCom from the staged
/// COT_138741 commercial long and short (extra series released on or after their ReleaseDate), orders at the next weekly open.
fn rg_cot(x: &Ctx, from: usize, to: usize, lb: usize, lev: f64, xit: f64, back: usize) -> Vec<Trade> {
    let (Some(cl), Some(cs)) = (x.extra.get("COT_138741.CommLong"), x.extra.get("COT_138741.CommShort")) else { return vec![] };
    let mut ends = vec![]; // last daily bar of each Monday-based week that is followed by another bar
    for i in 1..=to { if (days(&x.r[i].date) + 3).div_euclid(7) != (days(&x.r[i - 1].date) + 3).div_euclid(7) { ends.push(i - 1); } }
    let nc: Vec<f64> = ends.iter().map(|&i| cl[i] - cs[i]).collect(); // NaN until a row is released
    let (mut out, mut cur) = (vec![], None::<(usize, f64)>);
    for (w, &li) in ends.iter().enumerate() {
        let j = li + 1;
        if j < from || w + 1 < lb { continue; }
        let win = &nc[w + 1 - lb..=w];
        if win.iter().any(|v| !v.is_finite()) { continue; }
        let (hi, lo) = (win.iter().cloned().fold(f64::MIN, f64::max), win.iter().cloned().fold(f64::MAX, f64::min));
        if hi <= lo { continue; }
        let v = (nc[w] - lo) / (hi - lo);
        match cur {
            None if v > lev && w >= back && x.c[li] < x.c[ends[w - back]] => cur = Some((j, x.o[j])),
            Some((e, ep)) if v < xit => { out.push(super::rbtie::mk(1., e, ep, "open", j, x.o[j], "COTVal below the exit level", false, li)); cur = None; }
            _ => {}
        }
    }
    if let Some((e, ep)) = cur { out.push(super::rbtie::mk(1., e, ep, "open", to, x.c[to], "open", true, to)); }
    out
}

/// R4 #629: EMPSIT.csv is release-keyed, so each bar carries the latest report date; a change on the next bar = report before it.
fn rg_reportday(x: &Ctx, from: usize, to: usize, after: bool) -> Vec<Trade> {
    let Some(rel) = x.series("EMPSIT") else { return vec![] };
    let vol: Vec<f64> = x.r.iter().map(|r| r.volume.unwrap_or(f64::NAN)).collect();
    let (mut out, mut cur, mut pend) = (vec![], None::<(f64, usize, f64)>, 0.0);
    for i in from..=to {
        if pend != 0.0 && cur.map_or(true, |c| c.0 != pend) {
            if let Some((d, e, ep)) = cur.take() { out.push(super::rbtie::mk(d, e, ep, "open", i, x.o[i], "reverse at the open", false, i - 1)); }
            cur = Some((pend, i, x.o[i]));
        }
        pend = 0.0;
        if let Some((d, e, ep)) = cur {
            if i > e + 4 {
                let lv = if d > 0.0 { x.l[i - 1] - 0.03125 } else { x.h[i - 1] + 0.03125 };
                if if d > 0.0 { x.l[i] <= lv } else { x.h[i] >= lv } {
                    let px = if d > 0.0 { x.o[i].min(lv) } else { x.o[i].max(lv) };
                    out.push(super::rbtie::mk(d, e, ep, "open", i, px, "stop", false, i - 1));
                    cur = None;
                }
            }
        }
        if i == to { break; }
        let j = if after { i } else { i + 1 }; // the bar that must be the first one to carry a new report
        if i < 19 || !rel[j].is_finite() || rel[j] == rel[j - 1] { continue; } // NaN before: the first release counts
        if vol[i] > mean(&vol[i - 19..=i]) { pend = if x.c[i] < x.c[i - 5] { 1.0 } else if x.c[i] > x.c[i - 5] { -1.0 } else { 0.0 }; }
    }
    if let Some((d, e, ep)) = cur { out.push(super::rbtie::mk(d, e, ep, "open", to, x.c[to], "open", true, to)); }
    out
}

/// The first bar carrying a new EMPSIT release date is the report day.
fn report_day(rel: &[f64], i: usize) -> bool { i > 0 && rel[i].is_finite() && rel[i] != rel[i - 1] }

/// FM Feb 2001 p.56: after a report day, buy the next open if the day closed in the lower half of its range, sell short if in the upper.
fn rg_rstoch(x: &Ctx, from: usize, to: usize, hold: usize) -> Vec<Trade> {
    let Some(rel) = x.series("EMPSIT") else { return vec![] };
    let (mut out, mut free) = (vec![], from);
    for i in from..to {
        let range = x.h[i] - x.l[i];
        if i < free || !report_day(&rel, i) || range <= 0.0 { continue; }
        let s = (x.c[i] - x.l[i]) / range;
        let d = if s < 0.5 { 1.0 } else if s > 0.5 { -1.0 } else { continue };
        let (e, k) = (i + 1, i + 1 + hold);
        let (xi, px, open) = if k <= to { (k, x.o[k], false) } else { (to, x.c[to], true) };
        out.push(super::rbtie::mk(d, e, x.o[e], "open", xi, px, if open { "open" } else { "held three days" }, open, if open { to } else { xi - 1 }));
        free = xi;
    }
    out
}

/// FM Feb 2001 p.57: long only after a report day that closed below the close two days before; the stop for each next day is the
/// day's low minus the average range of past days with the same count of sessions since a report (report day = 0, counts 0-25).
fn rg_monster(x: &Ctx, from: usize, to: usize, febmar: bool) -> Vec<Trade> {
    let Some(rel) = x.series("EMPSIT") else { return vec![] };
    let (mut sum, mut n, mut since, mut ave) = ([0.0; 26], [0usize; 26], None::<usize>, f64::NAN);
    let (mut out, mut cur, mut pend, mut stop) = (vec![], None::<(usize, f64)>, false, f64::NAN);
    for i in 0..=to {
        if pend { cur = Some((i, x.o[i])); pend = false; }
        if let Some((e, ep)) = cur {
            if x.l[i] <= stop {
                out.push(super::rbtie::mk(1.0, e, ep, "open", i, x.o[i].min(stop), "stop", false, i - 1));
                cur = None;
            }
        }
        let report = report_day(&rel, i);
        since = if report { Some(0) } else { since.map(|s| s + 1) };
        if let Some(s) = since.filter(|&s| s <= 25) {
            sum[s] += x.h[i] - x.l[i];
            n[s] += 1;
            ave = sum[s] / n[s] as f64;
        }
        stop = x.l[i] - ave;
        if i < to && i + 1 >= from && i >= 2 && cur.is_none() && report && x.c[i] < x.c[i - 2] {
            pend = !(febmar && matches!(&x.r[i + 1].date[5..7], "02" | "03"));
        }
    }
    if let Some((e, ep)) = cur { out.push(super::rbtie::mk(1.0, e, ep, "open", to, x.c[to], "open", true, to)); }
    out
}

fn rg_silver_note(x: &Ctx, from: usize, to: usize, a: usize, b: usize) -> Vec<Trade> {
    let Some(m) = crate::futures::MARKETS.iter().find(|m| m.sym == "&SI") else { return vec![] };
    let Some(rows) = crate::books::rotation::PRELOADED.get().and_then(|d| d.get(&crate::futures::ticker(m))) else { return vec![] };
    let s = crate::second::align("&SI", x.r, rows);
    let (sc, sa) = (s.exact(crate::second::Field::C), s.own(|r| sma(&r.iter().map(|q| q.close).collect::<Vec<_>>(), b)));
    let ta = sma(&x.c, a);
    let (mut out, mut cur, mut pend) = (vec![], None::<(f64, usize, f64)>, 0i8);
    for i in from..=to {
        if pend != 0 {
            if let Some((d, e, ep)) = cur.take() { out.push(super::rbtie::mk(d, e, ep, "open", i, x.o[i], "reverse at the open", false, i - 1)); }
            cur = Some((pend as f64, i, x.o[i]));
            pend = 0;
        }
        if i == to { break; }
        let want = if x.c[i] > ta[i] && sc[i] > sa[i] { -1 } else if x.c[i] < ta[i] && sc[i] < sa[i] { 1 } else { 0 };
        if want != 0 && cur.map_or(0, |c| c.0 as i8) != want { pend = want; }
    }
    if let Some((d, e, ep)) = cur { out.push(super::rbtie::mk(d, e, ep, "open", to, x.c[to], "open", true, to)); }
    out
}
