//! Walter Bressert, The Power of Oscillator/Cycle Combinations (1991, D050837): the oscillator setup + price trigger cards
//! (R4 #1313). Book id `brosc`; the 3-10 oscillator sell card stays in brosc.rs. Weekly signals become resting stop orders
//! that are worked day by day. brosc_bond_rsi3 and brosc_bean_cci are held (R4 #240). Lane K5, 31 Dec 2026.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::lc3::bars;
use super::msws::{ema, sma};
use super::tselhs::Book;

const BOND: &str = "brosc_bond_rsi3";
const GOLD: &str = "brosc_gold_cycle";
const BLEV: &str = "brosc_bean_levels";
const BCCI: &str = "brosc_bean_cci";
const SP4: &str = "brosc_sp_4year";
const OIL: &str = "brosc_beanoil_season";
const STOCH: &str = "brosc_bond_stoch";
const TURN: &str = "brosc_detrend_turn";
const CROSS: &str = "brosc_detrend_cross";
const EXTREME: &str = "brosc_detrend_extreme";
const KISS: &str = "brosc_detrend_kiss";
const Y310: &str = "brosc_yen_310";
const YPRICE: &str = "brosc_yen_price_detrend";
const YEN: [(&str, &str, &str); 6] = [
    (TURN, "Weekly yen MACD-detrend turns", "MACD detrend turn, weekly yen"),
    (CROSS, "Weekly yen MACD-detrend crosses of its 5-week average", "MACD detrend cross, weekly yen"),
    (EXTREME, "Weekly yen MACD turn after an overextended detrend", "Overextended MACD detrend, weekly yen"),
    (KISS, "Weekly yen MACD-detrend Kiss patterns", "MACD detrend Kiss, weekly yen"),
    (Y310, "Weekly yen 3-10 detrend turns beyond the Buy and Sell lines", "3-10 detrend levels, weekly yen"),
    (YPRICE, "Weekly yen 10-week price detrend turns beyond the Buy and Sell lines", "10-week price detrend, weekly yen"),
];

const BOND_RULES: &[&str] = &[
    "F|Oscillator: the 3-day RSI smoothed with a 3-day average (p.139). Daily Treasury bonds; Buy Line 30, Sell Line 70 for a top (p.146), 75 for leaving a long (p.139)",
    "E|Long: the oscillator drops below 30 and turns up; buy above the high of the upturn day (p.142). Short: it rises above 70 and turns down; sell below the low of that day, not less than 5 days from the cycle low (p.146)",
    "X|Long: stop at the lowest low of the Trading Cycle; exit when the oscillator has been above 75, turns down, and price breaks that day's low (p.143). Short: the mirror",
];
const GOLD_RULES: &[&str] = &[
    "F|Weekly gold. MACD 26, 12, 9; the oscillator is MACD minus its signal line, and its Crossover is its 3-week average (p.118). Levels are US$ per ounce",
    "E|Buy above the high of the week the oscillator crosses above its Crossover, within 2 weeks (p.119, p.129), after one of three patterns: Oversold (low below -1), Kiss (from above zero down to between .50 and -.99), Hook (a low below -1, a rise that stays below zero, a dip under the Crossover) (pp.119-120)",
    "X|Stop at the lowest low of the pattern; sell below the low of the week the oscillator crosses back under its Crossover (the p.143 exit applied to gold)",
];
const GOLD_NOTE: &str = "Run on Norgate COMEX gold (&GC, back-adjusted), 1978-2020; the book studied weekly gold charts of 1981-89. The levels -1, .50 and -.99 are taken literally in US$, although gold has since traded at several times the 1989 price, so the same level is a smaller move later. Long only: the book finds no consistent pattern at tops (p.130). Unstated in the book, our choices (3): (1) stop and exit as p.143 prints them for bonds: stop under the pattern's lowest low, leave below the low of the week the oscillator crosses down; (2) a Hook's rise must stay below zero ('generally below 0'); (3) a waiting exit order is withdrawn if the oscillator crosses back up, and a waiting buy order if it crosses down. The book's 11 to 23 week timing band between cycle lows is NOT applied: it needs cycle lows picked by eye. The book says the turns of this oscillator alone do not work well and need the band together with the three patterns (p.118), so this card is only the pattern half.";

const TURN_RULES: &[&str] = &[
    "F|Weekly yen, in US cents per 100 yen. MACD 26, 12, 9; the oscillator is MACD minus its signal line, its Crossover is its 5-week average (pp.89, 131)",
    "E|Oscillator turns up: buy above the high of that week; turns down: sell below its low (p.89). Stop beyond the price extreme since the last opposite oscillator signal.",
    "X|The stop, or a break of the trigger week of the opposite setup (the p.143 exit applied to the yen), which also opens the opposite position",
];
const CROSS_RULES: &[&str] = &[
    "F|Weekly yen, in US cents per 100 yen. MACD 26, 12, 9; the oscillator is MACD minus its signal line, its Crossover is its 5-week average (pp.89, 131)",
    "E|Oscillator below zero crosses above its Crossover: buy above the high of that week, within 5 weeks; above zero crosses below: sell below its low (pp.89, 131, 136). Stop beyond the price extreme since the last opposite oscillator signal.",
    "X|The stop, or a break of the trigger week of the opposite setup (the p.143 exit applied to the yen), which also opens the opposite position",
];
const EXTREME_RULES: &[&str] = &[
    "F|Weekly yen, in US cents per 100 yen. MACD 26, 12, 9; the oscillator is MACD minus its signal line, its Crossover is its 5-week average (pp.89, 131)",
    "E|The oscillator has been below -.23 and the MACD turns up: buy above the high of that week; above .42 and the MACD turns down: sell below its low (p.89, levels p.87). Stop beyond the price extreme since the last opposite MACD turn.",
    "X|The stop, or a break of the trigger week of the opposite setup (the p.143 exit applied to the yen), which also opens the opposite position",
];
const KISS_RULES: &[&str] = &[
    "F|Weekly yen, in US cents per 100 yen. MACD 26, 12, 9; the oscillator is MACD minus its signal line, its Crossover is its 5-week average (pp.89, 131)",
    "E|After being above zero the oscillator drops to its Crossover or below and turns up: buy above the high of that week. Mirror sell (p.93). Stop beyond the price extreme since the last opposite oscillator signal.",
    "X|The stop, or a break of the trigger week of the opposite setup (the p.143 exit applied to the yen), which also opens the opposite position",
];
const Y310_RULES: &[&str] = &[
    "F|Weekly yen, in US cents per 100 yen. 3-week minus 10-week average, detrended by its own 16-week average (p.98)",
    "E|Below -1.50 and turning up: buy above the high of that week; above 1.29 and turning down: sell below its low (p.98). Stop beyond the price extreme since the last opposite oscillator signal.",
    "X|The stop, or a break of the trigger week of the opposite setup (the p.143 exit applied to the yen), which also opens the opposite position",
];
const YPRICE_RULES: &[&str] = &[
    "F|Weekly yen, in US cents per 100 yen. Close minus its 10-week average (p.102)",
    "E|Below -2.75 and turning up: buy above the high of that week; above 2.25 and turning down: sell below its low (p.102). Stop beyond the price extreme since the last opposite oscillator signal.",
    "X|The stop, or a break of the trigger week of the opposite setup (the p.143 exit applied to the yen), which also opens the opposite position",
];
macro_rules! yen {
    () => {
        "Run on Norgate CME Japanese yen (&6J, back-adjusted), 1979-2020; the book studied weekly yen charts to 1990. Prices show as US cents per yen; the levels are differences in US cents per 100 yen, the book's unit. Our choices: (1) the exit is the one p.143 prints for bonds, the opposite setup and its trigger, which also withdraws a waiting order of the other side; (2) the printed stop beyond the price extreme (pp.89, 93) is counted from the last opposite oscillator signal."
    };
}
fn yen_note(id: &str) -> &'static str {
    match id {
        TURN => concat!(yen!(), " (3) MACD 26, 12, 9, printed for gold (p.118)."),
        CROSS => concat!(yen!(), " (3) MACD 26, 12, 9, printed for gold (p.118). The book's 26-week spacing from the previous cycle low and its 17-week guideline for tops are not applied: they need cycle lows picked by eye."),
        KISS => concat!(yen!(), " (3) MACD 26, 12, 9, printed for gold (p.118). (4) \"Testing\" the Crossover is read as touching it."),
        EXTREME => concat!(yen!(), " (3) MACD 26, 12, 9, printed for gold (p.118). (4) The levels -.23 and .42 are one pair of the several the book read from past turns (LB .42, LD -.23), so they carry hindsight; an excursion counts until the oscillator crosses zero."),
        Y310 => concat!(yen!(), " (3) The line 1.29 is the first of two printed Sell lines (2.44 is an option). The levels were read from past turns, so they carry hindsight."),
        _ => concat!(yen!(), " (3) The entry is the break of the turn week, the trigger p.89 uses for the MACD detrend. The levels were read from the 1982 and 1985 turning points, so they carry hindsight."),
    }
}

const BLEV_RULES: &[&str] = &[
    "F|Soybeans. Monthly MACD 26, 12, 9; the oscillator is MACD minus its signal line, Sell Line .26 and Buy Line -.113 dollars a bushel (p.104)",
    "E|Short: the monthly oscillator is above .26 and turns down; sell below the low of that month. Long: below -.113 and turns up; buy above the high of that month (p.104). Weekly option: with the last full month beyond the line, buy on an upward cross of the weekly oscillator over its 8-week average, sell on a weekly downturn (p.106). Stop beyond the price extreme since the last opposite oscillator signal",
    "X|The stop, or the trigger of the opposite setup (the p.143 exit applied to soybeans), which also opens the opposite position",
];
const BCCI_RULES: &[&str] = &[
    "F|Daily soybeans. 40-day CCI, Sell Line 150, Buy Line -150, 4-day average of the CCI; 8-day RSI with lines 70 and 30 (p.109)",
    "E|Short: the CCI rose above 150 and the RSI above 70, the CCI turns down; sell below the low of that day. Long: the CCI fell below -150 and the RSI below 30, the CCI crosses above its average; buy above the high of that day (pp.109-110)",
    "X|Stop at the price extreme of the CCI swing; or the trigger of the opposite setup (the p.143 exit applied to soybeans), which also opens the opposite position",
];
const BLEV_NOTE: &str = "Run on Norgate CBOT soybeans (&ZS, back-adjusted), 1977-2020; the book studied monthly charts 1961-90. The levels are read as dollars a bushel (the data is in cents); back-adjustment keeps price differences. The levels were computed from the 1973 high and the low after it, so trades near those years carry hindsight. Not printed, our choices: (1) MACD 26, 12, 9, printed for gold (p.118); (2) the exit is the one p.143 prints for bonds; (3) the protective stop is the price extreme since the last opposite oscillator signal; (4) in the weekly option the monthly condition is read from the last full month. The opposite signal also withdraws a waiting order (part of choice 2).";

const SP4_RULES: &[&str] = &[
    "F|Monthly S&P. 30-month CCI, its 8-month average (the Crossover), and the Detrend = CCI minus Crossover (p.151)",
    "E|While the CCI is under its Crossover the Detrend falls below -90 and the CCI below zero; the CCI then crosses above the Crossover: buy above the high of that month (p.152)",
    "X|Stop at the lowest low of that stretch. Exit on the opposite setup (Detrend above 90, CCI above zero, cross down): sell below the low of that month",
];
const SP4_NOTE: &str = "Run on Norgate CME S&P 500 futures (&SP, back-adjusted), 1982-2020; the book studied the cash index 1950-90, so its examples before 1982 are not covered. The book's rule that the low must be 32 months or more from the previous 4-year low is not applied: it needs cycle lows picked by eye. Not printed, our choices: (1) the exit is the mirror of the setup, as p.143 does for bonds; (2) the stop is the lowest low while the CCI was under its Crossover.";
const OIL_RULES: &[&str] = &[
    "F|Weekly soybean oil. 30-week CCI and its 8-week average, the Crossover (p.163). Seasonal months: lows January-April and August-November, highs March-May and July-November (pp.165, 167)",
    "E|Long: the CCI reached -75 or lower (within 25 of -100), the price low is at most 2 weeks old and in a low month, the CCI crosses above its average: buy above the high of that week. Short: the CCI reached the Sell Line, the price high is at most 2 weeks old and in a high month, the CCI crosses below: sell below the low of that week, raised to the low of each later week that makes a higher high, working 4 weeks (pp.165-169)",
    "X|Stop beyond the price extreme of the move; or the trigger of the opposite setup, which also opens the opposite position",
];
const OIL_NOTE: &str = "Run on Norgate CBOT soybean oil (&ZL, back-adjusted), 1977-2020; the book studied 1982-90. Not printed, our choices: (1) a position is left on the opposite seasonal pattern; (2) the stop is the price extreme while the CCI was on that side of its average; (3) the book also cancels the sell order if the price high is exceeded, which conflicts with its raising the order in a rising market: we raise the order and the stop. The raising rule is applied to shorts only, as printed.";
const STOCH_RULES: &[&str] = &[
    "F|Weekly Treasury bonds. Slow stochastic %K: 100 x (3-week sum of close minus 10-week low) / (3-week sum of the 10-week range) (p.181, appendix 3); option 20 weeks",
    "E|%K is below 20 (20-week version: below 30, after being above 70) and turns up: buy above the high of that week (p.183)",
    "X|Stop at the lowest low since %K fell below the line; or %K above 80 (20-week: 70) turns down and price breaks that week's low",
];
const STOCH_NOTE: &str = "Run on Norgate CBOT T-bond futures (&ZB, back-adjusted), 1977-2020. Long only: the book says the 10-week stochastic does not confirm tops by itself. The book's 12 to 28 week distance from the previous cycle low is not applied: it needs cycle lows picked by eye. Not printed, our choice: the exit is the mirror setup, as p.143 does for bonds.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, group, dir, status, rules, notes| StrategyDef { id, name, group, session: 0, dir, status, needs_volume: false, needs_vix: false, needs_series: &[], book: "brosc", rules, notes, claim: None };
    let mut v = vec![
        d(BOND, "Smoothed 3-day RSI Trading Cycle turns on Treasury bonds", "Ch.10 Relative Strength Index", "Long/Short",
            Status::NotTestable("held, R4 #240: entry and protective stop on one day in unknown order in 54 of 993 trades (5.4%) on &ZB daily bars"), BOND_RULES, ""),
        d(GOLD, "Weekly gold MACD-detrend Oversold, Kiss and Hook buys", "Ch.8 Primary Cycle in gold", "Long", Status::Live, GOLD_RULES, GOLD_NOTE),
    ];
    let rules = [TURN_RULES, CROSS_RULES, EXTREME_RULES, KISS_RULES, Y310_RULES, YPRICE_RULES];
    v.extend(YEN.iter().zip(rules).map(|(y, r)| d(y.0, y.1, "Ch.6 Detrending oscillators (yen)", "Long/Short", Status::Live, r, yen_note(y.0))));
    v.push(d(BLEV, "Soybean tops and bottoms from the monthly MACD detrend lines", "Ch.7 Three dimensional analysis (soybeans)", "Long/Short", Status::Live, BLEV_RULES, BLEV_NOTE));
    v.push(d(BCCI, "Soybean Primary Cycle turns with the 40-day CCI and 8-day RSI", "Ch.7 Three dimensional analysis (soybeans)", "Long/Short",
        Status::NotTestable("held, R4 #240: entry and protective stop on one day in unknown order in 41 of 561 trades (7.3%) on &ZS daily bars"), BCCI_RULES, ""));
    v.push(d("brosc_bond_4week", "T-bond 4-week cycle turns, three lots", "Ch.11 Commodity Channel Index", "Long/Short",
        Status::NotTestable("held, R4 #1313: more than 4 details are not printed"), &[
            "E|Buy 15 or more days after the last 4-week cycle low: 10-day detrend below -.80, smoothed CCI below -35 turns up, buy above that day's high (p.170); sell is the mirror with a 5-day count, .90 and 60 (p.177)",
            "X|Stop beyond the extreme of the cycle; three contracts left one by one (pp.170-178)",
        ], ""));
    v.push(d(SP4, "S&P 4-year cycle bottoms with the 30-month CCI", "Ch.11 Commodity Channel Index", "Long", Status::Live, SP4_RULES, SP4_NOTE));
    v.push(d(OIL, "Soybean oil seasonal turns with the 30-week CCI", "Ch.11 Commodity Channel Index", "Long/Short", Status::Live, OIL_RULES, OIL_NOTE));
    v.push(d(STOCH, "T-bond Primary Cycle bottoms with the weekly slow stochastic", "Ch.12 Stochastic", "Long", Status::Live, STOCH_RULES, STOCH_NOTE));
    v
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let f = ("brosc_cycle", "Bressert oscillator cycle turns");
    if let Some(y) = YEN.iter().find(|y| y.0 == id) { return Some((f.0, f.1, y.2)); }
    match id { SP4 => Some((f.0, f.1, "30-month CCI, S&P")), OIL => Some((f.0, f.1, "30-week CCI, soybean oil")), STOCH => Some((f.0, f.1, "Slow stochastic, T-bonds")), BLEV => Some((f.0, f.1, "Monthly MACD detrend levels, soybeans")), "brosc_bond_4week" => Some((f.0, f.1, "Smoothed 5-day CCI, three lots, T-bonds")), BCCI => Some((f.0, f.1, "40-day CCI with RSI, soybeans")), BOND => Some((f.0, f.1, "Smoothed 3-day RSI, T-bonds")), GOLD => Some((f.0, f.1, "MACD detrend, weekly gold")), _ => None }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| Some(vec![ParamDef { key, label, def, min, max, step }]);
    match id {
        GOLD => p("wait", "Weeks the buy order stays working (book: by the second)", 2., 1., 4., 1.),
        BLEV => p("weekly", "Entry chart: 0 monthly, 1 weekly", 0., 0., 1., 1.),
        OIL => p("sell", "CCI Sell Line (book: above 100, most often above 225)", 100., 100., 225., 125.),
        STOCH => p("len", "Stochastic weeks (10 or 20)", 10., 10., 20., 10.),
        CROSS => p("wait", "Weeks the order stays working (book: by the fifth)", 5., 1., 8., 1.),
        Y310 => p("sell", "Sell line (first or second printed line)", 1.29, 1.29, 2.44, 1.15),
        _ => None,
    }
}

/// What is known at the close of a day.
#[derive(Clone, Copy)]
pub enum Ev {
    /// Stop entry beyond `lvl` (long when `up`) with protective stop `stop`, working up to and including day `until`.
    Enter { up: bool, lvl: f64, stop: f64, until: usize },
    /// Leave a long (`up`) below `lvl`, a short above it.
    Out { up: bool, lvl: f64 },
    /// The oscillator turned: withdraw the orders of the other direction (buy and short cover when `down`).
    Turn { down: bool },
    /// Move a waiting sell order (or a long's exit order) up to `lvl`, and the sell order's protective stop to `stop`.
    Raise { lvl: f64, stop: f64 },
}

/// Works the orders on daily bars. `ev[i]` takes effect from day i+1.
pub fn work(x: &Ctx, from: usize, to: usize, ev: &[Vec<Ev>]) -> Vec<Trade> {
    let mut pos = Book::new();
    // [long, short]: entry orders (level, stop, last day) and the exit order of an open position
    let mut order: [Option<(f64, f64, usize)>; 2] = [None; 2];
    let mut out: [Option<f64>; 2] = [None; 2];
    let mut stop = f64::NAN;
    for i in 0..=to {
        if i >= from {
            let held = pos.side();
            if held > 0. {
                let lvl = out[0].map_or(stop, |v| v.max(stop));
                if x.l[i] < lvl { pos.exit(i, x.o[i].min(lvl), if lvl > stop { "turn-down trigger" } else { "stop" }); }
            } else if held < 0. {
                let lvl = out[1].map_or(stop, |v| v.min(stop));
                if x.h[i] > lvl { pos.exit(i, x.o[i].max(lvl), if lvl < stop { "turn-up trigger" } else { "stop" }); }
            }
            // after an exit only the opposite side may open on the same day
            for (k, side) in [1., -1.].into_iter().enumerate() {
                let Some((t, s, u)) = order[k] else { continue };
                if pos.side() != 0. || held == side || i > u { continue; }
                let hit = if side > 0. { x.h[i] > t && x.o[i] > s } else { x.l[i] < t && x.o[i] < s };
                if !hit { continue; }
                pos.enter(side, i, if side > 0. { x.o[i].max(t) } else { x.o[i].min(t) }, "stop");
                (stop, order[k], out[k]) = (s, None, None);
                if (side > 0. && x.l[i] < s) || (side < 0. && x.h[i] > s) { pos.exit(i, s, "stop"); }
            }
        }
        for e in &ev[i] {
            match *e {
                Ev::Enter { up, lvl, stop, until } => order[usize::from(!up)] = Some((lvl, stop, until)),
                Ev::Out { up, lvl } => if pos.side() == if up { 1. } else { -1. } { out[usize::from(!up)] = Some(lvl) },
                Ev::Raise { lvl, stop } => {
                    if let Some(o) = order[1].as_mut() { o.0 = o.0.max(lvl); o.1 = o.1.max(stop); }
                    out[0] = out[0].map(|v| v.max(lvl));
                }
                Ev::Turn { down } => { let k = usize::from(!down); order[k] = None; out[1 - k] = None; }
            }
        }
    }
    pos.done(to, x.c[to])
}

/// (first day, last day, open, high, low, close)
type Bar = (usize, usize, f64, f64, f64, f64);

/// Last day of the k-th bar after bar w (no limit when the data ends first).
fn until(wk: &[Bar], w: usize, k: usize) -> usize { wk.get(w + k).map_or(usize::MAX, |b| b.1) }

/// MACD(12, 26) minus its 9-bar signal line.
fn macd_spread(c: &[f64]) -> Vec<f64> {
    let (f, s) = (ema(c, 12), ema(c, 26));
    let m: Vec<f64> = f.iter().zip(&s).map(|(a, b)| a - b).collect();
    let g = ema(&m, 9);
    m.iter().zip(&g).map(|(a, b)| a - b).collect()
}

/// The weekly gold patterns on oscillator `d` with crossover `cx`: (up-cross week, lowest low of the pattern).
fn gold_setups(wk: &[Bar], d: &[f64], cx: &[f64]) -> Vec<(usize, f64)> {
    let mut out = vec![];
    // stretches under the crossover as (lowest oscillator, lowest price low); highest oscillator above it
    let (mut under, mut prev, mut over_max): (Option<(f64, f64)>, Option<(f64, f64)>, f64) = (None, None, f64::NEG_INFINITY);
    for w in 1..d.len() {
        if !(cx[w].is_finite() && cx[w - 1].is_finite()) { continue; }
        if d[w] < cx[w] && d[w - 1] >= cx[w - 1] { under = Some((d[w], wk[w].4)); }
        if let Some(u) = under.as_mut() { u.0 = u.0.min(d[w]); u.1 = u.1.min(wk[w].4); }
        if d[w] > cx[w] && d[w - 1] <= cx[w - 1] {
            if let Some((lo, price)) = under {
                let oversold = lo < -1.;
                let kiss = over_max > 0. && (-0.99..=0.5).contains(&lo);
                let hook = prev.filter(|p| over_max < 0. && p.0 < -1.);
                if oversold || kiss { out.push((w, price)); } else if let Some(p) = hook { out.push((w, price.min(p.1))); }
                prev = under;
            }
            under = None;
            over_max = d[w];
        }
        if d[w] > cx[w] { over_max = over_max.max(d[w]); }
    }
    out
}

fn gold_events(x: &Ctx, to: usize, wait: usize) -> Vec<Vec<Ev>> {
    let wk = bars(x, to, true);
    let d = macd_spread(&wk.iter().map(|b| b.5).collect::<Vec<_>>());
    let cx = sma(&d, 3);
    let mut ev = vec![vec![]; to + 1];
    for w in 1..wk.len() {
        // below this week's low a long is left, and a waiting buy order is withdrawn
        if d[w] < cx[w] && d[w - 1] >= cx[w - 1] { ev[wk[w].1].extend([Ev::Turn { down: true }, Ev::Out { up: true, lvl: wk[w].4 }]); }
        if d[w] > cx[w] && d[w - 1] <= cx[w - 1] { ev[wk[w].1].push(Ev::Turn { down: false }); }
    }
    for (w, low) in gold_setups(&wk, &d, &cx) {
        ev[wk[w].1].push(Ev::Enter { up: true, lvl: wk[w].3, stop: low, until: until(&wk, w, wait) });
    }
    ev
}

/// An oscillator signal known at the close of bar `b`: withdraws the other side's orders and, for a full setup
/// (stop, last working day), places the break of the bar, which also closes the opposite position.
fn signal_at(ev: &mut [Vec<Ev>], b: &Bar, up: bool, setup: Option<(f64, usize)>) {
    ev[b.1].push(Ev::Turn { down: !up });
    if let Some((stop, until)) = setup {
        let lvl = if up { b.3 } else { b.4 };
        ev[b.1].extend([Ev::Out { up: !up, lvl }, Ev::Enter { up, lvl, stop, until }]);
    }
}

/// Calendar months as bars.
fn months(x: &Ctx, to: usize) -> Vec<Bar> {
    let mut v: Vec<Bar> = vec![];
    for b in bars(x, to, false) {
        match v.last_mut() {
            Some(m) if x.r[m.1].date[..7] == x.r[b.1].date[..7] => { m.1 = b.1; m.3 = m.3.max(b.3); m.4 = m.4.min(b.4); m.5 = b.5; }
            _ => v.push(b),
        }
    }
    v
}

/// Price extreme of bars i..=w on the losing side of a new position.
fn extreme(bs: &[Bar], i: usize, w: usize, up: bool) -> f64 {
    let s = &bs[i..=w];
    if up { s.iter().fold(f64::INFINITY, |m, b| m.min(b.4)) } else { s.iter().fold(f64::NEG_INFINITY, |m, b| m.max(b.3)) }
}

fn bean_levels_events(x: &Ctx, to: usize, weekly: bool) -> Vec<Vec<Ev>> {
    let detrend = |b: &[Bar]| macd_spread(&b.iter().map(|b| b.5 / 100.).collect::<Vec<_>>());
    let mo = months(x, to);
    let md = detrend(&mo);
    let bs = if weekly { bars(x, to, true) } else { mo.clone() };
    let d = if weekly { detrend(&bs) } else { md.clone() };
    let cx = sma(&d, 8);
    let mut ev = vec![vec![]; to + 1];
    let (mut last, mut m) = ([0usize; 2], 0);
    for w in 26..bs.len() {
        // last month that is complete at this bar (the current one only in the monthly run)
        while m + 1 < mo.len() && (mo[m + 1].1 < bs[w].1 || (!weekly && mo[m + 1].1 == bs[w].1)) { m += 1; }
        let turn = signal(&d, None, w);
        // weekly bottoms take the crossover, everything else the turn of the line
        let s = if weekly { let c = signal(&d, Some(&cx), w); if c > 0 { 1 } else if turn < 0 { -1 } else { 0 } } else { turn };
        if s == 0 { continue; }
        let up = s > 0;
        let level = if !weekly { md[w - 1] } else if mo[m].1 < bs[w].1 { md[m] } else { f64::NAN };
        let ok = m >= 26 && if up { level < -0.113 } else { level > 0.26 };
        let stop = extreme(&bs, last[usize::from(up)], w, up);
        last[usize::from(!up)] = w;
        signal_at(&mut ev, &bs[w], up, ok.then_some((stop, usize::MAX)));
    }
    ev
}

fn bean_cci_events(x: &Ctx, to: usize) -> Vec<Vec<Ev>> {
    let bs = bars(x, to, false);
    let c = super::whqcci::cci(&x.h[..=to], &x.l[..=to], &x.c[..=to], 40);
    let r = super::as51ts::rsi(&x.c[..=to], 8);
    let cx = sma(&c, 4);
    let mut ev = vec![vec![]; to + 1];
    // the current swing of the CCI on one side of zero: start, CCI and RSI extremes
    let (mut start, mut peak, mut rpeak) = (0, 0f64, 50f64);
    for i in 1..=to {
        if !(c[i].is_finite() && c[i - 1].is_finite()) { continue; }
        // the swing before today: a cross of the average may come after CCI is back through zero
        let side = if c[i - 1] > 0. { 1. } else { -1. };
        if i < 2 || (c[i - 2] > 0.) != (c[i - 1] > 0.) { start = i - 1; peak = 0.; rpeak = 50.; }
        peak = if side > 0. { peak.max(c[i - 1]) } else { peak.min(c[i - 1]) };
        if r[i - 1].is_finite() { rpeak = if side > 0. { rpeak.max(r[i - 1]) } else { rpeak.min(r[i - 1]) }; }
        if side > 0. && peak > 150. && rpeak > 70. && signal(&c, None, i) < 0 {
            signal_at(&mut ev, &bs[i], false, Some((extreme(&bs, start, i, false), usize::MAX)));
        }
        if side < 0. && peak < -150. && rpeak < 30. && signal(&c, Some(&cx), i) > 0 {
            signal_at(&mut ev, &bs[i], true, Some((extreme(&bs, start, i, true), usize::MAX)));
        }
    }
    ev
}

fn sp4_events(x: &Ctx, to: usize) -> Vec<Vec<Ev>> {
    let mo = months(x, to);
    let col = |f: fn(&Bar) -> f64| mo.iter().map(f).collect::<Vec<_>>();
    let c = super::whqcci::cci(&col(|b| b.3), &col(|b| b.4), &col(|b| b.5), 30);
    let cx = sma(&c, 8);
    let mut ev = vec![vec![]; to + 1];
    let mut start = 0;
    for m in 1..mo.len() {
        if !(cx[m].is_finite() && cx[m - 1].is_finite()) { continue; }
        let s = signal(&c, Some(&cx), m);
        if s == 0 { continue; }
        let side = f64::from(s);
        // the stretch on the other side of the Crossover, ending last month
        let far = (start..m).filter(|&k| cx[k].is_finite()).any(|k| side * (c[k] - cx[k]) < -90.);
        let zero = (start..m).any(|k| side * c[k] < 0.);
        if start > 0 && far && zero {
            if s > 0 {
                ev[mo[m].1].push(Ev::Enter { up: true, lvl: mo[m].3, stop: extreme(&mo, start, m, true), until: usize::MAX });
            } else {
                ev[mo[m].1].push(Ev::Out { up: true, lvl: mo[m].4 });
            }
        }
        // the other direction's waiting order ends here
        ev[mo[m].1].insert(0, Ev::Turn { down: s < 0 });
        start = m;
    }
    ev
}

fn oil_events(x: &Ctx, to: usize, sell: f64) -> Vec<Vec<Ev>> {
    let wk = bars(x, to, true);
    let col = |f: fn(&Bar) -> f64| wk.iter().map(f).collect::<Vec<_>>();
    let c = super::whqcci::cci(&col(|b| b.3), &col(|b| b.4), &col(|b| b.5), 30);
    let cx = sma(&c, 8);
    let month = |w: usize, at: usize| x.r[wk[w].0..=wk[w].1].iter().enumerate()
        .max_by(|a, b| { let v = |i: usize| if at == 0 { -x.l[wk[w].0 + i] } else { x.h[wk[w].0 + i] }; v(a.0).total_cmp(&v(b.0)) })
        .map_or(0, |(_, r)| r.date[5..7].parse::<u32>().unwrap_or(0));
    let mut ev = vec![vec![]; to + 1];
    let mut start = 0;
    // a working sell order: (last week, level, stop)
    let mut sellw: Option<(usize, f64, f64)> = None;
    for w in 1..wk.len() {
        if let Some((last, lvl, stop)) = sellw {
            if w <= last && wk[w].3 > wk[w - 1].3 {
                let v = (lvl.max(wk[w].4), stop.max(wk[w].3));
                ev[wk[w].1].push(Ev::Raise { lvl: v.0, stop: v.1 });
                sellw = Some((last, v.0, v.1));
            }
        }
        if !(cx[w].is_finite() && cx[w - 1].is_finite()) { continue; }
        let s = signal(&c, Some(&cx), w);
        if s == 0 { continue; }
        let up = s > 0;
        let osc = (start..w).map(|k| c[k]).filter(|v| v.is_finite()).fold(if up { f64::INFINITY } else { f64::NEG_INFINITY }, |a, v| if up { a.min(v) } else { a.max(v) });
        let stop = extreme(&wk, start, w, up);
        // the latest week of the stretch that holds the price extreme
        let k = (start..=w).rev().find(|&k| if up { wk[k].4 <= stop } else { wk[k].3 >= stop }).unwrap_or(w);
        let m = month(k, usize::from(!up));
        let ok = start > 0 && w - k <= 2 && if up { osc <= -75. && matches!(m, 1..=4 | 8..=11) } else { osc >= sell && matches!(m, 3..=5 | 7..=11) };
        let until = if up { usize::MAX } else { until(&wk, w, 4) };
        sellw = (!up && ok).then_some((w + 4, wk[w].4, stop));
        signal_at(&mut ev, &wk[w], up, ok.then_some((stop, until)));
        start = w;
    }
    ev
}

/// Slow %K over `n` bars: 3-bar sums of close-minus-low and of the range.
fn slow_k(bs: &[Bar], n: usize) -> Vec<f64> {
    let part: Vec<(f64, f64)> = (0..bs.len()).map(|w| {
        if w + 1 < n { return (f64::NAN, f64::NAN); }
        let (h, l) = (extreme(bs, w + 1 - n, w, false), extreme(bs, w + 1 - n, w, true));
        (bs[w].5 - l, h - l)
    }).collect();
    (0..bs.len()).map(|w| if w < 2 { f64::NAN } else { 100. * part[w - 2..=w].iter().map(|p| p.0).sum::<f64>() / part[w - 2..=w].iter().map(|p| p.1).sum::<f64>() }).collect()
}

fn stoch_events(x: &Ctx, to: usize, n: usize) -> Vec<Vec<Ev>> {
    let wk = bars(x, to, true);
    let k = slow_k(&wk, n);
    let (buy, sell) = if n == 10 { (20., 80.) } else { (30., 70.) };
    let mut ev = vec![vec![]; to + 1];
    // week %K last fell below the Buy Line; whether it has been above the Sell Line since the last buy setup
    let (mut start, mut high) = (0, false);
    for w in 2..wk.len() {
        if k[w] < buy && !(k[w - 1] < buy) { start = w; }
        high |= k[w] > sell;
        let turn = signal(&k, None, w);
        if turn > 0 && k[w - 1] < buy && start > 0 && (n == 10 || high) {
            ev[wk[w].1].push(Ev::Enter { up: true, lvl: wk[w].3, stop: extreme(&wk, start, w, true), until: usize::MAX });
            high = false;
        }
        if turn < 0 && k[w - 1] > sell { ev[wk[w].1].extend([Ev::Turn { down: true }, Ev::Out { up: true, lvl: wk[w].4 }]); }
    }
    ev
}

/// Oscillator signal at week w: +1 up, -1 down, 0 none. `cross` = crossing of the average, else a turn of the line.
fn signal(d: &[f64], cx: Option<&[f64]>, w: usize) -> i8 {
    let (up, down) = match cx {
        Some(c) => (d[w] > c[w] && d[w - 1] <= c[w - 1], d[w] < c[w] && d[w - 1] >= c[w - 1]),
        None => (w > 1 && d[w] > d[w - 1] && d[w - 1] <= d[w - 2], w > 1 && d[w] < d[w - 1] && d[w - 1] >= d[w - 2]),
    };
    i8::from(up) - i8::from(down)
}

/// Kiss: at the trough (w-1) the oscillator was at or under its average, and the swing before it was above zero.
fn kissed(d: &[f64], cx: &[f64], w: usize, side: f64) -> bool {
    if side * (d[w - 1] - cx[w - 1]) > 0. { return false; }
    // walk back down the leg into the trough to the peak it started from
    let mut k = w - 1;
    while k > 0 && side * (d[k - 1] - d[k]) >= 0. { k -= 1; }
    side * d[k] > 0.
}

fn yen_events(id: &str, x: &Ctx, to: usize, p: &Params) -> Vec<Vec<Ev>> {
    let wk = bars(x, to, true);
    // cents per 100 yen
    let c: Vec<f64> = wk.iter().map(|b| b.5 * 100.).collect();
    let less = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(a, b)| a - b).collect::<Vec<f64>>();
    let d = match id {
        Y310 => { let o = less(&sma(&c, 3), &sma(&c, 10)); let mut a = vec![f64::NAN; o.len()]; for w in 24..o.len() { a[w] = o[w - 15..=w].iter().sum::<f64>() / 16.; } less(&o, &a) }
        YPRICE => less(&c, &sma(&c, 10)),
        _ => macd_spread(&c),
    };
    let cx = sma(&d, 5);
    let line = less(&ema(&c, 12), &ema(&c, 26));
    let (buy, sell) = match id { EXTREME => (-0.23, 0.42), Y310 => (-1.5, p.get("sell").copied().unwrap_or(1.29)), YPRICE => (-2.75, 2.25), _ => (0., 0.) };
    let wait = p.get("wait").copied().unwrap_or(5.).max(1.) as usize;
    let mut ev = vec![vec![]; to + 1];
    // extremes of the oscillator since it last crossed zero; week of the last signal each way
    let (mut lo, mut hi, mut last) = (0f64, 0f64, [0usize; 2]);
    // MACD needs its 26 weeks before anything is read
    for w in 1..wk.len() {
        lo = if d[w] < 0. { lo.min(d[w]) } else { 0. };
        hi = if d[w] > 0. { hi.max(d[w]) } else { 0. };
        if w < 26 { continue; }
        let s = match id { CROSS => signal(&d, Some(&cx), w), EXTREME => signal(&line, None, w), _ => signal(&d, None, w) };
        if s == 0 { continue; }
        let (up, side) = (s > 0, f64::from(s));
        let ok = match id {
            CROSS => side * d[w - 1] < 0.,
            EXTREME => if up { lo < buy } else { hi > sell },
            KISS => kissed(&d, &cx, w, side),
            Y310 | YPRICE => if up { d[w - 1] < buy } else { d[w - 1] > sell },
            _ => true,
        };
        // from the last opposite signal to this week
        let since = &wk[last[usize::from(up)]..=w];
        let stop = if up { since.iter().fold(f64::INFINITY, |m, b| m.min(b.4)) } else { since.iter().fold(f64::NEG_INFINITY, |m, b| m.max(b.3)) };
        last[usize::from(!up)] = w;
        let until = if id == CROSS { until(&wk, w, wait) } else { usize::MAX };
        signal_at(&mut ev, &wk[w], up, ok.then_some((stop, until)));
    }
    ev
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if from >= to || to >= x.r.len() { return None; }
    let ev = if id == GOLD { gold_events(x, to, p.get("wait").copied().unwrap_or(2.).max(1.) as usize) }
        else if YEN.iter().any(|y| y.0 == id) { yen_events(id, x, to, p) }
        else if id == BLEV { bean_levels_events(x, to, p.get("weekly").copied().unwrap_or(0.) >= 0.5) }
        else if id == BCCI { bean_cci_events(x, to) }
        else if id == SP4 { sp4_events(x, to) }
        else if id == OIL { oil_events(x, to, p.get("sell").copied().unwrap_or(100.)) }
        else if id == STOCH { stoch_events(x, to, if p.get("len").copied().unwrap_or(10.) >= 15. { 20 } else { 10 }) } else { return None };
    Some(work(x, from, to, &ev))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn orders_fill_leave_on_the_turn_and_lapse() {
        let rows: Vec<Row> = [(100., 101., 99., 100.), (100., 103., 100., 102.), (102., 104., 101., 101.), (101., 101., 97., 98.)]
            .iter().enumerate().map(|(i, b)| Row { date: format!("2000-01-{:02}", i + 1), ticker: "T".into(), open: b.0, high: b.1, low: b.2, close: b.3, volume: None }).collect();
        let x = Ctx::new(&rows, &rows, &[]);
        let mut ev = vec![vec![]; 4];
        ev[0].push(Ev::Enter { up: true, lvl: 101., stop: 95., until: 2 });
        ev[2].push(Ev::Out { up: true, lvl: 99. });
        let t = work(&x, 0, 3, &ev);
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (1, 101., 3, 99.));
        ev[0] = vec![Ev::Enter { up: true, lvl: 103.5, stop: 95., until: 1 }];
        assert!(work(&x, 0, 3, &ev).is_empty());
    }
    #[test]
    fn oversold_and_hook_setups() {
        let wk: Vec<Bar> = (0..9).map(|i| (i, i, 10., 12., 10. - i as f64 * 0.1, 11.)).collect();
        // down-cross week 2 (low -3), up-cross week 3 (oversold); stays below zero; down week 5, up week 6 (hook)
        let d = [0., 0., -3., -0.4, -0.3, -0.8, -0.2, -0.1, -0.1];
        let got: Vec<usize> = gold_setups(&wk, &d, &[-0.6; 9]).iter().map(|s| s.0).collect();
        assert_eq!(got, vec![3, 6]);
    }
}
