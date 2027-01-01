//! Lane K80 (13 Nov 2026; authors/titles-1030/K80.tsv): Joe Ross, "Trading by the Minute" (revised 1999, 2001 printing; the
//! 1991 revision read as well). Book id "jr_tbtm". Research share 'Trading Books/Joe Ross - Trading by the Minute/' (both
//! editions are page scans: OCR authors/ross/text/ocr/minute1999.txt and minute1991.txt, read in full by the 22 Oct Ross reading,
//! authors/ross/agents/by_the_minute; K80 re-read the 1991 rule chapters, K80w/ocr). Pages: 1999 PDF page (printed = PDF - 3).
//! Two rules are complete in the 1999 edition and are coded on the vault's 1-minute files (intraday_ep::K80, the four minute
//! tickers), as day trades on 5-minute session bars with the book's "violation method" exit:
//!  * jr_tbtm_shrl  Sagging Highs / Rising Lows (PDF 171-174, 353);
//!  * jr_tbtm_3day  the intermediate entry signal, a breakout of the last three days' extreme (PDF 54, 112).
//! The other methods are held (duplicates, judgement, or the 1991 dollar money management), with the reason on each card.
//! Independent reference: authors/titles-1030/K80w/k80_ref.py (written from the pages, not from this file).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;
use crate::intraday_ep6::{self as ep6, Ev, Seg};

pub const BOOK: &str = "jr_tbtm";
/// Coded minute rules (admitted through intraday_ep::K80 on the four minute tickers).
pub const INTRA: &[&str] = &["jr_tbtm_shrl", "jr_tbtm_3day", "jr_tbtm_segment_count", "jr_tnt_revscalp", "jr_tnt_trap"];
/// Daily futures cards (admitted through futures::CARDS_K4TTM).
pub const DAILY: &[&str] = &["jr_tbtm_segments"];

const SRC: &str = "Joe Ross, Trading by the Minute (revised 1999, 2001 printing; 1991 revision also read). Research-share page scans, OCR authors/ross/text/ocr (PDF pages cited; printed = PDF - 3).";
const VIOLATION: &str = "X|Violation method, the whole position at the first violation (\"you have a choice as to whether or not you would sell the entire position at the time of the violation\", PDF 74): \"If I see two reversal bars in a series of price bars that are moving in the desired direction away from my entry point\" (a reversal bar closes against the trade: \"in an up move ... two bars which close lower than they open\", PDF 73) -> out at the close of the second; \"If I see a bar that makes a lower low in an up move, or a price bar that makes a higher high in a down move\" (PDF 72-73) -> out one tick beyond the previous bar's low (high), on the minute it is reached";
const DAYTRADE: &str = "X|\"WE WILL NEVER CARRY A DAYTRADE OVERNIGHT! We will always be out by the close of trading\" (PDF 34): square-off at the close of the session's last bar (conversion to a position trade is the trader's option, PDF 188-190, not used)";
const READ: &str = "A|Read: 5-minute session-aligned bars from the 1-minute file (the book's S&P day-trading chart, \"daytrading a five minute chart\", PDF 12-14), counted inside today's session only (\"interested only in what is happening today\", 1991 p.23); 1 tick = the instrument's tick (US 0.01, NSE 0.05; #57); the violation stop works from the entry bar (after the fill, on the minute path) with the bar before as its reference; reversal bars are counted from the entry bar inclusive; one position at a time; orders, fills and the order inside a minute on the real 1-minute path (intraday_ep6::walk_minutes)";

const TNT1: &str = super::joe_ross_rules::TNT1;
const TNT1_SRC: &str = "Joe Ross & Mark Cherlin, Electronic Trading TNT I (PDF text, page numbers of the file). No performance table is printed.";
const TNT_VIOLATION: &str = "X|Violation method (p.99-100): out on a bar that makes a lower low (higher high when short), or at the close of the second reversal bar since entry, consecutive or not.";

macro_rules! def {
    ($id:expr, $name:expr, $group:expr, $status:expr, $rules:expr) => {
        StrategyDef { id: $id, name: $name, group: $group, session: 0, dir: "Long/Short", status: $status, needs_volume: false,
            needs_vix: false, needs_series: &[], book: BOOK, rules: $rules, notes: SRC, claim: None }
    };
}

pub fn catalogue() -> Vec<StrategyDef> {
    vec![
        def!("jr_tbtm_shrl", "Sagging Highs / Rising Lows day trade (5-minute): three lower highs -> sell the break of that bar's low; violation exit", "Trading by the Minute · counting methods", Status::Live,
            &["E|\"Sagging highs require 3 consecutive bars of Lower Highs. Three consecutive bars means exactly that, three consecutive bars; no intervening bars are allowed ... Three successive lower highs yield an entry signal at the point where the low of the bar that made the third lower high is taken out ... Sell a breakout of the low of the bar that made the third successive lower high\" (PDF 353; chapter PDF 171-174)",
              "E|\"Rising Lows require 3 consecutive bars of Higher Lows ... Buy a breakout of the high of the bar that made the third successive higher low\" (PDF 353)",
              "A|Read: three lower highs = H[k-3] > H[k-2] > H[k-1] > H[k] inside the session; the stop order (one tick beyond bar k) works on the next bar only, the book's 'no shifting of the count' (PDF 353); a later bar that again completes three lower highs places a new order [Unstated choices, honest count 6 (R4 #400/#408)] (1) three lower highs are strict (H[k-3] > H[k-2] > H[k-1] > H[k]) inside the session; (2) the stop order works on the next bar only; (3) 5-minute session-aligned bars are built from the 1-minute file; (4) one tick is the instrument's tick (US 0.01, NSE 0.05); (5) the violation method (two reversal bars, or a lower low in an up move) takes the whole position out; (6) square-off at the close of the session's last bar .",
              VIOLATION, DAYTRADE, READ]),
        def!("jr_tbtm_3day", "Three-day extreme breakout day trade (intermediate entry signal): buy the break of the last three days' highest high; violation exit", "Trading by the Minute · intermediate entry signals", Status::Live,
            &["E|\"A breakout of the highest high of the last three bars taken as a group. A breakout of the lowest low of the last three bars taken as a group. A breakout of any individual low of the last three bars. This includes a breakout of the previous bar's low ... The breakout must be by virtue of prices trading through the entry points. A gap opening past the entry point nullifies the trade initially\" (PDF 54; daily bars: \"They work best taken from daily or greater charts\")",
              "E|p.level 0 (default) = the group extreme, \"The stronger trade may come as a result of a breakout of the highest high or lowest low of the last three bars\" (PDF 54); p.level 1 = yesterday's high / low, \"I may enter based upon a non-gap breakout of yesterday's high or low\" (PDF 112) [labelled option]",
              "A|Read: buy stop one tick above the level, sell stop one tick below, both working from the session's first minute; an opening minute at or beyond a level nullifies that side for the day; each side fills at most once a day; the violation stop has no reference bar on the session's first 5-minute bar, so it starts on the second [Unstated choices, honest count 7 (R4 #400/#408)] (1) 5-minute session-aligned bars are built from the 1-minute file; (2) an opening minute at or beyond a level nullifies that side for the day; (3) each side fills at most once a day; (4) the violation stop has no reference bar on the first 5-minute bar, so it starts on the second; (5) one tick is the instrument's tick (US 0.01, NSE 0.05); (6) square-off at the close of the session's last bar; (7) p.level 0 (the group extreme) is the default, yesterday's high / low being the labelled option .",
              VIOLATION, DAYTRADE, READ]),
        def!("jr_tbtm_segment_count", "Segment Counting day trade (5-minute): three higher lows joined by segments -> buy the high of the third; violation exit", "Trading by the Minute · counting methods", Status::Live,
            &["E|\"the Segment Counting Method needs only 3 Higher Lows. You attempt to buy the breakout of the high of the bar representing the #3 segment ... there may be several intervening bars between the connected lows ... 3 segments AND a breakout by the very next bar or you must rephrase the count by shifting 1 segment to the right\"; mirrored with lower highs (PDF 354-355)",
              "E|\"The segment line is drawn from bar to bar until we get a bar that makes a lower low than the previous bar. At that point, the segment line is moved\" to that bar; \"If a bar ever goes lower than the original low, we can no longer count segments in the same direction\" (PDF 174-182)",
              "E|p.count 1 = the True Correction Method, \"The only difference is when you begin to apply\" the count: the first segment needs a higher low AND a higher high on the same bar (PDF 354-355) [option, off]",
              "A|Read: the count starts at the session's first bar and again on the bar after an exit; a low below the first low starts it again from that bar [3 unstated choices] (1) where the count starts; (2) 5-minute session bars; (3) the violation method and the square-off are the exit, as on the other day trades of this book",
              VIOLATION, DAYTRADE, READ]),
        def!("jr_tbtm_snem", "Successive New Extremes (simple count)", "Trading by the Minute · counting methods",
            Status::NotTestable("Duplicate of jr_sne_l / jr_sne_s (Electronic Trading TNT I ch.27): the same count; this book's verbal rule without a correction bar (PDF 352) is already that card's labelled option p.correction 0."), &[]),
        def!("jr_tbtm_major", "Major entry signals: trading range, 1-2-3, ledge and Ross hook breakouts", "Trading by the Minute · major entry signals",
            Status::NotTestable("Duplicate of the Law of Charts formations already in the vault (jr_123_std_l/s, jr_hook_std_l/s, jr_ledge_tbtb; jr_range_l/s and jr_ledge_l/s held there): this book uses them as daily signal levels for intraday entries and adds context judgement ('major or intermediate turning points', PDF 36-41)."), &[]),
        def!("jr_tbtm_minor", "Minor entry signal and the trading filter: breakouts of intraday congestion", "Trading by the Minute · minor signals, filter",
            Status::NotTestable("Held: the congestion boundaries and the choice of first or second break are judged ('eye of the beholder'; PDF 59-61, 92-102, 147-156)."), &[]),
        def!("jr_tbtm_segments", "True Trend Method (daily bean oil): trend line through correction highs, sell each break of the prior low, dollar stops", "Trading by the Minute · trend methods", Status::Live,
            &["F|\"connect the highest high of the latest leg to the first correction high\", later correction highs only if the line stays as steep or steepens; a high through the line ends the series (1991 PDF 158-162)",
              "E|\"try to sell a single contract upon a breakout of the low of each day in which the market moved upward towards the trend line ... not to trade if prices gapped below my sell point\"; a resting sell stop one tick below every Ross hook; each fill is one more contract. Uptrends mirrored.",
              "X|Stop 10 ticks from the entry; never beyond the previous day's high (+1 tick); breakeven at the close once a contract shows $50; half of the open profit protected once it shows $100. Each contract has its own stop.",
              "A|Daily soybean oil (&ZL), dollars by the contract's point value. A correction day = one that fails to make a new low (the book's Ross hook definition). In the fill bar the stop counts if it is touched after an open on the good side of it, or if the close is beyond it. [Unstated choices, count 2 (R4 #1105c)] (1) the latest leg's highest high = the highest of the last 20 bars; (2) 'be on guard and tighten stops' on a day closing against the trade adds nothing to the printed stops. Segment Counting and True Correction, on the same pages, are coded on jr_tbtm_segment_count."]),
        def!("jr_tbtm_mm1991", "The 1991 day-trade plan: 10-tick stop, $70-$100 per contract out, breakeven, 50% protection", "Trading by the Minute (1991) · stops, trading plan",
            Status::NotTestable("Held: the exits are dollars per futures contract and contract sets ('take profits at or about $100', a mental stop 10 ticks away, 1991 PDF 25-26, 31). On the S&P contract of the book ($500 a point) that is a 0.14-0.20 point target and a 0.50 point stop; from 2018 on, 57-98% of the vault's SPX minutes span 0.70 points (K80w), so most trades would depend on the order inside one minute (decision #175)."), &[]),
        // R4 #1329: two TNT I rules on the same violation-method machine, filed under that book
        StrategyDef { book: TNT1, notes: TNT1_SRC, ..def!("jr_tnt_revscalp", "Reversal bar scalp (5-minute): three bars that did not reverse, then a reversal bar -> trade the break of its extreme", "Electronic Trading TNT I · reversal bars", Status::Live,
            &["E|\"If a market that has been making a series of price bars with closes higher than the opens suddenly makes a higher open and a lower close, short a breakout of the low of the reversal bar for a short term scalp. You can also do the opposite.\" (p.149)",
              "E|\"Gaps nullify our entry into the market\" (p.60): no trade when the bar opens at or past the order",
              "F|\"As soon as you see three bars in a row that have not reversed, start trying to take a breakout of the extreme\" (p.150): the three bars before the reversal bar, inside the session",
              "A|[4 unstated choices] (1) 5-minute bars (the book day-trades five or ten minute charts, p.151); (2) higher (lower) open = above (below) the previous bar's open; (3) the order works on the next bar only; (4) the scalp is closed by the book's violation method, whose first stop is the reversal bar's other extreme",
              TNT_VIOLATION, "X|Day trade: square-off at the close of the session's last bar."]) },
        StrategyDef { book: TNT1, notes: TNT1_SRC, ..def!("jr_tnt_trap", "Trapping an established trend: touch of the 4-day average of lows (highs), close back on the trend side, break of that bar", "Electronic Trading TNT I · trapping", Status::Live,
            &["F|Established trend: \"A breakout of the first Ross hook following a 1-2-3 high or low\" (p.135), the 1-2-3 and hook as jr_hook_std, except that the hook stays valid until it is broken or a newer 1-2-3 breaks out (the page sets no time limit). Scope: only this route; the trading-range and ledge route is judged from the chart and not coded",
              "F|\"Each day of an uptrend, take a 4 day simple moving average of the low (last 4 lows / 4), or in a downtrend, a 4 day simple moving average of the high\" (p.137)",
              "E|A daily bar that touches the average and closes on the trend side: buy a breakout of its high, one tick above (sell below its low) (p.138-139)",
              "E|\"We will not enter a trade if prices gap over our entry price\" (p.64): no trade when the day opens at or past the order",
              "F|\"If prices retrace and close beyond the trend line, scratch the trade from your mind\" (p.138): no further order until a new hook breakout",
              "A|[3 unstated choices] (1) the trend also ends when the opposite hook breaks out; (2) \"a tight stop\" (p.138) and the exit = the book's violation method; (3) the order works on the next day only",
              TNT_VIOLATION]) },
    ]
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let bar = || pd("bar", "Bar length in minutes (5, the book's day-trading chart)", 5., 1., 60., 1.);
    let doji = || pd("exit", "Exit: 0 = violation method; 1 = stop just beyond the last doji's far end, instead (PDF 164-165, 244, 264)", 0., 0., 1., 1.);
    Some(match id {
        "jr_tbtm_shrl" => vec![bar(), doji()],
        "jr_tbtm_segment_count" => vec![bar(), pd("count", "0 = Segment Counting (PDF 354-355); 1 = True Correction: segment 1 needs a higher low and a higher high", 0., 0., 1., 1.), doji()],
        "jr_tbtm_3day" => vec![bar(),
            pd("level", "Entry level: 0 = last three days' highest high / lowest low as a group (PDF 54); 1 = yesterday's high / low (PDF 112)", 0., 0., 1., 1.),
            doji(), pd("hold", "0 = out at the close; 1 = carry a profitable trade overnight, out when a correction lasts more than three daily bars (PDF 188-190)", 0., 0., 1., 1.)],
        "jr_tnt_revscalp" => vec![pd("bar", "Bar length in minutes (5; the book also names 10)", 5., 1., 60., 1.)],
        "jr_tnt_trap" => vec![],
        "jr_tbtm_segments" => vec![pd("leg", "Bars that hold the latest leg's extreme", 20., 5., 100., 1.)],
        _ => return None,
    })
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let d = catalogue().into_iter().find(|d| d.id == id)?;
    Some((d.id, d.name, if d.book == TNT1 { "Electronic Trading TNT I (Ross)" } else { "Trading by the Minute (Ross)" }))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if params(id).is_none() || to >= x.c.len() || from > to { return None; }
    if id == "jr_tbtm_segments" {
        // no point value (not a US$ future) = no trades
        let Some(usd50) = crate::futures::usd_points(x, to, 50.) else { return Some(vec![]) };
        let leg = super::jb624::getp(id, p, "leg").round().max(2.) as usize;
        let tick = x.market_tick();
        let mut ps = ttm(&x.o, &x.h, &x.l, &x.c, tick, usd50, leg, from, to, -1.);
        let neg = |v: &[f64]| v.iter().map(|z| -z).collect::<Vec<_>>();
        ps.extend(ttm(&neg(&x.o), &neg(&x.l), &neg(&x.h), &neg(&x.c), tick, usd50, leg, from, to, 1.).into_iter().map(|mut q| { q.px = -q.px; q.xpx = -q.xpx; q }));
        return Some(super::atm03::fold(ps));
    }
    if x.minutes.is_none() { return Some(vec![]); } // no minute bars: no trades (as every other minute module), not "no runner"
    if id == "jr_tnt_trap" { return Some(trap(x, from, to)); }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let n = g("bar").round().clamp(1., 60.) as u16;
    let rule = match id {
        "jr_tbtm_3day" => Rule::ThreeDay { yday: g("level") >= 0.5, hold: g("hold") >= 0.5 },
        "jr_tbtm_segment_count" => Rule::Segments { tcm: g("count") >= 0.5 },
        "jr_tnt_revscalp" => Rule::Scalp,
        _ => Rule::Sagging,
    };
    Some(day_trades(x, from, to, n, rule, !matches!(rule, Rule::Scalp) && g("exit") >= 0.5))
}

#[derive(Clone, Copy, Debug)]
struct Pos { d: f64, ei: usize, ep: f64, stop: f64, rev: u8, amb: bool }
#[derive(Clone, Default)]
struct W { lv: [f64; 2], stops: [f64; 2], pos: Option<Pos>, done: Vec<(Pos, f64)>, oco: bool }

/// A level reached on segment g moving `up` (already beyond at the start counts): fill at the level, or at the end of a gap.
fn reach(g: &Seg, lv: f64, up: bool) -> Option<f64> {
    if !lv.is_finite() { return None; }
    if if up { g.a >= lv } else { g.a <= lv } { return Some(if g.gap { g.b } else { g.a }); }
    (if up { g.b >= lv } else { g.b <= lv }).then(|| if g.gap { g.b } else { lv })
}

fn walk(s: &mut W, segs: &[Seg], i: usize) -> Vec<Ev> {
    let mut ev = vec![];
    for g in segs {
        let mut g = *g;
        loop {
            if let Some(q) = s.pos {
                let Some(px) = reach(&g, q.stop, q.d < 0.0) else { break };
                s.done.push((q, px));
                s.pos = None;
                ev.push(Ev { k: 1, px, up: q.d < 0.0 });
                g = Seg { a: px, b: g.b, gap: false };
                continue;
            }
            let hit = (0..2).find_map(|k| reach(&g, s.lv[k], k == 0).map(|px| (k, px)));
            let Some((k, px)) = hit else { break };
            let d = if k == 0 { 1.0 } else { -1.0 };
            s.pos = Some(Pos { d, ei: i, ep: px, stop: s.stops[k], rev: 0, amb: false });
            if s.oco { s.lv = [f64::NAN; 2]; } else { s.lv[k] = f64::NAN; }
            ev.push(Ev { k: 0, px, up: d > 0.0 });
            g = Seg { a: px, b: g.b, gap: false };
        }
    }
    ev
}

/// A level one tick past a price, as the decimal it stands for (112.32 - 0.01 is stored below 112.31 and misses an exact touch).
fn snap(v: f64) -> f64 { (v * 1e6).round() / 1e6 }

#[derive(Clone, Copy)]
enum Rule { Sagging, ThreeDay { yday: bool, hold: bool }, Segments { tcm: bool }, Scalp }

/// One side of the segment count, written for rising lows (the short side passes negated highs and lows).
#[derive(Clone)]
struct Count { origin: f64, pts: Vec<f64>, armed: bool }
impl Default for Count { fn default() -> Self { Count { origin: f64::INFINITY, pts: vec![], armed: false } } }
impl Count {
    /// One closed bar. `first` = the bar may start segment 1 (True Correction). True when it completes segment 3.
    fn step(&mut self, lo: f64, first: bool) -> bool {
        if std::mem::take(&mut self.armed) && !self.pts.is_empty() { self.origin = self.pts.remove(0); } // not taken: one segment right
        if lo < self.origin { self.origin = lo; self.pts.clear(); return false; }
        while self.pts.last().is_some_and(|&p| p > lo) { self.pts.pop(); } // the segment line moves down to the lower low
        if lo > self.pts.last().copied().unwrap_or(self.origin) && (first || !self.pts.is_empty()) {
            self.pts.push(lo);
            self.armed = self.pts.len() == 3;
        }
        self.armed
    }
}

/// The day trades, one session at a time (the three-day breakout may carry a winner overnight).
fn day_trades(x: &Ctx, from: usize, to: usize, n: u16, rule: Rule, doji: bool) -> Vec<Trade> {
    let tick = x.market_tick();
    let mut out = vec![];
    let push = |out: &mut Vec<Trade>, q: Pos, xi: usize, px: f64, why: &str, amb: bool| {
        let mut z = day_trade(q.d, q.ei, q.ep, xi, px, why, "stop", false);
        if amb || q.amb { z.reason.push_str(super::as51ts::AMB); }
        out.push(z);
    };
    let mut busy = 0; // last day of a position carried overnight
    for i in from.max(3)..=to {
        if i <= busy { continue; }
        let Some((_, _, m, v)) = crate::intraday_ep::day_bars(x, i, n) else { continue };
        let oco = !matches!(rule, Rule::ThreeDay { .. });
        let mut s = W { lv: [f64::NAN; 2], stops: [f64::NAN; 2], oco, ..W::default() };
        if let Rule::ThreeDay { yday, .. } = rule {
            let (hh, ll) = if yday { (x.h[i - 1], x.l[i - 1]) } else { (x.h[i - 3].max(x.h[i - 2]).max(x.h[i - 1]), x.l[i - 3].min(x.l[i - 2]).min(x.l[i - 1])) };
            let op = m[0].o;
            let (up, dn) = (snap(hh + tick), snap(ll - tick));
            s.lv = [if op >= up { f64::NAN } else { up }, if op <= dn { f64::NAN } else { dn }];
        }
        let mut prev = m[0].o;
        let mut counts = [Count::default(), Count::default()];
        let mut doji_stop = [f64::NAN; 2];
        for (k, b) in v.iter().enumerate() {
            s.stops = if k == 0 { [f64::NAN; 2] } else { [v[k - 1].l - tick, v[k - 1].h + tick] };
            if doji { if doji_stop[0].is_finite() { s.stops[0] = doji_stop[0]; } if doji_stop[1].is_finite() { s.stops[1] = doji_stop[1]; } }
            s.stops = s.stops.map(snap);
            // exit = doji keeps the entry stop until a doji closes; the violation method trails the previous bar
            if let Some(q) = s.pos.as_mut() {
                let side = if q.d > 0.0 { 0 } else { 1 };
                if !doji { q.stop = s.stops[side]; } else if doji_stop[side].is_finite() { q.stop = doji_stop[side]; }
            }
            let flat = s.pos.is_none();
            // TNT I p.60/p.64: no entry when the bar opens at or past the order
            if matches!(rule, Rule::Scalp) { if b.o >= s.lv[0] { s.lv[0] = f64::NAN; } if b.o <= s.lv[1] { s.lv[1] = f64::NAN; } }
            let (amb, w) = ep6::walk_minutes(&m[b.a..b.b], prev, std::mem::take(&mut s), &|st: &mut W, g: &[Seg]| walk(st, g, i));
            s = w;
            let traded = !flat || !s.done.is_empty() || s.pos.is_some();
            for (q, px) in std::mem::take(&mut s.done) { push(&mut out, q, i, px, if doji { "stop" } else if q.d > 0.0 { "lower low" } else { "higher high" }, amb); }
            if amb { if let Some(q) = s.pos.as_mut() { q.amb = true; } }
            prev = b.c;
            let last = k + 1 == v.len();
            if (b.c - b.o).abs() <= tick + 1e-9 && s.pos.is_some() { doji_stop = [b.l - tick, b.h + tick]; }
            if let Some(mut q) = s.pos {
                if (q.d > 0.0 && b.c < b.o) || (q.d < 0.0 && b.c > b.o) { q.rev += 1; }
                s.pos = Some(q);
                let carry = last && matches!(rule, Rule::ThreeDay { hold: true, .. }) && q.d * (b.c - q.ep) > 0.0;
                if carry {
                    let (z, end) = carried(x, q, i, to, tick);
                    out.push(z);
                    busy = end;
                    s.pos = None;
                } else {
                    let why = if !doji && q.rev >= 2 { Some("second reversal bar") } else if last { Some("square-off") } else { None };
                    if let Some(why) = why { push(&mut out, q, i, b.c, why, false); s.pos = None; }
                }
            } else {
                doji_stop = [f64::NAN; 2];
            }
            match rule {
                Rule::ThreeDay { .. } => {}
                Rule::Sagging | Rule::Scalp => {
                    s.lv = [f64::NAN; 2];
                    if s.pos.is_none() && !last && k >= 3 {
                        let (h, l) = (|j: usize| v[j].h, |j: usize| v[j].l);
                        if matches!(rule, Rule::Scalp) {
                            let run = |up: bool| v[k - 3..k].iter().all(|z| if up { z.c > z.o } else { z.c < z.o });
                            if run(false) && b.c > b.o && b.o < v[k - 1].o { s.lv[0] = snap(h(k) + tick); }
                            if run(true) && b.c < b.o && b.o > v[k - 1].o { s.lv[1] = snap(l(k) - tick); }
                            continue;
                        }
                        if l(k - 3) < l(k - 2) && l(k - 2) < l(k - 1) && l(k - 1) < l(k) { s.lv[0] = snap(h(k) + tick); }
                        if h(k - 3) > h(k - 2) && h(k - 2) > h(k - 1) && h(k - 1) > h(k) { s.lv[1] = snap(l(k) - tick); }
                    }
                }
                Rule::Segments { tcm } => {
                    s.lv = [f64::NAN; 2];
                    if traded || s.pos.is_some() {
                        counts = Default::default(); // "once you have a breakout you trade the trend and stop counting"
                    } else {
                        let p = if k == 0 { b } else { &v[k - 1] };
                        let up = counts[0].step(b.l, !tcm || (b.l > p.l && b.h > p.h));
                        let dn = counts[1].step(-b.h, !tcm || (b.h < p.h && b.l < p.l));
                        if !last { if up { s.lv[0] = snap(b.h + tick); } if dn { s.lv[1] = snap(b.l - tick); } }
                    }
                }
            }
        }
    }
    out
}

/// Per bar: a Ross hook of an up (first) / down 1-2-3 was broken on it, i.e. a trend was established (TNT I p.135).
fn hook_breaks(x: &Ctx, to: usize, tick: f64) -> [Vec<bool>; 2] {
    let eps = tick - 1e-9; // an exact one-tick touch breaks, and clears the hook
    [1.0, -1.0].map(|d| {
        let hk = super::joe_ross_rules::formations_life(x, to, d, &|_| eps, usize::MAX).1;
        (0..=to).map(|k| hk[k].is_some_and(|a| (if d > 0.0 { x.h[k] } else { -x.l[k] }) >= a.level + eps)).collect()
    })
}

/// TNT I trapping on daily bars; the entry and the violation stop are resolved on the day's 1-minute bars.
fn trap(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let tick = x.market_tick();
    let [up, dn] = hook_breaks(x, to, tick);
    let mut out = vec![];
    let push = |out: &mut Vec<Trade>, q: Pos, xi: usize, px: f64, why: &str, amb: bool, open: bool| {
        let mut z = day_trade(q.d, q.ei, q.ep, xi, px, why, "stop", open);
        if amb || q.amb { z.reason.push_str(super::as51ts::AMB); }
        out.push(z);
    };
    let mut s = W { lv: [f64::NAN; 2], stops: [f64::NAN; 2], oco: true, ..W::default() };
    let mut trend = 0.0;
    for k in 3..=to {
        if let Some(q) = s.pos.as_mut() { q.stop = snap(if q.d > 0.0 { x.l[k - 1] - tick } else { x.h[k - 1] + tick }); }
        // TNT I p.60/p.64: no entry when the day opens at or past the order
        if x.o[k] >= s.lv[0] { s.lv[0] = f64::NAN; }
        if x.o[k] <= s.lv[1] { s.lv[1] = f64::NAN; }
        let minutes = if k < from || (s.pos.is_none() && s.lv.iter().all(|v| v.is_nan())) { None } else { crate::intraday_ep::day_bars(x, k, 5) };
        // without minute bars no order is filled; an open position's stop is read from the daily bar
        let (bar, amb) = match &minutes {
            Some((_, _, m, _)) => { let (a, w) = ep6::walk_minutes(m, x.o[k], std::mem::take(&mut s), &|st: &mut W, g: &[Seg]| walk(st, g, k)); s = w; (true, a) }
            None => {
                s.lv = [f64::NAN; 2];
                if let Some(q) = s.pos.filter(|q| if q.d > 0.0 { x.l[k] <= q.stop } else { x.h[k] >= q.stop }) {
                    s.done.push((q, if q.d > 0.0 { q.stop.min(x.o[k]) } else { q.stop.max(x.o[k]) }));
                    s.pos = None;
                }
                (false, false)
            }
        };
        for (q, px) in std::mem::take(&mut s.done) { push(&mut out, q, k, px, if q.d > 0.0 { "lower low" } else { "higher high" }, amb, false); }
        if let Some(mut q) = s.pos {
            if bar && amb { q.amb = true; }
            if (q.d > 0.0 && x.c[k] < x.o[k]) || (q.d < 0.0 && x.c[k] > x.o[k]) { q.rev += 1; }
            s.pos = Some(q);
            if q.rev >= 2 { push(&mut out, q, k, x.c[k], "second reversal bar", false, false); s.pos = None; }
        }
        // at the close: the trend state and tomorrow's order
        s.lv = [f64::NAN; 2];
        if up[k] != dn[k] { trend = if up[k] { 1.0 } else { -1.0 }; }
        if trend == 0.0 { continue; }
        let long = trend > 0.0;
        let avg = (k - 3..=k).map(|j| if long { x.l[j] } else { x.h[j] }).sum::<f64>() / 4.;
        if (x.c[k] - avg) * trend < 0.0 { trend = 0.0; continue; }
        let touched = if long { x.l[k] <= avg } else { x.h[k] >= avg };
        if touched && s.pos.is_none() {
            let n = if long { 0 } else { 1 };
            s.lv[n] = snap(if long { x.h[k] + tick } else { x.l[k] - tick });
            s.stops[n] = snap(if long { x.l[k] - tick } else { x.h[k] + tick });
        }
    }
    if let Some(q) = s.pos { push(&mut out, q, to, x.c[to], "open", false, true); }
    out.retain(|z| z.legs[0].i >= from);
    out
}

/// True Trend Method, written for the downtrend (short) side; the long side passes negated prices (highs and lows swapped).
#[allow(clippy::too_many_arguments)]
fn ttm(o: &[f64], h: &[f64], l: &[f64], c: &[f64], tick: f64, usd50: f64, leg: usize, from: usize, to: usize, dir: f64) -> Vec<super::atm03::Pos> {
    let pos = |i: usize, px: f64, xi: usize, xpx: f64, why: &str, open: bool| super::atm03::Pos { dir, i, px, w: 1.0, xi, xpx, why: why.into(), open };
    let mut out = vec![];
    let mut units: Vec<(usize, f64, f64)> = vec![]; // (entry bar, fill, buy stop)
    let mut line: Option<(usize, f64, f64)> = None; // (bar, high, slope <= 0) of the line's last point
    let mut anchor: Option<(usize, f64)> = None; // the previous correction high (or the leg's high)
    let mut corr: Option<(usize, f64)> = None; // highest high of the running correction
    let mut hook: Option<f64> = None;
    for k in 1..=to {
        // orders left at the previous close
        let day = k >= 2 && l[k - 1] >= l[k - 2]; // yesterday moved up toward the line
        let sells = [line.filter(|_| day).map(|_| l[k - 1] - tick), hook.map(|v| v - tick)];
        units.retain(|&(i, px, stop)| {
            let hit = h[k] >= stop;
            if hit { out.push(pos(i, px, k, stop.max(o[k]), "stop", false)); }
            !hit
        });
        for (n, lv) in sells.into_iter().enumerate() {
            let Some(lv) = lv else { continue };
            if k < from || l[k] > lv || o[k] < lv { if n == 1 && l[k] <= lv { hook = None; } continue; }
            if n == 1 { hook = None; }
            let stop = lv + 10. * tick;
            // fill bar: an open beyond the stop may have come before the fill, so then only the close counts
            if if o[k] >= stop { c[k] >= stop } else { h[k] >= stop } { out.push(pos(k, lv, k, stop, "10-tick stop", false)); }
            else { units.push((k, lv, stop)); }
        }
        // at the close: stops for tomorrow (only ever tighter)
        for u in units.iter_mut() {
            let gain = u.1 - c[k];
            u.2 = u.2.min(h[k] + tick);
            if gain >= 2. * usd50 { u.2 = u.2.min(u.1 - gain / 2.); } else if gain >= usd50 { u.2 = u.2.min(u.1); }
        }
        // the line, on completed bars
        if let Some((i, v, s)) = line {
            if h[k] > v + s * (k - i) as f64 { line = None; anchor = None; corr = None; continue; }
        }
        if l[k] >= l[k - 1] {
            if corr.is_none() {
                hook = Some(l[k - 1]).filter(|_| line.is_some() || anchor.is_none());
                if anchor.is_none() {
                    let a = (k.saturating_sub(leg - 1)..=k).max_by(|&a, &b| h[a].total_cmp(&h[b])).unwrap();
                    anchor = Some((a, h[a]));
                }
            }
            if corr.map_or(true, |z| h[k] > z.1) { corr = Some((k, h[k])); }
            let ((ai, av), (ci, cv)) = (anchor.unwrap(), corr.unwrap());
            if ci > ai && cv < av {
                let s = (cv - av) / (ci - ai) as f64;
                if line.map_or(true, |z| s <= z.2) { line = Some((ci, cv, s)); }
            }
        } else if let Some(z) = corr.take() {
            anchor = if line.is_some() { Some(z) } else { None };
        }
    }
    out.extend(units.into_iter().map(|(i, px, _)| pos(i, px, to, c[to], "open", true)));
    out
}

/// PDF 188-190: a winner at the close is carried. Stop one tick beyond the point where the last correction ended (first the
/// entry day's extreme); out at the close when a correction (daily lower lows) lasts more than three bars. Returns the exit day.
fn carried(x: &Ctx, q: Pos, i: usize, to: usize, tick: f64) -> (Trade, usize) {
    let d = q.d;
    let adverse = |j: usize| if d > 0.0 { x.l[j] } else { -x.h[j] };
    let mut stop = adverse(i) - tick; // in adverse space: price * d
    let (mut len, mut low) = (0, f64::INFINITY);
    let done = |j: usize, px: f64, why: &str, open: bool| {
        let mut z = day_trade(d, q.ei, q.ep, j, px, why, "stop", false);
        z.open = open;
        if q.amb { z.reason.push_str(super::as51ts::AMB); }
        (z, j)
    };
    for j in i + 1..=to {
        if d * x.o[j] <= stop { return done(j, x.o[j], "overnight stop (gap, open)", false); }
        if adverse(j) <= stop { return done(j, d * stop, "overnight stop", false); }
        if adverse(j) < adverse(j - 1) {
            len += 1;
            low = low.min(adverse(j));
            if len > 3 { return done(j, x.c[j], "correction longer than three bars", false); }
        } else if len > 0 {
            stop = stop.max(low - tick);
            (len, low) = (0, f64::INFINITY);
        }
    }
    done(to, x.c[to], "open", true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;

    /// One SPY day of 5-minute bars, each bar given as one minute (09:30 + 5k). Four bars of rising lows, then the break of bar
    /// 3's high fills the long; bar 5 closes lower than it opens (reversal 1), bar 6 again (reversal 2): out at bar 6's close.
    #[test]
    fn rising_lows_entry_and_second_reversal_bar_exit() {
        let bars = [(100.0, 101.0, 99.0, 100.5), (100.5, 101.2, 99.5, 101.0), (101.0, 101.5, 100.0, 101.4), (101.4, 101.8, 100.5, 101.6),
            (101.6, 102.5, 101.5, 102.0), (102.0, 102.6, 101.7, 101.9), (101.9, 102.4, 101.8, 101.85), (101.85, 102.0, 101.6, 101.9)];
        let (x, _rows) = ctx(&bars);
        let t = day_trades(&x, 0, 3, 5, Rule::Sagging, false);
        assert_eq!(t.len(), 1, "{t:?}");
        is(&t[0], 1.0, 101.81, 101.85, "second reversal bar");
    }

    /// The violation stop: long entered on bar 4 (break of 101.80); bar 5 trades below bar 4's low - 1 tick (101.49): out there.
    #[test]
    fn rising_lows_lower_low_violation() {
        let bars = [(100.0, 101.0, 99.0, 100.5), (100.5, 101.2, 99.5, 101.0), (101.0, 101.5, 100.0, 101.4), (101.4, 101.8, 100.5, 101.6),
            (101.6, 102.5, 101.5, 102.4), (102.4, 102.6, 101.2, 101.3)];
        let (x, _rows) = ctx(&bars);
        let t = day_trades(&x, 0, 3, 5, Rule::Sagging, false);
        is(&t[0], 1.0, 101.81, 101.49, "lower low");
    }

    /// Three-day breakout: the last three days' highest high is 105; the day opens at 104 and trades to 106: long at 105.01,
    /// out at the session's last bar (square-off). An opening at 105.5 nullifies the long.
    #[test]
    fn three_day_breakout_fill_and_gap_nullifies() {
        let bars = [(104.0, 104.5, 103.9, 104.4), (104.4, 105.5, 104.3, 105.4), (105.4, 106.0, 105.3, 105.9)];
        let (x, _rows) = ctx(&bars);
        let t = day_trades(&x, 3, 3, 5, Rule::ThreeDay { yday: false, hold: false }, false);
        is(&t[0], 1.0, 105.01, 105.9, "square-off");
        let bars = [(105.5, 106.0, 105.4, 105.9), (105.9, 106.5, 105.8, 106.4)];
        let (x, _rows) = ctx(&bars);
        assert!(day_trades(&x, 3, 3, 5, Rule::ThreeDay { yday: false, hold: false }, false).is_empty());
    }

    /// K80_OUT=<csv> VAULT_US=.. VAULT_IDX=.. VAULT_M1_DIR=.. cargo test --release k80_dump -- --ignored; then
    /// authors/titles-1030/K80w/cmp_dump.py. Every trade of both rules (defaults and the labelled option) on the minute tickers.
    #[test]
    #[ignore]
    fn k80_dump() {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K80_OUT").unwrap()).unwrap());
        for (file, t) in [("VAULT_US", "SPY"), ("VAULT_US", "SPX"), ("VAULT_IDX", "NIFTY 50"), ("VAULT_IDX", "NIFTYBANK")] {
            let rows = crate::load_csv(&std::env::var(file).unwrap()).unwrap().remove(t).unwrap();
            let mut x = Ctx::new(&rows, &rows, &[]);
            x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(&std::env::var("VAULT_M1_DIR").unwrap(), t).unwrap())));
            let from = rows.partition_point(|r| r.date.as_str() < x.minutes.unwrap().first());
            for (id, kv) in [("jr_tbtm_shrl", ""), ("jr_tbtm_3day", ""), ("jr_tbtm_3day", "level=1"), ("jr_tbtm_segment_count", ""), ("jr_tbtm_segment_count", "count=1")] {
                let mut p = Params::new();
                if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
                for z in run(id, &x, from, rows.len() - 1, &p).unwrap() {
                    writeln!(f, "{id}{}{kv},{t},{},{},{},{},{},\"{}\",{}", if kv.is_empty() { "" } else { "|" }, z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap();
                }
            }
        }
    }

    /// Three higher lows with a bar between them, not successive; a lower low moves the segment line down to it.
    #[test]
    fn segment_count_takes_non_successive_lows() {
        let mut c = Count::default();
        let got: Vec<bool> = [10.0, 11.0, 12.0, 11.5, 13.0].iter().map(|&l| c.step(l, true)).collect();
        assert_eq!(got, [false, false, false, false, true]); // points 11, 11.5, 13
        assert_eq!(c.pts, [11.0, 11.5, 13.0]);
        assert!(c.step(14.0, true), "not taken: one segment right, the next higher low is the new third");
        assert!(!c.step(9.0, true) && c.pts.is_empty(), "below the first low: start again");
    }

    /// Fall, one correction day (a line forms from the leg's high), then the break of its low: one short at 95.99, out at
    /// the stop above yesterday's high.
    #[test]
    fn true_trend_sells_the_break_of_the_correction_day() {
        let o = [100.0, 99.0, 97.0, 96.5, 96.2, 95.0];
        let h = [101.0, 99.5, 97.5, 97.0, 96.05, 97.5];
        let l = [99.0, 97.0, 96.0, 96.0, 95.0, 94.8];
        let c = [99.5, 97.5, 96.2, 96.8, 95.2, 97.0];
        let t = ttm(&o, &h, &l, &c, 0.01, 50.0, 20, 0, 5, -1.0);
        assert!(t.iter().any(|q| (q.px - 95.99).abs() < 1e-9 && q.i == 4), "{:?}", t.iter().map(|q| (q.i, q.px, q.xi, q.xpx)).collect::<Vec<_>>());
    }

    /// Three higher lows, all closing up, then a bar with a higher open than the last and a lower close: short below its low.
    #[test]
    fn reversal_bar_scalp_sells_the_break() {
        let bars = [(100.0, 101.0, 99.9, 100.8), (100.8, 102.0, 100.7, 101.8), (101.8, 103.0, 101.7, 102.8), (102.9, 103.2, 102.0, 102.2), (102.2, 102.3, 101.0, 101.2)];
        let (x, _rows) = ctx(&bars);
        let t = day_trades(&x, 0, 3, 5, Rule::Scalp, false);
        assert_eq!(t.len(), 1, "{t:?}");
        is(&t[0], -1.0, 101.99, 101.2, "square-off");
        assert_eq!(t[0].signal_i, t[0].exit_i);
        assert!(112.31 > 112.32 - 0.01 && snap(112.32 - 0.01) == 112.31); // an exact touch of a one-tick level counts
        let mut gap = bars;
        gap[4] = (101.9, 102.0, 101.0, 101.2);
        let (x, _rows) = ctx(&gap);
        assert!(day_trades(&x, 0, 3, 5, Rule::Scalp, false).is_empty());
    }

    /// Random days, one minute per day equal to the daily bar: every trade starts on the day after a bar that touched the
    /// 4-day average and closed on the trend side, at or beyond one tick past that bar.
    #[test]
    fn trapping_enters_only_after_a_touch_bar() {
        let mut seed = 7u64;
        let mut rnd = move || { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (seed >> 33) as f64 / (1u64 << 31) as f64 };
        let (mut px, mut rows, mut body, mut idx) = (100.0f64, vec![], String::from("Date,Time,Open,High,Low,Close\n"), String::from("Date,offset,bytes\n"));
        let r2 = |v: f64| (v * 100.).round() / 100.;
        for k in 0..6000 {
            let o = r2(px + rnd() - 0.5);
            let c = r2(o + 3. * (rnd() - 0.48));
            let (h, l) = (r2(o.max(c) + rnd()), r2(o.min(c) - rnd()));
            px = c;
            let day = format!("{}-{:02}-{:02}", 2015 + k / 300, 1 + (k % 300) / 25, 1 + k % 25);
            let line = format!("{day},09:30,{o},{h},{l},{c}\n");
            idx.push_str(&format!("{day},{},{}\n", body.len(), line.len()));
            body.push_str(&line);
            rows.push(Row { ticker: "SPY".into(), date: day, open: o, high: h, low: l, close: c, volume: None });
        }
        let rows: &'static [Row] = Box::leak(rows.into_boxed_slice());
        let mut x = Ctx::new(rows, rows, &[]);
        let dir = std::env::temp_dir().join(format!("jrtrap{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("T.m1idx.csv"), idx).unwrap();
        std::fs::write(dir.join("T.m1.csv"), body).unwrap();
        x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(dir.to_str().unwrap(), "T").unwrap())));
        // TNT I p.135: no time limit on the hook breakout, so an unlimited hook only adds bars to the 3-bar one
        let life = |n| crate::books::joe_ross_rules::formations_life(&x, rows.len() - 1, 1.0, &|_| 0.01, n).1;
        let (short, long) = (life(3), life(usize::MAX));
        assert!(short.iter().zip(&long).all(|(a, b)| a.is_none() || b.is_some_and(|b| b.level == a.unwrap().level)));
        assert!(long.iter().flatten().count() > short.iter().flatten().count());
        let t = trap(&x, 0, rows.len() - 1);
        assert!(t.len() > 20 && t.iter().any(|z| z.dir > 0.0) && t.iter().any(|z| z.dir < 0.0), "{}", t.len());
        for z in &t {
            let (e, d) = (z.legs[0].i, z.dir);
            let b = e - 1;
            let avg = (b - 3..=b).map(|j| if d > 0.0 { rows[j].low } else { rows[j].high }).sum::<f64>() / 4.;
            let (touch, level) = if d > 0.0 { (rows[b].low <= avg, rows[b].high + 0.01) } else { (rows[b].high >= avg, rows[b].low - 0.01) };
            assert!(touch && (rows[b].close - avg) * d >= 0.0 && (z.legs[0].px - level) * d >= -1e-9 && (level - rows[e].open) * d > 0.0, "{z:?}");
            assert_eq!(z.signal_i, z.exit_i);
        }
    }

    #[test]
    fn minute_rules_are_admitted() {
        for d in catalogue().iter().filter(|d| INTRA.contains(&d.id)) { assert!(crate::instrument_policy::intraday_p1(d), "{}", d.id); }
    }

    fn is(z: &Trade, d: f64, ep: f64, xp: f64, why: &str) {
        assert!(z.dir == d && (z.legs[0].px - ep).abs() < 1e-9 && (z.exit_px - xp).abs() < 1e-9 && z.reason == why, "{z:?}");
    }

    /// Three daily rows before the test day (highs 103 / 105 / 104, lows 100 / 101 / 102) and the test day 2020-01-08 whose
    /// minutes are the given bars, one minute every 5 minutes from 09:30.
    fn ctx(bars: &[(f64, f64, f64, f64)]) -> (Ctx<'static>, &'static [Row]) {
        let mk = |d: &str, h: f64, l: f64| Row { ticker: "SPY".into(), date: d.into(), open: l, high: h, low: l, close: l, volume: None };
        let day = "2020-01-08";
        let rows: &'static [Row] = Box::leak(vec![mk("2020-01-03", 103.0, 100.0), mk("2020-01-06", 105.0, 101.0), mk("2020-01-07", 104.0, 102.0),
            mk(day, bars.iter().map(|b| b.1).fold(f64::MIN, f64::max), bars.iter().map(|b| b.2).fold(f64::MAX, f64::min))].into_boxed_slice());
        let mut x = Ctx::new(rows, rows, &[]);
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("jrtbtm{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
        std::fs::create_dir_all(&dir).unwrap();
        let mut body = String::from("Date,Time,Open,High,Low,Close\n");
        for (k, b) in bars.iter().enumerate() { let m = 570 + 5 * k; body.push_str(&format!("{day},{:02}:{:02},{},{},{},{}\n", m / 60, m % 60, b.0, b.1, b.2, b.3)); }
        let start = "Date,Time,Open,High,Low,Close\n".len();
        std::fs::write(dir.join("T.m1idx.csv"), format!("Date,offset,bytes\n{day},{start},{}\n", body.len() - start)).unwrap();
        std::fs::write(dir.join("T.m1.csv"), &body).unwrap();
        x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(dir.to_str().unwrap(), "T").unwrap())));
        (x, rows)
    }
}
