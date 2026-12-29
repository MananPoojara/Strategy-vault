//! Lane K82 (13 Nov 2026; authors/titles-1030/K82.tsv; reader row authors/o2/O2.tsv): Russell Arthur Lockhart, "Hints & Helps for
//! the Active Trader" (Part I, The Lockhart Press 1999, updates to Jan 2000; research share 'USB HDD 2/tRADING KNO-2/Russell
//! A.Lockhard - Hints & Helps For Daytraders/Lockhart Russell Arthur - Hints & Helps For Daytraders [133] .pdf', 115 PDF pages,
//! text layer; printed page = PDF page - 1). Book id `rlhhd`.
//! Coded: the three-price break (3PB) traded mechanically (p.24-38, Tables 1-2) and the 3PB with Fibonacci exits and re-entries
//! (p.41-44, Table 3). Held: the Part I price potential target calculators.
//! R4 #1258: Lockhart's appendix A in Jea Yu's Undergroundtrader guide (D001140, pdf 117-129) prints the NTU size (start price x
//! 1.618 / 100), which makes rlhhd_ntu a card, and seven variants of the two 3PB cards, all off by default.
//! Not Pring's mpcse_3lb: Lockhart's reversal box starts at the lower (upper) edge of the last box, his chart starts at the test's
//! first close and enters on the first new price, and a reversal broken before confirmation restores the old trend (p.28 fn.20, p.36).
//! Independent reference: authors/titles-1030/K82w/k82_ref.py (written from the pages, not from this file).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::tselhs::Book;

pub const REVIEWED: &[&str] = &["rlhhd_3pb", "rlhhd_3pb_fib", "rlhhd_ntu"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const SRC: &str = "Lockhart, Hints & Helps for the Active Trader, Part I (1999-2000); printed pages cited.";
const APP: &str = "Lockhart, appendix A of Jea Yu, The Undergroundtrader.com Guide to Electronic Trading, pdf 117-129.";
const NTU_READ: &str = "[Declared readings] Closing prices only, orders at the signal close. The chart starts at the first close of the test; one unit (NTU) is that start price x 1.618 / 100 (YHOO at 210: 3.40; on futures the unadjusted price). Long on the first close at or above start + 1 unit; the stop trails 2 units behind the highest unit reached; a close at or beyond the stop reverses (short side as the mirror). After a reversal the broken level is the new trade level and the unit is recomputed from it (our choice: the book does not say when to restart, and a unit fixed for decades would stop being 1.6 per cent). Option take=1: gains at 3 units up from the start (bought back at the same close) and at 5 units, then flat until the break. The book's two gains of 6.80 give its total of 13.6 points. The book's markets are day trading ('any market and in any time frame'); daily closes here are a declared application.";
const READ: &str = "[Declared readings] Closing prices only; orders at the signal close (the log's Long@ / Short@ columns are the closes, p.29-30). The chart starts at the first close of the test ('a 3PB chart can be started at any time', p.26). A new price is a close strictly beyond the last new price; the break price is the lowest (highest) edge of the last three boxes, and a close equal to it is not a break (p.27). Each new price adds a box from the end of the last one; a break box starts at the lower (upper) edge of the last box of the old trend and runs to the break close (p.35), which gives the log's break prices (e.g. 9,328.19 at the third new low, p.36). A new trend broken after only one new price is not a new trend: 'the original trend is resumed, and the trend count continued as if there were no break at all' (p.36, p.28 fn.20); the box is removed and the close becomes the old trend's next new price. The breaks of that one-price trend are the same either way; only the later break prices differ. The 2- and 4-price breaks (p.32 fn.22) are an option. The DJIA (DJI) is the book's market; other indices, ETFs and stocks, US and India, are a declared application.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, group, status, rules, notes| StrategyDef { id, name, group, session: 0, dir: "Long/Short", status, needs_volume: false, needs_vix: false,
        needs_series: &[], book: "rlhhd", rules, notes, claim: None };
    vec![
        d("rlhhd_3pb", "Lockhart three-price break, always in: reverse at the close that breaks the last three boxes", "Part I · The Three-Price Break Method (p.24-38)", Status::Live,
          &["E|\"So, on July 22, when the Dow closed at 9,128.91, a price below the break price of 9,174.97, the 3PB trader liquidates the long position, and goes short\" (p.35); the first trade is the first new price after the start price (Table 1, p.29)",
            "F|\"to determine where the break price is, we count backwards three boxes\" (p.32); \"If the closing price is the same as the break price, it is not considered a break\" (p.27)",
            "X|\"the method itself is always in the market, either long or short\" (p.27); Table 2 (p.38): DJIA June-October 1998, 4 trades, +299.52, +554.13, -408.86, -426.11 points (net 18.68)"],
          READ),
        d("rlhhd_3pb_fib", "Lockhart 3PB with Fibonacci exits: take profit at the 3rd, 5th, 8th, 13th... new price, re-enter at the next new price", "Part I · Fibonacci Price Points and the Three-Price Break (p.41-44)", Status::Live,
          &["E|Enter at the first new price of a 3PB trend (Table 3, p.44); \"the method tells us to re-enter if and when the fourth new high is achieved\" (p.43): after an exit, re-enter at the next new price",
            "X|\"once in a trade, all subsequent Fibonacci price levels (3, 5, 8, 13, 21, 34, ...) are action prices in terms of trade exit\" (p.41-42); a 3PB break exits and reverses (Table 3: '3pb down', '3pb up')",
            "F|Table 3 (p.44): DJIA June-October 1998, 10 trades, net +584.29 points"],
          "[Declared readings] The 3PB chart, break prices and the one-price-trend rule are those of rlhhd_3pb (see its card). Exit at a close that is the 3rd, 5th, 8th, 13th, 21st, 34th, ... new price of the trend; flat after it; re-enter at the next new price that is not itself an exit count; a break always closes the position and opens the new trend's side at the break close. When a one-price trend is broken and the old trend resumes (p.36), the position is reversed into the old trend unless that count is an exit count. Book check: Table 3's second row re-enters at 8,935.58 (the 3rd new high, the text calls it the 4th, p.43); the 4th new high in Table 1 is 8,944.54, so that row differs by 8.96 points, a source error; the first row's gain is printed 106.18 for 8,935.58 - 8,829.46 = 106.12. The book's 100-point stop (p.44 fn.28, 'imagine') is not applied. The DJIA (DJI) is the book's market; other indices, ETFs and stocks, US and India, are a declared application."),
        d("rlhhd_ppt", "Fibonacci price potential targets (PPT) and time expectation points", "Part I · Price Potential Target calculators (p.45-94)", Status::NotTestable("Held: the targets are levels from several calculators (growth factor, unit growth, spiral tables, p.55-94) applied to a start price the trader picks, and the text uses them for 'consideration' with the 3PB; no single entry or exit rule is stated (the full rules are deferred to Part 2, p.41, 42 fn.26)."),
          &[], SRC),
        d("rlhhd_ntu", "Lockhart natural trading unit: trade 1-unit steps, reverse 2 units back (unit = 1.618% of the start price)", "Appendix A · The Natural Trading Unit (Yu guide, pdf 128-129)", Status::Live,
          &["E|\"once prices hit 213.40, the trader would buy. The trend is 1 natural trading unit (NTU) up\" (pdf 128; unit 3.40 from the start at 210)",
            "X|\"To 'break' this trend, prices must fall to 206.60\"; \"the stop is always 2 x NTU\" (pdf 128)"],
          NTU_READ),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        "rlhhd_3pb" => Some(("rlhhd_3pb", "Lockhart three-price break", "3 boxes")),
        "rlhhd_3pb_fib" => Some(("rlhhd_3pb_fib", "Lockhart 3PB with Fibonacci exits", "3 boxes")),
        "rlhhd_ntu" => Some(("rlhhd_ntu", "Lockhart natural trading unit", "1.618% unit, stop 2 units")),
        "rlhhd_ppt" => catalogue().into_iter().find(|d| d.id == id).map(|d| (d.id, d.name, "")),
        _ => None,
    }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let q = |key, label, def, min, max| ParamDef { key, label, def, min, max, step: 1. };
    let boxes = || q("boxes", "Boxes counted back for the break (book 3; 2 and 4 named, p.32)", 3., 2., 4.);
    Some(match id {
        "rlhhd_3pb" => vec![boxes(),
            q("daily", "13-minute chart, trades only with the daily 3PB trend: 0 = off (daily chart), 1 = held overnight, 2 = flat at each day's close (1-minute data needed; appendix pdf 120)", 0., 0., 2.),
            q("scale", "1 = sell half at 8 new prices, half again at 10, the rest at 12 (appendix pdf 121)", 0., 0., 1.),
            q("confirm", "1 = reverse only when the second new price confirms the break (appendix pdf 129, note 7)", 0., 0., 1.),
            q("seed", "1 = early long on a confirmed seed wave, stop under the higher low (appendix pdf 127-128)", 0., 0., 1.),
            q("bars", "Chart built from market-structure points instead of closes: 0 = off, 1 = highs and lows, 2 = highs, 3 = lows (appendix pdf 128)", 0., 0., 3.)],
        "rlhhd_3pb_fib" => vec![boxes(),
            q("reentry", "1 = also re-enter when price passes the exit bar's high (low) (appendix pdf 122)", 0., 0., 1.),
            q("targets", "1 = also exit at the price targets start x 1.0382, 1.0618, 1.10, 1.1618 (appendix pdf 123-125)", 0., 0., 1.)],
        "rlhhd_ntu" => vec![q("take", "1 = take gains at 3 and 5 units up (appendix pdf 128)", 0., 0., 1.)],
        _ => return None,
    })
}

#[derive(Clone)]
struct Chart { boxes: Vec<(f64, f64)>, dir: f64, n: usize, prev: Option<Box<Chart>> }

/// One close through the chart: Some((trend side, new-price count, trend changed)) on a new price or a break, None otherwise.
fn step(ch: &mut Chart, x: f64, start: f64, nb: usize) -> Option<(f64, usize, bool)> {
    if ch.dir == 0.0 {
        if x == start { return None; }
        ch.dir = if x > start { 1.0 } else { -1.0 };
        ch.boxes.push((start.min(x), start.max(x)));
        ch.n = 1;
        return Some((ch.dir, 1, true));
    }
    let last = *ch.boxes.last().unwrap();
    if (ch.dir > 0.0 && x > last.1) || (ch.dir < 0.0 && x < last.0) {
        ch.boxes.push(if ch.dir > 0.0 { (last.1, x) } else { (x, last.0) });
        ch.n += 1;
        return Some((ch.dir, ch.n, false));
    }
    let k = ch.boxes.len().saturating_sub(nb);
    let w = &ch.boxes[k..];
    let broke = if ch.dir > 0.0 { x < w.iter().map(|b| b.0).fold(f64::INFINITY, f64::min) } else { x > w.iter().map(|b| b.1).fold(f64::NEG_INFINITY, f64::max) };
    if !broke { return None; }
    if ch.n == 1 && ch.prev.is_some() {
        // p.36: broken before confirmation -> the old trend resumes and its count continues
        let mut old = *ch.prev.take().unwrap();
        let l = *old.boxes.last().unwrap();
        old.boxes.push(if old.dir > 0.0 { (l.1, x) } else { (x, l.0) });
        old.n += 1;
        *ch = old;
        return Some((ch.dir, ch.n, true));
    }
    let mut keep = ch.clone();
    keep.prev = None;
    let b = if ch.dir > 0.0 { (x, last.0) } else { (last.1, x) };
    *ch = Chart { boxes: vec![last, b], dir: -ch.dir, n: 1, prev: Some(Box::new(keep)) };
    Some((ch.dir, 1, true))
}

fn fib_exit(n: usize) -> bool {
    let (mut a, mut b) = (2usize, 3usize);
    while b < n { let c = a + b; a = b; b = c; }
    b == n
}

/// One bar of the trading chart: daily, or 13-minute (several per daily row `i`).
#[derive(Clone, Copy)]
struct B { i: usize, o: f64, h: f64, l: f64, c: f64, last: bool, off: f64 }

/// One position; sales in parts are folded into the closing trade.
struct Pos { b: Book, parts: Vec<(usize, f64, f64)>, sold: f64 }
impl Pos {
    fn side(&self) -> f64 { self.b.side() }
    fn exit(&mut self, i: usize, px: f64, why: &str) {
        if self.side() == 0.0 { return; }
        self.b.exit(i, px, why);
        self.fold(i, px);
    }
    fn fold(&mut self, i: usize, px: f64) {
        if !self.parts.is_empty() {
            let t = self.b.out.last_mut().unwrap();
            t.exits = std::mem::take(&mut self.parts);
            t.exits.push((i, px, 1.0 - self.sold));
            t.exit_px = t.exits.iter().map(|e| e.1 * e.2).sum();
        }
        self.sold = 0.0;
    }
    fn enter(&mut self, d: f64, i: usize, px: f64, kind: &'static str) {
        if self.side() == d { return; }
        self.exit(i, px, "reversed");
        self.b.enter(d, i, px, kind);
    }
    fn done(mut self, to: usize, c: f64) -> Vec<Trade> {
        let open = self.side() != 0.0;
        self.b.exit(to, c, "open");
        if open { self.fold(to, c); self.b.out.last_mut().unwrap().open = true; }
        self.b.out
    }
}

/// p.124-125: how many of the price targets from the trend's start price `s` the close `x` has reached.
fn targets(s: f64, d: f64, x: f64) -> usize { [0.0382, 0.0618, 0.10, 0.1618].iter().filter(|&&m| d * (x - s * (1.0 + d * m)) >= -1e-9).count() }

/// The 3PB cards on one chart. `daily` = the daily closes and the first daily row traded (the daily-trend filter), if on.
fn walk(fib: bool, bars: &[B], daily: Option<(&[f64], usize)>, p: &Params) -> Vec<Trade> {
    let g = |k: &str| p.get(k).copied().unwrap_or(0.).round() as i64;
    let nb = p.get("boxes").copied().unwrap_or(3.).round().clamp(2., 4.) as usize;
    let (scale, confirm, seed, ms) = (!fib && g("scale") == 1, !fib && g("confirm") == 1, !fib && g("seed") == 1, if fib { 0 } else { g("bars") });
    let (reentry, tgt, eod) = (fib && g("reentry") == 1, fib && g("targets") == 1, !fib && g("daily") == 2);
    let new = || Chart { boxes: vec![], dir: 0.0, n: 0, prev: None };
    let (mut ch, mut dch, mut di) = (new(), new(), 0usize);
    let mut pos = Pos { b: Book::new(), parts: vec![], sold: 0.0 };
    let mut start: Option<f64> = None;
    let mut again: Option<(f64, f64)> = None; // (side, price to pass) after a gain exit
    let mut low: Option<usize> = None; // seed wave: the low bar of the down trend
    let mut wave: Option<(f64, f64)> = None; // (buy level, higher low)
    let mut early: Option<f64> = None; // stop of a seed-wave long still ahead of the 3PB turn
    let mut pending = false; // confirm=1: a flat book enters only on a confirmation
    let mut sells = 0;
    for k in 0..bars.len() {
        let b = bars[k];
        // resting orders, placed on earlier bars
        if let Some(stop) = early {
            if b.l < stop { pos.exit(b.i, b.o.min(stop), "higher low broken"); early = None; }
        }
        if let Some((level, hl)) = wave {
            if b.l < hl { wave = None; }
            else if b.h >= level && pos.side() <= 0.0 {
                pos.enter(1.0, b.i, b.o.max(level), "stop");
                early = Some(hl);
                wave = None;
            }
        }
        if let Some((d, level)) = again {
            if pos.side() == 0.0 && ch.dir == d && d * (if d > 0.0 { b.h } else { b.l } - level) > 0.0 {
                pos.enter(d, b.i, if d > 0.0 { b.o.max(level) } else { b.o.min(level) }, "stop");
                again = None;
            }
        }
        // chart prices completed by this bar
        let mut feed = vec![];
        if ms == 0 { feed.push(b.c); }
        else if k >= 2 {
            let (a, m) = (bars[k - 2], bars[k - 1]);
            if ms != 3 && m.h > a.h && m.h > b.h { feed.push(m.h); }
            if ms != 2 && m.l < a.l && m.l < b.l { feed.push(m.l); }
        }
        let trend = daily.map(|(c, _)| { while di < b.i { step(&mut dch, c[di], c[0], nb); di += 1; } dch.dir });
        for x in feed {
            let s = *start.get_or_insert(x);
            let Some((d, n, turn)) = step(&mut ch, x, s, nb) else { continue };
            if turn { again = None; }
            if fib {
                if turn && pos.side() != 0.0 && pos.side() != d { pos.exit(b.i, b.c, "3pb break"); }
                let last = *ch.boxes.last().unwrap();
                // percentages are of the traded price: on futures, back-adjusted less the roll offset (off)
                let first = if d > 0.0 { ch.boxes[0].0 } else { ch.boxes[0].1 } - b.off;
                let hit = tgt && !turn && targets(first, d, x - b.off) > targets(first, d, if d > 0.0 { last.0 } else { last.1 } - b.off);
                let count = n >= 3 && fib_exit(n);
                if count || hit {
                    if pos.side() == d {
                        pos.exit(b.i, b.c, if count { "Fibonacci new-price count" } else { "price potential target" });
                        if reentry { again = Some((d, if d > 0.0 { b.h } else { b.l })); }
                    }
                } else if pos.side() == 0.0 { pos.enter(d, b.i, b.c, "close"); again = None; }
                continue;
            }
            if turn {
                wave = None;
                if d > 0.0 { early = None; low = None; }
                pending = true;
            }
            let act = if confirm { pending && n >= 2 } else { turn };
            if act {
                pending = false;
                if pos.side() != d { sells = 0; }
                if trend.is_some_and(|t| t != d) { pos.exit(b.i, b.c, "against the daily trend"); }
                else if early.is_none() { pos.enter(d, b.i, b.c, "close"); }
            } else if scale && !turn && pos.side() == d && early.is_none() {
                while sells < 3 && n >= [8, 10, 12][sells] {
                    if sells == 2 { pos.exit(b.i, b.c, "12 new prices"); }
                    else { let w = [0.5, 0.25][sells]; pos.parts.push((b.i, b.c, w)); pos.sold += w; }
                    sells += 1;
                }
            }
        }
        // p.127-128 seed wave: a higher market-structure low 8-13 bars after the low of the down trend
        if seed && ch.dir < 0.0 {
            match low {
                Some(a) if b.l >= bars[a].l => {
                    if k >= 2 && wave.is_none() && early.is_none() {
                        let j = k - 1;
                        if (8..=13).contains(&(j - a.min(j))) && bars[j].l < bars[j - 1].l && bars[j].l < b.l && bars[j].l > bars[a].l {
                            let top = bars[a..=j].iter().map(|z| z.h).fold(f64::NEG_INFINITY, f64::max);
                            wave = Some((bars[a].l + 1.618 * (top - bars[a].l), bars[j].l));
                        }
                    }
                }
                _ => { low = Some(k); wave = None; }
            }
        }
        if eod && b.last { pos.exit(b.i, b.c, "day end"); again = None; early = None; }
    }
    let end = bars.last().map(|b| (b.i, b.c));
    end.map_or_else(Vec::new, |(i, c)| pos.done(i, c))
}

/// Appendix pdf 128-129: 1-unit steps with a stop 2 units back, always in from the first step.
fn ntu(bars: &[B], take: bool) -> Vec<Trade> {
    const G: f64 = 0.01618;
    let mut pos = Pos { b: Book::new(), parts: vec![], sold: 0.0 };
    let Some(first) = bars.first() else { return vec![] };
    // anchor, unit, side, best unit reached, gains taken
    let (mut a, mut u, mut d, mut top, mut taken) = (first.c, (first.c - first.off) * G, 0.0f64, 0i64, 0);
    let units = |x: f64, a: f64, u: f64, d: f64| (d * (x - a) / u + 1e-9).floor() as i64;
    for b in &bars[1..] {
        let x = b.c;
        if d == 0.0 {
            if units(x, a, u, 1.0) >= 1 { d = 1.0; } else if units(x, a, u, -1.0) >= 1 { d = -1.0; } else { continue; }
            top = units(x, a, u, d);
            pos.enter(d, b.i, x, "close");
        } else {
            let stop = a + d * (top - 2) as f64 * u;
            if d * (x - stop) <= 1e-9 {
                d = -d;
                u = (stop - b.off) * G;
                a = stop - d * u;
                top = units(x, a, u, d).max(1);
                taken = 0;
                pos.enter(d, b.i, x, "close");
            } else {
                top = top.max(units(x, a, u, d));
            }
        }
        if take && pos.side() == d {
            if taken == 0 && top >= 3 && top < 5 { pos.exit(b.i, x, "3 units"); pos.enter(d, b.i, x, "close"); taken = 1; }
            if top >= 5 { pos.exit(b.i, x, "5 units"); }
        }
    }
    let l = bars[bars.len() - 1];
    pos.done(l.i, l.c)
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let raw = crate::futures::raw_close(x);
    let off = |i: usize| raw.map_or(0.0, |r| x.c[i] - r[i]);
    let daily = |i: usize| B { i, o: x.o[i], h: x.r[i].high, l: x.r[i].low, c: x.c[i], last: true, off: off(i) };
    if id == "rlhhd_ntu" {
        let bars: Vec<B> = (from..=to).map(daily).collect();
        return Some(ntu(&bars, p.get("take").is_some_and(|v| v.round() == 1.)));
    }
    let fib = id == "rlhhd_3pb_fib";
    if !fib && intraday(p) {
        let mut bars = vec![];
        for i in from..=to {
            let Some((_, _, _, day)) = crate::intraday_ep::day_bars(x, i, 13) else { continue };
            let n = day.len();
            bars.extend(day.iter().enumerate().map(|(k, z)| B { i, o: z.o, h: z.h, l: z.l, c: z.c, last: k + 1 == n, off: off(i) }));
        }
        return Some(walk(false, &bars, Some((&x.c, from)), p));
    }
    // The first close of the test starts the chart (p.26): it is fed first and makes no new price.
    let bars: Vec<B> = (from..=to).map(daily).collect();
    Some(walk(fib, &bars, None, p))
}

/// rlhhd_3pb's daily-filter option reads 1-minute bars.
pub fn intraday(p: &Params) -> bool { p.get("daily").is_some_and(|v| v.round() >= 1.) }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(c: &[f64]) -> Vec<Row> {
        c.iter().enumerate().map(|(i, &v)| Row { ticker: "T".into(), date: format!("2001-01-{:02}", i + 1), open: v, high: v, low: v, close: v, volume: None }).collect()
    }
    #[test]
    fn book_table_1_break_prices_and_table_2_trades() {
        // Lockhart Table 1 (p.29-30), DJIA closes 16 Jun - 31 Aug 1998 (non-events kept where they matter)
        let c = [8665.29, 8829.46, 8813.01, 8712.87, 8711.13, 8828.46, 8923.87, 8935.58, 8944.54, 8997.36, 8952.02, 9048.67, 9025.26, 9091.77,
            9085.04, 9174.97, 9089.78, 9105.74, 9096.21, 9245.54, 9234.47, 9328.19, 9337.97, 9295.75, 9190.19, 9128.98, 8932.98, 8937.36,
            9028.24, 8934.78, 8914.96, 9026.95, 8883.29, 8786.74, 8487.31, 8546.78, 8577.68, 8598.02, 8574.85, 8462.85, 8552.96, 8459.50,
            8425.00, 8574.85, 8714.65, 8693.28, 8611.41, 8533.65, 8566.61, 8602.65, 8523.35, 8165.99, 8051.68, 7539.07];
        let r = rows(&c);
        let x = Ctx::new(&r, &r, &[]);
        let t = run("rlhhd_3pb", &x, 0, r.len() - 1, &Params::new()).unwrap();
        let pts: Vec<f64> = t.iter().filter(|z| !z.open).map(|z| ((z.dir * (z.exit_px - z.legs[0].px)) * 100.).round() / 100.).collect();
        assert_eq!(pts, vec![299.52, 554.13, -408.86]);
        let f = run("rlhhd_3pb_fib", &x, 0, r.len() - 1, &Params::new()).unwrap();
        let ex: Vec<(f64, f64)> = f.iter().map(|z| (z.legs[0].px, z.exit_px)).collect();
        assert_eq!(&ex[..4], &[(8829.46, 8935.58), (8944.54, 8997.36), (9048.67, 9174.97), (9245.54, 9128.98)]);
        assert_eq!(&ex[4..], &[(9128.98, 8914.96), (8883.29, 8786.74), (8487.31, 8459.50), (8425.00, 8574.85), (8574.85, 8165.99), (8165.99, 7539.07)]);
    }
    fn p(k: &'static str) -> Params { Params::from([(k.into(), 1.)]) }

    #[test]
    fn appendix_yhoo_levels() {
        // targets from the start at 210: 218.02, 222.98, 231.00, 243.98
        for (x, n) in [(218.01, 0), (218.03, 1), (222.99, 2), (231.0, 3), (243.98, 4)] { assert_eq!(targets(210.0, 1.0, x), n, "{x}"); }
        // seed wave: 218 + 1.618 x 4.25 = 224.88
        assert!(((218.0 + 1.618 * (222.25 - 218.0)) - 224.88f64).abs() < 0.01);
        // NTU from 210: unit 3.40; buy 213.40, break of the 227.00 trend at 220.20; gains 6.80 + 6.80 = 13.6
        let r = rows(&[210., 213.40, 216.80, 220.20, 223.60, 227.00, 220.19]);
        let x = Ctx::new(&r, &r, &[]);
        let t = run("rlhhd_ntu", &x, 0, 6, &Params::new()).unwrap();
        assert_eq!((t[0].dir, t[0].legs[0].px, t[0].exit_px), (1.0, 213.40, 220.19));
        assert_eq!(t[1].dir, -1.0);
        let t = run("rlhhd_ntu", &x, 0, 6, &p("take")).unwrap();
        let won: f64 = t[..2].iter().map(|z| z.exit_px - z.legs[0].px).sum();
        assert!((won - 13.6).abs() < 1e-9 && t[1].reason == "5 units", "{won}");
    }

    #[test]
    fn scale_out_confirm_and_reentry() {
        let c: Vec<f64> = (0..14).map(|i| 100. + i as f64).chain([99.0]).collect();
        let r = rows(&c);
        let x = Ctx::new(&r, &r, &[]);
        // entry at 101; half at the 8th new price (108), a quarter at the 10th (110), the rest at the 12th (112)
        let t = run("rlhhd_3pb", &x, 0, r.len() - 1, &p("scale")).unwrap();
        assert_eq!(t[0].exits.iter().map(|e| (e.1, e.2)).collect::<Vec<_>>(), vec![(108., 0.5), (110., 0.25), (112., 0.25)]);
        let t = run("rlhhd_3pb", &x, 0, r.len() - 1, &p("confirm")).unwrap();
        assert_eq!(t[0].legs[0].px, 102.);
        // out at the 3rd new price (103), back in when a later high passes that bar's high
        let mut r = rows(&[100., 101., 102., 103., 102.5]);
        r[4].high = 104.;
        let x = Ctx::new(&r, &r, &[]);
        let t = run("rlhhd_3pb_fib", &x, 0, 4, &p("reentry")).unwrap();
        assert_eq!((t.len(), t[1].legs[0].px), (2, 103.));
    }

    #[test]
    fn unconfirmed_reversal_restores_the_old_trend() {
        // up 10..13, break to 9.5 (one new low), back above 13 -> old up trend resumes as its 5th new high
        let r = rows(&[10., 11., 12., 13., 14., 9.5, 14.5, 10.9]);
        let x = Ctx::new(&r, &r, &[]);
        let mut ch = Chart { boxes: vec![], dir: 0.0, n: 0, prev: None };
        let ev: Vec<_> = (1..r.len()).map(|t| step(&mut ch, x.c[t], 10., 3)).collect();
        assert_eq!(ev[4], Some((-1.0, 1, true)));
        assert_eq!(ev[5], Some((1.0, 5, true)));
        // break of the resumed trend: lowest of the last three boxes (12-13, 13-14, 14-14.5) is 12; 10.9 breaks
        assert_eq!(ev[6], Some((-1.0, 1, true)));
    }
}

// Instrument admission: Lockhart three-price break 2026-11-13 (lane K82).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "rlhhd" && reviewed(def.id),
    label: "Russell Lockhart's worked example is the Dow Jones Industrial Average, daily closes, June-October 1998 ('all markets and all time frames'). Other indices, ETFs and stocks, US and India, are a declared application.",
    basis: "Hints & Helps for the Active Trader, Part I (1999) p.24-44, Tables 1-3; independent check authors/titles-1030/K82w/k82_ref.py",
};
