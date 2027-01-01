//! Options phase 2: real end-of-day prices of the exact option contracts a rule picks, read one day at a time, and a
//! small account that values every open option position at the held contract's own price each day.
//!
//! Data (built offline by library/options/build_{india,us}.py, staging only): `<dir>/<TICKER>.opt.csv` sorted by
//! Date, Expiry, Type, Strike, and `<dir>/<TICKER>.optidx.csv` (Date,offset,bytes). Monthly expiries only.
//!   India (NSE F&O bhavcopy): Date,Expiry,Type,Strike,Open,High,Low,Close,Settle,Contracts,OI
//!   US (SPY/QQQ/IWM 16:00 ET snapshot): Date,Expiry,Type,Strike,Bid,Ask,Last,Volume,OI
//! Price rules (user rules, 2026-10-24):
//!   * a FILL needs a row that traded: India Contracts > 0 (price = that day's Close, or Open for next-open rules);
//!     US volume > 0 and a two-sided quote 0 < bid <= ask (price = mid (bid+ask)/2, labelled; no bid/ask edge added).
//!     An untraded row never fills: India's printed Close of an untraded row is not a price and is never read.
//!   * a MARK (daily valuation of an open position) uses the fill price when the contract traded, else India's exchange
//!     settlement price / the US two-sided mid (both labelled), else the last mark (carried, counted).
//!   * the last trading day of a contract with no traded price: final settlement at intrinsic value against the
//!     underlying's official close (NSE index options are cash-settled on the index close; SPY options are
//!     physically settled at the close, same value). No model price is ever used.
//! Memory: only the day index is held; `Window` keeps the last few dozen parsed days of one run.
use crate::connors::{Ctx, Leg, Trade};
use std::collections::{BTreeMap, VecDeque};
use std::io::{Read, Seek, SeekFrom};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Q {
    pub expiry: u32,
    pub put: bool,
    pub strike: f64,
    pub us: bool,
    pub open: f64,
    pub high: f64,
    pub close: f64,
    pub settle: f64,
    pub bid: f64,
    pub ask: f64,
    pub volume: f64,
    /// Open interest (US file only; NaN for India). A day's figure is used from the next day (R4 #1192 (2)).
    pub oi: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mark { Traded, Settlement, Quote }

impl Q {
    pub fn traded(&self) -> bool { self.volume > 0.0 }
    fn mid(&self) -> Option<f64> { (self.bid > 0.0 && self.ask >= self.bid).then(|| (self.bid + self.ask) / 2.0) }
    /// Fill at the day's close (US: the 16:00 mid).
    pub fn fill_close(&self) -> Option<f64> {
        if !self.traded() { return None; }
        if self.us { self.mid() } else { (self.close > 0.0).then_some(self.close) }
    }
    /// Fill at the day's open (India only; the US file has no option open).
    pub fn fill_open(&self) -> Option<f64> { (!self.us && self.traded() && self.open > 0.0).then_some(self.open) }
    /// The day's traded high (India only).
    pub fn day_high(&self) -> Option<f64> { (!self.us && self.traded() && self.high > 0.0).then_some(self.high) }
    pub fn mark(&self) -> Option<(f64, Mark)> {
        if let Some(p) = self.fill_close() { return Some((p, Mark::Traded)); }
        if self.us { self.mid().map(|p| (p, Mark::Quote)) } else { (self.settle > 0.0).then_some((self.settle, Mark::Settlement)) }
    }
}

/// `parsed`: PERF-1 (10 Dec 2026) the sorted chain of each day already read (intraday::DayCache: kept only while the file is
/// unchanged since load; a changed file is refused; a failed read is not kept; VAULT_DAY_CACHE=0 keeps nothing).
pub struct Chain { idx: BTreeMap<String, (u64, usize)>, path: std::path::PathBuf, us: bool, parsed: crate::intraday::DayCache<[Q]> }

impl Chain {
    /// None when the ticker has no option files (every option rule then reports a data gap).
    pub fn load(dir: &str, ticker: &str) -> Option<Chain> {
        let t = ticker.replace(' ', "_");
        let path = std::path::PathBuf::from(format!("{dir}/{t}.opt.csv"));
        let mut head = String::new();
        std::io::BufRead::read_line(&mut std::io::BufReader::new(std::fs::File::open(&path).ok()?), &mut head).ok()?;
        let us = head.contains(",Bid,");
        let text = std::fs::read_to_string(format!("{dir}/{t}.optidx.csv")).ok()?;
        let idx: BTreeMap<String, (u64, usize)> = text.lines().skip(1).filter_map(|l| {
            let mut f = l.split(',');
            Some((f.next()?.to_string(), (f.next()?.parse().ok()?, f.next()?.parse().ok()?)))
        }).collect();
        (!idx.is_empty()).then_some(Chain { parsed: crate::intraday::DayCache::new(&path), idx, path, us })
    }
    pub fn first(&self) -> &str { self.idx.keys().next().map_or("", |s| s.as_str()) }
    pub fn last(&self) -> &str { self.idx.keys().next_back().map_or("", |s| s.as_str()) }
    /// The day's chain sorted by (expiry, put/call, strike); empty when the day has no rows.
    pub fn day(&self, date: &str) -> Vec<Q> {
        let Some(&(off, n)) = self.idx.get(date) else { return vec![] };
        // PERF-1: None = refused (file changed since load) or the read failed: the empty chain, as for a failed read before
        self.parsed.get(&self.path, date, || Some(Some(std::sync::Arc::from(self.read_day(date, off, n)?)))).flatten().map_or_else(Vec::new, |v| v.to_vec())
    }
    /// The parse of `day` (unchanged); None = the block could not be read.
    fn read_day(&self, date: &str, off: u64, n: usize) -> Option<Vec<Q>> {
        let mut buf = vec![0u8; n];
        let ok = std::fs::File::open(&self.path).and_then(|mut f| { f.seek(SeekFrom::Start(off))?; f.read_exact(&mut buf) });
        if ok.is_err() { return None; }
        let us = self.us;
        let mut v: Vec<Q> = std::str::from_utf8(&buf).unwrap_or("").lines().filter_map(|l| {
            let f: Vec<&str> = l.split(',').collect();
            if f.first() != Some(&date) { return None; }
            let n = |k: usize| f.get(k).and_then(|s| s.parse::<f64>().ok()).unwrap_or(f64::NAN);
            let (expiry, put, strike) = (f.get(1)?.parse().ok()?, *f.get(2)? == "P", n(3));
            Some(if us {
                Q { expiry, put, strike, us, open: f64::NAN, high: f64::NAN, close: f64::NAN, settle: f64::NAN, bid: n(4), ask: n(5), volume: n(7), oi: n(8) }
            } else {
                Q { expiry, put, strike, us, open: n(4), high: n(5), close: n(7), settle: n(8), bid: f64::NAN, ask: f64::NAN, volume: n(9), oi: f64::NAN }
            })
        }).collect();
        v.sort_by(|a, b| (a.expiry, a.put).cmp(&(b.expiry, b.put)).then(a.strike.total_cmp(&b.strike)));
        Some(v)
    }
}

/// The parsed chains of the last `keep` bars of one run (each day is read once).
pub struct Window<'a> { chain: &'a Chain, x: &'a Ctx<'a>, keep: usize, days: VecDeque<(usize, Vec<Q>)> }

impl<'a> Window<'a> {
    pub fn new(chain: &'a Chain, x: &'a Ctx<'a>, keep: usize) -> Self { Window { chain, x, keep, days: VecDeque::new() } }
    /// Chain of bar i (bars must be requested in increasing order; older bars inside `keep` stay readable).
    pub fn at(&mut self, i: usize) -> &[Q] {
        if !self.days.iter().any(|d| d.0 == i) {
            self.days.push_back((i, self.chain.day(&self.x.r[i].date)));
            while self.days.len() > self.keep { self.days.pop_front(); }
        }
        &self.days.iter().find(|d| d.0 == i).unwrap().1
    }
    /// The quote of one contract on bar i (None: not listed that day / outside the window).
    pub fn quote(&mut self, i: usize, c: Contract) -> Option<Q> { find(self.at(i), c).copied() }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contract { pub expiry: u32, pub put: bool, pub strike: f64 }

pub fn find(day: &[Q], c: Contract) -> Option<&Q> {
    day.binary_search_by(|q| (q.expiry, q.put).cmp(&(c.expiry, c.put)).then(q.strike.total_cmp(&c.strike))).ok().map(|k| &day[k])
}
/// Listed monthly expiries of the day, ascending.
pub fn expiries(day: &[Q]) -> Vec<u32> {
    let mut v: Vec<u32> = day.iter().map(|q| q.expiry).collect();
    v.dedup();
    v
}
/// Listed strikes of one expiry and type, ascending.
pub fn strikes(day: &[Q], expiry: u32, put: bool) -> Vec<f64> {
    day.iter().filter(|q| q.expiry == expiry && q.put == put).map(|q| q.strike).collect()
}
/// Listed strike nearest `px` (a tie goes to the lower strike).
pub fn nearest(strikes: &[f64], px: f64) -> Option<f64> {
    strikes.iter().copied().fold(None, |best: Option<f64>, k| match best {
        Some(b) if (b - px).abs() <= (k - px).abs() => Some(b),
        _ => Some(k),
    })
}

pub fn ymd(date: &str) -> u32 { date.replace('-', "").parse().unwrap_or(0) }
/// Calendar day number of a YYYYMMDD value.
pub fn day_no(v: u32) -> i64 {
    let v = v as i64;
    let (y, m, d) = (v / 10000, v / 100 % 100, v % 100);
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy
}
/// Monday (day number) of the Mon..Sun calendar week holding a YYYYMMDD date.
pub fn week_of(v: u32) -> i64 { let n = day_no(v); n - (n + 2).rem_euclid(7) }
/// Bar index of the contract's last trading day: the last underlying bar dated on or before the expiry date, known
/// only when a later bar exists or that bar is the expiry date itself.
pub fn last_day(x: &Ctx, expiry: u32) -> Option<usize> {
    let k = x.r.partition_point(|r| ymd(&r.date) <= expiry);
    (k > 0 && (k < x.r.len() || ymd(&x.r[k - 1].date) == expiry)).then(|| k - 1)
}
/// YYYYMMDD of the contract's last trading day (the expiry date itself when the data end earlier).
pub fn ltd(x: &Ctx, expiry: u32) -> u32 { last_day(x, expiry).map_or(expiry, |k| ymd(&x.r[k].date)) }
pub fn intrinsic(c: Contract, s: f64) -> f64 { if c.put { (c.strike - s).max(0.0) } else { (s - c.strike).max(0.0) } }

pub enum Exit { Close, Open }

/// Follow one option leg entered on bar i at `px0` (q = -1 sold, +1 bought) until `rule(k)` asks to leave on a later
/// bar k (Close = that day's close, Open = its open; an untraded exit day leaves at the next traded close, counted as
/// delayed), its last trading day (final settlement at intrinsic value on the underlying close), or bar `to` (open,
/// marked). Returns (exit bar, P&L points per bar i..=exit, how it ended, open, marks).
pub fn follow(w: &mut Window, x: &Ctx, c: Contract, q: f64, i: usize, px0: f64, to: usize, rule: &mut dyn FnMut(usize) -> Option<(Exit, String)>) -> (usize, Vec<f64>, String, bool, Marks) {
    let (mut pnl, mut marks, mut last) = (vec![0.0], Marks::default(), px0);
    let end = last_day(x, c.expiry);
    let mut pending: Option<String> = None;
    for k in i + 1..=to {
        let qt = w.quote(k, c);
        let m = qt.and_then(|q| q.mark());
        marks.add(m.map(|m| m.1));
        if let Some((p, _)) = m { last = p; }
        let close = qt.and_then(|q| q.fill_close());
        let mut done: Option<(f64, String)> = None;
        if let Some(why) = pending.take() {
            match close { Some(p) => done = Some((p, format!("{why} (filled on the next traded close)"))), None => pending = Some(why) }
        } else if let Some((how, why)) = rule(k) {
            match how {
                Exit::Close => match close { Some(p) => done = Some((p, why)), None => pending = Some(why) },
                Exit::Open => match (qt.and_then(|q| q.fill_open()), close) {
                    (Some(p), _) => done = Some((p, why)),
                    (None, Some(p)) => done = Some((p, format!("{why} (no traded open: filled on the close)"))),
                    _ => pending = Some(why),
                },
            }
        }
        if done.is_none() && end == Some(k) {
            let v = intrinsic(c, x.c[k]);
            done = Some((v, format!("final settlement {v:.2} on the last trading day{}", pending.take().map_or(String::new(), |w| format!(" ({w}: no traded price before it)")))));
        }
        if let Some((p, why)) = done {
            pnl.push(q * (p - px0));
            return (k, pnl, why, false, marks);
        }
        pnl.push(q * (last - px0));
        if k == to { return (k, pnl, "open".into(), true, marks); }
    }
    (i, pnl, "open".into(), true, marks)
}

/// One option position (any legs), valued in underlying price points per one unit of the underlying.
pub struct Pos {
    /// +1 when the position gains as the underlying rises (short puts, covered calls), -1 otherwise (display side).
    pub dir: f64,
    /// underlying close at entry: the position's notional (one option per unit of the underlying)
    pub s0: f64,
    pub entry_i: usize,
    pub exit_i: usize,
    /// cumulative P&L in points for bars entry_i..=exit_i (last = final; finite)
    pub pnl: Vec<f64>,
    /// prices traded, in the points of `pnl`: [at entry, after it (the exit, rolls, hedges)], all legs added up. Costs are charged on
    /// these: an option pays on its own price, not on the underlying's level (user, 28 Dec 2026). Two-leg spreads: [s0, s0].
    pub traded: [f64; 2],
    pub reason: String,
    pub open: bool,
}

/// `Pos::traded` of legs followed with `follow` (q = +-1): (price at entry, q, P&L points of the leg alone).
pub fn traded(legs: &[(f64, f64, &[f64])]) -> [f64; 2] {
    legs.iter().fold([0.0; 2], |[a, b], (px0, q, pnl)| [a + px0, b + (px0 + q * pnl.last().copied().unwrap_or(0.0)).max(0.0)])
}

/// Mark counter for a position's reason text.
#[derive(Default)]
pub struct Marks { pub traded: usize, pub settle: usize, pub quote: usize, pub carried: usize }
impl Marks {
    pub fn add(&mut self, m: Option<Mark>) {
        match m { Some(Mark::Traded) => self.traded += 1, Some(Mark::Settlement) => self.settle += 1, Some(Mark::Quote) => self.quote += 1, None => self.carried += 1 }
    }
    pub fn text(&self) -> String {
        format!("marks: {} traded, {} settlement, {} quote-only, {} carried", self.traded, self.settle, self.quote, self.carried)
    }
}

#[derive(Clone, Debug)]
/// Also the rotation account (books::rotation), which names its own model and basis.
pub struct Account { pub trades: Vec<Trade>, pub alloc: Vec<f64>, pub equity: Vec<f64>, pub gross: Vec<f64>, pub ruin: Option<usize>, pub model: &'static str, pub basis: &'static str, pub leverage: Option<Leverage>,
    /// per trade: (price traded at entry + after it) / notional; empty = the full notional both times (2.0)
    pub turnover: Vec<f64> }
impl Account {
    /// What a cost rate per side of the notional is multiplied with for trade `i` (1 = both sides on the full notional).
    pub fn cost_scale(&self, i: usize) -> f64 { self.turnover.get(i).map_or(1.0, |t| t / 2.0) }
}
/// R4 #992: borrowed size of a units run (books::units): most units held at once, mean and highest position value / account value at a close, and the account value (start = 1) on the highest day.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Leverage { pub units: usize, pub mean: f64, pub max: f64, pub at_max: f64 }

pub const BASIS: &str = "Options phase 2 account. Real end-of-day prices of the exact option contracts the rule picks (NSE F&O bhavcopy for India; SPY/QQQ/IWM 16:00 ET option snapshot for the US). A fill needs a contract that traded that day: India at its close (or open), US at the 16:00 mid (bid+ask)/2 with volume > 0 (labelled; no bid/ask edge added). Open positions are valued every day at the held contract's own price: traded close, else the exchange settlement price (India) or the two-sided mid (US), else the last value; counts are in each trade's reason. A contract held to its last trading day settles at intrinsic value on the underlying's official close. Each position is one option per unit of the underlying, sized at the account equity on its entry close; overlapping positions are carried together and the equity curve, drawdown and risk statistics use these daily option values. Trade return = option points / underlying close at entry. Costs: the books give none; the vault fee and slippage settings (0 by default) are charged on the prices traded: each option at its own entry and exit price (nothing at the end when it expires worthless), and a share or futures leg at its price. No option price is modelled, filled in or repaired; book performance is not reproduced (different market and period).";

/// Option positions of an option rule (None = not an options phase 2 rule; Err = data gap for this instrument).
pub fn positions(id: &str, x: &Ctx, from: usize, to: usize, p: &crate::connors::Params) -> Option<Result<Vec<Pos>, String>> {
    use crate::books::*;
    oiss::option_positions(id, x, from, to, p)
        .or_else(|| otvt::option_positions(id, x, from, to, p))
        .or_else(|| ccl08::option_positions(id, x, from, to, p))
        .or_else(|| mahrs::option_positions(id, x, from, to, p))
        .or_else(|| gmsmc::option_positions(id, x, from, to, p))
        .or_else(|| spmt::option_positions(id, x, from, to, p))
        .or_else(|| rhoads::option_positions(id, x, from, to, p))
        .or_else(|| mtpos::option_positions(id, x, from, to, p)) // lane K2 (R4 #1293)
        .or_else(|| wolfhf::option_positions(id, x, from, to, p)) // lane K2 (R4 #1292)
        .or_else(|| fontanills_tocw::option_positions(id, x, from, to, p)) // lane K1 (R4 #1208)
        .or_else(|| kltmv::option_positions(id, x, from, to, p)) // lane K4 (R4 #1198)
        .or_else(|| lrd::option_positions(id, x, from, to, p)) // lane K2 (R4 #1235)
        .or_else(|| skmi::option_positions(id, x, from, to, p)) // lane K2 (R4 #1235)
        .or_else(|| lovfx::option_positions(id, x, from, to, p)) // lane K2 (R4 #1252)
        .or_else(|| optecp::option_positions(id, x, from, to, p)) // lane K2 (23 Dec 2026)
        .or_else(|| rubpi::option_positions(id, x, from, to, p)) // lane K6 (R4 #1071)
        .or_else(|| leglien::option_positions(id, x, from, to, p))
        .or_else(|| elcim_opt::option_positions(id, x, from, to, p)) // lane K6 (R4 #1180, #1214)
        .or_else(|| elsss_cards::option_positions(id, x, from, to, p)) // lane K6 (R4 #1188)
        .or_else(|| mcmil::option_positions(id, x, from, to, p)) // lane K5 (R4 #1202)
        .or_else(|| javivol::option_positions(id, x, from, to, p)) // lane K2 (23 Dec 2026)
        .or_else(|| sdwcs::option_positions(id, x, from, to, p)) // lane K1 (22 Dec 2026)
        .or_else(|| tywew::option_positions(id, x, from, to, p)) // lane K6 (R4 #1053)
        .or_else(|| opedge::option_positions(id, x, from, to, p)) // lane K4 (21 Dec 2026)
        .or_else(|| fotol::option_positions(id, x, from, to, p))
        .or_else(|| rvsw::option_positions(id, x, from, to, p)) // lane K6 (R4 #1055)
        .or_else(|| fontanills::option_positions(id, x, from, to, p)) // lane K4 (R4 #1056)
        .or_else(|| bobb::option_positions(id, x, from, to, p)) // lane K4 (R4 #1056)
        .or_else(|| hfm::option_positions(id, x, from, to, p))
        .or_else(|| elm98::option_positions(id, x, from, to, p))
        .or_else(|| as51ts::option_positions(id, x, from, to, p)) // lanes F2 / F4: NIFTY / BANKNIFTY weekly 1-minute prices (src/optw1.rs)
}
/// First and last dates of the option prices a rule reads: Singhal's rules (lane F2) the weekly 1-minute store, the others the
/// underlying's monthly end-of-day chain.
pub fn coverage(id: &str, x: &Ctx) -> Option<(String, String)> {
    if crate::books::as51ts::OPT_IDS.contains(&id) {
        let s = crate::books::as51ts::rule_store(id, x.r.first()?.ticker.as_str())?;
        return Some((s.first().to_string(), s.last().to_string()));
    }
    x.options.map(|c| (c.first().to_string(), c.last().to_string()))
}
pub fn is_option_rule(id: &str) -> bool { RULES.contains(&id) }
/// Every rule that runs on real option prices (instrument_policy admits each on its own instruments).
pub const RULES: &[&str] = &["oiss_short_put", "oiss_short_call", "oiss_plus_three_put", "oiss_plus_three_call", "otvt_cvr1_sell_puts",
    "ccl08_weekly_rsi_options", "mahrs_covered_calls", "spmt_eom_puts", "rhoads_putwrite", "mtpos_collar", "mtpos_covered_straddle", "mtpos_covered_spread", "wolfhf_covered_call", "wolfhf_put_then_call", "fontanills_jobs_straddle", "gmsmc_put_call", "sdwcs_put_spread", "sdwcs_call_spread", "tywew_naked_put", "tywew_credit_spread", "rvsw_long_tail_put",
    "ccl08_quick_scalp", "ccl08_adx_quiet", "fotol_adjusted_cc", "fotol_bb_breakout", "fotol_covered_call", "fotol_monthend_call", "fotol_pullback_calls", "fotol_calendar_spread", // + lane K29
    "hfm_und", "hfm_und_long", "hfm_und_short", // + lane K34 (decision 186)
    "otvt_diz_short_strangle", // + lane K54 (decision #229 (4))
    "as51_opt_multi_sell", "as51_opt_oi_buy", "as51_opt_theta", "as51_opt_btst", "as51_opt_3pm", // + lane F2 (R4 #293), weekly 1-minute
    "as51_opt_straddle", // + lane F2 (R4 #294 (4))
    "otvt_sector_options_overpriced", // + lane I1 (R4 #303 (3)): NIFTY BANK, real BANKNIFTY options
    "as51_opt_st_sell", "as51_opt_vwap", "as51_opt_mom_buy", "as51_opt_expiry",
    "fgsmc_short_option", "fgsmc_covered_put", "fgsmc_iv_hv", "kltmv_vol_premium", "kltmv_report_straddle", "kltmv_ratio_write", "kltmv_ratio_spread", "kltmv_backspread", // lane K4 (R4 #1192)
    "as51_opt_comb_sl", "as51_opt_mom_sell", // R4 #1228
    "fgtofd_butterfly", "bobb_m1_straddle", // lane K4 (R4 #1056)
    "elm98_full", "elm98_six", "elm98_four", "elm98_two", "optecp_protective_put", "leglien_itm_covered_call", "elcim_naked_write", "elcim_reversal_put", "elsss_put_write", "javivol_skew_trade", "mcmil_skew", "mcmil_strangle",
    "rubpi_box_spread", "rubpi_smile_spread", "rubpi_price_bounds",
    "ats_large_range_day_combo", "skmi_bull_call_spread", "lovfx_strangle_swap"]; // + lane K1 (R4 #397 tier 5) // + lane F4 (R4 #300 (6)), BANKNIFTY weekly 1-minute

/// Overlapping positions on one account. Each position is sized at the account equity on its entry close (one option
/// per unit of the underlying, notional = that equity); its value moves with its own daily P&L / s0. Costs: `cost`
/// on every price traded (`Pos::traded`; the vault's user cost setting; 0 by default, books give none). If equity
/// reaches 0 the account is wiped out: later positions are dropped and open ones end that day.
pub fn account(pos: Vec<Pos>, from: usize, to: usize, cost: f64) -> Account { account_frac(pos, from, to, cost, 1.0) }
/// As `account`, each position sized at `frac` of the equity (several pairs held side by side).
pub fn account_frac(mut pos: Vec<Pos>, from: usize, to: usize, cost: f64, frac: f64) -> Account {
    pos.retain(|p| p.entry_i >= from && p.exit_i <= to && p.exit_i >= p.entry_i && p.pnl.len() == p.exit_i - p.entry_i + 1 && p.pnl.iter().all(|v| v.is_finite()) && p.s0 > 0.0 && p.traded.iter().all(|v| v.is_finite() && *v >= 0.0));
    pos.sort_by_key(|p| (p.entry_i, p.exit_i));
    let run = |cost: f64, pos: &[Pos]| {
        let c = |p: &Pos, side: usize| cost * (p.traded[side] / p.s0);
        let both = |p: &Pos| (p.traded[0] + p.traded[1]) / p.s0 * cost;
        let n = to - from + 1;
        let (mut eq, mut alloc) = (vec![0.0; n], vec![0.0; pos.len()]);
        let mut cash = 1.0;
        let mut ruin = None;
        for k in from..=to {
            // value of positions opened earlier, then realize exits, then size today's entries
            let open_val = |alloc: &[f64]| pos.iter().enumerate()
                .filter(|(j, p)| p.entry_i < k && k <= p.exit_i && alloc[*j] > 0.0)
                .map(|(j, p)| alloc[j] * (p.pnl[k - p.entry_i] / p.s0 - c(p, 0) - if k == p.exit_i { c(p, 1) } else { 0.0 }))
                .sum::<f64>();
            let e = cash + open_val(&alloc);
            for (j, p) in pos.iter().enumerate() {
                if p.entry_i < k && p.exit_i == k && alloc[j] > 0.0 { cash += alloc[j] * (p.pnl[k - p.entry_i] / p.s0 - both(p)); }
            }
            let mut e2 = e;
            for (j, p) in pos.iter().enumerate() {
                if p.entry_i == k && e > 0.0 {
                    alloc[j] = e * frac;
                    let v = alloc[j] * (p.pnl.last().copied().unwrap_or(0.0) / p.s0 - both(p));
                    if p.exit_i == k { cash += v; e2 += v; } else { e2 += alloc[j] * (p.pnl[0] / p.s0 - c(p, 0)); }
                }
            }
            eq[k - from] = e2;
            if e2 <= 0.0 { ruin = Some(k); eq[k - from..].fill(0.0); break; }
        }
        (eq, alloc, ruin)
    };
    let (equity, alloc, ruin) = run(cost, &pos);
    let (gross, _, _) = run(0.0, &pos);
    let mut trades = Vec::new();
    let (mut allocs, mut turnover) = (Vec::new(), Vec::new());
    for (j, p) in pos.iter().enumerate() {
        if alloc[j] <= 0.0 { continue; }
        let (exit_i, last, open) = match ruin {
            Some(k) if p.exit_i > k => (k, p.pnl[k - p.entry_i], false),
            _ => (p.exit_i, *p.pnl.last().unwrap(), p.open),
        };
        let ret = last / p.s0;
        trades.push(Trade {
            dir: p.dir, legs: vec![Leg { i: p.entry_i, px: p.s0, w: 1.0 }], exit_i, exit_px: p.s0 * (1.0 + p.dir * ret),
            reason: p.reason.clone(), entry_kind: "close", signal_i: exit_i, open, exits: Vec::new(),
        });
        allocs.push(alloc[j]);
        turnover.push((p.traded[0] + p.traded[1]) / p.s0);
    }
    Account { trades, alloc: allocs, equity, gross, ruin, model: "options_phase2_held_contract_marks_v1", basis: BASIS, leverage: None, turnover }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pos(e: usize, x: usize, pnl: &[f64]) -> Pos {
        Pos { dir: 1.0, s0: 100.0, entry_i: e, exit_i: x, pnl: pnl.to_vec(), traded: [100.0, 100.0], reason: String::new(), open: false }
    }

    #[test]
    fn a_fraction_scales_profit_and_cost_alike() {
        let a = account_frac(vec![pos(0, 1, &[0.0, 10.0])], 0, 1, 0.01, 0.2);
        assert!((a.equity[1] - (1.0 + 0.2 * 0.08)).abs() < 1e-12, "{:?}", a.equity);
        assert_eq!(a.alloc, vec![0.2]);
    }

    #[test]
    fn an_option_pays_the_cost_on_its_own_price() {
        // sold at 4, bought back at 1 on a 100 underlying, 1% per side: 0.04 + 0.01 points, not 2 points
        let leg = [0.0, 3.0];
        let t = traded(&[(4.0, -1.0, &leg)]);
        assert_eq!(t, [4.0, 1.0]);
        let a = account(vec![Pos { traded: t, ..pos(0, 1, &leg) }], 0, 1, 0.01);
        assert!((a.equity[0] - (1.0 - 0.0004)).abs() < 1e-12 && (a.equity[1] - (1.0 + 0.03 - 0.0005)).abs() < 1e-12, "{:?}", a.equity);
        assert!((1.0 + a.trades[0].ret(0.01 * a.cost_scale(0)) - a.equity[1]).abs() < 1e-12);
        // expired worthless: nothing to trade at the end
        assert_eq!(traded(&[(4.0, -1.0, &[0.0, 4.0])]), [4.0, 0.0]);
    }

    #[test]
    fn sequential_positions_compound_like_the_single_position_engine() {
        // +10 points then -5 points on 100: 1.10 then 1.10 * 0.95
        let a = account(vec![pos(0, 2, &[0.0, 4.0, 10.0]), pos(2, 4, &[0.0, 1.0, -5.0])], 0, 4, 0.0);
        let want = [1.0, 1.04, 1.10, 1.10 * 1.01, 1.10 * 0.95];
        assert!(a.equity.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-12), "{:?}", a.equity);
        assert_eq!(a.alloc, vec![1.0, 1.10]);
        assert!((a.trades[1].ret(0.0) + 0.05).abs() < 1e-12);
    }

    #[test]
    fn overlapping_positions_are_marked_together() {
        // second position opens on bar 1 while the first is open: allocation = equity that day (1.02)
        let a = account(vec![pos(0, 3, &[0.0, 2.0, 3.0, 6.0]), pos(1, 2, &[0.0, -1.0])], 0, 3, 0.0);
        let e1 = 1.02;
        assert!((a.equity[1] - e1).abs() < 1e-12);
        assert!((a.equity[2] - (1.0 + 0.03 - e1 * 0.01)).abs() < 1e-12);
        assert!((a.equity[3] - (1.0 + 0.06 - e1 * 0.01)).abs() < 1e-12);
    }

    #[test]
    fn wipe_out_stops_the_account() {
        let a = account(vec![pos(0, 3, &[0.0, -50.0, -120.0, -10.0]), pos(3, 4, &[0.0, 1.0])], 0, 4, 0.0);
        assert_eq!(a.ruin, Some(2));
        assert_eq!(a.trades.len(), 1);
        assert_eq!(a.trades[0].exit_i, 2);
        assert_eq!(&a.equity[2..], &[0.0, 0.0, 0.0]);
    }

    #[test]
    fn fills_never_use_untraded_rows() {
        let india = Q { expiry: 20200326, put: true, strike: 9000.0, us: false, open: 0.0, high: 0.0, close: 866.7, settle: 120.5, bid: f64::NAN, ask: f64::NAN, volume: 0.0, oi: 0.0 };
        assert_eq!(india.fill_close(), None);
        assert_eq!(india.fill_open(), None);
        assert_eq!(india.mark(), Some((120.5, Mark::Settlement)));
        let us = Q { us: true, bid: 1.0, ask: 1.2, volume: 0.0, ..india };
        assert_eq!(us.fill_close(), None);
        assert_eq!(us.mark().map(|m| m.1), Some(Mark::Quote));
        assert!((Q { volume: 3.0, ..us }.fill_close().unwrap() - 1.1).abs() < 1e-12);
        assert_eq!(Q { volume: 3.0, bid: 0.0, ..us }.fill_close(), None, "one-sided quote: no fill");
    }

    #[test]
    fn strike_and_calendar_helpers() {
        assert_eq!(nearest(&[95.0, 100.0, 105.0], 102.5), Some(100.0));
        assert_eq!(nearest(&[95.0, 100.0, 105.0], 102.6), Some(105.0));
        assert_eq!(week_of(20240315), week_of(20240311)); // Fri and Mon of one week
        assert_ne!(week_of(20240317), week_of(20240318)); // Sun / Mon
    }
}

#[cfg(test)]
mod perf1_cache_tests {
    //! PERF-1 (review): the parsed-chain cache never changes a value (cache on = off) and a chain file rewritten after load is refused.
    use super::*;
    fn write_chain(name: &str) -> (std::path::PathBuf, std::path::PathBuf) {
        let d = std::env::temp_dir().join(format!("perf1_chain_{name}_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let days: [(&str, &[&str]); 3] = [
            ("2026-01-02", &["20260129,P,100,1,2,0.5,1.5,1.4,10,5", "20260129,C,95,1,2,0.5,1.25,1.4,0,5", "20260129,C,90,3,4,2.5,3.5,3.4,2,5"]),
            ("2026-01-05", &["20260129,C,90,3,4,2.5,3.5,3.4,2,5", "bad,row"]),
            ("2026-01-06", &[]),
        ];
        let (mut body, mut idx) = (String::from("Date,Expiry,Type,Strike,Open,High,Low,Close,Settle,Contracts,OI\n"), String::from("Date,offset,bytes\n"));
        for (day, lines) in days {
            let start = body.len();
            for l in lines { body.push_str(&format!("{day},{l}\n")); }
            idx.push_str(&format!("{day},{start},{}\n", body.len() - start));
        }
        std::fs::write(d.join("T.opt.csv"), &body).unwrap();
        std::fs::write(d.join("T.optidx.csv"), &idx).unwrap();
        (d.clone(), d.join("T.opt.csv"))
    }
    #[test]
    fn cache_on_and_off_return_the_same_chains() {
        let (d, _) = write_chain("onoff");
        let mut on = Chain::load(d.to_str().unwrap(), "T").unwrap();
        let mut off = Chain::load(d.to_str().unwrap(), "T").unwrap();
        on.parsed.set_on(true);
        off.parsed.set_on(false);
        for _pass in 0..3 { for day in ["2026-01-02", "2026-01-05", "2026-01-06", "2026-01-07"] { assert_eq!(format!("{:?}", on.day(day)), format!("{:?}", off.day(day)), "{day}"); } } // Debug: NaN fields (bid/ask of an India row) compare equal, every f64 printed round-trip exact
        let c = on.day("2026-01-02");
        assert_eq!((c.len(), c[0].strike, c[0].put), (3, 90.0, false)); // sorted by (expiry, put/call, strike), as before
        std::fs::remove_dir_all(&d).ok();
    }
    #[test]
    fn a_chain_file_rewritten_after_load_is_refused_never_served_from_the_cache() {
        for cache in [true, false] {
            let (d, p) = write_chain(if cache { "stale_on" } else { "stale_off" });
            let mut ch = Chain::load(d.to_str().unwrap(), "T").unwrap();
            ch.parsed.set_on(cache);
            let old = ch.day("2026-01-02");
            assert_eq!(old.iter().find(|q| q.put).unwrap().close, 1.5);
            std::thread::sleep(std::time::Duration::from_millis(30));
            let text = std::fs::read_to_string(&p).unwrap();
            let new = text.replacen("20260129,P,100,1,2,0.5,1.5,", "20260129,P,100,1,2,0.5,1.7,", 1);
            assert_eq!((new.len(), new != text), (text.len(), true));
            std::fs::write(&p, new).unwrap();
            let again = ch.day("2026-01-02");
            assert_ne!(format!("{again:?}"), format!("{old:?}"), "cache={cache}: the old chain was served after the file changed");
            assert!(again.is_empty(), "cache={cache}: a changed file is refused (the existing empty-chain / data-gap path)");
            std::fs::remove_dir_all(&d).ok();
        }
    }
}
