//! Lane K4 (18 Dec 2026, D016277): Alex Nekritin and Walter Peters, Naked Forex (Wiley 2012), Chapter 6 'The Big Shadow' (the rules list, the stop loss and entering the trade, pdf pp.108-120) with the three-bar exit of Chapter 11
//! (pdf p.204-206). Book id `nkfx`. Daily bars on indices, ETFs and stocks (declared application of a forex method, R4 #340/#381). HELD: more than four counted labelled choices (R4 #339, #484).
//! Independent reference authors/catalog-1214/k4/nkfx_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;

pub const BOOK: &str = "nkfx";
pub const ID: &str = "nkfx_big_shadow";
pub const POLICY_KIND: (&str, &[&str]) = ("index_etf_or_stock", &["index", "etf", "individual_stock"]);
pub const POLICY_BASIS: &str = "Nekritin and Peters, Naked Forex ch.6 and ch.11: the big shadow on forex charts of any time frame; run on daily bars of indices, index ETFs and stocks as a declared application (R4 #340/#381), UNVERIFIED";

const NOTE: &str = "[HELD: 6 counted labelled choices (R4 #339, #484) + declared adaptation (R4 #340/#381)] The book prints (ch.6 'The Rules'): a big shadow is a two-candlestick formation whose second candle has a higher high and a lower low than the previous one; it prints on a zone at an extreme high or low; a bearish one closes near the low, a bullish one near the high; its range is wider than the nearby candlesticks; the stop is 'a few pips' below the low of a bullish big shadow (above the high of a bearish one); the entry is a buy stop 'a few pips above the high' of a bullish big shadow (a sell stop a few pips below the low of a bearish one); the best ones have room to the left. Chapter 11 offers the three-bar exit: once three candles have printed after the setup the stop trails 'below the lowest low of the previous three candlesticks' (buy; the highest high for sell). Counted choices: (1) the zone, which the book draws by eye, is replaced by an extreme: the big shadow's low is lower than the low of each of the previous 7 candles (bullish; the high for bearish), the book's 'at least seven candlesticks' without a print; (2) the book's 'optimal characteristics' (an extreme of seven candles, a range greater than the previous 10 candlesticks) are applied as required filters, the range test against every one of the previous 10; (3) 'near the high / low' is the close in the top (bottom) quarter of the big shadow's range; (4) 'a few pips' is 3 ticks of the market (the pip does not exist on these markets); (5) the order works for the next bar only; (6) the three-bar trail starts at the close of the third bar after the setup bar and moves only in the trade's favour. Not counted (R4 #404/#240): a bar that gaps through an order or the stop fills at its open; a bar that fills the entry and reaches the stop is stopped. HELD: more than four counted, so no result is shown.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Naked Forex big shadow: outside candle closing near its extreme at a 7-bar extreme, buy/sell stop beyond it, stop beyond the candle, three-bar trailing exit", group: "Naked Forex",
        session: 0, dir: "Long/Short", status: Status::NotTestable("Withheld (R4 #339 / #484): six counted labelled choices (the zone replaced by a 7-bar extreme, the optimal characteristics applied as filters, the near-the-extreme quarter, a few pips as three ticks, the one-bar order, the three-bar trail start)"),
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|big shadow: higher high and lower low than the previous candle, close near the extreme, wider than the nearby candles, at an extreme (ch.6 The Rules)",
            "E|buy stop a few pips above the high of a bullish big shadow (sell stop a few pips below the low of a bearish one) (ch.6 Entering the Trade)",
            "X|stop a few pips beyond the big shadow; three-bar trailing exit under the lowest low of the previous three candles (ch.6, ch.11)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((ID, "Naked Forex big shadow", "Naked Forex")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![ParamDef { key: "ext", label: "Extreme: no print at this level for this many candles (printed 7; the book's zone is drawn by eye)", def: 7., min: 5., max: 30., step: 1. }, ParamDef { key: "buf", label: "A few pips, in ticks", def: 3., min: 1., max: 10., step: 1. }])
}

/// +1 bullish big shadow, -1 bearish, 0 none, at the close of bar k.
fn signal(x: &Ctx, k: usize, ext: usize) -> i32 {
    if k < ext.max(10) + 1 { return 0; }
    let (h, l, c, ph, pl) = (x.h[k], x.l[k], x.c[k], x.h[k - 1], x.l[k - 1]);
    if !(h > ph && l < pl) { return 0; }
    let range = h - l;
    let widest = (1..=10).map(|i| x.h[k - i] - x.l[k - i]).fold(f64::MIN, f64::max);
    if range <= widest || range <= 0.0 { return 0; }
    let lo = x.l[k - ext..k].iter().cloned().fold(f64::MAX, f64::min);
    let hi = x.h[k - ext..k].iter().cloned().fold(f64::MIN, f64::max);
    if c >= h - 0.25 * range && l <= lo { return 1; }
    if c <= l + 0.25 * range && h >= hi { return -1; }
    0
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || to >= x.c.len() || from > to { return None; }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (ext, nb) = (g("ext").round() as usize, g("buf").round());
    let buf = nb * x.market_tick();
    let mut out = vec![];
    let mut pos: Option<(f64, usize, f64, f64, usize)> = None; // dir, entry bar, price, stop, setup bar
    let mut pend: Option<(i32, f64, f64, usize)> = None; // dir, level, stop, setup bar
    for k in from..=to {
        if let Some((s, lvl, stop, sb)) = pend.take() {
            if pos.is_none() {
                let hit = if s > 0 { x.h[k] >= lvl } else { x.l[k] <= lvl };
                if hit {
                    let ep = if s > 0 { x.o[k].max(lvl) } else { x.o[k].min(lvl) };
                    if (s > 0 && ep > stop) || (s < 0 && ep < stop) { pos = Some((s as f64, k, ep, stop, sb)); }
                }
            }
        }
        if let Some((d, ei, ep, stop, sb)) = pos {
            let hit = if d > 0.0 { x.l[k] <= stop } else { x.h[k] >= stop };
            if hit {
                let px = if d > 0.0 { x.o[k].min(stop) } else { x.o[k].max(stop) };
                out.push(day_trade(d, ei, ep, k, px, "stop", "stop", false)); pos = None;
            } else {
                let mut ns = stop;
                if k >= sb + 3 {
                    if d > 0.0 { ns = ns.max(x.l[k - 2..=k].iter().cloned().fold(f64::MAX, f64::min) - x.dollars(k, buf)); }
                    else { ns = ns.min(x.h[k - 2..=k].iter().cloned().fold(f64::MIN, f64::max) + x.dollars(k, buf)); }
                }
                pos = Some((d, ei, ep, ns, sb));
            }
        }
        if k == to { break; }
        let s = signal(x, k, ext);
        if s != 0 && pos.is_none() {
            pend = Some(if s > 0 { (s, x.h[k] + x.dollars(k, buf), x.l[k] - x.dollars(k, buf), k) } else { (s, x.l[k] - x.dollars(k, buf), x.h[k] + x.dollars(k, buf), k) });
        }
    }
    if let Some((d, ei, ep, _, _)) = pos { out.push(day_trade(d, ei, ep, to, x.c[to], "open at the end of the data", "stop", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(b: &[(f64, f64, f64, f64)]) -> Vec<Row> {
        b.iter().enumerate().map(|(i, &(o, h, l, c))| Row { ticker: "T".into(), date: format!("20{:02}-{:02}-{:02}", 10 + i / 360, (i / 28) % 12 + 1, i % 28 + 1), open: o, high: h, low: l, close: c, volume: None }).collect()
    }
    #[test]
    fn a_bullish_big_shadow_needs_every_condition_and_a_flat_market_has_no_signal() {
        let mut b: Vec<(f64, f64, f64, f64)> = (0..40).map(|i| { let p = 100.0 - 0.2 * i as f64; (p, p + 0.5, p - 0.5, p - 0.1) }).collect();
        // bar 39: outside the previous bar, new 7-bar low, wider than every one of the previous 10 candles (range 1.0), closes in the top quarter
        let p = 100.0 - 0.2 * 39.0;
        b[39] = (p - 0.3, p + 1.0, p - 2.0, p + 0.8);
        let r = rows(&b);
        let x = Ctx::new(&r, &r, &[]);
        assert_eq!(signal(&x, 39, 7), 1);
        let mut c = b.clone(); c[39].3 = p - 0.5; // closes in the lower half
        let r2 = rows(&c); let x2 = Ctx::new(&r2, &r2, &[]);
        assert_eq!(signal(&x2, 39, 7), 0);
        let mut d = b.clone(); for i in 34..38 { d[i].1 += 4.0; } // the nearby candles are wider (mean range 3.7 > 3.0)
        let r3 = rows(&d); let x3 = Ctx::new(&r3, &r3, &[]);
        assert_eq!(signal(&x3, 39, 7), 0);
        // beats the mean of the previous 10 ranges (1.25) but not the widest of them (3.5): the printed "greater than the previous 10 candlesticks" needs the widest
        let mut e = b.clone(); e[30].1 += 2.5;
        let r4 = rows(&e); let x4 = Ctx::new(&r4, &r4, &[]);
        assert_eq!(signal(&x4, 39, 7), 0);
        let f: Vec<(f64, f64, f64, f64)> = (0..200).map(|i| { let q = 100.0 + (i % 2) as f64; (q, q + 1.0, q - 1.0, q) }).collect();
        let rf = rows(&f); let xf = Ctx::new(&rf, &rf, &[]);
        assert!(run(ID, &xf, 0, 199, &Params::new()).unwrap().is_empty());
    }
    /// K4_CSV=<csv> K4_T=<ticker> K4_DUMP=<out>: trades on one ticker, for authors/catalog-1214/k4/nkfx_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(csv), Ok(tk), Ok(out)) = (std::env::var("K4_CSV"), std::env::var("K4_T"), std::env::var("K4_DUMP")) else { return };
        let mut r: Vec<Row> = Vec::new();
        for l in std::fs::read_to_string(csv).unwrap().lines().skip(1) {
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != tk { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            r.push(Row { ticker: tk.clone(), date: format!("{}-{}-{}", d[2], d[1], d[0]), open: c[2].parse().unwrap(), high: c[3].parse().unwrap(), low: c[4].parse().unwrap(), close: c[5].parse().unwrap(), volume: None });
        }
        r.sort_by(|a, b| a.date.cmp(&b.date));
        let x = Ctx::new(&r, &r, &[]);
        let tick = x.market_tick();
        let mut s = format!("#tick\t{tick}\n");
        for (tag, kv) in [("", ""), ("|ext=10", "ext=10"), ("|buf=5", "buf=5")] {
            let mut p = Params::new();
            if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
            for tr in run(ID, &x, 0, r.len() - 1, &p).unwrap() { s += &format!("{ID}{tag}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.legs[0].px, tr.exit_px, tr.open); }
        }
        std::fs::write(out, s).unwrap();
    }
}
