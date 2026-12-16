//! Kevin J. Davey, "Building Winning Algorithmic Trading Systems" (Wiley 2014; D013418), Appendix A "Monkey Trading Example, TradeStation Easy Language Code", Strategy 1 "Baseline Strategy (No Randomness)", pp.247-248 (pdf p.261-262):
//! "if close<close[1] and close[1]<close[2] then buy ncontracts Contracts next bar at market; if close>close[1] and close[1]>close[2] then SellShort ncontracts Contracts next bar at market; SetStopContract; setstoploss(minlist(ssl1*BigPointValue*avgtruerange(14),ssl))" with ssl = 2000 and a dated ssl1 table, trading from 16 Mar 2007; the baseline of Table 12.1 (p.126).
//! Book id `dbwat`. Lane K5 (16 Dec 2026). One card on the Norgate continuous Euro FX (futures.rs CARDS_K5DB); the market is not named for Strategy 1 (Appendices B and C are the Euro futures).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const BOOK: &str = "dbwat";
pub const ID: &str = "dbwat_baseline";
pub fn reviewed(id: &str) -> bool { id == ID }
const BPV: f64 = 125_000.; // Euro FX: US$ per 1.00 of price

const NOTE: &str = "[Printed code; unverified] Appendix A Strategy 1: two consecutive lower closes (close < close[1] and close[1] < close[2]) buy one contract at the next bar's open; two consecutive higher closes sell short at the next open; an opposite signal reverses the position; a per-contract stop of min(ssl1 x BigPointValue x 14-bar average true range, $2,000) from the entry price, where ssl1 = 0.75 (16 Mar 2007 to 10 Mar 2010), 0.5 (10 Mar 2010 to 10 Mar 2012), 1.25 (10 Mar 2012 to 8 Mar 2013), 0.75 (8 Mar 2013 onward, the last value the code assigns); trading starts 16 Mar 2007. The book's Table 12.1 (p.126) gives only summary figures for 19 Mar 2007 to 1 Nov 2011 (430 trades, 40% long, 2.5 bars average, 1,165 trading days), on a market the appendix does not name, so no match is claimed. 4 unstated choices (R4 #339), each a labelled reading: (1) the market is the Norgate continuous Euro FX future (point value $125,000), the book's other appendices being Euro futures; (2) daily bars (Table 12.1: 1,165 trading days); (3) the stop distance is recomputed each bar from the previous bar's 14-day simple average of true range and ssl1 of that date, applied to the entry price, intrabar from the entry bar, with a worse open filling at the open; (4) a signal in the direction already held adds nothing, no costs. Also stated (review REV-1216f): the book's other two systems, Euro Night (Appendix B, 105-minute bars) and Euro Day (Appendix C, 60-minute bars), are complete rules on intraday Euro futures bars that the vault does not hold, so they are not run; the Appendix A stop on the entry bar is a TradeStation behaviour assumed here (choice 3).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Davey baseline: two lower closes buy, two higher closes sell short, stop and reverse, ATR stop", group: "Davey Building Winning Algorithmic Trading Systems · Appendix A", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "E|Appendix A Strategy 1: \"if close<close[1] and close[1]<close[2] then buy ncontracts Contracts next bar at market\"; \"if close>close[1] and close[1]>close[2] then SellShort ncontracts Contracts next bar at market\" (an opposite order reverses the position)",
            "X|\"SetStopContract; setstoploss(minlist(ssl1*BigPointValue*avgtruerange(14),ssl))\" with ssl = 2000 and ssl1 = 0.75, 0.5, 1.25 or 0.75 by date window; trading from 16 March 2007"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some((ID, "Davey Appendix A", "two closes, stop and reverse")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    reviewed(id).then(|| vec![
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
}
