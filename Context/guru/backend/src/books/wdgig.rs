//! William Dunnigan, "Gains in Grains" (1952, revised June 1954), as Part IV of "New Blueprints for Gains in
//! Stocks and Grains" (Traders' Masterclass reprint pp.95-198); original research-report scan also on file.
//! Refs/oracle: library/wdgig/.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "wdgig";
/// Admitted ids (authors/dunnigan/admission/SOURCE-CONTRACT.md).
pub const REVIEWED: &[&str] = &["wdgig_swing25"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const SWING_NOTE: &str = "1940-42 wheat research method (\"fitted ... to the 1930-1941 period\", p.112). Wheat futures rule run on the index (instrument swap; all its numbers are percentages). Swings from daily highs and lows: a Bottom is set when, at least 3 trading days after the lowest low since the last Top, the day's high is 2 1/2% or more above that low (or 6% or more in fewer days); Tops mirror. Signals use swings set by the previous day's close: buy stop 1% above the last Top, sell stop 1% below the last Bottom (\"open stop orders\", p.117-118), fill at the level or at the open if it gaps through; stop-and-reverse with no other exit, as in the book's own March 1954 Wheat test (\"buying on a Buy Signal and this was held, come what may, until a Sell Signal\", p.114). Book silent (assumptions): the 3 days are counted as trading days between the Bottom day and the confirming day; equal lows/highs keep the earliest; if both stops are hit on one day while flat, the one nearer the open is taken. Book result (March 1954 Wheat, 2 gains, 0 losses, 50 3/4c gross, 49 3/4c net per bushel) is not compared: Norgate wheat starts in 1978, after the printed test.";

// lane PH (14 Nov 2026, D1 RULE UNCHECKED row wdgig_other; R4 #293 (4), #297, #240): Norgate wheat (&ZW, cents per bushel, 1978-2020) now holds the grain data
const PCT3_NOTE: &str = "[Adapted: 2 unstated details, R4 #297; R4 #293 (1), (4)] Runs only on the Norgate wheat continuous contract (back-adjusted daily bars, cents per bushel; the book's test is March 1954 wheat). Swings from daily highs and lows: a Bottom is set when the high has risen 3% or more above the lowest low since the last Top, a Top when the low has fallen 3% or more below the highest high since the last Bottom (equal extremes keep the earliest day); the 3% is of the contract's price at that extreme (the back-adjusted low or high plus that day's roll offset, R4 #293 (2): Norgate's back-adjusted wheat sits far above the traded price, e.g. about 2,260c against 418c in March 1980). Buy stop 1 1/4c above the last Top, sell stop 1 1/4c below the last Bottom (swings set by the previous day's close), filled at the level or at the open if it gaps through; stop-and-reverse only, as in the book's record. Unstated - vault readings: (1) 'movements within a single day were ignored' = a swing's Top and Bottom must fall on different days (after a Top or Bottom is set, the next one is looked for from the following day; review REV-PH B1); (2) if both stops are hit on one day while flat, the one nearer the open is taken. The book's 'lines' and its Operating Plan are not described ('need not be discussed here', p.111), so they are not modelled. Order check (R4 #240): 3.3% of the 1978-2020 trades (19 of 574) meet a day on which both stops lie inside the range (each such day counted once, for the trade open after it). The March 1954 wheat record (a figure) cannot be re-run: no 1950s wheat data. Norgate continuous futures, ends 2020-09-11; roll method not stated by the vendor.";
const BREAKAWAY_240: &str = "Lane PH (14 Nov 2026, R4 #293 (4), #240): Norgate wheat (&ZW, cents, 1978-2020) now holds the data and the rule is complete as stop-and-reverse (the book's own March 1954 test), but with 5c swings and today's wheat ranges 8.1% of the 1978-2020 trades (91 of 1,121; each day counted once, for the trade open after it; swings as wdgig_pct3: Top and Bottom on different days) meet a day on which both the buy and the sell stop lie inside the daily range, which daily bars cannot order, and no wheat minute bars exist (limit 5%). Held";
const S238_240: &str = "Lane PH (14 Nov 2026, R4 #293 (4), #240): Norgate wheat (&ZW, cents, 1978-2020; always above $1.10, so the 1 1/8c penetration applies) now holds the data and the rule is complete as stop-and-reverse (the book's own March 1954 test), but with 2 3/8c swings 7.2% of the 1978-2020 trades (85 of 1,179; counted as for the Breakaway card) meet a day on which both stops lie inside the daily range, which daily bars cannot order, and no wheat minute bars exist (limit 5%). Held";
const DOUBLE_NOTE: &str = "UNVERIFIED (R4 #1219). [3 unstated choices] (1) the exit is the opposite signal (the Operating Plan used for the printed 92 % is not stated for this rule); (2) 2c and 1% are read on the unadjusted contract prices; (3) a day reaching both levels takes the one nearer the open. The printed record (1921-1941) is before our data; at today's prices 2c is a much tighter test than in 1941.";
const THRUST_NOTE: &str = "UNVERIFIED (R4 #749.1, #764). William Dunnigan, Gains in Grains, Supplement #2: Reversal Signals only (Repeat Signals ignored), limit loss by price level, else closed at the opposite Signal - the test the book tabulates (p.58). Printed: May 1952 wheat (worst year) gains 28 3/4c against losses 10 3/8c, July 1949 gains 59 1/8c against 4 1/2c, and four July 1953 wheat trades without a loss (the last one estimated); that data is not held (Norgate grains start 1978), so no figure is reproduced. One contract is traded, so signals and fills are read on the back-adjusted series; the unadjusted price only picks the limit-loss band. Option exit = 1 is Plan #3 (p.88): take a 2 1/2c profit, limit the loss to 5c; a day that reaches both counts as the loss, and after either exit the card waits for the opposite Signal. p.57 note 5 (a Thrust up and a Thrust down on one day: the position before them is resumed): a daily bar does not show their order, so by default the worse one is booked - reversed at one Thrust and taken back at the other, both trades charged, also when the position meets its limit loss first (R4 #766.1; such days with a position: wheat 69, corn 75, oats 87, soybeans 74); option 1 keeps the position (uses the whole day's bar, not tradable). New Blueprints pp.134-137 later revises the 1/2c of Rule 1 to 1c; this card keeps the 1/2c of Supplement #2, the version the book tabulates. Not printed, chosen here: (1) the second narrow range is higher (lower) when both high and low are; (2) on the entry day the limit loss counts only if the close is beyond it; (3) Pattern days count from the low (high) day of the swing, as the illustrations show. Norgate &ZW open prices 1998-2005 often repeat the previous close.";
const COTTON_NOTE: &str = "UNVERIFIED, no result printed (R4 #614, #764). William Dunnigan, New Blueprints, The Thrust Method in Cotton p.174-175: the Reversal Signals of wdgig_thrust with cotton's numbers (a point = 0.01c: Test of Bottom/Top within 10 points; Thrust = the Pattern day's range, at least 15 and at most 25 points; Rule 1: the current low not more than 10 points below the last Bottom, the current high not more than 10 points above the last Top) and the Confirmed Signal plan (limit loss 50 points; break even after 35 points of paper profit; 25 points locked after 75; 50 after 100; take 200), else closed at the opposite Signal; no commission. Repeat Signals (their own plan) are not run. Same family as the grain card. 'Confirmed Signal' is read as the Reversal Signal. Daily bars: the stop and the opposite Signal are taken before the profit target; p.57 note 5 (Thrusts both ways on one day) books the worse order, option 1 keeps the position (uses the whole day's bar, not tradable; 6 such days with a position). Not printed, chosen here: (1) the second narrow range is higher (lower) when both high and low are; (2) on the entry day the stop counts only if the close is beyond it; (3) Pattern days count from the low (high) day of the swing; (4) paper profit is measured on the day's high (low) and the raised stop works from the next day. Signals and fills on the back-adjusted series; Norgate &CT from 1978.";

/// The numbers that differ between the grain and the cotton versions. `stop` None = the p.52 price bands; `ladder` =
/// (paper profit reached, stop moved to entry + this); grain values in cents per bushel, cotton in cents per lb.
struct Plan { tob: f64, under: f64, thrust: (f64, f64), stop: Option<f64>, ladder: &'static [(f64, f64)], target: f64, both_loses: bool }
const GRAIN: Plan = Plan { tob: 1.0, under: 0.5, thrust: (0.5, 1.5), stop: None, ladder: &[], target: f64::INFINITY, both_loses: false };
/// Plan #3 on Thrust Method entries (D037882 p.88): take 2 1/2c gross profit, limit the loss to 5c (R4 #1218).
const PLAN3: Plan = Plan { stop: Some(5.0), target: 2.5, both_loses: true, ..GRAIN };
const COTTON: Plan = Plan { tob: 0.1, under: 0.1, thrust: (0.15, 0.25), stop: Some(0.5), ladder: &[(0.35, 0.0), (0.75, 0.25), (1.0, 0.5)], target: 2.0, both_loses: false };
/// Cotton trades in 0.01c, which binary floats do not hold exactly: every computed level is rounded before it is compared.
fn r6(v: f64) -> f64 { (v * 1e6).round() / 1e6 }
const DB_RISE_NOTE: &str = "[2 unstated choices, R4 #1207] (1) 'rise 3 or more days' = the signal bar is at least p.days = 3 trading days after the Low (a 6 % move in fewer days makes the swing; the order then waits for day 3); (2) the double-bottom rule is closed only by its opposite signal: no exit of its own is printed. Signals are read on the unadjusted contract prices; fills and profit are those of the contract held. On 82 daily bars of 1978-2020 one bar both made a new low (or high) and reached the level: it is read as the turn from the old one. The book prints no result for this rule.";
const PLAN9_NOTE: &str = "UNVERIFIED, no result printed (R4 #1219). One fund is shown at a time (option), since the engine holds one position: both funds are followed, Fund S depends on Fund L. Signals and fills as wdgig_thrust. Counted choices (4, R4 #1245): the three of the Thrust code (the second narrow range needs both high and low; the entry-day limit loss counts only on the close; Pattern days count from the swing's low or high day) and (4) a new trend clears each fund's last result. Conventions, not counted: a Repeat Signal is taken at the close (the book: 'at the closing price of the Pattern day, or at the opening the following morning if more convenient', p.167); a raised stop works from the next day, because a daily bar does not show the order (the book: 'If and when we get a 3 cents paper profit, we change our stop', p.166). Norgate continuous grain contracts.";
const SR_NOTE: &str = "UNVERIFIED (R4 #1219); the book's May wheat and corn records need dated options not held. One fund is shown at a time (option): all three are followed, since M and S depend on the others. Counted choices (4, R4 #1245): the three of the Thrust code (the second narrow range needs both high and low; the entry-day limit loss counts only on the close; Pattern days count from the swing's low or high day) and (4) on a day with Thrusts both ways only Fund L is taken back. Conventions, not counted: table figures are exact shares of the rounded square root (the book: 'Square root figures are approximate', p.168), prices above $4.40 by the law the book prints (columns headed '30% of', '25% of' the 'Square Root of Col. 1', p.168-170); a Repeat Signal is taken at the close or on the half-range Thrust ('at the closing price of the Pattern day, or at the opening the following morning if more convenient', p.167); a raised stop works from the next day, because a daily bar does not show the order ('we change our stop', p.166). A Reversal Signal ends the re-entry rules of the old trend ('If closed out of a position in any manner and no Reversal Signal is given', p.169). No entry rule for the delivery month (continuous series). Norgate continuous grain contracts.";
const PLAN8_GAP: &str = "The signals are the Delayed / Early signals (D037881 pdf p.16-19), but \"2% net profit\" depends on 1941 grain commissions, and what happens after a profit/loss exit (re-entry) is not given (p.161).";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, group, dir, status, rules, notes| StrategyDef {
        id, name, group, session: 0, dir, status, needs_volume: false, needs_vix: false,
        needs_series: &[], book: BOOK, rules, notes, claim: None,
    };
    use Status::*;
    vec![
        d("wdgig_swing25", "2 1/2%-3-day swings, 1% penetration (1940-42)", "Evolution of a trading barometer", "Long/Short", Live, &[
            "F|\"the swings which gave the best signals during the years 1930-1941 were those which measured at least 2 1/2% provided they occupied at least three trading days. (Swings of 6% or more which occurred in less than three days were also considered meaningful ...)\" p.113-114",
            "F|\"it was required that the time elapsed between the Bottom and the Top was at least three trading days, and that during this time the market rose at least 2 1/2%. Hence, movements of one or two days were ignored (unless the move was 6% or more)\" p.114",
            "E|Fig 4.3: \"BUY if rise goes 1% above this Top\"; \"SELL if decline goes 1% below this Bottom\" p.114",
            "X|\"buying on a Buy Signal and this was held, come what may, until a Sell Signal was later given, at which time he went short and held on until a new Buy Signal\" p.114-115",
        ], SWING_NOTE),
        d("wdgig_breakaway", "Breakaway Method (5c swings, 1c penetration, 1934)", "Evolution of a trading barometer", "Long/Short", NotTestable(BREAKAWAY_240), &[
            "E|\"plotted swings of 5c or more in prices and then proceeded to buy and sell in 1c penetrations of the Tops and Bottoms of those swings\" p.107",
            "X|Operating Plans #3 (2 1/2c profit / 5c loss), #4 (5c / 4 1/2c), #5 (trail 6c) p.157-158",
        ], BREAKAWAY_240),
        d("wdgig_238", "2 3/8c Swing Method (1939)", "Evolution of a trading barometer", "Long/Short", NotTestable(S238_240), &[
            "E|Swings of 2 3/8c (2c below 50c wheat); buy 1 1/8c above the last Top, sell 1 1/8c below the last Bottom (above $1.10) p.108-110",
            "X|Plan #6 ride/quick-profit schedule in cents p.158-159",
        ], S238_240),
        d("wdgig_pct3", "Percentage Wheat Method (3% swings, 1940)", "Evolution of a trading barometer", "Long/Short", Live, &[
            "F|\"'Swing Charts' were set up in the same manner as just observed for the 2 3/8c and 5c movements, only this time a movement had to progress 3% or more before it was considered to be an Upswing or a Downswing\"; \"Daily high and low prices were used in setting up the swings ... Movements within a single day were ignored\" p.108-111",
            "E|\"a Buy Signal was given when the last Top of one of these 3%-or-more swings was penetrated upward by 1 1/4c and a Sell Signal was given when the last Bottom was broken downward by 1 1/4c\" p.111",
            "X|\"The record of this method, using it without any Operating Plan other than to buy and sell only on Reversal Signals\" (March 1954 wheat) p.111: stop-and-reverse",
        ], PCT3_NOTE),
        d("wdgig_double", "Double Top/Bottom by-products (2c)", "Evolution of a trading barometer", "Long/Short", Live, &[
            "F|\"a Double Bottom pattern was present if the last Bottom was 2c or less, either above or below, the preceding Bottom\" p.115",
            "E|\"wait until a Double Top is set up, and then we buy 1% above the highest of these two Tops\"; sell 1% below the lower of two such Bottoms (swings of 2 1/2% and three days) p.116",
            "X|The opposite signal closes and reverses, as the author's test of the same swings holds until the next signal (p.114). No stop",
        ], DOUBLE_NOTE),
        d("wdgig_db_rise", "Buying on rise from Double Bottom (2%, 3 days, 2 1/2%)", "Evolution of a trading barometer", "Long/Short", Live, &[
            "F|A swing is a move of at least 2.5 % that takes at least three trading days, or 6 % in fewer (Dunnigan, New Blueprints for Gains in Stocks and Grains, pp.112-113)",
            "E|\"A possible Double Bottom exists today if the Low Price in the current Downswing is within 2% (above or below) either or both of the two preceding Bottoms. In such case, BUY if prices rise 3 or more days and 2 1/2% or more above the Low Price.\" p.119",
            "E|Sell short on a 3-day, 2 1/2% decline from a High within 2% of either of the two preceding Tops p.119",
            "F|Second source: Kaufman, Trading Systems and Methods 5th ed. p.152 (pdf p.172): a 2 1/2% penetration with a 3-day swing; buy when wheat came within 2% of the lows, then rose at least 2 1/2% over at least three days",
            "X|The opposite signal closes and reverses, as the author's test of the same swings holds until the next signal (p.114). No stop",
        ], DB_RISE_NOTE),
        d("wdgig_plan8", "Plan #8: take 2% net profit, limit loss to 2 1/2%", "Growth of operating plans", "Long/Short", NotTestable(PLAN8_GAP), &[
            "X|\"take a 2% net profit or a 2-1/2% loss (plus commission) whichever came first\" p.161",
        ], PLAN8_GAP),
        d("wdgig_thrust", "The Thrust Method (Reversal Signals only)", "The thrust method", "Long/Short", Live, &[
            "F|\"We take a long position on the presence of Buy Patterns followed by a Thrust above those Buy Patterns. And, we take a short position on the presence of Sell Patterns followed by a Thrust below those Sell Patterns.\" Supplement #2 p.44",
            "F|Upswing: a day's high and low rise above the high and low of the lowest day of the Downswing; Patterns: Test of Bottom/Top (within 1c of either of the two preceding), closing-price reversal, narrow range (half or less of the largest), inside range, penetration of the last Top/Bottom p.45-47, p.53",
            "E|Rule 1: TOB or CPR at the last Bottom and today; Rule 2: two Pattern days; Rule 3: penetration of the last Top. Thrust = the Pattern day's range, at least 1/2c and at most 1 1/2c p.48-51, p.54",
            "X|\"I have merely limited losses to the amounts stated below, and then if the trade was not closed out for the limit loss, I simply closed it out when a Reversal Signal came\": 3c under $1, 4c to $1.99 7/8, 5c to $2.75, 5 1/2c above p.52",
        ], THRUST_NOTE),
        d("wdgig_plan9", "Plan #9: two funds (L and S) with the Thrust Method", "Growth of operating plans", "Long/Short", Live, &[
            "E|Fund L on a Reversal Signal: limit loss 5c, break even after 4c, take 10c or close on the Reversal Signal ($2.00-2.75; other prices by the table) p.161-162",
            "E|Fund S on a Repeat Signal when Fund L shows 2c paper profit: limit loss 5c, break even after 4c, take 5c or close on the Reversal Signal; after a loss a full Thrust is required p.161-162",
            "F|Repeat Signals: CPR, or an IR the day after a TOB, bought at the close; TOB, NR or IR alone followed by a half-range Thrust; one per swing; none on penetrations (pdf p.82-84)", "X|Limit loss 5c, break even after 4c, then take 10c (Fund L) or 5c (Fund S), or close on the Reversal Signal p.161-162",
        ], PLAN9_NOTE),
        d("wdgig_sr", "Operating Plan S/R (three funds, square-root tables)", "Operating plan S/R", "Long/Short", Live, &[
            "E|Fund L one lot on a Reversal Signal; Fund M on a Repeat Signal; Fund S on a further one while L and M show paper profit p.166-170",
            "X|Tables 4.3 / 4.4 by grain price: limit loss 30 % of the square root of the price in cents, break even after 25 %; L then protects half the paper gain at 50 to 250 %; M takes 50 %, S takes 30 % p.168-170",
            "F|\"Always employ Fund L first, then M, and finally S\"; one Repeat Signal per swing p.170",
        ], SR_NOTE),
        d("wdgig_cotton", "The Thrust Method in Cotton", "Odds and ends", "Long/Short", Live, &[
            "F|Signal patterns \"are the same as explained in Chapter 3. Two Pattern Days are required for Reversals (except for Rule 3)\"; TOB and TOT \"Within 10 points of either of last two Bottoms (Tops)\" p.175",
            "E|TOB/TOT within 10 points; Reversal signal: \"Use today's Range with a maximum of 25 points and a minimum of 15 points\" p.175",
            "X|Limit loss 50 points; break even after 35; protect 25 after 75; 50 after 100; take 200 (Confirmed Signal) p.175",
        ], COTTON_NOTE),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        "wdgig_swing25" => Some(("wdgig_swing", "Dunnigan swing-penetration methods", "2 1/2%-3-day swings (book)")),
        "wdgig_db_rise" => Some(("wdgig_swing", "Dunnigan swing-penetration methods", "Rise from a double bottom (wheat futures)")),
        "wdgig_pct3" => Some(("wdgig_swing", "Dunnigan swing-penetration methods", "3% swings, 1 1/4c (wheat futures)")),
        _ if id.starts_with("wdgig_") && catalogue().iter().any(|s| s.id == id) => Some(("wdgig_other", "Dunnigan Gains in Grains · grain methods", "Not runnable here")),
        _ => None,
    }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        "wdgig_swing25" => Some(vec![
            p("swing", "Swing size %", 2.5, 1., 6., 0.5),
            p("days", "Minimum trading days between Bottom and Top", 3., 1., 6., 1.),
            p("fast", "Swing % that counts in fewer days (0 = off)", 6., 0., 10., 1.),
            p("pen", "Penetration % beyond the last Top/Bottom", 1., 0., 3., 0.25),
        ]),
        "wdgig_thrust" | "wdgig_cotton" => {
            let mut v = vec![p("kept", "Thrusts both ways on one day (p.57 note 5): 0 = worse order (reversed and taken back, default), 1 = position simply kept (uses the whole day's bar, not tradable)", 0., 0., 1., 1.)];
            if id == "wdgig_thrust" {
                v.push(p("exit", "Exit: 0 = limit loss by price (p.52), 1 = Plan #3: take 2 1/2c, limit loss 5c (p.88)", 0., 0., 1., 1.));
                v.push(p("repeat", "Repeat Signals (pdf p.82-84): 0 = ignored (card), 1 = back in on the first one of a swing after a stop or profit", 0., 0., 1., 1.));
            }
            Some(v)
        }
        "wdgig_plan9" => Some(vec![p("fund", "Fund shown: 0 = L (Reversal Signals), 1 = S (Repeat Signals)", 0., 0., 1., 1.)]),
        "wdgig_sr" => Some(vec![p("fund", "Fund shown: 0 = L, 1 = M, 2 = S, 3 = Fund S alone (p.172)", 0., 0., 3., 1.)]),
        "wdgig_double" => Some(vec![p("near", "Two Tops or Bottoms count as double within (cents)", 2., 0., 10., 0.25), p("pen", "Penetration % beyond them", 1., 0., 3., 0.25)]),
        "wdgig_db_rise" => Some(vec![p("swing", "Minimum swing and rise from the low (%)", 2.5, 0.5, 10., 0.5), p("near", "Double bottom or top: within (%)", 2., 0., 10., 0.5), p("days", "Fewest trading days from the low or high", 3., 1., 10., 1.)]),
        "wdgig_pct3" => Some(vec![p("swing", "Swing size %", 3., 1., 6., 0.5), p("pen", "Penetration beyond the last Top/Bottom (cents)", 1.25, 0., 5., 0.125)]),
        _ => None,
    }
}

/// Lane PH: the Percentage Wheat Method on Norgate wheat (cents). Swings as `swings` (1-day minimum, no fast rule), but the 3% is of
/// the CONTRACT's price at the extreme (back-adjusted level + that day's roll offset RAW.Close - close, R4 #293 (2)): Norgate's
/// back-adjusted wheat sits far above the traded price (about 1,900c vs 400c in 1980). The penetration is in cents.
/// The next leg's extreme is searched from the day AFTER the confirmed extreme, so a Top and a Bottom never fall on one day
/// ("Movements within a single day were ignored", p.107; review REV-PH B1).
fn pct3_swings(x: &Ctx, to: usize, sw: f64) -> Vec<(f64, f64)> {
    let (h, l) = (&x.h, &x.l);
    let raw = crate::futures::raw_close(x);
    let off = |i: usize| raw.and_then(|r| r.get(i)).map_or(0., |r| r - x.c[i]);
    let ok_up = |b: usize, k: usize| k > b && h[k] - l[b] >= sw * (l[b] + off(b));
    let ok_dn = |t: usize, k: usize| k > t && h[t] - l[k] >= sw * (h[t] + off(t));
    let mut lv = Vec::with_capacity(to + 1);
    let (mut top, mut bot, mut leg, mut ext, mut lo0, mut hi0) = (f64::NAN, f64::NAN, 0i8, 0usize, 0usize, 0usize);
    let lowest = |a: usize, k: usize| (a..=k).fold(a, |m, j| if l[j] < l[m] { j } else { m });
    let highest = |a: usize, k: usize| (a..=k).fold(a, |m, j| if h[j] > h[m] { j } else { m });
    for k in 0..=to {
        match leg {
            1 => { if h[k] > h[ext] { ext = k; } if ok_dn(ext, k) { top = h[ext]; leg = -1; ext = lowest(ext + 1, k); } }
            -1 => { if l[k] < l[ext] { ext = k; } if ok_up(ext, k) { bot = l[ext]; leg = 1; ext = highest(ext + 1, k); } }
            _ => {
                if l[k] < l[lo0] { lo0 = k; }
                if h[k] > h[hi0] { hi0 = k; }
                if ok_up(lo0, k) && (lo0 > hi0 || !ok_dn(hi0, k)) { bot = l[lo0]; leg = 1; ext = highest(lo0 + 1, k); }
                else if ok_dn(hi0, k) { top = h[hi0]; leg = -1; ext = lowest(hi0 + 1, k); }
            }
        }
        lv.push((top, bot));
    }
    lv
}

fn run_pct3(x: &Ctx, from: usize, to: usize, sw: f64, pen: f64) -> Vec<Trade> {
    let lv = pct3_swings(x, to, sw);
    let (mut out, mut cur) = (vec![], None::<Trade>);
    for i in from.max(1)..=to {
        let (top, bot) = lv[i - 1];
        let (buy, sell) = (top + pen, bot - pen);
        let dir = cur.as_ref().map_or(0.0, |t| t.dir);
        let hit_b = dir <= 0.0 && top.is_finite() && x.h[i] >= buy;
        let hit_s = dir >= 0.0 && bot.is_finite() && x.l[i] <= sell;
        let sig = match (hit_b, hit_s) {
            (true, true) => if (x.o[i] - buy).abs() <= (x.o[i] - sell).abs() { 1.0 } else { -1.0 },
            (true, false) => 1.0,
            (false, true) => -1.0,
            _ => continue,
        };
        let px = if sig > 0.0 { x.o[i].max(buy) } else { x.o[i].min(sell) };
        let why = if sig > 0.0 { "Buy stop 1 1/4c above the last Top" } else { "Sell stop 1 1/4c below the last Bottom" };
        if let Some(mut t) = cur.take() { t.exit_i = i; t.exit_px = px; t.signal_i = i; t.reason = format!("{} -> {}", t.reason, why); out.push(t); }
        cur = Some(Trade { dir: sig, legs: vec![Leg { i, px, w: 1.0 }], exit_i: i, exit_px: px, reason: why.into(), entry_kind: "stop", signal_i: i, open: false, exits: vec![] });
    }
    if let Some(mut t) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = format!("{} -> open", t.reason); t.open = true; out.push(t); }
    out
}

/// Lane K7 (R4 #749.1): Dunnigan's Thrust Method, Reversal Signals only (Supplement #2 of the 1954 report, its p.44-58).
/// Swings, patterns and thrust levels read the unadjusted bars (`o,h,l,c`); one entry per bar is returned:
/// (buy stop, sell stop) for the NEXT bar, NaN = no order. Numbered choices (not printed): (1) a second NR is "at a higher
/// price level" when both its high and low are higher (lower for sells); (3) Pattern days count from the low (high) day.
fn thrust_orders(p: &Plan, o: &[f64], h: &[f64], l: &[f64], c: &[f64]) -> (Vec<(f64, f64)>, Vec<[Repeat; 2]>) {
    #[derive(Default)]
    struct Side { cycle: usize, tob_day: usize, units: usize, series: usize, nr: Option<usize>, key: (bool, bool), flag: bool, pivots: Vec<(f64, bool)>, pt: f64 }
    let n = o.len();
    let range = |k: usize| r6(h[k] - l[k]);
    let thrust = |k: usize| range(k).clamp(p.thrust.0, p.thrust.1);
    // side 0 = buy (mirror = prices negated, so one code path serves both)
    let hi = |s: usize, k: usize| if s == 0 { h[k] } else { -l[k] };
    let lo = |s: usize, k: usize| if s == 0 { l[k] } else { -h[k] };
    let cl = |s: usize, k: usize| if s == 0 { c[k] } else { -c[k] };
    let mut sides = [Side { pt: f64::NAN, ..Default::default() }, Side { pt: f64::NAN, ..Default::default() }];
    // leg -1 = Downswing (ext = lowest day), +1 = Upswing (ext = highest day); `from` = the day of the last Top/Bottom
    let (mut leg, mut ext, mut from, mut ir) = (-1i8, 0usize, 0usize, usize::MAX);
    let mut out = vec![(f64::NAN, f64::NAN); n];
    let mut again = vec![[Repeat::default(); 2]; n];
    for k in 1..n {
        let turn = if leg < 0 { h[k] > h[ext] && l[k] > l[ext] } else { h[k] < h[ext] && l[k] < l[ext] };
        let mut low_day = [false; 2]; // [buy: k is the lowest day of a Downswing, sell: k is the highest day of an Upswing]
        if turn {
            // the finished swing's extreme becomes a Bottom (side 0) or Top (side 1)
            let s = if leg < 0 { 0 } else { 1 };
            let v = (lo(s, ext), sides[s].flag);
            sides[s].pivots.push(v);
            from = ext;
            leg = -leg;
            ext = k;
            // the new leg restarts the OTHER side's Pattern count: a new Downswing restarts the buy side, a new Upswing the sell side
            let r = &mut sides[1 - s];
            (r.units, r.series, r.nr, r.key, r.flag) = (0, usize::MAX, None, (false, false), false);
            r.cycle += 1;
            sides[s].pt = f64::NAN;
            low_day[1 - s] = true;
        } else {
            let s = if leg < 0 { 0 } else { 1 };
            let better = if leg < 0 { l[k] <= l[ext] } else { h[k] >= h[ext] };
            if better {
                if lo(s, k) < lo(s, ext) { let r = &mut sides[s]; (r.units, r.series, r.nr, r.key, r.flag) = (0, usize::MAX, None, (false, false), false); }
                ext = k;
                low_day[s] = true;
            }
        }
        // IR, alone or a series inside the day before it
        if !(ir != usize::MAX && h[k] <= h[ir] && l[k] >= l[ir]) { ir = if h[k] <= h[k - 1] && l[k] >= l[k - 1] { k - 1 } else { usize::MAX }; }
        let nr = range(k) <= 0.5 * (from..=k).map(range).fold(0.0, f64::max);
        for s in 0..2 {
            let up = if s == 0 { leg > 0 } else { leg < 0 }; // the swing that runs in the signal's direction
            // TOB/TOT and CPR: only on the extreme day of the swing against the signal
            let (mut tob, mut cpr) = (false, false);
            if low_day[s] && !up {
                tob = sides[s].pivots.iter().rev().take(2).any(|&(v, _)| r6((lo(s, k) - v).abs()) <= p.tob);
                cpr = cl(s, k) > cl(s, k - 1);
            }
            // Penetration of the last Top/Bottom: the first day of the swing that does it (Rule 3)
            let other = sides[1 - s].pivots.last().map(|&(v, _)| -v);
            let pt = up && sides[s].pt.is_nan() && other.is_some_and(|v| hi(s, k) > v);
            if pt { sides[s].pt = r6(hi(s, k) + thrust(k)); }
            let r = &mut sides[s];
            r.flag |= tob || cpr;
            let nr_ok = nr && r.nr.is_none_or(|j| hi(s, k) > hi(s, j) && lo(s, k) > lo(s, j));
            if nr_ok { r.nr = Some(k); }
            let ir_new = ir != usize::MAX && r.series != ir;
            if ir_new { r.series = ir; }
            // p.57 note 4: an equal low day adds a Pattern only if its Pattern is a different one
            let distinct = (tob && !r.key.0) || (cpr && !r.key.1);
            if distinct || nr_ok || ir_new || pt { r.units += 1; }
            if tob || cpr { r.key = (r.key.0 || tob, r.key.1 || cpr); }
            let today = tob || cpr || nr_ok || pt || ir != usize::MAX;
            // Rule 1: TOB/CPR at the last Bottom and today, today the lowest day and not more than 1/2c below that Bottom
            let rule1 = (tob || cpr) && r.pivots.last().is_some_and(|&(v, f)| f && lo(s, k) >= r6(v - p.under));
            let mut lv = f64::NAN;
            if rule1 || (r.units >= 2 && today) { lv = r6(hi(s, k) + thrust(k)); }
            if up && !r.pt.is_nan() { lv = lv.min(r.pt); } // p.57 note 6: the more favorable execution (min skips NaN)
            if s == 0 { out[k].0 = lv; } else { out[k].1 = -lv; }
            // Repeat Signals (pdf p.82-84): CPR, or an IR the day after a TOB, trade at the close; a TOB, NR or IR asks for
            // a half-range Thrust the next day; penetrations of the last Top/Bottom give none
            let inside = h[k] <= h[k - 1] && l[k] >= l[k - 1];
            let now = cpr || (inside && r.tob_day + 1 == k && r.tob_day > 0);
            if tob { r.tob_day = k; }
            let sign = if s == 0 { 1.0 } else { -1.0 };
            let level = |on: bool, t: f64| if on { sign * r6(hi(s, k) + t) } else { f64::NAN };
            let pattern = tob || nr || ir != usize::MAX;
            again[k][s] = Repeat { now, half: level(pattern, (range(k) / 2.0).clamp(p.thrust.0, p.thrust.1)), full: level(pattern || cpr, thrust(k)), cycle: r.cycle };
        }
    }
    (out, again)
}

/// p.52: the limit loss by the price of the entry, cents per bushel.
fn side(d: f64) -> usize { if d > 0.0 { 0 } else { 1 } }
#[derive(Clone, Copy)]
struct Repeat { now: bool, half: f64, full: f64, cycle: usize }
impl Default for Repeat { fn default() -> Self { Repeat { now: false, half: f64::NAN, full: f64::NAN, cycle: 0 } } }
fn limit_loss(cents: f64) -> f64 { if cents < 100.0 { 3.0 } else if cents < 200.0 { 4.0 } else if cents <= 275.0 { 5.0 } else { 5.5 } }

/// Reversal Signals only: a Signal reverses the trend; the limit loss leaves the card flat until the opposite Signal.
/// Signals and fills are on the back-adjusted (held contract) series; the raw close only picks the p.52 limit-loss band.
/// Choice (2): on the entry day the limit loss counts only if the close is beyond it (the daily bar cannot show whether a
/// low came before or after the entry). p.57 note 5 (Thrusts both ways on one day: the position before them is resumed):
/// by default the worse order (reversed at one level, taken back at the other); `kept` = the position simply stays.
fn run_thrust(p: &Plan, x: &Ctx, from: usize, to: usize, kept: bool, repeats: bool) -> Vec<Trade> {
    let Some(raw) = x.series("RAW.Close") else { return vec![] };
    let (ord, again) = thrust_orders(p, &x.o[..=to], &x.h[..=to], &x.l[..=to], &x.c[..=to]);
    let (mut out, mut cur, mut trend) = (vec![], None::<(Trade, f64)>, 0.0f64); // cur = (trade, its stop)
    let close = |out: &mut Vec<Trade>, mut t: Trade, i: usize, px: f64, why: &str| { t.exit_i = i; t.exit_px = px; t.signal_i = i; t.reason = format!("{} -> {}", t.reason, why); out.push(t); };
    let why_in = |d: f64| if d > 0.0 { "Buy Signal: thrust above the Buy Patterns" } else { "Sell Signal: thrust below the Sell Patterns" };
    let why_out = |d: f64| if d > 0.0 { "Sell Signal (thrust below)" } else { "Buy Signal (thrust above)" };
    let open = |dir: f64, i: usize, px: f64| {
        let t = Trade { dir, legs: vec![Leg { i, px, w: 1.0 }], exit_i: i, exit_px: px, reason: why_in(dir).into(), entry_kind: "stop", signal_i: i, open: false, exits: vec![] };
        (t, r6(px - dir * p.stop.unwrap_or_else(|| limit_loss(px - (x.c[i] - raw[i])))))
    };
    let target = |t: &Trade| r6(t.legs[0].px + t.dir * p.target);
    // the stop after today's high (low); it never moves back
    let raise = |t: &Trade, stop: f64, i: usize| {
        let (d, e) = (t.dir, t.legs[0].px);
        let best = r6(d * (if d > 0.0 { x.h[i] } else { x.l[i] } - e));
        p.ladder.iter().filter(|&&(at, _)| best >= at).fold(stop, |s, &(_, lock)| if d * (r6(e + d * lock) - s) > 0.0 { r6(e + d * lock) } else { s })
    };
    // the entry day: the stop only if the close is beyond it, then the target (the high/low of a stop entry comes after it)
    let settle = |out: &mut Vec<Trade>, t: Trade, stop: f64, i: usize| -> Option<(Trade, f64)> {
        let (d, tgt) = (t.dir, target(&t));
        let both = p.both_loses && d * (if d > 0.0 { x.l[i] } else { x.h[i] } - stop) <= 0.0 && d * (if d > 0.0 { x.h[i] } else { x.l[i] } - tgt) >= 0.0;
        if d * (x.c[i] - stop) <= 0.0 || both { close(out, t, i, stop, "Limit loss"); None }
        else if d * (if d > 0.0 { x.h[i] } else { x.l[i] } - tgt) >= 0.0 { close(out, t, i, tgt, "Profit taken"); None }
        else { let s = raise(&t, stop, i); Some((t, s)) }
    };
    let mut used = [usize::MAX; 2]; // the swing that already gave a signal, per side
    for i in from.max(1)..=to {
        let flat = cur.is_none();
        let (buy, sell) = ord[i - 1];
        let (hit_b, hit_s) = (x.h[i] >= buy, x.l[i] <= sell);
        let sig: f64 = if hit_b == hit_s { 0.0 } else if hit_b && trend <= 0.0 { 1.0 } else if hit_s && trend >= 0.0 { -1.0 } else { 0.0 };
        let fill = |d: f64| if d > 0.0 { x.o[i].max(buy) } else { x.o[i].min(sell) };
        // p.57 note 5, worse order: reversed at one Thrust level, taken back at the other
        let whip = |out: &mut Vec<Trade>, d: f64, i: usize| {
            let (t2, stop2) = open(-d, i, fill(-d));
            let back = fill(d);
            // the in-between position's own limit loss, if it lies before the way back
            if -d * (back - stop2) <= 0.0 { close(out, t2, i, stop2, "Limit loss"); } else { close(out, t2, i, back, why_out(-d)); }
            let (t3, stop3) = open(d, i, back);
            settle(out, t3, stop3, i)
        };
        if let Some((t, stop)) = cur.take() {
            let d = t.dir;
            let stopped = if d > 0.0 { x.l[i] <= stop } else { x.h[i] >= stop };
            let at_stop = if d > 0.0 { x.o[i].min(stop) } else { x.o[i].max(stop) };
            let both = hit_b && hit_s && !kept;
            let tgt = target(&t);
            let why_stop = if d * (stop - t.legs[0].px) >= 0.0 { "Raised stop" } else { "Limit loss" };
            // an open beyond the target comes first; otherwise the level nearer the open trades first
            if d * (x.o[i] - tgt) >= 0.0 { close(&mut out, t, i, x.o[i], "Profit taken"); if both { cur = whip(&mut out, d, i); } }
            else if (sig == -d || both) && (!stopped || d * (fill(-d) - stop) >= 0.0) {
                close(&mut out, t, i, fill(-d), why_out(d));
                if both { cur = whip(&mut out, d, i); }
            }
            else if stopped {
                // R4 #766.1: the limit loss comes first, and on a both-Thrust day the losing round trip still follows
                close(&mut out, t, i, at_stop, why_stop);
                if both { cur = whip(&mut out, d, i); }
            }
            else if d * (if d > 0.0 { x.h[i] } else { x.l[i] } - tgt) >= 0.0 { close(&mut out, t, i, tgt, "Profit taken"); }
            else { let s = raise(&t, stop, i); cur = Some((t, s)); }
        }
        if sig != 0.0 && cur.is_none() {
            trend = sig;
            let (t, stop) = open(sig, i, fill(sig));
            cur = settle(&mut out, t, stop, i);
            used[side(sig)] = again[i][side(sig)].cycle;
        }
        // option: flat after a stop or a profit, a Repeat Signal takes the card back in (first one per swing)
        else if repeats && flat && sig == 0.0 && trend != 0.0 {
            let s = side(trend);
            let prev = again[i - 1][s];
            let touched = trend * (if trend > 0.0 { x.h[i] } else { x.l[i] } - prev.half) >= 0.0;
            if touched && prev.cycle != used[s] {
                let (mut t, stop) = open(trend, i, if trend > 0.0 { x.o[i].max(prev.half) } else { x.o[i].min(prev.half) });
                t.reason = "Repeat Signal: half-range thrust".into();
                used[s] = prev.cycle;
                cur = settle(&mut out, t, stop, i);
            } else if again[i][s].now && again[i][s].cycle != used[s] {
                let (mut t, stop) = open(trend, i, x.c[i]);
                (t.reason, t.entry_kind) = ("Repeat Signal at the close".into(), "close");
                used[s] = again[i][s].cycle;
                cur = Some((t, stop));
            }
        }
    }
    if let Some((mut t, _)) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = format!("{} -> open", t.reason); t.open = true; out.push(t); }
    out
}

/// Terms of one fund's trade in cents: limit loss, (paper gain, stop moved to entry + this), profit taken.
type Terms = (f64, Vec<(f64, f64)>, f64);
/// Plan #9 (pdf p.91, the table by price) for funds 0 = L, 1 = S; Plan S/R (Tables 4.3 / 4.4) for 0 = L, 1 = M, 2 = S,
/// 3 = Fund S alone (p.172). The tables are shares of the square root of the price in cents; prices above the last row
/// ($4.40) use the same rule.
fn terms(sr: bool, fund: usize, cents: f64) -> Terms {
    if !sr {
        let (loss, even, l, s) = if cents < 100.0 { (3.0, 2.5, 5.0, 3.0) } else if cents < 200.0 { (4.0, 3.5, 6.0, 4.0) } else if cents <= 275.0 { (5.0, 4.0, 10.0, 5.0) } else { (5.5, 4.5, 12.0, 7.0) };
        return (loss, vec![(even, 0.0)], if fund == 0 { l } else { s });
    }
    let n = cents.max(0.0).sqrt().round();
    let be = (0.25 * n, 0.0);
    match fund {
        0 => (0.3 * n, std::iter::once(be).chain([0.5, 1.0, 1.5, 2.0, 2.5].iter().map(|m| (m * n, 0.5 * m * n))).collect(), f64::INFINITY),
        1 => (0.3 * n, vec![be], 0.5 * n),
        2 => (0.3 * n, vec![be], 0.3 * n),
        _ => (0.3 * n, vec![], 0.25 * n),
    }
}

struct Held { t: Trade, stop: f64, terms: Terms }

/// The two-fund (#9) and three-fund (S/R) plans on Thrust Method signals. The funds depend on each other, so all are
/// followed and the trades of one (`show`) are reported. A day with Thrusts both ways books the worse order (p.57 note 5).
fn run_funds(sr: bool, x: &Ctx, from: usize, to: usize, show: usize) -> Vec<Trade> {
    let Some(raw) = x.series("RAW.Close") else { return vec![] };
    let (ord, again) = thrust_orders(&GRAIN, &x.o[..=to], &x.h[..=to], &x.l[..=to], &x.c[..=to]);
    let alone = sr && show == 3;
    let n = if sr { 3 } else { 2 };
    let order: Vec<usize> = (0..n).collect();
    let mut funds: Vec<Option<Held>> = (0..n).map(|_| None).collect();
    let mut last: Vec<Option<f64>> = vec![None; n]; // gross result of the fund's last trade in this trend
    let (mut out, mut trend, mut used) = (vec![], 0.0f64, [usize::MAX; 2]);
    let shown = if alone { 2 } else { show };
    let open = |dir: f64, i: usize, px: f64, fund: usize, kind: &'static str, why: &str| {
        let t = Trade { dir, legs: vec![Leg { i, px, w: 1.0 }], exit_i: i, exit_px: px, reason: why.into(), entry_kind: kind, signal_i: i, open: false, exits: vec![] };
        let terms = terms(sr, if alone { 3 } else { fund }, px - (x.c[i] - raw[i]));
        Held { stop: r6(px - dir * terms.0), t, terms }
    };
    macro_rules! close {
        ($f:expr, $h:expr, $i:expr, $px:expr, $why:expr) => {{
            let mut t = $h.t;
            (t.exit_i, t.exit_px, t.signal_i) = ($i, $px, $i);
            t.reason = format!("{} -> {}", t.reason, $why);
            last[$f] = Some(r6(t.dir * (t.exit_px - t.legs[0].px)));
            if $f == shown { out.push(t); }
        }};
    }
    // after an entry by stop order, or at the end of a day held: limit loss (entry day only on the close), profit, raise
    macro_rules! settle {
        ($f:expr, $h:expr, $i:expr) => {{
            let mut h = $h;
            let (d, e) = (h.t.dir, h.t.legs[0].px);
            let best = r6(d * (if d > 0.0 { x.h[$i] } else { x.l[$i] } - e));
            if d * (x.c[$i] - h.stop) <= 0.0 { let p = h.stop; close!($f, h, $i, p, "Limit loss"); }
            else if best >= h.terms.2 { let p = r6(e + d * h.terms.2); close!($f, h, $i, p, "Profit taken"); }
            else {
                for &(at, lock) in &h.terms.1 { if best >= at && d * (r6(e + d * lock) - h.stop) > 0.0 { h.stop = r6(e + d * lock); } }
                funds[$f] = Some(h);
            }
        }};
    }
    for i in from.max(1)..=to {
        let (buy, sell) = ord[i - 1];
        let (hit_b, hit_s) = (x.h[i] >= buy, x.l[i] <= sell);
        let both = hit_b && hit_s;
        let sig: f64 = if both { 0.0 } else if hit_b && trend <= 0.0 { 1.0 } else if hit_s && trend >= 0.0 { -1.0 } else { 0.0 };
        let fill = |d: f64| if d > 0.0 { x.o[i].max(buy) } else { x.o[i].min(sell) };
        let whipped = both && trend != 0.0;
        for &f in &order {
            let Some(mut h) = funds[f].take() else { continue };
            let (d, e) = (h.t.dir, h.t.legs[0].px);
            let tgt = r6(e + d * h.terms.2);
            let stopped = if d > 0.0 { x.l[i] <= h.stop } else { x.h[i] >= h.stop };
            let at_stop = if d > 0.0 { x.o[i].min(h.stop) } else { x.o[i].max(h.stop) };
            let why = if d * (h.stop - e) >= 0.0 { "Raised stop" } else { "Limit loss" };
            if d * (x.o[i] - tgt) >= 0.0 { let p = x.o[i]; close!(f, h, i, p, "Profit taken"); }
            else if (sig == -d || whipped) && (!stopped || d * (fill(-d) - h.stop) >= 0.0) { close!(f, h, i, fill(-d), "Reversal Signal"); }
            else if stopped { close!(f, h, i, at_stop, why); }
            else if d * (if d > 0.0 { x.h[i] } else { x.l[i] } - tgt) >= 0.0 { close!(f, h, i, tgt, "Profit taken"); }
            else {
                let best = r6(d * (if d > 0.0 { x.h[i] } else { x.l[i] } - e));
                for &(at, lock) in &h.terms.1 { if best >= at && d * (r6(e + d * lock) - h.stop) > 0.0 { h.stop = r6(e + d * lock); } }
                funds[f] = Some(h);
            }
        }
        if whipped {
            // reversed at one Thrust level and taken back at the other; only the first fund (and Fund S alone not at all)
            if !alone {
                let back = fill(trend);
                let h = open(-trend, i, fill(-trend), 0, "stop", "Reversal Signal");
                let p = if -trend * (back - h.stop) <= 0.0 { h.stop } else { back };
                close!(0, h, i, p, "Thrust back the same day");
                let h = open(trend, i, back, 0, "stop", "Reversal Signal");
                last.iter_mut().for_each(|v| *v = None);
                settle!(0, h, i);
                used[side(trend)] = again[i][side(trend)].cycle;
            }
        } else if sig != 0.0 {
            trend = sig;
            last.iter_mut().for_each(|v| *v = None);
            used[side(sig)] = again[i][side(sig)].cycle;
            if !alone && funds[0].is_none() {
                let h = open(sig, i, fill(sig), 0, "stop", "Reversal Signal");
                settle!(0, h, i);
            }
        } else if trend != 0.0 {
            let s = side(trend);
            let (prev, today) = (again[i - 1][s], again[i][s]);
            // (price, entry kind, swing) a Repeat Signal offers today; a fund stopped at a loss in Plan #9 asks a full Thrust
            let at = |lv: f64| (trend * (if trend > 0.0 { x.h[i] } else { x.l[i] } - lv) >= 0.0).then(|| if trend > 0.0 { x.o[i].max(lv) } else { x.o[i].min(lv) });
            let half = at(prev.half).filter(|_| prev.cycle != used[s]).map(|p| (p, "stop", prev.cycle));
            let full = at(prev.full).filter(|_| prev.cycle != used[s]).map(|p| (p, "stop", prev.cycle));
            let close_now = (today.now && today.cycle != used[s]).then(|| (x.c[i], "close", today.cycle));
            let Some(offer) = half.or(close_now).or(full.filter(|_| !sr && last[1].is_some_and(|g| g < 0.0))) else { continue };
            let gain = |f: usize, px: f64| funds[f].as_ref().map(|h| trend * (px - h.t.legs[0].px));
            let mut take: Vec<(usize, (f64, &'static str, usize))> = vec![];
            if alone {
                if funds[2].is_none() { take.push((2, offer)); }
            } else if !sr {
                if funds[0].is_none() && last[0].is_some_and(|g| g >= 0.0) { take.push((0, offer)); }
                else if funds[1].is_none() {
                    let want = if last[1].is_some_and(|g| g < 0.0) { full } else { half.or(close_now) };
                    if let Some(o) = want.filter(|o| gain(0, o.0).is_some_and(|g| g >= 2.0)) { take.push((1, o)); }
                }
            } else {
                let won: Vec<usize> = order.iter().copied().filter(|&f| funds[f].is_none() && last[f].is_some_and(|g| g > 0.0)).collect();
                if won.len() >= 2 {
                    take.extend(won.into_iter().map(|f| (f, offer)));
                } else if funds[0].is_none() {
                    take.push((0, offer));
                } else if funds[1].is_none() {
                    take.push((1, offer));
                } else if funds[2].is_none() && [0, 1].iter().all(|&f| gain(f, offer.0).is_some_and(|g| g > 0.0)) {
                    take.push((2, offer));
                }
            }
            for (f, (px, kind, cycle)) in take {
                used[s] = cycle;
                let h = open(trend, i, px, f, kind, "Repeat Signal");
                if kind == "stop" { settle!(f, h, i); } else { funds[f] = Some(h); }
            }
        }
    }
    if let Some(mut h) = funds.swap_remove(shown).map(|h| h) {
        (h.t.exit_i, h.t.exit_px, h.t.signal_i, h.t.open) = (to, x.c[to], to, true);
        h.t.reason = format!("{} -> open", h.t.reason);
        out.push(h.t);
    }
    out
}

/// p.116 by-product: buy a stop 1% above the higher of the last two Tops when they are within `near` cents, sell 1% below the
/// lower of two such Bottoms; stop and reverse. Swings (2 1/2%, 3 days) and tests on the unadjusted contract prices.
fn run_double(x: &Ctx, from: usize, to: usize, near: f64, pen: f64) -> Vec<Trade> {
    let Some(raw) = x.series("RAW.Close") else { return vec![] };
    let off = |i: usize| raw[i] - x.c[i];
    let h: Vec<f64> = (0..=to).map(|i| x.h[i] + off(i)).collect();
    let l: Vec<f64> = (0..=to).map(|i| x.l[i] + off(i)).collect();
    let lv = swing_legs(&h, &l, to, 0.025, 3, 0.06);
    let (mut tops, mut bots) = ([f64::NAN; 2], [f64::NAN; 2]); // [the one before, last]
    let (mut out, mut cur) = (vec![], None::<Trade>);
    for i in 1..=to {
        let (top, bot, leg) = lv[i - 1];
        let turned = leg != if i > 1 { lv[i - 2].2 } else { 0 };
        if turned && leg == -1 { tops = [tops[1], top]; }
        if turned && leg == 1 { bots = [bots[1], bot]; }
        if i < from { continue; }
        let buy = if (tops[1] - tops[0]).abs() <= near + 1e-9 { tops[0].max(tops[1]) * (1.0 + pen) - off(i) } else { f64::NAN };
        let sell = if (bots[1] - bots[0]).abs() <= near + 1e-9 { bots[0].min(bots[1]) * (1.0 - pen) - off(i) } else { f64::NAN };
        let dir = cur.as_ref().map_or(0.0, |t| t.dir);
        let sig: f64 = match (dir <= 0.0 && x.h[i] >= buy, dir >= 0.0 && x.l[i] <= sell) {
            (true, true) => if (x.o[i] - buy).abs() <= (x.o[i] - sell).abs() { 1.0 } else { -1.0 },
            (true, false) => 1.0,
            (false, true) => -1.0,
            _ => continue,
        };
        let px = if sig > 0.0 { x.o[i].max(buy) } else { x.o[i].min(sell) };
        let why = if sig > 0.0 { "Double Top penetrated" } else { "Double Bottom penetrated" };
        if let Some(mut t) = cur.take() { (t.exit_i, t.exit_px, t.signal_i) = (i, px, i); t.reason = format!("{} -> {}", t.reason, why); out.push(t); }
        cur = Some(Trade { dir: sig, legs: vec![Leg { i, px, w: 1.0 }], exit_i: i, exit_px: px, reason: why.into(), entry_kind: "stop", signal_i: i, open: false, exits: vec![] });
    }
    if let Some(mut t) = cur { (t.exit_i, t.exit_px, t.signal_i, t.open) = (to, x.c[to], to, true); t.reason = format!("{} -> open", t.reason); out.push(t); }
    out
}

/// Swing levels known at the close of each day: (last Top, last Bottom), NaN until set.
pub fn swings(h: &[f64], l: &[f64], to: usize, sw: f64, days: usize, fast: f64) -> Vec<(f64, f64)> {
    swing_legs(h, l, to, sw, days, fast).into_iter().map(|(t, b, _)| (t, b)).collect()
}

/// `swings` with the leg: a change to -1 is a new Top, to 1 a new Bottom (also when its price equals the one before).
fn swing_legs(h: &[f64], l: &[f64], to: usize, sw: f64, days: usize, fast: f64) -> Vec<(f64, f64, i8)> {
    let mut v = Vec::with_capacity(to + 1);
    let (mut top, mut bot) = (f64::NAN, f64::NAN);
    let (mut leg, mut ext) = (0i8, 0usize); // 1 = up leg from a Bottom (ext = highest high), -1 = down leg (ext = lowest low)
    let (mut lo0, mut hi0) = (0usize, 0usize);
    let ok_up = |b: usize, k: usize| (k >= b + days && h[k] >= l[b] * (1.0 + sw)) || (fast > 0.0 && k > b && h[k] >= l[b] * (1.0 + fast));
    let ok_dn = |t: usize, k: usize| (k >= t + days && l[k] <= h[t] * (1.0 - sw)) || (fast > 0.0 && k > t && l[k] <= h[t] * (1.0 - fast));
    for k in 0..=to {
        match leg {
            1 => {
                if h[k] > h[ext] { ext = k; }
                if ok_dn(ext, k) { top = h[ext]; leg = -1; ext = (ext..=k).fold(ext, |a, j| if l[j] < l[a] { j } else { a }); }
            }
            -1 => {
                if l[k] < l[ext] { ext = k; }
                if ok_up(ext, k) { bot = l[ext]; leg = 1; ext = (ext..=k).fold(ext, |a, j| if h[j] > h[a] { j } else { a }); }
            }
            _ => {
                if l[k] < l[lo0] { lo0 = k; }
                if h[k] > h[hi0] { hi0 = k; }
                if ok_up(lo0, k) && (lo0 > hi0 || !ok_dn(hi0, k)) { bot = l[lo0]; leg = 1; ext = (lo0..=k).fold(lo0, |a, j| if h[j] > h[a] { j } else { a }); }
                else if ok_dn(hi0, k) { top = h[hi0]; leg = -1; ext = (hi0..=k).fold(hi0, |a, j| if l[j] < l[a] { j } else { a }); }
            }
        }
        v.push((top, bot, leg));
    }
    v
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let mut out = run_trades(id, x, from, to, p)?;
    crate::books::relabel::apply(&mut out, p, params(id), &[("1% above last Top", "{pen}% above last Top"), ("1% below last Bottom", "{pen}% below last Bottom")]);
    Some(out)
}

fn run_trades(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let schema = params(id)?;
    if from > to || to >= x.r.len() { return None; }
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    if let "wdgig_thrust" | "wdgig_cotton" = id { let plan = if id == "wdgig_cotton" { &COTTON } else if g("exit") > 0.5 { &PLAN3 } else { &GRAIN }; return Some(run_thrust(plan, x, from, to, g("kept") > 0.5, id == "wdgig_thrust" && g("repeat") > 0.5)); }
    if let "wdgig_plan9" | "wdgig_sr" = id { let sr = id == "wdgig_sr"; return Some(run_funds(sr, x, from, to, g("fund").round().clamp(0., if sr { 3. } else { 1. }) as usize)); }
    if id == "wdgig_double" { return Some(run_double(x, from, to, g("near"), g("pen") / 100.0)); }
    if id == "wdgig_db_rise" { return Some(crate::books::kftsm::percentage_wheat(x, from, to, g("swing") / 100., g("near") / 100., g("days") as usize)); }
    if id == "wdgig_pct3" { return Some(run_pct3(x, from, to, g("swing") / 100.0, g("pen"))); }
    let (sw, days, fast, pen) = (g("swing") / 100.0, g("days") as usize, g("fast") / 100.0, g("pen") / 100.0);
    let lv = swings(&x.h, &x.l, to, sw, days, fast);
    let mut out = vec![];
    let mut cur: Option<Trade> = None;
    for i in from.max(1)..=to {
        let (top, bot) = lv[i - 1];
        let buy = top * (1.0 + pen);
        let sell = bot * (1.0 - pen);
        let dir = cur.as_ref().map(|t| t.dir).unwrap_or(0.0);
        let hit_b = dir <= 0.0 && top.is_finite() && x.h[i] >= buy;
        let hit_s = dir >= 0.0 && bot.is_finite() && x.l[i] <= sell;
        let sig = match (hit_b, hit_s) {
            (true, true) => if (x.o[i] - buy).abs() <= (x.o[i] - sell).abs() { 1.0 } else { -1.0 },
            (true, false) => 1.0,
            (false, true) => -1.0,
            _ => continue,
        };
        let px = if sig > 0.0 { x.o[i].max(buy) } else { x.o[i].min(sell) };
        let why = if sig > 0.0 { "Buy stop 1% above last Top" } else { "Sell stop 1% below last Bottom" };
        if let Some(mut t) = cur.take() { t.exit_i = i; t.exit_px = px; t.signal_i = i; t.reason = format!("{} -> {}", t.reason, why); out.push(t); }
        cur = Some(Trade { dir: sig, legs: vec![Leg { i, px, w: 1.0 }], exit_i: i, exit_px: px, reason: why.into(), entry_kind: "stop", signal_i: i, open: false, exits: vec![] });
    }
    if let Some(mut t) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = format!("{} -> open", t.reason); t.open = true; out.push(t); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_tops_at_the_same_price_are_two_tops() {
        let h = [100., 110., 104., 110., 104.];
        let l = [99., 109., 100., 109., 100.];
        let tops = swing_legs(&h, &l, 4, 0.05, 1, 0.).windows(2).filter(|w| w[1].2 == -1 && w[0].2 != -1).count();
        assert_eq!(tops, 2);
    }
    #[test]
    fn thrust_sell_side_is_the_mirror_of_the_buy_side() {
        let h: Vec<f64> = (0..300).map(|i| 400. + 12. * (i as f64 / 7.).sin() + (i % 5) as f64).collect();
        let l: Vec<f64> = h.iter().enumerate().map(|(i, v)| v - 1. - (i % 3) as f64).collect();
        let c: Vec<f64> = (0..300).map(|i| if i % 2 == 0 { h[i] } else { l[i] }).collect();
        let neg = |v: &[f64]| v.iter().map(|x| -x).collect::<Vec<_>>();
        let (a, again) = thrust_orders(&GRAIN, &c, &h, &l, &c);
        let (b, mirror) = thrust_orders(&GRAIN, &neg(&c), &neg(&l), &neg(&h), &neg(&c));
        assert!(again.iter().zip(&mirror).all(|(x, y)| x[0].now == y[1].now && (x[0].half + y[1].half).abs() < 1e-9 || (x[0].half.is_nan() && y[1].half.is_nan())));
        assert!(a.iter().any(|x| x.0.is_finite()) && a.iter().any(|x| x.1.is_finite()));
        for (x, y) in a.iter().zip(&b) { assert!((x.0 + y.1).abs() < 1e-9 || (x.0.is_nan() && y.1.is_nan())); }
        assert_eq!([99., 100., 275., 276.].map(limit_loss), [3.0, 4.0, 5.0, 5.5]);
        // Plan #3 option: no gain below 2 1/2c, no loss inside 5c unless the open or the opposite Signal took it
        let r: Vec<crate::Row> = (0..300).map(|i| crate::Row { ticker: "X".into(), date: format!("{}-{:02}-{:02}", 1990 + i / 336, 1 + i / 28 % 12, 1 + i % 28), open: c[i], high: h[i], low: l[i], close: c[i], volume: None }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert("RAW.Close".into(), c.clone());
        let t = run("wdgig_thrust", &x, 0, 299, &Params::from([("exit".to_string(), 1.)])).unwrap();
        let taken: Vec<f64> = t.iter().filter(|t| t.reason.ends_with("Profit taken")).map(|t| t.dir * (t.exit_px - t.legs[0].px)).collect();
        assert!(!taken.is_empty() && taken.iter().all(|&v| v >= 2.5 - 1e-9), "{taken:?}");
    }
    #[test]
    fn fund_plans_hold_one_trade_per_fund() {
        let h: Vec<f64> = (0..600).map(|i| 400. + 20. * (i as f64 / 11.).sin() + (i % 5) as f64).collect();
        let l: Vec<f64> = h.iter().enumerate().map(|(i, v)| v - 1. - (i % 3) as f64).collect();
        let c: Vec<f64> = (0..600).map(|i| if i % 2 == 0 { h[i] } else { l[i] }).collect();
        let r: Vec<crate::Row> = (0..600).map(|i| crate::Row { ticker: "X".into(), date: format!("{}-{:02}-{:02}", 1990 + i / 336, 1 + i / 28 % 12, 1 + i % 28), open: c[i], high: h[i], low: l[i], close: c[i], volume: None }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert("RAW.Close".into(), c.clone());
        for (id, funds) in [("wdgig_plan9", 2), ("wdgig_sr", 4)] {
            for f in 0..funds {
                let t = run(id, &x, 0, 599, &Params::from([("fund".to_string(), f as f64)])).unwrap();
                assert!(t.windows(2).all(|w| w[0].exit_i <= w[1].legs[0].i), "{id} fund {f} overlaps");
                if f == 0 { assert!(!t.is_empty(), "{id}"); }
            }
        }
    }
    #[test]
    fn pct3_never_sets_a_top_and_a_bottom_on_one_day() {
        // day 1 (105 / 99.5) is the Top once day 2's low 101.5 is 3.5 below it; the next Bottom is searched from day 2, so it is
        // 101.5 (day 2), never day 1's own low 99.5 (a movement within a single day, p.107; review B1)
        let hl = [(100., 99.), (105., 99.5), (104., 101.5), (106., 104.)];
        let r: Vec<crate::Row> = hl.iter().enumerate().map(|(i, &(h, l))| crate::Row { ticker: "X".into(), date: format!("1990-01-{:02}", i + 2), open: l, high: h, low: l, close: l, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let lv = pct3_swings(&x, 3, 0.03);
        assert_eq!((lv[2].0, lv[3].1), (105., 101.5));
    }
    #[test]
    fn pct3_measures_three_percent_of_the_contract_price() {
        // back-adjusted lows/highs around 1,000 with a roll offset of -900 (contract price about 100): a 3.5-point rise is 3.5% of
        // the contract (a Bottom), though only 0.35% of the back-adjusted level; buy 1.25 above the Top that follows
        let hl = [(1001., 1000.), (1003.5, 1002.), (1002., 999.), (1006.5, 1005.), (1007., 1006.)]; // no entry on the last bar (as swing25)
        let r: Vec<crate::Row> = hl.iter().enumerate().map(|(i, &(h, l))| crate::Row { ticker: "Wheat (Norgate &ZW)".into(), date: format!("1990-01-{:02}", i + 2), open: l, high: h, low: l, close: l, volume: None }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert("RAW.Close".into(), r.iter().map(|b| b.close - 900.).collect());
        let t = run_pct3(&x, 0, 4, 0.03, 1.25);
        // day 1: high 1003.5 - low 1000 = 3.5 >= 3% of 100 -> Bottom 1000; day 2: low 999 is 4.5 below 1003.5 -> Top 1003.5;
        // day 3: high 1006.5 >= 1003.5 + 1.25 -> long at 1004.75 (open 1005 -> gap: fills at the open 1005)
        assert_eq!(t.len(), 1);
        assert!(t[0].dir == 1.0 && t[0].legs[0].i == 3 && t[0].legs[0].px == 1005.0 && t[0].open, "{:?}", (t[0].legs[0].i, t[0].legs[0].px));
    }
    #[test]
    fn swing_needs_three_days_unless_six_percent() {
        // low 100 on day 1; day 2 high +3% (too soon), day 4 high +2.6% -> Bottom set on day 4
        let l = [101., 100., 101., 101., 101., 101.];
        let h = [102., 101., 103., 102., 102.6, 102.];
        let v = swings(&h, &l, 5, 0.025, 3, 0.06);
        assert!(v[3].1.is_nan());
        assert_eq!(v[4].1, 100.0);
        // a 6% day sets it at once
        let h2 = [102., 101., 106.1, 102., 102., 102.];
        assert_eq!(swings(&h2, &l, 5, 0.025, 3, 0.06)[2].1, 100.0);
    }
}
