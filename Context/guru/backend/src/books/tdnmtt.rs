//! Thomas R. DeMark, *New Market Timing Techniques* (Wiley, 1997). Book id `tdnmtt`.
//! Source copy: Book-to-rust/Books/Thomas DeMark/ (image scan, 186 two-page spreads; spread n = printed pages ~2n-30, 2n-29).
//! Transcription, verification and README: library/tdnmtt/.
//!
//! Live: TD Sequential and TD Combo (I, II) with DeMark's own profit level and stop loss (Ch 2 p.102-103,
//! Ch 3 p.130-131), and TD Trap with the book's same-day close exit (Fig 6.18). Sequential/Combo engine lives in
//! `tdnsta` (shared, mirrored prices for sells).
use super::tdnsta::{run_countdown, Bars, Cfg, ExitCfg, Ver};
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "tdnmtt";
// Admitted 2026-10-24 (authors/demark/admission/SOURCE-CONTRACT.md): complete rules with independent US/India ledgers.
// tdnmtt_pressure stays off REVIEWED: five open choices, one more than allowed (R4 #468a, #1085).
pub const REVIEWED: &[&str] = &["tdnmtt_seq_long", "tdnmtt_seq_short", "tdnmtt_combo1_long", "tdnmtt_combo1_short", "tdnmtt_combo2_long", "tdnmtt_combo2_short",
    "tdnmtt_plurality", "tdnmtt_tdst", "tdnmtt_tdt", "tdnmtt_pivot", "tdnmtt_tdma1", "tdnmtt_tdma2", "tdnmtt_tj", "tdnmtt_carrie", "tdnmtt_meghan", "tdnmtt_rocke",
    "tdnmtt_spring_lv_pr", "tdnmtt_lv", "tdnmtt_point_reversal",
    "tdnmtt_roc", "tdnmtt_rei", "tdnmtt_demarker",
    "tdnmtt_fib_intraday", "tdnmtt_double_point", "tdnmtt_channels", "tdnmtt_double_range", "tdnmtt_range_break", "tdnmtt_level10",
    "tdnmtt_rel_retrace", "tdnmtt_abs_retrace"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

fn d(id: &'static str, name: &'static str, group: &'static str, dir: &'static str, status: Status,
     rules: &'static [&'static str], notes: &'static str) -> StrategyDef {
    StrategyDef { id, name, group, session: 0, dir, status, needs_volume: false, needs_vix: false,
        needs_series: &[], book: BOOK, rules, notes, claim: None }
}

const SETUP: &str = "F|Setup (p.43-44, 120): \"the first day of a buy Setup series must be initialized by requiring that the previous trading day's closing price be greater than or equal to the close four trading days before that trading day\"; then \"at least nine consecutive closes less than the close four trading days earlier\" (sell mirrored); exec 10: \"not equal\" (an equal close interrupts). The setup \"continues for as long as the series of consecutive price relationships continue\" (p.121).";
const CANCEL: &str = "F|Cancellation (exec 5-7, p.92-93, 124-125): CaHTH - \"a closing price ... above the highest true high recorded during the entire buy Setup period\" (sell: close below the lowest true low) cancels \"anytime after the commencement of Setup until the day Countdown has been completed\"; Reverse - \"a buy Setup would be canceled if a sell Setup is formed prior to completion of the buy Countdown\" (\"This is my preference\"); Within - a redundant setup \"whose price extremes do not exceed the previously active Setup's extreme high and low\" does not recycle.";
const ENTRY: &str = "E|Entry (p.101-102, 130), param entry: 1 [default, first listed] \"take entry on the thirteenth day of Countdown\" (close); 2 \"the first closing price recorded that is greater than the opening price\" (sell: less); 3 option 2 and \"the high that same day is greater than the previous trading day's close\" (sell: low < previous close; e3_true=1: previous true high/true low, \"For more conservative traders\"); 4 \"price flip (close greater than the close four trading days earlier ...)\". A pending entry 2-4 is void if a new same-direction setup or an opposite setup completes first [recycle \"prior to a price flip ... requiring the abort or cancellation of the Countdown\"; exact rule silent]; a new countdown 13 replaces a pending entry on its own bar, so the old one does not fill there [convention, book silent; lead decision 198 makes this case possible].";
const PROFIT: &str = "X|Profit level (p.102 Sequential, p.131 Combo): \"Generally, you may look to take profits once an opposing Setup—in the other direction—is formed and the highest closing price of the current Setup period fails to exceed the intraday peak of the opposing Setup or the lowest closing price of the current Setup period fails to exceed the intraday low of the opposing Setup. This method conforms with the precepts for the TDST indicator. If, however, the closing price subsequent to a price bottom does exceed the intraday true high—or, subsequent to a price peak, the intraday true low—and is confirmed (see foregoing TDST), then generally expect price to continue through the Countdown process, and once Countdown is completed you can take profits\". Coded: at day 9 of the first opposite setup after entry, if no close of that setup exceeds the highest true high (sell: lowest true low) of the most recent same-direction setup series (TDST), exit at that close; a close beyond TDST counts only if confirmed by a higher high (sell: lower low) the next day (TDST p.59-61, Fig 2.7 caption) - if day 9's close is the only one beyond TDST the decision waits one day; otherwise hold until the opposite countdown 13 and exit at its close.";
const STOP: &str = "X|Stop loss (p.102-103, \"identical\" for Combo p.123): \"At a price bottom, identify the lowest low, including all the days of Setup and Countdown. Then calculate the difference between the true high (the high recorded that same day or the previous day's close, whichever is greater) and that same day's price low. This true price range is then subtracted from the low that day. Should price close below that value, the stop loss would be triggered.\" Sell: highest high + (high - true low), close above. stop_closes=2: \"A more liberal method would be to require two closes below and above the calculated stop-loss levels.\"";

const SEQ_RULES: &[&str] = &[SETUP,
    "F|Intersection (p.78-79, exec 3-4, 12): \"the high of day 8 of Setup or the first subsequent day be greater than or equal to the low three or more trading days earlier, up to and including the first day of Setup\" (sell: low <= high); \"If this period of price Intersection occurs on either day 8 or day 9 of Setup, then Countdown commences on day 9 of Setup, and if Intersection does not occur until after the Setup is complete, then Countdown is deferred until that time\"; \"in or after Setup\". Read: the day-9 check and later days use lows from setup day 1 to three days earlier.",
    "F|Countdown (p.79, exec 2, 11): \"a series of 13 closes less than or equal to the low two trading days earlier\" (sell: >= high two days earlier), not necessarily consecutive; \"equal\" for daily charts.",
    "F|Countdown qualifier (p.80-81): \"recommended as a standard Countdown qualifier default ... require the close of day 13 of buy Countdown to be less than or equal to the close of day 8 of Countdown\" (sell: >=); q13=2: \"At a minimum ... the low of day 13 ... less than or equal to the close of day 8\". Termination count (exec 16) \"defaulted to the closing price of day 13\"; term_open=1: the open may qualify day 13.",
    CANCEL,
    "F|Recycle (p.70-72, exec 13-15): a new same-direction setup before, on or after countdown 13 (prior to the price flip) restarts setup and countdown (\"My preferences are option 1 ... and a combination of options 9 and 11\"; \"Before, on, after\" and \"Ignore smaller true high-true low\"): it is ignored if its true high-true low range is smaller than the prior setup's, or larger than mult times it (\"I prefer a multiplier from 1.618 to 3.0 times\"; default 1.618 = lower end [range given, value not]). Timing (p.98, lead decision 198): \"the Setup extends until a contradictory close ... is recorded. Then the price comparison is made\" - the new setup is compared with the active one on its extended range once it has ended; until then the active setup and its countdown stay in force; an adopted setup counts its countdown from day 9 (intersection) and its 13th is never a past bar [read: book silent].",
    ENTRY, PROFIT, STOP];

const COMBO_RULES: &[&str] = &[SETUP,
    "F|Countdown (p.121-122): \"TD Combo refers back to day 1 of Setup and begins Countdown on that day\" once nine closes are recorded. Version 1 buy: \"1. The close is less than or equal to the low two trading days earlier. 2. The Countdown day's low is less than the previous trading day's low. 3. Each successive Countdown day's close is less than the previous Countdown day's close ... and the previous trading day's close.\" Sell mirrored. No intersection (exec 3).",
    "F|Version 2 (p.122): \"days 11, 12, and 13 need neither close less than or equal to the low two trading days earlier nor record a lower intraday low versus the previous trading day's low, needing only to record three successively lower closes\" (vs the previous countdown day's close).",
    "F|Termination count (p.122): \"Typically, I prefer to select the opening price\"; exec 16 (\"identical\" settings): \"defaulted to the closing price of day 13\" - default close, term_open=1 lets the open qualify day 13's close <= low two days earlier.",
    CANCEL,
    "F|Recycle (p.128-129): \"ignore those Setups that encompass less price distance than the prior price Setup distance\" (true high to true low); \"One exception exists when the current Setup distance is greater than the original Setup distance by a factor of at least 2\" (mult default 2). Timing (lead decision 198): \"the Setup extends until a contradictory close ... is recorded. Then the price comparison is made\" - compared on the extended range once the new setup has ended; an adopted setup counts from its setup day 1 and its 13th is never a past bar [read: book silent].",
    ENTRY, PROFIT, STOP];

const TRAP_RULES: &[&str] = &[
    "E|TD Trap (p.233): \"If the current trading day's open is contained by the previous trading day's price range (i.e., is less than or equal to the previous day's high and greater than or equal to the previous day's low), and either the current day's high is greater than the previous day's high or the current day's low is less than the previous day's low a TD Trap breakout is identified, either one tick above the previous trading day's high or one tick below the previous trading day's low.\"",
    "F|Recommended settings (p.235): \"hits, up-true high/down-true low for the reference price as well as the penetration level, one trading day ago, with equal\" (ref_true=1 default; 0 = plain high/low as in Fig 6.19); the \"occasional qualifiers and occasional range penetration\" are not applied.",
    "E|Buy stop one tick above the previous true high (sell: one tick below the previous true low); tick = 0.05 (S&P futures 1997 / NSE tick).",
    "F|\"Whichever direction breaks out is the direction in which the trade should be taken\" (Fig 6.19): on a day that breaks both sides the first one cannot be known from daily bars - skipped (skip_both=1 default) [book silent on daily data].",
    "X|Exit (Fig 6.18 caption): \"As with TD Open, it is often better to exit a low-risk entry on the close\" - exit at the close of the entry day.",
];

const TUDOR: &str = "Tudor system, entry as printed; the book prints no exit and no result (R4 #1085). Daily bars.";

pub fn catalogue() -> Vec<StrategyDef> {
    use Status::*;
    let nt = "Not testable; see README for the page and reason.";
    let seqn = "DeMark's 1997 TD Sequential with his own profit level and stop (Perl 2008 gives no exit). The book is an indicator manual (\"presented intentionally in the context of an indicator rather than as a system\", p.98) and prints no statistics. Lowest-low ties: latest bar [book silent]. India: instrument swap only; cash-index shorts are hypothetical.";
    let combon = "DeMark's 1997 TD Combo with the profit level and stop of Ch 3 (p.130-131, identical to Sequential). No statistics printed. India: instrument swap only; cash-index shorts are hypothetical.";
    let trapn = "TD Trap as a stand-alone day trade with the book's close exit. Cash-index opens are partly stale (see README), which affects open-based rules. India: instrument swap only. Intraday wave 1: run on real 1-minute bars by default (p.path=1): whichever stop (one tick beyond the prior true high or low) is reached first is the day's trade; it fills on the first minute that reaches it, at the level or at that minute's open when it opened through it; out on the official daily close. Instruments: SPY, SPX (from 2014, real daily opens), NIFTY 50 and NIFTYBANK, the only ones with cleaned minute data (declared application); days without minute data make no trade. p.path=0 = the old daily-bar reading [Not from the book]. A minute that reaches both entry levels without opening through one has an unknown order: no trade that day [convention]. One tick = the market's tick on the minute path (0.01 US, 0.05 NSE); the long card keeps the upside breakouts, the short card the downside ones.";
    vec![
        d("tdnmtt_seq_long", "TD Sequential buy (1997 rules, DeMark's profit level and stop)", "Ch 2 · TD Sequential", "Long", Live, SEQ_RULES, seqn),
        d("tdnmtt_seq_short", "TD Sequential sell (1997 rules, DeMark's profit level and stop)", "Ch 2 · TD Sequential", "Short", Live, SEQ_RULES, seqn),
        d("tdnmtt_combo1_long", "TD Combo version 1 buy (DeMark's profit level and stop)", "Ch 3 · TD Combo", "Long", Live, COMBO_RULES, combon),
        d("tdnmtt_combo1_short", "TD Combo version 1 sell (DeMark's profit level and stop)", "Ch 3 · TD Combo", "Short", Live, COMBO_RULES, combon),
        d("tdnmtt_combo2_long", "TD Combo version 2 buy (DeMark's profit level and stop)", "Ch 3 · TD Combo", "Long", Live, COMBO_RULES, combon),
        d("tdnmtt_combo2_short", "TD Combo version 2 sell (DeMark's profit level and stop)", "Ch 3 · TD Combo", "Short", Live, COMBO_RULES, combon),
        d("tdnmtt_trap_long", "TD Trap upside breakout, out on the close", "Ch 6 · Price breakouts", "Long", Live, TRAP_RULES, trapn),
        d("tdnmtt_trap_short", "TD Trap downside breakout, out on the close", "Ch 6 · Price breakouts", "Short", Live, TRAP_RULES, trapn),
        d("tdnmtt_plurality", "TD Plurality (printed two-comparison composite)", "Ch 1 · Oscillators", "Long/Short", Live, &[
            "F|Each day adds +1 or -1 for close against open and +1 or -1 for close against the prior close (0 when equal); TD Plurality is the sum over 5 days (scan pp.30-31, Fig 1.9b).",
            "E|Buy after Plurality falls below -2.5: the first close above the close 3 days earlier while Plurality is still below zero; a reading above zero cancels. Sell is the mirror above +2.5.",
            "X|Held until the opposite signal [not printed]; fills on the signal close [not printed]."], "The printed example composite (the book calls Plurality a shell), 3 unstated choices (R4 #1085). Options (off by default, pdf 31-32, same exit and fill): form=1 the Fig 1.9a reading beyond 3.5; form=8 the eight printed comparisons over the summed days, bands 6/-6, entry on the first uptick from oversold or downtick from overbought (Fig 1.10). No result printed."),
        d("tdnmtt_tdst", "TD Setup Trend (TDST) breakout", "Ch 2 · TD Sequential", "Long/Short", Live, &[
            "E|TDST (scan pp.44-45): long on the first close above the highest true high of the last buy Setup period (9 or more closes below the close 4 bars earlier); short on the first close below the lowest true low of the last sell Setup period. Each level signals once.",
            "X|Printed failure exits: no higher high (lower low) than the breakout day's within 3 days, or an opening gap against the breakout the next day that is not filled that day: out on that close.",
            "X|A breakout that follows through is held until the opposite TDST signal [not printed]; all fills on the close [not printed]."], "Reading, 2 unstated choices (R4 #1085). No result printed."),
        d("tdnmtt_spring_lv_pr", "TD Spring (breakout from a coiled range)", "Ch 6 · Price breakouts", "Long/Short", Live, &[
            "F|Coil (Fig 6.6): yesterday's true range is less than the true range of each of the 3 days before it.",
            "E|Buy stop at yesterday's close plus 0.28 x yesterday's true range, sell stop at the close less the same (Fig 6.7 names 0.28 as the usual multiplier and 0.382 as another); a gap fills at the open. The order of the two stops is read from 1-minute bars: the first one reached fills, the other reached later that day reverses it; a minute reaching both skips the day [not printed].",
            "X|Held until the opposite signal [not printed].",
            "N|Runs on SPY 1-minute bars and on the NIFTY 50 and NIFTYBANK futures minutes only: on daily bars both stops trade on 16 to 50 percent of signal days, so the order is unknown. A day without minute bars places no order; an open position is kept."], "4 unstated choices: that example of the shell, today's open or yesterday's close as base, exit, days that fill both sides. No result printed."),
        d("tdnmtt_lv", "TD LV (close beyond 11 prior highs or lows)", "Ch 6 · Price breakouts", "Long/Short", Live, &[
            "E|Buy: yesterday's close below the close 4 days before it, today's close above all 11 prior highs, and the next open above that level. Sell is the mirror with the 11 prior lows.",
            "F|Filled at the confirming open [not printed].",
            "X|Held until the opposite signal [not printed]."], "Printed setup, 2 unstated choices: fill, exit. Option fade=7 (off by default, pdf 126): a close beyond the 7 prior highs or lows but not all 11 is faded at the next open. No result printed."),
        d("tdnmtt_point_reversal", "TD Point Reversal", "Ch 6 · Price breakouts", "Long/Short", Live, &[
            "E|Buy: on a day with a lower low than the day before, or within 4 days after it with no further such day, the close is above all 4 closes before that low, and the next open is above that level. Sell is the mirror with a higher high.",
            "F|Filled at the confirming open [not printed].",
            "X|Held until the opposite signal [not printed]."], "Printed setup, 2 unstated choices: fill, exit. Options (off by default): gaps=1 skips and gaps=2 fades a breakout after two or more gaps short of the level (pdf 128); key=1 buys when the day after the reversal day exceeds its high (pdf 164). No result printed."),
        d("tdnmtt_roc", "TD ROC with price qualifier", "Ch 1 · Oscillators", "Long/Short", Live, ROC_RULES,
            "2 unstated choices: fill at the true high/low, exit on the opposite signal. Bands as printed: 89/111 on single stocks, 97.5/102.5 elsewhere. No result printed."),
        d("tdnmtt_rei", "TD REI with price qualifier", "Ch 1 · Oscillators", "Long/Short", Live, REI_RULES,
            "3 unstated choices: fill at the true high/low, exit on the opposite signal, five days and band 45 among the printed settings. No result printed."),
        d("tdnmtt_demarker", "TD DeMarker with price qualifier", "Ch 1 · Oscillators", "Long/Short", Live, DEM_RULES,
            "3 unstated choices: fill at the true high/low, exit on the opposite signal, bands 79/21 rather than 60/40. No result printed."),
        d("tdnmtt_fib_intraday", "TD Fibonacci Intraday", "Ch 5 · Retracements", "Long/Short", Live, &[
            "F|True range of the previous day: its high or the close two days ago, whichever is greater, less its low or that close, whichever is less (pdf 112).",
            "E|\"If the current trading day's open is less than 38.2 percent of the previous trading day's true range plus the previous trading day's true low, and the current trading day's high is greater than 38.2 percent of this value plus the previous day's low, expect price to rally to 61.8 percent of the true range plus the low.\" Bought at the 38.2% level (fill not printed). The true low is used in both places. Sell mirrored from the true high.",
            "X|Target: the 61.8% level (mirror: true high less 61.8%; the page says once \"that day's intraday high\"). Not reached: out at the close (not printed)."], "3 unstated choices: fill at the 38.2% level, close when the target is missed, the mirror uses the true high. No result printed."),
        d("tdnmtt_double_point", "TD Double TD Point", "Ch 6 · Price breakouts", "Long/Short", Live, &[
            "F|A level 1 TD Point low has a higher low on each side; a second one formed at a higher price confirms an up trend (mirror with lower highs) (pdf 129).",
            "E|\"My recommendation is to use the close of the most recent TD Point's last day of the set\": bought or sold at the close of the third day of the latest set. Option entry=1: a stop at the high (low) of the second TD Point day.",
            "X|Held until the opposite signal (not printed)."], "1 unstated choice: exit. No result printed."),
        d("tdnmtt_channels", "TD Channel II (and I, III)", "Ch 11 · Price objectives", "Long/Short", Live, &[
            "F|TD Channel II: 100.5% of the 3-day average of highs and 99.5% of the 3-day average of lows, the current day included; 105 / 95% for stocks (option stock=1, not switched on by the ticker) (pdf 160-161). Option channel=1: 103% of the average of lows and 97% of the average of highs (stocks 111 / 89). channel=3: 101.5 / 98.5% of 3-day averages of the 5-day median high and low.",
            "E|\"Should price close outside the channel, it usually returns within the channel the following trading day\" (Fig 11.13): a close above is sold, a close below bought, at that close (not printed).",
            "X|Out at the first close back inside the channel (not printed)."], "2 unstated choices: entry at the close, exit at the first close inside. No result printed."),
        d("tdnmtt_double_range", "TD Double Price Range", "Ch 12 · Market myths", "Long/Short", Live, &[
            "F|\"after a price advance, if a high is recorded and it is more than double the previous trading day's true price range added to that same trading day's close, then a short-term high is likely being formed\" (pdf 165); mirrored after a decline. An advance is read as yesterday's close above the close four days before it.",
            "E|Sold (bought) when the level is passed: a limit at the level, or the open if it is already beyond (fill not printed).",
            "X|Held until the opposite signal (not printed)."], "3 unstated choices: what an advance is, fill, exit. No result printed."),
        d("tdnmtt_range_break", "TD Range Projection breakout", "Ch 12 · Market myths", "Long/Short", Live, &[
            "F|Projection (pdf 166-167): sum high + low + close, counting the high twice after a close above the open, the low twice after a close below it, the close twice when equal; halve; less the low = projected high, less the high = projected low.",
            "E|\"If price should open the following trading day above the projected high or open the following trading day below the projected low, then price is likely to break out that trading day in the direction of the opening price gap\": bought or sold at that open.",
            "X|Out at that day's close (not printed)."], "1 unstated choice: exit at the close. No result printed."),
        d("tdnmtt_level10", "TD level-10 exhaustion", "Ch 12 · Market myths", "Long/Short", Live, &[
            "F|A level 10 TD Point high has ten lower highs on each side. \"If the first two consecutive trading days in which price exceeds upside a level 10 or greater TD Point high record consecutively higher closes and if both trading day's closing prices are consecutively higher than the close of the TD Point high trading day\" (pdf 169); mirrored for a low.",
            "E|\"then the first subsequent trading day in which a low is recorded that is less than the previous trading day's low is often an indication of a downside price reversal\": sold at that prior low (or the open beyond it); option fill=1: at the close.",
            "X|Held until the opposite signal (not printed)."], "2 unstated choices: fill, exit. No result printed."),
        d("tdnmtt_leader", "TD New Highs, New Lows: the stock that leads the market", "Ch 12 · Market myths", "Long/Short", Live, &[
            "F|Single stocks against their market index (SPX for US stocks, NIFTY 50 for NSE). A new high or low = a close beyond every close of the prior 252 days, for the stock and the index [252 and closes: not printed].",
            "E|\"if a stock is recording a new high at the time the overall market is at a new low, the stock will likely be a leader on the upside\" (pdf 163-164): bought at the next open. A new low while the market makes a new high: \"should be a leader in the decline\", sold short.",
            "X|Held until the opposite signal (not printed)."], "3 unstated choices: the yearly window on closes, next-open fill, exit. Delisted stocks are partly missing from the data, which flatters the buy side (DeMark notes many new-low stocks were delisted). No result printed."),
        d("tdnmtt_rel_retrace", "TD Relative Retracement: 0.382 crossed on the close, confirmed at the open", "Ch 5 · TD Retracements", "Long/Short", Live, &[
            "F|Buy side (pdf 104-105): a recent low = the latest low below the days before and after it; go back to the last day with a still lower low (200 days, pdf 114); the highest high between is the Critical Price; levels = low + 0.382 / 0.618 of the difference, and the Magnet Price (that day's close). Sell side mirrored.",
            "E|Yesterday's close crossed the 0.382 level and today opens beyond it, still short of the target: in at the open (pdf 111-112). The intraday break with its qualifiers (pdf 105-106, 113) is setting basis=0, which gives no result.",
            "X|Target the next level (0.618 or the Magnet, whichever is nearer); else out at the first close back through 0.382. The three printed next-day cancellations (pdf 113-114) belong to the intraday break and are not used here."],
          "4 unstated choices: what a recent low is, trading the 0.382 level first, the close-back exit, a day that triggers both sides is skipped. One position at a time. No result printed."),
        d("tdnmtt_abs_retrace", "TD Absolute Retracement: 0.618 x high to 0.382 x high", "Ch 5 · TD Retracements", "Long/Short", Live, &[
            "F|Levels from the highest high so far: x 0.618 and x 0.382; from the lowest low: x 1.382 and x 1.618. If the next day gaps away from the extreme, that day's close is used instead (pdf 114-119).",
            "E|A close through 0.618 x high (sold short) or 1.382 x low (bought), with the line qualifiers, at that close.",
            "X|Target 0.382 x high (1.618 x low); else out at the first close back through the entry level."],
          "3 unstated choices: the high and low count from the first bar of our data, the fill at that close, the close-back exit. Signals are few. No result printed."),
        d("tdnmtt_tdma1", "TD Moving Average I", "Ch 7 · TD moving averages", "Long/Short", Live, &[
            "F|A low above all 12 prior lows shows the 5-day average of lows for 4 days, that day included; a high below all 12 prior highs shows the average of highs (scan pp.136-137).",
            "E|A close through the shown average, confirmed by the next open beyond that level (Fig 7.1): down through the average of lows = short, up through the average of highs = long; filled at the confirming open [not printed].",
            "X|Held until the opposite confirmed break [not printed]."], "Reading, 3 unstated choices: direction through the average, fill, exit (R4 #1085). No result printed. Option form=1994 is the earlier printing (New Science p.132): 3-day average, 4 days, a stop at the average of the day before; its trigger, fill and exit are not printed."),
        d("tdnmtt_tdma2", "TD Moving Average II", "Ch 7 · TD moving averages", "Long/Short", Live, &[
            "E|Long when the 3-day average is above the 34-day, the 3-day is above its value 2 days earlier and the 34-day above its value 1 day earlier (scan pp.137-138); short is the mirror.",
            "X|Held until all three turn the other way (Fig 7.4 caption), which opens the opposite position; fills on the close [not printed]."], "Reading, 2 unstated choices: fill, short side taken (R4 #1085). No result printed."),
        d("tdnmtt_tj", "TD TJ (opening outside yesterday's range)", "Ch 8 · Systems", "Long/Short", Live, &[
            "E|Buy: open below yesterday's low by less than yesterday's true range, yesterday's high at or above the low 2 or 3 days ago; buy stop one tick above yesterday's low when the open is at least 38.2% of yesterday's range below it, else one tick above yesterday's close (scan p.140). Sell mirrored.",
            "X|Close of the entry day [not printed]. A day filling both directions is skipped."], TUDOR),
        d("tdnmtt_carrie", "TD Carrie (breakout of the true high 4 days ago)", "Ch 8 · Systems", "Long/Short", Live, &[
            "E|Buy: open at or below the high 4 days ago, yesterday's close below the close 2 days ago, the true high 4 days ago above the highs 2, 3 and 5 days ago; buy stop one tick above that true high (scan pp.140-141). Sell mirrored.",
            "X|Close of the entry day [not printed]. A day filling both directions is skipped."], TUDOR),
        d("tdnmtt_meghan", "TD Meghan (open plus yesterday's range)", "Ch 8 · Systems", "Long/Short", Live, &[
            "E|Buy: yesterday's true range below the true range 3 days ago; yesterday's close at or below the low 3 days ago, or the open below the low 3 or 4 days ago; open at or above yesterday's close or at or below yesterday's low; buy stop at open plus yesterday's range, and above yesterday's high (scan p.141). Sell mirrored.",
            "X|Close of the entry day [not printed]. A day filling both directions is skipped."], TUDOR),
        d("tdnmtt_rocke", "TD Rocke (breakout of the high 2 days ago)", "Ch 8 · Systems", "Long/Short", Live, &[
            "E|Buy: the high 2 days ago below the high 4 days ago (or high 3 days ago below it and high 2 days ago below the high 3 days ago); yesterday closed below its open; open below the high 2 days ago; buy stop one tick above that high (scan pp.141-142). Sell mirrored.",
            "X|Close of the entry day [not printed]. A day filling both directions is skipped."], TUDOR),
        d("tdnmtt_triangulation", "TD Triangulation and TD Propulsion", "Ch 9", "Long/Short",
          NotTestable("the reference price low/high and the \"reaction bottom in an uptrend\" are not mechanically defined; \"apply ... only to the futures contracts with the largest open interest\" (p.257-268)"), &[], nt),
        d("tdnmtt_tdt", "TD Trend (TDT) exhaustion", "Ch 10 · Additional indicators", "Long/Short", Live, &[
            "F|Sell side: the last three days that closed down, each true high higher the further back; level = their highest close. Buy side mirrored on up closes and true lows (pp.269-270).",
            "E|A close above the sell level: short (exhaustion). A close below the buy level: long.",
            "X|Held until the opposite signal, which reverses; fills on the close [not printed]."], "Reading, 3 unstated choices: the level, fill, exit. No result printed."),
        d("tdnmtt_pivot", "TD Pivot (buy back at the last TD Point)", "Ch 10 · Additional indicators", "Long/Short", Live, &[
            "F|TD Point low: a low below the lows of the day before and after; high mirrored. Nearest one within 10 days (pp.270-272).",
            "E|Open below that point low: buy at it when price gets back there. Open above the point high: sell at it.",
            "X|Close of the entry day [not printed]."], "Reading (first printed example), 3 unstated choices: days looked back, this variant, exit. No result printed."),
        StrategyDef { needs_volume: true, ..d("tdnmtt_pressure", "TD Pressure", "Ch 10 · Additional indicators", "Long/Short", Live, &[
            "F|(close-open)/(high-low) x volume; share of buying pressure over 55 days; its 13-day rate of change (pp.279-281). Opening gap above 8%: the book's substitute, netted the same way [netting not printed].",
            "E|Rate of change falls below 80: long. Rises above 120: short. Band read off Fig 10.8 [no level printed in the text].",
            "X|Held until the opposite signal, which reverses; fills on the close [not printed]."], "Withheld: 5 counted choices (the two band levels, trigger, exit, volume series). Real volume only. No result printed.") },
    ]
}

// R4 #1227: the three oscillator cards with the shared price qualifier (scan p.19-29; printed pages differ).
const POQ: &str = "E|TD Price Oscillator Qualifier (pdf 20), buy: \"1. A mild oversold condition. 2. A closing price that is greater than the previous trading day's closing price. 3. The opening price on the trading day immediately following the up close day is less than or equal to the previous trading day's high. 4. The high that same trading day must exceed upside the previous trading day's true high\". Sell mirrored (mild overbought, down close, open not below that low, low under the true low). Filled at the true high / true low itself (choice: the page says only \"exceed\").";
const POQ_CANCEL: &str = "F|The qualifier stays open until the oscillator \"exceeds an oscillator level approaching overbought\" (sell: oversold): TD REI +10/-10, TD DeMarker 50, TD ROC 101.0/99.0 (100.10/99.90 with the narrow band) (pdf 19-20). The level is read on the day before the entry day.";
const POQ_DUR: &str = "F|TD Duration: a reading that stays beyond the band for the severe number of days or longer gives no entry; the oscillator has to be neutral and extreme again (pdf 19, 21).";
const POQ_ALT: &str = "F|Option alt=1, off by default (TD Alternative Oscillator, pdf 21): after a severe oversold reading, on the first day back in neutral, a close below the close two days earlier or a low below the low two days earlier permits the price qualifier (sell mirrored).";
const POQ_EXIT: &str = "X|No exit or stop is printed for this entry: the position is held until the opposite signal, filled at that signal's level (choice).";
const ROC_RULES: &[&str] = &["F|TD ROC I (pdf 21, 22): \"merely divide the market's closing price by the closing price 12 trading days earlier\"; bands \"102.5 for the upper band and 97.5 for the lower band for most high-priced futures markets\"; severe at 16 days (default 16). The author prints 89 and 111 \"for most actively traded equities\": that is the default on single stocks (R4 #1235), and 99.75/100.25 for low-priced or short-interval markets (band=0.25). Option ver=2 (TD ROC II, pdf 22-23): high over the high 12 days earlier when ROC I is above 100, low over the low when below.", POQ, POQ_DUR, POQ_CANCEL, POQ_ALT, POQ_EXIT];
const REI_RULES: &[&str] = &["F|TD REI, five days, \"unadjusted\" (pdf 24-25): day value = (high - high two days earlier) + (low - low two days earlier), counted only if (a) high >= low 5 or 6 days earlier and low <= high 5 or 6 days earlier, or (b) high two days ago >= close 7 or 8 days ago and low two days ago <= close 7 or 8 days ago; 100 x sum of day values / sum of the absolute movements. Bands +45/-45; default duration 6 is the first severe day. method=1 zeroes the failed day and the day before; adjust=1 shortens the intersection lags for periods under eight; 8 days and bands 40 or 35 are printed options (pdf 26-27).", POQ, POQ_DUR, POQ_CANCEL, POQ_ALT, POQ_EXIT];
const DEM_RULES: &[&str] = &["F|TD DeMarker I, eight days (pdf 27-28): 100 x sum of the rises of the high / (that sum + sum of the falls of the low); bands 79/21 (the settings list prints 60/40: band=10), severe at 16 days; with 13 days or more the duration is 5 (set len=13, dur=6). ver=2 is TD DeMarker II: buying pressure (high - previous close) + (close - low), selling pressure (previous close - low) + (high - close), negatives as zero.", POQ, POQ_DUR, POQ_CANCEL, POQ_ALT, POQ_EXIT];

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "tdnmtt_seq_long" => ("tdnmtt_seq", "TD Sequential (1997)", "Buy"),
        "tdnmtt_seq_short" => ("tdnmtt_seq", "TD Sequential (1997)", "Sell"),
        "tdnmtt_combo1_long" => ("tdnmtt_combo", "TD Combo (1997)", "Version 1 · Buy"),
        "tdnmtt_combo1_short" => ("tdnmtt_combo", "TD Combo (1997)", "Version 1 · Sell"),
        "tdnmtt_combo2_long" => ("tdnmtt_combo", "TD Combo (1997)", "Version 2 · Buy"),
        "tdnmtt_combo2_short" => ("tdnmtt_combo", "TD Combo (1997)", "Version 2 · Sell"),
        "tdnmtt_trap_long" => ("tdnmtt_trap", "TD Trap", "Upside"),
        "tdnmtt_trap_short" => ("tdnmtt_trap", "TD Trap", "Downside"),
        "tdnmtt_roc" => ("tdnmtt_poq", "TD oscillators with price qualifier (1997)", "TD ROC"),
        "tdnmtt_rei" => ("tdnmtt_poq", "TD oscillators with price qualifier (1997)", "TD REI"),
        "tdnmtt_demarker" => ("tdnmtt_poq", "TD oscillators with price qualifier (1997)", "TD DeMarker"),
        "tdnmtt_fib_intraday" => ("tdnmtt_levels", "TD levels and ranges (1997)", "Fibonacci Intraday"),
        "tdnmtt_double_point" => ("tdnmtt_levels", "TD levels and ranges (1997)", "Double TD Point"),
        "tdnmtt_channels" => ("tdnmtt_levels", "TD levels and ranges (1997)", "Channel II"),
        "tdnmtt_double_range" => ("tdnmtt_levels", "TD levels and ranges (1997)", "Double Price Range"),
        "tdnmtt_rel_retrace" => ("tdnmtt_levels", "TD levels and ranges (1997)", "Relative Retracement"),
        "tdnmtt_abs_retrace" => ("tdnmtt_levels", "TD levels and ranges (1997)", "Absolute Retracement"),
        "tdnmtt_leader" => ("tdnmtt_levels", "TD levels and ranges (1997)", "New highs, new lows"),
        "tdnmtt_range_break" => ("tdnmtt_levels", "TD levels and ranges (1997)", "Range Projection breakout"),
        "tdnmtt_level10" => ("tdnmtt_levels", "TD levels and ranges (1997)", "Level-10 exhaustion"),
        "tdnmtt_plurality" => ("tdnmtt_plurality", "TD Plurality", ""),
        "tdnmtt_tdst" => ("tdnmtt_tdst", "TD Setup Trend", ""),
        "tdnmtt_spring_lv_pr" => ("tdnmtt_breakouts", "TD price breakouts", "TD Spring"),
        "tdnmtt_lv" => ("tdnmtt_breakouts", "TD price breakouts", "TD LV"),
        "tdnmtt_point_reversal" => ("tdnmtt_breakouts", "TD price breakouts", "TD Point Reversal"),
        "tdnmtt_tdt" => ("tdnmtt_ch10", "TD additional indicators", "TDT"),
        "tdnmtt_pivot" => ("tdnmtt_ch10", "TD additional indicators", "Pivot"),
        "tdnmtt_pressure" => ("tdnmtt_ch10", "TD additional indicators", "Pressure"),
        "tdnmtt_tdma1" => ("tdnmtt_tdma", "TD Moving Average", "I"),
        "tdnmtt_tdma2" => ("tdnmtt_tdma", "TD Moving Average", "II"),
        "tdnmtt_tj" => ("tdnmtt_systems", "TD Tudor systems", "TJ"),
        "tdnmtt_carrie" => ("tdnmtt_systems", "TD Tudor systems", "Carrie"),
        "tdnmtt_meghan" => ("tdnmtt_systems", "TD Tudor systems", "Meghan"),
        "tdnmtt_rocke" => ("tdnmtt_systems", "TD Tudor systems", "Rocke"),
        _ if id.starts_with("tdnmtt_") && catalogue().iter().any(|s| s.id == id) => ("tdnmtt_other", "New Market Timing: indicators without exits", ""),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let common = |mult: f64| vec![
        p("setup_n", "Setup: consecutive closes", 9., 7., 11., 1.), p("look", "Setup: vs close N bars earlier", 4., 3., 5., 1.),
        p("cd_n", "Countdown bars", 13., 11., 15., 1.), p("cd_look", "Countdown: vs low/high N bars earlier", 2., 1., 3., 1.),
        p("mult", "Recycle: ignore setups larger than N x the prior one", mult, 1.618, 3., 0.191),
        p("term_open", "Termination count, day 13 may also be qualified by: 0 close only, 1 the open, 2 the low (buy) / high (sell)", 0., 0., 2., 1.),
        p("entry", "Entry: 1 close of 13, 2 close > open, 3 close > open and high > prior close, 4 price flip", 1., 1., 4., 1.),
        p("e3_true", "Entry 3 uses the prior true high/low", 0., 0., 1., 1.),
        p("stop_closes", "Stop: closes beyond the level needed", 1., 1., 2., 1.),
    ];
    Some(match id {
        "tdnmtt_seq_long" | "tdnmtt_seq_short" => {
            let mut v = common(1.618);
            v.push(p("q13", "Day-13 qualifier: 0 off, 1 close13 <= close8, 2 low13 <= close8", 1., 0., 2., 1.));
            v
        }
        "tdnmtt_combo1_long" | "tdnmtt_combo1_short" | "tdnmtt_combo2_long" | "tdnmtt_combo2_short" => common(2.),
        "tdnmtt_trap_long" | "tdnmtt_trap_short" => vec![p("tick", "One tick (price units; −1 = auto: the market's tick on the minute path, 0.05 on path 0 as before)", -1., -1., 1., 0.01),
            p("ref_true", "Reference: 1 true high/low, 0 high/low", 1., 0., 1., 1.), p("skip_both", "Path 0 only: skip days breaking both sides", 1., 0., 1., 1.),
            p("exit", "0 entry-day close (default). pdf 169, on daily bars: 1 third close in a row in the trade's favour, 2 first profitable open, 3 twice the prior day's range beyond the prior close", 0., 0., 3., 1.),
            // intraday wave 1
            p("path", "1 = real 1-minute bars: whichever side breaks out first is the trade (book Fig 6.19); 0 = [Not from the book] daily bars (skip_both)", 1., 0., 1., 1.)],
        "tdnmtt_roc" => vec![p("len", "Close compared with N days earlier", 12., 5., 30., 1.), p("band", "Band each side of 100 (0 = the printed default: 11 on single stocks, 2.5 elsewhere)", 0., 0., 11., 0.25),
            p("dur", "Days beyond the band that make the reading severe", 16., 2., 30., 1.), p("ver", "1 = TD ROC I, 2 = TD ROC II (highs/lows)", 1., 1., 2., 1.), p("alt", "TD Alternative Oscillator entry after a severe reading", 0., 0., 1., 1.)],
        "tdnmtt_rei" => vec![p("len", "Days summed", 5., 4., 8., 1.), p("band", "Band each side of zero", 45., 35., 45., 5.), p("dur", "Days beyond the band that make the reading severe", 6., 2., 30., 1.),
            p("method", "0 = standard, 1 = alternate", 0., 0., 1., 1.), p("adjust", "Adjusted intersection for periods under eight", 0., 0., 1., 1.), p("alt", "TD Alternative Oscillator entry after a severe reading", 0., 0., 1., 1.)],
        "tdnmtt_demarker" => vec![p("len", "Days summed", 8., 5., 21., 1.), p("band", "Band each side of 50 (29 = 79/21, 10 = 60/40)", 29., 10., 29., 1.), p("dur", "Days beyond the band that make the reading severe", 16., 2., 30., 1.),
            p("ver", "1 = DeMarker I, 2 = DeMarker II", 1., 1., 2., 1.), p("alt", "TD Alternative Oscillator entry after a severe reading", 0., 0., 1., 1.)],
        "tdnmtt_fib_intraday" | "tdnmtt_range_break" | "tdnmtt_leader" | "tdnmtt_abs_retrace" => vec![],
        "tdnmtt_rel_retrace" => vec![p("basis", "0 = qualified intraday break (no result: order unknown), 1 = close beyond the level, then an open beyond it (default, pdf 111-112)", 1., 0., 1., 1.), p("fade", "With basis 1: trade against a break the next open fails to confirm", 0., 0., 1., 1.)],
        "tdnmtt_double_point" => vec![p("entry", "0 = close of the set's third day, 1 = stop beyond the second point", 0., 0., 1., 1.)],
        "tdnmtt_channels" => vec![p("channel", "TD Channel I, II or III", 2., 1., 3., 1.), p("stock", "The book's stock settings (I and II)", 0., 0., 1., 1.)],
        "tdnmtt_double_range" => vec![p("mult", "Multiple of yesterday's true range", 2., 1.5, 3., 0.1)],
        "tdnmtt_level10" => vec![p("level", "TD Point level", 10., 10., 20., 1.), p("fill", "0 = at the prior low/high, 1 = at the close", 0., 0., 1., 1.)],
        "tdnmtt_plurality" => vec![p("len", "Days summed", 5., 3., 10., 1.), p("band", "Extreme beyond", 2.5, 1.5, 6.5, 1.), p("look", "Confirming close against N days earlier", 3., 2., 5., 1.), p("form", "0 = Fig 1.9b (default), 1 = Fig 1.9a (beyond 3.5, no close test), 8 = the eight comparisons of Fig 1.10 (bands 6, first turn back)", 0., 0., 8., 1.)],
        "tdnmtt_tdst" => vec![p("setup_n", "Setup: consecutive closes", 9., 7., 11., 1.), p("look", "Setup: vs close N bars earlier", 4., 3., 5., 1.),
            p("fail_days", "Days allowed for a new extreme beyond the breakout day", 3., 1., 5., 1.)],
        "tdnmtt_spring_lv_pr" => vec![p("pct", "Multiple of yesterday's true range", 0.28, 0.2, 0.5, 0.001), p("base", "Added to: 0 yesterday's close, 1 today's open", 0., 0., 1., 1.)],
        "tdnmtt_lv" => vec![p("highs", "Prior highs or lows to close beyond", 11., 7., 20., 1.), p("fade", "0 = breakout (default); 7 = fade a close beyond 7 but not all the prior highs or lows", 0., 0., 7., 7.)],
        "tdnmtt_point_reversal" => vec![p("days", "Days after the point", 4., 1., 8., 1.), p("gaps", "Two or more gaps below the level since the point: 0 ignore (default), 1 skip, 2 fade", 0., 0., 2., 1.), p("key", "1 = reversal day itself (new low, close above 4 closes), buy when the next day exceeds its high", 0., 0., 1., 1.)],
        "tdnmtt_pivot" => vec![p("days", "Days looked back for the point", 10., 3., 40., 1.)],
        "tdnmtt_pressure" => vec![p("len", "Days of pressure", 55., 34., 89., 1.), p("roc", "Rate-of-change days", 13., 8., 21., 1.), p("band", "Band each side of 100", 20., 10., 50., 5.)],
        "tdnmtt_tdma1" => vec![p("look", "Low above all of the N prior lows", 12., 8., 20., 1.), p("len", "Average length", 5., 3., 10., 1.), p("days", "Days the average is shown", 4., 2., 8., 1.), p("form", "0 = this book (default); 1994 = New Science p.132: 3-day average, filled when touched, shown 4 days", 0., 0., 1994., 1994.)],
        "tdnmtt_tdma2" => vec![p("fast", "Short average", 3., 2., 8., 1.), p("slow", "Long average", 34., 20., 60., 1.)],
        "tdnmtt_tj" | "tdnmtt_carrie" | "tdnmtt_meghan" | "tdnmtt_rocke" => vec![p("tick", "Ticks beyond the level", 1., 1., 10., 1.), p("partial", "TJ only: 1 = half bought at the 38.2 percent level when the open is beyond it, half at the usual level (pdf 140)", 0., 0., 1., 1.)],
        _ if id.starts_with("tdnmtt_") && catalogue().iter().any(|s| s.id == id) => vec![],
        _ => return None,
    })
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !id.starts_with("tdnmtt_") || from > to || to >= x.c.len() { return None; }
    if !catalogue().iter().any(|d| d.id == id && d.status == Status::Live) { return None; }
    let defs = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| defs.iter().find(|d| d.key == k).unwrap().def);
    let short = id.ends_with("_short");
    let n = |k: &str| g(k).round().max(1.) as usize;
    match id {
        "tdnmtt_roc" => { let band = if g("band") > 0. { g("band") } else if x.stock_tick().is_some() { 11. } else { 2.5 }; return Some(poq(x, from, to, &roc(x, n("len"), g("ver") >= 1.5), band, if band < 1. { 0.1 } else { 1.0 }, n("dur"), g("alt") >= 0.5)) }
        "tdnmtt_rei" => return Some(poq(x, from, to, &rei(x, n("len"), g("method") >= 0.5, g("adjust") >= 0.5), g("band"), 10., n("dur"), g("alt") >= 0.5)),
        "tdnmtt_demarker" => return Some(poq(x, from, to, &demarker(x, n("len"), g("ver") >= 1.5), g("band"), 0., n("dur"), g("alt") >= 0.5)),
        "tdnmtt_fib_intraday" => return Some(fib_intraday(x, from, to)),
        "tdnmtt_double_point" => return Some(double_point(x, from, to, g("entry") >= 0.5)),
        "tdnmtt_channels" => return Some(channels(x, from, to, g("channel").round() as u8, g("stock") >= 0.5)),
        "tdnmtt_double_range" => return Some(double_range(x, from, to, g("mult"))),
        "tdnmtt_range_break" => return Some(range_break(x, from, to)),
        "tdnmtt_leader" => return Some(leader(x, from, to)),
        "tdnmtt_rel_retrace" => return Some(rel_retrace(x, from, to, g("basis") >= 0.5, g("fade") >= 0.5)),
        "tdnmtt_abs_retrace" => return Some(abs_retrace(x, from, to)),
        "tdnmtt_level10" => return Some(level10(x, from, to, n("level"), g("fill") >= 0.5)),
        "tdnmtt_plurality" => return Some(match g("form").round() as u8 { 0 => plurality(x, from, to, n("len"), g("band"), n("look")), f => plurality_form(x, from, to, n("len"), f == 8) }),
        "tdnmtt_tdst" => return Some(tdst(x, from, to, n("setup_n"), n("look"), n("fail_days"))),
        "tdnmtt_spring_lv_pr" => return Some(spring(x, from, to, g("pct"), g("base") >= 0.5)),
        "tdnmtt_lv" => return Some(lv(x, from, to, n("highs"), g("fade") >= 3.5)),
        "tdnmtt_point_reversal" => return Some(if g("key") >= 0.5 { key_reversal(x, from, to) } else { point_reversal(x, from, to, n("days"), g("gaps").round() as u8) }),
        "tdnmtt_tdt" => return Some(tdt(x, from, to)),
        "tdnmtt_pivot" => return Some(pivot(x, from, to, n("days"))),
        "tdnmtt_pressure" => return Some(pressure(x, from, to, n("len"), n("roc"), g("band"))),
        "tdnmtt_tdma1" if g("form") > 1000. => return Some(tdma1_1994(x, from, to, n("look"), 3, 4)),
        "tdnmtt_tdma1" => return Some(tdma1(x, from, to, n("look"), n("len"), n("days"))),
        "tdnmtt_tdma2" => return Some(tdma2(x, from, to, n("fast"), n("slow"))),
        "tdnmtt_tj" | "tdnmtt_carrie" | "tdnmtt_meghan" | "tdnmtt_rocke" => return Some(if id == "tdnmtt_tj" && g("partial") >= 0.5 { tj_partial(x, from, to, g("tick") * x.market_tick()) } else { tudor(x, from, to, id, g("tick") * x.market_tick()) }),
        _ => {}
    }
    if id.starts_with("tdnmtt_trap") && g("exit") >= 0.5 {
        let t = trap(x, from, to, short, if g("tick") < 0. { 0.05 } else { g("tick") }, g("ref_true") >= 0.5, g("skip_both") >= 0.5);
        return Some(trap_hold(x, to, t, g("exit").round() as u8));
    }
    // intraday wave 1: minute path (default); tick −1 = the market's tick there, the old 0.05 on path 0
    if id.starts_with("tdnmtt_trap") && g("path") >= 0.5 { return Some(trap_minutes(x, from, to, short, if g("tick") < 0. { x.market_tick() } else { g("tick") }, g("ref_true") >= 0.5)); }
    if id.starts_with("tdnmtt_trap") { return Some(trap(x, from, to, short, if g("tick") < 0. { 0.05 } else { g("tick") }, g("ref_true") >= 0.5, g("skip_both") >= 0.5)); }
    let u = |k: &str| g(k).round() as usize;
    let ver = if id.starts_with("tdnmtt_seq") { Ver::Nmtt } else if id.starts_with("tdnmtt_combo1") { Ver::Combo1 } else { Ver::Combo2 };
    let cfg = Cfg { ver, setup_n: u("setup_n").max(5), look: u("look").max(1), cd_n: u("cd_n").max(8), cd_look: u("cd_look").max(1),
        mult: g("mult"), q13: if ver == Ver::Nmtt { u("q13") as u8 } else { 0 }, term_open: g("term_open").round() == 1.0, term_low: g("term_open") >= 1.5, cnt_close: false };
    let ex = ExitCfg { nsta: false, entry: u("entry") as u8, stop_kind: 1, stop_closes: u("stop_closes"), e3_true: g("e3_true") >= 0.5 };
    Some(run_countdown(x, from, to, short, &cfg, &ex))
}

// ---- intraday wave 1
/// TD Trap on real 1-minute bars: open inside the prior (true) range; buy stop one tick above it and sell stop one tick
/// below it are both live from the open; the first one touched is the day's trade (a minute reaching both without opening
/// through one: unknown order, no trade); out on the close. The long card keeps the upside trades, the short card the
/// downside ones. Days without minute data make no trade.
fn trap_minutes(x: &Ctx, from: usize, to: usize, short: bool, tick: f64, true_ref: bool) -> Vec<Trade> {
    use crate::intraday::{day_trade, filled, stop_entry_day_at, Level};
    if x.minutes.is_none() { return vec![]; }
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out = vec![];
    for i in from.max(2)..=to {
        let (hi, lo) = if true_ref { (h[i - 1].max(c[i - 2]), l[i - 1].min(c[i - 2])) } else { (h[i - 1], l[i - 1]) };
        if !(o[i] <= hi && o[i] >= lo) { continue; }
        let Some(b) = crate::intraday_w2b::day(x, i) else { continue }; // intraday wave 3: days rejected by the daily-range check (R4 #361 (2), #362) make no trade
        let lv = [Level { up: true, px: hi + x.dollars(i, tick) }, Level { up: false, px: lo - x.dollars(i, tick) }];
        let Some((k, px, _, a, xa)) = stop_entry_day_at(&b, 0, &lv, &|_, _| None) else { continue };
        if (k == 1) != short { continue; }
        out.push(filled(&x.r[i].ticker, day_trade(if short { -1. } else { 1. }, i, px, i, c[i], "Close of the entry day", "stop", false), a, xa));
    }
    out
}
// ---- end intraday wave 1

/// TD Trap: open inside the prior (true) range, stop one tick beyond it, out on the close.
fn trap(x: &Ctx, from: usize, to: usize, short: bool, tick: f64, true_ref: bool, skip_both: bool) -> Vec<Trade> {
    let b = Bars::new(x, to, short);
    let m = Bars::new(x, to, !short);
    let lvl = |z: &Bars, i: usize| -> (f64, f64) { if true_ref { (z.th[i - 1], z.tl[i - 1]) } else { (z.h[i - 1], z.l[i - 1]) } };
    let mut out = vec![];
    for i in from.max(1)..=to {
        let (hi, lo) = lvl(&b, i);
        if !(b.o[i] <= hi && b.o[i] >= lo) { continue; }
        let stop = hi + x.dollars(i, tick);
        if b.h[i] < stop { continue; }
        let (mhi, _) = lvl(&m, i);
        if skip_both && m.h[i] >= mhi + x.dollars(i, tick) { continue; }
        let (px, ex) = (b.px(stop), b.px(b.c[i]));
        out.push(Trade { dir: b.s, legs: vec![Leg { i, px, w: 1. }], exit_i: i, exit_px: ex, reason: "Close of the entry day".into(),
            entry_kind: "stop", signal_i: i, open: false, exits: vec![] });
    }
    out
}

/// pdf 169 generic exits for the trap entries; one position at a time, no stop is printed.
fn trap_hold(x: &Ctx, to: usize, trades: Vec<Trade>, kind: u8) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let (mut out, mut busy) = (vec![], None::<usize>);
    for t in trades {
        let (i, d, e) = (t.signal_i, t.dir, t.legs[0].px);
        if busy.is_some_and(|b| i <= b) { continue; }
        let hit = (i..=to).find_map(|j| match kind {
            1 => (j >= i + 2 && j >= 3 && (j - 2..=j).all(|k| (c[k] - c[k - 1]) * d > 0.)).then(|| (j, c[j])),
            2 => (j > i && (o[j] - e) * d > 0.).then(|| (j, o[j])),
            _ => {
                let level = c[j - 1] + d * 2. * (h[j - 1] - l[j - 1]);
                let from = if j == i { e } else { o[j] };
                ((if d > 0. { h[j] } else { l[j] } - level) * d >= 0.).then(|| (j, if (from - level) * d > 0. { from } else { level }))
            }
        });
        let t = match hit { Some((j, px)) => exit(t, j, px, "exit signal"), None => still_open(t, x, to) };
        busy = Some(t.exit_i);
        out.push(t);
    }
    out
}

// ---- R4 #1085: TDST, TD Moving Averages, Tudor systems (second implementations: authors/conv-1123/k6-held/*_ref.py)
pub(crate) fn entry(d: f64, i: usize, px: f64, kind: &'static str) -> Trade {
    Trade { dir: d, legs: vec![Leg { i, px, w: 1. }], exit_i: i, exit_px: px, reason: String::new(), entry_kind: kind, signal_i: i, open: false, exits: vec![] }
}
pub(crate) fn exit(mut t: Trade, i: usize, px: f64, why: &str) -> Trade { t.exit_i = i; t.exit_px = px; t.reason = why.into(); t }
pub(crate) fn still_open(t: Trade, x: &Ctx, to: usize) -> Trade { let mut t = exit(t, to, x.c[to], "open"); t.open = true; t }

fn tdst(x: &Ctx, from: usize, to: usize, need: usize, look: usize, days: usize) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    // index 0: upside level (from a buy Setup), 1: downside level (from a sell Setup)
    let (mut level, mut run, mut ext) = ([None::<f64>; 2], [0usize; 2], [0.0f64; 2]);
    let mut pos: Option<(Trade, bool)> = None;
    let mut out = vec![];
    for i in 1..=to {
        let (th, tl) = (h[i].max(c[i - 1]), l[i].min(c[i - 1]));
        for (k, d) in [1.0f64, -1.0].into_iter().enumerate() {
            if i >= look && (c[i] - c[i - look]) * d < 0. {
                let e = if k == 0 { th } else { tl };
                ext[k] = if run[k] == 0 { e } else if k == 0 { ext[k].max(e) } else { ext[k].min(e) };
                run[k] += 1;
                if run[k] >= need { level[k] = Some(ext[k]); }
            } else { run[k] = 0; }
        }
        let mut sig = 0.0f64;
        for (k, d) in [1.0f64, -1.0].into_iter().enumerate() {
            if level[k].is_some_and(|v| (c[i] - v) * d > 0.) { level[k] = None; sig = d; }
        }
        if let Some((t, followed)) = pos.as_mut() {
            let (d, e) = (t.dir, t.signal_i);
            if (if d > 0. { h[i] > h[e] } else { l[i] < l[e] }) { *followed = true; }
            let gap = i == e + 1 && if d > 0. { o[i] < l[e] && h[i] < l[e] } else { o[i] > h[e] && l[i] > h[e] };
            let why = if sig == -d { Some("opposite TDST signal") } else if gap { Some("unfilled gap against the breakout") }
                else if !*followed && i - e >= days { Some("no follow-through") } else { None };
            if let Some(why) = why { out.push(exit(pos.take().unwrap().0, i, c[i], why)); }
        }
        if sig != 0. && pos.is_none() && i >= from && i < to { pos = Some((entry(sig, i, c[i], "close"), false)); }
    }
    if let Some((t, _)) = pos { out.push(still_open(t, x, to)); }
    out
}

fn plurality(x: &Ctx, from: usize, to: usize, len: usize, band: f64, look: usize) -> Vec<Trade> {
    let (o, c) = (&x.o, &x.c);
    let step = |a: f64, b: f64| if a > b { 1.0 } else if a < b { -1.0 } else { 0.0 };
    let mut armed = [false; 2]; // 0 buy, 1 sell
    let mut pos: Option<Trade> = None;
    let mut out = vec![];
    for i in len.max(look)..=to {
        let v: f64 = (i + 1 - len..=i).map(|k| step(c[k], o[k]) + step(c[k], c[k - 1])).sum();
        for (k, d) in [1.0f64, -1.0].into_iter().enumerate() {
            if v * d < -band { armed[k] = true; }
            if v * d > 0. { armed[k] = false; }
            if !(armed[k] && v * d < 0. && (c[i] - c[i - look]) * d > 0.) { continue; }
            armed[k] = false;
            if i < from || pos.as_ref().is_some_and(|t| t.dir == d) { continue; }
            if let Some(t) = pos.take() { out.push(exit(t, i, c[i], "opposite signal")); }
            if i < to { pos = Some(entry(d, i, c[i], "close")); }
        }
    }
    if let Some(t) = pos { out.push(still_open(t, x, to)); }
    out
}

/// Fig 1.9a (eight = false) and the eight-variable Fig 1.10 (eight = true), pdf 31-32.
fn plurality_form(x: &Ctx, from: usize, to: usize, len: usize, eight: bool) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let step = |a: f64, b: f64| if a > b { 1.0 } else if a < b { -1.0 } else { 0.0 };
    let day = |k: usize| step(c[k], o[k]) + step(c[k], c[k - 1]) + if !eight { 0. } else {
        // rows 5-8 count "less" as -1 and "greater" as +1 on different pairs
        step(c[k], c[k - 3]) + (if h[k] > h[k - 2] { 1. } else { 0. }) - (if l[k] < l[k - 2] { 1. } else { 0. })
    };
    let v = |i: usize| (i + 1 - len..=i).map(day).sum::<f64>();
    reversing(x, from, to, |i| {
        if i < len + 3 { return None; }
        let now = v(i);
        if !eight { return (now.abs() > 3.5).then(|| -now.signum()); }
        let was = v(i - 1);
        (was.abs() >= 6. && (was - now) * was.signum() > 0.).then(|| -was.signum())
    })
}

/// TD Price Oscillator Qualifier on day i for side d: the level traded through, if any.
pub(crate) fn tdpoq(x: &Ctx, i: usize, d: f64) -> Option<f64> {
    if i < 2 { return None; }
    let (o, h, l, c, u) = (&x.o, &x.h, &x.l, &x.c, i - 1);
    if (c[u] - c[u - 1]) * d <= 0. { return None; }
    if d > 0. { let level = h[u].max(c[u - 1]); (o[i] <= h[u] && h[i] > level).then_some(level) }
    else { let level = l[u].min(c[u - 1]); (o[i] >= l[u] && l[i] < level).then_some(level) }
}

// Oscillators as distance from their middle value; NaN until defined.
fn roc(x: &Ctx, len: usize, two: bool) -> Vec<f64> {
    (0..x.c.len()).map(|i| {
        if i < len { return f64::NAN; }
        let ratio = |s: &[f64]| s[i] / s[i - len] * 100. - 100.;
        let one = ratio(&x.c);
        if !two || one == 0. { one } else if one > 0. { ratio(&x.h) } else { ratio(&x.l) }
    }).collect()
}

fn rei(x: &Ctx, len: usize, alternate: bool, adjust: bool) -> Vec<f64> {
    let (h, l, c, n) = (&x.h, &x.l, &x.c, x.c.len());
    let s = if adjust { 8 - len.clamp(4, 8) } else { 0 };
    let (mut up, mut all, mut ok) = (vec![0.; n], vec![0.; n], vec![true; n]);
    for i in 8..n {
        let (a, b) = (h[i] - h[i - 2], l[i] - l[i - 2]);
        let first = (h[i] >= l[i - 5 + s] || h[i] >= l[i - 6 + s]) && (l[i] <= h[i - 5 + s] || l[i] <= h[i - 6 + s]);
        let second = (h[i - 2] >= c[i - 7 + s] || h[i - 2] >= c[i - 8 + s]) && (l[i - 2] <= c[i - 7 + s] || l[i - 2] <= c[i - 8 + s]);
        (up[i], all[i], ok[i]) = (a + b, a.abs() + b.abs(), first || second);
    }
    (0..n).map(|i| {
        if i < len + 7 { return f64::NAN; }
        // the alternate method also drops the day before a failed day, known only once that later day has closed
        let num: f64 = (i + 1 - len..=i).filter(|&k| ok[k] && !(alternate && k < i && !ok[k + 1])).map(|k| up[k]).sum();
        let den: f64 = all[i + 1 - len..=i].iter().sum();
        if den > 0. { 100. * num / den } else { f64::NAN }
    }).collect()
}

fn demarker(x: &Ctx, len: usize, two: bool) -> Vec<f64> {
    let (h, l, c) = (&x.h, &x.l, &x.c);
    let day = |k: usize| if two {
        ((h[k] - c[k - 1]).max(0.) + (c[k] - l[k]).max(0.), (c[k - 1] - l[k]).max(0.) + (h[k] - c[k]).max(0.))
    } else { ((h[k] - h[k - 1]).max(0.), (l[k - 1] - l[k]).max(0.)) };
    (0..c.len()).map(|i| {
        if i < len { return f64::NAN; }
        let (b, s) = (i + 1 - len..=i).map(day).fold((0., 0.), |a: (f64, f64), v| (a.0 + v.0, a.1 + v.1));
        if b + s > 0. { 100. * b / (b + s) - 50. } else { f64::NAN }
    }).collect()
}

/// Mild reading beyond the band arms the qualifier; it stays armed until the cancel level or a severe reading.
/// Day i trades on the state of the closes up to i-1.
fn poq(x: &Ctx, from: usize, to: usize, v: &[f64], band: f64, cancel: f64, severe: usize, alt: bool) -> Vec<Trade> {
    let (h, l, c) = (&x.h, &x.l, &x.c);
    let (mut armed, mut run) = ([false; 2], [0usize; 2]); // 0 buy, 1 sell
    let mut pos: Option<Trade> = None;
    let mut out = vec![];
    for i in 0..=to {
        for (k, d) in [1.0f64, -1.0].into_iter().enumerate() {
            if !(armed[k] && i >= from) { continue; }
            let Some(px) = tdpoq(x, i, d) else { continue };
            armed[k] = false;
            turn(&mut pos, &mut out, d, i, px, "stop");
        }
        for (k, d) in [1.0f64, -1.0].into_iter().enumerate() {
            if v[i] * d < -band {
                run[k] += 1;
                armed[k] = run[k] < severe;
            } else {
                if alt && run[k] >= severe && i >= 2 && (if d > 0. { c[i] < c[i - 2] || l[i] < l[i - 2] } else { c[i] > c[i - 2] || h[i] > h[i - 2] }) { armed[k] = true; }
                run[k] = 0;
            }
            if v[i] * d > cancel { armed[k] = false; }
        }
    }
    if let Some(t) = pos { out.push(still_open(t, x, to)); }
    out
}

fn fib_intraday(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out = vec![];
    for i in from.max(2)..=to {
        let (th, tl) = (h[i - 1].max(c[i - 2]), l[i - 1].min(c[i - 2]));
        let tr = th - tl;
        // the two sides cannot both qualify: no open is under tl+.382tr and over th-.382tr = tl+.618tr
        for (d, base) in [(1.0f64, tl), (-1.0, th)] {
            let (level, target) = (base + d * 0.382 * tr, base + d * 0.618 * tr);
            let reach = |v: f64| if d > 0. { h[i] >= v } else { l[i] <= v };
            if (o[i] - level) * d >= 0. || !reach(level) || (if d > 0. { h[i] == level } else { l[i] == level }) { continue; }
            let t = entry(d, i, level, "stop");
            out.push(if reach(target) { exit(t, i, target, "target") } else { exit(t, i, c[i], "close of the entry day") });
        }
    }
    out
}

fn double_point(x: &Ctx, from: usize, to: usize, stop: bool) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut last = [None::<f64>; 2]; // previous TD Point: 0 low, 1 high
    let mut waiting = [None::<f64>; 2]; // entry=1: stop beyond the second point
    let mut pos: Option<Trade> = None;
    let mut out = vec![];
    for i in 2..=to {
        if stop && i >= from {
            let mut hit = vec![];
            for (k, d, far) in [(0usize, 1.0f64, h), (1, -1.0, l)] {
                if let Some(v) = waiting[k] { if (far[i] - v) * d > 0. { hit.push((d, if (o[i] - v) * d > 0. { o[i] } else { v })); waiting[k] = None; } }
            }
            if let [(d, px)] = hit[..] { turn(&mut pos, &mut out, d, i, px, "stop"); }
        }
        let j = i - 1;
        let mut signal = vec![];
        for (k, d, a, far) in [(0usize, 1.0f64, l, h), (1, -1.0, h, l)] {
            if (a[j - 1] - a[j]) * d > 0. && (a[i] - a[j]) * d > 0. {
                if last[k].is_some_and(|p| (a[j] - p) * d > 0.) { signal.push(d); waiting[k] = Some(far[j]); }
                last[k] = Some(a[j]);
            }
        }
        if !stop && i >= from && i < to { if let [d] = signal[..] { turn(&mut pos, &mut out, d, i, c[i], "close"); } }
    }
    if let Some(t) = pos { out.push(still_open(t, x, to)); }
    out
}

fn channels(x: &Ctx, from: usize, to: usize, kind: u8, stock: bool) -> Vec<Trade> {
    let (h, l, c) = (&x.h, &x.l, &x.c);
    let median = |a: &[f64], i: usize| { let mut w = [a[i - 4], a[i - 3], a[i - 2], a[i - 1], a[i]]; w.sort_by(f64::total_cmp); w[2] };
    let first = if kind == 3 { 6 } else { 2 };
    let mut pos: Option<Trade> = None;
    let mut out = vec![];
    for i in from.max(first)..=to {
        let avg = |a: &[f64]| (a[i] + a[i - 1] + a[i - 2]) / 3.;
        let (up, down) = match kind {
            1 => (avg(l) * if stock { 1.11 } else { 1.03 }, avg(h) * if stock { 0.89 } else { 0.97 }),
            3 => (1.015 * (median(h, i) + median(h, i - 1) + median(h, i - 2)) / 3., 0.985 * (median(l, i) + median(l, i - 1) + median(l, i - 2)) / 3.),
            _ => (avg(h) * if stock { 1.05 } else { 1.005 }, avg(l) * if stock { 0.95 } else { 0.995 }),
        };
        let side = if c[i] > up { -1.0 } else if c[i] < down { 1.0 } else { 0.0 };
        if pos.as_ref().is_some_and(|t| side != t.dir) { out.push(exit(pos.take().unwrap(), i, c[i], if side == 0. { "close back inside" } else { "opposite signal" })); }
        if side != 0. && pos.is_none() && i < to { pos = Some(entry(side, i, c[i], "close")); }
    }
    if let Some(t) = pos { out.push(still_open(t, x, to)); }
    out
}

fn double_range(x: &Ctx, from: usize, to: usize, mult: f64) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut pos: Option<Trade> = None;
    let mut out = vec![];
    for i in from.max(5)..=to {
        let tr = h[i - 1].max(c[i - 2]) - l[i - 1].min(c[i - 2]);
        let mut hit = vec![];
        for (d, far) in [(-1.0f64, h), (1.0, l)] {
            // d = the trade; the move being faded ran the other way
            let level = c[i - 1] - d * mult * tr;
            if (c[i - 1] - c[i - 5]) * d < 0. && (level - far[i]) * d > 0. { hit.push((d, if (level - o[i]) * d > 0. { o[i] } else { level })); }
        }
        if let [(d, px)] = hit[..] { turn(&mut pos, &mut out, d, i, px, "limit"); }
    }
    if let Some(t) = pos { out.push(still_open(t, x, to)); }
    out
}

fn range_break(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    (from.max(1)..=to).filter_map(|i| {
        let j = i - 1;
        let extra = if c[j] > o[j] { h[j] } else if c[j] < o[j] { l[j] } else { c[j] };
        let half = (h[j] + l[j] + c[j] + extra) / 2.;
        // an open on the level is not outside it; dm_gt keeps float noise from making a tie a signal
        let d = if crate::connors::dm_gt(o[i], half - l[j], o[i]) { 1.0 } else if crate::connors::dm_gt(half - h[j], o[i], o[i]) { -1.0 } else { return None };
        Some(exit(entry(d, i, o[i], "open"), i, c[i], "close of the entry day"))
    }).collect()
}

/// Prices seen from one side: `s` = -1 negates them, so every downside rule is the upside rule.
struct Side { s: f64, t: f64, o: Vec<f64>, h: Vec<f64>, l: Vec<f64>, c: Vec<f64> }
impl Side {
    fn new(x: &Ctx, to: usize, s: f64) -> Side {
        let m = |v: &[f64]| v[..=to].iter().map(|a| s * a).collect::<Vec<f64>>();
        let (h, l) = if s > 0. { (m(&x.h), m(&x.l)) } else { (m(&x.l), m(&x.h)) };
        Side { s, t: 2. * x.market_tick(), o: m(&x.o), h, l, c: m(&x.c) }
    }
    /// TD Line qualifiers (pdf 105-106): where an upside break of `level` on day i is first qualified.
    fn qualified(&self, i: usize, level: f64) -> Option<f64> {
        let (o, h, c, t) = (self.o[i], self.h[i], &self.c, self.t);
        let brk = o.max(level + t);
        let demand = c[i - 1] + (c[i - 1] - self.l[i - 1].min(c[i - 2]));
        let at = if c[i - 1] < c[i - 2] { brk }
            else if o > level { o + t }
            else if level > demand { brk.max(demand + t) }
            else { return None };
        crate::connors::dm_ge(h, at, h).then_some(at) // a stop at exactly the high fills; float noise must not block it
    }
}

/// Per day: (low day, 0.382 level, target) of the latest recent low, seen from side `b`.
fn retrace_levels(b: &Side) -> Vec<Option<(usize, f64, f64)>> {
    let mut out = vec![None; b.c.len()];
    let mut cur: Option<(usize, f64, f64)> = None;
    for i in 3..b.c.len() {
        let k = i - 2;
        if b.l[k] < b.l[k - 1] && b.l[k] < b.l[k + 1] {
            let low = b.l[k];
            cur = (k.saturating_sub(200)..k).rev().find(|&j| b.l[j] < low).map(|j| {
                let m = (j + 1..k).max_by(|&p, &q| b.h[p].total_cmp(&b.h[q])).unwrap_or(k - 1);
                let r = b.h[m] - low;
                let first = low + 0.382 * r;
                let second = low + 0.618 * r;
                (k, first, if b.c[m] > first && b.c[m] < second { b.c[m] } else { second })
            });
        }
        // the low is broken: its levels are void
        if cur.is_some_and(|(k, ..)| b.l[i - 1] < b.l[k]) { cur = None; }
        out[i] = cur;
    }
    out
}

fn rel_retrace(x: &Ctx, from: usize, to: usize, critical: bool, fade: bool) -> Vec<Trade> {
    let sides = [Side::new(x, to, 1.), Side::new(x, to, -1.)];
    let lv = [retrace_levels(&sides[0]), retrace_levels(&sides[1])];
    let mut out = vec![];
    let mut used = [usize::MAX; 2];
    let mut pos: Option<(usize, f64, usize, Trade)> = None; // side, target, entry day, trade
    let mut free = from.max(3);
    for i in from.max(3)..=to {
        if let Some((n, target, e, t)) = pos.take() {
            let (b, level) = (&sides[n], lv[n][e].unwrap().1);
            let other = lv[1 - n][e].map(|v| v.1).filter(|&v| sides[1 - n].h[e] >= v);
            let next = i == e + 1;
            let done = if next && b.o[i] < level { Some((b.o[i], "cancelled at the open")) }
                else if b.h[i] >= target { Some((b.o[i].max(target), "target")) }
                else if next && other.is_some_and(|v| b.o[i] < b.c[e] && b.c[i] < -v) { Some((b.c[i], "cancelled: other side broke")) }
                else if next && b.h[i] <= b.h[e] { Some((b.c[i], "cancelled: no follow-through")) }
                else if b.c[i] < level { Some((b.c[i], "closed back through the level")) }
                else { None };
            match done {
                Some((px, why)) => { out.push(exit(t, i, b.s * px, why)); free = i + 1; }
                None => pos = Some((n, target, e, t)),
            }
        }
        if pos.is_some() || i < free { continue; }
        if critical {
            let hits: Vec<(usize, bool)> = (0..2).filter_map(|n| {
                let (k, level, target) = lv[n][i - 1]?;
                let b = &sides[n];
                (used[n] != k && b.c[i - 1] > level && b.c[i - 2] <= level && b.o[i] < target).then_some((n, b.o[i] > level))
            }).collect();
            let [(n, confirmed)] = hits[..] else { continue };
            let (b, (k, level, target)) = (&sides[n], lv[n][i - 1].unwrap());
            used[n] = k;
            if !confirmed {
                // [Not from the book] exit of a faded failure: the close of the same day
                if fade { out.push(exit(entry(-b.s, i, b.s * b.o[i], "open"), i, x.c[i], "failed break faded: close of the day")); free = i + 1; }
                continue;
            }
            let t = entry(b.s, i, b.s * b.o[i], "open");
            if b.h[i] >= target { out.push(exit(t, i, b.s * target, "target")); free = i + 1; }
            else if b.c[i] < level { out.push(exit(t, i, b.s * b.c[i], "closed back through the level")); free = i + 1; }
            else { pos = Some((n, target, i - 1, t)); } // keyed on the breakout day: its level holds, no next-day cancellations
            continue;
        }
        let hits: Vec<(usize, f64, f64)> = (0..2).filter_map(|n| {
            let (k, level, target) = lv[n][i]?;
            if used[n] == k { return None; }
            let at = sides[n].qualified(i, level)?;
            (at < target).then_some((n, at, target))
        }).collect();
        let [(n, at, target)] = hits[..] else { continue };
        let b = &sides[n];
        let (level, k) = (lv[n][i].unwrap().1, lv[n][i].unwrap().0);
        used[n] = k;
        let t = entry(b.s, i, b.s * at, "stop");
        if b.h[i] >= target { out.push(exit(t, i, b.s * target, "target")); free = i + 1; }
        else if b.c[i] < level { out.push(exit(t, i, b.s * b.c[i], "closed back through the level")); free = i + 1; }
        else { pos = Some((n, target, i, t)); }
    }
    if let Some((.., t)) = pos { out.push(still_open(t, x, to)); }
    out
}

fn abs_retrace(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    // side 0 buys above 1.382 x the lowest low, side 1 sells below 0.618 x the highest high
    let sides = [Side::new(x, to, 1.), Side::new(x, to, -1.)];
    let mut ext = [0usize, 0];
    let mut out = vec![];
    let mut pos: Option<(usize, f64, f64, Trade)> = None; // side, level, target (both mirrored), trade
    for i in 1..=to {
        let mut levels = [(0., 0.); 2];
        for n in 0..2 {
            let k = ext[n];
            let price = if n == 0 { x.l[k] } else { x.h[k] };
            let gap = k + 1 < i && if n == 0 { x.l[k + 1] > x.h[k] } else { x.h[k + 1] < x.l[k] };
            let v = if gap { x.c[k] } else { price };
            let (a, b) = if n == 0 { (1.382, 1.618) } else { (0.618, 0.382) };
            levels[n] = (sides[n].s * a * v, sides[n].s * b * v);
        }
        if x.l[i] < x.l[ext[0]] { ext[0] = i; }
        if x.h[i] > x.h[ext[1]] { ext[1] = i; }
        if i < from.max(2) { continue; }
        if let Some((n, level, target, t)) = pos.take() {
            let b = &sides[n];
            if b.h[i] >= target { out.push(exit(t, i, b.s * b.o[i].max(target), "target")); }
            else if b.c[i] < level { out.push(exit(t, i, x.c[i], "closed back through the level")); }
            else { pos = Some((n, level, target, t)); }
            continue;
        }
        let hits: Vec<usize> = (0..2).filter(|&n| {
            let (b, (level, target)) = (&sides[n], levels[n]);
            b.c[i] > level && b.c[i - 1] <= level && b.c[i] < target && b.qualified(i, level).is_some()
        }).collect();
        if let [n] = hits[..] {
            if i < to { pos = Some((n, levels[n].0, levels[n].1, entry(sides[n].s, i, x.c[i], "close"))); }
        }
    }
    if let Some((.., t)) = pos { out.push(still_open(t, x, to)); }
    out
}

fn leader(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    const N: usize = 252;
    // +1 new closing high, -1 new closing low; a missing index bar in the window gives 0
    let side = |v: &[f64], i: usize| {
        let w = &v[i - N..i];
        if !v[i].is_finite() || w.iter().any(|a| !a.is_finite()) { 0 }
        else if w.iter().all(|&a| v[i] > a) { 1 } else if w.iter().all(|&a| v[i] < a) { -1 } else { 0 }
    };
    let mut out = vec![];
    let mut pos: Option<(f64, Trade)> = None;
    for i in from.max(N + 1)..=to {
        let j = i - 1;
        let stock = side(&x.c, j);
        if stock == 0 || side(&x.bench_c, j) != -stock { continue; }
        let d = stock as f64;
        if pos.as_ref().is_some_and(|p| p.0 == d) { continue; }
        if let Some((_, t)) = pos.take() { out.push(exit(t, i, x.o[i], "opposite signal")); }
        pos = Some((d, entry(d, i, x.o[i], "open")));
    }
    if let Some((_, t)) = pos { out.push(still_open(t, x, to)); }
    out
}

fn level10(x: &Ctx, from: usize, to: usize, level: usize, at_close: bool) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    // per side (0 = high point, sell; 1 = low point, buy): point bar, break bar, armed
    let mut st = [(None::<usize>, None::<usize>, false); 2];
    let mut pos: Option<Trade> = None;
    let mut out = vec![];
    for i in 1..=to {
        let mut hit = vec![];
        for (k, up, far, near) in [(0usize, 1.0f64, h, l), (1, -1.0, l, h)] {
            let (point, broke, armed) = &mut st[k];
            if *armed && (near[i - 1] - near[i]) * up > 0. {
                let v = near[i - 1];
                hit.push((-up, if at_close { c[i] } else if (v - o[i]) * up > 0. { o[i] } else { v }));
                *armed = false;
            }
            if let Some(p) = *point {
                match *broke {
                    None if (far[i] - far[p]) * up > 0. => *broke = Some(i),
                    Some(b) if i == b + 1 => {
                        *armed = (far[i] - far[p]) * up > 0. && (c[b] - c[p]) * up > 0. && (c[i] - c[b]) * up > 0.;
                        *point = None;
                    }
                    _ => {}
                }
            }
            // a point is known `level` bars later
            if i >= 2 * level {
                let p = i - level;
                if (p - level..=i).all(|j| j == p || (far[p] - far[j]) * up > 0.) { (*point, *broke) = (Some(p), None); }
            }
        }
        if i >= from { if let [(d, px)] = hit[..] { turn(&mut pos, &mut out, d, i, px, if at_close { "close" } else { "stop" }); } }
    }
    if let Some(t) = pos { out.push(still_open(t, x, to)); }
    out
}

fn turn(pos: &mut Option<Trade>, out: &mut Vec<Trade>, d: f64, i: usize, px: f64, kind: &'static str) {
    if pos.as_ref().is_some_and(|t| t.dir == d) { return; }
    if let Some(t) = pos.take() { out.push(exit(t, i, px, "opposite signal")); }
    *pos = Some(entry(d, i, px, kind));
}

/// R4 #1410: the order of the two stops is read from 1-minute bars (NIFTY: the futures minutes, fut1). A minute reaching
/// both without opening through one has no known order: the day is skipped. A day without minute data places no order.
fn spring(x: &Ctx, from: usize, to: usize, pct: f64, open_base: bool) -> Vec<Trade> {
    use crate::intraday::{first_touch, Level, Touch};
    if x.minutes.is_none() { return vec![]; }
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let range = |i: usize| h[i].max(c[i - 1]) - l[i].min(c[i - 1]);
    let mut book = crate::intraday_ep::Book::default();
    for i in from.max(6)..=to {
        let r = range(i - 1);
        if !(2..=4).all(|k| r < range(i - k)) { continue; }
        let base = if open_base { o[i] } else { c[i - 1] };
        let Some(m) = crate::intraday_w2b::day(x, i) else { continue };
        let s = crate::fut1::minute_shift(&x.r[i].date); // futures minutes are raw, the daily bars back-adjusted
        let lv = [Level { up: true, px: base + pct * r - s }, Level { up: false, px: base - pct * r - s }];
        let Touch::Hit { k, bar, px } = first_touch(&m, 0, &lv) else { continue };
        let mut fill = |k: usize, bar: usize, px: f64| {
            book.at_touch(&x.r[i].ticker, &m[bar], px);
            book.enter(if k == 0 { 1.0 } else { -1.0 }, i, px + s, "stop", "opposite signal");
        };
        fill(k, bar, px);
        // the other stop stays live: reached later the same day it is the opposite signal
        if let Touch::Hit { bar, px, .. } = first_touch(&m, bar, &lv[1 - k..2 - k]) { fill(1 - k, bar, px); }
    }
    book.finish(to, c[to])
}

/// Signals confirmed by the next open beyond their level; `signals(i)` gives (side, level) pairs at the close of bar i.
fn confirmed(x: &Ctx, from: usize, to: usize, start: usize, mut signals: impl FnMut(usize) -> Vec<(f64, f64)>) -> Vec<Trade> {
    let o = &x.o;
    let (mut pos, mut out, mut sig) = (None, vec![], Vec::<(f64, f64)>::new());
    for i in start..=to {
        if let Some(&(d, _)) = sig.iter().find(|&&(d, level)| i >= from && (o[i] - level) * d > 0.) {
            turn(&mut pos, &mut out, d, i, o[i], "open");
        }
        sig = signals(i);
    }
    if let Some(t) = pos { out.push(still_open(t, x, to)); }
    out
}

fn lv(x: &Ctx, from: usize, to: usize, n: usize, fade: bool) -> Vec<Trade> {
    let (h, l, c) = (&x.h, &x.l, &x.c);
    confirmed(x, from, to, n.max(5), |i| [(1.0f64, h), (-1.0, l)].into_iter().filter_map(|(d, a)| {
        let beyond = |m: usize| (c[i] - a[i - m..i].iter().fold(f64::NEG_INFINITY, |t, v| t.max(v * d)) * d) * d > 0.;
        if (c[i - 5] - c[i - 1]) * d <= 0. { return None; }
        // pdf 126: beyond 7 but not all n should fail; the fade takes the next open (no level to confirm)
        if fade { return (beyond(7) && !beyond(n)).then_some((-d, d * f64::INFINITY)); }
        beyond(n).then(|| (d, a[i - n..i].iter().fold(f64::NEG_INFINITY, |t, v| t.max(v * d)) * d))
    }).collect())
}

fn point_reversal(x: &Ctx, from: usize, to: usize, days: usize, gaps: u8) -> Vec<Trade> {
    let (h, l, c) = (&x.h, &x.l, &x.c);
    let mut point = [None::<(usize, f64)>; 2]; // (bar, level): 0 after a lower low, 1 after a higher high
    confirmed(x, from, to, 4, |i| {
        let mut s = vec![];
        for (k, d, a) in [(0, 1.0f64, l), (1, -1.0, h)] {
            if (a[i - 1] - a[i]) * d > 0. { point[k] = Some((i, c[i - 4..i].iter().fold(f64::NEG_INFINITY, |m, v| m.max(v * d)) * d)); }
            let Some((p, level)) = point[k] else { continue };
            if i - p <= days && (c[i] - level) * d > 0. {
                point[k] = None;
                // pdf 128: gaps toward the level whose far edge is still short of it
                let short_gaps = (p + 1..=i).filter(|&j| { let (near, prev) = if d > 0. { (l[j], h[j - 1]) } else { (h[j], l[j - 1]) };
                    (near - prev) * d > 0. && (level - near) * d > 0. }).count();
                if gaps == 0 || short_gaps < 2 { s.push((d, level)); }
                else if gaps == 2 { s.push((-d, d * f64::INFINITY)); }
            }
        }
        s
    })
}

/// pdf 164: a new low closing above all 4 prior closes, then a buy stop at that day's high (mirror).
fn key_reversal(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let (mut pos, mut out) = (None, vec![]);
    for i in from.max(5)..=to {
        let u = i - 1;
        for (d, a, far) in [(1.0f64, l, h), (-1.0, h, l)] {
            let level = far[u];
            if (a[u - 1] - a[u]) * d > 0. && c[u - 4..u].iter().all(|&v| (c[u] - v) * d > 0.) && (far[i] - level) * d > 0. {
                let (px, kind) = if (o[i] - level) * d > 0. { (o[i], "open") } else { (level, "stop") };
                turn(&mut pos, &mut out, d, i, px, kind);
            }
        }
    }
    if let Some(t) = pos { out.push(still_open(t, x, to)); }
    out
}

pub(crate) fn mean(v: &[f64], i: usize, n: usize) -> f64 { v[i + 1 - n..=i].iter().fold(0., |s, a| s + a) / n as f64 }

/// Close-filled signals that reverse the position.
pub(crate) fn reversing(x: &Ctx, from: usize, to: usize, mut signal: impl FnMut(usize) -> Option<f64>) -> Vec<Trade> {
    let (mut pos, mut out): (Option<Trade>, _) = (None, vec![]);
    for i in from..=to {
        let Some(d) = signal(i) else { continue };
        if pos.as_ref().is_some_and(|t| t.dir == d) { continue; }
        if let Some(t) = pos.take() { out.push(exit(t, i, x.c[i], "opposite signal")); }
        if i < to { pos = Some(entry(d, i, x.c[i], "close")); }
    }
    if let Some(t) = pos { out.push(still_open(t, x, to)); }
    out
}

fn tdt(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let (h, l, c) = (&x.h, &x.l, &x.c);
    // d = 1: down closes and true highs (a close above the level sells); d = -1 is the mirror
    let level = |i: usize, d: f64| -> Option<f64> {
        let (mut n, mut reach, mut top) = (0, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for k in (1..i).rev() {
            if (c[k] - c[k - 1]) * d >= 0. { continue; }
            let true_end = if d > 0. { h[k].max(c[k - 1]) } else { -l[k].min(c[k - 1]) };
            if true_end <= reach { continue; }
            reach = true_end;
            top = top.max(c[k] * d);
            n += 1;
            if n == 3 { return Some(top * d); }
        }
        None
    };
    reversing(x, from.max(2), to, |i| {
        let hit = |d: f64| level(i, d).is_some_and(|v| (c[i] - v) * d > 0. && (c[i - 1] - v) * d <= 0.);
        match (hit(1.0), hit(-1.0)) { (true, false) => Some(-1.0), (false, true) => Some(1.0), _ => None }
    })
}

fn pivot(x: &Ctx, from: usize, to: usize, days: usize) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out = vec![];
    for i in from.max(3)..=to {
        let near = |a: &[f64], d: f64| (i.saturating_sub(days).max(1)..i - 1).rev()
            .find(|&p| (a[p - 1] - a[p]) * d > 0. && (a[p + 1] - a[p]) * d > 0.).map(|p| a[p]);
        let buy = near(l, 1.0).filter(|&v| o[i] < v && h[i] >= v);
        let sell = near(h, -1.0).filter(|&v| o[i] > v && l[i] <= v);
        let (d, px) = match (buy, sell) { (Some(v), None) => (1.0, v), (None, Some(v)) => (-1.0, v), _ => continue };
        out.push(exit(entry(d, i, px, "stop"), i, c[i], "close of the entry day"));
    }
    out
}

fn pressure(x: &Ctx, from: usize, to: usize, len: usize, roc: usize, band: f64) -> Vec<Trade> {
    if !x.has_volume { return vec![]; }
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let v: Vec<f64> = (0..=to).map(|i| {
        let vol = x.r[i].volume.unwrap_or(0.);
        if i > 0 && (o[i] / c[i - 1] - 1.).abs() > 0.08 {
            let p = c[i - 1];
            let (buy, sell) = ((h[i] - p).max(0.) + (c[i] - l[i]).max(0.), (h[i] - c[i]).max(0.) + (p - l[i]).max(0.));
            if buy + sell > 0. { (buy - sell) / (buy + sell) * vol } else { 0. }
        } else if h[i] > l[i] { (c[i] - o[i]) / (h[i] - l[i]) * vol } else { 0. }
    }).collect();
    let share: Vec<f64> = (0..=to).map(|i| {
        if i + 1 < len { return f64::NAN; }
        let w = &v[i + 1 - len..=i];
        let total: f64 = w.iter().map(|a| a.abs()).sum();
        if total > 0. { w.iter().filter(|a| **a > 0.).sum::<f64>() / total * 100. } else { f64::NAN }
    }).collect();
    let rate = |i: usize| share[i] / share[i - roc] * 100.;
    reversing(x, from.max(len + roc), to, |i| {
        let (now, before) = (rate(i), rate(i - 1));
        if now < 100. - band && before >= 100. - band { Some(1.0) } else if now > 100. + band && before <= 100. + band { Some(-1.0) } else { None }
    })
}

/// New Science (1994) p.132: the same qualifier, filled as price reaches the average (option form=1994).
fn tdma1_1994(x: &Ctx, from: usize, to: usize, look: usize, size: usize, days: usize) -> Vec<Trade> {
    let (o, h, l) = (&x.o, &x.h, &x.l);
    let mut shown = [None::<usize>; 2]; // last qualifying bar: 0 average of lows, 1 average of highs
    let (mut pos, mut out) = (None, vec![]);
    for i in look.max(size)..=to {
        let mut hit = vec![];
        for (k, d, a) in [(0, -1.0f64, l), (1, 1.0, h)] {
            if i < from || !shown[k].is_some_and(|q| i - q <= days) { continue; }
            let level = mean(a, i - 1, size);
            let reached = if d > 0. { h[i] >= level - 1e-9 } else { l[i] <= level + 1e-9 }; // an exact touch counts
            if reached { hit.push((d, if (o[i] - level) * d > 0. { o[i] } else { level }, if (o[i] - level) * d > 0. { "open" } else { "stop" })); }
        }
        if let [(d, px, kind)] = hit[..] { if pos.as_ref().is_none_or(|t: &Trade| t.dir != d) {
            if let Some(t) = pos.take() { out.push(exit(t, i, px, "opposite signal")); }
            pos = Some(entry(d, i, px, kind));
        } }
        if l[i] > l[i - look..i].iter().copied().fold(f64::NEG_INFINITY, f64::max) { shown[0] = Some(i); }
        if h[i] < h[i - look..i].iter().copied().fold(f64::INFINITY, f64::min) { shown[1] = Some(i); }
    }
    if let Some(t) = pos { out.push(still_open(t, x, to)); }
    out
}

fn tdma1(x: &Ctx, from: usize, to: usize, look: usize, size: usize, days: usize) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut shown = [None::<usize>; 2]; // last qualifying bar: 0 average of lows, 1 average of highs
    let (mut pos, mut sig): (Option<Trade>, Option<(f64, f64)>) = (None, None);
    let mut out = vec![];
    for i in look.max(size - 1)..=to {
        if let Some((d, level)) = sig.take() {
            if i >= from && (o[i] - level) * d > 0. && pos.as_ref().is_none_or(|t| t.dir != d) {
                if let Some(t) = pos.take() { out.push(exit(t, i, o[i], "opposite confirmed break")); }
                pos = Some(entry(d, i, o[i], "open"));
            }
        }
        if l[i] > l[i - look..i].iter().copied().fold(f64::NEG_INFINITY, f64::max) { shown[0] = Some(i); }
        if h[i] < h[i - look..i].iter().copied().fold(f64::INFINITY, f64::min) { shown[1] = Some(i); }
        for (k, d, a) in [(0, -1.0f64, l), (1, 1.0, h)] {
            if shown[k].is_some_and(|s| i - s < days) {
                let level = mean(a, i, size);
                if (c[i] - level) * d > 0. { sig = Some((d, level)); }
            }
        }
    }
    if let Some(t) = pos { out.push(still_open(t, x, to)); }
    out
}

fn tdma2(x: &Ctx, from: usize, to: usize, fast: usize, slow: usize) -> Vec<Trade> {
    let c = &x.c;
    let mut pos: Option<Trade> = None;
    let mut out = vec![];
    for i in from.max(fast + 1).max(slow)..=to {
        let (f, s) = (mean(c, i, fast), mean(c, i, slow));
        let (df, ds) = (f - mean(c, i - 2, fast), s - mean(c, i - 1, slow));
        let d = if f > s && df > 0. && ds > 0. { 1.0 } else if f < s && df < 0. && ds < 0. { -1.0 } else { continue };
        if pos.as_ref().is_some_and(|t| t.dir == d) { continue; }
        if let Some(t) = pos.take() { out.push(exit(t, i, c[i], "both averages turned")); }
        if i < to { pos = Some(entry(d, i, c[i], "close")); }
    }
    if let Some(t) = pos { out.push(still_open(t, x, to)); }
    out
}

/// Buy (`d` = 1) or sell stop of a Tudor system for day `i`, in mirrored coordinates (prices times `d`).
fn tudor_level(x: &Ctx, id: &str, i: usize, d: f64, tick: f64) -> Option<f64> {
    let hi = |k: usize| if d > 0. { x.h[i - k] } else { -x.l[i - k] };
    let lo = |k: usize| if d > 0. { x.l[i - k] } else { -x.h[i - k] };
    let c = |k: usize| x.c[i - k] * d;
    let op = |k: usize| x.o[i - k] * d;
    let o = x.o[i] * d;
    let rng = |k: usize| x.h[i - k] - x.l[i - k];
    let tr = |k: usize| x.h[i - k].max(x.c[i - k - 1]) - x.l[i - k].min(x.c[i - k - 1]);
    match id {
        "tdnmtt_tj" => (o < lo(1) && (hi(1) >= lo(2) || hi(1) >= lo(3)) && o > lo(1) - tr(1))
            .then(|| if o <= lo(1) - 0.382 * rng(1) { lo(1) } else { c(1) } + x.dollars(i, tick)),
        "tdnmtt_carrie" => {
            let th4 = hi(4).max(c(5));
            (o <= hi(4) && c(1) < c(2) && th4 > hi(2) && th4 > hi(3) && th4 > hi(5)).then(|| th4 + x.dollars(i, tick))
        }
        "tdnmtt_meghan" => (tr(1) < tr(3) && (c(1) <= lo(3) || o < lo(3) || o < lo(4)) && (o >= c(1) || o <= lo(1)))
            .then(|| (o + rng(1)).max(hi(1) + x.dollars(i, tick))),
        _ => ((hi(2) < hi(4) || (hi(3) < hi(4) && hi(2) < hi(3))) && c(1) < op(1) && o < hi(2)).then(|| hi(2) + x.dollars(i, tick)),
    }
}

fn tudor(x: &Ctx, from: usize, to: usize, id: &str, tick: f64) -> Vec<Trade> {
    let mut out = vec![];
    for i in from.max(6)..=to {
        let fills: Vec<(f64, f64)> = [1.0f64, -1.0].into_iter().filter_map(|d| {
            let lv = tudor_level(x, id, i, d, tick)?;
            let reach = if d > 0. { x.h[i] } else { -x.l[i] };
            (reach >= lv - 1e-9).then(|| (d, (x.o[i] * d).max(lv) * d))
        }).collect();
        if let [(d, px)] = fills[..] { out.push(exit(entry(d, i, px, "stop"), i, x.c[i], "Close of the entry day")); }
    }
    out
}

/// pdf 140 TJ variation: an extra half at yesterday's low less 0.382 of its range, when the open is below it (mirror).
fn tj_partial(x: &Ctx, from: usize, to: usize, tick: f64) -> Vec<Trade> {
    let mut out = vec![];
    for i in from.max(6)..=to {
        let fills: Vec<(f64, Vec<Leg>)> = [1.0f64, -1.0].into_iter().filter_map(|d| {
            let usual = tudor_level(x, "tdnmtt_tj", i, d, tick)?;
            let (o, reach) = (x.o[i] * d, if d > 0. { x.h[i] } else { -x.l[i] });
            let prior = if d > 0. { x.l[i - 1] } else { -x.h[i - 1] };
            let early = prior - 0.382 * (x.h[i - 1] - x.l[i - 1]) + tick;
            let levels = if o < early - tick { vec![(early, 0.5), (usual, 0.5)] } else { vec![(usual, 1.)] };
            let legs: Vec<Leg> = levels.into_iter().filter(|&(lv, _)| reach >= lv - 1e-9).map(|(lv, w)| Leg { i, px: o.max(lv) * d, w }).collect();
            (!legs.is_empty()).then_some((d, legs))
        }).collect();
        if let [(d, legs)] = &fills[..] {
            let mut t = entry(*d, i, legs[0].px, "stop");
            t.legs = legs.clone();
            out.push(exit(t, i, x.c[i], "Close of the entry day"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn row(i: usize, o: f64, h: f64, l: f64, c: f64) -> Row { Row { ticker: "T".into(), date: format!("{:04}-01-01", 1900 + i), open: o, high: h, low: l, close: c, volume: None } }
    /// R4 #1410: day 5 is the coil (range 2), day 6 rests 100.56 / 99.44. The two stops fill in the order of the minutes;
    /// one minute reaching both (without opening through one) places nothing.
    #[test]
    fn spring_takes_the_stop_order_from_minutes() {
        let run = |name: &str, mins: &[(f64, f64, f64, f64)]| {
            let rows: Vec<crate::Row> = (0..7).map(|k| {
                let w = if k < 5 { 5.0 } else { 1.0 };
                crate::Row { ticker: "SPY".into(), date: format!("2020-01-0{}", k + 1), open: 100.0, high: 100.0 + w, low: 100.0 - w, close: 100.0, volume: None }
            }).collect();
            let rows: &'static [crate::Row] = Box::leak(rows.into_boxed_slice());
            let body: String = mins.iter().enumerate().map(|(k, m)| format!("2020-01-07,09:{},{},{},{},{}\n", 30 + k, m.0, m.1, m.2, m.3)).collect();
            let dir = std::env::temp_dir().join(format!("tdspring{name}{}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("T.m1idx.csv"), format!("Date,offset,bytes\n2020-01-07,0,{}\n", body.len())).unwrap();
            std::fs::write(dir.join("T.m1.csv"), format!("{body}")).unwrap();
            let mut x = Ctx::new(rows, rows, &[]);
            x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(dir.to_str().unwrap(), "T").unwrap())));
            spring(&x, 0, 6, 0.28, false)
        };
        let t = run("a", &[(100.0, 100.7, 99.9, 100.5), (100.5, 100.5, 99.3, 99.5)]);
        assert_eq!(t.iter().map(|z| (z.dir, (z.legs[0].px * 100.0).round())).collect::<Vec<_>>(), [(1.0, 10056.0), (-1.0, 9944.0)]);
        assert!(run("b", &[(100.0, 100.7, 99.3, 100.0)]).is_empty());
    }

    #[test]
    fn fib_intraday_and_range_break_fill_and_exit() {
        // prior true range 100..110: buy level 103.82, target 106.18
        let r = vec![row(0, 105., 106., 104., 105.), row(1, 105., 110., 100., 105.), row(2, 101., 107., 100., 106.), row(3, 120., 121., 118., 119.)];
        let x = Ctx::new(&r, &r, &[]);
        let t = fib_intraday(&x, 2, 2);
        assert_eq!(t.len(), 1);
        assert!((t[0].legs[0].px - 103.82).abs() < 1e-9 && (t[0].exit_px - 106.18).abs() < 1e-9);
        // day 2 closed up: projected high = (107*2+100+106)/2 - 100 = 110; day 3 opens above it
        let b = range_break(&x, 3, 3);
        assert_eq!((b[0].dir, b[0].legs[0].px, b[0].exit_px), (1.0, 120., 119.));
    }
    #[test]
    fn tdpoq_needs_up_close_contained_open_and_the_true_high() {
        // day 1 gaps down from 100 and closes up on day 2; day 3 must open <= 96 and trade above max(96, 90)
        let r = vec![row(0, 100., 101., 99., 100.), row(1, 90., 91., 89., 90.), row(2, 91., 96., 90., 95.), row(3, 95., 97., 94., 96.), row(4, 98., 99., 97., 98.)];
        let x = Ctx::new(&r, &r, &[]);
        assert_eq!(tdpoq(&x, 3, 1.), Some(96.));
        assert_eq!(tdpoq(&x, 4, 1.), None); // opens above day 3's high
        assert_eq!(tdpoq(&x, 3, -1.), None);
        // oversold on day 1 arms the buy; a severe reading does not
        let v = [f64::NAN, -3., -0.5, -0.5];
        assert_eq!(poq(&x, 0, 3, &v, 2.5, 1., 16, false).len(), 1);
        assert_eq!(poq(&x, 0, 3, &v, 2.5, 1., 1, false).len(), 0);
    }
    #[test]
    fn plurality_buys_the_first_higher_close_while_still_below_zero() {
        // five falling days (Plurality -10), then a jump above the close 3 days earlier with the sum still below zero
        let mut r: Vec<Row> = (0..10).map(|i| { let c = 100. - i as f64; row(i, c + 0.5, c + 1., c - 1., c) }).collect();
        r.push(row(10, 90., 95., 89., 94.));
        r.push(row(11, 94., 95., 93., 94.));
        let x = Ctx::new(&r, &r, &[]);
        let t = plurality(&x, 0, 11, 5, 2.5, 3);
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].open), (1., 10, true));
    }
    #[test]
    fn lv_needs_the_next_open_beyond_the_level() {
        let mut r: Vec<Row> = (0..16).map(|i| { let c = 100. - i as f64 * 0.1; row(i, c, c + 0.5, c - 0.5, c) }).collect();
        r.push(row(16, 99., 103., 99., 102.)); // closes above all 11 prior highs after a falling close
        r.push(row(17, 102., 103., 101., 102.)); // opens above the level
        let x = Ctx::new(&r, &r, &[]);
        let t = lv(&x, 0, 17, 11, false);
        assert_eq!((t.len(), t[0].dir, t[0].legs[0].i, t[0].legs[0].px), (1, 1., 17, 102.));
    }
    #[test]
    fn tdma2_holds_until_both_averages_turn() {
        let mut r: Vec<Row> = (0..60).map(|i| { let c = 100. + i as f64; row(i, c, c, c, c) }).collect();
        r.extend((60..160).map(|i| { let c = 159. - (i - 59) as f64; row(i, c, c, c, c) }));
        let x = Ctx::new(&r, &r, &[]);
        let t = tdma2(&x, 0, 159, 3, 34);
        assert_eq!(t.len(), 2);
        assert_eq!((t[0].dir, t[0].legs[0].i), (1., 34));
        assert!(t[0].exit_i == t[1].legs[0].i && t[1].dir == -1. && t[1].open);
    }
    #[test]
    fn carrie_buys_one_tick_above_the_true_high_four_days_ago() {
        let r = vec![row(0, 100., 101., 99., 100.), row(1, 100., 101., 99., 100.), row(2, 100., 110., 99., 105.), row(3, 104., 108., 100., 107.),
            row(4, 106., 109., 100., 106.), row(5, 106., 107., 100., 104.), row(6, 105., 112., 104., 111.)];
        let x = Ctx::new(&r, &r, &[]);
        let t = tudor(&x, 0, 6, "tdnmtt_carrie", 0.05);
        assert_eq!(t.len(), 1);
        assert!(t[0].dir == 1. && (t[0].legs[0].px - 110.05).abs() < 1e-9 && t[0].exit_px == 111.);
        let mut r = r.clone();
        r[6].high = 110.01; // exactly one US tick beyond: fills
        assert_eq!(tudor(&Ctx::new(&r, &r, &[]), 0, 6, "tdnmtt_carrie", 0.01).len(), 1);
    }
    #[test]
    fn trap_fills_one_tick_above_prior_true_high_and_exits_on_close() {
        let r = vec![row(0, 100., 101., 99., 100.), row(1, 100., 102., 98., 99.), row(2, 101., 103., 100.5, 102.5), row(3, 102., 102.2, 97., 98.)];
        let x = Ctx::new(&r, &r, &[]);
        let t = trap(&x, 0, 3, false, 0.05, true, true);
        assert_eq!(t.len(), 1);
        assert_eq!(t[0].legs[0].i, 2); assert!((t[0].legs[0].px - 102.05).abs() < 1e-9); assert_eq!(t[0].exit_px, 102.5);
        let s = trap(&x, 0, 3, true, 0.05, true, true);
        assert_eq!(s.len(), 1); assert_eq!(s[0].legs[0].i, 3); assert!((s[0].legs[0].px - 98.95).abs() < 1e-9);
    }
}
