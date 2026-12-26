//! Lane K4 (19 Dec 2026, D016335; lead assignment 06:44): Deborah Weir, "Timing the Market" (Wiley 2004). Two printed rules with printed trade tables, book id `weir`:
//! (1) ch.13 pp.148-150, Table 13.1: the S&P 500 traded on the MACD line, "buy when the line crosses zero and moves up, and sell when it crosses zero and descends" (12-day and 26-day exponential averages);
//! (2) ch.5 p.56, Table 5.1: "sell stocks when the 10-year note reached 10 percent and then bought stocks when the note retreated below that amount" (FRED DGS10, R4 #372 lag).
//! The 10-year minus 3-month spread sign (ch.2 pp.27-28) is not coded: the book calls buy and sell "terms of art" and its dates do not follow the sign changes. Reference authors/catalog-1214/k4/weir_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "weir";
pub const ID_MACD: &str = "weir_macd_zero";
pub const ID_NOTE: &str = "weir_ten_year_10pct";
pub const POLICY_KIND: (&str, &[&str]) = ("index_or_etf", &["index", "etf"]);
pub const POLICY_BASIS: &str = "Weir, Timing the Market (2006) ch.13 pp.148-150 and ch.5 p.56: rules for the S&P 500 (MACD line crossing zero; the 10-year note at 10 percent); run on the S&P 500 and its ETF only, UNVERIFIED";

const NOTE_MACD: &str = "[HELD, no figures published (lead ruling 0j rule 3): no stated reading reproduces the printed Table 13.1] The book prints (ch.13, pp.148-150): the 12-day and 26-day exponential averages of the S&P 500; \"the trigger for a trade occurs when the moving average crosses zero: buy when the line crosses zero and moves up, and sell when it crosses zero and descends\". Table 13.1 lists nine signals from 22 Apr to 31 Oct 2002 (buy 22 Apr 1107.64, sell 1 May 1086.17, buy 15 May 1091.07, sell 5 Jun 1049.90, buy 26 Jun 973.52, sell 8 Jul 976.98, buy 1 Aug 884.66, sell 3 Sep 878.02, buy 11 Oct 835.32; the active portfolio -5 percent, the passive -22 percent); the printed levels are the S&P 500 closes of those days. Readings tried against the table on the S&P 500: the plain 12/26 line crossing zero (exponential averages) gives only buy 19 Aug and sell 4 Sep in that window; the histogram (line minus its 9-day exponential average) matches two of the nine printed signals exactly (3 Sep sell, 11 Oct buy); no stated length of the two averages or of the signal line was found to give the printed dates. The printed trades therefore cannot be tied to a stated rule, and the card stays NotTestable with the mismatch stated (R4 #339/#484). The coded code is the plain line as printed, with a signal parameter for the histogram, kept for the reference only.";
const NOTE_NOTE: &str = "[Rule with a printed trade table not reproduced; 2 card-specific unstated choices (R4 #339/#372/#936), declared adaptation (R4 #340)] The book prints (ch.5, p.56, Table 5.1): \"If you had done nothing more than sell stocks when the 10-year note reached 10 percent and then bought stocks when the note retreated below that amount\"; the table lists Oct 1979 sell (10.30), Jun 1980 buy (9.78), Jul 1980 sell (10.25), Aug 1987 buy (8.76), 15 Oct 1987 sell (10.19), 1 Nov 1987 buy (8.86). Counted choices: (1) the note is looked at daily on FRED DGS10 (the table dates read like monthly looks, so a monthly look is another reading); (2) a value of exactly 10 counts as reached (a sell). The first known value is not a retreat below 10: nothing is bought until the note has been at 10 or more and then retreats (R4 #936). On the fund (SPY, from 1993) the note has been below 10 percent throughout, the last crossing came before the data begins, so there is no trade. Not counted: a day without a print keeps the state (data); R4 #372 lag: the print of day t is public from the close of t+1 and the order fills at the open after that (#404 fill). Declared adaptation (R4 #340): price only, no dividends and no bond leg (the book adds the note's coupon). The table is not reproduced: the vault's S&P 500 starts in 1983; the first value at or above 10 percent in October 1987 is the 14 Oct print of 10.13 (the 15 Oct print is 10.18, not the printed 10.19), which sells at the 16 Oct open; the daily rule buys back at the 22 Oct open after the print of 9.40 on 20 Oct, the printed buy is 1 Nov at 8.86; and the printed Aug 1987 buy follows the note's fall below 10 percent in 1985 by about two years (our rule is long from 5 Nov 1985 after three short whipsaws in mid-1985).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![
        StrategyDef { id: ID_MACD, name: "Weir MACD line zero cross on the S&P 500: long above zero, cash below", group: "Weir · Timing the Market",
            session: 0, dir: "Long", status: Status::NotTestable("Withheld (0j rule 3): the printed Table 13.1 (nine signals, 22 Apr to 31 Oct 2002) is not reproduced by the plain 12/26 line (two signals in that window) nor by the 12/26/9 histogram (two of nine printed dates); no stated reading fits, so no figures are published"), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
                "F|the MACD line = 12-day exponential average minus 26-day exponential average of the closes (ch.13 p.148)",
                "E|buy when the line crosses zero and moves up (p.149)",
                "X|sell (to cash) when it crosses zero and descends (p.149)"],
            notes: NOTE_MACD, claim: None },
        StrategyDef { id: ID_NOTE, name: "Weir 10-year note at 10 percent: out of stocks at 10 percent or more, back in below", group: "Weir · Timing the Market",
            session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["DGS10"], book: BOOK, rules: &[
                "F|the 10-year Treasury note yield (ch.5 Table 5.1)",
                "E|buy stocks when the note retreats below 10 percent (p.56)",
                "X|sell stocks when the 10-year note reaches 10 percent (p.56)"],
            notes: NOTE_NOTE, claim: None },
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id { ID_MACD => Some((ID_MACD, "Weir MACD zero cross", "Weir")), ID_NOTE => Some((ID_NOTE, "Weir 10-year note 10 percent", "Weir")), _ => None }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    match id {
        ID_MACD => Some(vec![ParamDef { key: "fast", label: "Fast exponential average (printed 12)", def: 12., min: 2., max: 30., step: 1. }, ParamDef { key: "slow", label: "Slow exponential average (printed 26)", def: 26., min: 5., max: 60., step: 1. }, ParamDef { key: "signal", label: "Signal average of the line: 0 = the plain line crossing zero (printed), 9 = the histogram (line minus its 9-day average)", def: 0., min: 0., max: 20., step: 1. }, ParamDef { key: "fill", label: "Fill: 0 open after the signal close, 1 the signal close", def: 0., min: 0., max: 1., step: 1. }]),
        ID_NOTE => Some(vec![ParamDef { key: "level", label: "Yield level in percent (printed 10)", def: 10., min: 3., max: 15., step: 0.5 }]),
        _ => None,
    }
}

fn ema(v: &[f64], n: usize) -> Vec<f64> {
    let a = 2.0 / (n as f64 + 1.0); let mut o = Vec::with_capacity(v.len());
    for (i, &x) in v.iter().enumerate() { o.push(if i == 0 { x } else { a * x + (1.0 - a) * o[i - 1] }); }
    o
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if (id != ID_MACD && id != ID_NOTE) || to >= x.c.len() || from > to { return None; }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let n = x.c.len();
    let mut tgt = vec![0i8; n];
    if id == ID_MACD {
        let (f, s) = (g("fast").round().max(1.) as usize, g("slow").round().max(2.) as usize);
        let sg = g("signal").round().max(0.) as usize;
        let (a, b) = (ema(&x.c, f), ema(&x.c, s));
        let line: Vec<f64> = a.iter().zip(&b).map(|(p, q)| p - q).collect();
        let sig = if sg > 0 { ema(&line, sg) } else { vec![0.; n] };
        let mut st = 0i8;
        for i in 0..n { if i + 1 >= s + sg.saturating_sub(1) { let m = line[i] - sig[i]; if m > 0. { st = 1 } else if m < 0. { st = 0 } } tgt[i] = st; }
        return Some(crate::books::rbtie::target_trades(x, &tgt, from, to, g("fill") < 0.5, "the MACD line crossed zero downward"));
    }
    let Some(dg) = x.extra.get("DGS10") else { return Some(vec![]) };
    let lv = g("level");
    let mut st = 0i8;
    for i in 0..n { if dg[i].is_finite() { st = if dg[i] < lv { 1 } else { 0 }; } tgt[i] = st; }
    // R4 #936: the first known state is not a retreat below the level
    if let Some(k) = dg.iter().position(|v| v.is_finite()) { crate::books::rbtie::drop_first_state(&mut tgt, k); }
    // R4 #372: the print of day t is public from the close of t+1; the order fills at the open after that
    let tgt: Vec<i8> = std::iter::once(0).chain(tgt.iter().cloned()).take(n).collect();
    Some(crate::books::rbtie::target_trades(x, &tgt, from, to, true, "the 10-year note reached 10 percent"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(c: &[f64]) -> Vec<Row> { c.iter().enumerate().map(|(i, &p)| Row { ticker: "T".into(), date: format!("2000-01-{:02}", i + 1), open: p, high: p, low: p, close: p, volume: None }).collect() }
    #[test]
    fn macd_is_long_after_an_upward_zero_cross_and_cash_after_a_downward_one() {
        // flat, rise, fall: the line crosses above zero in the rise and below zero in the fall
        let c: Vec<f64> = (0..30).map(|_| 100.).chain((1..=20).map(|i| 100. + i as f64)).chain((1..=30).map(|i| 120. - i as f64)).collect();
        let r = rows(&c); let x = Ctx::new(&r, &r, &[]);
        let t = run(ID_MACD, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1, "{t:?}");
        assert!(t[0].legs[0].i >= 30 && t[0].legs[0].i < 36 && !t[0].open, "{t:?}");
    }
    #[test]
    fn the_note_rule_sells_at_ten_percent_and_buys_below_with_the_lag() {
        let c: Vec<f64> = (0..12).map(|i| 100. + i as f64).collect();
        let mut dg = vec![9.0; 12]; dg[0] = 10.2; dg[4] = 10.0; dg[5] = 10.5; dg[6] = 9.9;
        let r = rows(&c); let mut x = Ctx::new(&r, &r, &[]); x.extra.insert("DGS10".into(), dg);
        let t = run(ID_NOTE, &x, 0, 11, &Params::new()).unwrap();
        // the 9.0 print at bar 1 is the first retreat: bought at the open of bar 3; the 10.0 print at bar 4 sells at the open of bar 6; the 9.9 print at bar 6 buys at the open of bar 8
        assert_eq!(t.len(), 2, "{t:?}");
        assert_eq!((t[0].legs[0].i, t[0].exit_i, t[1].legs[0].i), (3, 6, 8));
        x.extra.insert("DGS10".into(), vec![9.0; 12]); // R4 #936: below from the first value is no retreat
        assert!(run(ID_NOTE, &x, 0, 11, &Params::new()).unwrap().is_empty());
        let y = Ctx::new(&r, &r, &[]); assert!(run(ID_NOTE, &y, 0, 11, &Params::new()).unwrap().is_empty());
    }
    /// K4_CSV=<csv> K4_T=<ticker> K4_DGS10=<DGS10.csv> K4_DUMP=<out>: trades on one ticker, for authors/catalog-1214/k4/weir_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(csv), Ok(tk), Ok(out), Ok(dt)) = (std::env::var("K4_CSV"), std::env::var("K4_T"), std::env::var("K4_DUMP"), std::env::var("K4_DGS10")) else { return };
        let mut r: Vec<Row> = Vec::new();
        for l in std::fs::read_to_string(csv).unwrap().lines().skip(1) {
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != tk { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            r.push(Row { ticker: tk.clone(), date: format!("{}-{}-{}", d[2], d[1], d[0]), open: c[2].parse().unwrap(), high: c[3].parse().unwrap(), low: c[4].parse().unwrap(), close: c[5].parse().unwrap(), volume: None });
        }
        r.sort_by(|a, b| a.date.cmp(&b.date));
        let mut x = Ctx::new(&r, &r, &[]);
        let m: std::collections::BTreeMap<String, f64> = std::fs::read_to_string(dt).unwrap().lines().skip(1).filter_map(|l| { let c: Vec<&str> = l.split(',').collect(); Some((c.get(0)?.to_string(), c.get(1)?.parse().ok()?)) }).collect();
        x.extra.insert("DGS10".into(), r.iter().map(|w| m.get(&w.date).copied().unwrap_or(f64::NAN)).collect());
        let mut s = String::new();
        for (id, tag, kv) in [(ID_MACD, "", ""), (ID_MACD, "|fill=1", "fill=1"), (ID_MACD, "|fast=5", "fast=5"), (ID_MACD, "|signal=9", "signal=9"), (ID_NOTE, "", ""), (ID_NOTE, "|level=8", "level=8")] {
            let mut p = Params::new();
            if let Some((k, vv)) = kv.split_once('=') { p.insert(k.into(), vv.parse().unwrap()); }
            for tr in run(id, &x, 0, r.len() - 1, &p).unwrap() { s += &format!("{id}{tag}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.legs[0].px, tr.exit_px, tr.open); }
        }
        std::fs::write(out, s).unwrap();
    }
}
