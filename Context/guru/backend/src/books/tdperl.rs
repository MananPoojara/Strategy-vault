//! Jason Perl, *DeMark Indicators* (Bloomberg Press, 2008). Book id `tdperl`.
//! Source copy: Book-to-rust/Books/Jason Perl/. Transcription, verification and README: library/tdperl/.
//! Printed page p = PDF page p+33 (chapter 1) / p+33..35 (later chapters).
//!
//! Every sell rule is the buy rule on mirrored prices (o,h,l,c -> -o,-l,-h,-c), so one code path
//! serves both sides. Perl, p.48: "it's up to you to manage the risk and the take-profit level (since
//! DeMark doesn't explain how to manage the trade once it starts to move in your favor). Remember,
//! TD Sequential is an indicator, not a system." Countdown trades therefore have the book's entry and
//! the book's TD risk-level stop; the exit is the opposite signal of the same count (p.49, one counted choice, R4 #1136).
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "tdperl";
/// Admitted ids (authors/perl/admission/SOURCE-CONTRACT.md).
pub const REVIEWED: &[&str] = &["tdperl_seq13_long", "tdperl_seq13_short", "tdperl_agg13_long", "tdperl_agg13_short", "tdperl_9139_long", "tdperl_9139_short",
    "tdperl_combo1_long", "tdperl_combo1_short", "tdperl_combo2_long", "tdperl_combo2_short", "tdperl_dwave", // R4 #1136
    "tdperl_tdline_long", "tdperl_clop_long", "tdperl_clop_short" /* intraday wave 2b: daily bars decide every trade */,
    /* lanes R2B/R2E (13 Nov 2026, R4 #297, #309 (3)): Perl's TD Setup trade; rule 3 read as within 0.5 x ATR(10) of TDST, open-through target first (2 labelled readings) */
    "tdperl_setup_long", "tdperl_setup_short",
    "tdperl_trend", "tdperl_linefade", "tdperl_retrace", "tdperl_tdma1" /* R4 #1333 */,
    // R4 #1227 rows 4677, 4678: holds lifted, DeMark's own book (1997) prints the same patterns
    "tdperl_diff_up", "tdperl_diff_down", "tdperl_clopwin_long", "tdperl_clopwin_short"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NO_EXIT: &str = "One counted choice (R4 #1136): the exit is the completed opposite signal of the same count. Perl p.49 speaks of closing a profitable trade on \"a signal in the opposite direction\", says there isn't always one, and leaves the take-profit to the trader (p.48). The TD risk-level stop is printed.";
const EXIT_13: &str = "X|Exit at the close of the opposite 13 of the same study (p.49) [1 counted choice]";
const EXIT_9139: &str = "X|Exit at the close of the opposite completed 9-13-9 (p.49) [1 counted choice]";
const STOP: &str = "X|TD risk level (p.26-27, 39): \"identify the lowest true low throughout the TD Sequential Buy Countdown process, which includes bars one through thirteen, whether or not it is a numbered price bar; calculate the difference between the true high and true low for that bar; and subtract that true range from its true low.\" Stop = intrabar sell stop at that level (Perl: \"My own preference is to stop out of a long position as soon as the downside risk level is violated on an intrabar basis\", p.28); a gap through it fills at the open. Sell side mirrored.";
const ENTRY_OPTS: &str = "E|Entry options (entry=1..6, not default) are the book's conservative and alternative entries (p.24-26, 35-38): 1 first close beyond the close four bars earlier after the 13 (TD Price Flip), 2 TD Camouflage, 3 TD Clop, 4 TD Clopwin, 5 TD Open, 6 TD Trap. [Book silent] a pending alternative entry is void once price reaches the TD risk level or an opposite 13 prints.";
const SETUP: &str = "F|TD Buy Setup (p.2-3): \"A Bearish TD Price Flip occurs when the market records a close greater than the close four bars earlier, immediately followed by a close less than the close four bars earlier\"; \"after a bearish TD Price Flip, there must be nine consecutive closes, each one less than the corresponding close four bars earlier\" (flip bar = bar one). Sell Setup mirrored (bullish flip, closes greater than the close four bars earlier).";
const CANCEL: &str = "F|Cancellation (p.21, 34): \"either of the following conditions erases an incomplete TD Buy Countdown: 1. if the price action rallies and generates a TD Sell Setup, or 2. if the market ... posts a true low above the true high of the prior TD Buy Setup—that is, TDST resistance\" (true high of setup bars 1-9; Bloomberg 'Include Prior Four Bars' off, p.57).";
const RECYCLE: &str = "F|Recycle (p.21-22, settings p.57-58): a new same-direction setup completing while a countdown is incomplete: if its true range is >= 1.000 and < 1.618 x the prior setup's (maximum-extent) true range, the larger setup becomes active and countdown restarts; if its closing range and extreme lie within the prior setup's true range, the prior setup stays active. [1 counted choice, book silent] any other case keeps the prior countdown (recycle_other=1 restarts instead). Qualifier I is checked at setup bar nine and on each later bar of that setup. R (p.22): a later same-direction setup that extends to 18 bars while the countdown is incomplete negates it; counting restarts from that setup's bar 9, and a 13th that falls inside the recount ends the count without an entry. The countdown's own setup running to 18 does not negate it (p.59: Sequential needs a minimum of 22 bars); recycle_own=1 takes the p.22 wording literally.";

fn d(id: &'static str, name: &'static str, group: &'static str, dir: &'static str, status: Status,
     rules: &'static [&'static str], notes: &'static str) -> StrategyDef {
    StrategyDef { id, name, group, session: 0, dir, status, needs_volume: false, needs_vix: false,
        needs_series: &[], book: BOOK, rules, notes, claim: None }
}

macro_rules! seq_rules { ($x:expr; $($r:expr),* $(,)?) => { &[SETUP, $($r,)* CANCEL, RECYCLE, ENTRY_OPTS, STOP, $x] } }
/// 9-13-9: one stop (its own risk level) and no alternative entries (R4 #1162)
macro_rules! rules_9139 { ($x:expr; $($r:expr),* $(,)?) => { &[SETUP, $($r,)* CANCEL, RECYCLE, $x] } }

pub fn catalogue() -> Vec<StrategyDef> {
    use Status::*;
    let cd_note = NO_EXIT;
    let opt_note = "Book: TD Sequential/Combo are indicators; Perl prints no statistics. India: instrument swap only.";
    vec![
        d("tdperl_seq13_long", "TD Sequential Buy Countdown 13", "Ch 1 · TD Sequential", "Long", Live,
          seq_rules![EXIT_13; "F|TD Buy Countdown (p.17-19): starts on setup bar nine (inclusive); \"a total of thirteen closes, each one less than, or equal to, the low two bars earlier\" (need not be consecutive).",
            "F|Bar 13 (p.19): \"1. The low of TD Buy Countdown bar thirteen must be less than, or equal to, the close of TD Buy Countdown bar eight, and 2. The close of TD Buy Countdown bar thirteen must be less than, or equal to, the low two bars earlier.\" Otherwise deferred (+). Options: q85=1 bar 8 low <= bar 5 close (p.20 'elective'); term_open=1 DeMark's open termination count (p.26).",
            "E|Aggressive Approach (p.24, Perl's preference): \"Buy on the close of a TD Buy Countdown bar thirteen\"."],
          cd_note),
        d("tdperl_seq13_short", "TD Sequential Sell Countdown 13", "Ch 1 · TD Sequential", "Short", Live,
          seq_rules![EXIT_13; "F|TD Sell Countdown (p.31): thirteen closes, each \"greater than, or equal to, the high two bars earlier\"; bar 13 high >= close of bar 8 (p.31).",
            "E|Aggressive Approach (p.35): \"Sell on the close of TD Sell Countdown bar thirteen\"."],
          cd_note),
        d("tdperl_agg13_long", "TD Aggressive Sequential Buy 13", "Ch 1 · TD Aggressive Sequential", "Long", Live,
          seq_rules![EXIT_13; "F|TD Aggressive Sequential (p.58): \"compares the low with the low two price bars earlier during the TD Buy Countdown phase\" (low <= low two bars earlier). [Book silent] bar-13 qualifier kept as TD Sequential (low of 13 <= close of 8): \"it's just the TD Countdown phase that differs\".",
            "E|Buy on the close of countdown bar thirteen."],
          cd_note),
        d("tdperl_agg13_short", "TD Aggressive Sequential Sell 13", "Ch 1 · TD Aggressive Sequential", "Short", Live,
          seq_rules![EXIT_13; "F|TD Aggressive Sequential (p.58): \"compares the high with the high two price bars earlier\" (high >= high two bars earlier).",
            "E|Sell on the close of countdown bar thirteen."],
          cd_note),
        d("tdperl_9139_long", "TD Sequential 9-13-9 Buy", "Ch 1 · TD Sequential", "Long", Live,
          rules_9139![EXIT_9139; "F|After a TD Buy Countdown 13 (rules as tdperl_seq13_long).",
            "F|Validation (p.29): \"1. The TD Buy Setup must not begin before or on the same price bar as the completed TD Buy Countdown, 2. The ensuing bullish TD Buy Setup must be preceded by a TD Price Flip [bullish flip after the 13], and 3. No completed TD Sell Setup should occur prior to the appearance of the TD Buy Setup.\" A first 13 is dropped if a second 13 completes before its setup does (p.29) [1 counted choice].",
            "E|\"a fresh long position can be established on the close of the completed TD Sequential 9-13-9\" (setup bar nine).",
            "X|Risk (p.31, Perl's own method): \"Subtract the true range of the price bar with the lowest true low in the TD Buy Countdown and ensuing TD Buy Setup from the true low of that bar\" (all bars from countdown bar 1 to setup bar 9)."],
          cd_note),
        d("tdperl_9139_short", "TD Sequential 9-13-9 Sell", "Ch 1 · TD Sequential", "Short", Live,
          rules_9139![EXIT_9139; "F|Mirror of the buy 9-13-9 (p.41): sell setup not beginning before/on the sell 13, preceded by a bearish TD Price Flip, no completed TD Buy Setup in between. A first 13 is dropped if a second 13 completes before its setup does (p.29) [1 counted choice].",
            "E|Sell on the close of the completed 9-13-9 sell setup bar nine.",
            "X|Risk (p.41): add the true range of the bar with the highest true high in the sell countdown and ensuing sell setup to that true high."],
          cd_note),
        d("tdperl_combo1_long", "TD Combo Buy 13 (Version I, strict)", "Ch 2 · TD Combo", "Long", Live,
          seq_rules![EXIT_13; "F|TD Combo Buy Countdown begins retrospectively at bar one of the completed TD Buy Setup (p.60). Each counted bar, Version I (p.60): \"1. The close must be less than, or equal to, the low two price bars earlier; 2. Each TD Combo Buy Countdown low must be less than, or equal to, the low of the prior price bar; 3. Each TD Combo Buy Countdown close must be less than the previous TD Combo Buy Countdown close; and 4. Each TD Combo Buy Countdown close must be less than the close of the prior price bar.\" Option combo_eq=1 uses <= for 3-4 (settings dialog p.67 shows '<=').",
            "E|\"Establish a long position on the close of bar thirteen\" (p.62).",
            "X|Risk (p.62): lowest true low of combo bars 1-13 (all bars) minus that bar's true range."],
          cd_note),
        d("tdperl_combo1_short", "TD Combo Sell 13 (Version I, strict)", "Ch 2 · TD Combo", "Short", Live,
          seq_rules![EXIT_13; "F|Mirror (p.64): close >= high two bars earlier; high >= prior high; close > previous countdown close; close > prior close; counted from sell setup bar one.",
            "E|Sell on the close of combo bar thirteen (p.65)."],
          cd_note),
        d("tdperl_combo2_long", "TD Combo Buy 13 (Version II, less strict)", "Ch 2 · TD Combo", "Long", Live,
          seq_rules![EXIT_13; "F|Version II (p.61): Version I conditions for bars 1-10; \"for TD Combo Buy Countdown bars eleven, twelve, and thirteen only, 5. The closes need only be successively lower\".",
            "E|Buy on the close of combo bar thirteen."],
          cd_note),
        d("tdperl_combo2_short", "TD Combo Sell 13 (Version II, less strict)", "Ch 2 · TD Combo", "Short", Live,
          seq_rules![EXIT_13; "F|Version II (p.65): bars 11-13 \"only need to be successively higher\".",
            "E|Sell on the close of combo bar thirteen."],
          cd_note),
        d("tdperl_setup_long", "Perfected TD Buy Setup (Perl's rules)", "Ch 1 · TD Setup", "Long", Live,
          &[SETUP,
            "F|Perl's rules (p.13): \"1. When the TD Buy Setup has been perfected, that is, the low of TD Buy Setup bar eight or nine is less than the lows of TD Buy Setup bars six and seven\" (definition box p.11: \"less than, or equal to\"; perfection must be on bar 8 or 9 since entry is the bar-9 close); \"2. When none of the bars within the TD Buy Setup has closed below TDST support\" (true low of the most recently completed TD Sell Setup, p.5-6).",
            "F|Rule 3 \"When the close of TD Buy Setup bar nine is in close proximity to TDST support\" has no number. Unstated in the book: the distance that counts as 'close proximity'; vault reading (R4 #297/#309 (3)): the bar-nine close lies within 0.5 x ATR(10) of TDST support (ATR = mean true range of the 10 bars ending at bar nine; p.prox sets the multiple, 0 = rule 3 off). Optional (c9_lt_c8=1): close of bar 9 below close of bar 8 (\"optional\").",
            "F|p.14: \"I would take the trade only if the difference between the entry price (close of TD Buy Setup bar nine), and TDST Resistance is more than 1.5 times the difference between the close of TD Buy Setup bar nine and the TD risk level\" (rr).",
            "E|Buy on the close of TD Buy Setup bar nine (p.12 Fig 1.11).",
            "X|Stop (p.14): \"identify the TD Buy Setup bar with the lowest true low, and subtract the true range of that bar from its true low\"; intrabar stop.",
            "X|Target (p.14): \"The expectation would be for a return toward the upper-range extreme, as defined by TDST Resistance, in other words, the true high of the most recently completed TD Buy Setup\": sell limit at that level. Stop and target on one bar: stop first [conservative, book silent]."],
          "Adapted: 2 unstated details (lane R2B, R4 #297). Unstated in the book: (1) how close the bar-nine close must be to TDST support for rule 3 ('in close proximity', p.13); vault reading: within 0.5 x ATR(10) of it (p.prox; 0 = off); (2) which of the stop and the target fills when one bar reaches both; vault reading: the stop (a bar that opens through either level fills it at the open first). Book prints no statistics. India: instrument swap only."),
        d("tdperl_setup_short", "Perfected TD Sell Setup (Perl's rules)", "Ch 1 · TD Setup", "Short", Live,
          &[SETUP,
            "F|Perl's rules (p.16): sell setup perfected (high of bar 8 or 9 >= highs of bars 6 and 7); no setup bar closed above TDST resistance (true high of the most recent completed TD Buy Setup); rule 3 'close proximity' (p.16) has no number: vault reading (R4 #297/#309 (3)): the bar-nine close within 0.5 x ATR(10) of TDST resistance (p.prox; 0 = off); reward to TDST support > 1.5 x risk (p.17).",
            "E|Sell on the close of TD Sell Setup bar nine.",
            "X|Stop: highest true high of the setup plus that bar's true range (p.17). Target: true low of the setup = TDST support (p.17). Stop and target on one bar: stop first [book silent]."],
          "Adapted: 2 unstated details (lane R2B, R4 #297). Unstated in the book: (1) how close the bar-nine close must be to TDST resistance for rule 3 ('in close proximity', p.16); vault reading: within 0.5 x ATR(10) of it (p.prox; 0 = off); (2) which of the stop and the target fills when one bar reaches both; vault reading: the stop (a bar that opens through either level fills it at the open first). Book prints no statistics. India: instrument swap only."),
        d("tdperl_tdline_long", "TD Supply Line qualified upside breakout", "Ch 4 · TD Lines", "Long", Live,
          &["F|TD Supply Point (p.91): a high with `level` lower highs on either side (strict); Perl's preference Level One (p.92). Confirmed only after the `level` bars to its right close.",
            "F|TD Supply Line (p.92-93): \"connect the two most recent TD Supply Points of the same magnitude (from right to left) to draw a downward-sloping TD Supply Line\"; Fig 4.2: most-recent point and \"the next-most-recent, higher\" point. Extended bar by bar.",
            "F|Breakout bar X = first bar whose high exceeds the line. Qualified if any of (p.98-100, settings p.101 all on): Q1 close of X-1 < close of X-2; Q2 open of X above the line; Q3 close(X-1) + (close(X-1) - min(low(X-1), close(X-2))) < line at X.",
            "E|\"Buy on the break of the TD Supply Line\" (intrabar buy stop at the line; a gap above fills at the open). Disqualified breaks are not traded (the book's intrabar fade has no exit).",
            "X|Failure exits on the bar after the breakout (p.100-101): \"1. if the open ... is below the TD Supply Line breakout level, exit at the open. 2. if the open ... is below the TD Supply Line, and the bar closes below the TD Supply Line breakout level, exit at the close. 3. if the high of the bar following the TD Supply Line break fails to post a higher high than the high of the breakout bar, exit at the close.\"",
            "X|Objective (p.100): \"identify the lowest true low below the TD Supply Line, and draw a perpendicular line up to the corresponding TD Supply Line above it. Add the value of the perpendicular line to the point where the qualified breakout occurred.\" [Book silent on the window] lowest true low from the older line point to the bar before X. Sell limit at the objective.",
            "X|\"The objective will remain intact unless the market has a qualified downside breakout\" (p.100): exit at a qualified TD Demand Line downside break (its stop price). Same bar as the objective: the adverse exit first [book silent]."],
          "Book prints no statistics. Level is a parameter (Perl prefers Level One). India: instrument swap only."),
        d("tdperl_tdline_short", "TD Demand Line qualified downside breakout", "Ch 4 · TD Lines", "Short", Live,
          &["F|TD Demand Point: a low with `level` higher lows on either side; TD Demand Line from the most recent demand point and the next-most-recent, lower one (p.92-93).",
            "F|Breakout bar X = first bar whose low is below the line. Qualified (p.94-96): Q1 close of X-1 > close of X-2; Q2 open below the line; Q3 close(X-1) - (max(high(X-1), close(X-2)) - close(X-1)) > line at X.",
            "E|\"sell on the break of the TD Demand Line\" (intrabar sell stop; gap fills at the open).",
            "X|Failure exits (p.97): open of next bar above the breakout level -> exit at the open; open above the line and close above the breakout level -> exit at the close; low of the next bar not below the breakout bar's low -> exit at the close.",
            "X|Objective (p.96): breakout level minus the distance from the highest true high above the line to the line. Exit at a qualified TD Supply Line upside break.",
            "X|[intraday wave 3] Default p.path=1: the days are walked on real 1-minute bars. Entry day: the sell stop at the line fills on the first minute that reaches it (at the line, or the minute's open when it opened through it), then the objective (buy limit) counts only from that minute on. Later days: the open failure and an objective gap are decided at the daily open as before; then the minutes decide which came first, the objective or the qualified TD Supply Line break (buy stop at that line); a minute reaching both without opening through exactly one [convention]: the level nearer the minute's open came first (counted as ambiguous); neither: the close failures at the daily close. A later day without minute data is decided by its daily bar when it reaches only one exit level; when it reaches both, the trade is not taken (order unknown). p.path=0 = the old daily path, where the adverse break is taken first [Not from the book]."],
          "Book prints no statistics. Runs on SPY, SPX (from 2014, real daily opens), NIFTY 50 and NIFTYBANK (futures minutes, to the end of the futures minute file), the only instruments with cleaned 1-minute bars; a declared application (no fixed amounts). Cash-index shorts are hypothetical exposure."),
        d("tdperl_rebo", "TD Range Expansion Breakout (REBO), daily, open base", "Ch 9 · TD REBO", "Long/Short", Live,
          &["F|p.158: \"My preference is to apply TD REBO to daily price bars and use the current price bar's open as the base. First, multiply the previous day's true range separately by 0.382 and by 0.618. Then to calculate upside levels, add those values to the current day's opening price. To determine downside levels, subtract them from the current day's opening price.\"",
            "E|p.157: TD REBO \"attempts to identify that initial price break, to enable traders to participate in the move, until a signal occurs in the opposite direction\": buy stop at open + 0.382 x prior true range, sell stop at open - 0.382 x prior true range; stop-and-reverse.",
            "X|Reverse on the opposite break. p.path=0 [Not from the book] the old daily path: a bar touching both levels: flat -> no entry; in a position -> reverse at the adverse level only.",
            "X|[K25, minute path] Default p.path=1: each day is walked on real 1-minute bars. The two levels are standing stop orders for the whole day, so every touch of the level opposite to the position reverses it (several reversals in one day are possible) [reading of \"until a signal occurs in the opposite direction\"]. A level fills at the level, or at the minute's open when the minute opened through it. One minute reaching both levels: the one it opened through came first, else the level nearer the minute's open [convention, flagged ambiguous]; then the other; then the first again only if the minute closed beyond it (the shortest path through the minute). No new position on the last bar of the run. A day without minute data opens no position; a held position is closed at the adverse level if that day's daily bar reaches it (that exit happens whatever the order).",
            "F|Not coded: the qualified/fade intraday versions (0.618 objective, \"on an intraday basis\") have no exit."],
          "Book prints no statistics. Always in the market after the first break. Published on SPY 1-minute bars only (lanes K25/K53, decisions #176/#177a: on the SPY/SPX overlap the average trade changes sign, and the cash-index minute results of SPX, NIFTY 50 and NIFTYBANK come from stale prints, so they are withdrawn); a declared application (no fixed amounts; the book's examples are the Nikkei 225 cash index). Base = the daily file's open (NIFTY 50 opens before the October 2010 opening auction sit close to the previous close in the source; the full history is kept). Cash-index shorts are hypothetical exposure."),
        d("tdperl_diff_up", "TD Differential up arrow · next-bar test", "Ch 10 · TD Differential", "Long", Live,
          &["F|Buying pressure = close - true low; selling pressure = true high - close (p.165).",
            "E|Up arrow (p.165): \"1. There must be two consecutive closes, each one less than the one prior, 2. Buying pressure for the current price bar must exceed buying pressure from the previous price bar, and 3. Selling pressure for the current price bar must be less than selling pressure from the previous price bar.\" Buy at the close.",
            "X|The book's forecast horizon (p.165): \"it suggests that the high of the next price bar will be greater than the high of the current price bar, or at the very least, that the next price bar's close will be above the current price bar's close\": exit at the next close (a test of the stated forecast, not a book trading rule).",
            "A|DeMark, New Market Timing Techniques (1997) pp.273-276: two down closes and a larger close-low than the day before mean the low is likely not exceeded the next day. p.rule=1; p.side, p.pattern, p.hold are his other printed forms."],
          "Forecast test. Book prints no statistics."),
        d("tdperl_diff_down", "TD Differential down arrow · next-bar test", "Ch 10 · TD Differential", "Short", Live,
          &["E|Down arrow (p.166): two consecutive higher closes, selling pressure above the prior bar's, buying pressure below the prior bar's. Sell at the close.",
            "X|Forecast (p.166): \"the next price bar's close will be beneath the current price bar's close\": exit at the next close.",
            "A|DeMark (1997) pp.273-276: the mirror with high-close (p.rule=1); p.side, p.pattern, p.hold are his other printed forms."],
          "Forecast test. Book prints no statistics."),
        d("tdperl_clop_long", "TD Clop buy · same-day test", "Ch 1 · alternative entries", "Long", Live,
          &["E|p.25: \"1. The open of the current price bar must be below the close and open of the previous price bar, and 2. The market must subsequently trade above both the open and close of the previous bar.\" Buy stop at max(previous open, previous close).",
            "X|\"there is a greater chance that upside momentum will continue into the close\" (p.25): exit at the same day's close (forecast test)."],
          "Forecast test of a stand-alone pattern (\"You can use all these indicators in isolation\", p.25)."),
        d("tdperl_clop_short", "TD Clop sell · same-day test", "Ch 1 · alternative entries", "Short", Live,
          &["E|p.38: open above the previous close and open, then trades below both: sell stop at min(previous open, previous close).",
            "X|\"increases the probability that downward momentum will continue into the close\": exit at the close."],
          "Forecast test. The printed condition 1 (p.38) is garbled; the sell rule is the mirror of the buy rule."),
        d("tdperl_clopwin_long", "TD Clopwin buy · next-bar test", "Ch 1 · alternative entries", "Long", Live,
          &["E|p.26: \"1. The open and close of the current price bar must be contained within the open and close range of the previous price bar, and 2. The close of the current price bar must be above the close of the prior price bar.\" Buy at the close. [Book silent] 'contained' inclusive.",
            "X|\"increases the probability that upside momentum will be sustained into the next price bar\": exit at the next close (forecast test).",
            "A|DeMark (1997) pp.237-238 prints the same containment and calls it a low-risk buy entry: p.test=1 reads the reference day's close against its open, p.confirm=1 waits for the next day's higher high."],
          "Forecast test."),
        d("tdperl_clopwin_short", "TD Clopwin sell · next-bar test", "Ch 1 · alternative entries", "Short", Live,
          &["E|p.38: open and close inside the previous bar's open-close range; close below the prior close. Sell at the close.",
            "X|Exit at the next close (forecast test).",
            "A|DeMark (1997) pp.237-238: low-risk sell entry; p.test=1 and p.confirm=1 as on the buy card."],
          "Forecast test."),
        d("tdperl_dwave", "TD D-Wave: buy or sell the break of wave 1 or wave 3 at its 1.618 target", "Ch 3 · TD D-Wave", "Long/Short", Live,
          &["F|Up wave 1: \"a twenty-one–bar–low close\", then \"a thirteen-bar–high close\"; wave 2 an 8-bar-low close, wave 3 a 21-bar-high close, wave 4 a 13-bar-low close, wave 5 a 34-bar-high close, then A (13-bar low), B (8-bar high), C (21-bar low); a down sequence is the mirror (p.107-110).",
            "E|A close beyond the wave 1 extreme close while wave 2 or 3 is running, or beyond the wave 3 extreme close in wave 5 (p.119-121); filled at the next open.",
            "X|Target 1.618 x wave 1 from the wave origin, or 1.618 x wave 3 from the wave 2 close (p.111-116); stop at the wave 2 or wave 4 close. Both on the close, filled at the next open."],
          "[2 counted choices] (1) fills at the next open (the signal is known only at the close); (2) the stop is the wave 2 (for a wave 1 break) or wave 4 (for a wave 3 break) extreme close. The count is made bar by bar with what is known then; the book's labels can move later (p.83). Long and short, one position at a time; a signal the open has already passed (beyond target or stop) is not taken. No costs."),
        d("tdperl_trend", "TD Setup trend extension: a TDST level broken in bars 1-3", "Ch 1 · TD Setup", "Long/Short", Live,
          &[SETUP,
            "F|TD Setup Scenario II (p.7-9): price exceeds the extreme of a previous TD Setup in the opposite direction on a closing basis. TDST resistance = highest true high of the latest completed TD Buy Setup (bars 1-9); support mirrored.",
            "E|p.9: \"if a TDST level breaks up to and including bar three of a prospective TD Setup, there is a good chance that the market will continue in the direction of the break\": buy when a close first crosses above TDST resistance on bar 1, 2 or 3 of a TD Sell Setup, at that close (sell mirrored).",
            "X|\"at least until the completion of the developing TD Setup\": out at the close of bar 9 of that Setup, or at the close where the Setup breaks off before bar 9. No stop is printed and none is used."],
          "2 choices (R4 #1333): entry at the close of the break bar; a Setup that breaks off early ends the trade at that close. No book figures (UNVERIFIED)."),
        d("tdperl_linefade", "TD Line disqualified break: fade it for the day", "Ch 4 · TD Lines", "Long/Short", Live,
          &["F|Level One TD Lines as in the TD Line breakout cards (p.91-93).",
            "E|A break is disqualified when all three qualifiers fail (p.94-100): no down close (mirror: up close) the day before, the open not beyond the line, and the projected value beyond the line. \"you can fade the move intrabar\" (p.96): order at the line, against the break.",
            "X|The printed expectation is a close back on the old side of the line: out at the same day's close. No stop is printed and none is used."],
          "2 choices (R4 #1333): exit at the same day's close; a day that fades both a supply and a demand line is not traded (order unknown). Such days, share of entry days (full history, R4 #240): SPY 0 of 508, SPX 0 of 756, NIFTY 50 0 of 534. No book figures (UNVERIFIED)."),
        d("tdperl_retrace", "TD Relative Retracement: qualified break of 0.382, target 0.618", "Ch 5 · TD Retracements", "Long/Short", Live,
          &["F|Reference low (p.103): the low from which the up move starts; reference high: the highest high since the market last traded at or below that low. Levels = low + 0.382 and 0.618 x (high - low). Sell side mirrored.",
            "E|First bar after the reference whose high exceeds the 0.382 level, qualified (p.106): previous close below the one before, or open above the level and a higher trade, or previous close plus (previous close - its true low) below the level. Buy stop at the level (a gap fills at the open).",
            "X|Target: the 0.618 level (p.104).",
            "X|Invalidation on the next bar (p.107): open below the 0.382 level: out at the open; open below the breakout close and close below the level: out at the close; high below the breakout bar's high: out at the close.",
            "X|A close below the reference low, the entry day's included, ends the trade (book silent)."],
          "3 choices (R4 #1333 and ours): the reference low is the last Level One TD Point, known one bar later, used for one break only; a close below it ends the trade; a day with a buy and a sell entry is not traded. Such days (R4 #240): SPY 0 of 211, SPX 0 of 242, NIFTY 50 1 of 150 (0.67%). An open beyond the target is no trade. No book figures (UNVERIFIED)."),
        d("tdperl_tdma1", "TD Moving Average I: buy dips to the 5-bar average of lows", "Ch 8 · TD Moving Averages", "Long/Short", Live,
          &["F|p.146: a low above all twelve prior lows starts the 5-bar average of lows for that bar and three more; a further such low extends it. Sell side: a high below all twelve prior highs, average of highs.",
            "E|p.149: \"initiate either long positions, following dips to the moving average of the lows, or short positions, following rallies to the moving average of the highs\". Limit order at the average as known at the previous close, while it is plotted. No entry when the previous close is below that average and the day opens below it: that is the printed exit (p.146).",
            "X|p.146: stay long \"unless the market closes beneath the five-bar moving average of the lows and then the next bar opens below it\": out at that open (mirror short)."],
          "3 choices (R4 #1333): the limit order at the average; the average goes on being computed for the exit after its plot ends; a day that would fill both sides is not traded. Such days (R4 #240): SPY 1 of 613 (0.16%), SPX 0 of 827, NIFTY 50 0 of 573. No book figures (UNVERIFIED)."),
        // ---- seen, not testable
        d("tdperl_tdma2", "TD Moving Average II", "Ch 8 · TD Moving Averages", "Long/Short", NotTestable("3- and 34-bar SMAs with rates of change: \"general tone\" only, no entry or exit rule (p.149-151)"), &["F|3-bar and 34-bar SMA of closes; ROC of the 3-bar vs 2 bars earlier, 34-bar vs 1 bar earlier (p.149-151)."], opt_note),
        d("tdperl_rei", "TD REI with TD POQ", "Ch 7 · TD Oscillators", "Long/Short", NotTestable("no exit or stop in the book, and the printed formula is internally inconsistent (bar value 'X = (H-H2)+(L-L2)' vs 'the difference between the high and low'; denominator 'H5-L5' vs a stated -100..+100 range; Condition II repeats 'high of two bars ago', p.128-132)"),
          &["F|TD REI(5), overbought +40 / oversold -40, duration 6 (p.129-132).", "E|POQ buy (p.130): REI below -40 for six or fewer periods; lower close; next open <= the two prior highs; market trades above the open and above either prior high."], opt_note),
        d("tdperl_demarker1", "TD DeMarker I", "Ch 7 · TD Oscillators", "Long/Short", NotTestable("entries only (p.134-135), no exit or stop; duration threshold differs between buy (13 bars) and sell (6 bars) as printed"), &["E|Buy: reading below 40 for thirteen bars or fewer; close below the low one or two bars earlier; close below the prior close and the open; next open <= either prior close; trades above one of the prior closes (p.134)."], opt_note),
        d("tdperl_demarker2", "TD DeMarker II", "Ch 7 · TD Oscillators", "Long/Short", NotTestable("formula only, no signal or exit rule (p.136-137)"), &["F|8-bar buying vs selling pressure ratio (p.136-137)."], opt_note),
        d("tdperl_pressure", "TD Pressure", "Ch 7 · TD Oscillators", "Long/Short", NotTestable("volume oscillator with arrows but no trade rule (p.137-139); index volume is also missing for most NSE indices"), &["F|(close-open)/range x volume, 5-bar ratio (p.139)."], opt_note),
        d("tdperl_roc", "TD ROC / TD Alignment", "Ch 7 · TD Oscillators", "Long/Short", NotTestable("overbought/oversold readings (97.5/102.5) and a composite score with no trade rule (p.140-142)"), &["F|close / close 12 bars earlier; Alignment = +1/-1 votes of five oscillators (p.140-142)."], opt_note),
        d("tdperl_trendfactor", "TD Trend Factor / TD Propulsion", "Ch 6", "Long/Short", NotTestable("projection levels without trade rules; the Propulsion points X, Y, Z are not defined exactly (p.115-123)"), &["F|5.556% steps from a qualified high/low (p.116-118)."], opt_note),
        d("tdperl_rangeproj", "TD Range Projection / TD Channels", "Ch 9", "Long/Short", NotTestable("forecast levels and 'often' observations without entry/exit rules (p.153-163)"), &["F|Projected high/low from O/H/L/C; Channel I 3-bar MA of lows x 1.03 / highs x 0.97; Channel II highs x 0.995 (p.154-162)."], opt_note),
        d("tdperl_waldo", "TD Waldo patterns 2-8, TD Reverse/Anti-Differential, TD Camouflage, TD Open, TD Trap (stand-alone)", "Ch 10-11", "Long/Short", NotTestable("rules not fully defined: pattern descriptions with no exit, entry or horizon stated (p.167-174, 25-26); Open/Trap/Camouflage are coded as entry choices of the countdown strategies"), &["F|See p.167-174."], opt_note),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let side = if id.ends_with("_long") || id.ends_with("_up") { "Buy" } else if id.ends_with("_short") || id.ends_with("_down") { "Sell" } else { "Both" };
    Some(match id.rsplit_once('_').map_or(id, |x| x.0) {
        "tdperl_seq13" => ("tdperl_seq", "TD Sequential (Perl)", if side == "Buy" { "Buy 13" } else { "Sell 13" }),
        "tdperl_agg13" => ("tdperl_seq", "TD Sequential (Perl)", if side == "Buy" { "Aggressive buy 13" } else { "Aggressive sell 13" }),
        "tdperl_9139" => ("tdperl_seq", "TD Sequential (Perl)", if side == "Buy" { "9-13-9 buy" } else { "9-13-9 sell" }),
        "tdperl_combo1" => ("tdperl_combo", "TD Combo (Perl)", if side == "Buy" { "Version I buy" } else { "Version I sell" }),
        "tdperl_combo2" => ("tdperl_combo", "TD Combo (Perl)", if side == "Buy" { "Version II buy" } else { "Version II sell" }),
        "tdperl_setup" => ("tdperl_setup", "TD Setup (Perl's rules)", side),
        "tdperl_tdline" => ("tdperl_tdline", "TD Lines", side),
        "tdperl_diff" => ("tdperl_short_term", "TD short-term patterns", if side == "Buy" { "Differential up" } else { "Differential down" }),
        "tdperl_clop" => ("tdperl_short_term", "TD short-term patterns", if side == "Buy" { "Clop buy" } else { "Clop sell" }),
        "tdperl_clopwin" => ("tdperl_short_term", "TD short-term patterns", if side == "Buy" { "Clopwin buy" } else { "Clopwin sell" }),
        _ if id == "tdperl_dwave" => ("tdperl_dwave", "TD D-Wave (Perl)", "Wave breaks"),
        _ if id == "tdperl_rebo" => ("tdperl_rebo", "TD REBO", "Daily, open base"),
        _ if id.starts_with("tdperl_") => ("tdperl_other", "DeMark indicators (not testable)", "Seen"),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    if id == "tdperl_dwave" { return Some(vec![p("counts", "0 = Perl 2008 on closes (default), 1 = DeMark 1997: 21/8/5/13/8/21/13-day counts on highs and lows", 0., 0., 1., 1.)]); }
    let setup = || vec![p("setup_n", "TD Setup bars", 9., 7., 11., 1.), p("look", "Setup: close vs close N bars earlier", 4., 3., 5., 1.)];
    let cd = |entry: bool| {
        let mut v = setup();
        v.extend([p("cd_n", "Countdown bars", 13., 11., 15., 1.), p("cd_look", "Countdown: vs N bars earlier", 2., 1., 3., 1.),
            p("mult", "Recycle multiplier upper bound", 1.618, 1.382, 2.618, 0.236), p("recycle_n", "Recycle: setup length (R)", 18., 14., 22., 1.),
            p("recycle_other", "Recycle when neither qualifier applies (0 keep [book silent], 1 restart)", 0., 0., 1., 1.),
            p("recycle_own", "The countdown's own setup reaching R negates it (literal p.22; p.59's 22-bar minimum then cannot occur)", 0., 0., 1., 1.),
            p("max_bars", "Time exit after N bars (0 off) [not from the book]", 0., 0., 24., 6.)]);
        if entry { v.push(p("entry", "Entry: 0 close of 13, 1 flip, 2 Camouflage, 3 Clop, 4 Clopwin, 5 Open, 6 Trap", 0., 0., 6., 1.)); }
        v
    };
    Some(match id {
        "tdperl_seq13_long" | "tdperl_seq13_short" | "tdperl_agg13_long" | "tdperl_agg13_short" => {
            let mut v = cd(true);
            v.extend([p("term_qual", "Bar 13 vs close of bar 8 qualifier", 1., 0., 1., 1.), p("q85", "Bar 8 vs close of bar 5 qualifier", 0., 0., 1., 1.),
                p("term_open", "Termination count on the open (DeMark)", 0., 0., 1., 1.)]);
            v
        }
        "tdperl_9139_long" | "tdperl_9139_short" => {
            let mut v = cd(false);
            v.extend([p("term_qual", "Bar 13 vs close of bar 8 qualifier", 1., 0., 1., 1.), p("q85", "Bar 8 vs close of bar 5 qualifier", 0., 0., 1., 1.),
                p("term_open", "Termination count on the open (DeMark)", 0., 0., 1., 1.)]);
            v
        }
        "tdperl_combo1_long" | "tdperl_combo1_short" | "tdperl_combo2_long" | "tdperl_combo2_short" => {
            let mut v = cd(true);
            v.push(p("combo_eq", "Use <= for the close comparisons (settings dialog p.67)", 0., 0., 1., 1.));
            v
        }
        "tdperl_setup_long" | "tdperl_setup_short" => {
            let mut v = setup();
            v.extend([p("rr", "Reward/risk to TDST must exceed (0 off)", 1.5, 0., 3., 0.5), p("c9_lt_c8", "Optional: bar 9 close beyond bar 8 close", 0., 0., 1., 1.),
                p("prox", "Rule 3 'close proximity': bar-9 close within this many ATR(10) of TDST (vault reading 0.5; 0 = off)", 0.5, 0., 3., 0.25)]);
            v
        }
        "tdperl_tdline_long" => vec![p("level", "TD Point level", 1., 1., 5., 1.), p("gap", "1 = TD Line Gap (DeMark 1997 pdf 102)", 0., 0., 1., 1.),
            p("basis", "0 = intraday break (default), 1 = close beyond the line, then an open beyond it (DeMark 1997 pdf 111-112)", 0., 0., 1., 1.), p("fade", "With basis 1: trade against a break the next open fails to confirm", 0., 0., 1., 1.)],
        "tdperl_tdline_short" => vec![p("level", "TD Point level", 1., 1., 5., 1.), p("gap", "1 = TD Line Gap (DeMark 1997 pdf 102; daily bars)", 0., 0., 1., 1.),
            p("basis", "0 = intraday break (default), 1 = close beyond the line, then an open beyond it (DeMark 1997 pdf 111-112; daily bars)", 0., 0., 1., 1.), p("fade", "With basis 1: trade against a break the next open fails to confirm", 0., 0., 1., 1.), // + intraday wave 3: path
            p("path", "1 = real 1-minute bars (default; days without minute data make no trade), 0 = [Not from the book] daily bar path (adverse break first)", 1., 0., 1., 1.)],
        "tdperl_rebo" => vec![p("k", "Breakout fraction of prior true range", 0.382, 0.236, 0.618, 0.118), // + K25: path
            p("path", "1 = real 1-minute bars (default; days without minute data open no position), 0 = [Not from the book] daily bar path", 1., 0., 1., 1.),
            // DeMark 1997 pdf 122-124; any of these runs on daily bars
            p("base", "0 = today's open (default), 1 = yesterday's close (no fill when the day does not trade the level)", 0., 0., 1., 1.),
            p("range", "0 = prior true range (default), 1 = smallest true range of 4 days, 2 = three-day true high less true low", 0., 0., 2., 1.),
            p("qualifier", "1 = upside only after a down close, downside only after an up close", 0., 0., 1., 1.),
            p("fade", "1 = sell the upper level and buy the lower", 0., 0., 1., 1.)],
        "tdperl_diff_up" | "tdperl_diff_down" => vec![
            p("rule", "0 = Perl 2008 (buying and selling pressure), 1 = DeMark 1997 (close-low / high-close only)", 0., 0., 1., 1.),
            p("side", "With rule 1: 0 reversal after two closes against, 1 continuation after two closes with the trade and a smaller difference (1997)", 0., 0., 1., 1.),
            p("pattern", "0 TD Differential, 1 close pattern, 2 Williams valise (both 1997)", 0., 0., 2., 1.),
            p("hold", "Exit at the close N bars later (1997: within three days)", 1., 1., 3., 1.)],
        "tdperl_clopwin_long" | "tdperl_clopwin_short" => vec![
            p("test", "0 = close vs prior close (Perl), 1 = reference day's close vs its open (DeMark 1997)", 0., 0., 1., 1.),
            p("confirm", "1 = wait for the next bar to exceed the signal bar's extreme, exit that close (1997)", 0., 0., 1., 1.)],
        _ if id.starts_with("tdperl_") && catalogue().iter().any(|s| s.id == id) => vec![],
        _ => return None,
    })
}

// ---------------------------------------------------------------- prices

/// Bars up to `to`; `short` mirrors them so that every sell rule is the buy rule.
struct Bars { o: Vec<f64>, h: Vec<f64>, l: Vec<f64>, c: Vec<f64>, th: Vec<f64>, tl: Vec<f64>, s: f64 }

impl Bars {
    fn new(x: &Ctx, to: usize, short: bool) -> Bars {
        let n = to + 1;
        let s = if short { -1. } else { 1. };
        let (o, c): (Vec<f64>, Vec<f64>) = (0..n).map(|i| (s * x.o[i], s * x.c[i])).unzip();
        let (h, l): (Vec<f64>, Vec<f64>) = (0..n).map(|i| if short { (-x.l[i], -x.h[i]) } else { (x.h[i], x.l[i]) }).unzip();
        let th = (0..n).map(|i| if i == 0 { h[0] } else { h[i].max(c[i - 1]) }).collect();
        let tl = (0..n).map(|i| if i == 0 { l[0] } else { l[i].min(c[i - 1]) }).collect();
        Bars { o, h, l, c, th, tl, s }
    }
    fn n(&self) -> usize { self.c.len() }
    /// Real price of a (possibly mirrored) level.
    fn px(&self, v: f64) -> f64 { self.s * v }
    /// TD risk level over bars a..=b: lowest true low minus that bar's true range (latest bar on ties).
    fn risk(&self, a: usize, b: usize) -> f64 {
        let j = (a..=b).rev().min_by(|&p, &q| self.tl[p].partial_cmp(&self.tl[q]).unwrap()).unwrap();
        self.tl[j] - (self.th[j] - self.tl[j])
    }
}

/// Buy-setup count on bars `b` (c < c[look] streak started by a bearish price flip); `up` = sell setup.
fn setup_count(b: &Bars, look: usize, up: bool) -> Vec<u32> {
    let mut v = vec![0u32; b.n()];
    let beyond = |i: usize| if up { b.c[i] > b.c[i - look] } else { b.c[i] < b.c[i - look] };
    let before = |i: usize| if up { b.c[i] < b.c[i - look] } else { b.c[i] > b.c[i - look] };
    for i in look + 1..b.n() {
        if beyond(i) {
            v[i] = if v[i - 1] > 0 { v[i - 1] + 1 } else if before(i - 1) { 1 } else { 0 };
        }
    }
    v
}

// ---------------------------------------------------------------- countdowns

#[derive(Clone, Copy, PartialEq)]
enum Kind { Seq, Agg, Combo1, Combo2 }

struct Opts { kind: Kind, setup_n: u32, look: usize, cd_n: usize, cd_look: usize, term_qual: bool, q85: bool, term_open: bool,
    mult: f64, recycle_n: u32, recycle_other: bool, combo_eq: bool, recycle_own: bool }

/// A completed countdown 13 (in mirrored-bar coordinates for sells).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Sig { i: usize, first: usize, risk: f64 }

struct Cd { s1: usize, end: usize, tdst: f64, lo: f64, hi: f64, counted: Vec<usize> }

fn countdowns(b: &Bars, o: &Opts) -> Vec<Sig> {
    let (bs, ss) = (setup_count(b, o.look, false), setup_count(b, o.look, true));
    let sn = o.setup_n as usize;
    let lt = |a: f64, z: f64| if o.combo_eq { a <= z } else { a < z };
    // Does bar j count as the next countdown bar?
    let qualifies = |cd: &Cd, j: usize| -> bool {
        if j < o.cd_look.max(2) { return false; }
        let k = cd.counted.len();
        let last = cd.counted.last().map(|&m| b.c[m]);
        let mut ok = match o.kind {
            Kind::Seq => if k + 1 == o.cd_n && o.term_open { b.o[j] <= b.l[j - o.cd_look] } else { b.c[j] <= b.l[j - o.cd_look] },
            Kind::Agg => b.l[j] <= b.l[j - o.cd_look],
            Kind::Combo1 | Kind::Combo2 => {
                let succ = last.map_or(true, |v| lt(b.c[j], v));
                if o.kind == Kind::Combo2 && k >= 10 { succ } else { b.c[j] <= b.l[j - o.cd_look] && b.l[j] <= b.l[j - 1] && lt(b.c[j], b.c[j - 1]) && succ }
            }
        };
        if matches!(o.kind, Kind::Seq | Kind::Agg) {
            if o.term_qual && k + 1 == o.cd_n && o.cd_n >= 8 { ok &= b.l[j] <= b.c[cd.counted[o.cd_n - 6]]; }
            if o.q85 && k + 1 == 8 && o.cd_n > 8 { ok &= b.l[j] <= b.c[cd.counted[4]]; }
        }
        ok
    };
    let start = |s1: usize, s9: usize| Cd {
        s1, end: s9,
        tdst: (s1..=s9).map(|j| b.th[j]).fold(f64::MIN, f64::max),
        lo: (s1..=s9).map(|j| b.tl[j]).fold(f64::MAX, f64::min),
        hi: (s1..=s9).map(|j| b.th[j]).fold(f64::MIN, f64::max),
        counted: vec![],
    };
    // a setup taken over after its bar nine: TDST stays bars 1-9, the range is its whole length so far (p.22)
    let grown = |s1: usize, i: usize| Cd { end: i, lo: (s1..=i).map(|j| b.tl[j]).fold(f64::MAX, f64::min), hi: (s1..=i).map(|j| b.th[j]).fold(f64::MIN, f64::max), ..start(s1, s1 + sn - 1) };
    let combo = matches!(o.kind, Kind::Combo1 | Kind::Combo2);
    let mut out = vec![];
    let mut st: Option<Cd> = None;
    let mut cur: Option<usize> = None; // bar one of the buy setup in progress
    for i in 0..b.n() {
        if bs[i] == 1 { cur = Some(i) } else if bs[i] == 0 { cur = None }
        // "Use Maximum Setup": the active setup's range grows while it extends beyond nine.
        if let Some(cd) = st.as_mut() {
            if cur == Some(cd.s1) && i > cd.end { cd.end = i; cd.lo = cd.lo.min(b.tl[i]); cd.hi = cd.hi.max(b.th[i]); }
        }
        if st.as_ref().is_some_and(|cd| ss[i] == o.setup_n || b.tl[i] > cd.tdst) { st = None; }
        let mut retro: Option<usize> = None; // recount from this bar up to i-1
        // R4 #1162 (1): the countdown's own setup reaching R negates it only as an option; literal p.22 would break p.59's 22-bar minimum
        if o.recycle_own && bs[i] == o.recycle_n && cur.is_some_and(|s| st.as_ref().is_some_and(|cd| cd.s1 == s)) { st = None; }
        if let Some(s) = cur.filter(|&s| bs[i] == o.recycle_n && st.as_ref().is_some_and(|cd| cd.s1 != s)) {
            st = Some(grown(s, i));
            retro = Some(if combo { s } else { s + sn - 1 });
        }
        if bs[i] == o.setup_n && sn > 0 {
            let s1 = i + 1 - sn;
            let restart = match st.as_ref() {
                None => true,
                Some(cd) => {
                    let n = start(s1, i);
                    let (cmin, cmax) = (s1..=i).fold((f64::MAX, f64::MIN), |(a, z), j| (a.min(b.c[j]), z.max(b.c[j])));
                    let r = (n.hi - n.lo) / (cd.hi - cd.lo);
                    let within = cmin >= cd.lo && cmax <= cd.hi && n.lo >= cd.lo;
                    if r >= 1.0 && r < o.mult { true } else if within { false } else { o.recycle_other }
                }
            };
            if restart {
                st = Some(start(s1, i));
                retro = if combo { Some(s1) } else { None };
            }
        }
        // qualifier I again on each bar a later setup runs past nine (p.22)
        if let (Some(s), Some(cd)) = (cur, st.as_ref()) {
            if bs[i] > o.setup_n && s > cd.s1 {
                let n = grown(s, i);
                let r = (n.hi - n.lo) / (cd.hi - cd.lo);
                if r >= 1.0 && r < o.mult { st = Some(n); retro = Some(if combo { s } else { s + sn - 1 }); }
            }
        }
        if let (Some(cd), Some(r)) = (st.as_mut(), retro) {
            for j in r..i {
                if cd.counted.len() < o.cd_n && qualifies(cd, j) { cd.counted.push(j); }
            }
        }
        // R4 #1162 (3): a 13th inside the recount lies in the past: that count is over, no entry
        if st.as_ref().is_some_and(|cd| cd.counted.len() >= o.cd_n) { st = None; }
        if let Some(cd) = st.as_mut() {
            if qualifies(cd, i) {
                cd.counted.push(i);
                if cd.counted.len() == o.cd_n {
                    out.push(Sig { i, first: cd.counted[0], risk: b.risk(cd.counted[0], i) });
                    st = None;
                }
            }
        }
    }
    out
}

/// 9-13-9: the first buy setup after each buy 13 that begins after it, follows a bullish flip, with no sell setup between.
fn nine_thirteen_nine(b: &Bars, sigs: &[Sig], o: &Opts) -> Vec<Sig> {
    let (bs, ss) = (setup_count(b, o.look, false), setup_count(b, o.look, true));
    let sn = o.setup_n as usize;
    let mut out = vec![];
    for (k, s) in sigs.iter().enumerate() {
        let next13 = sigs.get(k + 1).map_or(b.n(), |z| z.i);
        let mut flip: Option<usize> = None;
        for j in s.i + 1..b.n().min(next13) {
            if ss[j] == o.setup_n { break; }
            if j > o.look && b.c[j] > b.c[j - o.look] && b.c[j - 1] < b.c[j - 1 - o.look] && flip.is_none() { flip = Some(j); }
            if bs[j] == o.setup_n {
                let s1 = j + 1 - sn;
                if s1 > s.i && flip.is_some_and(|f| f < s1) {
                    out.push(Sig { i: j, first: s.first, risk: b.risk(s.first, j) });
                    break;
                }
            }
        }
    }
    out
}

// ---------------------------------------------------------------- trades

fn trade(b: &Bars, i: usize, px: f64, kind: &'static str) -> Trade {
    Trade { dir: b.s, legs: vec![Leg { i, px: b.px(px), w: 1. }], exit_i: i, exit_px: b.px(px), reason: String::new(),
        entry_kind: kind, signal_i: i, open: false, exits: vec![] }
}
fn close(mut t: Trade, b: &Bars, i: usize, px: f64, why: &str) -> Trade {
    t.exit_i = i; t.exit_px = b.px(px); t.signal_i = i; t.reason = why.into(); t
}
fn finish(cur: Option<Trade>, x: &Ctx, to: usize, out: &mut Vec<Trade>) {
    if let Some(mut t) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
}

/// Long side (on mirrored bars for shorts) of a countdown signal with the book stop and the opposite signal as exit.
fn run_countdown(x: &Ctx, b: &Bars, sigs: &[Sig], opp: &[usize], entry: u32, max_bars: usize, from: usize, to: usize) -> Vec<Trade> {
    let n = b.n();
    let mut out = vec![];
    let mut cur: Option<(Trade, f64)> = None;
    let mut waiting: Option<Sig> = None; // conservative / alternative entry pending
    let (mut si, mut oi) = (0, 0);
    for i in 0..n {
        let opp_now = { while oi < opp.len() && opp[oi] < i { oi += 1 } oi < opp.len() && opp[oi] == i };
        let sig_now = { while si < sigs.len() && sigs[si].i < i { si += 1 } sigs.get(si).filter(|s| s.i == i).copied() };
        if let Some((t, risk)) = cur.take() {
            let e = t.legs[0].i;
            if b.o[i] <= risk { out.push(close(t, b, i, b.o[i], "TD risk level (gap)")); }
            else if b.l[i] <= risk { out.push(close(t, b, i, risk, "TD risk level")); }
            else if opp_now { out.push(close(t, b, i, b.c[i], "Opposite signal (p.49)")); }
            else if max_bars > 0 && i >= e + max_bars { out.push(close(t, b, i, b.c[i], "Time exit [not from the book]")); }
            else { cur = Some((t, risk)); }
            continue; // no re-entry on an exit bar
        }
        if let Some(s) = sig_now { waiting = Some(s); }
        let Some(s) = waiting else { continue };
        if entry == 0 {
            waiting = None;
            if i >= from && i < to { cur = Some((trade(b, i, b.c[i], "close"), s.risk)); }
            continue;
        }
        if i == s.i || i < 5 { continue; } // alternative entries start on the bar after the 13
        if opp_now || b.l[i] <= s.risk { waiting = None; continue; } // [book silent] signal void
        let (o, h, l, c) = (b.o[i], b.h[i], b.l[i], b.c[i]);
        let (po, pc, ph, pl) = (b.o[i - 1], b.c[i - 1], b.h[i - 1], b.l[i - 1]);
        let (fill, kind) = match entry {
            1 => ((c > b.c[i - 4]).then_some(c), "close"),
            2 => ((c < pc && c > o && l < b.tl[i - 2]).then_some(c), "close"),
            3 => ((o < pc && o < po && h > pc.max(po)).then_some(pc.max(po)), "stop"),
            4 => ((o.max(c) <= po.max(pc) && o.min(c) >= po.min(pc) && c > pc).then_some(c), "close"),
            5 => ((o < pl && h > pl).then_some(pl), "stop"),
            _ => ((o >= pl && o <= ph && h > ph).then_some(ph), "stop"),
        };
        if let Some(px) = fill {
            waiting = None;
            if i >= from && i < to { cur = Some((trade(b, i, px, kind), s.risk)); }
        }
    }
    finish(cur.map(|c| c.0), x, to, &mut out);
    out
}

fn run_setup(x: &Ctx, b: &Bars, look: usize, sn: u32, rr: f64, c9: bool, prox: f64, from: usize, to: usize) -> Vec<Trade> {
    let (bs, ss) = (setup_count(b, look, false), setup_count(b, look, true));
    let n9 = sn as usize;
    let mut support: Option<f64> = None; // TDST support: true low of the latest completed opposite setup
    let mut out = vec![];
    let mut cur: Option<(Trade, f64, f64)> = None;
    for i in 0..b.n() {
        if let Some((t, risk, tgt)) = cur.take() {
            // R4 #309 (3): a bar that opens through the target (or the stop) fills it at the open first; inside the bar the stop first
            if b.o[i] >= tgt { out.push(close(t, b, i, b.o[i], "TDST target (gap)")); }
            else if b.o[i] <= risk { out.push(close(t, b, i, b.o[i], "TD risk level (gap)")); }
            else if b.l[i] <= risk { out.push(close(t, b, i, risk, "TD risk level")); }
            else if b.h[i] >= tgt { out.push(close(t, b, i, tgt, "TDST target")); }
            else { cur = Some((t, risk, tgt)); }
        } else if bs[i] == sn && n9 >= 4 && i >= from && i < to {
            let s1 = i + 1 - n9;
            let perfected = b.l[i - 1].min(b.l[i]) <= b.l[i - 3].min(b.l[i - 2]);
            let held = support.is_some_and(|sup| (s1..=i).all(|j| b.c[j] >= sup));
            let risk = b.risk(s1, i);
            let tgt = (s1..=i).map(|j| b.th[j]).fold(f64::MIN, f64::max);
            let ok_rr = rr <= 0. || tgt - b.c[i] > rr * (b.c[i] - risk);
            // rule 3 (R4 #309 (3)): the bar-nine close within prox x ATR(10) of TDST (ATR = mean true range of the 10 bars ending at i)
            let near = prox <= 0. || (i >= 9 && support.is_some_and(|sup| (b.c[i] - sup).abs() <= prox * (i - 9..=i).map(|j| b.th[j] - b.tl[j]).sum::<f64>() / 10.));
            if perfected && held && ok_rr && near && (!c9 || b.c[i] < b.c[i - 1]) {
                cur = Some((trade(b, i, b.c[i], "close"), risk, tgt));
            }
        }
        if ss[i] == sn && n9 > 0 { support = Some((i + 1 - n9..=i).map(|j| b.tl[j]).fold(f64::MAX, f64::min)); }
    }
    finish(cur.map(|c| c.0), x, to, &mut out);
    out
}

// ---------------------------------------------------------------- TD Lines

#[derive(Clone, Copy, Debug)]
struct Brk { q: bool, i: usize, level: f64, fill: f64, target: f64, p1: usize, p2: usize }

/// Qualified upside breaks of TD Supply Lines on bars `b` (demand-line downside breaks on mirrored bars).
fn line_breaks(b: &Bars, lvl: usize) -> Vec<Brk> { line_breaks_1997(b, lvl, false, false, &mut vec![]) }

/// DeMark 1997: `gap` joins the TD point to the first later lap (pdf 102); `critical` needs a close beyond the line and then
/// an open beyond it, and pushes the days where the open failed into `failed` (pdf 111-112).
fn line_breaks_1997(b: &Bars, lvl: usize, gap: bool, critical: bool, failed: &mut Vec<usize>) -> Vec<Brk> {
    let n = b.n();
    let point = |p: usize| p >= lvl && p + lvl < n && (1..=lvl).all(|k| b.h[p] > b.h[p - k] && b.h[p] > b.h[p + k]);
    let mut pts: Vec<usize> = vec![];
    let mut broken: Option<(usize, usize)> = None;
    let mut out = vec![];
    for i in 0..n {
        // a point at p is confirmed by the close of p+lvl and usable from bar p+lvl+1
        if i > lvl && point(i - 1 - lvl) { pts.push(i - 1 - lvl); }
        let pair = if gap {
            pts.iter().rev().find_map(|&p| (p + 1..i).find(|&g| b.h[g] < b.c[g - 1]).filter(|&g| b.h[g] < b.h[p]).map(|g| (g, p)))
        } else {
            pts.last().and_then(|&p1| pts.iter().rev().skip(1).find(|&&p| b.h[p] > b.h[p1]).map(|&p2| (p1, p2)))
        };
        let Some((p1, p2)) = pair else { continue };
        if broken == Some((p2, p1)) || i < 2 { continue; }
        let line = |j: usize| b.h[p1] + (b.h[p1] - b.h[p2]) / (p1 - p2) as f64 * (j as f64 - p1 as f64);
        let lv = line(i);
        if critical {
            if !(b.c[i - 1] > line(i - 1) && b.c[i - 2] <= line(i - 2)) { continue; }
            broken = Some((p2, p1));
            if b.o[i] <= lv { failed.push(i); continue; }
            let j = (p2..i).rev().min_by(|&p, &q| b.tl[p].partial_cmp(&b.tl[q]).unwrap()).unwrap();
            out.push(Brk { q: true, i, level: lv, fill: b.o[i], target: lv + (line(j) - b.tl[j]), p1, p2 });
            continue;
        }
        if b.h[i] <= lv { continue; }
        broken = Some((p2, p1));
        let q1 = b.c[i - 1] < b.c[i - 2];
        let q2 = b.o[i] > lv;
        let q3 = b.c[i - 1] + (b.c[i - 1] - b.l[i - 1].min(b.c[i - 2])) < lv;
        {
            let j = (p2..i).rev().min_by(|&p, &q| b.tl[p].partial_cmp(&b.tl[q]).unwrap()).unwrap();
            out.push(Brk { q: q1 || q2 || q3, i, level: lv, fill: b.o[i].max(lv), target: lv + (line(j) - b.tl[j]), p1, p2 });
        }
    }
    out
}

fn run_lines(x: &Ctx, b: &Bars, m: &Bars, lvl: usize, gap: bool, critical: bool, fade: bool, from: usize, to: usize) -> Vec<Trade> {
    let mut failed = vec![];
    let mut ups = line_breaks_1997(b, lvl, gap, critical, &mut failed);
    ups.retain(|k| k.q);
    let mut downs: Vec<Brk> = line_breaks_1997(m, lvl, gap, critical, &mut vec![]); // mirrored: qualified opposite (adverse) breaks
    downs.retain(|k| k.q);
    let mut out = vec![];
    let mut cur: Option<(Trade, Brk)> = None;
    let (mut ui, mut di) = (0, 0);
    for i in 0..b.n() {
        let adverse = { while di < downs.len() && downs[di].i < i { di += 1 } downs.get(di).filter(|d| d.i == i).map(|d| -d.fill) };
        let up = { while ui < ups.len() && ups[ui].i < i { ui += 1 } ups.get(ui).filter(|u| u.i == i).copied() };
        if let Some((t, k)) = cur.take() {
            let tgt = k.target;
            let after = i == k.i + 1;
            let line_here = { let (p1, p2) = (k.p1, k.p2); b.h[p1] + (b.h[p1] - b.h[p2]) / (p1 - p2) as f64 * (i as f64 - p1 as f64) };
            if after && b.o[i] < k.level { out.push(close(t, b, i, b.o[i], "Open failure (p.100)")); }
            else if b.o[i] >= tgt { out.push(close(t, b, i, b.o[i], "TD Line objective (gap)")); }
            else if let Some(px) = adverse { out.push(close(t, b, i, px, "Qualified opposite TD Line break (p.100)")); }
            else if b.h[i] >= tgt { out.push(close(t, b, i, tgt, "TD Line objective")); }
            else if after && b.o[i] < line_here && b.c[i] < k.level { out.push(close(t, b, i, b.c[i], "Close failure (p.101)")); }
            else if after && b.h[i] <= b.h[k.i] { out.push(close(t, b, i, b.c[i], "High failure (p.101)")); }
            else { cur = Some((t, k)); }
            continue;
        }
        if let Some(k) = up {
            if i >= from {
                let t = trade(b, i, k.fill, if k.fill > b.o[i] { "stop" } else { "open" });
                if b.h[i] >= k.target { out.push(close(t, b, i, k.target.max(k.fill), "TD Line objective (entry bar)")); }
                else { cur = Some((t, k)); }
            }
        }
    }
    finish(cur.map(|c| c.0), x, to, &mut out);
    if fade {
        // [Not from the book] exit of a faded failure: the close of the same day
        for i in failed.into_iter().filter(|&i| i >= from) {
            if out.iter().any(|t| t.legs[0].i <= i && i <= t.exit_i) { continue; } // one position at a time
            let t = Trade { dir: -b.s, legs: vec![Leg { i, px: b.px(b.o[i]), w: 1. }], exit_i: i, exit_px: b.px(b.c[i]),
                reason: "Failed critical-price break faded: close of the day".into(), entry_kind: "open", signal_i: i, open: false, exits: vec![] };
            out.push(t);
        }
        out.sort_by_key(|t| t.legs[0].i);
    }
    out
}

// ---- intraday wave 3 (claude/titles-k24-1103): TD Demand Line downside break on real 1-minute bars
/// `run_lines` with the minutes deciding what the daily bar cannot (b = mirrored bars, so the short is a long here).
/// Entry day: the line stop fills on the first minute reaching it, the objective is live from the fill minute on (it lies
/// beyond the fill, so in that minute it can only come after it). Later days: open failure / objective gap at the daily
/// open, then first of objective (limit) and qualified opposite break (stop) on the minutes (`first_exit`: nearer the
/// open on a two-level minute = ambiguous), else the close failures. Day without minutes: daily bar if it reaches at most
/// one exit level, otherwise the trade is dropped (order unknown).
fn run_lines_minutes(x: &Ctx, b: &Bars, m: &Bars, lvl: usize, from: usize, to: usize) -> Vec<Trade> {
    use crate::intraday::{first_touch, Bar1, Level, Touch};
    let ups = line_breaks(b, lvl).into_iter().filter(|k| k.q).collect::<Vec<_>>();
    let downs: Vec<Brk> = line_breaks(m, lvl).into_iter().filter(|k| k.q).collect::<Vec<_>>();
    let mir = |v: Vec<Bar1>| -> Vec<Bar1> { if b.s > 0. { v } else { v.into_iter().map(|z| Bar1 { m: z.m, o: -z.o, h: -z.l, l: -z.h, c: -z.c }).collect() } };
    const AMB: &str = " [ambiguous minute: the level nearer its open taken first]";
    let mut out = vec![];
    let mut cur: Option<(Trade, Brk)> = None;
    let (mut ui, mut di) = (0, 0);
    for i in 0..b.n() {
        let adverse = { while di < downs.len() && downs[di].i < i { di += 1 } downs.get(di).filter(|d| d.i == i).map(|d| (-d.level, -d.fill)) };
        let up = { while ui < ups.len() && ups[ui].i < i { ui += 1 } ups.get(ui).filter(|u| u.i == i).copied() };
        if let Some((t, k)) = cur.take() {
            let tgt = k.target;
            let after = i == k.i + 1;
            let line_here = { let (p1, p2) = (k.p1, k.p2); b.h[p1] + (b.h[p1] - b.h[p2]) / (p1 - p2) as f64 * (i as f64 - p1 as f64) };
            if after && b.o[i] < k.level { out.push(close(t, b, i, b.o[i], "Open failure (p.100)")); continue; }
            if b.o[i] >= tgt { out.push(close(t, b, i, b.o[i], "TD Line objective (gap)")); continue; }
            if let Some((_, fill)) = adverse.filter(|a| b.o[i] <= a.0) { out.push(close(t, b, i, fill, "Qualified opposite TD Line break (p.100), at the open")); continue; }
            let mut lv = vec![Level { up: true, px: tgt }];
            if let Some((a, _)) = adverse { lv.push(Level { up: false, px: a }); }
            match crate::intraday_w2b::day(x, i).map(mir) {
                Some(bars) => {
                    if let Some((kk, _, px, amb)) = crate::intraday_w2b::first_exit(&bars, 0, &lv) {
                        let why = if kk == 0 { "TD Line objective" } else { "Qualified opposite TD Line break (p.100)" };
                        out.push(close(t, b, i, px, &format!("{why}{}", if amb { AMB } else { "" })));
                        continue;
                    }
                }
                None => {
                    let (hit_t, hit_a) = (b.h[i] >= tgt, adverse.is_some_and(|a| b.l[i] <= a.0));
                    if hit_t && hit_a { continue; } // both exits inside one daily bar and no minutes: order unknown, trade not taken
                    if hit_a { out.push(close(t, b, i, adverse.unwrap().1, "Qualified opposite TD Line break (p.100), daily bar (no minutes)")); continue; }
                    if hit_t { out.push(close(t, b, i, tgt, "TD Line objective, daily bar (no minutes)")); continue; }
                }
            }
            if after && b.o[i] < line_here && b.c[i] < k.level { out.push(close(t, b, i, b.c[i], "Close failure (p.101)")); }
            else if after && b.h[i] <= b.h[k.i] { out.push(close(t, b, i, b.c[i], "High failure (p.101)")); }
            else { cur = Some((t, k)); }
            continue;
        }
        let Some(k) = up.filter(|_| i >= from) else { continue };
        let Some(bars) = crate::intraday_w2b::day(x, i).map(mir) else { continue };
        let Touch::Hit { bar: kf, px, .. } = first_touch(&bars, 0, &[Level { up: true, px: k.level }]) else { continue };
        let t = trade(b, i, px, if kf == 0 && px == bars[0].o { "open" } else { "stop" });
        match first_touch(&bars, kf, &[Level { up: true, px: k.target }]) {
            Touch::Hit { px: xp, .. } => out.push(close(t, b, i, xp, "TD Line objective (entry bar)")),
            _ => cur = Some((t, k)),
        }
    }
    finish(cur.map(|c| c.0), x, to, &mut out);
    out
}
// ---- end intraday wave 3

// ---------------------------------------------------------------- REBO and short-term patterns

fn run_rebo(x: &Ctx, b: &Bars, k: f64, from: usize, to: usize) -> Vec<Trade> {
    let mut out = vec![];
    let mut cur: Option<Trade> = None;
    for i in from.max(2)..=to {
        let r = b.th[i - 1] - b.tl[i - 1];
        let (up, dn) = (b.o[i] + k * r, b.o[i] - k * r);
        let (hu, hd) = (b.h[i] >= up, b.l[i] <= dn);
        let side = cur.as_ref().map_or(0., |t| t.dir);
        let new = match (side > 0., side < 0., hu, hd) {
            (true, _, _, true) => Some((-1., dn)),
            (_, true, true, _) => Some((1., up)),
            (false, false, true, false) => Some((1., up)),
            (false, false, false, true) => Some((-1., dn)),
            _ => None,
        };
        if let Some((dir, px)) = new {
            if let Some(mut t) = cur.take() { t.exit_i = i; t.exit_px = px; t.signal_i = i; t.reason = "Opposite REBO break".into(); out.push(t); }
            cur = Some(Trade { dir, legs: vec![Leg { i, px, w: 1. }], exit_i: i, exit_px: px, reason: String::new(), entry_kind: "stop", signal_i: i, open: false, exits: vec![] });
        }
    }
    finish(cur, x, to, &mut out);
    out
}

/// DeMark 1997 REBO settings (pdf 122-124) on daily bars, stop-and-reverse.
#[allow(clippy::too_many_arguments)]
fn run_rebo_1997(x: &Ctx, b: &Bars, k: f64, prev: bool, range: u8, qualifier: bool, fade: bool, from: usize, to: usize) -> Vec<Trade> {
    let mut out = vec![];
    let mut cur: Option<Trade> = None;
    for i in from.max(4)..=to {
        let tr = |j: usize| b.th[j] - b.tl[j];
        let r = match range {
            1 => (i - 4..i).map(tr).fold(f64::INFINITY, f64::min),
            2 => b.th[i - 3..i].iter().copied().fold(f64::NEG_INFINITY, f64::max) - b.tl[i - 3..i].iter().copied().fold(f64::INFINITY, f64::min),
            _ => tr(i - 1),
        };
        let base = if prev { b.c[i - 1] } else { b.o[i] };
        let hits: Vec<(f64, f64)> = [1.0f64, -1.0].into_iter().filter_map(|side| {
            let level = base + side * k * r;
            let touched = (if side > 0. { b.h[i] >= level } else { b.l[i] <= level }) && (!prev || (b.l[i] <= level && b.h[i] >= level));
            let ok = !qualifier || (b.c[i - 2] - b.c[i - 1]) * side > 0.;
            (touched && ok).then_some((if fade { -side } else { side }, level))
        }).collect();
        let new = match &cur {
            Some(t) => hits.iter().find(|h| h.0 != t.dir).copied(),
            None => (hits.len() == 1).then(|| hits[0]),
        };
        if let Some((dir, px)) = new {
            if let Some(mut t) = cur.take() { t.exit_i = i; t.exit_px = px; t.signal_i = i; t.reason = "Opposite REBO level".into(); out.push(t); }
            let kind = if fade { "limit" } else { "stop" };
            cur = Some(Trade { dir, legs: vec![Leg { i, px, w: 1. }], exit_i: i, exit_px: px, reason: String::new(), entry_kind: kind, signal_i: i, open: false, exits: vec![] });
        }
    }
    finish(cur, x, to, &mut out);
    out
}

/// The REBO level touches inside one minute, in order: (direction, fill), and whether the order is a convention.
/// One level: filled at it, or at the minute's open when it opened through it. Both: the one it opened through first, else
/// the one nearer the open [convention, ambiguous]; then the other at its level; then the first again if the minute closed
/// beyond it (the shortest path through open, both levels and close).
fn rebo_touches(z: &crate::intraday::Bar1, up: f64, dn: f64) -> (Vec<(f64, f64)>, bool) {
    let (hu, hd) = (z.h >= up, z.l <= dn);
    match (hu, hd) {
        (false, false) => (vec![], false),
        (true, false) => (vec![(1., z.o.max(up))], false),
        (false, true) => (vec![(-1., z.o.min(dn))], false),
        (true, true) => {
            let (tu, td) = (z.o >= up, z.o <= dn);
            let (up_first, amb) = if tu != td { (tu, false) } else { ((up - z.o).abs() <= (z.o - dn).abs(), true) };
            let mut v = if up_first { vec![(1., z.o.max(up)), (-1., dn)] } else { vec![(-1., z.o.min(dn)), (1., up)] };
            if up_first && z.c >= up { v.push((1., up)); }
            if !up_first && z.c <= dn { v.push((-1., dn)); }
            (v, amb)
        }
    }
}

/// K25: TD REBO stop-and-reverse walked on real 1-minute bars (see the catalogue's minute-path rule).
fn run_rebo_minutes(x: &Ctx, b: &Bars, k: f64, from: usize, to: usize) -> Vec<Trade> {
    const AMB: &str = " [ambiguous minute: the level nearer its open taken first]";
    let mut out = vec![];
    let mut cur: Option<Trade> = None;
    for i in from.max(2)..=to {
        let r = b.th[i - 1] - b.tl[i - 1];
        let (up, dn) = (b.o[i] + k * r, b.o[i] - k * r);
        let Some(bars) = crate::intraday_w2b::day(x, i) else {
            // no minutes (none loaded, excluded day, rejected NIFTY 50 day): no new position; the adverse exit is certain
            if let Some(t) = cur.take() {
                if t.dir > 0. && b.l[i] <= dn { out.push(close(t, b, i, b.o[i].min(dn), "Opposite REBO break")); }
                else if t.dir < 0. && b.h[i] >= up { out.push(close(t, b, i, b.o[i].max(up), "Opposite REBO break")); }
                else { cur = Some(t); }
            }
            continue;
        };
        for z in &bars {
            let (seq, amb) = rebo_touches(z, up, dn);
            for (dir, px) in seq {
                if cur.as_ref().is_some_and(|t| t.dir == dir) { continue; }
                if let Some(t) = cur.take() { out.push(close(t, b, i, px, &format!("Opposite REBO break{}", if amb { AMB } else { "" }))); }
                cur = Some(Trade { dir, legs: vec![Leg { i, px, w: 1. }], exit_i: i, exit_px: px, reason: String::new(), entry_kind: "stop", signal_i: i, open: false, exits: vec![] });
            }
        }
    }
    finish(cur, x, to, &mut out);
    out
}

/// One-bar forecast tests: entry by `sig(i)` -> (price, kind), exit at close of bar i + hold.
fn run_pattern(x: &Ctx, b: &Bars, hold: usize, from: usize, to: usize, sig: &dyn Fn(usize) -> Option<(f64, &'static str)>) -> Vec<Trade> {
    let mut out = vec![];
    let mut busy_until = 0;
    for i in from.max(5)..=to {
        if i + hold > to || (i < busy_until) { continue; }
        if let Some((px, kind)) = sig(i) {
            out.push(close(trade(b, i, px, kind), b, i + hold, b.c[i + hold], if hold == 0 { "Same-day close" } else { "Next close" }));
            busy_until = i + hold;
        }
    }
    let _ = x;
    out
}

// ---------------------------------------------------------------- R4 #1333 cards

/// What an open trade needs for its exit: entry bar and up to three levels (in that side's bar coordinates).
#[derive(Clone, Copy)]
struct St { e: usize, a: f64, lo: f64, tg: f64 }

/// One position at a time over both sides (0 = long bars, 1 = mirrored). `enter` gives the trade and, if it stays open,
/// its state; a bar on which both sides would enter is skipped (order unknown); no re-entry on an exit bar.
fn two_sided(x: &Ctx, sides: [&Bars; 2], from: usize, to: usize,
             enter: &dyn Fn(usize, usize) -> Option<(Trade, Option<St>)>,
             exit: &dyn Fn(usize, St, usize) -> Option<(f64, &'static str)>) -> Vec<Trade> {
    let mut out = vec![];
    let mut cur: Option<(Trade, St, usize)> = None;
    for i in 0..=to {
        if let Some((t, st, s)) = cur.take() {
            match exit(s, st, i) { Some((px, why)) => out.push(close(t, sides[s], i, px, why)), None => cur = Some((t, st, s)) }
            continue;
        }
        if i < from { continue; }
        match (enter(0, i), enter(1, i)) {
            (Some((t, st)), None) => match st { Some(st) => cur = Some((t, st, 0)), None => out.push(t) },
            (None, Some((t, st))) => match st { Some(st) => cur = Some((t, st, 1)), None => out.push(t) },
            _ => {}
        }
    }
    finish(cur.map(|c| c.0), x, to, &mut out);
    out
}

/// Scenario II (p.7-9): a close through TDST in bars 1-3 of the new Setup, held to its bar nine.
fn run_trend(x: &Ctx, sides: [&Bars; 2], look: usize, sn: u32, from: usize, to: usize) -> Vec<Trade> {
    let cnt: Vec<(Vec<u32>, Vec<Option<f64>>)> = sides.iter().map(|b| {
        let (opp, own) = (setup_count(b, look, false), setup_count(b, look, true));
        let mut r = None;
        let tdst = (0..b.n()).map(|i| {
            if opp[i] == sn { r = Some((i + 1 - sn as usize..=i).map(|j| b.th[j]).fold(f64::MIN, f64::max)); }
            r
        }).collect();
        (own, tdst)
    }).collect();
    two_sided(x, sides, from, to,
        &|s, i| {
            let (b, (n, r)) = (sides[s], &cnt[s]);
            let r = r[i]?;
            (i > 0 && i < to && (1..=3).contains(&n[i]) && b.c[i] > r && b.c[i - 1] <= r)
                .then(|| (trade(b, i, b.c[i], "close"), Some(St { e: i, a: 0., lo: 0., tg: 0. })))
        },
        &|s, _, i| {
            let (b, n) = (sides[s], &cnt[s].0);
            if n[i] == 0 { Some((b.c[i], "TD Setup broke off")) } else if n[i] == sn { Some((b.c[i], "TD Setup bar nine")) } else { None }
        })
}

/// p.94-100: fade a disqualified TD Line break, out at the close. An upside break on side `s` is faded short there.
fn run_linefade(x: &Ctx, sides: [&Bars; 2], lvl: usize, from: usize, to: usize) -> Vec<Trade> {
    let brk: Vec<Vec<Brk>> = sides.iter().map(|b| line_breaks(b, lvl).into_iter().filter(|k| !k.q).collect()).collect();
    two_sided(x, sides, from, to,
        &|s, i| {
            let b = sides[s];
            let k = brk[s].iter().find(|k| k.i == i)?;
            let mut t = close(trade(b, i, k.level, "limit"), b, i, b.c[i], "Same-day close");
            t.dir = -b.s;
            t.signal_i = i;
            Some((t, None))
        },
        &|_, _, _| None)
}

/// p.103-108: the 0.382 retracement from the last Level One TD Point low, qualified, to 0.618.
fn run_retrace(x: &Ctx, sides: [&Bars; 2], from: usize, to: usize) -> Vec<Trade> {
    // per side and bar: (level 0.382, reference low, level 0.618) when this bar is the first to exceed the level
    let sig: Vec<Vec<Option<(f64, f64, f64)>>> = sides.iter().map(|b| {
        let mut v = vec![None; b.n()];
        let mut r: Option<(f64, f64, f64)> = None;
        for i in 2..b.n() {
            let p = i - 2; // TD Point at p: confirmed by the close of p+1, usable from p+2
            if p >= 1 && b.l[p] < b.l[p - 1] && b.l[p] < b.l[p + 1] {
                r = (0..p).rev().find(|&q| b.l[q] <= b.l[p]).and_then(|q| {
                    let hi = (q + 1..p).map(|j| b.h[j]).fold(f64::MIN, f64::max);
                    let lv = b.l[p] + 0.382 * (hi - b.l[p]);
                    (b.h[p + 1] <= lv).then_some((lv, b.l[p], b.l[p] + 0.618 * (hi - b.l[p])))
                });
            }
            if let Some(k) = r {
                if b.h[i] > k.0 { v[i] = Some(k); r = None; }
                else if b.l[i] < k.1 { r = None; } // that low no longer holds
            }
        }
        v
    }).collect();
    two_sided(x, sides, from, to,
        &|s, i| {
            let b = sides[s];
            let (lv, lo, tg) = sig[s][i]?;
            let q = b.c[i - 1] < b.c[i - 2] || (b.o[i] > lv && b.h[i] > b.o[i])
                || b.c[i - 1] + (b.c[i - 1] - b.l[i - 1].min(b.c[i - 2])) < lv;
            if !q || b.o[i] >= tg { return None; }
            let t = trade(b, i, b.o[i].max(lv), if b.o[i] > lv { "open" } else { "stop" });
            if b.h[i] >= tg { return Some((close(t, b, i, tg, "0.618 target (entry bar)"), None)); }
            if b.c[i] < lo { return Some((close(t, b, i, b.c[i], "Close below the reference low (entry bar)"), None)); }
            Some((t, Some(St { e: i, a: lv, lo, tg })))
        },
        &|s, k, i| {
            let b = sides[s];
            let next = i == k.e + 1;
            if next && b.o[i] < k.a { Some((b.o[i], "Invalidated at the open (p.107)")) }
            else if b.o[i] >= k.tg { Some((b.o[i], "0.618 target (gap)")) }
            else if b.h[i] >= k.tg { Some((k.tg, "0.618 target")) }
            else if next && b.o[i] < b.c[k.e] && b.c[i] < k.a { Some((b.c[i], "Invalidated at the close (p.107)")) }
            else if next && b.h[i] < b.h[k.e] { Some((b.c[i], "No higher high (p.107)")) }
            else if b.c[i] < k.lo { Some((b.c[i], "Close below the reference low")) }
            else { None }
        })
}

/// p.146, 149: limit at the 5-bar average of lows while plotted; out at an open below it after a close below it.
fn run_tdma1(x: &Ctx, sides: [&Bars; 2], from: usize, to: usize) -> Vec<Trade> {
    let avg = |b: &Bars, i: usize| (i - 4..=i).map(|j| b.l[j]).sum::<f64>() / 5.;
    let starts = |b: &Bars, j: usize| j >= 12 && (j - 12..j).all(|k| b.l[j] > b.l[k]);
    two_sided(x, sides, from, to,
        &|s, i| {
            let b = sides[s];
            if i < 13 || !(i - 3..i).any(|j| starts(b, j)) { return None; }
            let a = avg(b, i - 1);
            if b.c[i - 1] < a && b.o[i] < a { return None; } // the printed exit (p.146) already holds at this open
            (b.l[i] <= a).then(|| (trade(b, i, b.o[i].min(a), if b.o[i] <= a { "open" } else { "limit" }), Some(St { e: i, a: 0., lo: 0., tg: 0. })))
        },
        &|s, _, i| {
            let b = sides[s];
            let a = avg(b, i - 1);
            (b.c[i - 1] < a && b.o[i] < a).then_some((b.o[i], "Close and next open beyond the average (p.146)"))
        })
}

// ---------------------------------------------------------------- dispatch

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let schema = params(id)?;
    if from > to || to >= x.c.len() || !catalogue().iter().any(|d| d.id == id && d.status == Status::Live) { return None; }
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(0., |d| d.def));
    let u = |k: &str| g(k).round().max(0.) as usize;
    if id == "tdperl_dwave" { return Some(run_dwave(x, from, to, g("counts") >= 0.5)); }
    let short = id.ends_with("_short") || id.ends_with("_down");
    let b = Bars::new(x, to, short);
    let m = Bars::new(x, to, !short);
    match id { // R4 #1333: both sides in one walk (b = long bars here, m = mirrored)
        "tdperl_trend" => return Some(run_trend(x, [&b, &m], 4, 9, from, to)),
        "tdperl_linefade" => return Some(run_linefade(x, [&b, &m], 1, from, to)),
        "tdperl_retrace" => return Some(run_retrace(x, [&b, &m], from, to)),
        "tdperl_tdma1" => return Some(run_tdma1(x, [&b, &m], from, to)),
        _ => {}
    }
    let opts = |kind| Opts { kind, setup_n: u("setup_n").max(2) as u32, look: u("look").max(1), cd_n: u("cd_n").max(8), cd_look: u("cd_look").max(1),
        term_qual: g("term_qual") >= 0.5, q85: g("q85") >= 0.5, term_open: g("term_open") >= 0.5, mult: g("mult"),
        recycle_n: u("recycle_n") as u32, recycle_other: g("recycle_other") >= 0.5, combo_eq: g("combo_eq") >= 0.5, recycle_own: g("recycle_own") >= 0.5 };
    let base = id.rsplit_once('_').map_or(id, |s| s.0);
    let kind = match base { "tdperl_seq13" | "tdperl_9139" => Some(Kind::Seq), "tdperl_agg13" => Some(Kind::Agg),
        "tdperl_combo1" => Some(Kind::Combo1), "tdperl_combo2" => Some(Kind::Combo2), _ => None };
    Some(if let Some(k) = kind {
        let o = opts(k);
        let mine = countdowns(&b, &o);
        let mut other = countdowns(&m, &o);
        if base == "tdperl_9139" { other = nine_thirteen_nine(&m, &other, &o); } // the same count on the other side (R4 #1136)
        let opp: Vec<usize> = other.iter().map(|s| s.i).collect();
        if base == "tdperl_9139" {
            run_countdown(x, &b, &nine_thirteen_nine(&b, &mine, &o), &opp, 0, u("max_bars"), from, to)
        } else {
            run_countdown(x, &b, &mine, &opp, u("entry") as u32, u("max_bars"), from, to)
        }
    } else {
        match base {
            "tdperl_setup" => run_setup(x, &b, u("look").max(1), u("setup_n") as u32, g("rr"), g("c9_lt_c8") >= 0.5, g("prox"), from, to),
            "tdperl_tdline" if id == "tdperl_tdline_short" && g("path") >= 0.5 && !["gap", "basis", "fade"].iter().any(|k| g(k) >= 0.5) => run_lines_minutes(x, &b, &m, u("level").max(1), from, to), // intraday wave 3
            "tdperl_tdline" => run_lines(x, &b, &m, u("level").max(1), g("gap") >= 0.5, g("basis") >= 0.5, g("fade") >= 0.5, from, to),
            _ if id == "tdperl_rebo" && ["base", "range", "qualifier", "fade"].iter().any(|k| g(k) >= 0.5) =>
                run_rebo_1997(x, &b, g("k"), g("base") >= 0.5, g("range").round() as u8, g("qualifier") >= 0.5, g("fade") >= 0.5, from, to),
            _ if id == "tdperl_rebo" && g("path") >= 0.5 => run_rebo_minutes(x, &b, g("k"), from, to), // K25: minute path
            _ if id == "tdperl_rebo" => run_rebo(x, &b, g("k"), from, to),
            "tdperl_diff" => run_pattern(x, &b, u("hold").max(1), from, to, &|i| {
                let down = |j: usize| b.c[j] < b.c[j - 1];
                // differences of prices: float noise must not turn a tie into "larger"
                let gt = |x: f64, y: f64| crate::connors::dm_gt(x, y, b.c[i]);
                let hit = match u("pattern") {
                    1 => down(i) && b.c[i - 1] > b.c[i - 2],
                    2 => down(i) && b.c[i - 1] > b.c[i - 2] && down(i - 2) && down(i - 3),
                    _ if g("rule") >= 0.5 => {
                        // 1997: close - low (mirrored: high - close) against the day before
                        let d = |j: usize| b.c[j] - b.l[j];
                        if g("side") >= 0.5 { b.c[i] > b.c[i - 1] && b.c[i - 1] > b.c[i - 2] && gt(b.th[i - 1] - b.c[i - 1], b.th[i] - b.c[i]) }
                        else { down(i) && down(i - 1) && gt(d(i), d(i - 1)) }
                    }
                    _ => {
                        let (bp, sp) = (|j: usize| b.c[j] - b.tl[j], |j: usize| b.th[j] - b.c[j]);
                        down(i) && down(i - 1) && gt(bp(i), bp(i - 1)) && gt(sp(i - 1), sp(i))
                    }
                };
                hit.then_some((b.c[i], "close"))
            }),
            "tdperl_clop" => run_pattern(x, &b, 0, from, to, &|i| {
                let lv = b.o[i - 1].max(b.c[i - 1]);
                (b.o[i] < b.c[i - 1] && b.o[i] < b.o[i - 1] && b.h[i] > lv).then_some((lv, "stop"))
            }),
            "tdperl_clopwin" => {
                let inside = |i: usize| {
                    let (po, pc) = (b.o[i - 1], b.c[i - 1]);
                    b.o[i].max(b.c[i]) <= po.max(pc) && b.o[i].min(b.c[i]) >= po.min(pc) && if g("test") >= 0.5 { pc > po } else { b.c[i] > pc }
                };
                if g("confirm") >= 0.5 {
                    run_pattern(x, &b, 0, from, to, &|i| (inside(i - 1) && b.h[i] > b.h[i - 1]).then_some((b.o[i].max(b.h[i - 1]), "stop")))
                } else {
                    run_pattern(x, &b, 1, from, to, &|i| inside(i).then_some((b.c[i], "close")))
                }
            },
            _ => return None,
        }
    })
}

// ---------------------------------------------------------------- D-Wave (p.107-121)

/// Per bar, the (target, stop) of a wave break on closes `c` (negated closes give the down sequence).
fn dwave(c: &[f64]) -> Vec<Option<(f64, f64)>> { dwave_hl(c, c, false) }

/// `old` = DeMark 1997 (pdf 166): day counts 21/8/5/13/8/21/13 on highs and lows, wave 5 projected with wave 1.
fn dwave_hl(h: &[f64], l: &[f64], old: bool) -> Vec<Option<(f64, f64)>> {
    let [k1, k2, k3, k4, k5] = if old { [8, 5, 13, 8, 21] } else { [13, 8, 21, 13, 34] };
    let gt = |a: f64, b: f64| crate::connors::dm_gt(a, b, a.abs().max(b.abs()));
    let hi = |i: usize, n: usize| i + 1 >= n && h[i + 1 - n..i].iter().all(|&v| gt(h[i], v));
    let lo = |i: usize, n: usize| i + 1 >= n && l[i + 1 - n..i].iter().all(|&v| gt(v, l[i]));
    // waves: 0 = origin found, 1..5, then A, B, C
    const A: u8 = 6;
    const B: u8 = 7;
    const C: u8 = 8;
    let mut out = vec![None; h.len()];
    let mut w: Option<u8> = None;
    let (mut o, mut oi) = (0.0, 0);
    let (mut p1, mut l2, mut p3, mut l4, mut p5, mut la) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    let (mut done1, mut done3) = (false, false);
    for i in 0..h.len() {
        let (v, u) = (h[i], l[i]);
        if w.is_some_and(|w| w != 0) && gt(o, u) { w = None; } // below the origin: start again
        // the wave 1 break, shared by waves 2 and 3
        if matches!(w, Some(2) | Some(3)) {
            if w == Some(2) { l2 = f64::min(l2, u); } else { p3 = f64::max(p3, v); }
            if gt(v, p1) && !done1 { out[i] = Some((o + 1.618 * (p1 - o), l2)); done1 = true; }
        }
        match w {
            None => {}
            Some(0) => {
                if !gt(u, o) { o = u; oi = i; }
                else if hi(i, k1) { w = Some(1); p1 = h[oi..=i].iter().copied().fold(f64::MIN, f64::max); }
            }
            Some(1) => {
                p1 = f64::max(p1, v);
                if lo(i, k2) { w = Some(2); l2 = u; done1 = false; }
            }
            Some(2) => { if hi(i, k3) { w = Some(3); p3 = v; done3 = false; } }
            Some(3) => { if lo(i, k4) && gt(p3, p1) { w = Some(4); l4 = u; } }
            Some(4) => {
                if gt(l2, u) { w = Some(2); l2 = u; } // rule 6: wave 2 moves here
                else {
                    l4 = f64::min(l4, u);
                    if hi(i, k5) {
                        w = Some(5); p5 = v;
                        if gt(v, p3) && !done3 { out[i] = Some((l2 + 1.618 * if old { p1 - o } else { p3 - l2 }, l4)); done3 = true; }
                    }
                }
            }
            Some(5) => {
                p5 = f64::max(p5, v);
                if gt(v, p3) && !done3 { out[i] = Some((l2 + 1.618 * if old { p1 - o } else { p3 - l2 }, l4)); done3 = true; }
                if lo(i, 13) && gt(p5, p3) { w = Some(A); la = u; }
            }
            Some(A) => {
                if gt(v, p5) { w = Some(5); p5 = v; }
                else { la = f64::min(la, u); if hi(i, 8) { w = Some(B); } }
            }
            Some(B) => {
                if gt(v, p5) { w = Some(5); p5 = v; }
                else if lo(i, 21) { w = if gt(la, u) { None } else { Some(C) }; }
            }
            _ => {
                if gt(la, u) { w = None; }
                else if gt(v, p5) { w = Some(5); p5 = v; }
            }
        }
        if w.is_none() && lo(i, 21) { w = Some(0); o = u; oi = i; }
    }
    out
}

/// One position, long or short; signals, targets and stops are read on the close and filled at the next open.
fn run_dwave(x: &Ctx, from: usize, to: usize, old: bool) -> Vec<Trade> {
    let c: Vec<f64> = x.c[..=to].to_vec();
    let neg = |v: &[f64]| v.iter().map(|a| -a).collect::<Vec<_>>();
    let (up, down) = if old { (dwave_hl(&x.h[..=to], &x.l[..=to], true), dwave_hl(&neg(&x.l[..=to]), &neg(&x.h[..=to]), true)) } else { (dwave(&c), dwave(&neg(&c))) };
    let mut out = vec![];
    let mut pos: Option<(Trade, f64, f64)> = None; // trade, target and stop in its own direction's sign
    let mut pend: Option<(f64, f64, f64)> = None;
    let mut leave = false;
    for i in from..=to {
        let o = x.o[i];
        if leave { if let Some((mut t, _, _)) = pos.take() { t.exit_i = i; t.exit_px = o; t.signal_i = i - 1; t.reason = "target or stop on the close".into(); out.push(t); } }
        leave = false;
        if let Some((d, target, stop)) = pend.take() {
            if pos.is_none() && d * o > stop && d * o < target {
                pos = Some((Trade { dir: d, legs: vec![Leg { i, px: o, w: 1. }], exit_i: i, exit_px: o, reason: String::new(),
                    entry_kind: "open", signal_i: i, open: false, exits: vec![] }, target, stop));
            }
        }
        if let Some((t, target, stop)) = &pos { leave = t.dir * x.c[i] >= *target || t.dir * x.c[i] < *stop; }
        if pos.is_none() || leave {
            for (d, sig) in [(1., up[i]), (-1., down[i])] {
                if let Some((target, stop)) = sig {
                    if pos.as_ref().is_some_and(|p| p.0.dir == d) { continue; }
                    pend = Some((d, target, stop)); break;
                }
            }
        }
    }
    finish(pos.map(|p| p.0), x, to, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(c: &[f64]) -> Vec<Row> {
        c.iter().enumerate().map(|(i, &v)| Row { ticker: "T".into(), date: format!("{:04}-01-01", 1900 + i), open: v, high: v + 1., low: v - 1., close: v, volume: None }).collect()
    }
    #[test]
    fn dwave_break_of_wave_one() {
        // low, rally (wave 1), pullback (wave 2), breakout: one signal, stop at the wave 2 close 89
        let mut c: Vec<f64> = (0..30).map(|i| 100. - i as f64).collect();
        c.extend((1..16).map(|i| 71. + 2. * i as f64));
        c.extend((1..7).map(|i| 101. - 2. * i as f64));
        c.extend((1..12).map(|i| 89. + 3. * i as f64));
        let s: Vec<_> = dwave(&c).into_iter().flatten().collect();
        assert_eq!(s.len(), 1);
        assert!((s[0].0 - (71. + 1.618 * 30.)).abs() < 1e-9 && s[0].1 == 89.);
    }
    #[test]
    fn setup_needs_a_price_flip_and_counts_nine() {
        // rising 6 bars, then 10 falling closes: flip on the first fall, setup 9 on the ninth
        let mut c: Vec<f64> = (0..6).map(|i| 100. + i as f64).collect();
        c.extend((1..=12).map(|i| 105. - 2. * i as f64));
        let r = rows(&c);
        let x = Ctx::new(&r, &r, &[]);
        let b = Bars::new(&x, r.len() - 1, false);
        let v = setup_count(&b, 4, false);
        assert_eq!(v[6], 0); // 103 is not below 102 (close four bars earlier)
        assert_eq!(v[7], 1);
        assert_eq!(v[15], 9);
        assert_eq!(v[16], 10);
        // equal close 4 bars earlier is not a flip prerequisite
        let mut c2 = vec![100., 100., 100., 100., 100., 100.];
        c2.extend((1..=10).map(|i| 100. - i as f64));
        let r2 = rows(&c2);
        let x2 = Ctx::new(&r2, &r2, &[]);
        assert!(setup_count(&Bars::new(&x2, r2.len() - 1, false), 4, false).iter().all(|&k| k == 0));
    }
    #[test]
    fn countdown_thirteen_and_risk_level_by_hand() {
        // 6 up bars, then a steady decline of 2/bar: flip at bar 7, setup 9 at bar 15; every bar close <= low two bars earlier
        // (c - (c_2 - 1) = -4 + 1 < 0), bar 13 = 12 bars after bar 15 (countdown starts on setup bar nine).
        let mut c: Vec<f64> = (0..6).map(|i| 100. + i as f64).collect();
        c.extend((1..=40).map(|i| 105. - 2. * i as f64));
        let r = rows(&c);
        let x = Ctx::new(&r, &r, &[]);
        let b = Bars::new(&x, r.len() - 1, false);
        let o = Opts { kind: Kind::Seq, setup_n: 9, look: 4, cd_n: 13, cd_look: 2, term_qual: true, q85: false, term_open: false, mult: 1.618, recycle_n: 18, recycle_other: false, combo_eq: false, recycle_own: false };
        let s = countdowns(&b, &o);
        // the setup reaches 18 at bar 23 but it is the countdown's own setup, so no recycle
        assert_eq!(s[0].first, 15);
        assert_eq!(s[0].i, 27);
        // lowest true low = low of bar 27 = c27-1; true range = c26 - (c27 - 1) = 3
        assert!((s[0].risk - (c[27] - 1. - 3.)).abs() < 1e-9);
    }
}

// Instrument admission: Jason Perl 2026-10-26 (lane B) block, moved from instrument_policy.rs on 31 Oct 2026 (lane ST).
// Admission only for the module REVIEWED lists (authors/perl/admission/SOURCE-CONTRACT.md); kept in one block to merge.
// Runs on actual indices, ETFs and stocks, US and India (index_etf_or_stock, nifty50 basket, declared application).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book=="tdperl" && crate::books::tdperl::reviewed(def.id),
    label: "Perl prints no test of these rules; runs on indices, ETFs and single stocks (US and India) are a declared application, one unit per trade.",
    basis: "Jason Perl, DeMark Indicators (Bloomberg Press 2008), Ch 4",
};

#[cfg(test)]
mod r4_1333_tests {
    use super::*;
    /// The average of lows starts on a low above twelve earlier ones; the next dip fills at the average known the day before.
    #[test]
    fn tdma1_fills_at_prior_average() {
        let mut v = vec![(11., 13., 10., 11.); 12];
        v.extend([(12., 14., 11., 12.), (12., 13., 9., 12.)]);
        let r: Vec<crate::Row> = v.iter().enumerate().map(|(i, &(o, h, l, c))| crate::Row { ticker: "T".into(), date: format!("2001-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: None }).collect();
        let t = run("tdperl_tdma1", &Ctx::new(&r, &r, &[]), 0, 13, &Params::new()).unwrap();
        assert_eq!((t.len(), t[0].legs[0].i, t[0].dir), (1, 13, 1.));
        assert!((t[0].legs[0].px - 10.2).abs() < 1e-9);
    }
}
