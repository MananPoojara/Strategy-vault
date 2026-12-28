//! Leslie N. Masonson, All About Market Timing (McGraw-Hill 2004). Only the rules the vault does not
//! already hold: the VL4% model is `mbsot_zweig4`/`mzwws_four_percent` and the Hirsch Best Six Months is
//! `hsta_best6`, so neither is re-coded. Page refs are printed pages (PDF page = printed + 28).
//! Every fill is at the close of the signal day (Masonson's TradeStation tests: "All investments were
//! made the same day as the moving average crossover signal was given", p.143). Cash earns nothing, except
//! on the CASH list (T-bills) and the five 2:1 cards, whose margin account (R4 #727) charges the prime rate and pays T-bills on cash. Sources: library/masmt/.
use crate::books::apta::bars;
use crate::books::apwms::run_ls;
use crate::books::cmtl2::{ABOVE200, ABOVE50};
use crate::release::days as days_of;
use crate::connors::{claim, sma, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "masmt";
/// Admitted ids (authors/masonson/admission/SOURCE-CONTRACT.md).
pub const REVIEWED: &[&str] = &["masmt_above200", "masmt_above10w", "masmt_penn_vl4", "masmt_six_pct_weekly", "masmt_six_pct_daily", "masmt_vl4_20dma", "masmt_ma20_sar", "masmt_ma25w_sar", "masmt_ma50_200", "masmt_harding_bsm", "masmt_colby_oct27_sep5", "masmt_ndr_oct1_may3", "masmt_vakkur_switch", "masmt_sept_avoid", "masmt_colby_sept_short", "masmt_pres_best2", "masmt_pres_worst2", "masmt_midterm_nov_apr", "masmt_harding_sts", "masmt_mcdonald", "masmt_vix49"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

// ------------------------------------------------------------------ dates

fn ymd(s: &str) -> (i64, u32, u32) {
    (s[0..4].parse().unwrap_or(0), s[5..7].parse().unwrap_or(0), s[8..10].parse().unwrap_or(0))
}
fn ym(x: &Ctx, i: usize) -> (i64, u32) {
    let (y, m, _) = ymd(&x.r[i].date);
    (y, m)
}
/// Bars of calendar month (y, m); None unless a later month exists (the month is complete).
fn month_bars(x: &Ctx, y: i64, m: u32) -> Option<std::ops::Range<usize>> {
    let a = x.r.partition_point(|r| r.date.as_str() < format!("{y:04}-{m:02}-01").as_str());
    let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
    let b = x.r.partition_point(|r| r.date.as_str() < format!("{ny:04}-{nm:02}-01").as_str());
    (a < b && b < x.r.len()).then_some(a..b)
}
/// First bar dated on or after y-m-d ("or the next closest trading day if on that day the market was closed", p.114).
fn on_or_after(x: &Ctx, y: i64, m: u32, d: u32) -> Option<usize> {
    let k = x.r.partition_point(|r| r.date.as_str() < format!("{y:04}-{m:02}-{d:02}").as_str());
    (k < x.r.len()).then_some(k)
}
/// US presidential cycle: 0 election, 1 post-election, 2 midterm, 3 pre-election year.
fn cyc(y: i64) -> i64 {
    y.rem_euclid(4)
}

// ------------------------------------------------------------------ trades

fn mk(dir: f64, x: &Ctx, i: usize, w: f64) -> Trade {
    Trade { dir, legs: vec![Leg { i, px: x.c[i], w }], exit_i: i, exit_px: x.c[i], reason: String::new(),
        entry_kind: "close", signal_i: i, open: false, exits: vec![] }
}
fn close_at(mut t: Trade, x: &Ctx, i: usize, to: usize, why: &str) -> Trade {
    let k = i.min(to);
    (t.exit_i, t.exit_px, t.signal_i) = (k, x.c[k], k);
    t.open = i > to;
    t.reason = if t.open { "open".into() } else { why.into() };
    t
}

/// Harding STS: from 16 October to 19 April buy while MACD says buy, from 20 April to 15 October sell while it says sell.
fn harding_sts(x: &Ctx, from: usize, to: usize, zero: bool) -> Vec<Trade> {
    let (m, sig) = crate::books::hsta::macd(&x.c, 12, 25, 9);
    let (mut out, mut open): (Vec<Trade>, Option<Trade>) = (Vec::new(), None);
    // a season counts only if its first bar on or after 16 October is inside the run and has a MACD
    let (mut was_buying, mut season_in) = (true, false);
    for i in 0..to {
        let (_, mo, day) = ymd(&x.r[i].date);
        let buying = (mo, day) >= (10, 16) || (mo, day) < (4, 20);
        if buying && !was_buying { season_in = i >= from && sig[i].is_finite(); }
        was_buying = buying;
        let d = m[i] - if zero { 0.0 } else { sig[i] };
        if !(sig[i].is_finite() && d.is_finite()) { continue; }
        let px = x.r[i + 1].open;
        if open.is_none() && buying && season_in && d > 0.0 {
            let mut t = mk(1.0, x, i + 1, 1.0);
            (t.legs[0].px, t.entry_kind, t.signal_i) = (px, "next open", i);
            open = Some(t);
        } else if !buying && d < 0.0 {
            if let Some(mut t) = open.take() {
                (t.exit_i, t.exit_px, t.signal_i, t.reason) = (i + 1, px, i, "MACD sell from 20 April".into());
                out.push(t);
            }
        }
    }
    if let Some(mut t) = open {
        (t.exit_i, t.exit_px, t.signal_i, t.open, t.reason) = (to, x.c[to], to, true, "open".into());
        out.push(t);
    }
    out
}

/// Close-to-close windows (entry bar, exit bar or None = not yet known, direction, weight).
/// Entries outside [from, to) are dropped; an exit after `to` leaves the trade open, marked at `to`.
fn windows(x: &Ctx, from: usize, to: usize, w: Vec<(usize, Option<usize>, f64, f64)>, why: &str) -> Vec<Trade> {
    let mut out: Vec<Trade> = vec![];
    for (e, xi, dir, wt) in w {
        if e < from || e >= to || out.last().is_some_and(|t| e < t.exit_i) || xi.is_some_and(|k| k <= e) {
            continue;
        }
        out.push(close_at(mk(dir, x, e, wt), x, xi.unwrap_or(usize::MAX), to, why));
    }
    out
}

/// Position events -> trades. `ev[i]` = Some((dir, why)) when the rule's position becomes `dir`
/// (+1 long, -1 short, 0 cash) at bar i's close; an event equal to the current rule position is a
/// no-op ("if the other strategy issued a buy signal while the current buy signal was in place, no action
/// would be necessary", p.171). Rule state runs from bar 0; a position the rules already hold at
/// `from` is not reported (flat until the next event). `stop` > 0: optional loss stop of `stop`%
/// from the entry (p.135 "limit your loss to a maximum 10% on each trade and if you are stopped out,
/// just sit tight and wait for the next signal"): checked on later bars, gap through = open.
fn run_events(x: &Ctx, from: usize, to: usize, ev: &[Option<(i8, String)>], stop: f64) -> Vec<Trade> {
    let (mut out, mut cur, mut virt) = (vec![], None::<Trade>, 0i8);
    for i in 0..=to {
        if stop > 0.0 {
            if let Some(t) = cur.as_ref().filter(|t| i > t.legs[0].i) {
                let e = t.legs[0].px;
                let hit = if t.dir > 0.0 {
                    let s = e * (1.0 - stop / 100.0);
                    (x.l[i] <= s).then(|| x.o[i].min(s))
                } else {
                    let s = e * (1.0 + stop / 100.0);
                    (x.h[i] >= s).then(|| x.o[i].max(s))
                };
                if let Some(px) = hit {
                    let mut t = cur.take().unwrap();
                    (t.exit_i, t.exit_px, t.signal_i, t.reason) = (i, px, i, format!("{stop}% loss stop"));
                    out.push(t);
                }
            }
        }
        if let Some((d, why)) = &ev[i] {
            if *d != virt {
                if let Some(t) = cur.take() {
                    out.push(close_at(t, x, i, to, why));
                }
                virt = *d;
                if *d != 0 && i >= from && i < to {
                    cur = Some(mk(*d as f64, x, i, 1.0));
                }
            }
        }
    }
    if let Some(t) = cur {
        out.push(close_at(t, x, usize::MAX, to, ""));
    }
    out
}

/// masmt p.93-99: a reading at an extreme followed by one the other way. NaN readings give nothing.
fn breadth_turn(prev: f64, now: f64, hi: f64, lo: f64) -> Option<i8> {
    if prev <= lo && now > prev { Some(1) } else if prev >= hi && now < prev { Some(0) } else { None }
}

/// Percentage-reversal model on the closes of bars `idx`: buy when a close is >= `up`% above the lowest
/// close since the last sell (or the start), sell when a close is <= `dn`% below the highest close since
/// the last buy (or the start). Returns (bar, +1 / -1).
pub fn swing_events(c: &[f64], idx: &[usize], up: f64, dn: f64) -> Vec<(usize, i8)> {
    let (u, d) = (1.0 + up / 100.0, 1.0 - dn / 100.0);
    let mut ev = vec![];
    let Some(&i0) = idx.first() else { return ev };
    let (mut st, mut lo, mut hi) = (0i8, c[i0], c[i0]);
    for &i in &idx[1..] {
        let v = c[i];
        if st <= 0 && v >= lo * u {
            ev.push((i, 1));
            (st, hi) = (1, v);
        } else if st >= 0 && v <= hi * d {
            ev.push((i, -1));
            (st, lo) = (-1, v);
        } else {
            lo = lo.min(v);
            hi = hi.max(v);
        }
    }
    ev
}

/// Crossings of `a` over `b` on bars `idx` (values indexed by position in idx): +1 when a rises from
/// <= b to > b, -1 when it falls from >= b to < b.
pub fn cross_events(idx: &[usize], a: &[f64], b: &[f64]) -> Vec<(usize, i8)> {
    (1..idx.len())
        .filter(|&k| a[k].is_finite() && b[k].is_finite() && a[k - 1].is_finite() && b[k - 1].is_finite())
        .filter_map(|k| {
            if a[k] > b[k] && a[k - 1] <= b[k - 1] {
                Some((idx[k], 1))
            } else if a[k] < b[k] && a[k - 1] >= b[k - 1] {
                Some((idx[k], -1))
            } else {
                None
            }
        })
        .collect()
}

fn to_ev(n: usize, evs: &[(usize, i8)], short: bool, up: &str, dn: &str) -> Vec<Option<(i8, String)>> {
    let mut v = vec![None; n];
    for &(i, d) in evs {
        v[i] = Some(if d > 0 { (1, up.to_string()) } else { (if short { -1 } else { 0 }, dn.to_string()) });
    }
    v
}

/// Month-by-month allocation (Vakkur's monthly-return tests, Tables 7-4 / 8-3): weight `w(y, m)` of the
/// month ending at each month-end close, held from the previous month-end close. Runs of whole
/// months at weight 1 are one trade; any other weight is one trade per month (monthly rebalanced);
/// 0 = cash.
fn monthly(x: &Ctx, from: usize, to: usize, w: impl Fn(i64, u32) -> f64, why: &str) -> Vec<Trade> {
    let me = bars(x, 2);
    let mut win: Vec<(usize, Option<usize>, f64, f64)> = vec![];
    let mut run: Option<usize> = None; // start of a weight-1 run
    for k in 1..me.len() {
        let (a, b) = (me[k - 1], me[k]);
        let (y, m) = ym(x, b);
        let wt = w(y, m);
        if wt == 1.0 {
            run.get_or_insert(a);
        } else if let Some(s) = run.take() {
            win.push((s, Some(a), 1.0, 1.0));
        }
        if wt != 1.0 && wt != 0.0 {
            win.push((a, Some(b), 1.0, wt));
        }
    }
    if let Some(s) = run {
        win.push((s, None, 1.0, 1.0));
    }
    win.sort_by_key(|t| t.0);
    windows(x, from, to, win, why)
}

// ------------------------------------------------------------------ 2:1 cards (R4 #727)

/// The printed leverage cards (pp.110, 122-124). Each runs on its own margin account, `margin_account`.
pub const LEVERED: &[&str] = &["masmt_vakkur_lev_seasonal", "masmt_vakkur_lev_all", "masmt_pres_lev2", "masmt_pres_lbm", "masmt_pres_optimal", "masmt_merriman_lev", "masmt_vl4_lev"];
/// Cards that never borrow but hold printed T-bill cash (lead 22:55): same account, DTB3 on the idle part. Not on Indian tickers (US bills).
pub const CASH: &[&str] = &["masmt_vakkur_switch", "masmt_pres_best2", "masmt_pres_worst2"];
const CASH_BASIS: &str = "Cash account. The idle part of the account earns the last 3-month T-bill rate (FRED DTB3) dated before the day, actual/360; no rate is held before 1954 or after the series ends, and cash earns 0 there. Indian tickers: cash earns 0.";
const MARGIN_MODEL: &str = "margin_account_v1";
const MARGIN_BASIS: &str = "Margin account (R4 #727). A leveraged month holds the position's share times the account value at the month-end close and is reset at the next month end. The borrowed part pays the US bank prime rate (DPRIME; the book prints no margin rate); idle cash earns the 3-month T-bill (DTB3; the book keeps cash in T-bills). Both rates are the last one dated on an earlier trading day, accrued on calendar days / 360. The run starts where both rates are held (August 1955) and ends where they end. Each month is closed and reopened, so fees are charged on the whole position every month and costs weigh heavily.";

/// The rate on each bar: the latest value dated on an earlier bar (R4 #372 lag), at most ten bars old, else NaN.
fn lagged(v: &[f64]) -> Vec<f64> {
    let (mut last, mut at) = (f64::NAN, 0);
    v.iter().enumerate().map(|(i, &r)| { let out = if i - at <= 10 { last } else { f64::NAN }; if r.is_finite() { (last, at) = (r / 100.0, i); } out }).collect()
}

/// Account value over bars from..=to: `trades` in entry order, leg weight = exposure as a multiple of the account.
/// `days[k]` = calendar days from bar k-1 to k; `borrow`/`lend` = yearly rates as fractions.
fn margin_equity(c: &[f64], days: &[f64], borrow: &[f64], lend: &[f64], trades: &[Trade], from: usize, to: usize, cost: f64) -> (Vec<f64>, Vec<f64>, Option<usize>) {
    let mut eq = vec![1.0; to - from + 1];
    let mut alloc = vec![0.0; trades.len()];
    let (mut cur, mut next, mut n) = (1.0, from, 0);
    let mut k = from;
    while k <= to {
        if k >= next && k > from { cur *= 1.0 + lend[k] * days[k] / 360.0; } // flat over this bar
        if n < trades.len() && trades[n].legs[0].i == k {
            let t = &trades[n];
            let (w, e0) = (t.legs[0].w, cur);
            alloc[n] = w * e0;
            let mut interest = 0.0;
            for j in k..=t.exit_i {
                if j > k { interest += if w > 1.0 { -(w - 1.0) * borrow[j] } else { (1.0 - w) * lend[j] } * days[j] / 360.0; }
                let px = if j == t.exit_i { t.exit_px } else { c[j] };
                let fees = if j == t.exit_i { 2.0 * w * cost } else { w * cost };
                eq[j - from] = e0 * (1.0 + w * t.dir * (px / t.legs[0].px - 1.0) + interest - fees);
                if eq[j - from] <= 0.0 { eq[j - from..].fill(0.0); return (eq, alloc, Some(j)); }
            }
            cur = eq[t.exit_i - from];
            k = t.exit_i;
            next = k + 1;
            n += 1;
            // the next position may open on the same close
            if n < trades.len() && trades[n].legs[0].i == k { continue; }
        } else {
            eq[k - from] = cur;
        }
        k += 1;
    }
    (eq, alloc, None)
}

/// The run of a 2:1 card (None = not one of them).
pub fn margin_account(id: &str, x: &Ctx, from: usize, to: usize, cost: f64, p: &Params) -> Option<Result<(usize, usize, crate::options::Account), String>> {
    let cash = CASH.contains(&id) && !crate::nse_holidays::is_india(x) && x.extra.contains_key("DTB3");
    if !cash && !LEVERED.contains(&id) { return None; }
    let (Some(borrow), Some(lend)) = (if cash { x.extra.get("DTB3") } else { x.extra.get("DPRIME") }, x.extra.get("DTB3")) else { return Some(Err("needs_data: DPRIME and DTB3 (margin and T-bill rates)".into())) };
    let (mut borrow, mut lend) = (lagged(borrow), lagged(lend));
    // a cash card never borrows: where no bill rate is held its cash earns 0 and the window is not cut
    if cash { for v in borrow.iter_mut().chain(lend.iter_mut()) { if !v.is_finite() { *v = 0.0; } } }
    let Some(start) = (from..=to).find(|&k| borrow[k].is_finite() && lend[k].is_finite()) else { return Some(Err("calculation_unavailable: the window ends before the margin and T-bill rates are held (August 1955)".into())) };
    // the run also ends where the rates end (they stop before the newest prices)
    let to = (start..=to).take_while(|&k| borrow[k].is_finite() && lend[k].is_finite()).last().unwrap_or(start);
    let days: Vec<f64> = (0..=to).map(|k| if k == 0 { 0.0 } else { (days_of(&x.r[k].date) - days_of(&x.r[k - 1].date)) as f64 }).collect();
    let trades = run_trades(id, x, start, to, p)?;
    let (equity, alloc, ruin) = margin_equity(&x.c, &days, &borrow, &lend, &trades, start, to, cost);
    let (gross, _, _) = margin_equity(&x.c, &days, &borrow, &lend, &trades, start, to, 0.0);
    let (mut out, mut allocs) = (vec![], vec![]);
    for (t, a) in trades.into_iter().zip(alloc) {
        if a <= 0.0 { continue; }
        let mut t = t;
        if t.legs[0].w > 1.0 { t.reason = format!("{} · {}x, borrowing at prime", t.reason, t.legs[0].w); }
        t.legs[0].w = 1.0;
        if let Some(k) = ruin { if t.exit_i > k { t.exit_i = k; t.exit_px = x.c[k]; t.signal_i = k; t.open = false; t.reason = format!("{} · account wiped out", t.reason); } }
        out.push(t);
        allocs.push(a);
    }
    Some(Ok((start, to, crate::options::Account { trades: out, alloc: allocs, equity, gross, ruin, model: MARGIN_MODEL, basis: if cash { CASH_BASIS } else { MARGIN_BASIS }, leverage: None, turnover: Vec::new() })))
}

// ------------------------------------------------------------------ catalogue

const NDX6: &[&str] = &[
    "E|\"if the COMPX rises 6 percent from a previous low, then a buy signal is generated on that Friday\" (p.184)",
    "X|\"a 6 percent drop from a previous high generates a sell signal on that Friday. On the sell signal the strategy went short instead of going into cash\" (p.184)",
    "F|Same rules as the VL4%: \"If the VLCI rises 4 percent from its last market low ... based solely on its weekly Friday closing price, that is a buy signal\"; \"If the VLCI declines from its last market top by 4 percent ... based on a weekly Friday closing price, that is a sell signal\" (p.154)",
    "F|Start: \"look for a buy signal when the weekly price goes up by 4 percent from any previous weekly close. Alternatively, a sell signal is generated when the index closes down 4 percent from a prior high\" (p.177): the first signal may be either.",
    "F|[Read] Low / high = lowest / highest weekly close since the last signal (start: the first weekly close). Weekly close = last bar of each Monday-Friday week; fill at that close (\"try to make the investment on Friday\", p.177).",
];

pub fn catalogue() -> Vec<StrategyDef> {
    use Status::*;
    let d = |id, name, group, dir, status, rules, notes, claim| StrategyDef {
        id, name, group, session: 0, dir, status, needs_volume: false, needs_vix: false, needs_series: if id == "masmt_above200" { &[ABOVE200] } else if id == "masmt_above10w" { &[ABOVE50] } else if id == "masmt_penn_vl4" { &["VALUE_LINE_GEOM"] } else if LEVERED.contains(&id) { &["DPRIME", "DTB3"] } else { &[] }, book: BOOK, rules, notes, claim,
    };
    let dup = |id, name, group, why, rules, notes| d(id, name, group, "Long", NotTestable(why), rules, notes, None);
    vec![
        // ---- Ch 11 percentage-filter models
        d("masmt_six_pct_weekly", "Nasdaq 6% weekly strategy (NC6% / NDX6%)", "Ch 11 · Nasdaq Composite 6 Percent Strategy", "Long/Short", Live, NDX6,
            "Book indices: Nasdaq Composite (Norgate $COMP is held since R4 #394, but this card is not admitted on it) and Nasdaq 100 (NDX, in the US file from 1990). NDX6% printed for 11/1990-11/2002 -> compared on NDX. Optimisation variants (p.186): p.buy_pct=5 / p.sell_pct=6 or 8. NIFTY/SPX = instrument swap.",
            claim("55", "47%", "$599,337 net on $100,000 (22.34%/yr; PF 2.13; avg win/avg loss 2.38)", "", "NDX weekly 11/1990-11/2002 (NC6% 2/1971-11/2002: 94 trades, 54.3%, PF 2.37, 18.77%/yr)")),
        d("masmt_six_pct_daily", "Nasdaq 6% daily strategy (Tests 3 and 4)", "Ch 11 · Nasdaq Composite 6 Percent Strategy", "Long/Short", Live,
            &["E|\"I decided to run the same strategy on a daily basis\" (p.186): the 6% rules on daily closes, long on a buy, short on a sell",
              "X|Opposite signal reverses the position (p.184 rules)",
              "F|Book verdict: \"this daily strategy should be avoided at all costs\" (p.187). Optimum quoted: 11% (Nasdaq Composite), 12% (NDX) both sides."],
            "Printed: NDX daily 6% 11/1990-11/2002 lost $88,806 (-17.4%/yr); Nasdaq Composite daily 6% made $15,040. Run on NDX for the comparison.",
            claim("", "", "NDX: loss $88,806 on $100,000", "", "NDX daily 11/1990-11/2002")),
        d("masmt_vl4_20dma", "VL4% daily combined with the 20-dma", "Ch 10 · Combining the VL4% VLAI Daily Strategy with the 20-dma", "Long/Short", Live,
            &["E|\"1. A buy signal occurs when the VLAI rises 4 percentage points from a bottom. 2. A buy signal occurs when the VLAI pierces its 20-dma to the upside, from below\" (p.171)",
              "E|\"3. The earliest buy signal occurring on either strategy would be taken first ... if the other strategy issued a buy signal while the current buy signal was in place, no action would be necessary\" (p.171)",
              "X|\"4. A sell signal occurs when the VLAI declines 4 percentage points from a top. 5. A sell signal occurs when the VLAI drops below its 20-dma to the downside, from above. 6. The earliest sell signal ... would be taken first\" (p.171)",
              "F|[Read] Each sub-model keeps its own state (the 4% swing tracker and the 20-day SMA crossing); the position follows the most recent signal of either. Sells go short: the VL4% TradeStation tests went short (\"This is the same approach used in the previous chapter\", p.184). p.short=0 = cash instead.",
              "F|[Read] '4 percentage points' = 4 percent of the bottom/top close (the VL4% definition, p.154). If both fire opposite ways on one day the 20-dma signal (applied second) wins."],
            "Book index: Value Line Arithmetic Index (not in the vault); run on SPX/DJI/NDX/NIFTY as an instrument swap.",
            claim("207", "", "$521,632 gain on $100,000 (21.67%/yr)", "", "VLAI daily 12/1992-11/2002 (VL4% daily alone 61 trades; 20-dma alone 201 trades, $425,744)")),
        // ---- Ch 9 moving averages
        d("masmt_ma20_sar", "Nasdaq Composite 20-dma strategy", "Ch 9 · 20-dma-Nasdaq Composite Index Test", "Long/Short", Live,
            &["E|\"The second back test of the Nasdaq Composite Index used a 20-dma ... the same assumptions\" (p.144): buy when the daily close pierces the 20-day simple MA from below",
              "X|Sell and go short when the close drops below the 20-dma (25-wma box p.143: \"a sell signal is given and a short position is taken\")",
              "F|\"All investments were made the same day as the moving average crossover signal was given\" (p.143): fills at the signal close. SMA definition p.131.",
              "F|Optional (p.short=0): sell to cash. Optional (p.stop=10): \"limit your loss to a maximum 10% on each trade\" (p.135) - not part of the printed tests, off by default."],
            "Book index: Nasdaq Composite 2/1971-12/2002 (run on the held Norgate $COMP, price index, R4 #394; NDX/SPX/other runs are instrument swaps, not this window). Optimisation p.145: 18-dma best ($56.02M, 22.47%/yr). The VLAI 20-dma (p.176, 201 trades) is the same rule.",
            claim("664", "38.25%", "$70,125 per trade ($46,563,046 net on $100,000; PF 1.64)", "98.03% in market", "Nasdaq Composite daily 2/25/1971-12/27/2002")),
        d("masmt_ma25w_sar", "Nasdaq Composite 25-wma strategy", "Ch 9 · 25-Wma-Nasdaq Composite Index Test", "Long/Short", Live,
            &["E|\"Buy signal. When the closing weekly price of the Nasdaq Composite Index pierces the 25-wma from below, a buy signal is given.\" (p.143)",
              "X|\"Sell signal. When the closing weekly price of the Nasdaq Composite Index drops below the 25-wma, a sell signal is given and a short position is taken.\" (p.143)",
              "F|25-week simple MA of weekly closes (last bar of each Monday-Friday week); fill at that close (p.143 \"same day\"). Optional p.short=0 / p.stop=10 as for the 20-dma."],
            "Book index: Nasdaq Composite 2/5/1971-12/27/2002 (run on the held Norgate $COMP, price index, R4 #394; other tickers are instrument swaps).",
            claim("97", "42.27%", "$44,071 per trade ($4,274,870 net on $100,000; PF 2.98; win/loss 4.06)", "93.76% in market", "Nasdaq Composite weekly 2/5/1971-12/27/2002")),
        d("masmt_ma50_200", "50-dma / 200-dma dual crossover", "Ch 9 · How to Use Single and Dual Moving Averages", "Long", Live,
            &["E|\"a buy signal is given when the 50-dma crosses over the 200-dma\" (p.135)",
              "X|\"and a sell signal is given when the 50-dma falls below the 200-dma\" (p.135)",
              "F|\"When you sell, you can either go into a money fund or, if you are an aggressive investor, go short\" (p.135): default = money fund (cash); p.short=1 = short. Fills at the signal close (book silent; the chapter's tests trade the same day, p.143)."],
            "No printed test (Fig 9-1 S&P 500 example: 50-dma crossed below the 200-dma in early November 2001, the last signal through 2002, p.134).", None),
        // ---- Ch 7 calendar
        d("masmt_sept_avoid", "Avoid September entirely (Vakkur)", "Ch 7 · Vakkur's contribution to seasonal investing", "Long", Live,
            &["X|\"Liquidate investments on the last trading day of August\" (p.110)",
              "E|\"and buy back on the first trading day in October. Then, don't sell again until the last trading day of August of the next year\" (p.110). Fills at those days' closes (time of day not given)."],
            "Vakkur: S&P 500 1950-1995 ex dividends, $10,000 -> $624,135 (9.6%/yr, Table 7-4); 1996-2001 $19,411 (11.69%/yr, Table 7-5). Siegel's 'every month except September' (Stocks for the Long Run Fig 18-4) is the same rule.",
            claim("", "", "$10,000 -> $624,135 (9.6%/yr)", "11 months", "S&P 500 1/1950-12/1995")),
        d("masmt_colby_sept_short", "Colby September short", "Ch 7 · Additional testing of September avoidance", "Long/Short", Live,
            &["E|\"instead of going to all cash in September, Colby sold short on the last trading day in August and covered the short on the last trading day in September\" (p.114)",
              "X|Short covered and long again at the close of the last trading day of September: the strategy is the September-avoidance strategy with a short instead of cash (p.114; Conclusions p.115 \"shorting during September and covering and going long in October\")",
              "F|[Read] Long re-entered at the close of the last trading day of September (the cover)."],
            "Colby: DJIA 1900-2000, $100 -> profit $164,048 (B&H ending $22,055). DJIA in the vault from 1970.",
            claim("", "", "$100 -> $164,048 profit", "", "DJIA 1900-2000")),
        d("masmt_colby_oct27_sep5", "Colby Oct 27 long / Sep 5 short", "Ch 7 · Additional testing of September avoidance", "Long/Short", Live,
            &["E|\"bought on October 27 (or the next closest trading day if on that day the market was closed), and sold on the next September 5 (or the next closest trading day ...)\" (p.114)",
              "X|\"The same short strategy was used on September 5 and covered on October 27\" (p.114): the long is sold and the short covered on those days. Fills at the closes."],
            "Colby: DJIA 1900-2000, $100 -> $644,467 (B&H $20,699).",
            claim("", "", "$100 -> $644,467", "", "DJIA 1900-2000")),
        d("masmt_ndr_oct1_may3", "Ned Davis October 1 - May 3", "Ch 7 · Calendar-based investing (background)", "Long", Live,
            &["E|\"entering into the market every October 1\" (p.100)", "X|\"and exiting the following May 3\" (p.100)",
              "F|[Read, B] Non-trading date -> next trading day (the convention the chapter states for Colby's dates, p.114); fills at the close."],
            "Ned Davis Research via Barron's: $10,000, 1950-2000, total gain $585,909 (S&P implied).",
            claim("", "", "$10,000 -> gain $585,909", "~7 months", "1950-2000")),
        d("masmt_harding_bsm", "Harding's adjusted Best Six Months (calendar)", "Ch 7 · Conclusions", "Long", Live,
            &["E|\"Invest in the stock market ... on the last day in October of each year\" (p.115)",
              "X|\"and then sell on the fourth business day in May of the following year\" (p.115)",
              "F|p.106 states Harding's research used \"the next-to-last trading day of October\" for the entry: p.entry_ntl=1 selects it (not the default)."],
            "Near-duplicate of apta_six_best (exit on/before May 4). No printed result for the calendar-only version.", None),
        d("masmt_harding_sts", "Harding Seasonal Timing Strategy (MACD)", "Ch 7 · Sy Harding's Street Smart Report", "Long", Live,
            &["E|\"buys on the first MACD buy signal that takes place (or is already in place) on or after October 16\" (p.108)",
              "X|\"the first MACD sell signal that takes place (or is already in place) on or after April 20\" (p.108)",
              "F|MACD = the 12-day average of closing prices minus the 25-day average (exponential averages); its signal line is the 9-day average of the MACD. A buy signal means MACD above the signal line, a sell signal below it. Filled at the next day's open.",
              "F|Sell signals between 16 October and 19 April are ignored, as p.108 says. A season already under way when the data or the chosen start date begins is skipped: its October signal is not in the run.",
              "F|Not modelled: interest on cash while out of the market (p.109), dividends, index-fund costs."],
            "[Unstated choices 3] (1) 'buy/sell signal' is read as MACD against its signal line; the option 'zero line' buys above 0 and sells below 0 instead; (2) 12,25,9 is taken from p.115, which is advice for the Hirsch/Harding calendar strategy (the zero-line option borrows from the same passage, whose windows are April-June and October-December); (3) fill at the next open. Not compared with Table 7-3: p.108 says the 1999-2002 returns are the live newsletter portfolio in index funds, and the revised method is given only by hotline and web site (p.116). hsta_best6_macd is the Almanac's version (other dates and settings).", None),
        d("masmt_vakkur_may_oct", "Vakkur worst months (May-October)", "Ch 7 · Vakkur Table 7-4", "Long", Live,
            &["E|\"3. Invest during Hirsch's worst months using a May entry and an October exit date\" (p.110)",
              "X|[Read] Exit at the October month-end close (Vakkur's tests are monthly returns: invested from the April month-end close)."],
            "Contrast strategy. S&P 1950-1995: $10,000 -> $58,670 (4.0%/yr).", claim("", "", "$10,000 -> $58,670 (4.0%/yr)", "6 months", "S&P 500 1950-1995")),
        d("masmt_vakkur_switch", "Vakkur switching strategy (100/50/0)", "Ch 7 · Vakkur Table 7-4", "Long", Live,
            &["E|\"Be 100 percent invested in the best six months of November, December, January, March, April, and July\" (p.110)",
              "E|\"Be 50 percent invested and have 50 percent in cash (T-bills) in the next best three months of February, August, and October\" (p.110)",
              "X|\"And be 100 percent in cash for the worst three months of May, June, and September\" (p.110)",
              "F|[Read] Monthly allocation from month-end close to month-end close; 50% months are one trade each (rebalanced monthly). Cash earns the 3-month T-bill rate (DTB3) where held (from 1954; not on Indian tickers)."],
            "S&P 1950-1995 ex dividends: $10,000 -> $997,620 (10.8%/yr), max annual loss -24.7%.",
            claim("", "", "$10,000 -> $997,620 (10.8%/yr)", "", "S&P 500 1950-1995")),
        d("masmt_vakkur_lev_seasonal", "Vakkur 2:1 leverage in the best months", "Ch 7 · Vakkur Table 7-4", "Long", Live,
            &["E|\"5. Have a 2:1 leverage, where 50 percent is invested with margin (2:1 leverage) for the best six months. As defined in strategy number 4, 100 percent is invested in the next best three months, and 100 percent is in cash for the worst three months\" (p.110)",
              "X|Cash in May, June and September (strategy 4's worst three months). 2:1 is reset at each month end; the borrowed part pays the prime rate (the book prints no margin rate), cash months earn the 3-month T-bill."],
            "S&P 1950-1995: $10,000 -> $1,839,958 (12.3%/yr), max annual loss -49.6%.",
            claim("", "", "$10,000 -> $1,839,958 (12.3%/yr)", "", "S&P 500 1950-1995")),
        d("masmt_vakkur_lev_all", "Vakkur 2:1 leverage all months", "Ch 7 · Vakkur Table 7-4", "Long", Live,
            &["E|\"6. Invest in all months of the year with 2:1 leverage\" (p.110)", "X|No exit: each month is closed and re-opened at the month-end close (monthly rebalancing of the 2:1 position); the borrowed part pays the prime rate (the book prints no margin rate)."],
            "S&P 1950-1995: $10,000 -> $54,903 (3.9%/yr), max annual loss -70.6%.",
            claim("", "", "$10,000 -> $54,903 (3.9%/yr)", "", "S&P 500 1950-1995")),
        // ---- Ch 8 presidential cycle
        d("masmt_pres_best2", "Pre-election and election years only", "Ch 8 · Vakkur's Leveraged Strategies (Table 8-3)", "Long", Live,
            &["E|\"investing only during the best performing two presidential cycle years - the pre-election and election years\" (p.122)",
              "X|\"and remaining in cash for the other two years\" (p.122)",
              "F|[Read] Cash earns the 3-month T-bill rate (DTB3) where held (from 1954; not on Indian tickers), as Table 8-3 gives its cash line a return.",
              "F|Pre-election year = year before a US presidential election (1987, 1991, ...), election year = divisible by 4 (p.120). Invested from the December close of the midterm year to the December close of the election year."],
            "S&P 1950-1995: $10,000 -> $733,605 (10.0%/yr, max annual loss -18.7%). Freeburg DJIA 1886-2001: 5.9%/yr vs 5.2% (p.126). US cycle kept on NIFTY (instrument swap only).",
            claim("", "", "$10,000 -> $733,605 (10.0%/yr)", "2 years", "S&P 500 1950-1995")),
        d("masmt_pres_worst2", "Post-election and midterm years only", "Ch 8 · Table 8-3", "Long", Live,
            &["E|\"investing only in the worst two performing presidential cycle years - the postelection and midterm election years\" (p.122)", "X|Cash in the pre-election and election years", "F|[Read] Cash earns the 3-month T-bill rate (DTB3) where held (from 1954; not on Indian tickers), as in Table 8-3."],
            "Contrast. S&P 1950-1995: $10,000 -> $56,297 (3.9%/yr).", claim("", "", "$10,000 -> $56,297 (3.9%/yr)", "2 years", "S&P 500 1950-1995")),
        d("masmt_pres_lev2", "Presidential 2:1 leverage", "Ch 8 · Table 8-3", "Long", Live,
            &["E|\"This strategy used 50 percent margin in the pre-election year, invested funds with no margin in the election year, and was 100 percent in cash for the other two years\" (p.122-124)",
              "X|Cash from the December close of the election year through the midterm year. Pre-election months at leg weight 2 (one trade per month), election year at weight 1. The borrowed part pays the prime rate (the book prints no margin rate), cash years earn the 3-month T-bill."],
            "S&P 1950-1995: $10,000 -> $1,272,369 (11.4%/yr), max annual loss -46.0%.", claim("", "", "$10,000 -> $1,272,369 (11.4%/yr)", "", "S&P 500 1950-1995")),
        d("masmt_pres_lbm", "Leveraged Best Months (LBM)", "Ch 8 · Table 8-3", "Long", Live,
            &["E|\"the best performing months (November to April) of the year were leveraged 2 to 1 (50 percent margin) in the pre-election and election years, 100 percent was invested during these same months in the postelection and midterm election years\" (p.124)",
              "E|\"and 100 percent was invested during the May-October period during the same two years\" (p.124)",
              "X|\"The only time that there would be a 100 percent cash allocation would be in the May-October postelection and midterm election years.\" (p.124)",
              "F|[Read] The last sentence fixes 'the same two years' = pre-election and election years. Each month belongs to its calendar year's cycle type."],
            "S&P 1950-1995: $10,000 -> $2,183,257 (12.7%/yr), max annual loss -21.2%.", claim("", "", "$10,000 -> $2,183,257 (12.7%/yr)", "", "S&P 500 1950-1995")),
        d("masmt_pres_optimal", "Vakkur Optimal Months", "Ch 8 · Table 8-3", "Long", Live,
            &["E|\"2:1 leverage in pre-election and election years in the following months in those years: January to April, July, November and December\" (Table 8-3 note, p.123)",
              "X|\"100% cash in May and September of all 4 years, and June and August of the postelection and midterm election years\" (p.123)",
              "E|\"and 100% invested in all the other months not mentioned\" (p.123)"],
            "S&P 1950-1995: $10,000 -> $5,189,384 (14.9%/yr); Freeburg 1995-4/2002: 17.4%/yr vs 10.7% (p.126).", claim("", "", "$10,000 -> $5,189,384 (14.9%/yr)", "", "S&P 500 1950-1995")),
        d("masmt_midterm_nov_apr", "Midterm-year November-April", "Ch 8 · Midterm to election year phenomena (Table 8-6)", "Long", Live,
            &["E|\"the performance of the November through April time frame for each midterm election year from 1950 through 1998\" (p.127): long from the October month-end close of each midterm year (1950, 1954, ... ) ",
              "X|to the April month-end close of the following year (Table 8-6 'Nov.-Apr.' % changes)"],
            "Table 8-6 S&P 500: every one of 13 periods 1950-1998 up, mean 18.1%; 1986 18.2%, 1990 23.5%, 1994 9.0%, 1998 21.5%.",
            claim("13", "100%", "+18.1% mean", "6 months", "S&P 500 midterm years 1950-1998")),
        d("masmt_penn_vl4", "Value Line 4% signal traded on another index (Penn)", "Ch 10", "Long/Short", Live,
            &["E|\"that investing in the Nasdaq Composite Index produced triple the gain of an investment in the S&P 500 Index\" (p.157): buy the chosen market when the Value Line index rises 4% from its low weekly close",
              "X|sell and go short when it falls 4% from its high weekly close (the Zweig / Davis model Penn reviewed, p.155)"],
            "[3 unstated choices] Penn gives no detail: weekly closes, long and short as in the Davis test, fill at the same day's close. The signal is the Value Line Geometric index (to September 2020). Jurik (ed.), Computerized Trading pdf pp.200-201, tests the same idea on daily closes with 3.9% up and 1.3% down (daily = 1); there it trades the Value Line index itself.",
            None),
        // ---- Ch 4 breadth (R4 #1056, lane K2)
        d("masmt_above200", "Stocks above their 200-day average: 70 / 20 extremes", "Ch 4 · Ten indicators", "Long", Live,
            &["E|\"only about 20 percent of all stocks are trading above their 200-dma\" at bottoms (p.94): buy when the share is 20 or less and turns up",
              "X|\"When the market peaks, you will find that 70 percent or more\" (p.94): out when the share is 70 or more and turns down"],
            "UNVERIFIED, no printed result. [2 unstated or replaced] (1) the share is counted on the vault's S&P 500 stocks (ever-members with a price file, to 11 Sep 2020), not all NYSE stocks; (2) a turn is the first reading the other way, waited for as the book says on p.99.", None),
        d("masmt_above10w", "Stocks above their 10-week average: 78 / 20 turns", "Ch 4 · Ten indicators", "Long", Live,
            &["E|\"when the 10-wma bottoms at 20 percent or below, and begins to turn up get ready to go long\" (p.99)",
              "X|\"When the 10-wma hits 78 percent or higher, and then starts turning down\" (p.99): out"],
            "UNVERIFIED, no printed result. Read at each week's last close; 50 days stand for 10 weeks as printed (\"equivalent to a 50-dma\"). [2 unstated or replaced] (1) the share is counted on the vault's S&P 500 stocks (ever-members with a price file, to 11 Sep 2020), not all NYSE stocks; (2) a turn is the first weekly reading the other way.", None),
        // ---- seen, not re-coded
        dup("masmt_vl4", "Value Line 4% strategy (VL4%)", "Ch 10", "duplicate: mbsot_zweig4 (p.pct=4, p.short=1) / mzwws_four_percent", &["E|\"If the VLCI rises 4 percent from its last market low ... that is a buy signal\" (p.154)"], "For a Value Line run: the signal series, the Value Line Composite (Geometric) Index (PDF p.183), is held as $VLIC 1961-06-30 to Sept 2020, but no run reading it as the signal is coded."),
        dup("masmt_bsm", "Hirsch Best Six Months (Nov 1 - Apr 30)", "Ch 7", "duplicate: hsta_best6 / kftsm_hirsch", &["E|\"invest ... on November 1 of each year, and then sell on April 30 of the following year\" (p.104)"], "Vakkur's Nov-Apr row (Table 7-4: $703,935) is the same rule."),
        dup("masmt_colby_ma", "Colby DJIA moving-average tests (66 / 126 / 200 days, long and short)", "Ch 9 · Colby's DJIA tests", "duplicate: same price/SMA stop-and-reverse as masmt_ma20_sar with p.n=66/126 (and rwmts_sma200_sar for 200)",
            &["E|\"A buy signal was generated when the DJIA price pierced the moving average ... to the upside, and a sell signal ... below ... All sell signals were used to short the market\" (p.136)"],
            "126-dma: 886 trades, 21% profitable, avg win $6886.30 / avg loss -$1238.08, 42 days (DJIA 1900-2001)."),
        dup("masmt_merriman_100", "Merriman 100-dma (long / money market)", "Ch 9", "duplicate: apta_ma100_dji (same 100-day price crossing, long/cash)", &["E|\"signals were initiated when the index prices crossed their respective moving average to the upside (a buy signal) and the downside (a sell signal)\"; \"On all sell signals, the proceeds were invested into a money market account\" (p.138-139)"], "Nasdaq 100 1972-2001 18.9%/yr."),
        dup("masmt_murphy_50", "Murphy Nasdaq 50-dma", "Ch 9", "duplicate: same long/cash price-SMA crossing as apta_ma200_dji / kftsm_hh_ma with a 50-day length", &["E|\"selling whenever the Nasdaq fell under its 50-dma (and re-entering when it rose back above it)\" (p.142)"], "Nasdaq 1972-2002 +13,794%."),
        // ---- R4 #1056 (lane K4). Pages here are PDF pages.
        d("masmt_mcdonald", "McDonald 130-dma (S&P)", "Ch 9", "Long", Live,
            &["E|\"bought that index when the price crossed above that moving average\" (PDF p.58)",
              "X|\"and sold that index when the price penetrated below that moving average\" (PDF p.58): long or cash",
              "F|\"McDonald used the next day's closing price, after the signal was given, as the buy or sell price\" (PDF p.167). 72 and 132 days are the other lengths printed (p.n)."],
            "S&P incl. dividends 1928-1999.", claim("", "", "12.5% a year vs 10.3% buy and hold", "", "S&P 500 with dividends 1929-1998")),
        d("masmt_merriman_lev", "Merriman 100-dma with 1.5:1 or 2:1 leverage", "Ch 9", "Long", Live,
            &["E|\"signals were initiated when the index prices crossed their respective moving average to the upside (a buy signal) and the downside (a sell signal)\" (PDF p.167-168)",
              "X|\"On all sell signals, the proceeds were invested into a money market account. He did not go short\" (PDF p.168)",
              "F|\"a 50 percent (equivalent to a beta of 1.5) and 100 percent leveraged position (a beta of 2.0)\" (PDF p.168). Margin model R4 #727; the position bought on the signal is held unchanged until the sell (no daily reset, unlike the leveraged funds the book names)."],
            "Printed: Nasdaq 100 1972-2001, $1000 -> $522,782 at 1.5 and $1,270,131 at 2.0.", claim("", "", "26.9% a year at 2:1", "", "Nasdaq 100 1972-2001")),
        d("masmt_vl4_lev", "VL4% weekly with 2:1 leverage", "Ch 10", "Long", Live,
            &["E|Buy signal of the 4% weekly model (card mbsot_zweig4), \"with a beta of 2.0 (leverage of 2:1)\" (PDF p.195)",
              "X|Its sell signal, to cash (printed time invested 65.3%, PDF p.195)",
              "F|The book reads the Value Line Composite; here the signal series, the Value Line Composite (Geometric) Index (PDF p.183), is held as $VLIC 1961-06-30 to Sept 2020, but no run reading it as the signal is coded: signals and fills are on the chosen index. Margin model R4 #727."],
            "Printed on the Value Line: 24,821% total.", claim("", "", "21.7% a year", "65.3% invested", "Value Line, same day's price")),
        StrategyDef { needs_vix: true, ..d("masmt_vix49", "VIX reversal from above 49", "Ch 4 · VIX", "Long", Live,
            &["E|\"wait for a reversal from 49 or above to below 49 before investing\" (PDF p.88-89): VIX close falls from 49 or higher to below 49",
              "X|No exit is printed. [One labelled choice] sell after 35 weeks (175 trading days), the hold of phbt_vix45_weekly (p.hold)."],
            "Book dates: 1987-10-27, 1998-08-31, 1998-10, 1998-09, 2001-09-21, 2002-07, 2002-10. Very few trades: 3 on SPY, too few to judge.", None) },
        d("masmt_hays_low_high", "Midterm low to election-year high", "Ch 8 · Table 8-5", "Long", NotTestable("hindsight statistic: the year's low and the following election year's high are only known afterwards"),
            &["F|DJIA mid-year low to election-year high, 1918-1998 (Table 8-5, p.128)"], "", None),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "masmt_six_pct_weekly" => ("masmt_pct", "Masonson percentage filter", "6% weekly"),
        "masmt_six_pct_daily" => ("masmt_pct", "Masonson percentage filter", "6% daily"),
        "masmt_vl4_20dma" => ("masmt_pct", "Masonson percentage filter", "4% + 20-dma"),
        "masmt_vl4_lev" => ("masmt_pct", "Masonson percentage filter", "VL4% 2:1"),
        "masmt_vix49" => ("masmt_vix", "Masonson VIX", ""),
        "masmt_penn_vl4" => ("masmt_pct", "Masonson percentage filter", "Value Line 4% signal"),
        "masmt_vl4" => ("masmt_pct", "Masonson percentage filter", "VL4% (duplicate)"),
        "masmt_above200" | "masmt_above10w" => ("masmt_breadth", "Masonson breadth extremes", ""),
        "masmt_ma20_sar" | "masmt_ma25w_sar" | "masmt_ma50_200" | "masmt_colby_ma" | "masmt_merriman_100" | "masmt_murphy_50" | "masmt_mcdonald" | "masmt_merriman_lev" => ("masmt_ma", "Masonson moving averages", ""),
        "masmt_pres_best2" | "masmt_pres_worst2" | "masmt_pres_lev2" | "masmt_pres_lbm" | "masmt_pres_optimal" | "masmt_midterm_nov_apr" | "masmt_hays_low_high" => ("masmt_pres", "Presidential cycle (Vakkur / Hays)", ""),
        s if s.starts_with("masmt_") => ("masmt_cal", "Calendar / seasonal (Ch 7)", ""),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let sh = |def| p("short", "Sell signals go short (1) or to cash (0)", def, 0.0, 1.0, 1.0);
    let st = || p("stop", "Loss stop % from entry (p.135; 0 = off, book tests have none)", 0.0, 0.0, 20.0, 1.0);
    Some(match id {
        "masmt_six_pct_weekly" | "masmt_six_pct_daily" => vec![
            p("buy_pct", "Buy: % rise from the low close", 6.0, 1.0, 15.0, 0.5), p("sell_pct", "Sell: % drop from the high close", 6.0, 1.0, 15.0, 0.5), sh(1.0)],
        "masmt_penn_vl4" => vec![p("buy_pct", "Rise from the low close that buys, % (printed 4; Jurik daily test 3.9)", 4.0, 0.5, 10.0, 0.1), p("sell_pct", "Fall from the high close that sells, % (printed 4; Jurik daily test 1.3)", 4.0, 0.5, 10.0, 0.1),
            p("daily", "1 = daily closes (Jurik pdf p.200); 0 = weekly closes", 0.0, 0.0, 1.0, 1.0), sh(1.0)],
        "masmt_vl4_20dma" => vec![p("pct", "Swing filter %", 4.0, 1.0, 10.0, 0.5), p("n", "Moving average days", 20.0, 5.0, 100.0, 1.0), sh(1.0)],
        "masmt_ma20_sar" => vec![p("n", "Moving average days", 20.0, 5.0, 250.0, 1.0), sh(1.0), st()],
        "masmt_ma25w_sar" => vec![p("n", "Moving average weeks", 25.0, 5.0, 60.0, 1.0), sh(1.0), st()],
        "masmt_ma50_200" => vec![p("fast", "Fast MA days", 50.0, 5.0, 100.0, 1.0), p("slow", "Slow MA days", 200.0, 50.0, 300.0, 5.0), sh(0.0), st()],
        "masmt_harding_bsm" => vec![p("entry_ntl", "Enter on the next-to-last (1) instead of the last (0) October day", 0.0, 0.0, 1.0, 1.0),
            p("exit_td", "Exit on this trading day of May", 4.0, 1.0, 10.0, 1.0)],
        "masmt_harding_sts" => vec![p("zero", "1 = zero line: buy while MACD is above 0, sell while below (p.115)", 0.0, 0.0, 1.0, 1.0)],
        "masmt_colby_oct27_sep5" => vec![p("long_day", "Long from this October day", 27.0, 1.0, 31.0, 1.0), p("short_day", "Short from this September day", 5.0, 1.0, 30.0, 1.0)],
        "masmt_ndr_oct1_may3" => vec![p("entry_day", "Enter on this October day", 1.0, 1.0, 31.0, 1.0), p("exit_day", "Exit on this May day", 3.0, 1.0, 31.0, 1.0)],
        "masmt_vakkur_switch" => vec![p("half", "Weight in Feb, Aug, Oct", 0.5, 0.0, 1.0, 0.25)],
        "masmt_vakkur_lev_seasonal" | "masmt_vakkur_lev_all" | "masmt_pres_lev2" | "masmt_pres_lbm" | "masmt_pres_optimal" => vec![p("lev", "Leverage in the leveraged months", 2.0, 1.0, 2.0, 0.5)],
        "masmt_mcdonald" => vec![p("n", "Moving average days", 130.0, 5.0, 250.0, 1.0)],
        "masmt_merriman_lev" => vec![p("lev", "Leverage", 2.0, 1.5, 2.0, 0.5)],
        "masmt_vl4_lev" => vec![p("lev", "Leverage", 2.0, 1.5, 2.0, 0.5)],
        "masmt_vix49" => vec![p("level", "VIX level", 49.0, 30.0, 70.0, 1.0), p("hold", "Days held (not printed)", 175.0, 5.0, 500.0, 5.0)],
        "masmt_sept_avoid" | "masmt_colby_sept_short" | "masmt_vakkur_may_oct" | "masmt_pres_best2" | "masmt_pres_worst2" | "masmt_midterm_nov_apr" => vec![],
        "masmt_above200" => vec![p("hi", "Out: share at or above, then lower", 70.0, 50.0, 95.0, 1.0), p("lo", "Buy: share at or below, then higher", 20.0, 5.0, 50.0, 1.0)],
        "masmt_above10w" => vec![p("hi", "Out: share at or above, then lower", 78.0, 50.0, 95.0, 1.0), p("lo", "Buy: share at or below, then higher", 20.0, 5.0, 50.0, 1.0)],
        _ => return None,
    })
}

// ------------------------------------------------------------------ run

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let mut out = run_trades(id, x, from, to, p)?;
    crate::books::relabel::apply(&mut out, p, params(id), &[("4% swing", "{pct}% swing"), ("the 20-dma", "the {n}-dma"), ("the 25-wma", "the {n}-wma"), ("50-dma crossed over the 200-dma", "{fast}-dma crossed over the {slow}-dma"), ("50-dma fell below the 200-dma", "{fast}-dma fell below the {slow}-dma"), ("May 3", "May {exit_day}")]);
    Some(out)
}

fn run_trades(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let schema = params(id)?;
    let n = x.r.len();
    if n == 0 || from > to || to >= n {
        return Some(vec![]);
    }
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(0.0, |d| d.def));
    let u = |k: &str| g(k).round().max(1.0) as usize;
    let short = g("short") >= 0.5;
    let c = &x.c;
    let all: Vec<usize> = (0..n).collect();
    let (y0, _, _) = ymd(&x.r[0].date);
    let (y1, _, _) = ymd(&x.r[n - 1].date);
    let tr = match id {
        "masmt_six_pct_weekly" | "masmt_six_pct_daily" => {
            let idx = if id.ends_with("weekly") { bars(x, 1) } else { all };
            let ev = swing_events(c, &idx, g("buy_pct"), g("sell_pct"));
            run_events(x, from, to, &to_ev(n, &ev, short, "rise from the low close", "drop from the high close"), 0.0)
        }
        "masmt_penn_vl4" => {
            let Some(vl) = x.series("VALUE_LINE_GEOM") else { return Some(vec![]) };
            let mut idx = if g("daily") >= 0.5 { all } else { bars(x, 1) };
            idx.retain(|&i| vl[i].is_finite());
            let ev = swing_events(vl, &idx, g("buy_pct"), g("sell_pct"));
            run_events(x, from, to, &to_ev(n, &ev, short, "Value Line rose from its low close", "Value Line fell from its high close"), 0.0)
        }
        "masmt_above200" | "masmt_above10w" => {
            let weekly = id == "masmt_above10w";
            let Some(share) = x.series(if weekly { ABOVE50 } else { ABOVE200 }) else { return Some(vec![]) };
            let idx = if weekly { bars(x, 1) } else { all };
            let (hi, lo) = (g("hi"), g("lo"));
            let to = to.min(share.iter().rposition(|v| v.is_finite()).unwrap_or(0)); // the run ends with the share series
            if to <= from { return Some(vec![]); }
            run_ls(x, &idx, from, to, true, |k, i| {
                let turn = breadth_turn(share[idx[k.checked_sub(1)?]], share[i], hi, lo)?;
                Some((turn, if turn > 0 { "share of stocks turned up from the low extreme" } else { "share of stocks turned down from the high extreme" }.into()))
            })
        }
        "masmt_vl4_20dma" => {
            let pct = g("pct");
            let ma = sma(c, u("n"));
            let mut ev = to_ev(n, &swing_events(c, &all, pct, pct), short, "4% swing buy", "4% swing sell");
            for (i, d) in cross_events(&all, c, &ma) {
                ev[i] = Some(if d > 0 { (1, "close above the 20-dma".into()) } else { (if short { -1 } else { 0 }, "close below the 20-dma".into()) });
            }
            run_events(x, from, to, &ev, 0.0)
        }
        "masmt_mcdonald" => {
            // next day's close: each signal is acted on one bar later (PDF p.167)
            let ma = sma(c, u("n"));
            let ev: Vec<(usize, i8)> = cross_events(&all, c, &ma).into_iter().filter(|e| e.0 + 1 < n).map(|(i, d)| (i + 1, d)).collect();
            run_events(x, from, to, &to_ev(n, &ev, false, "close above the MA (prior day)", "close below the MA (prior day)"), 0.0)
        }
        "masmt_merriman_lev" | "masmt_vl4_lev" => {
            let base = if id == "masmt_merriman_lev" {
                crate::books::apta::run("apta_ma100_dji", x, from, to, &Params::new())
            } else {
                crate::books::mbsot::run("mbsot_zweig4", x, from, to, &Params::new())
            };
            let mut tr = base.unwrap_or_default();
            for t in &mut tr { t.legs[0].w = g("lev"); }
            tr
        }
        "masmt_vix49" => {
            let (v, level, hold) = (&x.vix.close, g("level"), u("hold"));
            let mut out: Vec<Trade> = vec![];
            for i in from.max(1)..to {
                if v[i - 1] >= level && v[i] < level && out.last().is_none_or(|t| i >= t.exit_i) {
                    let ex = if i + hold < n { i + hold } else { usize::MAX };
                    out.push(close_at(mk(1.0, x, i, 1.0), x, ex, to, "end of the hold"));
                }
            }
            out
        }
        "masmt_ma20_sar" => {
            let ma = sma(c, u("n"));
            run_events(x, from, to, &to_ev(n, &cross_events(&all, c, &ma), short, "close above the MA", "close below the MA"), g("stop"))
        }
        "masmt_ma25w_sar" => {
            let idx = bars(x, 1);
            let wc: Vec<f64> = idx.iter().map(|&i| c[i]).collect();
            let ma = sma(&wc, u("n"));
            run_events(x, from, to, &to_ev(n, &cross_events(&idx, &wc, &ma), short, "weekly close above the 25-wma", "weekly close below the 25-wma"), g("stop"))
        }
        "masmt_ma50_200" => {
            let (f, s) = (sma(c, u("fast")), sma(c, u("slow")));
            run_events(x, from, to, &to_ev(n, &cross_events(&all, &f, &s), short, "50-dma crossed over the 200-dma", "50-dma fell below the 200-dma"), g("stop"))
        }
        "masmt_sept_avoid" | "masmt_colby_sept_short" => {
            let mut w = vec![];
            for y in y0..=y1 {
                let aug = month_bars(x, y, 8).map(|r| r.end - 1);
                let sep = month_bars(x, y, 9).map(|r| r.end - 1);
                let oct1 = month_bars(x, y, 10).map(|r| r.start);
                let re = if id == "masmt_sept_avoid" { oct1 } else { sep };
                // long from the re-entry to next August's last day
                if let Some(e) = re {
                    w.push((e, month_bars(x, y + 1, 8).map(|r| r.end - 1), 1.0, 1.0));
                }
                if id == "masmt_colby_sept_short" {
                    if let Some(a) = aug {
                        w.push((a, sep, -1.0, 1.0));
                    }
                }
            }
            w.sort_by_key(|t| t.0);
            windows(x, from, to, w, if id == "masmt_sept_avoid" { "last trading day of August" } else { "calendar switch" })
        }
        "masmt_colby_oct27_sep5" => {
            let (ld, sd) = (u("long_day") as u32, u("short_day") as u32);
            let mut w = vec![];
            for y in y0..=y1 {
                if let Some(e) = on_or_after(x, y, 10, ld).filter(|&e| ym(x, e) == (y, 10)) {
                    w.push((e, on_or_after(x, y + 1, 9, sd).filter(|&k| ym(x, k) == (y + 1, 9)), 1.0, 1.0));
                }
                if let Some(e) = on_or_after(x, y, 9, sd).filter(|&e| ym(x, e) == (y, 9)) {
                    w.push((e, on_or_after(x, y, 10, ld).filter(|&k| ym(x, k) == (y, 10)), -1.0, 1.0));
                }
            }
            w.sort_by_key(|t| t.0);
            windows(x, from, to, w, "calendar switch")
        }
        "masmt_ndr_oct1_may3" => {
            let (ed, xd) = (u("entry_day") as u32, u("exit_day") as u32);
            let w = (y0..=y1)
                .filter_map(|y| on_or_after(x, y, 10, ed).filter(|&e| ym(x, e) == (y, 10)).map(|e| (e, on_or_after(x, y + 1, 5, xd).filter(|&k| ym(x, k) == (y + 1, 5)), 1.0, 1.0)))
                .collect();
            windows(x, from, to, w, "May 3")
        }
        "masmt_harding_sts" => harding_sts(x, from, to, g("zero") >= 0.5),
        "masmt_harding_bsm" => {
            let (ntl, td) = (g("entry_ntl") >= 0.5, u("exit_td"));
            let w = (y0..=y1)
                .filter_map(|y| {
                    let oct = month_bars(x, y, 10)?;
                    let e = if ntl { oct.end - 2 } else { oct.end - 1 };
                    let ex = month_bars(x, y + 1, 5).and_then(|r| (r.start + td - 1 < r.end).then_some(r.start + td - 1));
                    Some((e, ex, 1.0, 1.0))
                })
                .collect();
            windows(x, from, to, w, "fourth trading day of May")
        }
        "masmt_vakkur_may_oct" => monthly(x, from, to, |_, m| if (5..=10).contains(&m) { 1.0 } else { 0.0 }, "October month end"),
        "masmt_vakkur_switch" => {
            let h = g("half");
            monthly(x, from, to, |_, m| match m { 11 | 12 | 1 | 3 | 4 | 7 => 1.0, 2 | 8 | 10 => h, _ => 0.0 }, "month end")
        }
        "masmt_vakkur_lev_seasonal" => {
            let l = g("lev");
            monthly(x, from, to, |_, m| match m { 11 | 12 | 1 | 3 | 4 | 7 => l, 2 | 8 | 10 => 1.0, _ => 0.0 }, "month end")
        }
        "masmt_vakkur_lev_all" => {
            let l = g("lev");
            monthly(x, from, to, |_, _| l, "month end")
        }
        "masmt_pres_best2" => monthly(x, from, to, |y, _| if matches!(cyc(y), 3 | 0) { 1.0 } else { 0.0 }, "end of the election year"),
        "masmt_pres_worst2" => monthly(x, from, to, |y, _| if matches!(cyc(y), 1 | 2) { 1.0 } else { 0.0 }, "end of the midterm year"),
        "masmt_pres_lev2" => {
            let l = g("lev");
            monthly(x, from, to, |y, _| match cyc(y) { 3 => l, 0 => 1.0, _ => 0.0 }, "month end")
        }
        "masmt_pres_lbm" => {
            let l = g("lev");
            monthly(x, from, to, |y, m| {
                let best = !(5..=10).contains(&m);
                match (matches!(cyc(y), 3 | 0), best) { (true, true) => l, (true, false) => 1.0, (false, true) => 1.0, (false, false) => 0.0 }
            }, "month end")
        }
        "masmt_pres_optimal" => {
            let l = g("lev");
            monthly(x, from, to, |y, m| {
                let good = matches!(cyc(y), 3 | 0);
                if m == 5 || m == 9 || (!good && (m == 6 || m == 8)) {
                    0.0
                } else if good && matches!(m, 1..=4 | 7 | 11 | 12) {
                    l
                } else {
                    1.0
                }
            }, "month end")
        }
        "masmt_midterm_nov_apr" => {
            let w = (y0..=y1)
                .filter(|&y| cyc(y) == 2)
                .filter_map(|y| Some((month_bars(x, y, 10)?.end - 1, month_bars(x, y + 1, 4).map(|r| r.end - 1), 1.0, 1.0)))
                .collect();
            windows(x, from, to, w, "April month end")
        }
        _ => return None,
    };
    Some(tr)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Lane I2 (R4 #376): hand-run dump of masmt_vakkur_may_oct on the Indian index files for the pandas reference
    /// (I2_CSV=<idx_data.csv> I2_OUT=<file.csv> cargo test --release i2_masmt_dump -- --ignored).
    #[test]
    #[ignore]
    fn i2_masmt_dump() {
        use std::io::Write;
        let (csv, out) = (std::env::var("I2_CSV").unwrap(), std::env::var("I2_OUT").unwrap());
        let data = crate::load_csv(&csv).unwrap();
        let mut f = std::io::BufWriter::new(std::fs::File::create(out).unwrap());
        writeln!(f, "id,ticker,dir,entry_date,entry_px,exit_date,exit_px").unwrap();
        for t in ["NIFTY 50", "NIFTYBANK", "NIFTYMIDCAP100"] {
            let Some(rows) = data.get(t) else { continue };
            let x = Ctx::new(rows, &[], &[]);
            for id in ["masmt_vakkur_may_oct"] {
                for z in run(id, &x, 0, rows.len() - 1, &Params::new()).unwrap() {
                    writeln!(f, "{id},{t},{},{},{},{},{}", z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px).unwrap();
                }
            }
        }
    }

    #[test]
    fn six_percent_swing_by_hand() {
        // start 100: 106 >= 100*1.06 -> buy; peak 120; 112.8 = 120*0.94 -> sell; low 110; 117 >= 110*1.06 -> buy
        let c = [100.0, 103.0, 106.0, 120.0, 113.0, 112.8, 110.0, 116.0, 117.0];
        let idx: Vec<usize> = (0..c.len()).collect();
        assert_eq!(swing_events(&c, &idx, 6.0, 6.0), vec![(2, 1), (5, -1), (8, 1)]);
        // a first move down fires a sell first
        assert_eq!(swing_events(&[100.0, 94.0], &[0, 1], 6.0, 6.0), vec![(1, -1)]);
    }

    #[test]
    fn crossings_need_a_prior_bar_on_the_other_side() {
        let idx = [0, 1, 2, 3];
        assert_eq!(cross_events(&idx, &[1.0, 2.0, 2.0, 0.5], &[1.5, 1.5, 1.5, 1.5]), vec![(1, 1), (3, -1)]);
    }
}

// Instrument admission: Leslie Masonson 2026-10-25 block, moved from instrument_policy.rs on 31 Oct 2026 (lane ST).
// Admission only for the module REVIEWED lists (authors/masonson/admission/SOURCE-CONTRACT.md); kept in one block to merge.
// Runs on actual indices, ETFs and stocks, US and India (index_etf_or_stock, nifty50 basket, declared application).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book=="masmt" && crate::books::masmt::reviewed(def.id),
    label: "Masonson reports these timing rules on the S&P 500, DJIA, Nasdaq and Value Line indices; runs on other indices, ETFs and single stocks (US and India; the US presidential and calendar months kept as printed) are a declared application, one unit per trade, fills at the signal-day close.",
    basis: "Leslie N. Masonson, All About Market Timing (McGraw-Hill 2004)",
};

#[cfg(test)]
mod margin_tests {
    #[test]
    fn breadth_turns_need_an_extreme_first() {
        let t = |a, b| super::breadth_turn(a, b, 70., 20.);
        assert_eq!((t(18., 25.), t(72., 65.), t(30., 40.), t(75., 80.), t(f64::NAN, 25.)), (Some(1), Some(0), None, None, None));
    }
    use super::*;
    #[test]
    fn leverage_pays_on_the_borrowed_part_and_cash_earns() {
        let t = |a: usize, b: usize, w: f64, c: &[f64]| Trade { dir: 1.0, legs: vec![Leg { i: a, px: c[a], w }], exit_i: b, exit_px: c[b], reason: String::new(), entry_kind: "close", signal_i: b, open: false, exits: vec![] };
        let c = [100.0, 100.0, 110.0, 99.0, 99.0];
        let (days, b, l) = ([36.0; 5], [0.1; 5], [0.05; 5]);
        let (eq, alloc, ruin) = margin_equity(&c, &days, &b, &l, &[t(1, 2, 2.0, &c), t(2, 3, 1.0, &c)], 0, 4, 0.0);
        let near = |x: f64, y: f64| assert!((x - y).abs() < 1e-12, "{x} {y}");
        near(eq[1], 1.005); // one flat bar at the T-bill rate
        near(eq[2], 1.005 * (1.0 + 0.2 - 0.01)); // 2x the move, one bar of 10% on the borrowed half
        near(eq[3], eq[2] * 0.9); near(eq[4], eq[3] * 1.005);
        near(alloc[0], 2.01); assert!(ruin.is_none());
        near(margin_equity(&c, &days, &b, &l, &[t(1, 2, 2.0, &c)], 0, 2, 0.001).0[2], 1.005 * (1.0 + 0.2 - 0.01 - 0.004));
        assert_eq!(lagged(&[5.0, f64::NAN, 4.0]).iter().map(|v| if v.is_nan() { -1.0 } else { *v }).collect::<Vec<_>>(), vec![-1.0, 0.05, 0.05]);
    }
}
