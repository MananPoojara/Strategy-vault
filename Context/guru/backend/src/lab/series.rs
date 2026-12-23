//! Operands → daily-aligned series and compiled conditions. Indicators run on their own timeframe's bars;
//! W/M values reach daily bars through `resample::expand` (usable after the period's last daily close).
use super::bars::Bars;
use super::catalogue;
use super::foreign;
use super::resample::{self, Expand, Tf};
use super::rules::{Agg, Bin, Cond, Dist, DualAtr, Exec, Expr, ForeignFilter, LabError, Node, Op, Operand, SeriesRef, SinceKind, Spec, Win};
use std::borrow::Cow;
use std::cell::Cell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::{Arc, atomic::{AtomicU64, Ordering}};

/// Daily bars of one instrument plus their calendar resamples (built once per request); n-session blocks are built on use.
pub struct Frames { pub d: Bars, pub w: Bars, pub m: Bars, pub q: Bars, pub y: Bars, cache_identity: String }
static FRAME_ID: AtomicU64 = AtomicU64::new(1);
impl Frames {
    pub fn new(d: Bars) -> Frames {
        let r = |tf| resample::resample(&d, tf);
        let (w, m, q, y) = (r(Tf::W), r(Tf::M), r(Tf::Q), r(Tf::Y));
        let mut f = Frames { d, w, m, q, y, cache_identity: FRAME_ID.fetch_add(1, Ordering::Relaxed).to_string() };
        // counted breadth (dyn_breadth) reaches weekly, monthly, quarterly and yearly bars too; a market file stays daily only
        if let Some(source) = f.d.breadth.as_ref().and_then(|b| b.counts.as_ref()).map(|l| l.source.clone()) { super::dyn_breadth::set_periods(&mut f, &source); }
        f
    }
    pub fn bars(&self, tf: Tf) -> Cow<'_, Bars> {
        match tf {
            Tf::D => Cow::Borrowed(&self.d), Tf::W => Cow::Borrowed(&self.w), Tf::M => Cow::Borrowed(&self.m),
            Tf::Q => Cow::Borrowed(&self.q), Tf::Y => Cow::Borrowed(&self.y),
            // shortcut: rebuilt per call; cache per (tf) in Frames if optimizer profiling shows it
            Tf::Days(_) => Cow::Owned(resample::resample(&self.d, tf)),
        }
    }
}
/// Indicator outputs on their own timeframe, keyed by immutable Frames identity, id, tf and params.
/// Frames are built once and borrowed throughout compilation; paired identity also includes both sources and availability policy.
pub type Cache = BTreeMap<String, Rc<Vec<Vec<f64>>>>;
const CACHE_CAP: usize = 64;

fn price(b: &Bars, id: &str) -> Option<Result<Vec<f64>, LabError>> {
    Some(Ok(match id {
        "open" => b.open.clone(),
        "high" => b.high.clone(),
        "low" => b.low.clone(),
        "close" => b.close.clone(),
        "hl2" => b.hl2(),
        "hlc3" => b.hlc3(),
        "ohlc4" => b.ohlc4(),
        "oc2" => b.oc2(),
        "volume" => return Some(b.volume_or_late().ok_or_else(|| LabError::NeedsData("volume: volume is missing on some admitted bars of this instrument".into()))),
        _ => return None,
    }))
}

/// One operand as a series aligned to the daily bars (NaN = no value).
pub fn series(fr: &Frames, cache: &mut Cache, s: &SeriesRef) -> Result<Vec<f64>, LabError> { series_mode(fr, cache, s, Expand::Last) }
/// One operand on daily bars with an AmiBroker expand mode (spec §5.1).
fn series_mode(fr: &Frames, cache: &mut Cache, s: &SeriesRef, mode: Expand) -> Result<Vec<f64>, LabError> {
    if s.foreign!=super::rules::Foreign::default(){return Err(LabError::Unsupported("foreign series need the explicit multi-symbol resolver".into()));}
    let held = fr.bars(s.tf);
    let b: &Bars = &held;
    let raw = match price(b, &s.id) {
        Some(r) => r?,
        None => {
            // a formula's identity is its text: two formulas with one name never share outputs
            let id = s.formula.as_ref().map_or(s.id.as_str(), |f| f.text.as_str());
            let key = format!("{}|{}|{:?}|{:?}", fr.cache_identity, id, s.tf, s.params);
            let outs = match cache.get(&key) {
                Some(o) => o.clone(),
                None => {
                    let o = Rc::new(match &s.formula {
                        // errors keep the exact `line L, col C: message` form the editor highlights
                        Some(f) => super::formula::eval(&f.prog, b, &s.params)?,
                        None => {
                            let def = catalogue::get(&s.id).ok_or_else(|| LabError::Invalid(format!("unknown series '{}'", s.id)))?;
                            catalogue::run(&def, b, &s.params).map_err(|e| catalogue_error(&def, e))?
                        }
                    });
                    // shortcut: a full reset bounds memory (64 × outputs × bars); switch to LRU if optimizer profiles show recomputation.
                    if cache.len() >= CACHE_CAP { cache.clear(); }
                    cache.insert(key, o.clone());
                    o
                }
            };
            outs.get(s.out).ok_or_else(|| LabError::Invalid(format!("{}: unknown output {}", s.id, s.out)))?.clone()
        }
    };
    // Offset counts bars of the operand's own timeframe (W offset 1 = the previous completed week).
    let shifted: Vec<f64> = (0..raw.len()).map(|i| if i >= s.offset { raw[i - s.offset] } else { f64::NAN }).collect();
    Ok(if s.tf == Tf::D { shifted } else { resample::expand_mode(&shifted, b, fr.d.len(), mode) })
}

/// A catalogue run error as a typed lab error (shared by indicator operands and formula indicator calls).
pub fn catalogue_error(def: &catalogue::IndicatorDef, e: String) -> LabError {
    match e.as_str() {
        "needs a second instrument" => LabError::NeedsData(format!("{}: needs a second instrument", def.name)),
        "needs volume" => LabError::NeedsData(format!("{}: needs volume, which is missing on some admitted bars of this instrument", def.name)),
        "needs breadth" => LabError::NeedsData(format!("{}: needs market breadth (advances/declines) on daily bars; this market or timeframe has none", def.name)),
        "needs member breadth" => LabError::NeedsData(format!("{}: counts member stocks (an Indian index's members or a portfolio's universe); this market's breadth file has no member data", def.name)),
        "needs index member breadth" => LabError::NeedsData(format!("{}: counts only this index's own member stocks, and that data is loaded for NIFTY 50 only", def.name)),
        "needs contract data" => LabError::NeedsData(format!("{}: needs admitted futures contract metadata",def.name)),
        "needs intraday data" => LabError::NeedsData(format!("{}: needs intraday data", def.name)),
        "needs daily bars" => LabError::NeedsData(format!("{}: an estimate from daily and 1-minute data, so it works on daily (D) bars only", def.name)),
        s if s.starts_with("needs order-flow data|") => LabError::NeedsData(format!("{}: needs order-flow data (trades at bid/ask) — supply {} in the order-flow folder (VAULT_ORDERFLOW_DIR); daily bars only",
            def.name, if s.len() > 22 { &s[22..] } else { "<TICKER>__FOOTPRINT.csv" })),
        _ => LabError::Invalid(format!("{}: {e}", def.id)),
    }
}
/// Shared loaded instruments and conservative daily-session availability for one request.
#[derive(Default)]
/// The other instruments a spec reads. `period`: a weekly/monthly/... backtest, whose other instruments are resampled like
/// the traded bars and read period by period (AmiBroker's SetForeign on that periodicity); None on daily bars.
pub struct Others { pub run: String, pub close_fills: bool, pub frames: Arc<BTreeMap<String, Frames>>, pub period: Option<Tf> }
impl Others {
    /// Reuse loaded frames when compiling another portfolio member.
    pub fn with_run(&self, run: &str) -> Others { Others { run: run.into(), close_fills: self.close_fills, frames: self.frames.clone(), period: self.period } }
    /// The other instruments on a `tf` backtest: each resampled as the traded bars are, the period holding `cut` (the run's
    /// last session) ending there, so a month in progress never reads sessions the traded instrument has not reached.
    pub fn on_period(self, tf: Tf, cut: &str) -> Others {
        if tf == Tf::D { return self; }
        let frames = self.frames.iter().map(|(t, f)| (t.clone(), Frames::new(resample::resample_cut(&f.d, tf, cut)))).collect();
        Others { frames: Arc::new(frames), period: Some(tf), ..self }
    }
    fn get<'a>(&'a self, symbol: &str, run: &'a Frames) -> Result<&'a Frames, LabError> {
        if symbol == self.run { return Ok(run); }
        self.frames.get(symbol).ok_or_else(|| LabError::Invalid(format!("{symbol}: not loaded for this request")))
    }
}
/// Compute on the source instrument's calendar, including timeframe, offset and expansion, then align to the run.
pub fn series_in(fr: &Frames, others: &Others, cache: &mut Cache, s: &SeriesRef) -> Result<Vec<f64>, LabError> {
    series_mode_in(fr, others, cache, s, Expand::Last)
}
fn series_mode_in(fr: &Frames, others: &Others, cache: &mut Cache, s: &SeriesRef, mode: Expand) -> Result<Vec<f64>, LabError> {
    let f = &s.foreign;
    if f == &super::rules::Foreign::default() { return series_mode(fr, cache, s, mode); }
    let base_name = f.symbol.as_deref().unwrap_or(&others.run);
    let base = match &f.symbol { Some(t) => others.get(t, fr)?, None => fr };
    let local = SeriesRef { foreign: Default::default(), ..s.clone() };
    let raw = match &f.vs {
        None => series_mode(base, cache, &local, mode)?,
        Some(vs) => {
            let second = if vs == base_name { base } else { others.get(vs, fr)? };
            let policy = foreign::alignment(base_name, vs, others.close_fills);
            let mut d = base.d.clone();
            let on = |x: &[f64]| match others.period {
                Some(tf) => Ok(align_period(&base.d.date, &second.d.date, x, tf, false)),
                None => foreign::align(&base.d.date, &second.d.date, x, policy, false),
            };
            d.second = Some(on(&second.d.close)?);
            d.second_hl = Some([on(&second.d.high)?, on(&second.d.low)?]);
            // Pair indicators are daily-only. Preserve all native data and resamples; identity makes repeated pair operands reuse raw outputs.
            let mut paired = Frames::new(d);
            paired.cache_identity = format!("pair:{}:{}:{}", base.cache_identity, second.cache_identity, policy.name());
            series_mode(&paired, cache, &local, mode)?
        }
    };
    match &f.symbol {
        None => Ok(raw),
        Some(_) if others.period.is_some() => Ok(align_period(&fr.d.date, &base.d.date, &raw, others.period.unwrap(), f.fixup)),
        Some(symbol) => foreign::align(&fr.d.date, &base.d.date, &raw, foreign::alignment(&others.run, symbol, others.close_fills), f.fixup),
    }
}
/// Period-by-period alignment on a weekly/monthly/... backtest: each run bar reads the other instrument's bar of the same
/// period (the first one: a bar after the run's cut sits beyond every run date). A period the other instrument lacks is NaN,
/// or with `fixup` its latest earlier period.
pub(super) fn align_period(run: &[String], other: &[String], values: &[f64], tf: Tf, fixup: bool) -> Vec<f64> {
    let mut first: Vec<(i64, usize)> = Vec::with_capacity(other.len());
    for (j, d) in other.iter().enumerate() {
        let k = resample::key(d, tf);
        if first.last().is_none_or(|&(p, _)| p != k) { first.push((k, j)); }
    }
    run.iter().map(|t| {
        let k = resample::key(t, tf);
        match first.binary_search_by_key(&k, |&(p, _)| p) {
            Ok(i) => values[first[i].1],
            Err(i) if fixup && i > 0 => values[first[i - 1].1],
            Err(_) => f64::NAN,
        }
    }).collect()
}

pub enum Val { Arr(Vec<f64>), Const(f64), Held, Since(Box<SinceVal>), Setup(Box<SetupVal>), Swing(Box<SwingVal>) }
/// The open position a top-level exit condition reads: `held` is the bar bars_held counts from (the fill bar, or the
/// signal bar with execution.bars_held_from "signal"), `entry` the fill bar and `px` the entry fill price.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct At { pub held: usize, pub entry: usize, pub px: f64 }
impl At {
    /// A position filled on bar `e` (bars_held from the fill bar) at an unknown price.
    pub fn bar(e: usize) -> At { At { held: e, entry: e, px: f64::NAN } }
}
/// A compiled since_entry value: a range table over `of` (highest / lowest), the running count of `when` (count) or nothing
/// (entry price); then × mul + add.
pub struct SinceVal { pub kind: SinceKind, range: Option<Rmq>, count: Vec<u32>, day: Vec<u8>, days: f64, pub mul: f64, pub add: f64 }
impl SinceVal {
    fn at(&self, i: usize, p: At) -> f64 {
        if i < p.entry { return f64::NAN; }
        let v = match self.kind {
            SinceKind::Highest | SinceKind::Lowest => self.range.as_ref().map_or(f64::NAN, |r| r.query(p.entry, i)),
            // bars after the entry bar on which the condition held
            SinceKind::Count => f64::from(self.count[i] - self.count[p.entry]),
            SinceKind::EntryPrice => p.px,
            // month ends after the entry bar; an entry after `days` of its month skips that month's end (when it is still ahead)
            SinceKind::MonthHold => {
                let (e, total) = (p.entry, self.count[i] - self.count[p.entry]);
                let entry_on_month_end = self.count[e] > if e > 0 { self.count[e - 1] } else { 0 };
                f64::from(total - u32::from(total > 0 && !entry_on_month_end && f64::from(self.day[e]) > self.days))
            }
        };
        v * self.mul + self.add
    }
}
/// A compiled setup node: `armed[i]` is the armed flag at the start of bar i, written by the bar loop through
/// [`Compiled::step_setups`]; `trigger` already holds the period-end gate. Its value on bar i is armed[i] && trigger[i].
pub struct SetupVal { setup: Vec<f64>, trigger: Vec<f64>, cancel: Option<Vec<f64>>, armed: Vec<Cell<bool>>, when_flat: bool }
impl SetupVal {
    pub(crate) fn new(setup: Vec<f64>, trigger: Vec<f64>, cancel: Option<Vec<f64>>, when_flat: bool) -> SetupVal { let armed = (0..setup.len()).map(|_| Cell::new(false)).collect(); SetupVal { setup, trigger, cancel, armed, when_flat } }
    /// when_flat: a setup on bar i arms before the same bar's entry test (AFL order); entries are only tested while flat.
    fn at(&self, i: usize) -> bool { (self.armed[i].get() || self.when_flat && self.setup[i] == 1.) && self.trigger[i] == 1. }
    /// After bar i's decisions: `clear` (the side entered or exited on bar i), then cancel, then setup (AFL loop order).
    /// when_flat (AFL `if(LongPosition==0 AND freshb==0 AND setup) freshb=1`, freshb=0 only on a Buy): setup arms only on a
    /// bar the side began flat (`flat`), before that bar's entry, so a buy on it clears it; cancel then disarms.
    fn step(&self, i: usize, clear: bool, flat: bool) {
        let mut a = if self.when_flat { (self.armed[i].get() || flat && self.setup[i] == 1.) && !clear } else { self.armed[i].get() && !clear };
        if self.cancel.as_ref().is_some_and(|c| c[i] == 1.) { a = false; }
        if !self.when_flat && self.setup[i] == 1. { a = true; }
        if let Some(n) = self.armed.get(i + 1) { n.set(a); }
    }
}
/// A compiled entry.swing, the loop variables of the AFL "EMA_%Swing_Entry_Reset after Exit": swing high `h`, lowest close
/// `lc` and the rise flag after bar i's opening steps; `sig[i]` whether bar i's close is the entry. Written by the bar loop
/// through [`Compiled::prime_swings`] / [`Compiled::step_swings`]. `start`: the date filter's window starts (None: the
/// run's first bar).
pub struct SwingVal { price: Vec<f64>, close: Vec<f64>, rise: f64, fall: f64, start: Option<Vec<bool>>, from: Cell<usize>, st: Cell<(f64, f64, bool)>, sig: Vec<Cell<bool>> }
impl SwingVal {
    /// The AFL's reset value of the lowest close (`Lc = 10000000`).
    const NO_LOW: f64 = 1e7;
    fn new(price: Vec<f64>, close: Vec<f64>, rise: f64, fall: f64) -> SwingVal {
        let sig = (0..close.len()).map(|_| Cell::new(false)).collect();
        SwingVal { price, close, rise, fall, start: None, from: Cell::new(0), st: Cell::new((0., Self::NO_LOW, false)), sig }
    }
    fn at(&self, i: usize) -> bool { self.sig[i].get() }
    fn starts(&self, i: usize) -> bool { self.start.as_ref().map_or(i == self.from.get(), |s| s[i]) }
    /// Bar i before its trade decisions (AFL lines 514-542): a window's first bar restarts the swing, the swing high follows
    /// the price, and a high more than `rise` % above the lowest close confirms the rise.
    fn open(&self, i: usize) {
        let (mut h, mut lc, mut rise) = self.st.get();
        if self.starts(i) { (h, lc, rise) = (self.price[i], self.close[i], false); }
        if self.price[i] > h { h = self.price[i]; }
        if h > lc * (1. + self.rise / 100.) { rise = true; }
        self.st.set((h, lc, rise));
        self.sig[i].set(rise && self.close[i] < h * (1. - self.fall / 100.));
    }
    /// After bar i's decisions: a sell on bar i resets the swing (AFL lines 640-650); until a rise is found the lowest close
    /// follows the close and the swing high restarts every bar (lines 701-704).
    fn shut(&self, i: usize, exited: bool) {
        let (mut h, mut lc, mut rise) = self.st.get();
        if exited { (h, lc, rise) = (0., Self::NO_LOW, false); }
        if !rise && !self.starts(i) { lc = lc.min(self.close[i]); h = 0.; }
        self.st.set((h, lc, rise));
    }
    /// The AFL loop runs from the first bar of data: bars before `from` run with no trades, then bar `from` opens.
    fn prime(&self, from: usize) {
        self.from.set(from);
        self.st.set((0., Self::NO_LOW, false));
        self.sig.iter().for_each(|s| s.set(false));
        for k in 0..from.min(self.close.len()) { self.open(k); self.shut(k, false); }
        if from < self.close.len() { self.open(from); }
    }
    fn step(&self, i: usize, exited: bool) { self.shut(i, exited); if i + 1 < self.close.len() { self.open(i + 1); } }
}
/// Sparse table for the highest / lowest value over an inclusive bar range in O(1); NaN values are skipped and a range
/// with no number gives NaN.
pub struct Rmq { t: Vec<Vec<f64>>, max: bool }
impl Rmq {
    pub fn new(v: &[f64], max: bool) -> Rmq {
        let mut t = vec![v.to_vec()];
        let mut w = 1;
        while 2 * w <= v.len() {
            let p = t.last().unwrap();
            let next = (0..=v.len() - 2 * w).map(|i| Self::pick(p[i], p[i + w], max)).collect();
            t.push(next);
            w *= 2;
        }
        Rmq { t, max }
    }
    fn pick(a: f64, b: f64, max: bool) -> f64 { if a.is_nan() { b } else if b.is_nan() { a } else if max { a.max(b) } else { a.min(b) } }
    /// Highest (or lowest) of bars l..=r (l <= r < len).
    pub fn query(&self, l: usize, r: usize) -> f64 {
        let k = (usize::BITS - 1 - (r - l + 1).leading_zeros()) as usize;
        Self::pick(self.t[k][l], self.t[k][r + 1 - (1 << k)], self.max)
    }
}
impl Val {
    /// Value at the close of daily bar i for the open position `pos` (None outside a position: position values are NaN).
    fn at(&self, i: usize, pos: Option<At>) -> f64 {
        match self {
            Val::Arr(v) => v[i],
            Val::Const(x) => *x,
            Val::Held => pos.filter(|p| p.held <= i).map_or(f64::NAN, |p| (i - p.held) as f64),
            Val::Since(s) => pos.map_or(f64::NAN, |p| s.at(i, p)),
            Val::Setup(s) => truth(s.at(i)),
            Val::Swing(s) => truth(s.at(i)),
        }
    }
}
pub struct RCond { pub lhs: Val, pub op: Op, pub rhs: Val, pub label: String }
impl RCond {
    /// NaN on either side (or on the previous bar for crosses) makes the condition false.
    pub fn holds(&self, i: usize, pos: Option<At>) -> bool {
        let (a, b) = (self.lhs.at(i, pos), self.rhs.at(i, pos));
        let prev = || if i == 0 { (f64::NAN, f64::NAN) } else { (self.lhs.at(i - 1, pos), self.rhs.at(i - 1, pos)) };
        match self.op {
            Op::Gt => a > b,
            Op::Lt => a < b,
            Op::Ge => a >= b,
            Op::Le => a <= b,
            Op::CrossesAbove => { let (a1, b1) = prev(); a > b && a1 <= b1 }
            Op::CrossesBelow => { let (a1, b1) = prev(); a < b && a1 >= b1 }
            Op::Eq => a == b,
            Op::Ne => !a.is_nan() && !b.is_nan() && a != b,
            Op::Crosses => { let (a1, b1) = prev(); (a > b && a1 <= b1) || (a < b && a1 >= b1) }
        }
    }
}
/// A compiled side. `other` is the short side of a `direction: both` spec; `cost` is the run's cost per side
/// (fraction), used by equity-level rules (spec §6.5).
/// `limit_at` / `stop_at` hold the daily values of `entry.limit.at` / `entry.stop.at` operands.
pub struct Compiled {
    pub entry: Vec<RCond>, pub exit: Vec<RCond>, pub exec: Exec, pub atr: BTreeMap<usize, Vec<f64>>, pub other: Option<Box<Compiled>>, pub cost: f64,
    pub limit_at: Option<Vec<f64>>, pub stop_at: Option<Vec<f64>>,
    /// (actual tick, forward offset, ratio factor) per execution bar; empty for cash.
    pub grid: Vec<(f64,f64,f64)>, pub expiry_bar: Vec<bool>,
    /// exit.dual_atr levels per daily bar (None: off).
    pub dual: Option<DualBands>,
    /// exit.dual_line: the initial and favour lines per daily bar (None: off).
    pub dline: Option<(Vec<f64>, Vec<f64>)>,
    /// execution.shadow: the settings, whether every filter row holds on each daily bar, and whether a filter row also exits.
    pub shadow: Option<(super::rules::Shadow, Vec<bool>, bool)>,
    /// exit.stop_loss.candle: each daily bar's low (a short side's high); empty when unused.
    pub candle: Vec<f64>,
    /// date_filter with reentry and spec.blackouts: the trades run on paper and are cut to the bars every clip allows
    /// (simulate.rs clip_trades); empty: off.
    pub clip: Vec<Clip>,
}
/// One Fresh / Running cut over the daily bars: `blocked[i]` no position on bar i, `running` re-enter once it clears, `why`
/// the exit reason of a position it cuts.
#[derive(Clone, Debug)]
pub struct Clip { pub blocked: Vec<bool>, pub running: bool, pub why: String }
/// Daily levels of exit.dual_atr for this side: the initial and favour stops, the switch band and the close they are
/// compared with (on W/M: completed periods' values and the period close, held until the next period's last bar, as the
/// AmiBroker AFL's TimeFrameExpand(…, expandLast)), and which bars end a period (exits tested there only when `end_only`).
pub struct DualBands { pub init: Vec<f64>, pub fav: Vec<f64>, pub up: Vec<f64>, pub close: Vec<f64>, pub end: Vec<bool>, pub end_only: bool }
impl Compiled {
    /// Long, market orders at the next open, no price exits (the v1 defaults).
    pub fn new(entry: Vec<RCond>, exit: Vec<RCond>) -> Compiled { Compiled { entry, exit, exec: Exec::default(), atr: BTreeMap::new(), other: None, cost: 0., limit_at: None, stop_at: None, grid: vec![], expiry_bar: vec![], dual: None, dline: None, shadow: None, candle: vec![], clip: vec![] } }
    pub fn has_order(&self) -> bool { self.exec.has_order() }
    /// Setup nodes start disarmed: a Compiled is run again per window (walk-forward, optimize).
    pub fn reset_setups(&self) { for s in self.setups() { s.armed.iter().for_each(|a| a.set(false)); } }
    /// Advance this side's setup nodes past bar i; `clear(r)`: rule r disarms on bar i before its cancel and setup;
    /// `flat`: this side held no position at the start of bar i (when_flat setups arm only then).
    pub fn step_setups(&self, i: usize, clear: impl Fn(&RCond) -> bool, flat: bool) {
        for r in self.entry.iter().chain(&self.exit) { if let Val::Setup(s) = &r.lhs { s.step(i, clear(r), flat); } }
    }
    pub fn has_setups(&self) -> bool { self.setups().next().is_some() }
    /// entry.swing nodes start at bar `from` (bars before it run with no trades, as the AFL loop from the first bar).
    pub fn prime_swings(&self, from: usize) { for s in self.swings() { s.prime(from); } }
    /// Advance this side's entry.swing nodes past bar i; `exited`: this side's position was sold on bar i.
    pub fn step_swings(&self, i: usize, exited: bool) { for s in self.swings() { s.step(i, exited); } }
    fn swings(&self) -> impl Iterator<Item = &SwingVal> { self.entry.iter().filter_map(|r| if let Val::Swing(s) = &r.lhs { Some(&**s) } else { None }) }
    fn setups(&self) -> impl Iterator<Item = &SetupVal> { self.entry.iter().chain(&self.exit).filter_map(|r| if let Val::Setup(s) = &r.lhs { Some(&**s) } else { None }) }
    /// Price distance of `d` from `px`, using ATR at bar `k` (a bar whose close is already known). NaN while ATR warms up.
    pub fn dist(&self, d: Dist, px: f64, k: usize) -> f64 {
        self.dist_at(d,px,k,k)
    }
    pub fn dist_at(&self, d: Dist, px: f64, source: usize, at: usize) -> f64 {
        let (_,off,factor)=self.grid.get(at).copied().unwrap_or((0.,0.,1.));
        match d { Dist::Pct(p) => (px-off)*p/100., Dist::Atr { mult,length } => self.atr.get(&length).map_or(f64::NAN,|a|mult*a[source]), Dist::Points(p) => p*factor,
            Dist::Ticks(t) => self.grid.get(at).map_or(f64::NAN,|g|t*g.0*g.2), Dist::ProfitPct(_) => f64::NAN, // a trailing level, not a distance (simulate.rs)
            Dist::Candle => self.candle.get(source).map_or(f64::NAN, |&l| if self.exec.short { l - px } else { px - l }) }

    }
    pub fn round_at(&self, i: usize, px: f64) -> f64 {
        self.grid.get(i).map_or(px, |&(tick,off,factor)| (((px-off)/factor/tick).round()*tick)*factor+off)
    }

}

/// Compile a single-instrument spec without a foreign-data context.
pub fn compile(spec: &Spec, fr: &Frames, cache: &mut Cache) -> Result<Compiled, LabError> { compile_with(spec, fr, &Others::default(), cache) }
/// Existing local mask helper; multi-instrument compilation uses the same recursive evaluator with Others.
pub fn mask(n: &Node, fr: &Frames, cache: &mut Cache) -> Result<Vec<f64>, LabError> { mask_in(n, fr, &Others::default(), cache) }
#[cfg(test)]
fn arr(o: &Operand, fr: &Frames, cache: &mut Cache) -> Result<Vec<f64>, LabError> { operand_values(fr, &Others::default(), cache, o) }
/// Evaluate a complete operand (including expressions and state) for a portfolio member's score.
pub fn operand_values(fr: &Frames, others: &Others, cache: &mut Cache, operand: &Operand) -> Result<Vec<f64>, LabError> { arr_in(operand, fr, others, cache) }
fn val(o: &Operand, fr: &Frames, others: &Others, cache: &mut Cache) -> Result<Val, LabError> {
    Ok(match o {
        Operand::Series(s) => Val::Arr(series_in(fr, others, cache, s)?), Operand::Value(x) => Val::Const(*x), Operand::BarsHeld => Val::Held, Operand::Expr(e) => Val::Arr(eval(e, fr, others, cache)?),
        Operand::SinceEntry(s) => {
            let (mut range, mut count) = (None, Vec::new());
            match s.kind {
                SinceKind::Highest | SinceKind::Lowest => {
                    let of = s.of.as_ref().ok_or_else(|| LabError::Invalid("since_entry highest/lowest needs `of`".into()))?;
                    range = Some(Rmq::new(&arr_in(of, fr, others, cache)?, s.kind == SinceKind::Highest));
                }
                SinceKind::Count | SinceKind::MonthHold => {
                    let when = s.when.as_ref().ok_or_else(|| LabError::Invalid("since_entry count needs `when`".into()))?;
                    let mut n = 0u32;
                    count = mask_in(when, fr, others, cache)?.iter().map(|&m| { if m > 0.5 { n += 1; } n }).collect();
                }
                SinceKind::EntryPrice => {}
            }
            let day = if s.kind == SinceKind::MonthHold { fr.d.date.iter().map(|d| d.get(8..10).and_then(|x| x.parse().ok()).unwrap_or(0)).collect() } else { Vec::new() };
            Val::Since(Box::new(SinceVal { kind: s.kind, range, count, day, days: s.days, mul: s.mul, add: s.add }))
        }
    })
}
/// A v1 comparison compiles exactly as before; every other node becomes a precomputed 1/0/NaN array tested with `> 0.5`.
fn list(ns: &[Node], at: &str, fr: &Frames, others: &Others, cache: &mut Cache) -> Result<Vec<RCond>, LabError> {
    // switched-off rules are skipped; the others keep their position in the label
    ns.iter().enumerate().filter(|(_, n)| !matches!(n, Node::Off(_))).map(|(k, n)| Ok(match n {
        Node::Cmp(c) => RCond { lhs: val(&c.lhs, fr, others, cache)?, op: c.op, rhs: val(&c.rhs, fr, others, cache)?, label: format!("{at}[{k}]: {}", describe(c)) },
        Node::Setup { setup, trigger, cancel, period_end, when_flat } => {
            let (setup, trigger, cancel) = setup_masks(setup, trigger, cancel.as_deref(), *period_end, fr, others, cache)?;
            RCond { lhs: Val::Setup(Box::new(SetupVal::new(setup, trigger, cancel, *when_flat))), op: Op::Gt, rhs: Val::Const(0.5), label: format!("{at}[{k}]: {}", describe_node(n)) }
        }
        Node::Swing { high, rise, fall } => RCond { lhs: Val::Swing(Box::new(SwingVal::new(if *high { fr.d.high.clone() } else { fr.d.close.clone() }, fr.d.close.clone(), *rise, *fall))),
            op: Op::Gt, rhs: Val::Const(0.5), label: format!("{at}[{k}]: {}", describe_node(n)) },
        _ => RCond { lhs: Val::Arr(mask_in(n, fr, others, cache)?), op: Op::Gt, rhs: Val::Const(0.5), label: format!("{at}[{k}]: {}", describe_node(n)) },
    })).collect()
}
/// An operand as a daily array (constants repeated). bars_held never reaches here: the parser keeps it top-level.
fn arr_in(o: &Operand, fr: &Frames, others: &Others, cache: &mut Cache) -> Result<Vec<f64>, LabError> {
    match val(o, fr, others, cache)? {
        Val::Arr(v) => Ok(v),
        Val::Const(x) => Ok(vec![x; fr.d.len()]),
        Val::Held | Val::Since(_) | Val::Setup(_) | Val::Swing(_) => Err(LabError::Invalid("bars_held and since_entry values are only available in top-level exit conditions".into())),
    }
}
/// A setup node's setup, trigger (false off its period's last bar when `period_end` is set) and cancel arrays.
fn setup_masks(setup: &Node, trigger: &Node, cancel: Option<&Node>, period_end: Option<Tf>, fr: &Frames, others: &Others, cache: &mut Cache) -> Result<(Vec<f64>, Vec<f64>, Option<Vec<f64>>), LabError> {
    let mut t = mask_in(trigger, fr, others, cache)?;
    if let Some(tf) = period_end {
        for (v, end) in t.iter_mut().zip(period_ends(&fr.d.date, tf)) { if !end { *v = 0.; } }
    }
    Ok((mask_in(setup, fr, others, cache)?, t, cancel.map(|c| mask_in(c, fr, others, cache)).transpose()?))
}
/// Last daily bar of each W or M period; the data's final bar is not one (its period may continue), as exit.dual_atr.
/// Also the `period_end` catalogue series (periods.rs).
pub(super) fn period_ends(dates: &[String], tf: Tf) -> Vec<bool> {
    let anchor = if tf == Tf::W { 1 } else { 2 };
    (0..dates.len()).map(|i| i + 1 < dates.len() && resample::period_key(&dates[i], anchor) != resample::period_key(&dates[i + 1], anchor)).collect()
}
/// An expression on the daily bars (spec §4.1–§4.2): a NaN input gives NaN, division by zero gives NaN, windows are NaN until full.
fn eval(e: &Expr, fr: &Frames, others: &Others, cache: &mut Cache) -> Result<Vec<f64>, LabError> {
    let len = fr.d.len();
    let nan = f64::NAN;
    Ok(match e {
        Expr::Bin(op, l, r) => {
            let (a, b) = (arr_in(l, fr, others, cache)?, arr_in(r, fr, others, cache)?);
            a.iter().zip(&b).map(|(&x, &y)| if x.is_nan() || y.is_nan() { nan } else {
                match op {
                    Bin::Add => x + y,
                    Bin::Sub => x - y,
                    Bin::Mul => x * y,
                    Bin::Div => if y == 0. { nan } else { x / y },
                    Bin::Min => x.min(y),
                    Bin::Max => x.max(y),
                    Bin::Pct => if y == 0. { nan } else { 100. * (x - y) / y },
                }
            }).collect()
        }
        Expr::Abs(x) => arr_in(x, fr, others, cache)?.into_iter().map(f64::abs).collect(),
        Expr::Ref(x, n) => { let a = arr_in(x, fr, others, cache)?; (0..len).map(|i| if i >= *n { a[i - n] } else { nan }).collect() }
        Expr::Win(Win::Change, x, n) => { let a = arr_in(x, fr, others, cache)?; (0..len).map(|i| if i >= *n { a[i] - a[i - n] } else { nan }).collect() }
        // State operands follow Kleene logic (spec §4.2): an unknown bar that could change the answer makes it unknown.
        Expr::BarsSince(c) => {
            let (mut last, mut unk) = (None, None);
            mask_in(c, fr, others, cache)?.iter().enumerate().map(|(i, m)| {
                if *m == 1. { last = Some(i); } else if m.is_nan() { unk = Some(i); }
                match last { Some(l) if unk < Some(l) => (i - l) as f64, _ => nan }
            }).collect()
        }
        Expr::Count(c, n) => {
            let m = mask_in(c, fr, others, cache)?;
            let (mut count, mut unk) = (0usize, 0usize);
            (0..len).map(|i| {
                count += usize::from(m[i] == 1.); unk += usize::from(m[i].is_nan());
                if i >= *n { count -= usize::from(m[i - n] == 1.); unk -= usize::from(m[i - n].is_nan()); }
                if i + 1 < *n || unk > 0 { nan } else { count as f64 }
            }).collect()
        }
        Expr::ValueWhen { when, of, nth } => {
            let (m, a) = (mask_in(when, fr, others, cache)?, arr_in(of, fr, others, cache)?);
            let (mut hits, mut unk): (Vec<usize>, Option<usize>) = (Vec::new(), None);
            (0..len).map(|i| {
                if m[i] == 1. { hits.push(i); } else if m[i].is_nan() { unk = Some(i); }
                if hits.len() >= *nth && unk < Some(hits[hits.len() - nth]) { a[hits[hits.len() - nth]] } else { nan }
            }).collect()
        }
        Expr::Since { when, of, highest } => {
            // AmiBroker HighestSince/LowestSince: from the latest bar where `when` held (inclusive). A missing `of` on any bar
            // since then, like an unknown `when`, makes the extreme unknown (Kleene, spec §4.2).
            let (m, a) = (mask_in(when, fr, others, cache)?, arr_in(of, fr, others, cache)?);
            let (mut started, mut unk, mut ext) = (false, false, nan);
            (0..len).map(|i| {
                if m[i] == 1. { started = true; unk = a[i].is_nan(); ext = a[i]; }
                else if m[i].is_nan() || a[i].is_nan() { unk = true; }
                else if started { ext = if *highest { ext.max(a[i]) } else { ext.min(a[i]) }; }
                if started && !unk { ext } else { nan }
            }).collect()
        }
        Expr::Expand(r, mode) => series_mode_in(fr, others, cache, r, *mode)?,
        Expr::Compress { of, tf, agg, offset, expand } => {
            let (a, held) = (arr_in(of, fr, others, cache)?, fr.bars(*tf));
            let b: &Bars = &held;
            let c: Vec<f64> = (0..b.len()).map(|w| {
                let g = &a[if w == 0 { 0 } else { b.end[w - 1] + 1 }..=b.end[w]];
                match agg {
                    Agg::Last => g[g.len() - 1],
                    Agg::First => g[0],
                    _ if g.iter().any(|v| v.is_nan()) => nan,
                    Agg::High => g.iter().copied().fold(f64::MIN, f64::max),
                    Agg::Low => g.iter().copied().fold(f64::MAX, f64::min),
                    Agg::Sum => g.iter().sum(),
                }
            }).collect();
            let shifted: Vec<f64> = (0..c.len()).map(|w| if w >= *offset { c[w - offset] } else { nan }).collect();
            resample::expand_mode(&shifted, b, len, *expand)
        }
        Expr::Win(w, x, n) => {
            let a = arr_in(x, fr, others, cache)?;
            // shortcut: O(bars × window); a running sum / monotone deque is the upgrade if optimizer profiles show it.
            (0..len).map(|i| {
                if i + 1 < *n { return nan; }
                let s = &a[i + 1 - n..=i];
                if s.iter().any(|v| v.is_nan()) { return nan; }
                match w {
                    Win::Sum => s.iter().sum(),
                    Win::Avg => s.iter().sum::<f64>() / *n as f64,
                    Win::Highest => s.iter().copied().fold(f64::MIN, f64::max),
                    _ => s.iter().copied().fold(f64::MAX, f64::min),
                }
            }).collect()
        }
    })
}
fn truth(t: bool) -> f64 { if t { 1. } else { 0. } }
/// One comparison as 1 (true), 0 (false) or NaN (unknown: an input, or the previous bar for crosses, is missing).
fn cmp_at(op: Op, a: &[f64], b: &[f64], i: usize) -> f64 {
    let (x, y) = (a[i], b[i]);
    let (x1, y1) = if i == 0 { (f64::NAN, f64::NAN) } else { (a[i - 1], b[i - 1]) };
    let crossing = matches!(op, Op::CrossesAbove | Op::CrossesBelow | Op::Crosses);
    if x.is_nan() || y.is_nan() || (crossing && (x1.is_nan() || y1.is_nan())) { return f64::NAN; }
    truth(match op {
        Op::Gt => x > y,
        Op::Lt => x < y,
        Op::Ge => x >= y,
        Op::Le => x <= y,
        Op::Eq => x == y,
        Op::Ne => x != y,
        Op::CrossesAbove => x > y && x1 <= y1,
        Op::CrossesBelow => x < y && x1 >= y1,
        Op::Crosses => (x > y && x1 <= y1) || (x < y && x1 >= y1),
    })
}
/// Three-valued truth of a node on every daily bar (spec §4.2): 1 true, 0 false, NaN unknown.
fn mask_in(n: &Node, fr: &Frames, others: &Others, cache: &mut Cache) -> Result<Vec<f64>, LabError> {
    let len = fr.d.len();
    Ok(match n {
        // the parser only allows `off` on list items and all/any conditions, which are skipped before evaluation
        Node::Off(_) => return Err(LabError::Invalid("a switched-off condition is not evaluated".into())),
        Node::Cmp(c) => { let (a, b) = (arr_in(&c.lhs, fr, others, cache)?, arr_in(&c.rhs, fr, others, cache)?); (0..len).map(|i| cmp_at(c.op, &a, &b, i)).collect() }
        Node::Range { x, lo, hi, outside } => {
            let (x, lo, hi) = (arr_in(x, fr, others, cache)?, arr_in(lo, fr, others, cache)?, arr_in(hi, fr, others, cache)?);
            (0..len).map(|i| if x[i].is_nan() || lo[i].is_nan() || hi[i].is_nan() { f64::NAN } else { truth((lo[i] <= x[i] && x[i] <= hi[i]) != *outside) }).collect()
        }
        Node::Trend { x, bars, rising } => {
            let x = arr_in(x, fr, others, cache)?;
            (0..len).map(|i| {
                if i < *bars || x[i - bars..=i].iter().any(|v| v.is_nan()) { return f64::NAN; }
                truth(x[i - bars..=i].windows(2).all(|w| if *rising { w[1] > w[0] } else { w[1] < w[0] }))
            }).collect()
        }
        Node::All(v) | Node::Any(v) => {
            let all = matches!(n, Node::All(_));
            // a switched-off condition is left out, as if absent (the parser keeps at least one on)
            let kids = v.iter().filter(|c| !matches!(c, Node::Off(_))).map(|c| mask_in(c, fr, others, cache)).collect::<Result<Vec<_>, _>>()?;
            (0..len).map(|i| {
                let (decisive, other) = if all { (0., 1.) } else { (1., 0.) };
                if kids.iter().any(|k| k[i] == decisive) { decisive } else if kids.iter().any(|k| k[i].is_nan()) { f64::NAN } else { other }
            }).collect()
        }
        Node::Not(c) => mask_in(c, fr, others, cache)?.into_iter().map(|v| if v.is_nan() { v } else { 1. - v }).collect(),
        Node::AtLeast { k, of, when } => {
            // Kleene count over the last `of` bars: true if trues >= k, false if even every unknown could not reach k, else unknown.
            let m = mask_in(when, fr, others, cache)?;
            let (mut t, mut u) = (0usize, 0usize);
            (0..len).map(|i| {
                t += usize::from(m[i] == 1.); u += usize::from(m[i].is_nan());
                if i >= *of { t -= usize::from(m[i - of] == 1.); u -= usize::from(m[i - of].is_nan()); }
                if i + 1 < *of { f64::NAN } else if t >= *k { 1. } else if t + u < *k { 0. } else { f64::NAN }
            }).collect()
        }
        Node::Then { steps, within } => {
            let ms = steps.iter().map(|c| mask_in(c, fr, others, cache)).collect::<Result<Vec<_>, _>>()?;
            // start[i]: the latest first-step bar of a chain whose current step is true on bar i (-1 = none).
            let mut start: Vec<i64> = ms[0].iter().enumerate().map(|(i, v)| if *v == 1. { i as i64 } else { -1 }).collect();
            for m in &ms[1..] {
                let mut best = -1i64; // latest start among chains ending strictly before bar i
                start = (0..len).map(|i| {
                    let here = if m[i] == 1. { best } else { -1 };
                    best = best.max(start[i]);
                    here
                }).collect();
            }
            let last = &ms[ms.len() - 1];
            // unknown steps in [i-within, i] make a missing chain unknown, not false (Kleene).
            let mut unk = vec![0usize; len + 1];
            for j in 0..len { unk[j + 1] = unk[j] + usize::from(ms.iter().any(|m| m[j].is_nan())); }
            (0..len).map(|i| {
                if last[i].is_nan() { return f64::NAN; }
                if start[i] >= 0 && i as i64 - start[i] <= *within as i64 { return 1.; }
                if last[i] == 1. && unk[i + 1] - unk[i.saturating_sub(*within)] > 0 { f64::NAN } else { 0. }
            }).collect()
        }
        Node::Setup { setup, trigger, cancel, period_end, when_flat } => {
            // No trade loop here (execution.shadow filter rows, filter exits): the node disarms when it fires instead of on
            // the side's entry/exit, as scan::signals; with no position it is always flat.
            let s = { let (a, b, c) = setup_masks(setup, trigger, cancel.as_deref(), *period_end, fr, others, cache)?; SetupVal::new(a, b, c, *when_flat) };
            (0..len).map(|i| { let v = s.at(i); s.step(i, v, true); truth(v) }).collect()
        }
        Node::Swing { high, rise, fall } => {
            // No trade loop here (scans, execution.shadow filter rows): the swing never resets on an exit
            let s = SwingVal::new(if *high { fr.d.high.clone() } else { fr.d.close.clone() }, fr.d.close.clone(), *rise, *fall);
            s.prime(0);
            (0..len).map(|i| { let v = s.at(i); s.step(i, false); truth(v) }).collect()
        }
    })
}
pub fn compile_with(spec: &Spec, fr: &Frames, others: &Others, cache: &mut Cache) -> Result<Compiled, LabError> {
    let mut c = side(&spec.entry, &spec.exit, &spec.exec, "", fr, others, cache)?;
    if let Some(s) = &spec.short_side {
        let mut o = side(&s.entry, &s.exit, &s.exec, "short_side.", fr, others, cache)?;
        o.exec.sizing = spec.exec.sizing; // one sizing for both sides (optimize changes the spec's)
        c.other = Some(Box::new(o));
    }
    let within = |w: &[(String, String)]| -> Vec<bool> { fr.d.date.iter().map(|t| w.iter().any(|(from, to)| from.as_str() <= t.as_str() && t.as_str() < to.as_str())).collect() };
    match &spec.date_filter {
        Some(d) if d.running.is_none() => {
            date_gate(&mut c, d, &fr.d.date);
            if let Some(o) = c.other.as_deref_mut() { date_gate(o, d, &fr.d.date); }
        }
        Some(d) => c.clip.push(Clip { blocked: within(&d.windows).into_iter().map(|w| w != d.inside).collect(), running: d.running == Some(true),
            why: (if d.inside { "date_filter: window ended" } else { "date_filter: window started" }).into() }),
        None => {}
    }
    for x in &spec.blackouts { c.clip.push(Clip { blocked: within(&x.windows), running: x.running, why: format!("{}: window started", x.name) }); }
    // entry.swing restarts on the first bar of each window the date filter allows entries in (AFL: first bar of a Base 1 window)
    if let Some(d) = &spec.date_filter {
        let ok: Vec<bool> = within(&d.windows).into_iter().map(|w| w == d.inside).collect();
        let start: Vec<bool> = (0..ok.len()).map(|i| ok[i] && (i == 0 || !ok[i - 1])).collect();
        for r in &mut c.entry { if let Val::Swing(s) = &mut r.lhs { s.start = Some(start.clone()); } }
    }
    entry_gates(&mut c, &spec.exec, &fr.d)?;
    if let Some(o) = c.other.as_deref_mut() { entry_gates(o, &spec.exec, &fr.d)?; }
    if let Some(f) = &spec.exec.foreign_filter {
        let (entry, exit) = foreign_filter(f, fr, others)?;
        let name = format!("execution.foreign_filter: {} {} SuperTrend {}×{} / {}×{} {}", f.symbol, match f.tf { Tf::W => "weekly", Tf::M => "monthly", _ => "daily" },
            f.period, f.factor1, f.period, f.factor2, if f.bearish { "bearish" } else { "bullish" });
        let cond = |v: &[bool], label: String| RCond { lhs: Val::Arr(v.iter().map(|&b| if b { 1. } else { 0. }).collect()), op: Op::Gt, rhs: Val::Const(0.5), label };
        // run-level, like the other entry gates: both sides read it
        c.entry.push(cond(&entry, name.clone()));
        if f.exit { c.exit.push(cond(&exit, format!("{name}: exit"))); }
        if let Some(o) = c.other.as_deref_mut() {
            o.entry.push(cond(&entry, name.clone()));
            if f.exit { o.exit.push(cond(&exit, format!("{name}: exit"))); }
        }
    }
    Ok(c)
}
/// The AFL's turnover floor (`Volsig`, RSI_Setup_Entry_Verification_Exploration.afl) for the year of a "YYYY-MM-DD" date.
pub(super) fn turnover_floor(date: &str) -> f64 {
    match date.get(0..4).and_then(|y| y.parse::<i32>().ok()).unwrap_or(0) {
        ..=1999 => 30_000., 2000..=2003 => 50_000., 2004 => 200_000., 2005 => 400_000., 2006 => 600_000., 2007..=2009 => 800_000.,
        2010 => 1_000_000., 2011 => 2_000_000., 2012 => 2_500_000., 2013 => 3_000_000., 2014 => 3_500_000., 2015..=2016 => 4_000_000.,
        2017 => 5_000_000., 2018 => 6_000_000., 2019 => 7_000_000., 2020 => 8_000_000., 2021 => 9_000_000., _ => 10_000_000.,
    }
}
/// The AFL's SuperTrend line before its Ref (EMA Cross_Foreign Filter_SuperTreand_SMA200_Price Drop.afl, STForeignFilter1/2):
/// ATR = the mean of the last `period` true ranges (ATR(1) summed with its Refs), bands Avg ± factor·ATR; from bar `period`
/// the state turns down on a close above the upper and below the lower band while the lower band held flat (the AFL's first
/// branch), up on a close above the previous upper band, down below the previous lower band, else it holds; the lower band
/// ratchets up while up, the upper band down while down. NaN before the ATR exists.
pub(super) fn afl_supertrend(b: &Bars, period: usize, factor: f64, price: u8) -> Vec<f64> {
    let n = b.len();
    let tr: Vec<f64> = (0..n).map(|i| {
        let hl = b.high[i] - b.low[i];
        if i == 0 { hl } else { let pc = b.close[i - 1]; hl.max((b.high[i] - pc).abs()).max((b.low[i] - pc).abs()) }
    }).collect();
    let atr: Vec<f64> = (0..n).map(|i| if i + 1 < period { f64::NAN } else { tr[i + 1 - period..=i].iter().sum::<f64>() / period as f64 }).collect();
    let avg = |i: usize| match price {
        0 => b.open[i], 1 => b.high[i], 2 => b.low[i], 3 => b.close[i], 4 => (b.open[i] + b.close[i]) / 2.,
        5 => (b.high[i] + b.low[i]) / 2., 6 => (b.high[i] + b.low[i] + b.close[i]) / 3., _ => (b.open[i] + b.high[i] + b.low[i] + b.close[i]) / 4.,
    };
    let mut up: Vec<f64> = (0..n).map(|i| avg(i) + atr[i] * factor).collect();
    let mut dn: Vec<f64> = (0..n).map(|i| avg(i) - atr[i] * factor).collect();
    let mut is_up = vec![true; n];
    for i in period.max(2)..n {
        let c = b.close[i];
        is_up[i] = if c > up[i - 1] && c < dn[i - 1] && dn[i - 1] == dn[i - 2] { false }
            else if c > up[i - 1] { true } else if c < dn[i - 1] { false } else { is_up[i - 1] };
        if is_up[i] && is_up[i - 1] { dn[i] = dn[i].max(dn[i - 1]); }
        else if !is_up[i] && !is_up[i - 1] { up[i] = up[i].min(up[i - 1]); }
    }
    (0..n).map(|i| if is_up[i] { dn[i] } else { up[i] }).collect()
}
/// execution.foreign_filter on the traded bars (rules.rs ForeignFilter): (entry gate, exit signal), as the AFL computes them.
fn foreign_filter(f: &ForeignFilter, fr: &Frames, others: &Others) -> Result<(Vec<bool>, Vec<bool>), LabError> {
    let src = others.get(&f.symbol, fr)?;
    let run = &fr.d.date;
    // SetForeign(ticker) with fixup: the symbol on the traded bars; a hole takes the previous close for open, high, low and close
    let on_run = |v: &[f64], fill: bool| -> Result<Vec<f64>, LabError> {
        match others.period {
            Some(tf) => Ok(align_period(run, &src.d.date, v, tf, fill)),
            None => foreign::align(run, &src.d.date, v, foreign::alignment(&others.run, &f.symbol, others.close_fills), fill),
        }
    };
    let close = on_run(&src.d.close, true)?;
    let (mut open, mut high, mut low) = (on_run(&src.d.open, false)?, on_run(&src.d.high, false)?, on_run(&src.d.low, false)?);
    for i in 0..run.len() {
        if open[i].is_nan() || high[i].is_nan() || low[i].is_nan() { (open[i], high[i], low[i]) = (close[i], close[i], close[i]); }
    }
    let rank = |t: Tf| match t { Tf::W => 1, Tf::M => 2, Tf::Q => 3, Tf::Y => 4, _ => 0 };
    if others.period.is_some_and(|p| rank(f.tf) != 0 && rank(f.tf) < rank(p)) {
        return Err(LabError::Unsupported("execution.foreign_filter.tf is shorter than the backtest bars (AmiBroker's TimeFrameSet only compresses)".into()));
    }
    let a = Bars { date: run.clone(), open, high, low, close, ..Default::default() };
    // TimeFrameSet(tf), except Daily, which keeps the backtest's own bars
    let daily = f.tf == Tf::D;
    let comp = resample::resample(&a, if daily { Tf::D } else { f.tf });
    let n = comp.len();
    let bull = |line: Vec<f64>| -> Vec<bool> {
        // ST = Ref(ST, -1); Bull = Close > ST; on W/M the AFL reads one more bar back (Ref(Bull, -1))
        let mut b: Vec<bool> = (0..n).map(|j| j > 0 && comp.close[j] > line[j - 1]).collect();
        if !daily && n > 0 { b.rotate_right(1); b[0] = false; }
        b
    };
    let (c1, c2) = (bull(afl_supertrend(&comp, f.period, f.factor1, f.price)), bull(afl_supertrend(&comp, f.period, f.factor2, f.price)));
    // TimeFrameExpand(…, expandFirst): every traded bar takes its period's value
    let expand = |c: &[bool]| -> Vec<bool> {
        let mut out = vec![false; run.len()];
        let mut start = 0;
        for j in 0..n { for slot in &mut out[start..=comp.end[j]] { *slot = c[j]; } start = comp.end[j] + 1; }
        out
    };
    let (b1, mut b2) = (expand(&c1), expand(&c2));
    // after the expansion the AFL moves the second line's state a traded bar forward (Ref(…, 1)); the last bar has none
    if !daily && !b2.is_empty() { b2.rotate_left(1); *b2.last_mut().unwrap() = false; }
    let entry = (0..run.len()).map(|i| if f.bearish { !b1[i] || !b2[i] } else { b1[i] || b2[i] }).collect();
    // ForeignDoubleFilterExit: bullish IIf(Bull2, NOT Bull2, NOT Bull1) = neither bullish; bearish IIf(NOT Bull2, Bull2, Bull1) = both
    let exit = (0..run.len()).map(|i| if f.bearish { b1[i] && b2[i] } else { !b1[i] && !b2[i] }).collect();
    Ok((entry, exit))
}
/// The floor for a date from the strategy's own table (execution.turnover_floor): the last row at or before its year, the
/// first row before that; no table: the AFL's.
pub(super) fn turnover_floor_in(date: &str, table: Option<&[(i32, f64)]>) -> f64 {
    let Some(t) = table.filter(|t| !t.is_empty()) else { return turnover_floor(date) };
    let year = date.get(0..4).and_then(|y| y.parse::<i32>().ok()).unwrap_or(0);
    t.iter().rev().find(|(from, _)| *from <= year).unwrap_or(&t[0]).1
}
/// The AFL "BACKTEST PARAMETER" buy gates on the signal bar (execution.penny_price, turnover_filter, aux1, aux2): Close >
/// Penny Stock Price, V × C > the year's floor, Aux == 1. A missing value (NaN) fails its gate. DEAD STOCK's last-bar buy
/// block needs no gate: the trade loop takes no new signal on the window's last bar (simulate.rs `if last { break; }`).
fn entry_gates(c: &mut Compiled, x: &Exec, d: &Bars) -> Result<(), LabError> {
    let mut gate = |ok: Vec<bool>, label: String| c.entry.push(RCond { lhs: Val::Arr(ok.into_iter().map(|o| if o { 1. } else { 0. }).collect()), op: Op::Gt, rhs: Val::Const(0.5), label });
    if x.penny_price > 0. { gate(d.close.iter().map(|c| *c > x.penny_price).collect(), format!("execution.penny_price: close above {}", x.penny_price)); }
    if x.turnover_filter {
        let v = d.volume_or_late().ok_or_else(|| LabError::NeedsData("execution.turnover_filter needs volume, which this instrument's data does not carry".into()))?;
        gate((0..d.len()).map(|i| v[i] * d.close[i] > turnover_floor_in(&d.date[i], x.turnover_floor.as_deref())).collect(), "execution.turnover_filter: volume × close above the year's turnover floor".into());
    }
    for k in (0..2).filter(|&k| x.aux[k]) {
        let col = d.aux[k].as_ref().ok_or_else(|| LabError::NeedsData(format!("execution.aux{0} needs the instrument's Aux{0} column, which its data does not carry", k + 1)))?;
        gate(col.iter().map(|v| *v == 1.).collect(), format!("execution.aux{0}: Aux{0} = 1", k + 1));
    }
    Ok(())
}
/// spec.date_filter on one side: the window test joins the entry rules (inside or outside the windows) and, with
/// exit_at_change, being on the wrong side joins the exits: inside, any bar out of the windows (first: date >= to); outside,
/// any bar in a window (first: its first bar). Dates compare as YYYY-MM-DD text.
fn date_gate(c: &mut Compiled, d: &super::rules::DateFilter, dates: &[String]) {
    let inside: Vec<bool> = dates.iter().map(|t| d.windows.iter().any(|(from, to)| from.as_str() <= t.as_str() && t.as_str() < to.as_str())).collect();
    let want = d.inside;
    c.entry.push(RCond { lhs: Val::Arr(inside.iter().map(|&w| if w == want { 1. } else { 0. }).collect()), op: Op::Gt, rhs: Val::Const(0.5),
        label: format!("date_filter: {} the windows", if want { "inside" } else { "outside" }) });
    if d.exit_at_change {
        // every bar on the wrong side, not only the change bar: a position the rule exits could not close there (min_bars,
        // a delayed or limit fill after the window) still leaves on the next bar it may exit
        let wrong: Vec<f64> = inside.iter().map(|&w| if w != want { 1. } else { 0. }).collect();
        c.exit.push(RCond { lhs: Val::Arr(wrong), op: Op::Gt, rhs: Val::Const(0.5),
            label: (if want { "date_filter: window ended" } else { "date_filter: window started" }).into() });
    }
}
fn side(entry: &[Node], exit: &[Node], x: &Exec, pre: &str, fr: &Frames, others: &Others, cache: &mut Cache) -> Result<Compiled, LabError> {
    // execution.shadow: the filter rows gate only the real trades, so the signal (paper) trades leave them out
    let live = |k: usize| !matches!(entry[k], Node::Off(_));
    let signal: Vec<Node> = entry.iter().enumerate()
        .map(|(k, n)| if x.shadow.is_some() && x.filter_rows.contains(&k) && live(k) { Node::Off(Box::new(n.clone())) } else { n.clone() }).collect();
    let mut c = Compiled { entry: list(&signal, &format!("{pre}entry.all"), fr, others, cache)?, exit: list(exit, &format!("{pre}exit.any"), fr, others, cache)?, ..Compiled::new(vec![], vec![]) };
    if let Some(sh) = &x.shadow {
        let mut ok = vec![true; fr.d.len()];
        for &k in x.filter_rows.iter().filter(|&&k| live(k)) {
            for (o, v) in ok.iter_mut().zip(mask_in(&entry[k], fr, others, cache)?) { *o = *o && v == 1.; }
        }
        c.shadow = Some((sh.clone(), ok, x.filter_exits.iter().any(|&k| live(k))));
    }
    for &k in x.filter_exits.iter().filter(|_| x.shadow.is_none()) {
        if matches!(entry[k], Node::Off(_)) { continue; }
        // false, not unknown: a NaN filter value does not exit
        let not: Vec<f64> = mask_in(&entry[k], fr, others, cache)?.into_iter().map(|v| if v.is_nan() { v } else { 1. - v }).collect();
        c.exit.push(RCond { lhs: Val::Arr(not), op: Op::Gt, rhs: Val::Const(0.5), label: format!("{pre}entry.all[{k}]: filter turned false: {}", describe_node(&entry[k])) });
    }
    if x.skip_entry_on_circuit {
        // the AFL's `IIf(UC[i] == 1, 0, 1)` in the buy condition: an entry signal on a circuit-locked bar is ignored
        let (d, n) = (&fr.d, fr.d.len());
        let ok: Vec<f64> = (0..n).map(|i| {
            let locked = i > 0 && if x.short { super::rules::circuit_close(d.close[i - 1], d.close[i], d.low[i], false, x.circuit_real) } else { super::rules::circuit_close(d.close[i - 1], d.close[i], d.high[i], true, x.circuit_real) };
            if locked { 0. } else { 1. }
        }).collect();
        c.entry.push(RCond { lhs: Val::Arr(ok), op: Op::Gt, rhs: Val::Const(0.5), label: format!("{pre}execution.skip_entry_on_circuit: not a circuit close") });
    }
    c.exec = x.clone();
    c.limit_at = x.limit_at.as_ref().map(|o| arr_in(o, fr, others, cache)).transpose()?;
    c.stop_at = x.stop_at.as_ref().map(|o| arr_in(o, fr, others, cache)).transpose()?;
    let later = x.breakeven.iter().flat_map(|b| [Some(b.0), b.1]).chain(x.take_profits.iter().map(|t| Some(t.0)));
    for d in [x.limit, x.stop_loss, x.target, x.trailing, x.stop, x.trail_activate].into_iter().chain(later).flatten() {
        if let Dist::Atr { length, .. } = d {
            if c.atr.contains_key(&length) { continue; }
            let r = SeriesRef { id: "atr".into(), params: [("length".to_string(), length as f64)].into(), tf: Tf::D, out: 0, offset: 0, foreign: Default::default(), formula: None };
            c.atr.insert(length, series(fr, cache, &r)?);
        }
    }
    if x.stop_loss == Some(Dist::Candle) { c.candle = if x.short { fr.d.high.clone() } else { fr.d.low.clone() }; }
    c.dual = x.dual_atr.as_ref().map(|d| dual_bands(d, x.short, fr, cache)).transpose()?;
    c.dline = x.dual_line.as_ref().map(|(a, f)| Ok::<_, LabError>((arr_in(a, fr, others, cache)?, arr_in(f, fr, others, cache)?))).transpose()?;
    Ok(c)
}
/// exit.dual_atr levels: ATR = simple average of the true range (AmiBroker AFL sum of ATR(1) / period, catalogue atr
/// variant 1) on the band's timeframe; a long's stops sit below the price source and its switch band above (a short's mirrored).
fn dual_bands(d: &DualAtr, short: bool, fr: &Frames, cache: &mut Cache) -> Result<DualBands, LabError> {
    let sign = if short { -1. } else { 1. };
    let mut band = |b: &super::rules::AtrBand| -> Result<(Vec<f64>, Vec<f64>), LabError> {
        let atr = SeriesRef { id: "atr".into(), params: [("length".to_string(), b.period as f64), ("variant".to_string(), 1.)].into(), tf: d.tf, out: 0, offset: 0, foreign: Default::default(), formula: None };
        let src = SeriesRef { id: b.price.clone(), params: Default::default(), tf: d.tf, out: 0, offset: 0, foreign: Default::default(), formula: None };
        Ok((series(fr, cache, &atr)?, series(fr, cache, &src)?))
    };
    let ((a1, p1), (a2, p2)) = (band(&d.initial)?, band(&d.favour)?);
    let close = series(fr, cache, &SeriesRef { id: "close".into(), params: Default::default(), tf: d.tf, out: 0, offset: 0, foreign: Default::default(), formula: None })?;
    let (m1, m2) = (d.initial.mult, d.favour.mult);
    let n = fr.d.len();
    let end = if d.tf == Tf::D { vec![false; n] } else { period_ends(&fr.d.date, d.tf) };
    // AmiBroker computes the AFL's daily bands in single precision, step by step; a stop that ties the close to the last digit
    // falls on AmiBroker's side only this way (Book2: MMTC 2020, IOC 2014, KANSAINER 2015). The warm-up stays the f64 one.
    // shortcut: weekly / monthly bands stay f64 (completed-period values); move them too if a W/M parity run shows a tie
    if d.tf == Tf::D {
        let (b1, b2) = (single_band(&fr.d, &d.initial, &a1), single_band(&fr.d, &d.favour, &a2));
        let at = |(p, a): &(Vec<f32>, Vec<f32>), i: usize, s: f64, m: f64| f64::from(p[i] + ((s * m) as f32) * a[i]);
        return Ok(DualBands {
            init: (0..n).map(|i| if a1[i].is_finite() { at(&b1, i, -sign, m1) } else { f64::NAN }).collect(),
            fav: (0..n).map(|i| if a2[i].is_finite() { at(&b2, i, -sign, m2) } else { f64::NAN }).collect(),
            up: (0..n).map(|i| if a2[i].is_finite() { at(&b2, i, sign, m2) } else { f64::NAN }).collect(),
            close, end, end_only: d.period_end_only,
        });
    }
    Ok(DualBands {
        init: (0..n).map(|i| p1[i] - sign * m1 * a1[i]).collect(),
        fav: (0..n).map(|i| p2[i] - sign * m2 * a2[i]).collect(),
        up: (0..n).map(|i| p2[i] + sign * m2 * a2[i]).collect(),
        close, end, end_only: d.period_end_only,
    })
}
/// One Dual ATR band's Avg Val price and ATR in AmiBroker's single precision: true range max(H, C1) − min(L, C1) (bar 0: H − L),
/// the sum of the last `period` added oldest first, ÷ period; the price as the AFL writes it ((High+Low)/2, …). Bars where
/// the f64 ATR (`f64_atr`) is still warming up are NaN.
fn single_band(d: &super::bars::Bars, b: &super::rules::AtrBand, f64_atr: &[f64]) -> (Vec<f32>, Vec<f32>) {
    let f = |v: &[f64]| v.iter().map(|x| *x as f32).collect::<Vec<f32>>();
    let (o, h, l, c) = (f(&d.open), f(&d.high), f(&d.low), f(&d.close));
    let n = c.len();
    let tr: Vec<f32> = (0..n).map(|k| if k == 0 { h[0] - l[0] } else { h[k].max(c[k - 1]) - l[k].min(c[k - 1]) }).collect();
    let p = b.period;
    let atr: Vec<f32> = (0..n).map(|k| if k + 1 < p || !f64_atr[k].is_finite() { f32::NAN } else { tr[k + 1 - p..=k].iter().fold(0f32, |s, x| s + x) / p as f32 }).collect();
    let price: Vec<f32> = (0..n).map(|k| match b.price.as_str() {
        "open" => o[k], "high" => h[k], "low" => l[k], "oc2" => (o[k] + c[k]) / 2., "hl2" => (h[k] + l[k]) / 2.,
        "hlc3" => (h[k] + l[k] + c[k]) / 3., "ohlc4" => (o[k] + h[k] + l[k] + c[k]) / 4., _ => c[k],
    }).collect();
    (price, atr)
}

/// Human-readable condition, recorded as a trade's exit reason, e.g. `rsi(length=2) crosses_above 70`.
pub fn describe(c: &Cond) -> String {
    format!("{} {} {}", operand_text(&c.lhs), op_text(c.op), operand_text(&c.rhs))
}
/// Parameters added to existing ids after the Phase 6/7 master list (cross-platform variants, 2026-10-19). Labels are
/// exit reasons, hashed by pinned.rs and saved with results, so these keys print only when set off their default: a spec
/// written before they existed keeps its exact label. Earlier keys (stoch/trix/percentrank `variant`) always print.
pub const LATE_PARAMS: &[(&str, &str)] = &[
    ("atr", "variant"), ("bb", "source"), ("kc", "basis_type"), ("kc", "source"), ("kc", "range"), ("hv", "days"),
    ("mom", "variant"), ("dpo", "variant"), ("stochrsi", "variant"), ("rsi", "variant"), ("roc", "variant"),
    ("macd", "signal_type"), ("macd", "ma_type"), ("dmi", "variant"), ("efi", "variant"), ("eom", "variant"),
    ("pvo", "exponential"), ("pvo", "points"), ("price_osc", "points"), ("tsf", "horizon"), ("majority_rule", "variant"),
    ("hma", "variant"), ("median", "source"), ("vwap_period", "anchor_date"), ("cdl_kicking_bull", "variant"), ("cdl_kicking_bear", "variant"),
    ("supertrend", "mode"), ("supertrend", "price"),
];
/// The resolved parameters a label or echo shows: all of them except a `LATE_PARAMS` key at its catalogue default.
pub fn shown_params<'a>(id: &str, params: &'a catalogue::Params) -> impl Iterator<Item = (&'a String, &'a f64)> {
    let late: Vec<(&'static str, f64)> = LATE_PARAMS.iter().filter(|(i, _)| *i == id)
        .filter_map(|(_, k)| catalogue::get(id)?.params.iter().find(|p| p.key == *k).map(|p| (p.key, p.default))).collect();
    params.iter().filter(move |(k, v)| !late.iter().any(|&(lk, d)| lk == k.as_str() && d == **v))
}
pub fn operand_text(o: &Operand) -> String {
    match o {
        Operand::Value(x) => format!("{x}"),
        Operand::BarsHeld => "bars_held".into(),
        Operand::SinceEntry(s) => {
            let inner = match (&s.of, &s.when) { _ if s.kind == SinceKind::MonthHold => format!("(day {})", s.days), (Some(o), _) => format!("({})", operand_text(o)), (_, Some(n)) => format!("({})", describe_node(n)), _ => String::new() };
            let mut t = format!("since_entry.{}{inner}", s.kind.key());
            if s.mul != 1. { t = format!("{t} × {}", s.mul); }
            if s.add != 0. { t = format!("{t} {} {}", if s.add < 0. { "-" } else { "+" }, s.add.abs()); }
            t
        }
        Operand::Expr(e) => match &**e {
            Expr::Bin(op, l, r) => format!("{}({}, {})", op.key(), operand_text(l), operand_text(r)),
            Expr::Abs(x) => format!("abs({})", operand_text(x)),
            Expr::Ref(x, n) => format!("ref({}, {n})", operand_text(x)),
            Expr::Win(w, x, n) => format!("{}({}, {n})", w.key(), operand_text(x)),
            Expr::BarsSince(c) => format!("bars_since({})", describe_node(c)),
            Expr::Count(c, n) => format!("count({}, {n})", describe_node(c)),
            Expr::ValueWhen { when, of, nth } => format!("value_when({}, {}, {nth})", describe_node(when), operand_text(of)),
            Expr::Since { when, of, highest } => format!("{}({}, {})", if *highest { "highest_since" } else { "lowest_since" }, describe_node(when), operand_text(of)),
            Expr::Expand(r, mode) => format!("{} expand {}", operand_text(&Operand::Series(r.clone())), mode.key()),
            Expr::Compress { of, tf, agg, offset, expand } => format!("compress({}, {}, {}){} expand {}", operand_text(of), tf.name(), agg.key(), if *offset > 0 { format!("[{offset}]") } else { String::new() }, expand.key()),
        },
        Operand::Series(s) => {
            let mut t = if let Some(f) = &s.formula { super::formula::label(f, &s.params, s.out) } else {
                let p: Vec<String> = shown_params(&s.id, &s.params).map(|(k, v)| format!("{k}={v}")).collect();
                if p.is_empty() { s.id.clone() } else { format!("{}({})", s.id, p.join(",")) }
            };
            if s.out > 0 && s.formula.is_none() { if let Some(d) = catalogue::get(&s.id) { t = format!("{t}.{}", d.outputs[s.out]); } }
            if s.tf != Tf::D { t = format!("{t}@{}", s.tf.name()); }
            if s.offset > 0 { t = format!("{t}[{}]", s.offset); }
            if let Some(vs)=&s.foreign.vs {t=format!("{t} vs {vs}");}
            if let Some(symbol)=&s.foreign.symbol {t=format!("{symbol}:{t}");}
            if s.foreign.fixup {t.push_str(" (fixup previous)");}
            t
        }
    }
}
fn op_text(op: Op) -> &'static str {
    match op { Op::CrossesAbove => "crosses_above", Op::CrossesBelow => "crosses_below", Op::Gt => ">", Op::Lt => "<", Op::Ge => ">=", Op::Le => "<=", Op::Eq => "=", Op::Ne => "!=", Op::Crosses => "crosses" }
}
/// Human-readable node, recorded as an exit reason, e.g. `all(rsi(length=2) < 10, close > 5)`.
pub fn describe_node(n: &Node) -> String {
    // switched-off conditions are not part of the rule the engine runs, so an exit reason does not show them
    let join = |v: &[Node]| v.iter().filter(|c| !matches!(c, Node::Off(_))).map(describe_node).collect::<Vec<_>>().join(", ");
    match n {
        Node::Off(c) => format!("off({})", describe_node(c)),
        Node::Cmp(c) => describe(c),
        Node::Range { x, lo, hi, outside } => format!("{} {} {} and {}", operand_text(x), if *outside { "outside" } else { "between" }, operand_text(lo), operand_text(hi)),
        Node::Trend { x, bars, rising } => format!("{} {} {bars} bars", operand_text(x), if *rising { "rising" } else { "falling" }),
        Node::All(v) => format!("all({})", join(v)),
        Node::Any(v) => format!("any({})", join(v)),
        Node::Not(c) => format!("not({})", describe_node(c)),
        Node::AtLeast { k, of, when } => format!("at_least {k} of {of}({})", describe_node(when)),
        Node::Then { steps, within } => format!("then({}) within {within}", join(steps)),
        Node::Setup { setup, trigger, cancel, period_end, when_flat } => {
            let mut t = format!("setup({}){} then trigger({})", describe_node(setup), if *when_flat { " while flat" } else { "" }, describe_node(trigger));
            if let Some(c) = cancel { t = format!("{t} cancel({})", describe_node(c)); }
            if let Some(tf) = period_end { t = format!("{t} at {} end", if *tf == Tf::W { "week" } else { "month" }); }
            t
        }
        Node::Swing { high, rise, fall } => format!("swing: {} {rise}% above the lowest close, then a close {fall}% below that swing high (resets after each exit)", if *high { "high" } else { "close" }),
    }
}

#[cfg(test)]
mod tests {
    #[test] fn align_period_reads_the_same_period_whatever_its_last_session() {
        use crate::lab::resample::Tf;
        // the run's months end on the 28th / 29th, the other symbol's on the 31st; a missing month is NaN or, with fixup, the last one
        let run: Vec<String> = ["2025-01-28", "2025-02-27", "2025-03-27", "2025-04-29"].map(String::from).to_vec();
        let other: Vec<String> = ["2025-01-31", "2025-02-28", "2025-04-30"].map(String::from).to_vec();
        let v = [1., 2., 4.];
        let a = super::align_period(&run, &other, &v, Tf::M, false);
        assert_eq!((a[0], a[1], a[3]), (1., 2., 4.)); assert!(a[2].is_nan());
        assert_eq!(super::align_period(&run, &other, &v, Tf::M, true), vec![1., 2., 2., 4.]);
    }

    use super::*;
    use crate::lab::catalogue::{all, resolve_params, Params};
    use crate::lab::rules::parse_spec;
    use crate::lab::testdata::{assert_series, close_eq, walk, with_breadth};

    /// Real calendar days (weekends skipped) so W/M grouping matches an exchange calendar.
    pub fn business_days(n: usize, with_volume: bool) -> Bars {
        let mut b = walk(n, 21, with_volume);
        let (mut day, mut k) = (resample::day_number("2021-01-04"), 0); // a Monday
        while k < n {
            if (day + 3).rem_euclid(7) < 5 { b.date[k] = resample::civil(day); k += 1; }
            day += 1;
        }
        b
    }
    fn sref(id: &str, tf: Tf, out: usize, offset: usize) -> SeriesRef {
        let params = catalogue::get(id).map_or(Params::new(), |d| resolve_params(&d, &Params::new()).unwrap());
        SeriesRef { id: id.into(), params, tf, out, offset, foreign: Default::default(), formula: None }
    }

    #[test] fn every_computed_indicator_is_reachable_from_a_rule() {
        for d in all().iter().filter(|d| d.compute.is_some() && !d.needs.derivatives && !d.needs.second_symbol && !d.needs.order_flow && !d.needs.intraday) {
            let out = d.outputs[d.outputs.len() - 1];
            if let Err(e) = crate::lab::testdata::compiles(d.id, out) { panic!("{}.{out}: {} {}", d.id, e.status(), e.message()); }
        }
    }
    #[test] fn listed_entries_refuse_with_their_note() {
        for (id, status) in [("tick_bars", "needs_data"), ("cvd", "needs_data"), ("dividend_yield", "needs_data"),
            ("open_interest", "needs_data"), ("onchain_hash_rate", "needs_data"), ("bollinger_bars", "unsupported"),
            ("fir", "unsupported"), ("visible_avg_price", "unsupported")] {
            let d = catalogue::get(id).unwrap();
            let e = crate::lab::testdata::compiles(id, d.outputs[0]).unwrap_err();
            assert_eq!(e.status(), status, "{id}");
            assert!(e.message().contains(d.note), "{id}: {}", e.message());
        }
        for d in all().iter().filter(|d| d.compute.is_none()) { assert!(crate::lab::testdata::compiles(d.id, d.outputs[0]).is_err(), "{}", d.id); }
    }
    #[test] fn weekly_operand_is_visible_only_after_the_week_closes() {
        let fr = Frames::new(business_days(30, false));
        let w = series(&fr, &mut Cache::new(), &sref("close", Tf::W, 0, 0)).unwrap();
        // 2021-01-04..08 is week 1 (indices 0..4): Mon–Thu see nothing, Friday sees its own weekly close.
        assert!(w[..4].iter().all(|v| v.is_nan()));
        assert_eq!(w[4], fr.d.close[4]);
        // Week 2 Mon–Thu still show week 1; week 2's close appears on its Friday (index 9).
        assert!(w[5..9].iter().all(|v| *v == fr.d.close[4]));
        assert_eq!(w[9], fr.d.close[9]);
    }
    #[test] fn offsets_count_bars_of_their_own_timeframe() {
        let fr = Frames::new(business_days(30, false));
        let w1 = series(&fr, &mut Cache::new(), &sref("close", Tf::W, 0, 1)).unwrap();
        assert!(w1[..9].iter().all(|v| v.is_nan()));
        assert_eq!(w1[9], fr.d.close[4]); // previous week's close, from week 2's Friday
        let d2 = series(&fr, &mut Cache::new(), &sref("close", Tf::D, 0, 2)).unwrap();
        assert_series(&d2[..4], &[f64::NAN, f64::NAN, fr.d.close[0], fr.d.close[1]]);
    }
    #[test] fn signals_never_use_later_bars() {
        // Every catalogue indicator on D, W and M: truncating the data never changes an earlier daily value.
        let full_bars = with_breadth(business_days(420, true));
        let full = Frames::new(full_bars.clone());
        for d in all().iter().filter(|d| d.compute.is_some() && !d.needs.second_symbol && !crate::lab::periods::USES_SESSION_DATES.contains(&d.id)) {
            for tf in [Tf::D, Tf::W, Tf::M, Tf::Q, Tf::Y, Tf::Days(5)] {
                let r = sref(d.id, tf, d.outputs.len() - 1, 0);
                if (d.needs.breadth && tf != Tf::D) || d.needs.derivatives || d.needs.order_flow || d.needs.intraday { assert_eq!(series(&full, &mut Cache::new(), &r).unwrap_err().status(), "needs_data"); continue; }
                let want = series(&full, &mut Cache::new(), &r).unwrap();
                for cut in (60..400usize).step_by(7) {
                    let pre = crate::lab::testdata::cut(&full_bars, cut);
                    let got = series(&Frames::new(pre), &mut Cache::new(), &r).unwrap();
                    // The final bar of the cut may sit inside an unfinished week/month, so only bars before it must match.
                    for i in 0..cut - 1 { assert!(close_eq(got[i], want[i]), "{} {tf:?} bar {i} changes when bars after {cut} exist", d.id); }
                }
            }
        }
    }
    #[test] fn crosses_and_nan_semantics() {
        let c = |op, a: Vec<f64>| RCond { lhs: Val::Arr(a), op, rhs: Val::Const(10.), label: String::new() };
        let up = c(Op::CrossesAbove, vec![9., 10., 11., 12., f64::NAN, 11.]);
        assert_eq!((0..6).map(|i| up.holds(i, None)).collect::<Vec<_>>(), [false, false, true, false, false, false]);
        let down = c(Op::CrossesBelow, vec![11., 10., 9.]);
        assert_eq!((0..3).map(|i| down.holds(i, None)).collect::<Vec<_>>(), [false, false, true]);
        let ge = c(Op::Ge, vec![10., f64::NAN]);
        assert_eq!((ge.holds(0, None), ge.holds(1, None)), (true, false));
        let held = RCond { lhs: Val::Held, op: Op::Ge, rhs: Val::Const(2.), label: String::new() };
        assert_eq!((held.holds(5, None), held.holds(5, Some(At::bar(4))), held.holds(6, Some(At::bar(4)))), (false, false, true));
    }
    #[test] fn needs_volume_is_typed() {
        let fr = Frames::new(business_days(60, false));
        assert_eq!(series(&fr, &mut Cache::new(), &sref("obv", Tf::D, 0, 0)).unwrap_err().status(), "needs_data");
        assert_eq!(series(&fr, &mut Cache::new(), &sref("volume", Tf::W, 0, 0)).unwrap_err().status(), "needs_data");
    }
    #[test] fn cache_reuses_runs_and_stays_bounded() {
        let fr = Frames::new(business_days(60, false));
        let mut cache = Cache::new();
        series(&fr, &mut cache, &sref("macd", Tf::D, 0, 0)).unwrap();
        series(&fr, &mut cache, &sref("macd", Tf::D, 1, 0)).unwrap();
        assert_eq!(cache.len(), 1);
        for n in 1..=100 { let mut r = sref("sma", Tf::D, 0, 0); r.params.insert("length".into(), n as f64); series(&fr, &mut cache, &r).unwrap(); }
        assert!(cache.len() <= CACHE_CAP);
    }
    #[test] fn every_indicator_at_parameter_bounds_never_panics() {
        for bars in [with_breadth(business_days(3, true)), with_breadth(business_days(300, true))] {
            let fr = Frames::new(bars);
            for d in all().iter().filter(|d| d.compute.is_some() && !d.needs.second_symbol) {
                let picks: [fn(&catalogue::ParamSpec) -> f64; 2] = [|p| p.min, |p| p.max];
                for pick in picks {
                    let params: Params = d.params.iter().map(|p| (p.key.to_string(), pick(p))).collect();
                    for tf in [Tf::D, Tf::W, Tf::M, Tf::Q, Tf::Y, Tf::Days(5)] {
                        let r = SeriesRef { id: d.id.into(), params: params.clone(), tf, out: 0, offset: 0, foreign: Default::default(), formula: None };
                        if (d.needs.breadth && tf != Tf::D) || d.needs.derivatives || d.needs.order_flow || d.needs.intraday { assert_eq!(series(&fr, &mut Cache::new(), &r).unwrap_err().status(), "needs_data"); continue; }
                        assert_eq!(series(&fr, &mut Cache::new(), &r).unwrap().len(), fr.d.len(), "{} {tf:?}", d.id);
                    }
                }
            }
        }
    }
    #[test] fn one_cache_across_instruments_never_leaks_values() {
        let (a, b) = (Frames::new(walk(300, 1, true)), Frames::new(walk(300, 2, true)));
        let r = sref("sma", Tf::D, 0, 0);
        let mut shared = Cache::new();
        let (ya, yb) = (series(&a, &mut shared, &r).unwrap(), series(&b, &mut shared, &r).unwrap());
        assert_series(&ya, &series(&a, &mut Cache::new(), &r).unwrap());
        assert_series(&yb, &series(&b, &mut Cache::new(), &r).unwrap());
        assert!(ya.iter().zip(&yb).any(|(x, y)| !close_eq(*x, *y)));
    }
    #[test] fn out_of_range_output_is_invalid_not_a_panic() {
        let fr = Frames::new(business_days(60, false));
        let e = series(&fr, &mut Cache::new(), &sref("sma", Tf::D, 5, 0)).unwrap_err();
        assert_eq!(e.status(), "invalid");
    }
    #[test] fn compile_labels_conditions() {
        let spec = parse_spec(r#"{"v":1,"entry":{"all":[{"lhs":{"s":"macd","out":"signal","tf":"W","offset":1},"op":"<","rhs":{"value":0}}]},"exit":{"any":[{"lhs":{"s":"bars_held"},"op":">=","rhs":{"value":3}}]}}"#).unwrap();
        let c = compile(&spec, &Frames::new(business_days(60, false)), &mut Cache::new()).unwrap();
        assert_eq!(c.entry[0].label, "entry.all[0]: macd(fast=12,signal=9,slow=26).signal@W[1] < 0");
        assert_eq!(c.exit[0].label, "exit.any[0]: bars_held >= 3");
    }
    #[test] fn late_params_print_only_off_default() {
        for (id, key) in super::LATE_PARAMS { assert!(catalogue::get(id).is_some_and(|d| d.params.iter().any(|p| p.key == *key)), "{id}.{key} not in the catalogue"); }
        let text = |p: &str| { let s = parse_spec(&format!(r#"{{"v":1,"entry":{{"all":[{{"lhs":{{"s":"macd","p":{{{p}}}}},"op":"<","rhs":{{"value":0}}}}]}},"exit":{{"any":[{{"lhs":{{"s":"bars_held"}},"op":">=","rhs":{{"value":3}}}}]}}}}"#)).unwrap(); describe(s.entry[0].cmp().unwrap()) };
        assert_eq!(text(r#""signal_type":0"#), "macd(fast=12,signal=9,slow=26) < 0");
        assert_eq!(text(r#""signal_type":1,"ma_type":2"#), "macd(fast=12,ma_type=2,signal=9,signal_type=1,slow=26) < 0");
    }

    // ---- Phase 7: nodes (spec §4.2)
    fn node(t: &str) -> Node {
        parse_spec(&format!(r#"{{"v":1,"entry":{{"all":[{t}]}},"exit":{{"any":[{{"lhs":{{"s":"bars_held"}},"op":">=","rhs":{{"value":1}}}}]}}}}"#)).unwrap().entry.remove(0)
    }
    #[test] fn nodes_use_three_valued_logic() {
        let (fr, x) = (Frames::new(crate::lab::testdata::closes(&[1., 2., 3., 2., 4., 5., 6.])), f64::NAN);
        let m = |t: &str| mask(&node(t), &fr, &mut Cache::new()).unwrap();
        let up = r#"{"lhs":{"s":"close"},"op":">","rhs":{"s":"close","offset":1}}"#;
        let big = r#"{"lhs":{"s":"close"},"op":">","rhs":{"value":3}}"#;
        let small = r#"{"lhs":{"s":"close"},"op":"<","rhs":{"value":2}}"#;
        assert_series(&m(up), &[x, 1., 1., 0., 1., 1., 1.]);
        assert_series(&m(&format!(r#"{{"not":{up}}}"#)), &[x, 0., 0., 1., 0., 0., 0.]);
        assert_series(&m(&format!(r#"{{"all":[{up},{big}]}}"#)), &[0., 0., 0., 0., 1., 1., 1.]); // a false child decides
        assert_series(&m(&format!(r#"{{"any":[{up},{small}]}}"#)), &[1., 1., 1., 0., 1., 1., 1.]); // a true child decides
        assert_series(&m(&format!(r#"{{"any":[{up},{big}]}}"#)), &[x, 1., 1., 0., 1., 1., 1.]); // otherwise unknown stays unknown
        assert_series(&m(r#"{"lhs":{"s":"close"},"op":"between","lo":{"value":2},"hi":{"value":4}}"#), &[0., 1., 1., 1., 1., 0., 0.]);
        assert_series(&m(r#"{"lhs":{"s":"close"},"op":"outside","lo":{"value":2},"hi":{"value":4}}"#), &[1., 0., 0., 0., 0., 1., 1.]);
        assert_series(&m(r#"{"lhs":{"s":"close"},"op":"rising","bars":2}"#), &[x, x, 1., 0., 0., 1., 1.]);
        assert_series(&m(r#"{"lhs":{"s":"close"},"op":"falling","bars":1}"#), &[x, 0., 0., 1., 0., 0., 0.]);
        assert_series(&m(&format!(r#"{{"at_least":2,"of":3,"when":{up}}}"#)), &[x, x, 1., 1., 1., 1., 1.]);
        assert_series(&m(&format!(r#"{{"at_least":3,"of":3,"when":{up}}}"#)), &[x, x, x, 0., 0., 0., 1.]); // bar 2 holds one unknown that could still make three
        assert_series(&m(r#"{"lhs":{"s":"close"},"op":"=","rhs":{"value":2}}"#), &[0., 1., 0., 1., 0., 0., 0.]);
        assert_series(&m(r#"{"lhs":{"s":"close"},"op":"!=","rhs":{"value":2}}"#), &[1., 0., 1., 0., 1., 1., 1.]);
        assert_series(&m(r#"{"lhs":{"s":"close"},"op":"crosses","rhs":{"value":2.5}}"#), &[x, 0., 1., 1., 1., 0., 0.]);
        // the same comparison at the top of a rule list (v1 path) treats unknown as false
        let top = RCond { lhs: Val::Arr(m(up)), op: Op::Gt, rhs: Val::Const(0.5), label: String::new() };
        assert!(!top.holds(0, None) && top.holds(1, None));
    }
    #[test] fn sequences_need_steps_in_order_within_the_span() {
        let fr = Frames::new(crate::lab::testdata::closes(&[1., 3., 3., 3., 5., 1., 5., 3., 5.]));
        let (a, b) = (r#"{"lhs":{"s":"close"},"op":"<","rhs":{"value":2}}"#, r#"{"lhs":{"s":"close"},"op":">","rhs":{"value":4}}"#);
        let m = |steps: &str, within: usize| mask(&node(&format!(r#"{{"then":[{steps}],"within":{within}}}"#)), &fr, &mut Cache::new()).unwrap();
        // A on bars 0 and 5, B on 4, 6 and 8: B counts when an A came strictly earlier and at most `within` bars before
        assert_series(&m(&format!("{a},{b}"), 4), &[0., 0., 0., 0., 1., 0., 1., 0., 1.]);
        assert_series(&m(&format!("{a},{b}"), 3), &[0., 0., 0., 0., 0., 0., 1., 0., 1.]);
        assert_series(&m(&format!("{a},{b},{a}"), 6), &[0., 0., 0., 0., 0., 1., 0., 0., 0.]);
        // one bar is never two steps
        let same = Frames::new(crate::lab::testdata::closes(&[5., 5.]));
        assert_series(&mask(&node(&format!(r#"{{"then":[{b},{b}],"within":5}}"#)), &same, &mut Cache::new()).unwrap(), &[0., 1.]);
    }
    #[test] fn counting_nodes_stay_unknown_through_warm_up() {
        let fr = Frames::new(business_days(300, false));
        let c = r#"{"lhs":{"s":"close"},"op":">","rhs":{"s":"sma","p":{"length":200}}}"#;
        let m = |t: &str| mask(&node(t), &fr, &mut Cache::new()).unwrap();
        let base = m(c);
        let (al, th) = (m(&format!(r#"{{"at_least":1,"of":1,"when":{c}}}"#)), m(&format!(r#"{{"then":[{c},{{"lhs":{{"s":"close"}},"op":">","rhs":{{"value":0}}}}],"within":3}}"#)));
        let (nal, nth) = (m(&format!(r#"{{"not":{{"at_least":1,"of":1,"when":{c}}}}}"#)), m(&format!(r#"{{"not":{{"then":[{c},{{"lhs":{{"s":"close"}},"op":">","rhs":{{"value":0}}}}],"within":3}}}}"#)));
        for i in 0..199 { assert!(base[i].is_nan() && al[i].is_nan() && th[i].is_nan() && nal[i].is_nan() && nth[i].is_nan(), "bar {i} must be unknown in warm-up"); }
        // after warm-up (and the sequence span) the answers are the plain true/false ones
        assert!(base[210..].iter().any(|v| *v == 1.) && base[210..].iter().any(|v| *v == 0.), "vacuous");
        for i in 210..300 { assert_eq!(al[i], base[i], "at_least bar {i}"); assert_eq!(th[i], truth((1..=3).any(|d| base[i - d] == 1.)), "then bar {i}"); assert_eq!(nal[i], 1. - base[i]); assert_eq!(nth[i], 1. - th[i]); }
        // a known true still decides while other bars of the window are unknown
        let fr2 = Frames::new(crate::lab::testdata::closes(&[1., 2., 3., 2., 4.]));
        let up = r#"{"lhs":{"s":"close"},"op":">","rhs":{"s":"close","offset":1}}"#;
        assert_series(&mask(&node(&format!(r#"{{"at_least":1,"of":2,"when":{up}}}"#)), &fr2, &mut Cache::new()).unwrap(), &[f64::NAN, 1., 1., 1., 1.]);
    }
    #[test] fn unknown_bounds_and_windows_stay_unknown() {
        let fr = Frames::new(business_days(300, false));
        let m = |t: &str| mask(&node(t), &fr, &mut Cache::new()).unwrap();
        let r = m(r#"{"lhs":{"s":"close"},"op":"between","lo":{"s":"sma","p":{"length":200}},"hi":{"value":1e9}}"#);
        let o = m(r#"{"lhs":{"s":"close"},"op":"outside","lo":{"value":0},"hi":{"s":"sma","p":{"length":200}}}"#);
        assert!(r[..199].iter().all(|v| v.is_nan()) && o[..199].iter().all(|v| v.is_nan()) && r[199..].iter().all(|v| !v.is_nan()));
        let t = m(r#"{"lhs":{"s":"sma","p":{"length":200}},"op":"rising","bars":3}"#);
        assert!(t[..202].iter().all(|v| v.is_nan()) && !t[202].is_nan());
    }
    #[test] fn nodes_never_use_later_bars() {
        let full = business_days(420, true);
        let spec = parse_spec(r#"{"v":1,"entry":{"all":[
            {"any":[{"not":{"lhs":{"s":"close"},"op":"crosses","rhs":{"s":"sma","p":{"length":10},"tf":"W"}}},{"lhs":{"s":"rsi"},"op":"=","rhs":{"value":50}}]},
            {"lhs":{"s":"close"},"op":"between","lo":{"s":"bb","out":"lower"},"hi":{"s":"bb","out":"upper"}},
            {"lhs":{"s":"close"},"op":"rising","bars":3},
            {"at_least":3,"of":7,"when":{"lhs":{"s":"close"},"op":">","rhs":{"s":"open"}}},
            {"then":[{"lhs":{"s":"rsi"},"op":"<","rhs":{"value":40}},{"lhs":{"s":"rsi"},"op":">","rhs":{"value":60}}],"within":12}]},
            "exit":{"any":[{"lhs":{"s":"bars_held"},"op":">=","rhs":{"value":5}}]}}"#).unwrap();
        for n in &spec.entry {
            let want = mask(n, &Frames::new(full.clone()), &mut Cache::new()).unwrap();
            assert!(want.iter().any(|v| *v == 1.) && want.iter().any(|v| *v == 0.), "{}: vacuous", describe_node(n));
            for cut in (60..400usize).step_by(7) {
                let got = mask(n, &Frames::new(crate::lab::testdata::cut(&full, cut)), &mut Cache::new()).unwrap();
                // W/M frames publish the still-open period's value on the cut bar itself, so only those items skip the last bar.
                let upto = if describe_node(n).contains('@') { cut - 1 } else { cut };
                for i in 0..upto { assert!(close_eq(got[i], want[i]), "{} bar {i} changes when bars after {cut} exist", describe_node(n)); }
            }
        }
    }
    #[test] fn groups_compile_with_readable_labels_and_v1_comparisons_keep_theirs() {
        let spec = parse_spec(r#"{"v":1,"entry":{"all":[{"lhs":{"s":"close"},"op":">","rhs":{"value":1}},{"any":[{"lhs":{"s":"close"},"op":"<","rhs":{"value":5}},{"not":{"lhs":{"s":"close"},"op":"crosses","rhs":{"s":"open"}}}]}]},
            "exit":{"any":[{"at_least":2,"of":3,"when":{"lhs":{"s":"close"},"op":"falling","bars":1}},{"lhs":{"s":"bars_held"},"op":">=","rhs":{"value":3}}]}}"#).unwrap();
        let c = compile(&spec, &Frames::new(business_days(60, false)), &mut Cache::new()).unwrap();
        assert_eq!(c.entry[0].label, "entry.all[0]: close > 1");
        assert!(matches!(c.entry[0].lhs, Val::Arr(_)) && c.entry[0].op == Op::Gt);
        assert_eq!(c.entry[1].label, "entry.all[1]: any(close < 5, not(close crosses open))");
        assert_eq!(c.exit[0].label, "exit.any[0]: at_least 2 of 3(close falling 1 bars)");
        assert!(matches!(c.exit[1].lhs, Val::Held));
    }

    // ---- Phase 7: expressions (spec §4.1)
    #[test] fn expressions_compute_on_daily_bars() {
        let fr = Frames::new(crate::lab::testdata::closes(&[1., 2., 3., 2., 4.]));
        let x = f64::NAN;
        let e = |t: &str| { let Node::Cmp(c) = node(&format!(r#"{{"lhs":{t},"op":">","rhs":{{"value":0}}}}"#)) else { panic!() }; arr(&c.lhs, &fr, &mut Cache::new()).unwrap() };
        assert_series(&e(r#"{"add":[{"s":"close"},{"value":1}]}"#), &[2., 3., 4., 3., 5.]);
        assert_series(&e(r#"{"mul":[{"s":"close"},{"s":"close"}]}"#), &[1., 4., 9., 4., 16.]);
        assert_series(&e(r#"{"div":[{"s":"close"},{"sub":[{"s":"close"},{"value":2}]}]}"#), &[-1., x, 3., x, 2.]); // division by zero is no value
        assert_series(&e(r#"{"pct":[{"s":"close"},{"ref":{"s":"close"},"bars":1}]}"#), &[x, 100., 50., -100. / 3., 100.]);
        assert_series(&e(r#"{"abs":{"sub":[{"s":"close"},{"value":3}]}}"#), &[2., 1., 0., 1., 1.]);
        assert_series(&e(r#"{"min":[{"s":"close"},{"value":2.5}]}"#), &[1., 2., 2.5, 2., 2.5]);
        assert_series(&e(r#"{"max":[{"s":"close"},{"value":2.5}]}"#), &[2.5, 2.5, 3., 2.5, 4.]);
        assert_series(&e(r#"{"sum":{"s":"close"},"bars":3}"#), &[x, x, 6., 7., 9.]);
        assert_series(&e(r#"{"avg":{"s":"close"},"bars":3}"#), &[x, x, 2., 7. / 3., 3.]);
        assert_series(&e(r#"{"highest":{"s":"close"},"bars":2}"#), &[x, 2., 3., 3., 4.]);
        assert_series(&e(r#"{"lowest":{"s":"close"},"bars":2}"#), &[x, 1., 2., 2., 2.]);
        assert_series(&e(r#"{"change":{"s":"close"},"bars":2}"#), &[x, x, 2., 0., 1.]);
        assert_series(&e(r#"{"sum":{"ref":{"s":"close"},"bars":1},"bars":2}"#), &[x, x, 3., 5., 5.]); // a NaN inside the window gives NaN
    }
    #[test] fn expressions_never_use_later_bars() {
        let full = business_days(420, true);
        for t in [r#"{"pct":[{"s":"close"},{"s":"sma","p":{"length":4},"tf":"W"}]}"#, r#"{"sum":{"s":"rsi","p":{"length":2}},"bars":3}"#,
                  r#"{"highest":{"sub":[{"s":"high"},{"s":"low"}]},"bars":10}"#, r#"{"change":{"s":"close","tf":"M"},"bars":1}"#,
                  r#"{"div":[{"abs":{"change":{"s":"close"},"bars":5}},{"ref":{"s":"atr"},"bars":1}]}"#] {
            let Node::Cmp(c) = node(&format!(r#"{{"lhs":{t},"op":">","rhs":{{"value":0}}}}"#)) else { panic!() };
            let want = arr(&c.lhs, &Frames::new(full.clone()), &mut Cache::new()).unwrap();
            assert!(want.iter().filter(|v| v.is_finite()).count() > 300, "{t}: vacuous");
            for cut in (60..400usize).step_by(7) {
                let got = arr(&c.lhs, &Frames::new(crate::lab::testdata::cut(&full, cut)), &mut Cache::new()).unwrap();
                let upto = if t.contains(r#""tf""#) { cut - 1 } else { cut };
                for i in 0..upto { assert!(close_eq(got[i], want[i]), "{t} bar {i} changes when bars after {cut} exist"); }
            }
        }
    }

    // ---- Phase 7: state operands (spec §4.1)
    #[test] fn state_operands_follow_amibroker_definitions() {
        let fr = Frames::new(crate::lab::testdata::closes(&[1., 3., 2., 5., 4., 6., 1.]));
        let x = f64::NAN;
        let up = r#"{"lhs":{"s":"close"},"op":">","rhs":{"s":"close","offset":1}}"#; // unknown, 1, 0, 1, 0, 1, 0
        let e = |t: &str| { let Node::Cmp(c) = node(&format!(r#"{{"lhs":{t},"op":">","rhs":{{"value":0}}}}"#)) else { panic!() }; arr(&c.lhs, &fr, &mut Cache::new()).unwrap() };
        assert_series(&e(&format!(r#"{{"bars_since":{up}}}"#)), &[x, 0., 1., 0., 1., 0., 1.]);
        assert_series(&e(&format!(r#"{{"value_when":{up},"of":{{"s":"close"}}}}"#)), &[x, 3., 3., 5., 5., 6., 6.]);
        assert_series(&e(&format!(r#"{{"value_when":{up},"of":{{"s":"close"}},"nth":2}}"#)), &[x, x, x, 3., 3., 5., 5.]);
        assert_series(&e(&format!(r#"{{"highest_since":{up},"of":{{"s":"close"}}}}"#)), &[x, 3., 3., 5., 5., 6., 6.]);
        assert_series(&e(&format!(r#"{{"lowest_since":{up},"of":{{"s":"close"}}}}"#)), &[x, 3., 2., 5., 4., 6., 1.]);
        assert_series(&e(&format!(r#"{{"count":{up},"bars":3}}"#)), &[x, x, x, 2., 1., 2., 1.]); // bar 2's window holds the unknown bar 0 (Kleene)
    }
    #[test] fn state_operands_never_use_later_bars() {
        let full = business_days(420, true);
        let rsi_low = r#"{"lhs":{"s":"rsi","p":{"length":2}},"op":"<","rhs":{"value":20}}"#;
        for t in [format!(r#"{{"bars_since":{rsi_low}}}"#), format!(r#"{{"value_when":{rsi_low},"of":{{"s":"low"}},"nth":2}}"#),
                  format!(r#"{{"highest_since":{rsi_low},"of":{{"s":"high"}}}}"#), format!(r#"{{"lowest_since":{{"lhs":{{"s":"close"}},"op":">","rhs":{{"s":"sma","p":{{"length":4}},"tf":"W"}}}},"of":{{"s":"close"}}}}"#),
                  format!(r#"{{"count":{rsi_low},"bars":10}}"#)] {
            let Node::Cmp(c) = node(&format!(r#"{{"lhs":{t},"op":">","rhs":{{"value":0}}}}"#)) else { panic!() };
            let want = arr(&c.lhs, &Frames::new(full.clone()), &mut Cache::new()).unwrap();
            assert!(want.iter().filter(|v| v.is_finite()).count() > 300, "{t}: vacuous");
            for cut in (60..400usize).step_by(7) {
                let got = arr(&c.lhs, &Frames::new(crate::lab::testdata::cut(&full, cut)), &mut Cache::new()).unwrap();
                // only W/M items may differ on the cut bar itself (the still-open period's value)
                let upto = if t.contains(r#""tf""#) { cut - 1 } else { cut };
                for i in 0..upto { assert!(close_eq(got[i], want[i]), "{t} bar {i} changes when bars after {cut} exist"); }
            }
        }
    }
    #[test] fn state_operands_stay_unknown_through_warm_up() {
        let fr = Frames::new(business_days(300, false));
        let c = r#"{"lhs":{"s":"close"},"op":">","rhs":{"s":"sma","p":{"length":200}}}"#;
        let base = mask(&node(c), &fr, &mut Cache::new()).unwrap();
        assert!(base[210..].iter().any(|v| *v == 1.) && base[210..].iter().any(|v| *v == 0.), "vacuous");
        for t in [format!(r#"{{"bars_since":{c}}}"#), format!(r#"{{"count":{c},"bars":1}}"#), format!(r#"{{"value_when":{c},"of":{{"s":"close"}}}}"#),
                  format!(r#"{{"highest_since":{c},"of":{{"s":"close"}}}}"#), format!(r#"{{"lowest_since":{c},"of":{{"s":"close"}}}}"#)] {
            // `x >= 0` is true whenever x is known, so its `not` is false when known and unknown only while x is unknown
            let n = mask(&node(&format!(r#"{{"not":{{"lhs":{t},"op":">=","rhs":{{"value":0}}}}}}"#)), &fr, &mut Cache::new()).unwrap();
            for i in 0..199 { assert!(n[i].is_nan(), "{t}: bar {i} must be unknown in warm-up"); }
        }
        // after warm-up count(c, 1) is the plain truth of c
        let Node::Cmp(k) = node(&format!(r#"{{"lhs":{{"count":{c},"bars":1}},"op":">","rhs":{{"value":0}}}}"#)) else { panic!() };
        let k = arr(&k.lhs, &fr, &mut Cache::new()).unwrap();
        for i in 199..300 { assert_eq!(k[i], base[i], "count bar {i}"); }
        // an unknown bar after the latest true makes the answer unknown; one before it does not
        let fr = Frames::new(crate::lab::testdata::closes(&[3., 1., f64::NAN, 1., 4., 1.]));
        let (x, big) = (f64::NAN, r#"{"lhs":{"s":"close"},"op":">","rhs":{"value":2}}"#); // 1, 0, unknown, 0, 1, 0
        let e = |t: &str| { let Node::Cmp(c) = node(&format!(r#"{{"lhs":{t},"op":">","rhs":{{"value":0}}}}"#)) else { panic!() }; arr(&c.lhs, &fr, &mut Cache::new()).unwrap() };
        assert_series(&e(&format!(r#"{{"bars_since":{big}}}"#)), &[0., 1., x, x, 0., 1.]);
        assert_series(&e(&format!(r#"{{"count":{big},"bars":2}}"#)), &[x, 1., x, x, 1., 1.]);
        assert_series(&e(&format!(r#"{{"value_when":{big},"of":{{"s":"close"}}}}"#)), &[3., 3., x, x, 4., 4.]);
        assert_series(&e(&format!(r#"{{"value_when":{big},"of":{{"s":"close"}},"nth":2}}"#)), &[x, x, x, x, x, x]); // bar 2 might have been the 2nd-latest
        assert_series(&e(&format!(r#"{{"highest_since":{big},"of":{{"s":"close"}}}}"#)), &[3., 3., x, x, 4., 4.]);
        assert_series(&e(&format!(r#"{{"lowest_since":{big},"of":{{"s":"close"}}}}"#)), &[3., 1., x, x, 4., 1.]);
        // a missing `of` since the start bar is unknown too (division by zero where close = 1)
        let fr = Frames::new(crate::lab::testdata::closes(&[3., 2., 1., 2., 3., 2.]));
        let e = |t: &str| { let Node::Cmp(c) = node(&format!(r#"{{"lhs":{t},"op":">","rhs":{{"value":0}}}}"#)) else { panic!() }; arr(&c.lhs, &fr, &mut Cache::new()).unwrap() };
        let (hi, of) = (r#"{"lhs":{"s":"close"},"op":">","rhs":{"value":2.5}}"#, r#"{"div":[{"s":"close"},{"sub":[{"s":"close"},{"value":1}]}]}"#); // 1, 0, 0, 0, 1, 0 / 1.5, 2, -, 2, 1.5, 2
        assert_series(&e(&format!(r#"{{"highest_since":{hi},"of":{of}}}"#)), &[1.5, 2., x, x, 1.5, 2.]);
        assert_series(&e(&format!(r#"{{"lowest_since":{hi},"of":{of}}}"#)), &[1.5, 1.5, x, x, 1.5, 1.5]);
        assert_series(&e(&format!(r#"{{"highest_since":{{"lhs":{{"s":"close"}},"op":"<","rhs":{{"value":1.5}}}},"of":{of}}}"#)), &[x, x, x, x, x, x]); // the start bar's own `of` is missing
    }
    #[test] fn the_amibroker_bars_since_time_exit_is_expressible() {
        // hbqts_entry_id1's book exit counts bars since the latest (repeating) buy signal; the lab can now say so.
        let spec = parse_spec(r#"{"v":1,"entry":{"all":[{"lhs":{"s":"sma","p":{"length":3}},"op":">","rhs":{"s":"sma","p":{"length":16}}}]},
            "exit":{"any":[{"lhs":{"bars_since":{"lhs":{"s":"sma","p":{"length":3}},"op":">","rhs":{"s":"sma","p":{"length":16}}}},"op":">=","rhs":{"value":6}}]},"execution":{"fill":"close"}}"#).unwrap();
        let c = compile(&spec, &Frames::new(business_days(200, false)), &mut Cache::new()).unwrap();
        assert_eq!(c.exit[0].label, "exit.any[0]: bars_since(sma(length=3) > sma(length=16)) >= 6");
    }

    // ---- Phase 7: AmiBroker TimeFrame semantics (spec §5.1)
    fn operand_of(t: &str) -> Operand { let Node::Cmp(c) = node(&format!(r#"{{"lhs":{t},"op":">","rhs":{{"value":0}}}}"#)) else { panic!() }; c.lhs }
    #[test] fn each_expand_mode_is_causal_and_placed_like_amibroker() {
        let fr = Frames::new(business_days(30, false)); // 2021-01-04 is a Monday: weeks are daily 0-4, 5-9, …
        let x = f64::NAN;
        let v = |t: &str| arr(&operand_of(t), &fr, &mut Cache::new()).unwrap();
        let (c, o) = (&fr.d.close, &fr.d.open);
        // last (the default, = v1): week 1's close from its Friday (4) until week 2's Friday (9)
        assert_series(&v(r#"{"s":"close","tf":"W"}"#)[..10], &[x, x, x, x, c[4], c[4], c[4], c[4], c[4], c[9]]);
        // point: only on each week's last day
        assert_series(&v(r#"{"s":"close","tf":"W","expand":"point"}"#)[..10], &[x, x, x, x, c[4], x, x, x, x, c[9]]);
        // first + offset 1: the previous completed week from Monday (TradingView expr[1] with lookahead_on)
        assert_series(&v(r#"{"s":"close","tf":"W","offset":1,"expand":"first"}"#)[..10], &[x, x, x, x, x, c[4], c[4], c[4], c[4], c[4]]);
        // first on the open: the week's own open from Monday
        assert_series(&v(r#"{"s":"open","tf":"W","expand":"first"}"#)[..7], &[o[0], o[0], o[0], o[0], o[0], o[5], o[5]]);
        // compress: the week's highest close at its Friday (last), and the week's first close from Monday (first)
        let hi = c[..5].iter().copied().fold(f64::MIN, f64::max);
        assert_series(&v(r#"{"compress":{"s":"close"},"tf":"W","mode":"high"}"#)[..6], &[x, x, x, x, hi, hi]);
        assert_series(&v(r#"{"compress":{"s":"close"},"tf":"W","mode":"first","expand":"first"}"#)[..6], &[c[0], c[0], c[0], c[0], c[0], c[5]]);
    }
    #[test] fn lookahead_expand_first_is_refused_with_a_note() {
        for (t, status, needle) in [
            (r#"{"s":"close","tf":"W","expand":"first"}"#, "unsupported", "expandFirst would show the period's final value"),
            (r#"{"s":"high","tf":"M","expand":"first"}"#, "unsupported", "lookahead"),
            (r#"{"compress":{"s":"close"},"tf":"W","mode":"high","expand":"first"}"#, "unsupported", "lookahead"),
            (r#"{"s":"close","expand":"point"}"#, "invalid", "expand applies to W, M, Q, Y and nD"),
            (r#"{"s":"close","tf":"W","expand":"later"}"#, "invalid", "expand must be last, first or point"),
            (r#"{"compress":{"s":"close"},"tf":"D"}"#, "invalid", "tf must be one of W, M, Q, Y or nD"),
            (r#"{"s":"close","tf":"1D"}"#, "invalid", "tf must be D, W, M, Q, Y or nD (2D to 63D)"),
        ] {
            let e = parse_spec(&format!(r#"{{"v":1,"entry":{{"all":[{{"lhs":{t},"op":">","rhs":{{"value":0}}}}]}},"exit":{{"any":[{{"lhs":{{"s":"bars_held"}},"op":">=","rhs":{{"value":1}}}}]}}}}"#)).unwrap_err();
            assert_eq!(e.status(), status, "{t}");
            assert!(e.message().contains(needle), "{needle:?} not in {:?}", e.message());
        }
    }
    #[test] fn a_quarter_close_is_invisible_until_the_quarters_last_session() {
        let fr = Frames::new(business_days(200, false)); // from 2021-01-04; Q1 ends 2021-03-31
        let q = series(&fr, &mut Cache::new(), &sref("close", Tf::Q, 0, 0)).unwrap();
        let last_q1 = fr.d.date.iter().rposition(|d| d.as_str() <= "2021-03-31").unwrap();
        assert!(q[..last_q1].iter().all(|v| v.is_nan()));
        assert!(q[last_q1..last_q1 + 20].iter().all(|v| *v == fr.d.close[last_q1]));
    }
    #[test] fn expand_modes_and_compress_never_use_later_bars() {
        let full = business_days(420, true);
        for t in [r#"{"s":"close","tf":"W","expand":"point"}"#, r#"{"s":"rsi","tf":"M","offset":1,"expand":"first"}"#, r#"{"s":"open","tf":"Q","expand":"first"}"#,
                  r#"{"s":"sma","p":{"length":3},"tf":"5D"}"#, r#"{"compress":{"s":"rsi","p":{"length":2}},"tf":"W","mode":"low"}"#,
                  r#"{"compress":{"s":"volume"},"tf":"M","mode":"sum","offset":1,"expand":"first"}"#, r#"{"s":"close","tf":"Y","offset":1,"expand":"first"}"#,
                  r#"{"s":"close","tf":"Q","expand":"point"}"#, r#"{"s":"close","tf":"Y","expand":"point"}"#, r#"{"s":"rsi","tf":"5D","expand":"point"}"#,
                  r#"{"compress":{"s":"close"},"tf":"Q","mode":"high"}"#, r#"{"compress":{"s":"high"},"tf":"Y","mode":"high","expand":"point"}"#,
                  r#"{"compress":{"s":"volume"},"tf":"5D","mode":"sum"}"#, r#"{"compress":{"s":"volume"},"tf":"Q","mode":"sum","expand":"point"}"#,
                  r#"{"s":"close","tf":"5D","offset":1,"expand":"first"}"#] {
            let o = operand_of(t);
            let want = arr(&o, &Frames::new(full.clone()), &mut Cache::new()).unwrap();
            assert!(want.iter().any(|v| v.is_finite()), "{t}: vacuous");
            for cut in (60..400usize).step_by(7) {
                let got = arr(&o, &Frames::new(crate::lab::testdata::cut(&full, cut)), &mut Cache::new()).unwrap();
                // expand first shows only values complete by the period's first bar, so even the cut bar must match;
                // last/point may show the still-open period's value on the cut bar itself
                let upto = if t.contains(r#""expand":"first""#) { cut } else { cut - 1 };
                for i in 0..upto { assert!(close_eq(got[i], want[i]), "{t} bar {i} changes when bars after {cut} exist"); }
            }
        }
    }
}

#[cfg(test)]
mod foreign_resolver_tests {
    use super::*;
    use super::tests::business_days;
    fn sref(id:&str,tf:Tf,out:usize,offset:usize)->SeriesRef { let params=catalogue::get(id).map_or(Default::default(),|d|catalogue::resolve_params(&d,&Default::default()).unwrap()); SeriesRef{id:id.into(),params,tf,out,offset,foreign:Default::default(),formula:None} }
    use crate::lab::rules::{parse_spec,Foreign};
    use crate::lab::testdata::{assert_series,close_eq};
    fn others(run:&str,close_fills:bool,list:Vec<(&str,Bars)>)->Others {Others{run:run.into(),close_fills,frames:std::sync::Arc::new(list.into_iter().map(|(t,b)|(t.into(),Frames::new(b))).collect()),period:None}}
    fn reference(id:&str,symbol:Option<&str>,vs:Option<&str>,fixup:bool)->SeriesRef {SeriesRef{foreign:Foreign{symbol:symbol.map(Into::into),vs:vs.map(Into::into),fixup},..sref(id,Tf::D,0,0)}}
    fn operand(text:&str)->Operand {parse_spec(&format!(r#"{{"v":1,"entry":{{"all":[{{"lhs":{text},"op":">","rhs":{{"value":0}}}}]}},"exit":{{"any":[{{"lhs":{{"s":"bars_held"}},"op":">=","rhs":{{"value":3}}}}]}}}}"#)).unwrap().entry[0].cmp().unwrap().lhs.clone()}
    fn remove(b:&mut Bars,i:usize) {for v in [&mut b.open,&mut b.high,&mut b.low,&mut b.close]{v.remove(i);}b.date.remove(i);b.end=(0..b.len()).collect();if let Some(v)=&mut b.volume{v.remove(i);}}
    #[test] fn own_calendar_offsets_expand_and_fixup_run_before_alignment() {
        let run=business_days(90,true);let mut source=business_days(90,true);for v in [&mut source.open,&mut source.high,&mut source.low,&mut source.close]{for p in v{*p*=10.;}}remove(&mut source,20);
        let fr=Frames::new(run);let o=others("SPY",false,vec![("SPX",source.clone())]);
        let got=series_in(&fr,&o,&mut Cache::new(),&reference("close",Some("SPX"),None,false)).unwrap();assert!(got[20].is_nan());assert_eq!(got[21],source.close[20]);
        let got=series_in(&fr,&o,&mut Cache::new(),&reference("close",Some("SPX"),None,true)).unwrap();assert_eq!(got[20],source.close[19]);
        for tf in ["W","M","Q","Y","5D"] {for expand in ["last","point","first"] {
            let text=format!(r#"{{"s":"close","symbol":"SPX","tf":"{tf}","offset":1,"expand":"{expand}"}}"#);let local=text.replace(r#""symbol":"SPX","#,"");
            let expected=operand_values(&Frames::new(source.clone()),&Others::default(),&mut Cache::new(),&operand(&local)).unwrap();
            let expected=crate::lab::foreign::align(&fr.d.date,&source.date,&expected,crate::lab::foreign::Align::SameDate,false).unwrap();
            assert_series(&operand_values(&fr,&o,&mut Cache::new(),&operand(&text)).unwrap(),&expected);
        }}
    }
    #[test] fn sparse_nan_and_warmup_are_not_filled_by_fixup() {
        let run=business_days(90,true);let mut source=business_days(90,true);remove(&mut source,20);let source_fr=Frames::new(source.clone());let o=others("SPY",false,vec![("SPX",source.clone())]);let fr=Frames::new(run);
        for id in ["sma","fractals"] {
            let raw=series(&source_fr,&mut Cache::new(),&sref(id,Tf::D,0,0)).unwrap();let expected=crate::lab::foreign::align(&fr.d.date,&source.date,&raw,crate::lab::foreign::Align::SameDate,true).unwrap();
            let got=series_in(&fr,&o,&mut Cache::new(),&reference(id,Some("SPX"),None,true)).unwrap();assert_series(&got,&expected);
            assert!(got.iter().any(|v|v.is_nan()));
        }
    }
    #[test] fn cache_identity_covers_interior_source_data_and_paired_inputs() {
        let a=business_days(100,false);let mut b=a.clone();b.close[40]*=1.2;b.high[40]=b.high[40].max(b.close[40]);
        let (fa,fb)=(Frames::new(a.clone()),Frames::new(b.clone()));let mut cache=Cache::new();let r=sref("sma",Tf::D,0,0);
        let x=series(&fa,&mut cache,&r).unwrap();let y=series(&fb,&mut cache,&r).unwrap();assert!(!close_eq(x[40],y[40]));assert_series(&y,&series(&fb,&mut Cache::new(),&r).unwrap());
        let oa=others("R",false,vec![("B",a)]);let ob=others("R",false,vec![("B",b)]);let r=reference("ratio",None,Some("B"),false);
        let x=series_in(&fa,&oa,&mut cache,&r).unwrap();let y=series_in(&fa,&ob,&mut cache,&r).unwrap();assert!(!close_eq(x[40],y[40]));
        let n=cache.len();series_in(&fa,&ob,&mut cache,&r).unwrap();assert_eq!(cache.len(),n,"same paired inputs reuse their raw computation");
    }
    #[test] fn paired_cache_separates_session_availability_policy() {
        let fr=Frames::new(business_days(40,false));let o=others("SPY",false,vec![("CBOE VIX",business_days(40,false))]);
        let later=Others{close_fills:true,run:o.run.clone(),frames:o.frames.clone(),period:None};let r=reference("ratio",None,Some("CBOE VIX"),false);let mut cache=Cache::new();
        let same=series_in(&fr,&o,&mut cache,&r).unwrap();let prior=series_in(&fr,&later,&mut cache,&r).unwrap();assert_eq!(same[0],1.);assert!(prior[0].is_nan());assert_series(&prior,&series_in(&fr,&later,&mut Cache::new(),&r).unwrap());
    }
    #[test] fn self_references_and_pair_base_vs_use_the_right_frames() {
        let a=business_days(80,false);let mut b=a.clone();for v in [&mut b.open,&mut b.high,&mut b.low,&mut b.close]{for p in v{*p*=2.;}}
        let fr=Frames::new(a.clone());let o=others("A",false,vec![("B",b)]);let mut cache=Cache::new();
        assert_series(&series_in(&fr,&o,&mut cache,&reference("close",Some("A"),None,false)).unwrap(),&a.close);
        let self_pair=series_in(&fr,&o,&mut cache,&reference("ratio",None,Some("A"),false)).unwrap();assert!(self_pair.iter().all(|v|*v==1.));
        let other=series_in(&fr,&o,&mut cache,&reference("ratio",Some("B"),Some("A"),false)).unwrap();assert!(other.iter().all(|v|*v==2.));
    }
    #[test] fn every_recursive_location_and_both_order_levels_receive_context() {
        let mut a=business_days(40,false);let mut b=a.clone();for v in [&mut a.open,&mut a.high,&mut a.low,&mut a.close]{v.fill(100.);}for v in [&mut b.open,&mut b.high,&mut b.low,&mut b.close]{v.fill(40.);}
        let fr=Frames::new(business_days(40,false));let o=others("R",false,vec![("A",a),("B",b)]);
        let spec=parse_spec(r#"{"v":1,"direction":"both","entry":{"all":[{"all":[{"not":{"lhs":{"s":"close","symbol":"A"},"op":"<","rhs":{"value":50}}},{"lhs":{"count":{"lhs":{"s":"close","symbol":"A"},"op":">","rhs":{"value":50}},"bars":2},"op":">","rhs":{"value":1}}]}],"limit":{"at":{"add":[{"s":"close","symbol":"A"},{"value":1}]}}},"exit":{"any":[]},"short_side":{"entry":{"all":[{"lhs":{"value_when":{"lhs":{"s":"close","symbol":"A"},"op":">","rhs":{"value":0}},"of":{"s":"close","symbol":"B"}},"op":">","rhs":{"value":0}}],"stop":{"at":{"s":"close","symbol":"B","tf":"W","offset":1,"expand":"first"}}},"exit":{"any":[]}}}"#).unwrap();
        let c=compile_with(&spec,&fr,&o,&mut Cache::new()).unwrap();assert!(c.entry[0].holds(3,None));assert_eq!(c.limit_at.as_ref().unwrap()[3],101.);assert_eq!(c.other.as_ref().unwrap().stop_at.as_ref().unwrap()[10],40.);
        assert!(compile(&spec,&fr,&mut Cache::new()).err().unwrap().message().contains("not loaded"));
    }
    #[test] fn future_foreign_prices_do_not_change_earlier_values() {
        let run=business_days(100,false);let source=business_days(100,false);let fr=Frames::new(run);let o=others("R",false,vec![("X",source.clone())]);
        for text in [r#"{"s":"rsi","symbol":"X","p":{"length":2}}"#,r#"{"s":"close","symbol":"X","tf":"W","offset":1,"expand":"first"}"#,r#"{"sum":{"s":"close","symbol":"X"},"bars":3}"#,r#"{"compress":{"s":"close","symbol":"X"},"tf":"5D","mode":"last"}"#] {
            let operand=operand(text);let want=operand_values(&fr,&o,&mut Cache::new(),&operand).unwrap();
            let mut alt=source.clone();for v in [&mut alt.open,&mut alt.high,&mut alt.low,&mut alt.close]{for p in &mut v[51..]{*p*=1.3;}}
            let got=operand_values(&fr,&others("R",false,vec![("X",alt)]),&mut Cache::new(),&operand).unwrap();assert_series(&got[..=50],&want[..=50]);
        }
    }
}

/// AmiBroker "Pad and align all data to reference symbol": the instrument's bars on the reference's calendar, inside the
/// instrument's own first..last dates (no bar before its first is invented). A reference day the instrument lacks repeats the
/// latest earlier close (O=H=L=C, volume 0 where the instrument has volume); a day the reference lacks is dropped. Returns
/// the bars, each bar's source row (None: padded) and the padded / dropped counts.
pub fn pad_align(rows: &[crate::Row], reference: &[crate::Row]) -> (Vec<crate::Row>, Vec<Option<usize>>, usize, usize) {
    let (Some(first), Some(last)) = (rows.first(), rows.last()) else { return (vec![], vec![], 0, 0) };
    let (mut out, mut src) = (Vec::new(), Vec::new());
    for d in reference.iter().map(|r| r.date.as_str()).filter(|d| *d >= first.date.as_str() && *d <= last.date.as_str()) {
        let k = rows.partition_point(|r| r.date.as_str() <= d) - 1; // d >= the first date, so k is a row on or before d
        let p = &rows[k];
        if p.date == d { out.push(p.clone()); src.push(Some(k)); }
        else { out.push(crate::Row { date: d.into(), open: p.close, high: p.close, low: p.close, volume: p.volume.map(|_| 0.), ..p.clone() }); src.push(None); }
    }
    let padded = src.iter().filter(|s| s.is_none()).count();
    let dropped = rows.len() - (src.len() - padded);
    (out, src, padded, dropped)
}

#[cfg(test)]
mod pad_align_tests {
    fn row(d: &str, c: f64) -> crate::Row { crate::Row { ticker: "X".into(), date: d.into(), open: c - 1., high: c + 1., low: c - 2., close: c, volume: Some(100.) } }
    #[test] fn pads_missing_reference_days_with_the_previous_close_and_drops_extra_days() {
        let rows = [row("2024-01-02", 10.), row("2024-01-03", 11.), row("2024-01-06", 12.), row("2024-01-08", 13.)];
        let reference = [row("2024-01-01", 0.), row("2024-01-02", 0.), row("2024-01-04", 0.), row("2024-01-05", 0.), row("2024-01-08", 0.), row("2024-01-09", 0.)];
        let (out, src, padded, dropped) = super::pad_align(&rows, &reference);
        assert_eq!(out.iter().map(|r| r.date.as_str()).collect::<Vec<_>>(), ["2024-01-02", "2024-01-04", "2024-01-05", "2024-01-08"], "within the instrument's own range");
        assert_eq!(src, [Some(0), None, None, Some(3)]);
        assert_eq!((padded, dropped), (2, 2)); // 01-03 and 01-06 are not reference days
        let p = &out[1];
        assert_eq!((p.open, p.high, p.low, p.close, p.volume), (11., 11., 11., 11., Some(0.)), "the latest earlier close, a dropped day's included");
        assert_eq!((out[0].open, out[3].close), (9., 13.), "real bars are untouched");
        let no_volume: Vec<_> = rows.iter().map(|r| crate::Row { volume: None, ..r.clone() }).collect();
        assert_eq!(super::pad_align(&no_volume, &reference).0[1].volume, None);
        assert_eq!(super::pad_align(&rows, &rows).0.len(), 4, "the same calendar is unchanged");
    }
}

#[cfg(test)]
mod formula_tests {
    use super::*;
    use crate::lab::rules::parse_spec;
    use crate::lab::testdata::{close_eq, walk};
    const EMA_X: &str = "Fast = Param(\"Fast\", 9, 2, 50, 1)\nSlow = Param(\"Slow\", 21, 5, 100, 1)\nPlot(EMA(C, Fast) - EMA(C, Slow), \"Osc\")\nPlot(Cross(EMA(C, Fast), EMA(C, Slow)), \"Up\")";
    fn spec(entry: &str) -> Spec {
        parse_spec(&format!(r#"{{"v":1,"entry":{{"all":[{entry}]}},"exit":{{"any":[{{"lhs":{{"s":"bars_held"}},"op":">=","rhs":{{"value":5}}}}]}}}}"#)).unwrap()
    }
    fn formula(extra: &str) -> String { format!(r#"{{"formula":"{}","name":"My Momentum"{extra}}}"#, crate::lab::json::esc(EMA_X)) }
    fn trades(s: &Spec, bars: &Bars) -> Vec<String> {
        let c = compile(s, &Frames::new(bars.clone()), &mut Cache::new()).unwrap();
        crate::lab::simulate::simulate(&c, bars, 0, bars.len() - 1).iter().map(|t| format!("{t:?}")).collect()
    }
    #[test] fn a_formula_rule_trades_like_the_equivalent_built_in_rule() {
        let bars = walk(600, 13, true);
        let built = spec(r#"{"lhs":{"s":"ema","p":{"length":12}},"op":"crosses_above","rhs":{"s":"ema","p":{"length":30}}}"#);
        let by_cross = spec(&format!(r#"{{"lhs":{},"op":">","rhs":{{"value":0.5}}}}"#, formula(r#","p":{"Fast":12,"Slow":30},"out":"Up""#)));
        let by_osc = spec(&format!(r#"{{"lhs":{},"op":"crosses_above","rhs":{{"value":0}}}}"#, formula(r#","p":{"Fast":12,"Slow":30}"#)));
        let want = trades(&built, &bars);
        assert!(want.len() > 3, "the test needs trades");
        assert_eq!(trades(&by_cross, &bars), want);
        assert_eq!(trades(&by_osc, &bars), want);
        assert_eq!(describe_node(&by_cross.entry[0]), "My Momentum(Fast=12,Slow=30).Up > 0.5");
        assert_eq!(describe_node(&spec(&format!(r#"{{"lhs":{},"op":">","rhs":{{"value":0}}}}"#, formula(r#","tf":"W","offset":1"#))).entry[0]), "My Momentum.Osc@W[1] > 0");
    }
    #[test] fn formula_operands_resample_offset_and_stay_causal() {
        let full = super::tests::business_days(400, true);
        let s = spec(&format!(r#"{{"lhs":{},"op":">","rhs":{{"value":0}}}}"#, formula(r#","tf":"W","offset":1"#)));
        let Node::Cmp(c) = &s.entry[0] else { panic!() };
        let want = operand_values(&Frames::new(full.clone()), &Others::default(), &mut Cache::new(), &c.lhs).unwrap();
        assert!(want.iter().filter(|v| v.is_finite()).count() > 200);
        for cut in (100..400).step_by(23) {
            let got = operand_values(&Frames::new(crate::lab::testdata::cut(&full, cut)), &Others::default(), &mut Cache::new(), &c.lhs).unwrap();
            for i in 0..cut - 1 { assert!(close_eq(got[i], want[i]), "bar {i} changes when bars after {cut} exist"); }
        }
    }
    #[test] fn formula_cache_is_keyed_by_text_not_name() {
        let fr = Frames::new(walk(100, 3, false));
        let a = spec(r#"{"lhs":{"formula":"Plot(C, \"X\")","name":"Same"},"op":">","rhs":{"value":0}}"#);
        let b = spec(r#"{"lhs":{"formula":"Plot(-C, \"X\")","name":"Same"},"op":">","rhs":{"value":0}}"#);
        let mut cache = Cache::new();
        let val = |s: &Spec, cache: &mut Cache| operand_values(&fr, &Others::default(), cache, &s.entry[0].cmp().unwrap().lhs).unwrap();
        let (x, y) = (val(&a, &mut cache), val(&b, &mut cache));
        assert_eq!(x[5], -y[5]);
    }
    #[test] fn formula_run_errors_keep_their_position_and_type() {
        let s = spec(r#"{"lhs":{"formula":"x = 1\nPlot(V, \"X\")"},"op":">","rhs":{"value":0}}"#);
        let e = compile(&s, &Frames::new(walk(50, 1, false)), &mut Cache::new()).err().unwrap();
        assert_eq!((e.status(), e.message()), ("needs_data", "line 2, col 6: volume: volume is missing on some admitted bars of this instrument"));
    }
}

#[cfg(test)]
mod rmq_tests {
    use super::Rmq;
    #[test] fn range_table_matches_a_scan_and_skips_nan() {
        let v: Vec<f64> = (0..37).map(|i| if i % 7 == 3 { f64::NAN } else { ((i * 17 % 23) as f64) - 11. }).collect();
        let (hi, lo) = (Rmq::new(&v, true), Rmq::new(&v, false));
        for l in 0..v.len() { for r in l..v.len() {
            let w: Vec<f64> = v[l..=r].iter().copied().filter(|x| !x.is_nan()).collect();
            let (mx, mn) = (w.iter().copied().fold(f64::NAN, f64::max), w.iter().copied().fold(f64::NAN, f64::min));
            assert!(hi.query(l, r) == mx || (mx.is_nan() && hi.query(l, r).is_nan()), "{l}..{r}");
            assert!(lo.query(l, r) == mn || (mn.is_nan() && lo.query(l, r).is_nan()), "{l}..{r}");
        } }
        assert!(Rmq::new(&[f64::NAN, f64::NAN], true).query(0, 1).is_nan());
    }
}

#[cfg(test)]
mod label_stability_tests {
    #[test] fn supertrend_labels_omit_the_default_mode() {
        // saved exit reasons from before the AmiBroker AFL mode existed keep their exact text
        let p: super::catalogue::Params = [("atr_length".to_string(), 10.), ("factor".to_string(), 3.), ("mode".to_string(), 0.)].into();
        assert_eq!(super::shown_params("supertrend", &p).map(|(k, _)| k.as_str()).collect::<Vec<_>>(), ["atr_length", "factor"]);
        let p: super::catalogue::Params = [("atr_length".to_string(), 10.), ("factor".to_string(), 3.), ("mode".to_string(), 1.)].into();
        assert_eq!(super::shown_params("supertrend", &p).count(), 3);
    }
}
