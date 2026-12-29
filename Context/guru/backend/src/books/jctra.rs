//! Mark Jurik (ed.), 'Computerized Trading: Maximizing Day Trading and Overnight Profits' (New York Institute of Finance 1999; research share copy, scanned), ch.14 by Murray Strasser,
//! 'Intermarket analysis' (pdf pp.244-266): the TradeStation systems 'Intermarket Moving Average' (pdf p.249-250) and 'Intermarket Three' with a trailing stop (pdf pp.256-264). Book id `jctra`.
//! Lane K4 (catalogue-1214, D012809; lead audit 16 Dec 2026 found the rules; the pages have no text layer and were read with the OCR). Independent reference authors/catalog-1214/k4/jctra_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "jctra";
const MA: &str = "jctra_intermarket_ma";
const THREE: &str = "jctra_intermarket_three";
/// The T-bond series of the second market (futures::LEG2 pair (&SP, &ZB)).
const TB: &str = "&ZB.Close";
const JOINT: &str = "jctra_joint_high";
/// The confirming indices whose printed counts the data meets (pdf p.208): the rest of the 16 are left out.
const CONFIRM: &[&str] = &["SPX_INDEX", "NYSE_COMP", "DJ_TRANSPORT", "DJ_UTILITY", "VALUE_LINE_GEOM"];
/// US-only (the $17,000 trailing stop is a US dollar amount on the S&P 500 contract).
pub const US_ONLY: &[&str] = &[THREE];

const NOTE_MA: &str = "[3 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The book prints (pdf p.249-250, TradeStation code): 'If Close Data2 crosses above Average(Close of Data2, N) then Buy {the S&P} on Open; If Close Data2 crosses below Average(Close of Data2, N) then Sell {the S&P} on Open' with Data1 = the S&P 500 and Data2 = T-bonds, daily continuous contracts, N = 27 (optimisation 27-36 all profitable). Reported (4/21/82-12/19/96, $25 commission and $50 slippage per trade): N = 27 net $139,200, profit factor 1.31, max drawdown -$75,425, 320 trades, 44 percent winners (not compared in dollars: the card has no dollar sizing or costs; the trade count is). Unstated: (1) 'Sell' is a reversal to short (TradeStation 4: always in the market after the first signal); (2) a cross is the T-bond close above the average with the previous close at or below the previous average (TradeStation 'crosses above'); (3) the average is a simple average of the aligned T-bond closes; the fill is the next bar's open. The four S&P days without a T-bond bar in the window (1982-11-02, 1982-12-31, 1992-04-14, 1995-01-16, days the bond exchange has no bar) take the bond's last close (R4 #813). Adaptation: Norgate back-adjusted continuous S&P 500 and T-bond contracts (the Genesis series of the book differ).";
const NOTE_THREE: &str = "[4 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The book prints (pdf p.256-264): the transformed T-bond line (begSP and begTR are the first bar's closes; m = |S&P close - begSP|, n = |T-bond close - begTR|, b = m / n when n is not zero, g = b x begTR, j = begSP - g, Y = j + b x the T-bond close of the previous bar); 'If Y crosses above Close of Data1 and Momentum(Close, Len1) of Data2 > 0 and Momentum(Close, Len2) of Data1 < 0 then Buy {the S&P} on Open; If Y crosses below Close of Data1 and Momentum(Close, Len1) of Data2 < 0 and Momentum(Close, Len2) of Data1 > 0 then Sell on Open', Len1 = 3, Len2 = 9, with a trailing stop of $17,000 (Figure 14.17: $2,000 to $20,000 tried). Reported (from 4/21/82, $25 commission and $50 slippage): without the stop net $404,025, profit factor 2.79, 190 trades, 71 percent winners; with the $17,000 trailing stop net $408,675, max drawdown -$37,600, 195 trades, 70.77 percent (trade counts compared; dollars not). Unstated: (1) 'Sell' reverses to short; (2) the trailing stop is $17,000 of open profit given back from the best price since entry (highs for a long, lows for a short, the entry bar counted after its first test), executed at the stop price or at the open if the bar gaps through it, converted to points with the S&P multiplier in force ($500 to November 1997, then $250); after a stop-out the card stays flat until the next signal; (3) begSP and begTR are the first bar the two series share, so the line depends on the series start (the book's was 4/21/82); (4) the signals use the aligned closes. The four S&P days without a T-bond bar in the window (1982-11-02, 1982-12-31, 1992-04-14, 1995-01-16, days the bond exchange has no bar) take the bond's last close (R4 #813). Dollar rule, US only (the user's mandate). Adaptation: Norgate back-adjusted continuous contracts.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, rules, notes| StrategyDef { id, name, group: "Jurik · Computerized Trading ch.14", session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[TB], book: BOOK, rules, notes, claim: None };
    let joint = StrategyDef { group: "Jurik · Computerized Trading", dir: "Long", needs_series: &["DJ_INDUSTRIAL", "SPX_INDEX"], ..d(JOINT, "Joint 52-week high: the Dow and a second index confirm, held 52 weeks", &[
        "E|The Dow Industrials and a second index both reach a 52-week high, \"the first such joint occurrence in at least a year\" (pdf p.208), on weekly closes",
        "X|Sell after 52 weeks (Figure 11.8 measures 26, 39 and 52 weeks: p.hold)"],
        "[2 unstated choices, R4 #1210] (1) a 52-week high is a weekly close at or above the 52 before it; (2) bought at the close of the signal week. p.index picks the confirming index: 0 S&P 500, 1 NYSE Composite, 2 Dow Transports, 3 Dow Utilities, 4 Value Line. The book lists 16 indices; the others are not held or do not meet the printed count. Printed for the S&P 500: 22 cases, 82 % higher after 52 weeks.") };
    vec![
        joint,
        d(MA, "Intermarket Moving Average: trade the S&P 500 when the T-bond close crosses its 27-day average", &[
            "E|\"If Close Data2 crosses above Average(Close of Data2, N) then Buy {the S&P} on Open\" (Data2 = T-bonds, N = 27) (pdf p.250)",
            "X|\"If Close Data2 crosses below Average(Close of Data2, N) then Sell {the S&P} on Open\": reverses to short (pdf p.250)"], NOTE_MA),
        d(THREE, "Intermarket Three: transformed T-bond line crossing the S&P with 3 / 9-bar momentum filters and a $17,000 trailing stop", &[
            "F|Transformed T-bond line Y = begSP - b x begTR + b x the previous T-bond close, b = |S&P - begSP| / |T-bond - begTR| (pdf p.258)",
            "E|buy on the open when Y crosses above the S&P close, the 3-bar T-bond momentum is above zero and the 9-bar S&P momentum is below zero; sell on the mirror image (pdf p.258)",
            "X|\"trailing stop\" of $17,000 (Figure 14.17, pdf pp.263-264); the opposite signal reverses"], NOTE_THREE),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { match id { MA | THREE => Some(("jctra_intermarket", "T-bond to S&P intermarket", "bond leads the S&P")), JOINT => Some((JOINT, "Joint 52-week high", "")), _ => None } }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        JOINT => Some(vec![p("index", "Confirming index: 0 S&P 500, 1 NYSE, 2 Transports, 3 Utilities, 4 Value Line", 0., 0., 4., 1.), p("hold", "Weeks held (printed 26, 39, 52)", 52., 1., 104., 1.)]),
        MA => Some(vec![p("n", "T-bond average days (printed 27)", 27., 5., 60., 1.)]),
        THREE => Some(vec![p("len1", "T-bond momentum bars (printed 3)", 3., 1., 20., 1.), p("len2", "S&P momentum bars (printed 9)", 9., 1., 30., 1.), p("stop_usd", "Trailing stop in US$ (printed 17000; 0 = none)", 17000., 0., 30000., 1000.)]),
        _ => None,
    }
}

fn mk(dir: f64, e: usize, ep: f64, t: usize, xp: f64, why: &str, sig: usize, open: bool) -> Trade {
    Trade { dir, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: t, exit_px: xp, reason: why.into(), entry_kind: "open", signal_i: sig, open, exits: vec![] }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != MA && id != THREE && id != JOINT { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    if id == JOINT { return joint_high(x, from, to, p); }
    let Some(raw) = x.series(TB) else { return Some(Vec::new()) };
    // R4 #813: on an S&P day without a bond bar the bond's last close stands (data handling, as stad11_miser)
    let tb: Vec<f64> = raw.iter().scan(f64::NAN, |last, &v| { if v.is_finite() { *last = v; } Some(*last) }).collect();
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let n_all = c.len();
    let ok = |i: usize| c[i].is_finite() && tb[i].is_finite();
    // signal on the close of bar t (+1 buy, -1 sell, 0 none)
    let mut sig = vec![0i8; n_all];
    if id == MA {
        let n = g("n", 27.).round().max(2.) as usize;
        for t in n..n_all {
            if !(t - n..=t).all(|i| tb[i].is_finite()) { continue; }
            let (a1, a0) = (tb[t - n..t].iter().sum::<f64>() / n as f64, tb[t - n + 1..=t].iter().sum::<f64>() / n as f64);
            if tb[t - 1] <= a1 && tb[t] > a0 { sig[t] = 1; } else if tb[t - 1] >= a1 && tb[t] < a0 { sig[t] = -1; }
        }
    } else {
        let (l1, l2) = (g("len1", 3.).round().max(1.) as usize, g("len2", 9.).round().max(1.) as usize);
        let Some(first) = (0..n_all).find(|&i| ok(i)) else { return Some(Vec::new()) };
        let (bsp, btr) = (c[first], tb[first]);
        let mut b = 0.;
        let mut y = vec![f64::NAN; n_all];
        for t in first + 1..n_all {
            if !ok(t) || !tb[t - 1].is_finite() { continue; }
            let (m, n) = ((c[t] - bsp).abs(), (tb[t] - btr).abs());
            if n != 0. { b = m / n; }
            y[t] = (bsp - b * btr) + b * tb[t - 1];
        }
        for t in first + 2..n_all {
            if !(y[t].is_finite() && y[t - 1].is_finite() && ok(t) && ok(t - 1) && t >= l1.max(l2)) { continue; }
            if !(tb[t - l1].is_finite() && c[t - l2].is_finite()) { continue; }
            let (mt, ms) = (tb[t] - tb[t - l1], c[t] - c[t - l2]);
            if y[t - 1] <= c[t - 1] && y[t] > c[t] && mt > 0. && ms < 0. { sig[t] = 1; }
            else if y[t - 1] >= c[t - 1] && y[t] < c[t] && mt < 0. && ms > 0. { sig[t] = -1; }
        }
    }
    let stop_usd = if id == THREE { g("stop_usd", 17000.) } else { 0. };
    let mut out = Vec::new();
    let mut pos: Option<(f64, usize, f64, f64, usize)> = None; // dir, entry bar, entry px, best price, signal bar
    for b in from + 1..=to {
        if !(o[b].is_finite() && h[b].is_finite() && l[b].is_finite()) { continue; }
        let s = sig[b - 1];
        if s != 0 && from <= b - 1 {
            let d = s as f64;
            if pos.map_or(true, |q| q.0 != d) {
                if let Some((qd, e, ep, _, qs)) = pos.take() { out.push(mk(qd, e, ep, b, o[b], "opposite signal", qs, false)); }
                pos = Some((d, b, o[b], o[b], b - 1));
            }
        }
        if stop_usd > 0. {
            if let Some((d, e, ep, best, qs)) = pos {
                let Some(pts) = crate::futures::usd_points(x, b, stop_usd) else { return Some(Vec::new()) };
                let level = if d > 0. { best - pts } else { best + pts };
                let hit = if d > 0. { l[b] <= level } else { h[b] >= level };
                if hit {
                    let px = if d > 0. { o[b].min(level) } else { o[b].max(level) };
                    out.push(mk(d, e, ep, b, px, "trailing stop", qs, false));
                    pos = None;
                } else {
                    let nb = if d > 0. { best.max(h[b]) } else { best.min(l[b]) };
                    pos = Some((d, e, ep, nb, qs));
                }
            }
        }
    }
    if let Some((d, e, ep, _, qs)) = pos { out.push(mk(d, e, ep, to, c[to], "open", qs, true)); }
    Some(out)
}

/// pdf p.208: buy at the first joint 52-week weekly-close high in a year; sell `hold` weeks later.
fn joint_high(x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let other = CONFIRM[(g("index", 0.) as usize).min(CONFIRM.len() - 1)];
    let hold = g("hold", 52.).round().max(1.) as usize;
    let (Some(dow), Some(b)) = (x.series("DJ_INDUSTRIAL"), x.series(other)) else { return Some(Vec::new()) };
    // last bar of every finished week (the running week has no close yet)
    let week = |i: usize| crate::books::atm00::week_of(&x.r[i].date);
    let ends: Vec<usize> = (0..x.r.len() - 1).filter(|&i| week(i) != week(i + 1)).collect();
    // a week-end missing from the file (NYSE composite, 1984-11-23) is skipped; at least 50 of the 52 must be there
    let high = |s: &[f64], w: usize| w >= 52 && s[ends[w]].is_finite() && ends[w - 52..w].iter().all(|&i| !(s[i] > s[ends[w]])) && ends[w - 52..w].iter().filter(|&&i| s[i].is_finite()).count() >= 50;
    let (mut out, mut last, mut pos) = (Vec::new(), None::<usize>, None::<(usize, usize)>); // pos = entry bar, entry week
    for (w, &i) in ends.iter().enumerate() {
        if i > to { break; }
        if let Some((e, we)) = pos {
            if w >= we + hold { out.push(mk(1., e, x.c[e], i, x.c[i], "held the set weeks", e, false)); pos = None; }
        }
        if !(high(dow, w) && high(b, w)) { continue; }
        let first = w >= 104 && last.is_none_or(|l| w - l >= 52);
        last = Some(w);
        if first && pos.is_none() && i >= from && i < to { pos = Some((i, w)); }
    }
    if let Some((e, _)) = pos { out.push(mk(1., e, x.c[e], to, x.c[to], "open", e, true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    fn ctx(sp: &[f64], bond: &[f64]) -> Ctx<'static> {
        let r: &'static [crate::Row] = Box::leak(sp.iter().enumerate().map(|(i, &c)| crate::Row { ticker: "T".into(), date: format!("2020-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: c, high: c, low: c, close: c, volume: None }).collect::<Vec<_>>().into_boxed_slice());
        let mut x = Ctx::new(r, r, &[]);
        x.extra.insert(TB.into(), bond.to_vec());
        x
    }
    #[test]
    fn joint_high_is_admitted_on_the_dow() {
        let d = catalogue().into_iter().find(|d| d.id == JOINT).unwrap();
        assert!(crate::instrument_policy::reviewed_cash_rule(&d));
    }
    #[test]
    fn a_joint_high_after_a_quiet_year_is_bought_and_held() {
        // 200 weeks of one bar each (Mondays 7 days apart): flat, then both indices make a new high in week 120
        let dates: Vec<crate::Row> = (0..200).map(|w| { let c = if w < 120 { 100. - w as f64 * 0.01 } else { 100. + w as f64 };
            crate::Row { ticker: "T".into(), date: format!("{:04}-{:02}-{:02}", 2000 + w / 48, 1 + (w % 48) / 4, 1 + (w % 4) * 7), open: c, high: c, low: c, close: c, volume: None } }).collect();
        let r: &'static [crate::Row] = Box::leak(dates.into_boxed_slice());
        let mut x = Ctx::new(r, r, &[]);
        let c: Vec<f64> = r.iter().map(|r| r.close).collect();
        x.extra.insert("DJ_INDUSTRIAL".into(), c.clone()); x.extra.insert("SPX_INDEX".into(), c);
        let t = run(JOINT, &x, 0, 199, &BTreeMap::from([("hold".to_string(), 10.)])).unwrap();
        assert_eq!(t.iter().map(|t| (t.legs[0].i, t.exit_i)).collect::<Vec<_>>(), vec![(120, 130)]);
    }
    #[test]
    fn a_day_without_a_bond_bar_takes_the_last_bond_close() {
        let mut bond = vec![100.; 6]; bond.push(101.); bond.extend([102., 103.]); bond.push(95.); bond.push(94.);
        let sp: Vec<f64> = (0..bond.len()).map(|i| 1000. + i as f64).collect();
        let mut p = BTreeMap::new(); p.insert("n".to_string(), 3.);
        let dump = |b: &[f64]| run(MA, &ctx(&sp, b), 0, sp.len() - 1, &p).unwrap().iter().map(|t| (t.dir, t.legs[0].i, t.exit_i)).collect::<Vec<_>>();
        let mut gap = bond.clone(); gap[3] = f64::NAN;
        assert_eq!(dump(&gap), dump(&bond));
    }
    #[test]
    fn a_bond_close_crossing_above_its_average_buys_the_next_open_and_a_cross_below_reverses() {
        let mut bond = vec![100.; 6]; bond.push(101.); bond.extend([102., 103.]); bond.push(95.); bond.push(94.);
        let sp: Vec<f64> = (0..bond.len()).map(|i| 1000. + i as f64).collect();
        let mut p = BTreeMap::new(); p.insert("n".to_string(), 3.);
        let t = run(MA, &ctx(&sp, &bond), 0, bond.len() - 1, &p).unwrap();
        assert!(t.len() >= 2);
        assert_eq!((t[0].dir, t[0].legs[0].i), (1., 7)); // the cross is bar 6 (101 > average 100.33), the open of bar 7
        assert_eq!(t[1].dir, -1.);
    }
    /// Dumps one card's trades on the Norgate back-adjusted S&P (JCTRA_DIR, JCTRA_ID, JCTRA_DUMP) with the T-bond as the second series, for authors/catalog-1214/k4/jctra_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(dir), Ok(id), Ok(out)) = (std::env::var("JCTRA_DIR"), std::env::var("JCTRA_ID"), std::env::var("JCTRA_DUMP")) else { return };
        let rd = |f: &str| -> BTreeMap<String, [f64; 4]> {
            std::fs::read_to_string(format!("{dir}/{f}")).unwrap().lines().skip(1).filter_map(|l| {
                let c: Vec<&str> = l.split(',').map(|s| s.trim_matches('"')).collect();
                Some((c[0].to_string(), [c[3].parse().ok()?, c[4].parse().ok()?, c[5].parse().ok()?, c[6].parse().ok()?]))
            }).collect()
        };
        let (sp, zb) = (rd("&SP_CCB.csv"), rd("&ZB_CCB.csv"));
        let m = crate::futures::MARKETS.iter().find(|m| m.sym == "&SP").unwrap();
        let dates: Vec<&String> = sp.keys().collect();
        let r: Vec<crate::Row> = dates.iter().map(|d| { let a = sp[*d]; crate::Row { ticker: crate::futures::ticker(m), date: (*d).clone(), open: a[0], high: a[1], low: a[2], close: a[3], volume: Some(0.) } }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert(TB.into(), dates.iter().map(|d| zb.get(*d).map_or(f64::NAN, |a| a[3])).collect());
        let t = run(&id, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap();
        let mut s = String::new();
        for tr in &t { s += &format!("{}\t{}\t{}\t{}\t{:.6}\t{:.6}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.reason, tr.legs[0].px, tr.exit_px); }
        std::fs::write(out, s).unwrap();
    }
}
