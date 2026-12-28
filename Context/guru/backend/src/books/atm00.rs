//! Active Trader Magazine, 2000 volume (Apr-Nov issues): the monthly "Trading System Lab" columns (Thomas Stridsman).
//! Book id `atm00`. Source copies: Books/Active Trader Magazine/2000/2000 MM.pdf (TSL page of each issue).
//! Transcription, testability table and book-vs-ours checks: library/atm00/README.md.
//!
//! The columns tested portfolios (S&P 500 futures, Dow / Nasdaq-100 stocks, currency futures) with fixed-fractional
//! sizing in one shared account. The vault runs each system on one index at a time with full equity per trade
//! (instrument swap only: SPX/NDX/DJI, NIFTY 50; stocks via basket:<list>:<SYMBOL> tickers). Sizing rules are noted,
//! not modelled.
//!
//! Shared conventions (book silent, neutral, used by atm00/atm01/atm02 through `sim`):
//! - a stop/limit level is filled at the level when touched, or at the open when the bar gaps through it;
//! - price-level exits (stops, targets) work from the bar AFTER the entry bar (TradeStation next-bar orders);
//!   close-of-bar exit conditions may fire on the entry bar when the column says so;
//! - stop before target when both lie inside one bar (the April 2001 column states this convention explicitly);
//! - if a long and a short entry order would both fill on one bar, the one nearer the open is taken;
//! - after an exit on a bar, only an at-the-close entry can open a new trade on that bar.
//! Duplicates already in the vault (not repeated here): Hybrid System No. 1 (Sep 2000) = strmm_hybrid with its
//! "original rules" parameters; RS System No. 1 (Oct 2000) = strmm_rs1 original-rules parameters.
use crate::connors::{sma, true_range, wilder, Claim, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "atm00";
/// Admitted ids (authors/activetrader2/admission/SOURCE-CONTRACT.md).
pub const REVIEWED: &[&str] = &["atm00_lucy", "atm00_gold_digger", "atm00_bear_claw", "atm00_ma_9_18", "atm00_pullback1", "atm00_moore_season"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

// ------------------------------------------------------------------ shared helpers (used by atm01 / atm02)

pub(crate) fn hi_n(x: &Ctx, i: usize, n: usize) -> f64 { x.h[i + 1 - n..=i].iter().cloned().fold(f64::MIN, f64::max) }
pub(crate) fn lo_n(x: &Ctx, i: usize, n: usize) -> f64 { x.l[i + 1 - n..=i].iter().cloned().fold(f64::MAX, f64::min) }

/// Monday-based week number of a YYYY-MM-DD date.
pub(crate) fn week_of(date: &str) -> i64 {
    let f = |a: usize, b: usize| date.get(a..b).and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
    let (y, m, d) = (f(0, 4), f(5, 7), f(8, 10));
    let (y, m) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * m + 2) / 5 + d - 1;
    let days = era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468;
    (days + 3).div_euclid(7)
}

/// For each bar: (close of the previous completed week, close of the week before that). Week close = last daily close.
pub(crate) fn prev_week_closes(x: &Ctx) -> Vec<(f64, f64)> {
    let n = x.c.len();
    let mut out = vec![(f64::NAN, f64::NAN); n];
    let (mut p1, mut p2) = (f64::NAN, f64::NAN);
    for i in 0..n {
        if i > 0 && week_of(&x.r[i].date) != week_of(&x.r[i - 1].date) { p2 = p1; p1 = x.c[i - 1]; }
        out[i] = (p1, p2);
    }
    out
}

/// TradeStation AverageTrueRange: simple average of TrueRange.
pub(crate) fn avg_tr(x: &Ctx, n: usize) -> Vec<f64> { sma(&true_range(x.r), n) }

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Ord { Open, Close, Stop(f64), Limit(f64) }

#[derive(Clone, Copy, Debug)]
pub(crate) struct Pos { pub dir: f64, pub ei: usize, pub epx: f64, pub sig: usize, pub kind: &'static str, pub hh: f64, pub ll: f64,
    od: crate::intraday_ep6::Day } // od: EP6 (lane K62) mark of the days that decided this position

thread_local! {
    /// EP6 (#243, lane K62): the worst same-day-order mark of the `levels_ep6` calls inside one `ex` call (read and reset by `sim`).
    static EP6_DAY: std::cell::Cell<crate::intraday_ep6::Day> = const { std::cell::Cell::new(crate::intraday_ep6::Day::Plain) };
}

/// `levels` with EP6 (#243, lane K62): with `on`, a bar where both the stop and the target lie inside the range (and the open
/// is through neither) is decided on the real 1-minute path (the first level the minutes reach; a gap fills at the minute's
/// open); otherwise, and on days without minutes, `levels` (stop before target).
pub(crate) fn levels_ep6(x: &Ctx, t: usize, dir: f64, stop: Option<f64>, tgt: Option<f64>, on: bool) -> Option<(f64, &'static str)> {
    use crate::intraday_ep6::{bar_segs, resolve_conv, Ev, Seg};
    if !on { return levels(x, t, dir, stop, tgt); }
    let (s, g) = (stop.filter(|v| v.is_finite()).unwrap_or(f64::NAN), tgt.filter(|v| v.is_finite()).unwrap_or(f64::NAN));
    let walk = |st: &mut Option<(f64, &'static str)>, segs: &[Seg]| -> Vec<Ev> {
        let mut ev = vec![];
        for sg in segs {
            if st.is_some() { break; }
            let against = sg.up() != (dir > 0.0);
            let (lv, k, why) = if against { (s, 0u8, "stop") } else { (g, 1u8, "target") };
            if sg.inside(lv) { let px = sg.fill(lv); *st = Some((px, why)); ev.push(Ev { k, px, up: sg.up() }); }
        }
        ev
    };
    let mut st = None;
    let gap = |lv: f64, with: bool| lv.is_finite() && if (dir > 0.0) == with { x.o[t] >= lv } else { x.o[t] <= lv };
    if gap(s, false) || gap(g, true) { return levels(x, t, dir, stop, tgt); }
    let day = resolve_conv(x, t, true, &mut st, |z| *z = levels(x, t, dir, stop, tgt), |z, hf| walk(z, &bar_segs(x.o[t], x.h[t], x.l[t], x.c[t], hf)), walk);
    EP6_DAY.with(|c| c.set(c.get().worst(day)));
    st
}

/// Fill price of an entry order on bar t (None = not filled).
pub(crate) fn fill(x: &Ctx, t: usize, dir: f64, o: Ord) -> Option<f64> {
    let (op, h, l) = (x.o[t], x.h[t], x.l[t]);
    match o {
        Ord::Open => Some(op),
        Ord::Close => Some(x.c[t]),
        Ord::Stop(s) if s.is_finite() => if dir > 0.0 { crate::intraday::px_ge(h, s).then(|| op.max(s)) } else { crate::intraday::px_le(l, s).then(|| op.min(s)) }, // R4 #923
        Ord::Limit(p) if p.is_finite() => if dir > 0.0 { crate::intraday::px_le(l, p).then(|| op.min(p)) } else { crate::intraday::px_ge(h, p).then(|| op.max(p)) },
        _ => None,
    }
}

/// Protective stop / profit target on bar t for a position of direction `dir`: gap through first (at the open), then
/// stop before target.
pub(crate) fn levels(x: &Ctx, t: usize, dir: f64, stop: Option<f64>, tgt: Option<f64>) -> Option<(f64, &'static str)> {
    let (o, h, l) = (x.o[t], x.h[t], x.l[t]);
    let stop = stop.filter(|s| s.is_finite());
    let tgt = tgt.filter(|g| g.is_finite());
    if let Some(s) = stop { if (dir > 0.0 && crate::intraday::px_le(o, s)) || (dir < 0.0 && crate::intraday::px_ge(o, s)) { return Some((o, "stop (gap at open)")); } }
    if let Some(g) = tgt { if (dir > 0.0 && crate::intraday::px_ge(o, g)) || (dir < 0.0 && crate::intraday::px_le(o, g)) { return Some((o, "target (gap at open)")); } }
    if let Some(s) = stop { if (dir > 0.0 && crate::intraday::px_le(l, s)) || (dir < 0.0 && crate::intraday::px_ge(h, s)) { return Some((s, "stop")); } }
    if let Some(g) = tgt { if (dir > 0.0 && crate::intraday::px_ge(h, g)) || (dir < 0.0 && crate::intraday::px_le(l, g)) { return Some((g, "target")); } }
    None
}

fn trade(p: &Pos, i: usize, px: f64, reason: &str, sig: usize) -> Trade {
    let mut t = Trade { dir: p.dir, legs: vec![Leg { i: p.ei, px: p.epx, w: 1.0 }], exit_i: i, exit_px: px, reason: reason.into(),
        entry_kind: p.kind, signal_i: sig, open: false, exits: vec![] };
    crate::intraday_ep6::mark(&mut t, p.od);
    t
}
/// Call `ex` and fold the EP6 mark of its `levels_ep6` calls into the position.
fn ex_marked(ex: &dyn Fn(usize, &Pos) -> Option<(f64, &'static str)>, t: usize, p: &mut Pos) -> Option<(f64, &'static str)> {
    EP6_DAY.with(|c| c.set(crate::intraday_ep6::Day::Plain));
    let r = ex(t, p);
    p.od = p.od.worst(EP6_DAY.with(|c| c.get()));
    r
}

/// One-position simulator. `ent(t)` = entry orders working on bar t (direction, order) built from data the trader
/// knows when the order is placed (bars < t, plus o[t] for orders conditioned on the open; bar t itself only for
/// Ord::Close). `ex(t, pos)` = exit on bar t (price, reason); it is also called on the entry bar after the fill, where
/// it must only return close-of-bar exits the column applies on the entry day.
pub(crate) fn sim(x: &Ctx, from: usize, to: usize, ent: &dyn Fn(usize) -> Vec<(f64, Ord)>,
                  ex: &dyn Fn(usize, &Pos) -> Option<(f64, &'static str)>) -> Vec<Trade> {
    let mut out = vec![];
    let mut pos: Option<Pos> = None;
    for t in from.max(1)..=to {
        let mut exited = false;
        if let Some(mut p) = pos {
            if let Some((px, why)) = ex_marked(ex, t, &mut p) {
                let sig = if why.contains("next open") { t - 1 } else { t };
                out.push(trade(&p, t, px, why, sig));
                pos = None;
                exited = true;
            } else {
                p.hh = p.hh.max(x.h[t]);
                p.ll = p.ll.min(x.l[t]);
                pos = Some(p);
            }
        }
        if pos.is_none() {
            let mut best: Option<(f64, f64, Ord)> = None; // (dir, px, ord)
            for (d, o) in ent(t) {
                if exited && o != Ord::Close { continue; }
                if let Some(px) = fill(x, t, d, o) {
                    let near = |q: f64| (q - x.o[t]).abs();
                    if best.map_or(true, |(_, bp, _)| crate::connors::dm_gt(near(bp), near(px), x.o[t])) { best = Some((d, px, o)); } // two stops as far from the open: the first listed
                }
            }
            if let Some((d, px, o)) = best {
                let kind = match o { Ord::Open => "open", Ord::Close => "close", Ord::Stop(_) => "stop", Ord::Limit(_) => "limit" };
                let sig = if o == Ord::Close { t } else { t - 1 };
                let mut p = Pos { dir: d, ei: t, epx: px, sig, kind, hh: x.h[t], ll: x.l[t], od: crate::intraday_ep6::Day::Plain };
                if let Some((epx, why)) = ex_marked(ex, t, &mut p) {
                    out.push(trade(&p, t, epx, why, t));
                } else {
                    pos = Some(p);
                }
            }
        }
    }
    if let Some(p) = pos {
        let mut tr = trade(&p, to, x.c[to], "open", to);
        tr.open = true;
        out.push(tr);
    }
    out
}

/// Wilder +DI / -DI (TradeStation DMIPlus / DMIMinus) over n bars.
fn di(x: &Ctx, n: usize) -> (Vec<f64>, Vec<f64>) {
    let len = x.c.len();
    let (mut p, mut m, mut tr) = (vec![f64::NAN; len], vec![f64::NAN; len], vec![f64::NAN; len]);
    let trs = true_range(x.r);
    for i in 1..len {
        let up = x.h[i] - x.h[i - 1];
        let dn = x.l[i - 1] - x.l[i];
        p[i] = if crate::connors::dm_gt(up, dn, x.h[i]) && up > 0.0 { up } else { 0.0 };
        m[i] = if crate::connors::dm_gt(dn, up, x.h[i]) && dn > 0.0 { dn } else { 0.0 };
        tr[i] = trs[i];
    }
    let (sp, sm, st) = (wilder(&p, n), wilder(&m, n), wilder(&tr, n));
    let f = |a: &[f64]| (0..len).map(|i| if st[i] > 0.0 { 100.0 * a[i] / st[i] } else { f64::NAN }).collect::<Vec<_>>();
    (f(&sp), f(&sm))
}

// ------------------------------------------------------------------ catalogue

macro_rules! def {
    ($id:expr, $name:expr, $g:expr, $dir:expr, $st:expr, $vol:expr, $rules:expr, $notes:expr, $claim:expr) => {
        StrategyDef { id: $id, name: $name, group: $g, session: 0, dir: $dir, status: $st, needs_volume: $vol, needs_vix: false,
            needs_series: &[], book: BOOK, rules: $rules, notes: $notes, claim: $claim }
    };
}
fn cl(t: &'static str, w: &'static str, a: &'static str, d: &'static str, p: &'static str) -> Option<Claim> {
    Some(Claim { trades: t, win: w, avg: a, hold: d, period: p })
}

pub fn catalogue() -> Vec<StrategyDef> {
    use Status::*;
    vec![
        def!("atm00_gold_digger", "Gold Digger system (Apr 2000 TSL)", "Trading System Lab · Apr 2000", "Long/Short", Live, false,
            &["E|\"Go long if the market closes down two days in a row in the same week (following a down week), except if this coincides with the market setting a new 60-day low (which suggests a possible downside breakout). Reverse the rules for the short side.\" (TSL p.54)",
              "X|\"Stop out immediately if the market moves against you 1.1 percent; lock in a profit after a move of 0.6 percent or more in your favor; exit immediately if market moves 2.8 percent in your favor. Exit any open positions after eight days.\" (TSL p.54); companion article: \"Always lock in a profit of 0.6 percent\" (p.42, 49)",
              "X|Read: lock = stop at entry +/- 0.6% once the trade has moved 0.6% in favour (the companion article's \"lock in a profit of 0.6 percent\"); trigger = an intrabar touch (p.lock_close=1: a close beyond it); no reading reproduces the printed trade count (see README)",
              "E|Read: entry at the close of the second down day, as the companion article's strategy enters \"at the close\" (p.entry_open=1: next open); down week = last close of the previous calendar week below the one before; new 60-day low = low below the lowest low of the prior 60 bars (p.low_basis=1: close)",
              "X|Read: exit at the close of the 8th bar after an at-close entry (8th day counting the entry day for an open entry)"],
            "Book: S&P 500 futures, Oct 9 1990-Oct 27 1999, 3% of equity risked per trade, $50 costs (TSL p.54). The vault runs SPX (cash index) for the comparison; India: NIFTY 50.",
            cl("474", "55.91%", "$610", "5.00 days", "S&P 500 futures 10/1990-10/1999")),
        def!("atm00_lucy", "Lucy stock picking system (May 2000 TSL)", "Trading System Lab · May 2000", "Long",
            Live, false,
            &["E|\"Enter on the close (long side only) if: 1. Today's low is 0.2 percent lower than yesterday's low and 2. today's close is 0.3 percent higher than yesterday's close, but only if the market is above its 350-day moving average and after a retracement of at least 2.5 percent.\" (TSL p.51)",
              "X|\"1. Stop out immediately if the market moves against you 1.6 percent; 2. lock in a profit after a move of 0.6 percent or more in your favor and 3. exit immediately if market moves 3 percent in your favor. 4. Exit any open positions after nine days.\" (TSL p.51)",
              "A|The column names no start point or look-back for the 2.5 percent retracement. It says the stop and exit rules \"lock in profits through the use of a trailing stop\" (TSL p.51) but names no distance or level for it. Our choices (R4 #1073): today's low at least 2.5 percent below the highest high of the 20 days before (p.look; p.from_close=1 = highest close); once the trade has been 0.6 percent ahead the stop moves to that level (p.lock_at=0 = entry price). Each is a choice of ours, not the column's"],
            "Book: all Dow stocks, Jan 1995-Feb 2000: 3,201 trades, 52.92% winners, avg $64, 2.77 days.", None),
        def!("atm00_fourplay", "Fourplay pyramiding strategy (Jun 2000 TSL)", "Trading System Lab · Jun 2000", "Long", Live, false,
            &["E|\"Enter on the close (long side only) if: today's close crosses above its 50-day moving average.\" (TSL p.49)",
              "A|\"Add the same number of shares/contracts as in the initial entry ... as soon as the market moves 1 percent in your favor. Continue to add the same number ... as soon as the market moves twice the distance of the last add-on (i.e., as soon as the market has moved 2 percent, 4 percent, 8 percent, 16 percent and so on from the initial entry).\" (TSL p.49)",
              "X|\"Exit on the close on a cross below the 50-day moving average.\" (TSL p.49)",
              "A|Read: each add is a buy stop at entry x (1 + 1%, 2%, 4%, ...) from the bar after entry (gap = open); every add is the initial share count again (\"Add the same number of shares/contracts as in the initial entry (in this case 100 shares)\", TSL p.49), so each add is its own unit on the multi-unit account (books::units, lane K44): the position is sized from the account value at the first fill and every add levers it by the same quantity; all units leave together at the exit close"],
            "Book: all Dow stocks, Jan 1990-Feb 2000, 100 shares per entry/add, no costs: 7,962 entries incl. adds / 2,904 initial entries (TSL p.49). India: NIFTY 50 / basket stocks. This app, yearly return before costs at default settings: NIFTYMIDCAP100, 18 Jul 2005-24 Dec 2026: 63.7% as run (a full unit per add, borrowed size), 16.5% with one stake shared by the open units. NIFTY 50, 3 Nov 1995-24 Dec 2026: 37.1% as run, 8.5% with one stake.",
            cl("2,904 initial (7,962 incl. adds)", "14%", "$60 per initial entry", "17.13 days", "30 Dow stocks 1/1990-2/2000")),
        def!("atm00_bear_claw", "Bear claw (Jul 2000 TSL)", "Trading System Lab · Jul 2000", "Short", Live, false,
            &["F|\"DMI+ and DMI- indicators (lookback periods: 14 and 8 days, respectively)\" (TSL p.52) - Wilder's directional indicators",
              "E|\"Enter on the close (short side only) if: 1. Today's close is below the 200-day moving average. 2. The DMI- line is above the DMI+ line ... 3. The DMI+ value is lower today than yesterday\" (TSL p.52)",
              "X|\"Exit on the close if the DMI+ value is higher today than yesterday, indicating increasing upside volatility.\" (TSL p.52)",
              "X|The \"highest high of the last two days\" is only the sizing distance (0.5% risk), not a stop - no stop is stated."],
            "Book: currency futures (euro, yen, A$, C$), 1981-1999: 1,088 trades, 48.44% winners, avg $34, 3 days. Not an index result; not compared.", None),
        def!("atm00_ma_9_18", "Basic moving average crossover 9/18 (Aug 2000 TSL)", "Trading System Lab · Aug 2000", "Long", Live, false,
            &["E|\"1. Enter on the close when a nine-day moving average crosses above the 18-day moving average.\" (TSL p.53)",
              "X|\"2. Exit on the close when the nine-day moving average crosses below the 18-day moving average.\" \"we traded only long signals with a fixed lot size of 100 shares\" (TSL p.53)"],
            "Book: all Dow stocks, Feb 1990-Feb 2000: 2,365 trades, 38.52% winners, avg $10, 19 days (TSL p.53).",
            cl("2,365", "38.52%", "$10", "19 days", "30 Dow stocks 2/1990-2/2000")),
        def!("atm00_pullback1", "Pullback system No. 1 (Nov 2000 TSL)", "Trading System Lab · Nov 2000", "Long", Live, false,
            &["E|\"1. The market must make two consecutive lower closes. 2. The high of the next bar must be higher than the previous high. 3. Enter long at the next open. Filter: The close of the bar in step 2 must be above the 50-day moving average\" (TSL p.44)",
              "X|\"1. Exit at the open when the position shows a profit at the previous day's close. 2. Stop-loss: Exit with a loss if the market falls below the lowest low of the last two days.\" (TSL p.44) - \"the stop-loss is simply placed at the low of the pullback\": fixed at the lowest low of the signal bar and the bar before it"],
            "Book: 30 Nasdaq-100 stocks, Dec 1985-Aug 2000, 4% risk per trade: win 65%, avg 2.9 days, 3.7 trades/market/year (TSL p.44).",
            cl("n/a (3.7 per market per year)", "65%", "$3,091", "2.9 days", "30 Nasdaq-100 stocks 12/1985-8/2000")),
        def!("atm00_moore_season", "Moore Research year-end stock-index seasonal (Nov 2000)", "Active Trader · Nov 2000", "Long", Live, false,
            &["E|\"Strategy 1 - Buy on approximately 10/17\", exit 12/29; Strategy 2 10/26 to 1/19; Strategy 3 12/14 to 2/08; \"50-year 90% Strategy\" 10/27 to 1/5 (Table 1, p.39)",
              "E|\"Using daily settlement prices, computers can simulate every possible combination to select historically optimum entry/exit dates.\" (p.39): entry at the close",
              "E|A date without a session: entry on the next session, exit on the last session before it, as the printed yearly tables do (Tables 3 and 4: 10/26/97 traded 10/27, 1/19/91 traded 1/18, 2/8/98 traded 2/6)",
              "X|Close of the exit date; no stop is stated",
              "F|\"Table 3 shows the results of a strategy consisting of being long the March S&P 500 futures between Oct. 26 and Jan. 19.\" (p.40)"],
            "IN-SAMPLE: Moore Research chose the four windows as the best dates on the same years the printed figures are measured on, so the printed win rates are not a forecast. One card; the window is a setting (1 = the article's first). Printed (Table 1, years ending 2000; win% / average): 10/17-12/29: S&P futures 18 years 83 / 5.32%, S&P index 50 years 82 / 3.64%, DJIA 50 years 80 / 3.31%. 10/26-1/19: 94 / 6.63%, 88 / 5.23%, 88 / 5.04%. 12/14-2/08: 89 / 4.71%, 70 / 3.39%, 68 / 3.20%. 10/27-1/05: index only, S&P 90 / 4.80%, DJIA 84 / 4.73%. Nasdaq 100, 15 years (Table 2): 73 / 9.52%, 87 / 15.49%, 93 / 12.58%, 87 / 11.83%. The printed futures figures use the March contract; ours is the back-adjusted continuous contract. Ours for the printed entry years up to 1999, windows 1-4: SPX from 1983, 88 / 5.30%, 100 / 7.14%, 88 / 5.19%, 88 / 6.12%; DJIA from 1970, 80 / 3.46%, 93 / 5.75%, 73 / 4.35%, 87 / 5.00%; Nasdaq 100 from 1990, 80 / 13.75%, 90 / 18.87%, 100 / 14.88%, 80 / 14.05%; S&P futures 1982-1999, 83 / 5.27%, 94 / 6.58%, 89 / 4.73%, 89 / 5.49% (printed futures: 83 / 5.32%, 94 / 6.63%, 89 / 4.71%). Russell 2000 and Value Line are not offered as printed markets.",
            cl("18 / 50 (one per year)", "83%", "5.32%", "about 10 weeks", "March S&P futures 1983-2000 (window 1)")),
    ]
}

/// (entry month-day, exit month-day), the four windows of Tables 1-2.
const WINDOWS: [(&str, &str); 4] = [("10-17", "12-29"), ("10-26", "01-19"), ("12-14", "02-08"), ("10-27", "01-05")];

/// Buy the close of the first session on or after the entry date, sell the close of the last session on or before the exit date.
fn season(x: &Ctx, from: usize, to: usize, window: usize) -> Vec<Trade> {
    let (ent, ex) = WINDOWS[window.clamp(1, 4) - 1];
    let (r, n) = (x.r, x.r.len());
    let mut out = vec![];
    let year = |i: usize| r[i].date[0..4].parse::<i32>().unwrap_or(0);
    for y in year(0)..=year(n - 1) {
        let (ed, xd) = (format!("{y}-{ent}"), format!("{}-{ex}", if ex < ent { y + 1 } else { y }));
        let e = r.partition_point(|b| b.date < ed);
        // e == 0: the series may start after the printed date, so the year is skipped
        if e == 0 || e < from || e >= to || e >= n || r[e].date > xd { continue; }
        let q = r.partition_point(|b| b.date <= xd) - 1;
        if q <= e { continue; }
        // the exit date is known to be past only when a later bar (or the date itself) exists
        let open = q > to || (q == n - 1 && r[q].date < xd);
        let z = if open { to } else { q };
        out.push(Trade { dir: 1.0, legs: vec![Leg { i: e, px: x.c[e], w: 1.0 }], exit_i: z, exit_px: x.c[z], reason: if open { "open" } else { "seasonal exit date" }.into(),
            entry_kind: "close", signal_i: e, open, exits: vec![] });
    }
    out
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let d = catalogue().into_iter().find(|d| d.id == id)?;
    if id == "atm00_moore_season" { return Some(("atm00_moore", "Moore Research year-end seasonal (Active Trader, Nov 2000)", d.name)); }
    Some(("atm00_tsl", "Active Trader · Trading System Lab 2000", d.name))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(match id {
        "atm00_gold_digger" => vec![p("stop_pct", "Stop loss %", 1.1, 0.2, 5., 0.1), p("lock_pct", "Lock-in profit %", 0.6, 0.1, 3., 0.1),
            p("tgt_pct", "Profit target %", 2.8, 0.5, 10., 0.1), p("hold", "Exit after days", 8., 2., 20., 1.), p("low_n", "New-low exception days", 60., 10., 120., 5.),
            p("entry_open", "Entry: 0 at the close, 1 next open", 0., 0., 1., 1.), p("lock_close", "Lock trigger: 0 intrabar, 1 close", 0., 0., 1., 1.),
            p("low_basis", "New 60-day low by: 0 low, 1 close", 0., 0., 1., 1.)].into_iter().chain({ let mut v = vec![]; crate::intraday_ep6::add_param(id, &mut v); v }).collect(), // EP6 (#243, lane K63)
        "atm00_lucy" => vec![p("look", "Retracement look-back days", 20., 5., 250., 5.), p("from_close", "Retracement from: 0 highest high, 1 highest close", 0., 0., 1., 1.),
            p("lock_at", "Locked level % above entry", 0.6, 0., 0.6, 0.1), p("ret_pct", "Retracement %", 2.5, 0.5, 15., 0.5), p("stop_pct", "Stop loss %", 1.6, 0.2, 5., 0.1),
            p("lock_pct", "Lock-in trigger %", 0.6, 0.1, 3., 0.1), p("tgt_pct", "Profit target %", 3., 0.5, 10., 0.1), p("hold", "Exit after days", 9., 2., 20., 1.), p("ma", "Trend MA days", 350., 50., 400., 10.)],
        "atm00_fourplay" => vec![p("ma", "Moving average days", 50., 10., 200., 5.), p("add_pct", "First add-on %", 1., 0.25, 5., 0.25)],
        "atm00_bear_claw" => vec![p("ma", "Trend MA days", 200., 50., 300., 10.), p("pdi_n", "DMI+ days", 14., 5., 30., 1.), p("mdi_n", "DMI- days", 8., 3., 30., 1.)],
        "atm00_ma_9_18" => vec![p("fast", "Short MA days", 9., 2., 50., 1.), p("slow", "Long MA days (Kirkpatrick p.291-292 shows 20 and 60)", 18., 5., 200., 1.)],
        "atm00_pullback1" => vec![p("ma", "Trend MA days", 50., 10., 200., 5.), p("stop_n", "Stop: lowest low of days", 2., 1., 10., 1.)],
        "atm00_moore_season" => vec![p("window", "Window: 1 = 10/17-12/29, 2 = 10/26-1/19, 3 = 12/14-2/08, 4 = 10/27-1/05", 1., 1., 4., 1.)],
        _ => return None,
    })
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let mut out = run_trades(id, x, from, to, p)?;
    crate::books::relabel::apply(&mut out, p, params(id), &[("time exit (8 days)", "time exit ({hold} days)")]);
    Some(out)
}

/// The path walk's stop on piece `g`; a lock armed exactly at the end of the previous piece is hit by a fall from that level (Codex).
fn stop_hit(g: &crate::intraday_ep6::Seg, s: f64, armed: bool, d: f64) -> bool { g.inside(s) || (armed && g.starts_at(s) && d * (g.b - s) < 0.0) }
fn run_trades(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !id.starts_with("atm00_") { return None; }
    let schema = params(id)?;
    if from >= to || to >= x.r.len() { return Some(vec![]); }
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(f64::NAN, |d| d.def));
    let u = |k: &str| g(k).round().max(1.0) as usize;
    let (c, o, h, l) = (&x.c, &x.o, &x.h, &x.l);
    let Some((from, to)) = crate::intraday_ep6::window(id, x, from, to, p) else { return Some(vec![]) }; // EP6 #243 (c)
    let on = crate::intraday_ep6::on(id, p); // EP6 (#243, lane K63)
    Some(match id {
        "atm00_moore_season" => season(x, from, to, u("window")),
        "atm00_gold_digger" | "atm00_lucy" => {
            let lucy = id == "atm00_lucy";
            let m = if lucy { sma(c, u("ma")) } else { vec![] };
            let wc = prev_week_closes(x);
            let (sp, lp, tp, hold, ln) = (g("stop_pct") / 100., g("lock_pct") / 100., g("tgt_pct") / 100., u("hold"), u("low_n"));
            let (eo, lock_close, lowc) = (g("entry_open") >= 0.5, g("lock_close") >= 0.5, g("low_basis") >= 0.5);
            let sig = |s: usize| -> f64 {
                if lucy {
                    let n = u("look");
                    if s < n + 1 || !m[s].is_finite() { return 0.0; }
                    let top = if g("from_close") >= 0.5 { c[s - n..s].iter().cloned().fold(f64::MIN, f64::max) } else { hi_n(x, s - 1, n) };
                    let ok = crate::intraday::px_le(l[s], l[s - 1] * 0.998) && crate::intraday::px_ge(c[s], c[s - 1] * 1.003) && c[s] > m[s]
                        && crate::intraday::px_le(l[s], top * (1.0 - g("ret_pct") / 100.));
                    return if ok { 1.0 } else { 0.0 };
                }
                if s < ln + 2 { return 0.0; }
                let same_week = week_of(&x.r[s].date) == week_of(&x.r[s - 1].date);
                let (w1, w2) = wc[s];
                if !same_week || !(w1.is_finite() && w2.is_finite()) { return 0.0; }
                let (lo_ref, hi_ref) = if lowc { (c[s - ln..s].iter().cloned().fold(f64::MAX, f64::min), c[s - ln..s].iter().cloned().fold(f64::MIN, f64::max)) }
                                       else { (lo_n(x, s - 1, ln), hi_n(x, s - 1, ln)) };
                let (new_lo, new_hi) = if lowc { (c[s] < lo_ref, c[s] > hi_ref) } else { (l[s] < lo_ref, h[s] > hi_ref) };
                if c[s] < c[s - 1] && c[s - 1] < c[s - 2] && w1 < w2 && !new_lo { 1.0 }
                else if c[s] > c[s - 1] && c[s - 1] > c[s - 2] && w1 > w2 && !new_hi { -1.0 } else { 0.0 }
            };
            sim(x, from, to, &|t| {
                if eo { let d = sig(t - 1); if d != 0.0 { return vec![(d, Ord::Open)]; } }
                else { let d = sig(t); if d != 0.0 { return vec![(d, Ord::Close)]; } }
                vec![]
            }, &|t, q| {
                let days = t - q.ei + usize::from(q.kind == "open");
                if t > q.ei {
                    let trig = q.epx * (1.0 + q.dir * lp);
                    let lock_lvl = if lucy { q.epx * (1.0 + q.dir * g("lock_at") / 100.) } else { trig };
                    let tol = lock_lvl.abs() * 1e-9;
                    let touched = |k: usize| if q.dir > 0.0 { h[k] >= trig - tol } else { l[k] <= trig + tol };
                    // lock armed once an earlier bar of the trade reached it intrabar (or closed beyond it, p.lock_close)
                    let k0 = if q.kind == "open" { q.ei } else { q.ei + 1 };
                    let armed = (k0..t).any(|k| if lock_close { q.dir * (c[k] - trig) >= 0.0 } else { touched(k) });
                    let base_stop = q.epx * (1.0 - q.dir * sp);
                    let stop = if armed { if q.dir > 0.0 { base_stop.max(lock_lvl) } else { base_stop.min(lock_lvl) } } else { base_stop };
                    let tgt = q.epx * (1.0 + q.dir * tp);
                    let conv = || -> Option<(f64, &'static str)> {
                        if let Some((px, why)) = levels(x, t, q.dir, Some(stop), Some(tgt)) {
                            return Some((px, if why.starts_with("stop") && armed { "lock-in stop" } else { why }));
                        }
                        // armed on this bar intrabar and closed back through the lock: the lock was hit after the touch
                        if !armed && !lock_close && touched(t) && q.dir * (c[t] - lock_lvl) < -tol {
                            return Some((lock_lvl, "lock-in stop (same bar)"));
                        }
                        None
                    };
                    if on {
                        // EP6 (#243, lane K63): the stop, the target and the intrabar lock-in on the real 1-minute path
                        use crate::intraday_ep6::{bar_segs, resolve_conv, Ev, Seg};
                        let d = q.dir;
                        let lock_stop = if d > 0.0 { base_stop.max(lock_lvl) } else { base_stop.min(lock_lvl) };
                        let walk = |z: &mut (bool, Option<(f64, &'static str)>), sg: &[Seg]| -> Vec<Ev> {
                            let mut ev = vec![];
                            if sg.is_empty() {
                                let op = o[t];
                                let s = if z.0 { lock_stop } else { stop };
                                if d * (op - s) <= 0.0 { z.1 = Some((op, if z.0 { "lock-in stop" } else { "stop (gap at open)" })); ev.push(Ev { k: 0, px: op, up: d < 0.0 }); }
                                else if d * (op - tgt) >= 0.0 { z.1 = Some((op, "target (gap at open)")); ev.push(Ev { k: 1, px: op, up: d > 0.0 }); }
                                else if !z.0 && !lock_close && d * (op - trig) >= 0.0 { z.0 = true; ev.push(Ev { k: 2, px: op, up: d > 0.0 }); }
                                return ev;
                            }
                            for g in sg {
                                if z.1.is_some() { break; }
                                if g.up() == (d > 0.0) {
                                    if g.inside(tgt) { z.1 = Some((g.fill(tgt), "target")); ev.push(Ev { k: 1, px: g.fill(tgt), up: d > 0.0 }); }
                                    else if !z.0 && !lock_close && g.inside(trig) { z.0 = true; ev.push(Ev { k: 2, px: trig, up: d > 0.0 }); }
                                } else {
                                    let s = if z.0 { lock_stop } else { stop };
                                    // a lock armed exactly at the end of the previous piece is hit by a fall from that level (Codex)
                                    if stop_hit(g, s, z.0, d) { z.1 = Some((g.fill(s), if z.0 { "lock-in stop" } else { "stop" })); ev.push(Ev { k: 0, px: g.fill(s), up: d < 0.0 }); }
                                }
                            }
                            ev
                        };
                        let mut z = (armed, None);
                        let day = crate::intraday_ep6::resolve_path(x, t, true, &mut z, |w: &mut (bool, Option<(f64, &'static str)>)| w.1 = conv(),
                            |w: &mut (bool, Option<(f64, &'static str)>), hf: bool| { let mut v = walk(w, &[]); v.extend(walk(w, &bar_segs(o[t], h[t], l[t], c[t], hf))); v }, walk).0;
                        EP6_DAY.with(|cl| cl.set(cl.get().worst(day)));
                        if z.1.is_some() { return z.1; }
                    } else if let Some(r) = conv() { return Some(r); }
                }
                if days >= hold && t > q.ei { return Some((c[t], "time exit (8 days)")); }
                None
            })
        }
        "atm00_fourplay" => {
            // the 50-day mean summed over its own window (not a running sum): an exact cent tie (SPY 2004-04-01 close 113.78 =
            // MA 113.78) stays "not above", as the column's "crosses above" reads (lane K44 reference check)
            let n = u("ma");
            let m: Vec<f64> = (0..c.len()).map(|i| if i + 1 >= n { c[i + 1 - n..=i].iter().sum::<f64>() / n as f64 } else { f64::NAN }).collect();
            let a1 = g("add_pct") / 100.;
            let cross_up = |s: usize| s >= 1 && crate::connors::dm_gt(c[s], m[s], c[s]) && crate::connors::dm_ge(m[s - 1], c[s - 1], c[s]); // R4 #937
            let cross_dn = |s: usize| s >= 1 && crate::connors::dm_gt(m[s], c[s], c[s]) && crate::connors::dm_ge(c[s - 1], m[s - 1], c[s]);
            let mut out = vec![];
            let mut cur: Option<(usize, f64, Vec<Leg>, f64)> = None; // (entry bar, entry px, legs, next add %)
            for t in from.max(1)..=to {
                if let Some((ei, epx, mut legs, mut nxt)) = cur.take() {
                    if t > ei {
                        // add-on buy stops at entry x (1 + nxt), doubling the distance after each add
                        loop {
                            let lvl = epx * (1.0 + nxt);
                            if !crate::connors::dm_ge(h[t], lvl, h[t]) { break; } // R4 #975 (3): 65 x 1.04 is 67.60000000000001, a high of 67.6 reaches it
                            let px = o[t].max(lvl);
                            legs.push(Leg { i: t, px, w: 1.0 }); // the same share count again (units::W::Qty)
                            nxt *= 2.0;
                        }
                    }
                    if cross_dn(t) {
                        out.push(Trade { dir: 1.0, legs, exit_i: t, exit_px: c[t], reason: "close crosses below MA".into(), entry_kind: "close",
                            signal_i: t, open: false, exits: vec![] });
                        continue;
                    }
                    cur = Some((ei, epx, legs, nxt));
                } else if cross_up(t) {
                    cur = Some((t, c[t], vec![Leg { i: t, px: c[t], w: 1.0 }], a1));
                }
            }
            if let Some((_, _, legs, _)) = cur {
                out.push(Trade { dir: 1.0, legs, exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: to, open: true, exits: vec![] });
            }
            out
        }
        "atm00_bear_claw" => {
            let m = sma(c, u("ma"));
            let (pd, _) = di(x, u("pdi_n"));
            let (_, md) = di(x, u("mdi_n"));
            sim(x, from, to, &|t| {
                if t >= 1 && c[t] < m[t] && md[t] > pd[t] && pd[t] < pd[t - 1] { vec![(-1.0, Ord::Close)] } else { vec![] }
            }, &|t, q| (t > q.ei && pd[t] > pd[t - 1]).then(|| (c[t], "DMI+ rising (exit on close)")))
        }
        "atm00_ma_9_18" => {
            let (f, s) = (sma(c, u("fast")), sma(c, u("slow")));
            sim(x, from, to, &|t| {
                if t >= 1 && f[t] > s[t] && f[t - 1] <= s[t - 1] { vec![(1.0, Ord::Close)] } else { vec![] }
            }, &|t, q| (t > q.ei && f[t] < s[t] && f[t - 1] >= s[t - 1]).then(|| (c[t], "MA cross below (exit on close)")))
        }
        "atm00_pullback1" => {
            let m = sma(c, u("ma"));
            let sn = u("stop_n");
            sim(x, from, to, &|t| {
                if t < 4 { return vec![]; }
                let s = t - 1; // bar of step 2
                if c[s - 1] < c[s - 2] && c[s - 2] < c[s - 3] && h[s] > h[s - 1] && c[s] > m[s] { vec![(1.0, Ord::Open)] } else { vec![] }
            }, &|t, q| {
                if t == q.ei { return None; }
                if c[t - 1] > q.epx { return Some((o[t], "first profitable close: exit next open")); }
                let stop = lo_n(x, q.sig, sn);
                levels(x, t, 1.0, Some(stop), None)
            })
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(v: &[(f64, f64, f64, f64)]) -> Vec<Row> {
        v.iter().enumerate().map(|(i, &(o, h, l, c))| Row { ticker: "T".into(), date: format!("2000-01-{:02}", i + 1),
            open: o, high: h, low: l, close: c, volume: Some(1.0) }).collect()
    }
    /// R4 #895 (3), K3 review: the piece that arms the lock can end a hair short of it; the next falling piece still fills it.
    #[test]
    fn a_lock_armed_a_hair_short_is_filled_by_the_next_piece() {
        use crate::intraday_ep6::Seg;
        for d in [1.0, -1.0] {
            let lock = 100.6;
            let end = lock * (1.0 - d * 1e-15);
            let arm = Seg { a: 100.6 - d, b: end, gap: false };
            let back = Seg { a: end, b: 100.6 - d, gap: false };
            assert!(end != lock && arm.inside(lock), "armed, dir {d}");
            assert!(stop_hit(&back, lock, true, d), "filled, dir {d}");
            assert!(!stop_hit(&back, lock, false, d), "no start fill without the lock, dir {d}");
        }
    }
    /// Fourplay (lane K44): adds of the initial share count at entry x 1.01, 1.02, 1.04 (buy stops, gap = open), all out at
    /// the cross below the MA; each add is one unit (weight 1, units::W::Qty sizes it by quantity).
    #[test]
    fn fourplay_adds_one_unit_at_each_doubling_level() {
        let mut v: Vec<(f64, f64, f64, f64)> = (0..50).map(|_| (100., 100., 100., 100.)).collect();
        v.push((100., 101., 100., 101.)); // close 101 crosses above the MA (100): entry 101
        v.push((101.5, 102.2, 101.4, 102.)); // 1% add at 102.01
        v.push((103.5, 104., 103., 103.9)); // opens through the 2% level 103.02: add at the open 103.5
        v.push((104., 105.1, 103.9, 105.)); // 4% level 105.04: add
        v.push((100., 100.5, 95., 95.)); // close 95 below the MA: all out at the close
        let r = rows(&v);
        let x = Ctx::new(&r, &r, &[]);
        let p = Params::from([("ma".to_string(), 50.)]);
        let t = run("atm00_fourplay", &x, 0, r.len() - 1, &p).unwrap();
        assert_eq!(t.len(), 1);
        let legs: Vec<(usize, f64, f64)> = t[0].legs.iter().map(|l| (l.i, (l.px * 1e6).round() / 1e6, l.w)).collect();
        assert_eq!(legs, vec![(50, 101., 1.), (51, 102.01, 1.), (52, 103.5, 1.), (53, 105.04, 1.)]);
        assert_eq!((t[0].exit_i, t[0].exit_px), (54, 95.));
        assert!(crate::books::units::is_units("atm00_fourplay"));
    }
    #[test]
    fn fourplay_add_level_is_reached_by_an_exact_high() {
        let mut v: Vec<(f64, f64, f64, f64)> = vec![(64., 64., 64., 64.); 50];
        v.push((65., 65., 65., 65.)); // cross above the mean: entry 65
        v.push((65., 67.6, 65., 66.)); // 67.6 = 65 x 1.04: the 1, 2 and 4 percent adds all fill
        let r = rows(&v);
        let p = Params::from([("ma".to_string(), 50.)]);
        let t = run("atm00_fourplay", &Ctx::new(&r, &r, &[]), 0, r.len() - 1, &p).unwrap();
        assert_eq!(t[0].legs.len(), 4);
    }

    #[test]
    fn pullback1_enters_next_open_and_exits_open_after_first_profitable_close() {
        // 60 flat bars at 100 (MA50 = 100), then two lower closes, a higher high closing above the MA, entry next open.
        let mut v: Vec<(f64, f64, f64, f64)> = (0..60).map(|_| (100., 101., 99., 100.)).collect();
        v.push((100., 101., 99., 99.5)); // lower close 1
        v.push((99.5, 100., 98., 99.0)); // lower close 2
        v.push((99.0, 100.5, 98.5, 100.4)); // high 100.5 > 100, close 100.4 > MA
        v.push((100.2, 101., 100., 100.8)); // entry at open 100.2, closes in profit
        v.push((101., 102., 100.5, 101.5)); // exit at this open 101
        let r = rows(&v);
        let x = Ctx::new(&r, &r, &[]);
        let t = run("atm00_pullback1", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px), (63, 100.2));
        assert_eq!((t[0].exit_i, t[0].exit_px), (64, 101.0));
    }
    #[test]
    fn moore_season_enters_after_and_exits_before_the_printed_dates() {
        // 10/17/1999 is a Sunday (enter Mon 18), 12/29/1999 a Wednesday; window 2 exits 1/19/1991 (Saturday) on Fri 18.
        let mut r = rows(&vec![(100., 101., 99., 100.); 5]);
        for (b, d) in r.iter_mut().zip(["1999-10-15", "1999-10-18", "1999-12-29", "1999-12-30", "1999-12-31"]) { b.date = d.into(); }
        let x = Ctx::new(&r, &r, &[]);
        let t = season(&x, 0, 4, 1);
        assert_eq!((t.len(), t[0].legs[0].i, t[0].exit_i, t[0].open), (1, 1, 2, false));
        for (b, d) in r.iter_mut().zip(["1990-10-25", "1990-10-26", "1991-01-18", "1991-01-21", "1991-01-22"]) { b.date = d.into(); }
        let x = Ctx::new(&r, &r, &[]);
        let t = season(&x, 0, 4, 2);
        assert_eq!((t.len(), t[0].legs[0].i, t[0].exit_i), (1, 1, 2));
    }
}

// Instrument admission: Active Trader Trading System Lab 2000-2002 2026-10-25 block, moved from instrument_policy.rs on 31 Oct 2026 (lane ST).
// Admission only for the module REVIEWED lists (authors/activetrader2/admission/SOURCE-CONTRACT.md); kept in one block to merge.
// Runs on actual indices, ETFs and stocks, US and India (index_etf_or_stock, nifty50 basket, declared application).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| (def.book=="atm00" && crate::books::atm00::reviewed(def.id)) || (def.book=="atm01" && crate::books::atm01::reviewed(def.id)) || (def.book=="atm02" && crate::books::atm02::reviewed(def.id)) || (def.book=="atm10" && crate::books::atm10::reviewed(def.id)),
    label: "Thomas Stridsman's Trading System Lab columns tested Dow / Nasdaq-100 stock portfolios, S&P and currency futures with fixed-fractional sizing; runs on one index, ETF or single stock (US and India) are a declared application, one unit per trade. The Moore Research year-end seasonal (Nov 2000) printed S&P futures and Nasdaq 100 results; its other index, ETF and stock runs are likewise a declared application.",
    basis: "Active Trader Magazine 2000-2002 Trading System Lab columns (PDF and DjVu copies in Books/Active Trader Magazine)",
};

#[cfg(test)]
mod v10_eq_path_tests {
    /// V10 (tracker follow-up, 23 Nov 2026): a day whose two extreme bar orders agree follows the path, not the module's daily rule. NIFTY 50 (VAULT_IDX), no minutes, default parameters.
    #[test]
    fn gold_digger_lock_in_stop_follows_the_path_bar() {
        use crate::connors::{Ctx, Params};
        let path = std::env::var("VAULT_IDX").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../../../idx_data.csv").into());
        let data = crate::load_csv(&path).unwrap_or_else(|e| panic!("this test needs real data: set VAULT_IDX to idx_data.csv ({e})"));
        let rows = &data["NIFTY 50"];
        let x = Ctx::new(rows, rows, &[]);
        let t = super::run("atm00_gold_digger", &x, 0, rows.len() - 1, &Params::new()).unwrap();
        let z = t.iter().find(|z| rows[z.legs[0].i].date == "2010-11-26").expect("the trade");
        assert_eq!(rows[z.exit_i].date, "2010-11-29", "{} {}", z.exit_px, z.reason);
        assert!((z.exit_px - 5786.46).abs() < 0.06, "{}", z.exit_px);
    }
}
