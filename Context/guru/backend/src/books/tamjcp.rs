//! Fred Tam, "Investing in KLSE Stocks and Futures with Japanese Candlestick Charting Techniques": the named patterns,
//! one card per pattern, on the engine of tamjc_engulf_ma24 (R4 #1047, lane K1). Page numbers are pdf pages.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::msws::sma;
use super::tselhs::Book;

const NOTE: &str = "[Declared readings, shared by all Tam pattern cards; at most 4 per card] (1) A long candle has a range above, a short one below, the average range of the 10 candles before it (p.29-30). (2) 'Same price', 'no shadow' and 'mid-range' allow 10 percent of the candle's range. (3) The 'trend in progress' rule is the 24-day average of closes, as in tamjc_engulf_ma24 (p.200, p.223): buy only above it, sell only below it. (4) Exit: the printed stop, or the close back across the average (p.200). The confirmation is the close of the candle right after the pattern; a later confirmation is not taken. One position at a time. The book shows charts only and trades the KLSE (not held).";

/// (id, name, family name, entry rule, stop rule)
const CARDS: &[(&str, &str, &str, &str, &str)] = &[
    ("tamjc_gravestone", "Gravestone doji, confirmed by the next close", "Gravestone doji",
        "E|\"Sell if confirmation candle #3 closes below lowest of candles 1 and 2.\" (p.51); \"Buy if confirmation candle # 3 closes above high of candles 1 and 2.\" (p.53)",
        "X|\"place buy-stop above the highest of candles 1, 2 and 3\" (p.51); \"place sell-stop below the lowest of candles 1, 2 and 3\" (p.53)"),
    ("tamjc_longleg", "Long-legged doji, confirmed by the next close", "Long-legged doji",
        "E|\"Sell if confirmation candle # 3 closes below the low of candle 2.\" (p.55); \"Buy if confirmation candle # 3 closes above high of candle 2.\" (p.56)",
        "X|\"place buy-stop above the highest of candles 1, 2 and 3\" (p.55); \"place sell-stop below the lowest of candles 1, 2 and 3\" (p.56)"),
    ("tamjc_dragonfly", "Dragonfly doji, confirmed by the next close", "Dragonfly doji",
        "E|\"Sell if confirmation candle # 3 closes below the low of candles 1 and 2.\" (p.57); \"Buy if confirmation candle # 3 closes above highest high of candles 1 and 2.\" (p.60)",
        "X|\"place buy-stop above the highest of candles 1, 2 and 3\" (p.57); \"place sell-stop below the lowest of candles 1,2 and 3\" (p.60)"),
    ("tamjc_smalldoji", "Small doji, confirmed by the next close", "Small doji",
        "E|Small doji: open and close equal in a smaller than average range, at mid-range; \"wait for confirmation\" (p.61). Confirmation as for the other doji: close beyond candles 1 and 2",
        "X|Stop beyond candles 1, 2 and 3, as for the other doji (p.51-60)"),
    ("tamjc_spinningtop", "Spinning top reversal, confirmed beyond both candles", "Spinning top",
        "E|\"Candle 3 must close below candle 2 (spinning top) and candle 1 to generate a sell signal.\" (p.73; mirror for the buy)",
        "X|Stop beyond the three candles (the stop printed for the pages' other single-candle patterns)"),
    ("tamjc_hammer", "Hammer, confirmed by the next close (buy)", "Hammer",
        "E|Lower shadow at least twice the small real body, no or very short upper shadow (p.74). \"Buy if confirmation candle #3 closes above the highest high of candles 1 and 2.\" (p.75)",
        "X|\"place sell-stop below the lowest low of candles 1,2 and 3\" (p.75)"),
    ("tamjc_hangingman", "Hanging man, confirmed by the next close (sell)", "Hanging man",
        "E|Lower shadow at least twice the small real body, no or very short upper shadow (p.76). \"Sell if confirmation candle #3 closes below the lowest low of candles 1 and 2.\" (p.76)",
        "X|\"place buy-stop above the highest high of candles 1, 2 and 3\" (p.76)"),
    ("tamjc_invhammer", "Inverted hammer and shooting star, confirmed by the next close", "Inverted hammer / shooting star",
        "E|Upper shadow at least twice the small real body, no or very short lower shadow (p.77, 79). \"Buy if confirmation candle #3 closes above the highest high of candles 1 and 2.\" (p.77); the shooting star sells below their lowest low (p.79)",
        "X|\"place sell-stop below the lowest low of candles 1, 2 and 3\" (p.77); buy-stop above their highest high (p.79)"),
    ("tamjc_doji", "Doji after a long candle (doji bottom / doji top), confirmed", "Doji bottom and top",
        "E|A long black day followed by a doji (p.81), or a long white one (p.82). \"Buy if confirmation candle #3 closes above the highest high of candles 1 and 2.\" (p.81; mirror p.82)",
        "X|\"place sell-stop below the lowest low of candles 1, 2 and 3\" (p.81; mirror p.82)"),
];

pub fn has(id: &str) -> bool { CARDS.iter().any(|c| c.0 == id) }

pub fn catalogue() -> Vec<StrategyDef> {
    CARDS.iter().map(|&(id, name, _, entry, stop)| StrategyDef { id, name, group: "Ch.3 Single candles \u{b7} Ch.4 Reversal patterns", session: 0, dir: match id { "tamjc_hammer" => "Long", "tamjc_hangingman" => "Short", _ => "Long/Short" },
        status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "tamjc", claim: None, notes: NOTE,
        rules: Box::leak(Box::new([entry, stop, "F|Trend: close above / below the 24-day average (p.200, p.223)"])) }).collect()
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { CARDS.iter().find(|c| c.0 == id).map(|c| ("tamjc", "Tam candlestick patterns", c.2)) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    has(id).then(|| vec![ParamDef { key: "n", label: "Trend average (days; 24, p.223)", def: 24., min: 5., max: 100., step: 1. }, crate::connors::fill_param()])
}

/// One candle's measures against the average range of the 10 candles before it.
struct K { o: f64, h: f64, l: f64, c: f64, avg: f64 }
impl K {
    fn at(x: &Ctx, i: usize) -> K {
        let from = i.saturating_sub(10);
        let avg = if i >= 10 { (from..i).map(|j| x.h[j] - x.l[j]).sum::<f64>() / 10.0 } else { f64::NAN };
        K { o: x.o[i], h: x.h[i], l: x.l[i], c: x.c[i], avg }
    }
    fn range(&self) -> f64 { self.h - self.l }
    fn body(&self) -> f64 { (self.c - self.o).abs() }
    fn upper(&self) -> f64 { self.h - self.o.max(self.c) }
    fn lower(&self) -> f64 { self.o.min(self.c) - self.l }
    fn tol(&self) -> f64 { 0.1 * self.range() }
    fn long(&self) -> bool { self.range() > self.avg }
    fn short(&self) -> bool { self.range() < self.avg }
    fn doji(&self) -> bool { self.range() > 0.0 && self.body() <= self.tol() }
    fn mid(&self) -> bool { ((self.o + self.c) / 2.0 - (self.h + self.l) / 2.0).abs() <= self.tol() }
}

/// (buy level the close must exceed, sell level it must break) of the confirmation candle `i`, for the pattern ending on `i - 1`.
fn setup(id: &str, x: &Ctx, i: usize) -> (Option<f64>, Option<f64>) {
    let (a, b) = (K::at(x, i - 2), K::at(x, i - 1));
    let hi = Some(a.h.max(b.h));
    let lo = Some(a.l.min(b.l));
    let both = |yes: bool| if yes { (hi, lo) } else { (None, None) };
    let hammer = b.range() > 0.0 && !b.doji() && b.lower() >= 2.0 * b.body() && b.upper() <= b.tol();
    let inverted = b.range() > 0.0 && !b.doji() && b.upper() >= 2.0 * b.body() && b.lower() <= b.tol();
    match id {
        "tamjc_gravestone" => both(b.doji() && b.lower() <= b.tol()),
        "tamjc_longleg" => if b.doji() && b.long() && b.mid() { (Some(b.h), Some(b.l)) } else { (None, None) },
        "tamjc_dragonfly" => both(b.doji() && b.upper() <= b.tol() && b.range() >= b.avg),
        "tamjc_smalldoji" => both(b.doji() && b.short() && b.mid()),
        "tamjc_spinningtop" => both(b.short() && !b.doji() && b.body() < b.upper() + b.lower()),
        "tamjc_hammer" => (hammer.then_some(a.h.max(b.h)), None),
        "tamjc_hangingman" => (None, hammer.then_some(a.l.min(b.l))),
        "tamjc_invhammer" => both(inverted),
        "tamjc_doji" => {
            let d = b.doji() && a.long() && !a.doji();
            (if d && a.c < a.o { hi } else { None }, if d && a.c > a.o { lo } else { None })
        }
        _ => (None, None),
    }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !has(id) || from >= to || to >= x.r.len() { return None; }
    let n = p.get("n").copied().unwrap_or(24.).max(2.) as usize;
    let m = sma(&x.c, n);
    let mut pos = Book::new();
    let mut stop = f64::NAN;
    let close_fill = crate::connors::at_close(p);
    let fill = |i: usize| if close_fill { Some((i, x.c[i], "close")) } else { crate::connors::next_real(x, i, to).map(|j| (j, x.o[j], "open")) };
    let mut held_from = 0usize;
    for i in from.max(2)..=to {
        if !m[i].is_finite() { continue; }
        let s = pos.side();
        if s != 0. && i >= held_from {
            let (o, h, l) = (x.o[i], x.h[i], x.l[i]);
            if s > 0. && l <= stop { pos.exit(i, o.min(stop), "stop"); }
            else if s < 0. && h >= stop { pos.exit(i, o.max(stop), "stop"); }
            else if (s > 0. && x.c[i] < m[i]) || (s < 0. && x.c[i] > m[i]) { if let Some((j, px, _)) = fill(i) { pos.exit(j, px, "trend turned"); } }
        }
        if pos.side() != 0. { continue; }
        let (up, dn) = setup(id, x, i);
        // the stop lies beyond candles 1, 2 and the confirmation candle
        if up.is_some_and(|v| x.c[i] > v) && x.c[i] > m[i] {
            if let Some((j, px, k)) = fill(i) { pos.enter(1., j, px, k); stop = x.l[i - 2].min(x.l[i - 1]).min(x.l[i]); held_from = j.max(i + 1); }
        } else if dn.is_some_and(|v| x.c[i] < v) && x.c[i] < m[i] {
            if let Some((j, px, k)) = fill(i) { pos.enter(-1., j, px, k); stop = x.h[i - 2].max(x.h[i - 1]).max(x.h[i]); held_from = j.max(i + 1); }
        }
    }
    Some(pos.done(to, x.c[to]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn bar(i: usize, o: f64, h: f64, l: f64, c: f64) -> Row { Row { ticker: "T".into(), date: format!("2000-{:02}-{:02}", i / 28 + 1, i % 28 + 1), open: o, high: h, low: l, close: c, volume: None } }
    #[test]
    fn hammer_confirmed() {
        let mut r: Vec<Row> = (0..30).map(|i| bar(i, 100., 100.5, 99.5, 100.)).collect();
        r.push(bar(30, 101., 101.2, 100.2, 100.4)); // candle 1
        r.push(bar(31, 100.6, 101., 98., 101.));    // hammer: shadow 2.6, body 0.4, no upper shadow
        r.push(bar(32, 101., 102.5, 100.8, 102.));  // closes above 101.2 and the average
        r.push(bar(33, 102., 102.6, 101.8, 102.4));
        let x = Ctx::new(&r, &r, &[]);
        let t = run("tamjc_hammer", &x, 0, r.len() - 1, &Params::from([("fill".to_string(), 1.)])).unwrap();
        assert_eq!((t.len(), t[0].dir, t[0].legs[0].i, t[0].open), (1, 1., 32, true));
        assert!(run("tamjc_hangingman", &x, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
        for c in CARDS { assert!(run(c.0, &x, 0, r.len() - 1, &Params::new()).is_some(), "{}", c.0); }
    }
}
