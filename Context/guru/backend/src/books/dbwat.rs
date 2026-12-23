//! Kevin J. Davey, "Building Winning Algorithmic Trading Systems" (Wiley 2014; D013418), Appendix A "Monkey Trading Example, TradeStation Easy Language Code", Strategy 1 "Baseline Strategy (No Randomness)", pp.247-248 (pdf p.261-262):
//! "if close<close[1] and close[1]<close[2] then buy ncontracts Contracts next bar at market; if close>close[1] and close[1]>close[2] then SellShort ncontracts Contracts next bar at market; SetStopContract; setstoploss(minlist(ssl1*BigPointValue*avgtruerange(14),ssl))" with ssl = 2000 and a dated ssl1 table, trading from 16 Mar 2007; the baseline of Table 12.1 (p.126).
//! Book id `dbwat`. Lane K5 (16 Dec 2026). One card on the Norgate continuous Euro FX (futures.rs CARDS_K5DB); the market is not named for Strategy 1 (Appendices B and C are the Euro futures).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const BOOK: &str = "dbwat";
pub const ID: &str = "dbwat_baseline";
pub const WF: &str = "dbwat_wfbo";
pub fn reviewed(id: &str) -> bool { id == ID || id == WF }
const BPV: f64 = 125_000.; // Euro FX: US$ per 1.00 of price
const WF_BPV: f64 = 50.; // E-mini S&P: US$ per index point

const WF_NOTE: &str = "[Printed code; unverified] Chapter 13 walk-forward example (pp.117-119), E-mini S&P daily bars: sell short at the next open after the close is the highest close of the last X bars, buy at the next open after it is the lowest close of the last Y bars, stop and reverse, stop of Z dollars per contract. X, Y, Z follow the printed yearly schedule 2005 to 2013; the last values (9, 5, $700) carry on after 2013, as the program's variables do. The schedule was chosen by optimising the five years before each year, so later years run a frozen setting. Printed results are walk-forward out-of-sample net profit by calendar year (Table 13.1, p.118: 2005 -$3,138, 2006 -$2,325, 2007 +$5,963, 2008 -$19,113, 2009 +$8,675, with $25 a round trip). Ours with the same $25, on the back-adjusted Norgate &ES: -$3,162, -$2,750, +$1,712, -$19,438, +$8,762, that is ours minus book -$24, -$425, -$4,251, -$325, +$87. 2007: cause not found; the same rules give +$1,712 back-adjusted, +$9,325 unadjusted and +$7,338 with signals on unadjusted and money on back-adjusted prices, against +$5,963 printed. No match is claimed. The book presents this as a teaching example and calls the walk-forward results not very good (p.119). The trade list carries no costs; the $25 a round trip is applied only in the yearly comparison. 4 unstated choices (R4 #339): (1) the sides follow the p.119 program and the p.117 wording (short on a high close), the p.117 code listing has the two sides swapped against both; (2) trading starts 1 January 2005, the first walk-forward year; (3) the stop works from the entry bar and a worse open fills at the open; (4) the stop dollars of a bar come from the previous bar's date. Book-stated, not counted: the combined program (pp.118-119) runs as one program, so a position carried over a year end takes the next year's stop (the printed table is probably from separate yearly runs); the 2010-2013 values are in the program only, not in Table 13.1. Engine conventions, not counted: back-adjusted prices; closes before 2005 serve as look-back; a trade is counted in its exit year.";

/// The printed schedule (p.118-119): (X, Y, Z dollars) by date.
fn wf(date: &str) -> (usize, usize, f64) {
    match &date[..4] { "2005" => (7, 17, 600.), "2006" => (7, 45, 100.), "2007" => (49, 7, 600.), "2008" => (21, 11, 1000.), "2009" | "2010" => (9, 5, 600.), _ => (9, 5, 700.) }
}

fn run_wf(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out = vec![];
    let mut pos: Option<(f64, usize, f64)> = None; // dir, entry bar, entry px
    let mut pend: i8 = 0;
    for i in from..=to {
        if pend != 0 {
            let d = pend as f64; pend = 0;
            match pos {
                Some((pd, e, ep)) if pd == -d => { out.push(mk(pd, e, ep, "open", i, o[i], "reversal", false, i - 1)); pos = Some((d, i, o[i])); }
                None => pos = Some((d, i, o[i])),
                _ => {}
            }
        }
        if let Some((d, e, ep)) = pos {
            let st = ep - d * wf(&x.r[i - 1].date).2 / WF_BPV;
            let (gap, hit) = if d > 0. { (o[i] <= st, l[i] <= st) } else { (o[i] >= st, h[i] >= st) };
            if gap || hit { out.push(mk(d, e, ep, "open", i, if gap { o[i] } else { st }, "stop", false, i)); pos = None; }
        }
        let (nx, ny, _) = wf(&x.r[i].date);
        if i < to && x.r[i].date.as_str() >= "2005-01-01" && i + 1 >= nx.max(ny) {
            if c[i + 1 - nx..=i].iter().all(|&v| v <= c[i]) { pend = -1; }
            if c[i + 1 - ny..=i].iter().all(|&v| v >= c[i]) { pend = 1; } // the buy order comes second, so it wins a tie
        }
    }
    if let Some((d, e, ep)) = pos { out.push(mk(d, e, ep, "open", to, c[to], "open", true, to)); }
    out
}

const NOTE: &str = "[Printed code; unverified] Appendix A Strategy 1: two consecutive lower closes (close < close[1] and close[1] < close[2]) buy one contract at the next bar's open; two consecutive higher closes sell short at the next open; an opposite signal reverses the position; a per-contract stop of min(ssl1 x BigPointValue x 14-bar average true range, $2,000) from the entry price, where ssl1 = 0.75 (16 Mar 2007 to 10 Mar 2010), 0.5 (10 Mar 2010 to 10 Mar 2012), 1.25 (10 Mar 2012 to 8 Mar 2013), 0.75 (8 Mar 2013 onward, the last value the code assigns); trading starts 16 Mar 2007. The book's Table 12.1 (p.126) gives only summary figures for 19 Mar 2007 to 1 Nov 2011 (430 trades, 40% long, 2.5 bars average, 1,165 trading days), on a market the appendix does not name, so no match is claimed. 4 unstated choices (R4 #339), each a labelled reading: (1) the market is the Norgate continuous Euro FX future (point value $125,000), the book's other appendices being Euro futures; (2) daily bars (Table 12.1: 1,165 trading days); (3) the stop distance is recomputed each bar from the previous bar's 14-day simple average of true range and ssl1 of that date, applied to the entry price, intrabar from the entry bar, with a worse open filling at the open; (4) a signal in the direction already held adds nothing, no costs. Also stated (review REV-1216f): the book's other two systems, Euro Night (Appendix B, 105-minute bars) and Euro Day (Appendix C, 60-minute bars), are complete rules on intraday Euro futures bars that the vault does not hold, so they are not run; the Appendix A stop on the entry bar is a TradeStation behaviour assumed here (choice 3).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Davey baseline: two lower closes buy, two higher closes sell short, stop and reverse, ATR stop", group: "Davey Building Winning Algorithmic Trading Systems · Appendix A", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "E|Appendix A Strategy 1: \"if close<close[1] and close[1]<close[2] then buy ncontracts Contracts next bar at market\"; \"if close>close[1] and close[1]>close[2] then SellShort ncontracts Contracts next bar at market\" (an opposite order reverses the position)",
            "X|\"SetStopContract; setstoploss(minlist(ssl1*BigPointValue*avgtruerange(14),ssl))\" with ssl = 2000 and ssl1 = 0.75, 0.5, 1.25 or 0.75 by date window; trading from 16 March 2007"],
        notes: NOTE, claim: None },
    StrategyDef { id: WF, name: "Davey walk-forward breakout fade: short the X-day high close, buy the Y-day low close, dollar stop", group: "Davey Building Winning Algorithmic Trading Systems · Ch 13", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "E|p.119: \"if close=highest(close,X) then sellshort next bar at market; if close=lowest(close,Y) then buy next bar at market;\" (an opposite order reverses the position)",
            "X|\"SetStopLoss(Z);\" with X, Y, Z from the printed dated schedule, 2005 onward (pp.118-119)"],
        notes: WF_NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        ID => Some((ID, "Davey Appendix A", "two closes, stop and reverse")),
        WF => Some((WF, "Davey Chapter 13", "N-day close fade, walk-forward schedule")),
        _ => None,
    }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id == WF { return Some(vec![]); } // the printed schedule is the card
    (id == ID).then(|| vec![
        ParamDef { key: "bars", label: "Consecutive closes (printed 2)", def: 2., min: 1., max: 5., step: 1. },
        ParamDef { key: "cap", label: "Stop cap per contract, US$ (printed ssl = 2000)", def: 2000., min: 100., max: 10000., step: 100. },
        ParamDef { key: "atr_len", label: "ATR length, days (printed 14)", def: 14., min: 2., max: 60., step: 1. },
    ])
}

fn ssl1(date: &str) -> f64 {
    if date < "2010-03-10" { 0.75 } else if date < "2012-03-10" { 0.5 } else if date < "2013-03-08" { 1.25 } else { 0.75 }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    if id == WF { return Some(run_wf(x, from, to)); }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (nb, cap, na) = (g("bars", 2.).round().max(1.) as usize, g("cap", 2000.), g("atr_len", 14.).round().max(1.) as usize);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let n = c.len();
    let tr: Vec<f64> = (0..n).map(|i| if i == 0 { h[0] - l[0] } else { (h[i] - l[i]).max((h[i] - c[i - 1]).abs()).max((l[i] - c[i - 1]).abs()) }).collect();
    let mut atr = vec![f64::NAN; n]; let mut s = 0.;
    for i in 0..n { s += tr[i]; if i >= na { s -= tr[i - na]; } if i + 1 >= na { atr[i] = s / na as f64; } }
    let start = "2007-03-16";
    let mut out = vec![];
    let mut pos: Option<(f64, usize, f64)> = None; // dir, entry bar, entry px
    let mut pend: i8 = 0;
    for i in from..=to {
        if pend != 0 {
            let d = pend as f64; pend = 0;
            match pos {
                Some((pd, e, ep)) if pd == -d => { out.push(mk(pd, e, ep, "open", i, o[i], "reversal", false, i - 1)); pos = Some((d, i, o[i])); }
                None => { pos = Some((d, i, o[i])); }
                _ => {}
            }
        }
        if let Some((d, e, ep)) = pos {
            if i >= 1 && atr[i - 1].is_finite() {
                let dist = (ssl1(&x.r[i - 1].date) * atr[i - 1]).min(cap / BPV);
                let st = ep - d * dist;
                let (gap, hit) = if d > 0. { (o[i] <= st, l[i] <= st) } else { (o[i] >= st, h[i] >= st) };
                if gap || hit { out.push(mk(d, e, ep, "open", i, if gap { o[i] } else { st }, "stop", false, i)); pos = None; }
            }
        }
        if i < to && i >= nb && x.r[i].date.as_str() >= start {
            let lower = (0..nb).all(|k| c[i - k] < c[i - k - 1]);
            let higher = (0..nb).all(|k| c[i - k] > c[i - k - 1]);
            if lower { pend = 1; } else if higher { pend = -1; }
        }
    }
    if let Some((d, e, ep)) = pos { out.push(mk(d, e, ep, "open", to, c[to], "open", true, to)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn two_closes_reverse_and_the_atr_stop_closes() {
        let c: Vec<f64> = (0..900).map(|i| 1.2 + 0.1 * (i as f64 / 30.).sin() + 0.01 * (i as f64 / 2.7).cos()).collect();
        let rows: Vec<Row> = c.iter().enumerate().map(|(i, &v)| Row { ticker: "T".into(), date: format!("{:04}-{:02}-{:02}", 2008 + i / 336, 1 + (i % 336) / 28, 1 + i % 28), open: v, high: v + 0.004, low: v - 0.004, close: v, volume: None }).collect();
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(ID, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 20);
        assert!(t.iter().any(|z| z.reason == "reversal") && t.iter().any(|z| z.reason == "stop"));
        assert!(run("dbwat_x", &x, 0, 5, &Params::new()).is_none());
    }

    #[test]
    fn walk_forward_stops_gap_fills_and_reverses() {
        // 2005: X=7, Y=17, stop $600 = 12 points
        let mut rows: Vec<Row> = (0..25).map(|i| { let v = 100. + i as f64; Row { ticker: "T".into(), date: format!("2005-02-{:02}", i + 1), open: v, high: v, low: v, close: v, volume: None } }).collect();
        let mut set = |i: usize, o: f64, h: f64, l: f64, c: f64| { let r = &mut rows[i]; r.open = o; r.high = h; r.low = l; r.close = c; };
        set(18, 118., 130., 118., 118.);
        set(20, 140., 140., 140., 140.);
        set(21, 140., 140., 140., 140.);
        set(22, 140., 140., 50., 50.);
        set(23, 60., 60., 60., 60.);
        set(24, 60., 60., 60., 60.);
        let x = Ctx::new(&rows, &rows, &[]);
        let t: Vec<_> = run(WF, &x, 0, 24, &Params::new()).unwrap().iter().map(|t| (t.dir, t.legs[0].i, t.exit_i, t.exit_px, t.reason.to_string())).collect();
        let want = [(-1., 17, 18, 129., "stop"), (-1., 19, 20, 140., "stop"), (-1., 21, 23, 60., "reversal"), (1., 23, 24, 60., "open")];
        assert_eq!(t, want.map(|w| (w.0, w.1, w.2, w.3, w.4.to_string())));
    }
}
