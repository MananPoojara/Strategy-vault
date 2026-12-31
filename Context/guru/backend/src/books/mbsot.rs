//! Mark Boucher, "The Science of Trading" (seminar workbook, Investment Research Associates, c.1995).
//! Book id "mbsot". Library notes: library/mbsot/README.md. Page refs are the workbook's own page labels
//! ("Timing Models - 19", pattern section "3-20", GTI section "4-18") plus the PDF page of the scan.
//! Live here: price/breadth timing models (Zweig 4% momentum, Renshaw thrust, McClellan system, Appel impulse /
//! McClellan / combo) and the pattern-recognition setups whose page gives a complete exit (SD:5 half-exit, break-even
//! and GTI trailing stop). Everything else is NeedsData (macro, sentiment, new highs/lows, futures, stock universe) or
//! NotTestable (no exit, chart judgement). The GTI (Gann Trend Indicator, revised two-day version, p.4-1..4-18) and
//! Lane's slow %D (SD:5, p.1-22) are implemented locally below.
use crate::connors::{claim, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "mbsot";
/// Admitted ids (authors/boucher/admission/SOURCE-CONTRACT.md).
pub const REVIEWED: &[&str] = &["mbsot_zweig4", "mbsot_renshaw_divcon", "mbsot_mcclellan", "mbsot_mcclellan_nse", "mbsot_renshaw_thrust", "mbsot_renshaw_thrust_nse", "mbsot_appel_impulse", "mbsot_appel_impulse_nse", "mbsot_appel_mcclellan", "mbsot_appel_mcclellan_nse", "mbsot_appel_combo", "mbsot_appel_combo_nse", "mbsot_appel_bottom_fisher", "mbsot_appel_bottom_fisher_nse" /* lane CV6 Q9, R4 #343 / #340 / #347 */];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NYSE_AD: &[&str] = &["NYSE_ADV_DEC.Advances", "NYSE_ADV_DEC.Declines"];
const NYSE_NL: &[&str] = &["NYSE_NEW_LOWS"];
const NSE_NL: &[&str] = &["NSE_NHNL.NL"];
const NSE_AD: &[&str] = &["NSE_ADV_DEC.Advances", "NSE_ADV_DEC.Declines"];
const NYSE_ADU: &[&str] = &["NYSE_ADV_DEC.Advances", "NYSE_ADV_DEC.Declines", "NYSE_ADV_DEC.Unchanged"];
const NSE_ADU: &[&str] = &["NSE_ADV_DEC.Advances", "NSE_ADV_DEC.Declines", "NSE_ADV_DEC.Unchanged"];

// ------------------------------------------------------------------ rules text

const ZWEIG4: &[&str] = &[
    "E|\"Simply keep track of weekly Value Line cash closes. When a close drops 4% from a peak close, a sell signal is given. Conversely when a close is 4% or > higher than a trough weekly close, a buy signal is given.\" (Timing Models - 19, pdf p.158)",
    "E|\"Buy Signal: weekly Value Line Composite Index close rallies >= 4% from any weekly close\" / \"Sell Signal: weekly Value Line Composite Index close drops >= 4% from any weekly peak\" (Timing Models - 25, pdf p.164)",
    "X|Sell signal = exit to cash: \"you would have only been invested 32% of the time\" (p.25) - a stop-and-reverse would always be invested. p.short=1 also sells short on sell signals (not the book's default).",
    "F|Weekly close = the last daily bar of each calendar week (Mon-Sun); orders at that close. Trough / peak = lowest / highest weekly close since the last signal (start: the first weekly close of the window).",
];
const RENSHAW: &[&str] = &[
    "E|\"A Renshaw thrust occurs when the S&P rises by 2.75% in one day and 70% of issues traded advance on the NYSE.\" (Timing Models - 19, pdf p.158) Buy on that day's close. Issues traded = advances + declines + unchanged.",
    "X|\"Using a 10% ops and a 10% trailing stop\" (p.19): sell stop 10% below the entry close, raised to 10% below the highest close since entry [Book silent: trailing from closes, stop filled intraday at the stop or at the open if it gaps through; p.trail_hi=1 trails from highs].",
];
const MCCLELLAN: &[&str] = &[
    "F|\"This is the difference between the 19 day EMA and the 39 day EMA of daily (advances - declines).\" (Timing Models - 20, pdf p.159) EMA smoothing 2/(n+1) (= McClellan's 10% and 5%), started from the first breadth day [Book silent].",
    "E|\"buy when it crosses from below 0 to above 0\" (p.20). Buy on that close.",
    "X|\"exit when the two day m.a. of the McClellan Osc drops to < 0 from above\" (p.20). Sell on that close.",
    "F|[Labelled option, R4 #259 (2)] p.side = 2: long+short. The text gives only the long rule, but the p.20 table (DJIA 1971-78: 164 trades, 40% winners) fits the mirrored version: sell short on that close when the long exit fires (also when flat), cover (and buy) on the next buy signal; on a bar where both fire the position is long (short and cover on the same close cancel). Default p.side = 1 = the printed long-only rule.",
];
const APPEL_IMP: &[&str] = &[
    "F|\"Compute a 6, 8, and 15 day EMA of (advances - declines).\" (Timing Models - 21, pdf p.160)",
    "E|\"Buy on a 15 day EMA reading +300 or >, on a 8 day EMA reading of +400 or >, or on a 6 day EMA reading of +500 or >.\" (p.21) Buy on that close when flat.",
    "X|\"Exit on any NYSE close that is down 1.5% or > from the highest close since trade initiation.\" (p.21) Applied to the traded index's close (instrument swap for the NYSE Composite).",
];
const APPEL_MCC: &[&str] = &[
    "F|\"Appel runs the same 19 and 39 day EMA's as an oscillator on the cumulative advance-decline line instead of on daily (advances - declines)\" (Timing Models - 21, pdf p.160)",
    "E|\"Buy when the osc > +1000.\" (p.21) Buy on that close when flat.",
    "X|\"Exit when the osc falls to below +450 and has a close of > 3/4% from the highest close since entry.\" (p.21) Both on the same close; the close is the traded index's.",
];
const APPEL_COMBO: &[&str] = &[
    "E|Entry = Appel's Impulse Signal (6/8/15-day EMA of advances - declines >= +500/+400/+300) (Timing Models - 21-22)",
    "X|\"If an Appel's Impulse Signal is followed by an Appel's McClellan Osc signal before its exit method is triggered, wait for the Appel's McClellan Osc exit method to occur before exiting. Otherwise use normal Appel Impulse Signal exit to exit all Appel Impulse Signal Buys.\" (Timing Models - 22, pdf p.161) McClellan signal = oscillator of the cumulative A-D line > +1000 on any close from the entry bar on.",
];
const CGC_UP: &[&str] = &[
    "F|Close Gap CPR up (Compu-Trac study CGCUP, p.3-15): LOW[-1] < LOW[-2]; LOW > CLOSE[-1]; CLOSE[-1] < CLOSE[-2]; CLOSE > HIGH[-1] (day 2 = swing low day, today = day 3)",
    "F|\"SD:5 was below 30 on the swing low day\" and \"We look for a GTI up trend to be established\" (p.3-20). SD:5 = Lane's slow %D (p.1-22); GTI = revised two-day Gann Trend Indicator (p.4-18), trend as of the CGC close.",
    "E|\"Buy two nearby futures on the next day's open with an ops below the swing low.\" (p.3-20) Stop one tick below day 2's low [Book silent on the offset].",
    "X|\"Take profit on 1/2 the position on the open following an sd:5 reading of 70 or more.\" (p.3-20)",
    "X|\"Take profit on the rest of the position using a break even ops after the first position is closed, and a GTI trailing ops thereafter.\" (p.3-20) GTI trailing: \"as soon as a GTI bottom is registered that is higher than our initial ops we move our stop to one point below the GTI bottom\" (p.4-18); bottoms registered after entry, effective the next day.",
];
const CGC_DN: &[&str] = &[
    "F|Close Gap CPR down (study CGCDN, p.3-15): HIGH[-1] > HIGH[-2]; HIGH < CLOSE[-1]; CLOSE < LOW[-1]; CLOSE[-1] > CLOSE[-2]",
    "F|SD:5 above 70 on the swing high day (day 2) and GTI trend down (p.3-21)",
    "E|\"Sell nearby futures short with ops above the swing high.\" (p.3-21) Sell at the next open; stop one tick above day 2's high.",
    "X|\"Exit 1/2 the position on the open following an sd reading below 30. Use a break even and then GTI trailing ops on the remaining position thereafter.\" (p.3-21)",
];
const RGP_UP: &[&str] = &[
    "F|Reversal gap up (study RGAPLO, p.3-32): CLOSE[-1] < CLOSE[-2]; LOW > HIGH[-1]; CLOSE > CLOSE[-2]; CLOSE > CLOSE[-3]; CLOSE > (HIGH - LOW)/2 + LOW",
    "F|\"A simple RGP or reversal gap up occurs while the prior day's SD:5 reading was below 30.\" (p.3-36)",
    "E|\"We buy two units of futures on the following open with our ops below the last swing low.\" (p.3-36) Last swing low = last confirmed pivot low of the swing chart (p.3-86); stop one tick below it.",
    "X|\"We exit 1/2 the position on the opening following the first day that has an SD:5 reading above 70, and use a break even ops on the rest of the trade, and a GTI trailing stop.\" (p.3-36)",
];
const RGP_DN: &[&str] = &[
    "F|Reversal gap down (study RGAPHI, p.3-32): CLOSE[-1] > CLOSE[-2]; HIGH < LOW[-1]; CLOSE < CLOSE[-2]; CLOSE < CLOSE[-3]; CLOSE < (HIGH - LOW)/2 + LOW",
    "F|\"A simple RGP or reversal gap down occurs while the prior day's SD:5 reading was above 70.\" (p.3-37)",
    "E|\"Sell two units of futures on the open with an ops above the last swing high.\" (p.3-37) Stop one tick above the last confirmed pivot high.",
    "X|\"Exit 1/2 the position on the open following a daily SD:5 reading below 30, and use a break even ops on the remainder of the position thereafter, and a GTI trailing stop to take profits on the last 1/2 of the trade.\" (p.3-37)",
];
const RGP_GTI_UP: &[&str] = &[
    "F|Reversal gap up (study RGAPLO, p.3-32) \"while the prior day's SD:5 reading was below 30 and the GTI trend is up at the time of the signal\" (p.3-39)",
    "E|\"Buy stock, option, or futures on the next day's open with an ops below the last swing low.\" (p.3-39) Stop one tick below the last confirmed pivot low.",
    "X|\"Exit on trailing stop technique, or on some other sell signal.\" (p.3-39) Coded: the GTI trailing stop on the whole position (the \"other sell signal\" is the trader's choice and is not coded).",
];
const RGP_GTI_DN: &[&str] = &[
    "F|Reversal gap down (study RGAPHI, p.3-32) while the prior day's SD:5 was above 70 and the GTI trend is down (p.3-40)",
    "E|Sell short on the next day's open with an ops one tick above the last swing high (p.3-40)",
    "X|Exit on the GTI trailing stop technique (p.3-40, as p.3-39)",
];
const OUT_UP: &[&str] = &[
    "F|Outside day up (formula set OUTDY_SD, p.3-48): HIGH > HIGH[-1]; LOW < LOW[-1]; CLOSE > CLOSE[-1]",
    "F|SD divergence with lows on the outside day itself: \"the low of the outside day is a swing low and it is divergent with SD:5 at the time\" (p.3-47), \"While this low is lower than previous lows, SD:5 on this day is not lower than previous SD:5 readings\" (p.3-47): its low is below the lowest low of the 10 days before it and SD:5 is not below its lowest value of those days (equal counts). The 10 days are N10 of the code (p.3-48). Option day_before=1 tests the day before instead (our earlier reading of \"Y1I2\" in that code, which the book does not explain)",
    "F|\"within the confines of a GTI clear up trend\" (p.3-50): GTI trend up on the outside day's close",
    "E|\"Buy futures or options when the high of the outside day is penetrated on the upside with an ops one point below the low of the outside day.\" (p.3-50); code: \"BUY STP 1 TICK>HI\" (p.3-48) [The book does not say how long the order works; we use the next day only]",
    "X|\"Exit when SD 5 > 70 one half the position, the other half exit on GTI trailing ops technique.\" (p.3-50) Half at that day's close [Book silent on the fill; the inside-day page says \"on close\"]; GTI trailing on the rest from entry.",
];
const OUT_DN: &[&str] = &[
    "F|Outside day down (OUTDY_SD, p.3-48): HIGH > HIGH[-1]; LOW < LOW[-1]; CLOSE < CLOSE[-1]; GTI trend down (p.3-51)",
    "F|SD divergence with highs on the outside day itself: \"the high of the outside day is a swing high and it is divergent with SD:5 at the time\" (p.3-46): its high is above the highest high of the 10 days before it and SD:5 is not above its highest value of those days (equal counts). Option day_before=1 tests the day before instead (a reading of \"(H-HM10)Y1I2+([SD]M10-[SD])Y1I2 = 2\", p.3-48)",
    "E|\"Sell on a stop below the low of the outside day with an ops above the outside day's high.\" (p.3-51); code \"SEL STP 1 TICK<LO\"; ops one point above the high (as p.3-50) [The book does not say how long the order works; we use the next day only]",
    "X|\"Exit 1/2 the position on SD:5 < 30, the other 1/2 on GTI trailing ops technique.\" (p.3-51)",
];
const IN_UP: &[&str] = &[
    "F|Inside day (formula set IN_DY_SD, p.3-58): HIGH < HIGH[-1]; LOW > LOW[-1] (option equal=1: equal also counts, as the text of p.3-56); and SD divergence with lows on the day before the inside day \"(LN10-L)Y1I2+([SD]-[SD]N10)Y1I2 = 2\" [Reading: that day's low below the 10 days before it, SD:5 above its 10-day low]",
    "E|\"Buy on a stop one tick above the high of the day prior to the inside day with an ops one point below the low of the day prior to the inside day.\" (p.3-56) The order works from the next day until it fills; a touch of the other band, one tick below that day's low, ends the setup (\"if prices break above the imaginary upside band before they break below the imaginary downside band\", p.3-56). A day reaching both bands follows the daily-bar path (the extreme nearer the open first). [The book does not say which setup holds when a new one appears while an order is still working; we keep the older order and skip the newer setup, also after that order is cancelled]",
    "F|\"As long as the trend is not strongly down\" (p.3-61): the book does not define this condition and no trend filter is coded.",
    "X|\"Exit 1/2 position when SD 5 > 70 on close. Use GTI trailing ops on other 1/2 position.\" (p.3-61) [Book silent on when the trailing starts: from entry]",
];
const IN_DN: &[&str] = &[
    "F|Inside day (IN_DY_SD, p.3-58; option equal=1) with SD divergence with highs on the day before the inside day",
    "E|\"Sell on a stop one tick below day 1's low with an ops one point above day 1's high\" (p.3-57; day 1 = the day before the inside day). The order works from the next day until it fills (\"On a later day the market moves below the low of the day prior to the inside day before it has moved above the high\"); a touch of one tick above day 1's high ends the setup. A day reaching both bands follows the daily-bar path (the extreme nearer the open first). [The book does not say which setup holds when a new one appears while an order is still working; we keep the older order and skip the newer setup, also after that order is cancelled]",
    "F|\"As long as the trend is not strongly bullish in a runaway exploding market\" (p.3-62): the book does not define this condition and no trend filter is coded.",
    "X|\"Take 1/2 profits when SD:5 falls below 30 on the close. Use GTI trailing ops technique to exit other 1/2 of position\" (p.3-62) [Book silent on when the trailing starts: from entry]",
];
const CGC_BASIC: &[&str] = &[
    "F|Close Gap CPR up (CGCUP, p.3-11, 3-13): LOW[-1] < LOW[-2]; LOW > CLOSE[-1]; CLOSE[-1] < CLOSE[-2]; CLOSE > HIGH[-1]. Down (p.3-12): HIGH[-1] > HIGH[-2]; HIGH < CLOSE[-1]; CLOSE < LOW[-1]; CLOSE[-1] > CLOSE[-2]. No SD:5 and no GTI filter (the \"basic\" pattern).",
    "E|\"The basic strategy is to buy the next day's open and use an ops below the low of day 2.\" (p.3-11); \"sell short the next day's open and use an ops above the high of day 2\" (p.3-12). Stop one tick beyond day 2's extreme [Book silent on the offset; as the SD:5 / GTI cards].",
    "X|[Declared adaptation, #339] The basic page prints no exit. Coded: the book's general GTI trailing ops on the whole position from entry (\"as soon as a GTI bottom is registered that is higher than our ops we move our stop to one point below the GTI bottom\", p.4-18), as the printed exits of the same patterns end in it. No profit target is invented.",
];
const RGP_BASIC: &[&str] = &[
    "F|Reversal gap up (REVGAPUP, p.3-29, 3-30): CLOSE[-1] < CLOSE[-2]; LOW > HIGH[-1]; CLOSE > (HIGH+LOW)/2; CLOSE > CLOSE[-2]; CLOSE > CLOSE[-3]; mirror for the reversal gap down. \"This pattern does not have to occur off of a swing low to be valid.\" No SD:5 and no GTI filter.",
    "E|\"BASIC STRATEGY: Normally we buy on the next day's open and use an ops below the last swing low.\" (p.3-29) Stop one tick below the last confirmed pivot low (mirror: above the last pivot high).",
    "X|[Declared adaptation, #339] No exit printed on the basic page. Coded: the GTI trailing ops from entry on the whole position (p.4-18), as the printed RGP exit of p.3-39 (\"Exit on trailing stop technique\").",
];
const OUT_BASIC: &[&str] = &[
    "F|Outside day up (p.3-42): HIGH > HIGH[-1]; LOW < LOW[-1]; CLOSE > CLOSE[-1]. Down (p.3-43): the same range test with CLOSE < CLOSE[-1]. No stochastic divergence and no GTI filter (the \"basic\" pattern).",
    "E|\"Buy on a stop one tick above the high of the outside day, with an ops one point below the low of the outside day.\" (p.3-42); \"Sell short on a stop one tick below the low of the outside day, and use an ops one point above the high of the outside day\" (p.3-43). \"One point\" = 2% of the level (\"one point (2%)\", p.4-18; R4 #380), rounded to the tick. [The book does not say how long the order works; we use the next day only]",
    "X|[Declared adaptation, #339] No exit printed on the basic pages. Coded: the GTI trailing ops from entry on the whole position (p.4-18), as the printed exits of the outside-day cards end in it (p.3-50, 3-51); no SD half exit (that is the divergence card).",
];
const GTI_NOTE: &str = "GTI (revised two-day Gann Trend Indicator, p.4-1..4-18), as coded: two closes in a row against the trend start a counter-move, measured from the first of those two days (\"lowest low since the two days in a row decline began\", p.4-2; p.4-7 says \"highest price since the rally began\" and counts the whole counter-move as \"only one rally\" in the revised GTI; option gti_second=1: from the second, the paragraph of p.4-2); in an up trend the counter-move's lowest low is registered as a GTI bottom once the price makes a new high above the leg's high by \"one point (2%)\" (p.4-18; p.gti_pct), and the trend turns down when the last GTI bottom is penetrated by the same amount (mirror for down trends; a trend change registers the old leg's extreme). The first two-day move starts the GTI. Stops: \"one point\" = pt_pct = 2% of the level it is applied to (\"one point (2%)\", p.4-18; R4 #380, unscaled: 1 price unit at a price of 50), rounded to the tick, one tick = 0.01 (0.05 for NSE indices). Same-bar entry and stop: stop assumed hit. The book's statistics count patterns reaching an objective / 3x risk, not this exact exit, so there is no trade list to reproduce. Book: stocks and futures; run on the indices (vault convention).";

// ------------------------------------------------------------------ catalogue

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, group, dir, status, series: &'static [&'static str], rules, notes, claim| StrategyDef {
        id, name, group, session: 0, dir, status, needs_volume: false, needs_vix: false, needs_series: series, book: BOOK, rules, notes, claim,
    };
    let nd = |id, name, group, why, rules: &'static [&'static str], notes, claim| d(id, name, group, "Long", Status::NeedsData(why), &[], rules, notes, claim);
    let nt = |id, name, group, dir, why, rules: &'static [&'static str], notes, claim| d(id, name, group, dir, Status::NotTestable(why), &[], rules, notes, claim);
    use Status::*;
    vec![
        // ---- Timing models: price / breadth (Live)
        d("mbsot_zweig4", "Zweig 4% weekly momentum model", "Timing models · Breadth & momentum", "Long", Live, &[], ZWEIG4,
          "Book index: Value Line Composite (cash) weekly, 1962-; also quoted on the Nasdaq. The vault has no Value Line index: run on SPX/NDX/DJI or NIFTY 50 (instrument swap, 4% kept).",
          claim("", "48%", "", "invested 32% (p.25)", "Value Line 1962-: 10.3% compound vs 10.4% S&P (p.25) / same GPA as BH with 1/3 the drawdown (p.19); Nasdaq 1963-: 18.2% vs 10.3%, max DD < 18%")),
        d("mbsot_renshaw_thrust", "Renshaw thrust (S&P +2.75% and 70% of NYSE issues advancing) · NYSE breadth", "Timing models · Breadth & momentum", "Long", Live, NYSE_ADU, RENSHAW,
          "Book: S&P since 1953. Vault: NYSE breadth 1965-2020 on SPX/SPY/DJI.", claim("20 since 1953", "", "+23% average gain", "", "S&P 1953-1995 (Timing Models - 19)")),
        d("mbsot_renshaw_thrust_nse", "Renshaw thrust · NSE breadth (India)", "Timing models · Breadth & momentum", "Long", Live, NSE_ADU, RENSHAW,
          "India mapping: NIFTY's own 2.75% day and NSE advances / (advances + declines + unchanged) >= 70% (extra_data/india/NSE_ADV_DEC.csv, 1999-).", None),
        d("mbsot_mcclellan", "McClellan Oscillator zero-cross system · NYSE breadth", "Timing models · Breadth & momentum", "Long", Live, NYSE_AD, MCCLELLAN,
          "Book table (DJIA points, 1932-1992; p.20): 1971-78 164 trades 40% winners, 1978-92 303 trades 44%. Run on DJI (1970-) / SPX for the comparison.",
          claim("303 (1978-92)", "44% (1978-92)", "+3,512 DJIA points 1978-92", "", "DJIA 1932-1992 table (Timing Models - 20)")),
        d("mbsot_mcclellan_nse", "McClellan Oscillator zero-cross system · NSE breadth (India)", "Timing models · Breadth & momentum", "Long", Live, NSE_AD, MCCLELLAN,
          "India mapping: NSE advances - declines.", None),
        d("mbsot_appel_impulse", "Appel's Impulse Signals · NYSE breadth", "Timing models · Breadth & momentum", "Long", Live, NYSE_AD, APPEL_IMP,
          "Book: NYSE / S&P since 1970.", claim("", "68%", "", "invested 11%", "NYSE since 1970; S&P +42.3% a.r. while invested (Timing Models - 21)")),
        d("mbsot_appel_impulse_nse", "Appel's Impulse Signals · NSE breadth (India)", "Timing models · Breadth & momentum", "Long", Live, NSE_AD, APPEL_IMP,
          "India mapping: NSE advances - declines; levels kept (NSE lists a similar number of issues to the NYSE of the 1970s-90s).", None),
        d("mbsot_appel_mcclellan", "Appel's McClellan Osc (cumulative A-D line, +1000 / +450)", "Timing models · Breadth & momentum", "Long", Live, NYSE_AD, APPEL_MCC,
          "Book: NYSE since 1971. Differs from apmacd_ad_stay (Appel's own +450 stay-in rule) by the +1000 entry and the 3/4% price condition.",
          claim("", "64%", "+154 NYSE points", "", "NYSE since 1971, DD 3.5%, S&P +25% a.r. while invested (Timing Models - 21)")),
        d("mbsot_appel_mcclellan_nse", "Appel's McClellan Osc · NSE breadth (India)", "Timing models · Breadth & momentum", "Long", Live, NSE_AD, APPEL_MCC, "India mapping: NSE advances - declines.", None),
        d("mbsot_appel_combo", "Appel's Combo Exit (Impulse entry, McClellan exit) · NYSE breadth", "Timing models · Breadth & momentum", "Long", Live, NYSE_AD, APPEL_COMBO,
          "Book: NYSE since 1971.", claim("", "73%", "+171 NYSE points", "invested 23%", "NYSE since 1971, DD 5.2%, S&P +39.8% a.r. while invested (Timing Models - 22)")),
        d("mbsot_appel_combo_nse", "Appel's Combo Exit · NSE breadth (India)", "Timing models · Breadth & momentum", "Long", Live, NSE_AD, APPEL_COMBO, "India mapping: NSE advances - declines.", None),
        // ---- Pattern recognition with complete exits (Live)
        d("mbsot_cgc_sd_gti_up", "CGC up, SD:5 < 30 on swing low day, GTI trend up", "Pattern recognition · Close Gap CPR", "Long", Live, &[], CGC_UP, GTI_NOTE,
          claim("774 up patterns", "74% profitable", "72% reached objective", "", "Statistical results p.3-22 (stocks and futures, pattern counts not trades)")),
        d("mbsot_cgc_sd_gti_dn", "CGC down, SD:5 > 70 on swing high day, GTI trend down", "Pattern recognition · Close Gap CPR", "Short", Live, &[], CGC_DN, GTI_NOTE,
          claim("526 down patterns", "77% profitable", "73% reached objective", "", "Statistical results p.3-22")),
        d("mbsot_rgp_sd_up", "Reversal gap up when prior day's SD:5 < 30", "Pattern recognition · Reversal gaps", "Long", Live, &[], RGP_UP, GTI_NOTE,
          claim("290 up patterns", "64% profitable", "64% reached objective", "", "Statistical results p.3-38")),
        d("mbsot_rgp_sd_dn", "Reversal gap down when prior day's SD:5 > 70", "Pattern recognition · Reversal gaps", "Short", Live, &[], RGP_DN, GTI_NOTE,
          claim("271 down patterns", "62% profitable", "62% reached objective", "", "Statistical results p.3-38")),
        d("mbsot_rgp_sd_gti_up", "RGP up with SD:5 < 30 and GTI trend up", "Pattern recognition · Reversal gaps", "Long", Live, &[], RGP_GTI_UP, GTI_NOTE,
          claim("127 up patterns", "73% profitable", "68% returned 3x risk", "", "Statistical results p.3-41")),
        d("mbsot_rgp_sd_gti_dn", "RGP down with SD:5 > 70 and GTI trend down", "Pattern recognition · Reversal gaps", "Short", Live, &[], RGP_GTI_DN, GTI_NOTE,
          claim("98 down patterns", "75% profitable", "64% returned 3x risk", "", "Statistical results p.3-41")),
        d("mbsot_outside_sd_gti_up", "Outside day up with stochastic divergence and GTI trend up", "Pattern recognition · Outside days", "Long", Live, &[], OUT_UP, GTI_NOTE,
          claim("468 up patterns", "65% profitable", "65% reached objective", "", "Statistical results p.3-52")),
        d("mbsot_outside_sd_gti_dn", "Outside day down with stochastic divergence and GTI trend down", "Pattern recognition · Outside days", "Short", Live, &[], OUT_DN, GTI_NOTE,
          claim("315 down patterns", "67% profitable", "67% reached objective", "", "Statistical results p.3-52")),
        d("mbsot_inside_sd_up", "Inside day low upward breakout with SD:5 divergence", "Pattern recognition · Inside days", "Long", Live, &[], IN_UP, GTI_NOTE,
          claim("2292 up patterns", "59% profitable", "59% reached objective", "", "Statistical results p.3-63")),
        d("mbsot_inside_sd_dn", "Inside day high downward breakout with SD:5 divergence", "Pattern recognition · Inside days", "Short", Live, &[], IN_DN, GTI_NOTE,
          claim("1671 down patterns", "58% profitable", "58% reached objective", "", "Statistical results p.3-63")),
        // ---- Pattern recognition: no exit / judgement (NotTestable)
        nt("mbsot_key_island", "Key island reversal (reaction) low / high", "Pattern recognition · Key island reversals", "Long/Short",
           "no exit rule: only the entry (open of day 4) and the stop are given; the statistics count patterns returning 3x risk; the reaction checklist (\"major trend is up\", rally of 20% \"in a stochastic or major pivot cycle\") is judged on the chart",
           &["F|\"Day 2's high is < day 1's low and day 3's low. Pattern is completed on day 3.\" (p.3-4)",
             "E|\"Buy on open of day 4 with a stop loss one point below day 2's low.\" (p.3-4); mirror \"Sell on the open of day 4 with a stop-loss 1 point above day 2's high\" (p.3-6)"],
           "", claim("126 patterns", "82% profitable", "71% returned 3x risk", "", "Statistical results p.3-10")),
        d("mbsot_cgc_basic", "Close Gap CPR up / down (basic)", "Pattern recognition · Close Gap CPR", "Long/Short", Live, &[], CGC_BASIC, GTI_NOTE,
          None),
        d("mbsot_rgp_basic", "Reversal gap up / down (basic)", "Pattern recognition · Reversal gaps", "Long/Short", Live, &[], RGP_BASIC, GTI_NOTE,
          None),
        d("mbsot_outside_basic", "Outside day up / down (basic)", "Pattern recognition · Outside days", "Long/Short", Live, &[], OUT_BASIC, GTI_NOTE,
          None),
        nt("mbsot_outside_sd_gti52", "Outside day + stochastic divergence + GTI trend + < 52% retracement of the previous stochastic rally", "Pattern recognition · Outside days", "Long/Short",
           "the 52% retracement is measured from the previous stochastic rally's A-B points chosen on the chart; the stochastic-cycle highs/lows depend on the previous cycle (p.1-5, 1-6) and no code is given",
           &["F|\"The reaction leading to the outside day up potential low must correct less than 52% of the previous up move.\" (p.3-53)", "E|\"Same as previous outside day strategy\" (p.3-54)"],
           "", claim("342 patterns", "72% profitable", "65% returned 3x risk", "", "p.3-55")),
        nt("mbsot_inside_basic", "Inside day low upward / high downward breakout (basic)", "Pattern recognition · Inside days", "Long/Short",
           "no exit rule (stop entry and ops only, p.3-56, 3-57)",
           &["E|\"Buy on a stop one tick above the high of the day prior to the inside day with an ops one point below the low of the day prior to the inside day\" (p.3-56)"], "", None),
        nt("mbsot_tbblbg_defs", "Breakaway gaps, breaklaps and thrust breakouts (TBBLBG)", "Pattern recognition · Breakouts", "Long/Short",
           "definitions only (no order, stop or exit attached); breakouts need judged congestion / resistance levels",
           &["F|\"A thrust up is simply a day in which the range is two or more times the average range of the last 20 days, the volume is higher than the volume of the prior day, and the close is in the top third of the range.\" (p.3-71)",
             "F|\"A 'congestion area' occurs any time prices are confined to a range that is within 1.62 times the average range of the last 20 days for 10 days or more\" (p.3-67)"], "", None),
        nt("mbsot_tr_breakout_accum", "Trading range bottom / top with accumulation indicator prior breakout and TBBLBG", "Pattern recognition · Breakouts", "Long/Short",
           "no exit rule (entry at the open after the TBBLBG and an ops below congestion only, p.3-83, 3-84)",
           &["E|\"Buy on open following tbblbg and use ops 3 points below congestion high or ops below congestion support, whichever gives the trade less risk.\" (p.3-83)"],
           "", claim("214 patterns", "71% profitable", "61% returned 3x risk", "", "p.3-85")),
        nt("mbsot_major_swing_db", "Major swing double / triple bottoms and tops with accumulation breakout on TBBLBG", "Pattern recognition · Swing patterns", "Long/Short",
           "only a stop and a \"minimum objective\" are given (no rule for when to exit at or after the objective); major swings and accumulation breakouts are judged on the chart",
           &["E|\"Buy on next day's open with ops below D or 3 points below C, whichever gives the trade lower risk. Minimum objective is the distance from B to C projected above C.\" (p.3-91)"],
           "", claim("140 patterns", "74% profitable", "66% reached objective", "", "p.3-93")),
        nt("mbsot_swing_breakout", "Short-term or major swing breakout / breakdown on TBBLBG with accumulation confirmation", "Pattern recognition · Swing patterns", "Long/Short",
           "exit depends on futures margin (\"When your open profit equals margin use a break even ops\", p.3-114) and an unspecified \"trailing ops technique\"; 3-of-4 accumulation confirmation judged",
           &["E|\"Buy on next day's open with ops below last swing low.\" (p.3-109)"], "", claim("412 patterns", "70% profitable", "64% returned 3x risk", "", "p.3-115")),
        nt("mbsot_sharp_reaction_tr", "2-3 day sharp reaction trading range after a prolonged runaway move", "Pattern recognition · Reaction patterns", "Long/Short",
           "\"prolonged runaway decline\" of six months or more and the \"several of the runaway characteristics\" are judged on the chart",
           &["E|\"Buy on next open with an ops below the last swing low. Use long-term GTI trailing ops\" (p.3-101)"], "", claim("173 patterns", "77% profitable", "65% returned 3x risk", "", "p.3-103")),
        nt("mbsot_remaining_patterns", "N corrections, dynamite trading ranges, GTI 7-14 day reaction ranges, volume-leads-price, CGC/inside day with accumulation divergence", "Pattern recognition · Remaining", "Long/Short",
           "not coded in this pass: each needs the swing-chart letter points (A-F), congestion ranges and four accumulation indicators (OBV, VOLAC and SWAD need volume) - listed as remaining in library/mbsot/README.md",
           &["F|p.3-23..3-27, 3-56..3-66 (accumulation variants), 3-74..3-80 (GTI 7-14 day TR, Compu-Trac code TR714), 3-96..3-100 (N corrections), 3-116..3-119 (dynamite TR), 3-120..3-123 (volume leads price)"],
           "", None),
        // ---- Timing models without an exit
        nt("mbsot_zweig_91", "Zweig 9/1 and double 9/1 up-volume days", "Timing models · Breadth & momentum", "Long",
           "no exit: the book only reports prices 2, 3 and 12 months later (\"61% of the time a 9/1 is followed by an average 4.1% higher prices in 2 months\")",
           &["F|\"A 9/1 occurs when up volume/(up volume + down volume) = 90% or >.\" A double 9/1 is \"two 9/1's which occur within 3 months of each other\" (Timing Models - 18)"],
           "", claim("12 double 9/1 signals", "11 of 12 up a year later", "+18.6% a year later", "", "since 1965 (Timing Models - 18)")),
        nt("mbsot_ten_day_ad", "Ten day A/D ratio", "Timing models · Breadth & momentum", "Long",
           "no exit and the threshold is garbled (\"This gets bullish on moves over 2.71% of the time...\"); only 3- and 6-month forward averages are given",
           &["F|\"Ten day A/D ratio. This gets bullish on moves over 2.71% of the time the market is higher by an average of 5.2% 3 months later\" (Timing Models - 19)"], "", None),
        nt("mbsot_tdom_seasonal", "Larry Williams day-of-month S&P and T-bond futures trades", "Timing models · Seasonality", "Long/Short",
           "entry time on the date and exit time are not stated, and the $2,000 target / $2,500 ops are fixed dollar amounts on the S&P and T-bond futures (those futures are held now; the card is not coded)",
           &["E|\"S&P FUTURES BUY DATES AND RULES: 1st, 28th - exit next day or $2,000 profit. 5th, 26th - exit in four days or $2,000 profit. 29th - exit in 6 days or $2,000 profit.\" (Timing Models - 7)",
             "E|\"S&P FUTURES SELL DATES AND RULES: 2nd - exit in six days or $2,000 profit. 13th - exit in four days or $2,000 profit.\"; \"All trades assume a $2,500 ops.\" (Timing Models - 7)"],
           "", claim("", "81%", "$202,000 total", "", "S&P and T-bond futures, last 10 years (Timing Models - 7)")),
        nt("mbsot_killer_sp", "Larry Williams 'Killer' S&P day-of-week gap system", "Timing models · Futures only system", "Long/Short",
           "S&P futures system in futures points ($3,500 / $2,500 stops) and the System Writer listing is partly illegible in the scan (several gap multipliers cannot be read)",
           &["E|\"take 40% of any gap over 200 points in the S&P and add it to the open for a buy stop, and subtract it from the open for a sell stop ... use a $3,500 stop loss for longs, and a $2,500 stop loss for shorts. Exit on the first profitable open.\" (Timing Models - 28)"],
           "Larry Williams' system reprinted in the workbook; S&P 6/92 printout: 157 trades, 92%, $1,097 average (Timing Models - 29).", claim("157", "92%", "$1,097", "1 bar (winners)", "S&P 500 futures to 6/92 (Timing Models - 29)")),
        // ---- Timing models needing data the vault lacks
        d("mbsot_yield_curve", "Yield curve 1.10 / 1.05 (long government bond yield / T-bill rate)", "Timing models · Monetary", "Long", Live, &["BOU_YC"],
          &["E|\"Use monthly average long-term government bond yield / 91 day T-bill rate\"; \"Buy when yield curve climbs to 1.10\" (Timing Models - 2)",
            "X|\"sell when yield curve drops to 1.05.\" (Timing Models - 2)"],
          "UNVERIFIED. The page prints 14.8% a year against 10.7% for buy and hold on the S&P since 1947, without costs or the treatment of cash and dividends; not reproduced (the S&P held here starts in 1983). Price only, out of the market earns nothing. Stated by the page: monthly averages (\"Use monthly average long-term government bond yield / 91 day T-bill rate\"). Yields are FRED LTGOVTBD and TB3MS as revised today; orders fill at the next open. Unstated choices: (1) \"climbs to 1.10\" and \"drops to 1.05\" are read as levels, so a run starting with the ratio at 1.10 or more starts invested; (2) a month is first used on the third weekday of the next month; (3) the long-term government series ends in June 2000, the 20-year constant-maturity yield (GS20) is used after it.",
          claim("", "", "", "", "since 1947: 14.8% GPA vs 10.7% BH")),
        d("mbsot_simple_prime", "Simple prime rate method (2% fall / 4% rise over 2 months)", "Timing models · Monetary", "Long", Live, &["BOU_PRIME"],
          &["E|\"Buy when PR declines by 2% (of its level, not 2 percentage points) over a 2 month period\" (Timing Models - 3)",
            "X|\"Sell when PR increases 4% of its level over 2 month period.\" (Timing Models - 3)"],
          "UNVERIFIED. The page prints a 13% gain per annum since 1947 against 10.7% for buy and hold; not reproduced (the prime rate held here starts in 1955 and the S&P in 1983). Price only, out of the market earns nothing. The page states the sizes of the moves (\"declines by 2% (of its level, not 2 percentage points)\", \"increases 4% of its level\"); exactly 2% or 4% counts. Orders fill at the next open. Unstated choices: (1) the change is tested every day, not between month-end readings; (2) the rate of two months ago is the one already released on the same date two calendar months earlier; (3) a rate dated day t is first used at the close of the next weekday; (4) flat until the first buy signal.",
          claim("", "", "", "", "since 1947: 13% GPA vs 10.7% BH")),
        nt("mbsot_fed_indicator", "Zweig Fed indicator (discount rate points)", "Timing models · Monetary", "Long",
           "held: seven choices are open, more than the four allowed: what to do at +1; how 'first cut in two years' is measured; how 'rising' is measured; how the six and twelve months are counted; the position before the first +2; the rate used after the discount rate ended in 2003; and the sell level, which the workbook prints two ways (p.3 \"Sell 0 or <\", p.24 \"any total below zero\")",
           &["E|\"Buy Index values of +2 or >; Sell 0 or <.\" (Timing Models - 3)",
             "X|\"Optimally, buy signals are when the indicator score +2 and sell signals are any total below zero.\" (Timing Models - 24)"],
           "", claim("", "", "", "", "since 1954: 13.4% GPA vs 11.6% BH, invested 48%")),
        nt("mbsot_monetary_models", "Monetary gauges 1-5 and composite (Fed funds, note and bill yield changes, junk bond yield ratio, DJ20 bonds)", "Timing models · Monetary", "Long",
           "these six print only the S&P's return while the gauge sits in a zone, with no buy and sell rule. The other monetary rules of the section have their own cards: yield curve, Zweig prime rate (under Martin Zweig), simple prime rate. The Zweig Fed indicator is held on its own card",
           &["F|\"Junk Bond Yield Ratio. ... when ratio <1.13, SP -10% a.r.; when 1.13 to 1.15, SP +7.4% a.r.\" (Timing Models - 2)",
             "F|\"Composite of all above simple Monetary Conditions. When all the above are in bullish mode the market moved up at a 34% a.r.\" (Timing Models - 3)"],
           "", None),
        nd("mbsot_economic_models", "Economic gauges (zone returns, Pring torque, five-index composite)", "Timing models · Economic",
           "gauges 1-8, 10, 12 and 15 print only returns by zone; the Pring torque (13) prints no sell; the five-index composite (14) needs the purchasing managers' slower-deliveries series, which is not held or freely published. CPI fast / slow (9) is the card of The Hedge Fund Edge and installment debt (11) that of Martin Zweig",
           &["E|\"5 Index Composite ... Buy when composite +1 or >; Exit when composite -3 or <.\" (Timing Models - 6)",
             "F|\"Capacity Utilization. Since 1967 when 81 % or < , bonds +14.9% a.r., SP +19.3% a.r.\" (Timing Models - 4)"],
           "", claim("14 buys", "14 of 14", "", "", "five-index composite since 1953: 14.4% GPA vs 10.6% BH")),
        nd("mbsot_sentiment_models", "Sentiment models 1-8 (IPOs/secondaries, corporate net stock sales, household stock share, mutual fund sales, put/call, margin debt, sentiment adjusted for monetary conditions)", "Timing models · Sentiment",
           "IPO / secondary counts, flow-of-funds, mutual fund sales, put/call history, margin debt and Investors Intelligence are not held (T-note yields and the Value Line index are)",
           &["E|Sentiment adjusted for monetary conditions: 3/5-year T-note yield vs 26 weeks ago, Investors Intelligence bulls/(bulls+bears) bands, Value Line 4% weekly momentum; \"To buy wait for components 1 and 2 to occur and then buy if and when a momentum signal occurs; opposite to exit.\" (Timing Models - 17)"],
           "", claim("21 long entries", "20 of 21", "", "exposed 50%", "since 1968: 16.74% GPA vs 10.1% (Timing Models - 17)")),
        d("mbsot_nhnl_tbill", "NH NL T-bill dividend ratio model", "Timing models · Breadth & momentum", "Long", Live, &["NYSE_NEW_HIGHS", "NYSE_NEW_LOWS", "BOU_TB3M", "SHIL_DIV4Q"],
          &["E|\"Buy when NH > ((T X A) - B) X SUM and P > M.\" with NH, NL, SUM = 8-day averages of NYSE new highs, new lows and their sum, T = \"90 day T-bill yield/S&P dividend ratio\", A = 0.58, B = 0.79, M = 18-day average of the close (Timing Models - 20). Long at that close",
            "X|\"Exit when NL > ((T X (-C)) + D) X SUM and P < M.\" with C = 0.66, D = 2.13: to cash at that close"],
          "UNVERIFIED: the book prints \"16.1 % GPA versus 10.6% BH with statistical risk 30% less than BH\" with no period, instrument or cost; ours is price only (no dividends while long, no bill interest while out), so the yearly gain is not comparable. Unstated choices: (1) the 8-day and 18-day averages are simple; (2) the S&P dividend yield is the last published trailing 12-month dividend (Robert Shiller's series, a quarter's figure used from three months after its end) over that day's S&P close; (3) the T-bill yield is the 3-month discount rate (FRED DTB3), used only from the day after its publication on the next business day, so the close fill never uses a print not yet out; (4) \"new highs\" and \"new lows\" are Norgate's NYSE 52-week counts, which the page does not define (held to September 2020; results start in 1954). The exit needs NL above (2.13 - 0.66 T) of NH + NL, so it cannot fire while T, the bill yield divided by the dividend yield, is 1.71 or less: over 1954-2020 much of the time sits in two long trades (1954-1969 and from 2007), and the largest drawdown (57.8%) is no smaller than buy and hold's (56.8%), so the book's 30% lower risk is not reproduced.",
          claim("", "", "", "", "16.1% GPA vs 10.6% BH")),
        d("mbsot_trim_yield", "Arms Index (TRIM) 21/55 crossovers with T-bill / dividend yield ratio filter", "Timing models · Breadth & momentum", "Long", Live,
          &["NYSE_ADV_DEC.Advances", "NYSE_ADV_DEC.Declines", "NYSE_ADV_DEC.AdvVolume", "NYSE_ADV_DEC.DecVolume", "BOU_TB3M", "SHIL_DIV4Q"],
          &["E|\"using the crossovers of 21 m.a. and 55 m.a. for buys and sells\" of the Arms Index; \"Only take buy signals when the yield spread is 2 or <\" (Timing Models - 21): long at the close",
            "X|\"and only take sell/exits when the yield spread is > 2.\" To cash at the close of the opposite crossover"],
          "UNVERIFIED. The page prints, since 1982 in S&P futures, $192,312, 81% of trades profitable and a $25,000 drawdown; ours on the S&P 500 index 1982-1995 at $500 a point, price only and without costs, is 7 trades, all winners, $182,275 (drawdown not compared). Choose S&P 500 Index (Norgate $SPX): our run there covers 1965 to 2019-08-19 (the NYSE breadth volume of 2019-08-20 is blank); the SPX series gives 1983-2019. The unfiltered crossover the page calls 34% profitable is not reproduced (54% or 69% by direction). Unstated choices: (1) the \"yield ratio\" is the 90-day T-bill yield divided by the S&P dividend yield, as the same workbook defines T on p.20, although p.21 words it as a difference (option: the difference, 2 trades in 1982-1995); (2) the page gives no crossover direction: buy when the 21-day average of the Arms Index crosses above the 55-day, the direction nearer the printed figures (option: below); (3) both averages are simple; (4) the dividend yield is the last published trailing 12-month dividend (Robert Shiller's series, a quarter's figure used from three months after its end) over that day's S&P close. The bill rate is FRED DTB3, used only from the day after its publication on the next business day; \"sell/exits\" is taken as leaving the market, not selling short.",
          claim("", "81%", "$192,312 total", "", "S&P futures since 1982")),
        d("mbsot_appel_bottom_fisher", "Appel's bottom-fisher combo · NYSE new lows", "Timing models · Breadth & momentum", "Long", Live, NYSE_NL, &["E|\"1) Buy any close by NYSE cash below 24 previous closes, where no new low close was made in the prior three days and New Lows are < 50; or 2) Buy any close by NYSE cash below 49 previous closes, where no new low close was made in the prior three days and New Lows are <= 100.\" (Timing Models - 22)",
             "X|\"Exit on any NYSE cash close that is 1.5% or > below the highest close since entry.\" (p.22)"],
          "[R4 #343 unstated details, 4] (1) \"a new low close\" in the three-day clause is read as the same test as the branch's entry (a close below the previous 24, respectively 49, closes). (2) \"the prior three days\" are the three bars before the signal day. (3) The highest close since entry includes the entry close. (4) A day with no New Lows count is not an entry day (missing count blocks the entry). Fills at the close; one position at a time. New Lows = the day's count of issues at a new 52-week low (the levels 50 and 100 are issue counts, applied unchanged).  Book: NYSE cash since 1982 (S&P futures). Vault: Norgate #NYSELO (1932-2020-09-04) on US instruments. The book prints no per-trade statistics beyond the quoted summary. UNVERIFIED.",
          claim("", "79%", "$174,000 total", "", "S&P futures since 1982, DD $3,600")),
        d("mbsot_appel_bottom_fisher_nse", "Appel's bottom-fisher combo · NSE new lows (India)", "Timing models · Breadth & momentum", "Long", Live, NSE_NL, &["E|\"1) Buy any close by NYSE cash below 24 previous closes, where no new low close was made in the prior three days and New Lows are < 50; or 2) Buy any close by NYSE cash below 49 previous closes, where no new low close was made in the prior three days and New Lows are <= 100.\" (Timing Models - 22)",
             "X|\"Exit on any NYSE cash close that is 1.5% or > below the highest close since entry.\" (p.22)"],
          "[R4 #343 unstated details, 4] (1) \"a new low close\" in the three-day clause is read as the same test as the branch's entry (a close below the previous 24, respectively 49, closes). (2) \"the prior three days\" are the three bars before the signal day. (3) The highest close since entry includes the entry close. (4) A day with no New Lows count is not an entry day (missing count blocks the entry). Fills at the close; one position at a time. New Lows = the day's count of issues at a new 52-week low (the levels 50 and 100 are issue counts, applied unchanged).  [R4 #340 / #347 declared adaptation, UNVERIFIED] The twin counts the NSE stocks at a new adjusted 52-week low (extra_data/india NSE_NHNL.NL, 2019-10-16 on, with gaps: a run uses the longest stretch with no missing day) on Indian indices and stocks; the levels 50 and 100 are kept although the NSE universe is smaller than the NYSE. Measured firing rate, NSE vs NYSE: over the overlap (NSE run 2019-10-27..2020-09-04; NYSE 2019-10-16..2020-09-04) the NSE twin (NIFTY 50) makes 1 trade (1.2 a year, in the market 5.6% of days) and the NYSE original (SPX) none; the NYSE original over 1999-2020 makes 51 trades = 2.4 a year, in the market 11.4%; longest gap-free NSE stretch 2025-07-25..2026-11-17: 4 trades = 3.1 a year, in the market 11.7%. The rule fires rarely on both.", None),
        nd("mbsot_appel_total", "Appel Total Composite", "Timing models · Breadth & momentum",
           "held: the exit combination is unstated (R4 #343 count >= 5: which exit a bottom-fisher entry takes, precedence of simultaneous Impulse and bottom-fisher entries, the denominator of 2.5% of NYSE issues, whether the 1.5% trailing exit also covers Impulse entries, plus the three bottom-fisher details); the NYSE new highs / lows are held (Norgate #NYSEHI / #NYSELO)",
           &["E|\"Enter long on any Appel Impulse Signal or on any Appel bottom-fisher combo entry.\" (Timing Models - 22)",
             "X|McClellan exit if the osc went > +450 during the trade, else the Impulse exit, \"or 3) regardless of 1 and 2 prior, exit any time both NYSE New Highs and NYSE new lows exceed 2.5% of NYSE issues trades on the same day.\" (p.22)"],
           "", claim("", "65%", "", "invested < 45%", "since 1970: 17.2% GPA vs 11.2%, max DD 6.5%")),
        d("mbsot_renshaw_divcon", "Renshaw Div/Con: S&P dividend yield turns down from a high", "Timing models · Breadth & momentum", "Long", Live, &["BOU_TB3M", "SHIL_DIV4Q"],
          &["E|\"First smooth the weekly S&P dividend yield with a 2 week EMA - if the high of the EMA was 3.5% or >, and current EMA is .25 < peak and EMA of 25 weeks ago is also .25 < peak then Buy.\" (Timing Models - 19). Long at the next session's open",
            "X|\"Exit longs when the raw S&P dividend yield is 3% or less and the 90 day T-bill rate climbs to a 75 week high.\" (p.19): to cash at the next session's open"],
          DIVCON_NOTE, claim("12", "11 of 12", "", "", "since 1953: 17% GPA (buy and hold 10.6%), largest single loss 1%")),
        nd("mbsot_zweig_super", "Zweig Super Model, Vega timing system, Super Bull / Super Bear signals", "Timing models · Composite models",
           "the Super model (Fed indicator, prime rate, installment debt, Four Percent Model; buy at 6, sell at 3) is the same rule as the live Zweig card 'Super Model (Monetary Model + Four Percent Model)' and is run there; not run here: the DJ20 bond average (Vega) and PPI are not held (discount rate, reserve-requirement changes, prime rate, installment debt, Value Line and Shiller earnings are held)",
           &["E|Super model points: Fed indicator 4/2/1/0, prime rate 2/0, installment debt 2/0, 4% Value Line model 2/0; buy >= 6 points, sell <= 3 (Timing Models - 23..26)",
             "E|Vega: DJ20 bond average vs a year ago (6 points), prime rate 4, Value Line 4% 4 (sell on a 2% weekly decline); \"Buy signals: +8 Sell signals: +6 or lower\" (Timing Models - 27)"],
           "", claim("", "", "", "", "Super Model S&P since 1966: 14.6% vs 9.9%; Vega since 1962: 15% vs 10.9%")),
        nd("mbsot_bond_models", "Bond timing models (seasonals, economic gauges, 5-week sentiment, VAR7 bond system)", "Timing models · Bonds",
           "not held: Dow Jones 20 bond average and market sentiment polls (discount rate, Treasury and Moody's AAA yields, prime rate and CPI are held)",
           &["E|VAR7: six components (prime rate, discount rate, yield curve, real bond yields, short- and intermediate-term DJ20 bond momentum); \"When the sum of all these component inputs reaches +1 or > from below it, Buy Bonds. When the sum reaches -1 or < from above it, Exit Bonds\" (Timing Models - 34-35, summary)"],
           "", claim("", "87% of buys", "", "", "since 1952: 9.6% GPA, max DD 5.4% (Timing Models - 35)")),
        nd("mbsot_gold_models", "Gold stock timing models (K-ratio SD bands, GMI-bullion-Swiss franc momentum)", "Timing models · Gold",
           "Barron's Gold Mining Index and cash gold bullion are not held ($XAU is a different index; gold and Swiss franc futures are held)",
           &["E|\"Buy when the weekly GMI is 8% above a weekly GMI low; and the Swiss Franc (versus dollar) is above its 9 week m.a.; and gold bullion is higher than it was 26 weeks ago. Once long exit when the weekly GMI falls 8% or more from a prior weekly GMI close\" (Timing Models - 3, summary as in The Hedge Fund Edge p.312)"],
           "Same models as mbhfe_k_ratio / mbhfe_gmi_momentum.", None),
        nd("mbsot_stock_selection", "Runaway stocks with fuel: selection criteria, simple flag / reaction patterns and exits", "Vehicle selection",
           "stock universe with earnings, RS rank, institutional ownership, debt and rating-service data - not in the vault",
           &["F|Criteria for runaway up stocks with fuel 1-9 (consistent earnings growth, EPS and RS ranks > 80, not over-valued, low debt, institutional sponsorship < 30-40% ...) (Stock Selection - 18)",
             "X|When and how to take profits and exit positions, shorts 1-8 and longs 1-9 (stochastic cycle / GTI trailing stops, half profits at RSI(9) / accumulation divergences, RS < 60, P/E > 2x S&P ...) (Stock Selection - 27)"],
           "Same method as mbhfe_flag_breakout / mbhfe_ma200_reaction.", None),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "mbsot_yield_curve" => ("mbsot_curve", "Yield curve (Boucher)", "1.10 / 1.05"),
        "mbsot_simple_prime" => ("mbsot_prime", "Simple prime rate method", "2% / 4% over 2 months"),
        "mbsot_fed_indicator" => ("mbsot_fed", "Zweig Fed indicator", "Discount rate"),
        "mbsot_renshaw_divcon" => ("mbsot_divcon", "Renshaw Div/Con", "S&P dividend yield"),
        "mbsot_nhnl_tbill" => ("mbsot_nhnl", "NH NL T-bill dividend ratio model", "NYSE new highs / lows"),
        "mbsot_trim_yield" => ("mbsot_trim", "Arms Index crossovers with yield filter", "NYSE breadth"),
        "mbsot_zweig4" => ("mbsot_mom", "Boucher momentum models", "Zweig 4% weekly"),
        "mbsot_renshaw_thrust" => ("mbsot_renshaw", "Renshaw thrust", "NYSE breadth"),
        "mbsot_renshaw_thrust_nse" => ("mbsot_renshaw", "Renshaw thrust", "NSE breadth"),
        "mbsot_mcclellan" => ("mbsot_mcc", "McClellan zero-cross", "NYSE breadth"),
        "mbsot_mcclellan_nse" => ("mbsot_mcc", "McClellan zero-cross", "NSE breadth"),
        "mbsot_appel_impulse" => ("mbsot_appel", "Appel breadth models (Boucher)", "Impulse · NYSE"),
        "mbsot_appel_bottom_fisher" => ("mbsot_appel", "Appel breadth models (Boucher)", "Bottom fisher · NYSE"),
        "mbsot_appel_bottom_fisher_nse" => ("mbsot_appel", "Appel breadth models (Boucher)", "Bottom fisher · NSE"),
        "mbsot_appel_impulse_nse" => ("mbsot_appel", "Appel breadth models (Boucher)", "Impulse · NSE"),
        "mbsot_appel_mcclellan" => ("mbsot_appel", "Appel breadth models (Boucher)", "McClellan +1000 · NYSE"),
        "mbsot_appel_mcclellan_nse" => ("mbsot_appel", "Appel breadth models (Boucher)", "McClellan +1000 · NSE"),
        "mbsot_appel_combo" => ("mbsot_appel", "Appel breadth models (Boucher)", "Combo exit · NYSE"),
        "mbsot_appel_combo_nse" => ("mbsot_appel", "Appel breadth models (Boucher)", "Combo exit · NSE"),
        "mbsot_cgc_sd_gti_up" | "mbsot_cgc_sd_gti_dn" => ("mbsot_cgc", "Close Gap CPR + SD:5 + GTI", if id.ends_with("up") { "up" } else { "down" }),
        "mbsot_rgp_sd_up" | "mbsot_rgp_sd_dn" => ("mbsot_rgp", "Reversal gaps + SD:5", if id.ends_with("up") { "up" } else { "down" }),
        "mbsot_rgp_sd_gti_up" | "mbsot_rgp_sd_gti_dn" => ("mbsot_rgp", "Reversal gaps + SD:5", if id.ends_with("up") { "up + GTI trend" } else { "down + GTI trend" }),
        "mbsot_outside_sd_gti_up" | "mbsot_outside_sd_gti_dn" => ("mbsot_outside", "Outside day + SD divergence + GTI", if id.ends_with("up") { "up" } else { "down" }),
        "mbsot_cgc_basic" => ("mbsot_cgc", "Close Gap CPR + SD:5 + GTI", "basic, both directions"),
        "mbsot_rgp_basic" => ("mbsot_rgp", "Reversal gaps + SD:5", "basic, both directions"),
        "mbsot_outside_basic" => ("mbsot_outside", "Outside day + SD divergence + GTI", "basic, both directions"),
        "mbsot_inside_sd_up" | "mbsot_inside_sd_dn" => ("mbsot_inside", "Inside day + SD divergence", if id.ends_with("up") { "upward breakout" } else { "downward breakout" }),
        "mbsot_key_island" | "mbsot_outside_sd_gti52" | "mbsot_inside_basic" | "mbsot_tbblbg_defs"
        | "mbsot_tr_breakout_accum" | "mbsot_major_swing_db" | "mbsot_swing_breakout" | "mbsot_sharp_reaction_tr" | "mbsot_remaining_patterns" =>
            ("mbsot_patterns_nt", "Science of Trading patterns without a complete exit", "not testable"),
        "mbsot_zweig_91" | "mbsot_ten_day_ad" | "mbsot_tdom_seasonal" | "mbsot_killer_sp" => ("mbsot_timing_nt", "Science of Trading timing notes", "not testable"),
        _ if id.starts_with("mbsot_") => ("mbsot_macro", "Science of Trading macro / sentiment models", "needs data"),
        _ => return None,
    })
}

const PATTERNS: &[&str] = &["mbsot_cgc_sd_gti_up", "mbsot_cgc_sd_gti_dn", "mbsot_rgp_sd_up", "mbsot_rgp_sd_dn", "mbsot_rgp_sd_gti_up", "mbsot_rgp_sd_gti_dn",
    "mbsot_outside_sd_gti_up", "mbsot_outside_sd_gti_dn", "mbsot_inside_sd_up", "mbsot_inside_sd_dn",
    "mbsot_cgc_basic", "mbsot_rgp_basic", "mbsot_outside_basic"];

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let pat = |hi: f64, lo: f64| vec![
        p("gti_pct", "GTI: new high / low needed to register a swing or turn the trend, % (\"one point (2%)\")", 2.0, 0.5, 5.0, 0.25),
        p("pt_pct", "\"One point\" for stop offsets, % of the level it is applied to (\"one point (2%)\", p.4-18, R4 #380; unscaled: 1 price unit at a price of 50), rounded to the tick", 2.0, 0.0, 10.0, 0.25),
        p("sd_hi", "SD:5 overbought level", hi, 60.0, 90.0, 1.0),
        p("sd_lo", "SD:5 oversold level", lo, 10.0, 40.0, 1.0),
        p("gti_second", "GTI counter-move measured from: 0 = the first of the two closes (p.4-2, figure text); 1 = the second (p.4-2, paragraph)", 0.0, 0.0, 1.0, 1.0),
    ];
    Some(match id {
        "mbsot_yield_curve" => vec![p("inverted", "1 = buy only when the ratio has been under 1 (inverted curve) since the last buy (Navarro p.129)", 0.0, 0.0, 1.0, 1.0)],
        "mbsot_simple_prime" => vec![],
        "mbsot_nhnl_tbill" => vec![],
        "mbsot_renshaw_divcon" => vec![p("peak", "Peak: highest smoothed yield of the last N weeks (0 = since the last sale)", 52.0, 0.0, 156.0, 1.0)],
        "mbsot_trim_yield" => vec![p("below", "1 = buy when the 21-day average crosses below the 55-day (0 = above)", 0.0, 0.0, 1.0, 1.0),
            p("diff", "1 = filter on T-bill yield minus dividend yield, as p.21 words it (0 = the ratio)", 0.0, 0.0, 1.0, 1.0)],
        "mbsot_zweig4" => vec![p("pct", "Reversal % from the weekly trough / peak close", 4.0, 1.0, 20.0, 0.5),
            p("daily", "1 = daily chart bars instead of weekly closes (D050225 p.1390 and the 3-20 % ZigZag form p.1365)", 0.0, 0.0, 1.0, 1.0), p("short", "Also sell short on sell signals (1 = yes; not the book)", 0.0, 0.0, 1.0, 1.0),
            p("prev", "1 = 4% from the previous week's close (S&C 2010 bonus issue, 'The 4% Indicator Revisited', IWM long/short); 0 = from the trough/peak weekly close (book)", 0.0, 0.0, 1.0, 1.0)],
        "mbsot_renshaw_thrust" | "mbsot_renshaw_thrust_nse" => vec![
            p("rise", "Index one-day rise, %", 2.75, 1.0, 5.0, 0.25), p("adv", "Advancing issues % of issues traded", 70.0, 55.0, 85.0, 1.0),
            p("stop", "Open protective stop and trailing stop, %", 10.0, 3.0, 20.0, 1.0), p("trail_hi", "Trail from highs instead of closes (1 = yes; book silent)", 0.0, 0.0, 1.0, 1.0)],
        "mbsot_mcclellan" | "mbsot_mcclellan_nse" => vec![p("fast", "Fast EMA days", 19.0, 5.0, 30.0, 1.0), p("slow", "Slow EMA days", 39.0, 20.0, 80.0, 1.0),
            p("side", "1 = long only (the printed rule); 2 = long+short: sell short when the long exit fires, cover on the next buy signal (labelled option: the p.20 table fits it, R4 #259 (2))", 1.0, 1.0, 2.0, 1.0),
            p("turn", "0 = zero cross (this card); 1 = buy when the oscillator turns up between -100 and -70, sell when it turns down between +70 and +100 (MetaStock formula pack p.163-164); 2 = buy at -100 or less, sell at +100 or more (same pack, p.304)", 0.0, 0.0, 2.0, 1.0)],
        "mbsot_appel_impulse" | "mbsot_appel_impulse_nse" | "mbsot_appel_combo" | "mbsot_appel_combo_nse" | "mbsot_appel_mcclellan" | "mbsot_appel_mcclellan_nse" => vec![
            p("e15", "15-day EMA of A-D at or above", 300.0, 100.0, 600.0, 25.0), p("e8", "8-day EMA of A-D at or above", 400.0, 100.0, 800.0, 25.0),
            p("e6", "6-day EMA of A-D at or above", 500.0, 100.0, 1000.0, 25.0), p("drop", "Impulse exit: close down from the highest close, %", 1.5, 0.5, 5.0, 0.25),
            p("mcc_buy", "McClellan (A-D line) buy above", 1000.0, 300.0, 2000.0, 50.0), p("mcc_exit", "McClellan exit below", 450.0, 0.0, 1000.0, 50.0),
            p("mcc_drop", "McClellan exit: close down from the highest close, %", 0.75, 0.25, 3.0, 0.25)],
        "mbsot_appel_bottom_fisher" | "mbsot_appel_bottom_fisher_nse" => vec![
            p("n1", "Branch 1: close below the previous N closes", 24.0, 5.0, 60.0, 1.0), p("nl1", "Branch 1: New Lows below", 50.0, 1.0, 500.0, 5.0),
            p("n2", "Branch 2: close below the previous N closes", 49.0, 10.0, 120.0, 1.0), p("nl2", "Branch 2: New Lows at most", 100.0, 1.0, 500.0, 5.0),
            p("drop", "Exit: close down from the highest close since entry, %", 1.5, 0.5, 5.0, 0.25)],
        "mbsot_cgc_sd_gti_up" | "mbsot_cgc_sd_gti_dn" | "mbsot_rgp_sd_up" | "mbsot_rgp_sd_dn" | "mbsot_rgp_sd_gti_up" | "mbsot_rgp_sd_gti_dn"
        => pat(70.0, 30.0),
        "mbsot_outside_sd_gti_up" | "mbsot_outside_sd_gti_dn" => { let mut v = pat(70.0, 30.0);
            v.push(p("day_before", "SD:5 divergence on: 0 = the outside day itself (text p.3-46, 3-47, 3-50); 1 = the day before it (a reading of the Compu-Trac code p.3-48)", 0.0, 0.0, 1.0, 1.0)); v }
        "mbsot_inside_sd_up" | "mbsot_inside_sd_dn" => { let mut v = pat(70.0, 30.0);
            v.push(p("equal", "Inside day: 0 = lower high and higher low (formula set IN_DY_SD, p.3-58); 1 = equal also counts (text p.3-56)", 0.0, 0.0, 1.0, 1.0)); v }
        "mbsot_cgc_basic" | "mbsot_rgp_basic" | "mbsot_outside_basic" => { let mut v = vec![
            p("gti_pct", "GTI: new high / low needed to register a swing or turn the trend, % (\"one point (2%)\")", 2.0, 0.5, 5.0, 0.25),
            p("pt_pct", "\"One point\" for stop offsets, % of the level it is applied to (\"one point (2%)\", p.4-18, R4 #380), rounded to the tick", 2.0, 0.0, 10.0, 0.25),
            p("gti_second", "GTI counter-move measured from: 0 = the first of the two closes (p.4-2, figure text); 1 = the second (p.4-2, paragraph)", 0.0, 0.0, 1.0, 1.0),
            p("sd_hi", "unused by the basic cards (kept for the shared simulator)", 70.0, 60.0, 90.0, 1.0),
            p("sd_lo", "unused by the basic cards (kept for the shared simulator)", 30.0, 10.0, 40.0, 1.0)];
            if id == "mbsot_rgp_basic" { v.push(p("above_open", "1 = the close must also be above the open (below it for the gap down) (Jobman, Handbook of Technical Analysis pdf 79)", 0.0, 0.0, 1.0, 1.0)); }
            v }
        _ => return None,
    })
}

// ------------------------------------------------------------------ indicators

fn ema(v: &[f64], n: usize) -> Vec<f64> {
    let a = 2.0 / (n as f64 + 1.0);
    let mut out = vec![f64::NAN; v.len()];
    let mut e = f64::NAN;
    for i in 0..v.len() {
        if v[i].is_finite() {
            e = if e.is_finite() { e + a * (v[i] - e) } else { v[i] };
        }
        out[i] = e; // a day without breadth data leaves the average unchanged
    }
    out
}

/// Lane's slow %D (SD:5): 100 x sum3(C - LL5) / sum3(HH5 - LL5), averaged over 3 days (p.1-22).
pub fn sd5(h: &[f64], l: &[f64], c: &[f64]) -> Vec<f64> {
    let n = c.len();
    let (mut up, mut rg) = (vec![f64::NAN; n], vec![f64::NAN; n]);
    for i in 4..n {
        let hh = h[i - 4..=i].iter().cloned().fold(f64::MIN, f64::max);
        let ll = l[i - 4..=i].iter().cloned().fold(f64::MAX, f64::min);
        up[i] = c[i] - ll;
        rg[i] = hh - ll;
    }
    let mut d = vec![f64::NAN; n];
    for i in 6..n {
        let (u, r): (f64, f64) = (up[i - 2..=i].iter().sum(), rg[i - 2..=i].iter().sum());
        if r > 0.0 { d[i] = 100.0 * u / r }
    }
    let mut sd = vec![f64::NAN; n];
    for i in 8..n {
        sd[i] = (d[i - 2] + d[i - 1] + d[i]) / 3.0;
    }
    sd
}

/// Swing chart (p.3-86): returns the last confirmed pivot low and pivot high as of each bar (NaN before the first).
pub fn pivots(h: &[f64], l: &[f64]) -> (Vec<f64>, Vec<f64>) {
    let n = h.len();
    let (mut plo, mut phi) = (vec![f64::NAN; n], vec![f64::NAN; n]);
    let (mut up, mut x) = (true, 0usize);
    let (mut lo, mut hi) = (f64::NAN, f64::NAN);
    for i in 1..n {
        if up {
            if h[i] > h[x] { x = i } else if l[i] < l[x] { hi = h[x]; up = false; x = i }
        } else if l[i] < l[x] { x = i } else if h[i] > h[x] { lo = l[x]; up = true; x = i }
        plo[i] = lo;
        phi[i] = hi;
    }
    (plo, phi)
}

/// Revised two-day GTI (p.4-1..4-18). trend[i] after bar i (+1/-1/0); bot[i]/top[i] = value registered on bar i (NaN = none).
pub struct Gti { pub trend: Vec<i8>, pub bot: Vec<f64>, pub top: Vec<f64> }

/// `second`: the counter-move is measured from the second of the two closes (option); default from the first (p.4-2 figure, R4 #981).
pub fn gti(h: &[f64], l: &[f64], c: &[f64], pct: f64, second: bool) -> Gti {
    let n = c.len();
    let k = pct / 100.0;
    let mut g = Gti { trend: vec![0; n], bot: vec![f64::NAN; n], top: vec![f64::NAN; n] };
    let (mut t, mut ext, mut ext_i, mut corr, mut cext) = (0i8, f64::NAN, 0usize, false, f64::NAN);
    let (mut last_bot, mut last_top) = (f64::NAN, f64::NAN);
    for i in 2..n {
        let up2 = c[i] > c[i - 1] && c[i - 1] > c[i - 2];
        let dn2 = c[i] < c[i - 1] && c[i - 1] < c[i - 2];
        match t {
            0 => {
                if up2 {
                    t = 1; last_bot = l[i - 2].min(l[i - 1]); g.bot[i] = last_bot; ext = h[i]; ext_i = i;
                } else if dn2 {
                    t = -1; last_top = h[i - 2].max(h[i - 1]); g.top[i] = last_top; ext = l[i]; ext_i = i;
                }
            }
            1 => {
                if l[i] <= last_bot * (1.0 - k) {
                    // trend turns down: the leg's high is the GTI top
                    t = -1; last_top = ext; g.top[i] = ext; ext = l[i]; ext_i = i; corr = false;
                } else if corr {
                    cext = cext.min(l[i]);
                    if h[i] >= ext * (1.0 + k) {
                        last_bot = cext; g.bot[i] = cext; ext = h[i]; ext_i = i; corr = false;
                    }
                } else {
                    if h[i] > ext { ext = h[i]; ext_i = i }
                    if dn2 { corr = true; cext = lowest(&l[if second { i } else { i - 1 }..=i]) }
                }
            }
            _ => {
                if h[i] >= last_top * (1.0 + k) {
                    t = 1; last_bot = ext; g.bot[i] = ext; ext = h[i]; ext_i = i; corr = false;
                } else if corr {
                    cext = cext.max(h[i]);
                    if l[i] <= ext * (1.0 - k) {
                        last_top = cext; g.top[i] = cext; ext = l[i]; ext_i = i; corr = false;
                    }
                } else {
                    if l[i] < ext { ext = l[i]; ext_i = i }
                    if up2 { corr = true; cext = highest(&h[if second { i } else { i - 1 }..=i]) }
                }
            }
        }
        g.trend[i] = t;
    }
    g
}

// ------------------------------------------------------------------ pattern simulator

#[derive(Clone, Copy, PartialEq)]
enum Ent { Open, Stop(f64), Working { lv: f64, end: f64 } }
#[derive(Clone, Copy, PartialEq)]
enum Half { None, NextOpen, Close }

struct Plan {
    dir: f64,
    sig: usize,
    ent: Ent,
    stop: f64,
    half: Half,
    half_ge: bool,   // long trigger "70 or more" (true) vs "above 70" (false); shorts always "below 30"
    be: bool,        // break-even ops on the rest after the half exit
    trail_now: bool, // GTI trailing from entry (else only after the half exit)
}

/// One position: entry on bar sig+1, initial ops, optional half exit on an SD:5 reading, break-even, GTI trailing ops
/// (\"as soon as a GTI bottom is registered that is higher than our ops we move our stop to one point below\", p.4-18).
fn sim(x: &Ctx, sd: &[f64], g: &Gti, pl: &Plan, hi: f64, lo: f64, pt: f64, tick: f64, to: usize) -> Option<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut e = pl.sig + 1;
    if e > to { return None }
    let d = pl.dir;
    let px = match pl.ent {
        Ent::Open => o[e],
        Ent::Stop(lv) => {
            if d > 0.0 && h[e] >= lv { o[e].max(lv) } else if d < 0.0 && l[e] <= lv { o[e].min(lv) } else { return None }
        }
        Ent::Working { lv, end } => {
            e = working_fill(o, h, l, d, lv, end, e, to).ok()?;
            if d > 0.0 { o[e].max(lv) } else { o[e].min(lv) }
        }
    };
    let mut t = Trade { dir: d, legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: e, exit_px: f64::NAN, reason: String::new(),
        entry_kind: if pl.ent == Ent::Open { "open" } else { "stop" }, signal_i: pl.sig, open: false, exits: vec![] };
    let mut stop = pl.stop;
    let (mut half_done, mut half_pending, mut rest) = (false, false, 1.0);
    let hit = |v: f64, lvl: f64| if d > 0.0 { v <= lvl } else { v >= lvl };
    let tighter = |cand: f64, cur: f64| if d > 0.0 { cand > cur } else { cand < cur };
    let reg = |k: usize| if d > 0.0 { g.bot[k] } else { g.top[k] };
    let off = |v: f64| if d > 0.0 { v - pto(v, pt, tick) } else { v + pto(v, pt, tick) };
    for j in e..=to {
        let first = j == e;
        // a gap through the ops at the open fills at the open (the entry bar's open is the entry itself)
        if !(first && pl.ent == Ent::Open) && hit(o[j], stop) {
            t.exits.push((j, o[j], rest));
            t.reason = if half_done { "trailing / break-even ops (gap)".into() } else { "initial ops (gap)".into() };
            return Some(close_out(t, j));
        }
        if half_pending {
            t.exits.push((j, o[j], 0.5));
            rest = 0.5;
            half_pending = false;
            half_done = true;
        }
        if hit(if d > 0.0 { l[j] } else { h[j] }, stop) {
            let f = if d > 0.0 { o[j].min(stop) } else { o[j].max(stop) };
            // stop-entry bar: the ops was hit after the fill (conservative), so it fills at the stop;
            // an open entry already beyond the ops is stopped at that open
            let f = if first && pl.ent != Ent::Open { stop } else { f };
            t.exits.push((j, f, rest));
            t.reason = if half_done { "trailing / break-even ops".into() } else { "initial ops".into() };
            return Some(close_out(t, j));
        }
        if !half_done && !half_pending && pl.half != Half::None && sd[j].is_finite() {
            let trig = if d > 0.0 { if pl.half_ge { sd[j] >= hi } else { sd[j] > hi } } else { sd[j] < lo };
            if trig {
                if pl.half == Half::Close {
                    t.exits.push((j, c[j], 0.5));
                    rest = 0.5;
                    half_done = true;
                } else {
                    half_pending = true;
                }
            }
        }
        // ops for the next bar
        let was_trailing = pl.trail_now || (half_done && !(t.exits.last().map_or(false, |x| x.0 == j)));
        if pl.be && half_done && tighter(px, stop) { stop = px }
        if pl.trail_now || half_done {
            if !was_trailing {
                // trailing just began (\"thereafter\"): use the latest GTI bottom/top registered since entry
                if let Some(v) = (e..=j).rev().map(reg).find(|v| v.is_finite()) {
                    if tighter(off(v), stop) { stop = off(v) }
                }
            } else if reg(j).is_finite() && tighter(off(reg(j)), stop) {
                stop = off(reg(j));
            }
        }
    }
    t.exits.push((to, c[to], rest));
    t.reason = "open".into();
    t.open = true;
    Some(close_out(t, to))
}

/// R4 #968 (p.3-56/57): the stop order at `lv` works from bar `e` until it fills or the other band `end` is touched, which
/// ends the setup. A gap at the open decides first; a bar reaching both bands follows the shared daily-bar path.
/// Ok = the fill bar; Err = the bar that ended the setup (`to` if the order is still working).
fn working_fill(o: &[f64], h: &[f64], l: &[f64], d: f64, lv: f64, end: f64, e: usize, to: usize) -> Result<usize, usize> {
    use crate::connors::dm_ge;
    for j in e..=to {
        let (up, dn) = if d > 0.0 { (lv, end) } else { (end, lv) };
        let (hit_up, hit_dn) = (dm_ge(h[j], up, o[j]), dm_ge(dn, l[j], o[j]));
        let up_first = if dm_ge(o[j], up, o[j]) { true } else if dm_ge(dn, o[j], o[j]) { false }
            else if hit_up && hit_dn { crate::intraday_ep6::ts_high_first(o[j], h[j], l[j]) }
            else if hit_up || hit_dn { hit_up } else { continue };
        return if up_first == (d > 0.0) { Ok(j) } else { Err(j) };
    }
    Err(to)
}

fn close_out(mut t: Trade, j: usize) -> Trade {
    let w: f64 = t.exits.iter().map(|e| e.2).sum();
    t.exit_px = t.exits.iter().map(|e| e.1 * e.2).sum::<f64>() / w;
    t.exit_i = j;
    t.signal_i = j;
    if t.exits.len() == 1 { t.exits.clear() }
    t
}

fn lowest(v: &[f64]) -> f64 { v.iter().cloned().fold(f64::INFINITY, f64::min) }
fn highest(v: &[f64]) -> f64 { v.iter().cloned().fold(f64::NEG_INFINITY, f64::max) }

/// Pattern on bar i (the completion bar) -> trade plan, or None.
/// "One point" = pt_pct % of the level it is applied to (the book's "one point (2%)"), rounded to the tick.
fn pto(level: f64, pt_pct: f64, tick: f64) -> f64 { (level * pt_pct / 100.0 / tick).round() * tick }

fn pattern(id: &str, x: &Ctx, i: usize, sd: &[f64], g: &Gti, plo: &[f64], phi: &[f64], tick: f64, pt: f64, hi: f64, lo: f64, opt: bool) -> Option<Plan> {
    let (h, l, c) = (&x.h, &x.l, &x.c);
    if i < 12 { return None }
    let up = id.ends_with("_up");
    let f = |b: bool| if b { Some(()) } else { None };
    let plan = |dir, ent, stop, half, half_ge, be, trail_now| Plan { dir, sig: i, ent, stop, half, half_ge, be, trail_now };
    match id {
        "mbsot_cgc_sd_gti_up" => {
            f(l[i - 1] < l[i - 2] && l[i] > c[i - 1] && c[i - 1] < c[i - 2] && c[i] > h[i - 1] && sd[i - 1] < lo && g.trend[i] == 1)?;
            Some(plan(1.0, Ent::Open, l[i - 1] - tick, Half::NextOpen, true, true, false))
        }
        "mbsot_cgc_sd_gti_dn" => {
            f(h[i - 1] > h[i - 2] && h[i] < c[i - 1] && c[i] < l[i - 1] && c[i - 1] > c[i - 2] && sd[i - 1] > hi && g.trend[i] == -1)?;
            Some(plan(-1.0, Ent::Open, h[i - 1] + tick, Half::NextOpen, false, true, false))
        }
        "mbsot_rgp_sd_up" | "mbsot_rgp_sd_gti_up" => {
            let mid = (h[i] - l[i]) / 2.0 + l[i];
            f(c[i - 1] < c[i - 2] && l[i] > h[i - 1] && c[i] > c[i - 2] && c[i] > c[i - 3] && c[i] > mid && sd[i - 1] < lo && plo[i].is_finite())?;
            if id == "mbsot_rgp_sd_up" {
                Some(plan(1.0, Ent::Open, plo[i] - tick, Half::NextOpen, false, true, false))
            } else {
                f(g.trend[i] == 1)?;
                Some(plan(1.0, Ent::Open, plo[i] - tick, Half::None, false, false, true))
            }
        }
        "mbsot_rgp_sd_dn" | "mbsot_rgp_sd_gti_dn" => {
            let mid = (h[i] - l[i]) / 2.0 + l[i];
            f(c[i - 1] > c[i - 2] && h[i] < l[i - 1] && c[i] < c[i - 2] && c[i] < c[i - 3] && c[i] < mid && sd[i - 1] > hi && phi[i].is_finite())?;
            if id == "mbsot_rgp_sd_dn" {
                Some(plan(-1.0, Ent::Open, phi[i] + tick, Half::NextOpen, false, true, false))
            } else {
                f(g.trend[i] == -1)?;
                Some(plan(-1.0, Ent::Open, phi[i] + tick, Half::None, false, false, true))
            }
        }
        // basic cards (no SD:5, no GTI filter): entry as the SD / GTI cards, GTI trailing from entry on the whole position (declared adaptation)
        "mbsot_cgc_basic_up" => {
            f(l[i - 1] < l[i - 2] && l[i] > c[i - 1] && c[i - 1] < c[i - 2] && c[i] > h[i - 1])?;
            Some(plan(1.0, Ent::Open, l[i - 1] - tick, Half::None, false, false, true))
        }
        "mbsot_cgc_basic_dn" => {
            f(h[i - 1] > h[i - 2] && h[i] < c[i - 1] && c[i] < l[i - 1] && c[i - 1] > c[i - 2])?;
            Some(plan(-1.0, Ent::Open, h[i - 1] + tick, Half::None, false, false, true))
        }
        "mbsot_rgp_basic_up" => {
            let mid = (h[i] - l[i]) / 2.0 + l[i];
            f(c[i - 1] < c[i - 2] && l[i] > h[i - 1] && c[i] > c[i - 2] && c[i] > c[i - 3] && c[i] > mid && (!opt || c[i] > x.o[i]) && plo[i].is_finite())?;
            Some(plan(1.0, Ent::Open, plo[i] - tick, Half::None, false, false, true))
        }
        "mbsot_rgp_basic_dn" => {
            let mid = (h[i] - l[i]) / 2.0 + l[i];
            f(c[i - 1] > c[i - 2] && h[i] < l[i - 1] && c[i] < c[i - 2] && c[i] < c[i - 3] && c[i] < mid && (!opt || c[i] < x.o[i]) && phi[i].is_finite())?;
            Some(plan(-1.0, Ent::Open, phi[i] + tick, Half::None, false, false, true))
        }
        "mbsot_outside_basic_up" => {
            f(h[i] > h[i - 1] && l[i] < l[i - 1] && c[i] > c[i - 1])?;
            Some(plan(1.0, Ent::Stop(h[i] + tick), l[i] - pto(l[i], pt, tick), Half::None, false, false, true))
        }
        "mbsot_outside_basic_dn" => {
            f(h[i] > h[i - 1] && l[i] < l[i - 1] && c[i] < c[i - 1])?;
            Some(plan(-1.0, Ent::Stop(l[i] - tick), h[i] + pto(h[i], pt, tick), Half::None, false, false, true))
        }
        "mbsot_outside_sd_gti_up" | "mbsot_outside_sd_gti_dn" | "mbsot_inside_sd_up" | "mbsot_inside_sd_dn" => {
            // SD divergence against the 10 days before the tested day (N10). Outside cards: the outside day itself (R4 #981; opt = the day before,
            // the other reading of the code). Inside cards: the day before (p.3-61).
            let outside = id.starts_with("mbsot_outside");
            let y = if outside && !opt { i } else { i - 1 };
            let (w, ws) = (&l[y - 10..y], &sd[y - 10..y]);
            let (wh, wsh) = (&h[y - 10..y], &sd[y - 10..y]);
            // on the outside day "not lower" than the earlier readings, so an equal one counts (#924 tolerance)
            let eq_ok = y == i;
            let above = |a: f64, b: f64| if eq_ok { !crate::connors::dm_gt(b, a, 100.0) } else { a > b };
            let div_lo = sd[y].is_finite() && ws.iter().all(|v| v.is_finite()) && l[y] < lowest(w) && above(sd[y], lowest(ws));
            let div_hi = sd[y].is_finite() && wsh.iter().all(|v| v.is_finite()) && h[y] > highest(wh) && above(highest(wsh), sd[y]);
            if outside {
                let od = h[i] > h[i - 1] && l[i] < l[i - 1];
                if up {
                    f(od && c[i] > c[i - 1] && div_lo && g.trend[i] == 1)?;
                    Some(plan(1.0, Ent::Stop(h[i] + tick), l[i] - pto(l[i], pt, tick), Half::Close, false, false, true))
                } else {
                    f(od && c[i] < c[i - 1] && div_hi && g.trend[i] == -1)?;
                    Some(plan(-1.0, Ent::Stop(l[i] - tick), h[i] + pto(h[i], pt, tick), Half::Close, false, false, true))
                }
            } else {
                // IN_DY_SD (p.3-58) is strict; the text (p.3-56) and IDAY8 (p.3-59) allow equal: labelled option equal=1
                let id_ = if opt { h[i] <= h[i - 1] && l[i] >= l[i - 1] } else { h[i] < h[i - 1] && l[i] > l[i - 1] };
                if up {
                    f(id_ && div_lo)?;
                    Some(plan(1.0, Ent::Working { lv: h[i - 1] + tick, end: l[i - 1] - tick }, l[i - 1] - pto(l[i - 1], pt, tick), Half::Close, false, false, true))
                } else {
                    f(id_ && div_hi)?;
                    Some(plan(-1.0, Ent::Working { lv: l[i - 1] - tick, end: h[i - 1] + tick }, h[i - 1] + pto(h[i - 1], pt, tick), Half::Close, false, false, true))
                }
            }
        }
        _ => None,
    }
}

/// First date from which the series' opens are real (before it the file's open is about the previous close); measured on the vault index files, see kzsea.rs.
fn real_open_from(ticker: &str) -> Option<&'static str> { match ticker { "NIFTY 50" => Some("2011-01-01"), "NIFTYMIDCAP100" => Some("2013-04-01"), _ => None } }

fn run_patterns(id: &str, x: &Ctx, from: usize, to: usize, g_: &dyn Fn(&str) -> f64) -> Vec<Trade> {
    let (h, l, c) = (&x.h, &x.l, &x.c);
    let sd = sd5(h, l, c);
    let g = gti(h, l, c, g_("gti_pct"), g_("gti_second") >= 0.5);
    let (plo, phi) = pivots(h, l);
    let tick = if x.r.first().map_or(false, |r| r.ticker.starts_with("NIFTY")) { 0.05 } else { 0.01 };
    let (pt, hi, lo) = (g_("pt_pct"), g_("sd_hi"), g_("sd_lo"));
    let opt = (id.starts_with("mbsot_inside") && g_("equal") >= 0.5) || (id.starts_with("mbsot_outside_sd") && g_("day_before") >= 0.5) || (id == "mbsot_rgp_basic" && g_("above_open") >= 0.5);
    let cut = x.r.first().and_then(|r| real_open_from(&r.ticker)); // R4 #380: entries are next opens or stops read against the open; none before the series' real-open start
    let mut out = vec![];
    let mut i = from.max(12);
    while i < to {
        if cut.is_some_and(|c| x.r[i + 1].date.as_str() < c) { i += 1; continue; }
        let plan = if id.ends_with("_basic") {
            pattern(&format!("{id}_up"), x, i, &sd, &g, &plo, &phi, tick, pt, hi, lo, opt).or_else(|| pattern(&format!("{id}_dn"), x, i, &sd, &g, &plo, &phi, tick, pt, hi, lo, opt))
        } else { pattern(id, x, i, &sd, &g, &plo, &phi, tick, pt, hi, lo, opt) };
        if let Some(pl) = plan {
            // R4 #968 addendum 2: the older order holds, so no setup is read before the bar that ends it
            if let Ent::Working { lv, end } = pl.ent {
                if let Err(k) = working_fill(&x.o, h, l, pl.dir, lv, end, i + 1, to) { i = k; continue; }
            }
            if let Some(t) = sim(x, &sd, &g, &pl, hi, lo, pt, tick, to) {
                i = t.exit_i + 1;
                out.push(t);
                continue;
            }
        }
        i += 1;
    }
    out
}

// ------------------------------------------------------------------ timing models

fn mk(i: usize, px: f64) -> Trade {
    Trade { dir: 1.0, legs: vec![Leg { i, px, w: 1.0 }], exit_i: i, exit_px: f64::NAN, reason: String::new(), entry_kind: "close", signal_i: i, open: false, exits: vec![] }
}

fn finish(mut out: Vec<Trade>, cur: Option<Trade>, x: &Ctx, to: usize) -> Vec<Trade> {
    if let Some(mut t) = cur {
        (t.exit_i, t.exit_px, t.signal_i, t.reason, t.open) = (to, x.c[to], to, "open".into(), true);
        out.push(t);
    }
    out
}

/// Weekly closes: index of the last bar of each Monday-based calendar week.
pub(crate) fn week_ends(x: &Ctx) -> Vec<usize> {
    let day = |s: &str| -> i64 {
        let (y, m, d): (i64, i64, i64) = (s[0..4].parse().unwrap_or(0), s[5..7].parse().unwrap_or(1), s[8..10].parse().unwrap_or(1));
        let (y, m) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let doy = (153 * m + 2) / 5 + d - 1;
        era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468 // days since 1970-01-01 (a Thursday)
    };
    let wk: Vec<i64> = x.r.iter().map(|r| (day(&r.date) + 3).div_euclid(7)).collect();
    (0..wk.len()).filter(|&i| i + 1 == wk.len() || wk[i + 1] != wk[i]).collect()
}

fn zweig4(x: &Ctx, from: usize, to: usize, pct: f64, short: bool, prev: bool, daily: bool) -> Vec<Trade> {
    let c = &x.c;
    let k = pct / 100.0;
    let w: Vec<usize> = if daily { (0..c.len()).collect() } else { week_ends(x) }.into_iter().filter(|&i| i >= from && i <= to).collect();
    let (mut out, mut cur): (Vec<Trade>, Option<Trade>) = (vec![], None);
    let Some(&w0) = w.first() else { return out };
    let (mut state, mut ext) = (0i8, c[w0]); // 0 flat-after-sell (tracking trough), 1 long (tracking peak)
    let mut last = w0;
    for &i in &w[1..] {
        // option prev = 1 (S&C 2010 bonus issue, "The 4% Indicator Revisited"): measure from the previous week's close
        if prev { ext = c[last]; }
        last = i;
        if state == 1 {
            if c[i] <= ext * (1.0 - k) {
                let mut t = cur.take().unwrap();
                (t.exit_i, t.exit_px, t.signal_i, t.reason) = (i, c[i], i, format!("weekly close {pct}% below the peak weekly close"));
                out.push(t);
                state = 0;
                ext = c[i];
                if short { let mut s = mk(i, c[i]); s.dir = -1.0; cur = Some(s) }
            } else {
                ext = ext.max(c[i]);
            }
        } else if c[i] >= ext * (1.0 + k) {
            if let Some(mut s) = cur.take() {
                (s.exit_i, s.exit_px, s.signal_i, s.reason) = (i, c[i], i, format!("weekly close {pct}% above the trough weekly close"));
                out.push(s);
            }
            state = 1;
            ext = c[i];
            cur = Some(mk(i, c[i]));
        } else {
            ext = ext.min(c[i]);
        }
    }
    finish(out, cur, x, to)
}

fn renshaw(x: &Ctx, nse: bool, from: usize, to: usize, rise: f64, adv: f64, stp: f64, trail_hi: bool) -> Vec<Trade> {
    let s = if nse { NSE_ADU } else { NYSE_ADU };
    let (Some(a), Some(dd), Some(u)) = (x.series(s[0]), x.series(s[1]), x.series(s[2])) else { return vec![] };
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let k = stp / 100.0;
    let (mut out, mut cur): (Vec<Trade>, Option<Trade>) = (vec![], None);
    let mut top = 0.0;
    for i in from.max(1)..=to {
        if let Some(t) = cur.as_mut() {
            let stop = (t.legs[0].px * (1.0 - k)).max(top * (1.0 - k));
            if l[i] <= stop {
                (t.exit_i, t.exit_px, t.signal_i) = (i, o[i].min(stop), i);
                t.reason = "10% ops / trailing stop".into();
                out.push(cur.take().unwrap());
                continue;
            }
            top = top.max(if trail_hi { h[i] } else { c[i] });
            continue;
        }
        let tot = a[i] + dd[i] + u[i];
        if i < to && c[i] / c[i - 1] - 1.0 >= rise / 100.0 && tot > 0.0 && 100.0 * a[i] / tot >= adv {
            cur = Some(mk(i, c[i]));
            top = c[i];
        }
    }
    finish(out, cur, x, to)
}

/// Appel's bottom fisher (Boucher, Timing Models p.22): a close below the previous n closes with no such close in the three bars before
/// and the day's New Lows under a level, for n = 24 / 49; out on a close 1.5% below the highest close since entry (lane CV6 Q9).
fn bottom_fisher(x: &Ctx, nse: bool, from: usize, to: usize, g_: &dyn Fn(&str) -> f64) -> Vec<Trade> {
    let Some(nl) = x.series(if nse { NSE_NL[0] } else { NYSE_NL[0] }) else { return vec![] };
    let c = &x.c;
    let low_close = |i: usize, n: usize| i >= n && c[i] < c[i - n..i].iter().cloned().fold(f64::INFINITY, f64::min);
    let (n1, n2) = (g_("n1").round() as usize, g_("n2").round() as usize);
    let (l1, l2, drop) = (g_("nl1"), g_("nl2"), g_("drop") / 100.0);
    let fish = |i: usize, n: usize, ok: bool| ok && low_close(i, n) && (1..=3).all(|k| i >= k && !low_close(i - k, n));
    let (mut out, mut cur): (Vec<Trade>, Option<Trade>) = (vec![], None);
    let mut top = 0.0;
    for i in from..=to {
        if let Some(_) = cur.as_ref() {
            top = f64::max(top, c[i]);
            if c[i] <= top * (1.0 - drop) {
                let mut t = cur.take().unwrap();
                (t.exit_i, t.exit_px, t.signal_i, t.reason) = (i, c[i], i, "close 1.5% under the highest close since entry".into());
                out.push(t);
            }
            continue;
        }
        let ok = nl[i].is_finite();
        if i < to && ok && (fish(i, n1, nl[i] < l1) || fish(i, n2, nl[i] <= l2)) { cur = Some(mk(i, c[i])); top = c[i]; }
    }
    finish(out, cur, x, to)
}

/// Daily breadth models on closes. kind: 0 McClellan zero-cross, 1 Appel impulse, 2 Appel McClellan (A-D line), 3 combo.
fn breadth(x: &Ctx, nse: bool, kind: u8, from: usize, to: usize, g_: &dyn Fn(&str) -> f64) -> Vec<Trade> {
    let s = if nse { NSE_AD } else { NYSE_AD };
    let Some((past, ad)) = super::history(x, &[s[0], s[1]]) else { return vec![] }; // R4 #933
    let c = &x.c;
    let net: Vec<f64> = ad[0].iter().zip(&ad[1]).map(|(a, d)| a - d).collect();
    let (mut out, mut cur): (Vec<Trade>, Option<Trade>) = (vec![], None);
    if kind == 0 {
        let (f, sl) = (ema(&net, g_("fast").round() as usize), ema(&net, g_("slow").round() as usize));
        let osc: Vec<f64> = f.iter().zip(&sl).skip(past).map(|(a, b)| a - b).collect();
        // R4 #259 (2): side = 2 also sells short when the long exit fires and covers on the next buy signal (long+short; the p.20
        // table fits it, the printed text is long only). side = 1 (default) is the printed rule, unchanged.
        let ls = g_("side").round() as i64 == 2;
        // walked from the start like kinds 1-3 (R4 #930)
        for i in 2..=to {
            let (m0, m1) = ((osc[i] + osc[i - 1]) / 2.0, (osc[i - 1] + osc[i - 2]) / 2.0);
            let (mut up, mut dn) = (osc[i - 1] < 0.0 && osc[i] > 0.0, m1 >= 0.0 && m0 < 0.0);
            if g_("turn").round() == 1.0 {
                let (a, b, z) = (osc[i - 2], osc[i - 1], osc[i]);
                up = (-100.0..=-70.0).contains(&b) && b <= a && z > b;
                dn = (70.0..=100.0).contains(&b) && b >= a && z < b;
            } else if g_("turn").round() == 2.0 {
                (up, dn) = (osc[i] <= -100.0, osc[i] >= 100.0);
            }
            if let Some(dir) = cur.as_ref().map(|t| t.dir) {
                if (dir > 0.0 && dn) || (dir < 0.0 && up) {
                    let mut t = cur.take().unwrap();
                    t.reason = if g_("turn").round() == 2.0 { "oscillator reached the opposite 100 level" } else if g_("turn").round() == 1.0 { "oscillator turned in the opposite band" } else if dir > 0.0 { "2-day MA of the oscillator dropped below 0" } else { "oscillator crossed above 0 (short covered)" }.into();
                    (t.exit_i, t.exit_px, t.signal_i) = (i, c[i], i);
                    out.push(t);
                    if !ls { continue }
                } else { continue }
            }
            if i < to && up {
                cur = Some(mk(i, c[i]));
            } else if i < to && ls && dn {
                let mut t = mk(i, c[i]);
                t.dir = -1.0;
                cur = Some(t);
            }
        }
        let mut out = finish(out, cur, x, to);
        out.retain(|t| t.legs[0].i >= from);
        return out;
    }
    let (e6, e8, e15) = (ema(&net, 6), ema(&net, 8), ema(&net, 15));
    let mut cum = vec![f64::NAN; net.len()];
    let mut run = 0.0;
    let mut seen = false;
    for i in 0..net.len() {
        if net[i].is_finite() { run += net[i]; seen = true }
        if seen { cum[i] = run }
    }
    let (m19, m39) = (ema(&cum, 19), ema(&cum, 39));
    let mosc: Vec<f64> = m19.iter().zip(&m39).map(|(a, b)| a - b).collect();
    let imp = |i: usize| e15[past + i] >= g_("e15") || e8[past + i] >= g_("e8") || e6[past + i] >= g_("e6");
    let (drop, mb, mx, md) = (g_("drop") / 100.0, g_("mcc_buy"), g_("mcc_exit"), g_("mcc_drop") / 100.0);
    let (mut top, mut mcc_mode) = (0.0, false);
    // R4 #926: a buy condition already true on the day before the first bar is not a signal until it has been false
    let mut standing = past > 0 && if kind == 2 { mosc[past - 1] > mb } else { e15[past - 1] >= g_("e15") || e8[past - 1] >= g_("e8") || e6[past - 1] >= g_("e6") };
    // walked from bar 0, so the state at `from` is the one of the bar before it; only entries from `from` on are trades
    for i in 0..=to {
        if let Some(t) = cur.as_mut() {
            top = f64::max(top, c[i]);
            if kind == 3 && !mcc_mode && mosc[past + i] > mb { mcc_mode = true }
            let use_mcc = kind == 2 || (kind == 3 && mcc_mode);
            let exit = if use_mcc { mosc[past + i] < mx && c[i] < top * (1.0 - md) } else { c[i] <= top * (1.0 - drop) };
            if exit {
                (t.exit_i, t.exit_px, t.signal_i) = (i, c[i], i);
                t.reason = if use_mcc { "oscillator below +450 and close 3/4% under the highest close".into() } else { "close 1.5% under the highest close".into() };
                out.push(cur.take().unwrap());
            }
            continue;
        }
        let buy = if kind == 2 { mosc[past + i] > mb } else { imp(i) };
        standing &= buy;
        if i < to && buy && !standing {
            cur = Some(mk(i, c[i]));
            top = c[i];
            mcc_mode = kind == 3 && mosc[past + i] > mb;
        }
    }
    let mut out = finish(out, cur, x, to);
    out.retain(|t| t.legs[0].i >= from); // R4 #926 / #930
    out
}

/// TM-2: in from a ratio of 1.10, out from 1.05.
fn curve_targets(r: &[f64]) -> Vec<i8> {
    let mut state = 0i8;
    r.iter().map(|&v| { if v >= 1.10 { state = 1 } else if v <= 1.05 { state = 0 } state }).collect()
}

/// Drop every buy that no inverted curve (ratio under 1) preceded since the buy before it.
fn after_inversion(r: &[f64], t: &mut [i8]) {
    let (mut seen, mut held) = (false, false);
    for (i, v) in r.iter().enumerate() {
        if *v < 1.0 { seen = true; }
        if t[i] == 0 { held = false; } else if held || seen { held = true; seen = false; } else { t[i] = 0; }
    }
}

/// `d` (YYYY-MM-DD) plus `n` months, for string comparison only (the day is kept even where the month is shorter).
fn months(d: &str, n: i32) -> String {
    let (y, m): (i32, i32) = (d[..4].parse().unwrap_or(0), d[5..7].parse().unwrap_or(1));
    let t = y * 12 + m - 1 + n;
    format!("{:04}-{:02}{}", t.div_euclid(12), t.rem_euclid(12) + 1, &d[7..])
}

/// TM-3: in when the prime is 2% (of its level) under the rate of two months ago, out when 4% above it.
fn simple_prime_targets(dates: &[&str], pr: &[f64]) -> Vec<i8> {
    let mut state = 0i8;
    (0..dates.len()).map(|i| {
        let back = months(dates[i], -2);
        let j = dates[..i].partition_point(|d| *d <= back.as_str());
        if j > 0 {
            let (old, now) = (pr[j - 1], pr[i]);
            if now <= old * 0.98 + 1e-9 { state = 1 } else if now >= old * 1.04 - 1e-9 { state = 0 }
        }
        state
    }).collect()
}

const DIVCON_NOTE: &str = "UNVERIFIED: the book prints 12 Div/Con trades since 1953, 11 of them winners, a largest single loss of 1% and 17% a year (buy and hold 10.6%). Ours on S&P 500 Index (Norgate $SPX), 1954-2020 (the T-bill series starts in 1954), is 11 holdings, 10 of them begun before 1995, 10 winners and one loss of 0.1%: close to the printed count, not equal to it. Price only, no costs, dividends or bill interest: +8,089% compounded against +13,532% for buy and hold, largest drawdown 27.1% against 56.8%, in the market about half the time; on SPX 1983-2026 it is 3 holdings, +543% against +4,895%. Unstated choices: (1) the weekly S&P dividend yield is the last published trailing 12-month dividend (Robert Shiller's series, a quarter's figure used from three months after its end) over the week's last S&P close, smoothed with weight 2/3 on the new week; (2) the page does not say how far back the peak is: it is the highest smoothed yield of the last 52 weeks, and .25 is a quarter of a percentage point. The window was chosen with the printed counts in view. Holdings / winners by window: 30 or 40 weeks and since the last sale 8/8, 45 weeks 10/9, 52 weeks 11/10, 56 weeks 12/11 (not used: an arbitrary number), 60 weeks 14/12, 78 weeks 15/13, 104 weeks 18/15, 156 weeks 32/23, with compounded returns from +3,881% (156) to +9,773% (60). Since the last sale is the option 0; (3) the T-bill rate is FRED DTB3 (3-month discount rate) as published on or before the week's last session, and a 75-week high is the highest of the last 75 weekly values, this one included; (4) trades fill at the next session's open (before 1962 the file has no real opens). The book's Renshaw Composite, which adds the Renshaw Thrust, a 10-week average and stops, is not coded.";

/// TM-19 on week-end bars: `bill` as for TM-20, yields in percent. The peak is the highest 2-week EMA of the last `window` weeks (R4 #769); 0 = since the last sale.
fn divcon_targets(weeks: &[usize], c: &[f64], bill: &[f64], pre: &[f64], div: &[f64], window: usize) -> Vec<i8> {
    let wb: Vec<f64> = pre.iter().copied().chain(weeks.iter().map(|&i| bill[i])).collect();
    let y: Vec<f64> = weeks.iter().map(|&i| div[i] / c[i] * 100.0).collect();
    let mut ema = vec![f64::NAN; y.len()];
    let (mut peak, mut state, mut tgt, mut from) = (f64::NEG_INFINITY, 0i8, vec![0i8; c.len()], 0);
    for (w, &i) in weeks.iter().enumerate() {
        tgt[from..i].fill(state);
        from = i;
        if y[w].is_finite() && bill[i].is_finite() { // nothing is tracked before the bill series starts
            ema[w] = if w > 0 && ema[w - 1].is_finite() { ema[w - 1] + (y[w] - ema[w - 1]) * 2.0 / 3.0 } else { y[w] };
            peak = if window == 0 { peak.max(ema[w]) } else { ema[(w + 1).saturating_sub(window)..=w].iter().fold(f64::NEG_INFINITY, |m, &v| m.max(v)) };
            if state == 0 {
                if w >= 25 && peak >= 3.5 && ema[w] <= peak - 0.25 && ema[w - 25] <= peak - 0.25 { state = 1 }
            } else if y[w] <= 3.0 && pre.len() + w >= 74 && wb[pre.len() + w - 74..=pre.len() + w].iter().all(|&v| v <= bill[i]) {
                state = 0;
                peak = ema[w];
            }
        }
    }
    tgt[from..].fill(state);
    tgt
}

/// TM-20: T = T-bill yield / S&P dividend yield; `bill` is the last rate published before the bar (release-keyed series).
fn nhnl_targets(c: &[f64], h: &[f64], l: &[f64], bill: &[f64], div: &[f64]) -> Vec<i8> {
    let (nh, nl, m) = (crate::connors::sma(h, 8), crate::connors::sma(l, 8), crate::connors::sma(c, 18));
    let mut state = 0i8;
    (0..c.len()).map(|i| {
        let t = bill[i] / (div[i] / c[i] * 100.0);
        let sum = nh[i] + nl[i];
        if state == 0 && nh[i] > (t * 0.58 - 0.79) * sum && c[i] > m[i] { state = 1 }
        else if state == 1 && nl[i] > (t * -0.66 + 2.13) * sum && c[i] < m[i] { state = 0 }
        state
    }).collect()
}

/// TM-21: 21/55-day averages of the Arms Index; a buy crossover counts only with the yield filter at 2 or less, an exit only above 2.
fn trim_targets(c: &[f64], trim: &[f64], bill: &[f64], div: &[f64], below: bool, diff: bool) -> Vec<i8> {
    let (fast, slow) = (crate::connors::sma(trim, 21), crate::connors::sma(trim, 55));
    let past = trim.len() - c.len(); // `trim` starts with the history before the first bar
    let mut state = 0i8;
    (0..c.len()).map(|i| {
        let k = past + i;
        if k > 0 {
            let (a, b) = (fast[k - 1] - slow[k - 1], fast[k] - slow[k]);
            let (up, down) = (a <= 0.0 && b > 0.0, a >= 0.0 && b < 0.0);
            let (buy, sell) = if below { (down, up) } else { (up, down) };
            let y = div[i] / c[i] * 100.0;
            let v = if diff { bill[i] - y } else { bill[i] / y };
            if buy && v <= 2.0 { state = 1 } else if sell && v > 2.0 { state = 0 }
        }
        state
    }).collect()
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let mut out = run_trades(id, x, from, to, p)?;
    crate::books::relabel::apply(&mut out, p, params(id), &[("10% ops", "{stop}% ops"), ("close 1.5% under", "close {drop}% under"), ("oscillator below +450 and close 3/4% under", "oscillator below +{mcc_exit} and close {mcc_drop}% under")]);
    Some(out)
}

fn run_trades(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let schema = params(id)?;
    if from > to || to >= x.r.len() { return Some(vec![]) }
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let nse = id.ends_with("_nse");
    Some(match id {
        "mbsot_yield_curve" => {
            let Some(r) = x.series("BOU_YC") else { return Some(vec![]) };
            let mut t = curve_targets(r);
            if g("inverted") > 0.0 { after_inversion(r, &mut t); }
            crate::books::rbtie::target_trades(x, &t, from, to, true, "yield curve ratio at 1.05 or less")
        }
        "mbsot_simple_prime" => {
            let Some(pr) = x.series("BOU_PRIME") else { return Some(vec![]) };
            let dates: Vec<&str> = x.r.iter().map(|r| r.date.as_str()).collect();
            crate::books::rbtie::target_trades(x, &simple_prime_targets(&dates, pr), from, to, true, "prime rate up 4% of its level over two months")
        }
        "mbsot_nhnl_tbill" => {
            let (Some(h), Some(l), Some(t), Some(dv)) = (x.series("NYSE_NEW_HIGHS"), x.series("NYSE_NEW_LOWS"), x.series("BOU_TB3M"), x.series("SHIL_DIV4Q")) else { return Some(vec![]) };
            let tgt = nhnl_targets(&x.c, h, l, t, dv);
            crate::books::rbtie::target_trades(x, &tgt, from, to, false, "new lows rose and the close fell below its 18-day average")
        }
        "mbsot_renshaw_divcon" => {
            let (Some(t), Some(dv)) = (x.series("BOU_TB3M"), x.series("SHIL_DIV4Q")) else { return Some(vec![]) };
            // R4 #933: the bill's own weekly values before the first bar's week, for the 75-week high (the yield needs the price)
            let week = |d: &str| (crate::release::days(d) + 3).div_euclid(7);
            let pre: std::collections::BTreeMap<i64, f64> = super::full_series("BOU_TB3M").into_iter().flatten()
                .map(|(d, v)| (week(d), *v)).filter(|w| w.0 < week(&x.r[0].date)).collect();
            let tgt = divcon_targets(&week_ends(x), &x.c, t, &pre.into_values().collect::<Vec<_>>(), dv, g("peak") as usize);
            crate::books::rbtie::target_trades(x, &tgt, from.max(1), to, true, "dividend yield 3% or less and the T-bill rate at a 75-week high")
        }
        "mbsot_trim_yield" => {
            let s = |k| x.series(k);
            let (Some(t), Some(dv), Some((_, ad))) = (s("BOU_TB3M"), s("SHIL_DIV4Q"), super::history(x, &["NYSE_ADV_DEC.Advances", "NYSE_ADV_DEC.Declines", "NYSE_ADV_DEC.AdvVolume", "NYSE_ADV_DEC.DecVolume"])) else { return Some(vec![]) }; // R4 #933
            let (a, d, av, dv_) = (&ad[0], &ad[1], &ad[2], &ad[3]);
            let trim: Vec<f64> = (0..a.len()).map(|i| if a[i] > 0.0 && d[i] > 0.0 && av[i] > 0.0 && dv_[i] > 0.0 { (a[i] / d[i]) / (av[i] / dv_[i]) } else { f64::NAN }).collect();
            let tgt = trim_targets(&x.c, &trim, t, dv, g("below") >= 0.5, g("diff") >= 0.5);
            crate::books::rbtie::target_trades(x, &tgt, from, to, false, "the opposite Arms Index crossover with the yield filter above 2")
        }
        "mbsot_zweig4" => zweig4(x, from, to, g("pct"), g("short") >= 0.5, g("prev") >= 0.5, g("daily") >= 0.5),
        "mbsot_renshaw_thrust" | "mbsot_renshaw_thrust_nse" => renshaw(x, nse, from, to, g("rise"), g("adv"), g("stop"), g("trail_hi") >= 0.5),
        "mbsot_mcclellan" | "mbsot_mcclellan_nse" => breadth(x, nse, 0, from, to, &g),
        "mbsot_appel_impulse" | "mbsot_appel_impulse_nse" => breadth(x, nse, 1, from, to, &g),
        "mbsot_appel_mcclellan" | "mbsot_appel_mcclellan_nse" => breadth(x, nse, 2, from, to, &g),
        "mbsot_appel_combo" | "mbsot_appel_combo_nse" => breadth(x, nse, 3, from, to, &g),
        "mbsot_appel_bottom_fisher" | "mbsot_appel_bottom_fisher_nse" => bottom_fisher(x, nse, from, to, &g),
        _ if PATTERNS.contains(&id) => run_patterns(id, x, from, to, &g),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(v: &[(f64, f64, f64, f64)]) -> Vec<Row> {
        v.iter().enumerate().map(|(i, &(o, h, l, c))| Row { ticker: "T".into(), date: format!("2020-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: None }).collect()
    }
    #[test]
    fn a_later_window_takes_over_the_state_of_the_bar_before_it() { // R4 #933 / #930: mbsot breadth and kdta_vix_ema
        let n = 600;
        let wave = |i: usize, p: f64| (i as f64 * std::f64::consts::TAU / p).sin();
        let r: Vec<Row> = (0..n).map(|i| { let c = 100. + 5. * wave(i, 47.) + wave(i, 7.);
            Row { ticker: "SPY".into(), date: format!("{}-{:02}-{:02}", 2000 + i / 336, i % 336 / 28 + 1, i % 28 + 1), open: c, high: c, low: c, close: c, volume: None } }).collect();
        let r: &'static [Row] = Box::leak(r.into_boxed_slice());
        let mut x = Ctx::new(r, r, &[]);
        x.extra.insert("NYSE_ADV_DEC.Advances".into(), (0..n).map(|i| 1500. + 900. * wave(i, 90.)).collect());
        x.extra.insert("NYSE_ADV_DEC.Declines".into(), vec![1500.; n]);
        x.extra.insert("VIX.Close".into(), (0..n).map(|i| 20. + 4. * wave(i, 60.) + wave(i, 11.)).collect());
        let key = |t: &[Trade]| t.iter().map(|t| (t.legs[0].i, t.exit_i, t.open)).collect::<Vec<_>>();
        for id in ["mbsot_mcclellan", "mbsot_appel_impulse", "mbsot_appel_mcclellan", "mbsot_appel_combo", "kdta_vix_ema"] {
            let go = |from| if id.starts_with("kdta") { crate::books::kdta::run(id, &x, from, n - 1, &Params::new()) } else { run(id, &x, from, n - 1, &Params::new()) }.unwrap();
            let full = key(&go(0));
            assert!(full.len() > 2, "{id} {}", full.len());
            for from in [1, 100, 137, 250, 401] {
                assert_eq!(key(&go(from)), full.iter().copied().filter(|t| t.0 >= from).collect::<Vec<_>>(), "{id} from {from}");
            }
        }
    }
    #[test]
    fn inside_day_order_works_until_filled_or_the_other_band_is_touched() { // R4 #968
        let (o, mut h, mut l) = (vec![10.0; 5], vec![10.0; 5], vec![10.0; 5]);
        h[3] = 12.0; // long, stop 11, other band 9: fills on the fourth bar
        assert_eq!(working_fill(&o, &h, &l, 1.0, 11.0, 9.0, 1, 4), Ok(3));
        l[2] = 8.0; // other band first: setup over
        assert_eq!(working_fill(&o, &h, &l, 1.0, 11.0, 9.0, 1, 4), Err(2));
        assert_eq!(working_fill(&o, &h, &l, -1.0, 9.0, 11.0, 1, 4), Ok(2));
        (h[1], l[1]) = (13.0, 8.0); // both bands, open nearer the low: low first
        assert_eq!(working_fill(&o, &h, &l, 1.0, 11.0, 9.0, 1, 4), Err(1));
        h[1] = 11.0; // open nearer the high: the long fills
        assert_eq!(working_fill(&o, &h, &l, 1.0, 11.0, 9.0, 1, 4), Ok(1));
    }
    #[test]
    fn inside_day_older_order_holds_while_a_newer_setup_appears() { // R4 #968 addendum 2
        let flat = (100., 101., 99., 100.);
        let mut v = vec![flat; 19];
        v.extend([(100., 101., 99., 101.); 3]);
        v.extend([(100., 120., 90., 92.), (100., 110., 95., 100.)]); // setup A: sell stop 89.99 works
        v.extend([flat; 12]);
        v.extend([(100., 103., 98., 98.), (100., 102., 99., 100.), (100., 101., 97., 99.), (100., 121., 99., 100.)]); // setup B, its fill, A ends
        v.extend([flat; 3]);
        let r: Vec<Row> = v.iter().enumerate().map(|(i, &(o, h, l, c))| Row { ticker: "T".into(), date: format!("2020-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: o, high: h, low: l, close: c, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        assert!(run("mbsot_inside_sd_dn", &x, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
    }
    #[test]
    fn prime_and_curve_levels() {
        let d = ["2000-01-03", "2000-02-01", "2000-03-01", "2000-08-01", "2000-09-01", "2001-03-01", "2001-03-02"];
        let d = ["2000-01-03", "2000-03-03", "2000-05-03"];
        assert_eq!(simple_prime_targets(&d, &[8.0, 7.75, 8.25]), [0, 1, 0]);
        assert_eq!(curve_targets(&[1.0, 1.10, 1.07, 1.05]), [0, 1, 1, 0]);
    }
    #[test]
    fn divcon_buys_the_turn_and_sells_on_low_yield_and_high_bill() {
        // price 100: dividend = yield in percent. Yield 4 for 40 weeks, 3.5 for 40, then 2.9 with a bill at its high.
        let div: Vec<f64> = (0..120).map(|i| if i < 40 { 4.0 } else if i < 80 { 3.5 } else { 2.9 }).collect();
        let bill: Vec<f64> = (0..120).map(|i| i as f64).collect();
        let w: Vec<usize> = (0..120).collect();
        let t = divcon_targets(&w, &[100.0; 120], &bill, &[], &div, 0);
        // 52 weeks: the same up to the first sale; afterwards the old peak is still in the window, so it can buy back
        let t52 = divcon_targets(&w, &[100.0; 120], &bill, &[], &div, 52);
        assert_eq!(t52[..81], t[..81]);
        assert!(t52[81..].contains(&1));
        // a 20-week window has forgotten the 4% peak before the 25-week condition holds
        assert!(divcon_targets(&w, &[100.0; 120], &bill, &[], &div, 20).iter().all(|&s| s == 0));
        assert_eq!((t.iter().position(|&s| s == 1), t[79], t[80]), (Some(65), 1, 0)); // 25 weeks after the first fall
    }

    #[test]
    fn nhnl_needs_the_bill_rate_and_holds_until_the_exit() {
        // T = 1: buy needs NH > -0.21 SUM and close > 18-day mean; exit needs NL > 1.47 SUM (never)
        let c: Vec<f64> = (0..20).map(|i| 100.0 + i as f64).collect();
        let n = c.len();
        let mut bill = vec![4.0; n]; bill[..19].fill(f64::NAN);
        let div: Vec<f64> = c.iter().map(|c| c * 0.04).collect();
        let t = nhnl_targets(&c, &vec![10.0; n], &vec![1.0; n], &bill, &div);
        assert_eq!((t[18], t[19]), (0, 1));
    }
    #[test]
    fn trim_crossover_is_filtered_by_the_yield_ratio() {
        let c = vec![100.0; 70];
        let mut trim = vec![1.0; 70]; trim[60] = 2.0; // 21-day mean jumps above the 55-day at bar 60, back below at bar 81 (outside)
        let div = vec![4.0; 70];
        assert_eq!(trim_targets(&c, &trim, &vec![4.0; 70], &div, false, false)[60], 1); // ratio 1
        assert_eq!(trim_targets(&c, &trim, &vec![12.0; 70], &div, false, false)[60], 0); // ratio 3
        assert_eq!(trim_targets(&c, &trim, &vec![4.0; 70], &div, true, false)[60], 0); // other direction
    }
    #[test]
    fn mcclellan_side2_mirrors_the_long_exit() {
        // R4 #259 (2): breadth +,-,+,-,+ blocks (net +-100); side 1 = long only, side 2 = also short from a long-exit signal (when flat too) to the next buy
        let r: Vec<Row> = (0..40).map(|i| Row { ticker: "T".into(), date: format!("2020-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: 100.0 + i as f64, high: 101.0 + i as f64, low: 99.0 + i as f64, close: 100.0 + i as f64, volume: None }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        let pos = |i: usize| i < 3 || (12..22).contains(&i) || i >= 32;
        x.extra.insert("NYSE_ADV_DEC.Advances".into(), (0..40).map(|i| if pos(i) { 200. } else { 100. }).collect());
        x.extra.insert("NYSE_ADV_DEC.Declines".into(), (0..40).map(|i| if pos(i) { 100. } else { 200. }).collect());
        let pr = |side: f64| Params::from([("fast".into(), 2.), ("slow".into(), 3.), ("side".into(), side)]);
        let l = run("mbsot_mcclellan", &x, 0, 39, &pr(1.)).unwrap();
        let b = run("mbsot_mcclellan", &x, 0, 39, &pr(2.)).unwrap();
        let key = |v: &Vec<Trade>| v.iter().map(|t| (t.dir, t.legs[0].i, t.exit_i, t.open)).collect::<Vec<_>>();
        assert_eq!(key(&run("mbsot_mcclellan", &x, 0, 39, &Params::from([("fast".into(), 2.), ("slow".into(), 3.)])).unwrap()), key(&l)); // default = side 1
        assert_eq!(key(&l), vec![(1.0, 12, 22, false), (1.0, 32, 39, true)]);
        assert_eq!(key(&b), vec![(-1.0, 3, 12, false), (1.0, 12, 22, false), (-1.0, 22, 32, false), (1.0, 32, 39, true)]);
        assert!((b[2].exit_px - x.c[32]).abs() < 1e-12 && b[2].reason.contains("short covered"));
    }
    #[test]
    fn lane_sd5_and_gti_and_pivots() {
        // SD:5 by hand: flat range 0..10 with closes at 10 -> %D = 100 -> SD = 100
        let r = rows(&vec![(5.0, 10.0, 0.0, 10.0); 12]);
        let x = Ctx::new(&r, &r, &[]);
        let sd = sd5(&x.h, &x.l, &x.c);
        assert!(sd[7].is_nan() && (sd[8] - 100.0).abs() < 1e-9);
        // GTI: two up closes start an up trend with bottom = min(low[i-2], low[i-1]); a 2% break of it turns the trend down
        let h = [10.0, 11.0, 12.0, 13.0, 12.5, 12.0, 12.0, 9.0];
        let l = [9.0, 10.0, 11.0, 12.0, 11.5, 11.0, 10.0, 8.0];
        let c = [9.5, 10.5, 11.5, 12.5, 12.0, 11.5, 11.0, 8.5];
        let g = gti(&h, &l, &c, 2.0, false);
        assert_eq!(g.trend[2], 1);
        assert_eq!(g.bot[2], 9.0);
        assert_eq!(g.trend[7], -1); // low 8.0 <= 9.0 x 0.98
        assert_eq!(g.top[7], 13.0);
        // pivots: the high of bar 3 becomes a pivot high when bar 4's low (11.5) breaks bar 3's low (12.0)
        let (_, phi) = pivots(&h, &l);
        assert!(phi[3].is_nan() && phi[4] == 13.0);
    }
    #[test]
    fn outside_day_divergence_is_read_on_the_outside_day_itself() { // R4 #981
        let mut b = vec![(10.0, 11.0, 10.0, 10.5); 13];
        b[12] = (10.0, 12.0, 9.0, 11.5);
        let r = rows(&b);
        let x = Ctx::new(&r, &r, &[]);
        let sd = vec![50.0; 13]; // equal to the earlier readings: "not lower"
        let g = Gti { trend: vec![1; 13], bot: vec![f64::NAN; 13], top: vec![f64::NAN; 13] };
        let nan = vec![f64::NAN; 13];
        let sig = |day_before| pattern("mbsot_outside_sd_gti_up", &x, 12, &sd, &g, &nan, &nan, 0.01, 2.0, 70.0, 30.0, day_before).is_some();
        assert!(sig(false));
        assert!(!sig(true)); // the day before made no new low
    }
    #[test]
    fn gti_counter_move_starts_at_the_first_of_the_two_closes() { // R4 #981
        // up trend, leg high at bar 3; bar 4 (close up) dips to 10.0 before the two down closes of bars 5 and 6
        let h = [10.0, 11.0, 12.0, 13.0, 12.9, 12.7, 12.5, 13.5];
        let l = [9.0, 10.0, 11.0, 12.0, 10.0, 11.5, 11.3, 12.0];
        let c = [9.5, 10.5, 11.5, 12.5, 12.6, 12.2, 11.8, 13.4];
        assert_eq!(gti(&h, &l, &c, 2.0, false).bot[7], 11.3);
        assert_eq!(gti(&h, &l, &c, 2.0, true).bot[7], 11.3);
        let l2 = [9.0, 10.0, 11.0, 12.0, 10.0, 11.0, 11.3, 12.0];
        assert_eq!(gti(&h, &l2, &c, 2.0, false).bot[7], 11.0); // the first down close counts
        assert_eq!(gti(&h, &l2, &c, 2.0, true).bot[7], 11.3);
    }
    #[test]
    fn bottom_fisher_buys_a_fresh_low_close_with_few_new_lows_and_exits_1_5_pct_off_the_high() { // lane CV6 Q9
        let r: Vec<Row> = [10.0, 10.0, 10.0, 10.0, 9.0, 9.5, 9.6, 9.4].iter().enumerate().map(|(i, &c)| Row { ticker: "T".into(), date: format!("2020-01-{:02}", i + 1), open: c, high: c, low: c, close: c, volume: None }).collect();
        let prm: Params = [("n1", 3.0), ("n2", 4.0)].into_iter().map(|(k, v)| (k.to_string(), v)).collect();
        for (id, nm) in [("mbsot_appel_bottom_fisher", "NYSE_NEW_LOWS"), ("mbsot_appel_bottom_fisher_nse", "NSE_NHNL.NL")] {
            let mut x = Ctx::new(&r, &r, &[]);
            x.extra.insert(nm.into(), vec![10.0; 8]);
            let t = run(id, &x, 0, 7, &prm).unwrap();
            assert_eq!(t.iter().map(|z| (z.legs[0].i, z.exit_i, z.open)).collect::<Vec<_>>(), vec![(4, 7, false)], "{id}"); // 9.4 <= 9.6 * 0.985
            x.extra.insert(nm.into(), vec![60.0; 8]); // New Lows >= 50 (branch 1) and > 100 is not reached: branch 2 allows <= 100
            assert_eq!(run(id, &x, 0, 7, &prm).unwrap().len(), 1, "{id}: branch 2 (<= 100) still buys");
            x.extra.insert(nm.into(), vec![150.0; 8]);
            assert!(run(id, &x, 0, 7, &prm).unwrap().is_empty(), "{id}: both branches blocked");
        }
    }
    #[test]
    fn half_exit_then_break_even() {
        // long at 100 open, ops 95; SD >= 70 on bar 1 -> half out at bar 2 open (104); break-even 100 hits on bar 3
        let r = rows(&[(99.0, 100.0, 98.0, 99.0), (100.0, 103.0, 99.0, 102.0), (104.0, 105.0, 103.0, 104.0), (101.0, 101.0, 97.0, 98.0)]);
        let x = Ctx::new(&r, &r, &[]);
        let sd = vec![50.0, 75.0, 60.0, 50.0];
        let g = Gti { trend: vec![1; 4], bot: vec![f64::NAN; 4], top: vec![f64::NAN; 4] };
        let pl = Plan { dir: 1.0, sig: 0, ent: Ent::Open, stop: 95.0, half: Half::NextOpen, half_ge: true, be: true, trail_now: false };
        let t = sim(&x, &sd, &g, &pl, 70.0, 30.0, 1.0, 0.01, 3).unwrap(); // pt = 1 % of the level (R4 #380); this case has no GTI trailing, so the offset is unused
        assert_eq!(t.legs[0].px, 100.0);
        assert_eq!(t.exits, vec![(2, 104.0, 0.5), (3, 100.0, 0.5)]);
        assert!((t.exit_px - 102.0).abs() < 1e-9);
    }
}

#[cfg(test)]
mod nse_dump {
    use super::*;
    /// hand-run dump for the pandas reference: MBSOT_CSV=<idx_data.csv> MBSOT_OUT=<file> cargo test --release mbsot_nse_dump -- --ignored
    #[test]
    #[ignore]
    fn mbsot_nse_dump() {
        use std::io::Write;
        let data = crate::load_csv(&std::env::var("MBSOT_CSV").unwrap()).unwrap();
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("MBSOT_OUT").unwrap()).unwrap());
        writeln!(f, "id,ticker,dir,entry_date,entry_px,exit_date,exit_px,open").unwrap();
        for (t, rows) in data.iter() {
            let x = Ctx::new(rows, &[], &[]);
            for id in ["mbsot_cgc_basic", "mbsot_rgp_basic", "mbsot_outside_basic", "mbsot_cgc_sd_gti_up", "mbsot_cgc_sd_gti_dn", "mbsot_rgp_sd_up", "mbsot_rgp_sd_dn", "mbsot_rgp_sd_gti_up", "mbsot_rgp_sd_gti_dn", "mbsot_outside_sd_gti_up", "mbsot_outside_sd_gti_dn", "mbsot_inside_sd_up", "mbsot_inside_sd_dn"] {
                for z in run(id, &x, 0, rows.len() - 1, &Params::new()).unwrap() {
                    writeln!(f, "{id},{t},{},{},{},{},{},{}", z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.open).unwrap();
                }
            }
        }
    }
}

/// The ten SD:5 / GTI pattern ids re-opened on the NSE indices (lane K2, R4 #383 / #380): the stop offset "one point" is the printed "(2%)".
pub fn nse_pattern(id: &str) -> bool { matches!(id, "mbsot_cgc_sd_gti_up" | "mbsot_cgc_sd_gti_dn" | "mbsot_rgp_sd_up" | "mbsot_rgp_sd_dn" | "mbsot_rgp_sd_gti_up" | "mbsot_rgp_sd_gti_dn" | "mbsot_outside_sd_gti_up" | "mbsot_outside_sd_gti_dn" | "mbsot_inside_sd_up" | "mbsot_inside_sd_dn" | "mbsot_cgc_basic" | "mbsot_rgp_basic" | "mbsot_outside_basic") }
pub const ADMISSION_NSE: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && nse_pattern(def.id),
    label: "The SD:5 / GTI pattern trades are written for futures and stocks with stop offsets of 'one point', which the book itself prints as 2 percent ('one point (2%)', p. 4-18). Run on the NSE index series only, one point = 2 percent of the level it is applied to rounded to the 0.05 tick, a declared adaptation (R4 #340 / #380); entries before the series' real-open start are not traded. UNVERIFIED.",
    basis: "Mastering the Trade-style system book coded in books/mbsot.rs, patterns pp. 3-20, 3-39 to 3-62, GTI pp. 4-1 to 4-18, SD:5 pp. 1-22; independent check authors/conv-1123/k2w/mbsot_ref.py",
};

#[cfg(test)]
mod nse_admission {
    /// R4 #380 / lead review: ADMISSION_NSE admits exactly the ten SD:5 / GTI pattern ids and the three basic ids and no other mbsot id.
    #[test]
    fn nse_entry_admits_exactly_the_ten_pattern_ids() {
        let all = super::catalogue();
        let n: Vec<&str> = all.iter().filter(|d| (super::ADMISSION_NSE.reviewed)(d)).map(|d| d.id).collect();
        assert_eq!(n.len(), 13, "{n:?}");
        assert!(n.iter().all(|i| super::nse_pattern(i)));
        assert!(all.iter().filter(|d| !super::nse_pattern(d.id)).all(|d| !(super::ADMISSION_NSE.reviewed)(d)));
    }
}
