//! Van Tharp: Trade Your Way to Financial Freedom (1st ed., 1999), Super Trader (2009),
//! Developing a Winning Trading System That Fits You (Systems Development Workbook, 2004),
//! Special Report on Money Management. Source books remain distinct. The two internal
//! runnable demonstrations still require instrument and execution review before admission.
//! Sources and bounded content review: library/tharp/.
use crate::connors::{true_range, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

const BOOK: &str = "tharp";

/// Admitted 2026-10-24 (authors/tharp/admission/SOURCE-CONTRACT.md): independent ledgers, US and India, 0 mismatches.
// #1054/#1055 cards joined after their reference run (R4 #1056): authors/k2-1054/ref.py, k2-1055/ref.py.
pub const REVIEWED: &[&str] = &["tharp_random_entry", "tharp_55_21_breakout", "tharp_allen_4_9_18", "tharp_kaufman_ama",
    "tharp_atr_breakout", "tharp_retrace_80", "tharp_mary", "tharp_adx_rise", "tharp_110day_breakout"];

/// Average true range of the last `n` completed Monday-Sunday weeks, as known at the close of each day.
fn weekly_atr(r: &[crate::Row], n: usize) -> Vec<f64> {
    let wk: Vec<i64> = r.iter().map(|b| crate::books::atm00::week_of(&b.date)).collect();
    let (mut tr, mut out) = (Vec::<f64>::new(), vec![f64::NAN; r.len()]);
    let (mut hi, mut lo, mut prev) = (f64::MIN, f64::MAX, f64::NAN);
    for i in 0..r.len() {
        hi = hi.max(r[i].high);
        lo = lo.min(r[i].low);
        if i + 1 == r.len() || wk[i + 1] != wk[i] {
            tr.push(if prev.is_nan() { hi - lo } else { hi.max(prev) - lo.min(prev) });
            (prev, hi, lo) = (r[i].close, f64::MIN, f64::MAX);
        }
        if tr.len() >= n { out[i] = tr[tr.len() - n..].iter().sum::<f64>() / n as f64; }
    }
    out
}
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

pub fn catalogue() -> Vec<StrategyDef> {
    let make = |id, name, group, dir, status, rules, notes| StrategyDef {
        id, name, group, session: 0, dir, status, needs_volume: false, needs_vix: false,
        needs_series: &[], book: match id {
            "tharp_false_breakout" => "tharp_system_workbook",
            "tharp_110day_breakout" => "tharp_super_trader",
            _ => BOOK,
        }, rules, notes, claim: None,
    };
    vec![
        make("tharp_random_entry", "Random entry + 3x volatility trailing stop", "TYW ch. 8 · Trying to beat random entry", "Long/Short", Status::Live,
            &["E|\"he was always in the market, either long or short, based upon a random signal. As soon as he got an exit signal, he'd reenter the market again based upon the random signal.\" (TYW p.200)",
              "E|Coin flip: fixed-seed splitmix64 draw per entry, top bit 1 = long, 0 = short. [Not from the book: a reproducible stand-in for the coin; vary p.seed for other runs]",
              "E|Enter at the close of the first bar of the test window, and again at the close of every stop-out day (always in the market). [Book silent on the fill; daily-bar reading of 'as soon as']",
              "F|TYW p.200 specifies a 10-day exponential average of true range. This implementation uses ordinary EMA alpha = 2/(n+1), default n=10; the first n true ranges seed its mean. Seed choice is a declared implementation convention. Wilder-10 (alpha 0.1), Workbook EMA-19 and Super Trader's 20-day ATR are separate source specifications, not equivalent TYW settings.",
              "X|TYW p.200: the initial stop is three times that source volatility reading. Workbook p.83 has a separate EMA-19 volatility specification and is not this TYW definition.",
              "X|\"the same three-times-volatility stop was trailed from the close. However, the stop could only move in our favor.\" (TYW p.200). Recomputed after each close: long stop = max(stop, close - 3V), short = min(stop, close + 3V).",
              "X|Stop is a resting order: long exits when low <= stop, short when high >= stop; fill at the stop, or at the open if the bar gaps through it. Not checked on the entry bar. [Book silent; vault convention]",
              "A|\"We also used a 1 percent risk model for our position-sizing system\" (TYW p.200): position = 1% of equity / (3V / entry price) as a fraction of equity. p.risk_pct = 0 gives the one-unit (full-equity) run."],
            "p.exits=1 (TYW p.298): adds a one-day exit at 2 x volatility against from yesterday's close, and after a 4R close the trail moves to 1.6 x volatility and is the only exit; volatility = this card's EMA. TYW p.199-202, 257-258. The supplied source's 10-day exponential average has ordinary EMA alpha 2/11; the former Wilder-10 implementation was not equivalent. Workbook EMA-19 and Super Trader's 20-day ATR are distinct sources and are not silently selected by changing this EMA period. The reported 10-futures, $100-cost, multi-run and 1%-account-risk experiments are not reproduced by one price series and a chosen RNG seed. Admitted 2026-10-24 as a declared application on indices, ETFs and stocks (US and India): one price series per run, the 1% risk weight as printed, no costs; the book's futures portfolio results are not claimed."),
        make("tharp_allen_4_9_18", "R.C. Allen 4/9/18 averages with a neutral zone", "TYW ch. 9 · Moving averages", "Long/Short", Status::Live,
            &["E|\"When the 4-day and 9-day averages have both crossed the 18-day average, you would enter the market\" (TYW p.255): the first close with both SMA(4) and SMA(9) above SMA(18) is a buy, both below a sell; fill at that close.",
              "X|\"When the 4-day signal crosses back across the 9, you get an exit signal.\" (TYW p.255): long ends at the close where SMA(4) crosses below SMA(9) (yesterday at or above), short where it crosses above; a trade opened with the 4 already across the 9 waits for the next cross.",
              "X|\"you don't get a new entry signal until both the 4 and the 9 are on the same side of the 18-day average\" (TYW p.255). Read as: a new entry needs the pair to arrive on one side of the 18 again (not to have stayed there since the exit). [Declared choice]"],
            "TYW p.255-256. Close fills are a declared convention."),
        make("tharp_atr_breakout", "0.7 x ATR breakout, 0.4 stop, 0.6 target", "TYW ch. 13 · Trader 3", "Long/Short", Status::Live,
            &["E|\"when the market moves either up or down by 0.7 times the average true range of the last five days, you'll enter\" (TYW p.360), measured from the prior close (p.250). Stop orders both sides; the first one reached is taken and the other cancelled. p.k = 0.8 is the p.250 version.",
              "X|Stop 0.4 x ATR and profit objective 0.6 x ATR from the fill (TYW p.360)."],
            "Worked example with illustrative statistics (TYW p.360). The order of entry, stop and target inside one day is unknown on daily bars for 76% of SPY trades, so the card is published only on the 1-minute window (R4 #175, #240). Labelled choices: average of the last 5 true ranges; one order cancels the other."),
        make("tharp_retrace_80", "80-day breakout, enter after the retracement, 10R then give back 20%", "TYW ch. 13 · Trader 1", "Long/Short", Status::Live,
            &["F|\"You decide to use an 80-day channel breakout as a setup.\" (TYW p.359)",
              "E|\"You then enter after a retracement, putting your stop just below the retracement.\" (p.359) Read as: after the breakout, the first close against it starts the retracement; the first close back in its direction is the entry, at that close.",
              "X|Stop at the extreme of the retracement, no offset.",
              "X|\"Once your 10R profit is attained, you then have a 20 percent retracement stop\" (p.359): from then on give back 20% of the best open profit."],
            "Labelled choices: retracement definition (the breakout bar itself can start it, and a setup stays open until an opposite breakout); no stop offset; 20% of the best open profit; both sides."),
        make("tharp_mary", "Channel breakout, 20-day-low or 3 x weekly volatility stop", "TYW ch. 11 · Mary", "Long/Short", Status::Live,
            &["E|\"Her entry is a channel breakout.\" (TYW p.308)",
              "X|\"Her initial stop is right below the low of the last 20 days or three times the weekly volatility, whichever is bigger.\" (p.308) Bigger = the farther stop.",
              "X|\"She also keeps a trailing stop equal to three times the weekly volatility. And when her trailing stop is closer than her initial stop, then the trailing stop becomes her primary exit.\" (p.308) Trailed from each close after entry."],
            "Labelled choices: 55-day breakout; weekly volatility = 10-day average of the 5-day high-low range; resting intraday stop; short side mirrored. The stop is not tested on the entry day. A day that breaks both 55-day extremes is skipped (daily bars do not say which came first): 0 such days on SPY, DIA and IWM. The page's remark that the initial stop can be tighter than the trailing one does not follow from the farther reading."),
        make("tharp_adx_rise", "ADX rise entry, direction from DI+ / DI-", "TYW ch. 9 · Directional movement", "Long/Short", Status::Live,
            &["E|\"Enter in the direction of the market movement when the ADX increases more than 4 points in two days.\" (TYW p.254). p.trigger = 1: \"when the ADX reaches the highest value of the last 10 days\" (p.254).",
              "X|3 x volatility trailing stop from the close (TYW p.200)."],
            "The page leaves direction and exit open. Labelled choices: direction = the larger of DI+ and DI-; DMI period 14; exit = the book's 3 x volatility trail. Fill at the close."),
        make("tharp_55_21_breakout", "55/21-day channel breakout", "TYW ch. 12 · The system used for position sizing", "Long/Short", Status::Live,
            &["E|\"it enters the market on a stop order if the market makes a new 55-day high (long) or a new 55-day low (short).\" (TYW p.286; Special Report p.15). Long trigger: high > highest high of the previous 55 bars, fill at that level or the open if gapped above; short symmetric.",
              "X|\"The stop, for both the initial risk and profit taking, is a 21-day trailing stop on the other side of the market. ... if you go long and the market hits a 21-day low, you exit. If you are short and the market makes a new 21-day high, you exit.\" (TYW p.286)",
              "X|\"This stop is recalculated each day, and it is always moved in your favor\" (TYW p.286): long stop = max(stop, lowest low of the previous 21 bars); exit when low <= stop, fill at stop or the open if gapped below. Short symmetric. Not checked on the entry bar.",
              "E|After an exit the system waits for the next 55-day breakout; an opposite breakout on the exit bar enters at once. A bar that breaks both 55-day extremes while flat is skipped (order unknown). [Book silent]",
              "A|Sizing (non-default variants from ch. 12): p.sizing=1 percent risk (Model 3: weight = pct% x entry / |entry - stop|), p.sizing=2 percent volatility (Model 4: weight = pct% x entry / 20-day SMA of true range at the prior close). Default p.sizing=0 = full equity per trade (book reports no single default model)."],
            "TYW p.286-297 (Tables 12-2, 12-4, 12-6); Special Report on Money Management (same system, same tables); Workbook p.111-113. Book results: 10 commodities 1981-1991, $1M start, one table per sizing model; not reproducible on a single index. A one-symbol unit-exposure OHLC diagnostic would be a separate market adaptation. Admitted 2026-10-24 as a declared application on indices, ETFs and stocks (US and India) with one unit per trade (sizing models as options); the book's futures portfolio tables are not claimed."),
        make("tharp_gallacher_10day", "Gallacher 10-day channel breakout (fundamental)", "TYW ch. 8-10 · Common systems", "Long/Short",
            Status::NotTestable("needs fundamental setup: Gallacher only takes 10-day breakouts in the direction the fundamentals predict (TYW p.229, 251, 269); a bare 10-day reversal would drop a stated rule"),
            &["F|Fundamentals must be set up for the market to move in a particular direction (TYW p.229)", "E|Enter on a 10-day channel breakout in that direction (TYW p.251)", "X|Exit on a 10-day channel breakout in the opposite direction (TYW p.269)"], "Not testable: fundamentals are judgement/data the book does not define."),
        make("tharp_foolish_four", "Motley Fool Foolish Four", "TYW ch. 7-10 · Common systems", "Long",
            Status::NeedsData("a history of the Dow 30 members and their dividend yields, which is not in the vault: the Foolish Four picks the ten highest-yielding Dow Jones Industrials by yield (TYW p.226, p.267-268)"),
            &["F|Ten highest-yielding Dow Jones Industrials; take the 2nd-5th lowest priced (TYW p.226, 267)", "E|Buy at the market on the first business day of the year (TYW p.226)", "X|Rebalance once a year; exit stocks that no longer qualify (TYW p.267-268)"], "Single-index data cannot run a Dow-stock selection."),
        make("tharp_oneil_canslim", "William O'Neil CANSLIM", "TYW ch. 7-10 · Common systems", "Long",
            Status::NotTestable("rules not fully defined: discretionary chart patterns (cup and handle, bases of 7 weeks to 15 months, TYW p.225) plus fundamental CANSLIM screens; the exit is tempered by '36 other selling rules' (p.266)"),
            &["E|Breakout from a 7-week to 15-month consolidation (cup and handle etc.) on volume 50% above average (TYW p.225)", "X|Never let a stock go against you by more than 7-8% (TYW p.249)", "X|Take a 20% profit, tempered by 36 other selling rules (TYW p.266)"], "Pattern recognition is judgement; rules incomplete in this book."),
        make("tharp_kaufman_ama", "Kaufman adaptive average with a deviation filter", "TYW ch. 9, 13 · Adaptive entry", "Long/Short", Status::Live,
            &["F|Adaptive average: efficiency over 10 days, speeds 2 and 30 days, smoothing constant squared (TYW p.263-264, p.230).",
              "E|\"Add the filter to the lowest price in a downtrend for a buy signal, and subtract the filter from the highest price in an uptrend for a sell signal.\" \"Price\" read as the average's value; filter = p.filter% x standard deviation of the 1-day average change over 20 days, 10% futures, 100% equities (TYW p.265). Fill at that close.",
              "X|p.exit=0: reverse on the opposite signal (TYW p.301). p.exit=1: 3 x volatility trailing stop from the close as the only exit, initial and trailing (TYW p.359; volatility = 10-day EMA of true range, TYW p.200).",
              "X|p.eff_exit > 0: also leave when the efficiency ratio reaches it (\"a very high value such as 0.8\", TYW p.301). Default off."],
            "TYW p.263-265, 301, 359-360. Close fills, the average's extreme as the filter base and the 30-bar warm-up are declared choices."),
        make("tharp_roberts_123", "Ken Roberts 1-2-3 reversal", "TYW ch. 8-10 · Common systems", "Long/Short",
            Status::NotTestable("rules not fully defined: the 1-2-3 pattern points and the consolidation trailing stop are chart judgement (TYW p.229, p.252)"),
            &["F|9-month high or low, then a 1-2-3 reversal (TYW p.229)", "E|Enter when price passes point 2 (TYW p.229, 252)", "X|Stop just beyond point 1; trail below new consolidations (TYW p.252, 269)"], "Not mechanical as described."),
        make("tharp_false_breakout", "False breakout entry (Workbook)", "Workbook 2-2 · Entry techniques", "Long/Short",
            Status::NotTestable("duplicate of ss_turtle_soup (decision #277, lane K74: the same 20-day-low false breakout, live from Street Smarts); rules not fully defined: no profit exit (\"some trades will last 2 to 3 hours, others will last days\", Systems Development Workbook p.75); the entry idea runs in the vault as ss_turtle_soup"),
            &["E|Today makes a 20-day low; the previous low was not within the last 5 days; buy stop 8 ticks above the previous 20-day low, good today only (Workbook p.75)", "X|If filled, GTC sell stop just under today's low (Workbook p.75)"], "Exit rule missing."),
        make("tharp_110day_breakout", "110-day breakout, weekly-volatility stop", "Super Trader ch. 13 · Simple system idea", "Long",
            Status::Live,
            &["E|\"buying on a 110-day channel breakout\" (Super Trader p.213): buy stop at the highest high of the previous 110 days, at the open if it gaps above",
              "X|\"using the weekly volatility as a worst-case exit, trailing it from the close as a profit-taking stop\" (p.213): stop = entry - 1 x weekly volatility, raised after each close to close - 1 x weekly volatility, never lowered; not tested on the entry day",
              "A|\"not risking more than 1% of his equity on any trade\" (p.213): position = 1% of equity / (stop distance / entry price); risk_pct = 0 gives one full-equity unit"],
            "Entry day: a close at or below the stop leaves that day; a low that reaches the stop with a close back above it is not counted as a stop (0 such trades on SPY, QQQ, SPX). [3 counted unstated readings (R4 #1092)] (1) the breakout is a high above the highest high of the previous 110 days, filled at that level or the open (param test=1: a close above the highest close, filled at that close); (2) weekly volatility is the average true range of the last 10 completed weeks (param weeks); (3) the stop rests in the market (param on_close=1: tested on the close and filled there). The multiple is 1 as printed (param mult, 1 to 4). No re-entry on the exit day. The book gives this as a simple system for one broker, with no results, so nothing is verified."),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "tharp_random_entry" => ("tharp_random", "Random entry", "3x volatility trailing stop, 1% risk"),
        "tharp_55_21_breakout" => ("tharp_breakout", "Channel breakout", "55-day entry / 21-day trailing stop"),
        "tharp_gallacher_10day" => ("tharp_breakout", "Channel breakout", "Gallacher 10-day (fundamental)"),
        "tharp_allen_4_9_18" => ("tharp_averages", "Moving averages", "4/9/18 with neutral zone"),
        "tharp_kaufman_ama" => ("tharp_averages", "Moving averages", "Kaufman adaptive"),
        "tharp_atr_breakout" => ("tharp_breakout", "Channel breakout", "0.7 ATR volatility breakout"),
        "tharp_retrace_80" => ("tharp_breakout", "Channel breakout", "80-day, after retracement"),
        "tharp_mary" => ("tharp_breakout", "Channel breakout", "weekly-volatility stop"),
        "tharp_adx_rise" => ("tharp_averages", "Moving averages", "ADX rise entry"),
        "tharp_110day_breakout" => ("tharp_breakout", "Channel breakout", "110-day breakout, weekly-volatility stop"),
        "tharp_foolish_four" | "tharp_oneil_canslim" | "tharp_roberts_123" | "tharp_false_breakout" =>
            ("tharp_common", "Common systems reviewed", ""),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        "tharp_random_entry" => Some(vec![
            p("atr_n", "True-range EMA days (TYW default 10; other sources are separate)", 10., 5., 30., 1.),
            p("mult", "Stop = multiple of volatility", 3., 2., 4., 0.1),
            p("risk_pct", "Percent risk per trade (0 = full-equity unit)", 1., 0., 3., 0.25),
            p("seed", "Coin-flip seed [Not from the book]", 1., 1., 1000., 1.),
            p("exits", "Exits: 0 trailing stop only, 1 the three exits of p.298", 0., 0., 1., 1.),
        ]),
        "tharp_allen_4_9_18" => Some(vec![
            p("fast", "Fast average", 4., 2., 8., 1.),
            p("mid", "Middle average", 9., 5., 15., 1.),
            p("slow", "Slow average", 18., 12., 40., 1.),
        ]),
        "tharp_kaufman_ama" => Some(vec![
            p("filter", "Filter, % of 20-day deviation (futures 10, equities 100)", 100., 0., 200., 10.),
            p("exit", "Exit: 0 opposite signal, 1 3x volatility trailing stop", 0., 0., 1., 1.),
            p("eff_exit", "Exit when efficiency reaches (0 = off)", 0., 0., 1., 0.05),
        ]),
        "tharp_55_21_breakout" => Some(vec![
            p("entry_n", "Entry breakout days", 55., 20., 100., 5.),
            p("exit_n", "Trailing stop days", 21., 5., 55., 1.),
            p("sizing", "Sizing: 0 full equity, 1 percent risk, 2 percent volatility", 0., 0., 2., 1.),
            p("pct", "Percent of equity for sizing 1/2", 1., 0.25, 5., 0.25),
        ]),
        "tharp_110day_breakout" => Some(vec![
            p("entry_n", "Breakout days (printed 110)", 110., 55., 220., 5.),
            p("weeks", "Weeks averaged for weekly volatility", 10., 4., 26., 1.),
            p("mult", "Stop = multiple of weekly volatility (printed: the volatility itself)", 1., 1., 4., 0.5),
            p("test", "Breakout: 0 high above the highest high, 1 close above the highest close", 0., 0., 1., 1.),
            p("on_close", "Stop: 0 resting in the market, 1 tested on the close", 0., 0., 1., 1.),
            p("risk_pct", "Percent risk per trade (0 = full-equity unit)", 1., 0., 3., 0.25),
        ]),
        "tharp_atr_breakout" => {
            let mut v = vec![p("k", "Entry distance, x ATR(5): 0.7 (p.360) or 0.8 (p.250)", 0.7, 0.5, 1.5, 0.1)];
            crate::intraday_ep6::add_param(id, &mut v);
            Some(v)
        }
        "tharp_retrace_80" => Some(vec![
            p("n", "Channel days", 80., 20., 120., 5.),
            p("give", "Percent of open profit given back after 10R", 20., 10., 50., 5.),
        ]),
        "tharp_mary" => Some(vec![
            p("n", "Entry breakout days", 55., 20., 120., 5.),
            p("mult", "Stop = multiple of weekly volatility", 3., 2., 4., 0.5),
        ]),
        "tharp_adx_rise" => Some(vec![p("trigger", "0 = ADX up more than 4 in two days, 1 = ADX at a 10-day high", 0., 0., 1., 1.)]),
        _ => None,
    }
}

/// splitmix64; the coin is the top bit. Mirrored in library/tharp/verify/oracle.py.
fn splitmix(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn open_trade(dir: f64, i: usize, px: f64, w: f64, kind: &'static str) -> Trade {
    Trade { dir, legs: vec![Leg { i, px, w }], exit_i: i, exit_px: px, reason: String::new(), entry_kind: kind, signal_i: i, open: false, exits: vec![] }
}

fn close_trade(mut t: Trade, i: usize, px: f64, reason: &str) -> Trade {
    t.exit_i = i;
    t.exit_px = px;
    t.signal_i = i;
    t.reason = reason.into();
    t
}

// TYW p.200 specifies exponential averaging, not Wilder's alpha=1/n.
// Source seeding is unspecified; this diagnostic seeds with the first n TRs.
fn true_range_ema(r: &[crate::Row], n: usize) -> Vec<f64> {
    let tr = true_range(r);
    let mut out = vec![f64::NAN; tr.len()];
    if n == 0 || tr.len() < n { return out; }
    let mut value = tr[..n].iter().sum::<f64>() / n as f64;
    if !value.is_finite() { return out; }
    out[n - 1] = value;
    let alpha = 2.0 / (n as f64 + 1.0);
    for i in n..tr.len() {
        value += alpha * (tr[i] - value);
        out[i] = value;
    }
    out
}

/// Kaufman efficiency ratio over 10 bars; 1 while there is not enough history.
fn efficiency(c: &[f64]) -> Vec<f64> {
    (0..c.len()).map(|i| {
        if i < 10 { return 1.; }
        let noise: f64 = (i - 9..=i).map(|k| (c[k] - c[k - 1]).abs()).sum();
        if noise == 0. { 1. } else { (c[i] - c[i - 10]).abs() / noise }
    }).collect()
}

fn adaptive_average(c: &[f64], er: &[f64]) -> Vec<f64> {
    let mut a = c.to_vec();
    for i in 1..a.len() {
        let sc = (er[i] * (0.666 - 0.0645) + 0.0645f64).powi(2);
        a[i] = a[i - 1] + sc * (c[i] - a[i - 1]);
    }
    a
}

/// +1 when the average rises `pct` deviations above its low of the downtrend, -1 on the mirror (TYW p.265).
fn filter_signals(a: &[f64], pct: f64) -> Vec<f64> {
    let mut sig = vec![0.; a.len()];
    let (mut trend, mut lo, mut hi) = (0, f64::INFINITY, f64::NEG_INFINITY);
    for i in 30..a.len() {
        let w: Vec<f64> = (i - 19..=i).map(|k| a[k] - a[k - 1]).collect();
        let m = w.iter().sum::<f64>() / 20.;
        let f = pct * (w.iter().map(|d| (d - m) * (d - m)).sum::<f64>() / 20.).sqrt();
        lo = if lo.is_finite() { lo.min(a[i]) } else { a[i] };
        hi = if hi.is_finite() { hi.max(a[i]) } else { a[i] };
        if trend <= 0 && a[i] - lo > f {
            trend = 1;
            sig[i] = 1.;
            hi = a[i];
        } else if trend >= 0 && hi - a[i] > f {
            trend = -1;
            sig[i] = -1.;
            lo = a[i];
        }
    }
    sig
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let schema = params(id)?;
    if from > to || to >= x.r.len() {
        return None;
    }
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let mut out = vec![];
    if id == "tharp_random_entry" {
        let (n, mult, risk) = (g("atr_n").round().max(1.) as usize, g("mult"), g("risk_pct") / 100.);
        let v = true_range_ema(x.r, n);
        let multi = g("exits") >= 0.5;
        let mut tight = false;
        let mut rng = g("seed").round().max(0.) as u64;
        let mut cur: Option<(Trade, f64)> = None;
        for i in from..=to {
            if let Some((t, stop)) = cur.as_mut() {
                let mut level = *stop;
                if multi && !tight {
                    let day = x.c[i - 1] - t.dir * 2. * v[i - 1];
                    level = if t.dir > 0. { level.max(day) } else { level.min(day) };
                }
                let hit = if t.dir > 0. { x.l[i] <= level } else { x.h[i] >= level };
                if !hit {
                    tight = tight || (multi && t.dir * (x.c[i] - t.legs[0].px) >= 4. * mult * v[t.legs[0].i]);
                    let s = x.c[i] - t.dir * if tight { 1.6 } else { mult } * v[i];
                    *stop = if t.dir > 0. { stop.max(s) } else { stop.min(s) };
                    continue;
                }
                let px = if t.dir > 0. { x.o[i].min(level) } else { x.o[i].max(level) };
                let why = if multi { "nearest of the three exits".into() } else { format!("{mult}x volatility trailing stop") };
                out.push(close_trade(cur.take().unwrap().0, i, px, &why));
            }
            if i < to && v[i].is_finite() && v[i] > 0. {
                let dir = if splitmix(&mut rng) >> 63 == 1 { 1. } else { -1. };
                let dist = mult * v[i];
                let w = if risk > 0. { risk * x.c[i] / dist } else { 1. };
                tight = false;
                cur = Some((open_trade(dir, i, x.c[i], w, "close"), x.c[i] - dir * dist));
            }
        }
        if let Some((t, _)) = cur {
            let mut t = close_trade(t, to, x.c[to], "open");
            t.open = true;
            out.push(t);
        }
    } else if id == "tharp_allen_4_9_18" {
        let (nf, nm, ns) = (g("fast").round().max(1.) as usize, g("mid").round().max(1.) as usize, g("slow").round().max(1.) as usize);
        let warm = nf.max(nm).max(ns);
        let avg = |i: usize, n: usize| x.c[i + 1 - n..=i].iter().sum::<f64>() / n as f64;
        let side = |i: usize| {
            let (f, m, s) = (avg(i, nf), avg(i, nm), avg(i, ns));
            let gt = |a: f64, b: f64| crate::connors::dm_gt(a, b, x.c[i]); // equal averages are equal (R4 #928)
            if gt(f, s) && gt(m, s) { 1. } else if gt(s, f) && gt(s, m) { -1. } else { 0. }
        };
        let mut cur: Option<Trade> = None;
        for i in from.max(warm)..=to {
            if let Some(t) = cur.as_ref() {
                // R4 #1088: exit on the cross, not on the state: yesterday on the trade's side or equal, today beyond
                let long = t.dir > 0.;
                let against = |k: usize| { let (f, m) = (avg(k, nf), avg(k, nm)); crate::connors::dm_gt(if long { m } else { f }, if long { f } else { m }, x.c[k]) };
                if against(i) && !against(i - 1) {
                    out.push(close_trade(cur.take().unwrap(), i, x.c[i], "fast average crossed back over the middle one"));
                }
            }
            let d: f64 = side(i);
            if cur.is_none() && i < to && d != 0. && side(i - 1) != d {
                cur = Some(open_trade(d, i, x.c[i], 1., "close"));
            }
        }
        if let Some(t) = cur {
            let mut t = close_trade(t, to, x.c[to], "open");
            t.open = true;
            out.push(t);
        }
    } else if id == "tharp_kaufman_ama" {
        let (pct, vstop, eff) = (g("filter") / 100., g("exit") >= 0.5, g("eff_exit"));
        let c: Vec<f64> = x.r.iter().map(|r| r.close).collect();
        let er = efficiency(&c);
        let ama = adaptive_average(&c, &er);
        let sig = filter_signals(&ama, pct);
        let v = true_range_ema(x.r, 10);
        let mut cur: Option<(Trade, f64)> = None;
        for i in from..=to {
            let mut left = 0.; // side closed by the efficiency exit on this bar: not re-entered
            if let Some((t, stop)) = cur.as_mut() {
                let d = t.dir;
                let hit = vstop && if d > 0. { x.l[i] <= *stop } else { x.h[i] >= *stop };
                if hit {
                    let px = if d > 0. { x.o[i].min(*stop) } else { x.o[i].max(*stop) };
                    out.push(close_trade(cur.take().unwrap().0, i, px, "3x volatility trailing stop"));
                } else {
                    let s = x.c[i] - d * 3. * v[i];
                    *stop = if d > 0. { stop.max(s) } else { stop.min(s) };
                    if eff > 0. && er[i] >= eff {
                        out.push(close_trade(cur.take().unwrap().0, i, x.c[i], "efficiency ratio reached the exit level"));
                        left = d;
                    } else if !vstop && sig[i] == -d {
                        out.push(close_trade(cur.take().unwrap().0, i, x.c[i], "opposite filtered turn"));
                    }
                }
            }
            if cur.is_none() && i < to && sig[i] != 0. && sig[i] != left && (!vstop || v[i] > 0.) {
                let stop = x.c[i] - sig[i] * 3. * v[i];
                cur = Some((open_trade(sig[i], i, x.c[i], 1., "close"), stop));
            }
        }
        if let Some((t, _)) = cur {
            let mut t = close_trade(t, to, x.c[to], "open");
            t.open = true;
            out.push(t);
        }
    } else if id == "tharp_110day_breakout" {
        let (en, weeks, mult) = (g("entry_n").round().max(1.) as usize, g("weeks").round().max(1.) as usize, g("mult"));
        let (on_high, on_close, risk) = (g("test") < 0.5, g("on_close") >= 0.5, g("risk_pct") / 100.);
        let v = weekly_atr(x.r, weeks);
        let mut cur: Option<(Trade, f64)> = None;
        for i in from.max(en)..=to {
            if let Some((t, stop)) = cur.as_mut() {
                let hit = if on_close { x.c[i] <= *stop } else { x.l[i] <= *stop };
                if !hit { *stop = stop.max(x.c[i] - mult * v[i]); continue; }
                let px = if on_close { x.c[i] } else { x.o[i].min(*stop) };
                out.push(close_trade(cur.take().unwrap().0, i, px, "weekly-volatility trailing stop"));
                continue; // no re-entry on the exit day
            }
            let over = |s: &[f64]| s[i - en..i].iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let (hit, px, kind) = if on_high { (x.h[i] > over(&x.h), x.o[i].max(over(&x.h)), "stop") } else { (x.c[i] > over(&x.c), x.c[i], "close") };
            // weekly volatility known before the entry: the previous day's close
            let dist = mult * v[i - 1];
            if hit && dist > 0. {
                let w = if risk > 0. { risk * px / dist } else { 1. };
                let (t, first) = (open_trade(1., i, px, w, kind), px - dist);
                // a close at or below the stop leaves that day; else the trail starts with the entry day's close
                if x.c[i] <= first { out.push(close_trade(t, i, if on_close { x.c[i] } else { first }, "weekly-volatility stop on the entry day")); }
                else { cur = Some((t, first.max(x.c[i] - mult * v[i]))); }
            }
        }
        if let Some((t, _)) = cur {
            let mut t = close_trade(t, to, x.c[to], "open");
            t.open = true;
            out.push(t);
        }
    } else if id == "tharp_55_21_breakout" {
        let (en, xn) = (g("entry_n").round().max(1.) as usize, g("exit_n").round().max(1.) as usize);
        let (sizing, pct) = (g("sizing").round() as i32, g("pct") / 100.);
        let tr = true_range(x.r);
        let hh = |i: usize, k: usize| x.h[i - k..i].iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let ll = |i: usize, k: usize| x.l[i - k..i].iter().copied().fold(f64::INFINITY, f64::min);
        let mut cur: Option<(Trade, f64)> = None;
        for i in from.max(en.max(xn).max(20))..=to {
            let mut exited = 0.;
            if let Some((t, stop)) = cur.as_mut() {
                if i > t.legs[0].i {
                    *stop = if t.dir > 0. { stop.max(ll(i, xn)) } else { stop.min(hh(i, xn)) };
                    let hit = if t.dir > 0. { x.l[i] <= *stop } else { x.h[i] >= *stop };
                    if hit {
                        let px = if t.dir > 0. { x.o[i].min(*stop) } else { x.o[i].max(*stop) };
                        exited = t.dir;
                        out.push(close_trade(cur.take().unwrap().0, i, px, &format!("{xn}-day trailing stop")));
                    }
                }
            }
            if cur.is_some() {
                continue;
            }
            let (up_hit, dn_hit) = (x.h[i] > hh(i, en), x.l[i] < ll(i, en));
            let (up, dn) = if exited > 0. { (false, dn_hit) } else if exited < 0. { (up_hit, false) } else { (up_hit && !dn_hit, dn_hit && !up_hit) };
            if !(up || dn) {
                continue;
            }
            let (dir, px, stop) = if up { (1., x.o[i].max(hh(i, en)), ll(i, xn)) } else { (-1., x.o[i].min(ll(i, en)), hh(i, xn)) };
            let w = match sizing {
                1 => pct * px / (dir * (px - stop)),
                2 => pct * px / (tr[i - 20..i].iter().sum::<f64>() / 20.),
                _ => 1.,
            };
            cur = Some((open_trade(dir, i, px, w, "stop"), stop));
        }
        if let Some((t, _)) = cur {
            let mut t = close_trade(t, to, x.c[to], "open");
            t.open = true;
            out.push(t);
        }
    } else if id == "tharp_atr_breakout" {
        let Some((from, to)) = crate::intraday_ep6::window(id, x, from, to, p) else { return Some(vec![]) }; // #243 (c)
        let (k, on) = (g("k"), crate::intraday_ep6::on(id, p));
        let tr = true_range(x.r);
        let mut s = Bracket { up: 0., dn: 0., stp: 0., tgt: 0., pos: None, done: None };
        let mut cur: Option<(Trade, crate::intraday_ep6::Day)> = None;
        for i in from.max(6)..=to {
            if cur.is_none() {
                let a = tr[i - 5..i].iter().sum::<f64>() / 5.;
                if !(a > 0.) { continue; }
                s = Bracket { up: x.c[i - 1] + k * a, dn: x.c[i - 1] - k * a, stp: 0.4 * a, tgt: 0.6 * a, pos: None, done: None };
                if x.o[i] >= s.up { s.pos = Some((1., x.o[i])); } else if x.o[i] <= s.dn { s.pos = Some((-1., x.o[i])); }
                if let Some((d, px)) = s.pos { cur = Some((open_trade(d, i, px, 1., "stop"), crate::intraday_ep6::Day::Plain)); }
            } else if let Some((d, e)) = s.pos {
                // the open against a standing stop or target
                if d * (x.o[i] - e) <= -s.stp { s.done = Some((x.o[i], false)); } else if d * (x.o[i] - e) >= s.tgt { s.done = Some((x.o[i], true)); }
            }
            let day = crate::intraday_ep6::resolve(x, i, on, crate::intraday_ep6::ts_high_first(x.o[i], x.h[i], x.l[i]), &mut s,
                |z, hf| z.walk(&crate::intraday_ep6::bar_segs(x.o[i], x.h[i], x.l[i], x.c[i], hf)), |z, segs| z.walk(segs));
            if cur.is_none() {
                if let Some((d, px)) = s.pos { cur = Some((open_trade(d, i, px, 1., "stop"), day)); }
            }
            if let Some((_, od)) = cur.as_mut() { *od = od.worst(day); }
            if let Some((px, hit_target)) = s.done {
                let (t, od) = cur.take().unwrap();
                let mut t = close_trade(t, i, px, if hit_target { "0.6 x ATR profit objective" } else { "0.4 x ATR stop" });
                crate::intraday_ep6::mark(&mut t, od);
                out.push(t);
                s.done = None;
                s.pos = None;
            }
        }
        if let Some((t, _)) = cur {
            let mut t = close_trade(t, to, x.c[to], "open");
            t.open = true;
            out.push(t);
        }
    } else if id == "tharp_retrace_80" {
        let (n, give) = (g("n").round().max(2.) as usize, g("give") / 100.);
        let hh = |i: usize| x.h[i - n..i].iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let ll = |i: usize| x.l[i - n..i].iter().copied().fold(f64::INFINITY, f64::min);
        // setup: (side, extreme of the retracement once it has started)
        let mut setup: Option<(f64, Option<f64>)> = None;
        // position: trade, stop, initial risk, best price
        let mut cur: Option<(Trade, f64, f64, f64)> = None;
        for i in from.max(n)..=to {
            if let Some((t, stop, risk, best)) = cur.as_mut() {
                let d = t.dir;
                if if d > 0. { x.l[i] <= *stop } else { x.h[i] >= *stop } {
                    let px = if d > 0. { x.o[i].min(*stop) } else { x.o[i].max(*stop) };
                    out.push(close_trade(cur.take().unwrap().0, i, px, "stop"));
                } else {
                    *best = if d > 0. { best.max(x.h[i]) } else { best.min(x.l[i]) };
                    let gain = d * (*best - t.legs[0].px);
                    if gain >= 10. * *risk - 1e-9 * t.legs[0].px { // exact decimal ties count as reached
                        let s = t.legs[0].px + d * (1. - give) * gain;
                        *stop = if d > 0. { stop.max(s) } else { stop.min(s) };
                    }
                    continue;
                }
            }
            let (up, dn) = (x.h[i] > hh(i), x.l[i] < ll(i));
            if up != dn {
                let d = if up { 1. } else { -1. };
                if !matches!(setup, Some((s, _)) if s == d) { setup = Some((d, None)); }
            }
            if let Some((d, pull)) = setup {
                let far = if d > 0. { x.l[i] } else { x.h[i] };
                let move_ = d * (x.c[i] - x.c[i - 1]);
                match pull {
                    None if move_ < 0. => setup = Some((d, Some(far))),
                    None => {}
                    Some(e) => {
                        let e = if d > 0. { e.min(far) } else { e.max(far) };
                        setup = Some((d, Some(e)));
                        let risk = d * (x.c[i] - e);
                        if move_ > 0. && risk > 0. && i < to {
                            cur = Some((open_trade(d, i, x.c[i], 1., "close"), e, risk, x.c[i]));
                            setup = None;
                        }
                    }
                }
            }
        }
        if let Some((t, ..)) = cur {
            let mut t = close_trade(t, to, x.c[to], "open");
            t.open = true;
            out.push(t);
        }
    } else if id == "tharp_mary" {
        let (n, mult) = (g("n").round().max(20.) as usize, g("mult"));
        let hh = |i: usize, k: usize| x.h[i - k..i].iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let ll = |i: usize, k: usize| x.l[i - k..i].iter().copied().fold(f64::INFINITY, f64::min);
        let weekly = |i: usize| (i - 9..=i).map(|k| hh(k + 1, 5) - ll(k + 1, 5)).sum::<f64>() / 10.;
        let mut cur: Option<(Trade, f64)> = None;
        for i in from.max(n.max(20))..=to {
            let mut exited = 0.;
            if let Some((t, stop)) = cur.as_mut() {
                let d = t.dir;
                if if d > 0. { x.l[i] <= *stop } else { x.h[i] >= *stop } {
                    let px = if d > 0. { x.o[i].min(*stop) } else { x.o[i].max(*stop) };
                    exited = d;
                    out.push(close_trade(cur.take().unwrap().0, i, px, "stop (20-day extreme or weekly-volatility trail)"));
                } else {
                    let s = x.c[i] - d * mult * weekly(i);
                    *stop = if d > 0. { stop.max(s) } else { stop.min(s) };
                    continue;
                }
            }
            let (up_hit, dn_hit) = (x.h[i] > hh(i, n), x.l[i] < ll(i, n));
            let (up, dn) = if exited > 0. { (false, dn_hit) } else if exited < 0. { (up_hit, false) } else { (up_hit && !dn_hit, dn_hit && !up_hit) };
            if !(up || dn) || i == to { continue; }
            let (d, px) = if up { (1., x.o[i].max(hh(i, n))) } else { (-1., x.o[i].min(ll(i, n))) };
            let wide = mult * weekly(i - 1);
            let init = if up { ll(i, 20).min(px - wide) } else { hh(i, 20).max(px + wide) };
            // the trail starts with the entry day's close
            let s = x.c[i] - d * mult * weekly(i);
            let stop = if up { init.max(s) } else { init.min(s) };
            cur = Some((open_trade(d, i, px, 1., "stop"), stop));
        }
        if let Some((t, _)) = cur {
            let mut t = close_trade(t, to, x.c[to], "open");
            t.open = true;
            out.push(t);
        }
    } else if id == "tharp_adx_rise" {
        let high10 = g("trigger") >= 0.5;
        let (pdi, mdi) = crate::books::rwmts::di(x, 14);
        let adx = crate::connors::dmi(x.r, 14).1;
        let v = true_range_ema(x.r, 10);
        let mut cur: Option<(Trade, f64)> = None;
        for i in from.max(40)..=to {
            if let Some((t, stop)) = cur.as_mut() {
                let d = t.dir;
                if if d > 0. { x.l[i] <= *stop } else { x.h[i] >= *stop } {
                    let px = if d > 0. { x.o[i].min(*stop) } else { x.o[i].max(*stop) };
                    out.push(close_trade(cur.take().unwrap().0, i, px, "3x volatility trailing stop"));
                } else {
                    let s = x.c[i] - d * 3. * v[i];
                    *stop = if d > 0. { stop.max(s) } else { stop.min(s) };
                    continue;
                }
            }
            let fire = if high10 { (i - 9..i).all(|k| adx[i] > adx[k]) } else { adx[i] - adx[i - 2] > 4. };
            let d = if pdi[i] > mdi[i] { 1. } else if pdi[i] < mdi[i] { -1. } else { 0. };
            if fire && d != 0. && i < to && v[i] > 0. {
                cur = Some((open_trade(d, i, x.c[i], 1., "close"), x.c[i] - d * 3. * v[i]));
            }
        }
        if let Some((t, _)) = cur {
            let mut t = close_trade(t, to, x.c[to], "open");
            t.open = true;
            out.push(t);
        }
    } else {
        return None;
    }
    Some(out)
}

/// Stop entries on both sides (one cancels the other), then a stop and a target from the fill.
#[derive(Clone)]
struct Bracket { up: f64, dn: f64, stp: f64, tgt: f64, pos: Option<(f64, f64)>, done: Option<(f64, bool)> }

impl Bracket {
    fn walk(&mut self, segs: &[crate::intraday_ep6::Seg]) -> Vec<crate::intraday_ep6::Ev> {
        let mut ev = vec![];
        for g in segs {
            let mut g = *g;
            while self.done.is_none() {
                let (lv, k) = match self.pos {
                    None => if g.up() { (self.up, 0u8) } else { (self.dn, 1) },
                    Some((d, e)) => if g.up() == (d > 0.) { (e + d * self.tgt, 3) } else { (e - d * self.stp, 2) },
                };
                if !g.inside(lv) { break; }
                let px = g.fill(lv);
                match k { 0 => self.pos = Some((1., px)), 1 => self.pos = Some((-1., px)), _ => self.done = Some((px, k == 3)) }
                ev.push(crate::intraday_ep6::Ev { k, px, up: g.up() });
                g.a = g.restart(px);
            }
        }
        ev
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(n: usize) -> Vec<Row> {
        (0..n).map(|i| Row { ticker: "T".into(), date: format!("{:05}", i), open: 100., high: 101., low: 99., close: 100., volume: None }).collect()
    }
    #[test]
    fn splitmix_matches_reference() {
        let mut s = 1u64;
        assert_eq!(splitmix(&mut s), 0x910A_2DEC_8902_5CC1); // splitmix64(seed=1) first output
    }
    #[test]
    fn tyw_ema10_responds_at_two_over_eleven_not_wilder_one_over_ten() {
        let mut r = rows(12);
        r[10].high = 109.; // true range jumps from 2 to 10 while the close stays 100.
        let ema = true_range_ema(&r, 10);
        let wilder = crate::connors::atr(&r, 10);
        assert!(ema[..9].iter().all(|v| v.is_nan()));
        assert_eq!(ema[9], 2.);
        assert!((ema[10] - 38. / 11.).abs() < 1e-12);
        assert!((wilder[10] - 2.8).abs() < 1e-12);
        assert!((ema[10] - wilder[10]).abs() > 0.6);
    }
    #[test]
    fn source_books_are_not_all_attributed_to_trade_your_way() {
        let defs = catalogue();
        assert_eq!(defs.iter().find(|d| d.id == "tharp_random_entry").unwrap().book, "tharp");
        assert_eq!(defs.iter().find(|d| d.id == "tharp_false_breakout").unwrap().book, "tharp_system_workbook");
        assert_eq!(defs.iter().find(|d| d.id == "tharp_110day_breakout").unwrap().book, "tharp_super_trader");
    }
    #[test]
    fn breakout_enters_on_stop_and_exits_on_21_day_low() {
        let mut r = rows(120);
        r[60].high = 105.; r[60].close = 104.; // new 55-day high: fill at prior high 101
        for row in &mut r[61..] { row.low = 99.5; }
        r[70].low = 90.; r[70].open = 98.; // breaks 21-day low 99 -> fill at 99
        let x = Ctx::new(&r, &r, &[]);
        let ts = run("tharp_55_21_breakout", &x, 0, 119, &Params::new()).unwrap();
        assert_eq!(ts[0].legs[0].i, 60); assert_eq!(ts[0].legs[0].px, 101.);
        assert_eq!(ts[0].exit_i, 70); assert_eq!(ts[0].exit_px, 98.); // gapped below 99 -> open
    }
    #[test]
    fn breakout_110_leaves_on_the_entry_day_when_it_closes_below_the_stop() {
        let mut r = rows(130);
        (r[120].high, r[120].low, r[120].close) = (150., 50., 50.);
        let x = Ctx::new(&r, &r, &[]);
        let t = run("tharp_110day_breakout", &x, 0, 129, &Params::new()).unwrap();
        assert_eq!((t[0].legs[0].i, t[0].exit_i, t[0].open), (120, 120, false));
        assert!(t[0].exit_px < t[0].legs[0].px && t[0].exit_px > 50.);
    }
    #[test]
    fn random_entry_always_in_market_and_stop_only_tightens() {
        let mut r = rows(80);
        for (i, row) in r.iter_mut().enumerate() { let c = 100. + (i as f64 * 0.7).sin() * 5.; row.close = c; row.open = c; row.high = c + 1.; row.low = c - 1.; }
        let x = Ctx::new(&r, &r, &[]);
        let ts = run("tharp_random_entry", &x, 20, 79, &Params::new()).unwrap();
        assert!(ts.last().unwrap().open);
        for w in ts.windows(2) { assert_eq!(w[0].exit_i, w[1].legs[0].i); }
        for t in &ts { assert!(t.exit_px >= x.l[t.exit_i] - 1e-9 && t.exit_px <= x.h[t.exit_i] + 1e-9); }
    }
}

// Instrument admission: Tharp 2026-10-24 block, moved from instrument_policy.rs on 31 Oct 2026 (lane ST).
// Admission only for the module REVIEWED lists (authors/tharp/admission/SOURCE-CONTRACT.md); kept in one block to merge.
// Runs on actual indices, ETFs and stocks, US and India (index_etf_or_stock, nifty50 basket, declared application).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| matches!(def.book,"tharp"|"tharp_super_trader") && (crate::books::tharp::reviewed(def.id)),
    label: "Trade Your Way to Financial Freedom tested these systems on a basket of futures; index, ETF and stock runs (US and India) are a declared application, not the author's test. Cash-index shorts are hypothetical exposure.",
    basis: "The 110-day breakout is from Super Trader (2009) p.213, a one-sentence system with no results. Van K. Tharp, Trade Your Way to Financial Freedom (1999): random entry with a trailing 3 x volatility stop and 1% risk (p.200-201) and the 55-day breakout with a 21-day trailing stop (p.286), reviewed in authors/tharp/admission/SOURCE-CONTRACT.md with independent chronological ledgers. The coin is a seeded generator (seed option) and fills follow the card's declared readings. No costs; the book's futures results are not reproduced. The six cards added for R4 #1054/#1055 (4/9/18, Kaufman average, volatility breakout, retracement, Mary, ADX rise) are admitted on a source reading with Python references (k2-1054, k2-1055); the engine-against-reference comparison is still to run.",
};
