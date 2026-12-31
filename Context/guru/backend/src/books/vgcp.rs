//! Thomas Bulkowski, "Visual Guide to Chart Patterns" (Bloomberg 2012; catalogue row D010799; book id `vgcp`), ch.8-13 patterns (PDF pp.71-145), ch.18 basic buy setup (pp.205-253): audit report
//! audit-reads/reports/D010799.md. Daily bars of US stocks. Lane K5 (19 Dec 2026, TA category). Double bottom: one counted choice (R4 #1152); the other patterns R4 #1278. All unverified.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "vgcp";
const ID: &str = "vgcp_double_bottom";

const NOTE: &str = "[1 counted unstated choice (#339/#400, #1152); UNVERIFIED] Printed (PDF pp.29-31, 131-134, 205, 208, 215-217): a downward short-term price trend (up to three months), two minor lows (no lower low about five days either side) within about 5 percent of each other, a buy stop a penny above the highest peak between them, void if price closes below the lower bottom first, a stop a penny below the lower bottom and a 10 percent profit target, not trailed. The distance between the valleys is not a rule, so none is applied. Choice: (1) the downward trend is a first valley closing below the close 20 bars earlier. US stocks only; the held stocks are survivors (#239). The book's own figures are not reproduced.";

#[derive(Clone, Copy, PartialEq)]
enum Kind { Double, Ascending, Descending, Symmetrical, Rectangle, Triple, PreThrowback, Busted, Ugly, TripleTop, Throwback, PreBottom, Monthly }

/// (id, pattern, name, pattern rule, entry rule, exit rule, counted choices)
const CARDS: &[(&str, Kind, &str, &str, &str, &str, u8)] = &[
    (ID, Kind::Double, "Bulkowski double bottom: buy stop a penny above the pattern top, stop a penny below its bottom, 10% target",
        "F|\"Look for two valleys that bottom near the same price. Near means within about 5 percent.\" Short-term trend down; minor low = valley separated by about five days from a lower low (PDF pp.30-31, 131)",
        "E|\"Place a buy stop a penny above the top trendline\" / \"the basic double bottom setup uses a buy stop a penny above the top of the chart pattern\"; \"Price must close above the highest peak between the two bottoms\" (PDF pp.133, 205, 208)",
        "X|\"Once into the trade, place a stop a penny below the bottom of the chart pattern\"; \"I used a 10 percent profit target to exit ... I did not trail the stop higher\" (PDF pp.205, 215)", 1),
    ("vgcp_asc_triangle", Kind::Ascending, "Bulkowski ascending triangle: buy stop above the flat top, stop below the pattern, 10% target",
        "F|Flat top (minor highs at nearly the same price) over a rising line of minor lows, price crossing from side to side (PDF pp.86-87)",
        "E|\"Place a buy stop a penny above the top trendline to catch the upward breakout\" (PDF p.205)",
        "X|\"Once into the trade, place a stop a penny below the bottom of the chart pattern\"; 10 percent target (PDF pp.205, 215)", 3),
    ("vgcp_desc_triangle", Kind::Descending, "Bulkowski descending triangle, upward breakout: buy stop above the falling top line, 10% target",
        "F|Flat bottom (minor lows) under a falling line of minor highs, price crossing from side to side (PDF pp.98-99)",
        "E|Buy stop a penny above the down-sloping top trendline (PDF p.205)",
        "X|Stop a penny below the bottom of the pattern; 10 percent target (PDF pp.205, 215)", 3),
    ("vgcp_sym_triangle", Kind::Symmetrical, "Bulkowski symmetrical triangle: buy stop above the falling top line, 10% target",
        "F|Falling minor highs and rising minor lows; the triangle is longer than three weeks, or it is a pennant (PDF pp.109-111)",
        "E|Buy stop a penny above the top trendline (PDF p.205)",
        "X|Stop a penny below the bottom of the pattern; 10 percent target (PDF pp.205, 215)", 3),
    ("vgcp_rectangle", Kind::Rectangle, "Bulkowski rectangle: buy stop a penny above the top, stop a penny below the bottom, 10% target",
        "F|Two horizontal, or nearly so, trendlines with at least two touches each (PDF pp.71-72)",
        "E|\"Place a buy order a penny above the top of the chart pattern\" (PDF p.212)",
        "X|\"If the order fills, place a stop a penny below the bottom of the chart pattern\"; 10 percent target (PDF pp.212, 215)", 3),
    ("vgcp_triple_bottom", Kind::Triple, "Bulkowski triple bottom: buy stop above the confirmation price, stop below the lowest valley, 10% target",
        "F|Three minor lows near the same price after a downward short-term trend (PDF pp.143-144)",
        "E|Buy stop a penny above the highest peak between the three bottoms (PDF pp.144, 205)",
        "X|Stop a penny below the lowest valley; 10 percent target (PDF pp.205, 215)", 3),
    ("vgcp_rect_prethrowback", Kind::PreThrowback, "Bulkowski rectangle before the throwback: buy stop above the top, out at +5% or after three bars",
        "F|A rectangle; stocks priced $5 or more (PDF pp.71-72, 236-238)",
        "E|Buy stop a penny above the top; a gap over it buys at the open (PDF p.237)",
        "X|Out at 5 percent above the entry price (at the open if it gaps over), else at the close three bars after entry; no exit on the entry day, no stop (PDF pp.237-238)", 3),
    ("vgcp_busted_down", Kind::Busted, "Bulkowski busted downward breakout: a drop of 10% or less, then a close above the pattern top",
        "F|A triangle, rectangle or triple top breaks out downward and the stock drops 10 percent or less below it (PDF pp.248, 253)",
        "E|\"Price closes above the top of the chart pattern. Buy at the open the next day\" (PDF p.248)",
        "X|\"Place a stop below the bottom of the chart pattern\" (PDF p.253); 10 percent target", 4),
    ("vgcp_ugly_double_bottom", Kind::Ugly, "Bulkowski ugly double bottom: second bottom 5% or more higher, buy on a close above the peak between",
        "F|\"Price bottoms at A and then bounces to form a higher bottom, B (at least 5 percent higher)\" (PDF p.135)",
        "E|A close above the peak between the two bottoms confirms (PDF p.135); bought at the next open",
        "X|Stop a penny below the pattern bottom and a 10 percent target, the basic setup's (PDF pp.205, 215)", 3),
    ("vgcp_throwback", Kind::Throwback, "Bulkowski throwback buy: double bottom breaks out, returns, then recovers",
        "F|A double bottom breaks out (close above the peak between) and price returns to that price within 30 days (PDF pp.232-233)",
        "E|\"Wait for a throwback. After the throwback completes, take a position\": option C, a close above the highest peak between breakout and throwback low (A: close above the pattern top; B: buy stop above the latest minor high) (PDF pp.232-233)",
        "X|Stop a penny below the throwback low; 10 percent target", 4),
    ("vgcp_double_bottom_prethrowback", Kind::PreBottom, "Bulkowski double bottom before the throwback: three higher closes, buy stop, trail under each low",
        "F|A double bottom and three higher closes in the three days before the breakout, else no trade (PDF pp.234-235)",
        "E|\"Place a buy stop at the confirmation price\" (PDF p.235)",
        "X|\"Place a stop below the prior candle's low. Trail the stop higher by raising it each day as a higher low appears\" (PDF pp.235-236)", 1),
    ("vgcp_monthly_sym_triangle", Kind::Monthly, "Bulkowski monthly symmetrical triangle, log scale: buy stop above the top line, buy and hold",
        "F|\"Use the monthly log scale to find symmetrical triangles\", at least two touches of each line (PDF p.263)",
        "E|\"Place a buy stop a few cents above the top trendline\" (PDF p.263)",
        "X|No stop. Sell at the next month's open after a close below the rising line, 20 percent under the highest peak or 20 percent under cost; after a double, a stop at +100 percent (PDF p.263)", 4),
];

fn note(id: &str) -> &'static str {
    match id {
        ID => NOTE,
        "vgcp_triple_bottom" => "[3 counted unstated choices (R4 #1278); UNVERIFIED, no card-level book table] (1) near the same price = within 5 percent, the double bottom's figure; (2) downward trend = the first valley closes below the close 20 bars before; (3) the order stands until it fills, a close falls below the pattern or a newer pattern replaces it. Minor low = about five days (printed). Stop and target on one day: the stop.",
        "vgcp_throwback" => "[4 counted unstated choices; UNVERIFIED, no book table] (1) downward trend = the first valley closes below the close 20 bars before; (2) option C as the default, which the page says often does best (for ascending triangles); (3) the page prints no stop: a penny below the throwback low; (4) no profit exit: the basic setup's 10 percent target. 30 days are calendar days. Option A waits for a close back above the top (\"again\", p.233): the close before it is at or under the top. A close below the pattern drops the setup. Options A and C buy the next open. Stop and target on one day: the stop.",
        "vgcp_double_bottom_prethrowback" => "[1 counted unstated choice; UNVERIFIED, no book table] (1) downward trend = the first valley closes below the close 20 bars before. The stop counts if the entry day trades below it. Daily bars do not give the order: this was so in 45 of 615 test trades (7.3%), and the stop exit is booked in each. Options: a bar two or more times the average height of the prior 20 raises the stop to a penny below its middle; sell at the close of day four (PDF p.236).",
        "vgcp_monthly_sym_triangle" => "[4 counted unstated choices; UNVERIFIED, no book table] (1) minor high and low = five monthly bars each side (the daily definition applied to months); (2) the last two highs and two lows, alternating, each differing by more than 2 percent; (3) the order stands until it fills, a month closes below the pattern, the lines meet or a newer pattern replaces it; (4) the rising line under price after entry is the triangle's own. A few cents = one penny.",
        "vgcp_busted_down" => "[4 counted unstated choices (R4 #1278); UNVERIFIED] (1) flat = within 2 percent, sloping = more; (2) a triangle or rectangle is the last two minor highs and two minor lows, alternating, and a triple top the last three highs within that tolerance; (3) downward breakout = a close below the lowest low of the pattern; (4) the page prints no profit exit: the basic setup's 10 percent target. Stop and target on one day: the stop.",
        "vgcp_ugly_double_bottom" => "[3 counted unstated choices (R4 #1278); UNVERIFIED] (1) stop and target taken from the basic setup, the page printing none; (2) downward trend = the first valley closes below the close 20 bars before; (3) entry at the open after the confirming close. Stop and target on one day: the stop.",
        _ => "[3 counted unstated choices (R4 #1278); UNVERIFIED, no card-level book table] (1) flat = the two pivots within 2 percent, sloping = more than that; (2) the pattern is the last two minor highs and the last two minor lows, alternating, its lines drawn through them; (3) the order stands until it fills, a close falls below the pattern, the falling line meets the bottom or a newer pattern replaces it. Minor high and low = about five days (printed). Stop and target on one day: the stop.",
    }
}

pub fn catalogue() -> Vec<StrategyDef> {
    // held (#240): entry-day stop order unknown in 45 of 615 trades (7.3%) on daily bars
    CARDS.iter().filter(|c| c.0 != "vgcp_double_bottom_prethrowback").map(|c| StrategyDef { id: c.0, name: c.2, group: "Bulkowski · Visual Guide to Chart Patterns", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: Box::leak(Box::new([c.3, c.4, c.5])), notes: note(c.0), claim: None }).collect()
}
fn kind(id: &str) -> Option<Kind> { CARDS.iter().find(|c| c.0 == id).map(|c| c.1) }
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let c = CARDS.iter().find(|c| c.0 == id)?;
    Some((c.0, c.2.split(':').next().unwrap_or(c.2), if id == ID { "valleys within 5 percent, 10 percent target" } else { "book default" }))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let k = kind(id)?;
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    if k == Kind::Monthly { return Some(vec![]); }
    if k == Kind::PreThrowback { return Some(vec![p("busted", "Sell at the next open after a rise under 10 percent and a close below the pattern bottom (PDF pp.287-299; 1 = on)", 0., 0., 1., 1.)]); }
    if k == Kind::Throwback { return Some(vec![p("confirm", "Throwback done: 1 = close above the pattern top (A), 2 = buy stop above the latest minor high (B), 3 = close above the peak before the low (C)", 3., 1., 3., 1.)]); }
    if k == Kind::PreBottom { return Some(vec![
        p("tall", "Tall bar (2x the 20-bar average height): stop a penny below its middle (PDF p.236; 1 = on)", 0., 0., 1., 1.),
        p("day4", "Sell at the close of the fourth day (PDF p.236; 1 = on)", 0., 0., 1., 1.),
    ]); }
    let mut v = vec![
        p("target", "Profit target, percent (printed 10; 0 = none)", 10., 0., 20., 5.),
        p("stop5", "Stop 5 percent below the buy price instead of the pattern bottom (PDF p.216; 1 = on)", 0., 0., 1., 1.),
        p("skip5", "Skip a fill more than 5 percent above the breakout (PDF p.208; 1 = on)", 0., 0., 1., 1.),
        p("trail", "Stop under the prior minor low, raised on a close above the prior minor high (PDF pp.217-218; 1 = on)", 0., 0., 1., 1.),
        p("downbreak", "Sell at the next open after a close below the bottom of a later pattern (PDF pp.253-268, 321-322; 1 = on)", 0., 0., 1., 1.),
        p("jump", "Sell at the next open after a one-day rise of this percent or more (PDF p.213; 0 = off)", 0., 0., 20., 5.),
    ];
    if matches!(k, Kind::Busted | Kind::Ugly) { v.retain(|d| d.key != "skip5"); } // they buy at the next open, so there is no breakout fill to skip
    if matches!(k, Kind::Ascending | Kind::Descending | Kind::Symmetrical) { v.push(p("apex", "Sell at the close on the day the two lines meet (PDF pp.305-307; 1 = on)", 0., 0., 1., 1.)); }
    if matches!(k, Kind::Ascending | Kind::Symmetrical) { v.push(p("trendsell", "After 21 bars, sell at the next open after a close below the rising line (PDF p.312; 1 = on)", 0., 0., 1., 1.)); }
    Some(v)
}

/// A found pattern: the top line through (bar, price) with `slope` per bar, the lowest low, the highest high.
#[derive(Clone, Copy)]
struct Pat { i: usize, px: f64, slope: f64, bottom: f64, top: f64, low: f64, low_slope: f64 }
impl Pat {
    fn level(&self, k: usize) -> f64 { self.px + self.slope * (k as f64 - self.i as f64) + PENNY }
    fn lower(&self, k: usize) -> f64 { self.low + self.low_slope * (k as f64 - self.i as f64) }
    /// First bar at or past the meeting of the two lines.
    fn apex(&self) -> usize { if self.low_slope > self.slope { self.i + ((self.px - self.low) / (self.low_slope - self.slope)).ceil().max(0.) as usize } else { usize::MAX } }
}

const PENNY: f64 = 0.01;
const NONE: Pat = Pat { i: 0, px: 0.0, slope: 0.0, bottom: 0.0, top: 0.0, low: 0.0, low_slope: 0.0 };
const FLAT: f64 = 0.02;
const TREND: usize = 20;

fn detect(k: Kind, x: &Ctx, hs: &[usize], ls: &[usize]) -> Option<Pat> {
    let hi = |a: usize, b: usize| (a..=b).map(|i| x.h[i]).fold(f64::MIN, f64::max);
    let lo = |a: usize, b: usize| (a..=b).map(|i| x.l[i]).fold(f64::MAX, f64::min);
    // (max - min) / min, not max / min - 1: the live double bottom accepts exactly 5 percent (10.50 against 10.00)
    let near = |v: &[f64], tol: f64| { let (hi, lo) = v.iter().fold((f64::MIN, f64::MAX), |(h, l), &x| (h.max(x), l.min(x))); (hi - lo) / lo <= tol };
    let down = |a: usize| a >= TREND && x.c[a] < x.c[a - TREND];
    let flat = |px: f64, bottom: f64, i: usize| Pat { i, px, slope: 0.0, bottom, top: px, low: bottom, low_slope: 0.0 };
    match k {
        Kind::Double | Kind::Ugly => {
            let [.., a, b] = *ls else { return None };
            let fits = if k == Kind::Double { near(&[x.l[a], x.l[b]], 0.05) } else { x.l[b] >= x.l[a] * 1.05 };
            (fits && down(a)).then(|| flat(hi(a + 1, b - 1), x.l[a].min(x.l[b]), b))
        }
        Kind::Triple => {
            let [.., a, b, c] = *ls else { return None };
            (near(&[x.l[a], x.l[b], x.l[c]], 0.05) && down(a)).then(|| flat(hi(a + 1, c - 1), lo(a, c), c))
        }
        Kind::TripleTop => {
            let [.., a, b, c] = *hs else { return None };
            near(&[x.h[a], x.h[b], x.h[c]], FLAT).then(|| flat(hi(a, c), lo(a, c), c))
        }
        Kind::Busted => [Kind::Ascending, Kind::Descending, Kind::Symmetrical, Kind::Rectangle, Kind::TripleTop].iter().find_map(|&k| detect(k, x, hs, ls)),
        _ => {
            let ([.., h1, h2], [.., l1, l2]) = (hs, ls) else { return None };
            let (h1, h2, l1, l2) = (*h1, *h2, *l1, *l2);
            if !((h1 < l1 && l1 < h2 && h2 < l2) || (l1 < h1 && h1 < l2 && l2 < h2)) { return None; }
            let (flat_h, flat_l) = (near(&[x.h[h1], x.h[h2]], FLAT), near(&[x.l[l1], x.l[l2]], FLAT));
            let falls = !flat_h && x.h[h2] < x.h[h1];
            let rises = !flat_l && x.l[l2] > x.l[l1];
            let fits = match k {
                Kind::Ascending => flat_h && rises,
                Kind::Descending => falls && flat_l,
                Kind::Symmetrical => falls && rises && h2.max(l2) - h1.min(l1) >= 15,
                _ => flat_h && flat_l,
            };
            if !fits { return None; }
            let (a, b) = (h1.min(l1), h2.max(l2));
            let (i, px, slope) = if falls { (h2, x.h[h2], (x.h[h2] - x.h[h1]) / (h2 - h1) as f64) } else { (h2, x.h[h1].max(x.h[h2]), 0.0) };
            let low_slope = (x.l[l2] - x.l[l1]) / (l2 - l1) as f64;
            let low = x.l[l2] + low_slope * (i as f64 - l2 as f64);
            Some(Pat { i, px, slope, bottom: lo(a, b), top: hi(a, b), low, low_slope })
        }
    }
}

struct Open { e: usize, px: f64, stop: f64, tgt: f64, pat: Pat }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let k = kind(id)?;
    if from >= to || to >= x.r.len() { return None; }
    let g = |key: &str, def: f64| p.get(key).copied().unwrap_or(def);
    if k == Kind::Monthly { return Some(monthly(x, from, to)); }
    if k == Kind::Throwback || k == Kind::PreBottom { return Some(after_bottom(k, x, from, to, &g)); }
    let pre = k == Kind::PreThrowback;
    let target = if pre { 0.05 } else { g("target", 10.) / 100. };
    let (stop5, skip5, trail) = (g("stop5", 0.) >= 0.5, g("skip5", 0.) >= 0.5, g("trail", 0.) >= 0.5);
    let (downbreak, jump) = (g("downbreak", 0.) >= 0.5, g("jump", 0.) / 100.);
    let (apex, trendsell) = (g("apex", 0.) >= 0.5, g("trendsell", 0.) >= 0.5);
    let busted = g("busted", 0.) >= 0.5;
    let close_entry = matches!(k, Kind::Busted | Kind::Ugly);
    let w = 5usize;
    let (mut hs, mut ls): (Vec<usize>, Vec<usize>) = (vec![], vec![]);
    let mut order: Option<(Pat, bool)> = None; // pattern, (busted) broke down
    let mut next_open: Option<Pat> = None;
    let mut pos: Option<Open> = None;
    let mut sell: Option<&str> = None; // decided at a close, done at the next open
    let mut later: Option<f64> = None; // bottom of a pattern completed while holding
    let mut out: Vec<Trade> = Vec::new();
    let mk = |o: &Open, t: usize, tpx: f64, why: &str, open: bool| Trade { dir: 1., legs: vec![Leg { i: o.e, px: o.px, w: 1.0 }], exit_i: t, exit_px: tpx, reason: why.into(), entry_kind: if close_entry { "open" } else { "stop" }, signal_i: t, open, exits: vec![] };
    for t in from..=to {
        // exits and fills on bar t from what stood at the close of t-1
        let mut enter: Option<(f64, Pat)> = None; // fill, pattern
        if let Some(o) = &pos {
            let hit = if x.o[t] <= o.stop { Some((x.o[t], "stop")) } else if x.o[t] >= o.tgt { Some((x.o[t], "target")) } else if let Some(why) = sell { Some((x.o[t], why)) }
                else if x.l[t] <= o.stop { Some((o.stop, "stop")) } else if x.h[t] >= o.tgt { Some((o.tgt, "target")) } else if pre && t >= o.e + 3 { Some((x.c[t], "three bars held")) }
                else if apex && t >= o.pat.apex() { Some((x.c[t], "triangle apex")) } else { None };
            if let Some((px, why)) = hit {
                out.push(mk(o, t, px, why, false));
                if sell == Some(why) { out.last_mut().unwrap().signal_i = t - 1; }
                pos = None;
            }
        } else if let Some(pat) = next_open.take() {
            enter = Some((x.o[t], pat));
        } else if let Some((pat, _)) = order.filter(|_| !close_entry) {
            let level = pat.level(t);
            if level <= pat.bottom { order = None; }
            else if x.h[t] >= level {
                let fill = x.o[t].max(level);
                order = None;
                if !(skip5 && fill > level * 1.05) && !(pre && fill < 5.0) { enter = Some((fill, pat)); }
            } else if x.c[t] < pat.bottom { order = None; }
        }
        if let Some((fill, pat)) = enter {
            let bottom = pat.bottom;
            (sell, later) = (None, None);
            let prior = ls.last().map(|&i| x.l[i] - PENNY).filter(|&v| v < fill);
            let stop = if pre { f64::MIN } else if stop5 { fill * 0.95 } else if let Some(v) = prior.filter(|_| trail) { v } else { bottom - PENNY };
            let o = Open { e: t, px: fill, stop, tgt: if target > 0. { fill * (1. + target) } else { f64::MAX }, pat };
            if close_entry && fill <= stop { /* opens through the stop: no trade */ }
            else if x.l[t] <= stop { out.push(mk(&o, t, stop, "stop", false)); }
            else if !pre && x.h[t] >= o.tgt { out.push(mk(&o, t, o.tgt, "target", false)); }
            else { pos = Some(o); }
        }
        if let Some(o) = &pos {
            if jump > 0. && t > 0 && x.c[t] >= x.c[t - 1] * (1. + jump) { sell = Some("one-day jump"); }
            if trendsell && t >= o.e + 21 && x.c[t] < o.pat.lower(t) { sell = Some("close below the rising line"); }
            if busted && x.c[t] < o.pat.bottom && (o.e..=t).all(|i| x.h[i] < o.pat.top * 1.1) { sell = Some("busted breakout"); }
            if later.is_some_and(|v| x.c[t] < v) { sell = Some("later pattern broke down"); }
        }
        // the trailing stop moves at the close, for the next bar
        if trail { if let (Some(o), Some(&h), Some(&l)) = (pos.as_mut(), hs.last(), ls.last()) { if x.c[t] > x.h[h] { o.stop = o.stop.max(x.l[l] - PENNY); } } }
        // close-confirmed entries
        if let Some((pat, broke)) = order.as_mut().filter(|_| close_entry) {
            if k == Kind::Ugly {
                if x.c[t] > pat.top { if pos.is_none() { next_open = Some(*pat); } order = None; }
                else if x.c[t] < pat.bottom { order = None; }
            } else if !*broke {
                if x.c[t] < pat.bottom { *broke = true; if x.l[t] < pat.bottom * 0.9 { order = None; } } else if x.c[t] > pat.top { order = None; }
            } else if x.l[t] < pat.bottom * 0.9 { order = None; }
            else if x.c[t] > pat.top { if pos.is_none() { next_open = Some(*pat); } order = None; }
        }
        // a pivot five bars back becomes known now
        if t >= from + 2 * w {
            let m = t - w;
            let low = (m - w..m).all(|i| x.l[i] > x.l[m]) && (m + 1..=t).all(|i| x.l[i] >= x.l[m]);
            let high = (m - w..m).all(|i| x.h[i] < x.h[m]) && (m + 1..=t).all(|i| x.h[i] <= x.h[m]);
            if low { ls.push(m); }
            if high { hs.push(m); }
            if downbreak && pos.is_some() && (low || high) {
                if let Some(pat) = detect(Kind::Busted, x, &hs, &ls) { if x.c[t] >= pat.bottom { later = Some(pat.bottom); } }
            }
            let uses_lows = matches!(k, Kind::Double | Kind::Triple | Kind::Ugly);
            // a busted pattern already broken down is followed to its end
            if (low || (high && !uses_lows)) && !order.is_some_and(|o| o.1) {
                if let Some(pat) = detect(k, x, &hs, &ls) {
                    let from_i = pat.i;
                    let broken = match k {
                        Kind::Busted => false,
                        Kind::Ugly => (from_i..=t).any(|i| x.c[i] > pat.top || x.c[i] < pat.bottom),
                        _ => (from_i..=t).any(|i| x.h[i] >= pat.level(i) || x.c[i] < pat.bottom),
                    };
                    // busted: the bars already past must not have closed above the top, or fallen 10% once below the bottom
                    let mut down_out = false;
                    let dead = k == Kind::Busted && !(from_i..=t).all(|i| { down_out |= x.c[i] < pat.bottom; x.c[i] <= pat.top && !(down_out && x.l[i] < pat.bottom * 0.9) });
                    if !broken && !dead && pos.is_none() { order = Some((pat, down_out)); }
                }
            }
        }
    }
    if let Some(o) = &pos { out.push(mk(o, to, x.c[to], "open", true)); }
    Some(out)
}

/// The two setups of ch.20 on a double bottom: after the throwback, and before it.
fn after_bottom(k: Kind, x: &Ctx, from: usize, to: usize, g: &dyn Fn(&str, f64) -> f64) -> Vec<Trade> {
    let tb = k == Kind::Throwback;
    let (confirm, tall, day4) = (g("confirm", 3.).round() as u8, g("tall", 0.) >= 0.5, g("day4", 0.) >= 0.5);
    let day = |i: usize| crate::books::cbpst::day_number(&x.r[i].date);
    let w = 5usize;
    let (mut hs, mut ls): (Vec<usize>, Vec<usize>) = (vec![], vec![]);
    let mut armed: Option<Pat> = None; // double bottom not yet broken out
    let mut out_of: Option<(usize, Pat, usize, bool)> = None; // breakout bar, pattern, lowest bar since, returned to the breakout price
    let mut next_open: Option<f64> = None; // stop
    let mut pos: Option<Open> = None;
    let mut out: Vec<Trade> = Vec::new();
    let mk = |o: &Open, t: usize, tpx: f64, why: &str, open: bool| Trade { dir: 1., legs: vec![Leg { i: o.e, px: o.px, w: 1.0 }], exit_i: t, exit_px: tpx, reason: why.into(), entry_kind: if tb && confirm != 2 { "open" } else { "stop" }, signal_i: t, open, exits: vec![] };
    for t in from..=to {
        let mut enter: Option<(f64, f64)> = None; // fill, stop
        if let Some(o) = &pos {
            let hit = if x.o[t] <= o.stop { Some((x.o[t], "stop")) } else if x.o[t] >= o.tgt { Some((x.o[t], "target")) } else if x.l[t] <= o.stop { Some((o.stop, "stop")) }
                else if x.h[t] >= o.tgt { Some((o.tgt, "target")) } else if day4 && t >= o.e + 3 { Some((x.c[t], "day four")) } else { None };
            if let Some((px, why)) = hit { out.push(mk(o, t, px, why, false)); pos = None; }
        } else if let Some(stop) = next_open.take() {
            if x.o[t] > stop { enter = Some((x.o[t], stop)); }
        } else if tb && confirm == 2 {
            if let Some((brk, _, low, true)) = out_of {
                if let Some(&m) = hs.last().filter(|&&m| m >= brk) {
                    let level = x.h[m] + PENNY;
                    if x.h[t] >= level { enter = Some((x.o[t].max(level), x.l[low] - PENNY)); out_of = None; }
                }
            }
        } else if !tb {
            if let Some(pat) = armed {
                let level = pat.level(t);
                if x.h[t] >= level {
                    armed = None;
                    if t >= 4 && (t - 3..t).all(|i| x.c[i] > x.c[i - 1]) { enter = Some((x.o[t].max(level), x.l[t - 1] - PENNY)); }
                }
            }
        }
        if let Some((fill, stop)) = enter {
            let o = Open { e: t, px: fill, stop, tgt: if tb { fill * 1.1 } else { f64::MAX }, pat: NONE };
            if x.l[t] <= stop { out.push(mk(&o, t, stop, "stop", false)); }
            else if x.h[t] >= o.tgt { out.push(mk(&o, t, o.tgt, "target", false)); }
            else { pos = Some(o); }
        }
        // the pre-throwback stop moves at the close, for the next bar
        if let Some(o) = pos.as_mut().filter(|_| !tb) {
            o.stop = o.stop.max(x.l[t] - PENNY);
            if tall && t >= 20 && x.h[t] - x.l[t] >= 2. * (t - 20..t).map(|i| x.h[i] - x.l[i]).sum::<f64>() / 20. { o.stop = o.stop.max((x.h[t] + x.l[t]) / 2. - PENNY); }
        }
        if armed.is_some_and(|pat| x.c[t] < pat.bottom) { armed = None; }
        if let Some((brk, pat, low, returned)) = out_of.as_mut() {
            if x.l[t] < x.l[*low] || *low == *brk { *low = t; }
            *returned |= x.l[t] <= pat.top && day(t) - day(*brk) <= 30;
            if x.c[t] < pat.bottom || (!*returned && day(t) - day(*brk) > 30) { out_of = None; }
            else if *returned && confirm != 2 {
                let level = if confirm == 1 { pat.top } else { (*brk..=*low).map(|i| x.h[i]).fold(f64::MIN, f64::max) };
                if x.c[t] > level && (confirm != 1 || x.c[t - 1] <= pat.top) { if pos.is_none() { next_open = Some(x.l[*low] - PENNY); } out_of = None; }
            }
        }
        if tb { if let Some(pat) = armed { if x.c[t] > pat.top { out_of = Some((t, pat, t, false)); armed = None; } } }
        if t >= from + 2 * w {
            let m = t - w;
            let low = (m - w..m).all(|i| x.l[i] > x.l[m]) && (m + 1..=t).all(|i| x.l[i] >= x.l[m]);
            if (m - w..m).all(|i| x.h[i] < x.h[m]) && (m + 1..=t).all(|i| x.h[i] <= x.h[m]) { hs.push(m); }
            if low {
                ls.push(m);
                if let Some(pat) = detect(Kind::Double, x, &hs, &ls) {
                    let broken = (pat.i..=t).any(|i| x.c[i] < pat.bottom || if tb { x.c[i] > pat.top } else { x.h[i] >= pat.level(i) });
                    if !broken && pos.is_none() { armed = Some(pat); }
                }
            }
        }
    }
    if let Some(o) = &pos { out.push(mk(o, to, x.c[to], "open", true)); }
    out
}

/// PDF p.263: the triangle is found on monthly bars with log-scale lines, the buy stop fills on daily bars, exits are read at month ends.
fn monthly(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    const W: usize = 5;
    let (mut h, mut l, mut c): (Vec<f64>, Vec<f64>, Vec<f64>) = (vec![], vec![], vec![]);
    let (mut hs, mut ls): (Vec<usize>, Vec<usize>) = (vec![], vec![]);
    let mut pat: Option<(Line, Line, f64)> = None; // top line, bottom line (both in logs), lowest low
    let mut pos: Option<(usize, f64, Line, f64)> = None; // entry bar, price, rising line, highest high
    let mut sell: Option<&str> = None;
    let mut out = Vec::new();
    let mk = |e: usize, px: f64, sig: usize, t: usize, tpx: f64, why: &str, open: bool| Trade { dir: 1., legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: t, exit_px: tpx, reason: why.into(), entry_kind: "stop", signal_i: sig, open, exits: vec![] };
    let mut new_month = true;
    for t in from..=to {
        let m = if new_month { h.len() } else { h.len() - 1 };
        if let Some((e, px, _, peak)) = pos {
            let floor = if peak >= 2. * px { 2. * px } else { f64::MIN }; // placed once the money has doubled
            let hit = if let Some(why) = sell.take() { Some((x.o[t], why)) } else if x.l[t] <= floor { Some((x.o[t].min(floor), "stop at double")) } else { None };
            if let Some((tpx, why)) = hit { out.push(mk(e, px, if why == "stop at double" { t } else { t - 1 }, t, tpx, why, false)); pos = None; }
        } else if let Some((top, rise, _)) = pat {
            let level = top.at(m).exp() + PENNY;
            if x.h[t] >= level { pos = Some((t, x.o[t].max(level), rise, x.h[t])); pat = None; }
        }
        if new_month { h.push(x.h[t]); l.push(x.l[t]); c.push(x.c[t]); }
        else { h[m] = h[m].max(x.h[t]); l[m] = l[m].min(x.l[t]); c[m] = x.c[t]; }
        if let Some(p) = pos.as_mut() { p.3 = p.3.max(x.h[t]); }
        // the month is over when the next bar is in another one
        new_month = t < to && x.r[t + 1].date[..7] != x.r[t].date[..7];
        if !new_month { continue; }
        if let Some((_, px, rise, peak)) = pos {
            sell = if c[m] < rise.at(m).exp() { Some("close below the rising line") } else if c[m] <= 0.8 * peak { Some("20% under the peak") } else if c[m] < 0.8 * px { Some("20% under cost") } else { None };
        }
        if pat.is_some_and(|(top, rise, bottom)| c[m] < bottom || rise.at(m + 1) >= top.at(m + 1)) { pat = None; }
        if m < 2 * W { continue; }
        let k = m - W;
        let low = (k - W..k).all(|i| l[i] > l[k]) && (k + 1..=m).all(|i| l[i] >= l[k]);
        let high = (k - W..k).all(|i| h[i] < h[k]) && (k + 1..=m).all(|i| h[i] <= h[k]);
        if low { ls.push(k); }
        if high { hs.push(k); }
        if !(low || high) || pos.is_some() { continue; }
        let ([.., h1, h2], [.., l1, l2]) = (hs.as_slice(), ls.as_slice()) else { continue };
        let (h1, h2, l1, l2) = (*h1, *h2, *l1, *l2);
        let alternate = (h1 < l1 && l1 < h2 && h2 < l2) || (l1 < h1 && h1 < l2 && l2 < h2);
        if !alternate || h[h2] * (1. + FLAT) >= h[h1] || l[l2] <= l[l1] * (1. + FLAT) { continue; }
        let top = Line::through(h1, h[h1].ln(), h2, h[h2].ln());
        let rise = Line::through(l1, l[l1].ln(), l2, l[l2].ln());
        let bottom = l[h1.min(l1)..=h2.max(l2)].iter().copied().fold(f64::MAX, f64::min);
        let gone = (h2..=m).any(|i| h[i] >= top.at(i).exp() + PENNY || c[i] < bottom) || rise.at(m + 1) >= top.at(m + 1);
        if !gone { pat = Some((top, rise, bottom)); }
    }
    if let Some((e, px, _, _)) = pos { out.push(mk(e, px, to, to, x.c[to], "open", true)); }
    out
}

#[derive(Clone, Copy)]
struct Line { i: usize, v: f64, slope: f64 }
impl Line {
    fn through(a: usize, va: f64, b: usize, vb: f64) -> Line { Line { i: b, v: vb, slope: (vb - va) / (b - a) as f64 } }
    fn at(&self, k: usize) -> f64 { self.v + self.slope * (k as f64 - self.i as f64) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn a_double_bottom_fills_the_buy_stop_and_the_target_sells() {
        // fall from 30 to a first valley at 20 (bar 20), rise to 24, second valley 20.4 (bar 40), then break out through 24.01 and rally past +10%
        let mut c: Vec<f64> = (0..21).map(|i| 30. - 0.5 * i as f64).collect();
        for i in 1..=10 { c.push(20. + 0.4 * i as f64); }                       // bars 21..30 up to 24
        for i in 1..=10 { c.push(24. - 0.36 * i as f64); }                      // bars 31..40 down to 20.4
        for i in 1..=8 { c.push(20.4 + 0.5 * i as f64); }                       // bars 41..48 up to 24.4
        for i in 1..=8 { c.push(24.4 + 0.8 * i as f64); }                       // bars 49..56 on to 30.8
        let r: Vec<Row> = c.iter().enumerate().map(|(i, v)| Row { ticker: "basket:us_sp500:XYZ".into(), date: format!("2000-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: *v, high: *v + 0.1, low: *v - 0.1, close: *v, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().all(|t| t.signal_i == t.exit_i), "signal_i is the exit bar");
        assert_eq!(t.len(), 1, "{:?}", t.iter().map(|t| (t.legs[0].i, t.legs[0].px, t.exit_i, t.exit_px, t.reason.clone())).collect::<Vec<_>>());
        assert!(t[0].reason == "target" && t[0].legs[0].px > 24.0 && (t[0].exit_px / t[0].legs[0].px - 1.1).abs() < 1e-9);
    }

    fn path(points: &[f64]) -> Vec<Row> {
        let mut c = vec![points[0]];
        for w in points.windows(2) { for i in 1..=10 { c.push(w[0] + (w[1] - w[0]) * i as f64 / 10.); } }
        c.iter().enumerate().map(|(i, v)| Row { ticker: "basket:us_sp500:XYZ".into(), date: format!("2000-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: *v, high: *v + 0.1, low: *v - 0.1, close: *v, volume: None }).collect()
    }
    fn first(id: &str, points: &[f64]) -> Option<f64> {
        let r = path(points);
        run(id, &Ctx::new(&r, &r, &[]), 0, r.len() - 1, &Params::new()).unwrap().first().map(|t| (t.legs[0].px * 100.).round() / 100.)
    }
    #[test]
    fn valleys_exactly_five_percent_apart_still_count() {
        // valleys 9.9 + 0.1 = 10.00 and 10.50 (lows are close - 0.1)
        assert!(first("vgcp_double_bottom", &[20., 15., 10.1, 12., 10.6, 11., 14.]).is_some());
    }
    #[test]
    fn each_line_pattern_buys_its_own_breakout() {
        // rise, then high 30 / low / high / low, then break out (open = close here, so the breakout bar gaps over 30.11 and fills at its open)
        assert_eq!(first("vgcp_rectangle", &[20., 30., 25., 30., 25., 33.]), Some(30.6));
        assert_eq!(first("vgcp_rect_prethrowback", &[20., 30., 25., 30., 25., 33.]), Some(30.6));
        assert_eq!(first("vgcp_asc_triangle", &[20., 30., 24., 30., 27., 33.]), Some(30.6));
        assert!(first("vgcp_desc_triangle", &[20., 30., 25., 28., 25., 26., 33.]).is_some_and(|v| v < 28.0));
        assert!(first("vgcp_sym_triangle", &[20., 30., 24., 28., 26., 26.2, 33.]).is_some_and(|v| v < 28.0));
        assert_eq!(first("vgcp_rectangle", &[20., 30., 24., 30., 27., 33.]), None);
    }
    #[test]
    fn triple_bottom_ugly_double_bottom_and_busted_breakout() {
        assert_eq!(first("vgcp_triple_bottom", &[35., 30., 25., 29., 25., 28., 25., 33.]), Some(29.8));
        assert!(first("vgcp_ugly_double_bottom", &[35., 25., 20., 24., 22., 23., 28.]).is_some_and(|v| v > 24.1));
        // the rectangle breaks down under 10 percent, then closes above its top
        assert!(first("vgcp_busted_down", &[20., 30., 25., 30., 25., 30., 24., 33.]).is_some_and(|v| v > 30.1));
        assert_eq!(first("vgcp_busted_down", &[20., 30., 25., 30., 25., 30., 20., 33.]), None);
    }
    #[test]
    fn sell_options_change_only_the_exit() {
        for id in ["vgcp_busted_down", "vgcp_ugly_double_bottom"] { assert!(params(id).unwrap().iter().all(|d| d.key != "skip5")); }
        let go = |id: &str, pts: &[f64], key: &str, v: f64| {
            let r = path(pts);
            let p: Params = [(key.to_string(), v), ("target".to_string(), 0.)].into_iter().collect();
            run(id, &Ctx::new(&r, &r, &[]), 0, r.len() - 1, &p).unwrap().first().map(|t| { assert_eq!(t.signal_i, if t.reason == "triangle apex" { t.exit_i } else { t.exit_i - 1 }, "{}", t.reason); (t.exit_i, t.reason.clone()) }).unwrap_or_else(|| panic!("no trade: {id} {key}"))
        };
        // a 3.0 jump in one bar after the entry
        assert_eq!(go("vgcp_rectangle", &[20., 30., 25., 30., 25., 33., 63., 62.], "jump", 5.).1, "one-day jump");
        // after the breakout a second rectangle forms higher up and breaks down, above the first pattern's stop
        assert_eq!(go("vgcp_rectangle", &[20., 30., 25., 30., 25., 33., 40., 35., 40., 35., 37., 30.], "downbreak", 1.).1, "later pattern broke down");
        assert_eq!(go("vgcp_sym_triangle", &[20., 30., 24., 28., 26., 26.2, 33., 34., 35.], "apex", 1.).1, "triangle apex");
        assert_eq!(go("vgcp_asc_triangle", &[20., 30., 24., 30., 27., 33., 36., 39., 28.], "trendsell", 1.).1, "close below the rising line");
    }
    #[test]
    fn the_monthly_triangle_buys_the_breakout_and_sells_after_a_monthly_close() {
        let mut r = path(&[20., 30., 24., 28., 25., 26.2, 33., 45., 20.]);
        for (i, row) in r.iter_mut().enumerate() { row.date = format!("{:04}-{:02}-01", 2000 + i / 12, 1 + i % 12); }
        let t = run("vgcp_monthly_sym_triangle", &Ctx::new(&r, &r, &[]), 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() == 1 && t[0].legs[0].px < 28. && !t[0].open && t[0].signal_i + 1 == t[0].exit_i && t[0].exit_px > t[0].legs[0].px, "{:?}", t.iter().map(|t| (t.legs[0].px, t.exit_px, t.reason.clone())).collect::<Vec<_>>());
    }
    #[test]
    fn double_bottom_before_and_after_the_throwback() {
        // breakout through 24.1, up to 26, back to 23.9, then up
        let p = [35., 30., 20., 24., 20.4, 26., 23.9, 30.];
        let trade = |confirm: f64| { let r = path(&p); let q: Params = [("confirm".to_string(), confirm)].into_iter().collect(); run("vgcp_throwback", &Ctx::new(&r, &r, &[]), 0, r.len() - 1, &q).unwrap().first().unwrap_or_else(|| panic!("no trade: confirm {confirm}")).clone() };
        for c in [1., 2., 3.] { let t = trade(c); assert_eq!(t.signal_i, t.exit_i); }
        let entry = |c: f64| trade(c).legs[0].px;
        assert!(entry(1.) < 25.5 && entry(2.) > entry(1.) && entry(3.) > entry(2.), "{} {} {}", entry(1.), entry(2.), entry(3.));
        assert!(first("vgcp_double_bottom_prethrowback", &[35., 30., 20., 24., 20.4, 26.]).is_some());
        // no three higher closes before the breakout: no trade
        assert_eq!(first("vgcp_double_bottom_prethrowback", &[35., 30., 20., 24., 20.4, 22., 21.5, 30.]), None);
    }
}
