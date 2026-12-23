//! Single-instrument simulation (spec §4, Customize §5). One position at a time; book-format `connors::Trade`s so
//! trade_validation, equity and stats are reused read-only.
//! Order of events on bar i (Phase 7 spec §6.2–§6.3), one or two sides (`direction: both`):
//! (1) at the open a pending (possibly delayed) exit of the current position fills, then a pending market entry, then,
//! while flat, resting limit / stop / stop-limit orders (one per side; two touched on one bar fill nothing);
//! (2) inside the bar, events gapped at the open first, then, by `execution.intrabar`: `stop_first` (default) takes the
//! adverse events (the protective level: tightest of stop-loss, armed trailing, breakeven; a reversal stop / stop-limit)
//! nearest the open first, then the favourable events (take-profits, target, a reversal limit) nearest the open first;
//! `ohlc_path` takes the same groups in the order of the O→H→L or O→L→H path;
//! (3) at the close, rule exits (after min_bars) fill at this close or set a next-open exit, then the other side's
//! entry reverses / exits / is ignored, then entries fill at this close, set a next-open order or rest an order.
//! With `execution.prices` / `delays` (AmiBroker trade prices) a delayed market order whose field is not the open fills at
//! that field after step (3)'s rule exits, as at the close: exit first, then the entry, then a scale-in leg; a position
//! opened there is checked by price exits from the next bar.
use super::bars::Bars;
use super::resample::period_key;
use super::rules::{After, Dist, Fill, LegPrice, Opposite, Px, Sizing};
use super::series::{At, Compiled, RCond, Val};
use crate::connors::{Leg, Trade};

struct Pos {
    e: usize, sig: usize, px: f64, kind: &'static str, stop: f64, target: f64, best: f64, limit_bar: bool,
    /// trailing arms once the best price reaches `arm` (NaN: always armed); breakeven moves the stop to `be` once the best
    /// price reaches `be_after` (NaN: no breakeven); take-profits (level, fraction, filled); scale-out pieces filled so far.
    arm: f64, be_after: f64, be: f64, tps: Vec<(f64, f64, bool)>, out: Vec<(usize, f64, f64)>,
    /// first leg's weight, the full-position weight `base` scale-in legs multiply, later legs, and the last leg's bar and price
    w: f64, base: f64, adds: Vec<Leg>, last: (usize, f64),
    /// exit.dual_atr state (None until the position's first bar is evaluated)
    dual: Option<DualState>,
    /// exit.dual_line state: (favour line active, last bar evaluated)
    dline: Option<(bool, usize)>,
}
/// exit.dual_atr levels after bar `upto`, signed by the trade direction (a short's levels negated) so both directions
/// ratchet the same way: stops up, the switch band down; `favour` once a close cleared the switch band and the initial stop.
#[derive(Clone, Copy, Debug)]
struct DualState { init: f64, fav: f64, up: f64, favour: bool, upto: usize }
impl DualState {
    /// The levels a position entered on bar e starts from (shared with the Explore report so it shows the level tested).
    fn start(a: &super::series::DualBands, e: usize, d: f64) -> Self { DualState { init: d * a.init[e], fav: d * a.fav[e], up: d * a.up[e], favour: false, upto: e } }
}
/// Advance the open position's exit.dual_atr state through bar i; true when bar i's (period) close is beyond the previous bar's
/// active stop (initial, or favour after the switch). Never on the entry bar; NaN levels (ATR warm-up) never exit.
fn dual_step(c: &Compiled, p: &mut Pos, i: usize, d: f64) -> bool {
    let Some(a) = c.dual.as_ref() else { return false };
    let e = p.e;
    let st = p.dual.get_or_insert(DualState::start(a, e, d));
    let mut hit = false;
    while st.upto < i {
        let k = st.upto + 1;
        let close = d * a.close[k];
        // AFL "Dual ATR_Modified" (16-11-2026, long and short): Flag = 1 once the close clears both the previous bar's switch
        // band and its initial stop (a NaN stop never switches)
        // compared in AmiBroker's single precision: a close that equals the stop (MMTC 01-09-2020 18.55, IOC 20-03-2014
        // 42.1867) is not below it there, though the double-precision stop is a hair above the close
        // shortcut: only the Dual ATR tests use f32; other rule comparisons stay f64 until a tie shows up in a parity run
        let (gt, lt) = (|x: f64, y: f64| (x as f32) > (y as f32), |x: f64, y: f64| (x as f32) < (y as f32));
        if !st.favour && gt(close, st.up) && gt(close, st.init) { st.favour = true; }
        hit = (if st.favour { lt(close, st.fav) } else { lt(close, st.init) }) && (!a.end_only || a.end[k]);
        // f64::max/min skip a NaN operand, so a level starts once its ATR is known
        st.init = st.init.max(d * a.init[k]);
        st.fav = st.fav.max(d * a.fav[k]);
        st.up = st.up.min(d * a.up[k]);
        st.upto = k;
    }
    hit
}
/// Advance the open position's exit.dual_line state through bar i; true when bar i's close is beyond the active line (the
/// initial line, or the favour line once a close cleared it). Never on the entry bar; a NaN line never exits.
fn dline_step(c: &Compiled, b: &Bars, p: &mut Pos, i: usize, d: f64) -> bool {
    let Some((init, fav)) = c.dline.as_ref() else { return false };
    let st = p.dline.get_or_insert((false, p.e));
    let mut hit = false;
    while st.1 < i {
        let k = st.1 + 1;
        let (close, a, f) = (d * b.close[k], d * init[k], d * fav[k]);
        if !st.0 && close > f { st.0 = true; }
        hit = if st.0 { close < f } else { close < a };
        st.1 = k;
    }
    hit
}
impl Pos {
    /// Levels are fixed from the entry price and ATR at `sig`, the bar whose close produced the order.
    fn open(c: &Compiled, i: usize, px: f64, sig: usize, kind: &'static str, d: f64) -> Pos {
        let lvl = |x: Option<Dist>, side: f64| x.map_or(f64::NAN, |x| c.round_at(i, px + side * d * c.dist_at(x, px, sig, i)));
        let x = &c.exec;
        let stop = lvl(x.stop_loss, -1.);
        // unit-mode size: a fraction of one unit (money mode re-sizes in lab/ledger.rs); 0 = cannot size (risk without a stop level)
        let base = match x.sizing {
            Sizing::PctEquity(p) => p / 100.,
            Sizing::RiskPct(r) => { let risk = d * (px - stop) / px * 100.; if risk > 0. { (r / risk).min(1.) } else { 0. } }
            Sizing::Full | Sizing::Units(_) | Sizing::Value(_) => 1.,
        };
        let w = base * x.scale_in.as_ref().map_or(1., |s| s.legs[0]);
        Pos { e: i, sig, px, kind, stop, target: lvl(x.target, 1.), best: px, limit_bar: kind == "limit", w, base, adds: vec![], last: (i, px),
              arm: lvl(x.trail_activate, 1.), be_after: lvl(x.breakeven.map(|b| b.0), 1.),
              be: x.breakeven.map_or(f64::NAN, |b| b.1.map_or(px, |p| c.round_at(i, px + d * c.dist_at(p, px, sig, i)))),
              tps: x.take_profits.iter().map(|&(t, size)| (lvl(Some(t), 1.), size, false)).collect(), out: vec![], dual: None, dline: None }
    }
    /// The trade, with the scale-out ledger when take-profits filled: pieces plus the final exit, exit_px their weighted average.
    fn trade(&self, x: usize, px: f64, reason: String, signal_i: usize, d: f64) -> Trade {
        let (exit_px, exits) = if self.out.is_empty() { (px, vec![]) } else {
            let mut v = self.out.clone();
            v.push((x, px, 1. - self.out.iter().map(|e| e.2).sum::<f64>()));
            (v.iter().map(|e| e.1 * e.2).sum(), v)
        };
        let legs = std::iter::once(Leg { i: self.e, px: self.px, w: self.w }).chain(self.adds.iter().map(|l| Leg { i: l.i, px: l.px, w: l.w })).collect();
        Trade { dir: d, legs, exit_i: x, exit_px, reason, entry_kind: self.kind, signal_i, open: false, exits }
    }
    fn add(&mut self, i: usize, px: f64, w: f64) { self.adds.push(Leg { i, px, w }); self.last = (i, px); }
    /// Stop-loss, trailing, breakeven and target levels on bar i (NaN: none or not armed). Trailing and breakeven come from the
    /// best price through the previous bar and ATR at the previous close: known before bar i opens.
    fn levels(&self, c: &Compiled, i: usize, d: f64) -> [f64; 4] {
        let armed = |at: f64| !at.is_nan() && d * (self.best - at) >= 0.;
        let trail = c.exec.trailing.filter(|_| self.arm.is_nan() || armed(self.arm)).map_or(f64::NAN, |t| match t {
            // x % of the open profit below the peak (mirror for shorts); no level while the best price shows no profit
            Dist::ProfitPct(x) if d * (self.best - self.px) > 0. => c.round_at(i, self.best - x / 100. * (self.best - self.px)),
            Dist::ProfitPct(_) => f64::NAN,
            _ => c.round_at(i, self.best - d * c.dist_at(t, self.best, i - 1, i)),
        });
        let be = if armed(self.be_after) { c.round_at(i,self.be) } else { f64::NAN };
        [c.round_at(i,self.stop), trail, be, c.round_at(i,self.target)]
    }
    /// Whether stops are checked on bar i: on the entry bar only with "Activate stops immediately" (today's default) and same-bar exits allowed.
    fn live(&self, c: &Compiled, i: usize) -> bool { self.e < i || (c.exec.stops_immediately && c.exec.same_bar) }
    /// AmiBroker ExitAtStop 0 ("exit at trade price only"): stops tested on bar i's trade price `pv` alone (max loss, then profit
    /// target, then trailing); the caller exits at that price on bar i (stops are not delayed). `nbar_due`: an N-bar stop with priority takes this bar.
    fn trade_price_stop(&self, c: &Compiled, i: usize, d: f64, pv: f64, nbar_due: bool) -> Option<&'static str> {
        if !self.live(c, i) || nbar_due { return None; }
        let ([sl, tr, _, tg], m) = (self.levels(c, i, d), c.exec.exit_at_stop);
        [(sl, -1., 0, "exit.stop_loss"), (tg, 1., 1, "exit.target"), (tr, -1., 2, "exit.trailing")].into_iter()
            .find(|&(l, side, k, _)| m[k] == 0 && side * d * (pv - l) >= 0.).map(|x| x.3)
    }
    /// Stop-loss / breakeven / trailing / take-profits / target and a resting reversal order `rev` (fill price, adverse
    /// side) inside bar i (a close-fill entry is never checked on its own bar). Partial take-profit fills go to `out`.
    /// ExitAtStop 0 stops are left to `trade_price_stop`; an ExitAtStop 2 stop reached here exits on the next bar (`Hit::Next`).
    fn price_exit(&mut self, c: &Compiled, b: &Bars, i: usize, d: f64, rev: Option<(f64, bool)>, nbar_due: bool) -> Option<Hit> {
        let (on, m) = (self.live(c, i) && !nbar_due, c.exec.exit_at_stop);
        let [sl, trail, be, target] = if on { self.levels(c, i, d) } else { [f64::NAN; 4] };
        let intraday = |l: f64, k: usize| if m[k] == 0 { f64::NAN } else { l };
        // the protective level is the tightest of stop-loss, trailing and breakeven (ties keep the earlier name)
        let (stop, why) = [(intraday(sl, 0), "exit.stop_loss"), (intraday(trail, 2), "exit.trailing"), (be, "exit.breakeven")].into_iter()
            .filter(|(l, _)| !l.is_nan()).fold((f64::NAN, ""), |a, (l, w)| if a.0.is_nan() || d * (l - a.0) > 0. { (l, w) } else { a });
        let target = intraday(target, 1);
        let hit = |px: f64, why: &str, note: &str| match why { "exit.stop_loss" if m[0] == 2 => Hit::Next(format!("{why}{note}")), "exit.target" if m[1] == 2 => Hit::Next(format!("{why}{note}")),
            "exit.trailing" if m[2] == 2 => Hit::Next(format!("{why}{note}")), _ => Hit::Exit(px, format!("{why}{note}")) };
        let (o, adverse, favour) = (b.open[i], if d > 0. { b.low[i] } else { b.high[i] }, if d > 0. { b.high[i] } else { b.low[i] });
        // the path starts at the open: levels gapped through fill there (protective, adverse reversal, take-profits, target, limit reversal)
        if self.e < i {
            if d * (o - stop) <= 0. { return Some(hit(o, why, " (gap at the open)")); }
            if rev.is_some_and(|(px, adv)| adv && px == o) { return Some(Hit::Reverse); }
            if on { self.take(i, |l| d * (o - l) >= 0., Some(o)); }
            if d * (o - target) >= 0. { return Some(hit(o, "exit.target", " (gap at the open)")); }
            if rev.is_some_and(|(px, adv)| !adv && px == o) { return Some(Hit::Reverse); }
        }
        // On a limit-fill bar the high/low may precede the fill, so only adverse events are assumed reachable.
        let favour_ok = !(self.limit_bar && self.e == i);
        // events reached inside the bar: (level, rank, take-profit index); rank 0 protective, 1 adverse reversal,
        // 2 take-profit, 3 target, 4 limit reversal (also the tie order)
        let mut adv: Vec<(f64, u8, usize)> = vec![];
        if d * (adverse - stop) <= 0. { adv.push((stop, 0, 0)); }
        if let Some((px, true)) = rev { adv.push((px, 1, 0)); }
        let mut fav: Vec<(f64, u8, usize)> = vec![];
        if favour_ok && on {
            fav.extend(self.tps.iter().enumerate().filter(|(_, t)| !t.2 && d * (favour - t.0) >= 0.).map(|(k, t)| (t.0, 2, k)));
            if d * (favour - target) >= 0. { fav.push((target, 3, 0)); }
            if let Some((px, false)) = rev { fav.push((px, 4, 0)); }
        }
        // inside each group the level a move from the open reaches first comes first, in both modes (ties by rank)
        let by_path = |v: &mut Vec<(f64, u8, usize)>, toward: f64| v.sort_by(|a, b| (toward * d * (a.0 - o)).total_cmp(&(toward * d * (b.0 - o))).then(a.1.cmp(&b.1)));
        by_path(&mut adv, -1.);
        by_path(&mut fav, 1.);
        // TradingView path: the open's nearer extreme comes first (a tie goes O → L → H → C); default: adverse first.
        let up_first = b.high[i] - o < o - b.low[i];
        let favour_first = c.exec.ohlc_path && favour_ok && (up_first == (d > 0.));
        let path = if favour_first { [fav, adv] } else { [adv, fav] };
        for (lvl, rank, k) in path.into_iter().flatten() {
            match rank {
                0 => return Some(hit(lvl, why, "")),
                2 => { self.tps[k].2 = true; self.out.push((i, lvl, self.tps[k].1)); }
                3 => return Some(hit(lvl, "exit.target", "")),
                _ => return Some(Hit::Reverse),
            }
        }
        None
    }
    /// Fills every take-profit the bar reaches, at its level (or at `at`, the gapped open).
    fn take(&mut self, i: usize, reached: impl Fn(f64) -> bool, at: Option<f64>) {
        for tp in self.tps.iter_mut().filter(|t| !t.2 && reached(t.0)) { tp.2 = true; self.out.push((i, at.unwrap_or(tp.0), tp.1)); }
    }
}

/// What bar i does to an open position: a full exit (price, reason), an ExitAtStop 2 stop exiting on the next bar at the
/// regular trade price (reason), or the other side's resting order reverses it.
enum Hit { Exit(f64, String), Next(String), Reverse }

/// Opaque lab-only adapter for long cash portfolios; the single-instrument state machine is unchanged.
pub(super) struct PortfolioPosition(Pos);
impl PortfolioPosition {
    pub(super) fn new(c: &Compiled, entry: usize, raw: f64, signal: usize, kind: &'static str) -> Self {
        Self(Pos::open(c, entry, raw, signal, kind, 1.))
    }
    /// exit.dual_atr, then exit.dual_line, for a portfolio's long position: each advances through bar i (catching up any bars
    /// it was not asked about, as the single-instrument loop steps every bar) and names the exit when bar i's close is beyond
    /// its active stop or line. Never on the entry bar.
    pub(super) fn dual_exit(&mut self, c: &Compiled, b: &Bars, i: usize) -> Option<&'static str> {
        let atr = dual_step(c, &mut self.0, i, 1.);
        let line = dline_step(c, b, &mut self.0, i, 1.);
        if atr { Some("exit.dual_atr") } else if line { Some("exit.dual_line") } else { None }
    }
    /// The signal bar (the bars-held anchor with execution.bars_held_from "signal").
    pub(super) fn signal(&self) -> usize { self.0.sig }
    /// "Has priority": an N-bar stop due on bar i keeps the other stops from being checked (simulate.rs nbar_due).
    fn nbar_due(&self, c: &Compiled, i: usize, at: At) -> bool { c.exec.nbar_first && c.exit.iter().any(|r| nbar(r) && i - self.0.e >= c.exec.min_bars && r.holds(i, Some(at))) }
    /// Bar i's price exit, as the single-instrument loop: `Ok` fills now at (price, reason); `Err` is an ExitAtStop 2 stop, filled
    /// at the next bar's regular exit price. `open_exit`: the exit price is the open, where ExitAtStop 0 stops are tested first.
    pub(super) fn price_exit(&mut self, c: &Compiled, b: &Bars, i: usize, at: At, open_exit: bool) -> Option<Result<(f64, String), String>> {
        if self.0.e == i && self.0.kind == "close" { return None; }
        let due = self.nbar_due(c, i, at);
        if open_exit && self.0.e < i { if let Some(w) = self.0.trade_price_stop(c, i, 1., b.open[i], due) { return Some(Ok((b.open[i], w.into()))); } }
        match self.0.price_exit(c, b, i, 1., None, due) {
            Some(Hit::Exit(px, reason)) => Some(Ok((px, reason))),
            Some(Hit::Next(reason)) => Some(Err(reason)),
            Some(Hit::Reverse) | None => None, // rev=None: no reversal order
        }
    }
    /// ExitAtStop 0 on a close exit price: a stop tested on bar i's close, before the rule exits (simulate.rs stop0).
    pub(super) fn close_stop(&self, c: &Compiled, b: &Bars, i: usize, at: At) -> Option<&'static str> { self.0.trade_price_stop(c, i, 1., b.close[i], self.nbar_due(c, i, at)) }
    /// "Activate stops immediately" off: an exit due at bar i's open sells at a stop's level instead when the bar reaches one
    /// (simulate.rs fill_due; AmiBroker NIFTY 50, open delay 1, 10-05-1996).
    pub(super) fn stop_before_open_exit(&mut self, c: &Compiled, b: &Bars, i: usize, at: At) -> Option<(f64, String)> {
        if c.exec.stops_immediately { return None; }
        match self.0.price_exit(c, b, i, 1., None, self.nbar_due(c, i, at)) { Some(Hit::Exit(px, w)) => Some((px, w)), _ => None }
    }
    pub(super) fn observe_completed_bar(&mut self, b: &Bars, i: usize) {
        if !(self.0.limit_bar && self.0.e == i) { self.0.best = self.0.best.max(b.high[i]); }
    }
}

/// A resting entry order for bars sig+1 ..= until (spec §6.2); a NaN level is an absent leg. At most one per side: placed
/// while flat, or, for the other side of a `direction: both` spec, while a position is open (a reversal order).
#[derive(Clone, Copy)]
struct Order { side: usize, sig: usize, limit: f64, stop: f64, until: usize }
impl Order {
    /// Fill price, entry kind and whether the bar's favourable extreme may precede the fill (limit-type fills), or None.
    /// A long limit fills when the low reaches it (at the better of open and limit); a long stop when the high reaches it
    /// (at the worse of open and stop); a stop-limit fills only where daily bars prove it (spec §6.2). Shorts mirror.
    fn fill(&self, c: &Compiled, b: &Bars, i: usize, d: f64) -> Option<(f64, &'static str, bool)> {
        let rounded=Order {limit:c.round_at(i,self.limit),stop:c.round_at(i,self.stop),..*self};
        let this=&rounded;
        let (o, down, up) = (b.open[i], if d > 0. { b.low[i] } else { b.high[i] }, if d > 0. { b.high[i] } else { b.low[i] });
        let reaches_limit = |p: f64| d * (p - this.limit) <= 0.;
        let reaches_stop = |p: f64| d * (p - this.stop) >= 0.;
        match (this.limit.is_nan(), this.stop.is_nan()) {
            (false, true) => reaches_limit(down).then(|| (if d > 0. { o.min(this.limit) } else { o.max(this.limit) }, "limit", true)),
            (true, false) => reaches_stop(up).then(|| (if d > 0. { o.max(this.stop) } else { o.min(this.stop) }, "stop", false)),
            (false, false) if reaches_stop(o) => {
                if reaches_limit(o) { Some((o, "stop_limit", false)) } else if reaches_limit(down) { Some((this.limit, "stop_limit", true)) } else { None }
            }
            (false, false) => (reaches_stop(up) && reaches_limit(this.stop)).then_some((this.stop, "stop_limit", false)),
            (true, true) => None,
        }
    }
}

/// A position that cannot be sized (risk sizing without a stop distance, e.g. ATR still warming up) is not opened; the skip is an event.
fn sized(s: usize, p: Pos, events: &mut Vec<String>, date: &str) -> Option<(usize, Pos)> {
    if p.w > 0. { return Some((s, p)); }
    events.push(format!("entry skipped: no stop distance on {date}"));
    None
}
/// Closed-trade state is updated before deciding whether a close reversal may open its new side.
struct RiskState { seen: usize, streak: usize, equity: f64, peak: f64, paused_until: usize, halted: bool }
impl RiskState {
    fn new() -> Self { Self { seen: 0, streak: 0, equity: 1., peak: 1., paused_until: 0, halted: false } }
    fn record(&mut self, c: &Compiled, b: &Bars, trades: &[Trade], events: &mut Vec<String>) {
        for t in &trades[self.seen..] {
            let r = t.ret(c.cost);
            self.equity *= 1. + r;
            self.streak = if r <= 0. { self.streak + 1 } else { 0 };
            self.peak = self.peak.max(self.equity);
            if let Some((n, pause)) = c.exec.risk.losses.filter(|(n, _)| self.streak >= *n) {
                (self.paused_until, self.streak) = (t.exit_i + pause, 0);
                events.push(format!("{n} consecutive losing trades by {}: no new entries for {pause} bars", b.date[t.exit_i]));
            }
            if let Some(dd) = c.exec.risk.max_dd_pct.filter(|dd| !self.halted && (self.equity / self.peak - 1.) * 100. <= -dd) {
                self.halted = true;
                events.push(format!("closed-trade drawdown reached {dd}% on {}: no new entries after it", b.date[t.exit_i]));
            }
        }
        self.seen = trades.len();
    }
    fn paused(&self, i: usize) -> bool { self.halted || i < self.paused_until }
    fn blocked(&self, c: &Compiled, b: &Bars, trades: &[Trade], pos: &Option<(usize, Pos)>, i: usize) -> bool {
        let x = &c.exec;
        let in_period = |entry: usize, anchor: usize| period_key(&b.date[entry], anchor) == period_key(&b.date[i], anchor);
        self.paused(i)
            || x.cooldown.is_some_and(|(bars, after)| trades.iter().rev().take_while(|t| i - t.exit_i < bars)
                .any(|t| match after { After::Any => true, After::Loss => t.ret(c.cost) <= 0., After::Win => t.ret(c.cost) > 0. }))
            || x.max_trades.is_some_and(|(count, anchor)| trades.iter().rev().take_while(|t| in_period(t.legs[0].i, anchor)).count()
                + usize::from(pos.as_ref().is_some_and(|(_, p)| in_period(p.e, anchor))) >= count)
    }
}
/// Price of a market fill at field `px` of bar i (a futures average is rounded to the contract's tick grid).
fn price(c: &Compiled, b: &Bars, px: Px, i: usize) -> f64 {
    match px { Px::Open => b.open[i], Px::High => b.high[i], Px::Low => b.low[i], Px::Close => b.close[i], Px::Average => c.round_at(i, (b.open[i] + b.high[i] + b.low[i] + b.close[i]) / 4.) }
}
/// Entry kind of a market fill: today's names for the open and close, otherwise the field.
fn kind(px: Px) -> &'static str { match px { Px::Open => "next_open", Px::Close => "close", Px::High => "high", Px::Low => "low", Px::Average => "average" } }
/// Which AmiBroker re-entry delay a closed trade starts: 0 stop_loss, 1 target, 2 trailing, 3 a bars_held rule exit (N-bar stop;
/// a top-level comparison with bars_held on either side; bars_held inside all/any groups is not recognised).
/// An N-bar stop for its exit mode and "Has priority": a top-level bars_held comparison with a number (known before the bar opens).
pub(super) fn nbar(r: &RCond) -> bool { matches!((&r.lhs, &r.rhs), (Val::Held, Val::Const(_)) | (Val::Const(_), Val::Held)) }
fn exit_kind(c: &Compiled, t: &Trade) -> Option<usize> { reentry_kind(c, &t.reason) }
/// The re-entry delay slot (execution.reentry: max loss, target, trailing, N-bar) of an exit reason, or None.
pub(super) fn reentry_kind(c: &Compiled, r: &str) -> Option<usize> {
    ["exit.stop_loss", "exit.target", "exit.trailing"].iter().position(|k| r.starts_with(k))
        .or_else(|| c.exit.iter().any(|e| (matches!(e.lhs, Val::Held) || matches!(e.rhs, Val::Held)) && e.label == r).then_some(3))
}
/// One position at a time over one side (long or short) or, for `direction: both`, two sides (`c` long, `c.other` short).
pub fn simulate(c: &Compiled, b: &Bars, from: usize, to: usize) -> Vec<Trade> { simulate_events(c, b, from, to).0 }
/// The trades plus the equity-level events that changed them (risk pauses and stops, spec §6.5), for `execution_model.events`.
pub fn simulate_events(c: &Compiled, b: &Bars, from: usize, to: usize) -> (Vec<Trade>, Vec<String>) {
    let (trades, events) = signal_events(c, b, from, to);
    let trades = match &c.shadow { Some((s, ok, filter_exit)) => shadow_trades(s, ok, *filter_exit, b, trades), None => trades };
    if c.clip.iter().any(|clip| clip.blocked[from..=to].contains(&true)) {
        clip_trades(c, b, from, to, trades)
    } else { (trades, events) }
}
/// date_filter.reentry and spec.blackouts, as the AFLs' virtual trade: each trade the rules take with no date filter runs on
/// paper, and the real position is that trade on the bars every clip allows. A position is covered at the close of the
/// first blocked bar. Once the bars clear, Running shorts again at that bar's close while the paper trade lasts (AFL
/// `days >= 0`): by default it keeps the paper trade's exits and ends with it (continueOldATR: StochD, RSI, UltimateOscillator,
/// EMA_MeanReversion AFLs); with execution.fresh_reentry_exits it is a new position with fresh exits from that bar (Dual ATR,
/// N-candle counts, stops; ST_Sell_Short_With_QDP ATR) that closes by its own exits and may outlast the paper trade. Fresh
/// waits for a new entry signal (AFL `days == 0 OR freshSig`). A clear bar resumes the virtual trade only when every clip
/// that blocked the previous bar is Running; a fresh signal may start its own exits while the real position is flat.
fn clip_trades(c: &Compiled, b: &Bars, from: usize, to: usize, paper: Vec<Trade>) -> (Vec<Trade>, Vec<String>) {
    let blocked = |i: usize| c.clip.iter().any(|clip| clip.blocked[i]);
    let sides: Vec<&Compiled> = std::iter::once(c).chain(c.other.as_deref()).collect();
    let mut paper = paper.into_iter().peekable();
    let (mut virtual_trade, mut actual): (Option<Trade>, Option<Trade>) = (None, None);
    let (mut out, mut risk_events, mut risk) = (vec![], vec![], RiskState::new());
    let mut clear = [false; 2];
    let mut pending_until = None;
    let market = |side: &Compiled| side.exec.market.unwrap_or([side.exec.fill, side.exec.exit_fill].map(|fill|
        if fill == Fill::Close { (Px::Close, 0) } else { (Px::Open, side.exec.delay) }));
    let shares_open = sides.iter().all(|side| !side.has_order() && market(side)[0].1 > 0);
    for side in &sides { side.reset_setups(); }
    // side s held no trade at the start of bar i (when_flat setups arm only then)
    // shortcut: a next-open exit counts as held until its fill bar here (the AFL is flat from the signal bar); exact in the main loop
    let mut flat = [true; 2];
    for i in from..=to {
        if i > from { for (s, side) in sides.iter().enumerate() { side.step_setups(i - 1, |_| clear[s], flat[s]); } }
        flat = [0, 1].map(|s| !actual.as_ref().is_some_and(|t| usize::from(t.dir < 0. && sides.len() == 2) == s));
        clear = [false; 2];
        if c.exec.restart_virtual_on_signal {
            // The ROC AFL's dp_running_trade: each signal outside every Fresh clip starts the virtual trade again, fresh exits.
            let fresh_blocked = c.clip.iter().any(|clip| clip.blocked[i] && !clip.running);
            if !fresh_blocked && sides.iter().any(|side| {
                let holds = |j| side.entry.iter().all(|r| r.holds(j, None));
                holds(i) && (!side.exec.edge || i == 0 || !holds(i - 1))
            }) {
                if let Some(t) = signal_events_from(c, b, i, to, None, None).0.into_iter().next() { virtual_trade = Some(t); }
            }
        } else {
            while paper.peek().is_some_and(|t| t.legs[0].i <= i) { virtual_trade = paper.next(); }
        }
        if virtual_trade.as_ref().is_some_and(|t| t.exit_i < i || (t.exit_i == i && !t.open)) { virtual_trade = None; }
        if pending_until.is_some_and(|until| i <= until) { continue; }
        pending_until = None;
        let mut exited = false;
        let mut exited_side = None;
        let mut queued = None;
        match actual.take() {
            Some(t) if i < t.legs[0].i => { actual = Some(t); continue; }
            Some(t) if i == t.legs[0].i && blocked(i) => {} // cancelled before its delayed fill
            Some(t) if t.exit_i == i && !t.open => {
                exited_side = Some(t.dir);
                if shares_open && t.signal_i < i {
                    let side = usize::from(t.dir < 0. && sides.len() == 2);
                    let held = Some((side, Pos::open(sides[side], t.legs[0].i, t.legs[0].px, t.legs[0].i, t.entry_kind, t.dir)));
                    for signal in t.signal_i.max(t.legs[0].i)..i {
                        if blocked(signal) || risk.blocked(c, b, &out, &held, signal) { continue; }
                        let (trades, _, _) = signal_events_from(c, b, signal, to, None, Some(&out));
                        if let Some(next) = trades.into_iter().next().filter(|next|
                            next.legs[0].i > i || (next.legs[0].i == i && (next.entry_kind != "next_open" || market(sides[side])[1].0 == Px::Open))) {
                            queued = Some(next); break;
                        }
                    }
                }
                clear[usize::from(t.dir < 0. && sides.len() == 2)] = true;
                let side = usize::from(t.dir < 0. && sides.len() == 2);
                exited = t.signal_i == i || market(sides[side])[1].0 != Px::Open;
                out.push(t);
            }
            Some(t) if blocked(i) => {
                exited_side = Some(t.dir);
                clear[usize::from(t.dir < 0. && sides.len() == 2)] = true;
                out.push(Trade { exit_i: i, exit_px: b.close[i], signal_i: i, open: false, exits: vec![],
                    reason: c.clip.iter().find(|clip| clip.blocked[i]).unwrap().why.clone(), ..t });
                exited = true;
            }
            Some(t) => {
                clear[usize::from(t.dir < 0. && sides.len() == 2)] = !t.open && t.signal_i == i;
                actual = Some(t); continue;
            }
            None => {}
        }
        risk.record(c, b, &out, &mut risk_events);
        if blocked(i) { continue; }
        if let Some(next) = queued {
            if next.legs[0].i == i || !risk.blocked(c, b, &out, &None, i) {
                clear[usize::from(next.dir < 0. && sides.len() == 2)] = true;
                actual = Some(next);
            }
            continue;
        }
        if (exited && !c.exec.reenter_on_exit_bar && !shares_open && sides.len() == 1) || risk.blocked(c, b, &out, &None, i) { continue; }
        // Running inherits the live virtual trade, even if a new raw signal coincides.
        let resumes = i > 0 && blocked(i - 1) && c.clip.iter().all(|clip| !clip.blocked[i - 1] || clip.running);
        if let Some(t) = virtual_trade.as_ref().filter(|t| resumes && (!exited || c.exec.reenter_on_exit_bar || exited_side != Some(t.dir))) {
            let side = sides.iter().position(|s| s.exec.short == (t.dir < 0.)).unwrap_or(0);
            clear[side] = true;
            actual = if c.exec.fresh_reentry_exits {
                for (s, compiled) in sides.iter().enumerate() { compiled.step_setups(i, |_| clear[s], flat[s]); }
                let p = Pos::open(sides[side], i, b.close[i], i, "close", t.dir);
                let mut fresh = signal_events_from(c, b, i + 1, to, Some((side, p)), None).0.into_iter().next()
                    .expect("a held position always ends as a trade");
                fresh.legs[0].w = t.legs[0].w;
                Some(fresh)
            } else {
                Some(Trade { legs: vec![Leg { i, px: b.close[i], w: t.legs[0].w }], entry_kind: "close", exits: vec![], ..t.clone() })
            };
        } else if sides.iter().any(|side| {
            let holds = |j| side.entry.iter().all(|r| r.holds(j, None));
            holds(i) && (!side.exec.edge || i == 0 || !holds(i - 1))
        }) {
            // A fresh signal owns its exits and normal fills; blocked virtual positions do not consume it.
            let (trades, events, attempt) = signal_events_from(c, b, i, to, None, Some(&out));
            actual = trades.into_iter().next();
            clear = attempt.accepted;
            if actual.is_none() && clear.iter().any(|&accepted| accepted) { pending_until = Some(attempt.until); }
            for event in events { if !risk_events.contains(&event) { risk_events.push(event); } }
        }
    }
    if let Some(t) = actual { out.push(t); }
    (out, risk_events)
}
/// execution.shadow over the signal trades (the rules without the filter rows, every one taken): paper trades add their %
/// returns and their bars in position; a positive sum resets both; a paper trade that leaves the sum below −loss_pct after
/// min_bars arms the gate. Armed, each signal is a candidate: bought at the first close in its life where every filter row
/// holds (the signal bar, or later while it runs), sold at its exit or, with a filter exit, on the first later close a
/// filter fails. A candidate's return counts from the signal close (as the AFL's EntryClose) and resets the paper sums;
/// `until` decides when the gate disarms.
fn shadow_trades(s: &super::rules::Shadow, ok: &[bool], filter_exit: bool, b: &Bars, signals: Vec<Trade>) -> Vec<Trade> {
    use super::rules::Until;
    let (mut armed, mut loss, mut bars, mut profit, mut n) = (false, 0., 0usize, 0., 0usize);
    let mut out = vec![];
    for t in signals {
        let (e, x, d, px) = (t.legs[0].i, t.exit_i, t.dir, t.legs[0].px);
        if !armed {
            bars += x - e;
            loss += d * (t.exit_px / px - 1.) * 100.;
            if loss > 0. { loss = 0.; bars = 0; }
            if loss < -s.loss_pct && bars >= s.min_bars { (armed, profit, n) = (true, 0., 0); }
            continue;
        }
        let k = (e..x).find(|&k| ok[k]);
        let cut = if filter_exit { k.and_then(|k| (k + 1..x).find(|&j| !ok[j])) } else { None };
        let xr = cut.unwrap_or(x);
        let r = d * (if cut.is_some() { b.close[xr] } else { t.exit_px } / px - 1.) * 100.;
        n += 1;
        match s.until { Until::TradeProfit => profit = r, Until::TotalProfit => profit += r, Until::Trades => {} }
        if if s.until == Until::Trades { n >= s.trades } else { profit >= s.profit_pct } { armed = false; }
        (loss, bars) = (0., 0);
        if let Some(k) = k {
            let (exit_px, reason, open) = if cut.is_some() { (b.close[xr], "filter turned false".to_string(), false) } else { (t.exit_px, t.reason.clone(), t.open) };
            out.push(Trade { legs: vec![Leg { i: k, px: if k == e { px } else { b.close[k] }, w: t.legs[0].w }], exit_i: xr, exit_px, reason, signal_i: k, open, exits: vec![], ..t });
        }
    }
    out
}
/// Explore report only: the position and the live exit levels at the end of bar i (after its exits and entries), in price
/// units for either direction; None when not configured, not known yet (NaN), not armed, or flat.
/// stop: stop-loss, or the armed breakeven when tighter; target; trailing (once armed); these three are the levels bar i + 1
/// tests. dual_*: exit.dual_atr after bar i, which bar i + 1's close is tested against (dual_active: the initial stop
/// before the switch, the favour stop after; a close beyond dual_switch on bar i + 1 switches first). line_*: the exit.dual_line
/// lines on bar i itself, which bar i's close is tested against. Take-profit levels are not reported.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BarLevels {
    pub pos: i8, pub stop: Option<f64>, pub target: Option<f64>, pub trailing: Option<f64>,
    pub dual_init: Option<f64>, pub dual_fav: Option<f64>, pub dual_switch: Option<f64>, pub dual_active: Option<f64>,
    pub line_init: Option<f64>, pub line_fav: Option<f64>,
}
fn snapshot(sides: &[&Compiled], pos: &Option<(usize, Pos)>, i: usize) -> BarLevels {
    let Some((s, p)) = pos else { return BarLevels::default() };
    let (c, f) = (sides[*s], |x: f64| (!x.is_nan()).then_some(x));
    let d = if c.exec.short { -1. } else { 1. };
    let [sl, trail, be, target] = p.levels(c, i + 1, d);
    // breakeven moves the stop: the tighter of the two, as price_exit takes it (a tie keeps the stop-loss)
    let stop = if sl.is_nan() || d * (be - sl) > 0. { be } else { sl };
    // a position opened on bar i has no dual state yet: dual_step starts it from the entry bar's levels
    let dual = c.dual.as_ref().map(|a| p.dual.unwrap_or_else(|| DualState::start(a, p.e, d)));
    let line = c.dline.as_ref().map(|(init, fav)| (init[i], fav[i]));
    BarLevels { pos: if d > 0. { 1 } else { -1 }, stop: f(stop), target: f(target), trailing: f(trail),
        dual_init: dual.and_then(|st| f(d * st.init)), dual_fav: dual.and_then(|st| f(d * st.fav)), dual_switch: dual.and_then(|st| f(d * st.up)),
        dual_active: dual.and_then(|st| f(d * if st.favour { st.fav } else { st.init })),
        line_init: line.and_then(|l| f(l.0)), line_fav: line.and_then(|l| f(l.1)) }
}
/// Position per bar from..=to from finished trades: held from the entry bar, flat from the exit bar (a reversal's new trade wins).
fn held_by(trades: &[Trade], from: usize, to: usize) -> Vec<i8> {
    let mut v = vec![0; to + 1 - from];
    for t in trades {
        for k in t.legs[0].i.max(from)..(t.exit_i + usize::from(t.open)).min(to + 1) { v[k - from] = if t.dir > 0. { 1 } else { -1 }; }
    }
    v
}
/// Explore report only: `BarLevels` for each bar from..=to from the same trade loop (the trades are not changed).
pub fn simulate_levels(c: &Compiled, b: &Bars, from: usize, to: usize) -> Vec<BarLevels> {
    let mut rec = Vec::with_capacity(to + 1 - from);
    signal_events_rec(c, b, from, to, None, None, Some(&mut rec));
    if c.shadow.is_some() || c.clip.iter().any(|clip| clip.blocked[from..=to].contains(&true)) {
        // the real position is the shadow / date-clipped trades: a bar keeps the loop's levels only where its side agrees
        // shortcut: a clip's fresh re-entry exits (nested loop) are not recorded, and a matching side may be a different paper
        // trade; record inside clip_trades if those levels are needed
        let held = held_by(&simulate(c, b, from, to), from, to);
        for (r, p) in rec.iter_mut().zip(held) { if r.pos != p { *r = BarLevels { pos: p, ..BarLevels::default() }; } }
    }
    rec
}
fn signal_events(c: &Compiled, b: &Bars, from: usize, to: usize) -> (Vec<Trade>, Vec<String>) {
    let (trades, events, _) = signal_events_from(c, b, from, to, None, None);
    (trades, events)
}
#[derive(Default)]
struct EntryAttempt { accepted: [bool; 2], until: usize }
/// The trade loop; `held`: start with that position open (a clip_trades re-entry) and take no entry of its own, so the result
/// is that one position's trade, closed by its exits or open at `to`.
fn signal_events_from(c: &Compiled, b: &Bars, from: usize, to: usize, held: Option<(usize, Pos)>, history: Option<&[Trade]>) -> (Vec<Trade>, Vec<String>, EntryAttempt) {
    signal_events_rec(c, b, from, to, held, history, None)
}
/// `rec` (top-level calls only: no `held`, no `history`) collects each bar's end state for `simulate_levels`; it only reads.
fn signal_events_rec(c: &Compiled, b: &Bars, from: usize, to: usize, held: Option<(usize, Pos)>, history: Option<&[Trade]>, mut rec: Option<&mut Vec<BarLevels>>) -> (Vec<Trade>, Vec<String>, EntryAttempt) {
    let reentry = held.is_some();
    let single_entry = history.is_some();
    let previous = history.map_or(0, <[Trade]>::len);
    let mut attempt = EntryAttempt { until: from, ..EntryAttempt::default() };
    let sides: Vec<&Compiled> = std::iter::once(c).chain(c.other.as_deref()).collect();
    let dir = |s: usize| if sides[s].exec.short { -1. } else { 1. };
    let x = &c.exec; // fill, exit_fill, opposite, delay and edge are shared by both sides
    // [entry, exit] (price field, delay) of side s's market orders: its execution.prices / delays, else the shared fills
    let legacy = [x.fill, x.exit_fill].map(|f| match f { Fill::Close => (Px::Close, 0), Fill::NextOpen => (Px::Open, x.delay) });
    let market = |s: usize| sides[s].exec.market.unwrap_or(legacy);
    // AmiBroker re-entry delay: side s takes no new entry while a same-side trade's exit of a delayed kind is that recent,
    // counted to the bar the entry would fill (AmiBroker shifts signals by the trade delay first; an order fills from i + 1)
    let waiting = |s: usize, i: usize, trades: &[Trade]| x.reentry.is_some_and(|n| {
        let (fill, longest) = (i + if sides[s].has_order() { 1 } else { market(s)[0].1 }, n.iter().copied().max().unwrap_or(0));
        trades.iter().rev().take_while(|t| fill - t.exit_i < longest).filter(|t| (t.dir < 0.) == sides[s].exec.short)
            .any(|t| exit_kind(sides[s], t).is_some_and(|k| fill - t.exit_i < n[k]))
    });
    // v1 rule kept: a next-open market entry may share the open with a next-open exit. Close fills and resting orders
    // follow the books instead: no new order on a bar that held a position at its close or exited after its open.
    let shares_open = sides.iter().all(|s| !s.has_order()) && (0..sides.len()).all(|s| market(s)[0].1 > 0);
    let holds = |s: usize, i: usize| sides[s].entry.iter().all(|r| r.holds(i, None));
    // "Has priority": on the bar the N-bar stop exits, the max loss, profit target and trailing stops are not checked
    // bars_held counts from the fill bar, or from the signal bar (AmiBroker AFL BarsSince(Buy) with a trade delay)
    let held_from = |s: usize, p: &Pos| At { held: if sides[s].exec.held_from_signal { p.sig } else { p.e }, entry: p.e, px: p.px };
    // AmiBroker shifts exit signals by the sell delay as it shifts entries: an exit rule that fired after the entry's signal
    // bar but before the position could see it (before the fill, or on the fill bar for a fill after the rule exits) closes
    // the position `delay` bars after that signal, when that is after the fill bar.
    // shortcut: exits on the entry signal bar or due on the fill bar keep the book rule (no exit on the entry bar), unlike
    // AmiBroker's "Allow same bar exit"; revisit if that rule changes
    let shifted_exit = |s: usize, p: &Pos, i: usize, late: bool| -> Option<(usize, usize, String, Px)> {
        let (px, sd) = market(s)[1];
        if sides[s].exec.min_bars > 0 { return None; }
        (p.sig + 1..=if late { i } else { i - 1 }).filter(|&j| j + sd > i && j + sd <= to)
            .find_map(|j| sides[s].exit.iter().find(|r| r.holds(j, Some(held_from(s, p)))).map(|r| (j, j + sd, r.label.clone(), px)))
    };
    let nbar_due = |s: usize, p: &Pos, i: usize| sides[s].exec.nbar_first && sides[s].exit.iter().any(|r| nbar(r) && i - p.e >= sides[s].exec.min_bars && r.holds(i, Some(held_from(s, p))));
    // "Allow same bar exit / entry signal" off: no entry fills on a bar a position closed (a reversal is one fill and stays exempt)
    let exited_on = |trades: &[Trade], i: usize| !x.same_bar && trades.last().is_some_and(|t| t.exit_i == i);
    let fires = |s: usize, i: usize| holds(s, i) && (!x.edge || i == 0 || !holds(s, i - 1));
    // An order's levels come from the signal bar; a configured level that is unknown (warm-up) places no order.
    let place = |s: usize, i: usize| -> Option<Order> {
        let (side, d, close) = (sides[s], dir(s), b.close[i]);
        let limit = side.limit_at.as_ref().map(|a| a[i]).or(side.exec.limit.map(|l| close - d * side.dist(l, close, i)));
        let stop = side.stop_at.as_ref().map(|a| a[i]).or(side.exec.stop.map(|st| close + d * side.dist(st, close, i)));
        (limit.map_or(true, f64::is_finite) && stop.map_or(true, f64::is_finite))
            .then_some(Order { side: s, sig: i, limit: side.round_at(i, limit.unwrap_or(f64::NAN)), stop: side.round_at(i, stop.unwrap_or(f64::NAN)), until: i + side.exec.valid_bars })
    };
    let mut trades: Vec<Trade> = history.unwrap_or(&[]).to_vec();
    let mut pos: Option<(usize, Pos)> = held; // (side, position)
    let mut pending_entry: Option<(usize, usize, usize, &'static str, Px)> = None; // (side, signal bar, fill bar, entry kind, field)
    let mut pending_exit: Option<(usize, usize, String, Px)> = None; // (signal bar, fill bar, reason, field); cleared when its position closes
    // execution.defer_exit_on_circuit: a long's exit on a lower-circuit close (low = close below the previous close) waits.
    // A short's cover is never held: the team's AFLs hold only a long's sell on LC (RSI_Setup_Entry `LowerCircuitExit`); their
    // short AFLs at most skip the short entry on LC (series.rs skip_entry_on_circuit), 05-11-2026
    let locked = |s: usize, i: usize| sides[s].exec.defer_exit_on_circuit && i > 0 && dir(s) > 0.
        && crate::lab::rules::circuit_close(b.close[i - 1], b.close[i], b.low[i], false, sides[s].exec.circuit_real);
    let mut orders: [Option<Order>; 2] = [None, None]; // one resting order per side
    let mut pending_add: Option<(usize, f64, usize, usize, Px)> = None; // (fill bar, leg weight, side, position entry bar, field)
    // Accepted scale-in signals disarm setups on the signal bar, including when their fill is delayed or later cancelled.
    let mut add_signal = [None; 2];
    // equity-level state from closed trades (spec §6.5): loss streak, compounded closed equity and its peak, pause, stop
    let (mut events, mut risk) = (Vec::new(), RiskState::new());
    if !reentry && !single_entry { for s in &sides { s.reset_setups(); s.prime_swings(from); } }
    // side s was flat at the start of bar i (AFL LongPosition == 0 before the bar: an exit signalled earlier is flat, an
    // entry signalled earlier is held); when_flat setups arm only on such a bar
    let mut flat_start = [true; 2];
    for i in from..=to {
        // bar i - 1 ended at its last `continue` or at the loop's end; nothing has changed the state since
        if let (Some(r), true) = (rec.as_mut(), i > from) { r.push(snapshot(&sides, &pos, i - 1)); }
        if reentry && pos.is_none() { break; } // the held position has closed
        if single_entry && i > from && (trades.len() > previous || (pos.is_none() && pending_entry.is_none() && orders.iter().all(Option::is_none))) { break; }
        attempt.until = i;
        // setup nodes step past bar i - 1 here, before bar i changes the state: a side disarms on its entry or exit signal
        // bar (the AFL loop's own bar, not a later fill), whether the order fills or not
        if i > from {
            let j = i - 1;
            for (s, side) in sides.iter().enumerate() {
                let traded = || pending_entry.is_some_and(|e| e.0 == s && e.1 == j) || orders.iter().flatten().any(|o| o.side == s && o.sig == j)
                    || add_signal[s] == Some(j)
                    || pos.as_ref().is_some_and(|(ps, p)| *ps == s && (p.sig == j || pending_exit.as_ref().is_some_and(|e| e.0 == j)))
                    || trades.iter().rev().take_while(|t| t.exit_i >= j).any(|t| t.signal_i == j && (t.dir < 0.) == side.exec.short);
                side.step_setups(j, |_| traded(), flat_start[s]);
                // entry.swing resets on a sell of this side on bar j (a lower-circuit hold sells later, and resets then)
                side.step_swings(j, trades.iter().rev().take_while(|t| t.exit_i >= j).any(|t| t.exit_i == j && (t.dir < 0.) == side.exec.short));
            }
        }
        flat_start = [0, 1].map(|s| !(pos.as_ref().is_some_and(|(ps, _)| *ps == s) && pending_exit.is_none()) && !pending_entry.is_some_and(|e| e.0 == s));
        let expiry = c.expiry_bar.get(i).copied().unwrap_or(false);
        if expiry { pending_entry = None; pending_add = None; orders = [None,None]; }
        // Market orders due on bar i at a stage: the open (field open) or after the rule exits (any other field). Exit
        // first, then the entry, then a scale-in leg; evaluates to whether a position closed.
        macro_rules! fill_due { ($late:expr) => {{
            let mut closed = false;
            if pending_exit.as_ref().is_some_and(|e| e.1 == i && e.3 == Px::Close && i < to) && pos.as_ref().is_some_and(|(s, _)| locked(*s, i)) {
                if let Some(e) = pending_exit.as_mut() { e.1 = i + 1; }
            }
            if pending_exit.as_ref().is_some_and(|e| e.1 == i && (e.3 != Px::Open) == $late) {
                let (sig, _, why, px) = pending_exit.take().unwrap();
                if let Some((s, mut p)) = pos.take() {
                    // "Activate stops immediately" off: AmiBroker tests the stops before an exit due at this open, and a stop
                    // reached inside the bar sells at its level instead (NIFTY 50, open delay 1: 10-05-1996 sold at the 3 % stop)
                    let stop = (px == Px::Open && !sides[s].exec.stops_immediately && p.tps.is_empty())
                        .then(|| p.price_exit(sides[s], b, i, dir(s), None, nbar_due(s, &p, i))).flatten();
                    let (xp, why, sig) = match stop { Some(Hit::Exit(sp, w)) => (sp, w, i), _ => (price(sides[s], b, px, i), why, sig) };
                    trades.push(p.trade(i, xp, why, sig, dir(s))); closed = true;
                }
            }
            if pending_entry.is_some_and(|e| e.2 == i && (e.4 != Px::Open) == $late) {
                let (s, sig, _, k, px) = pending_entry.take().unwrap();
                // a reversal whose closing half was already done by a price exit or a reversal order is a plain entry
                let k = if k == "reverse" && !closed { kind(px) } else { k };
                if pos.is_none() && (k == "reverse" || !exited_on(&trades, i)) {
                    pos = sized(s, Pos::open(sides[s], i, price(sides[s], b, px, i), sig, k, dir(s)), &mut events, &b.date[i]);
                    if let Some(e) = pos.as_ref().and_then(|(s, p)| shifted_exit(*s, p, i, $late)) { pending_exit = Some(e); }
                    // only the closing half of the reversal happened
                    if pos.is_none() && k == "reverse" { if let Some(t) = trades.last_mut() { t.reason = "opposite entry".into(); } }
                }
            }
            // a pending scale-in leg belongs to the position it was signalled for (same side and entry bar)
            if let Some((_, w, s, e, px)) = pending_add.filter(|a| a.0 == i && (a.4 != Px::Open) == $late) {
                pending_add = None;
                if let Some((_, p)) = pos.as_mut().filter(|(ps, p)| *ps == s && p.e == e) { p.add(i, price(sides[s], b, px, i), w); }
            }
            closed
        }}}
        fill_due!(false);
        if pos.is_none() && !exited_on(&trades, i) {
            // resting orders while flat: one fill opens a position (the other side's order keeps resting); two fills on one
            // bar are ambiguous on daily bars and fill nothing
            let filled: Vec<(Order, (f64, &'static str, bool))> = orders.iter().flatten().filter_map(|o| o.fill(sides[o.side], b, i, dir(o.side)).map(|f| (*o, f))).collect();
            if let [(o, (px, kind, limit_bar))] = filled.as_slice() {
                orders[o.side] = None;
                let mut p = Pos::open(sides[o.side], i, *px, o.sig, kind, dir(o.side));
                p.limit_bar = *limit_bar;
                pos = sized(o.side, p, &mut events, &b.date[i]);
            }
        }
        let mut exited = single_entry && i == from && trades.last().is_some_and(|t| {
            let s = usize::from(t.dir < 0. && sides.len() == 2);
            t.exit_i == i && (t.signal_i == i || market(s)[1].0 != Px::Open)
        }); // after the open: blocks a same-bar order under book rules
        if let Some((s, p)) = pos.as_mut() {
            let (s, d) = (*s, dir(*s));
            // the other side's resting order is a reversal order under `opposite: reverse` only; a limit fills on the
            // favourable side, a stop or stop-limit on the adverse side
            let rev = orders[1 - s.min(1)].filter(|o| o.side != s && x.opposite == Opposite::Reverse).and_then(|o| o.fill(sides[o.side], b, i, dir(o.side)).map(|f| (o, f)));
            let (due, epx) = (nbar_due(s, p, i), market(s)[1].0);
            // ExitAtStop 0 on an Open trade price: the stop is tested on the open only, before anything else in the bar
            let at_open = (epx == Px::Open && p.e < i).then(|| p.trade_price_stop(sides[s], i, d, b.open[i], due)).flatten();
            match at_open.map(|w| Hit::Exit(b.open[i], w.into())).or_else(|| p.price_exit(sides[s], b, i, d, rev.map(|(_, (px, kind, _))| (px, kind != "limit")), due)) {
                Some(Hit::Exit(px, why)) => {
                    trades.push(pos.take().unwrap().1.trade(i, px, why, i, d));
                    (exited, pending_exit) = (true, None); // a delayed exit belongs to the position it was set for
                }
                // ExitAtStop 2: triggered inside bar i, filled on the next bar at the regular trade price (an earlier pending exit is kept)
                Some(Hit::Next(why)) => if i < to && pending_exit.as_ref().map_or(true, |e| e.1 > i + 1) { pending_exit = Some((i, i + 1, why, epx)); },
                Some(Hit::Reverse) => {
                    // a reversal order fills: the position closes and the other side opens at the same price
                    let (o, (px, _, limit_bar)) = rev.unwrap();
                    trades.push(pos.take().unwrap().1.trade(i, px, format!("reverse to {}", if dir(o.side) > 0. { "long" } else { "short" }), i, d));
                    let mut p = Pos::open(sides[o.side], i, px, o.sig, "reverse", dir(o.side));
                    p.limit_bar = limit_bar;
                    pos = sized(o.side, p, &mut events, &b.date[i]);
                    if pos.is_none() { trades.last_mut().unwrap().reason = "opposite entry".into(); } // only the closing half happened
                    orders[o.side] = None;
                    pending_exit = None;
                }
                None => {}
            }
        }
        if let Some((s, _)) = &pos {
            orders[*s] = None; // a side in a position has no entry order
            if x.opposite != Opposite::Reverse { orders = [None, None]; } // nor, unless it reverses, the other side
        }
        for o in orders.iter_mut() { if o.is_some_and(|o| i >= o.until) { *o = None; } }
        let last = i == to;
        if expiry {
            if let Some((s,p))=pos.take() {trades.push(p.trade(i,b.close[i],"expiry".into(),i,dir(s)));}
            pending_exit=None;
        }
        // exit.dual_atr state advances on every bar of the position, before the exits are tested
        let dual_hit = match (pos.as_mut(), &pending_exit) { (Some((s, p)), None) => dual_step(sides[*s], p, i, dir(*s)), _ => false };
        let dline_hit = match (pos.as_mut(), &pending_exit) { (Some((s, p)), None) => dline_step(sides[*s], b, p, i, dir(*s)), _ => false };
        // a pending (delayed) exit is not re-placed, except by a rule exit that fills before an ExitAtStop 2 stop set on this
        // bar (AmiBroker NIFTY 50: stop hit 28-11-1997 with the MA20 cross that close: sold at that close, not the next)
        let next_stop = pending_exit.as_ref().is_some_and(|e| e.0 == i);
        if let (Some((s, p)), true) = (&pos, pending_exit.is_none() || next_stop) {
            let (s, xs, epx) = (*s, &sides[*s].exec, market(*s)[1].0);
            // ExitAtStop 0 stops on a trade price other than the open: tested on it and filled there on this bar
            let pv = price(sides[s], b, epx, i);
            let stop0 = if epx == Px::Open { None } else { p.trade_price_stop(sides[s], i, dir(s), pv, nbar_due(s, p, i)) };
            // then rule exits, which count from min_bars after the fill (price exits stay active), at the regular trade price
            // and delay, except an ExitAtStop 2 N-bar stop: the next bar at the regular trade price
            let hit = if stop0.is_some() { None } else { sides[s].exit.iter().find(|r| i - p.e >= xs.min_bars && r.holds(i, Some(held_from(s, p))))
                .map(|r| (r.label.clone(), if nbar(r) && xs.exit_at_stop[3] == 2 { (epx, 1) } else { market(s)[1] }))
                .or_else(|| (dual_hit && i - p.e >= xs.min_bars).then(|| ("exit.dual_atr".to_string(), market(s)[1])))
                .or_else(|| (dline_hit && i - p.e >= xs.min_bars).then(|| ("exit.dual_line".to_string(), market(s)[1]))) };
            let entry_bar = p.e == i;
            if let Some(w) = stop0 { trades.push(pos.take().unwrap().1.trade(i, pv, w.into(), i, dir(s))); (exited, pending_exit) = (true, None); }
            match hit {
                Some((_, (_, 0))) if !xs.same_bar && entry_bar => {} // same-bar exit off: no exit on the entry bar
                Some((why, (_, 0))) if locked(s, i) && i < to => pending_exit = Some((i, i + 1, why, Px::Close)),
                Some((why, (_, 0))) => { trades.push(pos.take().unwrap().1.trade(i, b.close[i], why, i, dir(s))); (exited, pending_exit) = (true, None); }
                Some((why, (px, delay))) if i + delay <= to && (!next_stop || delay == 0) => pending_exit = Some((i, i + delay, why, px)),
                _ => {} // no fill inside the window; the position is marked open below
            }
        }
        if let Some((s, p)) = pos.as_mut() {
            let d = dir(*s);
            if !(p.limit_bar && p.e == i) { p.best = if d > 0. { p.best.max(b.high[i]) } else { p.best.min(b.low[i]) }; }
        }
        if fill_due!(true) { exited = true; }
        risk.record(c, b, if single_entry { &trades[..previous] } else { &trades }, &mut events);
        if last {
            // final-bar realized exits still update risk. A buy signal on the range's last bar that fills at this close opens and
            // stays an open trade, as AmiBroker shows it (Mahek BR01 P6, user Q11; the portfolio already does). Orders, delayed and
            // next-open fills have no later bar; a delisted stock's last bar (dead stock) exits, it does not buy.
            let dead_end = x.dead_stock && to + 1 == b.len();
            if pos.is_none() && !exited && !exited_on(&trades, i) && !expiry && !reentry && !single_entry && !dead_end && !risk.paused(i) && !risk.blocked(c, b, &trades, &pos, i) {
                let want: Vec<usize> = (0..sides.len()).filter(|&s| fires(s, i) && !waiting(s, i, &trades)).collect();
                if let [s] = *want.as_slice() {
                    if !sides[s].has_order() && market(s)[0].1 == 0 { pos = sized(s, Pos::open(sides[s], i, b.close[i], i, "close", dir(s)), &mut events, &b.date[i]); }
                }
            }
            break;
        }
        if expiry { continue; } // expiry cannot reopen or retain a future entry
        // New positions are gated by trades already closed on this bar; closing is always allowed.
        let risk_block = risk.paused(i);
        let blocked = risk.blocked(c, b, &trades, &pos, i);
        if blocked { orders = [None, None]; } // a resting entry or reversal order would open a position: cancelled, not queued
        // a delayed market entry (delay_bars ≥ 2) not filled yet is cancelled too, as is one a re-entry delay now holds back
        // (a stop on a bar between its signal and its fill); a pending reversal keeps its exit half
        let cancel = blocked || pending_entry.is_some_and(|e| waiting(e.0, e.1, &trades));
        if cancel && pending_entry.take().is_some_and(|e| e.3 == "reverse") {
            if let Some(e) = pending_exit.as_mut() { e.2 = "opposite entry".into(); }
        }
        if risk_block { pending_add = None; }
        let want: Vec<usize> = (0..sides.len()).filter(|&s| !reentry
            && (!single_entry || i == from || pos.as_ref().is_some_and(|(held, _)| s != *held)) && fires(s, i)).collect();
        // The other side's entry while a position is still open (direction both): reverse, exit, or ignore.
        if let Some(&(s, _)) = pos.as_ref().filter(|_| pending_exit.is_none()) {
            let o = 1 - s.min(1);
            if sides.len() == 2 && want.contains(&o) {
                let opposite = if (blocked || waiting(o, i, &trades)) && x.opposite == Opposite::Reverse { Opposite::Exit } else { x.opposite };
                let why = if opposite == Opposite::Reverse { format!("reverse to {}", if dir(o) > 0. { "long" } else { "short" }) } else { "opposite entry".into() };
                match (opposite, market(o)[0], sides[o].has_order()) {
                    (Opposite::Ignore, ..) => {}
                    (Opposite::Reverse, _, true) => { if orders[o].is_none() { orders[o] = place(o, i); } }
                    // a reversal is one fill: exit and new entry at the same price, exempt from the same-bar re-entry rule
                    (Opposite::Reverse, (_, 0), false) => {
                        trades.push(pos.take().unwrap().1.trade(i, b.close[i], why, i, dir(s)));
                        risk.record(c, b, if single_entry { &trades[..previous] } else { &trades }, &mut events);
                        if !risk.blocked(c, b, &trades, &pos, i) {
                            pos = sized(o, Pos::open(sides[o], i, b.close[i], i, "reverse", dir(o)), &mut events, &b.date[i]);
                        }
                        if pos.is_none() { trades.last_mut().unwrap().reason = "opposite entry".into(); } // only the closing half happened
                    }
                    // one fill: both halves at the new side's entry field and delay
                    (Opposite::Reverse, (px, delay), false) => if i + delay <= to { pending_exit = Some((i, i + delay, why, px)); pending_entry = Some((o, i, i + delay, "reverse", px)); },
                    (Opposite::Exit, ..) => match market(s)[1] {
                        (_, 0) if !x.same_bar && pos.as_ref().is_some_and(|(_, p)| p.e == i) => {}
                        (_, 0) => trades.push(pos.take().unwrap().1.trade(i, b.close[i], why, i, dir(s))),
                        (px, delay) => if i + delay <= to { pending_exit = Some((i, i + delay, why, px)); },
                    },
                }
                risk.record(c, b, if single_entry { &trades[..previous] } else { &trades }, &mut events);
                continue;
            }
        }
        // scale-in (after the opposite side, spec §6.2 step 3): the held side's entry fires again → the next leg (market fill), spaced and price-filtered (spec §6.1)
        if let (Some((s, p)), None, None, false) = (pos.as_mut(), &pending_exit, pending_add, risk_block) {
            let (s, d) = (*s, dir(*s));
            if let Some(si) = sides[s].exec.scale_in.as_ref().filter(|si| p.adds.len() + 1 < si.legs.len() && want.contains(&s) && i - p.last.0 >= si.min_bars) {
                let ok = match si.price { LegPrice::Any => true, LegPrice::Better => d * (b.close[i] - p.last.1) < 0., LegPrice::Worse => d * (b.close[i] - p.last.1) > 0. };
                let w = p.base * si.legs[p.adds.len() + 1];
                match (ok, market(s)[0]) {
                    (false, _) => {}
                    (true, (_, 0)) => { p.add(i, b.close[i], w); add_signal[s] = Some(i); }
                    (true, (px, delay)) => if i + delay <= to { pending_add = Some((i + delay, w, s, p.e, px)); add_signal[s] = Some(i); },
                }
            }
        }
        // a position closed on this bar blocks a new entry of its own side only: the other side may still enter (AmiBroker:
        // Sell and Short on one bar exit the long and open the short)
        let flat = if shares_open { pos.is_none() || pending_exit.is_some() } else { pos.is_none() && (!exited || x.reenter_on_exit_bar || sides.len() == 2) };
        let reopens = |s: usize| exited && !shares_open && !x.reenter_on_exit_bar && trades.last().is_some_and(|t| (t.dir < 0.) == sides[s].exec.short);
        let may_enter = flat && pending_entry.is_none() && !blocked;
        // Both sides firing while flat: two order sides each rest an order (a channel breakout); otherwise it is ambiguous
        // and nothing is placed (spec §6.1). One order side rests its order; one market side enters and cancels a resting
        // order of the other side.
        // re-entry delays drop a waiting side's entry signal (the other side may still enter)
        let want: Vec<usize> = want.into_iter().filter(|&s| !waiting(s, i, &trades) && !reopens(s)).collect();
        // a market entry never fills before the pending exit of the position it follows (per-side prices and delays)
        let before_exit = |s: usize| pending_exit.as_ref().is_some_and(|e| { let (px, d) = market(s)[0]; (i + d, px != Px::Open) < (e.1, e.3 != Px::Open) });
        if may_enter {
            match *want.as_slice() {
                [a, z] if sides[a].has_order() && sides[z].has_order() => for s in [a, z] { if orders[s].is_none() { orders[s] = place(s, i); } },
                [s] if sides[s].has_order() => if orders[s].is_none() { orders[s] = place(s, i); },
                [s] if before_exit(s) => {}
                [s] => {
                    orders = [None, None];
                    let (d, side) = (dir(s), sides[s]);
                    match market(s)[0] {
                        (_, 0) => if !exited_on(&trades, i) { pos = sized(s, Pos::open(side, i, b.close[i], i, "close", d), &mut events, &b.date[i]); },
                        (px, delay) => if i + delay <= to { pending_entry = Some((s, i, i + delay, kind(px), px)); },
                    }
                }
                _ => {}
            }
        }
        if single_entry && i == from {
            for (s, accepted) in attempt.accepted.iter_mut().enumerate().take(sides.len()) {
                *accepted = pos.as_ref().is_some_and(|(side, p)| *side == s && p.sig == i)
                    || pending_entry.is_some_and(|e| e.0 == s && e.1 == i)
                    || orders[s].as_ref().is_some_and(|order| order.sig == i);
            }
        }
        if single_entry && attempt.accepted.iter().any(|&accepted| accepted) && trades.len() == previous
            && pos.is_none() && pending_entry.is_none() && orders.iter().all(Option::is_none) {
            attempt.until = i.saturating_sub(1);
            break;
        }
    }
    if let (Some(r), true) = (rec, from <= to) { r.push(snapshot(&sides, &pos, to)); } // the loop ends at `last`
    if let Some((s, p)) = pos {
        // AFL DEAD STOCK BACKTEST YES: the symbol's last bar sells at its close (a delisted stock exits), not an open mark
        let dead = x.dead_stock && to + 1 == b.len();
        let t = p.trade(to, b.close[to], if dead { "execution.dead_stock: last bar" } else { "open" }.into(), to, dir(s));
        trades.push(Trade { open: !dead, ..t });
    }
    (trades.into_iter().skip(previous).collect(), events, attempt)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab::rules::Op;
    use crate::lab::series::{RCond, Val};
    use crate::lab::testdata::from_ohlc;

    fn on(bars: &[usize]) -> Vec<f64> { (0..10).map(|i| if bars.contains(&i) { 1. } else { 0. }).collect() }
    fn rule(signal: Vec<f64>) -> RCond { RCond { lhs: Val::Arr(signal), op: Op::Gt, rhs: Val::Const(0.5), label: "rule".into() } }
    fn held_at_least(n: f64) -> RCond { RCond { lhs: Val::Held, op: Op::Ge, rhs: Val::Const(n), label: format!("bars_held >= {n}") } }
    /// Open = 100 + i, close = 100.5 + i, so fills are identifiable by price.
    fn bars() -> Bars { from_ohlc(&(0..10).map(|i| { let o = 100. + i as f64; (o, o + 1., o - 1., o + 0.5) }).collect::<Vec<_>>()) }

    #[test] fn entry_signal_at_close_fills_next_open() {
        let c = Compiled::new(vec![rule(on(&[2]))], vec![held_at_least(2.)]);
        let t = simulate(&c, &bars(), 0, 9);
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px), (3, 103.)); // signal bar 2 → open of bar 3
        // bars_held is 0 on the fill bar: 2 at the close of bar 5 → exit at the open of bar 6
        assert_eq!((t[0].signal_i, t[0].exit_i, t[0].exit_px, t[0].open), (5, 6, 106., false));
        assert_eq!(t[0].reason, "bars_held >= 2");
    }
    #[test] fn bars_held_from_the_signal_bar_exits_one_bar_earlier_with_next_open_fills() {
        // signal bar 2, fill bar 3: counted from bar 2, bars_held is 2 at bar 4's close → exit at the open of bar 5
        let c = Compiled { exec: Exec { held_from_signal: true, ..Exec::default() }, ..Compiled::new(vec![rule(on(&[2]))], vec![held_at_least(2.)]) };
        let t = simulate(&c, &bars(), 0, 9);
        assert_eq!((t[0].legs[0].i, t[0].exit_i, t[0].exit_px), (3, 5, 105.));
        // close fills: the signal bar is the fill bar, so nothing changes
        let base = |held_from_signal| simulate(&Compiled { exec: Exec { held_from_signal, ..close_fill() }, ..Compiled::new(vec![rule(on(&[2]))], vec![held_at_least(2.)]) }, &bars(), 0, 9);
        assert_eq!(base(true)[0].exit_i, base(false)[0].exit_i);
        for (v, ok) in [(r#""signal""#, true), (r#""fill""#, true), (r#""entry""#, false), ("1", false)] {
            let s = format!(r#"{{"v":1,"entry":{{"all":[{{"lhs":{{"s":"close"}},"op":">","rhs":{{"value":1}}}}]}},"exit":{{"any":[{{"lhs":{{"s":"bars_held"}},"op":">=","rhs":{{"value":5}}}}]}},"execution":{{"bars_held_from":{v}}}}}"#);
            assert_eq!(crate::lab::rules::parse_spec(&s).is_ok(), ok, "{v}");
        }
    }
    #[test] fn exit_fills_before_a_same_bar_reentry() {
        let c = Compiled::new(vec![rule(on(&[1, 4]))], vec![rule(on(&[4]))]);
        let t = simulate(&c, &bars(), 0, 9);
        assert_eq!(t.len(), 2);
        assert_eq!((t[0].legs[0].i, t[0].exit_i), (2, 5));
        assert_eq!((t[1].legs[0].i, t[1].legs[0].px), (5, 105.)); // re-entry at the same open, after the exit
        assert!(crate::trade_validation::check(&t, 0, 9, 0.0005).is_ok());
    }
    #[test] fn entries_need_all_exits_any_and_no_pyramiding() {
        let c = Compiled::new(vec![rule(on(&[1, 2, 3, 6])), rule(on(&[1, 3, 6]))], vec![rule(on(&[7])), rule(on(&[4]))]);
        let t = simulate(&c, &bars(), 0, 9);
        assert_eq!(t.iter().map(|t| (t.legs[0].i, t.exit_i)).collect::<Vec<_>>(), vec![(2, 5), (7, 8)]);
        assert_eq!(t[0].reason, "rule");
    }
    #[test] fn open_position_at_the_end_is_marked_open() {
        let c = Compiled::new(vec![rule(on(&[7]))], vec![rule(on(&[]))]);
        let t = simulate(&c, &bars(), 0, 9);
        assert_eq!((t[0].legs[0].i, t[0].exit_i, t[0].exit_px, t[0].open, t[0].reason.as_str()), (8, 9, 109.5, true, "open"));
    }
    #[test] fn last_bar_signal_and_pre_window_signal_do_not_trade() {
        let c = Compiled::new(vec![rule(on(&[1, 9]))], vec![rule(on(&[]))]);
        assert!(simulate(&c, &bars(), 2, 9).is_empty());
    }
    #[test] fn gaps_fill_at_the_gapped_open() {
        let mut b = bars();
        b.open[6] = 90.; b.low[6] = 89.; // gap down through the prior lows
        let c = Compiled::new(vec![rule(on(&[2]))], vec![rule(on(&[5]))]);
        let t = simulate(&c, &b, 0, 9);
        assert_eq!((t[0].exit_i, t[0].exit_px), (6, 90.));
    }
    // ---- Customize: close fills, next-open exits, short, limit entries, price exits (spec 2026-10-16 §5)
    use crate::lab::rules::{Dist, Exec, Fill, Operand};
    fn with(entry: &[usize], exit: &[usize], exec: Exec) -> Compiled { Compiled { exec, ..Compiled::new(vec![rule(on(entry))], vec![rule(on(exit))]) } }
    fn close_fill() -> Exec { Exec { fill: Fill::Close, exit_fill: Fill::Close, ..Exec::default() } }
    fn fills(t: &[Trade]) -> Vec<(usize, f64, usize, f64)> { t.iter().map(|t| (t.legs[0].i, t.legs[0].px, t.exit_i, t.exit_px)).collect() }

    #[test] fn close_fill_uses_signal_closes_and_skips_exits_on_the_entry_bar() {
        // exit rule true on the entry bar 2 is ignored (book rule); it fires at bar 4's close
        let t = simulate(&with(&[2, 4, 6], &[2, 4], close_fill()), &bars(), 0, 9);
        // no re-entry at the close that exited (bar 4); the next entry is bar 6, still open at the end
        assert_eq!(fills(&t), vec![(2, 102.5, 4, 104.5), (6, 106.5, 9, 109.5)]);
        assert_eq!((t[0].entry_kind, t[0].signal_i, t[1].open), ("close", 4, true));
        assert!(crate::trade_validation::check(&t, 0, 9, 0.0005).is_ok());
    }
    #[test] fn reenter_on_exit_bar_buys_again_at_the_close_that_sold() {
        // AFL bar loop with the exit block first: sell at bar 4's close and buy again at that close
        let t = simulate(&with(&[2, 4, 6], &[2, 4], Exec { reenter_on_exit_bar: true, ..close_fill() }), &bars(), 0, 9);
        assert_eq!(fills(&t), vec![(2, 102.5, 4, 104.5), (4, 104.5, 9, 109.5)]);
        assert!(crate::trade_validation::check(&t, 0, 9, 0.0005).is_ok());
        // a stop at the open of the exit bar: the entry still fills at that bar's close
        let mut b = bars();
        b.low[5] = 90.;
        let x = Exec { stop_loss: Some(Dist::Pct(5.)), reenter_on_exit_bar: true, ..close_fill() };
        let t = simulate(&with(&[2, 5], &[], x), &b, 0, 9);
        assert_eq!((t[0].exit_i, t[1].legs[0].i, t[1].legs[0].px), (5, 5, b.close[5]));
        let parsed = |e: &str| crate::lab::rules::parse_spec(&format!(r#"{{"v":1,"entry":{{"all":[{{"lhs":{{"s":"close"}},"op":">","rhs":{{"value":1}}}}]}},"exit":{{"any":[{{"lhs":{{"s":"bars_held"}},"op":">=","rhs":{{"value":5}}}}]}},"execution":{{{e}}}}}"#)).map(|s| s.exec.reenter_on_exit_bar);
        assert_eq!((parsed("").unwrap(), parsed(r#""reenter_on_exit_bar":true"#).unwrap()), (false, true));
        assert!(parsed(r#""reenter_on_exit_bar":1"#).is_err());
    }
    #[test] fn close_fill_with_next_open_exit_may_reenter_at_the_exit_bars_close() {
        let exec = Exec { exit_fill: Fill::NextOpen, ..close_fill() };
        let t = simulate(&with(&[1, 3, 4], &[3], exec), &bars(), 0, 9);
        // exit signal at bar 3's close (no entry that bar: the position is still open) → open of 4; entry at 4's close
        assert_eq!(fills(&t), vec![(1, 101.5, 4, 104.), (4, 104.5, 9, 109.5)]);
        assert_eq!(t[0].signal_i, 3);
    }
    #[test] fn exit_on_the_last_bar_close_is_inside_the_window() {
        let t = simulate(&with(&[2], &[9], close_fill()), &bars(), 0, 9);
        assert_eq!((t[0].exit_i, t[0].exit_px, t[0].open), (9, 109.5, false));
    }
    #[test] fn short_positions_mirror_long_ones() {
        let t = simulate(&with(&[2], &[5], Exec { short: true, ..Exec::default() }), &bars(), 0, 9);
        assert_eq!((t[0].dir, t[0].legs[0].px, t[0].exit_px), (-1., 103., 106.));
        assert!(t[0].ret(0.) < 0.); // price rose against the short
    }
    #[test] fn limit_entry_fills_on_a_touch_at_the_better_price_and_otherwise_expires() {
        let exec = Exec { limit: Some(Dist::Pct(1.)), exit_fill: Fill::Close, ..Exec::default() };
        // bar 2 close 102.5 → limit 101.475; bar 3 low 102 does not touch: the order expires (no carry-over)
        assert!(simulate(&with(&[2], &[6], exec.clone()), &bars(), 0, 9).is_empty());
        let mut late = bars();
        late.low[4] = 101.; // a later touch must not fill an expired order
        assert!(simulate(&with(&[2], &[6], exec.clone()), &late, 0, 9).is_empty());
        let mut b = bars();
        b.low[3] = 101.;
        let t = simulate(&with(&[2], &[6], exec.clone()), &b, 0, 9);
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].entry_kind), (3, 101.475, "limit"));
        b.open[3] = 100.5; b.low[3] = 100.; // gap below the limit: filled at the open
        assert_eq!(simulate(&with(&[2], &[6], exec.clone()), &b, 0, 9)[0].legs[0].px, 100.5);
        // short limits sit above the close and fill on the high
        let mut s = bars();
        s.high[3] = 103.5; // the low (102) is below the limit, but only the high counts for a short
        assert!(simulate(&with(&[2], &[6], Exec { short: true, ..exec.clone() }), &s, 0, 9).is_empty());
        s.high[3] = 104.;
        let t = simulate(&with(&[2], &[6], Exec { short: true, ..exec }), &s, 0, 9);
        assert_eq!((t[0].dir, t[0].legs[0].px), (-1., 103.525));
    }
    #[test] fn a_limit_fill_bar_can_exit_at_its_close_and_blocks_a_new_order() {
        let mut b = bars();
        b.low[3] = 101.;
        b.low[4] = 102.; // would touch a limit placed from bar 3 (102.465) if one were allowed
        let exec = Exec { limit: Some(Dist::Pct(1.)), exit_fill: Fill::Close, ..Exec::default() };
        let t = simulate(&with(&[2, 3], &[3], exec), &b, 0, 9);
        assert_eq!(fills(&t), vec![(3, 101.475, 3, 103.5)]); // no new limit from bar 3's entry signal
    }
    #[test] fn a_limit_without_atr_yet_places_no_order() {
        let mut c = with(&[2], &[6], Exec { limit: Some(Dist::Atr { mult: 1., length: 14 }), exit_fill: Fill::Close, ..Exec::default() });
        c.atr.insert(14, vec![f64::NAN; 10]);
        let mut b = bars();
        b.low[3] = 0.5;
        assert!(simulate(&c, &b, 0, 9).is_empty());
    }
    #[test] fn stop_and_target_fill_at_their_levels_or_the_gapped_open() {
        let exec = Exec { stop_loss: Some(Dist::Pct(2.)), target: Some(Dist::Pct(3.)), ..close_fill() };
        // entry close 102.5 → stop 100.45, target 105.575
        let mut b = bars();
        b.low[4] = 100.;
        let t = simulate(&with(&[2, 4], &[], exec.clone()), &b, 0, 9);
        assert_eq!((t.len(), t[0].exit_i, t[0].signal_i), (1, 4, 4));
        assert_eq!((t[0].exit_px, t[0].reason.as_str()), (100.45, "exit.stop_loss"));
        let t = simulate(&with(&[2], &[], exec.clone()), &bars(), 0, 9); // highs reach 105.575 on bar 5 (high 106)
        assert_eq!((t[0].exit_i, t[0].exit_px, t[0].reason.as_str()), (5, 105.575, "exit.target"));
        let mut g = bars();
        g.open[3] = 99.; g.low[3] = 98.; // gap through the stop
        let t = simulate(&with(&[2], &[], exec.clone()), &g, 0, 9);
        assert_eq!((t[0].exit_px, t[0].reason.as_str()), (99., "exit.stop_loss (gap at the open)"));
        let mut g = bars();
        g.open[3] = 107.; g.high[3] = 108.; // gap through the target
        let t = simulate(&with(&[2], &[], exec), &g, 0, 9);
        assert_eq!((t[0].exit_px, t[0].reason.as_str()), (107., "exit.target (gap at the open)"));
    }
    #[test] fn stop_and_target_inside_one_bar_take_the_stop() {
        let exec = Exec { stop_loss: Some(Dist::Pct(2.)), target: Some(Dist::Pct(3.)), ..close_fill() };
        let mut b = bars();
        b.low[3] = 100.; b.high[3] = 106.;
        let t = simulate(&with(&[2], &[], exec), &b, 0, 9);
        assert_eq!((t[0].exit_i, t[0].exit_px, t[0].reason.as_str()), (3, 100.45, "exit.stop_loss"));
    }
    #[test] fn a_limit_fill_bar_assumes_the_stop_but_never_the_target() {
        let exec = Exec { limit: Some(Dist::Pct(1.)), stop_loss: Some(Dist::Pct(1.)), target: Some(Dist::Pct(1.)), exit_fill: Fill::Close, ..Exec::default() };
        let mut b = bars();
        b.low[3] = 101.; b.high[3] = 110.; // limit 101.475 fills; target 102.48975 inside the bar is not taken
        let t = simulate(&with(&[2], &[], exec.clone()), &b, 0, 9);
        assert_eq!((t[0].legs[0].i, t[0].exit_i, t[0].reason.as_str()), (3, 4, "exit.target (gap at the open)"));
        b.low[3] = 100.; // low also below the stop 100.46025: the stop is assumed hit after the fill
        let t = simulate(&with(&[2], &[], exec), &b, 0, 9);
        assert_eq!((t[0].exit_i, t[0].reason.as_str()), (3, "exit.stop_loss"));
        assert!((t[0].exit_px - 100.46025).abs() < 1e-9);
        let mut b = bars();
        b.low[3] = 101.; b.open[4] = 102.; b.low[4] = 101.9; // after the fill bar the target is live again
        let t = simulate(&with(&[2], &[], Exec { limit: Some(Dist::Pct(1.)), stop_loss: Some(Dist::Pct(1.)), target: Some(Dist::Pct(1.)), exit_fill: Fill::Close, ..Exec::default() }), &b, 0, 9);
        assert_eq!((t[0].exit_i, t[0].reason.as_str()), (4, "exit.target"));
    }
    #[test] fn trailing_level_comes_from_bars_already_closed() {
        let exec = Exec { trailing: Some(Dist::Pct(2.)), ..close_fill() };
        let mut b = bars();
        // entry close 102.5 at bar 2. Bar 3 high 103.9 → level for bar 4 = 103.9 * 0.98 = 101.822.
        // Bar 3's own low 101.6 is below its own high's level but above the level known at its open (102.5 * 0.98 = 100.45).
        b.high[3] = 103.9; b.low[3] = 101.6;
        b.low[4] = 101.8; // touches 101.822 → exit at the level on bar 4
        let t = simulate(&with(&[2], &[], exec), &b, 0, 9);
        assert_eq!((t[0].exit_i, t[0].reason.as_str()), (4, "exit.trailing"));
        assert!((t[0].exit_px - 101.822).abs() < 1e-9);
    }
    #[test] fn atr_distances_are_read_at_the_signal_bar() {
        let mut c = with(&[2], &[], Exec { stop_loss: Some(Dist::Atr { mult: 2., length: 14 }), ..Exec::default() });
        c.atr.insert(14, vec![f64::NAN, f64::NAN, 1., 50., 50., 50., 50., 50., 50., 50.]);
        let mut b = bars();
        b.low[4] = 100.9; // stop = open of bar 3 (103) - 2 x ATR(bar 2 = 1) = 101; ATR 50 on the fill bar is not used
        let t = simulate(&c, &b, 0, 9);
        assert_eq!((t[0].legs[0].i, t[0].exit_i, t[0].exit_px), (3, 4, 101.));
        c.atr.insert(14, vec![f64::NAN; 10]); // ATR still warming up: no level, no stop
        assert!(simulate(&c, &b, 0, 9)[0].open);
    }
    #[test] fn short_levels_mirror_long_ones() {
        let exec = Exec { short: true, stop_loss: Some(Dist::Pct(2.)), target: Some(Dist::Pct(3.)), ..close_fill() };
        // short at the close 102.5 → stop 104.55 above, target 99.425 below; bar 4's high 105 reaches the stop
        let t = simulate(&with(&[2], &[], exec.clone()), &bars(), 0, 9);
        assert_eq!((t[0].dir, t[0].exit_i, t[0].reason.as_str()), (-1., 4, "exit.stop_loss"));
        assert!((t[0].exit_px - 104.55).abs() < 1e-9);
        let mut b = bars();
        b.low[3] = 99.;
        let t = simulate(&with(&[2], &[], exec), &b, 0, 9);
        assert_eq!((t[0].exit_i, t[0].reason.as_str()), (3, "exit.target"));
        assert!((t[0].exit_px - 99.425).abs() < 1e-9);
    }
    #[test] fn a_next_open_fill_can_stop_out_on_its_own_bar() {
        let mut b = bars();
        b.low[3] = 101.; // fill at the open 103, stop 101.97
        let t = simulate(&with(&[2], &[], Exec { stop_loss: Some(Dist::Pct(1.)), ..Exec::default() }), &b, 0, 9);
        assert_eq!((t[0].legs[0].i, t[0].exit_i, t[0].reason.as_str()), (3, 3, "exit.stop_loss"));
        assert!((t[0].exit_px - 101.97).abs() < 1e-9);
    }
    #[test] fn trailing_atr_is_read_at_the_previous_close() {
        let mut c = with(&[2], &[], Exec { trailing: Some(Dist::Atr { mult: 1., length: 14 }), ..close_fill() });
        c.atr.insert(14, vec![f64::NAN, f64::NAN, 1., 1., 50., 50., 50., 50., 50., 50.]);
        let t = simulate(&c, &bars(), 0, 9);
        assert_eq!((t[0].exit_i, t[0].exit_px, t[0].reason.as_str()), (4, 103., "exit.trailing"));
    }
    #[test] fn the_tighter_of_stop_and_trailing_wins() {
        let exec = Exec { stop_loss: Some(Dist::Pct(2.)), trailing: Some(Dist::Pct(1.)), ..close_fill() };
        let mut b = bars();
        b.low[4] = 102.5;
        let t = simulate(&with(&[2], &[], exec), &b, 0, 9);
        assert_eq!((t[0].exit_i, t[0].reason.as_str()), (4, "exit.trailing"));
        assert!((t[0].exit_px - 102.96).abs() < 1e-9);
    }
    #[test] fn a_limit_fill_bars_high_does_not_raise_the_trailing_best() {
        let exec = Exec { limit: Some(Dist::Pct(1.)), trailing: Some(Dist::Pct(2.)), exit_fill: Fill::Close, ..Exec::default() };
        let mut b = bars();
        b.low[3] = 101.; b.low[4] = 101.5;
        let t = simulate(&with(&[2], &[], exec), &b, 0, 9);
        assert_eq!((t[0].legs[0].i, t[0].open), (3, true));
    }
    #[test] fn short_trailing_tracks_lows() {
        let exec = Exec { short: true, trailing: Some(Dist::Pct(2.)), ..close_fill() };
        let t = simulate(&with(&[2], &[], exec), &bars(), 0, 9);
        assert_eq!((t[0].exit_i, t[0].reason.as_str()), (4, "exit.trailing"));
        assert!((t[0].exit_px - 104.04).abs() < 1e-9);
    }
    #[test] fn price_exits_come_before_close_rule_exits() {
        let exec = Exec { stop_loss: Some(Dist::Pct(2.)), ..close_fill() };
        let mut b = bars();
        b.low[4] = 100.;
        let t = simulate(&with(&[2], &[4], exec), &b, 0, 9);
        assert_eq!((t[0].exit_i, t[0].exit_px, t[0].reason.as_str()), (4, 100.45, "exit.stop_loss"));
    }
    #[test] fn candle_stop_sits_at_the_signal_candle_low_or_high() {
        // long at bar 2's close 102.5: stop = bar 2's low 101, reached intraday on bar 4
        let mut b = bars();
        b.low[4] = 100.;
        let mut c = with(&[2], &[], Exec { stop_loss: Some(Dist::Candle), ..close_fill() });
        c.candle = b.low.clone();
        let t = simulate(&c, &b, 0, 9);
        assert_eq!((t[0].exit_i, t[0].exit_px, t[0].reason.as_str()), (4, 101., "exit.stop_loss"));
        // short: stop = bar 2's high 103; bar 3 opens at it
        let mut c = with(&[2], &[], Exec { short: true, stop_loss: Some(Dist::Candle), ..close_fill() });
        c.candle = bars().high;
        let t = simulate(&c, &bars(), 0, 9);
        assert_eq!((t[0].exit_i, t[0].exit_px), (3, 103.));
    }
    #[test] fn future_bars_never_change_past_trades() {
        use crate::lab::series::{compile, Cache, Frames};
        let specs = [
            r#"{"v":1,"entry":{"all":[{"lhs":{"s":"rsi","p":{"length":2}},"op":"<","rhs":{"value":20}}]},"exit":{"any":[{"lhs":{"s":"rsi","p":{"length":2}},"op":">","rhs":{"value":70}}]}}"#,
            r#"{"v":1,"entry":{"all":[{"lhs":{"s":"rsi","p":{"length":2}},"op":"<","rhs":{"value":20}}]},"exit":{"any":[],"stop_loss":{"pct":2},"target":{"pct":3}},"execution":{"fill":"close"}}"#,
            r#"{"v":1,"entry":{"all":[{"lhs":{"s":"close"},"op":">","rhs":{"s":"sma","p":{"length":5}}}]},"exit":{"any":[{"lhs":{"s":"bars_held"},"op":">=","rhs":{"value":8}}],"trailing":{"atr":2,"atr_length":10}}}"#,
            r#"{"v":1,"direction":"short","entry":{"all":[{"lhs":{"s":"rsi","p":{"length":2}},"op":">","rhs":{"value":80}}],"limit":{"atr":0.4,"atr_length":10}},"exit":{"any":[{"lhs":{"s":"rsi","p":{"length":2}},"op":"<","rhs":{"value":40}}],"stop_loss":{"atr":3}},"execution":{"exit_fill":"close"}}"#,
            // Phase 7: two sides (reverse / opposite exit), resting stop and stop-limit orders, `at` levels, valid_bars, delay, edge
            r#"{"v":1,"direction":"both","entry":{"all":[{"lhs":{"s":"rsi","p":{"length":2}},"op":"<","rhs":{"value":15}}]},"exit":{"any":[{"lhs":{"s":"bars_held"},"op":">=","rhs":{"value":12}}]},"short_side":{"entry":{"all":[{"lhs":{"s":"rsi","p":{"length":2}},"op":">","rhs":{"value":85}}]},"exit":{"any":[{"lhs":{"s":"bars_held"},"op":">=","rhs":{"value":12}}]}}}"#,
            r#"{"v":1,"direction":"both","entry":{"all":[{"lhs":{"s":"rsi","p":{"length":2}},"op":"<","rhs":{"value":15}}]},"exit":{"any":[{"lhs":{"s":"bars_held"},"op":">=","rhs":{"value":12}}]},"short_side":{"entry":{"all":[{"lhs":{"s":"rsi","p":{"length":2}},"op":">","rhs":{"value":85}}]},"exit":{"any":[{"lhs":{"s":"bars_held"},"op":">=","rhs":{"value":12}}]}},"execution":{"opposite":"exit","delay_bars":3,"entry_on":"edge"}}"#,
            r#"{"v":1,"direction":"both","entry":{"all":[{"lhs":{"s":"close"},"op":">","rhs":{"value":0}}],"stop":{"at":{"s":"highest","p":{"length":10}}},"valid_bars":3},"exit":{"any":[],"stop_loss":{"pct":5}},"short_side":{"entry":{"all":[{"lhs":{"s":"close"},"op":">","rhs":{"value":0}}],"stop":{"at":{"s":"lowest","p":{"length":10}}},"valid_bars":3},"exit":{"any":[],"stop_loss":{"pct":5}}}}"#,
            r#"{"v":1,"entry":{"all":[{"lhs":{"s":"rsi","p":{"length":2}},"op":">","rhs":{"value":60}}],"stop":{"points":0.3},"valid_bars":2},"exit":{"any":[{"lhs":{"s":"bars_held"},"op":">=","rhs":{"value":4}}]}}"#,
            r#"{"v":1,"entry":{"all":[{"lhs":{"s":"close"},"op":">","rhs":{"s":"sma","p":{"length":5}}}],"stop":{"pct":0.5},"limit":{"pct":0},"valid_bars":2},"exit":{"any":[{"lhs":{"s":"bars_held"},"op":">=","rhs":{"value":5}}]},"execution":{"delay_bars":2,"entry_on":"edge"}}"#,
            // Phase 7 exits: trailing activation, breakeven, take-profits, min_bars, both intrabar paths, one and two sides
            r#"{"v":1,"entry":{"all":[{"lhs":{"s":"rsi","p":{"length":2}},"op":"<","rhs":{"value":20}}]},"exit":{"any":[{"lhs":{"s":"bars_held"},"op":">=","rhs":{"value":15}}],"stop_loss":{"pct":4},"trailing":{"atr":1.5,"atr_length":10,"activate":{"atr":1,"atr_length":10}},"breakeven":{"after":{"pct":1.5},"plus":{"points":0.2}},"take_profits":[{"pct":2,"size":0.3},{"atr":2,"atr_length":10,"size":0.3}],"min_bars":3},"execution":{"intrabar":"ohlc_path"}}"#,
            r#"{"v":1,"direction":"short","entry":{"all":[{"lhs":{"s":"rsi","p":{"length":2}},"op":">","rhs":{"value":80}}]},"exit":{"any":[{"lhs":{"s":"rsi","p":{"length":2}},"op":"<","rhs":{"value":30}}],"stop_loss":{"pct":3},"breakeven":{"after":{"atr":1,"atr_length":10}},"take_profits":[{"pct":1.5,"size":0.5}],"trailing":{"pct":2,"activate":{"pct":1}},"min_bars":2},"execution":{"fill":"close"}}"#,
            r#"{"v":1,"direction":"both","entry":{"all":[{"lhs":{"s":"rsi","p":{"length":2}},"op":"<","rhs":{"value":15}}]},"exit":{"any":[],"stop_loss":{"pct":3},"target":{"pct":4},"take_profits":[{"pct":2,"size":0.5}]},"short_side":{"entry":{"all":[{"lhs":{"s":"rsi","p":{"length":2}},"op":">","rhs":{"value":85}}]},"exit":{"any":[],"trailing":{"pct":2,"activate":{"pct":1}},"breakeven":{"after":{"pct":1}}}},"execution":{"intrabar":"ohlc_path"}}"#,
            // Phase 7 scale-in legs (next-open and close fills, price filters) and risk / equity sizing
            r#"{"v":1,"entry":{"all":[{"lhs":{"s":"rsi","p":{"length":2}},"op":"<","rhs":{"value":30}}],"scale_in":{"legs":[0.4,0.3,0.3],"min_bars":2,"price":"better"}},"exit":{"any":[{"lhs":{"s":"rsi","p":{"length":2}},"op":">","rhs":{"value":75}}],"stop_loss":{"atr":2,"atr_length":10}},"execution":{"sizing":{"risk_pct":1}}}"#,
            r#"{"v":1,"direction":"both","entry":{"all":[{"lhs":{"s":"close"},"op":">","rhs":{"s":"sma","p":{"length":5}}}],"scale_in":{"legs":[0.5,0.25,0.25],"price":"worse"}},"exit":{"any":[{"lhs":{"s":"bars_held"},"op":">=","rhs":{"value":10}}]},"short_side":{"entry":{"all":[{"lhs":{"s":"close"},"op":"<","rhs":{"s":"sma","p":{"length":20}}}],"scale_in":{"legs":[0.5,0.5]}},"exit":{"any":[{"lhs":{"s":"bars_held"},"op":">=","rhs":{"value":10}}]}},"execution":{"fill":"close","sizing":{"pct_equity":80}}}"#,
            r#"{"v":1,"entry":{"all":[{"lhs":{"s":"close"},"op":">","rhs":{"s":"sma","p":{"length":10}}}],"scale_in":{"legs":[0.3,0.3,0.4],"price":"worse"}},"exit":{"any":[{"lhs":{"s":"close"},"op":"<","rhs":{"s":"sma","p":{"length":10}}}]},"execution":{"delay_bars":2}}"#,
            // Phase 7 re-entry and risk rules: cooldown, max trades per period, loss-streak pause, drawdown stop (with resting orders)
            r#"{"v":1,"entry":{"all":[{"lhs":{"s":"rsi","p":{"length":2}},"op":"<","rhs":{"value":40}}]},"exit":{"any":[{"lhs":{"s":"rsi","p":{"length":2}},"op":">","rhs":{"value":60}}],"stop_loss":{"pct":1}},"execution":{"cooldown":{"bars":4,"after":"loss"},"max_trades":{"count":1,"per":"W"}}}"#,
            r#"{"v":1,"direction":"both","entry":{"all":[{"lhs":{"s":"rsi","p":{"length":2}},"op":"<","rhs":{"value":20}}]},"exit":{"any":[{"lhs":{"s":"bars_held"},"op":">=","rhs":{"value":6}}]},"short_side":{"entry":{"all":[{"lhs":{"s":"rsi","p":{"length":2}},"op":">","rhs":{"value":80}}]},"exit":{"any":[{"lhs":{"s":"bars_held"},"op":">=","rhs":{"value":6}}]}},"execution":{"risk":{"max_consecutive_losses":2,"pause_bars":10,"max_drawdown_pct":25}}}"#,
            r#"{"v":1,"direction":"both","entry":{"all":[{"lhs":{"s":"close"},"op":">","rhs":{"value":0}}],"stop":{"at":{"s":"highest","p":{"length":5}}},"valid_bars":3},"exit":{"any":[],"stop_loss":{"pct":2}},"short_side":{"entry":{"all":[{"lhs":{"s":"close"},"op":">","rhs":{"value":0}}],"stop":{"at":{"s":"lowest","p":{"length":5}}},"valid_bars":3},"exit":{"any":[],"stop_loss":{"pct":2}}},"execution":{"cooldown":{"bars":3},"risk":{"max_consecutive_losses":3,"pause_bars":8}}}"#,
            // AmiBroker Stops: ExitAtStop 2 / 0 (next-open exits), stops from the bar after entry, N-bar priority, no same-bar re-entry
            r#"{"v":1,"entry":{"all":[{"lhs":{"s":"rsi","p":{"length":2}},"op":"<","rhs":{"value":30}}]},"exit":{"any":[{"lhs":{"s":"bars_held"},"op":">=","rhs":{"value":6}},{"lhs":{"s":"rsi","p":{"length":2}},"op":">","rhs":{"value":70}}],"stop_loss":{"pct":2},"target":{"pct":3},"trailing":{"pct":2}},"execution":{"exit_at_stop":{"stop_loss":2,"target":0,"trailing":2,"bars":2},"activate_stops_immediately":false,"nbar_has_priority":true,"allow_same_bar_exit":false}}"#,
        ];
        // every leg filled up to bar k (entries and scale-in legs, with their weights)
        let legs_upto = |t: &[Trade], k: usize| t.iter().flat_map(|t| t.legs.iter().filter(move |l| l.i <= k).map(move |l| (l.i, l.px, l.w, t.dir))).collect::<Vec<_>>();
        let full = crate::lab::testdata::walk(400, 5, false);
        for text in specs {
            let spec = crate::lab::rules::parse_spec(text).unwrap();
            let run_s = |s: &crate::lab::rules::Spec, b: &Bars| simulate(&compile(s, &Frames::new(b.clone()), &mut Cache::new()).unwrap(), b, 0, b.len() - 1);
            let run = |b: &Bars| run_s(&spec, b);
            let want = run(&full);
            // the re-entry and risk rules must bind on this data, or the spec tests nothing
            let mut free = spec.clone();
            (free.exec.cooldown, free.exec.max_trades, free.exec.risk) = (None, None, Risk::default());
            if free != spec { assert_ne!(fills(&run_s(&free, &full)), fills(&want), "{text}: the re-entry rules never bind"); }
            if spec.exec.risk.max_dd_pct.is_some() {
                let ev = simulate_events(&compile(&spec, &Frames::new(full.clone()), &mut Cache::new()).unwrap(), &full, 0, full.len() - 1).1;
                assert!(ev.iter().any(|e| e.contains("drawdown")), "{text}: the drawdown stop never triggers: {ev:?}");
            }
            assert!(want.len() > 3, "{text}: only {} trades", want.len());
            assert!(spec.exec.scale_in.is_none() || want.iter().any(|t| t.legs.len() > 1), "{text}: no scale-in leg to test");
            for k in 30usize..398 {
                let mut alt = full.clone();
                for i in k + 1..alt.len() { for v in [&mut alt.open, &mut alt.high, &mut alt.low, &mut alt.close] { v[i] *= 0.7; } }
                let done = |t: &[Trade]| fills(&t.iter().filter(|t| !t.open && t.exit_i <= k).cloned().collect::<Vec<_>>());
                let cut = run(&alt);
                assert_eq!(done(&cut), done(&want), "{text}: bars after {k} changed earlier trades");
                assert_eq!(legs_upto(&cut, k), legs_upto(&want, k), "{text}: bars after {k} changed a leg filled by then");
                // An order or next-open fill on bar k+1 reads only that bar's open, high and low: moving its close (and every
                // later bar) never changes an entry made up to k+1 (close fills read the close and are skipped).
                // Likewise a price exit (stop, trailing, breakeven, target, take-profit pieces) on bar k+1 uses only levels known
                // before it opened.
                if k + 2 >= full.len() { continue; }
                alt.open[k + 1] = full.open[k + 1]; alt.high[k + 1] = full.high[k + 1]; alt.low[k + 1] = full.low[k + 1];
                alt.close[k + 1] = (full.high[k + 1] + full.low[k + 1]) / 2.;
                let got = run(&alt);
                if spec.exec.fill != crate::lab::rules::Fill::Close {
                    let entries = |t: &[Trade]| t.iter().filter(|t| t.legs[0].i <= k + 1).map(|t| (t.legs[0].i, t.legs[0].px, t.dir)).collect::<Vec<_>>();
                    assert_eq!(entries(&got), entries(&want), "{text}: the close of bar {} moved an entry filled on it", k + 1);
                    assert_eq!(legs_upto(&got, k + 1), legs_upto(&want, k + 1), "{text}: the close of bar {} moved a leg filled on it", k + 1);
                }
                let priced = |t: &[Trade]| t.iter().filter(|t| !t.open && t.exit_i <= k + 1 && ["exit.stop_loss", "exit.trailing", "exit.breakeven", "exit.target"].iter().any(|p| t.reason.starts_with(p)))
                    .map(|t| (t.legs[0].i, t.legs[0].px, t.exit_i, t.exit_px, t.exits.clone())).collect::<Vec<_>>();
                assert_eq!(priced(&got), priced(&want), "{text}: the close of bar {} moved a price exit on it", k + 1);
                // A one-sided order entry on bar k+1 fills at a price set by its level and the open: widening that bar's
                // high and low outward (open fixed) keeps it filled at the same price.
                if spec.short_side.is_some() { continue; }
                let mut wide = full.clone();
                let r = full.high[k + 1] - full.low[k + 1];
                wide.high[k + 1] += r; wide.low[k + 1] -= r.min(full.low[k + 1] / 2.);
                let got = run(&wide);
                // scale-in legs filling at bar k+1's open were decided at bar k's close: its high and low never change them
                let adds = |t: &[Trade]| t.iter().flat_map(|t| t.legs[1..].iter().filter(|l| l.i == k + 1).map(|l| (l.i, l.px, l.w))).collect::<Vec<_>>();
                if spec.exec.fill != crate::lab::rules::Fill::Close { assert_eq!(adds(&got), adds(&want), "{text}: a wider bar {} moved a scale-in leg", k + 1); }
                for t in want.iter().filter(|t| t.legs[0].i == k + 1 && ["limit", "stop", "stop_limit"].contains(&t.entry_kind)) {
                    let key = (t.legs[0].i, t.legs[0].px, t.entry_kind);
                    assert!(got.iter().any(|g| (g.legs[0].i, g.legs[0].px, g.entry_kind) == key), "{text}: a wider bar {} moved the order fill {key:?}", k + 1);
                }
            }
        }
    }

    // ---- Phase 7: two sides, reversal, opposite exit, conflict (spec §6.1)
    fn both(long_in: &[usize], short_in: &[usize], exec: Exec) -> Compiled {
        let mut c = with(long_in, &[], exec.clone());
        c.other = Some(Box::new(with(short_in, &[], Exec { short: true, ..exec })));
        c
    }
    #[test] fn reversal_at_the_next_open_closes_and_opens_at_one_price() {
        let t = simulate(&both(&[1], &[4], Exec::default()), &bars(), 0, 9);
        assert_eq!(fills(&t), vec![(2, 102., 5, 105.), (5, 105., 9, 109.5)]);
        assert_eq!((t[0].dir, t[0].reason.as_str(), t[1].dir, t[1].entry_kind, t[1].open), (1., "reverse to short", -1., "reverse", true));
        assert!(crate::trade_validation::check(&t, 0, 9, 0.0005).is_ok());
    }
    #[test] fn reversal_at_the_close_is_one_fill_and_exempt_from_the_reentry_block() {
        let t = simulate(&both(&[1, 6], &[4], close_fill()), &bars(), 0, 9);
        assert_eq!(fills(&t), vec![(1, 101.5, 4, 104.5), (4, 104.5, 6, 106.5), (6, 106.5, 9, 109.5)]);
        assert_eq!((t[1].dir, t[2].dir, t[2].entry_kind), (-1., 1., "reverse"));
    }
    #[test] fn opposite_exit_only_closes_and_ignore_keeps_the_position() {
        let exit = Exec { opposite: Opposite::Exit, ..Exec::default() };
        let t = simulate(&both(&[1], &[4, 6], exit), &bars(), 0, 9);
        // short entry at 4 only closes the long (open of 5); the next short signal (6) opens a short at 7's open
        assert_eq!(fills(&t), vec![(2, 102., 5, 105.), (7, 107., 9, 109.5)]);
        assert_eq!((t[0].reason.as_str(), t[1].dir), ("opposite entry", -1.));
        let t = simulate(&both(&[1], &[4], Exec { opposite: Opposite::Ignore, ..Exec::default() }), &bars(), 0, 9);
        assert_eq!(fills(&t), vec![(2, 102., 9, 109.5)]);
    }
    #[test] fn both_entries_on_one_flat_bar_enter_nothing() {
        let t = simulate(&both(&[2, 5], &[2], Exec::default()), &bars(), 0, 9);
        assert_eq!(fills(&t), vec![(6, 106., 9, 109.5)]);
    }
    #[test] fn one_sided_specs_run_the_same_path() {
        // a single long side never looks at `other`; the pinned-output test covers every template and v1 spec
        let t = simulate(&with(&[1, 4], &[3], Exec::default()), &bars(), 0, 9);
        assert_eq!(fills(&t), vec![(2, 102., 4, 104.), (5, 105., 9, 109.5)]);
    }

    // ---- Phase 7: stop, stop-limit, `at` levels, valid_bars, delay, edge, reversal orders (spec §6.1–§6.2)
    fn ordered(entry: &[usize], exit: &[usize], exec: Exec) -> Compiled { with(entry, exit, Exec { exit_fill: Fill::Close, ..exec }) }
    #[test] fn stop_entries_fill_at_the_level_or_the_gapped_open() {
        let stop = Exec { stop: Some(Dist::Pct(1.)), ..Exec::default() }; // bar 2 close 102.5 → stop 103.525
        let t = simulate(&ordered(&[2], &[6], stop.clone()), &bars(), 0, 9);
        assert_eq!((fills(&t), t[0].entry_kind), (vec![(3, 103.525, 6, 106.5)], "stop"));
        let mut g = bars();
        g.open[3] = 104.; g.high[3] = 105.; // gaps over the stop: filled at the open
        assert_eq!(simulate(&ordered(&[2], &[6], stop.clone()), &g, 0, 9)[0].legs[0].px, 104.);
        let mut short = bars();
        short.low[3] = 101.; // short stop below the close: 101.475
        let t = simulate(&ordered(&[2], &[6], Exec { short: true, ..stop }), &short, 0, 9);
        assert_eq!((t[0].dir, t[0].legs[0].px), (-1., 101.475));
    }
    #[test] fn orders_rest_for_valid_bars_then_expire() {
        let mut b = bars();
        b.high[3] = 103.4; // below the 103.525 stop
        let one = Exec { stop: Some(Dist::Pct(1.)), ..Exec::default() };
        assert!(simulate(&ordered(&[2], &[7], one.clone()), &b, 0, 9).is_empty());
        let t = simulate(&ordered(&[2], &[7], Exec { valid_bars: 2, ..one }), &b, 0, 9);
        assert_eq!(fills(&t), vec![(4, 104., 7, 107.5)]); // bar 4 opens at 104, above the stop
    }
    #[test] fn stop_limit_fills_only_where_the_bar_proves_it() {
        let sl = |limit: Vec<f64>| { let mut c = ordered(&[2], &[6], Exec { stop: Some(Dist::Pct(1.)), limit: Some(Dist::Pct(0.)), ..Exec::default() }); if !limit.is_empty() { c.exec.limit = None; c.exec.limit_at = Some(Operand::Value(0.)); c.limit_at = Some(limit); } c };
        // stop 103.525 triggers inside bar 3 but the limit (102.5, the signal close) is below it: no proof of a fill
        assert!(simulate(&sl(vec![]), &bars(), 0, 9).is_empty());
        // triggered at the open (gap to 104) and the low comes back to the limit: filled at the limit, a limit-type bar
        let mut g = bars();
        g.open[3] = 104.; g.high[3] = 105.; g.low[3] = 102.;
        let t = simulate(&sl(vec![]), &g, 0, 9);
        assert_eq!((t[0].legs[0].px, t[0].entry_kind), (102.5, "stop_limit"));
        // limit above the stop: an intrabar trigger fills at the stop
        let t = simulate(&sl(vec![104.; 10]), &bars(), 0, 9);
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px), (3, 103.525));
    }
    #[test] fn at_levels_come_from_the_signal_bar_and_unknown_levels_place_nothing() {
        let mut c = ordered(&[2], &[7], Exec { stop_at: Some(Operand::Value(0.)), valid_bars: 2, ..Exec::default() });
        c.stop_at = Some(vec![f64::NAN, f64::NAN, 105., 1., 1., 1., 1., 1., 1., 1.]); // later values never move a resting order
        assert_eq!(fills(&simulate(&c, &bars(), 0, 9)), vec![(4, 105., 7, 107.5)]); // bar 3 high 104 < 105; bar 4 high 105
        c.stop_at = Some(vec![f64::NAN; 10]);
        assert!(simulate(&c, &bars(), 0, 9).is_empty());
    }
    #[test] fn delay_bars_moves_next_open_fills() {
        let t = simulate(&with(&[2, 8], &[6, 7], Exec { delay: 2, ..Exec::default() }), &bars(), 0, 9);
        // entry signal 2 → open of 4; exit signal 6 → open of 8 (bar 7's repeat does not move it); signal 8 + 2 is past the window
        assert_eq!(fills(&t), vec![(4, 104., 8, 108.)]);
    }
    #[test] fn edge_entries_need_a_false_to_true_turn() {
        let level = simulate(&with(&[1, 2, 3, 6], &[2], Exec::default()), &bars(), 0, 9);
        assert_eq!(fills(&level), vec![(2, 102., 3, 103.), (3, 103., 9, 109.5)]);
        let edge = simulate(&with(&[1, 2, 3, 6], &[2], Exec { edge: true, ..Exec::default() }), &bars(), 0, 9);
        assert_eq!(fills(&edge), vec![(2, 102., 3, 103.), (7, 107., 9, 109.5)]);
    }
    #[test] fn both_sides_rest_an_order_while_flat_and_the_touched_one_fills() {
        let mut c = with(&[2], &[], Exec { stop: Some(Dist::Pct(1.)), valid_bars: 3, ..Exec::default() });
        c.other = Some(Box::new(with(&[2], &[], Exec { short: true, stop: Some(Dist::Pct(1.)), valid_bars: 3, ..Exec::default() })));
        // bar 2 close 102.5: long stop 103.525 above, short stop 101.475 below; bar 3 (high 104, low 102) touches only the long
        let t = simulate(&c, &bars(), 0, 9);
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].dir), (3, 103.525, 1.));
        let mut wide = bars();
        wide.low[3] = 101.; // both touched on one bar: ambiguous, nothing fills; bar 4 (low 103) touches only the long
        let t = simulate(&c, &wide, 0, 9);
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].dir), (4, 104., 1.));
    }
    #[test] fn a_resting_reversal_order_flips_the_position_at_its_level() {
        let mut c = with(&[1], &[], Exec::default());
        c.other = Some(Box::new(with(&[4], &[], Exec { short: true, stop: Some(Dist::Pct(1.)), ..Exec::default() })));
        let mut b = bars();
        b.low[5] = 103.; // short stop below bar 4's close: 104.5 × 0.99 = 103.455
        let t = simulate(&c, &b, 0, 9);
        assert_eq!(fills(&t), vec![(2, 102., 5, 103.455), (5, 103.455, 9, 109.5)]);
        assert_eq!((t[0].reason.as_str(), t[1].dir, t[1].entry_kind), ("reverse to short", -1., "reverse"));
        assert!(crate::trade_validation::check(&t, 0, 9, 0.0005).is_ok());
    }

    // ---- Phase 7: trailing activation, breakeven, take-profits, min_bars, ohlc_path (spec §6.1–§6.3)
    #[test] fn trailing_arms_only_after_the_activation_level() {
        let exec = Exec { trailing: Some(Dist::Pct(2.)), trail_activate: Some(Dist::Pct(3.)), ..close_fill() };
        let mut b = bars();
        b.low[4] = 101.8; // would hit the unarmed 2% trail from bar 3's high (103.9 → 101.822), but the best (104) < 105.575
        b.high[3] = 103.9;
        let t = simulate(&with(&[2], &[], exec.clone()), &b, 0, 9);
        assert!(t[0].open);
        b.high[5] = 106.; b.low[6] = 103.8; // bar 5's high 106 ≥ 105.575 arms the trail; bar 6's level 106 × 0.98 = 103.88
        let t = simulate(&with(&[2], &[], exec), &b, 0, 9);
        assert_eq!((t[0].exit_i, t[0].reason.as_str()), (6, "exit.trailing"));
        assert!((t[0].exit_px - 103.88).abs() < 1e-9);
    }
    #[test] fn breakeven_moves_the_stop_once_the_best_price_is_far_enough() {
        let exec = Exec { stop_loss: Some(Dist::Pct(5.)), breakeven: Some((Dist::Pct(2.), Some(Dist::Points(0.5)))), ..close_fill() };
        let mut b = bars(); // entry close 102.5; after 104.55 is reached by bar 3's high 104; bar 4's high 105 arms it
        b.low[5] = 102.9; // the breakeven stop is 103 (entry + 0.5); the 5% stop (97.375) would not be touched
        let t = simulate(&with(&[2], &[], exec), &b, 0, 9);
        assert_eq!((t[0].exit_i, t[0].exit_px, t[0].reason.as_str()), (5, 103., "exit.breakeven"));
    }
    #[test] fn take_profits_scale_out_and_the_rest_exits_by_rule() {
        let exec = Exec { take_profits: vec![(Dist::Pct(1.), 0.5), (Dist::Pct(3.), 0.25)], ..close_fill() };
        // entry close 102.5: TP1 103.525 on bar 3 (high 104), TP2 105.575 on bar 5 (high 106); the rule exit closes the rest at 7's close
        let t = simulate(&with(&[2], &[7], exec), &bars(), 0, 9);
        assert_eq!(t[0].exits, vec![(3, 103.525, 0.5), (5, 105.575, 0.25), (7, 107.5, 0.25)]);
        assert!((t[0].exit_px - (103.525 * 0.5 + 105.575 * 0.25 + 107.5 * 0.25)).abs() < 1e-9);
        assert!(crate::trade_validation::check(&t, 0, 9, 0.0005).is_ok());
    }
    #[test] fn min_bars_delays_rule_exits_but_not_stops() {
        let t = simulate(&with(&[2], &[3, 4, 5], Exec { min_bars: 3, ..close_fill() }), &bars(), 0, 9);
        assert_eq!((t[0].exit_i, t[0].reason.as_str()), (5, "rule"));
        let mut b = bars();
        b.low[3] = 100.;
        let t = simulate(&with(&[2], &[], Exec { min_bars: 3, stop_loss: Some(Dist::Pct(2.)), ..close_fill() }), &b, 0, 9);
        assert_eq!((t[0].exit_i, t[0].reason.as_str()), (3, "exit.stop_loss"));
    }
    #[test] fn ohlc_path_takes_the_nearer_extreme_first() {
        let exec = Exec { stop_loss: Some(Dist::Pct(2.)), target: Some(Dist::Pct(3.)), ..close_fill() };
        let mut b = bars(); // entry close 102.5: stop 100.45, target 105.575
        b.open[3] = 105.; b.high[3] = 106.; b.low[3] = 100.; // open nearer the high: O → H → L → C, the target first
        assert_eq!(simulate(&with(&[2], &[], exec.clone()), &b, 0, 9)[0].reason, "exit.stop_loss"); // default: stop first
        let t = simulate(&with(&[2], &[], Exec { ohlc_path: true, ..exec.clone() }), &b, 0, 9);
        assert_eq!((t[0].exit_px, t[0].reason.as_str()), (105.575, "exit.target"));
        b.open[3] = 101.; // open nearer the low: O → L → H → C, the stop first in both modes
        assert_eq!(simulate(&with(&[2], &[], Exec { ohlc_path: true, ..exec }), &b, 0, 9)[0].reason, "exit.stop_loss");
    }

    // ---- Phase 7 batch 3, fix round 1
    /// Long and short stop orders (1%, valid 3 bars) from bar 2: the long fills on bar 3 (103.525); bar 4's low 101 touches
    /// the short's 101.475, which may act only under `opposite: reverse`.
    #[test] fn ignore_and_exit_never_reverse_through_a_resting_order() {
        let mk = |opposite: Opposite| {
            let mut c = with(&[2], &[], Exec { stop: Some(Dist::Pct(1.)), valid_bars: 3, opposite, ..Exec::default() });
            c.other = Some(Box::new(with(&[2], &[], Exec { short: true, stop: Some(Dist::Pct(1.)), valid_bars: 3, opposite, ..Exec::default() })));
            c
        };
        let mut b = bars();
        b.low[4] = 101.;
        let t = simulate(&mk(Opposite::Reverse), &b, 0, 9);
        assert_eq!((t.len(), t[1].legs[0].i, t[1].dir), (2, 4, -1.));
        for opposite in [Opposite::Ignore, Opposite::Exit] {
            let t = simulate(&mk(opposite), &b, 0, 9);
            assert_eq!((t.len(), t[0].dir, t[0].open, t[0].legs[0].px), (1, 1., true, 103.525), "{opposite:?}");
        }
    }
    /// Long at bar 2's open 102 (target or take-profit 1% = 103.02); short reversal stop from bar 2's close at 101.475.
    /// Bar 3 reaches both (high 104, low 101). stop_first: the adverse reversal comes first. ohlc_path: O→H→L (open 103)
    /// reaches the favourable level first, O→L→H (open 102) the reversal.
    #[test] fn an_adverse_reversal_order_comes_before_targets_and_take_profits() {
        let mk = |exec: Exec| {
            let mut c = with(&[1], &[], exec.clone());
            c.other = Some(Box::new(with(&[2], &[], Exec { short: true, stop: Some(Dist::Pct(1.)), ohlc_path: exec.ohlc_path, ..Exec::default() })));
            c
        };
        let lvl = 102. + 102. * 1. / 100.;
        let (mut hl, mut lh) = (bars(), bars());
        hl.low[3] = 101.;
        lh.low[3] = 101.; lh.open[3] = 102.;
        let target = Exec { target: Some(Dist::Pct(1.)), ..Exec::default() };
        let tp = Exec { take_profits: vec![(Dist::Pct(1.), 0.5)], ..Exec::default() };
        for (exec, b) in [(target.clone(), &hl), (tp.clone(), &hl), (Exec { ohlc_path: true, ..target.clone() }, &lh), (Exec { ohlc_path: true, ..tp.clone() }, &lh)] {
            let t = simulate(&mk(exec.clone()), b, 0, 9);
            assert_eq!(fills(&t), vec![(2, 102., 3, 101.475), (3, 101.475, 9, 109.5)], "{exec:?}");
            assert!(t[0].exits.is_empty() && t[0].reason == "reverse to short");
            assert!(crate::trade_validation::check(&t, 0, 9, 0.0005).is_ok());
        }
        // ohlc_path, O→H→L: the target closes the long at 103.02 and no short opens on that bar
        let t = simulate(&mk(Exec { ohlc_path: true, ..target }), &hl, 0, 9);
        assert_eq!((fills(&t), t[0].reason.as_str()), (vec![(2, 102., 3, lvl)], "exit.target"));
        // ohlc_path, O→H→L: the take-profit books half at 103.02, then the reversal closes the rest at 101.475
        let t = simulate(&mk(Exec { ohlc_path: true, ..tp }), &hl, 0, 9);
        assert_eq!(t[0].exits, vec![(3, lvl, 0.5), (3, 101.475, 0.5)]);
        assert_eq!((t[1].legs[0].i, t[1].legs[0].px, t[1].dir, t[1].entry_kind), (3, 101.475, -1., "reverse"));
        assert!(crate::trade_validation::check(&t, 0, 9, 0.0005).is_ok());
        // the adverse group goes by the level a move from the open (102) reaches first, in both modes (low 100):
        // a stop-loss of 1.5% (100.47) lies beyond the reversal at 101.475; one of 0.5% (101.49) comes before it
        lh.low[3] = 100.; lh.low[2] = 101.6; // the entry bar stays above both levels
        for ohlc_path in [false, true] {
            let t = simulate(&mk(Exec { stop_loss: Some(Dist::Pct(1.5)), ohlc_path, ..Exec::default() }), &lh, 0, 9);
            assert_eq!(fills(&t), vec![(2, 102., 3, 101.475), (3, 101.475, 9, 109.5)], "{ohlc_path}");
            let t = simulate(&mk(Exec { stop_loss: Some(Dist::Pct(0.5)), ohlc_path, ..Exec::default() }), &lh, 0, 9);
            assert_eq!((t.len(), t[0].exit_i, t[0].exit_px, t[0].reason.as_str()), (1, 3, 102. - 102. * 0.5 / 100., "exit.stop_loss"), "{ohlc_path}");
        }
    }
    /// N4: the open (101) gaps through the short reversal stop (101.475) but not the long's stop-loss (99.96): the
    /// reversal fills at the open, before any favourable event of the bar, in both modes.
    #[test] fn an_adverse_reversal_gapped_at_the_open_fills_there() {
        let mk = |exec: Exec| {
            let mut c = with(&[1], &[], Exec { stop_loss: Some(Dist::Pct(2.)), ..exec.clone() });
            c.other = Some(Box::new(with(&[2], &[], Exec { short: true, stop: Some(Dist::Pct(1.)), ohlc_path: exec.ohlc_path, ..Exec::default() })));
            c
        };
        let mut b = bars();
        b.open[3] = 101.; b.high[3] = 102.; b.low[3] = 99.;
        let t = simulate(&mk(Exec::default()), &b, 0, 9);
        assert_eq!((t[0].exit_i, t[0].exit_px, t[1].dir, t[1].legs[0].px), (3, 101., -1., 101.));
        // ohlc_path with the high nearer the open (102.8): the take-profit at 102.51 comes after the open's reversal
        b.high[3] = 102.8; b.high[2] = 102.5; // bar 2 (the entry bar) stays below the take-profit
        let t = simulate(&mk(Exec { ohlc_path: true, take_profits: vec![(Dist::Pct(0.5), 0.5)], ..Exec::default() }), &b, 0, 9);
        assert_eq!((t[0].exit_i, t[0].exit_px, t[0].exits.len(), t[1].dir, t[1].legs[0].px), (3, 101., 0, -1., 101.));
    }
    /// N6: delay 3, the long fills on bar 4 (stop-loss 102.96) and its exit rule on bar 5 sets an exit for bar 8. Bar 6's
    /// low 102.5 hits the stop-loss but not the short's resting stop (102.41, from bar 4); bar 7's low 102 fills it. The
    /// cleared delayed exit must not close the short on bar 8.
    #[test] fn a_price_exit_cancels_its_delayed_exit() {
        let mut c = with(&[1], &[5], Exec { delay: 3, stop_loss: Some(Dist::Pct(1.)), ..Exec::default() });
        c.other = Some(Box::new(with(&[4], &[], Exec { short: true, stop: Some(Dist::Pct(2.)), valid_bars: 5, delay: 3, ..Exec::default() })));
        let mut b = bars();
        b.low[6] = 102.5; b.low[7] = 102.;
        let t = simulate(&c, &b, 0, 9);
        assert_eq!((t[0].reason.as_str(), t[0].exit_i, t[0].exit_px), ("exit.stop_loss", 6, 104. - 104. * 1. / 100.));
        assert_eq!((t.len(), t[1].dir, t[1].open, t[1].legs[0].i, t[1].legs[0].px), (2, -1., true, 7, 104.5 - 104.5 * 2. / 100.));
    }
    /// delay 3: the long fills on bar 4, its exit rule on bar 5 sets an exit for bar 8; the short reversal stop (from bar 4,
    /// 103.455) fills on bar 6. The long's delayed exit must not close the short.
    #[test] fn a_delayed_exit_belongs_to_its_own_position() {
        let mut c = with(&[1], &[5], Exec { delay: 3, ..Exec::default() });
        c.other = Some(Box::new(with(&[4], &[], Exec { short: true, stop: Some(Dist::Pct(1.)), valid_bars: 5, delay: 3, ..Exec::default() })));
        let mut b = bars();
        b.low[6] = 103.;
        let t = simulate(&c, &b, 0, 9);
        assert_eq!(fills(&t), vec![(4, 104., 6, 103.455), (6, 103.455, 9, 109.5)]);
        assert!(t[1].open && t[1].dir == -1.);
        // delay 2: a reversal is set on bar 3 for bar 5, but the long's stop closes it on bar 4: the short is a plain entry
        let mut c = with(&[1], &[], Exec { delay: 2, stop_loss: Some(Dist::Pct(1.)), ..Exec::default() });
        c.other = Some(Box::new(with(&[3], &[], Exec { short: true, delay: 2, ..Exec::default() })));
        let mut b = bars();
        b.low[4] = 101.;
        let t = simulate(&c, &b, 0, 9);
        assert_eq!((t[0].exit_i, t[0].reason.as_str()), (4, "exit.stop_loss"));
        assert_eq!((t[1].legs[0].i, t[1].legs[0].px, t[1].dir, t[1].entry_kind), (5, 105., -1., "next_open"));
    }
    #[test] fn trailing_activation_ignores_the_current_bar() {
        let mut b = bars();
        b.high[4] = 106.; b.low[4] = 101.5; // 106 ≥ 105.575 only inside bar 4: the trail is not armed on bar 4
        let t = simulate(&with(&[2], &[], Exec { trailing: Some(Dist::Pct(2.)), trail_activate: Some(Dist::Pct(3.)), ..close_fill() }), &b, 0, 9);
        assert!(t[0].open);
    }
    #[test] fn a_limit_fill_bar_books_no_take_profit() {
        let mut b = bars();
        b.low[3] = 101.; // limit 101.475 fills on bar 3; its high 104 may precede the fill; bar 4 opens at 104 above the TP
        let t = simulate(&with(&[2], &[6], Exec { limit: Some(Dist::Pct(1.)), take_profits: vec![(Dist::Pct(1.), 0.5)], exit_fill: Fill::Close, ..Exec::default() }), &b, 0, 9);
        assert_eq!(t[0].exits[0], (4, 104., 0.5));
    }
    #[test] fn the_stop_comes_before_take_profits() {
        let mut b = bars();
        b.low[3] = 100.; // stop 100.45 and take-profit 103.525 both inside bar 3: the stop, no piece
        let t = simulate(&with(&[2], &[], Exec { stop_loss: Some(Dist::Pct(2.)), take_profits: vec![(Dist::Pct(1.), 0.5)], ..close_fill() }), &b, 0, 9);
        assert_eq!((t[0].exit_i, t[0].exit_px, t[0].exits.len()), (3, 100.45, 0));
    }
    /// One side market (long), one side orders (short stop 1%, valid 3 bars).
    #[test] fn mixed_sides_market_wins_and_conflicts_place_nothing() {
        let mk = |long_in: &[usize]| {
            let mut c = with(long_in, &[], Exec::default());
            c.other = Some(Box::new(with(&[2], &[], Exec { short: true, stop: Some(Dist::Pct(1.)), valid_bars: 3, ..Exec::default() })));
            c
        };
        let mut b = bars();
        b.low[3] = 101.; b.low[4] = 101.; // both would touch the short stop at 101.475
        // both fire on bar 2 while flat: nothing is placed
        assert!(simulate(&mk(&[2]), &b, 0, 9).is_empty());
        // the short order rests from bar 2; b.low[3] stays above it; the long's market entry on bar 3 cancels it
        b.low[3] = 102.;
        let t = simulate(&mk(&[3]), &b, 0, 9);
        assert_eq!((fills(&t), t[0].dir), (vec![(4, 104., 9, 109.5)], 1.));
    }

    // ---- Phase 7: scale-in legs and unit sizing (spec §6.1, §7.4)
    use crate::lab::rules::{LegPrice, ScaleIn, Sizing};
    fn legs(t: &Trade) -> Vec<(usize, f64, f64)> { t.legs.iter().map(|l| (l.i, l.px, l.w)).collect() }
    #[test] fn scale_in_adds_legs_on_repeated_signals() {
        let si = |price| Some(ScaleIn { legs: vec![0.5, 0.3, 0.2], min_bars: 1, price });
        let t = simulate(&with(&[2, 3, 5, 6], &[7], Exec { scale_in: si(LegPrice::Any), ..close_fill() }), &bars(), 0, 9);
        assert_eq!(legs(&t[0]), vec![(2, 102.5, 0.5), (3, 103.5, 0.3), (5, 105.5, 0.2)]); // the fourth signal finds no leg left
        assert!(crate::trade_validation::check(&t, 0, 9, 0.0005).is_ok());
        let t = simulate(&with(&[2, 3, 5], &[7], Exec { scale_in: si(LegPrice::Better), ..close_fill() }), &bars(), 0, 9);
        assert_eq!(legs(&t[0]).len(), 1); // closes only rise: never a better price for a long
        let t = simulate(&with(&[2, 4], &[7], Exec { scale_in: si(LegPrice::Any), ..Exec::default() }), &bars(), 0, 9);
        assert_eq!(legs(&t[0]), vec![(3, 103., 0.5), (5, 105., 0.3)]); // next-open legs
    }
    #[test] fn unit_sizing_scales_the_position() {
        let full = simulate(&with(&[2], &[6], close_fill()), &bars(), 0, 9);
        let half = simulate(&with(&[2], &[6], Exec { sizing: Sizing::PctEquity(50.), ..close_fill() }), &bars(), 0, 9);
        assert!((half[0].ret(0.) - full[0].ret(0.) / 2.).abs() < 1e-12);
        // risk 1% with a 2% stop → half a unit; with no stop level yet (ATR warming up) no trade is opened
        let risk = simulate(&with(&[2], &[6], Exec { sizing: Sizing::RiskPct(1.), stop_loss: Some(Dist::Pct(2.)), ..close_fill() }), &bars(), 0, 9);
        assert!((risk[0].legs[0].w - 0.5).abs() < 1e-12);
        let mut c = with(&[2], &[6], Exec { sizing: Sizing::RiskPct(1.), stop_loss: Some(Dist::Atr { mult: 1., length: 14 }), ..close_fill() });
        c.atr.insert(14, vec![f64::NAN; 10]);
        assert!(simulate(&c, &bars(), 0, 9).is_empty());
    }
    #[test] fn scale_in_decides_at_the_signal_close() {
        // next-open legs: the price filter compares the signal bar's close with the last leg; the fill bar is never read
        let c = with(&[2, 4], &[7], Exec { scale_in: Some(ScaleIn { legs: vec![0.5, 0.5], min_bars: 1, price: LegPrice::Worse }), ..Exec::default() });
        // entry at bar 3's open 103; bar 4's close 104.5 is above it → the leg fills at bar 5's open
        assert_eq!(legs(&simulate(&c, &bars(), 0, 9)[0]), vec![(3, 103., 0.5), (5, 105., 0.5)]);
        let mut b = bars();
        (b.open[5], b.high[5], b.low[5], b.close[5]) = (102.5, 102.8, 102., 102.6); // the fill bar lies wholly below the last leg
        assert_eq!(legs(&simulate(&c, &b, 0, 9)[0]), vec![(3, 103., 0.5), (5, 102.5, 0.5)]);
    }
    #[test] fn risk_sizing_uses_the_stop_known_at_the_signal_bar() {
        let mut c = with(&[2], &[6], Exec { sizing: Sizing::RiskPct(0.5), stop_loss: Some(Dist::Atr { mult: 1., length: 14 }), ..Exec::default() });
        c.atr.insert(14, vec![f64::NAN, f64::NAN, 1., 50., 50., 50., 50., 50., 50., 50.]);
        // signal bar 2 (ATR 1), fill at bar 3's open 103: risk 1/103 → weight 0.5 / (100/103); ATR 50 on the fill bar is not used
        let w = simulate(&c, &bars(), 0, 9)[0].legs[0].w;
        assert!((w - 0.515).abs() < 1e-12, "{w}");
    }
    #[test] fn a_pending_leg_belongs_to_its_own_position() {
        // delay 2: the long (filled at bar 2) signals a leg on bar 3 for bar 5's open, but the short's resting stop
        // (placed on bar 2, 101.475) reverses the long on bar 4: the leg is dropped, never added to the short
        let si = Some(ScaleIn { legs: vec![0.5, 0.5], min_bars: 1, price: LegPrice::Any });
        let mut c = both(&[0, 3], &[2], Exec { delay: 2, scale_in: si, ..Exec::default() });
        let o = c.other.as_mut().unwrap();
        (o.exec.stop, o.exec.valid_bars) = (Some(Dist::Pct(1.)), 2);
        let mut b = bars();
        b.low[4] = 101.;
        let t = simulate(&c, &b, 0, 9);
        assert_eq!((legs(&t[0]), t[0].reason.as_str()), (vec![(2, 102., 0.5)], "reverse to short"));
        assert_eq!((t[1].dir, legs(&t[1])), (-1., vec![(4, 101.475, 0.5)]));
    }

    // ---- Phase 7: cooldown, max trades per period, loss-streak pause, drawdown stop (spec §6.1, §6.5)
    use crate::lab::rules::{After, Risk};
    fn losing_shorts(exec: Exec) -> Compiled { with(&[1, 3, 5, 7], &[2, 4, 6, 8], Exec { short: true, fill: Fill::Close, exit_fill: Fill::Close, ..exec }) }
    fn spans(t: &[Trade]) -> Vec<(usize, usize)> { t.iter().map(|t| (t.legs[0].i, t.exit_i)).collect() }
    #[test] fn cooldown_waits_after_the_named_exits() {
        // shorts in a rising market lose every time
        let t = simulate(&losing_shorts(Exec { cooldown: Some((3, After::Loss)), ..Exec::default() }), &bars(), 0, 9);
        assert_eq!(spans(&t), vec![(1, 2), (5, 6)]);
        assert_eq!(spans(&simulate(&losing_shorts(Exec { cooldown: Some((3, After::Win)), ..Exec::default() }), &bars(), 0, 9)).len(), 4);
    }
    #[test] fn max_trades_counts_entries_per_calendar_period() {
        // from_ohlc dates start Monday 2024-01-01: bars 0-6 are week 1, 7-9 week 2
        let t = simulate(&with(&[1, 3, 8], &[2, 4, 9], Exec { max_trades: Some((1, 1)), ..close_fill() }), &bars(), 0, 9);
        assert_eq!(spans(&t), vec![(1, 2), (8, 9)]);
    }
    #[test] fn a_loss_streak_pauses_and_a_drawdown_stops_new_entries() {
        let (t, ev) = simulate_events(&losing_shorts(Exec { risk: Risk { losses: Some((2, 3)), max_dd_pct: None }, ..Exec::default() }), &bars(), 0, 9);
        assert_eq!(spans(&t), vec![(1, 2), (3, 4), (7, 8)]); // paused for bars 4..6 after the second loss
        assert_eq!(ev.len(), 1);
        let (t, ev) = simulate_events(&losing_shorts(Exec { risk: Risk { losses: None, max_dd_pct: Some(1.5) }, ..Exec::default() }), &bars(), 0, 9);
        assert_eq!(spans(&t), vec![(1, 2), (3, 4)]); // two ~1% losses: 1.96% closed-equity drawdown
        assert!(ev[0].contains("no new entries after it"), "{ev:?}");
    }
    #[test] fn risk_state_reads_only_trades_closed_by_the_signal_bar() {
        // next-open: the losing short's exit (signalled on bar 3) fills at bar 4's open, sharing it with the re-entry signalled
        // on bar 3. The loss is unknown at bar 3's close, so neither a one-loss pause nor a loss cooldown blocks that re-entry.
        for exec in [Exec { risk: Risk { losses: Some((1, 5)), max_dd_pct: None }, ..Exec::default() }, Exec { cooldown: Some((3, After::Loss)), ..Exec::default() },
                     Exec { risk: Risk { losses: None, max_dd_pct: Some(0.5) }, ..Exec::default() }] {
            let t = simulate(&with(&[1, 3], &[3], Exec { short: true, ..exec }), &bars(), 0, 9);
            assert_eq!(spans(&t), vec![(2, 4), (4, 9)]);
            assert!(t[0].ret(0.) < 0.);
        }
    }
    #[test] fn the_drawdown_stop_reads_closed_trades_not_open_positions() {
        // spec §6.5: closed-trade equity. The long (102) is 12% under water at bar 4's close when the short signal reverses
        // it: the reversal still happens, and the drawdown counts once the long has closed (bar 5's open, 2024-01-06)
        let mut b = bars();
        (b.low[4], b.close[4], b.open[5], b.low[5]) = (89., 90., 95., 94.);
        let (t, ev) = simulate_events(&both(&[1], &[4], Exec { risk: Risk { losses: None, max_dd_pct: Some(3.) }, ..Exec::default() }), &b, 0, 9);
        assert_eq!(fills(&t), vec![(2, 102., 5, 95.), (5, 95., 9, 109.5)]);
        assert!(ev.len() == 1 && ev[0].contains("2024-01-06"), "{ev:?}");
    }
    #[test] fn a_risk_stop_never_reads_the_fill_bars_close() {
        // the reversal signalled on bar 4 fills at bar 5's open whatever bar 5's close does afterwards
        let c = both(&[1], &[4], Exec { risk: Risk { losses: Some((1, 5)), max_dd_pct: Some(3.) }, ..Exec::default() });
        let want = simulate(&c, &bars(), 0, 9);
        let mut b = bars();
        (b.low[5], b.close[5]) = (80., 81.); // the long would be 20% under water at this close
        assert_eq!(fills(&simulate(&c, &b, 0, 9)), fills(&want));
        assert_eq!(fills(&want), vec![(2, 102., 5, 105.), (5, 105., 9, 109.5)]);
    }
    #[test] fn max_trades_reads_the_signal_bars_period() {
        // bar 6 (Sunday 2024-01-07) is still in week 1, which already has an entry; the next bar starting week 2 does not matter
        let t = simulate(&with(&[1, 6], &[2, 7], Exec { max_trades: Some((1, 1)), ..close_fill() }), &bars(), 0, 9);
        assert_eq!(spans(&t), vec![(1, 2)]);
    }
    #[test] fn a_later_winner_does_not_end_a_loss_cooldown() {
        // the loss closes at bar 4's open (95); the re-entry there wins at bar 6's open, but bar 6 is still within 5 bars of the loss
        let mut b = bars();
        (b.open[4], b.low[4], b.high[4]) = (95., 94., 105.);
        let t = simulate(&with(&[1, 3, 6], &[3, 5], Exec { cooldown: Some((5, After::Loss)), ..Exec::default() }), &b, 0, 9);
        assert_eq!(spans(&t), vec![(2, 4), (4, 6)]);
    }
    #[test] fn a_drawdown_stop_cancels_a_delayed_entry() {
        // delay 2: the entry signalled on bar 4 would fill at bar 6's open, but the stop-loss on bar 5 trips the 2% drawdown stop
        let mut b = bars();
        b.low[5] = 95.;
        let (t, ev) = simulate_events(&with(&[1, 4], &[4], Exec { delay: 2, stop_loss: Some(Dist::Pct(3.)), risk: Risk { losses: None, max_dd_pct: Some(2.) }, ..Exec::default() }), &b, 0, 9);
        assert_eq!((t.len(), t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].reason.as_str()), (1, 3, 103., 5, "exit.stop_loss"));
        assert!((t[0].exit_px - 99.91).abs() < 1e-9);
        assert_eq!(ev.len(), 1);
    }
    #[test] fn a_resting_order_takes_its_levels_and_size_from_the_signal_bar() {
        // stop entry placed on bar 2 (103.525) fills on bar 3; the ATR stop and the risk size use ATR at bar 2 (1), not bar 3 (50)
        let mut c = ordered(&[2], &[6], Exec { stop: Some(Dist::Pct(1.)), stop_loss: Some(Dist::Atr { mult: 1., length: 14 }), sizing: Sizing::RiskPct(0.5), ..Exec::default() });
        c.atr.insert(14, vec![f64::NAN, f64::NAN, 1., 50., 50., 50., 50., 50., 50., 50.]);
        let t = simulate(&c, &bars(), 0, 9);
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].entry_kind, t[0].exit_i, t[0].reason.as_str()), (3, 103.525, "stop", 3, "exit.stop_loss"));
        assert!((t[0].exit_px - 102.525).abs() < 1e-9 && (t[0].legs[0].w - 0.5 * 1.03525).abs() < 1e-9, "{:?}", t[0]);
    }
    #[test] fn an_unsized_reversal_is_an_exit_and_an_event() {
        // risk sizing with ATR still warming up: the short half of the reversal cannot be sized, so only the long closes
        let mut c = both(&[1], &[4], Exec { sizing: Sizing::RiskPct(1.), stop_loss: Some(Dist::Atr { mult: 1., length: 14 }), ..Exec::default() });
        let atr = (0..10).map(|k| if k < 3 { 5. } else { f64::NAN }).collect::<Vec<_>>(); // long stop 97: never reached
        c.atr.insert(14, atr.clone());
        c.other.as_mut().unwrap().atr.insert(14, atr);
        let (t, ev) = simulate_events(&c, &bars(), 0, 9);
        assert_eq!((fills(&t), t[0].reason.as_str()), (vec![(2, 102., 5, 105.)], "opposite entry"));
        assert_eq!(ev, vec!["entry skipped: no stop distance on 2024-01-06".to_string()]);
    }
    #[test] fn a_blocked_bar_cancels_resting_orders() {
        // the short's reversal stop (placed on bar 2 at 101.475, valid to bar 5) would fill on bar 5 after the long's exit at
        // bar 4's open; the 3-bar cooldown after that exit cancels it instead of letting it open a position
        let mut c = both(&[1], &[2], Exec { cooldown: Some((3, After::Any)), ..Exec::default() });
        c.exit = vec![rule(on(&[3]))];
        let o = c.other.as_mut().unwrap();
        (o.exec.stop, o.exec.valid_bars) = (Some(Dist::Pct(1.)), 3);
        let mut b = bars();
        b.low[5] = 101.;
        assert_eq!(fills(&simulate(&c, &b, 0, 9)), vec![(2, 102., 4, 104.)]);
        c.exec.cooldown = None; // without the cooldown the order fills
        assert_eq!(simulate(&c, &b, 0, 9).len(), 2);
    }

    #[test] fn a_close_reversal_respects_the_loss_it_just_realized() {
        let mut b = bars();
        (b.close[4], b.low[4]) = (90., 89.);
        for exec in [
            Exec { risk: Risk { losses: None, max_dd_pct: Some(3.) }, ..close_fill() },
            Exec { risk: Risk { losses: Some((1, 5)), max_dd_pct: None }, ..close_fill() },
            Exec { cooldown: Some((5, After::Loss)), ..close_fill() },
        ] {
            let c = both(&[1], &[4], exec);
            let (t, events) = simulate_events(&c, &b, 0, 9);
            assert_eq!(t.len(), 1, "the realized loss must block the reversal's opening half");
            assert_eq!((t[0].exit_i, t[0].open, t[0].reason.as_str()), (4, false, "opposite entry"));
            if c.exec.cooldown.is_none() { assert_eq!(events.len(), 1); }
        }
    }
    #[test] fn a_projected_reversal_cannot_publish_a_future_risk_event() {
        let mut b = bars();
        (b.close[4], b.low[4]) = (90., 89.);
        let c = both(&[1], &[4], Exec {
            risk: Risk { losses: None, max_dd_pct: Some(3.) }, ..close_fill()
        });
        let (trades, events, _) = signal_events_from(&c, &b, 1, 9, None, Some(&[]));
        assert_eq!(trades[0].exit_i, 4);
        assert!(events.is_empty(), "only the actual execution loop may publish projected losses: {events:?}");
    }
    #[test] fn a_final_bar_realized_loss_reports_its_risk_event() {
        let c = with(&[1], &[9], Exec {
            short: true,
            risk: Risk { losses: None, max_dd_pct: Some(1.) },
            ..close_fill()
        });
        let (t, events) = simulate_events(&c, &bars(), 0, 9);
        assert_eq!((t.len(), t[0].exit_i, t[0].open), (1, 9, false));
        assert!(events.iter().any(|e| e.contains("drawdown reached 1%")));
    }

    // ---- AmiBroker Analysis settings › Trades / Stops: prices and delays per side, trailing % of profit, re-entry delay
    fn trades_at(entry: &[usize], exit: &[usize], market: [(Px, usize); 2], short: bool) -> Vec<Trade> {
        simulate(&with(entry, exit, Exec { short, market: Some(market), ..Exec::default() }), &bars(), 0, 9)
    }
    #[test] fn the_other_side_enters_on_the_bar_a_position_exits() {
        // AmiBroker Sell and Short on one bar (NIFTY 50, MA20 cross, long and short: 740 trades): the long sells at bar 4's
        // close and the short opens at that close; the long itself may not re-enter there
        let mut c = with(&[2, 4], &[4], close_fill());
        c.other = Some(Box::new(with(&[4], &[], Exec { short: true, ..close_fill() })));
        let t = simulate(&c, &bars(), 0, 9);
        assert_eq!((fills(&t), t[1].dir), (vec![(2, 102.5, 4, 104.5), (4, 104.5, 9, 109.5)], -1.));
    }
    #[test] fn an_exit_signal_before_a_delayed_fill_is_shifted_by_the_sell_delay() {
        // AmiBroker shifts sell signals as it shifts buys (NIFTY 50, close delay 1: bought 09-05-1996, sold 10-05-1996)
        // close delay 1: entry signal 2 fills at bar 3's close; bar 3's exit signal sells at bar 4's close
        assert_eq!(fills(&trades_at(&[2], &[3], [(Px::Close, 1), (Px::Close, 1)], false)), vec![(3, 103.5, 4, 104.5)]);
        // open delay 2: entry signal 2 fills at bar 4's open; bar 3's exit signal (before the fill) sells at bar 5's open
        assert_eq!(fills(&trades_at(&[2], &[3], [(Px::Open, 2), (Px::Open, 2)], false)), vec![(4, 104., 5, 105.)]);
        // an exit on the entry signal bar itself keeps the book rule: ignored
        assert!(trades_at(&[2], &[2], [(Px::Open, 1), (Px::Open, 1)], false)[0].open);
    }
    #[test] fn market_orders_fill_on_signal_plus_delay_at_the_chosen_field() {
        // long: buy at the high one bar after the signal (bar 2 → 3: 104), sell at the low two bars after (bar 5 → 7: 106)
        let t = trades_at(&[2], &[5], [(Px::High, 1), (Px::Low, 2)], false);
        assert_eq!((fills(&t), t[0].entry_kind, t[0].signal_i, t[0].reason.as_str()), (vec![(3, 104., 7, 106.)], "high", 5, "rule"));
        // short: short at the average (bar 3: 103 + 0.125), cover at the next bar's close (bar 6: 106.5)
        let t = trades_at(&[2], &[5], [(Px::Average, 1), (Px::Close, 1)], true);
        assert_eq!((fills(&t), t[0].entry_kind, t[0].dir), (vec![(3, 103.125, 6, 106.5)], "average", -1.));
        // open with delay 2, close with delay 0 (the signal bar's own close)
        let t = trades_at(&[2], &[5], [(Px::Open, 2), (Px::Close, 0)], false);
        assert_eq!((fills(&t), t[0].entry_kind), (vec![(4, 104., 5, 105.5)], "next_open"));
        // an entry at a late field opens after bar 5's rule exits, which still count, shifted by the delay (cover at bar 6's high)
        let t = trades_at(&[2], &[5, 6], [(Px::Low, 3), (Px::High, 1)], true);
        assert_eq!((fills(&t), t[0].entry_kind, t[0].dir, t[0].signal_i), (vec![(5, 104., 6, 107.)], "low", -1., 5));
        // the new form at today's settings gives today's trades
        assert_eq!(fills(&trades_at(&[2, 6], &[4], [(Px::Open, 1), (Px::Open, 1)], false)), fills(&simulate(&with(&[2, 6], &[4], Exec::default()), &bars(), 0, 9)));
        assert_eq!(fills(&trades_at(&[2, 6], &[4], [(Px::Close, 0), (Px::Close, 0)], false)), fills(&simulate(&with(&[2, 6], &[4], close_fill()), &bars(), 0, 9)));
    }
    #[test] fn average_is_the_mean_of_open_high_low_and_close() {
        let mut b = bars();
        (b.open[3], b.high[3], b.low[3], b.close[3]) = (100., 110., 96., 106.);
        let t = simulate(&with(&[2], &[], Exec { market: Some([(Px::Average, 1), (Px::Open, 1)]), ..Exec::default() }), &b, 0, 9);
        assert_eq!(t[0].legs[0].px, 103.);
    }
    #[test] fn a_reversal_fills_both_halves_at_the_new_sides_field_and_delay() {
        let mut c = both(&[1], &[4], Exec { market: Some([(Px::Open, 1), (Px::Open, 1)]), ..Exec::default() });
        c.other.as_mut().unwrap().exec.market = Some([(Px::Close, 2), (Px::Open, 1)]);
        let t = simulate(&c, &bars(), 0, 9);
        assert_eq!(fills(&t), vec![(2, 102., 6, 106.5), (6, 106.5, 9, 109.5)]);
        assert_eq!((t[0].reason.as_str(), t[1].entry_kind, t[1].dir), ("reverse to short", "reverse", -1.));
    }
    #[test] fn late_fields_fill_after_the_bars_price_exits() {
        // a sell at the next close is pre-empted by the stop-loss inside that bar
        let exec = Exec { market: Some([(Px::Open, 1), (Px::Close, 1)]), stop_loss: Some(Dist::Pct(5.)), ..Exec::default() };
        let mut b = bars();
        assert_eq!(fills(&simulate(&with(&[2], &[5], exec.clone()), &b, 0, 9)), vec![(3, 103., 6, 106.5)]);
        b.low[6] = 90.;
        let t = simulate(&with(&[2], &[5], exec), &b, 0, 9);
        assert_eq!((fills(&t), t[0].reason.as_str()), (vec![(3, 103., 6, 103. - 103. * 5. / 100.)], "exit.stop_loss"));
        // a buy at the high is not checked on its own bar (bar 3's low 102 is below its 1% stop 102.96), only from bar 4 on
        let t = simulate(&with(&[2], &[], Exec { market: Some([(Px::High, 1), (Px::Open, 1)]), stop_loss: Some(Dist::Pct(1.)), ..Exec::default() }), &bars(), 0, 9);
        assert_eq!((fills(&t), t[0].open), (vec![(3, 104., 9, 109.5)], true));
    }
    #[test] fn an_entry_never_fills_before_the_exit_it_follows() {
        // buy delay 2, sell delay 3: bar 4's exit fills at bar 7's open; bar 4's entry (bar 6) would precede it and is not
        // placed, bar 5's entry (bar 7) follows the exit at the same open
        let t = trades_at(&[1, 4, 5], &[4], [(Px::Open, 2), (Px::Open, 3)], false);
        assert_eq!(fills(&t), vec![(3, 103., 7, 107.), (7, 107., 9, 109.5)]);
    }
    fn falling() -> Bars { from_ohlc(&(0..10).map(|i| { let o = 100. - i as f64; (o, o + 1., o - 1., o + 0.5) }).collect::<Vec<_>>()) }
    #[test] fn trailing_percent_of_profit_long_and_short() {
        // long from bar 2's close 102.5; peak 104 after bar 3 → stop 104 − 50% × 1.5 = 103.25, bar 4's low 103 reaches it
        let t = simulate(&with(&[2], &[], Exec { trailing: Some(Dist::ProfitPct(50.)), ..close_fill() }), &bars(), 0, 9);
        assert_eq!((fills(&t), t[0].reason.as_str()), (vec![(2, 102.5, 4, 103.25)], "exit.trailing"));
        // no open profit, no stop: a falling long stays open where a 1% trailing stop exits
        let t = simulate(&with(&[2], &[], Exec { trailing: Some(Dist::ProfitPct(50.)), ..close_fill() }), &falling(), 0, 9);
        assert_eq!((t.len(), t[0].exit_i, t[0].open), (1, 9, true));
        assert_eq!(simulate(&with(&[2], &[], Exec { trailing: Some(Dist::Pct(1.)), ..close_fill() }), &falling(), 0, 9)[0].exit_i, 3);
        // short from 98.5; best 96 after bar 3 → stop 96 + 20% × 2.5 = 96.5, bar 4's high 97 reaches it
        let t = simulate(&with(&[2], &[], Exec { short: true, trailing: Some(Dist::ProfitPct(20.)), ..close_fill() }), &falling(), 0, 9);
        assert_eq!((t[0].exit_i, t[0].reason.as_str()), (4, "exit.trailing"));
        assert!((t[0].exit_px - 96.5).abs() < 1e-9);
        // a short without profit keeps no stop (lows never below the entry)
        let up = from_ohlc(&(0..10).map(|i| { let o = 100. + i as f64; (o, o + 1., o, o + 0.5) }).collect::<Vec<_>>());
        let t = simulate(&with(&[2], &[], Exec { short: true, trailing: Some(Dist::ProfitPct(20.)), ..close_fill() }), &up, 0, 9);
        assert_eq!((t[0].exit_i, t[0].open), (9, true));
    }
    fn entries(t: &[Trade]) -> Vec<usize> { t.iter().map(|t| t.legs[0].i).collect() }
    #[test] fn reentry_delay_counts_from_an_exit_of_its_kind() {
        let every: Vec<usize> = (1..9).collect();
        let mut b = bars();
        b.low[4] = 90.; // the long's 2% stop (99.47) fills on bar 4
        let long = |reentry, cooldown| entries(&simulate(&with(&every, &[], Exec { stop_loss: Some(Dist::Pct(2.)), reentry, cooldown, ..close_fill() }), &b, 0, 9));
        assert_eq!(long(None, None), vec![1, 5]);
        assert_eq!(long(Some([3, 0, 0, 0]), None), vec![1, 7]);
        assert_eq!(long(Some([0, 3, 3, 3]), None), vec![1, 5]); // a stop-loss exit starts only the stop_loss delay
        assert_eq!(long(Some([3, 0, 0, 0]), Some((1, After::Any))), vec![1, 7]); // the larger wait wins
        assert_eq!(long(Some([3, 0, 0, 0]), Some((4, After::Any))), vec![1, 8]);
        // short: the 2% stop (103.53) fills on bar 3; with a delay of 3 the next short is bar 6
        let short = |reentry| entries(&simulate(&with(&every, &[], Exec { short: true, stop_loss: Some(Dist::Pct(2.)), reentry, ..close_fill() }), &bars(), 0, 9));
        assert_eq!((short(None), short(Some([3, 0, 0, 0]))), (vec![1, 4, 7], vec![1, 6]));
        // N-bar stop: a bars_held rule exit
        let nbar = |reentry| entries(&simulate(&Compiled { exec: Exec { reentry, ..close_fill() }, ..Compiled::new(vec![rule(on(&every))], vec![held_at_least(2.)]) }, &bars(), 0, 9));
        assert_eq!((nbar(None), nbar(Some([0, 0, 0, 2])), nbar(Some([2, 2, 2, 0]))), (vec![1, 4, 7], vec![1, 5], vec![1, 4, 7]));
    }
    #[test] fn reentry_delay_holds_back_only_the_same_side() {
        let mut b = bars();
        b.low[3] = 90.; // the long stops out on bar 3; both sides fire on bar 5
        let run = |reentry| simulate(&both(&[1, 5], &[5], Exec { stop_loss: Some(Dist::Pct(2.)), reentry, ..close_fill() }), &b, 0, 9);
        assert_eq!(entries(&run(None)), vec![1]); // both sides at once: ambiguous, nothing
        let t = run(Some([5, 0, 0, 0]));
        assert_eq!((entries(&t), t[1].dir), (vec![1, 5], -1.)); // the waiting long drops out, the short enters
    }
    #[test] fn target_and_trailing_exits_start_their_own_delays() {
        let every: Vec<usize> = (1..9).collect();
        let run = |exec: Exec| entries(&simulate(&with(&every, &[], exec), &bars(), 0, 9));
        // 1% target from bar 1's close 101.5 → 102.515, reached on bar 2 (high 103)
        let target = Exec { target: Some(Dist::Pct(1.)), ..close_fill() };
        assert_eq!((run(target.clone()), run(Exec { reentry: Some([0, 3, 0, 0]), ..target.clone() }), run(Exec { reentry: Some([3, 0, 3, 3]), ..target })), (vec![1, 3, 5, 7], vec![1, 5], vec![1, 3, 5, 7]));
        let trail = Exec { trailing: Some(Dist::ProfitPct(50.)), ..close_fill() };
        // 50% of the profit: bar 1's long (101.5, peak 103) stops at 102.25 on bar 3
        assert_eq!((run(trail.clone()), run(Exec { reentry: Some([0, 0, 4, 0]), ..trail })), (vec![1, 4, 7], vec![1, 7]));
    }

    // ---- review fixes: re-entry counted to the fill bar, N-bar on either side, edge cases
    fn rising(n: usize) -> Bars { from_ohlc(&(0..n).map(|i| { let o = 100. + i as f64; (o, o + 1., o - 1., o + 0.5) }).collect::<Vec<_>>()) }
    fn at(n: usize, set: &[usize]) -> RCond { rule((0..n).map(|i| if set.contains(&i) { 1. } else { 0. }).collect()) }
    #[test] fn reentry_delay_counts_to_the_bar_the_entry_fills() {
        let mut b = rising(14);
        b.low[10] = 90.; // the long's 2% stop fills on bar 10
        let run = |signals: &[usize], buy: (Px, usize), wait: usize| entries(&simulate(&Compiled { exec: Exec { market: Some([buy, (Px::Open, 1)]), stop_loss: Some(Dist::Pct(2.)), reentry: Some([wait, 0, 0, 0]), ..Exec::default() }, ..Compiled::new(vec![at(14, signals)], vec![at(14, &[])]) }, &b, 0, 13));
        // buy at the open with delay 1, stop_loss re-entry 1: bar 10's signal fills at bar 11's open, one bar after the stop
        assert_eq!(run(&[7, 10], (Px::Open, 1), 1), vec![8, 11]);
        assert_eq!(run(&[7, 10], (Px::Open, 1), 2), vec![8]);
        // delay 2: bar 10's signal fills at bar 12 (2 bars after the stop); with a re-entry delay of 3 bar 11's signal fills at 13
        assert_eq!(run(&[6, 10, 11], (Px::Open, 2), 2), vec![8, 12]);
        assert_eq!(run(&[6, 10, 11], (Px::Open, 2), 3), vec![8, 13]);
    }
    #[test] fn a_queued_entry_is_cancelled_by_a_stop_before_it_fills() {
        // buy and sell at the open 2 bars later: bar 4's exit and bar 4's entry both queue for bar 6; the 2% stop fires on
        // bar 5, so the re-entry delay of 5 holds the queued buy back (it would fill one bar after the stop)
        let mut b = rising(14);
        b.low[5] = 90.;
        let run = |reentry| entries(&simulate(&Compiled { exec: Exec { market: Some([(Px::Open, 2), (Px::Open, 2)]), stop_loss: Some(Dist::Pct(2.)), reentry, ..Exec::default() }, ..Compiled::new(vec![at(14, &[1, 4])], vec![at(14, &[4])]) }, &b, 0, 13));
        assert_eq!(run(None), vec![3, 6]);
        assert_eq!(run(Some([5, 0, 0, 0])), vec![3]);
    }
    #[test] fn an_n_bar_exit_is_recognised_with_bars_held_on_either_side() {
        let every: Vec<usize> = (1..9).collect();
        let rhs = || RCond { lhs: Val::Const(2.), op: Op::Le, rhs: Val::Held, label: "2 <= bars_held".into() };
        let run = |reentry| entries(&simulate(&Compiled { exec: Exec { reentry, ..close_fill() }, ..Compiled::new(vec![rule(on(&every))], vec![rhs()]) }, &bars(), 0, 9));
        assert_eq!((run(None), run(Some([0, 0, 0, 2]))), (vec![1, 4, 7], vec![1, 5]));
    }
    #[test] fn a_scale_in_leg_fills_at_a_late_field() {
        let exec = Exec { market: Some([(Px::High, 1), (Px::Open, 1)]), scale_in: Some(ScaleIn { legs: vec![0.5, 0.5], min_bars: 1, price: LegPrice::Any }), ..Exec::default() };
        let t = simulate(&with(&[2, 4], &[], exec), &bars(), 0, 9);
        assert_eq!(t[0].legs.iter().map(|l| (l.i, l.px, l.w)).collect::<Vec<_>>(), vec![(3, 104., 0.5), (5, 106., 0.5)]);
    }
    #[test] fn an_open_entry_is_not_placed_before_a_close_exit_due_that_bar() {
        // sell at the next close: bar 4's exit fills at bar 5's close, so bar 4's buy (bar 5's open) is not placed
        let t = trades_at(&[1, 4], &[4], [(Px::Open, 1), (Px::Close, 1)], false);
        assert_eq!(fills(&t), vec![(2, 102., 5, 105.5)]);
        assert_eq!(fills(&trades_at(&[1, 4, 5], &[4], [(Px::Open, 1), (Px::Close, 1)], false)), vec![(2, 102., 5, 105.5), (6, 106., 9, 109.5)]);
    }
    #[test] fn late_fills_at_and_past_the_last_bar() {
        // entry exactly at `to` (bar 9's close) is held open; one that would fall at bar 10 is not taken
        let t = trades_at(&[7], &[], [(Px::Close, 2), (Px::Open, 1)], false);
        assert_eq!((fills(&t), t[0].open, t[0].entry_kind), (vec![(9, 109.5, 9, 109.5)], true, "close"));
        assert!(trades_at(&[8], &[], [(Px::Close, 2), (Px::Open, 1)], false).is_empty());
        // exit at bar 9's high closes the trade; an exit due at bar 10 leaves it marked open at the last close
        let t = trades_at(&[2], &[8], [(Px::Open, 1), (Px::High, 1)], false);
        assert_eq!((fills(&t), t[0].open), (vec![(3, 103., 9, 110.)], false));
        let t = trades_at(&[2], &[9], [(Px::Open, 1), (Px::High, 1)], false);
        assert_eq!((fills(&t), t[0].open), (vec![(3, 103., 9, 109.5)], true));
    }
    #[test] fn a_waiting_short_lets_the_long_enter() {
        // the short (bar 1, 2% stop 103.53) stops out on bar 3; both sides fire on bar 5
        let run = |reentry| simulate(&both(&[5], &[1, 5], Exec { stop_loss: Some(Dist::Pct(2.)), reentry, ..close_fill() }), &bars(), 0, 9);
        assert_eq!(entries(&run(None)), vec![1]);
        let t = run(Some([5, 0, 0, 0]));
        assert_eq!((entries(&t), t[1].dir), (vec![1, 5], 1.));
    }
    #[test] fn a_waiting_side_turns_a_reversal_into_an_exit() {
        // short stopped on bar 3, long from bar 4; bar 5's short signal reverses, unless the short side is still waiting
        let run = |reentry| simulate(&both(&[4], &[1, 5], Exec { stop_loss: Some(Dist::Pct(2.)), reentry, ..close_fill() }), &bars(), 0, 9);
        let t = run(None);
        assert_eq!((t.len(), t[1].reason.as_str(), t[2].legs[0].i, t[2].dir), (3, "reverse to short", 5, -1.));
        let t = run(Some([5, 0, 0, 0]));
        assert_eq!((t.len(), t[1].exit_i, t[1].reason.as_str()), (2, 5, "opposite entry"));
    }
    #[test] fn profit_pct_with_activation_and_with_breakeven() {
        // armed once the best price reaches 102.5 × 1.03 = 105.575 (after bar 5): bar 7's stop 107 − 50% × 4.5 = 104.75
        let mut b = bars();
        b.low[7] = 100.;
        let t = simulate(&with(&[2], &[], Exec { trailing: Some(Dist::ProfitPct(50.)), trail_activate: Some(Dist::Pct(3.)), ..close_fill() }), &b, 0, 9);
        assert_eq!((t[0].exit_i, t[0].exit_px, t[0].reason.as_str()), (7, 104.75, "exit.trailing"));
        // with breakeven (after 1.2%, plus 1% → 103.525) the tighter of the two levels exits on bar 4
        let be = |pct: f64| simulate(&with(&[2], &[], Exec { trailing: Some(Dist::ProfitPct(pct)), breakeven: Some((Dist::Pct(1.2), Some(Dist::Pct(1.)))), ..close_fill() }), &bars(), 0, 9);
        let t = be(50.); // trailing 103.25 < breakeven 103.525
        assert_eq!((t[0].exit_i, t[0].reason.as_str()), (4, "exit.breakeven"));
        assert!((t[0].exit_px - 103.525).abs() < 1e-9);
        let t = be(10.); // trailing 104 − 0.15 = 103.85 is tighter
        assert_eq!((t[0].exit_i, t[0].reason.as_str()), (4, "exit.trailing"));
        assert!((t[0].exit_px - 103.85).abs() < 1e-9);
    }
    // ---- AmiBroker Stops: ExitAtStop modes, activate stops immediately, N-bar priority, same-bar exit / entry
    fn ex_at(m: [u8; 4], exec: Exec) -> Exec { Exec { exit_at_stop: m, ..exec } }
    fn near(a: f64, b: f64) -> bool { (a - b).abs() < 1e-9 }
    #[test] fn exit_at_stop_modes_for_max_loss_target_and_trailing() {
        // long from bar 3's open (103); stop 1% = 101.97. Bar 5 dips to 101 and closes at 105.5; bar 6 opens 106.
        let mut b = bars();
        b.low[5] = 101.;
        let sl = Exec { stop_loss: Some(Dist::Pct(1.)), ..Exec::default() };
        let run = |m, e: &Exec, b: &Bars| simulate(&with(&[2], &[], ex_at(m, e.clone())), b, 0, 9);
        let t = run([1; 4], &sl, &b); // 1: intraday at the stop (today)
        assert_eq!((t[0].exit_i, t[0].reason.as_str()), (5, "exit.stop_loss"));
        assert!(near(t[0].exit_px, 101.97));
        let t = run([2, 1, 1, 1], &sl, &b); // 2: high-low triggers on bar 5, exit at bar 6's open
        assert_eq!((t[0].signal_i, t[0].exit_i, t[0].exit_px, t[0].reason.as_str()), (5, 6, 106., "exit.stop_loss"));
        assert!(run([0, 1, 1, 1], &sl, &b)[0].open); // 0 on an Open trade price: no open (104, 105, 106 …) reaches the stop
        b.close[5] = 101.4;
        // 0 tests only the trade price: a close below the stop does not exit an Open trader (AmiBroker "exit at trade price only")
        assert!(run([0, 1, 1, 1], &sl, &b)[0].open);
        let mut g = b.clone();
        (g.open[6], g.low[6]) = (101.5, 101.);
        let t = run([0, 1, 1, 1], &sl, &g); // an open at or below the stop: exit there, on that bar (stops are not delayed)
        assert_eq!((t[0].signal_i, t[0].exit_i, t[0].exit_px, t[0].reason.as_str()), (6, 6, 101.5, "exit.stop_loss"));
        let t = run([0, 1, 1, 1], &Exec { stop_loss: Some(Dist::Pct(1.)), ..close_fill() }, &b); // close trading: at this close
        assert_eq!((t[0].exit_i, t[0].exit_px), (5, 101.4));
        // target 2.5% = 105.575: bar 5 reaches it intraday (high 106) but opens below (105); bar 6 opens above (106)
        let tg = Exec { target: Some(Dist::Pct(2.5)), ..Exec::default() };
        let t = run([1; 4], &tg, &bars());
        assert!(t[0].exit_i == 5 && near(t[0].exit_px, 105.575));
        let t = run([1, 0, 1, 1], &tg, &bars());
        assert_eq!((t[0].signal_i, t[0].exit_i, t[0].exit_px), (6, 6, 106.));
        let t = run([1, 2, 1, 1], &tg, &bars());
        assert_eq!((t[0].exit_i, t[0].exit_px, t[0].reason.as_str()), (6, 106., "exit.target"));
        // 2 exits on the next bar at the regular trade price: the close when trading on the close (target 102.5 × 1.025 on bar 5)
        let t = run([1, 2, 1, 1], &Exec { target: Some(Dist::Pct(2.5)), ..close_fill() }, &bars());
        assert_eq!((t[0].signal_i, t[0].exit_i, t[0].exit_px, t[0].reason.as_str()), (5, 6, 106.5, "exit.target"));
        // ... unless a rule exit fires at the trigger bar's close: it sells there (AmiBroker NIFTY 50, 28-11-1997)
        let c = Compiled { exec: ex_at([1, 2, 1, 1], Exec { target: Some(Dist::Pct(2.5)), ..close_fill() }), ..Compiled::new(vec![rule(on(&[2]))], vec![rule(on(&[5]))]) };
        let t = simulate(&c, &bars(), 0, 9);
        assert_eq!((t[0].exit_i, t[0].exit_px, t[0].reason.as_str()), (5, 105.5, "rule"));
        // trailing 1% (104.94 from the best 106) reached on bar 6, ExitAtStop 2: bar 7's open; the reason stays exit.trailing
        let mut d = bars();
        d.low[6] = 100.;
        let t = run([1, 1, 2, 1], &Exec { trailing: Some(Dist::Pct(1.)), ..Exec::default() }, &d);
        assert_eq!((t[0].exit_i, t[0].exit_px, t[0].reason.as_str()), (7, 107., "exit.trailing"));
        // mode 2 on the last bar has no next open inside the window: the position stays open
        assert!(simulate(&with(&[2], &[], ex_at([2, 1, 1, 1], sl)), &b, 0, 5)[0].open);
    }
    #[test] fn activate_stops_immediately_off_skips_the_entry_bar() {
        let mut b = bars();
        b.low[3] = 101.; // the entry bar (open 103) reaches the 1% stop 101.97
        let sl = |on| Exec { stop_loss: Some(Dist::Pct(1.)), stops_immediately: on, ..Exec::default() };
        assert_eq!(simulate(&with(&[2], &[], sl(true)), &b, 0, 9)[0].exit_i, 3); // today: checked on the entry bar
        assert!(simulate(&with(&[2], &[], sl(false)), &b, 0, 9)[0].open);
        b.low[4] = 101.; // from the next bar on, as before
        assert_eq!(simulate(&with(&[2], &[], sl(false)), &b, 0, 9)[0].exit_i, 4);
    }
    #[test] fn nbar_stop_priority_and_exit_mode() {
        // long from bar 3; bars_held 2 at bar 5's close; the 1% stop (101.97) is reached on bar 5
        let mut b = bars();
        b.low[5] = 101.;
        let mk = |exec: Exec| Compiled { exec, ..Compiled::new(vec![rule(on(&[2]))], vec![held_at_least(2.)]) };
        let sl = Exec { stop_loss: Some(Dist::Pct(1.)), ..Exec::default() };
        let t = simulate(&mk(sl.clone()), &b, 0, 9);
        assert_eq!((t[0].exit_i, t[0].reason.as_str()), (5, "exit.stop_loss")); // default: max loss before the N-bar stop
        let t = simulate(&mk(Exec { nbar_first: true, ..sl.clone() }), &b, 0, 9);
        assert_eq!((t[0].exit_i, t[0].exit_px, t[0].reason.as_str()), (6, 106., "bars_held >= 2"));
        // a bar the N-bar stop does not take keeps its stops
        let mut e = bars();
        e.low[4] = 101.;
        assert_eq!(simulate(&mk(Exec { nbar_first: true, ..sl }), &e, 0, 9)[0].reason, "exit.stop_loss");
        // close trading exits the N-bar stop at bar 4's close; ExitAtStop 2 on the next bar at the trade price (bar 5's close)
        assert_eq!(fills(&simulate(&mk(close_fill()), &bars(), 0, 9)), vec![(2, 102.5, 4, 104.5)]);
        let t = simulate(&mk(ex_at([1, 1, 1, 2], close_fill())), &bars(), 0, 9);
        assert_eq!((t[0].signal_i, t[0].exit_i, t[0].exit_px), (4, 5, 105.5));
    }
    #[test] fn same_bar_exit_entry_off_blocks_reentry_and_single_bar_trades() {
        let same = |on| Exec { same_bar: on, ..Exec::default() };
        // exit and re-entry signalled on bar 4: today both fill at bar 5's open; off: no entry on the exit bar
        assert_eq!(simulate(&with(&[1, 4], &[4], same(true)), &bars(), 0, 9).len(), 2);
        assert_eq!(fills(&simulate(&with(&[1, 4], &[4], same(false)), &bars(), 0, 9)), vec![(2, 102., 5, 105.)]);
        // a stop on the entry bar: off keeps the position past it
        let mut b = bars();
        b.low[3] = 101.;
        let sl = |on| Exec { stop_loss: Some(Dist::Pct(1.)), same_bar: on, ..Exec::default() };
        assert_eq!(simulate(&with(&[2], &[], sl(true)), &b, 0, 9)[0].exit_i, 3);
        assert!(simulate(&with(&[2], &[], sl(false)), &b, 0, 9)[0].open);
        // open entry, close exit: a rule exit on the entry bar's close waits for a later bar
        let oc = |on| Exec { exit_fill: Fill::Close, same_bar: on, ..Exec::default() };
        assert_eq!(fills(&simulate(&with(&[2], &[3, 4], oc(true)), &bars(), 0, 9))[0], (3, 103., 3, 103.5));
        assert_eq!(fills(&simulate(&with(&[2], &[3, 4], oc(false)), &bars(), 0, 9))[0], (3, 103., 4, 104.5));
        // close-filled entry after an exit at that bar's open (next-open exits)
        let co = |on| Exec { exit_fill: Fill::NextOpen, same_bar: on, ..close_fill() };
        assert_eq!(fills(&simulate(&with(&[1, 3, 4], &[3], co(true)), &bars(), 0, 9)).len(), 2);
        assert_eq!(fills(&simulate(&with(&[1, 3, 4], &[3], co(false)), &bars(), 0, 9)), vec![(1, 101.5, 4, 104.)]);
    }
    #[test] fn ami_stop_settings_parse_and_default_to_today() {
        use crate::lab::rules::parse_spec;
        let base = r#"{"v":1,"entry":{"all":[{"lhs":{"s":"close"},"op":">","rhs":{"value":1}}]},"exit":{"any":[],"stop_loss":{"pct":5}}"#;
        let x = parse_spec(&format!("{base}}}")).unwrap().exec;
        assert_eq!((x.exit_at_stop, x.stops_immediately, x.nbar_first, x.same_bar), ([1; 4], true, false, true));
        let x = parse_spec(&format!(r#"{base},"execution":{{"exit_at_stop":{{"stop_loss":0,"target":2,"bars":2}},"activate_stops_immediately":false,"nbar_has_priority":true,"allow_same_bar_exit":false}}}}"#)).unwrap().exec;
        assert_eq!((x.exit_at_stop, x.stops_immediately, x.nbar_first, x.same_bar), ([0, 2, 1, 2], false, true, false));
        for (bad, msg) in [(r#"{"exit_at_stop":{"stop_loss":3}}"#, "exit_at_stop.stop_loss must be 0, 1 or 2"), (r#"{"exit_at_stop":{"nbar":1}}"#, "unknown field"),
                           (r#"{"allow_same_bar_exit":1}"#, "allow_same_bar_exit must be true or false")] {
            let e = parse_spec(&format!(r#"{base},"execution":{bad}}}"#)).unwrap_err();
            assert!(e.message().contains(msg), "{bad}: {}", e.message());
        }
        // shared by both sides; a portfolio takes them per member (portfolio.rs)
        let both = r#"{"v":1,"direction":"both","entry":{"all":[{"lhs":{"s":"close"},"op":">","rhs":{"value":1}}]},"exit":{"any":[],"stop_loss":{"pct":5}},"short_side":{"entry":{"all":[{"lhs":{"s":"close"},"op":"<","rhs":{"value":1}}]},"exit":{"any":[],"stop_loss":{"pct":5}}},"execution":{"exit_at_stop":{"trailing":0},"allow_same_bar_exit":false}}"#;
        let s = parse_spec(both).unwrap().short_side.unwrap().exec;
        assert_eq!((s.exit_at_stop, s.same_bar), ([1, 1, 0, 1], false));
        let port = r#"{"v":1,"entry":{"all":[{"lhs":{"s":"close"},"op":">","rhs":{"value":1}}]},"exit":{"any":[{"lhs":{"s":"bars_held"},"op":">=","rhs":{"value":5}}]},"execution":{"capital":1000000,"nbar_has_priority":true},"portfolio":{"universe":{"basket":"nifty50"},"max_open":5}}"#;
        assert!(parse_spec(port).unwrap().exec.nbar_first);
    }
}

#[cfg(test)]
mod shadow_tests {
    use super::*;
    use crate::lab::rules::{parse_spec, Shadow, Until};
    use crate::lab::testdata::from_ohlc;
    fn t(e: usize, x: usize, pe: f64, px: f64) -> Trade { Trade { dir: 1., legs: vec![Leg { i: e, px: pe, w: 1. }], exit_i: x, exit_px: px, reason: "rule".into(), entry_kind: "close", signal_i: e, open: false, exits: vec![] } }
    fn closes() -> Bars { from_ohlc(&(0..20).map(|i| { let c = 100. + i as f64; (c, c, c, c) }).collect::<Vec<_>>()) }
    const SH: Shadow = Shadow { loss_pct: 5., min_bars: 3, until: Until::TradeProfit, profit_pct: 3., trades: 0 };
    #[test] fn paper_losses_arm_real_trades_until_one_makes_the_profit() {
        // paper: −6 % in 2 bars (too few), −1 % more after 4 bars in all: armed; then +2 % (stays armed), +4 % (disarms), paper again
        let sig = vec![t(1, 3, 100., 94.), t(4, 6, 100., 99.), t(7, 10, 100., 102.), t(11, 13, 100., 104.), t(14, 16, 100., 101.)];
        let out = shadow_trades(&SH, &[true; 20], false, &closes(), sig.clone());
        assert_eq!(out.iter().map(|x| (x.legs[0].i, x.exit_i)).collect::<Vec<_>>(), vec![(7, 10), (11, 13)]);
        // total profit: +2 and +4 sum past 3 % only at the second; trades: disarm after one real trade
        let total = shadow_trades(&Shadow { until: Until::TotalProfit, ..SH }, &[true; 20], false, &closes(), sig.clone());
        assert_eq!(total.len(), 2);
        let one = shadow_trades(&Shadow { until: Until::Trades, trades: 1, ..SH }, &[true; 20], false, &closes(), sig);
        assert_eq!(one.iter().map(|x| x.legs[0].i).collect::<Vec<_>>(), vec![7]);
    }
    #[test] fn filters_delay_the_real_entry_and_a_filter_exit_cuts_it() {
        let sig = vec![t(1, 3, 100., 94.), t(4, 6, 100., 99.), t(7, 12, 100., 102.)];
        let mut ok = [true; 20];
        ok[7] = false; // the signal bar fails the filter: bought at bar 8's close
        ok[10] = false; // then the filter fails: sold at bar 10's close
        let out = shadow_trades(&SH, &ok, true, &closes(), sig.clone());
        assert_eq!((out[0].legs[0].i, out[0].legs[0].px, out[0].exit_i, out[0].exit_px, out[0].reason.as_str()), (8, 108., 10, 110., "filter turned false"));
        // without a filter exit the real trade runs to the signal's exit
        assert_eq!(shadow_trades(&SH, &ok, false, &closes(), sig).first().map(|x| x.exit_i), Some(12));
    }
    #[test] fn shadow_specs_are_checked() {
        let spec = |ex: &str| parse_spec(&format!(r#"{{"v":1,"entry":{{"all":[{{"lhs":{{"s":"close"}},"op":">","rhs":{{"value":1}}}}]}},"exit":{{"any":[{{"lhs":{{"s":"close"}},"op":"<","rhs":{{"value":1}}}}]}},"execution":{ex}}}"#));
        let s = spec(r#"{"fill":"close","shadow":{"loss_pct":5,"min_bars":5,"until":"total_profit","profit_pct":3}}"#).unwrap();
        assert_eq!(s.exec.shadow, Some(Shadow { loss_pct: 5., min_bars: 5, until: Until::TotalProfit, profit_pct: 3., trades: 0 }));
        assert!(format!("{:?}", spec(r#"{"shadow":{"loss_pct":5,"profit_pct":3}}"#).unwrap_err()).contains("filled at the close"));
        assert!(format!("{:?}", spec(r#"{"fill":"close","shadow":{"loss_pct":5,"until":"trades"}}"#).unwrap_err()).contains("trades"));
        assert!(spec(r#"{"fill":"close","shadow":{"loss_pct":0,"profit_pct":3}}"#).is_err());
    }
}
#[cfg(test)]
mod dual_line_circuit_tests {
    use super::*;
    use crate::lab::rules::parse_spec;
    use crate::lab::series::{compile, Cache, Frames};
    use crate::lab::testdata::from_ohlc;

    fn run(bars: Bars, entry: &str, exit: &str, exec: &str) -> Vec<Trade> {
        let spec = parse_spec(&format!(r#"{{"v":1,"entry":{{"all":[{entry}]}},"exit":{exit},"execution":{{"fill":"close"{exec}}}}}"#)).unwrap();
        let fr = Frames::new(bars);
        simulate(&compile(&spec, &fr, &mut Cache::new()).unwrap(), &fr.d, 0, fr.d.len() - 1)
    }
    const CROSS: &str = r#"{"lhs":{"s":"close"},"op":"crosses_above","rhs":{"value":10.5}}"#;
    fn flat(c: &[f64]) -> Bars { from_ohlc(&c.iter().map(|&x| (x, x + 1., x - 1., x)).collect::<Vec<_>>()) }
    #[test] fn dual_line_switches_to_the_favour_line_after_a_close_above_it() {
        let c = [10., 10., 11., 12., 13., 12., 11.4, 11.9, 10.5, 10.];
        // entry at bar 2's close; bar 4 closes 13 above the favour line 12.5, so bar 5 (12 < 12.5) exits on the favour line
        let t = run(flat(&c), CROSS, r#"{"any":[],"dual_line":{"initial":{"value":10.8},"favour":{"value":12.5}}}"#, "");
        assert_eq!((t[0].legs[0].i, t[0].exit_i, t[0].reason.as_str()), (2, 5, "exit.dual_line"));
        // a favour line never cleared: the initial line exits bar 8 (10.5 < 10.8)
        let t = run(flat(&c), CROSS, r#"{"any":[],"dual_line":{"initial":{"value":10.8},"favour":{"value":99}}}"#, "");
        assert_eq!(t[0].exit_i, 8);
    }
    #[test] fn a_lower_circuit_close_defers_the_exit_to_the_next_unlocked_close() {
        // bars 5 and 6 close at their lows below the previous close; bar 7 does not
        let rows = [(10., 11., 9., 10.), (10., 11., 9., 10.), (10., 11.5, 10., 11.), (11., 12.5, 11., 12.), (12., 13.5, 12., 13.),
                    (13., 13., 11., 11.), (11., 11., 10.8, 10.8), (10.8, 11.5, 10.6, 11.2), (11., 12., 11., 12.)];
        let exit = r#"{"any":[{"lhs":{"s":"close"},"op":"<","rhs":{"value":11.5}}]}"#;
        let t = run(from_ohlc(&rows), CROSS, exit, r#","defer_exit_on_circuit":true"#);
        assert_eq!((t[0].exit_i, t[0].exit_px), (7, 11.2));
        assert_eq!(run(from_ohlc(&rows), CROSS, exit, "")[0].exit_i, 5);
    }
    #[test] fn a_shorts_cover_is_never_held_on_an_upper_circuit_close() {
        // short at bar 2's close (10 crosses below 10.5); bar 5 closes at its high above the previous close (an upper circuit) and
        // above 11.5: the cover fills there with or without the option (the team's AFLs hold only a long's sell on LC)
        let rows = [(12., 13., 11., 12.), (12., 13., 11., 12.), (11., 12., 10., 10.), (10., 11., 9., 10.), (10., 11., 9., 11.), (11., 12., 11., 12.), (12., 13., 11., 12.5)];
        let go = |exec: &str| {
            let spec = parse_spec(&format!(r#"{{"v":1,"direction":"short","entry":{{"all":[{{"lhs":{{"s":"close"}},"op":"crosses_below","rhs":{{"value":10.5}}}}]}},"exit":{{"any":[{{"lhs":{{"s":"close"}},"op":">","rhs":{{"value":11.5}}}}]}},"execution":{{"fill":"close"{exec}}}}}"#)).unwrap();
            let fr = Frames::new(from_ohlc(&rows));
            simulate(&compile(&spec, &fr, &mut Cache::new()).unwrap(), &fr.d, 0, fr.d.len() - 1)
        };
        assert_eq!((go("")[0].legs[0].i, go("")[0].exit_i), (2, 5));
        assert_eq!(go(r#","defer_exit_on_circuit":true"#)[0].exit_i, 5);
    }
    #[test] fn an_upper_circuit_close_skips_the_entry_signal() {
        // bar 1 closes at its high above the previous close (the AFL's UC): with the option its "close above 10.5" signal is ignored
        let rows = [(10., 11., 9., 10.), (10., 12., 10., 12.), (12., 13., 11., 12.5), (12.5, 13., 12., 12.8), (12.8, 13., 12., 12.2)];
        let above = r#"{"lhs":{"s":"close"},"op":">","rhs":{"value":10.5}}"#;
        let exit = r#"{"any":[{"lhs":{"s":"bars_held"},"op":">=","rhs":{"value":1}}]}"#;
        assert_eq!(run(from_ohlc(&rows), above, exit, "")[0].legs[0].i, 1);
        assert_eq!(run(from_ohlc(&rows), above, exit, r#","skip_entry_on_circuit":true"#)[0].legs[0].i, 2);
    }
}
#[cfg(test)]
mod dual_since_tests {
    use super::*;
    use crate::lab::rules::{parse_spec, Exec, Fill, Op};
    use crate::lab::series::{compile, Cache, DualBands, Frames, RCond, Val};
    use crate::lab::testdata::from_ohlc;

    const CLOSES: [f64; 10] = [10., 10., 11., 12., 13., 12., 11.4, 11.9, 10.5, 10.];
    fn flat(c: &[f64]) -> Bars { from_ohlc(&c.iter().map(|&x| (x, x, x, x)).collect::<Vec<_>>()) }
    fn entry_on_1() -> RCond { RCond { lhs: Val::Arr((0..10).map(|i| if i == 1 { 1. } else { 0. }).collect()), op: Op::Gt, rhs: Val::Const(0.5), label: "rule".into() } }
    fn run(up: f64, end: Option<usize>, init_nan_until: usize) -> Vec<Trade> {
        let mut init = vec![9., 9., 9.5, 10., 10.5, 11., 11., 11., 11., 11.];
        for v in init.iter_mut().take(init_nan_until) { *v = f64::NAN; }
        let fav = vec![8., 8., 8., 9., 9.5, 10., 10., 10., 11.5, 11.];
        let mut c = Compiled::new(vec![entry_on_1()], vec![]);
        c.exec = Exec { fill: Fill::Close, exit_fill: Fill::Close, ..Exec::default() };
        c.dual = Some(DualBands { init, fav, up: vec![up; 10], close: CLOSES.to_vec(), end: (0..10).map(|i| Some(i) == end).collect(), end_only: end.is_some() });
        simulate(&c, &flat(&CLOSES), 0, 9)
    }
    #[test] fn dual_atr_switches_to_the_favour_stop_after_a_close_above_the_switch_band() {
        // entry at bar 1's close; bar 4 closes 13 above the switch band 12 and the initial stop, so the favour stop (ratcheted
        // to 11.5 by bar 8) exits bar 9 (10 < 11.5); the initial stop alone would exit bar 8 (10.5 < 11)
        let t = run(12., None, 0);
        assert_eq!((t.len(), t[0].legs[0].i, t[0].exit_i, t[0].reason.as_str()), (1, 1, 9, "exit.dual_atr"));
        let t = run(1e9, None, 0);
        assert_eq!((t[0].exit_i, t[0].exit_px), (8, 10.5));
    }
    #[test] fn dual_atr_switch_needs_the_close_above_the_initial_stop_too() {
        // bar 2 closes 11 above the switch band 10.5 but below the initial stop 11.5: no switch (AFL Dual ATR_Modified),
        // so the initial stop exits bar 2 instead of handing over to the far favour stop 5
        let mut c = Compiled::new(vec![entry_on_1()], vec![]);
        c.exec = Exec { fill: Fill::Close, exit_fill: Fill::Close, ..Exec::default() };
        c.dual = Some(DualBands { init: vec![11.5; 10], fav: vec![5.; 10], up: vec![10.5; 10], close: CLOSES.to_vec(), end: vec![false; 10], end_only: false });
        let t = simulate(&c, &flat(&CLOSES), 0, 9);
        assert_eq!((t[0].exit_i, t[0].exit_px, t[0].open), (2, 11., false));
    }
    #[test] fn dual_atr_period_end_only_waits_for_the_period_end_and_skips_unknown_levels() {
        // bar 8 breaks the initial stop but is not a period end; bar 9 is, and still closes below the stop
        assert_eq!(run(1e9, Some(9), 0)[0].exit_i, 9);
        // a period end that does not break the stop: no exit, the position stays open
        assert!(run(1e9, Some(5), 0)[0].open);
        // the initial stop is unknown until bar 3: the entry level is NaN and the ratchet starts at bar 3's 10
        assert_eq!(run(1e9, None, 3)[0].exit_i, 8);
    }
    #[test] fn dual_atr_never_exits_on_the_entry_bar_and_respects_min_bars() {
        // an initial stop above the entry close: bar 2 exits (not bar 1, the entry bar)
        let mut c = Compiled::new(vec![entry_on_1()], vec![]);
        c.exec = Exec { fill: Fill::Close, exit_fill: Fill::Close, ..Exec::default() };
        c.dual = Some(DualBands { init: vec![50.; 10], fav: vec![0.; 10], up: vec![1e9; 10], close: CLOSES.to_vec(), end: vec![false; 10], end_only: false });
        assert_eq!(simulate(&c, &flat(&CLOSES), 0, 9)[0].exit_i, 2);
        c.exec.min_bars = 3;
        assert_eq!(simulate(&c, &flat(&CLOSES), 0, 9)[0].exit_i, 4);
    }
    fn spec_run(exit: &str) -> Vec<Trade> {
        let spec = parse_spec(&format!(r#"{{"v":1,"entry":{{"all":[{{"lhs":{{"s":"close"}},"op":"crosses_above","rhs":{{"value":10.5}}}}]}},"exit":{{"any":[{exit}]}},"execution":{{"fill":"close"}}}}"#)).unwrap();
        let fr = Frames::new(flat(&CLOSES));
        simulate(&compile(&spec, &fr, &mut Cache::new()).unwrap(), &fr.d, 0, 9)
    }
    #[test] fn since_entry_values_read_the_open_position() {
        // entry: close crosses above 10.5 at bar 2 (close 11)
        // 2nd up-close after the entry bar: bar 3 (12), bar 4 (13) → exit bar 4
        let t = spec_run(r#"{"lhs":{"since_entry":"count","when":{"lhs":{"s":"close"},"op":">","rhs":{"s":"close","offset":1}}},"op":">=","rhs":{"value":2}}"#);
        assert_eq!((t[0].legs[0].i, t[0].exit_i), (2, 4));
        // 10 % below the highest close since entry (13 → 11.7): bar 6 closes 11.4
        assert_eq!(spec_run(r#"{"lhs":{"s":"close"},"op":"<","rhs":{"since_entry":"highest","of":{"s":"close"},"mul":0.9}}"#)[0].exit_i, 6);
        // the entry close plus 1.5 (12.5): bar 4 closes 13
        assert_eq!(spec_run(r#"{"lhs":{"s":"close"},"op":">","rhs":{"since_entry":"entry_price","add":1.5}}"#)[0].exit_i, 4);
        // within 0.5 of the lowest close since entry, the entry bar included (11 → 11.5): bar 6 closes 11.4
        assert_eq!(spec_run(r#"{"lhs":{"s":"close"},"op":"<","rhs":{"since_entry":"lowest","of":{"s":"close"},"add":0.5}}"#)[0].exit_i, 6);
    }
    #[test] fn month_hold_exits_at_this_month_end_up_to_the_cut_off_day_else_at_next_month_end() {
        // weekdays 1 Jan – 29 Mar 2024; one entry in January on `day`; exit when month_hold (cut-off `days`) >= 1
        // 1 Jan 2024 is a Monday; 2024 is a leap year
        let dates: Vec<String> = [(1, 31), (2, 29), (3, 29)].iter().flat_map(|&(m, n)| (1..=n).map(move |d| (m, d)))
            .enumerate().filter(|(k, _)| k % 7 < 5).map(|(_, (m, d))| format!("2024-{m:02}-{d:02}")).collect();
        let run = |day: u32, days: u32| {
            let spec = parse_spec(&format!(r#"{{"v":1,"entry":{{"all":[{{"lhs":{{"s":"calendar","out":"month"}},"op":"=","rhs":{{"value":1}}}},{{"lhs":{{"s":"calendar","out":"day"}},"op":"=","rhs":{{"value":{day}}}}}]}},
                "exit":{{"any":[{{"lhs":{{"since_entry":"month_hold","days":{days}}},"op":">=","rhs":{{"value":1}}}}]}},"execution":{{"fill":"close"}}}}"#)).unwrap();
            let mut b = from_ohlc(&vec![(10., 10., 10., 10.); dates.len()]); b.date = dates.clone();
            let fr = Frames::new(b);
            let t = simulate(&compile(&spec, &fr, &mut Cache::new()).unwrap(), &fr.d, 0, dates.len() - 1);
            (dates[t[0].legs[0].i].clone(), dates[t[0].exit_i].clone())
        };
        let at = |e: &str, x: &str| (e.to_string(), x.to_string());
        assert_eq!(run(5, 10), at("2024-01-05", "2024-01-31"), "day 5 is within 10: this month's last session");
        assert_eq!(run(10, 10), at("2024-01-10", "2024-01-31"), "the cut-off day itself counts as within");
        assert_eq!(run(22, 10), at("2024-01-22", "2024-02-29"), "day 22 is after 10: next month's last session");
        assert_eq!(run(31, 10), at("2024-01-31", "2024-02-29"), "bought on the month's last session after the cut-off: next month");
        assert_eq!(run(31, 31), at("2024-01-31", "2024-02-29"), "bought on the month's last session within the cut-off: no later session this month");
        // exit.month_hold {days} is the same rule, added to the sell rules
        let keyed = |day: u32| {
            let spec = parse_spec(&format!(r#"{{"v":1,"entry":{{"all":[{{"lhs":{{"s":"calendar","out":"month"}},"op":"=","rhs":{{"value":1}}}},{{"lhs":{{"s":"calendar","out":"day"}},"op":"=","rhs":{{"value":{day}}}}}]}},
                "exit":{{"any":[],"month_hold":{{"days":10}}}},"execution":{{"fill":"close"}}}}"#)).unwrap();
            let mut b = from_ohlc(&vec![(10., 10., 10., 10.); dates.len()]); b.date = dates.clone();
            let fr = Frames::new(b);
            let t = simulate(&compile(&spec, &fr, &mut Cache::new()).unwrap(), &fr.d, 0, dates.len() - 1);
            dates[t[0].exit_i].clone()
        };
        assert_eq!((keyed(5), keyed(22)), ("2024-01-31".to_string(), "2024-02-29".to_string()));
        assert!(format!("{:?}", parse_spec(r#"{"v":1,"entry":{"all":[{"lhs":{"s":"close"},"op":">","rhs":{"value":1}}]},"exit":{"month_hold":{"days":40}}}"#).unwrap_err()).contains("exit.month_hold.days must be a whole number"));
        for bad in ["0", "32", "2.5", "\"10\""] {
            let e = parse_spec(&format!(r#"{{"v":1,"entry":{{"all":[{{"lhs":{{"s":"close"}},"op":">","rhs":{{"value":1}}}}]}},"exit":{{"any":[{{"lhs":{{"since_entry":"month_hold","days":{bad}}},"op":">=","rhs":{{"value":1}}}}]}}}}"#)).unwrap_err();
            assert!(format!("{e:?}").contains("days must be a whole number of days from 1 to 31"), "{bad}: {e:?}");
        }
    }
}

#[cfg(test)]
mod off_run_tests {
    use super::*;
    use crate::lab::rules::parse_spec;
    use crate::lab::series::{compile, Cache, Frames};
    use crate::lab::testdata::from_ohlc;
    fn trades(spec: &str) -> Vec<(usize, usize, String)> {
        let s = parse_spec(spec).unwrap();
        let fr = Frames::new(from_ohlc(&(0..40).map(|i| { let c = 100. + ((i * 7) % 11) as f64 - (i % 3) as f64; (c - 0.5, c + 1., c - 1., c) }).collect::<Vec<_>>()));
        simulate(&compile(&s, &fr, &mut Cache::new()).unwrap(), &fr.d, 0, 39).into_iter().map(|t| (t.legs[0].i, t.exit_i, t.reason)).collect()
    }
    #[test] fn a_switched_off_rule_runs_exactly_as_if_it_were_removed() {
        let on = |e1: &str, x2: &str| format!(r#"{{"v":1,"entry":{{"all":[{{"lhs":{{"s":"close"}},"op":">","rhs":{{"s":"close","offset":1}}}}{e1}]}},"exit":{{"any":[{{"lhs":{{"s":"bars_held"}},"op":">=","rhs":{{"value":3}}}}{x2},{{"lhs":{{"s":"close"}},"op":"<","rhs":{{"s":"close","offset":2}}}}]}},"execution":{{"fill":"close"}}}}"#);
        let entry_off = r#",{"off":true,"lhs":{"s":"close"},"op":">","rhs":{"value":105}}"#;
        let exit_off = r#",{"off":true,"lhs":{"s":"close"},"op":"<","rhs":{"value":1000}}"#;
        let base = trades(&on("", ""));
        assert!(!base.is_empty());
        // the off entry rule would block every entry, the off exit would exit at once: neither runs
        let with_off = trades(&on(entry_off, exit_off));
        assert_eq!(with_off.iter().map(|t| (t.0, t.1)).collect::<Vec<_>>(), base.iter().map(|t| (t.0, t.1)).collect::<Vec<_>>());
        // labels keep the rule's position: the third exit is exit.any[2] even with exit.any[1] switched off
        assert!(with_off.iter().any(|t| t.2.starts_with("exit.any[2]:")), "{with_off:?}");
        // a group with an off condition behaves as the group without it
        let grp = |extra: &str| format!(r#"{{"v":1,"entry":{{"all":[{{"any":[{{"lhs":{{"s":"close"}},"op":">","rhs":{{"s":"close","offset":1}}}}{extra}]}}]}},"exit":{{"any":[{{"lhs":{{"s":"bars_held"}},"op":">=","rhs":{{"value":2}}}}]}},"execution":{{"fill":"close"}}}}"#);
        assert_eq!(trades(&grp(r#",{"off":true,"lhs":{"s":"close"},"op":">","rhs":{"value":0}}"#)), trades(&grp("")));
    }
    #[test] fn a_filter_is_an_entry_rule_and_its_filter_exit_sells_when_it_is_false() {
        let spec = |f: &str, x: &str| format!(r#"{{"v":1,"entry":{{"all":[{{"lhs":{{"s":"close"}},"op":">","rhs":{{"s":"close","offset":1}}}},{{{f}"lhs":{{"s":"close"}},"op":">","rhs":{{"value":101}}}}]}},"exit":{{"any":[{{"lhs":{{"s":"bars_held"}},"op":">=","rhs":{{"value":5}}}}{x}]}},"execution":{{"fill":"close"}}}}"#);
        let at = |t: Vec<(usize, usize, String)>| t.into_iter().map(|t| (t.0, t.1)).collect::<Vec<_>>();
        assert_eq!(trades(&spec(r#""filter":true,"#, "")), trades(&spec("", "")));
        // AFL: Buy = signal AND filter; Sell = ... OR NOT filter
        let not = r#",{"not":{"lhs":{"s":"close"},"op":">","rhs":{"value":101}}}"#;
        let (with, plain) = (trades(&spec(r#""filter":true,"filter_exit":true,"#, "")), trades(&spec("", not)));
        assert_eq!(at(with.clone()), at(plain));
        assert_ne!(at(with.clone()), at(trades(&spec("", ""))), "the filter exit never fired");
        assert!(with.iter().any(|t| t.2 == "entry.all[1]: filter turned false: close > 101"), "{with:?}");
        // a switched-off filter takes its exit with it
        assert_eq!(at(trades(&spec(r#""off":true,"filter":true,"filter_exit":true,"#, ""))), at(trades(&spec(r#""off":true,"#, ""))));
    }
}

#[cfg(test)]
mod date_filter_run_tests {
    use super::*;
    use crate::lab::rules::parse_spec;
    use crate::lab::series::{compile, Cache, Frames};
    use crate::lab::testdata::from_ohlc;
    /// Ten trading days 2024-01-01 .. 2024-01-12 (weekends skipped), every bar an up-close so the entry rule always holds.
    fn run(df: &str) -> Vec<(String, String, String)> { run_exit(df, "") }
    fn run_exit(df: &str, exit: &str) -> Vec<(String, String, String)> {
        let mut b = from_ohlc(&(0..10).map(|i| { let c = 100. + i as f64; (c, c + 1., c - 1., c) }).collect::<Vec<_>>());
        b.date = ["01", "02", "03", "04", "05", "08", "09", "10", "11", "12"].iter().map(|d| format!("2024-01-{d}")).collect();
        let s = parse_spec(&format!(r#"{{"v":1,"entry":{{"all":[{{"lhs":{{"s":"close"}},"op":">","rhs":{{"value":1}}}}]}},"exit":{{"any":[]{exit}}},"execution":{{"fill":"close"}},"date_filter":{df}}}"#)).unwrap();
        let fr = Frames::new(b);
        simulate(&compile(&s, &fr, &mut Cache::new()).unwrap(), &fr.d, 0, 9).into_iter().map(|t| (fr.d.date[t.legs[0].i].clone(), fr.d.date[t.exit_i].clone(), t.reason)).collect()
    }
    #[test] fn inside_trades_in_the_window_and_exits_on_the_first_day_on_or_after_to() {
        // window 2024-01-03 .. 2024-01-06 (a Saturday): in on the 3rd, 4th, 5th; the 8th is the first day on or after `to`
        let t = run(r#"{"windows":[["2024-01-03","2024-01-06"]]}"#);
        assert_eq!(t, vec![("2024-01-03".to_string(), "2024-01-08".to_string(), "date_filter: window ended".to_string())]);
    }
    #[test] fn a_window_exit_the_change_bar_cannot_take_happens_on_the_next_bar_allowed() {
        // in on the 3rd (window 3rd..5th, to exclusive); the 5th is the first bar outside but min_bars 3 blocks it there
        let t = run_exit(r#"{"windows":[["2024-01-03","2024-01-05"]]}"#, r#","min_bars":3"#);
        assert_eq!(t, vec![("2024-01-03".to_string(), "2024-01-08".to_string(), "date_filter: window ended".to_string())]);
    }
    #[test] fn outside_trades_out_of_the_window_and_exits_on_its_first_bar() {
        let t = run(r#"{"mode":"outside","windows":[["2024-01-04","2024-01-09"]]}"#);
        // the position from the 1st exits on the 4th (window starts); no entry inside; re-entry on the 9th, open at the end
        assert_eq!(t[0], ("2024-01-01".to_string(), "2024-01-04".to_string(), "date_filter: window started".to_string()));
        assert_eq!((t[1].0.as_str(), t[1].2.as_str()), ("2024-01-09", "open"));
    }
}

/// date_filter.reentry and spec.blackouts (clip_trades): the AFLs' Fresh / Running re-entry around no-trade windows.
#[cfg(test)]
mod clip_run_tests {
    use super::*;
    use crate::lab::rules::parse_spec;
    use crate::lab::series::{compile, Cache, Frames};
    use crate::lab::testdata::from_ohlc;
    /// A short that is always signalled and holds 6 bars over 2024-01-01 .. 2024-01-12 (weekends skipped): on paper 1st → 9th,
    /// then 10th → open at the end.
    const HELD6: &str = r#"{"lhs":{"s":"bars_held"},"op":">=","rhs":{"value":6}}"#;
    const FRESH: &str = r#","fresh_reentry_exits":true"#;
    fn run(extra: &str) -> Vec<(String, String, String)> { run_x(extra, HELD6, "") }
    fn run_exit(extra: &str, exit: &str) -> Vec<(String, String, String)> { run_x(extra, exit, FRESH) }
    fn run_x(extra: &str, exit: &str, exec: &str) -> Vec<(String, String, String)> {
        let mut b = from_ohlc(&(0..10).map(|i| { let c = 100. + i as f64; (c, c + 1., c - 1., c) }).collect::<Vec<_>>());
        b.date = ["01", "02", "03", "04", "05", "08", "09", "10", "11", "12"].iter().map(|d| format!("2024-01-{d}")).collect();
        let s = parse_spec(&format!(r#"{{"v":1,"direction":"short","entry":{{"all":[{{"lhs":{{"s":"close"}},"op":">","rhs":{{"value":1}}}}]}},"exit":{{"any":[{exit}]}},"execution":{{"fill":"close"{exec}}}{extra}}}"#)).unwrap();
        let fr = Frames::new(b);
        simulate(&compile(&s, &fr, &mut Cache::new()).unwrap(), &fr.d, 0, 9).into_iter().map(|t| (fr.d.date[t.legs[0].i][8..].to_string(), fr.d.date[t.exit_i][8..].to_string(), t.reason)).collect()
    }
    const M5: &str = r#"{"name":"Master 5DP","windows":[["2024-01-03","2024-01-05"]],"reentry":"#;
    fn days(t: &[(String, String, String)]) -> Vec<(&str, &str)> { t.iter().map(|(a, b, _)| (a.as_str(), b.as_str())).collect() }
    fn fresh_signal_run(signals: &[usize], extra: &str, exec: &str) -> Vec<Trade> {
        let mut b = from_ohlc(&(0..16).map(|i| {
            let close = if signals.contains(&i) { 50. } else { 60. };
            (close, close + 1., close - 1., close)
        }).collect::<Vec<_>>());
        b.date = (1..=16).map(|d| format!("2024-01-{d:02}")).collect();
        let s = parse_spec(&format!(r#"{{"v":1,"direction":"short","entry":{{"all":[{{"lhs":{{"s":"close"}},"op":"crosses_below","rhs":{{"value":55}}}}]}},"exit":{{"any":[{{"lhs":{{"s":"bars_held"}},"op":">=","rhs":{{"value":4}}}}]}},"execution":{{{exec}}}{extra}}}"#)).unwrap();
        let fr = Frames::new(b);
        simulate(&compile(&s, &fr, &mut Cache::new()).unwrap(), &fr.d, 0, 15)
    }
    #[test] fn fresh_signal_during_a_blocked_paper_trade_starts_its_own_exits() {
        let base = r#", "date_filter":{"windows":[["2024-01-04","2024-01-20"]],"reentry":"fresh"}"#;
        let t = fresh_signal_run(&[1, 3, 5], base, r#""fill":"close""#);
        // The blocked paper short runs 1 -> 5. A new signal at 3 opens a real short 3 -> 7;
        // the signal at 5 cannot open another position while that real short is held.
        assert_eq!(t.iter().map(|t| (t.legs[0].i, t.exit_i)).collect::<Vec<_>>(), [(3, 7)]);
    }
    #[test] fn fresh_signal_on_a_virtual_exit_bar_can_enter_while_the_actual_position_is_flat() {
        let base = r#", "date_filter":{"windows":[["2024-01-06","2024-01-20"]],"reentry":"fresh"}"#;
        let t = fresh_signal_run(&[1, 5], base, r#""fill":"close""#);
        assert_eq!(t.iter().map(|t| (t.legs[0].i, t.exit_i)).collect::<Vec<_>>(), [(5, 9)]);
    }
    #[test] fn a_running_unblock_keeps_the_virtual_exit_even_when_a_fresh_signal_coincides() {
        let w = r#", "blackouts":[{"name":"Master","windows":[["2024-01-03","2024-01-04"]],"reentry":"running"}]"#;
        let t = fresh_signal_run(&[1, 3], w, r#""fill":"close""#);
        assert_eq!(t.iter().map(|t| (t.legs[0].i, t.exit_i)).collect::<Vec<_>>(), [(1, 2), (3, 5)]);
    }
    #[test] fn restart_virtual_on_signal_lets_a_signal_inside_a_running_window_re_enter_at_its_end() {
        // ROC AFL 04-11 dp_running_trade: paper 1 -> 5 is cut at 4; the signal at 5 (inside the window, paper still open)
        // restarts the virtual trade 5 -> 9, so the window's end at 7 re-enters. Default ignores that signal: no re-entry.
        let w = r#", "blackouts":[{"name":"Master","windows":[["2024-01-05","2024-01-08"]],"reentry":"running"}]"#;
        let pairs = |t: Vec<Trade>| t.iter().map(|t| (t.legs[0].i, t.exit_i)).collect::<Vec<_>>();
        assert_eq!(pairs(fresh_signal_run(&[1, 5], w, r#""fill":"close""#)), [(1, 4)]);
        assert_eq!(pairs(fresh_signal_run(&[1, 5], w, r#""fill":"close","restart_virtual_on_signal":true"#)), [(1, 4), (7, 9)]);
        assert_eq!(pairs(fresh_signal_run(&[1, 5], w, r#""fill":"close","restart_virtual_on_signal":true,"fresh_reentry_exits":true"#)), [(1, 4), (7, 11)]);
    }
    #[test] fn a_fresh_signal_does_not_reopen_on_an_actual_exit_bar() {
        let w = r#", "blackouts":[{"name":"Later","windows":[["2024-01-10","2024-01-11"]],"reentry":"fresh"}]"#;
        let t = fresh_signal_run(&[1, 5], w, r#""fill":"close""#);
        assert_eq!(t.iter().map(|t| (t.legs[0].i, t.exit_i)).collect::<Vec<_>>(), [(1, 5)]);
    }
    #[test] fn a_delayed_fresh_entry_uses_its_fill_date_and_price() {
        let w = r#", "date_filter":{"windows":[["2024-01-07","2024-01-20"]],"reentry":"fresh"},"blackouts":[{"name":"QTR","windows":[["2024-01-08","2024-01-10"]],"reentry":"fresh"}]"#;
        let t = fresh_signal_run(&[1, 6], w, r#""prices":{"short":"open","cover":"close"},"delays":{"short":3,"cover":0}"#);
        assert_eq!(t.iter().map(|t| (t.legs[0].i, t.legs[0].px, t.exit_i)).collect::<Vec<_>>(), [(9, 60., 13)]);
    }
    #[test] fn a_fresh_entry_whose_delayed_fill_is_blocked_never_creates_a_trade() {
        let w = r#", "date_filter":{"windows":[["2024-01-04","2024-01-20"]],"reentry":"fresh"},"blackouts":[{"name":"QTR","windows":[["2024-01-05","2024-01-07"]],"reentry":"fresh"}]"#;
        assert!(fresh_signal_run(&[1, 3], w, r#""exit_fill":"close""#).is_empty());
    }
    #[test] fn a_virtual_trade_started_during_real_occupancy_can_later_resume_its_own_exits() {
        let w = r#", "date_filter":{"windows":[["2024-01-04","2024-01-20"]],"reentry":"fresh"},"blackouts":[{"name":"Master","windows":[["2024-01-09","2024-01-10"]],"reentry":"running"}]"#;
        let t = fresh_signal_run(&[1, 3, 7], w, r#""fill":"close""#);
        // Real 3 -> 7 outlives virtual 1 -> 5. The next virtual trade starts at 7 while
        // the real position exits; Running at 9 must retain that virtual trade's exit at 11.
        assert_eq!(t.iter().map(|t| (t.legs[0].i, t.exit_i)).collect::<Vec<_>>(), [(3, 7), (9, 11)]);
    }
    #[test] fn fresh_signals_honor_actual_cooldown_including_after_the_virtual_trade_ends() {
        let w = r#", "blackouts":[{"name":"QTR","windows":[["2024-01-03","2024-01-04"]],"reentry":"fresh"}]"#;
        let t = fresh_signal_run(&[1, 4, 6], w, r#""fill":"close","cooldown":{"bars":4}"#);
        assert_eq!(t.iter().map(|t| (t.legs[0].i, t.exit_i)).collect::<Vec<_>>(), [(1, 2), (6, 10)]);
    }
    #[test] fn fresh_signals_do_not_bypass_trade_limits_or_a_closed_trade_risk_halt() {
        let w = r#", "blackouts":[{"name":"QTR","windows":[["2024-01-03","2024-01-04"]],"reentry":"fresh"}]"#;
        for limit in [r#""max_trades":{"count":1,"per":"M"}"#, r#""risk":{"max_drawdown_pct":1}"#] {
            let t = fresh_signal_run(&[1, 4, 6], w, &format!(r#""fill":"close",{limit}"#));
            assert_eq!(t.iter().map(|t| (t.legs[0].i, t.exit_i)).collect::<Vec<_>>(), [(1, 2)]);
        }
    }
    #[test] fn a_fresh_filter_without_a_new_signal_does_not_resume_the_virtual_trade() {
        let w = r#", "blackouts":[{"name":"QTR","windows":[["2024-01-03","2024-01-05"]],"reentry":"fresh"}]"#;
        let t = fresh_signal_run(&[1, 7], w, r#""fill":"close""#);
        assert_eq!(t.iter().map(|t| (t.legs[0].i, t.exit_i)).collect::<Vec<_>>(), [(1, 2), (7, 11)]);
    }
    #[test] fn a_setup_armed_while_blocked_can_take_its_fresh_trigger() {
        let mut b = from_ohlc(&(0..12).map(|i| {
            let c = if [1, 3].contains(&i) { 50. } else { 60. };
            (c, c + 1., c - 1., c)
        }).collect::<Vec<_>>());
        b.date = (1..=12).map(|d| format!("2024-01-{d:02}")).collect();
        let s = parse_spec(r#"{"v":1,"direction":"short","entry":{"all":[{"setup":{"lhs":{"s":"close"},"op":">","rhs":{"value":55}},"trigger":{"lhs":{"s":"close"},"op":"crosses_below","rhs":{"value":55}}}]},"exit":{"any":[{"lhs":{"s":"bars_held"},"op":">=","rhs":{"value":4}}]},"execution":{"fill":"close"},"date_filter":{"windows":[["2024-01-04","2024-01-20"]],"reentry":"fresh"}}"#).unwrap();
        let fr = Frames::new(b);
        let t = simulate(&compile(&s, &fr, &mut Cache::new()).unwrap(), &fr.d, 0, 11);
        assert_eq!(t.iter().map(|t| (t.legs[0].i, t.exit_i)).collect::<Vec<_>>(), [(3, 7)]);
    }
    #[test] fn unfilled_orders_keep_their_lifetime_and_disarm_setups_on_the_signal() {
        let mut b = from_ohlc(&(0..16).map(|i| {
            let c = if i == 1 { 400. } else if [3, 8].contains(&i) { 250. } else { 60. };
            let h = if [4, 9].contains(&i) { 270. } else { c + 1. };
            (c, h, if i == 0 { 1. } else { c - 1. }, c)
        }).collect::<Vec<_>>());
        b.date = (1..=16).map(|d| format!("2024-01-{d:02}")).collect();
        let trigger = r#"{"lhs":{"s":"close"},"op":"crosses_above","rhs":{"value":200}}"#;
        for armed in [false, true] {
            let entry = if armed { format!(r#"{{"setup":{{"lhs":{{"s":"low"}},"op":"<","rhs":{{"value":5}}}},"trigger":{trigger}}}"#) } else { trigger.into() };
            let s = parse_spec(&format!(r#"{{"v":1,"direction":"short","entry":{{"all":[{entry}],"limit":{{"points":10}},"valid_bars":5}},"exit":{{"any":[{{"lhs":{{"s":"bars_held"}},"op":">=","rhs":{{"value":4}}}}]}},"execution":{{"exit_fill":"close"}},"blackouts":[{{"name":"Later","windows":[["2024-01-16","2024-01-20"]],"reentry":"fresh"}}]}}"#)).unwrap();
            let fr = Frames::new(b.clone());
            let t = simulate(&compile(&s, &fr, &mut Cache::new()).unwrap(), &fr.d, 0, 15);
            let spans: Vec<_> = t.iter().map(|t| (t.legs[0].i, t.exit_i)).collect();
            assert_eq!(spans, if armed { vec![] } else { vec![(9, 13)] });
        }
    }
    #[test] fn next_open_sharing_is_preserved_with_an_actual_cut_and_with_an_unused_window() {
        let mut b = from_ohlc(&(0..16).map(|i| { let p = 100. + i as f64; (p, p + 1., p - 1., p) }).collect::<Vec<_>>());
        b.date = (1..=16).map(|d| format!("2024-01-{d:02}")).collect();
        let run = |windows: &str, exec: &str| {
            let extra = if windows.is_empty() { String::new() } else { format!(r#", "blackouts":[{{"name":"QTR","windows":{windows},"reentry":"fresh"}}]"#) };
            let s = parse_spec(&format!(r#"{{"v":1,"direction":"short","entry":{{"all":[{{"lhs":{{"s":"close"}},"op":">","rhs":{{"value":1}}}}]}},"exit":{{"any":[{{"lhs":{{"s":"bars_held"}},"op":">=","rhs":{{"value":2}}}}]}},"execution":{{{exec}}}{extra}}}"#)).unwrap();
            let fr = Frames::new(b.clone());
            simulate(&compile(&s, &fr, &mut Cache::new()).unwrap(), &fr.d, 0, 15).into_iter()
                .map(|t| (t.legs[0].i, t.exit_i)).collect::<Vec<_>>()
        };
        assert_eq!(run(r#"[["2025-01-01","2025-01-02"]]"#, ""), run("", ""));
        assert_eq!(run(r#"[["2024-01-12","2024-01-13"]]"#, ""), [(1, 4), (4, 7), (7, 10), (10, 11), (13, 15)]);
        assert_eq!(run(r#"[["2024-01-02","2024-01-03"]]"#, r#""cooldown":{"bars":4,"after":"loss"}"#), [(3, 6), (6, 9), (14, 15)]);
        let close_exit = r#""prices":{"cover":"close"},"delays":{"cover":1}"#;
        assert_eq!(run(r#"[["2024-01-12","2024-01-13"]]"#, close_exit), [(1, 4), (5, 8), (9, 11), (13, 15)]);
    }
    #[test] fn a_date_filter_preserves_same_close_reversals_to_the_other_side() {
        let mut b = from_ohlc(&[100., 100., 110., 112., 90., 88., 110., 112.].map(|c| (c, c + 1., c - 1., c)));
        b.date = (1..=8).map(|d| format!("2024-01-{d:02}")).collect();
        for rule_exits in [false, true] {
            let exit = if rule_exits { r#"{"lhs":{"s":"close"},"op":"<","rhs":{"value":95}}"# } else { HELD6 };
            let s = parse_spec(&format!(r#"{{"v":1,"direction":"both","entry":{{"all":[{{"lhs":{{"s":"close"}},"op":"crosses_above","rhs":{{"value":105}}}}]}},"exit":{{"any":[{exit}]}},"short_side":{{"entry":{{"all":[{{"lhs":{{"s":"close"}},"op":"crosses_below","rhs":{{"value":95}}}}]}},"exit":{{"any":[{{"lhs":{{"s":"close"}},"op":">","rhs":{{"value":105}}}}]}}}},"execution":{{"fill":"close"}},"date_filter":{{"windows":[["2024-01-02","2024-01-20"]],"reentry":"fresh"}}}}"#)).unwrap();
            let fr = Frames::new(b.clone());
            let t = simulate(&compile(&s, &fr, &mut Cache::new()).unwrap(), &fr.d, 0, 7);
            assert_eq!(t.iter().map(|t| (t.legs[0].i, t.exit_i, t.dir)).collect::<Vec<_>>(), [(2, 4, 1.), (4, 6, -1.), (6, 7, 1.)]);
        }
    }
    #[test] fn a_future_order_fill_cannot_change_an_earlier_entry_decision() {
        let mut b = from_ohlc(&(0..16).map(|i| {
            let c = if i == 1 { 400. } else if i == 5 { 250. } else { 60. };
            (c, if i == 6 { 270. } else { c + 1. }, c - 1., c)
        }).collect::<Vec<_>>());
        b.date = (1..=16).map(|d| format!("2024-01-{d:02}")).collect();
        let s = parse_spec(r#"{"v":1,"direction":"short","entry":{"all":[{"lhs":{"s":"close"},"op":"crosses_above","rhs":{"value":150}}],"limit":{"points":10},"valid_bars":8},"exit":{"any":[{"lhs":{"s":"bars_held"},"op":">=","rhs":{"value":4}}]},"execution":{"exit_fill":"close"},"blackouts":[{"name":"QTR","windows":[["2024-01-04","2024-01-05"]],"reentry":"fresh"}]}"#).unwrap();
        for future_high in [61., 420.] {
            b.high[8] = future_high;
            let fr = Frames::new(b.clone());
            let t = simulate(&compile(&s, &fr, &mut Cache::new()).unwrap(), &fr.d, 0, 15);
            assert!(t.iter().all(|t| t.legs[0].i > 7), "the order at 1 must stay pending through bar 7: {future_high}");
        }
    }
    #[test] fn fresh_accepts_a_new_level_signal_with_its_own_exits() {
        let t = run(&format!(r#","blackouts":[{M5}"fresh"}}]"#));
        assert_eq!(days(&t), vec![("01", "03"), ("05", "12")]);
        assert_eq!(t[0].2, "Master 5DP: window started");
    }
    #[test] fn running_re_enters_on_the_exit_day_and_keeps_the_paper_trades_exit() {
        // default, the AFLs' continueOldATR (StochD, RSI, UltimateOscillator): the re-entered short ends with the paper trade
        let t = run(&format!(r#","blackouts":[{M5}"running"}}]"#));
        assert_eq!(days(&t), vec![("01", "03"), ("05", "09"), ("10", "12")]);
        assert_eq!(t[1].2, run("")[0].2); // the paper trade's own exit (bars_held from the 1st)
    }
    #[test] fn running_re_enters_on_the_exit_day_with_fresh_exits() {
        let t = run_x(&format!(r#","blackouts":[{M5}"running"}}]"#), HELD6, FRESH);
        // the re-entered short counts its 6 bars from the 5th (AFL Exitcount1 = 0 at the entry): still open on the 12th, so
        // the paper trade that starts on the 10th is not taken (no new short while one is open)
        assert_eq!(days(&t), vec![("01", "03"), ("05", "12")]);
        assert_eq!(t[1].2, "open");
    }
    #[test] fn a_clear_bar_is_re_entered_only_when_every_window_that_blocked_the_bar_before_is_running() {
        let qtr = |r: &str| format!(r#","blackouts":[{M5}"running"}},{{"name":"QTR Midcap","windows":[["2024-01-05","2024-01-08"]],"reentry":"{r}"}}]"#);
        assert_eq!(days(&run(&qtr("fresh"))), vec![("01", "03"), ("08", "12")]); // level mode fires a fresh signal on the clear 8th
        assert_eq!(days(&run(&qtr("running"))), vec![("01", "03"), ("08", "09"), ("10", "12")]);
        assert_eq!(days(&run_x(&qtr("running"), HELD6, FRESH)), vec![("01", "03"), ("08", "12")]);
    }
    #[test] fn a_base_period_with_reentry_cuts_at_its_end_and_running_rejoins_the_paper_trade_in_the_next() {
        let base = |r: &str| format!(r#","date_filter":{{"windows":[["2024-01-01","2024-01-04"],["2024-01-08","2024-01-20"]],"reentry":"{r}"}}"#);
        assert_eq!(days(&run(&base("fresh"))), vec![("01", "04"), ("08", "12")]);
        assert_eq!(days(&run(&base("running"))), vec![("01", "04"), ("08", "09"), ("10", "12")]);
        assert_eq!(days(&run_x(&base("running"), HELD6, FRESH)), vec![("01", "04"), ("08", "12")]);
        assert_eq!(run(&base("fresh"))[0].2, "date_filter: window ended");
    }
    #[test] fn a_re_entry_that_closes_by_its_own_exit_frees_the_next_paper_trade() {
        // exit after 2 bars: paper 1st → 3rd, 4th → 8th, 9th → 11th (no entry on the last bar); the window [3rd, 5th) blocks the 4th's trade at its entry,
        // Running re-enters on the 5th and that fresh short exits after its own 2 bars (the 9th, past its paper trade's 8th);
        // the rules then run again from the 10th, as the AFL takes the next signal once the short is closed
        let held2 = r#"{"lhs":{"s":"bars_held"},"op":">=","rhs":{"value":2}}"#;
        assert_eq!(days(&run_exit("", held2)), vec![("01", "03"), ("04", "08"), ("09", "11"), ("12", "12")]); // the last bar's signal opens (P6)
        assert_eq!(days(&run_exit(&format!(r#","blackouts":[{M5}"running"}}]"#), held2)), vec![("01", "03"), ("05", "09"), ("10", "12")]);
    }
    #[test] fn a_re_entry_cut_by_a_later_window_keeps_the_next_trade_out_until_it_closes() {
        // exit after 5 bars: paper 1st → 8th, 9th → open. The window [2nd, 4th) cuts the first short; Running re-enters on the
        // 4th (fresh, its own exit would be the 11th); the window [10th, 11th) cuts it on the 10th. The paper trade of the 9th
        // started while that short was open: no overlap (Ritik's "Trade4: positions overlap"), the rules run again from the 11th
        let held5 = r#"{"lhs":{"s":"bars_held"},"op":">=","rhs":{"value":5}}"#;
        let w = r#","blackouts":[{"name":"Master 5DP","windows":[["2024-01-02","2024-01-04"],["2024-01-10","2024-01-11"]],"reentry":"running"}]"#;
        let t = run_exit(w, held5);
        assert_eq!(days(&t), vec![("01", "02"), ("04", "10"), ("11", "12")]);
        assert!(t.windows(2).all(|p| p[0].1 < p[1].0), "{t:?}");
    }
    #[test] fn a_fresh_block_skips_its_bar_but_a_later_running_window_still_re_enters_the_paper_trade() {
        // paper 1st → 9th. The date filter (Fresh) starts on the 3rd, so the 1st is not taken; Master 5DP (Running) blocks the
        // 5th; on the 8th, its exit day, the paper trade still runs: short again (AmiBroker 05-03-2018, Nandini "TS STOCH D")
        let w = r#","date_filter":{"windows":[["2024-01-03","2024-01-20"]],"reentry":"fresh"},"blackouts":[{"name":"Master 5DP","windows":[["2024-01-05","2024-01-08"]],"reentry":"running"}]"#;
        assert_eq!(days(&run(w)), vec![("03", "05"), ("08", "09"), ("10", "12")]);
    }
    #[test] fn blackouts_are_for_short_strategies_with_their_own_exits() {
        let spec = |dir: &str, extra: &str| parse_spec(&format!(r#"{{"v":1,"direction":"{dir}","entry":{{"all":[{{"lhs":{{"s":"close"}},"op":">","rhs":{{"value":1}}}}]}},"exit":{{"any":[{{"lhs":{{"s":"bars_held"}},"op":">=","rhs":{{"value":6}}}}]}}{extra}}}"#));
        let b = format!(r#","blackouts":[{M5}"fresh"}}]"#);
        assert!(spec("short", &b).is_ok());
        assert!(format!("{:?}", spec("long", &b).unwrap_err()).contains("direction"));
        assert!(spec("short", r#","blackouts":[{"name":"X","windows":[["2024-01-03","2024-01-05"]],"reentry":"later"}]"#).is_err());
        assert!(spec("short", r#","date_filter":{"windows":[["2024-01-03","2024-01-05"]],"exit_at_change":false,"reentry":"fresh"}"#).is_err());
        // with reentry the date filter is no exit of its own: a spec with no exit rules is refused
        let none = |df: &str| parse_spec(&format!(r#"{{"v":1,"entry":{{"all":[{{"lhs":{{"s":"close"}},"op":">","rhs":{{"value":1}}}}]}},"exit":{{"any":[]}},"date_filter":{df}}}"#));
        assert!(none(r#"{"windows":[["2024-01-03","2024-01-05"]]}"#).is_ok());
        assert!(none(r#"{"windows":[["2024-01-03","2024-01-05"]],"reentry":"fresh"}"#).is_err());
    }
}

/// The setup / trigger / cancel node (AmiBroker's armed-flag loop) through the trade loop.
#[cfg(test)]
mod setup_tests {
    use super::simulate;
    use crate::lab::bars::Bars;
    use crate::lab::series::{compile, Cache, Compiled, Frames};
    use crate::lab::rules::parse_spec;
    use crate::lab::testdata::from_ohlc;
    const SETUP: &str = r#""setup":{"lhs":{"s":"low"},"op":"<","rhs":{"value":5}},"trigger":{"lhs":{"s":"close"},"op":">","rhs":{"value":200}}"#;
    const CANCEL: &str = r#","cancel":{"lhs":{"s":"high"},"op":">","rhs":{"value":500}}"#;
    const HELD2: &str = r#"{"lhs":{"s":"bars_held"},"op":">=","rhs":{"value":2}}"#;
    const AT_CLOSE: &str = r#","execution":{"fill":"close","exit_fill":"close"}"#;
    /// 40 calendar days from Monday 2024-01-01 of flat bars (100, 110, 90, 100); marked bars get low 1 (setup), high 600
    /// (cancel), close 250 (trigger) or open 200.
    fn marked(setup: &[usize], cancel: &[usize], trigger: &[usize], open: &[usize]) -> Bars {
        let f = |v: &[usize], i, on, off| if v.contains(&i) { on } else { off };
        let mut b = from_ohlc(&(0..40).map(|i| (f(open, i, 200., 100.), f(cancel, i, 600., 110.), f(setup, i, 1., 90.), f(trigger, i, 250., 100.))).collect::<Vec<_>>());
        b.date = (0..40).map(|i| crate::lab::resample::civil(crate::lab::resample::day_number("2024-01-01") + i)).collect();
        b
    }
    fn compiled(spec: &str, b: &Bars) -> Compiled { compile(&parse_spec(spec).unwrap(), &Frames::new(b.clone()), &mut Cache::new()).unwrap() }
    /// (entry bar, exit bar, direction) of every closed trade.
    fn run(spec: &str, b: &Bars) -> Vec<(usize, usize, f64)> { simulate(&compiled(spec, b), b, 0, b.len() - 1).iter().filter(|t| !t.open).map(|t| (t.legs[0].i, t.exit_i, t.dir)).collect() }
    fn armed_entry(extra: &str, exec: &str) -> String { format!(r#"{{"v":1,"entry":{{"all":[{{{SETUP}{extra}}}]}},"exit":{{"any":[{HELD2}]}}{exec}}}"#) }

    #[test] fn a_cancel_before_the_trigger_means_no_entry() {
        assert!(run(&armed_entry(CANCEL, AT_CLOSE), &marked(&[2], &[4], &[6], &[])).is_empty());
        // the cancel bar's own setup re-arms (cancel runs before setup)
        assert_eq!(run(&armed_entry(CANCEL, AT_CLOSE), &marked(&[2, 4], &[4], &[6], &[])), [(6, 8, 1.)]);
    }
    #[test] fn a_setup_has_no_window_limit() {
        assert_eq!(run(&armed_entry(CANCEL, AT_CLOSE), &marked(&[2], &[], &[32], &[])), [(32, 34, 1.)]);
    }
    #[test] fn an_entry_and_an_exit_disarm_the_setup() {
        let spec = armed_entry("", AT_CLOSE);
        // one setup, two triggers with a trade between: only the first enters; a new setup arms again
        assert_eq!(run(&spec, &marked(&[2, 12], &[], &[5, 10, 14], &[])), [(5, 7, 1.), (14, 16, 1.)]);
        // a setup inside the position (bar 6) is cleared by the exit on bar 7; one on the exit bar itself survives
        assert_eq!(run(&spec, &marked(&[2, 6], &[], &[5, 10], &[])), [(5, 7, 1.)]);
        assert_eq!(run(&spec, &marked(&[2, 7], &[], &[5, 10], &[])), [(5, 7, 1.), (10, 12, 1.)]);
        // next-open fills disarm on the signal bars, not the fill bars: entry signal 5 (fill 6), exit signal 8 (fill 9); a
        // setup on the exit signal bar 8 survives and arms the trigger on 12
        assert_eq!(run(&armed_entry("", ""), &marked(&[2], &[], &[5, 12], &[])), [(6, 9, 1.)]);
        assert_eq!(run(&armed_entry("", ""), &marked(&[2, 8], &[], &[5, 12], &[])), [(6, 9, 1.), (13, 16, 1.)]);
    }
    #[test] fn a_setup_on_the_trigger_bar_counts_from_the_next_bar() {
        assert_eq!(run(&armed_entry("", AT_CLOSE), &marked(&[3], &[], &[3], &[])), []);
        assert_eq!(run(&armed_entry("", AT_CLOSE), &marked(&[3], &[], &[3, 4], &[])), [(4, 6, 1.)]);
    }
    fn scaling_setup(exec: &str, price: &str, min_bars: usize, short: bool) -> String {
        armed_entry("", exec).replace(r#""entry":{"all"#, &format!(r#""entry":{{"scale_in":{{"legs":[0.4,0.3,0.3],"min_bars":{min_bars},"price":"{price}"}},"all"#))
            .replace(HELD2, &HELD2.replace(r#""value":2"#, r#""value":20"#))
            .replacen(r#""v":1"#, if short { r#""v":1,"direction":"short""# } else { r#""v":1"# }, 1)
    }
    fn entry_legs(spec: &str, b: &Bars) -> Vec<(usize, f64)> {
        let t = simulate(&compiled(spec, b), b, 0, b.len() - 1);
        assert_eq!(t.len(), 1, "{spec}");
        t[0].legs.iter().map(|l| (l.i, l.w)).collect()
    }
    #[test] fn setup_disarms_after_an_accepted_same_close_scale_in() {
        for short in [false, true] {
            let spec = scaling_setup(AT_CLOSE, "any", 1, short);
            // Setup 5 allows the add at 7; trigger 10 needs a fresh setup before taking the third leg.
            assert_eq!(entry_legs(&spec, &marked(&[1, 5], &[], &[2, 7, 10], &[])), [(2, 0.4), (7, 0.3)]);
        }
    }
    #[test] fn setup_disarms_on_the_delayed_scale_in_signal() {
        for (exec, delay) in [
            ("", 1),
            (r#","execution":{"delay_bars":2}"#, 2),
            (r#","execution":{"prices":{"buy":"high"},"delays":{"buy":2}}"#, 2),
        ] {
            for short in [false, true] {
                let exec = if short { exec.replace("buy", "short") } else { exec.into() };
                let spec = scaling_setup(&exec, "any", 1, short);
                assert_eq!(entry_legs(&spec, &marked(&[1, 5], &[], &[2, 7, 10], &[])), [(2 + delay, 0.4), (7 + delay, 0.3)], "{spec}");
            }
        }
    }
    #[test] fn setup_on_or_after_an_add_signal_survives_its_later_fill() {
        let exec = r#","execution":{"delay_bars":2}"#;
        for rearm in [7, 8] {
            let spec = scaling_setup(&exec, "any", 1, false);
            // Signal 7 fills on 9; setup 7 or 8 must survive that fill and allow signal 10.
            assert_eq!(entry_legs(&spec, &marked(&[1, 5, rearm], &[], &[2, 7, 8, 10], &[])), [(4, 0.4), (9, 0.3), (12, 0.3)]);
        }
        let spec = scaling_setup(AT_CLOSE, "any", 1, false);
        assert_eq!(entry_legs(&spec, &marked(&[1, 5, 7], &[], &[2, 7, 10], &[])), [(2, 0.4), (7, 0.3), (10, 0.3)]);
    }
    #[test] fn rejected_scale_in_signals_leave_the_setup_armed() {
        for short in [false, true] {
            let spec = scaling_setup(AT_CLOSE, "better", 1, short);
            let mut b = marked(&[1, 5], &[], &[2, 7, 10], &[]);
            // Reject 7's price, then accept 10 without another setup.
            b.close[7] = if short { 240. } else { 260. };
            b.close[10] = if short { 260. } else { 240. };
            assert_eq!(entry_legs(&spec, &b), [(2, 0.4), (10, 0.3)]);
        }
        let spec = scaling_setup(AT_CLOSE, "any", 6, false);
        assert_eq!(entry_legs(&spec, &marked(&[1, 3], &[], &[2, 4, 8], &[])), [(2, 0.4), (8, 0.3)]);
    }
    #[test] fn an_accepted_scale_in_disarms_the_sides_exit_setup_too() {
        let exit_setup = r#"{"setup":{"lhs":{"s":"high"},"op":">","rhs":{"value":500}},"trigger":{"lhs":{"s":"open"},"op":">","rhs":{"value":150}}}"#;
        let spec = scaling_setup(AT_CLOSE, "any", 1, false).replace(r#""exit":{"any":["#, &format!(r#""exit":{{"any":[{exit_setup},"#));
        for (rearm, exit) in [(false, 22), (true, 10)] {
            let b = marked(&[1, 5], if rearm { &[6, 7] } else { &[6] }, &[2, 7], &[10]);
            let t = simulate(&compiled(&spec, &b), &b, 0, b.len() - 1);
            assert_eq!((t.len(), t[0].legs.len(), t[0].exit_i), (1, 2, exit));
        }
    }
    #[test] fn an_exit_list_setup_arms_only_inside_the_position() {
        let spec = format!(r#"{{"v":1,"entry":{{"all":[{{"lhs":{{"s":"open"}},"op":">","rhs":{{"value":150}}}}]}},"exit":{{"any":[{{{SETUP}}}]}}{AT_CLOSE}}}"#);
        // the flat-time setup on bar 2 is cleared by the entry on bar 5, so the trigger on 7 does not exit; the setup on 9 arms 11
        assert_eq!(run(&spec, &marked(&[2, 9], &[], &[7, 11], &[5])), [(5, 11, 1.)]);
        // next-open: an exit setup on the entry signal bar 5 (fill 6) is kept, so the trigger on 8 exits at the open of 9
        assert_eq!(run(&spec.replace(AT_CLOSE, ""), &marked(&[5], &[], &[8], &[5])), [(6, 9, 1.)]);
        assert_eq!(compiled(&spec, &marked(&[], &[], &[], &[])).exit[0].label, "exit.any[0]: setup(low < 5) then trigger(close > 200)");
    }
    #[test] fn a_short_setup_mirrors_the_long_one() {
        let short = armed_entry("", AT_CLOSE).replacen(r#"{"v":1,"#, r#"{"v":1,"direction":"short","#, 1);
        assert_eq!(run(&short, &marked(&[2, 12], &[], &[5, 10, 14], &[])), [(5, 7, -1.), (14, 16, -1.)]);
        // direction both: the long side's trade does not disarm the short side's own setup (armed on 3, fires on 20)
        let both = format!(r#"{{"v":1,"direction":"both","entry":{{"all":[{{{SETUP}}}]}},"exit":{{"any":[{HELD2}]}},"short_side":{{"entry":{{"all":[{{"setup":{{"lhs":{{"s":"high"}},"op":">","rhs":{{"value":500}}}},"trigger":{{"lhs":{{"s":"open"}},"op":">","rhs":{{"value":150}}}}}}]}},"exit":{{"any":[{HELD2}]}}}}{AT_CLOSE}}}"#);
        assert_eq!(run(&both, &marked(&[2], &[3], &[5], &[20])), [(5, 7, 1.), (20, 22, -1.)]);
    }
    #[test] fn period_end_gates_only_the_trigger() {
        let m = |extra: &str| armed_entry(&format!(r#"{extra},"period_end":"M""#), AT_CLOSE);
        // bar 30 is 2024-01-31 (month end); bar 20 is mid-month
        assert_eq!(run(&m(""), &marked(&[2], &[], &[20, 30], &[])), [(30, 32, 1.)]);
        // a cancel on a mid-month bar still disarms
        assert!(run(&m(CANCEL), &marked(&[2], &[10], &[30], &[])).is_empty());
        // W: Sunday 2024-01-07 (bar 6) ends the week; the data's last bar is never a period end
        let w = armed_entry(r#","period_end":"W""#, AT_CLOSE);
        assert_eq!(run(&w, &marked(&[2], &[], &[5, 6], &[])), [(6, 8, 1.)]);
        assert!(simulate(&compiled(&w, &marked(&[2], &[], &[39], &[])), &marked(&[2], &[], &[39], &[]), 0, 39).is_empty());
        assert_eq!(crate::lab::series::describe_node(&parse_spec(&w).unwrap().entry[0]), "setup(low < 5) then trigger(close > 200) at week end");
    }
    #[test] fn a_rerun_of_the_same_compiled_spec_starts_disarmed() {
        let b = marked(&[2], &[], &[5, 30], &[]);
        let c = compiled(&armed_entry("", AT_CLOSE), &b);
        assert_eq!(simulate(&c, &b, 0, 39).len(), 1);
        assert!(simulate(&c, &b, 10, 39).is_empty()); // a later window does not inherit the earlier setup
    }
    #[test] fn scan_disarms_a_setup_when_it_fires() {
        let b = marked(&[2], &[], &[5, 6], &[]);
        let sig = crate::lab::scan::signals(&compiled(&armed_entry("", AT_CLOSE), &b), b.len());
        assert_eq!((0..40).filter(|&i| sig[0][i]).collect::<Vec<_>>(), [5]);
    }
    /// AFL parity on real data: VAULT_IDX_CSV=<idx_data.csv> cargo test -j 4 nifty_afl_parity -- --nocapture
    #[test] fn nifty_afl_parity() {
        let Ok(path) = std::env::var("VAULT_IDX_CSV") else { eprintln!("VAULT_IDX_CSV not set; NIFTY 50 parity skipped"); return };
        let b = Bars::from_rows(&crate::load_csv(&path).unwrap()["NIFTY 50"]);
        let (bb, band) = (r#"{"s":"bbpct","p":{"length":5,"mult":1}}"#, |out: &str| format!(r#"{{"s":"bb","p":{{"length":5,"mult":1}},"out":"{out}"}}"#));
        let spec = format!(r#"{{"v":1,"entry":{{"all":[{{"setup":{{"lhs":{bb},"op":"<","rhs":{{"value":0}}}},"trigger":{{"all":[{{"lhs":{{"s":"close"}},"op":">","rhs":{{"s":"open"}}}},{{"lhs":{{"s":"close"}},"op":">","rhs":{lo}}},{{"lhs":{{"s":"close"}},"op":"<","rhs":{up}}}]}},"cancel":{{"lhs":{{"s":"close"}},"op":">","rhs":{up}}}}}]}},"exit":{{"any":[{{"lhs":{{"s":"bars_held"}},"op":">=","rhs":{{"value":10}}}}]}}{AT_CLOSE}}}"#, lo = band("lower"), up = band("upper"));
        let t = simulate(&compiled(&spec, &b), &b, 0, b.len() - 1);
        eprintln!("{} trades; {}", t.len(), crate::lab::series::describe_node(&parse_spec(&spec).unwrap().entry[0]));
        for t in t.iter().take(5) { eprintln!("entry {} exit {}", b.date[t.legs[0].i], b.date[t.exit_i]); }
    }
    /// TradeTiger MATCH ST AFL (Supertrend 5 × 1, (H+L)/2, SMA of TR, with the crossed-band line → engine mode 2): the engine's
    /// AmiBroker Supertrend equals the AFL loop re-written here in float32 on every NIFTY 50 bar, and the 07-09-2012 trade exits on
    /// 08-10-2012 as in the AFL (needs VAULT_IDX_CSV).
    #[test] fn nifty_supertrend_afl_parity() {
        let Ok(path) = std::env::var("VAULT_IDX_CSV") else { eprintln!("VAULT_IDX_CSV not set; Supertrend parity skipped"); return };
        let b = Bars::from_rows(&crate::load_csv(&path).unwrap()["NIFTY 50"]);
        let (n, p, f) = (b.len(), 5usize, 1f32);
        let (h, l, c): (Vec<f32>, Vec<f32>, Vec<f32>) = (b.high.iter().map(|&x| x as f32).collect(), b.low.iter().map(|&x| x as f32).collect(), b.close.iter().map(|&x| x as f32).collect());
        // AmiBroker: TR Null on bar 0, ATR(p) = (TR + TR[1] + … + TR[p−1]) / p, all float32
        let tr: Vec<f32> = (0..n).map(|i| if i == 0 { f32::NAN } else { h[i].max(c[i - 1]) - l[i].min(c[i - 1]) }).collect();
        let atr: Vec<f32> = (0..n).map(|i| if i + 1 < p || i + 1 - p == 0 { f32::NAN } else { (1..p).fold(tr[i], |s, k| s + tr[i - k]) / p as f32 }).collect();
        let (mut up, mut dn): (Vec<f32>, Vec<f32>) = (0..n).map(|i| { let m = (h[i] + l[i]) / 2.; (m + atr[i] * f, m - atr[i] * f) }).unzip();
        let mut is_up = vec![true; n];
        for i in p..n {
            let c = c[i];
            is_up[i] = if c > up[i - 1] && c < dn[i - 1] && dn[i - 1] == dn[i - 2] { false } else if up[i - 1].is_nan() || c > up[i - 1] { true } else if c < dn[i - 1] { false } else { is_up[i - 1] };
            if is_up[i] && is_up[i - 1] { if !dn[i - 1].is_nan() { dn[i] = if dn[i].is_nan() { dn[i - 1] } else { dn[i].max(dn[i - 1]) } } }
            else if !is_up[i] && !is_up[i - 1] && !up[i - 1].is_nan() { up[i] = if up[i].is_nan() { up[i - 1] } else { up[i].min(up[i - 1]) } }
        }
        let eng = &super::super::testdata::go("supertrend", &b, &[("atr_length", 5.), ("factor", 1.), ("mode", 2.), ("price", 0.)])[0];
        let diff = (p..n).filter(|&i| eng[i].is_finite() && (if is_up[i] { dn[i] } else { up[i] }) as f64 != eng[i]).count();
        assert_eq!(diff, 0, "bars where the engine's Supertrend differs from the AFL loop");
        let st = r#"{"s":"supertrend","p":{"atr_length":5,"factor":1,"mode":2,"price":0}"#;
        let spec = format!(r#"{{"v":1,"entry":{{"all":[{{"lhs":{{"s":"close"}},"op":"crosses_above","rhs":{st},"out":"supertrend","offset":1}}}}]}},"exit":{{"any":[{{"lhs":{st},"out":"direction"}},"op":"crosses_above","rhs":{{"value":0}}}}]}}{AT_CLOSE}}}"#);
        let t = simulate(&compiled(&spec, &b), &b, 0, b.len() - 1);
        let sep = t.iter().find(|t| b.date[t.legs[0].i].to_string().starts_with("2012-09-07")).expect("the 07-09-2012 trade");
        eprintln!("{} trades; 07-09-2012 trade exits {}", t.len(), b.date[sep.exit_i]);
        assert!(b.date[sep.exit_i].to_string().starts_with("2012-10-08"));
    }

    // Candle Exit TimeFrame (Ritik Jain AFL "Candle Exit Parameter"): from the bar after the entry, count W/M period-end bars
    // (Upclose: the period closed above the previous period's close) and exit when the count reaches N.
    const WEEK_END: &str = r#"{"lhs":{"s":"period_end","out":"w"},"op":">","rhs":{"value":0}}"#;
    const MONTH_END: &str = r#"{"lhs":{"s":"period_end","out":"m"},"op":">","rhs":{"value":0}}"#;
    /// Close crosses above 150 enters at the close; the exit is since_entry count of `when` >= n.
    fn candle_exit(when: &str, n: u32) -> String {
        format!(r#"{{"v":1,"entry":{{"all":[{{"lhs":{{"s":"close"}},"op":"crosses_above","rhs":{{"value":150}}}}]}},"exit":{{"any":[{{"lhs":{{"since_entry":"count","when":{when}}},"op":">=","rhs":{{"value":{n}}}}}]}}{AT_CLOSE}}}"#)
    }
    /// Upclose: on the period's last bar, close > the previous completed period's close (tf offset 1; offset 0 is this period's own close).
    fn upclose(end: &str, tf: &str) -> String { format!(r#"{{"all":[{end},{{"lhs":{{"s":"close"}},"op":">","rhs":{{"s":"close","tf":"{tf}","offset":1}}}}]}}"#) }
    /// 70 weekday bars from Monday 2024-01-01 (Fridays are bars 4, 9, 14, …; month ends 22 = 31 Jan, 43 = 29 Feb, 64 = 29 Mar),
    /// close 100 except the given (bar, close) pairs.
    fn weekdays(set: &[(usize, f64)]) -> Bars {
        use crate::lab::resample::{civil, day_number};
        let mut c = vec![100.; 70];
        for &(i, v) in set { c[i] = v; }
        let mut b = from_ohlc(&c.iter().map(|&x| (x, x, x, x)).collect::<Vec<_>>());
        b.date = (day_number("2024-01-01")..).map(civil).filter(|d| (day_number(d) + 3).rem_euclid(7) < 5).take(70).collect();
        b
    }
    #[test] fn weekly_and_monthly_n_candle_exits_count_period_ends_after_the_entry_bar() {
        assert_eq!(weekdays(&[]).date[22], "2024-01-31");
        // entry Wednesday (bar 2): this week's Friday (4) is the first count, the 2nd week end (9) exits
        assert_eq!(run(&candle_exit(WEEK_END, 2), &weekdays(&[(2, 200.)])), [(2, 9, 1.)]);
        // entry on a Friday: its own week end is the entry bar and does not count
        assert_eq!(run(&candle_exit(WEEK_END, 2), &weekdays(&[(4, 200.)])), [(4, 14, 1.)]);
        assert_eq!(run(&candle_exit(MONTH_END, 2), &weekdays(&[(2, 200.)])), [(2, 43, 1.)]);
    }
    #[test] fn upclose_counts_only_periods_that_closed_above_the_previous_period() {
        // Friday closes 100, 90, 95, 80, 99: weeks 3 (bar 14) and 5 (bar 24) closed up; the Thursday before each closed 100,
        // so a bar-to-bar up-close would never count them
        let b = weekdays(&[(2, 200.), (9, 90.), (14, 95.), (19, 80.), (24, 99.)]);
        assert_eq!(run(&candle_exit(&upclose(WEEK_END, "W"), 2), &b), [(2, 24, 1.)]);
        // without the offset, close.W on the week's last bar is that week's own close: close > close.W never holds
        let same_week = upclose(WEEK_END, "W").replace(r#","offset":1"#, "");
        let t = simulate(&compiled(&candle_exit(&same_week, 1), &b), &b, 0, 69);
        assert!(t.len() == 1 && t[0].open);
        // months closing 100, 90, 120: March (bar 64) is the first up month
        let m = weekdays(&[(2, 200.), (43, 90.), (64, 120.)]);
        assert_eq!(run(&candle_exit(&upclose(MONTH_END, "M"), 1), &m), [(2, 64, 1.)]);
    }
    /// The AFL Exitcount loop re-written here on NIFTY 50 (Cross(C, MA(C, 20)) at the close; exit on the 3rd WeekEnd after the
    /// entry bar, WeekEnd as the AFL's DayOfWeek test): the engine's trades equal it (needs VAULT_IDX_CSV).
    #[test] fn nifty_weekly_candle_exit_afl_parity() {
        let Ok(path) = std::env::var("VAULT_IDX_CSV") else { eprintln!("VAULT_IDX_CSV not set; candle-exit parity skipped"); return };
        let b = Bars::from_rows(&crate::load_csv(&path).unwrap()["NIFTY 50"]);
        let n = b.len();
        let c = &b.close;
        let sma: Vec<f64> = (0..n).map(|i| if i < 19 { f64::NAN } else { c[i - 19..=i].iter().sum::<f64>() / 20. }).collect();
        let dow: Vec<i64> = b.date.iter().map(|d| (crate::lab::resample::day_number(d) + 4).rem_euclid(7)).collect(); // 0 Sunday
        // AFL: (Days > Ref(Days,-1) AND Days > Ref(Days,1) AND Ref(Days,1) != 0) OR Days == 0; Null neighbours are false
        let week_end: Vec<bool> = (0..n).map(|i| dow[i] == 0 || (i > 0 && i + 1 < n && dow[i] > dow[i - 1] && dow[i] > dow[i + 1] && dow[i + 1] != 0)).collect();
        for (name, when) in [("N candle", WEEK_END.to_string()), ("Upclose", upclose(WEEK_END, "W"))] {
            let mut prev_week_close = f64::NAN; // TimeFrameSet(inWeekly) Ref(Close, -1), read on the week's last bar
            let mut afl: Vec<(usize, Option<usize>)> = vec![];
            let (mut long, mut count) = (false, 0);
            for i in 1..n {
                let up = c[i] > prev_week_close;
                if !long && c[i] > sma[i] && c[i - 1] <= sma[i - 1] { afl.push((i, None)); long = true; count = 0; }
                else if long {
                    if week_end[i] && (name == "N candle" || up) { count += 1; }
                    if count == 3 { afl.last_mut().unwrap().1 = Some(i); long = false; }
                }
                if week_end[i] { prev_week_close = c[i]; }
            }
            let spec = candle_exit(&when, 3).replace(r#"{"value":150}"#, r#"{"s":"sma","p":{"length":20}}"#);
            let eng: Vec<(usize, Option<usize>)> = simulate(&compiled(&spec, &b), &b, 0, n - 1).iter().map(|t| (t.legs[0].i, (!t.open).then_some(t.exit_i))).collect();
            eprintln!("{name}: engine {} trades, AFL loop {} trades", eng.len(), afl.len());
            for (e, x) in eng.iter().take(5) { eprintln!("  entry {} exit {}", b.date[*e], x.map_or("open".into(), |x| b.date[x].clone())); }
            let first = eng.iter().zip(&afl).position(|(a, b)| a != b);
            assert!(eng == afl, "{name}: first difference at trade {first:?}: engine {:?} AFL {:?}", first.map(|k| eng[k]), first.and_then(|k| afl.get(k)));
        }
    }
}
#[cfg(test)]
mod afl_backtest_parameter_tests {
    use super::*;
    use crate::lab::rules::{parse_spec, LabError};
    use crate::lab::series::{compile, Cache, Frames};
    use crate::lab::testdata::from_ohlc;

    const ALWAYS: &str = r#"{"lhs":{"s":"close"},"op":">","rhs":{"value":0}}"#;
    const HELD1: &str = r#"{"any":[{"lhs":{"s":"bars_held"},"op":">=","rhs":{"value":1}}]}"#;
    fn trades(bars: &Bars, entry: &str, exit: &str, exec: &str, to: usize) -> Result<Vec<Trade>, LabError> {
        let spec = parse_spec(&format!(r#"{{"v":1,"entry":{{"all":[{entry}]}},"exit":{exit},"execution":{{"fill":"close"{exec}}}}}"#))?;
        let fr = Frames::new(bars.clone());
        Ok(simulate(&compile(&spec, &fr, &mut Cache::new())?, &fr.d, 0, to))
    }
    fn shape(t: &[Trade]) -> Vec<(usize, f64, usize, f64, bool, String)> { t.iter().map(|t| (t.legs[0].i, t.legs[0].px, t.exit_i, t.exit_px, t.open, t.reason.clone())).collect() }
    fn entries(t: &[Trade]) -> Vec<usize> { t.iter().map(|t| t.legs[0].i).collect() }
    fn flat(c: &[f64]) -> Bars { from_ohlc(&c.iter().map(|&x| (x, x + 1., x - 1., x)).collect::<Vec<_>>()) }

    #[test] fn foreign_filter_parses_the_afl_defaults_and_refuses_bad_values() {
        let spec = |ff: &str| parse_spec(&format!(r#"{{"v":1,"entry":{{"all":[{ALWAYS}]}},"exit":{HELD1},"execution":{{"foreign_filter":{ff}}}}}"#));
        let f = spec(r#"{"symbol":"NIFTY 50"}"#).unwrap().exec.foreign_filter.unwrap();
        assert_eq!((f.tf, f.period, f.factor1, f.factor2, f.price, f.bearish, f.exit), (crate::lab::resample::Tf::M, 5, 2., 1., 5, false, false), "the AFL's defaults");
        assert_eq!(spec(r#"{"symbol":"NIFTY 50"}"#).unwrap().foreign_symbols(), vec!["NIFTY 50"], "its symbol is loaded like a rule's");
        for bad in [r#"{}"#, r#"{"symbol":""}"#, r#"{"symbol":"X","tf":"Q"}"#, r#"{"symbol":"X","period":1}"#, r#"{"symbol":"X","period":2.5}"#,
                    r#"{"symbol":"X","price":8}"#, r#"{"symbol":"X","type":"up"}"#, r#"{"symbol":"X","exit":1}"#, r#"{"symbol":"X","factor1":0}"#, r#"{"symbol":"X","other":1}"#] {
            assert!(spec(bad).is_err(), "{bad}");
        }
        // its exit switch is an exit of its own: an empty rule list is then allowed, as with a date filter
        let exitless = |ff: &str| parse_spec(&format!(r#"{{"v":1,"entry":{{"all":[{ALWAYS}]}},"exit":{{"any":[]}},"execution":{{"foreign_filter":{ff}}}}}"#));
        assert!(exitless(r#"{"symbol":"X","exit":true}"#).is_ok());
        assert!(exitless(r#"{"symbol":"X"}"#).is_err());
    }
    #[test] fn foreign_filter_gates_entries_and_exits_on_the_symbols_supertrend() {
        use crate::lab::series::{compile_with, Others};
        // the run reads itself as the symbol (Others::get), daily filter, period 3: up 20 bars, then down 20 bars
        let closes: Vec<f64> = (0..20).map(|i| 100. + 5. * i as f64).chain((0..20).map(|i| 195. - 8. * i as f64)).collect();
        let mut b = flat(&closes);
        b.date = (0..closes.len()).map(|i| crate::lab::resample::civil(crate::lab::resample::day_number("2024-01-01") + i as i64)).collect();
        let fr = Frames::new(b.clone());
        let others = Others { run: "RUN".into(), close_fills: false, frames: std::sync::Arc::new(Default::default()), period: None };
        let run = |ff: &str, exit: &str| {
            let spec = parse_spec(&format!(r#"{{"v":1,"entry":{{"all":[{ALWAYS}]}},"exit":{exit},"execution":{{"fill":"close","foreign_filter":{ff}}}}}"#)).unwrap();
            simulate(&compile_with(&spec, &fr, &others, &mut Cache::new()).unwrap(), &fr.d, 0, closes.len() - 1)
        };
        let bull = entries(&run(r#"{"symbol":"RUN","tf":"D","period":3}"#, HELD1));
        assert!(!bull.is_empty() && bull.iter().all(|&i| (3..=21).contains(&i)), "bullish entries only while it rises (and the lines lag): {bull:?}");
        let bear = entries(&run(r#"{"symbol":"RUN","tf":"D","period":3,"type":"bearish"}"#, HELD1));
        assert!(bear.iter().any(|&i| i > 22), "bearish entries come in the fall: {bear:?}");
        // exit switch only: bought in the rise, sold once neither line is bullish
        let t = run(r#"{"symbol":"RUN","tf":"D","period":3,"exit":true}"#, r#"{"any":[]}"#);
        assert!(t[0].exit_i > 20 && t[0].reason.starts_with("execution.foreign_filter"), "{:?}", (t[0].legs[0].i, t[0].exit_i, &t[0].reason));
    }
    #[test] fn every_gate_off_leaves_the_trades_unchanged() {
        let mut b = flat(&[5., 6., 12., 13., 4., 15., 16., 3., 17., 18.]);
        b.volume = Some(vec![1.; 10]);
        let off = r#","dead_stock":false,"penny_price":0,"turnover_filter":false,"aux1":false,"aux2":false"#;
        for exit in [HELD1, r#"{"any":[{"lhs":{"s":"close"},"op":">","rhs":{"value":100}}]}"#] {
            assert_eq!(shape(&trades(&b, ALWAYS, exit, off, 9).unwrap()), shape(&trades(&b, ALWAYS, exit, "", 9).unwrap()));
        }
        // the lab may signal on bar 0 (the AFL's DEAD STOCK NO blocks a buy there; YES does not)
        assert_eq!(entries(&trades(&b, ALWAYS, HELD1, "", 9).unwrap())[0], 0);
    }
    #[test] fn penny_price_needs_the_signal_close_above_it() {
        let b = flat(&[5., 6., 12., 13., 4., 15., 16., 3., 17., 18.]);
        let t = trades(&b, ALWAYS, HELD1, r#","penny_price":10"#, 9).unwrap();
        assert_eq!(entries(&t), vec![2, 5, 8]);
        assert!(t.iter().all(|t| b.close[t.signal_i] > 10.));
        assert_eq!(entries(&trades(&b, ALWAYS, HELD1, r#","penny_price":12"#, 9).unwrap()), vec![3, 5, 8], "close == price is not above it");
    }
    #[test] fn turnover_needs_volume_times_close_above_the_years_floor() {
        // close 100: 2004 floor 2,00,000 (V 2000 equal, blocked; 2001 above); 2019 floor 70,00,000 (V 70000 equal, blocked)
        let mut b = flat(&[100.; 7]);
        b.date = ["2004-03-01", "2004-03-02", "2004-03-03", "2019-03-01", "2019-03-04", "2019-03-05", "2019-03-06"].map(String::from).to_vec();
        b.volume = Some(vec![2000., 2001., 1., 70000., 70001., 1., 1.]);
        assert_eq!(entries(&trades(&b, ALWAYS, HELD1, r#","turnover_filter":true"#, 6).unwrap()), vec![1, 4]);
        assert_eq!(entries(&trades(&b, ALWAYS, HELD1, "", 6).unwrap()), vec![0, 2, 4, 6]); // bar 6, the last, buys at its close (P6)
        assert_eq!((crate::lab::series::turnover_floor("1999-12-31"), crate::lab::series::turnover_floor("2016-06-01"), crate::lab::series::turnover_floor("2022-01-03")), (30_000., 4_000_000., 10_000_000.));
        // the strategy's own year-wise floor (V × C here: 2,00,000 2,00,100 100 | 70,00,000 70,00,100 100 100): 2004 from 150 lets
        // bars 0 and 1 pass, 2019 from 70,00,050 only bar 4, so the entries are 0 (held to 1) and 4
        assert_eq!(entries(&trades(&b, ALWAYS, HELD1, r#","turnover_filter":true,"turnover_floor":[[2004,150],[2019,7000050]]"#, 6).unwrap()), vec![0, 4]);
        // years before the first row use it: one row [2030, 1e9] blocks every bar here
        assert!(entries(&trades(&b, ALWAYS, HELD1, r#","turnover_filter":true,"turnover_floor":[[2030,1000000000]]"#, 6).unwrap()).is_empty());
        let afl: Vec<(i32, f64)> = vec![(0, 30_000.), (2000, 50_000.), (2004, 200_000.), (2005, 400_000.), (2006, 600_000.), (2007, 800_000.), (2010, 1_000_000.), (2011, 2_000_000.), (2012, 2_500_000.), (2013, 3_000_000.), (2014, 3_500_000.), (2015, 4_000_000.), (2017, 5_000_000.), (2018, 6_000_000.), (2019, 7_000_000.), (2020, 8_000_000.), (2021, 9_000_000.), (2022, 10_000_000.)];
        for y in 1990..2030 { let d = format!("{y}-06-30"); assert_eq!(crate::lab::series::turnover_floor_in(&d, Some(&afl)), crate::lab::series::turnover_floor(&d), "{y}: the page's default table is the AFL's"); }
        for bad in [r#""turnover_floor":[]"#, r#""turnover_floor":[[2005,1],[2004,2]]"#, r#""turnover_floor":[[2004.5,1]]"#, r#""turnover_floor":[[2004,-1]]"#, r#""turnover_floor":[[2004]]"#, r#""turnover_floor":{"2004":1}"#] {
            assert!(parse_spec(&format!(r#"{{"v":1,"entry":{{"all":[{{"lhs":{{"s":"close"}},"op":">","rhs":{{"value":0}}}}]}},"exit":{{"any":[]}},"execution":{{{bad}}}}}"#)).is_err(), "{bad}");
        }
        b.volume = None;
        assert_eq!(trades(&b, ALWAYS, HELD1, r#","turnover_filter":true"#, 6).unwrap_err().status(), "needs_data");
    }
    #[test] fn aux_on_needs_aux_one_on_the_signal_bar_and_the_column() {
        let mut b = flat(&[10.; 8]);
        b.aux[0] = Some(vec![0., 0., 1., 0., 1., 0., f64::NAN, 1.]);
        assert_eq!(entries(&trades(&b, ALWAYS, HELD1, r#","aux1":true"#, 7).unwrap()), vec![2, 4, 7]); // bar 7, the last, has Aux1 = 1 (P6)
        assert_eq!(entries(&trades(&b, ALWAYS, HELD1, r#","aux1":false"#, 7).unwrap()), vec![0, 2, 4, 6]);
        let e = trades(&b, ALWAYS, HELD1, r#","aux2":true"#, 7).unwrap_err();
        assert_eq!((e.status(), e.message().contains("Aux2 column")), ("needs_data", true));
    }
    #[test] fn dead_stock_sells_at_the_last_bars_close_and_takes_no_last_bar_buy() {
        let b = flat(&[10., 10., 11., 12., 13., 14.]);
        let never = r#"{"any":[{"lhs":{"s":"close"},"op":">","rhs":{"value":100}}]}"#;
        let off = trades(&b, ALWAYS, never, "", 5).unwrap();
        assert_eq!(shape(&off), vec![(0, 10., 5, 14., true, "open".into())]);
        let on = trades(&b, ALWAYS, never, r#","dead_stock":true"#, 5).unwrap();
        assert_eq!(shape(&on), vec![(0, 10., 5, 14., false, "execution.dead_stock: last bar".into())]);
        // a window ending before the symbol's last bar keeps the open mark
        assert!(trades(&b, ALWAYS, never, r#","dead_stock":true"#, 4).unwrap()[0].open);
        // a signal on the last bar never buys
        let last = r#"{"lhs":{"s":"close"},"op":">","rhs":{"value":13.5}}"#;
        assert!(trades(&b, last, never, r#","dead_stock":true"#, 5).unwrap().is_empty());
        // next-open fills: the second-to-last bar's signal buys the last open and sells that bar's close
        let spec = parse_spec(&format!(r#"{{"v":1,"entry":{{"all":[{{"lhs":{{"s":"close"}},"op":">","rhs":{{"value":12.5}}}}]}},"exit":{never},"execution":{{"dead_stock":true}}}}"#)).unwrap();
        let fr = Frames::new(b.clone());
        let t = simulate(&compile(&spec, &fr, &mut Cache::new()).unwrap(), &fr.d, 0, 5);
        assert_eq!(shape(&t), vec![(5, 14., 5, 14., false, "execution.dead_stock: last bar".into())]);
    }
    #[test] fn gate_values_are_validated() {
        let spec = |x: &str| parse_spec(&format!(r#"{{"v":1,"entry":{{"all":[{ALWAYS}]}},"exit":{HELD1},"execution":{{{x}}}}}"#));
        for bad in [r#""penny_price":-1"#, r#""penny_price":"5""#, r#""dead_stock":1"#, r#""turnover_filter":"yes""#, r#""aux1":0"#, r#""hold_delisted":1"#, r#""hold_delisted":true,"dead_stock":true"#] { assert!(spec(bad).is_err(), "{bad}"); }
        assert!(spec(r#""hold_delisted":true"#).unwrap().exec.hold_delisted && !spec("").unwrap().exec.hold_delisted, "off unless asked for");
        let s = spec(r#""penny_price":2.5,"dead_stock":true,"turnover_filter":true,"aux2":true"#).unwrap();
        assert_eq!((s.exec.penny_price, s.exec.dead_stock, s.exec.turnover_filter, s.exec.aux), (2.5, true, true, [false, true]));
        let port = r#"{"v":1,"entry":{"all":[{"lhs":{"s":"close"},"op":">","rhs":{"value":0}}]},"exit":{"any":[{"lhs":{"s":"bars_held"},"op":">=","rhs":{"value":5}}]},"execution":{"capital":1000000,"penny_price":5},"portfolio":{"universe":{"tickers":["SPY","QQQ"]},"max_open":2}}"#;
        // a portfolio applies the gates per member (rules.rs portfolio_rules)
        assert_eq!(parse_spec(port).unwrap().exec.penny_price, 5.);
    }
}

#[cfg(test)]
mod levels_tests {
    use super::*;
    use crate::lab::rules::{Exec, Op};
    use crate::lab::series::{DualBands, RCond, Val};
    use crate::lab::testdata::from_ohlc;

    fn rule(set: &[usize]) -> RCond { RCond { lhs: Val::Arr((0..10).map(|i| if set.contains(&i) { 1. } else { 0. }).collect()), op: Op::Gt, rhs: Val::Const(0.5), label: "rule".into() } }
    fn with(entry: &[usize], exit: &[usize], exec: Exec) -> Compiled { Compiled { exec, ..Compiled::new(vec![rule(entry)], vec![rule(exit)]) } }
    fn close_fill() -> Exec { Exec { fill: Fill::Close, exit_fill: Fill::Close, ..Exec::default() } }
    fn bars() -> Bars { from_ohlc(&(0..10).map(|i| { let o = 100. + i as f64; (o, o + 1., o - 1., o + 0.5) }).collect::<Vec<_>>()) }
    fn col(v: &[BarLevels], f: fn(&BarLevels) -> Option<f64>) -> Vec<Option<f64>> { v.iter().map(|l| f(l).map(|x| (x * 1e9).round() / 1e9)).collect() }
    fn pos(v: &[BarLevels]) -> Vec<i8> { v.iter().map(|l| l.pos).collect() }

    #[test] fn stop_and_target_long_and_short() {
        let exec = Exec { stop_loss: Some(Dist::Pct(2.)), target: Some(Dist::Pct(3.)), ..close_fill() };
        // long at bar 2's close 102.5: stop 100.45, target 105.575; bar 5's high 106 takes the target (flat at its end)
        let c = with(&[2], &[], exec.clone());
        let v = simulate_levels(&c, &bars(), 0, 9);
        assert_eq!(simulate(&c, &bars(), 0, 9)[0].exit_i, 5);
        assert_eq!(pos(&v), [0, 0, 1, 1, 1, 0, 0, 0, 0, 0]);
        let (s, t) = (Some(100.45), Some(105.575));
        assert_eq!(col(&v, |l| l.stop), [None, None, s, s, s, None, None, None, None, None]);
        assert_eq!(col(&v, |l| l.target), [None, None, t, t, t, None, None, None, None, None]);
        assert!(v.iter().all(|l| l.trailing.is_none() && l.dual_active.is_none() && l.line_init.is_none()));
        // short at 102.5: stop 104.55 above, target 99.425 below; bar 4's high 105 reaches the stop
        let v = simulate_levels(&with(&[2], &[], Exec { short: true, ..exec }), &bars(), 0, 9);
        assert_eq!(pos(&v), [0, 0, -1, -1, 0, 0, 0, 0, 0, 0]);
        assert_eq!(col(&v, |l| l.stop)[2..4], [Some(104.55); 2]);
        assert_eq!(col(&v, |l| l.target)[2..4], [Some(99.425); 2]);
    }
    #[test] fn trailing_appears_once_armed() {
        let exec = Exec { trailing: Some(Dist::Pct(2.)), trail_activate: Some(Dist::Pct(3.)), ..close_fill() };
        let mut b = bars();
        // entry 102.5 arms at 105.575: bar 5's high 106 arms it, level for bar 6 = 106 × 0.98 = 103.88, bar 6's low 103.8 exits
        b.high[3] = 103.9; b.low[4] = 101.8; b.high[5] = 106.; b.low[6] = 103.8;
        let c = with(&[2], &[], exec);
        let v = simulate_levels(&c, &b, 0, 9);
        assert_eq!((simulate(&c, &b, 0, 9)[0].exit_i, pos(&v)), (6, vec![0, 0, 1, 1, 1, 1, 0, 0, 0, 0]));
        assert_eq!(col(&v, |l| l.trailing), [None, None, None, None, None, Some(103.88), None, None, None, None]);
    }
    #[test] fn breakeven_moves_the_reported_stop() {
        let exec = Exec { stop_loss: Some(Dist::Pct(5.)), breakeven: Some((Dist::Pct(2.), Some(Dist::Points(0.5)))), ..close_fill() };
        let mut b = bars(); // entry 102.5: stop 97.375; bar 4's high 105 ≥ 104.55 moves it to 103; bar 5's low 102.9 exits there
        b.low[5] = 102.9;
        let v = simulate_levels(&with(&[2], &[], exec), &b, 0, 9);
        assert_eq!(pos(&v), [0, 0, 1, 1, 1, 0, 0, 0, 0, 0]);
        assert_eq!(col(&v, |l| l.stop)[..6], [None, None, Some(97.375), Some(97.375), Some(103.), None]);
    }
    const CLOSES: [f64; 10] = [10., 10., 11., 12., 13., 12., 11.4, 11.9, 10.5, 10.];
    /// The dual_since_tests fixture (entry at bar 1's close), mirrored around 20 for a short.
    fn dual(short: bool) -> (Compiled, Bars) {
        let m = |v: Vec<f64>| if short { v.iter().map(|x| 20. - x).collect() } else { v };
        let close = m(CLOSES.to_vec());
        let mut c = with(&[1], &[], Exec { short, ..close_fill() });
        c.exit = vec![];
        c.dual = Some(DualBands { init: m(vec![9., 9., 9.5, 10., 10.5, 11., 11., 11., 11., 11.]), fav: m(vec![8., 8., 8., 9., 9.5, 10., 10., 10., 11.5, 11.]),
            up: m(vec![12.; 10]), close: close.clone(), end: vec![false; 10], end_only: false });
        (c, from_ohlc(&close.iter().map(|&x| (x, x, x, x)).collect::<Vec<_>>()))
    }
    #[test] fn dual_atr_levels_are_the_ones_the_next_close_is_tested_against() {
        let (c, b) = dual(false);
        let v = simulate_levels(&c, &b, 0, 9);
        let t = simulate(&c, &b, 0, 9);
        assert_eq!((t[0].exit_i, t[0].reason.as_str()), (9, "exit.dual_atr"));
        assert_eq!(pos(&v), [0, 1, 1, 1, 1, 1, 1, 1, 1, 0]);
        // hand-computed: the ratchet through each bar; bar 4's close 13 clears the switch band 12, so favour is active from there
        let n = None;
        assert_eq!(col(&v, |l| l.dual_init), [n, Some(9.), Some(9.5), Some(10.), Some(10.5), Some(11.), Some(11.), Some(11.), Some(11.), n]);
        assert_eq!(col(&v, |l| l.dual_fav), [n, Some(8.), Some(8.), Some(9.), Some(9.5), Some(10.), Some(10.), Some(10.), Some(11.5), n]);
        assert_eq!(col(&v, |l| l.dual_switch), [n, Some(12.), Some(12.), Some(12.), Some(12.), Some(12.), Some(12.), Some(12.), Some(12.), n]);
        assert_eq!(col(&v, |l| l.dual_active), [n, Some(9.), Some(9.5), Some(10.), Some(9.5), Some(10.), Some(10.), Some(10.), Some(11.5), n]);
        // the exit is the first bar whose close is below the previous row's reported active stop
        assert_eq!((2..10).find(|&k| CLOSES[k] < v[k - 1].dual_active.unwrap()), Some(t[0].exit_i));
        // a short reports real prices: the mirror of the long's levels, and exits on the first close above them
        let (c, b) = dual(true);
        let s = simulate_levels(&c, &b, 0, 9);
        assert_eq!(simulate(&c, &b, 0, 9)[0].exit_i, 9);
        assert_eq!(pos(&s), [0, -1, -1, -1, -1, -1, -1, -1, -1, 0]);
        for f in [|l: &BarLevels| l.dual_init, |l: &BarLevels| l.dual_fav, |l: &BarLevels| l.dual_switch, |l: &BarLevels| l.dual_active] {
            assert_eq!(col(&s, f), col(&v, f).iter().map(|x| x.map(|x| 20. - x)).collect::<Vec<_>>());
        }
        assert_eq!((2..10).find(|&k| b.close[k] > s[k - 1].dual_active.unwrap()), Some(9));
    }
    #[test] fn a_date_clip_reports_the_real_position_not_the_paper_one() {
        let mut c = with(&[2], &[], Exec { stop_loss: Some(Dist::Pct(10.)), ..close_fill() });
        c.clip = vec![crate::lab::series::Clip { blocked: (0..10).map(|i| i == 5).collect(), running: false, why: "blocked".into() }];
        let v = simulate_levels(&c, &bars(), 0, 9);
        // the paper trade stays open to bar 9; the real one is covered at bar 5's close and a Fresh clip waits for a new signal
        assert_eq!((simulate(&c, &bars(), 0, 9)[0].exit_i, pos(&v)), (5, vec![0, 0, 1, 1, 1, 0, 0, 0, 0, 0]));
        assert_eq!(col(&v, |l| l.stop), [None, None, Some(92.25), Some(92.25), Some(92.25), None, None, None, None, None]);
    }
    #[test] fn recording_never_changes_the_trades() {
        let mut b = bars();
        b.low[4] = 100.; b.high[5] = 106.; b.low[6] = 103.8;
        let mut atr = with(&[2], &[], Exec { stop_loss: Some(Dist::Atr { mult: 2., length: 14 }), trailing: Some(Dist::Atr { mult: 1., length: 14 }), ..Exec::default() });
        atr.atr.insert(14, vec![f64::NAN, f64::NAN, 1., 1., 50., 50., 50., 50., 50., 50.]);
        let mut lim = bars();
        lim.low[3] = 101.; // the 1% limit 101.475 fills on bar 3
        let mut rev = with(&[1, 6], &[], close_fill());
        rev.other = Some(Box::new(with(&[3], &[], Exec { short: true, ..close_fill() })));
        let fixtures = [
            (with(&[2, 4], &[], Exec { stop_loss: Some(Dist::Pct(2.)), target: Some(Dist::Pct(3.)), ..close_fill() }), bars()),
            (with(&[2], &[7], Exec { trailing: Some(Dist::Pct(2.)), trail_activate: Some(Dist::Pct(3.)), ..close_fill() }), b.clone()),
            (with(&[2], &[], Exec { stop_loss: Some(Dist::Pct(5.)), breakeven: Some((Dist::Pct(2.), Some(Dist::Points(0.5)))), ..close_fill() }), b.clone()),
            (with(&[1, 5], &[3, 8], Exec { take_profits: vec![(Dist::Pct(1.), 0.5)], ..Exec::default() }), bars()),
            (with(&[2], &[6], Exec { limit: Some(Dist::Pct(1.)), stop_loss: Some(Dist::Pct(1.)), exit_fill: Fill::Close, ..Exec::default() }), lim),
            (with(&[1, 2, 3], &[8], Exec { delay: 2, ..Exec::default() }), bars()),
            (atr, b),
            (rev, bars()),
            dual(false), dual(true),
        ];
        for (k, (c, b)) in fixtures.iter().enumerate() {
            let mut rec = vec![];
            let (t, e, _) = signal_events_rec(c, b, 0, 9, None, None, Some(&mut rec));
            assert_eq!((&t, &e), (&simulate(c, b, 0, 9), &simulate_events(c, b, 0, 9).1), "fixture {k}");
            assert!(!t.is_empty(), "fixture {k}");
            // the recorded position is the trades' own: held from the entry bar, flat on the exit bar
            assert_eq!(pos(&rec), held_by(&t, 0, 9), "fixture {k}");
            assert_eq!(simulate_levels(c, b, 2, 7).len(), 6);
        }
    }
}
#[cfg(test)]
mod swing_entry_tests {
    use super::*;
    use crate::lab::rules::parse_spec;
    use crate::lab::series::{compile, Cache, Frames};
    use crate::lab::testdata::from_ohlc;
    const CLOSES: [f64; 14] = [100., 98., 96., 100., 102., 97., 96., 95., 93., 94., 99., 94., 93., 92.];
    fn run(extra: &str) -> Vec<(usize, usize)> {
        let b = from_ohlc(&CLOSES.iter().map(|&c| (c, c + 0.5, c - 0.5, c)).collect::<Vec<_>>());
        let s = parse_spec(&format!(r#"{{"v":1,"entry":{{"all":[{{"swing":{{"of":"close","rise_pct":5,"fall_pct":5}}}}]}},"exit":{{"any":[{{"lhs":{{"s":"bars_held"}},"op":">=","rhs":{{"value":2}}}}]}},"execution":{{"fill":"close"}}{extra}}}"#)).unwrap();
        let fr = Frames::new(b);
        simulate(&compile(&s, &fr, &mut Cache::new()).unwrap(), &fr.d, 0, CLOSES.len() - 1).into_iter().map(|t| (t.legs[0].i, t.exit_i)).collect()
    }
    #[test] fn rise_then_fall_enters_and_an_exit_restarts_the_swing_from_the_exit_close() {
        // low 96 (bar 2), 102 on bar 4 is > 5 % above it, 96 on bar 6 is < 102 × 0.95: buy; sold on bar 8 at 93.
        // The sell resets the swing: the low restarts at 93, 99 (bar 10) is the new rise, 94 (bar 11) < 99 × 0.95 buys again.
        // Without the reset, bar 9 (94 < 102 × 0.95) would buy straight after the sell.
        assert_eq!(run(""), vec![(6, 8), (11, 13)]);
    }
    #[test] fn a_date_filter_window_start_restarts_the_swing() {
        // the window opens on bar 5 (97): the low restarts there, so 102 before it no longer counts and nothing rises 5 %
        // until bar 10 (99 vs low 93 on bar 8); bar 11 (94) buys
        let d = |i: usize| crate::lab::testdata::from_ohlc(&CLOSES.iter().map(|&c| (c, c, c, c)).collect::<Vec<_>>()).date[i].clone();
        let t = run(&format!(r#","date_filter":{{"windows":[["{}","2999-01-01"]]}}"#, d(5)));
        assert_eq!(t, vec![(11, 13)]);
    }
    #[test] fn the_swing_rule_is_a_top_level_long_entry_with_percentages_between_0_and_100() {
        let spec = |entry: &str, exit: &str, extra: &str| parse_spec(&format!(r#"{{"v":1,"entry":{{"all":[{entry}]}},"exit":{{"any":[{exit}]}},"execution":{{"fill":"close"}}{extra}}}"#));
        let (sw, held) = (r#"{"swing":{"rise_pct":5,"fall_pct":5}}"#, r#"{"lhs":{"s":"bars_held"},"op":">=","rhs":{"value":2}}"#);
        assert!(matches!(&spec(sw, held, "").unwrap().entry[0], crate::lab::rules::Node::Swing { high: false, .. }));
        let err = |r: Result<crate::lab::rules::Spec, crate::lab::rules::LabError>| format!("{:?}", r.err().expect("refused"));
        assert!(err(spec(&format!(r#"{{"all":[{sw}]}}"#), held, "")).contains("only allowed as a top-level entry rule"));
        let e = err(spec(r#"{"lhs":{"s":"close"},"op":">","rhs":{"value":1}}"#, sw, "")); assert!(e.contains("only allowed as a top-level entry rule"), "{e}");
        assert!(err(spec(r#"{"swing":{"rise_pct":0,"fall_pct":5}}"#, held, "")).contains("rise_pct must be a number above 0"));
        assert!(err(spec(r#"{"swing":{"of":"low","rise_pct":5,"fall_pct":5}}"#, held, "")).contains("of must be close or high"));
        assert!(err(spec(sw, held, r#","direction":"short""#)).contains("long entry"));
        assert!(err(spec(sw, held, r#","date_filter":{"windows":[["2024-01-01","2024-02-01"]],"reentry":"fresh"}"#)).contains("plain date filter"));
    }
}
